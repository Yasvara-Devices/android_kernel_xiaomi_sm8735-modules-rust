// ===========================================================================
// LAYER 1: Module Core Logic — sde_hw_ad4
// Source: qcom/opensource/display-drivers/msm/sde/sde_hw_ad4.c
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
    pub static mut prop_set_func: [[Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_ad_hw_cfg) -> i32>; 12]; 6] = unsafe { { let mut __init: [[Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_ad_hw_cfg) -> i32>; 12]; 6] = core::mem::zeroed();
__init[0][0] = Some(ad4_mode_setup_common);
__init[0][1] = Some(ad4_init_setup_idle);
__init[0][2] = Some(ad4_cfg_setup_idle);
__init[0][3] = Some(ad4_input_setup_idle);
__init[0][4] = Some(ad4_suspend_setup);
__init[0][5] = Some(ad4_assertive_setup);
__init[0][6] = Some(ad4_backlight_setup);
__init[0][7] = Some(ad4_strength_setup_idle);
__init[0][8] = Some(ad4_roi_setup);
__init[0][9] = Some(ad4_no_op_setup);
__init[0][10] = Some(ad4_no_op_setup);
__init[0][11] = Some(ad4_no_op_setup);
__init[1][0] = Some(ad4_mode_setup_common);
__init[1][1] = Some(ad4_init_setup);
__init[1][2] = Some(ad4_cfg_setup);
__init[1][3] = Some(ad4_input_setup);
__init[1][4] = Some(ad4_suspend_setup);
__init[1][5] = Some(ad4_assertive_setup);
__init[1][6] = Some(ad4_backlight_setup);
__init[1][9] = Some(ad4_no_op_setup);
__init[1][7] = Some(ad4_no_op_setup);
__init[1][8] = Some(ad4_roi_setup);
__init[1][10] = Some(ad4_no_op_setup);
__init[1][11] = Some(ad4_ipc_reset_setup_startup);
__init[2][0] = Some(ad4_mode_setup_common);
__init[2][1] = Some(ad4_init_setup_run);
__init[2][2] = Some(ad4_cfg_setup_run);
__init[2][3] = Some(ad4_input_setup);
__init[2][4] = Some(ad4_suspend_setup);
__init[2][5] = Some(ad4_assertive_setup);
__init[2][6] = Some(ad4_backlight_setup);
__init[2][7] = Some(ad4_no_op_setup);
__init[2][8] = Some(ad4_roi_setup);
__init[2][9] = Some(ad4_ipc_suspend_setup_run);
__init[2][10] = Some(ad4_no_op_setup);
__init[2][11] = Some(ad4_setup_debug);
__init[3][0] = Some(ad4_no_op_setup);
__init[3][1] = Some(ad4_no_op_setup);
__init[3][2] = Some(ad4_no_op_setup);
__init[3][3] = Some(ad4_no_op_setup);
__init[3][4] = Some(ad4_no_op_setup);
__init[3][5] = Some(ad4_no_op_setup);
__init[3][6] = Some(ad4_no_op_setup);
__init[3][7] = Some(ad4_no_op_setup);
__init[3][8] = Some(ad4_no_op_setup);
__init[3][9] = Some(ad4_no_op_setup);
__init[3][10] = Some(ad4_ipc_resume_setup_ipcs);
__init[3][11] = Some(ad4_no_op_setup);
__init[4][0] = Some(ad4_mode_setup_common);
__init[4][1] = Some(ad4_init_setup_ipcr);
__init[4][2] = Some(ad4_cfg_setup_ipcr);
__init[4][3] = Some(ad4_input_setup_ipcr);
__init[4][4] = Some(ad4_suspend_setup);
__init[4][5] = Some(ad4_assertive_setup_ipcr);
__init[4][6] = Some(ad4_backlight_setup_ipcr);
__init[4][7] = Some(ad4_no_op_setup);
__init[4][8] = Some(ad4_roi_setup_ipcr);
__init[4][9] = Some(ad4_ipc_suspend_setup_ipcr);
__init[4][10] = Some(ad4_no_op_setup);
__init[4][11] = Some(ad4_ipc_reset_setup_ipcr);
__init[5][0] = Some(ad4_mode_setup_common);
__init[5][1] = Some(ad4_init_setup);
__init[5][2] = Some(ad4_cfg_setup);
__init[5][3] = Some(ad4_no_op_setup);
__init[5][4] = Some(ad4_no_op_setup);
__init[5][5] = Some(ad4_no_op_setup);
__init[5][6] = Some(ad4_no_op_setup);
__init[5][7] = Some(ad4_strength_setup);
__init[5][8] = Some(ad4_roi_setup);
__init[5][9] = Some(ad4_no_op_setup);
__init[5][10] = Some(ad4_no_op_setup);
__init[5][11] = Some(ad4_setup_debug_manual);
__init } };
    pub static mut info: [ad4_info; 5] = unsafe { { let mut __init: [ad4_info; 5] = core::mem::zeroed();
__init[1].state = (0 as u32);
__init[1].completed_ops_mask = (0 as u32);
__init[1].ad4_support = ((1 as i32)) != 0;
__init[1].mode = (0 as u32);
__init[1].is_master = ((0 as i32)) != 0;
__init[1].last_assertive = (((128 as i32)) as u32);
__init[1].cached_assertive = (((128 as i32)) as u32);
__init[2].state = (0 as u32);
__init[2].completed_ops_mask = (0 as u32);
__init[2].ad4_support = ((1 as i32)) != 0;
__init[2].mode = (0 as u32);
__init[2].is_master = ((0 as i32)) != 0;
__init[2].last_assertive = (((128 as i32)) as u32);
__init[2].cached_assertive = (((128 as i32)) as u32);
__init[3].state = (((6 as i32)) as u32);
__init[3].completed_ops_mask = (0 as u32);
__init[3].ad4_support = ((0 as i32)) != 0;
__init[3].mode = (0 as u32);
__init[3].is_master = ((0 as i32)) != 0;
__init[3].last_assertive = (((128 as i32)) as u32);
__init[3].cached_assertive = (((128 as i32)) as u32);
__init[4].state = (((6 as i32)) as u32);
__init[4].completed_ops_mask = (0 as u32);
__init[4].ad4_support = ((0 as i32)) != 0;
__init[4].mode = (0 as u32);
__init[4].is_master = ((0 as i32)) != 0;
__init[4].last_assertive = (((128 as i32)) as u32);
__init[4].cached_assertive = (((128 as i32)) as u32);
__init } };
}
use __globals::prop_set_func;
use __globals::info;

// source line 230
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_setup_dspp_ad4(mut dspp: *mut sde_hw_dspp, mut ad_cfg: *mut core::ffi::c_void) {
    let mut ret: i32 = (0 as i32);
    let mut cfg: *mut sde_ad_hw_cfg = ((ad_cfg) as *mut sde_ad_hw_cfg);
    ret = ad4_params_check(dspp, ((ad_cfg) as *mut sde_ad_hw_cfg));
    if (ret) != 0 {
        return;
    }
    ret = (((*((((((((&raw mut (prop_set_func))) as *mut [Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_ad_hw_cfg) -> i32>; 12])).wrapping_offset((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).state) as isize))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_ad_hw_cfg) -> i32>)).wrapping_offset(((*(cfg)).prop) as isize))).unwrap_unchecked())(dspp, ((ad_cfg) as *mut sde_ad_hw_cfg));
    if (ret) != 0 {
        __drm_err(((b"op failed %d ret %d\n\0".as_ptr()) as *const u8), (*(cfg)).prop, ret);
    }
}

