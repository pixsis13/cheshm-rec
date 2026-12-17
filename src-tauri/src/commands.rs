use std::sync::Arc;
use std::time::Duration;

use tauri::{AppHandle, Emitter, State};

use crate::error::AppResult;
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
        // TODO(مرحلهٔ capture/encoder): راه‌اندازی capture و FFmpeg اینجا انجام می‌شود.
        if state.begin_recording(session) {
            emit_status(&app, &state);
        }
    });
    Ok(())
}

pub async fn stop_recording_impl(app: AppHandle, state: Arc<RecorderState>) -> AppResult<()> {
    state.begin_stop()?;
    emit_status(&app, &state);
    // TODO(مرحلهٔ encoder): بستن stdin ی FFmpeg و انتظار برای finalize.
    state.finish_stop(None);
    emit_status(&app, &state);
    Ok(())
}

#[tauri::command]
pub async fn start_recording(
    app: AppHandle,
    state: State<'_, Arc<RecorderState>>,
) -> AppResult<()> {
    start_recording_impl(app, state.inner().clone()).await
}

#[tauri::command]
pub async fn stop_recording(
    app: AppHandle,
    state: State<'_, Arc<RecorderState>>,
) -> AppResult<()> {
    stop_recording_impl(app, state.inner().clone()).await
}

#[tauri::command]
pub async fn pause_recording(
    app: AppHandle,
    state: State<'_, Arc<RecorderState>>,
) -> AppResult<()> {
    state.pause()?;
    emit_status(&app, &state);
    Ok(())
}

#[tauri::command]
pub async fn resume_recording(
    app: AppHandle,
    state: State<'_, Arc<RecorderState>>,
) -> AppResult<()> {
    state.resume()?;
    emit_status(&app, &state);
    Ok(())
}

#[tauri::command]
pub async fn get_status(state: State<'_, Arc<RecorderState>>) -> AppResult<StatusSnapshot> {
    Ok(state.snapshot())
}
