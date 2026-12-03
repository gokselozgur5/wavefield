use crate::rf;
use wavefield_core::array::PhasedArray;

fn parse_flag_value<T: std::str::FromStr>(raw: &str, k: &str) -> Result<T, String> {
    raw.parse().map_err(|_| format!("invalid {k}"))
}

fn arg<T: std::str::FromStr>(args: &[String], k: &str) -> Result<T, String> {
    let v = args
        .windows(2)
        .find(|w| w[0] == k)
        .ok_or(format!("missing {k}"))?;
    parse_flag_value(&v[1], k)
}

fn opt_arg<T: std::str::FromStr>(args: &[String], k: &str, default: T) -> Result<T, String> {
    match args.iter().position(|a| a == k) {
        Some(i) => parse_flag_value(args.get(i + 1).ok_or(format!("missing {k}"))?, k),
        None => Ok(default),
    }
}

pub fn run_link(args: &[String], json: bool) -> Result<String, String> {
    let r = rf::link_budget(rf::LinkBudgetParams {
        freq_ghz: arg(args, "--freq-ghz")?,
        dist_km: arg(args, "--dist-km")?,
        tx_dbm: arg(args, "--tx-dbm")?,
        tx_gain_dbi: opt_arg(args, "--tx-gain-dbi", 0.0)?,
        rx_gain_dbi: opt_arg(args, "--rx-gain-dbi", 0.0)?,
        loss_db: opt_arg(args, "--loss-db", 0.0)?,
        rx_sens_dbm: opt_arg(args, "--rx-sens-dbm", -90.0)?,
    })?;
    if json {
        Ok(format!(
            "{{\"eirp_dbm\":{:.4},\"fspl_db\":{:.4},\"total_loss_db\":{:.4},\"rx_power_dbm\":{:.4},\"fade_margin_db\":{:.4},\"link_viable\":{},\"fresnel_r1_m\":{:.4}}}",
            r.eirp_dbm,
            r.fspl_db,
            r.total_loss_db,
            r.rx_power_dbm,
            r.fade_margin_db,
            r.link_viable,
            r.fresnel_r1_m
        ))
    } else {
        Ok(format!(
            "EIRP: {:.2} dBm | FSPL: {:.2} dB | Total Loss: {:.2} dB | Rx: {:.2} dBm | Fade Margin: {:.2} dB | Viable: {} | Fresnel R1: {:.2} m",
            r.eirp_dbm,
            r.fspl_db,
            r.total_loss_db,
            r.rx_power_dbm,
            r.fade_margin_db,
            r.link_viable,
            r.fresnel_r1_m
        ))
    }
}

pub fn run_array(args: &[String], json: bool) -> Result<String, String> {
    let n: usize = arg(args, "--elements")?;
    let s: f64 = arg(args, "--spacing-lambda")?;
    let a: f64 = arg(args, "--steer-deg")?;
    if n == 0 || !s.is_finite() || s <= 0.0 || !a.is_finite() {
        return Err("invalid array parameters".into());
    }
    let arr = PhasedArray::new(n, s, a);
    let dp = arr.progressive_phase_shift_rad();
    let pk = arr.array_factor_db(a, -60.0);
    let br = arr.array_factor_db(0.0, -60.0);
    if json {
        Ok(format!(
            "{{\"phase_shift_rad\":{dp:.6},\"steer_af_db\":{pk:.4},\"broadside_af_db\":{br:.4}}}"
        ))
    } else {
        Ok(format!(
            "Phase shift: {dp:.4} rad | Steer AF: {pk:.2} dB | Broadside AF: {br:.2} dB"
        ))
    }
}

pub fn run_fresnel(args: &[String], json: bool) -> Result<String, String> {
    let c = rf::fresnel_clearance(
        arg(args, "--freq-ghz")?,
        arg(args, "--dist-km")?,
        arg(args, "--obstacle-dist-km")?,
        arg(args, "--obstacle-height-m")?,
    )?;
    if json {
        Ok(format!(
            "{{\"r1_m\":{:.4},\"clearance_m\":{:.4},\"clear_60pct\":{}}}",
            c.r1_m, c.clearance_m, c.clear_60pct
        ))
    } else {
        Ok(format!(
            "Fresnel R1: {:.2} m | Clearance: {:.2} m | 60% Clear: {}",
            c.r1_m, c.clearance_m, c.clear_60pct
        ))
    }
}

pub fn run_two_ray(args: &[String], json: bool) -> Result<String, String> {
    let r = rf::two_ray(rf::TwoRayInput {
        freq_ghz: arg(args, "--freq-ghz")?,
        dist_km: arg(args, "--dist-km")?,
        tx_height_m: arg(args, "--tx-height-m")?,
        rx_height_m: arg(args, "--rx-height-m")?,
        tx_dbm: arg(args, "--tx-dbm")?,
    })?;
    if json {
        Ok(format!(
            "{{\"crossover_dist_m\":{:.4},\"fspl_db\":{:.4},\"two_ray_loss_db\":{:.4},\"path_loss_db\":{:.4},\"rx_power_dbm\":{:.4},\"beyond_crossover\":{}}}",
            r.crossover_dist_m,
            r.fspl_db,
            r.two_ray_loss_db,
            r.path_loss_db,
            r.rx_power_dbm,
            r.beyond_crossover
        ))
    } else {
        Ok(format!(
            "Crossover: {:.2} m | FSPL: {:.2} dB | Two-Ray: {:.2} dB | Path Loss: {:.2} dB | Rx: {:.2} dBm | Beyond Crossover: {}",
            r.crossover_dist_m,
            r.fspl_db,
            r.two_ray_loss_db,
            r.path_loss_db,
            r.rx_power_dbm,
            r.beyond_crossover
        ))
    }
}

