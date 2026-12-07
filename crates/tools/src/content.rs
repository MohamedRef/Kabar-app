//! `kabar-tools content`: the authoring workflow (`docs/AUTHORING.md`).
//!
//! - `content new-lesson <id>` writes `content/lessons/<lang>/<id>.yaml`
//!   from `content/templates/lesson.yaml`. Every `TODO(author)` in it must
//!   be replaced: the bundle check refuses a lesson that still has one.
//! - `content diff --base REF` lists which content files a change adds,
//!   edits or removes compared with a commit (or `--base-bundle FILE`, a
//!   published bundle), as devices will see them.
//! - `content changes --base-bundle FILE --head-bundle FILE` prints, as
//!   JSON "what's new" lines, the lessons, level tests, Sinetron episodes
//!   and Radio episodes a content update adds or changes, each under its
//!   level and opening its lesson or unit where it has one. The content
//!   feed (`.github/workflows/content-feed.yml`) puts them in the history
//!   entry, which the content row's «الجديد في الدروس» lists.
//! - `content preflight --base REF` runs every check a content change has
//!   to pass, in order, and prints one table: the content checks
//!   (`validate`), the schema and relationship checks (`kabar-content`), the
//!   bundle checks devices run, the content-id check, and the diff.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Context as _, Result, bail, ensure};
use clap::Subcommand;

use crate::ids;
use crate::paths::Root;

pub const TEMPLATE: &str = "content/templates/lesson.yaml";

#[derive(Subcommand)]
pub enum Cmd {
    /// Start a lesson from the template: `content new-lesson bipa1.u01.l09`.
    NewLesson {
        /// The new lesson's id (`<level>.uNN.lNN`); its level says the language.
        id: String,
    },
    /// Which content files differ from a commit or a published bundle.
    Diff {
        #[arg(long, conflicts_with = "base_bundle")]
        base: Option<String>,
        #[arg(long)]
        base_bundle: Option<PathBuf>,
        /// Compare this bundle (from `update bundle`, stylesheets included)
        /// instead of the working tree's content files.
        #[arg(long)]
        head_bundle: Option<PathBuf>,
    },
    /// The lessons, tests and episodes one bundle adds or changes over
    /// another, as JSON "what's new" lines (the content feed's entry).
    Changes {
        /// The bundle devices have now (the live feed's).
        #[arg(long = "base-bundle", visible_alias = "base-pack")]
        base: PathBuf,
        /// The bundle about to be published.
        #[arg(long = "head-bundle", visible_alias = "head-pack")]
        head: PathBuf,
    },
    /// Every check a content change must pass, in one run.
    Preflight {
        /// The commit to compare ids and files with (default `origin/main`).
        #[arg(long, default_value = "origin/main")]
        base: String,
    },
}

pub fn run(root: &Root, cmd: Cmd) -> Result<()> {
    match cmd {
        Cmd::NewLesson { id } => {
            let path = new_lesson(root.path(), &id)?;
            println!("wrote {}", path.strip_prefix(root.path()).unwrap_or(&path).display());
            println!(
                "next: 1. add `- {{ id: {id}, title: …, minutes: … }}` under its unit in the curriculum"
            );
            println!("      2. replace every TODO(author)");
            println!(
                "      3. `kabar-tools packs build` (offline pack manifests), then `kabar-tools content preflight`"
            );
            Ok(())
        }
        Cmd::Diff { base, base_bundle, head_bundle } => {
            let base = match (base, base_bundle) {
                (Some(r), None) => ids::git_files(root.path(), &r)?,
                (None, Some(b)) => ids::bundle_files(&b)?,
                _ => bail!("give --base <git ref> or --base-bundle <file>"),
            };
            let head = match head_bundle {
                Some(b) => ids::bundle_files(&b)?,
                None => ids::working_files(root.path())?,
            };
            for line in diff(&base, &head).lines() {
                println!("{line}");
            }
            Ok(())
        }
        Cmd::Changes { base, head } => {
            let lines = changes(&ids::bundle_files(&base)?, &ids::bundle_files(&head)?);
            println!("{}", serde_json::to_string_pretty(&lines)?);
            Ok(())
        }
        Cmd::Preflight { base } => preflight(root, &base),
    }
}

