//! Stricter than installing an application: the files must come from
//! RattleYard's own releases whatever the index says, must match a published
//! checksum, and the new program must start before it takes over.

use crate::assets::{self, Asset, Filter, Resolution};
use crate::install::{self, Action, ChecksumFetch, Cleanup, Progress};
use crate::paths::Paths;
use crate::pkgmgr::{self, Manager, Task};
use crate::platform::{Arch, Os, Platform};
use crate::registry::Index;
use crate::{Error, Result, archive, bail, console, net, receipts, version};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

pub const OWNER: &str = "Bigchaka02";
pub const REPO: &str = "RattleYard";
/// Stands for RattleYard itself where an application id is expected.
pub const ID: &str = "rattleyard";
const DOWNLOADS: &str = "https://github.com/Bigchaka02/RattleYard/releases/download/";

/// Which of RattleYard's own downloads a program came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edition {
    /// The desktop app, which has every command too.
    App,
    /// Only the commands, built without the window.
    Cli,
}

const CLI_PREFIX: &str = "rattleyard-cli-";

/// Whether `asset_name` is a download of the command-line edition.
pub fn is_cli_download(asset_name: &str) -> bool {
    asset_name.starts_with(CLI_PREFIX)
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Release {
    pub version: String,
    pub assets: Vec<Asset>,
}

pub fn available<'a>(index: &'a Index, current: &str) -> Option<&'a Release> {
    index
        .rattleyard
        .as_ref()
        .filter(|r| version::is_newer(&r.version, current))
}

/// The release this copy can update to now. Homebrew takes up a release some
/// time after it is published, so a copy it put here is offered what
/// Homebrew has, which can be older than the index's release.
pub fn offered(index: &Index, current: &str, managed: Option<&Managed>) -> Option<Release> {
    let latest = available(index, current)?;
    let Some(package) = managed.and_then(Managed::homebrew_package) else {
        return Some(latest.clone());
    };
    // When Homebrew's version cannot be read, the upgrade itself still finds out.
    let Some(has) = in_homebrew(package) else {
        return Some(latest.clone());
    };
    version::is_newer(&has, current).then(|| Release {
        version: has,
        assets: Vec::new(),
    })
}

/// The version Homebrew installs for `package`, read where Homebrew reads it.
fn in_homebrew(package: &str) -> Option<String> {
    const TAP: &str = "https://raw.githubusercontent.com/Bigchaka02/homebrew-tap/main";
    let text = match package {
        TAP_CASK => net::get_text(&format!("{TAP}/Casks/rattleyard.rb")),
        TAP_FORMULA => net::get_text(&format!("{TAP}/Formula/{FORMULA}.rb")),
        ID => net::get_text("https://formulae.brew.sh/api/cask/rattleyard.json"),
        _ => return None,
    }
    .ok()?;
    homebrew_version(&text)
}

/// The version in a cask, a formula or an entry of Homebrew's API.
fn homebrew_version(text: &str) -> Option<String> {
    #[derive(Deserialize)]
    struct ApiEntry {
        version: String,
    }
    if let Ok(entry) = serde_json::from_str::<ApiEntry>(text) {
        return Some(entry.version);
    }
    let quoted = |l: &str, before: &str, after: char| {
        let rest = &l[l.find(before)? + before.len()..];
        Some(rest[..rest.find(after)?].to_string())
    };
    text.lines()
        .find_map(|l| quoted(l.trim_start().strip_prefix("version ")?, "\"", '"'))
        .or_else(|| text.lines().find_map(|l| quoted(l, "/releases/download/v", '/')))
}

/// The part of an asset name that marks the platform.
/// The newest RattleYard to update to. The registry is fetched again first, so
/// an update started from an index read hours ago goes to the latest
/// release, not to one in between. If the fetch fails, `known` stands.
pub fn newest(paths: &Paths, url: &str, index: &Index, known: &Release) -> Release {
    let fresh = match crate::registry::sync(paths, url, index) {
        Ok(crate::registry::SyncOutcome::Updated(i)) => i.rattleyard,
        _ => None,
    };
    later(fresh, known)
}

/// `fresh` when it is newer than `known`, otherwise `known`.
fn later(fresh: Option<Release>, known: &Release) -> Release {
    fresh
        .filter(|r| version::is_newer(&r.version, &known.version))
        .unwrap_or_else(|| known.clone())
}

fn target_part(platform: Platform) -> &'static str {
    match (platform.os, platform.arch) {
        (Os::Macos, _) => "macos-universal",
        (Os::Windows, Arch::Aarch64) => "aarch64-pc-windows",
        (Os::Windows, _) => "x86_64-pc-windows",
        (Os::Linux, Arch::Aarch64) => "aarch64-unknown-linux",
        (Os::Linux, _) => "x86_64-unknown-linux",
    }
}

