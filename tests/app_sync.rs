//! Synchronizing with Moco in the Sync dialog: day writes to a fake `Moco`,
//! answered through `App::handle_event`.

mod common;

use std::{cell::RefCell, rc::Rc};

use common::*;
use jiff::civil::{Date, date};
use ratatui::crossterm::event::KeyCode;
use tijdje::{
    app::{
        App, AppEvent, TickRate,
        ports::{Moco, MocoError, RequestId},
    },
    domain::{ActivityId, ActivityWrite, BookedActivity, Seconds, SyncRange},
};

/// The requests made to a [`FakeMoco`], oldest first.
#[derive(Default)]
struct Requests {
    fetches: Vec<RequestId>,
    writes: Vec<(RequestId, Vec<ActivityWrite>)>,
}

/// A `Moco` that records the requests made to it; clones share them.
#[derive(Default, Clone)]
struct FakeMoco(Rc<RefCell<Requests>>);

impl FakeMoco {
    /// Returns the ID of the latest fetch.
    fn last_fetch(&self) -> RequestId {
        *self.0.borrow().fetches.last().expect("a fetch")
    }

    /// Returns the day writes requested so far, oldest first.
    fn writes(&self) -> Vec<(RequestId, Vec<ActivityWrite>)> {
        self.0.borrow().writes.clone()
    }

    /// Returns the ID of the latest day write.
    fn last_write(&self) -> RequestId {
        self.writes().last().expect("a day write").0
    }
}

impl Moco for FakeMoco {
    fn fetch_booked_activities(&mut self, request: RequestId, _range: SyncRange) {
        self.0.borrow_mut().fetches.push(request);
    }

    fn write_day(&mut self, request: RequestId, writes: Vec<ActivityWrite>) {
        self.0.borrow_mut().writes.push((request, writes));
    }
}

/// Wed 11 Nov 2026, today and the selected day.
const TODAY: Date = date(2026, 11, 11);

/// Mon 9 Nov: 2h on Otto; Tue 10 Nov: 1h on Otto; Wed 11 Nov: an open
/// period on Otto.
const TIMESHEET_YAML: &str = r#"days:
  "2026-11-09":
    regular_expected_working_time_in_minutes: 432
    periods:
      - { from: "09:00", to: "11:00", project: Otto, notes: null, type: work }
  "2026-11-10":
    regular_expected_working_time_in_minutes: 432
    periods:
      - { from: "09:00", to: "10:00", project: Otto, notes: null, type: work }
  "2026-11-11":
    regular_expected_working_time_in_minutes: 432
    periods:
      - { from: "09:00", to: null, project: Otto, notes: null, type: work }
"#;

/// A Moco activity on `date` lasting `minutes`.
fn activity(id: u64, date: Date, minutes: i64) -> BookedActivity {
    BookedActivity {
        id: ActivityId(id),
        date,
        seconds: Seconds(minutes * 60),
    }
}

/// Mon booked 1h, Tue 2 × 20m and Thu 15m: Mon, Tue and Thu differ; Wed is
/// excluded.
fn this_week() -> Vec<BookedActivity> {
    vec![
        activity(1, date(2026, 11, 9), 60),
        activity(2, date(2026, 11, 10), 20),
        activity(3, date(2026, 11, 10), 20),
        activity(4, date(2026, 11, 12), 15),
    ]
}

/// The app with the Sync dialog open on this week, compared with
/// [`this_week`], and its fake `Moco`.
fn compared_app() -> (App, FakeMoco) {
    let moco = FakeMoco::default();
    let mut app = app_with(TIMESHEET_YAML, TODAY);
    app.set_moco(Box::new(moco.clone()));
    press(&mut app, KeyCode::F(5));
    app.handle_event(AppEvent::BookedActivities {
        request: moco.last_fetch(),
        activities: Ok(this_week()),
    });
    (app, moco)
}

