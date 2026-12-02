//! ITU-R P.838-3 rain fade specific attenuation and total path loss solver.

use std::{error::Error, fmt};

/// Input parameters for ITU-R P.838-3 rain attenuation evaluation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RainInput {
    /// Carrier frequency in GHz (must be finite and positive).
    pub freq_ghz: f64,
    /// Point rainfall rate in mm/hr (must be finite and non-negative).
    pub rain_rate_mm_hr: f64,
    /// Effective rain path distance in km (must be finite and positive).
    pub dist_km: f64,
}

/// Computed ITU-R P.838-3 coefficients, specific attenuation, and total rain fade loss.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RainResult {
    /// Horizontal-polarization frequency-dependent regression coefficient `k(f)`.
    pub k: f64,
    /// Horizontal-polarization frequency-dependent regression exponent `alpha(f)`.
    pub alpha: f64,
    /// Specific rain attenuation in dB/km (`k * R^alpha`).
    pub specific_attenuation_db_per_km: f64,
    /// Total path rain fade attenuation in dB (`specific_attenuation_db_per_km * dist_km`).
    pub total_loss_db: f64,
}

/// Validation errors for ITU-R P.838 rain attenuation calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RainError {
    /// Carrier frequency is non-finite or not strictly positive.
    InvalidFrequency,
    /// Rainfall rate is non-finite or negative.
    InvalidRainRate,
    /// Path distance is non-finite or not strictly positive.
    InvalidDistance,
}

impl fmt::Display for RainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidFrequency => "frequency must be finite and positive",
            Self::InvalidRainRate => "rain rate must be finite and non-negative",
            Self::InvalidDistance => "distance must be finite and positive",
        };
        f.write_str(msg)
    }
}

impl Error for RainError {}

fn check_positive(v: f64, err: RainError) -> Result<(), RainError> {
    if v.is_finite() && v > 0.0 {
        Ok(())
    } else {
        Err(err)
    }
}

impl RainInput {
    /// Validate finite positive `freq_ghz` and `dist_km`, and finite non-negative `rain_rate_mm_hr`.
    pub fn validate(self) -> Result<(), RainError> {
        check_positive(self.freq_ghz, RainError::InvalidFrequency)?;
        if !self.rain_rate_mm_hr.is_finite() || self.rain_rate_mm_hr < 0.0 {
            return Err(RainError::InvalidRainRate);
        }
        check_positive(self.dist_km, RainError::InvalidDistance)
    }
}
