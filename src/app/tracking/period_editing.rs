//! Period editing: the field editor and accepted changes to the focused
//! field and the selected day's periods, recorded in the session. Focus
//! moves as the change says, including after accepting the active input.

use ratatui::crossterm::event::KeyEvent;

use super::{
    field_editor::{AfterAccepting, EditorOutcome, FieldEditor, FieldValue},
    field_values::{self, Clearing},
    navigation::FocusNavigation,
    period_ops,
};
use crate::app::{
    active_input::ActiveInput, focus::Focus, keys::PeriodDefinition, screen::ScreenContext,
};
use crate::domain::{Extent, PeriodType, Periods, Timesheet};

/// Edits the selected day of a `FocusNavigation`: owns the active input of
/// the focused field and writes accepted changes into the session.
#[derive(Debug, Default)]
pub(super) struct PeriodEditing {
    /// The active input of the focused field, while it is being edited.
    editor: FieldEditor,
}

impl PeriodEditing {
    /// Returns whether the focused field is being edited.
    pub(super) fn is_editing(&self) -> bool {
        self.editor.is_editing()
    }

    /// Returns the active input, for drawing it.
    pub(super) fn input_mut(&mut self) -> Option<&mut ActiveInput> {
        self.editor.input_mut()
    }

    /// Returns the project suggestion for the active input of the field at
    /// `focus` (see `FieldEditor::project_suggestion`), for drawing it.
    pub(super) fn project_suggestion(&self, focus: Focus, timesheet: &Timesheet) -> Option<String> {
        self.editor.project_suggestion(focus, timesheet)
    }

    /// Handles a key while editing (see `FieldEditor::handle_key`).
    pub(super) fn handle_key(
        &mut self,
        key: KeyEvent,
        nav: &mut FocusNavigation,
        cx: &mut ScreenContext,
    ) {
        let outcome = self
            .editor
            .handle_key(key, nav.focus(), cx.session.timesheet());
        self.finish_editing(outcome, nav, cx);
    }

    /// Copies (Ctrl+C) the active input or the focused field's value.
    pub(super) fn copy(&self, nav: &FocusNavigation, cx: &mut ScreenContext) {
        let day = cx.session.timesheet().day(nav.selected());
        if let Err(message) = self.editor.copy(cx.clipboard, nav.focus(), day) {
            cx.notification.show(message);
        }
    }

    /// Pastes (Ctrl+V) the clipboard into the focused field, as an accepted
    /// change.
    pub(super) fn paste(&mut self, nav: &mut FocusNavigation, cx: &mut ScreenContext) {
        match self.editor.paste(cx.clipboard, nav.focus()) {
            Ok(outcome) => {
                self.finish_editing(outcome, nav, cx);
            }
            Err(message) => cx.notification.show(message),
        }
    }

    /// Changes the focused period as `definition` says (Alt+letter); does
    /// nothing on the day note.
    pub(super) fn define(
        &mut self,
        definition: PeriodDefinition,
        nav: &mut FocusNavigation,
        cx: &mut ScreenContext,
    ) {
        let Some(period) = nav.focus().period() else {
            return;
        };
        // Accept active input first; if that fails (an invalid time keeps the
        // active input and notifies), the shortcut does nothing.
        if self.editor.is_editing() {
            let outcome = self.editor.accept(nav.focus());
            if !self.finish_editing(outcome, nav, cx) {
                return;
            }
        }
        match definition {
            PeriodDefinition::ToggleType(period_type) => {
                toggle_period_type(period, period_type, nav, cx)
            }
            PeriodDefinition::SwitchExtent(extent) => switch_extent(period, extent, nav, cx),
        }
    }

    /// Starts editing the focused input field by typing `c`.
    pub(super) fn start_typing(&mut self, nav: &FocusNavigation, c: char) {
        self.editor.start_typing(nav.focus(), c);
    }

    /// Toggles a focused checkbox on Enter (not editing), or starts editing a
    /// focused input field with its current value. Does nothing on the
    /// part-of-day field.
    pub(super) fn edit_or_toggle(&mut self, nav: &mut FocusNavigation, cx: &mut ScreenContext) {
        let focus = nav.focus();
        match focus.checkbox() {
            Some((period, period_type)) => toggle_period_type(period, period_type, nav, cx),
            None if focus.takes_text() => {
                let day = cx.session.timesheet().day(nav.selected());
                self.editor.start_with(&field_values::text(day, focus));
            }
            None => {}
        }
    }

