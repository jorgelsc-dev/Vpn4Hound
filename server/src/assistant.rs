//! A small assistant for the terminal: it asks what a command needs and then runs that same command.

use std::io::{self, BufRead, Write};

use crate::cli;
use crate::files::{int, text};
use crate::tunnel::config::{self, DEFAULT_LISTEN, DEFAULT_SUBNET};
use crate::Res;

const MENU: &str = "\n1 Init | 2 Devices | 3 Add device | 4 CA\n5 Profile | 6 CA + profile | 7 Remove device | 8 Help | 9 Panel | 0 Exit";

const HELP: &str = "\
At each question: ? explains it, Enter takes the value in brackets, back cancels.
Start the VPN:      sudo vpn4hound-server up
Control panel:      sudo vpn4hound-server        (open the address it prints)
Save a profile:     (umask 077; vpn4hound-server show-peer phone > phone.json)
Connect a device:   vpn4hound-cli phone.json
Read HTTPS:         vpn4hound-server mitm add example.com; sudo vpn4hound-server mitm run
A profile has the private key of its device. All commands: vpn4hound-server --help";

const WORDS: [(&str, &[&str]); 10] = [
    ("0", &["exit", "quit", "salir"]),
    ("1", &["init", "inicializar"]),
    ("2", &["peers", "devices", "list-peers", "listar", "dispositivos"]),
    ("3", &["add", "add peer", "add-peer", "crear", "crear peer"]),
    ("4", &["ca", "show-ca"]),
    ("5", &["peer", "show-peer", "profile", "perfil"]),
    ("6", &["client", "show-client", "cliente", "ambos"]),
    ("7", &["remove", "remove-peer", "eliminar"]),
    ("8", &["help", "ayuda"]),
    ("9", &["web", "panel", "browse"]),
];

/// Why a question has no answer.
enum Quit {
    /// Back to the menu.
    Back,
    End,
}

struct Terminal<R> {
    input: R,
}

type Asked<T> = Result<T, Quit>;

impl<R: BufRead> Terminal<R> {
    fn ask(&mut self, field: &str, default: &str, help: &str) -> Asked<String> {
        loop {
            print!("[{field}{}{default}] > ", if default.is_empty() { "" } else { "=" });
            let _ = io::stdout().flush();
            let mut line = String::new();
            if self.input.read_line(&mut line).unwrap_or(0) == 0 {
                return Err(Quit::End);
            }
            match line.trim() {
                "back" | "cancel" | "volver" | "cancelar" => return Err(Quit::Back),
                "?" => println!("{help}"),
                "" => return Ok(default.into()),
                answer => return Ok(answer.into()),
            }
        }
    }

    fn confirm(&mut self, question: &str) -> Asked<bool> {
        loop {
            match self.ask(&format!("{question} y/N"), "", "y is yes; n or Enter is no.")?.to_lowercase().as_str() {
                "y" | "yes" | "s" | "si" | "sí" => return Ok(true),
                "" | "n" | "no" => return Ok(false),
                _ => println!("Answer y or n."),
            }
        }
    }

    /// Asks until `check` accepts the answer.
    fn ask_valid(&mut self, field: &str, default: &str, help: &str, check: impl Fn(&str) -> Res<()>) -> Asked<String> {
        loop {
            let answer = self.ask(field, default, help)?;
            match check(&answer) {
                Ok(()) => return Ok(answer),
                Err(error) => println!("{error}"),
            }
        }
    }

    fn choose_peer(&mut self) -> Asked<Option<String>> {
        let peers = match config::list_peers() {
            Ok(peers) if peers.is_empty() => {
                println!("There are no devices. Choose 3 to add one.");
                return Ok(None);
            }
            Ok(peers) => peers,
            Err(error) => {
                println!("{error}");
                return Ok(None);
            }
        };
        for (at, peer) in peers.iter().enumerate() {
            println!("  {}. {}  {}", at + 1, text(peer, "name"), text(peer, "ip"));
        }
        loop {
            let answer = self.ask("device", "", "A name or number of the list.")?;
            let found = peers.iter().enumerate().find(|(at, peer)| answer == (at + 1).to_string() || answer == text(peer, "name"));
            if let Some((_, peer)) = found {
                return Ok(Some(text(peer, "name").into()));
            }
            println!("It is not in the list.");
        }
    }

