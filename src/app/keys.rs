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
        let pressed = |modifier| key.modifiers.contains(modifier);
        let definition = PeriodDefinition::of_alt_key(key.code);
        match key.code {
            _ if pressed(KeyModifiers::ALT) && on_period && definition.is_some() => {
                definition.map(Self::Define)
            }
            KeyCode::Char('c') if pressed(KeyModifiers::CONTROL) => Some(Self::Copy),
            KeyCode::Char('v') if pressed(KeyModifiers::CONTROL) => Some(Self::Paste),
            _ => None,
        }
    }
}

/// Keys that apply regardless of the screen, while not editing. A
/// `ScreenKey` comes first: Ctrl+Alt+S on a period toggles Sick.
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
}

impl GlobalKey {
    /// Returns the global key of `key`, if any. Ctrl+Q/S/Z/Y also count with other
    /// modifiers, and F1 with any.
    pub(super) fn of(key: KeyEvent) -> Option<Self> {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        match key.code {
            KeyCode::Char('q') if ctrl => Some(Self::Quit),
            KeyCode::Char('z') if ctrl => Some(Self::Undo),
            KeyCode::Char('y') if ctrl => Some(Self::Redo),
            KeyCode::Char('s') if ctrl => Some(Self::Save),
            KeyCode::F(1) => Some(Self::Help),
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

/// The modifiers a key was pressed with. Shift only counts for Enter, where
/// Ctrl+Shift+Enter differs from Ctrl+Enter and Shift+Enter from Enter;
/// elsewhere it is part of the key (a capital letter, Shift+Tab as BackTab).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Modifiers {
    None,
    /// Shift+Enter.
    Shift,
    Ctrl,
    /// Ctrl+Shift+Enter.
    CtrlShift,
    /// Alt, with or without Ctrl or Shift.
    Alt,
}

impl Modifiers {
    /// Returns the modifiers `key` was pressed with.
    pub(super) fn of(key: KeyEvent) -> Self {
        let pressed = |modifier| key.modifiers.contains(modifier);
        let shift = key.code == KeyCode::Enter && pressed(KeyModifiers::SHIFT);
        match (
            pressed(KeyModifiers::ALT),
            pressed(KeyModifiers::CONTROL),
            shift,
        ) {
            (true, _, _) => Modifiers::Alt,
            (false, true, true) => Modifiers::CtrlShift,
            (false, true, false) => Modifiers::Ctrl,
            (false, false, true) => Modifiers::Shift,
            (false, false, false) => Modifiers::None,
        }
    }
}