fn is_own(asset: &Asset) -> bool {
    let plain = |s: &str| {
        !s.is_empty() && !s.contains("..") && s.chars().all(|c| c.is_ascii_alphanumeric() || "._+-".contains(c))
    };
    // GitHub takes an owner and a repository in any letter case.
    let rest = match asset.url.split_at_checked(DOWNLOADS.len()) {
        Some((ours, rest)) if ours.eq_ignore_ascii_case(DOWNLOADS) => rest,
        _ => return false,
    };
    let tag = rest.split_once('/');
    tag.is_some_and(|(tag, name)| plain(tag) && plain(name) && name == asset.name)
}

/// RattleYard's own assets for `platform`, checksums left out.
fn own_assets(assets: &[Asset], platform: Platform) -> impl Iterator<Item = &Asset> {
    let part = target_part(platform);
    assets.iter().filter(move |a| {
        is_own(a) && a.name.contains(part) && !a.name.ends_with(".sha256") && !is_cli_download(&a.name)
    })
}

/// What the website's Download button gives: on Windows the setup program,
/// or the zip before setup programs were published.
pub fn own_download(assets: &[Asset], platform: Platform) -> Option<&Asset> {
    if platform.os != Os::Windows {
        return own_assets(assets, platform).next();
    }
    own_assets(assets, platform)
        .find(|a| a.name.ends_with("-setup.exe"))
        .or_else(|| own_portable_download(assets, platform))
}

/// The Windows zip, to run without installing. None elsewhere.
pub fn own_portable_download(assets: &[Asset], platform: Platform) -> Option<&Asset> {
    if platform.os != Os::Windows {
        return None;
    }
    own_assets(assets, platform).find(|a| a.name.ends_with(".zip"))
}

/// Homebrew starts it through a link, which an update must not replace.
pub fn this_program() -> Option<PathBuf> {
    // After an update Linux answers with the old file's new name.
    static AT_START: OnceLock<Option<PathBuf>> = OnceLock::new();
    AT_START
        .get_or_init(|| {
            let exe = std::env::current_exe().ok()?;
            if cfg!(windows) {
                Some(exe)
            } else {
                exe.canonicalize().ok()
            }
        })
        .clone()
}

/// Our tap's cask, by its full name: Homebrew loads a tap's cask by its
/// short name only once the user trusts the tap.
const TAP_CASK: &str = "Bigchaka02/tap/rattleyard";
const OFFICIAL_TAP: &str = "homebrew/cask";
const FORMULA: &str = "rattleyard-cli";
const TAP_FORMULA: &str = "Bigchaka02/tap/rattleyard-cli";

/// The page with every release, for copies nothing else updates.
pub const RELEASES: &str = "https://github.com/Bigchaka02/RattleYard/releases/latest";

/// How a copy that something else put here gets a new version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Managed {
    /// Who put it here, or what to do, in a sentence.
    pub advice: &'static str,
    /// A package manager RattleYard can ask to update it, with the package name.
    pub package: Option<(Manager, &'static str)>,
    /// The command that updates it, for the user to run in a terminal.
    pub command: Option<String>,
    /// Updating it needs an administrator password: Homebrew cannot replace
    /// an app this user may not change without `sudo`.
    pub admin: bool,
}

impl Managed {
    fn says(advice: &'static str) -> Self {
        Managed {
            advice,
            package: None,
            command: None,
            admin: false,
        }
    }

    fn runs(advice: &'static str, command: &str) -> Self {
        Managed {
            command: Some(command.into()),
            ..Managed::says(advice)
        }
    }

    /// RattleYard itself can run the update.
    fn through(advice: &'static str, manager: Manager, package: &'static str) -> Self {
        Managed {
            package: Some((manager, package)),
            command: Some(manager.command_text(Task::Update, package)),
            ..Managed::says(advice)
        }
    }

    /// The Homebrew cask or formula that updates this copy.
    pub fn homebrew_package(&self) -> Option<&'static str> {
        match self.package {
            Some((Manager::Homebrew | Manager::HomebrewCask, package)) => Some(package),
            _ => None,
        }
    }

    pub fn sentence(&self) -> String {
        match &self.command {
            Some(c) => format!("{} Update it with `{c}`.", self.advice),
            None => self.advice.to_string(),
        }
    }
}

/// The Caskroom folder of the `rattleyard` cask, when Homebrew installed it.
/// Homebrew puts the app in /Applications and keeps the record of it there.
fn homebrew_caskroom() -> Option<PathBuf> {
    pkgmgr::which("brew")
        .and_then(|brew| brew.parent()?.parent().map(|prefix| prefix.join("Caskroom").join(ID)))
        .filter(|dir| dir.is_dir())
}

#[derive(Deserialize)]
struct CaskReceipt {
    source: CaskSource,
}

#[derive(Deserialize)]
struct CaskSource {
    tap: Option<String>,
}

