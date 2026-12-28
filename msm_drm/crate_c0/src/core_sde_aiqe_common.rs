// ===========================================================================
// LAYER 1: Module Core Logic — sde_aiqe_common
// Source: qcom/opensource/display-drivers/msm/sde/sde_aiqe_common.c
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
    #[unsafe(no_mangle)]
    pub static mut aiqe_get_common_values_func: Option<unsafe extern "C" fn(*mut sde_hw_cp_cfg, *mut sde_aiqe_top_level, *mut aiqe_reg_common)> = None;
}
pub use __globals::aiqe_get_common_values_func;

// source line 18
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aiqe_init(mut aiqe_version: u32, mut aiqe_top: *mut sde_aiqe_top_level) {
    if (!(!(aiqe_top).is_null())) {
        return;
    }
    match ((aiqe_version) as i128) {
        65536 => '__kf_sw_1: {
            aiqe_get_common_values_func = Some(aiqe_get_common_values_v1);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 32
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aiqe_register_client(mut feature_id: u32, mut aiqe_top: *mut sde_aiqe_top_level) {
    if (((!(!(aiqe_top).is_null()))) || (((feature_id) >= ((((6 as i32)) as u32))))) {
        return;
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"aiqe_register_client\0".as_ptr()) as *const u8), (37 as i32), ((-1i128) as i32), feature_id, (3235823343 as u32));
    atomic_or((((1 as i32)) << ((feature_id) as u32)), (((&raw mut (*(aiqe_top)).aiqe_mask)) as *mut atomic_t));
}

// source line 41
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aiqe_deregister_client(mut feature_id: u32, mut aiqe_top: *mut sde_aiqe_top_level) {
    if (((!(!(aiqe_top).is_null()))) || (((feature_id) >= ((((6 as i32)) as u32))))) {
        return;
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"aiqe_deregister_client\0".as_ptr()) as *const u8), (46 as i32), ((-1i128) as i32), feature_id, (3235823343 as u32));
    atomic_andnot((((1 as i32)) << ((feature_id) as u32)), (((&raw mut (*(aiqe_top)).aiqe_mask)) as *mut atomic_t));
}

// source line 50
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aiqe_get_common_values(mut cfg: *mut sde_hw_cp_cfg, mut aiqe_top: *mut sde_aiqe_top_level, mut aiqe_cmn: *mut aiqe_reg_common) {
    if ((((match (aiqe_get_common_values_func) { Some(__f) => __f as usize, None => 0usize }) as u64)) == ((0 as u64))) {
        __drm_err(((b"Get common values function is invalid!\0".as_ptr()) as *const u8));
        return;
    }
    if (((((!(!(cfg).is_null()))) || ((!(!(aiqe_top).is_null()))))) || ((!(!(aiqe_cmn).is_null())))) {
        __drm_err(((b"Invalid params!\n\0".as_ptr()) as *const u8));
        return;
    }
    ((aiqe_get_common_values_func).unwrap_unchecked())(cfg, aiqe_top, aiqe_cmn);
}

// source line 66
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aiqe_is_client_registered(mut feature_id: u32, mut aiqe_top: *mut sde_aiqe_top_level) -> bool {
    if (((!(!(aiqe_top).is_null()))) || (((feature_id) >= ((((6 as i32)) as u32))))) {
        return ((0 as i32)) != 0;
    }
    return (((atomic_read((((((&raw mut (*(aiqe_top)).aiqe_mask)) as *mut atomic_t)) as *const atomic_t))) & ((((1 as i32)) << ((feature_id) as u32))))) != 0;
}

// source line 74
unsafe extern "C" fn aiqe_get_common_values_v1(mut cfg: *mut sde_hw_cp_cfg, mut aiqe_top: *mut sde_aiqe_top_level, mut aiqe_cmn: *mut aiqe_reg_common) {
    let mut hw_lm: *mut sde_hw_mixer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_mixer);
    let mut mask_value: u32 = (0 as u32);
    hw_lm = (((*(cfg)).mixer_info) as *mut sde_hw_mixer);
    mask_value = ((atomic_read((((((&raw mut (*(aiqe_top)).aiqe_mask)) as *mut atomic_t)) as *const atomic_t))) as u32);
    if ((mask_value) == ((0 as u32))) {
        { let __lp = ((&raw mut (*(aiqe_cmn)).config)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((1 as u64)))) as u32))); *__lp = __nv; __nv };
    } else {
        { let __lp = ((&raw mut (*(aiqe_cmn)).config)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
    }
    if (((*(hw_lm)).idx) == ((((1 as i32)) as u32))) {
        { let __lp = ((&raw mut (*(aiqe_cmn)).config)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((2 as u64)))) as u32))); *__lp = __nv; __nv };
    } else {
        if (((*(hw_lm)).idx) == ((((3 as i32)) as u32))) {
            { let __lp = ((&raw mut (*(aiqe_cmn)).config)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as u64)) as u32))); *__lp = __nv; __nv };
        } else {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"AIQE not supported on LM idx %d\0".as_ptr()) as *const u8), (*(hw_lm)).idx);
            return;
        }
    }
    if (((*(cfg)).num_of_mixers) == ((((1 as i32)) as u32))) {
        (*(aiqe_cmn)).merge = (0 as u32);
    } else {
        if (((*(cfg)).num_of_mixers) == ((((2 as i32)) as u32))) {
            (*(aiqe_cmn)).merge = (((1 as i32)) as u32);
        } else {
            if (((*(cfg)).num_of_mixers) == ((((4 as i32)) as u32))) {
                (*(aiqe_cmn)).merge = (((3 as i32)) as u32);
            } else {
                __drm_err(((b"Invalid number of mixers %d\0".as_ptr()) as *const u8), (*(cfg)).num_of_mixers);
                return;
            }
        }
    }
    (*(aiqe_cmn)).height = (*(cfg)).panel_height;
    (*(aiqe_cmn)).width = (*(cfg)).panel_width;
}

// source line 112
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mdnie_art_in_progress(mut aiqe_top: *mut sde_aiqe_top_level) -> bool {
    if (!(!(aiqe_top).is_null())) {
        return ((0 as i32)) != 0;
    }
    return aiqe_is_client_registered((((2 as i32)) as u32), aiqe_top);
}

// source line 120
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_mdnie_art_frame_count(mut mdnie_art_frame_count: *mut u32, mut art_param: u32) {
    let mut art_slope: u32 = (0 as u32);
    if (!((art_param) != 0)) {
        return;
    }
    art_slope = ((((art_param) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32));
    (*(mdnie_art_frame_count)) = (((((1 as i32)) << ((art_slope) as u32))) as u32);
    { let __lp = (mdnie_art_frame_count) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"get_mdnie_art_frame_count\0".as_ptr()) as *const u8), (129 as i32), ((-1i128) as i32), (*(mdnie_art_frame_count)), (3235823343 as u32));
}

// source line 132
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aiqe_deinit(mut aiqe_top: *mut sde_aiqe_top_level) {
}

