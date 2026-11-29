# Tijdje

A terminal application for tracking working time, inspired by the style of Norton Commander. Written in Rust.

![Screenshot](./docs/screenshot.png)

## Usage

```
Usage: tijdje [PATH]

Records working time in the timesheet at PATH.
PATH defaults to ~/Documents/timesheet.yaml.

Options:
  --help     Print this help and exit
  --version  Print the version and exit
```

## Requirements

A terminal with the [Kitty keyboard protocol](https://sw.kovidgoyal.net/kitty/keyboard-protocol/) is required, such as Ghostty, kitty, or foot.

Certain shortcuts may be in use by the terminal and need to be unboud for full functionality.
For Ghostty, add the following lines to the configuration (usually `~/.config/ghostty/config.ghostty`):
```
keybind = ctrl+enter=unbind
keybind = ctrl+shift+enter=unbind
keybind = alt+1=unbind
keybind = alt+digit_1=unbind
keybind = alt+2=unbind
keybind = alt+digit_2=unbind
keybind = alt+3=unbind
keybind = alt+digit_3=unbind

# Optionally also unbind Ctrl+PgUp/PgDn; they switch tabs, but come through in a window with a single tab.
```

Explanation:
* *Ctrl+Enter:* Ghostty: toggle full screen; Tijdje: add new period
* *Ctrl+Shift+Enter:* Ghosttty: zoom a split; Tijdje: move period up
* *Ctrl+PgUp/PgDn:* Ghostty: switch tabs; Tijdje: select day one week earlier/later
* *Alt+1..3:* Ghostty: switch tabs; Tijde: set period to part of day.

## License

See [LICENSE](LICENSE).
