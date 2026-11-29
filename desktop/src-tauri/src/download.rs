//! Download di un file con avanzamento, per le piattaforme senza il plugin upload (iOS).

use std::io::Write;
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::Emitter;

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Progress {
    id: u64,
    done: u64,
    total: Option<u64>,
}

/// Scarica `url` in `path` (passando da un file .part) ed emette "download-progress".
/// Restituisce i byte scritti.
#[tauri::command]
pub async fn download_file(app: tauri::AppHandle, id: u64, url: String, path: String, user_agent: String) -> Result<u64, String> {
    let client = tauri_plugin_http::reqwest::Client::builder()
        .user_agent(user_agent)
        .build()
        .map_err(|e| e.to_string())?;
    let mut response = client.get(&url).send().await.map_err(|e| e.to_string())?;
    if !response.status().is_success() {
        return Err(format!("HTTP {}", response.status()));
    }
    let total = response.content_length();
    let part = format!("{path}.part");
    let mut file = std::fs::File::create(&part).map_err(|e| e.to_string())?;
    let mut done = 0u64;
    let mut last = Instant::now();
    while let Some(chunk) = response.chunk().await.map_err(|e| e.to_string())? {
        file.write_all(&chunk).map_err(|e| e.to_string())?;
        done += chunk.len() as u64;
        if last.elapsed() > Duration::from_millis(500) {
            last = Instant::now();
            let _ = app.emit("download-progress", Progress { id, done, total });
        }
    }
    file.flush().map_err(|e| e.to_string())?;
    drop(file);
    std::fs::rename(&part, &path).map_err(|e| e.to_string())?;
    Ok(done)
}