/// The app after pressing Synchronize in [`compared_app`].
fn syncing_app() -> (App, FakeMoco) {
    let (mut app, moco) = compared_app();
    press(&mut app, KeyCode::Char('s'));
    (app, moco)
}

/// Answers the latest day write with `result`.
fn answer(app: &mut App, moco: &FakeMoco, result: Result<(), MocoError>) {
    app.handle_event(AppEvent::DayWritten {
        request: moco.last_write(),
        result,
    });
}

fn rows_of(app: &mut App) -> Vec<String> {
    rows(&render(app, 120, 24))
}

#[test]
fn synchronize_writes_the_first_sync_difference() {
    // When
    let (_app, moco) = syncing_app();

    // Then
    let writes = moco.writes();
    assert_eq!(writes.len(), 1);
    assert_eq!(
        writes[0].1,
        [ActivityWrite::Update {
            id: ActivityId(1),
            seconds: Seconds(7200)
        }]
    );
}

#[test]
fn the_day_being_written_shows_a_spinner_that_animates() {
    // Given
    let (mut app, _moco) = syncing_app();
    assert_eq!(app.tick_rate(), TickRate::Fast);

    // When
    app.handle_event(AppEvent::Tick);

    // Then
    let rows = rows_of(&mut app);
    assert_eq!(
        sync_table_row(&rows, "ma  9 nov │"),
        "ma  9 nov │                        2h00m │                        1h00m ⠙ │"
    );
    assert_eq!(
        sync_table_row(&rows, "di 10 nov │"),
        "di 10 nov │                        1h00m │                          40m   │"
    );
}

#[test]
fn a_written_day_gets_a_check_mark_and_the_next_day_is_written() {
    // Given
    let (mut app, moco) = syncing_app();

    // When
    answer(&mut app, &moco, Ok(()));

    // Then
    let rows = rows_of(&mut app);
    let monday = sync_table_row(&rows, "ma  9 nov │");
    assert_eq!(
        monday,
        "ma  9 nov │                        2h00m │                        1h00m ✓ │"
    );
    assert_eq!(
        moco.writes()[1].1,
        [
            ActivityWrite::Update {
                id: ActivityId(2),
                seconds: Seconds(3600)
            },
            ActivityWrite::Delete { id: ActivityId(3) },
        ]
    );
}

#[test]
fn a_refused_day_gets_a_cross_and_the_sync_continues() {
    // Given
    let (mut app, moco) = syncing_app();

    // When
    answer(&mut app, &moco, Err(MocoError("Locked".to_owned())));

    // Then
    let rows = rows_of(&mut app);
    let monday = sync_table_row(&rows, "ma  9 nov │");
    assert_eq!(
        monday,
        "ma  9 nov │                        2h00m │                        1h00m ✗ │"
    );
    assert!(!monday.contains("Locked"), "{monday}");
    let writes = moco.writes();
    assert_eq!(writes.len(), 2);
    assert_eq!(
        writes[1].1[0],
        ActivityWrite::Update {
            id: ActivityId(2),
            seconds: Seconds(3600)
        }
    );
}

/// A refusal too long for one line of the dialog.
const LONG_REFUSAL: &str = "date: is locked, is billed; seconds: is invalid; project: is archived; description: is too long";

#[test]
fn the_message_of_the_selected_refused_day_shows_below_the_table_wrapped() {
    // Given
    let (mut app, moco) = syncing_app();

    // When
    answer(&mut app, &moco, Err(MocoError(LONG_REFUSAL.to_owned())));

    // Then
    let rows = rows_of(&mut app);
    let first = row_index(&rows, "date: is locked, is billed;");
    assert!(first > row_index(&rows, "do 12 nov │"), "{rows:#?}");
    assert!(rows[first + 1].contains("is too long"), "{rows:#?}");
    assert!(first < row_index(&rows, " Cancel "), "{rows:#?}");
}

