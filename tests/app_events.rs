//! The App's events from the event queue (ADR-0004): keys and clock ticks.

mod common;

use common::*;
use jiff::civil::date;
use ratatui::crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use tijdje::app::{App, AppEvent, Outcome};

fn screen(app: &mut App) -> Vec<String> {
    rows(&render(app, 120, 40))
}

#[test]
fn a_tick_after_midnight_makes_balances_use_the_new_today() {
    // Given
    let clock = FakeClock::new(date(2026, 11, 12));
    let (mut app, _fs) = app_with_clock(SAMPLE, &clock);
    assert!(!row_containing(&screen(&mut app), "vr 13 nov").contains('h'));
    clock.set(date(2026, 11, 13));

    // When
    app.handle_event(AppEvent::Tick);

    // Then
    let row = row_containing(&screen(&mut app), "vr 13 nov").to_owned();
    assert!(row.contains("-7h12m") && row.contains("-10h33m"), "{row:?}");
    assert_eq!(app.selected_day(), date(2026, 11, 12));
}

#[test]
fn a_key_event_is_handled_as_a_key_press() {
    // Given
    let mut app = app_with(SAMPLE, SAMPLE_TODAY);

    // When
    let outcome = app.handle_event(AppEvent::Key(KeyEvent::new(
        KeyCode::F(1),
        KeyModifiers::NONE,
    )));

    // Then
    assert_eq!(outcome, Outcome::Continue);
    assert!(app.shows_help());
}

#[test]
fn ctrl_q_as_a_key_event_quits_without_changes() {
    // Given
    let mut app = app_with(SAMPLE, SAMPLE_TODAY);

    // When
    let outcome = app.handle_event(AppEvent::Key(KeyEvent::new(
        KeyCode::Char('q'),
        KeyModifiers::CONTROL,
    )));

    // Then
    assert_eq!(outcome, Outcome::Quit);
}

#[test]
fn a_terminal_key_press_becomes_a_key_event() {
    // Given
    let key = KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE);

    // When
    let event = AppEvent::from_terminal(Event::Key(key));

    // Then
    assert_eq!(event, Some(AppEvent::Key(key)));
}

#[test]
fn a_terminal_key_release_is_no_event() {
    // Given
    let mut key = KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE);
    key.kind = KeyEventKind::Release;

    // When
    let event = AppEvent::from_terminal(Event::Key(key));

    // Then
    assert_eq!(event, None);
}

#[test]
fn a_terminal_size_change_becomes_a_resize_event() {
    // When
    let event = AppEvent::from_terminal(Event::Resize(80, 24));

    // Then
    assert_eq!(event, Some(AppEvent::Resize));
}
