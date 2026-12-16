//! The one event queue (ADR-0004): events sent to it and clock ticks.
//!
//! Reading keys from the terminal needs a real terminal; it is checked by hand.

use std::time::{Duration, Instant};

use tijdje::events::{EventQueue, Received};

/// A short tick interval, so the tests don't wait long.
const INTERVAL: Duration = Duration::from_millis(100);

#[test]
fn a_sent_event_comes_out_of_the_queue() {
    // Given
    let mut queue = EventQueue::new();

    // When
    queue.sender().send('a');

    // Then
    assert_eq!(queue.next(INTERVAL).unwrap(), Received::Event('a'));
}

#[test]
fn without_events_a_tick_comes_after_the_interval() {
    // Given
    let mut queue = EventQueue::<char>::new();
    let start = Instant::now();

    // When
    let received = queue.next(INTERVAL).unwrap();

    // Then
    assert_eq!(received, Received::Tick);
    assert!(start.elapsed() >= INTERVAL);
    assert!(start.elapsed() < Duration::from_secs(1));
}

#[test]
fn ticks_keep_coming_while_events_arrive() {
    // Given
    let mut queue = EventQueue::new();
    let sender = queue.sender();
    std::thread::spawn(move || {
        while sender.send('a') {
            std::thread::sleep(Duration::from_millis(5));
        }
    });
    let start = Instant::now();

    // When
    let ticked = std::iter::repeat_with(|| queue.next(INTERVAL).unwrap())
        .take_while(|_| start.elapsed() < Duration::from_secs(1))
        .any(|received| received == Received::Tick);

    // Then
    assert!(ticked, "no tick");
}

#[test]
fn a_sender_says_when_the_queue_is_gone() {
    // Given
    let queue = EventQueue::new();
    let sender = queue.sender();

    // When
    drop(queue);

    // Then
    assert!(!sender.send('a'));
}
