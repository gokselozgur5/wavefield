//! Multipath RMS delay spread and channel coherence bandwidth solver.

/// Input parameters for multipath power-delay-profile evaluation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DelaySpreadInput<'a> {
    /// Excess arrival delays in nanoseconds (non-empty, finite, non-negative).
    pub delays_ns: &'a [f64],
    /// Relative tap powers in decibels (non-empty, finite, matching length).
    pub powers_db: &'a [f64],
}

/// Computed multipath excess delay, RMS delay spread, and coherence bandwidths.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DelaySpreadResult {
    /// Power-weighted mean excess delay in nanoseconds.
    pub mean_excess_delay_ns: f64,
    /// Power-weighted root-mean-square (RMS) delay spread in nanoseconds.
    pub rms_delay_spread_ns: f64,
    /// 50% frequency-correlation coherence bandwidth in Hertz (`1 / (5 * sigma_tau)`),
    /// or `None` when `rms_delay_spread_ns == 0`.
    pub coherence_bw_50_hz: Option<f64>,
    /// 90% frequency-correlation coherence bandwidth in Hertz (`1 / (50 * sigma_tau)`),
    /// or `None` when `rms_delay_spread_ns == 0`.
    pub coherence_bw_90_hz: Option<f64>,
}
