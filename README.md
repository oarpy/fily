<p align="center">
  <img src="assets/logo.svg" alt="Fily" width="96">
</p>

<h1 align="center">Fily</h1>

<p align="center">
  A small, fast, keyboard-friendly file manager for Linux, and the file manager of the
  <a href="https://github.com/oarpy/flux">Flux</a> desktop.
</p>

<p align="center">
  <img src="docs/screenshots/hero.png" alt="Fily showing a Pictures folder, half in a light theme and half in a dark one" width="820">
</p>

Fily is written in Rust and draws itself with OpenGL, so it starts quickly and needs no GTK or Qt.
After its window closes it stays resident, the way Nautilus does, so opening another window is
instant. It runs on Wayland and X11 and works on any desktop, though it is built and tested on
Arch Linux.

## Features

- **Browsing:** list and grid views with zoom, browser-style tabs (and reopening a closed one),
  back and forward, an address bar with folder completion, bookmarks, recent files, and
  two-finger swipes on a touchpad to go back and forward.
- **Keyboard first:** Vim-style keys next to the usual ones (`h` `j` `k` `l`, `g` and `G`, `/` to
  filter, `y` to copy the path), every shortcut rebindable in Settings.
- **File operations:** copy, move, rename, trash and restore run in the background with a progress
  popover, can be paused or cancelled, and can be undone and redone. Batch rename from a template
  or by find and replace, duplicate, links, and file templates for "New file".
- **Quick Look:** <kbd>Space</kbd> previews the selected file: text and code, pictures and
  documents, what an archive holds, and a folder's size. <kbd>j</kbd> and <kbd>k</kbd> move to the
  next file without closing it.
- **Thumbnails** for images, videos, SVGs, the first page of PDFs and the covers of e-books and
  comics.
- **Archives:** compress and extract zip, tar (gz, xz, bz2, zst), 7z and RAR, and look inside one
  without extracting it.
- **Drives and servers:** mount and eject removable drives, unlock LUKS and BitLocker volumes,
  open phones over MTP, and connect to SMB, SFTP, FTP, WebDAV, AFP and NFS servers, with their
  passwords in the desktop's keyring.
- **Plugins**, each with a switch in Settings: git status badges and actions, coloured tags shared
  with Dolphin, checksums, a duplicate finder, folder comparison, and your own context menu
  actions.
- **Themes:** 76 bundled themes, Catppuccin, Dracula, Everforest, Nord, Tokyo Night and more,
  a theme editor for your own, several icon styles, and per-folder colours and icons.
- **System file dialog:** Fily implements xdg-desktop-portal's file chooser, so other apps' open
  and save dialogs are Fily too.
- **Administrator mode:** opens a folder in a second Fily running as root, through polkit.
- Translated into Danish, German, Spanish, French, Russian, Ukrainian, Vietnamese and Chinese.

## Installing

Fily comes with [Flux](https://github.com/oarpy/flux), whose installer sets it up as the default
file manager and file chooser.

On its own, each [release](https://github.com/oarpy/fily/releases) has an x86_64 tarball laid out
under `usr/`, plus a `SHA256SUMS` file:

```sh
sudo tar -xzf fily-*-x86_64-linux.tar.gz -C / --no-same-owner
```

On Arch Linux, `packaging/arch/PKGBUILD` builds the package from a release tag (`makepkg -si` in
that folder). It lists the optional dependencies: `ffmpeg` for video thumbnails, `7zip` and `unrar`
for more archives, `gvfs`, `gvfs-smb` and `gvfs-mtp` for servers and phones, `polkit` for
administrator mode and `xdg-desktop-portal` for the file chooser.

There is also a container image, `ghcr.io/oarpy/fily`, and `docker/fily-docker` runs it on the
current desktop with your home folder mounted.

### Default file manager and file chooser

```sh
xdg-mime default fily.desktop inode/directory
```

To make Fily the file dialog of other apps, prefer it in
`~/.config/xdg-desktop-portal/portals.conf`, then restart `xdg-desktop-portal`:

```ini
[preferred]
org.freedesktop.impl.portal.FileChooser=fily
```

## Usage

```sh
fily                    # open a window on the home folder
fily ~/Downloads        # open a window on a folder
fily --chooser --mode open --multiple   # an open dialog: prints the chosen file:// URIs
```

A plain `fily` hands the folder to the resident instance, starting it when none is running.
`--chooser` takes `--mode open|folder|save|save-files`, `--multiple`, `--title`, `--folder`,
`--name` and `--filter`; it exits 0 after a choice and 1 when cancelled.

Settings live in `~/.config/fily/settings.json` and are changed from the Settings window, which
also holds the shortcut editor and the theme editor. Custom actions are JSON files or executable
scripts in `~/.config/fily/actions/`:

```json
{ "name": "Convert to WebP", "command": "for f in \"$@\"; do cwebp \"$f\" -o \"${f%.*}.webp\"; done",
  "extensions": ["jpg", "png"] }
```

## Building

```sh
sudo pacman -S --needed rust pkgconf wayland libxkbcommon libx11 libxcursor libxi libxrandr libglvnd fontconfig
cargo build --release
cargo test
packaging/stage.sh /tmp/stage   # lays out usr/bin, the desktop file, the icon, the portal and D-Bus files
```

[docs/releasing.md](docs/releasing.md) describes how a release is made.

## License

MIT. See [LICENSE](LICENSE).
