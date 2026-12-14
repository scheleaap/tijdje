//! The Help window and the function-key bar.

use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout, Rect},
    text::{Line, Span},
    widgets::{Block, Clear, Padding, Paragraph},
};

use super::style::{
    HELP, HELP_HEADING, HELP_TITLE, KEY_LABEL, KEY_NUMBER, SHADOW_OFFSET, fit, render_shadow,
    to_u16,
};
use crate::app::help::{HelpLine, HelpWindow, help_lines};

/// The width of the Help window's key column, including the gap to the action.
const HELP_KEY_WIDTH: usize = 30;
/// The Help window's frame: one cell on each side.
const HELP_FRAME_SIZE: u16 = 2;
/// In the Help window's bottom frame while not all lines fit.
const HELP_SCROLL_HINT: &str = " ↑↓ PgUp/PgDn scroll ";

/// Draws the function-key bar: ten slots stretched evenly over the full width.
pub(super) fn render_function_keys(frame: &mut Frame, area: Rect) {
    let labels = ["Help", "Track", "", "", "Sync", "", "", "", "", ""];
    let slots = Layout::horizontal(labels.map(|_| Constraint::Fill(1))).split(area);
    labels
        .iter()
        .zip(slots.iter())
        .enumerate()
        .for_each(|(i, (label, &slot))| {
            let line = Line::from(vec![
                Span::styled(format!("{:>2}", i + 1), KEY_NUMBER),
                Span::raw(*label),
            ]);
            frame.render_widget(Paragraph::new(line).style(KEY_LABEL), slot);
        });
}

/// Draws the Help window centered over `area`, scrolled as far as `help`
/// says. If not all lines fit, the bottom frame says how to scroll.
pub(super) fn render_help_window(frame: &mut Frame, area: Rect, help: &mut HelpWindow) {
    let lines: Vec<Line> = help_lines().into_iter().map(help_line).collect();
    let window = help_window_area(area, &lines);
    let shown_lines = usize::from(window.height.saturating_sub(HELP_FRAME_SIZE));
    help.fit(lines.len(), shown_lines);
    let block = Block::bordered()
        .title(Span::styled(" Help ", HELP_TITLE))
        .title_alignment(Alignment::Center)
        .padding(Padding::horizontal(1))
        .style(HELP);
    let block = if lines.len() > shown_lines {
        block.title_bottom(Line::styled(HELP_SCROLL_HINT, HELP_TITLE).centered())
    } else {
        block
    };
    render_shadow(frame, window);
    frame.render_widget(Clear, window);
    frame.render_widget(
        Paragraph::new(lines)
            .block(block)
            .scroll((to_u16(help.first_line()), 0)),
        window,
    );
}

/// Returns where the Help window goes, centered over `area`: as large as `lines`
/// with the frame and padding need, but leaving room for the shadow.
fn help_window_area(area: Rect, lines: &[Line]) -> Rect {
    let content_width = lines.iter().map(Line::width).max().unwrap_or_default();
    // The frame and the padding on both sides.
    let chrome_width = HELP_FRAME_SIZE + 2;
    let width = (to_u16(content_width) + chrome_width).min(area.width - SHADOW_OFFSET.0);
    // One row of margin above the window, and one below it for the shadow.
    let height = (to_u16(lines.len()) + HELP_FRAME_SIZE).min(area.height - 2 * SHADOW_OFFSET.1);
    Rect {
        x: area.x + (area.width - width) / 2,
        y: area.y + (area.height - height) / 2,
        width,
        height,
    }
}

/// Returns a line of the Help window: a heading, or a shortcut's key and action in
/// two columns.
fn help_line(line: HelpLine) -> Line<'static> {
    match line {
        HelpLine::Heading(heading) => Line::styled(heading, HELP_HEADING),
        HelpLine::Shortcut { key, action } => {
            Line::raw(format!("{}{action}", fit(key, HELP_KEY_WIDTH)))
        }
        HelpLine::Blank => Line::default(),
    }
}
