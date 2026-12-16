mod common;

use std::path::Path;

use common::*;
use jiff::civil::date;
use ratatui::{
    buffer::Buffer,
    crossterm::event::KeyCode,
    style::{Color, Modifier},
};
use tijdje::{
    app::{
        App,
        ports::{Moco, RequestId},
    },
    domain::{ActivityWrite, SyncRange},
};

const TITLE: &str = "Sync with Moco";

/// A `Moco` that never answers.
struct SilentMoco;

impl Moco for SilentMoco {
    fn fetch_booked_activities(&mut self, _request: RequestId, _range: SyncRange) {}

    fn write_day(&mut self, _request: RequestId, _writes: Vec<ActivityWrite>) {}
}

/// The sample on Friday 13 Nov, with a `Moco`, as with Moco credentials.
fn app() -> App {
    let mut app = app_with(SAMPLE, date(2026, 11, 13));
    app.set_moco(Box::new(SilentMoco));
    app
}

/// The app with the Sync dialog open.
fn app_with_dialog() -> App {
    let mut app = app();
    press(&mut app, KeyCode::F(5));
    app
}

fn buffer(app: &mut App) -> Buffer {
    render(app, 120, 24)
}

fn screen(app: &mut App) -> String {
    rows(&buffer(app)).join("\n")
}

/// The cell where `text` starts on the screen.
fn cell_of<'a>(buffer: &'a Buffer, text: &str) -> &'a ratatui::buffer::Cell {
    let y = u16::try_from(row_index(&rows(buffer), text)).unwrap();
    let x = column_of(buffer, y, text).unwrap_or_else(|| panic!("no {text:?}"));
    &buffer[(x, y)]
}

#[test]
fn f5_opens_the_sync_dialog_in_the_window_colors() {
    // Given
    let mut app = app();

    // When
    press(&mut app, KeyCode::F(5));

    // Then
    let buffer = buffer(&mut app);
    let title = cell_of(&buffer, TITLE);
    assert_eq!((title.fg, title.bg), (Color::Blue, Color::Gray));
    let label = cell_of(&buffer, "Selected week");
    assert_eq!(label.fg, Color::Black);
}

/// Whether the Sync dialog is open.
fn shows_dialog(app: &mut App) -> bool {
    screen(app).contains(TITLE)
}

/// The cell of the `index`th letter of the label `text` on the screen.
fn letter_of<'a>(buffer: &'a Buffer, text: &str, index: u16) -> &'a ratatui::buffer::Cell {
    let y = u16::try_from(row_index(&rows(buffer), text)).unwrap();
    let x = column_of(buffer, y, text).unwrap_or_else(|| panic!("no {text:?}"));
    &buffer[(x + index, y)]
}

#[test]
fn the_function_key_bar_shows_sync_on_f5() {
    // Given
    let mut app = app();

    // When
    let rows = rows(&buffer(&mut app));

    // Then
    assert!(rows[23].contains(" 5Sync"), "{:?}", rows[23]);
}

#[test]
fn f5_does_nothing_while_an_input_field_is_in_edit_mode() {
    // Given
    let mut app = app();
    press(&mut app, KeyCode::Enter);
    assert!(app.is_editing());

    // When
    press(&mut app, KeyCode::F(5));

    // Then
    assert!(!shows_dialog(&mut app));
    assert!(app.is_editing());
}

#[test]
fn f5_without_moco_credentials_says_which_are_needed() {
    // Given
    let mut app = app_with(SAMPLE, date(2026, 11, 13));
    app.set_moco_config_path(Path::new("/c/config.yaml"));

    // When
    press(&mut app, KeyCode::F(5));

    // Then
    let text = screen(&mut app);
    assert!(
        text.contains("Moco sync needs moco.account and moco.api_key in /c/config.yaml"),
        "{text}"
    );
    assert!(!text.contains(TITLE), "{text}");
}

#[test]
fn the_dialog_opens_with_selected_week_chosen_and_focused() {
    // When
    let mut app = app_with_dialog();

    // Then
    let buffer = buffer(&mut app);
    let text = rows(&buffer).join("\n");
    assert!(text.contains("( ) Selected day"), "{text}");
    assert!(text.contains("(•) Selected week"), "{text}");
    assert!(text.contains("( ) Selected month"), "{text}");
    let chosen = cell_of(&buffer, "(•) Selected week");
    assert_eq!((chosen.fg, chosen.bg), (Color::Black, Color::Cyan));
    assert_eq!(cell_of(&buffer, "( ) Selected day").bg, Color::Gray);
}

#[test]
fn each_range_shows_its_hotkey_in_blue() {
    // When
    let mut app = app_with_dialog();

    // Then
    let buffer = buffer(&mut app);
    let hotkey_offset = "( ) Selected ".len() as u16;
    for (label, letter) in [
        ("( ) Selected day", "d"),
        ("(•) Selected week", "w"),
        ("( ) Selected month", "m"),
    ] {
        let cell = letter_of(&buffer, label, hotkey_offset);
        assert_eq!((cell.symbol(), cell.fg), (letter, Color::Blue), "{label}");
    }
}