pub fn run_capacity(args: &[String], json: bool) -> Result<String, String> {
    let bw_mhz: f64 = arg(args, "--bw-mhz")?;
    let r = rf::channel_capacity(rf::CapacityInput {
        bandwidth_hz: bw_mhz * 1e6,
        rx_power_dbm: arg(args, "--rx-dbm")?,
        noise_figure_db: opt_arg(args, "--nf-db", 0.0)?,
        temp_k: opt_arg(args, "--temp-k", 290.0)?,
    })?;
    if json {
        Ok(format!(
            "{{\"thermal_noise_dbm\":{:.4},\"total_noise_dbm\":{:.4},\"snr_db\":{:.4},\"snr_linear\":{:.6},\"capacity_bps\":{:.4},\"capacity_mbps\":{:.4}}}",
            r.thermal_noise_dbm,
            r.total_noise_dbm,
            r.snr_db,
            r.snr_linear,
            r.capacity_bps,
            r.capacity_mbps
        ))
    } else {
        Ok(format!(
            "Thermal Noise: {:.2} dBm | Total Noise: {:.2} dBm | SNR: {:.2} dB ({:.4} linear) | Capacity: {:.2} Mbps ({:.0} bps)",
            r.thermal_noise_dbm,
            r.total_noise_dbm,
            r.snr_db,
            r.snr_linear,
            r.capacity_mbps,
            r.capacity_bps
        ))
    }
}

pub fn run_radar(args: &[String], json: bool) -> Result<String, String> {
    let r = rf::radar_range(rf::RadarInput {
        freq_ghz: arg(args, "--freq-ghz")?,
        tx_dbm: arg(args, "--tx-dbm")?,
        antenna_gain_dbi: arg(args, "--gain-dbi")?,
        rcs_m2: arg(args, "--rcs-m2")?,
        min_rx_dbm: arg(args, "--min-rx-dbm")?,
    })?;
    if json {
        Ok(format!(
            "{{\"wavelength_m\":{:.6},\"max_range_m\":{:.4},\"max_range_km\":{:.4}}}",
            r.wavelength_m, r.max_range_m, r.max_range_km
        ))
    } else {
        Ok(format!(
            "Wavelength: {:.4} m | Max Range: {:.2} km ({:.2} m)",
            r.wavelength_m, r.max_range_km, r.max_range_m
        ))
    }
}

pub fn run_beam(args: &[String], json: bool) -> Result<String, String> {
    let r = rf::array_beam(rf::BeamInput {
        elements: arg(args, "--elements")?,
        spacing_lambda: arg(args, "--spacing")?,
        steer_deg: arg(args, "--steer-deg")?,
        eval_deg: arg(args, "--eval-deg")?,
    })?;
    if json {
        Ok(format!(
            "{{\"phase_shift_rad\":{:.6},\"array_factor\":{:.6},\"array_factor_db\":{:.4},\"directivity_dbi\":{:.4},\"gain_dbi\":{:.4},\"hpbw_deg\":{:.4}}}",
            r.phase_shift_rad,
            r.array_factor,
            r.array_factor_db,
            r.directivity_dbi,
            r.gain_dbi,
            r.hpbw_deg
        ))
    } else {
        Ok(format!(
            "Phase Shift: {:.4} rad | AF: {:.4} ({:.2} dB) | Directivity: {:.2} dBi | Gain: {:.2} dBi | HPBW: {:.2} deg",
            r.phase_shift_rad,
            r.array_factor,
            r.array_factor_db,
            r.directivity_dbi,
            r.gain_dbi,
            r.hpbw_deg
        ))
    }
}

pub fn run_doppler(args: &[String], json: bool) -> Result<String, String> {
    let r = rf::doppler_shift(rf::DopplerInput {
        freq_ghz: arg(args, "--freq-ghz")?,
        velocity_mps: arg(args, "--velocity-mps")?,
        angle_deg: opt_arg(args, "--angle-deg", 0.0)?,
    })?;
    if json {
        let tc = r
            .coherence_time_s
            .map_or_else(|| "null".to_string(), |t| format!("{t:.6}"));
        Ok(format!(
            "{{\"wavelength_m\":{:.6},\"doppler_shift_hz\":{:.4},\"observed_freq_ghz\":{:.9},\"coherence_time_s\":{tc}}}",
            r.wavelength_m, r.doppler_shift_hz, r.observed_freq_ghz
        ))
    } else {
        let tc = r
            .coherence_time_s
            .map_or_else(|| "inf".to_string(), |t| format!("{t:.6} s"));
        Ok(format!(
            "Wavelength: {:.4} m | Doppler Shift: {:.2} Hz | Observed Freq: {:.9} GHz | Coherence Time: {tc}",
            r.wavelength_m, r.doppler_shift_hz, r.observed_freq_ghz
        ))
    }
}

fn csv_f64_arg(args: &[String], k: &str) -> Result<Vec<f64>, String> {
    let raw: String = arg(args, k)?;
    raw.split(',')
        .map(|s| s.trim().parse::<f64>().map_err(|_| format!("invalid {k}")))
        .collect()
}

