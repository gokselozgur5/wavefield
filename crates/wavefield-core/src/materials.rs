//! Electromagnetic and RF material property catalog.

/// Physical constant: speed of light in vacuum (m/s).
pub const SPEED_OF_LIGHT: f64 = 299_792_458.0;

/// Physical constant: vacuum permittivity epsilon_0 (F/m).
pub const EPSILON_0: f64 = 8.854_187_812_8e-12;

/// Physical constant: vacuum permeability mu_0 (H/m).
pub const MU_0: f64 = 1.256_637_062_12e-6;

/// Material classification for RF obstacles and mediums.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum MaterialKind {
    FreeSpace = 0,
    Drywall = 1,
    Glass = 2,
    Foliage = 3,
    Concrete = 4,
    Metal = 5,
}

/// Electromagnetic constitutive parameters of a medium.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaterialProperties {
    /// Relative permittivity (dimensionless).
    pub eps_r: f64,
    /// Conductivity in Siemens per meter (S/m).
    pub sigma_s_m: f64,
}

/// Compute real and imaginary refractive index components `(n_r, n_i)` at 2.4 GHz.
#[inline]
fn complex_refractive_index(props: MaterialProperties) -> (f64, f64) {
    let f_ref = 2.4e9;
    let eps_im = props.sigma_s_m / (2.0 * std::f64::consts::PI * f_ref * EPSILON_0);
    let mod_eps_sq = props.eps_r * props.eps_r + eps_im * eps_im;
    let n_r = ((mod_eps_sq.sqrt() + props.eps_r) * 0.5).sqrt();
    let n_i = ((mod_eps_sq.sqrt() - props.eps_r) * 0.5).sqrt();
    (n_r, n_i)
}

impl MaterialKind {
    /// Returns default RF constitutive parameters at standard microwave frequencies (~2-10 GHz).
    #[inline]
    pub const fn properties(self) -> MaterialProperties {
        match self {
            Self::FreeSpace => MaterialProperties {
                eps_r: 1.0,
                sigma_s_m: 0.0,
            },
            Self::Drywall => MaterialProperties {
                eps_r: 2.2,
                sigma_s_m: 0.015,
            },
            Self::Glass => MaterialProperties {
                eps_r: 6.0,
                sigma_s_m: 0.005,
            },
            Self::Foliage => MaterialProperties {
                eps_r: 1.3,
                sigma_s_m: 0.05,
            },
            Self::Concrete => MaterialProperties {
                eps_r: 5.5,
                sigma_s_m: 0.12,
            },
            Self::Metal => MaterialProperties {
                eps_r: 1.0,
                sigma_s_m: 1.0e7,
            },
        }
    }

    /// Wave propagation phase velocity in meters per second.
    #[inline]
    pub fn phase_velocity_m_s(self) -> f64 {
        let props = self.properties();
        SPEED_OF_LIGHT / props.eps_r.sqrt()
    }

    /// Returns true when the medium has non-zero electrical conductivity.
    #[inline]
    pub const fn is_conductive(self) -> bool {
        self.properties().sigma_s_m > 0.0
    }

    /// Normal incidence power reflection coefficient R from free space into this medium.
    #[inline]
    pub fn normal_power_reflection_coeff(self) -> f64 {
        let props = self.properties();
        if props.sigma_s_m >= 1e4 {
            return 1.0;
        }
        let (n_r, n_i) = complex_refractive_index(props);
        let num = (n_r - 1.0) * (n_r - 1.0) + n_i * n_i;
        let den = (n_r + 1.0) * (n_r + 1.0) + n_i * n_i;
        (num / den).clamp(0.0, 1.0)
    }

