//! Navigating the Sync dialog's list of sync differences and jumping to a
//! day from it.

mod common;

use common::*;
use jiff::civil::{Date, date};
use ratatui::{buffer::Buffer, crossterm::event::KeyCode, style::Color};
use tijdje::{
    app::{
        App, AppEvent,
        ports::{Moco, MocoError, RequestId},
    },
    domain::{ActivityId, ActivityWrite, BookedActivity, Seconds, SyncRange},
};

/// Wed 11 Nov 2026, today and the selected day.
const TODAY: Date = date(2026, 11, 11);

/// A `Moco` that only remembers the latest request.
#[derive(Default, Clone)]
struct FakeMoco(std::rc::Rc<std::cell::Cell<Option<RequestId>>>);

impl FakeMoco {
    /// Returns the ID of the latest request.
    fn last_request(&self) -> RequestId {
        self.0.get().expect("a request")
    }
}

impl Moco for FakeMoco {
    fn fetch_booked_activities(&mut self, request: RequestId, _range: SyncRange) {
        self.0.set(Some(request));
    }

    fn write_day(&mut self, request: RequestId, _writes: Vec<ActivityWrite>) {
        self.0.set(Some(request));
    }
}

/// The app with the Sync dialog open on an empty timesheet, and its fake
/// `Moco`.
fn app_with_dialog() -> (App, FakeMoco) {
    let moco = FakeMoco::default();
    let mut app = app_with("days: {}\n", TODAY);
    app.set_moco(Box::new(moco.clone()));
    press(&mut app, KeyCode::F(5));
    (app, moco)
}

/// Answers the latest request with 1h booked on each of `days`, which then
/// all differ from Tijdje's empty timesheet.
fn answer_with_booked(app: &mut App, moco: &FakeMoco, days: &[Date]) {
    let activities = days
        .iter()
        .map(|&date| BookedActivity {
            id: ActivityId(random_id()),
            date,
            seconds: Seconds(3600),
        })
        .collect();
    app.handle_event(AppEvent::BookedActivities {
        request: moco.last_request(),
        activities: Ok(activities),
    });
}

/// The weekdays of the week of [`TODAY`], Mon 9 to Fri 13 Nov.
fn this_week() -> Vec<Date> {
    (9..=13).map(|day| date(2026, 11, day)).collect()
}

/// The app with the Sync dialog showing a row for each weekday of the week.
fn app_with_week_of_rows() -> App {
    let (mut app, moco) = app_with_dialog();
    answer_with_booked(&mut app, &moco, &this_week());
    app
}

fn buffer(app: &mut App) -> Buffer {
    render(app, 120, 24)
}

/// The background of the dialog row with `text`: its first cell after the
/// frame and margin.
fn row_background(app: &mut App, text: &str) -> Color {
    let buffer = buffer(app);
    let y = u16::try_from(row_index(&rows(&buffer), text)).unwrap();
    let x = column_of(&buffer, y, text).unwrap_or_else(|| panic!("no {text:?}"));
    buffer[(x, y)].bg
}

#[test]
fn tab_from_the_range_focuses_the_first_row_in_the_selection_colors() {
    // Given
    let mut app = app_with_week_of_rows();

    // When
    press(&mut app, KeyCode::Tab);

    // Then
    assert_eq!(row_background(&mut app, "ma  9 nov │"), Color::Cyan);
    assert_eq!(row_background(&mut app, "di 10 nov │"), Color::Gray);
}

#[test]
fn tab_skips_the_table_without_day_rows() {
    // Given: still comparing
    let (mut app, _moco) = app_with_dialog();

    // When
    press(&mut app, KeyCode::Tab);

    // Then: on Cancel, as Synchronize is disabled
    assert_eq!(row_background(&mut app, " Cancel "), Color::Cyan);
}

#[test]
fn the_selected_row_looks_normal_once_the_table_loses_focus() {
    // Given
    let mut app = app_with_week_of_rows();
    press(&mut app, KeyCode::Tab);

    // When
    press(&mut app, KeyCode::Tab);

    // Then
    assert_eq!(row_background(&mut app, "ma  9 nov │"), Color::Gray);
    assert_eq!(row_background(&mut app, " Synchronize "), Color::Cyan);
}

#[test]
fn shift_tab_from_synchronize_focuses_the_table() {
    // Given
    let mut app = app_with_week_of_rows();
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Tab);

    // When
    press(&mut app, KeyCode::BackTab);

    // Then
    assert_eq!(row_background(&mut app, "ma  9 nov │"), Color::Cyan);
}

/// The weekdays from Mon 2 to Fri 13 Nov 2026.
fn two_weeks() -> Vec<Date> {
    [2, 3, 4, 5, 6, 9, 10, 11, 12, 13]
        .map(|day| date(2026, 11, day))
        .to_vec()
}

