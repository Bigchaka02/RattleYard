//! Whether an app's release was built with its proofs checked. Rattle can
//! skip them (`rattle build --unproved`), and then even safe code can corrupt
//! memory. Nothing in a program shows which it was, so this is what the
//! project says, as a claim on the feature [`FEATURE`]. RattleYard does not
//! run proofs itself, and the wording here never says that it did.

use crate::assets::{self, Filter, Resolution};
use crate::features::{Claim, State};
use crate::manifest::{self, Source};
use crate::platform::{Arch, Os, Platform};
use crate::rattle::Kind;
use crate::receipts::Receipt;
use crate::registry::App;
use crate::version;
use serde::Serialize;

/// The feature in `registry/features.toml` whose claims this reads. Its
/// claims are about one release, named in their `version`.
pub const FEATURE: &str = "proofs-checked";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Checked,
    Partly,
    Skipped,
    Unknown,
}

impl Status {
    pub fn label(self) -> &'static str {
        match self {
            Status::Checked => "Proofs checked",
            Status::Partly => "Partly proved",
            Status::Skipped => "No proofs",
            Status::Unknown => "Proofs unknown",
        }
    }

    fn note(self) -> &'static str {
        match self {
            Status::Checked => {
                "The project says this release was built with all its proofs checked. That rules out memory errors, \
                 as far as Rattle's own assumptions hold. RattleYard has not repeated the check."
            }
            Status::Partly => {
                "Part of this app was built without proofs, or is code in another language that proofs do not cover."
            }
            Status::Skipped => {
                "The project says this release was built without checking proofs, so Rattle's safety guarantees do \
                 not apply to it."
            }
            Status::Unknown => "The project does not say whether this release was built with its proofs checked.",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Proof {
    pub status: Status,
    pub label: &'static str,
    pub note: String,
    /// The project's page that says so.
    pub evidence: Option<String>,
    /// The status is the project's own answer, not one that looking at the
    /// file, or a newer release, changed.
    #[serde(skip)]
    pub by_project: bool,
}

impl Proof {
    /// "No proofs: The project says …", for a line of text.
    pub fn line(&self) -> String {
        format!("{}: {}", self.label, self.note)
    }
}

/// The claim about the release on offer, or about an earlier one.
fn claim(app: &App) -> Option<&Claim> {
    let mut claims = app.meta.features.iter();
    claims.find(|c| c.feature == FEATURE && c.holds_on(Some(Os::Linux)))
}

/// The release `claim` is about, when that is not the one on offer.
fn stale<'a>(app: &App, claim: &'a Claim) -> Option<&'a str> {
    let about = claim.version.as_deref().unwrap_or_default();
    let offered = app.meta.latest_version.as_deref().unwrap_or_default();
    (version::display(about) != version::display(offered)).then_some(about)
}

/// The release the app's claim was made for, when a newer one is on offer:
/// a maintainer should look again.
pub fn stale_claim(app: &App) -> Option<&str> {
    stale(app, claim(app)?)
}

/// What there is to say of the proofs of the release on offer. `None` for
/// anything but an application: there is no program to speak of.
pub fn of(app: &App) -> Option<Proof> {
    (app.manifest.kind == manifest::Kind::Application).then(|| judge(app))
}

/// What the app is said to have besides its proofs, which are shown apart.
pub fn other_claims(app: &App) -> impl Iterator<Item = &Claim> {
    app.meta.features.iter().filter(|c| c.feature != FEATURE)
}

fn judge(app: &App) -> Proof {
    let Some(c) = claim(app) else {
        return proof(Status::Unknown, Status::Unknown.note().into(), None);
    };
    if let Some(then) = stale(app, c) {
        let now = match app.meta.latest_version.as_deref() {
            Some(v) => format!("not looked at for {v} yet"),
            None => "not looked at since".into(),
        };
        let then = if then.is_empty() { "another release" } else { then };
        // "Checked for" alone would say more than a "no" or a "partly" did.
        let was = match c.state {
            State::Yes => format!("Checked for {then}"),
            State::No => format!("Built without checking proofs in {then}"),
            _ => format!("Partly proved in {then}"),
        };
        return proof(Status::Unknown, format!("{was}; {now}."), Some(c));
    }
    let kind = app.rattle();
    let status = match (c.state, kind) {
        (State::Yes, Some(Kind::Native)) => Status::Checked,
        (State::Yes, None) => {
            let note = "The project says its proofs were checked, but RattleYard has not looked at how this \
                        release's programs were built yet.";
            return proof(Status::Unknown, note.into(), Some(c));
        }
        (State::Yes, Some(Kind::Mixed | Kind::Partly)) | (State::Partial, _) => Status::Partly,
        (State::No, _) => Status::Skipped,
        (State::Plugin | State::Planned, _) => Status::Unknown,
    };
    // Its files for other systems came out of another compiler.
    let elsewhere = kind.is_some() && runs_elsewhere(app);
    let note = [
        Some(status.note()),
        c.note.as_deref(),
        elsewhere.then_some("This is about its Linux x86-64 download only: Rattle compiles for no other system."),
    ];
    Proof {
        by_project: matches!(
            (c.state, status),
            (State::Yes, Status::Checked) | (State::Partial, Status::Partly) | (State::No, Status::Skipped)
        ),
        ..proof(
            status,
            note.into_iter().flatten().collect::<Vec<_>>().join(" "),
            Some(c),
        )
    }
}

