//! Pronunciation in Arabic script (تعريب النطق) for Indonesian and Javanese.
//!
//! Words become phones first, then Arabic letters with full vowel marks, so
//! an Egyptian reader can say a word before hearing it. Arabic letters only,
//! with one extra: پ for p (Mohamed, 2026-12-02, after the 2026-12-01
//! critique; before that p was ب, so pagi and bagi looked the same). The
//! scheme:
//!
//! - every full vowel is a mark plus a letter: a `ـَا`, i `ـِي`, u `ـُو`.
//!   The letter only names the vowel; Indonesian vowels are short.
//! - é is `ـَيْ` and o is `ـَوْ`, read the way Egyptian Arabic reads بَيْت
//!   (bēt) and يَوْم (yōm).
//! - the weak e (pepet, ə) is a bare kasra, nothing after it. Its syllable is
//!   a `weak` run (`PronRun`), which the app shows faded so it is not read
//!   as i (besar بِسَارْ, not bisar).
//! - letters read the Egyptian way: g is `ج` (the Egyptian g), and j is `دْج`
//!   (as Egyptians write "bridge" بريدج). Sounds Arabic lacks get one fixed
//!   spelling each: p `پ`, c `تْش`, ny `نْي`, and ng (ŋ) `نْغ`, the base of
//!   Jawi ڠ, which an Egyptian never reads as a hard g. ŋ before g or k is a
//!   plain `ن`, so ngg (ŋg) is `نْج` and nk is `نْك`: dengan دِنْغَانْ is not
//!   tanggal تَانْجَالْ.
//! - a final or pre-consonant k is a glottal stop, written `ء`.
//! - Javanese dh/th are `ض`/`ط`.
//! - Javanese ɔ (the open o) is `ـَوٰ`: the و carries a small alif instead of
//!   a sukun, the way الصلوٰة writes an a with و. It is the a of a final open
//!   syllable and the a before it (apa → أَوٰپَوٰ, kanca), and the letter o in a
//!   closed syllable, before i or u, or before a final ɔ or a closed final è
//!   (wong, kopi, ora, ngomong; `open_o`). Every other o stays `ـَوْ` (loro,
//!   kowé), so lara (sick) and loro (two) differ on the page. Chat spellings
//!   that write ɔ as o (opo, iso) are overrides with ò.
//!
//! Indonesian spelling is regular except for e (ə or é) and some k (k or ʔ).
//! Those come from a pronunciation lexicon (`content/pron/id.tsv`, from
//! g2p_id, Apache-2.0) and hand overrides (`content/pron/overrides.tsv`, which
//! also hold the names, months and loanwords g2p_id lacks: Indonesia, Mesir,
//! Desember); words outside both fall back to the rules, borrowing the
//! e-pattern of a known root when the word is an affixed form of it
//! (kesorean ← sore). Javanese has the same three layers: overrides, then
//! `content/pron/jv.tsv` (the ~1,000 most frequent lemmas the course uses,
//! built by `kabar-tools pron jv`), then the rules (a final e, and an e in a
//! closed final syllable, are open: kowé, yèn). All of it stays unverified.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::lang::Lang;
use script::push_run;

mod script;

pub use script::{PronRun, ZWJ, arabic, arabic_runs, join_runs};

/// One sound. `Sep` joins the halves of a reduplication (anak-anak).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ph {
    A,
    I,
    U,
    /// é / è: the open e of "sore".
    E,
    /// ə: the weak e (pepet) of "besar".
    Schwa,
    O,
    /// ɔ: Javanese open o, also written a (apa = ɔpɔ).
    OpenO,
    B,
    P,
    T,
    D,
    K,
    G,
    Glottal,
    /// c, tʃ.
    C,
    /// j, dʒ.
    J,
    F,
    V,
    S,
    Z,
    /// sy, ʃ.
    Sy,
    /// kh, x.
    Kh,
    H,
    M,
    N,
    Ng,
    Ny,
    L,
    R,
    W,
    /// y, the glide j.
    Y,
    /// Javanese dh.
    Dh,
    /// Javanese th.
    Th,
    Sep,
}

