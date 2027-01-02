//! Minimal launch: give a peer profile and connect in full-tunnel mode.

use std::io::{BufRead, IsTerminal, Write};
use std::os::unix::process::CommandExt;
use std::process::{Command, ExitCode};
use std::time::Duration;

use vpn4hound_cli::{config, connect, socks, telemetry, trust};
use vpn4hound_common::{process, updates, VERSION};

const PACKAGE: updates::Package = updates::Package { name: "vpn4hound-cli" };

const USAGE: &str = "\
usage: vpn4hound-cli [options] [peer]
       vpn4hound-cli ca [--remove] [CA]

Connect with a peer JSON file or URL. IPv4-only profiles block IPv6; dual-stack
profiles need a compatible server gateway.

  peer               client JSON path or HTTPS URL from the server

options:
  --socks            optional isolated application SOCKS mode; prints its port
  --lan              keep local networks (printers, NAS) reachable outside the VPN
  --serve PORTS      let others reach these services of this computer outside the VPN,
                     such as 40000,5353/udp,60000-60010/udp (TCP below 32768 already works)
  --protocol 1|2     wire protocol generation (1 disables control-plane negotiation)
  -v, --verbose      show the whole log here too, and more detail; without it, only errors
                     (the log is in /var/log/vpn4hound-cli/client.log)
  ca                 trust the CA that `vpn4hound-server ca` shows in this whole
                     computer, so https://vpn.internal opens; `ca --help` says more
  --trust-panel      the same, with the CA that the peer profile carries
  --untrust-panel    take that CA away again and exit
  --cleanup          give the network back after a run that was killed, and exit
  --check-update     show whether a newer release exists and exit
  --update           install the latest release (.deb installs; asks for sudo)
  --no-update-check  skip the release check at start (also VPN4HOUND_NO_UPDATE_CHECK=1)
  --version          show the version and exit
  -h, --help         show this help and exit";

#[derive(Debug, PartialEq)]
struct Args {
    peer: Option<String>,
    socks: bool,
    lan: bool,
    serve: String,
    protocol: u8,
    verbose: bool,
    check_update: bool,
    update: bool,
    no_update_check: bool,
    trust_panel: bool,
    untrust_panel: bool,
    cleanup: bool,
    help: bool,
    version: bool,
}

fn parse(args: impl IntoIterator<Item = String>) -> Result<Args, String> {
    let mut out = Args {
        peer: None, socks: false, lan: false, serve: String::new(), protocol: 2, verbose: false, check_update: false, update: false, no_update_check: false,
        trust_panel: false, untrust_panel: false, cleanup: false, help: false, version: false,
    };
    let mut args = args.into_iter();
    let mut only_values = false;
    while let Some(arg) = args.next() {
        if !only_values && (arg == "--serve" || arg.starts_with("--serve=")) {
            let ports = arg.strip_prefix("--serve=").map(str::to_string).or_else(|| args.next()).unwrap_or_default();
            connect::parse_services(&ports)?;
            out.serve = [out.serve, ports].into_iter().filter(|ports| !ports.is_empty()).collect::<Vec<_>>().join(",");
            continue;
        }
        let protocol = match arg.as_str() {
            _ if only_values || !arg.starts_with('-') || arg == "-" => {
                if out.peer.replace(arg).is_some() {
                    return Err("only one peer can be given".into());
                }
                continue;
            }
            "--" => {
                only_values = true;
                continue;
            }
            "--protocol" => args.next().unwrap_or_default(),
            _ if arg.starts_with("--protocol=") => arg["--protocol=".len()..].to_string(),
            _ => {
                let flag = match arg.as_str() {
                    "--socks" => &mut out.socks,
                    "--lan" => &mut out.lan,
                    "-v" | "--verbose" => &mut out.verbose,
                    "--check-update" => &mut out.check_update,
                    "--update" => &mut out.update,
                    "--no-update-check" => &mut out.no_update_check,
                    "--trust-panel" => &mut out.trust_panel,
                    "--untrust-panel" => &mut out.untrust_panel,
                    "--cleanup" => &mut out.cleanup,
                    "-h" | "--help" => &mut out.help,
                    "--version" => &mut out.version,
                    _ => return Err(format!("unrecognized argument: {arg}")),
                };
                *flag = true;
                continue;
            }
        };
        out.protocol = match protocol.as_str() {
            "1" => 1,
            "2" => 2,
            other => return Err(format!("--protocol must be 1 or 2, not {other:?}")),
        };
    }
    Ok(out)
}

