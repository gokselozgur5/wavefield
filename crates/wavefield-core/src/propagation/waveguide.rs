//! Rectangular waveguide TE10 cutoff frequency, guide wavelength, and wave impedance solver.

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
