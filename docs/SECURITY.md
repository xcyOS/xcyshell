# Security notes

English · [Русский](SECURITY.ru.md)

What xcyshell trusts, what it exposes, and what was checked (audits of 2026-11-03, 2026-11-04, 2026-11-07 and 2026-11-09).

## Reporting a vulnerability

Please do not post it in public issues: send a [private report on GitHub](https://github.com/xcyOS/xcyshell/security/advisories/new). Only the maintainers see it, the answer comes there, and the details are published once the fix is released. A flaw that is also in Neri or Yami is passed on upstream with your permission.

## The repository

- The source lives at [github.com/xcyOS/xcyshell](https://github.com/xcyOS/xcyshell). There is no hosted CI: every check (`tools/check.sh`, the tests, the spectra audit) runs on a maintainer's machine before a push, so no workflow and no secret can be reached from a pull request.
- What you install is built by xbps-src from a pinned commit and a checksum in [xcyOS/pkgs](https://github.com/xcyOS/pkgs), and signed with the xcyOS repository key (see «Installing and updating»).

## Surfaces

| Surface | Who can reach it | Protection |
|---|---|---|
| `$XDG_RUNTIME_DIR/xcyshelld.sock` (IPC) | processes of the same user | socket mode 0600, peer UID checked (`SO_PEERCRED`), one line ≤ 4 KB read with a 2 s timeout; the commands only open panels, lock, take screenshots or quit: none runs a program |
| polkit agent (`/org/xcyshell/PolkitAgent`, system bus) | polkitd | calls from anyone but the owner of `org.freedesktop.PolicyKit1` are refused, so no other process can raise a password window; the password goes only to `polkit-agent-helper-1` (polkit's socket, else the setuid wrapper `/run/wrappers/bin` on NixOS, the distribution paths, then `PATH`) and is wiped from memory after use |
| lock screen | the seat | `ext-session-lock`: if the shell dies, niri keeps the screen locked. Password checked by PAM (`pam_unix` only, own service file in `~/.local/state/xcyshell/pam`, so faillock never locks the account over typos; a user not in `/etc/passwd` — LDAP, SSSD, systemd-homed — goes through the system's `system-local-login` or `login` service instead), copies wiped after the check; a monitor plugged in while locked gets its own lock surface |
| login screen (xcy-login) | the seat; the installing user (its look folder) | greetd (root) runs PAM and the session; xcy-login runs as greetd's unprivileged greeter user inside its own niri, root-owned in `/usr/bin`, and hands the password only to greetd (`$GREETD_SOCK`), built into the request by hand and wiped after sending. The look folder `/var/lib/xcy-login/look` is the user's: `look.json` and `wall.png` are parsed as untrusted data (size and image limits), and the niri config of the login screen takes from it only monitor and layout values that pass a character whitelist, never commands or binds. Sessions come only from `wayland-sessions` in the system data dirs. xcy-login is not dumpable, gets no new privileges and writes no core file; the look files are opened only as regular files of bounded size, never through a symlink (a FIFO or a device there cannot stall it, a link cannot make it read a file the user cannot); without a runtime folder from logind it makes a private one (`mktemp`, 0700), never a guessable name. The hand-over to the session ends on a black frame, nothing is printed to the terminal. A niri or xcy-login that cannot start hands one login to greetd's text greeter (`greet-session`); its log `/var/lib/xcy-login/log` holds no passwords or names typed |
| privacy curtain (Mod+Shift+H) | xdg-desktop-portal screencasts (OBS PipeWire, Discord, browsers) | with a compositor that has `show-only-in` and `hide-from` window rules (neri-niri ≥ `.4`) a layer only screencasts draw (`show-only-in`) covers the screen with a frozen frame, blurred (or in 24 px pixels, or the wallpaper); shell panels opened meanwhile get a new curtain above them; from neri-niri `.5` a single shared window is covered too (its part of the curtain). niri's Alt+Tab switcher draws above every layer and is not covered; wlr-screencopy capture (grim, OBS wlrobs) is not covered. On other compositors the windows are blocked out instead |
| portal backends (FileChooser, ScreenCast, FileManager1) | xdg-desktop-portal, same-user apps on the session bus | sandboxed apps only reach them through the portal frontend; the screen picker is the window of xcyshell-agents; file names an app suggests or asks for (`current_name`, «save several files») are reduced to a bare name, so the paths the frontend grants never leave the folder the user chose |
| notifications, tray | same-user apps | rendered as text and decoded images (pure Rust decoders); raw pictures are size-checked before allocation (≤ 1024², no integer overflow), files named by an app (`image-path`, cover `file://`) are read only if regular and ≤ 16 MB, decoders run with a 64 MB cap; at most 64 tray items; summary, body and actions are capped (512 B, 8 KB, 8); replies, actions and `NotificationClosed` go only to the connection that sent the notification, which alone may replace or close it; nothing is executed except an action the user clicks; each service can be turned off (settings → services) |
| album covers | the player (MPRIS `artUrl`) | `curl -q` (no user curlrc), http(s) only, https after redirects, ≤ 3 redirects, ≤ 16 MB, 8 s; `mediaArtNet` off keeps the shell offline |
| lyrics | the player (MPRIS `xesam:asText`, `xesam:url`), lrclib.net | the player's text and a `.lrc`/`.txt` next to a local track are read as text (regular files, ≤ 256 KB); lrclib.net gets artist, title and length over `curl -q`, https only, 8 s, ≤ 2 MB, parsed as JSON and shown as text; asked only while the music popup shows lyrics; `lyricsNet` off keeps it offline |
| weather | open-meteo.com | only the city (or the coordinates) from `weatherCity` and the units go out (with `auto` the city is the one the system time zone names, a single word such as «Cairo»), over `curl -q`, https only (redirects too), 10 s, ≤ 1 MB; the answer is parsed as JSON and shown as numbers and text; asked only while the `weather` module or widget is shown, and not at all with `weatherCity` empty |
| file manager | removable media | a trash folder on a removable disk counts only when it and its `files` are real folders of your own, never links: a disk whose trash points at the home folder is neither shown nor emptied; a `.trashinfo` there cannot point outside that disk (`..` and absolute paths elsewhere are refused); archives go through `bsdtar`, which refuses absolute paths and `..` (file names to compress follow `--`, never read as options); FileManager1 opens at most 16 folders per call |
| automount (`automount`) | whoever plugs a device in | only volumes udisks/gvfs mark for automounting (removable disks, phones, cameras; never internal partitions), mounted by them with their own options (`nosuid`, `nodev`); nothing is mounted while the screen is locked (the xcyshell shell's mark, or logind's `LockedHint` for other lockers): the drives plugged then wait for the unlock; encrypted drives only ask for the password in xcyshell-agents, which hands it to `udisksctl` over a pipe and never stores it |
| image viewer | files you open | animations are capped at 600 frames and 1 GB of decoded frames |
| wallpaper picker | pictures in the wallpaper folder | only regular, not hidden png/jpg/webp files, at most 500 per folder; decoded in a background thread of the shell with the same limits as xcy-files (nothing over 40 Mpx, a 256 MB decode cap), thumbnails cached in `~/.cache/xcyshell/thumbs`; only the rows on screen stay in memory and everything is freed when it closes |
| opening files | the user's clicks | `Exec=` lines are split into argv without a shell, file names are never interpolated into a command line |
| custom keybindings | the user (settings → keys) | run with `sh -c` by niri, like any niri `spawn-sh` |
| bar scripts (`~/.config/xcyshell/scripts`) | the user's own executables | run only while their module is on the bar, each in its own process group led by a small `sh`: the whole group (the script and what it started) gets SIGTERM when the module leaves the bar or the shell dies (`PR_SET_PDEATHSIG` on the leader); output read line by line (a line over 4 KB is skipped); a module's `click` runs with `sh -c` like a custom key |
| launcher `>` and `/` | what the user types | `>` runs the typed command in a terminal (like typing it there); `/` only walks the home folder (no hidden folders, no symlinked folders, ≤ 8 levels, ≤ 60 000 entries) and opens the choice with `xdg-open` |
| inline reply | the notifying app | the text goes back only as `NotificationReplied` to that notification; the field is wiped after sending, nothing is stored or copied |
| `xcyshell theme import` | a file or an https link from anyone | a link is fetched with `curl -q`, https only (redirects too), ≤ 3 redirects, ≤ 64 MB, 30 s, into a fresh 0700 folder, and must be a theme (`kind: theme`), never a full file; only look keys (palette, effects, fonts, bar, widgets, dock look, gaps, cursor) and the wallpaper picture (saved as a plain file under `~/.local/share/xcyshell/wallpapers`, name stripped of any path); never keybindings, commands, scripts or the update source. Before any import everything it may replace is copied to `~/.local/state/xcyshell/before-import-*.json` (the same format, the last five kept; `xcyshell import FILE --yes` puts it back) |
| `xcyshell import` | your own backup | as above plus every other setting; custom keybindings, `niri/user.kdl` and bar scripts are listed and written only with `--yes`; paths must be plain and relative inside `~/.config` (`..` and absolute paths refused); `updateRepo` and `updateVerify` are never imported |
| `xcyshell report` | you, for an issue | nothing is sent; lines with password, token, secret or key names are blanked, the home path, user and host name replaced, where you live (night light, weather), your servers and device names hidden; the archive is meant to be read before it is attached |
| shell-owned processes | the user's settings | wlsunset (night light) is started with fixed arguments; it and the music, sound and visualizer helpers (playerctl, pactl, parec) carry `PR_SET_PDEATHSIG`, so none outlives the shell or a restart |

## Installing and updating

- xbps installs and updates xcyshell and its apps (`xcyshell`, `xcy-files`, `xcy-view`, `xcy-play`, `xcy-shot`, `xcy-login`). Packages come from the xcyOS repository, signed with its key and checked by xbps before anything is unpacked.
- The build is *package-managed*: the shell's own updater, installer and release download are off. `xcyshell update` and the updates tab only read what xbps offers (`xbps-install -Mun`, a dry run, no root) and open a terminal for `sudo xbps-install -Su`; the shell itself never fetches code.
- An unreachable repository is reported as such, never as «up to date».
- The login screen, the shell's services and the portals are files of the packages; nothing is copied into `/usr/local` or the home folder at install time.

## Known trade-offs

- The login screen's look folder `/var/lib/xcy-login/look` belongs to the installing user so the
  palette and wallpaper can follow the shell; what it holds only changes how the login screen
  looks. On a machine shared with untrusted users, make it root-owned: the login screen then keeps
  the look it has.
- The lock screen's PAM service file lives in the user's state directory: a process running as
  the user could weaken it, but such a process already controls the session.
- Clipboard history (cliphist) skips entries password managers mark as secret
  (`x-kde-passwordManagerHint`, wl-clipboard's `CLIPBOARD_STATE=sensitive`); anything else copied
  is stored until deleted (`Mod+V`, `Del`). Pinned entries are copies in `~/.local/share/xcyshell-clip`
  (0700); image previews are decoded in memory only.
