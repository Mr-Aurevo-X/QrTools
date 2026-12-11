// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mr-Aurevo-X
//! Batch ("Lot") helpers — port of `_parse_rows` / `_slugify` / file naming.

pub const MAX_ROWS: usize = 2000;

pub struct Row {
    pub payload: String,
    pub name: String,
}

/// Minimal `csv.reader` (comma, `"` quoting, doubled quotes) over one logical record.
fn parse_csv_record(
    lines: &mut std::iter::Peekable<std::slice::Iter<'_, &str>>,
) -> Option<Vec<String>> {
    let first = lines.next()?;
    if first.is_empty() {
        return Some(Vec::new());
    }
    let mut cells = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut line: String = (*first).to_string();
    loop {
        let mut chars = line.chars().peekable();
        while let Some(c) = chars.next() {
            if in_quotes {
                if c == '"' {
                    if chars.peek() == Some(&'"') {
                        cur.push('"');
                        chars.next();
                    } else {
                        in_quotes = false;
                    }
                } else {
                    cur.push(c);
                }
            } else if c == '"' && cur.is_empty() {
                in_quotes = true;
            } else if c == ',' {
                cells.push(std::mem::take(&mut cur));
            } else {
                cur.push(c);
            }
        }
        if in_quotes {
            if let Some(next) = lines.next() {
                cur.push('\n');
                line = (*next).to_string();
                continue;
            }
        }
        break;
    }
    cells.push(cur);
    Some(cells)
}

pub fn parse_rows(text: &str, csv_mode: bool) -> Vec<Row> {
    let raw = text.replace("\r\n", "\n").replace('\r', "\n");
    let lines: Vec<&str> = raw.split('\n').collect();
    let mut rows = Vec::new();
    if csv_mode {
        let mut it = lines.iter().peekable();
        while let Some(cells) = parse_csv_record(&mut it) {
            let Some(first) = cells.first() else { continue };
            let payload = first.trim().to_string();
            if payload.is_empty() {
                continue;
            }
            let name = cells
                .get(1)
                .map(|s| s.trim().to_string())
                .unwrap_or_default();
            rows.push(Row { payload, name });
        }
    } else {
        for ln in lines {
            let payload = ln.trim();
            if !payload.is_empty() {
                rows.push(Row {
                    payload: payload.to_string(),
                    name: String::new(),
                });
            }
        }
    }
    rows.truncate(MAX_ROWS);
    rows
}

/// `_slugify`: drop http(s)://, `[^A-Za-z0-9._-]+` → `-`, strip `-_.`, max 48 chars.
pub fn slugify(value: &str, fallback: &str) -> String {
    let text = value.trim().replace("https://", "").replace("http://", "");
    let mut out = String::new();
    let mut in_bad = false;
    for c in text.chars() {
        if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') {
            out.push(c);
            in_bad = false;
        } else if !in_bad {
            out.push('-');
            in_bad = true;
        }
    }
    let out: String = out
        .trim_matches(|c| matches!(c, '-' | '_' | '.'))
        .chars()
        .take(48)
        .collect();
    if out.is_empty() {
        fallback.to_string()
    } else {
        out
    }
}

/// Decode an imported list: UTF-8 (with/without BOM), else Windows-1252.
pub fn decode_text(data: &[u8]) -> String {
    let body = data.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(data);
    if let Ok(s) = std::str::from_utf8(body) {
        return s.to_string();
    }
    const CP1252: [u16; 32] = [
        0x20AC, 0x81, 0x201A, 0x0192, 0x201E, 0x2026, 0x2020, 0x2021, 0x02C6, 0x2030, 0x0160,
        0x2039, 0x0152, 0x8D, 0x017D, 0x8F, 0x90, 0x2018, 0x2019, 0x201C, 0x201D, 0x2022, 0x2013,
        0x2014, 0x02DC, 0x2122, 0x0161, 0x203A, 0x0153, 0x9D, 0x017E, 0x0178,
    ];
    data.iter()
        .map(|&b| match b {
            0x80..=0x9F => char::from_u32(CP1252[(b - 0x80) as usize] as u32).unwrap_or('\u{FFFD}'),
            _ => b as char,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_and_slugs() {
        let r = parse_rows("a\n\n  b  \r\nc", false);
        assert_eq!(r.len(), 3);
        let r = parse_rows("\"https://x.y/a,b\",Mon nom\nplain\n,skip", true);
        assert_eq!(r.len(), 2);
        assert_eq!(r[0].payload, "https://x.y/a,b");
        assert_eq!(r[0].name, "Mon nom");
        assert_eq!(
            slugify("https://exemple.com/a b?c=1", "qr"),
            "exemple.com-a-b-c-1"
        );
        assert_eq!(slugify("***", "qr-001"), "qr-001");
        assert_eq!(decode_text(&[0x63, 0x61, 0x66, 0xE9]), "café");
    }
}
