//! The pages about RattleYard: about and agents.

use crate::layout::{breadcrumbs, command, features, json_ld, layout, pixel};
use crate::people::{Contributor, Faces, avatar};
use crate::rattleyard::{API, REPO, SITE, TO_REPO, has_address, own_download, rattleyard_version};
use crate::static_files::{BADGE, asset};
use crate::text::esc;
use rattleyard_core::credits::{self, PEOPLE, Person};
use rattleyard_core::registry::Index;
use serde_json::{Value, json};
use std::fmt::Write;

pub(super) fn agents_page(index: &Index) -> String {
    let not_online = if has_address() {
        ""
    } else {
        "<p class=\"callout plain\">Not online yet. The addresses in this part are placeholders until RattleYard has one of its own.</p>\n"
    };
    let badge = if has_address() {
        format!(
            r#"<p>Every app's page here has a <strong>Listed on RattleYard</strong> badge to copy into its README, linking to that page:</p>
<p><img src="{}" width="116" height="20" alt="Listed on RattleYard"></p>
<pre><code>[![Listed on RattleYard]({SITE}/{BADGE})]({SITE}/apps/&lt;id&gt;/)</code></pre>
"#,
            asset(BADGE)
        )
    } else {
        String::new()
    };
    let body = format!(
        r#"<header class="page-head"><h1>Use RattleYard from AI agents</h1>
<p class="intro">Claude, Codex, Cursor and other agents can search the {n} applications here, find what replaces a program, see which have their proofs checked, and install apps on your computer through RattleYard.</p></header>
<div class="doc">
<h2 id="mcp">{px_native}On your computer: <code>rattleyard mcp</code></h2>
<p>An MCP server that comes with RattleYard. Agents can search, read details, list what RattleYard installed, scan for programs with a Rattle alternative, and install, update or uninstall apps. Each change needs your approval. It refuses downloads it cannot verify and tells you the command to run yourself instead.</p>
{add_local}
<p>Codex, in <code>~/.codex/config.toml</code>:</p>
<pre><code>[mcp_servers.rattleyard]
command = "rattleyard"
args = ["mcp"]</code></pre>
<p>Other agents: run the command <code>rattleyard mcp</code> as a stdio MCP server. <a href="/get/">Get RattleYard</a> first.</p>
<h2>{px_agents}On the web: {api}/mcp</h2>
{not_online}<p>A read-only MCP server for agents that cannot run programs, such as claude.ai and ChatGPT. It searches the registry and returns details and alternatives. It installs nothing.</p>
{add_web}
<h2 id="api">{px_search}Search API</h2>
<pre><code>GET {api}/v1/search?q=json
GET {api}/v1/search?q=chart&amp;need=proofs-checked
GET {api}/v1/alternatives/jq
GET {api}/v1/apps/rjq</code></pre>
<p>Search ranks results the way RattleYard does: searching for a program you use finds what replaces it, and with several words, apps that match more of them come first. <code>need</code> takes feature ids, such as <code>proofs-checked</code>. <code>category</code>, <code>gui</code> (<code>true</code> or <code>false</code>) and <code>license</code> (<code>permissive</code>, <code>copyleft</code>) narrow the results; <code>limit</code> caps them. Queries are not logged.</p>
<p>Each app has a <code>proof</code> with a status, a label, a note and a link to the project's own words. <a href="/{proofs}">What the labels mean</a>.</p>
<h2>{px_list}Data files</h2>
<p>The whole registry as JSON, rebuilt after every change. No key, no limit, any origin.</p>
<ul>
<li><a href="/api/v1/apps.json">/api/v1/apps.json</a>: every application</li>
<li><code>/api/v1/apps/&lt;id&gt;.json</code>: one application with its release file and SHA-256 digest</li>
<li><a href="/api/v1/incumbents.json">/api/v1/incumbents.json</a>: programs RattleYard knows by name</li>
<li><a href="/api/v1/categories.json">/api/v1/categories.json</a></li>
<li><a href="/api/v1/features.json">/api/v1/features.json</a>: features apps can have, with how many apps are known to have each</li>
<li><a href="/api/v1/index.json">/api/v1/index.json</a>: the registry index RattleYard itself reads</li>
<li><a href="/api/v1/openapi.json">/api/v1/openapi.json</a>: OpenAPI description of all of the above</li>
</ul>
<p>Records carry <code>"schema": 1</code>. Within a schema version fields are only added, never renamed or removed. In a terminal, <code>rattleyard search</code>, <code>info</code> and <code>list</code> print the same records with <code>--json</code>.</p>
<h2 id="build">Build on RattleYard</h2>
<p>The search API, the MCP servers and the data files are not only for agents. Some things they make possible:</p>
{ideas}
<h2 id="badge">{px_plus}For app makers</h2>
{badge}<p>Not listed yet? Adding an app takes a four-line file and a pull request: <a {TO_REPO} href="{REPO}/blob/main/CONTRIBUTING.md#add-an-app">Add an app</a>.</p>
</div>
"#,
        n = index.apps.len(),
        api = API,
        proofs = crate::proofs::PATH,
        add_local = command("claude mcp add rattleyard -- rattleyard mcp", ""),
        add_web = command(&format!("claude mcp add --transport http rattleyard-web {API}/mcp"), ""),
        px_native = pixel("native"),
        px_agents = pixel("agents"),
        px_search = pixel("search"),
        px_list = pixel("list"),
        px_plus = pixel("plus"),
        ideas = features(&[
            (
                "puzzle",
                "A browser extension",
                "that suggests a Rattle alternative on the website of the program you are looking at."
            ),
            (
                "compare",
                "A comparison page",
                "for the Rattle apps that do one job, kept current from <code>apps.json</code>."
            ),
            (
                "agents",
                "An agent",
                "that notices an old tool in a project, finds what replaces it and offers to install it with <code>rattleyard mcp</code>."
            ),
            (
                "distro",
                "A Linux distribution or launcher",
                "that offers Rattle software from the same catalog."
            ),
        ]),
    );
    layout(
        "RattleYard MCP server and API: Rattle apps for AI agents",
        "Connect Claude, ChatGPT, Codex or Cursor to RattleYard’s registry of Rattle apps: a local and a remote MCP server, a REST API and open JSON data. No key needed.",
        "agents/",
        &body,
    )
}

