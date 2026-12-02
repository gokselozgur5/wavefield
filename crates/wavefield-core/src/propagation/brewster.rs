//! Dielectric interface Brewster polarization and critical TIR angle solver.

use std::{error::Error, fmt};

/// Validation errors for dielectric interface Brewster angle calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrewsterError {
    /// Incident medium relative permittivity is non-finite or strictly less than 1.0.
    InvalidEr1,
    /// Transmitted medium relative permittivity is non-finite or strictly less than 1.0.
    InvalidEr2,
}

impl fmt::Display for BrewsterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidEr1 => "er1 must be finite and >= 1.0",
            Self::InvalidEr2 => "er2 must be finite and >= 1.0",
        };
        f.write_str(msg)
    }
}

impl Error for BrewsterError {}
