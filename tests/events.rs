//! The one event queue (ADR-0004): events sent to it and clock ticks.
//!
//! Reading keys from the terminal needs a real terminal; it is checked by hand.

use std::time::{Duration, Instant};

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use tijdje::events::{AppEvent, EventQueue, TickRate};

fn key() -> AppEvent {
    AppEvent::Key(KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE))
}

#[test]
fn a_sent_event_comes_out_of_the_queue() {
    let mut queue = EventQueue::new();

    queue.sender().send(key());

    assert_eq!(queue.next(TickRate::Slow).unwrap(), key());
}

#[test]
fn without_events_a_fast_tick_comes_within_a_second() {
    let mut queue = EventQueue::new();
    let start = Instant::now();

    assert_eq!(queue.next(TickRate::Fast).unwrap(), AppEvent::Tick);
    assert!(start.elapsed() < Duration::from_secs(1));
}

#[test]
fn fast_ticks_keep_coming_while_events_arrive() {
    let mut queue = EventQueue::new();
    let sender = queue.sender();
    std::thread::spawn(move || {
        while sender.send(key()) {
            std::thread::sleep(Duration::from_millis(5));
        }
    });
    let start = Instant::now();

    while queue.next(TickRate::Fast).unwrap() != AppEvent::Tick {
        assert!(start.elapsed() < Duration::from_secs(1), "no tick");
    }
}
