//! Styles, text fitting and drawing helpers shared by the screen parts.

use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::Span,
    widgets::{Block, Clear},
};

/// Panels: gray on blue, as in Midnight Commander.
pub(in crate::app) const PANEL: Style = Style::new().fg(Color::Gray).bg(Color::Blue);
/// Headers in a panel: yellow on blue.
pub(in crate::app) const HEADER: Style = Style::new().fg(Color::Yellow).bg(Color::Blue);
/// The selected day in the day list.
pub(in crate::app) const SELECTED: Style = Style::new().fg(Color::Black).bg(Color::Cyan);
/// An input field or checkbox without focus.
pub(in crate::app) const FIELD: Style = Style::new().fg(Color::Black).bg(Color::Gray);
/// The focused input field or checkbox.
pub(in crate::app) const FOCUSED_FIELD: Style = Style::new().fg(Color::Black).bg(Color::Cyan);
/// The rest of a suggested project after the active input.
pub(in crate::app) const GHOST_TEXT: Style = FOCUSED_FIELD.add_modifier(Modifier::DIM);
/// Global notifications: black on cyan, like the selection bar.
pub(super) const NOTIFICATION: Style = SELECTED;
/// The values on the bottom line.
pub(in crate::app) const BOTTOM_LINE_VALUE: Style = SELECTED;
/// Periods that failed the consistency check.
pub(in crate::app) const HIGHLIGHTED: Style = Style::new().fg(Color::White).bg(Color::Red);
/// Dialogs: black on gray.
pub(super) const DIALOG: Style = Style::new().fg(Color::Black).bg(Color::Gray);
/// A dialog's title in its frame.
pub(super) const DIALOG_TITLE: Style = Style::new().fg(Color::Blue).bg(Color::Gray);
const SHADOW: Style = Style::new().bg(Color::Black);
/// A dialog button that isn't selected.
pub(super) const BUTTON: Style = Style::new().fg(Color::Black).bg(Color::White);
/// The selected dialog button.
pub(super) const SELECTED_BUTTON: Style = Style::new().fg(Color::Black).bg(Color::Cyan);
/// A dialog button that can't act: faint, hotkey included.
pub(super) const DISABLED_BUTTON: Style = BUTTON.add_modifier(Modifier::DIM);
/// A radio button that isn't chosen while its group has focus, or any radio
/// button while it hasn't.
pub(super) const RADIO: Style = DIALOG;
/// The chosen radio button while its group has focus.
pub(super) const CHOSEN_RADIO: Style = SELECTED;
/// The number of a slot in the function-key bar.
pub(super) const KEY_NUMBER: Style = Style::new().fg(Color::White).bg(Color::Black);
/// The label of a slot in the function-key bar.
pub(super) const KEY_LABEL: Style = Style::new().fg(Color::Black).bg(Color::Cyan);
/// The Help window, in the colors of Midnight Commander's user menu.
pub(super) const HELP: Style = Style::new().fg(Color::White).bg(Color::Cyan);
/// The Help window's title.
pub(super) const HELP_TITLE: Style = Style::new().fg(Color::Yellow).bg(Color::Cyan);
/// The Help window's group headings, yellow like the title.
pub(super) const HELP_HEADING: Style = HELP_TITLE;

/// How far a window's shadow is offset: (columns, rows).
pub(super) const SHADOW_OFFSET: (u16, u16) = (2, 1);

/// Returns a panel frame; its title has no highlight.
pub(in crate::app) fn panel_block(title: &str) -> Block<'_> {
    Block::bordered().title(title).style(PANEL)
}

/// Draws a black shadow below and to the right of `area`.
pub(super) fn render_shadow(frame: &mut Frame, area: Rect) {
    let shadow = Rect {
        x: area.x + SHADOW_OFFSET.0,
        y: area.y + SHADOW_OFFSET.1,
        ..area
    }
    .intersection(frame.area());
    frame.render_widget(Clear, shadow);
    frame.render_widget(Block::new().style(SHADOW), shadow);
}

/// Pads or cuts `text` to exactly `width` cells, ending a cut text with `…`.
pub(in crate::app) fn fit(text: &str, width: usize) -> String {
    let text_width = Span::raw(text).width();
    if text_width <= width {
        return format!("{text}{}", " ".repeat(width - text_width));
    }
    let mut fitted = String::new();
    let mut used = 0;
    for c in text.chars() {
        let w = Span::raw(c.to_string()).width();
        if used + w + 1 > width {
            break;
        }
        fitted.push(c);
        used += w;
    }
    fitted.push('…');
    format!("{fitted}{}", " ".repeat(width.saturating_sub(used + 1)))
}

pub(in crate::app) fn to_u16(n: usize) -> u16 {
    u16::try_from(n).unwrap_or(u16::MAX)
}
