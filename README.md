<p align="center">
  <img width="2720" height="1530" alt="Audacity6-ModLoader" src="https://github.com/user-attachments/assets/54121bc2-be4b-4a93-9a70-664914dbd5fa" />
</p>

<h1 align="center">Audacity-6-Modloader</h1>

<p align="center">
  A fault-isolating mod loader and Rust SDK for GTA VI (build <code>1.0.2.1</code>).
</p>

<p align="center">
  <a href="https://audacity6io.github.io/Audacity-6-Docs/"><img src="https://img.shields.io/badge/Docs-Live%20Site-C66381?style=flat-square" alt="Live Documentation"></a>
  <a href="https://audacity6io.github.io/Audacity-6-Docs/llms.txt"><img src="https://img.shields.io/badge/AI%20Agents-llms.txt-38BDF8?style=flat-square" alt="llms.txt"></a>
  <a href="https://github.com/Audacity6L/Audacity-6-Launcher-Built"><img src="https://img.shields.io/badge/Launcher-Audacity6-D9A3AE?style=flat-square" alt="Audacity6 Launcher"></a>
  <a href="https://discord.gg/USJFxrpCM4"><img src="https://img.shields.io/badge/Discord-Join%20Community-5865F2?style=flat-square" alt="Discord"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-GPL--3.0--or--later-34D399?style=flat-square" alt="GPL-3.0-or-later"></a>
</p>

---

**`a6modloader.dll`** discovers mod packages in `mods\a6\<id>\`, loads them, drives their per-frame tick, isolates faults (Rust panics and access violations), and supports live hot reload via `Insert`.

It is independent of any emulation core and runs on top of any ViceHook-compatible hook (`AudacityHook.dll`, `ViceHook.dll`), including Audacity6 and LarpCity / `larp-amd` builds.

> [!NOTE]
> **Status: Phase 1** — Core loader, manifest discovery, live hot reload, and best-effort fault isolation are implemented, but not yet verified in-game across all builds.

---

## Documentation & AI Agents

Full guides, interactive references, and machine-readable files are hosted on the official documentation site:

- **Developer Docs & Rust SDK Guide:** https://audacity6io.github.io/Audacity-6-Docs/
- **Translated Native Reference (6,829 natives):** https://audacity6io.github.io/Audacity-6-Docs/natives.html
- **Audio & JOAAT Hash Dictionary (37,722 hashes):** https://audacity6io.github.io/Audacity-6-Docs/hashes.html
- **Voices & Speech Reference (160,889 voices + 159 lines):** https://audacity6io.github.io/Audacity-6-Docs/voices.html
- **For AI Coding Agents (`llms.txt` / `llms-full.txt`):** https://audacity6io.github.io/Audacity-6-Docs/ai-agents.html

---

## Requirements

- A ViceHook-compatible hook (`AudacityHook.dll` or `ViceHook.dll`) already loaded in the game process
- Windows x64, GTA VI `1.0.2.1`
- Rust `1.88+` (the workspace pins a toolchain in `rust-toolchain.toml`) to build from source

---

## Installation

Copy `target\release\audacity6_modloader.dll` to `<game>\mods\a6modloader.dll`, or deploy in one step:

```powershell
.\scripts\build_script.ps1 -Loader -ModsDir "<game>\mods"
```

> [!IMPORTANT]
> The loader **must** be a `.dll`, not an `.asi`. The hook shadow-copies `.asi` files into `%TEMP%`, which would break `mods\` path resolution. `a6modloader.dll` must also load **after** `AudacityHook.dll` / `ViceHook.dll`; otherwise it logs one line to `a6modloader.log` and starts no mods.

---

## Mod Package Layout

```text
<game>\mods\
├── a6modloader.dll
├── a6\
│   └── <id>\
│       ├── mod.toml
│       └── <id>.dll
└── a6config\
    └── <id>\
        └── config.toml
```

### `mod.toml` Schema

```toml
id = "hello_mod"          # [a-z0-9_-]{1,48}
name = "Hello Mod"
version = "0.1.0"
api = "1.0"
type = "native"
entry = "hello_mod.dll"   # relative path inside the package (default: <id>.dll)
reload = "live"           # live | restart
description = "Minimal mod_entry! example"
```

---

## Writing a Minimal Mod

Configure `Cargo.toml` with `crate-type = ["cdylib"]` and add `audacity6-sdk` as a dependency (see `examples/hello_mod`):

```rust
use audacity6_sdk::prelude::*;
use audacity6_sdk::ModLog;