/// Whether the app has a file or package for anything but Linux x86-64.
fn runs_elsewhere(app: &App) -> bool {
    let arm = Platform {
        os: Os::Linux,
        arch: Arch::Aarch64,
    };
    let filter = match app.manifest.install.get(&Os::Linux).map(|o| (o, o.source())) {
        Some((_, Ok(Source::Url(_) | Source::Package(_)))) => None,
        Some((o, Ok(Source::Release(format)))) => Some(Filter {
            pattern: o.asset_pattern.as_deref(),
            arches: &o.arches,
            format,
            allow_deb: true,
            allow_rpm: true,
        }),
        _ => Some(Filter {
            allow_deb: true,
            allow_rpm: true,
            ..Filter::default()
        }),
    };
    app.meta.platforms.iter().any(|os| *os != Os::Linux)
        || filter.is_some_and(|f| !matches!(assets::resolve(&app.meta.assets, arm, f), Resolution::NoMatch(_)))
}

/// [`of`] as someone on `platform` sees it on the app, with its label. `None`
/// on any system but Linux x86-64, whose file it is about. For another file
/// than the one `installed` came from, the label names the release: "Proofs
/// checked in 0.3.0".
pub fn shown(app: &App, platform: Platform, installed: Option<&Receipt>) -> Option<(String, Proof)> {
    let proof = of(app).filter(|_| platform.runs_what_rattle_makes())?;
    let label = match (installed, app.meta.latest_version.as_deref()) {
        (Some(r), Some(v)) if !came_from_it(app, r) => format!("{} in {}", proof.label, version::display(v)),
        _ => proof.label.to_string(),
    };
    Some((label, proof))
}

/// Whether `r` was installed from the very file the registry looked at.
fn came_from_it(app: &App, r: &Receipt) -> bool {
    let offered = app.meta.latest_version.as_deref().unwrap_or_default();
    let Some(file) = app.meta.rattle.as_ref().map(|d| d.file.as_str()) else {
        return false;
    };
    let released = app.meta.assets.iter().find(|a| a.name == file);
    let pinned = app.manifest.install.get(&Os::Linux).and_then(|o| o.sha256.as_deref());
    let looked_at = released
        .and_then(|a| a.digest.as_deref()?.strip_prefix("sha256:"))
        .or(pinned);
    version::display(&r.version) == version::display(offered)
        && looked_at
            .zip(r.sha256.as_deref())
            .is_some_and(|(a, b)| a.eq_ignore_ascii_case(b))
}

fn proof(status: Status, note: String, claim: Option<&Claim>) -> Proof {
    Proof {
        status,
        label: status.label(),
        note,
        evidence: claim.map(|c| c.evidence.clone()),
        by_project: false,
    }
}

