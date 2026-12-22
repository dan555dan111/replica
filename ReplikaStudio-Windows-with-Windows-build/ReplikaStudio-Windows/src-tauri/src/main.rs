#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use base64::{engine::general_purpose::STANDARD, Engine as _};
use std::{fs, path::PathBuf, process::Command};
use tauri::Manager;

#[tauri::command]
async fn convert_webm_to_mp4(app: tauri::AppHandle, webm_base64: String, output_path: String) -> Result<(), String> {
    let ffmpeg = resolve_ffmpeg(&app)?;
    let cache = app.path().app_cache_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&cache).map_err(|e| format!("Не удалось создать временную папку: {e}"))?;
    let input = cache.join(format!("replika-export-{}.webm", std::process::id()));
    let output = PathBuf::from(output_path);
    let bytes = STANDARD.decode(webm_base64).map_err(|e| format!("Некорректные данные видео: {e}"))?;
    fs::write(&input, bytes).map_err(|e| format!("Не удалось записать временное видео: {e}"))?;

    let result = Command::new(ffmpeg)
        .args(["-y", "-i"])
        .arg(&input)
        .args(["-c:v", "libx264", "-preset", "medium", "-crf", "18", "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "192k", "-movflags", "+faststart"])
        .arg(&output)
        .output()
        .map_err(|e| format!("Не удалось запустить FFmpeg: {e}"))?;

    let _ = fs::remove_file(&input);
    if !result.status.success() {
        let detail = String::from_utf8_lossy(&result.stderr);
        return Err(format!("FFmpeg не смог создать MP4: {}", detail.lines().rev().take(8).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join("\n")));
    }
    Ok(())
}

fn resolve_ffmpeg(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let candidates = [
        app.path().resource_dir().ok().map(|p| p.join("resources").join("ffmpeg.exe")),
        std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join("resources").join("ffmpeg.exe"))),
        Some(PathBuf::from("ffmpeg.exe")),
    ];
    for path in candidates.into_iter().flatten() {
        if path.is_file() { return Ok(path); }
    }
    Err("Не найден FFmpeg. Поместите ffmpeg.exe в src-tauri/resources и пересоберите приложение.".into())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![convert_webm_to_mp4])
        .run(tauri::generate_context!())
        .expect("ошибка запуска приложения Реплика");
}
