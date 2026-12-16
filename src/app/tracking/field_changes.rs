//! Accepted changes to the focused field and the selected day's periods,
//! recorded in the session.

use super::{
    TrackingScreen,
    field_editor::FieldValue,
    field_values::{self, Clearing},
    period_ops,
};
use crate::app::{focus::Focus, screen::ScreenContext};
use crate::domain::{Extent, PeriodType, Periods};

impl TrackingScreen {
    /// Toggles a focused checkbox on Enter (not editing), or starts editing a
    /// focused input field with its current value. Does nothing on the
    /// part-of-day field.
    pub(super) fn edit_or_toggle_focused_field(&mut self, cx: &mut ScreenContext) {
        let focus = self.focus();
        match focus.checkbox() {
            Some((period, period_type)) => self.toggle_period_type(period, period_type, cx),
            None if focus.takes_text() => {
                let day = cx.session.timesheet().day(self.selected_day());
                self.editor.start_with(&field_values::text(day, focus));
            }
            None => {}
        }
    }

    /// Checks or unchecks `period_type` on the period at `period`.
    pub(super) fn toggle_period_type(
        &mut self,
        period: usize,
        period_type: PeriodType,
        cx: &mut ScreenContext,
    ) {
        self.edit_selected_periods(cx, |periods| {
            periods.toggle_period_type(period, period_type)
        });
    }

    /// Switches the period at `period` to `extent` (see
    /// `period_ops::switch_extent`).
    pub(super) fn switch_extent(&mut self, period: usize, extent: Extent, cx: &mut ScreenContext) {
        let focus = self.edit_selected_periods(cx, |periods| {
            period_ops::switch_extent(periods, period, extent)
        });
        if let Some(focus) = focus {
            self.navigation.set_focus(focus);
        }
    }

    /// Empties an input field on Del (not editing), unchecks a checkbox or
    /// switches a part of day back to from–to, as an accepted change.
    pub(super) fn clear_focused_field(&mut self, cx: &mut ScreenContext) {
        let day = cx.session.timesheet().day(self.selected_day());
        match field_values::clearing(day, self.focus()) {
            Clearing::ResetExtent(period) => self.switch_extent(period, Extent::default(), cx),
            Clearing::Uncheck(period, period_type) => {
                self.toggle_period_type(period, period_type, cx)
            }
            Clearing::Empty => {
                let outcome = self.editor.accept_text(self.focus(), "");
                self.finish_editing(outcome, cx);
            }
            Clearing::Nothing => {}
        }
    }

    /// Writes an accepted value into the focused field.
    pub(super) fn write_focused_field(&mut self, value: FieldValue, cx: &mut ScreenContext) {
        let focus = self.focus();
        cx.session.edit_day(self.selected_day(), |day| {
            field_values::write(day, focus, value)
        });
    }

    /// Changes the selected day's periods as shown (see `Day::edit_as_shown`),
    /// as an accepted change.
    fn edit_selected_periods<R>(
        &self,
        cx: &mut ScreenContext,
        edit: impl FnOnce(&mut Periods) -> R,
    ) -> R {
        cx.session
            .edit_day(self.selected_day(), |day| day.edit_as_shown(edit))
    }

    /// Deletes the focused period (see `period_ops::delete`), once the
    /// dialog asking for it was confirmed.
    pub(super) fn delete_focused_period(&mut self, cx: &mut ScreenContext) {
        if let Focus::Period(focus) = self.focus() {
            let focus =
                self.edit_selected_periods(cx, |periods| period_ops::delete(periods, focus));
            self.navigation.set_focus(focus);
        }
    }
}
