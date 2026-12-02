//! `kabar-tools lint`: progression checks from the curriculum critique of
//! 2026-12-01, per level, Indonesian and Javanese.
//!
//! - **Answer position** (#1): where the right option sits in choice items
//!   (multiple choice, listen, fill-in chips, reading questions), as written
//!   and as the player shows it (`kabar_core::lesson::shown_options`). Shown
//!   is what the learner sees: it must stay near chance (`--check` fails a
//!   level more than `POSITION_SLACK` points off). Written is advisory: it
//!   only matters where content is shown unshuffled (exports, reviews of the
//!   YAML).
//! - **Used before taught** (#7): words a lesson uses that a later lesson
//!   teaches (`kabar_content::early`). `--early <level>` lists them.
//! - **Length by level** (#14): median Sinetron, Radio and dialogue length
//!   per level; a level shorter than the one before it is a dip.
//!
//! `--warn` prints GitHub Actions warnings for the written skew outside
//! 25–40%, words used more than `FAR` lessons early, and length dips; it
//! never fails.

use std::collections::BTreeMap;
use std::fs;

use anyhow::{Result, anyhow, bail};
use clap::Args as ClapArgs;
use kabar_content::early::{EarlyUse, Lengths, dips, early_uses, lengths};
use kabar_core::lesson::{answer_positions, parse_lesson, seed_of, shown_options};
use kabar_protocol::lesson::ExerciseKind;

use crate::paths::Root;

#[derive(ClapArgs)]
pub struct Args {
    /// Fail when the shown answer position of a level is far from chance.
    #[arg(long)]
    pub check: bool,
    /// Print GitHub Actions warnings for written answer skew, words used far
    /// ahead of their lesson, and length dips (never fails).
    #[arg(long)]
    pub warn: bool,
    /// List every word this level (e.g. `bipa3`, `j1`) uses before it is taught.
    #[arg(long, value_name = "LEVEL")]
    pub early: Option<String>,
}

/// Points the shown share of "answer first" may stray from chance.
pub const POSITION_SLACK: f64 = 10.0;
/// The written-order band the critique asks for.
const WRITTEN_BAND: (f64, f64) = (25.0, 40.0);
/// Lessons between use and teaching that make an early use worth a warning.
pub const FAR: usize = 20;

/// Answer-position counts for one level.
#[derive(Default, Debug, Clone, PartialEq)]
pub struct Positions {
    /// Choice items (a reading question counts as one).
    pub items: usize,
    /// Items whose right option is written first.
    pub written_first: usize,
    /// Items whose right option is shown first.
    pub shown_first: usize,
    /// Sum of 1/options: the "first" count chance would give.
    pub chance_first: f64,
}

impl Positions {
    fn pct(&self, n: f64) -> f64 {
        if self.items == 0 { 0.0 } else { 100.0 * n / self.items as f64 }
    }
    pub fn written_pct(&self) -> f64 {
        self.pct(self.written_first as f64)
    }
    pub fn shown_pct(&self) -> f64 {
        self.pct(self.shown_first as f64)
    }
    pub fn chance_pct(&self) -> f64 {
        self.pct(self.chance_first)
    }
}

/// Option counts of every choice item in `ex` (a reading has one per question).
fn option_counts(kind: &ExerciseKind) -> Vec<usize> {
    match kind {
        ExerciseKind::Reading { questions, .. } => questions.iter().map(|q| q.options.len()).collect(),
        ExerciseKind::MultipleChoice { options, options_meaning, .. } => {
            vec![options.len().max(options_meaning.len())]
        }
        ExerciseKind::Listen { options, answer: Some(_), .. } => vec![options.len()],
        ExerciseKind::FillBlank { options, .. } if !options.is_empty() => vec![options.len()],
        _ => Vec::new(),
    }
    .into_iter()
    .filter(|&n| n > 1)
    .collect()
}

