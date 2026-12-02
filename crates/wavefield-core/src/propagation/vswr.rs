//! Transmission line VSWR, reflection coefficient, and mismatch loss solver.

use std::{error::Error, fmt};

/// Validation errors for VSWR impedance mismatch calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VswrError {
    /// Voltage standing wave ratio is non-finite or strictly less than 1.0.
    InvalidVswr,
}

impl fmt::Display for VswrError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidVswr => "vswr must be finite and >= 1.0",
        };
        f.write_str(msg)
    }
}

impl Error for VswrError {}
