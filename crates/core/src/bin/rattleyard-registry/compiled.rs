//! Whether Rattle compiled what an app installs. The registry lists Rattle
//! programs only, and only the file itself tells (see `rattle`), so the one
//! that Linux x86-64 installs is downloaded and its programs are read. None
//! is ever run. VirusTotal is asked about the same file, so that no release is
//! offered before it was scanned, or when Microsoft Defender or more than two
//! other engines flag it (`Scan::clean`, as for a new app): most Rattle apps
//! are young, and their files were often uploaded by hand. A release that was
//! looked at before is neither downloaded nor asked about again.

use super::audit::{Check, Outcome, plain};
use super::reconcile::release_blocked;
use super::release_files::{LinuxDownload, linux_download};
use super::resolve::Resolved;
use super::review::Scanner;
use super::verified::same_files;
use rattleyard_core::api::clean;
use rattleyard_core::archive;
use rattleyard_core::assets::Format;
use rattleyard_core::install::programs_in;
use rattleyard_core::manifest::{Kind, is_valid_binary};
use rattleyard_core::policy::Policy;
use rattleyard_core::rattle::{self, Build, Download, Program};
use rattleyard_core::registry::App;
use rattleyard_core::virustotal::Lookup;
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
    /// VirusTotal is not done with it. A later build asks again.
    Waiting(String),
}

type Get<'a> = &'a mut dyn FnMut(&str) -> Result<Vec<u8>, String>;

/// A release file, up to the size the other checks download.
pub fn get(url: &str) -> Result<Vec<u8>, String> {
    virustotal::download(url).map_err(|e| e.to_string())
}

/// VirusTotal, and how many more requests this build may make of it.
pub struct Scans<'a> {
    pub vt: &'a mut dyn Scanner,
    pub budget: &'a mut u32,
}

impl Scans<'_> {
    /// Takes a request from the budget, if one is left.
    fn may_ask(&mut self) -> bool {
        let left = self.budget.checked_sub(1);
        *self.budget = left.unwrap_or_default();
        left.is_some()
    }
}

/// What [`mark`] made of the looked-up apps.
#[derive(Default)]
pub struct Marked {
    pub resolved: Vec<Resolved>,
    /// Those without an answer: their id and why.
    pub failed: Vec<(String, String)>,
    /// The previous entries of those whose new file VirusTotal is not done
    /// with. Nothing is wrong with them, so no issue is opened. A new app
    /// has none.
    pub kept: Vec<App>,
    /// What each of those waits for, for the workflow's summary.
    pub waiting: Vec<String>,
}

/// Sets `rattle` on each looked-up app whose file is good. An app whose
/// offered files are the same as in `before` keeps the answer it had.
/// Without `scans`, VirusTotal is not asked.
pub fn mark(
    resolved: Vec<Resolved>,
    before: &BTreeMap<String, App>,
    policy: &Policy,
    get: Get<'_>,
    mut scans: Option<Scans<'_>>,
) -> Marked {
    let mut out = Marked::default();
    for mut r in resolved {
        if r.app.manifest.kind != Kind::Application {
            out.resolved.push(r);
            continue;
        }
        let id = r.app.id().to_string();
        let prev = before.get(&id);
        let known = prev
            .filter(|prev| same_files(prev, &r.app) && same_look(prev, &r.app))
            .and_then(|prev| prev.meta.rattle.clone());
        let found = known.map_or_else(
            || {
                let file = fetch(&r.app, get)?;
                let found = read(&r.app, &file)?;
                match &mut scans {
                    Some(s) => scan(&r.app, &file, policy, s).map(|()| found),
                    None => Ok(found),
                }
            },
            Ok,
        );
        match found {
            Ok(found) => {
                println!("{id}: {}", said(&found));
                r.app.meta.rattle = Some(found);
                out.resolved.push(r);
            }
            Err(Why::Refused(why) | Why::Unknown(why)) => out.failed.push((id.clone(), format!("{id}: {why}"))),
            Err(Why::Waiting(why)) => {
                println!("{id}: {why}");
                out.waiting.push(format!("{id}: {why}"));
                out.kept
                    .extend(prev.filter(|prev| !release_blocked(prev, policy)).cloned());
            }
        }
    }
    out
}

