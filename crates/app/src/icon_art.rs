// App icon artwork, shared by build.rs (the .ico embedded in the exe, used by the taskbar,
// Explorer and shortcuts) and the app (the live window icon, notifications, the phone's icon).
// Plain Rust, no dependencies: an off-white R with an amber leg on a near-black plate.
// The Android launcher icon (android/.../ic_launcher_foreground.xml) repeats the same shapes.

const PLATE: [f32; 3] = [20.0, 21.0, 24.0];
const EDGE: [f32; 3] = [52.0, 54.0, 60.0];
const INK: [f32; 3] = [236.0, 234.0, 228.0];
const AMBER: [f32; 3] = [232.0, 163.0, 61.0];

/// The mark's colour at a point on its 24-unit grid, if it covers it.
fn mark(x: f32, y: f32) -> Option<[f32; 3]> {
    // Leg: runs down and to the right from under the bowl.
    let slant = (y - 13.8) * 0.6;
    if (13.8..=20.0).contains(&y) && x >= 11.0 + slant && x <= 15.6 + slant {
        return Some(AMBER);
    }
    // Stem.
    if (5.2..=9.2).contains(&x) && (4.0..=20.0).contains(&y) {
        return Some(INK);
    }
    // Bowl: a bar with a half-round end, minus its counter.
    let bowl = |r: f32| (y - 8.4).abs() <= r && (x <= 14.2 || (x - 14.2).powi(2) + (y - 8.4).powi(2) <= r * r);
    (x > 9.2 && bowl(4.4) && !bowl(1.25)).then_some(INK)
}

/// RGBA pixels (row-major, top-down) of the icon at `n`×`n`.
#[allow(dead_code)]
pub fn icon_rgba(n: u32) -> Vec<u8> {
    const SS: u32 = 6; // supersampling per axis, for smooth edges at every size
    // The mark fills more of the plate at small sizes, where it has to carry the shape.
    let inset = if n <= 24 { 0.0 } else if n <= 48 { 0.06 } else { 0.11 };
    let edge = if n >= 40 { 0.012 } else { 0.0 };
    let in_plate = |x: f32, y: f32, m: f32| {
        let r = 0.2 - m;
        let dx = (m + r - x).max(x - (1.0 - m - r)).max(0.0);
        let dy = (m + r - y).max(y - (1.0 - m - r)).max(0.0);
        dx * dx + dy * dy <= r * r
    };
    let mut out = Vec::with_capacity((n * n * 4) as usize);
    for py in 0..n {
        for px in 0..n {
            let (mut cover, mut sum) = (0u32, [0f32; 3]);
            for s in 0..SS * SS {
                let x = (px as f32 + ((s % SS) as f32 + 0.5) / SS as f32) / n as f32;
                let y = (py as f32 + ((s / SS) as f32 + 0.5) / SS as f32) / n as f32;
                if !in_plate(x, y, 0.0) {
                    continue;
                }
                cover += 1;
                let grid = |v: f32| (v - inset) / (1.0 - 2.0 * inset) * 24.0;
                let c = mark(grid(x), grid(y)).unwrap_or(if in_plate(x, y, edge) { PLATE } else { EDGE });
                for i in 0..3 {
                    sum[i] += c[i];
                }
            }
            for v in sum {
                out.push(if cover > 0 { (v / cover as f32).round() as u8 } else { 0 });
            }
            out.push((cover * 255 / (SS * SS)) as u8);
        }
    }
    out
}

/// A Windows .ico holding the icon at the usual sizes (32-bit BMP entries).
#[allow(dead_code)]
pub fn ico_bytes(sizes: &[u32]) -> Vec<u8> {
    let mut images = Vec::new();
    for &n in sizes {
        let rgba = icon_rgba(n);
        let mut img = Vec::new();
        // BITMAPINFOHEADER; height is doubled to include the (empty) AND mask.
        img.extend_from_slice(&40u32.to_le_bytes());
        img.extend_from_slice(&(n as i32).to_le_bytes());
        img.extend_from_slice(&((2 * n) as i32).to_le_bytes());
        img.extend_from_slice(&1u16.to_le_bytes());
        img.extend_from_slice(&32u16.to_le_bytes());
        img.extend_from_slice(&[0u8; 24]);
        // Pixels bottom-up, BGRA.
        for y in (0..n).rev() {
            for x in 0..n {
                let i = ((y * n + x) * 4) as usize;
                img.extend_from_slice(&[rgba[i + 2], rgba[i + 1], rgba[i], rgba[i + 3]]);
            }
        }
        // AND mask: 1 bit per pixel, rows padded to 4 bytes, all zero (alpha does the work).
        let row = n.div_ceil(32) * 4;
        img.extend(std::iter::repeat_n(0u8, (row * n) as usize));
        images.push((n, img));
    }
    let mut out = Vec::new();
    out.extend_from_slice(&[0, 0, 1, 0]);
    out.extend_from_slice(&(images.len() as u16).to_le_bytes());
    let mut offset = 6 + 16 * images.len() as u32;
    for (n, img) in &images {
        let dim = if *n >= 256 { 0 } else { *n as u8 };
        out.extend_from_slice(&[dim, dim, 0, 0]);
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&32u16.to_le_bytes());
        out.extend_from_slice(&(img.len() as u32).to_le_bytes());
        out.extend_from_slice(&offset.to_le_bytes());
        offset += img.len() as u32;
    }
    for (_, img) in images {
        out.extend_from_slice(&img);
    }
    out
}
