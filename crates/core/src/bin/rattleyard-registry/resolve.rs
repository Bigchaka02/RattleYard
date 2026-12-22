//! Looks applications up on GitHub: the repository, its license and funding,
//! and the release to offer.

use super::compiled;
use super::icon;
use super::release_files::{Files, files};
use super::validate::{Claims, features, select, validate, without_blocked};
use rattleyard_core::manifest::{Kind, Manifest, is_valid_icon};
use rattleyard_core::policy::{Policy, established, large, now_secs};
use rattleyard_core::registry::{App, Meta};
use rattleyard_core::{funding, github, net, parallel, proof, version, virustotal};
use std::collections::BTreeMap;
use std::path::Path;

pub(super) fn enrich(m: Manifest, policy: &Policy) -> Result<Option<Resolved>, String> {
    let (owner, repo) = m.github().ok_or("not a GitHub repository")?;
    let at = |e: rattleyard_core::Error| format!("{}: {e}", m.id);
    let info = github::repo(owner, repo)
        .map_err(at)?
        .ok_or_else(|| format!("{}: repository not found", m.id))?;
    let mut report = Vec::new();
    let mut warn = Vec::new();
    let root = || github::root_names(owner, repo).map_err(|e| e.to_string());
    report.extend(license_check(info.license.as_ref(), root).map_err(|e| format!("{}: {e}", m.id))?);
    if info.archived {
        report.push("repository is archived".to_string());
    }
    let canon = |u: &str| u.trim_end_matches('/').trim_end_matches(".git").to_lowercase();
    if canon(&info.html_url) != canon(&m.repository) {
        warn.push(format!(
            "the repository is now {}; update `repository` in the manifest",
            info.html_url
        ));
    }

    let (funding, funding_unknown) = match funding_links(owner, repo, &info.default_branch) {
        Ok(links) => (links, false),
        Err(e) => {
            report.push(format!(
                "donations: funding file not read, keeping the previous links: {e}"
            ));
            (Vec::new(), true)
        }
    };
    if !funding.is_empty() {
        let labels: Vec<&str> = funding.iter().map(|l| l.label.as_str()).collect();
        report.push(format!("donations: {}", labels.join(", ")));
    }

    let settled = established(info.stargazers_count, info.created_at.as_deref(), now_secs());
    let large_repo = large(info.stargazers_count, info.created_at.as_deref(), now_secs());
    report.push(if settled { "established" } else { "new project" }.into());
    let latest = github::latest_release(owner, repo).map_err(at)?;
    let recent = || github::recent_releases(owner, repo).map_err(at);
    let picked = pick_release(&m.id, latest, recent, policy, &mut report)?;
    if picked.all_blocked {
        println!("{}: left out: every recent release is blocked", m.id);
        return Ok(None);
    }
    let release = picked.release;
    let default_branch = info.default_branch.clone();
    let release_by_actions: Vec<String> = release
        .iter()
        .flat_map(|r| &r.assets)
        .filter(|a| a.uploaded_by_actions())
        .map(|a| a.name.clone())
        .collect();
    let uploaded_by_actions = release.as_ref().map(by_actions).unwrap_or_default();
    let found = files(&m, release.as_ref());
    let Files {
        assets: assets_kept,
        platforms,
        lines,
    } = found?;
    report.extend(lines);

    let icon = m
        .icon
        .clone()
        .or_else(|| {
            (info.owner.kind == "Organization")
                .then(|| format!("https://avatars.githubusercontent.com/u/{}?s=128&v=4", info.owner.id))
        })
        .or_else(|| {
            let found = repo_icon(owner, repo, &info.default_branch, &m);
            report.push(match &found {
                Some(url) => format!("icon from the repository: {url}"),
                None => "no icon: set `icon` in the manifest to show one".into(),
            });
            found
        });

    let app = App {
        meta: Meta {
            description: info.description.unwrap_or_default(),
            stars: info.stargazers_count,
            license: info.license.and_then(|l| l.spdx_id).filter(|s| s != "NOASSERTION"),
            homepage: info.homepage.filter(|h| h.starts_with("https://")),
            archived: info.archived,
            pushed_at: info.pushed_at,
            latest_version: release.as_ref().map(|r| r.tag_name.clone()),
            released_at: release.and_then(|r| r.published_at),
            assets: assets_kept,
            tested: Vec::new(),
            features: Vec::new(),
            platforms,
            icon,
            unofficial: m.unofficial.clone(),
            keywords: m.keywords.clone(),
            rattle: None,
            repo_id: (info.id != 0).then_some(info.id),
            owner_id: Some(info.owner.id),
            created_at: info.created_at,
            new_project: !settled,
            large_repo,
            attested: Vec::new(),
            uploaded_by_actions: if settled { Vec::new() } else { uploaded_by_actions },
            verified_build: None,
            funding,
        },
        manifest: m,
    };
    Ok(Some(Resolved {
        app,
        report,
        warn,
        funding_unknown,
        by_actions: release_by_actions,
        default_branch,
    }))
}

