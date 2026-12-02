//! Uniform linear phased-array beamforming gain and beamwidth solver.

/// Input parameters for uniform linear array beamforming evaluation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BeamInput {
    /// Number of array elements (must be >= 1).
    pub elements: usize,
    /// Inter-element spacing in wavelengths (must be finite and positive).
    pub spacing_lambda: f64,
    /// Beam steering angle from broadside in degrees (`-90.0..=90.0`).
    pub steer_deg: f64,
    /// Evaluation angle from broadside in degrees (`-90.0..=90.0`).
    pub eval_deg: f64,
}

/// Computed ULA array factor, directional gain, and beamwidth metrics.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BeamResult {
    /// Progressive inter-element phase shift in radians.
    pub phase_shift_rad: f64,
    /// Normalized ULA array factor magnitude (`0.0..=1.0`).
    pub array_factor: f64,
    /// Normalized array factor power in decibels (`20 * log10(|AF|)`).
    pub array_factor_db: f64,
    /// Peak isotropic-element array directivity in dBi (`10 * log10(elements)`).
    pub directivity_dbi: f64,
    /// Directional array gain at `eval_deg` in dBi (`10 * log10(elements * |AF|^2)`).
    pub gain_dbi: f64,
    /// Approximate half-power beamwidth (HPBW) in degrees.
    pub hpbw_deg: f64,
}
