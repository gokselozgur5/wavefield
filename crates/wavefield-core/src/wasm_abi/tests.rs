use crate::wasm_abi::*;

#[test]
fn test_wasm_abi_lifecycle() {
    let ptr = wavefield_grid_create(10, 10, 0.05);
    assert!(!ptr.is_null());
    unsafe {
        wavefield_grid_inject_cw(ptr, 5, 5, 2.4e9, 1.0, 0.0);
        wavefield_grid_step(ptr);
        let ez_buf = wavefield_grid_ez_ptr(ptr);
        assert!(!ez_buf.is_null());

        let mut out = vec![0u8; 10 * 10 * 4];
        wavefield_render_rgba(ptr, out.as_mut_ptr(), out.len(), -60.0, 0.0);
        assert_eq!(out[3], 255);

        wavefield_grid_destroy(ptr);
    }
}

#[test]
fn test_wasm_alloc_free_bytes() {
    unsafe {
        let ptr = wavefield_alloc_bytes(1024);
        assert!(!ptr.is_null());
        wavefield_free_bytes(ptr, 1024);

        let zero_ptr = wavefield_alloc_bytes(0);
        assert!(zero_ptr.is_null());
        wavefield_free_bytes(std::ptr::null_mut(), 0);
    }
}

#[test]
fn test_wasm_abi_invalid_inputs_return_null() {
    let p1 = wavefield_grid_create(3, 10, 0.05);
    assert!(p1.is_null());
    let p2 = wavefield_grid_create(10, 2, 0.05);
    assert!(p2.is_null());
    let p3 = wavefield_grid_create(10, 10, -0.05);
    assert!(p3.is_null());
    let p4 = wavefield_grid_create(10, 10, f64::NAN);
    assert!(p4.is_null());
    let p5 = wavefield_grid_create(10, 10, f64::INFINITY);
    assert!(p5.is_null());
    let p6 = wavefield_grid_create(5_000_000, 5_000_000, 0.05);
    assert!(p6.is_null());
}

#[test]
fn test_wasm_abi_null_pointer_guards() {
    let null_grid = std::ptr::null_mut();
    unsafe {
        wavefield_grid_inject_cw(null_grid, 0, 0, 2.4e9, 1.0, 0.0);
        wavefield_grid_step(null_grid);
        assert!(wavefield_grid_ez_ptr(null_grid).is_null());
        let mut out = vec![0u8; 16];
        wavefield_render_rgba(null_grid, out.as_mut_ptr(), out.len(), -60.0, 0.0);
        wavefield_grid_destroy(null_grid);
    }
}

#[test]
fn test_wasm_abi_short_rgba_buffer_is_safe() {
    let ptr = wavefield_grid_create(8, 8, 0.05);
    assert!(!ptr.is_null());
    unsafe {
        let mut tiny = vec![42u8; 4];
        wavefield_render_rgba(ptr, tiny.as_mut_ptr(), tiny.len(), -60.0, 0.0);
        assert_eq!(tiny, vec![42u8; 4]);
        wavefield_grid_destroy(ptr);
    }
}

#[test]
fn test_wasm_abi_grid_step_advances_safely() {
    let ptr = wavefield_grid_create(8, 8, 0.05);
    assert!(!ptr.is_null());
    unsafe {
        wavefield_grid_step(ptr);
        wavefield_grid_destroy(ptr);
    }
}

#[test]
fn test_wasm_abi_alloc_zero_bytes_returns_null() {
    let ptr = wavefield_alloc_bytes(0);
    assert!(ptr.is_null());
}

#[test]
fn test_wasm_abi_null_free_bytes_is_safe() {
    unsafe {
        wavefield_free_bytes(std::ptr::null_mut(), 0);
        wavefield_free_bytes(std::ptr::null_mut(), 64);
    }
}

#[test]
fn test_wasm_abi_grid_create_rejects_zero_dimensions() {
    assert!(wavefield_grid_create(0, 8, 0.05).is_null());
    assert!(wavefield_grid_create(8, 0, 0.05).is_null());
}

#[test]
fn test_wasm_abi_grid_create_rejects_non_positive_dx() {
    assert!(wavefield_grid_create(8, 8, 0.0).is_null());
    assert!(wavefield_grid_create(8, 8, -0.05).is_null());
}

#[test]
fn test_wasm_abi_grid_destroy_null_is_safe() {
    unsafe {
        wavefield_grid_destroy(std::ptr::null_mut());
    }
}

#[test]
fn test_wasm_abi_alloc_and_free_round_trip() {
    let ptr = wavefield_alloc_bytes(128);
    assert!(!ptr.is_null());
    unsafe {
        wavefield_free_bytes(ptr, 128);
    }
}

#[test]
fn test_wasm_abi_null_step_and_energy_are_safe() {
    unsafe {
        wavefield_grid_step(std::ptr::null_mut(), 5);
        assert_eq!(wavefield_grid_total_energy(std::ptr::null()), 0.0);
    }
}

#[test]
fn test_wasm_abi_grid_step_count_progression() {
    let grid = wavefield_grid_create(8, 8, 0.01);
    assert!(!grid.is_null());
    unsafe {
        wavefield_grid_step(grid, 4);
        assert_eq!(wavefield_grid_step_count(grid), 4);
        wavefield_grid_destroy(grid);
    }
}

#[test]
fn test_wasm_abi_render_rgba_null_and_zero_len_safe() {
    unsafe {
        wavefield_grid_render_rgba(std::ptr::null(), std::ptr::null_mut(), 0, -60.0, 0.0);
    }
}

#[test]
fn test_wasm_abi_grid_create_rejects_nan_dx() {
    assert!(wavefield_grid_create(8, 8, f64::NAN).is_null());
    assert!(wavefield_grid_create(8, 8, f64::INFINITY).is_null());
}
