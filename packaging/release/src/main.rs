//! Next release version from the Conventional Commits since the last vX.Y.Z tag.
//!
//! Rules (semver, one version for both packages):
//!   BREAKING CHANGE footer or `type!:`  -> major
//!   feat                                -> minor
//!   fix, perf, build, refactor, revert  -> patch
//!   docs, test, ci, chore, style, other -> no release on their own
//! A `Release-As: X.Y.Z` footer forces that version (it must be greater than the last one).
//!
//! Prints JSON: {"previous", "version", "bump", "notes"}; "version" is null when nothing warrants a release.

use std::process::{Command, ExitCode};

use wsbuilder::{obj, Json};

type Version = [u64; 3];

const SECTIONS: [(&str, &str); 5] =
    [("breaking", "Breaking changes"), ("feat", "Features"), ("fix", "Fixes"), ("perf", "Performance"), ("other", "Other changes")];

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Bump {
    Patch,
    Minor,
    Major,
}

fn parse(version: &str) -> Option<Version> {
    let numbers = version.split('.').map(|part| part.bytes().all(|byte| byte.is_ascii_digit()).then(|| part.parse().ok())?);
    numbers.collect::<Option<Vec<u64>>>()?.try_into().ok()
}

fn show([major, minor, patch]: Version) -> String {
    format!("{major}.{minor}.{patch}")
}

struct Commit<'a> {
    sha: &'a str,
    kind: &'a str,
    scope: &'a str,
    subject: &'a str,
    bump: Option<Bump>,
    release_as: Option<Version>,
}

/// `type(scope)!: subject`, or `None` for any other first line.
fn header(line: &str) -> Option<(&str, &str, bool, &str)> {
    let (start, subject) = line.split_once(": ")?;
    let (start, is_breaking) = start.strip_suffix('!').map_or((start, false), |start| (start, true));
    let (kind, scope) = match start.strip_suffix(')') {
        Some(start) => start.split_once('(')?,
        None => (start, ""),
    };
    let is_kind = !kind.is_empty() && kind.bytes().all(|byte| byte.is_ascii_lowercase());
    (is_kind && !subject.is_empty()).then_some((kind, scope, is_breaking, subject))
}

fn classify<'a>(sha: &'a str, message: &'a str) -> Commit<'a> {
    let first = message.trim().lines().next().unwrap_or("").trim();
    let (kind, scope, is_marked, subject) = header(first).unwrap_or(("", "", false, first));
    let is_breaking = is_marked || message.lines().any(|line| line.starts_with("BREAKING CHANGE:") || line.starts_with("BREAKING-CHANGE:"));
    let release_as = message.lines().find_map(|line| {
        let (name, version) = line.split_once(':')?;
        parse(version.trim().trim_start_matches('v')).filter(|_| name.eq_ignore_ascii_case("release-as"))
    });
    let bump = match kind {
        _ if is_breaking => Some(Bump::Major),
        "feat" => Some(Bump::Minor),
        "fix" | "perf" | "build" | "refactor" | "revert" => Some(Bump::Patch),
        _ => None,
    };
    Commit { sha, kind, scope, subject, bump, release_as }
}

struct Plan {
    version: Option<Version>,
    bump: Option<Bump>,
    notes: String,
}

/// `commits` are (sha, message) pairs, newest first, made after `previous` (`None`: no release yet).
fn plan(previous: Option<Version>, commits: &[(String, String)]) -> Result<Plan, String> {
    let base = previous.unwrap_or_default();
    let commits: Vec<Commit> = commits.iter().map(|(sha, message)| classify(sha, message)).collect();
    let mut bump = commits.iter().filter_map(|commit| commit.bump).max();
    let [major, minor, patch] = base;
    let version = match commits.iter().filter_map(|commit| commit.release_as).max() {
        Some(forced) if forced <= base => return Err(format!("Release-As {} is not greater than {}", show(forced), show(base))),
        Some(forced) => {
            bump = bump.or(Some(Bump::Patch));
            Some(forced)
        }
        None => bump.map(|bump| match bump {
            Bump::Major => [major + 1, 0, 0],
            Bump::Minor => [major, minor + 1, 0],
            Bump::Patch => [major, minor, patch + 1],
        }),
    };
    let section_of = |commit: &Commit| match commit.kind {
        _ if commit.bump == Some(Bump::Major) => "breaking",
        "feat" => "feat",
        "fix" => "fix",
        "perf" => "perf",
        _ if commit.bump.is_some() => "other",
        _ => "",
    };
    let mut notes = Vec::new();
    for (section, title) in SECTIONS {
        let lines = commits.iter().filter(|commit| section_of(commit) == section).map(|commit| {
            let scope = if commit.scope.is_empty() { String::new() } else { format!("**{}:** ", commit.scope) };
            format!("- {scope}{} ({:.7})\n", commit.subject, commit.sha)
        });
        let lines: String = lines.collect();
        if !lines.is_empty() {
            notes.push(format!("## {title}\n{lines}"));
        }
    }
    Ok(Plan { version, bump, notes: notes.join("\n") })
}