/// A "what's new" line stays under the sheet's 160 characters.
const LINE_MAX: usize = 150;

fn cut(s: String) -> String {
    if s.chars().count() <= LINE_MAX {
        return s;
    }
    let mut out: String = s.chars().take(LINE_MAX - 1).collect();
    out.push('…');
    out
}

/// The kinds of content file a learner sees as a thing of its own, in the
/// order a level's lines tell them: (bundle table, "new" in Egyptian
/// Arabic and English, sort rank).
const TOLD: [(&str, &str, &str); 4] = [
    ("LESSONS", "درس جديد", "New lesson"),
    ("TESTS", "اختبار جديد", "New test"),
    ("STORIES", "حلقة مسلسل جديدة", "New Sinetron episode"),
    ("RADIO", "حلقة راديو جديدة", "New Radio episode"),
];

/// One told file: its level, what a tap opens and its title.
struct Told {
    level: String,
    open: Option<String>,
    ar_eg: String,
    en: String,
}

fn told(table: &str, stem: &str, text: &str) -> Option<Told> {
    let y: serde_yaml_ng::Value = serde_yaml_ng::from_str(text).ok()?;
    let s = |k: &str| y.get(k).and_then(|v| v.as_str()).map(str::to_owned);
    // A title is a plain string (lessons) or a map: the target-language
    // name first, else the Egyptian Arabic one.
    let title = |lang: &str| match y.get("title") {
        Some(serde_yaml_ng::Value::String(t)) => Some(t.clone()),
        Some(m) => ["target", lang, "ar_eg", "en"]
            .iter()
            .find_map(|k| m.get(*k).and_then(|v| v.as_str()).map(str::to_owned)),
        None => None,
    };
    let id = s("id").unwrap_or_else(|| stem.to_owned());
    let level = s("level").or_else(|| id.split('.').next().map(str::to_owned))?;
    let level = if kabar_protocol::update::is_level(&level) {
        level
    } else {
        // `radio.j1.u07`: the level is the second part.
        id.split('.').find(|p| kabar_protocol::update::is_level(p))?.to_owned()
    };
    let open = match table {
        "LESSONS" => Some(id.clone()),
        "RADIO" => s("unit"),
        "STORIES" => s("unlock_after"),
        _ => None,
    }
    .filter(|o| kabar_protocol::update::Open::parse(o).is_some());
    Some(Told {
        ar_eg: title("ar_eg").unwrap_or_else(|| id.clone()),
        en: title("en").unwrap_or_else(|| id.clone()),
        level,
        open,
    })
}

/// What a content update brings, as lines the "what's new" sheet groups by
/// level: each new or changed lesson, level test, Sinetron and Radio
/// episode by its title, levels in Journey order (BIPA, then Javanese),
/// lessons before tests before episodes, each kind in id order. Nothing
/// removed is told (ids are retired, never deleted, `docs/CONTENT-IDS.md`),
/// and nor are the files under it all (glosses, the Bridge, the cast).
pub fn changes(base: &[(String, String)], head: &[(String, String)]) -> Vec<kabar_protocol::update::Change> {
    use kabar_protocol::update::{Change, ChangeKind, UpdateNotes};
    let base: BTreeMap<&str, &str> = base.iter().map(|(k, t)| (k.as_str(), t.as_str())).collect();
    let rank = |level: &str| match level.strip_prefix("bipa") {
        Some(n) => (0, n.parse::<u32>().unwrap_or(u32::MAX)),
        None => (1, level.trim_start_matches('j').parse::<u32>().unwrap_or(u32::MAX)),
    };
    let mut found = Vec::new();
    for (key, text) in head {
        let Some((table, stem)) = key.split_once('/') else { continue };
        let Some(kind_at) = TOLD.iter().position(|(t, ..)| *t == table) else { continue };
        let kind = match base.get(key.as_str()) {
            None => ChangeKind::New,
            Some(old) if old != text => ChangeKind::Improved,
            Some(_) => continue,
        };
        let Some(t) = told(table, stem, text) else { continue };
        found.push(((rank(&t.level), kind_at, key.clone()), kind, t));
    }
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found
        .into_iter()
        .map(|((_, kind_at, _), kind, t)| {
            let (_, new_ar, new_en) = TOLD[kind_at];
            let (ar_eg, en) = match kind {
                ChangeKind::New => (format!("{new_ar}: {}", t.ar_eg), format!("{new_en}: {}", t.en)),
                _ => (format!("اتحدّث: {}", t.ar_eg), format!("Updated: {}", t.en)),
            };
            let mut c = Change::new(kind, UpdateNotes { en: cut(en), ar_eg: cut(ar_eg), ar: String::new() });
            c.scope = Some(t.level);
            c.open = t.open;
            c
        })
        .collect()
}

