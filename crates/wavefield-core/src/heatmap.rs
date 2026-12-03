//! Deterministic field magnitude (|Ez|) and dBm to RGBA8 thermal-RF LUT renderer.

/// Convert an electric field magnitude |Ez| in V/m to equivalent peak power density in dBm/m^2.
#[inline]
pub fn ez_to_dbm(ez_abs: f64) -> f64 {
    if !ez_abs.is_finite() {
        return -120.0;
    }
    // 120 * pi approx 376.73031346177 (wave impedance of free space)
    let s = (ez_abs * ez_abs) / 376.73031346177;
    let p_mw = s * 1000.0;
    if p_mw <= 1e-15 {
        -120.0
    } else {
        (10.0 * p_mw.log10()).clamp(-120.0, 30.0)
    }
}

/// Compute normalized RGB channels for a clamped scalar `t` in `[0.0, 1.0]`.
#[inline]
fn turbo_channels(t: f64) -> (f64, f64, f64) {
    let r = if t < 0.25 {
        0.0
    } else if t < 0.5 {
        (t - 0.25) * 4.0 * 0.2
    } else if t < 0.75 {
        (t - 0.5) * 4.0 * 0.8 + 0.2
    } else {
        1.0
    };

    let g = if t < 0.25 {
        t * 4.0 * 0.8
    } else if t < 0.75 {
        0.8 + (t - 0.25) * 2.0 * 0.2
    } else {
        (1.0 - (t - 0.75) * 4.0) * 1.0
    };

    let b = if t < 0.25 {
        0.6 + t * 4.0 * 0.4
    } else if t < 0.5 {
        (1.0 - (t - 0.25) * 4.0) * 1.0
    } else {
        0.0
    };

    (r, g, b)
}

/// Quantize a unit-interval scalar to an 8-bit color channel.
#[inline]
fn unit_byte(channel: f64) -> u8 {
    (channel.clamp(0.0, 1.0) * 255.0) as u8
}

/// Map a normalized scalar in [0.0, 1.0] to a 4-byte RGBA color using a thermal/turbo gradient.
#[inline]
pub fn turbo_colormap_rgba(val: f64) -> [u8; 4] {
    let t = val.clamp(0.0, 1.0);
    let (r, g, b) = turbo_channels(t);
    [unit_byte(r), unit_byte(g), unit_byte(b), 255]
}

/// Map dBm value in range `[min_dbm, max_dbm]` to RGBA8 color tuple.
#[inline]
pub fn colorize_dbm_rgba(dbm: f64, min_dbm: f64, max_dbm: f64) -> [u8; 4] {
    if max_dbm <= min_dbm {
        return [0, 0, 0, 255];
    }
    let norm = (dbm - min_dbm) / (max_dbm - min_dbm);
    turbo_colormap_rgba(norm)
}

