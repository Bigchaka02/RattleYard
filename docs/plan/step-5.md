# Step 5: window, website, API and MCP server

What to do, written before the pause on 22 December 2026. In progress.

## Goal

Every surface tells the truth about RattleYard as it is today, and shows what makes it different: what was proved.
The look is right; this step is about content, a few layouts and checking by eye.

## Truth first
- **Nothing is released.** No Homebrew, Scoop, WinGet, AUR, Nix, `.deb`, `.rpm`, install script, signing or notarisation. Until there is a
  release the website's Get page and front page show one honest path: build from source on Linux (two commands), "On Windows, use
  WSL2", and "Downloads come with the first release". Build this from the index (`index.rattleyard`, our own newest release) so real
  download buttons appear by themselves once a Linux release exists. Keep the code for other systems; just do not show it.
- **Linux only.** "For Windows, Mac and Linux" becomes "for Linux" everywhere. The system filter and the "3 systems" figure go; a
  better figure is how many apps have their proofs checked.
- **Checks.** "Each release is test-installed", "scanned", "reviewed" appear only for an app whose index entry has that result.
- Remove the pages Why, Code signing and App requests if they are still there, and the star-history chart with everything that feeds it: the
  `stars` job in `site.yml`, `star_chart.rs`, `crates/xtask/tests/star_history.rs` (put the last two in the script's leave-out list). About stays short.
- Install scripts (`site/install.sh`, `install.ps1`): keep the files, do not serve them until a release exists, and never the PowerShell one.
- Placeholders such as `rattleyard.example` must not appear as something to click in the window or command line. If the site address
  is the placeholder, leave the link out.

## What was proved
- App cards and rows: a small label with an icon-free, text-first style: "Proofs checked", "Partly proved", "No proofs", "Proofs
  unknown". Checked uses the good tone, Partly the warning tone, No proofs and Unknown a neutral one. Never red: unproved is normal
  for this language today. The label must read well next to "Drop-in"/"Similar" without crowding; on small cards it may be the only
  extra label.
- App page (window and website): the label, our note, the project's own words as a quote with its link, and "Rattle, native" or
  "Rattle with C or Rust code".
- A filter "Proofs checked" next to the category filters, in the window and on the website (the feature filter exists).
- A short website page `/proofs/`: what the four labels mean, what a proof does and does not tell you, that RattleYard repeats the
  project's claim and does not check it, and that Rattle itself is an unaudited research preview. Link it from every label.

## With 14 apps, not 600
The front page was built for hundreds of apps. Make it feel right with 15: no "See all" that leads to three items, no empty shelves,
categories only when they have apps, featured picks from ours. Same for the window's Discover page and the first-run screens.

- "Most popular" says something we cannot know while star counts are blank. Without stars show the same shelf as "Have a look at these", or
  leave it out. No ranking by a number nobody has.
- The Molt entry still has upstream's flame icon (rust, oxidation). Draw a pixel icon for it in the same style: a snake shedding its skin, or
  simply a coiled snake.

- `site/openapi.json`, `new_project`: "RattleYard reviewed it when it was listed" is false for the first 14 apps. Say what the field knows. Look for
  the same claim ("scanned", "reviewed", "checked by") in the app, the site, the API and the MCP answers: an app may only be called reviewed
  when the index carries a review of that release.

## What I saw on the generated site with the 15 real apps
- Front page: "Popular picks today" (no popularity is known), "for Windows, Mac and Linux", the "3 systems" figure, download buttons, a `nix profile
  install` command, "Each release is test-installed on Windows, macOS and Linux", a "Desktop apps" box with one entry beside a box with five.
  A better pair of figures: 14 apps, and how many have their proofs checked.
- "No proofs" and "Partly proved" share one amber dot. No proofs is neutral, as the unknown one.
- App page, "Where the download comes from": six rows, five of them "No download for this computer". Rattle compiles for Linux on x86-64 only, so one
  row and one sentence do. Same for "Does rjq work on Windows, Mac and Linux?": answer Linux on x86-64 with a processor from about 2013 on (AVX2),
  Windows through WSL2, no Mac.
- App page, "Made rjq? Add this badge": it hands out a `rattleyard.example` address. Leave the box out while the address is the placeholder.
- The search box says "See all 1 result".
- Get page: all of it is about files that do not exist.

## Artwork
The footer pictures were redrawn so that the sun no longer sits behind the wordmark. The new files are in the backup of 22 December 2026, folder `brand`.

## API and MCP
Descriptions, examples and the OpenAPI file: our apps, our labels, the `proof` object, no install-channel claims. The remote server's
addresses stay on the placeholder.

## Look at it
Website: generate it from the real index and look at home, an app page, an alternatives page, get, proofs and about, light and dark, at
1280 and 390 px.
Window: under `xvfb-run` with software rendering, look at welcome, Discover, an app page, My apps, Molt and Settings, light and dark.
Fix what looks wrong.

## Done when
A search for `Windows`, `macOS`, `brew`, `scoop`, `winget`, `notari`, `SignPath`, `VirusTotal` in the generated site and in the window's
strings finds nothing that is untrue today; `cargo test --workspace --all-features` passes; the two ignored README checks are either
back on against the real README or removed because what they checked is gone.
