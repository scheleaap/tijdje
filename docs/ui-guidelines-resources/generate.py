"""Generates the example SVGs for docs/ui-guidelines.md into this directory.

Run: python3 docs/ui-guidelines-resources/generate.py

Coordinates are terminal cells, colors are ANSI color classes, and each text
run is stretched to its number of cells (textLength)."""
from pathlib import Path
from xml.sax.saxutils import escape

OUT = Path(__file__).parent

COLORS = {
    "black": "#2e3436", "red": "#cc0000", "yellow": "#c4a000", "blue": "#3465a4",
    "cyan": "#06989a", "white": "#d3d7cf", "bright-white": "#eeeeec",
}


class Svg:
    def __init__(self, w, h, bg="blue"):
        self.w, self.h = w, h
        self.body = [f'  <rect class="{bg}" width="{w}" height="{h}"/>']

    def c(self, comment):
        self.body.append("")
        self.body.append(f"  <!-- {comment} -->")

    def rect(self, cls, x, y, w, h=1):
        self.body.append(f'  <rect class="{cls}" x="{x}" y="{y}" width="{w}" height="{h}"/>')

    def text(self, cls, x, y, s, faint=False):
        extra = ' class="{} faint"'.format(cls) if faint else f' class="{cls}"'
        self.body.append(
            f'  <text{extra} x="{x}" y="{y + 0.75:g}" textLength="{len(s)}" '
            f'lengthAdjust="spacingAndGlyphs">{escape(s)}</text>')

    def cursor(self, x, y):
        self.body.append(f'  <rect class="black" x="{x}" y="{y}" width="0.15" height="1"/>')

    def frame(self, cls, x, y, w, h, title=None, title_cls=None, bottom=None, bottom_cls=None):
        """A single-line frame; titles centered in the top/bottom border."""
        def border(left, right, label, label_cls, row):
            inner = w - 2
            if not label:
                self.text(cls, x, row, left + "─" * inner + right)
                return
            start = (inner - len(label)) // 2
            self.text(cls, x, row, left + "─" * start)
            self.text(label_cls, x + 1 + start, row, label)
            rest = inner - start - len(label)
            self.text(cls, x + 1 + start + len(label), row, "─" * rest + right)
        border("┌", "┐", title, title_cls, y)
        for row in range(y + 1, y + h - 1):
            self.text(cls, x, row, "│")
            self.text(cls, x + w - 1, row, "│")
        border("└", "┘", bottom, bottom_cls, y + h - 1)

    def shadow(self, x, y, w, h):
        self.c("Shadow: black, offset 2 columns and 1 row")
        self.rect("black", x + 2, y + 1, w, h)

    def save(self, name):
        style = " ".join(f".{k} {{ fill: {v}; }}" for k, v in COLORS.items())
        svg = (
            f'<svg xmlns="http://www.w3.org/2000/svg" width="{self.w * 10}" height="{self.h * 20}" '
            f'viewBox="0 0 {self.w} {self.h}" preserveAspectRatio="none"\n'
            '     font-family="DejaVu Sans Mono, Menlo, Consolas, monospace" font-size="0.85" xml:space="preserve">\n'
            "  <!-- Coordinates are terminal cells: x = column, y = row (text: baseline at row + 0.75).\n"
            "       One character per cell; textLength = number of cells.\n"
            "       Classes are ANSI color names; the hex values are the Ghostty \"Ubuntu\" theme. -->\n"
            f"  <style>\n    {style}\n    .faint {{ fill-opacity: 0.5; }}\n    text {{ white-space: pre; }}\n  </style>\n\n"
            + "\n".join(self.body) + "\n</svg>\n")
        (OUT / name).write_text(svg)


def color_swatch(name, fg, bg, faint=False):
    s = Svg(10, 1, bg)
    s.c(f"{name}: {fg} on {bg}")
    s.text(fg, 1, 0, "Example", faint=faint)
    s.save(f"color-{name}.svg")


color_swatch("base", "white", "blue")
color_swatch("heading", "yellow", "blue")
color_swatch("selection", "black", "cyan")
color_swatch("field", "black", "white")
color_swatch("ghost-text", "black", "cyan", faint=True)
color_swatch("error-highlight", "bright-white", "red")
color_swatch("window", "black", "white")

