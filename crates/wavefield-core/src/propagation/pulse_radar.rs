//! Pulsed radar timing, unambiguous range/Doppler, and average power solver.

use crate::materials::SPEED_OF_LIGHT;
use std::{error::Error, fmt};

/// Validation errors for pulsed radar timing and power calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PulseRadarError {
    /// Carrier frequency in GHz is non-finite or not strictly positive.
    InvalidFrequency,
    /// Pulse repetition frequency in Hz is non-finite or not strictly positive.
    InvalidPrf,
    /// Pulse width in microseconds is non-finite or not strictly positive.
    InvalidPulseWidth,
    /// Peak transmit power in Watts is non-finite or not strictly positive.
    InvalidPeakPower,
    /// Duty cycle exceeds unity (`pulse_width_us * 1e-6 * prf_hz > 1.0`).
    DutyCycleExceedsUnity,
}

impl fmt::Display for PulseRadarError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidFrequency => "frequency must be finite and positive",
            Self::InvalidPrf => "PRF must be finite and positive",
            Self::InvalidPulseWidth => "pulse width must be finite and positive",
            Self::InvalidPeakPower => "peak power must be finite and positive",
            Self::DutyCycleExceedsUnity => "duty cycle must not exceed 1.0",
        };
        f.write_str(msg)
    }
}

impl Error for PulseRadarError {}

/// Input parameters for pulsed radar timing, ambiguity, and power calculations.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PulseRadarInput {
    /// Carrier frequency in GHz (must be finite and positive).
    pub freq_ghz: f64,
    /// Pulse repetition frequency in Hz (must be finite and positive).
    pub prf_hz: f64,
    /// Pulse width in microseconds (must be finite and positive).
    pub pulse_width_us: f64,
    /// Peak transmit power in Watts (must be finite and positive).
    pub peak_power_w: f64,
}

/// Computed pulsed radar timing, ambiguity, duty cycle, and average power metrics.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PulseRadarResult {
    /// Free-space carrier wavelength in meters (`c / f`).
    pub wavelength_m: f64,
    /// Pulse repetition interval in microseconds (`1e6 / prf_hz`).
    pub pri_us: f64,
    /// Maximum unambiguous slant range in kilometers (`c / (2 * prf_hz * 1000)`).
    pub unambiguous_range_km: f64,
    /// Maximum unambiguous radial Doppler velocity in m/s (`lambda * prf_hz / 4`).
    pub unambiguous_velocity_mps: f64,
    /// Transmit duty cycle ratio (`pulse_width_us * 1e-6 * prf_hz`).
    pub duty_cycle: f64,
    /// Average transmit power in Watts (`peak_power_w * duty_cycle`).
    pub avg_power_w: f64,
}

fn check_positive(v: f64, err: PulseRadarError) -> Result<(), PulseRadarError> {
    if v.is_finite() && v > 0.0 {
        Ok(())
    } else {
        Err(err)
    }
}

fn compute_duty_cycle(pulse_width_us: f64, prf_hz: f64) -> f64 {
    let pulse_width_s = pulse_width_us * 1.0e-6;
    if pulse_width_s >= f64::MIN_POSITIVE {
        pulse_width_s * prf_hz
    } else {
        (pulse_width_us * prf_hz) * 1.0e-6
    }
}

impl PulseRadarInput {
    /// Validate positive finite inputs and ensure duty cycle does not exceed unity.
    pub fn validate(self) -> Result<(), PulseRadarError> {
        check_positive(self.freq_ghz, PulseRadarError::InvalidFrequency)?;
        check_positive(self.prf_hz, PulseRadarError::InvalidPrf)?;
        check_positive(self.pulse_width_us, PulseRadarError::InvalidPulseWidth)?;
        check_positive(self.peak_power_w, PulseRadarError::InvalidPeakPower)?;
        if compute_duty_cycle(self.pulse_width_us, self.prf_hz) <= 1.0 {
            Ok(())
        } else {
            Err(PulseRadarError::DutyCycleExceedsUnity)
        }
    }
}

fn wavelength_m(freq_ghz: f64) -> f64 {
    let freq_hz = freq_ghz * 1.0e9;
    if freq_hz.is_finite() {
        SPEED_OF_LIGHT / freq_hz
    } else {
        (SPEED_OF_LIGHT / freq_ghz) * 1.0e-9
    }
}

/// Compute pulsed radar timing, unambiguous range/Doppler velocity, duty cycle, and average power.
pub fn pulse_radar(input: PulseRadarInput) -> Result<PulseRadarResult, PulseRadarError> {
    input.validate()?;
    let wavelength_m = wavelength_m(input.freq_ghz);
    let pri_us = 1.0e6 / input.prf_hz;
    let two_prf = 2.0 * input.prf_hz;
    let unambiguous_range_km = if two_prf.is_finite() {
        (SPEED_OF_LIGHT / two_prf) / 1000.0
    } else {
        (SPEED_OF_LIGHT / 2000.0) / input.prf_hz
    };
    let lam_prf = wavelength_m * input.prf_hz;
    let unambiguous_velocity_mps = if lam_prf.is_finite() && wavelength_m >= f64::MIN_POSITIVE {
        lam_prf / 4.0
    } else if lam_prf.is_finite() {
        (SPEED_OF_LIGHT / 4.0) * (input.prf_hz / input.freq_ghz) * 1.0e-9
    } else {
        (wavelength_m / 4.0) * input.prf_hz
    };
    let duty_cycle = compute_duty_cycle(input.pulse_width_us, input.prf_hz);
    let avg_power_w = input.peak_power_w * duty_cycle;
    Ok(PulseRadarResult {
        wavelength_m,
        pri_us,
        unambiguous_range_km,
        unambiguous_velocity_mps,
        duty_cycle,
        avg_power_w,
    })
}
