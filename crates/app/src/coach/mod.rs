//! Kak Nur, the coach (spec §6): onboarding, today's plan, the recap, the
//! weekly report, rewards and the learning journal. The decisions live in
//! `kabar_core::coach`; this module keeps the synced data in signals and
//! draws it.

mod agenda;
pub(crate) use agenda::LessonCalendar;
pub mod clock;
pub mod coach_screen;
pub mod journal;
pub mod labels;
pub mod logic;
pub mod msg;
pub mod notify;
pub mod onboarding;
pub mod settings;
pub mod text;
pub mod today;
#[cfg(test)]
mod ui_tests;
pub mod weak;
pub mod widgets;

use dioxus::prelude::*;
use kabar_core::coach::plan::{self, PlanInputs};
use kabar_core::coach::voice::{self, Line};
use kabar_core::coach::{history, onboarding as core_onboarding, rewards};
use kabar_protocol::coach::{
    ActivityEvent, ActivityKind, CoachProfile, DailyPlan, LanguageFocus, LocalDate, LocalTime, PlanSize,
    ReminderState,
};

use crate::{Db, Ui};

/// How far back weak spots are looked for.
pub const WEAK_SPOT_WINDOW_DAYS: i32 = 14;
/// The background batik when no Warung theme is in use.
pub const DEFAULT_BATIK: &str = "2b3a70";
const BATIK_KEY: &str = "batik";

/// The coach's synced data, shared through context.
#[derive(Clone, Copy)]
pub struct Coach {
    pub profile: Signal<Option<CoachProfile>>,
    /// True when reading `coach_profile` failed, so `main.rs` shows `Shell`
    /// with `ReadNotice` instead of sending an onboarded learner through
    /// onboarding again and overwriting their synced profile.
    pub profile_unreadable: Signal<bool>,
    /// The whole activity log, oldest first.
    pub events: Signal<Vec<ActivityEvent>>,
    pub reminders: Signal<ReminderState>,
    pub reminders_unreadable: Signal<bool>,
    /// Wall clock, refreshed every minute so "today" rolls over at midnight.
    pub now_ms: Signal<u64>,
    /// This device's UTC offset, as its WebView reports it.
    pub device_offset: Signal<Option<i16>>,
    /// The Warung theme in use on this device.
    pub batik: Signal<Option<String>>,
    /// Bumped when a plan is rebuilt, so the Today screen re-reads it.
    pub plan_rev: Signal<u32>,
}

impl Coach {
    fn read_store(
        db: &Db,
    ) -> (Option<CoachProfile>, bool, Vec<ActivityEvent>, ReminderState, bool, Option<String>) {
        let store = db.0.borrow();
        let (profile, profile_unreadable) = match store.coach_profile() {
            Ok(p) => (p, false),
            Err(e) => {
                crate::persistence::read_failed("coach profile", &e);
                (None, true)
            }
        };
        let events = crate::persistence::read_or("activity", store.activity(None));
        let (reminders, reminders_unreadable) = match store.reminder_state() {
            Ok(r) => (r, false),
            Err(e) => {
                crate::persistence::read_failed("reminder state", &e);
                (ReminderState::default(), true)
            }
        };
        let batik = store.local_value(BATIK_KEY).ok().flatten();
        (profile, profile_unreadable, events, reminders, reminders_unreadable, batik)
    }

    /// Call inside `use_context_provider`.
    pub fn load(db: &Db) -> Self {
        let (profile, profile_unreadable, events, reminders, reminders_unreadable, batik) =
            Self::read_store(db);
        Self {
            profile: Signal::new(profile),
            profile_unreadable: Signal::new(profile_unreadable),
            events: Signal::new(events),
            reminders: Signal::new(reminders),
            reminders_unreadable: Signal::new(reminders_unreadable),
            now_ms: Signal::new(crate::store::now_ms()),
            device_offset: Signal::new(None),
            batik: Signal::new(batik),
            plan_rev: Signal::new(0),
        }
    }

