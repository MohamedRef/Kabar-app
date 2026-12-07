//! Existing behavior regressions for the feature facade.

use super::*;

fn offer(version: &str, build: u64) -> Offer {
    Offer {
        version: version.into(),
        build,
        commit: None,
        notes: UpdateNotes::default(),
        asset: UpdateAsset {
            platform: UpdatePlatform::AndroidArm64,
            file: "kabar.apk".into(),
            size: 1,
            sha256: "00".repeat(32),
            version_code: None,
            build: None,
        },
        changes: Vec::new(),
    }
}

pub(super) fn status(phase: Phase, mode: Mode) -> Status {
    Status {
        off: None,
        phase,
        prefs: Prefs { mode, ..Prefs::default() },
        channel: Channel::Alpha,
        preview: false,
        version: "1.0.0-alpha.1".into(),
        build: 0,
        content_build: 0,
        content_since_ms: None,
        content_waiting: None,
        content_check: None,
        content_progress: None,
        packs_refreshed: 0,
        checking_all: false,
        unpublished: None,
        switching: None,
        history: Vec::new(),
    }
}

#[test]
fn prefs_round_trip_and_default_to_automatic_alpha() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(load_prefs(dir.path()), Prefs::default());
    assert_eq!(Prefs::default().mode, Mode::Auto);
    let p = Prefs {
        mode: Mode::Notify,
        channel: Some(Channel::Beta),
        last_check_ms: Some(5),
        ..Prefs::default()
    };
    save_prefs(dir.path(), &p).unwrap();
    assert_eq!(load_prefs(dir.path()), p);
    let release =
        BuildInfo { version: Version::parse("1.0.0").unwrap(), build: 0, preview: false, key: None };
    assert_eq!(release.channel(None), Channel::Alpha);
    assert_eq!(release.channel(Some(Channel::Beta)), Channel::Beta);
    // Both kinds are signed with the release keys, so a release build may
    // follow the preview feed and a preview build may go back to alpha.
    assert_eq!(release.channel(Some(Channel::Preview)), Channel::Preview);
    let preview = BuildInfo { preview: true, ..release };
    assert_eq!(preview.channel(None), Channel::Preview);
    assert_eq!(preview.channel(Some(Channel::Alpha)), Channel::Alpha);
}

#[test]
fn the_banner_waits_for_something_to_do_and_can_be_closed() {
    let o = offer("1.0.0-alpha.2", 0);
    assert!(
        status(Phase::Available(o.clone()), Mode::Auto).banner().is_none(),
        "auto mode is still downloading"
    );
    assert!(status(Phase::Available(o.clone()), Mode::Notify).banner().is_some());
    assert!(status(Phase::Ready(o.clone()), Mode::Auto).banner().is_some());
    let mut s = status(Phase::Ready(o.clone()), Mode::Auto);
    s.prefs.dismissed = Some(o.key());
    assert!(s.banner().is_none());
    // A newer offer shows again.
    s.phase = Phase::Ready(offer("1.0.0-alpha.3", 0));
    assert!(s.banner().is_some());
}

#[test]
fn offers_label_previews_by_build() {
    assert_eq!(offer("1.0.0-alpha.2", 0).label(), "1.0.0-alpha.2");
    assert_eq!(offer("0.1.0", 141).label(), "0.1.0 (141)");
    let me = Installed { version: Version::parse("0.1.0").unwrap(), build: 140, channel: Channel::Preview };
    assert!(is_newer(&me, &offer("0.1.0", 141)));
    assert!(!is_newer(&me, &offer("0.1.0", 140)));
}

#[test]
fn staged_offer_round_trips() {
    let dir = tempfile::tempdir().unwrap();
    assert!(load_staged(dir.path()).is_none());
    let o = offer("1.0.0-alpha.2", 0);
    save_staged(dir.path(), &o).unwrap();
    assert_eq!(load_staged(dir.path()), Some(o));
}

/// Serves `dir` over plain HTTP on localhost, one request per connection.
fn serve(dir: PathBuf) -> String {
    serve_logged(dir).0
}

/// A tiny feed server: answers `Range: bytes=N-` with 206, and when
/// `<file>.cut` holds a number, sends only that many bytes of each answer
/// before hanging up (a dropped connection). Logs each request's path
/// and range start.
/// Each request's path and the byte its range starts at.
type RequestLog = std::sync::Arc<Mutex<Vec<(String, u64)>>>;

fn serve_logged(dir: PathBuf) -> (String, RequestLog) {
    use std::io::{BufRead as _, BufReader};
    let log = RequestLog::default();
    let seen = log.clone();
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let mut reader = BufReader::new(stream);
            let mut line = String::new();
            if reader.read_line(&mut line).is_err() {
                continue;
            }
            let path = line.split_whitespace().nth(1).unwrap_or("/").trim_start_matches('/').to_owned();
            let mut from = 0u64;
            loop {
                let mut h = String::new();
                if reader.read_line(&mut h).is_err() || h.trim().is_empty() {
                    break;
                }
                let lower = h.to_ascii_lowercase();
                if let Some(r) = lower.strip_prefix("range: bytes=") {
                    from = r.trim().trim_end_matches('-').parse().unwrap_or(0);
                }
            }
            seen.lock().unwrap().push((path.clone(), from));
            let mut stream = reader.into_inner();
            let cut: Option<usize> =
                fs::read_to_string(dir.join(format!("{path}.cut"))).ok().and_then(|c| c.trim().parse().ok());
            let _ = match fs::read(dir.join(&path)) {
                Ok(body) if from as usize >= body.len() && from > 0 => stream.write_all(
                    b"HTTP/1.1 416 Range Not Satisfiable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                ),
                Ok(body) => {
                    let total = body.len();
                    let rest = &body[from as usize..];
                    let head = if from > 0 {
                        format!(
                            "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {from}-{}/{total}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                            total - 1,
                            rest.len()
                        )
                    } else {
                        format!("HTTP/1.1 200 OK\r\nContent-Length: {total}\r\nConnection: close\r\n\r\n")
                    };
                    let sent = &rest[..cut.unwrap_or(rest.len()).min(rest.len())];
                    stream.write_all(head.as_bytes()).and_then(|()| stream.write_all(sent))
                }
                Err(_) => stream
                    .write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"),
            };
        }
    });
    (url, log)
}

fn fixture_feed() -> tempfile::TempDir {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/update");
    let feed = tempfile::tempdir().unwrap();
    for name in [MANIFEST_FILE, SIGNATURE_FILE] {
        fs::copy(src.join(name), feed.path().join(name)).unwrap();
    }
    // The signed manifest's Android asset: these bytes (no .apk is tracked).
    fs::write(feed.path().join("kabar-1.0.0-alpha.2-android-arm64.apk"), b"fixture apk bytes").unwrap();
    feed
}

fn updater(feed: &str, version: &str) -> (&'static Updater, tempfile::TempDir) {
    let data = tempfile::tempdir().unwrap();
    (updater_in(data.path(), feed, version), data)
}

fn updater_in(data: &Path, feed: &str, version: &str) -> &'static Updater {
    let key = include_str!("../../../../fixtures/update/test-key.pub");
    let info = BuildInfo {
        version: Version::parse(version).unwrap(),
        build: 0,
        preview: false,
        key: Some(parse_public_key(key).unwrap()),
    };
    let mut u = Updater::new(
        data.join("updates"),
        info,
        Some(UpdatePlatform::AndroidArm64),
        Some(feed.to_owned()),
        None,
    );
    u.retry_after = Duration::from_millis(10);
    Box::leak(Box::new(u))
}

/// Android's job can start the process before any UI (#429): the app's
/// start then takes the job's updater instead of opening a second one.
/// The only test that touches the process-wide updater.
#[test]
fn the_job_and_the_app_share_one_updater() {
    let data = tempfile::tempdir().unwrap();
    let job = job_updater(data.path());
    assert!(get().is_some_and(|u| std::ptr::eq(u, job)), "the job's updater is the app's");
    init(data.path());
    init(data.path());
    assert!(std::ptr::eq(get().unwrap(), job), "init reuses it");
    assert!(std::ptr::eq(job_updater(data.path()), job));
    let local = OnceLock::new();
    assert!(std::ptr::eq(shared(&local, data.path()), shared(&local, data.path())));
    // The job's own calls: a development build never announces anything,
    // and a shown notice is remembered so it doesn't go out again.
    assert_eq!(job.status().off, Some(Off::DevBuild));
    assert_eq!(background_check(data.path(), false, true, LocalTime::hm(12, 0)), None);
    background_shown(data.path(), "1.0.0-alpha.2+0:available");
    assert_eq!(job.status().prefs.notified.as_deref(), Some("1.0.0-alpha.2+0:available"));
}