#[test]
fn only_the_selected_day_s_message_shows() {
    // Given
    let (mut app, moco) = syncing_app();
    answer(&mut app, &moco, Err(MocoError("Locked".to_owned())));
    answer(&mut app, &moco, Err(MocoError("Billed".to_owned())));
    press(&mut app, KeyCode::BackTab);
    press(&mut app, KeyCode::BackTab);

    // When
    press(&mut app, KeyCode::Down);

    // Then
    let text = rows_of(&mut app).join("\n");
    assert!(text.contains("Billed"), "{text}");
    assert!(!text.contains("Locked"), "{text}");
}

#[test]
fn excluded_days_are_not_written() {
    // Given
    let (mut app, moco) = syncing_app();

    // When
    answer(&mut app, &moco, Ok(()));
    answer(&mut app, &moco, Ok(()));
    answer(&mut app, &moco, Ok(()));

    // Then: Mon, Tue and Thu, but not the excluded Wed
    let writes = moco.writes();
    assert_eq!(writes.len(), 3);
    assert_eq!(writes[2].1, [ActivityWrite::Delete { id: ActivityId(4) }]);
    let rows = rows_of(&mut app);
    let wednesday = row_containing(&rows, "wo 11 nov │");
    assert!(!wednesday.contains('✓'), "{wednesday}");
}

#[test]
fn during_the_sync_the_range_and_synchronize_are_locked() {
    // Given
    let (mut app, moco) = syncing_app();

    // When
    press(&mut app, KeyCode::Char('m'));
    press(&mut app, KeyCode::Up);
    press(&mut app, KeyCode::Char('s'));

    // Then
    assert_eq!(moco.0.borrow().fetches.len(), 1);
    assert_eq!(moco.writes().len(), 1);
    let rows = rows_of(&mut app);
    assert!(row_containing(&rows, "Selected week").contains("(•)"));
}

#[test]
fn during_the_sync_enter_on_the_table_does_not_go_to_the_day() {
    // Given
    let (mut app, _moco) = syncing_app();
    press(&mut app, KeyCode::BackTab);
    press(&mut app, KeyCode::BackTab);

    // When
    press(&mut app, KeyCode::Enter);

    // Then
    assert!(rows_of(&mut app).join("\n").contains("Sync with Moco"));
}

/// Whether the Sync dialog is open.
fn shows_dialog(app: &mut App) -> bool {
    rows_of(app).join("\n").contains("Sync with Moco")
}

#[test]
fn esc_during_the_sync_keeps_the_dialog_open_while_the_current_day_is_written() {
    // Given
    let (mut app, _moco) = syncing_app();

    // When
    press(&mut app, KeyCode::Esc);

    // Then
    assert!(shows_dialog(&mut app));
    let rows = rows_of(&mut app);
    assert!(row_containing(&rows, "ma  9 nov │").contains('⠋'));
    assert!(rows.join("\n").contains(" Cancel "));
}

#[test]
fn esc_during_the_sync_stops_after_the_current_day_and_offers_close() {
    // Given
    let (mut app, moco) = syncing_app();
    press(&mut app, KeyCode::Esc);

    // When
    answer(&mut app, &moco, Ok(()));

    // Then
    assert_eq!(moco.writes().len(), 1);
    let rows = rows_of(&mut app);
    assert!(row_containing(&rows, "ma  9 nov │").contains('✓'));
    assert!(!row_containing(&rows, "di 10 nov │").contains('⠋'));
    assert!(rows.join("\n").contains(" Close "), "{rows:#?}");
    assert_eq!(app.tick_rate(), TickRate::Slow);
}

#[test]
fn cancel_during_the_sync_stops_after_the_current_day() {
    // Given
    let (mut app, moco) = syncing_app();
    press(&mut app, KeyCode::Char('c'));

    // When
    answer(&mut app, &moco, Err(MocoError("Locked".to_owned())));

    // Then
    assert_eq!(moco.writes().len(), 1);
    let rows = rows_of(&mut app);
    assert!(row_containing(&rows, "ma  9 nov │").contains('✗'));
    assert!(rows.join("\n").contains(" Close "), "{rows:#?}");
}

