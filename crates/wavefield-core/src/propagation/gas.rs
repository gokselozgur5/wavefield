//! ITU-R P.676 atmospheric oxygen and water-vapor attenuation solver.

use std::{error::Error, fmt};

/// Input parameters for ITU-R P.676 atmospheric gas attenuation evaluation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GasInput {
    /// Carrier frequency in GHz (must be finite and positive).
    pub freq_ghz: f64,
    /// Propagation path distance in km (must be finite and positive).
    pub dist_km: f64,
    /// Water-vapor density in g/m^3 (must be finite and non-negative).
    pub water_vapor_g_m3: f64,
}

/// Computed specific oxygen, water-vapor, combined attenuation, and total path loss.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GasResult {
    /// Specific dry-air oxygen attenuation in dB/km.
    pub oxygen_db_per_km: f64,
    /// Specific water-vapor attenuation in dB/km.
    pub water_vapor_db_per_km: f64,
    /// Combined specific gaseous attenuation in dB/km.
    pub specific_db_per_km: f64,
    /// Total path gaseous attenuation in dB (`specific_db_per_km * dist_km`).
    pub total_loss_db: f64,
}

/// Validation errors for atmospheric gas attenuation calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GasError {
    /// Carrier frequency is non-finite or not strictly positive.
    InvalidFrequency,
    /// Path distance is non-finite or not strictly positive.
    InvalidDistance,
    /// Water-vapor density is non-finite or negative.
    InvalidWaterVapor,
}

impl fmt::Display for GasError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidFrequency => "frequency must be finite and positive",
            Self::InvalidDistance => "distance must be finite and positive",
            Self::InvalidWaterVapor => "water vapor density must be finite and non-negative",
        };
        f.write_str(msg)
    }
}

impl Error for GasError {}

fn check_positive(v: f64, err: GasError) -> Result<(), GasError> {
    if v.is_finite() && v > 0.0 {
        Ok(())
    } else {
        Err(err)
    }
}

impl GasInput {
    /// Validate finite positive `freq_ghz` and `dist_km`, and finite non-negative `water_vapor_g_m3`.
    pub fn validate(self) -> Result<(), GasError> {
        check_positive(self.freq_ghz, GasError::InvalidFrequency)?;
        check_positive(self.dist_km, GasError::InvalidDistance)?;
        if !self.water_vapor_g_m3.is_finite() || self.water_vapor_g_m3 < 0.0 {
            return Err(GasError::InvalidWaterVapor);
        }
        Ok(())
    }
}

fn log_quad(f: f64, a: (f64, f64), b: (f64, f64), c: (f64, f64)) -> f64 {
    let t = |p: (f64, f64), q: (f64, f64), r: (f64, f64)| {
        p.1.ln() * (f - q.0) * (f - r.0) / ((p.0 - q.0) * (p.0 - r.0))
    };
    (t(a, b, c) + t(b, a, c) + t(c, a, b)).exp()
}

fn gamma_o(f: f64) -> f64 {
    if f <= 54.0 {
        (7.2 / (f * f + 0.34) + 0.62 / ((54.0 - f).powf(1.16) + 0.83)) * f * f * 1e-3
    } else if f <= 60.0 {
        log_quad(f, (54.0, 2.192), (58.0, 12.59), (60.0, 15.0))
    } else if f <= 62.0 {
        15.0 + (14.28 - 15.0) * (f - 60.0) * 0.5
    } else if f <= 66.0 {
        log_quad(f, (62.0, 14.28), (64.0, 6.819), (66.0, 1.908))
    } else if f <= 120.0 {
        let w = 0.502 * (1.0 - 0.0163 * (f - 66.0)) / ((f - 66.0).powf(1.4346) + 1.15);
        (3.02e-4 + 0.283 / ((f - 118.75).powi(2) + 2.91) + w) * f * f * 1e-3
    } else {
        let b = 3.02e-4 / (1.0 + 1.9e-5 * f.powf(1.5)) + 0.283 / ((f - 118.75).powi(2) + 2.91);
        (b * f * f * 1e-3 - 0.00306).max(0.0)
    }
}

fn shape(f: f64, fi: f64) -> f64 {
    1.0 + ((f - fi) / (f + fi)).powi(2)
}

const WV_LINES: [(f64, f64, f64, f64); 8] = [
    (22.235, 3.98, 9.42, 22.0),
    (183.310, 11.96, 11.14, 0.0),
    (321.226, 0.081, 6.29, 0.0),
    (325.153, 3.660, 9.22, 0.0),
    (380.0, 25.37, 0.0, 0.0),
    (448.0, 17.40, 0.0, 0.0),
    (557.0, 844.6, 0.0, 557.0),
    (752.0, 290.0, 0.0, 752.0),
];

fn gamma_w(f: f64, rho: f64) -> f64 {
    if rho == 0.0 {
        return 0.0;
    }
    let (e1, e2) = (0.955 + 0.006 * rho, 0.735 + 0.0353 * rho);
    let sum: f64 = WV_LINES
        .iter()
        .map(|&(fi, a, c, g)| {
            let sf = if g > 0.0 { shape(f, g) } else { 1.0 };
            a * e1 * sf / ((f - fi).powi(2) + c * e1 * e1)
        })
        .sum();
    let far = 8.3328e4 * e2 * shape(f, 1780.0) / (f - 1780.0).powi(2);
    (sum + far) * f * f * rho * 1e-4
}

/// Compute ITU-R P.676 specific atmospheric gas attenuation and total path loss.
pub fn gas_attenuation(input: GasInput) -> Result<GasResult, GasError> {
    input.validate()?;
    let f = input.freq_ghz.min(350.0);
    let oxygen_db_per_km = gamma_o(f);
    let water_vapor_db_per_km = gamma_w(f, input.water_vapor_g_m3);
    let specific_db_per_km = oxygen_db_per_km + water_vapor_db_per_km;
    let total_loss_db = specific_db_per_km * input.dist_km;
    Ok(GasResult {
        oxygen_db_per_km,
        water_vapor_db_per_km,
        specific_db_per_km,
        total_loss_db,
    })
}
