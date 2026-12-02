//! Parabolic dish antenna gain and half-power beamwidth solver.

use crate::materials::SPEED_OF_LIGHT;
use std::{error::Error, f64::consts::PI, fmt};

/// Input parameters for parabolic dish antenna calculation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DishInput {
    /// Parabolic dish diameter in meters (must be finite and positive).
    pub diameter_m: f64,
    /// Carrier frequency in GHz (must be finite and positive).
    pub freq_ghz: f64,
    /// Aperture illumination efficiency in `(0.0, 1.0]` (must be finite).
    pub efficiency: f64,
}

/// Computed wavelength, linear and dBi gain, and 3 dB beamwidth.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DishResult {
    /// Free-space carrier wavelength in meters (`c / (freq_ghz * 1e9)`).
    pub wavelength_m: f64,
    /// Linear antenna power gain (`efficiency * (pi * diameter_m / wavelength_m)^2`).
    pub gain_linear: f64,
    /// Peak parabolic dish gain in dBi (`10 * log10(gain_linear)`).
    pub gain_dbi: f64,
    /// Approximate 3 dB half-power beamwidth in degrees (`70.0 * wavelength_m / diameter_m`).
    pub beamwidth_3db_deg: f64,
}

/// Validation errors for parabolic dish antenna calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DishError {
    /// Parabolic dish diameter is non-finite or not strictly positive.
    InvalidDiameter,
    /// Carrier frequency is non-finite or not strictly positive.
    InvalidFrequency,
    /// Aperture efficiency is non-finite or outside `(0.0, 1.0]`.
    InvalidEfficiency,
}

impl fmt::Display for DishError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidDiameter => "dish diameter must be finite and positive",
            Self::InvalidFrequency => "frequency must be finite and positive",
            Self::InvalidEfficiency => "aperture efficiency must be finite and in (0, 1]",
        };
        f.write_str(msg)
    }
}

impl Error for DishError {}

impl DishInput {
    /// Validate finite positive `diameter_m`, `freq_ghz`, and `0 < efficiency <= 1.0`.
    pub fn validate(self) -> Result<(), DishError> {
        if !self.diameter_m.is_finite() || self.diameter_m <= 0.0 {
            return Err(DishError::InvalidDiameter);
        }
        if !self.freq_ghz.is_finite() || self.freq_ghz <= 0.0 {
            return Err(DishError::InvalidFrequency);
        }
        if !self.efficiency.is_finite() || self.efficiency <= 0.0 || self.efficiency > 1.0 {
            return Err(DishError::InvalidEfficiency);
        }
        Ok(())
    }
}

/// Compute wavelength, linear and dBi gain, and 3 dB beamwidth for a parabolic dish.
pub fn dish_gain(input: DishInput) -> Result<DishResult, DishError> {
    input.validate()?;
    let wavelength_m = SPEED_OF_LIGHT / (input.freq_ghz * 1.0e9);
    let circ_over_lambda = PI * input.diameter_m / wavelength_m;
    let gain_linear = input.efficiency * circ_over_lambda * circ_over_lambda;
    let gain_dbi = 10.0 * gain_linear.log10();
    let beamwidth_3db_deg = 70.0 * wavelength_m / input.diameter_m;

    Ok(DishResult {
        wavelength_m,
        gain_linear,
        gain_dbi,
        beamwidth_3db_deg,
    })
}
