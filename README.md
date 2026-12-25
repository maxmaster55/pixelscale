# Pixelscale

A Tailscale panel in the [Glowgrid](https://github.com/maxmaster55/pixel_design_system) pixel style:
dark HUD panels in flat 2 px pixel frames, warm-white pixel type, gold as the one accent.

![Pixelscale's four tabs: devices with quick actions, exit node choice, Taildrop, and account and device settings](docs/images/tabs.png)

<sub>Shown with example devices (`tools/screenshots.sh`).</sub>

Click the tray icon (or bind a key to `pixelscale toggle`) and a panel drops from the corner
of the screen. It shows your tailnet and lets you change it without a terminal.

- **One switch** turns Tailscale on and off.
- **Devices**: online first, with address, last-seen time and quick actions: copy the address,
  open SSH in your terminal, ping (latency and whether the path is direct or relayed), send a file.
- **Exit node**: pick one of your devices or none, and toggle local-network access.
- **Taildrop**: drop files onto a device or the drop area to send them; save or discard received files.
- **Settings**: switch between accounts, and toggle accept-routes, Tailscale DNS and shields-up.

It talks to the Tailscale daemon directly over its local socket, so it needs `tailscaled`
running but not the `tailscale` command.

## Requirements

- Linux with Tailscale installed and running.
- GTK 4.12 or newer.
- [gtk4-layer-shell](https://github.com/wmww/gtk4-layer-shell) 1.0 or newer (bundled in the
  release tarball; needed from your distro only when building from source).

| Desktop | How it opens |
| --- | --- |
| niri, Sway, Hyprland, river, KDE Plasma (Wayland) | Panel attached to a screen corner; closes on Esc or a click elsewhere |
| GNOME, X11 desktops | Ordinary window |

To let Pixelscale change settings without `sudo`, make yourself the Tailscale operator once:

```sh
sudo tailscale set --operator=$USER
```

Without this it can still show status, devices and ping them.

## Install

### Release tarball

Needs a distro at least as new as Ubuntu 24.04 (Debian 13, Fedora 40, Arch) with GTK 4
installed, which desktop systems normally have. The tarball brings its own copy of
gtk4-layer-shell.

Download the latest `pixelscale-*-x86_64-linux.tar.gz` from the
[releases page](https://github.com/maxmaster55/pixelscale/releases), then:

```sh
tar -xzf pixelscale-*-x86_64-linux.tar.gz
cd pixelscale-*-x86_64-linux
./install.sh
```

This installs into `~/.local` (binary, its bundled library, launcher entry) and makes Pixelscale
start with your session. If your system does not have the Glowgrid fonts yet, it installs them too
(see [Fonts](#fonts)). `./install.sh uninstall` removes it.

### From source

```sh
# build dependencies: a Rust toolchain, pkg-config, GTK 4 and gtk4-layer-shell headers
#   Debian / Ubuntu: sudo apt install cargo pkg-config libgtk-4-dev libgtk4-layer-shell-dev
#   Fedora:          sudo dnf install cargo pkgconf gtk4-devel gtk4-layer-shell-devel
#   Arch:            sudo pacman -S rust pkgconf gtk4 gtk4-layer-shell
git clone https://github.com/maxmaster55/pixelscale
cd pixelscale
cargo build --release
./install.sh
```

### Nix

```sh
nix run github:maxmaster55/pixelscale
```

In a flake-based NixOS or Home Manager config, add the input and install the package:

```nix
inputs.pixelscale.url = "github:maxmaster55/pixelscale";
# ...
home.packages = [ inputs.pixelscale.packages.${pkgs.system}.default ];
```

The flake builds the look from its `pixel_design_system` input. If your config uses the design
system too, keep both on the same commit with
`inputs.pixelscale.inputs.pixel_design_system.follows = "pixel_design_system";`.
The package brings no fonts; install them as shown under [Fonts](#fonts).

## Use

```
pixelscale            show or hide the panel (starts the background process if needed)
pixelscale show       show it
pixelscale hide       hide it
pixelscale quit       stop the background process
pixelscale status     print the Tailscale state as one line of JSON, without opening anything
```

One background process owns the window and the tray icon; running the command again talks
to it, so a bar button or key binding opens the panel instantly.

Options, read when the background process starts:

```
--window      open as an ordinary window
--panel       open as a panel attached to a screen corner
--background  start without showing anything (what autostart uses)
--no-tray     do not show a tray icon
```

`pixelscale status` is meant for status bars:

```json
{"exit_node":null,"online":3,"running":true,"state":"Running","text":"Connected, 3 online"}
```

### Tray icon

A 3×3 lattice of cells: a gold "T" when connected, all grey when off. The top-right cell turns
warm white while an exit node is in use, and red when you need to log in or `tailscaled` is not
reachable. Left click toggles the panel; the menu has open, on/off and quit. On GNOME the tray
needs the AppIndicator extension.

## Settings

`~/.config/pixelscale/config.toml`. Every key is optional; these are the defaults.

```toml
tray = true            # show the tray icon
mode = "auto"          # "auto", "panel" or "window"

# Terminal used for SSH; the ssh command is appended to it. Empty means $TERMINAL, then the
# first installed of kitty, foot, alacritty, wezterm, gnome-terminal, konsole, xterm.
terminal = []
# The command run in that terminal. {host} becomes the device's MagicDNS name.
ssh = ["ssh", "{host}"]          # for Tailscale SSH: ["tailscale", "ssh", "{host}"]

[panel]
anchor = "top-right"   # "top-right", "top-left", "bottom-right", "bottom-left"
margin_x = 12          # gap from the screen edges, in pixels
margin_y = 8
width = 440
height = 600

[fonts]                # your desktop's fonts instead of the pixel ones; empty keeps the pixel look
ui = ""                # names, titles, labels and buttons, e.g. "Lexend"
mono = ""              # addresses and numbers, e.g. "JetBrainsMono Nerd Font"

[taildrop]
directory = ""         # where received files are saved; empty means your Downloads folder
auto_save = false      # save received files as they arrive
```

## Look

There is one look: the GTK kit of the [Glowgrid design system](https://github.com/maxmaster55/pixel_design_system)
(`kit/gtk4/tokens.css` and `kit/gtk4/glowgrid.css`), compiled in. The Nix build takes it from the
flake input; a plain `cargo build` takes the pinned copy in `vendor/glowgrid`, refreshed with
`tools/vendor-glowgrid.sh`. On a Glowgrid desktop that places the kit's colour tokens in
`~/.config/gtk-4.0/glowgrid-tokens.css`, Pixelscale uses that file, so it matches the desktop.

Older settings files may still say `theme = ...`; the line is ignored (with a note on stderr).

## Fonts

Set `[fonts]` in the settings file to use your desktop's own fonts. Otherwise, the look uses the
system's Glowgrid fonts: Ark Pixel 12 and 10 for words, VT323 for numbers and
addresses, Silkscreen for tiny labels, plus the design system's fontconfig rules
(`fonts/50-glowgrid.conf`), which map the names "Ark Pixel 10" and "Ark Pixel 12" onto the font
files and keep every face crisp. The install script adds them from `vendor/glowgrid/fonts` when
they are missing. On NixOS, install them from the design system (`glowgrid` here is a
`pixel_design_system` flake input, `flake = false`):

```nix
fonts.packages = [ (pkgs.runCommand "glowgrid-fonts" { } ''
  mkdir -p $out/share/fonts/glowgrid
  cp ${glowgrid}/fonts/ArkPixel/*.otf ${glowgrid}/fonts/Silkscreen/*.ttf ${glowgrid}/fonts/VT323/*.ttf $out/share/fonts/glowgrid/
'') ];
fonts.fontconfig.localConf = builtins.readFile "${glowgrid}/fonts/50-glowgrid.conf";
```

All of them are under the SIL Open Font License.

## Limits

- Taildrop sending reads one file at a time and does not send folders.
- Receiving files needs the operator permission above.
- The panel's position is a screen corner with margins; it does not follow the tray icon.
- Subnet routes, advertising an exit node, and Tailscale Serve/Funnel are not covered. Use the
  `tailscale` command for those.

## Licence

GPL-3.0-or-later. See [LICENSE](LICENSE). The fonts in `vendor/glowgrid/fonts` are under their own
licences, next to them.

Pixelscale is an independent project and is not affiliated with Tailscale Inc.
