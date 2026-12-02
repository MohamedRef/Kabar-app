//! Two level-progression reports (critique 2026-12-01 #7 and #14), for
//! `kabar-tools lint`. Both are advisory: they say where to look, they never
//! fail a build.
//!
//! - **Used before taught**: a word a lesson's target-language text uses
//!   (slides, exercises, dialogue) that a later lesson's `new_words` teaches.
//!   "Known" follows [`crate::coverage`]: a taught phrase, a street or chat
//!   form of a taught word, a plain inflection of a taught root, names,
//!   numbers and the core-exclude list all count. A word never taught at all
//!   is the coverage report's business, not this one's.
//! - **Length by level**: the median length (counted words) of Sinetron
//!   episodes, Radio scripts and lesson dialogues per level. A level whose
//!   median is shorter than the level before it, in the same track, is a dip.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_json::Value;

use crate::coverage::{Item, Track, cast_names, report, tracks, vocabulary};
use crate::{LoadError, yaml_value};

/// One word a lesson uses before the lesson that teaches it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EarlyUse {
    pub word: String,
    /// The lesson that uses it first.
    pub lesson: String,
    /// Its level, e.g. `bipa3`.
    pub level: String,
    /// The lesson whose `new_words` teaches it.
    pub taught_in: String,
    /// Lessons between the first use and the teaching (curriculum order).
    pub gap: usize,
    /// Lessons that use it before it is taught.
    pub uses: usize,
}

/// Target-language text a lesson shows: slide titles, examples and tables,
/// every exercise's target text (wrong build-sentence tiles left out), the
/// dialogue lines.
pub fn lesson_texts(doc: &Value) -> Vec<String> {
    let mut out = Vec::new();
    let mut push = |v: Option<&Value>| match v {
        Some(Value::String(s)) => out.push(s.replace("___", " ")),
        Some(Value::Array(a)) => out.extend(a.iter().filter_map(Value::as_str).map(str::to_owned)),
        _ => {}
    };
    let list = |v: &Value, key: &str| v.get(key).and_then(Value::as_array).cloned().unwrap_or_default();
    for slide in list(doc, "slides") {
        push(slide.get("title"));
        for ex in list(&slide, "examples") {
            push(ex.get("text"));
        }
        if let Some(t) = slide.get("table") {
            for row in list(t, "rows") {
                push(row.get("cells"));
            }
        }
    }
    for ex in list(doc, "exercises") {
        for key in ["question", "text", "sentence", "answer", "answers", "source_text", "title", "sample"] {
            push(ex.get(key));
        }
        if ex.get("type").and_then(Value::as_str) != Some("multiple_choice")
            || ex.get("options").and_then(Value::as_array).is_some_and(|o| !o.is_empty())
        {
            push(ex.get("options"));
        }
        for pair in list(&ex, "pairs") {
            push(pair.get("text"));
        }
    }
    if let Some(d) = doc.get("dialogue") {
        for line in list(d, "lines") {
            push(line.get("text"));
        }
    }
    out
}

/// The first position at or after `from` where `w` is known, if any (known
/// never goes back once true, so a binary search finds it).
fn first_known(t: &Track, w: &str, from: usize) -> Option<usize> {
    let end = t.order.len();
    if from >= end || !t.known(w, end - 1) {
        return None;
    }
    let (mut lo, mut hi) = (from, end - 1);
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if t.known(w, mid) { hi = mid } else { lo = mid + 1 }
    }
    Some(lo)
}

/// Latin names from `content/names.yaml`, lower case, word by word.
fn listed_names(root: &Path) -> BTreeSet<String> {
    let path = root.join(crate::names::NAMES_FILE);
    let Ok(v) = yaml_value(&path) else { return BTreeSet::new() };
    let names = v.get("names").and_then(Value::as_array).cloned().unwrap_or_default();
    names
        .iter()
        .filter_map(|n| n.get("latin").and_then(Value::as_str))
        .flat_map(|l| l.split_whitespace().map(str::to_lowercase).collect::<Vec<_>>())
        .collect()
}

/// Every word used before the lesson that teaches it, first use per lesson
/// and word, in curriculum order.
pub fn early_uses(root: &Path) -> Result<Vec<EarlyUse>, LoadError> {
    let tracks = tracks(root)?;
    let mut names = cast_names(root)?;
    names.extend(listed_names(root));
    let mut out = Vec::new();
    for t in &tracks {
        // Word -> its line in `out`.
        let mut reported: BTreeMap<String, usize> = BTreeMap::new();
        for (pos, id) in t.order.iter().enumerate() {
            let doc = yaml_value(&root.join(format!("content/lessons/{}/{id}.yaml", t.lang)))?;
            let mut seen = BTreeSet::new();
            for text in lesson_texts(&doc) {
                for w in vocabulary(t, &names, pos, &text) {
                    if !seen.insert(w.clone()) || t.known(&w, pos) {
                        continue;
                    }
                    // One line per word: its first early use, and a count.
                    if let Some(&i) = reported.get(&w) {
                        let e: &mut EarlyUse = &mut out[i];
                        e.uses += 1;
                        continue;
                    }
                    let Some(at) = first_known(t, &w, pos + 1) else { continue };
                    reported.insert(w.clone(), out.len());
                    out.push(EarlyUse {
                        level: id.split('.').next().unwrap_or(id).to_owned(),
                        lesson: id.clone(),
                        taught_in: t.order[at].clone(),
                        gap: at - pos,
                        uses: 1,
                        word: w,
                    });
                }
            }
        }
    }
    Ok(out)
}

