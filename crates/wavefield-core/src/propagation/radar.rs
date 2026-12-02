//! Monostatic radar range equation solver.

use crate::materials::SPEED_OF_LIGHT;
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

fn check_positive(v: f64, err: RadarError) -> Result<(), RadarError> {
    if v.is_finite() && v > 0.0 {
        Ok(())
    } else {
        Err(err)
    }
}

fn check_finite(v: f64, err: RadarError) -> Result<(), RadarError> {
    if v.is_finite() {
        Ok(())
    } else {
        Err(err)
    }
}

/// Compute wavelength and monostatic radar maximum detection range.
pub fn radar_range(input: RadarInput) -> Result<RadarResult, RadarError> {
    check_positive(input.freq_ghz, RadarError::InvalidFrequency)?;
    check_positive(input.rcs_m2, RadarError::InvalidRcs)?;
    check_finite(input.tx_dbm, RadarError::NonFiniteTxPower)?;
    check_finite(input.antenna_gain_dbi, RadarError::NonFiniteGain)?;
    check_finite(input.min_rx_dbm, RadarError::NonFiniteMinRxPower)?;

    let wavelength_m = SPEED_OF_LIGHT / (input.freq_ghz * 1e9);
    // R_max = ((P_t * G^2 * lambda^2 * sigma) / ((4 * pi)^3 * P_min))^(1/4)
    let power_gain_factor =
        10.0_f64.powf((input.tx_dbm - input.min_rx_dbm + 2.0 * input.antenna_gain_dbi) / 40.0);
    let geom_factor =
        wavelength_m.sqrt() * (input.rcs_m2 / (4.0 * std::f64::consts::PI).powi(3)).powf(0.25);
    let max_range_m = power_gain_factor * geom_factor;

    Ok(RadarResult {
        wavelength_m,
        max_range_m,
        max_range_km: max_range_m / 1000.0,
    })
}
