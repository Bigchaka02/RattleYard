//! Whether Rattle compiled what an app installs. The registry lists Rattle
//! programs only, and only the file itself tells (see `rattle`), so the one
//! that Linux x86-64 installs is downloaded and its programs are read. None
//! is ever run. A release that was looked at before is not downloaded again.

use super::audit::{Check, Outcome, plain};
use super::release_files::linux_download;
use super::resolve::Resolved;
use super::verified::same_files;
use rattleyard_core::api::clean;
use rattleyard_core::archive;
use rattleyard_core::assets::Format;
use rattleyard_core::install::programs_in;
use rattleyard_core::manifest::{Kind, is_valid_binary};
use rattleyard_core::rattle::{self, Build, Download, Program};
use rattleyard_core::registry::App;
use rattleyard_core::{net, virustotal};
use std::collections::BTreeMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

pub const COMPILED: &str = "Compiled by Rattle";

/// Why an app has no answer.
#[derive(Debug, Clone, PartialEq)]
pub enum Why {
    /// It is not something the registry lists.
    Refused(String),
    /// Nobody can tell now, such as when a download breaks off.
    Unknown(String),
}

type Get<'a> = &'a mut dyn FnMut(&str) -> Result<Vec<u8>, String>;

/// A release file, up to the size the other checks download.
pub fn get(url: &str) -> Result<Vec<u8>, String> {
    virustotal::download(url).map_err(|e| e.to_string())
}

/// Sets `rattle` on each looked-up app and takes out those without an
/// answer: their id and why. An app whose offered files are the same as in
/// `before` keeps the answer it had.
pub fn mark(
    resolved: Vec<Resolved>,
    before: &BTreeMap<String, App>,
    get: Get<'_>,
) -> (Vec<Resolved>, Vec<(String, String)>) {
    let mut failed = Vec::new();
    let kept = resolved
        .into_iter()
        .filter_map(|mut r| {
            if r.app.manifest.kind != Kind::Application {
                return Some(r);
            }
            let known = before
                .get(r.app.id())
                .filter(|prev| same_files(prev, &r.app) && same_look(prev, &r.app))
                .and_then(|prev| prev.meta.rattle.clone());
            let found = known.map_or_else(|| look(&r.app, get), Ok);
            match found {
                Ok(found) => {
                    println!("{}: {}", r.app.id(), said(&found));
                    r.app.meta.rattle = Some(found);
                    Some(r)
                }
                Err(Why::Refused(why) | Why::Unknown(why)) => {
                    failed.push((r.app.id().to_string(), format!("{}: {why}", r.app.id())));
                    None
                }
            }
        })
        .collect();
    (kept, failed)
}

/// Whether [`look`] would read the same programs of the same file.
fn same_look(a: &App, b: &App) -> bool {
    let file = |a: &App| linux_download(&a.manifest, &a.meta.assets).map(|f| (f.name, f.url, f.sha256));
    a.manifest.binaries == b.manifest.binaries && file(a).is_some_and(|(_, _, sha)| sha.is_some()) && file(a) == file(b)
}

/// The most an archive may unpack to here, and the most of one program that
/// is read. Rattle's programs are about 1 MB.
const MAX_UNPACKED: u64 = 1024 * 1024 * 1024;
const MAX_PROGRAM: u64 = 256 * 1024 * 1024;

fn read_program(path: &Path) -> Result<Vec<u8>, String> {
    let size = fs::metadata(path).map_err(|e| e.to_string())?.len();
    if size > MAX_PROGRAM {
        return Err(format!("a program in it is larger than {} MB", MAX_PROGRAM >> 20));
    }
    fs::read(path).map_err(|e| e.to_string())
}

