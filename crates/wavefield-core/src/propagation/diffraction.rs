//! ITU-R P.526 single knife-edge diffraction loss solver.

use std::{error::Error, fmt};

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
