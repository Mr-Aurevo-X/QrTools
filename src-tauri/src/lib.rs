// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mr-Aurevo-X
// Author: Mr-Aurevo-X | https://github.com/Mr-Aurevo-X
//! QrTools host (Tauri) — same contract as the former pywebview `Api` (host/host.py).
//! ui/tauri-bridge.js maps `window.pywebview.api.<name>(...)` to these commands.

mod batch;
mod payload;
mod render;
mod settings;

use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tauri::{AppHandle, Manager, State, WebviewWindow};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

const CRYPTO_JSON: &str = include_str!("../../host/crypto_donations.json");
const DISCORD_URL: &str = "https://discord.com/users/406891052516114442";

#[derive(Default)]
struct LastQr {
    png: Option<Vec<u8>>,
    payload: String,
}

struct AppState(Mutex<LastQr>);

type Res = Result<Value, String>;

fn err(e: impl std::fmt::Display) -> Value {
    json!({"ok": false, "error": e.to_string()})
}

fn clamp_i(v: Option<i64>, default: i64, lo: i64, hi: i64) -> u32 {
    let v = match v {
        Some(0) | None => default,
        Some(v) => v,
    };
    v.clamp(lo, hi) as u32
}

fn downloads_dir(app: &AppHandle) -> Option<PathBuf> {
    app.path().download_dir().ok().filter(|p| p.is_dir())
}

// ---- clipboard ---------------------------------------------------------

fn clipboard_text(text: &str) -> Result<(), String> {
    let mut cb = arboard::Clipboard::new().map_err(|e| e.to_string())?;
    cb.set_text(text.to_string()).map_err(|e| e.to_string())
}

fn clipboard_png(png: &[u8]) -> Result<(), String> {
    let img = image::load_from_memory(png)
        .map_err(|e| e.to_string())?
        .to_rgba8();
    let (w, h) = img.dimensions();
    let mut cb = arboard::Clipboard::new().map_err(|e| e.to_string())?;
    cb.set_image(arboard::ImageData {
        width: w as usize,
        height: h as usize,
        bytes: std::borrow::Cow::Owned(img.into_raw()),
    })
    .map_err(|e| e.to_string())
}

#[tauri::command]
fn copy_text(text: Option<String>) -> Value {
    match clipboard_text(&text.unwrap_or_default()) {
        Ok(()) => json!({"ok": true}),
        Err(e) => err(e),
    }
}

#[tauri::command]
fn copy_payload(state: State<'_, AppState>, text: Option<String>) -> Value {
    let text = text.unwrap_or_else(|| {
        state
            .0
            .lock()
            .map(|l| l.payload.clone())
            .unwrap_or_default()
    });
    copy_text(Some(text))
}

#[tauri::command]
fn copy_image(state: State<'_, AppState>) -> Value {
    let png = state.0.lock().ok().and_then(|l| l.png.clone());
    let Some(png) = png else {
        return err("No QR generated yet");
    };
    match clipboard_png(&png) {
        Ok(()) => json!({"ok": true}),
        Err(e) => err(e),
    }
}

// ---- single QR ---------------------------------------------------------

#[tauri::command]
fn build_payload(mode: Option<String>, fields: Option<Value>) -> Value {
    payload::build_payload(&mode.unwrap_or_default(), &fields.unwrap_or(Value::Null))
}

#[tauri::command]
fn generate(
    state: State<'_, AppState>,
    mode: Option<String>,
    fields: Option<Value>,
    ecc: Option<String>,
    size: Option<i64>,
    border: Option<i64>,
    payload: Option<String>,
) -> Value {
    let (made, qr) = make_qr(mode, fields, ecc, size, border, payload);
    // A refused code replaces the previous one too: Save, Print and Copy must never use a code no longer on screen.
    if let Ok(mut last) = state.0.lock() {
        *last = qr;
    }
    made
}

