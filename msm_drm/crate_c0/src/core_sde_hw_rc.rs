// ===========================================================================
// LAYER 1: Module Core Logic — sde_hw_rc
// Source: qcom/opensource/display-drivers/msm/sde/sde_hw_rc.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 16
#[inline(always)]
unsafe extern "C" fn _sde_hw_rc_reg_write(mut hw_dspp: *mut sde_hw_dspp, mut offset: i32, mut value: u32) {
    let mut address: u32 = ((((*((*((*(hw_dspp)).cap)).sblk)).rc).base).wrapping_add(((offset) as u32)));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"rc:%u, address:0x%08X, value:0x%08X\n\0".as_ptr()) as *const u8), ((*((*((*(hw_dspp)).cap)).sblk)).rc).idx, ((((*(hw_dspp)).hw).blk_off).wrapping_add(address)), value);
        } else {
            (0 as i32);
        }
    }
    sde_reg_write((((&raw mut (*(hw_dspp)).hw)) as *mut sde_hw_blk_reg_map), address, value, ((b"address\0".as_ptr()) as *const u8));
}

// source line 30
unsafe extern "C" fn _sde_hw_rc_program_enable_bits(mut hw_dspp: *mut sde_hw_dspp, mut rc_mask_cfg: *mut drm_msm_rc_mask_cfg, mut param_a: u32, mut param_b: u32, mut param_r: u32, mut merge_mode: i32, mut rc_roi: *mut sde_rect) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut val: u32 = (0 as u32);
    let mut param_c: u32 = (0 as u32);
    let mut rc_merge_mode: u32 = (0 as u32);
    let mut ystart: u32 = (0 as u32);
    let mut flags: u64 = (0 as u64);
    let mut mask_w: u64 = (0 as u64);
    let mut mask_h: u64 = (0 as u64);
    let mut r1_valid: bool = ((0 as i32)) != 0;
    let mut r2_valid: bool = ((0 as i32)) != 0;
    let mut pu_in_r1: bool = ((0 as i32)) != 0;
    let mut pu_in_r2: bool = ((0 as i32)) != 0;
    let mut r1_enable: bool = ((0 as i32)) != 0;
    let mut r2_enable: bool = ((0 as i32)) != 0;
    if (((((!(!(hw_dspp).is_null()))) || ((!(!(rc_mask_cfg).is_null()))))) || ((!(!(rc_roi).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arguments\n\0".as_ptr()) as *const u8), ((b"_sde_hw_rc_program_enable_bits\0".as_ptr()) as *const u8), (47 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    rc = _sde_hw_rc_get_enable_bits(param_a, param_b, (((&raw mut (param_c))) as *mut u32), ((merge_mode) as u32), (((&raw mut (rc_merge_mode))) as *mut u32));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid enable bits, rc:%d\n\0".as_ptr()) as *const u8), ((b"_sde_hw_rc_program_enable_bits\0".as_ptr()) as *const u8), (54 as i32), rc) };
        return rc;
    }
    flags = (*(rc_mask_cfg)).flags;
    mask_w = (((*(rc_mask_cfg)).width) as u64);
    mask_h = (((*(rc_mask_cfg)).height) as u64);
    r1_valid = ((((flags) & ((((30 as i32)) as u64)))) != ((((30 as i32)) as u64)));
    r2_valid = ((((flags) & ((((480 as i32)) as u64)))) != ((((480 as i32)) as u64)));
    pu_in_r1 = ((((param_r) == ((((1 as i32)) as u32)))) || (((param_r) == ((((3 as i32)) as u32)))));
    pu_in_r2 = ((((param_r) == ((((2 as i32)) as u32)))) || (((param_r) == ((((3 as i32)) as u32)))));
    r1_enable = (((((r1_valid) as i32)) != 0) && ((((pu_in_r1) as i32)) != 0));
    r2_enable = (((((r2_valid) as i32)) != 0) && ((((pu_in_r2) as i32)) != 0));
    if r1_enable {
        { let __old = val; let __nv = (__old | ((((1 as u64)) as u32))); val = __nv; __nv };
    }
    if r2_enable {
        { let __old = val; let __nv = (__old | ((((16 as u64)) as u32))); val = __nv; __nv };
    }
    if (((((r1_enable) as i32)) != 0) && (((((((*(rc_roi)).y) as i32)) != 0) || ((((((((((*(rc_roi)).y) as i32)).wrapping_add((((*(rc_roi)).h) as i32)))) as u32)) < ((*(rc_mask_cfg)).cfg_param_01)))))) {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_hw_rc_program_enable_bits\0".as_ptr()) as *const u8), (78 as i32), ((-1i128) as i32), (4369 as i32), ((*((*((*(hw_dspp)).cap)).sblk)).rc).idx, ((r1_enable) as i32), (((*(rc_roi)).y) as i32), (((*(rc_roi)).h) as i32), (*(rc_mask_cfg)).cfg_param_01, (3235823343 as u32));
        return ((22 as i32)).wrapping_neg();
    }
    if (((((r2_enable) as i32)) != 0) && ((((((((((((*(rc_roi)).y) as i32)).wrapping_add((((*(rc_roi)).h) as i32)))) as u64)) != (mask_h))) || ((((((*(rc_roi)).y) as u32)) > ((*(rc_mask_cfg)).cfg_param_02)))))) {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_hw_rc_program_enable_bits\0".as_ptr()) as *const u8), (86 as i32), ((-1i128) as i32), (8738 as i32), ((*((*((*(hw_dspp)).cap)).sblk)).rc).idx, ((r2_enable) as i32), (((*(rc_roi)).y) as i32), (((*(rc_roi)).h) as i32), mask_h, (*(rc_mask_cfg)).cfg_param_02, (3235823343 as u32));
        return ((22 as i32)).wrapping_neg();
    }
    ystart = (((*(rc_roi)).y) as u32);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"idx:%d w:%llu h:%lld flags:%llx, R1:%d, R2:%d, PU R1:%d, PU R2:%d, Y_START:%d\n\0".as_ptr()) as *const u8), ((*((*((*(hw_dspp)).cap)).sblk)).rc).idx, mask_w, mask_h, flags, ((r1_valid) as i32), ((r2_valid) as i32), ((pu_in_r1) as i32), ((pu_in_r2) as i32), ystart);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_hw_rc_program_enable_bits\0".as_ptr()) as *const u8), (96 as i32), ((-1i128) as i32), ((*((*((*(hw_dspp)).cap)).sblk)).rc).idx, mask_w, mask_h, flags, ((r1_valid) as i32), ((r2_valid) as i32), ((pu_in_r1) as i32), ((pu_in_r2) as i32), ystart, (3235823343 as u32));
    { let __old = val; let __nv = (__old | (param_c)); val = __nv; __nv };
    _sde_hw_rc_reg_write(hw_dspp, (4 as i32), val);
    _sde_hw_rc_reg_write(hw_dspp, (52 as i32), ystart);
    _sde_hw_rc_reg_write(hw_dspp, (36 as i32), rc_merge_mode);
    return rc;
}

