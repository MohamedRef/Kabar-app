# Kabar handoff: everything a new agent needs

This file lets any new agent, account or chat continue Kabar from where the
last one stopped, with no other history. Read it top to bottom once, then
`CLAUDE.md` (working conventions) and the doc for the area you touch.

**Keep it current.** Every PR that changes behaviour, process, commands,
secrets, deploys or the state of the work updates this file in the same PR
(usually § Current state and § Log). See `AGENTS.md`.

Last full refresh: 2026-11-09, main at `3318e37` (latest release `v2026.11.1`).

**Contents:** 1 What Kabar is · 2 Architecture · 3 Build, test, run · 4 CI ·
5 Merge routine · 6 Releases, secrets, URLs · 7 Content and pedagogy ·
8 Testing · 9 Current state and open work · 10 Resume message · 11 Log

---

## 1. What Kabar is

- **Kabar**: a personal **Indonesian + Javanese** learning app for one
  learner, **Mohamed Refaat** (GitHub `MohamedRef`): Egyptian Arabic native,
  reads English. Javanese is **Yogyakarta + Madiun (Mataraman) only**, in
  street speech, not textbook.
- Full brief: [SPEC.md](SPEC.md) (v4 wins); agreed design: [PLAN.md](PLAN.md).
- Devices: **Galaxy S24 Ultra** (~384dp), **Galaxy Tab S11** (753dp portrait /
  1205×680dp landscape), **MacBook Air M2**, plus a **web** build.
- Personal only: never published to a store. Releases are sideloaded APKs, a
  self-signed Mac app and a web site on Cloudflare. $0/month to run.
- **Batna** (`MohamedRef/Batna-app`) is his separate medical study app with the
  same architecture. Kabar work never goes there and vice versa.

### Talking to Mohamed

- Reply in the language he writes (usually **Egyptian Arabic**), short.
  Code, comments, commits, docs: English.
- He wants **status and statistics as Markdown tables**.
- "Do everything yourself": open PRs and squash-merge them yourself once CI
  is green. **Ask before anything that costs money** or changes the stack,
  and before anything that can't be undone outside the repo.
- Treat asks as seeds and expand them sensibly. He prefers the agent does
  console/browser setup itself and only asks him to sign in.
- A bare "." or "?" from him is not an approval.
- PRs he opens from ChatGPT/Codex under his login ("No merge requested"):
  review the whole diff critically, fix and improve on the branch, then merge
  (standing rule, 2026-10-30). Typical noise to drop: `changes/*-checkpoint.yaml`
  holding `[]`, stray lines in `changes/retro/titles.yaml`, work logs in `docs/UI-PROGRESS.md`.
- New alpha releases only when he says «طلّع ألفا» (§ 6).
- Image/portrait prompts for Codex must be fully self-contained (style block,
  rules, sizes, output paths in each prompt): [VISUAL-ASSETS.md](VISUAL-ASSETS.md).
  SVG is drawn in code; painterly art comes from Codex as zips.

### Files outside git