/// Whether VirusTotal lets this build offer `file`. One that it has never
/// seen is uploaded, for a later build to ask about.
fn scan(app: &App, file: &Fetched, policy: &Policy, scans: &mut Scans<'_>) -> Result<(), Why> {
    let (id, name) = (app.id(), &file.name);
    let version = app.meta.latest_version.as_deref().unwrap_or_default();
    let waiting = Err(Why::Waiting(format!(
        "{version} waits until VirusTotal has scanned {name}"
    )));
    let failed = |e: String| Why::Unknown(format!("VirusTotal did not answer about {version}'s {name}: {e}"));
    if !scans.may_ask() {
        return waiting;
    }
    match scans.vt.lookup(&file.sha256).map_err(failed)? {
        Lookup::Done(scan) if scan.clean() => Ok(()),
        Lookup::Done(scan) => {
            let flags = format!(
                "VirusTotal flags {version}'s {name} ({} of {} engines)",
                scan.flagged, scan.engines
            );
            if policy.accepts_sha256(id, &file.sha256) {
                println!("{id}: {flags}, and security.toml accepts the file");
                return Ok(());
            }
            Err(Why::Refused(format!(
                "{flags}. If that is a mistake, add `[[accept]] app = \"{id}\" sha256 = [\"{}\"]` to security.toml",
                file.sha256
            )))
        }
        Lookup::Unknown if scans.may_ask() => {
            let bytes = fs::read(&file.path).map_err(|e| failed(e.to_string()))?;
            scans.vt.upload(name, &bytes).map_err(failed)?;
            waiting
        }
        Lookup::Unknown | Lookup::Pending => waiting,
    }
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
    read(app, &fetch(app, get)?)
}

/// A downloaded file, in a folder of its own that goes with it.
struct Fetched {
    name: String,
    format: Format,
    sha256: String,
    path: PathBuf,
    work: Work,
}

fn fetch(app: &App, get: Get<'_>) -> Result<Fetched, Why> {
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
    let LinuxDownload {
        name,
        url,
        format,
        sha256,
    } = file;
    let unknown = |e: String| not_looked_at(&name, e);
    let bytes = get(&url).map_err(unknown)?;
    let actual = net::sha256(&bytes);
    if sha256.is_some_and(|published| !published.eq_ignore_ascii_case(&actual)) {
        return Err(unknown("it does not match its published SHA-256".into()));
    }
    let work = Work::new().map_err(unknown)?;
    let path = work.0.join("download");
    fs::write(&path, bytes).map_err(|e| unknown(e.to_string()))?;
    Ok(Fetched {
        name,
        format,
        sha256: actual,
        path,
        work,
    })
}

fn not_looked_at(file: &str, why: String) -> Why {
    Why::Unknown(format!("{file} was not looked at: {why}"))
}

