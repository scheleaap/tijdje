//! The Tracking screen's layout: the day list left, the period panel right.

use jiff::civil::Date;
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
};

use super::TrackingScreen;
use crate::domain::Timesheet;

const LEFT_PANEL_WIDTH: u16 = 46;

impl TrackingScreen {
    /// Draws the day list on the left and the period panel on the right.
    pub(in crate::app) fn render(
        &mut self,
        frame: &mut Frame,
        area: Rect,
        timesheet: &Timesheet,
        today: Date,
    ) {
        let [left, right] =
            Layout::horizontal([Constraint::Length(LEFT_PANEL_WIDTH), Constraint::Fill(1)])
                .areas(area);
        self.render_days(frame, left, timesheet, today);
        self.render_periods(frame, right, timesheet, today);
    }

    /// Draws the screen's open dialog, if any, centered on the whole frame.
    pub(in crate::app) fn render_dialog(&mut self, frame: &mut Frame) {
        if let Some(dialog) = &mut self.dialog {
            dialog.render(frame);
        }
    }
}
