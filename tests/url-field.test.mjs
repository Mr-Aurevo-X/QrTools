// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mr-Aurevo-X
// The address field starts empty, and an empty field shows no error and no code.
// Run: npm test

import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { runInNewContext } from "node:vm";

const source = readFileSync(new URL("../ui/app.js", import.meta.url), "utf8");
const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

// Just enough of a page for ui/app.js to run.
function element() {
  const el = {
    children: [], listeners: {}, value: "", textContent: "", placeholder: "", hidden: false,
    classList: { toggle() {} },
    style: { setProperty() {} },
    setAttribute() {}, getAttribute: () => null,
    addEventListener(type, fn) { el.listeners[type] = fn; },
    appendChild(child) { el.children.push(child); return child; },
    querySelector: () => element(), querySelectorAll: () => [],
    set innerHTML(_) { el.children = []; },
  };
  return el;
}

async function openApp() {
  const byId = new Map();
  const $ = (id) => byId.get(id) || byId.set(id, element()).get(id);
  // Answers like the host: an empty address is refused.
  const api = {
    async generate(mode, fields) {
      if (mode === "url" && !fields.url.trim()) return { ok: false, error: "Empty payload" };
      return { ok: true, payload: "x", dataUrl: "data:image/png;base64,AA==" };
    },
  };
  runInNewContext(source, {
    window: { pywebview: { api }, addEventListener() {} },
    document: { getElementById: $, createElement: element, querySelector: () => null, querySelectorAll: () => [], documentElement: element() },
    navigator: {},
    setTimeout,
    clearTimeout,
  });
  await sleep(20);
  return $;
}

test("the address field starts empty, with a greyed example", async () => {
  const $ = await openApp();
  $("modeTabs").children[1].listeners.click();
  const input = $("controls").children[0].children[0].children[1];
  assert.equal(input.value, "");
  assert.equal(input.placeholder, "example.com");
});

test("an empty address shows no error and no code, until the button is asked", async () => {
  const $ = await openApp();
  $("modeTabs").children[1].listeners.click();
  await sleep(300); // the live preview waits 220 ms
  assert.equal($("status").textContent, "Prêt");
  assert.equal($("qrPreview").hidden, true);
  assert.equal($("qrEmpty").hidden, false);
  assert.equal($("payloadOut").value, "");
  $("btnGenerate").listeners.click({ type: "click" });
  await sleep(20);
  assert.equal($("status").textContent, "Rien à encoder : remplis au moins un champ.");
});