// source line 244
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_validate_dspp_ad4(mut dspp: *mut sde_hw_dspp, mut prop: *mut u32) -> i32 {
    if (((!(!(dspp).is_null()))) || ((!(!(prop).is_null())))) {
        __drm_err(((b"invalid params dspp %pK prop %pK\n\0".as_ptr()) as *const u8), dspp, prop);
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(prop))) >= ((((12 as i32)) as u32))) {
        __drm_err(((b"invalid prop set %d\n\0".as_ptr()) as *const u8), (*(prop)));
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(dspp)).idx) >= ((((5 as i32)) as u32)))) || ((!(((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).ad4_support)))) {
        __drm_err(((b"ad4 not supported for dspp idx %d\n\0".as_ptr()) as *const u8), (*(dspp)).idx);
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 265
unsafe extern "C" fn ad4_params_check(mut dspp: *mut sde_hw_dspp, mut cfg: *mut sde_ad_hw_cfg) -> i32 {
    let mut hw_lm: *mut sde_hw_mixer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_mixer);
    if (((((!(!(dspp).is_null()))) || ((!(!(cfg).is_null()))))) || ((!(!((*(cfg)).hw_cfg).is_null())))) {
        __drm_err(((b"invalid dspp %pK cfg %pK hw_cfg %pK\n\0".as_ptr()) as *const u8), dspp, cfg, (if !(cfg).is_null() { (*(cfg)).hw_cfg } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_cp_cfg) }));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*((*(cfg)).hw_cfg)).mixer_info).is_null())) {
        __drm_err(((b"invalid mixed info\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(dspp)).idx) >= ((((5 as i32)) as u32)))) || ((!(((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).ad4_support)))) {
        __drm_err(((b"ad4 not supported for dspp idx %d\n\0".as_ptr()) as *const u8), (*(dspp)).idx);
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(cfg)).prop) >= ((((12 as i32)) as u32))) {
        __drm_err(((b"invalid prop set %d\n\0".as_ptr()) as *const u8), (*(cfg)).prop);
        return ((22 as i32)).wrapping_neg();
    }
    if ((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).state) >= ((((6 as i32)) as u32))) {
        __drm_err(((b"in max state for dspp idx %d\n\0".as_ptr()) as *const u8), (*(dspp)).idx);
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((*((((((((&raw mut (prop_set_func))) as *mut [Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_ad_hw_cfg) -> i32>; 12])).wrapping_offset((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).state) as isize))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_ad_hw_cfg) -> i32>)).wrapping_offset(((*(cfg)).prop) as isize))).is_some())) {
        __drm_err(((b"prop set not implemented for state %d prop %d\n\0".as_ptr()) as *const u8), ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).state, (*(cfg)).prop);
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(((*((*(cfg)).hw_cfg)).num_of_mixers) != 0))) || ((((*((*(cfg)).hw_cfg)).num_of_mixers) > ((((2 as i32)) as u32))))) {
        __drm_err(((b"invalid mixer cnt %d\n\0".as_ptr()) as *const u8), (*((*(cfg)).hw_cfg)).num_of_mixers);
        return ((22 as i32)).wrapping_neg();
    }
    hw_lm = (((*((*(cfg)).hw_cfg)).mixer_info) as *mut sde_hw_mixer);
    if (!(!(hw_lm).is_null())) {
        __drm_err(((b"invalid mixer info\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((*((*(cfg)).hw_cfg)).num_of_mixers) == ((((1 as i32)) as u32)))) && (((((*(hw_lm)).cfg).out_height) != ((*((*(cfg)).hw_cfg)).displayv))))) && (((((*(hw_lm)).cfg).out_width) != ((*((*(cfg)).hw_cfg)).displayh)))) {
        __drm_err(((b"single_lm lmh %d lmw %d displayh %d displayw %d\n\0".as_ptr()) as *const u8), ((*(hw_lm)).cfg).out_height, ((*(hw_lm)).cfg).out_width, (*((*(cfg)).hw_cfg)).displayh, (*((*(cfg)).hw_cfg)).displayv);
        return ((22 as i32)).wrapping_neg();
    } else {
        if ((((((*(hw_lm)).cfg).out_height) != ((*((*(cfg)).hw_cfg)).displayv))) && (((((*(hw_lm)).cfg).out_width) != ((((*((*(cfg)).hw_cfg)).displayh) >> (((1 as i32)) as u32)))))) {
            __drm_err(((b"dual_lm lmh %d lmw %d displayh %d displayw %d\n\0".as_ptr()) as *const u8), ((*(hw_lm)).cfg).out_height, ((*(hw_lm)).cfg).out_width, (*((*(cfg)).hw_cfg)).displayh, (*((*(cfg)).hw_cfg)).displayv);
            return ((22 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 332
unsafe extern "C" fn ad4_no_op_setup(mut dspp: *mut sde_hw_dspp, mut cfg: *mut sde_ad_hw_cfg) -> i32 {
    return (0 as i32);
}

// source line 337
unsafe extern "C" fn ad4_setup_debug(mut dspp: *mut sde_hw_dspp, mut cfg: *mut sde_ad_hw_cfg) -> i32 {
    let mut in_str: u32 = (0 as u32);
    let mut out_str: u32 = (0 as u32);
    let mut hw_lm: *mut sde_hw_mixer = (((*((*(cfg)).hw_cfg)).mixer_info) as *mut sde_hw_mixer);
    if (((((*((*(cfg)).hw_cfg)).num_of_mixers) == ((((2 as i32)) as u32)))) && ((((((*(hw_lm)).cfg).right_mixer) as i32)) != 0)) {
        return (0 as i32);
    }
    in_str = ((sde_reg_read((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add((((76 as i32)) as u32))))) as u32);
    out_str = ((sde_reg_read((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add((((80 as i32)) as u32))))) as u32);
    (0 as i32);
    return (0 as i32);
}

// source line 354
unsafe extern "C" fn ad4_setup_debug_manual(mut dspp: *mut sde_hw_dspp, mut cfg: *mut sde_ad_hw_cfg) -> i32 {
    let mut in_str: u32 = (0 as u32);
    let mut out_str: u32 = (0 as u32);
    let mut hw_lm: *mut sde_hw_mixer = (((*((*(cfg)).hw_cfg)).mixer_info) as *mut sde_hw_mixer);
    if (((((*((*(cfg)).hw_cfg)).num_of_mixers) == ((((2 as i32)) as u32)))) && ((((((*(hw_lm)).cfg).right_mixer) as i32)) != 0)) {
        return (0 as i32);
    }
    in_str = ((sde_reg_read((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add((((348 as i32)) as u32))))) as u32);
    out_str = ((sde_reg_read((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add((((352 as i32)) as u32))))) as u32);
    (0 as i32);
    return (0 as i32);
}

// source line 373
unsafe extern "C" fn ad4_mode_setup(mut dspp: *mut sde_hw_dspp, mut mode: u32) -> i32 {
    let mut blk_offset: u32 = 0 as u32;
    if ((mode) == ((0 as u32))) {
        blk_offset = (((4 as i32)) as u32);
        sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((257 as i32)) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
        ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).state = (0 as u32);
        (0 as i32);
        ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask = (0 as u32);
        ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).last_assertive = (((128 as i32)) as u32);
        ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).cached_assertive = (((((!((0 as u32)))) as u8)) as u32);
        ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).last_bl = (((65535 as i32)) as u64);
        ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).cached_bl = (!((0 as u64)));
        ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).last_als = (0 as u64);
        ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).cached_als = (!((0 as u64)));
        (((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).last_roi_cfg).h_start = (0 as u32);
        (((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).last_roi_cfg).h_end = (((65535 as i32)) as u32);
        (((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).last_roi_cfg).v_start = (0 as u32);
        (((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).last_roi_cfg).v_end = (((65535 as i32)) as u32);
        (((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).last_roi_cfg).f_in = (((1024 as i32)) as u32);
        (((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).last_roi_cfg).f_out = (((1024 as i32)) as u32);
        (((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).cached_roi_cfg).h_start = (!((0 as u32)));
        (((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).cached_roi_cfg).h_end = (!((0 as u32)));
        (((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).cached_roi_cfg).v_start = (!((0 as u32)));
        (((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).cached_roi_cfg).v_end = (!((0 as u32)));
        (((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).cached_roi_cfg).f_in = (!((0 as u32)));
        (((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).cached_roi_cfg).f_out = (!((0 as u32)));
    } else {
        if ((mode) == ((((3 as i32)) as u32))) {
            blk_offset = (((312 as i32)) as u32);
            sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (0 as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
            blk_offset = (((316 as i32)) as u32);
            sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).irdx_control_0, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
        }
        if ((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).state) == ((0 as u32))) {
            if ((mode) == ((((3 as i32)) as u32))) {
                ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).state = (((5 as i32)) as u32);
                (0 as i32);
            } else {
                ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).frame_count = (0 as u32);
                ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).state = (((1 as i32)) as u32);
                (0 as i32);
            }
        }
        blk_offset = (((4 as i32)) as u32);
        sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((256 as i32)) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    }
    return (0 as i32);
}

// source line 435
unsafe extern "C" fn ad4_init_setup(mut dspp: *mut sde_hw_dspp, mut cfg: *mut sde_ad_hw_cfg) -> i32 {
    let mut frame_start: u32 = 0 as u32;
    let mut frame_end: u32 = 0 as u32;
    let mut proc_start: u32 = 0 as u32;
    let mut proc_end: u32 = 0 as u32;
    let mut hw_lm: *mut sde_hw_mixer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_mixer);
    let mut blk_offset: u32 = 0 as u32;
    let mut tile_ctl: u32 = 0 as u32;
    let mut val: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut off1: u32 = 0 as u32;
    let mut off2: u32 = 0 as u32;
    let mut off3: u32 = 0 as u32;
    let mut off4: u32 = 0 as u32;
    let mut off5: u32 = 0 as u32;
    let mut off6: u32 = 0 as u32;
    let mut init: *mut drm_msm_ad4_init = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_ad4_init);
    if (!(!((*((*(cfg)).hw_cfg)).payload).is_null())) {
        { let __lp = ((&raw mut ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2 as u32))))); *__lp = __nv; __nv };
        return (0 as i32);
    }
    if (((((*((*(cfg)).hw_cfg)).len) as u64)) != ((1316u64))) {
        __drm_err(((b"invalid sz param exp %zd given %d cfg %pK\n\0".as_ptr()) as *const u8), (1316u64), (*((*(cfg)).hw_cfg)).len, (*((*(cfg)).hw_cfg)).payload);
        return ((22 as i32)).wrapping_neg();
    }
    hw_lm = (((*((*(cfg)).hw_cfg)).mixer_info) as *mut sde_hw_mixer);
    if (((*((*(cfg)).hw_cfg)).num_of_mixers) == ((((1 as i32)) as u32))) {
        frame_start = (0 as u32);
        frame_end = (((65535 as i32)) as u32);
        proc_start = (0 as u32);
        proc_end = (((65535 as i32)) as u32);
        tile_ctl = (0 as u32);
        ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).is_master = ((1 as i32)) != 0;
    } else {
        tile_ctl = (((5 as i32)) as u32);
        if ((*(hw_lm)).cfg).right_mixer {
            frame_start = (((((*((*(cfg)).hw_cfg)).displayh) >> (((1 as i32)) as u32))).wrapping_sub((((6 as i32)) as u32)));
            frame_end = (((*((*(cfg)).hw_cfg)).displayh).wrapping_sub((((1 as i32)) as u32)));
            proc_start = (((*((*(cfg)).hw_cfg)).displayh) >> (((1 as i32)) as u32));
            proc_end = frame_end;
            { let __old = tile_ctl; let __nv = (__old | ((((16 as i32)) as u32))); tile_ctl = __nv; __nv };
            ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).is_master = ((0 as i32)) != 0;
        } else {
            frame_start = (0 as u32);
            frame_end = (((((*((*(cfg)).hw_cfg)).displayh) >> (((1 as i32)) as u32))).wrapping_add((((5 as i32)) as u32)));
            proc_start = (0 as u32);
            proc_end = (((((*((*(cfg)).hw_cfg)).displayh) >> (((1 as i32)) as u32))).wrapping_sub((((1 as i32)) as u32)));
            { let __old = tile_ctl; let __nv = (__old | ((((16 as i32)) as u32))); tile_ctl = __nv; __nv };
            ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).is_master = ((1 as i32)) != 0;
        }
    }
    init = (((*((*(cfg)).hw_cfg)).payload) as *mut drm_msm_ad4_init);
    ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).frmt_mode = (((((((*(init)).init_param_009) as u64)) & ((16383 as u64)))) as u32);
    blk_offset = (((12 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (*(init)).init_param_010, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    (*(init)).init_param_012 = (((((((*((*(cfg)).hw_cfg)).displayv) as u64)) & ((131071 as u64)))) as u32);
    (*(init)).init_param_011 = (((((((*((*(cfg)).hw_cfg)).displayh) as u64)) & ((131071 as u64)))) as u32);
    blk_offset = (((16 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((*(init)).init_param_011) << (((16 as i32)) as u32))) | ((*(init)).init_param_012)), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((20 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), tile_ctl, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((68 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((((((*(init)).init_param_013) as u64)) & ((131071 as u64)))) << (((16 as i32)) as u32))) | ((((((*(init)).init_param_014) as u64)) & ((131071 as u64)))))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((92 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((*(init)).init_param_015) as u64)) & ((65535 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((96 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((*(init)).init_param_016) as u64)) & ((255 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((100 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((*(init)).init_param_017) as u64)) & ((4095 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((104 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((*(init)).init_param_018) as u64)) & ((4095 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((108 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((*(init)).init_param_019) as u64)) & ((4095 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((112 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((*(init)).init_param_020) as u64)) & ((65535 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((116 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((*(init)).init_param_021) as u64)) & ((255 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((120 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((*(init)).init_param_022) as u64)) & ((255 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((124 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((*(init)).init_param_023) as u64)) & ((65535 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((128 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((((((*(init)).init_param_024) as u64)) & ((65535 as u64)))) << (((16 as i32)) as u32))) | ((((((*(init)).init_param_025) as u64)) & ((65535 as u64)))))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((132 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((((((*(init)).init_param_026) as u64)) & ((65535 as u64)))) << (((16 as i32)) as u32))) | ((((((*(init)).init_param_027) as u64)) & ((65535 as u64)))))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((144 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((*(init)).init_param_028) as u64)) & ((65535 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((148 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((*(init)).init_param_029) as u64)) & ((65535 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((152 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((((((*(init)).init_param_035) as u64)) & ((65535 as u64)))) << (((16 as i32)) as u32))) | ((((((*(init)).init_param_030) as u64)) & ((65535 as u64)))))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((156 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((((((*(init)).init_param_032) as u64)) & ((65535 as u64)))) << (((16 as i32)) as u32))) | ((((((*(init)).init_param_031) as u64)) & ((65535 as u64)))))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((160 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((((((*(init)).init_param_034) as u64)) & ((65535 as u64)))) << (((16 as i32)) as u32))) | ((((((*(init)).init_param_033) as u64)) & ((65535 as u64)))))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((180 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((*(init)).init_param_036) as u64)) & ((255 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((204 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((*(init)).init_param_037) as u64)) & ((255 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((192 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((*(init)).init_param_038) as u64)) & ((255 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((216 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((*(init)).init_param_039) as u64)) & ((255 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((232 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((*(init)).init_param_040) as u64)) & ((65535 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((244 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((*(init)).init_param_041) as u64)) & ((255 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((256 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((*(init)).init_param_042) as u64)) & ((65535 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((268 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((*(init)).init_param_043) as u64)) & ((255 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((288 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((*(init)).init_param_044) as u64)) & ((65535 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((292 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((*(init)).init_param_045) as u64)) & ((65535 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((296 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((*(init)).init_param_046) as u64)) & ((1 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((300 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((*(init)).init_param_047) as u64)) & ((255 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).irdx_control_0 = (((((((*(init)).init_param_048) as u64)) & ((31 as u64)))) as u32);
    blk_offset = (((320 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((*(init)).init_param_049) as u64)) & ((255 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((324 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((*(init)).init_param_050) as u64)) & ((255 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((328 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((((((*(init)).init_param_051) as u64)) & ((255 as u64)))) << (((8 as i32)) as u32))) | ((((((*(init)).init_param_052) as u64)) & ((255 as u64)))))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((332 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((*(init)).init_param_053) as u64)) & ((1023 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((336 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((*(init)).init_param_054) as u64)) & ((1023 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((340 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((*(init)).init_param_055) as u64)) & ((255 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((344 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((*(init)).init_param_056) as u64)) & ((255 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((356 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((*(init)).init_param_057) as u64)) & ((255 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((360 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((*(init)).init_param_058) as u64)) & ((15 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((380 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), ((((((frame_start) as u64)) & ((65535 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((384 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), ((((((frame_end) as u64)) & ((65535 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((388 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), ((((((proc_start) as u64)) & ((65535 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((392 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), ((((((proc_end) as u64)) & ((65535 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((396 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((*(init)).init_param_059) as u64)) & ((15 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((400 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((((((*(init)).init_param_061) as u64)) & ((255 as u64)))) << (((8 as i32)) as u32))) | ((((((*(init)).init_param_060) as u64)) & ((255 as u64)))))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((404 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((*(init)).init_param_062) as u64)) & ((1023 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((416 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((*(init)).init_param_063) as u64)) & ((1023 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((420 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((*(init)).init_param_064) as u64)) & ((1023 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((424 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((*(init)).init_param_065) as u64)) & ((1023 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((428 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((*(init)).init_param_066) as u64)) & ((255 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((432 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((*(init)).init_param_067) as u64)) & ((255 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((436 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((*(init)).init_param_068) as u64)) & ((63 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((1120 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((*(init)).init_param_069) as u64)) & ((65535 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((1124 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((*(init)).init_param_070) as u64)) & ((1023 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((1128 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((*(init)).init_param_071) as u64)) & ((1023 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((1132 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((*(init)).init_param_072) as u64)) & ((1023 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((1136 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((*(init)).init_param_073) as u64)) & ((255 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((1140 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((*(init)).init_param_074) as u64)) & ((1023 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((1144 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((((((*(init)).init_param_075) as u64)) & ((1023 as u64)))) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    off1 = (((448 as i32)) as u32);
    off2 = (((528 as i32)) as u32);
    off3 = (((608 as i32)) as u32);
    off4 = (((688 as i32)) as u32);
    off5 = (((896 as i32)) as u32);
    off6 = (((976 as i32)) as u32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: u32 = ((i).wrapping_add((((2 as i32)) as u32))); i = __v; __v }; }
            if !(((i) < ((((32 as i32)) as u32)))) { break '__kf_loop_1; }
            val = (((((((*((((&raw mut (*(init)).init_param_001)) as *mut u32)).wrapping_offset((i) as isize))) as u64)) & ((65535 as u64)))) as u32);
            { let __old = val; let __nv = (__old | ((((((((((*((((&raw mut (*(init)).init_param_001)) as *mut u32)).wrapping_offset((((i).wrapping_add((((1 as i32)) as u32)))) as isize))) as u64)) & ((65535 as u64)))) << (((16 as i32)) as u32))) as u32))); val = __nv; __nv };
            sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(off1)), val, ((b"dspp->cap->sblk->ad.base + off1\0".as_ptr()) as *const u8));
            { let __old = off1; let __nv = __old.wrapping_add((((4 as i32)) as u32)); off1 = __nv; __nv };
            val = (((((((*((((&raw mut (*(init)).init_param_002)) as *mut u32)).wrapping_offset((i) as isize))) as u64)) & ((65535 as u64)))) as u32);
            { let __old = val; let __nv = (__old | ((((((((((*((((&raw mut (*(init)).init_param_002)) as *mut u32)).wrapping_offset((((i).wrapping_add((((1 as i32)) as u32)))) as isize))) as u64)) & ((65535 as u64)))) << (((16 as i32)) as u32))) as u32))); val = __nv; __nv };
            sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(off2)), val, ((b"dspp->cap->sblk->ad.base + off2\0".as_ptr()) as *const u8));
            { let __old = off2; let __nv = __old.wrapping_add((((4 as i32)) as u32)); off2 = __nv; __nv };
            val = (((((((*((((&raw mut (*(init)).init_param_003)) as *mut u32)).wrapping_offset((i) as isize))) as u64)) & ((65535 as u64)))) as u32);
            { let __old = val; let __nv = (__old | ((((((((((*((((&raw mut (*(init)).init_param_003)) as *mut u32)).wrapping_offset((((i).wrapping_add((((1 as i32)) as u32)))) as isize))) as u64)) & ((65535 as u64)))) << (((16 as i32)) as u32))) as u32))); val = __nv; __nv };
            sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(off3)), val, ((b"dspp->cap->sblk->ad.base + off3\0".as_ptr()) as *const u8));
            { let __old = off3; let __nv = __old.wrapping_add((((4 as i32)) as u32)); off3 = __nv; __nv };
            val = (((((((*((((&raw mut (*(init)).init_param_004)) as *mut u32)).wrapping_offset((i) as isize))) as u64)) & ((65535 as u64)))) as u32);
            { let __old = val; let __nv = (__old | ((((((((((*((((&raw mut (*(init)).init_param_004)) as *mut u32)).wrapping_offset((((i).wrapping_add((((1 as i32)) as u32)))) as isize))) as u64)) & ((65535 as u64)))) << (((16 as i32)) as u32))) as u32))); val = __nv; __nv };
            sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(off4)), val, ((b"dspp->cap->sblk->ad.base + off4\0".as_ptr()) as *const u8));
            { let __old = off4; let __nv = __old.wrapping_add((((4 as i32)) as u32)); off4 = __nv; __nv };
            val = (((((((*((((&raw mut (*(init)).init_param_007)) as *mut u32)).wrapping_offset((i) as isize))) as u64)) & ((65535 as u64)))) as u32);
            { let __old = val; let __nv = (__old | ((((((((((*((((&raw mut (*(init)).init_param_007)) as *mut u32)).wrapping_offset((((i).wrapping_add((((1 as i32)) as u32)))) as isize))) as u64)) & ((65535 as u64)))) << (((16 as i32)) as u32))) as u32))); val = __nv; __nv };
            sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(off5)), val, ((b"dspp->cap->sblk->ad.base + off5\0".as_ptr()) as *const u8));
            { let __old = off5; let __nv = __old.wrapping_add((((4 as i32)) as u32)); off5 = __nv; __nv };
            val = (((((((*((((&raw mut (*(init)).init_param_008)) as *mut u32)).wrapping_offset((i) as isize))) as u64)) & ((4095 as u64)))) as u32);
            { let __old = val; let __nv = (__old | ((((((((((*((((&raw mut (*(init)).init_param_008)) as *mut u32)).wrapping_offset((((i).wrapping_add((((1 as i32)) as u32)))) as isize))) as u64)) & ((4095 as u64)))) << (((16 as i32)) as u32))) as u32))); val = __nv; __nv };
            sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(off6)), val, ((b"dspp->cap->sblk->ad.base + off6\0".as_ptr()) as *const u8));
            { let __old = off6; let __nv = __old.wrapping_add((((4 as i32)) as u32)); off6 = __nv; __nv };
        }
    }
    i = (((32 as i32)) as u32);
    val = (((((((((*((((&raw mut (*(init)).init_param_001)) as *mut u32)).wrapping_offset((i) as isize))) as u64)) & ((65535 as u64)))) << (((16 as i32)) as u32))) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(off1)), val, ((b"dspp->cap->sblk->ad.base + off1\0".as_ptr()) as *const u8));
    val = (((((((((*((((&raw mut (*(init)).init_param_002)) as *mut u32)).wrapping_offset((i) as isize))) as u64)) & ((65535 as u64)))) << (((16 as i32)) as u32))) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(off2)), val, ((b"dspp->cap->sblk->ad.base + off2\0".as_ptr()) as *const u8));
    val = (((((((((*((((&raw mut (*(init)).init_param_003)) as *mut u32)).wrapping_offset((i) as isize))) as u64)) & ((65535 as u64)))) << (((16 as i32)) as u32))) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(off3)), val, ((b"dspp->cap->sblk->ad.base + off3\0".as_ptr()) as *const u8));
    val = (((((((((*((((&raw mut (*(init)).init_param_004)) as *mut u32)).wrapping_offset((i) as isize))) as u64)) & ((65535 as u64)))) << (((16 as i32)) as u32))) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(off4)), val, ((b"dspp->cap->sblk->ad.base + off4\0".as_ptr()) as *const u8));
    val = (((((((((*((((&raw mut (*(init)).init_param_007)) as *mut u32)).wrapping_offset((i) as isize))) as u64)) & ((65535 as u64)))) << (((16 as i32)) as u32))) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(off5)), val, ((b"dspp->cap->sblk->ad.base + off5\0".as_ptr()) as *const u8));
    val = (((((((((*((((&raw mut (*(init)).init_param_008)) as *mut u32)).wrapping_offset((i) as isize))) as u64)) & ((4095 as u64)))) << (((16 as i32)) as u32))) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(off6)), val, ((b"dspp->cap->sblk->ad.base + off6\0".as_ptr()) as *const u8));
    off1 = (((768 as i32)) as u32);
    off2 = (((832 as i32)) as u32);
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: u32 = ((i).wrapping_add((((2 as i32)) as u32))); i = __v; __v }; }
            if !(((i) < ((((32 as i32)) as u32)))) { break '__kf_loop_2; }
            val = (((((((*((((&raw mut (*(init)).init_param_005)) as *mut u32)).wrapping_offset((i) as isize))) as u64)) & ((65535 as u64)))) as u32);
            { let __old = val; let __nv = (__old | ((((((((((*((((&raw mut (*(init)).init_param_005)) as *mut u32)).wrapping_offset((((i).wrapping_add((((1 as i32)) as u32)))) as isize))) as u64)) & ((65535 as u64)))) << (((16 as i32)) as u32))) as u32))); val = __nv; __nv };
            sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(off1)), val, ((b"dspp->cap->sblk->ad.base + off1\0".as_ptr()) as *const u8));
            { let __old = off1; let __nv = __old.wrapping_add((((4 as i32)) as u32)); off1 = __nv; __nv };
            val = (((((((*((((&raw mut (*(init)).init_param_006)) as *mut u32)).wrapping_offset((i) as isize))) as u64)) & ((65535 as u64)))) as u32);
            { let __old = val; let __nv = (__old | ((((((((((*((((&raw mut (*(init)).init_param_006)) as *mut u32)).wrapping_offset((((i).wrapping_add((((1 as i32)) as u32)))) as isize))) as u64)) & ((65535 as u64)))) << (((16 as i32)) as u32))) as u32))); val = __nv; __nv };
            sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(off2)), val, ((b"dspp->cap->sblk->ad.base + off2\0".as_ptr()) as *const u8));
            { let __old = off2; let __nv = __old.wrapping_add((((4 as i32)) as u32)); off2 = __nv; __nv };
        }
    }
    return (0 as i32);
}

// source line 785
unsafe extern "C" fn ad4_cfg_setup(mut dspp: *mut sde_hw_dspp, mut cfg: *mut sde_ad_hw_cfg) -> i32 {
    let mut blk_offset: u32 = 0 as u32;
    let mut val: u32 = 0 as u32;
    let mut ad_cfg: *mut drm_msm_ad4_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_ad4_cfg);
    if (!(!((*((*(cfg)).hw_cfg)).payload).is_null())) {
        { let __lp = ((&raw mut ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((4 as u32))))); *__lp = __nv; __nv };
        return (0 as i32);
    }
    if (((((*((*(cfg)).hw_cfg)).len) as u64)) != ((212u64))) {
        __drm_err(((b"invalid sz param exp %zd given %d cfg %pK\n\0".as_ptr()) as *const u8), (212u64), (*((*(cfg)).hw_cfg)).len, (*((*(cfg)).hw_cfg)).payload);
        return ((22 as i32)).wrapping_neg();
    }
    ad_cfg = (((*((*(cfg)).hw_cfg)).payload) as *mut drm_msm_ad4_cfg);
    blk_offset = (((32 as i32)) as u32);
    val = (((((((*(ad_cfg)).cfg_param_005) as u64)) & ((255 as u64)))) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), val, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((36 as i32)) as u32);
    val = (((((((*(ad_cfg)).cfg_param_006) as u64)) & ((127 as u64)))) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), val, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).tf_ctrl = (((((((*(ad_cfg)).cfg_param_008) as u64)) & ((255 as u64)))) as u32);
    blk_offset = (((56 as i32)) as u32);
    val = (((((((*(ad_cfg)).cfg_param_009) as u64)) & ((1023 as u64)))) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), val, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((60 as i32)) as u32);
    val = (((((((*(ad_cfg)).cfg_param_010) as u64)) & ((4095 as u64)))) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), val, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((136 as i32)) as u32);
    val = (((((((*(ad_cfg)).cfg_param_013) as u64)) & ((255 as u64)))) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), val, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    { let __old = blk_offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); blk_offset = __nv; __nv };
    val = (((((((*(ad_cfg)).cfg_param_014) as u64)) & ((65535 as u64)))) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), val, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((164 as i32)) as u32);
    val = (((((((*(ad_cfg)).cfg_param_015) as u64)) & ((65535 as u64)))) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), val, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    { let __old = blk_offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); blk_offset = __nv; __nv };
    val = (((((((*(ad_cfg)).cfg_param_016) as u64)) & ((1023 as u64)))) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), val, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    { let __old = blk_offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); blk_offset = __nv; __nv };
    val = (((((((*(ad_cfg)).cfg_param_017) as u64)) & ((65535 as u64)))) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), val, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    { let __old = blk_offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); blk_offset = __nv; __nv };
    val = (((((((*(ad_cfg)).cfg_param_018) as u64)) & ((65535 as u64)))) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), val, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((196 as i32)) as u32);
    val = (((((((*(ad_cfg)).cfg_param_019) as u64)) & ((65535 as u64)))) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), val, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    { let __old = blk_offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); blk_offset = __nv; __nv };
    val = (((((((*(ad_cfg)).cfg_param_020) as u64)) & ((65535 as u64)))) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), val, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((184 as i32)) as u32);
    val = (((((((*(ad_cfg)).cfg_param_021) as u64)) & ((65535 as u64)))) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), val, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    { let __old = blk_offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); blk_offset = __nv; __nv };
    val = (((((((*(ad_cfg)).cfg_param_022) as u64)) & ((65535 as u64)))) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), val, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((208 as i32)) as u32);
    val = (((((((*(ad_cfg)).cfg_param_023) as u64)) & ((65535 as u64)))) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), val, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    { let __old = blk_offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); blk_offset = __nv; __nv };
    val = (((((((*(ad_cfg)).cfg_param_024) as u64)) & ((65535 as u64)))) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), val, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((220 as i32)) as u32);
    val = (((((((*(ad_cfg)).cfg_param_025) as u64)) & ((65535 as u64)))) as u32);
    { let __old = val; let __nv = (__old | ((((((((((*(ad_cfg)).cfg_param_026) as u64)) & ((65535 as u64)))) << (((16 as i32)) as u32))) as u32))); val = __nv; __nv };
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), val, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    { let __old = blk_offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); blk_offset = __nv; __nv };
    val = (((((((*(ad_cfg)).cfg_param_027) as u64)) & ((65535 as u64)))) as u32);
    { let __old = val; let __nv = (__old | ((((((((((*(ad_cfg)).cfg_param_028) as u64)) & ((65535 as u64)))) << (((16 as i32)) as u32))) as u32))); val = __nv; __nv };
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), val, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    { let __old = blk_offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); blk_offset = __nv; __nv };
    val = (((((((*(ad_cfg)).cfg_param_029) as u64)) & ((65535 as u64)))) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), val, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((236 as i32)) as u32);
    val = (((((((*(ad_cfg)).cfg_param_030) as u64)) & ((65535 as u64)))) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), val, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    { let __old = blk_offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); blk_offset = __nv; __nv };
    val = (((((((*(ad_cfg)).cfg_param_031) as u64)) & ((4095 as u64)))) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), val, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((248 as i32)) as u32);
    val = (((((((*(ad_cfg)).cfg_param_032) as u64)) & ((1023 as u64)))) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), val, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    { let __old = blk_offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); blk_offset = __nv; __nv };
    val = (((((((*(ad_cfg)).cfg_param_033) as u64)) & ((255 as u64)))) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), val, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((260 as i32)) as u32);
    val = (((((((*(ad_cfg)).cfg_param_034) as u64)) & ((65535 as u64)))) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), val, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    { let __old = blk_offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); blk_offset = __nv; __nv };
    val = (((((((*(ad_cfg)).cfg_param_035) as u64)) & ((4095 as u64)))) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), val, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((272 as i32)) as u32);
    val = (((((((*(ad_cfg)).cfg_param_036) as u64)) & ((4095 as u64)))) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), val, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    { let __old = blk_offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); blk_offset = __nv; __nv };
    val = (((((((*(ad_cfg)).cfg_param_037) as u64)) & ((4095 as u64)))) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), val, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    { let __old = blk_offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); blk_offset = __nv; __nv };
    val = (((((((*(ad_cfg)).cfg_param_038) as u64)) & ((255 as u64)))) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), val, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    { let __old = blk_offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); blk_offset = __nv; __nv };
    val = (((((((*(ad_cfg)).cfg_param_039) as u64)) & ((255 as u64)))) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), val, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((308 as i32)) as u32);
    val = (((((((*(ad_cfg)).cfg_param_040) as u64)) & ((4095 as u64)))) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), val, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).vc_control_0 = (((((((*(ad_cfg)).cfg_param_041) as u64)) & ((127 as u64)))) as u32);
    blk_offset = (((364 as i32)) as u32);
    val = (((((((*(ad_cfg)).cfg_param_044) as u64)) & ((255 as u64)))) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), val, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    { let __old = blk_offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); blk_offset = __nv; __nv };
    val = (((((((*(ad_cfg)).cfg_param_045) as u64)) & ((255 as u64)))) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), val, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    { let __old = blk_offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); blk_offset = __nv; __nv };
    val = (((((((*(ad_cfg)).cfg_param_046) as u64)) & ((65535 as u64)))) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), val, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 926
unsafe extern "C" fn ad4_input_setup(mut dspp: *mut sde_hw_dspp, mut cfg: *mut sde_ad_hw_cfg) -> i32 {
    let mut val: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut als: u64 = 0 as u64;
    let mut blk_offset: u32 = 0 as u32;
    if (((((((*((*(cfg)).hw_cfg)).len) as u64)) != ((8u64)))) && (!((*((*(cfg)).hw_cfg)).payload).is_null())) {
        __drm_err(((b"invalid sz param exp %zd given %d cfg %pK\n\0".as_ptr()) as *const u8), (8u64), (*((*(cfg)).hw_cfg)).len, (*((*(cfg)).hw_cfg)).payload);
        return ((22 as i32)).wrapping_neg();
    }
    blk_offset = (((40 as i32)) as u32);
    if !((*((*(cfg)).hw_cfg)).payload).is_null() {
        val = (((*((*(cfg)).hw_cfg)).payload) as *mut u64);
    } else {
        als = (0 as u64);
        val = (((&raw mut (als))) as *mut u64);
    }
    ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).last_als = (((*(val))) & ((65535 as u64)));
    { let __lp = ((&raw mut ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((8 as u32))); *__lp = __nv; __nv };
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), ((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).last_als) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 952
unsafe extern "C" fn ad4_roi_setup(mut dspp: *mut sde_hw_dspp, mut cfg: *mut sde_ad_hw_cfg) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut blk_offset: u32 = (0 as u32);
    let mut val: u32 = (0 as u32);
    let mut roi_cfg: ad4_roi_info = core::mem::zeroed::<ad4_roi_info>();
    ret = ad4_roi_coordinate_offset((*(cfg)).hw_cfg, (((&raw mut (roi_cfg))) as *mut ad4_roi_info));
    if (ret) != 0 {
        __drm_err(((b"params invalid\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).last_roi_cfg = roi_cfg;
    blk_offset = (((24 as i32)) as u32);
    val = (((((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).last_roi_cfg).h_end) as u64)) & ((65535 as u64)))) as u32);
    { let __old = val; let __nv = (__old | ((((((((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).last_roi_cfg).h_start) as u64)) & ((65535 as u64)))) << (((16 as i32)) as u32))) as u32))); val = __nv; __nv };
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), val, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    { let __old = blk_offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); blk_offset = __nv; __nv };
    val = (((((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).last_roi_cfg).v_end) as u64)) & ((65535 as u64)))) as u32);
    { let __old = val; let __nv = (__old | ((((((((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).last_roi_cfg).v_start) as u64)) & ((65535 as u64)))) << (((16 as i32)) as u32))) as u32))); val = __nv; __nv };
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), val, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((64 as i32)) as u32);
    val = (((((((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).last_roi_cfg).f_in) as u64)) & ((65535 as u64)))) << (((16 as i32)) as u32))) as u32);
    { let __old = val; let __nv = (__old | ((((((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).last_roi_cfg).f_out) as u64)) & ((65535 as u64)))) as u32))); val = __nv; __nv };
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), val, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    return ret;
}

// source line 987
unsafe extern "C" fn ad4_roi_setup_ipcr(mut dspp: *mut sde_hw_dspp, mut cfg: *mut sde_ad_hw_cfg) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut roi_cfg: ad4_roi_info = core::mem::zeroed::<ad4_roi_info>();
    ret = ad4_roi_coordinate_offset((*(cfg)).hw_cfg, (((&raw mut (roi_cfg))) as *mut ad4_roi_info));
    if (ret) != 0 {
        __drm_err(((b"params invalid\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).cached_roi_cfg = roi_cfg;
    return (0 as i32);
}

// source line 1004
unsafe extern "C" fn ad4_roi_coordinate_offset(mut hw_cfg: *mut sde_hw_cp_cfg, mut output: *mut ad4_roi_info) -> i32 {
    let mut hw_lm: *mut sde_hw_mixer = (((*(hw_cfg)).mixer_info) as *mut sde_hw_mixer);
    let mut roi: *mut drm_msm_ad4_roi_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_ad4_roi_cfg);
    if (!(!((*(hw_cfg)).payload).is_null())) {
        (*(output)).h_start = (0 as u32);
        (*(output)).h_end = (*(hw_cfg)).displayh;
        (*(output)).v_start = (0 as u32);
        (*(output)).v_end = (*(hw_cfg)).displayv;
        (*(output)).f_in = (((1024 as i32)) as u32);
        (*(output)).f_out = (((1024 as i32)) as u32);
        return (0 as i32);
    }
    if (((((*(hw_cfg)).len) as u64)) != ((24u64))) {
        __drm_err(((b"invalid sz param exp %zd given %d cfg %pK\n\0".as_ptr()) as *const u8), (24u64), (*(hw_cfg)).len, (*(hw_cfg)).payload);
        return ((22 as i32)).wrapping_neg();
    }
    roi = (((*(hw_cfg)).payload) as *mut drm_msm_ad4_roi_cfg);
    if (((((*(roi)).h_x) >= ((*(hw_cfg)).displayh))) || ((((*(roi)).v_x) >= ((*(hw_cfg)).displayv)))) {
        __drm_err(((b"invalid roi=[%u,%u,%u,%u], display=[%u,%u]\n\0".as_ptr()) as *const u8), (*(roi)).h_x, (*(roi)).h_y, (*(roi)).v_x, (*(roi)).v_y, (*(hw_cfg)).displayh, (*(hw_cfg)).displayv);
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(roi)).h_x) >= ((*(roi)).h_y))) || ((((*(roi)).v_x) >= ((*(roi)).v_y)))) {
        __drm_err(((b"invalid roi=[%u,%u,%u,%u], display=[%u,%u]\n\0".as_ptr()) as *const u8), (*(roi)).h_x, (*(roi)).h_y, (*(roi)).v_x, (*(roi)).v_y, (*(hw_cfg)).displayh, (*(hw_cfg)).displayv);
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(roi)).h_y) > ((*(hw_cfg)).displayh)) {
        (*(roi)).h_y = (*(hw_cfg)).displayh;
    }
    if (((*(roi)).v_y) > ((*(hw_cfg)).displayv)) {
        (*(roi)).v_y = (*(hw_cfg)).displayv;
    }
    (*(output)).h_start = (*(roi)).h_x;
    (*(output)).h_end = (*(roi)).h_y;
    (*(output)).v_start = (*(roi)).v_x;
    (*(output)).v_end = (*(roi)).v_y;
    (*(output)).f_in = (*(roi)).factor_in;
    (*(output)).f_out = (*(roi)).factor_out;
    if (((*(hw_cfg)).num_of_mixers) != ((((2 as i32)) as u32))) {
        return (0 as i32);
    }
    if (((*(roi)).h_y) <= (((*(hw_lm)).cfg).out_width)) {
        if ((*(hw_lm)).cfg).right_mixer {
            (*(output)).h_start = (0 as u32);
            (*(output)).h_end = (0 as u32);
            (*(output)).v_start = (0 as u32);
            (*(output)).v_end = (0 as u32);
        }
    } else {
        if (((*(roi)).h_x) < (((*(hw_lm)).cfg).out_width)) {
            if ((*(hw_lm)).cfg).right_mixer {
                (*(output)).h_start = (0 as u32);
                { let __lp = ((&raw mut (*(output)).h_end)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub(((((*(hw_lm)).cfg).out_width).wrapping_sub((((6 as i32)) as u32)))); *__lp = __nv; __nv };
            } else {
                (*(output)).h_end = ((*(hw_lm)).cfg).out_width;
            }
        } else {
            if ((*(hw_lm)).cfg).right_mixer {
                { let __lp = ((&raw mut (*(output)).h_start)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub(((((*(hw_lm)).cfg).out_width).wrapping_sub((((6 as i32)) as u32)))); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (*(output)).h_end)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub(((((*(hw_lm)).cfg).out_width).wrapping_sub((((6 as i32)) as u32)))); *__lp = __nv; __nv };
            } else {
                (*(output)).h_start = (0 as u32);
                (*(output)).h_end = (0 as u32);
                (*(output)).v_start = (0 as u32);
                (*(output)).v_end = (0 as u32);
            }
        }
    }
    return (0 as i32);
}

// source line 1094
unsafe extern "C" fn ad4_suspend_setup(mut dspp: *mut sde_hw_dspp, mut cfg: *mut sde_ad_hw_cfg) -> i32 {
    ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).state = (0 as u32);
    (0 as i32);
    ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask = (0 as u32);
    return (0 as i32);
}

// source line 1103
unsafe extern "C" fn ad4_mode_setup_common(mut dspp: *mut sde_hw_dspp, mut cfg: *mut sde_ad_hw_cfg) -> i32 {
    if (((((((*((*(cfg)).hw_cfg)).len) as u64)) != ((8u64)))) || ((!(!((*((*(cfg)).hw_cfg)).payload).is_null())))) {
        __drm_err(((b"invalid sz param exp %zd given %d cfg %pK\n\0".as_ptr()) as *const u8), (8u64), (*((*(cfg)).hw_cfg)).len, (*((*(cfg)).hw_cfg)).payload);
        return ((22 as i32)).wrapping_neg();
    }
    ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).mode = (*((((*((*(cfg)).hw_cfg)).payload) as *mut u32)));
    { let __lp = ((&raw mut ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((1 as u32))); *__lp = __nv; __nv };
    if (((((((((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask) & ((2 as u32)))) != 0) && ((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask) & ((4 as u32)))) != 0))) && ((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask) & ((1 as u32)))) != 0))) && ((((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask) & ((8 as u32)))) | (((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask) & ((128 as u32)))))) != 0))) || (((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).mode) == ((0 as u32))))) {
        ad4_mode_setup(dspp, ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).mode);
    }
    return (0 as i32);
}

// source line 1124
unsafe extern "C" fn ad4_init_setup_idle(mut dspp: *mut sde_hw_dspp, mut cfg: *mut sde_ad_hw_cfg) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut blk_offset: u32 = 0 as u32;
    if (!(!((*((*(cfg)).hw_cfg)).payload).is_null())) {
        { let __lp = ((&raw mut ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2 as u32))))); *__lp = __nv; __nv };
        return (0 as i32);
    }
    ret = ad4_init_setup(dspp, cfg);
    if (ret) != 0 {
        return ret;
    }
    blk_offset = (((8 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), ((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).frmt_mode) & ((((8191 as i32)) as u32))), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((1104 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((1 as i32)) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((316 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((6 as i32)) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    { let __lp = ((&raw mut ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((2 as u32))); *__lp = __nv; __nv };
    if (((((((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask) & ((2 as u32)))) != 0) && ((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask) & ((4 as u32)))) != 0))) && ((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask) & ((1 as u32)))) != 0))) && ((((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask) & ((8 as u32)))) | (((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask) & ((128 as u32)))))) != 0)) {
        ad4_mode_setup(dspp, ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).mode);
    }
    return (0 as i32);
}

// source line 1161
unsafe extern "C" fn ad4_init_setup_run(mut dspp: *mut sde_hw_dspp, mut cfg: *mut sde_ad_hw_cfg) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut blk_offset: u32 = 0 as u32;
    if (!(!((*((*(cfg)).hw_cfg)).payload).is_null())) {
        { let __lp = ((&raw mut ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2 as u32))))); *__lp = __nv; __nv };
        return (0 as i32);
    }
    ret = ad4_init_setup(dspp, cfg);
    if (ret) != 0 {
        return ret;
    }
    blk_offset = (((8 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), ((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).frmt_mode) | ((((8192 as i32)) as u32))), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((316 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).irdx_control_0, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 1193
unsafe extern "C" fn ad4_init_setup_ipcr(mut dspp: *mut sde_hw_dspp, mut cfg: *mut sde_ad_hw_cfg) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut blk_offset: u32 = 0 as u32;
    if (!(!((*((*(cfg)).hw_cfg)).payload).is_null())) {
        { let __lp = ((&raw mut ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2 as u32))))); *__lp = __nv; __nv };
        return (0 as i32);
    }
    ret = ad4_init_setup(dspp, cfg);
    if (ret) != 0 {
        return ret;
    }
    blk_offset = (((8 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), ((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).frmt_mode) | ((((8192 as i32)) as u32))), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((316 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).irdx_control_0, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    { let __lp = ((&raw mut ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((2 as u32))); *__lp = __nv; __nv };
    if (((((((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask) & ((2 as u32)))) != 0) && ((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask) & ((4 as u32)))) != 0))) && ((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask) & ((1 as u32)))) != 0))) && ((((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask) & ((8 as u32)))) | (((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask) & ((128 as u32)))))) != 0)) {
        ad4_mode_setup(dspp, ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).mode);
    }
    return (0 as i32);
}

