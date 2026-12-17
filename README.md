# چشم (Cheshm)

ضبط‌کنندهٔ سبک صفحه‌نمایش برای ویندوز، ساخته‌شده با Rust + Tauri v2 + React.

## پیش‌نیازها
- Windows 10/11
- Rust stable (https://rustup.rs) و Visual Studio Build Tools (Desktop development with C++)
- Node.js 18 یا بالاتر
- WebView2 (در ویندوز ۱۱ از قبل نصب است)
- FFmpeg (از مرحلهٔ encoder به بعد لازم است):
  `winget install Gyan.FFmpeg` یا دانلود از https://www.gyan.dev/ffmpeg/builds/
  و قرار دادن `ffmpeg.exe` در PATH

## اجرا
    npm install
    npm run tauri dev

آیکن‌های پیش‌فرض (یک مربع ساده) در `src-tauri/icons` قرار دارند. برای آیکن
اصلی خودتان یک PNG مربع ۱۰۲۴ پیکسلی بدهید و این دستور را اجرا کنید:

    npx tauri icon path/to/icon.png

## ساخت خروجی release
    npm run tauri build
فایل نصب (NSIS) در `src-tauri/target/release/bundle/nsis` ساخته می‌شود.

## وضعیت فعلی (مرحلهٔ ۱)
پنجرهٔ اصلی، state machine ضبط، شمارش معکوس، توقف موقت/ادامه، tray و
بستن به tray کار می‌کنند. capture، صدا، FFmpeg، hotkey و تنظیمات در مراحل بعد
اضافه می‌شوند، بنابراین فعلاً فایل ویدئویی ذخیره نمی‌شود.
