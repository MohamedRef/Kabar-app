//! Upper-level exercise views (critique 2026-12-01): a long reading with its
//! questions on one screen, writing with a model answer and a self-check
//! list, and a free speaking prompt. Standalone like the other exercise views
//! (exercise + `Draft` in), so level tests can show them too.

use kabar_core::lesson::word_count as long_form_words;
use kabar_protocol::lesson::ReadingQuestion;

use super::*;

/// Every question's pick, once all are answered.
pub(super) fn picks(questions: &[ReadingQuestion], choices: &[Option<usize>]) -> Option<Vec<usize>> {
    (choices.len() == questions.len()).then_some(())?;
    choices.iter().copied().collect()
}

/// Whether `text` has at least `min` words (and any at all).
pub(super) fn enough_words(text: &str, min: u32) -> bool {
    let n = long_form_words(text);
    n > 0 && n >= min as usize
}

/// A reading's picks as a saved position keeps them: by the option's English
/// text, so a reshuffle can't point them at another option.
pub(super) fn save_choices(ex: &Exercise, choices: &[Option<usize>]) -> Vec<String> {
    let ExerciseKind::Reading { questions, .. } = &ex.kind else { return Vec::new() };
    if choices.iter().all(Option::is_none) {
        return Vec::new();
    }
    questions
        .iter()
        .zip(choices)
        .map(|(q, c)| c.and_then(|i| q.options.get(i)).map(|o| o.en.clone()).unwrap_or_default())
        .collect()
}

/// Saved picks back on screen; an option the content no longer has is dropped.
pub(super) fn restore_choices(ex: &Exercise, saved: &[String]) -> Vec<Option<usize>> {
    let ExerciseKind::Reading { questions, .. } = &ex.kind else { return Vec::new() };
    if saved.is_empty() {
        return Vec::new();
    }
    questions
        .iter()
        .enumerate()
        .map(|(k, q)| {
            saved.get(k).and_then(|key| q.options.iter().position(|o| !key.is_empty() && &o.en == key))
        })
        .collect()
}

