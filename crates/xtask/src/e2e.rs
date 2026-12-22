use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::programs::{find_in_path, is_executable};

type Result<T = ()> = std::result::Result<T, String>;

const OS: &str = std::env::consts::OS;

pub fn run(rattleyard: &Path) -> Result {
    let dirs = Dirs::find()?;
    let ry = |args: &[&str]| {
        let mut command = Command::new(rattleyard);
        command.args(args);
        command
    };

    // Nothing here starts an installed program: they are other people's, and
    // the compatibility workflow does that on a machine of its own.
    step("search");
    check(
        stdout(&mut ry(&["search", "jq"]))?.contains("rjq"),
        "search does not find rjq",
    )?;
    if OS != "linux" {
        println!("\nRattle programs run on Linux only, so there is nothing to install on {OS}.");
        return Ok(());
    }

    step("archive with one program");
    status(&mut ry(&["install", "rjq", "--yes"]))?;
    let rjq = dirs.bin.join("rjq");
    check(is_executable(&rjq), "rjq is not in the bin directory")?;
    check(stdout(&mut ry(&["list"]))?.contains("rjq"), "rjq is not listed")?;

    step("update");
    let receipt = dirs.data.join("receipts").join("rjq.toml");
    write(&receipt, &with_version(&read(&receipt)?, "0.0.1"))?;
    status(&mut ry(&["update", "rjq", "--yes"]))?;
    check(is_executable(&rjq), "rjq is gone after the update")?;
    check(
        !read(&receipt)?.contains("\"0.0.1\""),
        "the update did not change the version",
    )?;

    step("bare program");
    status(&mut ry(&["install", "gz", "--yes"]))?;
    let gz = dirs.bin.join("gz");
    check(is_executable(&gz), "gz is not in the bin directory")?;

    step("windowed app");
    status(&mut ry(&["install", "mojian", "--yes"]))?;
    let desktop_entry = dirs.menu.join("rattleyard-mojian.desktop");
    check(desktop_entry.is_file(), "no launcher")?;
    if find_in_path("desktop-file-validate").is_some() {
        status(Command::new("desktop-file-validate").arg(&desktop_entry))?;
    }
    let program = read(&desktop_entry)?
        .lines()
        .find_map(|line| line.strip_prefix("Exec=\"")?.strip_suffix('"').map(PathBuf::from));
    check(
        program.is_some_and(|p| is_executable(&p)),
        "the launcher does not point to a program",
    )?;

    if in_ci() {
        step("replace and restore");
        // gz, though it only covers a part of gzip: every Linux has gzip, not every one has jq.
        touch(&home()?.join(".bashrc"))?;
        let bash = find_in_path("bash").ok_or("bash is not on PATH")?;
        status(ry(&["replace", "gz", "--yes"]).env("SHELL", &bash))?;
        check(gzip_opens(&gz), "gzip does not open gz")?;
        status(ry(&["restore", "gz"]).env("SHELL", &bash))?;
        check(!gzip_opens(&gz), "gzip was not given back")?;
    }

    step("uninstall");
    for app in ["rjq", "gz", "mojian"] {
        status(&mut ry(&["uninstall", app, "--yes"]))?;
    }
    let leftovers = [
        rjq,
        gz,
        desktop_entry,
        dirs.data.join("apps").join("rjq"),
        dirs.data.join("apps").join("mojian"),
        receipt,
    ];
    for left in leftovers {
        check(
            left.symlink_metadata().is_err(),
            &format!("{} is still there", left.display()),
        )?;
    }

    step("molt");
    let found = stdout(&mut ry(&["molt"]))?;
    check(contains_ci(&found, "gzip"), "molt finds nothing")?;

    step("output that nobody reads to the end");
    close_after_lines(&mut ry(&["molt"]), 0)?;
    close_after_lines(&mut ry(&["search", "a"]), 1)?;

    println!("\nAll of it works.");
    Ok(())
}

struct Dirs {
    data: PathBuf,
    bin: PathBuf,
    menu: PathBuf,
}

impl Dirs {
    fn find() -> Result<Dirs> {
        if let Some(data) = std::env::var_os("RATTLEYARD_HOME")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
        {
            return Ok(Dirs {
                bin: data.join("bin"),
                menu: data.join("applications"),
                data,
            });
        }
        let home = home()?;
        Ok(Dirs {
            data: home.join(".local/share/rattleyard"),
            bin: home.join(".local/bin"),
            menu: home.join(".local/share/applications"),
        })
    }
}

fn step(name: &str) {
    println!("\n== {name}");
}

fn check(ok: bool, failure: &str) -> Result {
    if ok { Ok(()) } else { Err(failure.to_string()) }
}

fn status(command: &mut Command) -> Result {
    let status = command.status().map_err(|e| format!("{command:?}: {e}"))?;
    check(status.success(), &format!("{command:?} failed: {status}"))
}

fn stdout(command: &mut Command) -> Result<String> {
    let output = command
        .stderr(Stdio::inherit())
        .output()
        .map_err(|e| format!("{command:?}: {e}"))?;
    check(
        output.status.success(),
        &format!("{command:?} failed: {}", output.status),
    )?;
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn close_after_lines(command: &mut Command, lines: usize) -> Result {
    let mut child = command
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("{command:?}: {e}"))?;
    let pipe = child.stdout.take().ok_or("no pipe to the command's output")?;
    for line in BufReader::new(pipe).lines().take(lines) {
        println!("{}", line.map_err(|e| e.to_string())?);
    }
    let status = child.wait().map_err(|e| e.to_string())?;
    check(
        status.success(),
        &format!("{command:?} failed when its output was closed: {status}"),
    )
}

/// What a new Bash would run for `gzip`, without running it.
fn gzip_opens(gz: &Path) -> bool {
    Command::new("bash")
        .args(["-ic", "type gzip"])
        .stderr(Stdio::null())
        .output()
        .is_ok_and(|out| String::from_utf8_lossy(&out.stdout).contains(&*gz.to_string_lossy()))
}

fn with_version(receipt: &str, version: &str) -> String {
    receipt
        .split_inclusive('\n')
        .map(|line| match line.strip_prefix("version = ") {
            Some(rest) => format!(
                "version = \"{version}\"{}",
                &rest[rest.trim_end_matches(['\r', '\n']).len()..]
            ),
            None => line.to_string(),
        })
        .collect()
}

fn contains_ci(haystack: &str, needle: &str) -> bool {
    haystack.to_lowercase().contains(&needle.to_lowercase())
}

fn in_ci() -> bool {
    std::env::var_os("CI").is_some_and(|v| !v.is_empty())
}

fn env(name: &str) -> Result<String> {
    std::env::var(name).map_err(|_| format!("{name} is not set"))
}

fn home() -> Result<PathBuf> {
    env(if OS == "windows" { "USERPROFILE" } else { "HOME" }).map(PathBuf::from)
}

fn read(path: &Path) -> Result<String> {
    std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

fn write(path: &Path, text: &str) -> Result {
    std::fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}

fn touch(path: &Path) -> Result {
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map(drop)
        .map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fakes_an_old_version_in_every_version_line() {
        let receipt = "name = \"ripgrep\"\nversion = \"14.1.1\"\r\n[asset]\nversion = 2\nurl = \"x\"";
        assert_eq!(
            with_version(receipt, "0.0.1"),
            "name = \"ripgrep\"\nversion = \"0.0.1\"\r\n[asset]\nversion = \"0.0.1\"\nurl = \"x\""
        );
    }
}