/// Render 2D electric field buffer `ez` into packed RGBA8 byte buffer.
pub fn render_field_rgba(ez: &[f64], out_rgba: &mut [u8], min_dbm: f64, max_dbm: f64) {
    assert_eq!(
        out_rgba.len(),
        ez.len() * 4,
        "Output buffer size must equal ez.len() * 4"
    );
    for (i, &field_val) in ez.iter().enumerate() {
        let dbm = ez_to_dbm(field_val.abs());
        let rgba = colorize_dbm_rgba(dbm, min_dbm, max_dbm);
        let pixel_offset = i * 4;
        out_rgba[pixel_offset..pixel_offset + 4].copy_from_slice(&rgba);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ez_to_dbm_monotonic() {
        let dbm_low = ez_to_dbm(0.001);
        let dbm_mid = ez_to_dbm(1.0);
        let dbm_high = ez_to_dbm(10.0);
        assert!(dbm_low < dbm_mid);
        assert!(dbm_mid < dbm_high);
    }

    #[test]
    fn test_ez_to_dbm_nan_inf_returns_floor() {
        assert_eq!(ez_to_dbm(f64::NAN), -120.0);
        assert_eq!(ez_to_dbm(f64::INFINITY), -120.0);
        assert_eq!(ez_to_dbm(f64::NEG_INFINITY), -120.0);
    }

    #[test]
    fn test_render_field_rgba_dimensions() {
        let ez = vec![0.0, 0.5, 1.0, 2.0];
        let mut out = vec![0u8; 16];
        render_field_rgba(&ez, &mut out, -60.0, 0.0);
        assert_eq!(out[3], 255);
        assert_eq!(out[7], 255);
        assert_eq!(out[11], 255);
        assert_eq!(out[15], 255);
    }

    #[test]
    fn test_colorize_dbm_clamping_and_endpoints() {
        let below = colorize_dbm_rgba(-200.0, -100.0, 0.0);
        let at_min = colorize_dbm_rgba(-100.0, -100.0, 0.0);
        let at_max = colorize_dbm_rgba(0.0, -100.0, 0.0);
        let above = colorize_dbm_rgba(50.0, -100.0, 0.0);

        assert_eq!(below, at_min);
        assert_eq!(above, at_max);
        assert_ne!(at_min, at_max);
        assert_eq!(at_min[3], 255);
        assert_eq!(at_max[3], 255);
    }

    #[test]
    fn test_colorize_dbm_degenerate_range_is_safe() {
        let equal_range = colorize_dbm_rgba(-50.0, -50.0, -50.0);
        let inverted_range = colorize_dbm_rgba(-40.0, 0.0, -60.0);
        assert_eq!(equal_range[3], 255);
        assert_eq!(inverted_range[3], 255);
    }

    #[test]
    fn test_ez_to_dbm_floor_and_ceiling_clamping() {
        assert_eq!(ez_to_dbm(0.0), -120.0);
        assert_eq!(ez_to_dbm(1e-12), -120.0);
        assert_eq!(ez_to_dbm(1e6), 30.0);
    }

    #[test]
    fn test_turbo_colormap_rgba_stops_and_clamping() {
        assert_eq!(turbo_colormap_rgba(-1.0), turbo_colormap_rgba(0.0));
        assert_eq!(turbo_colormap_rgba(2.0), turbo_colormap_rgba(1.0));
        assert_eq!(turbo_colormap_rgba(0.0), [0, 0, 153, 255]);
        assert_eq!(turbo_colormap_rgba(0.25), [0, 204, 255, 255]);
        assert_eq!(turbo_colormap_rgba(0.5), [51, 229, 0, 255]);
        assert_eq!(turbo_colormap_rgba(1.0), [255, 0, 0, 255]);
    }

    #[test]
    fn test_render_field_rgba_sign_symmetry_and_empty() {
        let mut empty = [];
        render_field_rgba(&[], &mut empty, -60.0, 0.0);

        let mut out_pos = vec![0u8; 4];
        let mut out_neg = vec![0u8; 4];
        render_field_rgba(&[1.25], &mut out_pos, -60.0, 0.0);
        render_field_rgba(&[-1.25], &mut out_neg, -60.0, 0.0);
        assert_eq!(out_pos, out_neg);
    }

    #[test]
    fn test_ez_to_dbm_handles_non_finite_inputs() {
        assert_eq!(ez_to_dbm(f64::NAN), -120.0);
        assert_eq!(ez_to_dbm(f64::INFINITY), -120.0);
        assert_eq!(ez_to_dbm(f64::NEG_INFINITY), -120.0);
    }

    #[test]
    fn test_colorize_dbm_rgba_degenerate_bounds() {
        assert_eq!(colorize_dbm_rgba(-50.0, 0.0, 0.0), [0, 0, 0, 255]);
        assert_eq!(colorize_dbm_rgba(-50.0, 10.0, -10.0), [0, 0, 0, 255]);
    }

    #[test]
    #[should_panic(expected = "Output buffer size must equal ez.len() * 4")]
    fn test_render_field_rgba_panics_on_mismatched_buffer() {
        let mut out = [0u8; 3];
        render_field_rgba(&[1.0], &mut out, -60.0, 0.0);
    }

    #[test]
    fn test_ez_to_dbm_floor_and_ceiling() {
        assert_eq!(ez_to_dbm(0.0), -120.0);
        assert_eq!(ez_to_dbm(1e-12), -120.0);
        assert_eq!(ez_to_dbm(1e9), 30.0);
    }

    #[test]
    fn test_turbo_colormap_rgba_midpoint_and_clamping() {
        assert_eq!(turbo_colormap_rgba(-1.0), turbo_colormap_rgba(0.0));
        assert_eq!(turbo_colormap_rgba(2.0), turbo_colormap_rgba(1.0));
        let mid = turbo_colormap_rgba(0.5);
        assert_eq!(mid[3], 255);
        assert!(mid[1] > mid[0]);
    }

    #[test]
    fn test_colorize_dbm_rgba_clamps_out_of_bounds() {
        assert_eq!(colorize_dbm_rgba(-150.0, -60.0, 0.0), turbo_colormap_rgba(0.0));
        assert_eq!(colorize_dbm_rgba(20.0, -60.0, 0.0), turbo_colormap_rgba(1.0));
        assert_eq!(colorize_dbm_rgba(-30.0, -60.0, 0.0), turbo_colormap_rgba(0.5));
    }

    #[test]
    fn test_render_field_rgba_empty_and_negative_symmetry() {
        let mut empty_out = [];
        render_field_rgba(&[], &mut empty_out, -60.0, 0.0);

        let mut pos_out = [0u8; 4];
        let mut neg_out = [0u8; 4];
        render_field_rgba(&[2.5], &mut pos_out, -60.0, 0.0);
        render_field_rgba(&[-2.5], &mut neg_out, -60.0, 0.0);
        assert_eq!(pos_out, neg_out);
    }

    #[test]
    fn test_turbo_colormap_rgba_quadrant_progression() {
        let q0 = turbo_colormap_rgba(0.0);
        let q1 = turbo_colormap_rgba(0.25);
        let q2 = turbo_colormap_rgba(0.5);
        let q3 = turbo_colormap_rgba(0.75);
        let q4 = turbo_colormap_rgba(1.0);
        assert_eq!(q0[0], 0);
        assert_eq!(q1[0], 0);
        assert!(q2[2] == 0);
        assert_eq!(q3[0], 255);
        assert_eq!(q4[2], 0);
    }

    #[test]
    fn test_colorize_dbm_rgba_invalid_range_returns_black() {
        assert_eq!(colorize_dbm_rgba(-30.0, 0.0, 0.0), [0, 0, 0, 255]);
        assert_eq!(colorize_dbm_rgba(-30.0, 10.0, -10.0), [0, 0, 0, 255]);
    }
}
