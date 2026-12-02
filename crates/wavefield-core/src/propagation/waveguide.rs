//! Rectangular waveguide TE10 cutoff frequency, guide wavelength, and wave impedance solver.

use crate::materials::SPEED_OF_LIGHT;
use std::{error::Error, fmt};

/// Validation errors for rectangular waveguide TE10 mode calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaveguideError {
    /// Waveguide broad-wall width in millimeters is non-finite or not strictly positive.
    InvalidWidth,
    /// Operating frequency in GHz is non-finite or not strictly positive.
    InvalidFrequency,
}

impl fmt::Display for WaveguideError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidWidth => "waveguide width must be finite and positive",
            Self::InvalidFrequency => "frequency must be finite and positive",
        };
        f.write_str(msg)
    }
}

impl Error for WaveguideError {}

/// Input parameters for rectangular waveguide TE10 mode evaluation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WaveguideInput {
    /// Broad-wall inner width `a` in millimeters (must be finite and positive).
    pub width_mm: f64,
    /// Operating frequency in GHz (must be finite and positive).
    pub freq_ghz: f64,
}

/// Computed TE10 cutoff frequency, propagation status, guide wavelength, and wave impedance.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WaveguideResult {
    /// TE10 mode cutoff frequency in GHz (`(c / (2 * width_m)) / 1e9`).
    pub cutoff_freq_ghz: f64,
    /// Whether the TE10 mode propagates (`freq_ghz > cutoff_freq_ghz`).
    pub propagating: bool,
    /// Guide wavelength in millimeters when propagating, or `None` at or below cutoff.
    pub guide_wavelength_mm: Option<f64>,
    /// TE10 wave impedance in Ohms when propagating, or `None` at or below cutoff.
    pub wave_impedance_ohm: Option<f64>,
}

impl WaveguideInput {
    /// Validate finite strictly positive `width_mm` and `freq_ghz`.
    pub fn validate(self) -> Result<(), WaveguideError> {
        if !self.width_mm.is_finite() || self.width_mm <= 0.0 {
            return Err(WaveguideError::InvalidWidth);
        }
        if !self.freq_ghz.is_finite() || self.freq_ghz <= 0.0 {
            return Err(WaveguideError::InvalidFrequency);
        }
        Ok(())
    }
}

/// Free-space intrinsic wave impedance in Ohms.
const ETA_0: f64 = 376.730_313_668;

/// Compute TE10 cutoff frequency, propagation status, guide wavelength, and wave impedance.
pub fn waveguide_te10(input: WaveguideInput) -> Result<WaveguideResult, WaveguideError> {
    input.validate()?;
    let width_m = input.width_mm / 1000.0;
    let cutoff_freq_ghz = if width_m > 0.0 {
        (SPEED_OF_LIGHT / (2.0 * width_m)) / 1.0e9
    } else {
        (SPEED_OF_LIGHT / 2.0e6) / input.width_mm
    };
    let ratio = cutoff_freq_ghz / input.freq_ghz;
    let factor_sq = (1.0 - ratio) * (1.0 + ratio);
    let propagating = input.freq_ghz > cutoff_freq_ghz && factor_sq > 0.0;
    let (guide_wavelength_mm, wave_impedance_ohm) = if propagating {
        let factor = factor_sq.sqrt();
        let lambda_0_mm = (SPEED_OF_LIGHT / input.freq_ghz) / 1.0e6;
        (Some(lambda_0_mm / factor), Some(ETA_0 / factor))
    } else {
        (None, None)
    };
    Ok(WaveguideResult {
        cutoff_freq_ghz,
        propagating,
        guide_wavelength_mm,
        wave_impedance_ohm,
    })
}
