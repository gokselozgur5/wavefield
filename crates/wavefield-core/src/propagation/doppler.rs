//! RF Doppler frequency shift and channel coherence time solver.

/// Input parameters for RF Doppler frequency shift evaluation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DopplerInput {
    /// Carrier frequency in GHz (must be finite and positive).
    pub freq_ghz: f64,
    /// Relative radial platform speed in m/s (`|v| < c`; positive when closing).
    pub velocity_mps: f64,
    /// Angle between velocity vector and line-of-sight in degrees (must be finite).
    pub angle_deg: f64,
}

/// Computed wavelength, Doppler shift, observed frequency, and coherence time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DopplerResult {
    /// Free-space carrier wavelength in meters (`c / f_c`).
    pub wavelength_m: f64,
    /// Signed Doppler frequency shift in Hertz (`(v * f_c / c) * cos(angle)`).
    pub doppler_shift_hz: f64,
    /// Observed carrier frequency in GHz (`freq_ghz + doppler_shift_hz / 1e9`).
    pub observed_freq_ghz: f64,
    /// Approximate channel coherence time in seconds (`0.423 / |f_d|`), or `None` when `f_d == 0`.
    pub coherence_time_s: Option<f64>,
}