/// One character per phone, as stored in `content/pron/id.tsv`.
const CODES: &[(Ph, char)] = &[
    (Ph::A, 'a'),
    (Ph::I, 'i'),
    (Ph::U, 'u'),
    (Ph::E, 'e'),
    (Ph::Schwa, 'ə'),
    (Ph::O, 'o'),
    (Ph::OpenO, 'ɔ'),
    (Ph::B, 'b'),
    (Ph::P, 'p'),
    (Ph::T, 't'),
    (Ph::D, 'd'),
    (Ph::K, 'k'),
    (Ph::G, 'g'),
    (Ph::Glottal, 'ʔ'),
    (Ph::C, 'c'),
    (Ph::J, 'j'),
    (Ph::F, 'f'),
    (Ph::V, 'v'),
    (Ph::S, 's'),
    (Ph::Z, 'z'),
    (Ph::Sy, 'ʃ'),
    (Ph::Kh, 'x'),
    (Ph::H, 'h'),
    (Ph::M, 'm'),
    (Ph::N, 'n'),
    (Ph::Ng, 'ŋ'),
    (Ph::Ny, 'ɲ'),
    (Ph::L, 'l'),
    (Ph::R, 'r'),
    (Ph::W, 'w'),
    (Ph::Y, 'y'),
    (Ph::Dh, 'ɖ'),
    (Ph::Th, 'ʈ'),
    (Ph::Sep, '-'),
];

impl Ph {
    pub fn is_vowel(self) -> bool {
        matches!(self, Ph::A | Ph::I | Ph::U | Ph::E | Ph::Schwa | Ph::O | Ph::OpenO)
    }

    pub fn code(self) -> char {
        CODES.iter().find(|(p, _)| *p == self).map(|(_, c)| *c).expect("every phone has a code")
    }

    pub fn from_code(c: char) -> Option<Self> {
        CODES.iter().find(|(_, k)| *k == c).map(|(p, _)| *p)
    }

    /// Reads one IPA token as written by g2p_id (`tʃ`, `dʒ`, `ɡ`, `j` …).
    pub fn from_ipa(token: &str) -> Option<Self> {
        match token {
            "tʃ" => Some(Ph::C),
            "dʒ" => Some(Ph::J),
            "j" => Some(Ph::Y),
            "ɡ" => Some(Ph::G),
            _ => {
                let mut chars = token.chars();
                let c = chars.next()?;
                if chars.next().is_some() || matches!(c, 'c' | 'y') {
                    return None;
                }
                Self::from_code(c)
            }
        }
    }
}

/// Phones as their one-character codes ("besar" → "bəsar").
pub fn codes(phones: &[Ph]) -> String {
    phones.iter().map(|p| p.code()).collect()
}

fn parse_codes(s: &str) -> Option<Vec<Ph>> {
    s.chars().map(Ph::from_code).collect()
}

/// The pronunciation dictionary: the Indonesian and Javanese lexicons plus
/// hand overrides.
#[derive(Default)]
pub struct PronDict {
    id: HashMap<String, Vec<Ph>>,
    /// The Javanese list (`content/pron/jv.tsv`, unverified).
    jv: HashMap<String, Vec<Ph>>,
    /// Hand overrides, as marked spellings (soré, dèrèng, ma'af).
    overrides: HashMap<(bool, String), String>,
}

const ID_LEXICON: &str = include_str!("../../../content/pron/id.tsv");
const JV_LEXICON: &str = include_str!("../../../content/pron/jv.tsv");
const OVERRIDES: &str = include_str!("../../../content/pron/overrides.tsv");

