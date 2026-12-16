//! Comparing with Moco in the Sync dialog: requests to a fake `Moco`,
//! answered through `App::handle_event`.

mod common;

use std::{cell::RefCell, rc::Rc};

use common::*;
use jiff::civil::{Date, date};
use ratatui::{
    buffer::{Buffer, Cell},
    crossterm::event::KeyCode,
    style::{Color, Modifier},
};
use tijdje::{
    app::{
        App, AppEvent, TickRate,
        ports::{Moco, MocoError, RequestId},
    },
    domain::{ActivityId, ActivityWrite, BookedActivity, Seconds, SyncRange, SyncRangeKind},
};

const COMPARING: &str = "Comparing with Moco…";

/// A `Moco` that records the requests made to it; clones share them.
#[derive(Default, Clone)]
struct FakeMoco(Rc<RefCell<Vec<(RequestId, SyncRange)>>>);

impl FakeMoco {
    /// Returns the requests made so far, oldest first.
    fn requests(&self) -> Vec<(RequestId, SyncRange)> {
        self.0.borrow().clone()
    }

    /// Returns the ID of the latest request.
    fn last_request(&self) -> RequestId {
        self.requests().last().expect("a request").0
    }
}

impl Moco for FakeMoco {
    fn fetch_booked_activities(&mut self, request: RequestId, range: SyncRange) {
        self.0.borrow_mut().push((request, range));
    }

    fn write_day(&mut self, _request: RequestId, _writes: Vec<ActivityWrite>) {}
}

/// Wed 11 Nov 2026, today and the selected day.
const TODAY: Date = date(2026, 11, 11);

/// Mon 9 Nov: 2h on Otto; Tue 10 Nov: 1h on otto and 1h on acme; Wed 11 Nov:
/// an open period on Otto.
const TIMESHEET_YAML: &str = r#"days:
  "2026-11-09":
    regular_expected_working_time_in_minutes: 432
    periods:
      - { from: "09:00", to: "11:00", project: Otto, notes: null, type: work }
  "2026-11-10":
    regular_expected_working_time_in_minutes: 432
    periods:
      - { from: "09:00", to: "10:00", project: otto, notes: null, type: work }
      - { from: "10:00", to: "11:00", project: acme, notes: null, type: work }
  "2026-11-11":
    regular_expected_working_time_in_minutes: 432
    periods:
      - { from: "09:00", to: null, project: Otto, notes: null, type: work }
"#;

/// The app on [`TIMESHEET_YAML`] with Moco credentials and `moco`.
fn app(moco: &FakeMoco) -> App {
    let mut app = app_with(TIMESHEET_YAML, TODAY);
    app.set_moco(Box::new(moco.clone()));
    app
}

/// The app with the Sync dialog open, and its fake `Moco`.
fn app_with_dialog() -> (App, FakeMoco) {
    let moco = FakeMoco::default();
    let mut app = app(&moco);
    press(&mut app, KeyCode::F(5));
    (app, moco)
}

/// A Moco activity on `date` lasting `minutes`.
fn activity(date: Date, minutes: i64) -> BookedActivity {
    BookedActivity {
        id: ActivityId(random_id()),
        date,
        seconds: Seconds(minutes * 60),
    }
}

/// Answers `request` with `activities`.
fn answer(app: &mut App, request: RequestId, activities: Vec<BookedActivity>) {
    app.handle_event(AppEvent::BookedActivities {
        request,
        activities: Ok(activities),
    });
}

/// Answers `request` with a failure saying `message`.
fn fail(app: &mut App, request: RequestId, message: &str) {
    app.handle_event(AppEvent::BookedActivities {
        request,
        activities: Err(MocoError(message.to_owned())),
    });
}

/// Mon 9 Nov booked 1h, Tue 10 Nov booked 1h: Mon differs.
fn this_week() -> Vec<BookedActivity> {
    vec![
        activity(date(2026, 11, 9), 60),
        activity(date(2026, 11, 10), 30),
        activity(date(2026, 11, 10), 30),
    ]
}

fn buffer(app: &mut App) -> Buffer {
    render(app, 120, 24)
}

fn screen(app: &mut App) -> String {
    rows(&buffer(app)).join("\n")
}

