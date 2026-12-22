// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mr-Aurevo-X
// What the scripts hide must not stay on screen: a refused QR code was still scannable.
// Run: npm test

import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const ui = (name) => readFileSync(new URL(`../ui/${name}`, import.meta.url), "utf8");

test("the hidden attribute wins over the display of any other rule", () => {
  assert.match(ui("styles.css"), /^\[hidden\]\s*\{\s*display:\s*none\s*!important;/m);
  assert.match(ui("index.html"), /<link[^>]+href="(\.\/)?styles\.css/);
  assert.match(ui("index.html"), /<img id="qrPreview"[^>]*\shidden/);
});