// source line 106
unsafe extern "C" fn _sde_hw_rc_program_roi(mut hw_dspp: *mut sde_hw_dspp, mut rc_mask_cfg: *mut drm_msm_rc_mask_cfg, mut merge_mode: i32, mut rc_roi: *mut sde_rect) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut val2: u32 = (0 as u32);
    let mut val3: u32 = (0 as u32);
    let mut val4: u32 = (0 as u32);
    let mut param_r: u32 = (0 as u32);
    let mut param_a: u32 = (((2 as i32)) as u32);
    let mut param_b: u32 = (0 as u32);
    if (((((!(!(hw_dspp).is_null()))) || ((!(!(rc_mask_cfg).is_null()))))) || ((!(!(rc_roi).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arguments\n\0".as_ptr()) as *const u8), ((b"_sde_hw_rc_program_roi\0".as_ptr()) as *const u8), (119 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    rc = _sde_hw_rc_get_param_rb(((rc_mask_cfg) as *const drm_msm_rc_mask_cfg), ((rc_roi) as *const sde_rect), (((&raw mut (param_r))) as *mut u32), (((&raw mut (param_b))) as *mut u32));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid rc roi, rc:%d\n\0".as_ptr()) as *const u8), ((b"_sde_hw_rc_program_roi\0".as_ptr()) as *const u8), (126 as i32), rc) };
        return rc;
    }
    param_a = (*(rc_mask_cfg)).cfg_param_03;
    rc = _sde_hw_rc_program_enable_bits(hw_dspp, rc_mask_cfg, param_a, param_b, param_r, merge_mode, rc_roi);
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to program enable bits, rc:%d\n\0".as_ptr()) as *const u8), ((b"_sde_hw_rc_program_roi\0".as_ptr()) as *const u8), (134 as i32), rc) };
        return rc;
    }
    val2 = (((((*(rc_mask_cfg)).cfg_param_01) & ((((65535 as i32)) as u32)))) | ((((((*(rc_mask_cfg)).cfg_param_02) << (((16 as i32)) as u32))) & ((4294901760 as u32)))));
    if ((param_a) == ((((4 as i32)) as u32))) {
        val3 = (((*((((&raw mut (*(rc_mask_cfg)).cfg_param_04)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) | ((((*((((&raw mut (*(rc_mask_cfg)).cfg_param_04)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) << (((16 as i32)) as u32))));
        val4 = (((*((((&raw mut (*(rc_mask_cfg)).cfg_param_04)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) | ((((*((((&raw mut (*(rc_mask_cfg)).cfg_param_04)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) << (((16 as i32)) as u32))));
    } else {
        if ((param_a) == ((((2 as i32)) as u32))) {
            val3 = (*((((&raw mut (*(rc_mask_cfg)).cfg_param_04)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
            val4 = (*((((&raw mut (*(rc_mask_cfg)).cfg_param_04)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
        }
    }
    _sde_hw_rc_reg_write(hw_dspp, (8 as i32), val2);
    _sde_hw_rc_reg_write(hw_dspp, (12 as i32), val3);
    _sde_hw_rc_reg_write(hw_dspp, (16 as i32), val4);
    return (0 as i32);
}

// source line 157
unsafe extern "C" fn _sde_hw_rc_program_data_offset(mut hw_dspp: *mut sde_hw_dspp, mut rc_mask_cfg: *mut drm_msm_rc_mask_cfg) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut val5: u32 = (0 as u32);
    let mut val6: u32 = (0 as u32);
    let mut val7: u32 = (0 as u32);
    let mut val8: u32 = (0 as u32);
    let mut cfg_param_07: u32 = 0 as u32;
    if (((!(!(hw_dspp).is_null()))) || ((!(!(rc_mask_cfg).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arguments\n\0".as_ptr()) as *const u8), ((b"_sde_hw_rc_program_data_offset\0".as_ptr()) as *const u8), (166 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    cfg_param_07 = (((*(rc_mask_cfg)).cfg_param_07) as u32);
    if (((*(rc_mask_cfg)).cfg_param_03) == ((((4 as i32)) as u32))) {
        val5 = (((((*((((&raw mut (*(rc_mask_cfg)).cfg_param_05)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))).wrapping_add(cfg_param_07))) | ((((((*((((&raw mut (*(rc_mask_cfg)).cfg_param_05)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))).wrapping_add(cfg_param_07))) << (((16 as i32)) as u32))));
        val6 = (((((*((((&raw mut (*(rc_mask_cfg)).cfg_param_05)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))).wrapping_add(cfg_param_07))) | ((((((*((((&raw mut (*(rc_mask_cfg)).cfg_param_05)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))).wrapping_add(cfg_param_07))) << (((16 as i32)) as u32))));
        val7 = (((((*((((&raw mut (*(rc_mask_cfg)).cfg_param_06)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))).wrapping_add(cfg_param_07))) | ((((((*((((&raw mut (*(rc_mask_cfg)).cfg_param_06)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))).wrapping_add(cfg_param_07))) << (((16 as i32)) as u32))));
        val8 = (((((*((((&raw mut (*(rc_mask_cfg)).cfg_param_06)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))).wrapping_add(cfg_param_07))) | ((((((*((((&raw mut (*(rc_mask_cfg)).cfg_param_06)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))).wrapping_add(cfg_param_07))) << (((16 as i32)) as u32))));
    } else {
        if (((*(rc_mask_cfg)).cfg_param_03) == ((((2 as i32)) as u32))) {
            val5 = (((*((((&raw mut (*(rc_mask_cfg)).cfg_param_05)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))).wrapping_add(cfg_param_07));
            val6 = (((*((((&raw mut (*(rc_mask_cfg)).cfg_param_05)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))).wrapping_add(cfg_param_07));
            val7 = (((*((((&raw mut (*(rc_mask_cfg)).cfg_param_06)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))).wrapping_add(cfg_param_07));
            val8 = (((*((((&raw mut (*(rc_mask_cfg)).cfg_param_06)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))).wrapping_add(cfg_param_07));
        }
    }
    _sde_hw_rc_reg_write(hw_dspp, (20 as i32), val5);
    _sde_hw_rc_reg_write(hw_dspp, (24 as i32), val6);
    _sde_hw_rc_reg_write(hw_dspp, (28 as i32), val7);
    _sde_hw_rc_reg_write(hw_dspp, (32 as i32), val8);
    return rc;
}

// source line 199
unsafe extern "C" fn sde_hw_rc_check_mask_cfg(mut hw_dspp: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut rc_mask_cfg: *mut drm_msm_rc_mask_cfg) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: u32 = (0 as u32);
    let mut panel_width: u32 = 0 as u32;
    let mut panel_height: u32 = 0 as u32;
    let mut half_panel_width: u32 = 0 as u32;
    let mut mem_total_size: u32 = 0 as u32;
    let mut min_region_width: u32 = 0 as u32;
    let mut flags: u64 = 0 as u64;
    let mut cfg_param_01: u32 = 0 as u32;
    let mut cfg_param_02: u32 = 0 as u32;
    let mut cfg_param_03: u32 = 0 as u32;
    let mut cfg_param_07: u32 = 0 as u32;
    let mut cfg_param_08: u32 = 0 as u32;
    let mut cfg_param_04: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut cfg_param_05: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut cfg_param_06: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut mask_width: u32 = 0 as u32;
    let mut mask_height: u32 = 0 as u32;
    let mut r1_enable: bool = false;
    let mut r2_enable: bool = false;
    if (((((!(!(hw_dspp).is_null()))) || ((!(!(hw_cfg).is_null()))))) || ((!(!(rc_mask_cfg).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arguments\n\0".as_ptr()) as *const u8), ((b"sde_hw_rc_check_mask_cfg\0".as_ptr()) as *const u8), (216 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    flags = (*(rc_mask_cfg)).flags;
    cfg_param_01 = (*(rc_mask_cfg)).cfg_param_01;
    cfg_param_02 = (*(rc_mask_cfg)).cfg_param_02;
    cfg_param_03 = (*(rc_mask_cfg)).cfg_param_03;
    cfg_param_04 = (((&raw mut (*(rc_mask_cfg)).cfg_param_04)) as *mut u32);
    cfg_param_05 = (((&raw mut (*(rc_mask_cfg)).cfg_param_05)) as *mut u32);
    cfg_param_06 = (((&raw mut (*(rc_mask_cfg)).cfg_param_06)) as *mut u32);
    cfg_param_07 = (((*(rc_mask_cfg)).cfg_param_07) as u32);
    cfg_param_08 = (*(rc_mask_cfg)).cfg_param_08;
    mask_width = (*(rc_mask_cfg)).width;
    mask_height = (*(rc_mask_cfg)).height;
    r1_enable = ((((flags) & ((((30 as i32)) as u64)))) != ((((30 as i32)) as u64)));
    r2_enable = ((((flags) & ((((480 as i32)) as u64)))) != ((((480 as i32)) as u64)));
    mem_total_size = ((*((*((*(hw_dspp)).cap)).sblk)).rc).mem_total_size;
    min_region_width = ((*((*((*(hw_dspp)).cap)).sblk)).rc).min_region_width;
    panel_width = (*(hw_cfg)).panel_width;
    panel_height = (*(hw_cfg)).panel_height;
    half_panel_width = (({ let __a: u32 = panel_width; let __b: u32 = cfg_param_03; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((2 as i32)) as u32)));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_hw_rc_check_mask_cfg\0".as_ptr()) as *const u8), (241 as i32), ((-1i128) as i32), ((*((*((*(hw_dspp)).cap)).sblk)).rc).idx, mask_width, mask_height, panel_width, panel_height, half_panel_width, (3235823343 as u32));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_hw_rc_check_mask_cfg\0".as_ptr()) as *const u8), (243 as i32), ((-1i128) as i32), ((*((*((*(hw_dspp)).cap)).sblk)).rc).idx, flags, cfg_param_01, cfg_param_02, cfg_param_03, cfg_param_04, cfg_param_05, cfg_param_06, cfg_param_07, cfg_param_08, (3235823343 as u32));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_hw_rc_check_mask_cfg\0".as_ptr()) as *const u8), (244 as i32), ((-1i128) as i32), ((*((*((*(hw_dspp)).cap)).sblk)).rc).idx, ((r1_enable) as i32), ((r2_enable) as i32), mem_total_size, min_region_width, (3235823343 as u32));
    if ((((mask_width) != (panel_width))) || (((mask_height) != (panel_height)))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]RC mask Layer: w %d h %d panel: w %d h %d mismatch\n\0".as_ptr()) as *const u8), ((b"sde_hw_rc_check_mask_cfg\0".as_ptr()) as *const u8), (248 as i32), mask_width, mask_height, panel_width, panel_height) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((cfg_param_07) > (mem_total_size)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid cfg_param_07:%d\n\0".as_ptr()) as *const u8), ((b"sde_hw_rc_check_mask_cfg\0".as_ptr()) as *const u8), (253 as i32), cfg_param_07) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((cfg_param_08) > ((((2720 as i32)) as u32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid cfg_param_08:%d\n\0".as_ptr()) as *const u8), ((b"sde_hw_rc_check_mask_cfg\0".as_ptr()) as *const u8), (258 as i32), cfg_param_08) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((cfg_param_07).wrapping_add(cfg_param_08))) > (mem_total_size)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid cfg_param_08:%d, cfg_param_07:%d, max:%u\n\0".as_ptr()) as *const u8), ((b"sde_hw_rc_check_mask_cfg\0".as_ptr()) as *const u8), (264 as i32), cfg_param_08, cfg_param_07, mem_total_size) };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((((cfg_param_03) == ((((4 as i32)) as u32)))) || (((cfg_param_03) == ((((2 as i32)) as u32))))))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid cfg_param_03:%d\n\0".as_ptr()) as *const u8), ((b"sde_hw_rc_check_mask_cfg\0".as_ptr()) as *const u8), (269 as i32), cfg_param_03) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (cfg_param_03))) { break '__kf_loop_1; }
            if (((*(cfg_param_04).wrapping_offset((i) as isize))) < (min_region_width)) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid cfg_param_04[%d]:%d\n\0".as_ptr()) as *const u8), ((b"sde_hw_rc_check_mask_cfg\0".as_ptr()) as *const u8), (276 as i32), i, (*(cfg_param_04).wrapping_offset((i) as isize))) };
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = __old.wrapping_add((((2 as i32)) as u32)); i = __nv; __nv }; }
            if !(((i) < (cfg_param_03))) { break '__kf_loop_2; }
            if (((((*(cfg_param_04).wrapping_offset((i) as isize))).wrapping_add((*(cfg_param_04).wrapping_offset((((i).wrapping_add((((1 as i32)) as u32)))) as isize))))) != (half_panel_width)) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid ratio [%d]:%d, [%d]:%d, %d\n\0".as_ptr()) as *const u8), ((b"sde_hw_rc_check_mask_cfg\0".as_ptr()) as *const u8), (285 as i32), i, (*(cfg_param_04).wrapping_offset((i) as isize)), ((i).wrapping_add((((1 as i32)) as u32))), (*(cfg_param_04).wrapping_offset((((i).wrapping_add((((1 as i32)) as u32)))) as isize)), half_panel_width) };
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    if (((((r1_enable) as i32)) != 0) && ((((r2_enable) as i32)) != 0)) {
        if ((cfg_param_01) > (cfg_param_02)) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid cfg_param_01:%d, cfg_param_02:%d\n\0".as_ptr()) as *const u8), ((b"sde_hw_rc_check_mask_cfg\0".as_ptr()) as *const u8), (293 as i32), cfg_param_01, cfg_param_02) };
            return ((22 as i32)).wrapping_neg();
        }
    } else {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"R1 or R2 disabled, skip overlap check\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
    }
    if r1_enable {
        if ((cfg_param_01) < ((((1 as i32)) as u32))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid min cfg_param_01:%d\n\0".as_ptr()) as *const u8), ((b"sde_hw_rc_check_mask_cfg\0".as_ptr()) as *const u8), (303 as i32), cfg_param_01) };
            return ((22 as i32)).wrapping_neg();
        }
        {
            i = (0 as u32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((cfg_param_03).wrapping_sub((((1 as i32)) as u32)))))) { break '__kf_loop_3; }
                if (((*(cfg_param_05).wrapping_offset((i) as isize))) >= ((*(cfg_param_05).wrapping_offset((((i).wrapping_add((((1 as i32)) as u32)))) as isize)))) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid cfg_param_05 %d, %d\n\0".as_ptr()) as *const u8), ((b"sde_hw_rc_check_mask_cfg\0".as_ptr()) as *const u8), (311 as i32), (*(cfg_param_05).wrapping_offset((i) as isize)), (*(cfg_param_05).wrapping_offset((((i).wrapping_add((((1 as i32)) as u32)))) as isize))) };
                    return ((22 as i32)).wrapping_neg();
                }
            }
        }
        {
            i = (0 as u32);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (cfg_param_03))) { break '__kf_loop_4; }
                if (((*(cfg_param_05).wrapping_offset((i) as isize))) > ((((2720 as i32)) as u32))) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid cfg_param_05[%d]:%d\n\0".as_ptr()) as *const u8), ((b"sde_hw_rc_check_mask_cfg\0".as_ptr()) as *const u8), (319 as i32), i, (*(cfg_param_05).wrapping_offset((i) as isize))) };
                    return ((22 as i32)).wrapping_neg();
                }
            }
        }
    } else {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"R1 is disabled, skip parameter checks\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
    }
    if r2_enable {
        if (((((*(hw_cfg)).panel_height).wrapping_sub(cfg_param_02))) < ((((1 as i32)) as u32))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid max cfg_param_02:%d, panel_height:%d\n\0".as_ptr()) as *const u8), ((b"sde_hw_rc_check_mask_cfg\0".as_ptr()) as *const u8), (331 as i32), cfg_param_02, (*(hw_cfg)).panel_height) };
            return ((22 as i32)).wrapping_neg();
        }
        {
            i = (0 as u32);
            let mut __kf_first_5: bool = true;
            '__kf_loop_5: loop {
                if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((cfg_param_03).wrapping_sub((((1 as i32)) as u32)))))) { break '__kf_loop_5; }
                if (((*(cfg_param_06).wrapping_offset((i) as isize))) >= ((*(cfg_param_06).wrapping_offset((((i).wrapping_add((((1 as i32)) as u32)))) as isize)))) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid cfg_param_06 %d, %d\n\0".as_ptr()) as *const u8), ((b"sde_hw_rc_check_mask_cfg\0".as_ptr()) as *const u8), (339 as i32), (*(cfg_param_06).wrapping_offset((i) as isize)), (*(cfg_param_06).wrapping_offset((((i).wrapping_add((((1 as i32)) as u32)))) as isize))) };
                    return ((22 as i32)).wrapping_neg();
                }
            }
        }
        {
            i = (0 as u32);
            let mut __kf_first_6: bool = true;
            '__kf_loop_6: loop {
                if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (cfg_param_03))) { break '__kf_loop_6; }
                if (((*(cfg_param_06).wrapping_offset((i) as isize))) > ((((2720 as i32)) as u32))) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid cfg_param_06[%d]:%d\n\0".as_ptr()) as *const u8), ((b"sde_hw_rc_check_mask_cfg\0".as_ptr()) as *const u8), (347 as i32), i, (*(cfg_param_06).wrapping_offset((i) as isize))) };
                    return ((22 as i32)).wrapping_neg();
                }
            }
        }
    } else {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"R2 is disabled, skip parameter checks\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
    }
    return rc;
}

// source line 359
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_rc_check_mask(mut hw_dspp: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut rc_mask_cfg: *mut drm_msm_rc_mask_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_rc_mask_cfg);
    if (((!(!(hw_dspp).is_null()))) || ((!(!(hw_cfg).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arguments\n\0".as_ptr()) as *const u8), ((b"sde_hw_rc_check_mask\0".as_ptr()) as *const u8), (366 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(hw_cfg)).len) == ((0 as u32)))) && ((((*(hw_cfg)).payload) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"RC feature disabled, skip mask checks\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_hw_rc_check_mask\0".as_ptr()) as *const u8), (372 as i32), ((-1i128) as i32), ((*((*((*(hw_dspp)).cap)).sblk)).rc).idx, (3235823343 as u32));
        return (0 as i32);
    }
    if (((((((*(hw_cfg)).len) as u64)) != ((21856u64)))) || ((!(!((*(hw_cfg)).payload).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid payload len %d exp %zd\n\0".as_ptr()) as *const u8), ((b"sde_hw_rc_check_mask\0".as_ptr()) as *const u8), (379 as i32), (*(hw_cfg)).len, (21856u64)) };
        return ((22 as i32)).wrapping_neg();
    }
    rc_mask_cfg = (((*(hw_cfg)).payload) as *mut drm_msm_rc_mask_cfg);
    if (((((((*(hw_cfg)).num_of_mixers) != ((((1 as i32)) as u32)))) && ((((*(hw_cfg)).num_of_mixers) != ((((2 as i32)) as u32)))))) && ((((*(hw_cfg)).num_of_mixers) != ((((4 as i32)) as u32))))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid number of mixers:%d\n\0".as_ptr()) as *const u8), ((b"sde_hw_rc_check_mask\0".as_ptr()) as *const u8), (387 as i32), (*(hw_cfg)).num_of_mixers) };
        return ((22 as i32)).wrapping_neg();
    }
    rc = sde_hw_rc_check_mask_cfg(hw_dspp, hw_cfg, rc_mask_cfg);
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid rc mask configuration, rc:%d\n\0".as_ptr()) as *const u8), ((b"sde_hw_rc_check_mask\0".as_ptr()) as *const u8), (393 as i32), rc) };
        return rc;
    }
    return (0 as i32);
}

// source line 400
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_rc_check_pu_roi(mut hw_dspp: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut roi_list: *mut msm_roi_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_roi_list);
    let mut empty_roi_list: msm_roi_list = core::mem::zeroed::<msm_roi_list>();
    let mut rc_roi: sde_rect = core::mem::zeroed::<sde_rect>();
    let mut merged_roi: sde_rect = core::mem::zeroed::<sde_rect>();
    let mut rc_mask_cfg: *mut drm_msm_rc_mask_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_rc_mask_cfg);
    let mut param_r: u32 = (0 as u32);
    let mut param_b: u32 = (0 as u32);
    if (((!(!(hw_dspp).is_null()))) || ((!(!(hw_cfg).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arguments\n\0".as_ptr()) as *const u8), ((b"sde_hw_rc_check_pu_roi\0".as_ptr()) as *const u8), (412 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(hw_cfg)).len) as u64)) != ((72u64))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid payload size\n\0".as_ptr()) as *const u8), ((b"sde_hw_rc_check_pu_roi\0".as_ptr()) as *const u8), (417 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    roi_list = (((*(hw_cfg)).payload) as *mut msm_roi_list);
    if (!(!(roi_list).is_null())) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"full frame update\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        memset((((((&raw mut (empty_roi_list))) as *mut msm_roi_list)) as *mut core::ffi::c_void), (0 as i32), (72u64));
        roi_list = (((&raw mut (empty_roi_list))) as *mut msm_roi_list);
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_hw_rc_check_pu_roi\0".as_ptr()) as *const u8), (426 as i32), ((-1i128) as i32), ((*((*((*(hw_dspp)).cap)).sblk)).rc).idx, (3235823343 as u32));
    }
    rc_mask_cfg = ((*(hw_dspp)).rc_state).last_rc_mask_cfg;
    if (((!(!(rc_mask_cfg).is_null()))) || ((!(((*(rc_mask_cfg)).cfg_param_03) != 0)))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"no previous rc mask programmed\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_hw_rc_check_pu_roi\0".as_ptr()) as *const u8), (434 as i32), ((-1i128) as i32), ((*((*((*(hw_dspp)).cap)).sblk)).rc).idx, (3235823343 as u32));
        return (1 as i32);
    }
    rc = sde_hw_rc_check_mask_cfg(hw_dspp, hw_cfg, rc_mask_cfg);
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid rc mask configuration, rc:%d\n\0".as_ptr()) as *const u8), ((b"sde_hw_rc_check_pu_roi\0".as_ptr()) as *const u8), (440 as i32), rc) };
        return rc;
    }
    sde_kms_rect_merge_rectangles(((roi_list) as *const msm_roi_list), (((&raw mut (merged_roi))) as *mut sde_rect));
    rc = _sde_hw_rc_get_ajusted_roi(((hw_cfg) as *const sde_hw_cp_cfg), (((((&raw mut (merged_roi))) as *mut sde_rect)) as *const sde_rect), (((&raw mut (rc_roi))) as *mut sde_rect));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to get adjusted roi, rc:%d\n\0".as_ptr()) as *const u8), ((b"sde_hw_rc_check_pu_roi\0".as_ptr()) as *const u8), (447 as i32), rc) };
        return rc;
    }
    rc = _sde_hw_rc_get_param_rb(((rc_mask_cfg) as *const drm_msm_rc_mask_cfg), (((((&raw mut (rc_roi))) as *mut sde_rect)) as *const sde_rect), (((&raw mut (param_r))) as *mut u32), (((&raw mut (param_b))) as *mut u32));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid rc roi, rc:%d\n\0".as_ptr()) as *const u8), ((b"sde_hw_rc_check_pu_roi\0".as_ptr()) as *const u8), (454 as i32), rc) };
        return rc;
    }
    return (0 as i32);
}

// source line 461
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_rc_setup_pu_roi(mut hw_dspp: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut roi_list: *mut msm_roi_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_roi_list);
    let mut empty_roi_list: msm_roi_list = core::mem::zeroed::<msm_roi_list>();
    let mut rc_roi: sde_rect = core::mem::zeroed::<sde_rect>();
    let mut merged_roi: sde_rect = core::mem::zeroed::<sde_rect>();
    let mut rc_mask_cfg: *mut drm_msm_rc_mask_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_rc_mask_cfg);
    let mut param_r: u32 = (0 as u32);
    let mut param_a: u32 = (((2 as i32)) as u32);
    let mut param_b: u32 = (0 as u32);
    let mut merge_mode: u32 = (0 as u32);
    if (((!(!(hw_dspp).is_null()))) || ((!(!(hw_cfg).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arguments\n\0".as_ptr()) as *const u8), ((b"sde_hw_rc_setup_pu_roi\0".as_ptr()) as *const u8), (475 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(hw_cfg)).len) as u64)) != ((72u64))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid payload size\n\0".as_ptr()) as *const u8), ((b"sde_hw_rc_setup_pu_roi\0".as_ptr()) as *const u8), (480 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    roi_list = (((*(hw_cfg)).payload) as *mut msm_roi_list);
    if (!(!(roi_list).is_null())) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"full frame update\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        memset((((((&raw mut (empty_roi_list))) as *mut msm_roi_list)) as *mut core::ffi::c_void), (0 as i32), (72u64));
        roi_list = (((&raw mut (empty_roi_list))) as *mut msm_roi_list);
    }
    rc_mask_cfg = ((*(hw_dspp)).rc_state).last_rc_mask_cfg;
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_hw_rc_setup_pu_roi\0".as_ptr()) as *const u8), (492 as i32), ((-1i128) as i32), ((*((*((*(hw_dspp)).cap)).sblk)).rc).idx, roi_list, rc_mask_cfg, (*(rc_mask_cfg)).cfg_param_03, (3235823343 as u32));
    if (((!(!(rc_mask_cfg).is_null()))) || ((!(((*(rc_mask_cfg)).cfg_param_03) != 0)))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"no previous rc mask programmed\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_hw_rc_setup_pu_roi\0".as_ptr()) as *const u8), (497 as i32), ((-1i128) as i32), ((*((*((*(hw_dspp)).cap)).sblk)).rc).idx, (3235823343 as u32));
        return (1 as i32);
    }
    sde_kms_rect_merge_rectangles(((roi_list) as *const msm_roi_list), (((&raw mut (merged_roi))) as *mut sde_rect));
    rc = _sde_hw_rc_get_ajusted_roi(((hw_cfg) as *const sde_hw_cp_cfg), (((((&raw mut (merged_roi))) as *mut sde_rect)) as *const sde_rect), (((&raw mut (rc_roi))) as *mut sde_rect));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to get adjusted roi, rc:%d\n\0".as_ptr()) as *const u8), ((b"sde_hw_rc_setup_pu_roi\0".as_ptr()) as *const u8), (504 as i32), rc) };
        return rc;
    }
    rc = _sde_hw_rc_get_merge_mode(((hw_cfg) as *const sde_hw_cp_cfg), (((&raw mut (merge_mode))) as *mut u32));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid merge_mode, rc:%d\n\0".as_ptr()) as *const u8), ((b"sde_hw_rc_setup_pu_roi\0".as_ptr()) as *const u8), (510 as i32), rc) };
        return rc;
    }
    rc = _sde_hw_rc_get_param_rb(((rc_mask_cfg) as *const drm_msm_rc_mask_cfg), (((((&raw mut (rc_roi))) as *mut sde_rect)) as *const sde_rect), (((&raw mut (param_r))) as *mut u32), (((&raw mut (param_b))) as *mut u32));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid roi, rc:%d\n\0".as_ptr()) as *const u8), ((b"sde_hw_rc_setup_pu_roi\0".as_ptr()) as *const u8), (517 as i32), rc) };
        return rc;
    }
    param_a = (*(rc_mask_cfg)).cfg_param_03;
    rc = _sde_hw_rc_program_enable_bits(hw_dspp, rc_mask_cfg, param_a, param_b, param_r, ((merge_mode) as i32), (((&raw mut (rc_roi))) as *mut sde_rect));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to program enable bits, rc:%d\n\0".as_ptr()) as *const u8), ((b"sde_hw_rc_setup_pu_roi\0".as_ptr()) as *const u8), (525 as i32), rc) };
        return rc;
    }
    memcpy(((((*(hw_dspp)).rc_state).last_roi_list) as *mut core::ffi::c_void), ((roi_list) as *const core::ffi::c_void), (72u64));
    return (0 as i32);
}

// source line 535
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_rc_setup_mask(mut hw_dspp: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut rc_mask_cfg: *mut drm_msm_rc_mask_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_rc_mask_cfg);
    let mut rc_roi: sde_rect = core::mem::zeroed::<sde_rect>();
    let mut merged_roi: sde_rect = core::mem::zeroed::<sde_rect>();
    let mut last_roi_list: *mut msm_roi_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_roi_list);
    let mut merge_mode: u32 = (0 as u32);
    let mut mask_w: u64 = (0 as u64);
    let mut mask_h: u64 = (0 as u64);
    let mut panel_w: u64 = (0 as u64);
    let mut panel_h: u64 = (0 as u64);
    let mut data: u32 = (0 as u32);
    let mut cfg_param_07: u32 = (0 as u32);
    let mut i: i32 = (0 as i32);
    if (((!(!(hw_dspp).is_null()))) || ((!(!(hw_cfg).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arguments\n\0".as_ptr()) as *const u8), ((b"sde_hw_rc_setup_mask\0".as_ptr()) as *const u8), (548 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(hw_cfg)).len) == ((0 as u32)))) && ((((*(hw_cfg)).payload) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"RC feature disabled\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        _sde_hw_rc_reg_write(hw_dspp, (4 as i32), (0 as u32));
        memset(((((*(hw_dspp)).rc_state).last_rc_mask_cfg) as *mut core::ffi::c_void), (0 as i32), (21856u64));
        memset(((((*(hw_dspp)).rc_state).last_roi_list) as *mut core::ffi::c_void), (0 as i32), (72u64));
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_hw_rc_setup_mask\0".as_ptr()) as *const u8), (562 as i32), ((-1i128) as i32), ((*((*((*(hw_dspp)).cap)).sblk)).rc).idx, ((*(hw_dspp)).rc_state).last_rc_mask_cfg, (*(((*(hw_dspp)).rc_state).last_rc_mask_cfg)).cfg_param_03, (*(((*(hw_dspp)).rc_state).last_roi_list)).num_rects, (3235823343 as u32));
        return (0 as i32);
    }
    if (((((((*(hw_cfg)).len) as u64)) != ((21856u64)))) || ((!(!((*(hw_cfg)).payload).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid payload\n\0".as_ptr()) as *const u8), ((b"sde_hw_rc_setup_mask\0".as_ptr()) as *const u8), (568 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    rc_mask_cfg = (((*(hw_cfg)).payload) as *mut drm_msm_rc_mask_cfg);
    last_roi_list = ((*(hw_dspp)).rc_state).last_roi_list;
    mask_w = (((*(rc_mask_cfg)).width) as u64);
    mask_h = (((*(rc_mask_cfg)).height) as u64);
    panel_w = (((*(hw_cfg)).panel_width) as u64);
    panel_h = (((*(hw_cfg)).panel_height) as u64);
    if ((((panel_w) != (mask_w))) || (((panel_h) != (mask_h)))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]RC-%d mask: w %lld h %lld panel: w %lld h %lld mismatch\n\0".as_ptr()) as *const u8), ((b"sde_hw_rc_setup_mask\0".as_ptr()) as *const u8), (582 as i32), ((*((*((*(hw_dspp)).cap)).sblk)).rc).idx, mask_w, mask_h, panel_w, panel_h) };
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_hw_rc_setup_mask\0".as_ptr()) as *const u8), (583 as i32), ((-1i128) as i32), (1 as i32), (3235823343 as u32));
        _sde_hw_rc_reg_write(hw_dspp, (4 as i32), (0 as u32));
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(!(last_roi_list).is_null()))) || ((!(((*(last_roi_list)).num_rects) != 0)))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"full frame update\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        memset((((((&raw mut (merged_roi))) as *mut sde_rect)) as *mut core::ffi::c_void), (0 as i32), (8u64));
    } else {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"partial frame update\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        sde_kms_rect_merge_rectangles(((last_roi_list) as *const msm_roi_list), (((&raw mut (merged_roi))) as *mut sde_rect));
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_hw_rc_setup_mask\0".as_ptr()) as *const u8), (595 as i32), ((-1i128) as i32), ((*((*((*(hw_dspp)).cap)).sblk)).rc).idx, (*(last_roi_list)).num_rects, (3235823343 as u32));
    rc = _sde_hw_rc_get_ajusted_roi(((hw_cfg) as *const sde_hw_cp_cfg), (((((&raw mut (merged_roi))) as *mut sde_rect)) as *const sde_rect), (((&raw mut (rc_roi))) as *mut sde_rect));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to get adjusted roi, rc:%d\n\0".as_ptr()) as *const u8), ((b"sde_hw_rc_setup_mask\0".as_ptr()) as *const u8), (599 as i32), rc) };
        return rc;
    }
    rc = _sde_hw_rc_get_merge_mode(((hw_cfg) as *const sde_hw_cp_cfg), (((&raw mut (merge_mode))) as *mut u32));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid merge_mode, rc:%d\n\0".as_ptr()) as *const u8), ((b"sde_hw_rc_setup_mask\0".as_ptr()) as *const u8), (605 as i32), rc) };
        return rc;
    }
    rc = _sde_hw_rc_program_roi(hw_dspp, rc_mask_cfg, ((merge_mode) as i32), (((&raw mut (rc_roi))) as *mut sde_rect));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]unable to program rc roi, rc:%d\n\0".as_ptr()) as *const u8), ((b"sde_hw_rc_setup_mask\0".as_ptr()) as *const u8), (612 as i32), rc) };
        return rc;
    }
    rc = _sde_hw_rc_program_data_offset(hw_dspp, rc_mask_cfg);
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]unable to program data offsets, rc:%d\n\0".as_ptr()) as *const u8), ((b"sde_hw_rc_setup_mask\0".as_ptr()) as *const u8), (618 as i32), rc) };
        return rc;
    }
    if (((!(((((*(rc_mask_cfg)).flags) & ((((1 as i32)) as u64)))) != 0))) && ((({ let __a: u32 = ((*((*((*(hw_dspp)).cap)).sblk)).rc).idx; let __b: u32 = (*(hw_cfg)).num_of_mixers; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as u32))))) {
        cfg_param_07 = (((*(rc_mask_cfg)).cfg_param_07) as u32);
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"cfg_param_07:%u\n\0".as_ptr()) as *const u8), cfg_param_07);
            } else {
                (0 as i32);
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(rc_mask_cfg)).cfg_param_08))) { break '__kf_loop_1; }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"cfg_param_09[%d] = 0x%016llX at %u\n\0".as_ptr()) as *const u8), i, (*((((&raw mut (*(rc_mask_cfg)).cfg_param_09)) as *mut u64)).wrapping_offset((i) as isize)), ((((i) as u32)).wrapping_add(cfg_param_07)));
                    } else {
                        (0 as i32);
                    }
                }
                data = (((if ((i) == ((0 as i32))) { (((1073741824 as u64)) | (((((cfg_param_07) << (((18 as i32)) as u32))) as u64))) } else { (0 as u64) })) as u32);
                { let __old = data; let __nv = (__old | ((((((*((((&raw mut (*(rc_mask_cfg)).cfg_param_09)) as *mut u64)).wrapping_offset((i) as isize))) & ((((262143 as i32)) as u64)))) as u32))); data = __nv; __nv };
                _sde_hw_rc_reg_write(hw_dspp, (40 as i32), data);
                data = (((((((*((((&raw mut (*(rc_mask_cfg)).cfg_param_09)) as *mut u64)).wrapping_offset((i) as isize))) >> (((18 as i32)) as u32))) & ((((262143 as i32)) as u64)))) as u32);
                _sde_hw_rc_reg_write(hw_dspp, (40 as i32), data);
            }
        }
    } else {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"skip data programming\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_hw_rc_setup_mask\0".as_ptr()) as *const u8), (642 as i32), ((-1i128) as i32), ((*((*((*(hw_dspp)).cap)).sblk)).rc).idx, (3235823343 as u32));
    }
    memcpy(((((*(hw_dspp)).rc_state).last_rc_mask_cfg) as *mut core::ffi::c_void), ((rc_mask_cfg) as *const core::ffi::c_void), (21856u64));
    return (0 as i32);
}

// source line 651
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_rc_init(mut hw_dspp: *mut sde_hw_dspp) -> i32 {
    let mut rc: i32 = (0 as i32);
    ((*(hw_dspp)).rc_state).last_roi_list = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((72u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((72u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut msm_roi_list);
    if (!(!(((*(hw_dspp)).rc_state).last_roi_list).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    ((*(hw_dspp)).rc_state).last_rc_mask_cfg = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((21856u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((21856u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut drm_msm_rc_mask_cfg);
    if (!(!(((*(hw_dspp)).rc_state).last_rc_mask_cfg).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    return rc;
}