impl PronDict {
    /// The dictionary built into the app.
    pub fn builtin() -> &'static Self {
        static DICT: OnceLock<PronDict> = OnceLock::new();
        DICT.get_or_init(|| Self::parse(ID_LEXICON, JV_LEXICON, OVERRIDES).expect("content/pron is valid"))
    }

    /// `id_lexicon`, `jv_lexicon`: `word<TAB>codes[<TAB>source]` lines.
    /// `overrides`: `lang<TAB>word<TAB>marked spelling[<TAB>note]` lines, lang
    /// `id` or `jv`. `#` starts a comment line.
    pub fn parse(id_lexicon: &str, jv_lexicon: &str, overrides: &str) -> Result<Self, String> {
        let mut dict = Self {
            id: parse_lexicon("id.tsv", id_lexicon)?,
            jv: parse_lexicon("jv.tsv", jv_lexicon)?,
            ..Self::default()
        };
        for (n, line) in data_lines(overrides) {
            let cols: Vec<&str> = line.split('\t').collect();
            let [lang, word, marked, ..] = cols[..] else {
                return Err(format!("overrides.tsv:{n}: expected lang<TAB>word<TAB>spelling"));
            };
            let jv = match lang {
                "id" => false,
                "jv" => true,
                _ => return Err(format!("overrides.tsv:{n}: lang must be id or jv, not {lang:?}")),
            };
            if fold(marked) != word {
                return Err(format!("overrides.tsv:{n}: {marked:?} is not a marked spelling of {word:?}"));
            }
            if dict.overrides.insert((jv, word.to_string()), marked.to_string()).is_some() {
                return Err(format!("overrides.tsv:{n}: duplicate {lang} word {word:?}"));
            }
        }
        Ok(dict)
    }

    /// The phones of one word. Javanese uses the Javanese rules; every other
    /// language (proper names included) the Indonesian ones.
    pub fn phones(&self, word: &str, lang: Lang) -> Vec<Ph> {
        let jv = lang == Lang::Javanese;
        let word = word.trim_matches(|c: char| !c.is_alphabetic()).to_lowercase();
        if word.is_empty() {
            return Vec::new();
        }
        if let Some(marked) = self.overrides.get(&(jv, word.clone())) {
            return rules(marked, jv, &HashMap::new());
        }
        if let Some(p) = self.lexicon(jv).get(&word) {
            return p.clone();
        }
        if word.contains('-') {
            let mut out = Vec::new();
            for (k, part) in word.split('-').filter(|p| !p.is_empty()).enumerate() {
                if k > 0 {
                    out.push(Ph::Sep);
                }
                out.extend(self.phones(part, lang));
            }
            return out;
        }
        rules(&word, jv, &self.root_e_pattern(&word, jv))
    }

    fn lexicon(&self, jv: bool) -> &HashMap<String, Vec<Ph>> {
        if jv { &self.jv } else { &self.id }
    }

    /// The words of the Javanese list, for checks.
    pub fn javanese_words(&self) -> impl Iterator<Item = &str> {
        self.jv.keys().map(String::as_str)
    }

    /// The word in Arabic script with full vowel marks.
    pub fn word(&self, word: &str, lang: Lang) -> String {
        arabic(&self.phones(word, lang))
    }

    /// A phrase or sentence: words transliterated, punctuation turned Arabic
    /// (، ؟ ؛), everything else kept.
    pub fn text(&self, text: &str, lang: Lang) -> String {
        self.text_runs(text, lang).into_iter().map(|r| r.text).collect()
    }

    /// `text`, split into runs so the weak e can be styled (see `PronRun`).
    /// No ZWJ yet: `join_runs` adds them for display.
    pub fn text_runs(&self, text: &str, lang: Lang) -> Vec<PronRun> {
        let mut out = Vec::new();
        let mut word = String::new();
        let chars: Vec<char> = text.chars().collect();
        for (k, &c) in chars.iter().enumerate() {
            let inner = matches!(c, '-' | '\'' | '’')
                && !word.is_empty()
                && chars.get(k + 1).is_some_and(|n| n.is_alphabetic());
            if c.is_alphabetic() || inner {
                word.push(c);
                continue;
            }
            if !word.is_empty() {
                self.word_runs(&word, lang, &mut out);
                word.clear();
            }
            let p = match c {
                ',' => '،',
                '?' => '؟',
                ';' => '؛',
                c => c,
            };
            push_run(&mut out, &p.to_string(), false);
        }
        if !word.is_empty() {
            self.word_runs(&word, lang, &mut out);
        }
        out
    }

    fn word_runs(&self, word: &str, lang: Lang, out: &mut Vec<PronRun>) {
        for r in arabic_runs(&self.phones(word, lang)) {
            push_run(out, &r.text, r.weak);
        }
    }

    /// For an affixed word missing from the lexicon: the é/ə of each `e`
    /// letter inside the longest known root (char index → phone).
    fn root_e_pattern(&self, word: &str, jv: bool) -> HashMap<usize, Ph> {
        let chars: Vec<char> = word.chars().collect();
        let mut best: Option<(usize, Vec<Ph>)> = None;
        for (start, root) in root_candidates(&chars, jv) {
            let root_str: String = root.iter().collect();
            if root.len() < 3 || best.as_ref().is_some_and(|(_, b)| b.len() >= root.len()) {
                continue;
            }
            let phones = if let Some(marked) = self.overrides.get(&(jv, root_str.clone())) {
                rules(marked, jv, &HashMap::new())
            } else if let Some(p) = self.lexicon(jv).get(&root_str) {
                p.clone()
            } else {
                continue;
            };
            let es: Vec<Ph> = phones.into_iter().filter(|p| matches!(p, Ph::E | Ph::Schwa)).collect();
            let letters = root.iter().filter(|c| **c == 'e').count();
            if es.len() == letters {
                best = Some((start, es));
            }
        }
        let mut out = HashMap::new();
        if let Some((start, es)) = best {
            let positions = (start..chars.len()).filter(|&i| chars[i] == 'e');
            for (i, p) in positions.zip(es) {
                out.insert(i, p);
            }
        }
        out
    }
}

