//! Today's "your 3 weakest topics" card (Mohamed, 2026-12-26; Batna and
//! Steps have the same card). The topics answered worst over the last two
//! weeks (`plan::weak_spots`, as the plan's weak-spot step), each opening
//! where it is practised: its game, its lesson, Studio, Chat or Listen.

use dioxus::prelude::*;
use kabar_core::coach::plan;
use kabar_protocol::coach::{Focus, Skill};

use super::text::{T, tt};
use super::{Coach, WEAK_SPOT_WINDOW_DAYS, labels};
use crate::play::{PlayNav, Route};
use crate::{Screen, Ui};

/// Topics shown on the card.
pub const SHOWN: usize = 3;

/// Where a practice topic is practised again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Dest {
    Play(Route),
    Lesson(String),
    Screen(Screen),
}

/// Practice is logged by game topic, lesson title, Studio glyph or word,
/// chat persona or radio episode title; each goes back to its own place.
pub fn destination(focus: &Focus) -> Dest {
    let topic = focus.topic.as_str();
    match topic {
        crate::play::logic::TOPIC_PAGI => return Dest::Play(Route::Pagi),
        crate::play::logic::TOPIC_ALARM => return Dest::Play(Route::Alarm),
        crate::play::logic::TOPIC_RUPIAH => return Dest::Play(Route::Rupiah),
        crate::play::logic::TOPIC_PASAR => return Dest::Play(Route::Pasar),
        crate::play::unggah::TOPIC_UNGGAH => return Dest::Play(Route::Unggah),
        "d-dh" | "t-th" => return Dest::Play(Route::Pairs),
        _ => {}
    }
    if topic.starts_with("bridge:") {
        return Dest::Play(Route::Detective);
    }
    if topic.starts_with("aksara:") || topic.starts_with("gambar:") {
        return Dest::Screen(Screen::Studio);
    }
    if let Some(id) = crate::journey::lesson_id_by_title(topic) {
        return Dest::Lesson(id);
    }
    Dest::Screen(match focus.skill {
        Skill::Writing => Screen::Chat,
        Skill::Listening => Screen::Listen,
        _ => Screen::Journey,
    })
}

fn open(ui: Ui, nav: PlayNav, dest: &Dest) {
    match dest {
        Dest::Play(route) => crate::play::open(ui, nav, *route),
        Dest::Lesson(id) => ui.open_lesson(id.clone()),
        Dest::Screen(to) => {
            let mut screen = ui.screen;
            screen.set(*to);
        }
    }
}

#[component]
pub fn WeakTopicsCard() -> Element {
    let ui = use_context::<Ui>();
    let coach = use_context::<Coach>();
    let nav = use_context::<PlayNav>();
    let today = coach.today();
    let mut weak = plan::weak_spots(&coach.events.read(), today, WEAK_SPOT_WINDOW_DAYS);
    weak.truncate(SHOWN);
    if weak.is_empty() {
        return rsx! {};
    }
    let lang = ui.lang();
    rsx! {
        crate::ui::Card { class: "weak-topics",
            h2 { class: "card-title", "{tt(lang, T::WeakHead)}" }
            p { class: "muted small", "{tt(lang, T::WeakHint)}" }
            ul { class: "tap-list",
                for f in weak.iter() {
                    li { key: "{f.topic}",
                        button {
                            class: "tap tap-row",
                            onclick: {
                                let dest = destination(f);
                                move |_| open(ui, nav, &dest)
                            },
                            span { class: "tap-row-main",
                                bdi { "{labels::topic_title(lang, &f.topic)}" }
                                span { class: "muted small", "{ui.t(labels::skill(f.skill))}" }
                            }
                            span { class: "chev", aria_hidden: "true" }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn focus(skill: Skill, topic: &str) -> Focus {
        Focus { skill, topic: topic.into() }
    }

    #[test]
    fn each_topic_opens_where_it_is_practised() {
        assert_eq!(destination(&focus(Skill::Vocabulary, "rupiah")), Dest::Play(Route::Rupiah));
        assert_eq!(destination(&focus(Skill::Reading, "bridge:all")), Dest::Play(Route::Detective));
        assert_eq!(destination(&focus(Skill::Speaking, "d-dh")), Dest::Play(Route::Pairs));
        assert_eq!(destination(&focus(Skill::Writing, "aksara:ha")), Dest::Screen(Screen::Studio));
        assert_eq!(destination(&focus(Skill::Writing, "Bu Sari")), Dest::Screen(Screen::Chat));
        assert_eq!(destination(&focus(Skill::Reading, "nothing like this")), Dest::Screen(Screen::Journey));
        // A lesson's practice is logged under its title.
        let id = crate::journey::unit_lessons("bipa1.u01").into_iter().next().expect("a lesson");
        let title = crate::journey::lesson_title(&id).expect("its title");
        let found = crate::journey::lesson_id_by_title(&title).expect("found by title");
        assert_eq!(destination(&focus(Skill::Vocabulary, &title)), Dest::Lesson(found));
    }
}
