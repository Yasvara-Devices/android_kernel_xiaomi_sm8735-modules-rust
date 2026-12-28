// ===========================================================================
// LAYER 1: Module Core Logic — sde_color_processing
// Source: qcom/opensource/display-drivers/msm/sde/sde_color_processing.c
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
    pub static mut dspp_prop_install_func: [Option<unsafe extern "C" fn(*mut drm_crtc)>; 23] = [None; 23];
    pub static mut lm_prop_install_func: [Option<unsafe extern "C" fn(*mut drm_crtc)>; 16] = [None; 16];
    pub static mut sde_cp_crtc_pu_to_feature: [u32; 3] = unsafe { { let mut __init: [u32; 3] = core::mem::zeroed();
__init[0] = (((34 as i32)) as u32);
__init[1] = (((35 as i32)) as u32);
__init[2] = (((37 as i32)) as u32);
__init } };
    pub static mut feature_handoff_mask: [bool; 51] = unsafe { { let mut __init: [bool; 51] = core::mem::zeroed();
__init[0] = ((1 as i32)) != 0;
__init[1] = ((1 as i32)) != 0;
__init[2] = ((1 as i32)) != 0;
__init[3] = ((1 as i32)) != 0;
__init[4] = ((1 as i32)) != 0;
__init[5] = ((1 as i32)) != 0;
__init[6] = ((1 as i32)) != 0;
__init[7] = ((1 as i32)) != 0;
__init[8] = ((1 as i32)) != 0;
__init[9] = ((1 as i32)) != 0;
__init[10] = ((1 as i32)) != 0;
__init[35] = ((1 as i32)) != 0;
__init[37] = ((1 as i32)) != 0;
__init } };
    pub static mut dspp_cap_update_func: [Option<unsafe extern "C" fn(*mut sde_crtc, *mut sde_kms_info)>; 6] = [None; 6];
    #[unsafe(no_mangle)]
    pub static mut crtc_feature_disable_wrappers: [Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>; 51] = [None; 51];
    #[unsafe(no_mangle)]
    pub static mut check_crtc_feature_wrappers: [Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>; 51] = [None; 51];
    #[unsafe(no_mangle)]
    pub static mut set_crtc_feature_wrappers: [Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>; 51] = [None; 51];
    #[unsafe(no_mangle)]
    pub static mut set_crtc_pu_feature_wrappers: [Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>; 3] = [None; 3];
    #[unsafe(no_mangle)]
    pub static mut check_crtc_pu_feature_wrappers: [Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>; 3] = [None; 3];
    pub static dspp_feature_to_sub_blk_tbl: [i32; 51] = unsafe { { let mut __init: [i32; 51] = core::mem::zeroed();
__init[0] = (1 as i32);
__init[1] = (2 as i32);
__init[2] = (3 as i32);
__init[3] = (4 as i32);
__init[4] = (5 as i32);
__init[5] = (5 as i32);
__init[6] = (5 as i32);
__init[7] = (5 as i32);
__init[8] = (6 as i32);
__init[9] = (7 as i32);
__init[10] = (8 as i32);
__init[11] = (9 as i32);
__init[12] = (9 as i32);
__init[13] = (11 as i32);
__init[14] = (10 as i32);
__init[15] = (11 as i32);
__init[16] = (11 as i32);
__init[17] = (11 as i32);
__init[18] = (11 as i32);
__init[19] = (11 as i32);
__init[20] = (11 as i32);
__init[21] = (11 as i32);
__init[22] = (11 as i32);
__init[23] = (12 as i32);
__init[24] = (12 as i32);
__init[25] = (12 as i32);
__init[26] = (12 as i32);
__init[27] = (12 as i32);
__init[28] = (12 as i32);
__init[29] = (12 as i32);
__init[30] = (12 as i32);
__init[31] = (12 as i32);
__init[32] = (12 as i32);
__init[33] = (17 as i32);
__init[35] = (13 as i32);
__init[36] = (13 as i32);
__init[34] = (15 as i32);
__init[37] = (14 as i32);
__init[38] = (14 as i32);
__init[49] = (23 as i32);
__init[40] = (14 as i32);
__init[41] = (19 as i32);
__init[42] = (19 as i32);
__init[43] = (19 as i32);
__init[44] = (19 as i32);
__init[45] = (19 as i32);
__init[46] = (19 as i32);
__init[47] = (22 as i32);
__init[48] = (19 as i32);
__init[50] = (23 as i32);
__init } };
    pub static ad4_modes: [drm_prop_enum_list; 4] = unsafe { { let mut __init: [drm_prop_enum_list; 4] = core::mem::zeroed();
__init[0].r#type = (0 as i32);
__init[0].name = ((b"off\0".as_ptr()) as *const u8);
__init[1].r#type = (1 as i32);
__init[1].name = ((b"auto_strength_mode\0".as_ptr()) as *const u8);
__init[2].r#type = (2 as i32);
__init[2].name = ((b"calibration_mode\0".as_ptr()) as *const u8);
__init[3].r#type = (3 as i32);
__init[3].name = ((b"manual_mode\0".as_ptr()) as *const u8);
__init } };
    pub static sde_ltm_hist_modes: [drm_prop_enum_list; 2] = unsafe { { let mut __init: [drm_prop_enum_list; 2] = core::mem::zeroed();
__init[0].r#type = (0 as i32);
__init[0].name = ((b"ltm_hist_off\0".as_ptr()) as *const u8);
__init[1].r#type = (1 as i32);
__init[1].name = ((b"ltm_hist_on\0".as_ptr()) as *const u8);
__init } };
    pub static sde_hist_modes: [drm_prop_enum_list; 2] = unsafe { { let mut __init: [drm_prop_enum_list; 2] = core::mem::zeroed();
__init[0].r#type = (0 as i32);
__init[0].name = ((b"hist_off\0".as_ptr()) as *const u8);
__init[1].r#type = (1 as i32);
__init[1].name = ((b"hist_on\0".as_ptr()) as *const u8);
__init } };
    pub static sde_demura_fetch_planes: [drm_prop_enum_list; 4] = unsafe { { let mut __init: [drm_prop_enum_list; 4] = core::mem::zeroed();
__init[0].r#type = (0 as i32);
__init[0].name = ((b"demura_dma1_rect0\0".as_ptr()) as *const u8);
__init[1].r#type = (1 as i32);
__init[1].name = ((b"demura_dma1_rect1\0".as_ptr()) as *const u8);
__init[2].r#type = (2 as i32);
__init[2].name = ((b"demura_dma3_rect0\0".as_ptr()) as *const u8);
__init[3].r#type = (3 as i32);
__init[3].name = ((b"demura_dma3_rect1\0".as_ptr()) as *const u8);
__init } };
}
use __globals::dspp_prop_install_func;
use __globals::lm_prop_install_func;
use __globals::sde_cp_crtc_pu_to_feature;
use __globals::feature_handoff_mask;
use __globals::dspp_cap_update_func;
pub use __globals::crtc_feature_disable_wrappers;
pub use __globals::check_crtc_feature_wrappers;
pub use __globals::set_crtc_feature_wrappers;
pub use __globals::set_crtc_pu_feature_wrappers;
pub use __globals::check_crtc_pu_feature_wrappers;
use __globals::dspp_feature_to_sub_blk_tbl;
use __globals::ad4_modes;
use __globals::sde_ltm_hist_modes;
use __globals::sde_hist_modes;
use __globals::sde_demura_fetch_planes;

// source line 201
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_kms(mut crtc: *mut drm_crtc) -> *mut sde_kms {
    let mut r#priv: *mut msm_drm_private = (((*((*(crtc)).dev)).dev_private) as *mut msm_drm_private);
    return { {
}
((((((((*(r#priv)).kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
}

// source line 208
unsafe extern "C" fn _update_pu_feature_enable(mut sde_crtc: *mut sde_crtc, mut feature: u32, mut enable: bool) {
    if (((!(!(sde_crtc).is_null()))) || (((feature) > ((((3 as i32)) as u32))))) {
        __drm_err(((b"invalid args feature %d\n\0".as_ptr()) as *const u8), feature);
        return;
    }
    if enable {
        { let __lp = ((&raw mut (*(sde_crtc)).cp_pu_feature_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << ((feature) as u32))) as u32))); *__lp = __nv; __nv };
    } else {
        { let __lp = ((&raw mut (*(sde_crtc)).cp_pu_feature_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((((1 as u64)) << ((feature) as u32))))) as u32))); *__lp = __nv; __nv };
    }
}

// source line 222
unsafe extern "C" fn _set_dspp_vlut_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut hw_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((!(!(hw_dspp).is_null()))) || ((!((((*(hw_dspp)).ops).setup_vlut).is_some())))) {
        ret = ((22 as i32)).wrapping_neg();
    } else {
        ((((*(hw_dspp)).ops).setup_vlut).unwrap_unchecked())(hw_dspp, ((hw_cfg) as *mut core::ffi::c_void));
    }
    return ret;
}

// source line 235
unsafe extern "C" fn _set_dspp_pcc_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut hw_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((!(!(hw_dspp).is_null()))) || ((!((((*(hw_dspp)).ops).setup_pcc).is_some())))) {
        ret = ((22 as i32)).wrapping_neg();
    } else {
        ((((*(hw_dspp)).ops).setup_pcc).unwrap_unchecked())(hw_dspp, ((hw_cfg) as *mut core::ffi::c_void));
    }
    return ret;
}

// source line 248
unsafe extern "C" fn _set_dspp_igc_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut hw_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((!(!(hw_dspp).is_null()))) || ((!((((*(hw_dspp)).ops).setup_igc).is_some())))) {
        ret = ((22 as i32)).wrapping_neg();
    } else {
        ((((*(hw_dspp)).ops).setup_igc).unwrap_unchecked())(hw_dspp, ((hw_cfg) as *mut core::ffi::c_void));
    }
    return ret;
}

// source line 261
unsafe extern "C" fn _set_dspp_gc_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut hw_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((!(!(hw_dspp).is_null()))) || ((!((((*(hw_dspp)).ops).setup_gc).is_some())))) {
        ret = ((22 as i32)).wrapping_neg();
    } else {
        ((((*(hw_dspp)).ops).setup_gc).unwrap_unchecked())(hw_dspp, ((hw_cfg) as *mut core::ffi::c_void));
    }
    return ret;
}

// source line 274
unsafe extern "C" fn _set_dspp_hsic_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut hw_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((!(!(hw_dspp).is_null()))) || ((!((((*(hw_dspp)).ops).setup_pa_hsic).is_some())))) {
        ret = ((22 as i32)).wrapping_neg();
    } else {
        ((((*(hw_dspp)).ops).setup_pa_hsic).unwrap_unchecked())(hw_dspp, ((hw_cfg) as *mut core::ffi::c_void));
    }
    return ret;
}

// source line 289
unsafe extern "C" fn _set_dspp_memcol_skin_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut hw_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((!(!(hw_dspp).is_null()))) || ((!((((*(hw_dspp)).ops).setup_pa_memcol_skin).is_some())))) {
        ret = ((22 as i32)).wrapping_neg();
    } else {
        ((((*(hw_dspp)).ops).setup_pa_memcol_skin).unwrap_unchecked())(hw_dspp, ((hw_cfg) as *mut core::ffi::c_void));
    }
    return ret;
}

// source line 302
unsafe extern "C" fn _set_dspp_memcol_sky_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut hw_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((!(!(hw_dspp).is_null()))) || ((!((((*(hw_dspp)).ops).setup_pa_memcol_sky).is_some())))) {
        ret = ((22 as i32)).wrapping_neg();
    } else {
        ((((*(hw_dspp)).ops).setup_pa_memcol_sky).unwrap_unchecked())(hw_dspp, ((hw_cfg) as *mut core::ffi::c_void));
    }
    return ret;
}

// source line 315
unsafe extern "C" fn _set_dspp_memcol_foliage_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut hw_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((!(!(hw_dspp).is_null()))) || ((!((((*(hw_dspp)).ops).setup_pa_memcol_foliage).is_some())))) {
        ret = ((22 as i32)).wrapping_neg();
    } else {
        ((((*(hw_dspp)).ops).setup_pa_memcol_foliage).unwrap_unchecked())(hw_dspp, ((hw_cfg) as *mut core::ffi::c_void));
    }
    return ret;
}

// source line 329
unsafe extern "C" fn _set_dspp_memcol_prot_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut hw_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((!(!(hw_dspp).is_null()))) || ((!((((*(hw_dspp)).ops).setup_pa_memcol_prot).is_some())))) {
        ret = ((22 as i32)).wrapping_neg();
    } else {
        ((((*(hw_dspp)).ops).setup_pa_memcol_prot).unwrap_unchecked())(hw_dspp, ((hw_cfg) as *mut core::ffi::c_void));
    }
    return ret;
}

// source line 342
unsafe extern "C" fn _set_dspp_sixzone_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut hw_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((!(!(hw_dspp).is_null()))) || ((!((((*(hw_dspp)).ops).setup_sixzone).is_some())))) {
        ret = ((22 as i32)).wrapping_neg();
    } else {
        ((((*(hw_dspp)).ops).setup_sixzone).unwrap_unchecked())(hw_dspp, ((hw_cfg) as *mut core::ffi::c_void));
    }
    return ret;
}

// source line 355
unsafe extern "C" fn _set_dspp_gamut_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut hw_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((!(!(hw_dspp).is_null()))) || ((!((((*(hw_dspp)).ops).setup_gamut).is_some())))) {
        ret = ((22 as i32)).wrapping_neg();
    } else {
        ((((*(hw_dspp)).ops).setup_gamut).unwrap_unchecked())(hw_dspp, ((hw_cfg) as *mut core::ffi::c_void));
    }
    return ret;
}

// source line 368
unsafe extern "C" fn _set_dspp_dither_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut hw_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((!(!(hw_dspp).is_null()))) || ((!((((*(hw_dspp)).ops).setup_pa_dither).is_some())))) {
        ret = ((22 as i32)).wrapping_neg();
    } else {
        ((((*(hw_dspp)).ops).setup_pa_dither).unwrap_unchecked())(hw_dspp, ((hw_cfg) as *mut core::ffi::c_void));
    }
    return ret;
}

// source line 381
unsafe extern "C" fn _set_dspp_hist_ctrl_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut hw_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut feature_enabled: bool = false;
    if (((!(!(hw_dspp).is_null()))) || ((!((((*(hw_dspp)).ops).setup_histogram).is_some())))) {
        ret = ((22 as i32)).wrapping_neg();
    } else {
        feature_enabled = ((!((*(hw_cfg)).payload).is_null()) && ((((*((((*(hw_cfg)).payload) as *mut u64)))) != ((0 as u64)))));
        ((((*(hw_dspp)).ops).setup_histogram).unwrap_unchecked())(hw_dspp, (((((&raw mut (feature_enabled))) as *mut bool)) as *mut core::ffi::c_void));
    }
    return ret;
}

// source line 398
unsafe extern "C" fn _set_dspp_hist_irq_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut hw_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut hw_lm: *mut sde_hw_mixer = (((*(hw_cfg)).mixer_info) as *mut sde_hw_mixer);
    if (!(!(hw_dspp).is_null())) {
        ret = ((22 as i32)).wrapping_neg();
    } else {
        if (!(((*(hw_lm)).cfg).right_mixer)) {
            _sde_cp_crtc_enable_hist_irq(hw_crtc);
        }
    }
    return ret;
}

// source line 413
unsafe extern "C" fn _set_dspp_ad_mode_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut hw_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((!(!(hw_dspp).is_null()))) || ((!((((*(hw_dspp)).ops).setup_ad).is_some())))) {
        ret = ((22 as i32)).wrapping_neg();
    } else {
        let mut ad_cfg: sde_ad_hw_cfg = core::mem::zeroed::<sde_ad_hw_cfg>();
        (ad_cfg).prop = (0 as u32);
        (ad_cfg).hw_cfg = hw_cfg;
        ((((*(hw_dspp)).ops).setup_ad).unwrap_unchecked())(hw_dspp, (((((&raw mut (ad_cfg))) as *mut sde_ad_hw_cfg)) as *mut core::ffi::c_void));
    }
    return ret;
}

// source line 431
unsafe extern "C" fn _set_dspp_ad_init_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut hw_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((!(!(hw_dspp).is_null()))) || ((!((((*(hw_dspp)).ops).setup_ad).is_some())))) {
        ret = ((22 as i32)).wrapping_neg();
    } else {
        let mut ad_cfg: sde_ad_hw_cfg = core::mem::zeroed::<sde_ad_hw_cfg>();
        (ad_cfg).prop = (((1 as i32)) as u32);
        (ad_cfg).hw_cfg = hw_cfg;
        ((((*(hw_dspp)).ops).setup_ad).unwrap_unchecked())(hw_dspp, (((((&raw mut (ad_cfg))) as *mut sde_ad_hw_cfg)) as *mut core::ffi::c_void));
    }
    return ret;
}

// source line 449
unsafe extern "C" fn _set_dspp_ad_cfg_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut hw_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((!(!(hw_dspp).is_null()))) || ((!((((*(hw_dspp)).ops).setup_ad).is_some())))) {
        ret = ((22 as i32)).wrapping_neg();
    } else {
        let mut ad_cfg: sde_ad_hw_cfg = core::mem::zeroed::<sde_ad_hw_cfg>();
        (ad_cfg).prop = (((2 as i32)) as u32);
        (ad_cfg).hw_cfg = hw_cfg;
        ((((*(hw_dspp)).ops).setup_ad).unwrap_unchecked())(hw_dspp, (((((&raw mut (ad_cfg))) as *mut sde_ad_hw_cfg)) as *mut core::ffi::c_void));
    }
    return ret;
}

// source line 467
unsafe extern "C" fn _set_dspp_ad_input_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut hw_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((!(!(hw_dspp).is_null()))) || ((!((((*(hw_dspp)).ops).setup_ad).is_some())))) {
        ret = ((22 as i32)).wrapping_neg();
    } else {
        let mut ad_cfg: sde_ad_hw_cfg = core::mem::zeroed::<sde_ad_hw_cfg>();
        (ad_cfg).prop = (((3 as i32)) as u32);
        (ad_cfg).hw_cfg = hw_cfg;
        ((((*(hw_dspp)).ops).setup_ad).unwrap_unchecked())(hw_dspp, (((((&raw mut (ad_cfg))) as *mut sde_ad_hw_cfg)) as *mut core::ffi::c_void));
    }
    return ret;
}

// source line 485
unsafe extern "C" fn _set_dspp_ad_assertive_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut hw_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((!(!(hw_dspp).is_null()))) || ((!((((*(hw_dspp)).ops).setup_ad).is_some())))) {
        ret = ((22 as i32)).wrapping_neg();
    } else {
        let mut ad_cfg: sde_ad_hw_cfg = core::mem::zeroed::<sde_ad_hw_cfg>();
        (ad_cfg).prop = (((5 as i32)) as u32);
        (ad_cfg).hw_cfg = hw_cfg;
        ((((*(hw_dspp)).ops).setup_ad).unwrap_unchecked())(hw_dspp, (((((&raw mut (ad_cfg))) as *mut sde_ad_hw_cfg)) as *mut core::ffi::c_void));
    }
    return ret;
}

// source line 503
unsafe extern "C" fn _set_dspp_ad_backlight_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut hw_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((!(!(hw_dspp).is_null()))) || ((!((((*(hw_dspp)).ops).setup_ad).is_some())))) {
        ret = ((22 as i32)).wrapping_neg();
    } else {
        let mut ad_cfg: sde_ad_hw_cfg = core::mem::zeroed::<sde_ad_hw_cfg>();
        (ad_cfg).prop = (((6 as i32)) as u32);
        (ad_cfg).hw_cfg = hw_cfg;
        ((((*(hw_dspp)).ops).setup_ad).unwrap_unchecked())(hw_dspp, (((((&raw mut (ad_cfg))) as *mut sde_ad_hw_cfg)) as *mut core::ffi::c_void));
    }
    return ret;
}

// source line 521
unsafe extern "C" fn _set_dspp_ad_strength_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut hw_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((!(!(hw_dspp).is_null()))) || ((!((((*(hw_dspp)).ops).setup_ad).is_some())))) {
        ret = ((22 as i32)).wrapping_neg();
    } else {
        let mut ad_cfg: sde_ad_hw_cfg = core::mem::zeroed::<sde_ad_hw_cfg>();
        (ad_cfg).prop = (((7 as i32)) as u32);
        (ad_cfg).hw_cfg = hw_cfg;
        ((((*(hw_dspp)).ops).setup_ad).unwrap_unchecked())(hw_dspp, (((((&raw mut (ad_cfg))) as *mut sde_ad_hw_cfg)) as *mut core::ffi::c_void));
    }
    return ret;
}

// source line 539
unsafe extern "C" fn _set_dspp_ad_roi_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut hw_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((!(!(hw_dspp).is_null()))) || ((!((((*(hw_dspp)).ops).setup_ad).is_some())))) {
        ret = ((22 as i32)).wrapping_neg();
    } else {
        let mut ad_cfg: sde_ad_hw_cfg = core::mem::zeroed::<sde_ad_hw_cfg>();
        (ad_cfg).prop = (((8 as i32)) as u32);
        (ad_cfg).hw_cfg = hw_cfg;
        ((((*(hw_dspp)).ops).setup_ad).unwrap_unchecked())(hw_dspp, (((((&raw mut (ad_cfg))) as *mut sde_ad_hw_cfg)) as *mut core::ffi::c_void));
    }
    return ret;
}

// source line 557
unsafe extern "C" fn _set_lm_gc_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut hw_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut hw_lm: *mut sde_hw_mixer = (((*(hw_cfg)).mixer_info) as *mut sde_hw_mixer);
    if (!((((*(hw_lm)).ops).setup_gc).is_some())) {
        ret = ((22 as i32)).wrapping_neg();
    } else {
        ((((*(hw_lm)).ops).setup_gc).unwrap_unchecked())(hw_lm, ((hw_cfg) as *mut core::ffi::c_void));
    }
    return ret;
}

// source line 571
unsafe extern "C" fn _set_ltm_init_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut hw_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((!(!(hw_dspp).is_null()))) || ((!((((*(hw_dspp)).ops).setup_ltm_init).is_some())))) {
        ret = ((22 as i32)).wrapping_neg();
    } else {
        ((((*(hw_dspp)).ops).setup_ltm_init).unwrap_unchecked())(hw_dspp, ((hw_cfg) as *mut core::ffi::c_void));
    }
    return ret;
}

// source line 585
unsafe extern "C" fn _set_ltm_roi_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut hw_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((!(!(hw_dspp).is_null()))) || ((!((((*(hw_dspp)).ops).setup_ltm_roi).is_some())))) {
        ret = ((22 as i32)).wrapping_neg();
    } else {
        ((((*(hw_dspp)).ops).setup_ltm_roi).unwrap_unchecked())(hw_dspp, ((hw_cfg) as *mut core::ffi::c_void));
        _sde_cp_crtc_update_ltm_roi(hw_crtc, hw_cfg);
    }
    return ret;
}

// source line 601
unsafe extern "C" fn _set_ltm_vlut_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut hw_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((!(!(hw_dspp).is_null()))) || ((!((((*(hw_dspp)).ops).setup_ltm_vlut).is_some())))) {
        ret = ((22 as i32)).wrapping_neg();
    } else {
        ((((*(hw_dspp)).ops).setup_ltm_vlut).unwrap_unchecked())(hw_dspp, ((hw_cfg) as *mut core::ffi::c_void));
    }
    return ret;
}

// source line 615
unsafe extern "C" fn _set_ltm_thresh_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut sde_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((!(!(hw_dspp).is_null()))) || ((!((((*(hw_dspp)).ops).setup_ltm_thresh).is_some())))) {
        ret = ((22 as i32)).wrapping_neg();
    } else {
        ((((*(hw_dspp)).ops).setup_ltm_thresh).unwrap_unchecked())(hw_dspp, ((hw_cfg) as *mut core::ffi::c_void));
    }
    return ret;
}

// source line 629
unsafe extern "C" fn _set_ltm_buffers_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut sde_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut hw_lm: *mut sde_hw_mixer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_mixer);
    let mut payload: *mut drm_msm_ltm_buffers_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_ltm_buffers_ctrl);
    if (((!(!(sde_crtc).is_null()))) || ((!(!(hw_dspp).is_null())))) {
        ret = ((22 as i32)).wrapping_neg();
    } else {
        hw_lm = (((*(hw_cfg)).mixer_info) as *mut sde_hw_mixer);
        if (!(((*(hw_lm)).cfg).right_mixer)) {
            payload = (((*(hw_cfg)).payload) as *mut drm_msm_ltm_buffers_ctrl);
            mutex_lock((((&raw mut (*(sde_crtc)).ltm_buffer_lock)) as *mut mutex));
            if !(payload).is_null() {
                _sde_cp_crtc_set_ltm_buffer(sde_crtc, ((hw_cfg) as *mut core::ffi::c_void));
            } else {
                _sde_cp_crtc_free_ltm_buffer(sde_crtc, ((hw_cfg) as *mut core::ffi::c_void));
            }
            mutex_unlock((((&raw mut (*(sde_crtc)).ltm_buffer_lock)) as *mut mutex));
        }
    }
    return ret;
}

// source line 656
unsafe extern "C" fn _set_ltm_queue_buf_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut sde_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut hw_lm: *mut sde_hw_mixer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_mixer);
    if (((!(!(sde_crtc).is_null()))) || ((!(!(hw_dspp).is_null())))) {
        ret = ((22 as i32)).wrapping_neg();
    } else {
        hw_lm = (((*(hw_cfg)).mixer_info) as *mut sde_hw_mixer);
        if (!(((*(hw_lm)).cfg).right_mixer)) {
            mutex_lock((((&raw mut (*(sde_crtc)).ltm_buffer_lock)) as *mut mutex));
            _sde_cp_crtc_queue_ltm_buffer(sde_crtc, ((hw_cfg) as *mut core::ffi::c_void));
            mutex_unlock((((&raw mut (*(sde_crtc)).ltm_buffer_lock)) as *mut mutex));
        }
    }
    return ret;
}

// source line 678
unsafe extern "C" fn _set_ltm_hist_crtl_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut sde_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut feature_enabled: bool = ((0 as i32)) != 0;
    if (((((!(!(sde_crtc).is_null()))) || ((!(!(hw_dspp).is_null()))))) || ((!((((*(hw_dspp)).ops).setup_ltm_hist_ctrl).is_some())))) {
        ret = ((22 as i32)).wrapping_neg();
    } else {
        mutex_lock((((&raw mut (*(sde_crtc)).ltm_buffer_lock)) as *mut mutex));
        feature_enabled = ((!((*(hw_cfg)).payload).is_null()) && ((((*((((*(hw_cfg)).payload) as *mut u64)))) != ((0 as u64)))));
        if feature_enabled {
            _sde_cp_crtc_enable_ltm_hist(sde_crtc, hw_dspp, hw_cfg);
        } else {
            _sde_cp_crtc_disable_ltm_hist(sde_crtc, hw_dspp, hw_cfg);
        }
        mutex_unlock((((&raw mut (*(sde_crtc)).ltm_buffer_lock)) as *mut mutex));
    }
    return ret;
}

