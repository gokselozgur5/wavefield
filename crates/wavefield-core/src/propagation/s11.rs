//! Passive S11 return-loss, reflection coefficient, VSWR, and power-transfer solver.

use std::{error::Error, fmt};

/// Validation errors for S11 return-loss and power-transfer calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum S11Error {
    /// S11 magnitude in dB is non-finite or strictly greater than 0.0.
    InvalidS11Db,
}

impl fmt::Display for S11Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidS11Db => "s11_db must be finite and <= 0.0",
        };
        f.write_str(msg)
    }
}

impl Error for S11Error {}