#[test]
fn up_and_down_change_the_range_and_stop_at_the_ends() {
    // Given
    let mut app = app_with_dialog();

    // When / Then
    press(&mut app, KeyCode::Down);
    assert!(screen(&mut app).contains("(•) Selected month"));
    press(&mut app, KeyCode::Down);
    assert!(screen(&mut app).contains("(•) Selected month"));
    press(&mut app, KeyCode::Up);
    press(&mut app, KeyCode::Up);
    press(&mut app, KeyCode::Up);
    let text = screen(&mut app);
    assert!(text.contains("(•) Selected day"), "{text}");
    assert!(text.contains("( ) Selected week"), "{text}");
}

#[test]
fn hotkeys_choose_a_range_without_alt() {
    // Given
    let mut app = app_with_dialog();

    // When / Then
    press(&mut app, KeyCode::Char('d'));
    assert!(screen(&mut app).contains("(•) Selected day"));
    press(&mut app, KeyCode::Char('M'));
    assert!(screen(&mut app).contains("(•) Selected month"));
    press(&mut app, KeyCode::Char('w'));
    assert!(screen(&mut app).contains("(•) Selected week"));
}

#[test]
fn synchronize_shows_disabled_and_its_hotkey_does_nothing() {
    // Given
    let mut app = app_with_dialog();

    // When
    press(&mut app, KeyCode::Char('s'));
    press(&mut app, KeyCode::Enter);

    // Then
    let buffer = buffer(&mut app);
    let hotkey = letter_of(&buffer, " Synchronize ", 1);
    assert_eq!((hotkey.fg, hotkey.bg), (Color::Black, Color::White));
    assert!(hotkey.modifier.contains(Modifier::DIM));
    assert!(
        letter_of(&buffer, " Synchronize ", 2)
            .modifier
            .contains(Modifier::DIM)
    );
    assert!(rows(&buffer).join("\n").contains(TITLE));
}

#[test]
fn tab_skips_the_empty_table_and_synchronize() {
    // Given
    let mut app = app_with_dialog();

    // When
    press(&mut app, KeyCode::Tab);

    // Then: Cancel is selected, and the chosen range looks normal
    let buffer = buffer(&mut app);
    assert_eq!(letter_of(&buffer, " Cancel ", 2).bg, Color::Cyan);
    assert_eq!(cell_of(&buffer, "(•) Selected week").bg, Color::Gray);
    assert_eq!(letter_of(&buffer, " Synchronize ", 2).bg, Color::White);
}

#[test]
fn tab_and_shift_tab_wrap_around() {
    // Given
    let mut app = app_with_dialog();

    // When / Then
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Tab);
    assert_eq!(
        cell_of(&buffer(&mut app), "(•) Selected week").bg,
        Color::Cyan
    );
    press(&mut app, KeyCode::BackTab);
    assert_eq!(letter_of(&buffer(&mut app), " Cancel ", 2).bg, Color::Cyan);
    press(&mut app, KeyCode::BackTab);
    assert_eq!(
        cell_of(&buffer(&mut app), "(•) Selected week").bg,
        Color::Cyan
    );
}

#[test]
fn left_does_not_select_disabled_synchronize() {
    // Given
    let mut app = app_with_dialog();
    press(&mut app, KeyCode::Tab);

    // When
    press(&mut app, KeyCode::Left);

    // Then
    assert_eq!(letter_of(&buffer(&mut app), " Cancel ", 2).bg, Color::Cyan);
}

#[test]
fn esc_closes_the_dialog() {
    // Given
    let mut app = app_with_dialog();

    // When
    press(&mut app, KeyCode::Esc);

    // Then
    assert!(!shows_dialog(&mut app));
}

#[test]
fn c_closes_the_dialog() {
    // Given
    let mut app = app_with_dialog();

    // When
    press(&mut app, KeyCode::Char('c'));

    // Then
    assert!(!shows_dialog(&mut app));
}

#[test]
fn enter_on_cancel_closes_the_dialog() {
    // Given
    let mut app = app_with_dialog();
    press(&mut app, KeyCode::Tab);

    // When
    press(&mut app, KeyCode::Enter);

    // Then
    assert!(!shows_dialog(&mut app));
}

#[test]
fn keys_do_not_reach_the_tracking_screen_while_the_dialog_is_open() {
    // Given
    let mut app = app_with_dialog();
    let day = app.selected_day();

    // When
    ctrl_key(&mut app, KeyCode::Up);
    ctrl(&mut app, 'q');

    // Then
    assert_eq!(app.selected_day(), day);
    assert!(shows_dialog(&mut app));
}

#[test]
fn help_lists_f5_in_the_general_group() {
    // Given
    let mut app = app();

    // When
    press(&mut app, KeyCode::F(1));

    // Then
    let rows = rows(&render(&mut app, 120, 60));
    let line = row_containing(&rows, "Sync worked time with Moco");
    assert!(line.contains("F5"), "{line}");
    assert!(row_index(&rows, "F5") < row_index(&rows, "Day navigation"));
}
