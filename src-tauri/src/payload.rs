// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mr-Aurevo-X
//! Payload builders — port of host/host.py `build_payload` (same output strings).

use serde_json::{json, Map, Value};

/// Python-like `str(value or "")`: falsy values become "".
fn as_text(v: Option<&Value>) -> Option<String> {
    match v? {
        Value::Null => None,
        Value::Bool(false) => None,
        Value::Bool(true) => Some("True".into()),
        Value::String(s) if s.is_empty() => None,
        Value::String(s) => Some(s.clone()),
        Value::Number(n) if n.as_f64() == Some(0.0) => None,
        Value::Number(n) => Some(n.to_string()),
        Value::Array(a) if a.is_empty() => None,
        Value::Object(o) if o.is_empty() => None,
        other => Some(other.to_string()),
    }
}

/// `str(f.get(a) or f.get(b) or ... or "")`
fn field(f: &Map<String, Value>, keys: &[&str]) -> String {
    keys.iter()
        .find_map(|k| as_text(f.get(*k)))
        .unwrap_or_default()
}

fn truthy(f: &Map<String, Value>, key: &str) -> bool {
    as_text(f.get(key)).is_some()
}

fn wifi_escape(v: &str) -> String {
    v.replace('\\', "\\\\")
        .replace(';', "\\;")
        .replace(',', "\\,")
        .replace(':', "\\:")
        .replace('"', "\\\"")
}

fn escape_text(v: &str) -> String {
    v.replace("\r\n", "\n")
        .replace('\r', "\n")
        .replace('\\', "\\\\")
        .replace(';', "\\;")
        .replace(',', "\\,")
        .replace('\n', "\\n")
}

/// A coordinate as geo: URIs want it, plain digits with a dot: "+48,5" and ".5" are read, then rewritten.
fn coordinate(typed: &str, max: f64) -> Option<String> {
    let n: f64 = typed.trim().replace(',', ".").parse().ok()?;
    // `+ 0.0` turns -0 into 0; Display never writes an exponent.
    (n.abs() <= max).then(|| (n + 0.0).to_string())
}

pub fn normalize_url(raw: &str) -> String {
    let text = raw.trim();
    if text.is_empty() {
        return String::new();
    }
    // ^[a-z][a-z0-9+.-]*:  (case-insensitive)
    let mut chars = text.chars();
    let has_scheme = match chars.next() {
        Some(c) if c.is_ascii_alphabetic() => {
            let mut ok = false;
            for c in chars {
                if c == ':' {
                    ok = true;
                    break;
                }
                if !(c.is_ascii_alphanumeric() || c == '+' || c == '.' || c == '-') {
                    break;
                }
            }
            ok
        }
        _ => false,
    };
    if has_scheme {
        text.to_string()
    } else {
        format!("https://{text}")
    }
}

/// `urllib.parse.quote(s, safe="")`
pub fn quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 3);
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'-' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn digits_plus(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_ascii_digit() || *c == '+')
        .collect()
}

fn digits_only(s: &str) -> String {
    s.chars().filter(|c| c.is_ascii_digit()).collect()
}

fn is_date_only(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b.iter()
            .enumerate()
            .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
}

/// Parse `YYYY-MM-DD[T ]HH:MM[:SS[.fff]][Z|±HH:MM]` like `datetime.fromisoformat`.
/// Returns (date+time digits, has_z) or None.
fn parse_iso_local(text: &str) -> Option<(String, bool)> {
    let b = text.as_bytes();
    if b.len() < 16 || !is_date_only(&text[..10]) || !(b[10] == b'T' || b[10] == b' ') {
        return None;
    }
    let (body, z) = match text.strip_suffix('Z') {
        Some(rest) => (rest, true),
        None => (text, false),
    };
    let time = &body[11..];
    // Drop a trailing ±HH:MM offset (strftime ignores it).
    let time = match time.rfind(['+', '-']) {
        Some(i) if i >= 5 => &time[..i],
        _ => time,
    };
    let time = time.split('.').next().unwrap_or("");
    let parts: Vec<&str> = time.split(':').collect();
    if !(2..=3).contains(&parts.len()) {
        return None;
    }
    let mut hms = String::new();
    for (i, p) in parts.iter().enumerate() {
        if p.len() != 2 || !p.bytes().all(|c| c.is_ascii_digit()) {
            return None;
        }
        let v: u32 = p.parse().ok()?;
        let max = if i == 0 { 23 } else { 59 };
        if v > max {
            return None;
        }
        hms.push_str(p);
    }
    if parts.len() == 2 {
        hms.push_str("00");
    }
    Some((format!("{}T{}", text[..10].replace('-', ""), hms), z))
}