#[test]
fn whats_new_before_and_after_an_update() {
    let feed = fixture_feed();
    let url = serve(feed.path().to_path_buf());
    let data = tempfile::tempdir().unwrap();

    // A first install says nothing about what's new.
    let u = updater_in(data.path(), &url, "1.0.0-alpha.1");
    assert!(u.status().whats_new().is_empty());
    assert_eq!(u.status().prefs.last_run.as_deref(), Some("1.0.0-alpha.1+0"));

    // Before installing: the offer brings the builds after this one.
    u.check(false);
    let Phase::Available(o) = u.status().phase else { panic!("{:?}", u.status().phase) };
    assert_eq!(o.changes.iter().map(BuildChanges::key).collect::<Vec<_>>(), ["1.0.0-alpha.2+0"]);
    assert_eq!(u.status().history.len(), 2, "the whole feed history is kept");
    let ctx = NoticeContext { lang: UiLanguage::ArEg, ..NoticeContext::default() };
    u.set_notice_context(ctx);
    let n = notice(&u.status(), None, 0).unwrap();
    assert!(n.body.starts_with("• حلقات راديو جديدة\n• القارئ بقى أسرع\n• الصوت"), "{}", n.body);

    // The first launch of the new build opens "What's new" once.
    let u = updater_in(data.path(), &url, "1.0.0-alpha.2");
    let w = u.status().whats_new();
    assert_eq!(w.iter().map(BuildChanges::key).collect::<Vec<_>>(), ["1.0.0-alpha.2+0"]);
    u.close_whats_new();
    assert!(u.status().whats_new().is_empty());
    let u = updater_in(data.path(), &url, "1.0.0-alpha.2");
    assert!(u.status().whats_new().is_empty(), "seen stays seen");
}

#[test]
fn a_bundles_look_applies_only_on_the_build_it_fits() {
    let app = |build| BuildInfo {
        version: kabar_core::update::Version::parse("1.0.0-alpha.1").unwrap(),
        build,
        preview: true,
        key: None,
    };
    let bundle = |build, ui_build| content::BundleInfo {
        version: "1.0.0-alpha.1".into(),
        build,
        sha256: String::new(),
        ui_build,
        fetched_ms: None,
    };
    // A content-only preview feed (965) carries stylesheets made for APK 960.
    assert!(content::look_fits(&bundle(965, 960), &app(960)), "the look reaches the APK it fits");
    // A full feed's bundle waits for its APK: build 960 keeps its own look.
    assert!(!content::look_fits(&bundle(970, 970), &app(960)), "not on an older APK");
    assert!(content::look_fits(&bundle(970, 970), &app(970)));
}

#[test]
fn a_content_bundle_comes_without_an_install() {
    use base64::Engine as _;
    use ed25519_dalek::Signer as _;
    let bundle = cast_bundle("cast: []\n");
    let feed = tempfile::tempdir().unwrap();
    let m = UpdateManifest {
        format: kabar_protocol::update::UPDATE_FORMAT,
        channel: Channel::Alpha,
        version: "1.0.0-alpha.1".into(),
        build: 0,
        commit: None,
        published_at: "2026-10-28T08:00:00Z".into(),
        notes: UpdateNotes::default(),
        assets: Vec::new(),
        history: Vec::new(),
        content: Some(kabar_protocol::update::ContentFile {
            file: "kabar-content.bundle".into(),
            size: bundle.len() as u64,
            sha256: kabar_core::packs::sha256_hex(&bundle),
            ui_build: 0,
        }),
    };
    let json = serde_json::to_vec(&m).unwrap();
    let key = ed25519_dalek::SigningKey::from_bytes(&[0x4b; 32]);
    let sig = base64::engine::general_purpose::STANDARD.encode(key.sign(&json).to_bytes());
    fs::write(feed.path().join(MANIFEST_FILE), &json).unwrap();
    fs::write(feed.path().join(SIGNATURE_FILE), sig).unwrap();
    fs::write(feed.path().join("kabar-content.bundle"), &bundle).unwrap();
    let url = serve(feed.path().to_path_buf());

    let (u, data) = updater(&url, "1.0.0-alpha.1");
    // "Check for updates" by hand: the feed, the content, then the packs.
    u.check_everything();
    assert_eq!(u.status().phase, Phase::UpToDate, "the same build: nothing to install");
    assert_eq!(u.status().content_waiting, Some(m.build));
    assert_eq!(u.status().content_check, Some(content::Refresh::Taken(m.build)));
    assert!(!u.status().checking_all, "the check by hand is over");
    assert_eq!(u.status().packs_refreshed, 0, "no audio packs on this device");
    let (entries, look) = content::load(data.path(), &u.info).unwrap();
    assert_eq!(
        (entries.len(), look),
        (kabar_core::bundle_check::sample_files("").len(), true),
        "the look fits the build it was made with"
    );
    // Taken once; a newer app drops it.
    let again = updater_in(data.path(), &url, "1.0.0-alpha.1");
    again.check(false);
    assert_eq!(again.status().content_waiting, None);
    assert_eq!(
        again.status().content_check,
        Some(content::Refresh::Current),
        "nothing newer than what's in use"
    );
    let newer = BuildInfo { version: Version::parse("1.0.0-alpha.2").unwrap(), ..u.info.clone() };
    assert!(content::load(data.path(), &newer).is_none());
    assert!(content::load(data.path(), &u.info).is_none(), "and it is gone");
}

#[test]
fn checks_downloads_and_verifies_from_a_signed_feed() {
    let feed = fixture_feed();
    let url = serve(feed.path().to_path_buf());

    let (u, _data) = updater(&url, "1.0.0-alpha.1");
    u.check(true);
    let Phase::Ready(offer) = u.status().phase else { panic!("{:?}", u.status().phase) };
    assert_eq!(offer.version, "1.0.0-alpha.2");
    assert_eq!(offer.asset.version_code, Some(10_000_102));
    assert!(u.verified_staged(&offer).is_ok());
    assert!(u.status().prefs.last_check_ms.is_some());
    // A fresh start finds the staged download again.
    let again = Updater::new(u.dir.clone(), u.info.clone(), u.platform, u.feed_override.clone(), None);
    assert_eq!(again.status().phase, Phase::Ready(offer.clone()));
    // Changed on disk after the download: refused at install time.
    fs::write(u.dir.join(&offer.asset.file), b"fixture apk bytez").unwrap();
    assert!(matches!(u.verified_staged(&offer), Err(Failure::Verify(_))));

    // Already on that version: nothing to do, and old downloads go.
    let (u, _data) = updater(&url, "1.0.0-alpha.2");
    u.check(true);
    assert_eq!(u.status().phase, Phase::UpToDate);
}

#[test]
fn a_notice_goes_out_once_per_offer_and_step() {
    let noon = Some(LocalTime::hm(12, 0));
    let mut o = offer("1.0.0-alpha.2", 0);
    o.notes = UpdateNotes { en: "Javanese Sinetron, episode 12".into(), ..UpdateNotes::default() };
    let mut s = status(Phase::Available(o.clone()), Mode::Notify);
    s.prefs.notice = Some(NoticeContext { lang: UiLanguage::En, ..NoticeContext::default() });
    let n = notice(&s, noon, 0).expect("a new version is announced");
    assert_eq!(n.title, "A new Kabar is out · 1.0.0-alpha.2");
    assert!(n.body.starts_with("What's new: Javanese Sinetron, episode 12\n"), "{}", n.body);
    assert_eq!((n.action, n.button.as_str()), ("download", "Download"));
    // Sent once: the same offer at the same step stays quiet.
    s.prefs.notified = Some(n.key.clone());
    assert!(notice(&s, noon, 0).is_none());
    // Downloaded since: "ready to install" is a new step.
    s.phase = Phase::Ready(o.clone());
    let ready = notice(&s, noon, 0).unwrap();
    assert_eq!(ready.action, "install");
    assert_ne!(ready.key, n.key);
    // A closed banner, the switch, or updates off: nothing.
    let mut closed = s.clone();
    closed.prefs.dismissed = Some(o.key());
    assert!(notice(&closed, noon, 0).is_none());
    let mut quiet = s.clone();
    quiet.prefs.notify = false;
    assert!(notice(&quiet, noon, 0).is_none());
    let mut off = s.clone();
    off.prefs.mode = Mode::Off;
    assert!(notice(&off, noon, 0).is_none());
    // Nothing to say while checking or up to date.
    assert!(notice(&status(Phase::UpToDate, Mode::Auto), noon, 0).is_none());
}