Everything that lived only in the old project's shared folder
(`/mnt/project-files/`: art zips and batches, screenshots, curriculum tool
specs, critiques, Kabar's pre-purge git bundle, uploads) and the project's
memory notes are archived in the **private repo `MohamedRef/Batna-sources`**
(`project-files/`, `project-memory/`; files over 100 MB split in
`project-files/big/`). Despite its name it holds both apps' files. Clone it
when a task needs an old asset or note. New large working files that matter
beyond one task go there too, never into this repo if they are big or private.

The update settings and offer sheet show the package transfer in bytes and percent. Update settings also show the installed and offered builds together.

## 2. Architecture

Rust stable (edition 2024, `rust-version` 1.90), one Cargo workspace,
Dioxus 0.7 (HTML/CSS UI in a WebView), SQLite, minimal Kotlin for Android.

Kabar pins study-libs rev `d60b723` for UI primitives, lesson layout, review
history, sync retry, update verification, document save polling, sheet snapping,
read-only metadata and wire fixtures. The shared monthly calendar and lesson allocator use rev `dd49f10`. Kabar retains its feed checks, save and
image chooser adapters, one-minute retry limit and language learning surface.

| Crate | Package | What |
|---|---|---|
| `crates/core` | `kabar-core` | Pure logic: language engine, FSRS, coach (Kak Nur), journey, lessons, pacing, AI router, update checks. Builds for native and wasm32. |
| `crates/protocol` | `kabar-protocol` | Every type that crosses a process boundary (sync, AI `EngineCall/Reply/Error`, update feed, content bundle). Versioned serde. |
| `crates/content` | `kabar-content` | Content model, loaders and validation (`cargo test -p kabar-content` is the content gate). |
| `crates/app` | `kabar-app` | The Dioxus app for Mac, Android and web (`--no-default-features --features web`): journey, lesson, review, reader, teach, listen, chat, play, studio, stats, settings, desk (⌘K quick search, resizable panes, review focus), update, cloud, store, platform, `i18n.rs` (shared UI strings; a feature's own strings live in its `text.rs` / `msg.rs`). |
| `crates/server` | `kabar-server` | **Kabar Cloud**: Cloudflare Worker (workers-rs) + Durable Object `Account` per account (devices + sync hub) + `Login` DO per username; D1 `kabar` holds only `ai_cache` and `quota_usage`. `/v1/ai` proxies free AI engines; TTS via Azure F0; FCM push. |
| `crates/tools` | `kabar-tools` | Build-time content pipeline: glosses, Bridge, bake-off, packs, dialect guard, explains, README numbers, update keygen/manifest/sign/verify (`cargo run -p kabar-tools -- --help`). |

Other paths: `curriculum/` (BIPA 1–7, J1–J6 level → unit → lesson),
`content/` (lessons, tests, grammar, glosses, Bridge, stories, radio, games,
personas, cast, packs), `prompts/` (versioned AI prompts + `routes.toml`),
`schemas/`, `fixtures/` (recorded AI replies), `assets/`, `android/`, `web/`,
`scripts/` (incl. `scripts/curriculum/` lesson toolkit), `changes/`, `vendor/`
(Dioxus 0.7.10 `dioxus-desktop` + `dioxus-interpreter-js` patched so the
screen survives Android destroying its edit socket; see `vendor/README.md`,
and re-check it before any Dioxus upgrade).

Key design rules (also in `CLAUDE.md`):
- Synced tables carry `account_id`, `device_id`, HLC, tombstone. Reviews,
  attempts and XP are append-only events; statuses/settings LWW by HLC.
- **A new synced table needs a protocol `TABLES` entry**, writes via
  `write_synced` / `append_event`, and a `Typed` arm in `store.rs materialize`.
- AI goes through the router in `crates/core`, prompts versioned in
  `prompts/`, cached by (task, input hash, engine, prompt version), validated
  with serde (retry once, then a friendly message). `routes.toml` lists
  engines per task, best first: `workers_ai`, `gemini_free`, `local`
  (Ollama on the Mac), `claude` (off: paid). **Nothing personal goes to
  gemini_free** (it trains on inputs). Personal answers are never cached on
  Kabar Cloud (`may_cache` keeps them out of D1); the device's own
  `ai_cache` keeps them on purpose, so reopening a text costs no free quota
  (it's the learner's own data, and the data export includes it; decided
  2026-11-19).
- Layout by window width (compact <600dp, medium <840dp, expanded ≥840dp),
  never by device. Logical CSS only (RTL); Latin snippets in `<bdi>`.
- App code must compile for wasm: no `std::time::Instant/SystemTime`, no
  `std::thread::spawn` (use `web_time`, `platform::time`).
- Robustness rules from the 2026-10-29 engineering audit:
  - Cloud quotas are **reserved** before a provider call in one D1
    statement (`quota::RESERVE`, conditional upsert + `RETURNING`), never
    read-then-add; a call that never ran (AI transport error, Azure non-200)
    gets its units back (`quota::REFUND`).
  - Content bundles: `bundle::decode` refuses more than `MAX_ENTRIES` files or
    a key over `MAX_KEY_BYTES`; every inflate is bounded by
    `MAX_FILE_UNPACKED` (download check, and `embedded::unpack_bundled` at
    read time).
  - `Store::export` reads every table inside one read transaction (one
    snapshot).
  - Finishing a lesson (`completed` event, new cards, cleared position) is
    one write: `Store::atomically` (a savepoint; `write_synced`,
    `append_event` and `upsert_cards` use savepoints so they nest). A refusal
    keeps the summary with «احفظ تاني» and doesn't count the lesson.
  - Store reads in the UI go through `persistence::read_or`/`read_failed`,
    never a silent `unwrap_or_default()`; `ReadNotice` says so above every
    screen and «اقرأ تاني» remounts the screen (`READ_RETRY`). Evidence is
    skipped, not scheduled with default settings, when settings can't be read.
  - Sync retries: `Backoff::MAX_MS` (core `sync_client.rs`) is 1 minute
    (was 5). Settings › Account «زامن دلوقتي» and the WebView's `online`
    event send `Command::SyncNow`: close the socket, skip the backoff and
    connect at once. Connect (`CONNECT_WITHIN`) and half-open sockets
    (`ANSWER_WITHIN`) were already bounded; Batna got the same in #1347.
  - Sync ops Kabar Cloud refuses for good, and outbox rows this build can't
    read, move to the local `held_ops` table (migration 10) with their
    reason instead of vanishing or blocking the queue (`store/held.rs`;
    the engine settles a push with `Store::settle_outbox`). Settings ›
    Account shows a card (`account/held.rs`) with «ابعتها تاني» and
    «سيبها» (asks first). Newest 1000 kept. Batna has the same design.
  - A lesson's "the content is right" check is bound to the content it was
    made on: `LessonVerified.fingerprint` (optional, older builds ignore it)
    from `kabar_core::fingerprint::lesson` (policy v1: layout, comments, key
    order, whitespace runs and the `review` block don't count; any other
    change does). A check on older content reads `Verification::Changed`,
    doesn't count (`Verification::counts`) and asks again in the summary;
    checks from before 2026-11-11 read `CheckedBefore` and still count.
  - Two connections, bounded waits (F16, `store/contention.rs`): the UI's
    connection waits at most `UI_BUSY` (750 ms) for the sync engine's
    write lock (was 5 s, a frozen screen), then fails into the screen's
    saving/retry state; the engine's waits `SYNC_BUSY` (5 s). Writes take
    the lock up front (`BEGIN IMMEDIATE` via `atomically` and the
    connection's default transaction behaviour), because a read that turns
    into a write fails at once instead of waiting. The export's snapshot
    stays a deferred read.
  - Study days (FSRS `DayClock`): each moment is read with the offset in
    force then in the device's zone (`zone::history`, chrono, built once
    per run; `DayClock::with_history`), so DST changes don't move past
    answers across the 4 am line. After travel the new zone's rules apply
    to the past (Kabar can't know where the learner was); a history that
    disagrees with the profile's offset now is ignored. Past moments on
    the Stats and Journal screens (review days, journal times, level-test
    days) read the same history through `kabar_core::coach::zone::Zone`
    (`Coach::zone`). Activity events keep the day stored when they
    happened. Reminder timing stays on the profile's offset alone, on
    purpose: Kabar Cloud's cron has no zone history and must reach the
    same answer as the device.

### Last place across devices (2026-12-01)

Lanjut's position (the synced `sessions` row, newest from any device,
`Store::position`) also steers Today: with a target level,
`coach::agenda::next_assignment` follows the shared
`study_lesson_scheduler::continue_lesson` (study-libs #56), so a lesson left
part-way on any device opens first; once it is finished (position cleared),
the day's own rotation picks the next lesson (Mohamed, 2026-12-01, same rule
as Batna and Steps). Every position save and a finished lesson push the
outbox at once (`lesson::player::push_now`, Kick) instead of the 2-second
tick; the front/back script is the shared `study_sync::FOREGROUND_JS`
(hidden or page left → `Background(true)`, which pushes before closing the
socket). Test: `coach::ui_tests::today_reopens_the_lesson_left_part_way_on_any_device`.

### Start over («ابدأ من الأول»)

Ported from Batna #1341 (`crates/core/src/reset.rs`, `crates/app/src/reset/`,
`store/resets.rs`). A reset is one synced LWW setting, `reset.<level>`
(`bipa1`, `j3`) or `reset.all`; **its row's HLC is the cutoff** and
**nothing is deleted**. Readers leave out progress at or before it:
`Store::progress_log` (the review deck and word stats; `review_log` stays the
whole log for minutes, streaks and the journal), `completed_lessons` (the
Journey, stats, coach) and `position` (Lanjut). Cards a lesson added
(`lesson.<level>.…`) belong to their level; every other card (Bridge seed,
Reader, taught words) restarts only with `reset.all`. Lesson checks, saved
and known words, the personal dictionary, highlights, XP/streak, the journal,
placement and settings are never touched. Undo = a tombstone on the marker.
Settings › Offline & storage has the card (pick a level or the whole course);
each level head on the Journey has «ابدأ المستوى ده من الأول» once it has
progress. A backup is saved first (no backup, no reset); a level takes a
second tap, the whole course the typed word «ابدأ». Tests:
`store/reset_tests.rs`, `reset/tests.rs`.

`Store::put_reset` observes the newest stamp in `sync_rows`, from any device,
before it writes the marker, in one transaction. So the cutoff outranks every
row already on the device, answers from a device whose clock runs ahead
included (#705). An answer such a device made before the reset but hasn't
synced here yet can still sort after the cutoff; only the hub stamping rows
would close that.

## 3. Build, test, run

`just` drives everything (`brew install just`; in a cloud container it is
usually missing, so run the recipe lines by hand). `.env` (git-ignored, from
`.env.example`) holds `KABAR_CLOUD_URL`, `KABAR_GOOGLE_CLIENT_ID`,
`KABAR_GOOGLE_CLIENT_SECRET`, and optional Azure/Cloudflare/Gemini keys for
`just packs-audio` and the bake-off on the Mac.

| Task | Command |
|---|---|
| Full gate before every commit | `just check` = `scripts/check-tracked-files.sh`, `scripts/check-file-sizes.sh` (warns only), `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` |
| Content gate | `just content-check`; after lesson changes `cargo run -p kabar-tools -- packs build` (CI runs `--check`) |
| Mac setup / dev | `just setup-mac` (once), `just run-mac`, `just run-phone-preview` (412×915) |
| Open one lesson | `KABAR_OPEN_LESSON=bipa1.u01.l01 just run-mac` |
| Android | `just android-keystore` (once), `just apk`, `just devices`, install ([RUN.md](RUN.md) § 3) |
| Mac app bundle | `just bundle-mac` (self-signed; first install `xattr -dr com.apple.quarantine /Applications/Kabar.app`) |
| Web | `just web` (dev), `just web-release` → `target/web/kabar` (must stay under Cloudflare's 25 MiB/file) |
| Cloud local | `just cloud-dev`, `just cloud-e2e` (workerd, fake Google, two devices) |
| Coverage | `just coverage` (floor in `scripts/coverage-floor`, now **93**%) |
| README numbers | `just readme` (optional; CI only warns) |

Container gotchas:
- Linux desktop builds need `apt-get install libgtk-3-dev libwebkit2gtk-4.1-dev libxdo-dev`.
- Two target dirs (Kabar + Batna) fill a 40 GB allowance; delete one first.
  With a shared `CARGO_TARGET_DIR` across worktrees, `kabar-tools` and tests
  that bake `CARGO_MANIFEST_DIR` can read the other tree: pass `--root <tree>`
  and `touch crates/content/tests/*.rs crates/content/src/*.rs crates/app/build.rs`.
- kaikki.org, dumps.wikimedia.org, Hugging Face and Leipzig are blocked from
  the cloud container: Wiktionary import and Javanese frequency run on the Mac.
- `*.workers.dev` is blocked by the cloud proxy: verify deploys via Actions.
- `gh` works for REST (`gh api repos/...`), not GraphQL; secrets/job logs 403.

More: [RUN.md](RUN.md), [MAC-TODO.md](MAC-TODO.md), [TESTING.md](TESTING.md),
[WEB.md](WEB.md), [CLOUD.md](CLOUD.md), [CONTENT.md](CONTENT.md).

## 4. CI and workflows (what runs when)

Mohamed (2026-11-04, firm): **pull requests run only the fast checks**; heavy
jobs are periodic or manual. Never re-add PR/push triggers to heavy workflows.

| Workflow | Runs on | What |
|---|---|---|
| `ci.yml` | PR + push to main (newer run cancels older) | PR: `check` (fmt, clippy, tests, content, ids, What's new file; lesson demand per level (`kabar-tools demand --check`, #633, #655); level progression (`kabar-tools lint --warn --check`: shown answer position fails, the rest warns); reading coverage (`kabar-tools coverage --warn --check`, fails since 2026-12-15); advisory: README numbers, explanations; the Javanese dialect check fails, since 2026-11-13, and since 2026-12-14 also on grammar entries, speech levels and gloss examples) + Android arm64 clippy. Main only: wasm32 core/protocol, web build, Cloud Worker build + local e2e. |
| `android-preview.yml` | manual only (schedule dropped 2026-12-07: releases carry every change) | signed preview APK → `preview` release + feed (skips if main unchanged) |
| `coverage.yml` | every 4 h on main (GitHub fires 1–3 a day) + manual | line-coverage floor (93%). Red → fix in its own PR. |
| `settings-browser.yml` | every 4 h + manual; PR only when its test changes | Playwright check of Settings on the web build; the shared study-libs action `.github/actions/apt-install` (pinned by commit) first points apt at an Ubuntu mirror that answers (Azure, archive.ubuntu.com, kernel.org, MIT; it rewrites any `*.archive.ubuntu.com` and security.ubuntu.com source), since `--with-deps` calls apt |
| `android-webview-regression.yml` | `android/**` changes + manual | Kotlin/JVM tests |
| `mac.yml` | manual only (runner choice; no schedule since 2026-12-30), **never on PRs** | macOS build. Never wait on it to merge. |
| `web-deploy.yml` | push to main touching app/core/protocol/content/web, and after a release | deploys Worker `kabar-web`, stamped with the preview version and build (`scripts/version.sh preview`, like the preview APK) |
| `cloud-deploy.yml` | push to main touching server/protocol + manual | deploys Worker `kabar-cloud` (finds/creates D1, migrations, signing key, allowlist) |
| `release.yml` | manual only | alpha/beta/stable release (§ 6) |
| `content-feed.yml` | push to main touching `content/` or `curriculum/` + manual (dry run) | content-only feed on stable, beta and alpha, built with the released app's tools (study-libs `content-feed`, § 6) |
| `audit.yml` | weekly (Mon 05:17 UTC) + manual, **never on PRs** | `cargo audit` against RustSec (audit F23). A finding → fix in its own PR. |

Failure alerts: CI, both deploys, coverage, Mac, advisories, the Settings
browser check and the WebView regression end with an `Alert if main breaks`
job (study-libs `failure-alert`): when the workflow fails on main it opens
one "<workflow> failed on main" issue (or comments on it), and the next pass
closes it; pull requests, cancelled runs and runs started by hand are left
alone. It is a job inside each workflow, not a separate `workflow_run`
workflow, so the Actions list shows real runs only (2026-12-12; it also
replaced Mac's own "Mac nightly failed" report job). `main-clock.yml` is gone
the same day: GitHub's cron fires again, so coverage and the Settings check
run from their own schedules.

Advisory output (big Rust files, answer explanations,
level progression) goes in the job summary through `scripts/ci-advisory.sh`,
not in warning annotations, so a yellow annotation means something to act
on; errors still show. Actions are pinned by commit on Node 24 versions
(`actions/upload-artifact` v7, `download-artifact` v8, `setup-gradle` v6
with `cache-provider: basic`, the open-source cache); the WebView system
libraries come through study-libs `apt-install` like every other apt step.

Gotcha: `cloud-deploy.yml` finishes **green but skipped** when
`CLOUDFLARE_API_TOKEN` is missing. Check that the step "Deploy" succeeded.
macOS-15 runners are sometimes not acquired: rerun failed jobs later. APK
bundling (`android-preview.yml`, `release.yml`) goes through
`scripts/android-bundle.sh` (retries Maven up to twice), and every bundling
job (`android-preview.yml`, `release.yml`, `mac.yml`) gets `dx` from
`.github/actions/dx` (Actions cache per version/OS/arch).

## 5. Merge routine

1. Branch from `origin/main`; PR to `main`.
2. Add `changes/<topic>.yaml` (every PR; CI fails without one):
   `- {kind: new|improved|fixed, ar_eg: "...", en: "..."}` (optional `ar`),
   one line per change the learner can see; quote lines containing `:`.
   Give a `scope` (level such as `bipa3`/`j2`, or app area) whenever you can,
   and an `open` (lesson, unit or screen) when the line is about one; the
   What's new sheet groups by scope and opens the target (RELEASE.md §5).
   Housekeeping PRs add a file holding `[]`; a README-only PR needs none.
3. Update this file if behaviour, process, commands or state changed; update
   README's hand-written feature/roadmap/run tables when they change.
4. Before merging: merge latest `origin/main`, run the checks, wait for green
   CI on that commit, then **squash-merge yourself**. Green and slightly
   behind main with no overlap is fine. Never force-push `main`; never
   `git add -A` with a target dir inside the checkout. If main is red, look
   for an open fix PR first.
5. A session may only push its own designated branch.

## 6. Releases and updates

- **One release flow (Mohamed, 2026-11-26):** Batna, Kabar and Steps run Release the same way: a run publishes; tick "Dry run" to only build and sign the APK and Kabar.app.
- **Numbering (Mohamed, 2026-11-08):** calendar versions `YEAR.MONTH.N`
  (`2026.11.1` = first release of November 2026) and one build number for
  every build, preview or release (commits on `main`). Android versionCode
  = 20000000 + build; Mac CFBundleVersion = build. `scripts/version.sh`
  works it out; `Cargo.toml` keeps `2026.11.0` and is never bumped by hand.
  Details: `docs/RELEASE.md` §3. First calendar release: `v2026.11.1`
  (2026-11-08); the last old-style one was `v1.0.0-alpha.3` (2026-11-06).
- Channels: `preview` (CI), `update-alpha`, `update-beta`, `update-stable`
  (a beta also goes to alpha; stable to every channel; feed tags never
  change, installed apps read them). Human release tags: `v<version>`
  (`v2026.11.1`), with a download table by platform (study-libs
  `release-page`), `Kabar-<v>-android-arm64.apk`, `Kabar-<v>-macos-arm64.zip`,
  `SHA256SUMS.txt` and the changelog.
- **Alpha only when Mohamed says so** («طلّع ألفا»), together with Batna
  unless he says otherwise. Steps: Actions › Release › Run workflow
  (channel alpha; no bump PR) → verify `update.json` with
  `kabar-tools update verify` against `crates/app/update-key.pub`.
- Preview builds are signed with the release keys, so any build can switch
  channel in Settings › Updates.
- **Stable is published since 2026-12-02** (each app releases on stable when
  its work is done, Mohamed). **Content without a release (Mohamed,
  2026-12-07):** a merge that changes `content/` or `curriculum/` publishes a
  content-only feed on stable, beta and alpha (`content-feed.yml`, study-libs
  `content-feed` with `content-paths: content curriculum`): the released
  app's own tools build the bundle, the APK and Kabar.app are carried, file
  names carry the build, and the history entry is `kabar-tools content
  changes`. The content row opens «الجديد في الدروس» (`SheetMode::Lessons`,
  `sheet::lessons_only`: only lines under a level); while the bundle
  downloads Settings shows the file, size, MB so far and percent
  (`Status::content_progress`). `docs/RELEASE.md` §5. A 404 feed is
  `Failure::NotPublished`, not a network failure: picking a channel probes
  its `update.json` first and a 404 refuses the pick (`Status::unpublished`,
  a note under the picker); a device already on an empty channel sees
  "nothing published here yet" with «ارجع لألفا» (`Act::FollowAlpha`).
  Offline, the pick goes through as before. Issue #656.
- Over the air: signed `update.json` (+ `.sig`) per channel; a separate signed
  **content bundle** (lessons, stories, radio, glosses, CSS) applies at the
  next launch without reinstalling; CI skips the APK when only
  content/changes/docs/CSS changed. Downloads resume. Offline audio packs per
  unit are wired to the `packs` release (`KABAR_PACKS_URL`, not published yet;
  a 404 reports "no packs published yet", and device clips live in
  `<data>/packs/audio/` apart from `<data>/audio/`). [RELEASE.md](RELEASE.md),
  [COMPATIBILITY.md](COMPATIBILITY.md).
- What's new comes from `changes/*.yaml` (Morphe-style sheet before/after an update).
  A release groups by level/app (`scope`), and a line with `open` opens its
  lesson, unit or screen. A digest line, a box of finished lessons the
  release changed, and a search/filter over the changelog sit on top
  (`crates/app/src/update/groups.rs`, `filter.rs`).
- A check shows the app's answer as soon as the feed is read; a newer
  content bundle downloads after it. Every update request fails after 20 s
  without progress (lookup, connect, each read), so a connection Android cut
  while the phone was locked doesn't hold the check for minutes.
- The content bundle has its own lock (`Updater::content_job`), apart from
  `job` (check/download/install): taps on download or install wait for a
  running job instead of being dropped, and never wait for the bundle.
  A channel pick (2026-12-02) shows at once (`Status::switching`, «بيحوّل
  على القناة دي…») and bumps `content_epoch`, so a bundle download for the
  old channel stops at its next read (`content::refresh_until`) instead of
  holding the switch until it finishes.
- One function says what each update phase shows (`update/stage.rs`:
  headline, detail, hint, buttons); Settings, the Today banner and the sheet
  render it, so failures show everywhere and a failed download keeps its
  banner. The sheet's offer mode swaps its body by step (ring while
  downloading, installing, done, failed, permission; notes behind one tap),
  the footer always shows the step, and the download button carries the
  size. On a metered network a manual download asks first
  (`stage::MeteredConfirm`, mounted in the shell); «استنى الواي فاي» sets
  `prefs.wifi_download` and the next unmetered `step` downloads it.

### Secrets (names only, values never in git)

| Where | Name | What |
|---|---|---|
| GitHub Actions | `KABAR_UPDATE_SECRET` | Ed25519 feed signing key |
| | `KABAR_ANDROID_KEYSTORE`, `KABAR_ANDROID_KEYSTORE_PASSWORD` | APK release keystore |
| | `KABAR_MAC_CERT_P12`, `KABAR_MAC_CERT_PASSWORD` | self-signed code-signing identity |
| | `KABAR_GOOGLE_CLIENT_SECRET` | Google Desktop client secret (same value as Batna's) |
| | `KABAR_GOOGLE_SERVICES_JSON` | Firebase config for pushed reminders (**not set yet**) |
| | `CLOUDFLARE_API_TOKEN` | deploys kabar-cloud and kabar-web |
| | `KABAR_ALLOWED_EMAILS` | who may sign in |
| | `GEMINI_API_KEY`, `AZURE_SPEECH_KEY`, `FCM_SERVICE_ACCOUNT` | optional Cloud keys (**not set as of 2026-11-02**) |
| Mac Keychain | `kabar-update`, `kabar-android`, `kabar-codesign` | originals, from `scripts/release-secrets.sh` (also `~/.kabar/`) |
| Mac `.env` | `KABAR_CLOUD_URL`, `KABAR_GOOGLE_CLIENT_ID`, `KABAR_GOOGLE_CLIENT_SECRET`, `AZURE_SPEECH_KEY`, bake-off keys | local builds and pipeline |

Public (not secret): `GOOGLE_CLIENT_IDS` in `crates/server/wrangler.toml`
(Kabar still borrows Batna's Desktop client).

### Live URLs

| What | URL |
|---|---|
| Kabar Cloud | https://kabar-cloud.hamorefaat85.workers.dev |
| Kabar web | https://kabar-web.hamorefaat85.workers.dev |
| Releases | https://github.com/MohamedRef/Kabar-app/releases |

Sign-in: Google (PKCE loopback) **or username + password** (Argon2id on
device, `Login` DO; changing `PASSWORD_PARAMS` or the salt prefix invalidates
every password). On macOS the session lives in `<data dir>/cloud-session.json`,
not the Keychain (self-signed apps re-prompt). [CLOUD.md](CLOUD.md) § 4.1.

## 7. Content and pedagogy

Numbers (generated in README): BIPA 1–7 (70 units, ~800 lessons, ~4,150 new
words), J1–J6 (38 units, ~430 lessons, ~1,550 words), 10k Indonesian + 3k
Javanese glosses, ~630 Arabic Bridge cards, 108 Sinetron + 108 Radio
episodes, 10 personas, 20 golden sets.

Rules (Mohamed's decisions; all in force):
1. **Everything is unverified until Mohamed approves it.** Passing a lesson
   shows "finished ✓"; the unverified badge clears only when he taps
   «المحتوى سليم». Javanese and AI content are never auto-promoted by a score.
2. **Javanese = Yogyakarta + Madiun (Mataraman)**, street speech: contracted
   ngoko (ra, wis, sik), particles lho/to/ta; shop/neighbour krama. No Arek or
   Semarangan forms (`kabar-tools dialect`, list in
   `content/javanese/dialect-guard.yaml`; it scans lessons, Sinetron, Radio,
   grammar entries, speech levels and gloss examples, and CI fails on a hit;
   deliberate uses go in its `allow:` list with a reason, as
   `{ forms: [...], why: ... }` when only some forms may stay, so a new
   Surabaya form in the same file still fails). Grammar entries that
   contrast the dialects and Reader glosses whose headword is itself a
   Surabaya word (recognition entries, note "understand it, but in Jogja
   and Madiun say …") are allowed that way. The only Arek taught is recognition:
   grammar `jv.dialect.arek` is taught hear-only in `j1.u05.l06` (hear gak /
   onok / koen, answer in Jogja ngoko), listed in the guard's `allow:`.
   Madiun everyday ngoko (nang, teko, sek, nemen, ae, panggah, lagek) is taught
   to say with Madiun friends in unit `j4.u07` (grammar
   `jv.dialect.madiun-ngoko`, Mohamed 2026-12-02), each lesson allowed in the
   guard; with elders and Jogja friends the learner still says neng, saka, sik,
   banget or krama. Elsewhere those forms stay recognition only (`j5.u03.l09`). Plain e, never é/è (except aksara
   items about the vowel). Madiun-only words stay unverified until sourced.
   [curriculum/JAVANESE-FOCUS.md](curriculum/JAVANESE-FOCUS.md).
3. **Indonesian street speech** in dialogues (nggak, udah, aja…), formal in
   reading/official scenes; slides show both; `new_words` keep the dictionary
   form; closed exercises accept both via `alternatives:`.
   [curriculum/INDONESIAN-STREET.md](curriculum/INDONESIAN-STREET.md).
4. **Lesson shape** (validator-enforced): 1 slide with 3 examples, 10
   exercises of ≥4 types, a 4–6 line dialogue, 8 new words, ~6–7 min (cap 7,
   8 at BIPA 5–7 for longer listening, Mohamed 2026-12-15); each new
   word in ≥3 exercises of ≥2 types; word lessons go before the unit's
   practice lesson; the unit review retrieves a word from every learn lesson;
   at most 3 (hard limit 4) words of one tight semantic set per lesson;
   listening texts over 12 words and dictations over 10 add time to the
   estimate; task demand per BIPA level may not slip back
   (`content/demand-limits.tsv`, #633); every option in a listen or
   multiple-choice item has the same shape and about the same length, and the
   share of items where the longest option is the answer stays inside a
   band around chance (25–40%) or moves toward it per level, BIPA and J,
   since far below chance is as much a cue as far above (same file, #655,
   #661); every
   text has `ar_eg`, `ar`, `en`; BIPA 3+/J4+ closed items need `explain:`;
   an answer that contains a comma is quoted in a YAML flow list, or the
   comma splits it in two (the content check fails an English
   `answers_meaning` answer that starts in lower case, #663).
   Toolkit and full rules: [scripts/curriculum/README.md](../scripts/curriculum/README.md),
   [PEDAGOGY.md](PEDAGOGY.md), [AUTHORING.md](AUTHORING.md).
5. **Arabic Bridge**: every new word with `arabic:` leads to a card in
   `content/bridge/id.jsonl` naming the same source (`bridge:` override).
6. **Cast**: speakers only in their registered role (`content/cast.yaml`,
   [CAST.md](CAST.md)). Every asset, character, story or game is linked to a
   unit/lesson and shown in the app.
7. **Arabic number agreement** in UI: 1 singular, 2 dual, 3–10 plural, 0 and
   11+ singular. Templates use `{n|one|two|few[|many]}` filled by
   `kabar_core::coach::voice::fill` / `Ui::fill`; never `.replace("{n}", …)`.
8. **No dead UI**: anything that looks like a card/tile/row/chip opens what it
   shows (`.tap` classes, `card-action`; `dead_ends.rs` enforces it).
9. Glosses: never reorder `content/glosses/id/plan.tsv`; extend with
   `gloss plan --count N` + new batches. Lemma convention: chat forms take the
   dictionary form as lemma.
10. Every dataset, corpus, font and sound goes in `ATTRIBUTION.md`.
11. Use the test texts in [SPEC.md](SPEC.md) § 24 in tests and demos; tests
    never call live APIs (recorded fixtures in `fixtures/`).
12. **Choice options are never shown in the written order** (critique
    2026-12-01 #1): the player and level tests reorder every choice item's
    options from the first showing (`kabar_core::lesson::shown_options`,
    uniform, fixed by lesson/test id + exercise id, so every device and a
    resumed lesson agree); a retry reorders again and moves the answer
    (`retry_options`). The answer index follows its option; results, synced
    events and saved answers never hold an on-screen position (saved answers
    keep option text). `kabar-tools lint` reports per level the answer's
    written and shown position (CI fails a level shown first more than 10
    points off chance), words used before the lesson that teaches them
    (`--early <level>` lists them) and Sinetron/Radio/dialogue median length
    per level (a level shorter than the one before is warned). Advisory
    except the shown-position check. Radio grows by level: each BIPA 3–5
    episode has a second dialogue scene (a role-play, interview or live
    report on the unit's topic) recycling the unit's words, and its
    `minutes` is at least its spoken words / 100, rounded up (3–8). BIPA
    6–7 (Mohamed 2026-12-02): BIPA 6 median ~680 words at 7 minutes, BIPA 7
    ~750 at 8 minutes, the validator's cap (PEDAGOGY "Radio ≤ 8 min"); going
    past ~800 words needs that cap raised first. Javanese J1–J6 (2026-12-26):
    medians ~430/450/480/520/600/650, each episode with a second scene. An
    episode has exactly two voices, its hosts, so a scene with a seller,
    an elder or Mohamed is a role-play the hosts voice, opened by a casting
    line ("Adegan liya. Sekar, kowe Bu Siti…").
    Fixing an early word: swap it for a
    taught word (Top-300 words: rewrite, don't teach early; see
    `scripts/curriculum/README.md`), and check the word's other early uses
    with `--early` on the later levels too, since removing only its first
    use moves it to the next level's count. Glosses and slide bodies don't
    count; accepted alternative answers do.
13. **Upper-level exercise kinds** (same lesson engine, `kabar.lesson/v1`):
    `reading` (a longer text, optional title/audio/meaning, 2–6 questions in
    the learner's language, right only when all are), `writing` (prompt,
    optional `min_words`, a model `sample` + `sample_meaning`, a 2–6 point
    `checklist`; the learner self-checks, like an open translation) and
    `speaking_prompt` (prompt, sample, checklist; practice, ungraded).
    Fixture: `fixtures/lessons/bipa5.long.yaml`. They only send their
    `words:` to review. An app build older than this rejects a content
    bundle that uses them (the bundle check fails, nothing breaks silently),
    so ship the app before content that uses them. Lessons add them only as
    new exercise ids appended after the last one (ids never move or change
    type), inside the kind's exercise cap and the 7-minute limit (a reading
    costs 30 s + 20 s per question + 2 s per 5 words, a writing 120 s + 4 s
    per `min_words`, a speaking prompt 90 s). `kabar-tools coverage` also
    measures every `reading` text (item `lesson#eNN`, kind `reading`),
    counting words glossed in that exercise's `explain` as glossed.
12. **Arabic-script pronunciation** (`kabar_core::pron`, guide rows in
    `crates/app/src/pron.rs`; scheme in the module doc). Arabic letters plus
    پ for p (Mohamed approved the change 2026-12-02, «غيّرها»): ŋ is «نْغ», ŋg
    «نْج», ŋk «نْك», ny «نْي»; the weak e is a bare kasra whose syllable the
    app shows faded (`PronRun.weak` → `.pron-weak`, ZWJs keep the letters
    joined across the span). e comes from `content/pron/id.tsv` (g2p_id),
    then `content/pron/overrides.tsv` (é/è open, ê weak), then the rules: a
    final e is open, and in Javanese so is an e in a closed final syllable
    except krama -aken and the listed ə words (wontên, sênêng). g2p_id has no
    names, months or many loanwords: add them as `id` overrides (Indonesia,
    Mesir, Desember). Javanese has its own list, `content/pron/jv.tsv`
    (overrides first, then the list, then the rules): the 1,000 most frequent
    lemmas of the Javanese glosses and lessons (ranked by `content/freq/jv.tsv`),
    built by `kabar-tools pron jv` with a source per row (`override`, `jvwiki`
    = how Javanese Wikipedia marks é/è when its dump is in `data/raw/`, else
    `rules`). Never hand-edit it: fix a word in `overrides.tsv` and rebuild.
    **Javanese ɔ vs o** (critique #7, 2026-12-14): ɔ is «ـَوٰ» (a small alif on
    the و instead of the sukun, as in «الصلوٰة»), o stays «ـَوْ», so lara
    لَوٰرَوٰ (sick) and loro لَوْرَوْ (two) differ. ɔ is a final open-syllable a
    and the a before it (apa, kanca), and the letter o in a closed syllable
    (wong, pondhok), before i or u (kopi), or before a final ɔ or a closed
    final è (ora, ngomong, golèk); chat spellings that write ɔ as o are `ò`
    overrides (opo òpò, iso isò). U+0670 is the only mark beyond the basic
    set (the guide has a row for it); Mohamed approved it on 2026-12-15. Javanese pron stays unverified. Golden
    lists: `must_be_open_e_indonesian`, `javanese_open_and_weak_e`,
    `javanese_open_o` in `crates/core/src/pron/tests.rs`;
    `kabar-tools pron show --lang jv <words>` prints codes and script.

## 8. Testing

- ~94% line coverage (floor 93, ratchet = one point under main). Run
  `just coverage` before merging a PR that adds code.
- Harnesses: FakeCloud hub, click-through Dioxus DOM tests (`test_dom.rs`,
  `testkit.rs`, `test_screens.rs`, `screen_kit.rs`; merging them is open
  work), scripted AI, workerd e2e, Playwright `settings-browser.cjs`.
- Page scripts have Node tests (`crates/app/tests/*.test.cjs|mjs`, run by CI
  with `node --test`, no npm deps): Android Back, the Settings keyboard trap
  and the lesson keys (`assets/lesson-keys.js`). A script tested there is
  loaded with `include_str!`, never written inline in Rust.
- Android Back: the shared `study-shell` controller keeps one history trap; `BackKey.kt` routes
  the Back key through the page (every Back = one step; exit only from Today).
  Tests use `history.system()`, not `history.back()`.
- Android crash reports start from Settings › Storage diagnostics
  (WebViewGuard records renderer loss and exit reasons). The next start
  also shows the last Java crash (exception and first frames, kept by
  WebViewGuard's uncaught-exception handler) and the last Rust panic
  (`last-panic.txt` in the data folder, `diag::keep_panics_in`).
- One Kabar screen per process: `MainActivity` is `singleTop`, and the
  invisible helpers (SignInReturnActivity, ShareActivity, UpdateTapActivity) bring the running
  task forward through `KabarFront` instead of starting the launcher intent.
  A second MainActivity in the same process crashes Kabar (Rust and its
  WebView start once). `scripts/android-check-apk.sh` checks the launch mode;
  `android/renderer-tests` covers KabarFront and the Java crash note.

- Journey test (audit F23): `store/journey_tests.rs` runs first launch →
  grade → restart → restore (backup on a new phone) → two-device sync on
  one review state. What only a device can show is the manual matrix in
  `docs/NATIVE_QA.md`; record runs there against their exact commit.
- Shared plumbing with Batna: `docs/INFRA_PARITY.md` (audit F24, same file
  in both repos). A fix there says in its PR whether Batna needs it too.

## 9. Current state (2026-12-26)

Today has a «أضعف 3 مواضيع عندك» card (2026-12-26, as in Batna and Steps): the three practice topics answered worst over the last 14 days (`plan::weak_spots`, the plan's weak-spot rule: at least 3 answers, under 80% right), each opening where it is practised: its game, its lesson (practice is logged by lesson title, `journey::lesson_id_by_title`), Studio, Chat or Listen (`coach/weak.rs`). Hidden until a topic qualifies.

Review sessions are kept when he leaves the Review screen mid-session and continue on return (2026-12-26); phone focus keeps only the essentials of a review card.

Curriculum fix round (2026-12-02), from the 2026-12-01 critique (`/mnt/project-files/kabar/critique-2026-12-01*.md`, brief and follow-ups in `/mnt/project-files/kabar/FIX-BRIEF-2026-12-02.md`): options shuffled from the first showing; ~45 core words moved into BIPA 1–2; yang + passive and -kan/-i recycled in BIPA 3–4 reviews; KBBI spellings; 31 long texts (150–420 words) in BIPA 5–7; Javanese elders/shops addressed in krama from J1 ("market kit"), sampeyan = madya (Mohamed 2026-12-02); Madiun and krama madya recognition slides in J5; Javanese frequency list rebuilt without Arek forms; J1 stories graded; ~1,230 new glosses; new Arabic-script pron rule (ng «نْغ», p «پ», faded weak e). Next rounds (Mohamed 2026-12-02): full Madiun and madya units (j4.u07/j5.u07), radio length growing by level (BIPA 3–7 done 2026-12-14: medians 470, 523, 608, 677 and 754 words after BIPA 2's 431, one more scene per episode; Javanese J1–J6 done 2026-12-26: medians 426/446/482/518/595/653). j4.u07 «Omongan Madiun» is in (2026-12-14) and j5.u07 «Basa madya» (2026-12-26), both draft and unverified.

The code is MIT licensed since 2026-12-01 (`LICENSE`); third-party files and any book material keep their own licences (`ATTRIBUTION.md`).

Today uses shared compact cards for the coach’s assigned lessons. Stats shows the monthly study calendar with recorded activity and any named assignments before the learner's target level date. The study calendar shows total planned minutes in each date cell and opens a lesson from its full row. The month and selected day sit side by side when the calendar has enough space.
The shared study-start cards open the first unfinished assignment and the existing Review screen independently. Without a target, a coach plan with both a pending lesson and pending cards uses the same two actions.

Lesson and test choices can use several columns. Slides pair the teaching text with the example list on a wide reading surface.

| Milestone | State |
|---|---|
| M0 bake-off | code done; run on the Mac with real keys |
| M1 shell, M3 engine, M4 pipeline, M5 reader, M6 review, M7 coach, M8 journey, M10 games, M11 Javanese, M12 personas/Sinetron/Radio | done |
| M2 Kabar Cloud | deployed 2026-11-02; Gemini/Azure/FCM secrets unset; own Google client still to make |
| Web | phases 1–2 live (sync, AI, voices, password sign-in); phase 3 offline packs + OCR |
| M9 Studio | mind maps only; pen writing paused |
| M13 | content done; performance pass open; aksara and widgets parked |
| Releases | `v2026.11.16` (2026-11-22, alpha, build 964 at `1725fd1`); `v2026.11.15` (2026-11-22, alpha, build 962 at `baffc4e`); `v2026.11.10` published 2026-11-15 (alpha channel; calendar versions since `v2026.11.1`, 2026-11-08); previews by hand only (since 2026-12-07) |
| Critic loop | final pass 10 done 2026-11-04; loop closed. Don't start another unless asked. |
| Open PRs / issues | 2026-12-14: none open. #661, #687–#689, #692 and #710–#715 were closed as done on 2026-11-19/21 |
| Mac desk tools | ⌘K quick search, drag-to-resize sidebar and Reader word panel (`crates/app/src/desk/`, 2026-11-11, ported from Batna) |
| Focus mode | `desk::FocusToggle` = shared `study_ui::FocusToggle` (study-libs #50) on every width and platform, in lessons, tests and review sessions: hides `data-study-chrome` (sidebar, rail, top bar), the lesson notes pane, and on Android the system bars (`platform::use_immersive`, `SystemBars.immersive`); `pref.study_focus`, `data-study-focus` (2026-11-29); icon only on every width, label as accessible name and tooltip (study-libs #55, 2026-12-01); on a phone (under 600dp) it also hides what a screen marks `data-study-extra`, so a classic review keeps only Finish, progress, the card and its answer, and the ratings (the cards-left line, rate hint, key hint and Javanese content check step aside; study-libs #78, 2026-12-26) |
| Study timer | `lesson::timer::LessonTimer` = shared `study_ui::StudyTimer` (study-libs #66) in the lesson top bar: today's minutes (`history::day` seconds + this lesson's active time) toward `DailyPlan::size` minutes, a popover card (live stopwatch of today, study-libs #67, plus coloured capsules), hide synced as `study_timer_hidden`; pauses when hidden, unfocused or idle 3 min (2026-12-07) |
| Study time | `stats::time::TimeSection` on Stats = shared `study_ui::TimeDashboard` (study-libs #68) on the activity log: lesson (`LessonStep`, placed in its level and unit), new words, reviews and practice seconds per day and hour; goal = `DailyPlan::size` minutes; the streak is the Pelita (`TimeStats::with_streak`); no calendar of its own (HeatCard). Tiles open Today, Coach, the Journey, a unit, Review or Play (2026-12-07) |
| Brand | K2 since 2026-11-08: kawung launcher icon on batik indigo; the same mark beside the name (`brand.rs`) |
| Start over | «ابدأ من الأول» per level or the whole course (ported from Batna #1341): one synced marker `reset.<level>` / `reset.all` in `settings`, its row HLC is the cutoff; nothing deleted, undo removes it (see § 2 Start over) |
| Coverage | 94.42% when last measured 2026-11-04 (floor 93) |
| Arabic-script pronunciation | 2026-12-02 fix of the 2026-12-01 critique: ŋ «نْغ» vs ŋg «نْج», p «پ», faded weak e, ~140 `id` overrides (names, months, loanwords) and ~275 `jv` overrides plus the Javanese closed-final è rule (§ 7 rule 12); 2026-12-14: the 1,000-lemma Javanese list `content/pron/jv.tsv` (`kabar-tools pron jv`) and the ɔ mark «ـَوٰ» (critique #7). Javanese stays unverified; the list was built without the Javanese Wikipedia dump (882 rows from the rules, 118 from hand overrides): rerun `kabar-tools pron jv` on the Mac after `scripts/fetch-sources.sh jvwiki` to add Wikipedia's é/è |

### Open work and known gaps

- j5.u07 «Basa madya» (2026-12-26, krama madya, sampeyan = madya) is in, draft
  and unverified: grammar `jv.speechlevel.madya-speak` (say madya to sellers,
  becak drivers and neighbours your age; elders, teachers and officials still
  get krama alus with krama inggil), `jv.speechlevel.madya` no longer says
  hear-only, 12 lessons at Pasar Sleko, glosses batch 40, `radio.j5.u07`,
  Sinetron `e109`, j5.test t40–t43, the Sambel pecel Madiun card. A Madiun
  speaker should check the madya forms (napa, niki/niku, mawon, ngoten, ajeng,
  teng, pun, onten, sakniki, riyin, taseh). Sinetron `e108`/`e109` list after
  the season finale `e107` (episodes sort by number).

- Used before taught (`kabar-tools lint`, 2026-12-14): early words per
  level are BIPA 1–7 65/61/74/111/104/97/49 and J1–J6 55/24/60/27/26/15
  after the 2026-12-15 curriculum merge (were 65/61/93/147/210/80/48; the
  rewording alone reached 74/104/91 at BIPA 3–5, and the new reading,
  listening, radio and Javanese text added some back). What's left is mostly
  everyday words that are only "taught" late as part of a BIPA 6–7 phrase
  card (artikel, nilai, data, laporan, keuangan, sederhana): they need
  teaching as words at BIPA 3–4, not rewording. Six of them are now taught
  there (Mohamed 2026-12-15): Islam and agama in bipa3.u01.l08, hewan in
  bipa3.u02.l09, berubah in bipa3.u09.l06 (moved from bipa5.u09.l09),
  sosial in bipa4.u02.l02, ekonomi in bipa4.u06.l04; early words are now
  BIPA 1–7 65/61/74/108/102/97/49. Also left: words that are the lesson's own theme (asap,
  limbah, semen, antibiotik), accepted alternative answers, and
  morphology distractors (kunjungi, menanamkan). BIPA 1–2, 6–7 and J1–J6
  are untouched.
- Critique 2026-12-01 (code lane, 2026-12-02): options shuffled from the
  first showing; `kabar-tools lint` (answer position, used-before-taught,
  length per level); `reading` / `writing` / `speaking_prompt` kinds in the
  player and level tests. First content (2026-12-14, all draft and, for
  Javanese, unverified): 33 exercises. BIPA 4: readings in u05–u07, writing
  in u02–u04 and u09, speaking prompts in u03–u10. BIPA 5: writing in u01,
  speaking prompts in u04 and u06–u09. J5: readings in u01 and u03–u06,
  speaking prompts in all six units, writing in u06. Five structure slides
  (BIPA 4 u02.l09, u03.l09, u04.l09, u09.l08; BIPA 5 u01.l11) were folded
  into the writing task's prompt and checklist to make room. Still missing,
  because the lessons are full (exercise cap or the 7-minute limit, and ids
  can't be removed): a reading in BIPA 4 u01–u04, u08–u10 and in all of BIPA
  5–7; writing in BIPA 4 u01, u05–u08, u10, BIPA 5 u02–u10, J5 u01–u05;
  anything in BIPA 4 u01, BIPA 5 u02, u03, u05, u10, BIPA 6–7 and J6. Needs
  Mohamed's choice: a longer limit for lessons that hold a long kind, a
  dedicated long-text lesson per unit (renumbers the review lesson, so needs
  an id migration), or retiring some short exercises (also an id migration).
  The dialect check also scans Javanese grammar entries, speech levels and
  gloss examples and fails on a hit (2026-12-14: ~1,340 hits fixed or
  allowed per form, `ADVISORY` off in `dialect.rs`). The Javanese frequency
  list folds é/è/ê to e from the next `kabar-tools freq jv` run.
- Reading coverage (2026-12-15, Mohamed): CI runs `coverage --warn --check`
  and fails on any Sinetron episode, Radio script or reading text over its
  unknown-word limit, or any lesson dialogue over it that
  `content/freq/dialogue-over.tsv` doesn't list (it lists none today). Lesson
  dialogue lines can't carry glosses (no `note`), so a dialogue is fixed by
  teaching or rewording. The j1.u05.l04 card is now `adhem`, like every
  sentence and j5.u03.l07 (Mohamed 2026-12-15; the old card's review history
  doesn't carry over).

- #655 (longest option is the answer): measured by `kabar-tools demand`, held by the ratchet. Wrong options rewritten at BIPA 2–7 and J1–J6 (about 1,090 items, 2026-11-16): listening went from 46–90% to 7–36% per level, multiple choice from 37–71% to 16–35%; "pick the shortest" stays under ~35%. BIPA 1 (38/35%) was already under 40% and untouched. Left alone on purpose: single-word items whose distractors are pinned by `words:`, proper names, aksara/spelling pairs. All rewrites unverified until Mohamed reviews them.
- #633 (BIPA 5–7 task demand): all six content batches merged (#642, #644, #645, #646, #647, #643); Arabic-only listen options are 0% at BIPA 5–7 and the ratchet holds them there. The README keeps "(aim)" on BIPA 5–7 CEFR labels: the mappings stay low-confidence and listening texts are still short of C1 length. Listening texts grew on 2026-12-14 (lesson means 17.5 / 22.6 / 28.2 → 39.7 / 43.2 / 48.4 words at BIPA 5 / 6 / 7, held by column 4 of `content/demand-limits.tsv`; level-test listen items are now passages with a "which sentence was said" question). Mohamed chose 8-minute lessons at BIPA 5–7 (2026-12-15, `pacing::max_lesson_seconds`; 7 minutes everywhere else), and the means are now 48.6 / 61.8 / 78.2 words, past the ~45 / 60 / 75 aim. Drop "(aim)" in `readme.rs cefr_label` only when Mohamed decides.
- Code review of 2026-11-19 (read-only, one agent per area, nothing
  reproduced; each item has file:line, a scenario and a fix idea): #710
  offline packs, #711 lesson player and Review, #712 Reader, #713 updates,
  #714 coach, #715 accounts and sign-in. Fixed: #710 (all 11 items), #711
  (all items: #709, #718 and Lanjut/level-test/practice/Card Wall), #712
  (all items: #706, #716, #717, #731), #713 (all items: #732). From the earlier sync,
  grading and web reviews: #687's cached TTS for a revoked device and reset
  cutoff (#703, #705), #688 items 1–5 (#694, #720), two #689 points (#700);
  all of these issues were closed as done by 2026-11-21.
- Content review of 2026-11-19, waves 1–4 (#667–#671, #684–#686, #691, #697,
  #698, #701, #707, #708): one line-by-line pass over every lesson, test,
  Sinetron episode, radio script, grammar entry and Bridge card. The points
  left for Mohamed (#692's comments and the wave PRs) were decided on
  2026-11-19 after he delegated them («الباقي اختار الانسب والادق»: most
  suitable, most accurate): #720 (grading), #721 Sinetron, #722 Radio, #723
  grammar, #724 Bridge, #725 cast, #726 lessons. Each PR lists every
  decision under «Every decision», so any one can be undone on its own.
  Rules used: accurate first (KBBI, `speech-levels.jsonl`, a quick web
  check), then what the course teaches (krama for elders, strangers and
  shops; never krama inggil for yourself; cast roles), then natural
  Egyptian Arabic. Nothing was checked by a native speaker; all of it stays
  unverified. Two BIPA 7 radio lines changed spoken text (#697); audio is
  TTS from the text, so nothing to regenerate today.
- Grammar review list (2026-12-14): `docs/curriculum/GRAMMAR-REVIEW.md` lists
  all 164 grammar entries by level (first lesson that teaches each), one line
  each: what it teaches, what was checked, what changed, confidence. Two
  entries fixed (`id.number.ordinal` ar_eg, `id.hope.semoga` KBBI insyaallah),
  seven medium with reasons. Mohamed settled its six decisions on 2026-12-15
  (they are at its top: insyaallah unified, three entries edited, *sakit*
  kept, Madiun claims stay unverified). Every entry is
  still `status: draft`, `verified: false`; Mohamed approves level by level
  (curriculum/README.md § Reviewing).
- Radio length by level (2026-12-14, Javanese 2026-12-26): BIPA 3–7 medians
  are 470/523/608/677/754 words, J1–J6 426/446/482/518/595/653; BIPA 7 and
  three J6 episodes are at the 8-minute cap. All new radio lines are
  unverified; each file's `review.notes` lists its new facts to check. A Radio or Sinetron episode downloaded
  before its text changed now counts as not downloaded and offers the
  download again (`AudioCache::track` checks a fingerprint of the lines,
  2026-12-15; older tracks are checked by line count).
- Mohamed's steps: Cloud keys (`GEMINI_API_KEY`, `AZURE_SPEECH_KEY`,
  `FCM_SERVICE_ACCOUNT`, `KABAR_GOOGLE_SERVICES_JSON`) so AI, cloud voices and
  pushed reminders work in release builds; bake-off on the Mac.
- Learner review of all content (glosses, Bridge, Javanese).
- Pen writing features (Notebook, handwritten answers, aksara calligraphy)
  paused; keep S Pen hover. Widgets and aksara (M13) parked.
- Not yet verified on a real device: Back-key routing, update notifications,
  the lock/unlock freeze fix (`vendor/`, tested on desktop sockets only).
- Test debt: merge duplicate click-test helpers.
- Big files: two Rust files are over 800 lines (`update/view.rs`, `test_dom.rs`;
  `scripts/check-file-sizes.sh` lists them); split each when a PR already changes it a lot (AGENTS.md § Small files).
  About 410 strings still sit in the shared `Msg` (some used by several
  features, some typed as `Msg` in helpers); move them as features change.

## 10. Resume message

- 2026-11-26. The full-month study calendar groups scheduled lessons under linked curriculum headings. Both calendar and agenda route each heading to its course or unit and each lesson to its player.

Mohamed can paste this into any new chat or account to continue:

> Continue work on my apps Kabar (`MohamedRef/Kabar-app`) and Batna
> (`MohamedRef/Batna-app`). Before anything else, read `AGENTS.md` and
> `docs/HANDOFF.md` in each repo you touch and follow them. Reply to me in
> Egyptian Arabic. Keep `docs/HANDOFF.md` updated in every PR that changes
> behaviour, process or state.

## 11. Log

- 2026-12-30: the Mac nightly is off (Mohamed 2026-12-30: no scheduled runs when nothing changed, so the nightly is off): `mac.yml` runs by hand only (Actions › Mac › Run workflow), and its afternoon second try and "Mac run needed?" gate are gone. Releases still build and test the Mac app. Batna and Steps match.
- 2026-12-26: Javanese unit j5.u07 «Basa madya» (Mohamed 2026-12-02: krama madya as a full unit, sampeyan = madya): speak madya to sellers and neighbours your age, switch up to krama alus for elders; 12 lessons, grammar `jv.speechlevel.madya-speak`, 29 glosses (batch 40), `radio.j5.u07`, Sinetron `e109`, four j5.test items, souvenir Sambel pecel Madiun. Javanese Radio J1–J6 longer (radio length by level): a second host role-play scene per episode plus intro, spotlight and recap lines, medians 233–259 → 426/446/482/518/595/653 words. All draft and unverified.
- 2026-12-26: Today shows the three weakest practice topics (last 14 days), each opening its game, lesson, Studio, Chat or Listen (`coach/weak.rs`).
- 2026-12-26: a review session survives leaving the Review screen (a tab, Today, a word's page): its session, view and summary are globals (`review.rs` `SESSION`/`VIEW`/`SUMMARY`), cards in hand go back on top when the view unmounts, and coming back carries on; Finish still ends it. Phone focus hides `data-study-extra` marks (study-libs #78, study-ui pinned `2740672`).
- 2026-12-25: the Mac nightly and its immediate dispatched retry both got no macos-15 runner on 2026-12-24. The retry job is replaced by a second cron at 14:29 UTC that builds on macos-26 (its own runner pool) only when no Mac run passed that day, as in Batna and Steps; `release.yml` gets a `mac_runner` input (macos-15 or macos-26), and the Mac alert reads every job through `needs-json`.
- 2026-12-17: the Mac nightly was red on 12-14, 12-15 and 12-17 with nothing tested: no hosted macOS runner picked the job up in 15 min (GitHub capacity). `mac.yml` now ends with a `Retry if no Mac runner` job: a scheduled run that did not pass starts the workflow once more by dispatch (a dispatched run never retries itself).
- 2026-12-14: grammar fact-check: all 164 entries checked against KBBI, standard Javanese spelling, their lessons and § 7; `docs/curriculum/GRAMMAR-REVIEW.md` is the level-by-level approval list (2 fixes, 7 medium, 6 decisions for Mohamed). Nothing approved or verified.
- 2026-12-14: Javanese Arabic-script pronunciation (critique 2026-12-01 #7): a 1,000-lemma list `content/pron/jv.tsv` built by `kabar-tools pron jv` (glosses + lessons, by frequency; overrides, Javanese Wikipedia's é/è when the dump is there, rules), looked up after the overrides and before the rules; ɔ is «ـَوٰ» and o «ـَوْ», with o→ɔ rules (closed syllable, before i/u, before a lax final) and ~65 new `jv` overrides; new guide row (§ 7 rule 12). All unverified.
- 2026-12-14: Javanese dialect check is strict on grammar entries, speech levels and gloss examples too: 760 gloss rows rewritten into Jogja/Madiun forms (nang → neng, gak → ora, teko → teka / saka, rek → cah, Suroboyo scenes moved to Jogja or Madiun), 89 recognition glosses and 12 contrast grammar entries allowed per form (`{ forms, why }` entries, new in `dialect.rs`), speech levels drop ape / bae / sepurane, the unggah-ungguh game's sepurane choice is ngapura; 15 lesson dialogues brought under the reading-coverage limit by rewording (0 over).
- 2026-12-14: Javanese unit j4.u07 «Omongan Madiun» (Mohamed 2026-12-02): Madiun everyday ngoko (nang, teko, sek, nemen, ae, panggah, lagek, jingklong) taught to say with Madiun friends, and when to switch back to Jogja speech or krama; 12 lessons, grammar `jv.dialect.madiun-ngoko`, 32 new glosses (batch 39) and Madiun notes on six old ones, `radio.j4.u07`, Sinetron `e108`, four j4.test items, guard `allow:` entries, a brem souvenir card. All draft and unverified; j5.u07 (madya) is still open.
- 2026-12-14: Kabar Radio BIPA 3–5 episodes are longer (Mohamed 2026-12-02: radio length growing by level): each of the 30 got a second scene on its unit's topic and culture, more intro and word-spotlight lines, notes for new words and `minutes` to match (median 277/285/261 → 470/523/608 words; BIPA 2 is 431). Unverified; audio is TTS from the text and offline packs hold lessons only, so nothing to regenerate.
- 2026-12-14: Radio BIPA 6 and 7 are longer (radio length by level): every episode gains a discussion segment (opinion, implied meaning, formal vs casual register, Egyptian links) plus intro, spotlight, recap and outro lines, all with ar_eg/ar/en and notes; lint medians BIPA 6 282 → 677 words (7 min), BIPA 7 288 → 754 (now 8 min, the cap). New facts are listed per file in `review.notes`; all stays draft/unverified. Radio audio is TTS at play time, so no pack or audio rebuild.
- 2026-12-14: fewer words used before the lesson that teaches them: 578 changed lines in 143 BIPA 3–7 lessons swap an untaught word for a taught one (translations, meanings and explanations follow); lint's early words fall from 93/147/210 to 74/104/91 at BIPA 3/4/5, no level rises, and the demand ratchet holds.
- 2026-12-14: first `reading` / `writing` / `speaking_prompt` content: 33 draft exercises appended to BIPA 4, BIPA 5 and J5 practice lessons (§ 9 Open work lists where and what is still missing); `kabar-tools coverage` now measures reading texts too.
- 2026-12-14: longer listening at BIPA 5–7: every lesson `listen` item is a short monologue or exchange on the lesson topic (means 39.7 / 43.2 / 48.4 words, were 17.5 / 22.6 / 28.2), bounded by the 7-minute cap; the 15 level-test listen items became 37–61-word passages with a "which sentence was said, word for word" question and an `explain`; `content/demand-limits.tsv` column 4 raised to the new means; curriculum `minutes` follow the new estimates; packs rebuilt (TTS text +59k chars, still a 3-month first run). All new text stays unverified.
- 2026-12-14: the Mac nightly of 2026-12-13 failed on a timing test, not a bug: `store::contention`'s UI write gave up after 2.3 s on a loaded hosted runner (budget 750 ms) against a 2.25 s bound; the bound is now the sync thread's 5 s, which is what the test proves. `kabar-tools explains`'s own test ran the CLI with `--warn` on real stdout, so every CI run carried a false "bipa3: 1 of 2 closed items" warning; it runs without `--warn` now. serde 1.0.229 was yanked: Cargo.lock moves to 1.0.230 (`cargo audit` otherwise clean: warnings only).
- 2026-12-14: Release pages look like RustDesk's (Mohamed): the shared study-libs `release-page` action writes a download table (columns Android, macOS, web; row ARM64), first-time steps and the changelog, and names the files `<App>-<version>-android-arm64.apk` and `<App>-<version>-macos-arm64.zip` (`scripts/release-notes.sh` is gone). A dry run now builds the page into the run's summary, unsigned, and publishes nothing. The update feeds keep their file names.
- 2026-12-15: the nine curriculum PRs (#804–#812) merged together; five BIPA 5 lessons (u01.l11, u04.l09, u06.l11, u07.l10, u09.l10) went over the 7-minute cap once longer listening met the new reading/speaking items, so their `listen`/dictation texts lost a sentence (restorable if the cap rises); BIPA 5's listening floor in `content/demand-limits.tsv` is 39.0 (was 39.7).
- 2026-12-15: BIPA 5–7 lessons may run to 8 minutes (Mohamed's choice; `pacing::max_lesson_seconds`, 7 minutes everywhere else): the five BIPA 5 lessons trimmed at the merge got their sentences back, and every BIPA 5–7 `listen` text grew on its topic (means 39.7 / 43.2 / 48.4 → 48.6 / 61.8 / 78.2 words; `meaning` translations follow, questions and options unchanged); `content/demand-limits.tsv` column 4 raised to the new means; curriculum `minutes` follow the estimates; packs rebuilt (TTS text now ~866k chars, so a first full run takes 4 months at the default budget, was 3). All new text stays unverified.
- 2026-12-15: six everyday words get taught as words at BIPA 3–4 (Mohamed's choice): Islam, agama (bipa3.u01.l08), hewan (bipa3.u02.l09), berubah (bipa3.u09.l06, dropped from bipa5.u09.l09's new_words, so that lesson's berubah card is no longer added; the word is reviewed from BIPA 3), sosial (bipa4.u02.l02), ekonomi (bipa4.u06.l04); each comes back in three of its lesson's exercises; two exercises added (bipa3.u01.l08 e10, bipa4.u02.l02 e09); packs rebuilt. All unverified.
- 2026-12-15: stale episode downloads: `episodes/<id>.json` now saves a fingerprint of the episode's lines with the starts, and `AudioCache::track(id, reqs)` treats a track made from other lines (reworded, added, revoiced) as not downloaded, so the list drops its mark and the player offers the download again instead of playing out of step. Tracks saved before this (a bare list of starts) stay valid while their line count matches.
- 2026-12-12: the WebView renderer tests resolve Gradle plugins and test libraries from Google's mirror of Maven Central first: Maven Central answered 429 (Too Many Requests) and failed the run on main.
- 2026-12-12: the new `Alert if main breaks` job failed on every main run: the shared action's description held an expression, which GitHub evaluates. Fixed in study-libs #72 and re-pinned; its test now refuses an expression outside `runs`.
- 2026-12-12: tidy Actions: `alerts.yml` and `main-clock.yml` are gone; each watched workflow ends with an `Alert if main breaks` job (study-libs #71), so about half the runs in the Actions list disappear. Actions moved to Node 24 versions, every job has a clear name, and content advisories go in the job summary (`scripts/ci-advisory.sh`) instead of warning annotations.
- 2026-12-15: Mohamed's calls on the open review points: `coverage` fails CI on a new item over its limit (`--check`); insyaallah is one word in lessons and the curriculum; `bukan … melainkan` before a verb, a softer `mengingati` line and the `-ana` command (Surabaya aside dropped) are in the grammar; the j1.u05.l04 card is `adhem` (and the `words:` lists and two J5 sentences that wrote `adem`; j5.u03.l07 no longer re-teaches it); the Javanese ɔ mark «ـَوٰ» is approved; *Astanipun Simbah sakit* stays; Madiun forms stay unverified until a Madiun speaker checks them.
- 2026-12-07: Stats has «وقت المذاكرة», the shared study time dashboard (Mohamed; study-libs #68, `stats/time.rs`): time per day, week and month against the one before, minutes per day with the goal line, time per level and unit, hours, weekdays and feedback lines; the streak is the Pelita.
- 2026-12-07: the Android preview APK runs by hand only (Mohamed: releases carry every change now): its cron is gone and `main-clock.yml` no longer starts it (the clock now times itself from the last coverage run and starts coverage and Settings browser). `release.yml` saves the `android-preview` Rust cache itself, since the preview no longer warms it.
- 2026-12-07: a quiet study timer in the lesson's top bar (Mohamed; shared `study_ui::StudyTimer`, study-libs #66; `lesson/timer.rs`): a ring fills toward Kak Nur's daily plan minutes (`DailyPlan::size`), with today's minutes (the activity log's `history::day` seconds plus this lesson's active time) and what is left; `.lp-top` is the `study-bar` container, so a narrow bar puts the minutes inside the ring. A press opens a popover card with «اخفي العدّاد» (synced setting `study_timer_hidden`). The page script counts only visible, focused time with input in the last 3 minutes. Not on placement tests («ومفيش عدّاد»).
- 2026-12-07: the timer card shows today's time as a live stopwatch (seconds, growing to minutes and hours; ticks only while the card is open) and this lesson, goal and what is left as coloured capsules (study-libs #67; new text `TimerText::Clock`).
- 2026-12-07: new lessons reach stable, beta and alpha without a release (`content-feed.yml`, study-libs #64/#65, `update manifest --lines`, build-numbered carried files, `content changes`); Settings › Updates shows the content download's size and progress, and the content row opens «الجديد في الدروس» (Mohamed, with Batna #1561).
- 2026-12-03: the web build's lessons left the wasm (23.5 MiB, 94% of Cloudflare's 25 MiB file limit): on wasm32 `build.rs` writes them to `content.bundle`, shipped as `pack/0`, `pack/1`, ... and handed to `embedded::use_bundle` at boot (docs/WEB.md § Size).
- 2026-12-03: nothing fails unseen: `alerts.yml` opens a "<workflow> failed on main" issue when CI on main, a deploy or a scheduled check fails (closed by the next green run), and `scripts/web/build.sh` fails before deploying when any web file passes 24 MiB, warning from 20 MiB (study-libs #63 `failure-alert`, `check-assets.py`).
- 2026-12-02. A channel pick in Settings › Updates shows at once and stops the old channel's content download instead of waiting minutes for it (Mohamed, with Batna #1553 and Steps #909).
- 2026-12-02. Curriculum fix round from the 2026-12-01 critique across all levels (§ 9), with options shuffled from the first showing, new reading/writing/speaking kinds and the new pron rule.
- 2026-12-02: critique fix (code): choice options shuffled from the first showing in lessons and level tests; `kabar-tools lint` (CI step "Level progression lint"); new exercise kinds `reading`, `writing`, `speaking_prompt` (§ 7 rules 12–13); dialect scan extended to grammar, speech levels and glosses (advisory); `freq jv` folds é/è/ê.

- 2026-12-02: Arabic-script pronunciation (critique 2026-12-01 #4, Mohamed «غيّرها»): ŋ is «نْغ» and ŋg «نْج» (dengan ≠ tanggal), p is «پ», the weak e's syllable is faded (`PronRun`, `.pron-weak`); Javanese closed-final e is è except -aken and listed ə words; `id`/`jv` overrides fix Indonesia, Mesir, months, loanwords, ewu, esuk, enak, tempe (§ 7 rule 12).
- 2026-12-01: the GitHub Actions in `.github/` are pinned to full commit SHAs (tag in a comment), checkouts that need no git credentials set `persist-credentials: false`, and wrangler is pinned to 4.169.1 (SonarQube Cloud and zizmor findings, Batna #1544). Bump a pin by replacing the SHA and its comment together.
- 2026-12-01: Today's lesson button reopens the lesson left part-way on any device (Lanjut's synced position); a lesson's place goes up at once and as the app goes to the back (§ 2 Last place across devices, study-libs #56).
- 2026-12-01: the code is now under the MIT License (`LICENSE`, Cargo `license = "MIT"`, Mohamed); third-party files and any book material keep their own licences (`ATTRIBUTION.md`).
- 2026-12-01: the «تركيز» button shows only its icon on every width (study-libs #55, Mohamed); its label stays the accessible name and tooltip.
- 2026-11-30: Dependency advisories went red on RUSTSEC-2026-0620 (`curve25519-dalek` 4.1.3): `ed25519-dalek` 3 brings 5.1.0, with study-libs `update-verify` on the same version; the Settings browser run uses the shared study-libs `apt-install` action instead of `scripts/ci-apt-install.sh`.
- 2026-11-30: Today adopted the shared lesson and review start cards (study-libs #53).
- 2026-11-29: focus mode on every platform and width from the shared library (study-libs #50): the «تركيز» button now also shows in lessons and tests and on phones; on, it hides the sidebar, rail, top bar and the lesson notes pane, and on Android the status and navigation bars.
- 2026-11-29: «ارجع للي كنت فيه»: a link out of a text in the Reader (a word's Teach Kabar or its waiting draft, a grammar point's «افتح الدرس») leaves a way back; the screen it opens shows a bar at the top that returns to the text (still open in `ReaderState`), and it hides once he is back in the Reader by any way; × lets it go. Shared order and bar with Batna and Steps (`study_shell::ReturnTrail`, `study_ui::ReturnBar`, study-libs #49); Kabar's spots and strings are in `crates/app/src/returns.rs`. Test: `returns::tests`.
- 2026-11-29: copying selected text gives plain text everywhere (`study_shell::plain_copy_script`, study-libs #48): a `copy` handler writes only `text/plain` (the WebView's styled HTML pasted as a picture in some Mac apps); the desktop right-click menu (with Copy) is back, shown only over a selection or a text field, and the Reader keeps its own Save menu; Android no longer cancels `contextmenu`, so a long press can select text. Test: `node --test crates/app/tests/plain-copy.test.cjs`.
- 2026-11-29: v2026.11.25 crashed (native + Java, in front) on Google sign-in from Welcome after the manual reinstall the new signing key required: the installer had opened Kabar, so "Back to Kabar" put a second MainActivity in the same process. Fixed with `singleTop` + `KabarFront`; diagnostics now keep the last Java crash and Rust panic. Batna has the same SignInReturn code.
- 2026-11-26: Release gained a "Dry run" option (off by default), matching Steps; the three apps share one release flow.
- 2026-11-26: Today puts the hero (the one next step) above the lesson-plan card, the plan's lessons-left count agrees with its noun (`coach/agenda.rs` `lessons_left`), and the theme sets study-ui's role tokens `--ui-brand` (primary green) and `--ui-ok`, so shared calendar ink never uses the pale `--accent` container.
- 2026-11-26. Calendar and agenda unit headings open that exact unit on its own route. Lesson titles open their players.

- 2026-11-26: restored the full-month calendar at every viewport width. The approved grouped design is recorded below.

- 2026-11-26: the README reads the beta feed, and open browser sessions check for new builds through study-shell.

- 2026-11-26. Updated calendar navigation, workload labels and lesson rows.

- 2026-11-24. The shared agenda disclosure expands in place without launching a lesson or its exercise quiz.
- 2026-11-24. Shared lesson cards use compact mobile rows with local scrolling, stronger subject headings, and localized minute badges.
- 2026-11-24. Today groups assigned lessons by course in curriculum order, shows the next unfinished lesson, and folds extra lessons into each course card. The shared study-ui component presents compact mobile rows, theme-aware scrolling and subject headings, localized minute badges, and optional quizzes.

- 2026-11-24. Adopt the shared study calendar in Stats. The coach supplies the language curriculum, lesson completions, practice window and target level date.

- 2026-11-24. The lesson agenda shows the unfinished lesson count and time for the selected day in the chosen language. The plan date control uses the shared responsive layout.

- 2026-11-24. Use shared SQLite snapshot encoding and Mac bundle staging. Keep schema migrations, update policy and signing checks with the app.

- 2026-11-24. Pin the common Dioxus renderer, use shared settings search, and compute FSRS review intervals with the shared rounding rule. Keep local study clocks and serialized ratings.

- 2026-11-24. Use shared Worker SQL, settings navigation and the pinned Dioxus installer.

- 2026-11-24. Update the lockfile to `cookie` 0.18.3 and `url` 2.5.9 for RUSTSEC-2026-0594 and RUSTSEC-2026-0592.

- 2026-11-23. Adopt the reviewed study-libs infrastructure and protect the preceding beta wire shape in a regression test.

- **Shared UI primitives.** Cards, card actions and settings navigation rows use the pinned study-libs components. Feature classes and theme values come from the app.

- 2026-11-23: The update settings and offer sheet use the shared study-libs download-progress view. Update state, labels and theme stay with the app.

- 2026-11-23: Lesson scheduling uses the same pinned study-libs crate as the other apps. This app supplies eligible lessons, days and time budgets.

- 2026-11-23: Opening a learning step focuses it and centers short content within the reading pane. Larger activities start at the top. Touch, keyboard and mouse keep using the same player.

- 2026-11-23: Today assigns named lessons up to the target level and date across units, leaves the end of the schedule for review and lets a learner practice a lesson without completing it or overwriting their position.

- 2026-11-23. Compact dashboards wrap long labels, localize game names and counts, and show the review gesture that matches the device.

- 2026-11-23. Lesson slides place examples beside their explanation and exercises wrap choices into columns when the player has room after the notes pane. Annotated lesson words offer their gloss on mouse hover and still open the full entry on activation.
- 2026-11-23. The bridge game accepts the broadened meaning of mungkin. Radio and annotated lessons use contextual phrases and polite-address glosses, and Sinetron episode one uses its corrected Arabic title.

Newest first. One line per PR that changes behaviour, process or state.

- 2026-11-22: released `v2026.11.16` on alpha for Mac and Android, including readable keyboard numbers on selected lesson choices (#749).
- 2026-11-22: lesson choice keyboard numbers use the selected button’s foreground colour and outline.
- 2026-11-22: released `v2026.11.15` on alpha for Mac and Android, including the navigation fix to return to the Play hub from the Mac Go menu (⌘5, #747).
- 2026-11-22: the Mac Go → Play entry (⌘5) opens the Play hub, matching the sidebar after visiting a game.
- 2026-11-21: Accounts & sync (#715, #687): temporary ("This isn't my device") sessions keep the web DB out of IndexedDB and wipe local study tables on sign-out or next launch; switching accounts resets `last_seq` and holds the previous account's outbox; unknown-table remote ops are kept in `deferred_ops` and replayed after an update; `Hub::push` runs in one transaction; `load_devices`/`load_usage`/`set_push_token`/`RevokeDevice` refresh once on clock-skew 401s, `NotAllowed` on refresh surfaces `Problem::NotAllowed`, non-leading web tabs still send `/v1/auth/signout`, Google loopback sign-in runs non-blocking with Cancel, `/v1/devices`, `/v1/usage` and `/v1/vault` verify active devices, password tries decay after an hour and lock unknown usernames in memory, and `manage_login` stages/retires usernames recoverably.
- 2026-11-21: Kak Nur (#714 finding 1): a lesson opened from the next unit carries its original plan step through Lanjut and credits it on same-day completion. The credit is part of the synced lesson activity for the actual unit.
- 2026-11-20: Updates (#713): a failed feed check preserves Ready/Installing/NeedsPermission/Installed and `download_locked` reuses an already-verified build; full builds' content bundles wait for their APK before advancing `shown_build` or `last_run`; `set_channel` serializes under `job`, poisoned update locks recover, notification downloads ask `MeteredConfirm`, What's new deduplicates preview/release lines and preserves unseen baselines, and Arabic counts handle 0 and 100+.
- 2026-11-20: Reader (#712): digit-2 chat reduplications (`hati2`, `anak2`, `sama2`) expand to their base for glosses, status and pronunciation; AI sentence explanations isolate Latin runs in `<bdi>`; `use_translation` hashes segment layout and `ReaderState::load` keeps the open panel across screenshot restructuring; `reader_card` keys on the lemma, `add_to_review` and `save_phrase` run inside `Store::atomically`, and Reader store reads go through `persistence::read_or`.
- 2026-11-20: Lesson player & Review (#711): `position_after_resets` skips any Lanjut row whose lesson was completed at or after that stamp on another device; level and placement tests save events in one `Store::atomically` write with a «Save again» notice before logging coach practice; ↻ Try again waits until a `NeedsReview` self-check is answered, and `SavedResponse.practice` survives a reopen so practice self-checks never overwrite the first try; Card Wall `undo` runs `engine.undo()` before touching the seat or queue.
- 2026-11-20: Offline packs (#710): pack clips live in `<data>/packs/audio/` (one-time move of manifest keys from `<data>/audio/`, leaving the cloud-voice cache and Radio downloads untouched); installs, removals and orphan/`.part` sweeps serialize on a store lock with unique atomic temp files; downloads use 20 s stall timeouts, HTTP `Range` resume and a single index refresh when a tar was re-uploaded; `unit` ids and `https://` URLs are validated; Settings tells 404/newer-format/network apart and keeps `Downloaded` + `Remove` across failed updates and retired units; dialogue lines keep each speaker's voice on cloud fallback; web `files.json` stores sizes only with coalesced saves, and Library › Downloads explains web voices.
- 2026-11-20: CI: APK builds retry Maven (`scripts/android-bundle.sh`), and `dx` comes from the Actions cache on Linux and macOS (`.github/actions/dx`, adapted from Steps-app #837).
- 2026-11-19: Mohamed delegated the open content decisions («الباقي اختار الانسب والادق»); all of them are decided and applied, each PR listing every decision: lessons (#726: BIPA and Javanese, one spelling per Javanese word, mp.beda-bedha removed since Javanese beda is written with d, titles for 40 BIPA 7 dialogues), cast (#725: Pak Wiryo and Pak Sastro registered with portrait entries), Bridge (#724: 26 cards; lezat stays `same` per SPEC), grammar (#723: 119 points; cue notes name other common uses), Radio (#722: J2–J6), Sinetron (#721: e52–e94; «راهايو» and «مباك» spelled one way). All unverified.
- 2026-11-19: grading keeps words with their own grammar as written (`KEEP_IN_ANSWERS`: baca, lihat, tulis, tunggu, nikah; niki, niku), comparing word by word (`canonical_pair`, `same_answer`) for typed answers and chips; a one-word answer gets typo slack only at 6+ letters, so «susah» is no longer almost «sudah» (#720, #688 items 1–3).
- 2026-11-19: lesson keys move to `assets/lesson-keys.js` with Node tests: Enter checks or continues only from the answer's own controls (options, chips, tiles, pairs), the answer box, the primary button or nothing focused; every other button keeps its own Enter («احفظ تاني», Back, ↻, a play button, the summary's buttons), where Enter on them used to do Continue (#718, #711 item 3).
- 2026-11-19: a Reader translation line takes the voice's direction (`rtl` for ar-EG and ar, `ltr` for en) instead of `dir=auto`, so an Arabic line that starts with a Latin name no longer runs left to right (#717, #712 item 4).
- 2026-11-19: a fill-in chip that is the written answer's street/formal twin grades Wrong when the item offers both (the item asks which register); a lone twin still folds, so «udah» is right for «sudah» (#709, #711 item 1).
- 2026-11-19: the Reader's word card is keyed per word, so «Added to review» and 👍/👎 no longer carry over to the next word tapped (#716, #712 item 2).
- 2026-11-19: content review wave 4, the Arabic Bridge (#708): all 633 cards checked, 30 fixed (roots, sound rules, shift labels their own notes contradicted, meanings); bipa2.u01.l06's kuat now gives قوة like its card. All unverified.
- 2026-11-19: `ReadDoc::sentence_span` steps over «…» by its byte length, so a text or lesson with «…» no longer panics on open or on a word tap (#706, #712 item 1).
- 2026-11-19: content review wave 4, the grammar library (#707): 45 Indonesian and all 47 Javanese entries, about 240 fixes (MSA text that had dropped examples and lines, rules and comparisons); j3.u02.l11 and j3.u04.l11 say Lempuyangan, not Balapan. All unverified.
- 2026-11-19: a reset observes the newest stamp of any device before writing its marker (§ 2 Start over), so «ابدأ من الأول» also drops answers from a device whose clock runs ahead (#705, #687 item 3).
- 2026-11-19: the Listen download test waits up to 2 s for the joined download; the Mac nightly failed on a slow runner (#704, #702).
- 2026-11-19: Kabar Cloud's TTS proxy checks that the device is active before its cache, so a revoked device hears no cached audio either, as `ai_proxy` already did (#703, #687).
- 2026-11-19: content review wave 4, Javanese radio J2–J6 (#701): about 90 fixes (krama inggil used for oneself, mixed speech levels, notes) and one J1 u05 line. All unverified.
- 2026-11-19: the Bridge deck's 🎲 button opens the Detective; kak's first gloss («older sibling (addressing)») fits a sister too (#700, #689).
- 2026-11-19: content review wave 4, Sinetron e52–e61, e67–e72, e82–e94 (#698): 63 fixes (words missing from translations, Arabic agreement, names and facts, Javanese speech levels); every question key was already right. All unverified.
- 2026-11-19: a Today lesson step shows the lesson's own minutes, as the Journey does (`coach::today::step_minutes`); quick and comeback plans and done steps keep the plan's slot (#699, #682).
- 2026-11-19: content review wave 3 (#697): #692's J5 u01–u03 fixes, radio BIPA 1–2 and 6–7, Sinetron e62–e66 and e95–e107; runs cut short are listed in the PR. All unverified.
- 2026-11-19: a Reader sentence seeded into Teach Kabar makes the request personal, so it never reaches gemini_free or the shared cache; with no engine left the message says try again, not "quota used up" (#696).
- 2026-11-19: Kak Nur's Today line names the first open non-review step; on phones the quick-minute review card comes first in the page order, not just on screen (the CSS `order` rule is gone) (#695, #682).
- 2026-11-19: a lesson retry always moves the right option; typed answers fold decomposed accents and the ‘ ʼ apostrophes, and «anak anak» / «anak2» is Almost for anak-anak (#694, #688 items 4–5).
- 2026-11-19: sync rewinds the client to the store's `last_seq` when storing incoming ops fails (`SyncClient::rewind`), so the hub sends them again instead of the device skipping them; a content bundle's stylesheets apply only when `ui_build` is the running build (`update::content::look_fits`) (#690). The review's other sync, server and grading risks are #687 and #688; web games-screen issues #689.
- 2026-11-19: content review wave 2, stories, radio, tests, chat (#691): Sinetron keys e01–e49 and e73–e81, radio BIPA 3–6 and J1 notes, every level and placement test key, J3 test title (Jogja), J5 t30 two answers, Serat Wedhatama, persona speech levels. Not reached (timeouts) and J5 u01–u03 findings not applied: #692.
- 2026-11-19: content review wave 2, Javanese J1–J6 lessons (#686): open FILL blanks written out, BUILD alternatives, krama/ngoko per speech-levels.jsonl (kangge, tamu, lami, pripun), casual Jogja lines say kuwi, aksara explains match their slides.
- 2026-11-19: content review wave 2, BIPA 1–4 (#685): full pass over BIPA 2–4 and BIPA 1's text; build prompts with «ده» now say near or far where the tiles hold both ini and itu (a scan finds no other such item in BIPA 1–7).
- 2026-11-19: content review wave 2, BIPA 5–7 slides, dialogues and word lists (#684): the false «kasih = beri» street pair left 11 slides, MATCH meanings that collided, history and arithmetic facts.
- 2026-11-19: content review of BIPA 7 (#670): distractor tiles and options that also made correct answers (sakral, alkisah, moksa, pemulihan ekonomi…), 11 BUILD word orders, 12 explains that named options by position, story and history facts made to agree with their slides (the eggs of u03.l03, direct elections from 2004), an all-Arabic option set moved to Indonesian. Demand line updated. All unverified.
- 2026-11-19: content review of BIPA 5 (#668): a distractor the street-form map graded correct (ngelamar → melamar, u01.l01 e04), distractors and open blanks with two right answers, 12 BUILD word orders, explains that named options by position (wrong after a retry reshuffles them), «سوتو بنجر», a feddan called a hectare. lembab/lembap left for Mohamed. All unverified.
- 2026-11-19: content review of BIPA 6 (#669): 38 items fixed: an audio whose «Dia» had no referent (u06.l01), the bunga bangkai/Rafflesia mix-up (u08.l03), distractors or open blanks with two right answers, 13 BUILD word orders, stale or wrong explains. haru/terharu as the taught word left for Mohamed. All unverified.
- 2026-11-19: content review of BIPA 1–4 (#667): 29 items no longer grade a right answer wrong or explain it wrongly (satu juta, kado, distractors that also fit replaced, blank meanings written out, 7 BUILD word orders added, garbled explains rewritten). Two BUILD items whose correct sentence leaves an answer tile unused (punya, yang) need a rule decision; left for Mohamed. All unverified.
- 2026-11-19: content review of Javanese (#671): two J3 krama listening keys pointed at the wrong option (an unquoted comma in #660's options split «Inggih, kepareng» in two); 20 more J1–J4 items no longer grade a right answer wrong (meanings written out, distractors that also fit replaced, word orders added). adem/adhem and beda/bedha spellings left for Mohamed. All unverified.
- 2026-11-19: time pickers label each select with its half («مواعيد المذاكرة: الساعة» / «…: الدقايق», `CoachMsg::TimeHour`/`TimeMinute`), and the onboarding's «Basa Jawa» is `lang="jv"` (#674).
- 2026-11-19: the short meaning under a word (`annotated::short`) drops a leading bracketed note and keeps a slash between single words of a phrase («ابن/بنت عم», "his/her father"); about 370 of the 13,000 glosses read differently, none broken (#665).
- 2026-11-19: slide text gives each run of `latin_runs` between bracket groups to `pron_units` together (`reading.rs` `chunks`), so a quoted phrase takes its closing quote before its pronunciation («selamat jalan» 🔊 …); before, the closer stayed in the next run, the pronunciation sat inside the quotes and Chromium drew the closing quote backwards (#664).
- 2026-11-19: the web build gets the preview version and build number (`web-deploy.yml` runs `scripts/version.sh preview` on a full checkout), so Settings › About on the web says e.g. «2026.11.13 · بناء 906» instead of the never-released placeholder 2026.11.0 (#666).
- 2026-11-19: 27 compound translations in BIPA 5–6 had their English accepted answers split at every comma (unquoted YAML flow lists), so half a translation graded Correct and the full one went to review; the answers are quoted again and the content check now fails an English `answers_meaning` answer that starts in lower case (#663).
- 2026-11-16: `kabar-tools demand --check` holds the longest-option share inside a band around chance (25–40%) or no further from it than the value recorded in `content/demand-limits.tsv`, instead of under a ceiling that only went down (#661): BIPA 5 listening is recorded at 7.1%, where the longest option is wrong 93% of the time, and the old rule forbade moving back toward chance. No content changed.
- 2026-11-16: #655 content: wrong options in listen and multiple-choice items rewritten to the answer's length and shape at BIPA 2–7 and J1–J6 (built from details in the audio or lesson that answer a different question; `explain:` updated where it named old options); `content/demand-limits.tsv` longest-option columns tightened to the new values; packs rebuilt.
- 2026-11-16: Updates: a channel with no feed (404, beta and stable today) is "nothing published here yet", not a network failure; picking one is refused with a note, and a device already on one gets one tap back to alpha (#656).
- 2026-11-16: `kabar-tools demand` measures, for every BIPA and J level, how often the longest option is the answer in listen and multiple-choice items (ties split evenly), and `--longest <level>` lists those items; `content/demand-limits.tsv` gains two ratchet columns at today's values, `-` for no limit (#655). Content rule 10 in `scripts/curriculum/README.md`: every option has the same shape and length.
- 2026-11-15: Settings browser check waits (up to 3 s, per frame) for the expected text scale before measuring. Under CPU load Chromium sometimes returned the root font size from before the text-size rule applied (16px for «أكبر»), so 2026-11-15 runs failed on a random case; the app itself was fine (the same page read 20px a frame later). Locally under 3× load: 8 of 18 runs failed before, 0 of 12 after.
- 2026-11-15: Settings › Account «زامن دلوقتي» forces a sync now; the sync backoff caps at 1 minute (was 5) and the network coming back retries at once (§ 2).
- 2026-11-15: What's new gets a digest line per release (changes, levels, the busiest level), a box of lessons you had finished that the release changed (each opens), and changelog search with level and kind filters across every kept build (same design as Batna #1346).
- 2026-11-15: «ابدأ من الأول» per level or the whole course (ported from Batna #1341): one synced `reset.*` setting whose row HLC is the cutoff for answers, finished lessons and Lanjut; nothing deleted, undo removes it; backup first.
- 2026-11-15: What's new groups a release by level (same design as Batna #1340): `changes/*.yaml` lines take an optional `scope` (level or app area) and `open` (lesson, unit or screen), carried in the feed; the sheet shows the app, then one row per level with counts, and a line opens its lesson (closing it brings the sheet back), unit or screen. A one-off pass scoped 213 of 230 existing lines; old feed lines get theirs by their Arabic text when a manifest is built.
- 2026-11-15: update screens at Batna's level (Batna #1337, #1338, #1339): download tap no longer dropped while the content bundle downloads; shared `update::stage` for Settings/banner/sheet with failures and the permission button in the sheet; step views, size on the button, mobile-data confirm with wait-for-Wi-Fi.
- 2026-11-15: dependency advisories green: `rsa` 0.9 → 0.10 + `sha2` 0.11 (`crates/server`, RUSTSEC-2023-0071; `pkcs1v15` feature now opt-in, keys decode with `BoxedUint`, FCM signing uses `PrivateKey`), `quick-xml` 0.38 → 0.41 (`crates/tools`, RUSTSEC-2026-0194/0195), `rustix` 1.1.6. The 6 remaining audit lines are warnings with no upstream fix or GTK-only.
- 2026-11-13: review #633 (BIPA 5 u06–u10): 63 lessons get Indonesian comprehension options with Arabic `explain:`, 2–3 sentence listening texts and one compound translate/dictation each; with u01–u05 (#642) the BIPA 5 line in `content/demand-limits.tsv` is now 0.0 / 1.2 / 17.5.
- 2026-11-13: review #633 (BIPA 7 u06–u10): comprehension options in Indonesian with the Arabic in `explain`, listening texts grown to a short paragraph (~25–35 words), one multi-clause item per lesson; with both BIPA 7 halves in, `bipa7` line in `content/demand-limits.tsv` tightened to 0.0 / 1.5 / 28.1. All items stay unverified.
- 2026-11-13: review #633 (BIPA 7 u01–u05): 70 lessons get Indonesian comprehension/listen options with Arabic `explain:` (etymology and Arabic-culture items keep Arabic), listening texts grow to a short paragraph (~25 words), one compound translate/dictation/speaking item per lesson; `demand-limits.tsv` bipa7 tightened to 50.4 / 23.4 / 17.9.
- 2026-11-13: review #633 (BIPA 6 u01–u05): listen and comprehension choices in Indonesian with the Arabic in `explain:` (etymology items keep Arabic options), listening texts of 3 sentences, one multi-clause translate/dictation per lesson; BIPA 6 limit now 50% / 19.1% / 15.6 words.
- 2026-11-13: review #633 (BIPA 5 u01–u05): comprehension options in Indonesian with the Arabic in `explain`, longer listening texts, one multi-clause item per lesson; `bipa5` line in `content/demand-limits.tsv` tightened to 47.5 / 15.0 / 12.5. All items stay unverified.
- 2026-11-13: review #635: J3 krama lines use `legi` for a sweet taste (`j3.u02.l03`, `j3.u05.l08`), not Indonesian manis.
- 2026-11-13: #633 batch BIPA 6 u06–u10: 108 listen/choice items now have Indonesian options with Arabic `explain:`, listening texts 3–4 sentences, one compound item per lesson; `content/demand-limits.tsv` bipa6 tightened to 0.0 / 2.0 / 22.5 (whole level, after u01–u05).
- 2026-11-13: review #633 (part 1, tooling): `kabar-tools demand` reports task demand per BIPA level and CI fails a level worse than `content/demand-limits.tsv`; long listening/dictation texts count in the 7-minute estimate; README shows BIPA 5–7 CEFR as "(aim)". Content batches follow: half a level per PR (Mohamed approved the plan 2026-11-13).
- 2026-11-13: review #636: `curriculum/README.md` rewritten from `javanese.yaml` (Jogja/Madiun route, no stale counts); the Javanese dialect check now fails CI, with every current deliberate use in the guard's `allow:` list (§ 4, § 7).
- 2026-11-13: review #634: the «ra (Jogja)» slide in `j1.u05.l01` is tagged `jv.negation.ora-dudu`; `jv.dialect.arek` moves to `j1.u05.l06` as a hear-only slide + one closed item (guard `allow:` entry, `gak` in `jv.core-exclude.tsv`) (§ 7).
- 2026-11-11: Mac desk tools ported from Batna (`crates/app/src/desk/`, `assets/desk.css`): ⌘K / Ctrl+K quick search over screens, Settings sections, games and every lesson of both routes (also Go › Quick Search… in the Mac menu, a sidebar row and a phone top-bar button); drag-to-resize sidebar and Reader word panel for mouse pointers (`pref.nav_width`, `pref.panel_width`, tenths of a rem, device-only); review-session focus mode on tablet and Mac (`pref.study_focus`, `data-study-focus`). Lessons already cover the sidebar, so they need no toggle.
- 2026-11-11: Settings browser runs point apt at the first Ubuntu mirror that resolves (`scripts/ci-apt-install.sh`, from Batna #798) after ubuntu.com DNS failures broke `playwright install --with-deps`.
- 2026-11-11: engineering audit F19 (rest): Stats and Journal read past moments with the offset in force then, so a summer review keeps its day and hour (§ 2).
- 2026-11-11: engineering audit F23/F24: journey test, native QA matrix, weekly cargo audit, shared `docs/INFRA_PARITY.md` (§ 4, § 8).
- 2026-11-11: engineering audit F16: UI writes wait at most 750 ms for the sync lock (was 5 s) and take it up front (§ 2).
- 2026-11-11: engineering audit F19: study days read each answer with the time zone offset in force then, so DST changes don't move past answers (§ 2).
- 2026-11-11: engineering audit F25: a lesson's content check is bound to a content fingerprint; a lesson changed since asks to be checked again (§ 2).
- 2026-11-11: engineering audit F12: sync ops the hub refuses (or the device can't read) are held with their reason, shown in Settings › Account with send-again / let-go (§ 2).
- 2026-11-11: engineering audit F09/F10: a lesson's finish is one transaction with a retry; failed reads are announced above every screen with «اقرأ تاني» (§ 2).
- 2026-11-11: engineering audit F14/F18/F21: export is one snapshot, bundle decode and every inflate are bounded, Cloud quotas are reserved atomically (§ 2).
- 2026-11-09: a release with no new `changes/` lines says «تصليحات صغيرة وتنضيف.» on its page instead of repeating the previous release's lines (the release page reads the feed's newest history entry only when it is this version's).
- 2026-11-09: the GitHub release page is written in Egyptian Arabic only; a `changes/` line without Arabic text is left out (Mohamed).
- 2026-11-09: handoff and README reviewed against main: release `v2026.11.1`, Kabar Cloud deployed, open PRs, contents line.
- 2026-11-08: `v2026.11.1` released (first calendar version), the same day as Batna's.
- 2026-11-08: rebrand K2 (Mohamed's pick from the proposals): the launcher icon is now a drawn kawung (four cream petals and a soga seed on batik indigo `#23305e`), replacing the painted rice-terrace bubble. Sources `assets/src/icon/svg/*.svg` → `scripts/assets/render_icon_svgs.py` → PNG masters → `export_icons.py`. The same mark sits beside "Kabar" (with «خبر» under it) in the sidebar and phone top bar (`crates/app/src/brand.rs`, petals in `--indigo`; a test keeps it equal to the icon).
- 2026-11-08: release numbering switched to calendar versions (`2026.11.N`) and one build counter (commits on main) for previews and releases, on Mohamed's ask; `scripts/version.sh`, versionCode 20000000 + build, channel picked in the Release workflow, cleaner release page (what's new, uniform file names, SHA256SUMS), no bump PR (`docs/RELEASE.md` §3).
- 2026-11-06: 1.0.0-alpha.3 released on Mohamed's ask, so the Mac app (alpha feed only; previews carry no Mac build) gets the lock/unlock and update-check fixes.
- 2026-11-06: Android screen froze after lock/unlock (seen in Batna, same code here): Dioxus's edit socket patched in `vendor/` (edits resent until acknowledged); update check shows the app result before the content bundle downloads, requests time out after 20 s of no progress.
- 2026-11-05: Mac nightly green again (#611): update tests expect the Mac's own button and install message; menu test skipped on macOS (muda needs the main thread).
- 2026-11-05: feature strings moved out of the shared `Msg` into `<feature>/msg.rs` (i18n `Text` trait); `main.rs` split into `screen.rs`, `app_hooks.rs`, `shell.rs`; AGENTS.md § Small files; `check-file-sizes.sh` warns in CI.
- 2026-11-05: project folder and memory notes archived in the private repo `MohamedRef/Batna-sources` (§ 1).
- 2026-11-05: handoff docs added (`AGENTS.md`, this file, curriculum toolkit in `scripts/curriculum/`).
- 2026-11-04: 1.0.0-alpha.2 released (#607); final critic pass closed.

### Release signing change, 2026-11-28

The first build using the new Android certificate and update verification key requires a manual installation. Export the existing Android data before uninstalling. The macOS bundle uses a new per-app self-signed certificate with the same common name. Verify the new fingerprints before installing.

- Android release certificate SHA-256: `4a871cca0e018fbe39abc7d5dcdf77e136f8549ac844362bf36b1ec5445b0e4f`
- macOS signing certificate SHA-256: `460e3759080559843b8568254526f9ebbb6a501611accd5a8c0c465e1fd6af8e`
