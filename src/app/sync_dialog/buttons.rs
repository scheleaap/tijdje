//! The Sync dialog's buttons: which show, in which order, with which
//! hotkeys.

/// A button of the dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SyncButton {
    /// Starts the sync; the default button.
    Synchronize,
    /// Starts the comparison again; takes Synchronize's place after a
    /// failed comparison.
    Retry,
    /// Closes the dialog, or stops a running sync; labeled Close once the
    /// sync is done.
    Cancel,
}

/// A button as the dialog shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct ButtonSlot {
    /// The label; its first letter is the hotkey.
    pub label: &'static str,
    /// The button.
    pub button: SyncButton,
}

impl ButtonSlot {
    /// Returns whether `letter`, in any case, is the button's hotkey.
    pub fn has_hotkey(self, letter: char) -> bool {
        self.label
            .chars()
            .next()
            .is_some_and(|hotkey| hotkey.eq_ignore_ascii_case(&letter))
    }
}

/// Returns the buttons in screen order: the default button, Synchronize or,
/// after a failed comparison, Retry in its place; then Cancel, or Close
/// once the sync is done.
pub(super) fn button_slots(comparison_failed: bool, sync_done: bool) -> [ButtonSlot; 2] {
    let slot = |label, button| ButtonSlot { label, button };
    let default = if comparison_failed {
        slot("Retry", SyncButton::Retry)
    } else {
        slot("Synchronize", SyncButton::Synchronize)
    };
    let cancel = if sync_done { "Close" } else { "Cancel" };
    [default, slot(cancel, SyncButton::Cancel)]
}