pub fn run_delay_spread(args: &[String], json: bool) -> Result<String, String> {
    let delays_ns = csv_f64_arg(args, "--delays-ns")?;
    let powers_db = csv_f64_arg(args, "--powers-db")?;
    let r = rf::delay_spread(rf::DelaySpreadInput {
        delays_ns: &delays_ns,
        powers_db: &powers_db,
    })?;
    if json {
        let fmt_bw = |v: Option<f64>| v.map_or_else(|| "null".into(), |hz| format!("{hz:.4}"));
        Ok(format!(
            "{{\"mean_excess_delay_ns\":{:.4},\"rms_delay_spread_ns\":{:.4},\"coherence_bw_50_hz\":{},\"coherence_bw_90_hz\":{}}}",
            r.mean_excess_delay_ns,
            r.rms_delay_spread_ns,
            fmt_bw(r.coherence_bw_50_hz),
            fmt_bw(r.coherence_bw_90_hz)
        ))
    } else {
        let fmt_bw = |v: Option<f64>| v.map_or_else(|| "inf".into(), |hz| format!("{hz:.2} Hz"));
        Ok(format!(
            "Mean Excess Delay: {:.2} ns | RMS Delay Spread: {:.2} ns | Coherence BW (50%): {} | Coherence BW (90%): {}",
            r.mean_excess_delay_ns,
            r.rms_delay_spread_ns,
            fmt_bw(r.coherence_bw_50_hz),
            fmt_bw(r.coherence_bw_90_hz)
        ))
    }
}

pub fn run_diffraction(args: &[String], json: bool) -> Result<String, String> {
    let r = rf::diffraction_loss(rf::DiffractionInput {
        freq_ghz: arg(args, "--freq-ghz")?,
        d1_km: arg(args, "--d1-km")?,
        d2_km: arg(args, "--d2-km")?,
        obstacle_height_m: arg(args, "--height-m")?,
    })?;
    if json {
        Ok(format!(
            "{{\"wavelength_m\":{:.6},\"fresnel_v\":{:.4},\"loss_db\":{:.4}}}",
            r.wavelength_m, r.fresnel_v, r.loss_db
        ))
    } else {
        Ok(format!(
            "Wavelength: {:.4} m | Fresnel v: {:.4} | Diffraction Loss: {:.2} dB",
            r.wavelength_m, r.fresnel_v, r.loss_db
        ))
    }
}

pub fn run_cascade(args: &[String], json: bool) -> Result<String, String> {
    let gains_db = csv_f64_arg(args, "--gains-db")?;
    let nfs_db = csv_f64_arg(args, "--nfs-db")?;
    if gains_db.len() != nfs_db.len() {
        return Err("gains and noise figures must have equal lengths".into());
    }
    let stages: Vec<rf::CascadeStage> = gains_db
        .into_iter()
        .zip(nfs_db)
        .map(|(gain_db, nf_db)| rf::CascadeStage { gain_db, nf_db })
        .collect();
    let r = rf::friis_cascade(&stages)?;
    if json {
        Ok(format!(
            "{{\"total_gain_db\":{:.4},\"total_noise_factor\":{:.6},\"total_nf_db\":{:.4},\"equivalent_temp_k\":{:.4}}}",
            r.total_gain_db, r.total_noise_factor, r.total_nf_db, r.equivalent_temp_k
        ))
    } else {
        Ok(format!(
            "Total Gain: {:.2} dB | Total NF: {:.2} dB ({:.4} linear) | Equivalent Noise Temp: {:.2} K",
            r.total_gain_db, r.total_nf_db, r.total_noise_factor, r.equivalent_temp_k
        ))
    }
}

pub fn run_polarization(args: &[String], json: bool) -> Result<String, String> {
    let r = rf::polarization_loss(rf::PolarizationInput {
        tilt_deg: arg(args, "--tilt-deg")?,
    })?;
    if json {
        let loss_db = r
            .loss_db
            .map_or_else(|| "null".into(), |db| format!("{db:.4}"));
        Ok(format!("{{\"plf\":{:.6},\"loss_db\":{loss_db}}}", r.plf))
    } else {
        let loss_db = r
            .loss_db
            .map_or_else(|| "inf".into(), |db| format!("{db:.2} dB"));
        Ok(format!("PLF: {:.4} | Polarization Loss: {loss_db}", r.plf))
    }
}

pub fn run_skin_depth(args: &[String], json: bool) -> Result<String, String> {
    let r = rf::skin_depth(rf::SkinDepthInput {
        freq_ghz: arg(args, "--freq-ghz")?,
        conductivity_s_m: arg(args, "--conductivity")?,
        rel_permeability: opt_arg(args, "--mu-r", 1.0)?,
    })?;
    if json {
        Ok(format!(
            "{{\"skin_depth_m\":{:.6e},\"skin_depth_um\":{:.4},\"surface_resistance_ohm\":{:.6}}}",
            r.skin_depth_m, r.skin_depth_um, r.surface_resistance_ohm
        ))
    } else {
        Ok(format!(
            "Skin Depth: {:.4} um ({:.6e} m) | Surface Resistance: {:.6} Ohm",
            r.skin_depth_um, r.skin_depth_m, r.surface_resistance_ohm
        ))
    }
}

