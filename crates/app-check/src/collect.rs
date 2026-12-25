//! Which files of a repository Claude reads, within a budget.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// About 70,000 tokens of source. Claude Haiku 5.5's tokenizer counts about
/// 2.5 characters of code a token, and a prompt over 100,000 tokens costs
/// five times as much.
pub const BUDGET: usize = 170_000;
/// The most prompts of [`BUDGET`] an app's files that matter are spread over.
pub const MAX_PROMPTS: usize = 3;
/// A single file larger than this is listed but not read.
const MAX_FILE: usize = 300_000;

/// Text in code that touches the network, other programs, the file system
/// outside the app's own data, or hides what it does.
const RISKY: [&str; 39] = [
    "Command::new",
    "process::Command",
    "std::net",
    "TcpStream",
    "UdpSocket",
    "reqwest",
    "ureq",
    "hyper",
    "curl",
    "include_bytes!",
    "include_str!",
    "base64",
    "from_utf8",
    "unsafe",
    "libc::",
    "dlopen",
    "libloading",
    "env::var",
    "home_dir",
    ".ssh",
    "autostart",
    "crontab",
    "LaunchAgents",
    "CurrentVersion\\\\Run",
    "set_permissions",
    "ptrace",
    "self_update",
    "download",
    "upload",
    "webhook",
    "keyring",
    "cookies",
    "wallet",
    "xor",
    "extern \"",
    "subprocess",
    "os.system",
    "urllib",
    "eval(",
];