# Window: frame, centered title, shadow.
s = Svg(36, 8)
s.shadow(4, 1, 28, 5)
s.c("Window: window colors")
s.rect("white", 4, 1, 28, 5)
s.c("Frame with the title centered in the top border")
s.frame("black", 4, 1, 28, 5, " Window ", "black")
s.c("Content, after 1 cell of padding")
s.text("black", 6, 2, "Content goes here.")
s.save("window.svg")

# Dialog: confirmation.
s = Svg(46, 10)
s.shadow(2, 1, 40, 7)
s.c("Dialog area, incl. margin of 2 columns and 1 row: window colors")
s.rect("white", 2, 1, 40, 7)
s.c("Frame, black; title centered in the top border, blue")
s.frame("black", 4, 2, 36, 5, " Remove bookmark ", "blue")
s.c("Message, after 1 cell of padding")
s.text("black", 6, 3, 'Remove the bookmark "Recipes"?')
s.c("Buttons, centered below a blank line, 2 cells apart; selected (default) button cyan")
s.rect("cyan", 12, 5, 8)
s.text("blue", 13, 5, "R")
s.text("black", 14, 5, "emove")
s.rect("bright-white", 22, 5, 8)
s.text("blue", 23, 5, "C")
s.text("black", 24, 5, "ancel")
s.save("dialog.svg")

# Dialog with an input field.
s = Svg(46, 11)
s.shadow(2, 1, 40, 8)
s.c("Dialog area, incl. margin: window colors")
s.rect("white", 2, 1, 40, 8)
s.c("Frame; title in blue")
s.frame("black", 4, 2, 36, 6, " Rename file ", "blue")
s.c("Message")
s.text("black", 6, 3, "New name:")
s.c("Input field below the message, full width, focused while editing; cursor at the end")
s.rect("cyan", 6, 4, 32)
s.text("black", 6, 4, "shopping-list.txt")
s.cursor(23, 4)
s.c("Buttons below a blank line; no button selected while the input field has focus")
s.rect("bright-white", 12, 6, 8)
s.text("blue", 13, 6, "R")
s.text("black", 14, 6, "ename")
s.rect("bright-white", 22, 6, 8)
s.text("blue", 23, 6, "C")
s.text("black", 24, 6, "ancel")
s.save("dialog-with-input.svg")

# Help window: bright white on cyan, yellow title and headings, scroll hint.
s = Svg(40, 11)
s.shadow(4, 1, 32, 8)
s.c("Help window: bright white on cyan")
s.rect("cyan", 4, 1, 32, 8)
s.c("Frame; title and scroll hint in yellow")
s.frame("bright-white", 4, 1, 32, 8, " Help ", "yellow", " ↑↓ PgUp/PgDn scroll ", "yellow")
s.c("Content, after 1 cell of padding; headings in yellow")
s.text("yellow", 6, 2, "Files")
s.text("bright-white", 6, 3, "Ctrl+O    Open a file")
s.text("bright-white", 6, 4, "Ctrl+S    Save the file")
s.text("yellow", 6, 6, "Search")
s.text("bright-white", 6, 7, "Ctrl+F    Find text")
s.save("help-window.svg")

# All images below have 1 cell of padding around the element.

# Panel: frame and title in base colors.
s = Svg(32, 7)
s.c("Panel: base colors; frame with the title, no highlight")
s.frame("white", 1, 1, 30, 5, " Notes ", "white")
s.c("Content, after 1 cell of padding")
s.text("white", 3, 2, "Buy milk")
s.text("white", 3, 3, "Call the plumber")
s.text("white", 3, 4, "Water the plants")
s.save("panel.svg")

