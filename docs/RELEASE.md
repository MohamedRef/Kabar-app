# Kabar releases: alpha, then beta, then stable

Current beta for Android and Mac [![Current beta](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fgithub.com%2FMohamedRef%2FKabar-app%2Freleases%2Fdownload%2Fupdate-beta%2Fupdate.json&query=%24.version&label=beta)](https://github.com/MohamedRef/Kabar-app/releases/tag/update-beta)

CI computes calendar versions and stamps the build through the pinned study-libs release-version action. Local release commands still use `scripts/version.sh`.

Kabar is for one learner on his own devices: the Galaxy S24 Ultra, the Galaxy
Tab S11 and the Mac. A release is a signed APK sideloaded onto both Galaxy
devices and a Kabar.app built on the Mac. There are no store listings and no
paid developer accounts (decided 2026-10-26). Everything here costs $0.

**No release is cut until everything is finished** (the learner's call,
2026-10-26). This page and `just release` are prepared ahead so that day is
routine, but nothing is built for release or tagged before he says so.

## 1. Stages

| Stage | Version | When |
|---|---|---|
| **Alpha** (first) | `1.0.0-alpha.N` until 2026-11-08, then `YEAR.MONTH.N` on the alpha channel (§3) | Every milestone M1–M13 is done except what SPEC §23 defers. That includes all content: BIPA 1–7, J1–J6, 10k + 3k glosses. It also includes the performance pass and routes vetted by the bake-off. All §2 gates are green, and the learner says go. |
| **Beta** | `YEAR.MONTH.N` on the beta channel | Later: after daily use of the alpha and the fixes it brings. The learner decides. |
| **Stable** | `YEAR.MONTH.N` on the stable channel | Later still. The learner decides. |

Deferred, after the core (SPEC §23): pen writing on every device
(handwritten answers, Notebook, Gambar!, Listening Companion scribbles,
write-mode lessons, aksara calligraphy), Android home-screen widgets (parked;
the draft is kept), Mac Quick Lookup and Mac-only polish. Pen pointing in
the Reader (hover, tap, lasso, highlight) is in. Studio (the mind map only)
and Pen Lab appear only on the tablet. Each stage
installs over the previous one and keeps your data.

## 2. Gates

A release is cut only when every gate in this table is green.

| Gate | Where it's checked |
|---|---|
| fmt, clippy `-D warnings`, workspace tests, content `validate`, golden sets | CI (`fmt, clippy, tests`) |
| Android arm64 compiles; a preview APK builds | CI (`Android arm64 compiles`, `Android preview APK`) |
| The Mac app compiles, its tests pass and Kabar.app bundles | The Mac workflow (`Mac app compiles`: nightly and by hand, never on PRs or merges; a failed nightly opens a `critic:platform` issue) |
| core and protocol build for wasm32; Kabar Cloud end-to-end on local workerd | CI |
| Desktop QA pass at phone width and tablet width: the core loop, tone, bidi, no horizontal scroll | in the cloud, Xvfb (reports in the project's `qa/` folder) |
| `ATTRIBUTION.md` covers every dataset, corpus, font and sound | review before tagging |
| No secrets in the repo | review before tagging (`git grep` for keys) |
| Signed in on all three devices; a change appears on the others within about 5 s | **devices** (§4) |
| Lanjut resumes the exact exercise on another device | **devices** |
| Reminders stop on every device once the day's goal is met | **devices** |
| Popover under 100 ms on the S24 Ultra; smooth scrolling on the Tab S11 | **devices** |
| A shared WhatsApp screenshot reads with popovers in Arabic | **devices** |
| The cost dashboard shows $0 with paid engines off | **devices** |
| Android backup stays small and keeps progress: `adb shell bmgr backupnow app.kabar`, then `adb shell dumpsys backup` shows Kabar well under 25 MB; after a restore, progress is back and Cloud asks to sign in again (#370) | **devices** |

## 3. Versions and updates

- **Numbering (Mohamed, 2026-11-08):** the old `1.0.0-alpha.N` read as
  silly, and releases said "build 3" while previews said "build 484". Kabar
  now uses calendar versions and one build counter, the way Ubuntu (`24.04`)
  and JetBrains (`2024.3`) name releases and the way Android and Apple split
  the version people read from a build number that only grows:

  | What | Rule | Example |
  |---|---|---|
  | Version | `YEAR.MONTH.N` in Cairo time, N = this month's releases so far + 1 | `2026.11.1`, `2026.12.1` |
  | Build number | Commits on `main` (`git rev-list --count HEAD`): one counter for previews and releases | `900` |
  | Release tag | `v<version>` | `v2026.11.1` |
  | Channel | Not part of the number: alpha (default), beta or stable, picked when the Release workflow runs | |
  | Android `versionCode` | `20000000 + build` (`kabar_core::update::version_code`) | `20000900` |
  | Mac `CFBundleShortVersionString` / `CFBundleVersion` | The version / the build | `2026.11.1` / `900` |
  | In the app (Settings › About, Updates) | Version and build | `2026.11.1 · بناء 900` |
  | Preview build | The latest release's version, its own build | `2026.11.1 · بناء 912` |

  `scripts/version.sh release|preview` prints the version and build;
  `scripts/version.sh apply V` writes V into `Cargo.toml` for a build (CI
  only, never committed). The committed `version` stays `2026.11.0`; nothing
  is bumped by hand. Every calendar version sorts above every
  `1.0.0-alpha.N` and the new versionCodes are above the old ones
  (`1.0.0-alpha.3` was `10000103`), so installed apps take the first new
  build as an ordinary update. The feed tags (`preview`, `update-alpha`, …)
  never change: installed apps read them. Before 2026-11-08 releases were
  `1.0.0-alpha.1`…`3`, tagged `v1.0.0-alpha.N`.
- Every APK is signed with your release key (`~/.kabar/kabar-release.jks`,
  password in Keychain). Android installs an update over the old app only if
  it's signed with the same key. **Back the key up** (MAC-TODO §3): losing
  it means uninstalling and starting over.
- Since 2026-11-02 the CI preview APK from main is signed with the release
  key too, so preview and release install over each other. Only a preview
  from before that date, a PR build or a run by hand on a branch (throwaway
  key, never published) needs uninstalling first.
- From the first alpha on, the devices update themselves (§5): publishing
  a release is `just publish-update`, not a cable.
- Before installing an update, Settings → **Your data → Export everything**
  is a cheap backup. Sync also keeps everything in Kabar Cloud.

## 4. Release day on the Mac (only once the learner says go)

The order matters. Steps marked once are done a single time; later updates
are only steps 5 to 7.

1. **Once:** accounts, all free (MAC-TODO §0). Skip the Play Store and Apple
   Developer.
2. **Once:** tooling. `just setup-mac`, then `just check` (MAC-TODO §1).
3. **Once:** the release key, `just android-keystore`, and its backup
   (MAC-TODO §3). Then `just mac-codesign-cert` (Kabar.app's signing
   identity) and the update key, `just update-keygen`: commit
   `crates/app/update-key.pub` and back the secret up with the Android key
   (§5).
4. **Once:** Kabar Cloud. The Google sign-in clients, `just cloud-setup`,
   the keys, then `just deploy-cloud` (MAC-TODO §4–5). Fill `.env` from
   `.env.example`.
5. `git pull`, then `scripts/version.sh apply "$(scripts/version.sh release | cut -d' ' -f1)"`
   (don't commit it), then **`just release`**. It runs every check, then puts `Kabar.app` and
   `kabar-<version>.apk` in `dist/release/<version>/`.
6. Install. The first time by hand; every later release is
   `just publish-update "<what's new>" "<الجديد>"` and the devices update
   themselves (§5):
   - **Mac:** drag `Kabar.app` to Applications.
   - **S24 Ultra and Tab S11:** `just devices`, then
     `just install <serial>` for each. Use the APK from step 5;
     `dist/android/kabar.apk` is the same file.
7. Sign in on all three devices (Settings → Account & devices) and walk the
   **devices** gates in §2. Tell me what fails; nothing gets tagged until
   they pass.
8. Tag it, e.g. `git tag v2026.11.1 && git push origin v2026.11.1`. This is only a
   marker. The builds reach your devices only through the update feed
   (§5), which nobody else installs from.

### From CI (the usual way, since the first alpha on 2026-11-02)

The **Release** workflow (`.github/workflows/release.yml`, Actions ›
Release › Run workflow, by hand only) does steps 5–6 and 8 without the Mac:

1. Once, on the Mac: `scripts/release-secrets.sh`. It makes (or reuses) the
   update key, the Android release keystore and the "Kabar Code Signing"
   identity exactly as step 3 does, and copies them into the repo's Actions
   secrets with `gh secret set` (`KABAR_UPDATE_SECRET`,
   `KABAR_ANDROID_KEYSTORE`, `KABAR_ANDROID_KEYSTORE_PASSWORD`,
   `KABAR_MAC_CERT_P12`, `KABAR_MAC_CERT_PASSWORD`). Commit
   `crates/app/update-key.pub` the first time. Back up `~/.kabar/` and the
   Keychain items `kabar-update`, `kabar-android`, `kabar-codesign`.
2. Nothing to bump: the workflow names the release (§3).
3. Run the workflow (channel: alpha unless the learner says beta or
   stable). It works out the version and build (`scripts/version.sh
   release`), builds the content bundle, the release APK (Linux,
   with Firebase from `KABAR_GOOGLE_SERVICES_JSON`) and Kabar.app (macOS
   runner), bakes in Kabar Cloud and the Google client (sync), signs
   everything with the keys above and publishes `v<version>` (a draft
   first, published once every file is up: "What's new" from `changes/`,
   `Kabar-<version>-android-arm64.apk`, `Kabar-<version>-macos-arm64.zip`,
   `SHA256SUMS.txt`; the page is laid out like RustDesk's releases (study-libs `release-page`): a download table with one column per platform (Android, macOS, web) and one row per architecture, first-time steps, then the changelog) and the channel feed(s)
   `update-alpha`, … (§5). A dry run builds the page into the run's summary
   and publishes nothing.
4. First time only: install the APK on both Galaxy devices (it installs
   over a preview from main; only one from before 2026-11-02 needs
   uninstalling first); on the Mac move Kabar.app to ~/Applications and run
   `xattr -dr com.apple.quarantine ~/Applications/Kabar.app`
   once (self-signed). Later releases arrive over the air.

## 5. Updates over the air

Every device pulls a published update by itself: no cable, no store, still
$0 (GitHub Releases of the public repository).

| | Android (S24 Ultra, Tab S11) | Mac |
|---|---|---|
| Feed | `update.json` + `update.json.sig` on the channel's release | same |
| Build | the signed APK | `Kabar.app` zipped with `ditto` |
| Install | PackageInstaller; Android checks it's the same package and signing key | unzip beside the running app, swap with renames, reopen |
| Automatic mode | downloads in the background on Wi-Fi only (mobile data and Data Saver wait; the offer still shows); installs quietly when Kabar is in the background and not mid-lesson (Android 12+, once Kabar installed itself), otherwise one tap | downloads in the background; goes in at the next launch |
| What's new | before installing (banner, notification, Settings), once after the update, and the whole changelog in Settings | same |
| "New version" notification | from the app's own checks while it's in the background, and from a JobScheduler job about every 4 hours while Kabar is closed (`UpdateCheckJob`, calling Rust's `update::background_check` over JNI); a Download or Install now button | from the app's own checks while it runs (UNUserNotificationCenter, bundled app only) |

**The "new version" notification.** One per version and step (out, then
downloaded and ready), worded in the learner's language with the first
three lines of what's new (below). Never
while Kabar is in front (its banner says it there), never inside Kak Nur's
quiet hours (the next check after they end sends it), never for a version
whose banner was closed, and not at all with Settings › Updates' switch off,
in "Only when I check" mode, or when the device's notification switch is off.
A tap opens the "what's new" sheet; the button also starts the download or
the install. A tap while Kabar is already open is picked up within two
seconds (the tap's activity is translucent, so the page may never hide), a
tap left over a minute is dropped, and the job marks a notification as sent
only after Android showed it (`UpdateCheckJob.shown`), so one Android refused
goes out at the next run.

**What's new.** Every pull request adds or extends
`changes/<topic>.yaml` (CI fails one that doesn't), one line per change, in Egyptian Arabic and English
(`ar` optional), each `new`, `improved` or `fixed`:

```yaml
- kind: fixed
  ar_eg: الصوت مبقاش بيقطع لما تقفل الشاشة
  en: Audio no longer cuts out with the screen off
  scope: listen          # optional, give it whenever you can
  open: listen           # optional
```

`scope` says what the line is about, so the sheet can group a release: a
level (`bipa1`…`bipa7`, `j1`…`j6`) or an app area (`app`, `today`,
`journey`, `lesson`, `reader`, `review`, `coach`, `play`, `studio`,
`listen`, `chat`, `teach`, `journal`, `stats`, `pron`, `aksara`, `sync`,
`updates`, `settings`, `mac`; `kabar_protocol::update::AREAS`). `open`
makes the line a link: a lesson (`bipa3.u02.l04`), a unit (`bipa3.u02`, the
Journey) or a screen (`today`, `journey`, `reader`, `review`, `coach`,
`play`, `studio`, `listen`, `chat`, `teach`, `journal`, `stats`). A line
that opens a lesson or unit needs no scope. `update changes` refuses an
unknown scope and a lesson or unit that isn't in `content/lessons/`. Both
are optional and older apps ignore them. On 2026-11-15 a one-off pass gave
213 of the 230 existing lines a scope from the files the commit that wrote
each line touched; older feed lines get theirs by their Egyptian Arabic
when a manifest is built (`changes::label`), and adding a scope to an
existing line doesn't make it a new line. Same design as Batna (#1340).

Above the level rows, a release with lines in two or more levels opens
with one digest line ("306 changes in 9 levels and the app; most: BIPA 3
(46)"), and a box lists the lessons you had first finished before that
build that its lines open (a line opening a unit counts each of its
lessons); each one opens the lesson. Settings › Updates › history has a
search box, a level picker and kind chips: while any is set, the matching
lines of every kept build replace the timeline, newest first (Arabic marks
and alef forms are ignored, as in Settings search).

A file holding `[]` says there's nothing to tell (CI, refactors, docs).
A PR that only changes `README.md` (the daily refresh) needs no file.
When a feed is built (CI for `preview`, `just publish-update` for releases),
`kabar-tools update manifest --previous <current update.json> --changes`
gathers the files added since the commit the feed carries now, one pull
request at a time, plus the lines a pull request appended to an existing
file. A commit with no file (pushed straight to main, or merged before the
check) is looked up by title in `changes/retro/titles.yaml`, which also
rewrites the English-only lines older feeds carry; failing that it falls
back to its title in English, and titles starting with CI, docs, refactor,
test and the like are skipped. That build's entry goes on top of the feed's `history`
(40 builds, inside the signed `update.json`, so nothing extra to download or
trust), and the notes older apps read are its first three lines.
`kabar-tools update changes
[--since <commit>]` previews what the next build will say.

The app keeps every history it verifies (`updates/history.json`) and shows
it in one sheet, laid out like Morphe Manager's update dialog: the installed
build → the new one, how many builds that is and a count per kind, then a
timeline with the newest build open and a card per kind ("Show all" past
six lines). A build whose lines span more than one group shows a row per
group instead (`update/groups.rs`): the app first, then each level (BIPA,
then Javanese), then lines nothing places, each with its count and a chip
per kind, folded when the build has more than eight lines. A line with a
target is a button: a lesson opens in the player and closing it brings the
sheet back; a unit opens the Journey; a screen opens that screen. It opens from the Today banner's "What's new?", from the
notification, and from Settings › Updates (also "Changelog": every
build so far); downloading and installing happen in it too. At the first
launch after an update it opens once by itself, listing everything since
the build that ran before. On a phone it fills the screen under Kabar's
icon; GitHub (the channel's releases page) and the download or install
button stay pinned at the bottom. A build whose lines were all
housekeeping drops out of the feed.

**Content without an install.** The feed also carries a content bundle
(`kabar_protocol::bundle`, made by `kabar-tools update bundle`): every file
the app builds in (lessons, tests, stories, Radio, personas, grammar,
glosses, the Bridge, the frequency list, speech levels, the cast and both
curricula, the list in `crates/protocol/src/bundle_sources.rs` that
`crates/app/build.rs` shares) plus the stylesheets under `crates/app`. A
check downloads a newer bundle in the background (on Wi-Fi in automatic
mode), checks its signed size and SHA-256 and that every file unpacks, and
keeps it in `<data>/content/`; from the next launch the app reads its content
from it (`crate::embedded`). It is used only while it is at least as new as
the running build, so an app update (newer content built in) drops it. Its
stylesheets apply only on the exact build in the manifest's `ui_build`.
When everything merged since the preview feed's commit is that content (not
the curricula, which `kabar-core` also embeds), `changes/`, `docs/`, a
top-level `.md` or a `crates/app/**/*.css` file, CI builds no APK:
`update manifest --carry android-arm64` keeps the feed's APK entry (same
file, its own `build`), apps compare that build and offer nothing to
install, and the history entry is marked as a content update in "What's
new". `kabar-tools validate` runs before every bundle is built. Strings,
icons, art, layout and logic are code and still come with an APK.

**Content on the release channels (Mohamed, 2026-12-07).** Stable, beta
and alpha get new content without a release too: after a merge that changes
`content/` or `curriculum/`, `.github/workflows/content-feed.yml` runs
study-libs' `content-feed` action. For each feed it checks out the commit the
feed's app was released from (tag `v<version>`), puts today's `content/` and
`curriculum/` in it, and runs that commit's `kabar-tools validate`, `ids
check --base-bundle <live bundle>` and `update bundle`, so the bundle is one
the installed app reads and its stylesheets are that app's own. A different
bundle becomes a content-only feed: the APK and Kabar.app are carried
(`--carry`), the build is `main`'s commit count, the `commit` stays the
release's (so the next release's "what's new" still counts `changes/` from
it), and file names carry the build (`kabar-content-<v>-b<build>.bundle`), so
the live files are never overwritten. The history entry is `kabar-tools
content changes` (each new or changed lesson, level test, Sinetron and Radio
episode by its title, under its level), which Settings › Updates › «الدروس
والشكل» lists as «الجديد في الدروس». Content the released tools refuse waits
for the next release; nothing is published while Release runs, or if the
feed changed while the job ran. Run it by hand with "Dry run" to see what it
would publish. The curricula ride along here (the Journey reads them from the
bundle); `kabar-core`'s own copy only sizes onboarding's hour estimates, which
follow at the next release.

While the bundle downloads, Settings › Updates shows the file, its size, the
megabytes so far and the percentage, and the content row says «بينزّل
الدروس» with the percent.

**Last-known-good content.** A downloaded bundle becomes *last-known-good* (`content.good.json`) only
after Kabar has drawn its screens and run 10 s on it; downloads never move
that pointer, and cleanup never removes its bundle. A bundle activated three
launches in a row without reaching that point is rejected
(`content.rejected.json`): the next launch uses the last-known-good bundle,
then the previous selection, then the built-in content, and the rejected
digest is neither activated nor downloaded again. The last-known-good bundle
is never counted, so crashes unrelated to content can't reject it.

**No download twice.** A feed whose bundle has the same digest as one the
device already keeps (a merge that changed only the app, or a feed that
went back to earlier content) is taken from disk: only the selector moves
to the feed's build. A bundle that downloaded whole but fails this build's
checks is remembered in `content.unreadable.json` together with the app
build that refused it, and isn't fetched again until the app changes. A cut
or mismatched download is not remembered; the next check tries again.
The preview workflow builds the bundle before the APK and bakes its digest
into the app (`KABAR_BUILTIN_CONTENT`; `just apk` and `just bundle-mac` do
the same through `just content-digest`), so a device that has just installed
that APK and runs on its built-in content doesn't download the same content
again from the feed that brought it.

**Bundle checks.** `kabar_core::bundle_check` holds the rules a bundle must
pass, and both sides run them: `kabar-tools update bundle` and `update
manifest --content` refuse to publish a bundle that fails, and a device
refuses to take one. The full check (`check_files`) unpacks every file
within `MAX_FILE_UNPACKED` (16 MiB) each and `MAX_UNPACKED` (256 MiB) in all,
requires UTF-8, parses both curricula (level, unit and lesson ids unique
across them), every lesson and test (schema version, id matching its file,
the player's shape rules) and the cast. Every launch runs the cheap key
check (`check_keys`: no duplicate keys, every single file present, at least
one lesson) before it activates a bundle. Keys this build doesn't know are
allowed, since a newer bundle may carry content for a newer app.

**Publishing preflight.** `just publish-update-dry-run [channel]`
(`scripts/update-preflight.sh`, default `preview`) runs every publishing
step for a content-only update without uploading anything, on any machine
and with no secrets: validate the source; build the bundle (the device
checks); download the channel's live `update.json` and bundle, run `ids
check` against that bundle and write the content diff
(`dist/preflight/impact.md`); write the manifest carrying the live feed's
builds (so no APK is made); sign it with a throwaway key; `update verify`
it like a device (signature, sizes, SHA-256, then the bundle checks); and
print the channel, build, size, digest and `ui_build`
(`dist/preflight/report.md`). The preview workflow runs the same id check
against the live preview bundle before it signs, and puts the content diff
in the job summary. `update verify` now also runs the bundle checks, so a
feed devices would refuse fails before upload.

**Channels.** `preview` (`main`, built by hand only since 2026-12-07), `alpha`, `beta`, `stable`
(a beta also reaches alpha, a release reaches everyone). Since 2026-11-02
preview builds are signed with the release keys too, so any build can pick
any channel in Settings › Updates and move back and forth without a
reinstall; a preview build starts on `preview`, a release build on `alpha`.
Preview has no Mac build, so a Mac on preview gets content only. Each
channel is its own GitHub release (`update-alpha`, …, and `preview`).

**What a device checks, in order.** (1) The Ed25519 signature over the exact
bytes of `update.json`, with the public key built into the app; nothing in
an unsigned or changed manifest is read. (2) The format, then that the
manifest is for the channel it asked for and newer than what's installed
(version, then build number), and that file names are plain names next to
the manifest (no URLs or paths). (3) The download's size and SHA-256 against
the signed manifest, streamed while downloading and again right before
installing. A download that stops midway keeps its `<file>.part` (with a
`<file>.part.json` naming the build it belongs to) and continues with an
HTTP `Range` request: by itself up to three times (after 20 s, 1 min and
3 min) when the connection dropped mid-file, otherwise at the next check or
tap. The hash still covers every byte, old and new; a resumed file that fails
it is fetched whole once more. (4) Android: the APK's package, signing certificate and
`versionCode` against the installed Kabar, then Android's own checks.
Mac: once Kabar.app is signed with the free "Kabar Code Signing"
certificate (`just mac-codesign-cert`, once), a new bundle must pass
`codesign --verify --deep --strict` and match the running app's designated
requirement. (The Kabar Cloud sign-in is a private file in the data
folder, not a Keychain item, so it survives any update without a prompt.)
A feed caught mid-upload (new signature, old manifest) is read once more
20 seconds later before it counts as a failure.
Anything that fails is deleted and never installed; the current Kabar stays.

**Keys.** The release update key is made once on the Mac
(`just update-keygen`): the secret goes straight into the Keychain
(`kabar-update`), the public half into `crates/app/update-key.pub`, which is
committed. Until then release builds say updates switch on after that step.
Back the secret up with the Android key: losing it means one manual install
on each device with a new key. Preview builds use a second CI key kept in the
Actions cache next to the preview APK key; if the cache expires both keys
change and a preview needs one manual reinstall anyway; Settings then says
so instead of a generic error.

**Nothing is published before the learner says go**: the preview feed
follows `main` as the preview APK always has; the release feeds don't exist
until `just publish-update` runs on release day (§4, after step 5).
