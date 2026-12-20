// Declares the app's own commands, so each gets an `allow-<command>`
// permission and nothing is allowed unless the capability file lists it.
const COMMANDS: &[&str] = &[
    "sim_step_seconds",
    "set_panels",
    "set_blur",
    "set_low_detail",
    "set_arrows",
    "pick",
    "set_view",
    "list_crafts",
    "save_craft",
    "load_craft",
    "builder",
    "set_stack",
    "use_template",
    "launch",
    "set_screen",
    "controls",
    "set_pilot",
    "set_warp",
    "plan_burn",
    "circularise",
    "clear_plan",
    "scrub",
    "series",
];

fn main() {
    tauri_build::try_build(
        tauri_build::Attributes::new()
            .app_manifest(tauri_build::AppManifest::new().commands(COMMANDS)),
    )
    .expect("tauri build script");
}