#[test]
fn notices_keep_quiet_hours_and_speak_the_learners_language() {
    let mut s = status(Phase::Ready(offer("0.1.0", 141)), Mode::Auto);
    let quiet = QuietHours { start: LocalTime::hm(22, 30), end: LocalTime::hm(8, 0) };
    s.prefs.notice = Some(NoticeContext { lang: UiLanguage::ArEg, quiet: Some(quiet), utc_offset_min: 120 });
    assert!(notice(&s, Some(LocalTime::hm(23, 15)), 0).is_none(), "inside quiet hours");
    assert!(notice(&s, Some(LocalTime::hm(7, 59)), 0).is_none());
    let n = notice(&s, Some(LocalTime::hm(8, 0)), 0).expect("quiet hours are over");
    assert!(n.title.starts_with("نسخة Kabar الجديدة جاهزة"), "{}", n.title);
    assert!(n.title.ends_with("0.1.0 (141)"));
    // No notes: the tap hint alone.
    assert_eq!(n.body, text::ut(UiLanguage::ArEg, text::U::NoticeTapReady));
    // Without a local time, the stored offset decides: 21:00 UTC is 23:00 in Cairo.
    assert!(notice(&s, None, 21 * 3600 * 1000).is_none());
    assert!(notice(&s, None, 12 * 3600 * 1000).is_some());
    // The prefs file keeps all of it, and old files default the switch on.
    let dir = tempfile::tempdir().unwrap();
    save_prefs(dir.path(), &s.prefs).unwrap();
    assert_eq!(load_prefs(dir.path()), s.prefs);
    fs::write(dir.path().join("prefs.json"), r#"{"mode":"notify"}"#).unwrap();
    assert!(load_prefs(dir.path()).notify);
}

#[test]
fn the_background_check_downloads_on_wifi_and_announces_once() {
    let feed = fixture_feed();
    let url = serve(feed.path().to_path_buf());
    let noon = LocalTime::hm(12, 0);

    // Automatic mode on Wi-Fi: downloaded, then "ready to install".
    let (u, _data) = updater(&url, "1.0.0-alpha.1");
    let n = u.background(false, true, noon).expect("announced");
    assert_eq!(n.action, "install");
    assert!(matches!(u.status().phase, Phase::Ready(_)));
    // Not shown (Android said no): offered again at the next run.
    assert_eq!(u.status().prefs.notified, None, "marked only once shown");
    assert_eq!(u.background(false, true, noon).as_ref(), Some(&n));
    u.shown(&n.key);
    assert_eq!(u.status().prefs.notified.as_deref(), Some(n.key.as_str()));
    assert!(u.background(false, true, noon).is_none(), "once shown, never again");
    assert!(serde_json::to_string(&n).unwrap().contains(&format!("\"key\":\"{}\"", n.key)));

    // On mobile data: announced, not downloaded.
    let (u, _data) = updater(&url, "1.0.0-alpha.1");
    let n = u.background(true, true, noon).unwrap();
    assert_eq!(n.action, "download");
    assert!(matches!(u.status().phase, Phase::Available(_)));

    // Kabar in front (or notifications off): checked, kept for later.
    let (u, _data) = updater(&url, "1.0.0-alpha.1");
    assert!(u.background(true, false, noon).is_none());
    assert!(u.status().prefs.notified.is_none());
    assert!(u.background(true, true, noon).is_some(), "the next run sends it");

    // Up to date: nothing.
    let (u, _data) = updater(&url, "1.0.0-alpha.2");
    assert!(u.background(false, true, noon).is_none());
}

#[test]
fn a_dropped_download_picks_up_where_it_stopped() {
    let apk = "kabar-1.0.0-alpha.2-android-arm64.apk";
    let feed = fixture_feed();
    let cut = feed.path().join(format!("{apk}.cut"));
    let (url, log) = serve_logged(feed.path().to_path_buf());
    let ranges = || -> Vec<u64> {
        let mut log = log.lock().unwrap();
        let r = log.iter().filter(|(p, _)| p == apk).map(|(_, from)| *from).collect();
        log.clear();
        r
    };

    // Every answer stops after 6 bytes: the 17-byte build comes in three
    // pieces, each try asking for the rest, and the whole is verified.
    fs::write(&cut, "6").unwrap();
    let (u, data) = updater(&url, "1.0.0-alpha.1");
    u.check(false);
    u.download();
    assert!(matches!(u.status().phase, Phase::Ready(_)), "{:?}", u.status().phase);
    assert_eq!(ranges(), [0, 6, 12]);
    let dir = data.path().join("updates");
    assert_eq!(fs::read(dir.join(apk)).unwrap(), b"fixture apk bytes");
    assert!(!dir.join(format!("{apk}.part")).exists());
    assert!(!dir.join(format!("{apk}.part.json")).exists());

    // Out of quick retries (2 bytes a try): the part stays, and the next
    // try, a tap or the next check later, continues it.
    fs::write(&cut, "2").unwrap();
    let (u, data) = updater(&url, "1.0.0-alpha.1");
    u.check(false);
    u.download();
    assert!(matches!(u.status().phase, Phase::Failed { why: Failure::Network, .. }));
    assert_eq!(ranges(), [0, 2, 4, 6]);
    let part = data.path().join("updates").join(format!("{apk}.part"));
    assert_eq!(fs::read(&part).unwrap(), b"fixture ");
    fs::remove_file(&cut).unwrap();
    u.download();
    assert!(matches!(u.status().phase, Phase::Ready(_)), "{:?}", u.status().phase);
    assert_eq!(ranges(), [8]);

    // A damaged part of this build: the resumed file fails the hash, so
    // it's fetched whole once more.
    let (u, data) = updater(&url, "1.0.0-alpha.1");
    u.check(false);
    let Phase::Available(o) = u.status().phase else { panic!() };
    let dir = data.path().join("updates");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join(format!("{apk}.part")), b"FIXTURE ").unwrap();
    let meta = PartMeta { size: o.asset.size, sha256: o.asset.sha256.clone() };
    fs::write(dir.join(format!("{apk}.part.json")), serde_json::to_vec(&meta).unwrap()).unwrap();
    u.download();
    assert!(matches!(u.status().phase, Phase::Ready(_)), "{:?}", u.status().phase);
    assert_eq!(ranges(), [8, 0]);

    // A part left by another build is never continued: it starts over.
    let (u, data) = updater(&url, "1.0.0-alpha.1");
    let dir = data.path().join("updates");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join(format!("{apk}.part")), b"old buil").unwrap();
    fs::write(dir.join(format!("{apk}.part.json")), r#"{"size":17,"sha256":"00"}"#).unwrap();
    u.check(false);
    u.download();
    assert!(matches!(u.status().phase, Phase::Ready(_)), "{:?}", u.status().phase);
    assert_eq!(ranges(), [0]);
}

#[test]
fn a_swapped_build_or_manifest_is_never_offered() {
    // The build on the server isn't the one the manifest signed.
    let feed = fixture_feed();
    fs::write(feed.path().join("kabar-1.0.0-alpha.2-android-arm64.apk"), b"evil apk bytes!!!").unwrap();
    let url = serve(feed.path().to_path_buf());
    let (u, data) = updater(&url, "1.0.0-alpha.1");
    u.check(true);
    assert!(
        matches!(u.status().phase, Phase::Failed { why: Failure::Verify(_), .. }),
        "{:?}",
        u.status().phase
    );
    let mut left: Vec<_> =
        fs::read_dir(data.path().join("updates")).unwrap().flatten().map(|e| e.file_name()).collect();
    left.sort();
    // The signed manifest's history is kept; the build it didn't sign isn't.
    assert_eq!(left, ["history.json", "prefs.json"], "nothing unverified stays on disk");

    // The manifest changed after signing.
    let feed = fixture_feed();
    let json = fs::read_to_string(feed.path().join(MANIFEST_FILE)).unwrap();
    fs::write(feed.path().join(MANIFEST_FILE), json.replace("alpha.2\"", "alpha.9\"")).unwrap();
    let url = serve(feed.path().to_path_buf());
    let (u, _data) = updater(&url, "1.0.0-alpha.1");
    u.check(true);
    assert!(matches!(u.status().phase, Phase::Failed { why: Failure::Verify(_), .. }));

    // No connection.
    let (u, _data) = updater("http://127.0.0.1:9", "1.0.0-alpha.1");
    u.check(false);
    assert!(matches!(u.status().phase, Phase::Failed { why: Failure::Network, .. }));
}

#[test]
fn content_pointer_survives_an_interrupted_bundle_download() {
    let data = tempfile::tempdir().unwrap();
    let dir = data.path().join("content");
    fs::create_dir_all(&dir).unwrap();
    let bytes = cast_bundle("cast: []\n");
    let sha = kabar_core::packs::sha256_hex(&bytes);
    fs::write(dir.join("content.bundle"), &bytes).unwrap();
    let old = content::BundleInfo {
        version: "1.0.0-alpha.1".into(),
        build: 0,
        sha256: sha.clone(),
        ui_build: 0,
        fetched_ms: None,
    };
    fs::write(dir.join("content.json"), serde_json::to_vec(&old).unwrap()).unwrap();
    let info =
        BuildInfo { version: Version::parse("1.0.0-alpha.1").unwrap(), build: 0, preview: false, key: None };
    assert!(content::load(data.path(), &info).is_some(), "legacy file works");
    // A download completed, but the process ended before its metadata
    // pointer was committed. The selected bundle must stay intact.
    fs::write(dir.join(format!("content.{}.bundle", "f".repeat(64))), b"partial").unwrap();
    fs::write(dir.join("content.json.part"), b"incomplete json").unwrap();
    assert!(content::load(data.path(), &info).is_some(), "uncommitted files are ignored");
    assert_eq!(content::in_use(data.path(), &info), Some(old));
}

#[test]
fn corrupt_content_recovers_the_previous_verified_bundle() {
    let data = tempfile::tempdir().unwrap();
    let dir = data.path().join("content");
    fs::create_dir_all(&dir).unwrap();
    let bytes = cast_bundle("cast: []\n");
    let sha = kabar_core::packs::sha256_hex(&bytes);
    fs::write(dir.join("content.bundle"), &bytes).unwrap();
    let previous = content::BundleInfo {
        version: "1.0.0-alpha.1".into(),
        build: 0,
        sha256: sha.clone(),
        ui_build: 0,
        fetched_ms: None,
    };
    fs::write(dir.join("content.previous.json"), serde_json::to_vec(&previous).unwrap()).unwrap();
    let current = content::BundleInfo { sha256: "f".repeat(64), ..previous.clone() };
    fs::write(dir.join("content.json"), serde_json::to_vec(&current).unwrap()).unwrap();
    fs::write(dir.join(format!("content.{}.bundle", current.sha256)), b"damaged").unwrap();
    let info =
        BuildInfo { version: Version::parse("1.0.0-alpha.1").unwrap(), build: 0, preview: false, key: None };
    assert!(content::load(data.path(), &info).is_some(), "verified previous content is recovered");
    assert_eq!(content::in_use(data.path(), &info), Some(previous.clone()));
    assert!(content::load(data.path(), &info).is_some(), "restored selection survives restart");

    // Damaging both selections must never activate unverified content.
    fs::write(dir.join("content.bundle"), b"broken too").unwrap();
    fs::write(dir.join("content.json"), serde_json::to_vec(&current).unwrap()).unwrap();
    assert!(content::load(data.path(), &info).is_none(), "fall back to embedded content");
}