/// `word<TAB>codes[<TAB>source]` lines; `file` names them in errors.
fn parse_lexicon(file: &str, text: &str) -> Result<HashMap<String, Vec<Ph>>, String> {
    let mut out = HashMap::new();
    for (n, line) in data_lines(text) {
        let mut cols = line.split('\t');
        let (Some(word), Some(code)) = (cols.next(), cols.next()) else {
            return Err(format!("{file}:{n}: expected word<TAB>codes"));
        };
        let phones = parse_codes(code).ok_or(format!("{file}:{n}: unknown phone code in {code:?}"))?;
        if out.insert(word.to_string(), phones).is_some() {
            return Err(format!("{file}:{n}: duplicate word {word:?}"));
        }
    }
    Ok(out)
}

fn data_lines(s: &str) -> impl Iterator<Item = (usize, &str)> {
    s.lines()
        .enumerate()
        .map(|(i, l)| (i + 1, l.trim_end()))
        .filter(|(_, l)| !l.is_empty() && !l.starts_with('#'))
}

/// Strips the marks a marked spelling may carry: é è ê → e, ò â → o a, ' dropped.
fn fold(marked: &str) -> String {
    marked
        .chars()
        .filter(|c| !matches!(c, '\'' | '’'))
        .map(|c| match c {
            'é' | 'è' | 'ê' => 'e',
            'ò' => 'o',
            'â' => 'a',
            c => c,
        })
        .collect()
}

const ID_PREFIXES: &[&str] = &[
    "memper", "diper", "menge", "penge", "meng", "meny", "peng", "peny", "mem", "men", "pem", "pen", "ber",
    "ter", "per", "me", "pe", "be", "te", "di", "ke", "se",
];
const ID_SUFFIXES: &[&str] =
    &["kannya", "annya", "inya", "kan", "nya", "lah", "kah", "pun", "an", "ku", "mu", "i"];
const JV_PREFIXES: &[&str] = &["dipun", "ka", "di", "ke", "sa", "pa", "ng", "ny", "m", "n"];
const JV_SUFFIXES: &[&str] =
    &["ake", "aken", "kake", "ke", "ne", "e", "an", "en", "na", "a", "i", "mu", "ku"];

/// Every (start index, root) the word could be built on, the word itself
/// included. Nasal replacement is undone (menulis → tulis, at the same start).
fn root_candidates(chars: &[char], jv: bool) -> Vec<(usize, Vec<char>)> {
    let (prefixes, suffixes) = if jv { (JV_PREFIXES, JV_SUFFIXES) } else { (ID_PREFIXES, ID_SUFFIXES) };
    let word: String = chars.iter().collect();
    let mut out = Vec::new();
    let mut heads: Vec<usize> = vec![0];
    heads.extend(prefixes.iter().filter(|p| word.starts_with(*p)).map(|p| p.chars().count()));
    let mut tails: Vec<usize> = vec![chars.len()];
    tails.extend(suffixes.iter().filter(|s| word.ends_with(*s)).map(|s| chars.len() - s.chars().count()));
    for &h in &heads {
        for &t in &tails {
            if h + 2 >= t {
                continue;
            }
            let core = &chars[h..t];
            out.push((h, core.to_vec()));
            // meN-/peN- + vowel: the root's first consonant was dropped.
            if h > 0 && core.first().is_some_and(|c| "aiueo".contains(*c)) {
                let nasal = &word[..word.char_indices().nth(h).map_or(word.len(), |(i, _)| i)];
                let lost = if nasal.ends_with("ng") || (jv && nasal == "ng") {
                    Some('k')
                } else if nasal.ends_with("ny") {
                    Some('s')
                } else if nasal.ends_with('m') {
                    Some('p')
                } else if nasal.ends_with('n') {
                    Some('t')
                } else {
                    None
                };
                if let Some(l) = lost {
                    let mut r = vec![l];
                    r.extend_from_slice(core);
                    // The restored letter sits before `h`; e letters start at `h`.
                    out.push((h.saturating_sub(1), r));
                }
            }
        }
    }
    out
}

