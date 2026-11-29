# Changelog

Versions follow [Semantic Versioning](https://semver.org): `MAJOR.MINOR.PATCH`.
The version is set in one place, `[workspace.package] version` in the root `Cargo.toml`;
it ends up in the window ("v0.1.0" next to the title), the tray tooltip, the file
properties of `rerout.exe` and the build output. The config file has its own
`version` field (see `CONFIG_VERSION` in `crates/common/src/config.rs`).

## [0.7.2]
- Idle CPU: while the window is hidden in the tray the UI now does no work at all (no layout, no refreshes,
  no timers); the background watcher thread keeps running on its own.
- Settings > Performance: UI frames per second, CPU per thread (UI / watcher / other) and the cost of the
  periodic refreshes, to find out where CPU time goes if it is still high.

## [0.7.1]
- Applications: Compact / Expanded is now a pair of icon buttons; the four actions (Running apps, Browse,
  Group, Refresh) are on the right.
- Interfaces page: long interface names no longer wrap letter by letter; the table uses the full width.
- Fix: the "could not load the DLL" counter (status bar and the warning icon) counted every browser
  subprocess ever started (e.g. "1890 processes"); now it counts only processes that are still running.

## [0.7.0]
- New look, step 3: the remaining pages. **Connections**: the sockets of all applications in the list in
  one table (search, "only not allowed", close a connection or all not-allowed ones).
  **Interfaces**: every adapter with status, addresses, gateway, link speed, live download / upload,
  totals and the number of applications routed through it.
  **Settings**: start with Windows, administrator rights (restart as administrator), settings files,
  about.

## [0.6.0]
- New look, step 2: **Dashboard** page (the start page): a card per network interface with a live
  throughput ring and graph, address, gateway, link speed and the number of applications routed
  through it; a "Rules" card and a "Connections" card (allowed / not allowed / loopback, graph).
- Drawn vector icons in the sidebar instead of placeholder squares.

## [0.5.0]
- New look, step 1: dark navy palette with brighter, easier to read text, a left sidebar with navigation
  (Applications is there; Dashboard, Connections, Interfaces and Settings are shown as "soon"),
  the page header with title, summary and the actions moved into the page, rounder cards and
  status pills. The window is larger by default (1180x700).

## [0.4.1]
- Groups are shown at the top of the list, applications without a group below them.
- Dragging a group: while a group is being dragged everything collapses to the headers, so every group
  (and the "Ungrouped" header / the drop zone at the end) is an easy drop target; this also works
  with a single group or a long list.

## [0.4.0]
- Tray menu: **Quit and release hooks**. Switches the hooks off in every application, unloads Rerout's
  DLL from them (the files in `dist` are free again, no need to close the applications) and exits.
  The hook DLL got an `rerout_unhook` entry point for this; applications that run an older hook
  version must be restarted once. The ConnectEx pointer handed to applications now lives in a small
  thunk outside the DLL, so cached pointers stay valid after the DLL is gone.

## [0.3.1]
- Fix: buttons inside list cards and group headers could not be clicked (the whole card started a drag).
  Dragging now starts only from the grip on the left of a card / group header.

## [0.3.0]
- Main list: manual order by drag & drop; groups (collapsible, renamable, reorderable by dragging their
  headers) - drag applications onto a group header or between cards, or use "Move to group".
- Compact / Expanded view switch in the top bar (remembered). Compact shows one line per application.
- Config format version 2 (groups and the view mode are saved in `config.json`).

## [0.2.1]
- The warning triangle in the list now reflects the live sockets of the app: orange when some of them are
  on not-allowed interfaces (or some processes cannot be controlled), gray and muted when it only has
  loopback sockets open (or just the Chromium tip). The tooltip explains what was found.

## [0.2.0]
- Connections window: **Close** a TCP connection (or all connections on not-allowed interfaces) so the app
  reconnects through the current rule. Windows only allows this for IPv4 TCP and with administrator
  rights; the window offers "Restart as administrator".
- Clicking Connections again brings an already open Connections window to the front.

## [0.1.0]
First versioned build.
- Per-application interface rules: Allowed / Denied columns with drag & drop, priority and failover,
  loopback allow/block, rules apply to running apps without a restart.
- Add apps from the running processes list (icon, sockets, interfaces in use), by browsing or by
  drag & drop of an .exe / shortcut.
- Connections window for an app, Launch with the rule applied from the first packet.
- Tray icon, start with Windows, single instance, hide to tray on close.
- Application icon (window, tray and the exe file), version information.

## How to release
1. Bump `version` in the root `Cargo.toml`.
2. Add a section here.
3. Run `build.cmd` (it prints the version) and ship the `dist` folder.
