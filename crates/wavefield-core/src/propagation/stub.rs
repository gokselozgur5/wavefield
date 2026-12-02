//! Single shunt open-stub transmission line impedance matching solver.

use std::{error::Error, f64::consts::TAU, fmt};

/// Validation errors for single shunt open-stub impedance matching calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StubError {
    /// Load resistance in Ohms is non-finite or not strictly positive.
    InvalidLoadResistance,
    /// Load reactance in Ohms is non-finite.
    NonFiniteLoadReactance,
    /// Characteristic line impedance in Ohms is non-finite or not strictly positive.
    InvalidCharacteristicImpedance,
}

impl fmt::Display for StubError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidLoadResistance => "load resistance must be finite and positive",
            Self::NonFiniteLoadReactance => "load reactance must be finite",
            Self::InvalidCharacteristicImpedance => {
                "characteristic impedance must be finite and positive"
            }
        };
        f.write_str(msg)
    }
}

impl Error for StubError {}

/// Input parameters for single shunt open-stub transmission line matching.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StubInput {
    /// Load resistance in Ohms (must be finite and positive).
    pub r_load_ohm: f64,
    /// Load reactance in Ohms (must be finite).
    pub x_load_ohm: f64,
    /// Transmission line characteristic impedance in Ohms (must be finite and positive).
    pub z0_ohm: f64,
}

/// Computed electrical distance from load and open-stub length in wavelengths.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StubResult {
    /// Shortest electrical distance from load to stub in wavelengths (`[0, 0.5)`).
    pub d_lambda: f64,
    /// Open-circuited shunt stub electrical length in wavelengths (`[0, 0.5)`).
    pub open_stub_lambda: f64,
}

impl StubInput {
    /// Validate finite positive `r_load_ohm` and `z0_ohm`, and finite `x_load_ohm`.
    pub fn validate(self) -> Result<(), StubError> {
        if !self.r_load_ohm.is_finite() || self.r_load_ohm <= 0.0 {
            return Err(StubError::InvalidLoadResistance);
        }
        if !self.x_load_ohm.is_finite() {
            return Err(StubError::NonFiniteLoadReactance);
        }
        if !self.z0_ohm.is_finite() || self.z0_ohm <= 0.0 {
            return Err(StubError::InvalidCharacteristicImpedance);
        }
        Ok(())
    }
}

/// Compute single shunt open-stub matching distance and stub length in wavelengths.
pub fn shunt_stub_match(input: StubInput) -> Result<StubResult, StubError> {
    input.validate()?;
    let wrap = |w: f64| match w.rem_euclid(0.5) {
        v if v >= 0.5 || v == 0.0 => 0.0,
        v => v,
    };
    let to_d = |t: f64| t.atan() / TAU + if t < 0.0 { 0.5 } else { 0.0 };
    let m = input
        .r_load_ohm
        .max(input.x_load_ohm.abs())
        .max(input.z0_ohm);
    let (rt, xt, zt) = (input.r_load_ohm / m, input.x_load_ohm / m, input.z0_ohm / m);
    if zt == 0.0 {
        return Ok(StubResult {
            d_lambda: 0.25,
            open_stub_lambda: 0.25,
        });
    }
    if rt == 0.0 {
        let t = if xt == 0.0 { 0.0 } else { -xt / zt };
        return Ok(StubResult {
            d_lambda: wrap(to_d(t)),
            open_stub_lambda: 0.25,
        });
    }
    let (diff, dist) = (rt - zt, (rt - zt).hypot(xt));
    if dist == 0.0 {
        return Ok(StubResult {
            d_lambda: 0.0,
            open_stub_lambda: 0.0,
        });
    }
    let denom_sqrt = rt.sqrt() * zt.sqrt();
    let b_mag = if denom_sqrt == 0.0 {
        f64::INFINITY
    } else {
        dist / denom_sqrt
    };
    let (a, c) = (zt * diff, rt * (-diff) - xt * xt);
    let (dp, dm) = if a == 0.0 {
        let d2 = to_d(-xt / (2.0 * zt));
        if xt > 0.0 {
            (0.25, d2)
        } else {
            (d2, 0.25)
        }
    } else {
        let s = denom_sqrt * dist;
        let k = if xt >= 0.0 { xt * zt + s } else { xt * zt - s };
        let (tp, tm) = if k == 0.0 {
            let v = (rt / zt).sqrt().copysign(diff);
            (v, -v)
        } else if xt >= 0.0 {
            (k / a, c / k)
        } else {
            (c / k, k / a)
        };
        (to_d(tp), to_d(tm))
    };
    let q = if b_mag <= 1.0 {
        b_mag.atan() / TAU
    } else {
        0.25 - (1.0 / b_mag).atan() / TAU
    };
    let (d, l) = if dm <= dp { (dm, q) } else { (dp, 0.5 - q) };
    Ok(StubResult {
        d_lambda: wrap(d),
        open_stub_lambda: wrap(l),
    })
}
