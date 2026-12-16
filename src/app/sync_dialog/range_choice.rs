//! The Sync dialog's choice of sync range: a radio group of the kinds of
//! range around the day selected in the day list.

use jiff::civil::Date;

use crate::{
    app::radio_group::{RadioGroup, RadioOption},
    domain::{SyncRange, SyncRangeKind},
};

/// The chosen kind of sync range around the selected day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct RangeChoice {
    /// The day selected in the day list, which the sync range is around.
    selected: Date,
    /// Selected day, Selected week and Selected month.
    group: RadioGroup<SyncRangeKind>,
}

impl RangeChoice {
    /// Creates the choice around `selected`, with Selected week chosen.
    pub fn new(selected: Date) -> Self {
        let option = |label, value| RadioOption {
            label,
            // The letter after "Selected ".
            hotkey: 9,
            value,
        };
        Self {
            selected,
            group: RadioGroup {
                options: vec![
                    option("Selected day", SyncRangeKind::Day),
                    option("Selected week", SyncRangeKind::Week),
                    option("Selected month", SyncRangeKind::Month),
                ],
                chosen: 1,
            },
        }
    }

    /// Returns the chosen sync range.
    pub fn range(&self) -> SyncRange {
        SyncRange::new(self.selected, self.group.chosen_value())
    }

    /// Returns the radio group, to draw it.
    pub fn group(&self) -> &RadioGroup<SyncRangeKind> {
        &self.group
    }

    /// Changes the choice with `change`. Returns whether it changed.
    pub fn change(&mut self, change: fn(&mut RadioGroup<SyncRangeKind>)) -> bool {
        let before = self.group.chosen;
        change(&mut self.group);
        self.group.chosen != before
    }

    /// Chooses the kind whose hotkey is `letter`. Returns `None` if no kind
    /// has it, or else whether the choice changed.
    pub fn use_hotkey(&mut self, letter: char) -> Option<bool> {
        let before = self.group.chosen;
        self.group
            .use_hotkey(letter)
            .then_some(self.group.chosen != before)
    }
}