/// Javanese o (a plain `o` letter) is ɔ in a closed syllable (wong,
/// pondhok), in an open syllable before i or u (kopi), and in an open syllable
/// before a final ɔ or a closed final è (ora, ngomong, golèk): the mid vowels
/// of a word agree with a lax final. Elsewhere it stays o (loro, bojo, kowé).
/// Right to left, so a penult sees its final already settled.
fn open_o(out: &mut [Ph], plain_o: &[usize]) {
    for k in (0..out.len()).rev() {
        if out[k] != Ph::O || !plain_o.contains(&k) {
            continue;
        }
        let rest: Vec<Ph> = out[k + 1..].iter().take_while(|p| **p != Ph::Sep).copied().collect();
        let cons = rest.iter().take_while(|p| !p.is_vowel()).count();
        let open = match rest.get(cons) {
            // A closed final syllable (wong, isoh).
            None => cons == 0,
            // One consonant, or a consonant and r, l, y or w, starts the next syllable.
            Some(_) => cons <= 1 || (cons == 2 && matches!(rest[1], Ph::R | Ph::L | Ph::Y | Ph::W)),
        };
        let lax_final = |v: usize| {
            let tail = &rest[v + 1..];
            tail.iter().all(|p| !p.is_vowel())
                && (rest[v] == Ph::OpenO || (rest[v] == Ph::E && !tail.is_empty()))
        };
        let next = rest.get(cons).copied();
        if !open || (cons > 0 && (matches!(next, Some(Ph::I | Ph::U)) || lax_final(cons))) {
            out[k] = Ph::OpenO;
        }
    }
}

/// The rules alone, without lexicon or overrides: what a word would get if
/// nobody had listed it. `kabar-tools pron import` keeps only lexicon entries
/// the rules get wrong (or that carry an e a root lookup may need).
pub fn rule_phones(word: &str, lang: Lang) -> Vec<Ph> {
    rules(&word.to_lowercase(), lang == Lang::Javanese, &HashMap::new())
}

fn is_vowel_letter(c: char) -> bool {
    "aiueoéèêòâ".contains(c)
}

