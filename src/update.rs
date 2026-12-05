use crate::task::{TaskyError, TaskyResult};
use std::cmp::Ordering;
use std::ffi::{OsStr, OsString};
use std::process::Command;

const PACKAGE: &str = "tasky-cli";

/// Update tasky-cli to the latest version published on crates.io.
///
/// With `check_only`, only reports the current and latest versions without
/// installing anything. The installer can be overridden for testing with the
/// `TASKY_CARGO` environment variable.
pub fn update(check_only: bool) -> TaskyResult<()> {
    let current = env!("CARGO_PKG_VERSION");
    let cargo = cargo_command();

    if check_only {
        println!("Current version: {current}");
        let latest = latest_version(&cargo)?;
        println!("Latest version:  {latest}");
        if compare_versions(&latest, current) == Some(Ordering::Greater) {
            println!("An update is available. Run `tasky-cli update` to install it.");
        } else {
            println!("tasky-cli is up to date.");
        }
        return Ok(());
    }

    match latest_version(&cargo) {
        Ok(latest) => {
            println!("Current version: {current}");
            println!("Latest version:  {latest}");
            if compare_versions(&latest, current) != Some(Ordering::Greater) {
                println!("tasky-cli is already up to date.");
                return Ok(());
            }
        }
        Err(err) => {
            eprintln!("warning: could not check the latest version: {err}");
        }
    }

    install_latest(&cargo)
}

fn cargo_command() -> OsString {
    std::env::var_os("TASKY_CARGO").unwrap_or_else(|| OsString::from("cargo"))
}

fn latest_version(cargo: &OsStr) -> TaskyResult<String> {
    let output = Command::new(cargo)
        .args(["search", PACKAGE, "--limit", "1"])
        .output()
        .map_err(|err| {
            if err.kind() == std::io::ErrorKind::NotFound {
                TaskyError::CargoNotFound
            } else {
                TaskyError::UpdateFailed(err.to_string())
            }
        })?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let message = stderr.trim();
        return Err(TaskyError::UpdateFailed(if message.is_empty() {
            "`cargo search` failed".to_string()
        } else {
            format!("`cargo search` failed: {message}")
        }));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    parse_search_output(&stdout).ok_or_else(|| {
        TaskyError::UpdateFailed(format!(
            "could not find {PACKAGE} in the crates.io search results"
        ))
    })
}

/// Extract the published version from `cargo search tasky-cli --limit 1` output.
fn parse_search_output(text: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let (name, rest) = line.split_once('=')?;
        if name.trim() != PACKAGE {
            return None;
        }
        let value = rest.split('#').next()?.trim().trim_matches('"');
        parse_semver(value).map(|_| value.to_string())
    })
}

fn parse_semver(version: &str) -> Option<(u64, u64, u64)> {
    let core = version.split(['-', '+']).next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

fn compare_versions(a: &str, b: &str) -> Option<Ordering> {
    parse_semver(a)?.partial_cmp(&parse_semver(b)?)
}

#[cfg(not(windows))]
fn install_latest(cargo: &OsStr) -> TaskyResult<()> {
    println!("Installing the latest version with cargo...");
    let status = Command::new(cargo)
        .args(["install", PACKAGE, "--force"])
        .status()
        .map_err(|err| {
            if err.kind() == std::io::ErrorKind::NotFound {
                TaskyError::CargoNotFound
            } else {
                TaskyError::UpdateFailed(err.to_string())
            }
        })?;

    if !status.success() {
        return Err(TaskyError::UpdateFailed(format!(
            "`cargo install {PACKAGE} --force` exited with {status}"
        )));
    }

    println!("tasky-cli updated. Restart your shell if the version did not change.");
    Ok(())
}

#[cfg(windows)]
fn install_latest(cargo: &OsStr) -> TaskyResult<()> {
    use std::os::windows::process::CommandExt;

    // Windows locks the running executable, so `cargo install --force` cannot
    // replace it while this process is alive. Hand the install to a detached
    // PowerShell process that waits briefly, then installs after we exit.
    const DETACHED_PROCESS: u32 = 0x0000_0008;
    const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;

    let log = std::env::temp_dir().join(format!("tasky-update-{}.log", std::process::id()));
    let script = format!(
        "Start-Sleep -Milliseconds 750; & '{}' install {} --force *> '{}'; exit $LASTEXITCODE",
        escape_powershell(cargo.to_string_lossy().as_ref()),
        PACKAGE,
        escape_powershell(log.to_string_lossy().as_ref())
    );

    Command::new("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            &script,
        ])
        .creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP)
        .spawn()
        .map_err(|err| TaskyError::UpdateFailed(format!("could not start installer: {err}")))?;

    println!("Update scheduled. It will finish after this process exits.");
    println!("Installer log: {}", log.display());
    Ok(())
}

#[cfg(windows)]
fn escape_powershell(value: &str) -> String {
    value.replace('\'', "''")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_cargo_search_output() {
        let output = "tasky-cli = \"0.5.1\"    # An advanced, production-grade to-do list CLI\n";
        assert_eq!(parse_search_output(output), Some("0.5.1".to_string()));
    }

    #[test]
    fn ignores_other_packages_and_garbage() {
        let output = "other = \"9.9.9\"\nnot a search result\ntasky-cli = \"1.2.3\"\n";
        assert_eq!(parse_search_output(output), Some("1.2.3".to_string()));
    }

    #[test]
    fn rejects_missing_or_invalid_versions() {
        assert_eq!(parse_search_output("nothing here"), None);
        assert_eq!(parse_search_output("tasky-cli = \"not-a-version\""), None);
    }

    #[test]
    fn compares_semver_cores() {
        assert_eq!(compare_versions("0.5.1", "0.5.0"), Some(Ordering::Greater));
        assert_eq!(compare_versions("0.5.1", "0.5.1"), Some(Ordering::Equal));
        assert_eq!(compare_versions("0.4.9", "0.5.0"), Some(Ordering::Less));
        assert_eq!(
            compare_versions("1.0.0-beta.1", "1.0.0"),
            Some(Ordering::Equal)
        );
    }
}
