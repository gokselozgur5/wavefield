//! Monostatic radar range equation solver.

use std::{error::Error, fmt};

/// Input parameters for monostatic radar maximum detection range calculation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RadarInput {
    /// Carrier frequency in GHz (must be finite and positive).
    pub freq_ghz: f64,
    /// Transmit power in dBm (must be finite).
    pub tx_dbm: f64,
    /// Monostatic antenna gain in dBi (must be finite).
    pub antenna_gain_dbi: f64,
    /// Target radar cross-section in square meters (must be finite and positive).
    pub rcs_m2: f64,
    /// Minimum detectable received signal power in dBm (must be finite).
    pub min_rx_dbm: f64,
}

/// Computed wavelength and maximum detection range metrics for a monostatic radar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RadarResult {
    /// Free-space carrier wavelength in meters (`c / f`).
    pub wavelength_m: f64,
    /// Maximum theoretical detection range in meters.
    pub max_range_m: f64,
    /// Maximum theoretical detection range in kilometers (`max_range_m / 1000`).
    pub max_range_km: f64,
}

/// Validation errors for monostatic radar range calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RadarError {
    /// Carrier frequency is not finite or not strictly positive.
    InvalidFrequency,
    /// Target radar cross-section is not finite or not strictly positive.
    InvalidRcs,
    /// Transmit power in dBm is non-finite.
    NonFiniteTxPower,
    /// Antenna gain in dBi is non-finite.
    NonFiniteGain,
    /// Minimum detectable received power in dBm is non-finite.
    NonFiniteMinRxPower,
}

impl fmt::Display for RadarError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidFrequency => "frequency must be finite and positive",
            Self::InvalidRcs => "radar cross-section must be finite and positive",
            Self::NonFiniteTxPower => "transmit power must be finite",
            Self::NonFiniteGain => "antenna gain must be finite",
            Self::NonFiniteMinRxPower => "minimum detectable power must be finite",
        };
        f.write_str(msg)
    }
}

impl Error for RadarError {}
