//! `kabar-tools dialect`: Surabaya (Arek) and Semarang forms left in the
//! Javanese track, which teaches only Yogyakarta and Madiun speech
//! (`content/javanese/dialect-guard.yaml`). CI fails on any hit outside the
//! guard's `allow:` list (#636); `--warn` only prints annotations.
//!
//! Checked: Javanese lessons, Radio and Sinetron, the Javanese grammar
//! entries (`content/grammar/jv`), the speech-level table's word forms and
//! examples, and the example sentences of the Javanese glosses. A YAML file
//! is allowed by its id or path; a JSONL row by `<file>:<id>` (speech
//! levels) or `<file>:<word>` (glosses), or the whole file by its path.
//! An `allow:` entry is either a reason (every listed form may stay) or
//! `{forms: [...], why: ...}` (only those forms may stay; any other listed
//! form is still reported). Grammar entries that contrast the dialects on
//! purpose and gloss rows whose headword is itself a Surabaya word (a
//! recognition entry) use the second kind.
//!
//! Grammar entries, speech levels and glosses were advisory while their
//! hits were being fixed (`ADVISORY`); they are strict since 2026-12-14.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Result, anyhow};
use clap::Args as ClapArgs;
use serde_json::Value;

use crate::paths::Root;

#[derive(ClapArgs)]
pub struct Args {
    /// Print a GitHub Actions warning per file instead of failing.
    #[arg(long)]
    pub warn: bool,
}

const FILE: &str = "content/javanese/dialect-guard.yaml";

/// Every string inside a YAML value.
fn strings<'a>(v: &'a Value, out: &mut Vec<&'a str>) {
    match v {
        Value::String(s) => out.push(s),
        Value::Array(a) => a.iter().for_each(|x| strings(x, out)),
        Value::Object(o) => o.values().for_each(|x| strings(x, out)),
        _ => {}
    }
}

/// The listed forms found in `text` as whole words, in order of the list.
pub fn found<'a>(text: &str, forms: &'a [String]) -> Vec<&'a str> {
    let lower: Vec<char> = text.chars().collect();
    let word = |c: char| c.is_alphanumeric() || c == '\'';
    forms
        .iter()
        .filter(|f| {
            let f: Vec<char> = f.chars().collect();
            (0..lower.len()).any(|i| {
                lower[i..].starts_with(&f)
                    && (i == 0 || !word(lower[i - 1]))
                    && lower.get(i + f.len()).is_none_or(|c| !word(*c))
            })
        })
        .map(String::as_str)
        .collect()
}

fn yaml_files(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut out: Vec<PathBuf> = match fs::read_dir(dir) {
        Ok(rd) => rd.filter_map(|e| e.ok().map(|e| e.path())).collect(),
        Err(_) => return Ok(Vec::new()),
    };
    out.retain(|p| p.extension().is_some_and(|x| x == "yaml"));
    out.sort();
    Ok(out)
}

/// Whether grammar entries, speech levels and glosses only warn (see the
/// module docs). Off: they fail like lessons.
const ADVISORY: bool = false;

/// One scanned file or row: the name shown, the keys that allow it, its texts.
type Unit = (String, Vec<String>, Vec<String>);

const SPEECH_LEVELS: &str = "content/javanese/speech-levels.jsonl";

fn jsonl_files(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut out: Vec<PathBuf> = match fs::read_dir(dir) {
        Ok(rd) => rd.filter_map(|e| e.ok().map(|e| e.path())).collect(),
        Err(_) => return Ok(Vec::new()),
    };
    out.retain(|p| p.extension().is_some_and(|x| x == "jsonl"));
    out.sort();
    Ok(out)
}