#[test]
fn content_refresh_keeps_a_verified_fallback_before_switching() {
    let data = tempfile::tempdir().unwrap();
    let dir = data.path().join("content");
    fs::create_dir_all(&dir).unwrap();
    let old_bytes = cast_bundle("cast: []\n");
    let previous = content::BundleInfo {
        version: "1.0.0-alpha.1".into(),
        build: 0,
        sha256: kabar_core::packs::sha256_hex(&old_bytes),
        ui_build: 0,
        fetched_ms: None,
    };
    fs::write(dir.join("content.bundle"), &old_bytes).unwrap();
    fs::write(dir.join("content.json"), serde_json::to_vec(&previous).unwrap()).unwrap();

    let next_bytes = cast_bundle("cast: [new]\n");
    let next_sha = kabar_core::packs::sha256_hex(&next_bytes);
    let feed = tempfile::tempdir().unwrap();
    fs::write(feed.path().join("next.bundle"), &next_bytes).unwrap();
    let url = serve(feed.path().to_path_buf());
    let info =
        BuildInfo { version: Version::parse("1.0.0-alpha.1").unwrap(), build: 0, preview: false, key: None };
    let manifest = UpdateManifest {
        format: kabar_protocol::update::UPDATE_FORMAT,
        channel: Channel::Alpha,
        version: "1.0.0-alpha.1".into(),
        build: 1,
        commit: None,
        published_at: "2026-11-01T00:00:00Z".into(),
        notes: UpdateNotes::default(),
        assets: Vec::new(),
        history: Vec::new(),
        content: Some(kabar_protocol::update::ContentFile {
            file: "next.bundle".into(),
            size: next_bytes.len() as u64,
            sha256: next_sha.clone(),
            ui_build: 0,
        }),
    };
    assert_eq!(
        content::refresh(data.path(), &info.installed(Some(Channel::Alpha)), &info, &manifest, &url),
        content::Refresh::Taken(1),
    );
    let saved: content::BundleInfo =
        serde_json::from_slice(&fs::read(dir.join("content.previous.json")).unwrap()).unwrap();
    assert_eq!(saved, previous);
    assert!(content::load(data.path(), &info).is_some(), "new selection is readable");
    fs::remove_file(dir.join(format!("content.{next_sha}.bundle"))).unwrap();
    assert!(content::load(data.path(), &info).is_some(), "failed new bundle recovers old one");
    assert_eq!(content::in_use(data.path(), &info), Some(previous));
}

#[test]
fn content_cleanup_keeps_both_selections_and_legacy_files() {
    let data = tempfile::tempdir().unwrap();
    let dir = data.path().join("content");
    fs::create_dir_all(&dir).unwrap();
    let info =
        BuildInfo { version: Version::parse("1.0.0-alpha.1").unwrap(), build: 0, preview: false, key: None };
    let make = |text: &[u8]| cast_bundle(std::str::from_utf8(text).unwrap());
    let current_bytes = make(b"cast: []\n");
    let previous_bytes = make(b"cast: [previous]\n");
    let orphan_bytes = make(b"cast: [orphan]\n");
    let current_sha = kabar_core::packs::sha256_hex(&current_bytes);
    let previous_sha = kabar_core::packs::sha256_hex(&previous_bytes);
    let orphan_sha = kabar_core::packs::sha256_hex(&orphan_bytes);
    let bundle = |sha: &str| dir.join(format!("content.{sha}.bundle"));
    for (sha, bytes) in
        [(&current_sha, &current_bytes), (&previous_sha, &previous_bytes), (&orphan_sha, &orphan_bytes)]
    {
        fs::write(bundle(sha), bytes).unwrap();
    }
    let select = |sha: &str| content::BundleInfo {
        version: "1.0.0-alpha.1".into(),
        build: 0,
        sha256: sha.into(),
        ui_build: 0,
        fetched_ms: None,
    };
    fs::write(dir.join("content.json"), serde_json::to_vec(&select(&current_sha)).unwrap()).unwrap();
    fs::write(dir.join("content.previous.json"), serde_json::to_vec(&select(&previous_sha)).unwrap())
        .unwrap();
    fs::write(dir.join("content.bundle"), b"legacy file").unwrap();
    for name in ["content.bundle.part", "content.json.part", "content.previous.json.part"] {
        fs::write(dir.join(name), b"abandoned").unwrap();
    }
    fs::write(dir.join("unrelated.json"), b"leave alone").unwrap();
    assert!(content::load(data.path(), &info).is_some());
    assert!(bundle(&current_sha).exists(), "active bundle is retained");
    assert!(bundle(&previous_sha).exists(), "previous verified bundle is retained");
    assert!(!bundle(&orphan_sha).exists(), "unreferenced bundle is removed");
    assert!(dir.join("content.bundle").exists(), "legacy compatibility is retained");
    assert!(dir.join("unrelated.json").exists());
    for name in ["content.bundle.part", "content.json.part", "content.previous.json.part"] {
        assert!(!dir.join(name).exists(), "abandoned temporary write is removed");
    }

    // Corrupt metadata must fail closed: no speculative deletion.
    fs::write(dir.join("content.previous.json"), b"incomplete").unwrap();
    fs::write(bundle(&orphan_sha), &orphan_bytes).unwrap();
    assert!(content::load(data.path(), &info).is_some());
    assert!(bundle(&orphan_sha).exists(), "unreadable backup disables cleanup");

    // Even parseable metadata with a non-SHA digest cannot authorize deletion.
    fs::write(dir.join("content.previous.json"), serde_json::to_vec(&select("not-a-sha256")).unwrap())
        .unwrap();
    assert!(content::load(data.path(), &info).is_some());
    assert!(bundle(&orphan_sha).exists(), "invalid backup digest disables cleanup");
}

// Last-known-good content (content.rs): a bundle becomes good only after
// Kabar ran on it, and one that keeps Kabar from starting is rejected.

fn alpha_build() -> BuildInfo {
    BuildInfo { version: Version::parse("1.0.0-alpha.1").unwrap(), build: 0, preview: false, key: None }
}

/// Every test bundle's cast: empty, followed by a comment that tells the
/// bundles apart.
const CAST_HEAD: &str = "characters: []\n# ";

/// A bundle that passes the content checks, told apart by `text` in its cast.
fn cast_bundle(text: &str) -> Vec<u8> {
    let entries: Vec<_> = kabar_core::bundle_check::sample_files(&format!("{CAST_HEAD}{text}"))
        .into_iter()
        .map(|(key, text)| (key, miniz_oxide::deflate::compress_to_vec(text.as_bytes(), 10)))
        .collect();
    kabar_protocol::bundle::encode(&entries)
}

/// Stores `bytes` content-addressed and returns their selector.
fn stored(dir: &Path, bytes: &[u8], build: u64) -> content::BundleInfo {
    let sha = kabar_core::packs::sha256_hex(bytes);
    fs::create_dir_all(dir).unwrap();
    fs::write(dir.join(format!("content.{sha}.bundle")), bytes).unwrap();
    content::BundleInfo { version: "1.0.0-alpha.1".into(), build, sha256: sha, ui_build: 0, fetched_ms: None }
}

fn select(dir: &Path, selector: &str, meta: &content::BundleInfo) {
    fs::write(dir.join(selector), serde_json::to_vec(meta).unwrap()).unwrap();
}

fn read_selector(dir: &Path, selector: &str) -> Option<content::BundleInfo> {
    serde_json::from_slice(&fs::read(dir.join(selector)).ok()?).ok()
}

fn cast_of(entries: &[(String, Vec<u8>)]) -> String {
    let packed = &entries.iter().find(|(k, _)| k == "CAST").unwrap().1;
    let text = String::from_utf8(miniz_oxide::inflate::decompress_to_vec(packed).unwrap()).unwrap();
    text.strip_prefix(CAST_HEAD).unwrap_or(&text).to_owned()
}

#[test]
fn a_bundle_becomes_last_known_good_only_after_kabar_ran_on_it() {
    let data = tempfile::tempdir().unwrap();
    let dir = data.path().join("content");
    let info = alpha_build();
    let a = stored(&dir, &cast_bundle("cast: [a]\n"), 1);
    select(&dir, "content.json", &a);

    // Downloaded, verified and activated is not yet stable.
    let (entries, _) = content::load(data.path(), &info).unwrap();
    assert_eq!(cast_of(&entries), "cast: [a]\n");
    assert!(read_selector(&dir, "content.good.json").is_none(), "activation alone isn't stability");
    assert!(dir.join("content.starts.json").exists(), "the launch is counted");

    content::confirm_stable(data.path(), &a).unwrap();
    assert_eq!(read_selector(&dir, "content.good.json"), Some(a.clone()));
    assert!(!dir.join("content.starts.json").exists(), "a confirmed bundle has no pending starts");
    // Confirming again (a second session) changes nothing.
    content::confirm_stable(data.path(), &a).unwrap();
    assert_eq!(read_selector(&dir, "content.good.json"), Some(a.clone()));

    // Two downloads in a row: good stays on A until B itself is confirmed,
    // and survives cleanup although it is neither current nor previous.
    let b = stored(&dir, &cast_bundle("cast: [b]\n"), 2);
    select(&dir, "content.previous.json", &a);
    select(&dir, "content.json", &b);
    let c = stored(&dir, &cast_bundle("cast: [c]\n"), 3);
    select(&dir, "content.previous.json", &b);
    select(&dir, "content.json", &c);
    let (entries, _) = content::load(data.path(), &info).unwrap();
    assert_eq!(cast_of(&entries), "cast: [c]\n");
    assert_eq!(read_selector(&dir, "content.good.json"), Some(a.clone()));
    assert!(dir.join(format!("content.{}.bundle", a.sha256)).exists(), "good bundle is never cleaned");

    content::confirm_stable(data.path(), &c).unwrap();
    assert_eq!(read_selector(&dir, "content.good.json"), Some(c.clone()));
    // Restart: A is now unreferenced and goes; B (previous) and C stay.
    assert!(content::load(data.path(), &info).is_some());
    assert!(!dir.join(format!("content.{}.bundle", a.sha256)).exists());
    assert!(dir.join(format!("content.{}.bundle", b.sha256)).exists());
    assert!(!dir.join("content.starts.json").exists(), "the good bundle's launches aren't counted");
}