/// The name `brew upgrade` needs for the cask in `caskroom`, from the tap
/// Homebrew's install receipt says it came from.
fn cask_name(caskroom: &Path) -> &'static str {
    let tap = fs::read(caskroom.join(".metadata").join("INSTALL_RECEIPT.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<CaskReceipt>(&bytes).ok())
        .and_then(|receipt| receipt.source.tap);
    if tap.as_deref() == Some(OFFICIAL_TAP) {
        ID
    } else {
        TAP_CASK
    }
}

/// `<prefix>/opt/rattleyard-cli/bin/rattleyard` for a copy of the formula in
/// `<prefix>/Cellar/rattleyard-cli/<version>/bin`: that link moves to the new
/// version, while the folder `exe` is in is removed.
fn formula_link(exe: &Path) -> Option<PathBuf> {
    let keg = exe.ancestors().find(|dir| {
        dir.file_name().is_some_and(|n| n == FORMULA)
            && dir.parent().and_then(Path::file_name).is_some_and(|n| n == "Cellar")
    })?;
    let prefix = keg.parent()?.parent()?;
    Some(prefix.join("opt").join(FORMULA).join("bin").join(exe.file_name()?))
}

/// Whether this user may not replace the app bundle `exe` is in. Homebrew
/// then moves it with `sudo`, which asks for an administrator password.
fn locked(exe: &Path) -> bool {
    let Some(bundle) = exe.ancestors().find(|p| p.extension().is_some_and(|e| e == "app")) else {
        return false;
    };
    [Some(bundle), bundle.parent()]
        .into_iter()
        .flatten()
        .any(|p| !writable(p))
}

#[cfg(unix)]
fn writable(p: &Path) -> bool {
    use std::os::unix::ffi::OsStrExt;
    let Ok(c) = std::ffi::CString::new(p.as_os_str().as_bytes()) else {
        return false;
    };
    // SAFETY: a valid, NUL-terminated path.
    unsafe { libc::access(c.as_ptr(), libc::W_OK) == 0 }
}

#[cfg(not(unix))]
fn writable(_: &Path) -> bool {
    true
}

/// What to do instead, when something else put this copy here and would lose
/// track of it.
pub fn managed_elsewhere(exe: &Path) -> Option<Managed> {
    let parts: Vec<String> = exe
        .components()
        .map(|c| c.as_os_str().to_string_lossy().to_lowercase())
        .collect();
    let has = |name: &str| parts.iter().any(|p| p == name);
    // Scoop will not replace a program that is running.
    let scoop = || {
        Managed::runs(
            "It was installed with Scoop. Close RattleYard first.",
            "scoop update rattleyard",
        )
    };
    Some(if scoop_layout(&parts) {
        scoop()
    } else if parts.iter().any(|p| p.ends_with(".app")) {
        // Changing a file inside the bundle would break its signature.
        if let Some(caskroom) = homebrew_caskroom() {
            Managed {
                admin: locked(exe),
                ..Managed::through(
                    "Homebrew installed this copy.",
                    Manager::HomebrewCask,
                    cask_name(&caskroom),
                )
            }
        } else {
            Managed::says("Download the new RattleYard.app and put it in place of this one.")
        }
    } else if has(".cargo") {
        Managed::runs(
            "It was installed with Cargo.",
            "cargo install --git https://github.com/Bigchaka02/RattleYard --locked rattleyard",
        )
    } else if has("winget") {
        // Windows cannot replace a running program, so the user runs it
        // with RattleYard closed.
        Managed::runs(
            "It was installed with WinGet. Close RattleYard first.",
            "winget upgrade --exact --id RattleYard.RattleYard",
        )
    } else if exe.starts_with("/nix") {
        Managed::runs("It was installed with Nix.", "nix profile upgrade rattleyard")
    } else if exe.starts_with("/usr/bin") {
        // The .deb and .rpm from the release page, the AUR, or a distribution.
        Managed::says(
            "It was installed as a system package. Update it with your package manager, or install the new .deb or .rpm from the release page.",
        )
    } else if formula_link(exe).is_some() {
        Managed::through("Homebrew installed this copy.", Manager::Homebrew, TAP_FORMULA)
    } else if has("scoop") {
        scoop()
    } else if has("cellar") {
        Managed::says("It was installed with a package manager. Update it there.")
    } else {
        return None;
    })
}

/// Whether Scoop put this copy here.
pub fn is_scoop_copy(exe: &Path) -> bool {
    let parts: Vec<String> = exe
        .components()
        .map(|c| c.as_os_str().to_string_lossy().to_lowercase())
        .collect();
    scoop_layout(&parts)
}

/// `<root>\\apps\\rattleyard\\<version or current>\\rattleyard.exe`, which is where
/// Scoop puts it whatever root the user chose.
fn scoop_layout(parts: &[String]) -> bool {
    let n = parts.len();
    n >= 4 && parts[n - 1] == "rattleyard.exe" && parts[n - 3] == ID && parts[n - 4] == "apps"
}

/// What to tell someone who asks how to update this copy of RattleYard.
pub fn how_to_update(exe: Option<&Path>) -> String {
    match exe.and_then(managed_elsewhere) {
        Some(m) if m.package.is_none() => m.sentence(),
        _ => "Run `rattleyard update rattleyard`.".into(),
    }
}

fn update_through(
    manager: Manager,
    package: &str,
    exe: &Path,
    paths: &Paths,
    interactive: bool,
    progress: &mut dyn FnMut(Progress),
) -> Result<String> {
    let before = running_version(exe);
    let mut cmd = manager.command(Task::Update, package)?;
    if matches!(manager, Manager::Homebrew | Manager::HomebrewCask) {
        // On its own Homebrew refreshes its taps once a day, and would miss
        // a version the tap took up since.
        cmd.env.push(("HOMEBREW_AUTO_UPDATE_SECS".into(), "0".into()));
    }
    progress(Progress::Run(cmd.display()));
    if interactive {
        cmd.run(true)?;
    } else {
        // Without a terminal, `sudo` asks in a dialog.
        let askpass = console::askpass(&paths.cache)?;
        cmd.run_watched(askpass.as_deref(), &mut |out| progress(Progress::Output(out)))?;
    }
    match running_version(exe) {
        Some(now) if is_upgrade(before.as_deref(), &now) => Ok(now),
        _ => bail!("{} has no newer RattleYard yet. Try again later.", manager.label()),
    }
}

fn is_upgrade(before: Option<&str>, now: &str) -> bool {
    before.is_none_or(|b| version::is_newer(now, b))
}

fn running_version(exe: &Path) -> Option<String> {
    said_version(&quiet(exe).arg("--version").output().ok()?)
}

fn said_version(out: &std::process::Output) -> Option<String> {
    let said = String::from_utf8_lossy(&out.stdout);
    let v = said.trim().strip_prefix("rattleyard ")?;
    out.status.success().then(|| v.to_string())
}

fn exe_name(exe: &Path) -> String {
    exe.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

/// Windows cannot delete a running program, so an update leaves the old one
/// beside the new under this name until the next start.
pub(crate) fn aside_prefix(exe: &Path) -> String {
    format!(".{}.old-", exe_name(exe))
}

/// The name a new copy has in the same folder before it takes over.
pub(crate) fn next_prefix(exe: &Path) -> String {
    format!(".{}.new-", exe_name(exe))
}

/// Delete what earlier updates left behind. Copies still running stay.
pub fn clean_up(exe: &Path) {
    let prefix = aside_prefix(exe);
    let Some(entries) = exe.parent().and_then(|d| fs::read_dir(d).ok()) else {
        return;
    };
    for e in entries.flatten() {
        if e.file_name().to_string_lossy().starts_with(&prefix) {
            let _ = fs::remove_file(e.path());
        }
    }
}

pub(crate) fn swap(new: &Path, exe: &Path) -> Result<()> {
    let denied = |e: std::io::Error| Error::new(format!("RattleYard cannot change {}: {e}", exe.display()));
    let stamp = format!("{}-{}", std::process::id(), receipts::now());
    let next = exe.with_file_name(format!("{}{stamp}", next_prefix(exe)));
    let placed = fs::copy(new, &next)
        .map_err(denied)
        .and_then(|_| install::make_executable(&next))
        .and_then(|()| flush(&next).map_err(denied))
        .and_then(|()| take_over(&next, exe, &stamp).map_err(denied));
    if placed.is_err() {
        let _ = fs::remove_file(&next);
    }
    placed
}

fn flush(file: &Path) -> std::io::Result<()> {
    match fs::OpenOptions::new().read(true).write(cfg!(windows)).open(file) {
        Ok(f) => f.sync_all(),
        Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => Ok(()),
        Err(e) => Err(e),
    }
}

#[cfg(not(windows))]
fn take_over(next: &Path, exe: &Path, _: &str) -> std::io::Result<()> {
    fs::rename(next, exe)
}

#[cfg(windows)]
fn take_over(next: &Path, exe: &Path, stamp: &str) -> std::io::Result<()> {
    let aside = exe.with_file_name(format!("{}{stamp}", aside_prefix(exe)));
    fs::rename(exe, &aside)?;
    if let Err(e) = fs::rename(next, exe) {
        let _ = fs::rename(&aside, exe);
        return Err(e);
    }
    let _ = fs::remove_file(&aside);
    Ok(())
}

fn quiet(program: &Path) -> std::process::Command {
    let mut cmd = std::process::Command::new(program);
    cmd.stdin(std::process::Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(crate::platform::CREATE_NO_WINDOW);
    }
    cmd
}

fn check_runs(program: &Path, expected: &str) -> Result<()> {
    let out = quiet(program)
        .arg("--version")
        .output()
        .map_err(|e| Error::new(format!("the new version does not start on this computer: {e}")))?;
    if said_version(&out).is_none_or(|v| v != version::display(expected)) {
        bail!("the new version does not run correctly on this computer, so nothing was changed");
    }
    Ok(())
}

fn programs(release: &Release, edition: Edition) -> Vec<Asset> {
    release
        .assets
        .iter()
        .filter(|a| is_own(a))
        .filter(|a| match edition {
            Edition::App => a.name.starts_with("rattleyard-") && !is_cli_download(&a.name) && !is_app_bundle(a),
            Edition::Cli => is_cli_download(&a.name),
        })
        .cloned()
        .collect()
}

fn is_app_bundle(asset: &Asset) -> bool {
    asset.name.contains("-macos-universal")
}

/// The running program carries on as the old version until it is started
/// again. `interactive`: a package manager shares the terminal; otherwise what
/// it prints comes as [`Progress::Output`]. Returns the version now in place,
/// which a package manager may keep below `release`.
pub fn update(
    release: &Release,
    edition: Edition,
    platform: Platform,
    exe: &Path,
    paths: &Paths,
    interactive: bool,
    progress: &mut dyn FnMut(Progress),
) -> Result<String> {
    match managed_elsewhere(exe) {
        Some(Managed {
            package: Some((manager, package)),
            ..
        }) => {
            let after = formula_link(exe).unwrap_or_else(|| exe.to_path_buf());
            return update_through(manager, package, &after, paths, interactive, progress);
        }
        Some(m) => bail!("{}", m.sentence()),
        None => {}
    }
    clean_up(exe);
    install::tidy(paths);
    let own = programs(release, edition);
    let (asset, format) = match assets::resolve(&own, platform, Filter::default()) {
        Resolution::Selected { asset, format, .. } if format.is_archive() => (asset, format),
        _ => bail!(
            "RattleYard {} has no download for {platform}",
            version::display(&release.version)
        ),
    };
    let (action, _) = install::download_action(&own, asset, format, &mut Vec::new());
    let Action::Download {
        url, file_name, check, ..
    } = action
    else {
        bail!("not a download");
    };

    let stage = paths
        .staging
        .join(format!("{ID}-{}-{}", std::process::id(), receipts::now()));
    fs::create_dir_all(&stage)?;
    let _cleanup = Cleanup(stage.clone());
    let dl = stage.join("download");
    let sums = ChecksumFetch::start(&check);
    let sha = net::download(&url, &dl, &mut |done, total| {
        progress(Progress::Download { done, total })
    })?;
    progress(Progress::Verify);
    if !sums.verify(&check, &file_name, &sha)?.is_verified() {
        bail!("{file_name} has no published checksum to check it against, so nothing was changed");
    }
    progress(Progress::Extract);
    let content = stage.join("content");
    let wanted = format!("rattleyard{}", platform.exe_suffix());
    let new: PathBuf = archive::extract(&dl, format, &content)?
        .iter()
        .find(|f| f.path.file_name().is_some_and(|n| n == wanted.as_str()))
        .map(|f| content.join(&f.path))
        .ok_or_else(|| Error::new(format!("{file_name} does not contain {wanted}")))?;
    install::make_executable(&new)?;
    check_runs(&new, &release.version)?;
    progress(Progress::Install);
    swap(&new, exe)?;
    if crate::self_install::is_installed_copy(paths, exe) {
        // The update itself succeeded; a stale Installed apps entry is no reason to fail it.
        let _ = crate::self_install::record_update_here(paths, version::display(&release.version));
    }
    Ok(version::display(&release.version).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::archive::tests::temp_dir;
    use crate::registry::sample;

    #[test]
    fn an_update_goes_to_the_newest_release_not_the_one_known_before() {
        let known = release("v0.30.0", "https://example.com/a");
        let fresh = release("v0.38.5", "https://example.com/b");
        assert_eq!(later(Some(fresh.clone()), &known), fresh);
        assert_eq!(later(None, &known), known);
        let older = release("v0.29.0", "https://example.com/c");
        assert_eq!(later(Some(older), &known), known);
    }

    fn release(version: &str, url: &str) -> Release {
        Release {
            version: version.into(),
            assets: vec![Asset {
                name: "rattleyard-v9.0.0-x86_64-pc-windows-msvc.zip".into(),
                url: url.into(),
                size: 1,
                digest: None,
            }],
        }
    }

    #[test]
    fn reads_the_version_homebrew_installs() {
        let cask = "cask \"rattleyard\" do\n  version \"0.42.17\"\n  sha256 \"ab\"\n";
        assert_eq!(homebrew_version(cask).as_deref(), Some("0.42.17"));
        let formula = "class RattleyardCli < Formula\n  on_macos do\n    on_arm do\n      url \"https://github.com/Bigchaka02/RattleYard/releases/download/v0.42.21/rattleyard-cli-v0.42.21-aarch64-apple-darwin.tar.gz\"\n";
        assert_eq!(homebrew_version(formula).as_deref(), Some("0.42.21"));
        let api = r#"{"token":"rattleyard","version":"0.42.20","sha256":"ab"}"#;
        assert_eq!(homebrew_version(api).as_deref(), Some("0.42.20"));
        assert_eq!(homebrew_version("cask \"rattleyard\" do\nend\n"), None);
    }

    #[test]
    fn any_newer_version_from_homebrew_counts() {
        assert!(is_upgrade(Some("0.41.0"), "0.42.17"));
        assert!(is_upgrade(None, "0.42.17"));
        assert!(!is_upgrade(Some("0.42.17"), "0.42.17"));
        assert!(!is_upgrade(Some("0.42.17"), "0.41.0"));
    }

    #[test]
    fn copies_not_from_homebrew_get_the_index_release() {
        let mut index = Index::parse(sample().as_bytes()).unwrap();
        index.rattleyard = Some(release("v9.0.0", "https://example.com/a.zip"));
        let cargo = managed_elsewhere(Path::new("/home/a/.cargo/bin/rattleyard"));
        assert_eq!(cargo.as_ref().unwrap().homebrew_package(), None);
        for managed in [None, cargo.as_ref()] {
            assert_eq!(offered(&index, "0.1.0", managed).unwrap().version, "v9.0.0");
        }
        assert!(offered(&index, "9.0.0", None).is_none());
    }

    #[test]
    fn offers_only_newer_versions() {
        let mut index = Index::parse(sample().as_bytes()).unwrap();
        index.rattleyard = Some(release("v0.4.0", "https://example.com/a.zip"));
        assert!(available(&index, "0.3.9").is_some());
        assert!(available(&index, "0.4.0").is_none());
        assert!(available(&index, "0.5.0").is_none());
        index.rattleyard = None;
        assert!(available(&index, "0.0.1").is_none());
    }

    #[test]
    fn refuses_files_from_elsewhere() {
        let dir = temp_dir("self-elsewhere");
        let exe = dir.join("rattleyard.exe");
        fs::write(&exe, "old").unwrap();
        let paths = Paths::under(dir.join("home"));
        let r = release(
            "v9.0.0",
            "https://github.com/someone/rattleyard/releases/download/v9/x.zip",
        );
        let err = update(&r, Edition::App, Platform::TARGETS[0], &exe, &paths, false, &mut |_| {}).unwrap_err();
        assert!(err.0.contains("no download"), "{err}");
        assert_eq!(fs::read_to_string(&exe).unwrap(), "old");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_path_out_of_our_releases_is_not_ours() {
        let name = "rattleyard-v9.0.0-x86_64-pc-windows-msvc.zip";
        let offered = |name: &str, url: String| {
            let mut r = release("v9.0.0", &url);
            r.assets[0].name = name.into();
            let own = own_portable_download(&r.assets, Platform::TARGETS[0]).is_some();
            assert_eq!(own, !programs(&r, Edition::App).is_empty(), "{url}");
            own
        };
        assert!(offered(name, format!("{DOWNLOADS}v9.0.0/{name}")));
        let lower = DOWNLOADS.to_lowercase();
        assert!(offered(name, format!("{lower}v9.0.0/{name}")), "any letter case");
        for up in ["..", "%2e%2e", ".%2E"] {
            let out = [up; 4].join("/");
            assert!(!offered(
                name,
                format!("{DOWNLOADS}{out}/evil/repo/releases/download/v9/{name}")
            ));
            assert!(!offered(name, format!("{DOWNLOADS}{up}/{name}")));
        }
        assert!(!offered(name, format!("{DOWNLOADS}v9.0.0\\..\\..\\{name}")));
        assert!(!offered(name, format!("{DOWNLOADS}v9.0.0/other.zip?{name}")));
        let climbing = format!("rattleyard-/../../../../../evil/{name}");
        assert!(!offered(&climbing, format!("{DOWNLOADS}v9.0.0/{climbing}")));
    }

    #[test]
    fn finds_the_program_for_every_platform() {
        let mut r = release("v1.0.0", "");
        let targets = [
            "aarch64-apple-darwin.tar.gz",
            "x86_64-apple-darwin.tar.gz",
            "aarch64-pc-windows-msvc.zip",
            "x86_64-pc-windows-msvc.zip",
            "aarch64-unknown-linux-gnu.tar.gz",
            "x86_64-unknown-linux-gnu.tar.gz",
        ];
        // The Linux packages sit in the same release. They belong to the
        // system package manager and must never be taken as the update.
        let packages = [
            "rattleyard_1.0.0-1_amd64.deb",
            "rattleyard_1.0.0-1_arm64.deb",
            "rattleyard-1.0.0-1.x86_64.rpm",
            "rattleyard-1.0.0-1.aarch64.rpm",
        ];
        r.assets = targets
            .iter()
            .flat_map(|t| {
                let cli = t.replace("-linux-gnu", "-linux-static");
                [format!("rattleyard-v1.0.0-{t}"), format!("rattleyard-cli-v1.0.0-{cli}")]
            })
            .chain(["RattleYard-v1.0.0-macos-universal.zip".to_string()])
            .chain(packages.iter().map(|p| p.to_string()))
            .flat_map(|n| [n.clone(), format!("{n}.sha256")])
            .map(|name| Asset {
                url: format!("{DOWNLOADS}v1.0.0/{name}"),
                name,
                size: 1,
                digest: None,
            })
            .collect();
        for (edition, prefix) in [
            (Edition::App, "rattleyard-v1.0.0-"),
            (Edition::Cli, "rattleyard-cli-v1.0.0-"),
        ] {
            let own = programs(&r, edition);
            for p in Platform::TARGETS {
                match assets::resolve(&own, p, Filter::default()) {
                    Resolution::Selected { asset, emulated, .. } => {
                        assert!(asset.name.starts_with(prefix) && !emulated, "{p}: {}", asset.name);
                    }
                    other => panic!("{edition:?} {p}: {other:?}"),
                }
            }
        }
        // Copies from before the command-line edition existed filter nothing
        // out, and still pick the app: its name is the shorter one.
        let unfiltered: Vec<Asset> = r.assets.iter().filter(|a| !is_app_bundle(a)).cloned().collect();
        for p in Platform::TARGETS {
            match assets::resolve(&unfiltered, p, Filter::default()) {
                Resolution::Selected { asset, .. } => assert!(!is_cli_download(&asset.name), "{p}: {}", asset.name),
                other => panic!("{p}: {other:?}"),
            }
        }
    }

    #[test]
    fn never_takes_the_mac_app_bundle() {
        let mut r = release("v1.0.0", "");
        r.assets = [
            "RattleYard-v1.0.0-macos-universal.zip",
            "rattleyard-v1.0.0-macos-universal.zip",
        ]
        .map(|name| Asset {
            url: format!("{DOWNLOADS}v1.0.0/{name}"),
            name: name.into(),
            size: 1,
            digest: None,
        })
        .into();
        assert!(programs(&r, Edition::App).is_empty());
        assert!(programs(&r, Edition::Cli).is_empty());
    }

    #[test]
    fn leaves_managed_copies_alone() {
        assert!(managed_elsewhere(Path::new("/home/a/.cargo/bin/rattleyard")).is_some());
        assert!(managed_elsewhere(Path::new("/opt/homebrew/Cellar/rattleyard/1/bin/rattleyard")).is_some());
        assert!(managed_elsewhere(Path::new("/Applications/RattleYard.app/Contents/MacOS/rattleyard")).is_some());
        assert!(managed_elsewhere(Path::new("/nix/store/abc-rattleyard-1.0.0/bin/rattleyard")).is_some());
        assert!(managed_elsewhere(Path::new("/usr/bin/rattleyard")).is_some());
        assert!(managed_elsewhere(Path::new("/home/a/Downloads/rattleyard")).is_none());
    }

    #[cfg(unix)]
    #[test]
    fn knows_when_replacing_the_app_needs_a_password() {
        let dir = temp_dir("self-locked");
        let exe = dir.join("RattleYard.app/Contents/MacOS/rattleyard");
        fs::create_dir_all(exe.parent().unwrap()).unwrap();
        assert!(!locked(&exe));
        // Not a bundle: nothing for Homebrew to move.
        assert!(!locked(Path::new("/usr/bin/rattleyard")));
        // `/` itself is not writable for a user, as `/Applications` can be.
        assert!(locked(Path::new("/RattleYard.app/Contents/MacOS/rattleyard")) || writable(Path::new("/")));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn updates_the_formula_through_homebrew() {
        for prefix in ["/opt/homebrew", "/home/linuxbrew/.linuxbrew"] {
            let exe = format!("{prefix}/Cellar/rattleyard-cli/1.0.0/bin/rattleyard");
            let m = managed_elsewhere(Path::new(&exe)).unwrap();
            assert_eq!(m.package, Some((Manager::Homebrew, TAP_FORMULA)));
            assert_eq!(m.command.as_deref(), Some("brew upgrade Bigchaka02/tap/rattleyard-cli"));
            assert_eq!(
                formula_link(Path::new(&exe)),
                Some(PathBuf::from(format!("{prefix}/opt/rattleyard-cli/bin/rattleyard")))
            );
        }
        assert_eq!(
            formula_link(Path::new("/opt/homebrew/Cellar/rattleyard/1/bin/rattleyard")),
            None
        );
        assert_eq!(formula_link(Path::new("/home/a/.local/bin/rattleyard")), None);
    }

    #[test]
    fn upgrades_the_cask_from_the_tap_it_came_from() {
        let dir = temp_dir("self-cask-receipt");
        let receipt = dir.join(".metadata/INSTALL_RECEIPT.json");
        fs::create_dir_all(receipt.parent().unwrap()).unwrap();
        assert_eq!(cask_name(&dir), TAP_CASK);
        let from =
            |tap: &str| format!(r#"{{"homebrew_version":"7.0.21","source":{{"tap":"{tap}","version":"0.26.0"}}}}"#);
        fs::write(&receipt, from("homebrew/cask")).unwrap();
        assert_eq!(cask_name(&dir), "rattleyard");
        assert_eq!(
            Manager::HomebrewCask.command_text(Task::Update, cask_name(&dir)),
            "brew upgrade --cask rattleyard"
        );
        fs::write(&receipt, from("Bigchaka02/tap")).unwrap();
        assert_eq!(cask_name(&dir), TAP_CASK);
        fs::write(&receipt, "not json").unwrap();
        assert_eq!(cask_name(&dir), TAP_CASK);
        fs::write(&receipt, r#"{"source":{}}"#).unwrap();
        assert_eq!(cask_name(&dir), TAP_CASK);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn says_the_command_to_run() {
        let cargo = managed_elsewhere(Path::new("/home/a/.cargo/bin/rattleyard")).unwrap();
        assert!(cargo.package.is_none());
        assert!(
            cargo.sentence().contains("`cargo install --git"),
            "{}",
            cargo.sentence()
        );
        assert!(cargo.sentence().contains("--locked"), "{}", cargo.sentence());
        let deb = managed_elsewhere(Path::new("/usr/bin/rattleyard")).unwrap();
        assert!(deb.command.is_none() && !deb.sentence().contains('`'));
    }

    #[test]
    fn tells_scoop_copies_to_update_with_scoop() {
        for exe in [
            "C:/Users/a/scoop/apps/rattleyard/current/rattleyard.exe",
            "C:/Users/a/scoop/apps/rattleyard/0.31.1/rattleyard.exe",
            "D:/Tools/Apps/RattleYard/current/rattleyard.exe",
            "C:/ProgramData/scoop/apps/rattleyard/current/rattleyard.exe",
        ] {
            let m = managed_elsewhere(Path::new(exe)).expect(exe);
            assert_eq!(m.command.as_deref(), Some("scoop update rattleyard"), "{exe}");
            assert!(m.package.is_none());
        }
        // Cargo from a rustup that Scoop installed keeps CARGO_HOME in Scoop's folder.
        let cargo = managed_elsewhere(Path::new("C:/Users/a/scoop/persist/rustup/.cargo/bin/rattleyard.exe")).unwrap();
        assert!(cargo.command.unwrap().starts_with("cargo install"));
        for exe in [
            "C:/Users/a/Downloads/rattleyard/rattleyard.exe",
            "C:/apps/rattleyard.exe",
            "/home/a/apps/rattleyard/1.0/rattleyard",
        ] {
            assert!(managed_elsewhere(Path::new(exe)).is_none(), "{exe}");
        }
        assert_eq!(
            how_to_update(Some(Path::new("D:/Tools/apps/rattleyard/current/rattleyard.exe"))),
            "It was installed with Scoop. Close RattleYard first. Update it with `scoop update rattleyard`."
        );
        assert_eq!(how_to_update(None), "Run `rattleyard update rattleyard`.");
    }

    #[cfg(windows)]
    #[test]
    fn leaves_winget_copies_alone() {
        let local = r"C:\Users\a\AppData\Local\Microsoft\WinGet";
        let packages =
            format!(r"{local}\Packages\RattleYard.RattleYard_Microsoft.Winget.Source_8wekyb3d8bbwe\rattleyard.exe");
        assert!(managed_elsewhere(Path::new(&packages)).is_some());
        assert!(managed_elsewhere(Path::new(&format!(r"{local}\Links\rattleyard.exe"))).is_some());
        assert!(managed_elsewhere(Path::new(r"C:\Program Files\WinGet\Links\rattleyard.exe")).is_some());
        assert!(managed_elsewhere(Path::new(r"C:\Users\a\Downloads\rattleyard\rattleyard.exe")).is_none());
    }

    #[cfg(unix)]
    #[test]
    fn the_program_is_never_missing_during_a_swap() {
        use std::sync::atomic::{AtomicBool, Ordering};
        let dir = temp_dir("self-swap-gap");
        let (exe, new) = (dir.join("rattleyard"), dir.join("fresh"));
        fs::write(&exe, "old").unwrap();
        fs::write(&new, "new").unwrap();
        let done = AtomicBool::new(false);
        let missing = std::thread::scope(|s| {
            let watch = s.spawn(|| {
                let mut missing = 0;
                while !done.load(Ordering::Relaxed) {
                    missing += usize::from(!exe.exists());
                }
                missing
            });
            for _ in 0..500 {
                swap(&new, &exe).unwrap();
            }
            done.store(true, Ordering::Relaxed);
            watch.join().unwrap()
        });
        assert_eq!(missing, 0);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn swaps_in_a_read_only_copy() {
        let dir = temp_dir("self-swap-read-only");
        let (exe, new) = (dir.join("rattleyard"), dir.join("fresh"));
        fs::write(&exe, "old").unwrap();
        fs::write(&new, "new").unwrap();
        let writable = fs::metadata(&new).unwrap().permissions();
        let mut read_only = writable.clone();
        read_only.set_readonly(true);
        fs::set_permissions(&new, read_only).unwrap();
        swap(&new, &exe).unwrap();
        assert_eq!(fs::read_to_string(&exe).unwrap(), "new");
        for f in [&exe, &new] {
            fs::set_permissions(f, writable.clone()).unwrap();
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn swaps_and_cleans_up() {
        let dir = temp_dir("self-swap");
        let (exe, new) = (dir.join("rattleyard"), dir.join("fresh"));
        fs::write(&exe, "old").unwrap();
        fs::write(&new, "new").unwrap();
        swap(&new, &exe).unwrap();
        assert_eq!(fs::read_to_string(&exe).unwrap(), "new");

        fs::write(dir.join(".rattleyard.old-1-2"), "older").unwrap();
        fs::write(dir.join("rattleyard.old-mine"), "keep").unwrap();
        clean_up(&exe);
        assert!(!dir.join(".rattleyard.old-1-2").exists());
        assert!(dir.join("rattleyard.old-mine").exists());

        assert!(swap(&dir.join("missing"), &exe).is_err());
        assert_eq!(fs::read_to_string(&exe).unwrap(), "new");
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 3);
        fs::remove_dir_all(dir).unwrap();
    }
}
