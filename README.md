# smc - Simple Monitor Configuration for Sway

A simple GUI tool for managing monitor layout in [Sway](https://swaywm.org/).

## Features

- Visual monitor layout with drag-and-drop repositioning
- Live reordering while dragging (monitors swap when dragged past each other)
- Edge and alignment snapping (top, center, bottom)
- Free positioning: side-by-side, above, or below
- Resolution selection per monitor, showing aspect ratios and the native resolution
- Extend / Mirror mode toggle
- Auto-detects monitor connect/disconnect via Sway IPC events

## Screenshot

![smc screenshot](docs/screenshot.png)

## Building

Requires Rust 1.88+.

```sh
cargo build --release
```

The binary is at `target/release/smc`.

## Installation

```sh
cp target/release/smc ~/.local/bin/
```

To make the window float in Sway, add to `~/.config/sway/config`:

```
for_window [app_id="simple_sway_monitor_config"] floating enable
```

## Usage

Launch `smc` from a terminal or application launcher. Click a monitor in the
canvas to select it, drag to reposition. Monitors swap live when dragged past
each other. On release, the monitor snaps to the nearest edge or alignment of
its neighbors.

Select a resolution from the dropdown and click Apply to send the configuration
to Sway. Mirror mode sets all outputs to position 0,0 with a common resolution.

## Keeping the layout across reloads

Sway forgets output settings sent at runtime when its config is reloaded.
Apply therefore also writes the layout to `~/.config/smc/outputs.conf`
(`$XDG_CONFIG_HOME/smc/outputs.conf`), as `output '<make model serial>' mode
... pos ...` lines. Include it from the sway config:

```
include ~/.config/smc/*.conf
```

Sway then applies the layout on every reload and whenever one of the
monitors is plugged in. Lines for monitors that are not connected are kept,
so monitors used in different places each keep their settings; each monitor
has one position, whichever others are connected.

## Dependencies

- [iced](https://iced.rs/) - GUI framework
- [swayipc](https://github.com/JayceFayne/swayipc-rs) - Sway IPC client

## License

MIT
