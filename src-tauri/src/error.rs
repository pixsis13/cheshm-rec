use serde::{Serialize, Serializer};

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("این عملیات در وضعیت «{0}» مجاز نیست.")]
    InvalidState(&'static str),
    #[error("FFmpeg پیدا نشد. لطفاً آن را نصب کنید یا مسیرش را در تنظیمات بدهید.")]
    FfmpegMissing,
    #[error("دسترسی به میکروفون ممکن نیست.")]
    MicDenied,
    #[error("خطای داخلی: {0}")]
    Internal(String),
}

impl From<anyhow::Error> for AppError {
    fn from(e: anyhow::Error) -> Self {
        AppError::Internal(e.to_string())
    }
}

// Tauri commands need Serialize errors; the UI receives the Persian message.
impl Serialize for AppError {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_string())
    }
}

pub type AppResult<T> = Result<T, AppError>;