/// Downloads the file `app` installs on Linux x86-64 and reads its programs.
pub fn look(app: &App, get: Get<'_>) -> Result<Download, Why> {
    let file = linux_download(&app.manifest, &app.meta.assets).ok_or_else(|| {
        Why::Refused(
            "no download for Linux x86-64, the only system Rattle compiles for, so nobody can check that it is a \
             Rattle program"
                .into(),
        )
    })?;
    if !file.format.is_archive() && file.format != Format::Binary {
        return Err(Why::Refused(format!(
            "its Linux x86-64 download, {}, is a {}, which RattleYard cannot look into yet: publish a .tar.gz, a .zip \
             or the program itself",
            file.name,
            file.format.label()
        )));
    }
    let unknown = |e: String| Why::Unknown(format!("{} was not looked at: {e}", file.name));
    let bytes = get(&file.url).map_err(unknown)?;
    if let Some(sha) = &file.sha256
        && !net::sha256(&bytes).eq_ignore_ascii_case(sha)
    {
        return Err(unknown("it does not match its published SHA-256".into()));
    }
    let work = Work::new().map_err(unknown)?;
    let path = work.0.join("download");
    fs::write(&path, bytes).map_err(|e| unknown(e.to_string()))?;
    // An archive that does not open now will not open for people either.
    let opened = programs_in(app, &path, file.format, &work.0.join("content"), MAX_UNPACKED).map_err(|e| {
        match e.is_too_big() {
            true => unknown(e.to_string()),
            // Its message can name a file in the archive.
            false => Why::Refused(format!(
                "{} could not be opened: {}",
                file.name,
                clean(&e.to_string(), 200)
            )),
        }
    })?;
    if opened.is_empty() {
        return Err(Why::Refused(format!("no program was found in {}", file.name)));
    }
    let mut programs = Vec::new();
    for (name, path) in opened {
        if !is_valid_binary(&name) {
            return Err(Why::Refused(format!(
                "a program in {} has a name RattleYard does not accept: {}",
                file.name,
                clean(&name, 64)
            )));
        }
        let build = rattle::detect(&read_program(&path).map_err(unknown)?);
        programs.push(Program { name, build });
    }
    let found = Download {
        file: file.name.clone(),
        programs,
    };
    match found.kind() {
        Some(_) => Ok(found),
        None => Err(Why::Refused(format!(
            "none of its Linux programs was compiled by Rattle: {} in {}. A tool for Rattle that is written in another \
             language does not belong here",
            found.names(|_| true),
            file.name
        ))),
    }
}

/// "rjq: native" for each program, for the log.
fn said(found: &Download) -> String {
    let programs: Vec<String> = found
        .programs
        .iter()
        .map(|p| format!("{} ({})", p.name, how(p.build)))
        .collect();
    programs.join(", ")
}

fn how(build: Option<Build>) -> &'static str {
    match build {
        Some(Build::Native) => "compiled and linked by Rattle",
        Some(Build::Mixed) => "compiled by Rattle and joined with C or Rust code",
        None => "not compiled by Rattle",
    }
}

/// The New app check's row for what [`look`] found.
pub fn check(found: &Result<Download, Why>) -> Check {
    let new = |outcome, detail: String| Check::new(COMPILED, outcome, detail);
    let found = match found {
        Ok(found) => found,
        Err(Why::Refused(why)) => return new(Outcome::Fail, format!("Refused: {}.", plain(why))),
        Err(Why::Unknown(why)) => return new(Outcome::Human, format!("Not known: {}.", plain(why))),
    };
    let names = |keep: fn(Option<Build>) -> bool| plain(&found.names(keep));
    let file = plain(&found.file);
    match found.kind() {
        Some(rattle::Kind::Native) => new(
            Outcome::Pass,
            format!("Rattle compiled and linked {} in {file}.", names(|_| true)),
        ),
        Some(rattle::Kind::Mixed) => new(
            Outcome::Pass,
            format!(
                "Rattle compiled {} in {file} and joined it with C or Rust code, which proofs do not cover.",
                names(|b| b == Some(Build::Mixed))
            ),
        ),
        _ => new(
            Outcome::Human,
            format!(
                "Rattle compiled {} in {file}, but not {}.",
                names(|b| b.is_some()),
                names(|b| b.is_none())
            ),
        ),
    }
}

/// `inspect`: what a program or archive on this computer is, for someone who
/// wants to submit it. Fails when Rattle compiled nothing in it.
pub fn inspect(file: &Path) -> Result<(), Vec<String>> {
    let at = |e: String| vec![format!("{}: {e}", file.display())];
    let programs = programs_of(file).map_err(at)?;
    if programs.is_empty() {
        return Err(at("no Linux program in it".into()));
    }
    for p in &programs {
        println!("{}: {}", p.name, how(p.build));
    }
    if programs.iter().all(|p| p.build.is_none()) {
        return Err(at("none of its Linux programs was compiled by Rattle".into()));
    }
    Ok(())
}

/// Every Linux program in `file`, whatever the file is called.
fn programs_of(file: &Path) -> Result<Vec<Program>, String> {
    let mut start = Vec::new();
    fs::File::open(file)
        .and_then(|f| f.take(6).read_to_end(&mut start))
        .map_err(|e| e.to_string())?;
    let format = match start.as_slice() {
        [0x1f, 0x8b, ..] => Format::TarGz,
        [b'P', b'K', ..] => Format::Zip,
        [0xfd, b'7', b'z', b'X', b'Z', 0] => Format::TarXz,
        _ => {
            let name = file.file_name().unwrap_or_default().to_string_lossy().into_owned();
            return Ok(program(name, file)?.into_iter().collect());
        }
    };
    let work = Work::new()?;
    let content = work.0.join("content");
    let mut files = archive::extract_up_to(MAX_UNPACKED, file, format, &content).map_err(|e| e.to_string())?;
    files.sort_by(|a, b| a.path.cmp(&b.path));
    let mut found = Vec::new();
    for f in files {
        found.extend(program(
            clean(&f.path.display().to_string(), 200),
            &content.join(&f.path),
        )?);
    }
    Ok(found)
}

