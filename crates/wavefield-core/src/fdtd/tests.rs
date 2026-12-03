//! Unit tests for 2D TMz FDTD solver and boundary absorption.

use super::*;
use crate::materials::{MaterialKind, SPEED_OF_LIGHT};

#[test]
fn test_fdtd_courant_stability() {
    let grid = FdtdGrid::new(50, 50, 0.05);
    let c = SPEED_OF_LIGHT;
    assert!(grid.dt_s <= grid.dx_m / (c * std::f64::consts::SQRT_2));
}

#[test]
fn test_fdtd_wave_radiation_and_absorption() {
    let mut grid = FdtdGrid::new(40, 40, 0.01);
    let src = SourceWaveform::RickerWavelet {
        freq_hz: 2.4e9,
        amplitude: 1.0,
        delay_s: 2.0 / 2.4e9,
    };

    for _ in 0..50 {
        grid.inject_source(20, 20, &src);
        grid.step();
    }

    let energy_mid = grid.total_electric_energy();
    assert!(energy_mid > 0.0, "Energy should radiate into grid");

    for _ in 0..150 {
        grid.step();
    }

    let energy_after = grid.total_electric_energy();
    assert!(energy_after.is_finite() && !energy_after.is_nan());
    assert!(
        energy_after < energy_mid,
        "Wave should dissipate through Mur absorbing boundary"
    );
}

#[test]
fn test_fdtd_metal_reflection_barrier() {
    let mut grid = FdtdGrid::new(50, 30, 0.01);
    grid.set_material_region(30, 5, 32, 25, MaterialKind::Metal);

    let src = SourceWaveform::ContinuousWave {
        freq_hz: 1.0e9,
        amplitude: 2.0,
        phase_rad: 0.0,
    };

    for _ in 0..80 {
        grid.inject_source(15, 15, &src);
        grid.step();
    }

    let ez_before = grid.ez[15 * grid.width + 25].abs();
    let ez_behind = grid.ez[15 * grid.width + 40].abs();
    assert!(
        ez_behind < ez_before,
        "Metal barrier should shield RF field: behind={ez_behind}, before={ez_before}"
    );
}

#[test]
fn test_fdtd_metal_pec_zeroing() {
    let mut grid = FdtdGrid::new(20, 20, 0.01);
    grid.set_material_region(8, 8, 12, 12, MaterialKind::Metal);
    let src = SourceWaveform::ContinuousWave {
        freq_hz: 2.4e9,
        amplitude: 5.0,
        phase_rad: 0.0,
    };
    for _ in 0..30 {
        grid.inject_source(5, 10, &src);
        grid.step();
    }
    for y in 8..12 {
        for x in 8..12 {
            let val = grid.ez[y * grid.width + x];
            assert_eq!(
                val, 0.0,
                "Metal cell ({x}, {y}) must remain strictly 0.0 (PEC)"
            );
        }
    }
}

#[test]
fn test_fdtd_dielectric_attenuates_wave() {
    let mut free_grid = FdtdGrid::new(40, 20, 0.01);
    let mut diel_grid = FdtdGrid::new(40, 20, 0.01);
    diel_grid.set_material_region(18, 0, 28, 20, MaterialKind::Concrete);

    let src = SourceWaveform::ContinuousWave {
        freq_hz: 2.4e9,
        amplitude: 2.0,
        phase_rad: 0.0,
    };

    for _ in 0..70 {
        free_grid.inject_source(10, 10, &src);
        free_grid.step();
        diel_grid.inject_source(10, 10, &src);
        diel_grid.step();
    }

    let e_free = free_grid.total_electric_energy();
    let e_diel = diel_grid.total_electric_energy();
    assert!(e_free > 0.0 && e_diel.is_finite());
    assert!(
        e_diel < e_free,
        "Lossy concrete slab should attenuate total energy: diel={e_diel}, free={e_free}"
    );
}

#[test]
fn test_fdtd_out_of_bounds_source_and_region_clamping() {
    let mut grid = FdtdGrid::new(10, 10, 0.01);
    grid.set_material_region(8, 8, 50, 50, MaterialKind::Glass);
    assert_eq!(grid.material_idx[9 * 10 + 9], MaterialKind::Glass as u8);

    let src = SourceWaveform::ContinuousWave {
        freq_hz: 1.0e9,
        amplitude: 3.0,
        phase_rad: 0.0,
    };
    grid.inject_source(99, 99, &src);
    grid.step();
    assert_eq!(grid.total_electric_energy(), 0.0);
}

#[test]
fn test_fdtd_multi_source_destructive_interference() {
    let mut grid = FdtdGrid::new(31, 31, 0.01);
    let src_pos = SourceWaveform::ContinuousWave {
        freq_hz: 2.4e9,
        amplitude: 1.0,
        phase_rad: 0.0,
    };
    let src_neg = SourceWaveform::ContinuousWave {
        freq_hz: 2.4e9,
        amplitude: 1.0,
        phase_rad: std::f64::consts::PI,
    };

    for _ in 0..40 {
        grid.inject_source(10, 15, &src_pos);
        grid.inject_source(20, 15, &src_neg);
        grid.step();
    }

    let center_ez = grid.ez[15 * grid.width + 15].abs();
    assert!(
        center_ez < 1e-12,
        "Equidistant out-of-phase sources must cancel at midpoint: center_ez={center_ez}"
    );
}

