# PureC-OS-Userspace

Desktop of PureC OS (`desktop-rs`, `desk-app`) on top of the video-backend display server.
Rust, no_std plus alloc, linked statically with libpurec.a and libvb.a.

Crates: `purec` (libc FFI, allocator, fs/time/net/audio), `vb` (libvb wrapper and events),
`gfx` (canvas, PNG, icon masks, fontdue text), `config` (TOML files and themes),
`ui` (widgets), `desktop` and `desk_app` (binaries).

Configuration lives in `~/.config/purec/desktop/` with fallbacks `/config/desktop/` and
`/usr/share/purec/desktop/` (`desktop.toml`, `monitor.toml`, `icons.toml`, `themes/*.toml`).

Build: `make`, package: `make package`.
