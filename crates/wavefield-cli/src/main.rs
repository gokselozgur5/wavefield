mod commands;
mod rf;

use std::{env, process::ExitCode};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    let json = args.iter().any(|a| a == "--json");
    let res = match args.get(1).map(String::as_str) {
        Some("link-budget") => commands::run_link(&args, json),
        Some("array") => commands::run_array(&args, json),
        Some("fresnel") => commands::run_fresnel(&args, json),
        Some("two-ray") => commands::run_two_ray(&args, json),
        Some("capacity") => commands::run_capacity(&args, json),
        Some("radar") => commands::run_radar(&args, json),
        Some("beam") => commands::run_beam(&args, json),
        Some("doppler") => commands::run_doppler(&args, json),
        Some("delay-spread") => commands::run_delay_spread(&args, json),
        Some("diffraction") => commands::run_diffraction(&args, json),
        Some("cascade") => commands::run_cascade(&args, json),
        Some("polarization") => commands::run_polarization(&args, json),
        Some("skin-depth") => commands::run_skin_depth(&args, json),
        Some("vswr") => commands::run_vswr(&args, json),
        Some("rain") => commands::run_rain(&args, json),
        Some("gas") => commands::run_gas(&args, json),
        Some("slant") => commands::run_slant(&args, json),
        Some("aperture") => commands::run_aperture(&args, json),
        Some("dish") => commands::run_dish(&args, json),
        Some("horizon") => commands::run_horizon(&args, json),
        Some("eirp") => commands::run_eirp(&args, json),
        Some("band") => commands::run_band(&args, json),
        Some("noise") => commands::run_noise(&args, json),
        Some("waveguide") => commands::run_waveguide(&args, json),
        Some("coax") => commands::run_coax(&args, json),
        Some("microstrip") => commands::run_microstrip(&args, json),
        Some("qwave") => commands::run_qwave(&args, json),
        Some("brewster") => commands::run_brewster(&args, json),
        Some("snell") => commands::run_snell(&args, json),
        Some("pad") => commands::run_pad(&args, json),
        Some("lmatch") => commands::run_lmatch(&args, json),
        Some("g-over-t") => commands::run_g_over_t(&args, json),
        Some("stub") => commands::run_stub(&args, json),
        Some("s11") => commands::run_s11(&args, json),
        Some("power") => commands::run_power(&args, json),
        Some("fresnel-zone") => commands::run_fresnel_zone(&args, json),
        Some("pulse-radar") => commands::run_pulse_radar(&args, json),
        _ => Err(
            "usage: wavefield <link-budget|array|fresnel|two-ray|capacity|radar|beam|doppler|delay-spread|diffraction|cascade|polarization|skin-depth|vswr|rain|gas|slant|aperture|dish|horizon|eirp|band|noise|waveguide|coax|microstrip|qwave|brewster|snell|pad|lmatch|g-over-t|stub|s11|power|fresnel-zone|pulse-radar> [options] [--json]"
                .into(),
        ),
    };
    match res {
        Ok(s) => {
            println!("{s}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