/// The answer for the page and the code to keep, empty when there is none.
fn make_qr(
    mode: Option<String>,
    fields: Option<Value>,
    ecc: Option<String>,
    size: Option<i64>,
    border: Option<i64>,
    payload: Option<String>,
) -> (Value, LastQr) {
    let mode = mode.unwrap_or_else(|| "text".into());
    let (payload, built_mode) = match payload.filter(|p| !p.is_empty()) {
        Some(p) => (p, mode.clone()),
        None => {
            let built = payload::build_payload(&mode, &fields.unwrap_or(Value::Null));
            if built["ok"] != json!(true) {
                return (built, LastQr::default());
            }
            (
                built["payload"].as_str().unwrap_or("").to_string(),
                built["mode"].as_str().unwrap_or(&mode).to_string(),
            )
        }
    };
    let size = clamp_i(size, 512, 256, 1024);
    let border = clamp_i(border, 2, 1, 8);
    let r = match render::render_png(&payload, ecc.as_deref().unwrap_or("M"), size, border) {
        Ok(r) => r,
        Err(e) => return (err(e), LastQr::default()),
    };
    let (b64, url) = render::data_url(&r.png);
    let made = json!({
        "ok": true, "mode": built_mode, "payload": payload, "dataUrl": url, "pngBase64": b64,
        "size": size, "ecc": r.ecc, "bytes": r.png.len(), "version": r.version,
    });
    let png = Some(r.png);
    (made, LastQr { png, payload })
}

#[tauri::command]
async fn save_png(
    app: AppHandle,
    window: WebviewWindow,
    state: State<'_, AppState>,
    suggested_name: Option<String>,
) -> Res {
    let png = state.0.lock().ok().and_then(|l| l.png.clone());
    let Some(png) = png else {
        return Ok(err("No QR generated yet"));
    };
    let mut name = suggested_name
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "QrTools.png".into());
    if !name.to_lowercase().ends_with(".png") {
        name.push_str(".png");
    }
    let mut dlg = app
        .dialog()
        .file()
        .set_parent(&window)
        .set_file_name(&name)
        .add_filter("PNG", &["png"]);
    if let Some(d) = downloads_dir(&app) {
        dlg = dlg.set_directory(d);
    }
    let Some(path) = dlg.blocking_save_file().and_then(|p| p.into_path().ok()) else {
        return Ok(err("cancelled"));
    };
    Ok(match std::fs::write(&path, png) {
        Ok(()) => json!({"ok": true, "path": path.to_string_lossy()}),
        Err(e) => err(e),
    })
}

/// Removes the `QrTools_<stamp>.png` files left by earlier prints. The print
/// verb hands the file to another program, so only old ones can go.
fn purge_old_prints(dir: &Path, max_age: std::time::Duration) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let is_print = name
            .strip_prefix("QrTools_")
            .and_then(|n| n.strip_suffix(".png"))
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit()));
        let is_old = entry
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.elapsed().ok())
            .is_some_and(|age| age > max_age);
        if is_print && is_old {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

#[tauri::command]
fn print_image(state: State<'_, AppState>) -> Value {
    let png = state.0.lock().ok().and_then(|l| l.png.clone());
    let Some(png) = png else {
        return err("No QR generated yet");
    };
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let dir = std::env::temp_dir();
    purge_old_prints(&dir, std::time::Duration::from_secs(3600));
    let path = dir.join(format!("QrTools_{stamp}.png"));
    if let Err(e) = std::fs::write(&path, png) {
        return err(e);
    }
    match shell_print(&path) {
        Ok(()) => json!({"ok": true, "path": path.to_string_lossy()}),
        Err(e) => {
            let _ = std::fs::remove_file(&path);
            err(e)
        }
    }
}

#[cfg(windows)]
fn shell_print(path: &Path) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    let wide = |s: &std::ffi::OsStr| s.encode_wide().chain(Some(0)).collect::<Vec<u16>>();
    let verb = wide(std::ffi::OsStr::new("print"));
    let file = wide(path.as_os_str());
    // SAFETY: valid NUL-terminated UTF-16 buffers that outlive the call.
    let h = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            file.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    if (h as isize) > 32 {
        Ok(())
    } else {
        Err(format!("ShellExecute print failed ({})", h as isize))
    }
}