#[test]
fn a_bundle_that_keeps_kabar_from_starting_falls_back_to_last_known_good() {
    let data = tempfile::tempdir().unwrap();
    let dir = data.path().join("content");
    let info = alpha_build();
    let good = stored(&dir, &cast_bundle("cast: [good]\n"), 1);
    let bad_bytes = cast_bundle("cast: [bad]\n");
    let bad = stored(&dir, &bad_bytes, 2);
    select(&dir, "content.good.json", &good);
    select(&dir, "content.previous.json", &good);
    select(&dir, "content.json", &bad);

    // Kabar dies before confirming, launch after launch.
    for _ in 0..content::MAX_UNCONFIRMED_STARTS {
        let (entries, _) = content::load(data.path(), &info).unwrap();
        assert_eq!(cast_of(&entries), "cast: [bad]\n", "a crash or two isn't blamed on content");
    }
    let (entries, _) = content::load(data.path(), &info).unwrap();
    assert_eq!(cast_of(&entries), "cast: [good]\n", "the good bundle is back");
    assert_eq!(read_selector(&dir, "content.json"), Some(good.clone()));
    assert!(content::is_rejected(&dir, &bad.sha256));

    // Restart after recovery: still the good one, and it is never counted,
    // however often Kabar is closed early on it.
    for _ in 0..5 {
        let (entries, _) = content::load(data.path(), &info).unwrap();
        assert_eq!(cast_of(&entries), "cast: [good]\n");
    }
    assert!(!content::is_rejected(&dir, &good.sha256));

    // Even if the rejected bundle is selected again it isn't activated.
    select(&dir, "content.json", &bad);
    let (entries, _) = content::load(data.path(), &info).unwrap();
    assert_eq!(cast_of(&entries), "cast: [good]\n");
    // And the feed offering it again downloads nothing.
    let feed = tempfile::tempdir().unwrap();
    fs::write(feed.path().join("bad.bundle"), &bad_bytes).unwrap();
    let (url, log) = serve_logged(feed.path().to_path_buf());
    let manifest = content_manifest("bad.bundle", &bad_bytes, 2);
    assert_eq!(
        content::refresh(data.path(), &info.installed(Some(Channel::Alpha)), &info, &manifest, &url),
        content::Refresh::Current,
    );
    assert!(log.lock().unwrap().is_empty(), "a rejected bundle is never fetched again");
    assert_eq!(read_selector(&dir, "content.json"), Some(good));
}

#[test]
fn a_crash_loop_with_nothing_confirmed_ends_on_the_built_in_content() {
    let data = tempfile::tempdir().unwrap();
    let dir = data.path().join("content");
    let info = alpha_build();
    let older = stored(&dir, &cast_bundle("cast: [older]\n"), 1);
    let newer = stored(&dir, &cast_bundle("cast: [newer]\n"), 2);
    select(&dir, "content.previous.json", &older);
    select(&dir, "content.json", &newer);
    for _ in 0..content::MAX_UNCONFIRMED_STARTS {
        assert!(content::load(data.path(), &info).is_some());
    }
    // The previous selection gets its own fresh count...
    for _ in 0..content::MAX_UNCONFIRMED_STARTS {
        let (entries, _) = content::load(data.path(), &info).unwrap();
        assert_eq!(cast_of(&entries), "cast: [older]\n");
    }
    // ...and when it fails too, the built-in content is used, with no loop.
    assert!(content::load(data.path(), &info).is_none());
    assert!(content::load(data.path(), &info).is_none());
    assert!(content::is_rejected(&dir, &older.sha256) && content::is_rejected(&dir, &newer.sha256));
}

#[test]
fn a_damaged_last_known_good_is_never_activated() {
    let data = tempfile::tempdir().unwrap();
    let dir = data.path().join("content");
    let info = alpha_build();
    let good = stored(&dir, &cast_bundle("cast: [good]\n"), 1);
    select(&dir, "content.good.json", &good);
    let current = stored(&dir, &cast_bundle("cast: [current]\n"), 2);
    select(&dir, "content.json", &current);

    // Bit rot in the good bundle: never activated, built-in content instead.
    fs::write(dir.join(format!("content.{}.bundle", good.sha256)), b"damaged").unwrap();
    fs::write(dir.join(format!("content.{}.bundle", current.sha256)), b"damaged").unwrap();
    assert!(content::load(data.path(), &info).is_none());

    // A torn good selector disables cleanup instead of guessing.
    let current = stored(&dir, &cast_bundle("cast: [current]\n"), 2);
    let orphan = stored(&dir, &cast_bundle("cast: [orphan]\n"), 3);
    fs::write(dir.join("content.good.json"), b"{\"version\":").unwrap();
    let (entries, _) = content::load(data.path(), &info).unwrap();
    assert_eq!(cast_of(&entries), "cast: [current]\n");
    assert!(dir.join(format!("content.{}.bundle", orphan.sha256)).exists());

    // A good selector from an older app's content isn't used either.
    let newer_app =
        BuildInfo { version: Version::parse("1.0.0-alpha.2").unwrap(), build: 0, preview: false, key: None };
    select(&dir, "content.good.json", &current);
    assert!(content::load(data.path(), &newer_app).is_none(), "built-in content of the newer app wins");
}

#[test]
fn an_interrupted_good_pointer_write_keeps_the_last_good_bundle() {
    let data = tempfile::tempdir().unwrap();
    let dir = data.path().join("content");
    let info = alpha_build();
    let good = stored(&dir, &cast_bundle("cast: [good]\n"), 1);
    select(&dir, "content.good.json", &good);
    // The next confirmation died mid-write: its temporary files are torn.
    fs::write(dir.join("content.good.json.part"), b"{\"vers").unwrap();
    fs::write(dir.join("content.good.bundle.part"), b"half a bundle").unwrap();
    fs::write(dir.join("content.json"), b"{\"torn").unwrap();
    let (entries, _) = content::load(data.path(), &info).unwrap();
    assert_eq!(cast_of(&entries), "cast: [good]\n");
    assert_eq!(read_selector(&dir, "content.json"), Some(good));
    assert!(!dir.join("content.good.json.part").exists() && !dir.join("content.good.bundle.part").exists());
}

#[test]
fn a_legacy_bundle_gets_its_own_copy_when_confirmed() {
    let data = tempfile::tempdir().unwrap();
    let dir = data.path().join("content");
    fs::create_dir_all(&dir).unwrap();
    let info = alpha_build();
    let bytes = cast_bundle("cast: [legacy]\n");
    fs::write(dir.join("content.bundle"), &bytes).unwrap();
    let legacy = content::BundleInfo {
        version: "1.0.0-alpha.1".into(),
        build: 0,
        sha256: kabar_core::packs::sha256_hex(&bytes),
        ui_build: 0,
        fetched_ms: None,
    };
    select(&dir, "content.json", &legacy);
    assert!(content::load(data.path(), &info).is_some(), "legacy installs keep working");
    content::confirm_stable(data.path(), &legacy).unwrap();
    assert!(dir.join(format!("content.{}.bundle", legacy.sha256)).exists());
    // The legacy file and the selector are lost: the good copy still works.
    fs::remove_file(dir.join("content.bundle")).unwrap();
    fs::remove_file(dir.join("content.json")).unwrap();
    let (entries, _) = content::load(data.path(), &info).unwrap();
    assert_eq!(cast_of(&entries), "cast: [legacy]\n");
}

#[test]
fn a_fresh_install_and_offline_launch_use_the_built_in_content() {
    let data = tempfile::tempdir().unwrap();
    let info = alpha_build();
    assert!(content::load(data.path(), &info).is_none(), "fresh install");
    assert!(!data.path().join("content").join("content.starts.json").exists(), "nothing is counted");
}

fn content_manifest(file: &str, bytes: &[u8], build: u64) -> UpdateManifest {
    UpdateManifest {
        format: kabar_protocol::update::UPDATE_FORMAT,
        channel: Channel::Alpha,
        version: "1.0.0-alpha.1".into(),
        build,
        commit: None,
        published_at: "2026-11-01T00:00:00Z".into(),
        notes: UpdateNotes::default(),
        assets: Vec::new(),
        history: Vec::new(),
        content: Some(kabar_protocol::update::ContentFile {
            file: file.into(),
            size: bytes.len() as u64,
            sha256: kabar_core::packs::sha256_hex(bytes),
            ui_build: 0,
        }),
    }
}

