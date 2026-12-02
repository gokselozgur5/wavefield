//! Antenna effective aperture and equivalent dish diameter solver.

use crate::materials::SPEED_OF_LIGHT;
use std::{error::Error, f64::consts::PI, fmt};

/// Input parameters for antenna effective aperture calculation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ApertureInput {
    /// Carrier frequency in GHz (must be finite and positive).
    pub freq_ghz: f64,
    /// Isotropic antenna gain in dBi (must be finite).
    pub gain_dbi: f64,
}

/// Computed wavelength, linear gain, effective capture area, and equivalent diameter.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ApertureResult {
    /// Free-space carrier wavelength in meters (`c / (freq_ghz * 1e9)`).
    pub wavelength_m: f64,
    /// Linear isotropic antenna gain (`10^(gain_dbi / 10)`).
    pub gain_linear: f64,
    /// Effective capture area in square meters (`gain_linear * wavelength_m^2 / (4 * pi)`).
    pub effective_area_m2: f64,
    /// Equivalent circular dish diameter in meters assuming 100% illumination (`sqrt(4 * effective_area_m2 / pi)`).
    pub equivalent_diameter_m: f64,
}

/// Validation errors for antenna effective aperture calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApertureError {
    /// Carrier frequency is non-finite or not strictly positive.
    InvalidFrequency,
    /// Antenna gain in dBi is non-finite.
    NonFiniteGain,
}

impl fmt::Display for ApertureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidFrequency => "frequency must be finite and positive",
            Self::NonFiniteGain => "antenna gain must be finite",
        };
        f.write_str(msg)
    }
}

impl Error for ApertureError {}

impl ApertureInput {
    /// Validate finite positive `freq_ghz` and finite `gain_dbi`.
    pub fn validate(self) -> Result<(), ApertureError> {
        if !self.freq_ghz.is_finite() || self.freq_ghz <= 0.0 {
            return Err(ApertureError::InvalidFrequency);
        }
        if !self.gain_dbi.is_finite() {
            return Err(ApertureError::NonFiniteGain);
        }
        Ok(())
    }
}

/// Compute wavelength, linear gain, effective capture area, and equivalent diameter.
pub fn effective_aperture(input: ApertureInput) -> Result<ApertureResult, ApertureError> {
    input.validate()?;
    let wavelength_m = SPEED_OF_LIGHT / (input.freq_ghz * 1.0e9);
    let gain_linear = 10.0_f64.powf(input.gain_dbi / 10.0);
    let effective_area_m2 = gain_linear * (wavelength_m * wavelength_m) / (4.0 * PI);
    let equivalent_diameter_m = (4.0 * effective_area_m2 / PI).sqrt();

    Ok(ApertureResult {
        wavelength_m,
        gain_linear,
        effective_area_m2,
        equivalent_diameter_m,
    })
}
