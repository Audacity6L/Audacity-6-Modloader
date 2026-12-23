# Audacity6 Mod Loader (Platform) — Design

## Goal / Why
A dedicated mod ecosystem for GTA VI: Audacity6 is meant to be both game core **and** library. A separately installable loader (not hard-wired into the core) loads individual mods from `mods\`, including on other builds (larp-amd, ViceHook setups). The custom police mod (LSPDFR style) is to run on top of it later as the first large mod. Leonida Patrol and the listed repos are only templates/ideas; code is not copied 1:1.

## Starting Point (existing)
- `audacity6-sdk` (`plugin!` macro, `Ui`, `Player`, `World`, keys), `audacity6-natives` (6829 natives, Rust + Lua names), `audacity6-offsets` (build offsets, AOB scanner, 22 hook exports), `audacity6-runtime` (backends, threads, commands, events, StateBag), `audacity6-client-hook`.
- `AudacityHook.dll` (binary, ViceHook fork) loads `.asi`, `Insert` = reload. The core `mods.rs` loads `.dll/.asi` and leaves `.asi` to the hook (`ASI_HOSTS`).
- `new_script.ps1`, `build_script.ps1`, `tools\ResourceManager.ps1` (GUI), `resource.toml`.
- Missing: manifest, dependencies, API versioning, isolation, config, shared menu/keys, installer.

## Goals
1. `a6modloader` as a standalone Rust `cdylib` (`a6modloader.dll`, not an `.asi`) that registers with the hook and manages `mods\<id>\mod.toml` packages.
2. Per mod: start, stop, reload individually (hot reload), crash isolation (catch panics, disable the mod, log, the rest keeps running).
3. Stable, versioned C ABI between loader and mod (API version in the manifest; incompatible mods are skipped with a message).
4. Services for mods: config (TOML per mod), commands/keys (rebind), shared menu (one entry per mod), events between mods, log per mod, persistent data per mod.
5. Improve natives and hook layer (add missing natives from MIT/GPL repos, with attribution), build detection via `OffsetRegistry` so other builds only need offsets.
6. SDK extension: `mod!` macro (manifest-aware) alongside `plugin!`; `new_script.ps1`/ResourceManager generate packages in the new format.
7. Installer/packer: put a mod as a folder or `.a6mod` (ZIP) into `mods\`; the loader finds it. Standalone loader release (loader + SDK usable without the core).

## Non-Goals
- No Luau/script runtime for now. The manifest has `type = "native"`; `"luau"` stays reserved.
- No network rework, no sandbox security model against malicious mods (crash isolation only).
- No 1:1 copies of third-party mods.

## Anti-Goals (would be a failure)
- Loader is tied to the core or blocks the game (idle cost, load hangs).
- A broken mod brings down the game.
- License violation: GPL/MIT sources without attribution; do not use Dispatch-Life (no license).

## Decisions
- Path C (user chose A first): Rust loader now, Luau later.
- The loader runs as `a6modloader.dll` (not `.asi`: the hook copies `.asi` files to `%TEMP%`) under `AudacityHook.dll`/ViceHook (no change to the binary hook); the core loads it through the existing `mods.rs` path.
- Mods remain Rust `cdylib`s using the SDK; the loader gives each mod a function table (versioned, `repr(C)`).
- Loader license: GPL-3.0 (same as the core).

## Details Left to the Builder
Exact ABI layout, hot-reload mechanics (copy to temp), file format of `.a6mod`, menu rendering via `Ui`/hook exports, order of dependency resolution, structure of the test suite (keep loader logic testable without the game), crate names.

## Follow-up Project
`a6-lspd` (police mod): duty, radio, checks, pursuit, arrest; separate design after the loader is finished.

## Determinations from Review (author's decisions, not the user's)
1. **Tick:** The loader registers with the hook via `script_register` like any script and calls the mods from its script loop (one thread, `wait` between frames). If the 22 exports are not sufficient for this, report it before building rather than silently reworking. Mods may start their own threads only through the loader API (then tracked by the loader).
2. **Stop/Reload:** The loader owns commands, keys, menu entries, events, and mod threads and cleans them up itself on stop. A mod's own hooks/patches must be reverted by `on_stop`. A mod that cannot do this sets `reload = "restart"` in the manifest; its reload then requires a game restart.
3. **Isolation:** Rust panics (mod entry points are `extern "C-unwind"`; caught in the loader's `guarded_call`, not via `catch_unwind` in the macro; requires the same toolchain and `panic=unwind`) and access violations (a frame-based SEH guard around each call into a mod, so the hook's own guard around a native comes first) disable only the affected mod. A game lock left held by a failed native is released (known builds only). Stopped mods stay mapped until the game ends. Stack overflow, heap corruption and faults on a mod's own threads cannot be caught.
4. **Crates:** New `audacity6-modapi` (small `repr(C)` ABI, no core dependency) and `audacity6-modloader` (cdylib). `plugin!` plugins keep working unchanged (legacy); `mod!` is the new way. The SDK may use the existing crates; the standalone release bundles loader + modapi + SDK + natives, not the GPU core.
5. **Natives/Hook (goal 5):** Separate, limited work package: `THIRD_PARTY_NOTICES.md` plus only the natives/hook functions the loader and the police mod concretely need; no full-reconciliation collection.
6. **Menu:** Simple list, opened by hotkey (default `F6`, changeable in the config; `Insert` stays reload), drawn via the existing `Ui`/hook draw exports, navigation by keyboard and controller. No new render hook.
7. **Versions:** `api = "MAJOR.MINOR"`: same MAJOR, loader MINOR >= mod MINOR. Dependencies use Cargo caret semantics. Missing dependency or cycle: only the affected mods are skipped, with a log line.
8. **Targets:** Windows x64. Build 1.0.2.1 (Xbox build under Audacity6) and larp-amd with ViceHook. Real game testing happens on the user's PC; loader logic (manifest, resolution, lifecycle) is tested against a hook mock.
9. **Order:** Phase 1: manifest, load/stop/reload, isolation, config, commands/keys, log. Phase 2: menu, events, persistent data, dependencies. Phase 3: `.a6mod` packer/installer, natives work package, resource creator for the new format, standalone release.
