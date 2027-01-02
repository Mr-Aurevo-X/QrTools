// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mr-Aurevo-X
//! Batch ("Lot") helpers — port of `_parse_rows` / `_slugify` / file naming.

pub const MAX_ROWS: usize = 2000;

pub struct Row {
    pub payload: String,
    pub name: String,
}

/// A Wi-Fi network or a MeCard holds its own semicolons and ends with `;;`.
fn is_self_ended(text: &str) -> bool {
    ["WIFI:", "MECARD:"].iter().any(|scheme| {
        text.get(..scheme.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(scheme))
    })
}

/// Length of such a code at the start of `text`, up to its first `;;` that no `\` escapes.
fn self_ended_len(text: &str) -> Option<usize> {
    if !is_self_ended(text) {
        return None;
    }
    let bytes = text.as_bytes();
    let mut i = 0;
    while i + 1 < bytes.len() {
        match (bytes[i], bytes[i + 1]) {
            (b'\\', _) => i += 2,
            (b';', b';') => return Some(i + 2),
            _ => i += 1,
        }
    }
    None
}

/// Minimal `csv.reader` (`"` quoting, doubled quotes) over one logical record.
fn parse_csv_record(lines: &mut std::slice::Iter<'_, &str>, sep: char) -> Option<Vec<String>> {
    let first = lines.next()?;
    if first.is_empty() {
        return Some(Vec::new());
    }
    let mut cells = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut rest: &str = first;
    loop {
        while let Some(c) = rest.chars().next() {
            if !in_quotes && cur.trim().is_empty() {
                if let Some(len) = self_ended_len(rest) {
                    cur.push_str(&rest[..len]);
                    rest = &rest[len..];
                    continue;
                }
            }
            rest = &rest[c.len_utf8()..];
            if in_quotes {
                if c == '"' {
                    match rest.strip_prefix('"') {
                        Some(after) => {
                            cur.push('"');
                            rest = after;
                        }
                        None => in_quotes = false,
                    }
                } else {
                    cur.push(c);
                }
            } else if c == '"' && cur.is_empty() {
                in_quotes = true;
            } else if c == sep {
                cells.push(std::mem::take(&mut cur));
            } else {
                cur.push(c);
            }
        }
        if in_quotes {
            if let Some(next) = lines.next() {
                cur.push('\n');
                rest = next;
                continue;
            }
        }
        break;
    }
    cells.push(cur);
    Some(cells)
}

fn records(lines: &[&str], sep: char) -> Vec<Vec<String>> {
    let mut it = lines.iter();
    std::iter::from_fn(|| parse_csv_record(&mut it, sep)).collect()
}

/// Excel's hint on a first line, `sep=;`.
fn separator_line(line: &str) -> Option<char> {
    let line = line.trim_matches([' ', '"']);
    line.get(..4)
        .filter(|start| start.eq_ignore_ascii_case("sep="))?;
    let mut chars = line[4..].chars();
    match (chars.next(), chars.next()) {
        (Some(sep), None) => Some(sep),
        _ => None,
    }
}

/// The tab or the semicolon (French Excel) when it splits at least one line in two, and more
/// lines than the comma does; the comma otherwise. Quoted text never counts. With as many lines
/// for both, the one nearest the end of the line wins: it stands before the file name.
fn detect_separator(lines: &[&str]) -> char {
    // Indentation is not a column.
    let lines: Vec<&str> = lines
        .iter()
        .map(|l| l.trim_start())
        .filter(|l| !l.is_empty())
        .collect();
    let comma = records(&lines, ',');
    let by_comma = comma.iter().filter(|cells| cells.len() > 1).count();
    for sep in ['\t', ';'] {
        let found = records(&lines, sep);
        // A network typed without its `;;` says nothing about the separator.
        let telling = found.iter().filter(|cells| {
            let first = cells.first().map(|c| c.trim_end()).unwrap_or_default();
            !is_self_ended(first) || first.ends_with(";;")
        });
        let total = telling.clone().count();
        let split = telling.filter(|cells| cells.len() > 1).count();
        if split == 0 || split * 2 < total || split < by_comma {
            continue;
        }
        if split > by_comma {
            return sep;
        }
        let later = found
            .iter()
            .zip(&comma)
            .filter(|(a, b)| a.len() > 1 && b.len() > 1)
            .map(|(a, b)| a.last().map(String::len) < b.last().map(String::len));
        if later.clone().filter(|&l| l).count() * 2 >= later.count() {
            return sep;
        }
    }
    ','
}