/// One unit per row of the JSONL file `rel`: shown as `<rel>:<key>`, allowed
/// by that name or the file's path, scanning only the strings under `fields`
/// (the Javanese, not the Arabic or English notes).
fn jsonl_rows(root: &Path, rel: &str, key: &str, fields: &[&str]) -> Result<Vec<Unit>> {
    let Ok(text) = fs::read_to_string(root.join(rel)) else { return Ok(Vec::new()) };
    let mut out = Vec::new();
    for (n, line) in text.lines().enumerate().filter(|(_, l)| !l.trim().is_empty()) {
        let row: Value = serde_json::from_str(line).map_err(|e| anyhow!("{rel}:{}: {e}", n + 1))?;
        let id = row.get(key).and_then(Value::as_str).unwrap_or_default();
        let mut texts = Vec::new();
        for f in fields {
            if let Some(v) = row.get(*f) {
                if *f == "examples" {
                    // Example sentences: their target text only.
                    for e in v.as_array().into_iter().flatten() {
                        match e {
                            Value::String(s) => texts.push(s.as_str()),
                            _ => texts.extend(e.get("text").and_then(Value::as_str)),
                        }
                    }
                } else {
                    strings(v, &mut texts);
                }
            }
        }
        let name = format!("{rel}:{id}");
        out.push((name.clone(), vec![name, rel.to_owned()], texts.into_iter().map(str::to_owned).collect()));
    }
    Ok(out)
}

/// What an `allow:` entry lets through.
enum Allow {
    /// A bare reason: every listed form.
    All,
    /// `{forms: [...], why: ...}`: only these forms.
    Forms(Vec<String>),
}

/// The guard's `allow:` entries, checked: a `forms` entry needs a reason
/// and may only name forms the guard lists.
fn allow_list(guard: &Value, table: &BTreeMap<String, String>) -> Result<BTreeMap<String, Allow>> {
    let mut out = BTreeMap::new();
    for (key, v) in guard.get("allow").and_then(Value::as_object).into_iter().flatten() {
        let allow = match v {
            Value::String(_) => Allow::All,
            Value::Object(o) => {
                if o.get("why").and_then(Value::as_str).is_none_or(str::is_empty) {
                    anyhow::bail!("{FILE}: allow {key} has no `why`");
                }
                let forms: Vec<String> = o
                    .get("forms")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect();
                if let Some(f) = forms.iter().find(|f| !table.contains_key(*f)) {
                    anyhow::bail!("{FILE}: allow {key} names {f}, which is not under `forms:`");
                }
                if forms.is_empty() {
                    anyhow::bail!("{FILE}: allow {key} lists no forms");
                }
                Allow::Forms(forms)
            }
            _ => anyhow::bail!("{FILE}: allow {key} is neither a reason nor {{forms, why}}"),
        };
        out.insert(key.clone(), allow);
    }
    Ok(out)
}

pub fn run(root: &Root, args: Args) -> Result<()> {
    report_to(root, args, &mut std::io::stdout().lock())
}