// source line 1226
unsafe extern "C" fn ad4_cfg_setup_idle(mut dspp: *mut sde_hw_dspp, mut cfg: *mut sde_ad_hw_cfg) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut blk_offset: u32 = 0 as u32;
    if (!(!((*((*(cfg)).hw_cfg)).payload).is_null())) {
        { let __lp = ((&raw mut ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((4 as u32))))); *__lp = __nv; __nv };
        return (0 as i32);
    }
    ret = ad4_cfg_setup(dspp, cfg);
    if (ret) != 0 {
        return ret;
    }
    blk_offset = (((48 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (0 as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((52 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (((85 as i32)) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((312 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).vc_control_0, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    { let __lp = ((&raw mut ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((4 as u32))); *__lp = __nv; __nv };
    if (((((((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask) & ((2 as u32)))) != 0) && ((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask) & ((4 as u32)))) != 0))) && ((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask) & ((1 as u32)))) != 0))) && ((((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask) & ((8 as u32)))) | (((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask) & ((128 as u32)))))) != 0)) {
        ad4_mode_setup(dspp, ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).mode);
    }
    return (0 as i32);
}

// source line 1260
unsafe extern "C" fn ad4_cfg_setup_run(mut dspp: *mut sde_hw_dspp, mut cfg: *mut sde_ad_hw_cfg) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut blk_offset: u32 = 0 as u32;
    if (!(!((*((*(cfg)).hw_cfg)).payload).is_null())) {
        { let __lp = ((&raw mut ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((4 as u32))))); *__lp = __nv; __nv };
        return (0 as i32);
    }
    ret = ad4_cfg_setup(dspp, cfg);
    if (ret) != 0 {
        return ret;
    }
    blk_offset = (((48 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).last_assertive, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((52 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).tf_ctrl, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((312 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).vc_control_0, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 1291
unsafe extern "C" fn ad4_cfg_setup_ipcr(mut dspp: *mut sde_hw_dspp, mut cfg: *mut sde_ad_hw_cfg) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut blk_offset: u32 = 0 as u32;
    if (!(!((*((*(cfg)).hw_cfg)).payload).is_null())) {
        { let __lp = ((&raw mut ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((4 as u32))))); *__lp = __nv; __nv };
        return (0 as i32);
    }
    ret = ad4_cfg_setup(dspp, cfg);
    if (ret) != 0 {
        return ret;
    }
    blk_offset = (((48 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).last_assertive, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    { let __lp = ((&raw mut ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((4 as u32))); *__lp = __nv; __nv };
    if (((((((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask) & ((2 as u32)))) != 0) && ((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask) & ((4 as u32)))) != 0))) && ((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask) & ((1 as u32)))) != 0))) && ((((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask) & ((8 as u32)))) | (((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask) & ((128 as u32)))))) != 0)) {
        ad4_mode_setup(dspp, ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).mode);
    }
    return (0 as i32);
}

