## Audacity 6 Modloader (Phase 1, preview)

Standalone mod loader and Rust SDK for GTA VI PC. It works on top of a ViceHook-compatible hook
(`AudacityHook.dll` or `ViceHook.dll`) and does not depend on the Audacity 6 core.

> **Status:** Phase 1. Unit-tested, but not yet verified in-game on every port. Please report what works and what does not.

### Features
- Drop-in mod packages: `mods\a6\<id>\{mod.toml, <id>.dll}`
- Load, stop and reload each mod separately (**Insert** reloads)
- Fault isolation: a mod that panics or crashes is switched off, the others keep running
- Per-mod config path, key registration and log
- Rust SDK with `mod_entry!`, a `hello_mod` example and 6,829 natives

### Install
1. Make sure a ViceHook-compatible hook is already installed in your game's `mods` folder.
2. Copy `a6modloader.dll` into the same `mods` folder. It must stay a `.dll`, not `.asi`.
3. Put mod packages into `mods\a6\<id>\`. The `hello_mod` package is a working example.
4. Start the game and look for `[hello_mod] loaded` in the log.

### Files
- `a6modloader.dll`: the loader
- `hello_mod-package.zip`: example mod package
- `SHA256SUMS.txt`: checksums

### Known limits
- Fault isolation is best effort. Stack overflows and heap corruption are not covered.
- Commands have no trigger yet. Keys work. The menu comes in Phase 2.
- `spawn_thread` is not implemented yet.

Not affiliated with Rockstar Games or Take-Two Interactive. GPL-3.0-or-later.
