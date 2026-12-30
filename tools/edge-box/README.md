# Edge box

A plain box stands in for Peeko, to test how a window can live on a KDE Wayland screen edge. Run it again when a new KWin behaves differently. `tools/hidden/run.sh` uses its `probe` and `run.sh` for the real app.

`box` is the pet. `probe` plays the user with a fake pointer and the window underneath.
`run.sh <build dir> <mode> [scale]` runs both in a hidden KWin session and prints what each one received.

## Result (KWin 6.8.4, Qt 6.12.1, LayerShellQt 6.8.4)

Use the `unmap` mode: a 1px layer-shell strip that hides itself as soon as it is touched and
returns 150 ms later. A second enter means the pointer is resting there.

| Mode | Outcome |
| --- | --- |
| `strip`: always there | Works, but swallows clicks on the last pixel, such as on scrollbars |
| `yield`: empties its input region | KWin keeps the old pointer focus until the pointer moves, so clicks are still swallowed |
| `unmap`: hides itself | Passes every check, at scales 1, 1.25 and 1.5 |
| `kde`: `kde_screen_edge_manager_v1` | Never fired for the fake pointer, and the protocol says regular clients must not use it |

Checked: passing by, clicking and dragging on the edge, resting, clicking on and beside the shape,
keyboard focus, entering fullscreen while shown, and resting on the edge during fullscreen.

- The top layer stays below a fullscreen window without extra code.
- KWin looks up what is under a resting pointer when a window appears, not when its input region
  changes. Closing a window that holds the pointer also makes it look again.
- KWin fades and scales every window that opens or closes. Keep the pet in one lasting window.
- The hidden session needs `KWIN_COMPOSE=O2`. With `Q` (no effects) KWin itself crashes on
  screenshots and on the `kde` protocol.
- A window closes when its monitor goes away. Without another window Qt then quits the app.
- Not covered: other compositors.