pub fn parse_rows(text: &str, csv_mode: bool) -> Vec<Row> {
    let raw = text
        .trim_start_matches('\u{feff}')
        .replace("\r\n", "\n")
        .replace('\r', "\n");
    let mut lines: Vec<&str> = raw.split('\n').collect();
    let mut rows = Vec::new();
    if csv_mode {
        let sep = match lines.first().and_then(|l| separator_line(l)) {
            Some(sep) => {
                lines.remove(0);
                sep
            }
            None => detect_separator(&lines),
        };
        for cells in records(&lines, sep) {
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

    const WIFI: &str = "WIFI:T:WPA;S:nom;P:mdp;;";

    fn csv(text: &str) -> Vec<(String, String)> {
        let rows = parse_rows(text, true);
        rows.into_iter().map(|r| (r.payload, r.name)).collect()
    }

    fn pairs(expected: &[(&str, &str)]) -> Vec<(String, String)> {
        let own = |&(p, n): &(&str, &str)| (p.to_string(), n.to_string());
        expected.iter().map(own).collect()
    }

    #[test]
    fn a_french_excel_csv_is_split_at_semicolons() {
        // "CSV UTF-8": byte order mark and semicolons.
        let mut bom = vec![0xEF, 0xBB, 0xBF];
        bom.extend_from_slice("https://a.be/1;page-1\r\nhttps://a.be/2;Entrée\r\n".as_bytes());
        assert_eq!(
            csv(&decode_text(&bom)),
            pairs(&[("https://a.be/1", "page-1"), ("https://a.be/2", "Entrée")])
        );
        // Plain "CSV": Windows-1252.
        assert_eq!(
            csv(&decode_text(b"Caf\xE9;carte\r\n")),
            pairs(&[("Café", "carte")])
        );
        // Commas are part of the content; an empty name keeps its separator.
        assert_eq!(
            csv("Bonjour, à tous;accueil\nPrix 3,50;prix\nhttps://a.be;"),
            pairs(&[
                ("Bonjour, à tous", "accueil"),
                ("Prix 3,50", "prix"),
                ("https://a.be", "")
            ])
        );
        assert_eq!(
            csv("Oui, non;a\nUn, deux;b"),
            pairs(&[("Oui, non", "a"), ("Un, deux", "b")])
        );
        // Excel quotes a cell that holds the separator.
        assert_eq!(
            csv(&format!("\"{WIFI}\";salon\nhttps://a.be;site")),
            pairs(&[(WIFI, "salon"), ("https://a.be", "site")])
        );
    }

    #[test]
    fn the_separator_line_and_tabs_are_understood() {
        assert_eq!(
            csv("sep=;\r\nhttps://a.be;a"),
            pairs(&[("https://a.be", "a")])
        );
        assert_eq!(
            csv("sep=,\nx;y,z\nu;v,w"),
            pairs(&[("x;y", "z"), ("u;v", "w")])
        );
        // Cells copied from a spreadsheet arrive separated by tabs.
        assert_eq!(
            csv("https://a.be\ta\nhttps://b.be\tb"),
            pairs(&[("https://a.be", "a"), ("https://b.be", "b")])
        );
        // An indented one-column list is not a table.
        assert_eq!(csv("\tun\n\tdeux"), pairs(&[("un", ""), ("deux", "")]));
    }

    #[test]
    fn semicolons_that_belong_to_the_content_stay() {
        // One column.
        assert_eq!(csv(WIFI), pairs(&[(WIFI, "")]));
        assert_eq!(
            csv(&format!(
                "{WIFI}\nhttps://a.be/x;v=1\nhttps://b.be\nhttps://c.be"
            )),
            pairs(&[
                (WIFI, ""),
                ("https://a.be/x;v=1", ""),
                ("https://b.be", ""),
                ("https://c.be", "")
            ])
        );
        assert_eq!(
            csv("WIFI:T:WPA;S:nom;P:mdp"),
            pairs(&[("WIFI:T:WPA;S:nom;P:mdp", "")])
        );
        // Comma list.
        assert_eq!(
            csv(&format!("{WIFI},salon\nhttps://a.be,site")),
            pairs(&[(WIFI, "salon"), ("https://a.be", "site")])
        );
        assert_eq!(
            csv("geo:50.8,4.3;u=35,lieu"),
            pairs(&[("geo:50.8", "4.3;u=35")]),
            "a bare comma still separates, as before"
        );
        // A network typed without quotes keeps its own semicolons in a semicolon list too.
        assert_eq!(
            csv(&format!("{WIFI};salon\nhttps://a.be;site\n{WIFI}")),
            pairs(&[(WIFI, "salon"), ("https://a.be", "site"), (WIFI, "")])
        );
        let escaped = "WIFI:T:WPA;S:a,b;P:c\\;;;";
        assert_eq!(csv(escaped), pairs(&[(escaped, "")]));
        // Outside CSV mode a line is the content, whatever it holds.
        let rows = parse_rows("\u{feff}a;b,c\td", false);
        assert_eq!(rows[0].payload, "a;b,c\td");
    }
}
