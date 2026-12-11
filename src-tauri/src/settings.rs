// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mr-Aurevo-X
//! Shared suite settings (%LOCALAPPDATA%\Mr-Aurevo-X\user-settings.json) + legacy QrTools-settings.json.

use serde_json::{Map, Value};
use std::path::PathBuf;

pub const DEFAULT_ACCENT: &str = "#e03545";
pub const RELEASE_REPO: &str = "Mr-Aurevo-X/QrTools";
/// Origin of this build, shown in the About box. Forks should change it (TRADEMARK.md).
pub const BUILD_ORIGIN: &str = "mr-aurevo-x/qrtools";

pub fn suite_root() -> PathBuf {
    let local = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let home = std::env::var_os("USERPROFILE")
                .map(PathBuf::from)
                .unwrap_or_default();
            home.join("AppData").join("Local")
        });
    local.join("Mr-Aurevo-X")
}

pub fn user_settings_path() -> PathBuf {
    suite_root().join("user-settings.json")
}

pub fn app_settings_path() -> PathBuf {
    suite_root().join("QrTools-settings.json")
}

fn read_json(path: &PathBuf) -> Map<String, Value> {
    let Ok(bytes) = std::fs::read(path) else {
        return Map::new();
    };
    let body = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(&bytes);
    match serde_json::from_slice::<Value>(body) {
        Ok(Value::Object(m)) => m,
        _ => Map::new(),
    }
}

fn merge_json(path: &PathBuf, patch: Map<String, Value>) -> Map<String, Value> {
    let mut cur = read_json(path);
    cur.extend(patch);
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(text) = serde_json::to_string_pretty(&Value::Object(cur.clone())) {
        let _ = std::fs::write(path, text + "\n");
    }
    cur
}

pub fn read_user() -> Map<String, Value> {
    read_json(&user_settings_path())
}

pub fn merge_user(patch: Map<String, Value>) -> Map<String, Value> {
    merge_json(&user_settings_path(), patch)
}

pub fn read_app() -> Map<String, Value> {
    read_json(&app_settings_path())
}

pub fn merge_app(patch: Map<String, Value>) -> Map<String, Value> {
    merge_json(&app_settings_path(), patch)
}

fn str_key(m: &Map<String, Value>, k: &str) -> String {
    m.get(k)
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string()
}

fn valid_accent(s: &str) -> bool {
    s.starts_with('#') && (s.len() == 4 || s.len() == 7)
}

pub fn accent() -> String {
    let env = std::env::var("MRAUREVOX_ACCENT").unwrap_or_default();
    let env = env.trim();
    if valid_accent(env) {
        return env.to_string();
    }
    let a = str_key(&read_user(), "accent");
    if valid_accent(&a) {
        a
    } else {
        DEFAULT_ACCENT.to_string()
    }
}

pub fn language() -> String {
    let env = std::env::var("MRAUREVOX_LANG")
        .unwrap_or_default()
        .trim()
        .to_lowercase();
    if env == "fr" || env == "en" {
        return env;
    }
    let l = str_key(&read_user(), "language").to_lowercase();
    if l == "fr" || l == "en" {
        l
    } else {
        "fr".into()
    }
}

pub fn theme() -> String {
    let t = str_key(&read_user(), "theme").to_lowercase();
    if t == "dark" || t == "light" {
        t
    } else {
        "dark".into()
    }
}

fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64() != Some(0.0),
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
    }
}

/// Default true — opt-out via user-settings.checkGithubUpdates = false (legacy migration kept).
pub fn update_check_enabled() -> bool {
    match read_user().get("checkGithubUpdates") {
        Some(v) if !v.is_null() => truthy(v),
        _ => {
            if read_app().get("checkUpdates") == Some(&Value::Bool(false)) {
                let mut p = Map::new();
                p.insert("checkGithubUpdates".into(), Value::Bool(false));
                merge_user(p);
                false
            } else {
                true
            }
        }
    }
}

pub fn normalize_version(raw: &str) -> String {
    let s = raw.trim();
    let s = s.strip_prefix(['v', 'V']).unwrap_or(s);
    let end = s
        .char_indices()
        .take_while(|(_, c)| c.is_ascii_digit() || *c == '.')
        .map(|(i, c)| i + c.len_utf8())
        .last()
        .unwrap_or(0);
    let head = s[..end].trim_end_matches('.');
    if head.is_empty() || !head.starts_with(|c: char| c.is_ascii_digit()) {
        s.to_string()
    } else {
        head.to_string()
    }
}
