//! Friis cascaded RF stage gain, noise figure, and noise temperature solver.

use std::{error::Error, fmt};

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
