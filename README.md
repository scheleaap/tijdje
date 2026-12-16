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

## Configuration

The Moco sync (F5) needs a Moco account and API key in `$XDG_CONFIG_HOME/tijdje/config.yaml` (by default `~/.config/tijdje/config.yaml`):

```yaml
moco:
  account: mycompany  # as in mycompany.mocoapp.com
  api_key: 0123456789abcdef
```

The file holds the API key, so only you may access it: run `chmod 600 ~/.config/tijdje/config.yaml`.
Tijdje refuses to start when the group or others have any permission on it, or when it can't be read or parsed.
Without the file or its settings, Tijdje starts, but without the Moco sync.

## License

See [LICENSE](LICENSE).
