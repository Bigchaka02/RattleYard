//! What the four proof labels mean, and what a proof does and does not tell.

use crate::cards::proof_class;
use crate::layout::{breadcrumbs, json_ld, layout, pixel};
use crate::text::{app_count, esc};
use rattleyard_core::proof::{self, Status};
use rattleyard_core::registry::Index;

pub(super) const PATH: &str = "proofs/";

pub(super) fn proofs_page(index: &Index) -> String {
    let count = |status| {
        let known = index.apps.iter().filter_map(proof::of);
        app_count(known.filter(|p| p.status == status).count())
    };
    let labels: String = [
        (
            Status::Checked,
            "The project says that it built this release with all proofs checked, and every program in it comes from Rattle alone.",
        ),
        (
            Status::Partly,
            "The project says that some parts were built without proofs, or the program is joined with C or Rust code, which proofs do not cover.",
        ),
        (
            Status::Skipped,
            "The project says that it built this release without checking proofs. That is normal for a young language: checking takes long, and not every program passes yet. It says nothing bad about the app.",
        ),
        (
            Status::Unknown,
            "The project does not say, or it said so about another release.",
        ),
    ]
    .map(|(status, meaning)| {
        format!(
            "<li><div class=\"row\"><span class=\"state {}\">{}</span><span class=\"n\">{}</span></div><p>{meaning}</p></li>\n",
            proof_class(status),
            status.label(),
            count(status),
        )
    })
    .concat();
    let mut body = format!(
        r#"<header class="page-head"><h1>What the proof labels mean</h1>
<p class="intro">Rattle can prove things about a program while it compiles it. Each app here has a label for whether its project did that.</p></header>
<ul class="claims labels">
{labels}</ul>
<div class="doc">
<h2>{px_yes}What a checked proof tells you</h2>
<p>The compiler proved that the finished program cannot corrupt its memory: it does not read past the end of a list, use memory it gave back, or have two threads change the same data at once. Bugs of this kind are behind many security holes. The proof holds as far as Rattle’s own assumptions do.</p>
<h2>{px_no}What it does not tell you</h2>
<ul>
<li>That the app does its job well. Rattle can prove that too, but only what the project wrote down to be proved.</li>
<li>That the app means no harm. A program that deletes your files on purpose can have all its proofs checked.</li>
<li>Anything about C or Rust code joined with the program.</li>
</ul>
<h2>{px_who}Who checked</h2>
<p>The project did, not RattleYard. The label repeats what the project says about the release on offer, and each app’s page shows its words with a link. RattleYard only looks at the file itself, to see that Rattle compiled it. A finished program does not show whether its proofs were checked.</p>
<p>Rattle itself is a research preview. Anthropic says that it is not security audited and <a href="https://github.com/anthropics/rattle" rel="noopener">should not be used for deployment</a>.</p>
</div>
"#,
        px_yes = pixel("verified"),
        px_no = pixel("bubble"),
        px_who = pixel("search"),
    );
    body.push_str(&json_ld(vec![breadcrumbs(&[
        ("RattleYard", ""),
        ("What the proof labels mean", PATH),
    ])]));
    layout(
        "Proof labels: what “Proofs checked” means on RattleYard",
        "What the labels Proofs checked, Partly proved, No proofs and Proofs unknown mean for an app written in Rattle, and what a proof does not tell you.",
        PATH,
        &body,
    )
}

/// A proof label that leads to this page.
pub(super) fn proof_link(app: &rattleyard_core::registry::App) -> String {
    let Some(proof) = proof::of(app) else {
        return String::new();
    };
    format!(
        r#"<a class="state {}" href="/{PATH}" title="What this label means">{}</a>"#,
        proof_class(proof.status),
        esc(&proof.label)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use rattleyard_core::registry::sample;

    #[test]
    fn the_page_explains_every_label_and_who_checked() {
        let html = proofs_page(&Index::parse(sample().as_bytes()).unwrap());
        for status in [Status::Checked, Status::Partly, Status::Skipped, Status::Unknown] {
            assert!(html.contains(&format!(">{}</span>", status.label())), "{status:?}");
        }
        assert!(html.contains("The project did, not RattleYard."));
        assert!(html.contains("not security audited"));
    }
}
