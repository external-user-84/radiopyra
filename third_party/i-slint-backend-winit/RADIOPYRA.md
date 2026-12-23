# Modified copy of i-slint-backend-winit 1.19.1

This is the winit backend of [Slint](https://github.com/slint-ui/slint),
version 1.19.1 from crates.io, © SixtyFPS GmbH, used here under the GNU GPL
version 3 (`LICENSES/GPL-3.0-only.txt`). RadioPyra's root `Cargo.toml` puts it
in place of the published crate with `[patch.crates-io]`.

**Changed by RadioPyra (2026-12-23):** menus that Slint draws itself open in
windows of their own on X11 instead of being cut off at the edge of the
program's window.

* `popup.rs`: new, all of the logic.
* `winitwindowadapter.rs`: the `popup` field, `get_parent`,
  `create_child_window_adapter`, `place_window` and the calls into `popup.rs`.
* `lib.rs`: the new last argument (`popup_parent`) where adapters are created.
* `Cargo.toml`: the test targets are left out; `rustfmt.toml` is Slint's.

Slint itself draws popups in their own windows from version 1.20 on Windows,
macOS and Wayland, but not on X11 (slint-ui/slint#14701). When updating Slint,
copy the backend of the new version and apply these changes again, or drop
this folder and the patch entry if X11 is covered by then.
