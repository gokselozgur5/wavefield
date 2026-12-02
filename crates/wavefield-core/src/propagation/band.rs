//! RF band classifier, free-space wavelength, and period solver.

use crate::materials::SPEED_OF_LIGHT;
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

const IEEE_BANDS: &[(f64, &str)] = &[
    (0.003, "sub-HF"),
    (0.03, "HF"),
    (0.3, "VHF"),
    (1.0, "UHF"),
    (2.0, "L"),
    (4.0, "S"),
    (8.0, "C"),
    (12.0, "X"),
    (18.0, "Ku"),
    (27.0, "K"),
    (40.0, "Ka"),
    (75.0, "V"),
    (110.0, "W"),
];

const ITU_BANDS: &[(f64, &str)] = &[
    (3.0e-9, "sub-ELF"),
    (3.0e-8, "ELF"),
    (3.0e-7, "SLF"),
    (3.0e-6, "ULF"),
    (3.0e-5, "VLF"),
    (3.0e-4, "LF"),
    (3.0e-3, "MF"),
    (0.03, "HF"),
    (0.3, "VHF"),
    (3.0, "UHF"),
    (30.0, "SHF"),
    (300.0, "EHF"),
    (3000.0, "THF"),
];

fn lookup_upper(
    freq_ghz: f64,
    table: &[(f64, &'static str)],
    inclusive: bool,
    fallback: &'static str,
) -> &'static str {
    for &(hi, label) in table {
        let matched = if inclusive {
            freq_ghz <= hi
        } else {
            freq_ghz < hi
        };
        if matched {
            return label;
        }
    }
    fallback
}

/// Compute free-space wavelength, wave period, IEEE radar band, and ITU band.
pub fn band_info(input: BandInput) -> Result<BandResult, BandError> {
    input.validate()?;
    let f = input.freq_ghz;
    let ieee_tail = if f <= 300.0 { "mm" } else { "above-mm" };
    Ok(BandResult {
        wavelength_m: SPEED_OF_LIGHT / (f * 1.0e9),
        period_ns: 1.0 / f,
        ieee_band: lookup_upper(f, IEEE_BANDS, false, ieee_tail),
        itu_band: lookup_upper(f, ITU_BANDS, true, "above-THF"),
    })
}
