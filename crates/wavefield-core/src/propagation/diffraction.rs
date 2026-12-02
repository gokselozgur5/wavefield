//! ITU-R P.526 single knife-edge diffraction loss solver.

use super::knife_edge_loss_db;
use crate::materials::SPEED_OF_LIGHT;
use std::{error::Error, fmt};

/// Input parameters for single knife-edge diffraction loss calculation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DiffractionInput {
    /// Carrier frequency in GHz (must be finite and positive).
    pub freq_ghz: f64,
    /// Transmitter-to-obstacle path distance in km (must be finite and positive).
    pub d1_km: f64,
    /// Obstacle-to-receiver path distance in km (must be finite and positive).
    pub d2_km: f64,
    /// Obstacle height above LOS in meters (negative = clearance below LOS).
    pub obstacle_height_m: f64,
}

/// Computed wavelength, Fresnel-Kirchhoff parameter, and knife-edge loss.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DiffractionResult {
    /// Free-space carrier wavelength in meters (`c / f`).
    pub wavelength_m: f64,
    /// Dimensionless Fresnel-Kirchhoff diffraction parameter `v`.
    pub fresnel_v: f64,
    /// ITU-R P.526 single knife-edge diffraction loss `J(v)` in dB.
    pub loss_db: f64,
}

/// Validation errors for single knife-edge diffraction loss calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffractionError {
    /// Carrier frequency is non-finite or not strictly positive.
    InvalidFrequency,
    /// Transmitter-to-obstacle distance is non-finite or not strictly positive.
    InvalidD1,
    /// Obstacle-to-receiver distance is non-finite or not strictly positive.
    InvalidD2,
    /// Obstacle height above line-of-sight is non-finite.
    NonFiniteHeight,
}

impl fmt::Display for DiffractionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidFrequency => "frequency must be finite and positive",
            Self::InvalidD1 => "d1 distance must be finite and positive",
            Self::InvalidD2 => "d2 distance must be finite and positive",
            Self::NonFiniteHeight => "obstacle height must be finite",
        };
        f.write_str(msg)
    }
}

impl Error for DiffractionError {}

fn check_positive(v: f64, err: DiffractionError) -> Result<(), DiffractionError> {
    if v.is_finite() && v > 0.0 {
        Ok(())
    } else {
        Err(err)
    }
}

impl DiffractionInput {
    /// Validate positive `freq_ghz`, `d1_km`, `d2_km`, and finite `obstacle_height_m`.
    pub fn validate(self) -> Result<(), DiffractionError> {
        check_positive(self.freq_ghz, DiffractionError::InvalidFrequency)?;
        check_positive(self.d1_km, DiffractionError::InvalidD1)?;
        check_positive(self.d2_km, DiffractionError::InvalidD2)?;
        if !self.obstacle_height_m.is_finite() {
            return Err(DiffractionError::NonFiniteHeight);
        }
        Ok(())
    }
}

fn clean_zero(v: f64) -> f64 {
    if v == 0.0 {
        0.0
    } else {
        v
    }
}

/// Compute wavelength, Fresnel-Kirchhoff `v`, and ITU-R P.526 knife-edge diffraction loss.
pub fn diffraction_loss(input: DiffractionInput) -> Result<DiffractionResult, DiffractionError> {
    input.validate()?;
    let wavelength_m = SPEED_OF_LIGHT / (input.freq_ghz * 1e9);
    let d1_m = input.d1_km * 1000.0;
    let d2_m = input.d2_km * 1000.0;
    let factor = (2.0 / wavelength_m) * (1.0 / d1_m + 1.0 / d2_m);
    let fresnel_v = clean_zero(input.obstacle_height_m * factor.sqrt());
    let loss_db = clean_zero(knife_edge_loss_db(fresnel_v));
    Ok(DiffractionResult {
        wavelength_m,
        fresnel_v,
        loss_db,
    })
}