/// A person as schema.org sees them, with an id the other pages point to.
pub(super) fn person_ld(p: &Person) -> Value {
    json!({
        "@type": "Person",
        "@id": person_id(p),
        "name": p.name,
        "url": p.github,
        "sameAs": [p.github],
        "memberOf": { "@id": format!("{SITE}/#organization") },
    })
}

fn person_id(p: &Person) -> String {
    format!("{SITE}/about/#{}", p.login.to_lowercase())
}

pub(super) fn rattleyard_ld(index: &Index) -> Vec<Value> {
    let people: Vec<Value> = PEOPLE.iter().map(|p| json!({ "@id": person_id(p) })).collect();
    let mut app = json!({
        "@type": "SoftwareApplication",
        "@id": format!("{SITE}/#app"),
        "name": "RattleYard",
        "description": "A free, open-source app store and package manager for programs written in Rattle. It finds Rattle alternatives to programs you use, says whether their proofs were checked, and installs them on Linux, with an MCP server and a public API for AI agents.",
        "url": format!("{SITE}/"),
        "applicationCategory": "UtilitiesApplication",
        "operatingSystem": "Linux",
        "license": "https://opensource.org/licenses/MIT",
        "codeRepository": REPO,
        "offers": { "@type": "Offer", "price": "0", "priceCurrency": "USD" },
        "author": people,
        "publisher": { "@id": format!("{SITE}/#organization") },
    });
    if let Some(url) = own_download(index) {
        app["softwareVersion"] = json!(rattleyard_version(index));
        app["downloadUrl"] = json!(url);
        app["releaseNotes"] = json!(format!("{REPO}/releases/latest"));
    }
    vec![
        json!({
            "@type": "Organization",
            "@id": format!("{SITE}/#organization"),
            "name": "RattleYard",
            "url": format!("{SITE}/"),
            "logo": format!("{SITE}/logo.png"),
            "sameAs": [REPO],
            "member": people,
        }),
        app,
    ]
}

/// Where the site's borrowed artwork and fonts come from, as their licences ask.
const ARTWORK: &str = r#"<section class="block doc"><h2>Artwork and fonts</h2>
<p>The site is set in Geist and Geist Mono by Vercel, under the SIL Open Font License, which is served beside the fonts.</p></section>
"#;