#[cfg(not(windows))]
fn shell_print(_path: &Path) -> Result<(), String> {
    Err("unsupported".into())
}

// ---- batch ("Lot") -----------------------------------------------------

#[tauri::command]
async fn import_file(app: AppHandle, window: WebviewWindow) -> Res {
    let (lists, all_files) = if settings::language() == "en" {
        ("Lists (*.csv;*.txt)", "All files (*.*)")
    } else {
        ("Listes (*.csv;*.txt)", "Tous les fichiers (*.*)")
    };
    let picked = app
        .dialog()
        .file()
        .set_parent(&window)
        .add_filter(lists, &["csv", "txt"])
        .add_filter(all_files, &["*"])
        .blocking_pick_file()
        .and_then(|p| p.into_path().ok());
    let Some(path) = picked else {
        return Ok(err("cancelled"));
    };
    Ok(match std::fs::read(&path) {
        Ok(data) => json!({
            "ok": true,
            "text": batch::decode_text(&data),
            "name": path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(),
        }),
        Err(e) => err(e),
    })
}

#[tauri::command]
fn preview(
    text: Option<String>,
    ecc: Option<String>,
    size: Option<i64>,
    border: Option<i64>,
    csv_mode: Option<bool>,
) -> Value {
    let rows = batch::parse_rows(&text.unwrap_or_default(), csv_mode.unwrap_or(false));
    let count = rows.len();
    let mut preview_url = Value::Null;
    if let Some(first) = rows.first() {
        let size = clamp_i(Some(size.unwrap_or(512).min(512)), 512, 128, 2048);
        let border = clamp_i(border, 2, 1, 16);
        if let Ok(r) =
            render::render_png(&first.payload, ecc.as_deref().unwrap_or("M"), size, border)
        {
            preview_url = Value::String(render::data_url(&r.png).1);
        }
    }
    let sample: Vec<&str> = rows.iter().take(5).map(|r| r.payload.as_str()).collect();
    json!({"ok": true, "count": count, "truncated": count >= batch::MAX_ROWS, "sample": sample, "previewUrl": preview_url})
}

// Each argument is a named field of the IPC call in ui/tauri-bridge.js: grouping
// them in a struct would change the command contract.
#[allow(clippy::too_many_arguments)]
#[tauri::command]
async fn generate_batch(
    app: AppHandle,
    window: WebviewWindow,
    text: Option<String>,
    ecc: Option<String>,
    size: Option<i64>,
    border: Option<i64>,
    csv_mode: Option<bool>,
    make_zip: Option<bool>,
) -> Res {
    let rows = batch::parse_rows(&text.unwrap_or_default(), csv_mode.unwrap_or(false));
    if rows.is_empty() {
        return Ok(err("empty"));
    }
    let mut dlg = app.dialog().file().set_parent(&window);
    if let Some(d) = downloads_dir(&app) {
        dlg = dlg.set_directory(d);
    }
    let Some(out_dir) = dlg.blocking_pick_folder().and_then(|p| p.into_path().ok()) else {
        return Ok(err("cancelled"));
    };
    let ecc_in = ecc.unwrap_or_else(|| "M".into());
    let size_px = clamp_i(size, 512, 128, 2048);
    let border = clamp_i(border, 2, 1, 16);

    let mut batch_dir = out_dir.join("QrTools");
    let mut i = 2;
    while batch_dir.exists() {
        batch_dir = out_dir.join(format!("QrTools_{i}"));
        i += 1;
    }
    if let Err(e) = std::fs::create_dir_all(&batch_dir) {
        return Ok(err(e));
    }

    let pad = 3.max(rows.len().to_string().len());
    let mut used = std::collections::HashSet::new();
    let mut written: Vec<PathBuf> = Vec::new();
    let mut failures: Vec<Value> = Vec::new();
    for (idx0, row) in rows.iter().enumerate() {
        let idx = idx0 + 1;
        let fallback = format!("qr-{idx:0pad$}");
        let stem = if !row.name.trim().is_empty() {
            batch::slugify(row.name.trim(), &fallback)
        } else {
            format!("{idx:0pad$}_{}", batch::slugify(&row.payload, &fallback))
        };
        let mut name = format!("{stem}.png");
        let mut n = 2;
        while used.contains(&name.to_lowercase()) {
            name = format!("{stem}_{n}.png");
            n += 1;
        }
        used.insert(name.to_lowercase());
        let target = batch_dir.join(&name);
        let res = render::render_png(&row.payload, &ecc_in, size_px, border)
            .and_then(|r| std::fs::write(&target, r.png).map_err(|e| e.to_string()));
        match res {
            Ok(()) => written.push(target),
            Err(e) => failures.push(json!({"row": idx, "payload": row.payload.chars().take(80).collect::<String>(), "error": e})),
        }
    }

    let mut zip_path: Option<PathBuf> = None;
    if make_zip.unwrap_or(false) && !written.is_empty() {
        let zp = batch_dir.with_extension("zip");
        match write_zip(&zp, &written) {
            Ok(()) => zip_path = Some(zp),
            Err(e) => failures.push(json!({"row": 0, "payload": "(zip)", "error": e})),
        }
    }
    Ok(json!({
        "ok": true,
        "count": written.len(),
        "total": rows.len(),
        "folder": batch_dir.to_string_lossy(),
        "zipPath": zip_path.map(|p| p.to_string_lossy().to_string()),
        "failures": failures,
        "ecc": ecc_in.to_uppercase(),
        "size": size.filter(|s| *s != 0).unwrap_or(512),
    }))
}