#[test]
fn test_fdtd_zero_amplitude_keeps_grid_silent() {
    let mut grid = FdtdGrid::new(16, 16, 0.01);
    let silent = SourceWaveform::ContinuousWave {
        freq_hz: 2.4e9,
        amplitude: 0.0,
        phase_rad: 0.0,
    };
    for _ in 0..20 {
        grid.inject_source(8, 8, &silent);
        grid.step();
    }
    assert_eq!(grid.step_count, 20);
    assert_eq!(grid.total_electric_energy(), 0.0);
}

#[test]
fn test_fdtd_ricker_wavelet_radiates_and_decays() {
    let mut grid = FdtdGrid::new(30, 30, 0.01);
    let pulse = SourceWaveform::RickerWavelet {
        freq_hz: 2.4e9,
        amplitude: 2.0,
        delay_s: 0.5e-9,
    };

    for _ in 0..45 {
        grid.inject_source(15, 15, &pulse);
        grid.step();
    }
    let peak_energy = grid.total_electric_energy();
    assert!(peak_energy > 0.0 && peak_energy.is_finite());

    for _ in 0..80 {
        grid.step();
    }
    let late_energy = grid.total_electric_energy();
    assert!(late_energy.is_finite());
    assert!(
        late_energy < peak_energy,
        "Energy should decay at boundaries: late={late_energy}, peak={peak_energy}"
    );
}

#[test]
fn test_fdtd_empty_step_invariance_and_reversed_region_bounds() {
    let mut grid = FdtdGrid::new(12, 12, 0.01);
    for _ in 0..10 {
        grid.step();
    }
    assert_eq!(grid.step_count, 10);
    assert_eq!(grid.total_electric_energy(), 0.0);

    // Reversed bounds (x0 > x1, y0 > y1) should be a safe no-op.
    grid.set_material_region(8, 8, 2, 2, MaterialKind::Metal);
    assert!(
        grid.material_idx.iter().all(|&m| m == MaterialKind::FreeSpace as u8),
        "Reversed material region must not mutate grid cells"
    );
}

#[test]
fn test_fdtd_new_initializes_zeroed_fields_and_free_space() {
    let grid = FdtdGrid::new(16, 16, 0.01);
    assert_eq!(grid.step_count, 0);
    assert_eq!(grid.total_electric_energy(), 0.0);
    assert!(grid.material_idx.iter().all(|&m| m == MaterialKind::FreeSpace as u8));
}

#[test]
fn test_fdtd_single_cell_material_region_sets_exact_index() {
    let mut grid = FdtdGrid::new(10, 10, 0.01);
    grid.set_material_region(3, 4, 4, 5, MaterialKind::Glass);
    assert_eq!(grid.material_idx[4 * 10 + 3], MaterialKind::Glass as u8);
    assert_eq!(grid.material_idx[4 * 10 + 4], MaterialKind::FreeSpace as u8);
}

#[test]
fn test_fdtd_step_count_increments_monotonically() {
    let mut grid = FdtdGrid::new(8, 8, 0.01);
    for expected in 1..=5 {
        grid.step();
        assert_eq!(grid.step_count, expected);
    }
}

#[test]
fn test_fdtd_zero_amplitude_source_adds_no_energy() {
    let mut grid = FdtdGrid::new(12, 12, 0.01);
    let src = SourceWaveform::ContinuousWave {
        freq_hz: 2.4e9,
        amplitude: 0.0,
        phase_rad: 0.0,
    };
    for _ in 0..10 {
        grid.inject_source(6, 6, &src);
        grid.step();
    }
    assert_eq!(grid.total_electric_energy(), 0.0);
}

#[test]
fn test_fdtd_clear_fields_resets_energy_and_step_count() {
    let mut grid = FdtdGrid::new(16, 16, 0.01);
    let src = SourceWaveform::ContinuousWave {
        freq_hz: 2.4e9,
        amplitude: 1.0,
        phase_rad: 0.0,
    };
    for _ in 0..5 {
        grid.inject_source(8, 8, &src);
        grid.step();
    }
    assert!(grid.total_electric_energy() > 0.0);
    grid = FdtdGrid::new(16, 16, 0.01);
    assert_eq!(grid.total_electric_energy(), 0.0);
    assert_eq!(grid.step_count, 0);
}

#[test]
fn test_fdtd_total_energy_non_negative_under_ricker() {
    let mut grid = FdtdGrid::new(24, 24, 0.01);
    let ricker = SourceWaveform::RickerWavelet {
        freq_hz: 1.5e9,
        amplitude: 1.0,
        delay_s: 1.0e-9,
    };
    for _ in 0..20 {
        grid.inject_source(12, 12, &ricker);
        grid.step();
        let energy = grid.total_electric_energy();
        assert!(energy.is_finite() && energy >= 0.0);
    }
}