/// The sha256 of each file of `release` that a GitHub Actions bot uploaded.
pub(super) fn by_actions(release: &github::Release) -> Vec<String> {
    release
        .assets
        .iter()
        .filter(|a| a.uploaded_by_actions())
        .filter_map(|a| a.digest.as_deref().and_then(virustotal::sha256_of))
        .map(|sha| sha.to_ascii_lowercase())
        .collect()
}

/// An icon among the repository's own files, for an application with no
/// `icon` and no organisation avatar.
fn repo_icon(owner: &str, repo: &str, branch: &str, m: &Manifest) -> Option<String> {
    let paths = github::file_paths(owner, repo, branch)
        .map_err(|e| eprintln!("{}: listing files for an icon: {e}", m.id))
        .ok()?;
    let mut names = vec![m.id.as_str(), m.name.as_str(), repo];
    names.extend(m.binaries.iter().map(String::as_str));
    icon::find(
        &paths,
        &names,
        |path| format!("https://raw.githubusercontent.com/{owner}/{repo}/HEAD/{path}"),
        |url| net::get_bytes(url, icon::MAX_BYTES).ok(),
    )
    .filter(|url| is_valid_icon(url))
}

pub(super) struct Resolved {
    pub(super) app: App,
    /// What installs on each platform, for the log.
    pub(super) report: Vec<String>,
    /// For a maintainer to look at.
    pub(super) warn: Vec<String>,
    /// The funding file could not be read, so `app.meta.funding` says nothing.
    pub(super) funding_unknown: bool,
    /// The name of each release file GitHub Actions uploaded.
    pub(super) by_actions: Vec<String>,
    pub(super) default_branch: String,
}

#[derive(Debug, Default)]
struct Picked {
    release: Option<github::Release>,
    all_blocked: bool,
}

/// The release to offer: `latest`, unless `security.toml` blocks it. Then
/// the newest recent release that is not blocked. `recent` is called only
/// when `latest` is blocked.
fn pick_release(
    id: &str,
    latest: Option<github::Release>,
    recent: impl FnOnce() -> Result<Vec<github::Release>, String>,
    policy: &Policy,
    report: &mut Vec<String>,
) -> Result<Picked, String> {
    let Some(latest) = latest else {
        return Ok(Picked::default());
    };
    let blocked = |r: &github::Release| policy.blocks_version(id, &r.tag_name).is_some();
    if !blocked(&latest) {
        return Ok(Picked {
            release: Some(latest),
            ..Picked::default()
        });
    }
    report.push(format!("{} is blocked in security.toml", latest.tag_name));
    match recent()?.into_iter().find(|r| !blocked(r)) {
        Some(r) => {
            report.push(format!("offering {} instead", r.tag_name));
            Ok(Picked {
                release: Some(r),
                ..Picked::default()
            })
        }
        None => Ok(Picked {
            all_blocked: true,
            ..Picked::default()
        }),
    }
}