/// How Rattle built the programs that `app` puts on PATH from `file`.
fn read(app: &App, file: &Fetched) -> Result<Download, Why> {
    let unknown = |e: String| not_looked_at(&file.name, e);
    let content = file.work.0.join("content");
    // An archive that does not open now will not open for people either.
    let opened = programs_in(app, &file.path, file.format, &content, MAX_UNPACKED).map_err(|e| {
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
        Err(Why::Unknown(why) | Why::Waiting(why)) => {
            return new(Outcome::Human, format!("Not known: {}.", plain(why)));
        }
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

    type Before = BTreeMap<String, App>;

    /// [`mark`] for one app, without VirusTotal.
    fn mark_one(r: Resolved, before: &Before, get: Get<'_>) -> Marked {
        mark(vec![r], before, &Policy::default(), get, None)
    }

    #[test]
    fn a_release_is_downloaded_once() {
        let rattles = elf("rjq");
        let mut downloads = 0;
        let mut get = |_: &str| {
            downloads += 1;
            Ok(rattles.clone())
        };
        let first = mark_one(resolved("v1", &rattles), &Before::new(), &mut get);
        assert!(first.failed.is_empty(), "{:?}", first.failed);
        let first = &first.resolved[0].app;
        assert_eq!(first.rattle(), Some(rattle::Kind::Native));
        let before = Before::from([("tool".to_string(), first.clone())]);
        let again = mark_one(resolved("v1", &rattles), &before, &mut get);
        assert_eq!(again.resolved[0].app.meta.rattle, first.meta.rattle);
        mark_one(resolved("v2", &rattles), &before, &mut get);
        let mut other_program = resolved("v1", &rattles);
        other_program.app.manifest.binaries = vec!["helper".into()];
        mark_one(other_program, &before, &mut get);
        assert_eq!(downloads, 3, "the first release, the new one and the changed manifest");
    }

    /// Gives every lookup the same answer, and counts what it was asked.
    struct FakeVt {
        answer: Result<Lookup, String>,
        lookups: u32,
        uploads: u32,
    }

    impl Scanner for FakeVt {
        fn lookup(&mut self, sha256: &str) -> Result<Lookup, String> {
            assert_eq!(sha256, net::sha256(&elf("rjq")), "the hash of the file itself");
            self.lookups += 1;
            self.answer.clone()
        }
        fn download(&mut self, url: &str) -> Result<Vec<u8>, String> {
            panic!("{url} was downloaded already")
        }
        fn upload(&mut self, _: &str, bytes: &[u8]) -> Result<(), String> {
            assert_eq!(bytes, elf("rjq"));
            self.uploads += 1;
            Ok(())
        }
        fn wait(&mut self) {
            panic!("no build waits for a scan")
        }
    }

    fn flagged(engines: u32) -> Result<Lookup, String> {
        Ok(Lookup::Done(virustotal::Scan {
            sha256: String::new(),
            flagged: engines,
            engines: 60,
            defender: false,
            flagged_by: Vec::new(),
        }))
    }

    /// The entry of v1, looked at before.
    fn listed() -> Before {
        let first = mark_one(resolved("v1", &elf("rjq")), &Before::new(), &mut |_| Ok(elf("rjq")));
        Before::from([("tool".to_string(), first.resolved[0].app.clone())])
    }

    /// What becomes of `version` when VirusTotal gives `answer`, and the
    /// lookups and uploads that took.
    fn scanned(
        version: &str,
        before: &Before,
        policy: &Policy,
        answer: Result<Lookup, String>,
        mut budget: u32,
    ) -> (Marked, [u32; 2]) {
        let mut vt = FakeVt {
            answer,
            lookups: 0,
            uploads: 0,
        };
        let scans = Scans {
            vt: &mut vt,
            budget: &mut budget,
        };
        let new = vec![resolved(version, &elf("rjq"))];
        let marked = mark(new, before, policy, &mut |_| Ok(elf("rjq")), Some(scans));
        (marked, [vt.lookups, vt.uploads])
    }

    #[test]
    fn a_new_release_is_offered_once_its_scan_is_clean() {
        let (before, none) = (listed(), Policy::default());
        // One or two engines are often wrong, so clean allows for them.
        for engines in [0, 2] {
            let (m, _) = scanned("v2", &before, &none, flagged(engines), 9);
            assert_eq!(m.resolved[0].app.meta.latest_version.as_deref(), Some("v2"));
        }

        let (m, _) = scanned("v2", &before, &none, flagged(3), 9);
        assert!(m.resolved.is_empty() && m.kept.is_empty());
        assert!(
            m.failed[0].1.contains("(3 of 60 engines)") && m.failed[0].1.contains("app = \"tool\" sha256 = [\""),
            "{:?}",
            m.failed
        );
        let (m, _) = scanned("v2", &before, &none, Err("HTTP 401".into()), 9);
        assert!(
            m.failed[0].1.ends_with("HTTP 401"),
            "a maintainer hears of it: {:?}",
            m.failed
        );
    }

    #[test]
    fn the_previous_release_stays_until_the_scan_is_done() {
        let (before, none) = (listed(), Policy::default());
        // Never seen, still being scanned, and past what one build may ask.
        for (answer, budget, asked) in [
            (Lookup::Unknown, 9, [1, 1]),
            (Lookup::Pending, 9, [1, 0]),
            (Lookup::Unknown, 1, [1, 0]),
            (Lookup::Unknown, 0, [0, 0]),
        ] {
            let (m, did) = scanned("v2", &before, &none, Ok(answer.clone()), budget);
            assert_eq!(did, asked, "{answer:?} with {budget}");
            assert!(m.resolved.is_empty() && m.failed.is_empty(), "nobody is alarmed");
            assert_eq!(m.kept, [before["tool"].clone()]);
            assert_eq!(
                m.waiting,
                ["tool: v2 waits until VirusTotal has scanned tool-x86_64-linux"]
            );

            let (m, _) = scanned("v1", &Before::new(), &none, Ok(answer), budget);
            assert!(
                m.resolved.is_empty() && m.failed.is_empty() && m.kept.is_empty(),
                "a new app waits"
            );
            assert_eq!(m.waiting.len(), 1);
        }
        let pulled =
            Policy::parse("[[block]]\napp = \"tool\"\nversions = [\"v1\"]\nreason = \"x\"\ndate = \"2026-12-17\"\n");
        let (m, _) = scanned("v2", &before, &pulled.unwrap(), Ok(Lookup::Pending), 9);
        assert!(m.kept.is_empty(), "a pulled release does not come back");
    }

    #[test]
    fn a_release_seen_before_is_not_asked_about() {
        let (m, asked) = scanned("v1", &listed(), &Policy::default(), flagged(9), 9);
        assert_eq!((m.resolved.len(), asked), (1, [0, 0]));
    }

    #[test]
    fn a_flagged_file_is_accepted_by_its_hash_only() {
        let accept = |what: &str| Policy::parse(&format!("[[accept]]\napp = \"tool\"\n{what}\n")).unwrap();
        let (m, _) = scanned("v2", &listed(), &accept("version = \"v2\""), flagged(9), 9);
        assert_eq!(
            m.resolved.len(),
            0,
            "yes to a file made by hand is not yes to its flags"
        );
        let accepted = accept(&format!("sha256 = [\"{}\"]", net::sha256(&elf("rjq"))));
        let (m, _) = scanned("v2", &listed(), &accepted, flagged(9), 9);
        assert_eq!(m.resolved.len(), 1);
    }

    #[test]
    fn what_rattle_did_not_compile_is_refused() {
        let other = elf("rust-hiss");
        let Marked {
            resolved: kept, failed, ..
        } = mark_one(resolved("v1", &other), &Before::new(), &mut |_| Ok(other.clone()));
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
