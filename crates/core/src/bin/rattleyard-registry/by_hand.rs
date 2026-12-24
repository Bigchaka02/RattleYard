//! `summary`: what a New app check that a maintainer started by hand found,
//! for apps that are already listed. The checks are those of a pull request
//! (see `audit`), but nothing is commented on or merged, and an app is not
//! held back by what is wrong with another.

use super::audit::{
    AppReview, Check, FLAGS, LATER_CHECKS, Outcome, Part, SANDBOX, SOURCE, Verdict, add_later, one_line, plain,
    section, worst,
};
use super::compiled::COMPILED;
use super::review::{PROVENANCE, PUBLISHER, VIRUSTOTAL};

const COLUMNS: [&str; 7] = [COMPILED, PROVENANCE, PUBLISHER, VIRUSTOTAL, FLAGS, SOURCE, SANDBOX];

pub fn summary(mut apps: Vec<AppReview>, parts: &[Part]) -> Option<Verdict> {
    for app in &mut apps {
        add_later(app, parts, &LATER_CHECKS);
        // In a pull request these two only advise, and a maintainer reads the
        // comment. Here nobody else does, so what they found counts, and a
        // sandbox that started nothing showed nothing.
        for c in app
            .checks
            .iter_mut()
            .filter(|c| [FLAGS, SANDBOX].contains(&c.name.as_str()))
        {
            let found = parts.iter().find(|p| p.app == app.id && p.check.name == c.name);
            c.outcome = match found.map(|p| p.check.outcome) {
                Some(Outcome::Unproven) | None => Outcome::Human,
                Some(outcome) => outcome,
            };
        }
    }
    let outcome = apps.iter().map(worst).max()?;
    let clear = apps.iter().filter(|a| worst(a) <= Outcome::Unproven).count();
    let head = if clear == apps.len() {
        "✅ Every check that decides ran and passed.\n".to_string()
    } else {
        format!(
            "👀 {clear} of {} apps are clear. Look at the rest:\n\n{}",
            apps.len(),
            open_points(&apps)
        )
    };
    let details: String = apps.iter().map(section).collect();
    let comment = format!(
        "## New app check, by hand\n\n{head}\n{}\n\
         ✅ passed · ⚠️ worth knowing · ➖ could not be confirmed · ⏳ not finished: start this again in some minutes · \
         👀 did not run, or you decide · ❌ failed\n\n\
         Nothing was changed. To pull an app or a release, add it to `registry/security.toml`.\n\n{details}",
        table(&apps)
    );
    Some(Verdict {
        comment,
        outcome,
        until: None,
    })
}

/// One row for each app, one column for each check.
fn table(apps: &[AppReview]) -> String {
    let mut out = format!(
        "| App | {} |\n|---{}|\n",
        COLUMNS.join(" | "),
        "|---".repeat(COLUMNS.len())
    );
    for app in apps {
        let tag = app.target.as_ref().and_then(|t| t.tag.as_deref()).unwrap_or_default();
        out.push_str(&format!("| `{}` {} |", plain(&app.id), plain(tag)));
        for name in COLUMNS {
            let check = app.checks.iter().find(|c| c.name == name);
            out.push_str(&format!(" {} |", check.map_or("", |c| c.outcome.icon())));
        }
        out.push('\n');
    }
    out
}