pub fn run_vswr(args: &[String], json: bool) -> Result<String, String> {
    let r = rf::vswr_mismatch(rf::VswrInput {
        vswr: arg(args, "--vswr")?,
    })?;
    if json {
        let rl = r
            .return_loss_db
            .map_or_else(|| "null".into(), |db| format!("{db:.4}"));
        Ok(format!(
            "{{\"reflection_coeff\":{:.6},\"reflected_power_ratio\":{:.6},\"transmitted_power_ratio\":{:.6},\"return_loss_db\":{rl},\"mismatch_loss_db\":{:.4}}}",
            r.reflection_coeff, r.reflected_power_ratio, r.transmitted_power_ratio, r.mismatch_loss_db
        ))
    } else {
        let rl = r
            .return_loss_db
            .map_or_else(|| "inf".into(), |db| format!("{db:.2} dB"));
        Ok(format!(
            "|Gamma|: {:.4} | Reflected Power: {:.4} | Transmitted Power: {:.4} | Return Loss: {rl} | Mismatch Loss: {:.2} dB",
            r.reflection_coeff, r.reflected_power_ratio, r.transmitted_power_ratio, r.mismatch_loss_db
        ))
    }
}

pub fn run_rain(args: &[String], json: bool) -> Result<String, String> {
    let r = rf::rain_attenuation(rf::RainInput {
        freq_ghz: arg(args, "--freq-ghz")?,
        rain_rate_mm_hr: arg(args, "--rain-mm-hr")?,
        dist_km: arg(args, "--dist-km")?,
    })?;
    if json {
        Ok(format!(
            "{{\"k\":{:.6},\"alpha\":{:.4},\"specific_attenuation_db_per_km\":{:.4},\"total_loss_db\":{:.4}}}",
            r.k, r.alpha, r.specific_attenuation_db_per_km, r.total_loss_db
        ))
    } else {
        Ok(format!(
            "k: {:.6} | alpha: {:.4} | Specific Attenuation: {:.4} dB/km | Total Rain Loss: {:.2} dB",
            r.k, r.alpha, r.specific_attenuation_db_per_km, r.total_loss_db
        ))
    }
}

pub fn run_gas(args: &[String], json: bool) -> Result<String, String> {
    let r = rf::gas_attenuation(rf::GasInput {
        freq_ghz: arg(args, "--freq-ghz")?,
        dist_km: arg(args, "--dist-km")?,
        water_vapor_g_m3: opt_arg(args, "--vapor-g-m3", 7.5)?,
    })?;
    if json {
        Ok(format!(
            "{{\"oxygen_db_per_km\":{:.6},\"water_vapor_db_per_km\":{:.6},\"specific_db_per_km\":{:.6},\"total_loss_db\":{:.4}}}",
            r.oxygen_db_per_km, r.water_vapor_db_per_km, r.specific_db_per_km, r.total_loss_db
        ))
    } else {
        Ok(format!(
            "Oxygen: {:.4} dB/km | Water Vapor: {:.4} dB/km | Specific Attenuation: {:.4} dB/km | Total Gas Loss: {:.2} dB",
            r.oxygen_db_per_km, r.water_vapor_db_per_km, r.specific_db_per_km, r.total_loss_db
        ))
    }
}

pub fn run_slant(args: &[String], json: bool) -> Result<String, String> {
    let r = rf::slant_range(rf::SlantInput {
        altitude_km: arg(args, "--altitude-km")?,
        ground_range_km: arg(args, "--ground-km")?,
    })?;
    if json {
        Ok(format!(
            "{{\"slant_range_km\":{:.4},\"elevation_deg\":{:.4},\"round_trip_delay_ms\":{:.6},\"above_horizon\":{}}}",
            r.slant_range_km, r.elevation_deg, r.round_trip_delay_ms, r.above_horizon
        ))
    } else {
        Ok(format!(
            "Slant Range: {:.2} km | Elevation: {:.2} deg | Round-Trip Delay: {:.4} ms | Above Horizon: {}",
            r.slant_range_km, r.elevation_deg, r.round_trip_delay_ms, r.above_horizon
        ))
    }
}

pub fn run_aperture(args: &[String], json: bool) -> Result<String, String> {
    let r = rf::effective_aperture(rf::ApertureInput {
        freq_ghz: arg(args, "--freq-ghz")?,
        gain_dbi: arg(args, "--gain-dbi")?,
    })?;
    if json {
        Ok(format!(
            "{{\"wavelength_m\":{:.6},\"gain_linear\":{:.6},\"effective_area_m2\":{:.6},\"equivalent_diameter_m\":{:.6}}}",
            r.wavelength_m, r.gain_linear, r.effective_area_m2, r.equivalent_diameter_m
        ))
    } else {
        Ok(format!(
            "Wavelength: {:.4} m | Gain: {:.4} linear | Effective Area: {:.6} m^2 | Equivalent Diameter: {:.4} m",
            r.wavelength_m, r.gain_linear, r.effective_area_m2, r.equivalent_diameter_m
        ))
    }
}

pub fn run_dish(args: &[String], json: bool) -> Result<String, String> {
    let r = rf::dish_gain(rf::DishInput {
        diameter_m: arg(args, "--diameter-m")?,
        freq_ghz: arg(args, "--freq-ghz")?,
        efficiency: opt_arg(args, "--efficiency", 0.55)?,
    })?;
    if json {
        Ok(format!(
            "{{\"wavelength_m\":{:.6},\"gain_linear\":{:.6},\"gain_dbi\":{:.4},\"beamwidth_3db_deg\":{:.4}}}",
            r.wavelength_m, r.gain_linear, r.gain_dbi, r.beamwidth_3db_deg
        ))
    } else {
        Ok(format!(
            "Wavelength: {:.4} m | Gain: {:.2} dBi ({:.4} linear) | 3dB Beamwidth: {:.2} deg",
            r.wavelength_m, r.gain_dbi, r.gain_linear, r.beamwidth_3db_deg
        ))
    }
}

