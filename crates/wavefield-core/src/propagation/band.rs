//! RF band classifier, free-space wavelength, and period solver.

use std::{error::Error, fmt};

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
