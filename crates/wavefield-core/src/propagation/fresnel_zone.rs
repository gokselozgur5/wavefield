//! N-th Fresnel zone radius, 60% clearance, and Earth-bulge path profiling solver.

use std::{error::Error, fmt};

/// Validation errors for Fresnel zone and Earth-bulge calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FresnelZoneError {
    /// Carrier frequency in GHz is non-finite or not strictly positive.
    InvalidFrequency,
    /// Transmitter-to-point distance in km is non-finite or not strictly positive.
    InvalidD1,
    /// Point-to-receiver distance in km is non-finite or not strictly positive.
    InvalidD2,
    /// Fresnel zone index is zero (must be >= 1).
    InvalidZone,
    /// Effective Earth radius k-factor is non-finite or not strictly positive.
    InvalidKFactor,
}

impl fmt::Display for FresnelZoneError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidFrequency => "frequency must be finite and positive",
            Self::InvalidD1 => "d1 distance must be finite and positive",
            Self::InvalidD2 => "d2 distance must be finite and positive",
            Self::InvalidZone => "Fresnel zone index must be at least 1",
            Self::InvalidKFactor => "k-factor must be finite and positive",
        };
        f.write_str(msg)
    }
}

impl Error for FresnelZoneError {}