/// One line for each thing that keeps an app from being clear, worst first,
/// with every app it is true of.
fn open_points(apps: &[AppReview]) -> String {
    let mut points: Vec<(&Check, Vec<String>)> = Vec::new();
    for app in apps {
        for c in app.checks.iter().filter(|c| c.outcome > Outcome::Unproven) {
            let id = format!("`{}`", plain(&app.id));
            match points.iter_mut().find(|(known, _)| *known == c) {
                Some((_, ids)) => ids.push(id),
                None => points.push((c, vec![id])),
            }
        }
    }
    points.sort_by_key(|(c, _)| std::cmp::Reverse(c.outcome));
    points
        .iter()
        .map(|(c, ids)| {
            format!(
                "- {} **{}** ({}): {}\n",
                c.outcome.icon(),
                c.name,
                ids.join(", "),
                one_line(&c.detail)
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(id: &str, virustotal: Check) -> AppReview {
        AppReview {
            id: id.into(),
            added: false,
            markdown: format!("### `{id}`\n\n"),
            checks: vec![Check::new(PROVENANCE, Outcome::Human, "by hand"), virustotal],
            notes: String::new(),
            target: None,
            maker: None,
        }
    }

    fn parts(ids: &[&str]) -> Vec<Part> {
        let part = |app: &&str, name: &str| Part {
            app: app.to_string(),
            check: Check::new(name, Outcome::Pass, "ok"),
        };
        ids.iter()
            .flat_map(|id| LATER_CHECKS.map(|name| part(id, name)))
            .collect()
    }

    #[test]
    fn apps_are_clear_only_when_every_check_that_decides_ran_and_passed() {
        let scanned = || Check::new(VIRUSTOTAL, Outcome::Pass, "No engine flags it.");
        let v = summary(vec![app("a", scanned()), app("b", scanned())], &parts(&["a", "b"])).unwrap();
        assert_eq!(
            v.outcome,
            Outcome::Unproven,
            "a file uploaded by hand is told, not held against it"
        );
        assert!(v.comment.contains("✅ Every check that decides ran and passed."));
        assert!(
            v.comment.contains("| `a`  |  | ➖ |  | ✅ | ✅ | ✅ | ✅ |"),
            "{}",
            v.comment
        );

        // Neither a missing key nor a job that was skipped looks like a pass.
        let no_key = || Check::new(VIRUSTOTAL, Outcome::Human, "Not run: no key.");
        let mut sandbox_failed = parts(&["a", "b"]);
        sandbox_failed.retain(|p| p.app != "b" || p.check.name != SANDBOX);
        let mut nothing_started = sandbox_failed.clone();
        nothing_started.push(Part {
            app: "b".into(),
            check: Check::new(SANDBOX, Outcome::Unproven, "None started."),
        });
        for (apps, parts, point) in [
            (
                [app("a", no_key()), app("b", no_key())],
                parts(&["a", "b"]),
                "0 of 2 apps are clear. Look at the rest:\n\n- 👀 **VirusTotal** (`a`, `b`): Not run: no key.\n\n",
            ),
            (
                [app("a", scanned()), app("b", scanned())],
                sandbox_failed,
                "1 of 2 apps are clear. Look at the rest:\n\n- 👀 **Sandbox run** (`b`): Not run: see the workflow's log.\n\n",
            ),
            (
                [app("a", scanned()), app("b", scanned())],
                nothing_started,
                "1 of 2 apps are clear. Look at the rest:\n\n- 👀 **Sandbox run** (`b`): None started.\n\n",
            ),
        ] {
            let v = summary(apps.to_vec(), &parts).unwrap();
            assert_eq!(v.outcome, Outcome::Human);
            assert!(
                v.comment.contains(point) && !v.comment.contains("✅ Every"),
                "{}",
                v.comment
            );
        }
        assert!(summary(Vec::new(), &[]).is_none());

        // What only advises in a pull request keeps a run by hand from being green.
        for (name, found) in [
            (FLAGS, "`x.sh:1`: sends to webhook.site"),
            (SANDBOX, "started another program: sh"),
        ] {
            let mut parts = parts(&["a"]);
            parts.retain(|p| p.check.name != name);
            parts.push(Part {
                app: "a".into(),
                check: Check::new(name, Outcome::Human, found),
            });
            let v = summary(vec![app("a", scanned())], &parts).unwrap();
            assert_eq!(v.outcome, Outcome::Human);
            assert!(
                v.comment.contains(&format!("- 👀 **{name}** (`a`): {found}")),
                "{}",
                v.comment
            );
        }
    }
}
