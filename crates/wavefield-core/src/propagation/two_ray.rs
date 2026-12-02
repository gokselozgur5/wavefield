//! Two-ray ground reflection propagation model.

use super::fspl_db;
use crate::materials::SPEED_OF_LIGHT;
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

fn check_positive(v: f64, err: TwoRayError) -> Result<(), TwoRayError> {
    if v.is_finite() && v > 0.0 {
        Ok(())
    } else {
        Err(err)
    }
}

/// Compute crossover distance, FSPL vs two-ray path loss, and received power.
pub fn two_ray_path_loss(input: TwoRayInput) -> Result<TwoRayResult, TwoRayError> {
    check_positive(input.freq_ghz, TwoRayError::InvalidFrequency)?;
    check_positive(input.dist_km, TwoRayError::InvalidDistance)?;
    check_positive(input.tx_height_m, TwoRayError::InvalidTxHeight)?;
    check_positive(input.rx_height_m, TwoRayError::InvalidRxHeight)?;
    if !input.tx_dbm.is_finite() {
        return Err(TwoRayError::NonFinitePower);
    }

    let freq_hz = input.freq_ghz * 1e9;
    let distance_m = input.dist_km * 1000.0;
    let wavelength_m = SPEED_OF_LIGHT / freq_hz;
    let crossover_dist_m =
        4.0 * std::f64::consts::PI * input.tx_height_m * input.rx_height_m / wavelength_m;
    let fspl_db = fspl_db(distance_m, freq_hz);
    let two_ray_loss_db = (40.0 * distance_m.log10()
        - 20.0 * input.tx_height_m.log10()
        - 20.0 * input.rx_height_m.log10())
    .max(0.0);
    let beyond_crossover = distance_m > crossover_dist_m;
    let path_loss_db = if beyond_crossover {
        two_ray_loss_db
    } else {
        fspl_db
    };

    Ok(TwoRayResult {
        crossover_dist_m,
        fspl_db,
        two_ray_loss_db,
        path_loss_db,
        rx_power_dbm: input.tx_dbm - path_loss_db,
        beyond_crossover,
    })
}