/// Answer positions per level, from every lesson file. A file the player
/// can't parse is left out (the content checks name it).
pub fn positions(root: &Root) -> Result<BTreeMap<String, Positions>> {
    let mut out: BTreeMap<String, Positions> = BTreeMap::new();
    for lang in ["id", "jv"] {
        let dir = root.path().join("content/lessons").join(lang);
        if !dir.is_dir() {
            continue;
        }
        let mut files: Vec<_> = fs::read_dir(&dir)?.filter_map(|e| e.ok().map(|e| e.path())).collect();
        files.retain(|f| f.extension().is_some_and(|x| x == "yaml"));
        files.sort();
        for f in files {
            let text = fs::read_to_string(&f)?;
            let Ok(lesson) = parse_lesson(&text) else { continue };
            let level = lesson.id.split('.').next().unwrap_or(&lesson.id).to_owned();
            let p = out.entry(level).or_default();
            let seed = seed_of(&lesson.id);
            for ex in &lesson.exercises {
                let counts = option_counts(&ex.kind);
                if counts.is_empty() {
                    continue;
                }
                let shown = shown_options(ex, seed).unwrap_or_else(|| ex.clone());
                let first = |e| answer_positions([e]).first().copied().unwrap_or(0);
                p.items += counts.len();
                p.chance_first += counts.iter().map(|&n| 1.0 / n as f64).sum::<f64>();
                p.written_first += first(ex);
                p.shown_first += first(&shown);
            }
        }
    }
    Ok(out)
}

/// Levels whose shown "answer first" share is far from chance.
pub fn position_breaches(levels: &BTreeMap<String, Positions>) -> Vec<String> {
    levels
        .iter()
        .filter(|(_, p)| p.items >= 20 && (p.shown_pct() - p.chance_pct()).abs() > POSITION_SLACK)
        .map(|(name, p)| {
            format!(
                "{name}: the answer is shown first in {:.1}% of {} choice items; chance is {:.1}% (±{POSITION_SLACK:.0})",
                p.shown_pct(),
                p.items,
                p.chance_pct()
            )
        })
        .collect()
}

pub fn run(root: &Root, args: Args) -> Result<()> {
    report_to(root, args, &mut std::io::stdout().lock())
}

fn early_summary(uses: &[EarlyUse]) -> BTreeMap<String, (usize, usize, usize)> {
    let mut by: BTreeMap<String, (usize, usize, usize)> = BTreeMap::new();
    for u in uses {
        let e = by.entry(u.level.clone()).or_default();
        e.0 += 1;
        e.1 += u.uses;
        e.2 += usize::from(u.gap > FAR);
    }
    by
}

fn write_lengths(out: &mut dyn std::io::Write, lengths: &Lengths) -> Result<()> {
    writeln!(out, "\nmedian words per item (items)")?;
    for (kind, rows) in lengths {
        let cells: Vec<String> = rows.iter().map(|(l, n, m)| format!("{l} {m:.0} ({n})")).collect();
        writeln!(out, "{kind:<9} {}", cells.join(" · "))?;
    }
    Ok(())
}

