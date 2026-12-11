/**
 * Copyright (c) 2026 Mr-Aurevo-X. All rights reserved.
 * SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
 * Author: Mr-Aurevo-X | https://github.com/Mr-Aurevo-X
 */
/**
 * QrTools — Tauri bridge.
 * Recreates the former pywebview `window.pywebview.api` (same method names,
 * same positional arguments) on top of Tauri commands (src-tauri/src/lib.rs),
 * so the existing UI and the shared ui/vendor kit work unchanged.
 * Must load before any other script. Does nothing outside Tauri.
 */
(function () {
  "use strict";
  const core = window.__TAURI__ && window.__TAURI__.core;
  if (!core || typeof core.invoke !== "function") return;

  const call = (cmd, args) =>
    core.invoke(cmd, args || {}).catch((e) => ({ ok: false, error: String((e && e.message) || e) }));

  // Python truthiness for optional numeric args (None/0 → default on the Rust side).
  const num = (v) => {
    const n = parseInt(v, 10);
    return Number.isFinite(n) ? n : null;
  };

  function versionTuple(raw) {
    const s = String(raw || "").trim().replace(/^v/i, "");
    const m = s.match(/^(\d+(?:\.\d+)*)/);
    const parts = (m ? m[1] : s).split(".").map((p) => parseInt(p, 10) || 0);
    while (parts.length < 3) parts.push(0);
    return parts;
  }
  function normalizeVersion(raw) {
    const s = String(raw || "").trim().replace(/^v/i, "");
    const m = s.match(/^(\d+(?:\.\d+)*)/);
    return m ? m[1] : s;
  }
  function isNewer(remote, local) {
    const a = versionTuple(remote);
    const b = versionTuple(local);
    for (let i = 0; i < Math.max(a.length, b.length); i++) {
      const x = a[i] || 0;
      const y = b[i] || 0;
      if (x !== y) return x > y;
    }
    return false;
  }

  /** Port of updater.check_for_update — GitHub "latest release" via fetch (CSP allows api.github.com). */
  async function checkForUpdate() {
    const st = await call("get_update_state");
    const repo = (st && st.repo) || "Mr-Aurevo-X/QrTools";
    const local = (st && st.local) || "0.0.0";
    const meta = {
      autoUpdate: !!(st && st.autoUpdate),
      checkUpdates: !!(st && st.enabled),
      checkGithubUpdates: !!(st && st.enabled),
      mode: "installer",
      gitClone: false,
      repo,
    };
    if (!st || !st.enabled) {
      return {
        ok: true, updateAvailable: false, local, remote: null, error: null, reason: "check_disabled",
        ...meta, autoUpdate: false, htmlUrl: `https://github.com/${repo}/releases/latest`,
      };
    }
    let release;
    try {
      const res = await fetch(`https://api.github.com/repos/${repo}/releases/latest`, {
        headers: { Accept: "application/vnd.github+json" },
        cache: "no-store",
      });
      if (res.status === 404) {
        return { ok: true, updateAvailable: false, local, remote: null, error: null, reason: "no_releases", ...meta };
      }
      if (!res.ok) {
        return { ok: false, updateAvailable: false, local, remote: null, error: `HTTP ${res.status}`, ...meta };
      }
      release = await res.json();
    } catch (e) {
      return { ok: false, updateAvailable: false, local, remote: null, error: String((e && e.message) || e), ...meta };
    }
    const tag = String(release.tag_name || release.name || "").trim();
    const remote = normalizeVersion(tag);
    const assets = Array.isArray(release.assets) ? release.assets : [];
    const asset =
      assets.find((a) => /-setup\.exe$/i.test(String(a && a.name))) ||
      assets.find((a) => /^qrtools\.exe$/i.test(String(a && a.name))) ||
      assets.find((a) => /\.zip$/i.test(String(a && a.name))) ||
      null;
    const newer = !!(remote && isNewer(remote, local));
    let available = !!(newer && asset);
    if (st.skipVersion && normalizeVersion(st.skipVersion) === remote) available = false;
    return {
      ok: true,
      updateAvailable: available,
      local,
      remote: remote || null,
      tag: tag || null,
      name: release.name,
      body: String(release.body || "").slice(0, 2000),
      htmlUrl: release.html_url,
      assetName: asset ? asset.name : null,
      assetUrl: asset ? asset.browser_download_url : null,
      assetApiUrl: asset ? asset.url : null,
      zipballUrl: release.zipball_url || null,
      error: asset || !newer ? null : "no_asset",
      ...meta,
    };
  }

  const api = {
    // single QR
    build_payload: (mode, fields) => call("build_payload", { mode, fields }),
    generate: (mode, fields, ecc, size, border, payload) =>
      call("generate", { mode, fields, ecc, size: num(size), border: num(border), payload: payload == null ? null : String(payload) }),
    save_png: (suggestedName) => call("save_png", { suggestedName }),
    copy_image: () => call("copy_image"),
    print_image: () => call("print_image"),
    copy_payload: (text) => call("copy_payload", { text: text == null ? null : String(text) }),
    copy_text: (text) => call("copy_text", { text: text == null ? "" : String(text) }),

    // batch
    import_file: () => call("import_file"),
    preview: (text, ecc, size, border, csvMode) =>
      call("preview", { text: String(text || ""), ecc, size: num(size), border: num(border), csvMode: !!csvMode }),
    generate_batch: (text, ecc, size, border, csvMode, makeZip) =>
      call("generate_batch", {
        text: String(text || ""), ecc, size: num(size), border: num(border), csvMode: !!csvMode, makeZip: !!makeZip,
      }),
    reveal: (path) => call("reveal", { path: String(path || "") }),

    // support
    list_crypto_donations: () => call("list_crypto_donations"),
    copy_crypto_address: (assetId) => call("copy_crypto_address", { assetId: String(assetId || "") }),
    open_support_url: (kind) => call("open_support_url", { kind: String(kind || "") }),

    // suite settings / about / updates
    get_suite_accent: () => call("get_suite_accent"),
    get_suite_language: () => call("get_suite_language"),
    get_suite_theme: () => call("get_suite_theme"),
    get_suite_settings: () => call("get_suite_settings"),
    set_suite_language: (lang) => call("set_suite_language", { lang: String(lang || "fr") }),
    get_version: () => call("get_version"),
    set_update_check_pref: (enabled) => call("set_check_updates", { enabled: enabled !== false }),
    set_check_updates: (enabled) => call("set_check_updates", { enabled: enabled !== false }),
    get_update_prefs: () => call("get_update_prefs"),
    check_for_update: checkForUpdate,
    apply_update: () => call("apply_update"),
    dismiss_update: (version) => call("dismiss_update", { version: version == null ? null : String(version) }),
    set_auto_update: (enabled) => call("set_auto_update", { enabled: !!enabled }),
    open_release_page: (url) => call("open_release_page", { url: String(url || "") }),
    get_about_local_paths: () => call("get_about_local_paths"),

    // frameless window chrome (hub-chrome.js)
    window_minimize: () => call("window_minimize"),
    window_toggle_maximize: () => call("window_toggle_maximize"),
    window_close: () => call("window_close"),
    window_start_drag: () => call("window_start_drag"),
    window_start_resize: (edge) => call("window_start_resize", { edge: String(edge || "right") }),
    // No pointer-driven SetWindowPos loop: report "unsupported" so hub-chrome.js
    // falls back to window_start_resize (native OS resize drag).
    get_window_bounds: () => Promise.resolve({ ok: false, error: "unsupported" }),
    set_window_bounds: () => Promise.resolve({ ok: false, error: "unsupported" }),
  };

  window.pywebview = window.pywebview || {};
  window.pywebview.api = api;
  window.__QRTOOLS_HOST__ = "tauri";

  const ready = () => window.dispatchEvent(new Event("pywebviewready"));
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", ready, { once: true });
  else setTimeout(ready, 0);
})();
