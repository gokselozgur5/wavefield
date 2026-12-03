//! Phased-array beamforming and radiation synthesis.

/// Uniform linear phased array of isotropic radiating elements.
#[derive(Debug, Clone, PartialEq)]
pub struct PhasedArray {
    pub num_elements: usize,
    pub spacing_wavelengths: f64,
    pub steer_deg: f64,
}

impl PhasedArray {
    /// Create a uniform linear array.
    pub fn new(num_elements: usize, spacing_wavelengths: f64, steer_deg: f64) -> Self {
        assert!(num_elements > 0, "Array must have at least 1 element");
        assert!(
            spacing_wavelengths.is_finite() && spacing_wavelengths > 0.0,
            "Element spacing must be finite and positive"
        );
        assert!(steer_deg.is_finite(), "Steer angle must be finite");
        Self {
            num_elements,
            spacing_wavelengths,
            steer_deg,
        }
    }

    /// Compute progressive phase shift delta between adjacent antenna elements in radians.
    #[inline]
    pub fn progressive_phase_shift_rad(&self) -> f64 {
        let steer_rad = self.steer_deg.to_radians();
        -2.0 * std::f64::consts::PI * self.spacing_wavelengths * steer_rad.sin()
    }

    /// Per-element phase offset in radians for element index `0 <= n < num_elements`.
    #[inline]
    pub fn element_phase_offset_rad(&self, element_idx: usize) -> f64 {
        element_idx as f64 * self.progressive_phase_shift_rad()
    }

    /// Normalized array factor amplitude (0.0 to 1.0) at observation angle `theta_deg`.
    pub fn array_factor(&self, theta_deg: f64) -> f64 {
        let theta_rad = theta_deg.to_radians();
        let k_d = 2.0 * std::f64::consts::PI * self.spacing_wavelengths;
        let delta = self.progressive_phase_shift_rad();

        let mut sum_re = 0.0;
        let mut sum_im = 0.0;
        for n in 0..self.num_elements {
            let psi = n as f64 * (k_d * theta_rad.sin() + delta);
            sum_re += psi.cos();
            sum_im += psi.sin();
        }

        let mag = (sum_re * sum_re + sum_im * sum_im).sqrt();
        mag / self.num_elements as f64
    }

    /// Normalized array factor power in decibels (dB), clamped to `min_db`.
    pub fn array_factor_db(&self, theta_deg: f64, min_db: f64) -> f64 {
        let af = self.array_factor(theta_deg);
        if af <= 1e-12 {
            min_db
        } else {
            (20.0 * af.log10()).max(min_db)
        }
    }