pub fn report_to(root: &Root, args: Args, out: &mut dyn std::io::Write) -> Result<()> {
    let guard = kabar_content::yaml_value(&root.path().join(FILE)).map_err(|e| anyhow!("{e}"))?;
    let table: BTreeMap<String, String> = guard
        .get("forms")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
        .map(|(k, v)| (k.clone(), v.as_str().unwrap_or_default().to_owned()))
        .collect();
    let forms: Vec<String> = table.keys().cloned().collect();
    let allow = allow_list(&guard, &table)?;
    let mut files = yaml_files(&root.path().join("content/lessons/jv"))?;
    files.extend(yaml_files(&root.path().join("content/radio/jv"))?);
    for f in yaml_files(&root.path().join("content/stories/sinetron"))? {
        let doc = kabar_content::yaml_value(&f).map_err(|e| anyhow!("{e}"))?;
        if doc.get("language").and_then(Value::as_str) == Some("jv") {
            files.push(f);
        }
    }
    let strict_files = files.len();
    files.extend(yaml_files(&root.path().join("content/grammar/jv"))?);
    // (name shown, keys that allow it, texts to scan)
    let mut units: Vec<Unit> = Vec::new();
    for f in &files {
        let doc = kabar_content::yaml_value(f).map_err(|e| anyhow!("{e}"))?;
        let id = doc.get("id").and_then(Value::as_str).unwrap_or_default().to_owned();
        let name = f.strip_prefix(root.path()).unwrap_or(f).display().to_string();
        let mut texts = Vec::new();
        strings(&doc, &mut texts);
        let texts = texts.into_iter().map(str::to_owned).collect();
        units.push((name.clone(), vec![id, name], texts));
    }
    units.extend(jsonl_rows(
        root.path(),
        SPEECH_LEVELS,
        "id",
        &["ngoko", "madya", "krama", "krama_inggil", "krama_andhap", "examples"],
    )?);
    for f in jsonl_files(&root.path().join("content/glosses/jv"))? {
        let rel = f.strip_prefix(root.path()).unwrap_or(&f).display().to_string();
        units.extend(jsonl_rows(root.path(), &rel, "word", &["examples"])?);
    }
    let checked = units.len();
    let (mut total, mut advisory) = (0, 0);
    for (i, (name, keys, texts)) in units.iter().enumerate() {
        let strict = i < strict_files || !ADVISORY;
        let entries: Vec<&Allow> =
            keys.iter().filter(|k| !k.is_empty()).filter_map(|k| allow.get(k)).collect();
        if entries.iter().any(|a| matches!(a, Allow::All)) {
            continue;
        }
        let let_through =
            |form: &str| entries.iter().any(|a| matches!(a, Allow::Forms(f) if f.iter().any(|f| f == form)));
        let mut hits: BTreeMap<&str, usize> = BTreeMap::new();
        for t in texts {
            for form in found(t, &forms).into_iter().filter(|f| !let_through(f)) {
                *hits.entry(form).or_default() += 1;
            }
        }
        if hits.is_empty() {
            continue;
        }
        let list: Vec<String> = hits.iter().map(|(w, n)| format!("{w}×{n} → {}", table[*w])).collect();
        if !strict {
            advisory += hits.values().sum::<usize>();
            writeln!(out, "{name} (advisory): {}", list.join("; "))?;
            continue;
        }
        total += hits.values().sum::<usize>();
        if args.warn {
            writeln!(out, "::warning file={name},title=Javanese outside Jogja/Madiun::{}", list.join("; "))?;
        } else {
            writeln!(out, "{name}: {}", list.join("; "))?;
        }
    }
    write!(out, "{total} Surabaya/Semarang form(s) in {checked} Javanese files and rows checked")?;
    if ADVISORY {
        write!(out, ", plus {advisory} advisory (grammar, speech levels, glosses)")?;
    }
    writeln!(out)?;
    if total > 0 && !args.warn {
        anyhow::bail!("use the Mataraman forms in {FILE}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_whole_words_only() {
        let forms: Vec<String> = ["rek", "gak", "yok opo", "opo'o"].map(String::from).to_vec();
        assert_eq!(found("Piye kabare, rek?", &forms), ["rek"]);
        assert_eq!(found("Yok opo kabare?", &forms), Vec::<&str>::new(), "case matters: names stay");
        assert_eq!(found("yok opo, gak popo", &forms), ["gak", "yok opo"]);
        assert_eq!(found("rekan kerja, gakpapa", &forms), Vec::<&str>::new());
        assert_eq!(found("opo'o kok ngono", &forms), ["opo'o"]);
    }

    fn tree() -> crate::testkit::Sandbox {
        let s = crate::testkit::Sandbox::empty();
        s.write(
            FILE,
            "forms:\n  rek: \"mas, mbak\"\n  gak: ora\nallow:\n  j1.u01.l02: a Surabaya character speaks\n  content/radio/jv/r2.yaml: quoted on purpose\n  jv.y:\n    forms: [gak]\n    why: contrasts gak with ora\n",
        );
        s.write(
            "content/lessons/jv/j1.u01.l01.yaml",
            "id: j1.u01.l01\ndialogue:\n  - text: Piye kabare, rek?\n  - text: Aku gak ngerti.\n",
        );
        s.write("content/lessons/jv/j1.u01.l02.yaml", "id: j1.u01.l02\ntext: rek\n");
        s.write("content/radio/jv/r1.yaml", "id: r1\nlines: [Sugeng enjing]\n");
        s.write("content/radio/jv/r2.yaml", "id: r2\nlines: [gak]\n");
        s.write(
            "content/stories/sinetron/e1.yaml",
            "id: e1\nlanguage: jv\nlines: [\"rek, piye?\", ayo rek, 3]\n",
        );
        s.write("content/stories/sinetron/e2.yaml", "id: e2\nlanguage: id\nlines: [gak apa-apa]\n");
        s.write("content/grammar/jv/jv.x.yaml", "id: jv.x\nexamples:\n  - text: Sik, rek.\n");
        s.write("content/grammar/jv/jv.y.yaml", "id: jv.y\nexamples:\n  - text: gak = ora, rek.\n  - gak\n");
        s.write(SPEECH_LEVELS, "{\"id\":\"no\",\"ngoko\":[\"ora\",\"gak\"],\"note\":{\"en\":\"not gak\"}}\n");
        s.write(
            "content/glosses/jv/batch-001.jsonl",
            "{\"word\":\"ora\",\"examples\":[{\"text\":\"Aku gak lunga.\",\"translation\":{\"en\":\"rek\"}}]}\n",
        );
        s
    }

    #[test]
    fn reports_forms_outside_jogja_and_madiun_per_file() {
        let s = tree();
        let mut out = Vec::new();
        let err = report_to(&s.root(), Args { warn: false }, &mut out).unwrap_err();
        assert!(err.to_string().contains("Mataraman"), "{err}");
        let text = crate::testkit::text(out);
        assert_eq!(
            text.lines().collect::<Vec<_>>(),
            [
                "content/lessons/jv/j1.u01.l01.yaml: gak×1 → ora; rek×1 → mas, mbak",
                "content/stories/sinetron/e1.yaml: rek×2 → mas, mbak",
                "content/grammar/jv/jv.x.yaml: rek×1 → mas, mbak",
                "content/grammar/jv/jv.y.yaml: rek×1 → mas, mbak",
                "content/javanese/speech-levels.jsonl:no: gak×1 → ora",
                "content/glosses/jv/batch-001.jsonl:ora: gak×1 → ora",
                "8 Surabaya/Semarang form(s) in 9 Javanese files and rows checked",
            ],
            "allowed files, the forms an entry allows and the Indonesian episode are skipped"
        );

        let mut out = Vec::new();
        report_to(&s.root(), Args { warn: true }, &mut out).unwrap();
        let text = crate::testkit::text(out);
        assert!(
            text.starts_with(
                "::warning file=content/lessons/jv/j1.u01.l01.yaml,title=Javanese outside Jogja/Madiun::gak×1 → ora"
            ),
            "{text}"
        );
        assert!(s.cli(&["dialect"]).is_err());
    }

    #[test]
    fn a_clean_track_passes_and_a_missing_guard_fails() {
        let s = tree();
        s.write(FILE, "forms:\n  cak: mas\n");
        let mut out = Vec::new();
        report_to(&s.root(), Args { warn: false }, &mut out).unwrap();
        assert_eq!(
            crate::testkit::text(out),
            "0 Surabaya/Semarang form(s) in 9 Javanese files and rows checked\n"
        );
        std::fs::remove_file(s.path().join(FILE)).unwrap();
        assert!(run(&s.root(), Args { warn: true }).is_err());
    }

    #[test]
    fn a_forms_entry_needs_a_reason_and_listed_forms() {
        let s = tree();
        for (allow, msg) in [
            ("  jv.y:\n    forms: [gak]\n", "no `why`"),
            ("  jv.y:\n    forms: [ndes]\n    why: x\n", "ndes, which is not under"),
            ("  jv.y:\n    forms: []\n    why: x\n", "lists no forms"),
            ("  jv.y: [gak]\n", "neither a reason"),
        ] {
            s.write(FILE, format!("forms:\n  gak: ora\nallow:\n{allow}"));
            let err = report_to(&s.root(), Args { warn: true }, &mut Vec::new()).unwrap_err();
            assert!(err.to_string().contains(msg), "{allow}: {err}");
        }
    }
}