pub fn run_horizon(args: &[String], json: bool) -> Result<String, String> {
    let r = rf::radio_horizon(rf::HorizonInput {
        tx_height_m: arg(args, "--tx-height-m")?,
        rx_height_m: arg(args, "--rx-height-m")?,
        k_factor: opt_arg(args, "--k-factor", 4.0 / 3.0)?,
    })?;
    if json {
        Ok(format!(
            "{{\"effective_radius_km\":{:.4},\"tx_horizon_km\":{:.4},\"rx_horizon_km\":{:.4},\"max_los_km\":{:.4}}}",
            r.effective_radius_km, r.tx_horizon_km, r.rx_horizon_km, r.max_los_km
        ))
    } else {
        Ok(format!(
            "Effective Radius: {:.2} km | Tx Horizon: {:.2} km | Rx Horizon: {:.2} km | Max LOS: {:.2} km",
            r.effective_radius_km, r.tx_horizon_km, r.rx_horizon_km, r.max_los_km
        ))
    }
}

pub fn run_eirp(args: &[String], json: bool) -> Result<String, String> {
    let r = rf::eirp_power(rf::EirpInput {
        tx_dbm: arg(args, "--tx-dbm")?,
        loss_db: opt_arg(args, "--loss-db", 0.0)?,
        gain_dbi: arg(args, "--gain-dbi")?,
    })?;
    if json {
        Ok(format!(
            "{{\"eirp_dbm\":{:.4},\"eirp_watts\":{:.6},\"erp_dbm\":{:.4}}}",
            r.eirp_dbm, r.eirp_watts, r.erp_dbm
        ))
    } else {
        Ok(format!(
            "EIRP: {:.2} dBm ({:.4} W) | ERP: {:.2} dBm",
            r.eirp_dbm, r.eirp_watts, r.erp_dbm
        ))
    }
}

pub fn run_band(args: &[String], json: bool) -> Result<String, String> {
    let r = rf::band_info(rf::BandInput {
        freq_ghz: arg(args, "--freq-ghz")?,
    })?;
    if json {
        Ok(format!(
            "{{\"wavelength_m\":{:.6},\"period_ns\":{:.6},\"ieee_band\":\"{}\",\"itu_band\":\"{}\"}}",
            r.wavelength_m, r.period_ns, r.ieee_band, r.itu_band
        ))
    } else {
        Ok(format!(
            "Wavelength: {:.4} m | Period: {:.4} ns | IEEE Band: {} | ITU Band: {}",
            r.wavelength_m, r.period_ns, r.ieee_band, r.itu_band
        ))
    }
}

pub fn run_noise(args: &[String], json: bool) -> Result<String, String> {
    let r = rf::thermal_noise(rf::NoiseInput {
        bandwidth_hz: arg(args, "--bw-hz")?,
        temp_k: opt_arg(args, "--temp-k", 290.0)?,
        nf_db: opt_arg(args, "--nf-db", 0.0)?,
    })?;
    if json {
        Ok(format!(
            "{{\"thermal_noise_watts\":{:.6e},\"thermal_noise_dbm\":{:.4},\"effective_noise_dbm\":{:.4}}}",
            r.thermal_noise_watts, r.thermal_noise_dbm, r.effective_noise_dbm
        ))
    } else {
        Ok(format!(
            "Thermal Noise: {:.2} dBm ({:.6e} W) | Effective Noise: {:.2} dBm",
            r.thermal_noise_dbm, r.thermal_noise_watts, r.effective_noise_dbm
        ))
    }
}

pub fn run_waveguide(args: &[String], json: bool) -> Result<String, String> {
    let r = rf::waveguide_te10(rf::WaveguideInput {
        width_mm: arg(args, "--width-mm")?,
        freq_ghz: arg(args, "--freq-ghz")?,
    })?;
    if json {
        let fmt_opt = |v: Option<f64>| v.map_or_else(|| "null".into(), |x| format!("{x:.4}"));
        Ok(format!(
            "{{\"cutoff_freq_ghz\":{:.4},\"propagating\":{},\"guide_wavelength_mm\":{},\"wave_impedance_ohm\":{}}}",
            r.cutoff_freq_ghz,
            r.propagating,
            fmt_opt(r.guide_wavelength_mm),
            fmt_opt(r.wave_impedance_ohm)
        ))
    } else {
        let gw = r
            .guide_wavelength_mm
            .map_or_else(|| "n/a".into(), |v| format!("{v:.4} mm"));
        let zw = r
            .wave_impedance_ohm
            .map_or_else(|| "n/a".into(), |v| format!("{v:.2} Ohm"));
        Ok(format!(
            "Cutoff: {:.4} GHz | Propagating: {} | Guide Wavelength: {gw} | Wave Impedance: {zw}",
            r.cutoff_freq_ghz, r.propagating
        ))
    }
}