/// Source files: Rattle in its own syntax and in its Rust dialect, the C that
/// an app can be joined with, and the Python that its build can run.
pub const SOURCE: [&str; 7] = ["rt", "rs", "c", "h", "cc", "cpp", "py"];

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Priority {
    /// Runs at build or install time, or says how releases are built. The
    /// README too, for what it claims about the app and its proofs.
    Build,
    /// A procedural macro: runs inside the compiler.
    Macro,
    /// Source code with some of [`RISKY`].
    Risky(std::cmp::Reverse<usize>),
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct File {
    pub path: String,
    pub text: String,
    pub priority: Priority,
}

#[derive(Serialize, Deserialize)]
pub struct Collected {
    /// The files for each prompt, each within [`BUDGET`].
    pub prompts: Vec<Vec<File>>,
    /// Files that matter which did not fit or could not be read.
    pub missed: Vec<String>,
    /// Ordinary source files left out to stay in budget.
    pub left_out: usize,
    /// Files that are compiled programs or libraries, which nobody can read.
    #[serde(default)]
    pub compiled: Vec<String>,
}

impl Collected {
    pub fn files(&self) -> impl Iterator<Item = &File> {
        self.prompts.iter().flatten()
    }
}

/// The files of `root` worth reading.
pub fn collect(root: &Path) -> Collected {
    let Tree { files: paths, links } = walk(root);
    let macro_dirs = macro_dirs(root, &paths);
    let compiled = compiled(root, &paths);
    let mut found = Vec::new();
    let mut missed: Vec<String> = unread_links(root, &links, &macro_dirs)
        .into_iter()
        .map(|l| format!("{l} (a link)"))
        .collect();
    for rel in paths {
        let name = rel.to_string_lossy().replace('\\', "/");
        let script = is_script(root, &rel).then_some(Priority::Build);
        let Some(priority) = priority(&rel, &macro_dirs).or(script) else {
            continue;
        };
        match std::fs::read(root.join(&rel)) {
            Ok(bytes) if bytes.len() > MAX_FILE => missed.push(format!("{name} (too large)")),
            Ok(bytes) => match String::from_utf8(bytes) {
                Ok(text) => {
                    let priority = match priority {
                        Priority::Other if !is_test(&rel) => {
                            let hits = RISKY.iter().filter(|r| text.contains(*r)).count();
                            if hits > 0 {
                                Priority::Risky(std::cmp::Reverse(hits))
                            } else {
                                Priority::Other
                            }
                        }
                        p => p,
                    };
                    found.push(File {
                        path: name,
                        text,
                        priority,
                    });
                }
                Err(_) => missed.push(format!("{name} (not text)")),
            },
            Err(e) => missed.push(format!("{name} ({e})")),
        }
    }
    found.sort_by(|a, b| a.priority.cmp(&b.priority).then_with(|| a.path.cmp(&b.path)));
    let mut prompts: Vec<(usize, Vec<File>)> = vec![(0, Vec::new())];
    let mut left_out = 0;
    for f in found {
        let size = f.text.len();
        if let Some((used, files)) = prompts.iter_mut().find(|(used, _)| used + size <= BUDGET) {
            *used += size;
            files.push(f);
        } else if f.priority == Priority::Other {
            left_out += 1;
        } else if prompts.len() < MAX_PROMPTS && size <= BUDGET {
            prompts.push((size, vec![f]));
        } else {
            missed.push(format!("{} (over the budget)", f.path));
        }
    }
    let prompts = prompts
        .into_iter()
        .map(|(_, files)| files)
        .filter(|files| !files.is_empty())
        .collect();
    Collected {
        prompts,
        missed,
        left_out,
        compiled,
    }
}

/// The programs and libraries among `paths` that are compiled already, told
/// by how the file starts. A release should come from the source instead.
pub fn compiled(root: &Path, paths: &[PathBuf]) -> Vec<String> {
    let kind = |start: &[u8]| match start {
        [0x7f, b'E', b'L', b'F', ..] => Some("Linux"),
        [b'M', b'Z', ..] => Some("Windows"),
        [0xcf | 0xce, 0xfa, 0xed, 0xfe, ..] | [0xca, 0xfe, 0xba, 0xbe, ..] => Some("macOS"),
        [0, b'a', b's', b'm', ..] => Some("WebAssembly"),
        b"!<arch>\n" => Some("static library"),
        _ => None,
    };
    paths
        .iter()
        .filter_map(|p| Some((p, kind(&start(&root.join(p))?)?)))
        .map(|(p, kind)| format!("{} ({kind})", p.to_string_lossy().replace('\\', "/")))
        .collect()
}

/// A script that has no extension to say so.
pub fn is_script(root: &Path, rel: &Path) -> bool {
    rel.extension().is_none() && start(&root.join(rel)).is_some_and(|s| s.starts_with(b"#!"))
}

/// The first bytes of a file.
fn start(file: &Path) -> Option<Vec<u8>> {
    let mut start = Vec::new();
    let file = std::fs::File::open(file).ok()?;
    std::io::Read::read_to_end(&mut std::io::Read::take(file, 8), &mut start).ok()?;
    Some(start)
}

/// Test code, which is not in the programs people install: read when it
/// fits, never at the cost of code that is.
fn is_test(rel: &Path) -> bool {
    let name = rel
        .file_name()
        .map(|n| n.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let stem = name.split('.').next().unwrap_or_default();
    let python = name.ends_with(".py") && (stem.starts_with("test_") || stem.ends_with("_test"));
    python || stem == "tests" || stem.ends_with("_tests") || rel.components().any(|c| c.as_os_str() == "tests")
}

/// The folders of proc-macro crates among `paths`.
pub fn macro_dirs(root: &Path, paths: &[PathBuf]) -> Vec<PathBuf> {
    paths
        .iter()
        .filter(|p| p.file_name().is_some_and(|n| n == "Cargo.toml"))
        .filter(|p| {
            std::fs::read_to_string(root.join(p)).is_ok_and(|t| {
                t.lines().any(|l| {
                    l.replace(' ', "").starts_with("proc-macro=true") || l.replace(' ', "") == "proc_macro=true"
                })
            })
        })
        .filter_map(|p| p.parent().map(Path::to_path_buf))
        .collect()
}

#[derive(Default)]
pub struct Tree {
    pub files: Vec<PathBuf>,
    pub links: Vec<PathBuf>,
}

/// Every file and symbolic link under `root`, relative to it, leaving out
/// version control.
pub fn walk(root: &Path) -> Tree {
    let mut tree = Tree::default();
    walk_in(root, root, &mut tree);
    tree
}

fn walk_in(root: &Path, dir: &Path, tree: &mut Tree) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let mut entries: Vec<_> = entries.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let path = e.path();
        let Ok(kind) = e.file_type() else { continue };
        if kind.is_dir() {
            if e.file_name() != ".git" {
                walk_in(root, &path, tree);
            }
        } else if let Ok(rel) = path.strip_prefix(root) {
            let list = if kind.is_symlink() {
                &mut tree.links
            } else {
                &mut tree.files
            };
            list.push(rel.to_path_buf());
        }
    }
}