    /// Re-reads the synced coach rows after `ReadNotice`'s «اقرأ تاني».
    pub fn reload(mut self, db: &Db) {
        let (profile, profile_unreadable, events, reminders, reminders_unreadable, batik) =
            Self::read_store(db);
        self.profile.set(profile);
        self.profile_unreadable.set(profile_unreadable);
        self.events.set(events);
        self.reminders.set(reminders);
        self.reminders_unreadable.set(reminders_unreadable);
        self.batik.set(batik);
    }

    /// The learner's UTC offset: the profile's, else this device's.
    pub fn offset(&self) -> i16 {
        self.profile
            .read()
            .as_ref()
            .map(|p| p.utc_offset_min)
            .or(*self.device_offset.read())
            .unwrap_or(CoachProfile::default().utc_offset_min)
    }

    pub fn now(&self) -> u64 {
        *self.now_ms.read()
    }

    pub fn today(&self) -> LocalDate {
        clock::today(self.now(), self.offset())
    }

    pub fn time_of_day(&self) -> LocalTime {
        clock::time_of_day(self.now(), self.offset())
    }

    /// The zone for reading past moments: today's offset now, the device
    /// zone's own offsets before (DST, audit F19). Only on this device;
    /// reminder timing stays on [`Coach::offset`] like Kabar Cloud's cron.
    pub fn zone(&self) -> kabar_core::coach::zone::Zone {
        kabar_core::coach::zone::Zone::with_history(self.offset(), crate::zone::history(), self.now())
    }

    pub fn save_profile(mut self, db: &Db, profile: CoachProfile) {
        match db.0.borrow_mut().save_coach_profile(&profile) {
            Ok(()) => {
                self.profile_unreadable.set(false);
                self.profile.set(Some(profile));
            }
            Err(e) => crate::diag::report!("saving the coach profile failed: {e}"),
        }
    }

    /// Appends to the activity log, dated in the learner's local day.
    pub fn record(mut self, db: &Db, kind: ActivityKind, seconds: u32) -> Option<ActivityEvent> {
        let date = self.today();
        match db.0.borrow_mut().add_activity(kind, date, seconds) {
            Ok(e) => {
                self.events.write().push(e.clone());
                Some(e)
            }
            Err(e) => {
                crate::diag::report!("recording activity failed: {e}");
                None
            }
        }
    }

    /// Undo: tombstones the events (see `Store::retract_activity`).
    pub fn retract(mut self, db: &Db, ids: &[String]) {
        for id in ids {
            if let Err(e) = db.0.borrow_mut().retract_activity(id) {
                crate::diag::report!("undo failed: {e}");
                return;
            }
        }
        self.events.write().retain(|e| !ids.contains(&e.id));
    }

    pub fn save_reminders(mut self, db: &Db, state: ReminderState) {
        if *self.reminders_unreadable.peek() {
            match db.0.borrow().reminder_state() {
                Ok(_) => self.reminders_unreadable.set(false),
                Err(e) => {
                    crate::persistence::read_failed("reminder state", &e);
                    return;
                }
            }
        }
        match db.0.borrow_mut().save_reminder_state(&state) {
            Ok(()) => self.reminders.set(state),
            Err(e) => crate::diag::report!("saving reminders failed: {e}"),
        }
    }

    pub fn use_batik(mut self, db: &Db, item_id: Option<&str>) {
        if let Err(e) = db.0.borrow_mut().set_local_value(BATIK_KEY, item_id.unwrap_or_default()) {
            crate::diag::report!("saving the batik failed: {e}");
        }
        self.batik.set(item_id.map(str::to_string));
    }

    /// The colour of the background batik (CSS hex without `#`).
    pub fn batik_color(&self) -> &'static str {
        match self.batik.read().as_deref() {
            None | Some("") => DEFAULT_BATIK,
            Some(id) => rewards::warung().iter().find(|i| i.id == id).map_or(DEFAULT_BATIK, |i| i.color),
        }
    }
}

