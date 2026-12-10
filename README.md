<div align="center">

# xcyshell

The desktop shell of [xcyOS](https://github.com/xcycx/xcyOS), drawn by itself in Rust, paired with the
[xcywm](https://github.com/xcycx/xcywm) compositor.

[![License](https://img.shields.io/badge/license-MIT-a8a29c)](LICENSE)
[![Fork of Neri](https://img.shields.io/badge/fork%20of-HamzaAkramv15%2Fneri-a8a29c)](https://github.com/HamzaAkramv15/neri)
[![Fork of Yami](https://img.shields.io/badge/fork%20of-Trendorin%2Fyami-a8a29c)](https://github.com/Trendorin/yami)

</div>

> [!NOTE]
> xcyshell is a fork of [**Neri**](https://github.com/HamzaAkramv15/neri) by Hamza Akram, which is itself a fork of
> [**Yami**](https://github.com/Trendorin/yami) (闇) by Trendorin and the Yami contributors. Both are MIT; their
> copyright lines stay in [LICENSE](LICENSE) and every upstream commit keeps its author in this repository's history.
> The pixel-art shell, its drawing library, the apps split and nearly every feature below are their work. Please report
> xcyshell bugs here, not upstream. See [NOTICE](NOTICE).

xcyshell draws the bar, launcher, dock, notifications, lock screen, widgets and settings itself, with no toolkit, and
idles at about 10-12 MB of RAM. In xcyOS it is the default shell, installed and updated by xbps (the build is
*package-managed*: the built-in updater is off). Today it still drives niri, as Neri does; the xcyOS work moves it onto
xcywm and the `xcy` data layer (theme, polkit prompts, system state), and keeps niri as a second backend.

## In xcyOS

- Package: `xcyshell` (shell `xcyshelld`, command `xcyshell`, agents, game and updates helpers).
- Config: `~/.config/xcyshell`; state: `~/.local/state/xcyshell`.
- Modules (files, view, play, shot, greet) are separate apps upstream and will follow as `xcyshell-files`,
  `xcyshell-view`, `xcyshell-play`, `xcyshell-shot`, `xcyshell-greet`.

## Building

```sh
cd shell
cargo build --release --workspace --locked
```

The binaries land in `shell/target/release/`. Run `tools/check.sh` before every push; there is no CI on purpose
(xcyOS uses no GitHub Actions minutes).

## Features

- **Native and lightweight.** Software rendering into shared memory through layer-shell; no
  GPU context, no toolkit, no JavaScript. Fonts are memory-mapped, and redraws only happen when
  something changes.
- **Complete desktop shell.** Bar, app launcher with clipboard history, power menu, lock screen
  (PAM), notification server with history and do-not-disturb, OSD, system tray (StatusNotifierItem
  with DBusMenu), calendar, sound/music/network/Bluetooth/system popups, a power profile switch
  (power-profiles-daemon), Bluetooth devices paired, connected and forgotten right in settings, and its
  own **polkit password window** instead of a Qt/GTK agent. A privacy light on the bar says which
  program records the microphone, holds the camera or shares the screen. Right-click the bar for a
  control panel: clock, volume and brightness sliders, what is playing, quick tiles and the bar's edge.
  Notification cards and the volume OSD go to whichever corner you click on a screen map.
- **Desktop widgets.** Clock, calendar, weather, Bluetooth devices with their battery, the output of your own script, music card with an
  audio-reactive equalizer, and graphs
  for CPU, RAM, temperature and rx/tx network traffic in five styles (bars, line, blocks, wave,
  dots) and four animations. Drag them into place in edit mode (they stick to a grid, the screen centre and each other; Shift drags freely), hide or resize them. Widgets
  without a frame follow the wallpaper under them: dark text on a light spot, light on a dark one.
- **Pixel dock.** Pinned apps and open windows on any edge, window markers, a hover animation to
  choose (grow, wave, lift or none) that steps in whole pixels, a stepped bounce on launch; never, smart (empty workspace) or always hidden.
- **Screenshots.** `Print` freezes the screen under a pixel overlay: area, window or monitor, a
  loupe, pen, frame, arrow, marker, mosaic and numbered badges, a colour picker that copies hex,
  text recognition (tesseract) and QR codes (zbarimg) from the selection; copies
  and/or saves, the notification has a thumbnail and open / show-in-folder.
- **xcyshell-files.** A file manager in the same pixels: tabs, split view, icons and details, places
  in your order (drag, hide, fold), devices that mount by themselves when plugged in (drives and
  cards through udisks2, encrypted ones with a password, phones and cameras over MTP/PTP, iPhone), network shares
  (smb, sftp, ftp, WebDAV, nfs: «connect to a server», addresses remembered without passwords), freedesktop trash, copy/move with progress and conflicts, undo, drag and
  drop, thumbnails, open with. It is also the **file dialog** of every app that uses the portal
  (Firefox, LibreWolf, Chromium, Telegram, Electron, GTK/KDE apps) and answers **show in folder**.
- **Screen sharing.** OBS, Discord/Equibop and browsers get a pixel «what to share» window from the
  shell (monitors and windows); the stream itself comes from niri, through the xcyshell portal.
- **xcyshell-view.** A fast image viewer and quick editor (rotate, flip, crop, save as, wallpaper),
  real pixels when zoomed, GIF/WebP animation. Photo viewers open as floating windows.
- **xcyshell-play.** A video and music player in the same pixels: every format ffmpeg knows,
  hardware decoding, subtitles and audio tracks, a cell timeline, folder playlist in natural
  order, resume where you stopped, speed, frame step, saving a frame, a «pixel» scaling mode.
  libmpv is loaded at run time (the only dependency); the screen stays on while a video plays.
- **Screens.** Settings → screens: drag monitors into place, pick resolution, refresh rate, scale,
  rotation and VRR; applied through `~/.config/xcyshell/niri/outputs.kdl`, reverted after 15 s unless kept.
- **Login screen.** Our own: xcyshell-greet draws the lock screen's face inside niri, greetd (a 650 KB
  daemon in Rust) checks the password and starts the session. No Qt, no SDDM. It follows the shell:
  palette, wallpaper, language, monitors, keyboard layouts; if it ever cannot start, greetd's text
  login takes that one boot, so the machine always lets you in. Settings → system → login screen:
  its wallpaper, veil, clock, user list, power buttons, a preview and how its last start went.
- **Desk mode.** Toggle niri between tiling and a classic floating desktop with DE-style title
  bars, a resize corner on every window, click to focus and raise, minimize/restore and a task
  list in the bar.
- **neri-niri.** Our niri: upstream 26.04 plus a short patch series, built for your CPU (fat
  LTO, `target-cpu=native`): tearing for fullscreen games (async page flips, less input lag), a
  realtime compositor thread so a game loading every core doesn't make the desktop stutter. The
  packaged niri stays as an automatic fallback. See [neri-niri](https://github.com/HamzaAkramv15/neri-niri).
- **Games.** Settings → games: game windows open fullscreen with VRR (and tearing on neri-niri),
  a big shader cache; while a game has focus notifications wait quietly and the power profile
  switches to «performance»; the shell stops redrawing what the game covers. It finds and uses what
  the system has on any distro: ntsync for Proton, GameMode for the focused game, MangoHud in the
  palette (`xcyshell doctor games` lists it all).
- **Every key rebindable.** Settings → keys: all niri and shell bindings by category, press the
  new keys right there (even ones niri itself uses), conflicts are freed and named, add your own
  commands. Keyboard layouts too: by default they follow the system languages (an English system
  gets `us`, a Russian one `us,ru`), any xkb codes and the switch combination are a choice. Written
  to `~/.config/xcyshell/niri/binds.kdl`.
- **One palette everywhere.** Seven presets or any custom accent recolor the shell, wallpaper,
  niri borders, kitty, foot, cava, starship, btop, fastfetch (the xcyshell jellyfish), Qt/KDE and GTK apps, the browser's menus (its
  own theme stays yours), the pixel cursor and the login screen at once; your own templates
  (`~/.config/xcyshell/templates`) recolour any other app. App icons in the launcher, dock, file manager and tray are
  redrawn as 16×16 pixel art in the palette tones (can be turned off).
- **Qt and KDE apps look like the shell.** Notched buttons, fields, checkboxes and tabs drawn from
  the palette (qt6ct + QSS, KDE apps kept on Fusion instead of Breeze), and their file dialogs open
  in xcyshell-files through the portal, like GTK apps and browsers (Tor Browser included).
- **A curtain for streams.** Mod+Shift+H: viewers of a stream, a Discord demo or an OBS recording
  see the frozen screen blurred (or in big pixels, or just the wallpaper), while you keep your
  desktop and a small «hidden» badge. A single shared window is covered too, and notifications
  never reach a recording (settings → services). Settings → screenshots. Needs neri-niri
  (`show-only-in`, `hide-from`); on other niri the windows turn black in the stream instead.
- **Your wallpaper.** Settings → wallpaper: pick an image from a grid of your wallpaper folder's
  thumbnails (or «set as wallpaper» in xcyshell-files and xcyshell-view), fill or fit, pixel cells, recolour it into the accent or the palette tones, darken
  it, or let the palette follow the image. The login screen gets the same picture. With
  [skwd-wall](https://github.com/liixini/skwd-wall) its picks (videos and Wallpaper Engine scenes
  too) become the wallpaper and its palette recolours the rice; nothing to configure on its side.
- **Your bar, any edge.** Top, bottom, left or right: click an edge on the screen map in settings →
  bar → look. A side bar is a column with every module drawn narrow (the clock as hours over
  minutes, icons instead of labels, windows as icons), and popups, menus, the dock and the widgets
  open beside it. Full-width strip, a centred panel of any length, or a floating pill with a gap and
  a shadow; the centre modules sit dead centre. Windows can get rounded corners and any border
  width (games stay square).
- **Crisp on any screen.** The shell, xcyshell-files and xcyshell-view render at the monitor's real scale
  (fractional-scale + viewporter) and upscale their pixels by nearest neighbour, so a 4K screen at
  scale 2 shows sharp 2×2 pixels instead of a compositor-smeared image. Tiny5 is drawn on its 8 px
  grid with no antialiasing (16/24/32 px by screen size).
- **Your fonts.** Settings → fonts: any font for the shell, separately for xcyshell-files and
  xcyshell-view, for GTK/Qt apps (readable sans by default, or pixel everywhere) and the terminal.
- **Pixel motion.** Panels and windows dissolve in on a Bayer dither grid, matching niri's custom
  window-open shaders. Settings → look offers four more patterns (scanlines, noise, diagonal,
  blocks), the cell size, an instant close and CRT scanlines over the panels.
- **Light or dark.** One switch (settings → color, or `install.sh --theme light`) turns the whole
  rice light: the shell, GTK/Qt/KDE, kitty, the cursor, the lock and login screens.
- **A launcher that does more.** Type `2+2*3` for an answer, an app or a window title, `vrr` to land
  on that setting, `>cmd` to run a command, `/name` to find a file at home.
- **Your own bar modules.** Any script in `~/.config/xcyshell/scripts/` that prints text or JSON
  becomes a module or a desktop widget (crypto, GitHub, anything); weather is built in (Open-Meteo,
  bar module and widget); see [docs/CONFIG.md](docs/CONFIG.md).
- **Small comforts.** Reply to a message right from its notification, a night light (wlsunset),
  the programs of your last session reopened at login (opt-in), your themes one click away
  (settings → color → themes), shared as one file or a link (`xcyshell theme export | import`) and the
  whole setup moved to a new system (`xcyshell export | import`).
- **Eight interface languages.** English, Russian, Brazilian Portuguese, Spanish, German, French, Ukrainian and Polish, switchable live in settings; the modules, the login screen and the installer speak them too. Arabic (العربية) is the ninth, in the shell only so far: letters are joined and ordered right to left, about a quarter of the texts are translated, and the layouts are not mirrored yet.
- **Portable installer.** One script for Arch, Fedora (including atomic), Debian/Ubuntu,
  openSUSE, Void, Alpine, Gentoo and NixOS.

## Keys

| Keys | Action |
|---|---|
| `Mod+Space`, `Mod+D` | launcher (`Tab` switches to the clipboard) |
| `Mod+V` | clipboard: `Ctrl+P` pin, `Del` delete |
| `Mod+S` | shell settings |
| `Mod+T` | kitty |
| `Mod+Shift+Space` | desk mode ↔ tiling |
| `Mod+N`, `Mod+Shift+N` | minimize window, restore the last one |
| `Mod+Q`, `Alt+F4` | close window |
| `Mod+F`, `Mod+Shift+F` | maximize column, fullscreen |
| `Mod+G` | toggle floating |
| `Mod+Tab` | overview |
| `Alt+Tab`, ``Alt+` `` | recent windows, windows of the same app |
| `Mod+1…9`, `Mod+Shift+1…9` | focus workspace, move column there |
| `Mod+arrows`, `Mod+HJKL` | focus; with `Ctrl` move |
| `Print`, `Mod+Shift+S` | screenshot overlay; `Ctrl+Print` monitor, `Alt+Print` window, `Shift+Print` start or stop screen recording (needs `wf-recorder`) |
| `Mod+E` | xcyshell-files |
| `Mod+Escape` | lock |
| `Mod+Shift+E`, `Ctrl+Alt+Del` | power menu |
| `Mod+B` | hide the bar |
| `Mod+Shift+/` | all key bindings |
| `Alt+Shift` | next keyboard layout (settings → keys → layout) |

These are the defaults: change any of them in settings → keys (`xcyshelld binds list` prints the
current set).

In the bar: right click on an empty spot opens the control panel; left click on a task focuses,
minimizes and restores it, middle click closes, right click opens the window menu; scroll over workspaces to switch, over the volume to change it. The
track opens the player (drag its position bar to seek), right click pauses, middle click skips;
the button in the player's header switches it between the cover with the equalizer, the cover
with lyrics, lyrics alone (the sung line lit when the lyrics have timestamps) and a short view.

## The `xcyshell` command

One command for the whole desktop (`~/.local/bin/xcyshell`, the same binary as `xcyshelld`);
`xcyshell help` prints it in the palette's colours, `xcyshell help <command>` explains one.

```sh
xcyshell open settings:keys       # launcher clipboard settings[:tab] power lock walls screenshot cal sound media net bt sys profile tray weather privacy
xcyshell palette ash              # list palettes without an argument; a colour: '#3a9fd0'; or wallpaper
xcyshell wallpaper ~/x.png        # own wallpaper; no path: the palette's pixel art
xcyshell restart                  # restart the shell (waits while a game has focus)
xcyshell status                   # what runs: shell, portal, niri, the last update check
xcyshell doctor                   # which programs and D-Bus services are there, what is missing and what it costs
xcyshell doctor games             # ntsync, gamemode, MangoHud: what is there, how to add the rest
xcyshell report                   # an archive for an issue: versions, doctor, journal, configs without secrets
xcyshell ocr image.png            # text from an image (like «text» in the screenshot overlay)
xcyshell theme export ~/my.xcyshell   # the look as one file (import: xcyshell theme import FILE or https link)
xcyshell theme save night         # keep the current look in your themes (list | apply NAME | remove NAME)
xcyshell templates                # render your templates, show what came out (force NAME overwrites one)
xcyshell icons add ~/Downloads/set.tar.xz   # install an icon or cursor set (xcyshell icons NAME, xcyshell cursor NAME)
xcyshell export ~/all.xcyshell        # every setting as one file for a new system (xcyshell import FILE)
xcyshell version                  # every part, the installed commit, the update channel
xcyshell update                   # what is new; apply | list | to X.Y.Z | rollback | status | log | need
```

## Configuration

Everything in settings (`Mod+S`) is also a key in `~/.config/xcyshell/shell.json`, reloaded live when
edited by hand; one bad value falls back to its default instead of resetting the file. The full
reference is [docs/CONFIG.md](docs/CONFIG.md). From the terminal:

```sh
xcyshelld config list                 # every key, * marks what differs from the default
xcyshelld config set dockSide '"left"'
xcyshelld config set binds '{"terminal": "Mod+Return"}'
xcyshelld config check                # bad values and unknown keys
xcyshelld binds list                  # keybindings: id, keys, action
```

- **Settings tabs**: color, wallpaper, look, animations, fonts, bar (the screen edge on a map, drag module
  chips and separators; spacing at the edges, between modules and around the windows with arrows), widgets,
  dock, windows (gaps between windows and from the screen edges, floating rules, cursor), screens, keys,
  screenshots, games, system, login screen, Bluetooth, notifications (where the cards and the OSD go, on a
  map), services (tray, polkit, portals, covers: each can be handed to another program), updates.
- **niri**: your `~/.config/niri/config.kdl` stays yours: xcyshell adds one include line at its top
  (`xcyshell niri connect`, `xcyshell niri disconnect` takes it out), and what you write below it wins. The
  line brings `~/.config/xcyshell/niri/xcyshell.kdl`: the shell's keys (`binds.kdl`), window rules, blur and
  games (`rules.kdl`), colours and cursor, screens (`outputs.kdl`) and xcyshell's niri look (`base.kdl`),
  each switched in settings → system → niri.
- **IPC**: `xcyshelld msg <command>`, where the command is one of `launcher`, `launcher TEXT` (with TEXT typed in; `?`, `/` and `>` too), `clipboard`,
  `power`, `settings`, `lock`, `bar`, `stacking`, `minimize`, `restore`, `edit`, `reload`,
  `restart`, `quit`, `settings TAB`, `profile` (next power profile), `popup cal|sound|media|net|bt|sys|profile|tray`, `screenshot [area|window|screen]`,
  `walls` (the wallpaper picker), `wallpaper [PATH]` (no path: the generated pixel wallpaper), `curtain [on|off]` (privacy curtain), `cast-hide` (click a window: its app turns black in screen sharing, or visible again), `night [on|off|toggle|always|schedule|temp K]` (night light: switch, all day or on a schedule, temperature),
  `media play-pause|next|previous|player` (to the player the bar shows; `player` switches to the next one, as a click on its name in the music popup does).
- **xcyshell-files**: `~/.config/xcyshell/files.json` (also from its ≡ menu → settings). `xcyshell-files
  --pick open|save|dir …` is the dialog the portal runs; `xcyshell-files --portal` is the portal and
  FileManager1 service, started by D-Bus; `xcyshell-files --portal-reload` hands it over to a newly
  installed binary without cutting a recording (the installer runs it).
- **Login screen**: `install-system.sh` of the xcyshell-greet module builds it and installs it on a running
  system (sudo once), greetd from the next boot; the first-run setup does the same.
  `xcyshell login sync` hands it the shell's look at once (the shell does that on every change).

## Development

| Command | Does |
|---|---|
| `tools/check.sh` | build without warnings, i18n checks, the English and Russian docs in step (`xcyshell-dev check-docs`), script syntax, niri config, installer dry run |
| `tools/test.sh [ARGS]` | `cargo test` in a throwaway home: no test can touch your real `~/.config/xcyshell` or `~/.local/state/xcyshell` |
| `tools/budget.sh [SECONDS] [--live]` | binary sizes, then idle memory, wakeups, CPU and threads of a fresh shell in a nested niri (two fixtures, throwaway home), each against `tools/budget.txt`; `--live` reports your running shell without failing |
| `tools/golden.sh [--update]` | every screenshot target against its recorded hash; `--update` rebuilds the release shell first so it never records stale pictures |
| `tools/power-bench.sh [--seconds 60 --windows 5 --label NAME]`, `--compare A.json B.json` | battery draw and the processes behind it (no root); a difference inside the noise is reported as noise |
| `tools/map.sh [TEXT]` | every source file with its one-line description |
| `xcyshelld shot [TARGET…] --lang en [--transparent] -o DIR` | render panels to PNG without a compositor; fails on untranslated text |
| `xcyshell-agents shot`, `xcyshell-files shot`, `xcyshell-view shot`, `xcyshell-play shot`, `xcyshell-shot shot` | the same for each module (the first-run setup is the shell's `welcome:STEP` targets) |
| `tools/check-modules.sh [NAME…]` | every module next to this repository: no warnings, tests, translations, every state in both looks and every language, every text fits |
| `xcyshell-greet shot -o DIR`, `xcyshell-greet --demo` | the login screen offscreen in each state; `--demo` runs it without greetd (password `xcyshell`) inside a nested niri |
| `xcyshell-dev readme-art`, `tools/readme-shots.sh` | the README's logo and cards; real screenshots of your session (empty workspace, plain device names, everything put back) |

## Thanks

- [Hamza Akram](https://github.com/HamzaAkramv15) and the [Neri](https://github.com/HamzaAkramv15/neri) contributors: xcyshell is built on their work, enhanced and carried on for xcyOS (a void linux distro).

- [Trendorin](https://github.com/Trendorin) and everyone who contributed to
  [Yami](https://github.com/Trendorin/yami): xcyshell is built on their work.
- [Minish777](https://github.com/Minish777) hunts bugs and gaps and writes them up with fixes to
  pick from: player switching, lyrics, the wallpaper picker, the floating bar, weather, app
  templates and more started as those reports, and so did the template audit (#27), the windows
  module in any bar group (#28) and the palette from the wallpaper (#26).

## License

MIT, see [LICENSE](LICENSE): copyright Trendorin and the Yami contributors, the Neri contributors, and the xcyOS
Project for the changes made here. Bundled fonts keep their own licenses (SIL Open Font License, texts in `fonts/`).