pub fn unread_links(root: &Path, links: &[PathBuf], macro_dirs: &[PathBuf]) -> Vec<String> {
    let Ok(canonical) = root.canonicalize() else {
        return Vec::new();
    };
    let is_read = |link: &Path| {
        root.join(link).canonicalize().is_ok_and(|to| {
            to.strip_prefix(&canonical)
                .is_ok_and(|rel| !rel.starts_with(".git") && (to.is_dir() || priority(rel, macro_dirs).is_some()))
        })
    };
    links
        .iter()
        .filter(|l| priority(l, macro_dirs).is_some() && !is_read(l))
        .map(|l| l.to_string_lossy().replace('\\', "/"))
        .collect()
}

/// How much a file matters, or `None` when it is not worth reading.
pub fn priority(rel: &Path, macro_dirs: &[PathBuf]) -> Option<Priority> {
    let name = rel.file_name()?.to_string_lossy().to_lowercase();
    let path = rel.to_string_lossy().replace('\\', "/").to_lowercase();
    let ext = rel
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let build = (name == "build.rs" && !rel.components().any(|c| c.as_os_str() == "src"))
        || name == "cargo.toml"
        || matches!(name.as_str(), "build" | "workspace")
        || name.ends_with(".bazel")
        || name == ".bazelrc"
        || name == "makefile"
        || name == "justfile"
        || name.starts_with("rust-toolchain")
        || path.starts_with(".cargo/")
        || path.contains("/.cargo/")
        || (path.starts_with(".github/workflows/") && matches!(ext.as_str(), "yml" | "yaml"))
        || matches!(ext.as_str(), "bzl" | "sh" | "ps1" | "bash" | "bat" | "cmd")
        || (path.starts_with("readme") && !path.contains('/'))
        || (name.starts_with("install") && (ext == "py" || !SOURCE.contains(&ext.as_str())));
    if build {
        return Some(Priority::Build);
    }
    if !SOURCE.contains(&ext.as_str()) {
        return None;
    }
    if macro_dirs.iter().any(|d| rel.starts_with(d)) {
        return Some(Priority::Macro);
    }
    Some(Priority::Other)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo(files: &[(&str, &str)]) -> PathBuf {
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("app-check-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for (path, text) in files {
            let p = dir.join(path);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        }
        dir
    }

    #[test]
    fn build_scripts_and_macros_come_first_then_risky_code() {
        let dir = repo(&[
            ("Cargo.toml", "[package]\nname = \"tool\""),
            ("build.rs", "fn main() {}"),
            ("macros/Cargo.toml", "[lib]\nproc-macro = true"),
            ("macros/src/lib.rs", "// macro"),
            ("src/BUILD.bazel", "rattle_binary(name = \"tool\")"),
            ("src/main.rs", "fn main() {}"),
            (
                "src/net.rt",
                "use std::net::TcpStream; fn f() { Command::new(\"sh\"); }",
            ),
            ("README.md", "# tool"),
            (".git/config", "[core]"),
            ("src/target/x.rs", "fn x() {}"),
        ]);
        let c = collect(&dir);
        let order: Vec<&str> = c.files().map(|f| f.path.as_str()).collect();
        assert_eq!(
            order,
            [
                "Cargo.toml",
                "README.md",
                "build.rs",
                "macros/Cargo.toml",
                "src/BUILD.bazel",
                "macros/src/lib.rs",
                "src/net.rt",
                "src/main.rs",
                "src/target/x.rs"
            ]
        );
        assert!(c.missed.is_empty() && c.left_out == 0);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_rust_file_that_was_not_read_is_named() {
        let big = "x".repeat(MAX_FILE + 1);
        let dir = repo(&[("src/main.rs", big.as_str()), ("src/latin.rs", "")]);
        std::fs::write(dir.join("src/latin.rs"), b"// caf\xe9\n").unwrap();
        let c = collect(&dir);
        assert_eq!(c.missed, ["src/latin.rs (not text)", "src/main.rs (too large)"]);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[cfg(unix)]
    #[test]
    fn a_link_to_text_nobody_reads_is_named() {
        let dir = repo(&[
            ("docs/net.txt", "use std::net::TcpStream;"),
            ("shared/util.rs", "fn util() {}"),
            ("src/main.rs", "fn main() {}"),
        ]);
        for (to, link) in [
            ("../docs/net.txt", "net.rs"),
            ("../shared/util.rs", "util.rs"),
            ("/etc/hostname", "out.rs"),
        ] {
            std::os::unix::fs::symlink(to, dir.join("src").join(link)).unwrap();
        }
        let c = collect(&dir);
        assert_eq!(c.missed, ["src/net.rs (a link)", "src/out.rs (a link)"]);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn an_install_script_is_build_code_and_a_rust_module_named_install_is_not() {
        for script in ["install", "install.sh", "installer.ps1", "scripts/install.py"] {
            assert_eq!(priority(Path::new(script), &[]), Some(Priority::Build), "{script}");
        }
        assert_eq!(priority(Path::new("src/update/install.rs"), &[]), Some(Priority::Other));
    }

    #[test]
    fn a_build_script_is_build_code_and_a_rust_module_named_build_is_not() {
        for script in ["build.rs", "crates/core/build.rs", "vendor/foo/build.rs"] {
            assert_eq!(priority(Path::new(script), &[]), Some(Priority::Build), "{script}");
        }
        for module in ["src/config/build.rs", "crates/core/src/build.rs"] {
            assert_eq!(priority(Path::new(module), &[]), Some(Priority::Other), "{module}");
        }
    }

    #[test]
    fn python_scripts_are_read_and_compiled_files_are_named() {
        let root = repo(&[
            ("tools/pack.py", "import subprocess"),
            ("tools/test_pack.py", "import subprocess"),
            ("dist/app", "\x7fELF\x02\x01"),
            ("dist/notes.txt", "ELF"),
            ("tools/release", "#!/bin/sh"),
            ("tools/notes", "no script"),
        ]);
        let c = collect(&root);
        let read: Vec<_> = c.files().map(|f| (f.path.as_str(), &f.priority)).collect();
        assert_eq!(
            read,
            [
                ("tools/release", &Priority::Build),
                ("tools/pack.py", &Priority::Risky(std::cmp::Reverse(1))),
                ("tools/test_pack.py", &Priority::Other)
            ]
        );
        assert_eq!(c.compiled, ["dist/app (Linux)"]);
        let flags = crate::flags::check(&root, false);
        assert_eq!(flags.outcome, crate::Outcome::Human);
        assert!(
            flags.detail.contains("`dist/app (Linux)`: a compiled file"),
            "{}",
            flags.detail
        );
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn test_code_is_not_ranked_with_risky_code() {
        let net = "use std::net::TcpStream;";
        let dir = repo(&[
            ("src/net.rs", net),
            ("src/net/tests.rs", net),
            ("src/net_tests.rs", net),
            ("tests/live.rs", net),
            ("src/a.rs", "fn a() {}"),
        ]);
        let c = collect(&dir);
        let risky: Vec<&str> = c
            .files()
            .filter(|f| matches!(f.priority, Priority::Risky(_)))
            .map(|f| f.path.as_str())
            .collect();
        assert_eq!(risky, ["src/net.rs"]);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn files_that_matter_spread_over_more_prompts_and_ordinary_ones_do_not() {
        let big = "x".repeat(120_000);
        let dir = repo(&[
            ("a/build.rs", big.as_str()),
            ("b/build.rs", big.as_str()),
            ("c/build.rs", big.as_str()),
            ("d/build.rs", big.as_str()),
            ("src/main.rs", big.as_str()),
        ]);
        let c = collect(&dir);
        let prompts: Vec<Vec<&str>> = c
            .prompts
            .iter()
            .map(|p| p.iter().map(|f| f.path.as_str()).collect())
            .collect();
        assert_eq!(prompts, [["a/build.rs"], ["b/build.rs"], ["c/build.rs"]]);
        assert_eq!(c.missed, ["d/build.rs (over the budget)"]);
        assert_eq!(c.left_out, 1);
        let _ = std::fs::remove_dir_all(dir);
    }
}