/// The language of a lesson id: Javanese levels are `j1`…, Indonesian `bipa1`….
fn language_of(id: &str) -> Option<&'static str> {
    let level = id.split('.').next()?;
    if level.starts_with("bipa") {
        Some("id")
    } else if level.strip_prefix('j').is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
    {
        Some("jv")
    } else {
        None
    }
}

pub fn new_lesson(root: &Path, id: &str) -> Result<PathBuf> {
    let parts: Vec<&str> = id.split('.').collect();
    ensure!(
        parts.len() == 3
            && parts[1].starts_with('u')
            && parts[2].starts_with('l')
            && parts.iter().all(|p| p.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())),
        "a lesson id looks like bipa1.u01.l09 or j2.u03.l04, not {id:?}"
    );
    let lang = language_of(id).with_context(|| format!("{id}: the level must be bipaN or jN"))?;
    let known = kabar_core::content_ids::registry(&ids::working_files(root)?);
    let retired = std::fs::read_to_string(root.join(ids::RETIRED)).unwrap_or_default();
    // The curriculum may already list it (planned, not written yet); a
    // lesson with exercises is written.
    ensure!(
        !known.keys().any(|k| k.starts_with(&format!("exercise {id}#"))),
        "{id} already has a lesson file"
    );
    ensure!(
        !kabar_core::content_ids::parse_retired(&retired).contains(&format!("lesson {id}")),
        "{id} was retired; retired ids are never reused"
    );
    let path = root.join(format!("content/lessons/{lang}/{id}.yaml"));
    ensure!(!path.exists(), "{} already exists", path.display());
    let template = std::fs::read_to_string(root.join(TEMPLATE)).context(TEMPLATE)?;
    let body: String = template
        .lines()
        .skip_while(|l| l.starts_with('#'))
        .map(|l| format!("{l}\n"))
        .collect::<String>()
        .replace("{{id}}", id)
        .replace("{{language}}", lang);
    std::fs::write(&path, body).with_context(|| path.display().to_string())?;
    Ok(path)
}

/// Files added, changed and removed, grouped by kind (`LESSONS`, `CAST`, …).
pub fn diff(base: &[(String, String)], head: &[(String, String)]) -> String {
    let base: BTreeMap<&str, &str> = base.iter().map(|(k, t)| (k.as_str(), t.as_str())).collect();
    let head: BTreeMap<&str, &str> = head.iter().map(|(k, t)| (k.as_str(), t.as_str())).collect();
    let kind = |k: &str| k.split('/').next().unwrap_or(k).to_owned();
    let mut groups: BTreeMap<String, [Vec<&str>; 3]> = BTreeMap::new();
    for (k, t) in &head {
        match base.get(k) {
            None => groups.entry(kind(k)).or_default()[0].push(k),
            Some(old) if old != t => groups.entry(kind(k)).or_default()[1].push(k),
            Some(_) => {}
        }
    }
    for k in base.keys().filter(|k| !head.contains_key(*k)) {
        groups.entry(kind(k)).or_default()[2].push(k);
    }
    if groups.is_empty() {
        return "no content file differs".into();
    }
    let mut out = String::from("| Kind | Added | Changed | Removed |\n|---|---|---|---|\n");
    for (k, [a, c, r]) in &groups {
        out.push_str(&format!("| {k} | {} | {} | {} |\n", a.len(), c.len(), r.len()));
    }
    for (k, [a, c, r]) in &groups {
        for (label, keys) in [("added", a), ("changed", c), ("removed", r)] {
            for key in keys.iter().take(20) {
                out.push_str(&format!("{label}: {key}\n"));
            }
            if keys.len() > 20 {
                out.push_str(&format!("{label}: … {} more {k}\n", keys.len() - 20));
            }
        }
    }
    out
}

