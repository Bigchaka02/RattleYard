//! Whether an app's release was built with its proofs checked. Rattle can
//! skip them (`rattle build --unproved`), and then even safe code can corrupt
//! memory. Nothing in a program shows which it was, so this is what the
//! project says, as a claim on the feature [`FEATURE`]. RattleYard does not
//! run proofs itself, and the wording here never says that it did.

use crate::features::{Claim, State};
use crate::platform::Os;
use crate::rattle::Kind;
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

pub fn of(app: &App) -> Proof {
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
    let elsewhere = app.meta.platforms.iter().any(|os| *os != Os::Linux) && kind.is_some();
    let note = [
        Some(status.note()),
        c.note.as_deref(),
        elsewhere.then_some("This is about its Linux x86-64 download only: Rattle compiles for no other system."),
    ];
    proof(
        status,
        note.into_iter().flatten().collect::<Vec<_>>().join(" "),
        Some(c),
    )
}

fn proof(status: Status, note: String, claim: Option<&Claim>) -> Proof {
    Proof {
        status,
        label: status.label(),
        note,
        evidence: claim.map(|c| c.evidence.clone()),
    }
}

/// [`of`] as the state of a feature, for search, filters and comparisons.
pub fn state(app: &App) -> Option<State> {
    match of(app).status {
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
            let p = of(&app);
            assert_eq!((p.status, p.label), (status, status.label()), "{state:?} {kind:?}");
            assert_eq!(p.evidence.is_some(), state.is_some());
            assert_eq!(state_of(&app, FEATURE, None), super::state(&app));
            if status != Status::Unknown {
                assert!(p.note.starts_with(status.note()));
                assert!(p.note.ends_with(" The parser is not covered."), "{}", p.note);
            }
        }
        let mut app = app(Some(State::Yes), native);
        assert!(of(&app).note.contains("RattleYard has not repeated the check."));
        app.meta.platforms.push(Os::Macos);
        assert!(of(&app).note.ends_with("Rattle compiles for no other system."));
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
            let p = of(&app);
            assert_eq!(p.status, Status::Unknown);
            assert_eq!(p.note, format!("{was}; not looked at for v0.4.0 yet."));
            assert_eq!(state_of(&app, FEATURE, None), None, "no filter counts it");
        }
    }
}
