//! A radio group: options of which exactly one is chosen, one per row.

/// An option of a radio group: its label, the index of its hotkey letter in
/// the label, and the value it stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct RadioOption<T> {
    /// The text after the radio button.
    pub label: &'static str,
    /// The index of the hotkey letter in `label`.
    pub hotkey: usize,
    /// The value the option stands for.
    pub value: T,
}

impl<T> RadioOption<T> {
    /// Returns the option's hotkey letter.
    fn hotkey_letter(&self) -> Option<char> {
        self.label.chars().nth(self.hotkey)
    }
}

/// Options of type `T`, of which exactly one is chosen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct RadioGroup<T> {
    /// The options, top to bottom.
    pub options: Vec<RadioOption<T>>,
    /// The index of the chosen option.
    pub chosen: usize,
}

impl<T: Copy> RadioGroup<T> {
    /// Returns the value of the chosen option.
    pub fn chosen_value(&self) -> T {
        self.options[self.chosen].value
    }
}

impl<T> RadioGroup<T> {
    /// Chooses the option above, stopping at the first (↑).
    pub fn choose_previous(&mut self) {
        self.chosen = self.chosen.saturating_sub(1);
    }

    /// Chooses the option below, stopping at the last (↓).
    pub fn choose_next(&mut self) {
        self.chosen = (self.chosen + 1).min(self.options.len() - 1);
    }

    /// Chooses the option whose hotkey is `letter`, in any case. Returns
    /// whether one has it.
    pub fn use_hotkey(&mut self, letter: char) -> bool {
        let index = self.options.iter().position(|option| {
            option
                .hotkey_letter()
                .is_some_and(|hotkey| hotkey.eq_ignore_ascii_case(&letter))
        });
        index.inspect(|&i| self.chosen = i).is_some()
    }
}