// source line 1317
unsafe extern "C" fn ad4_input_setup_idle(mut dspp: *mut sde_hw_dspp, mut cfg: *mut sde_ad_hw_cfg) -> i32 {
    let mut ret: i32 = ad4_input_setup(dspp, cfg);
    if (ret) != 0 {
        return ret;
    }
    { let __lp = ((&raw mut ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((8 as u32))); *__lp = __nv; __nv };
    if (((((((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask) & ((2 as u32)))) != 0) && ((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask) & ((4 as u32)))) != 0))) && ((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask) & ((1 as u32)))) != 0))) && ((((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask) & ((8 as u32)))) | (((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask) & ((128 as u32)))))) != 0)) {
        ad4_mode_setup(dspp, ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).mode);
    }
    return (0 as i32);
}

// source line 1333
unsafe extern "C" fn ad4_input_setup_ipcr(mut dspp: *mut sde_hw_dspp, mut cfg: *mut sde_ad_hw_cfg) -> i32 {
    let mut val: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut als: u64 = 0 as u64;
    let mut blk_offset: u32 = 0 as u32;
    if (((((((*((*(cfg)).hw_cfg)).len) as u64)) != ((8u64)))) && (!((*((*(cfg)).hw_cfg)).payload).is_null())) {
        __drm_err(((b"invalid sz param exp %zd given %d cfg %pK\n\0".as_ptr()) as *const u8), (8u64), (*((*(cfg)).hw_cfg)).len, (*((*(cfg)).hw_cfg)).payload);
        return ((22 as i32)).wrapping_neg();
    }
    blk_offset = (((40 as i32)) as u32);
    if !((*((*(cfg)).hw_cfg)).payload).is_null() {
        val = (((*((*(cfg)).hw_cfg)).payload) as *mut u64);
    } else {
        als = (0 as u64);
        val = (((&raw mut (als))) as *mut u64);
    }
    ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).cached_als = (((*(val))) & ((65535 as u64)));
    { let __lp = ((&raw mut ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((8 as u32))); *__lp = __nv; __nv };
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), ((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).last_als) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    if (((((((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask) & ((2 as u32)))) != 0) && ((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask) & ((4 as u32)))) != 0))) && ((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask) & ((1 as u32)))) != 0))) && ((((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask) & ((8 as u32)))) | (((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask) & ((128 as u32)))))) != 0)) {
        ad4_mode_setup(dspp, ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).mode);
    }
    return (0 as i32);
}

