# Kabar

> *Apa kabar?* — from خبر to **kabar**.

Kabar is a personal Indonesian + Javanese learning app written in Rust, for one
learner: an Egyptian Arabic native who reads English. Explanations come in
Egyptian Arabic, Modern Standard Arabic and English, and every lesson leans on
the Arabic words Indonesian already borrowed.

| | |
|---|---|
| **Use** | Personal only. Never published to a store. |
| **Release** | [![Current beta](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fgithub.com%2FMohamedRef%2FKabar-app%2Freleases%2Fdownload%2Fupdate-beta%2Fupdate.json&query=%24.version&label=beta)](https://github.com/MohamedRef/Kabar-app/releases/tag/update-beta) · [Android and Mac downloads](https://github.com/MohamedRef/Kabar-app/releases/tag/update-beta) · [Release guide](docs/RELEASE.md) |
| **Cost to run** | $0/month (free tiers only; see [docs/RESEARCH.md](docs/RESEARCH.md)). |
| **Devices** | MacBook Air M2, Galaxy S24 Ultra, Galaxy Tab S11. Layout follows window width, not device. |
| **Content status** | All written content is a draft until the learner approves it. A lesson counts as approved once it is passed with 80% or more. |

## What it does, per platform

| Feature | Mac | S24 Ultra (phone) | Tab S11 (tablet) |
|---|---|---|---|
| Journey Map (Jakarta → Raja Ampat, Yogyakarta ↔ Madiun), Lesson Player, Lanjut handoff | ✓ zoom out to the whole journey | ✓ vertical route | ✓ full map, pinch and pan, zoom out to the whole journey |
| Placement test, level tests ("Take a flight"), monthly level check | ✓ | ✓ | ✓ |
| Review (FSRS): classic cards, 1-minute bursts, typed answers | ✓ | ✓ | ✓ |
| Stats: skill radar, pace and forecast | ✓ | ✓ | ✓ |
| Kak Nur coach: onboarding, daily plan, recap, weekly report | ✓ + notifications (bundled app, opt-in) | ✓ + local reminders, or pushed by Kabar Cloud with Firebase | ✓ + local reminders (opt-in) |
| Reader with word popovers, Arabic Bridge, speech levels, Arabic-script pronunciation | ✓ | ✓ | ✓ |
| Reader library (texts, saved words, downloads) and Arabic Bridge list | ✓ | ✓ | ✓ |
| Reader reading settings (size, spacing, line width) and focus mode | ✓ + focus | ✓ one-line bar | ✓ + focus |
| Quick search (⌘K / Ctrl+K or the search button): any lesson, screen, game or Settings section, offline | ✓ ⌘K, Go › Quick Search | ✓ search button in the top bar | ✓ |
| Drag to resize the sidebar and the Reader's word panel (kept per device) | ✓ | — | — |
| Focus mode for review sessions (hides the sidebar) | ✓ | — (a session already has the whole screen) | ✓ |
| Screenshot Decoder | ✓ Apple Vision OCR | ✓ ML Kit OCR | ✓ ML Kit OCR |
| Share-to-Kabar (text, selection, screenshots) | — | ✓ | ✓ |
| Pen pointing in the Reader: hover to peek, tap, lasso a phrase, highlight | — | ✓ S Pen | ✓ S Pen |
| Teach Kabar: teach it a word, approve it, see it everywhere | ✓ | ✓ | ✓ |
| Play: Arabic Bridge games, Kabar Pagi, Rupiah Reader, Pasar!, Unggah-Ungguh, Minimal Pairs | ✓ | ✓ | ✓ |
| Watch & listen: Sinetron, Kabar Radio, offline download, background playback | ✓ | ✓ background audio | ✓ background audio |
| Persona chats: a chat partner for every level (10 personas) | ✓ | ✓ | ✓ |
| Studio: AI mind maps, Study Desk panes | ✓ | — | ✓ |
| Themes: Paper, Merapi, True black (AMOLED), Malam, Batik, Sawah, and two System themes that follow night mode | ✓ | ✓ status and navigation bars match the theme | ✓ status and navigation bars match the theme |
| Lesson sounds (pick them in Settings) and a light vibration | ✓ sounds | ✓ vibration follows the phone's touch setting | ✓ vibration follows the tablet's touch setting |
| Offline packs (audio per unit) | ✓ | ✓ | ✓ |
| Sync through Kabar Cloud, Google or username + password sign-in, Devices screen | ✓ | ✓ | ✓ |
| Updates over the air: signed feed, automatic / tell me first / off, alpha·beta·stable (preview for CI builds), interrupted downloads resume | ✓ swaps Kabar.app | ✓ PackageInstaller | ✓ PackageInstaller |
| "A new Kabar is out" notification with what's new (keeps quiet hours) | ✓ while open | ✓ even when closed, Download / Install button | ✓ even when closed, Download / Install button |
| Content and look updates without an app install: a signed content bundle (lessons, stories, Radio, glosses, stylesheets) downloads in the background and applies at the next launch | ✓ | ✓ | ✓ |
| What's new: a sheet before installing, once after each update, and a full changelog in Settings (from `changes/*.yaml`) | ✓ | ✓ | ✓ |
| Pen **writing** (Notebook, Gambar!, handwritten answers, Card Wall, aksara calligraphy) | paused | paused | paused |
| Home-screen widgets | — | parked | parked |

Kabar Cloud is a Cloudflare Worker on the free plan (sync hub, key vault, AI
and TTS proxy), live since 2026-11-02 and redeployed by GitHub Actions on
every server change ([docs/CLOUD.md](docs/CLOUD.md)). Sync and sign-in work;
cloud AI, cloud voices and pushed reminders wait for their keys
(`GEMINI_API_KEY`, `AZURE_SPEECH_KEY`, `FCM_SERVICE_ACCOUNT`,
`KABAR_GOOGLE_SERVICES_JSON`).

**Web (any browser)**: the same Rust app compiled to WebAssembly, shaped like
the "Crafting Apps" (one codebase, a thin web shell, a static site). Lessons,
review, stats, Kak Nur, the Reader, Play, Watch & listen and themes all run in
the browser, with progress kept in the browser's IndexedDB and exports as
downloads. Phase 2 (done) brings Kabar Cloud into the browser: live sync with
the phone and Mac, AI answers and cloud voices, signed in with a username and
password. Offline packs and OCR come in phase 3 ([docs/WEB.md](docs/WEB.md)).
Live at https://kabar-web.hamorefaat85.workers.dev.

## Content in numbers

Counted from the files in this repository by `just readme` and refreshed
every morning. CI warns when the table below is behind the content.

<!-- kabar-stats:begin (generated by `just readme`, do not edit by hand) -->

**Indonesian (BIPA 1–7)**

| Level | Journey | CEFR (approx.) | Units | Lessons written | Exercises | New words | Known / target | Lesson time | Level test items |
|---|---|---|--:|--:|--:|--:|--:|--:|--:|
| BIPA 1 | Jakarta | A1 | 10 | 98 | 948 | 648 | 647 / 600 | ~11 h | 35 |
| BIPA 2 | Bali | A2 | 10 | 86 | 811 | 526 | 1,173 / 1,100 | ~10 h | 35 |
| BIPA 3 | Lombok | B1 | 10 | 97 | 938 | 490 | 1,663 / 1,600 | ~11 h | 39 |
| BIPA 4 | Sulawesi | B2 | 10 | 126 | 1,224 | 591 | 2,254 / 2,100 | ~14 h | 37 |
| BIPA 5 | Kalimantan | C1 (aim) | 10 | 127 | 1,254 | 605 | 2,858 / 2,700 | ~16 h | 38 |
| BIPA 6 | Sumatra | C2 (aim) | 10 | 127 | 1,270 | 605 | 3,463 / 3,300 | ~15 h | 38 |
| BIPA 7 | Raja Ampat, Papua | C2+ (aim) | 10 | 140 | 1,418 | 707 | 4,170 / 4,000 | ~18 h | 38 |
| **Total** |  | — | 70 | 801 | 7,863 | 4,172 | 4,170 / 4,000 | ~95 h | 260 |

**Javanese (J1–J6)**

| Level | Journey | CEFR (approx.) | Units | Lessons written | Exercises | New words | Known / target | Lesson time | Level test items |
|---|---|---|--:|--:|--:|--:|--:|--:|--:|
| J1 | Malioboro, Yogyakarta | — | 7 | 62 | 581 | 338 | 282 / 250 | ~7 h | 34 |
| J2 | Madiun | — | 6 | 57 | 551 | 284 | 516 / 500 | ~6 h | 35 |
| J3 | Pakualaman, Yogyakarta | — | 6 | 71 | 655 | 299 | 772 / 750 | ~8 h | 35 |
| J4 | Kraton, Yogyakarta | — | 7 | 85 | 807 | 324 | 1,061 / 1,000 | ~9 h | 42 |
| J5 | Kutha Pendekar (Madiun) | — | 7 | 84 | 811 | 326 | 1,328 / 1,250 | ~9 h | 43 |
| J6 | Kotagede, old Mataram capital | — | 6 | 86 | 811 | 292 | 1,583 / 1,500 | ~9 h | 37 |
| **Total** |  | — | 39 | 445 | 4,216 | 1,863 | 1,583 / 1,500 | ~49 h | 226 |

**Reference content and stories**

| What | Count | Notes |
|---|--:|---|
| Placement test items | 36 | one test, easiest section first |
| Grammar points | 166 | 115 Indonesian, 51 Javanese |
| Indonesian glosses | 10,461 | 10,461 awaiting your review |
| Javanese glosses | 3,828 | 3,828 awaiting your review |
| Arabic Bridge entries | 633 | Arabic loans, shifts and false friends |
| Javanese speech-level rows | 365 | ngoko / krama / krama inggil |
| Pronunciation lexicon | 18,309 | plus 413 hand overrides |
| Sinetron episodes | 109 | each unlocks after its unit |
| Kabar Radio episodes | 109 | prebuilt, downloadable for offline |
| Conversation personas | 10 |  |
| Kabar Pagi stories | 24 | morning stories |
| Games | 3 | Pasar!, Unggah-Ungguh, Minimal Pairs |
| Aksara Jawa glyphs | 41 | stroke order is a draft (pen work paused) |
| Golden-set items | 691 | 20 golden sets for the AI tasks |
| Versioned AI prompts | 24 | `prompts/` |
| Offline pack manifests | 109 | one per unit |

<!-- kabar-stats:end -->

## Roadmap

Milestones from [docs/SPEC.md §23](docs/SPEC.md). "Deferred" items are
phased for after M13, never dropped.

| # | Milestone | Status | What's left |
|---|---|---|---|
| M0 | Research, plan, free-tier check, engine bake-off | 🟡 code done | run the bake-off on the Mac with real keys |
| M1 | Workspace, Dioxus app on all three devices, i18n + RTL, themes, SQLite, Pen Lab | ✅ done | first install on the devices |
| M2 | Kabar Cloud v0: Google sign-in, devices, live sync, key vault, AI/TTS proxy | ✅ deployed 2026-11-02 | AI, voice and push keys; Kabar's own Google client (it borrows Batna's for now) |
| M2+ | Web app (WebAssembly) on a static Cloudflare Worker | 🟡 phases 1–2 done | phase 3: offline packs, OCR ([docs/WEB.md](docs/WEB.md)) |
| M3 | Dictionary import + language engine | ✅ done | |
| M4 | Content pipeline v1: frequency lists, glosses, grammar library, golden sets | ✅ done | learner review of the content |
| M5 | Reader, Screenshot Decoder, Share-to-Kabar, pen pointing | ✅ done | pen dragging deferred |
| M5+ | Teach Kabar, phase T1 | ✅ done | T2 (link fetch, vision, export) in M13 |
| M6 | Review (FSRS) + stats | ✅ done | handwritten answers and Card Wall deferred |
| M7 | Kak Nur coach + reminders | ✅ done | pushed reminders need the Firebase keys |
| M8 | Journey Map, Lesson Player, placement, Lanjut | ✅ done | |
| M9 | Tablet Studio | 🟡 mind maps only | pen writing tools paused |
| M10 | Arabic Bridge games, Kabar Pagi, Rupiah Reader, Pasar! | ✅ done | learner review of the lines |
| M11 | Javanese J1–J3, Unggah-Ungguh, Minimal Pairs | ✅ done | J1–J6 are all written |
| M12 | Personas, Sinetron, Kabar Radio | ✅ done | daily radio episodes after the bake-off |
| M13 | Content v2 (all levels, 10k + 3k glosses), level check, radar, offline packs, performance, aksara, widgets | 🟡 in progress | performance pass; aksara and widgets deferred |