/// The manifests named by `ids`, how many there are in all, the claims of
/// every app and the policy, all of them valid.
fn chosen(dir: &Path, ids: &[&str]) -> Result<(Vec<Manifest>, usize, Claims, Policy), Vec<String>> {
    let (manifests, incumbents, policy) = validate(dir)?;
    // Against every manifest: the apps not named have claims too.
    let (_, claims) = features(dir, &manifests, &incumbents)?;
    let total = manifests.len();
    let named = without_blocked(select(manifests, ids)?, &policy);
    Ok((named, total, claims, policy))
}

pub(super) fn check(dir: &Path, ids: &[&str]) -> Result<(), Vec<String>> {
    let (chosen, total, mut claims, policy) = chosen(dir, ids)?;
    if chosen.is_empty() {
        println!("{total} manifests are valid; none to resolve.");
        return Ok(());
    }
    // The New app check scans on VirusTotal, not this.
    let compiled::Marked { resolved, failed, .. } = compiled::mark(
        resolve(chosen, &policy)?,
        &BTreeMap::new(),
        &policy,
        &mut compiled::get,
        None,
    );
    for mut r in resolved.iter().map(|r| r.app.clone()) {
        r.meta.features = claims.remove(r.id()).unwrap_or_default();
        if let Some(then) = proof::stale_claim(&r) {
            println!(
                "warning: {}: `{}` is about {then}, and {} is offered: look at how that one was built",
                r.id(),
                proof::FEATURE,
                r.meta.latest_version.as_deref().unwrap_or("no release")
            );
        }
    }
    for r in &resolved {
        for w in &r.warn {
            println!("warning: {}: {w}", r.app.manifest.id);
        }
    }
    if !failed.is_empty() {
        return Err(failed.into_iter().map(|(_, why)| why).collect());
    }
    println!("{} of {total} applications resolve.", resolved.len());
    Ok(())
}

/// The donation links in the repository's funding file, else in the
/// owner's `.github` repository, where GitHub also looks. An error when the
/// answer is unknown, not when there is no file.
fn funding_links(owner: &str, repo: &str, branch: &str) -> rattleyard_core::Result<Vec<funding::Link>> {
    let text = funding_text(
        |repo, branch, path| github::raw_file(owner, repo, branch, path),
        repo,
        branch,
    )?;
    Ok(text.map(|t| funding::parse(&t)).unwrap_or_default())
}

/// The funding file `read` finds first. A file that could not be read may be
/// the one that counts, so it stops the search rather than being skipped.
fn funding_text(
    read: impl Fn(&str, &str, &str) -> rattleyard_core::Result<Option<String>>,
    repo: &str,
    branch: &str,
) -> rattleyard_core::Result<Option<String>> {
    let first = |repo: &str, branch: &str| -> rattleyard_core::Result<Option<String>> {
        for path in funding::PATHS {
            if let Some(text) = read(repo, branch, path)? {
                return Ok(Some(text));
            }
        }
        Ok(None)
    };
    match first(repo, branch)? {
        None if repo != ".github" => first(".github", "HEAD"),
        found => Ok(found),
    }
}

/// RattleYard lists open-source applications only. `Ok(Some(_))` is a line
/// for the reviewer when GitHub cannot tell which license the repository
/// has. `root` lists the repository's top level, read only when GitHub
/// found no license, since it misses some layouts (a `LICENSES` folder).
fn license_check(
    license: Option<&github::License>,
    root: impl FnOnce() -> Result<Vec<String>, String>,
) -> Result<Option<String>, String> {
    const UNRECOGNISED: &str = "GitHub does not recognise the license: check that it is open source";
    match license.and_then(|l| l.spdx_id.as_deref()) {
        Some("NOASSERTION") => Ok(Some(UNRECOGNISED.into())),
        Some(_) => Ok(None),
        None if root()?.iter().any(|n| is_license_name(n)) => Ok(Some(UNRECOGNISED.into())),
        None => Err("the repository has no license, so it is not open source: \
             add a LICENSE file with an open-source license"
            .into()),
    }
}

