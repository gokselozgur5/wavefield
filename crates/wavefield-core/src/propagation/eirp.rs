//! Transmitter EIRP and ERP radiated power solver.

use std::{error::Error, fmt};

/// Input parameters for transmitter EIRP and ERP power calculation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EirpInput {
    /// Transmitter output power in dBm (must be finite).
    pub tx_dbm: f64,
    /// Feedline and miscellaneous loss in dB (must be finite and non-negative).
    pub loss_db: f64,
    /// Transmit antenna isotropic gain in dBi (must be finite).
    pub gain_dbi: f64,
}

/// Computed EIRP (dBm and Watts) and half-wave dipole ERP (dBm).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EirpResult {
    /// Effective Isotropic Radiated Power in dBm (`tx_dbm - loss_db + gain_dbi`).
    pub eirp_dbm: f64,
    /// Effective Isotropic Radiated Power in Watts (`10^((eirp_dbm - 30) / 10)`).
    pub eirp_watts: f64,
    /// Effective Radiated Power relative to a half-wave dipole in dBm (`eirp_dbm - 2.15`).
    pub erp_dbm: f64,
}

/// Validation errors for transmitter EIRP and ERP calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EirpError {
    /// Transmitter output power in dBm is non-finite.
    NonFiniteTxPower,
    /// Feedline and miscellaneous loss in dB is non-finite or negative.
    InvalidLoss,
    /// Antenna gain in dBi is non-finite.
    NonFiniteGain,
}

impl fmt::Display for EirpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::NonFiniteTxPower => "tx power must be finite",
            Self::InvalidLoss => "feedline loss must be finite and non-negative",
            Self::NonFiniteGain => "antenna gain must be finite",
        };
        f.write_str(msg)
    }
}

impl Error for EirpError {}

impl EirpInput {
    /// Validate finite `tx_dbm`, finite non-negative `loss_db`, and finite `gain_dbi`.
    pub fn validate(self) -> Result<(), EirpError> {
        if !self.tx_dbm.is_finite() {
            return Err(EirpError::NonFiniteTxPower);
        }
        if !self.loss_db.is_finite() || self.loss_db < 0.0 {
            return Err(EirpError::InvalidLoss);
        }
        if !self.gain_dbi.is_finite() {
            return Err(EirpError::NonFiniteGain);
        }
        Ok(())
    }
}

const HALF_WAVE_DIPOLE_GAIN_DBI: f64 = 2.15;

fn clean_zero(v: f64) -> f64 {
    if v == 0.0 {
        0.0
    } else {
        v
    }
}

/// Compute transmitter EIRP (dBm and Watts) and half-wave dipole ERP (dBm).
pub fn eirp_power(input: EirpInput) -> Result<EirpResult, EirpError> {
    input.validate()?;
    let eirp_dbm = clean_zero(input.tx_dbm - input.loss_db + input.gain_dbi);
    let eirp_watts = 10.0_f64.powf((eirp_dbm - 30.0) / 10.0);
    let erp_dbm = clean_zero(eirp_dbm - HALF_WAVE_DIPOLE_GAIN_DBI);

    Ok(EirpResult {
        eirp_dbm,
        eirp_watts,
        erp_dbm,
    })
}