/// Replaces this process with itself under sudo. Keys are never passed, only the profile's location.
fn sudo(args: &[&str]) -> String {
    match std::env::current_exe() {
        Ok(program) => format!("cannot run sudo: {}", Command::new("sudo").arg("--").arg(program).args(args).exec()),
        Err(error) => format!("cannot find this program: {error}"),
    }
}

fn update(check_only: bool) -> Result<(), String> {
    let status = updates::check(PACKAGE, Duration::from_secs(5)).map_err(|e| format!("Update check failed: {e}"))?;
    let latest = &status.release.version;
    if !status.available {
        println!("vpn4hound-cli {VERSION}: nothing to update (latest release {latest}). {}", status.reason);
        return Ok(());
    }
    println!("vpn4hound-cli {latest} is available (installed {VERSION}): {}", status.release.url);
    if check_only {
        return Ok(());
    }
    if !status.installable {
        return Err(status.reason.into());
    }
    if !process::is_root() {
        eprintln!("Requesting sudo to install the update…");
        return Err(sudo(&["--update"]));
    }
    let file = updates::download(PACKAGE, &status.release, Duration::from_secs(60))?;
    updates::install(&file, Duration::from_secs(900))?;
    println!("Updated to {latest}.");
    Ok(())
}

const CA_USAGE: &str = "\
usage: vpn4hound-cli ca [--remove] [CA]

Trust a CA of the server in the whole computer: the system, the browsers of your
user, Java, Node.js and Python. Run vpn4hound-server ca on the server and copy
what it shows.

  CA        the certificate (PEM or its base64 in one line), a file with it, a
            peer profile, or - to read it from standard input; without it, it asks
  --remove  stop trusting it";

/// Which part of trusting a CA this process does.
#[derive(Clone, Copy, PartialEq)]
enum Part {
    Everything,
    /// After sudo: what needs root.
    System,
    /// Started by root for the user who called sudo.
    Browsers,
}

/// What was pasted in the terminal: until the end of the certificate, or the only line if it comes in one.
fn paste() -> Result<String, String> {
    if std::io::stdin().is_terminal() {
        eprintln!("Paste the CA that `vpn4hound-server ca` shows and press Enter:");
    }
    let mut text = String::new();
    for line in std::io::stdin().lock().lines() {
        let line = line.map_err(|e| format!("Cannot read the CA: {e}"))?;
        text += &format!("{line}\n");
        if line.contains("-----END") || !text.contains("-----") && trust::Authority::read(&text).is_ok() {
            break;
        }
    }
    Ok(text)
}

fn manage_ca(arguments: &[String]) -> Result<(), String> {
    let (mut remove, mut part, mut words) = (false, Part::Everything, Vec::new());
    for argument in arguments {
        match argument.as_str() {
            "--remove" => remove = true,
            "--system-store" => part = Part::System,
            "--browsers-only" => part = Part::Browsers,
            "-h" | "--help" => {
                println!("{CA_USAGE}");
                return Ok(());
            }
            word if word.starts_with("--") && !word.starts_with("-----") => return Err(format!("unrecognized argument: {word}\n\n{CA_USAGE}")),
            word => words.push(word),
        }
    }
    let given = words.join("\n");
    let text = match given.as_str() {
        "" | "-" => paste()?,
        source if words.len() == 1 && (config::is_url(source) || std::path::Path::new(source).is_file()) => read_ca(source)?,
        content => content.to_string(),
    };
    trust_ca(&trust::Authority::read(&text)?, remove, part)
}