fn write_zip(path: &Path, files: &[PathBuf]) -> Result<(), String> {
    use std::io::Write;
    let f = std::fs::File::create(path).map_err(|e| e.to_string())?;
    let mut zw = zip::ZipWriter::new(f);
    let opts = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    for p in files {
        let name = p
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        zw.start_file(name, opts).map_err(|e| e.to_string())?;
        zw.write_all(&std::fs::read(p).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
    }
    zw.finish().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn reveal(app: AppHandle, path: Option<String>) -> Value {
    let target = PathBuf::from(path.unwrap_or_default());
    if !target.exists() {
        return err("not_found");
    }
    let dir = if target.is_dir() {
        target
    } else {
        target.parent().map(Path::to_path_buf).unwrap_or(target)
    };
    match app
        .opener()
        .open_path(dir.to_string_lossy().to_string(), None::<&str>)
    {
        Ok(()) => json!({"ok": true}),
        Err(e) => err(e),
    }
}

// ---- support (Discord + crypto) ----------------------------------------

fn crypto_assets() -> Vec<Value> {
    let data: Value =
        serde_json::from_str(CRYPTO_JSON.trim_start_matches('\u{feff}')).unwrap_or(Value::Null);
    let mut out = Vec::new();
    for row in data["assets"].as_array().cloned().unwrap_or_default() {
        let s = |k: &str| row[k].as_str().unwrap_or("").trim().to_string();
        let (id, addr) = (s("id").to_lowercase(), s("address"));
        if id.is_empty() || addr.is_empty() {
            continue;
        }
        let mut item = json!({"id": id, "symbol": s("symbol"), "name": s("name"), "network": s("network"), "address": addr});
        if !s("note").is_empty() {
            item["note"] = Value::String(s("note"));
        }
        out.push(item);
    }
    out
}

#[tauri::command]
fn list_crypto_donations() -> Value {
    let assets = crypto_assets();
    json!({"ok": true, "count": assets.len(), "assets": assets})
}

#[tauri::command]
fn copy_crypto_address(asset_id: Option<String>) -> Value {
    let key = asset_id.unwrap_or_default().trim().to_lowercase();
    if key.is_empty() {
        return err("missing asset id");
    }
    let Some(row) = crypto_assets().into_iter().find(|r| r["id"] == json!(key)) else {
        return err(format!("unknown asset: '{key}'"));
    };
    let address = row["address"].as_str().unwrap_or("").to_string();
    if let Err(e) = clipboard_text(&address) {
        return json!({"ok": false, "error": e, "asset": key});
    }
    let chars: Vec<char> = address.chars().collect();
    let preview = if chars.len() > 16 {
        format!(
            "{}...{}",
            chars[..8].iter().collect::<String>(),
            chars[chars.len() - 6..].iter().collect::<String>()
        )
    } else {
        address.clone()
    };
    json!({"ok": true, "asset": key, "symbol": row["symbol"], "network": row["network"], "preview": preview})
}

#[tauri::command]
fn open_support_url(app: AppHandle, kind: Option<String>) -> Value {
    let key = kind.unwrap_or_default().trim().to_lowercase();
    if key != "discord" {
        return err(format!("unknown support kind: '{key}'"));
    }
    match app.opener().open_url(DISCORD_URL, None::<&str>) {
        Ok(()) => json!({"ok": true, "kind": key, "url": DISCORD_URL}),
        Err(e) => json!({"ok": false, "error": e.to_string(), "url": DISCORD_URL}),
    }
}

// ---- suite settings / about / updates ----------------------------------

#[tauri::command]
fn get_suite_accent() -> Value {
    json!({"ok": true, "accent": settings::accent()})
}

#[tauri::command]
fn get_suite_language() -> Value {
    json!({"ok": true, "language": settings::language()})
}

#[tauri::command]
fn get_suite_theme() -> Value {
    json!({"ok": true, "theme": settings::theme()})
}

#[tauri::command]
fn get_suite_settings() -> Value {
    json!({"ok": true, "accent": settings::accent(), "language": settings::language(), "theme": settings::theme()})
}

#[tauri::command]
fn set_suite_language(lang: Option<String>) -> Value {
    let key = if lang.unwrap_or_default().trim().eq_ignore_ascii_case("en") {
        "en"
    } else {
        "fr"
    };
    let mut p = Map::new();
    p.insert("language".into(), json!(key));
    settings::merge_user(p);
    json!({"ok": true, "language": key})
}

fn local_version(app: &AppHandle) -> String {
    app.package_info().version.to_string()
}

#[tauri::command]
fn get_version(app: AppHandle) -> Value {
    json!({
        "ok": true,
        "version": local_version(&app),
        "repo": settings::RELEASE_REPO,
        "origin": settings::BUILD_ORIGIN,
    })
}

#[tauri::command]
fn set_check_updates(enabled: Option<bool>) -> Value {
    let enabled = enabled.unwrap_or(true);
    let mut p = Map::new();
    p.insert("checkGithubUpdates".into(), json!(enabled));
    settings::merge_user(p);
    json!({
        "ok": true, "checkGithubUpdates": enabled, "checkUpdates": enabled,
        "path": settings::user_settings_path().to_string_lossy(),
    })
}

#[tauri::command]
fn get_update_prefs() -> Value {
    let enabled = settings::update_check_enabled();
    json!({
        "ok": true, "checkGithubUpdates": enabled, "checkUpdates": enabled, "autoUpdate": false,
        "repo": settings::RELEASE_REPO, "repoUrl": format!("https://github.com/{}", settings::RELEASE_REPO),
    })
}

/// Local half of `check_for_update` (the GitHub request itself runs in tauri-bridge.js).
#[tauri::command]
fn get_update_state(app: AppHandle) -> Value {
    let app_s = settings::read_app();
    json!({
        "ok": true,
        "local": local_version(&app),
        "enabled": settings::update_check_enabled(),
        "skipVersion": app_s.get("skipVersion").and_then(Value::as_str).map(settings::normalize_version),
        "autoUpdate": app_s.get("autoUpdate").and_then(Value::as_bool).unwrap_or(false),
        "repo": settings::RELEASE_REPO,
    })
}

#[tauri::command]
fn dismiss_update(version: Option<String>) -> Value {
    let ver = settings::normalize_version(&version.unwrap_or_default());
    if !ver.is_empty() {
        let mut p = Map::new();
        p.insert("skipVersion".into(), json!(ver));
        settings::merge_app(p);
    }
    json!({"ok": true, "skipVersion": if ver.is_empty() { Value::Null } else { json!(ver) }})
}

#[tauri::command]
fn set_auto_update(enabled: Option<bool>) -> Value {
    let mut p = Map::new();
    p.insert("autoUpdate".into(), json!(enabled.unwrap_or(false)));
    let data = settings::merge_app(p);
    json!({"ok": true, "autoUpdate": data.get("autoUpdate").and_then(Value::as_bool).unwrap_or(false)})
}

#[tauri::command]
fn apply_update() -> Value {
    let url = format!(
        "https://github.com/{}/releases/latest",
        settings::RELEASE_REPO
    );
    json!({
        "ok": false, "applied": false, "error": "in_app_update_disabled",
        "message": "Install from GitHub Releases in your browser.", "repoUrl": url, "htmlUrl": url,
    })
}

/// Owners accepted for a release page. The repositories are moving from Mr-Aurevo-X to MrAurevo:
/// GitHub redirects the old address, and `html_url` then names the new owner. Exact names only,
/// compared in lower case.
const RELEASE_OWNERS: [&str; 2] = ["mr-aurevo-x", "mraurevo"];

fn allowed_release_url(raw: &str) -> bool {
    let Some(rest) = raw.strip_prefix("https://") else {
        return false;
    };
    let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
    let host = host.to_lowercase();
    let org = path
        .split('/')
        .find(|p| !p.is_empty())
        .unwrap_or("")
        .to_lowercase();
    let path_only = path.split(['?', '#']).next().unwrap_or("").to_lowercase();
    (host == "github.com" || host == "www.github.com")
        && RELEASE_OWNERS.contains(&org.as_str())
        && path_only.contains("/releases")
}

#[tauri::command]
fn open_release_page(app: AppHandle, url: Option<String>) -> Value {
    let raw = url
        .map(|u| u.trim().to_string())
        .filter(|u| !u.is_empty())
        .unwrap_or_else(|| {
            format!(
                "https://github.com/{}/releases/latest",
                settings::RELEASE_REPO
            )
        });
    if !allowed_release_url(&raw) {
        return err("release URL rejected");
    }
    match app.opener().open_url(&raw, None::<&str>) {
        Ok(()) => json!({"ok": true, "url": raw}),
        Err(e) => json!({"ok": false, "error": e.to_string(), "url": raw}),
    }
}

#[tauri::command]
fn get_about_local_paths(app: AppHandle) -> Value {
    let mut entries = Vec::new();
    if let Some(dir) = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
    {
        entries.push(json!({
            "id": "app",
            "label": "Install (dossier de l’app)",
            "labelEn": "Install (app folder)",
            "path": dir.to_string_lossy(),
            "hint": "Dossier d’installation de QrTools — désinstaller via Paramètres Windows › Applications.",
            "hintEn": "QrTools install folder — uninstall via Windows Settings › Apps.",
        }));
    }
    entries.push(json!({
        "id": "settings",
        "label": "Préférences QrTools (legacy)",
        "labelEn": "QrTools prefs (legacy)",
        "path": settings::app_settings_path().to_string_lossy(),
        "hint": "Ancien fichier app (skipVersion…) — safe à supprimer.",
        "hintEn": "Legacy app file (skipVersion…) — safe to delete.",
    }));
    entries.push(json!({
        "id": "shared",
        "label": "Préférences partagées (accent, langue, vérif. maj)",
        "labelEn": "Shared prefs (accent, language, update check)",
        "path": settings::user_settings_path().to_string_lossy(),
        "hint": "user-settings.json partagé (checkGithubUpdates) — à garder si d’autres apps restent.",
        "hintEn": "Shared user-settings.json (checkGithubUpdates) — keep if other apps remain.",
    }));
    if let Ok(dir) = app.path().app_local_data_dir() {
        entries.push(json!({
            "id": "webview",
            "label": "Cache WebView2",
            "labelEn": "WebView2 cache",
            "path": dir.to_string_lossy(),
            "hint": "Cache du moteur d’affichage (aucune donnée saisie) — supprimable après désinstallation.",
            "hintEn": "Display engine cache (nothing you typed) — safe to delete after uninstalling.",
        }));
    }
    json!({"ok": true, "paths": entries})
}

// ---- frameless window chrome --------------------------------------------

#[tauri::command]
fn window_minimize(window: WebviewWindow) -> Value {
    match window.minimize() {
        Ok(()) => json!({"ok": true}),
        Err(e) => err(e),
    }
}

#[tauri::command]
fn window_toggle_maximize(window: WebviewWindow) -> Value {
    let maximized = window.is_maximized().unwrap_or(false);
    let r = if maximized {
        window.unmaximize()
    } else {
        window.maximize()
    };
    match r {
        Ok(()) => json!({"ok": true, "maximized": !maximized}),
        Err(e) => err(e),
    }
}

#[tauri::command]
fn window_close(window: WebviewWindow) -> Value {
    match window.close() {
        Ok(()) => json!({"ok": true}),
        Err(e) => err(e),
    }
}

#[tauri::command]
fn window_start_drag(window: WebviewWindow) -> Value {
    match window.start_dragging() {
        Ok(()) => json!({"ok": true}),
        Err(e) => err(e),
    }
}

#[tauri::command]
fn window_start_resize(window: tauri::Window, edge: Option<String>) -> Value {
    use tauri_runtime::ResizeDirection as D;
    let key = edge
        .unwrap_or_else(|| "right".into())
        .trim()
        .to_lowercase()
        .replace('_', "-");
    let dir = match key.as_str() {
        "left" => D::West,
        "right" => D::East,
        "top" => D::North,
        "bottom" => D::South,
        "top-left" => D::NorthWest,
        "top-right" => D::NorthEast,
        "bottom-left" => D::SouthWest,
        "bottom-right" => D::SouthEast,
        _ => return err(format!("bad edge: {key}")),
    };
    match window.start_resize_dragging(dir) {
        Ok(()) => json!({"ok": true}),
        Err(e) => err(e),
    }
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(AppState(Mutex::new(LastQr::default())))
        .invoke_handler(tauri::generate_handler![
            build_payload,
            generate,
            save_png,
            copy_image,
            print_image,
            copy_payload,
            copy_text,
            import_file,
            preview,
            generate_batch,
            reveal,
            list_crypto_donations,
            copy_crypto_address,
            open_support_url,
            get_suite_accent,
            get_suite_language,
            get_suite_theme,
            get_suite_settings,
            set_suite_language,
            get_version,
            set_check_updates,
            get_update_prefs,
            get_update_state,
            dismiss_update,
            set_auto_update,
            apply_update,
            open_release_page,
            get_about_local_paths,
            window_minimize,
            window_toggle_maximize,
            window_close,
            window_start_drag,
            window_start_resize,
        ])
        .run(tauri::generate_context!())
        .expect("error while running QrTools");
}

#[cfg(test)]
mod last_qr {
    use super::*;

    #[test]
    fn a_refused_code_leaves_nothing_to_save_or_print() {
        let geo = |lat: &str| {
            let fields = json!({"lat": lat, "lon": "2.35"});
            make_qr(Some("geo".into()), Some(fields), None, None, None, None)
        };
        let (made, qr) = geo("48.85");
        assert_eq!(made["ok"], json!(true));
        assert!(qr.png.is_some());
        assert_eq!(qr.payload, "geo:48.85,2.35");
        let (made, qr) = geo("91");
        assert_eq!(made["error"], json!("Invalid coordinates"));
        assert!(qr.png.is_none() && qr.payload.is_empty());
        let too_long = Some("x".repeat(9000));
        let (made, qr) = make_qr(None, None, None, None, None, too_long);
        assert_eq!(made["ok"], json!(false));
        assert!(qr.png.is_none());
    }
}

#[cfg(test)]
mod print_temp {
    use super::*;

    #[test]
    fn old_print_files_are_purged() {
        let dir = std::env::temp_dir().join(format!("qrtools-purge-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let old = std::time::SystemTime::now() - std::time::Duration::from_secs(7200);
        let touch = |name: &str, mtime: std::time::SystemTime| {
            let f = std::fs::File::create(dir.join(name)).unwrap();
            f.set_modified(mtime).unwrap();
        };
        touch("QrTools_100.png", old);
        touch("QrTools_200.png", std::time::SystemTime::now());
        touch("Other_100.png", old);
        touch("QrTools_100.txt", old);
        purge_old_prints(&dir, std::time::Duration::from_secs(3600));
        assert!(!dir.join("QrTools_100.png").exists());
        assert!(dir.join("QrTools_200.png").exists());
        assert!(dir.join("Other_100.png").exists());
        assert!(dir.join("QrTools_100.txt").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

#[cfg(test)]
mod parity {
    //! Compares with the Python host: set QRTOOLS_PARITY_CASES to a JSON file
    //! produced from host/host.py (build_payload, _parse_rows, _slugify). Skipped otherwise.
    use super::*;

    #[test]
    fn python_parity() {
        let Ok(path) = std::env::var("QRTOOLS_PARITY_CASES") else {
            return;
        };
        let data: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let mut bad = 0;
        for c in data["payloads"].as_array().unwrap() {
            let got = payload::build_payload(c["mode"].as_str().unwrap(), &c["fields"]);
            if got != c["expected"] {
                bad += 1;
                eprintln!(
                    "PAYLOAD {}\n  py: {}\n  rs: {}",
                    c["mode"], c["expected"], got
                );
            }
        }
        for c in data["rows"].as_array().unwrap() {
            let got: Vec<Value> =
                batch::parse_rows(c["text"].as_str().unwrap(), c["csv"].as_bool().unwrap())
                    .into_iter()
                    .map(|r| json!({"payload": r.payload, "name": r.name}))
                    .collect();
            if Value::Array(got.clone()) != c["expected"] {
                bad += 1;
                eprintln!("ROWS\n  py: {}\n  rs: {:?}", c["expected"], got);
            }
        }
        for c in data["slugs"].as_array().unwrap() {
            let got = batch::slugify(c["v"].as_str().unwrap(), "fb");
            if json!(got) != c["expected"] {
                bad += 1;
                eprintln!("SLUG {}\n  py: {}\n  rs: {}", c["v"], c["expected"], got);
            }
        }
        assert_eq!(bad, 0, "{bad} parity mismatches");
    }
}

#[cfg(test)]
mod release_owner {
    use super::*;

    #[test]
    fn both_owners_are_accepted_and_nothing_else() {
        for ok in [
            "https://github.com/Mr-Aurevo-X/QrTools/releases/tag/v9.0.0",
            "https://github.com/MrAurevo/QrTools/releases/tag/v9.0.0",
            "https://github.com/mraurevo/QrTools/releases/latest",
        ] {
            assert!(allowed_release_url(ok), "{ok}");
        }
        for bad in [
            "https://github.com/mraurevo-x/QrTools/releases/tag/v9.0.0",
            "https://github.com/mr-aurevo/QrTools/releases/tag/v9.0.0",
            "https://github.com/evil/MrAurevo/QrTools/releases/tag/v9.0.0",
            "https://github.com.evil.example/MrAurevo/QrTools/releases/tag/v9.0.0",
            "https://github.com@evil.example/MrAurevo/QrTools/releases/tag/v9.0.0",
            "http://github.com/MrAurevo/QrTools/releases/tag/v9.0.0",
            "https://github.com/MrAurevo/QrTools",
            "",
        ] {
            assert!(!allowed_release_url(bad), "{bad}");
        }
    }
}
