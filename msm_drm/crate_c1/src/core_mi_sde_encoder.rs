// ===========================================================================
// LAYER 1: Module Core Logic — mi_sde_encoder
// Source: qcom/opensource/display-drivers/msm/mi_disp/mi_sde_encoder.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut g_calc_hw_vsync: [calc_hw_vsync; 2] = [unsafe { core::mem::zeroed() }; 2];
}
use __globals::g_calc_hw_vsync;

// source line 22
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_sde_encoder_save_vsync_info(mut phys_enc: *mut sde_encoder_phys) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut info: *mut msm_mode_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_mode_info);
    let mut calc_vsync: *mut calc_hw_vsync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut calc_hw_vsync);
    let mut current_ktime: i64 = 0 as i64;
    let mut diff_us: u32 = (0 as u32);
    let mut config_vsync_period_us: u32 = (0 as u32);
    if (((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).parent).is_null())))) {
        return;
    }
    sde_enc = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if ((((*(sde_enc)).disp_info).intf_type) != ((16 as i32))) {
        return;
    }
    if ((((*(sde_enc)).disp_info).display_type) == ((((1 as i32)) as u32))) {
        calc_vsync = (((((((&raw mut (g_calc_hw_vsync))) as *mut calc_hw_vsync)).wrapping_offset(((0 as i32)) as isize))) as *mut calc_hw_vsync);
    } else {
        if ((((*(sde_enc)).disp_info).display_type) == ((((2 as i32)) as u32))) {
            calc_vsync = (((((((&raw mut (g_calc_hw_vsync))) as *mut calc_hw_vsync)).wrapping_offset(((1 as i32)) as isize))) as *mut calc_hw_vsync);
        } else {
            return;
        }
    }
    info = (((&raw mut (*(sde_enc)).mode_info)) as *mut msm_mode_info);
    config_vsync_period_us = (({ let __a: i64 = (1000000 as i64); let __b: i64 = (((*(info)).frame_rate) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    current_ktime = ktime_get();
    diff_us = ((((ktime_us_delta(current_ktime, (*(calc_vsync)).last_timestamp)) as u64)) as u32);
    if ((((((diff_us).wrapping_mul((((10 as i32)) as u32)))) <= (((config_vsync_period_us).wrapping_mul((((9 as i32)) as u32)))))) || (((((diff_us).wrapping_mul((((10 as i32)) as u32)))) >= (((config_vsync_period_us).wrapping_mul((((11 as i32)) as u32))))))) {
        (*(calc_vsync)).last_timestamp = current_ktime;
        return;
    }
    ((*((((&raw mut (*(calc_vsync)).vsyc_info)) as *mut hw_vsync_info)).wrapping_offset(((*(calc_vsync)).vsync_count) as isize))).config_fps = (*(info)).frame_rate;
    ((*((((&raw mut (*(calc_vsync)).vsyc_info)) as *mut hw_vsync_info)).wrapping_offset(((*(calc_vsync)).vsync_count) as isize))).timestamp = current_ktime;
    ((*((((&raw mut (*(calc_vsync)).vsyc_info)) as *mut hw_vsync_info)).wrapping_offset(((*(calc_vsync)).vsync_count) as isize))).real_vsync_period_ns = ((ktime_to_ns(((current_ktime).wrapping_sub((*(calc_vsync)).last_timestamp)))) as u64);
    (*(calc_vsync)).last_timestamp = current_ktime;
    { let __lp = ((&raw mut (*(calc_vsync)).vsync_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    { let __lp = ((&raw mut (*(calc_vsync)).vsync_count)) as *mut i32; let __old = *__lp; let __nv = { let __b: i32 = (200 as i32); if __b == 0 || (__old == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __old % __b }; *__lp = __nv; __nv };
}

// source line 71
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_sde_encoder_calc_hw_vsync_info(mut display: *mut dsi_display, mut buf: *mut u8, mut size: u64) -> i64 {
    let mut calc_vsync: *mut calc_hw_vsync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut calc_hw_vsync);
    let mut current_time: i64 = 0 as i64;
    let mut diff_us: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    let mut index: i32 = 0 as i32;
    let mut fps: u32 = 0 as u32;
    let mut total_vsync_period_ns: u64 = (0 as u64);
    let mut count: u32 = (0 as u32);
    let mut valid_total_vsync_period_ns: u64 = (0 as u64);
    let mut valid_count: u32 = (0 as u32);
    if (((!(!(display).is_null()))) || ((!(!((*(display)).panel).is_null())))) {
        { {
}
_printk(((b"\x013[mi_sde_encoder:%s:%d] Invalid display/panel ptr\n\0".as_ptr()) as *const u8), ((b"mi_sde_encoder_calc_hw_vsync_info\0".as_ptr()) as *const u8), (85 as i32)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    calc_vsync = (((((((&raw mut (g_calc_hw_vsync))) as *mut calc_hw_vsync)).wrapping_offset((mi_get_disp_id((*(display)).display_type)) as isize))) as *mut calc_hw_vsync);
    index = (if (((*(calc_vsync)).vsync_count) == ((0 as i32))) { (199 as i32) } else { (((*(calc_vsync)).vsync_count).wrapping_sub((1 as i32))) });
    fps = ((*((((&raw mut (*(calc_vsync)).vsyc_info)) as *mut hw_vsync_info)).wrapping_offset((index) as isize))).config_fps;
    current_time = ktime_get();
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((200 as i32)))) { break '__kf_loop_1; }
            if ((fps) == (((*((((&raw mut (*(calc_vsync)).vsyc_info)) as *mut hw_vsync_info)).wrapping_offset((index) as isize))).config_fps)) {
                diff_us = ((ktime_us_delta(current_time, ((*((((&raw mut (*(calc_vsync)).vsyc_info)) as *mut hw_vsync_info)).wrapping_offset((index) as isize))).timestamp)) as u64);
                if ((diff_us) <= ((((1000000 as i64)) as u64))) {
                    { let __old = valid_total_vsync_period_ns; let __nv = __old.wrapping_add(((*((((&raw mut (*(calc_vsync)).vsyc_info)) as *mut hw_vsync_info)).wrapping_offset((index) as isize))).real_vsync_period_ns); valid_total_vsync_period_ns = __nv; __nv };
                    { let __old = valid_count; let __nv = (__old).wrapping_add(1); valid_count = __nv; __old };
                }
                { let __old = total_vsync_period_ns; let __nv = __old.wrapping_add(((*((((&raw mut (*(calc_vsync)).vsyc_info)) as *mut hw_vsync_info)).wrapping_offset((index) as isize))).real_vsync_period_ns); total_vsync_period_ns = __nv; __nv };
                { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
            }
            index = (if ((index) == ((0 as i32))) { (199 as i32) } else { ((index).wrapping_sub((1 as i32))) });
        }
    }
    if (((valid_count) != 0) && (((valid_count) > ({ let __a: u32 = fps; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })))) {
        (*(calc_vsync)).measured_vsync_period_ns = { let __a: u64 = valid_total_vsync_period_ns; let __b: u64 = ((valid_count) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    } else {
        (*(calc_vsync)).measured_vsync_period_ns = { let __a: u64 = total_vsync_period_ns; let __b: u64 = ((count) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    }
    (*(calc_vsync)).measured_fps_x1000 = (((({ let __a: u64 = (((1000000000000 as i64)) as u64); let __b: u64 = (*(calc_vsync)).measured_vsync_period_ns; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32)) as u64);
    return ((scnprintf(buf, size, ((b"fps: %d.%d vsync_period_ns:%lld panel_mode:%s panel_type:%s\n\0".as_ptr()) as *const u8), { let __a: i32 = (((*(calc_vsync)).measured_fps_x1000) as i32); let __b: i32 = (1000 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, { let __a: i32 = (((*(calc_vsync)).measured_fps_x1000) as i32); let __b: i32 = (1000 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }, (*(calc_vsync)).measured_vsync_period_ns, (if (((*((*(display)).panel)).panel_mode) == ((((1 as i32)) as u32))) { ((b"dsi_video\0".as_ptr()) as *mut u8) } else { ((b"dsi_cmd\0".as_ptr()) as *mut u8) }), (*((*(display)).panel)).r#type)) as i64);
}

// source line 140
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_sde_encoder_calc_fps(mut encoder: *mut drm_encoder) {
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    if sde_encoder_is_primary_display(encoder) {
        display = mi_get_primary_dsi_display();
    } else {
        display = mi_get_secondary_dsi_display();
    }
}

