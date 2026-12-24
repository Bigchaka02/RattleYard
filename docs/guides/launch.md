# Launch guide

For the owner. Do the stages in order. You do not need to know how the workflows work.

None of this has been run on GitHub yet. [What nobody has seen work yet](#what-nobody-has-seen-work-yet) lists what is most likely to surprise you.

**Using a phone.** Open `github.com/Bigchaka02/RattleYard` in the browser, not in the GitHub app. If a button or a menu named here is missing, switch the browser to the desktop site. Only the [website part](#optional-the-website-and-the-api) needs a computer.

**Where to read a result.** Open **Actions**, tap the run, then look at its **Summary** page. Green means passed, red means failed, grey means skipped. A red run names the failed job; open it to read the message.

## Before you start

1. Open the branch menu on the repository's front page.

You should see `main` and `develop`. If `develop` is missing, it has not been uploaded yet. That needs the computer that holds the code (`git push origin develop`).

## 1. Put the code on main

The workflows and their **Run workflow** buttons only appear once they are on `main`.

1. Open `github.com/Bigchaka02/RattleYard/compare/main...develop`.
2. Tap **Create pull request**, and again to confirm.
3. Wait until the checks finish.

| Workflow | Job | You should see |
|---|---|---|
| CI | Test | Green. It downloads real apps, so it can take a while |
| Registry | build | Green |
| Registry | publish | Skipped |
| Dependencies | cargo-deny | Green |
| Workflows | Actions are pinned to commits | Green |
| Worker | | Skipped |

If one is red, open it. For a failed download, choose **Re-run failed jobs**. Otherwise do not merge; give the message to whoever works on the code.

4. Tap **Merge pull request**. If you are offered a choice, take **Create a merge commit**, not squash or rebase.
5. Tap **Confirm merge**. Do not delete the `develop` branch.

Afterwards CI, Dependencies and Workflows run again on `main`. Runs of Registry, Worker, Compat and Site may show as skipped. That is right: they are asleep.

## 2. Add the two keys

1. Get a VirusTotal key: make an account at virustotal.com and copy the API key from your account. A free key is for personal, non-commercial use only, and allows 4 requests a minute.
2. Get an Anthropic key: make one in the Claude Console. It is paid: what the check reads is billed to that account.
3. Open **Settings → Secrets and variables → Actions → Secrets**.
4. Tap **New repository secret**. Name it `VIRUSTOTAL_API_KEY`, paste the key, save.
5. Tap **New repository secret**. Name it `ANTHROPIC_API_KEY`, paste the key, save.

You should see both names in the list. GitHub does not show the values again.

## 3. Check the apps

This is the first time the listed apps are scanned, source-reviewed and run in a sandbox. Claude Haiku 5.5 reads about 1.3 million tokens, which you pay for. At the prices of 24 December 2026 that should stay around a dollar or less ([pricing](https://platform.claude.com/docs/en/about-claude/pricing)).

1. Open **Actions → New app check**.
2. Tap **Run workflow**. Leave the branch on `main`.
3. In the box "Listed apps to check", type `all`. Tap **Run workflow**.
4. When the run ends, read its summary. It is headed "New app check, by hand", with one row for each app.

**Your first run will not be green**, because of [two expected flags](#two-expected-flags). That is not a failure to fix: read them and go on.

The run is green only when every app is clear. Then the summary says "Every check that decides ran and passed." Nothing is commented on, merged or changed by this run.

| Symbol | Meaning | What to do |
|---|---|---|
| ✅ | Passed | Nothing |
| ⚠️ | Worth knowing | Read it |
| ➖ | Could not be confirmed | Read it |
| ⏳ | Not finished | Wait some minutes and run it again with `all`. What Claude already read is not read again |
| 👀 | Did not run, or you decide | For "Not run", see below. Otherwise read the reason and decide |
| ❌ | Failed | Read the app's section. Keep it only if you understand why it is wrong |

**"Not run"** means a key is missing or a part of the run failed. Check the two names in stage 2. Then open the run and look for a red job, and open it to read why.

**The run is also not green** in these cases, even with no ❌. Read the open points at the top of the summary.

| Found | What to do |
|---|---|
| Red flags found something | Read which file and why. You decide: go on, or pull the app |
| The sandbox run found something | Read what the program did. You decide: go on, or pull the app |
| A program could not start | Do not offer an app that does not start. Pull it, or give the message to whoever works on the code |

### Two expected flags

The open points at the top of the summary should include these two:

| App | What the line says | Why it is expected | How to check |
|---|---|---|---|
| bob | `dist/bob-linux-x86_64 (Linux)`: a compiled file in the source | bob keeps its compiled program in its repository | The only file named is `dist/bob-linux-x86_64`. It is also why bob has no Verified build badge |
| rjq | `src/regex/tables.rs:314`: a hidden payload? 2000+ characters of base64 or hex | A very long line in a table of Unicode characters looks like encoded data | Open that file at rjq's release `v0.3.0`. The top says it is generated from the Unicode database, and line 314 is one string in a table |

Treat it as something real, and find out before you go on, if:

- the line names another file, or more than one,
- it says something else, for example that something runs what it decodes, or reads keys or passwords,
- the same app also has ❌ anywhere, or a finding from the sandbox run,
- another app is flagged.

If an app has a newer release than the one above, the line number can differ. Check the file again.

**To accept a VirusTotal false alarm.** Do this only after you have opened the file's VirusTotal page (the `report` link beside the file in the summary) and are satisfied.

1. Copy the file's SHA-256 from that page. An alert from stage 4 (an issue named "Registry alert: …") prints the whole entry, ready to paste.
2. Open `registry/security.toml` on the `develop` branch and tap the pencil.
3. At the end of the file, paste the entry from the alert, or write it like this:

   ```toml
   [[accept]]
   app = "the-app-id"
   sha256 = ["the 64 characters"]
   ```

4. Commit the change to `develop`, then do stage 1 again.

The entry lets the Registry offer exactly that file. This check still shows the flag if you run it again.

**To pull an app or one release:**

1. Open `registry/security.toml` on the `develop` branch and tap the pencil.
2. Copy the `[[block]]` example at the top, without the `#` marks, to the end of the file. Fill in `app` and `reason`. To pull one release only, fill in `versions`; without `versions` or `sha256` the whole app is removed.
3. Commit the change to `develop`, then do stage 1 again.

Do not go on while you have an app marked ❌ that you have not decided about.

## 4. Build the first index

The index is the list that installed copies read.

1. Open **Actions → Registry** and tap **Run workflow**.
2. Tick the box "Start from nothing, with no published index or compatibility results to compare with" (`first_run`). Leave the other box empty.
3. Tap **Run workflow**.

You should see "The new index lists N applications." on the summary, and a release named **Registry index** on the Releases page. Do not delete that release: the files the program reads live there.

| You see | Do |
|---|---|
| "Waiting for VirusTotal" | Wait some minutes. Run it again with the same box ticked. Repeat until the heading is gone |
| "It is not published." | No app got through. If they are all waiting, run it again later |
| "Applications a maintainer must check" | Read it. The same text is in an issue named "Registry alert: …" |
| "VIRUSTOTAL_API_KEY is not set" | Check the secret's name in stage 2 |

## 5. Test the installs

1. Open **Actions → Compat** and tap **Run workflow**.
2. Tick "Start with no earlier results, so every application is tested again" (`first_run`). Leave the other box empty.
3. Tap **Run workflow**.

You should see "Kept N new reports." on the summary, and `compat.json` among the files of the **Registry index** release. Compat then starts Registry by itself: a new Registry run appears. Wait for it to turn green.

| You see | Do |
|---|---|
| "Offered releases that failed a test" | The app stays listed, with a label. Read why, and pull it as in stage 3 if it should not be offered |
| "Kept 0 new reports." or no `compat.json` | Run stage 5 again, box ticked |
| Fewer reports than apps | The test stops after 45 minutes. Run Compat again with **no** box ticked |

**From here on, never tick `first_run` again.** Both workflows now have earlier results to compare with. Until `compat.json` exists, a Registry run without `first_run` fails.

## 6. Make the repository public

Everything in it, including its history, becomes readable and copyable by anyone.

1. Open **Settings → General** and scroll to the bottom.
2. Tap **Change visibility**, choose **Public** and confirm what GitHub asks.

You should see "Public" next to the repository's name.

## 7. Switch on private vulnerability reports

1. Open **Settings → Advanced Security**.
2. Enable **Private vulnerability reporting**.

## 8. Make the labels

1. Open **Issues → Labels**.
2. Tap **New label**, type `recheck`, save.
3. Do the same for `hold`.
4. Do the same for `new app`, with the space.

The names must match exactly. The other labels the checks use are made by the workflows.

## 9. Build the index again, to attest it

Now that the repository is public, GitHub can attest where the index came from. Release stops without that.

1. Open **Actions → Registry**, tap **Run workflow**, tick nothing, run it.

You should see the publish job green, with its step "Attest provenance of the index" run rather than skipped. If the run fails with "could not be downloaded from the registry release", go back to stage 5.

## 10. Make the first release

1. Open **Actions → Release**, tap **Run workflow** on `main`.
2. When it ends, the summary says "The draft of v0.1.0 is ready:" and gives a link. Open it.
3. Read the draft. It should have two `.tar.gz` files, a `.deb` and a `.rpm`, each with a `.sha256` file, and `SHA256SUMS`. A draft is visible only to you.
4. Edit the draft and tap **Publish release**. You cannot take back downloads people have made.
5. Open **Actions → Registry**, tap **Run workflow**, tick nothing, run it. Installed copies learn of a new version from the index.

Publishing makes the tag `v0.1.0`, which starts a Release run that shows as skipped. That is right.

| Release says | Do |
|---|---|
| "No index is published. Run the Registry workflow first." | Stage 4 |
| "The published index is not attested by the Registry workflow on main." | Stage 9 |
| "v0.1.0 is published already. Set a new version first." | It is done. A later release needs a new version number in the code |

## 11. Wake the schedules

Only after stage 5: the hourly Registry run needs `compat.json`.

1. Open **Settings → Secrets and variables → Actions → Variables**.
2. Tap **New repository variable**. Name `RATTLEYARD_LIVE`, value `true`. Save.

Nothing happens at once. Within some hours you should see Registry runs you did not start. GitHub skips many scheduled runs, so expect a few a day.

From now on the workflows run by themselves, and a pull request that adds an app is checked with your two keys, which can cost money. To put everything back to sleep, delete the variable.

## Optional: the website and the API

Stages 1 to 11 work without this. The website needs an address of your own. It does not work under `bigchaka02.github.io/RattleYard`, because its links start at the root.

`rattleyard.example` and `api.rattleyard.example` are placeholders that nobody can register. The programs contain the address too, so a release built before you change it keeps the placeholder.

1. Choose and buy an address. For the API, its DNS has to be on Cloudflare.
2. On a computer with git and GNU sed (Linux, or WSL2 on Windows), in an up-to-date copy of `develop`, put your address in place of `YOUR.DOMAIN` and run:

   ```sh
   git grep -lz 'rattleyard\.example' -- . ':!docs' | xargs -0 sed -i 's/rattleyard\.example/YOUR.DOMAIN/g'
   ```

   This changes `api.rattleyard.example` too. It leaves `docs/` out.
3. Commit, push, and do stage 1 again.
4. Open **Settings → Pages**. Under Source, choose **GitHub Actions**.
5. On the same page, enter your address under **Custom domain** and set the DNS records GitHub asks for.
6. Add the variable `RATTLEYARD_SITE` with the value `true` (where stage 11 added the other one).
7. Open **Actions → Site** and tap **Run workflow**. You should then see the website at your address. A warning that Pages "needs a public repository or a paid plan" means stage 6 is not done.

Do the website before the API, because the API reads its data from the website.

8. In Cloudflare, make an API token with **Workers Scripts: Edit** on your account and **Workers Routes: Edit** on your address's zone.
9. Add the secrets `CLOUDFLARE_API_TOKEN` (that token) and `CLOUDFLARE_ACCOUNT_ID` (your account's ID), as in stage 2.
10. Open **Actions → Worker** and tap **Run workflow** on `main`. The deploy job should be green, and `api.` plus your address should answer.

A green run that says "CLOUDFLARE_API_TOKEN is not set: not deploying." deployed nothing: check the secret's name.

## What nobody has seen work yet

| What | First seen at |
|---|---|
| Real answers from VirusTotal and Claude | Stages 3 and 4 |
| Real answers from GitHub to these workflows | Stage 1 onwards |
| The sandbox with the real programs | Stage 3 |
| Compat with the real programs | Stage 5 |
| Attestations | Stage 9 |
| The static build of the command-line program | Stage 10 |
| The draft release | Stage 10 |
| GitHub Pages | The website part |
