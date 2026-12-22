//! Facts about RattleYard itself: its addresses, how to install it, its newest
//! release and its stars.

use rattleyard_core::platform::{Arch, Os, Platform};
use rattleyard_core::registry::Index;
use rattleyard_core::self_update;

pub(super) const SITE: &str = "https://rattleyard.example";
/// The Cloudflare Worker with the search API and the remote MCP server (`worker/`).
pub(super) const API: &str = "https://api.rattleyard.example";
pub(super) const REPO: &str = "https://github.com/Bigchaka02/RattleYard";
/// Where /discord/ sends people. Links use /discord/, so a new invite needs
/// no new release of the app.
pub(super) const DISCORD_INVITE: &str = "https://discord.gg/ebCHNWmsas";
pub(super) const GLAMA_CONNECTOR: &str = "https://glama.ai/mcp/connectors/io.github.bigchaka02/rattleyard";
/// Every page sends no referrer. Links to RattleYard's repository send the
/// origin alone, never the page, so GitHub's traffic page can count the site.
pub(super) const TO_REPO: &str = r#"referrerpolicy="origin""#;
/// The Windows install command on the Get page; nothing in it needs escaping.
pub(super) const INSTALL_LINE: &str = "irm https://rattleyard.example/install.ps1 | iex";
pub(super) const SAFETY: &str = "RattleYard checks where software comes from, not what it does. Being open source or written in Rattle does not make software safe.";
pub(super) const PRIVACY: &str =
    "No accounts, cookies or tracking. Search runs in your browser and nothing you type leaves it.";
/// What directories should file RattleYard under as "an alternative to".
pub(super) const REPLACES: &str = "Mac App Store, Microsoft Store or Setapp";

pub(super) struct InstallMethod {
    pub(super) os: Option<Os>,
    pub(super) system: &'static str,
    pub(super) how: &'static str,
    pub(super) ready: bool,
    pub(super) waiting_for: &'static str,
}

/// How to install RattleYard itself, as llms.txt states it. A test holds the
/// README's install table to the same `ready` values, so flip one in both.
pub(super) const INSTALL: [InstallMethod; 11] = [
    InstallMethod {
        os: Some(Os::Macos),
        system: "macOS 11 or later",
        how: "`brew install --cask Bigchaka02/tap/rattleyard`",
        ready: true,
        waiting_for: "",
    },
    InstallMethod {
        os: None,
        system: "macOS and Linux, command line only",
        how: "`curl -fsSL https://rattleyard.example/install.sh | sh`",
        ready: true,
        waiting_for: "",
    },
    InstallMethod {
        os: None,
        system: "macOS and Linux with Homebrew, command line only",
        how: "`brew install Bigchaka02/tap/rattleyard-cli`",
        ready: true,
        waiting_for: "",
    },
    InstallMethod {
        os: Some(Os::Windows),
        system: "Windows 10 and 11",
        how: "the setup from https://rattleyard.example/get/, or `irm https://rattleyard.example/install.ps1 | iex` in PowerShell",
        ready: true,
        waiting_for: "",
    },
    InstallMethod {
        os: Some(Os::Windows),
        system: "Windows 10 and 11",
        how: "through Scoop, `scoop bucket add rattleyard https://github.com/Bigchaka02/scoop-bucket`, then `scoop install rattleyard/rattleyard`",
        ready: true,
        waiting_for: "",
    },
    InstallMethod {
        os: Some(Os::Windows),
        system: "Windows 10 and 11",
        how: "`winget install RattleYard.RattleYard`",
        ready: false,
        waiting_for: "WinGet",
    },
    InstallMethod {
        os: Some(Os::Linux),
        system: "Arch Linux",
        how: "`yay -S rattleyard-bin`",
        ready: false,
        waiting_for: "the AUR",
    },
    InstallMethod {
        os: Some(Os::Linux),
        system: "Debian 12+, Ubuntu 22.04+",
        how: "`sudo apt install ./rattleyard_*.deb`",
        ready: true,
        waiting_for: "",
    },
    InstallMethod {
        os: Some(Os::Linux),
        system: "Fedora, RHEL 10, openSUSE",
        how: "`sudo dnf install ./rattleyard-*.rpm`",
        ready: true,
        waiting_for: "",
    },
    InstallMethod {
        os: Some(Os::Linux),
        system: "Nix",
        how: "`nix profile install github:Bigchaka02/RattleYard`",
        ready: true,
        waiting_for: "",
    },
    InstallMethod {
        os: None,
        system: "From source (Rust 1.89+)",
        how: "`cargo install --git https://github.com/Bigchaka02/RattleYard --locked rattleyard`",
        ready: true,
        waiting_for: "",
    },
];

/// Things a write-up about RattleYard should not leave out.
pub(super) const NOT_YET: [&str; 3] = [
    "The Windows build has no code-signing certificate, so SmartScreen may warn the first time it runs.",
    "The Linux .deb and .rpm are not signed with a package key, and there is no APT or DNF repository yet.",
    "It only lists software written in Rattle. If the best open-source replacement for a program is in another language, it is not here.",
];

pub(super) fn rattleyard_version(index: &Index) -> &str {
    index
        .rattleyard
        .as_ref()
        .map_or(env!("CARGO_PKG_VERSION"), |r| r.version.trim_start_matches('v'))
}

/// RattleYard's own stars, counted by the Site workflow when it builds the pages.
/// The visitor's browser never asks GitHub.
pub(super) fn own_stars() -> Option<u64> {
    std::env::var("RATTLEYARD_STARS").ok()?.trim().parse().ok()
}

/// RattleYard's own file for each kind of computer, from its newest release
/// in the index, or the release page when a file is missing.
pub(super) fn rattleyard_downloads(index: &Index) -> Vec<(Platform, String)> {
    let releases = format!("{REPO}/releases/latest");
    let assets = index
        .rattleyard
        .as_ref()
        .map(|r| r.assets.as_slice())
        .unwrap_or_default();
    Platform::TARGETS
        .into_iter()
        // One Mac app fits both kinds.
        .filter(|p| p.os != Os::Macos || p.arch == Arch::Aarch64)
        .map(|p| {
            let url = self_update::own_download(assets, p).map_or(releases.clone(), |a| a.url.clone());
            (p, url)
        })
        .collect()
}

pub(super) fn is_setup(url: &str) -> bool {
    url.ends_with("-setup.exe")
}

/// Whether [`INSTALL_LINE`] works on every Windows PC: it downloads the
/// setup for the one it runs on.
pub(super) fn has_setups(found: &[(Platform, String)]) -> bool {
    found.iter().all(|(p, url)| p.os != Os::Windows || is_setup(url))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn readme_and_llms_agree_on_which_install_commands_work() {
        let readme = include_str!("../../../../../README.md");
        for m in INSTALL.iter().filter(|m| m.how.starts_with('`')) {
            let line = readme
                .lines()
                .find(|l| l.starts_with('|') && l.replace("\\|", "|").contains(m.how))
                .unwrap_or_else(|| panic!("README's install table has no {}", m.how));
            assert_eq!(line.contains("yet"), !m.ready, "{line}");
        }
        assert!(readme.contains(REPLACES));
    }
}
