//! The active input as shown in an input field, with the ghost text of a
//! suggested project after it.

use ratatui::text::Span;

use crate::app::render::style::{FOCUSED_FIELD, GHOST_TEXT, fit};

/// The visible part of the active input, and of the ghost text after it.
pub(super) struct ActiveInputText {
    pub(super) text: String,
    ghost_text: String,
}

impl ActiveInputText {
    /// Creates the text shown for an active input: `text`, the visible part of
    /// an active input of `typed_len` characters
    /// in a field `width` cells wide, followed by as much of the rest of
    /// `suggestion` as fits.
    pub(super) fn new(
        text: String,
        typed_len: usize,
        suggestion: Option<String>,
        width: usize,
    ) -> Self {
        let rest: String = suggestion
            .map(|project| project.chars().skip(typed_len).collect())
            .unwrap_or_default();
        let room = width.saturating_sub(Span::raw(&text).width());
        Self {
            ghost_text: cut_to_width(&rest, room),
            text,
        }
    }

    /// Returns the active input followed by the dimmed ghost text, filling `width` cells.
    pub(super) fn spans(&self, width: usize) -> Vec<Span<'static>> {
        let used = Span::raw(&self.text).width() + Span::raw(&self.ghost_text).width();
        vec![
            Span::styled(self.text.clone(), FOCUSED_FIELD),
            Span::styled(self.ghost_text.clone(), GHOST_TEXT),
            Span::styled(fit("", width.saturating_sub(used)), FOCUSED_FIELD),
        ]
    }
}

/// Returns the longest start of `text` that fits in `width` cells.
fn cut_to_width(text: &str, width: usize) -> String {
    text.chars()
        .scan(0, |used, c| {
            *used += Span::raw(c.to_string()).width();
            Some((*used, c))
        })
        .take_while(|&(used, _)| used <= width)
        .map(|(_, c)| c)
        .collect()
}