## Build and run

Everything runs from the repo root with [`just`](https://github.com/casey/just)
(`brew install just`). Full instructions: [docs/RUN.md](docs/RUN.md); the
first Mac session is a checklist in [docs/MAC-TODO.md](docs/MAC-TODO.md).

| Platform | Command | Result |
|---|---|---|
| One-time setup (Mac) | `just setup-mac` | Rust targets, dx 0.7.10, Java 17, Android SDK + NDK |
| Quality gate | `just check` | fmt, clippy (zero warnings), all tests |
| Content gate | `just content-check` | schemas, glosses, Bridge, speech levels, golden sets, packs |
| Mac, dev | `just run-mac` | desktop app with hot reload |
| Phone layout on the Mac | `just run-phone-preview` | the app in a 412×915 window |
| Mac, app bundle | `just bundle-mac` | `dist/mac/Kabar.app` |
| Web, dev | `just web` | the browser app on http://localhost:8080 ([docs/WEB.md](docs/WEB.md)) |
| Web, release | `just web-release` | `target/web/kabar`, what Cloudflare serves |
| Android, dev | `just run-android [device]` | live reload on a connected Galaxy |
| Android, release | `just android-keystore` (once), `just apk`, `just install <serial>` | signed `dist/android/kabar.apk` on the S24 Ultra or Tab S11 |
| Kabar Cloud, local | `just cloud-dev`, `just cloud-e2e` | Worker on `127.0.0.1:8787`; phone → tablet sync test |
| Kabar Cloud, deploy | `just cloud-setup` (once), `just deploy-cloud`; or Actions › Deploy Kabar Cloud | Worker on `*.workers.dev` ([docs/CLOUD.md](docs/CLOUD.md)) |
| Offline packs | `just packs`, `just packs-audio`, `just packs-bundle` | unit manifests, Azure F0 audio, release tars |
| README numbers | `just readme` | refreshes the table above |

Jump straight into a lesson or test: `KABAR_OPEN_LESSON=bipa1.u01.l01 just run-mac`.

## Repository layout

| Path | What |
|---|---|
| `crates/core` | Pure logic (language engine, FSRS, coach, journey, lessons, AI router). Builds for native and wasm32. |
| `crates/protocol` | Every type that crosses a process boundary (serde, versioned). |
| `crates/app` | The Dioxus app (Mac, Android). HTML/CSS UI, SQLite store, sync client. |
| `crates/server` | Kabar Cloud, a Cloudflare Worker (workers-rs) with a Durable Object per account. |
| `crates/content` | Content model, loaders and validation (`cargo test -p kabar-content`). |
| `crates/tools` | `kabar-tools`, the build-time content pipeline (glosses, Bridge, bake-off, packs, README numbers). |
| `android/` | The minimal Kotlin glue: share target, OCR, TTS, background playback. |
| `curriculum/` | BIPA 1–7 and J1–J6: levels → units → lessons ([curriculum/README.md](curriculum/README.md)). |
| `content/` | Lessons, tests, grammar, glosses, Bridge, stories, radio, games, packs ([content/README.md](content/README.md)). |
| `prompts/` | Versioned AI prompts and `routes.toml` (which free engine serves each task). |
| `schemas/` | JSON Schemas generated from the Rust content types. |
| `fixtures/` | Recorded AI replies; tests never call live APIs. |
| `assets/` | Icons, Journey Map and souvenir art. |
| `scripts/` | Setup, signing, fetch and asset scripts. |

## Docs

Continuing the work (agents and new chats): start with [AGENTS.md](AGENTS.md) and [docs/HANDOFF.md](docs/HANDOFF.md).

| Doc | What |
|---|---|
| [HANDOFF.md](docs/HANDOFF.md) | Start here: architecture, commands, CI, releases, secret names, URLs, rules, current state |
| [SPEC.md](docs/SPEC.md) | The full brief (v4 wins over anything older) |
| [PLAN.md](docs/PLAN.md) | The agreed design |
| [RUN.md](docs/RUN.md) | How to run and install everything |
| [MAC-TODO.md](docs/MAC-TODO.md) | The first Mac session, step by step |
| [CLOUD.md](docs/CLOUD.md) | Kabar Cloud setup and deploy |
| [RELEASE.md](docs/RELEASE.md) | Release checklist and the Release workflow |
| [AUTHORING.md](docs/AUTHORING.md) | Adding and correcting content: template, preflight, diff |
| [CONTENT-IDS.md](docs/CONTENT-IDS.md) | Content ids learner records point at, and the check that keeps them |
| [COMPATIBILITY.md](docs/COMPATIBILITY.md) | What each version number means and what an older or newer app does with it |
| [CONTENT-DELIVERY.md](docs/CONTENT-DELIVERY.md) | Bundle size and change measurements; why no modules or deltas yet, and when to revisit |
| [CONTENT.md](docs/CONTENT.md) | Content pipeline |
| [PEDAGOGY.md](docs/PEDAGOGY.md) | Lesson pacing and evidence |
| [DESIGN.md](docs/DESIGN.md) | Design system: how screens look and adapt |
| [UI-MAINTENANCE.md](docs/UI-MAINTENANCE.md) | Shared components, Settings search and code review priorities |
| [CAST.md](docs/CAST.md) | Who is who, and which units each character belongs to |
| [RESEARCH.md](docs/RESEARCH.md) | Services and free-tier verification |
| [BAKEOFF.md](docs/BAKEOFF.md) | Engine bake-off |
| [VISUAL-ASSETS.md](docs/VISUAL-ASSETS.md) | Art pipeline |
| [PENLAB.md](docs/PENLAB.md) | Pen Lab |
| [ATTRIBUTION.md](ATTRIBUTION.md) | Every dataset, font and sound with its license |

## License

The code in this repository is under the [MIT License](LICENSE). Fonts, sounds, datasets, art and other third-party files listed in [ATTRIBUTION.md](ATTRIBUTION.md) keep their own licences.