    fn add_peer(&mut self) -> Asked<()> {
        let Some(server) = shown(config::load()) else { return Ok(()) };
        let name = self.ask_valid("name", "", "A name for the device, such as phone.", |name| config::validate_peer_name(name).map(drop))?;
        let found = config::endpoint_suggestion(&server);
        println!("The suggested address works in your own network. From outside, use your public address or name.");
        let host = self.ask("server", text(&found, "suggestedHost"), "Address or name of this server, without http:// or port.")?;
        let port = int(&found, "suggestedPort", 51821).to_string();
        let port = self.ask_valid("port", &port, "UDP port of the server.", |port| config::validate_endpoint(&format!("{host}:{port}")).map(drop))?;
        if self.confirm(&format!("create {name} -> {host}:{port}"))? {
            command("add-peer", &[&name, &format!("{host}:{port}")]);
        }
        Ok(())
    }

    fn initialize(&mut self) -> Asked<()> {
        let listen = self.ask_valid("listen", DEFAULT_LISTEN, "Address and UDP port of the server. 0.0.0.0 is every interface.", |listen| {
            config::split_listen(listen).map(drop).ok_or_else(|| "Use address:port, e.g. 0.0.0.0:51821.".into())
        })?;
        let subnet = self.ask_valid("subnet", DEFAULT_SUBNET, "Private IPv4 network of the VPN.", |subnet| {
            config::network(subnet).filter(|net| net.is_ipv4()).map(drop).ok_or_else(|| "Use a network such as 10.77.0.0/24.".into())
        })?;
        if self.confirm("initialize")? {
            command("init", &["--listen", &listen, "--subnet", &subnet]);
        }
        Ok(())
    }

    fn step(&mut self) -> Asked<()> {
        println!("{MENU}");
        let choice = self.ask("option", "", "A number of the menu, or a word such as add, peers, ca, web, help or exit.")?.to_lowercase();
        let choice = WORDS.iter().find(|(_, words)| words.contains(&choice.as_str())).map_or(choice.as_str(), |(number, _)| number);
        match choice {
            "0" => return Err(Quit::End),
            "1" => self.initialize()?,
            "2" => command("list-peers", &[]),
            "3" => self.add_peer()?,
            "4" => command("show-ca", &[]),
            "5" | "6" | "7" => {
                let Some(name) = self.choose_peer()? else { return Ok(()) };
                match choice {
                    "5" => command("show-peer", &[&name]),
                    "6" => command("show-client", &[&name]),
                    _ if self.confirm(&format!("remove {name}"))? => command("remove-peer", &[&name]),
                    _ => {}
                }
            }
            "8" => println!("{HELP}"),
            "9" if self.confirm("start the panel here (Ctrl+C stops it)")? => command("web", &[]),
            "9" => {}
            _ => println!("Choose 0 to 9."),
        }
        Ok(())
    }

    fn talk(&mut self) {
        println!("vpn4hound-server | Enter: default | ?: help | back: cancel");
        loop {
            match self.step() {
                Ok(()) => {}
                Err(Quit::Back) => println!("Cancelled."),
                Err(Quit::End) => return println!("Bye."),
            }
        }
    }
}

fn shown<T>(result: Res<T>) -> Option<T> {
    result.inspect_err(|error| println!("Error: {error}")).ok()
}

fn command(name: &str, arguments: &[&str]) {
    let arguments: Vec<String> = arguments.iter().map(|argument| argument.to_string()).collect();
    shown(cli::run(name, &arguments));
}

pub fn chat() -> Res<()> {
    Terminal { input: io::stdin().lock() }.talk();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::Sandbox;

    #[test]
    fn a_device_is_created_and_removed() {
        let _sandbox = Sandbox::new();
        let talk = |lines: &str| Terminal { input: lines.as_bytes() }.talk();
        talk("2\n3\n5\n1\nbad\n0.0.0.0:5000\n?\nno\n\ny\nadd\nbad name\nphone\nvpn.example\n99999\n\ny\n");
        assert_eq!(text(&config::load().unwrap(), "listen"), "0.0.0.0:5000");
        assert!(config::export_peer("phone").unwrap().contains("vpn.example:5000"));
        talk("eliminar\n9\nphone\nmaybe\nn\n7\n1\nback\n5\n1\n6\nphone\n8\n4\nx\n");
        assert_eq!(config::list_peers().unwrap().len(), 1);
        talk("7\n1\nsí\nexit\n1\n");
        assert!(config::list_peers().unwrap().is_empty());
    }
}
