use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::Serialize;

use crate::error::{AppError, AppResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    Idle,
    CountingDown,
    Recording,
    Paused,
    Stopping,
    Error,
}

impl Phase {
    pub fn label(self) -> &'static str {
        match self {
            Phase::Idle => "آماده",
            Phase::CountingDown => "شمارش معکوس",
            Phase::Recording => "در حال ضبط",
            Phase::Paused => "متوقف موقت",
            Phase::Stopping => "در حال توقف",
            Phase::Error => "خطا",
        }
    }
}

#[derive(Debug)]
struct Inner {
    phase: Phase,
    // Time accumulated in finished "recording" segments.
    accumulated: Duration,
    // Start of the current recording segment (None when not recording).
    segment_start: Option<Instant>,
    approx_bytes: u64,
    error: Option<String>,
    output_path: Option<String>,
    // Incremented on each session so stale countdown tasks can detect cancellation.
    session: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StatusSnapshot {
    pub phase: Phase,
    pub elapsed_ms: u64,
    pub approx_bytes: u64,
    pub error: Option<String>,
    pub output_path: Option<String>,
}

pub struct RecorderState {
    inner: Mutex<Inner>,
}

impl RecorderState {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(Inner {
                phase: Phase::Idle,
                accumulated: Duration::ZERO,
                segment_start: None,
                approx_bytes: 0,
                error: None,
                output_path: None,
                session: 0,
            }),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        // A poisoned lock still holds valid data for our simple fields.
        self.inner.lock().unwrap_or_else(|p| p.into_inner())
    }

    pub fn snapshot(&self) -> StatusSnapshot {
        let g = self.lock();
        let mut elapsed = g.accumulated;
        if let Some(s) = g.segment_start {
            elapsed += s.elapsed();
        }
        StatusSnapshot {
            phase: g.phase,
            elapsed_ms: elapsed.as_millis() as u64,
            approx_bytes: g.approx_bytes,
            error: g.error.clone(),
            output_path: g.output_path.clone(),
        }
    }

    /// Idle/Error -> CountingDown. Returns the session id.
    pub fn begin_countdown(&self) -> AppResult<u64> {
        let mut g = self.lock();
        match g.phase {
            Phase::Idle | Phase::Error => {
                g.session += 1;
                g.phase = Phase::CountingDown;
                g.accumulated = Duration::ZERO;
                g.segment_start = None;
                g.approx_bytes = 0;
                g.error = None;
                g.output_path = None;
                Ok(g.session)
            }
            p => Err(AppError::InvalidState(p.label())),
        }
    }

    /// CountingDown -> Recording, only if the session is still current.
    pub fn begin_recording(&self, session: u64) -> bool {
        let mut g = self.lock();
        if g.phase == Phase::CountingDown && g.session == session {
            g.phase = Phase::Recording;
            g.segment_start = Some(Instant::now());
            true
        } else {
            false
        }
    }

    pub fn pause(&self) -> AppResult<()> {
        let mut g = self.lock();
        match g.phase {
            Phase::Recording => {
                if let Some(s) = g.segment_start.take() {
                    g.accumulated += s.elapsed();
                }
                g.phase = Phase::Paused;
                Ok(())
            }
            p => Err(AppError::InvalidState(p.label())),
        }
    }

    pub fn resume(&self) -> AppResult<()> {
        let mut g = self.lock();
        match g.phase {
            Phase::Paused => {
                g.segment_start = Some(Instant::now());
                g.phase = Phase::Recording;
                Ok(())
            }
            p => Err(AppError::InvalidState(p.label())),
        }
    }

    /// Recording/Paused/CountingDown -> Stopping. Cancels a pending countdown.
    pub fn begin_stop(&self) -> AppResult<()> {
        let mut g = self.lock();
        match g.phase {
            Phase::CountingDown => {
                g.session += 1; // invalidate countdown task
                g.phase = Phase::Idle;
                Ok(())
            }
            Phase::Recording | Phase::Paused => {
                if let Some(s) = g.segment_start.take() {
                    g.accumulated += s.elapsed();
                }
                g.phase = Phase::Stopping;
                Ok(())
            }
            p => Err(AppError::InvalidState(p.label())),
        }
    }

    pub fn finish_stop(&self, output_path: Option<String>) {
        let mut g = self.lock();
        g.phase = Phase::Idle;
        g.output_path = output_path;
    }

    pub fn set_error(&self, msg: String) {
        let mut g = self.lock();
        g.phase = Phase::Error;
        g.segment_start = None;
        g.error = Some(msg);
    }

    pub fn is_active(&self) -> bool {
        matches!(
            self.lock().phase,
            Phase::CountingDown | Phase::Recording | Phase::Paused | Phase::Stopping
        )
    }
}
