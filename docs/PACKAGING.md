# Packaging

English · [Русский](PACKAGING.ru.md)

How xcyshell is built into packages, where it looks for system files, and what a package-managed
build changes. The xbps templates live in [xcyOS/pkgs](https://github.com/xcyOS/pkgs).

## xcyOS and Void

| Package | Template | What it holds |
|---|---|---|
| `xcyshell` | `srcpkgs/xcyshell` | `xcyshelld` (and the `xcyshell` command), `xcyshell-agents` with its portal and D-Bus service, `xcyshell-updates`, `xcyshell-game`, the pixel fonts in `/usr/share/fonts/xcyshell` |
| `xcy-files`, `xcy-view`, `xcy-play`, `xcy-shot` | `srcpkgs/xcy-apps` | the apps from [xcyOS/apps](https://github.com/xcyOS/apps), one subpackage each; `xcy-apps` pulls all four |
| `xcy-login` | `srcpkgs/xcy-login` | the login screen from [xcyOS/login](https://github.com/xcyOS/login) and its `greet-session` |
| `xcyos-xcywm` | `srcpkgs/xcyos-xcywm` | the whole desktop: xcywm, xcyshell, the apps and the session companions |

Each template pins a commit of its repository and the checksum of GitHub's archive of it. Build
one with `./xbps-src pkg xcyshell` in a void-packages tree that holds the template.

The build is *package-managed* (the default Cargo feature): the updater, the installer and the
release download are off, and the template leaves the mark `/usr/share/xcyshell/package-managed`.
There is no XDG autostart entry: on xcyOS the session starts the shell (`xcy shell launch`), so it
never runs beside another chosen shell.

## Building from source

```sh
cargo build --release --locked --workspace --exclude xcyshell-dev --manifest-path shell/Cargo.toml
```

A build without the `package-managed` feature keeps the upstream updater, which xcyOS does not ship
or support.

## Runit and the system

- Power actions go through elogind's `loginctl`; health checks and `xcyshell report` read runit
  service states and Turnstile user services instead of systemd.
- The shell finds the polkit helper and the gvfs MTP backend without fixed FHS paths; gvfs is found
  through `XDG_DATA_DIRS`.
- Fonts: `~/.local/share/fonts/xcyshell` first, then `fonts/xcyshell` in `XDG_DATA_DIRS`
  (`/usr/share/fonts/xcyshell` from the package).

## System files

The login screen: greetd runs `/usr/libexec/xcy-login/greet-session` as its greeter user. It finds
`bin/xcy-login` from its own folder (`XCY_LOGIN` names another), niri in `PATH`, the sessions in the
`wayland-sessions` folders of `XDG_DATA_DIRS`, and xcy-login finds its fonts in
`share/xcy-login/fonts` next to its binary (`XCY_LOGIN_FONTS`). It needs three folders, which the
package makes: `/var/lib/xcy-login/look` (what the shell publishes for it), `/var/lib/xcy-login/state`
(0700) and `/var/lib/xcy-login/log` owned by the greeter user.

## Updates

Upgrade and roll back with xbps. In a package-managed build the updates tab lists what xbps offers
and opens a terminal for `sudo xbps-install -Su`; `xcyshell update` prints «Updates are managed by
your package manager.» and exits with 1. In the first-run setup the modules page only says what is
installed.
