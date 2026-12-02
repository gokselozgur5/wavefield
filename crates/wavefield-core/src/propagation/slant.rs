//! Spherical-Earth slant range, elevation angle, and round-trip delay solver.

use crate::materials::SPEED_OF_LIGHT;
use std::{error::Error, fmt};

/// Mean spherical Earth radius in kilometers.
pub const EARTH_RADIUS_KM: f64 = 6371.0;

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

fn clean_zero(v: f64) -> f64 {
    if v == 0.0 {
        0.0
    } else {
        v
    }
}

/// Compute spherical-Earth slant range, elevation angle, round-trip delay, and horizon status.
pub fn slant_range(input: SlantInput) -> Result<SlantResult, SlantError> {
    input.validate()?;
    let r_target = EARTH_RADIUS_KM + input.altitude_km;
    let theta = input.ground_range_km / EARTH_RADIUS_KM;
    let sin_half = (0.5 * theta).sin();
    let chord_term = 2.0 * EARTH_RADIUS_KM.sqrt() * r_target.sqrt() * sin_half.abs();
    let slant_range_km = input.altitude_km.hypot(chord_term);
    let vertical_km = input.altitude_km - 2.0 * r_target * (sin_half * sin_half);
    let horizontal_km = r_target * theta.sin().abs();
    let elevation_deg = clean_zero(vertical_km.atan2(horizontal_km).to_degrees());
    let round_trip_delay_ms = slant_range_km * (2.0e6 / SPEED_OF_LIGHT);

    Ok(SlantResult {
        slant_range_km,
        elevation_deg,
        round_trip_delay_ms,
        above_horizon: elevation_deg >= 0.0,
    })
}
