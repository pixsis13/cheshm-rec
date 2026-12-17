use std::sync::Arc;
use std::time::Duration;
use std::{fs, path::PathBuf, time::{SystemTime, UNIX_EPOCH}};

use tauri::{AppHandle, Emitter, State};

use crate::error::{AppError, AppResult};
use crate::state::{RecorderState, StatusSnapshot};

pub const STATUS_EVENT: &str = "recording-status";
const COUNTDOWN_SECONDS: u64 = 3;

pub fn emit_status(app: &AppHandle, state: &RecorderState) {
    let _ = app.emit(STATUS_EVENT, state.snapshot());
}

/// Shared by the command and (later) the global hotkey.
pub async fn start_recording_impl(app: AppHandle, state: Arc<RecorderState>) -> AppResult<()> {
    let session = state.begin_countdown()?;
    emit_status(&app, &state);

    tokio::spawn(async move {
        for i in (1..=COUNTDOWN_SECONDS).rev() {
            let _ = app.emit("countdown", i);
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
        let _ = app.emit("countdown", 0u64);
        if state.begin_recording(session) {
            emit_status(&app, &state);
        }
    });
    Ok(())
}

pub async fn stop_recording_impl(app: AppHandle, state: Arc<RecorderState>) -> AppResult<()> {
    state.begin_stop()?;
    emit_status(&app, &state);
    state.finish_stop(None);
    emit_status(&app, &state);
    Ok(())
}

#[tauri::command]
pub async fn start_recording(app: AppHandle, state: State<'_, Arc<RecorderState>>) -> AppResult<()> {
    start_recording_impl(app, state.inner().clone()).await
}

#[tauri::command]
pub async fn stop_recording(app: AppHandle, state: State<'_, Arc<RecorderState>>) -> AppResult<()> {
    stop_recording_impl(app, state.inner().clone()).await
}

#[tauri::command]
pub async fn pause_recording(app: AppHandle, state: State<'_, Arc<RecorderState>>) -> AppResult<()> {
    state.pause()?;
    emit_status(&app, &state);
    Ok(())
}

#[tauri::command]
pub async fn resume_recording(app: AppHandle, state: State<'_, Arc<RecorderState>>) -> AppResult<()> {
    state.resume()?;
    emit_status(&app, &state);
    Ok(())
}

#[tauri::command]
pub async fn get_status(state: State<'_, Arc<RecorderState>>) -> AppResult<StatusSnapshot> {
    Ok(state.snapshot())
}

/// Persist a completed browser-captured recording. The UI sends bytes as a JSON array.
#[tauri::command]
pub async fn save_recording(data: Vec<u8>, directory: Option<String>) -> AppResult<String> {
    if data.is_empty() {
        return Err(AppError::Internal("فایل ضبط‌شده خالی است.".into()));
    }
    let dir = match directory.filter(|s| !s.trim().is_empty()) {
        Some(value) => PathBuf::from(value),
        None => {
            let home = std::env::var_os("USERPROFILE")
                .or_else(|| std::env::var_os("HOME"))
                .ok_or_else(|| AppError::Internal("پوشهٔ کاربر پیدا نشد.".into()))?;
            PathBuf::from(home).join("Videos").join("Cheshm")
        }
    };
    fs::create_dir_all(&dir).map_err(|e| AppError::Internal(format!("ساخت پوشه ممکن نشد: {e}")))?;
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH)
        .map_err(|e| AppError::Internal(e.to_string()))?.as_secs();
    let path = dir.join(format!("Cheshm-{stamp}.webm"));
    fs::write(&path, data).map_err(|e| AppError::Internal(format!("ذخیرهٔ ویدئو ناموفق بود: {e}")))?;
    Ok(path.to_string_lossy().into_owned())
}
