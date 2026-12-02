//! ITU-R P.676 atmospheric oxygen and water-vapor attenuation solver.

use std::{error::Error, fmt};

/// Input parameters for ITU-R P.676 atmospheric gas attenuation evaluation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GasInput {
    /// Carrier frequency in GHz (must be finite and positive).
    pub freq_ghz: f64,
    /// Propagation path distance in km (must be finite and positive).
    pub dist_km: f64,
    /// Water-vapor density in g/m^3 (must be finite and non-negative).
    pub water_vapor_g_m3: f64,
}

/// Computed specific oxygen, water-vapor, combined attenuation, and total path loss.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GasResult {
    /// Specific dry-air oxygen attenuation in dB/km.
    pub oxygen_db_per_km: f64,
    /// Specific water-vapor attenuation in dB/km.
    pub water_vapor_db_per_km: f64,
    /// Combined specific gaseous attenuation in dB/km.
    pub specific_db_per_km: f64,
    /// Total path gaseous attenuation in dB (`specific_db_per_km * dist_km`).
    pub total_loss_db: f64,
}

/// Validation errors for atmospheric gas attenuation calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GasError {
    /// Carrier frequency is non-finite or not strictly positive.
    InvalidFrequency,
    /// Path distance is non-finite or not strictly positive.
    InvalidDistance,
    /// Water-vapor density is non-finite or negative.
    InvalidWaterVapor,
}

impl fmt::Display for GasError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidFrequency => "frequency must be finite and positive",
            Self::InvalidDistance => "distance must be finite and positive",
            Self::InvalidWaterVapor => "water vapor density must be finite and non-negative",
        };
        f.write_str(msg)
    }
}

impl Error for GasError {}

fn check_positive(v: f64, err: GasError) -> Result<(), GasError> {
    if v.is_finite() && v > 0.0 {
        Ok(())
    } else {
        Err(err)
    }
}

impl GasInput {
    /// Validate finite positive `freq_ghz` and `dist_km`, and finite non-negative `water_vapor_g_m3`.
    pub fn validate(self) -> Result<(), GasError> {
        check_positive(self.freq_ghz, GasError::InvalidFrequency)?;
        check_positive(self.dist_km, GasError::InvalidDistance)?;
        if !self.water_vapor_g_m3.is_finite() || self.water_vapor_g_m3 < 0.0 {
            return Err(GasError::InvalidWaterVapor);
        }
        Ok(())
    }
}