/// `path` when it is an ELF program. Libraries and object files are not.
fn program(name: String, path: &Path) -> Result<Option<Program>, String> {
    let bytes = read_program(path)?;
    let library = name.ends_with(".so") || name.contains(".so.") || name.ends_with(".o");
    Ok((bytes.starts_with(b"\x7fELF") && !library).then(|| Program {
        name,
        build: rattle::detect(&bytes),
    }))
}

/// A folder of its own, removed when done.
struct Work(PathBuf);

impl Work {
    fn new() -> Result<Work, String> {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("rattleyard-compiled-{}-{n}", std::process::id()));
        fs::create_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        Ok(Work(dir))
    }
}

impl Drop for Work {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::app;

    const NAME: &str = "tool-x86_64-linux";

    fn elf(name: &str) -> Vec<u8> {
        fs::read(format!("{}/tests/data/elf/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap()
    }

    fn resolved(version: &str, bytes: &[u8]) -> Resolved {
        let digest = format!("sha256:{}", net::sha256(bytes));
        Resolved {
            app: app(version, None, None, &[(NAME, &digest)]),
            report: Vec::new(),
            warn: Vec::new(),
            funding_unknown: false,
            by_actions: Vec::new(),
            default_branch: "main".into(),
        }
    }

    #[test]
    fn a_release_is_downloaded_once() {
        let rattles = elf("rjq");
        let mut downloads = 0;
        let mut get = |_: &str| {
            downloads += 1;
            Ok(rattles.clone())
        };
        let (first, failed) = mark(vec![resolved("v1", &rattles)], &BTreeMap::new(), &mut get);
        assert!(failed.is_empty(), "{failed:?}");
        assert_eq!(first[0].app.rattle(), Some(rattle::Kind::Native));
        let before = BTreeMap::from([("tool".to_string(), first[0].app.clone())]);
        let (again, _) = mark(vec![resolved("v1", &rattles)], &before, &mut get);
        assert_eq!(again[0].app.meta.rattle, first[0].app.meta.rattle);
        mark(vec![resolved("v2", &rattles)], &before, &mut get);
        let mut other_program = resolved("v1", &rattles);
        other_program.app.manifest.binaries = vec!["helper".into()];
        mark(vec![other_program], &before, &mut get);
        assert_eq!(downloads, 3, "the first release, the new one and the changed manifest");
    }

    #[test]
    fn what_rattle_did_not_compile_is_refused() {
        let other = elf("rust-hiss");
        let (kept, failed) = mark(vec![resolved("v1", &other)], &BTreeMap::new(), &mut |_| {
            Ok(other.clone())
        });
        assert!(kept.is_empty());
        assert!(
            failed[0]
                .1
                .contains("none of its Linux programs was compiled by Rattle"),
            "{failed:?}"
        );

        let mut mac_only = resolved("v1", &other).app;
        mac_only.meta.assets[0].name = "tool-aarch64-apple-darwin.tar.gz".into();
        let found = look(&mac_only, &mut |_| panic!("nothing to download"));
        assert!(matches!(&found, Err(Why::Refused(w)) if w.starts_with("no download for Linux x86-64")));
        assert_eq!(check(&found).outcome, Outcome::Fail);

        let changed = look(&resolved("v1", &other).app, &mut |_| Ok(elf("rjq")));
        assert_eq!(check(&changed).outcome, Outcome::Human, "{changed:?}");
    }

    #[test]
    fn a_program_with_a_name_to_deceive_is_refused() {
        let mut tar = tar::Builder::new(flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast()));
        let bytes = elf("rjq");
        let mut header = tar::Header::new_gnu();
        header.set_size(bytes.len() as u64);
        header.set_mode(0o755);
        tar.append_data(&mut header, "tool\n\u{202e}checked", bytes.as_slice())
            .unwrap();
        let archive = tar.into_inner().unwrap().finish().unwrap();
        let mut app = resolved("v1", &archive).app;
        app.meta.assets[0].name.push_str(".tar.gz");
        app.manifest.binaries.clear();
        match look(&app, &mut |_| Ok(archive.clone())) {
            Err(Why::Refused(why)) => assert!(
                why.contains("does not accept") && !why.contains(['\n', '\u{202e}']),
                "{why}"
            ),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn the_check_names_what_proofs_do_not_cover() {
        let row = |kind| check(&Ok(Download::example(kind)));
        assert_eq!(row(rattle::Kind::Native).outcome, Outcome::Pass);
        let mixed = row(rattle::Kind::Mixed);
        assert_eq!(mixed.outcome, Outcome::Pass);
        assert!(mixed.detail.contains("C or Rust code, which proofs do not cover"));
        let partly = row(rattle::Kind::Partly);
        assert_eq!(partly.outcome, Outcome::Human);
        assert!(partly.detail.ends_with("but not helper."), "{}", partly.detail);
    }
}
