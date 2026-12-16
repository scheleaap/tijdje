//! Key classification: which modifiers a key was pressed with, and what a
//! key means on the Tracking screen. Free of `App` state.

use jiff::civil::Date;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::period_types;
use crate::domain::{Extent, PartOfDay, PeriodType, calendar};

/// Returns pasted text on one line: line breaks become spaces.
pub(super) fn one_line(text: &str) -> String {
    text.lines().map(str::trim).collect::<Vec<_>>().join(" ")
}

/// What a period-definition key does to the focused period.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PeriodDefinition {
    /// Alt+b/f/s/v/h: toggles Break/Free/Sick/Vacation/Holiday.
    ToggleType(PeriodType),
    /// Alt+0: from–to with empty times; Alt+1/2/3: full day, 1st half or
    /// 2nd half.
    SwitchExtent(Extent),
}

impl PeriodDefinition {
    /// Returns the period definition of Alt and `code`, if any.
    pub(super) fn of_alt_key(code: KeyCode) -> Option<Self> {
        match code {
            KeyCode::Char('0') => Some(Self::SwitchExtent(Extent::default())),
            KeyCode::Char(digit @ '1'..='3') => {
                let index = usize::from(digit as u8 - b'1');
                Some(Self::SwitchExtent(Extent::PartOfDay(PartOfDay::ALL[index])))
            }
            KeyCode::Char(key) => period_types::of_alt_key(key).map(Self::ToggleType),
            _ => None,
        }
    }
}

/// Keys of the Tracking screen that work while editing too. Overlays get
/// them like any other key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ScreenKey {
    /// Alt and a period-definition key, on a field of a period.
    Define(PeriodDefinition),
    /// Ctrl+C.
    Copy,
    /// Ctrl+V.
    Paste,
}

impl ScreenKey {
    /// Returns the screen key of `key`, if any. The day note isn't in a period, so
    /// period definitions only apply if `on_period`.
    pub(super) fn of(key: KeyEvent, on_period: bool) -> Option<Self> {
        let modifiers = Modifiers::of(key);
        let definition = PeriodDefinition::of_alt_key(key.code);
        match key.code {
            _ if modifiers == Modifiers::Alt && on_period && definition.is_some() => {
                definition.map(Self::Define)
            }
            KeyCode::Char('c') if modifiers == Modifiers::Ctrl => Some(Self::Copy),
            KeyCode::Char('v') if modifiers == Modifiers::Ctrl => Some(Self::Paste),
            _ => None,
        }
    }
}

/// Keys that apply regardless of the screen, while not editing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum GlobalKey {
    /// Ctrl+Q.
    Quit,
    /// Ctrl+S.
    Save,
    /// Ctrl+Z.
    Undo,
    /// Ctrl+Y.
    Redo,
    /// F1.
    Help,
    /// F5.
    Sync,
}

impl GlobalKey {
    /// Returns the global key of `key`, if any.
    pub(super) fn of(key: KeyEvent) -> Option<Self> {
        let modifiers = Modifiers::of(key);
        let ctrl = modifiers == Modifiers::Ctrl;
        match key.code {
            KeyCode::Char('q') if ctrl => Some(Self::Quit),
            KeyCode::Char('z') if ctrl => Some(Self::Undo),
            KeyCode::Char('y') if ctrl => Some(Self::Redo),
            KeyCode::Char('s') if ctrl => Some(Self::Save),
            KeyCode::F(1) if modifiers == Modifiers::None => Some(Self::Help),
            KeyCode::F(5) if modifiers == Modifiers::None => Some(Self::Sync),
            // The Tracking screen is the only screen, so F2 has nothing to
            // switch to.
            _ => None,
        }
    }
}

/// Keys of the Tracking screen while not editing, apart from field
/// navigation (see `FocusNavigation::handle_key`), `ScreenKey`s and
/// `GlobalKey`s.
#[derive(Debug, Clone, Copy)]
pub(super) enum TrackingKey {
    /// Ctrl+↑/↓, Ctrl+PgUp/PgDn: a day to leave the selected day for.
    LeaveDay(fn(Date) -> Date),
    /// Ctrl+G.
    GoToDate,
    /// Ctrl+Enter.
    DownOrAddPeriod,
    /// Enter.
    EditOrToggle,
    /// Ctrl+Del.
    DeletePeriod,
    /// Del.
    ClearField,
    /// A character typed without modifiers.
    Type(char),
}