#[test]
fn esc_after_a_stopped_sync_closes_the_dialog() {
    // Given
    let (mut app, moco) = syncing_app();
    press(&mut app, KeyCode::Esc);
    press(&mut app, KeyCode::Esc);
    assert!(shows_dialog(&mut app));
    answer(&mut app, &moco, Ok(()));

    // When
    press(&mut app, KeyCode::Esc);

    // Then
    assert!(!shows_dialog(&mut app));
}

#[test]
fn when_the_sync_ends_cancel_becomes_close_without_a_new_comparison() {
    // Given
    let (mut app, moco) = syncing_app();
    answer(&mut app, &moco, Ok(()));
    answer(&mut app, &moco, Ok(()));
    assert!(rows_of(&mut app).join("\n").contains(" Cancel "));

    // When
    answer(&mut app, &moco, Ok(()));

    // Then
    let text = rows_of(&mut app).join("\n");
    assert!(text.contains(" Close "), "{text}");
    assert!(!text.contains(" Cancel "), "{text}");
    assert_eq!(moco.0.borrow().fetches.len(), 1);
    assert_eq!(app.tick_rate(), TickRate::Slow);
}

/// The app after [`syncing_app`] has written all sync differences.
fn synced_app() -> (App, FakeMoco) {
    let (mut app, moco) = syncing_app();
    for _ in 0..3 {
        answer(&mut app, &moco, Ok(()));
    }
    (app, moco)
}

#[test]
fn after_the_sync_choosing_the_same_range_compares_again_and_close_becomes_cancel() {
    // Given
    let (mut app, moco) = synced_app();
    let rows = rows_of(&mut app);
    assert!(row_containing(&rows, "ma  9 nov │").contains('✓'));

    // When
    press(&mut app, KeyCode::Char('w'));

    // Then
    assert_eq!(moco.0.borrow().fetches.len(), 2);
    let text = rows_of(&mut app).join("\n");
    assert!(text.contains("Comparing with Moco"), "{text}");
    assert!(!text.contains('✓'), "{text}");
    assert!(text.contains(" Cancel "), "{text}");
    assert!(!text.contains(" Close "), "{text}");
}

#[test]
fn after_the_sync_a_range_change_compares_the_new_range() {
    // Given
    let (mut app, moco) = synced_app();

    // When
    press(&mut app, KeyCode::Up);

    // Then
    assert_eq!(moco.0.borrow().fetches.len(), 2);
    let rows = rows_of(&mut app);
    assert!(row_containing(&rows, "Selected day").contains("(•)"));
}

#[test]
fn after_a_new_comparison_synchronize_syncs_again() {
    // Given
    let (mut app, moco) = synced_app();
    press(&mut app, KeyCode::Char('w'));
    app.handle_event(AppEvent::BookedActivities {
        request: moco.last_fetch(),
        activities: Ok(this_week()),
    });

    // When
    press(&mut app, KeyCode::Char('s'));

    // Then
    assert_eq!(moco.writes().len(), 4);
}

#[test]
fn before_the_sync_choosing_the_same_range_does_nothing() {
    // Given
    let (mut app, moco) = compared_app();

    // When
    press(&mut app, KeyCode::Char('w'));

    // Then
    assert_eq!(moco.0.borrow().fetches.len(), 1);
    assert!(rows_of(&mut app).join("\n").contains("ma  9 nov │"));
}

#[test]
fn during_the_sync_choosing_the_same_range_does_nothing() {
    // Given
    let (mut app, moco) = syncing_app();

    // When
    press(&mut app, KeyCode::Char('w'));

    // Then
    assert_eq!(moco.0.borrow().fetches.len(), 1);
    assert!(row_containing(&rows_of(&mut app), "ma  9 nov │").contains('⠋'));
}