// source line 1363
unsafe extern "C" fn ad4_assertive_setup(mut dspp: *mut sde_hw_dspp, mut cfg: *mut sde_ad_hw_cfg) -> i32 {
    let mut val: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut assertive: u64 = 0 as u64;
    let mut blk_offset: u32 = 0 as u32;
    if (((((((*((*(cfg)).hw_cfg)).len) as u64)) != ((8u64)))) && (!((*((*(cfg)).hw_cfg)).payload).is_null())) {
        __drm_err(((b"invalid sz param exp %zd given %d cfg %pK\n\0".as_ptr()) as *const u8), (8u64), (*((*(cfg)).hw_cfg)).len, (*((*(cfg)).hw_cfg)).payload);
        return ((22 as i32)).wrapping_neg();
    }
    blk_offset = (((48 as i32)) as u32);
    if !((*((*(cfg)).hw_cfg)).payload).is_null() {
        val = (((*((*(cfg)).hw_cfg)).payload) as *mut u64);
    } else {
        assertive = (0 as u64);
        val = (((&raw mut (assertive))) as *mut u64);
    }
    ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).last_assertive = (((((*(val))) & ((255 as u64)))) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).last_assertive, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 1389
unsafe extern "C" fn ad4_assertive_setup_ipcr(mut dspp: *mut sde_hw_dspp, mut cfg: *mut sde_ad_hw_cfg) -> i32 {
    let mut val: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut assertive: u64 = 0 as u64;
    let mut blk_offset: u32 = 0 as u32;
    if (((((((*((*(cfg)).hw_cfg)).len) as u64)) != ((8u64)))) && (!((*((*(cfg)).hw_cfg)).payload).is_null())) {
        __drm_err(((b"invalid sz param exp %zd given %d cfg %pK\n\0".as_ptr()) as *const u8), (8u64), (*((*(cfg)).hw_cfg)).len, (*((*(cfg)).hw_cfg)).payload);
        return ((22 as i32)).wrapping_neg();
    }
    blk_offset = (((48 as i32)) as u32);
    if !((*((*(cfg)).hw_cfg)).payload).is_null() {
        val = (((*((*(cfg)).hw_cfg)).payload) as *mut u64);
    } else {
        assertive = (0 as u64);
        val = (((&raw mut (assertive))) as *mut u64);
    }
    ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).cached_assertive = (((((*(val))) & ((255 as u64)))) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).last_assertive, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 1416
