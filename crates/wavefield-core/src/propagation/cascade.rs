//! Friis cascaded RF stage gain, noise figure, and noise temperature solver.

use std::{error::Error, fmt};

/// Single RF stage parameters for Friis cascaded noise figure analysis.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CascadeStage {
    /// Stage power gain in dB (must be finite; negative values represent loss).
    pub gain_db: f64,
    /// Stage noise figure in dB (must be finite and non-negative).
    pub nf_db: f64,
}

/// Computed Friis cascade gain, linear noise factor, noise figure, and noise temperature.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CascadeResult {
    /// Cumulative cascade power gain in dB (sum of stage gains).
    pub total_gain_db: f64,
    /// Total linear noise factor `F_total` (`>= 1.0`).
    pub total_noise_factor: f64,
    /// Total cascade noise figure in dB (`10 * log10(F_total)`).
    pub total_nf_db: f64,
    /// Equivalent input noise temperature in Kelvin (`290.0 * (F_total - 1.0)`).
    pub equivalent_temp_k: f64,
}

/// Validation errors for Friis cascaded RF chain calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CascadeError {
    /// No RF stages were provided.
    EmptyStages,
    /// A stage power gain in dB is non-finite.
    NonFiniteGain,
    /// A stage noise figure in dB is negative or non-finite.
    InvalidNoiseFigure,
}

impl fmt::Display for CascadeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::EmptyStages => "stages must not be empty",
            Self::NonFiniteGain => "stage gain must be finite",
            Self::InvalidNoiseFigure => "stage noise figure must be finite and non-negative",
        };
        f.write_str(msg)
    }
}

impl Error for CascadeError {}

impl CascadeStage {
    /// Validate finite `gain_db` and finite non-negative `nf_db`.
    pub fn validate(self) -> Result<(), CascadeError> {
        if !self.gain_db.is_finite() {
            return Err(CascadeError::NonFiniteGain);
        }
        if !self.nf_db.is_finite() || self.nf_db < 0.0 {
            return Err(CascadeError::InvalidNoiseFigure);
        }
        Ok(())
    }
}