#[test]
fn an_invalid_or_oversized_bundle_is_never_taken() {
    let data = tempfile::tempdir().unwrap();
    let dir = data.path().join("content");
    let info = alpha_build();
    let good = stored(&dir, &cast_bundle("cast: [good]\n"), 1);
    select(&dir, "content.json", &good);
    let feed = tempfile::tempdir().unwrap();
    let url = serve(feed.path().to_path_buf());
    let pack = |files: Vec<(String, String)>| {
        let entries: Vec<_> = files
            .into_iter()
            .map(|(k, t)| (k, miniz_oxide::deflate::compress_to_vec(t.as_bytes(), 10)))
            .collect();
        kabar_protocol::bundle::encode(&entries)
    };
    let mut broken_lesson = kabar_core::bundle_check::sample_files("characters: []\n");
    broken_lesson.iter_mut().find(|(k, _)| k.starts_with("LESSONS/")).unwrap().1 = "id: [unclosed".into();
    let mut no_curriculum = kabar_core::bundle_check::sample_files("characters: []\n");
    no_curriculum.retain(|(k, _)| k != "CURRICULUM_JV");
    let mut bomb = kabar_core::bundle_check::sample_files("characters: []\n");
    bomb.push(("STORIES/huge".into(), " ".repeat(kabar_protocol::bundle::MAX_FILE_UNPACKED + 1)));
    for (n, files) in [broken_lesson, no_curriculum, bomb].into_iter().enumerate() {
        let bytes = pack(files);
        let name = format!("bad{n}.bundle");
        fs::write(feed.path().join(&name), &bytes).unwrap();
        let manifest = content_manifest(&name, &bytes, 2 + n as u64);
        assert_eq!(
            content::refresh(data.path(), &info.installed(Some(Channel::Alpha)), &info, &manifest, &url),
            content::Refresh::Failed,
            "bundle {n}"
        );
        assert_eq!(read_selector(&dir, "content.json"), Some(good.clone()), "bundle {n}");
    }
    let (entries, _) = content::load(data.path(), &info).unwrap();
    assert_eq!(cast_of(&entries), "cast: [good]\n");

    // A selected bundle missing a required file isn't activated either.
    let mut short = kabar_core::bundle_check::sample_files("characters: []\n");
    short.retain(|(k, _)| k != "CURRICULUM_ID");
    content::confirm_stable(data.path(), &good).unwrap();
    let short = stored(&dir, &pack(short), 9);
    select(&dir, "content.json", &short);
    let (entries, _) = content::load(data.path(), &info).unwrap();
    assert_eq!(cast_of(&entries), "cast: [good]\n", "the previous or good bundle instead");
}

#[test]
fn a_feed_carrying_the_bundle_already_here_downloads_nothing() {
    let data = tempfile::tempdir().unwrap();
    let dir = data.path().join("content");
    let info = alpha_build();
    let bytes = cast_bundle("cast: [same]\n");
    let held = stored(&dir, &bytes, 1);
    select(&dir, "content.json", &held);
    // The feed's release no longer even has the file: any download fails.
    let feed = tempfile::tempdir().unwrap();
    let (url, log) = serve_logged(feed.path().to_path_buf());
    let manifest = content_manifest("gone.bundle", &bytes, 7);
    assert_eq!(
        content::refresh(data.path(), &info.installed(Some(Channel::Alpha)), &info, &manifest, &url),
        content::Refresh::Current,
        "nothing new to reopen for"
    );
    assert!(log.lock().unwrap().is_empty(), "no request was made");
    let now = read_selector(&dir, "content.json").unwrap();
    assert_eq!(
        (now.build, now.sha256.as_str()),
        (7, held.sha256.as_str()),
        "the pointer moved to the feed's build"
    );
    // The next check sees nothing newer.
    assert_eq!(
        content::refresh(data.path(), &info.installed(Some(Channel::Alpha)), &info, &manifest, &url),
        content::Refresh::Current,
    );
    let (entries, _) = content::load(data.path(), &info).unwrap();
    assert_eq!(cast_of(&entries), "cast: [same]\n");
}

#[test]
fn a_feed_going_back_to_a_bundle_kept_here_reuses_it() {
    let data = tempfile::tempdir().unwrap();
    let dir = data.path().join("content");
    let info = alpha_build();
    let older = cast_bundle("cast: [older]\n");
    stored(&dir, &older, 1);
    let newer = stored(&dir, &cast_bundle("cast: [newer]\n"), 2);
    select(&dir, "content.json", &newer);
    let feed = tempfile::tempdir().unwrap();
    let (url, log) = serve_logged(feed.path().to_path_buf());
    let manifest = content_manifest("older.bundle", &older, 3);
    assert_eq!(
        content::refresh(data.path(), &info.installed(Some(Channel::Alpha)), &info, &manifest, &url),
        content::Refresh::Taken(3),
    );
    assert!(log.lock().unwrap().is_empty(), "no request was made");
    assert_eq!(
        read_selector(&dir, "content.previous.json"),
        Some(newer),
        "the one replaced stays recoverable"
    );
    let (entries, _) = content::load(data.path(), &info).unwrap();
    assert_eq!(cast_of(&entries), "cast: [older]\n");
}

#[test]
fn a_bundle_this_build_cannot_read_is_fetched_once_until_the_app_changes() {
    let data = tempfile::tempdir().unwrap();
    let dir = data.path().join("content");
    let info = alpha_build();
    let good = stored(&dir, &cast_bundle("cast: [good]\n"), 1);
    select(&dir, "content.json", &good);
    let mut files = kabar_core::bundle_check::sample_files("characters: []\n");
    files.iter_mut().find(|(k, _)| k.starts_with("LESSONS/")).unwrap().1 =
        "a: [lesson from a newer app".into();
    let entries: Vec<_> = files
        .into_iter()
        .map(|(k, t)| (k, miniz_oxide::deflate::compress_to_vec(t.as_bytes(), 10)))
        .collect();
    let bytes = kabar_protocol::bundle::encode(&entries);
    let feed = tempfile::tempdir().unwrap();
    fs::write(feed.path().join("next.bundle"), &bytes).unwrap();
    let (url, log) = serve_logged(feed.path().to_path_buf());
    let manifest = content_manifest("next.bundle", &bytes, 5);
    let check = |info: &BuildInfo| {
        content::refresh(data.path(), &info.installed(Some(Channel::Alpha)), info, &manifest, &url)
    };
    assert_eq!(check(&info), content::Refresh::Failed);
    assert_eq!(log.lock().unwrap().len(), 1);
    assert_eq!(check(&info), content::Refresh::Current, "remembered for this app build");
    assert_eq!(log.lock().unwrap().len(), 1, "not downloaded again");
    assert_eq!(read_selector(&dir, "content.json"), Some(good), "the content in use stays");
    // After an app update the same bundle is tried again (here it is still
    // unreadable, so it fails again).
    let updated = BuildInfo { build: 2, ..alpha_build() };
    assert_eq!(check(&updated), content::Refresh::Failed);
    assert_eq!(log.lock().unwrap().len(), 2, "a newer app gets its own try");
}

#[test]
fn a_dropped_download_is_not_remembered_as_unreadable() {
    let data = tempfile::tempdir().unwrap();
    let info = alpha_build();
    let bytes = cast_bundle("cast: [next]\n");
    let feed = tempfile::tempdir().unwrap();
    // The file on the feed isn't the signed one (a cut or swapped download).
    fs::write(feed.path().join("next.bundle"), &bytes[..bytes.len() / 2]).unwrap();
    let (url, log) = serve_logged(feed.path().to_path_buf());
    let manifest = content_manifest("next.bundle", &bytes, 5);
    for _ in 0..2 {
        assert_eq!(
            content::refresh(data.path(), &info.installed(Some(Channel::Alpha)), &info, &manifest, &url),
            content::Refresh::Failed,
        );
    }
    assert_eq!(log.lock().unwrap().len(), 2, "each check tries the network again");
}

fn install_texts() -> InstallTexts {
    InstallTexts {
        lang: UiLanguage::En,
        done_title: "Kabar was updated".into(),
        done_body: "Open it to see what's new".into(),
        ready_title: "Tap to install".into(),
    }
}

#[test]
fn installing_rechecks_the_download_and_says_why_it_cannot() {
    let feed = fixture_feed();
    let url = serve(feed.path().to_path_buf());
    let (u, _data) = updater(&url, "1.0.0-alpha.1");
    // Nothing downloaded: a tap on "Install" does nothing.
    u.install(install_texts());
    assert_eq!(u.status().phase, Phase::Idle);

    u.check(true);
    let Phase::Ready(offer) = u.status().phase else { panic!("{:?}", u.status().phase) };
    // This system cannot install (no installer here; on a Mac the tests do
    // not run from Kabar.app): the failure keeps the offer for "Try again".
    u.install(install_texts());
    let why =
        if cfg!(target_os = "macos") { "not running from Kabar.app" } else { "no installer on this system" };
    assert_eq!(
        u.status().phase,
        Phase::Failed { offer: Some(offer.clone()), why: Failure::Install(why.into()) }
    );
    // Swapped on disk since: refused, and the download goes.
    fs::write(u.dir.join(&offer.asset.file), b"fixture apk bytez").unwrap();
    u.install(install_texts());
    assert!(
        matches!(u.status().phase, Phase::Failed { why: Failure::Verify(_), .. }),
        "{:?}",
        u.status().phase
    );
    assert!(!u.dir.join(&offer.asset.file).exists());
}