fn preflight(root: &Root, base: &str) -> Result<()> {
    let mut rows: Vec<(&str, Result<String>)> = Vec::new();
    rows.push(("content checks (validate)", crate::validate(root).map(|()| "ok".into())));
    rows.push((
        "schemas and relationships (kabar-content)",
        kabar_content::check_repo(root.path()).map_err(|e| anyhow::anyhow!("{e}")).and_then(|r| {
            for p in &r.problems {
                println!("content: {p}");
            }
            ensure!(r.problems.is_empty(), "{} problem(s)", r.problems.len());
            Ok("ok".into())
        }),
    ));
    let scratch = std::env::temp_dir().join(format!("kabar-preflight-{}", std::process::id()));
    rows.push((
        "bundle devices take",
        crate::update::bundle(root.path(), &scratch).map(|(p, n)| {
            let size = std::fs::metadata(&p).map_or(0, |m| m.len());
            format!("{n} files, {:.1} MB", size as f64 / 1e6)
        }),
    ));
    let _ = std::fs::remove_dir_all(&scratch);
    let head = ids::working_files(root.path());
    let base_files = ids::git_files(root.path(), base);
    match (&head, &base_files) {
        (Ok(head), Ok(base_files)) => {
            let (b, h) =
                (kabar_core::content_ids::registry(base_files), kabar_core::content_ids::registry(head));
            rows.push((
                "content ids (records keep their targets)",
                ids::check(root.path(), &b, &h).map(|()| format!("{} ids", h.len())),
            ));
            println!("\nContent compared with {base}:\n{}", diff(base_files, head));
        }
        (Err(e), _) | (_, Err(e)) => {
            rows.push(("content ids (records keep their targets)", Err(anyhow::anyhow!("{e:#}"))))
        }
    }
    println!("\n| Check | Result |\n|---|---|");
    let mut failed = 0;
    for (name, result) in &rows {
        match result {
            Ok(note) => println!("| {name} | ✓ {note} |"),
            Err(e) => {
                failed += 1;
                println!("| {name} | ✗ {} |", format!("{e:#}").replace('\n', " "));
            }
        }
    }
    ensure!(failed == 0, "{failed} check(s) failed; see above");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo_copy() -> tempfile::TempDir {
        // Only what new_lesson reads: the template, and empty content dirs.
        let dir = tempfile::tempdir().unwrap();
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        std::fs::create_dir_all(dir.path().join("content/templates")).unwrap();
        std::fs::create_dir_all(dir.path().join("content/lessons/id")).unwrap();
        std::fs::create_dir_all(dir.path().join("content/lessons/jv")).unwrap();
        std::fs::copy(root.join(TEMPLATE), dir.path().join(TEMPLATE)).unwrap();
        dir
    }

    #[test]
    fn content_changes_name_lessons_tests_and_episodes_by_level() {
        let f = |k: &str, t: &str| (k.to_owned(), t.to_owned());
        let lesson = |id: &str, title: &str| format!("schema: kabar.lesson/v1\nid: {id}\ntitle: {title}\n");
        let base = vec![
            f("LESSONS/bipa1.u01.l01", &lesson("bipa1.u01.l01", "Selamat pagi!")),
            f("LESSONS/j1.u01.l01", &lesson("j1.u01.l01", "Sugeng enjing")),
            f("GLOSS_BATCHES/a", "x"),
        ];
        assert!(changes(&base, &base).is_empty(), "nothing changed, nothing to tell");

        let radio = "id: radio.j1.u07\nlevel: j1\nunit: j1.u07\ntitle:\n  target: Pira?\n  ar_eg: بكام؟\n  en: How much?\n";
        let test = "id: j3.test\nkind: level\ntitle:\n  ar_eg: اختبار مستوى J3\n  en: J3 level test\n";
        let head = vec![
            f("LESSONS/bipa1.u01.l01", &lesson("bipa1.u01.l01", "Selamat pagi!")),
            f("LESSONS/j1.u01.l01", &lesson("j1.u01.l01", "Sugeng enjing (new)")),
            f("LESSONS/bipa2.u01.l02", &lesson("bipa2.u01.l02", "Di pasar")),
            f("RADIO/radio.j1.u07", radio),
            f("TESTS/j3.test", test),
            f("GLOSS_BATCHES/a", "y"),
            f("CAST", "characters: []"),
        ];
        let lines = changes(&base, &head);
        let text: Vec<&str> = lines.iter().map(|c| c.text.ar_eg.as_str()).collect();
        assert_eq!(
            text,
            [
                "درس جديد: Di pasar",
                "اتحدّث: Sugeng enjing (new)",
                "حلقة راديو جديدة: Pira?",
                "اختبار جديد: اختبار مستوى J3"
            ],
            "BIPA before Javanese, lessons before episodes and tests; glosses and the cast untold"
        );
        let groups: Vec<_> = lines.iter().map(|c| c.group().unwrap()).collect();
        assert_eq!(groups, ["bipa2", "j1", "j1", "j3"]);
        assert_eq!(lines[0].open.as_deref(), Some("bipa2.u01.l02"));
        assert_eq!(lines[2].open.as_deref(), Some("j1.u07"), "an episode opens its unit");
        assert_eq!(lines[3].open, None, "a test opens nothing");
        assert_eq!(lines[0].text.en, "New lesson: Di pasar");

        let long = vec![f("LESSONS/bipa1.u02.l01", &lesson("bipa1.u02.l01", &"a".repeat(400)))];
        let lines = changes(&[], &long);
        assert_eq!(lines[0].text.ar_eg.chars().count(), LINE_MAX);
    }

    #[test]
    fn content_changes_reads_two_bundles() {
        let s = crate::testkit::Sandbox::empty();
        let pack = |name: &str, title: &str| {
            let text = format!("schema: kabar.lesson/v1\nid: bipa1.u01.l01\ntitle: {title}\n");
            let packed = miniz_oxide::deflate::compress_to_vec(text.as_bytes(), 10);
            s.write(name, kabar_protocol::bundle::encode(&[("LESSONS/bipa1.u01.l01".into(), packed)]))
        };
        let (a, b) = (pack("a.bundle", "Old"), pack("b.bundle", "New"));
        let (a, b) = (a.display().to_string(), b.display().to_string());
        s.cli(&["content", "changes", "--base-pack", &a, "--head-pack", &b]).unwrap();
        s.cli(&["content", "changes", "--base-bundle", &a, "--head-bundle", &b]).unwrap();
        assert!(s.cli(&["content", "changes", "--base-bundle", &a, "--head-bundle", "/nowhere"]).is_err());
    }

    #[test]
    fn a_new_lesson_starts_from_the_template_and_cannot_ship_unfinished() {
        let dir = repo_copy();
        let path = new_lesson(dir.path(), "j2.u03.l09").unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(path.ends_with("content/lessons/jv/j2.u03.l09.yaml"));
        assert!(text.starts_with("schema: kabar.lesson/v1\nid: \"j2.u03.l09\"\nlanguage: \"jv\""), "{text}");
        let lesson = kabar_core::lesson::parse_lesson(&text).unwrap();
        assert_eq!((lesson.id.as_str(), lesson.exercises.len()), ("j2.u03.l09", 6));
        assert!(text.contains(kabar_core::bundle_check::TEMPLATE_MARK));
        // Never over an existing file, a bad id, or a retired id.
        assert!(new_lesson(dir.path(), "j2.u03.l09").is_err());
        assert!(new_lesson(dir.path(), "BIPA1.u01").is_err());
        std::fs::write(dir.path().join(ids::RETIRED), "lesson bipa1.u01.l40  # gone\n").unwrap();
        assert!(new_lesson(dir.path(), "bipa1.u01.l40").unwrap_err().to_string().contains("retired"));
    }

    #[test]
    fn the_diff_counts_files_by_kind() {
        let f = |k: &str, t: &str| (k.to_owned(), t.to_owned());
        let base = vec![f("LESSONS/a", "1"), f("LESSONS/b", "1"), f("CAST", "x")];
        let head = vec![f("LESSONS/a", "2"), f("LESSONS/c", "1"), f("CAST", "x")];
        let out = diff(&base, &head);
        assert!(out.contains("| LESSONS | 1 | 1 | 1 |"), "{out}");
        assert!(out.contains("changed: LESSONS/a") && out.contains("removed: LESSONS/b"));
        assert_eq!(diff(&base, &base), "no content file differs");
    }

    #[test]
    fn new_lesson_from_the_command_line() {
        let dir = repo_copy();
        let s = crate::testkit::Sandbox::empty();
        let root = dir.path().display().to_string();
        let cli = |args: &[&str]| {
            use clap::Parser as _;
            let mut all = vec!["kabar-tools", "--root", root.as_str(), "content"];
            all.extend_from_slice(args);
            crate::dispatch(crate::Cli::try_parse_from(all).unwrap())
        };
        cli(&["new-lesson", "bipa2.u04.l07"]).unwrap();
        let text = std::fs::read_to_string(dir.path().join("content/lessons/id/bipa2.u04.l07.yaml")).unwrap();
        assert!(text.contains("language: \"id\""), "{text}");
        let err = cli(&["new-lesson", "x9.u01.l01"]).unwrap_err();
        assert!(err.to_string().contains("the level must be bipaN or jN"), "{err}");
        assert!(cli(&["new-lesson", "jx.u01.l01"]).is_err());
        assert!(
            new_lesson(s.path(), "bipa1.u01.l01").unwrap_err().to_string().contains(TEMPLATE),
            "no template"
        );
        assert_eq!(language_of("j12.u01.l01"), Some("jv"));
        assert_eq!(language_of("j.u01.l01"), None);
    }

    fn bundle(s: &crate::testkit::Sandbox, name: &str, files: &[(&str, &str)]) -> String {
        let entries: Vec<(String, Vec<u8>)> = files
            .iter()
            .map(|(k, t)| (k.to_string(), miniz_oxide::deflate::compress_to_vec(t.as_bytes(), 6)))
            .collect();
        s.write(name, kabar_protocol::bundle::encode(&entries)).display().to_string()
    }

    #[test]
    fn diff_compares_bundles_and_needs_a_base() {
        let s = crate::testkit::Sandbox::empty();
        let a = bundle(&s, "a.bundle", &[("LESSONS/x", "1"), ("CAST", "c")]);
        let b = bundle(&s, "b.bundle", &[("LESSONS/x", "2"), ("CAST", "c")]);
        s.cli(&["content", "diff", "--base-bundle", &a, "--head-bundle", &b]).unwrap();
        s.cli(&["content", "diff", "--base-bundle", &a]).unwrap();
        let err = s.cli(&["content", "diff"]).unwrap_err();
        assert!(err.to_string().contains("give --base <git ref> or --base-bundle <file>"));
        assert!(s.cli(&["content", "diff", "--base", "HEAD"]).is_err(), "not a git checkout");
        assert!(s.cli(&["content", "diff", "--base-bundle", "missing.bundle"]).is_err());

        let many: Vec<(String, String)> = (0..25).map(|i| (format!("LESSONS/l{i:02}"), "t".into())).collect();
        let out = diff(&[], &many);
        assert!(out.contains("| LESSONS | 25 | 0 | 0 |"), "{out}");
        assert_eq!(out.matches("added: LESSONS/").count(), 20, "the first 20 by name");
        assert!(out.ends_with("added: … 5 more LESSONS\n"), "{out}");
    }

    #[test]
    fn preflight_reports_every_failed_check() {
        let s = crate::testkit::Sandbox::empty();
        let err = s.cli(&["content", "preflight", "--base", "HEAD"]).unwrap_err();
        assert_eq!(err.to_string(), "4 check(s) failed; see above");
    }

    #[test]
    fn preflight_passes_on_the_repo() {
        let repo = crate::testkit::repo();
        if ids::git_files(&repo, "HEAD").is_err() {
            return; // not a git checkout (a source tarball)
        }
        preflight(&Root::new(Some(repo)), "HEAD").unwrap();
    }
}
