# 0004 niri is the compositor; a small fork adds what yarro needs
Status: accepted
Date: 2026-11-30

## Context
yarro is a shell, not a compositor. niri (scrollable tiling, Wayland, Rust) already does windows, outputs, input and screencasting well.
Some things yarro needs are not in upstream: tearing for games, a layer that only screencasts draw (the privacy curtain), a few IPC details.

## Decision
niri stays the compositor. `neri-niri` is a fork that carries only the patches yarro needs, rebased on upstream releases, versioned
`<niri version>-yarro.N`. Without the fork everything else works; the features that need it say so (for example `gameTearing`: "needs neri-niri").

## Consequences
- yarro writes niri configuration through an include line at the top of the user's own `config.kdl`; what the user writes below it wins.
- Display behaviour (modes, Keep/Revert, hotplug) is yarro's logic on top of niri's outputs, with niri's lack of native mirroring answered
  by `wl-mirror` as an optional, labelled compatibility mode.
- The fork has to be watched against upstream (`tools/upstream-watch.sh` watches Yami; niri is checked by hand at each release).
