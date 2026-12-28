// ===========================================================================
// LAYER 1: Module Core Logic — sde_color_processing_aiqe
// Source: qcom/opensource/display-drivers/msm/sde/sde_color_processing_aiqe.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 17
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _aiqe_caps_update(mut crtc: *mut sde_crtc, mut info: *mut sde_kms_info) {
    let mut catalog: *mut sde_mdss_cfg = (*(get_kms((((&raw mut (*(crtc)).base)) as *mut drm_crtc)))).catalog;
    let mut i: u32 = 0 as u32;
    let mut aiqe_idx: u32 = (0 as u32);
    let mut num_mixers: u32 = (*(crtc)).num_mixers;
    let mut blk_name: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    if (((!(((*(catalog)).aiqe_count) != 0))) || (((num_mixers) > ((*(catalog)).aiqe_count)))) {
        return;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_mixers))) { break '__kf_loop_1; }
            let mut dspp: *mut sde_hw_dspp = ((*((((&raw mut (*(crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_dspp;
            if ((aiqe_idx) >= ((*(catalog)).aiqe_count)) {
                break '__kf_loop_1;
            }
            if (((!(!(dspp).is_null()))) || ((!((((*((*((*(dspp)).cap)).sblk)).aiqe).base) != 0)))) {
                continue '__kf_loop_1;
            }
            snprintf((((&raw mut (blk_name))) as *mut u8), (256u64), ((b"aiqe%u\0".as_ptr()) as *const u8), { let __old = aiqe_idx; let __nv = (__old).wrapping_add(1); aiqe_idx = __nv; __old });
            sde_kms_info_add_keyint(info, (((((&raw mut (blk_name))) as *mut u8)) as *const u8), (((1 as i32)) as i64));
        }
    }
}

// source line 40
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _dspp_aiqe_install_property(mut crtc: *mut drm_crtc) {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut catalog: *mut sde_mdss_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_mdss_cfg);
    let mut major_version: u32 = 0 as u32;
    let mut version: u32 = 0 as u32;
    kms = get_kms(crtc);
    catalog = (*(kms)).catalog;
    if (!((*(catalog)).ssip_allowed)) {
        { {
}
_printk(((b"\x016[drm] ssip_allowed = %d\n\0".as_ptr()) as *const u8), (((*(catalog)).ssip_allowed) as i32)) };
        return;
    }
    version = ((*(((*((((&raw mut (*(catalog)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset(((0 as i32)) as isize))).sblk)).aiqe).version;
    major_version = ((version) >> (((16 as i32)) as u32));
    match ((major_version) as i128) {
        1 => '__kf_sw_1: {
            if ((*(((*((((&raw mut (*(catalog)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset(((0 as i32)) as isize))).sblk)).aiqe).mdnie_supported {
                _sde_cp_crtc_install_range_property(crtc, ((b"SDE_DSPP_AIQE_MDNIE_V1\0".as_ptr()) as *mut u8), (((41 as i32)) as u32), (0 as u64), (!((0 as u64))), (0 as u64));
                _sde_cp_create_local_blob(crtc, (((41 as i32)) as u32), (((480u64)) as i32));
                _sde_cp_crtc_install_range_property(crtc, ((b"SDE_DSPP_AIQE_MDNIE_ART_V1\0".as_ptr()) as *mut u8), (((42 as i32)) as u32), (0 as u64), (!((0 as u64))), (0 as u64));
                _sde_cp_create_local_blob(crtc, (((42 as i32)) as u32), (((16u64)) as i32));
                _sde_cp_crtc_install_range_property(crtc, ((b"SDE_DSPP_AIQE_MDNIE_IPC_V1\0".as_ptr()) as *mut u8), (((43 as i32)) as u32), (0 as u64), (((!((0 as u32)))) as u64), (0 as u64));
            }
            if ((*(((*((((&raw mut (*(catalog)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset(((0 as i32)) as isize))).sblk)).aiqe).ssrc_supported {
                _sde_cp_crtc_install_blob_property(crtc, ((b"SDE_DSPP_AIQE_SSRC_CONFIG_V1\0".as_ptr()) as *mut u8), (((44 as i32)) as u32), (((68u64)) as u32));
                _sde_cp_crtc_install_blob_property(crtc, ((b"SDE_DSPP_AIQE_SSRC_DATA_V1\0".as_ptr()) as *mut u8), (((45 as i32)) as u32), (((20516u64)) as u32));
            }
            if ((*(((*((((&raw mut (*(catalog)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset(((0 as i32)) as isize))).sblk)).aiqe).copr_supported {
                _sde_cp_crtc_install_range_property(crtc, ((b"SDE_DSPP_AIQE_COPR_V1\0".as_ptr()) as *mut u8), (((46 as i32)) as u32), (0 as u64), (!((0 as u64))), (0 as u64));
                _sde_cp_create_local_blob(crtc, (((46 as i32)) as u32), (((80u64)) as i32));
            }
            if ((*(((*((((&raw mut (*(catalog)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset(((0 as i32)) as isize))).sblk)).aiqe).abc_supported {
                _sde_cp_crtc_install_range_property(crtc, ((b"SDE_DSPP_AIQE_ABC_V1\0".as_ptr()) as *mut u8), (((48 as i32)) as u32), (0 as u64), (!((0 as u64))), (0 as u64));
                _sde_cp_create_local_blob(crtc, (((48 as i32)) as u32), (((192u64)) as i32));
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __drm_err(((b"version %d not supported\n\0".as_ptr()) as *const u8), version);
            break '__kf_sw_1;
        },
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    if (!(!(sde_crtc).is_null())) {
        __drm_err(((b"invalid sde_crtc %pK\n\0".as_ptr()) as *const u8), sde_crtc);
        return;
    }
    aiqe_init(version, (((&raw mut (*(sde_crtc)).aiqe_top_level)) as *mut sde_aiqe_top_level));
}

// source line 108
#[unsafe(no_mangle)]
pub unsafe extern "C" fn set_mdnie_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut hw_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!(!(hw_dspp).is_null())) {
        ret = ((22 as i32)).wrapping_neg();
    } else {
        if (!((((*(hw_dspp)).ops).setup_mdnie).is_some())) {
            if (!(((*((*((*(hw_dspp)).cap)).sblk)).aiqe).mdnie_supported)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"MDNIE not supported in dspp idx %d\0".as_ptr()) as *const u8), (*(hw_dspp)).idx);
            } else {
                ret = ((22 as i32)).wrapping_neg();
            }
        } else {
            ((((*(hw_dspp)).ops).setup_mdnie).unwrap_unchecked())(hw_dspp, ((hw_cfg) as *mut core::ffi::c_void), (((((&raw mut (*(hw_crtc)).aiqe_top_level)) as *mut sde_aiqe_top_level)) as *mut core::ffi::c_void));
        }
    }
    return ret;
}

// source line 128
#[unsafe(no_mangle)]
pub unsafe extern "C" fn set_mdnie_art_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut hw_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!(!(hw_dspp).is_null())) {
        ret = ((22 as i32)).wrapping_neg();
    } else {
        if (!((((*(hw_dspp)).ops).setup_mdnie_art).is_some())) {
            if (!(((*((*((*(hw_dspp)).cap)).sblk)).aiqe).mdnie_supported)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"MDNIE not supported in dspp idx %d\0".as_ptr()) as *const u8), (*(hw_dspp)).idx);
            } else {
                ret = ((22 as i32)).wrapping_neg();
            }
        } else {
            ((((*(hw_dspp)).ops).setup_mdnie_art).unwrap_unchecked())(hw_dspp, ((hw_cfg) as *mut core::ffi::c_void), (((((&raw mut (*(hw_crtc)).aiqe_top_level)) as *mut sde_aiqe_top_level)) as *mut core::ffi::c_void));
        }
    }
    return ret;
}

// source line 148
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_aiqe_ssrc_data(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut sde_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!(!(hw_dspp).is_null())) {
        ret = ((22 as i32)).wrapping_neg();
    } else {
        if (!((((*(hw_dspp)).ops).validate_aiqe_ssrc_data).is_some())) {
            ret = (0 as i32);
        } else {
            ret = ((((*(hw_dspp)).ops).validate_aiqe_ssrc_data).unwrap_unchecked())(hw_dspp, ((hw_cfg) as *mut core::ffi::c_void), (((((&raw mut (*(sde_crtc)).aiqe_top_level)) as *mut sde_aiqe_top_level)) as *mut core::ffi::c_void));
        }
    }
    return ret;
}

// source line 165
#[unsafe(no_mangle)]
pub unsafe extern "C" fn set_aiqe_ssrc_config(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut sde_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!(!(hw_dspp).is_null())) {
        ret = ((22 as i32)).wrapping_neg();
    } else {
        if (!((((*(hw_dspp)).ops).setup_aiqe_ssrc_config).is_some())) {
            ret = (0 as i32);
        } else {
            ((((*(hw_dspp)).ops).setup_aiqe_ssrc_config).unwrap_unchecked())(hw_dspp, ((hw_cfg) as *mut core::ffi::c_void), (((((&raw mut (*(sde_crtc)).aiqe_top_level)) as *mut sde_aiqe_top_level)) as *mut core::ffi::c_void));
        }
    }
    return ret;
}

// source line 182
#[unsafe(no_mangle)]
pub unsafe extern "C" fn set_aiqe_ssrc_data(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut sde_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!(!(hw_dspp).is_null())) {
        ret = ((22 as i32)).wrapping_neg();
    } else {
        if (!((((*(hw_dspp)).ops).setup_aiqe_ssrc_data).is_some())) {
            ret = (0 as i32);
        } else {
            ((((*(hw_dspp)).ops).setup_aiqe_ssrc_data).unwrap_unchecked())(hw_dspp, ((hw_cfg) as *mut core::ffi::c_void), (((((&raw mut (*(sde_crtc)).aiqe_top_level)) as *mut sde_aiqe_top_level)) as *mut core::ffi::c_void));
        }
    }
    return ret;
}

// source line 199
#[unsafe(no_mangle)]
pub unsafe extern "C" fn set_copr_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut hw_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!(!(hw_dspp).is_null())) {
        ret = ((22 as i32)).wrapping_neg();
    } else {
        if (!((((*(hw_dspp)).ops).setup_copr).is_some())) {
            if (!(((*((*((*(hw_dspp)).cap)).sblk)).aiqe).copr_supported)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"COPR not supported in dspp idx %d\0".as_ptr()) as *const u8), (*(hw_dspp)).idx);
            } else {
                ret = ((22 as i32)).wrapping_neg();
            }
        } else {
            ((((*(hw_dspp)).ops).setup_copr).unwrap_unchecked())(hw_dspp, ((hw_cfg) as *mut core::ffi::c_void), (((((&raw mut (*(hw_crtc)).aiqe_top_level)) as *mut sde_aiqe_top_level)) as *mut core::ffi::c_void));
        }
    }
    return ret;
}

// source line 219
#[unsafe(no_mangle)]
pub unsafe extern "C" fn set_aiqe_abc_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut hw_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!(!(hw_dspp).is_null())) {
        ret = ((22 as i32)).wrapping_neg();
    } else {
        if (!((((*(hw_dspp)).ops).setup_aiqe_abc).is_some())) {
            ret = (0 as i32);
        } else {
            ((((*(hw_dspp)).ops).setup_aiqe_abc).unwrap_unchecked())(hw_dspp, ((hw_cfg) as *mut core::ffi::c_void), (((((&raw mut (*(hw_crtc)).aiqe_top_level)) as *mut sde_aiqe_top_level)) as *mut core::ffi::c_void));
        }
    }
    if (ret) != 0 {
        __drm_err(((b"invalid params hw_dspp %pK dspp idx %d setup_aiqe_abc %pK\n\0".as_ptr()) as *const u8), hw_dspp, (if !(hw_dspp).is_null() { (*(hw_dspp)).idx } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(hw_dspp).is_null() { ((*(hw_dspp)).ops).setup_aiqe_abc } else { (Option::<unsafe extern "C" fn(*mut sde_hw_dspp, *mut core::ffi::c_void, *mut core::ffi::c_void)>::None) }));
    }
    return ret;
}

// source line 239
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_dspp_copr_read_status(mut hw_dspp: *mut sde_hw_dspp, mut copr_status: *mut drm_msm_copr_status) -> i32 {
    let mut rc: i32 = 0 as i32;
    if (((((!(!(copr_status).is_null()))) || ((!(!(hw_dspp).is_null()))))) || ((!((((*(hw_dspp)).ops).read_copr_status).is_some())))) {
        return ((22 as i32)).wrapping_neg();
    }
    rc = ((((*(hw_dspp)).ops).read_copr_status).unwrap_unchecked())(hw_dspp, copr_status);
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[sde error]invalid status read %d\0".as_ptr()) as *const u8), rc) };
    }
    return rc;
}

// source line 254
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_set_mdnie_psr(mut sde_crtc: *mut sde_crtc) {
    let mut hw_dspp: *mut sde_hw_dspp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_dspp);
    let mut num_mixers: u32 = (*(sde_crtc)).num_mixers;
    let mut i: i32 = 0 as i32;
    hw_dspp = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset(((0 as i32)) as isize))).hw_dspp;
    if (((!(!(sde_crtc).is_null()))) || ((!(!(hw_dspp).is_null())))) {
        return;
    }
    if (((*(hw_dspp)).ops).setup_mdnie_psr).is_some() {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (num_mixers))) { break '__kf_loop_1; }
                ((((*(hw_dspp)).ops).setup_mdnie_psr).unwrap_unchecked())(hw_dspp);
            }
        }
    }
}

// source line 271
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _dspp_ai_scaler_install_property(mut crtc: *mut drm_crtc) {
    let mut feature_name: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut catalog: *mut sde_mdss_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_mdss_cfg);
    let mut major_version: u32 = 0 as u32;
    let mut version: u32 = 0 as u32;
    kms = get_kms(crtc);
    catalog = (*(kms)).catalog;
    if (!((*(catalog)).ssip_allowed)) {
        { {
}
_printk(((b"\x016[drm] ssip_allowed = %d\n\0".as_ptr()) as *const u8), (((*(catalog)).ssip_allowed) as i32)) };
        return;
    }
    version = ((*(((*((((&raw mut (*(catalog)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset(((0 as i32)) as isize))).sblk)).ai_scaler).version;
    major_version = ((version) >> (((16 as i32)) as u32));
    snprintf((((&raw mut (feature_name))) as *mut u8), (256 as u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"SDE_DSPP_AIQE_AI_SCALER_V\0".as_ptr()) as *mut u8), major_version);
    match ((major_version) as i128) {
        1 => '__kf_sw_1: {
            if ((*(((*((((&raw mut (*(catalog)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset(((0 as i32)) as isize))).sblk)).ai_scaler).ai_scaler_supported {
                _sde_cp_crtc_install_blob_property(crtc, (((&raw mut (feature_name))) as *mut u8), (((47 as i32)) as u32), (((1968u64)) as u32));
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __drm_err(((b"version %d not supported\n\0".as_ptr()) as *const u8), version);
            break '__kf_sw_1;
        },
    }
}

// source line 301
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_ai_scaler_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut hw_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!(!(hw_dspp).is_null())) {
        ret = ((22 as i32)).wrapping_neg();
    } else {
        if (!((((*(hw_dspp)).ops).check_ai_scaler).is_some())) {
            if (!(((*((*((*(hw_dspp)).cap)).sblk)).ai_scaler).ai_scaler_supported)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"AI Scaler not supported in dspp idx %d\0".as_ptr()) as *const u8), (*(hw_dspp)).idx);
            } else {
                ret = ((22 as i32)).wrapping_neg();
            }
        } else {
            ret = ((((*(hw_dspp)).ops).check_ai_scaler).unwrap_unchecked())(hw_dspp, ((hw_cfg) as *mut core::ffi::c_void));
        }
    }
    return ret;
}

// source line 320
#[unsafe(no_mangle)]
pub unsafe extern "C" fn set_ai_scaler_feature(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut hw_crtc: *mut sde_crtc) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!(!(hw_dspp).is_null())) {
        ret = ((22 as i32)).wrapping_neg();
    } else {
        if (!((((*(hw_dspp)).ops).setup_ai_scaler).is_some())) {
            if (!(((*((*((*(hw_dspp)).cap)).sblk)).ai_scaler).ai_scaler_supported)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"AI Scaler not supported in dspp idx %d\0".as_ptr()) as *const u8), (*(hw_dspp)).idx);
            } else {
                ret = ((22 as i32)).wrapping_neg();
            }
        } else {
            ret = ((((*(hw_dspp)).ops).setup_ai_scaler).unwrap_unchecked())(hw_dspp, ((hw_cfg) as *mut core::ffi::c_void));
        }
    }
    return ret;
}

