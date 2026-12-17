# چشم (Cheshm)

ضبط‌کنندهٔ سبک صفحه‌نمایش برای ویندوز، ساخته‌شده با Rust + Tauri v2 + React.

## قابلیت‌ها
- ضبط صفحه یا پنجره با انتخاب‌گر اشتراک‌گذاری صفحهٔ Windows/WebView2
- شمارش معکوس، توقف موقت و ادامه
- ذخیرهٔ خودکار فایل WebM در `Videos/Cheshm`
- امکان تعیین مسیر ذخیره‌سازی دلخواه در تنظیمات برنامه

## پیش‌نیازها
- Windows 10/11 و WebView2
- Rust stable و Visual Studio Build Tools (Desktop development with C++)
- Node.js 18 یا بالاتر

## اجرا
    npm install
    npm run tauri dev

## ساخت خروجی release
    npm run tauri build
فایل نصب (NSIS) در `src-tauri/target/release/bundle/nsis` ساخته می‌شود.

## نکته‌ها
- فرمت خروجی فعلی WebM است؛ MP4 و انتخاب ضبط صدای سیستم در مرحلهٔ بعدی قابل اضافه شدن هستند.
- برای شروع ضبط، منبع صفحه را در پنجرهٔ انتخاب‌گر سیستم انتخاب و تأیید کنید.