#[test]
fn a_build_missing_from_the_feed_is_a_download_failure_with_the_offer_kept() {
    let feed = fixture_feed();
    fs::remove_file(feed.path().join("kabar-1.0.0-alpha.2-android-arm64.apk")).unwrap();
    let url = serve(feed.path().to_path_buf());
    let (u, _data) = updater(&url, "1.0.0-alpha.1");
    u.check(true);
    let s = u.status();
    assert!(
        matches!(&s.phase, Phase::Failed { offer: Some(o), why: Failure::Network } if o.version == "1.0.0-alpha.2"),
        "{:?}",
        s.phase
    );
}

#[test]
fn the_learners_switches_are_kept_and_change_what_runs() {
    let feed = fixture_feed();
    let url = serve(feed.path().to_path_buf());
    let (u, data) = updater(&url, "1.0.0-alpha.1");
    assert!(u.background_checks());

    // Off: Android's background job stops, and no check runs by itself.
    u.set_mode(Mode::Off);
    assert!(!u.background_checks());
    assert!(!u.step(Duration::ZERO, false), "no check while off");
    assert_eq!(u.status().prefs.last_check_ms, None);
    u.set_mode(Mode::Notify);

    // Tell me first: a check finds the build and waits for a tap.
    assert!(u.step(Duration::ZERO, false));
    let Phase::Available(offer) = u.status().phase else { panic!("{:?}", u.status().phase) };
    assert_eq!(u.status().banner(), Some(&offer));
    // "Later" hides the banner for this build, and remembers it.
    u.dismiss();
    assert_eq!(u.status().banner(), None);
    assert_eq!(load_prefs(&data.path().join("updates")).dismissed, Some(offer.key()));

    // The notification switch, the language it speaks, and what was shown.
    u.set_notify(false);
    assert!(!u.status().prefs.notify);
    let ctx = NoticeContext { lang: UiLanguage::ArEg, quiet: None, utc_offset_min: 120 };
    u.set_notice_context(ctx);
    u.set_notice_context(ctx);
    assert_eq!(load_prefs(&data.path().join("updates")).notice, Some(ctx));
    u.shown("1.0.0-alpha.2+0:available");
    assert_eq!(u.status().prefs.notified.as_deref(), Some("1.0.0-alpha.2+0:available"));

    // The same channel again changes nothing; another starts over.
    u.set_channel(Channel::Alpha);
    assert!(matches!(u.status().phase, Phase::Available(_)));
    u.set_channel(Channel::Beta);
    assert_eq!(u.status().channel, Channel::Beta);
    assert_eq!(load_prefs(&data.path().join("updates")).channel, Some(Channel::Beta));
}

#[test]
fn the_background_job_announces_only_where_it_may() {
    let feed = fixture_feed();
    let url = serve(feed.path().to_path_buf());
    let (u, _data) = updater(&url, "1.0.0-alpha.1");
    u.set_mode(Mode::Notify);
    let noon = LocalTime::hm(12, 0);
    // Kabar in front, or notifications off: checked, but nothing to post.
    assert_eq!(u.background(false, false, noon), None);
    assert!(matches!(u.status().phase, Phase::Available(_)));
    let n = u.background(false, true, noon).expect("the new build is announced");
    assert_eq!(n.action, "download");
    // Not marked as sent until Android says it showed it.
    assert_eq!(u.status().prefs.notified, None);
    // The running app's own post: shown here, so it's remembered.
    let sent = u.send_notice(Some(noon), |_| true).unwrap();
    assert_eq!(u.status().prefs.notified, Some(sent.key));
    assert!(u.send_notice(Some(noon), |_| true).is_none(), "once per step");
}

#[test]
fn only_a_dev_feed_turns_updates_on_in_a_debug_or_unbundled_build() {
    let never = || -> bool { panic!("a debug build doesn't look for its bundle") };
    assert_eq!(off_reason(true, never, false), Some(Off::DevBuild));
    assert_eq!(off_reason(false, || true, false), Some(Off::NotInBundle));
    assert_eq!(off_reason(false, || false, false), None);
    // A local feed tests the updater in either.
    assert_eq!(off_reason(true, || true, true), None);
    assert_eq!(off_reason(false, || true, true), None);
}

#[test]
fn the_android_install_follower_acts_only_when_it_should() {
    use crate::Screen;
    use view::{InstallBeat, install_beat};
    let yes = || true;
    let no = || false;
    let unasked = || -> bool { panic!("Android isn't asked when the answer can't matter") };
    let o = offer("1.0.0-alpha.2", 0);

    // An install under way is polled on every beat; coming back to the
    // front also opens a confirmation that waited in the background.
    let installing = status(Phase::Installing(o.clone()), Mode::Auto);
    let beat = |hidden| install_beat(&installing, hidden, Screen::Journey, unasked, unasked);
    assert_eq!(beat(None), InstallBeat::Poll { back_in_front: false });
    assert_eq!(beat(Some(true)), InstallBeat::Poll { back_in_front: false });
    assert_eq!(beat(Some(false)), InstallBeat::Poll { back_in_front: true });

    // Back from "Install unknown apps": retried once it was allowed.
    let asked = status(Phase::NeedsPermission(o.clone()), Mode::Notify);
    assert_eq!(install_beat(&asked, Some(false), Screen::Journey, yes, unasked), InstallBeat::Install);
    assert_eq!(install_beat(&asked, Some(false), Screen::Journey, no, unasked), InstallBeat::Wait);
    assert_eq!(install_beat(&asked, None, Screen::Journey, unasked, unasked), InstallBeat::Wait);

    // Automatic mode installs a ready update quietly in the background,
    // never mid-lesson, never twice for an offer that failed that way, and
    // only where Android needs no confirmation.
    let ready = status(Phase::Ready(o.clone()), Mode::Auto);
    assert_eq!(install_beat(&ready, Some(true), Screen::Journey, unasked, yes), InstallBeat::Install);
    assert_eq!(install_beat(&ready, Some(true), Screen::Journey, unasked, no), InstallBeat::Wait);
    for busy in [Screen::Lesson, Screen::LevelCheck] {
        assert_eq!(install_beat(&ready, Some(true), busy, unasked, unasked), InstallBeat::Wait);
    }
    assert_eq!(install_beat(&ready, Some(false), Screen::Journey, unasked, unasked), InstallBeat::Wait);
    let mut tried = ready.clone();
    tried.prefs.auto_failed = Some(o.key());
    assert_eq!(install_beat(&tried, Some(true), Screen::Journey, unasked, unasked), InstallBeat::Wait);
    let told = status(Phase::Ready(o), Mode::Notify);
    assert_eq!(install_beat(&told, Some(true), Screen::Journey, unasked, unasked), InstallBeat::Wait);
    let idle = status(Phase::UpToDate, Mode::Auto);
    assert_eq!(install_beat(&idle, Some(false), Screen::Journey, unasked, unasked), InstallBeat::Wait);
}

#[test]
fn the_notifications_buttons_start_their_step_and_its_body_only_opens() {
    use view::{TapAction, tap_action};
    assert_eq!(tap_action("download"), Some(TapAction::Download));
    assert_eq!(tap_action("install"), Some(TapAction::Install));
    assert_eq!(tap_action("open"), None);
    assert_eq!(tap_action(""), None);
}

#[test]
fn an_updater_without_a_platform_or_a_key_stays_off_and_does_nothing() {
    let data = tempfile::tempdir().unwrap();
    let mut info = alpha_build();
    info.key = None;
    let no_key = Updater::new(data.path().join("a"), info, Some(UpdatePlatform::AndroidArm64), None, None);
    assert_eq!(no_key.status().off, Some(Off::NoKey));
    let no_platform = Updater::new(data.path().join("b"), alpha_build(), None, None, None);
    assert_eq!(no_platform.status().off, Some(Off::NoPlatform));
    // It follows the GitHub release of its channel.
    assert_eq!(no_platform.feed_url(), format!("{FEEDS_URL}/update-alpha"));

    // Checking or installing while off changes nothing and saves nothing.
    let u: &'static Updater = Box::leak(Box::new(no_platform));
    u.check_with(true, true);
    u.install(view::texts(UiLanguage::En));
    let s = u.status();
    assert_eq!(s.phase, Phase::Idle);
    assert_eq!(s.prefs.last_check_ms, None);
}

#[test]
fn a_build_published_only_for_other_devices_is_not_offered() {
    let feed = fixture_feed();
    let url = serve(feed.path().to_path_buf());
    let data = tempfile::tempdir().unwrap();
    let android = updater_in(data.path(), &url, "1.0.0-alpha.1");
    let mut mac = Updater::new(
        data.path().join("mac"),
        android.info.clone(),
        Some(UpdatePlatform::MacosX86_64),
        Some(url),
        None,
    );
    mac.retry_after = Duration::from_millis(10);
    let mac: &'static Updater = Box::leak(Box::new(mac));
    mac.check(true);
    assert_eq!(mac.status().phase, Phase::NotForThisDevice);
    // Nothing to install, so the install button does nothing.
    mac.install(view::texts(UiLanguage::En));
    assert_eq!(mac.status().phase, Phase::NotForThisDevice);
}

#[test]
fn a_shown_notice_and_a_closed_whats_new_are_remembered_once() {
    let (u, _data) = updater("http://127.0.0.1:9", "1.0.0-alpha.1");
    u.shown("k1");
    assert_eq!(u.status().prefs.notified.as_deref(), Some("k1"));
    u.shown("k1");
    assert_eq!(load_prefs(&u.dir).notified.as_deref(), Some("k1"), "saved");

    u.update_prefs(|p| p.whats_new_from = Some("1.0.0-alpha.0+0".into()));
    u.close_whats_new();
    assert_eq!(u.status().prefs.whats_new_from, None);
    assert_eq!(load_prefs(&u.dir).whats_new_from, None, "closing is saved");
    u.close_whats_new();
}

