use audacity6_sdk::natives::registry::{NativeMeta, ALL_NATIVES};
use audacity6_sdk::prelude::*;
use audacity6_sdk::{ModApi, ModLog};

const EXACT: &[&str] = &[
    "BLIP_ADD_FOR_ENTITY",
    "BLIP_ADD_FOR_COORDS",
    "SET_BLIP_SPRITE",
    "REMOVE_BLIP",
    "TASK_ARREST_PED",
    "TASK_HANDS_UP",
    "TASK_LEAVE_VEHICLE",
    "TASK_VEHICLE_CHASE",
    "TASK_COMBAT_PED",
    "TASK_SMART_FLEE_PED",
    "TASK_FOLLOW_TO_OFFSET_OF_ENTITY",
    "SET_PED_KEEP_TASK",
    "SET_PED_CONFIG_FLAG",
    "SET_POLICE_IGNORE_PLAYER",
    "SET_VEHICLE_HAS_MUTED_SIRENS",
    "SET_VEHICLE_MODEL_IS_SUPPRESSED",
    "GET_CLOSEST_VEHICLE",
    "GET_ENTITY_COORDS",
    "GET_ENTITY_SPEED",
    "GET_PED_IN_VEHICLE_SEAT",
    "IS_PED_IN_ANY_VEHICLE",
    "GET_VEHICLE_PED_IS_IN",
    "SET_VEHICLE_SIREN",
];

const KEYWORDS: &[&str] = &[
    "SIREN", "LIGHTBAR", "WANTED", "ARREST", "HANDCUFF", "DISPATCH", "WEAPON_", "PLATE",
    "WAYPOINT", "SPAWN", "OUTFIT", "RADIO", "SOUND", "AUDIO_SCENE", "SUBTITLE", "HELP_TEXT",
    "SCENARIO",
];

const PER_KEYWORD_CAP: usize = 15;

fn line(label: &str, name: &str, id: Option<NativeId>, present: bool) -> String {
    let state = if present { "present" } else { "absent" };
    match id {
        Some(id) => format!("{label} {state} {name} {id:#018X}"),
        None => format!("{label} {state} {name} (not in registry)"),
    }
}

fn keyword_matches<'a>(natives: &'a [NativeMeta], keyword: &str) -> Vec<&'a NativeMeta> {
    natives.iter().filter(|n| n.name.contains(keyword)).take(PER_KEYWORD_CAP).collect()
}

fn build_report(natives: &[NativeMeta], exists: impl Fn(NativeId) -> bool) -> Vec<String> {
    let mut out = Vec::new();
    for name in EXACT {
        match natives.iter().find(|n| n.name == *name) {
            Some(n) => out.push(line("exact", name, Some(n.id), exists(n.id))),
            None => out.push(line("exact", name, None, false)),
        }
    }
    for kw in KEYWORDS {
        for n in keyword_matches(natives, kw) {
            out.push(line(&format!("match[{kw}]"), n.name, Some(n.id), exists(n.id)));
        }
    }
    out
}

fn probe() {
    let report = build_report(ALL_NATIVES, native_exists);
    for l in &report {
        ModLog::info(l);
    }
    let Some(cfg) = ModApi::config_path() else {
        ModLog::info("no config path; report only in the log");
        return;
    };
    let out = cfg.with_file_name("native_probe.txt");
    match std::fs::write(&out, report.join("\n") + "\n") {
        Ok(()) => ModLog::info(&format!("report written to {}", out.display())),
        Err(e) => ModLog::info(&format!("cannot write {}: {e}", out.display())),
    }
}

audacity6_sdk::mod_entry! {
    id: "native_probe",
    on_start: || probe(),
    on_tick: |_me| {
        if is_key_just_pressed(Key::F9) {
            probe();
        }
    },
    on_stop: || {},
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meta(name: &'static str, id: NativeId) -> NativeMeta {
        NativeMeta {
            namespace: "T",
            name,
            rust_name: "",
            lua_name: "",
            id,
            confidence: Confidence::Corroborated,
            return_type: "()",
            param_types: &[],
        }
    }

    #[test]
    fn exact_names_are_unique() {
        let mut v = EXACT.to_vec();
        v.sort();
        v.dedup();
        assert_eq!(v.len(), EXACT.len());
    }

    #[test]
    fn keyword_matches_are_capped() {
        let many: Vec<_> = (0..40).map(|i| meta("X_SIREN_Y", i)).collect();
        assert_eq!(keyword_matches(&many, "SIREN").len(), PER_KEYWORD_CAP);
        assert!(keyword_matches(&many, "PLATE").is_empty());
    }

    #[test]
    fn report_marks_present_absent_and_unknown() {
        let natives = [meta("REMOVE_BLIP", 0xAB), meta("TASK_HANDS_UP", 0xCD)];
        let r = build_report(&natives, |id| id == 0xAB);
        assert!(r.contains(&"exact present REMOVE_BLIP 0x00000000000000AB".to_string()));
        assert!(r.contains(&"exact absent TASK_HANDS_UP 0x00000000000000CD".to_string()));
        assert!(r.contains(&"exact absent SET_BLIP_SPRITE (not in registry)".to_string()));
        assert_eq!(r.len(), EXACT.len());
    }

    #[test]
    fn report_includes_keyword_matches() {
        let natives = [meta("IS_VEHICLE_SIREN_ON", 1)];
        let r = build_report(&natives, |_| true);
        assert!(r.contains(&"match[SIREN] present IS_VEHICLE_SIREN_ON 0x0000000000000001".to_string()));
    }
}
