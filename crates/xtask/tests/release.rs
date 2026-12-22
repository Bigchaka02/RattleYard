//! .github/workflows/release.yml, with a stand-in for `cargo`: the files it
//! packs are the ones that site/install.sh and the self-updater look for.

#![cfg(all(target_os = "linux", target_arch = "x86_64"))]

use rattleyard_core::assets::Asset;
use rattleyard_core::platform::{Arch, Os, Platform};
use rattleyard_core::self_update;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// `cargo build` makes a program that says which build it is; `cargo xtask
/// packages` a package of each kind. `sudo` does nothing.
const CARGO: &str = r#"#!/usr/bin/env bash
case "$*" in
  *--no-default-features*) out=target/cli/x86_64-unknown-linux-musl/release edition=commands ;;
  build*) out=target/x86_64-unknown-linux-gnu/release edition=window ;;
  "xtask packages v1.2.3 x86_64-unknown-linux-gnu "*" dist") touch dist/rattleyard.deb dist/rattleyard.rpm; exit ;;
  *) echo "unexpected: $*" >&2; exit 9 ;;
esac
mkdir -p "$out"
printf '#!/bin/sh\n# %s\necho "rattleyard 1.2.3"\n' "$edition" > "$out/rattleyard"
chmod +x "$out/rattleyard"
"#;