/// The text, then each question with its options. After checking, every
/// question marks the right option and a wrong pick.
#[component]
pub(super) fn ReadingView(
    title: Option<String>,
    text: String,
    audio: Option<String>,
    questions: Vec<ReadingQuestion>,
    language: String,
    draft: Signal<Draft>,
    locked: bool,
    missing: Signal<bool>,
) -> Element {
    let ui = use_context::<Ui>();
    let lang = ui.settings.read().ui_language;
    let target = target_tag(&language);
    let chosen = draft.read().choices.clone();
    rsx! {
        article { class: "lp-reading",
            div { class: "row lp-reading-head",
                PlayButton { text: text.clone(), language: language.clone(), audio, missing, big: false }
                if let Some(t) = title {
                    h3 { class: "lp-reading-title", bdi { lang: target, dir: "ltr", class: "latin", "{t}" } }
                }
            }
            div { class: "lp-reading-text", lang: target, dir: "ltr",
                for (i, para) in text.split("\n\n").filter(|p| !p.trim().is_empty()).enumerate() {
                    p { key: "{i}", Annotated { text: para.trim().to_string(), tag: target, class: "lp-target" } }
                }
            }
        }
        ol { class: "lp-reading-questions",
            for (k, q) in questions.iter().enumerate() {
                li { key: "{k}", class: "lp-reading-q",
                    p { class: "lp-question-meaning", Rich { text: pick(&q.question, lang).to_string(), target } }
                    div { class: "lp-choices", role: "group",
                        for (i, o) in q.options.iter().enumerate() {
                            {
                                let picked = chosen.get(k).copied().flatten() == Some(i);
                                let label = pick(o, lang).to_string();
                                let mark = choice_mark(locked, i == q.answer, picked);
                                let aria = mark.map(|m| format!("{label} — {}", lt(lang, m.says())));
                                let n = questions.len();
                                rsx! {
                                    button {
                                        key: "{i}",
                                        class: match mark {
                                            Some(ChoiceMark::Right | ChoiceMark::YoursRight) => "lp-choice right",
                                            Some(ChoiceMark::YoursWrong) => "lp-choice wrong",
                                            None => "lp-choice",
                                        },
                                        aria_pressed: if picked { "true" } else { "false" },
                                        aria_label: aria,
                                        disabled: locked,
                                        onclick: move |_| {
                                            let mut d = draft.write();
                                            d.choices.resize(n, None);
                                            d.choices[k] = Some(i);
                                        },
                                        if let Some(m) = mark {
                                            span { class: "lp-key lp-mark", aria_hidden: "true", "{m.glyph()}" }
                                        }
                                        bdi { lang: lang.tag(), dir: "auto", "{label}" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Writing: the task, a roomy text box and a live word count against the
/// minimum. Speaking prompt: the task only; the learner talks, then taps
/// "I said it".
#[component]
pub(super) fn OpenTaskView(
    prompt: Localized,
    min_words: u32,
    writing: bool,
    language: String,
    draft: Signal<Draft>,
    locked: bool,
) -> Element {
    let ui = use_context::<Ui>();
    let lang = ui.settings.read().ui_language;
    let eastern = ui.settings.read().eastern_digits;
    let target = target_tag(&language);
    let words = long_form_words(&draft.read().text);
    let count = lt(lang, L::WordCount)
        .replace("{n}", &format_number(words as u64, lang, eastern))
        .replace("{min}", &format_number(u64::from(min_words), lang, eastern));
    rsx! {
        p { class: "lp-question-meaning lp-task", Rich { text: pick(&prompt, lang).to_string(), target } }
        if writing {
            textarea {
                class: "lp-text lp-essay",
                lang: target,
                dir: "ltr",
                rows: "8",
                autocomplete: "off",
                autocapitalize: "sentences",
                spellcheck: "false",
                placeholder: lt(lang, L::AnswerPlaceholder),
                disabled: locked,
                value: "{draft.read().text}",
                oninput: move |e: FormEvent| draft.write().text = e.value(),
            }
            if min_words > 0 {
                p { class: "muted lp-small lp-word-count", aria_live: "polite", "{count}" }
            }
        }
    }
}

/// Feedback for the long kinds. A reading shows the verdict and points at
/// the marks; writing and a speaking prompt show the model answer and the
/// self-check list, and writing asks the learner to judge theirs.
#[component]
pub(super) fn LongFeedback(
    ex: Exercise,
    grade: Grade,
    target: &'static str,
    on_assess: EventHandler<bool>,
) -> Element {
    let ui = use_context::<Ui>();
    let lang = ui.settings.read().ui_language;
    let explain = ex.explain.as_ref().map(|e| pick(e, lang).to_string());
    let verdict = match &grade {
        Grade::Correct => lt(lang, L::Correct1),
        Grade::Wrong => lt(lang, L::NotYet),
        Grade::NeedsReview => lt(lang, L::SelfCheckList),
        Grade::Practiced => lt(lang, L::TalkedFeedback),
        Grade::Almost { .. } => lt(lang, L::Almost),
    };
    let (sample, sample_meaning, checklist, meaning) = match &ex.kind {
        ExerciseKind::Writing { sample, sample_meaning, checklist, .. }
        | ExerciseKind::SpeakingPrompt { sample, sample_meaning, checklist, .. } => {
            (Some(sample.clone()), sample_meaning.clone(), checklist.clone(), None)
        }
        ExerciseKind::Reading { meaning, .. } => (None, None, Vec::new(), meaning.clone()),
        _ => (None, None, Vec::new(), None),
    };
    rsx! {
        div { class: "lp-feedback lp-enter", role: "status", aria_live: "polite", "data-study-split": "stack",
            div { class: "lp-verdict-main",
                p { class: "lp-verdict", "{verdict}" }
                if grade == Grade::Wrong && matches!(ex.kind, ExerciseKind::Reading { .. }) {
                    p { class: "muted lp-small", "{lt(lang, L::QuestionsMarked)}" }
                }
                if !checklist.is_empty() {
                    ul { class: "lp-checklist",
                        for (i, c) in checklist.iter().enumerate() {
                            li { key: "{i}", Rich { text: pick(c, lang).to_string(), target } }
                        }
                    }
                }
                if let Some(s) = sample {
                    p { class: "muted lp-small", "{lt(lang, L::ModelAnswer)}" }
                    p { Annotated { text: s, tag: target, class: "lp-answer lp-model" } }
                    if let Some(m) = sample_meaning {
                        p { class: "muted", Rich { text: pick(&m, lang).to_string(), target } }
                    }
                }
                if grade == Grade::NeedsReview {
                    p { "{lt(lang, L::DidYoursDoThis)}" }
                    div { class: "row",
                        button { class: "primary", onclick: move |_| on_assess.call(true), "{lt(lang, L::YesItDoes)}" }
                        button { onclick: move |_| on_assess.call(false), "{lt(lang, L::NotAllYet)}" }
                    }
                }
            }
            if meaning.is_some() || explain.is_some() {
                div { class: "lp-feedback-reading",
                    if let Some(m) = meaning {
                        details { class: "lp-why",
                            summary { "{lt(lang, L::TextMeaning)}" }
                            p { Rich { text: pick(&m, lang).to_string(), target } }
                        }
                    }
                    if let Some(e) = explain {
                        details { class: "lp-why", open: !matches!(grade, Grade::Correct | Grade::Practiced),
                            summary { "{lt(lang, L::Why)}" }
                            p { Rich { text: e, target } }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