/// The CA in a file, or the one that a peer profile names.
fn read_ca(source: &str) -> Result<String, String> {
    use std::io::Read;
    let mut text = String::new();
    if !config::is_url(source) {
        let file = std::fs::File::open(source).map_err(|e| format!("Cannot read {source}: {e}"))?;
        file.take(64 * 1024).read_to_string(&mut text).map_err(|_| format!("{source} has neither a certificate nor a peer profile."))?;
        if !text.trim_start().starts_with('{') {
            return Ok(text);
        }
    }
    let profile = config::load(source)?;
    Ok(profile.panel.ok_or("This profile does not name a panel: download it again from the server (vpn4hound-server view NAME).")?.ca)
}

fn trust_ca(authority: &trust::Authority, remove: bool, part: Part) -> Result<(), String> {
    let program = std::env::current_exe().map_err(|e| format!("cannot find this program: {e}"))?;
    let flag = remove.then_some("--remove");
    if part == Part::Everything {
        println!("{} {}\nSHA-256 {}", if remove { "Removing" } else { "Trusting" }, authority.nickname, authority.fingerprint);
    }
    if process::is_root() {
        for line in trust::system(authority, remove)? {
            println!("{line}");
        }
        // Each user has their own browsers.
        let user = std::env::var("SUDO_UID").ok().filter(|uid| part == Part::Everything && uid.parse().is_ok_and(|uid: u32| uid != 0));
        if let Some(uid) = user {
            let _ = std::io::stdout().flush();
            let started = Command::new("sudo").args(["-H", "-u", &format!("#{uid}"), "--"]).arg(program).args(["ca", "--browsers-only"]).args(flag).arg(&authority.pem).status();
            return if started.is_ok_and(|status| status.success()) { Ok(()) } else { Err("The browsers of your user could not be changed: run it again without sudo.".into()) };
        }
        return Ok(());
    }
    let home = std::env::var_os("HOME").map(std::path::PathBuf::from).ok_or("HOME is not set.")?;
    let cache = home.join(".cache/vpn4hound");
    std::fs::create_dir_all(&cache).map_err(|e| format!("Cannot create {}: {e}", cache.display()))?;
    let file = cache.join("ca.pem");
    std::fs::write(&file, &authority.pem).map_err(|e| format!("Cannot write {}: {e}", file.display()))?;
    match trust::find_certutil() {
        Some(tool) => trust::browsers(&tool, &home, authority, &file, remove).iter().for_each(|line| println!("{line}")),
        None => println!("  browsers were left as they are: install certutil (sudo apt install libnss3-tools) and run this again"),
    }
    if part == Part::Browsers {
        return Ok(());
    }
    eprintln!("Requesting sudo for the rest of the computer…");
    let mut step = vec!["ca", "--system-store"];
    step.extend(flag);
    step.push(&authority.pem);
    Err(sudo(&step))
}

/// One line when a newer release exists; interactive terminals only, 3 s at most, silent on failure.
fn notice() {
    if std::env::var("VPN4HOUND_NO_UPDATE_CHECK").is_ok_and(|v| !v.is_empty()) || !std::io::stderr().is_terminal() {
        return;
    }
    if let Ok(status) = updates::check(PACKAGE, Duration::from_secs(3)) {
        if status.available {
            let hint = if status.installable { "sudo vpn4hound-cli --update" } else { &status.release.url };
            eprintln!("Update available: vpn4hound-cli {} (installed {VERSION}): {hint}", status.release.version);
        }
    }
}

fn ask_peer() -> Option<String> {
    print!("[peer file or URL] > ");
    let _ = std::io::stdout().flush();
    let mut line = String::new();
    match std::io::stdin().lock().read_line(&mut line) {
        Ok(size) if size > 0 => Some(line.trim().to_string()),
        _ => None,
    }
}

