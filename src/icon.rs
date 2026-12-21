use tao::window::Icon;

/// Renders a smooth anti-aliased Chrome-inspired 4-color circular icon into RGBA bytes.
pub fn render_icon_rgba(size: u32) -> Vec<u8> {
    let mut rgba = vec![0u8; (size * size * 4) as usize];
    let s = size as f64;
    let cx = s * 0.5;
    let cy = s * 0.5;
    let outer_r = s * 0.46;
    let white_r = s * 0.235;
    let blue_r = s * 0.185;

    // 4x4 supersampling for silky-smooth edges
    const SUB: usize = 4;
    let inv_sub = 1.0 / (SUB as f64);
    let total_samples = (SUB * SUB) as f64;

    for y in 0..size {
        for x in 0..size {
            let mut r_acc = 0.0_f64;
            let mut g_acc = 0.0_f64;
            let mut b_acc = 0.0_f64;
            let mut a_acc = 0.0_f64;

            for sy in 0..SUB {
                for sx in 0..SUB {
                    let px = (x as f64) + (sx as f64 + 0.5) * inv_sub - cx;
                    let py = (y as f64) + (sy as f64 + 0.5) * inv_sub - cy;
                    let dist = (px * px + py * py).sqrt();

                    if dist > outer_r {
                        continue;
                    }

                    let (cr, cg, cb) = if dist <= blue_r {
                        // Google Blue center
                        (66.0, 133.0, 244.0)
                    } else if dist <= white_r {
                        // Crisp white ring
                        (255.0, 255.0, 255.0)
                    } else {
                        // 3 classic Chrome outer segments (Red top, Yellow right, Green bottom-left)
                        let angle = py.atan2(px).to_degrees(); // -180..180, 0 = right, -90 = top
                        // Tangent-like Chrome split angles: -150, -30, +90
                        if angle >= -150.0 && angle < -30.0 {
                            (234.0, 67.0, 53.0) // Red #EA4335
                        } else if angle >= -30.0 && angle < 90.0 {
                            (251.0, 188.0, 5.0) // Yellow #FBBC05
                        } else {
                            (52.0, 168.0, 83.0) // Green #34A853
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

pub fn create_window_icon() -> Option<Icon> {
    let size = 64;
    let rgba = render_icon_rgba(size);
    Icon::from_rgba(rgba, size, size).ok()
}
