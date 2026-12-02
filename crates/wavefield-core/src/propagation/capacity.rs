//! Thermal noise floor, SNR, and Shannon-Hartley channel capacity solver.

use std::{error::Error, fmt};

/// Input parameters for thermal noise, SNR, and Shannon channel capacity.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CapacityInput {
    /// Channel bandwidth in Hertz (must be finite and positive).
    pub bandwidth_hz: f64,
    /// Received signal power in dBm (must be finite).
    pub rx_power_dbm: f64,
    /// Receiver noise figure in dB (must be finite and non-negative).
    pub noise_figure_db: f64,
    /// Physical system temperature in Kelvin (must be finite and positive).
    pub temp_k: f64,
}

/// Computed thermal noise, signal-to-noise ratio, and Shannon capacity metrics.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CapacityResult {
    /// Thermal noise floor in dBm (`10 * log10(k * T * B * 1000)`).
    pub thermal_noise_dbm: f64,
    /// Total noise floor in dBm (`thermal_noise_dbm + noise_figure_db`).
    pub total_noise_dbm: f64,
    /// Signal-to-noise ratio in dB (`rx_power_dbm - total_noise_dbm`).
    pub snr_db: f64,
    /// Linear signal-to-noise ratio (`10^(snr_db / 10)`).
    pub snr_linear: f64,
    /// Shannon-Hartley channel capacity in bits per second (`B * log2(1 + snr)`).
    pub capacity_bps: f64,
    /// Shannon-Hartley channel capacity in megabits per second (`capacity_bps / 1e6`).
    pub capacity_mbps: f64,
}

/// Validation errors for thermal noise and Shannon capacity calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CapacityError {
    /// Channel bandwidth is not finite or not strictly positive.
    InvalidBandwidth,
    /// Physical temperature in Kelvin is not finite or not strictly positive.
    InvalidTemperature,
    /// Receiver noise figure in dB is negative or non-finite.
    InvalidNoiseFigure,
    /// Received signal power in dBm is non-finite.
    NonFiniteRxPower,
}

impl fmt::Display for CapacityError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidBandwidth => "bandwidth must be finite and positive",
            Self::InvalidTemperature => "temperature must be finite and positive",
            Self::InvalidNoiseFigure => "noise figure must be finite and non-negative",
            Self::NonFiniteRxPower => "received power must be finite",
        };
        f.write_str(msg)
    }
}

impl Error for CapacityError {}
