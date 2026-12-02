//! Terrestrial radio-horizon and line-of-sight range solver.

use super::EARTH_RADIUS_KM;
use std::{error::Error, fmt};

/// Input parameters for terrestrial radio-horizon and LOS range calculation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HorizonInput {
    /// Transmitter antenna height above local ground in meters (must be finite and non-negative).
    pub tx_height_m: f64,
    /// Receiver antenna height above local ground in meters (must be finite and non-negative).
    pub rx_height_m: f64,
    /// Effective Earth radius factor (must be finite and positive; standard 4/3-Earth is `4.0 / 3.0`).
    pub k_factor: f64,
}

/// Computed effective Earth radius, individual radio horizons, and total LOS range.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HorizonResult {
    /// Effective Earth radius accounting for atmospheric refraction in kilometers.
    pub effective_radius_km: f64,
    /// Transmitter radio horizon distance in kilometers.
    pub tx_horizon_km: f64,
    /// Receiver radio horizon distance in kilometers.
    pub rx_horizon_km: f64,
    /// Maximum terrestrial line-of-sight range in kilometers (`tx_horizon_km + rx_horizon_km`).
    pub max_los_km: f64,
}

/// Validation errors for terrestrial radio-horizon calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HorizonError {
    /// Transmitter height is non-finite or negative.
    InvalidTxHeight,
    /// Receiver height is non-finite or negative.
    InvalidRxHeight,
    /// Effective Earth radius k-factor is non-finite or not strictly positive.
    InvalidKFactor,
}

impl fmt::Display for HorizonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidTxHeight => "tx height must be finite and non-negative",
            Self::InvalidRxHeight => "rx height must be finite and non-negative",
            Self::InvalidKFactor => "k-factor must be finite and positive",
        };
        f.write_str(msg)
    }
}

impl Error for HorizonError {}

impl HorizonInput {
    /// Validate finite non-negative heights and finite positive `k_factor`.
    pub fn validate(self) -> Result<(), HorizonError> {
        if !self.tx_height_m.is_finite() || self.tx_height_m < 0.0 {
            return Err(HorizonError::InvalidTxHeight);
        }
        if !self.rx_height_m.is_finite() || self.rx_height_m < 0.0 {
            return Err(HorizonError::InvalidRxHeight);
        }
        if !self.k_factor.is_finite() || self.k_factor <= 0.0 {
            return Err(HorizonError::InvalidKFactor);
        }
        Ok(())
    }
}

fn horizon_km(effective_radius_km: f64, height_m: f64) -> f64 {
    let h_km = height_m * 1.0e-3;
    (2.0 * effective_radius_km * h_km + h_km * h_km).sqrt()
}

/// Compute effective Earth radius, individual radio horizons, and total LOS range.
pub fn radio_horizon(input: HorizonInput) -> Result<HorizonResult, HorizonError> {
    input.validate()?;
    let effective_radius_km = EARTH_RADIUS_KM * input.k_factor;
    let tx_horizon_km = horizon_km(effective_radius_km, input.tx_height_m);
    let rx_horizon_km = horizon_km(effective_radius_km, input.rx_height_m);

    Ok(HorizonResult {
        effective_radius_km,
        tx_horizon_km,
        rx_horizon_km,
        max_los_km: tx_horizon_km + rx_horizon_km,
    })
}
