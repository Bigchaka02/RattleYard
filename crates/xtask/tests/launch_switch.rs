//! Until the repository variable RATTLEYARD_LIVE is "true", nothing that is
//! scheduled, publishes or deploys starts by itself. The website also waits
//! for RATTLEYARD_SITE, as it needs a domain.

use std::path::Path;

const SWITCH: &str = "vars.RATTLEYARD_LIVE == 'true'";
const SITE: &str = "vars.RATTLEYARD_LIVE == 'true' && vars.RATTLEYARD_SITE == 'true' &&";
/// These check every change from the start, and can do no more than that.
const AWAKE: [&str; 2] = ["ci.yml", "workflows.yml"];

/// The jobs of a workflow, each as its text: they are indented by two spaces.
fn jobs(text: &str) -> Vec<String> {
    let mut jobs: Vec<String> = Vec::new();
    for line in text.split_once("\njobs:\n").expect("jobs").1.lines() {
        if line.starts_with("  ") && !line.starts_with("   ") && !line.trim_start().starts_with('#') {
            jobs.push(String::new());
        }
        if let Some(job) = jobs.last_mut() {
            job.push_str(line);
            job.push('\n');
        }
    }
    jobs
}

/// The value of a key of the job itself, which can go on over deeper lines.
fn value(job: &str, key: &str) -> String {
    let start = format!("    {key}:");
    let mut lines = job.lines().skip_while(|l| !l.starts_with(&start));
    let first = lines.next().unwrap_or_default().trim_start_matches(&start).to_string();
    lines
        .take_while(|l| l.starts_with("     "))
        .fold(first, |all, l| all + l)
}

#[test]
fn nothing_starts_by_itself_before_the_launch() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows");
    let mut seen = 0;
    for file in std::fs::read_dir(dir).unwrap() {
        let path = file.unwrap().path();
        let name = path.file_name().unwrap().to_str().unwrap().to_string();
        let text = std::fs::read_to_string(&path).unwrap().replace("\r\n", "\n");
        if AWAKE.contains(&name.as_str()) {
            for more in [
                "schedule:",
                "workflow_run:",
                "pull_request_target:",
                ": write",
                "secrets.",
            ] {
                assert!(!text.contains(more), "{name} has `{more}`");
            }
            continue;
        }
        for job in jobs(&text) {
            let condition = value(&job, "if");
            if value(&job, "needs").is_empty() {
                let switch = if name == "site.yml" { SITE } else { SWITCH };
                assert!(condition.contains(switch), "{name} starts without the switch:\n{job}");
            } else if condition.contains("always()") || condition.contains("cancelled()") {
                assert!(
                    condition.contains("needs."),
                    "{name} runs after a job that was asleep:\n{job}"
                );
            }
            seen += 1;
        }
    }
    assert!(seen > 15, "only {seen} jobs were found");
}

/// A private repository cannot be checked out without a token that may read it.
#[test]
fn every_job_that_checks_out_may_read_the_repository() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows");
    let mut seen = 0;
    for file in std::fs::read_dir(dir).unwrap() {
        let path = file.unwrap().path();
        let text = std::fs::read_to_string(&path).unwrap().replace("\r\n", "\n");
        let top = text.split("\njobs:\n").next().unwrap();
        for job in jobs(&text).iter().filter(|j| j.contains("uses: actions/checkout@")) {
            let own = value(job, "permissions");
            let may_read = |p: &str| p.contains("contents: read") || p.contains("contents: write");
            assert!(
                if own.is_empty() { may_read(top) } else { may_read(&own) },
                "{}: a job checks out without `contents: read`:\n{job}",
                path.display()
            );
            seen += 1;
        }
    }
    assert!(seen > 5, "{seen}");
}

/// A windowed app that lacks a library in one of the two starts in neither.
#[test]
fn the_sandbox_and_the_install_check_have_the_same_libraries() {
    let libraries = |name: &str| -> Vec<String> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../.github/workflows")
            .join(name);
        let text = std::fs::read_to_string(path).unwrap();
        let list = text.split("--no-install-recommends ").nth(1).unwrap().split("\n      ");
        let mut names: Vec<String> = list
            .take_while(|l| l.starts_with("    ") || l.starts_with("lib"))
            .flat_map(|l| {
                l.split_whitespace()
                    .filter(|w| w.starts_with("lib"))
                    .map(str::to_string)
            })
            .collect();
        names.sort();
        names
    };
    let compat = libraries("compat.yml");
    assert!(compat.iter().any(|l| l == "libgtk-3-0t64"), "{compat:?}");
    assert_eq!(libraries("review.yml"), compat);
}