fn git(arguments: &[&str]) -> Result<String, String> {
    let output = Command::new("git").args(arguments).output().map_err(|e| format!("Cannot run git: {e}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().into());
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn run() -> Result<Json, String> {
    let tags = git(&["tag", "--merged", "HEAD", "--list", "v*"])?;
    let previous = tags.lines().filter_map(|tag| parse(tag.strip_prefix('v')?)).max();
    let range = previous.map_or("HEAD".into(), |version| format!("v{}..HEAD", show(version)));
    let log = git(&["log", "--format=%H%x1f%B%x1e", &range])?;
    let commits: Vec<(String, String)> =
        log.split('\x1e').filter_map(|record| record.trim().split_once('\x1f')).map(|(sha, message)| (sha.into(), message.into())).collect();
    let plan = plan(previous, &commits)?;
    let version = |version: Option<Version>| version.map_or(Json::Null, |version| show(version).into());
    let bump = plan.bump.map_or(Json::Null, |bump| ["patch", "minor", "major"][bump as usize].into());
    Ok(obj! { "previous" => version(previous), "version" => version(plan.version), "bump" => bump, "notes" => plan.notes })
}

fn main() -> ExitCode {
    match run() {
        Ok(plan) => {
            println!("{}", plan.dump_indent(2));
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(previous: &str, messages: &[&str]) -> Result<Plan, String> {
        let commits: Vec<_> = messages.iter().enumerate().map(|(at, message)| (format!("{at:040x}"), message.to_string())).collect();
        plan(parse(previous), &commits)
    }

    fn next(previous: &str, messages: &[&str]) -> Option<String> {
        after(previous, messages).unwrap().version.map(show)
    }

    #[test]
    fn the_first_release_starts_from_zero() {
        assert_eq!(next("", &["fix: a"]).unwrap(), "0.0.1");
        assert_eq!(next("", &["feat: a", "fix: b"]).unwrap(), "0.1.0");
    }

    #[test]
    fn the_highest_change_type_decides() {
        for (message, expected) in [
            ("fix(cli): x", "1.2.4"), ("perf: x", "1.2.4"), ("build(server): x", "1.2.4"), ("feat(crypto): x", "1.3.0"),
            ("feat!: x", "2.0.0"), ("refactor(server)!: x", "2.0.0"), ("fix: x\n\nBREAKING CHANGE: wire format", "2.0.0"),
        ] {
            assert_eq!(next("1.2.3", &["fix: other", message]).unwrap(), expected, "{message}");
        }
    }

    #[test]
    fn docs_tests_and_ci_alone_do_not_release() {
        let plan = after("1.2.3", &["docs: x", "test: y", "ci: z", "chore: w", "Merge branch 'x'", "Fix: x", "feat:x"]).unwrap();
        assert!(plan.version.is_none() && plan.bump.is_none() && plan.notes.is_empty());
    }

    #[test]
    fn a_footer_forces_a_greater_version() {
        assert_eq!(next("0.4.0", &["chore: go stable\n\nRelease-As: 1.0.0"]).unwrap(), "1.0.0");
        assert!(after("1.0.0", &["feat: x\n\nRelease-As: 0.9.0"]).is_err());
    }

    #[test]
    fn notes_group_changes_by_type() {
        let notes = after("1.0.0", &["feat(server): icon", "fix(cli): socks", "feat!: new handshake", "docs: readme"]).unwrap().notes;
        let at = |text: &str| notes.find(text).unwrap();
        assert!(at("## Breaking changes") < at("## Features") && at("## Features") < at("## Fixes"));
        assert!(notes.contains("- **server:** icon (0000000)") && !notes.contains("readme"));
    }
}
