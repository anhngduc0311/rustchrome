#[cfg(target_os = "windows")]
fn render_icon_rgba(size: u32) -> Vec<u8> {
    let mut rgba = vec![0u8; (size * size * 4) as usize];
    let s = size as f64;
    let cx = s * 0.5;
    let cy = s * 0.5;
    let outer_r = s * 0.46;
    let white_r = s * 0.235;
    let blue_r = s * 0.185;
    const SUB: usize = 4;
    let inv_sub = 1.0 / (SUB as f64);
    let total_samples = (SUB * SUB) as f64;

    for y in 0..size {
        for x in 0..size {
            let (mut r_acc, mut g_acc, mut b_acc, mut a_acc) = (0.0_f64, 0.0_f64, 0.0_f64, 0.0_f64);
            for sy in 0..SUB {
                for sx in 0..SUB {
                    let px = (x as f64) + (sx as f64 + 0.5) * inv_sub - cx;
                    let py = (y as f64) + (sy as f64 + 0.5) * inv_sub - cy;
                    let dist = (px * px + py * py).sqrt();
                    if dist > outer_r {
                        continue;
                    }
                    let (cr, cg, cb) = if dist <= blue_r {
                        (66.0, 133.0, 244.0)
                    } else if dist <= white_r {
                        (255.0, 255.0, 255.0)
                    } else {
                        let angle = py.atan2(px).to_degrees();
                        if angle >= -150.0 && angle < -30.0 {
                            (234.0, 67.0, 53.0)
                        } else if angle >= -30.0 && angle < 90.0 {
                            (251.0, 188.0, 5.0)
                        } else {
                            (52.0, 168.0, 83.0)
                        }
                    };
                    r_acc += cr;
                    g_acc += cg;
                    b_acc += cb;
                    a_acc += 255.0;
                }
            }
            let idx = ((y * size + x) * 4) as usize;
            if a_acc > 0.0 {
                let coverage = a_acc / 255.0;
                rgba[idx] = (r_acc / coverage).round().clamp(0.0, 255.0) as u8;
                rgba[idx + 1] = (g_acc / coverage).round().clamp(0.0, 255.0) as u8;
                rgba[idx + 2] = (b_acc / coverage).round().clamp(0.0, 255.0) as u8;
                rgba[idx + 3] = (a_acc / total_samples).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    rgba
}

#[cfg(target_os = "windows")]
fn write_ico(path: &std::path::Path, sizes: &[u32]) {
    let mut images: Vec<(u32, Vec<u8>)> = Vec::new();
    for &sz in sizes {
        let rgba = render_icon_rgba(sz);
        // 32-bit BGRA bottom-up DIB + 1-bit AND mask
        let mask_row_bytes = ((sz + 31) / 32) * 4;
        let mask_size = (mask_row_bytes * sz) as usize;
        let pixel_bytes = (sz * sz * 4) as usize;
        let mut dib = Vec::with_capacity(40 + pixel_bytes + mask_size);

        // BITMAPINFOHEADER (40 bytes)
        dib.extend_from_slice(&40u32.to_le_bytes()); // biSize
        dib.extend_from_slice(&(sz as i32).to_le_bytes()); // biWidth
        dib.extend_from_slice(&((sz * 2) as i32).to_le_bytes()); // biHeight (color + mask)
        dib.extend_from_slice(&1u16.to_le_bytes()); // biPlanes
        dib.extend_from_slice(&32u16.to_le_bytes()); // biBitCount
        dib.extend_from_slice(&0u32.to_le_bytes()); // biCompression (BI_RGB)
        dib.extend_from_slice(&((pixel_bytes + mask_size) as u32).to_le_bytes()); // biSizeImage
        dib.extend_from_slice(&0i32.to_le_bytes());
        dib.extend_from_slice(&0i32.to_le_bytes());
        dib.extend_from_slice(&0u32.to_le_bytes());
        dib.extend_from_slice(&0u32.to_le_bytes());

        // Bottom-up BGRA pixels
        for y in (0..sz).rev() {
            for x in 0..sz {
                let idx = ((y * sz + x) * 4) as usize;
                dib.push(rgba[idx + 2]); // B
                dib.push(rgba[idx + 1]); // G
                dib.push(rgba[idx]); // R
                dib.push(rgba[idx + 3]); // A
            }
        }
        // AND mask (all zeros since alpha channel is used)
        dib.resize(dib.len() + mask_size, 0);
        images.push((sz, dib));
    }

    let count = images.len() as u16;
    let mut ico = Vec::new();
    // ICONDIR header
    ico.extend_from_slice(&0u16.to_le_bytes()); // reserved
    ico.extend_from_slice(&1u16.to_le_bytes()); // type = 1 (ICO)
    ico.extend_from_slice(&count.to_le_bytes());

    let mut offset = 6u32 + (count as u32) * 16;
    for (sz, dib) in &images {
        ico.push(if *sz >= 256 { 0 } else { *sz as u8 });
        ico.push(if *sz >= 256 { 0 } else { *sz as u8 });
        ico.push(0); // color count
        ico.push(0); // reserved
        ico.extend_from_slice(&1u16.to_le_bytes()); // planes
        ico.extend_from_slice(&32u16.to_le_bytes()); // bpp
        ico.extend_from_slice(&(dib.len() as u32).to_le_bytes());
        ico.extend_from_slice(&offset.to_le_bytes());
        offset += dib.len() as u32;
    }
    for (_, dib) in &images {
        ico.extend_from_slice(dib);
    }

    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(path, ico);
}

fn main() {
    #[cfg(target_os = "windows")]
    {
        println!("cargo:rustc-link-lib=advapi32");

        let out_dir = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
        let ico_path = out_dir.join("rustchrome.ico");
        write_ico(&ico_path, &[16, 32, 48, 64]);

        let mut res = winresource::WindowsResource::new();
        res.set_icon(ico_path.to_str().unwrap());
        res.set("ProductName", "RustChrome");
        res.set("FileDescription", "RustChrome Web Browser");
        let _ = res.compile();
    }
}
