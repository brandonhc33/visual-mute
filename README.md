# Visual Mute

Visual Mute is a native COSMIC applet for Pop!_OS 24 / COSMIC that shows the current system microphone mute state directly in the top panel.

It is intentionally simple: green means the default microphone is active, red means it is muted, and a click toggles mute/unmute.

## Features

- Native COSMIC applet integration through `X-CosmicApplet=true`.
- Always-visible panel indicator.
- Green microphone icon when the default source is active.
- Red muted microphone icon with a diagonal slash when the default source is muted.
- Grey neutral state if the microphone state cannot be read.
- Click to toggle the default microphone mute state.
- Automatic refresh every 500 ms, so changes made from terminal, keyboard shortcuts, or other apps are reflected quickly.
- Uses `pactl` and does not depend on GNOME tray/AppIndicator behavior.

## How It Works

The applet reads the default microphone state with:

```sh
pactl get-source-mute @DEFAULT_SOURCE@
```

Clicking the applet runs:

```sh
pactl set-source-mute @DEFAULT_SOURCE@ toggle
```

The expected states are:

- `Mute: no`: microphone active.
- `Mute: yes`: microphone muted.
- `Mute: sí`: microphone muted on localized output.
- Anything unexpected: neutral/unknown state, with an error written to stderr.

## Requirements

Install the usual Rust and COSMIC build tooling, plus the system library required by libcosmic:

```sh
sudo apt install just pkg-config libxkbcommon-dev pulseaudio-utils
```

You also need Rust. The recommended setup is `rustup`:

```sh
rustup default stable
```

## Run From Source

Build and run the applet with:

```sh
just run
```

On a COSMIC session, the applet should appear as a panel applet when launched by the panel. Running it directly is useful during development, but final placement in the topbar depends on COSMIC panel configuration and installation.

## Install

Build the release binary:

```sh
just
```

Install for the current user, without sudo:

```sh
just install-user
```

Or install system-wide:

```sh
sudo just install
```

The desktop file includes:

```ini
X-CosmicApplet=true
X-CosmicHoverPopup=Auto
```

After installation, add or enable the applet from COSMIC panel settings if it does not appear automatically.

For manual panel placement, add the desktop ID to the right side of the top panel in `~/.config/cosmic/com.system76.CosmicPanel.Panel/v1/plugins_wings`:

```ron
"com.github.brandonhc33.visual-mute",
```

Then restart the panel:

```sh
pkill cosmic-panel
```

## Test Manually

Check the current default microphone state:

```sh
pactl get-source-mute @DEFAULT_SOURCE@
```

Toggle it from the terminal:

```sh
pactl set-source-mute @DEFAULT_SOURCE@ toggle
```

The applet should update within half a second.

You can also click the applet and then confirm the state changed:

```sh
pactl get-source-mute @DEFAULT_SOURCE@
```

## Development

Useful commands:

```sh
just run
just check
cargo fmt
cargo check
```

Project layout:

- `src/main.rs`: starts the COSMIC applet runtime.
- `src/app.rs`: applet state, UI, polling, `pactl` integration, and toggle behavior.
- `resources/icons/mic-on.svg`: active microphone icon.
- `resources/icons/mic-muted.svg`: muted microphone icon.
- `resources/app.desktop`: COSMIC applet desktop entry.
- `resources/app.metainfo.xml`: app metadata.
- `justfile`: build, run, install, and packaging recipes.

## Troubleshooting

If the build fails with an `xkbcommon.pc` error, install:

```sh
sudo apt install libxkbcommon-dev
```

If the applet shows the neutral grey state, verify `pactl` works:

```sh
pactl get-source-mute @DEFAULT_SOURCE@
```

If `pactl` is missing:

```sh
sudo apt install pulseaudio-utils
```

If the binary runs but the applet does not appear in the panel, reinstall and check COSMIC panel settings:

```sh
just
sudo just install
```

## Packaging

The included `justfile` supports vendoring dependencies for distro packaging:

```sh
just vendor
just build-vendored
just rootdir=debian/visual-mute prefix=/usr install
```

Use `rootdir` and `prefix` to change installation paths for packages.

## License

MIT
