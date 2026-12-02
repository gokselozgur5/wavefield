//! N-th Fresnel zone radius, 60% clearance, and Earth-bulge path profiling solver.

use std::{error::Error, fmt};

/// Validation errors for Fresnel zone and Earth-bulge calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FresnelZoneError {
    /// Carrier frequency in GHz is non-finite or not strictly positive.
    InvalidFrequency,
    /// Transmitter-to-point distance in km is non-finite or not strictly positive.
    InvalidD1,
    /// Point-to-receiver distance in km is non-finite or not strictly positive.
    InvalidD2,
    /// Fresnel zone index is zero (must be >= 1).
    InvalidZone,
    /// Effective Earth radius k-factor is non-finite or not strictly positive.
    InvalidKFactor,
}

impl fmt::Display for FresnelZoneError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidFrequency => "frequency must be finite and positive",
            Self::InvalidD1 => "d1 distance must be finite and positive",
            Self::InvalidD2 => "d2 distance must be finite and positive",
            Self::InvalidZone => "Fresnel zone index must be at least 1",
            Self::InvalidKFactor => "k-factor must be finite and positive",
        };
        f.write_str(msg)
    }
}

impl Error for FresnelZoneError {}

/// Input parameters for n-th Fresnel zone radius and Earth-bulge clearance.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FresnelZoneInput {
    /// Carrier frequency in GHz (must be finite and positive).
    pub freq_ghz: f64,
    /// Transmitter-to-point path distance in km (must be finite and positive).
    pub d1_km: f64,
    /// Point-to-receiver path distance in km (must be finite and positive).
    pub d2_km: f64,
    /// Fresnel zone index `n` (must be >= 1).
    pub zone_n: u32,
    /// Effective Earth radius factor (must be finite and positive; standard 4/3-Earth is `4.0 / 3.0`).
    pub k_factor: f64,
}

/// Computed n-th Fresnel zone radius, 60% clearance, and Earth bulge at the path point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FresnelZoneResult {
    /// N-th Fresnel zone radius at the point in meters.
    pub radius_m: f64,
    /// Required 60% Fresnel clearance radius in meters (`0.6 * radius_m`).
    pub clearance_60_m: f64,
    /// Effective Earth curvature bulge at the point in meters.
    pub earth_bulge_m: f64,
}

fn check_positive(v: f64, err: FresnelZoneError) -> Result<(), FresnelZoneError> {
    if v.is_finite() && v > 0.0 {
        Ok(())
    } else {
        Err(err)
    }
}

impl FresnelZoneInput {
    /// Validate positive finite `freq_ghz`, `d1_km`, `d2_km`, `k_factor`, and `zone_n >= 1`.
    pub fn validate(self) -> Result<(), FresnelZoneError> {
        check_positive(self.freq_ghz, FresnelZoneError::InvalidFrequency)?;
        check_positive(self.d1_km, FresnelZoneError::InvalidD1)?;
        check_positive(self.d2_km, FresnelZoneError::InvalidD2)?;
        if self.zone_n == 0 {
            return Err(FresnelZoneError::InvalidZone);
        }
        check_positive(self.k_factor, FresnelZoneError::InvalidKFactor)
    }
}