/// [`of`] as the state of a feature, for search, filters and comparisons.
pub fn state(app: &App) -> Option<State> {
    match of(app)?.status {
        Status::Checked => Some(State::Yes),
        Status::Partly => Some(State::Partial),
        Status::Skipped => Some(State::No),
        Status::Unknown => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::{Source, state_of};
    use crate::rattle::Download;
    use crate::registry::{Index, sample};

    fn app(state: Option<State>, kind: Option<Kind>) -> App {
        let mut app = Index::parse(sample().as_bytes()).unwrap().apps.remove(0);
        app.meta.latest_version = Some("v0.3.0".into());
        app.meta.platforms = vec![Os::Linux];
        app.meta.rattle = kind.map(Download::example);
        app.meta.features = state
            .map(|state| Claim {
                feature: FEATURE.into(),
                state,
                source: Source::Extracted,
                evidence: "https://github.com/a/b/blob/0/README.md".into(),
                quote: Some("proved".into()),
                checked: None,
                note: Some("The parser is not covered.".into()),
                os: Vec::new(),
                version: Some("v0.3.0".into()),
            })
            .into_iter()
            .collect();
        app
    }

    #[test]
    fn each_claim_gives_the_status_it_supports_and_no_more() {
        let native = Some(Kind::Native);
        for (state, kind, status) in [
            (Some(State::Yes), native, Status::Checked),
            (Some(State::Yes), Some(Kind::Mixed), Status::Partly),
            (Some(State::Yes), Some(Kind::Partly), Status::Partly),
            (Some(State::Yes), None, Status::Unknown),
            (Some(State::Partial), native, Status::Partly),
            (Some(State::No), native, Status::Skipped),
            (None, native, Status::Unknown),
        ] {
            let app = app(state, kind);
            let p = of(&app).unwrap();
            assert_eq!((p.status, p.label), (status, status.label()), "{state:?} {kind:?}");
            assert_eq!(p.evidence.is_some(), state.is_some());
            assert_eq!(state_of(&app, FEATURE, None), super::state(&app));
            if status != Status::Unknown {
                assert!(p.note.starts_with(status.note()));
                assert!(p.note.ends_with(" The parser is not covered."), "{}", p.note);
            }
        }
        let mut app = app(Some(State::Yes), native);
        assert!(
            of(&app)
                .unwrap()
                .note
                .contains("RattleYard has not repeated the check.")
        );
        app.meta.platforms.push(Os::Macos);
        assert!(of(&app).unwrap().note.ends_with("Rattle compiles for no other system."));
    }

    const LINUX: Platform = Platform {
        os: Os::Linux,
        arch: Arch::X86_64,
    };

    #[test]
    fn proofs_say_nothing_about_another_system() {
        let mut app = app(Some(State::Yes), Some(Kind::Native));
        app.meta.assets.clear();
        assert_eq!(state_of(&app, FEATURE, Some(Os::Linux)), Some(State::Yes));
        assert_eq!(state_of(&app, FEATURE, Some(Os::Macos)), None);
        let arm = Platform {
            arch: Arch::Aarch64,
            ..LINUX
        };
        assert!(shown(&app, LINUX, None).is_some() && shown(&app, arm, None).is_none());
        let mut library = app.clone();
        library.manifest.kind = manifest::Kind::Library;
        assert_eq!((of(&library), shown(&library, LINUX, None)), (None, None), "no program");
        assert!(!of(&app).unwrap().note.contains("only"), "{}", of(&app).unwrap().note);
        app.manifest.install.clear();
        app.meta.assets.push(crate::assets::Asset {
            name: "tool-aarch64-linux.tar.gz".into(),
            url: "https://github.com/a/b/releases/download/v0.3.0/tool-aarch64-linux.tar.gz".into(),
            size: 1,
            digest: None,
        });
        assert!(
            of(&app).unwrap().note.contains("Linux x86-64 download only"),
            "ARM64 Linux counts too"
        );
    }

    #[test]
    fn an_installed_app_has_the_status_of_its_own_file() {
        let mut app = app(Some(State::Yes), Some(Kind::Native));
        let file = app.meta.rattle.as_ref().unwrap().file.clone();
        app.meta.assets = vec![crate::assets::Asset {
            url: format!("https://github.com/a/b/releases/download/v0.3.0/{file}"),
            name: file,
            size: 1,
            digest: Some(format!("sha256:{}", "a".repeat(64))),
        }];
        let receipt = |version: &str, sha: &str| Receipt {
            id: app.id().into(),
            name: "Tool".into(),
            version: version.into(),
            method: crate::receipts::Method::Managed {
                format: crate::assets::Format::TarGz,
            },
            source: String::new(),
            verification: crate::receipts::Verification::GithubDigest,
            installed_at: 1,
            files: Vec::new(),
            executables: Vec::new(),
            launch: None,
            gui: false,
            replaces: Vec::new(),
            copies: Default::default(),
            sha256: Some(sha.repeat(64)),
        };
        let label = |r: Receipt| shown(&app, LINUX, Some(&r)).unwrap().0;
        assert_eq!(label(receipt("0.3.0", "a")), "Proofs checked");
        assert_eq!(label(receipt("0.2.0", "a")), "Proofs checked in 0.3.0");
        assert_eq!(label(receipt("0.3.0", "b")), "Proofs checked in 0.3.0");
    }

    #[test]
    fn only_the_projects_own_answer_is_put_in_its_mouth() {
        let by_project = |state, kind| of(&app(Some(state), Some(kind))).unwrap().by_project;
        assert!(by_project(State::Yes, Kind::Native) && by_project(State::Partial, Kind::Mixed));
        assert!(!by_project(State::Yes, Kind::Mixed), "lowered by what the file showed");
    }

    #[test]
    fn a_partly_proved_app_is_not_found_by_who_needs_checked_proofs() {
        assert!(crate::features::meets(FEATURE, State::Yes));
        assert!(!crate::features::meets(FEATURE, State::Partial));
        assert!(crate::features::meets("splits", State::Partial));
    }

    #[test]
    fn a_claim_about_an_older_release_says_nothing_about_this_one() {
        for (state, was) in [
            (State::Yes, "Checked for v0.3.0"),
            (State::No, "Built without checking proofs in v0.3.0"),
            (State::Partial, "Partly proved in v0.3.0"),
        ] {
            let mut app = app(Some(state), Some(Kind::Native));
            assert_eq!(stale_claim(&app), None);
            app.meta.latest_version = Some("0.3.0".into());
            assert_eq!(stale_claim(&app), None, "the same release");
            app.meta.latest_version = Some("v0.4.0".into());
            assert_eq!(stale_claim(&app), Some("v0.3.0"));
            let p = of(&app).unwrap();
            assert_eq!(p.status, Status::Unknown);
            assert_eq!(p.note, format!("{was}; not looked at for v0.4.0 yet."));
            assert_eq!(state_of(&app, FEATURE, None), None, "no filter counts it");
        }
    }
}
