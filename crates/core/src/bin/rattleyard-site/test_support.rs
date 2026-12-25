//! What tests of several modules share.

use crate::people::Contributor;
use crate::pictures::Picture;
use rattleyard_core::features::{Claim, State};
use rattleyard_core::platform::Os;
use rattleyard_core::registry::{Index, sample};
use rattleyard_core::{assets, self_update};
use std::io::Cursor;

pub(super) fn png(w: u32, h: u32) -> Vec<u8> {
    let mut out = Vec::new();
    image::DynamicImage::new_rgba8(w, h)
        .write_to(&mut Cursor::new(&mut out), image::ImageFormat::Png)
        .unwrap();
    out
}

pub(super) fn thanks() -> Vec<Contributor> {
    vec![
        Contributor {
            login: "Squirreljetpack".into(),
            avatar: Some(Picture {
                path: "/avatars/0a1b2c3d4e5f6071.png".into(),
                png: vec![1, 2, 3],
            }),
        },
        Contributor {
            login: "erkamyaman".into(),
            avatar: None,
        },
    ]
}

pub(super) const RELEASE: &str = "https://github.com/Bigchaka02/RattleYard/releases/download/v9.0.0/";
pub(super) const LINUX: &str = "rattleyard-v9.0.0-x86_64-unknown-linux-gnu.tar.gz";

/// The bundled index when RattleYard's newest release has these files.
pub(super) fn index_with(names: &[&str]) -> Index {
    let mut index = Index::parse(sample().as_bytes()).unwrap();
    let assets = names
        .iter()
        .map(|n| assets::Asset {
            name: n.to_string(),
            url: format!("{RELEASE}{n}"),
            size: 1,
            digest: None,
        })
        .collect();
    index.rattleyard = Some(self_update::Release {
        version: "v9.0.0".into(),
        assets,
    });
    index
}

/// What is inside `<main>`, so without the header and the footer.
pub(super) fn main_of(html: &str) -> &str {
    let (_, main) = html.split_once(r#"<main id="main">"#).unwrap();
    main.split_once("</main>").unwrap().0
}

pub(super) const EVIDENCE: &str = "https://github.com/BurntSushi/ripgrep/blob/master/README.md";

/// The bundled index with one feature, which ripgrep says it has on
/// two systems, and no other claims.
pub(super) fn index_with_a_claim() -> Index {
    let mut index = Index::parse(sample().as_bytes()).unwrap();
    index.features = vec![rattleyard_core::features::Feature {
        id: "gpu-rendering".into(),
        name: "GPU <rendering>".into(),
        aliases: vec!["gpu".into()],
        applies_to: Vec::new(),
        description: Some("Draws with the graphics card.".into()),
        renamed_from: Vec::new(),
    }];
    for app in &mut index.apps {
        app.meta.features.clear();
    }
    let ripgrep = index.apps.iter_mut().find(|a| a.id() == "ripgrep").unwrap();
    ripgrep.meta.features = vec![Claim {
        feature: "gpu-rendering".into(),
        state: State::Yes,
        source: rattleyard_core::features::Source::Extracted,
        evidence: EVIDENCE.into(),
        quote: Some(r#"Uses the "GPU" & <wgpu>"#.into()),
        checked: None,
        note: None,
        os: vec![Os::Macos, Os::Linux],
        version: None,
    }];
    index
}

pub(super) fn feature_list(html: &str) -> Option<&str> {
    let start = html.find(r#"<div class="feats-list""#)?;
    Some(&html[start..start + html[start..].find("</div>")?])
}
