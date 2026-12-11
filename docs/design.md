> German-language original design document (kept as-is).

# Audacity6 Mod-Loader (Plattform) — Design

## Ziel / Warum
Ein eigenes Mod-Ökosystem für GTA VI: Audacity6 soll zugleich Spiel-Kern **und** Bibliothek sein. Ein separat installierbarer Loader (nicht im Kern fest verdrahtet) lädt einzelne Mods aus `mods\`, auch auf anderen Builds (larp-amd, ViceHook-Setups). Darauf läuft später die eigene Polizei-Mod (LSPDFR-Stil) als erste große Mod. Leonida Patrol und die gelisteten Repos sind nur Vorlagen/Ideen; Code wird nicht 1:1 kopiert.

## Ausgangslage (vorhanden)
- `audacity6-sdk` (Makro `plugin!`, `Ui`, `Player`, `World`, Tasten), `audacity6-natives` (6829 Natives, Rust + Lua-Namen), `audacity6-offsets` (Build-Offsets, AOB-Scanner, 22 Hook-Exports), `audacity6-runtime` (Backends, Threads, Commands, Events, StateBag), `audacity6-client-hook`.
- `AudacityHook.dll` (binär, ViceHook-Fork) lädt `.asi`, `Insert` = Reload. Kern-`mods.rs` lädt `.dll/.asi`, überlässt `.asi` dem Hook (`ASI_HOSTS`).
- `new_script.ps1`, `build_script.ps1`, `tools\ResourceManager.ps1` (GUI), `resource.toml`.
- Fehlt: Manifest, Abhängigkeiten, API-Versionierung, Isolation, Config, gemeinsames Menü/Tasten, Installer.

## Ziele
1. `a6modloader` als eigenständige Rust-`cdylib` (`a6modloader.dll`, keine `.asi`), die sich beim Hook registriert und `mods\<id>\mod.toml`-Pakete verwaltet.
2. Pro Mod: start, stop, einzeln neu laden (Hot-Reload), Absturz-Isolation (Panic abfangen, Mod abschalten, Log, Rest läuft weiter).
3. Stabile, versionierte C-ABI zwischen Loader und Mod (API-Version im Manifest; inkompatible Mods werden mit Meldung übersprungen).
4. Dienste für Mods: Config (TOML pro Mod), Befehle/Tasten (Rebind), gemeinsames Menü (ein Eintrag pro Mod), Events zwischen Mods, Log pro Mod, Speicherdaten pro Mod.
5. Natives und Hook-Schicht verbessern (fehlende Natives aus MIT/GPL-Repos ergänzen, mit Quellenangabe), Build-Erkennung über `OffsetRegistry`, damit andere Builds nur Offsets brauchen.
6. SDK-Erweiterung: `mod!`-Makro (Manifest-bewusst) neben `plugin!`; `new_script.ps1`/ResourceManager erzeugen Pakete im neuen Format.
7. Installer/Packer: Mod als Ordner oder `.a6mod` (ZIP) in `mods\` legen; Loader findet es. Eigenständiger Loader-Release (Loader+SDK ohne Kern nutzbar).

## Nicht-Ziele
- Kein Luau/Skript-Laufzeit jetzt. Manifest hat `type = "native"`; `"luau"` bleibt reserviert.
- Kein Netzwerk-Umbau, kein Sandbox-Sicherheitsmodell gegen böswillige Mods (nur Absturz-Isolation).
- Keine 1:1-Kopie fremder Mods.

## Anti-Ziele (wäre ein Fehlschlag)
- Loader hängt am Kern oder blockiert das Spiel (Idle-Kosten, Ladehänger).
- Ein defekter Mod legt das Spiel lahm.
- Lizenzverstoß: GPL/MIT-Quellen ohne Hinweis, Dispatch-Life (keine Lizenz) nicht verwenden.

## Entscheidungen
- Weg C (Nutzerwahl A zuerst): Rust-Loader jetzt, Luau später.
- Der Loader läuft als `a6modloader.dll` (nicht `.asi`: der Hook kopiert `.asi`-Dateien nach `%TEMP%`) unter `AudacityHook.dll`/ViceHook (kein Eingriff in das binäre Hook); der Kern lädt ihn über den bestehenden `mods.rs`-Weg.
- Mods bleiben Rust-`cdylib`s mit dem SDK; der Loader gibt jedem Mod eine Funktionstabelle (versioniert, `repr(C)`).
- Lizenz des Loaders: GPL-3.0 (wie Kern).

## Details dem Builder überlassen
Genaues ABI-Layout, Hot-Reload-Mechanik (Kopie nach Temp), Dateiformat von `.a6mod`, Menü-Rendering über `Ui`/Hook-Exports, Reihenfolge der Abhängigkeitsauflösung, Aufbau der Testsuite (Loader-Logik ohne Spiel testbar halten), Namen der Crates.

## Folgeprojekt
`a6-lspd` (Polizei-Mod): Dienst, Funk, Kontrollen, Verfolgung, Festnahme; eigener Entwurf nach Fertigstellung des Loaders.

## Festlegungen aus der Prüfung (Entscheidungen des Autors, nicht des Nutzers)
1. **Tick:** Der Loader registriert sich wie jedes Script über `script_register` beim Hook und ruft die Mods in dessen Script-Schleife auf (ein Thread, `wait` zwischen Frames). Reichen die 22 Exports dafür nicht, ist das vor dem Bau zu melden, nicht still umzubauen. Mods dürfen eigene Threads nur über die Loader-API starten (dann vom Loader verfolgt).
2. **Stop/Reload:** Der Loader besitzt Befehle, Tasten, Menüeinträge, Events und Mod-Threads und räumt sie beim Stop selbst ab. Eigene Hooks/Patches eines Mods muss `on_stop` zurücknehmen. Ein Mod, das das nicht kann, setzt `reload = "restart"` im Manifest; sein Reload verlangt dann Spielneustart.
3. **Isolation:** Rust-Panics (Mod-Einstiegspunkte sind `extern "C-unwind"`; abgefangen wird im `guarded_call` des Loaders, nicht per `catch_unwind` im Makro; setzt gleiche Toolchain und `panic=unwind` voraus) und Zugriffsverletzungen (Vectored Exception Handler mit Aufruf-Wächter pro Mod, best effort) schalten nur den betroffenen Mod ab. Stack-Overflow/Heap-Zerstörung sind nicht garantiert abfangbar.
4. **Crates:** Neu `audacity6-modapi` (kleine `repr(C)`-ABI, keine Kern-Abhängigkeit) und `audacity6-modloader` (cdylib). `plugin!`-Plugins laufen unverändert weiter (Legacy); `mod!` ist der neue Weg. Das SDK darf die vorhandenen Crates nutzen; der eigenständige Release bündelt Loader + modapi + SDK + Natives, nicht den GPU-Kern.
5. **Natives/Hook (Ziel 5):** Eigenes, begrenztes Arbeitspaket: `THIRD_PARTY_NOTICES.md` plus nur die Natives/Hook-Funktionen, die Loader und die Polizei-Mod konkret brauchen; keine Vollabgleich-Sammlung.
6. **Menü:** Einfache Liste, per Hotkey geöffnet (Standard `F6`, in der Config änderbar; `Insert` bleibt Reload), gezeichnet über die vorhandenen `Ui`-/Hook-Zeichen-Exports, Navigation per Tastatur und Controller. Kein neuer Render-Hook.
7. **Versionen:** `api = "MAJOR.MINOR"`: gleiche MAJOR, Loader-MINOR >= Mod-MINOR. Abhängigkeiten in Cargo-Caret-Semantik. Fehlende Abhängigkeit oder Zyklus: nur die betroffenen Mods werden übersprungen, mit Logzeile.
8. **Ziele:** Windows x64. Build 1.0.2.1 (Xbox-Build unter Audacity6) und larp-amd mit ViceHook. Echter Spieltest läuft auf dem PC des Nutzers; Loader-Logik (Manifest, Auflösung, Lebenszyklus) wird gegen eine Hook-Attrappe getestet.
9. **Reihenfolge:** Phase 1: Manifest, Laden/Stoppen/Reload, Isolation, Config, Befehle/Tasten, Log. Phase 2: Menü, Events, Speicherdaten, Abhängigkeiten. Phase 3: `.a6mod`-Packer/Installer, Natives-Arbeitspaket, Ressourcen-Ersteller auf neues Format, eigenständiger Release.
