<#
.SYNOPSIS
    Compiles a Rust script: packages (mod.toml present) go to mods\a6\<id>\, legacy plugins to mods\<name>.asi. -Loader builds and deploys mods\a6modloader.dll.
.EXAMPLE
    .\scripts\build_script.ps1 my_mod
#>
param(
    [string]$Name,
    [switch]$Loader,
    [string]$ModsDir = (Join-Path (Split-Path $PSScriptRoot -Parent) "deploy\mods")
)

$ErrorActionPreference = "Stop"
if (-not $Loader -and -not $Name) { Write-Error "Name required (or use -Loader)"; exit 1 }
$RepoRoot = Split-Path $PSScriptRoot -Parent
Push-Location $RepoRoot
try {
    if ($Loader) {
        Write-Host "[Build] cargo build --release -p audacity6-modloader ..." -ForegroundColor Cyan
        cargo build --release -p audacity6-modloader
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
        $loaderDll = Join-Path $RepoRoot "target\release\audacity6_modloader.dll"
        if (-not (Test-Path $loaderDll)) {
            Write-Error "Compiled DLL not found: $loaderDll"
            exit 1
        }
        New-Item -ItemType Directory -Path $ModsDir -Force | Out-Null
        $dest = Join-Path $ModsDir "a6modloader.dll"
        Copy-Item -Force $loaderDll $dest
        Write-Host "[OK] Deployed loader: $dest" -ForegroundColor Green
        return
    }

    Write-Host "[Build] cargo build --release -p $Name ..." -ForegroundColor Cyan
    cargo build --release -p $Name
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

    $dllName = ($Name -replace '-', '_') + ".dll"
    $dllPath = Join-Path $RepoRoot "target\release\$dllName"
    if (-not (Test-Path $dllPath)) {
        Write-Error "Compiled DLL not found: $dllPath"
        exit 1
    }

    $manifest = Join-Path $RepoRoot "examples\$Name\mod.toml"
    if (Test-Path $manifest) {
        $idLine = Select-String -Path $manifest -Pattern '^\s*id\s*=\s*["'']([^"'']+)["'']' | Select-Object -First 1
        if (-not $idLine) {
            Write-Error "mod.toml has no id: $manifest"
            exit 1
        }
        $id = $idLine.Matches[0].Groups[1].Value
        if ($id -notmatch '^[a-z][a-z0-9_-]*$') {
            Write-Error "Invalid mod id '$id' (allowed: ^[a-z][a-z0-9_-]*$)"
            exit 1
        }
        $entry = $null
        foreach ($line in (Get-Content -Path $manifest)) {
            $t = $line.Trim()
            if ($t.StartsWith('[')) { break }
            if ($t -match '^entry\s*=\s*(?:"([^"]+)"|''([^'']+)'')') {
                $entry = if ($Matches[1]) { $Matches[1] } else { $Matches[2] }
                break
            }
        }
        if (-not $entry) { $entry = "$id.dll" }
        if ($entry -match '^[\\/]' -or $entry -match ':' -or $entry -match '(^|[\\/])\.\.([\\/]|$)') {
            Write-Error "mod.toml entry must be a relative path inside the package: $entry"
            exit 1
        }
        $pkgDir = Join-Path $ModsDir "a6\$id"
        New-Item -ItemType Directory -Path $pkgDir -Force | Out-Null
        $entryPath = Join-Path $pkgDir $entry
        New-Item -ItemType Directory -Path (Split-Path $entryPath -Parent) -Force | Out-Null
        Copy-Item -Force $dllPath $entryPath
        Copy-Item -Force $manifest (Join-Path $pkgDir "mod.toml")
        Write-Host "[OK] Deployed package: $pkgDir" -ForegroundColor Green
        return
    }

    New-Item -ItemType Directory -Path $ModsDir -Force | Out-Null
    $asiPath = Join-Path $ModsDir "$Name.asi"
    Copy-Item -Force $dllPath $asiPath

    Write-Host "[OK] Deployed: $asiPath" -ForegroundColor Green
    Write-Host "     Press 'Insert' in-game to hot-reload!" -ForegroundColor Yellow
} finally {
    Pop-Location
}
