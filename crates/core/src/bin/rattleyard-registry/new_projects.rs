//! Extra checks on a new project: how each release's files were made.

use super::build::same_manifest;
use super::reconcile::{Alerts, release_blocked, with_repo_facts};
use super::release_files::offered_files;
use super::verified;
use rattleyard_core::policy::Policy;
use rattleyard_core::registry::App;
use rattleyard_core::virustotal;
use std::collections::BTreeMap;

/// How a new project's offered files were made, weakest first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Provenance {
    /// A person uploaded at least one of them.
    Person,
    /// GitHub Actions uploaded every one.
    Actions,
    /// GitHub attests the build of every one.
    Attested,
}

fn provenance(app: &App) -> Option<Provenance> {
    let shas: Vec<String> = offered_files(&app.manifest, &app.meta.assets)
        .iter()
        .filter_map(|f| f.digest.as_deref().and_then(virustotal::sha256_of))
        .map(|sha| sha.to_ascii_lowercase())
        .collect();
    if shas.is_empty() {
        return None;
    }
    let all = |list: &[String]| shas.iter().all(|s| list.contains(s));
    Some(if all(&app.meta.attested) {
        Provenance::Attested
    } else if all(&app.meta.uploaded_by_actions) {
        Provenance::Actions
    } else {
        Provenance::Person
    })
}

/// A new project's new release is held, and the previous one offered, when
/// its files were made less verifiably than the release RattleYard offered
/// before: a hijacked account most easily ships malware by uploading it by
/// hand, outside the project's own release workflow.
pub(super) fn hold_weaker_releases(
    apps: &mut [App],
    before: &BTreeMap<String, App>,
    policy: &Policy,
    alerts: &mut Alerts,
) {
    for app in apps.iter_mut() {
        let Some(prev) = before.get(app.id()) else { continue };
        if !app.new_project() || release_blocked(prev, policy) || same_offer(prev, app) {
            continue;
        }
        let (Some(was), Some(now)) = (provenance(prev), provenance(app)) else {
            continue;
        };
        let fresh = app.meta.latest_version.clone().unwrap_or_default();
        if now >= was || policy.accepts_version(app.id(), &fresh) {
            continue;
        }
        let old = prev.meta.latest_version.clone().unwrap_or_default();
        let (now, was) = (describe(now), describe(was));
        let change = if fresh == old {
            format!("{fresh}'s files are now {now}, but were {was}")
        } else {
            format!("{fresh}'s files were {now}, but {old}'s were {was}")
        };
        alerts.add(
            app.id(),
            format!(
                "Held: {change}. If that is expected, add \
                 `[[accept]] app = \"{}\" version = \"{fresh}\"` to security.toml",
                app.id()
            ),
        );
        alerts.add(
            app.id(),
            format!("RattleYard keeps offering {old} until this is resolved."),
        );
        *app = with_repo_facts(prev, app);
    }
}

fn same_offer(prev: &App, fresh: &App) -> bool {
    prev.meta.latest_version == fresh.meta.latest_version
        && (!same_manifest(prev, &fresh.manifest) || verified::same_files(prev, fresh))
}

fn describe(p: Provenance) -> &'static str {
    match p {
        Provenance::Person => "uploaded by a person",
        Provenance::Actions => "uploaded by GitHub Actions",
        Provenance::Attested => "attested by GitHub",
    }
}

