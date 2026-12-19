# مترجم و زیرنویس‌پرو | LinguaSub Studio (نسخه دسکتاپ Windows — Rust + Tauri v2)

این پروژه نسخه دسکتاپ سبک و بومی (حدود ۵ تا ۱۰ مگابایت پس از بیلد) از برنامه **LinguaSub Studio** با هسته **Rust + Tauri v2** و رابط کاربری دقیق `web/index.html` است.

## ویژگی‌های دسکتاپ
- پنجره بومی ویندوز با عنوان `LinguaSub Studio | مترجم و زیرنویس‌پرو` و حداقل اندازه `900×600`
- ادغام با پنجره ذخیره بومی ویندوز (`save_text_file`) هنگام گرفتن خروجی `.srt`، `.vtt`، `.ass`، `.doc`، `.html`، `.md`، `.txt` و بکاپ‌های JSON
- نصب‌کننده NSIS (حالت `currentUser`، بدون نیاز به دسترسی Administrator) با میان‌بر دسکتاپ و منوی استارت + خروجی `.msi`

## پیش‌نیازهای ساخت روی ویندوز
1. **Node.js (نسخه LTS)**: https://nodejs.org
2. **Rust / Cargo**: https://rustup.rs
3. **Microsoft C++ Build Tools** (گزینه *Desktop development with C++*)
4. **WebView2 Runtime** (در ویندوز ۱۰/۱۱ به‌صورت پیش‌فرض نصب است)

## روش ۱: ساخت محلی با یک کلیک
کافی است فایل `build_windows.bat` را اجرا کنید. فایل‌های نصبی نهایی در مسیرهای زیر ساخته می‌شوند:
- `src-tauri/target/release/bundle/nsis/` (فایل `.exe`)
- `src-tauri/target/release/bundle/msi/` (فایل `.msi`)

## روش ۲: ساخت ابری با GitHub Actions (بدون نیاز به نصب ابزار روی کامپیوتر)
پروژه را در یک مخزن GitHub قرار دهید؛ فایل `.github/workflows/build-windows.yml` به‌صورت خودکار روی `windows-latest` اجرا شده و فایل‌های `.exe` و `.msi` را در بخش **Artifacts** برای دانلود آماده می‌کند.
