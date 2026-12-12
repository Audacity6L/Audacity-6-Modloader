# Plan: Audacity6 improvements (2026-12-13)

Scope from the idea list (A6-VCPD session). Done on branch `phase2`, local commits only, never pushed.

## A. Crash capture (launcher, game folder `launch_audacity6.ps1`, not in git: backup `.bak` first)
1. After a run whose log has a device removal (`device removal`, `0x887A0005`, `0x887A0006`):
   - bundle the logs (`audacity6.exe zip-logs`), print where;
   - write `logs\last_device_removal.txt`; the next start turns on `AUDACITY6_D3D12_DRED=1` once and says so.
2. `AUDACITY_DRED=1` forces DRED for one start.
3. Log line `the list for the next start is not saved ... os error 5`: print a hint after the run (antivirus,
   e.g. Avast ransomware shield, blocks `cache\pipelines\*.txt`).

## B. SDK phase 2 (this repo, `crates/audacity6-sdk`, no loader/ABI change: mods only recompile)
1. `save::Store`: per-mod JSON key/value file next to the mod's config (`save.json`), typed get/set via serde,
   written atomically (temp + rename), loaded once.
2. `menu::ListMenu`: reusable list menu (title, rows, selection, wrap-around, draw with `Ui`), input passed in as
   up/down/select booleans so mods pick their keys (arrow keys open the phone in GTA VI: default numpad 8/2/5).
3. `events::Watcher`: polled once per tick, turns state changes into events: player entered/left a vehicle,
   player died/respawned, player hurt (health drop), watched entities died or vanished.
4. `timer::Timers`: tick-driven one-shot and repeating timers with ids (natives stay on the game thread; no OS
   threads).
5. `extras`: `nearby_vehicles`/`nearby_peds` via `GET_PED_NEARBY_*` managed arrays (count +0x10, handles from
   +0x28, Kerosene), `vehicle_of(ped)`, `siren(veh, on, muted)` (0x1B9107B9A2DDFF65 after
   `SET_VEHICLE_HAS_MUTED_SIRENS`).
6. Tests for the pure parts (store round trip, menu navigation, watcher transitions, timers, array parser);
   docs in README.

## C. Not done, and why
- Splitting the preparing thread (`audacity6-gpu`, 148k lines): needs A/B frame measurements on the user's card;
  blind changes to the submission path risk corruption and new device removals. First DRED data and a timeline.
- `AUDACITY6_SHOW_AFTER`, `AUDACITY6_INDIRECT_REST`, `AUDACITY6_CARD_BUFFERS_MIN_KB`, `audacity6 warm`: named in
  `docs/findings.md`, but not in this core (removed with the LarpCity core swap, commit 694b6b0); nothing to switch.
