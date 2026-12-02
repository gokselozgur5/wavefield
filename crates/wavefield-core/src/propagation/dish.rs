//! Parabolic dish antenna gain and half-power beamwidth solver.

use std::{error::Error, fmt};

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