/// Builds the plan for `date` (not saved). `due_reviews` comes from the
/// review deck; the lesson is the unit the Journey is on (its start follows
/// the placement test, else the onboarding answer). `picked`: the learner
/// chose `size` just now (a bigger size then wins over a welcome-back plan).
pub fn build_plan(
    db: &Db,
    due_reviews: u32,
    profile: &CoachProfile,
    events: &[ActivityEvent],
    date: LocalDate,
    size: PlanSize,
    picked: bool,
) -> DailyPlan {
    let weak = plan::weak_spots(events, date, WEAK_SPOT_WINDOW_DAYS);
    let completed = crate::persistence::read_or("finished lessons", db.0.borrow().completed_lessons());
    let start = crate::journey::start_level(db, Some(profile));
    let javanese = profile.focus == LanguageFocus::Javanese;
    let unit = crate::journey::current_unit(&completed, start.as_deref(), javanese)
        .unwrap_or_else(|| core_onboarding::starting_unit(profile.start).to_string());
    plan::build_plan(&PlanInputs {
        date,
        size,
        picked,
        due_reviews,
        current_unit: Some(&unit),
        weak_spots: &weak,
        last_study_day: history::last_study_day(events, date),
    })
}

/// Moment used to size today's due reviews: at least `date`'s FSRS rollover
/// (04:00 local), so a plan built between midnight and 04:00 includes cards
/// falling due on `date` (#714).
pub(crate) fn plan_due_at(now_ms: u64, date: LocalDate, utc_offset_min: i16) -> u64 {
    let rollover = kabar_protocol::coach::to_unix_ms(
        date,
        LocalTime::hm(u16::from(kabar_core::srs::ROLLOVER_HOUR), 0),
        utc_offset_min,
    );
    now_ms.max(rollover)
}

/// Today's plan: the stored one (so every device shows the same plan), or a
/// fresh one at the learner's usual size, saved for the others. Never saves
/// over a plan row whose read failed.
pub fn plan_for(db: &Db, profile: &CoachProfile, events: &[ActivityEvent], date: LocalDate) -> DailyPlan {
    let read_ok = match db.0.borrow().plan_for(date) {
        Ok(Some(plan)) => return plan,
        Ok(None) => true,
        Err(e) => {
            crate::persistence::read_failed("today's plan", &e);
            false
        }
    };
    let settings = crate::persistence::read_or("settings", db.0.borrow().settings());
    let sched = crate::schedule::scheduler_at(profile.utc_offset_min, &settings);
    let at_ms = plan_due_at(crate::store::now_ms(), date, profile.utc_offset_min);
    let due = crate::review::due_words(db, &sched, at_ms).len() as u32;
    let plan = build_plan(db, due, profile, events, date, profile.daily_size, false);
    if read_ok && let Err(e) = db.0.borrow_mut().save_plan(&plan) {
        crate::diag::report!("saving today's plan failed: {e}");
    }
    plan
}

/// Kak Nur's line in the UI language, worded the same all day on every device.
pub fn say(ui: &Ui, line: Line, date: LocalDate, args: &[(&str, &str)]) -> String {
    voice::say(ui.lang(), line, clock::seed(date), args)
}

/// Keeps `now_ms` ticking and the profile's UTC offset in step with this
/// device's time zone (checked at launch and every minute, so travel and
/// daylight saving are picked up).
pub fn use_clock(coach: Coach, db: Db) {
    use_future(move || {
        let db = db.clone();
        async move {
            let mut eval = document::eval(
                r#"
                // Once a minute while Kabar is on screen, and right as it comes back.
                const send = () => { if (!document.hidden) dioxus.send(new Date().getTimezoneOffset()); };
                setInterval(send, 60000);
                document.addEventListener("visibilitychange", send);
                send();
                await new Promise(() => {});
                "#,
            );
            let (mut now_ms, mut device_offset) = (coach.now_ms, coach.device_offset);
            while let Ok(minutes_west) = eval.recv::<f64>().await {
                now_ms.set(crate::store::now_ms());
                let Some(offset) = clock::offset_from_js(minutes_west) else { continue };
                if *device_offset.peek() != Some(offset) {
                    device_offset.set(Some(offset));
                }
                let changed =
                    coach.profile.peek().as_ref().and_then(|p| clock::with_device_offset(p, offset));
                if let Some(profile) = changed {
                    coach.save_profile(&db, profile);
                }
            }
        }
    });
}