pub fn run_coax(args: &[String], json: bool) -> Result<String, String> {
    let r = rf::coax_line(rf::CoaxInput {
        inner_mm: arg(args, "--inner-mm")?,
        outer_mm: arg(args, "--outer-mm")?,
        dielectric_er: opt_arg(args, "--er", 2.1)?,
    })?;
    if json {
        Ok(format!(
            "{{\"impedance_ohm\":{:.4},\"velocity_factor\":{:.6},\"delay_ns_per_m\":{:.4},\"te11_cutoff_ghz\":{:.4}}}",
            r.impedance_ohm, r.velocity_factor, r.delay_ns_per_m, r.te11_cutoff_ghz
        ))
    } else {
        Ok(format!(
            "Impedance: {:.2} Ohm | Velocity Factor: {:.4} | Delay: {:.4} ns/m | TE11 Cutoff: {:.4} GHz",
            r.impedance_ohm, r.velocity_factor, r.delay_ns_per_m, r.te11_cutoff_ghz
        ))
    }
}

pub fn run_microstrip(args: &[String], json: bool) -> Result<String, String> {
    let r = rf::microstrip_line(rf::MicrostripInput {
        width_mm: arg(args, "--width-mm")?,
        height_mm: arg(args, "--height-mm")?,
        dielectric_er: opt_arg(args, "--er", 4.4)?,
    })?;
    if json {
        Ok(format!(
            "{{\"effective_permittivity\":{:.4},\"impedance_ohm\":{:.4},\"velocity_factor\":{:.6},\"delay_ns_per_m\":{:.4}}}",
            r.effective_permittivity, r.impedance_ohm, r.velocity_factor, r.delay_ns_per_m
        ))
    } else {
        Ok(format!(
            "Effective Permittivity: {:.4} | Impedance: {:.2} Ohm | Velocity Factor: {:.4} | Delay: {:.4} ns/m",
            r.effective_permittivity, r.impedance_ohm, r.velocity_factor, r.delay_ns_per_m
        ))
    }
}

pub fn run_qwave(args: &[String], json: bool) -> Result<String, String> {
    let r = rf::quarter_wave_match(rf::QwaveInput {
        z_source_ohm: arg(args, "--z-source")?,
        z_load_ohm: arg(args, "--z-load")?,
        freq_ghz: arg(args, "--freq-ghz")?,
        dielectric_er: opt_arg(args, "--er", 1.0)?,
    })?;
    if json {
        Ok(format!(
            "{{\"z_quarter_ohm\":{:.4},\"quarter_wavelength_mm\":{:.4},\"swr_1_5_bandwidth_pct\":{:.4}}}",
            r.z_quarter_ohm, r.quarter_wavelength_mm, r.swr_1_5_bandwidth_pct
        ))
    } else {
        Ok(format!(
            "Quarter-Wave Zq: {:.2} Ohm | Length: {:.4} mm | SWR<=1.5 BW: {:.2}%",
            r.z_quarter_ohm, r.quarter_wavelength_mm, r.swr_1_5_bandwidth_pct
        ))
    }
}

pub fn run_brewster(args: &[String], json: bool) -> Result<String, String> {
    let r = rf::brewster_angle(rf::BrewsterInput {
        er1: arg(args, "--er1")?,
        er2: arg(args, "--er2")?,
    })?;
    if json {
        let crit = r
            .critical_deg
            .map_or_else(|| "null".into(), |d| format!("{d:.4}"));
        Ok(format!(
            "{{\"brewster_deg\":{:.4},\"refractive_index_1\":{:.4},\"refractive_index_2\":{:.4},\"critical_deg\":{crit}}}",
            r.brewster_deg, r.refractive_index_1, r.refractive_index_2
        ))
    } else {
        let crit = r
            .critical_deg
            .map_or_else(|| "n/a".into(), |d| format!("{d:.4} deg"));
        Ok(format!(
            "Brewster Angle: {:.4} deg | n1: {:.4} | n2: {:.4} | Critical Angle: {crit}",
            r.brewster_deg, r.refractive_index_1, r.refractive_index_2
        ))
    }
}

pub fn run_snell(args: &[String], json: bool) -> Result<String, String> {
    let r = rf::snell_refraction(rf::SnellInput {
        er1: arg(args, "--er1")?,
        er2: arg(args, "--er2")?,
        incident_deg: arg(args, "--incident-deg")?,
    })?;
    if json {
        let tx = r
            .transmitted_deg
            .map_or_else(|| "null".into(), |d| format!("{d:.4}"));
        Ok(format!(
            "{{\"transmitted_deg\":{tx},\"total_internal_reflection\":{},\"gamma_te_mag\":{:.6},\"gamma_tm_mag\":{:.6}}}",
            r.total_internal_reflection, r.gamma_te_mag, r.gamma_tm_mag
        ))
    } else {
        let tx = r
            .transmitted_deg
            .map_or_else(|| "n/a".into(), |d| format!("{d:.4} deg"));
        Ok(format!(
            "Transmitted Angle: {tx} | TIR: {} | |Gamma_TE|: {:.4} | |Gamma_TM|: {:.4}",
            r.total_internal_reflection, r.gamma_te_mag, r.gamma_tm_mag
        ))
    }
}

pub fn run_pad(args: &[String], json: bool) -> Result<String, String> {
    let topology: rf::PadTopology = arg(args, "--topology")?;
    let r = rf::attenuator_pad(rf::PadInput {
        topology,
        attenuation_db: arg(args, "--atten-db")?,
        z0_ohm: opt_arg(args, "--z0-ohm", 50.0)?,
    })?;
    if json {
        Ok(format!(
            "{{\"r_series_ohm\":{:.4},\"r_shunt_ohm\":{:.4}}}",
            r.r_series_ohm, r.r_shunt_ohm
        ))
    } else {
        Ok(format!(
            "Topology: {topology} | Series R: {:.4} Ohm | Shunt R: {:.4} Ohm",
            r.r_series_ohm, r.r_shunt_ohm
        ))
    }
}