unsafe extern "C" fn ad4_backlight_setup(mut dspp: *mut sde_hw_dspp, mut cfg: *mut sde_ad_hw_cfg) -> i32 {
    let mut val: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut bl: u64 = 0 as u64;
    let mut blk_offset: u32 = 0 as u32;
    if (((((((*((*(cfg)).hw_cfg)).len) as u64)) != ((8u64)))) && (!((*((*(cfg)).hw_cfg)).payload).is_null())) {
        __drm_err(((b"invalid sz param exp %zd given %d cfg %pK\n\0".as_ptr()) as *const u8), (8u64), (*((*(cfg)).hw_cfg)).len, (*((*(cfg)).hw_cfg)).payload);
        return ((22 as i32)).wrapping_neg();
    }
    blk_offset = (((44 as i32)) as u32);
    if !((*((*(cfg)).hw_cfg)).payload).is_null() {
        val = (((*((*(cfg)).hw_cfg)).payload) as *mut u64);
    } else {
        bl = (0 as u64);
        val = (((&raw mut (bl))) as *mut u64);
    }
    ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).last_bl = (((*(val))) & ((65535 as u64)));
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), ((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).last_bl) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 1442
unsafe extern "C" fn ad4_backlight_setup_ipcr(mut dspp: *mut sde_hw_dspp, mut cfg: *mut sde_ad_hw_cfg) -> i32 {
    let mut val: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut bl: u64 = 0 as u64;
    let mut blk_offset: u32 = 0 as u32;
    if (((((((*((*(cfg)).hw_cfg)).len) as u64)) != ((8u64)))) && (!((*((*(cfg)).hw_cfg)).payload).is_null())) {
        __drm_err(((b"invalid sz param exp %zd given %d cfg %pK\n\0".as_ptr()) as *const u8), (8u64), (*((*(cfg)).hw_cfg)).len, (*((*(cfg)).hw_cfg)).payload);
        return ((22 as i32)).wrapping_neg();
    }
    blk_offset = (((44 as i32)) as u32);
    if !((*((*(cfg)).hw_cfg)).payload).is_null() {
        val = (((*((*(cfg)).hw_cfg)).payload) as *mut u64);
    } else {
        bl = (0 as u64);
        val = (((&raw mut (bl))) as *mut u64);
    }
    ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).cached_bl = (((*(val))) & ((65535 as u64)));
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), ((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).last_bl) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 1469
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_read_intr_resp_ad4(mut dspp: *mut sde_hw_dspp, mut event: u32, mut resp_in: *mut u32, mut resp_out: *mut u32) {
    if (((((!(!(dspp).is_null()))) || ((!(!(resp_in).is_null()))))) || ((!(!(resp_out).is_null())))) {
        __drm_err(((b"invalid params dspp %pK resp_in %pK resp_out %pK\n\0".as_ptr()) as *const u8), dspp, resp_in, resp_out);
        return;
    }
    match ((event) as i128) {
        0 => '__kf_sw_1: {
            (*(resp_in)) = ((sde_reg_read((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add((((44 as i32)) as u32))))) as u32);
            (*(resp_out)) = ((sde_reg_read((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add((((72 as i32)) as u32))))) as u32);
            (0 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 1492
unsafe extern "C" fn ad4_ipc_suspend_setup_run(mut dspp: *mut sde_hw_dspp, mut cfg: *mut sde_ad_hw_cfg) -> i32 {
    let mut in_str: u32 = (0 as u32);
    let mut out_str: u32 = (0 as u32);
    let mut i: u32 = (0 as u32);
    let mut hw_lm: *mut sde_hw_mixer = (((*((*(cfg)).hw_cfg)).mixer_info) as *mut sde_hw_mixer);
    if (((((*((*(cfg)).hw_cfg)).num_of_mixers) == ((((2 as i32)) as u32)))) && ((((((*(hw_lm)).cfg).right_mixer) as i32)) != 0)) {
        {
            i = (((1 as i32)) as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((5 as i32)) as u32)))) { break '__kf_loop_1; }
                if ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset((i) as isize))).is_master {
                    in_str = ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset((i) as isize))).last_str_inroi;
                    out_str = ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset((i) as isize))).last_str_outroi;
                    break '__kf_loop_1;
                }
            }
        }
    } else {
        in_str = ((sde_reg_read((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add((((76 as i32)) as u32))))) as u32);
        out_str = ((sde_reg_read((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add((((80 as i32)) as u32))))) as u32);
        (0 as i32);
    }
    ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).last_str_inroi = in_str;
    ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).last_str_outroi = out_str;
    ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).state = (((3 as i32)) as u32);
    (0 as i32);
    return (0 as i32);
}