impl TrackingKey {
    /// Returns the tracking key of `key`, if any.
    pub(super) fn of(key: KeyEvent) -> Option<Self> {
        let modifiers = Modifiers::of(key);
        let plain = modifiers == Modifiers::None;
        let ctrl = modifiers == Modifiers::Ctrl;
        Some(match key.code {
            KeyCode::Up if ctrl => Self::LeaveDay(calendar::previous_weekday),
            KeyCode::Down if ctrl => Self::LeaveDay(calendar::next_weekday),
            KeyCode::PageUp if ctrl => Self::LeaveDay(calendar::previous_week),
            KeyCode::PageDown if ctrl => Self::LeaveDay(calendar::next_week),
            KeyCode::Char('g') if ctrl => Self::GoToDate,
            KeyCode::Enter if ctrl => Self::DownOrAddPeriod,
            KeyCode::Enter if plain => Self::EditOrToggle,
            KeyCode::Delete if ctrl => Self::DeletePeriod,
            KeyCode::Delete if plain => Self::ClearField,
            KeyCode::Char(c) if plain => Self::Type(c),
            _ => return None,
        })
    }
}

/// The exact modifiers a key was pressed with: a key binding only triggers
/// on its own modifiers, never on more. Shift is part of the key for a
/// character typed without Ctrl or Alt (a capital letter) and for Shift+Tab
/// (BackTab); elsewhere it counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Modifiers {
    None,
    /// Shift, on a key where it isn't part of the key, e.g. Shift+Enter.
    Shift,
    Ctrl,
    /// E.g. Ctrl+Shift+Enter, Ctrl+Shift+S.
    CtrlShift,
    Alt,
    /// Any other combination, e.g. Ctrl+Alt, Alt+Shift or one with Super,
    /// Hyper or Meta; no key binding uses it.
    Other,
}

impl Modifiers {
    /// Returns the modifiers `key` was pressed with.
    pub(super) fn of(key: KeyEvent) -> Self {
        let pressed = |modifier| key.modifiers.contains(modifier);
        let other = pressed(KeyModifiers::SUPER)
            || pressed(KeyModifiers::HYPER)
            || pressed(KeyModifiers::META);
        let alt = pressed(KeyModifiers::ALT);
        let ctrl = pressed(KeyModifiers::CONTROL);
        let shift_is_part_of_the_key =
            key.code == KeyCode::BackTab || (matches!(key.code, KeyCode::Char(_)) && !alt && !ctrl);
        let shift = pressed(KeyModifiers::SHIFT) && !shift_is_part_of_the_key;
        match (other, alt, ctrl, shift) {
            (false, false, false, false) => Modifiers::None,
            (false, false, false, true) => Modifiers::Shift,
            (false, false, true, false) => Modifiers::Ctrl,
            (false, false, true, true) => Modifiers::CtrlShift,
            (false, true, false, false) => Modifiers::Alt,
            _ => Modifiers::Other,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn modifiers(code: KeyCode, modifiers: KeyModifiers) -> Modifiers {
        Modifiers::of(KeyEvent::new(code, modifiers))
    }

    #[test]
    fn shift_is_part_of_a_typed_character_and_of_backtab() {
        assert_eq!(
            modifiers(KeyCode::Char('A'), KeyModifiers::SHIFT),
            Modifiers::None
        );
        assert_eq!(
            modifiers(KeyCode::Char('!'), KeyModifiers::SHIFT),
            Modifiers::None
        );
        assert_eq!(
            modifiers(KeyCode::BackTab, KeyModifiers::SHIFT),
            Modifiers::None
        );
    }

    #[test]
    fn shift_counts_on_other_keys_and_with_ctrl() {
        assert_eq!(
            modifiers(KeyCode::Down, KeyModifiers::SHIFT),
            Modifiers::Shift
        );
        assert_eq!(
            modifiers(
                KeyCode::Char('s'),
                KeyModifiers::CONTROL | KeyModifiers::SHIFT
            ),
            Modifiers::CtrlShift
        );
    }

    #[test]
    fn combinations_without_a_binding_are_other() {
        for extra in [
            KeyModifiers::ALT | KeyModifiers::CONTROL,
            KeyModifiers::ALT | KeyModifiers::SHIFT,
            KeyModifiers::SUPER,
            KeyModifiers::HYPER,
            KeyModifiers::META | KeyModifiers::CONTROL,
        ] {
            assert_eq!(
                modifiers(KeyCode::Char('s'), extra),
                Modifiers::Other,
                "{extra:?}"
            );
        }
    }
}