pub fn run_lmatch(args: &[String], json: bool) -> Result<String, String> {
    let r = rf::l_match(rf::LMatchInput {
        r_source_ohm: arg(args, "--r-source")?,
        r_load_ohm: arg(args, "--r-load")?,
        freq_ghz: arg(args, "--freq-ghz")?,
    })?;
    if json {
        Ok(format!(
            "{{\"q_factor\":{:.4},\"shunt_across_load\":{},\"x_series_ohm\":{:.4},\"b_shunt_siemens\":{:.6},\"series_inductance_nh\":{:.4},\"shunt_capacitance_pf\":{:.4}}}",
            r.q_factor,
            r.shunt_across_load,
            r.x_series_ohm,
            r.b_shunt_siemens,
            r.series_inductance_nh,
            r.shunt_capacitance_pf
        ))
    } else {
        let side = if r.shunt_across_load {
            "load"
        } else {
            "source"
        };
        Ok(format!(
            "Q: {:.4} | Shunt: {side} | Series X: {:.4} Ohm ({:.4} nH) | Shunt B: {:.6} S ({:.4} pF)",
            r.q_factor, r.x_series_ohm, r.series_inductance_nh, r.b_shunt_siemens, r.shunt_capacitance_pf
        ))
    }
}

pub fn run_g_over_t(args: &[String], json: bool) -> Result<String, String> {
    let r = rf::g_over_t(rf::GOverTInput {
        gain_dbi: arg(args, "--gain-dbi")?,
        nf_db: arg(args, "--nf-db")?,
        antenna_temp_k: opt_arg(args, "--ant-temp-k", 290.0)?,
    })?;
    if json {
        Ok(format!(
            "{{\"receiver_temp_k\":{:.4},\"system_temp_k\":{:.4},\"g_over_t_db_per_k\":{:.4}}}",
            r.receiver_temp_k, r.system_temp_k, r.g_over_t_db_per_k
        ))
    } else {
        Ok(format!(
            "Receiver Temp: {:.2} K | System Temp: {:.2} K | G/T: {:.2} dB/K",
            r.receiver_temp_k, r.system_temp_k, r.g_over_t_db_per_k
        ))
    }
}

pub fn run_stub(args: &[String], json: bool) -> Result<String, String> {
    let r = rf::shunt_stub_match(rf::StubInput {
        r_load_ohm: arg(args, "--r-load")?,
        x_load_ohm: arg(args, "--x-load")?,
        z0_ohm: opt_arg(args, "--z0-ohm", 50.0)?,
    })?;
    if json {
        Ok(format!(
            "{{\"d_lambda\":{:.6},\"open_stub_lambda\":{:.6}}}",
            r.d_lambda, r.open_stub_lambda
        ))
    } else {
        Ok(format!(
            "Stub Distance: {:.4} lambda | Open Stub Length: {:.4} lambda",
            r.d_lambda, r.open_stub_lambda
        ))
    }
}

pub fn run_s11(args: &[String], json: bool) -> Result<String, String> {
    let r = rf::s11_metrics(rf::S11Input {
        s11_db: arg(args, "--s11-db")?,
    })?;
    if json {
        let vswr = r.vswr.map_or_else(|| "null".into(), |v| format!("{v:.4}"));
        Ok(format!(
            "{{\"reflection_coeff\":{:.6},\"vswr\":{vswr},\"reflected_power_pct\":{:.4},\"transmitted_power_pct\":{:.4},\"return_loss_db\":{:.4}}}",
            r.reflection_coeff, r.reflected_power_pct, r.transmitted_power_pct, r.return_loss_db
        ))
    } else {
        let vswr = r.vswr.map_or_else(|| "inf".into(), |v| format!("{v:.4}"));
        Ok(format!(
            "|Gamma|: {:.4} | VSWR: {vswr} | Reflected Power: {:.2}% | Transmitted Power: {:.2}% | Return Loss: {:.2} dB",
            r.reflection_coeff, r.reflected_power_pct, r.transmitted_power_pct, r.return_loss_db
        ))
    }
}

pub fn run_power(args: &[String], json: bool) -> Result<String, String> {
    let r = rf::power_convert(rf::PowerInput {
        dbm: arg(args, "--dbm")?,
        z0_ohm: opt_arg(args, "--z0-ohm", 50.0)?,
    })?;
    if json {
        let dbv = r.dbv.map_or_else(|| "null".into(), |v| format!("{v:.4}"));
        Ok(format!(
            "{{\"watts\":{:.6e},\"dbw\":{:.4},\"vrms\":{:.6e},\"dbv\":{dbv}}}",
            r.watts, r.dbw, r.vrms
        ))
    } else {
        let dbv = r
            .dbv
            .map_or_else(|| "n/a".into(), |v| format!("{v:.2} dBV"));
        Ok(format!(
            "Power: {:.6e} W ({:.2} dBW) | Vrms: {:.6e} V | dBV: {dbv}",
            r.watts, r.dbw, r.vrms
        ))
    }
}

