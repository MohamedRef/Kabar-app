//! `kabar-tools pron jv`: builds `content/pron/jv.tsv`, the Javanese
//! pronunciation list behind `kabar_core::pron`.
//!
//! The words are the most frequent lemmas the course uses: every gloss lemma
//! (`content/glosses/jv/`) and every lesson's `new_words` (`content/lessons/jv/`),
//! ranked by `content/freq/jv.tsv`. Each row says where its phones came from:
//!
//! - `override`: a hand row of `content/pron/overrides.tsv` (marked spelling).
//! - `jvwiki`: the Javanese Wikipedia dump writes the word with é/è often
//!   enough (`--dump`, default `data/raw/jvwiki-pages-articles.xml.bz2`, fetched
//!   on the Mac by `scripts/fetch-sources.sh jvwiki`). Wikipedia marks the open
//!   e and leaves the weak e plain, so its most used marked spelling settles
//!   every e of the word.
//! - `rules`: the rules alone (with a root's e lent from an override).
//!
//! Corrections go in `overrides.tsv`, never in jv.tsv: a rebuild keeps them.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use kabar_core::lang::Lang as CoreLang;
use kabar_core::pron::{self, PronDict};
use kabar_protocol::content::Lang;

use crate::paths::Root;
use crate::text::fold_jv;

/// A marked spelling counts when it is at least this share of all the
/// word's uses in the dump, and seen at least `MIN_MARKED` times.
const MIN_SHARE: f64 = 0.1;
const MIN_MARKED: u64 = 3;

const HEADER: &str = "\
# Javanese pronunciations: word<TAB>phone codes (kabar_core::pron::Ph::code)<TAB>source.
# Built by `kabar-tools pron jv` (don't hand-edit: correct a word in overrides.tsv,
# then rebuild): the most frequent lemmas of the Javanese glosses and lessons, in
# frequency order (content/freq/jv.tsv). Sources: override (overrides.tsv),
# jvwiki (how Javanese Wikipedia marks é/è, CC BY-SA 4.0), rules (kabar_core::pron).
# Yogyakarta/Madiun pronunciation, unverified until reviewed.
";

pub struct Summary {
    pub words: usize,
    pub by_source: BTreeMap<&'static str, usize>,
    pub path: PathBuf,
}

pub fn build(root: &Root, count: usize, dump: Option<PathBuf>) -> Result<Summary> {
    let lemmas = top_lemmas(root, count)?;
    let read = |rel: &str| fs::read_to_string(root.path().join(rel)).unwrap_or_default();
    let overrides = read("content/pron/overrides.tsv");
    // The list itself is left out, so a rebuild never reads its own output.
    let dict = PronDict::parse(&read("content/pron/id.tsv"), "", &overrides).map_err(anyhow::Error::msg)?;
    let hand: HashSet<&str> = overrides
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.strip_prefix("jv\t")?.split('\t').next())
        .collect();
    let dump = dump.or_else(|| Some(root.raw().join("jvwiki-pages-articles.xml.bz2")).filter(|p| p.exists()));
    let marked = match &dump {
        Some(path) => marked_spellings(path, &lemmas)?,
        None => HashMap::new(),
    };

    let mut out = String::from(HEADER);
    let mut by_source = BTreeMap::new();
    for word in &lemmas {
        let (phones, source) = if hand.contains(word.as_str()) {
            (dict.phones(word, CoreLang::Javanese), "override")
        } else if let Some(m) = marked.get(word) {
            (pron::rule_phones(m, CoreLang::Javanese), "jvwiki")
        } else {
            (dict.phones(word, CoreLang::Javanese), "rules")
        };
        writeln!(out, "{word}\t{}\t{source}", pron::codes(&phones))?;
        *by_source.entry(source).or_default() += 1;
    }
    let path = root.path().join("content/pron/jv.tsv");
    fs::write(&path, out)?;
    Ok(Summary { words: lemmas.len(), by_source, path })
}

/// The course's Javanese lemmas, most frequent first; words missing from
/// the frequency list are left out.
fn top_lemmas(root: &Root, count: usize) -> Result<Vec<String>> {
    let mut words: HashSet<String> = HashSet::new();
    let dir = root.gloss_dir(Lang::Jv);
    for f in files(&dir, "jsonl")? {
        let text = fs::read_to_string(&f).with_context(|| format!("reading {}", f.display()))?;
        for (n, line) in text.lines().enumerate().filter(|(_, l)| !l.trim().is_empty()) {
            let entry: serde_json::Value =
                serde_json::from_str(line).with_context(|| format!("{}:{}", f.display(), n + 1))?;
            words.extend(entry.get("lemma").and_then(|v| v.as_str()).map(str::to_owned));
        }
    }
    for f in files(&root.path().join("content/lessons/jv"), "yaml")? {
        let doc = kabar_content::yaml_value(&f).map_err(|e| anyhow::anyhow!("{e}"))?;
        let new = doc.get("new_words").and_then(|v| v.as_array()).into_iter().flatten();
        words.extend(new.filter_map(|w| w.get("word")?.as_str().map(str::to_owned)));
    }
    let rank: HashMap<String, u32> =
        crate::freq::read_list(&root.freq_list(Lang::Jv))?.into_iter().map(|r| (r.word, r.rank)).collect();
    let mut ranked: Vec<(u32, String)> = words
        .into_iter()
        .map(|w| fold_jv(&w.to_lowercase()))
        .filter(|w| w.split('-').all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_lowercase())))
        .filter_map(|w| Some((*rank.get(&w)?, w)))
        .collect();
    ranked.sort();
    ranked.dedup();
    Ok(ranked.into_iter().take(count).map(|(_, w)| w).collect())
}

fn files(dir: &Path, ext: &str) -> Result<Vec<PathBuf>> {
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut out: Vec<PathBuf> = fs::read_dir(dir)
        .with_context(|| format!("reading {}", dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == ext))
        .collect();
    out.sort();
    Ok(out)
}

/// For each lemma with an e: the dump's most used spelling with é or è,
/// written as an override would be (é/è open, ê weak), when it is common
/// enough to trust.
fn marked_spellings(dump: &Path, lemmas: &[String]) -> Result<HashMap<String, String>> {
    let wanted: HashSet<&str> = lemmas.iter().filter(|w| w.contains('e')).map(String::as_str).collect();
    let counts = crate::wiki::count_words(dump)?;
    Ok(pick_marked(&counts, &wanted))
}

fn pick_marked(counts: &HashMap<String, u64>, wanted: &HashSet<&str>) -> HashMap<String, String> {
    let mut total: HashMap<String, u64> = HashMap::new();
    let mut best: HashMap<String, (u64, String)> = HashMap::new();
    for (word, &n) in counts {
        let folded = fold_jv(word);
        if !wanted.contains(folded.as_str()) {
            continue;
        }
        *total.entry(folded.clone()).or_default() += n;
        if word.contains(['é', 'è']) {
            let slot = best.entry(folded).or_insert((0, String::new()));
            if (n, word) > (slot.0, &slot.1) {
                *slot = (n, word.clone());
            }
        }
    }
    best.into_iter()
        .filter(|(w, (n, _))| *n >= MIN_MARKED && *n as f64 >= MIN_SHARE * total[w] as f64)
        .map(|(w, (_, m))| (w, m.replace('e', "ê")))
        .collect()
}

#[cfg(test)]
mod tests;
