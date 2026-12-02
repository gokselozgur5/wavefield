//! Spherical-Earth slant range, elevation angle, and round-trip delay solver.

use std::{error::Error, fmt};

/// Validation errors for spherical-Earth slant-range calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlantError {
    /// Target altitude is non-finite or not strictly positive.
    InvalidAltitude,
    /// Ground range is non-finite or negative.
    InvalidGroundRange,
}

impl fmt::Display for SlantError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidAltitude => "altitude must be finite and positive",
            Self::InvalidGroundRange => "ground range must be finite and non-negative",
        };
        f.write_str(msg)
    }
}

impl Error for SlantError {}
