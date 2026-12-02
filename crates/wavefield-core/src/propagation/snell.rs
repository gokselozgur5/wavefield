//! Dielectric interface Snell refraction and Fresnel reflection coefficient solver.

use std::{error::Error, fmt};

/// Validation errors for dielectric interface Snell refraction calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SnellError {
    /// Incident medium relative permittivity is non-finite or strictly less than 1.0.
    InvalidEr1,
    /// Transmitted medium relative permittivity is non-finite or strictly less than 1.0.
    InvalidEr2,
    /// Angle of incidence is non-finite or outside `[0.0, 90.0]` degrees.
    InvalidIncidentDeg,
}

impl fmt::Display for SnellError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidEr1 => "er1 must be finite and >= 1.0",
            Self::InvalidEr2 => "er2 must be finite and >= 1.0",
            Self::InvalidIncidentDeg => "incident_deg must be finite and in [0.0, 90.0]",
        };
        f.write_str(msg)
    }
}

impl Error for SnellError {}
