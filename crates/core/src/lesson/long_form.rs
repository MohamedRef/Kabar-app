//! Upper-level exercise kinds (critique 2026-12-01, high-level text and
//! output): a long reading with several questions, writing with a model
//! answer and a self-check list, and a free speaking prompt. Their shape
//! rules and grading live here so `lesson.rs` only dispatches.

use kabar_protocol::lesson::{Localized, ReadingQuestion};

use super::{Answer, Grade, Validator};

/// Questions one reading text carries.
pub const READING_QUESTIONS: std::ops::RangeInclusive<usize> = 2..=6;
/// Points in a self-check list.
pub const CHECKLIST_POINTS: std::ops::RangeInclusive<usize> = 2..=6;

/// Words in `text`, as the writing box counts them.
pub fn word_count(text: &str) -> usize {
    text.split_whitespace().filter(|w| w.chars().any(char::is_alphanumeric)).count()
}

impl Validator {
    pub(super) fn reading(
        &mut self,
        p: &str,
        text: &str,
        meaning: Option<&Localized>,
        qs: &[ReadingQuestion],
    ) {
        if text.trim().is_empty() {
            self.issue(p, "empty text");
        }
        if let Some(m) = meaning {
            self.localized(&format!("{p}.meaning"), m);
        }
        if !READING_QUESTIONS.contains(&qs.len()) {
            self.issue(p, format!("{} questions; use 2–6", qs.len()));
        }
        for (i, q) in qs.iter().enumerate() {
            let qp = format!("{p}.questions[{i}]");
            self.localized(&format!("{qp}.question"), &q.question);
            if !(2..=4).contains(&q.options.len()) {
                self.issue(&qp, format!("{} options; use 2–4 (keys 1–4)", q.options.len()));
            }
            for (j, o) in q.options.iter().enumerate() {
                self.localized(&format!("{qp}.options[{j}]"), o);
            }
            let ens: Vec<String> = q.options.iter().map(|o| o.en.clone()).collect();
            self.unique(&qp, &ens);
            if q.answer >= q.options.len() {
                self.issue(&qp, format!("answer {} is out of range", q.answer));
            }
        }
    }

    pub(super) fn open_task(
        &mut self,
        p: &str,
        prompt: &Localized,
        sample: &str,
        sample_meaning: Option<&Localized>,
        checklist: &[Localized],
    ) {
        self.localized(&format!("{p}.prompt"), prompt);
        if sample.trim().is_empty() {
            self.issue(p, "needs a sample answer");
        }
        if let Some(m) = sample_meaning {
            self.localized(&format!("{p}.sample_meaning"), m);
        }
        if !CHECKLIST_POINTS.contains(&checklist.len()) {
            self.issue(p, format!("{} self-check points; use 2–6", checklist.len()));
        }
        for (i, c) in checklist.iter().enumerate() {
            self.localized(&format!("{p}.checklist[{i}]"), c);
        }
    }
}

/// A reading is right when every question is.
pub(super) fn grade_reading(questions: &[ReadingQuestion], answer: &Answer) -> Grade {
    match answer {
        Answer::Choices(picks)
            if picks.len() == questions.len() && questions.iter().zip(picks).all(|(q, p)| q.answer == *p) =>
        {
            Grade::Correct
        }
        _ => Grade::Wrong,
    }
}

/// Writing is compared with the model answer by the learner (the self-check
/// list), like an open translation: [`Grade::NeedsReview`], then
/// `Player::self_assess`.
pub(super) fn grade_writing(answer: &Answer) -> Grade {
    match answer {
        Answer::Text(t) if word_count(t) > 0 => Grade::NeedsReview,
        _ => Grade::Wrong,
    }
}