/// Hands out the files in `$DIST` as those of the release v1.2.3.
const CURL: &str = r#"#!/usr/bin/env bash
base=https://github.com/Bigchaka02/RattleYard/releases/download/v1.2.3/
for a in "$@"; do case "$a" in "$base"*) name=${a#"$base"} ;; esac; out=$a; done
cp "$DIST/$name" "$out"
"#;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

struct Folder(PathBuf);

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

impl Folder {
    fn new(tag: &str) -> Folder {
        let dir = std::env::temp_dir().join(format!("rattleyard-release-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("bin")).unwrap();
        for (name, text) in [
            ("cargo", CARGO),
            ("curl", CURL),
            ("sudo", "#!/bin/sh\n"),
            ("gh", "#!/bin/sh\nexit 1\n"),
        ] {
            let program = dir.join("bin").join(name);
            std::fs::write(&program, text).unwrap();
            std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        Folder(dir)
    }

    fn run(&self, shell: &str, script: &Path, env: &[(&str, &str)]) -> Output {
        Command::new(shell)
            .arg("-e")
            .arg(script)
            .current_dir(&self.0)
            .env(
                "PATH",
                format!("{}:{}", self.0.join("bin").display(), std::env::var("PATH").unwrap()),
            )
            .env("DIST", self.0.join("dist"))
            .env("GITHUB_OUTPUT", self.0.join("output"))
            .env("GITHUB_ENV", self.0.join("env"))
            .env("GITHUB_REPOSITORY", "owner/repo")
            .env("RUNNER_TEMP", &self.0)
            .envs(env.iter().copied())
            .output()
            .unwrap()
    }

    fn step(&self, name: &str, env: &[(&str, &str)]) -> Output {
        let file = std::fs::read_to_string(root().join(".github/workflows/release.yml")).unwrap();
        let code = file.split(&format!("- name: {name}\n")).nth(1).expect(name);
        let code: String = code
            .split("run: |\n")
            .nth(1)
            .expect("a script")
            .lines()
            .take_while(|l| l.is_empty() || l.starts_with("          "))
            .map(|l| format!("{}\n", l.strip_prefix("          ").unwrap_or(l)))
            .collect();
        let script = self.0.join("step.sh");
        std::fs::write(&script, code).unwrap();
        self.run("bash", &script, env)
    }
}

fn said(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

#[test]
fn the_install_script_and_the_updater_find_the_files_of_a_release() {
    let dir = Folder::new("files");
    for name in ["README.md", "LICENSE", "NOTICE.md"] {
        std::fs::write(dir.0.join(name), "x\n").unwrap();
    }
    for step in ["Build", "Package"] {
        let out = dir.step(step, &[("TAG", "v1.2.3")]);
        assert!(out.status.success(), "{step}: {}", said(&out));
    }

    // The static program with only the commands.
    let home = dir.0.join("home");
    let out = dir.run(
        "sh",
        &root().join("site/install.sh"),
        &[
            ("HOME", home.to_str().unwrap()),
            ("RATTLEYARD_VERSION", "1.2.3"),
            ("RATTLEYARD_NO_MODIFY_PATH", "1"),
            ("RATTLEYARD_HOME", ""),
        ],
    );
    assert!(out.status.success(), "{}", said(&out));
    let installed = std::fs::read_to_string(home.join(".local/bin/rattleyard")).unwrap();
    assert!(installed.contains("# commands"), "{installed}");

    let mut names: Vec<String> = std::fs::read_dir(dir.0.join("dist"))
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    let sums = std::fs::read_to_string(dir.0.join("dist/SHA256SUMS")).unwrap();
    for name in names.iter().filter(|n| !n.ends_with(".sha256") && *n != "SHA256SUMS") {
        assert!(sums.contains(&format!("  {name}\n")), "{name} is not in SHA256SUMS");
    }

    // The app with its window.
    let assets: Vec<Asset> = names
        .into_iter()
        .map(|name| Asset {
            url: format!("https://github.com/Bigchaka02/RattleYard/releases/download/v1.2.3/{name}"),
            name,
            size: 1,
            digest: None,
        })
        .collect();
    let linux = Platform {
        os: Os::Linux,
        arch: Arch::X86_64,
    };
    let app = &self_update::own_download(&assets, linux).unwrap().name;
    assert_eq!(app, "rattleyard-v1.2.3-x86_64-unknown-linux-gnu.tar.gz");
    let cli: Vec<_> = assets
        .iter()
        .filter(|a| self_update::is_cli_download(&a.name))
        .collect();
    assert_eq!(cli.len(), 2, "one download and its checksum: {cli:?}");
}

/// Nothing in the committed index was ever scanned, so it never goes into a
/// program that people download.
#[test]
fn a_release_stops_without_a_published_index() {
    let dir = Folder::new("index");
    let stops = |why: &str| {
        let out = dir.step("Fetch the published index", &[("PRIVATE", "false")]);
        assert!(!out.status.success());
        assert!(said(&out).contains(why), "{}", said(&out));
        assert!(!dir.0.join("env").exists(), "no index is named for the build");
    };
    stops("No index is published. Run the Registry workflow first.");

    // Published, but not by the Registry workflow on main.
    std::fs::create_dir(dir.0.join(".github")).unwrap();
    std::fs::write(dir.0.join(".github/registry-file.sh"), "echo x > \"$2\"\n").unwrap();
    std::fs::write(dir.0.join("bin/gh"), "#!/bin/sh\n[ \"$1\" = release ]\n").unwrap();
    stops("not attested by the Registry workflow on main");

    let private = dir.step("Fetch the published index", &[("PRIVATE", "true")]);
    assert!(
        private.status.success(),
        "GitHub attests nothing there: {}",
        said(&private)
    );
    let env = std::fs::read_to_string(dir.0.join("env")).unwrap();
    assert!(
        env.starts_with("RATTLEYARD_INDEX=/") && env.ends_with("/index.json\n"),
        "{env}"
    );
}

#[test]
fn a_tag_must_be_the_version_in_cargo_toml() {
    let dir = Folder::new("tag");
    std::fs::copy(root().join("Cargo.toml"), dir.0.join("Cargo.toml")).unwrap();
    let check = |kind, name| {
        dir.step(
            "Check the version",
            &[("GITHUB_REF_TYPE", kind), ("GITHUB_REF_NAME", name)],
        )
    };

    assert!(check("branch", "main").status.success());
    let output = std::fs::read_to_string(dir.0.join("output")).unwrap();
    let tag = output.trim().strip_prefix("tag=").unwrap().to_string();
    let cargo = std::fs::read_to_string(root().join("Cargo.toml")).unwrap();
    assert!(
        cargo.contains(&format!("[workspace.package]\nversion = \"{}\"\n", &tag[1..])),
        "{tag}"
    );

    assert!(check("tag", &tag).status.success());
    let wrong = check("tag", "v99.0.0");
    assert!(!wrong.status.success());
    assert!(
        said(&wrong).contains("is not the version in Cargo.toml"),
        "{}",
        said(&wrong)
    );
}
