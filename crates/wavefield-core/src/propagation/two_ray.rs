//! Two-ray ground reflection propagation model.

use std::{error::Error, fmt};

/// Input parameters for two-ray ground reflection path loss calculation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TwoRayInput {
    /// Carrier frequency in GHz (must be finite and positive).
    pub freq_ghz: f64,
    /// Link distance in kilometers (must be finite and positive).
    pub dist_km: f64,
    /// Transmitter antenna height in meters (must be finite and positive).
    pub tx_height_m: f64,
    /// Receiver antenna height in meters (must be finite and positive).
    pub rx_height_m: f64,
    /// Transmit power in dBm (must be finite).
    pub tx_dbm: f64,
}

/// Computed metrics for a two-ray ground reflection terrestrial link.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TwoRayResult {
    /// Crossover (breakpoint) distance in meters (`4 * pi * tx_height_m * rx_height_m / lambda`).
    pub crossover_dist_m: f64,
    /// Free-space path loss in dB at the link distance.
    pub fspl_db: f64,
    /// Asymptotic two-ray ground-reflection path loss in dB at the link distance.
    pub two_ray_loss_db: f64,
    /// Effective path loss in dB (`fspl_db` up to crossover, `two_ray_loss_db` beyond).
    pub path_loss_db: f64,
    /// Received signal power in dBm (`tx_dbm - path_loss_db`).
    pub rx_power_dbm: f64,
    /// Whether link distance exceeds the crossover distance (two-ray regime active).
    pub beyond_crossover: bool,
}

/// Validation errors for two-ray ground reflection path loss calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TwoRayError {
    /// Carrier frequency is not finite or not strictly positive.
    InvalidFrequency,
    /// Link distance is not finite or not strictly positive.
    InvalidDistance,
    /// Transmitter antenna height is not finite or not strictly positive.
    InvalidTxHeight,
    /// Receiver antenna height is not finite or not strictly positive.
    InvalidRxHeight,
    /// Transmit power is non-finite.
    NonFinitePower,
}

impl fmt::Display for TwoRayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidFrequency => "frequency must be finite and positive",
            Self::InvalidDistance => "distance must be finite and positive",
            Self::InvalidTxHeight => "transmitter height must be finite and positive",
            Self::InvalidRxHeight => "receiver height must be finite and positive",
            Self::NonFinitePower => "transmit power must be finite",
        };
        f.write_str(msg)
    }
}

impl Error for TwoRayError {}