/// The cell of the second letter of the Synchronize button.
fn synchronize_cell(app: &mut App) -> Cell {
    let buffer = buffer(app);
    let y = u16::try_from(row_index(&rows(&buffer), " Synchronize ")).unwrap();
    let x = column_of(&buffer, y, " Synchronize ").unwrap();
    buffer[(x + 2, y)].clone()
}

/// Whether the Synchronize button shows disabled.
fn synchronize_is_disabled(app: &mut App) -> bool {
    synchronize_cell(app).modifier.contains(Modifier::DIM)
}

#[test]
fn opening_the_dialog_requests_the_booked_time_of_the_selected_week() {
    // When
    let (_app, moco) = app_with_dialog();

    // Then
    let requests = moco.requests();
    assert_eq!(requests.len(), 1);
    assert_eq!(
        requests[0].1,
        SyncRange {
            first: date(2026, 11, 9),
            last: date(2026, 11, 13),
        }
    );
}

#[test]
fn while_comparing_the_table_shows_a_spinner_without_headers() {
    // When
    let (mut app, _moco) = app_with_dialog();

    // Then
    let text = screen(&mut app);
    let row = row_containing(&rows(&buffer(&mut app)), COMPARING).to_owned();
    assert!(row.contains(&format!("⠋ {COMPARING}")), "{row}");
    assert!(!text.contains("Tijdje │"), "{text}");
}

#[test]
fn the_spinner_animates_on_fast_ticks_while_comparing() {
    // Given
    let (mut app, moco) = app_with_dialog();
    assert_eq!(app.tick_rate(), TickRate::Fast);

    // When
    app.handle_event(AppEvent::Tick);

    // Then
    let rows = rows(&buffer(&mut app));
    assert!(row_containing(&rows, COMPARING).contains("⠙"));
    answer(&mut app, moco.last_request(), this_week());
    assert_eq!(app.tick_rate(), TickRate::Slow);
}

#[test]
fn results_list_each_difference_below_the_headers() {
    // Given
    let (mut app, moco) = app_with_dialog();

    // When
    answer(&mut app, moco.last_request(), this_week());

    // Then
    let rows = rows(&buffer(&mut app));
    let headers = row_index(&rows, "Day       │");
    assert_eq!(
        sync_table_row(&rows, "Day       │"),
        "Day       │                       Tijdje │                         Moco   │"
    );
    assert_eq!(
        sync_table_row(&rows, "ma  9 nov │"),
        "ma  9 nov │                        2h00m │                        1h00m   │"
    );
    assert!(row_index(&rows, "ma  9 nov │") > headers);
    assert!(!rows.join("\n").contains("di 10 nov │"));
    assert!(!rows.join("\n").contains(COMPARING));
}

#[test]
fn booked_time_that_is_not_a_whole_minute_shows_its_seconds() {
    // Given: Mon booked 1h59m59s for 2h worked
    let (mut app, moco) = app_with_dialog();
    let booked = vec![BookedActivity {
        id: ActivityId(random_id()),
        date: date(2026, 11, 9),
        seconds: Seconds(7199),
    }];

    // When
    answer(&mut app, moco.last_request(), booked);

    // Then
    let rows = rows(&buffer(&mut app));
    assert_eq!(
        sync_table_row(&rows, "ma  9 nov │"),
        "ma  9 nov │                        2h00m │                     1h59m59s   │"
    );
}

#[test]
fn an_excluded_day_shows_its_reason_in_place_of_the_times() {
    // Given
    let (mut app, moco) = app_with_dialog();

    // When
    answer(&mut app, moco.last_request(), this_week());

    // Then
    let rows = rows(&buffer(&mut app));
    let row = sync_table_row(&rows, "wo 11 nov │");
    assert!(row.starts_with("wo 11 nov │ Open period 0900–"), "{row}");
    assert!(row.ends_with("   │"), "{row}");
    assert_eq!(
        row.matches('│').count(),
        2,
        "spans both time columns: {row}"
    );
}

#[test]
fn without_differences_the_table_says_so_and_synchronize_stays_disabled() {
    // Given: Selected day on Tue 10 Nov, booked as worked
    let moco = FakeMoco::default();
    let mut app = app(&moco);
    ctrl_key(&mut app, KeyCode::Up);
    press(&mut app, KeyCode::F(5));
    press(&mut app, KeyCode::Char('d'));

    // When
    answer(&mut app, moco.last_request(), this_week());

    // Then
    let text = screen(&mut app);
    assert!(text.contains("No differences"), "{text}");
    assert!(!text.contains("Tijdje │"), "{text}");
    assert!(synchronize_is_disabled(&mut app));
}