/// Spelling → phones. `forced_e` fixes the vowel of plain `e` letters by
/// char index; the rest follow the rules.
fn rules(word: &str, jv: bool, forced_e: &HashMap<usize, Ph>) -> Vec<Ph> {
    let chars: Vec<char> = word.to_lowercase().chars().collect();
    let mut out: Vec<Ph> = Vec::new();
    let mut open_e: Vec<usize> = Vec::new();
    let mut plain_a: Vec<usize> = Vec::new();
    let mut plain_o: Vec<usize> = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied();
        let mut step = 1;
        let ph = match (c, next) {
            ('a', _) => {
                plain_a.push(out.len());
                Some(Ph::A)
            }
            ('â', _) => Some(Ph::A),
            ('i', _) => Some(Ph::I),
            ('u', _) => Some(Ph::U),
            ('o', _) => {
                plain_o.push(out.len());
                Some(Ph::O)
            }
            ('ò', _) => Some(Ph::OpenO),
            ('é' | 'è', _) => Some(Ph::E),
            ('ê', _) => Some(Ph::Schwa),
            ('e', _) => match forced_e.get(&i) {
                Some(p) => Some(*p),
                None => {
                    open_e.push(out.len());
                    Some(Ph::Schwa)
                }
            },
            ('n', Some('g')) => {
                step = 2;
                Some(Ph::Ng)
            }
            ('n', Some('y')) if chars.get(i + 2).is_some_and(|c| is_vowel_letter(*c)) => {
                step = 2;
                Some(Ph::Ny)
            }
            ('s', Some('y')) if chars.get(i + 2).is_some_and(|c| is_vowel_letter(*c)) => {
                step = 2;
                Some(Ph::Sy)
            }
            ('k', Some('h')) => {
                step = 2;
                Some(Ph::Kh)
            }
            ('d', Some('h')) => {
                step = 2;
                Some(if jv { Ph::Dh } else { Ph::D })
            }
            ('t', Some('h')) => {
                step = 2;
                Some(if jv { Ph::Th } else { Ph::T })
            }
            ('g', Some('h')) => {
                step = 2;
                Some(Ph::G)
            }
            ('p', Some('h')) => {
                step = 2;
                Some(Ph::F)
            }
            ('c', Some('h')) => {
                step = 2;
                Some(Ph::C)
            }
            ('x', _) => {
                if i > 0 {
                    out.push(Ph::K);
                }
                Some(Ph::S)
            }
            ('b', _) => Some(Ph::B),
            ('p', _) => Some(Ph::P),
            ('t', _) => Some(Ph::T),
            ('d', _) => Some(Ph::D),
            ('k' | 'q', _) => Some(Ph::K),
            ('g', _) => Some(Ph::G),
            ('c', _) => Some(Ph::C),
            ('j', _) => Some(Ph::J),
            ('f', _) => Some(Ph::F),
            ('v', _) => Some(Ph::V),
            ('s', _) => Some(Ph::S),
            ('z', _) => Some(Ph::Z),
            ('h', _) => Some(Ph::H),
            ('m', _) => Some(Ph::M),
            ('n', _) => Some(Ph::N),
            ('l', _) => Some(Ph::L),
            ('r', _) => Some(Ph::R),
            ('w', _) => Some(Ph::W),
            ('y', _) => Some(Ph::Y),
            ('\'' | '’', _) => Some(Ph::Glottal),
            ('-', _) => Some(Ph::Sep),
            _ => None,
        };
        out.extend(ph);
        i += step;
    }

    let seg_end = |out: &[Ph], k: usize| out.get(k + 1).is_none_or(|p| *p == Ph::Sep);
    // A final e is open (soré, kowé), except the ə of -isme. In Javanese an e
    // in a closed final syllable is open too (kabèh, yèn, ombèn), except the
    // ə of krama -aken; the words that keep ə there (sênêng, mbotên, wontên)
    // are overrides.
    let long = chars.len() > 2;
    let isme = word.ends_with("isme");
    let last_e = open_e.last().copied();
    let aken = word.ends_with("aken");
    for &k in &open_e {
        let final_e = seg_end(&out, k) && long && !isme;
        let closed_final = jv
            && !(aken && Some(k) == last_e)
            && out.get(k + 1).is_some_and(|p| !p.is_vowel() && *p != Ph::Sep)
            && out[k + 1..].iter().take_while(|p| **p != Ph::Sep).all(|p| !p.is_vowel());
        if final_e || closed_final {
            out[k] = Ph::E;
        }
    }
    // Javanese a in a final open syllable is ɔ, and so is an a just before it.
    if jv {
        let mut k = 0;
        while k < out.len() {
            if out[k] == Ph::A && plain_a.contains(&k) && seg_end(&out, k) {
                out[k] = Ph::OpenO;
                let prev_vowel = (0..k).rev().take_while(|&j| out[j] != Ph::Sep).find(|&j| out[j].is_vowel());
                if let Some(j) = prev_vowel.filter(|&j| out[j] == Ph::A && plain_a.contains(&j)) {
                    out[j] = Ph::OpenO;
                }
            }
            k += 1;
        }
        open_o(&mut out, &plain_o);
    }
    // k after a vowel and before a consonant or the end is a glottal stop
    // (tidak, rakyat), except before s, r, l (taksi, sakral).
    for k in 0..out.len() {
        if out[k] != Ph::K || k == 0 || !out[k - 1].is_vowel() {
            continue;
        }
        match out.get(k + 1) {
            None | Some(Ph::Sep) => out[k] = Ph::Glottal,
            Some(n) if !n.is_vowel() && !matches!(n, Ph::S | Ph::R | Ph::L) => out[k] = Ph::Glottal,
            _ => {}
        }
    }
    // Two equal vowels are split by a glottal stop (maaf = ma'af).
    let mut k = 1;
    while k < out.len() {
        if out[k].is_vowel() && out[k] == out[k - 1] {
            out.insert(k, Ph::Glottal);
            k += 1;
        }
        k += 1;
    }
    out
}

#[cfg(test)]
mod tests;