fn format_ics_dt(value: &str, all_day: bool) -> String {
    let text = value.trim();
    if text.is_empty() {
        return String::new();
    }
    if all_day || is_date_only(text) {
        return text.chars().take(10).collect::<String>().replace('-', "");
    }
    match parse_iso_local(text) {
        Some((dt, true)) => format!("{dt}Z"),
        Some((dt, false)) => dt,
        None => text
            .to_uppercase()
            .chars()
            .filter(|c| c.is_ascii_digit() || *c == 'T' || *c == 'Z')
            .collect(),
    }
}

pub fn build_payload(mode: &str, fields: &Value) -> Value {
    let mode = {
        let m = mode.trim().to_lowercase();
        if m.is_empty() {
            "text".to_string()
        } else {
            m
        }
    };
    let empty = Map::new();
    let f = fields.as_object().unwrap_or(&empty);

    let payload: String = match mode.as_str() {
        "text" => field(f, &["text"]),
        "url" => normalize_url(&field(f, &["url"])),
        "wifi" => {
            let ssid = wifi_escape(&field(f, &["ssid"]));
            let password = wifi_escape(&field(f, &["password"]));
            let mut auth = field(f, &["auth"]);
            if auth.is_empty() {
                auth = "WPA".into();
            }
            let mut auth = auth.trim().to_uppercase();
            if !matches!(auth.as_str(), "WPA" | "WEP" | "NOPASS") {
                auth = "WPA".into();
            }
            let hidden = if truthy(f, "hidden") { "true" } else { "false" };
            let mut p = format!("WIFI:T:{auth};S:{ssid};");
            if auth != "NOPASS" {
                p.push_str(&format!("P:{password};"));
            }
            p.push_str(&format!("H:{hidden};;"));
            p
        }
        "password" | "secret" => field(f, &["password", "text"]),
        "vcard" => {
            let fname = field(f, &["fullName", "name"]).trim().to_string();
            let org = field(f, &["org"]).trim().to_string();
            let title = field(f, &["title"]).trim().to_string();
            let tel = field(f, &["tel"]).trim().to_string();
            let email = field(f, &["email"]).trim().to_string();
            let url = if truthy(f, "url") {
                normalize_url(field(f, &["url"]).trim())
            } else {
                String::new()
            };
            let note = field(f, &["note"]).trim().to_string();
            let mut lines = vec!["BEGIN:VCARD".to_string(), "VERSION:3.0".to_string()];
            if !fname.is_empty() {
                lines.push(format!("FN:{}", escape_text(&fname)));
                let first_ws = fname.find(char::is_whitespace);
                match first_ws {
                    None => lines.push(format!("N:{};;;;", escape_text(&fname))),
                    Some(i) => {
                        let first = &fname[..i];
                        let rest = fname[i..].trim_start();
                        lines.push(format!("N:{};{};;;", escape_text(rest), escape_text(first)));
                    }
                }
            }
            if !org.is_empty() {
                lines.push(format!("ORG:{}", escape_text(&org)));
            }
            if !title.is_empty() {
                lines.push(format!("TITLE:{}", escape_text(&title)));
            }
            if !tel.is_empty() {
                lines.push(format!("TEL;TYPE=CELL:{}", escape_text(&tel)));
            }
            if !email.is_empty() {
                lines.push(format!("EMAIL;TYPE=INTERNET:{}", escape_text(&email)));
            }
            if !url.is_empty() {
                lines.push(format!("URL:{}", escape_text(&url)));
            }
            if !note.is_empty() {
                lines.push(format!("NOTE:{}", escape_text(&note)));
            }
            lines.push("END:VCARD".into());
            lines.join("\n")
        }
        "email" => {
            let to = field(f, &["to", "email"]).trim().to_string();
            let subject = field(f, &["subject"]);
            let body = field(f, &["body"]);
            let mut q = Vec::new();
            if !subject.is_empty() {
                q.push(format!("subject={}", quote(&subject)));
            }
            if !body.is_empty() {
                q.push(format!("body={}", quote(&body)));
            }
            let mut p = format!("mailto:{to}");
            if !q.is_empty() {
                p.push('?');
                p.push_str(&q.join("&"));
            }
            p
        }
        "tel" => format!("tel:{}", digits_plus(&field(f, &["tel", "number"]))),
        "sms" => {
            let number = digits_plus(&field(f, &["tel", "number"]));
            let body = field(f, &["body", "message"]);
            let mut p = format!("sms:{number}");
            if !body.is_empty() {
                p.push_str(&format!("?body={}", quote(&body)));
            }
            p
        }
        "geo" => {
            let lat = field(f, &["lat", "latitude"]);
            let lon = field(f, &["lon", "longitude"]);
            if lat.trim().is_empty() && lon.trim().is_empty() {
                return json!({"ok": false, "error": "Empty payload", "payload": "", "mode": mode});
            }
            let (Some(lat), Some(lon)) = (coordinate(&lat, 90.0), coordinate(&lon, 180.0)) else {
                return json!({"ok": false, "error": "Invalid coordinates", "mode": mode});
            };
            let label = field(f, &["label"]).trim().to_string();
            let mut p = format!("geo:{lat},{lon}");
            if !label.is_empty() {
                p.push_str(&format!("?q={}", quote(&label)));
            }
            p
        }
        "event" => {
            let mut summary = field(f, &["summary", "title"]);
            if summary.is_empty() {
                summary = "Event".into();
            }
            let summary = summary.trim().to_string();
            let location = field(f, &["location"]).trim().to_string();
            let description = field(f, &["description"]).trim().to_string();
            let all_day = truthy(f, "allDay");
            let dtstart = format_ics_dt(&field(f, &["start"]), all_day);
            let dtend = format_ics_dt(&field(f, &["end"]), all_day);
            let mut lines = vec![
                "BEGIN:VCALENDAR".to_string(),
                "VERSION:2.0".to_string(),
                "PRODID:-//Mr-Aurevo-X//QrTools//EN".to_string(),
                "BEGIN:VEVENT".to_string(),
                format!("SUMMARY:{}", escape_text(&summary)),
            ];
            for (key, dt) in [("DTSTART", &dtstart), ("DTEND", &dtend)] {
                if dt.is_empty() {
                    continue;
                }
                if all_day || dt.chars().count() == 8 {
                    lines.push(format!("{key};VALUE=DATE:{dt}"));
                } else {
                    lines.push(format!("{key}:{dt}"));
                }
            }
            if !location.is_empty() {
                lines.push(format!("LOCATION:{}", escape_text(&location)));
            }
            if !description.is_empty() {
                lines.push(format!("DESCRIPTION:{}", escape_text(&description)));
            }
            lines.push("END:VEVENT".into());
            lines.push("END:VCALENDAR".into());
            lines.join("\r\n")
        }
        "whatsapp" => {
            let number = digits_only(&field(f, &["tel", "number"]));
            let text = field(f, &["text", "message"]);
            let mut p = format!("https://wa.me/{number}");
            if !text.is_empty() {
                p.push_str(&format!("?text={}", quote(&text)));
            }
            p
        }
        "raw" | "custom" | "brut" => field(f, &["raw", "text", "payload"]),
        _ => return json!({"ok": false, "error": format!("Unknown mode: {mode}")}),
    };

    if payload.trim().is_empty() {
        return json!({"ok": false, "error": "Empty payload", "payload": "", "mode": mode});
    }
    json!({"ok": true, "payload": payload, "mode": mode})
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(mode: &str, f: Value) -> String {
        build_payload(mode, &f)["payload"]
            .as_str()
            .unwrap_or("")
            .to_string()
    }

    #[test]
    fn wifi() {
        assert_eq!(
            p(
                "wifi",
                json!({"ssid": "My;Net", "password": "p:w", "auth": "WPA", "hidden": true})
            ),
            "WIFI:T:WPA;S:My\\;Net;P:p\\:w;H:true;;"
        );
        assert_eq!(
            p("wifi", json!({"ssid": "a", "auth": "nopass"})),
            "WIFI:T:NOPASS;S:a;H:false;;"
        );
    }

    #[test]
    fn url_and_email() {
        assert_eq!(
            p("url", json!({"url": "example.com"})),
            "https://example.com"
        );
        assert_eq!(p("url", json!({"url": "mailto:x@y"})), "mailto:x@y");
        assert_eq!(
            p(
                "email",
                json!({"to": "a@b.c", "subject": "Salut é", "body": "a b"})
            ),
            "mailto:a@b.c?subject=Salut%20%C3%A9&body=a%20b"
        );
    }

    #[test]
    fn vcard_names() {
        let v = p(
            "vcard",
            json!({"fullName": "Jean Paul Dupont", "tel": "+32 1"}),
        );
        assert!(v.contains("N:Paul Dupont;Jean;;;"));
        assert!(v.contains("TEL;TYPE=CELL:+32 1"));
    }

    #[test]
    fn geo_accepts_decimal_comma_and_refuses_bad_coordinates() {
        assert_eq!(
            p("geo", json!({"lat": "48,85", "lon": "-2,35"})),
            "geo:48.85,-2.35"
        );
        for (lat, lon) in [
            ("91", "0"),
            ("0", "181"),
            ("abc", "2"),
            ("48.8", ""),
            ("", "2"),
        ] {
            let r = build_payload("geo", &json!({"lat": lat, "lon": lon}));
            assert_eq!(r["ok"], json!(false), "{lat} / {lon}");
            assert_eq!(r["error"], json!("Invalid coordinates"), "{lat} / {lon}");
        }
        assert_eq!(
            build_payload("geo", &json!({}))["error"],
            json!("Empty payload")
        );
    }

    #[test]
    fn geo_writes_plain_decimal_numbers() {
        for (typed, written) in [
            ("+48.8", "48.8"),
            (".5", "0.5"),
            ("5.", "5"),
            ("1e1", "10"),
            ("-0", "0"),
            (" 48,8566 ", "48.8566"),
            ("-0.0000001", "-0.0000001"),
        ] {
            assert_eq!(
                p("geo", json!({"lat": typed, "lon": "2"})),
                format!("geo:{written},2")
            );
        }
    }

    #[test]
    fn windows_line_breaks_leave_no_bare_carriage_return() {
        let v = p("event", json!({"summary": "s", "description": "a\r\nb\rc"}));
        assert!(v.contains("DESCRIPTION:a\\nb\\nc\r\n"), "{v:?}");
        let v = p("vcard", json!({"fullName": "A", "note": "a\r\nb"}));
        assert!(v.contains("NOTE:a\\nb\n"), "{v:?}");
    }

    #[test]
    fn ics_text_fields_are_escaped() {
        let v = p(
            "event",
            json!({"summary": "a,b;c\\d", "location": "Rue 1, Bxl; BE", "description": "x,y\nz"}),
        );
        assert!(v.contains("SUMMARY:a\\,b\\;c\\\\d\r\n"), "{v}");
        assert!(v.contains("LOCATION:Rue 1\\, Bxl\\; BE\r\n"), "{v}");
        assert!(v.contains("DESCRIPTION:x\\,y\\nz\r\n"), "{v}");
    }

    #[test]
    fn event_dates() {
        let v = p(
            "event",
            json!({"summary": "", "start": "2026-12-11T14:30", "end": "2026-12-11T15:00"}),
        );
        assert!(v.contains("SUMMARY:Event"));
        assert!(v.contains("DTSTART:20261211T143000"));
        let v = p(
            "event",
            json!({"start": "2026-12-11T14:30", "allDay": true}),
        );
        assert!(v.contains("DTSTART;VALUE=DATE:20261211"));
        assert!(v.contains("\r\n"));
    }

    #[test]
    fn misc() {
        assert_eq!(p("tel", json!({"tel": "+32 (0) 470"})), "tel:+320470");
        assert_eq!(
            p("whatsapp", json!({"tel": "+32 470", "text": "hi!"})),
            "https://wa.me/32470?text=hi%21"
        );
        assert_eq!(
            p("geo", json!({"lat": "50.8", "lon": "4.3", "label": "Bxl"})),
            "geo:50.8,4.3?q=Bxl"
        );
        assert_eq!(
            build_payload("text", &json!({"text": "  "}))["ok"],
            json!(false)
        );
        assert_eq!(build_payload("nope", &json!({}))["ok"], json!(false));
    }
}