// source line 1524
unsafe extern "C" fn ad4_ipc_resume_setup_ipcs(mut dspp: *mut sde_hw_dspp, mut cfg: *mut sde_ad_hw_cfg) -> i32 {
    let mut blk_offset: u32 = 0 as u32;
    let mut val: u32 = 0 as u32;
    ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).frame_count = (0 as u32);
    ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).state = (((4 as i32)) as u32);
    (0 as i32);
    blk_offset = (((52 as i32)) as u32);
    val = (((85 as u64)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), val, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((24 as i32)) as u32);
    val = (((((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).last_roi_cfg).h_end) as u64)) & ((65535 as u64)))) as u32);
    { let __old = val; let __nv = (__old | ((((((((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).last_roi_cfg).h_start) as u64)) & ((65535 as u64)))) << (((16 as i32)) as u32))) as u32))); val = __nv; __nv };
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), val, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    { let __old = blk_offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); blk_offset = __nv; __nv };
    val = (((((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).last_roi_cfg).v_end) as u64)) & ((65535 as u64)))) as u32);
    { let __old = val; let __nv = (__old | ((((((((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).last_roi_cfg).v_start) as u64)) & ((65535 as u64)))) << (((16 as i32)) as u32))) as u32))); val = __nv; __nv };
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), val, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((64 as i32)) as u32);
    val = (((((((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).last_roi_cfg).f_in) as u64)) & ((65535 as u64)))) << (((16 as i32)) as u32))) as u32);
    { let __old = val; let __nv = (__old | ((((((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).last_roi_cfg).f_out) as u64)) & ((65535 as u64)))) as u32))); val = __nv; __nv };
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), val, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((348 as i32)) as u32);
    val = ((((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).last_str_inroi) as u64)) & ((1023 as u64)))) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), val, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((352 as i32)) as u32);
    val = ((((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).last_str_outroi) as u64)) & ((1023 as u64)))) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), val, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((312 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), (0 as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 1573
unsafe extern "C" fn ad4_ipc_suspend_setup_ipcr(mut dspp: *mut sde_hw_dspp, mut cfg: *mut sde_ad_hw_cfg) -> i32 {
    ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).state = (((3 as i32)) as u32);
    (0 as i32);
    return (0 as i32);
}

// source line 1581
unsafe extern "C" fn ad4_ipc_reset_setup_ipcr(mut dspp: *mut sde_hw_dspp, mut cfg: *mut sde_ad_hw_cfg) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut in_str: u32 = (0 as u32);
    let mut out_str: u32 = (0 as u32);
    let mut i: u32 = (0 as u32);
    let mut hw_lm: *mut sde_hw_mixer = (((*((*(cfg)).hw_cfg)).mixer_info) as *mut sde_hw_mixer);
    if (((((*((*(cfg)).hw_cfg)).num_of_mixers) == ((((2 as i32)) as u32)))) && ((((((*(hw_lm)).cfg).right_mixer) as i32)) != 0)) {
        {
            i = (((1 as i32)) as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((5 as i32)) as u32)))) { break '__kf_loop_1; }
                if ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset((i) as isize))).is_master {
                    in_str = ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset((i) as isize))).last_str_inroi;
                    out_str = ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset((i) as isize))).last_str_outroi;
                    break '__kf_loop_1;
                }
            }
        }
    } else {
        in_str = ((sde_reg_read((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add((((76 as i32)) as u32))))) as u32);
        out_str = ((sde_reg_read((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add((((80 as i32)) as u32))))) as u32);
        (0 as i32);
    }
    if ((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).frame_count) == ((((2 as i32)) as u32))) {
        ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).state = (((2 as i32)) as u32);
        (0 as i32);
        ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).last_str_inroi = in_str;
        ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).last_str_outroi = out_str;
        ret = ad4_cfg_ipc_reset(dspp, cfg);
        if (ret) != 0 {
            return ret;
        }
    } else {
        { let __lp = ((&raw mut ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).frame_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    return (0 as i32);
}

// source line 1627
unsafe extern "C" fn ad4_cfg_ipc_reset(mut dspp: *mut sde_hw_dspp, mut cfg: *mut sde_ad_hw_cfg) -> i32 {
    let mut blk_offset: u32 = 0 as u32;
    let mut val: u32 = (0 as u32);
    blk_offset = (((52 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).tf_ctrl, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    blk_offset = (((312 as i32)) as u32);
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).vc_control_0, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    if ((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).cached_als) != ((!((0 as u64))))) {
        sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add((((40 as i32)) as u32))), ((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).cached_als) as u32), ((b"dspp->cap->sblk->ad.base + 0x28\0".as_ptr()) as *const u8));
        ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).last_als = ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).cached_als;
        ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).cached_als = (!((0 as u64)));
    }
    if ((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).cached_bl) != ((!((0 as u64))))) {
        sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add((((44 as i32)) as u32))), ((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).cached_bl) as u32), ((b"dspp->cap->sblk->ad.base + 0x2c\0".as_ptr()) as *const u8));
        ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).last_bl = ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).cached_bl;
        ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).cached_bl = (!((0 as u64)));
    }
    if ((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).cached_assertive) != ((((((!((0 as u32)))) as u8)) as u32))) {
        sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add((((48 as i32)) as u32))), ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).cached_assertive, ((b"dspp->cap->sblk->ad.base + 0x30\0".as_ptr()) as *const u8));
        ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).last_assertive = ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).cached_assertive;
        ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).cached_assertive = (((((!((0 as u32)))) as u8)) as u32);
    }
    if (((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).cached_roi_cfg).h_start) != ((!((0 as u32))))) {
        blk_offset = (((24 as i32)) as u32);
        val = (((((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).cached_roi_cfg).h_end) as u64)) & ((65535 as u64)))) as u32);
        { let __old = val; let __nv = (__old | ((((((((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).cached_roi_cfg).h_start) as u64)) & ((65535 as u64)))) << (((16 as i32)) as u32))) as u32))); val = __nv; __nv };
        sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), val, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
        { let __old = blk_offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); blk_offset = __nv; __nv };
        val = (((((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).cached_roi_cfg).v_end) as u64)) & ((65535 as u64)))) as u32);
        { let __old = val; let __nv = (__old | ((((((((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).cached_roi_cfg).v_start) as u64)) & ((65535 as u64)))) << (((16 as i32)) as u32))) as u32))); val = __nv; __nv };
        sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), val, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
        blk_offset = (((64 as i32)) as u32);
        val = (((((((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).cached_roi_cfg).f_in) as u64)) & ((65535 as u64)))) << (((16 as i32)) as u32))) as u32);
        { let __old = val; let __nv = (__old | ((((((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).cached_roi_cfg).f_out) as u64)) & ((65535 as u64)))) as u32))); val = __nv; __nv };
        sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), val, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
        ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).last_roi_cfg = ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).cached_roi_cfg;
        (((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).cached_roi_cfg).h_start = (!((0 as u32)));
        (((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).cached_roi_cfg).h_end = (!((0 as u32)));
        (((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).cached_roi_cfg).v_start = (!((0 as u32)));
        (((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).cached_roi_cfg).v_end = (!((0 as u32)));
        (((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).cached_roi_cfg).f_in = (!((0 as u32)));
        (((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).cached_roi_cfg).f_out = (!((0 as u32)));
    }
    return (0 as i32);
}

// source line 1698
unsafe extern "C" fn ad4_ipc_reset_setup_startup(mut dspp: *mut sde_hw_dspp, mut cfg: *mut sde_ad_hw_cfg) -> i32 {
    let mut blk_offset: u32 = 0 as u32;
    if ((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).frame_count) == ((((2 as i32)) as u32))) {
        ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).state = (((2 as i32)) as u32);
        (0 as i32);
        blk_offset = (((316 as i32)) as u32);
        sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).irdx_control_0, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
        blk_offset = (((48 as i32)) as u32);
        sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).last_assertive, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
        blk_offset = (((52 as i32)) as u32);
        sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).tf_ctrl, ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    } else {
        { let __lp = ((&raw mut ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).frame_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    return (0 as i32);
}

// source line 1727
unsafe extern "C" fn ad4_strength_setup(mut dspp: *mut sde_hw_dspp, mut cfg: *mut sde_ad_hw_cfg) -> i32 {
    let mut in_str: u64 = (0 as u64);
    let mut out_str: u64 = (0 as u64);
    let mut val: u64 = 0 as u64;
    let mut blk_offset: u32 = (((348 as i32)) as u32);
    let mut str_cfg: *mut drm_msm_ad4_manual_str_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_ad4_manual_str_cfg);
    if ((!((*((*(cfg)).hw_cfg)).payload).is_null()) && ((((((*((*(cfg)).hw_cfg)).len) as u64)) != ((8u64))))) {
        __drm_err(((b"invalid sz param exp %zd given %d cfg %pK\n\0".as_ptr()) as *const u8), (8u64), (*((*(cfg)).hw_cfg)).len, (*((*(cfg)).hw_cfg)).payload);
        return ((22 as i32)).wrapping_neg();
    }
    if !((*((*(cfg)).hw_cfg)).payload).is_null() {
        str_cfg = (((*((*(cfg)).hw_cfg)).payload) as *mut drm_msm_ad4_manual_str_cfg);
        in_str = (((*(str_cfg)).in_str) as u64);
        out_str = (((*(str_cfg)).out_str) as u64);
    }
    { let __lp = ((&raw mut ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((128 as u32))); *__lp = __nv; __nv };
    val = ((in_str) & ((1023 as u64)));
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), ((val) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    { let __old = blk_offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); blk_offset = __nv; __nv };
    val = ((out_str) & ((1023 as u64)));
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).ad).base).wrapping_add(blk_offset)), ((val) as u32), ((b"dspp->cap->sblk->ad.base + blk_offset\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 1760
unsafe extern "C" fn ad4_strength_setup_idle(mut dspp: *mut sde_hw_dspp, mut cfg: *mut sde_ad_hw_cfg) -> i32 {
    let mut ret: i32 = ad4_strength_setup(dspp, cfg);
    if (ret) != 0 {
        return ret;
    }
    if (((((((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask) & ((2 as u32)))) != 0) && ((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask) & ((4 as u32)))) != 0))) && ((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask) & ((1 as u32)))) != 0))) && ((((((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask) & ((8 as u32)))) | (((((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).completed_ops_mask) & ((128 as u32)))))) != 0)) {
        ad4_mode_setup(dspp, ((*((((&raw mut (info))) as *mut ad4_info)).wrapping_offset(((*(dspp)).idx) as isize))).mode);
    }
    return (0 as i32);
}