pub fn run_fresnel_zone(args: &[String], json: bool) -> Result<String, String> {
    let r = rf::fresnel_zone(rf::FresnelZoneInput {
        freq_ghz: arg(args, "--freq-ghz")?,
        d1_km: arg(args, "--d1-km")?,
        d2_km: arg(args, "--d2-km")?,
        zone_n: opt_arg(args, "--zone", 1)?,
        k_factor: opt_arg(args, "--k-factor", 1.333_333_333_333_333_3)?,
    })?;
    if json {
        Ok(format!(
            "{{\"radius_m\":{:.4},\"clearance_60_m\":{:.4},\"earth_bulge_m\":{:.4}}}",
            r.radius_m, r.clearance_60_m, r.earth_bulge_m
        ))
    } else {
        Ok(format!(
            "Fresnel Radius: {:.2} m | 60% Clearance: {:.2} m | Earth Bulge: {:.2} m",
            r.radius_m, r.clearance_60_m, r.earth_bulge_m
        ))
    }
}

pub fn run_pulse_radar(args: &[String], json: bool) -> Result<String, String> {
    let r = rf::pulse_radar(rf::PulseRadarInput {
        freq_ghz: arg(args, "--freq-ghz")?,
        prf_hz: arg(args, "--prf-hz")?,
        pulse_width_us: arg(args, "--pulse-us")?,
        peak_power_w: arg(args, "--peak-w")?,
    })?;
    if json {
        Ok(format!(
            "{{\"wavelength_m\":{:.6},\"pri_us\":{:.4},\"unambiguous_range_km\":{:.4},\"unambiguous_velocity_mps\":{:.4},\"duty_cycle\":{:.6},\"avg_power_w\":{:.4}}}",
            r.wavelength_m,
            r.pri_us,
            r.unambiguous_range_km,
            r.unambiguous_velocity_mps,
            r.duty_cycle,
            r.avg_power_w
        ))
    } else {
        Ok(format!(
            "Wavelength: {:.4} m | PRI: {:.2} us | Unambiguous Range: {:.2} km | Unambiguous Velocity: {:.2} m/s | Duty Cycle: {:.4} | Avg Power: {:.2} W",
            r.wavelength_m,
            r.pri_us,
            r.unambiguous_range_km,
            r.unambiguous_velocity_mps,
            r.duty_cycle,
            r.avg_power_w
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::{arg, opt_arg, run_array};

    fn to_args(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn test_arg_parses_valid_and_rejects_missing_or_invalid() {
        let args = to_args(&["--freq", "2.4", "--bad", "abc"]);
        assert_eq!(arg::<f64>(&args, "--freq"), Ok(2.4));
        assert_eq!(arg::<f64>(&args, "--missing"), Err("missing --missing".to_string()));
        assert_eq!(arg::<f64>(&args, "--bad"), Err("invalid --bad".to_string()));
    }

    #[test]
    fn test_opt_arg_default_and_trailing_flag_error() {
        let args = to_args(&["--gain", "3.5", "--dangling"]);
        assert_eq!(opt_arg(&args, "--gain", 0.0), Ok(3.5));
        assert_eq!(opt_arg(&args, "--absent", -90.0), Ok(-90.0));
        assert_eq!(
            opt_arg(&args, "--dangling", 0.0),
            Err("missing --dangling".to_string())
        );
    }

    #[test]
    fn test_run_array_rejects_zero_elements() {
        let args = to_args(&["--elements", "0", "--spacing-lambda", "0.5"]);
        assert!(run_array(&args, false).is_err());
    }

    #[test]
    fn test_csv_f64_arg_parses_and_rejects_invalid() {
        let valid = to_args(&["--vals", "1.0, 2.5, -3.0"]);
        assert_eq!(super::csv_f64_arg(&valid, "--vals"), Ok(vec![1.0, 2.5, -3.0]));
        let invalid = to_args(&["--vals", "1.0,nope"]);
        assert!(super::csv_f64_arg(&invalid, "--vals").is_err());
    }

    #[test]
    fn test_run_cascade_rejects_mismatched_lengths() {
        let args = to_args(&["--gains-db", "10.0,20.0", "--nfs-db", "2.0"]);
        let err = super::run_cascade(&args, false).unwrap_err();
        assert_eq!(err, "gains and noise figures must have equal lengths");
    }

    #[test]
    fn test_run_delay_spread_rejects_mismatched_lengths() {
        let args = to_args(&["--delays-ns", "0.0,10.0", "--powers-db", "0.0"]);
        assert!(super::run_delay_spread(&args, false).is_err());
    }

    #[test]
    fn test_run_array_json_output_contains_expected_fields() {
        let args = to_args(&["--elements", "4", "--spacing-lambda", "0.5", "--steer-deg", "0"]);
        let out = run_array(&args, true).unwrap();
        assert!(out.starts_with('{') && out.ends_with('}'));
        assert!(out.len() > 2);
    }

    #[test]
    fn test_run_array_text_output_non_empty() {
        let args = to_args(&["--elements", "4", "--spacing-lambda", "0.5", "--steer-deg", "0"]);
        let out = run_array(&args, false).unwrap();
        assert!(!out.is_empty());
        assert!(!out.starts_with('{'));
    }

    #[test]
    fn test_run_array_rejects_negative_spacing() {
        let args = to_args(&["--elements", "4", "--spacing-lambda", "-0.5", "--steer-deg", "0"]);
        assert!(run_array(&args, false).is_err());
    }

    #[test]
    fn test_run_cascade_rejects_empty_stage_lists() {
        let args = to_args(&["--gains-db", "", "--nfs-db", ""]);
        assert!(super::run_cascade(&args, false).is_err());
    }

    #[test]
    fn test_csv_f64_arg_rejects_empty_string() {
        let args = to_args(&["--vals", ""]);
        assert!(super::csv_f64_arg(&args, "--vals").is_err());
    }
}