/// Median counted words per item, by kind and level, with each track's
/// levels in order: `(kind, [(level, items, median)])`.
pub type Lengths = Vec<(&'static str, Vec<(String, usize, f64)>)>;

fn level_of(item: &Item) -> String {
    item.after.split('.').next().unwrap_or(&item.after).to_owned()
}

fn median(mut v: Vec<f64>) -> f64 {
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

/// Lengths of `items` by kind and level.
pub fn lengths_of(items: &[Item]) -> Lengths {
    let mut out = Vec::new();
    for kind in ["sinetron", "radio", "dialogue"] {
        // (track prefix, level index) keeps BIPA before J and each in order.
        let mut by: BTreeMap<(bool, usize, String), Vec<f64>> = BTreeMap::new();
        for i in items.iter().filter(|i| i.kind == kind) {
            let level = level_of(i);
            by.entry((level.starts_with('j'), i.level, level)).or_default().push(i.tokens as f64);
        }
        let rows = by.into_iter().map(|((_, _, level), v)| (level, v.len(), median(v))).collect();
        out.push((kind, rows));
    }
    out
}

/// Every Sinetron, Radio and dialogue length, by kind and level.
pub fn lengths(root: &Path) -> Result<Lengths, LoadError> {
    Ok(lengths_of(&report(root)?))
}

/// Levels whose median is shorter than the level before them in the same
/// track: `(kind, level, median, previous level, its median)`.
pub fn dips(lengths: &Lengths) -> Vec<(&'static str, String, f64, String, f64)> {
    let mut out = Vec::new();
    for (kind, rows) in lengths {
        for pair in rows.windows(2) {
            let ((prev, _, before), (level, _, now)) = (&pair[0], &pair[1]);
            let same_track = prev.starts_with('j') == level.starts_with('j');
            if same_track && now < before {
                out.push((*kind, level.clone(), *now, prev.clone(), *before));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(kind: &'static str, after: &str, level: usize, tokens: usize) -> Item {
        Item {
            id: format!("{kind}.{after}"),
            kind,
            after: after.into(),
            level,
            tokens,
            unknown: Vec::new(),
            raw: Vec::new(),
        }
    }

    #[test]
    fn a_shorter_level_is_a_dip_but_a_new_track_is_not() {
        let items = vec![
            item("radio", "bipa1.u01", 0, 100),
            item("radio", "bipa1.u02", 0, 120),
            item("radio", "bipa2.u01", 1, 90),
            item("radio", "bipa3.u01", 2, 200),
            item("radio", "j1.u01", 0, 50),
            item("radio", "j2.u01", 1, 60),
            item("sinetron", "bipa1.u03", 0, 300),
        ];
        let l = lengths_of(&items);
        let radio = &l.iter().find(|(k, _)| *k == "radio").unwrap().1;
        assert_eq!(radio[0], ("bipa1".to_owned(), 2, 120.0));
        assert_eq!(
            radio.iter().map(|r| r.0.as_str()).collect::<Vec<_>>(),
            ["bipa1", "bipa2", "bipa3", "j1", "j2"]
        );
        let d = dips(&l);
        assert_eq!(d, vec![("radio", "bipa2".to_owned(), 90.0, "bipa1".to_owned(), 120.0)]);
    }

    #[test]
    fn lesson_texts_take_target_text_and_skip_meanings_and_distractors() {
        let doc: Value = serde_json::json!({
            "slides": [{"title": "Selamat pagi", "body": {"en": "Good morning"},
                        "examples": [{"text": "Pagi, Bu!", "en": "Morning!"}]}],
            "exercises": [
                {"type": "fill_blank", "sentence": "Saya ___ nasi.", "answers": ["makan"], "meaning": {"en": "I eat rice"}},
                {"type": "build_sentence", "answer": "Saya minum kopi", "distractors": ["teh"], "source": {"en": "x"}},
                {"type": "multiple_choice", "options_meaning": [{"en": "yes"}], "question": "Sudah?"},
                {"type": "reading", "title": "Hari Minggu", "text": "Anak-anak bermain."},
                {"type": "writing", "sample": "Saya senang."}
            ],
            "dialogue": {"lines": [{"speaker": "A", "text": "Apa kabar?", "en": "How are you?"}]}
        });
        let t = lesson_texts(&doc).join(" | ");
        for want in [
            "Selamat pagi",
            "Pagi, Bu!",
            "Saya   nasi.",
            "makan",
            "Saya minum kopi",
            "Sudah?",
            "Hari Minggu",
            "Anak-anak bermain.",
            "Saya senang.",
            "Apa kabar?",
        ] {
            assert!(t.contains(want), "{want} in {t}");
        }
        for not in ["teh", "Good morning", "I eat rice", "yes"] {
            assert!(!t.contains(not), "{not} in {t}");
        }
    }
}
