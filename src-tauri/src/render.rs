// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mr-Aurevo-X
//! QR → PNG rendering (black on white, square, `size` px, `border` quiet modules).

use base64::Engine;
use image::{GrayImage, ImageFormat, Luma};
use qrcode::{Color, EcLevel, QrCode, Version};
use std::io::Cursor;

pub struct Rendered {
    pub png: Vec<u8>,
    pub ecc: &'static str,
    pub version: i16,
}

pub fn ecc_key(ecc: &str) -> (&'static str, EcLevel) {
    match ecc.trim().to_uppercase().as_str() {
        "L" => ("L", EcLevel::L),
        "Q" => ("Q", EcLevel::Q),
        "H" => ("H", EcLevel::H),
        _ => ("M", EcLevel::M),
    }
}

/// Render `payload`; `size`/`border` must already be clamped by the caller.
pub fn render_png(payload: &str, ecc: &str, size: u32, border: u32) -> Result<Rendered, String> {
    let (key, level) = ecc_key(ecc);
    let code = QrCode::with_error_correction_level(payload.as_bytes(), level)
        .map_err(|e| format!("QR: {e}"))?;
    let width = code.width() as u32;
    let colors = code.to_colors();
    let total = width + 2 * border;
    // Nearest-neighbour scale of the module grid (incl. quiet zone) to size×size:
    // every module stays a crisp square, never a blurred dot, so cheap phone
    // cameras still read the code from a printout.
    let img = GrayImage::from_fn(size, size, |px, py| {
        let mx = (px as u64 * total as u64 / size as u64) as u32;
        let my = (py as u64 * total as u64 / size as u64) as u32;
        let dark = mx >= border
            && my >= border
            && mx < border + width
            && my < border + width
            && colors[((my - border) * width + (mx - border)) as usize] == Color::Dark;
        Luma([if dark { 0 } else { 255 }])
    });
    let mut buf = Cursor::new(Vec::new());
    img.write_to(&mut buf, ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    let version = match code.version() {
        Version::Normal(v) | Version::Micro(v) => v,
    };
    Ok(Rendered {
        png: buf.into_inner(),
        ecc: key,
        version,
    })
}

pub fn data_url(png: &[u8]) -> (String, String) {
    let b64 = base64::engine::general_purpose::STANDARD.encode(png);
    let url = format!("data:image/png;base64,{b64}");
    (b64, url)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decode(png: &[u8]) -> String {
        let img = image::load_from_memory(png).unwrap().to_luma8();
        let mut prep = rqrr::PreparedImage::prepare(img);
        let grids = prep.detect_grids();
        assert_eq!(grids.len(), 1, "one QR expected");
        grids[0].decode().unwrap().1
    }

    #[test]
    fn rendered_png_scans_back() {
        let wifi = r"WIFI:T:WPA;S:Box\;1;P:secret;H:false;;";
        let long = "https://exemple.com/".to_string() + &"abcdefghij".repeat(30);
        for (payload, ecc, size, border) in [
            ("Bonjour é ✓", "M", 512, 2),
            (wifi, "H", 256, 1),
            (long.as_str(), "L", 1024, 8),
            ("x", "Q", 128, 16),
        ] {
            let r = render_png(payload, ecc, size, border).unwrap();
            let img = image::load_from_memory(&r.png).unwrap();
            assert_eq!((img.width(), img.height()), (size, size));
            assert_eq!(decode(&r.png), payload);
        }
    }
}
