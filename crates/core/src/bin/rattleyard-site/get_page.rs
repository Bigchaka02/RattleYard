//! The Get page, where people download RattleYard, or build it for as long
//! as it has no release.

use crate::layout::{command, icon, layout, pixel};
use crate::rattleyard::{
    BUILD, NEEDS, REPO, RUNS_ON, SAFETY, SITE, TO_REPO, own_download, own_stars, rattleyard_version,
};
use crate::text::{esc, stars};
use rattleyard_core::registry::Index;

/// The closing panel: RattleYard installs and updates all of this.
pub(super) fn get_panel() -> String {
    format!(
        "<aside class=\"cta\"><img src=\"/favicon.png\" width=\"44\" height=\"44\" alt=\"\"><div><h2>Install and update them all from one place</h2>\
<p>RattleYard finds these apps, checks each download against its SHA-256, installs it and tells you when there is a new version. Free and open source. {SAFETY}</p></div>\
<a class=\"button\" href=\"/get/\">Get RattleYard</a></aside>\n"
    )
}

fn build_commands() -> String {
    BUILD.iter().map(|c| command(c, "")).collect()
}

/// How to get RattleYard, for the front page: its download, or until there
/// is one the commands that build it.
pub(super) fn install_cta(index: &Index) -> String {
    let (how, note) = match own_download(index) {
        Some(url) => (
            format!(
                r#"<div class="go"><a class="button big" href="{}">{}Download for Linux</a></div>"#,
                esc(url),
                icon("download")
            ),
            format!("v{} · {RUNS_ON}", esc(rattleyard_version(index))),
        ),
        None => (
            build_commands(),
            format!(
                r#"Needs {NEEDS}; on Windows, use WSL2. Downloads come with the first release. <a href="/get/">More about both commands</a>"#
            ),
        ),
    };
    format!("<div class=\"install\">{how}\n<p class=\"note\">{note}</p></div>\n")
}

pub(super) fn get_page(index: &Index) -> String {
    let (hero, how) = match own_download(index) {
        Some(url) => (
            format!(
                r#"<div class="downloads"><a class="button big" data-os="linux" data-arch="x86" href="{}">Download for Linux</a></div>"#,
                esc(url)
            ),
            released(),
        ),
        None => (
            r#"<p class="hint">Nothing is released yet. Downloads come with the first release.</p>"#.to_string(),
            from_source(),
        ),
    };
    let body = format!(
        r#"<section class="get-hero">
<img src="/logo.png" width="96" height="96" alt="">
<h1>Get RattleYard</h1>
<p class="lede">Finds, installs and updates every app on this site for you. Free and open source, for Linux.</p>
{hero}</section>
{how}<section class="doc get-cli">
<h2>{px}On Windows or a Mac</h2>
<p>Rattle makes programs for Linux on x86-64 only, so RattleYard is for Linux too. On Windows, use it inside <a href="https://learn.microsoft.com/windows/wsl/install" rel="noopener">WSL2</a>, which runs Linux programs. There is no version for Macs.</p>
<p>The apps need a processor from about 2013 or later, with AVX2.</p>
</section>
<p class="hint safe">{SAFETY}</p>
"#,
        px = pixel("distro"),
    );
    layout(
        "Get RattleYard for Linux",
        "Get RattleYard, the free, open-source app store for programs written in Rattle, for Linux on x86-64.",
        "get/",
        &body,
    )
}

fn from_source() -> String {
    format!(
        r#"<section class="doc get-cli">
<h2>{px}Build it from source</h2>
<p>You need {NEEDS}. Then it takes two commands:</p>
{commands}
<p>The first installs what the window needs on Debian and Ubuntu. Other systems name these packages differently. The second builds RattleYard, which takes a few minutes, and puts it in <code>~/.cargo/bin</code>.</p>
<p>Run <code>rattleyard</code> to open the window, or <code>rattleyard --help</code> to see its commands. For the command line alone, add <code>--no-default-features</code> to the second command and leave out the first.</p>
</section>
"#,
        px = pixel("tools"),
        commands = build_commands(),
    )
}

fn released() -> String {
    format!(
        r#"<ol class="steps">
<li>Unpack the downloaded file and open <b>rattleyard</b> inside it.</li>
</ol>
<div id="thanks" class="thanks" hidden>
<p><strong>Your download has started.</strong> Follow the step above to open it.</p>
<p>Like the idea? If you have a GitHub account, <a {TO_REPO} href="{REPO}">give RattleYard a star</a>.{people}</p>
</div>
<section class="doc get-cli">
<h2>{px}In a terminal</h2>
<p>The <code>rattleyard</code> command without the window, for servers, containers and anyone who lives in a terminal:</p>
{install_sh}
<p>It puts <code>rattleyard</code> in <code>~/.local/bin</code>, checks the download against its published checksum, and adds the folder to your PATH. <a href="/install.sh">Read the script</a> before you run it. The app above includes the same command.</p>
<p><a {TO_REPO} href="{REPO}/releases/latest">All files and checksums</a></p>
</section>
"#,
        px = pixel("tools"),
        install_sh = command(&format!("curl -fsSL {SITE}/install.sh | sh"), ""),
        people = own_stars()
            .map(|n| format!(" {} people have so far.", stars(n)))
            .unwrap_or_default(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data_files::llms;
    use crate::generate::pages;
    use crate::people::Faces;
    use crate::test_support::{LINUX, RELEASE, index_with};

    #[test]
    fn without_a_release_every_page_says_how_to_build_it_and_offers_no_file() {
        let index = index_with(&[]);
        for html in [get_page(&index), crate::home::home(&index), llms(&index)] {
            for cmd in BUILD {
                assert!(html.contains(cmd), "{cmd}: {html}");
            }
        }
        for (path, html) in pages(&index, &Faces::default()) {
            for gone in [
                "install.sh",
                "install.ps1",
                "Download RattleYard",
                "RattleYard/releases",
            ] {
                assert!(!html.contains(gone), "{path} says {gone}");
            }
        }
    }

    #[test]
    fn a_linux_release_brings_the_download_back() {
        let index = index_with(&[LINUX]);
        let url = format!(r#"href="{RELEASE}{LINUX}""#);
        for html in [get_page(&index), crate::home::home(&index)] {
            assert!(html.contains(&url), "{html}");
            assert!(!html.contains(BUILD[1]), "{html}");
        }
        assert!(get_page(&index).contains("install.sh | sh"));
        assert!(llms(&index).contains("install.sh | sh"));
        // A release without a file for Linux is none here.
        let other = index_with(&["rattleyard-v9.0.0-x86_64-pc-windows-msvc.zip"]);
        assert!(get_page(&other).contains(BUILD[1]));
    }
}
