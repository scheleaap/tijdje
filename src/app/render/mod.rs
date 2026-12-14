//! Drawing the application state in the style of Midnight Commander, one
//! submodule per screen part.

pub(super) mod dialogs;
mod help_and_keys;
pub(super) mod style;
mod sync_dialog;

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    widgets::Paragraph,
};

use self::{
    dialogs::{render_dialog, render_notification},
    help_and_keys::{render_function_keys, render_help_window},
    sync_dialog::render_sync_dialog,
};
use super::{App, Overlay};

const MIN_WIDTH: u16 = 120;
const MIN_HEIGHT: u16 = 24;

impl App {
    /// Draws the whole screen: the Tracking screen, the function-key bar and
    /// whatever is open over them, or a message if the terminal is too small.
    pub fn render(&mut self, frame: &mut Frame) {
        let area = frame.area();
        if area.width < MIN_WIDTH || area.height < MIN_HEIGHT {
            render_too_small(frame, area);
            return;
        }
        let [main, keys] =
            Layout::vertical([Constraint::Fill(1), Constraint::Length(1)]).areas(area);
        self.tracking
            .render(frame, main, self.doc.timesheet(), self.today);
        if let Overlay::Help(help) = &mut self.overlay {
            render_help_window(frame, main, help);
        }
        render_function_keys(frame, keys);
        if let Some(text) = self.notification.text() {
            render_notification(frame, main, text);
        }
        self.tracking.render_dialog(frame);
        match &self.overlay {
            Overlay::Dialog(dialog) => render_dialog(frame, dialog, Some(dialog.selected), None),
            Overlay::Sync(sync) => render_sync_dialog(frame, sync),
            Overlay::None | Overlay::Help(_) => {}
        }
    }
}

fn render_too_small(frame: &mut Frame, area: Rect) {
    let text = format!(
        "Terminal too small: need at least {MIN_WIDTH}×{MIN_HEIGHT}, have {}×{}",
        area.width, area.height
    );
    frame.render_widget(Paragraph::new(text), area);
}