/// The app with the Sync dialog on Selected month, showing a row for each
/// of [`two_weeks`], and the table focused.
fn app_with_focused_table_of_two_weeks() -> App {
    let (mut app, moco) = app_with_dialog();
    press(&mut app, KeyCode::Char('m'));
    answer_with_booked(&mut app, &moco, &two_weeks());
    press(&mut app, KeyCode::Tab);
    app
}

/// The text of the table's day rows below its column headers, from the
/// table's left edge, which leaves out the day list behind the dialog.
fn table_rows(app: &mut App) -> Vec<String> {
    let rows = rows(&buffer(app));
    let headers = row_index(&rows, "Day       │");
    let left = rows[headers][..rows[headers].find("Day       │").unwrap()]
        .chars()
        .count();
    rows[headers + 1..]
        .iter()
        .map(|row| row.chars().skip(left).collect::<String>())
        .take_while(|row| row.contains(" nov │ "))
        .collect()
}

#[test]
fn down_and_up_move_the_selection() {
    // Given
    let mut app = app_with_focused_table_of_two_weeks();

    // When
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Up);

    // Then
    assert_eq!(row_background(&mut app, "ma  2 nov │"), Color::Gray);
    assert_eq!(row_background(&mut app, "di  3 nov │"), Color::Cyan);
}

#[test]
fn the_selection_stops_at_the_first_and_the_last_row() {
    // Given
    let mut app = app_with_focused_table_of_two_weeks();

    // When
    press(&mut app, KeyCode::Up);

    // Then
    assert_eq!(row_background(&mut app, "ma  2 nov │"), Color::Cyan);
    for _ in 0..12 {
        press(&mut app, KeyCode::Down);
    }
    assert_eq!(row_background(&mut app, "vr 13 nov │"), Color::Cyan);
}

#[test]
fn the_table_scrolls_to_keep_the_selection_in_view_below_the_headers() {
    // Given: 8 of the 10 rows fit
    let mut app = app_with_focused_table_of_two_weeks();
    assert_eq!(table_rows(&mut app).len(), 8);

    // When
    for _ in 0..9 {
        press(&mut app, KeyCode::Down);
    }

    // Then
    let shown = table_rows(&mut app);
    assert!(shown[0].starts_with("wo  4 nov │"), "{shown:#?}");
    assert!(shown[7].starts_with("vr 13 nov │"), "{shown:#?}");
    assert_eq!(row_background(&mut app, "vr 13 nov │"), Color::Cyan);
    for _ in 0..8 {
        press(&mut app, KeyCode::Up);
    }
    let shown = table_rows(&mut app);
    assert!(shown[0].starts_with("di  3 nov │"), "{shown:#?}");
    assert!(shown[7].starts_with("do 12 nov │"), "{shown:#?}");
}

#[test]
fn a_long_error_shrinks_the_table_to_keep_the_dialog_on_the_screen() {
    // Given: every day refused with an error of about 5 lines
    let mut app = app_with_focused_table_of_two_weeks();
    let moco = FakeMoco::default();
    app.set_moco(Box::new(moco.clone()));
    press(&mut app, KeyCode::Char('s'));
    let error = format!("{} the end", "is locked; ".repeat(30));
    for _ in two_weeks() {
        app.handle_event(AppEvent::DayWritten {
            request: moco.last_request(),
            result: Err(MocoError(error.clone())),
        });
    }

    // When
    for _ in 0..6 {
        press(&mut app, KeyCode::Down);
    }

    // Then: fewer day rows, the selected one among them, and the error and
    // the buttons fit
    assert!((1..8).contains(&table_rows(&mut app).len()));
    assert_eq!(row_background(&mut app, "di 10 nov │"), Color::Cyan);
    let text = rows(&buffer(&mut app)).join("\n");
    assert!(text.contains("the end"), "{text}");
    assert!(text.contains(" Close "), "{text}");
}

#[test]
fn enter_on_a_day_row_closes_the_dialog_and_selects_that_day() {
    // Given
    let mut app = app_with_focused_table_of_two_weeks();
    for _ in 0..6 {
        press(&mut app, KeyCode::Down);
    }

    // When
    press(&mut app, KeyCode::Enter);

    // Then
    let text = rows(&buffer(&mut app)).join("\n");
    assert!(!text.contains("Sync with Moco"), "{text}");
    assert_eq!(app.selected_day(), date(2026, 11, 10));
}

#[test]
fn enter_on_a_day_row_selects_a_day_outside_the_shown_day_list() {
    // Given
    let mut app = app_with_focused_table_of_two_weeks();

    // When
    press(&mut app, KeyCode::Enter);

    // Then
    assert_eq!(app.selected_day(), date(2026, 11, 2));
    assert!(rows(&buffer(&mut app)).join("\n").contains("ma  2 nov"));
}

#[test]
fn a_range_change_moves_focus_from_the_table_to_the_range() {
    // Given
    let mut app = app_with_focused_table_of_two_weeks();

    // When
    press(&mut app, KeyCode::Char('w'));

    // Then
    assert_eq!(row_background(&mut app, "Selected week"), Color::Cyan);
    assert_ne!(row_background(&mut app, " Cancel "), Color::Cyan);
}