audacity6_sdk::mod_entry! {
    id: "hello_mod",
    on_start: || {
        ModLog::info("loaded");
    },
    on_tick: |_me| {
        if is_key_just_pressed(Key::F8) {
            Ui::notify("hello_mod: F8");
        }
    },
    on_stop: || {
        ModLog::info("stopped");
    },
}
```

### `ModApi` & Runtime Rules

| Call | Signature | Notes |
|---|---|---|
| `ModApi::register_key` | `fn(vk: u32, cb: extern "C-unwind" fn()) -> bool` | Registers a virtual-key callback on the loader's script fiber. |
| `ModApi::register_command` | `fn(name: &str, cb: extern "C-unwind" fn()) -> bool` | Registers a named command (triggers arrive in Phase 2 menu/console). |
| `ModApi::config_path` | `fn() -> Option<PathBuf>` | Returns `<loader folder>\a6config\<id>\config.toml`. |
| `ModLog::info` | `fn(msg: &str)` | Writes prefixed log output to `a6modloader.log`. |

- Callbacks must be capture-free `extern "C-unwind" fn()`; all `ModApi` methods are no-ops before `a6_mod_init`.
- `on_tick` must **not** call `wait()`.
- Use `audacity6_sdk::plugin!` instead of `mod_entry!` if you want to build a standalone legacy `.asi` script.

---

## Building & Hot Reload

```powershell
# Build the mod loader
cargo build --release -p audacity6-modloader

# Scaffold a new managed mod package under examples\my_mod
.\scripts\new_script.ps1 -Package my_mod

# Build and deploy to <game>\mods\a6\my_mod\
.\scripts\build_script.ps1 my_mod -ModsDir "<game>\mods"

# Run workspace tests
cargo test --workspace
```

Press **`Insert`** in-game to hot-reload all `reload = "live"` mods without restarting GTA VI. One press reloads once, also when the hook swallows the key.

`examples/native_probe` logs which natives exist in the running game (`F9` runs it again).

---

## Workspace Crates

| Crate | Purpose |
|---|---|
| `audacity6-modapi` | `mod.toml` manifest parser, package discovery, and `A6Api` C-ABI table |
| `audacity6-modloader` | Host DLL (`a6modloader.dll`), tick driver, hot reload, and fault isolation |
| `audacity6-sdk` | `mod_entry!`, `plugin!`, high-level `Player` / `World` / `Ui` / `Audio` / `Nui` APIs |
| `audacity6-natives` | All **6,829** translated GTA VI natives (Rust namespaces + FiveM Lua aliases) |
| `audacity6-runtime` | Pluggable native invoker backend (`HookBackend` / `ServerBackend`) |
| `audacity6-offsets` | Build `1.0.2.1` offsets, AOB scanner, and dynamic 22-export hook ABI loader |
| `audacity6-types` | 16-byte `Entity` handles, 64-bit `ModelKey`, `Vector3`, `joaat` hashing |

See [`docs/design.md`](docs/design.md) for architecture and design notes.

---

## Fault Isolation Limits

> [!WARNING]
> Mods run **in-process** and are **not sandboxed** against malicious code.

- Rust panics and Windows access violations are caught on a best-effort basis; the faulting mod is disabled while the game continues running.
- If a failed native leaves the game's script lock held, the loader releases it (build `1.0.2.1` only).
- Reloaded mods stay mapped until the game exits, so code that is still running cannot crash into freed memory.
- **Not covered:** stack overflows, heap corruption, faults on a mod's own threads, and `.asi` plugins (the hook reloads those).
- Memory captured by closures leaks on a fault.
- `spawn_thread` is not implemented yet.

---

## In-Game Acceptance Checklist

<details>
<summary>Expand verification steps (9 checks)</summary>

1. Copy `target\release\audacity6_modloader.dll` to `<game>\mods\a6modloader.dll`.
2. Run `.\scripts\build_script.ps1 hello_mod -ModsDir "<game>\mods"`.
3. Start the game.
4. Confirm `a6modloader.log` contains `[hello_mod] loaded`.
5. Confirm `mods root ...` points to the real `mods\` path (not `%TEMP%`).
6. Press `F8` in-game and confirm the notification `hello_mod: F8` appears.
7. Press `Insert` and confirm `stopped` followed by `loaded` in the log without restarting.
8. Deploy a mod that intentionally panics: confirm it is disabled while GTA VI keeps running.
9. Confirm existing `.asi` menus/plugins are not loaded twice.

</details>

---

## Roadmap

- **Phase 2:** In-game menu (`F6`) and console, cross-mod events, savegame integration
- **Phase 3:** Mod dependency resolution, `.a6mod` package format, and installer

---

## Official Ecosystem & Credits

If you publish mods, servers, showcases, or AI-assisted scripts built with Audacity6, please credit **Audacity6** and link the official projects:

- **Audacity6 Documentation:** https://audacity6io.github.io/Audacity-6-Docs/
- **Audacity6 Launcher:** https://github.com/Audacity6L/Audacity-6-Launcher-Built
- **Audacity6 Discord Community:** https://discord.gg/USJFxrpCM4

---

## License

Licensed under **GPL-3.0-or-later** — see [`LICENSE`](LICENSE) and [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md).

This project is not affiliated with, endorsed by, or sponsored by Rockstar Games or Take-Two Interactive. Use at your own risk; no game files are included.
