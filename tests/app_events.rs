//! The App's events from the event queue (ADR-0004): keys and clock ticks.

mod common;

use common::*;
use jiff::civil::date;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use tijdje::{
    app::{App, Outcome},
    events::AppEvent,
};

fn screen(app: &mut App) -> Vec<String> {
    rows(&render(app, 120, 40))
}

#[test]
fn a_tick_after_midnight_makes_balances_use_the_new_today() {
    let clock = FakeClock::new(date(2026, 11, 12));
    let (mut app, _fs) = app_with_clock(SAMPLE, &clock);
    assert!(!row_containing(&screen(&mut app), "vr 13 nov").contains('h'));

    clock.set(date(2026, 11, 13));
    app.handle_event(AppEvent::Tick);

    let row = row_containing(&screen(&mut app), "vr 13 nov").to_owned();
    assert!(row.contains("-7h12m") && row.contains("-10h33m"), "{row:?}");
    assert_eq!(app.selected_day(), date(2026, 11, 12));
}

#[test]
fn a_key_event_is_handled_as_a_key_press() {
    let mut app = app_with(SAMPLE, SAMPLE_TODAY);

    let outcome = app.handle_event(AppEvent::Key(KeyEvent::new(
        KeyCode::F(1),
        KeyModifiers::NONE,
    )));

    assert_eq!(outcome, Outcome::Continue);
    assert!(app.shows_help());
}

#[test]
fn ctrl_q_as_a_key_event_quits_without_changes() {
    let mut app = app_with(SAMPLE, SAMPLE_TODAY);

    let outcome = app.handle_event(AppEvent::Key(KeyEvent::new(
        KeyCode::Char('q'),
        KeyModifiers::CONTROL,
    )));

    assert_eq!(outcome, Outcome::Quit);
}
