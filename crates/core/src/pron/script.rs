//! Phones to Arabic script with full vowel marks (the scheme is in the parent
//! module's doc).

use super::Ph;

const FATHA: char = '\u{064E}';
const DAMMA: char = '\u{064F}';
const KASRA: char = '\u{0650}';
const SUKUN: char = '\u{0652}';
const SHADDA: char = '\u{0651}';
/// The small (dagger) alif above, U+0670.
const DAGGER_ALIF: char = '\u{0670}';

fn letter(p: Ph) -> &'static str {
    match p {
        Ph::B => "ب",
        Ph::P => "پ",
        Ph::T => "ت",
        Ph::D => "د",
        Ph::K => "ك",
        Ph::G => "ج",
        Ph::Glottal => "ء",
        Ph::C => "تْش",
        Ph::J => "دْج",
        Ph::F | Ph::V => "ف",
        Ph::S => "س",
        Ph::Z => "ز",
        Ph::Sy => "ش",
        Ph::Kh => "خ",
        Ph::H => "ه",
        Ph::M => "م",
        Ph::N => "ن",
        Ph::Ng => "نْغ",
        Ph::Ny => "نْي",
        Ph::L => "ل",
        Ph::R => "ر",
        Ph::W => "و",
        Ph::Y => "ي",
        Ph::Dh => "ض",
        Ph::Th => "ط",
        _ => "",
    }
}

/// The vowel after a consonant (or carrier). `glide`: another vowel follows,
/// so i, u, é and o leave their letter to the glide (dia → دِيَا).
fn vowel_marks(v: Ph, glide: bool) -> String {
    match v {
        Ph::A => format!("{FATHA}ا"),
        Ph::I if glide => KASRA.to_string(),
        Ph::I => format!("{KASRA}ي"),
        Ph::U if glide => DAMMA.to_string(),
        Ph::U => format!("{DAMMA}و"),
        Ph::Schwa => KASRA.to_string(),
        Ph::E | Ph::O | Ph::OpenO if glide => FATHA.to_string(),
        Ph::E => format!("{FATHA}ي{SUKUN}"),
        Ph::O => format!("{FATHA}و{SUKUN}"),
        // ɔ: the و carries a small alif (as in الصلوٰة), an o that leans to a.
        Ph::OpenO => format!("{FATHA}و{DAGGER_ALIF}"),
        _ => String::new(),
    }
}

/// Phones → Arabic script with full vowel marks.
pub fn arabic(phones: &[Ph]) -> String {
    arabic_runs(phones).into_iter().map(|r| r.text).collect()
}

/// A stretch of pronunciation. `weak` marks a syllable with the weak e
/// (pepet, ə): a consonant and a bare kasra, shown faded so it is not read as i.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PronRun {
    pub text: String,
    pub weak: bool,
}

/// Phones → Arabic script, split where the weak e starts and ends.
pub fn arabic_runs(phones: &[Ph]) -> Vec<PronRun> {
    let mut runs = Vec::new();
    for (n, seg) in phones.split(|p| *p == Ph::Sep).enumerate() {
        if n > 0 {
            push_run(&mut runs, "-", false);
        }
        arabic_segment(seg, &mut runs);
    }
    runs
}

pub(super) fn push_run(runs: &mut Vec<PronRun>, text: &str, weak: bool) {
    if text.is_empty() {
        return;
    }
    match runs.last_mut() {
        Some(last) if last.weak == weak => last.text.push_str(text),
        _ => runs.push(PronRun { text: text.to_string(), weak }),
    }
}

/// Zero-width joiner: written on both sides of a run boundary inside a word,
/// so the letters stay joined even where a browser shapes each styled span
/// on its own.
pub const ZWJ: char = '\u{200D}';

/// Letters that join on both sides (the rest join only to the letter before
/// them, or not at all).
fn joins_both(c: char) -> bool {
    "بپتثجحخسشصضطظعغفقكلمنهيئ".contains(c)
}

fn joins_before(c: char) -> bool {
    joins_both(c) || "اآأإدذرزوؤ".contains(c)
}

