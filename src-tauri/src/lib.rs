use std::process::Command;
use std::env;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  tauri::Builder::default()
    .setup(|app| {
      // Start the Node.js backend automatically
      #[cfg(debug_assertions)]
      {
        // Development mode: backend is at src-tauri/backend/index.js
        let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap_or_else(|_| ".".to_string());
        let backend_path = std::path::PathBuf::from(&manifest_dir)
          .join("backend/index.js");

        Command::new("node")
          .arg(&backend_path)
          .spawn()
          .expect("Failed to start backend server in development mode");
      }

      #[cfg(not(debug_assertions))]
      {
        // Production mode: backend is in the app's resource directory
        if let Ok(resource_dir) = app.path().resource_dir() {
          let backend_path = resource_dir.join("backend/index.js");
          Command::new("node")
            .arg(&backend_path)
            .spawn()
            .expect("Failed to start backend server");
        } else {
          eprintln!("Warning: Could not determine resource directory for backend");
        }
      }

      // Setup logging
      if cfg!(debug_assertions) {
        app.handle().plugin(
          tauri_plugin_log::Builder::default()
            .level(log::LevelFilter::Info)
            .build(),
        )?;
      }
      Ok(())
    })
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}