/// "Wait for Wi-Fi" downloads at the first unmetered step, in any mode,
/// and only then (Batna #1339).
#[test]
fn a_download_queued_for_wifi_runs_on_the_next_unmetered_step() {
    let feed = fixture_feed();
    let url = serve(feed.path().to_path_buf());
    let (u, _data) = updater(&url, "1.0.0-alpha.1");
    u.set_mode(Mode::Notify);
    u.check(false);
    assert!(matches!(u.status().phase, Phase::Available(_)), "{:?}", u.status().phase);
    u.download_on_wifi();
    assert!(u.status().prefs.wifi_download.is_some());
    u.step(Duration::from_secs(3600), true);
    assert!(matches!(u.status().phase, Phase::Available(_)), "still on mobile data");
    u.step(Duration::from_secs(3600), false);
    assert!(matches!(u.status().phase, Phase::Ready(_)), "{:?}", u.status().phase);
    assert_eq!(u.status().prefs.wifi_download, None, "done: the wish is cleared");
}

#[test]
fn a_channel_with_nothing_published_is_not_a_network_failure() {
    // An empty feed folder answers 404, like GitHub for a release never made.
    let empty = tempfile::tempdir().unwrap();
    let url = serve(empty.path().to_path_buf());
    let (u, data) = updater(&url, "1.0.0-alpha.1");
    u.check(false);
    assert_eq!(
        u.status().phase,
        Phase::Failed { offer: None, why: Failure::NotPublished(Channel::Alpha) },
        "a 404 is not 'no connection'"
    );
    // Picking a channel with nothing on it is refused: the device keeps
    // following the one it had, and the picker says why.
    u.set_channel(Channel::Stable);
    assert_eq!(u.status().channel, Channel::Alpha);
    assert_eq!(u.status().unpublished, Some(Channel::Stable));
    assert_eq!(load_prefs(&data.path().join("updates")).channel, None, "nothing saved");
    // Tapping the channel already followed clears the note.
    u.set_channel(Channel::Alpha);
    assert_eq!(u.status().unpublished, None);
}

#[test]
fn a_missing_signature_is_a_feed_mid_upload_not_an_empty_channel() {
    let feed = fixture_feed();
    fs::remove_file(feed.path().join(SIGNATURE_FILE)).unwrap();
    let url = serve(feed.path().to_path_buf());
    let (u, _data) = updater(&url, "1.0.0-alpha.1");
    u.check(false);
    assert_eq!(u.status().phase, Phase::Failed { offer: None, why: Failure::Network });
}

#[test]
fn a_failed_check_keeps_a_ready_or_installing_update_and_reuses_staged_bytes() {
    let apk = "kabar-1.0.0-alpha.2-android-arm64.apk";
    let feed = fixture_feed();
    let (url, log) = serve_logged(feed.path().to_path_buf());
    let (u, _data) = updater(&url, "1.0.0-alpha.1");
    u.check(true);
    let Phase::Ready(ready) = u.status().phase else { panic!("{:?}", u.status().phase) };

    // Feed goes down: Ready stays intact, along with its banner.
    fs::remove_file(feed.path().join(MANIFEST_FILE)).unwrap();
    u.check(false);
    assert_eq!(u.status().phase, Phase::Ready(ready.clone()));
    assert!(u.status().banner().is_some());

    // Installing also survives a transient feed failure and a good re-check.
    u.set_phase(Phase::Installing(ready.clone()));
    u.check(false);
    assert_eq!(u.status().phase, Phase::Installing(ready.clone()));
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/update");
    fs::copy(src.join(MANIFEST_FILE), feed.path().join(MANIFEST_FILE)).unwrap();
    u.check(false);
    assert_eq!(u.status().phase, Phase::Installing(ready.clone()));

    // If the phase fell back to Available while the verified APK is already
    // on disk, downloading reuses it without requesting the APK again.
    log.lock().unwrap().clear();
    u.set_phase(Phase::Available(ready.clone()));
    u.download();
    assert_eq!(u.status().phase, Phase::Ready(ready));
    let apk_requests = log.lock().unwrap().iter().filter(|(p, _)| p == apk).count();
    assert_eq!(apk_requests, 0, "verified staged APK is reused without HTTP fetch");
}

#[test]
fn a_full_builds_bundle_waits_for_its_apk_before_counting_as_updated() {
    let data = tempfile::tempdir().unwrap();
    let updates_dir = data.path().join("updates");
    let content_dir = data.path().join("content");
    fs::create_dir_all(&updates_dir).unwrap();
    fs::create_dir_all(&content_dir).unwrap();
    let key = parse_public_key(include_str!("../../../../fixtures/update/test-key.pub")).unwrap();
    let build_info = |build| BuildInfo {
        version: Version::parse("1.0.0-alpha.1").unwrap(),
        build,
        preview: true,
        key: Some(key),
    };
    let history = vec![
        BuildChanges {
            version: "1.0.0-alpha.1".into(),
            build: 940,
            published_at: "2026-11-19T12:00:00Z".into(),
            changes: vec![kabar_protocol::update::Change::new(
                kabar_protocol::update::ChangeKind::Improved,
                UpdateNotes {
                    en: "Faster Reader".into(), ar_eg: "القارئ أسرع".into(), ar: String::new()
                },
            )],
            content_only: false,
        },
        BuildChanges {
            version: "1.0.0-alpha.1".into(),
            build: 938,
            published_at: "2026-11-19T08:00:00Z".into(),
            changes: vec![kabar_protocol::update::Change::new(
                kabar_protocol::update::ChangeKind::New,
                UpdateNotes { en: "New story".into(), ar_eg: "قصة جديدة".into(), ar: String::new() },
            )],
            content_only: true,
        },
    ];
    write_json(&updates_dir, changelog::FILE, &history).unwrap();
    let open = |build| {
        Updater::new(
            updates_dir.clone(),
            build_info(build),
            Some(UpdatePlatform::AndroidArm64),
            Some("http://127.0.0.1:9".into()),
            None,
        )
    };

    // First launch on APK 935.
    let u = open(935);
    assert_eq!(u.status().shown_build(), 935);
    assert!(u.status().whats_new().is_empty());

    // Full feed 940's bundle lands before APK 940 is installed: content-only
    // 938 counts now, while 940 waits for its APK.
    let bytes = cast_bundle("cast: [b940]\n");
    let mut b940 = stored(&content_dir, &bytes, 940);
    b940.ui_build = 940;
    select(&content_dir, "content.json", &b940);
    let u = open(935);
    assert_eq!(u.status().shown_build(), 938);
    assert_eq!(u.status().whats_new().iter().map(|b| b.build).collect::<Vec<_>>(), [938]);

    // Without closing 938's What's new, APK 940 installs: both 938 and 940
    // show together instead of losing 938 or hiding 940.
    let u = open(940);
    assert_eq!(u.status().shown_build(), 940);
    assert_eq!(u.status().whats_new().iter().map(|b| b.build).collect::<Vec<_>>(), [940, 938]);
}

#[test]
fn poisoned_update_locks_do_not_block_later_checks() {
    let feed = fixture_feed();
    let url = serve(feed.path().to_path_buf());
    let (u, _data) = updater(&url, "1.0.0-alpha.1");
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _g = u.job.lock().unwrap();
        let _c = u.content_job.lock().unwrap();
        panic!("simulated panic under update locks");
    }));
    assert!(u.job.is_poisoned() && u.content_job.is_poisoned());
    assert!(u.check_with(false, true));
    assert!(matches!(u.status().phase, Phase::Available(_)));
}

/// A content download stops at its next read once a channel switch says
/// so, instead of holding the switch back until the bundle arrives.
#[test]
fn a_content_download_stops_when_the_channel_changes() {
    // A server that sends its headers, then a byte now and then, forever.
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        if let Ok((mut s, _)) = listener.accept() {
            let mut buf = [0u8; 1024];
            let _ = s.read(&mut buf);
            let _ = s.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 1000000\r\n\r\n");
            while s.write_all(b"x").and_then(|()| s.flush()).is_ok() {
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
        }
    });
    let data = tempfile::tempdir().unwrap();
    let info =
        BuildInfo { version: Version::parse("1.0.0-alpha.1").unwrap(), build: 1, preview: false, key: None };
    let manifest = UpdateManifest {
        format: kabar_protocol::update::UPDATE_FORMAT,
        channel: Channel::Alpha,
        version: "1.0.0-alpha.1".into(),
        build: 2,
        commit: None,
        published_at: "2026-11-01T00:00:00Z".into(),
        notes: UpdateNotes::default(),
        assets: Vec::new(),
        history: Vec::new(),
        content: Some(kabar_protocol::update::ContentFile {
            file: "slow.bundle".into(),
            size: 1_000_000,
            sha256: "ab".repeat(32),
            ui_build: 0,
        }),
    };
    let started = std::time::Instant::now();
    let stop = || started.elapsed() > std::time::Duration::from_millis(300);
    let me = info.installed(Some(Channel::Alpha));
    let seen = std::sync::atomic::AtomicU64::new(0);
    let got = content::refresh_until(data.path(), &me, &info, &manifest, &url, &stop, &|n| {
        seen.store(n, std::sync::atomic::Ordering::SeqCst);
    });
    assert_eq!(got, content::Refresh::Failed);
    assert!(seen.load(std::sync::atomic::Ordering::SeqCst) > 0, "each read tells how far it is");
    assert!(started.elapsed() < std::time::Duration::from_secs(10), "stopped, not read to the end");
}
