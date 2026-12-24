//! The New app check's commands: `review`, `sandbox`, `before-source`,
//! `verdict` and `summary`.

use super::json::{read_json, write_json};
use super::{audit, by_hand, review};
use rattleyard_core::compat;
use rattleyard_core::platform::Os;
use rattleyard_core::policy::{Policy, now_secs};
use std::collections::BTreeMap;
use std::path::Path;

/// Review manifests submitted in a pull request (see `review`), writing the
/// comment to `out`, or an empty file when none needs it. Fails when one is
/// not ready to merge. With `RATTLEYARD_RECHECK=true`, set by the workflow for
/// a pull request with the `recheck` label and for a run by hand, listed apps
/// are reviewed too.
pub(super) fn review_files(dir: &Path, out: &Path, files: &[&str]) -> Result<(), Vec<String>> {
    let author = std::env::var("PR_AUTHOR").ok().filter(|a| !a.is_empty());
    let pr = review::PullRequest {
        recheck: std::env::var("RATTLEYARD_RECHECK").is_ok_and(|v| v == "true"),
        author: author.as_deref(),
    };
    let policy = match std::fs::read_to_string(dir.join("security.toml")) {
        Ok(t) => Policy::parse(&t).map_err(|e| vec![format!("security.toml: {e}")])?,
        Err(_) => Policy::default(),
    };
    let mut vt = review::VirusTotal::from_env();
    if let Some(vt) = vt.as_mut().filter(|_| files.len() > 1) {
        review::send_ahead(files, &policy, vt);
    }
    let now = now_secs();
    let apps: Vec<audit::AppReview> = files
        .iter()
        .filter_map(|f| {
            review::review_one(
                dir,
                Path::new(f),
                &policy,
                vt.as_mut().map(|v| v as &mut dyn review::Scanner),
                &mut review::GitHub,
                now,
                pr,
            )
        })
        .collect();
    for a in &apps {
        for c in &a.checks {
            println!("{}: {}: {:?}: {}", a.id, c.name, c.outcome, c.detail);
        }
    }
    write_json(out, &apps)
}

/// The sandbox's check for each reviewed app, from the runs the workflow
/// made: `<runs>/<app>/<n>/program` names what ran, and `trace/trace.<pid>`
/// is what `strace -ff` saw.
pub(super) fn sandbox_report(review: &Path, runs: &Path, out: &Path) -> Result<(), Vec<String>> {
    let apps: Vec<audit::AppReview> = read_json(review)?;
    let mut parts = Vec::new();
    for app in &apps {
        let Some(target) = &app.target else { continue };
        let check = |o, d: String| audit::Check::new(audit::SANDBOX, o, d);
        let c = if target.linux.is_none() {
            if target.downloads {
                check(audit::Outcome::Unproven, "No Linux x86-64 build to run.".into())
            } else {
                check(
                    audit::Outcome::Pass,
                    "Nothing to run: it installs through package managers.".into(),
                )
            }
        } else {
            sandbox_check(&runs.join(&app.id))
        };
        println!("{}: {:?}: {}", app.id, c.outcome, c.detail);
        parts.push(audit::Part {
            app: app.id.clone(),
            check: c,
        });
    }
    write_json(out, &parts)
}

fn sandbox_check(dir: &Path) -> audit::Check {
    use audit::Outcome;
    const HOME: &str = "/home/sandbox";
    let check = |o, d: String| audit::Check::new(audit::SANDBOX, o, d);
    // Each program, and why it did not start in any of its runs.
    let mut started: BTreeMap<String, Option<String>> = BTreeMap::new();
    let mut findings: Vec<String> = Vec::new();
    let runs = std::fs::read_dir(dir).map(|d| d.flatten().map(|e| e.path()).collect::<Vec<_>>());
    for run in runs.unwrap_or_default() {
        let Ok(program) = std::fs::read_to_string(run.join("program")) else {
            continue;
        };
        let program = program.trim().to_string();
        let mut traces = BTreeMap::new();
        for f in std::fs::read_dir(run.join("trace")).into_iter().flatten().flatten() {
            let name = f.file_name().to_string_lossy().to_string();
            if let Some(pid) = name.strip_prefix("trace.").and_then(|p| p.parse::<u32>().ok()) {
                traces.insert(pid, std::fs::read_to_string(f.path()).unwrap_or_default());
            }
        }
        let trace = audit::program_trace(&traces, &program);
        let output = std::fs::read(run.join("output")).unwrap_or_default();
        let output = String::from_utf8_lossy(&output);
        let exit = audit::sandbox_exit(&traces, &program);
        let why = match &exit {
            Some(exit) if compat::started(exit, &output, Os::Linux) => None,
            Some(_) => Some(compat::detail(&output)),
            None => Some(String::new()),
        };
        let known = started.entry(program.clone()).or_insert_with(|| why.clone());
        if why.is_none() {
            *known = None;
        }
        for f in audit::sandbox_findings(&trace, &program, HOME) {
            if !findings.contains(&f) {
                findings.push(f);
            }
        }
    }
    let name = |p: &str| audit::plain(p.rsplit('/').next().unwrap_or(p));
    if !findings.is_empty() {
        let shown: Vec<String> = findings.iter().take(8).map(|f| audit::plain(f)).collect();
        return check(
            Outcome::Human,
            format!(
                "With no network, run with `--help`, `--version` or no arguments, it did more than print: {}.",
                shown.join("; ")
            ),
        );
    }
    if started.is_empty() {
        return check(Outcome::Unproven, "None of its programs started in the sandbox.".into());
    }
    let not: Vec<String> = started
        .iter()
        .filter_map(|(p, why)| Some((p, why.as_ref()?)))
        .map(|(p, why)| match why.is_empty() {
            true => format!("'{}'", name(p)),
            false => format!("'{}' ({})", name(p), audit::plain(why)),
        })
        .collect();
    if !not.is_empty() {
        return check(
            Outcome::Unproven,
            format!(
                "Did not start in the sandbox, so nobody saw what it does: {}.",
                not.join(", ")
            ),
        );
    }
    let names: Vec<String> = started.keys().map(|p| format!("'{}'", name(p))).collect();
    check(
        Outcome::Pass,
        format!(
            "Ran {} with `--help`, `--version` and no arguments, with no network and fake credentials in its home: it did nothing a maintainer needs to see.",
            names.join(", ")
        ),
    )
}

