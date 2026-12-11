# Third-party notices

## ScriptHook VI NativeDB

The native function names, namespaces, signatures and hashes in `crates/audacity6-natives`
(Rust bindings, Lua-style aliases and the runtime registry) are derived from the
ScriptHook VI NativeDB by modpapi.

- Source: https://github.com/modpapi/scripthook-vi
- License: Creative Commons Attribution 4.0 International (CC BY 4.0),
  https://creativecommons.org/licenses/by/4.0/
- Changed: converted into generated Rust bindings (one module per namespace), snake_case and
  PascalCase aliases, and a static lookup registry; no endorsement by the original author is implied.

## ViceHook

`crates/audacity6-offsets` (`hook_abi`) binds the exported C ABI of ViceHook-compatible hook
DLLs (ViceHook.dll, AudacityHook.dll). The ABI shape follows the ViceHook SDK for
compatibility. No ViceHook binaries are included or redistributed.

## LarpCity

None of the code in this repository is taken from LarpCity. LarpCity (GPL-3.0-or-later) and
similar builds are only supported as runtime targets via the ViceHook-compatible hook ABI.

## Rust dependencies

serde, serde_json, toml, thiserror, windows-sys and tempfile (MIT or Apache-2.0); see
`Cargo.lock` for exact versions.
