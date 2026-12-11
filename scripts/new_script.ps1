<#
.SYNOPSIS
    Scaffolds a ready-to-build GTA VI Rust script (.asi plugin) under examples/<name>.
.EXAMPLE
    .\new_script.ps1 my_mod
    .\scripts\build_script.ps1 my_mod
#>
param(
    [Parameter(Mandatory = $true)]
    [ValidatePattern('^[a-z][a-z0-9_]*$')]
    [string]$Name,
    [switch]$Package
)

$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path $PSScriptRoot -Parent
$dir = Join-Path $RepoRoot "examples\$Name"
$srcDir = Join-Path $dir "src"

if (Test-Path $dir) {
    Write-Error "Script '$Name' already exists at $dir"
    exit 1
}

New-Item -ItemType Directory -Path $srcDir -Force | Out-Null

@"
[package]
name = "$Name"
version = "0.1.0"
edition = "2024"
publish = false

[lib]
crate-type = ["cdylib"]

[dependencies]
audacity6-sdk = { workspace = true }
"@ | Set-Content -Path (Join-Path $dir "Cargo.toml") -Encoding UTF8

if ($Package) {
$modToml = @"
id = "$Name"
name = "$Name"
version = "0.1.0"
api = "1.0"
type = "native"
reload = "live"
entry = "$Name.dll"
"@
[System.IO.File]::WriteAllText((Join-Path $dir "mod.toml"), $modToml, [System.Text.UTF8Encoding]::new($false))

@"
//! GTA VI mod package: $Name
//!
//! Build & deploy:
//!   .\scripts\build_script.ps1 $Name

use audacity6_sdk::prelude::*;
use audacity6_sdk::ModLog;

audacity6_sdk::mod_entry! {
    id: "$Name",
    on_start: || {
        ModLog::info("loaded");
    },
    on_tick: |me| {
        if is_key_just_pressed(Key::F8) {
            if let Some(cash) = me.add_cash(50_000) {
                Ui::notify(&format!("+`$50,000! Balance: `${cash}"));
            }
        }
    },
    on_stop: || {
        ModLog::info("stopped");
    },
}
"@ | Set-Content -Path (Join-Path $srcDir "lib.rs") -Encoding UTF8
} else {
@"
//! GTA VI `.asi` Script: $Name
//!
//! Build & deploy:
//!   .\scripts\build_script.ps1 $Name
//! Then press `Insert` in-game to hot-reload!

use audacity6_sdk::prelude::*;

audacity6_sdk::plugin! {
    on_start: || {
        Ui::log("$Name started!");
        Ui::notify("$Name active! [F8 = +$50k | F9 = Heal]");
    },
    on_tick: |me| {
        if is_key_just_pressed(Key::F8) {
            if let Some(cash) = me.add_cash(50_000) {
                Ui::notify(&format!("+$50,000! Balance: `${cash}"));
            }
        }
        if is_key_just_pressed(Key::F9) {
            me.heal();
            me.clear_wanted();
            Ui::notify("Healed & Wanted Cleared!");
        }
    }
}
"@ | Set-Content -Path (Join-Path $srcDir "lib.rs") -Encoding UTF8
}

Write-Host ""
Write-Host "[OK] Created new GTA VI Rust script: $dir" -ForegroundColor Green
Write-Host "  1. Edit:    examples\$Name\src\lib.rs"
Write-Host "  2. Build:   .\scripts\build_script.ps1 $Name"
if ($Package) {
    Write-Host "  3. In-game: a6modloader.dll must be deployed (.\scripts\build_script.ps1 -Loader); Insert reloads mods"
} else {
    Write-Host "  3. In-game: Press Insert (Hot-Reload)"
}