fn start(args: Args) -> Result<(), String> {
    if !args.no_update_check && !process::is_root() {
        notice(); // before sudo and before any route changes: a direct, unprivileged HTTPS request
    }
    let Some(mut source) = args.peer.or_else(ask_peer) else { return Ok(()) };
    let serve = if args.serve.is_empty() { Vec::new() } else { connect::parse_services(&args.serve)? };
    if source.is_empty() {
        return Err("Provide the downloaded peer JSON path or URL. A server IP alone has no client keys.".into());
    }
    if !config::is_url(&source) {
        source = config::absolute(&source);
    }
    let profile = config::load(&source)?;
    if !process::is_root() {
        let serve = format!("--serve={}", args.serve);
        let mut command = vec!["--no-update-check"];
        command.extend((!args.serve.is_empty()).then_some(serve.as_str()));
        command.extend(args.socks.then_some("--socks"));
        command.extend(args.lan.then_some("--lan"));
        command.extend((args.protocol == 1).then_some("--protocol=1"));
        command.extend(args.verbose.then_some("--verbose"));
        command.extend(["--", &source]);
        eprintln!("Requesting sudo for the VPN…");
        return Err(sudo(&command));
    }
    let _log = telemetry::install_logging(&connect::log_path(), args.verbose);
    let mode = match (args.socks, profile.address6) {
        (true, _) => "isolated SOCKS",
        (_, Some(_)) => "full dual-stack tunnel (server IPv6 egress required)",
        _ => "full IPv4 tunnel; IPv6 blocked",
    };
    telemetry::log(format_args!("vpn4hound-cli {VERSION}. Server: {} | {mode}", profile.server));
    if args.socks { socks::connect(&profile, args.protocol) } else { connect::connect(&profile, args.protocol, args.lan, &serve) }
}

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    if let Some(("ca", rest)) = words.split_first().map(|(first, rest)| (first.as_str(), rest)) {
        // It ends quietly when nobody reads the rest (`ca … | head`), like any other program.
        // SAFETY: no handler is installed and no other thread runs yet.
        unsafe { libc::signal(libc::SIGPIPE, libc::SIG_DFL) };
        return finish(manage_ca(rest));
    }
    let args = match parse(words) {
        Ok(args) => args,
        Err(error) => {
            eprintln!("{USAGE}\n\nerror: {error}");
            return ExitCode::from(2);
        }
    };
    let result = if args.help {
        println!("{USAGE}");
        Ok(())
    } else if args.version {
        println!("vpn4hound-cli {VERSION}");
        Ok(())
    } else if args.update || args.check_update {
        update(args.check_update)
    } else if args.trust_panel || args.untrust_panel {
        let source = args.peer.or_else(ask_peer).filter(|source| !source.is_empty()).ok_or_else(|| "Give the peer profile of this server.".to_string());
        source.and_then(|source| read_ca(&source)).and_then(|pem| trust_ca(&trust::Authority::read(&pem)?, args.untrust_panel, Part::Everything))
    } else if args.cleanup {
        if process::is_root() { connect::cleanup() } else { Err(sudo(&["--cleanup"])) }
    } else {
        start(args)
    };
    finish(result)
}

fn finish(result: Result<(), String>) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(line: &str) -> Result<Args, String> {
        parse(line.split_whitespace().map(str::to_string))
    }

    #[test]
    fn arguments() {
        let parsed = args("--socks -v --lan --protocol 1 peer.json").unwrap();
        assert!(parsed.socks && parsed.lan && parsed.verbose && parsed.protocol == 1 && parsed.peer.as_deref() == Some("peer.json"));
        assert_eq!(args("--protocol=1 -- -odd").unwrap().peer.as_deref(), Some("-odd"));
        assert_eq!(args("").unwrap().protocol, 2);
        assert_eq!(args("--serve 40000 --serve=5353/udp p").unwrap().serve, "40000,5353/udp");
        assert_eq!(args("-- --serve=x").unwrap().peer.as_deref(), Some("--serve=x"));
        let trust = args("--trust-panel peer.json").unwrap();
        assert!(trust.trust_panel && !trust.untrust_panel && trust.peer.as_deref() == Some("peer.json"));
        assert!(args("--cleanup").unwrap().cleanup);
        for bad in ["--serve", "--serve x", "--protocol", "--protocol 3", "--nope", "a b"] {
            assert!(args(bad).is_err(), "{bad}");
        }
    }
}
