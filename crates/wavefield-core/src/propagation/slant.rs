//! Spherical-Earth slant range, elevation angle, and round-trip delay solver.

use std::{error::Error, fmt};

/// Input parameters for spherical-Earth slant-range and elevation-angle calculation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SlantInput {
    /// Target altitude above spherical Earth surface in kilometers (must be finite and positive).
    pub altitude_km: f64,
    /// Great-circle surface ground range in kilometers (must be finite and non-negative).
    pub ground_range_km: f64,
}

/// Computed spherical-Earth slant range, elevation angle, round-trip delay, and visibility.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SlantResult {
    /// Straight-line Euclidean slant distance in kilometers.
    pub slant_range_km: f64,
    /// Elevation angle above the local tangent horizon in degrees (`[-90, 90]`).
    pub elevation_deg: f64,
    /// Two-way free-space electromagnetic round-trip delay in milliseconds.
    pub round_trip_delay_ms: f64,
    /// Whether the target is geometrically on or above the local horizon (`elevation_deg >= 0`).
    pub above_horizon: bool,
}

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

impl SlantInput {
    /// Validate finite positive `altitude_km` and finite non-negative `ground_range_km`.
    pub fn validate(self) -> Result<(), SlantError> {
        if !self.altitude_km.is_finite() || self.altitude_km <= 0.0 {
            return Err(SlantError::InvalidAltitude);
        }
        if !self.ground_range_km.is_finite() || self.ground_range_km < 0.0 {
            return Err(SlantError::InvalidGroundRange);
        }
        Ok(())
    }
}