    /// Empties an input field on Del (not editing), unchecks a checkbox or
    /// switches a part of day back to from–to, as an accepted change.
    pub(super) fn clear(&mut self, nav: &mut FocusNavigation, cx: &mut ScreenContext) {
        let day = cx.session.timesheet().day(nav.selected());
        match field_values::clearing(day, nav.focus()) {
            Clearing::ResetExtent(period) => switch_extent(period, Extent::default(), nav, cx),
            Clearing::Uncheck(period, period_type) => {
                toggle_period_type(period, period_type, nav, cx)
            }
            Clearing::Empty => {
                let outcome = self.editor.accept_text(nav.focus(), "");
                self.finish_editing(outcome, nav, cx);
            }
            Clearing::Nothing => {}
        }
    }

    /// Deletes the focused period (see `period_ops::delete`), once the
    /// dialog asking for it was confirmed.
    pub(super) fn delete_focused(&mut self, nav: &mut FocusNavigation, cx: &mut ScreenContext) {
        if let Focus::Period(focus) = nav.focus() {
            let focus =
                edit_selected_periods(nav, cx, |periods| period_ops::delete(periods, focus));
            nav.set_focus(focus);
        }
    }

    /// Moves down like ↓ on Ctrl+Enter, except in the last period, where it
    /// adds a period after it (see `period_ops::add_after_the_last`; notifies
    /// if it can't). On the day note, which is below the last period, it
    /// does nothing.
    pub(super) fn down_or_add(&mut self, nav: &mut FocusNavigation, cx: &mut ScreenContext) {
        if !nav.focuses_last_period(cx.session.timesheet()) {
            nav.down_within_periods(cx.session.timesheet());
            return;
        }
        match cx
            .session
            .edit_day(nav.selected(), period_ops::add_after_the_last)
        {
            Ok(Some(focus)) => nav.set_focus(focus),
            Ok(None) => {}
            Err(text) => cx.notification.show(text),
        }
    }

    /// Writes an accepted value into the focused field and moves focus, or
    /// shows why the active input isn't valid. Returns whether it was accepted.
    fn finish_editing(
        &mut self,
        outcome: EditorOutcome,
        nav: &mut FocusNavigation,
        cx: &mut ScreenContext,
    ) -> bool {
        match outcome {
            EditorOutcome::Editing | EditorOutcome::Rejected => false,
            EditorOutcome::Invalid(message) => {
                cx.notification.show(message);
                false
            }
            EditorOutcome::Accepted { value, then } => {
                write_focused_field(value, nav, cx);
                self.move_after_accepting(then, nav, cx);
                true
            }
        }
    }

    /// Moves focus after the active input was accepted.
    fn move_after_accepting(
        &mut self,
        then: AfterAccepting,
        nav: &mut FocusNavigation,
        cx: &mut ScreenContext,
    ) {
        let timesheet = cx.session.timesheet();
        match then {
            AfterAccepting::Stay => {}
            AfterAccepting::Field(direction) => nav.in_tab_order(direction, timesheet),
            AfterAccepting::Down => self.down_or_add(nav, cx),
            AfterAccepting::Up => nav.up(timesheet),
        }
    }
}

/// Checks or unchecks `period_type` on the period at `period`.
fn toggle_period_type(
    period: usize,
    period_type: PeriodType,
    nav: &FocusNavigation,
    cx: &mut ScreenContext,
) {
    edit_selected_periods(nav, cx, |periods| {
        periods.toggle_period_type(period, period_type)
    });
}

/// Switches the period at `period` to `extent` (see
/// `period_ops::switch_extent`).
fn switch_extent(period: usize, extent: Extent, nav: &mut FocusNavigation, cx: &mut ScreenContext) {
    let focus = edit_selected_periods(nav, cx, |periods| {
        period_ops::switch_extent(periods, period, extent)
    });
    if let Some(focus) = focus {
        nav.set_focus(focus);
    }
}

/// Writes an accepted value into the focused field.
fn write_focused_field(value: FieldValue, nav: &FocusNavigation, cx: &mut ScreenContext) {
    let focus = nav.focus();
    cx.session
        .edit_day(nav.selected(), |day| field_values::write(day, focus, value));
}

/// Changes the selected day's periods as shown (see `Day::edit_as_shown`),
/// as an accepted change.
fn edit_selected_periods<R>(
    nav: &FocusNavigation,
    cx: &mut ScreenContext,
    edit: impl FnOnce(&mut Periods) -> R,
) -> R {
    cx.session
        .edit_day(nav.selected(), |day| day.edit_as_shown(edit))
}