# Table: no frame; headers, rows, optional selected row, highlighted row.
s = Svg(34, 7)
s.c("Column headers in the heading colors; 1 cell between columns")
s.text("yellow", 1, 1, "Title")
s.text("yellow", 18, 1, "Author")
s.text("yellow", 27, 1, "Year")
s.c("Normal row: base colors")
s.text("white", 1, 2, "Moby-Dick")
s.text("white", 18, 2, "Melville")
s.text("white", 27, 2, "1851")
s.c("Selected row: selection colors, across the row")
s.rect("cyan", 1, 3, 32)
s.text("black", 1, 3, "Pride and Preju…")
s.text("black", 18, 3, "Austen")
s.text("black", 27, 3, "1813")
s.c("Highlighted row (error): error highlight colors")
s.rect("red", 1, 4, 32)
s.text("bright-white", 1, 4, "Dracula")
s.text("bright-white", 18, 4, "Stoker")
s.text("bright-white", 27, 4, "1897")
s.c("Normal row")
s.text("white", 1, 5, "Emma")
s.text("white", 18, 5, "Austen")
s.text("white", 27, 5, "1815")
s.save("table.svg")


def button(name, cls, label):
    s = Svg(len(label) + 4, 3, "white")
    s.c(f"Button on the window background: {cls}; 1 cell padding; hotkey letter blue")
    s.rect(cls, 1, 1, len(label) + 2)
    s.text("blue", 2, 1, label[0])
    s.text("black", 3, 1, label[1:])
    s.save(f"button-{name}.svg")


button("normal", "bright-white", "Cancel")
button("selected", "cyan", "Save")

s = Svg(15, 3, "white")
s.c("Disabled button: normal button colors, faint text, no blue hotkey")
s.rect("bright-white", 1, 1, 13)
s.text("black", 2, 1, "Synchronize", faint=True)
s.save("button-disabled.svg")


def input_field(name, cls, text, cursor=None, comment=""):
    s = Svg(14, 3)
    s.c(comment)
    s.rect(cls, 1, 1, 12)
    s.text("black", 1, 1, text)
    if cursor is not None:
        s.cursor(1 + cursor, 1)
    s.save(f"input-field-{name}.svg")


input_field("normal", "white", "Ada Lovela…", comment="Normal: field colors; text that doesn't fit is cut with …")
input_field("focused", "cyan", "London", comment="Focused: selection colors")
input_field("editing", "cyan", "Paris", cursor=5, comment="Editing: selection colors, with the cursor")

# Time input fields: normal and editing.
s = Svg(12, 3)
s.c("Normal: field colors")
s.rect("white", 1, 1, 4)
s.text("black", 1, 1, "0930")
s.c("Editing: two digits typed, cursor after them")
s.rect("cyan", 7, 1, 4)
s.text("black", 7, 1, "14")
s.cursor(9, 1)
s.save("time-input-fields.svg")

# Input field with autosuggest: ghost text after the active input.
s = Svg(16, 3)
s.c("Editing: active input, cursor at the end, then the suggestion as faint ghost text")
s.rect("cyan", 1, 1, 14)
s.text("black", 1, 1, "Lon")
s.text("black", 4, 1, "don", faint=True)
s.cursor(4, 1)
s.save("input-fields-with-autosuggest.svg")

# Checkboxes.
s = Svg(9, 3)
s.c("Normal, unchecked and checked: field colors")
s.rect("white", 1, 1, 3)
s.rect("white", 5, 1, 3)
s.text("black", 5, 1, " ✓ ")
s.save("checkbox-normal.svg")

s = Svg(5, 3)
s.c("Focused (checked): selection colors")
s.rect("cyan", 1, 1, 3)
s.text("black", 1, 1, " ✓ ")
s.save("checkbox-focused.svg")

# Radio buttons: (•) chosen, ( ) not chosen, one per row, hotkey letter blue.
RADIO_OPTIONS = [("Selected day", 9), ("Selected week", 9), ("Selected month", 9)]


def radio_group(name, focused, comment):
    s = Svg(21, 5, "white")
    s.c(comment)
    for row, (label, hotkey) in enumerate(RADIO_OPTIONS, start=1):
        chosen = row == 2
        mark = "(•) " if chosen else "( ) "
        if chosen and focused:
            s.rect("cyan", 1, row, len(mark) + len(label))
        s.text("black", 1, row, mark + label[:hotkey])
        s.text("blue", 1 + len(mark) + hotkey, row, label[hotkey])
        s.text("black", 2 + len(mark) + hotkey, row, label[hotkey + 1:])
    s.save(f"radio-group-{name}.svg")


radio_group("focused", True, "Focused: the chosen radio button in selection colors")
radio_group("normal", False, "Not focused: all radio buttons in window colors")