/// Write the review with the free jobs' parts in it to `out`, for the source
/// review to decide whether it runs (see [`audit::before_source`]).
pub(super) fn before_source(review: &Path, parts: &Path, out: &Path) -> Result<(), Vec<String>> {
    write_json(out, &audit::before_source(read_json(review)?, &job_parts(parts)?))
}

/// Combine the review with the other jobs' parts (every `*.json` in
/// `parts`) into the comment. Prints `outcome=` and `until=` lines for
/// `$GITHUB_OUTPUT`.
pub(super) fn verdict(review: &Path, parts: &Path, others: &Path, out: &Path, auto: bool) -> Result<(), Vec<String>> {
    let apps: Vec<audit::AppReview> = read_json(review)?;
    let others = std::fs::read_to_string(others).map_err(|e| vec![format!("{}: {e}", others.display())])?;
    let others: Vec<String> = others.lines().map(str::to_string).collect();
    report(audit::verdict(apps, job_parts(parts)?, auto, &others), out)
}

/// Like [`verdict`], for a run by hand: every app stands alone, and nothing
/// is merged.
pub(super) fn summary(review: &Path, parts: &Path, out: &Path) -> Result<(), Vec<String>> {
    report(by_hand::summary(read_json(review)?, &job_parts(parts)?), out)
}

fn report(verdict: Option<audit::Verdict>, out: &Path) -> Result<(), Vec<String>> {
    let Some(v) = verdict else {
        println!("outcome=none");
        return Ok(());
    };
    std::fs::write(out, &v.comment).map_err(|e| vec![format!("{}: {e}", out.display())])?;
    let outcome = match v.outcome {
        audit::Outcome::Pass | audit::Outcome::Noted | audit::Outcome::Unproven => "pass",
        audit::Outcome::Wait => "wait",
        audit::Outcome::Human => "human",
        audit::Outcome::Fail => "fail",
    };
    println!("outcome={outcome}");
    println!("until={}", v.until.unwrap_or_default());
    Ok(())
}

fn job_parts(parts: &Path) -> Result<Vec<audit::Part>, Vec<String>> {
    let mut all = Vec::new();
    for (job, checks) in audit::JOBS {
        let file = parts.join(job).join(format!("{job}.json"));
        if file.exists() {
            let found: Vec<audit::Part> = read_json(&file)?;
            all.extend(found.into_iter().filter(|p| checks.contains(&p.check.name.as_str())));
        }
    }
    Ok(all)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_job_reports_only_the_checks_it_ran() {
        let dir = std::env::temp_dir().join(format!("rattleyard-registry-parts-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let part = |name: &str| audit::Part {
            app: "tool".into(),
            check: audit::Check::new(name, audit::Outcome::Pass, "x"),
        };
        for job in ["inspect", "sandbox"] {
            std::fs::create_dir_all(dir.join(job)).unwrap();
            write_json(
                &dir.join(job).join(format!("{job}.json")),
                &[part(audit::SOURCE), part(audit::FLAGS), part(audit::SANDBOX)],
            )
            .unwrap();
        }
        write_json(&dir.join("sandbox/source.json"), &[part(audit::SOURCE)]).unwrap();
        let found: Vec<String> = job_parts(&dir).unwrap().into_iter().map(|p| p.check.name).collect();
        assert_eq!(found, [audit::FLAGS, audit::SANDBOX]);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_sandbox_that_started_nothing_does_not_stop_the_listing() {
        let c = sandbox_check(Path::new("/nonexistent/rattleyard-sandbox-runs"));
        assert_eq!(c.outcome, audit::Outcome::Unproven);
        assert_eq!(c.detail, "None of its programs started in the sandbox.");
    }

    #[test]
    fn a_program_that_could_not_start_is_no_pass() {
        let runs = std::env::temp_dir().join(format!("rattleyard-runs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&runs);
        let run = |n: &str, program: &str, end: &str, output: &str| {
            let dir = runs.join(n);
            std::fs::create_dir_all(dir.join("trace")).unwrap();
            std::fs::write(dir.join("program"), format!("{program}\n")).unwrap();
            std::fs::write(dir.join("output"), output).unwrap();
            let trace = format!("execve(\"{program}\", [\"{program}\"], 0x7ffd /* 3 vars */) = 0\n+++ {end} +++\n");
            std::fs::write(dir.join("trace/trace.2"), trace).unwrap();
        };
        run("1", "/app/tool", "killed by SIGSEGV", "");
        run("2", "/app/tool", "exited with 1", "Usage: tool FILE");
        let c = sandbox_check(&runs);
        assert_eq!(c.outcome, audit::Outcome::Pass, "{}", c.detail);

        let missing =
            "/app/window: error while loading shared libraries: libgtk-3.so.0: cannot open shared object file";
        run("3", "/app/window", "exited with 127", missing);
        let c = sandbox_check(&runs);
        std::fs::remove_dir_all(&runs).unwrap();
        assert_eq!(c.outcome, audit::Outcome::Unproven);
        assert_eq!(
            c.detail,
            format!("Did not start in the sandbox, so nobody saw what it does: 'window' ({missing}).")
        );
    }
}