#[test]
fn with_a_difference_synchronize_is_enabled() {
    // Given
    let (mut app, moco) = app_with_dialog();

    // When
    answer(&mut app, moco.last_request(), this_week());
    press(&mut app, KeyCode::Tab); // the table
    press(&mut app, KeyCode::Tab);

    // Then
    assert!(!synchronize_is_disabled(&mut app));
    assert_eq!(synchronize_cell(&mut app).bg, Color::Cyan);
}

#[test]
fn a_range_change_starts_a_new_comparison_and_ignores_the_earlier_one() {
    // Given
    let (mut app, moco) = app_with_dialog();
    let week = moco.last_request();
    answer(&mut app, week, this_week());

    // When
    press(&mut app, KeyCode::Char('m'));
    answer(&mut app, week, this_week());

    // Then
    let requests = moco.requests();
    assert_eq!(requests.len(), 2);
    assert_eq!(requests[1].1, SyncRange::new(TODAY, SyncRangeKind::Month));
    assert!(screen(&mut app).contains(COMPARING));
    assert!(synchronize_is_disabled(&mut app));
}

#[test]
fn the_comparison_uses_unsaved_changes() {
    // Given: Mon 9 Nov's project changed from Otto to acme, unsaved
    let moco = FakeMoco::default();
    let mut app = app(&moco);
    ctrl_key(&mut app, KeyCode::Up);
    ctrl_key(&mut app, KeyCode::Up);
    tab_to(&mut app, tijdje::app::Field::Project);
    press(&mut app, KeyCode::Enter);
    ctrl(&mut app, 'u');
    type_text(&mut app, "acme");
    press(&mut app, KeyCode::Enter);
    assert!(app.has_unsaved_changes());
    press(&mut app, KeyCode::F(5));

    // When
    answer(&mut app, moco.last_request(), this_week());

    // Then
    let rows = rows(&buffer(&mut app));
    assert_eq!(
        sync_table_row(&rows, "ma  9 nov │"),
        "ma  9 nov │                           0m │                        1h00m   │"
    );
}

#[test]
fn a_range_change_moves_focus_from_synchronize_to_cancel() {
    // Given
    let (mut app, moco) = app_with_dialog();
    answer(&mut app, moco.last_request(), this_week());
    press(&mut app, KeyCode::Tab); // the table
    press(&mut app, KeyCode::Tab);

    // When
    press(&mut app, KeyCode::Char('d'));

    // Then
    let buffer = buffer(&mut app);
    let y = u16::try_from(row_index(&rows(&buffer), " Cancel ")).unwrap();
    let x = column_of(&buffer, y, " Cancel ").unwrap();
    assert_eq!(buffer[(x + 2, y)].bg, Color::Cyan);
}

const NO_NETWORK: &str = "Can't reach Moco: no network";

const COMPARISON_FAILED: &str = "✗ Comparing with Moco failed";

#[test]
fn a_failed_comparison_shows_one_error_row_without_headers() {
    // Given
    let (mut app, moco) = app_with_dialog();

    // When
    fail(&mut app, moco.last_request(), NO_NETWORK);

    // Then
    let buffer = buffer(&mut app);
    let rows = rows(&buffer);
    let text = rows.join("\n");
    assert!(!text.contains("Tijdje │"), "{text}");
    assert!(!text.contains(COMPARING), "{text}");
    let y = u16::try_from(row_index(&rows, COMPARISON_FAILED)).unwrap();
    let x = column_of(&buffer, y, COMPARISON_FAILED).unwrap();
    assert_eq!(buffer[(x, y)].bg, Color::Red);
    assert_eq!(app.tick_rate(), TickRate::Slow);
}

#[test]
fn a_failed_comparison_shows_its_message_below_the_table_wrapped() {
    // Given
    let (mut app, moco) = app_with_dialog();
    let message = "Could not reach Moco: io: Connection refused (os error 111) while connecting";

    // When
    fail(&mut app, moco.last_request(), message);

    // Then
    let rows = rows(&buffer(&mut app));
    let first = row_index(&rows, "Could not reach Moco:");
    assert!(first > row_index(&rows, COMPARISON_FAILED), "{rows:#?}");
    assert!(rows[first + 1].contains("connecting"), "{rows:#?}");
    assert!(first < row_index(&rows, " Cancel "), "{rows:#?}");
}

