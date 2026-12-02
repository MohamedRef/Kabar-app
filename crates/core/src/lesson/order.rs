//! The order a choice item's options are shown in (critique 2026-12-01 #1).
//!
//! Authors tend to write the right option first, so the written order is
//! never shown: every choice item is reordered from its first showing, fixed
//! by the lesson seed and the exercise id so every device (and a resumed
//! lesson) shows the same order. A retry reorders the shown options again
//! and never leaves the right one where the learner last saw it.
//!
//! Each view is a copy of the exercise whose `answer` index follows its
//! option, so grading the copy is exactly grading the original; nothing
//! recorded (results, mistakes, synced events, saved answers) holds an
//! on-screen position.

use kabar_protocol::lesson::{Exercise, ExerciseKind, ReadingQuestion};

use super::{normalize, seed_of, shuffled, splitmix};

/// Salts, so the first showing, a retry, the tiles and the pair column
/// never share one permutation.
const FIRST: u64 = 3;
const RETRY: u64 = 2;

fn apply<T: Clone>(items: &[T], order: &[usize]) -> Vec<T> {
    order.iter().map(|&i| items[i].clone()).collect()
}

/// Where the option at `answer` lands under `order`.
fn moved(order: &[usize], answer: usize) -> usize {
    order.iter().position(|&i| i == answer).unwrap_or(answer)
}

/// `order`, rotated when it would leave the right option in place.
fn moving(mut order: Vec<usize>, right: Option<usize>) -> Vec<usize> {
    if let Some(r) = right
        && order.get(r) == Some(&r)
    {
        order.rotate_left(1);
    }
    order
}

/// The index of the right option of a choice item (`None`: not a choice
/// item, or a fill-in chip list without an accepted option).
pub fn right_option(ex: &Exercise) -> Option<usize> {
    match &ex.kind {
        ExerciseKind::MultipleChoice { answer, .. } => Some(*answer),
        ExerciseKind::Listen { options, answer, .. } if !options.is_empty() => *answer,
        ExerciseKind::FillBlank { options, answers, .. } if !options.is_empty() => {
            options.iter().position(|o| answers.iter().any(|a| normalize(a) == normalize(o)))
        }
        _ => None,
    }
}

/// How many options a choice item shows (0: not a choice item).
pub fn option_count(ex: &Exercise) -> usize {
    match &ex.kind {
        ExerciseKind::MultipleChoice { options, options_meaning, .. } => {
            options.len().max(options_meaning.len())
        }
        ExerciseKind::Listen { options, .. } | ExerciseKind::FillBlank { options, .. } => options.len(),
        _ => 0,
    }
}

/// A uniform permutation of `0..n` fixed by `seed` (Fisher–Yates). Unlike
/// [`shuffled`] it may keep the written order: excluding it would push a
/// right option written first away from the first place, a cue of its own.
fn uniform(n: usize, seed: u64) -> Vec<usize> {
    let mut idx: Vec<usize> = (0..n).collect();
    let mut state = seed;
    for i in (1..n).rev() {
        let j = (splitmix(&mut state) % (i as u64 + 1)) as usize;
        idx.swap(i, j);
    }
    idx
}

/// `ex` with every option list reordered by `order(n, right, list)`, where
/// `list` numbers the option lists of one exercise (a reading text has one
/// per question). `None` for items without options to pick from.
fn reorder(ex: &Exercise, order: impl Fn(usize, Option<usize>, u64) -> Vec<usize>) -> Option<Exercise> {
    use ExerciseKind as K;
    let mut out = ex.clone();
    match &mut out.kind {
        K::MultipleChoice { options, options_meaning, answer, .. } => {
            let n = options.len().max(options_meaning.len());
            if n < 2 {
                return None;
            }
            let o = order(n, Some(*answer), 0);
            if options.len() == n {
                *options = apply(options, &o);
            }
            if options_meaning.len() == n {
                *options_meaning = apply(options_meaning, &o);
            }
            *answer = moved(&o, *answer);
        }
        K::Listen { options, answer, .. } if options.len() > 1 => {
            let o = order(options.len(), *answer, 0);
            *options = apply(options, &o);
            *answer = answer.map(|a| moved(&o, a));
        }
        // Graded by the picked text, so only the order changes.
        K::FillBlank { options, .. } if options.len() > 1 => {
            let o = order(options.len(), right_option(ex), 0);
            *options = apply(options, &o);
        }
        K::Reading { questions, .. } if questions.iter().any(|q| q.options.len() > 1) => {
            for (k, q) in questions.iter_mut().enumerate() {
                let ReadingQuestion { options, answer, .. } = q;
                if options.len() < 2 {
                    continue;
                }
                let o = order(options.len(), Some(*answer), k as u64 + 1);
                *options = apply(options, &o);
                *answer = moved(&o, *answer);
            }
        }
        _ => return None,
    }
    Some(out)
}

/// A choice item as it is first shown: its options in an order fixed by
/// `seed` and the exercise id: every order is equally likely, so where the
/// author put the right option says nothing. `None` for items
/// without options to pick from (shown as written).
pub fn shown_options(ex: &Exercise, seed: u64) -> Option<Exercise> {
    let base = seed ^ seed_of(&ex.id);
    reorder(ex, |n, _, list| uniform(n, base ^ FIRST ^ list.wrapping_mul(0x9e37_79b9)))
}

/// A missed choice item coming back as a retry: the first showing's options
/// in another order, with the right one moved away from where it was shown,
/// so a remembered position isn't the answer. Fixed by `seed` and the
/// exercise id, so a resumed lesson shows the same order. `None` for items
/// without options to pick from.
pub fn retry_options(ex: &Exercise, seed: u64) -> Option<Exercise> {
    let first = shown_options(ex, seed)?;
    let base = seed ^ seed_of(&ex.id);
    reorder(&first, |n, right, list| {
        moving(shuffled(n, base ^ RETRY ^ list.wrapping_mul(0x9e37_79b9)), right)
    })
}

/// Share of choice items whose right option is at each position (0 = the
/// first, "A"), over `items` as given. Positions past the longest list are
/// left out. For the content check of authored order and the shown one.
pub fn answer_positions<'a>(items: impl IntoIterator<Item = &'a Exercise>) -> Vec<usize> {
    let mut counts = Vec::new();
    for ex in items {
        let mut add = |i: usize| {
            if counts.len() <= i {
                counts.resize(i + 1, 0);
            }
            counts[i] += 1;
        };
        match &ex.kind {
            ExerciseKind::Reading { questions, .. } => {
                questions.iter().filter(|q| q.options.len() > 1).for_each(|q| add(q.answer))
            }
            _ if option_count(ex) > 1 => {
                if let Some(r) = right_option(ex) {
                    add(r);
                }
            }
            _ => {}
        }
    }
    counts
}
