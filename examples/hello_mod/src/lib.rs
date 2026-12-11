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