    /// Approximate attenuation constant alpha in Nepers/meter for low-loss or general dielectrics.
    #[inline]
    pub fn attenuation_neper_per_m(self) -> f64 {
        let props = self.properties();
        if props.sigma_s_m <= 0.0 {
            return 0.0;
        }
        let eta = (MU_0 / (EPSILON_0 * props.eps_r)).sqrt();
        0.5 * props.sigma_s_m * eta
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_free_space_velocity_and_reflection() {
        let free = MaterialKind::FreeSpace;
        assert!((free.phase_velocity_m_s() - SPEED_OF_LIGHT).abs() < 1e-3);
        assert_eq!(free.normal_power_reflection_coeff(), 0.0);
        assert_eq!(free.attenuation_neper_per_m(), 0.0);
    }

    #[test]
    fn test_dielectric_reflection_and_attenuation() {
        let concrete = MaterialKind::Concrete;
        assert!(concrete.phase_velocity_m_s() < SPEED_OF_LIGHT);
        assert!(concrete.normal_power_reflection_coeff() > 0.0);
        assert!(concrete.attenuation_neper_per_m() > 0.0);
    }

    #[test]
    fn test_metal_high_conductivity() {
        let metal = MaterialKind::Metal;
        assert!(metal.attenuation_neper_per_m() > 1000.0);
        let r_metal = metal.normal_power_reflection_coeff();
        assert!(
            (r_metal - 1.0).abs() < 1e-3,
            "Metal normal reflection coefficient must be ~1.0, got {r_metal}"
        );
    }

    #[test]
    fn test_material_velocity_decreases_with_permittivity() {
        let free = MaterialKind::FreeSpace;
        let drywall = MaterialKind::Drywall;
        let concrete = MaterialKind::Concrete;
        assert!(free.phase_velocity_m_s() > drywall.phase_velocity_m_s());
        assert!(drywall.phase_velocity_m_s() > concrete.phase_velocity_m_s());
    }

    #[test]
    fn test_all_materials_satisfy_physical_invariants() {
        let kinds = [
            MaterialKind::FreeSpace,
            MaterialKind::Drywall,
            MaterialKind::Glass,
            MaterialKind::Foliage,
            MaterialKind::Concrete,
            MaterialKind::Metal,
        ];
        for kind in kinds {
            let props = kind.properties();
            assert!(props.eps_r >= 1.0);
            assert!(props.sigma_s_m >= 0.0);
            let v = kind.phase_velocity_m_s();
            assert!(v > 0.0 && v <= SPEED_OF_LIGHT + 1e-3);
            let r = kind.normal_power_reflection_coeff();
            assert!((0.0..=1.0).contains(&r));
        }
    }

    #[test]
    fn test_phase_velocity_strict_ordering_across_dielectrics() {
        assert!(MaterialKind::FreeSpace.phase_velocity_m_s() > MaterialKind::Foliage.phase_velocity_m_s());
        assert!(MaterialKind::Foliage.phase_velocity_m_s() > MaterialKind::Drywall.phase_velocity_m_s());
        assert!(MaterialKind::Drywall.phase_velocity_m_s() > MaterialKind::Concrete.phase_velocity_m_s());
        assert!(MaterialKind::Concrete.phase_velocity_m_s() > MaterialKind::Glass.phase_velocity_m_s());
    }

    #[test]
    fn test_reflection_ordering_across_dielectrics_and_metal() {
        let r_foliage = MaterialKind::Foliage.normal_power_reflection_coeff();
        let r_drywall = MaterialKind::Drywall.normal_power_reflection_coeff();
        let r_glass = MaterialKind::Glass.normal_power_reflection_coeff();
        let r_metal = MaterialKind::Metal.normal_power_reflection_coeff();
        assert!(r_foliage < r_drywall);
        assert!(r_drywall < r_glass);
        assert!(r_glass < r_metal);
    }

    #[test]
    fn test_attenuation_ordering_across_lossy_mediums() {
        let a_free = MaterialKind::FreeSpace.attenuation_neper_per_m();
        let a_glass = MaterialKind::Glass.attenuation_neper_per_m();
        let a_concrete = MaterialKind::Concrete.attenuation_neper_per_m();
        let a_metal = MaterialKind::Metal.attenuation_neper_per_m();
        assert_eq!(a_free, 0.0);
        assert!(a_glass < a_concrete);
        assert!(a_concrete < a_metal);
    }

    #[test]
    fn test_free_space_zero_loss_and_speed_of_light() {
        let free = MaterialKind::FreeSpace;
        assert!(!free.is_conductive());
        assert_eq!(free.phase_velocity_m_s(), SPEED_OF_LIGHT);
        assert_eq!(free.normal_power_reflection_coeff(), 0.0);
    }

    #[test]
    fn test_permittivity_and_conductivity_bounds_across_catalog() {
        for kind in [
            MaterialKind::Drywall,
            MaterialKind::Glass,
            MaterialKind::Foliage,
            MaterialKind::Concrete,
            MaterialKind::Metal,
        ] {
            let props = kind.properties();
            assert!(props.eps_r >= 1.0 && props.eps_r.is_finite());
            assert!(props.sigma_s_m > 0.0 && props.sigma_s_m.is_finite());
            assert!(kind.is_conductive());
        }
    }

    #[test]
    fn test_material_kind_discriminants_and_refractive_index() {
        assert_eq!(MaterialKind::FreeSpace as u8, 0);
        assert_eq!(MaterialKind::Metal as u8, 5);
        let (n_r, n_i) = complex_refractive_index(MaterialKind::FreeSpace.properties());
        assert!((n_r - 1.0).abs() < 1e-12);
        assert!(n_i.abs() < 1e-12);
    }

    #[test]
    fn test_complex_refractive_index_imag_scales_with_conductivity() {
        let (_, ni_glass) = complex_refractive_index(MaterialKind::Glass.properties());
        let (_, ni_concrete) = complex_refractive_index(MaterialKind::Concrete.properties());
        let (_, ni_metal) = complex_refractive_index(MaterialKind::Metal.properties());
        assert!(ni_glass > 0.0);
        assert!(ni_concrete > ni_glass);
        assert!(ni_metal > ni_concrete);
    }

    #[test]
    fn test_phase_velocity_bounded_by_speed_of_light() {
        for kind in [
            MaterialKind::Drywall,
            MaterialKind::Glass,
            MaterialKind::Foliage,
            MaterialKind::Concrete,
        ] {
            let v = kind.phase_velocity_m_s();
            assert!(v > 0.0 && v < SPEED_OF_LIGHT);
        }
        let v_metal = MaterialKind::Metal.phase_velocity_m_s();
        assert!(v_metal > 0.0 && v_metal.is_finite());
    }

    #[test]
    fn test_metal_reflection_approaches_unity() {
        let r = MaterialKind::Metal.normal_power_reflection_coeff();
        assert!(r > 0.99 && r <= 1.0);
    }

    #[test]
    fn test_attenuation_strictly_positive_for_lossy_media() {
        for kind in [
            MaterialKind::Drywall,
            MaterialKind::Glass,
            MaterialKind::Foliage,
            MaterialKind::Concrete,
            MaterialKind::Metal,
        ] {
            let alpha = kind.attenuation_neper_per_m();
            assert!(alpha > 0.0 && alpha.is_finite());
        }
    }

    #[test]
    fn test_material_phase_velocity_ordering_by_permittivity() {
        assert!(MaterialKind::Foliage.phase_velocity_m_s() > MaterialKind::Drywall.phase_velocity_m_s());
        assert!(MaterialKind::Drywall.phase_velocity_m_s() > MaterialKind::Concrete.phase_velocity_m_s());
        assert!(MaterialKind::Concrete.phase_velocity_m_s() > MaterialKind::Glass.phase_velocity_m_s());
    }

    #[test]
    fn test_material_reflection_and_conductivity_flags() {
        assert!(!MaterialKind::FreeSpace.is_conductive());
        for kind in [
            MaterialKind::Drywall,
            MaterialKind::Glass,
            MaterialKind::Foliage,
            MaterialKind::Concrete,
            MaterialKind::Metal,
        ] {
            assert!(kind.is_conductive());
            let r = kind.normal_power_reflection_coeff();
            assert!((0.0..=1.0).contains(&r));
        }
    }
}