pub fn report_to(root: &Root, args: Args, out: &mut dyn std::io::Write) -> Result<()> {
    let uses = early_uses(root.path()).map_err(|e| anyhow!("{e}"))?;
    if let Some(level) = &args.early {
        let mut mine: Vec<&EarlyUse> = uses.iter().filter(|u| &u.level == level).collect();
        mine.sort_by(|a, b| b.gap.cmp(&a.gap).then_with(|| a.word.cmp(&b.word)));
        for u in &mine {
            writeln!(
                out,
                "{}\t{}\t{}\t{} lessons early\tuses {}",
                u.word, u.lesson, u.taught_in, u.gap, u.uses
            )?;
        }
        writeln!(out, "{level}: {} words used before the lesson that teaches them", mine.len())?;
        return Ok(());
    }
    let levels = positions(root)?;
    let early = early_summary(&uses);
    writeln!(
        out,
        "{:<6} {:>7} {:>11} {:>9} {:>9} {:>12} {:>9} {:>9}",
        "level",
        "choices",
        "written A%",
        "shown A%",
        "chance %",
        "early words",
        "uses",
        format!(">{FAR} back")
    )?;
    for (name, p) in &levels {
        let (words, n, far) = early.get(name).copied().unwrap_or_default();
        writeln!(
            out,
            "{name:<6} {:>7} {:>10.1}% {:>8.1}% {:>8.1}% {words:>12} {n:>9} {far:>9}",
            p.items,
            p.written_pct(),
            p.shown_pct(),
            p.chance_pct()
        )?;
    }
    let lengths = lengths(root.path()).map_err(|e| anyhow!("{e}"))?;
    write_lengths(out, &lengths)?;
    let dips = dips(&lengths);
    if args.warn {
        for (name, p) in &levels {
            let w = p.written_pct();
            if p.items >= 20 && !(WRITTEN_BAND.0..=WRITTEN_BAND.1).contains(&w) {
                writeln!(
                    out,
                    "::warning title=Answer position::{name}: the answer is written first in {w:.1}% of choice items (shuffled on screen; aim for {:.0}–{:.0}% in the files)",
                    WRITTEN_BAND.0, WRITTEN_BAND.1
                )?;
            }
        }
        for (level, (_, _, far)) in early.iter().filter(|(_, e)| e.2 > 0) {
            writeln!(
                out,
                "::warning title=Used before taught::{level}: {far} words are used more than {FAR} lessons before the lesson that teaches them (kabar-tools lint --early {level})"
            )?;
        }
        for (kind, level, now, prev, before) in &dips {
            writeln!(
                out,
                "::warning title=Length by level::{kind} at {level} is shorter than at {prev} (median {now:.0} words, was {before:.0})"
            )?;
        }
    }
    if args.check {
        let problems = position_breaches(&levels);
        for p in &problems {
            writeln!(out, "{p}")?;
        }
        if !problems.is_empty() {
            bail!("choice answers are shown in a predictable place");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::{Sandbox, text};

    fn report(s: &Sandbox, args: Args) -> String {
        let mut out = Vec::new();
        report_to(&s.root(), args, &mut out).unwrap();
        text(out)
    }

    fn args() -> Args {
        Args { check: false, warn: false, early: None }
    }

    fn content() -> Sandbox {
        let s = Sandbox::with(&["curriculum", "content/freq", "content/cast.yaml", "content/names.yaml"]);
        s.copy_matching("content/lessons/id", &["bipa1.u01", "bipa1.u02", "bipa1.u03"]);
        s.copy_matching("content/lessons/jv", &["j1.u01"]);
        s.copy_matching("content/radio/id", &["radio.bipa1.u01", "radio.bipa1.u02"]);
        s
    }

    #[test]
    fn reports_positions_early_words_and_lengths_per_level() {
        let s = content();
        let r = report(&s, args());
        assert!(r.starts_with("level  choices  written A%"), "{r}");
        let bipa1 = r.lines().find(|l| l.starts_with("bipa1")).unwrap_or_else(|| panic!("{r}"));
        assert!(bipa1.contains('%'), "{bipa1}");
        assert!(r.contains("median words per item") && r.contains("radio "), "{r}");
        // The shown order is near chance for every level, so the check passes.
        let checked = report(&s, Args { check: true, warn: true, ..args() });
        assert!(!checked.contains("shown first in"), "{checked}");
        s.cli(&["lint", "--check"]).unwrap();
        let listed = report(&s, Args { early: Some("bipa1".into()), ..args() });
        assert!(listed.trim_end().ends_with("words used before the lesson that teaches them"), "{listed}");
    }

    #[test]
    fn the_shown_order_breaks_the_written_skew() {
        let s = Sandbox::with(&[]);
        let mut yaml = String::from(
            "schema: kabar.lesson/v1\nid: bipa1.u01.l01\nlanguage: id\ntitle: T\ncan_do: {ar_eg: a, ar: a, en: a}\nexercises:\n",
        );
        for i in 0..40 {
            yaml.push_str(&format!(
                "  - {{id: e{i:02}, type: multiple_choice, question: Apa kabar?, options: [Baik., Pagi., Sore.], answer: 0}}\n"
            ));
        }
        s.write("content/lessons/id/bipa1.u01.l01.yaml", &yaml);
        let levels = positions(&s.root()).unwrap();
        let p = &levels["bipa1"];
        assert_eq!((p.items, p.written_first), (40, 40));
        assert!((p.chance_pct() - 33.3).abs() < 0.1);
        assert!(p.shown_pct() < 60.0, "{p:?}");
        assert!(position_breaches(&levels).is_empty(), "{p:?}");
        // A level shown always first fails the check.
        let stuck = BTreeMap::from([(
            "bipa1".to_owned(),
            Positions { items: 40, written_first: 40, shown_first: 40, chance_first: 13.3 },
        )]);
        assert_eq!(position_breaches(&stuck).len(), 1);
        assert_eq!(
            option_counts(&ExerciseKind::Speaking { text: "x".into(), meaning: Default::default() }),
            Vec::<usize>::new()
        );
    }
}