#[test]
fn after_a_failure_retry_replaces_synchronize() {
    // Given
    let (mut app, moco) = app_with_dialog();

    // When
    fail(&mut app, moco.last_request(), NO_NETWORK);

    // Then
    let rows = rows(&buffer(&mut app));
    let buttons = row_containing(&rows, " Cancel ");
    assert!(buttons.contains(" Retry    Cancel "), "{buttons}");
    assert!(!buttons.contains("Synchronize"), "{buttons}");
}

#[test]
fn retry_shows_its_hotkey_r_in_blue() {
    // Given
    let (mut app, moco) = app_with_dialog();

    // When
    fail(&mut app, moco.last_request(), NO_NETWORK);

    // Then
    let buffer = buffer(&mut app);
    let y = u16::try_from(row_index(&rows(&buffer), " Retry ")).unwrap();
    let x = column_of(&buffer, y, " Retry ").unwrap();
    assert_eq!(buffer[(x + 1, y)].symbol(), "R");
    assert_eq!(buffer[(x + 1, y)].fg, Color::Blue);
}

#[test]
fn hotkey_s_does_not_retry() {
    // Given
    let (mut app, moco) = app_with_dialog();
    fail(&mut app, moco.last_request(), NO_NETWORK);

    // When
    press(&mut app, KeyCode::Char('s'));

    // Then
    assert_eq!(moco.requests().len(), 1);
}

#[test]
fn hotkey_r_retries_the_comparison_for_the_same_range() {
    // Given
    let (mut app, moco) = app_with_dialog();
    let failed = moco.last_request();
    fail(&mut app, failed, NO_NETWORK);

    // When
    press(&mut app, KeyCode::Char('r'));

    // Then
    let requests = moco.requests();
    assert_eq!(requests.len(), 2);
    assert_ne!(requests[1].0, failed);
    assert_eq!(requests[1].1, requests[0].1);
    let text = screen(&mut app);
    assert!(text.contains(COMPARING), "{text}");
    assert!(!text.contains(NO_NETWORK), "{text}");
    assert_eq!(app.tick_rate(), TickRate::Fast);
}

#[test]
fn enter_in_the_range_presses_retry_as_the_default_button() {
    // Given
    let (mut app, moco) = app_with_dialog();
    fail(&mut app, moco.last_request(), NO_NETWORK);

    // When
    press(&mut app, KeyCode::Enter);

    // Then
    assert_eq!(moco.requests().len(), 2);
}

#[test]
fn a_successful_retry_brings_synchronize_back() {
    // Given: Retry pressed from its own focus
    let (mut app, moco) = app_with_dialog();
    fail(&mut app, moco.last_request(), NO_NETWORK);
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Enter);
    assert_eq!(moco.requests().len(), 2);

    // When
    answer(&mut app, moco.last_request(), this_week());

    // Then
    let text = screen(&mut app);
    assert!(!text.contains("Retry"), "{text}");
    assert!(
        text.contains("ma  9 nov │                        2h00m │"),
        "{text}"
    );
    assert!(!synchronize_is_disabled(&mut app));
}

#[test]
fn a_range_change_after_a_failure_starts_a_new_comparison() {
    // Given
    let (mut app, moco) = app_with_dialog();
    fail(&mut app, moco.last_request(), NO_NETWORK);

    // When
    press(&mut app, KeyCode::Char('d'));

    // Then
    let requests = moco.requests();
    assert_eq!(requests.len(), 2);
    assert_eq!(requests[1].1, SyncRange::new(TODAY, SyncRangeKind::Day));
    let text = screen(&mut app);
    assert!(text.contains(COMPARING), "{text}");
    assert!(!text.contains("Retry"), "{text}");
}

#[test]
fn a_late_failure_of_an_earlier_request_is_ignored() {
    // Given
    let (mut app, moco) = app_with_dialog();
    let week = moco.last_request();
    press(&mut app, KeyCode::Char('m'));

    // When
    fail(&mut app, week, NO_NETWORK);

    // Then
    let text = screen(&mut app);
    assert!(text.contains(COMPARING), "{text}");
    assert!(!text.contains(NO_NETWORK), "{text}");
}
