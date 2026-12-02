//! RF band classifier, free-space wavelength, and period solver.

use std::{error::Error, fmt};

/// Input parameters for RF band classification, wavelength, and period calculation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BandInput {
    /// Carrier frequency in GHz (must be finite and positive).
    pub freq_ghz: f64,
}

/// Computed wavelength, wave period, IEEE radar band, and ITU band designations.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BandResult {
    /// Free-space wavelength in meters (`c / (freq_ghz * 1e9)`).
    pub wavelength_m: f64,
    /// Wave period in nanoseconds (`1 / freq_ghz`).
    pub period_ns: f64,
    /// IEEE Std 521 radar frequency band designation.
    pub ieee_band: &'static str,
    /// ITU Radio Regulations frequency band designation.
    pub itu_band: &'static str,
}

/// Validation errors for RF band calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BandError {
    /// Carrier frequency in GHz is non-finite or not strictly positive.
    InvalidFrequency,
}

impl fmt::Display for BandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidFrequency => "frequency must be finite and positive",
        };
        f.write_str(msg)
    }
}

impl Error for BandError {}

impl BandInput {
    /// Validate finite strictly positive `freq_ghz`.
    pub fn validate(self) -> Result<(), BandError> {
        if !self.freq_ghz.is_finite() || self.freq_ghz <= 0.0 {
            return Err(BandError::InvalidFrequency);
        }
        Ok(())
    }
}
