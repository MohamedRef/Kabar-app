//! "Back to where I was" (Mohamed, 2026-11-29; adapted from batna-app main:
//! crates/app/src/returns.rs): a link out of a text he is reading (a word's
//! «Teach Kabar», a grammar point's lesson) leaves the Reader; the screen it
//! opens shows one bar that goes straight back to the text.
//!
//! The order of spots is `study_shell::ReturnTrail` and the bar is
//! `study_ui::ReturnBar`, shared with Batna and Steps. This file says what a
//! spot is in Kabar and how to reopen it.

use std::cell::Cell;

use dioxus::prelude::*;
use kabar_core::locale::UiLanguage;
use study_shell::ReturnTrail;

use crate::{Screen, Ui};

/// A place a jump can come back to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spot {
    /// The Reader, with the text he was reading (kept in `ReaderState`).
    Reader,
}

static TRAIL: GlobalSignal<ReturnTrail<Spot>> = Signal::global(ReturnTrail::new);

thread_local! {
    /// Set while a return reopens its spot, so reopening is not a new jump.
    static RETURNING: Cell<bool> = const { Cell::new(false) };
}

/// The spot he is on now, if it is one worth coming back to.
pub fn here(ui: Ui) -> Option<Spot> {
    (*ui.screen.peek() == Screen::Reader).then_some(Spot::Reader)
}

/// Call before a link out of an open text moves away.
pub fn leave(ui: Ui) {
    if RETURNING.get() {
        return;
    }
    if let Some(spot) = here(ui) {
        TRAIL.write().leave(spot);
    }
}

/// Goes back to the latest spot; the one before it is offered next.
pub fn go_back(ui: Ui) {
    let Some(spot) = TRAIL.write().take() else { return };
    RETURNING.set(true);
    match spot {
        Spot::Reader => {
            let mut screen = ui.screen;
            screen.set(Screen::Reader);
        }
    }
    RETURNING.set(false);
}

crate::i18n::catalog! {
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReturnMsg {
    Back,
    Dismiss,
    Reader,
}
}

impl crate::i18n::Text for ReturnMsg {
    fn text(self, lang: UiLanguage) -> &'static str {
        text(lang, self)
    }
}

fn text(lang: UiLanguage, msg: ReturnMsg) -> &'static str {
    use ReturnMsg::*;
    use UiLanguage::*;
    match (msg, lang) {
        (Back, ArEg) => "ارجع للي كنت فيه",
        (Back, Ar) => "ارجع إلى حيث كنت",
        (Back, En) => "Back to where you were",
        (Dismiss, ArEg) => "مش محتاج أرجع",
        (Dismiss, Ar) => "لا حاجة للرجوع",
        (Dismiss, En) => "No need to go back",
        (Reader, ArEg) => "النص اللي كنت بتقراه",
        (Reader, Ar) => "النص الذي كنت تقرؤه",
        (Reader, En) => "The text you were reading",
    }
}

fn place(ui: Ui, spot: Spot) -> &'static str {
    match spot {
        Spot::Reader => ui.t(ReturnMsg::Reader),
    }
}

/// The bar, first in the scrolling content. It shows while a spot waits,
/// and goes once he is back on it however he got there.
#[component]
pub fn ReturnBar() -> Element {
    let ui = use_context::<Ui>();
    let _ = ui.screen.read();
    let now = here(ui);
    let top = TRAIL.read().top().copied();
    let arrived = top.is_some() && now == top;
    use_effect(use_reactive!(|arrived| {
        if arrived && let Some(now) = here(ui) {
            TRAIL.write().arrived(&now);
        }
    }));
    let Some(top) = top.filter(|_| !arrived) else {
        return rsx! {};
    };
    rsx! {
        style { {study_ui::RETURN_BAR_CSS} }
        study_ui::ReturnBar {
            label: ui.t(ReturnMsg::Back),
            place: place(ui, top),
            dismiss: ui.t(ReturnMsg::Dismiss),
            on_return: move |_| go_back(ui),
            on_dismiss: move |_| TRAIL.write().clear(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_dom::TestDom;

    /// The bar over a screen, with a link out of the Reader and a way back
    /// in by hand.
    fn app() -> Element {
        let ui = crate::testkit::provide(|| crate::testkit::Setup {
            lang: UiLanguage::En,
            screen: Screen::Reader,
            ..Default::default()
        })
        .0;
        rsx! {
            p { class: "t-screen", "{ui.screen:?}" }
            ReturnBar {}
            button { class: "t-jump", onclick: move |_| { leave(ui); let mut s = ui.screen; s.set(Screen::Teach) }, "jump" }
            button { class: "t-reader", onclick: move |_| { let mut s = ui.screen; s.set(Screen::Reader) }, "reader" }
        }
    }

    fn screen(d: &TestDom) -> String {
        d.text(d.by_class("t-screen")[0])
    }

    #[test]
    fn a_jump_out_of_the_reader_offers_the_way_back() {
        let mut d = TestDom::new(app);
        assert!(d.by_class("study-return").is_empty(), "nothing to go back to yet");
        d.click(d.by_class("t-jump")[0]);
        assert_eq!(screen(&d), "Teach");
        let bar = d.text(d.by_class("study-return")[0]);
        assert!(bar.contains("Back to where you were") && bar.contains("The text you were reading"), "{bar}");
        d.click(d.by_class("study-return-go")[0]);
        assert_eq!(screen(&d), "Reader");
        assert!(d.by_class("study-return").is_empty());
        // Back by hand: the bar goes too. × lets it go elsewhere.
        d.click(d.by_class("t-jump")[0]);
        d.click(d.by_class("t-reader")[0]);
        assert!(d.by_class("study-return").is_empty());
        d.click(d.by_class("t-jump")[0]);
        d.click(d.by_class("study-return-close")[0]);
        assert!(d.by_class("study-return").is_empty());
        assert_eq!(screen(&d), "Teach");
    }

    #[test]
    fn every_message_reads_right_in_every_language() {
        crate::i18n::checks::catalog(ReturnMsg::ALL, text, |_| false);
    }
}
