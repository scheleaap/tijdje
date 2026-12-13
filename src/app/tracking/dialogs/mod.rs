//! The Tracking screen's dialogs: asking to delete a period, and "Go to
//! date". While one is open, it has the keyboard, so global keys do nothing.

mod go_to_date;

use jiff::civil::Date;
use ratatui::{Frame, crossterm::event::KeyEvent};

use self::go_to_date::{GoToDate, GoToDateOutcome};
use crate::{
    app::{
        dialog::Dialog,
        focus::Focus,
        render::dialogs::{DialogInput, render_dialog},
        screen::ScreenContext,
    },
    domain::{Day, Period},
};

/// A button of the dialog asking to delete a period.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum DeleteChoice {
    Delete,
    Cancel,
}

/// A dialog open over the Tracking screen.
pub(super) enum ScreenDialog {
    DeletePeriod(Dialog<DeleteChoice>),
    GoToDate(GoToDate),
}

/// What the Tracking screen must do after a key in one of its dialogs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum DialogOutcome {
    /// Keep the dialog open.
    Open,
    /// Close the dialog.
    Close,
    /// Close the dialog and delete the focused period.
    DeletePeriod,
    /// Close the dialog and go to this day.
    GoTo(Date),
}

impl ScreenDialog {
    /// Asks whether to delete the period that `focus` is on in `day`. The
    /// empty period of a day without periods can't be deleted, and the day
    /// note isn't a period.
    pub(super) fn delete_period(day: &Day, focus: Focus) -> Option<Self> {
        let period = focus.period().filter(|_| !day.shows_empty_period())?;
        let label = day
            .periods
            .get(period)
            .map(Period::label)
            .unwrap_or_default();
        Some(Self::DeletePeriod(Dialog {
            title: "Delete period",
            message: format!("Delete period {label}?"),
            buttons: vec![
                ("Delete", DeleteChoice::Delete),
                ("Cancel", DeleteChoice::Cancel),
            ],
            selected: 0,
        }))
    }

    /// Returns the "Go to date" dialog as it opens.
    pub(super) fn go_to_date() -> Self {
        Self::GoToDate(GoToDate::new())
    }

    /// Handles a key while the dialog is open; returns what the screen must
    /// do. Notifications go to `cx` directly.
    pub(super) fn handle_key(&mut self, key: KeyEvent, cx: &mut ScreenContext) -> DialogOutcome {
        match self {
            Self::DeletePeriod(dialog) => match dialog.handle_key(key.code, DeleteChoice::Cancel) {
                None => DialogOutcome::Open,
                Some(DeleteChoice::Delete) => DialogOutcome::DeletePeriod,
                Some(DeleteChoice::Cancel) => DialogOutcome::Close,
            },
            Self::GoToDate(go_to_date) => {
                match go_to_date.handle_key(key, cx.clipboard, cx.today) {
                    None => DialogOutcome::Open,
                    Some(GoToDateOutcome::Notify(text)) => {
                        cx.notification.show(text);
                        DialogOutcome::Open
                    }
                    Some(GoToDateOutcome::Cancel) => DialogOutcome::Close,
                    Some(GoToDateOutcome::GoTo(date)) => DialogOutcome::GoTo(date),
                }
            }
        }
    }

    /// Draws the dialog centered on the whole frame.
    pub(super) fn render(&mut self, frame: &mut Frame) {
        match self {
            Self::DeletePeriod(dialog) => render_dialog(frame, dialog, Some(dialog.selected), None),
            Self::GoToDate(go_to_date) => {
                let selected = go_to_date.shown_selected_button();
                let input = DialogInput {
                    input: &mut go_to_date.input,
                    focused: go_to_date.input_focused,
                };
                render_dialog(frame, &go_to_date.dialog, selected, Some(input));
            }
        }
    }
}