fn is_mark(c: char) -> bool {
    ('\u{064B}'..='\u{0652}').contains(&c) || c == '\u{0670}' || c == ZWJ
}

/// Adds a ZWJ at each run boundary where the letters join.
pub fn join_runs(mut runs: Vec<PronRun>) -> Vec<PronRun> {
    for k in 1..runs.len() {
        let last = runs[k - 1].text.chars().rev().find(|c| !is_mark(*c));
        let first = runs[k].text.chars().find(|c| !is_mark(*c));
        if last.is_some_and(joins_both) && first.is_some_and(joins_before) {
            runs[k - 1].text.push(ZWJ);
            runs[k].text.insert(0, ZWJ);
        }
    }
    runs
}

fn arabic_segment(seg: &[Ph], runs: &mut Vec<PronRun>) {
    let mut k = 0;
    while k < seg.len() {
        let mut s = String::new();
        let p = seg[k];
        let next = seg.get(k + 1).copied();
        if !p.is_vowel() {
            // ng before g or k is a plain n: the g or k is written next, so
            // ŋg is نْج and ŋk is نْك (tanggal → تَانْجَالْ, dengan → دِنْغَانْ).
            let nasal_before_stop = p == Ph::Ng && matches!(next, Some(Ph::G | Ph::K));
            s.push_str(if nasal_before_stop { "ن" } else { letter(p) });
            k += 1;
            if next == Some(p) {
                // Doubled consonant (Allah): one letter with shadda.
                s.push(SHADDA);
                k += 1;
            }
            let weak = seg.get(k) == Some(&Ph::Schwa);
            match seg.get(k).copied() {
                Some(v) if v.is_vowel() => {
                    k += write_vowel(&mut s, seg, k);
                }
                _ => s.push(SUKUN),
            }
            push_run(runs, &s, weak);
            continue;
        }
        // A vowel with no consonant before it needs a carrier.
        if k == 0 {
            if p == Ph::A {
                s.push('آ');
                k += 1;
                k += diphthong(&mut s, seg, k);
                push_run(runs, &s, false);
                continue;
            }
            s.push(match p {
                Ph::I | Ph::Schwa => 'إ',
                _ => 'أ',
            });
        } else {
            let prev = seg[k - 1];
            s.push(match prev {
                Ph::I | Ph::E => 'ي',
                Ph::U | Ph::O | Ph::OpenO => 'و',
                _ => match p {
                    Ph::U | Ph::O | Ph::OpenO => 'ؤ',
                    Ph::A => 'ء',
                    _ => 'ئ',
                },
            });
        }
        let weak = p == Ph::Schwa;
        k += write_vowel(&mut s, seg, k);
        push_run(runs, &s, weak);
    }
}

/// Writes the vowel at `k` (and a final diphthong glide); returns phones used.
fn write_vowel(s: &mut String, seg: &[Ph], k: usize) -> usize {
    let v = seg[k];
    // i before y and u before w lend their letter too (piye → بِيَيْ, nuwun → نُوُونْ).
    let glide =
        seg.get(k + 1).is_some_and(|&n| n.is_vowel() || (v, n) == (Ph::I, Ph::Y) || (v, n) == (Ph::U, Ph::W));
    let is_diphthong = diphthong_at(seg, k);
    // ei (survei): é's own ي is the glide's, so only the fatha is written.
    s.push_str(&vowel_marks(v, (glide && !is_diphthong) || (is_diphthong && v == Ph::E)));
    1 + diphthong(s, seg, k + 1)
}

/// A word-final ai / au / oi / ei is one syllable (pantai, pulau, amboi).
fn diphthong_at(seg: &[Ph], k: usize) -> bool {
    k + 2 == seg.len() && matches!(seg[k], Ph::A | Ph::O | Ph::E) && matches!(seg[k + 1], Ph::I | Ph::U)
}

fn diphthong(s: &mut String, seg: &[Ph], k: usize) -> usize {
    if k >= 1 && diphthong_at(seg, k - 1) {
        s.push(if seg[k] == Ph::I { 'ي' } else { 'و' });
        s.push(SUKUN);
        1
    } else {
        0
    }
}