pub(super) fn about_page(index: &Index, faces: &Faces) -> String {
    let (based_on, based_on_url) = credits::BASED_ON;
    let summary = esc(&credits::summary()).replace(based_on, &format!(r#"<a href="{based_on_url}">{based_on}</a>"#));
    let unofficial = credits::UNOFFICIAL;
    let mut body = format!(
        r#"<header class="page-head"><h1>Who makes RattleYard</h1>
<p class="intro">{summary} {unofficial} It is free and open source under the MIT license, and anyone can add apps and fixes. The programs in it are made by other people: RattleYard lists and installs them.</p></header>
<ul class="people">
"#
    );
    for p in &PEOPLE {
        let mut links = Vec::new();
        links.push(format!(r#"<a href="{}">GitHub ({})</a>"#, esc(p.github), esc(p.login)));
        let _ = writeln!(
            body,
            r#"<li id="{}">{}<h2>{}</h2><p>{}</p></li>"#,
            esc(&p.login.to_lowercase()),
            avatar(faces.team.iter().find(|c| c.login == p.login).unwrap_or(&Contributor {
                login: p.login.to_string(),
                avatar: None,
            })),
            esc(p.name),
            links.join(" · ")
        );
    }
    body.push_str("</ul>\n");
    let _ = writeln!(
        body,
        r#"<section class="block"><h2>Contributing</h2><p class="intro">RattleYard grows through the people who add apps to it.</p>{}</section>"#,
        features(&[
            (
                "plus",
                "Add an app",
                &format!(
                    r#"It takes a four-line file and a pull request. <a {TO_REPO} href="{REPO}/blob/main/CONTRIBUTING.md#add-an-app">How to add an app →</a>"#
                )
            ),
            (
                "bubble",
                "Suggest one",
                &format!(
                    r#"Know a Rattle app that belongs here? <a {TO_REPO} href="{REPO}/issues/new?template=app-suggestion.yml">Suggest it in an issue →</a>"#
                )
            ),
        ])
    );
    if !faces.thanks.is_empty() {
        let grid: String = faces
            .thanks
            .iter()
            .map(|c| {
                format!(
                    r#"<li><a {TO_REPO} href="https://github.com/{0}" title="{0}" aria-label="{0}">{1}</a></li>"#,
                    c.login,
                    avatar(c)
                )
            })
            .collect();
        let _ = writeln!(
            body,
            r#"<section class="block contributors"><h2>Contributors</h2><p class="intro">Thank you to everyone who has added an app, fixed a bug or improved RattleYard.</p><ul class="faces">{grid}</ul></section>"#
        );
    }
    body.push_str(ARTWORK);
    let mut graph = vec![json!({
        "@type": "AboutPage",
        "url": format!("{SITE}/about/"),
        "name": format!("Who makes RattleYard: {}", credits::names()),
        "about": { "@id": format!("{SITE}/#app") },
        "mainEntity": PEOPLE.iter().map(|p| json!({ "@id": person_id(p) })).collect::<Vec<_>>(),
    })];
    graph.extend(PEOPLE.iter().map(person_ld));
    graph.extend(rattleyard_ld(index));
    graph.push(breadcrumbs(&[("RattleYard", ""), ("About", "about/")]));
    body.push_str(&json_ld(graph));
    layout(
        "About RattleYard, the open-source Rattle app store",
        &format!(
            "Who makes RattleYard, the free, open-source and unofficial app store for Rattle programs, and what it is based on. {}",
            credits::summary()
        ),
        "about/",
        &body,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data_files::llms;
    use crate::test_support::{LINUX, RELEASE, index_with, thanks};
    use rattleyard_core::registry::sample;

    #[test]
    fn the_about_page_thanks_each_contributor_with_their_picture() {
        let index = Index::parse(sample().as_bytes()).unwrap();
        assert!(!about_page(&index, &Faces::default()).contains("Contributors</h2>"));
        let faces = Faces {
            team: Vec::new(),
            thanks: thanks(),
        };
        let about = about_page(&index, &faces);
        assert!(about.contains(
            r#"<li><a referrerpolicy="origin" href="https://github.com/Squirreljetpack" title="Squirreljetpack" aria-label="Squirreljetpack"><img class="avatar" src="/avatars/0a1b2c3d4e5f6071.png" width="40" height="40" alt="" loading="lazy"></a></li>"#
        ));
        assert!(about.contains(
            r#"<li><a referrerpolicy="origin" href="https://github.com/erkamyaman" title="erkamyaman" aria-label="erkamyaman"><span class="avatar" aria-hidden="true">E</span></a></li>"#
        ));
    }

    #[test]
    fn team_cards_show_each_persons_picture_or_first_letter() {
        let index = Index::parse(sample().as_bytes()).unwrap();
        let mut faces = Faces::default();
        faces.team.push(Contributor {
            login: PEOPLE[0].login.to_string(),
            avatar: thanks()[0].avatar.clone(),
        });
        let about = about_page(&index, &faces);
        let card = |p: &Person| {
            let id = format!(r#"<li id="{}">"#, p.login.to_lowercase());
            about
                .split(&id)
                .nth(1)
                .unwrap()
                .split("</li>")
                .next()
                .unwrap()
                .to_string()
        };
        assert!(card(&PEOPLE[0]).starts_with(r#"<img class="avatar" src="/avatars/0a1b2c3d4e5f6071.png""#));
        for p in &PEOPLE[1..] {
            assert!(
                card(p).starts_with(r#"<span class="avatar" aria-hidden="true">"#),
                "{}",
                p.login
            );
        }
    }

    #[test]
    fn agents_page_invites_builders_and_app_makers() {
        let index = Index::parse(sample().as_bytes()).unwrap();
        let html = agents_page(&index);
        assert!(html.contains(r#"<h2 id="build">Build on RattleYard</h2>"#));
        assert!(html.contains(r#"<h2 id="badge"><img class="px""#));
        assert!(llms(&index).contains("## For app makers"));
    }

    #[test]
    fn structured_data_names_a_download_only_once_there_is_one() {
        let app = |files: &[&str]| {
            let found = rattleyard_ld(&index_with(files)).into_iter();
            found.last().unwrap()
        };
        let released = app(&[LINUX]);
        assert_eq!(released["softwareVersion"], "9.0.0");
        assert_eq!(released["downloadUrl"], format!("{RELEASE}{LINUX}"));
        assert_eq!(app(&[])["downloadUrl"], Value::Null);
        assert_eq!(app(&[])["operatingSystem"], "Linux");
    }
}
