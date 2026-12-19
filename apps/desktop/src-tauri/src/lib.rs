//! The desktop shell. It opens the window and, from the phase 1 spike, hosts
//! the wgpu world surface under a transparent webview for the glass panels.

/// Simulation step, exposed so the UI can show it while the shell is a stub.
#[tauri::command]
fn sim_step_seconds() -> f64 {
    sandbox_core::STEP_SECONDS
}

/// Start the app.
///
/// # Panics
/// If Tauri cannot start, which leaves nothing to fall back to.
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![sim_step_seconds])
        .run(tauri::generate_context!())
        .expect("error while running the sandbox");
}