// source line 702
unsafe extern "C" fn _disable_rc_mask_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut sde_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((((!(!(hw_dspp).is_null()))) || ((!(!(hw_cfg).is_null()))))) || ((!(!(sde_crtc).is_null())))) {
        __drm_err(((b"invalid arguments\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!((((*(hw_dspp)).ops).setup_rc_mask).is_some())) {
        __drm_err(((b"invalid rc ops\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"dspp %d setup mask for rc instance %u\n\0".as_ptr()) as *const u8), (*(hw_dspp)).idx, ((*((*((*(hw_dspp)).cap)).sblk)).rc).idx);
    (*(hw_cfg)).len = (0 as u32);
    (*(hw_cfg)).payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    ret = ((((*(hw_dspp)).ops).setup_rc_mask).unwrap_unchecked())(hw_dspp, ((hw_cfg) as *mut core::ffi::c_void));
    if (ret) != 0 {
        __drm_err(((b"failed to disable rc feature, ret %d\n\0".as_ptr()) as *const u8), ret);
    }
    _update_pu_feature_enable(sde_crtc, (0 as u32), ((0 as i32)) != 0);
    return ret;
}

// source line 733
unsafe extern "C" fn _check_rc_mask_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut sde_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((((!(!(hw_dspp).is_null()))) || ((!(!(hw_cfg).is_null()))))) || ((!(!(sde_crtc).is_null())))) {
        __drm_err(((b"invalid arguments\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!((((*(hw_dspp)).ops).validate_rc_mask).is_some())) {
        __drm_err(((b"invalid rc ops\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    ret = ((((*(hw_dspp)).ops).validate_rc_mask).unwrap_unchecked())(hw_dspp, ((hw_cfg) as *mut core::ffi::c_void));
    if (ret) != 0 {
        __drm_err(((b"failed to validate rc mask %d\0".as_ptr()) as *const u8), ret);
    }
    return ret;
}

// source line 756
unsafe extern "C" fn _check_spr_init_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut sde_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((((!(!(hw_dspp).is_null()))) || ((!(!(hw_cfg).is_null()))))) || ((!(!(sde_crtc).is_null())))) {
        __drm_err(((b"invalid arguments\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!((((*(hw_dspp)).ops).validate_spr_init_config).is_some())) {
        __drm_err(((b"invalid spr validate op\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    ret = ((((*(hw_dspp)).ops).validate_spr_init_config).unwrap_unchecked())(hw_dspp, ((hw_cfg) as *mut core::ffi::c_void));
    if (ret) != 0 {
        __drm_err(((b"failed to validate spr config %d\0".as_ptr()) as *const u8), ret);
    }
    return ret;
}

// source line 779
unsafe extern "C" fn _check_spr_udc_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut sde_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((((!(!(hw_dspp).is_null()))) || ((!(!(hw_cfg).is_null()))))) || ((!(!(sde_crtc).is_null())))) {
        __drm_err(((b"invalid arguments\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!((((*(hw_dspp)).ops).validate_spr_udc_config).is_some())) {
        __drm_err(((b"invalid spr udc validate op\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    ret = ((((*(hw_dspp)).ops).validate_spr_udc_config).unwrap_unchecked())(hw_dspp, ((hw_cfg) as *mut core::ffi::c_void));
    if (ret) != 0 {
        __drm_err(((b"failed to validate spr udc config %d\0".as_ptr()) as *const u8), ret);
    }
    return ret;
}

// source line 802
unsafe extern "C" fn _check_ltm_roi_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut sde_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((((!(!(hw_dspp).is_null()))) || ((!(!(hw_cfg).is_null()))))) || ((!(!(sde_crtc).is_null())))) {
        __drm_err(((b"invalid arguments\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!((((*(hw_dspp)).ops).validate_ltm_roi).is_some())) {
        return (0 as i32);
    }
    ret = ((((*(hw_dspp)).ops).validate_ltm_roi).unwrap_unchecked())(hw_dspp, ((hw_cfg) as *mut core::ffi::c_void));
    if (ret) != 0 {
        __drm_err(((b"failed to validate LTM roi %d\0".as_ptr()) as *const u8), ret);
    }
    return ret;
}

// source line 824
unsafe extern "C" fn _set_rc_mask_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut sde_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_exit: {
        ret = (0 as i32);
        if (((((!(!(hw_dspp).is_null()))) || ((!(!(hw_cfg).is_null()))))) || ((!(!(sde_crtc).is_null())))) {
            __drm_err(((b"invalid arguments\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if (!((((*(hw_dspp)).ops).setup_rc_mask).is_some())) {
            __drm_err(((b"invalid rc ops\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"dspp %d setup mask for rc instance %u\n\0".as_ptr()) as *const u8), (*(hw_dspp)).idx, ((*((*((*(hw_dspp)).cap)).sblk)).rc).idx);
        ret = ((((*(hw_dspp)).ops).setup_rc_mask).unwrap_unchecked())(hw_dspp, ((hw_cfg) as *mut core::ffi::c_void));
        if (ret) != 0 {
            __drm_err(((b"failed to setup rc mask, ret %d\n\0".as_ptr()) as *const u8), ret);
            break '__lbl_exit;
        }
        _update_pu_feature_enable(sde_crtc, (0 as u32), (((*(hw_cfg)).payload) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))));
    } // label: exit
    return ret;
    0 as i32
}

// source line 855
unsafe extern "C" fn _set_rc_pu_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut sde_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((((!(!(hw_dspp).is_null()))) || ((!(!(hw_cfg).is_null()))))) || ((!(!(sde_crtc).is_null())))) {
        __drm_err(((b"invalid arguments\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!((((*(hw_dspp)).ops).setup_rc_pu_roi).is_some())) {
        __drm_err(((b"invalid rc ops\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"dspp %d setup pu roi for rc instance %u\n\0".as_ptr()) as *const u8), (*(hw_dspp)).idx, ((*((*((*(hw_dspp)).cap)).sblk)).rc).idx);
    ret = ((((*(hw_dspp)).ops).setup_rc_pu_roi).unwrap_unchecked())(hw_dspp, ((hw_cfg) as *mut core::ffi::c_void));
    if ((ret) < ((0 as i32))) {
        __drm_err(((b"failed to setup rc pu roi, ret %d\n\0".as_ptr()) as *const u8), ret);
    }
    return ret;
}

// source line 881
unsafe extern "C" fn _check_rc_pu_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut sde_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((((!(!(hw_dspp).is_null()))) || ((!(!(hw_cfg).is_null()))))) || ((!(!(sde_crtc).is_null())))) {
        __drm_err(((b"invalid arguments\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!((((*(hw_dspp)).ops).validate_rc_pu_roi).is_some())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid rc ops\0".as_ptr()) as *const u8), ((b"_check_rc_pu_feature\0".as_ptr()) as *const u8), (893 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    ret = ((((*(hw_dspp)).ops).validate_rc_pu_roi).unwrap_unchecked())(hw_dspp, ((hw_cfg) as *mut core::ffi::c_void));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to validate rc pu roi, ret %d\0".as_ptr()) as *const u8), ((b"_check_rc_pu_feature\0".as_ptr()) as *const u8), (899 as i32), ret) };
    }
    return ret;
}

// source line 904
unsafe extern "C" fn _set_spr_pu_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut sde_crtc: *mut sde_crtc) -> i32 {
    if (((((!(!(hw_dspp).is_null()))) || ((!(!(hw_cfg).is_null()))))) || ((!(!(sde_crtc).is_null())))) {
        __drm_err(((b"invalid argumets\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(hw_dspp)).ops).setup_spr_pu_config).is_some() {
        ((((*(hw_dspp)).ops).setup_spr_pu_config).unwrap_unchecked())(hw_dspp, ((hw_cfg) as *mut core::ffi::c_void));
    }
    return (0 as i32);
}

// source line 918
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_dspp_spr_read_opr_value(mut hw_dspp: *mut sde_hw_dspp, mut opr_value: *mut u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    if (((((!(!(opr_value).is_null()))) || ((!(!(hw_dspp).is_null()))))) || ((!((((*(hw_dspp)).ops).read_spr_opr_value).is_some())))) {
        return ((22 as i32)).wrapping_neg();
    }
    rc = ((((*(hw_dspp)).ops).read_spr_opr_value).unwrap_unchecked())(hw_dspp, opr_value);
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid opr read %d\0".as_ptr()) as *const u8), ((b"sde_dspp_spr_read_opr_value\0".as_ptr()) as *const u8), (927 as i32), rc) };
    }
    return rc;
}

// source line 932
unsafe extern "C" fn _set_demura_pu_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut sde_crtc: *mut sde_crtc) -> i32 {
    if (((((!(!(hw_dspp).is_null()))) || ((!(!(hw_cfg).is_null()))))) || ((!(!(sde_crtc).is_null())))) {
        __drm_err(((b"invalid argumets\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(hw_dspp)).ops).setup_demura_pu_config).is_some() {
        ((((*(hw_dspp)).ops).setup_demura_pu_config).unwrap_unchecked())(hw_dspp, ((hw_cfg) as *mut core::ffi::c_void));
    }
    return (0 as i32);
}

// source line 946
unsafe extern "C" fn _check_spr_pu_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut sde_crtc: *mut sde_crtc) -> i32 {
    let mut roi_list: *mut msm_roi_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_roi_list);
    if (((!(!(hw_cfg).is_null()))) || ((((((*(hw_cfg)).len) as u64)) != ((72u64))))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid payload\n\0".as_ptr()) as *const u8), ((b"_check_spr_pu_feature\0".as_ptr()) as *const u8), (952 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    roi_list = (((*(hw_cfg)).payload) as *mut msm_roi_list);
    if (((*(roi_list)).num_rects) > ((((1 as i32)) as u32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]multiple pu regions not supported with spr\n\0".as_ptr()) as *const u8), ((b"_check_spr_pu_feature\0".as_ptr()) as *const u8), (958 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((((((*((((&raw mut (*(roi_list)).spr_roi)) as *mut drm_clip_rect)).wrapping_offset(((0 as i32)) as isize))).x2) as i32)).wrapping_sub(((((*((((&raw mut (*(roi_list)).spr_roi)) as *mut drm_clip_rect)).wrapping_offset(((0 as i32)) as isize))).x1) as i32)))) as u32)) != ((*(hw_cfg)).displayh)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]pu region not full width %d\n\0".as_ptr()) as *const u8), ((b"_check_spr_pu_feature\0".as_ptr()) as *const u8), (964 as i32), ((((((*((((&raw mut (*(roi_list)).spr_roi)) as *mut drm_clip_rect)).wrapping_offset(((0 as i32)) as isize))).x2) as i32)).wrapping_sub(((((*((((&raw mut (*(roi_list)).spr_roi)) as *mut drm_clip_rect)).wrapping_offset(((0 as i32)) as isize))).x1) as i32)))) };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 971
unsafe extern "C" fn _set_spr_init_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut sde_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((!(!(sde_crtc).is_null()))) || ((!(!(hw_dspp).is_null())))) {
        __drm_err(((b"invalid arguments\n\0".as_ptr()) as *const u8));
        ret = ((22 as i32)).wrapping_neg();
    } else {
        if (((*(hw_dspp)).ops).setup_spr_init_config).is_some() {
            ((((*(hw_dspp)).ops).setup_spr_init_config).unwrap_unchecked())(hw_dspp, ((hw_cfg) as *mut core::ffi::c_void));
            _update_pu_feature_enable(sde_crtc, (((1 as i32)) as u32), (((*(hw_cfg)).payload) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))));
        }
    }
    return ret;
}

// source line 991
unsafe extern "C" fn _set_spr_udc_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut sde_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((!(!(sde_crtc).is_null()))) || ((!(!(hw_dspp).is_null())))) {
        __drm_err(((b"invalid arguments\n\0".as_ptr()) as *const u8));
        ret = ((22 as i32)).wrapping_neg();
    } else {
        if (((*(hw_dspp)).ops).setup_spr_udc_config).is_some() {
            ((((*(hw_dspp)).ops).setup_spr_udc_config).unwrap_unchecked())(hw_dspp, ((hw_cfg) as *mut core::ffi::c_void));
        }
    }
    return ret;
}

// source line 1008
unsafe extern "C" fn _set_demura_backlight(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut sde_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!(!(hw_dspp).is_null())) {
        ret = ((22 as i32)).wrapping_neg();
    } else {
        if (((*(hw_dspp)).ops).setup_demura_backlight_cfg).is_some() {
            ((((*(hw_dspp)).ops).setup_demura_backlight_cfg).unwrap_unchecked())(hw_dspp, hw_cfg);
        }
    }
    return ret;
}

// source line 1024
unsafe extern "C" fn _set_demura_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut sde_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!(!(hw_dspp).is_null())) {
        ret = ((22 as i32)).wrapping_neg();
    } else {
        if (((*(hw_dspp)).ops).setup_demura_cfg).is_some() {
            ((((*(hw_dspp)).ops).setup_demura_cfg).unwrap_unchecked())(hw_dspp, ((hw_cfg) as *mut core::ffi::c_void));
            _update_pu_feature_enable(sde_crtc, (((2 as i32)) as u32), (((*(hw_cfg)).payload) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))));
        }
    }
    return ret;
}

// source line 1043
unsafe extern "C" fn _set_demura_cfg0_param2(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut sde_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!(!(hw_dspp).is_null())) {
        ret = ((22 as i32)).wrapping_neg();
    } else {
        if (((*(hw_dspp)).ops).setup_demura_cfg0_param2).is_some() {
            ((((*(hw_dspp)).ops).setup_demura_cfg0_param2).unwrap_unchecked())(hw_dspp, ((hw_cfg) as *mut core::ffi::c_void));
        }
    }
    return ret;
}

// source line 1059
unsafe extern "C" fn _feature_unsupported(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut sde_crtc: *mut sde_crtc) -> i32 {
    if (((((!(!(hw_dspp).is_null()))) || ((!(!(hw_cfg).is_null()))))) || ((!(!(sde_crtc).is_null())))) {
        { {
}
_printk(((b"\x014[drm] invalid arguments\n\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1165
unsafe extern "C" fn _sde_cp_get_crtc_feature_data(mut feature: u32, mut crtc: *mut sde_crtc, mut cstate: *mut sde_crtc_state, mut hw_cfg: *mut sde_hw_cp_cfg, mut feature_enabled: *mut bool) -> *mut drm_property_blob {
    let mut blob: *mut drm_property_blob = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_property_blob);
    let mut pstate: *mut sde_cp_crtc_property_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cp_crtc_property_state);
    let mut property: *mut drm_property = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_property);
    let mut prop_node: *mut sde_cp_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cp_node);
    let mut range_data: *mut sde_cp_crtc_range_prop_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cp_crtc_range_prop_payload);
    '__lbl_end: {
        blob = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_property_blob);
        pstate = (((((((&raw mut (*(cstate)).cp_prop_values)) as *mut sde_cp_crtc_property_state)).wrapping_offset((feature) as isize))) as *mut sde_cp_crtc_property_state);
        property = (*(pstate)).prop;
        prop_node = (((*(pstate)).cp_node) as *mut sde_cp_node);
        memset(((hw_cfg) as *mut core::ffi::c_void), (0 as i32), (144u64));
        (*(feature_enabled)) = ((0 as i32)) != 0;
        if (((!(!(property).is_null()))) || ((!(!(prop_node).is_null())))) {
            __drm_err(((b"invalid feature:%d, property:%pK, prop_node:%pK\n\0".as_ptr()) as *const u8), feature, property, prop_node);
            break '__lbl_end;
        }
        if ((((*(property)).flags) & ((((16 as i32)) as u32)))) != 0 {
            blob = drm_property_lookup_blob(((*(crtc)).base).dev, (((*(pstate)).prop_val) as u32));
            if !(blob).is_null() {
                (*(feature_enabled)) = ((1 as i32)) != 0;
                (*(hw_cfg)).len = (((*(blob)).length) as u32);
                (*(hw_cfg)).payload = (*(blob)).data;
            }
        } else {
            if ((((*(property)).flags) & ((((2 as i32)) as u32)))) != 0 {
                range_data = (((((((&raw mut (*(cstate)).cp_range_payload)) as *mut sde_cp_crtc_range_prop_payload)).wrapping_offset((feature) as isize))) as *mut sde_cp_crtc_range_prop_payload);
                if (!(!((*(prop_node)).blob_ptr).is_null())) {
                    if ((*(pstate)).prop_val) != 0 {
                        (*(hw_cfg)).len = (((8u64)) as u32);
                        (*(hw_cfg)).payload = (((((&raw mut (*(pstate)).prop_val)) as *mut u64)) as *mut core::ffi::c_void);
                    }
                } else {
                    (*(hw_cfg)).len = (*(range_data)).len;
                    (*(hw_cfg)).payload = (((*(range_data)).addr) as *mut core::ffi::c_void);
                }
                if ((*(pstate)).prop_val) != 0 {
                    (*(feature_enabled)) = ((1 as i32)) != 0;
                }
            } else {
                if ((((*(property)).flags) & ((((8 as i32)) as u32)))) != 0 {
                    (*(feature_enabled)) = (((*(pstate)).prop_val) != ((0 as u64)));
                    (*(hw_cfg)).len = (((8u64)) as u32);
                    (*(hw_cfg)).payload = (((((&raw mut (*(pstate)).prop_val)) as *mut u64)) as *mut core::ffi::c_void);
                } else {
                    __drm_err(((b"property type is not supported\n\0".as_ptr()) as *const u8));
                }
            }
        }
    } // label: end
    return blob;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_property_blob)
}

// source line 1222
unsafe extern "C" fn _sde_cp_get_cached_payload(mut prop_node: *mut sde_cp_node, mut hw_cfg: *mut sde_hw_cp_cfg, mut feature_enabled: *mut bool) {
    let mut blob: *mut drm_property_blob = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_property_blob);
    memset(((hw_cfg) as *mut core::ffi::c_void), (0 as i32), (144u64));
    (*(feature_enabled)) = ((0 as i32)) != 0;
    blob = (((*(prop_node)).blob_ptr) as *mut drm_property_blob);
    if ((((*(prop_node)).prop_flags) & ((((16 as i32)) as u32)))) != 0 {
        if !(blob).is_null() {
            (*(hw_cfg)).len = (((*(blob)).length) as u32);
            (*(hw_cfg)).payload = (*(blob)).data;
            (*(feature_enabled)) = ((1 as i32)) != 0;
        }
    } else {
        if ((((*(prop_node)).prop_flags) & ((((2 as i32)) as u32)))) != 0 {
            if (!(!(blob).is_null())) {
                if ((*(prop_node)).prop_val) != 0 {
                    (*(hw_cfg)).len = (((8u64)) as u32);
                    (*(hw_cfg)).payload = (((((&raw mut (*(prop_node)).prop_val)) as *mut u64)) as *mut core::ffi::c_void);
                }
            } else {
                (*(hw_cfg)).len = (((if ((*(prop_node)).prop_val) != 0 { (*(blob)).length } else { (0 as u64) })) as u32);
                (*(hw_cfg)).payload = (if ((*(prop_node)).prop_val) != 0 { (*(blob)).data } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void) });
            }
            if ((*(prop_node)).prop_val) != 0 {
                (*(feature_enabled)) = ((1 as i32)) != 0;
            }
        } else {
            if ((((*(prop_node)).prop_flags) & ((((8 as i32)) as u32)))) != 0 {
                (*(feature_enabled)) = (((*(prop_node)).prop_val) != ((0 as u64)));
                (*(hw_cfg)).len = (((8u64)) as u32);
                (*(hw_cfg)).payload = (((((&raw mut (*(prop_node)).prop_val)) as *mut u64)) as *mut core::ffi::c_void);
            } else {
                __drm_err(((b"property type is not supported\n\0".as_ptr()) as *const u8));
            }
        }
    }
}

// source line 1261
unsafe extern "C" fn _sde_cp_destroy_local_blob(mut prop_node: *mut sde_cp_node) {
    if (((!(((((*(prop_node)).prop_flags) & ((((16 as i32)) as u32)))) != 0))) && (!((*(prop_node)).blob_ptr).is_null())) {
        drm_property_blob_put((((*(prop_node)).blob_ptr) as *mut drm_property_blob));
    }
}

// source line 1268
unsafe extern "C" fn _sde_cp_cache_range_property(mut crtc: *mut drm_crtc, mut cstate: *mut sde_crtc_state, mut prop_node: *mut sde_cp_node, mut val: u64) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut blob_ptr: *mut drm_property_blob = (((*(prop_node)).blob_ptr) as *mut drm_property_blob);
    if (!(!(blob_ptr).is_null())) {
        (*(prop_node)).prop_val = val;
        return (0 as i32);
    }
    if (!((val) != 0)) {
        (*(prop_node)).prop_val = (0 as u64);
        return (0 as i32);
    }
    if (!(!(cstate).is_null())) {
        __drm_err(((b"invalid cstate provided\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (((!((((*((((&raw mut (*(cstate)).cp_range_payload)) as *mut sde_cp_crtc_range_prop_payload)).wrapping_offset(((*(prop_node)).feature) as isize))).addr) != 0))) || (((((((*((((&raw mut (*(cstate)).cp_range_payload)) as *mut sde_cp_crtc_range_prop_payload)).wrapping_offset(((*(prop_node)).feature) as isize))).len) as u64)) != ((*(blob_ptr)).length)))) {
        __drm_err(((b"invalid addr %llu exp len %zu act %d feature is %d\n\0".as_ptr()) as *const u8), ((*((((&raw mut (*(cstate)).cp_range_payload)) as *mut sde_cp_crtc_range_prop_payload)).wrapping_offset(((*(prop_node)).feature) as isize))).addr, (*(blob_ptr)).length, ((*((((&raw mut (*(cstate)).cp_range_payload)) as *mut sde_cp_crtc_range_prop_payload)).wrapping_offset(((*(prop_node)).feature) as isize))).len, (*(prop_node)).feature);
        return ((22 as i32)).wrapping_neg();
    }
    memcpy((*(blob_ptr)).data, ((((((*((((&raw mut (*(cstate)).cp_range_payload)) as *mut sde_cp_crtc_range_prop_payload)).wrapping_offset(((*(prop_node)).feature) as isize))).addr) as *mut u8)) as *const core::ffi::c_void), (*(blob_ptr)).length);
    (*(prop_node)).prop_val = val;
    return ret;
}

// source line 1308
unsafe extern "C" fn _sde_cp_crtc_cache_blob_property(mut crtc: *mut drm_crtc, mut prop_node: *mut sde_cp_node, mut val: u64) -> i32 {
    let mut blob: *mut drm_property_blob = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_property_blob);
    if (!((val) != 0)) {
        if !((*(prop_node)).blob_ptr).is_null() {
            drm_property_blob_put((((*(prop_node)).blob_ptr) as *mut drm_property_blob));
        }
        (*(prop_node)).prop_val = val;
        (*(prop_node)).blob_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        return (0 as i32);
    }
    blob = drm_property_lookup_blob((*(crtc)).dev, ((val) as u32));
    if (!(!(blob).is_null())) {
        __drm_err(((b"invalid blob id %lld feature %d\n\0".as_ptr()) as *const u8), val, (*(prop_node)).feature);
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(blob)).length) != ((((*(prop_node)).prop_blob_sz) as u64))) {
        __drm_err(((b"invalid blob len %zd exp %d feature %d\n\0".as_ptr()) as *const u8), (*(blob)).length, (*(prop_node)).prop_blob_sz, (*(prop_node)).feature);
        drm_property_blob_put(blob);
        return ((22 as i32)).wrapping_neg();
    }
    if !((*(prop_node)).blob_ptr).is_null() {
        drm_property_blob_put((((*(prop_node)).blob_ptr) as *mut drm_property_blob));
    }
    (*(prop_node)).prop_val = val;
    (*(prop_node)).blob_ptr = ((blob) as *mut core::ffi::c_void);
    return (0 as i32);
}

// source line 1347
unsafe extern "C" fn _sde_cp_crtc_cache_property_helper(mut crtc: *mut drm_crtc, mut cstate: *mut sde_crtc_state, mut property: *mut drm_property, mut prop_node: *mut sde_cp_node, mut val: u64) -> i32 {
    let mut ret: i32 = ((22 as i32)).wrapping_neg();
    if ((((*(property)).flags) & ((((16 as i32)) as u32)))) != 0 {
        ret = _sde_cp_crtc_cache_blob_property(crtc, prop_node, val);
    } else {
        if ((((*(property)).flags) & ((((2 as i32)) as u32)))) != 0 {
            ret = _sde_cp_cache_range_property(crtc, cstate, prop_node, val);
        } else {
            if ((((*(property)).flags) & ((((8 as i32)) as u32)))) != 0 {
                ret = (0 as i32);
                (*(prop_node)).prop_val = val;
            }
        }
    }
    return ret;
}

// source line 1367
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _sde_cp_get_num_dspp_mixers(mut sde_crtc: *mut sde_crtc) -> u32 {
    let mut i: i32 = 0 as i32;
    let mut num_mixers: u32 = (0 as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_crtc)).num_mixers))) { break '__kf_loop_1; }
            if (!(!(((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_dspp).is_null())) {
                continue '__kf_loop_1;
            }
            { let __old = num_mixers; let __nv = (__old).wrapping_add(1); num_mixers = __nv; __old };
        }
    }
    return num_mixers;
}

// source line 1380
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cp_crtc_init(mut crtc: *mut drm_crtc) {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    if (!(!(crtc).is_null())) {
        __drm_err(((b"invalid crtc %pK\n\0".as_ptr()) as *const u8), crtc);
        return;
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    if (!(!(sde_crtc).is_null())) {
        __drm_err(((b"invalid sde_crtc %pK\n\0".as_ptr()) as *const u8), sde_crtc);
        return;
    }
    (*(sde_crtc)).hist_blob = drm_property_create_blob((*(crtc)).dev, (1032u64), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void));
    if __kforge_is_err((((*(sde_crtc)).hist_blob) as *const core::ffi::c_void)) {
        (*(sde_crtc)).hist_blob = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_property_blob);
    }
    msm_property_install_blob((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info), ((b"dspp_caps\0".as_ptr()) as *const u8), (4 as i32), (((4 as i32)) as u32));
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(sde_crtc)).crtc_cp_lock)) as *mut mutex), ((b"&sde_crtc->crtc_cp_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    INIT_LIST_HEAD((((&raw mut (*(sde_crtc)).cp_active_list)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (*(sde_crtc)).cp_dirty_list)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (*(sde_crtc)).cp_feature_list)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (*(sde_crtc)).ad_dirty)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (*(sde_crtc)).ad_active)) as *mut list_head));
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(sde_crtc)).ltm_buffer_lock)) as *mut mutex), ((b"&sde_crtc->ltm_buffer_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        spinlock_check((((&raw mut (*(sde_crtc)).ltm_lock)) as *mut spinlock));
        (*((((&raw mut (*(sde_crtc)).ltm_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    INIT_LIST_HEAD((((&raw mut (*(sde_crtc)).ltm_buf_free)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (*(sde_crtc)).ltm_buf_busy)) as *mut list_head));
    (*(sde_crtc)).disable_pending_cp = ((0 as i32)) != 0;
    sde_cp_crtc_disable(crtc);
    ((*(sde_crtc)).ai_scaler_res).enabled = ((0 as i32)) != 0;
    ((*(sde_crtc)).ai_scaler_res).src_w = (0 as u32);
    ((*(sde_crtc)).ai_scaler_res).src_h = (0 as u32);
    ((*(sde_crtc)).ai_scaler_res).dst_w = (0 as u32);
    ((*(sde_crtc)).ai_scaler_res).dst_h = (0 as u32);
}

// source line 1423
unsafe extern "C" fn _sde_cp_get_intr_node(mut event: u32, mut sde_crtc: *mut sde_crtc) -> *mut sde_crtc_irq_info {
    let mut found: bool = ((0 as i32)) != 0;
    let mut node: *mut sde_crtc_irq_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_irq_info);
    {
        node = { {
}
((((((((*((((&raw mut (*(sde_crtc)).user_event_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_irq_info) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sde_crtc_irq_info = { {
}
(((((((((*(node)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_irq_info) }; node = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(node)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(sde_crtc)).user_event_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(node)).event) == (event)) {
                found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if (!(found)) {
        node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_irq_info);
    }
    return node;
}

// source line 1442
unsafe extern "C" fn _sde_cp_crtc_enable_hist_irq(mut sde_crtc: *mut sde_crtc) {
    let mut crtc_drm: *mut drm_crtc = (((&raw mut (*(sde_crtc)).base)) as *mut drm_crtc);
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut hw_lm: *mut sde_hw_mixer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_mixer);
    let mut hw_dspp: *mut sde_hw_dspp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_dspp);
    let mut node: *mut sde_crtc_irq_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_irq_info);
    let mut i: i32 = 0 as i32;
    let mut irq_idx: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    let mut flags: u64 = 0 as u64;
    let mut state_flags: u64 = 0 as u64;
    if (!(!(crtc_drm).is_null())) {
        __drm_err(((b"invalid crtc %pK\n\0".as_ptr()) as *const u8), crtc_drm);
        return;
    }
    kms = get_kms(crtc_drm);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_crtc)).num_mixers))) { break '__kf_loop_1; }
            hw_lm = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_lm;
            hw_dspp = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_dspp;
            if (!(((*(hw_lm)).cfg).right_mixer)) {
                break '__kf_loop_1;
            }
        }
    }
    if (!(!(hw_dspp).is_null())) {
        __drm_err(((b"invalid dspp\n\0".as_ptr()) as *const u8));
        return;
    }
    irq_idx = sde_core_irq_idx_lookup(kms, (((13 as i32)) as u32), (*(hw_dspp)).idx);
    if ((irq_idx) < ((0 as i32))) {
        __drm_err(((b"failed to get irq idx\n\0".as_ptr()) as *const u8));
        return;
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(sde_crtc)).spin_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    node = _sde_cp_get_intr_node((2147483648 as u32), sde_crtc);
    if (!(!(node).is_null())) {
        spin_unlock_irqrestore((((&raw mut (*(sde_crtc)).spin_lock)) as *mut spinlock), flags);
        return;
    }
    {
        {
            (1 as i32);
            state_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(node)).state_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if (((*(node)).state) == ((((3 as i32)) as u32))) {
        ret = sde_core_irq_enable(kms, (((&raw mut (irq_idx))) as *mut i32), (((1 as i32)) as u32));
        if (ret) != 0 {
            __drm_err(((b"failed to enable irq %d\n\0".as_ptr()) as *const u8), irq_idx);
        } else {
            (*(node)).state = (((1 as i32)) as u32);
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(node)).state_lock)) as *mut spinlock), state_flags);
    spin_unlock_irqrestore((((&raw mut (*(sde_crtc)).spin_lock)) as *mut spinlock), flags);
}

// source line 1499
unsafe extern "C" fn _check_histogram_pu_feature(mut sde_crtc: *mut sde_crtc, mut hist_data: *mut drm_msm_hist) -> i32 {
    let mut sde_crtc_state: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut hw_cfg: sde_hw_cp_cfg = core::mem::zeroed::<sde_hw_cp_cfg>();
    let mut i: u32 = 0 as u32;
    let mut all_data: u32 = 0 as u32;
    '__lbl_exit_error: {
        i = (0 as u32);
        all_data = (0 as u32);
        if (!(!(sde_crtc).is_null())) {
            __drm_err(((b"invalid sde_crtc\n\0".as_ptr()) as *const u8));
            break '__lbl_exit_error;
        }
        sde_crtc_state = { {
}
(((((((((*(sde_crtc)).base).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
        if (!(!(sde_crtc_state).is_null())) {
            __drm_err(((b"sde_crtc_state is null\n\0".as_ptr()) as *const u8));
            break '__lbl_exit_error;
        }
        if ((*(sde_crtc_state)).num_ds_enabled) != 0 {
            return (0 as i32);
        }
        (hw_cfg).panel_height = (((((*(sde_crtc_state)).base).adjusted_mode).vdisplay) as u32);
        (hw_cfg).panel_width = (((((*(sde_crtc_state)).base).adjusted_mode).hdisplay) as u32);
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((256 as i32)) as u32)))) { break '__kf_loop_1; }
                { let __old = all_data; let __nv = __old.wrapping_add((*((((&raw mut (*(hist_data)).data)) as *mut u32)).wrapping_offset((i) as isize))); all_data = __nv; __nv };
            }
        }
        if ((all_data) != ((((hw_cfg).panel_height).wrapping_mul((hw_cfg).panel_width)))) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"debug sde color process histogram error\n\0".as_ptr()) as *const u8));
            break '__lbl_exit_error;
        }
        return (0 as i32);
    } // label: exit_error
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 1530
unsafe extern "C" fn _sde_cp_crtc_checkfeature(mut feature: u32, mut sde_crtc: *mut sde_crtc, mut sde_crtc_state: *mut sde_crtc_state) -> i32 {
    let mut hw_cfg: sde_hw_cp_cfg = core::mem::zeroed::<sde_hw_cp_cfg>();
    let mut hw_lm: *mut sde_hw_mixer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_mixer);
    let mut hw_dspp: *mut sde_hw_dspp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_dspp);
    let mut blob: *mut drm_property_blob = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_property_blob);
    let mut num_mixers: u32 = (*(sde_crtc)).num_mixers;
    let mut i: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    let mut feature_enabled: bool = ((0 as i32)) != 0;
    let mut check_feature: Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32> = (Option::<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>::None);
    if ((feature) >= ((((51 as i32)) as u32))) {
        __drm_err(((b"invalid feature %d\n\0".as_ptr()) as *const u8), feature);
        return ((22 as i32)).wrapping_neg();
    }
    check_feature = (*((((&raw mut (check_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset((feature) as isize));
    if ((((match (check_feature) { Some(__f) => __f as usize, None => 0usize }) as u64)) == ((0 as u64))) {
        return (0 as i32);
    }
    memset((((((&raw mut (hw_cfg))) as *mut sde_hw_cp_cfg)) as *mut core::ffi::c_void), (0 as i32), (144u64));
    blob = _sde_cp_get_crtc_feature_data(feature, sde_crtc, sde_crtc_state, (((&raw mut (hw_cfg))) as *mut sde_hw_cp_cfg), (((&raw mut (feature_enabled))) as *mut bool));
    ret = PTR_ERR_OR_ZERO(((blob) as *const core::ffi::c_void));
    if (ret) != 0 {
        return ret;
    }
    (hw_cfg).num_of_mixers = (*(sde_crtc)).num_mixers;
    (hw_cfg).last_feature = (0 as u32);
    (hw_cfg).panel_width = (((((*(sde_crtc_state)).base).adjusted_mode).hdisplay) as u32);
    (hw_cfg).panel_height = (((((*(sde_crtc_state)).base).adjusted_mode).vdisplay) as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_mixers))) { break '__kf_loop_1; }
            hw_dspp = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_dspp;
            if (((!(!(hw_dspp).is_null()))) || (((i) >= ((5 as i32))))) {
                continue '__kf_loop_1;
            }
            (*((((&raw mut (hw_cfg).dspp)) as *mut *mut sde_hw_dspp)).wrapping_offset((i) as isize)) = hw_dspp;
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_cp_crtc_checkfeature\0".as_ptr()) as *const u8), (1570 as i32), ((-1i128) as i32), feature, (hw_cfg).panel_width, (hw_cfg).panel_height, (3235823343 as u32));
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < (num_mixers))) && ((!((ret) != 0))))) { break '__kf_loop_2; }
            hw_lm = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_lm;
            hw_dspp = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_dspp;
            if (!(!(hw_lm).is_null())) {
                ret = ((22 as i32)).wrapping_neg();
                continue '__kf_loop_2;
            }
            (hw_cfg).ctl = ((((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_ctl) as *mut core::ffi::c_void);
            (hw_cfg).mixer_info = ((hw_lm) as *mut core::ffi::c_void);
            (hw_cfg).displayh = ((num_mixers).wrapping_mul(((((*((((&raw mut (*(sde_crtc_state)).lm_roi)) as *mut sde_rect)).wrapping_offset((i) as isize))).w) as u32)));
            (hw_cfg).displayv = ((((*((((&raw mut (*(sde_crtc_state)).lm_roi)) as *mut sde_rect)).wrapping_offset((i) as isize))).h) as u32);
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"check cp feature %d on mixer %d\n\0".as_ptr()) as *const u8), feature, (((*(hw_lm)).idx).wrapping_sub((((1 as i32)) as u32))));
            ret = ((check_feature).unwrap_unchecked())(hw_dspp, (((&raw mut (hw_cfg))) as *mut sde_hw_cp_cfg), sde_crtc);
            if (ret) != 0 {
                break '__kf_loop_2;
            }
        }
    }
    if !(blob).is_null() {
        drm_property_blob_put(blob);
    }
    return ret;
}

// source line 1598
unsafe extern "C" fn _sde_cp_crtc_commit_feature(mut prop_node: *mut sde_cp_node, mut sde_crtc: *mut sde_crtc) {
    let mut hw_cfg: sde_hw_cp_cfg = core::mem::zeroed::<sde_hw_cp_cfg>();
    let mut hw_lm: *mut sde_hw_mixer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_mixer);
    let mut hw_dspp: *mut sde_hw_dspp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_dspp);
    let mut num_mixers: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut feature_enabled: bool = false;
    let mut catalog: *mut sde_mdss_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_mdss_cfg);
    let mut sde_crtc_state: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut commit_feature: Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32> = (Option::<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>::None);
    let mut disable_handler: Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32> = (Option::<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>::None);
    '__lbl_disable_feature: {
        i = (0 as i32);
        ret = (0 as i32);
        feature_enabled = ((0 as i32)) != 0;
        catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_mdss_cfg);
        sde_crtc_state = { {
}
(((((((((*(sde_crtc)).base).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
        if (!(!(sde_crtc_state).is_null())) {
            __drm_err(((b"sde_crtc_state is null\n\0".as_ptr()) as *const u8));
            return;
        }
        memset((((((&raw mut (hw_cfg))) as *mut sde_hw_cp_cfg)) as *mut core::ffi::c_void), (0 as i32), (144u64));
        _sde_cp_get_cached_payload(prop_node, (((&raw mut (hw_cfg))) as *mut sde_hw_cp_cfg), (((&raw mut (feature_enabled))) as *mut bool));
        num_mixers = _sde_cp_get_num_dspp_mixers(sde_crtc);
        (hw_cfg).num_of_mixers = num_mixers;
        (hw_cfg).last_feature = (0 as u32);
        (hw_cfg).panel_width = ((((*(((*(sde_crtc)).base).state)).adjusted_mode).hdisplay) as u32);
        (hw_cfg).panel_height = ((((*(((*(sde_crtc)).base).state)).adjusted_mode).vdisplay) as u32);
        memcpy((((((&raw mut (hw_cfg).skip_planes)) as *mut sde_cp_skip_blend_plane)) as *mut core::ffi::c_void), (((((&raw mut (*(sde_crtc)).skip_blend_planes)) as *mut sde_cp_skip_blend_plane)) as *const core::ffi::c_void), (32u64));
        (hw_cfg).num_ds_enabled = (*(sde_crtc_state)).num_ds_enabled;
        (hw_cfg).overfetch_lines_on_top = ((((((((*((((&raw mut ((*(sde_crtc_state)).user_roi_list).spr_roi)) as *mut drm_clip_rect)).wrapping_offset(((0 as i32)) as isize))).y1) as i32)).wrapping_sub(((((*((((&raw mut ((*(sde_crtc_state)).user_roi_list).roi)) as *mut drm_clip_rect)).wrapping_offset(((0 as i32)) as isize))).y1) as i32)))) as u32);
        (hw_cfg).overfetch_lines_on_bottom = ((((((((*((((&raw mut ((*(sde_crtc_state)).user_roi_list).roi)) as *mut drm_clip_rect)).wrapping_offset(((0 as i32)) as isize))).y2) as i32)).wrapping_sub(((((*((((&raw mut ((*(sde_crtc_state)).user_roi_list).spr_roi)) as *mut drm_clip_rect)).wrapping_offset(((0 as i32)) as isize))).y2) as i32)))) as u32);
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_cp_crtc_commit_feature\0".as_ptr()) as *const u8), (1631 as i32), ((-1i128) as i32), (*(prop_node)).feature, (hw_cfg).panel_width, (hw_cfg).panel_height, (3235823343 as u32));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (num_mixers))) { break '__kf_loop_1; }
                hw_dspp = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_dspp;
                if (((!(!(hw_dspp).is_null()))) || (((i) >= ((5 as i32))))) {
                    continue '__kf_loop_1;
                }
                (*((((&raw mut (hw_cfg).dspp)) as *mut *mut sde_hw_dspp)).wrapping_offset((i) as isize)) = hw_dspp;
            }
        }
        if (((((*(prop_node)).feature) >= ((((51 as i32)) as u32)))) || (((((match ((*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((*(prop_node)).feature) as isize))) { Some(__f) => __f as usize, None => 0usize }) as u64)) == ((0 as u64))))) {
            ret = ((22 as i32)).wrapping_neg();
        } else {
            commit_feature = (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((*(prop_node)).feature) as isize));
            catalog = (*(get_kms((((&raw mut (*(sde_crtc)).base)) as *mut drm_crtc)))).catalog;
            (hw_cfg).broadcast_disabled = (((*(catalog)).dma_cfg).broadcast_disabled) != 0;
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((((i) as u32)) < (num_mixers))) && ((!((ret) != 0))))) { break '__kf_loop_2; }
                    hw_lm = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_lm;
                    hw_dspp = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_dspp;
                    if (!(!(hw_lm).is_null())) {
                        ret = ((22 as i32)).wrapping_neg();
                        continue '__kf_loop_2;
                    }
                    (hw_cfg).ctl = ((((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_ctl) as *mut core::ffi::c_void);
                    (hw_cfg).mixer_info = ((hw_lm) as *mut core::ffi::c_void);
                    (hw_cfg).displayh = ((num_mixers).wrapping_mul(((*(hw_lm)).cfg).out_width));
                    (hw_cfg).displayv = ((*(hw_lm)).cfg).out_height;
                    ret = ((commit_feature).unwrap_unchecked())(hw_dspp, (((&raw mut (hw_cfg))) as *mut sde_hw_cp_cfg), sde_crtc);
                    if (ret) != 0 {
                        break '__kf_loop_2;
                    }
                }
            }
            if (ret) != 0 {
                __drm_err(((b"failed to %s feature %d\n\0".as_ptr()) as *const u8), (if (((feature_enabled) as i32)) != 0 { ((b"enable\0".as_ptr()) as *mut u8) } else { ((b"disable\0".as_ptr()) as *mut u8) }), (*(prop_node)).feature);
                break '__lbl_disable_feature;
            }
        }
        if feature_enabled {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"Add feature to active list %d\n\0".as_ptr()) as *const u8), (*(prop_node)).property_id);
            _sde_cp_update_list(prop_node, sde_crtc, ((0 as i32)) != 0);
        } else {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"remove feature from active list %d\n\0".as_ptr()) as *const u8), (*(prop_node)).property_id);
            list_del_init((((&raw mut (*(prop_node)).cp_active_list)) as *mut list_head));
        }
        list_del_init((((&raw mut (*(prop_node)).cp_dirty_list)) as *mut list_head));
        return;
    } // label: disable_feature
    ret = (0 as i32);
    if ((((match ((*((((&raw mut (crtc_feature_disable_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((*(prop_node)).feature) as isize))) { Some(__f) => __f as usize, None => 0usize }) as u64)) != ((0 as u64))) {
        disable_handler = (*((((&raw mut (crtc_feature_disable_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((*(prop_node)).feature) as isize));
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as u32)) < (num_mixers))) && ((!((ret) != 0))))) { break '__kf_loop_3; }
                hw_lm = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_lm;
                hw_dspp = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_dspp;
                if (!(!(hw_lm).is_null())) {
                    ret = ((22 as i32)).wrapping_neg();
                    continue '__kf_loop_3;
                }
                (hw_cfg).ctl = ((((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_ctl) as *mut core::ffi::c_void);
                (hw_cfg).mixer_info = ((hw_lm) as *mut core::ffi::c_void);
                (hw_cfg).displayh = ((num_mixers).wrapping_mul(((*(hw_lm)).cfg).out_width));
                (hw_cfg).displayv = ((*(hw_lm)).cfg).out_height;
                ret = ((disable_handler).unwrap_unchecked())(hw_dspp, (((&raw mut (hw_cfg))) as *mut sde_hw_cp_cfg), sde_crtc);
            }
        }
        list_del_init((((&raw mut (*(prop_node)).cp_active_list)) as *mut list_head));
        list_del_init((((&raw mut (*(prop_node)).cp_dirty_list)) as *mut list_head));
    }
}

// source line 1768
unsafe extern "C" fn _flush_sb_dma_hw(mut active_ctls: *mut i32, mut ctl: *mut sde_hw_ctl, mut list_size: u32, mut dpu_idx: u32) {
    let mut j: u32 = 0 as u32;
    let mut dma_ops: *mut sde_hw_reg_dma_ops = sde_reg_dma_get_ops(dpu_idx);
    if (!(!(dma_ops).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]dma ops is NULL\n\0".as_ptr()) as *const u8), ((b"_flush_sb_dma_hw\0".as_ptr()) as *const u8), (1776 as i32)) };
        return;
    }
    {
        j = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((j) < (list_size))) { break '__kf_loop_1; }
            if (((*(active_ctls).wrapping_offset((j) as isize))) == ((*(ctl)).idx)) {
                break '__kf_loop_1;
            } else {
                if (((*(active_ctls).wrapping_offset((j) as isize))) == ((0 as i32))) {
                    (*(active_ctls).wrapping_offset((j) as isize)) = (*(ctl)).idx;
                    (((*(dma_ops)).last_command_sb).unwrap_unchecked())(ctl, (((1 as i32)) as u32), (((1 as i32)) as u32));
                    break '__kf_loop_1;
                }
            }
        }
    }
}

// source line 1792
unsafe extern "C" fn _sde_cp_dspp_flush_helper(mut sde_crtc: *mut sde_crtc, mut feature: u32) {
    let mut i: u32 = 0 as u32;
    let mut sub_blk: u32 = 0 as u32;
    let mut num_mixers: u32 = 0 as u32;
    let mut dspp: *mut sde_hw_dspp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_dspp);
    let mut ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    let mut active_ctls: [i32; 6] = core::mem::zeroed::<[i32; 6]>();
    if (((!(!(sde_crtc).is_null()))) || (((feature) >= ((((51 as i32)) as u32))))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid args: sde_crtc %s for feature %d\0".as_ptr()) as *const u8), ((b"_sde_cp_dspp_flush_helper\0".as_ptr()) as *const u8), (1801 as i32), (if !(sde_crtc).is_null() { ((b"valid\0".as_ptr()) as *mut u8) } else { ((b"invalid\0".as_ptr()) as *mut u8) }), feature) };
        return;
    }
    num_mixers = _sde_cp_get_num_dspp_mixers(sde_crtc);
    sub_blk = (((*((((&raw const (dspp_feature_to_sub_blk_tbl))) as *const i32)).wrapping_offset((feature) as isize))) as u32);
    memset((((((&raw mut (active_ctls))) as *mut [i32; 6])) as *mut core::ffi::c_void), (0 as i32), (24u64));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_mixers))) { break '__kf_loop_1; }
            ctl = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_ctl;
            dspp = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_dspp;
            if ((((!(ctl).is_null()) && (!(dspp).is_null()))) && ((((*(ctl)).ops).update_bitmask_dspp_subblk).is_some())) {
                if ((feature) == ((((33 as i32)) as u32))) {
                    if (!((*(dspp)).sb_dma_in_use)) {
                        continue '__kf_loop_1;
                    }
                    (*(dspp)).sb_dma_in_use = ((0 as i32)) != 0;
                    _flush_sb_dma_hw((((&raw mut (active_ctls))) as *mut i32), ctl, (((6 as u64)) as u32), (*(dspp)).dpu_idx);
                    ((((*(ctl)).ops).update_bitmask_dspp_subblk).unwrap_unchecked())(ctl, (*(dspp)).idx, sub_blk, ((1 as i32)) != 0);
                } else {
                    ((((*(ctl)).ops).update_bitmask_dspp_subblk).unwrap_unchecked())(ctl, (*(dspp)).idx, sub_blk, ((1 as i32)) != 0);
                    if ((feature) == ((((48 as i32)) as u32))) {
                        ((((*(ctl)).ops).update_bitmask_dspp_subblk).unwrap_unchecked())(ctl, (*(dspp)).idx, (((21 as i32)) as u32), ((1 as i32)) != 0);
                    }
                }
            }
        }
    }
}