/// Record which offered files of each new project GitHub has a build
/// attestation for. A file the previous index (`before`) has an answer for
/// keeps it, so only new files cost a request.
pub(super) fn check_attestations(
    apps: &mut [App],
    before: &BTreeMap<String, App>,
    policy: &Policy,
    lookup: &mut dyn FnMut(&str, &str, &str) -> Result<bool, String>,
) {
    let seen = |a: &App| -> Vec<(String, bool)> {
        offered_files(&a.manifest, &a.meta.assets)
            .iter()
            .filter_map(|f| f.digest.as_deref().and_then(virustotal::sha256_of))
            .map(|sha| {
                let sha = sha.to_ascii_lowercase();
                let yes = a.meta.attested.contains(&sha);
                (sha, yes)
            })
            .collect()
    };
    let known: BTreeMap<String, bool> = before.values().filter(|a| a.new_project()).flat_map(seen).collect();
    for app in apps.iter_mut() {
        if !app.new_project() {
            app.meta.attested.clear();
            continue;
        }
        let Some((owner, repo)) = app.manifest.github().map(|(o, r)| (o.to_string(), r.to_string())) else {
            continue;
        };
        let mut attested = Vec::new();
        let mut unknown = false;
        for (sha, _) in seen(app) {
            let yes = match known.get(&sha) {
                Some(&yes) => yes,
                None => lookup(&owner, &repo, &sha).unwrap_or_else(|e| {
                    println!("{}: build attestation: {e}", app.id());
                    unknown = true;
                    false
                }),
            };
            if yes && !attested.contains(&sha) {
                attested.push(sha);
            }
        }
        app.meta.attested = attested;
        if unknown && let Some(prev) = before.get(app.id()).filter(|p| !release_blocked(p, policy)) {
            *app = with_repo_facts(prev, app);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resolve::by_actions;
    use crate::test_support::{NEW, SHA, TAR, new_project, release};
    use rattleyard_core::github;

    fn attest(apps: &mut [App], before: &BTreeMap<String, App>, answer: bool) -> u32 {
        let mut asked = 0;
        check_attestations(apps, before, &Policy::default(), &mut |owner, repo, sha| {
            assert_eq!((owner, repo, sha), ("a", "tool", SHA));
            asked += 1;
            Ok(answer)
        });
        asked
    }

    #[test]
    fn new_projects_record_attested_files_and_reuse_the_answer() {
        let mut apps = [new_project(&[TAR])];
        assert_eq!(attest(&mut apps, &BTreeMap::new(), true), 1);
        assert_eq!(apps[0].meta.attested, [SHA]);

        let before = BTreeMap::from([("tool".to_string(), apps[0].clone())]);
        let mut again = [new_project(&[TAR])];
        assert_eq!(attest(&mut again, &before, false), 0);
        assert_eq!(again[0].meta.attested, [SHA]);
    }

    #[test]
    fn a_failed_attestation_lookup_keeps_the_previous_release() {
        let prev = new_project(&[TAR]);
        let before = BTreeMap::from([("tool".to_string(), prev.clone())]);
        let mut fresh = prev.clone();
        fresh.meta.latest_version = Some("v2".into());
        fresh.meta.assets[0].digest = Some(format!("sha256:{}", sha_of(2)));
        let mut apps = [fresh];
        check_attestations(&mut apps, &before, &Policy::default(), &mut |_, _, _| {
            Err("HTTP 502".into())
        });
        assert_eq!(apps[0], prev);
    }

    #[test]
    fn a_release_uploaded_by_hand_after_one_from_actions_is_held() {
        let mut prev = new_project(&[TAR]);
        prev.meta.uploaded_by_actions = vec![SHA.into()];
        let before = BTreeMap::from([("tool".to_string(), prev)]);
        let mut fresh = new_project(&[TAR]);
        fresh.meta.latest_version = Some("v2".into());
        let mut alerts = Alerts::default();

        let mut apps = [fresh.clone()];
        hold_weaker_releases(&mut apps, &before, &Policy::default(), &mut alerts);
        assert_eq!(apps[0].meta.latest_version.as_deref(), Some("v1"));
        assert!(alerts.0["tool"][0].starts_with("Held: v2's files were uploaded by a person"));

        let accepted = Policy::parse("[[accept]]\napp = \"tool\"\nversion = \"v2\"\n").unwrap();
        let mut apps = [fresh.clone()];
        hold_weaker_releases(&mut apps, &before, &accepted, &mut Alerts::default());
        assert_eq!(apps[0].meta.latest_version.as_deref(), Some("v2"));

        fresh.meta.uploaded_by_actions = vec![SHA.into()];
        let mut apps = [fresh];
        hold_weaker_releases(&mut apps, &before, &Policy::default(), &mut Alerts::default());
        assert_eq!(apps[0].meta.latest_version.as_deref(), Some("v2"));
    }

    #[test]
    fn a_file_added_by_hand_to_a_release_from_actions_is_held() {
        let mut prev = new_project(&[TAR]);
        prev.meta.uploaded_by_actions = vec![SHA.into()];
        let before = BTreeMap::from([("tool".to_string(), prev.clone())]);
        let mut fresh = prev.clone();
        fresh.meta.assets[0].name = "tool-x86_64-linux.tar.gz".into();
        fresh.meta.assets[0].digest = Some(format!("sha256:{}", sha_of(2)));
        let mut alerts = Alerts::default();
        let mut apps = [fresh];
        hold_weaker_releases(&mut apps, &before, &Policy::default(), &mut alerts);
        assert_eq!(apps[0].meta.assets, prev.meta.assets);
        assert!(alerts.0["tool"][0].starts_with("Held: v1's files are now uploaded by a person"));
    }

    #[test]
    fn a_bot_other_than_actions_does_not_count_as_actions() {
        let mut r = published("v1", &sha_of(1));
        let mut upload = |login: &str| {
            r.assets[0].uploader = Some(github::Account {
                login: login.into(),
                kind: "Bot".into(),
                created_at: None,
                public_repos: None,
                followers: None,
            });
            by_actions(&r)
        };
        assert_eq!(upload("github-actions[bot]"), [sha_of(1)]);
        assert!(upload("someones-app[bot]").is_empty());
    }

    fn sha_of(n: u32) -> String {
        format!("{n:064x}")
    }

    fn published(tag: &str, sha: &str) -> github::Release {
        let mut r = release(tag, NEW);
        r.assets[0].digest = Some(format!("sha256:{sha}"));
        r
    }

    #[test]
    fn established_projects_are_not_looked_up() {
        let mut apps = [new_project(&[TAR])];
        apps[0].meta.new_project = false;
        apps[0].meta.attested = vec![SHA.into()];
        assert_eq!(attest(&mut apps, &BTreeMap::new(), true), 0);
        assert!(apps[0].meta.attested.is_empty());
    }
}
