//! Receiver G/T figure-of-merit and noise temperature solver.

use std::{error::Error, fmt};

/// Validation errors for receiver G/T figure-of-merit calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GOverTError {
    /// Receive antenna gain in dBi is non-finite.
    NonFiniteGain,
    /// Receiver noise figure in dB is non-finite or negative.
    InvalidNoiseFigure,
    /// Antenna noise temperature in Kelvin is non-finite or not strictly positive.
    InvalidAntennaTemp,
}

impl fmt::Display for GOverTError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::NonFiniteGain => "antenna gain must be finite",
            Self::InvalidNoiseFigure => "noise figure must be finite and non-negative",
            Self::InvalidAntennaTemp => "antenna temperature must be finite and positive",
        };
        f.write_str(msg)
    }
}

impl Error for GOverTError {}

/// Input parameters for receiver G/T figure-of-merit calculation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GOverTInput {
    /// Receive antenna isotropic gain in dBi (must be finite).
    pub gain_dbi: f64,
    /// Receiver noise figure in dB (must be finite and non-negative).
    pub nf_db: f64,
    /// Antenna noise temperature in Kelvin (must be finite and positive).
    pub antenna_temp_k: f64,
}

/// Computed receiver noise temperature, system noise temperature, and G/T figure of merit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GOverTResult {
    /// Receiver noise temperature in Kelvin (`290.0 * (10^(nf_db / 10.0) - 1.0)`).
    pub receiver_temp_k: f64,
    /// Total system noise temperature in Kelvin (`antenna_temp_k + receiver_temp_k`).
    pub system_temp_k: f64,
    /// Receiver figure of merit G/T in dB/K (`gain_dbi - 10.0 * log10(system_temp_k)`).
    pub g_over_t_db_per_k: f64,
}

impl GOverTInput {
    /// Validate finite `gain_dbi`, finite non-negative `nf_db`, and finite positive `antenna_temp_k`.
    pub fn validate(self) -> Result<(), GOverTError> {
        if !self.gain_dbi.is_finite() {
            return Err(GOverTError::NonFiniteGain);
        }
        if !self.nf_db.is_finite() || self.nf_db < 0.0 {
            return Err(GOverTError::InvalidNoiseFigure);
        }
        if !self.antenna_temp_k.is_finite() || self.antenna_temp_k <= 0.0 {
            return Err(GOverTError::InvalidAntennaTemp);
        }
        Ok(())
    }
}