// source line 1833
unsafe extern "C" fn _sde_cp_crtc_check_pu_features(mut crtc: *mut drm_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut j: i32 = (0 as i32);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut sde_crtc_state: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut hw_cfg: sde_hw_cp_cfg = core::mem::zeroed::<sde_hw_cp_cfg>();
    let mut hw_dspp: *mut sde_hw_dspp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_dspp);
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut conn_iter: drm_connector_list_iter = core::mem::zeroed::<drm_connector_list_iter>();
    let mut sde_conn_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    if (!(!(crtc).is_null())) {
        __drm_err(((b"invalid crtc %pK\n\0".as_ptr()) as *const u8), crtc);
        return ((22 as i32)).wrapping_neg();
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    if (!(!(sde_crtc).is_null())) {
        __drm_err(((b"invalid sde_crtc %pK\n\0".as_ptr()) as *const u8), sde_crtc);
        return ((22 as i32)).wrapping_neg();
    }
    sde_crtc_state = { {
}
((((((((*(crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    if (!(!(sde_crtc_state).is_null())) {
        __drm_err(((b"invalid sde_crtc_state %pK\n\0".as_ptr()) as *const u8), sde_crtc_state);
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_crtc)).num_mixers))) { break '__kf_loop_1; }
            if (!(!(((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_lm).is_null())) {
                __drm_err(((b"invalid lm in mixer %d\n\0".as_ptr()) as *const u8), i);
                return ((22 as i32)).wrapping_neg();
            }
            if (!(!(((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_ctl).is_null())) {
                __drm_err(((b"invalid ctl in mixer %d\n\0".as_ptr()) as *const u8), i);
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    if ((((*(sde_crtc_state)).user_roi_list).num_rects) == ((0 as u32))) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"no partial update required\n\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    memset((((((&raw mut (hw_cfg))) as *mut sde_hw_cp_cfg)) as *mut core::ffi::c_void), (0 as i32), (144u64));
    (hw_cfg).num_of_mixers = (*(sde_crtc)).num_mixers;
    (hw_cfg).panel_height = (((((*(sde_crtc_state)).base).adjusted_mode).vdisplay) as u32);
    (hw_cfg).panel_width = (((((*(sde_crtc_state)).base).adjusted_mode).hdisplay) as u32);
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((hw_cfg).num_of_mixers))) { break '__kf_loop_2; }
            (*((((&raw mut (hw_cfg).dspp)) as *mut *mut sde_hw_dspp)).wrapping_offset((i) as isize)) = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_dspp;
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_3; }
            let mut check_pu_feature: Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32> = (*((((&raw mut (check_crtc_pu_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset((i) as isize));
            if (((!((check_pu_feature).is_some()))) || ((!(((((((*(sde_crtc)).cp_pu_feature_mask) as u64)) & ((((1 as u64)) << ((i) as u32))))) != 0)))) {
                continue '__kf_loop_3;
            }
            if ((((i) == ((0 as i32)))) && (((*(sde_crtc_state)).num_ds_enabled) != 0)) {
                drm_connector_list_iter_begin((*(crtc)).dev, (((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
                '__kf_loop_4: while !({ let __v: *mut drm_connector = drm_connector_list_iter_next((((&raw mut (conn_iter))) as *mut drm_connector_list_iter)); conn = __v; __v }).is_null() {
                    if ((!((*(conn)).state).is_null()) && ((((*((*(conn)).state)).crtc) != (crtc)))) {
                        continue '__kf_loop_4;
                    }
                    if (((*(conn)).connector_type) == ((15 as i32))) {
                        continue '__kf_loop_4;
                    }
                    sde_conn_state = { {
}
((((((((*(conn)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
                    break '__kf_loop_4;
                }
                drm_connector_list_iter_end((((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
                if (!(!(sde_conn_state).is_null())) {
                    __drm_err(((b"invalid sde_conn_state %pK\n\0".as_ptr()) as *const u8), sde_conn_state);
                    return ((22 as i32)).wrapping_neg();
                }
                (hw_cfg).payload = (((if (((*(sde_conn_state)).rois).num_rects) != 0 { (((&raw mut (*(sde_conn_state)).rois)) as *mut msm_roi_list) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_roi_list) })) as *mut core::ffi::c_void);
                (hw_cfg).len = (((72u64)) as u32);
            } else {
                (hw_cfg).payload = (((if (((*(sde_crtc_state)).user_roi_list).num_rects) != 0 { (((&raw mut (*(sde_crtc_state)).user_roi_list)) as *mut msm_roi_list) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_roi_list) })) as *mut core::ffi::c_void);
                (hw_cfg).len = (((72u64)) as u32);
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_cp_crtc_check_pu_features\0".as_ptr()) as *const u8), (1922 as i32), ((-1i128) as i32), i, (hw_cfg).panel_width, (hw_cfg).panel_height, (3235823343 as u32));
            {
                j = (0 as i32);
                let mut __kf_first_5: bool = true;
                '__kf_loop_5: loop {
                    if __kf_first_5 { __kf_first_5 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < ((hw_cfg).num_of_mixers))) { break '__kf_loop_5; }
                    hw_dspp = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((j) as isize))).hw_dspp;
                    (hw_cfg).mixer_info = ((((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((j) as isize))).hw_lm) as *mut core::ffi::c_void);
                    (hw_cfg).ctl = ((((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((j) as isize))).hw_ctl) as *mut core::ffi::c_void);
                    (hw_cfg).displayh = (((hw_cfg).num_of_mixers).wrapping_mul(((((*((((&raw mut (*(sde_crtc_state)).lm_roi)) as *mut sde_rect)).wrapping_offset((j) as isize))).w) as u32)));
                    (hw_cfg).displayv = ((((*((((&raw mut (*(sde_crtc_state)).lm_roi)) as *mut sde_rect)).wrapping_offset((j) as isize))).h) as u32);
                    ret = ((check_pu_feature).unwrap_unchecked())(hw_dspp, (((&raw mut (hw_cfg))) as *mut sde_hw_cp_cfg), sde_crtc);
                    if (ret) != 0 {
                        __drm_err(((b"failed pu feature %d in mixer %d\n\0".as_ptr()) as *const u8), i, j);
                        return ((11 as i32)).wrapping_neg();
                    }
                }
            }
        }
    }
    return ret;
}

// source line 1945
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cp_crtc_check_properties(mut crtc: *mut drm_crtc, mut state: *mut drm_crtc_state) -> i32 {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut sde_crtc_state: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut old_mode: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
    let mut new_mode: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut feature: u32 = 0 as u32;
    '__lbl_exit: {
        sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
        sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
        ret = (0 as i32);
        if (((((!(!(crtc).is_null()))) || ((!(!((*(crtc)).dev).is_null()))))) || ((!(!(state).is_null())))) {
            __drm_err(((b"invalid crtc %pK dev %pK state %pK\n\0".as_ptr()) as *const u8), crtc, (if !(crtc).is_null() { (*(crtc)).dev } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device) }), state);
            return ((22 as i32)).wrapping_neg();
        }
        sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
        if (!(!(sde_crtc).is_null())) {
            __drm_err(((b"invalid sde_crtc %pK\n\0".as_ptr()) as *const u8), sde_crtc);
            return ((22 as i32)).wrapping_neg();
        }
        sde_crtc_state = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
        if (!(!(sde_crtc_state).is_null())) {
            __drm_err(((b"invalid sde_crtc_state %pK\n\0".as_ptr()) as *const u8), sde_crtc_state);
            return ((22 as i32)).wrapping_neg();
        }
        old_mode = (((&raw mut (*((*(crtc)).state)).adjusted_mode)) as *mut drm_display_mode);
        new_mode = (((&raw mut (*(state)).adjusted_mode)) as *mut drm_display_mode);
        if (((((((*(old_mode)).hdisplay) as i32)) != ((((*(new_mode)).hdisplay) as i32)))) || ((((((*(old_mode)).vdisplay) as i32)) != ((((*(new_mode)).vdisplay) as i32))))) {
            sde_cp_crtc_res_change(crtc);
        }
        mutex_lock((((&raw mut (*(sde_crtc)).crtc_cp_lock)) as *mut mutex));
        ret = _sde_cp_crtc_check_pu_features(crtc);
        if (ret) != 0 {
            __drm_err(((b"failed check pu features, ret %d\n\0".as_ptr()) as *const u8), ret);
            break '__lbl_exit;
        }
        if (!(((*(sde_crtc_state)).cp_prop_cnt) != 0)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"State dirty list is empty\n\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(sde_crtc_state)).cp_prop_cnt))) { break '__kf_loop_1; }
                feature = (*((((&raw mut (*(sde_crtc_state)).cp_dirty_list)) as *mut u32)).wrapping_offset((i) as isize));
                ret = _sde_cp_crtc_checkfeature(feature, sde_crtc, sde_crtc_state);
                if (ret) != 0 {
                    __drm_err(((b"failed check on cp properties\n\0".as_ptr()) as *const u8));
                    break '__lbl_exit;
                }
            }
        }
    } // label: exit
    mutex_unlock((((&raw mut (*(sde_crtc)).crtc_cp_lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 2008
unsafe extern "C" fn _sde_cp_crtc_update_pu_features(mut crtc: *mut drm_crtc, mut need_flush: *mut bool) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut j: i32 = (0 as i32);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut sde_crtc_state: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut hw_cfg: sde_hw_cp_cfg = core::mem::zeroed::<sde_hw_cp_cfg>();
    let mut hw_dspp: *mut sde_hw_dspp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_dspp);
    let mut hw_lm: *mut sde_hw_mixer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_mixer);
    let mut catalog: *mut sde_mdss_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_mdss_cfg);
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut conn_iter: drm_connector_list_iter = core::mem::zeroed::<drm_connector_list_iter>();
    let mut sde_conn_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    if (!(!(need_flush).is_null())) {
        __drm_err(((b"invalid need_flush %pK\n\0".as_ptr()) as *const u8), need_flush);
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(crtc).is_null())) {
        __drm_err(((b"invalid crtc %pK\n\0".as_ptr()) as *const u8), crtc);
        return ((22 as i32)).wrapping_neg();
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    if (!(!(sde_crtc).is_null())) {
        __drm_err(((b"invalid sde_crtc %pK\n\0".as_ptr()) as *const u8), sde_crtc);
        return ((22 as i32)).wrapping_neg();
    }
    sde_crtc_state = { {
}
((((((((*(crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    if (!(!(sde_crtc_state).is_null())) {
        __drm_err(((b"invalid sde_crtc_state %pK\n\0".as_ptr()) as *const u8), sde_crtc_state);
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_crtc)).num_mixers))) { break '__kf_loop_1; }
            if (!(!(((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_lm).is_null())) {
                __drm_err(((b"invalid lm in mixer %d\n\0".as_ptr()) as *const u8), i);
                return ((22 as i32)).wrapping_neg();
            }
            if (!(!(((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_ctl).is_null())) {
                __drm_err(((b"invalid ctl in mixer %d\n\0".as_ptr()) as *const u8), i);
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    catalog = (*(get_kms((((&raw mut (*(sde_crtc)).base)) as *mut drm_crtc)))).catalog;
    memset((((((&raw mut (hw_cfg))) as *mut sde_hw_cp_cfg)) as *mut core::ffi::c_void), (0 as i32), (144u64));
    (hw_cfg).num_of_mixers = _sde_cp_get_num_dspp_mixers(sde_crtc);
    (hw_cfg).broadcast_disabled = (((*(catalog)).dma_cfg).broadcast_disabled) != 0;
    (hw_cfg).panel_height = ((((*(((*(sde_crtc)).base).state)).adjusted_mode).vdisplay) as u32);
    (hw_cfg).panel_width = ((((*(((*(sde_crtc)).base).state)).adjusted_mode).hdisplay) as u32);
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((hw_cfg).num_of_mixers))) { break '__kf_loop_2; }
            (*((((&raw mut (hw_cfg).dspp)) as *mut *mut sde_hw_dspp)).wrapping_offset((i) as isize)) = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_dspp;
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_3; }
            let mut set_pu_feature: Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32> = (*((((&raw mut (set_crtc_pu_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset((i) as isize));
            if (((!((set_pu_feature).is_some()))) || ((!(((((((*(sde_crtc)).cp_pu_feature_mask) as u64)) & ((((1 as u64)) << ((i) as u32))))) != 0)))) {
                continue '__kf_loop_3;
            }
            if ((((i) == ((0 as i32)))) && (((*(sde_crtc_state)).num_ds_enabled) != 0)) {
                drm_connector_list_iter_begin((*(crtc)).dev, (((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
                '__kf_loop_4: while !({ let __v: *mut drm_connector = drm_connector_list_iter_next((((&raw mut (conn_iter))) as *mut drm_connector_list_iter)); conn = __v; __v }).is_null() {
                    if ((!((*(conn)).state).is_null()) && ((((*((*(conn)).state)).crtc) != (crtc)))) {
                        continue '__kf_loop_4;
                    }
                    if (((*(conn)).connector_type) == ((15 as i32))) {
                        continue '__kf_loop_4;
                    }
                    sde_conn_state = { {
}
((((((((*(conn)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
                    break '__kf_loop_4;
                }
                drm_connector_list_iter_end((((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
                if (!(!(sde_conn_state).is_null())) {
                    __drm_err(((b"invalid sde_conn_state %pK\n\0".as_ptr()) as *const u8), sde_conn_state);
                    return ((22 as i32)).wrapping_neg();
                }
                (hw_cfg).payload = (((if (((*(sde_conn_state)).rois).num_rects) != 0 { (((&raw mut (*(sde_conn_state)).rois)) as *mut msm_roi_list) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_roi_list) })) as *mut core::ffi::c_void);
                (hw_cfg).len = (((72u64)) as u32);
            } else {
                (hw_cfg).payload = (((if (((*(sde_crtc_state)).user_roi_list).num_rects) != 0 { (((&raw mut (*(sde_crtc_state)).user_roi_list)) as *mut msm_roi_list) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_roi_list) })) as *mut core::ffi::c_void);
                (hw_cfg).len = (((72u64)) as u32);
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_cp_crtc_update_pu_features\0".as_ptr()) as *const u8), (2099 as i32), ((-1i128) as i32), i, (hw_cfg).panel_width, (hw_cfg).panel_height, (3235823343 as u32));
            {
                j = (0 as i32);
                let mut __kf_first_5: bool = true;
                '__kf_loop_5: loop {
                    if __kf_first_5 { __kf_first_5 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < ((hw_cfg).num_of_mixers))) { break '__kf_loop_5; }
                    hw_lm = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((j) as isize))).hw_lm;
                    hw_dspp = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((j) as isize))).hw_dspp;
                    (hw_cfg).mixer_info = ((hw_lm) as *mut core::ffi::c_void);
                    (hw_cfg).ctl = ((((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((j) as isize))).hw_ctl) as *mut core::ffi::c_void);
                    (hw_cfg).displayh = (((hw_cfg).num_of_mixers).wrapping_mul(((*(hw_lm)).cfg).out_width));
                    (hw_cfg).displayv = ((*(hw_lm)).cfg).out_height;
                    ret = ((set_pu_feature).unwrap_unchecked())(hw_dspp, (((&raw mut (hw_cfg))) as *mut sde_hw_cp_cfg), sde_crtc);
                    if ((ret) < ((0 as i32))) {
                        __drm_err(((b"failed pu feature %d in mixer %d\n\0".as_ptr()) as *const u8), i, j);
                        return ret;
                    } else {
                        if ((ret) == ((0 as i32))) {
                            _sde_cp_dspp_flush_helper(sde_crtc, (*((((&raw mut (sde_cp_crtc_pu_to_feature))) as *mut u32)).wrapping_offset((i) as isize)));
                            (*(need_flush)) = ((1 as i32)) != 0;
                        }
                    }
                }
            }
        }
    }
    return (0 as i32);
}

// source line 2127
unsafe extern "C" fn _sde_clear_ltm_merge_mode(mut sde_crtc: *mut sde_crtc) {
    let mut num_mixers: u32 = (0 as u32);
    let mut i: u32 = (0 as u32);
    let mut ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    let mut hw_dspp: *mut sde_hw_dspp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_dspp);
    let mut irq_flags: u64 = 0 as u64;
    num_mixers = _sde_cp_get_num_dspp_mixers(sde_crtc);
    if (!((num_mixers) != 0)) {
        __drm_err(((b"no mixers for this crtc\n\0".as_ptr()) as *const u8));
        return;
    }
    {
        {
            (1 as i32);
            irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(sde_crtc)).ltm_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if (!((*(sde_crtc)).ltm_merge_clear_pending)) {
        spin_unlock_irqrestore((((&raw mut (*(sde_crtc)).ltm_lock)) as *mut spinlock), irq_flags);
        return;
    }
    _sde_cp_dspp_flush_helper(sde_crtc, (((26 as i32)) as u32));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_mixers))) { break '__kf_loop_1; }
            hw_dspp = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_dspp;
            ctl = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_ctl;
            if (((((!(!(hw_dspp).is_null()))) || ((!(!(ctl).is_null()))))) || (((i) >= ((((5 as i32)) as u32))))) {
                continue '__kf_loop_1;
            }
            if (((*(hw_dspp)).ops).clear_ltm_merge_mode).is_some() {
                ((((*(hw_dspp)).ops).clear_ltm_merge_mode).unwrap_unchecked())(hw_dspp);
            }
            if (((*(ctl)).ops).update_bitmask_dspp).is_some() {
                ((((*(ctl)).ops).update_bitmask_dspp).unwrap_unchecked())(ctl, (*(hw_dspp)).idx, ((1 as i32)) != 0);
            }
        }
    }
    (*(sde_crtc)).ltm_merge_clear_pending = ((0 as i32)) != 0;
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_clear_ltm_merge_mode\0".as_ptr()) as *const u8), (2159 as i32), ((-1i128) as i32), (if !((((&raw mut (*(sde_crtc)).base)) as *mut drm_crtc)).is_null() { ((*((((&raw mut (*(sde_crtc)).base)) as *mut drm_crtc))).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), num_mixers, (((*(sde_crtc)).ltm_merge_clear_pending) as i32), (3235823343 as u32));
    spin_unlock_irqrestore((((&raw mut (*(sde_crtc)).ltm_lock)) as *mut spinlock), irq_flags);
}

// source line 2163
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cp_crtc_apply_properties(mut crtc: *mut drm_crtc) {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut set_dspp_flush: bool = false;
    let mut set_lm_flush: bool = false;
    let mut prop_node: *mut sde_cp_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cp_node);
    let mut n: *mut sde_cp_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cp_node);
    let mut ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    let mut num_mixers: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut need_flush: bool = false;
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut disable_pending_cp: bool = false;
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut demura_sw_fuse: u32 = 0 as u32;
    '__lbl_exit: {
        sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
        set_dspp_flush = ((0 as i32)) != 0;
        set_lm_flush = ((0 as i32)) != 0;
        prop_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cp_node);
        n = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cp_node);
        num_mixers = (0 as u32);
        i = (0 as u32);
        rc = (0 as i32);
        need_flush = ((0 as i32)) != 0;
        disable_pending_cp = ((0 as i32)) != 0;
        kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
        demura_sw_fuse = (0 as u32);
        if (((!(!(crtc).is_null()))) || ((!(!((*(crtc)).dev).is_null())))) {
            __drm_err(((b"invalid crtc %pK dev %pK\n\0".as_ptr()) as *const u8), crtc, (if !(crtc).is_null() { (*(crtc)).dev } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device) }));
            return;
        }
        sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
        if (!(!(sde_crtc).is_null())) {
            __drm_err(((b"invalid sde_crtc %pK\n\0".as_ptr()) as *const u8), sde_crtc);
            return;
        }
        cstate = { {
}
((((((((*(crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
        if (!(!(cstate).is_null())) {
            __drm_err(((b"invalid sde_crtc_state %pK\n\0".as_ptr()) as *const u8), cstate);
            return;
        }
        num_mixers = _sde_cp_get_num_dspp_mixers(sde_crtc);
        if (!((num_mixers) != 0)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"no mixers for this crtc\n\0".as_ptr()) as *const u8));
            return;
        }
        kms = get_kms(crtc);
        if (!(!(kms).is_null())) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"!kms = %d\n\0".as_ptr()) as *const u8), (((!(!(kms).is_null()))) as i32));
        } else {
            if sde_in_trusted_vm(((kms) as *const sde_kms)) {
                demura_sw_fuse = (((1 as i32)) as u32);
            } else {
                if !((*(kms)).hw_sw_fuse).is_null() {
                    demura_sw_fuse = sde_hw_get_demura_sw_fuse_value((*(kms)).hw_sw_fuse);
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"demura_sw_fuse value: 0x%x\n\0".as_ptr()) as *const u8), demura_sw_fuse);
                }
            }
        }
        _sde_cp_flush_properties(crtc);
        _sde_cp_check_mdnie_art_done(crtc);
        mutex_lock((((&raw mut (*(sde_crtc)).crtc_cp_lock)) as *mut mutex));
        _sde_clear_ltm_merge_mode(sde_crtc);
        disable_pending_cp = (*(sde_crtc)).disable_pending_cp;
        (*(sde_crtc)).disable_pending_cp = ((0 as i32)) != 0;
        if (((((((list_empty((((((&raw mut (*(sde_crtc)).cp_dirty_list)) as *mut list_head)) as *const list_head))) != 0) && ((list_empty((((((&raw mut (*(sde_crtc)).ad_dirty)) as *mut list_head)) as *const list_head))) != 0))) && ((list_empty((((((&raw mut (*(sde_crtc)).ad_active)) as *mut list_head)) as *const list_head))) != 0))) && ((list_empty((((((&raw mut (*(sde_crtc)).cp_active_list)) as *mut list_head)) as *const list_head))) != 0)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"all lists are empty\n\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        {
            { { let __v: *mut sde_cp_node = { {
}
((((((((*((((&raw mut (*(sde_crtc)).cp_dirty_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cp_node) }; prop_node = __v; __v }; { let __v: *mut sde_cp_node = { {
}
(((((((((*(prop_node)).cp_dirty_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cp_node) }; n = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut sde_cp_node = n; prop_node = __v; __v }; { let __v: *mut sde_cp_node = { {
}
(((((((((*(n)).cp_dirty_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cp_node) }; n = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(prop_node)).cp_dirty_list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(sde_crtc)).cp_dirty_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if (((((((((*(prop_node)).feature) == ((((37 as i32)) as u32)))) || ((((*(prop_node)).feature) == ((((38 as i32)) as u32)))))) || ((((*(prop_node)).feature) == ((((40 as i32)) as u32)))))) && (((demura_sw_fuse) != ((((1 as i32)) as u32))))) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"demura_sw_fuse is not enabled: 0x%x\n\0".as_ptr()) as *const u8), demura_sw_fuse);
                } else {
                    _sde_cp_crtc_commit_feature(prop_node, sde_crtc);
                    _sde_cp_dspp_flush_helper(sde_crtc, (*(prop_node)).feature);
                    if ((((((*(prop_node)).is_dspp_feature) as i32)) != 0) && ((!((*(prop_node)).lm_flush_override)))) {
                        set_dspp_flush = ((1 as i32)) != 0;
                    } else {
                        set_lm_flush = ((1 as i32)) != 0;
                    }
                }
            }
        }
        rc = _sde_cp_crtc_update_pu_features(crtc, (((&raw mut (need_flush))) as *mut bool));
        if (rc) != 0 {
            __drm_err(((b"failed to set pu features, skip cp updates\n\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        } else {
            if need_flush {
                set_dspp_flush = ((1 as i32)) != 0;
                set_lm_flush = ((1 as i32)) != 0;
            }
        }
        _sde_cp_dspp_flush_helper(sde_crtc, (((33 as i32)) as u32));
        if (!((list_empty((((((&raw mut (*(sde_crtc)).ad_active)) as *mut list_head)) as *const list_head))) != 0)) {
            _sde_cp_ad_set_prop(sde_crtc, (((11 as i32)) as u32));
            set_dspp_flush = ((1 as i32)) != 0;
        }
        {
            { { let __v: *mut sde_cp_node = { {
}
((((((((*((((&raw mut (*(sde_crtc)).ad_dirty)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cp_node) }; prop_node = __v; __v }; { let __v: *mut sde_cp_node = { {
}
(((((((((*(prop_node)).cp_dirty_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cp_node) }; n = __v; __v } };
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut sde_cp_node = n; prop_node = __v; __v }; { let __v: *mut sde_cp_node = { {
}
(((((((((*(n)).cp_dirty_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cp_node) }; n = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(prop_node)).cp_dirty_list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(sde_crtc)).ad_dirty)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                _sde_cp_crtc_commit_feature(prop_node, sde_crtc);
                set_dspp_flush = ((1 as i32)) != 0;
            }
        }
        {
            i = (0 as u32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_mixers))) { break '__kf_loop_3; }
                ctl = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_ctl;
                if (!(!(ctl).is_null())) {
                    continue '__kf_loop_3;
                }
                if (((((((set_dspp_flush) as i32)) != 0) && ((((*(ctl)).ops).update_bitmask_dspp).is_some()))) && (!(((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_dspp).is_null())) {
                    ((((*(ctl)).ops).update_bitmask_dspp).unwrap_unchecked())(ctl, (*(((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_dspp)).idx, ((1 as i32)) != 0);
                }
                if (((((((set_lm_flush) as i32)) != 0) && ((((*(ctl)).ops).update_bitmask_mixer).is_some()))) && (!(((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_lm).is_null())) {
                    ((((*(ctl)).ops).update_bitmask_mixer).unwrap_unchecked())(ctl, (*(((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_lm)).idx, ((1 as i32)) != 0);
                }
            }
        }
    } // label: exit
    mutex_unlock((((&raw mut (*(sde_crtc)).crtc_cp_lock)) as *mut mutex));
    if disable_pending_cp {
        sde_cp_disable_features(crtc);
    }
}

// source line 2289
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cp_reset_unsupported_feature_wrappers(mut catalog: *mut sde_mdss_cfg) {
    if (!(!(catalog).is_null())) {
        __drm_err(((b"invalid catalog\n\0".as_ptr()) as *const u8));
        return;
    }
    if (!(((*(catalog)).rc_count) != 0)) {
        (*((((&raw mut (check_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((34 as i32)) as isize)) = Some(_feature_unsupported);
        (*((((&raw mut (check_crtc_pu_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((0 as i32)) as isize)) = Some(_feature_unsupported);
        (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((34 as i32)) as isize)) = Some(_feature_unsupported);
        (*((((&raw mut (set_crtc_pu_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((0 as i32)) as isize)) = Some(_feature_unsupported);
    }
    if (!(((*(catalog)).demura_count) != 0)) {
        (*((((&raw mut (check_crtc_pu_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((2 as i32)) as isize)) = Some(_feature_unsupported);
        (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((37 as i32)) as isize)) = Some(_feature_unsupported);
        (*((((&raw mut (set_crtc_pu_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((2 as i32)) as isize)) = Some(_feature_unsupported);
    }
    if (!(((*(catalog)).spr_count) != 0)) {
        (*((((&raw mut (check_crtc_pu_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((1 as i32)) as isize)) = Some(_feature_unsupported);
        (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((35 as i32)) as isize)) = Some(_feature_unsupported);
        (*((((&raw mut (set_crtc_pu_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((1 as i32)) as isize)) = Some(_feature_unsupported);
    }
    return;
}

// source line 2328
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cp_crtc_install_properties(mut crtc: *mut drm_crtc) {
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut catalog: *mut sde_mdss_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_mdss_cfg);
    let mut features: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit: {
        '__lbl_lm_property: {
            kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
            sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
            catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_mdss_cfg);
            features = (0 as u64);
            i = (0 as i32);
            if (((((!(!(crtc).is_null()))) || ((!(!((*(crtc)).dev).is_null()))))) || ((!(!((*((*(crtc)).dev)).dev_private).is_null())))) {
                __drm_err(((b"invalid crtc %pK dev %pK\n\0".as_ptr()) as *const u8), crtc, (if !(crtc).is_null() { (*(crtc)).dev } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device) }));
                return;
            }
            sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
            if (!(!(sde_crtc).is_null())) {
                __drm_err(((b"sde_crtc %pK\n\0".as_ptr()) as *const u8), sde_crtc);
                return;
            }
            kms = get_kms(crtc);
            if (((!(!(kms).is_null()))) || ((!(!((*(kms)).catalog).is_null())))) {
                __drm_err(((b"invalid sde kms %pK catalog %pK sde_crtc %pK\n\0".as_ptr()) as *const u8), kms, (if !(kms).is_null() { (*(kms)).catalog } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_mdss_cfg) }), sde_crtc);
                return;
            }
            mutex_lock((((&raw mut (*(sde_crtc)).crtc_cp_lock)) as *mut mutex));
            if (!((list_empty((((((&raw mut (*(sde_crtc)).cp_feature_list)) as *mut list_head)) as *const list_head))) != 0)) {
                break '__lbl_exit;
            }
            catalog = (*(kms)).catalog;
            r#priv = (((*((*(crtc)).dev)).dev_private) as *mut msm_drm_private);
            if (!(!((*(r#priv)).cp_property).is_null())) {
                (*(r#priv)).cp_property = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((408 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((408 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut *mut drm_property);
                {
                    (*((((&raw mut (dspp_prop_install_func))) as *mut Option<unsafe extern "C" fn(*mut drm_crtc)>)).wrapping_offset(((2 as i32)) as isize)) = Some(_dspp_pcc_install_property);
                    (*((((&raw mut (dspp_prop_install_func))) as *mut Option<unsafe extern "C" fn(*mut drm_crtc)>)).wrapping_offset(((4 as i32)) as isize)) = Some(_dspp_hsic_install_property);
                    (*((((&raw mut (dspp_prop_install_func))) as *mut Option<unsafe extern "C" fn(*mut drm_crtc)>)).wrapping_offset(((5 as i32)) as isize)) = Some(_dspp_memcolor_install_property);
                    (*((((&raw mut (dspp_prop_install_func))) as *mut Option<unsafe extern "C" fn(*mut drm_crtc)>)).wrapping_offset(((6 as i32)) as isize)) = Some(_dspp_sixzone_install_property);
                    (*((((&raw mut (dspp_prop_install_func))) as *mut Option<unsafe extern "C" fn(*mut drm_crtc)>)).wrapping_offset(((11 as i32)) as isize)) = Some(_dspp_ad_install_property);
                    (*((((&raw mut (dspp_prop_install_func))) as *mut Option<unsafe extern "C" fn(*mut drm_crtc)>)).wrapping_offset(((12 as i32)) as isize)) = Some(_dspp_ltm_install_property);
                    (*((((&raw mut (dspp_prop_install_func))) as *mut Option<unsafe extern "C" fn(*mut drm_crtc)>)).wrapping_offset(((13 as i32)) as isize)) = Some(_dspp_spr_install_property);
                    (*((((&raw mut (dspp_prop_install_func))) as *mut Option<unsafe extern "C" fn(*mut drm_crtc)>)).wrapping_offset(((10 as i32)) as isize)) = Some(_dspp_vlut_install_property);
                    (*((((&raw mut (dspp_prop_install_func))) as *mut Option<unsafe extern "C" fn(*mut drm_crtc)>)).wrapping_offset(((7 as i32)) as isize)) = Some(_dspp_gamut_install_property);
                    (*((((&raw mut (dspp_prop_install_func))) as *mut Option<unsafe extern "C" fn(*mut drm_crtc)>)).wrapping_offset(((3 as i32)) as isize)) = Some(_dspp_gc_install_property);
                    (*((((&raw mut (dspp_prop_install_func))) as *mut Option<unsafe extern "C" fn(*mut drm_crtc)>)).wrapping_offset(((1 as i32)) as isize)) = Some(_dspp_igc_install_property);
                    (*((((&raw mut (dspp_prop_install_func))) as *mut Option<unsafe extern "C" fn(*mut drm_crtc)>)).wrapping_offset(((9 as i32)) as isize)) = Some(_dspp_hist_install_property);
                    (*((((&raw mut (dspp_prop_install_func))) as *mut Option<unsafe extern "C" fn(*mut drm_crtc)>)).wrapping_offset(((8 as i32)) as isize)) = Some(_dspp_dither_install_property);
                    (*((((&raw mut (dspp_prop_install_func))) as *mut Option<unsafe extern "C" fn(*mut drm_crtc)>)).wrapping_offset(((15 as i32)) as isize)) = Some(_dspp_rc_install_property);
                    (*((((&raw mut (dspp_prop_install_func))) as *mut Option<unsafe extern "C" fn(*mut drm_crtc)>)).wrapping_offset(((14 as i32)) as isize)) = Some(_dspp_demura_install_property);
                    (*((((&raw mut (dspp_prop_install_func))) as *mut Option<unsafe extern "C" fn(*mut drm_crtc)>)).wrapping_offset(((19 as i32)) as isize)) = Some(_dspp_aiqe_install_property);
                    (*((((&raw mut (dspp_prop_install_func))) as *mut Option<unsafe extern "C" fn(*mut drm_crtc)>)).wrapping_offset(((22 as i32)) as isize)) = Some(_dspp_ai_scaler_install_property);
                }
                (*((((&raw mut (lm_prop_install_func))) as *mut Option<unsafe extern "C" fn(*mut drm_crtc)>)).wrapping_offset(((3 as i32)) as isize)) = Some(_lm_gc_install_property);
                {
                    memset((((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)) as *mut core::ffi::c_void), (0 as i32), (408u64));
                    (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((14 as i32)) as isize)) = Some(_set_dspp_vlut_feature);
                    (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((1 as i32)) as isize)) = Some(_set_dspp_pcc_feature);
                    (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((0 as i32)) as isize)) = Some(_set_dspp_igc_feature);
                    (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((2 as i32)) as isize)) = Some(_set_dspp_gc_feature);
                    (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((3 as i32)) as isize)) = Some(_set_dspp_hsic_feature);
                    (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((4 as i32)) as isize)) = Some(_set_dspp_memcol_skin_feature);
                    (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((5 as i32)) as isize)) = Some(_set_dspp_memcol_sky_feature);
                    (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((6 as i32)) as isize)) = Some(_set_dspp_memcol_foliage_feature);
                    (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((7 as i32)) as isize)) = Some(_set_dspp_memcol_prot_feature);
                    (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((8 as i32)) as isize)) = Some(_set_dspp_sixzone_feature);
                    (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((9 as i32)) as isize)) = Some(_set_dspp_gamut_feature);
                    (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((10 as i32)) as isize)) = Some(_set_dspp_dither_feature);
                    (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((11 as i32)) as isize)) = Some(_set_dspp_hist_ctrl_feature);
                    (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((12 as i32)) as isize)) = Some(_set_dspp_hist_irq_feature);
                    (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((15 as i32)) as isize)) = Some(_set_dspp_ad_mode_feature);
                    (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((16 as i32)) as isize)) = Some(_set_dspp_ad_init_feature);
                    (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((17 as i32)) as isize)) = Some(_set_dspp_ad_cfg_feature);
                    (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((18 as i32)) as isize)) = Some(_set_dspp_ad_input_feature);
                    (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((19 as i32)) as isize)) = Some(_set_dspp_ad_assertive_feature);
                    (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((20 as i32)) as isize)) = Some(_set_dspp_ad_backlight_feature);
                    (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((21 as i32)) as isize)) = Some(_set_dspp_ad_strength_feature);
                    (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((22 as i32)) as isize)) = Some(_set_dspp_ad_roi_feature);
                    (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((50 as i32)) as isize)) = Some(_set_lm_gc_feature);
                    (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((24 as i32)) as isize)) = Some(_set_ltm_init_feature);
                    (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((25 as i32)) as isize)) = Some(_set_ltm_roi_feature);
                    (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((32 as i32)) as isize)) = Some(_set_ltm_vlut_feature);
                    (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((27 as i32)) as isize)) = Some(_set_ltm_thresh_feature);
                    (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((28 as i32)) as isize)) = Some(_set_ltm_buffers_feature);
                    (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((29 as i32)) as isize)) = Some(_set_ltm_queue_buf_feature);
                    (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((30 as i32)) as isize)) = Some(_set_ltm_queue_buf_feature);
                    (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((31 as i32)) as isize)) = Some(_set_ltm_queue_buf_feature);
                    (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((26 as i32)) as isize)) = Some(_set_ltm_hist_crtl_feature);
                    (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((34 as i32)) as isize)) = Some(_set_rc_mask_feature);
                    (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((35 as i32)) as isize)) = Some(_set_spr_init_feature);
                    (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((36 as i32)) as isize)) = Some(_set_spr_udc_feature);
                    (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((37 as i32)) as isize)) = Some(_set_demura_feature);
                    (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((38 as i32)) as isize)) = Some(_set_demura_backlight);
                    (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((40 as i32)) as isize)) = Some(_set_demura_cfg0_param2);
                    (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((41 as i32)) as isize)) = Some(set_mdnie_feature);
                    (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((42 as i32)) as isize)) = Some(set_mdnie_art_feature);
                    (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((44 as i32)) as isize)) = Some(set_aiqe_ssrc_config);
                    (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((45 as i32)) as isize)) = Some(set_aiqe_ssrc_data);
                    (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((46 as i32)) as isize)) = Some(set_copr_feature);
                    (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((47 as i32)) as isize)) = Some(set_ai_scaler_feature);
                    (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((48 as i32)) as isize)) = Some(set_aiqe_abc_feature);
                }
                {
                    memset((((((&raw mut (check_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)) as *mut core::ffi::c_void), (0 as i32), (408u64));
                    (*((((&raw mut (check_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((34 as i32)) as isize)) = Some(_check_rc_mask_feature);
                    (*((((&raw mut (check_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((35 as i32)) as isize)) = Some(_check_spr_init_feature);
                    (*((((&raw mut (check_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((36 as i32)) as isize)) = Some(_check_spr_udc_feature);
                    (*((((&raw mut (check_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((25 as i32)) as isize)) = Some(_check_ltm_roi_feature);
                    (*((((&raw mut (check_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((45 as i32)) as isize)) = Some(check_aiqe_ssrc_data);
                    (*((((&raw mut (check_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((47 as i32)) as isize)) = Some(check_ai_scaler_feature);
                }
                {
                    memset((((((&raw mut (crtc_feature_disable_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)) as *mut core::ffi::c_void), (0 as i32), (408u64));
                    (*((((&raw mut (crtc_feature_disable_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((34 as i32)) as isize)) = Some(_disable_rc_mask_feature);
                }
                {
                    memset((((((&raw mut (set_crtc_pu_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)) as *mut core::ffi::c_void), (0 as i32), (24u64));
                    (*((((&raw mut (set_crtc_pu_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((0 as i32)) as isize)) = Some(_set_rc_pu_feature);
                    (*((((&raw mut (set_crtc_pu_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((1 as i32)) as isize)) = Some(_set_spr_pu_feature);
                    (*((((&raw mut (set_crtc_pu_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((2 as i32)) as isize)) = Some(_set_demura_pu_feature);
                }
                {
                    memset((((((&raw mut (check_crtc_pu_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)) as *mut core::ffi::c_void), (0 as i32), (24u64));
                    (*((((&raw mut (check_crtc_pu_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((0 as i32)) as isize)) = Some(_check_rc_pu_feature);
                    (*((((&raw mut (check_crtc_pu_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((1 as i32)) as isize)) = Some(_check_spr_pu_feature);
                    (*((((&raw mut (check_crtc_pu_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((2 as i32)) as isize)) = Some(_check_spr_pu_feature);
                }
                {
                    (*((((&raw mut (dspp_cap_update_func))) as *mut Option<unsafe extern "C" fn(*mut sde_crtc, *mut sde_kms_info)>)).wrapping_offset(((0 as i32)) as isize)) = Some(_dspp_idx_caps_update);
                    (*((((&raw mut (dspp_cap_update_func))) as *mut Option<unsafe extern "C" fn(*mut sde_crtc, *mut sde_kms_info)>)).wrapping_offset(((1 as i32)) as isize)) = Some(_rc_caps_update);
                    (*((((&raw mut (dspp_cap_update_func))) as *mut Option<unsafe extern "C" fn(*mut sde_crtc, *mut sde_kms_info)>)).wrapping_offset(((2 as i32)) as isize)) = Some(_demura_caps_update);
                    (*((((&raw mut (dspp_cap_update_func))) as *mut Option<unsafe extern "C" fn(*mut sde_crtc, *mut sde_kms_info)>)).wrapping_offset(((3 as i32)) as isize)) = Some(_spr_caps_update);
                    (*((((&raw mut (dspp_cap_update_func))) as *mut Option<unsafe extern "C" fn(*mut sde_crtc, *mut sde_kms_info)>)).wrapping_offset(((4 as i32)) as isize)) = Some(_ltm_caps_update);
                    (*((((&raw mut (dspp_cap_update_func))) as *mut Option<unsafe extern "C" fn(*mut sde_crtc, *mut sde_kms_info)>)).wrapping_offset(((5 as i32)) as isize)) = Some(_aiqe_caps_update);
                }
                sde_cp_reset_unsupported_feature_wrappers(catalog);
            }
            if (!(!((*(r#priv)).cp_property).is_null())) {
                break '__lbl_exit;
            }
            if (!(((*(catalog)).dspp_count) != 0)) {
                break '__lbl_lm_property;
            }
            features = ((*((((&raw mut (*(catalog)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset(((0 as i32)) as isize))).features;
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((23 as i32)))) { break '__kf_loop_1; }
                    if (!((((generic_test_bit(((i) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32)) != 0)) {
                        continue '__kf_loop_1;
                    }
                    if ((*((((&raw mut (dspp_prop_install_func))) as *mut Option<unsafe extern "C" fn(*mut drm_crtc)>)).wrapping_offset((i) as isize))).is_some() {
                        (((*((((&raw mut (dspp_prop_install_func))) as *mut Option<unsafe extern "C" fn(*mut drm_crtc)>)).wrapping_offset((i) as isize))).unwrap_unchecked())(crtc);
                    }
                }
            }
        } // label: lm_property
        if (!(((*(catalog)).mixer_count) != 0)) {
            break '__lbl_exit;
        }
        features = ((*((((&raw mut (*(catalog)).mixer)) as *mut sde_lm_cfg)).wrapping_offset(((0 as i32)) as isize))).features;
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((16 as i32)))) { break '__kf_loop_2; }
                if (!((((generic_test_bit(((i) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32)) != 0)) {
                    continue '__kf_loop_2;
                }
                if ((*((((&raw mut (lm_prop_install_func))) as *mut Option<unsafe extern "C" fn(*mut drm_crtc)>)).wrapping_offset((i) as isize))).is_some() {
                    (((*((((&raw mut (lm_prop_install_func))) as *mut Option<unsafe extern "C" fn(*mut drm_crtc)>)).wrapping_offset((i) as isize))).unwrap_unchecked())(crtc);
                }
            }
        }
    } // label: exit
    mutex_unlock((((&raw mut (*(sde_crtc)).crtc_cp_lock)) as *mut mutex));
}

// source line 2420
unsafe extern "C" fn _sde_cp_crtc_set_range_prop(mut cstate: *mut sde_crtc_state, mut prop_node: *mut sde_cp_node, mut property: *mut drm_property, mut feature: u32, mut val: u64) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut blob_ptr: *mut drm_property_blob = (((*(prop_node)).blob_ptr) as *mut drm_property_blob);
    if (((((!(!(blob_ptr).is_null()))) || ((!(((((*(property)).flags) & ((((2 as i32)) as u32)))) != 0))))) || ((!((val) != 0)))) {
        return (0 as i32);
    }
    if (!((((*((((&raw mut (*(cstate)).cp_range_payload)) as *mut sde_cp_crtc_range_prop_payload)).wrapping_offset((feature) as isize))).addr) != 0)) {
        ((*((((&raw mut (*(cstate)).cp_range_payload)) as *mut sde_cp_crtc_range_prop_payload)).wrapping_offset((feature) as isize))).len = (((*(blob_ptr)).length) as u32);
        ((*((((&raw mut (*(cstate)).cp_range_payload)) as *mut sde_cp_crtc_range_prop_payload)).wrapping_offset((feature) as isize))).addr = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((*(blob_ptr)).length, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((*(blob_ptr)).length, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as u64);
        if (!((((*((((&raw mut (*(cstate)).cp_range_payload)) as *mut sde_cp_crtc_range_prop_payload)).wrapping_offset((feature) as isize))).addr) != 0)) {
            return ((12 as i32)).wrapping_neg();
        }
    }
    ret = ((copy_from_user(((((((*((((&raw mut (*(cstate)).cp_range_payload)) as *mut sde_cp_crtc_range_prop_payload)).wrapping_offset((feature) as isize))).addr) as *mut u8)) as *mut core::ffi::c_void), (({ (1 as i32);
((val) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), ((((*((((&raw mut (*(cstate)).cp_range_payload)) as *mut sde_cp_crtc_range_prop_payload)).wrapping_offset((feature) as isize))).len) as u64))) as i32);
    if (ret) != 0 {
        __drm_err(((b"failed to get the property info ret %d\0".as_ptr()) as *const u8), ret);
        kfree(((((((*((((&raw mut (*(cstate)).cp_range_payload)) as *mut sde_cp_crtc_range_prop_payload)).wrapping_offset((feature) as isize))).addr) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        ((*((((&raw mut (*(cstate)).cp_range_payload)) as *mut sde_cp_crtc_range_prop_payload)).wrapping_offset((feature) as isize))).len = (0 as u32);
        ((*((((&raw mut (*(cstate)).cp_range_payload)) as *mut sde_cp_crtc_range_prop_payload)).wrapping_offset((feature) as isize))).addr = (0 as u64);
        ret = ((14 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 2452
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cp_crtc_refresh_status_properties(mut crtc: *mut drm_crtc) {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut i: i32 = (0 as i32);
    let mut hw_dspp: *mut sde_hw_dspp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_dspp);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut prop: *mut drm_property = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_property);
    let mut val: u64 = (0 as u64);
    if (!(!(crtc).is_null())) {
        __drm_err(((b"invalid crtc %pKn\0".as_ptr()) as *const u8), crtc);
        return;
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    if (!(!(sde_crtc).is_null())) {
        __drm_err(((b"invalid sde_crtc %pK\n\0".as_ptr()) as *const u8), sde_crtc);
        return;
    }
    r#priv = (((*((*(crtc)).dev)).dev_private) as *mut msm_drm_private);
    prop = (*((*(r#priv)).cp_property).wrapping_offset(((39 as i32)) as isize));
    if (!(!(prop).is_null())) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_crtc)).num_mixers))) { break '__kf_loop_1; }
            let mut status: u32 = (0 as u32);
            hw_dspp = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_dspp;
            if ((!(hw_dspp).is_null()) && ((((*(hw_dspp)).ops).demura_read_plane_status).is_some())) {
                ((((*(hw_dspp)).ops).demura_read_plane_status).unwrap_unchecked())(hw_dspp, (((&raw mut (status))) as *mut u32));
                if ((status) != ((((4 as i32)) as u32))) {
                    { let __old = val; let __nv = (__old | ((((((1 as i32)) << ((status) as u32))) as u64))); val = __nv; __nv };
                }
            }
        }
    }
    drm_object_property_set_value((((&raw mut (*(crtc)).base)) as *mut drm_mode_object), prop, val);
}

// source line 2490
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cp_crtc_set_property(mut crtc: *mut drm_crtc, mut state: *mut drm_crtc_state, mut property: *mut drm_property, mut val: u64) -> i32 {
    let mut prop_node: *mut sde_cp_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cp_node);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut ret: i32 = (0 as i32);
    let mut found: u8 = (0 as u8);
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    if (((((!(!(crtc).is_null()))) || ((!(!(property).is_null()))))) || ((!(!(state).is_null())))) {
        __drm_err(((b"invalid crtc %pK property %pK state %pK\n\0".as_ptr()) as *const u8), crtc, property, state);
        return ((22 as i32)).wrapping_neg();
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    if (!(!(sde_crtc).is_null())) {
        __drm_err(((b"invalid sde_crtc %pK\n\0".as_ptr()) as *const u8), sde_crtc);
        return ((22 as i32)).wrapping_neg();
    }
    cstate = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    mutex_lock((((&raw mut (*(sde_crtc)).crtc_cp_lock)) as *mut mutex));
    {
        prop_node = { {
}
((((((((*((((&raw mut (*(sde_crtc)).cp_feature_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cp_node) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sde_cp_node = { {
}
(((((((((*(prop_node)).cp_feature_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cp_node) }; prop_node = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(prop_node)).cp_feature_list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(sde_crtc)).cp_feature_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((((*(property)).base).id) == ((*(prop_node)).property_id)) {
                found = (((1 as i32)) as u8);
                break '__kf_loop_1;
            }
        }
    }
    mutex_unlock((((&raw mut (*(sde_crtc)).crtc_cp_lock)) as *mut mutex));
    if (!((found) != 0)) {
        return ((2 as i32)).wrapping_neg();
    }
    if (((((((*(cstate)).cp_prop_cnt) as u64)) >= ((51 as u64)))) || ((((*(prop_node)).feature) >= ((((51 as i32)) as u32))))) {
        __drm_err(((b"invalid cnt %d exp %ld feature %d\n\0".as_ptr()) as *const u8), (*(cstate)).cp_prop_cnt, (51 as u64), (*(prop_node)).feature);
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(((*((((&raw mut (*(cstate)).cp_prop_values)) as *mut sde_cp_crtc_property_state)).wrapping_offset(((*(prop_node)).feature) as isize))).prop).is_null())) {
        ((*((((&raw mut (*(cstate)).cp_prop_values)) as *mut sde_cp_crtc_property_state)).wrapping_offset(((*(prop_node)).feature) as isize))).prop = property;
        ((*((((&raw mut (*(cstate)).cp_prop_values)) as *mut sde_cp_crtc_property_state)).wrapping_offset(((*(prop_node)).feature) as isize))).cp_node = ((prop_node) as *mut core::ffi::c_void);
        (*((((&raw mut (*(cstate)).cp_dirty_list)) as *mut u32)).wrapping_offset(({ let __lp = ((&raw mut (*(cstate)).cp_prop_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(prop_node)).feature;
    }
    ((*((((&raw mut (*(cstate)).cp_prop_values)) as *mut sde_cp_crtc_property_state)).wrapping_offset(((*(prop_node)).feature) as isize))).prop_val = val;
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_cp_crtc_set_property\0".as_ptr()) as *const u8), (2542 as i32), ((-1i128) as i32), (*(prop_node)).feature, val, (3235823343 as u32));
    ret = _sde_cp_crtc_set_range_prop(cstate, prop_node, property, (*(prop_node)).feature, val);
    return ret;
}

// source line 2549
unsafe extern "C" fn _sde_cp_flush_properties(mut crtc: *mut drm_crtc) -> i32 {
    let mut property: *mut drm_property = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_property);
    let mut val: u64 = 0 as u64;
    let mut i: u32 = (0 as u32);
    let mut feature: u32 = 0 as u32;
    let mut prop_node: *mut sde_cp_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cp_node);
    let mut cstate: *mut sde_crtc_state = { {
}
((((((((*(crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    if (!(!(cstate).is_null())) {
        __drm_err(((b"invalid sde_crtc_state %pK\n\0".as_ptr()) as *const u8), cstate);
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(((*(cstate)).cp_prop_cnt) != 0))) || ((((((*(cstate)).cp_prop_cnt) as u64)) > ((51 as u64))))) {
        return (if ((*(cstate)).cp_prop_cnt) != 0 { ((22 as i32)).wrapping_neg() } else { (0 as i32) });
    }
    '__kf_loop_1: while ((i) < ((*(cstate)).cp_prop_cnt)) {
        feature = (*((((&raw mut (*(cstate)).cp_dirty_list)) as *mut u32)).wrapping_offset((i) as isize));
        if ((feature) >= ((((51 as i32)) as u32))) {
            { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
            continue '__kf_loop_1;
        }
        property = ((*((((&raw mut (*(cstate)).cp_prop_values)) as *mut sde_cp_crtc_property_state)).wrapping_offset((feature) as isize))).prop;
        prop_node = ((((*((((&raw mut (*(cstate)).cp_prop_values)) as *mut sde_cp_crtc_property_state)).wrapping_offset((feature) as isize))).cp_node) as *mut sde_cp_node);
        val = ((*((((&raw mut (*(cstate)).cp_prop_values)) as *mut sde_cp_crtc_property_state)).wrapping_offset((feature) as isize))).prop_val;
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
        ((*((((&raw mut (*(cstate)).cp_prop_values)) as *mut sde_cp_crtc_property_state)).wrapping_offset((feature) as isize))).prop = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_property);
        ((*((((&raw mut (*(cstate)).cp_prop_values)) as *mut sde_cp_crtc_property_state)).wrapping_offset((feature) as isize))).cp_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        ((*((((&raw mut (*(cstate)).cp_prop_values)) as *mut sde_cp_crtc_property_state)).wrapping_offset((feature) as isize))).prop_val = (0 as u64);
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_cp_flush_properties\0".as_ptr()) as *const u8), (2579 as i32), ((-1i128) as i32), feature, val, (3235823343 as u32));
        if !(prop_node).is_null() {
            _sde_cp_crtc_cache_property(crtc, cstate, prop_node, property, val);
            _sde_cp_check_aiqe_properties(crtc, prop_node);
        }
    }
    (*(cstate)).cp_prop_cnt = (0 as u32);
    memset((((((&raw mut (*(cstate)).cp_dirty_list)) as *mut [u32; 51])) as *mut core::ffi::c_void), (0 as i32), (204u64));
    return (0 as i32);
}

// source line 2591
unsafe extern "C" fn _sde_cp_crtc_cache_property(mut crtc: *mut drm_crtc, mut cstate: *mut sde_crtc_state, mut prop_node: *mut sde_cp_node, mut property: *mut drm_property, mut val: u64) -> i32 {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut dspp_cnt: i32 = 0 as i32;
    let mut lm_cnt: i32 = 0 as i32;
    let mut num_mixers: u32 = 0 as u32;
    '__lbl_exit: {
        sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
        ret = (0 as i32);
        i = (0 as i32);
        sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
        if (!(!(sde_crtc).is_null())) {
            __drm_err(((b"invalid sde_crtc %pK\n\0".as_ptr()) as *const u8), sde_crtc);
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(sde_crtc)).crtc_cp_lock)) as *mut mutex));
        if (((((*(sde_crtc)).num_mixers) as u64)) > ((8 as u64))) {
            { {
}
_printk(((b"\x016[drm] Invalid mixer config act cnt %d max cnt %ld\n\0".as_ptr()) as *const u8), (*(sde_crtc)).num_mixers, (((8 as u64)) as i64)) };
            ret = ((1 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        dspp_cnt = (0 as i32);
        lm_cnt = (0 as i32);
        num_mixers = _sde_cp_get_num_dspp_mixers(sde_crtc);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (num_mixers))) { break '__kf_loop_1; }
                if !(((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_dspp).is_null() {
                    { let __old = dspp_cnt; let __nv = (__old).wrapping_add(1); dspp_cnt = __nv; __old };
                }
                if !(((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_lm).is_null() {
                    { let __old = lm_cnt; let __nv = (__old).wrapping_add(1); lm_cnt = __nv; __old };
                }
            }
        }
        if ((((((*(prop_node)).is_dspp_feature) as i32)) != 0) && (((((dspp_cnt) as u32)) < (num_mixers)))) {
            __drm_err(((b"invalid dspp cnt %d mixer cnt %d\n\0".as_ptr()) as *const u8), dspp_cnt, num_mixers);
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        } else {
            if ((((lm_cnt) as u32)) < (num_mixers)) {
                __drm_err(((b"invalid lm cnt %d mixer cnt %d\n\0".as_ptr()) as *const u8), lm_cnt, num_mixers);
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_exit;
            }
        }
        ret = _sde_cp_ad_validate_prop(prop_node, sde_crtc);
        if (ret) != 0 {
            __drm_err(((b"ad property validation failed ret %d\n\0".as_ptr()) as *const u8), ret);
            break '__lbl_exit;
        }
        list_del_init((((&raw mut (*(prop_node)).cp_dirty_list)) as *mut list_head));
        ret = _sde_cp_crtc_cache_property_helper(crtc, cstate, property, prop_node, val);
        if (!((ret) != 0)) {
            list_del_init((((&raw mut (*(prop_node)).cp_active_list)) as *mut list_head));
            _sde_cp_update_list(prop_node, sde_crtc, ((1 as i32)) != 0);
        }
    } // label: exit
    mutex_unlock((((&raw mut (*(sde_crtc)).crtc_cp_lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 2666
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cp_crtc_get_property(mut crtc: *mut drm_crtc, mut property: *mut drm_property, mut val: *mut u64) -> i32 {
    let mut prop_node: *mut sde_cp_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cp_node);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    if (((((!(!(crtc).is_null()))) || ((!(!(property).is_null()))))) || ((!(!(val).is_null())))) {
        __drm_err(((b"invalid crtc %pK property %pK val %pK\n\0".as_ptr()) as *const u8), crtc, property, val);
        return ((22 as i32)).wrapping_neg();
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    if (!(!(sde_crtc).is_null())) {
        __drm_err(((b"invalid sde_crtc %pK\n\0".as_ptr()) as *const u8), sde_crtc);
        return ((22 as i32)).wrapping_neg();
    }
    (*(val)) = (0 as u64);
    mutex_lock((((&raw mut (*(sde_crtc)).crtc_cp_lock)) as *mut mutex));
    {
        prop_node = { {
}
((((((((*((((&raw mut (*(sde_crtc)).cp_feature_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cp_node) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sde_cp_node = { {
}
(((((((((*(prop_node)).cp_feature_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cp_node) }; prop_node = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(prop_node)).cp_feature_list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(sde_crtc)).cp_feature_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((((*(property)).base).id) == ((*(prop_node)).property_id)) {
                (*(val)) = (*(prop_node)).prop_val;
                break '__kf_loop_1;
            }
        }
    }
    mutex_unlock((((&raw mut (*(sde_crtc)).crtc_cp_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 2696
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cp_crtc_destroy_properties(mut crtc: *mut drm_crtc) {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut prop_node: *mut sde_cp_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cp_node);
    let mut n: *mut sde_cp_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cp_node);
    let mut i: u32 = (0 as u32);
    if (!(!(crtc).is_null())) {
        __drm_err(((b"invalid crtc %pK\n\0".as_ptr()) as *const u8), crtc);
        return;
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    if (!(!(sde_crtc).is_null())) {
        __drm_err(((b"invalid sde_crtc %pK\n\0".as_ptr()) as *const u8), sde_crtc);
        return;
    }
    {
        { { let __v: *mut sde_cp_node = { {
}
((((((((*((((&raw mut (*(sde_crtc)).cp_feature_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cp_node) }; prop_node = __v; __v }; { let __v: *mut sde_cp_node = { {
}
(((((((((*(prop_node)).cp_feature_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cp_node) }; n = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut sde_cp_node = n; prop_node = __v; __v }; { let __v: *mut sde_cp_node = { {
}
(((((((((*(n)).cp_feature_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cp_node) }; n = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(prop_node)).cp_feature_list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(sde_crtc)).cp_feature_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((((((*(prop_node)).prop_flags) & ((((16 as i32)) as u32)))) != 0) && (!((*(prop_node)).blob_ptr).is_null())) {
                drm_property_blob_put((((*(prop_node)).blob_ptr) as *mut drm_property_blob));
            }
            list_del_init((((&raw mut (*(prop_node)).cp_active_list)) as *mut list_head));
            list_del_init((((&raw mut (*(prop_node)).cp_dirty_list)) as *mut list_head));
            list_del_init((((&raw mut (*(prop_node)).cp_feature_list)) as *mut list_head));
            _sde_cp_destroy_local_blob(prop_node);
            kfree(((prop_node) as *const core::ffi::c_void));
        }
    }
    if !((*(sde_crtc)).hist_blob).is_null() {
        drm_property_blob_put((*(sde_crtc)).hist_blob);
    }
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(sde_crtc)).ltm_buffer_cnt))) { break '__kf_loop_2; }
            if !((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize))).is_null() {
                msm_gem_put_vaddr((*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)))).gem);
                drm_framebuffer_put((*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)))).fb);
                msm_gem_put_iova((*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)))).gem, (*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)))).aspace);
                kfree((((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize))) as *const core::ffi::c_void));
                (*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_ltm_buffer);
            }
        }
    }
    (*(sde_crtc)).ltm_buffer_cnt = (0 as u32);
    (*(sde_crtc)).ltm_hist_en = ((0 as i32)) != 0;
    (*(sde_crtc)).ltm_merge_clear_pending = ((0 as i32)) != 0;
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_cp_crtc_destroy_properties\0".as_ptr()) as *const u8), (2742 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(sde_crtc)).ltm_merge_clear_pending) as i32), (3235823343 as u32));
    (*(sde_crtc)).hist_irq_idx = ((1 as i32)).wrapping_neg();
    mutex_destroy((((&raw mut (*(sde_crtc)).crtc_cp_lock)) as *mut mutex));
    INIT_LIST_HEAD((((&raw mut (*(sde_crtc)).cp_active_list)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (*(sde_crtc)).cp_dirty_list)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (*(sde_crtc)).ad_dirty)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (*(sde_crtc)).ad_active)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (*(sde_crtc)).ltm_buf_free)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (*(sde_crtc)).ltm_buf_busy)) as *mut list_head));
}

// source line 2754
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cp_crtc_mark_features_dirty(mut crtc: *mut drm_crtc) {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut prop_node: *mut sde_cp_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cp_node);
    let mut n: *mut sde_cp_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cp_node);
    let mut ad_suspend: bool = ((0 as i32)) != 0;
    if (!(!(crtc).is_null())) {
        __drm_err(((b"crtc %pK\n\0".as_ptr()) as *const u8), crtc);
        return;
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    if (!(!(sde_crtc).is_null())) {
        __drm_err(((b"sde_crtc %pK\n\0".as_ptr()) as *const u8), sde_crtc);
        return;
    }
    mutex_lock((((&raw mut (*(sde_crtc)).crtc_cp_lock)) as *mut mutex));
    {
        { { let __v: *mut sde_cp_node = { {
}
((((((((*((((&raw mut (*(sde_crtc)).cp_active_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cp_node) }; prop_node = __v; __v }; { let __v: *mut sde_cp_node = { {
}
(((((((((*(prop_node)).cp_active_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cp_node) }; n = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut sde_cp_node = n; prop_node = __v; __v }; { let __v: *mut sde_cp_node = { {
}
(((((((((*(n)).cp_active_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cp_node) }; n = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(prop_node)).cp_active_list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(sde_crtc)).cp_active_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            _sde_cp_update_list(prop_node, sde_crtc, ((1 as i32)) != 0);
            list_del_init((((&raw mut (*(prop_node)).cp_active_list)) as *mut list_head));
        }
    }
    {
        { { let __v: *mut sde_cp_node = { {
}
((((((((*((((&raw mut (*(sde_crtc)).ad_active)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cp_node) }; prop_node = __v; __v }; { let __v: *mut sde_cp_node = { {
}
(((((((((*(prop_node)).cp_active_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cp_node) }; n = __v; __v } };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut sde_cp_node = n; prop_node = __v; __v }; { let __v: *mut sde_cp_node = { {
}
(((((((((*(n)).cp_active_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cp_node) }; n = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(prop_node)).cp_active_list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(sde_crtc)).ad_active)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            _sde_cp_update_list(prop_node, sde_crtc, ((1 as i32)) != 0);
            list_del_init((((&raw mut (*(prop_node)).cp_active_list)) as *mut list_head));
            ad_suspend = ((1 as i32)) != 0;
        }
    }
    mutex_unlock((((&raw mut (*(sde_crtc)).crtc_cp_lock)) as *mut mutex));
    if ad_suspend {
        _sde_cp_ad_set_prop(sde_crtc, (((4 as i32)) as u32));
    }
}

// source line 2789
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cp_crtc_suspend(mut crtc: *mut drm_crtc) {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut irq_flags: u64 = 0 as u64;
    if (!(!(crtc).is_null())) {
        __drm_err(((b"crtc %pK\n\0".as_ptr()) as *const u8), crtc);
        return;
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    if (!(!(sde_crtc).is_null())) {
        __drm_err(((b"sde_crtc %pK\n\0".as_ptr()) as *const u8), sde_crtc);
        return;
    }
    sde_cp_crtc_mark_features_dirty(crtc);
    {
        {
            (1 as i32);
            irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(sde_crtc)).ltm_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    (*(sde_crtc)).ltm_hist_en = ((0 as i32)) != 0;
    spin_unlock_irqrestore((((&raw mut (*(sde_crtc)).ltm_lock)) as *mut spinlock), irq_flags);
}

// source line 2811
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cp_crtc_resume(mut crtc: *mut drm_crtc) {
}

// source line 2816
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cp_disable_features(mut crtc: *mut drm_crtc) {
    let mut hw_cfg: sde_hw_cp_cfg = core::mem::zeroed::<sde_hw_cp_cfg>();
    let mut hw_lm: *mut sde_hw_mixer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_mixer);
    let mut hw_dspp: *mut sde_hw_dspp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_dspp);
    let mut set_feature: Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32> = (Option::<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>::None);
    let mut n: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    let mut sde_crtc: *mut sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    let mut num_mixers: u32 = _sde_cp_get_num_dspp_mixers(sde_crtc);
    let mut features: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((37 as i32)) as u32);
__init[1] = (((34 as i32)) as u32);
__init[2] = (((26 as i32)) as u32);
__init[3] = (((48 as i32)) as u32);
__init };
    {
        n = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = n; let __nv = (__old).wrapping_add(1); n = __nv; __old }; }
            if !(((((n) as u64)) < ((4 as u64)))) { break '__kf_loop_1; }
            if (((((*((((&raw mut (features))) as *mut u32)).wrapping_offset((n) as isize))) as u64)) > ((51 as u64))) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"invalid feature:%d\n\0".as_ptr()) as *const u8), (*((((&raw mut (features))) as *mut u32)).wrapping_offset((n) as isize)));
                continue '__kf_loop_1;
            }
            set_feature = (*((((&raw mut (set_crtc_feature_wrappers))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg, *mut sde_crtc) -> i32>)).wrapping_offset(((*((((&raw mut (features))) as *mut u32)).wrapping_offset((n) as isize))) as isize));
            if (!((set_feature).is_some())) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"unsupported feature:%d\n\0".as_ptr()) as *const u8), (*((((&raw mut (features))) as *mut u32)).wrapping_offset((n) as isize)));
                continue '__kf_loop_1;
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_cp_disable_features\0".as_ptr()) as *const u8), (2843 as i32), ((-1i128) as i32), n, (*((((&raw mut (features))) as *mut u32)).wrapping_offset((n) as isize)), num_mixers, (3235823343 as u32));
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"Disable feature %d\n\0".as_ptr()) as *const u8), (*((((&raw mut (features))) as *mut u32)).wrapping_offset((n) as isize)));
            mutex_lock((((&raw mut (*(sde_crtc)).crtc_cp_lock)) as *mut mutex));
            memset((((((&raw mut (hw_cfg))) as *mut sde_hw_cp_cfg)) as *mut core::ffi::c_void), (0 as i32), (144u64));
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < (num_mixers))) { break '__kf_loop_2; }
                    hw_dspp = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_dspp;
                    if (((!(!(hw_dspp).is_null()))) || (((i) >= ((5 as i32))))) {
                        continue '__kf_loop_2;
                    }
                    (*((((&raw mut (hw_cfg).dspp)) as *mut *mut sde_hw_dspp)).wrapping_offset((i) as isize)) = hw_dspp;
                }
            }
            (hw_cfg).payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            {
                i = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((((i) as u32)) < (num_mixers))) && ((!((ret) != 0))))) { break '__kf_loop_3; }
                    hw_lm = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_lm;
                    hw_dspp = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_dspp;
                    if (!(!(hw_lm).is_null())) {
                        ret = ((22 as i32)).wrapping_neg();
                        continue '__kf_loop_3;
                    }
                    (hw_cfg).ctl = ((((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_ctl) as *mut core::ffi::c_void);
                    (hw_cfg).mixer_info = ((hw_lm) as *mut core::ffi::c_void);
                    (hw_cfg).num_of_mixers = num_mixers;
                    (hw_cfg).displayh = ((num_mixers).wrapping_mul(((*(hw_lm)).cfg).out_width));
                    (hw_cfg).displayv = ((*(hw_lm)).cfg).out_height;
                    (hw_cfg).panel_height = ((((*(((*(sde_crtc)).base).state)).adjusted_mode).vdisplay) as u32);
                    (hw_cfg).panel_width = ((((*(((*(sde_crtc)).base).state)).adjusted_mode).hdisplay) as u32);
                    ret = ((set_feature).unwrap_unchecked())(hw_dspp, (((&raw mut (hw_cfg))) as *mut sde_hw_cp_cfg), sde_crtc);
                    if (ret) != 0 {
                        break '__kf_loop_3;
                    }
                    _sde_cp_dspp_flush_helper(sde_crtc, (*((((&raw mut (features))) as *mut u32)).wrapping_offset((n) as isize)));
                }
            }
            mutex_unlock((((&raw mut (*(sde_crtc)).crtc_cp_lock)) as *mut mutex));
        }
    }
    _sde_cp_mark_active_dirty_internal(sde_crtc);
}

// source line 2881
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cp_crtc_clear(mut crtc: *mut drm_crtc) {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut flags: u64 = 0 as u64;
    let mut i: u32 = (0 as u32);
    if (!(!(crtc).is_null())) {
        __drm_err(((b"crtc %pK\n\0".as_ptr()) as *const u8), crtc);
        return;
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    if (!(!(sde_crtc).is_null())) {
        __drm_err(((b"sde_crtc %pK\n\0".as_ptr()) as *const u8), sde_crtc);
        return;
    }
    mutex_lock((((&raw mut (*(sde_crtc)).crtc_cp_lock)) as *mut mutex));
    (*(sde_crtc)).disable_pending_cp = ((1 as i32)) != 0;
    list_del_init((((&raw mut (*(sde_crtc)).cp_active_list)) as *mut list_head));
    list_del_init((((&raw mut (*(sde_crtc)).cp_dirty_list)) as *mut list_head));
    list_del_init((((&raw mut (*(sde_crtc)).ad_active)) as *mut list_head));
    list_del_init((((&raw mut (*(sde_crtc)).ad_dirty)) as *mut list_head));
    mutex_unlock((((&raw mut (*(sde_crtc)).crtc_cp_lock)) as *mut mutex));
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(sde_crtc)).spin_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    list_del_init((((&raw mut (*(sde_crtc)).user_event_list)) as *mut list_head));
    spin_unlock_irqrestore((((&raw mut (*(sde_crtc)).spin_lock)) as *mut spinlock), flags);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(sde_crtc)).ltm_buffer_cnt))) { break '__kf_loop_1; }
            if !((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize))).is_null() {
                msm_gem_put_vaddr((*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)))).gem);
                drm_framebuffer_put((*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)))).fb);
                msm_gem_put_iova((*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)))).gem, (*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)))).aspace);
                kfree((((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize))) as *const core::ffi::c_void));
                (*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_ltm_buffer);
            }
        }
    }
    (*(sde_crtc)).ltm_buffer_cnt = (0 as u32);
    (*(sde_crtc)).ltm_hist_en = ((0 as i32)) != 0;
    (*(sde_crtc)).ltm_merge_clear_pending = ((0 as i32)) != 0;
    (*(sde_crtc)).hist_irq_idx = ((1 as i32)).wrapping_neg();
    ((*(sde_crtc)).ai_scaler_res).enabled = ((0 as i32)) != 0;
    ((*(sde_crtc)).ai_scaler_res).src_w = (0 as u32);
    ((*(sde_crtc)).ai_scaler_res).src_h = (0 as u32);
    ((*(sde_crtc)).ai_scaler_res).dst_w = (0 as u32);
    ((*(sde_crtc)).ai_scaler_res).dst_h = (0 as u32);
    INIT_LIST_HEAD((((&raw mut (*(sde_crtc)).ltm_buf_free)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (*(sde_crtc)).ltm_buf_busy)) as *mut list_head));
}

// source line 2932
unsafe extern "C" fn _dspp_pcc_install_property(mut crtc: *mut drm_crtc) {
    let mut feature_name: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut catalog: *mut sde_mdss_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_mdss_cfg);
    let mut version: u32 = 0 as u32;
    kms = get_kms(crtc);
    catalog = (*(kms)).catalog;
    version = ((((*(((*((((&raw mut (*(catalog)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset(((0 as i32)) as isize))).sblk)).pcc).version) >> (((16 as i32)) as u32));
    snprintf((((&raw mut (feature_name))) as *mut u8), (256 as u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"SDE_DSPP_PCC_V\0".as_ptr()) as *mut u8), version);
    match ((version) as i128) {
        1 | 4 | 5 | 6 => '__kf_sw_1: {
            _sde_cp_crtc_install_blob_property(crtc, (((&raw mut (feature_name))) as *mut u8), (((1 as i32)) as u32), (((144u64)) as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __drm_err(((b"version %d not supported\n\0".as_ptr()) as *const u8), version);
            break '__kf_sw_1;
        },
    }
}

// source line 2959
unsafe extern "C" fn _dspp_hsic_install_property(mut crtc: *mut drm_crtc) {
    let mut feature_name: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut catalog: *mut sde_mdss_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_mdss_cfg);
    let mut version: u32 = 0 as u32;
    kms = get_kms(crtc);
    catalog = (*(kms)).catalog;
    version = ((((*(((*((((&raw mut (*(catalog)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset(((0 as i32)) as isize))).sblk)).hsic).version) >> (((16 as i32)) as u32));
    match ((version) as i128) {
        1 => '__kf_sw_1: {
            snprintf((((&raw mut (feature_name))) as *mut u8), (256 as u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"SDE_DSPP_PA_HSIC_V\0".as_ptr()) as *mut u8), version);
            _sde_cp_crtc_install_blob_property(crtc, (((&raw mut (feature_name))) as *mut u8), (((3 as i32)) as u32), (((24u64)) as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __drm_err(((b"version %d not supported\n\0".as_ptr()) as *const u8), version);
            break '__kf_sw_1;
        },
    }
}

// source line 2982
unsafe extern "C" fn _dspp_memcolor_install_property(mut crtc: *mut drm_crtc) {
    let mut feature_name: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut catalog: *mut sde_mdss_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_mdss_cfg);
    let mut version: u32 = 0 as u32;
    kms = get_kms(crtc);
    catalog = (*(kms)).catalog;
    version = ((((*(((*((((&raw mut (*(catalog)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset(((0 as i32)) as isize))).sblk)).memcolor).version) >> (((16 as i32)) as u32));
    match ((version) as i128) {
        1 => '__kf_sw_1: {
            snprintf((((&raw mut (feature_name))) as *mut u8), (256 as u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"SDE_DSPP_PA_MEMCOL_SKIN_V\0".as_ptr()) as *mut u8), version);
            _sde_cp_crtc_install_blob_property(crtc, (((&raw mut (feature_name))) as *mut u8), (((4 as i32)) as u32), (((48u64)) as u32));
            snprintf((((&raw mut (feature_name))) as *mut u8), (256 as u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"SDE_DSPP_PA_MEMCOL_SKY_V\0".as_ptr()) as *mut u8), version);
            _sde_cp_crtc_install_blob_property(crtc, (((&raw mut (feature_name))) as *mut u8), (((5 as i32)) as u32), (((48u64)) as u32));
            snprintf((((&raw mut (feature_name))) as *mut u8), (256 as u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"SDE_DSPP_PA_MEMCOL_FOLIAGE_V\0".as_ptr()) as *mut u8), version);
            _sde_cp_crtc_install_blob_property(crtc, (((&raw mut (feature_name))) as *mut u8), (((6 as i32)) as u32), (((48u64)) as u32));
            snprintf((((&raw mut (feature_name))) as *mut u8), (256 as u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"SDE_DSPP_PA_MEMCOL_PROT_V\0".as_ptr()) as *mut u8), version);
            _sde_cp_crtc_install_blob_property(crtc, (((&raw mut (feature_name))) as *mut u8), (((7 as i32)) as u32), (((48u64)) as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __drm_err(((b"version %d not supported\n\0".as_ptr()) as *const u8), version);
            break '__kf_sw_1;
        },
    }
}

// source line 3021
unsafe extern "C" fn _dspp_sixzone_install_property(mut crtc: *mut drm_crtc) {
    let mut feature_name: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut catalog: *mut sde_mdss_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_mdss_cfg);
    let mut version: u32 = 0 as u32;
    kms = get_kms(crtc);
    catalog = (*(kms)).catalog;
    version = ((((*(((*((((&raw mut (*(catalog)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset(((0 as i32)) as isize))).sblk)).sixzone).version) >> (((16 as i32)) as u32));
    match ((version) as i128) {
        1 | 2 => '__kf_sw_1: {
            snprintf((((&raw mut (feature_name))) as *mut u8), (256 as u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"SDE_DSPP_PA_SIXZONE_V\0".as_ptr()) as *mut u8), version);
            _sde_cp_crtc_install_blob_property(crtc, (((&raw mut (feature_name))) as *mut u8), (((8 as i32)) as u32), (((4648u64)) as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __drm_err(((b"version %d not supported\n\0".as_ptr()) as *const u8), version);
            break '__kf_sw_1;
        },
    }
}

// source line 3046
unsafe extern "C" fn _dspp_vlut_install_property(mut crtc: *mut drm_crtc) {
    let mut feature_name: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut catalog: *mut sde_mdss_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_mdss_cfg);
    let mut version: u32 = 0 as u32;
    kms = get_kms(crtc);
    catalog = (*(kms)).catalog;
    version = ((((*(((*((((&raw mut (*(catalog)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset(((0 as i32)) as isize))).sblk)).vlut).version) >> (((16 as i32)) as u32));
    snprintf((((&raw mut (feature_name))) as *mut u8), (256 as u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"SDE_DSPP_VLUT_V\0".as_ptr()) as *mut u8), version);
    match ((version) as i128) {
        1 => '__kf_sw_1: {
            _sde_cp_crtc_install_range_property(crtc, (((&raw mut (feature_name))) as *mut u8), (((14 as i32)) as u32), (0 as u64), (!((0 as u64))), (0 as u64));
            _sde_cp_create_local_blob(crtc, (((14 as i32)) as u32), (((1032u64)) as i32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __drm_err(((b"version %d not supported\n\0".as_ptr()) as *const u8), version);
            break '__kf_sw_1;
        },
    }
}

// source line 3072
unsafe extern "C" fn _dspp_ad_install_property(mut crtc: *mut drm_crtc) {
    let mut feature_name: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut catalog: *mut sde_mdss_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_mdss_cfg);
    let mut version: u32 = 0 as u32;
    kms = get_kms(crtc);
    catalog = (*(kms)).catalog;
    version = ((((*(((*((((&raw mut (*(catalog)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset(((0 as i32)) as isize))).sblk)).ad).version) >> (((16 as i32)) as u32));
    snprintf((((&raw mut (feature_name))) as *mut u8), (256 as u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"SDE_DSPP_AD_V\0".as_ptr()) as *mut u8), version);
    match ((version) as i128) {
        3 => '__kf_sw_1: {
            _sde_cp_crtc_install_immutable_property(crtc, (((&raw mut (feature_name))) as *mut u8), (((13 as i32)) as u32));
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            _sde_cp_crtc_install_immutable_property(crtc, (((&raw mut (feature_name))) as *mut u8), (((13 as i32)) as u32));
            _sde_cp_crtc_install_enum_property(crtc, (((15 as i32)) as u32), (((&raw const (ad4_modes))) as *const drm_prop_enum_list), (((4 as u64)) as u32), ((b"SDE_DSPP_AD_V4_MODE\0".as_ptr()) as *mut u8));
            _sde_cp_crtc_install_range_property(crtc, ((b"SDE_DSPP_AD_V4_INIT\0".as_ptr()) as *mut u8), (((16 as i32)) as u32), (0 as u64), (!((0 as u64))), (0 as u64));
            _sde_cp_create_local_blob(crtc, (((16 as i32)) as u32), (((1316u64)) as i32));
            _sde_cp_crtc_install_range_property(crtc, ((b"SDE_DSPP_AD_V4_CFG\0".as_ptr()) as *mut u8), (((17 as i32)) as u32), (0 as u64), (!((0 as u64))), (0 as u64));
            _sde_cp_create_local_blob(crtc, (((17 as i32)) as u32), (((212u64)) as i32));
            _sde_cp_crtc_install_range_property(crtc, ((b"SDE_DSPP_AD_V4_ASSERTIVENESS\0".as_ptr()) as *mut u8), (((19 as i32)) as u32), (0 as u64), (255 as u64), (0 as u64));
            _sde_cp_crtc_install_range_property(crtc, ((b"SDE_DSPP_AD_V4_STRENGTH\0".as_ptr()) as *mut u8), (((21 as i32)) as u32), (0 as u64), (!((0 as u64))), (0 as u64));
            _sde_cp_create_local_blob(crtc, (((21 as i32)) as u32), (((8u64)) as i32));
            _sde_cp_crtc_install_range_property(crtc, ((b"SDE_DSPP_AD_V4_INPUT\0".as_ptr()) as *mut u8), (((18 as i32)) as u32), (0 as u64), (((((!((0 as u32)))) as u16)) as u64), (0 as u64));
            _sde_cp_crtc_install_range_property(crtc, ((b"SDE_DSPP_AD_V4_BACKLIGHT\0".as_ptr()) as *mut u8), (((20 as i32)) as u32), (0 as u64), (65535 as u64), (0 as u64));
            _sde_cp_crtc_install_range_property(crtc, ((b"SDE_DSPP_AD_V4_ROI\0".as_ptr()) as *mut u8), (((22 as i32)) as u32), (0 as u64), (!((0 as u64))), (0 as u64));
            _sde_cp_create_local_blob(crtc, (((22 as i32)) as u32), (((24u64)) as i32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __drm_err(((b"version %d not supported\n\0".as_ptr()) as *const u8), version);
            break '__kf_sw_1;
        },
    }
}

// source line 3132
unsafe extern "C" fn _dspp_ltm_install_property(mut crtc: *mut drm_crtc) {
    let mut feature_name: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut catalog: *mut sde_mdss_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_mdss_cfg);
    let mut version: u32 = 0 as u32;
    kms = get_kms(crtc);
    catalog = (*(kms)).catalog;
    if ((((*(((*((((&raw mut (*(catalog)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset(((0 as i32)) as isize))).sblk)).ltm).version) == ((((65539 as i32)) as u32))) {
        version = (((2 as i32)) as u32);
    } else {
        version = ((((*(((*((((&raw mut (*(catalog)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset(((0 as i32)) as isize))).sblk)).ltm).version) >> (((16 as i32)) as u32));
    }
    snprintf((((&raw mut (feature_name))) as *mut u8), (256 as u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"SDE_DSPP_LTM_V\0".as_ptr()) as *mut u8), version);
    match ((version) as i128) {
        1 | 2 => '__kf_sw_1: {
            _sde_cp_crtc_install_immutable_property(crtc, (((&raw mut (feature_name))) as *mut u8), (((23 as i32)) as u32));
            _sde_cp_crtc_install_range_property(crtc, ((b"SDE_DSPP_LTM_INIT_V1\0".as_ptr()) as *mut u8), (((24 as i32)) as u32), (0 as u64), (!((0 as u64))), (0 as u64));
            _sde_cp_create_local_blob(crtc, (((24 as i32)) as u32), (((16u64)) as i32));
            _sde_cp_crtc_install_range_property(crtc, ((b"SDE_DSPP_LTM_ROI_V1\0".as_ptr()) as *mut u8), (((25 as i32)) as u32), (0 as u64), (!((0 as u64))), (0 as u64));
            _sde_cp_create_local_blob(crtc, (((25 as i32)) as u32), (((24u64)) as i32));
            _sde_cp_crtc_install_enum_property(crtc, (((26 as i32)) as u32), (((&raw const (sde_ltm_hist_modes))) as *const drm_prop_enum_list), (((2 as u64)) as u32), ((b"SDE_DSPP_LTM_HIST_CTRL_V1\0".as_ptr()) as *mut u8));
            _sde_cp_crtc_install_range_property(crtc, ((b"SDE_DSPP_LTM_HIST_THRESH_V1\0".as_ptr()) as *mut u8), (((27 as i32)) as u32), (0 as u64), (1023 as u64), (0 as u64));
            _sde_cp_crtc_install_range_property(crtc, ((b"SDE_DSPP_LTM_SET_BUF_V1\0".as_ptr()) as *mut u8), (((28 as i32)) as u32), (0 as u64), (!((0 as u64))), (0 as u64));
            _sde_cp_create_local_blob(crtc, (((28 as i32)) as u32), (((24u64)) as i32));
            _sde_cp_crtc_install_range_property(crtc, ((b"SDE_DSPP_LTM_QUEUE_BUF_V1\0".as_ptr()) as *mut u8), (((29 as i32)) as u32), (0 as u64), (!((0 as u64))), (0 as u64));
            _sde_cp_crtc_install_range_property(crtc, ((b"SDE_DSPP_LTM_QUEUE_BUF2_V1\0".as_ptr()) as *mut u8), (((30 as i32)) as u32), (0 as u64), (!((0 as u64))), (0 as u64));
            _sde_cp_crtc_install_range_property(crtc, ((b"SDE_DSPP_LTM_QUEUE_BUF3_V1\0".as_ptr()) as *mut u8), (((31 as i32)) as u32), (0 as u64), (!((0 as u64))), (0 as u64));
            _sde_cp_crtc_install_range_property(crtc, ((b"SDE_DSPP_LTM_VLUT_V1\0".as_ptr()) as *mut u8), (((32 as i32)) as u32), (0 as u64), (!((0 as u64))), (0 as u64));
            _sde_cp_create_local_blob(crtc, (((32 as i32)) as u32), (((4224u64)) as i32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __drm_err(((b"version %d not supported\n\0".as_ptr()) as *const u8), version);
            break '__kf_sw_1;
        },
    }
}

// source line 3203
unsafe extern "C" fn _dspp_rc_install_property(mut crtc: *mut drm_crtc) {
    let mut feature_name: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut catalog: *mut sde_mdss_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_mdss_cfg);
    let mut prop_node: *mut sde_cp_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cp_node);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut version: u32 = 0 as u32;
    if (!(!(crtc).is_null())) {
        __drm_err(((b"invalid arguments\0".as_ptr()) as *const u8));
        return;
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    if (!(!(sde_crtc).is_null())) {
        __drm_err(((b"invalid sde_crtc %pK\n\0".as_ptr()) as *const u8), sde_crtc);
        return;
    }
    kms = get_kms(crtc);
    catalog = (*(kms)).catalog;
    version = ((((*(((*((((&raw mut (*(catalog)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset(((0 as i32)) as isize))).sblk)).rc).version) >> (((16 as i32)) as u32));
    match ((version) as i128) {
        1 => '__kf_sw_1: {
            snprintf((((&raw mut (feature_name))) as *mut u8), (256 as u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"SDE_DSPP_RC_MASK_V\0".as_ptr()) as *mut u8), version);
            _sde_cp_crtc_install_blob_property(crtc, (((&raw mut (feature_name))) as *mut u8), (((34 as i32)) as u32), (((21856u64)) as u32));
            if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((30 as i32)) as u64), (((((&raw mut (*(catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((30 as i32)) as u64), (((((&raw mut (*(catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                break '__kf_sw_1;
            }
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"rc using lm flush override\n\0".as_ptr()) as *const u8));
            {
                prop_node = { {
}
((((((((*((((&raw mut (*(sde_crtc)).cp_feature_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cp_node) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut sde_cp_node = { {
}
(((((((((*(prop_node)).cp_feature_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cp_node) }; prop_node = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(prop_node)).cp_feature_list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(sde_crtc)).cp_feature_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    if (((*(prop_node)).feature) == ((((34 as i32)) as u32))) {
                        (*(prop_node)).lm_flush_override = ((1 as i32)) != 0;
                        break '__kf_loop_2;
                    }
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __drm_err(((b"version %d not supported\n\0".as_ptr()) as *const u8), version);
            break '__kf_sw_1;
        },
    }
}

// source line 3254
unsafe extern "C" fn _dspp_spr_install_property(mut crtc: *mut drm_crtc) {
    let mut feature_name: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut version: u32 = (0 as u32);
    kms = get_kms(crtc);
    if (!(!(kms).is_null())) {
        __drm_err(((b"!kms = %d\n \0".as_ptr()) as *const u8), (((!(!(kms).is_null()))) as i32));
        return;
    }
    version = ((((*(((*((((&raw mut (*((*(kms)).catalog)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset(((0 as i32)) as isize))).sblk)).spr).version) >> (((16 as i32)) as u32));
    match ((version) as i128) {
        2 => '__kf_sw_1: {
            snprintf((((&raw mut (feature_name))) as *mut u8), (256 as u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"SDE_SPR_UDC_CFG_V\0".as_ptr()) as *mut u8), version);
            _sde_cp_crtc_install_blob_property(crtc, (((&raw mut (feature_name))) as *mut u8), (((36 as i32)) as u32), (((3144u64)) as u32));
            snprintf((((&raw mut (feature_name))) as *mut u8), (256 as u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"SDE_SPR_INIT_CFG_V\0".as_ptr()) as *mut u8), version);
            _sde_cp_crtc_install_blob_property(crtc, (((&raw mut (feature_name))) as *mut u8), (((35 as i32)) as u32), (((304u64)) as u32));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            snprintf((((&raw mut (feature_name))) as *mut u8), (256 as u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"SDE_SPR_INIT_CFG_V\0".as_ptr()) as *mut u8), version);
            _sde_cp_crtc_install_blob_property(crtc, (((&raw mut (feature_name))) as *mut u8), (((35 as i32)) as u32), (((304u64)) as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __drm_err(((b"version %d not supported\n\0".as_ptr()) as *const u8), version);
            break '__kf_sw_1;
        },
    }
}

// source line 3293
unsafe extern "C" fn _lm_gc_install_property(mut crtc: *mut drm_crtc) {
    let mut feature_name: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut catalog: *mut sde_mdss_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_mdss_cfg);
    let mut version: u32 = 0 as u32;
    kms = get_kms(crtc);
    catalog = (*(kms)).catalog;
    version = ((((*(((*((((&raw mut (*(catalog)).mixer)) as *mut sde_lm_cfg)).wrapping_offset(((0 as i32)) as isize))).sblk)).gc).version) >> (((16 as i32)) as u32));
    snprintf((((&raw mut (feature_name))) as *mut u8), (256 as u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"SDE_LM_GC_V\0".as_ptr()) as *mut u8), version);
    match ((version) as i128) {
        1 => '__kf_sw_1: {
            _sde_cp_crtc_install_blob_property(crtc, (((&raw mut (feature_name))) as *mut u8), (((50 as i32)) as u32), (((7688u64)) as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __drm_err(((b"version %d not supported\n\0".as_ptr()) as *const u8), version);
            break '__kf_sw_1;
        },
    }
}

// source line 3316
unsafe extern "C" fn _dspp_gamut_install_property(mut crtc: *mut drm_crtc) {
    let mut feature_name: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut catalog: *mut sde_mdss_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_mdss_cfg);
    let mut version: u32 = 0 as u32;
    kms = get_kms(crtc);
    catalog = (*(kms)).catalog;
    version = ((((*(((*((((&raw mut (*(catalog)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset(((0 as i32)) as isize))).sblk)).gamut).version) >> (((16 as i32)) as u32));
    snprintf((((&raw mut (feature_name))) as *mut u8), (256 as u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"SDE_DSPP_GAMUT_V\0".as_ptr()) as *mut u8), version);
    match ((version) as i128) {
        4 => '__kf_sw_1: {
            _sde_cp_crtc_install_blob_property(crtc, (((&raw mut (feature_name))) as *mut u8), (((9 as i32)) as u32), (((39536u64)) as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __drm_err(((b"version %d not supported\n\0".as_ptr()) as *const u8), version);
            break '__kf_sw_1;
        },
    }
}

// source line 3341
unsafe extern "C" fn _dspp_gc_install_property(mut crtc: *mut drm_crtc) {
    let mut feature_name: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut catalog: *mut sde_mdss_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_mdss_cfg);
    let mut version: u32 = 0 as u32;
    kms = get_kms(crtc);
    catalog = (*(kms)).catalog;
    version = ((((*(((*((((&raw mut (*(catalog)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset(((0 as i32)) as isize))).sblk)).gc).version) >> (((16 as i32)) as u32));
    snprintf((((&raw mut (feature_name))) as *mut u8), (256 as u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"SDE_DSPP_GC_V\0".as_ptr()) as *mut u8), version);
    match ((version) as i128) {
        1 | 2 => '__kf_sw_1: {
            _sde_cp_crtc_install_blob_property(crtc, (((&raw mut (feature_name))) as *mut u8), (((2 as i32)) as u32), (((7688u64)) as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __drm_err(((b"version %d not supported\n\0".as_ptr()) as *const u8), version);
            break '__kf_sw_1;
        },
    }
}

// source line 3366
unsafe extern "C" fn _dspp_igc_install_property(mut crtc: *mut drm_crtc) {
    let mut feature_name: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut catalog: *mut sde_mdss_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_mdss_cfg);
    let mut version: u32 = 0 as u32;
    kms = get_kms(crtc);
    catalog = (*(kms)).catalog;
    version = ((((*(((*((((&raw mut (*(catalog)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset(((0 as i32)) as isize))).sblk)).igc).version) >> (((16 as i32)) as u32));
    snprintf((((&raw mut (feature_name))) as *mut u8), (256 as u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"SDE_DSPP_IGC_V\0".as_ptr()) as *mut u8), version);
    match ((version) as i128) {
        3 | 4 | 5 => '__kf_sw_1: {
            _sde_cp_crtc_install_blob_property(crtc, (((&raw mut (feature_name))) as *mut u8), (0 as u32), (((4632u64)) as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __drm_err(((b"version %d not supported\n\0".as_ptr()) as *const u8), version);
            break '__kf_sw_1;
        },
    }
}

// source line 3392
unsafe extern "C" fn _dspp_hist_install_property(mut crtc: *mut drm_crtc) {
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut catalog: *mut sde_mdss_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_mdss_cfg);
    let mut version: u32 = 0 as u32;
    kms = get_kms(crtc);
    catalog = (*(kms)).catalog;
    version = ((((*(((*((((&raw mut (*(catalog)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset(((0 as i32)) as isize))).sblk)).hist).version) >> (((16 as i32)) as u32));
    match ((version) as i128) {
        1 => '__kf_sw_1: {
            _sde_cp_crtc_install_enum_property(crtc, (((11 as i32)) as u32), (((&raw const (sde_hist_modes))) as *const drm_prop_enum_list), (((2 as u64)) as u32), ((b"SDE_DSPP_HIST_CTRL_V1\0".as_ptr()) as *mut u8));
            _sde_cp_crtc_install_range_property(crtc, ((b"SDE_DSPP_HIST_IRQ_V1\0".as_ptr()) as *mut u8), (((12 as i32)) as u32), (0 as u64), (((((!((0 as u32)))) as u16)) as u64), (0 as u64));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __drm_err(((b"version %d not supported\n\0".as_ptr()) as *const u8), version);
            break '__kf_sw_1;
        },
    }
}

// source line 3416
unsafe extern "C" fn _dspp_dither_install_property(mut crtc: *mut drm_crtc) {
    let mut feature_name: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut catalog: *mut sde_mdss_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_mdss_cfg);
    let mut version: u32 = 0 as u32;
    kms = get_kms(crtc);
    catalog = (*(kms)).catalog;
    version = ((((*(((*((((&raw mut (*(catalog)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset(((0 as i32)) as isize))).sblk)).dither).version) >> (((16 as i32)) as u32));
    snprintf((((&raw mut (feature_name))) as *mut u8), (256 as u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"SDE_DSPP_PA_DITHER_V\0".as_ptr()) as *mut u8), version);
    match ((version) as i128) {
        1 => '__kf_sw_1: {
            _sde_cp_crtc_install_blob_property(crtc, (((&raw mut (feature_name))) as *mut u8), (((10 as i32)) as u32), (((80u64)) as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __drm_err(((b"version %d not supported\n\0".as_ptr()) as *const u8), version);
            break '__kf_sw_1;
        },
    }
}

// source line 3441
unsafe extern "C" fn _dspp_demura_install_v1_property(mut crtc: *mut drm_crtc) {
    _sde_cp_crtc_install_range_property(crtc, ((b"SDE_DEMURA_BACKLIGHT_V1\0".as_ptr()) as *mut u8), (((38 as i32)) as u32), (0 as u64), (((!((0 as u32)))) as u64), (0 as u64));
    _sde_cp_crtc_install_bitmask_property(crtc, ((b"SDE_DEMURA_BOOT_PLANE_V1\0".as_ptr()) as *mut u8), (((39 as i32)) as u32), ((1 as i32)) != 0, (((&raw const (sde_demura_fetch_planes))) as *const drm_prop_enum_list), (((4 as u64)) as u32), (((15 as i32)) as u64));
    _sde_cp_crtc_install_blob_property(crtc, ((b"SDE_DEMURA_CFG0_PARAM2\0".as_ptr()) as *mut u8), (((40 as i32)) as u32), (((6152u64)) as u32));
}

// source line 3455
unsafe extern "C" fn _dspp_demura_install_property(mut crtc: *mut drm_crtc) {
    let mut demura_init_cfg: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut catalog: *mut sde_mdss_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_mdss_cfg);
    let mut version: u32 = 0 as u32;
    kms = get_kms(crtc);
    catalog = (*(kms)).catalog;
    version = ((((*(((*((((&raw mut (*(catalog)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset(((0 as i32)) as isize))).sblk)).demura).version) >> (((16 as i32)) as u32));
    snprintf((((&raw mut (demura_init_cfg))) as *mut u8), (256 as u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"SDE_DEMURA_INIT_CFG_V\0".as_ptr()) as *mut u8), version);
    match ((version) as i128) {
        1 | 2 => '__kf_sw_1: {
            _sde_cp_crtc_install_blob_property(crtc, ((b"SDE_DEMURA_INIT_CFG_V1\0".as_ptr()) as *mut u8), (((37 as i32)) as u32), (((8560u64)) as u32));
            _dspp_demura_install_v1_property(crtc);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            _sde_cp_crtc_install_blob_property(crtc, (((&raw mut (demura_init_cfg))) as *mut u8), (((37 as i32)) as u32), (((8560u64)) as u32));
            _dspp_demura_install_v1_property(crtc);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __drm_err(((b"version %d not supported\n\0".as_ptr()) as *const u8), version);
            break '__kf_sw_1;
        },
    }
}

// source line 3488
unsafe extern "C" fn _sde_cp_update_list(mut prop_node: *mut sde_cp_node, mut crtc: *mut sde_crtc, mut cp_dirty_list: bool) {
    match (((*(prop_node)).feature) as i128) {
        15 | 16 | 17 | 18 | 19 | 20 | 21 | 22 => '__kf_sw_1: {
            if cp_dirty_list {
                list_add_tail((((&raw mut (*(prop_node)).cp_dirty_list)) as *mut list_head), (((&raw mut (*(crtc)).ad_dirty)) as *mut list_head));
            } else {
                list_add_tail((((&raw mut (*(prop_node)).cp_active_list)) as *mut list_head), (((&raw mut (*(crtc)).ad_active)) as *mut list_head));
            }
            break '__kf_sw_1;
        },
        28 | 29 | 30 | 31 | 42 => '__kf_sw_1: {
            if cp_dirty_list {
                list_add_tail((((&raw mut (*(prop_node)).cp_dirty_list)) as *mut list_head), (((&raw mut (*(crtc)).cp_dirty_list)) as *mut list_head));
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            if cp_dirty_list {
                list_add_tail((((&raw mut (*(prop_node)).cp_dirty_list)) as *mut list_head), (((&raw mut (*(crtc)).cp_dirty_list)) as *mut list_head));
            } else {
                list_add_tail((((&raw mut (*(prop_node)).cp_active_list)) as *mut list_head), (((&raw mut (*(crtc)).cp_active_list)) as *mut list_head));
            }
            break '__kf_sw_1;
        },
    }
}

// source line 3527
unsafe extern "C" fn _sde_cp_ad_validate_prop(mut prop_node: *mut sde_cp_node, mut crtc: *mut sde_crtc) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    let mut ad_prop: u32 = 0 as u32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(crtc)).num_mixers))) && ((!((ret) != 0))))) { break '__kf_loop_1; }
            if (!(!(((*((((&raw mut (*(crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_dspp).is_null())) {
                ret = ((22 as i32)).wrapping_neg();
                continue '__kf_loop_1;
            }
            match (((*(prop_node)).feature) as i128) {
                15 => '__kf_sw_2: {
                    ad_prop = (0 as u32);
                    break '__kf_sw_2;
                },
                16 => '__kf_sw_2: {
                    ad_prop = (((1 as i32)) as u32);
                    break '__kf_sw_2;
                },
                17 => '__kf_sw_2: {
                    ad_prop = (((2 as i32)) as u32);
                    break '__kf_sw_2;
                },
                18 => '__kf_sw_2: {
                    ad_prop = (((3 as i32)) as u32);
                    break '__kf_sw_2;
                },
                19 => '__kf_sw_2: {
                    ad_prop = (((5 as i32)) as u32);
                    break '__kf_sw_2;
                },
                20 => '__kf_sw_2: {
                    ad_prop = (((6 as i32)) as u32);
                    break '__kf_sw_2;
                },
                21 => '__kf_sw_2: {
                    ad_prop = (((7 as i32)) as u32);
                    break '__kf_sw_2;
                },
                22 => '__kf_sw_2: {
                    ad_prop = (((8 as i32)) as u32);
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    return (0 as i32);
                },
            }
            if (!((((*(((*((((&raw mut (*(crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_dspp)).ops).validate_ad).is_some())) {
                ret = ((22 as i32)).wrapping_neg();
            } else {
                ret = ((((*(((*((((&raw mut (*(crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_dspp)).ops).validate_ad).unwrap_unchecked())(((*((((&raw mut (*(crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_dspp, (((&raw mut (ad_prop))) as *mut u32));
            }
        }
    }
    return ret;
}

// source line 3576
unsafe extern "C" fn _sde_cp_ad_interrupt_cb(mut arg: *mut core::ffi::c_void, mut irq_idx: i32) {
    let mut crtc: *mut sde_crtc = ((arg) as *mut sde_crtc);
    sde_crtc_event_queue((((&raw mut (*(crtc)).base)) as *mut drm_crtc), Some(_sde_cp_notify_ad_event), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), ((1 as i32)) != 0);
}

// source line 3584
unsafe extern "C" fn _sde_cp_notify_ad_event(mut crtc_drm: *mut drm_crtc, mut arg: *mut core::ffi::c_void) {
    let mut input_bl: u32 = (0 as u32);
    let mut output_bl: u32 = (0 as u32);
    let mut scale: u32 = (((65535 as i32)) as u32);
    let mut hw_lm: *mut sde_hw_mixer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_mixer);
    let mut hw_dspp: *mut sde_hw_dspp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_dspp);
    let mut num_mixers: u32 = 0 as u32;
    let mut crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut event: drm_event = core::mem::zeroed::<drm_event>();
    let mut i: i32 = 0 as i32;
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut ret: i32 = 0 as i32;
    crtc = { {
}
(((((((crtc_drm) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    num_mixers = _sde_cp_get_num_dspp_mixers(crtc);
    if (!((num_mixers) != 0)) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_mixers))) { break '__kf_loop_1; }
            hw_lm = ((*((((&raw mut (*(crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_lm;
            hw_dspp = ((*((((&raw mut (*(crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_dspp;
            if (!(((*(hw_lm)).cfg).right_mixer)) {
                break '__kf_loop_1;
            }
        }
    }
    if (!(!(hw_dspp).is_null())) {
        return;
    }
    kms = get_kms(crtc_drm);
    if (((!(!(kms).is_null()))) || ((!(!((*(kms)).dev).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arg(s)\n\0".as_ptr()) as *const u8), ((b"_sde_cp_notify_ad_event\0".as_ptr()) as *const u8), (3615 as i32)) };
        return;
    }
    r#priv = (((*((*(kms)).dev)).dev_private) as *mut msm_drm_private);
    ret = pm_runtime_resume_and_get((*((*(kms)).dev)).dev);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to enable power resource %d\n\0".as_ptr()) as *const u8), ((b"_sde_cp_notify_ad_event\0".as_ptr()) as *const u8), (3622 as i32), ret) };
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_cp_notify_ad_event\0".as_ptr()) as *const u8), (3623 as i32), ((-1i128) as i32), ret, (60333 as i32), (3235823343 as u32));
        return;
    }
    ((((*(hw_dspp)).ops).ad_read_intr_resp).unwrap_unchecked())(hw_dspp, (0 as u32), (((&raw mut (input_bl))) as *mut u32), (((&raw mut (output_bl))) as *mut u32));
    pm_runtime_put_sync((*((*(kms)).dev)).dev);
    if (((!((input_bl) != 0))) || (((input_bl) < (output_bl)))) {
        return;
    }
    scale = { let __a: u32 = ((output_bl).wrapping_mul((((65535 as i32)) as u32))); let __b: u32 = input_bl; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    (event).length = (((4u64)) as u32);
    (event).r#type = (2147483649 as u32);
    msm_mode_object_event_notify((((&raw mut (*(crtc_drm)).base)) as *mut drm_mode_object), (*(crtc_drm)).dev, (((&raw mut (event))) as *mut drm_event), (((((&raw mut (scale))) as *mut u32)) as *mut u8));
}

// source line 3641
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cp_ad_interrupt(mut crtc_drm: *mut drm_crtc, mut en: bool, mut ad_irq: *mut sde_irq_callback) -> i32 {
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut num_mixers: u32 = 0 as u32;
    let mut hw_lm: *mut sde_hw_mixer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_mixer);
    let mut hw_dspp: *mut sde_hw_dspp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_dspp);
    let mut crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut i: i32 = 0 as i32;
    let mut irq_idx: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    let mut prop_node: sde_cp_node = core::mem::zeroed::<sde_cp_node>();
    let mut node: *mut sde_crtc_irq_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_irq_info);
    '__lbl_exit: {
        kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
        hw_dspp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_dspp);
        node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_irq_info);
        if (((!(!(crtc_drm).is_null()))) || ((!(!(ad_irq).is_null())))) {
            __drm_err(((b"invalid crtc %pK irq %pK\n\0".as_ptr()) as *const u8), crtc_drm, ad_irq);
            return ((22 as i32)).wrapping_neg();
        }
        crtc = { {
}
(((((((crtc_drm) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
        if (!(!(crtc).is_null())) {
            __drm_err(((b"invalid sde_crtc %pK\n\0".as_ptr()) as *const u8), crtc);
            return ((22 as i32)).wrapping_neg();
        }
        kms = get_kms(crtc_drm);
        num_mixers = _sde_cp_get_num_dspp_mixers(crtc);
        memset((((((&raw mut (prop_node))) as *mut sde_cp_node)) as *mut core::ffi::c_void), (0 as i32), (104u64));
        (prop_node).feature = (((20 as i32)) as u32);
        ret = _sde_cp_ad_validate_prop((((&raw mut (prop_node))) as *mut sde_cp_node), crtc);
        if (ret) != 0 {
            __drm_err(((b"Ad not supported ret %d\n\0".as_ptr()) as *const u8), ret);
            break '__lbl_exit;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (num_mixers))) { break '__kf_loop_1; }
                hw_lm = ((*((((&raw mut (*(crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_lm;
                hw_dspp = ((*((((&raw mut (*(crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_dspp;
                if (!(((*(hw_lm)).cfg).right_mixer)) {
                    break '__kf_loop_1;
                }
            }
        }
        if (!(!(hw_dspp).is_null())) {
            __drm_err(((b"invalid dspp\n\0".as_ptr()) as *const u8));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        irq_idx = sde_core_irq_idx_lookup(kms, (((26 as i32)) as u32), (*(hw_dspp)).idx);
        if ((irq_idx) < ((0 as i32))) {
            __drm_err(((b"failed to get the irq idx ret %d\n\0".as_ptr()) as *const u8), irq_idx);
            ret = irq_idx;
            break '__lbl_exit;
        }
        node = { {
}
(((((((ad_irq) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_irq_info) };
        if (!(en)) {
            {
                {
                    (1 as i32);
                    flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(node)).state_lock)) as *mut spinlock)));
                }
                {
                }
                {
                }
            }
            if (((*(node)).state) == ((((1 as i32)) as u32))) {
                ret = sde_core_irq_disable(kms, (((&raw mut (irq_idx))) as *mut i32), (((1 as i32)) as u32));
                if (ret) != 0 {
                    __drm_err(((b"disable irq %d error %d\n\0".as_ptr()) as *const u8), irq_idx, ret);
                } else {
                    (*(node)).state = (0 as u32);
                }
            } else {
                (*(node)).state = (0 as u32);
            }
            spin_unlock_irqrestore((((&raw mut (*(node)).state_lock)) as *mut spinlock), flags);
            sde_core_irq_unregister_callback(kms, irq_idx, ad_irq);
            ret = (0 as i32);
            break '__lbl_exit;
        }
        (*(ad_irq)).arg = ((crtc) as *mut core::ffi::c_void);
        (*(ad_irq)).func = Some(_sde_cp_ad_interrupt_cb);
        ret = sde_core_irq_register_callback(kms, irq_idx, ad_irq);
        if (ret) != 0 {
            __drm_err(((b"failed to register the callback ret %d\n\0".as_ptr()) as *const u8), ret);
            break '__lbl_exit;
        }
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(node)).state_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        if (((((*(node)).state) == ((((3 as i32)) as u32)))) || ((((*(node)).state) == ((0 as u32))))) {
            ret = sde_core_irq_enable(kms, (((&raw mut (irq_idx))) as *mut i32), (((1 as i32)) as u32));
            if (ret) != 0 {
                __drm_err(((b"enable irq %d error %d\n\0".as_ptr()) as *const u8), irq_idx, ret);
                sde_core_irq_unregister_callback(kms, irq_idx, ad_irq);
            } else {
                (*(node)).state = (((1 as i32)) as u32);
            }
        }
        spin_unlock_irqrestore((((&raw mut (*(node)).state_lock)) as *mut spinlock), flags);
    } // label: exit
    return ret;
    0 as i32
}

// source line 3742
unsafe extern "C" fn _sde_cp_ad_set_prop(mut sde_crtc: *mut sde_crtc, mut ad_prop: u32) {
    let mut ad_cfg: sde_ad_hw_cfg = core::mem::zeroed::<sde_ad_hw_cfg>();
    let mut hw_cfg: sde_hw_cp_cfg = core::mem::zeroed::<sde_hw_cp_cfg>();
    let mut hw_dspp: *mut sde_hw_dspp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_dspp);
    let mut hw_lm: *mut sde_hw_mixer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_mixer);
    let mut num_mixers: u32 = (*(sde_crtc)).num_mixers;
    let mut i: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    (hw_cfg).num_of_mixers = (*(sde_crtc)).num_mixers;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < (num_mixers))) && ((!((ret) != 0))))) { break '__kf_loop_1; }
            hw_lm = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_lm;
            hw_dspp = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_dspp;
            if (((((((!(!(hw_lm).is_null()))) || ((!(!(hw_dspp).is_null()))))) || ((!((((*(hw_dspp)).ops).validate_ad).is_some()))))) || ((!((((*(hw_dspp)).ops).setup_ad).is_some())))) {
                ret = ((22 as i32)).wrapping_neg();
                continue '__kf_loop_1;
            }
            (hw_cfg).displayh = ((num_mixers).wrapping_mul(((*(hw_lm)).cfg).out_width));
            (hw_cfg).displayv = ((*(hw_lm)).cfg).out_height;
            (hw_cfg).mixer_info = ((hw_lm) as *mut core::ffi::c_void);
            (ad_cfg).prop = ad_prop;
            (ad_cfg).hw_cfg = (((&raw mut (hw_cfg))) as *mut sde_hw_cp_cfg);
            ret = ((((*(hw_dspp)).ops).validate_ad).unwrap_unchecked())(hw_dspp, (((&raw mut (ad_prop))) as *mut u32));
            if (!((ret) != 0)) {
                ((((*(hw_dspp)).ops).setup_ad).unwrap_unchecked())(hw_dspp, (((((&raw mut (ad_cfg))) as *mut sde_ad_hw_cfg)) as *mut core::ffi::c_void));
            }
        }
    }
}

// source line 3774
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cp_crtc_pre_ipc(mut drm_crtc: *mut drm_crtc) {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut dev_private: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut aiqe_enable: bool = ((0 as i32)) != 0;
    if (((((!(!(drm_crtc).is_null()))) || ((!(!((*(drm_crtc)).dev).is_null()))))) || ((!(!((*((*(drm_crtc)).dev)).dev_private).is_null())))) {
        __drm_err(((b"invalid drm_crtc %pK dev %pK\n\0".as_ptr()) as *const u8), drm_crtc, (if !(drm_crtc).is_null() { (*(drm_crtc)).dev } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device) }));
        return;
    }
    sde_crtc = { {
}
(((((((drm_crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    if (!(!(sde_crtc).is_null())) {
        __drm_err(((b"invalid sde_crtc %pK\n\0".as_ptr()) as *const u8), sde_crtc);
        return;
    }
    _sde_cp_ad_set_prop(sde_crtc, (((9 as i32)) as u32));
    aiqe_enable = (((((aiqe_is_client_registered((((1 as i32)) as u32), (((&raw mut (*(sde_crtc)).aiqe_top_level)) as *mut sde_aiqe_top_level))) as i32)) != 0) || ((((aiqe_is_client_registered((((4 as i32)) as u32), (((&raw mut (*(sde_crtc)).aiqe_top_level)) as *mut sde_aiqe_top_level))) as i32)) != 0));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_cp_crtc_pre_ipc\0".as_ptr()) as *const u8), (3799 as i32), ((-1i128) as i32), ((aiqe_enable) as i32), (3235823343 as u32));
    if aiqe_enable {
        dev_private = (((*((*(drm_crtc)).dev)).dev_private) as *mut msm_drm_private);
        sde_power_set_clk_retention((((&raw mut (*(dev_private)).phandle)) as *mut sde_power_handle), ((b"lut_clk\0".as_ptr()) as *mut u8), ((1 as i32)) != 0);
    }
}

// source line 3806
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cp_crtc_post_ipc(mut drm_crtc: *mut drm_crtc) {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut dev_private: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut aiqe_enable: bool = ((0 as i32)) != 0;
    if (((((!(!(drm_crtc).is_null()))) || ((!(!((*(drm_crtc)).dev).is_null()))))) || ((!(!((*((*(drm_crtc)).dev)).dev_private).is_null())))) {
        __drm_err(((b"invalid drm_crtc %pK dev %pK\n\0".as_ptr()) as *const u8), drm_crtc, (if !(drm_crtc).is_null() { (*(drm_crtc)).dev } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device) }));
        return;
    }
    sde_crtc = { {
}
(((((((drm_crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    if (!(!(sde_crtc).is_null())) {
        __drm_err(((b"invalid sde_crtc %pK\n\0".as_ptr()) as *const u8), sde_crtc);
        return;
    }
    _sde_cp_ad_set_prop(sde_crtc, (((10 as i32)) as u32));
    sde_set_mdnie_psr(sde_crtc);
    aiqe_enable = (((((aiqe_is_client_registered((((1 as i32)) as u32), (((&raw mut (*(sde_crtc)).aiqe_top_level)) as *mut sde_aiqe_top_level))) as i32)) != 0) || ((((aiqe_is_client_registered((((4 as i32)) as u32), (((&raw mut (*(sde_crtc)).aiqe_top_level)) as *mut sde_aiqe_top_level))) as i32)) != 0));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_cp_crtc_post_ipc\0".as_ptr()) as *const u8), (3832 as i32), ((-1i128) as i32), ((aiqe_enable) as i32), (3235823343 as u32));
    if aiqe_enable {
        dev_private = (((*((*(drm_crtc)).dev)).dev_private) as *mut msm_drm_private);
        sde_power_set_clk_retention((((&raw mut (*(dev_private)).phandle)) as *mut sde_power_handle), ((b"lut_clk\0".as_ptr()) as *mut u8), ((0 as i32)) != 0);
    }
}

// source line 3839
unsafe extern "C" fn _sde_cp_hist_interrupt_cb(mut arg: *mut core::ffi::c_void, mut irq_idx: i32) {
    let mut crtc: *mut sde_crtc = ((arg) as *mut sde_crtc);
    let mut crtc_drm: *mut drm_crtc = (((&raw mut (*(crtc)).base)) as *mut drm_crtc);
    let mut hw_dspp: *mut sde_hw_dspp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_dspp);
    let mut lock_hist: u32 = (((1 as i32)) as u32);
    let mut i: u32 = 0 as u32;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(crtc)).num_mixers))) { break '__kf_loop_1; }
            if (!(!(((*((((&raw mut (*(crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_dspp).is_null())) {
                continue '__kf_loop_1;
            }
            hw_dspp = ((*((((&raw mut (*(crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_dspp;
            if ((!(hw_dspp).is_null()) && ((((*(hw_dspp)).ops).lock_histogram).is_some())) {
                ((((*(hw_dspp)).ops).lock_histogram).unwrap_unchecked())(hw_dspp, (((((&raw mut (lock_hist))) as *mut u32)) as *mut core::ffi::c_void));
            }
        }
    }
    (*(crtc)).hist_irq_idx = irq_idx;
    sde_crtc_event_queue(crtc_drm, Some(_sde_cp_notify_hist_event), (((((&raw mut (*(crtc)).hist_irq_idx)) as *mut i32)) as *mut core::ffi::c_void), ((1 as i32)) != 0);
}

// source line 3862
unsafe extern "C" fn _sde_cp_notify_hist_event(mut crtc_drm: *mut drm_crtc, mut arg: *mut core::ffi::c_void) {
    let mut hw_dspp: *mut sde_hw_dspp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_dspp);
    let mut crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut event: drm_event = core::mem::zeroed::<drm_event>();
    let mut hist_data: *mut drm_msm_hist = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_hist);
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut node: *mut sde_crtc_irq_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_irq_info);
    let mut flags: u64 = 0 as u64;
    let mut state_flags: u64 = 0 as u64;
    let mut ret: i32 = 0 as i32;
    let mut irq_idx: i32 = 0 as i32;
    let mut i: u32 = 0 as u32;
    let mut lock_hist: u32 = (0 as u32);
    let mut num_mixers: u32 = 0 as u32;
    if (((!(!(crtc_drm).is_null()))) || ((!(!(arg).is_null())))) {
        __drm_err(((b"invalid drm crtc %pK or arg %pK\n\0".as_ptr()) as *const u8), crtc_drm, arg);
        return;
    }
    crtc = { {
}
(((((((crtc_drm) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    if (!(!(crtc).is_null())) {
        __drm_err(((b"invalid sde_crtc %pK\n\0".as_ptr()) as *const u8), crtc);
        return;
    }
    kms = get_kms(crtc_drm);
    if (((!(!(kms).is_null()))) || ((!(!((*(kms)).dev).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arg(s)\n\0".as_ptr()) as *const u8), ((b"_sde_cp_notify_hist_event\0".as_ptr()) as *const u8), (3887 as i32)) };
        return;
    }
    sde_vm_lock(kms);
    if (!(sde_vm_owns_hw(kms))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"op not supported due to HW unavailability\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        sde_vm_unlock(kms);
        return;
    }
    sde_vm_unlock(kms);
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(crtc)).spin_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    node = _sde_cp_get_intr_node((2147483648 as u32), crtc);
    num_mixers = _sde_cp_get_num_dspp_mixers(crtc);
    if (!(!(node).is_null())) {
        spin_unlock_irqrestore((((&raw mut (*(crtc)).spin_lock)) as *mut spinlock), flags);
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"cannot find histogram event node in crtc\n\0".as_ptr()) as *const u8));
        ret = pm_runtime_resume_and_get((*((*(kms)).dev)).dev);
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to enable power resource %d\n\0".as_ptr()) as *const u8), ((b"_sde_cp_notify_hist_event\0".as_ptr()) as *const u8), (3911 as i32), ret) };
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_cp_notify_hist_event\0".as_ptr()) as *const u8), (3912 as i32), ((-1i128) as i32), ret, (60333 as i32), (3235823343 as u32));
            return;
        }
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_mixers))) { break '__kf_loop_1; }
                hw_dspp = ((*((((&raw mut (*(crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_dspp;
                if ((!(hw_dspp).is_null()) && ((((*(hw_dspp)).ops).lock_histogram).is_some())) {
                    ((((*(hw_dspp)).ops).lock_histogram).unwrap_unchecked())(hw_dspp, (((((&raw mut (lock_hist))) as *mut u32)) as *mut core::ffi::c_void));
                }
            }
        }
        pm_runtime_put_sync((*((*(kms)).dev)).dev);
        return;
    }
    irq_idx = (*(((arg) as *mut i32)));
    {
        {
            (1 as i32);
            state_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(node)).state_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if (((*(node)).state) == ((((1 as i32)) as u32))) {
        ret = sde_core_irq_disable_nolock(kms, irq_idx);
        if (ret) != 0 {
            __drm_err(((b"failed to disable irq %d, ret %d\n\0".as_ptr()) as *const u8), irq_idx, ret);
            spin_unlock_irqrestore((((&raw mut (*(node)).state_lock)) as *mut spinlock), state_flags);
            spin_unlock_irqrestore((((&raw mut (*(crtc)).spin_lock)) as *mut spinlock), flags);
            ret = pm_runtime_resume_and_get((*((*(kms)).dev)).dev);
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to enable power resource %d\n\0".as_ptr()) as *const u8), ((b"_sde_cp_notify_hist_event\0".as_ptr()) as *const u8), (3936 as i32), ret) };
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_cp_notify_hist_event\0".as_ptr()) as *const u8), (3937 as i32), ((-1i128) as i32), ret, (60333 as i32), (3235823343 as u32));
                return;
            }
            {
                i = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (num_mixers))) { break '__kf_loop_2; }
                    hw_dspp = ((*((((&raw mut (*(crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_dspp;
                    if ((!(hw_dspp).is_null()) && ((((*(hw_dspp)).ops).lock_histogram).is_some())) {
                        ((((*(hw_dspp)).ops).lock_histogram).unwrap_unchecked())(hw_dspp, (((((&raw mut (lock_hist))) as *mut u32)) as *mut core::ffi::c_void));
                    }
                }
            }
            pm_runtime_put_sync((*((*(kms)).dev)).dev);
            return;
        }
        (*(node)).state = (((3 as i32)) as u32);
    }
    spin_unlock_irqrestore((((&raw mut (*(node)).state_lock)) as *mut spinlock), state_flags);
    spin_unlock_irqrestore((((&raw mut (*(crtc)).spin_lock)) as *mut spinlock), flags);
    if (!(!((*(crtc)).hist_blob).is_null())) {
        return;
    }
    ret = pm_runtime_resume_and_get((*((*(kms)).dev)).dev);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to enable power resource %d\n\0".as_ptr()) as *const u8), ((b"_sde_cp_notify_hist_event\0".as_ptr()) as *const u8), (3961 as i32), ret) };
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_cp_notify_hist_event\0".as_ptr()) as *const u8), (3962 as i32), ((-1i128) as i32), ret, (60333 as i32), (3235823343 as u32));
        return;
    }
    hist_data = (((*((*(crtc)).hist_blob)).data) as *mut drm_msm_hist);
    memset((((((&raw mut (*(hist_data)).data)) as *mut u32)) as *mut core::ffi::c_void), (0 as i32), (1024u64));
    {
        i = (0 as u32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_mixers))) { break '__kf_loop_3; }
            hw_dspp = ((*((((&raw mut (*(crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_dspp;
            if (((!(!(hw_dspp).is_null()))) || ((!((((*(hw_dspp)).ops).read_histogram).is_some())))) {
                __drm_err(((b"invalid dspp %pK or read_histogram func\n\0".as_ptr()) as *const u8), hw_dspp);
                pm_runtime_put_sync((*((*(kms)).dev)).dev);
                return;
            }
            ((((*(hw_dspp)).ops).read_histogram).unwrap_unchecked())(hw_dspp, ((hist_data) as *mut core::ffi::c_void));
        }
    }
    pm_runtime_put_sync((*((*(kms)).dev)).dev);
    if ((_check_histogram_pu_feature(crtc, hist_data)) != ((0 as i32))) {
        return;
    }
    (event).length = (((4u64)) as u32);
    (event).r#type = (2147483648 as u32);
    msm_mode_object_event_notify((((&raw mut (*(crtc_drm)).base)) as *mut drm_mode_object), (*(crtc_drm)).dev, (((&raw mut (event))) as *mut drm_event), (((((&raw mut ((*((*(crtc)).hist_blob)).base).id)) as *mut u32)) as *mut u8));
}

// source line 3994
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cp_hist_interrupt(mut crtc_drm: *mut drm_crtc, mut en: bool, mut hist_irq: *mut sde_irq_callback) -> i32 {
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut num_mixers: u32 = 0 as u32;
    let mut hw_lm: *mut sde_hw_mixer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_mixer);
    let mut hw_dspp: *mut sde_hw_dspp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_dspp);
    let mut crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut node: *mut sde_crtc_irq_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_irq_info);
    let mut i: i32 = 0 as i32;
    let mut irq_idx: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    '__lbl_exit: {
        kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
        hw_dspp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_dspp);
        node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_irq_info);
        ret = (0 as i32);
        if (((!(!(crtc_drm).is_null()))) || ((!(!(hist_irq).is_null())))) {
            __drm_err(((b"invalid crtc %pK irq %pK\n\0".as_ptr()) as *const u8), crtc_drm, hist_irq);
            return ((22 as i32)).wrapping_neg();
        }
        crtc = { {
}
(((((((crtc_drm) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
        if (!(!(crtc).is_null())) {
            __drm_err(((b"invalid sde_crtc %pK\n\0".as_ptr()) as *const u8), crtc);
            return ((22 as i32)).wrapping_neg();
        }
        kms = get_kms(crtc_drm);
        num_mixers = _sde_cp_get_num_dspp_mixers(crtc);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (num_mixers))) { break '__kf_loop_1; }
                hw_lm = ((*((((&raw mut (*(crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_lm;
                hw_dspp = ((*((((&raw mut (*(crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_dspp;
                if (!(((*(hw_lm)).cfg).right_mixer)) {
                    break '__kf_loop_1;
                }
            }
        }
        if (!(!(hw_dspp).is_null())) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"invalid dspp\n\0".as_ptr()) as *const u8));
            return ((19 as i32)).wrapping_neg();
        }
        irq_idx = sde_core_irq_idx_lookup(kms, (((13 as i32)) as u32), (*(hw_dspp)).idx);
        if ((irq_idx) < ((0 as i32))) {
            __drm_err(((b"failed to get the irq idx ret %d\n\0".as_ptr()) as *const u8), irq_idx);
            ret = irq_idx;
            break '__lbl_exit;
        }
        node = { {
}
(((((((hist_irq) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_irq_info) };
        if (!(en)) {
            {
                {
                    (1 as i32);
                    flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(node)).state_lock)) as *mut spinlock)));
                }
                {
                }
                {
                }
            }
            if (((*(node)).state) == ((((1 as i32)) as u32))) {
                (*(node)).state = (((2 as i32)) as u32);
                spin_unlock_irqrestore((((&raw mut (*(node)).state_lock)) as *mut spinlock), flags);
                ret = sde_core_irq_disable(kms, (((&raw mut (irq_idx))) as *mut i32), (((1 as i32)) as u32));
                {
                    {
                        (1 as i32);
                        flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(node)).state_lock)) as *mut spinlock)));
                    }
                    {
                    }
                    {
                    }
                }
                if (ret) != 0 {
                    __drm_err(((b"disable irq %d error %d\n\0".as_ptr()) as *const u8), irq_idx, ret);
                    (*(node)).state = (((1 as i32)) as u32);
                } else {
                    (*(node)).state = (0 as u32);
                }
                spin_unlock_irqrestore((((&raw mut (*(node)).state_lock)) as *mut spinlock), flags);
            } else {
                if (((*(node)).state) == ((((3 as i32)) as u32))) {
                    (*(node)).state = (0 as u32);
                    spin_unlock_irqrestore((((&raw mut (*(node)).state_lock)) as *mut spinlock), flags);
                } else {
                    spin_unlock_irqrestore((((&raw mut (*(node)).state_lock)) as *mut spinlock), flags);
                }
            }
            sde_core_irq_unregister_callback(kms, irq_idx, hist_irq);
            break '__lbl_exit;
        }
        (*(hist_irq)).arg = ((crtc) as *mut core::ffi::c_void);
        (*(hist_irq)).func = Some(_sde_cp_hist_interrupt_cb);
        ret = sde_core_irq_register_callback(kms, irq_idx, hist_irq);
        if (ret) != 0 {
            __drm_err(((b"failed to register the callback ret %d\n\0".as_ptr()) as *const u8), ret);
            break '__lbl_exit;
        }
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(node)).state_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        if (((((*(node)).state) == ((((3 as i32)) as u32)))) || ((((*(node)).state) == ((0 as u32))))) {
            ret = sde_core_irq_enable(kms, (((&raw mut (irq_idx))) as *mut i32), (((1 as i32)) as u32));
            if (ret) != 0 {
                __drm_err(((b"enable irq %d error %d\n\0".as_ptr()) as *const u8), irq_idx, ret);
                sde_core_irq_unregister_callback(kms, irq_idx, hist_irq);
            } else {
                (*(node)).state = (((1 as i32)) as u32);
            }
        }
        spin_unlock_irqrestore((((&raw mut (*(node)).state_lock)) as *mut spinlock), flags);
    } // label: exit
    return ret;
    0 as i32
}

// source line 4096
unsafe extern "C" fn _sde_cp_crtc_free_ltm_buffer(mut sde_crtc: *mut sde_crtc, mut cfg: *mut core::ffi::c_void) {
    let mut i: u32 = (0 as u32);
    let mut buffer_count: u32 = (0 as u32);
    let mut irq_flags: u64 = 0 as u64;
    if (!(!(sde_crtc).is_null())) {
        __drm_err(((b"invalid parameters sde_crtc %pK\n\0".as_ptr()) as *const u8), sde_crtc);
        return;
    }
    {
        {
            (1 as i32);
            irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(sde_crtc)).ltm_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if (*(sde_crtc)).ltm_hist_en {
        spin_unlock_irqrestore((((&raw mut (*(sde_crtc)).ltm_lock)) as *mut spinlock), irq_flags);
        __drm_err(((b"cannot free LTM buffers when hist is enabled\n\0".as_ptr()) as *const u8));
        return;
    }
    if (!(((*(sde_crtc)).ltm_buffer_cnt) != 0)) {
        spin_unlock_irqrestore((((&raw mut (*(sde_crtc)).ltm_lock)) as *mut spinlock), irq_flags);
        return;
    }
    if (!((list_empty((((((&raw mut (*(sde_crtc)).ltm_buf_busy)) as *mut list_head)) as *const list_head))) != 0)) {
        spin_unlock_irqrestore((((&raw mut (*(sde_crtc)).ltm_lock)) as *mut spinlock), irq_flags);
        __drm_err(((b"ltm_buf_busy is not empty\n\0".as_ptr()) as *const u8));
        return;
    }
    buffer_count = (*(sde_crtc)).ltm_buffer_cnt;
    (*(sde_crtc)).ltm_buffer_cnt = (0 as u32);
    INIT_LIST_HEAD((((&raw mut (*(sde_crtc)).ltm_buf_free)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (*(sde_crtc)).ltm_buf_busy)) as *mut list_head));
    spin_unlock_irqrestore((((&raw mut (*(sde_crtc)).ltm_lock)) as *mut spinlock), irq_flags);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) < (buffer_count))) && (!((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize))).is_null()))) { break '__kf_loop_1; }
            msm_gem_put_vaddr((*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)))).gem);
            drm_framebuffer_put((*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)))).fb);
            msm_gem_put_iova((*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)))).gem, (*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)))).aspace);
            kfree((((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize))) as *const core::ffi::c_void));
            (*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_ltm_buffer);
        }
    }
}

// source line 4140
unsafe extern "C" fn _sde_cp_crtc_set_ltm_buffer(mut sde_crtc: *mut sde_crtc, mut cfg: *mut core::ffi::c_void) {
    let mut hw_cfg: *mut sde_hw_cp_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_cp_cfg);
    let mut buf_cfg: *mut drm_msm_ltm_buffers_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_ltm_buffers_ctrl);
    let mut fb: *mut drm_framebuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_framebuffer);
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut size: u32 = 0 as u32;
    let mut expected_size: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut num: u32 = 0 as u32;
    let mut iova_aligned: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut irq_flags: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit: {
        hw_cfg = ((cfg) as *mut sde_hw_cp_cfg);
        size = (0 as u32);
        expected_size = (0 as u32);
        i = (0 as u32);
        j = (0 as u32);
        num = (0 as u32);
        ret = (0 as i32);
        if (((!(!(sde_crtc).is_null()))) || ((!(!(cfg).is_null())))) {
            __drm_err(((b"invalid parameters sde_crtc %pK cfg %pK\n\0".as_ptr()) as *const u8), sde_crtc, cfg);
            return;
        }
        crtc = (((&raw mut (*(sde_crtc)).base)) as *mut drm_crtc);
        if (!(!(crtc).is_null())) {
            __drm_err(((b"invalid parameters drm_crtc %pK\n\0".as_ptr()) as *const u8), crtc);
            return;
        }
        buf_cfg = (((*(hw_cfg)).payload) as *mut drm_msm_ltm_buffers_ctrl);
        num = (*(buf_cfg)).num_of_buffers;
        if ((((num) == ((0 as u32)))) || (((num) > ((((5 as i32)) as u32))))) {
            __drm_err(((b"invalid buffer size %d\n\0".as_ptr()) as *const u8), num);
            return;
        }
        {
            {
                (1 as i32);
                irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(sde_crtc)).ltm_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        if ((*(sde_crtc)).ltm_buffer_cnt) != 0 {
            spin_unlock_irqrestore((((&raw mut (*(sde_crtc)).ltm_lock)) as *mut spinlock), irq_flags);
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%d ltm_buffers already allocated\n\0".as_ptr()) as *const u8), (*(sde_crtc)).ltm_buffer_cnt);
            return;
        }
        spin_unlock_irqrestore((((&raw mut (*(sde_crtc)).ltm_lock)) as *mut spinlock), irq_flags);
        expected_size = (((18119 as u64)) as u32);
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num))) { break '__kf_loop_1; }
                (*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)) = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((64u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((64u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_ltm_buffer);
                if IS_ERR_OR_NULL((((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize))) as *const core::ffi::c_void)) {
                    break '__lbl_exit;
                }
                (*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)))).drm_fb_id = (*((((&raw mut (*(buf_cfg)).fds)) as *mut u32)).wrapping_offset((i) as isize));
                fb = drm_framebuffer_lookup((*(crtc)).dev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_file), (*((((&raw mut (*(buf_cfg)).fds)) as *mut u32)).wrapping_offset((i) as isize)));
                if (!(!(fb).is_null())) {
                    __drm_err(((b"unknown framebuffer ID %d\n\0".as_ptr()) as *const u8), (*((((&raw mut (*(buf_cfg)).fds)) as *mut u32)).wrapping_offset((i) as isize)));
                    break '__lbl_exit;
                }
                (*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)))).fb = fb;
                (*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)))).gem = msm_framebuffer_bo(fb, (0 as i32));
                if (!(!((*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)))).gem).is_null())) {
                    __drm_err(((b"failed to get gem object\n\0".as_ptr()) as *const u8));
                    break '__lbl_exit;
                }
                size = (((((((*((*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)))).gem)).size).wrapping_add((4095 as u64)))) & ((!((4095 as u64)))))) as u32);
                if ((size) < (expected_size)) {
                    __drm_err(((b"Invalid buffer size\n\0".as_ptr()) as *const u8));
                    break '__lbl_exit;
                }
                (*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)))).aspace = msm_gem_smmu_address_space_get((*(crtc)).dev, (0 as u32));
                if ((__kforge_ptr_err((((*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)))).aspace) as *const core::ffi::c_void))) == (((((19 as i32)).wrapping_neg()) as i64))) {
                    (*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)))).aspace = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_address_space);
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"IOMMU not present, relying on VRAM\n\0".as_ptr()) as *const u8));
                } else {
                    if IS_ERR_OR_NULL((((*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)))).aspace) as *const core::ffi::c_void)) {
                        ret = ((__kforge_ptr_err((((*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)))).aspace) as *const core::ffi::c_void))) as i32);
                        (*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)))).aspace = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_address_space);
                        __drm_err(((b"failed to get aspace\n\0".as_ptr()) as *const u8));
                        break '__lbl_exit;
                    }
                }
                ret = msm_gem_get_iova((*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)))).gem, (*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)))).aspace, (((&raw mut (*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)))).iova)) as *mut u64));
                if (ret) != 0 {
                    __drm_err(((b"failed to get the iova ret %d\n\0".as_ptr()) as *const u8), ret);
                    break '__lbl_exit;
                }
                (*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)))).kva = msm_gem_get_vaddr((*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)))).gem);
                if IS_ERR_OR_NULL((((*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)))).kva) as *const core::ffi::c_void)) {
                    __drm_err(((b"failed to get kva\n\0".as_ptr()) as *const u8));
                    break '__lbl_exit;
                }
                iova_aligned = (((((((*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)))).iova).wrapping_add((((255 as i32)) as u64)))) & ((((4294967040 as u32)) as u64)))) as u32);
                (*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)))).offset = ((((((iova_aligned) as u64)).wrapping_sub((*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)))).iova))) as u32);
            }
        }
        {
            {
                (1 as i32);
                irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(sde_crtc)).ltm_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        {
            i = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num))) { break '__kf_loop_2; }
                list_add((((&raw mut (*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)))).node)) as *mut list_head), (((&raw mut (*(sde_crtc)).ltm_buf_free)) as *mut list_head));
            }
        }
        (*(sde_crtc)).ltm_buffer_cnt = num;
        spin_unlock_irqrestore((((&raw mut (*(sde_crtc)).ltm_lock)) as *mut spinlock), irq_flags);
        return;
    } // label: exit
    {
        j = (0 as u32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((j) < (i))) { break '__kf_loop_3; }
            if !((*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)))).aspace).is_null() {
                msm_gem_put_iova((*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)))).gem, (*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)))).aspace);
            }
            if !((*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)))).gem).is_null() {
                msm_gem_put_vaddr((*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)))).gem);
            }
            if !((*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)))).fb).is_null() {
                drm_framebuffer_put((*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)))).fb);
            }
            kfree((((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize))) as *const core::ffi::c_void));
            (*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_ltm_buffer);
        }
    }
}

// source line 4263
unsafe extern "C" fn _sde_cp_crtc_queue_ltm_buffer(mut sde_crtc: *mut sde_crtc, mut cfg: *mut core::ffi::c_void) {
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut buf: *mut drm_msm_ltm_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_ltm_buffer);
    let mut ltm_data: *mut drm_msm_ltm_stats_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_ltm_stats_data);
    let mut free_buf: *mut sde_ltm_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_ltm_buffer);
    let mut i: u32 = 0 as u32;
    let mut found: bool = ((0 as i32)) != 0;
    let mut already: bool = ((0 as i32)) != 0;
    let mut irq_flags: u64 = 0 as u64;
    let mut buffer: *mut sde_ltm_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_ltm_buffer);
    let mut n: *mut sde_ltm_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_ltm_buffer);
    let mut addr: u64 = (0 as u64);
    let mut submit_buf: bool = ((0 as i32)) != 0;
    let mut num_mixers: u32 = (0 as u32);
    let mut hw_dspp: *mut sde_hw_dspp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_dspp);
    if (((!(!(sde_crtc).is_null()))) || ((!(!(cfg).is_null())))) {
        __drm_err(((b"invalid parameters sde_crtc %pK cfg %pK\n\0".as_ptr()) as *const u8), sde_crtc, cfg);
        return;
    }
    buf = (((*(hw_cfg)).payload) as *mut drm_msm_ltm_buffer);
    if (!(!(buf).is_null())) {
        __drm_err(((b"invalid parameters payload %pK\n\0".as_ptr()) as *const u8), buf);
        return;
    }
    num_mixers = _sde_cp_get_num_dspp_mixers(sde_crtc);
    {
        {
            (1 as i32);
            irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(sde_crtc)).ltm_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if (!(((*(sde_crtc)).ltm_buffer_cnt) != 0)) {
        spin_unlock_irqrestore((((&raw mut (*(sde_crtc)).ltm_lock)) as *mut spinlock), irq_flags);
        __drm_err(((b"LTM buffers are not allocated\n\0".as_ptr()) as *const u8));
        return;
    }
    if (list_empty((((((&raw mut (*(sde_crtc)).ltm_buf_free)) as *mut list_head)) as *const list_head))) != 0 {
        submit_buf = ((1 as i32)) != 0;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((5 as i32)) as u32)))) { break '__kf_loop_1; }
            if ((!((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize))).is_null()) && ((((*(buf)).fd) == ((*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)))).drm_fb_id)))) {
                ltm_data = ((((((*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)))).kva) as *mut u8)).wrapping_offset(((*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)))).offset) as isize)) as *mut drm_msm_ltm_stats_data);
                (*(ltm_data)).status_flag = (0 as u32);
                {
                    { { let __v: *mut sde_ltm_buffer = { {
}
((((((((*((((&raw mut (*(sde_crtc)).ltm_buf_free)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_ltm_buffer) }; buffer = __v; __v }; { let __v: *mut sde_ltm_buffer = { {
}
(((((((((*(buffer)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_ltm_buffer) }; n = __v; __v } };
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut sde_ltm_buffer = n; buffer = __v; __v }; { let __v: *mut sde_ltm_buffer = { {
}
(((((((((*(n)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_ltm_buffer) }; n = __v; __v } }; }
                        if !((!((list_is_head((((((&raw mut (*(buffer)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(sde_crtc)).ltm_buf_free)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                        if (((*(buffer)).drm_fb_id) == ((*(buf)).fd)) {
                            already = ((1 as i32)) != 0;
                        }
                    }
                }
                if (!(already)) {
                    list_add_tail((((&raw mut (*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)))).node)) as *mut list_head), (((&raw mut (*(sde_crtc)).ltm_buf_free)) as *mut list_head));
                }
                found = ((1 as i32)) != 0;
            }
        }
    }
    if (((((submit_buf) as i32)) != 0) && ((((found) as i32)) != 0)) {
        free_buf = { {
}
((((((((*((((&raw mut (*(sde_crtc)).ltm_buf_free)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_ltm_buffer) };
        addr = (((*(free_buf)).iova).wrapping_add((((*(free_buf)).offset) as u64)));
        {
            i = (0 as u32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_mixers))) { break '__kf_loop_3; }
                hw_dspp = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_dspp;
                if (!(!(hw_dspp).is_null())) {
                    __drm_err(((b"invalid dspp for mixer %d\n\0".as_ptr()) as *const u8), i);
                    break '__kf_loop_3;
                }
                ((((*(hw_dspp)).ops).setup_ltm_hist_buffer).unwrap_unchecked())(hw_dspp, addr);
            }
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(sde_crtc)).ltm_lock)) as *mut spinlock), irq_flags);
    if (!(found)) {
        __drm_err(((b"failed to found a matching buffer fd %d\0".as_ptr()) as *const u8), (*(buf)).fd);
    }
}

// source line 4341
unsafe extern "C" fn _sde_cp_crtc_get_ltm_buffer(mut sde_crtc: *mut sde_crtc, mut addr: *mut u64) -> i32 {
    let mut buf: *mut sde_ltm_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_ltm_buffer);
    if (((!(!(sde_crtc).is_null()))) || ((!(!(addr).is_null())))) {
        __drm_err(((b"invalid parameters sde_crtc %pK cfg %pK\n\0".as_ptr()) as *const u8), sde_crtc, addr);
        return ((22 as i32)).wrapping_neg();
    }
    if (!((list_empty((((((&raw mut (*(sde_crtc)).ltm_buf_busy)) as *mut list_head)) as *const list_head))) != 0)) {
        buf = { {
}
((((((((*((((&raw mut (*(sde_crtc)).ltm_buf_busy)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_ltm_buffer) };
        (*(addr)) = (((*(buf)).iova).wrapping_add((((*(buf)).offset) as u64)));
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"ltm_buf_busy list already has a buffer\n\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    buf = { {
}
((((((((*((((&raw mut (*(sde_crtc)).ltm_buf_free)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_ltm_buffer) };
    (*(addr)) = (((*(buf)).iova).wrapping_add((((*(buf)).offset) as u64)));
    list_del_init((((&raw mut (*(buf)).node)) as *mut list_head));
    list_add_tail((((&raw mut (*(buf)).node)) as *mut list_head), (((&raw mut (*(sde_crtc)).ltm_buf_busy)) as *mut list_head));
    return (0 as i32);
}

// source line 4376
unsafe extern "C" fn _sde_cp_crtc_enable_ltm_hist(mut sde_crtc: *mut sde_crtc, mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg) {
    let mut ret: i32 = (0 as i32);
    let mut addr: u64 = (0 as u64);
    let mut irq_flags: u64 = 0 as u64;
    let mut hw_lm: *mut sde_hw_mixer = (((*(hw_cfg)).mixer_info) as *mut sde_hw_mixer);
    {
        {
            (1 as i32);
            irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(sde_crtc)).ltm_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if (!(((*(sde_crtc)).ltm_buffer_cnt) != 0)) {
        spin_unlock_irqrestore((((&raw mut (*(sde_crtc)).ltm_lock)) as *mut spinlock), irq_flags);
        __drm_err(((b"LTM buffers are not allocated\n\0".as_ptr()) as *const u8));
        return;
    }
    if (((!(((*(hw_lm)).cfg).right_mixer))) && (((((*(sde_crtc)).ltm_hist_en) as i32)) != 0)) {
        spin_unlock_irqrestore((((&raw mut (*(sde_crtc)).ltm_lock)) as *mut spinlock), irq_flags);
        return;
    }
    ret = _sde_cp_crtc_get_ltm_buffer(sde_crtc, (((&raw mut (addr))) as *mut u64));
    if (!((ret) != 0)) {
        if (!(((*(hw_lm)).cfg).right_mixer)) {
            (*(sde_crtc)).ltm_hist_en = ((1 as i32)) != 0;
        }
        ((((*(hw_dspp)).ops).setup_ltm_hist_ctrl).unwrap_unchecked())(hw_dspp, ((hw_cfg) as *mut core::ffi::c_void), ((1 as i32)) != 0, addr);
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_cp_crtc_enable_ltm_hist\0".as_ptr()) as *const u8), (4403 as i32), ((-1i128) as i32), (4369 as i32), (3235823343 as u32));
    }
    spin_unlock_irqrestore((((&raw mut (*(sde_crtc)).ltm_lock)) as *mut spinlock), irq_flags);
}

// source line 4409
unsafe extern "C" fn _sde_cp_crtc_disable_ltm_hist(mut sde_crtc: *mut sde_crtc, mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg) {
    let mut irq_flags: u64 = 0 as u64;
    let mut i: u32 = (0 as u32);
    let mut hist_off: u8 = (((1 as i32)) as u8);
    let mut event: drm_event = core::mem::zeroed::<drm_event>();
    {
        {
            (1 as i32);
            irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(sde_crtc)).ltm_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    (*(sde_crtc)).ltm_hist_en = ((0 as i32)) != 0;
    (*(sde_crtc)).ltm_merge_clear_pending = ((1 as i32)) != 0;
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_cp_crtc_disable_ltm_hist\0".as_ptr()) as *const u8), (4420 as i32), ((-1i128) as i32), (if !((((&raw mut (*(sde_crtc)).base)) as *mut drm_crtc)).is_null() { ((*((((&raw mut (*(sde_crtc)).base)) as *mut drm_crtc))).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(sde_crtc)).ltm_merge_clear_pending) as i32), (3235823343 as u32));
    INIT_LIST_HEAD((((&raw mut (*(sde_crtc)).ltm_buf_free)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (*(sde_crtc)).ltm_buf_busy)) as *mut list_head));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(sde_crtc)).ltm_buffer_cnt))) { break '__kf_loop_1; }
            list_add((((&raw mut (*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)))).node)) as *mut list_head), (((&raw mut (*(sde_crtc)).ltm_buf_free)) as *mut list_head));
        }
    }
    ((((*(hw_dspp)).ops).setup_ltm_hist_ctrl).unwrap_unchecked())(hw_dspp, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), ((0 as i32)) != 0, (0 as u64));
    spin_unlock_irqrestore((((&raw mut (*(sde_crtc)).ltm_lock)) as *mut spinlock), irq_flags);
    (event).r#type = (2147483658 as u32);
    (event).length = (((1u64)) as u32);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_cp_crtc_disable_ltm_hist\0".as_ptr()) as *const u8), (4431 as i32), ((-1i128) as i32), (4369 as i32), (3235823343 as u32));
    msm_mode_object_event_notify((((&raw mut ((*(sde_crtc)).base).base)) as *mut drm_mode_object), ((*(sde_crtc)).base).dev, (((&raw mut (event))) as *mut drm_event), (((&raw mut (hist_off))) as *mut u8));
}

// source line 4437
unsafe extern "C" fn _sde_cp_ltm_hist_interrupt_cb(mut arg: *mut core::ffi::c_void, mut irq_idx: i32) {
    let mut sde_crtc: *mut sde_crtc = ((arg) as *mut sde_crtc);
    let mut busy_buf: *mut sde_ltm_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_ltm_buffer);
    let mut free_buf: *mut sde_ltm_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_ltm_buffer);
    let mut hw_dspp: *mut sde_hw_dspp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_dspp);
    let mut ltm_data: *mut drm_msm_ltm_stats_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_ltm_stats_data);
    let mut num_mixers: u32 = (0 as u32);
    let mut i: u32 = (0 as u32);
    let mut status: u32 = (0 as u32);
    let mut ltm_hist_status: u32 = (0 as u32);
    let mut addr: u64 = (0 as u64);
    let mut idx: i32 = ((1 as i32)).wrapping_neg();
    let mut irq_flags: u64 = 0 as u64;
    let mut phase: sde_ltm_phase_info = core::mem::zeroed::<sde_ltm_phase_info>();
    let mut hw_cfg: sde_hw_cp_cfg = core::mem::zeroed::<sde_hw_cp_cfg>();
    let mut hw_lm: *mut sde_hw_mixer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_mixer);
    if (!(!(sde_crtc).is_null())) {
        __drm_err(((b"invalid sde_crtc %pK\n\0".as_ptr()) as *const u8), sde_crtc);
        return;
    }
    memset((((((&raw mut (phase))) as *mut sde_ltm_phase_info)) as *mut core::ffi::c_void), (0 as i32), (36u64));
    num_mixers = _sde_cp_get_num_dspp_mixers(sde_crtc);
    if (!((num_mixers) != 0)) {
        return;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_mixers))) { break '__kf_loop_1; }
            hw_dspp = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_dspp;
            if (!(!(hw_dspp).is_null())) {
                __drm_err(((b"invalid dspp for mixer %d\n\0".as_ptr()) as *const u8), i);
                return;
            }
            ((((*(hw_dspp)).ops).ltm_read_intr_status).unwrap_unchecked())(hw_dspp, (((&raw mut (status))) as *mut u32));
            if (((status) & ((((2 as i32)) as u32)))) != 0 {
                { let __old = ltm_hist_status; let __nv = (__old | ((((2 as i32)) as u32))); ltm_hist_status = __nv; __nv };
            }
            if (((status) & ((((4 as i32)) as u32)))) != 0 {
                { let __old = ltm_hist_status; let __nv = (__old | ((((4 as i32)) as u32))); ltm_hist_status = __nv; __nv };
            }
        }
    }
    {
        {
            (1 as i32);
            irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(sde_crtc)).ltm_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if (!(((*(sde_crtc)).ltm_buffer_cnt) != 0)) {
        spin_unlock_irqrestore((((&raw mut (*(sde_crtc)).ltm_lock)) as *mut spinlock), irq_flags);
        return;
    }
    if (!((*(sde_crtc)).ltm_hist_en)) {
        {
            i = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_mixers))) { break '__kf_loop_2; }
                hw_dspp = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_dspp;
                if (((!(!(hw_dspp).is_null()))) || (((i) >= ((((5 as i32)) as u32))))) {
                    continue '__kf_loop_2;
                }
                ((((*(hw_dspp)).ops).setup_ltm_hist_ctrl).unwrap_unchecked())(hw_dspp, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), ((0 as i32)) != 0, (0 as u64));
            }
        }
        (*(sde_crtc)).ltm_merge_clear_pending = ((1 as i32)) != 0;
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_cp_ltm_hist_interrupt_cb\0".as_ptr()) as *const u8), (4493 as i32), ((-1i128) as i32), (if !((((&raw mut (*(sde_crtc)).base)) as *mut drm_crtc)).is_null() { ((*((((&raw mut (*(sde_crtc)).base)) as *mut drm_crtc))).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(sde_crtc)).ltm_merge_clear_pending) as i32), (3235823343 as u32));
        spin_unlock_irqrestore((((&raw mut (*(sde_crtc)).ltm_lock)) as *mut spinlock), irq_flags);
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"LTM histogram is disabled\n\0".as_ptr()) as *const u8));
        return;
    }
    if (list_empty((((((&raw mut (*(sde_crtc)).ltm_buf_free)) as *mut list_head)) as *const list_head))) != 0 {
        spin_unlock_irqrestore((((&raw mut (*(sde_crtc)).ltm_lock)) as *mut spinlock), irq_flags);
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"no free buffer available\n\0".as_ptr()) as *const u8));
        return;
    }
    busy_buf = { {
}
((((((((*((((&raw mut (*(sde_crtc)).ltm_buf_busy)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_ltm_buffer) };
    free_buf = { {
}
((((((((*((((&raw mut (*(sde_crtc)).ltm_buf_free)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_ltm_buffer) };
    {
        i = (0 as u32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(sde_crtc)).ltm_buffer_cnt))) { break '__kf_loop_3; }
            if (((*(busy_buf)).drm_fb_id) == ((*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((i) as isize)))).drm_fb_id)) {
                idx = ((i) as i32);
            }
        }
    }
    if ((idx) < ((0 as i32))) {
        spin_unlock_irqrestore((((&raw mut (*(sde_crtc)).ltm_lock)) as *mut spinlock), irq_flags);
        __drm_err(((b"failed to found the buffer in the list fb_id %d\n\0".as_ptr()) as *const u8), (*(busy_buf)).drm_fb_id);
        return;
    }
    addr = (((*(free_buf)).iova).wrapping_add((((*(free_buf)).offset) as u64)));
    {
        i = (0 as u32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_mixers))) { break '__kf_loop_4; }
            hw_dspp = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_dspp;
            if (!(!(hw_dspp).is_null())) {
                spin_unlock_irqrestore((((&raw mut (*(sde_crtc)).ltm_lock)) as *mut spinlock), irq_flags);
                __drm_err(((b"invalid dspp for mixer %d\n\0".as_ptr()) as *const u8), i);
                return;
            }
            ((((*(hw_dspp)).ops).setup_ltm_hist_buffer).unwrap_unchecked())(hw_dspp, addr);
        }
    }
    list_del_init((((&raw mut (*(busy_buf)).node)) as *mut list_head));
    list_del_init((((&raw mut (*(free_buf)).node)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (*(sde_crtc)).ltm_buf_busy)) as *mut list_head));
    list_add_tail((((&raw mut (*(free_buf)).node)) as *mut list_head), (((&raw mut (*(sde_crtc)).ltm_buf_busy)) as *mut list_head));
    ltm_data = ((((((*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((idx) as isize)))).kva) as *mut u8)).wrapping_offset(((*((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((idx) as isize)))).offset) as isize)) as *mut drm_msm_ltm_stats_data);
    hw_dspp = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset(((0 as i32)) as isize))).hw_dspp;
    if (!(!(hw_dspp).is_null())) {
        spin_unlock_irqrestore((((&raw mut (*(sde_crtc)).ltm_lock)) as *mut spinlock), irq_flags);
        __drm_err(((b"invalid dspp for mixer %d\n\0".as_ptr()) as *const u8), i);
        return;
    }
    if (*(hw_dspp)).ltm_checksum_support {
        { let __lp = ((&raw mut (*(ltm_data)).feature_flag)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
        (*(ltm_data)).checksum = (*(ltm_data)).status_flag;
    } else {
        { let __lp = ((&raw mut (*(ltm_data)).feature_flag)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((1 as i32)))) as u32))); *__lp = __nv; __nv };
    }
    (*(ltm_data)).status_flag = ltm_hist_status;
    hw_lm = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset(((0 as i32)) as isize))).hw_lm;
    if (!(!(hw_lm).is_null())) {
        spin_unlock_irqrestore((((&raw mut (*(sde_crtc)).ltm_lock)) as *mut spinlock), irq_flags);
        __drm_err(((b"invalid layer mixer\n\0".as_ptr()) as *const u8));
        return;
    }
    (hw_cfg).num_of_mixers = num_mixers;
    (hw_cfg).displayh = ((num_mixers).wrapping_mul(((*(hw_lm)).cfg).out_width));
    (hw_cfg).displayv = ((*(hw_lm)).cfg).out_height;
    sde_ltm_get_phase_info((((&raw mut (hw_cfg))) as *mut sde_hw_cp_cfg), (((&raw mut (phase))) as *mut sde_ltm_phase_info));
    (*(ltm_data)).display_h = (hw_cfg).displayh;
    (*(ltm_data)).display_v = (hw_cfg).displayv;
    (*((((&raw mut (*(ltm_data)).init_h)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (phase).init_h)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
    (*((((&raw mut (*(ltm_data)).init_h)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut (phase).init_h)) as *mut u32)).wrapping_offset(((2 as i32)) as isize));
    (*((((&raw mut (*(ltm_data)).init_h)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (*((((&raw mut (phase).init_h)) as *mut u32)).wrapping_offset(((3 as i32)) as isize));
    (*((((&raw mut (*(ltm_data)).init_h)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = (*((((&raw mut (phase).init_h)) as *mut u32)).wrapping_offset(((4 as i32)) as isize));
    (*(ltm_data)).init_v = (phase).init_v;
    (*(ltm_data)).inc_v = (phase).inc_v;
    (*(ltm_data)).inc_h = (phase).inc_h;
    (*(ltm_data)).portrait_en = (((phase).portrait_en) as u32);
    (*(ltm_data)).merge_en = (((phase).merge_en) as u32);
    (*(ltm_data)).cfg_param_01 = ((*(sde_crtc)).ltm_cfg).cfg_param_01;
    (*(ltm_data)).cfg_param_02 = ((*(sde_crtc)).ltm_cfg).cfg_param_02;
    (*(ltm_data)).cfg_param_03 = ((*(sde_crtc)).ltm_cfg).cfg_param_03;
    (*(ltm_data)).cfg_param_04 = ((*(sde_crtc)).ltm_cfg).cfg_param_04;
    sde_crtc_event_queue((((&raw mut (*(sde_crtc)).base)) as *mut drm_crtc), Some(_sde_cp_notify_ltm_hist), (((*((((&raw mut (*(sde_crtc)).ltm_buffers)) as *mut *mut sde_ltm_buffer)).wrapping_offset((idx) as isize))) as *mut core::ffi::c_void), ((1 as i32)) != 0);
    spin_unlock_irqrestore((((&raw mut (*(sde_crtc)).ltm_lock)) as *mut spinlock), irq_flags);
}

// source line 4588
unsafe extern "C" fn _sde_cp_ltm_wb_pb_interrupt_cb(mut arg: *mut core::ffi::c_void, mut irq_idx: i32) {
    let mut sde_crtc: *mut sde_crtc = ((arg) as *mut sde_crtc);
    sde_crtc_event_queue((((&raw mut (*(sde_crtc)).base)) as *mut drm_crtc), Some(_sde_cp_notify_ltm_wb_pb), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), ((1 as i32)) != 0);
}

// source line 4596
unsafe extern "C" fn _sde_cp_notify_ltm_hist(mut crtc: *mut drm_crtc, mut arg: *mut core::ffi::c_void) {
    let mut event: drm_event = core::mem::zeroed::<drm_event>();
    let mut payload: drm_msm_ltm_buffer = core::mem::zeroed::<drm_msm_ltm_buffer>();
    let mut buf: *mut sde_ltm_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_ltm_buffer);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut irq_flags: u64 = 0 as u64;
    if (((!(!(crtc).is_null()))) || ((!(!(arg).is_null())))) {
        __drm_err(((b"invalid drm_crtc %pK or arg %pK\n\0".as_ptr()) as *const u8), crtc, arg);
        return;
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    if (!(!(sde_crtc).is_null())) {
        __drm_err(((b"invalid sde_crtc %pK\n\0".as_ptr()) as *const u8), sde_crtc);
        return;
    }
    mutex_lock((((&raw mut (*(sde_crtc)).ltm_buffer_lock)) as *mut mutex));
    {
        {
            (1 as i32);
            irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(sde_crtc)).ltm_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if (!(((*(sde_crtc)).ltm_buffer_cnt) != 0)) {
        spin_unlock_irqrestore((((&raw mut (*(sde_crtc)).ltm_lock)) as *mut spinlock), irq_flags);
        mutex_unlock((((&raw mut (*(sde_crtc)).ltm_buffer_lock)) as *mut mutex));
        return;
    }
    if (!((*(sde_crtc)).ltm_hist_en)) {
        spin_unlock_irqrestore((((&raw mut (*(sde_crtc)).ltm_lock)) as *mut spinlock), irq_flags);
        mutex_unlock((((&raw mut (*(sde_crtc)).ltm_buffer_lock)) as *mut mutex));
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"ltm histogram is disabled\n\0".as_ptr()) as *const u8));
        return;
    }
    buf = ((arg) as *mut sde_ltm_buffer);
    (payload).fd = (*(buf)).drm_fb_id;
    (payload).offset = (*(buf)).offset;
    (event).length = (((12u64)) as u32);
    (event).r#type = (2147483656 as u32);
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"notify with LTM hist event drm_fb_id %d\n\0".as_ptr()) as *const u8), (*(buf)).drm_fb_id);
    msm_mode_object_event_notify((((&raw mut (*(crtc)).base)) as *mut drm_mode_object), (*(crtc)).dev, (((&raw mut (event))) as *mut drm_event), (((((&raw mut (payload))) as *mut drm_msm_ltm_buffer)) as *mut u8));
    spin_unlock_irqrestore((((&raw mut (*(sde_crtc)).ltm_lock)) as *mut spinlock), irq_flags);
    mutex_unlock((((&raw mut (*(sde_crtc)).ltm_buffer_lock)) as *mut mutex));
}

// source line 4645
unsafe extern "C" fn _sde_cp_notify_ltm_wb_pb(mut crtc: *mut drm_crtc, mut arg: *mut core::ffi::c_void) {
    let mut event: drm_event = core::mem::zeroed::<drm_event>();
    let mut payload: drm_msm_ltm_buffer = core::mem::zeroed::<drm_msm_ltm_buffer>();
    if (!(!(crtc).is_null())) {
        __drm_err(((b"invalid drm_crtc %pK\n\0".as_ptr()) as *const u8), crtc);
        return;
    }
    (payload).fd = (0 as u32);
    (payload).offset = (0 as u32);
    (event).length = (((12u64)) as u32);
    (event).r#type = (2147483657 as u32);
    msm_mode_object_event_notify((((&raw mut (*(crtc)).base)) as *mut drm_mode_object), (*(crtc)).dev, (((&raw mut (event))) as *mut drm_event), (((((&raw mut (payload))) as *mut drm_msm_ltm_buffer)) as *mut u8));
}

// source line 4663
unsafe extern "C" fn _sde_cp_ltm_register_irq(mut kms: *mut sde_kms, mut sde_crtc: *mut sde_crtc, mut hw_dspp: *mut sde_hw_dspp, mut ltm_irq: *mut sde_irq_callback, mut irq: u32) -> i32 {
    let mut irq_idx: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    if ((irq) == ((((35 as i32)) as u32))) {
        (*(ltm_irq)).func = Some(_sde_cp_ltm_hist_interrupt_cb);
    } else {
        if ((irq) == ((((36 as i32)) as u32))) {
            (*(ltm_irq)).func = Some(_sde_cp_ltm_wb_pb_interrupt_cb);
        } else {
            __drm_err(((b"invalid irq type %d\n\0".as_ptr()) as *const u8), irq);
            return ((22 as i32)).wrapping_neg();
        }
    }
    irq_idx = sde_core_irq_idx_lookup(kms, irq, (*(hw_dspp)).idx);
    if ((irq_idx) < ((0 as i32))) {
        __drm_err(((b"failed to get the irq idx %d\n\0".as_ptr()) as *const u8), irq_idx);
        return irq_idx;
    }
    (*(ltm_irq)).arg = ((sde_crtc) as *mut core::ffi::c_void);
    ret = sde_core_irq_register_callback(kms, irq_idx, ltm_irq);
    if (ret) != 0 {
        __drm_err(((b"failed to register the callback ret %d\n\0".as_ptr()) as *const u8), ret);
        return ret;
    }
    ret = sde_core_irq_enable(kms, (((&raw mut (irq_idx))) as *mut i32), (((1 as i32)) as u32));
    if (ret) != 0 {
        __drm_err(((b"enable irq %d error %d\n\0".as_ptr()) as *const u8), irq_idx, ret);
        sde_core_irq_unregister_callback(kms, irq_idx, ltm_irq);
    }
    return ret;
}

// source line 4700
unsafe extern "C" fn _sde_cp_ltm_unregister_irq(mut kms: *mut sde_kms, mut sde_crtc: *mut sde_crtc, mut hw_dspp: *mut sde_hw_dspp, mut ltm_irq: *mut sde_irq_callback, mut irq: u32) -> i32 {
    let mut irq_idx: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    if (!(((((irq) == ((((35 as i32)) as u32)))) || (((irq) == ((((36 as i32)) as u32))))))) {
        __drm_err(((b"invalid irq type %d\n\0".as_ptr()) as *const u8), irq);
        return ((22 as i32)).wrapping_neg();
    }
    irq_idx = sde_core_irq_idx_lookup(kms, irq, (*(hw_dspp)).idx);
    if ((irq_idx) < ((0 as i32))) {
        __drm_err(((b"failed to get the irq idx %d\n\0".as_ptr()) as *const u8), irq_idx);
        return irq_idx;
    }
    ret = sde_core_irq_disable(kms, (((&raw mut (irq_idx))) as *mut i32), (((1 as i32)) as u32));
    if (ret) != 0 {
        __drm_err(((b"disable irq %d error %d\n\0".as_ptr()) as *const u8), irq_idx, ret);
    }
    sde_core_irq_unregister_callback(kms, irq_idx, ltm_irq);
    return ret;
}

// source line 4726
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cp_ltm_hist_interrupt(mut crtc: *mut drm_crtc, mut en: bool, mut ltm_irq: *mut sde_irq_callback) -> i32 {
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut hw_dspp: *mut sde_hw_dspp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_dspp);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut ret: i32 = (0 as i32);
    if (((!(!(crtc).is_null()))) || ((!(!(ltm_irq).is_null())))) {
        __drm_err(((b"invalid params: crtc %pK irq %pK\n\0".as_ptr()) as *const u8), crtc, ltm_irq);
        return ((22 as i32)).wrapping_neg();
    }
    kms = get_kms(crtc);
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    if (((!(!(kms).is_null()))) || ((!(!(sde_crtc).is_null())))) {
        __drm_err(((b"invalid params: kms %pK sde_crtc %pK\n\0".as_ptr()) as *const u8), kms, sde_crtc);
        return ((22 as i32)).wrapping_neg();
    }
    hw_dspp = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset(((0 as i32)) as isize))).hw_dspp;
    if (!(!(hw_dspp).is_null())) {
        __drm_err(((b"invalid dspp\n\0".as_ptr()) as *const u8));
        return ((19 as i32)).wrapping_neg();
    }
    if en {
        ret = _sde_cp_ltm_register_irq(kms, sde_crtc, hw_dspp, ltm_irq, (((35 as i32)) as u32));
        if (ret) != 0 {
            __drm_err(((b"failed to register stats_done irq\n\0".as_ptr()) as *const u8));
        }
    } else {
        ret = _sde_cp_ltm_unregister_irq(kms, sde_crtc, hw_dspp, ltm_irq, (((35 as i32)) as u32));
        if (ret) != 0 {
            __drm_err(((b"failed to unregister stats_done irq\n\0".as_ptr()) as *const u8));
        }
    }
    return ret;
}

// source line 4768
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cp_ltm_wb_pb_interrupt(mut crtc: *mut drm_crtc, mut en: bool, mut ltm_irq: *mut sde_irq_callback) -> i32 {
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut hw_dspp: *mut sde_hw_dspp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_dspp);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut ret: i32 = (0 as i32);
    if (((!(!(crtc).is_null()))) || ((!(!(ltm_irq).is_null())))) {
        __drm_err(((b"invalid params: crtc %pK irq %pK\n\0".as_ptr()) as *const u8), crtc, ltm_irq);
        return ((22 as i32)).wrapping_neg();
    }
    kms = get_kms(crtc);
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    if (((!(!(kms).is_null()))) || ((!(!(sde_crtc).is_null())))) {
        __drm_err(((b"invalid params: kms %pK sde_crtc %pK\n\0".as_ptr()) as *const u8), kms, sde_crtc);
        return ((22 as i32)).wrapping_neg();
    }
    hw_dspp = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset(((0 as i32)) as isize))).hw_dspp;
    if (!(!(hw_dspp).is_null())) {
        __drm_err(((b"invalid dspp\n\0".as_ptr()) as *const u8));
        return ((19 as i32)).wrapping_neg();
    }
    if en {
        ret = _sde_cp_ltm_register_irq(kms, sde_crtc, hw_dspp, ltm_irq, (((36 as i32)) as u32));
        if (ret) != 0 {
            __drm_err(((b"failed to register WB_PB irq\n\0".as_ptr()) as *const u8));
        }
    } else {
        ret = _sde_cp_ltm_unregister_irq(kms, sde_crtc, hw_dspp, ltm_irq, (((36 as i32)) as u32));
        if (ret) != 0 {
            __drm_err(((b"failed to unregister WB_PB irq\n\0".as_ptr()) as *const u8));
        }
    }
    return ret;
}

// source line 4810
unsafe extern "C" fn _sde_cp_crtc_update_ltm_roi(mut sde_crtc: *mut sde_crtc, mut hw_cfg: *mut sde_hw_cp_cfg) {
    let mut cfg_param: *mut drm_msm_ltm_cfg_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_ltm_cfg_param);
    if (!(!((*(hw_cfg)).payload).is_null())) {
        memset((((((&raw mut (*(sde_crtc)).ltm_cfg)) as *mut drm_msm_ltm_cfg_param)) as *mut core::ffi::c_void), (0 as i32), (24u64));
        return;
    }
    if (((((*(hw_cfg)).len) as u64)) != ((24u64))) {
        __drm_err(((b"invalid size of payload len %d exp %zd\n\0".as_ptr()) as *const u8), (*(hw_cfg)).len, (24u64));
        return;
    }
    cfg_param = (((*(hw_cfg)).payload) as *mut drm_msm_ltm_cfg_param);
    if (((((*(cfg_param)).cfg_param_01).wrapping_add((*(cfg_param)).cfg_param_03))) > ((*(hw_cfg)).displayh)) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"invalid input = [%u,%u], displayh = %u\n\0".as_ptr()) as *const u8), (*(cfg_param)).cfg_param_01, (*(cfg_param)).cfg_param_03, (*(hw_cfg)).displayh);
        (*(cfg_param)).cfg_param_03 = (((65535 as i32)) as u32);
    }
    if (((((*(cfg_param)).cfg_param_02).wrapping_add((*(cfg_param)).cfg_param_04))) > ((*(hw_cfg)).displayv)) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"invalid input = [%u,%u], displayv = %u\n\0".as_ptr()) as *const u8), (*(cfg_param)).cfg_param_02, (*(cfg_param)).cfg_param_04, (*(hw_cfg)).displayv);
        (*(cfg_param)).cfg_param_04 = (((65535 as i32)) as u32);
    }
    (*(sde_crtc)).ltm_cfg = (*(cfg_param));
}

// source line 4852
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cp_ltm_off_event_handler(mut crtc_drm: *mut drm_crtc, mut en: bool, mut hist_irq: *mut sde_irq_callback) -> i32 {
    return (0 as i32);
}

// source line 4858
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cp_crtc_res_change(mut crtc_drm: *mut drm_crtc) {
    let mut prop_node: *mut sde_cp_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cp_node);
    let mut n: *mut sde_cp_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cp_node);
    let mut crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    if (!(!(crtc_drm).is_null())) {
        __drm_err(((b"invalid crtc handle\0".as_ptr()) as *const u8));
        return;
    }
    crtc = { {
}
(((((((crtc_drm) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    mutex_lock((((&raw mut (*(crtc)).crtc_cp_lock)) as *mut mutex));
    {
        { { let __v: *mut sde_cp_node = { {
}
((((((((*((((&raw mut (*(crtc)).cp_active_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cp_node) }; prop_node = __v; __v }; { let __v: *mut sde_cp_node = { {
}
(((((((((*(prop_node)).cp_active_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cp_node) }; n = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut sde_cp_node = n; prop_node = __v; __v }; { let __v: *mut sde_cp_node = { {
}
(((((((((*(n)).cp_active_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cp_node) }; n = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(prop_node)).cp_active_list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(crtc)).cp_active_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((((*(prop_node)).feature) == ((((24 as i32)) as u32)))) || ((((*(prop_node)).feature) == ((((32 as i32)) as u32)))))) || ((((*(prop_node)).feature) == ((((34 as i32)) as u32))))) {
                list_del_init((((&raw mut (*(prop_node)).cp_active_list)) as *mut list_head));
                list_add_tail((((&raw mut (*(prop_node)).cp_dirty_list)) as *mut list_head), (((&raw mut (*(crtc)).cp_dirty_list)) as *mut list_head));
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_cp_crtc_res_change\0".as_ptr()) as *const u8), (4878 as i32), ((-1i128) as i32), (*(prop_node)).feature, (3235823343 as u32));
            }
        }
    }
    mutex_unlock((((&raw mut (*(crtc)).crtc_cp_lock)) as *mut mutex));
}

// source line 4884
unsafe extern "C" fn _sde_cp_check_aiqe_properties(mut crtc: *mut drm_crtc, mut prop_node: *mut sde_cp_node) {
    let mut prop_val: u64 = (0 as u64);
    let mut sde_crtc: *mut sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    let mut feature: u32 = (((6 as i32)) as u32);
    let mut data: *mut drm_msm_ssrc_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_ssrc_config);
    let mut blob: *mut drm_property_blob = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_property_blob);
    prop_val = (*(prop_node)).prop_val;
    match (((*(prop_node)).feature) as i128) {
        41 => '__kf_sw_1: {
            feature = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        42 => '__kf_sw_1: {
            feature = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        43 => '__kf_sw_1: {
            if (prop_val) != 0 {
                (*(sde_crtc)).mdnie_ipc_disabled = ((1 as i32)) != 0;
            } else {
                (*(sde_crtc)).mdnie_ipc_disabled = ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        46 => '__kf_sw_1: {
            feature = (((5 as i32)) as u32);
            break '__kf_sw_1;
        },
        48 => '__kf_sw_1: {
            feature = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        44 => '__kf_sw_1: {
            feature = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            feature = (((6 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    if ((feature) == ((((6 as i32)) as u32))) {
        return;
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_cp_check_aiqe_properties\0".as_ptr()) as *const u8), (4924 as i32), ((-1i128) as i32), (*(prop_node)).feature, (((*(sde_crtc)).mdnie_ipc_disabled) as i32), (3235823343 as u32));
    if ((feature) == ((((2 as i32)) as u32))) {
        if (prop_val) != 0 {
            let mut art: *mut drm_msm_mdnie_art = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_mdnie_art);
            blob = (((*(prop_node)).blob_ptr) as *mut drm_property_blob);
            if !(blob).is_null() {
                art = (((*(blob)).data) as *mut drm_msm_mdnie_art);
                if (((((*(sde_crtc)).mdnie_ipc_disabled) as i32)) == ((0 as i32))) {
                    (*(art)).param = (0 as u32);
                    (*(sde_crtc)).mdnie_art_frame_count = (((1 as i32)) as u32);
                    return;
                }
                aiqe_register_client(feature, (((&raw mut (*(sde_crtc)).aiqe_top_level)) as *mut sde_aiqe_top_level));
                get_mdnie_art_frame_count((((&raw mut (*(sde_crtc)).mdnie_art_frame_count)) as *mut u32), (*(art)).param);
            }
        } else {
            aiqe_deregister_client(feature, (((&raw mut (*(sde_crtc)).aiqe_top_level)) as *mut sde_aiqe_top_level));
        }
    } else {
        if ((feature) == ((((4 as i32)) as u32))) {
            data = (((*(prop_node)).blob_ptr) as *mut drm_msm_ssrc_config);
            if ((((!(data).is_null()) && ((((((*(prop_node)).prop_blob_sz) as u64)) == ((68u64)))))) && (((((((*((((&raw mut (*(data)).config)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u64)) & ((1 as u64)))) != 0)) {
                aiqe_register_client(feature, (((&raw mut (*(sde_crtc)).aiqe_top_level)) as *mut sde_aiqe_top_level));
            } else {
                aiqe_deregister_client(feature, (((&raw mut (*(sde_crtc)).aiqe_top_level)) as *mut sde_aiqe_top_level));
            }
        } else {
            if (prop_val) != 0 {
                aiqe_register_client(feature, (((&raw mut (*(sde_crtc)).aiqe_top_level)) as *mut sde_aiqe_top_level));
            } else {
                aiqe_deregister_client(feature, (((&raw mut (*(sde_crtc)).aiqe_top_level)) as *mut sde_aiqe_top_level));
            }
        }
    }
}

// source line 4962
unsafe extern "C" fn _sde_cp_feature_in_dirtylist(mut feature: u32, mut list: *mut list_head) -> bool {
    let mut node: *mut sde_cp_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cp_node);
    {
        node = { {
}
((((((((*(list)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cp_node) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sde_cp_node = { {
}
(((((((((*(node)).cp_dirty_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cp_node) }; node = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(node)).cp_dirty_list)) as *mut list_head)) as *const list_head), ((list) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((feature) == ((*(node)).feature)) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 4975
unsafe extern "C" fn _sde_cp_feature_in_activelist(mut feature: u32, mut list: *mut list_head) -> bool {
    let mut node: *mut sde_cp_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cp_node);
    {
        node = { {
}
((((((((*(list)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cp_node) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sde_cp_node = { {
}
(((((((((*(node)).cp_active_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cp_node) }; node = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(node)).cp_active_list)) as *mut list_head)) as *const list_head), ((list) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((feature) == ((*(node)).feature)) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 4988
unsafe extern "C" fn _sde_cp_feature_getnode_activelist(mut feature: u32, mut list: *mut list_head) -> *mut sde_cp_node {
    let mut node: *mut sde_cp_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cp_node);
    {
        node = { {
}
((((((((*(list)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cp_node) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sde_cp_node = { {
}
(((((((((*(node)).cp_active_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cp_node) }; node = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(node)).cp_active_list)) as *mut list_head)) as *const list_head), ((list) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((feature) == ((*(node)).feature)) {
                return node;
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cp_node);
}

// source line 5001
unsafe extern "C" fn _sde_cp_feature_getnode_featurelist(mut feature: u32, mut list: *mut list_head) -> *mut sde_cp_node {
    let mut node: *mut sde_cp_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cp_node);
    {
        node = { {
}
((((((((*(list)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cp_node) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sde_cp_node = { {
}
(((((((((*(node)).cp_feature_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cp_node) }; node = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(node)).cp_feature_list)) as *mut list_head)) as *const list_head), ((list) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((feature) == ((*(node)).feature)) {
                return node;
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cp_node);
}

// source line 5013
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cp_crtc_vm_primary_handoff(mut crtc: *mut drm_crtc) {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut prop_node: *mut sde_cp_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cp_node);
    if (!(!(crtc).is_null())) {
        __drm_err(((b"crtc %pK\n\0".as_ptr()) as *const u8), crtc);
        return;
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    if (!(!(sde_crtc).is_null())) {
        __drm_err(((b"sde_crtc %pK\n\0".as_ptr()) as *const u8), sde_crtc);
        return;
    }
    mutex_lock((((&raw mut (*(sde_crtc)).crtc_cp_lock)) as *mut mutex));
    {
        prop_node = { {
}
((((((((*((((&raw mut (*(sde_crtc)).cp_feature_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cp_node) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sde_cp_node = { {
}
(((((((((*(prop_node)).cp_feature_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cp_node) }; prop_node = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(prop_node)).cp_feature_list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(sde_crtc)).cp_feature_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!((*((((&raw mut (feature_handoff_mask))) as *mut bool)).wrapping_offset(((*(prop_node)).feature) as isize)))) {
                continue '__kf_loop_1;
            }
            if _sde_cp_feature_in_dirtylist((*(prop_node)).feature, (((&raw mut (*(sde_crtc)).cp_dirty_list)) as *mut list_head)) {
                continue '__kf_loop_1;
            }
            if _sde_cp_feature_in_activelist((*(prop_node)).feature, (((&raw mut (*(sde_crtc)).cp_active_list)) as *mut list_head)) {
                _sde_cp_update_list(prop_node, sde_crtc, ((1 as i32)) != 0);
                list_del_init((((&raw mut (*(prop_node)).cp_active_list)) as *mut list_head));
                continue '__kf_loop_1;
            }
            _sde_cp_update_list(prop_node, sde_crtc, ((1 as i32)) != 0);
        }
    }
    mutex_unlock((((&raw mut (*(sde_crtc)).crtc_cp_lock)) as *mut mutex));
}

// source line 5052
unsafe extern "C" fn _dspp_idx_caps_update(mut crtc: *mut sde_crtc, mut info: *mut sde_kms_info) {
    let mut catalog: *mut sde_mdss_cfg = (*(get_kms((((&raw mut (*(crtc)).base)) as *mut drm_crtc)))).catalog;
    let mut i: u32 = 0 as u32;
    let mut num_mixers: u32 = (*(crtc)).num_mixers;
    let mut blk_name: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    if (((!(((*(catalog)).dspp_count) != 0))) || (((num_mixers) > ((*(catalog)).dspp_count)))) {
        return;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_mixers))) { break '__kf_loop_1; }
            let mut dspp: *mut sde_hw_dspp = ((*((((&raw mut (*(crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_dspp;
            if (!(!(dspp).is_null())) {
                continue '__kf_loop_1;
            }
            snprintf((((&raw mut (blk_name))) as *mut u8), (256u64), ((b"dspp%u\0".as_ptr()) as *const u8), (((*(dspp)).idx).wrapping_sub((((1 as i32)) as u32))));
            sde_kms_info_add_keyint(info, (((((&raw mut (blk_name))) as *mut u8)) as *const u8), (((1 as i32)) as i64));
        }
    }
}

// source line 5073
unsafe extern "C" fn _rc_caps_update(mut crtc: *mut sde_crtc, mut info: *mut sde_kms_info) {
    let mut catalog: *mut sde_mdss_cfg = (*(get_kms((((&raw mut (*(crtc)).base)) as *mut drm_crtc)))).catalog;
    let mut i: u32 = 0 as u32;
    let mut num_mixers: u32 = (*(crtc)).num_mixers;
    let mut blk_name: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    if (((!(((*(catalog)).rc_count) != 0))) || (((num_mixers) > ((*(catalog)).rc_count)))) {
        return;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_mixers))) { break '__kf_loop_1; }
            if !(((*((((&raw mut (*(crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_dspp).is_null() {
                let mut dspp: *mut sde_hw_dspp = ((*((((&raw mut (*(crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_dspp;
                if (((!(!(dspp).is_null()))) || ((((((*(dspp)).idx).wrapping_sub((((1 as i32)) as u32)))) >= ((*(catalog)).rc_count)))) {
                    continue '__kf_loop_1;
                }
                snprintf((((&raw mut (blk_name))) as *mut u8), (256u64), ((b"rc%u\0".as_ptr()) as *const u8), (((*(dspp)).idx).wrapping_sub((((1 as i32)) as u32))));
                sde_kms_info_add_keyint(info, (((((&raw mut (blk_name))) as *mut u8)) as *const u8), (((1 as i32)) as i64));
            }
        }
    }
}

// source line 5095
unsafe extern "C" fn _demura_caps_update(mut crtc: *mut sde_crtc, mut info: *mut sde_kms_info) {
    let mut catalog: *mut sde_mdss_cfg = (*(get_kms((((&raw mut (*(crtc)).base)) as *mut drm_crtc)))).catalog;
    let mut i: u32 = 0 as u32;
    let mut num_mixers: u32 = (*(crtc)).num_mixers;
    let mut blk_name: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    if (((!(((*(catalog)).demura_count) != 0))) || (((num_mixers) > ((*(catalog)).demura_count)))) {
        return;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_mixers))) { break '__kf_loop_1; }
            if !(((*((((&raw mut (*(crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_dspp).is_null() {
                let mut dspp: *mut sde_hw_dspp = ((*((((&raw mut (*(crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_dspp;
                if (((!(!(dspp).is_null()))) || ((((((*(dspp)).idx).wrapping_sub((((1 as i32)) as u32)))) >= ((*(catalog)).demura_count)))) {
                    continue '__kf_loop_1;
                }
                snprintf((((&raw mut (blk_name))) as *mut u8), (256u64), ((b"demura%u\0".as_ptr()) as *const u8), (((*(dspp)).idx).wrapping_sub((((1 as i32)) as u32))));
                sde_kms_info_add_keyint(info, (((((&raw mut (blk_name))) as *mut u8)) as *const u8), (((1 as i32)) as i64));
            }
        }
    }
}

// source line 5118
unsafe extern "C" fn _spr_caps_update(mut crtc: *mut sde_crtc, mut info: *mut sde_kms_info) {
    let mut catalog: *mut sde_mdss_cfg = (*(get_kms((((&raw mut (*(crtc)).base)) as *mut drm_crtc)))).catalog;
    let mut i: u32 = 0 as u32;
    let mut num_mixers: u32 = (*(crtc)).num_mixers;
    let mut blk_name: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    if (((!(((*(catalog)).spr_count) != 0))) || (((num_mixers) > ((*(catalog)).spr_count)))) {
        return;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_mixers))) { break '__kf_loop_1; }
            if !(((*((((&raw mut (*(crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_dspp).is_null() {
                let mut dspp: *mut sde_hw_dspp = ((*((((&raw mut (*(crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_dspp;
                if (((!(!(dspp).is_null()))) || ((((((*(dspp)).idx).wrapping_sub((((1 as i32)) as u32)))) >= ((*(catalog)).spr_count)))) {
                    continue '__kf_loop_1;
                }
                snprintf((((&raw mut (blk_name))) as *mut u8), (256u64), ((b"spr%u\0".as_ptr()) as *const u8), (((*(dspp)).idx).wrapping_sub((((1 as i32)) as u32))));
                sde_kms_info_add_keyint(info, (((((&raw mut (blk_name))) as *mut u8)) as *const u8), (((1 as i32)) as i64));
            }
        }
    }
}

// source line 5140
unsafe extern "C" fn _ltm_caps_update(mut crtc: *mut sde_crtc, mut info: *mut sde_kms_info) {
    let mut catalog: *mut sde_mdss_cfg = (*(get_kms((((&raw mut (*(crtc)).base)) as *mut drm_crtc)))).catalog;
    let mut i: u32 = 0 as u32;
    let mut num_mixers: u32 = (*(crtc)).num_mixers;
    let mut blk_name: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    if (((!(((*(catalog)).ltm_count) != 0))) || (((num_mixers) > ((*(catalog)).ltm_count)))) {
        return;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_mixers))) { break '__kf_loop_1; }
            if !(((*((((&raw mut (*(crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_dspp).is_null() {
                let mut dspp: *mut sde_hw_dspp = ((*((((&raw mut (*(crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_dspp;
                if (((!(!(dspp).is_null()))) || ((((((*(dspp)).idx).wrapping_sub((((1 as i32)) as u32)))) >= ((*(catalog)).ltm_count)))) {
                    continue '__kf_loop_1;
                }
                snprintf((((&raw mut (blk_name))) as *mut u8), (256u64), ((b"ltm%u\0".as_ptr()) as *const u8), (((*(dspp)).idx).wrapping_sub((((1 as i32)) as u32))));
                sde_kms_info_add_keyint(info, (((((&raw mut (blk_name))) as *mut u8)) as *const u8), (((1 as i32)) as i64));
            }
        }
    }
}

// source line 5162
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cp_crtc_enable(mut drm_crtc: *mut drm_crtc) {
    let mut crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut info: *mut sde_kms_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms_info);
    let mut i: u32 = 0 as u32;
    let mut num_mixers: u32 = 0 as u32;
    if (!(!(drm_crtc).is_null())) {
        __drm_err(((b"invalid crtc handle\0".as_ptr()) as *const u8));
        return;
    }
    crtc = { {
}
(((((((drm_crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    num_mixers = _sde_cp_get_num_dspp_mixers(crtc);
    if (!((num_mixers) != 0)) {
        return;
    }
    mutex_lock((((&raw mut (*(crtc)).crtc_cp_lock)) as *mut mutex));
    info = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vzalloc_noprof((16396u64));
    {
    }
} else {
    _res = vzalloc_noprof((16396u64));
}
_res } }) as *mut sde_kms_info);
    if !(info).is_null() {
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ((6 as u64)))) { break '__kf_loop_1; }
                (((*((((&raw mut (dspp_cap_update_func))) as *mut Option<unsafe extern "C" fn(*mut sde_crtc, *mut sde_kms_info)>)).wrapping_offset((i) as isize))).unwrap_unchecked())(crtc, info);
            }
        }
        msm_property_set_blob((((&raw mut (*(crtc)).property_info)) as *mut msm_property_info), (((&raw mut (*(crtc)).dspp_blob_info)) as *mut *mut drm_property_blob), (((((&raw mut (*(info)).data)) as *mut u8)) as *mut core::ffi::c_void), (((if !(info).is_null() { (((*(info)).len).wrapping_add((((1 as i32)) as u32))) } else { (0 as u32) })) as u64), (((4 as i32)) as u32));
    }
    vfree(((info) as *const core::ffi::c_void));
    mutex_unlock((((&raw mut (*(crtc)).crtc_cp_lock)) as *mut mutex));
}

// source line 5190
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cp_crtc_disable(mut drm_crtc: *mut drm_crtc) {
    let mut info: *mut sde_kms_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms_info);
    let mut crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    if (!(!(drm_crtc).is_null())) {
        __drm_err(((b"invalid crtc handle\0".as_ptr()) as *const u8));
        return;
    }
    crtc = { {
}
(((((((drm_crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    mutex_lock((((&raw mut (*(crtc)).crtc_cp_lock)) as *mut mutex));
    info = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vzalloc_noprof((16396u64));
    {
    }
} else {
    _res = vzalloc_noprof((16396u64));
}
_res } }) as *mut sde_kms_info);
    if !(info).is_null() {
        msm_property_set_blob((((&raw mut (*(crtc)).property_info)) as *mut msm_property_info), (((&raw mut (*(crtc)).dspp_blob_info)) as *mut *mut drm_property_blob), (((((&raw mut (*(info)).data)) as *mut u8)) as *mut core::ffi::c_void), (((if !(info).is_null() { (((*(info)).len).wrapping_add((((1 as i32)) as u32))) } else { (0 as u32) })) as u64), (((4 as i32)) as u32));
    }
    memset((((((&raw mut (*(crtc)).skip_blend_planes)) as *mut sde_cp_skip_blend_plane)) as *mut core::ffi::c_void), (0 as i32), (32u64));
    mutex_unlock((((&raw mut (*(crtc)).crtc_cp_lock)) as *mut mutex));
    vfree(((info) as *const core::ffi::c_void));
}

// source line 5212
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cp_clear_state_info(mut state: *mut drm_crtc_state) {
    let mut crtc_state: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut i: i32 = 0 as i32;
    if (!(!(state).is_null())) {
        return;
    }
    crtc_state = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    if (!(!(crtc_state).is_null())) {
        __drm_err(((b"invalid sde_crtc_state %pK\n\0".as_ptr()) as *const u8), crtc_state);
        return;
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_cp_clear_state_info\0".as_ptr()) as *const u8), (5224 as i32), ((-1i128) as i32), (4369 as i32), (3235823343 as u32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((51 as u64)))) { break '__kf_loop_1; }
            kfree(((((((*((((&raw mut (*(crtc_state)).cp_range_payload)) as *mut sde_cp_crtc_range_prop_payload)).wrapping_offset((i) as isize))).addr) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
            ((*((((&raw mut (*(crtc_state)).cp_range_payload)) as *mut sde_cp_crtc_range_prop_payload)).wrapping_offset((i) as isize))).addr = (0 as u64);
            ((*((((&raw mut (*(crtc_state)).cp_range_payload)) as *mut sde_cp_crtc_range_prop_payload)).wrapping_offset((i) as isize))).len = (0 as u32);
        }
    }
}

// source line 5232
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cp_duplicate_state_info(mut drm_old_state: *mut drm_crtc_state, mut drm_state: *mut drm_crtc_state) {
    let mut old_state: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut curr_state: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    if (((!(!(drm_old_state).is_null()))) || ((!(!(drm_state).is_null())))) {
        return;
    }
    old_state = { {
}
(((((((drm_old_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    curr_state = { {
}
(((((((drm_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    if (((!(!(old_state).is_null()))) || ((!(!(curr_state).is_null())))) {
        return;
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_cp_duplicate_state_info\0".as_ptr()) as *const u8), (5245 as i32), ((-1i128) as i32), curr_state, old_state, (3235823343 as u32));
    memset((((((&raw mut (*(curr_state)).cp_dirty_list)) as *mut u32)) as *mut core::ffi::c_void), (0 as i32), (204u64));
    memset((((((&raw mut (*(curr_state)).cp_prop_values)) as *mut sde_cp_crtc_property_state)) as *mut core::ffi::c_void), (0 as i32), (1224u64));
    memset((((((&raw mut (*(curr_state)).cp_range_payload)) as *mut sde_cp_crtc_range_prop_payload)) as *mut core::ffi::c_void), (0 as i32), (816u64));
    (*(curr_state)).cp_prop_cnt = (0 as u32);
}

// source line 5252
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cp_set_skip_blend_plane_info(mut drm_crtc: *mut drm_crtc, mut skip_blend: *mut sde_cp_crtc_skip_blend_plane) {
    let mut crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut plane_valid: bool = false;
    let mut skip_plane: *mut sde_cp_skip_blend_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cp_skip_blend_plane);
    if (((!(!(drm_crtc).is_null()))) || ((!(!(skip_blend).is_null())))) {
        __drm_err(((b"invalid crtc handle drm_crtc %pK skip_blend %pK\n\0".as_ptr()) as *const u8), drm_crtc, skip_blend);
        return;
    }
    crtc = { {
}
(((((((drm_crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    mutex_lock((((&raw mut (*(crtc)).crtc_cp_lock)) as *mut mutex));
    plane_valid = (*(skip_blend)).valid_plane;
    skip_plane = (if (!((*(skip_blend)).is_virtual)) { (((((((&raw mut (*(crtc)).skip_blend_planes)) as *mut sde_cp_skip_blend_plane)).wrapping_offset(((0 as i32)) as isize))) as *mut sde_cp_skip_blend_plane) } else { (((((((&raw mut (*(crtc)).skip_blend_planes)) as *mut sde_cp_skip_blend_plane)).wrapping_offset(((1 as i32)) as isize))) as *mut sde_cp_skip_blend_plane) });
    (*(skip_plane)).valid = plane_valid;
    (*(skip_plane)).plane = (if (((plane_valid) as i32)) != 0 { (*(skip_blend)).plane } else { (0 as u32) });
    (*(skip_plane)).plane_w = (if (((plane_valid) as i32)) != 0 { (*(skip_blend)).width } else { (0 as u32) });
    (*(skip_plane)).plane_h = (if (((plane_valid) as i32)) != 0 { (*(skip_blend)).height } else { (0 as u32) });
    mutex_unlock((((&raw mut (*(crtc)).crtc_cp_lock)) as *mut mutex));
}

// source line 5279
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _sde_cp_mark_active_dirty_internal(mut crtc: *mut sde_crtc) {
    let mut prop_node: *mut sde_cp_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cp_node);
    let mut i: u32 = 0 as u32;
    let mut features: [u32; 3] = { let mut __init: [u32; 3] = core::mem::zeroed();
__init[0] = (((37 as i32)) as u32);
__init[1] = (((26 as i32)) as u32);
__init[2] = (((48 as i32)) as u32);
__init };
    mutex_lock((((&raw mut (*(crtc)).crtc_cp_lock)) as *mut mutex));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((3 as u64)))) { break '__kf_loop_1; }
            if _sde_cp_feature_in_dirtylist((*((((&raw mut (features))) as *mut u32)).wrapping_offset((i) as isize)), (((&raw mut (*(crtc)).cp_dirty_list)) as *mut list_head)) {
                continue '__kf_loop_1;
            }
            prop_node = _sde_cp_feature_getnode_activelist((*((((&raw mut (features))) as *mut u32)).wrapping_offset((i) as isize)), (((&raw mut (*(crtc)).cp_active_list)) as *mut list_head));
            if !(prop_node).is_null() {
                _sde_cp_update_list(prop_node, crtc, ((1 as i32)) != 0);
                list_del_init((((&raw mut (*(prop_node)).cp_active_list)) as *mut list_head));
            }
        }
    }
    mutex_unlock((((&raw mut (*(crtc)).crtc_cp_lock)) as *mut mutex));
}

// source line 5303
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _sde_cp_mark_mdnie_art_property(mut crtc: *mut drm_crtc) {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut prop_node: *mut sde_cp_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cp_node);
    '__lbl_exit: {
        sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
        mutex_lock((((&raw mut (*(sde_crtc)).crtc_cp_lock)) as *mut mutex));
        if _sde_cp_feature_in_dirtylist((((42 as i32)) as u32), (((&raw mut (*(sde_crtc)).cp_dirty_list)) as *mut list_head)) {
            break '__lbl_exit;
        }
        prop_node = _sde_cp_feature_getnode_featurelist((((42 as i32)) as u32), (((&raw mut (*(sde_crtc)).cp_feature_list)) as *mut list_head));
        if !(prop_node).is_null() {
            list_del_init((((&raw mut (*(prop_node)).cp_dirty_list)) as *mut list_head));
            (*(prop_node)).prop_val = (0 as u64);
            _sde_cp_update_list(prop_node, sde_crtc, ((1 as i32)) != 0);
        }
    } // label: exit
    mutex_unlock((((&raw mut (*(sde_crtc)).crtc_cp_lock)) as *mut mutex));
}

// source line 5328
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _sde_cp_check_mdnie_art_done(mut crtc: *mut drm_crtc) {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut num_mixers: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut mdnie_art_count: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut hw_dspp: *mut sde_hw_dspp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_dspp);
    '__lbl_exit: {
        num_mixers = (0 as u32);
        i = (0 as u32);
        mdnie_art_count = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        hw_dspp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_dspp);
        sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
        mutex_lock((((&raw mut (*(sde_crtc)).crtc_cp_lock)) as *mut mutex));
        mdnie_art_count = (((&raw mut (*(sde_crtc)).mdnie_art_frame_count)) as *mut u32);
        if (((!(!(mdnie_art_count).is_null()))) || ((((*(mdnie_art_count))) == ((0 as u32))))) {
            break '__lbl_exit;
        }
        num_mixers = (*(sde_crtc)).num_mixers;
        if (!((num_mixers) != 0)) {
            __drm_err(((b"no mixers for this crtc\n\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        if (((*(mdnie_art_count))) == ((((1 as i32)) as u32))) {
            if (*(sde_crtc)).mdnie_art_event_notify_enabled {
                sde_crtc_mdnie_art_event_notify(crtc);
            }
            {
                i = (0 as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (num_mixers))) { break '__kf_loop_1; }
                    hw_dspp = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_dspp;
                    if (((!(!(hw_dspp).is_null()))) || (((i) >= ((((5 as i32)) as u32))))) {
                        break '__lbl_exit;
                    } else {
                        if (((*(hw_dspp)).ops).reset_mdnie_art).is_some() {
                            ((((*(hw_dspp)).ops).reset_mdnie_art).unwrap_unchecked())(hw_dspp);
                            aiqe_deregister_client((((2 as i32)) as u32), (((&raw mut (*(sde_crtc)).aiqe_top_level)) as *mut sde_aiqe_top_level));
                        }
                    }
                }
            }
        }
        { let __lp = (mdnie_art_count) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    } // label: exit
    mutex_unlock((((&raw mut (*(sde_crtc)).crtc_cp_lock)) as *mut mutex));
}

// source line 5368
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cp_get_ai_scaler_io_res(mut crtc_state: *mut drm_crtc_state) {
    let mut sde_crtc_state: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut blob: *mut drm_property_blob = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_property_blob);
    let mut pstate: *mut sde_cp_crtc_property_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cp_crtc_property_state);
    let mut property: *mut drm_property = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_property);
    let mut prop_node: *mut sde_cp_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cp_node);
    let mut ai_scaler_cfg: *mut drm_msm_ai_scaler = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_ai_scaler);
    let mut i: i32 = 0 as i32;
    let mut feature: u32 = 0 as u32;
    if (!(!(crtc_state).is_null())) {
        return;
    }
    sde_crtc_state = { {
}
(((((((crtc_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    if (!(!(sde_crtc_state).is_null())) {
        __drm_err(((b"invalid sde_crtc_state %pK\n\0".as_ptr()) as *const u8), sde_crtc_state);
        return;
    }
    sde_crtc = { {
}
((((((((*(crtc_state)).crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    if (!(!(sde_crtc).is_null())) {
        __drm_err(((b"invalid sde_crtc %pK\n\0".as_ptr()) as *const u8), sde_crtc);
        return;
    }
    if (!(((*(sde_crtc_state)).cp_prop_cnt) != 0)) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"cp list is empty\n\0".as_ptr()) as *const u8));
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_crtc_state)).cp_prop_cnt))) { break '__kf_loop_1; }
            feature = (*((((&raw mut (*(sde_crtc_state)).cp_dirty_list)) as *mut u32)).wrapping_offset((i) as isize));
            if ((feature) == ((((47 as i32)) as u32))) {
                break '__kf_loop_1;
            }
        }
    }
    if ((((i) as u32)) == ((*(sde_crtc_state)).cp_prop_cnt)) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"ai scaler property not found\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        return;
    }
    pstate = (((((((&raw mut (*(sde_crtc_state)).cp_prop_values)) as *mut sde_cp_crtc_property_state)).wrapping_offset((feature) as isize))) as *mut sde_cp_crtc_property_state);
    property = (*(pstate)).prop;
    prop_node = (((*(pstate)).cp_node) as *mut sde_cp_node);
    if (((((*(property)).flags) & ((((16 as i32)) as u32)))) == ((0 as u32))) {
        return;
    }
    blob = drm_property_lookup_blob(((*(sde_crtc)).base).dev, (((*(pstate)).prop_val) as u32));
    if (!(!(blob).is_null())) {
        ((*(sde_crtc)).ai_scaler_res).enabled = ((0 as i32)) != 0;
        ((*(sde_crtc)).ai_scaler_res).src_w = (0 as u32);
        ((*(sde_crtc)).ai_scaler_res).src_h = (0 as u32);
        ((*(sde_crtc)).ai_scaler_res).dst_w = (0 as u32);
        ((*(sde_crtc)).ai_scaler_res).dst_h = (0 as u32);
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"ai scaler is disabled\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        return;
    }
    ai_scaler_cfg = (((*(blob)).data) as *mut drm_msm_ai_scaler);
    if (!(!(ai_scaler_cfg).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid blob id %lld feature %d\n\0".as_ptr()) as *const u8), ((b"sde_cp_get_ai_scaler_io_res\0".as_ptr()) as *const u8), (5432 as i32), (*(prop_node)).prop_val, (*(prop_node)).feature) };
        drm_property_blob_put(blob);
        return;
    }
    if (((*(blob)).length) != ((((*(prop_node)).prop_blob_sz) as u64))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid blob len %zd exp %d feature %d\n\0".as_ptr()) as *const u8), ((b"sde_cp_get_ai_scaler_io_res\0".as_ptr()) as *const u8), (5439 as i32), (*(blob)).length, (*(prop_node)).prop_blob_sz, (*(prop_node)).feature) };
        drm_property_blob_put(blob);
        return;
    }
    ((*(sde_crtc)).ai_scaler_res).enabled = ((1 as i32)) != 0;
    ((*(sde_crtc)).ai_scaler_res).src_w = (*(ai_scaler_cfg)).src_w;
    ((*(sde_crtc)).ai_scaler_res).src_h = (*(ai_scaler_cfg)).src_h;
    ((*(sde_crtc)).ai_scaler_res).dst_w = (*(ai_scaler_cfg)).dst_w;
    ((*(sde_crtc)).ai_scaler_res).dst_h = (*(ai_scaler_cfg)).dst_h;
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"AI Scaler enable:%d : src_w:0x%X src_h:0x%X dst_w:0x%X dst_h:0x%X\n\0".as_ptr()) as *const u8), ((((*(sde_crtc)).ai_scaler_res).enabled) as i32), (*(ai_scaler_cfg)).src_w, (*(ai_scaler_cfg)).src_h, (*(ai_scaler_cfg)).dst_w, (*(ai_scaler_cfg)).dst_h);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_cp_get_ai_scaler_io_res\0".as_ptr()) as *const u8), (5456 as i32), ((-1i128) as i32), ((((*(sde_crtc)).ai_scaler_res).enabled) as i32), ((*(sde_crtc)).ai_scaler_res).src_w, ((*(sde_crtc)).ai_scaler_res).src_h, ((*(sde_crtc)).ai_scaler_res).dst_w, ((*(sde_crtc)).ai_scaler_res).dst_h, (3235823343 as u32));
    drm_property_blob_put(blob);
}