fn is_license_name(name: &str) -> bool {
    let n = name.to_ascii_uppercase();
    ["LICENSE", "LICENCE", "COPYING"].iter().any(|p| n.starts_with(p))
}

/// Fetch and check every application, printing what each installs per platform.
fn resolve(manifests: Vec<Manifest>, policy: &Policy) -> Result<Vec<Resolved>, Vec<String>> {
    let (resolved, failed) = resolve_each(manifests, policy);
    if failed.is_empty() {
        Ok(resolved)
    } else {
        Err(failed.into_iter().map(|(_, why)| why).collect())
    }
}

/// Like [`resolve`], with each application that failed apart: its id and why.
pub(super) fn resolve_each(manifests: Vec<Manifest>, policy: &Policy) -> (Vec<Resolved>, Vec<(String, String)>) {
    let results = parallel::map(&manifests, 8, |m| enrich(m.clone(), policy));
    let mut resolved = Vec::new();
    let mut failed = Vec::new();
    for (Manifest { id, .. }, r) in manifests.into_iter().zip(results) {
        match r.unwrap_or_else(|_| Err("worker panicked".into())) {
            Ok(Some(r)) => {
                let app = &r.app;
                println!(
                    "{} {} ({}★)",
                    app.manifest.id,
                    app.meta
                        .latest_version
                        .as_deref()
                        .map(version::display)
                        .unwrap_or("no release"),
                    app.meta.stars
                );
                for line in &r.report {
                    println!("    {line}");
                }
                if app.meta.platforms.is_empty() && app.manifest.kind == Kind::Application {
                    failed.push((
                        id,
                        format!(
                            "{}: no download for Linux x86-64, the only system Rattle compiles for",
                            app.manifest.id
                        ),
                    ));
                    continue;
                }
                resolved.push(r);
            }
            Ok(None) => {}
            Err(e) => failed.push((id, e)),
        }
    }
    (resolved, failed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{NEW, OLD, registry, release};

    #[test]
    fn check_still_validates_the_whole_registry() {
        // `two` duplicates `one`'s repository, so checking no application at all must still fail.
        let dir = registry("whole", &[("one", "a/one"), ("two", "a/one"), ("three", "a/three")]);
        let errors = check(&dir, &[]).unwrap_err();
        std::fs::remove_dir_all(dir).unwrap();
        assert_eq!(errors, ["`two` and `one` list the same repository"]);
    }

    #[test]
    fn check_without_ids_needs_no_network() {
        let dir = registry("offline", &[("one", "a/one")]);
        let result = check(&dir, &[]);
        std::fs::remove_dir_all(dir).unwrap();
        assert_eq!(result, Ok(()));
    }

    #[test]
    fn an_app_is_checked_beside_other_apps_with_claims() {
        let dir = registry("claims", &[("one", "a/one"), ("two", "a/two")]);
        std::fs::create_dir(dir.join("claims")).unwrap();
        std::fs::write(
            dir.join("features.toml"),
            "[[feature]]\nid = \"proofs-checked\"\nname = \"Proofs checked\"\ndescription = \"x\"\n",
        )
        .unwrap();
        let claim = "[proofs-checked]\nversion = \"v1\"\nstate = \"yes\"\nsource = \"extracted\"\n\
                     evidence = \"https://github.com/a/two/blob/main/README.md\"\nquote = \"proved\"\n";
        std::fs::write(dir.join("claims/two.toml"), claim).unwrap();
        let found = chosen(&dir, &["one"]);
        std::fs::remove_dir_all(dir).unwrap();
        let (named, total, claims, _) = found.unwrap();
        assert_eq!((crate::test_support::ids(&named), total), (vec!["one"], 2));
        assert_eq!(claims["two"].len(), 1);
    }

    #[test]
    fn check_rejects_an_unknown_id_before_any_request() {
        let dir = registry("missing", &[("one", "a/one")]);
        let errors = check(&dir, &["gone"]).unwrap_err();
        std::fs::remove_dir_all(dir).unwrap();
        assert_eq!(errors, ["no manifest with id `gone` (expected apps/gone.toml)"]);
    }

    fn pick(policy: &Policy, latest: github::Release, recent: Vec<github::Release>) -> (Picked, bool) {
        let mut asked = false;
        let picked = pick_release(
            "tool",
            Some(latest),
            || {
                asked = true;
                Ok(recent)
            },
            policy,
            &mut Vec::new(),
        )
        .unwrap();
        (picked, asked)
    }

    fn tag(p: &Picked) -> Option<&str> {
        p.release.as_ref().map(|r| r.tag_name.as_str())
    }

    #[test]
    fn the_newest_release_is_offered_the_day_it_is_published() {
        let (p, asked) = pick(&Policy::default(), release("v3", NEW), vec![]);
        assert_eq!((tag(&p), asked), (Some("v3"), false));
    }

    #[test]
    fn a_blocked_release_gives_way_even_when_old() {
        let policy =
            Policy::parse("[[block]]\napp = \"tool\"\nversions = [\"v2\"]\nreason = \"x\"\ndate = \"2026-12-17\"\n")
                .unwrap();
        let (p, _) = pick(
            &policy,
            release("v2", OLD),
            vec![release("v2", OLD), release("v1", OLD)],
        );
        assert_eq!(tag(&p), Some("v1"));
    }

    #[test]
    fn nothing_is_offered_when_every_release_is_blocked() {
        let policy = Policy::parse(
            "[[block]]\napp = \"tool\"\nversions = [\"v1\", \"v2\"]\nreason = \"x\"\ndate = \"2026-12-17\"\n",
        )
        .unwrap();
        let (p, _) = pick(
            &policy,
            release("v2", NEW),
            vec![release("v2", NEW), release("v1", OLD)],
        );
        assert_eq!((tag(&p), p.all_blocked), (None, true));
    }

    #[test]
    fn a_repository_needs_a_license() {
        let l = |id: &str| github::License {
            spdx_id: Some(id.into()),
        };
        let root = |names: &[&str]| {
            let names: Vec<String> = names.iter().map(|n| n.to_string()).collect();
            move || Ok(names)
        };
        let unread = || -> Result<Vec<String>, String> { panic!("read the repository for a known license") };
        assert_eq!(license_check(Some(&l("MIT")), unread), Ok(None));
        assert!(license_check(Some(&l("NOASSERTION")), unread).unwrap().is_some());
        assert!(license_check(None, root(&["README.md", "src"])).is_err());
        assert!(license_check(Some(&github::License { spdx_id: None }), root(&[])).is_err());
        assert!(license_check(None, root(&["LICENSES", "src"])).unwrap().is_some());
    }

    #[test]
    fn a_funding_file_that_cannot_be_read_is_not_taken_for_none() {
        use std::cell::RefCell;
        let asked = RefCell::new(Vec::new());
        let read = |status: &'static str| {
            let asked = &asked;
            move |repo: &str, _: &str, path: &str| -> rattleyard_core::Result<Option<String>> {
                asked.borrow_mut().push(format!("{repo}/{path}"));
                match (repo, status) {
                    (".github", _) => Ok(Some("github: org\n".into())),
                    (_, "404") => Ok(None),
                    _ => Err(rattleyard_core::Error::new("HTTP 429")),
                }
            }
        };
        assert!(funding_text(read("429"), "tool", "main").is_err());
        assert_eq!(*asked.borrow(), ["tool/.github/FUNDING.yml"]);

        asked.borrow_mut().clear();
        assert_eq!(
            funding_text(read("404"), "tool", "main").unwrap().as_deref(),
            Some("github: org\n")
        );
        assert_eq!(asked.borrow().len(), funding::PATHS.len() + 1);
    }
}