    /// Approximate half-power beamwidth (HPBW) in degrees for the steered ULA.
    pub fn hpbw_deg(&self) -> f64 {
        if self.num_elements <= 1 {
            return 360.0;
        }
        const HALF_POWER_U: f64 = 1.391_557_378_251_509_5;
        let delta_u = HALF_POWER_U
            / (std::f64::consts::PI * self.num_elements as f64 * self.spacing_wavelengths);
        let u0 = self.steer_deg.to_radians().sin();
        let (u_hi, u_lo) = (u0 + delta_u, u0 - delta_u);
        match (u_hi <= 1.0, u_lo >= -1.0) {
            (true, true) => u_hi.asin().to_degrees() - u_lo.asin().to_degrees(),
            (true, false) => 2.0 * (u_hi.asin().to_degrees() + 90.0),
            (false, true) => 2.0 * (90.0 - u_lo.asin().to_degrees()),
            (false, false) => 360.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_broadside_beam_peak_at_zero() {
        let array = PhasedArray::new(8, 0.5, 0.0);
        let af_0 = array.array_factor_db(0.0, -60.0);
        let af_10 = array.array_factor_db(10.0, -60.0);
        assert!((af_0 - 0.0).abs() < 1e-3);
        assert!(af_10 < af_0 - 3.0);
    }

    #[test]
    fn test_steered_beam_peaks_at_30_and_minus_45() {
        let array_30 = PhasedArray::new(8, 0.5, 30.0);
        let peak_30 = array_30.array_factor_db(30.0, -60.0);
        let off_30 = array_30.array_factor_db(0.0, -60.0);
        assert!((peak_30 - 0.0).abs() < 1e-3);
        assert!(off_30 < peak_30 - 10.0);

        let array_neg45 = PhasedArray::new(8, 0.5, -45.0);
        let peak_neg45 = array_neg45.array_factor_db(-45.0, -60.0);
        let off_neg45 = array_neg45.array_factor_db(0.0, -60.0);
        assert!((peak_neg45 - 0.0).abs() < 1e-3);
        assert!(off_neg45 < peak_neg45 - 8.0);
    }

    #[test]
    fn test_single_element_is_omnidirectional() {
        let iso = PhasedArray::new(1, 0.5, 0.0);
        for angle in [-90.0, -45.0, 0.0, 45.0, 90.0] {
            assert!((iso.array_factor_db(angle, -60.0) - 0.0).abs() < 1e-6);
        }
        assert_eq!(iso.hpbw_deg(), 360.0);
    }

    #[test]
    fn test_hpbw_narrows_with_more_elements() {
        let small = PhasedArray::new(4, 0.5, 0.0);
        let large = PhasedArray::new(16, 0.5, 0.0);
        assert!(large.hpbw_deg() < small.hpbw_deg());
        assert!(small.hpbw_deg() > 0.0 && large.hpbw_deg() > 0.0);
    }

    #[test]
    fn test_endfire_steering_edge_hpbw() {
        let endfire_pos = PhasedArray::new(8, 0.5, 85.0);
        let endfire_neg = PhasedArray::new(8, 0.5, -85.0);
        assert!(endfire_pos.hpbw_deg().is_finite() && endfire_pos.hpbw_deg() > 0.0);
        assert!((endfire_pos.hpbw_deg() - endfire_neg.hpbw_deg()).abs() < 1e-6);
    }

    #[test]
    fn test_broadside_pattern_symmetry_and_steering_reciprocity() {
        let broadside = PhasedArray::new(8, 0.5, 0.0);
        for angle in [5.0, 15.0, 30.0, 45.0, 60.0, 75.0] {
            let pos = broadside.array_factor(angle);
            let neg = broadside.array_factor(-angle);
            assert!(
                (pos - neg).abs() < 1e-12,
                "Broadside pattern must be symmetric at +/-{angle}: pos={pos}, neg={neg}"
            );
        }

        let steer_pos = PhasedArray::new(8, 0.5, 25.0);
        let steer_neg = PhasedArray::new(8, 0.5, -25.0);
        assert!(
            (steer_pos.progressive_phase_shift_rad() + steer_neg.progressive_phase_shift_rad())
                .abs()
                < 1e-12
        );
        for idx in 0..8 {
            let expected = idx as f64 * steer_pos.progressive_phase_shift_rad();
            assert!((steer_pos.element_phase_offset_rad(idx) - expected).abs() < 1e-12);
        }
    }

    #[test]
    fn test_array_factor_bounds_and_db_floor_clamping() {
        let array = PhasedArray::new(8, 0.5, 0.0);
        let floor_db = -40.0;

        for deg in -90..=90 {
            let theta = deg as f64;
            let af = array.array_factor(theta);
            assert!(
                af.is_finite() && (0.0..=1.0 + 1e-12).contains(&af),
                "Normalized array factor out of bounds at {theta} deg: {af}"
            );

            let db = array.array_factor_db(theta, floor_db);
            assert!(
                db.is_finite() && db >= floor_db - 1e-12 && db <= 1e-12,
                "dB pattern out of [{floor_db}, 0] at {theta} deg: {db}"
            );
        }

        // First null for 8-element lambda/2 broadside array is at arcsin(1/4) ~= 14.4775 deg.
        let null_deg = (0.25_f64).asin().to_degrees();
        assert_eq!(array.array_factor_db(null_deg, floor_db), floor_db);
    }

    #[test]
    fn test_single_element_is_isotropic() {
        let single = PhasedArray::new(1, 0.5, 35.0);
        assert_eq!(single.hpbw_deg(), 360.0);
        for deg in [-90, -30, 0, 35, 90] {
            assert!((single.array_factor(deg as f64) - 1.0).abs() < 1e-12);
        }
    }

    #[test]
    fn test_grating_lobe_emerges_when_spacing_exceeds_wavelength() {
        let array = PhasedArray::new(8, 1.5, 0.0);
        let grating_deg = (1.0_f64 / 1.5).asin().to_degrees();
        assert!((array.array_factor(grating_deg) - 1.0).abs() < 1e-12);
        assert!((array.array_factor(-grating_deg) - 1.0).abs() < 1e-12);
    }

    #[test]
    fn test_steered_main_lobe_peaks_at_steer_angle() {
        let array = PhasedArray::new(16, 0.5, 30.0);
        assert!((array.array_factor(30.0) - 1.0).abs() < 1e-12);
        assert!(array.array_factor(0.0) < 0.25);
        assert!(array.array_factor(-30.0) < 0.25);
    }

    #[test]
    fn test_progressive_phase_shift_and_element_offset_linearity() {
        let array = PhasedArray::new(4, 0.5, 30.0);
        let delta = array.progressive_phase_shift_rad();
        assert!((delta + std::f64::consts::FRAC_PI_2).abs() < 1e-12);
        for idx in 0..4 {
            assert!((array.element_phase_offset_rad(idx) - idx as f64 * delta).abs() < 1e-12);
        }
    }

    #[test]
    fn test_hpbw_narrows_with_element_count_and_handles_endfire() {
        let small = PhasedArray::new(4, 0.5, 0.0);
        let large = PhasedArray::new(16, 0.5, 0.0);
        assert!(large.hpbw_deg() < small.hpbw_deg());

        let endfire = PhasedArray::new(8, 0.5, 90.0);
        assert!(endfire.hpbw_deg().is_finite() && endfire.hpbw_deg() > 0.0);
    }

    #[test]
    #[should_panic(expected = "Steer angle must be finite")]
    fn test_rejects_non_finite_steer_angle() {
        let _ = PhasedArray::new(4, 0.5, f64::NAN);
    }

    #[test]
    #[should_panic]
    fn test_rejects_zero_elements() {
        let _ = PhasedArray::new(0, 0.5, 0.0);
    }

    #[test]
    #[should_panic]
    fn test_rejects_non_positive_spacing() {
        let _ = PhasedArray::new(4, 0.0, 0.0);
    }

    #[test]
    fn test_broadside_array_factor_even_symmetry() {
        let array = PhasedArray::new(8, 0.5, 0.0);
        for deg in [5.0, 15.0, 30.0, 60.0] {
            let pos = array.array_factor(deg);
            let neg = array.array_factor(-deg);
            assert!((pos - neg).abs() < 1e-12);
        }
    }

    #[test]
    fn test_array_factor_db_clamps_to_floor_at_nulls() {
        let array = PhasedArray::new(4, 0.5, 0.0);
        let floor_db = -50.0;
        let null_deg = (0.5_f64).asin().to_degrees();
        assert_eq!(array.array_factor_db(null_deg, floor_db), floor_db);
    }

    #[test]
    fn test_steering_reciprocity_across_angles() {
        let pos = PhasedArray::new(6, 0.5, 25.0);
        let neg = PhasedArray::new(6, 0.5, -25.0);
        for theta in [-60.0, -25.0, 0.0, 25.0, 60.0] {
            assert!((pos.array_factor(theta) - neg.array_factor(-theta)).abs() < 1e-12);
        }
    }

    #[test]
    fn test_broadside_peak_unity_and_db_zero() {
        let array = PhasedArray::new(12, 0.5, 0.0);
        assert!((array.array_factor(0.0) - 1.0).abs() < 1e-12);
        assert!(array.array_factor_db(0.0, -60.0).abs() < 1e-12);
    }

    #[test]
    fn test_hpbw_broadens_away_from_broadside() {
        let broadside = PhasedArray::new(8, 0.5, 0.0).half_power_beamwidth_deg();
        let steered = PhasedArray::new(8, 0.5, 45.0).half_power_beamwidth_deg();
        assert!(steered > broadside);
    }

    #[test]
    fn test_grating_lobe_at_full_wavelength_spacing() {
        let array = PhasedArray::new(8, 1.0, 0.0);
        assert!((array.array_factor(90.0) - 1.0).abs() < 1e-12);
        assert!((array.array_factor(-90.0) - 1.0).abs() < 1e-12);
    }
}
