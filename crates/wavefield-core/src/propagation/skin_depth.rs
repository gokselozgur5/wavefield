//! Electromagnetic skin depth and conductor surface resistance solver.

use std::{error::Error, fmt};

/// Validation errors for electromagnetic skin depth calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkinDepthError {
    /// Carrier frequency is non-finite or not strictly positive.
    InvalidFrequency,
    /// Electrical conductivity is non-finite or not strictly positive.
    InvalidConductivity,
    /// Relative magnetic permeability is non-finite or not strictly positive.
    InvalidPermeability,
}

impl fmt::Display for SkinDepthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidFrequency => "frequency must be finite and positive",
            Self::InvalidConductivity => "conductivity must be finite and positive",
            Self::InvalidPermeability => "relative permeability must be finite and positive",
        };
        f.write_str(msg)
    }
}

impl Error for SkinDepthError {}
