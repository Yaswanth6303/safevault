# Safe-Reader (Secure Library Book Viewer)

A production-grade, highly secure desktop application built with Tauri (Rust) and HTML/JS. Designed specifically for library kiosks to allow students to read a single-license book while strictly preventing theft, copying, or redistribution.

## Security Features
- **Screenshot & Screen Recording Protection:** Hooked directly into the OS Display Window Manager (via `WDA_MONITOR`). Screenshots via Snipping Tool, Print Screen, OBS Studio, and OCR tools like PowerToys Text Extractor will capture a completely blank/black screen.
- **Anti-Copy & Anti-Highlight:** CSS and JavaScript intercept and block right-clicks, text selection, and drag-and-drop.
- **Shortcut Blocking:** Blocks `Ctrl+C`, `Ctrl+S`, `Ctrl+P`, and Developer Tools (`F12`).
- **Compiled Binary:** The HTML book is bundled inside the compiled Rust `.exe`, preventing students from extracting the source `.html` files from the hard drive.

---

## 1. Adding Your Book
To add or update the book content, open `public/index.html`. 
Paste your HTML book content inside the `<div class="book-content">` container. Do not remove the `<script>` or `<style>` blocks at the top and bottom of the file, as they contain the anti-copy protections.

---

## 2. Development & Testing
If you are testing this locally on Linux, you must install the Tauri system prerequisites first:
```bash
sudo apt update && sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget file libssl-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev
```

To run the app in development mode:
```bash
cd src-tauri
cargo run
```

---

## 3. Building for Production (Important)
When you are ready to deploy this to the library computer, you **must** build it in release mode. Release mode automatically strips out the browser developer tools, making the app a secure black box.

*(Note: If the library computer runs Windows, you should run this command on a Windows machine to generate the `.exe` file)*
```bash
cd src-tauri
cargo build --release
```
Your final executable will be located in `src-tauri/target/release/safe-reader.exe`.

---

## 4. Deploying to the Library Computer (Production Grade)
To make this completely bulletproof against tech-savvy students, you must lock down the physical Windows computer using **Assigned Access (Kiosk Mode)**.

1. Create a new standard User Account on the Windows computer (e.g., named "LibraryReader").
2. Log into your Admin account, and open Windows **Settings** > **Accounts** > **Family & other users**.
3. Under "Set up a kiosk", click **Assigned access**.
4. Click **Get started**, name the kiosk, and select the "LibraryReader" account.
5. Browse and select your compiled `safe-reader.exe` application.
6. Restart the computer.

**Result:** When a student logs into the computer, it will skip the Windows Desktop entirely. Your application will launch full-screen immediately. The student cannot open a web browser, they cannot open Task Manager, they cannot minimize the app, and they cannot run background hacking tools.

