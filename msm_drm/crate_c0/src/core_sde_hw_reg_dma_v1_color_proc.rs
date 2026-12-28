// ===========================================================================
// LAYER 1: Module Core Logic — sde_hw_reg_dma_v1_color_proc
// Source: qcom/opensource/display-drivers/msm/sde/sde_hw_reg_dma_v1_color_proc.c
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
    pub static mut ltm_vlut_ops_mask: [[u32; 2]; 5] = [[0 as u32; 2]; 5];
    #[unsafe(no_mangle)]
    pub static mut dspp_buf: [[[*mut sde_reg_dma_buffer; 2]; 5]; 25] = [[[(core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_reg_dma_buffer); 2]; 5]; 25];
    pub static mut sspp_buf: [[[[*mut sde_reg_dma_buffer; 2]; 15]; 25]; 3] = [[[[(core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_reg_dma_buffer); 2]; 15]; 25]; 3];
    pub static mut ltm_buf: [[[*mut sde_reg_dma_buffer; 2]; 5]; 25] = [[[(core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_reg_dma_buffer); 2]; 5]; 25];
    pub static mut feature_map: [u32; 23] = unsafe { { let mut __init: [u32; 23] = core::mem::zeroed();
__init[10] = (((4 as i32)) as u32);
__init[7] = (((1 as i32)) as u32);
__init[1] = (((2 as i32)) as u32);
__init[2] = (((3 as i32)) as u32);
__init[3] = (((11 as i32)) as u32);
__init[4] = (((10 as i32)) as u32);
__init[5] = (((5 as i32)) as u32);
__init[6] = (((9 as i32)) as u32);
__init[13] = (((12 as i32)) as u32);
__init[8] = (((25 as i32)) as u32);
__init[9] = (((25 as i32)) as u32);
__init[11] = (((25 as i32)) as u32);
__init[15] = (((18 as i32)) as u32);
__init[14] = (((20 as i32)) as u32);
__init[18] = (((21 as i32)) as u32);
__init[19] = (((22 as i32)) as u32);
__init } };
    pub static mut sspp_feature_map: [u32; 42] = unsafe { { let mut __init: [u32; 42] = core::mem::zeroed();
__init[13] = (((2 as i32)) as u32);
__init[14] = (((1 as i32)) as u32);
__init[15] = (((2 as i32)) as u32);
__init[16] = (((11 as i32)) as u32);
__init[3] = (0 as u32);
__init[22] = (0 as u32);
__init } };
    pub static mut ltm_feature_map: [u32; 4] = unsafe { { let mut __init: [u32; 4] = core::mem::zeroed();
__init[1] = (((15 as i32)) as u32);
__init[2] = (((16 as i32)) as u32);
__init[3] = (((17 as i32)) as u32);
__init } };
    pub static mut feature_reg_dma_sz: [u32; 23] = unsafe { { let mut __init: [u32; 23] = core::mem::zeroed();
__init[10] = (((1024 as u64)) as u32);
__init[7] = (((40048 as u64)) as u32);
__init[3] = (((8200 as u64)) as u32);
__init[1] = (((5144 as u64)) as u32);
__init[2] = (((644 as u64)) as u32);
__init[4] = (((536 as u64)) as u32);
__init[6] = (((5160 as u64)) as u32);
__init[5] = (((560 as u64)) as u32);
__init[15] = (((22368 as u64)) as u32);
__init[16] = (((768 as u64)) as u32);
__init[13] = (((816 as u64)) as u32);
__init[14] = (((9072 as u64)) as u32);
__init[18] = (((6664 as u64)) as u32);
__init[19] = (((992 as u64)) as u32);
__init } };
    pub static mut sspp_feature_reg_dma_sz: [u32; 42] = unsafe { { let mut __init: [u32; 42] = core::mem::zeroed();
__init[13] = (((5144 as u64)) as u32);
__init[14] = (((40048 as u64)) as u32);
__init[15] = (((5144 as u64)) as u32);
__init[16] = (((8200 as u64)) as u32);
__init[3] = (((2848 as u64)) as u32);
__init[22] = (((2848 as u64)) as u32);
__init } };
    pub static mut ltm_feature_reg_dma_sz: [u32; 4] = unsafe { { let mut __init: [u32; 4] = core::mem::zeroed();
__init[1] = (((528 as u64)) as u32);
__init[2] = (((536 as u64)) as u32);
__init[3] = (((4736 as u64)) as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut dspp_mapping: [u32; 5] = unsafe { { let mut __init: [u32; 5] = core::mem::zeroed();
__init[1] = (256 as u32);
__init[2] = (512 as u32);
__init[3] = (1024 as u32);
__init[4] = (2048 as u32);
__init } };
    pub static mut sspp_mapping: [u32; 15] = unsafe { { let mut __init: [u32; 15] = core::mem::zeroed();
__init[1] = (1 as u32);
__init[2] = (2 as u32);
__init[3] = (4 as u32);
__init[4] = (8 as u32);
__init[5] = (16777216 as u32);
__init[6] = (33554432 as u32);
__init[7] = (67108864 as u32);
__init[8] = (134217728 as u32);
__init[9] = (4096 as u32);
__init[10] = (8192 as u32);
__init[11] = (16384 as u32);
__init[12] = (32768 as u32);
__init[13] = (1048576 as u32);
__init[14] = (2097152 as u32);
__init } };
    pub static mut ltm_mapping: [u32; 5] = unsafe { { let mut __init: [u32; 5] = core::mem::zeroed();
__init[1] = (262144 as u32);
__init[2] = (524288 as u32);
__init[3] = (4194304 as u32);
__init[4] = (8388608 as u32);
__init } };
}
use __globals::ltm_vlut_ops_mask;
pub use __globals::dspp_buf;
use __globals::sspp_buf;
use __globals::ltm_buf;
use __globals::feature_map;
use __globals::sspp_feature_map;
use __globals::ltm_feature_map;
use __globals::feature_reg_dma_sz;
use __globals::sspp_feature_reg_dma_sz;
use __globals::ltm_feature_reg_dma_sz;
pub use __globals::dspp_mapping;
use __globals::sspp_mapping;
use __globals::ltm_mapping;

// source line 272
#[inline(always)]
unsafe extern "C" fn _reg_dmav1_rc_write(mut ctx: *mut sde_hw_dspp, mut reg_offset: u32, mut val: u32, mut dma_ops: *mut sde_hw_reg_dma_ops, mut feature: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut abs_offset: u32 = ((((((*(ctx)).hw).blk_off).wrapping_add(((*((*((*(ctx)).cap)).sblk)).rc).base))).wrapping_add(reg_offset));
    {
        memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
        (dma_write_cfg).blk = (2147483648 as u32);
        (dma_write_cfg).feature = feature;
        (dma_write_cfg).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset((feature) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
    }
    {
        (dma_write_cfg).ops = (((1 as i32)) as u32);
        (dma_write_cfg).blk_offset = abs_offset;
        (dma_write_cfg).data_size = (((4u64)) as u32);
        (dma_write_cfg).data = (((&raw mut (val))) as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[sde error]rc dma write failed ret %d\n\0".as_ptr()) as *const u8), rc) };
    }
    return rc;
}

// source line 292
unsafe extern "C" fn _reg_dmav1_rc_program_enable_bits(mut hw_dspp: *mut sde_hw_dspp, mut rc_mask_cfg: *mut drm_msm_rc_mask_cfg, mut param_a: u32, mut param_b: u32, mut param_r: u32, mut merge_mode: i32, mut rc_roi: *mut sde_rect, mut dma_ops: *mut sde_hw_reg_dma_ops, mut feature: u32) -> i32 {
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
_printk(((b"\x013[sde error]invalid arguments\n\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    rc = _sde_hw_rc_get_enable_bits(param_a, param_b, (((&raw mut (param_c))) as *mut u32), ((merge_mode) as u32), (((&raw mut (rc_merge_mode))) as *mut u32));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[sde error]invalid enable bits, rc:%d\n\0".as_ptr()) as *const u8), rc) };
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
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_reg_dmav1_rc_program_enable_bits\0".as_ptr()) as *const u8), (342 as i32), ((-1i128) as i32), (4369 as i32), ((*((*((*(hw_dspp)).cap)).sblk)).rc).idx, ((r1_enable) as i32), (((*(rc_roi)).y) as i32), (((*(rc_roi)).h) as i32), (*(rc_mask_cfg)).cfg_param_01, (3235823343 as u32));
        return ((22 as i32)).wrapping_neg();
    }
    if (((((r2_enable) as i32)) != 0) && ((((((((((((*(rc_roi)).y) as i32)).wrapping_add((((*(rc_roi)).h) as i32)))) as u64)) != (mask_h))) || ((((((*(rc_roi)).y) as u32)) > ((*(rc_mask_cfg)).cfg_param_02)))))) {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_reg_dmav1_rc_program_enable_bits\0".as_ptr()) as *const u8), (350 as i32), ((-1i128) as i32), (8738 as i32), ((*((*((*(hw_dspp)).cap)).sblk)).rc).idx, ((r2_enable) as i32), (((*(rc_roi)).y) as i32), (((*(rc_roi)).h) as i32), mask_h, (*(rc_mask_cfg)).cfg_param_02, (3235823343 as u32));
        return ((22 as i32)).wrapping_neg();
    }
    ystart = (((*(rc_roi)).y) as u32);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"idx:%d w:%lld h:%lld flags:%llx, R1:%d, R2:%d, PU R1:%d, PU R2:%d, Y_START:%d\n\0".as_ptr()) as *const u8), ((*((*((*(hw_dspp)).cap)).sblk)).rc).idx, mask_w, mask_h, flags, ((r1_valid) as i32), ((r2_valid) as i32), ((pu_in_r1) as i32), ((pu_in_r2) as i32), ystart);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_reg_dmav1_rc_program_enable_bits\0".as_ptr()) as *const u8), (360 as i32), ((-1i128) as i32), ((*((*((*(hw_dspp)).cap)).sblk)).rc).idx, mask_w, mask_h, flags, ((r1_valid) as i32), ((r2_valid) as i32), ((pu_in_r1) as i32), ((pu_in_r2) as i32), ystart, (3235823343 as u32));
    { let __old = val; let __nv = (__old | (param_c)); val = __nv; __nv };
    rc = _reg_dmav1_rc_write(hw_dspp, (((4 as i32)) as u32), val, dma_ops, feature);
    rc = _reg_dmav1_rc_write(hw_dspp, (((52 as i32)) as u32), ystart, dma_ops, feature);
    rc = _reg_dmav1_rc_write(hw_dspp, (((36 as i32)) as u32), rc_merge_mode, dma_ops, feature);
    return rc;
}

// source line 370
unsafe extern "C" fn _reg_dmav1_rc_program_roi(mut hw_dspp: *mut sde_hw_dspp, mut rc_mask_cfg: *mut drm_msm_rc_mask_cfg, mut merge_mode: i32, mut rc_roi: *mut sde_rect, mut dma_ops: *mut sde_hw_reg_dma_ops, mut feature: u32) -> i32 {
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
_printk(((b"\x013[sde error]invalid arguments\n\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    rc = _sde_hw_rc_get_param_rb(((rc_mask_cfg) as *const drm_msm_rc_mask_cfg), ((rc_roi) as *const sde_rect), (((&raw mut (param_r))) as *mut u32), (((&raw mut (param_b))) as *mut u32));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[sde error]invalid rc roi, rc:%d\n\0".as_ptr()) as *const u8), rc) };
        return rc;
    }
    param_a = (*(rc_mask_cfg)).cfg_param_03;
    rc = _reg_dmav1_rc_program_enable_bits(hw_dspp, rc_mask_cfg, param_a, param_b, param_r, merge_mode, rc_roi, dma_ops, feature);
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[sde error]failed to program enable bits, rc:%d\n\0".as_ptr()) as *const u8), rc) };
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
    rc = _reg_dmav1_rc_write(hw_dspp, (((8 as i32)) as u32), val2, dma_ops, feature);
    rc = _reg_dmav1_rc_write(hw_dspp, (((12 as i32)) as u32), val3, dma_ops, feature);
    rc = _reg_dmav1_rc_write(hw_dspp, (((16 as i32)) as u32), val4, dma_ops, feature);
    return rc;
}

// source line 423
unsafe extern "C" fn _reg_dmav1_rc_program_data_offset(mut hw_dspp: *mut sde_hw_dspp, mut rc_mask_cfg: *mut drm_msm_rc_mask_cfg, mut dma_ops: *mut sde_hw_reg_dma_ops, mut feature: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut val5: u32 = (0 as u32);
    let mut val6: u32 = (0 as u32);
    let mut val7: u32 = (0 as u32);
    let mut val8: u32 = (0 as u32);
    let mut cfg_param_07: u32 = 0 as u32;
    if (((!(!(hw_dspp).is_null()))) || ((!(!(rc_mask_cfg).is_null())))) {
        { {
}
_printk(((b"\x013[sde error]invalid arguments\n\0".as_ptr()) as *const u8)) };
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
    rc = _reg_dmav1_rc_write(hw_dspp, (((20 as i32)) as u32), val5, dma_ops, feature);
    rc = _reg_dmav1_rc_write(hw_dspp, (((24 as i32)) as u32), val6, dma_ops, feature);
    rc = _reg_dmav1_rc_write(hw_dspp, (((28 as i32)) as u32), val7, dma_ops, feature);
    rc = _reg_dmav1_rc_write(hw_dspp, (((32 as i32)) as u32), val8, dma_ops, feature);
    return rc;
}

// source line 467
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dma_buf_init(mut buf: *mut *mut sde_reg_dma_buffer, mut size: u32, mut dpu_idx: u32) -> i32 {
    let mut dma_ops: *mut sde_hw_reg_dma_ops = sde_reg_dma_get_ops(dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        return ((524 as i32)).wrapping_neg();
    }
    if (!(!(buf).is_null())) {
        __drm_err(((b"invalid buf\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if !((*(buf))).is_null() {
        return (0 as i32);
    }
    (*(buf)) = (((*(dma_ops)).alloc_reg_dma_buf).unwrap_unchecked())(size, dpu_idx);
    if IS_ERR_OR_NULL((((*(buf))) as *const core::ffi::c_void)) {
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 491
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dma_dspp_check(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void, mut feature: u32) -> i32 {
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    if (((!(!(cfg).is_null()))) || ((!(!(ctx).is_null())))) {
        __drm_err(((b"invalid cfg %pK ctx %pK\n\0".as_ptr()) as *const u8), cfg, ctx);
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((!(!((*(hw_cfg)).ctl).is_null()))) || ((((*(ctx)).idx) >= ((((5 as i32)) as u32)))))) || (((feature) >= ((((25 as i32)) as u32)))))) || ((((*(ctx)).dpu_idx) >= ((((2 as i32)) as u32))))) {
        __drm_err(((b"invalid ctl %pK dspp idx %d feature %d dpu idx %d\n\0".as_ptr()) as *const u8), (*(hw_cfg)).ctl, (*(ctx)).idx, feature, (*(ctx)).dpu_idx);
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset((feature) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).is_null())) {
        __drm_err(((b"invalid dma_buf\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 516
unsafe extern "C" fn _reg_dma_init_dspp_feature_buf(mut feature: i32, mut ctx: *mut sde_hw_dspp) -> i32 {
    let mut rc: i32 = (0 as i32);
    if ((feature) == ((5 as i32))) {
        rc = reg_dma_buf_init((((((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((5 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize))) as *mut *mut sde_reg_dma_buffer), (*((((&raw mut (feature_reg_dma_sz))) as *mut u32)).wrapping_offset((feature) as isize)), (*(ctx)).dpu_idx);
        if (rc) != 0 {
            return rc;
        }
        rc = reg_dma_buf_init((((((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((6 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize))) as *mut *mut sde_reg_dma_buffer), (*((((&raw mut (feature_reg_dma_sz))) as *mut u32)).wrapping_offset((feature) as isize)), (*(ctx)).dpu_idx);
        if (rc) != 0 {
            return rc;
        }
        rc = reg_dma_buf_init((((((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((7 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize))) as *mut *mut sde_reg_dma_buffer), (*((((&raw mut (feature_reg_dma_sz))) as *mut u32)).wrapping_offset((feature) as isize)), (*(ctx)).dpu_idx);
        if (rc) != 0 {
            return rc;
        }
        rc = reg_dma_buf_init((((((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((8 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize))) as *mut *mut sde_reg_dma_buffer), (*((((&raw mut (feature_reg_dma_sz))) as *mut u32)).wrapping_offset((feature) as isize)), (*(ctx)).dpu_idx);
    } else {
        if ((feature) == ((15 as i32))) {
            rc = reg_dma_buf_init((((((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((18 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize))) as *mut *mut sde_reg_dma_buffer), (*((((&raw mut (feature_reg_dma_sz))) as *mut u32)).wrapping_offset((feature) as isize)), (*(ctx)).dpu_idx);
            if (rc) != 0 {
                return rc;
            }
            rc = reg_dma_buf_init((((((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((19 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize))) as *mut *mut sde_reg_dma_buffer), (*((((&raw mut (feature_reg_dma_sz))) as *mut u32)).wrapping_offset(((16 as i32)) as isize)), (*(ctx)).dpu_idx);
        } else {
            if ((feature) == ((19 as i32))) {
                rc = reg_dma_buf_init((((((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((22 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize))) as *mut *mut sde_reg_dma_buffer), (*((((&raw mut (feature_reg_dma_sz))) as *mut u32)).wrapping_offset((feature) as isize)), (*(ctx)).dpu_idx);
                if (rc) != 0 {
                    return rc;
                }
                rc = reg_dma_buf_init((((((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((23 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize))) as *mut *mut sde_reg_dma_buffer), (((580 as u64)) as u32), (*(ctx)).dpu_idx);
                if (rc) != 0 {
                    return rc;
                }
                rc = reg_dma_buf_init((((((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((24 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize))) as *mut *mut sde_reg_dma_buffer), (((21028 as u64)) as u32), (*(ctx)).dpu_idx);
                if (rc) != 0 {
                    return rc;
                }
            } else {
                rc = reg_dma_buf_init((((((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((*((((&raw mut (feature_map))) as *mut u32)).wrapping_offset((feature) as isize))) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize))) as *mut *mut sde_reg_dma_buffer), (*((((&raw mut (feature_reg_dma_sz))) as *mut u32)).wrapping_offset((feature) as isize)), (*(ctx)).dpu_idx);
            }
        }
    }
    return rc;
}

// source line 590
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_init_dspp_op_v4(mut feature: i32, mut ctx: *mut sde_hw_dspp) -> i32 {
    let mut rc: i32 = ((524 as i32)).wrapping_neg();
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut is_supported: bool = ((0 as i32)) != 0;
    let mut blk: u32 = 0 as u32;
    if ((((((feature) >= ((23 as i32)))) || ((((*(ctx)).idx) >= ((((5 as i32)) as u32)))))) || ((((*(ctx)).dpu_idx) >= ((((2 as i32)) as u32))))) {
        __drm_err(((b"invalid feature %x max %x dspp idx %x max %xd dpu idx %x max %xd\n\0".as_ptr()) as *const u8), feature, (23 as i32), (*(ctx)).idx, (5 as i32), (*(ctx)).dpu_idx, (2 as i32));
        return rc;
    }
    if (((*((((&raw mut (feature_map))) as *mut u32)).wrapping_offset((feature) as isize))) >= ((((25 as i32)) as u32))) {
        __drm_err(((b"invalid feature map %d for feature %d\n\0".as_ptr()) as *const u8), (*((((&raw mut (feature_map))) as *mut u32)).wrapping_offset((feature) as isize)), feature);
        return ((524 as i32)).wrapping_neg();
    }
    dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        return ((524 as i32)).wrapping_neg();
    }
    blk = (if (((*((((&raw mut (feature_map))) as *mut u32)).wrapping_offset((feature) as isize))) == ((((2 as i32)) as u32))) { (131072 as u32) } else { (*((((&raw mut (dspp_mapping))) as *mut u32)).wrapping_offset(((*(ctx)).idx) as isize)) });
    rc = (((*(dma_ops)).check_support).unwrap_unchecked())((*((((&raw mut (feature_map))) as *mut u32)).wrapping_offset((feature) as isize)), blk, (((&raw mut (is_supported))) as *mut bool));
    if (!((rc) != 0)) {
        rc = (if (((is_supported) as i32)) != 0 { (0 as i32) } else { ((524 as i32)).wrapping_neg() });
    }
    if is_supported {
        rc = _reg_dma_init_dspp_feature_buf(feature, ctx);
    }
    return rc;
}

// source line 624
unsafe extern "C" fn reg_dmav1_get_dspp_blk(mut hw_cfg: *mut sde_hw_cp_cfg, mut curr_dspp: u32, mut blk: *mut u32, mut num_of_mixers: *mut u32) -> i32 {
    let mut dspp: *mut sde_hw_dspp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_dspp);
    let mut rc: i32 = (0 as i32);
    (*(num_of_mixers)) = (0 as u32);
    if ((hw_cfg) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_cp_cfg))) {
        __drm_err(((b"Invalid sde_hw_cp_cfg structure provided\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if ((blk) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) {
        __drm_err(((b"Invalid payload provided\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if ((curr_dspp) >= ((((5 as i32)) as u32))) {
        __drm_err(((b"Invalid current dspp idx %d\0".as_ptr()) as *const u8), curr_dspp);
        return ((22 as i32)).wrapping_neg();
    }
    dspp = (*((((&raw mut (*(hw_cfg)).dspp)) as *mut *mut sde_hw_dspp)).wrapping_offset(((0 as i32)) as isize));
    if (!(!(dspp).is_null())) {
        __drm_err(((b"Invalid dspp NULL\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (*(hw_cfg)).broadcast_disabled {
        (*(blk)) = (*((((&raw mut (dspp_mapping))) as *mut u32)).wrapping_offset((curr_dspp) as isize));
        { let __lp = (num_of_mixers) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } else {
        if ((curr_dspp) != ((*(dspp)).idx)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"Slave DSPP instance %d\n\0".as_ptr()) as *const u8), (*(dspp)).idx);
            rc = ((114 as i32)).wrapping_neg();
        } else {
            let mut i: u32 = 0 as u32;
            {
                i = (0 as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((*(hw_cfg)).num_of_mixers))) { break '__kf_loop_1; }
                    dspp = (*((((&raw mut (*(hw_cfg)).dspp)) as *mut *mut sde_hw_dspp)).wrapping_offset((i) as isize));
                    if (!(!(dspp).is_null())) {
                        __drm_err(((b"Invalid dspp NULL\0".as_ptr()) as *const u8));
                        rc = ((22 as i32)).wrapping_neg();
                        break '__kf_loop_1;
                    }
                    if (((*(dspp)).idx) >= ((((5 as i32)) as u32))) {
                        __drm_err(((b"Invalid dspp idx %d\0".as_ptr()) as *const u8), (*(dspp)).idx);
                        rc = ((22 as i32)).wrapping_neg();
                        break '__kf_loop_1;
                    }
                    { let __lp = (blk) as *mut u32; let __old = *__lp; let __nv = (__old | ((*((((&raw mut (dspp_mapping))) as *mut u32)).wrapping_offset(((*(dspp)).idx) as isize)))); *__lp = __nv; __nv };
                    { let __lp = (num_of_mixers) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                }
            }
        }
    }
    if (((!((rc) != 0))) && ((!(!(blk).is_null())))) {
        rc = ((22 as i32)).wrapping_neg();
        (*(num_of_mixers)) = (0 as u32);
    }
    return rc;
}

// source line 688
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_dspp_vlutv18(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut payload: *mut drm_msm_pa_vlut = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_pa_vlut);
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut hw_cfg: *mut sde_hw_cp_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_cp_cfg);
    let mut kick_off: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    let mut dspp_list: [*mut sde_hw_dspp; 5] = core::mem::zeroed::<[*mut sde_hw_dspp; 5]>();
    let mut data: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut index: u32 = 0 as u32;
    let mut num_of_mixers: u32 = 0 as u32;
    let mut blk: u32 = 0 as u32;
    let mut dspp: *mut sde_hw_dspp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_dspp);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut dspp_idx: i32 = 0 as i32;
    '__lbl_exit: {
        payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_pa_vlut);
        hw_cfg = ((cfg) as *mut sde_hw_cp_cfg);
        ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
        data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        rc = (0 as i32);
        blk = (0 as u32);
        rc = reg_dma_dspp_check(ctx, cfg, (((4 as i32)) as u32));
        if (rc) != 0 {
            return;
        }
        rc = reg_dmav1_get_dspp_blk(hw_cfg, (*(ctx)).idx, (((&raw mut (blk))) as *mut u32), (((&raw mut (num_of_mixers))) as *mut u32));
        if ((rc) == (((22 as i32)).wrapping_neg())) {
            __drm_err(((b"unable to determine LUTDMA DSPP blocks\n\0".as_ptr()) as *const u8));
            return;
        } else {
            if ((rc) == (((114 as i32)).wrapping_neg())) {
                return;
            } else {
                if ((num_of_mixers) > ((((5 as i32)) as u32))) {
                    __drm_err(((b"unable to process more than %d DSPP blocks\n\0".as_ptr()) as *const u8), (5 as i32));
                    return;
                } else {
                    if ((num_of_mixers) > ((((1 as i32)) as u32))) {
                        memcpy((((((&raw mut (dspp_list))) as *mut *mut sde_hw_dspp)) as *mut core::ffi::c_void), (((((&raw mut (*(hw_cfg)).dspp)) as *mut *mut sde_hw_dspp)) as *const core::ffi::c_void), (((8u64)).wrapping_mul(((num_of_mixers) as u64))));
                    } else {
                        (*((((&raw mut (dspp_list))) as *mut *mut sde_hw_dspp)).wrapping_offset(((0 as i32)) as isize)) = ctx;
                    }
                }
            }
        }
        ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
        if (!(!((*(hw_cfg)).payload).is_null())) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"Disable vlut feature\n\0".as_ptr()) as *const u8));
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_dspp_vlutv18\0".as_ptr()) as *const u8), (728 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (0 as i32), (3235823343 as u32));
            {
                index = (0 as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
                    if !(((index) < (num_of_mixers))) { break '__kf_loop_1; }
                    dspp = (*((((&raw mut (*(hw_cfg)).dspp)) as *mut *mut sde_hw_dspp)).wrapping_offset((index) as isize));
                    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).hist).base).wrapping_add((((76 as i32)) as u32))), (0 as u32), ((b"dspp->cap->sblk->hist.base + PA_LUTV_DSPP_CTRL_OFF\0".as_ptr()) as *const u8));
                }
            }
            break '__lbl_exit;
        }
        if (((((*(hw_cfg)).len) as u64)) != ((1032u64))) {
            __drm_err(((b"invalid size of payload len %d exp %zd\n\0".as_ptr()) as *const u8), (*(hw_cfg)).len, (1032u64));
            return;
        }
        dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
        if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
            return;
        }
        (((*(dma_ops)).reset_reg_dma_buf).unwrap_unchecked())((*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((4 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)));
        {
            memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
            (dma_write_cfg).blk = blk;
            (dma_write_cfg).feature = (((4 as i32)) as u32);
            (dma_write_cfg).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((4 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
        }
        {
            (dma_write_cfg).ops = (0 as u32);
            (dma_write_cfg).blk_offset = (0 as u32);
            (dma_write_cfg).data_size = (0 as u32);
            (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
            (dma_write_cfg).inc = (0 as u32);
            (dma_write_cfg).wrap_size = (0 as u32);
            (dma_write_cfg).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
        if (rc) != 0 {
            __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
            return;
        }
        data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((512 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((512 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut u32);
        if (!(!(data).is_null())) {
            return;
        }
        payload = (((*(hw_cfg)).payload) as *mut drm_msm_pa_vlut);
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"Enable vlut feature flags %llx\n\0".as_ptr()) as *const u8), (*(payload)).flags);
        {
            { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: i32 = (0 as i32); j = __v; __v } };
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { { let __old = i; let __nv = __old.wrapping_add((2 as i32)); i = __nv; __nv }; { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old } }; }
                if !(((((i) as u64)) < ((256 as u64)))) { break '__kf_loop_2; }
                (*(data).wrapping_offset((j) as isize)) = (((((((((*((((&raw mut (*(payload)).val)) as *mut u32)).wrapping_offset((i) as isize))) as u64)) & ((1023 as u64)))) | ((((((((*((((&raw mut (*(payload)).val)) as *mut u32)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))) as u64)) & ((1023 as u64)))) << (((16 as i32)) as u32))))) as u32);
            }
        }
        {
            (dma_write_cfg).ops = (((2 as i32)) as u32);
            (dma_write_cfg).blk_offset = ((*((*((*(ctx)).cap)).sblk)).vlut).base;
            (dma_write_cfg).data_size = (((512 as u64)) as u32);
            (dma_write_cfg).data = data;
            (dma_write_cfg).inc = (0 as u32);
            (dma_write_cfg).wrap_size = (0 as u32);
            (dma_write_cfg).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
        if (rc) != 0 {
            __drm_err(((b"write pa vlut failed ret %d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_exit;
        }
        i = (1 as i32);
        {
            (dma_write_cfg).ops = (((1 as i32)) as u32);
            (dma_write_cfg).blk_offset = ((((*((*((*(ctx)).cap)).sblk)).hist).base).wrapping_add((((76 as i32)) as u32)));
            (dma_write_cfg).data_size = (((4u64)) as u32);
            (dma_write_cfg).data = (((((&raw mut (i))) as *mut i32)) as *mut u32);
            (dma_write_cfg).inc = (0 as u32);
            (dma_write_cfg).wrap_size = (0 as u32);
            (dma_write_cfg).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
        if (rc) != 0 {
            __drm_err(((b"opmode write single reg failed ret %d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_exit;
        }
        {
            (dma_write_cfg).ops = (((1 as i32)) as u32);
            (dma_write_cfg).blk_offset = ((((*((*((*(ctx)).cap)).sblk)).hist).base).wrapping_add((((24 as i32)) as u32)));
            (dma_write_cfg).data_size = (((4u64)) as u32);
            (dma_write_cfg).data = (((((&raw mut (i))) as *mut i32)) as *mut u32);
            (dma_write_cfg).inc = (0 as u32);
            (dma_write_cfg).wrap_size = (0 as u32);
            (dma_write_cfg).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
        if (rc) != 0 {
            __drm_err(((b"opmode write single reg failed ret %d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_exit;
        }
        {
            memset((((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
            (kick_off).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
            (kick_off).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((4 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
            (kick_off).op = (((1 as i32)) as u32);
            (kick_off).dma_type = (0 as u32);
            (kick_off).queue_select = (0 as u32);
            (kick_off).trigger_mode = (0 as u32);
            (kick_off).feature = (((4 as i32)) as u32);
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_dspp_vlutv18\0".as_ptr()) as *const u8), (798 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (1 as i32), (3235823343 as u32));
        rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
        if (rc) != 0 {
            __drm_err(((b"failed to kick off ret %d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_exit;
        }
    } // label: exit
    kvfree(((data) as *const core::ffi::c_void));
    if (((((!((rc) != 0))) && (!(ctl).is_null()))) && ((((*(ctl)).ops).update_bitmask_dspp_pavlut).is_some())) {
        {
            index = (0 as u32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
                if !(((index) < (num_of_mixers))) { break '__kf_loop_3; }
                dspp_idx = (((*((*((((&raw mut (dspp_list))) as *mut *mut sde_hw_dspp)).wrapping_offset((index) as isize)))).idx) as i32);
                ((((*(ctl)).ops).update_bitmask_dspp_pavlut).unwrap_unchecked())(ctl, ((dspp_idx) as u32), ((1 as i32)) != 0);
            }
        }
    }
}

// source line 819
unsafe extern "C" fn sde_gamut_get_mode_info(mut pipe: u32, mut payload: *mut drm_msm_3d_gamut, mut tbl_len: *mut u32, mut tbl_off: *mut u32, mut opcode: *mut u32, mut scale_off: *mut u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((*(payload)).mode) > ((((3 as i32)) as u32))) {
        __drm_err(((b"invalid mode %d\0".as_ptr()) as *const u8), (*(payload)).mode);
        return ((22 as i32)).wrapping_neg();
    }
    match (((*(payload)).mode) as i128) {
        1 => '__kf_sw_1: {
            (*(tbl_len)) = (((9832 as u64)) as u32);
            (*(tbl_off)) = (0 as u32);
            if ((pipe) == ((((1 as i32)) as u32))) {
                (*(scale_off)) = (((16 as i32)) as u32);
                (*(opcode)) = (0 as u32);
            } else {
                (*(opcode)) = (((((((((*(opcode))) as u64)) & ((31 as u64)))) >> (((2 as i32)) as u32))) as u32);
                if (((*(opcode))) == ((((4 as i32)) as u32))) {
                    (*(opcode)) = (0 as u32);
                } else {
                    (*(opcode)) = (((4 as i32)) as u32);
                }
                (*(scale_off)) = (((if (((*(opcode))) == ((0 as u32))) { (16 as i32) } else { (224 as i32) })) as u32);
            }
            { let __lp = (opcode) as *mut u32; let __old = *__lp; let __nv = (__old << (((2 as i32)) as u32)); *__lp = __nv; __nv };
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (*(tbl_len)) = (((256 as u64)) as u32);
            (*(tbl_off)) = (((1248 as i32)) as u32);
            (*(scale_off)) = (((224 as i32)) as u32);
            (*(opcode)) = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (*(tbl_len)) = (((4400 as u64)) as u32);
            (*(opcode)) = (((((((((*(opcode))) as u64)) & ((15 as u64)))) >> (((2 as i32)) as u32))) as u32);
            if (((*(opcode))) == ((((2 as i32)) as u32))) {
                (*(opcode)) = (((3 as i32)) as u32);
            } else {
                (*(opcode)) = (((2 as i32)) as u32);
            }
            (*(tbl_off)) = (((if (((*(opcode))) == ((((2 as i32)) as u32))) { (0 as i32) } else { (640 as i32) })) as u32);
            (*(scale_off)) = (((if (((*(opcode))) == ((((2 as i32)) as u32))) { (16 as i32) } else { (224 as i32) })) as u32);
            { let __lp = (opcode) as *mut u32; let __old = *__lp; let __nv = (__old << (((2 as i32)) as u32)); *__lp = __nv; __nv };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            rc = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    if ((((*(payload)).flags) & ((((1 as i32)) as u64)))) != 0 {
        { let __lp = (opcode) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as u64)) as u32))); *__lp = __nv; __nv };
    }
    { let __lp = (opcode) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
    return rc;
}

// source line 878
unsafe extern "C" fn dspp_3d_gamutv4_off(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut kick_off: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut op_mode: u32 = (0 as u32);
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut rc: i32 = 0 as i32;
    let mut num_of_mixers: u32 = 0 as u32;
    let mut blk: u32 = (0 as u32);
    rc = reg_dmav1_get_dspp_blk(hw_cfg, (*(ctx)).idx, (((&raw mut (blk))) as *mut u32), (((&raw mut (num_of_mixers))) as *mut u32));
    if ((rc) == (((22 as i32)).wrapping_neg())) {
        __drm_err(((b"unable to determine LUTDMA DSPP blocks\n\0".as_ptr()) as *const u8));
        return;
    } else {
        if ((rc) == (((114 as i32)).wrapping_neg())) {
            return;
        }
    }
    dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        return;
    }
    (((*(dma_ops)).reset_reg_dma_buf).unwrap_unchecked())((*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((1 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)));
    {
        memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
        (dma_write_cfg).blk = blk;
        (dma_write_cfg).feature = (((1 as i32)) as u32);
        (dma_write_cfg).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((1 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
    }
    {
        (dma_write_cfg).ops = (0 as u32);
        (dma_write_cfg).blk_offset = (0 as u32);
        (dma_write_cfg).data_size = (0 as u32);
        (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    {
        (dma_write_cfg).ops = (((1 as i32)) as u32);
        (dma_write_cfg).blk_offset = ((*((*((*(ctx)).cap)).sblk)).gamut).base;
        (dma_write_cfg).data_size = (((4u64)) as u32);
        (dma_write_cfg).data = (((&raw mut (op_mode))) as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"opmode write single reg failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    {
        memset((((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
        (kick_off).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
        (kick_off).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((1 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
        (kick_off).op = (((1 as i32)) as u32);
        (kick_off).dma_type = (0 as u32);
        (kick_off).queue_select = (0 as u32);
        (kick_off).trigger_mode = (0 as u32);
        (kick_off).feature = (((1 as i32)) as u32);
    }
    rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
    if (rc) != 0 {
        __drm_err(((b"failed to kick off ret %d\n\0".as_ptr()) as *const u8), rc);
    }
}

// source line 928
unsafe extern "C" fn reg_dmav1_setup_dspp_3d_gamutv4_common(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void, mut scale_tbl_a_len: u32, mut scale_tbl_b_len: u32) {
    let mut payload: *mut drm_msm_3d_gamut = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_3d_gamut);
    let mut kick_off: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut op_mode: u32 = 0 as u32;
    let mut reg: u32 = 0 as u32;
    let mut tbl_len: u32 = 0 as u32;
    let mut tbl_off: u32 = 0 as u32;
    let mut scale_off: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut scale_tbl_len: u32 = 0 as u32;
    let mut scale_tbl_off: u32 = 0 as u32;
    let mut scale_data: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut rc: i32 = 0 as i32;
    let mut num_of_mixers: u32 = 0 as u32;
    let mut blk: u32 = (0 as u32);
    rc = reg_dma_dspp_check(ctx, cfg, (((1 as i32)) as u32));
    if (rc) != 0 {
        return;
    }
    op_mode = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((*((*((*(ctx)).cap)).sblk)).gamut).base)) as u32);
    if (!(!((*(hw_cfg)).payload).is_null())) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"disable gamut feature\n\0".as_ptr()) as *const u8));
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_dspp_3d_gamutv4_common\0".as_ptr()) as *const u8), (949 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (0 as i32), (3235823343 as u32));
        dspp_3d_gamutv4_off(ctx, cfg);
        return;
    }
    if (((((*(hw_cfg)).len) as u64)) != ((39536u64))) {
        __drm_err(((b"invalid size of payload len %d exp %zd\n\0".as_ptr()) as *const u8), (*(hw_cfg)).len, (39536u64));
        return;
    }
    payload = (((*(hw_cfg)).payload) as *mut drm_msm_3d_gamut);
    rc = sde_gamut_get_mode_info((((1 as i32)) as u32), payload, (((&raw mut (tbl_len))) as *mut u32), (((&raw mut (tbl_off))) as *mut u32), (((&raw mut (op_mode))) as *mut u32), (((&raw mut (scale_off))) as *mut u32));
    if (rc) != 0 {
        __drm_err(((b"invalid mode info rc %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    rc = reg_dmav1_get_dspp_blk(hw_cfg, (*(ctx)).idx, (((&raw mut (blk))) as *mut u32), (((&raw mut (num_of_mixers))) as *mut u32));
    if ((rc) == (((22 as i32)).wrapping_neg())) {
        __drm_err(((b"unable to determine LUTDMA DSPP blocks\n\0".as_ptr()) as *const u8));
        return;
    } else {
        if ((rc) == (((114 as i32)).wrapping_neg())) {
            return;
        }
    }
    dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        return;
    }
    (((*(dma_ops)).reset_reg_dma_buf).unwrap_unchecked())((*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((1 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)));
    {
        memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
        (dma_write_cfg).blk = blk;
        (dma_write_cfg).feature = (((1 as i32)) as u32);
        (dma_write_cfg).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((1 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
    }
    {
        (dma_write_cfg).ops = (0 as u32);
        (dma_write_cfg).blk_offset = (0 as u32);
        (dma_write_cfg).data_size = (0 as u32);
        (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            reg = (((((4096 as u64)) << ((i) as u32))) as u32);
            { let __old = reg; let __nv = (__old | (((((((tbl_off) as u64)) & ((2047 as u64)))) as u32))); reg = __nv; __nv };
            {
                (dma_write_cfg).ops = (((1 as i32)) as u32);
                (dma_write_cfg).blk_offset = ((((*((*((*(ctx)).cap)).sblk)).gamut).base).wrapping_add((((4 as i32)) as u32)));
                (dma_write_cfg).data_size = (((4u64)) as u32);
                (dma_write_cfg).data = (((&raw mut (reg))) as *mut u32);
                (dma_write_cfg).inc = (0 as u32);
                (dma_write_cfg).wrap_size = (0 as u32);
                (dma_write_cfg).mask = (0 as u32);
            }
            rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
            if (rc) != 0 {
                __drm_err(((b"write tbl sel reg failed ret %d\n\0".as_ptr()) as *const u8), rc);
                return;
            }
            {
                (dma_write_cfg).ops = (((4 as i32)) as u32);
                (dma_write_cfg).blk_offset = ((((*((*((*(ctx)).cap)).sblk)).gamut).base).wrapping_add((((12 as i32)) as u32)));
                (dma_write_cfg).data_size = tbl_len;
                (dma_write_cfg).data = (((&raw mut ((*((((((((&raw mut (*(payload)).col)) as *mut [drm_msm_3d_col; 1229])).wrapping_offset((i) as isize))) as *mut drm_msm_3d_col)).wrapping_offset(((0 as i32)) as isize))).c2_c1)) as *mut u32);
                (dma_write_cfg).inc = (0 as u32);
                (dma_write_cfg).wrap_size = (((2 as i32)) as u32);
                (dma_write_cfg).mask = (0 as u32);
            }
            rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
            if (rc) != 0 {
                __drm_err(((b"write color reg failed ret %d\n\0".as_ptr()) as *const u8), rc);
                return;
            }
        }
    }
    if (((((op_mode) as u64)) & ((2 as u64)))) != 0 {
        if ((scale_off) == ((((16 as i32)) as u32))) {
            scale_tbl_len = scale_tbl_a_len;
        } else {
            scale_tbl_len = scale_tbl_b_len;
        }
        {
            i = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((3 as i32)) as u32)))) { break '__kf_loop_2; }
                scale_tbl_off = ((((((*((*((*(ctx)).cap)).sblk)).gamut).base).wrapping_add(scale_off))).wrapping_add(((i).wrapping_mul(scale_tbl_len))));
                scale_data = (((((((((((&raw mut (*(payload)).scale_off)) as *mut [u32; 16])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
                {
                    (dma_write_cfg).ops = (((2 as i32)) as u32);
                    (dma_write_cfg).blk_offset = scale_tbl_off;
                    (dma_write_cfg).data_size = scale_tbl_len;
                    (dma_write_cfg).data = scale_data;
                    (dma_write_cfg).inc = (0 as u32);
                    (dma_write_cfg).wrap_size = (0 as u32);
                    (dma_write_cfg).mask = (0 as u32);
                }
                rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
                if (rc) != 0 {
                    __drm_err(((b"write scale/off reg failed ret %d\n\0".as_ptr()) as *const u8), rc);
                    return;
                }
            }
        }
    }
    {
        (dma_write_cfg).ops = (((1 as i32)) as u32);
        (dma_write_cfg).blk_offset = ((*((*((*(ctx)).cap)).sblk)).gamut).base;
        (dma_write_cfg).data_size = (((4u64)) as u32);
        (dma_write_cfg).data = (((&raw mut (op_mode))) as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"opmode write single reg failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    {
        memset((((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
        (kick_off).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
        (kick_off).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((1 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
        (kick_off).op = (((1 as i32)) as u32);
        (kick_off).dma_type = (0 as u32);
        (kick_off).queue_select = (0 as u32);
        (kick_off).trigger_mode = (0 as u32);
        (kick_off).feature = (((1 as i32)) as u32);
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_dspp_3d_gamutv4_common\0".as_ptr()) as *const u8), (1045 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (1 as i32), (3235823343 as u32));
    rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
    if (rc) != 0 {
        __drm_err(((b"failed to kick off ret %d\n\0".as_ptr()) as *const u8), rc);
    }
}

// source line 1051
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_dspp_3d_gamutv4(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    reg_dmav1_setup_dspp_3d_gamutv4_common(ctx, cfg, (((64 as u64)) as u32), (((48 as u64)) as u32));
}

// source line 1057
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_dspp_3d_gamutv41(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    reg_dmav1_setup_dspp_3d_gamutv4_common(ctx, cfg, (((64 as u64)) as u32), (((64 as u64)) as u32));
}

// source line 1063
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_dspp_3d_gamutv42(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut payload: *mut drm_msm_3d_gamut = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_3d_gamut);
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut tmp: u32 = 0 as u32;
    let mut scale_off: [[u32; 16]; 3] = core::mem::zeroed::<[[u32; 16]; 3]>();
    let mut rc: i32 = reg_dma_dspp_check(ctx, cfg, (((1 as i32)) as u32));
    if (rc) != 0 {
        return;
    }
    if ((!((*(hw_cfg)).payload).is_null()) && ((((((*(hw_cfg)).len) as u64)) != ((39536u64))))) {
        __drm_err(((b"invalid payload len actual %d expected %zd\0".as_ptr()) as *const u8), (*(hw_cfg)).len, (39536u64));
        return;
    }
    payload = (((*(hw_cfg)).payload) as *mut drm_msm_3d_gamut);
    if ((!(payload).is_null()) && (((((*(payload)).flags) & ((((1 as i32)) as u64)))) != 0)) {
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((3 as i32)) as u32)))) { break '__kf_loop_1; }
                {
                    j = (0 as u32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < ((((16 as i32)) as u32)))) { break '__kf_loop_2; }
                        (*((((((((&raw mut (scale_off))) as *mut [u32; 16])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((j) as isize)) = (*((((((((&raw mut (*(payload)).scale_off)) as *mut [u32; 16])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((j) as isize));
                        tmp = (((*((((((((&raw mut (*(payload)).scale_off)) as *mut [u32; 16])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((j) as isize))) & ((((536866816 as i32)) as u32)));
                        { let __lp = ((((((((((&raw mut (*(payload)).scale_off)) as *mut [u32; 16])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((j) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((4095 as i32)) as u32))); *__lp = __nv; __nv };
                        tmp = ((tmp) << (((3 as i32)) as u32));
                        (*((((((((&raw mut (*(payload)).scale_off)) as *mut [u32; 16])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((j) as isize)) = ((tmp) | ((*((((((((&raw mut (*(payload)).scale_off)) as *mut [u32; 16])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((j) as isize))));
                    }
                }
            }
        }
    }
    reg_dmav1_setup_dspp_3d_gamutv4_common(ctx, cfg, (((64 as u64)) as u32), (((64 as u64)) as u32));
    if ((!(payload).is_null()) && (((((*(payload)).flags) & ((((1 as i32)) as u64)))) != 0)) {
        {
            i = (0 as u32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((3 as i32)) as u32)))) { break '__kf_loop_3; }
                {
                    j = (0 as u32);
                    let mut __kf_first_4: bool = true;
                    '__kf_loop_4: loop {
                        if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < ((((16 as i32)) as u32)))) { break '__kf_loop_4; }
                        (*((((((((&raw mut (*(payload)).scale_off)) as *mut [u32; 16])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((j) as isize)) = (*((((((((&raw mut (scale_off))) as *mut [u32; 16])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((j) as isize));
                    }
                }
            }
        }
    }
}

// source line 1104
unsafe extern "C" fn reg_dmav1_setup_dspp_gc_common(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void, mut dma_ops: *mut sde_hw_reg_dma_ops, mut dma_write_cfg: *mut sde_reg_dma_setup_ops_cfg) -> i32 {
    let mut lut_cfg: *mut drm_msm_pgc_lut = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_pgc_lut);
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = (0 as i32);
    let mut reg: u32 = 0 as u32;
    let mut addr: [*mut u32; 3] = core::mem::zeroed::<[*mut u32; 3]>();
    let mut num_of_mixers: u32 = 0 as u32;
    let mut blk: u32 = (0 as u32);
    if (((((*(hw_cfg)).len) as u64)) != ((7688u64))) {
        __drm_err(((b"invalid size of payload len %d exp %zd\n\0".as_ptr()) as *const u8), (*(hw_cfg)).len, (7688u64));
        return ((22 as i32)).wrapping_neg();
    }
    rc = reg_dmav1_get_dspp_blk(hw_cfg, (*(ctx)).idx, (((&raw mut (blk))) as *mut u32), (((&raw mut (num_of_mixers))) as *mut u32));
    if ((rc) == (((22 as i32)).wrapping_neg())) {
        __drm_err(((b"unable to determine LUTDMA DSPP blocks\n\0".as_ptr()) as *const u8));
        return rc;
    } else {
        if ((rc) == (((114 as i32)).wrapping_neg())) {
            return rc;
        }
    }
    (((*(dma_ops)).reset_reg_dma_buf).unwrap_unchecked())((*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((11 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)));
    {
        memset(((((dma_write_cfg) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
        ((*(dma_write_cfg))).blk = blk;
        ((*(dma_write_cfg))).feature = (((11 as i32)) as u32);
        ((*(dma_write_cfg))).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((11 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
    }
    {
        ((*(dma_write_cfg))).ops = (0 as u32);
        ((*(dma_write_cfg))).blk_offset = (0 as u32);
        ((*(dma_write_cfg))).data_size = (0 as u32);
        ((*(dma_write_cfg))).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        ((*(dma_write_cfg))).inc = (0 as u32);
        ((*(dma_write_cfg))).wrap_size = (0 as u32);
        ((*(dma_write_cfg))).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
    if (rc) != 0 {
        __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return rc;
    }
    lut_cfg = (((*(hw_cfg)).payload) as *mut drm_msm_pgc_lut);
    (*((((&raw mut (addr))) as *mut *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((&raw mut (*(lut_cfg)).c0)) as *mut u32);
    (*((((&raw mut (addr))) as *mut *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((&raw mut (*(lut_cfg)).c1)) as *mut u32);
    (*((((&raw mut (addr))) as *mut *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (((&raw mut (*(lut_cfg)).c2)) as *mut u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
            reg = (0 as u32);
            {
                ((*(dma_write_cfg))).ops = (((1 as i32)) as u32);
                ((*(dma_write_cfg))).blk_offset = ((((((((((*((*((*(ctx)).cap)).sblk)).gc).base).wrapping_add((((8 as i32)) as u32)))) as u64)).wrapping_add(((((((i) as u64)).wrapping_mul((4u64)))).wrapping_mul((((2 as i32)) as u64)))))) as u32);
                ((*(dma_write_cfg))).data_size = (((4u64)) as u32);
                ((*(dma_write_cfg))).data = (((&raw mut (reg))) as *mut u32);
                ((*(dma_write_cfg))).inc = (0 as u32);
                ((*(dma_write_cfg))).wrap_size = (0 as u32);
                ((*(dma_write_cfg))).mask = (0 as u32);
            }
            rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
            if (rc) != 0 {
                __drm_err(((b"index init failed ret %d\n\0".as_ptr()) as *const u8), rc);
                return rc;
            }
            {
                ((*(dma_write_cfg))).ops = (((3 as i32)) as u32);
                ((*(dma_write_cfg))).blk_offset = ((((((((((*((*((*(ctx)).cap)).sblk)).gc).base).wrapping_add((((4 as i32)) as u32)))) as u64)).wrapping_add(((((((i) as u64)).wrapping_mul((4u64)))).wrapping_mul((((2 as i32)) as u64)))))) as u32);
                ((*(dma_write_cfg))).data_size = (((2048 as u64)) as u32);
                ((*(dma_write_cfg))).data = (*((((&raw mut (addr))) as *mut *mut u32)).wrapping_offset((i) as isize));
                ((*(dma_write_cfg))).inc = (0 as u32);
                ((*(dma_write_cfg))).wrap_size = (0 as u32);
                ((*(dma_write_cfg))).mask = (0 as u32);
            }
            rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
            if (rc) != 0 {
                __drm_err(((b"lut write failed ret %d\n\0".as_ptr()) as *const u8), rc);
                return rc;
            }
        }
    }
    return (0 as i32);
}

// source line 1166
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_dspp_gcv18(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut kick_off: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut lut_cfg: *mut drm_msm_pgc_lut = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_pgc_lut);
    let mut rc: i32 = 0 as i32;
    let mut reg: u32 = 0 as u32;
    rc = reg_dma_dspp_check(ctx, cfg, (((11 as i32)) as u32));
    if (rc) != 0 {
        __drm_err(((b"reg dma dspp check failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    if (!(!((*(hw_cfg)).payload).is_null())) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"disable pgc feature\n\0".as_ptr()) as *const u8));
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_dspp_gcv18\0".as_ptr()) as *const u8), (1184 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (0 as i32), (3235823343 as u32));
        sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((*((*((*(ctx)).cap)).sblk)).gc).base, (0 as u32), ((b"ctx->cap->sblk->gc.base\0".as_ptr()) as *const u8));
        return;
    }
    dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        __drm_err(((b"invalid dma ops\n\0".as_ptr()) as *const u8));
        return;
    }
    rc = reg_dmav1_setup_dspp_gc_common(ctx, cfg, dma_ops, (((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        return;
    }
    reg = (((1 as u64)) as u32);
    {
        (dma_write_cfg).ops = (((1 as i32)) as u32);
        (dma_write_cfg).blk_offset = ((((*((*((*(ctx)).cap)).sblk)).gc).base).wrapping_add((((28 as i32)) as u32)));
        (dma_write_cfg).data_size = (((4u64)) as u32);
        (dma_write_cfg).data = (((&raw mut (reg))) as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"setting swap offset failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    lut_cfg = (((*(hw_cfg)).payload) as *mut drm_msm_pgc_lut);
    reg = (((((1 as u64)) | ((if ((((*(lut_cfg)).flags) & ((((1 as i32)) as u64)))) != 0 { (2 as u64) } else { (0 as u64) })))) as u32);
    {
        (dma_write_cfg).ops = (((1 as i32)) as u32);
        (dma_write_cfg).blk_offset = ((*((*((*(ctx)).cap)).sblk)).gc).base;
        (dma_write_cfg).data_size = (((4u64)) as u32);
        (dma_write_cfg).data = (((&raw mut (reg))) as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"enabling gamma correction failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    {
        memset((((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
        (kick_off).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
        (kick_off).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((11 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
        (kick_off).op = (((1 as i32)) as u32);
        (kick_off).dma_type = (0 as u32);
        (kick_off).queue_select = (0 as u32);
        (kick_off).trigger_mode = (0 as u32);
        (kick_off).feature = (((11 as i32)) as u32);
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_dspp_gcv18\0".as_ptr()) as *const u8), (1220 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (1 as i32), (3235823343 as u32));
    rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
    if (rc) != 0 {
        __drm_err(((b"failed to kick off ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
}

// source line 1228
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_dspp_gcv2(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut kick_off: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut lut_cfg: *mut drm_msm_pgc_lut = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_pgc_lut);
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = (0 as i32);
    let mut addr_ext: [*mut u32; 3] = core::mem::zeroed::<[*mut u32; 3]>();
    let mut use_high_prec: bool = ((0 as i32)) != 0;
    let mut reg: u32 = 0 as u32;
    rc = reg_dma_dspp_check(ctx, cfg, (((11 as i32)) as u32));
    if (rc) != 0 {
        __drm_err(((b"reg dma dspp check failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    if (!(!((*(hw_cfg)).payload).is_null())) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"disable pgc feature\n\0".as_ptr()) as *const u8));
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_dspp_gcv2\0".as_ptr()) as *const u8), (1248 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (0 as i32), (3235823343 as u32));
        sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((*((*((*(ctx)).cap)).sblk)).gc).base, (0 as u32), ((b"ctx->cap->sblk->gc.base\0".as_ptr()) as *const u8));
        return;
    }
    dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        __drm_err(((b"invalid dma ops\n\0".as_ptr()) as *const u8));
        return;
    }
    rc = reg_dmav1_setup_dspp_gc_common(ctx, cfg, dma_ops, (((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        return;
    }
    lut_cfg = (((*(hw_cfg)).payload) as *mut drm_msm_pgc_lut);
    use_high_prec = ((((*(lut_cfg)).flags) & ((((2 as i32)) as u64)))) != 0;
    if use_high_prec {
        (*((((&raw mut (addr_ext))) as *mut *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((&raw mut (*(lut_cfg)).c0_extended)) as *mut u32);
        (*((((&raw mut (addr_ext))) as *mut *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((&raw mut (*(lut_cfg)).c1_extended)) as *mut u32);
        (*((((&raw mut (addr_ext))) as *mut *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (((&raw mut (*(lut_cfg)).c2_extended)) as *mut u32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
                {
                    (dma_write_cfg).ops = (((3 as i32)) as u32);
                    (dma_write_cfg).blk_offset = ((((((((((*((*((*(ctx)).cap)).sblk)).gc).base).wrapping_add((((4 as i32)) as u32)))) as u64)).wrapping_add(((((((i) as u64)).wrapping_mul((4u64)))).wrapping_mul((((2 as i32)) as u64)))))) as u32);
                    (dma_write_cfg).data_size = (((512 as u64)) as u32);
                    (dma_write_cfg).data = (*((((&raw mut (addr_ext))) as *mut *mut u32)).wrapping_offset((i) as isize));
                    (dma_write_cfg).inc = (0 as u32);
                    (dma_write_cfg).wrap_size = (0 as u32);
                    (dma_write_cfg).mask = (0 as u32);
                }
                rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
                if (rc) != 0 {
                    __drm_err(((b"extn lut write failed ret %d\n\0".as_ptr()) as *const u8), rc);
                    return;
                }
            }
        }
    }
    reg = (((1 as u64)) as u32);
    {
        (dma_write_cfg).ops = (((1 as i32)) as u32);
        (dma_write_cfg).blk_offset = ((((*((*((*(ctx)).cap)).sblk)).gc).base).wrapping_add((((28 as i32)) as u32)));
        (dma_write_cfg).data_size = (((4u64)) as u32);
        (dma_write_cfg).data = (((&raw mut (reg))) as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"setting swap offset failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    reg = (((1 as u64)) as u32);
    if use_high_prec {
        { let __old = reg; let __nv = (__old | ((((4 as u64)) as u32))); reg = __nv; __nv };
    }
    {
        (dma_write_cfg).ops = (((1 as i32)) as u32);
        (dma_write_cfg).blk_offset = ((*((*((*(ctx)).cap)).sblk)).gc).base;
        (dma_write_cfg).data_size = (((4u64)) as u32);
        (dma_write_cfg).data = (((&raw mut (reg))) as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"enabling gamma correction failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    {
        memset((((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
        (kick_off).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
        (kick_off).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((11 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
        (kick_off).op = (((1 as i32)) as u32);
        (kick_off).dma_type = (0 as u32);
        (kick_off).queue_select = (0 as u32);
        (kick_off).trigger_mode = (0 as u32);
        (kick_off).feature = (((11 as i32)) as u32);
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_dspp_gcv2\0".as_ptr()) as *const u8), (1305 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (1 as i32), (3235823343 as u32));
    rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
    if (rc) != 0 {
        __drm_err(((b"failed to kick off ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
}

// source line 1313
unsafe extern "C" fn _dspp_igcv31_off(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut kick_off: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut rc: i32 = 0 as i32;
    let mut reg: u32 = 0 as u32;
    let mut num_of_mixers: u32 = 0 as u32;
    let mut blk: u32 = (0 as u32);
    rc = reg_dmav1_get_dspp_blk(hw_cfg, (*(ctx)).idx, (((&raw mut (blk))) as *mut u32), (((&raw mut (num_of_mixers))) as *mut u32));
    if ((rc) == (((22 as i32)).wrapping_neg())) {
        __drm_err(((b"unable to determine LUTDMA DSPP blocks\n\0".as_ptr()) as *const u8));
        return;
    } else {
        if ((rc) == (((114 as i32)).wrapping_neg())) {
            return;
        }
    }
    dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        return;
    }
    (((*(dma_ops)).reset_reg_dma_buf).unwrap_unchecked())((*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((2 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)));
    {
        memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
        (dma_write_cfg).blk = blk;
        (dma_write_cfg).feature = (((2 as i32)) as u32);
        (dma_write_cfg).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((2 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
    }
    {
        (dma_write_cfg).ops = (0 as u32);
        (dma_write_cfg).blk_offset = (0 as u32);
        (dma_write_cfg).data_size = (0 as u32);
        (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    reg = (0 as u32);
    {
        (dma_write_cfg).ops = (((1 as i32)) as u32);
        (dma_write_cfg).blk_offset = ((*((*((*(ctx)).cap)).sblk)).igc).base;
        (dma_write_cfg).data_size = (((4u64)) as u32);
        (dma_write_cfg).data = (((&raw mut (reg))) as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"setting opcode failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    {
        memset((((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
        (kick_off).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
        (kick_off).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((2 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
        (kick_off).op = (((1 as i32)) as u32);
        (kick_off).dma_type = (0 as u32);
        (kick_off).queue_select = (0 as u32);
        (kick_off).trigger_mode = (0 as u32);
        (kick_off).feature = (((2 as i32)) as u32);
    }
    rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
    if (rc) != 0 {
        __drm_err(((b"failed to kick off ret %d\n\0".as_ptr()) as *const u8), rc);
    }
}

// source line 1364
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_dspp_igcv31(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut lut_cfg: *mut drm_msm_igc_lut = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_igc_lut);
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut kick_off: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut dspp_list: [*mut sde_hw_dspp; 5] = core::mem::zeroed::<[*mut sde_hw_dspp; 5]>();
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = (0 as i32);
    let mut j: i32 = (0 as i32);
    let mut addr: [*mut u32; 3] = core::mem::zeroed::<[*mut u32; 3]>();
    let mut offset: u32 = (0 as u32);
    let mut reg: u32 = 0 as u32;
    let mut index: u32 = 0 as u32;
    let mut num_of_mixers: u32 = 0 as u32;
    let mut dspp_sel: u32 = 0 as u32;
    let mut blk: u32 = (0 as u32);
    rc = reg_dma_dspp_check(ctx, cfg, (((2 as i32)) as u32));
    if (rc) != 0 {
        return;
    }
    if (!(!((*(hw_cfg)).payload).is_null())) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"disable igc feature\n\0".as_ptr()) as *const u8));
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_dspp_igcv31\0".as_ptr()) as *const u8), (1384 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (0 as i32), (3235823343 as u32));
        _dspp_igcv31_off(ctx, cfg);
        return;
    }
    if (((((*(hw_cfg)).len) as u64)) != ((4632u64))) {
        __drm_err(((b"invalid size of payload len %d exp %zd\n\0".as_ptr()) as *const u8), (*(hw_cfg)).len, (4632u64));
        return;
    }
    rc = reg_dmav1_get_dspp_blk(hw_cfg, (*(ctx)).idx, (((&raw mut (blk))) as *mut u32), (((&raw mut (num_of_mixers))) as *mut u32));
    if ((rc) == (((22 as i32)).wrapping_neg())) {
        __drm_err(((b"unable to determine LUTDMA DSPP blocks\n\0".as_ptr()) as *const u8));
        return;
    } else {
        if ((rc) == (((114 as i32)).wrapping_neg())) {
            return;
        } else {
            if ((num_of_mixers) > ((((5 as i32)) as u32))) {
                __drm_err(((b"unable to process more than %d DSPP blocks\n\0".as_ptr()) as *const u8), (5 as i32));
                return;
            } else {
                if ((num_of_mixers) > ((((1 as i32)) as u32))) {
                    memcpy((((((&raw mut (dspp_list))) as *mut *mut sde_hw_dspp)) as *mut core::ffi::c_void), (((((&raw mut (*(hw_cfg)).dspp)) as *mut *mut sde_hw_dspp)) as *const core::ffi::c_void), (((8u64)).wrapping_mul(((num_of_mixers) as u64))));
                } else {
                    (*((((&raw mut (dspp_list))) as *mut *mut sde_hw_dspp)).wrapping_offset(((0 as i32)) as isize)) = ctx;
                }
            }
        }
    }
    lut_cfg = (((*(hw_cfg)).payload) as *mut drm_msm_igc_lut);
    dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        return;
    }
    (((*(dma_ops)).reset_reg_dma_buf).unwrap_unchecked())((*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((2 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)));
    {
        memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
        (dma_write_cfg).blk = (131072 as u32);
        (dma_write_cfg).feature = (((2 as i32)) as u32);
        (dma_write_cfg).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((2 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
    }
    {
        (dma_write_cfg).ops = (0 as u32);
        (dma_write_cfg).blk_offset = (0 as u32);
        (dma_write_cfg).data_size = (0 as u32);
        (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    dspp_sel = ((((1 as i32)).wrapping_neg()) as u32);
    {
        index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
            if !(((index) < (num_of_mixers))) { break '__kf_loop_1; }
            { let __old = dspp_sel; let __nv = (__old & ((((((((15 as u64)) & ((((!((((1 as i32)) << (((((*((*((((&raw mut (dspp_list))) as *mut *mut sde_hw_dspp)).wrapping_offset((index) as isize)))).idx).wrapping_sub((((1 as i32)) as u32)))) as u32))))) as u64)))) << (((28 as i32)) as u32))) as u32))); dspp_sel = __nv; __nv };
        }
    }
    (*((((&raw mut (addr))) as *mut *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((&raw mut (*(lut_cfg)).c0)) as *mut u32);
    (*((((&raw mut (addr))) as *mut *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((&raw mut (*(lut_cfg)).c1)) as *mut u32);
    (*((((&raw mut (addr))) as *mut *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (((&raw mut (*(lut_cfg)).c2)) as *mut u32);
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_2; }
            offset = (((((0 as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as u32);
            {
                j = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((256 as i32)))) { break '__kf_loop_3; }
                    { let __lp = ((((*((((&raw mut (addr))) as *mut *mut u32)).wrapping_offset((i) as isize))).wrapping_offset((j) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((4095 as u64)) as u32))); *__lp = __nv; __nv };
                    { let __lp = ((((*((((&raw mut (addr))) as *mut *mut u32)).wrapping_offset((i) as isize))).wrapping_offset((j) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (dspp_sel)); *__lp = __nv; __nv };
                    if ((j) == ((0 as i32))) {
                        { let __lp = ((((*((((&raw mut (addr))) as *mut *mut u32)).wrapping_offset((i) as isize))).wrapping_offset((j) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((33554432 as u64)) as u32))); *__lp = __nv; __nv };
                    }
                }
            }
            {
                (dma_write_cfg).ops = (((3 as i32)) as u32);
                (dma_write_cfg).blk_offset = offset;
                (dma_write_cfg).data_size = (((1024 as u64)) as u32);
                (dma_write_cfg).data = (*((((&raw mut (addr))) as *mut *mut u32)).wrapping_offset((i) as isize));
                (dma_write_cfg).inc = (0 as u32);
                (dma_write_cfg).wrap_size = (0 as u32);
                (dma_write_cfg).mask = (0 as u32);
            }
            rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
            if (rc) != 0 {
                __drm_err(((b"lut write failed ret %d\n\0".as_ptr()) as *const u8), rc);
                return;
            }
        }
    }
    {
        memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
        (dma_write_cfg).blk = blk;
        (dma_write_cfg).feature = (((2 as i32)) as u32);
        (dma_write_cfg).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((2 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
    }
    {
        (dma_write_cfg).ops = (0 as u32);
        (dma_write_cfg).blk_offset = (0 as u32);
        (dma_write_cfg).data_size = (0 as u32);
        (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    if ((((*(lut_cfg)).flags) & ((((1 as i32)) as u64)))) != 0 {
        reg = (((((((*(lut_cfg)).strength) as u64)) & ((15 as u64)))) as u32);
        {
            (dma_write_cfg).ops = (((1 as i32)) as u32);
            (dma_write_cfg).blk_offset = ((((*((*((*(ctx)).cap)).sblk)).igc).base).wrapping_add((((2016 as i32)) as u32)));
            (dma_write_cfg).data_size = (((4u64)) as u32);
            (dma_write_cfg).data = (((&raw mut (reg))) as *mut u32);
            (dma_write_cfg).inc = (0 as u32);
            (dma_write_cfg).wrap_size = (0 as u32);
            (dma_write_cfg).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
        if (rc) != 0 {
            __drm_err(((b"dither strength failed ret %d\n\0".as_ptr()) as *const u8), rc);
            return;
        }
    }
    reg = (((1 as u64)) as u32);
    {
        (dma_write_cfg).ops = (((1 as i32)) as u32);
        (dma_write_cfg).blk_offset = ((*((*((*(ctx)).cap)).sblk)).igc).base;
        (dma_write_cfg).data_size = (((4u64)) as u32);
        (dma_write_cfg).data = (((&raw mut (reg))) as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"setting opcode failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    {
        memset((((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
        (kick_off).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
        (kick_off).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((2 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
        (kick_off).op = (((1 as i32)) as u32);
        (kick_off).dma_type = (0 as u32);
        (kick_off).queue_select = (0 as u32);
        (kick_off).trigger_mode = (0 as u32);
        (kick_off).feature = (((2 as i32)) as u32);
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_dspp_igcv31\0".as_ptr()) as *const u8), (1490 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (1 as i32), (3235823343 as u32));
    rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
    if (rc) != 0 {
        __drm_err(((b"failed to kick off ret %d\n\0".as_ptr()) as *const u8), rc);
    }
}

// source line 1496
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_rc_pu_configv1(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut kick_off: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut rc_mask_cfg: *mut drm_msm_rc_mask_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_rc_mask_cfg);
    let mut roi_list: *mut msm_roi_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_roi_list);
    let mut empty_roi_list: msm_roi_list = core::mem::zeroed::<msm_roi_list>();
    let mut rc_roi: sde_rect = core::mem::zeroed::<sde_rect>();
    let mut merged_roi: sde_rect = core::mem::zeroed::<sde_rect>();
    let mut param_r: u32 = (0 as u32);
    let mut param_a: u32 = (((2 as i32)) as u32);
    let mut param_b: u32 = (0 as u32);
    let mut merge_mode: u32 = (0 as u32);
    if (((!(!(ctx).is_null()))) || ((!(!(cfg).is_null())))) {
        { {
}
_printk(((b"\x013[sde error]invalid arguments\n\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(hw_cfg)).len) as u64)) != ((72u64))) {
        { {
}
_printk(((b"\x013[sde error]invalid payload size\n\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    rc = reg_dma_dspp_check(ctx, cfg, (((19 as i32)) as u32));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[sde error]invalid dma dspp check rc = %d\n\0".as_ptr()) as *const u8), rc) };
        return ((22 as i32)).wrapping_neg();
    }
    dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        return ((95 as i32)).wrapping_neg();
    }
    (((*(dma_ops)).reset_reg_dma_buf).unwrap_unchecked())((*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((19 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)));
    {
        memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
        (dma_write_cfg).blk = (2147483648 as u32);
        (dma_write_cfg).feature = (((19 as i32)) as u32);
        (dma_write_cfg).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((19 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
    }
    {
        (dma_write_cfg).ops = (0 as u32);
        (dma_write_cfg).blk_offset = (0 as u32);
        (dma_write_cfg).data_size = (0 as u32);
        (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[sde error]write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc) };
        return ((12 as i32)).wrapping_neg();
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
    rc_mask_cfg = ((*(ctx)).rc_state).last_rc_mask_cfg;
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_rc_pu_configv1\0".as_ptr()) as *const u8), (1551 as i32), ((-1i128) as i32), ((*((*((*(ctx)).cap)).sblk)).rc).idx, roi_list, rc_mask_cfg, (*(rc_mask_cfg)).cfg_param_03, (3235823343 as u32));
    if (((!(!(rc_mask_cfg).is_null()))) || ((!(((*(rc_mask_cfg)).cfg_param_03) != 0)))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"no previous rc mask programmed\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_rc_pu_configv1\0".as_ptr()) as *const u8), (1556 as i32), ((-1i128) as i32), ((*((*((*(ctx)).cap)).sblk)).rc).idx, (3235823343 as u32));
        return (1 as i32);
    }
    sde_kms_rect_merge_rectangles(((roi_list) as *const msm_roi_list), (((&raw mut (merged_roi))) as *mut sde_rect));
    rc = _sde_hw_rc_get_ajusted_roi(((hw_cfg) as *const sde_hw_cp_cfg), (((((&raw mut (merged_roi))) as *mut sde_rect)) as *const sde_rect), (((&raw mut (rc_roi))) as *mut sde_rect));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[sde error]failed to get adjusted roi, rc:%d\n\0".as_ptr()) as *const u8), rc) };
        return rc;
    }
    rc = _sde_hw_rc_get_merge_mode(((hw_cfg) as *const sde_hw_cp_cfg), (((&raw mut (merge_mode))) as *mut u32));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[sde error]invalid merge_mode, rc:%d\n\0".as_ptr()) as *const u8), rc) };
        return rc;
    }
    rc = _sde_hw_rc_get_param_rb(((rc_mask_cfg) as *const drm_msm_rc_mask_cfg), (((((&raw mut (rc_roi))) as *mut sde_rect)) as *const sde_rect), (((&raw mut (param_r))) as *mut u32), (((&raw mut (param_b))) as *mut u32));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[sde error]invalid roi, rc:%d\n\0".as_ptr()) as *const u8), rc) };
        return rc;
    }
    param_a = (*(rc_mask_cfg)).cfg_param_03;
    rc = _reg_dmav1_rc_program_enable_bits(ctx, rc_mask_cfg, param_a, param_b, param_r, ((merge_mode) as i32), (((&raw mut (rc_roi))) as *mut sde_rect), dma_ops, (((19 as i32)) as u32));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[sde error]failed to program enable bits, rc:%d\n\0".as_ptr()) as *const u8), rc) };
        return rc;
    }
    {
        memset((((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
        (kick_off).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
        (kick_off).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((19 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
        (kick_off).op = (((1 as i32)) as u32);
        (kick_off).dma_type = (0 as u32);
        (kick_off).queue_select = (0 as u32);
        (kick_off).trigger_mode = (((1 as i32)) as u32);
        (kick_off).feature = (((19 as i32)) as u32);
    }
    rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[sde error]failed to kick off ret %d\n\0".as_ptr()) as *const u8), rc) };
        return rc;
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_rc_pu_configv1\0".as_ptr()) as *const u8), (1598 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (1 as i32), (3235823343 as u32));
    memcpy(((((*(ctx)).rc_state).last_roi_list) as *mut core::ffi::c_void), ((roi_list) as *const core::ffi::c_void), (72u64));
    return (0 as i32);
}

// source line 1606
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_rc_mask_configv1(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut kick_off: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut hw_cfg: *mut sde_hw_cp_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_cp_cfg);
    let mut rc_mask_cfg: *mut drm_msm_rc_mask_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_rc_mask_cfg);
    let mut rc_roi: sde_rect = core::mem::zeroed::<sde_rect>();
    let mut merged_roi: sde_rect = core::mem::zeroed::<sde_rect>();
    let mut last_roi_list: *mut msm_roi_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_roi_list);
    let mut merge_mode: u32 = 0 as u32;
    let mut mask_w: u64 = 0 as u64;
    let mut mask_h: u64 = 0 as u64;
    let mut panel_w: u64 = 0 as u64;
    let mut panel_h: u64 = 0 as u64;
    let mut data: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut cfg_param_07: u32 = 0 as u32;
    let mut cfg_param_09: u64 = 0 as u64;
    let mut buf_sz: u32 = 0 as u32;
    let mut abs_offset: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit: {
        rc = (0 as i32);
        hw_cfg = ((cfg) as *mut sde_hw_cp_cfg);
        merge_mode = (0 as u32);
        mask_w = (0 as u64);
        mask_h = (0 as u64);
        panel_w = (0 as u64);
        panel_h = (0 as u64);
        data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        buf_sz = (0 as u32);
        abs_offset = (0 as u32);
        i = (0 as i32);
        if (((!(!(ctx).is_null()))) || ((!(!(cfg).is_null())))) {
            { {
}
_printk(((b"\x013[sde error]invalid arguments\n\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        rc = reg_dma_dspp_check(ctx, cfg, (((18 as i32)) as u32));
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[sde error]invalid dma dspp check rc = %d\n\0".as_ptr()) as *const u8), rc) };
            return ((22 as i32)).wrapping_neg();
        }
        dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
        if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
            return ((95 as i32)).wrapping_neg();
        }
        (((*(dma_ops)).reset_reg_dma_buf).unwrap_unchecked())((*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((18 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)));
        {
            memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
            (dma_write_cfg).blk = (2147483648 as u32);
            (dma_write_cfg).feature = (((18 as i32)) as u32);
            (dma_write_cfg).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((18 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
        }
        {
            (dma_write_cfg).ops = (0 as u32);
            (dma_write_cfg).blk_offset = (0 as u32);
            (dma_write_cfg).data_size = (0 as u32);
            (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
            (dma_write_cfg).inc = (0 as u32);
            (dma_write_cfg).wrap_size = (0 as u32);
            (dma_write_cfg).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[sde error]write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc) };
            return ((12 as i32)).wrapping_neg();
        }
        if (((((*(hw_cfg)).len) == ((0 as u32)))) && ((((*(hw_cfg)).payload) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))))) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"RC feature disabled\n\0".as_ptr()) as *const u8));
                } else {
                    (0 as i32);
                }
            }
            rc = _reg_dmav1_rc_write(ctx, (((4 as i32)) as u32), (0 as u32), dma_ops, (((18 as i32)) as u32));
            memset(((((*(ctx)).rc_state).last_rc_mask_cfg) as *mut core::ffi::c_void), (0 as i32), (21856u64));
            memset(((((*(ctx)).rc_state).last_roi_list) as *mut core::ffi::c_void), (0 as i32), (72u64));
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_rc_mask_configv1\0".as_ptr()) as *const u8), (1658 as i32), ((-1i128) as i32), ((*((*((*(ctx)).cap)).sblk)).rc).idx, ((*(ctx)).rc_state).last_rc_mask_cfg, (*(((*(ctx)).rc_state).last_rc_mask_cfg)).cfg_param_03, (*(((*(ctx)).rc_state).last_roi_list)).num_rects, (3235823343 as u32));
            {
                memset((((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
                (kick_off).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
                (kick_off).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((18 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
                (kick_off).op = (((1 as i32)) as u32);
                (kick_off).dma_type = (0 as u32);
                (kick_off).queue_select = (0 as u32);
                (kick_off).trigger_mode = (((1 as i32)) as u32);
                (kick_off).feature = (((18 as i32)) as u32);
            }
            rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[sde error]failed to kick off ret %d\n\0".as_ptr()) as *const u8), rc) };
                return rc;
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_rc_mask_configv1\0".as_ptr()) as *const u8), (1668 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (0 as i32), (3235823343 as u32));
            return (0 as i32);
        }
        if (((((((*(hw_cfg)).len) as u64)) != ((21856u64)))) || ((!(!((*(hw_cfg)).payload).is_null())))) {
            { {
}
_printk(((b"\x013[sde error]invalid payload\n\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        rc_mask_cfg = (((*(hw_cfg)).payload) as *mut drm_msm_rc_mask_cfg);
        last_roi_list = ((*(ctx)).rc_state).last_roi_list;
        mask_w = (((*(rc_mask_cfg)).width) as u64);
        mask_h = (((*(rc_mask_cfg)).height) as u64);
        panel_w = (((*(hw_cfg)).panel_width) as u64);
        panel_h = (((*(hw_cfg)).panel_height) as u64);
        if ((((panel_w) != (mask_w))) || (((panel_h) != (mask_h)))) {
            { {
}
_printk(((b"\x013[sde error]RC-%d mask: w %lld h %lld panel: w %lld h %lld mismatch\n\0".as_ptr()) as *const u8), ((*((*((*(ctx)).cap)).sblk)).rc).idx, mask_w, mask_h, panel_w, panel_h) };
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_rc_mask_configv1\0".as_ptr()) as *const u8), (1689 as i32), ((-1i128) as i32), (1 as i32), (3235823343 as u32));
            rc = _reg_dmav1_rc_write(ctx, (((4 as i32)) as u32), (0 as u32), dma_ops, (((18 as i32)) as u32));
            {
                memset((((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
                (kick_off).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
                (kick_off).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((18 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
                (kick_off).op = (((1 as i32)) as u32);
                (kick_off).dma_type = (0 as u32);
                (kick_off).queue_select = (0 as u32);
                (kick_off).trigger_mode = (((1 as i32)) as u32);
                (kick_off).feature = (((18 as i32)) as u32);
            }
            rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[sde error]failed to kick off ret %d\n\0".as_ptr()) as *const u8), rc) };
                return ((22 as i32)).wrapping_neg();
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_rc_mask_configv1\0".as_ptr()) as *const u8), (1700 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (0 as i32), (3235823343 as u32));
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
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_rc_mask_configv1\0".as_ptr()) as *const u8), (1711 as i32), ((-1i128) as i32), ((*((*((*(ctx)).cap)).sblk)).rc).idx, (*(last_roi_list)).num_rects, (3235823343 as u32));
        rc = _sde_hw_rc_get_ajusted_roi(((hw_cfg) as *const sde_hw_cp_cfg), (((((&raw mut (merged_roi))) as *mut sde_rect)) as *const sde_rect), (((&raw mut (rc_roi))) as *mut sde_rect));
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[sde error]failed to get adjusted roi, rc:%d\n\0".as_ptr()) as *const u8), rc) };
            return rc;
        }
        rc = _sde_hw_rc_get_merge_mode(((hw_cfg) as *const sde_hw_cp_cfg), (((&raw mut (merge_mode))) as *mut u32));
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[sde error]invalid merge_mode, rc:%d\n\0".as_ptr()) as *const u8), rc) };
            return rc;
        }
        rc = _reg_dmav1_rc_program_roi(ctx, rc_mask_cfg, ((merge_mode) as i32), (((&raw mut (rc_roi))) as *mut sde_rect), dma_ops, (((18 as i32)) as u32));
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[sde error]unable to program rc roi, rc:%d\n\0".as_ptr()) as *const u8), rc) };
            return rc;
        }
        rc = _reg_dmav1_rc_program_data_offset(ctx, rc_mask_cfg, dma_ops, (((18 as i32)) as u32));
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[sde error]unable to program data offsets, rc:%d\n\0".as_ptr()) as *const u8), rc) };
            return rc;
        }
        if (((!(((((*(rc_mask_cfg)).flags) & ((((1 as i32)) as u64)))) != 0))) && ((({ let __a: u32 = ((*((*((*(ctx)).cap)).sblk)).rc).idx; let __b: u32 = (*(hw_cfg)).num_of_mixers; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as u32))))) {
            buf_sz = (((((((((*(rc_mask_cfg)).cfg_param_08).wrapping_mul((((2 as i32)) as u32)))) as u64)).wrapping_mul((4u64)))) as u32);
            abs_offset = ((((((*(ctx)).hw).blk_off).wrapping_add(((*((*((*(ctx)).cap)).sblk)).rc).base))).wrapping_add((((40 as i32)) as u32)));
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"allocating %u bytes of memory for dma\n\0".as_ptr()) as *const u8), buf_sz);
                } else {
                    (0 as i32);
                }
            }
            data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(((buf_sz) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(((buf_sz) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut u32);
            if (!(!(data).is_null())) {
                { {
}
_printk(((b"\x013[sde error]memory allocation failed ret %d\n\0".as_ptr()) as *const u8), rc) };
                return ((12 as i32)).wrapping_neg();
            }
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
                    cfg_param_09 = (*((((&raw mut (*(rc_mask_cfg)).cfg_param_09)) as *mut u64)).wrapping_offset((i) as isize));
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"cfg_param_09[%d] = 0x%016llX at %u\n\0".as_ptr()) as *const u8), i, cfg_param_09, ((((i) as u32)).wrapping_add(cfg_param_07)));
                        } else {
                            (0 as i32);
                        }
                    }
                    (*(data).wrapping_offset((((i).wrapping_mul((2 as i32)))) as isize)) = (((if ((i) == ((0 as i32))) { (((1073741824 as u64)) | (((((cfg_param_07) << (((18 as i32)) as u32))) as u64))) } else { (0 as u64) })) as u32);
                    { let __lp = (((data).wrapping_offset((((i).wrapping_mul((2 as i32)))) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((cfg_param_09) & ((((262143 as i32)) as u64)))) as u32))); *__lp = __nv; __nv };
                    (*(data).wrapping_offset((((((i).wrapping_mul((2 as i32)))).wrapping_add((1 as i32)))) as isize)) = ((((((cfg_param_09) >> (((18 as i32)) as u32))) & ((((262143 as i32)) as u64)))) as u32);
                }
            }
            {
                (dma_write_cfg).ops = (((3 as i32)) as u32);
                (dma_write_cfg).blk_offset = abs_offset;
                (dma_write_cfg).data_size = buf_sz;
                (dma_write_cfg).data = data;
                (dma_write_cfg).inc = (0 as u32);
                (dma_write_cfg).wrap_size = (0 as u32);
                (dma_write_cfg).mask = (0 as u32);
            }
            rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[sde error]rc dma write failed ret %d\n\0".as_ptr()) as *const u8), rc) };
                break '__lbl_exit;
            }
        } else {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"skip data programming\n\0".as_ptr()) as *const u8));
                } else {
                    (0 as i32);
                }
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_rc_mask_configv1\0".as_ptr()) as *const u8), (1773 as i32), ((-1i128) as i32), ((*((*((*(ctx)).cap)).sblk)).rc).idx, (3235823343 as u32));
        }
        {
            memset((((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
            (kick_off).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
            (kick_off).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((18 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
            (kick_off).op = (((1 as i32)) as u32);
            (kick_off).dma_type = (0 as u32);
            (kick_off).queue_select = (0 as u32);
            (kick_off).trigger_mode = (((1 as i32)) as u32);
            (kick_off).feature = (((18 as i32)) as u32);
        }
        rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[sde error]failed to kick off ret %d\n\0".as_ptr()) as *const u8), rc) };
            break '__lbl_exit;
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_rc_mask_configv1\0".as_ptr()) as *const u8), (1786 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (1 as i32), (3235823343 as u32));
        memcpy(((((*(ctx)).rc_state).last_rc_mask_cfg) as *mut core::ffi::c_void), ((rc_mask_cfg) as *const core::ffi::c_void), (21856u64));
    } // label: exit
    if ((data) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) {
        kvfree(((data) as *const core::ffi::c_void));
    }
    return rc;
    0 as i32
}

// source line 1796
unsafe extern "C" fn _dspp_pcc_common_off(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut kick_off: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut rc: i32 = 0 as i32;
    let mut reg: u32 = 0 as u32;
    let mut num_of_mixers: u32 = 0 as u32;
    let mut blk: u32 = (0 as u32);
    rc = reg_dmav1_get_dspp_blk(hw_cfg, (*(ctx)).idx, (((&raw mut (blk))) as *mut u32), (((&raw mut (num_of_mixers))) as *mut u32));
    if ((rc) == (((22 as i32)).wrapping_neg())) {
        __drm_err(((b"unable to determine LUTDMA DSPP blocks\n\0".as_ptr()) as *const u8));
        return;
    } else {
        if ((rc) == (((114 as i32)).wrapping_neg())) {
            return;
        }
    }
    dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        return;
    }
    (((*(dma_ops)).reset_reg_dma_buf).unwrap_unchecked())((*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((3 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)));
    {
        memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
        (dma_write_cfg).blk = blk;
        (dma_write_cfg).feature = (((3 as i32)) as u32);
        (dma_write_cfg).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((3 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
    }
    {
        (dma_write_cfg).ops = (0 as u32);
        (dma_write_cfg).blk_offset = (0 as u32);
        (dma_write_cfg).data_size = (0 as u32);
        (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    reg = (0 as u32);
    {
        (dma_write_cfg).ops = (((1 as i32)) as u32);
        (dma_write_cfg).blk_offset = ((*((*((*(ctx)).cap)).sblk)).pcc).base;
        (dma_write_cfg).data_size = (((4u64)) as u32);
        (dma_write_cfg).data = (((&raw mut (reg))) as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"setting opcode failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    {
        memset((((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
        (kick_off).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
        (kick_off).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((3 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
        (kick_off).op = (((1 as i32)) as u32);
        (kick_off).dma_type = (0 as u32);
        (kick_off).queue_select = (0 as u32);
        (kick_off).trigger_mode = (0 as u32);
        (kick_off).feature = (((3 as i32)) as u32);
    }
    rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
    if (rc) != 0 {
        __drm_err(((b"failed to kick off ret %d\n\0".as_ptr()) as *const u8), rc);
    }
}

// source line 1847
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_dspp_pcc_common(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut kick_off: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    let mut hw_cfg: *mut sde_hw_cp_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_cp_cfg);
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut pcc_cfg: *mut drm_msm_pcc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_pcc);
    let mut coeffs: *mut drm_msm_pcc_coeff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_pcc_coeff);
    let mut data: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut reg: u32 = 0 as u32;
    let mut num_of_mixers: u32 = 0 as u32;
    let mut blk: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit: {
        hw_cfg = ((cfg) as *mut sde_hw_cp_cfg);
        coeffs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_pcc_coeff);
        data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        i = (0 as i32);
        reg = (0 as u32);
        blk = (0 as u32);
        rc = reg_dma_dspp_check(ctx, cfg, (((3 as i32)) as u32));
        if (rc) != 0 {
            return;
        }
        if (!(!((*(hw_cfg)).payload).is_null())) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"disable pcc feature\n\0".as_ptr()) as *const u8));
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_dspp_pcc_common\0".as_ptr()) as *const u8), (1866 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (0 as i32), (3235823343 as u32));
            _dspp_pcc_common_off(ctx, cfg);
            return;
        }
        if (((((*(hw_cfg)).len) as u64)) != ((144u64))) {
            __drm_err(((b"invalid size of payload len %d exp %zd\n\0".as_ptr()) as *const u8), (*(hw_cfg)).len, (144u64));
            return;
        }
        rc = reg_dmav1_get_dspp_blk(hw_cfg, (*(ctx)).idx, (((&raw mut (blk))) as *mut u32), (((&raw mut (num_of_mixers))) as *mut u32));
        if ((rc) == (((22 as i32)).wrapping_neg())) {
            __drm_err(((b"unable to determine LUTDMA DSPP blocks\n\0".as_ptr()) as *const u8));
            return;
        } else {
            if ((rc) == (((114 as i32)).wrapping_neg())) {
                return;
            }
        }
        pcc_cfg = (((*(hw_cfg)).payload) as *mut drm_msm_pcc);
        dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
        if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
            return;
        }
        (((*(dma_ops)).reset_reg_dma_buf).unwrap_unchecked())((*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((3 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)));
        {
            memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
            (dma_write_cfg).blk = blk;
            (dma_write_cfg).feature = (((3 as i32)) as u32);
            (dma_write_cfg).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((3 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
        }
        {
            (dma_write_cfg).ops = (0 as u32);
            (dma_write_cfg).blk_offset = (0 as u32);
            (dma_write_cfg).data_size = (0 as u32);
            (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
            (dma_write_cfg).inc = (0 as u32);
            (dma_write_cfg).wrap_size = (0 as u32);
            (dma_write_cfg).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
        if (rc) != 0 {
            __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
            return;
        }
        data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((132 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((132 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut u32);
        if (!(!(data).is_null())) {
            return;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
                match ((i) as i128) {
                    0 => '__kf_sw_2: {
                        coeffs = (((&raw mut (*(pcc_cfg)).r)) as *mut drm_msm_pcc_coeff);
                        (*(data).wrapping_offset((((i).wrapping_add((24 as i32)))) as isize)) = (*(pcc_cfg)).r_rr;
                        (*(data).wrapping_offset((((i).wrapping_add((27 as i32)))) as isize)) = (*(pcc_cfg)).r_gg;
                        (*(data).wrapping_offset((((i).wrapping_add((30 as i32)))) as isize)) = (*(pcc_cfg)).r_bb;
                        break '__kf_sw_2;
                    },
                    1 => '__kf_sw_2: {
                        coeffs = (((&raw mut (*(pcc_cfg)).g)) as *mut drm_msm_pcc_coeff);
                        (*(data).wrapping_offset((((i).wrapping_add((24 as i32)))) as isize)) = (*(pcc_cfg)).g_rr;
                        (*(data).wrapping_offset((((i).wrapping_add((27 as i32)))) as isize)) = (*(pcc_cfg)).g_gg;
                        (*(data).wrapping_offset((((i).wrapping_add((30 as i32)))) as isize)) = (*(pcc_cfg)).g_bb;
                        break '__kf_sw_2;
                    },
                    2 => '__kf_sw_2: {
                        coeffs = (((&raw mut (*(pcc_cfg)).b)) as *mut drm_msm_pcc_coeff);
                        (*(data).wrapping_offset((((i).wrapping_add((24 as i32)))) as isize)) = (*(pcc_cfg)).b_rr;
                        (*(data).wrapping_offset((((i).wrapping_add((27 as i32)))) as isize)) = (*(pcc_cfg)).b_gg;
                        (*(data).wrapping_offset((((i).wrapping_add((30 as i32)))) as isize)) = (*(pcc_cfg)).b_bb;
                        break '__kf_sw_2;
                    },
                    _ => '__kf_sw_2: {
                        __drm_err(((b"invalid pcc plane: %d\n\0".as_ptr()) as *const u8), i);
                        break '__lbl_exit;
                    },
                }
                (*(data).wrapping_offset((i) as isize)) = (*(coeffs)).c;
                (*(data).wrapping_offset((((i).wrapping_add((3 as i32)))) as isize)) = (*(coeffs)).r;
                (*(data).wrapping_offset((((i).wrapping_add((6 as i32)))) as isize)) = (*(coeffs)).g;
                (*(data).wrapping_offset((((i).wrapping_add((9 as i32)))) as isize)) = (*(coeffs)).b;
                (*(data).wrapping_offset((((i).wrapping_add((12 as i32)))) as isize)) = (*(coeffs)).rg;
                (*(data).wrapping_offset((((i).wrapping_add((15 as i32)))) as isize)) = (*(coeffs)).rb;
                (*(data).wrapping_offset((((i).wrapping_add((18 as i32)))) as isize)) = (*(coeffs)).gb;
                (*(data).wrapping_offset((((i).wrapping_add((21 as i32)))) as isize)) = (*(coeffs)).rgb;
            }
        }
        {
            (dma_write_cfg).ops = (((2 as i32)) as u32);
            (dma_write_cfg).blk_offset = ((((*((*((*(ctx)).cap)).sblk)).pcc).base).wrapping_add((((4 as i32)) as u32)));
            (dma_write_cfg).data_size = (((132 as u64)) as u32);
            (dma_write_cfg).data = data;
            (dma_write_cfg).inc = (0 as u32);
            (dma_write_cfg).wrap_size = (0 as u32);
            (dma_write_cfg).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
        if (rc) != 0 {
            __drm_err(((b"write pcc lut failed ret %d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_exit;
        }
        reg = (((1 as u64)) as u32);
        if ((((*(pcc_cfg)).flags) & ((((1 as i32)) as u64)))) != 0 {
            { let __old = reg; let __nv = (__old | ((((65536 as u64)) as u32))); reg = __nv; __nv };
        }
        {
            (dma_write_cfg).ops = (((1 as i32)) as u32);
            (dma_write_cfg).blk_offset = ((*((*((*(ctx)).cap)).sblk)).pcc).base;
            (dma_write_cfg).data_size = (((4u64)) as u32);
            (dma_write_cfg).data = (((&raw mut (reg))) as *mut u32);
            (dma_write_cfg).inc = (0 as u32);
            (dma_write_cfg).wrap_size = (0 as u32);
            (dma_write_cfg).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
        if (rc) != 0 {
            __drm_err(((b"setting opcode failed ret %d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_exit;
        }
        {
            memset((((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
            (kick_off).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
            (kick_off).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((3 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
            (kick_off).op = (((1 as i32)) as u32);
            (kick_off).dma_type = (0 as u32);
            (kick_off).queue_select = (0 as u32);
            (kick_off).trigger_mode = (0 as u32);
            (kick_off).feature = (((3 as i32)) as u32);
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_dspp_pcc_common\0".as_ptr()) as *const u8), (1967 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (1 as i32), (3235823343 as u32));
        rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
        if (rc) != 0 {
            __drm_err(((b"failed to kick off ret %d\n\0".as_ptr()) as *const u8), rc);
        }
    } // label: exit
    kvfree(((data) as *const core::ffi::c_void));
}

// source line 1977
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_dspp_pccv4(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut pcc_cfg: *mut drm_msm_pcc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_pcc);
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    if !((*(hw_cfg)).payload).is_null() {
        if (((((*(hw_cfg)).len) as u64)) != ((144u64))) {
            __drm_err(((b"invalid size of payload len %d exp %zd\n\0".as_ptr()) as *const u8), (*(hw_cfg)).len, (144u64));
            return;
        }
        pcc_cfg = (((*(hw_cfg)).payload) as *mut drm_msm_pcc);
        (*(pcc_cfg)).flags = (0 as u64);
    }
    reg_dmav1_setup_dspp_pcc_common(ctx, cfg);
}

// source line 1996
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_dspp_pccv5(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    reg_dmav1_setup_dspp_pcc_common(ctx, cfg);
}

// source line 2001
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_dspp_pa_hsicv17(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut kick_off: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut hsic_cfg: *mut drm_msm_pa_hsic = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_pa_hsic);
    let mut dspp_list: [*mut sde_hw_dspp; 5] = core::mem::zeroed::<[*mut sde_hw_dspp; 5]>();
    let mut reg: u32 = (0 as u32);
    let mut opcode: u32 = (0 as u32);
    let mut local_opcode: u32 = (0 as u32);
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut num_of_mixers: u32 = 0 as u32;
    let mut blk: u32 = (0 as u32);
    opcode = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((*((*((*(ctx)).cap)).sblk)).hsic).base)) as u32);
    rc = reg_dma_dspp_check(ctx, cfg, (((10 as i32)) as u32));
    if (rc) != 0 {
        return;
    }
    if (!(!((*(hw_cfg)).payload).is_null())) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"disable pa hsic feature\n\0".as_ptr()) as *const u8));
        { let __old = opcode; let __nv = (__old & ((((!((503316480 as u64)))) as u32))); opcode = __nv; __nv };
        if (!((((((opcode) as u64)) & ((4261478624 as u64)))) != 0)) {
            { let __old = opcode; let __nv = (__old & ((((!((1048576 as u64)))) as u32))); opcode = __nv; __nv };
        }
        sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((*((*((*(ctx)).cap)).sblk)).hsic).base, opcode, ((b"ctx->cap->sblk->hsic.base\0".as_ptr()) as *const u8));
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_dspp_pa_hsicv17\0".as_ptr()) as *const u8), (2026 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (0 as i32), (3235823343 as u32));
        return;
    }
    if (((((*(hw_cfg)).len) as u64)) != ((24u64))) {
        __drm_err(((b"invalid size of payload len %d exp %zd\n\0".as_ptr()) as *const u8), (*(hw_cfg)).len, (24u64));
        return;
    }
    rc = reg_dmav1_get_dspp_blk(hw_cfg, (*(ctx)).idx, (((&raw mut (blk))) as *mut u32), (((&raw mut (num_of_mixers))) as *mut u32));
    if ((rc) == (((22 as i32)).wrapping_neg())) {
        __drm_err(((b"unable to determine LUTDMA DSPP blocks\n\0".as_ptr()) as *const u8));
        return;
    } else {
        if ((rc) == (((114 as i32)).wrapping_neg())) {
            return;
        } else {
            if ((num_of_mixers) > ((((5 as i32)) as u32))) {
                __drm_err(((b"unable to process more than %d DSPP blocks\n\0".as_ptr()) as *const u8), (5 as i32));
                return;
            } else {
                if ((num_of_mixers) > ((((1 as i32)) as u32))) {
                    memcpy((((((&raw mut (dspp_list))) as *mut *mut sde_hw_dspp)) as *mut core::ffi::c_void), (((((&raw mut (*(hw_cfg)).dspp)) as *mut *mut sde_hw_dspp)) as *const core::ffi::c_void), (((8u64)).wrapping_mul(((num_of_mixers) as u64))));
                } else {
                    (*((((&raw mut (dspp_list))) as *mut *mut sde_hw_dspp)).wrapping_offset(((0 as i32)) as isize)) = ctx;
                }
            }
        }
    }
    hsic_cfg = (((*(hw_cfg)).payload) as *mut drm_msm_pa_hsic);
    dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        return;
    }
    (((*(dma_ops)).reset_reg_dma_buf).unwrap_unchecked())((*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((10 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)));
    {
        memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
        (dma_write_cfg).blk = blk;
        (dma_write_cfg).feature = (((10 as i32)) as u32);
        (dma_write_cfg).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((10 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
    }
    {
        (dma_write_cfg).ops = (0 as u32);
        (dma_write_cfg).blk_offset = (0 as u32);
        (dma_write_cfg).data_size = (0 as u32);
        (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    if ((((*(hsic_cfg)).flags) & ((((1 as i32)) as u64)))) != 0 {
        reg = (((((((*(hsic_cfg)).hue) as u64)) & ((4095 as u64)))) as u32);
        {
            (dma_write_cfg).ops = (((1 as i32)) as u32);
            (dma_write_cfg).blk_offset = ((((*((*((*(ctx)).cap)).sblk)).hsic).base).wrapping_add((((28 as i32)) as u32)));
            (dma_write_cfg).data_size = (((4u64)) as u32);
            (dma_write_cfg).data = (((&raw mut (reg))) as *mut u32);
            (dma_write_cfg).inc = (0 as u32);
            (dma_write_cfg).wrap_size = (0 as u32);
            (dma_write_cfg).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
        if (rc) != 0 {
            __drm_err(((b"hsic hue write failed ret %d\n\0".as_ptr()) as *const u8), rc);
            return;
        }
        { let __old = local_opcode; let __nv = (__old | ((((33554432 as u64)) as u32))); local_opcode = __nv; __nv };
    }
    if ((((*(hsic_cfg)).flags) & ((((2 as i32)) as u64)))) != 0 {
        reg = (((((((*(hsic_cfg)).saturation) as u64)) & ((65535 as u64)))) as u32);
        {
            (dma_write_cfg).ops = (((1 as i32)) as u32);
            (dma_write_cfg).blk_offset = ((((*((*((*(ctx)).cap)).sblk)).hsic).base).wrapping_add((((32 as i32)) as u32)));
            (dma_write_cfg).data_size = (((4u64)) as u32);
            (dma_write_cfg).data = (((&raw mut (reg))) as *mut u32);
            (dma_write_cfg).inc = (0 as u32);
            (dma_write_cfg).wrap_size = (0 as u32);
            (dma_write_cfg).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
        if (rc) != 0 {
            __drm_err(((b"hsic saturation write failed ret %d\n\0".as_ptr()) as *const u8), rc);
            return;
        }
        { let __old = local_opcode; let __nv = (__old | ((((67108864 as u64)) as u32))); local_opcode = __nv; __nv };
    }
    if ((((*(hsic_cfg)).flags) & ((((4 as i32)) as u64)))) != 0 {
        reg = (((((((*(hsic_cfg)).value) as u64)) & ((255 as u64)))) as u32);
        {
            (dma_write_cfg).ops = (((1 as i32)) as u32);
            (dma_write_cfg).blk_offset = ((((*((*((*(ctx)).cap)).sblk)).hsic).base).wrapping_add((((36 as i32)) as u32)));
            (dma_write_cfg).data_size = (((4u64)) as u32);
            (dma_write_cfg).data = (((&raw mut (reg))) as *mut u32);
            (dma_write_cfg).inc = (0 as u32);
            (dma_write_cfg).wrap_size = (0 as u32);
            (dma_write_cfg).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
        if (rc) != 0 {
            __drm_err(((b"hsic value write failed ret %d\n\0".as_ptr()) as *const u8), rc);
            return;
        }
        { let __old = local_opcode; let __nv = (__old | ((((134217728 as u64)) as u32))); local_opcode = __nv; __nv };
    }
    if ((((*(hsic_cfg)).flags) & ((((8 as i32)) as u64)))) != 0 {
        reg = (((((((*(hsic_cfg)).contrast) as u64)) & ((255 as u64)))) as u32);
        {
            (dma_write_cfg).ops = (((1 as i32)) as u32);
            (dma_write_cfg).blk_offset = ((((*((*((*(ctx)).cap)).sblk)).hsic).base).wrapping_add((((40 as i32)) as u32)));
            (dma_write_cfg).data_size = (((4u64)) as u32);
            (dma_write_cfg).data = (((&raw mut (reg))) as *mut u32);
            (dma_write_cfg).inc = (0 as u32);
            (dma_write_cfg).wrap_size = (0 as u32);
            (dma_write_cfg).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
        if (rc) != 0 {
            __drm_err(((b"hsic contrast write failed ret %d\n\0".as_ptr()) as *const u8), rc);
            return;
        }
        { let __old = local_opcode; let __nv = (__old | ((((268435456 as u64)) as u32))); local_opcode = __nv; __nv };
    }
    if (local_opcode) != 0 {
        { let __old = local_opcode; let __nv = (__old | ((((1048576 as u64)) as u32))); local_opcode = __nv; __nv };
    } else {
        __drm_err(((b"Invalid hsic config 0x%x\n\0".as_ptr()) as *const u8), local_opcode);
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_of_mixers))) { break '__kf_loop_1; }
            blk = (*((((&raw mut (dspp_mapping))) as *mut u32)).wrapping_offset(((*((*((((&raw mut (dspp_list))) as *mut *mut sde_hw_dspp)).wrapping_offset((i) as isize)))).idx) as isize));
            {
                memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
                (dma_write_cfg).blk = blk;
                (dma_write_cfg).feature = (((10 as i32)) as u32);
                (dma_write_cfg).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((10 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
            }
            {
                (dma_write_cfg).ops = (0 as u32);
                (dma_write_cfg).blk_offset = (0 as u32);
                (dma_write_cfg).data_size = (0 as u32);
                (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
                (dma_write_cfg).inc = (0 as u32);
                (dma_write_cfg).wrap_size = (0 as u32);
                (dma_write_cfg).mask = (0 as u32);
            }
            rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
            if (rc) != 0 {
                __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
                return;
            }
            {
                (dma_write_cfg).ops = (((5 as i32)) as u32);
                (dma_write_cfg).blk_offset = ((*((*((*(ctx)).cap)).sblk)).hsic).base;
                (dma_write_cfg).data_size = (((4u64)) as u32);
                (dma_write_cfg).data = (((&raw mut (local_opcode))) as *mut u32);
                (dma_write_cfg).inc = (0 as u32);
                (dma_write_cfg).wrap_size = (0 as u32);
                (dma_write_cfg).mask = (3790602239 as u32);
            }
            rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
            if (rc) != 0 {
                __drm_err(((b"setting opcode failed ret %d\n\0".as_ptr()) as *const u8), rc);
                return;
            }
        }
    }
    {
        memset((((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
        (kick_off).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
        (kick_off).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((10 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
        (kick_off).op = (((1 as i32)) as u32);
        (kick_off).dma_type = (0 as u32);
        (kick_off).queue_select = (0 as u32);
        (kick_off).trigger_mode = (0 as u32);
        (kick_off).feature = (((10 as i32)) as u32);
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_dspp_pa_hsicv17\0".as_ptr()) as *const u8), (2156 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (1 as i32), (3235823343 as u32));
    rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
    if (rc) != 0 {
        __drm_err(((b"failed to kick off ret %d\n\0".as_ptr()) as *const u8), rc);
    }
}

// source line 2162
unsafe extern "C" fn reg_dma_validate_sixzone_config(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void, mut num_of_mixers: *mut u32, mut blk: *mut u32, mut dspp_list: *mut *mut sde_hw_dspp) -> i32 {
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut opcode: u32 = (0 as u32);
    let mut rc: i32 = 0 as i32;
    opcode = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((*((*((*(ctx)).cap)).sblk)).hsic).base)) as u32);
    rc = reg_dma_dspp_check(ctx, cfg, (((9 as i32)) as u32));
    if (rc) != 0 {
        return rc;
    }
    if (!(!((*(hw_cfg)).payload).is_null())) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"disable sixzone feature\n\0".as_ptr()) as *const u8));
        { let __old = opcode; let __nv = (__old & ((((!((3758096384 as u64)))) as u32))); opcode = __nv; __nv };
        if (!((((((opcode) as u64)) & ((4261478624 as u64)))) != 0)) {
            { let __old = opcode; let __nv = (__old & ((((!((1048576 as u64)))) as u32))); opcode = __nv; __nv };
        }
        sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((*((*((*(ctx)).cap)).sblk)).hsic).base, opcode, ((b"ctx->cap->sblk->hsic.base\0".as_ptr()) as *const u8));
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dma_validate_sixzone_config\0".as_ptr()) as *const u8), (2182 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (0 as i32), (3235823343 as u32));
        return ((114 as i32)).wrapping_neg();
    }
    if (((((*(hw_cfg)).len) as u64)) != ((4648u64))) {
        __drm_err(((b"invalid size of payload len %d exp %zd\n\0".as_ptr()) as *const u8), (*(hw_cfg)).len, (4648u64));
        return ((22 as i32)).wrapping_neg();
    }
    rc = reg_dmav1_get_dspp_blk(hw_cfg, (*(ctx)).idx, blk, num_of_mixers);
    if ((rc) == (((22 as i32)).wrapping_neg())) {
        __drm_err(((b"unable to determine LUTDMA DSPP blocks\n\0".as_ptr()) as *const u8));
        return rc;
    } else {
        if ((rc) == (((114 as i32)).wrapping_neg())) {
            return rc;
        } else {
            if (((*(num_of_mixers))) > ((((5 as i32)) as u32))) {
                __drm_err(((b"unable to process more than %d DSPP blocks\n\0".as_ptr()) as *const u8), (5 as i32));
                return ((22 as i32)).wrapping_neg();
            } else {
                if (((*(num_of_mixers))) > ((((1 as i32)) as u32))) {
                    memcpy(((dspp_list) as *mut core::ffi::c_void), (((((&raw mut (*(hw_cfg)).dspp)) as *mut *mut sde_hw_dspp)) as *const core::ffi::c_void), (((8u64)).wrapping_mul((((*(num_of_mixers))) as u64))));
                } else {
                    (*(dspp_list).wrapping_offset(((0 as i32)) as isize)) = ctx;
                }
            }
        }
    }
    return (0 as i32);
}

// source line 2212
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_dspp_sixzonev17(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut kick_off: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut sixzone: *mut drm_msm_sixzone = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_sixzone);
    let mut dspp_list: [*mut sde_hw_dspp; 5] = core::mem::zeroed::<[*mut sde_hw_dspp; 5]>();
    let mut reg: u32 = (0 as u32);
    let mut local_opcode: u32 = (0 as u32);
    let mut local_hold: u32 = (0 as u32);
    let mut num_of_mixers: u32 = 0 as u32;
    let mut blk: u32 = (0 as u32);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    rc = reg_dma_validate_sixzone_config(ctx, cfg, (((&raw mut (num_of_mixers))) as *mut u32), (((&raw mut (blk))) as *mut u32), (((&raw mut (dspp_list))) as *mut *mut sde_hw_dspp));
    if (rc) != 0 {
        return;
    }
    sixzone = (((*(hw_cfg)).payload) as *mut drm_msm_sixzone);
    dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        return;
    }
    (((*(dma_ops)).reset_reg_dma_buf).unwrap_unchecked())((*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((9 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)));
    {
        memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
        (dma_write_cfg).blk = blk;
        (dma_write_cfg).feature = (((9 as i32)) as u32);
        (dma_write_cfg).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((9 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
    }
    {
        (dma_write_cfg).ops = (0 as u32);
        (dma_write_cfg).blk_offset = (0 as u32);
        (dma_write_cfg).data_size = (0 as u32);
        (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    reg = (((67108864 as u64)) as u32);
    {
        (dma_write_cfg).ops = (((1 as i32)) as u32);
        (dma_write_cfg).blk_offset = ((*((*((*(ctx)).cap)).sblk)).sixzone).base;
        (dma_write_cfg).data_size = (((4u64)) as u32);
        (dma_write_cfg).data = (((&raw mut (reg))) as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"setting lut index failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    {
        (dma_write_cfg).ops = (((4 as i32)) as u32);
        (dma_write_cfg).blk_offset = ((((*((*((*(ctx)).cap)).sblk)).sixzone).base).wrapping_add((((4 as i32)) as u32)));
        (dma_write_cfg).data_size = (((3072 as u64)) as u32);
        (dma_write_cfg).data = (((&raw mut ((*((((&raw mut (*(sixzone)).curve)) as *mut drm_msm_sixzone_curve)).wrapping_offset(((0 as i32)) as isize))).p1)) as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (((2 as i32)) as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"write sixzone lut failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    {
        (dma_write_cfg).ops = (((2 as i32)) as u32);
        (dma_write_cfg).blk_offset = ((((*((*((*(ctx)).cap)).sblk)).sixzone).base).wrapping_add((((8 as i32)) as u32)));
        (dma_write_cfg).data_size = (((12 as u64)) as u32);
        (dma_write_cfg).data = (((&raw mut (*(sixzone)).threshold)) as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"write sixzone threshold failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    local_hold = (((((((((*(sixzone)).sat_hold) as u64)) & ((3 as u64)))) << (((12 as i32)) as u32))) as u32);
    { let __old = local_hold; let __nv = (__old | ((((((((((*(sixzone)).val_hold) as u64)) & ((3 as u64)))) << (((14 as i32)) as u32))) as u32))); local_hold = __nv; __nv };
    if ((((*(sixzone)).flags) & ((((1 as i32)) as u64)))) != 0 {
        { let __old = local_opcode; let __nv = (__old | ((((536870912 as u64)) as u32))); local_opcode = __nv; __nv };
    }
    if ((((*(sixzone)).flags) & ((((2 as i32)) as u64)))) != 0 {
        { let __old = local_opcode; let __nv = (__old | ((((1073741824 as u64)) as u32))); local_opcode = __nv; __nv };
    }
    if ((((*(sixzone)).flags) & ((((4 as i32)) as u64)))) != 0 {
        { let __old = local_opcode; let __nv = (__old | ((((2147483648 as u64)) as u32))); local_opcode = __nv; __nv };
    }
    if (local_opcode) != 0 {
        { let __old = local_opcode; let __nv = (__old | ((((1048576 as u64)) as u32))); local_opcode = __nv; __nv };
    } else {
        __drm_err(((b"Invalid six zone config 0x%x\n\0".as_ptr()) as *const u8), local_opcode);
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_of_mixers))) { break '__kf_loop_1; }
            blk = (*((((&raw mut (dspp_mapping))) as *mut u32)).wrapping_offset(((*((*((((&raw mut (dspp_list))) as *mut *mut sde_hw_dspp)).wrapping_offset((i) as isize)))).idx) as isize));
            {
                memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
                (dma_write_cfg).blk = blk;
                (dma_write_cfg).feature = (((9 as i32)) as u32);
                (dma_write_cfg).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((9 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
            }
            {
                (dma_write_cfg).ops = (0 as u32);
                (dma_write_cfg).blk_offset = (0 as u32);
                (dma_write_cfg).data_size = (0 as u32);
                (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
                (dma_write_cfg).inc = (0 as u32);
                (dma_write_cfg).wrap_size = (0 as u32);
                (dma_write_cfg).mask = (0 as u32);
            }
            rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
            if (rc) != 0 {
                __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
                return;
            }
            {
                (dma_write_cfg).ops = (((5 as i32)) as u32);
                (dma_write_cfg).blk_offset = ((((*((*((*(ctx)).cap)).sblk)).hsic).base).wrapping_add((((64 as i32)) as u32)));
                (dma_write_cfg).data_size = (((4u64)) as u32);
                (dma_write_cfg).data = (((&raw mut (local_hold))) as *mut u32);
                (dma_write_cfg).inc = (0 as u32);
                (dma_write_cfg).wrap_size = (0 as u32);
                (dma_write_cfg).mask = (((4095 as i32)) as u32);
            }
            rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
            if (rc) != 0 {
                __drm_err(((b"setting local_hold failed ret %d\n\0".as_ptr()) as *const u8), rc);
                return;
            }
            {
                (dma_write_cfg).ops = (((5 as i32)) as u32);
                (dma_write_cfg).blk_offset = ((*((*((*(ctx)).cap)).sblk)).hsic).base;
                (dma_write_cfg).data_size = (((4u64)) as u32);
                (dma_write_cfg).data = (((&raw mut (local_opcode))) as *mut u32);
                (dma_write_cfg).inc = (0 as u32);
                (dma_write_cfg).wrap_size = (0 as u32);
                (dma_write_cfg).mask = (((535822335 as i32)) as u32);
            }
            rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
            if (rc) != 0 {
                __drm_err(((b"setting local_opcode failed ret %d\n\0".as_ptr()) as *const u8), rc);
                return;
            }
        }
    }
    {
        memset((((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
        (kick_off).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
        (kick_off).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((9 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
        (kick_off).op = (((1 as i32)) as u32);
        (kick_off).dma_type = (0 as u32);
        (kick_off).queue_select = (0 as u32);
        (kick_off).trigger_mode = (0 as u32);
        (kick_off).feature = (((9 as i32)) as u32);
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_dspp_sixzonev17\0".as_ptr()) as *const u8), (2331 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (1 as i32), (3235823343 as u32));
    rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
    if (rc) != 0 {
        __drm_err(((b"failed to kick off ret %d\n\0".as_ptr()) as *const u8), rc);
    }
}

// source line 2337
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav2_setup_dspp_sixzonev2(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut hw_cfg: *mut sde_hw_cp_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_cp_cfg);
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut sixzone: *mut drm_msm_sixzone = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_sixzone);
    let mut dspp_list: [*mut sde_hw_dspp; 5] = core::mem::zeroed::<[*mut sde_hw_dspp; 5]>();
    let mut local_opcode: u32 = 0 as u32;
    let mut local_hold: u32 = 0 as u32;
    let mut sv_ctl: u32 = 0 as u32;
    let mut num_of_mixers: u32 = 0 as u32;
    let mut blk: u32 = 0 as u32;
    let mut len: u32 = 0 as u32;
    let mut transfer_size_bytes: u32 = 0 as u32;
    let mut modify_blk: u32 = 0 as u32;
    let mut data: *mut u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut k: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit: {
        hw_cfg = ((cfg) as *mut sde_hw_cp_cfg);
        local_opcode = (0 as u32);
        local_hold = (0 as u32);
        sv_ctl = (0 as u32);
        blk = (0 as u32);
        data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
        rc = reg_dma_validate_sixzone_config(ctx, cfg, (((&raw mut (num_of_mixers))) as *mut u32), (((&raw mut (blk))) as *mut u32), (((&raw mut (dspp_list))) as *mut *mut sde_hw_dspp));
        if (rc) != 0 {
            return;
        }
        sixzone = (((*(hw_cfg)).payload) as *mut drm_msm_sixzone);
        dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
        if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
            return;
        }
        (((*(dma_ops)).reset_reg_dma_buf).unwrap_unchecked())((*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((9 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)));
        {
            memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
            (dma_write_cfg).blk = blk;
            (dma_write_cfg).feature = (((9 as i32)) as u32);
            (dma_write_cfg).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((9 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
        }
        {
            (dma_write_cfg).ops = (0 as u32);
            (dma_write_cfg).blk_offset = (0 as u32);
            (dma_write_cfg).data_size = (0 as u32);
            (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
            (dma_write_cfg).inc = (0 as u32);
            (dma_write_cfg).wrap_size = (0 as u32);
            (dma_write_cfg).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
        if (rc) != 0 {
            __drm_err(((b"write decode select for sixzone failed ret %d\n\0".as_ptr()) as *const u8), rc);
            return;
        }
        len = (((3840 as u64)) as u32);
        transfer_size_bytes = (((20 as u64)) as u32);
        if ({ let __a: u32 = len; let __b: u32 = transfer_size_bytes; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0 {
            len = ((len).wrapping_add(((transfer_size_bytes).wrapping_sub({ let __a: u32 = len; let __b: u32 = transfer_size_bytes; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }))));
        }
        data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(((len) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(((len) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut u16);
        if (!(!(data).is_null())) {
            __drm_err(((b"Allocating memory for sixzone data failed!\0".as_ptr()) as *const u8));
            return;
        }
        {
            { { let __v: i32 = (0 as i32); j = __v; __v }; { let __v: i32 = (0 as i32); k = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((j) < ((384 as i32)))) { break '__kf_loop_1; }
                (*(data).wrapping_offset(({ let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }) as isize)) = ((((((*((((&raw mut (*(sixzone)).curve)) as *mut drm_msm_sixzone_curve)).wrapping_offset((j) as isize))).p0) << (((4 as i32)) as u32))) as u16);
                (*(data).wrapping_offset(({ let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }) as isize)) = ((((((((*((((&raw mut (*(sixzone)).curve)) as *mut drm_msm_sixzone_curve)).wrapping_offset((j) as isize))).p1) >> (((16 as i32)) as u32))) << (((4 as i32)) as u32))) as u16);
                (*(data).wrapping_offset(({ let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }) as isize)) = (((((*((((&raw mut (*(sixzone)).curve_p2)) as *mut u32)).wrapping_offset((j) as isize))) << (((4 as i32)) as u32))) as u16);
                (*(data).wrapping_offset(({ let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }) as isize)) = (((((((*((((&raw mut (*(sixzone)).curve_p2)) as *mut u32)).wrapping_offset((j) as isize))) >> (((16 as i32)) as u32))) << (((4 as i32)) as u32))) as u16);
                (*(data).wrapping_offset(({ let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }) as isize)) = ((((((*((((&raw mut (*(sixzone)).curve)) as *mut drm_msm_sixzone_curve)).wrapping_offset((j) as isize))).p1) << (((4 as i32)) as u32))) as u16);
            }
        }
        {
            (dma_write_cfg).ops = (((6 as i32)) as u32);
            (dma_write_cfg).blk_offset = (0 as u32);
            (dma_write_cfg).data_size = len;
            (dma_write_cfg).data = ((data) as *mut u32);
            (dma_write_cfg).inc = (0 as u32);
            (dma_write_cfg).wrap_size = (0 as u32);
            (dma_write_cfg).mask = (0 as u32);
        }
        (dma_write_cfg).table_sel = (0 as u32);
        (dma_write_cfg).block_sel = (((3 as i32)) as u32);
        (dma_write_cfg).trans_size = (((5 as i32)) as u32);
        (dma_write_cfg).lut_size = { let __a: u32 = len; let __b: u32 = transfer_size_bytes; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
        if (rc) != 0 {
            __drm_err(((b"lut write for sixzone failed ret %d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_exit;
        }
        {
            (dma_write_cfg).ops = (((1 as i32)) as u32);
            (dma_write_cfg).blk_offset = ((((*((*((*(ctx)).cap)).sblk)).sixzone).base).wrapping_add((((8 as i32)) as u32)));
            (dma_write_cfg).data_size = (((4u64)) as u32);
            (dma_write_cfg).data = (((&raw mut (*(sixzone)).threshold)) as *mut u32);
            (dma_write_cfg).inc = (0 as u32);
            (dma_write_cfg).wrap_size = (0 as u32);
            (dma_write_cfg).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
        if (rc) != 0 {
            __drm_err(((b"write sixzone threshold failed ret %d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_exit;
        }
        {
            (dma_write_cfg).ops = (((1 as i32)) as u32);
            (dma_write_cfg).blk_offset = ((((*((*((*(ctx)).cap)).sblk)).sixzone).base).wrapping_add((((12 as i32)) as u32)));
            (dma_write_cfg).data_size = (((4u64)) as u32);
            (dma_write_cfg).data = (((&raw mut (*(sixzone)).adjust_p0)) as *mut u32);
            (dma_write_cfg).inc = (0 as u32);
            (dma_write_cfg).wrap_size = (0 as u32);
            (dma_write_cfg).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
        if (rc) != 0 {
            __drm_err(((b"write sixzone adjust p0 failed ret %d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_exit;
        }
        {
            (dma_write_cfg).ops = (((1 as i32)) as u32);
            (dma_write_cfg).blk_offset = ((((*((*((*(ctx)).cap)).sblk)).sixzone).base).wrapping_add((((16 as i32)) as u32)));
            (dma_write_cfg).data_size = (((4u64)) as u32);
            (dma_write_cfg).data = (((&raw mut (*(sixzone)).adjust_p1)) as *mut u32);
            (dma_write_cfg).inc = (0 as u32);
            (dma_write_cfg).wrap_size = (0 as u32);
            (dma_write_cfg).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
        if (rc) != 0 {
            __drm_err(((b"write sixzone adjust p1 failed ret %d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_exit;
        }
        {
            (dma_write_cfg).ops = (((1 as i32)) as u32);
            (dma_write_cfg).blk_offset = ((((*((*((*(ctx)).cap)).sblk)).sixzone).base).wrapping_add((((20 as i32)) as u32)));
            (dma_write_cfg).data_size = (((4u64)) as u32);
            (dma_write_cfg).data = (((&raw mut (*(sixzone)).sat_adjust_p0)) as *mut u32);
            (dma_write_cfg).inc = (0 as u32);
            (dma_write_cfg).wrap_size = (0 as u32);
            (dma_write_cfg).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
        if (rc) != 0 {
            __drm_err(((b"write sixzone saturation adjust p0 failed ret %d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_exit;
        }
        {
            (dma_write_cfg).ops = (((1 as i32)) as u32);
            (dma_write_cfg).blk_offset = ((((*((*((*(ctx)).cap)).sblk)).sixzone).base).wrapping_add((((24 as i32)) as u32)));
            (dma_write_cfg).data_size = (((4u64)) as u32);
            (dma_write_cfg).data = (((&raw mut (*(sixzone)).sat_adjust_p1)) as *mut u32);
            (dma_write_cfg).inc = (0 as u32);
            (dma_write_cfg).wrap_size = (0 as u32);
            (dma_write_cfg).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
        if (rc) != 0 {
            __drm_err(((b"write sixzone saturation adjust p1 failed ret %d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_exit;
        }
        if ((((*(sixzone)).flags) & ((((8 as i32)) as u64)))) != 0 {
            { let __old = sv_ctl; let __nv = (__old | ((((1 as u64)) as u32))); sv_ctl = __nv; __nv };
        }
        {
            (dma_write_cfg).ops = (((1 as i32)) as u32);
            (dma_write_cfg).blk_offset = ((((*((*((*(ctx)).cap)).sblk)).sixzone).base).wrapping_add((((32 as i32)) as u32)));
            (dma_write_cfg).data_size = (((4u64)) as u32);
            (dma_write_cfg).data = (((&raw mut (sv_ctl))) as *mut u32);
            (dma_write_cfg).inc = (0 as u32);
            (dma_write_cfg).wrap_size = (0 as u32);
            (dma_write_cfg).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
        if (rc) != 0 {
            __drm_err(((b"sv enable write failed for sixzone ret %d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_exit;
        }
        local_hold = (((((((((*(sixzone)).sat_hold) as u64)) & ((3 as u64)))) << (((12 as i32)) as u32))) as u32);
        { let __old = local_hold; let __nv = (__old | ((((((((((*(sixzone)).val_hold) as u64)) & ((3 as u64)))) << (((14 as i32)) as u32))) as u32))); local_hold = __nv; __nv };
        if ((((*(sixzone)).flags) & ((((1 as i32)) as u64)))) != 0 {
            { let __old = local_opcode; let __nv = (__old | ((((536870912 as u64)) as u32))); local_opcode = __nv; __nv };
        }
        if ((((*(sixzone)).flags) & ((((2 as i32)) as u64)))) != 0 {
            { let __old = local_opcode; let __nv = (__old | ((((1073741824 as u64)) as u32))); local_opcode = __nv; __nv };
        }
        if ((((*(sixzone)).flags) & ((((4 as i32)) as u64)))) != 0 {
            { let __old = local_opcode; let __nv = (__old | ((((2147483648 as u64)) as u32))); local_opcode = __nv; __nv };
        }
        if (local_opcode) != 0 {
            { let __old = local_opcode; let __nv = (__old | ((((1048576 as u64)) as u32))); local_opcode = __nv; __nv };
        } else {
            __drm_err(((b"Invalid six zone config 0x%x\n\0".as_ptr()) as *const u8), local_opcode);
            break '__lbl_exit;
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (num_of_mixers))) { break '__kf_loop_2; }
                modify_blk = (*((((&raw mut (dspp_mapping))) as *mut u32)).wrapping_offset(((*((*((((&raw mut (dspp_list))) as *mut *mut sde_hw_dspp)).wrapping_offset((i) as isize)))).idx) as isize));
                {
                    memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
                    (dma_write_cfg).blk = modify_blk;
                    (dma_write_cfg).feature = (((9 as i32)) as u32);
                    (dma_write_cfg).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((9 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
                }
                {
                    (dma_write_cfg).ops = (0 as u32);
                    (dma_write_cfg).blk_offset = (0 as u32);
                    (dma_write_cfg).data_size = (0 as u32);
                    (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
                    (dma_write_cfg).inc = (0 as u32);
                    (dma_write_cfg).wrap_size = (0 as u32);
                    (dma_write_cfg).mask = (0 as u32);
                }
                rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
                if (rc) != 0 {
                    __drm_err(((b"write decode select failed for sixzone ret %d\n\0".as_ptr()) as *const u8), rc);
                    break '__lbl_exit;
                }
                {
                    (dma_write_cfg).ops = (((5 as i32)) as u32);
                    (dma_write_cfg).blk_offset = ((((*((*((*(ctx)).cap)).sblk)).hsic).base).wrapping_add((((64 as i32)) as u32)));
                    (dma_write_cfg).data_size = (((4u64)) as u32);
                    (dma_write_cfg).data = (((&raw mut (local_hold))) as *mut u32);
                    (dma_write_cfg).inc = (0 as u32);
                    (dma_write_cfg).wrap_size = (0 as u32);
                    (dma_write_cfg).mask = (((4095 as i32)) as u32);
                }
                rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
                if (rc) != 0 {
                    __drm_err(((b"setting local_hold failed for sixzone ret %d\n\0".as_ptr()) as *const u8), rc);
                    break '__lbl_exit;
                }
                {
                    (dma_write_cfg).ops = (((5 as i32)) as u32);
                    (dma_write_cfg).blk_offset = ((*((*((*(ctx)).cap)).sblk)).hsic).base;
                    (dma_write_cfg).data_size = (((4u64)) as u32);
                    (dma_write_cfg).data = (((&raw mut (local_opcode))) as *mut u32);
                    (dma_write_cfg).inc = (0 as u32);
                    (dma_write_cfg).wrap_size = (0 as u32);
                    (dma_write_cfg).mask = (((535822335 as i32)) as u32);
                }
                rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
                if (rc) != 0 {
                    __drm_err(((b"setting local_opcode failed for sixzone ret %d\n\0".as_ptr()) as *const u8), rc);
                    break '__lbl_exit;
                }
            }
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav2_setup_dspp_sixzonev2\0".as_ptr()) as *const u8), (2524 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (1 as i32), (3235823343 as u32));
        _perform_sbdma_kickoff(ctx, hw_cfg, dma_ops, blk, (((9 as i32)) as u32));
    } // label: exit
    kvfree(((data) as *const core::ffi::c_void));
}

// source line 2531
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_deinit_dspp_ops(mut ctx: *mut sde_hw_dspp) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    if (((((*(ctx)).idx) >= ((((5 as i32)) as u32)))) || ((((*(ctx)).dpu_idx) >= ((((2 as i32)) as u32))))) {
        __drm_err(((b"invalid dspp idx %x max %xd dpu idx %x max %xd\n\0".as_ptr()) as *const u8), (*(ctx)).idx, (5 as i32), (*(ctx)).dpu_idx, (2 as i32));
        return ((22 as i32)).wrapping_neg();
    }
    dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        return ((95 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((25 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset((i) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            (((*(dma_ops)).dealloc_reg_dma).unwrap_unchecked())((*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset((i) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)), (*(ctx)).dpu_idx);
            (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset((i) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_reg_dma_buffer);
        }
    }
    return (0 as i32);
}

// source line 2555
unsafe extern "C" fn __setup_dspp_memcol(mut ctx: *mut sde_hw_dspp, mut r#type: u32, mut hw_cfg: *mut sde_hw_cp_cfg) {
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut kick_off: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    let mut memcolor: *mut drm_msm_memcol = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_memcol);
    let mut dspp_list: [*mut sde_hw_dspp; 5] = core::mem::zeroed::<[*mut sde_hw_dspp; 5]>();
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut addr: u32 = (0 as u32);
    let mut idx: u32 = (0 as u32);
    let mut hold: u32 = (0 as u32);
    let mut hold_shift: u32 = (0 as u32);
    let mut mask: u32 = (((65535 as i32)) as u32);
    let mut opcode: u32 = (0 as u32);
    let mut opcode_mask: u32 = (4294967295 as u32);
    let mut num_of_mixers: u32 = 0 as u32;
    let mut blk: u32 = (0 as u32);
    match ((r#type) as i128) {
        5 => '__kf_sw_1: {
            idx = (0 as u32);
            { let __old = opcode; let __nv = (__old | ((((32 as u64)) as u32))); opcode = __nv; __nv };
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            idx = (((1 as i32)) as u32);
            { let __old = opcode; let __nv = (__old | ((((128 as u64)) as u32))); opcode = __nv; __nv };
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            idx = (((2 as i32)) as u32);
            { let __old = opcode; let __nv = (__old | ((((64 as u64)) as u32))); opcode = __nv; __nv };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __drm_err(((b"Invalid memory color type %d\n\0".as_ptr()) as *const u8), r#type);
            return;
        },
    }
    rc = reg_dmav1_get_dspp_blk(hw_cfg, (*(ctx)).idx, (((&raw mut (blk))) as *mut u32), (((&raw mut (num_of_mixers))) as *mut u32));
    if ((rc) == (((22 as i32)).wrapping_neg())) {
        __drm_err(((b"unable to determine LUTDMA DSPP blocks\n\0".as_ptr()) as *const u8));
        return;
    } else {
        if ((rc) == (((114 as i32)).wrapping_neg())) {
            return;
        } else {
            if ((num_of_mixers) > ((((5 as i32)) as u32))) {
                __drm_err(((b"unable to process more than %d DSPP blocks\n\0".as_ptr()) as *const u8), (5 as i32));
                return;
            } else {
                if ((num_of_mixers) > ((((1 as i32)) as u32))) {
                    memcpy((((((&raw mut (dspp_list))) as *mut *mut sde_hw_dspp)) as *mut core::ffi::c_void), (((((&raw mut (*(hw_cfg)).dspp)) as *mut *mut sde_hw_dspp)) as *const core::ffi::c_void), (((8u64)).wrapping_mul(((num_of_mixers) as u64))));
                } else {
                    (*((((&raw mut (dspp_list))) as *mut *mut sde_hw_dspp)).wrapping_offset(((0 as i32)) as isize)) = ctx;
                }
            }
        }
    }
    dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        return;
    }
    (((*(dma_ops)).reset_reg_dma_buf).unwrap_unchecked())((*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset((r#type) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)));
    {
        memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
        (dma_write_cfg).blk = blk;
        (dma_write_cfg).feature = r#type;
        (dma_write_cfg).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset((r#type) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
    }
    {
        (dma_write_cfg).ops = (0 as u32);
        (dma_write_cfg).blk_offset = (0 as u32);
        (dma_write_cfg).data_size = (0 as u32);
        (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    memcolor = (((*(hw_cfg)).payload) as *mut drm_msm_memcol);
    addr = ((((*((*((*(ctx)).cap)).sblk)).memcolor).base).wrapping_add(((idx).wrapping_mul((((20 as i32)) as u32)))));
    {
        (dma_write_cfg).ops = (((2 as i32)) as u32);
        (dma_write_cfg).blk_offset = addr;
        (dma_write_cfg).data_size = (((8 as u64)) as u32);
        (dma_write_cfg).data = (((&raw mut (*(memcolor)).color_adjust_p0)) as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"setting color_adjust_p0 failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    { let __old = addr; let __nv = __old.wrapping_add((((8 as i32)) as u32)); addr = __nv; __nv };
    {
        (dma_write_cfg).ops = (((2 as i32)) as u32);
        (dma_write_cfg).blk_offset = addr;
        (dma_write_cfg).data_size = (((12 as u64)) as u32);
        (dma_write_cfg).data = (((&raw mut (*(memcolor)).hue_region)) as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"setting color_adjust_p0 failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    addr = ((((((*((*((*(ctx)).cap)).sblk)).memcolor).base).wrapping_add((((60 as i32)) as u32)))).wrapping_add(((idx).wrapping_mul((((8 as i32)) as u32)))));
    {
        (dma_write_cfg).ops = (((2 as i32)) as u32);
        (dma_write_cfg).blk_offset = addr;
        (dma_write_cfg).data_size = (((8 as u64)) as u32);
        (dma_write_cfg).data = (((&raw mut (*(memcolor)).color_adjust_p2)) as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"setting color_adjust_p0 failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    addr = ((((*((*((*(ctx)).cap)).sblk)).hsic).base).wrapping_add((((64 as i32)) as u32)));
    hold_shift = ((idx).wrapping_mul((((4 as i32)) as u32)));
    hold = (((((((((*(memcolor)).sat_hold) as u64)) & ((3 as u64)))) << ((hold_shift) as u32))) as u32);
    { let __old = hold; let __nv = (__old | ((((((((((*(memcolor)).val_hold) as u64)) & ((3 as u64)))) << ((((hold_shift).wrapping_add((((2 as i32)) as u32)))) as u32))) as u32))); hold = __nv; __nv };
    { let __old = mask; let __nv = (__old & ((((!((((15 as u64)) << ((hold_shift) as u32))))) as u32))); mask = __nv; __nv };
    { let __old = opcode; let __nv = (__old | ((((1048576 as u64)) as u32))); opcode = __nv; __nv };
    { let __old = opcode_mask; let __nv = (__old & ((!(opcode)))); opcode_mask = __nv; __nv };
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_of_mixers))) { break '__kf_loop_2; }
            blk = (*((((&raw mut (dspp_mapping))) as *mut u32)).wrapping_offset(((*((*((((&raw mut (dspp_list))) as *mut *mut sde_hw_dspp)).wrapping_offset((i) as isize)))).idx) as isize));
            {
                memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
                (dma_write_cfg).blk = blk;
                (dma_write_cfg).feature = r#type;
                (dma_write_cfg).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset((r#type) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
            }
            {
                (dma_write_cfg).ops = (0 as u32);
                (dma_write_cfg).blk_offset = (0 as u32);
                (dma_write_cfg).data_size = (0 as u32);
                (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
                (dma_write_cfg).inc = (0 as u32);
                (dma_write_cfg).wrap_size = (0 as u32);
                (dma_write_cfg).mask = (0 as u32);
            }
            rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
            if (rc) != 0 {
                __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
                return;
            }
            {
                (dma_write_cfg).ops = (((5 as i32)) as u32);
                (dma_write_cfg).blk_offset = addr;
                (dma_write_cfg).data_size = (((4u64)) as u32);
                (dma_write_cfg).data = (((&raw mut (hold))) as *mut u32);
                (dma_write_cfg).inc = (0 as u32);
                (dma_write_cfg).wrap_size = (0 as u32);
                (dma_write_cfg).mask = mask;
            }
            rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
            if (rc) != 0 {
                __drm_err(((b"setting color_adjust_p0 failed ret %d\n\0".as_ptr()) as *const u8), rc);
                return;
            }
            {
                (dma_write_cfg).ops = (((5 as i32)) as u32);
                (dma_write_cfg).blk_offset = ((*((*((*(ctx)).cap)).sblk)).hsic).base;
                (dma_write_cfg).data_size = (((4u64)) as u32);
                (dma_write_cfg).data = (((&raw mut (opcode))) as *mut u32);
                (dma_write_cfg).inc = (0 as u32);
                (dma_write_cfg).wrap_size = (0 as u32);
                (dma_write_cfg).mask = opcode_mask;
            }
            rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
            if (rc) != 0 {
                __drm_err(((b"setting opcode failed ret %d\n\0".as_ptr()) as *const u8), rc);
                return;
            }
        }
    }
    {
        memset((((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
        (kick_off).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
        (kick_off).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset((r#type) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
        (kick_off).op = (((1 as i32)) as u32);
        (kick_off).dma_type = (0 as u32);
        (kick_off).queue_select = (0 as u32);
        (kick_off).trigger_mode = (0 as u32);
        (kick_off).feature = r#type;
    }
    rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
    if (rc) != 0 {
        __drm_err(((b"failed to kick off ret %d\n\0".as_ptr()) as *const u8), rc);
    }
}

// source line 2703
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_dspp_memcol_skinv17(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut opcode: u32 = (0 as u32);
    let mut rc: i32 = 0 as i32;
    if (((!(!(ctx).is_null()))) || ((!(!(cfg).is_null())))) {
        __drm_err(((b"invalid param ctx %pK cfg %pK\n\0".as_ptr()) as *const u8), ctx, cfg);
        return;
    }
    rc = reg_dma_dspp_check(ctx, cfg, (((5 as i32)) as u32));
    if (rc) != 0 {
        return;
    }
    opcode = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((*((*((*(ctx)).cap)).sblk)).hsic).base)) as u32);
    if (!(!((*(hw_cfg)).payload).is_null())) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"disable memcolor skin feature\n\0".as_ptr()) as *const u8));
        { let __old = opcode; let __nv = (__old & ((((!((32 as u64)))) as u32))); opcode = __nv; __nv };
        if (!((((((opcode) as u64)) & ((4261478624 as u64)))) != 0)) {
            { let __old = opcode; let __nv = (__old & ((((!((1048576 as u64)))) as u32))); opcode = __nv; __nv };
        }
        sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((*((*((*(ctx)).cap)).sblk)).hsic).base, opcode, ((b"ctx->cap->sblk->hsic.base\0".as_ptr()) as *const u8));
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_dspp_memcol_skinv17\0".as_ptr()) as *const u8), (2726 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (0 as i32), (3235823343 as u32));
        return;
    }
    if (((((*(hw_cfg)).len) as u64)) != ((48u64))) {
        __drm_err(((b"invalid size of payload len %d exp %zd\n\0".as_ptr()) as *const u8), (*(hw_cfg)).len, (48u64));
        return;
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_dspp_memcol_skinv17\0".as_ptr()) as *const u8), (2736 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (1 as i32), (3235823343 as u32));
    __setup_dspp_memcol(ctx, (((5 as i32)) as u32), hw_cfg);
}

// source line 2740
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_dspp_memcol_skyv17(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut opcode: u32 = (0 as u32);
    let mut rc: i32 = 0 as i32;
    if (((!(!(ctx).is_null()))) || ((!(!(cfg).is_null())))) {
        __drm_err(((b"invalid param ctx %pK cfg %pK\n\0".as_ptr()) as *const u8), ctx, cfg);
        return;
    }
    rc = reg_dma_dspp_check(ctx, cfg, (((6 as i32)) as u32));
    if (rc) != 0 {
        return;
    }
    opcode = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((*((*((*(ctx)).cap)).sblk)).hsic).base)) as u32);
    if (!(!((*(hw_cfg)).payload).is_null())) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"disable memcolor sky feature\n\0".as_ptr()) as *const u8));
        { let __old = opcode; let __nv = (__old & ((((!((128 as u64)))) as u32))); opcode = __nv; __nv };
        if (!((((((opcode) as u64)) & ((4261478624 as u64)))) != 0)) {
            { let __old = opcode; let __nv = (__old & ((((!((1048576 as u64)))) as u32))); opcode = __nv; __nv };
        }
        sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((*((*((*(ctx)).cap)).sblk)).hsic).base, opcode, ((b"ctx->cap->sblk->hsic.base\0".as_ptr()) as *const u8));
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_dspp_memcol_skyv17\0".as_ptr()) as *const u8), (2763 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (0 as i32), (3235823343 as u32));
        return;
    }
    if (((((*(hw_cfg)).len) as u64)) != ((48u64))) {
        __drm_err(((b"invalid size of payload len %d exp %zd\n\0".as_ptr()) as *const u8), (*(hw_cfg)).len, (48u64));
        return;
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_dspp_memcol_skyv17\0".as_ptr()) as *const u8), (2773 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (1 as i32), (3235823343 as u32));
    __setup_dspp_memcol(ctx, (((6 as i32)) as u32), hw_cfg);
}

// source line 2777
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_dspp_memcol_folv17(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut opcode: u32 = (0 as u32);
    let mut rc: i32 = 0 as i32;
    if (((!(!(ctx).is_null()))) || ((!(!(cfg).is_null())))) {
        __drm_err(((b"invalid param ctx %pK cfg %pK\n\0".as_ptr()) as *const u8), ctx, cfg);
        return;
    }
    rc = reg_dma_dspp_check(ctx, cfg, (((7 as i32)) as u32));
    if (rc) != 0 {
        return;
    }
    opcode = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((*((*((*(ctx)).cap)).sblk)).hsic).base)) as u32);
    if (!(!((*(hw_cfg)).payload).is_null())) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"disable memcolor foliage feature\n\0".as_ptr()) as *const u8));
        { let __old = opcode; let __nv = (__old & ((((!((64 as u64)))) as u32))); opcode = __nv; __nv };
        if (!((((((opcode) as u64)) & ((4261478624 as u64)))) != 0)) {
            { let __old = opcode; let __nv = (__old & ((((!((1048576 as u64)))) as u32))); opcode = __nv; __nv };
        }
        sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((*((*((*(ctx)).cap)).sblk)).hsic).base, opcode, ((b"ctx->cap->sblk->hsic.base\0".as_ptr()) as *const u8));
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_dspp_memcol_folv17\0".as_ptr()) as *const u8), (2800 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (0 as i32), (3235823343 as u32));
        return;
    }
    if (((((*(hw_cfg)).len) as u64)) != ((48u64))) {
        __drm_err(((b"invalid size of payload len %d exp %zd\n\0".as_ptr()) as *const u8), (*(hw_cfg)).len, (48u64));
        return;
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_dspp_memcol_folv17\0".as_ptr()) as *const u8), (2810 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (1 as i32), (3235823343 as u32));
    __setup_dspp_memcol(ctx, (((7 as i32)) as u32), hw_cfg);
}

// source line 2814
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_dspp_memcol_protv17(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut kick_off: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    let mut memcolor: *mut drm_msm_memcol = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_memcol);
    let mut rc: i32 = 0 as i32;
    let mut opcode: u32 = (0 as u32);
    let mut opcode_mask: u32 = (4294967295 as u32);
    if (((!(!(ctx).is_null()))) || ((!(!(cfg).is_null())))) {
        __drm_err(((b"invalid param ctx %pK cfg %pK\n\0".as_ptr()) as *const u8), ctx, cfg);
        return;
    }
    rc = reg_dma_dspp_check(ctx, cfg, (((8 as i32)) as u32));
    if (rc) != 0 {
        return;
    }
    opcode = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((*((*((*(ctx)).cap)).sblk)).hsic).base)) as u32);
    if (!(!((*(hw_cfg)).payload).is_null())) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"disable memcolor prot feature\n\0".as_ptr()) as *const u8));
        { let __old = opcode; let __nv = (__old & ((((!((29753352 as u64)))) as u32))); opcode = __nv; __nv };
        if (!((((((opcode) as u64)) & ((4261478624 as u64)))) != 0)) {
            { let __old = opcode; let __nv = (__old & ((((!((1048576 as u64)))) as u32))); opcode = __nv; __nv };
        }
        sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((*((*((*(ctx)).cap)).sblk)).hsic).base, opcode, ((b"ctx->cap->sblk->hsic.base\0".as_ptr()) as *const u8));
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_dspp_memcol_protv17\0".as_ptr()) as *const u8), (2841 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (0 as i32), (3235823343 as u32));
        return;
    }
    if (((((*(hw_cfg)).len) as u64)) != ((48u64))) {
        __drm_err(((b"invalid size of payload len %d exp %zd\n\0".as_ptr()) as *const u8), (*(hw_cfg)).len, (48u64));
        return;
    }
    memcolor = (((*(hw_cfg)).payload) as *mut drm_msm_memcol);
    opcode = (0 as u32);
    if ((*(memcolor)).prot_flags) != 0 {
        if ((((*(memcolor)).prot_flags) & ((((1 as i32)) as u64)))) != 0 {
            { let __old = opcode; let __nv = (__old | ((((4194304 as u64)) as u32))); opcode = __nv; __nv };
        }
        if ((((*(memcolor)).prot_flags) & ((((2 as i32)) as u64)))) != 0 {
            { let __old = opcode; let __nv = (__old | ((((8388608 as u64)) as u32))); opcode = __nv; __nv };
        }
        if ((((*(memcolor)).prot_flags) & ((((4 as i32)) as u64)))) != 0 {
            { let __old = opcode; let __nv = (__old | ((((16777216 as u64)) as u32))); opcode = __nv; __nv };
        }
        if ((((*(memcolor)).prot_flags) & ((((8 as i32)) as u64)))) != 0 {
            { let __old = opcode; let __nv = (__old | ((((262144 as u64)) as u32))); opcode = __nv; __nv };
        }
        if ((((*(memcolor)).prot_flags) & ((((16 as i32)) as u64)))) != 0 {
            { let __old = opcode; let __nv = (__old | ((((131072 as u64)) as u32))); opcode = __nv; __nv };
        }
        if ((((*(memcolor)).prot_flags) & ((((32 as i32)) as u64)))) != 0 {
            { let __old = opcode; let __nv = (__old | ((((8 as u64)) as u32))); opcode = __nv; __nv };
        }
    }
    if (!((opcode) != 0)) {
        __drm_err(((b"Invalid memcolor prot config 0x%x\n\0".as_ptr()) as *const u8), opcode);
        return;
    }
    { let __old = opcode; let __nv = (__old | ((((1048576 as u64)) as u32))); opcode = __nv; __nv };
    { let __old = opcode_mask; let __nv = (__old & ((((!((29753352 as u64)))) as u32))); opcode_mask = __nv; __nv };
    dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        return;
    }
    (((*(dma_ops)).reset_reg_dma_buf).unwrap_unchecked())((*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((8 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)));
    {
        memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
        (dma_write_cfg).blk = (*((((&raw mut (dspp_mapping))) as *mut u32)).wrapping_offset(((*(ctx)).idx) as isize));
        (dma_write_cfg).feature = (((8 as i32)) as u32);
        (dma_write_cfg).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((8 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
    }
    {
        (dma_write_cfg).ops = (0 as u32);
        (dma_write_cfg).blk_offset = (0 as u32);
        (dma_write_cfg).data_size = (0 as u32);
        (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    {
        (dma_write_cfg).ops = (((5 as i32)) as u32);
        (dma_write_cfg).blk_offset = ((*((*((*(ctx)).cap)).sblk)).hsic).base;
        (dma_write_cfg).data_size = (((4u64)) as u32);
        (dma_write_cfg).data = (((&raw mut (opcode))) as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = opcode_mask;
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"setting opcode failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    {
        memset((((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
        (kick_off).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
        (kick_off).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((8 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
        (kick_off).op = (((1 as i32)) as u32);
        (kick_off).dma_type = (0 as u32);
        (kick_off).queue_select = (0 as u32);
        (kick_off).trigger_mode = (0 as u32);
        (kick_off).feature = (((8 as i32)) as u32);
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_dspp_memcol_protv17\0".as_ptr()) as *const u8), (2903 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (1 as i32), (3235823343 as u32));
    rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
    if (rc) != 0 {
        __drm_err(((b"failed to kick off ret %d\n\0".as_ptr()) as *const u8), rc);
    }
}

// source line 2909
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_init_sspp_op_v4(mut feature: i32, mut ctx: *mut sde_hw_pipe) -> i32 {
    let mut rc: i32 = ((524 as i32)).wrapping_neg();
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut is_supported: bool = ((0 as i32)) != 0;
    let mut blk: u32 = 0 as u32;
    let mut i: u32 = (0 as u32);
    if ((((((feature) >= ((42 as i32)))) || ((((*(ctx)).idx) >= ((((15 as i32)) as u32)))))) || ((((*(ctx)).dpu_idx) >= ((((2 as i32)) as u32))))) {
        __drm_err(((b"invalid feature %x max %x sspp idx %x max %xd dpu idx %x max %xd\n\0".as_ptr()) as *const u8), feature, (42 as i32), (*(ctx)).idx, (15 as i32), (*(ctx)).dpu_idx, (2 as i32));
        return rc;
    }
    if (((*((((&raw mut (sspp_feature_map))) as *mut u32)).wrapping_offset((feature) as isize))) >= ((((25 as i32)) as u32))) {
        __drm_err(((b"invalid feature map %d for feature %d\n\0".as_ptr()) as *const u8), (*((((&raw mut (sspp_feature_map))) as *mut u32)).wrapping_offset((feature) as isize)), feature);
        return ((524 as i32)).wrapping_neg();
    }
    dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        return ((524 as i32)).wrapping_neg();
    }
    blk = (*((((&raw mut (sspp_mapping))) as *mut u32)).wrapping_offset(((*(ctx)).idx) as isize));
    rc = (((*(dma_ops)).check_support).unwrap_unchecked())((*((((&raw mut (sspp_feature_map))) as *mut u32)).wrapping_offset((feature) as isize)), blk, (((&raw mut (is_supported))) as *mut bool));
    if (!((rc) != 0)) {
        rc = (if (((is_supported) as i32)) != 0 { (0 as i32) } else { ((524 as i32)).wrapping_neg() });
    }
    if (!((rc) != 0)) {
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((3 as i32)) as u32)))) { break '__kf_loop_1; }
                rc = reg_dma_buf_init((((((((((((((((((((&raw mut (sspp_buf))) as *mut [[[*mut sde_reg_dma_buffer; 2]; 15]; 25])).wrapping_offset((i) as isize))) as *mut [[*mut sde_reg_dma_buffer; 2]; 15])).wrapping_offset(((*((((&raw mut (sspp_feature_map))) as *mut u32)).wrapping_offset((feature) as isize))) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize))) as *mut *mut sde_reg_dma_buffer), (*((((&raw mut (sspp_feature_reg_dma_sz))) as *mut u32)).wrapping_offset((feature) as isize)), (*(ctx)).dpu_idx);
                if (rc) != 0 {
                    __drm_err(((b"rect %d buf init failed\n\0".as_ptr()) as *const u8), i);
                    break '__kf_loop_1;
                }
            }
        }
    }
    return rc;
}

// source line 2955
unsafe extern "C" fn reg_dma_sspp_check(mut ctx: *mut sde_hw_pipe, mut cfg: *mut core::ffi::c_void, mut feature: u32, mut idx: u32) -> i32 {
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    if (((!(!(cfg).is_null()))) || ((!(!(ctx).is_null())))) {
        __drm_err(((b"invalid cfg %pK ctx %pK\n\0".as_ptr()) as *const u8), cfg, ctx);
        return ((22 as i32)).wrapping_neg();
    }
    if ((idx) >= ((((3 as i32)) as u32))) {
        __drm_err(((b"invalid multirect idx %d\n\0".as_ptr()) as *const u8), idx);
        return ((22 as i32)).wrapping_neg();
    }
    if (((((!(!((*(hw_cfg)).ctl).is_null()))) || ((!((((((*(ctx)).idx) > ((0 as u32)))) && ((((*(ctx)).idx) < ((((15 as i32)) as u32)))))))))) || (((feature) >= ((((25 as i32)) as u32))))) {
        __drm_err(((b"invalid ctl %pK sspp idx %d feature %d\n\0".as_ptr()) as *const u8), (*(hw_cfg)).ctl, (*(ctx)).idx, feature);
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*((((((((((((((((&raw mut (sspp_buf))) as *mut [[[*mut sde_reg_dma_buffer; 2]; 15]; 25])).wrapping_offset((idx) as isize))) as *mut [[*mut sde_reg_dma_buffer; 2]; 15])).wrapping_offset((feature) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize))).is_null())) {
        __drm_err(((b"invalid dma_buf for rect idx %d sspp idx %d\n\0".as_ptr()) as *const u8), idx, (*(ctx)).idx);
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 2986
unsafe extern "C" fn vig_gamutv5_off(mut ctx: *mut sde_hw_pipe, mut cfg: *mut core::ffi::c_void) {
    let mut rc: i32 = 0 as i32;
    let mut op_mode: u32 = (0 as u32);
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut kick_off: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    let mut gamut_base: u32 = ((*((*((*(ctx)).cap)).sblk)).gamut_blk).regdma_base;
    let mut idx: u32 = (((1 as i32)) as u32);
    dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        return;
    }
    (((*(dma_ops)).reset_reg_dma_buf).unwrap_unchecked())((*((((((((((((((((&raw mut (sspp_buf))) as *mut [[[*mut sde_reg_dma_buffer; 2]; 15]; 25])).wrapping_offset((idx) as isize))) as *mut [[*mut sde_reg_dma_buffer; 2]; 15])).wrapping_offset(((1 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)));
    {
        memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
        (dma_write_cfg).blk = (*((((&raw mut (sspp_mapping))) as *mut u32)).wrapping_offset(((*(ctx)).idx) as isize));
        (dma_write_cfg).feature = (((1 as i32)) as u32);
        (dma_write_cfg).dma_buf = (*((((((((((((((((&raw mut (sspp_buf))) as *mut [[[*mut sde_reg_dma_buffer; 2]; 15]; 25])).wrapping_offset((idx) as isize))) as *mut [[*mut sde_reg_dma_buffer; 2]; 15])).wrapping_offset(((1 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
    }
    {
        (dma_write_cfg).ops = (0 as u32);
        (dma_write_cfg).blk_offset = (0 as u32);
        (dma_write_cfg).data_size = (0 as u32);
        (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    {
        (dma_write_cfg).ops = (((1 as i32)) as u32);
        (dma_write_cfg).blk_offset = gamut_base;
        (dma_write_cfg).data_size = (((4u64)) as u32);
        (dma_write_cfg).data = (((&raw mut (op_mode))) as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"opmode modify single reg failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    {
        memset((((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
        (kick_off).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
        (kick_off).dma_buf = (*((((((((((((((((&raw mut (sspp_buf))) as *mut [[[*mut sde_reg_dma_buffer; 2]; 15]; 25])).wrapping_offset((idx) as isize))) as *mut [[*mut sde_reg_dma_buffer; 2]; 15])).wrapping_offset(((1 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
        (kick_off).op = (((1 as i32)) as u32);
        (kick_off).dma_type = (0 as u32);
        (kick_off).queue_select = (0 as u32);
        (kick_off).trigger_mode = (0 as u32);
        (kick_off).feature = (((1 as i32)) as u32);
    }
    rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
    if (rc) != 0 {
        __drm_err(((b"failed to kick off ret %d\n\0".as_ptr()) as *const u8), rc);
    }
}

// source line 3029
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_vig_gamutv5(mut ctx: *mut sde_hw_pipe, mut cfg: *mut core::ffi::c_void) {
    let mut rc: i32 = 0 as i32;
    let mut i: u32 = 0 as u32;
    let mut op_mode: u32 = 0 as u32;
    let mut reg: u32 = 0 as u32;
    let mut tbl_len: u32 = 0 as u32;
    let mut tbl_off: u32 = 0 as u32;
    let mut scale_off: u32 = 0 as u32;
    let mut scale_tbl_off: u32 = 0 as u32;
    let mut scale_data: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut payload: *mut drm_msm_3d_gamut = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_3d_gamut);
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut kick_off: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    let mut gamut_base: u32 = ((*((*((*(ctx)).cap)).sblk)).gamut_blk).regdma_base;
    let mut use_2nd_memory: bool = ((0 as i32)) != 0;
    let mut idx: u32 = (((1 as i32)) as u32);
    rc = reg_dma_sspp_check(ctx, cfg, (((1 as i32)) as u32), idx);
    if (rc) != 0 {
        return;
    }
    if (!(!((*(hw_cfg)).payload).is_null())) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"disable gamut feature\n\0".as_ptr()) as *const u8));
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_vig_gamutv5\0".as_ptr()) as *const u8), (3050 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (0 as i32), (3235823343 as u32));
        vig_gamutv5_off(ctx, cfg);
        return;
    }
    if (((((*(hw_cfg)).len) as u64)) != ((39536u64))) {
        __drm_err(((b"invalid size of payload len %d exp %zd\n\0".as_ptr()) as *const u8), (*(hw_cfg)).len, (39536u64));
        return;
    }
    op_mode = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((*((*((*(ctx)).cap)).sblk)).gamut_blk).base)) as u32);
    payload = (((*(hw_cfg)).payload) as *mut drm_msm_3d_gamut);
    rc = sde_gamut_get_mode_info((0 as u32), payload, (((&raw mut (tbl_len))) as *mut u32), (((&raw mut (tbl_off))) as *mut u32), (((&raw mut (op_mode))) as *mut u32), (((&raw mut (scale_off))) as *mut u32));
    if (rc) != 0 {
        __drm_err(((b"invalid mode info rc %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        return;
    }
    (((*(dma_ops)).reset_reg_dma_buf).unwrap_unchecked())((*((((((((((((((((&raw mut (sspp_buf))) as *mut [[[*mut sde_reg_dma_buffer; 2]; 15]; 25])).wrapping_offset((idx) as isize))) as *mut [[*mut sde_reg_dma_buffer; 2]; 15])).wrapping_offset(((1 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)));
    {
        memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
        (dma_write_cfg).blk = (*((((&raw mut (sspp_mapping))) as *mut u32)).wrapping_offset(((*(ctx)).idx) as isize));
        (dma_write_cfg).feature = (((1 as i32)) as u32);
        (dma_write_cfg).dma_buf = (*((((((((((((((((&raw mut (sspp_buf))) as *mut [[[*mut sde_reg_dma_buffer; 2]; 15]; 25])).wrapping_offset((idx) as isize))) as *mut [[*mut sde_reg_dma_buffer; 2]; 15])).wrapping_offset(((1 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
    }
    {
        (dma_write_cfg).ops = (0 as u32);
        (dma_write_cfg).blk_offset = (0 as u32);
        (dma_write_cfg).data_size = (0 as u32);
        (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    if ((((((((op_mode) as u64)) & ((31 as u64)))) >> (((2 as i32)) as u32))) == ((((4 as i32)) as u64))) {
        use_2nd_memory = ((1 as i32)) != 0;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            reg = (((((4096 as u64)) << ((i) as u32))) as u32);
            { let __old = reg; let __nv = (__old | (((((((tbl_off) as u64)) & ((2047 as u64)))) as u32))); reg = __nv; __nv };
            if use_2nd_memory {
                { let __old = reg; let __nv = (__old | ((((2048 as u64)) as u32))); reg = __nv; __nv };
            }
            {
                (dma_write_cfg).ops = (((1 as i32)) as u32);
                (dma_write_cfg).blk_offset = ((gamut_base).wrapping_add((((4 as i32)) as u32)));
                (dma_write_cfg).data_size = (((4u64)) as u32);
                (dma_write_cfg).data = (((&raw mut (reg))) as *mut u32);
                (dma_write_cfg).inc = (0 as u32);
                (dma_write_cfg).wrap_size = (0 as u32);
                (dma_write_cfg).mask = (0 as u32);
            }
            rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
            if (rc) != 0 {
                __drm_err(((b"write tbl sel reg failed ret %d\n\0".as_ptr()) as *const u8), rc);
                return;
            }
            {
                (dma_write_cfg).ops = (((4 as i32)) as u32);
                (dma_write_cfg).blk_offset = ((gamut_base).wrapping_add((((12 as i32)) as u32)));
                (dma_write_cfg).data_size = tbl_len;
                (dma_write_cfg).data = (((&raw mut ((*((((((((&raw mut (*(payload)).col)) as *mut [drm_msm_3d_col; 1229])).wrapping_offset((i) as isize))) as *mut drm_msm_3d_col)).wrapping_offset(((0 as i32)) as isize))).c2_c1)) as *mut u32);
                (dma_write_cfg).inc = (0 as u32);
                (dma_write_cfg).wrap_size = (((2 as i32)) as u32);
                (dma_write_cfg).mask = (0 as u32);
            }
            rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
            if (rc) != 0 {
                __drm_err(((b"write color reg failed ret %d\n\0".as_ptr()) as *const u8), rc);
                return;
            }
        }
    }
    if (((((op_mode) as u64)) & ((2 as u64)))) != 0 {
        {
            i = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((3 as i32)) as u32)))) { break '__kf_loop_2; }
                scale_tbl_off = ((((((((gamut_base).wrapping_add(scale_off))) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((64 as u64)))))) as u32);
                scale_data = (((((((((((&raw mut (*(payload)).scale_off)) as *mut [u32; 16])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
                {
                    (dma_write_cfg).ops = (((2 as i32)) as u32);
                    (dma_write_cfg).blk_offset = scale_tbl_off;
                    (dma_write_cfg).data_size = (((64 as u64)) as u32);
                    (dma_write_cfg).data = scale_data;
                    (dma_write_cfg).inc = (0 as u32);
                    (dma_write_cfg).wrap_size = (0 as u32);
                    (dma_write_cfg).mask = (0 as u32);
                }
                rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
                if (rc) != 0 {
                    __drm_err(((b"write scale/off reg failed ret %d\n\0".as_ptr()) as *const u8), rc);
                    return;
                }
            }
        }
    }
    {
        (dma_write_cfg).ops = (((5 as i32)) as u32);
        (dma_write_cfg).blk_offset = gamut_base;
        (dma_write_cfg).data_size = (((4u64)) as u32);
        (dma_write_cfg).data = (((&raw mut (op_mode))) as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (((768 as i32)) as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"opmode write single reg failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    {
        memset((((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
        (kick_off).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
        (kick_off).dma_buf = (*((((((((((((((((&raw mut (sspp_buf))) as *mut [[[*mut sde_reg_dma_buffer; 2]; 15]; 25])).wrapping_offset((idx) as isize))) as *mut [[*mut sde_reg_dma_buffer; 2]; 15])).wrapping_offset(((1 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
        (kick_off).op = (((1 as i32)) as u32);
        (kick_off).dma_type = (0 as u32);
        (kick_off).queue_select = (0 as u32);
        (kick_off).trigger_mode = (0 as u32);
        (kick_off).feature = (((1 as i32)) as u32);
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_vig_gamutv5\0".as_ptr()) as *const u8), (3140 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (1 as i32), (3235823343 as u32));
    rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
    if (rc) != 0 {
        __drm_err(((b"failed to kick off ret %d\n\0".as_ptr()) as *const u8), rc);
    }
}

// source line 3146
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_vig_gamutv6(mut ctx: *mut sde_hw_pipe, mut cfg: *mut core::ffi::c_void) {
    reg_dmav1_setup_vig_gamutv5(ctx, cfg);
}

// source line 3151
unsafe extern "C" fn vig_igcv5_off(mut ctx: *mut sde_hw_pipe, mut cfg: *mut core::ffi::c_void) {
    let mut rc: i32 = 0 as i32;
    let mut op_mode: u32 = (0 as u32);
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut kick_off: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    let mut igc_base: u32 = ((*((((&raw mut (*((*((*(ctx)).cap)).sblk)).igc_blk)) as *mut sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))).regdma_base;
    let mut idx: u32 = (((1 as i32)) as u32);
    dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        return;
    }
    (((*(dma_ops)).reset_reg_dma_buf).unwrap_unchecked())((*((((((((((((((((&raw mut (sspp_buf))) as *mut [[[*mut sde_reg_dma_buffer; 2]; 15]; 25])).wrapping_offset((idx) as isize))) as *mut [[*mut sde_reg_dma_buffer; 2]; 15])).wrapping_offset(((2 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)));
    {
        memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
        (dma_write_cfg).blk = (*((((&raw mut (sspp_mapping))) as *mut u32)).wrapping_offset(((*(ctx)).idx) as isize));
        (dma_write_cfg).feature = (((2 as i32)) as u32);
        (dma_write_cfg).dma_buf = (*((((((((((((((((&raw mut (sspp_buf))) as *mut [[[*mut sde_reg_dma_buffer; 2]; 15]; 25])).wrapping_offset((idx) as isize))) as *mut [[*mut sde_reg_dma_buffer; 2]; 15])).wrapping_offset(((2 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
    }
    {
        (dma_write_cfg).ops = (0 as u32);
        (dma_write_cfg).blk_offset = (0 as u32);
        (dma_write_cfg).data_size = (0 as u32);
        (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    {
        (dma_write_cfg).ops = (((5 as i32)) as u32);
        (dma_write_cfg).blk_offset = igc_base;
        (dma_write_cfg).data_size = (((4u64)) as u32);
        (dma_write_cfg).data = (((&raw mut (op_mode))) as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (((65567 as i32)) as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"opmode modify single reg failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    {
        memset((((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
        (kick_off).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
        (kick_off).dma_buf = (*((((((((((((((((&raw mut (sspp_buf))) as *mut [[[*mut sde_reg_dma_buffer; 2]; 15]; 25])).wrapping_offset((idx) as isize))) as *mut [[*mut sde_reg_dma_buffer; 2]; 15])).wrapping_offset(((2 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
        (kick_off).op = (((1 as i32)) as u32);
        (kick_off).dma_type = (0 as u32);
        (kick_off).queue_select = (0 as u32);
        (kick_off).trigger_mode = (0 as u32);
        (kick_off).feature = (((2 as i32)) as u32);
    }
    rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
    if (rc) != 0 {
        __drm_err(((b"failed to kick off ret %d\n\0".as_ptr()) as *const u8), rc);
    }
}

// source line 3194
unsafe extern "C" fn reg_dmav1_setup_vig_igc_common(mut dma_ops: *mut sde_hw_reg_dma_ops, mut dma_write_cfg: *mut sde_reg_dma_setup_ops_cfg, mut ctx: *mut sde_hw_pipe, mut hw_cfg: *mut sde_hw_cp_cfg, mut mask: u32, mut igc_lut: *mut drm_msm_igc_lut) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut reg: u32 = 0 as u32;
    let mut index: u32 = 0 as u32;
    let mut offset: u32 = 0 as u32;
    let mut lut_sel: u32 = 0 as u32;
    let mut lut_enable: u32 = 0 as u32;
    let mut data: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut data_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut igc_base: u32 = 0 as u32;
    let mut addr: [*mut u32; 3] = core::mem::zeroed::<[*mut u32; 3]>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit: {
        rc = (0 as i32);
        i = (0 as u32);
        j = (0 as u32);
        reg = (0 as u32);
        index = (0 as u32);
        offset = (0 as u32);
        lut_sel = (0 as u32);
        lut_enable = (0 as u32);
        data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        data_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        igc_base = ((*((((&raw mut (*((*((*(ctx)).cap)).sblk)).igc_blk)) as *mut sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))).regdma_base;
        if (((((*(hw_cfg)).len) as u64)) != ((4632u64))) {
            __drm_err(((b"invalid size of payload len %d exp %zd\n\0".as_ptr()) as *const u8), (*(hw_cfg)).len, (4632u64));
        }
        data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((512 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((512 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut u32);
        if (!(!(data).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        reg = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((*((((&raw mut (*((*((*(ctx)).cap)).sblk)).igc_blk)) as *mut sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))).base)) as u32);
        lut_enable = ((((((((reg) >> (((8 as i32)) as u32))) as u64)) & ((1 as u64)))) as u32);
        lut_sel = ((((((((reg) >> (((9 as i32)) as u32))) as u64)) & ((1 as u64)))) as u32);
        if (lut_enable) != 0 {
            lut_sel = ((((((!(lut_sel))) != 0) && (((1 as u64)) != 0))) as u32);
        }
        (*((((&raw mut (addr))) as *mut *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((&raw mut (*(igc_lut)).c0)) as *mut u32);
        (*((((&raw mut (addr))) as *mut *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((&raw mut (*(igc_lut)).c1)) as *mut u32);
        (*((((&raw mut (addr))) as *mut *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (((&raw mut (*(igc_lut)).c2)) as *mut u32);
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((3 as i32)) as u32)))) { break '__kf_loop_1; }
                index = (0 as u32);
                {
                    ((*(dma_write_cfg))).ops = (((1 as i32)) as u32);
                    ((*(dma_write_cfg))).blk_offset = ((igc_base).wrapping_add((((432 as i32)) as u32)));
                    ((*(dma_write_cfg))).data_size = (((4u64)) as u32);
                    ((*(dma_write_cfg))).data = (((&raw mut (index))) as *mut u32);
                    ((*(dma_write_cfg))).inc = (0 as u32);
                    ((*(dma_write_cfg))).wrap_size = (0 as u32);
                    ((*(dma_write_cfg))).mask = (0 as u32);
                }
                rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
                if (rc) != 0 {
                    __drm_err(((b"VIG IGC index write failed ret %d\n\0".as_ptr()) as *const u8), rc);
                    break '__lbl_exit;
                }
                offset = ((((((((igc_base).wrapping_add((((436 as i32)) as u32)))) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as u32);
                data_ptr = (*((((&raw mut (addr))) as *mut *mut u32)).wrapping_offset((i) as isize));
                {
                    j = (0 as u32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < ((((128 as i32)) as u32)))) { break '__kf_loop_2; }
                        (*(data).wrapping_offset((j) as isize)) = (((((*(data_ptr).wrapping_offset(((((((2 as i32)) as u32)).wrapping_mul(j))) as isize))) & (mask))) | ((((((*(data_ptr).wrapping_offset(((((((((2 as i32)) as u32)).wrapping_mul(j))).wrapping_add((((1 as i32)) as u32)))) as isize))) & (mask))) << (((16 as i32)) as u32))));
                    }
                }
                {
                    ((*(dma_write_cfg))).ops = (((3 as i32)) as u32);
                    ((*(dma_write_cfg))).blk_offset = offset;
                    ((*(dma_write_cfg))).data_size = (((512 as u64)) as u32);
                    ((*(dma_write_cfg))).data = data;
                    ((*(dma_write_cfg))).inc = (0 as u32);
                    ((*(dma_write_cfg))).wrap_size = (0 as u32);
                    ((*(dma_write_cfg))).mask = (0 as u32);
                }
                rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
                if (rc) != 0 {
                    __drm_err(((b"lut write failed ret %d\n\0".as_ptr()) as *const u8), rc);
                    break '__lbl_exit;
                }
            }
        }
        if ((((*(igc_lut)).flags) & ((((1 as i32)) as u64)))) != 0 {
            reg = (((((((*(igc_lut)).strength) as u64)) & ((15 as u64)))) as u32);
            { let __old = reg; let __nv = (__old | ((((16 as u64)) as u32))); reg = __nv; __nv };
        } else {
            reg = (0 as u32);
        }
        {
            ((*(dma_write_cfg))).ops = (((1 as i32)) as u32);
            ((*(dma_write_cfg))).blk_offset = ((igc_base).wrapping_add((((448 as i32)) as u32)));
            ((*(dma_write_cfg))).data_size = (((4u64)) as u32);
            ((*(dma_write_cfg))).data = (((&raw mut (reg))) as *mut u32);
            ((*(dma_write_cfg))).inc = (0 as u32);
            ((*(dma_write_cfg))).wrap_size = (0 as u32);
            ((*(dma_write_cfg))).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
        if (rc) != 0 {
            __drm_err(((b"dither strength failed ret %d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_exit;
        }
        reg = (((((256 as u64)) | (((((lut_sel) << (((9 as i32)) as u32))) as u64)))) as u32);
        {
            ((*(dma_write_cfg))).ops = (((5 as i32)) as u32);
            ((*(dma_write_cfg))).blk_offset = igc_base;
            ((*(dma_write_cfg))).data_size = (((4u64)) as u32);
            ((*(dma_write_cfg))).data = (((&raw mut (reg))) as *mut u32);
            ((*(dma_write_cfg))).inc = (0 as u32);
            ((*(dma_write_cfg))).wrap_size = (0 as u32);
            ((*(dma_write_cfg))).mask = (((65567 as i32)) as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
        if (rc) != 0 {
            __drm_err(((b"setting opcode failed ret %d\n\0".as_ptr()) as *const u8), rc);
        }
    } // label: exit
    kvfree(((data) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 3279
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_vig_igcv5(mut ctx: *mut sde_hw_pipe, mut cfg: *mut core::ffi::c_void) {
    let mut rc: i32 = 0 as i32;
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut kick_off: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    let mut igc_lut: *mut drm_msm_igc_lut = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_igc_lut);
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut idx: u32 = (((1 as i32)) as u32);
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    rc = reg_dma_sspp_check(ctx, ((hw_cfg) as *mut core::ffi::c_void), (((2 as i32)) as u32), idx);
    if (rc) != 0 {
        return;
    }
    igc_lut = (((*(hw_cfg)).payload) as *mut drm_msm_igc_lut);
    if (!(!(igc_lut).is_null())) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"disable igc feature\n\0".as_ptr()) as *const u8));
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_vig_igcv5\0".as_ptr()) as *const u8), (3296 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (0 as i32), (3235823343 as u32));
        vig_igcv5_off(ctx, ((hw_cfg) as *mut core::ffi::c_void));
        return;
    }
    dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        return;
    }
    (((*(dma_ops)).reset_reg_dma_buf).unwrap_unchecked())((*((((((((((((((((&raw mut (sspp_buf))) as *mut [[[*mut sde_reg_dma_buffer; 2]; 15]; 25])).wrapping_offset((idx) as isize))) as *mut [[*mut sde_reg_dma_buffer; 2]; 15])).wrapping_offset(((2 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)));
    {
        memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
        (dma_write_cfg).blk = (*((((&raw mut (sspp_mapping))) as *mut u32)).wrapping_offset(((*(ctx)).idx) as isize));
        (dma_write_cfg).feature = (((2 as i32)) as u32);
        (dma_write_cfg).dma_buf = (*((((((((((((((((&raw mut (sspp_buf))) as *mut [[[*mut sde_reg_dma_buffer; 2]; 15]; 25])).wrapping_offset((idx) as isize))) as *mut [[*mut sde_reg_dma_buffer; 2]; 15])).wrapping_offset(((2 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
    }
    {
        (dma_write_cfg).ops = (0 as u32);
        (dma_write_cfg).blk_offset = (0 as u32);
        (dma_write_cfg).data_size = (0 as u32);
        (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    rc = reg_dmav1_setup_vig_igc_common(dma_ops, (((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg), ctx, ((cfg) as *mut sde_hw_cp_cfg), (((1023 as u64)) as u32), igc_lut);
    if (rc) != 0 {
        __drm_err(((b"setup_vig_igc_common failed\n\0".as_ptr()) as *const u8));
        return;
    }
    {
        memset((((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
        (kick_off).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
        (kick_off).dma_buf = (*((((((((((((((((&raw mut (sspp_buf))) as *mut [[[*mut sde_reg_dma_buffer; 2]; 15]; 25])).wrapping_offset((idx) as isize))) as *mut [[*mut sde_reg_dma_buffer; 2]; 15])).wrapping_offset(((2 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
        (kick_off).op = (((1 as i32)) as u32);
        (kick_off).dma_type = (0 as u32);
        (kick_off).queue_select = (0 as u32);
        (kick_off).trigger_mode = (0 as u32);
        (kick_off).feature = (((2 as i32)) as u32);
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_vig_igcv5\0".as_ptr()) as *const u8), (3327 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (1 as i32), (3235823343 as u32));
    rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
    if (rc) != 0 {
        __drm_err(((b"failed to kick off ret %d\n\0".as_ptr()) as *const u8), rc);
    }
}

// source line 3333
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_vig_igcv6(mut ctx: *mut sde_hw_pipe, mut cfg: *mut core::ffi::c_void) {
    let mut rc: i32 = 0 as i32;
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut kick_off: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut igc_base: u32 = ((*((((&raw mut (*((*((*(ctx)).cap)).sblk)).igc_blk)) as *mut sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))).regdma_base;
    let mut idx: u32 = (((1 as i32)) as u32);
    let mut igc_lut: *mut drm_msm_igc_lut = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_igc_lut);
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    rc = reg_dma_sspp_check(ctx, ((hw_cfg) as *mut core::ffi::c_void), (((2 as i32)) as u32), idx);
    if (rc) != 0 {
        return;
    }
    igc_lut = (((*(hw_cfg)).payload) as *mut drm_msm_igc_lut);
    if (!(!(igc_lut).is_null())) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"disable igc feature\n\0".as_ptr()) as *const u8));
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_vig_igcv6\0".as_ptr()) as *const u8), (3351 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (0 as i32), (3235823343 as u32));
        vig_igcv5_off(ctx, ((hw_cfg) as *mut core::ffi::c_void));
        return;
    }
    dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        return;
    }
    (((*(dma_ops)).reset_reg_dma_buf).unwrap_unchecked())((*((((((((((((((((&raw mut (sspp_buf))) as *mut [[[*mut sde_reg_dma_buffer; 2]; 15]; 25])).wrapping_offset((idx) as isize))) as *mut [[*mut sde_reg_dma_buffer; 2]; 15])).wrapping_offset(((2 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)));
    {
        memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
        (dma_write_cfg).blk = (*((((&raw mut (sspp_mapping))) as *mut u32)).wrapping_offset(((*(ctx)).idx) as isize));
        (dma_write_cfg).feature = (((2 as i32)) as u32);
        (dma_write_cfg).dma_buf = (*((((((((((((((((&raw mut (sspp_buf))) as *mut [[[*mut sde_reg_dma_buffer; 2]; 15]; 25])).wrapping_offset((idx) as isize))) as *mut [[*mut sde_reg_dma_buffer; 2]; 15])).wrapping_offset(((2 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
    }
    {
        (dma_write_cfg).ops = (0 as u32);
        (dma_write_cfg).blk_offset = (0 as u32);
        (dma_write_cfg).data_size = (0 as u32);
        (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    rc = reg_dmav1_setup_vig_igc_common(dma_ops, (((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg), ctx, ((cfg) as *mut sde_hw_cp_cfg), (((4095 as u64)) as u32), igc_lut);
    if (rc) != 0 {
        __drm_err(((b"setup_vig_igcv6 failed\n\0".as_ptr()) as *const u8));
        return;
    }
    {
        (dma_write_cfg).ops = (((2 as i32)) as u32);
        (dma_write_cfg).blk_offset = ((igc_base).wrapping_add((((452 as i32)) as u32)));
        (dma_write_cfg).data_size = (((12 as u64)) as u32);
        (dma_write_cfg).data = (((&raw mut (*(igc_lut)).c0_last)) as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"c_last failed ret %d\0".as_ptr()) as *const u8), rc);
        return;
    }
    {
        memset((((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
        (kick_off).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
        (kick_off).dma_buf = (*((((((((((((((((&raw mut (sspp_buf))) as *mut [[[*mut sde_reg_dma_buffer; 2]; 15]; 25])).wrapping_offset((idx) as isize))) as *mut [[*mut sde_reg_dma_buffer; 2]; 15])).wrapping_offset(((2 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
        (kick_off).op = (((1 as i32)) as u32);
        (kick_off).dma_type = (0 as u32);
        (kick_off).queue_select = (0 as u32);
        (kick_off).trigger_mode = (0 as u32);
        (kick_off).feature = (((2 as i32)) as u32);
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_vig_igcv6\0".as_ptr()) as *const u8), (3392 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (1 as i32), (3235823343 as u32));
    rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
    if (rc) != 0 {
        __drm_err(((b"failed to kick off ret %d\n\0".as_ptr()) as *const u8), rc);
    }
}

// source line 3398
unsafe extern "C" fn dma_igcv5_off(mut ctx: *mut sde_hw_pipe, mut cfg: *mut core::ffi::c_void, mut idx: u32) {
    let mut rc: i32 = 0 as i32;
    let mut op_mode: u32 = (0 as u32);
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut kick_off: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    let mut igc_opmode_off: u32 = 0 as u32;
    dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        return;
    }
    (((*(dma_ops)).reset_reg_dma_buf).unwrap_unchecked())((*((((((((((((((((&raw mut (sspp_buf))) as *mut [[[*mut sde_reg_dma_buffer; 2]; 15]; 25])).wrapping_offset((idx) as isize))) as *mut [[*mut sde_reg_dma_buffer; 2]; 15])).wrapping_offset(((2 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)));
    {
        memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
        (dma_write_cfg).blk = (*((((&raw mut (sspp_mapping))) as *mut u32)).wrapping_offset(((*(ctx)).idx) as isize));
        (dma_write_cfg).feature = (((2 as i32)) as u32);
        (dma_write_cfg).dma_buf = (*((((((((((((((((&raw mut (sspp_buf))) as *mut [[[*mut sde_reg_dma_buffer; 2]; 15]; 25])).wrapping_offset((idx) as isize))) as *mut [[*mut sde_reg_dma_buffer; 2]; 15])).wrapping_offset(((2 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
    }
    {
        (dma_write_cfg).ops = (0 as u32);
        (dma_write_cfg).blk_offset = (0 as u32);
        (dma_write_cfg).data_size = (0 as u32);
        (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    if ((((idx) == ((0 as u32)))) || (((idx) == ((((1 as i32)) as u32))))) {
        igc_opmode_off = (((1540 as i32)) as u32);
    } else {
        igc_opmode_off = (((5636 as i32)) as u32);
    }
    {
        (dma_write_cfg).ops = (((5 as i32)) as u32);
        (dma_write_cfg).blk_offset = igc_opmode_off;
        (dma_write_cfg).data_size = (((4u64)) as u32);
        (dma_write_cfg).data = (((&raw mut (op_mode))) as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (((65541 as i32)) as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"opmode modify single reg failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    {
        memset((((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
        (kick_off).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
        (kick_off).dma_buf = (*((((((((((((((((&raw mut (sspp_buf))) as *mut [[[*mut sde_reg_dma_buffer; 2]; 15]; 25])).wrapping_offset((idx) as isize))) as *mut [[*mut sde_reg_dma_buffer; 2]; 15])).wrapping_offset(((2 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
        (kick_off).op = (((1 as i32)) as u32);
        (kick_off).dma_type = (0 as u32);
        (kick_off).queue_select = (0 as u32);
        (kick_off).trigger_mode = (0 as u32);
        (kick_off).feature = (((2 as i32)) as u32);
    }
    rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
    if (rc) != 0 {
        __drm_err(((b"failed to kick off ret %d\n\0".as_ptr()) as *const u8), rc);
    }
}

// source line 3447
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_dma_igcv5(mut ctx: *mut sde_hw_pipe, mut cfg: *mut core::ffi::c_void, mut idx: u32) {
    let mut rc: i32 = 0 as i32;
    let mut i: u32 = 0 as u32;
    let mut reg: u32 = 0 as u32;
    let mut data: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut igc_lut: *mut drm_msm_igc_lut = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_igc_lut);
    let mut hw_cfg: *mut sde_hw_cp_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_cp_cfg);
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut kick_off: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    let mut igc_base: u32 = 0 as u32;
    let mut igc_dither_off: u32 = 0 as u32;
    let mut igc_opmode_off: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_igc_exit: {
        i = (0 as u32);
        reg = (0 as u32);
        data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        hw_cfg = ((cfg) as *mut sde_hw_cp_cfg);
        rc = reg_dma_sspp_check(ctx, cfg, (((2 as i32)) as u32), idx);
        if (rc) != 0 {
            return;
        }
        igc_lut = (((*(hw_cfg)).payload) as *mut drm_msm_igc_lut);
        if (!(!(igc_lut).is_null())) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"disable igc feature\n\0".as_ptr()) as *const u8));
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_dma_igcv5\0".as_ptr()) as *const u8), (3467 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (0 as i32), (3235823343 as u32));
            dma_igcv5_off(ctx, cfg, idx);
            return;
        }
        if (((((*(hw_cfg)).len) as u64)) != ((4632u64))) {
            __drm_err(((b"invalid size of payload len %d exp %zd\n\0".as_ptr()) as *const u8), (*(hw_cfg)).len, (4632u64));
            return;
        }
        dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
        if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
            return;
        }
        (((*(dma_ops)).reset_reg_dma_buf).unwrap_unchecked())((*((((((((((((((((&raw mut (sspp_buf))) as *mut [[[*mut sde_reg_dma_buffer; 2]; 15]; 25])).wrapping_offset((idx) as isize))) as *mut [[*mut sde_reg_dma_buffer; 2]; 15])).wrapping_offset(((2 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)));
        {
            memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
            (dma_write_cfg).blk = (*((((&raw mut (sspp_mapping))) as *mut u32)).wrapping_offset(((*(ctx)).idx) as isize));
            (dma_write_cfg).feature = (((2 as i32)) as u32);
            (dma_write_cfg).dma_buf = (*((((((((((((((((&raw mut (sspp_buf))) as *mut [[[*mut sde_reg_dma_buffer; 2]; 15]; 25])).wrapping_offset((idx) as isize))) as *mut [[*mut sde_reg_dma_buffer; 2]; 15])).wrapping_offset(((2 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
        }
        {
            (dma_write_cfg).ops = (0 as u32);
            (dma_write_cfg).blk_offset = (0 as u32);
            (dma_write_cfg).data_size = (0 as u32);
            (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
            (dma_write_cfg).inc = (0 as u32);
            (dma_write_cfg).wrap_size = (0 as u32);
            (dma_write_cfg).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
        if (rc) != 0 {
            __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
            return;
        }
        data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((512 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((512 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut u32);
        if (!(!(data).is_null())) {
            __drm_err(((b"failed to allocate memory for igc\n\0".as_ptr()) as *const u8));
            return;
        }
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((128 as i32)) as u32)))) { break '__kf_loop_1; }
                (*(data).wrapping_offset((i) as isize)) = (((((((((*((((&raw mut (*(igc_lut)).c2)) as *mut u32)).wrapping_offset(((((((2 as i32)) as u32)).wrapping_mul(i))) as isize))) as u64)) & ((4095 as u64)))) | ((((((((*((((&raw mut (*(igc_lut)).c2)) as *mut u32)).wrapping_offset(((((((((2 as i32)) as u32)).wrapping_mul(i))).wrapping_add((((1 as i32)) as u32)))) as isize))) as u64)) & ((4095 as u64)))) << (((16 as i32)) as u32))))) as u32);
            }
        }
        if ((((idx) == ((0 as u32)))) || (((idx) == ((((1 as i32)) as u32))))) {
            igc_base = ((*((((&raw mut (*((*((*(ctx)).cap)).sblk)).igc_blk)) as *mut sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))).regdma_base;
            igc_dither_off = ((igc_base).wrapping_add((((1032 as i32)) as u32)));
            igc_opmode_off = (((1540 as i32)) as u32);
        } else {
            igc_base = ((*((((&raw mut (*((*((*(ctx)).cap)).sblk)).igc_blk)) as *mut sde_pp_blk)).wrapping_offset(((1 as i32)) as isize))).regdma_base;
            igc_dither_off = ((igc_base).wrapping_add((((1032 as i32)) as u32)));
            igc_opmode_off = (((5636 as i32)) as u32);
        }
        {
            (dma_write_cfg).ops = (((2 as i32)) as u32);
            (dma_write_cfg).blk_offset = igc_base;
            (dma_write_cfg).data_size = (((512 as u64)) as u32);
            (dma_write_cfg).data = data;
            (dma_write_cfg).inc = (0 as u32);
            (dma_write_cfg).wrap_size = (0 as u32);
            (dma_write_cfg).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
        if (rc) != 0 {
            __drm_err(((b"lut write failed ret %d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_igc_exit;
        }
        if ((((*(igc_lut)).flags) & ((((1 as i32)) as u64)))) != 0 {
            reg = (((((((*(igc_lut)).strength) as u64)) & ((15 as u64)))) as u32);
            { let __old = reg; let __nv = (__old | ((((16 as u64)) as u32))); reg = __nv; __nv };
        } else {
            reg = (0 as u32);
        }
        {
            (dma_write_cfg).ops = (((1 as i32)) as u32);
            (dma_write_cfg).blk_offset = igc_dither_off;
            (dma_write_cfg).data_size = (((4u64)) as u32);
            (dma_write_cfg).data = (((&raw mut (reg))) as *mut u32);
            (dma_write_cfg).inc = (0 as u32);
            (dma_write_cfg).wrap_size = (0 as u32);
            (dma_write_cfg).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
        if (rc) != 0 {
            __drm_err(((b"failed to set dither strength %d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_igc_exit;
        }
        reg = (((2 as u64)) as u32);
        {
            (dma_write_cfg).ops = (((5 as i32)) as u32);
            (dma_write_cfg).blk_offset = igc_opmode_off;
            (dma_write_cfg).data_size = (((4u64)) as u32);
            (dma_write_cfg).data = (((&raw mut (reg))) as *mut u32);
            (dma_write_cfg).inc = (0 as u32);
            (dma_write_cfg).wrap_size = (0 as u32);
            (dma_write_cfg).mask = (((65541 as i32)) as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
        if (rc) != 0 {
            __drm_err(((b"setting opcode failed ret %d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_igc_exit;
        }
        {
            memset((((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
            (kick_off).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
            (kick_off).dma_buf = (*((((((((((((((((&raw mut (sspp_buf))) as *mut [[[*mut sde_reg_dma_buffer; 2]; 15]; 25])).wrapping_offset((idx) as isize))) as *mut [[*mut sde_reg_dma_buffer; 2]; 15])).wrapping_offset(((2 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
            (kick_off).op = (((1 as i32)) as u32);
            (kick_off).dma_type = (0 as u32);
            (kick_off).queue_select = (0 as u32);
            (kick_off).trigger_mode = (0 as u32);
            (kick_off).feature = (((2 as i32)) as u32);
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_dma_igcv5\0".as_ptr()) as *const u8), (3549 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (1 as i32), (3235823343 as u32));
        rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
        if (rc) != 0 {
            __drm_err(((b"failed to kick off ret %d\n\0".as_ptr()) as *const u8), rc);
        }
    } // label: igc_exit
    kvfree(((data) as *const core::ffi::c_void));
}

// source line 3557
unsafe extern "C" fn dma_gcv5_off(mut ctx: *mut sde_hw_pipe, mut cfg: *mut core::ffi::c_void, mut idx: u32) {
    let mut rc: i32 = 0 as i32;
    let mut op_mode: u32 = (0 as u32);
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut kick_off: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    let mut gc_opmode_off: u32 = 0 as u32;
    dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        return;
    }
    (((*(dma_ops)).reset_reg_dma_buf).unwrap_unchecked())((*((((((((((((((((&raw mut (sspp_buf))) as *mut [[[*mut sde_reg_dma_buffer; 2]; 15]; 25])).wrapping_offset((idx) as isize))) as *mut [[*mut sde_reg_dma_buffer; 2]; 15])).wrapping_offset(((11 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)));
    {
        memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
        (dma_write_cfg).blk = (*((((&raw mut (sspp_mapping))) as *mut u32)).wrapping_offset(((*(ctx)).idx) as isize));
        (dma_write_cfg).feature = (((11 as i32)) as u32);
        (dma_write_cfg).dma_buf = (*((((((((((((((((&raw mut (sspp_buf))) as *mut [[[*mut sde_reg_dma_buffer; 2]; 15]; 25])).wrapping_offset((idx) as isize))) as *mut [[*mut sde_reg_dma_buffer; 2]; 15])).wrapping_offset(((11 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
    }
    {
        (dma_write_cfg).ops = (0 as u32);
        (dma_write_cfg).blk_offset = (0 as u32);
        (dma_write_cfg).data_size = (0 as u32);
        (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    if ((((idx) == ((0 as u32)))) || (((idx) == ((((1 as i32)) as u32))))) {
        gc_opmode_off = (((1540 as i32)) as u32);
    } else {
        gc_opmode_off = (((5636 as i32)) as u32);
    }
    {
        (dma_write_cfg).ops = (((5 as i32)) as u32);
        (dma_write_cfg).blk_offset = gc_opmode_off;
        (dma_write_cfg).data_size = (((4u64)) as u32);
        (dma_write_cfg).data = (((&raw mut (op_mode))) as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (((65539 as i32)) as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"opmode modify single reg failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    {
        memset((((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
        (kick_off).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
        (kick_off).dma_buf = (*((((((((((((((((&raw mut (sspp_buf))) as *mut [[[*mut sde_reg_dma_buffer; 2]; 15]; 25])).wrapping_offset((idx) as isize))) as *mut [[*mut sde_reg_dma_buffer; 2]; 15])).wrapping_offset(((11 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
        (kick_off).op = (((1 as i32)) as u32);
        (kick_off).dma_type = (0 as u32);
        (kick_off).queue_select = (0 as u32);
        (kick_off).trigger_mode = (0 as u32);
        (kick_off).feature = (((11 as i32)) as u32);
    }
    rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
    if (rc) != 0 {
        __drm_err(((b"failed to kick off ret %d\n\0".as_ptr()) as *const u8), rc);
    }
}

// source line 3606
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_dma_gcv5(mut ctx: *mut sde_hw_pipe, mut cfg: *mut core::ffi::c_void, mut idx: u32) {
    let mut rc: i32 = 0 as i32;
    let mut reg: u32 = (0 as u32);
    let mut gc_lut: *mut drm_msm_pgc_lut = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_pgc_lut);
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut kick_off: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    let mut gc_base: u32 = 0 as u32;
    let mut gc_opmode_off: u32 = 0 as u32;
    rc = reg_dma_sspp_check(ctx, cfg, (((11 as i32)) as u32), idx);
    if (rc) != 0 {
        return;
    }
    gc_lut = (((*(hw_cfg)).payload) as *mut drm_msm_pgc_lut);
    if (!(!(gc_lut).is_null())) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"disable gc feature\n\0".as_ptr()) as *const u8));
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_dma_gcv5\0".as_ptr()) as *const u8), (3625 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (0 as i32), (3235823343 as u32));
        dma_gcv5_off(ctx, cfg, idx);
        return;
    }
    if (((((*(hw_cfg)).len) as u64)) != ((7688u64))) {
        __drm_err(((b"invalid size of payload len %d exp %zd\n\0".as_ptr()) as *const u8), (*(hw_cfg)).len, (7688u64));
        return;
    }
    dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        return;
    }
    (((*(dma_ops)).reset_reg_dma_buf).unwrap_unchecked())((*((((((((((((((((&raw mut (sspp_buf))) as *mut [[[*mut sde_reg_dma_buffer; 2]; 15]; 25])).wrapping_offset((idx) as isize))) as *mut [[*mut sde_reg_dma_buffer; 2]; 15])).wrapping_offset(((11 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)));
    {
        memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
        (dma_write_cfg).blk = (*((((&raw mut (sspp_mapping))) as *mut u32)).wrapping_offset(((*(ctx)).idx) as isize));
        (dma_write_cfg).feature = (((11 as i32)) as u32);
        (dma_write_cfg).dma_buf = (*((((((((((((((((&raw mut (sspp_buf))) as *mut [[[*mut sde_reg_dma_buffer; 2]; 15]; 25])).wrapping_offset((idx) as isize))) as *mut [[*mut sde_reg_dma_buffer; 2]; 15])).wrapping_offset(((11 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
    }
    {
        (dma_write_cfg).ops = (0 as u32);
        (dma_write_cfg).blk_offset = (0 as u32);
        (dma_write_cfg).data_size = (0 as u32);
        (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    if ((((idx) == ((0 as u32)))) || (((idx) == ((((1 as i32)) as u32))))) {
        gc_base = ((*((((&raw mut (*((*((*(ctx)).cap)).sblk)).gc_blk)) as *mut sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))).regdma_base;
        gc_opmode_off = (((1540 as i32)) as u32);
    } else {
        gc_base = ((*((((&raw mut (*((*((*(ctx)).cap)).sblk)).gc_blk)) as *mut sde_pp_blk)).wrapping_offset(((1 as i32)) as isize))).regdma_base;
        gc_opmode_off = (((5636 as i32)) as u32);
    }
    {
        (dma_write_cfg).ops = (((2 as i32)) as u32);
        (dma_write_cfg).blk_offset = gc_base;
        (dma_write_cfg).data_size = (((512 as u64)) as u32);
        (dma_write_cfg).data = (((&raw mut (*(gc_lut)).c2)) as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"lut write failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    reg = (((4 as u64)) as u32);
    {
        (dma_write_cfg).ops = (((5 as i32)) as u32);
        (dma_write_cfg).blk_offset = gc_opmode_off;
        (dma_write_cfg).data_size = (((4u64)) as u32);
        (dma_write_cfg).data = (((&raw mut (reg))) as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (((65539 as i32)) as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"setting opcode failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    {
        memset((((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
        (kick_off).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
        (kick_off).dma_buf = (*((((((((((((((((&raw mut (sspp_buf))) as *mut [[[*mut sde_reg_dma_buffer; 2]; 15]; 25])).wrapping_offset((idx) as isize))) as *mut [[*mut sde_reg_dma_buffer; 2]; 15])).wrapping_offset(((11 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
        (kick_off).op = (((1 as i32)) as u32);
        (kick_off).dma_type = (0 as u32);
        (kick_off).queue_select = (0 as u32);
        (kick_off).trigger_mode = (0 as u32);
        (kick_off).feature = (((11 as i32)) as u32);
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_dma_gcv5\0".as_ptr()) as *const u8), (3684 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (1 as i32), (3235823343 as u32));
    rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
    if (rc) != 0 {
        __drm_err(((b"failed to kick off ret %d\n\0".as_ptr()) as *const u8), rc);
    }
}

// source line 3690
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_deinit_sspp_ops(mut ctx: *mut sde_hw_pipe) -> i32 {
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    if (((((*(ctx)).idx) >= ((((15 as i32)) as u32)))) || ((((*(ctx)).dpu_idx) >= ((((2 as i32)) as u32))))) {
        __drm_err(((b"invalid sspp idx %x max %x dpu idx %x max %x\n\0".as_ptr()) as *const u8), (*(ctx)).idx, (15 as i32), (*(ctx)).dpu_idx, (2 as i32));
        return ((22 as i32)).wrapping_neg();
    }
    dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        return ((95 as i32)).wrapping_neg();
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((3 as i32)) as u32)))) { break '__kf_loop_1; }
            {
                j = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((((25 as i32)) as u32)))) { break '__kf_loop_2; }
                    if (!(!((*((((((((((((((((&raw mut (sspp_buf))) as *mut [[[*mut sde_reg_dma_buffer; 2]; 15]; 25])).wrapping_offset((i) as isize))) as *mut [[*mut sde_reg_dma_buffer; 2]; 15])).wrapping_offset((j) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize))).is_null())) {
                        continue '__kf_loop_2;
                    }
                    (((*(dma_ops)).dealloc_reg_dma).unwrap_unchecked())((*((((((((((((((((&raw mut (sspp_buf))) as *mut [[[*mut sde_reg_dma_buffer; 2]; 15]; 25])).wrapping_offset((i) as isize))) as *mut [[*mut sde_reg_dma_buffer; 2]; 15])).wrapping_offset((j) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)), (*(ctx)).dpu_idx);
                    (*((((((((((((((((&raw mut (sspp_buf))) as *mut [[[*mut sde_reg_dma_buffer; 2]; 15]; 25])).wrapping_offset((i) as isize))) as *mut [[*mut sde_reg_dma_buffer; 2]; 15])).wrapping_offset((j) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_reg_dma_buffer);
                }
            }
        }
    }
    return (0 as i32);
}

// source line 3717
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_scaler3_lut(mut buf: *mut sde_reg_dma_setup_ops_cfg, mut scaler3_cfg: *mut sde_hw_scaler3_cfg, mut offset: u32, mut dpu_idx: u32) {
    let mut i: i32 = 0 as i32;
    let mut filter: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut config_lut: i32 = (0 as i32);
    let mut lut_flags: u64 = 0 as u64;
    let mut lut_addr: u32 = 0 as u32;
    let mut lut_offset: u32 = 0 as u32;
    let mut lut_len: u32 = 0 as u32;
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut lut: [*mut u32; 5] = { let mut __init: [*mut u32; 5] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init[1] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init[2] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init[3] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init[4] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init };
    static off_tbl: [[[u32; 2]; 4]; 5] = unsafe { { let mut __init: [[[u32; 2]; 4]; 5] = core::mem::zeroed();
__init[0][0][0] = (((18 as i32)) as u32);
__init[0][0][1] = (0 as u32);
__init[0][1][0] = (((12 as i32)) as u32);
__init[0][1][1] = (((288 as i32)) as u32);
__init[0][2][0] = (((12 as i32)) as u32);
__init[0][2][1] = (((480 as i32)) as u32);
__init[0][3][0] = (((8 as i32)) as u32);
__init[0][3][1] = (((672 as i32)) as u32);
__init[1][0][0] = (((6 as i32)) as u32);
__init[1][0][1] = (((800 as i32)) as u32);
__init[1][1][0] = (((3 as i32)) as u32);
__init[1][1][1] = (((992 as i32)) as u32);
__init[1][2][0] = (((3 as i32)) as u32);
__init[1][2][1] = (((1088 as i32)) as u32);
__init[1][3][0] = (((3 as i32)) as u32);
__init[1][3][1] = (((1184 as i32)) as u32);
__init[2][0][0] = (((6 as i32)) as u32);
__init[2][0][1] = (((1280 as i32)) as u32);
__init[2][1][0] = (((3 as i32)) as u32);
__init[2][1][1] = (((1472 as i32)) as u32);
__init[2][2][0] = (((3 as i32)) as u32);
__init[2][2][1] = (((1568 as i32)) as u32);
__init[2][3][0] = (((3 as i32)) as u32);
__init[2][3][1] = (((1664 as i32)) as u32);
__init[3][0][0] = (((6 as i32)) as u32);
__init[3][0][1] = (((896 as i32)) as u32);
__init[3][1][0] = (((3 as i32)) as u32);
__init[3][1][1] = (((1040 as i32)) as u32);
__init[3][2][0] = (((3 as i32)) as u32);
__init[3][2][1] = (((1136 as i32)) as u32);
__init[3][3][0] = (((3 as i32)) as u32);
__init[3][3][1] = (((1232 as i32)) as u32);
__init[4][0][0] = (((6 as i32)) as u32);
__init[4][0][1] = (((1376 as i32)) as u32);
__init[4][1][0] = (((3 as i32)) as u32);
__init[4][1][1] = (((1520 as i32)) as u32);
__init[4][2][0] = (((3 as i32)) as u32);
__init[4][2][1] = (((1616 as i32)) as u32);
__init[4][3][0] = (((3 as i32)) as u32);
__init[4][3][1] = (((1712 as i32)) as u32);
__init } };
    dma_ops = sde_reg_dma_get_ops(dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        return;
    }
    lut_flags = (((*(scaler3_cfg)).lut_flag) as u64);
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (lut_flags))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (lut_flags))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (lut_flags))) as *mut u64)) as *const u64))) as i32) })) != 0) && ((((*(scaler3_cfg)).dir_len) == ((800 as u64))))) {
        (*((((&raw mut (lut))) as *mut *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*(scaler3_cfg)).dir_lut;
        config_lut = (1 as i32);
    }
    if ((((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (lut_flags))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (lut_flags))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (lut_flags))) as *mut u64)) as *const u64))) as i32) })) != 0) && ((((*(scaler3_cfg)).y_rgb_cir_lut_idx) < ((((9 as i32)) as u32)))))) && ((((*(scaler3_cfg)).cir_len) == ((2160 as u64))))) {
        (*((((&raw mut (lut))) as *mut *mut u32)).wrapping_offset(((1 as i32)) as isize)) = ((*(scaler3_cfg)).cir_lut).wrapping_offset(((((*(scaler3_cfg)).y_rgb_cir_lut_idx).wrapping_mul((((60 as i32)) as u32)))) as isize);
        config_lut = (1 as i32);
    }
    if ((((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (lut_flags))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (lut_flags))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (lut_flags))) as *mut u64)) as *const u64))) as i32) })) != 0) && ((((*(scaler3_cfg)).uv_cir_lut_idx) < ((((9 as i32)) as u32)))))) && ((((*(scaler3_cfg)).cir_len) == ((2160 as u64))))) {
        (*((((&raw mut (lut))) as *mut *mut u32)).wrapping_offset(((2 as i32)) as isize)) = ((*(scaler3_cfg)).cir_lut).wrapping_offset(((((*(scaler3_cfg)).uv_cir_lut_idx).wrapping_mul((((60 as i32)) as u32)))) as isize);
        config_lut = (1 as i32);
    }
    if ((((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (lut_flags))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut (lut_flags))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut (lut_flags))) as *mut u64)) as *const u64))) as i32) })) != 0) && ((((*(scaler3_cfg)).y_rgb_sep_lut_idx) < ((((10 as i32)) as u32)))))) && ((((*(scaler3_cfg)).sep_len) == ((2400 as u64))))) {
        (*((((&raw mut (lut))) as *mut *mut u32)).wrapping_offset(((3 as i32)) as isize)) = ((*(scaler3_cfg)).sep_lut).wrapping_offset(((((*(scaler3_cfg)).y_rgb_sep_lut_idx).wrapping_mul((((60 as i32)) as u32)))) as isize);
        config_lut = (1 as i32);
    }
    if ((((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (lut_flags))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((5 as i32)) as u64), (((((&raw mut (lut_flags))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((5 as i32)) as u64), (((((&raw mut (lut_flags))) as *mut u64)) as *const u64))) as i32) })) != 0) && ((((*(scaler3_cfg)).uv_sep_lut_idx) < ((((10 as i32)) as u32)))))) && ((((*(scaler3_cfg)).sep_len) == ((2400 as u64))))) {
        (*((((&raw mut (lut))) as *mut *mut u32)).wrapping_offset(((4 as i32)) as isize)) = ((*(scaler3_cfg)).sep_lut).wrapping_offset(((((*(scaler3_cfg)).uv_sep_lut_idx).wrapping_mul((((60 as i32)) as u32)))) as isize);
        config_lut = (1 as i32);
    }
    {
        filter = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = filter; let __nv = (__old).wrapping_add(1); filter = __nv; __old }; }
            if !(((((filter) < ((5 as i32)))) && ((config_lut) != 0))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (lut))) as *mut *mut u32)).wrapping_offset((filter) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            lut_offset = (0 as u32);
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((4 as i32)))) { break '__kf_loop_2; }
                    lut_addr = (((((((256 as i32)) as u32)).wrapping_add(offset))).wrapping_add((*((((((((((((&raw const (off_tbl))) as *mut [[u32; 2]; 4])).wrapping_offset((filter) as isize))) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *const u32)).wrapping_offset(((1 as i32)) as isize))));
                    lut_len = (((*((((((((((((&raw const (off_tbl))) as *mut [[u32; 2]; 4])).wrapping_offset((filter) as isize))) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *const u32)).wrapping_offset(((0 as i32)) as isize))) << (((2 as i32)) as u32));
                    {
                        ((*(buf))).ops = (((2 as i32)) as u32);
                        ((*(buf))).blk_offset = lut_addr;
                        ((*(buf))).data_size = ((((((lut_len) as u64)).wrapping_mul((4u64)))) as u32);
                        ((*(buf))).data = (((((*((((&raw mut (lut))) as *mut *mut u32)).wrapping_offset((filter) as isize))).wrapping_offset((lut_offset) as isize))) as *mut u32);
                        ((*(buf))).inc = (0 as u32);
                        ((*(buf))).wrap_size = (0 as u32);
                        ((*(buf))).mask = (0 as u32);
                    }
                    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(buf);
                    if (rc) != 0 {
                        __drm_err(((b"lut write failed ret %d\n\0".as_ptr()) as *const u8), rc);
                        return;
                    }
                    { let __old = lut_offset; let __nv = __old.wrapping_add(lut_len); lut_offset = __nv; __nv };
                }
            }
        }
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (lut_flags))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (lut_flags))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (lut_flags))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        i = (((1 as u64)) as i32);
        {
            ((*(buf))).ops = (((1 as i32)) as u32);
            ((*(buf))).blk_offset = (((((76 as i32)) as u32)).wrapping_add(offset));
            ((*(buf))).data_size = (((4u64)) as u32);
            ((*(buf))).data = (((((&raw mut (i))) as *mut i32)) as *mut u32);
            ((*(buf))).inc = (0 as u32);
            ((*(buf))).wrap_size = (0 as u32);
            ((*(buf))).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(buf);
        if (rc) != 0 {
            __drm_err(((b"lut write failed ret %d\n\0".as_ptr()) as *const u8), rc);
            return;
        }
    }
}

// source line 3807
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_scaler3lite_lut(mut buf: *mut sde_reg_dma_setup_ops_cfg, mut scaler3_cfg: *mut sde_hw_scaler3_cfg, mut offset: u32, mut dpu_idx: u32) {
    let mut i: i32 = 0 as i32;
    let mut filter: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut config_lut: i32 = (0 as i32);
    let mut lut_flags: u64 = 0 as u64;
    let mut lut_addr: u32 = 0 as u32;
    let mut lut_offset: u32 = 0 as u32;
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut lut: [*mut u32; 2] = { let mut __init: [*mut u32; 2] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init[1] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init };
    static off_tbl: [u32; 2] = unsafe { { let mut __init: [u32; 2] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (((512 as i32)) as u32);
__init } };
    if (!(!((*(scaler3_cfg)).sep_lut).is_null())) {
        return;
    }
    dma_ops = sde_reg_dma_get_ops(dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        return;
    }
    lut_flags = (((*(scaler3_cfg)).lut_flag) as u64);
    if ((((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (lut_flags))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut (lut_flags))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut (lut_flags))) as *mut u64)) as *const u64))) as i32) })) != 0) && ((((*(scaler3_cfg)).y_rgb_sep_lut_idx) < ((((10 as i32)) as u32)))))) && ((((*(scaler3_cfg)).sep_len) == ((1320 as u64))))) {
        (*((((&raw mut (lut))) as *mut *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((*(scaler3_cfg)).sep_lut).wrapping_offset(((((*(scaler3_cfg)).y_rgb_sep_lut_idx).wrapping_mul((((33 as i32)) as u32)))) as isize);
        config_lut = (1 as i32);
    }
    if ((((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (lut_flags))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((5 as i32)) as u64), (((((&raw mut (lut_flags))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((5 as i32)) as u64), (((((&raw mut (lut_flags))) as *mut u64)) as *const u64))) as i32) })) != 0) && ((((*(scaler3_cfg)).uv_sep_lut_idx) < ((((10 as i32)) as u32)))))) && ((((*(scaler3_cfg)).sep_len) == ((1320 as u64))))) {
        (*((((&raw mut (lut))) as *mut *mut u32)).wrapping_offset(((1 as i32)) as isize)) = ((*(scaler3_cfg)).sep_lut).wrapping_offset(((((*(scaler3_cfg)).uv_sep_lut_idx).wrapping_mul((((33 as i32)) as u32)))) as isize);
        config_lut = (1 as i32);
    }
    {
        filter = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = filter; let __nv = (__old).wrapping_add(1); filter = __nv; __old }; }
            if !(((((filter) < ((2 as i32)))) && ((config_lut) != 0))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (lut))) as *mut *mut u32)).wrapping_offset((filter) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            lut_offset = (0 as u32);
            lut_addr = (((((((256 as i32)) as u32)).wrapping_add(offset))).wrapping_add((*((((&raw const (off_tbl))) as *const u32)).wrapping_offset((filter) as isize))));
            {
                ((*(buf))).ops = (((2 as i32)) as u32);
                ((*(buf))).blk_offset = lut_addr;
                ((*(buf))).data_size = (((132 as u64)) as u32);
                ((*(buf))).data = (((((*((((&raw mut (lut))) as *mut *mut u32)).wrapping_offset((filter) as isize))).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
                ((*(buf))).inc = (0 as u32);
                ((*(buf))).wrap_size = (0 as u32);
                ((*(buf))).mask = (0 as u32);
            }
            rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(buf);
            if (rc) != 0 {
                __drm_err(((b"lut write failed ret %d\n\0".as_ptr()) as *const u8), rc);
                return;
            }
        }
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (lut_flags))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (lut_flags))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (lut_flags))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        i = (((1 as u64)) as i32);
        {
            ((*(buf))).ops = (((1 as i32)) as u32);
            ((*(buf))).blk_offset = (((((76 as i32)) as u32)).wrapping_add(offset));
            ((*(buf))).data_size = (((4u64)) as u32);
            ((*(buf))).data = (((((&raw mut (i))) as *mut i32)) as *mut u32);
            ((*(buf))).inc = (0 as u32);
            ((*(buf))).wrap_size = (0 as u32);
            ((*(buf))).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(buf);
        if (rc) != 0 {
            __drm_err(((b"lut write failed ret %d\n\0".as_ptr()) as *const u8), rc);
            return;
        }
    }
}

// source line 3872
unsafe extern "C" fn reg_dmav1_setup_cac(mut ctx: *mut sde_hw_pipe, mut dma_write_cfg: *mut sde_reg_dma_setup_ops_cfg, mut scaler3_cfg: *mut sde_hw_scaler3_cfg, mut offset: u32, mut op_mode: u32) -> i32 {
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut preload_re: u32 = 0 as u32;
    let mut thresh_le_y: u32 = 0 as u32;
    let mut thresh_le_uv: u32 = 0 as u32;
    let mut phase_step_y_h: u32 = 0 as u32;
    let mut phase_step_y_v: u32 = 0 as u32;
    let mut phase_step_uv_h: u32 = 0 as u32;
    let mut phase_step_uv_v: u32 = 0 as u32;
    let mut dst_uv: u32 = 0 as u32;
    let mut dst_le_off: u32 = 0 as u32;
    let mut cache: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut cac_cfg: *mut sde_hw_cac_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_cac_cfg);
    let mut rc: i32 = 0 as i32;
    '__lbl_skip_cac: {
        cac_cfg = (((&raw mut (*(scaler3_cfg)).cac_cfg)) as *mut sde_hw_cac_cfg);
        rc = (0 as i32);
        if (((!(!(ctx).is_null()))) || ((!(!(cac_cfg).is_null())))) {
            __drm_err(((b"invalid params\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
        if (!(!(dma_ops).is_null())) {
            __drm_err(((b"invalid dma ops\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        phase_step_y_h = (((((*((((&raw mut (*(scaler3_cfg)).phase_step_x)) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) & ((16777215 as i32)))) as u32);
        phase_step_y_v = (((((*((((&raw mut (*(scaler3_cfg)).phase_step_y)) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) & ((16777215 as i32)))) as u32);
        phase_step_uv_h = (((((*((((&raw mut (*(scaler3_cfg)).phase_step_x)) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) & ((16777215 as i32)))) as u32);
        phase_step_uv_v = (((((*((((&raw mut (*(scaler3_cfg)).phase_step_y)) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) & ((16777215 as i32)))) as u32);
        if (((!(((*(cac_cfg)).cac_mode) != 0))) && ((!(((*(cac_cfg)).fov_mode) != 0)))) {
            break '__lbl_skip_cac;
        }
        { let __old = phase_step_y_h; let __nv = (__old | ((((((((((*((((&raw mut (*(cac_cfg)).cac_le_inc_skip_x)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((29 as i32)) as u32))) | ((((((*((((&raw mut (*(cac_cfg)).cac_phase_inc_first_x)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((28 as i32)) as u32))))) as u32))); phase_step_y_h = __nv; __nv };
        { let __old = phase_step_y_v; let __nv = (__old | ((((((((((((*((((&raw mut (*(cac_cfg)).cac_le_inc_skip_y)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((29 as i32)) as u32))) | ((((((*((((&raw mut (*(cac_cfg)).cac_phase_inc_first_y)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((28 as i32)) as u32))))) | ((((((*((((&raw mut (*(cac_cfg)).cac_re_inc_skip_y)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((30 as i32)) as u32))))) as u32))); phase_step_y_v = __nv; __nv };
        { let __old = phase_step_uv_h; let __nv = (__old | ((((((((((*((((&raw mut (*(cac_cfg)).cac_le_inc_skip_x)) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((29 as i32)) as u32))) | ((((((*((((&raw mut (*(cac_cfg)).cac_phase_inc_first_x)) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((28 as i32)) as u32))))) as u32))); phase_step_uv_h = __nv; __nv };
        { let __old = phase_step_uv_v; let __nv = (__old | ((((((((((((*((((&raw mut (*(cac_cfg)).cac_le_inc_skip_y)) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((29 as i32)) as u32))) | ((((((*((((&raw mut (*(cac_cfg)).cac_phase_inc_first_y)) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((28 as i32)) as u32))))) | ((((((*((((&raw mut (*(cac_cfg)).cac_re_inc_skip_y)) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((30 as i32)) as u32))))) as u32))); phase_step_uv_v = __nv; __nv };
        { let __old = op_mode; let __nv = (__old | ((((*(cac_cfg)).cac_mode) << (((1 as i32)) as u32)))); op_mode = __nv; __nv };
        { let __old = op_mode; let __nv = (__old | ((((((*(cac_cfg)).uv_filter_cfg) & ((((3 as i32)) as u32)))) << (((24 as i32)) as u32)))); op_mode = __nv; __nv };
        { let __old = op_mode; let __nv = (__old | ((((((*(cac_cfg)).fov_mode) & ((((3 as i32)) as u32)))) << (((20 as i32)) as u32)))); op_mode = __nv; __nv };
        preload_re = (((((((*((((&raw mut (*(cac_cfg)).cac_re_preload_y)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((((127 as i32)) as u32)))) << (((24 as i32)) as u32))) | ((((((*((((&raw mut (*(cac_cfg)).cac_re_preload_y)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((127 as i32)) as u32)))) << (((8 as i32)) as u32))));
        thresh_le_y = (((((((*((((&raw mut (*(cac_cfg)).cac_le_thr_y)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((65535 as i32)) as u32)))) << (((16 as i32)) as u32))) | ((((*((((&raw mut (*(cac_cfg)).cac_le_thr_x)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((65535 as i32)) as u32)))));
        thresh_le_uv = (((((((*((((&raw mut (*(cac_cfg)).cac_le_thr_y)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((((65535 as i32)) as u32)))) << (((16 as i32)) as u32))) | ((((*((((&raw mut (*(cac_cfg)).cac_le_thr_x)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((((65535 as i32)) as u32)))));
        dst_uv = (((((((*(cac_cfg)).cac_dst_uv_h) & ((((65535 as i32)) as u32)))) << (((16 as i32)) as u32))) | ((((*(cac_cfg)).cac_dst_uv_w) & ((((65535 as i32)) as u32)))));
        dst_le_off = (((((((*(cac_cfg)).cac_le_dst_v_offset) & ((((65535 as i32)) as u32)))) << (((16 as i32)) as u32))) | ((((*(cac_cfg)).cac_le_dst_h_offset) & ((((65535 as i32)) as u32)))));
        (*((((&raw mut (cache))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = preload_re;
        (*((((&raw mut (cache))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((*((((&raw mut (*(cac_cfg)).cac_re_phase_init_y)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((2097151 as i32)) as u32)));
        (*((((&raw mut (cache))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (((*((((&raw mut (*(cac_cfg)).cac_re_phase_init_y)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((((2097151 as i32)) as u32)));
        (*((((&raw mut (cache))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = (*((((&raw mut (*(cac_cfg)).cac_le_phase_init2_x)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        {
            ((*(dma_write_cfg))).ops = (((2 as i32)) as u32);
            ((*(dma_write_cfg))).blk_offset = ((offset).wrapping_add((((160 as i32)) as u32)));
            ((*(dma_write_cfg))).data_size = (((16u64)) as u32);
            ((*(dma_write_cfg))).data = (((&raw mut (cache))) as *mut u32);
            ((*(dma_write_cfg))).inc = (0 as u32);
            ((*(dma_write_cfg))).wrap_size = (0 as u32);
            ((*(dma_write_cfg))).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
        if (rc) != 0 {
            __drm_err(((b"setting re phase failed ret %d\n\0".as_ptr()) as *const u8), rc);
            return rc;
        }
        (*((((&raw mut (cache))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (*(cac_cfg)).cac_le_phase_init2_y)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        (*((((&raw mut (cache))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut (*(cac_cfg)).cac_le_phase_init2_x)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
        (*((((&raw mut (cache))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (*((((&raw mut (*(cac_cfg)).cac_le_phase_init2_y)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
        (*((((&raw mut (cache))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = (*((((&raw mut (*(cac_cfg)).cac_re_phase_init2_y)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        {
            ((*(dma_write_cfg))).ops = (((2 as i32)) as u32);
            ((*(dma_write_cfg))).blk_offset = ((offset).wrapping_add((((176 as i32)) as u32)));
            ((*(dma_write_cfg))).data_size = (((16u64)) as u32);
            ((*(dma_write_cfg))).data = (((&raw mut (cache))) as *mut u32);
            ((*(dma_write_cfg))).inc = (0 as u32);
            ((*(dma_write_cfg))).wrap_size = (0 as u32);
            ((*(dma_write_cfg))).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
        if (rc) != 0 {
            __drm_err(((b"setting le phase failed ret %d\n\0".as_ptr()) as *const u8), rc);
            return rc;
        }
        (*((((&raw mut (cache))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (*(cac_cfg)).cac_re_phase_init2_y)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
        (*((((&raw mut (cache))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = thresh_le_y;
        (*((((&raw mut (cache))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = thresh_le_uv;
        (*((((&raw mut (cache))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = (((((*((((&raw mut (*(cac_cfg)).cac_re_thr_y)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((65535 as i32)) as u32)))) << (((16 as i32)) as u32));
        {
            ((*(dma_write_cfg))).ops = (((2 as i32)) as u32);
            ((*(dma_write_cfg))).blk_offset = ((offset).wrapping_add((((192 as i32)) as u32)));
            ((*(dma_write_cfg))).data_size = (((16u64)) as u32);
            ((*(dma_write_cfg))).data = (((&raw mut (cache))) as *mut u32);
            ((*(dma_write_cfg))).inc = (0 as u32);
            ((*(dma_write_cfg))).wrap_size = (0 as u32);
            ((*(dma_write_cfg))).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
        if (rc) != 0 {
            __drm_err(((b"setting cac threshold failed ret %d\n\0".as_ptr()) as *const u8), rc);
            return rc;
        }
        (*((((&raw mut (cache))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(cac_cfg)).cac_re_thr_y)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((((65535 as i32)) as u32)))) << (((16 as i32)) as u32));
        (*((((&raw mut (cache))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = dst_uv;
        (*((((&raw mut (cache))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = dst_le_off;
        (*((((&raw mut (cache))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = (((((*(cac_cfg)).cac_re_dst_v_offset) & ((((65535 as i32)) as u32)))) << (((16 as i32)) as u32));
        {
            ((*(dma_write_cfg))).ops = (((2 as i32)) as u32);
            ((*(dma_write_cfg))).blk_offset = ((offset).wrapping_add((((208 as i32)) as u32)));
            ((*(dma_write_cfg))).data_size = (((16u64)) as u32);
            ((*(dma_write_cfg))).data = (((&raw mut (cache))) as *mut u32);
            ((*(dma_write_cfg))).inc = (0 as u32);
            ((*(dma_write_cfg))).wrap_size = (0 as u32);
            ((*(dma_write_cfg))).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
        if (rc) != 0 {
            __drm_err(((b"setting dst size failed ret %d\n\0".as_ptr()) as *const u8), rc);
            return rc;
        }
        {
            ((*(dma_write_cfg))).ops = (((1 as i32)) as u32);
            ((*(dma_write_cfg))).blk_offset = ((offset).wrapping_add((((104 as i32)) as u32)));
            ((*(dma_write_cfg))).data_size = (((4u64)) as u32);
            ((*(dma_write_cfg))).data = (((&raw mut (*(cac_cfg)).cac_asym_phase_step_h)) as *mut u32);
            ((*(dma_write_cfg))).inc = (0 as u32);
            ((*(dma_write_cfg))).wrap_size = (0 as u32);
            ((*(dma_write_cfg))).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
        if (rc) != 0 {
            __drm_err(((b"setting cac_asym_phase_step_h failed ret %d\n\0".as_ptr()) as *const u8), rc);
            return rc;
        }
        {
            ((*(dma_write_cfg))).ops = (((1 as i32)) as u32);
            ((*(dma_write_cfg))).blk_offset = ((offset).wrapping_add((((108 as i32)) as u32)));
            ((*(dma_write_cfg))).data_size = (((4u64)) as u32);
            ((*(dma_write_cfg))).data = (((&raw mut (*(cac_cfg)).cac_asym_phase_step_v)) as *mut u32);
            ((*(dma_write_cfg))).inc = (0 as u32);
            ((*(dma_write_cfg))).wrap_size = (0 as u32);
            ((*(dma_write_cfg))).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
        if (rc) != 0 {
            __drm_err(((b"setting cac_asym_phase_step_v failed ret %d\n\0".as_ptr()) as *const u8), rc);
            return rc;
        }
        {
            ((*(dma_write_cfg))).ops = (((1 as i32)) as u32);
            ((*(dma_write_cfg))).blk_offset = ((offset).wrapping_add((((136 as i32)) as u32)));
            ((*(dma_write_cfg))).data_size = (((4u64)) as u32);
            ((*(dma_write_cfg))).data = (((&raw mut (*(cac_cfg)).cac_re_phase_step_v)) as *mut u32);
            ((*(dma_write_cfg))).inc = (0 as u32);
            ((*(dma_write_cfg))).wrap_size = (0 as u32);
            ((*(dma_write_cfg))).mask = (0 as u32);
        }
        if (rc) != 0 {
            __drm_err(((b"setting cac_re_phase_step_v failed ret %d\n\0".as_ptr()) as *const u8), rc);
            return rc;
        }
        {
            ((*(dma_write_cfg))).ops = (((1 as i32)) as u32);
            ((*(dma_write_cfg))).blk_offset = ((offset).wrapping_add((((140 as i32)) as u32)));
            ((*(dma_write_cfg))).data_size = (((4u64)) as u32);
            ((*(dma_write_cfg))).data = (((&raw mut (*(cac_cfg)).cac_re_asym_phase_step_v)) as *mut u32);
            ((*(dma_write_cfg))).inc = (0 as u32);
            ((*(dma_write_cfg))).wrap_size = (0 as u32);
            ((*(dma_write_cfg))).mask = (0 as u32);
        }
        if (rc) != 0 {
            __drm_err(((b"setting cac_re_asym_phase_step_v failed ret %d\n\0".as_ptr()) as *const u8), rc);
            return rc;
        }
    } // label: skip_cac
    (*((((&raw mut (cache))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = phase_step_y_h;
    (*((((&raw mut (cache))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = phase_step_y_v;
    (*((((&raw mut (cache))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = phase_step_uv_h;
    (*((((&raw mut (cache))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = phase_step_uv_v;
    {
        ((*(dma_write_cfg))).ops = (((2 as i32)) as u32);
        ((*(dma_write_cfg))).blk_offset = ((offset).wrapping_add((((16 as i32)) as u32)));
        ((*(dma_write_cfg))).data_size = (((16u64)) as u32);
        ((*(dma_write_cfg))).data = (((&raw mut (cache))) as *mut u32);
        ((*(dma_write_cfg))).inc = (0 as u32);
        ((*(dma_write_cfg))).wrap_size = (0 as u32);
        ((*(dma_write_cfg))).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
    if (rc) != 0 {
        __drm_err(((b"setting phase failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return rc;
    }
    {
        ((*(dma_write_cfg))).ops = (((1 as i32)) as u32);
        ((*(dma_write_cfg))).blk_offset = ((offset).wrapping_add((((4 as i32)) as u32)));
        ((*(dma_write_cfg))).data_size = (((4u64)) as u32);
        ((*(dma_write_cfg))).data = (((&raw mut (op_mode))) as *mut u32);
        ((*(dma_write_cfg))).inc = (0 as u32);
        ((*(dma_write_cfg))).wrap_size = (0 as u32);
        ((*(dma_write_cfg))).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
    if (rc) != 0 {
        __drm_err(((b"setting opmode failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return rc;
    }
    return (0 as i32);
    0 as i32
}

// source line 4035
unsafe extern "C" fn reg_dmav1_setup_scaler3_de(mut buf: *mut sde_reg_dma_setup_ops_cfg, mut scaler3_cfg: *mut sde_hw_scaler3_cfg, mut offset: u32, mut de_lpf: bool, mut dpu_idx: u32) -> i32 {
    let mut de_config: [u32; 7] = core::mem::zeroed::<[u32; 7]>();
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut rc: i32 = 0 as i32;
    let mut de_cfg: *mut sde_hw_scaler3_de_cfg = (((&raw mut (*(scaler3_cfg)).de)) as *mut sde_hw_scaler3_de_cfg);
    let mut de_lpf_config: u32 = 0 as u32;
    dma_ops = sde_reg_dma_get_ops(dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        return ((95 as i32)).wrapping_neg();
    }
    (*((((&raw mut (de_config))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((((*(de_cfg)).sharpen_level1) as i32)) & ((511 as i32)))) | ((((((((*(de_cfg)).sharpen_level2) as i32)) & ((511 as i32)))) << (((16 as i32)) as u32))))) as u32);
    (*((((&raw mut (de_config))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((((((((((((((*(de_cfg)).limit) as i32)) & ((15 as i32)))) << (((9 as i32)) as u32))) | ((((((((*(de_cfg)).prec_shift) as i32)) & ((7 as i32)))) << (((13 as i32)) as u32))))) | ((((((((*(de_cfg)).clip) as i32)) & ((7 as i32)))) << (((16 as i32)) as u32))))) as u32)) | ((((((*(de_cfg)).blend) & ((((15 as i32)) as u32)))) << (((20 as i32)) as u32))));
    (*((((&raw mut (de_config))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (((((((((*(de_cfg)).thr_quiet) as i32)) & ((255 as i32)))) | ((((((((*(de_cfg)).thr_dieout) as i32)) & ((1023 as i32)))) << (((16 as i32)) as u32))))) as u32);
    (*((((&raw mut (de_config))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = (((((((((*(de_cfg)).thr_low) as i32)) & ((1023 as i32)))) | ((((((((*(de_cfg)).thr_high) as i32)) & ((1023 as i32)))) << (((16 as i32)) as u32))))) as u32);
    (*((((&raw mut (de_config))) as *mut u32)).wrapping_offset(((4 as i32)) as isize)) = (((((((((((*((((&raw mut (*(de_cfg)).adjust_a)) as *mut i16)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((1023 as i32)))) | ((((((((*((((&raw mut (*(de_cfg)).adjust_a)) as *mut i16)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((1023 as i32)))) << (((10 as i32)) as u32))))) | ((((((((*((((&raw mut (*(de_cfg)).adjust_a)) as *mut i16)).wrapping_offset(((2 as i32)) as isize))) as i32)) & ((1023 as i32)))) << (((20 as i32)) as u32))))) as u32);
    (*((((&raw mut (de_config))) as *mut u32)).wrapping_offset(((5 as i32)) as isize)) = (((((((((((*((((&raw mut (*(de_cfg)).adjust_b)) as *mut i16)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((1023 as i32)))) | ((((((((*((((&raw mut (*(de_cfg)).adjust_b)) as *mut i16)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((1023 as i32)))) << (((10 as i32)) as u32))))) | ((((((((*((((&raw mut (*(de_cfg)).adjust_b)) as *mut i16)).wrapping_offset(((2 as i32)) as isize))) as i32)) & ((1023 as i32)))) << (((20 as i32)) as u32))))) as u32);
    (*((((&raw mut (de_config))) as *mut u32)).wrapping_offset(((6 as i32)) as isize)) = (((((((((((*((((&raw mut (*(de_cfg)).adjust_c)) as *mut i16)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((1023 as i32)))) | ((((((((*((((&raw mut (*(de_cfg)).adjust_c)) as *mut i16)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((1023 as i32)))) << (((10 as i32)) as u32))))) | ((((((((*((((&raw mut (*(de_cfg)).adjust_c)) as *mut i16)).wrapping_offset(((2 as i32)) as isize))) as i32)) & ((1023 as i32)))) << (((20 as i32)) as u32))))) as u32);
    {
        ((*(buf))).ops = (((2 as i32)) as u32);
        ((*(buf))).blk_offset = ((offset).wrapping_add((((36 as i32)) as u32)));
        ((*(buf))).data_size = (((28u64)) as u32);
        ((*(buf))).data = (((&raw mut (de_config))) as *mut u32);
        ((*(buf))).inc = (0 as u32);
        ((*(buf))).wrap_size = (0 as u32);
        ((*(buf))).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(buf);
    if (rc) != 0 {
        __drm_err(((b"de write failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return rc;
    }
    if de_lpf {
        if ((((*(scaler3_cfg)).de_lpf_flags) & ((((1 as i32)) as u32)))) != 0 {
            de_lpf_config = (((((((*(scaler3_cfg)).de_lpf_l) & ((((1023 as i32)) as u32)))) | ((((((*(scaler3_cfg)).de_lpf_m) & ((((1023 as i32)) as u32)))) << (((10 as i32)) as u32))))) | ((((((*(scaler3_cfg)).de_lpf_h) & ((((1023 as i32)) as u32)))) << (((20 as i32)) as u32))));
        } else {
            de_lpf_config = (((1072693248 as i32)) as u32);
        }
        {
            ((*(buf))).ops = (((1 as i32)) as u32);
            ((*(buf))).blk_offset = ((offset).wrapping_add((((100 as i32)) as u32)));
            ((*(buf))).data_size = (((4u64)) as u32);
            ((*(buf))).data = (((&raw mut (de_lpf_config))) as *mut u32);
            ((*(buf))).inc = (0 as u32);
            ((*(buf))).wrap_size = (0 as u32);
            ((*(buf))).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(buf);
        if (rc) != 0 {
            __drm_err(((b"de lpf write failed ret %d\n\0".as_ptr()) as *const u8), rc);
            return rc;
        }
    }
    return (0 as i32);
}

// source line 4103
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_vig_qseed3(mut ctx: *mut sde_hw_pipe, mut sspp: *mut sde_hw_pipe_cfg, mut pe: *mut sde_hw_pixel_ext, mut scaler_cfg: *mut core::ffi::c_void) {
    let mut scaler3_cfg: *mut sde_hw_scaler3_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_scaler3_cfg);
    let mut rc: i32 = 0 as i32;
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut kick_off: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    let mut hw_cfg: sde_hw_cp_cfg = core::mem::zeroed::<sde_hw_cp_cfg>();
    let mut op_mode: u32 = 0 as u32;
    let mut offset: u32 = 0 as u32;
    let mut preload: u32 = 0 as u32;
    let mut src_y_rgb: u32 = 0 as u32;
    let mut src_uv: u32 = 0 as u32;
    let mut dst: u32 = 0 as u32;
    let mut dir_weight: u32 = 0 as u32;
    let mut cache: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut idx: u32 = 0 as u32;
    let mut de_lpf_cap: bool = false;
    '__lbl_end: {
        scaler3_cfg = ((scaler_cfg) as *mut sde_hw_scaler3_cfg);
        hw_cfg = core::mem::zeroed::<sde_hw_cp_cfg>();
        op_mode = (0 as u32);
        idx = (((1 as i32)) as u32);
        de_lpf_cap = ((0 as i32)) != 0;
        if (((((!(!(ctx).is_null()))) || ((!(!(pe).is_null()))))) || ((!(!(scaler_cfg).is_null())))) {
            __drm_err(((b"invalid params ctx %pK pe %pK scaler_cfg %pK\0".as_ptr()) as *const u8), ctx, pe, scaler_cfg);
            return;
        }
        (hw_cfg).ctl = (((*(ctx)).ctl) as *mut core::ffi::c_void);
        (hw_cfg).payload = scaler_cfg;
        (hw_cfg).len = (((536u64)) as u32);
        rc = reg_dma_sspp_check(ctx, (((((&raw mut (hw_cfg))) as *mut sde_hw_cp_cfg)) as *mut core::ffi::c_void), (0 as u32), idx);
        if (((rc) != 0) || ((!(!(sspp).is_null())))) {
            __drm_err(((b"invalid params rc %d sspp %pK\n\0".as_ptr()) as *const u8), rc, sspp);
            return;
        }
        offset = ((*((*((*(ctx)).cap)).sblk)).scaler_blk).regdma_base;
        dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
        if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
            return;
        }
        (((*(dma_ops)).reset_reg_dma_buf).unwrap_unchecked())((*((((((((((((((((&raw mut (sspp_buf))) as *mut [[[*mut sde_reg_dma_buffer; 2]; 15]; 25])).wrapping_offset((idx) as isize))) as *mut [[*mut sde_reg_dma_buffer; 2]; 15])).wrapping_offset(((0 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)));
        {
            memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
            (dma_write_cfg).blk = (*((((&raw mut (sspp_mapping))) as *mut u32)).wrapping_offset(((*(ctx)).idx) as isize));
            (dma_write_cfg).feature = (0 as u32);
            (dma_write_cfg).dma_buf = (*((((((((((((((((&raw mut (sspp_buf))) as *mut [[[*mut sde_reg_dma_buffer; 2]; 15]; 25])).wrapping_offset((idx) as isize))) as *mut [[*mut sde_reg_dma_buffer; 2]; 15])).wrapping_offset(((0 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
        }
        {
            (dma_write_cfg).ops = (0 as u32);
            (dma_write_cfg).blk_offset = (0 as u32);
            (dma_write_cfg).data_size = (0 as u32);
            (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
            (dma_write_cfg).inc = (0 as u32);
            (dma_write_cfg).wrap_size = (0 as u32);
            (dma_write_cfg).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
        if (rc) != 0 {
            __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
            return;
        }
        if (!(((*(scaler3_cfg)).enable) != 0)) {
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_vig_qseed3\0".as_ptr()) as *const u8), (4152 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (0 as i32), (3235823343 as u32));
            break '__lbl_end;
        } else {
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_vig_qseed3\0".as_ptr()) as *const u8), (4155 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (1 as i32), (3235823343 as u32));
        }
        op_mode = (((1 as u64)) as u32);
        { let __old = op_mode; let __nv = (__old | ((((((*(scaler3_cfg)).y_rgb_filter_cfg) & ((((3 as i32)) as u32)))) << (((16 as i32)) as u32)))); op_mode = __nv; __nv };
        if ((!(((*(sspp)).layout).format).is_null()) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(((*(sspp)).layout).format)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw const (*(((*(sspp)).layout).format)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw const (*(((*(sspp)).layout).format)).flag)) as *const u64)) as *const u64))) as i32) })) != 0)) {
            { let __old = op_mode; let __nv = (__old | ((((4096 as u64)) as u32))); op_mode = __nv; __nv };
            { let __old = op_mode; let __nv = (__old | ((((((*(scaler3_cfg)).uv_filter_cfg) & ((((3 as i32)) as u32)))) << (((24 as i32)) as u32)))); op_mode = __nv; __nv };
        }
        { let __old = op_mode; let __nv = (__old | ((((((*(scaler3_cfg)).blend_cfg) & ((((1 as i32)) as u32)))) << (((31 as i32)) as u32)))); op_mode = __nv; __nv };
        { let __old = op_mode; let __nv = (__old | ((((if ((*(scaler3_cfg)).dir_en) != 0 { (16 as u64) } else { (0 as u64) })) as u32))); op_mode = __nv; __nv };
        { let __old = op_mode; let __nv = (__old | ((((if ((((*(scaler3_cfg)).dir_en) != 0) && (((*(scaler3_cfg)).cor_en) != 0)) { (32 as u64) } else { (0 as u64) })) as u32))); op_mode = __nv; __nv };
        { let __old = op_mode; let __nv = (__old | ((((if ((((*(scaler3_cfg)).dir_en) != 0) && (((*(scaler3_cfg)).dir45_en) != 0)) { (64 as u64) } else { (0 as u64) })) as u32))); op_mode = __nv; __nv };
        { let __old = op_mode; let __nv = (__old | ((((if ((*(scaler3_cfg)).dyn_exp_disabled) != 0 { (8192 as u64) } else { (0 as u64) })) as u32))); op_mode = __nv; __nv };
        preload = (((((((((*((((&raw mut (*(scaler3_cfg)).preload_x)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((127 as i32)) as u32)))) | ((((((*((((&raw mut (*(scaler3_cfg)).preload_y)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((127 as i32)) as u32)))) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut (*(scaler3_cfg)).preload_x)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((((127 as i32)) as u32)))) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut (*(scaler3_cfg)).preload_y)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((((127 as i32)) as u32)))) << (((24 as i32)) as u32))));
        src_y_rgb = (((((*((((&raw mut (*(scaler3_cfg)).src_width)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((65535 as i32)) as u32)))) | ((((((*((((&raw mut (*(scaler3_cfg)).src_height)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((65535 as i32)) as u32)))) << (((16 as i32)) as u32))));
        src_uv = (((((*((((&raw mut (*(scaler3_cfg)).src_width)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((((65535 as i32)) as u32)))) | ((((((*((((&raw mut (*(scaler3_cfg)).src_height)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((((65535 as i32)) as u32)))) << (((16 as i32)) as u32))));
        dst = (((((*(scaler3_cfg)).dst_width) & ((((65535 as i32)) as u32)))) | ((((((*(scaler3_cfg)).dst_height) & ((((65535 as i32)) as u32)))) << (((16 as i32)) as u32))));
        if (((*(scaler3_cfg)).de).enable) != 0 {
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(ctx)).cap)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((33 as i32)) as u64), (((((&raw mut (*((*(ctx)).cap)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((33 as i32)) as u64), (((((&raw mut (*((*(ctx)).cap)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                de_lpf_cap = ((1 as i32)) != 0;
            }
            rc = reg_dmav1_setup_scaler3_de((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg), scaler3_cfg, offset, de_lpf_cap, (*(ctx)).dpu_idx);
            if (!((rc) != 0)) {
                { let __old = op_mode; let __nv = (__old | ((((256 as u64)) as u32))); op_mode = __nv; __nv };
            }
        }
        ((((*(ctx)).ops).setup_scaler_lut).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg), scaler3_cfg, offset, (*(ctx)).dpu_idx);
        (*((((&raw mut (cache))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(scaler3_cfg)).init_phase_x)) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) & ((2097151 as i32)))) as u32);
        (*((((&raw mut (cache))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((((*((((&raw mut (*(scaler3_cfg)).init_phase_y)) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) & ((2097151 as i32)))) as u32);
        (*((((&raw mut (cache))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (((((*((((&raw mut (*(scaler3_cfg)).init_phase_x)) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) & ((2097151 as i32)))) as u32);
        (*((((&raw mut (cache))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = (((((*((((&raw mut (*(scaler3_cfg)).init_phase_y)) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) & ((2097151 as i32)))) as u32);
        {
            (dma_write_cfg).ops = (((2 as i32)) as u32);
            (dma_write_cfg).blk_offset = ((offset).wrapping_add((((144 as i32)) as u32)));
            (dma_write_cfg).data_size = (((16u64)) as u32);
            (dma_write_cfg).data = (((&raw mut (cache))) as *mut u32);
            (dma_write_cfg).inc = (0 as u32);
            (dma_write_cfg).wrap_size = (0 as u32);
            (dma_write_cfg).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
        if (rc) != 0 {
            __drm_err(((b"setting phase failed ret %d\n\0".as_ptr()) as *const u8), rc);
            return;
        }
        {
            (dma_write_cfg).ops = (((1 as i32)) as u32);
            (dma_write_cfg).blk_offset = ((offset).wrapping_add((((32 as i32)) as u32)));
            (dma_write_cfg).data_size = (((4u64)) as u32);
            (dma_write_cfg).data = (((&raw mut (preload))) as *mut u32);
            (dma_write_cfg).inc = (0 as u32);
            (dma_write_cfg).wrap_size = (0 as u32);
            (dma_write_cfg).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
        if (rc) != 0 {
            __drm_err(((b"setting preload failed ret %d\n\0".as_ptr()) as *const u8), rc);
            return;
        }
        (*((((&raw mut (cache))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = src_y_rgb;
        (*((((&raw mut (cache))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = src_uv;
        (*((((&raw mut (cache))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = dst;
        {
            (dma_write_cfg).ops = (((2 as i32)) as u32);
            (dma_write_cfg).blk_offset = ((offset).wrapping_add((((64 as i32)) as u32)));
            (dma_write_cfg).data_size = (((12 as u64)) as u32);
            (dma_write_cfg).data = (((&raw mut (cache))) as *mut u32);
            (dma_write_cfg).inc = (0 as u32);
            (dma_write_cfg).wrap_size = (0 as u32);
            (dma_write_cfg).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
        if (rc) != 0 {
            __drm_err(((b"setting sizes failed ret %d\n\0".as_ptr()) as *const u8), rc);
            return;
        }
        if is_qseed3_rev_qseed3lite((*(ctx)).catalog) {
            dir_weight = (((*(scaler3_cfg)).dir_weight) & ((((255 as i32)) as u32)));
            {
                (dma_write_cfg).ops = (((1 as i32)) as u32);
                (dma_write_cfg).blk_offset = ((offset).wrapping_add((((96 as i32)) as u32)));
                (dma_write_cfg).data_size = (((4u64)) as u32);
                (dma_write_cfg).data = (((&raw mut (dir_weight))) as *mut u32);
                (dma_write_cfg).inc = (0 as u32);
                (dma_write_cfg).wrap_size = (0 as u32);
                (dma_write_cfg).mask = (0 as u32);
            }
            rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
            if (rc) != 0 {
                __drm_err(((b"lut write failed ret %d\n\0".as_ptr()) as *const u8), rc);
                return;
            }
        }
    } // label: end
    if !(((*(sspp)).layout).format).is_null() {
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(((*(sspp)).layout).format)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw const (*(((*(sspp)).layout).format)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw const (*(((*(sspp)).layout).format)).flag)) as *const u64)) as *const u64))) as i32) })) != 0)) {
            { let __old = op_mode; let __nv = (__old | ((((16384 as u64)) as u32))); op_mode = __nv; __nv };
        }
        if ((*(((*(sspp)).layout).format)).alpha_enable) != 0 {
            { let __old = op_mode; let __nv = (__old | ((((1024 as u64)) as u32))); op_mode = __nv; __nv };
            { let __old = op_mode; let __nv = (__old | ((((((*(scaler3_cfg)).alpha_filter_cfg) & ((((3 as i32)) as u32)))) << (((29 as i32)) as u32)))); op_mode = __nv; __nv };
        }
    }
    rc = reg_dmav1_setup_cac(ctx, (((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg), scaler3_cfg, offset, op_mode);
    if (rc) != 0 {
        __drm_err(((b"setting cac params failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    {
        memset((((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
        (kick_off).ctl = (((hw_cfg).ctl) as *mut sde_hw_ctl);
        (kick_off).dma_buf = (*((((((((((((((((&raw mut (sspp_buf))) as *mut [[[*mut sde_reg_dma_buffer; 2]; 15]; 25])).wrapping_offset((idx) as isize))) as *mut [[*mut sde_reg_dma_buffer; 2]; 15])).wrapping_offset(((0 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
        (kick_off).op = (((1 as i32)) as u32);
        (kick_off).dma_type = (0 as u32);
        (kick_off).queue_select = (0 as u32);
        (kick_off).trigger_mode = (0 as u32);
        (kick_off).feature = (0 as u32);
    }
    rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
    if (rc) != 0 {
        __drm_err(((b"failed to kick off ret %d\n\0".as_ptr()) as *const u8), rc);
    }
}

// source line 4271
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_init_ltm_op_v6(mut feature: i32, mut ctx: *mut sde_hw_dspp) -> i32 {
    let mut rc: i32 = ((524 as i32)).wrapping_neg();
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut is_supported: bool = ((0 as i32)) != 0;
    let mut blk: u32 = 0 as u32;
    let mut idx: u32 = (*(ctx)).idx;
    if ((((feature) >= ((4 as i32)))) || (((idx) >= ((((5 as i32)) as u32))))) {
        __drm_err(((b"invalid feature %x max %x ltm idx %x max %xd\n\0".as_ptr()) as *const u8), feature, (4 as i32), idx, (5 as i32));
        return rc;
    }
    if (((*((((&raw mut (ltm_feature_map))) as *mut u32)).wrapping_offset((feature) as isize))) >= ((((25 as i32)) as u32))) {
        __drm_err(((b"invalid feature map %d for feature %d\n\0".as_ptr()) as *const u8), (*((((&raw mut (ltm_feature_map))) as *mut u32)).wrapping_offset((feature) as isize)), feature);
        return ((524 as i32)).wrapping_neg();
    }
    dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        return ((524 as i32)).wrapping_neg();
    }
    blk = (*((((&raw mut (ltm_mapping))) as *mut u32)).wrapping_offset((idx) as isize));
    rc = (((*(dma_ops)).check_support).unwrap_unchecked())((*((((&raw mut (ltm_feature_map))) as *mut u32)).wrapping_offset((feature) as isize)), blk, (((&raw mut (is_supported))) as *mut bool));
    if (!((rc) != 0)) {
        rc = (if (((is_supported) as i32)) != 0 { (0 as i32) } else { ((524 as i32)).wrapping_neg() });
    }
    if (!((rc) != 0)) {
        rc = reg_dma_buf_init((((((((((((((((&raw mut (ltm_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((*((((&raw mut (ltm_feature_map))) as *mut u32)).wrapping_offset((feature) as isize))) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset((idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize))) as *mut *mut sde_reg_dma_buffer), (*((((&raw mut (ltm_feature_reg_dma_sz))) as *mut u32)).wrapping_offset((feature) as isize)), (*(ctx)).dpu_idx);
    }
    return rc;
}

// source line 4309
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_deinit_ltm_ops(mut ctx: *mut sde_hw_dspp) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut idx: u32 = (*(ctx)).idx;
    dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        return ((524 as i32)).wrapping_neg();
    }
    if ((idx) >= ((((5 as i32)) as u32))) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"invalid ltm idx %x max %xd\n\0".as_ptr()) as *const u8), idx, (5 as i32));
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((25 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((((((((((&raw mut (ltm_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset((i) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset((idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            (((*(dma_ops)).dealloc_reg_dma).unwrap_unchecked())((*((((((((((((&raw mut (ltm_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset((i) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset((idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)), (*(ctx)).dpu_idx);
            (*((((((((((((&raw mut (ltm_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset((i) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset((idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_reg_dma_buffer);
        }
    }
    return (0 as i32);
}

// source line 4334
unsafe extern "C" fn reg_dma_ltm_check(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void, mut feature: u32) -> i32 {
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    if (((!(!(ctx).is_null()))) || ((!(!(cfg).is_null())))) {
        __drm_err(((b"invalid ctx %pK cfg %pK\n\0".as_ptr()) as *const u8), ctx, cfg);
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((!(!((*(hw_cfg)).ctl).is_null()))) || ((((*(ctx)).idx) >= ((((5 as i32)) as u32)))))) || (((feature) >= ((((25 as i32)) as u32)))))) || ((((*(ctx)).dpu_idx) >= ((((2 as i32)) as u32))))) {
        __drm_err(((b"invalid ctl %pK dspp idx %d feature %d dpu idx %d\n\0".as_ptr()) as *const u8), (*(hw_cfg)).ctl, (*(ctx)).idx, feature, (*(ctx)).dpu_idx);
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*((((((((((((&raw mut (ltm_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset((feature) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize))).is_null())) {
        __drm_err(((b"invalid dma_buf\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 4358
unsafe extern "C" fn reg_dmav1_get_ltm_blk(mut hw_cfg: *mut sde_hw_cp_cfg, mut idx: u32, mut dspp_idx: *mut u32, mut blk: *mut u32) -> i32 {
    let mut hw_lm: *mut sde_hw_mixer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_mixer);
    let mut i: u32 = (0 as u32);
    let mut num_mixers: u32 = (0 as u32);
    if ((idx) >= ((((5 as i32)) as u32))) {
        __drm_err(((b"invalid ltm idx %d\n\0".as_ptr()) as *const u8), idx);
        return ((22 as i32)).wrapping_neg();
    }
    num_mixers = (*(hw_cfg)).num_of_mixers;
    hw_lm = (((*(hw_cfg)).mixer_info) as *mut sde_hw_mixer);
    if ((num_mixers) == ((((1 as i32)) as u32))) {
        (*(blk)) = (*((((&raw mut (ltm_mapping))) as *mut u32)).wrapping_offset((idx) as isize));
        (*(dspp_idx).wrapping_offset(((0 as i32)) as isize)) = (*((*((((&raw mut (*(hw_cfg)).dspp)) as *mut *mut sde_hw_dspp)).wrapping_offset(((0 as i32)) as isize)))).idx;
    } else {
        if ((num_mixers) == ((((2 as i32)) as u32))) {
            if ((*(hw_lm)).cfg).right_mixer {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"slave LTM instance\n\0".as_ptr()) as *const u8));
                return ((114 as i32)).wrapping_neg();
            }
            (*(blk)) = (0 as u32);
            {
                i = (0 as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (num_mixers))) { break '__kf_loop_1; }
                    if ((!((*((((&raw mut (*(hw_cfg)).dspp)) as *mut *mut sde_hw_dspp)).wrapping_offset((i) as isize))).is_null()) && (((i) < ((((5 as i32)) as u32))))) {
                        (*(dspp_idx).wrapping_offset((i) as isize)) = (*((*((((&raw mut (*(hw_cfg)).dspp)) as *mut *mut sde_hw_dspp)).wrapping_offset((i) as isize)))).idx;
                        { let __lp = (blk) as *mut u32; let __old = *__lp; let __nv = (__old | ((*((((&raw mut (ltm_mapping))) as *mut u32)).wrapping_offset(((*(dspp_idx).wrapping_offset((i) as isize))) as isize)))); *__lp = __nv; __nv };
                    } else {
                        __drm_err(((b"invalid dspp = %pK, i = %d\n\0".as_ptr()) as *const u8), (*((((&raw mut (*(hw_cfg)).dspp)) as *mut *mut sde_hw_dspp)).wrapping_offset((i) as isize)), i);
                        return ((22 as i32)).wrapping_neg();
                    }
                }
            }
        } else {
            __drm_err(((b"invalid num_of_mixers %d for LTM\n\0".as_ptr()) as *const u8), (*(hw_cfg)).num_of_mixers);
            return ((22 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 4399
unsafe extern "C" fn ltm_initv1_disable(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void, mut num_mixers: u32, mut dspp_idx: *mut u32) {
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut kick_off: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = (0 as i32);
    let mut idx: u32 = (0 as u32);
    let mut opmode: u32 = (0 as u32);
    idx = (*(ctx)).idx;
    if ((idx) >= ((((5 as i32)) as u32))) {
        __drm_err(((b"invalid ltm idx %d\n\0".as_ptr()) as *const u8), (*(ctx)).idx);
        return;
    }
    dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        return;
    }
    (((*(dma_ops)).reset_reg_dma_buf).unwrap_unchecked())((*((((((((((((&raw mut (ltm_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((15 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset((idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)));
    {
        memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
        (dma_write_cfg).blk = (*((((&raw mut (ltm_mapping))) as *mut u32)).wrapping_offset((idx) as isize));
        (dma_write_cfg).feature = (((15 as i32)) as u32);
        (dma_write_cfg).dma_buf = (*((((((((((((&raw mut (ltm_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((15 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset((idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_mixers))) { break '__kf_loop_1; }
            (dma_write_cfg).blk = (*((((&raw mut (ltm_mapping))) as *mut u32)).wrapping_offset(((*(dspp_idx).wrapping_offset((i) as isize))) as isize));
            {
                (dma_write_cfg).ops = (0 as u32);
                (dma_write_cfg).blk_offset = (0 as u32);
                (dma_write_cfg).data_size = (0 as u32);
                (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
                (dma_write_cfg).inc = (0 as u32);
                (dma_write_cfg).wrap_size = (0 as u32);
                (dma_write_cfg).mask = (0 as u32);
            }
            rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
            if (rc) != 0 {
                __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
                return;
            }
            { let __lp = ((((((((((&raw mut (ltm_vlut_ops_mask))) as *mut [u32; 2])).wrapping_offset(((*(dspp_idx).wrapping_offset((i) as isize))) as isize))) as *mut u32)).wrapping_offset(((*(ctx)).dpu_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2 as u32))))); *__lp = __nv; __nv };
            { let __lp = ((((((((((&raw mut (ltm_vlut_ops_mask))) as *mut [u32; 2])).wrapping_offset(((*(dspp_idx).wrapping_offset((i) as isize))) as isize))) as *mut u32)).wrapping_offset(((*(ctx)).dpu_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((1 as u32))))); *__lp = __nv; __nv };
            { let __lp = ((((((((((&raw mut (ltm_vlut_ops_mask))) as *mut [u32; 2])).wrapping_offset(((*(dspp_idx).wrapping_offset((i) as isize))) as isize))) as *mut u32)).wrapping_offset(((*(ctx)).dpu_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((16 as u32))))); *__lp = __nv; __nv };
            {
                (dma_write_cfg).ops = (((5 as i32)) as u32);
                (dma_write_cfg).blk_offset = (((4 as i32)) as u32);
                (dma_write_cfg).data_size = (((4u64)) as u32);
                (dma_write_cfg).data = (((&raw mut (opmode))) as *mut u32);
                (dma_write_cfg).inc = (0 as u32);
                (dma_write_cfg).wrap_size = (0 as u32);
                (dma_write_cfg).mask = (4294937775 as u32);
            }
            rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
            if (rc) != 0 {
                __drm_err(((b"opmode write failed ret %d\n\0".as_ptr()) as *const u8), rc);
                return;
            }
        }
    }
    {
        memset((((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
        (kick_off).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
        (kick_off).dma_buf = (*((((((((((((&raw mut (ltm_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((15 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset((idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
        (kick_off).op = (((1 as i32)) as u32);
        (kick_off).dma_type = (0 as u32);
        (kick_off).queue_select = (0 as u32);
        (kick_off).trigger_mode = (0 as u32);
        (kick_off).feature = (((15 as i32)) as u32);
    }
    rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
    if (rc) != 0 {
        __drm_err(((b"failed to kick off ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
}

// source line 4458
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_ltm_initv1(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut kick_off: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    let mut init_param: *mut drm_msm_ltm_init_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_ltm_init_param);
    let mut phase: sde_ltm_phase_info = core::mem::zeroed::<sde_ltm_phase_info>();
    let mut dspp_idx: [u32; 5] = { let mut __init: [u32; 5] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut idx: u32 = (0 as u32);
    let mut blk: u32 = (0 as u32);
    let mut opmode: u32 = (0 as u32);
    let mut i: u32 = (0 as u32);
    let mut num_mixers: u32 = (0 as u32);
    let mut phase_data: [u32; 3] = core::mem::zeroed::<[u32; 3]>();
    let mut rc: i32 = (0 as i32);
    rc = reg_dma_ltm_check(ctx, cfg, (((15 as i32)) as u32));
    if (rc) != 0 {
        return;
    }
    idx = (*(ctx)).idx;
    rc = reg_dmav1_get_ltm_blk(hw_cfg, idx, (((((((&raw mut (dspp_idx))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (((&raw mut (blk))) as *mut u32));
    if (rc) != 0 {
        if ((rc) != (((114 as i32)).wrapping_neg())) {
            __drm_err(((b"failed to get the blk info\n\0".as_ptr()) as *const u8));
        }
        return;
    }
    num_mixers = (*(hw_cfg)).num_of_mixers;
    if (!(!((*(hw_cfg)).payload).is_null())) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"Disable LTM init feature\n\0".as_ptr()) as *const u8));
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_ltm_initv1\0".as_ptr()) as *const u8), (4488 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (0 as i32), (3235823343 as u32));
        ltm_initv1_disable(ctx, cfg, num_mixers, (((&raw mut (dspp_idx))) as *mut u32));
        return;
    }
    if (((((*(hw_cfg)).len) as u64)) != ((16u64))) {
        __drm_err(((b"invalid size of payload len %d exp %zd\n\0".as_ptr()) as *const u8), (*(hw_cfg)).len, (16u64));
        return;
    }
    init_param = (((*(hw_cfg)).payload) as *mut drm_msm_ltm_init_param);
    memset((((((&raw mut (phase))) as *mut sde_ltm_phase_info)) as *mut core::ffi::c_void), (0 as i32), (36u64));
    sde_ltm_get_phase_info(hw_cfg, (((&raw mut (phase))) as *mut sde_ltm_phase_info));
    if (phase).portrait_en {
        { let __old = opmode; let __nv = (__old | ((((4 as u64)) as u32))); opmode = __nv; __nv };
    } else {
        { let __old = opmode; let __nv = (__old & ((((!((4 as u64)))) as u32))); opmode = __nv; __nv };
    }
    (*((((&raw mut (phase_data))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (phase).init_v;
    (*((((&raw mut (phase_data))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (phase).inc_h;
    (*((((&raw mut (phase_data))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (phase).inc_v;
    dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        return;
    }
    (((*(dma_ops)).reset_reg_dma_buf).unwrap_unchecked())((*((((((((((((&raw mut (ltm_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((15 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset((idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)));
    {
        memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
        (dma_write_cfg).blk = blk;
        (dma_write_cfg).feature = (((15 as i32)) as u32);
        (dma_write_cfg).dma_buf = (*((((((((((((&raw mut (ltm_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((15 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset((idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
    }
    {
        (dma_write_cfg).ops = (0 as u32);
        (dma_write_cfg).blk_offset = (0 as u32);
        (dma_write_cfg).data_size = (0 as u32);
        (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    {
        (dma_write_cfg).ops = (((2 as i32)) as u32);
        (dma_write_cfg).blk_offset = (((12 as i32)) as u32);
        (dma_write_cfg).data_size = (((12 as u64)) as u32);
        (dma_write_cfg).data = (((&raw mut (phase_data))) as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"write phase data failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_mixers))) { break '__kf_loop_1; }
            (dma_write_cfg).blk = (*((((&raw mut (ltm_mapping))) as *mut u32)).wrapping_offset(((*((((&raw mut (dspp_idx))) as *mut u32)).wrapping_offset((i) as isize))) as isize));
            {
                (dma_write_cfg).ops = (0 as u32);
                (dma_write_cfg).blk_offset = (0 as u32);
                (dma_write_cfg).data_size = (0 as u32);
                (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
                (dma_write_cfg).inc = (0 as u32);
                (dma_write_cfg).wrap_size = (0 as u32);
                (dma_write_cfg).mask = (0 as u32);
            }
            rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
            if (rc) != 0 {
                __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
                return;
            }
            {
                (dma_write_cfg).ops = (((1 as i32)) as u32);
                (dma_write_cfg).blk_offset = (((8 as i32)) as u32);
                (dma_write_cfg).data_size = (((4u64)) as u32);
                (dma_write_cfg).data = (((((((&raw mut (phase).init_h)) as *mut u32)).wrapping_offset(((*((((&raw mut (dspp_idx))) as *mut u32)).wrapping_offset((i) as isize))) as isize))) as *mut u32);
                (dma_write_cfg).inc = (0 as u32);
                (dma_write_cfg).wrap_size = (0 as u32);
                (dma_write_cfg).mask = (0 as u32);
            }
            rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
            if (rc) != 0 {
                __drm_err(((b"opmode write failed ret %d\n\0".as_ptr()) as *const u8), rc);
                return;
            }
            if ((*(init_param)).init_param_01) != 0 {
                { let __lp = ((((((((((&raw mut (ltm_vlut_ops_mask))) as *mut [u32; 2])).wrapping_offset(((*((((&raw mut (dspp_idx))) as *mut u32)).wrapping_offset((i) as isize))) as isize))) as *mut u32)).wrapping_offset(((*(ctx)).dpu_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((2 as u32))); *__lp = __nv; __nv };
                { let __old = opmode; let __nv = (__old | ((((((*(init_param)).init_param_02) & ((((7 as i32)) as u32)))) << (((12 as i32)) as u32)))); opmode = __nv; __nv };
            } else {
                { let __lp = ((((((((((&raw mut (ltm_vlut_ops_mask))) as *mut [u32; 2])).wrapping_offset(((*((((&raw mut (dspp_idx))) as *mut u32)).wrapping_offset((i) as isize))) as isize))) as *mut u32)).wrapping_offset(((*(ctx)).dpu_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2 as u32))))); *__lp = __nv; __nv };
            }
            if ((*(init_param)).init_param_03) != 0 {
                { let __lp = ((((((((((&raw mut (ltm_vlut_ops_mask))) as *mut [u32; 2])).wrapping_offset(((*((((&raw mut (dspp_idx))) as *mut u32)).wrapping_offset((i) as isize))) as isize))) as *mut u32)).wrapping_offset(((*(ctx)).dpu_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((1 as u32))); *__lp = __nv; __nv };
                { let __old = opmode; let __nv = (__old | ((((((*(init_param)).init_param_04) & ((((3 as i32)) as u32)))) << (((8 as i32)) as u32)))); opmode = __nv; __nv };
            } else {
                { let __lp = ((((((((((&raw mut (ltm_vlut_ops_mask))) as *mut [u32; 2])).wrapping_offset(((*((((&raw mut (dspp_idx))) as *mut u32)).wrapping_offset((i) as isize))) as isize))) as *mut u32)).wrapping_offset(((*(ctx)).dpu_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((1 as u32))))); *__lp = __nv; __nv };
            }
            { let __lp = ((((((((((&raw mut (ltm_vlut_ops_mask))) as *mut [u32; 2])).wrapping_offset(((*((((&raw mut (dspp_idx))) as *mut u32)).wrapping_offset((i) as isize))) as isize))) as *mut u32)).wrapping_offset(((*(ctx)).dpu_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((16 as u32))); *__lp = __nv; __nv };
            {
                (dma_write_cfg).ops = (((5 as i32)) as u32);
                (dma_write_cfg).blk_offset = (((4 as i32)) as u32);
                (dma_write_cfg).data_size = (((4u64)) as u32);
                (dma_write_cfg).data = (((&raw mut (opmode))) as *mut u32);
                (dma_write_cfg).inc = (0 as u32);
                (dma_write_cfg).wrap_size = (0 as u32);
                (dma_write_cfg).mask = (((17825875 as i32)) as u32);
            }
            rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
            if (rc) != 0 {
                __drm_err(((b"opmode write failed ret %d\n\0".as_ptr()) as *const u8), rc);
                return;
            }
        }
    }
    {
        memset((((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
        (kick_off).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
        (kick_off).dma_buf = (*((((((((((((&raw mut (ltm_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((15 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset((idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
        (kick_off).op = (((1 as i32)) as u32);
        (kick_off).dma_type = (0 as u32);
        (kick_off).queue_select = (0 as u32);
        (kick_off).trigger_mode = (0 as u32);
        (kick_off).feature = (((15 as i32)) as u32);
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_ltm_initv1\0".as_ptr()) as *const u8), (4586 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (1 as i32), (3235823343 as u32));
    rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
    if (rc) != 0 {
        __drm_err(((b"failed to kick off ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
}

// source line 4594
unsafe extern "C" fn ltm_roiv1_disable(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void, mut num_mixers: u32, mut dspp_idx: *mut u32) {
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut kick_off: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = (0 as i32);
    let mut idx: u32 = (0 as u32);
    let mut opmode: u32 = (0 as u32);
    idx = (*(ctx)).idx;
    if ((idx) >= ((((5 as i32)) as u32))) {
        __drm_err(((b"invalid ltm idx %d\n\0".as_ptr()) as *const u8), (*(ctx)).idx);
        return;
    }
    dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        return;
    }
    (((*(dma_ops)).reset_reg_dma_buf).unwrap_unchecked())((*((((((((((((&raw mut (ltm_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((16 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset((idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)));
    {
        memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
        (dma_write_cfg).blk = (*((((&raw mut (ltm_mapping))) as *mut u32)).wrapping_offset((idx) as isize));
        (dma_write_cfg).feature = (((16 as i32)) as u32);
        (dma_write_cfg).dma_buf = (*((((((((((((&raw mut (ltm_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((16 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset((idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_mixers))) { break '__kf_loop_1; }
            (dma_write_cfg).blk = (*((((&raw mut (ltm_mapping))) as *mut u32)).wrapping_offset(((*(dspp_idx).wrapping_offset((i) as isize))) as isize));
            {
                (dma_write_cfg).ops = (0 as u32);
                (dma_write_cfg).blk_offset = (0 as u32);
                (dma_write_cfg).data_size = (0 as u32);
                (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
                (dma_write_cfg).inc = (0 as u32);
                (dma_write_cfg).wrap_size = (0 as u32);
                (dma_write_cfg).mask = (0 as u32);
            }
            rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
            if (rc) != 0 {
                __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
                return;
            }
            { let __lp = ((((((((((&raw mut (ltm_vlut_ops_mask))) as *mut [u32; 2])).wrapping_offset(((*(dspp_idx).wrapping_offset((i) as isize))) as isize))) as *mut u32)).wrapping_offset(((*(ctx)).dpu_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((4 as u32))))); *__lp = __nv; __nv };
            {
                (dma_write_cfg).ops = (((5 as i32)) as u32);
                (dma_write_cfg).blk_offset = (((4 as i32)) as u32);
                (dma_write_cfg).data_size = (((4u64)) as u32);
                (dma_write_cfg).data = (((&raw mut (opmode))) as *mut u32);
                (dma_write_cfg).inc = (0 as u32);
                (dma_write_cfg).wrap_size = (0 as u32);
                (dma_write_cfg).mask = (4278190079 as u32);
            }
            rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
            if (rc) != 0 {
                __drm_err(((b"opmode write failed ret %d\n\0".as_ptr()) as *const u8), rc);
                return;
            }
        }
    }
    {
        memset((((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
        (kick_off).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
        (kick_off).dma_buf = (*((((((((((((&raw mut (ltm_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((16 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset((idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
        (kick_off).op = (((1 as i32)) as u32);
        (kick_off).dma_type = (0 as u32);
        (kick_off).queue_select = (0 as u32);
        (kick_off).trigger_mode = (0 as u32);
        (kick_off).feature = (((16 as i32)) as u32);
    }
    rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
    if (rc) != 0 {
        __drm_err(((b"failed to kick off ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
}

// source line 4651
unsafe extern "C" fn reg_dmav1_setup_ltm_roi_v1_common(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void, mut roi_data: *mut u32, mut reg_count: u32) {
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut kick_off: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    let mut dspp_idx: [u32; 5] = { let mut __init: [u32; 5] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut idx: u32 = (0 as u32);
    let mut blk: u32 = (0 as u32);
    let mut i: u32 = (0 as u32);
    let mut num_mixers: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    idx = (*(ctx)).idx;
    rc = reg_dmav1_get_ltm_blk(hw_cfg, idx, (((((((&raw mut (dspp_idx))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (((&raw mut (blk))) as *mut u32));
    if (rc) != 0 {
        if ((rc) != (((114 as i32)).wrapping_neg())) {
            __drm_err(((b"failed to get the blk info\n\0".as_ptr()) as *const u8));
        }
        return;
    }
    num_mixers = (*(hw_cfg)).num_of_mixers;
    dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        return;
    }
    (((*(dma_ops)).reset_reg_dma_buf).unwrap_unchecked())((*((((((((((((&raw mut (ltm_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((16 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset((idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)));
    {
        memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
        (dma_write_cfg).blk = blk;
        (dma_write_cfg).feature = (((16 as i32)) as u32);
        (dma_write_cfg).dma_buf = (*((((((((((((&raw mut (ltm_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((16 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset((idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
    }
    {
        (dma_write_cfg).ops = (0 as u32);
        (dma_write_cfg).blk_offset = (0 as u32);
        (dma_write_cfg).data_size = (0 as u32);
        (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    {
        (dma_write_cfg).ops = (((2 as i32)) as u32);
        (dma_write_cfg).blk_offset = (((176 as i32)) as u32);
        (dma_write_cfg).data_size = (((((4u64)).wrapping_mul(((reg_count) as u64)))) as u32);
        (dma_write_cfg).data = roi_data;
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"write roi data failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_mixers))) { break '__kf_loop_1; }
            { let __lp = ((((((((((&raw mut (ltm_vlut_ops_mask))) as *mut [u32; 2])).wrapping_offset(((*((((&raw mut (dspp_idx))) as *mut u32)).wrapping_offset((i) as isize))) as isize))) as *mut u32)).wrapping_offset(((*(ctx)).dpu_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((4 as u32))); *__lp = __nv; __nv };
        }
    }
    {
        memset((((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
        (kick_off).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
        (kick_off).dma_buf = (*((((((((((((&raw mut (ltm_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((16 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset((idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
        (kick_off).op = (((1 as i32)) as u32);
        (kick_off).dma_type = (0 as u32);
        (kick_off).queue_select = (0 as u32);
        (kick_off).trigger_mode = (0 as u32);
        (kick_off).feature = (((16 as i32)) as u32);
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_ltm_roi_v1_common\0".as_ptr()) as *const u8), (4703 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (1 as i32), (3235823343 as u32));
    rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
    if (rc) != 0 {
        __drm_err(((b"failed to kick off ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
}

// source line 4711
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_ltm_roiv1(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut cfg_param: *mut drm_msm_ltm_cfg_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_ltm_cfg_param);
    let mut dspp_idx: [u32; 5] = { let mut __init: [u32; 5] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut idx: u32 = (0 as u32);
    let mut blk: u32 = (0 as u32);
    let mut reg_count: u32 = (0 as u32);
    let mut roi_data: [u32; 3] = core::mem::zeroed::<[u32; 3]>();
    let mut rc: i32 = (0 as i32);
    rc = reg_dma_ltm_check(ctx, cfg, (((16 as i32)) as u32));
    if (rc) != 0 {
        return;
    }
    idx = (*(ctx)).idx;
    rc = reg_dmav1_get_ltm_blk(hw_cfg, idx, (((((((&raw mut (dspp_idx))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (((&raw mut (blk))) as *mut u32));
    if (rc) != 0 {
        if ((rc) != (((114 as i32)).wrapping_neg())) {
            __drm_err(((b"failed to get the blk info\n\0".as_ptr()) as *const u8));
        }
        return;
    }
    if (!(!((*(hw_cfg)).payload).is_null())) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"Disable LTM roi feature\n\0".as_ptr()) as *const u8));
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_ltm_roiv1\0".as_ptr()) as *const u8), (4736 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (0 as i32), (3235823343 as u32));
        ltm_roiv1_disable(ctx, cfg, (*(hw_cfg)).num_of_mixers, (((&raw mut (dspp_idx))) as *mut u32));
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
    reg_count = (((3 as i32)) as u32);
    (*((((&raw mut (roi_data))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((*(cfg_param)).cfg_param_02) & ((((65535 as i32)) as u32)))) << (((16 as i32)) as u32))) | ((((*(cfg_param)).cfg_param_01) & ((((65535 as i32)) as u32)))));
    (*((((&raw mut (roi_data))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((((((*(cfg_param)).cfg_param_04) & ((((65535 as i32)) as u32)))) << (((16 as i32)) as u32))) | ((((*(cfg_param)).cfg_param_03) & ((((65535 as i32)) as u32)))));
    (*((((&raw mut (roi_data))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (((((((*(cfg_param)).cfg_param_05) & ((((511 as i32)) as u32)))) << (((16 as i32)) as u32))) | ((((*(cfg_param)).cfg_param_06) & ((((511 as i32)) as u32)))));
    reg_dmav1_setup_ltm_roi_v1_common(ctx, cfg, (((&raw mut (roi_data))) as *mut u32), reg_count);
}

// source line 4779
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_ltm_roiv1_3(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut cfg_param: *mut drm_msm_ltm_cfg_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_ltm_cfg_param);
    let mut dspp_idx: [u32; 5] = { let mut __init: [u32; 5] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut idx: u32 = (0 as u32);
    let mut blk: u32 = (0 as u32);
    let mut reg_count: u32 = (0 as u32);
    let mut roi_data: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut rc: i32 = (0 as i32);
    rc = reg_dma_ltm_check(ctx, cfg, (((16 as i32)) as u32));
    if (rc) != 0 {
        return;
    }
    idx = (*(ctx)).idx;
    rc = reg_dmav1_get_ltm_blk(hw_cfg, idx, (((((((&raw mut (dspp_idx))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (((&raw mut (blk))) as *mut u32));
    if (rc) != 0 {
        if ((rc) != (((114 as i32)).wrapping_neg())) {
            __drm_err(((b"failed to get the blk info\n\0".as_ptr()) as *const u8));
        }
        return;
    }
    if (!(!((*(hw_cfg)).payload).is_null())) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"Disable LTM roi feature\n\0".as_ptr()) as *const u8));
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_ltm_roiv1_3\0".as_ptr()) as *const u8), (4804 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (0 as i32), (3235823343 as u32));
        ltm_roiv1_disable(ctx, cfg, (*(hw_cfg)).num_of_mixers, (((&raw mut (dspp_idx))) as *mut u32));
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
    reg_count = (((4 as i32)) as u32);
    (*((((&raw mut (roi_data))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((*(cfg_param)).cfg_param_02) & ((((65535 as i32)) as u32)))) << (((16 as i32)) as u32))) | ((((*(cfg_param)).cfg_param_01) & ((((65535 as i32)) as u32)))));
    (*((((&raw mut (roi_data))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((((((*(cfg_param)).cfg_param_04) & ((((65535 as i32)) as u32)))) << (((16 as i32)) as u32))) | ((((*(cfg_param)).cfg_param_03) & ((((65535 as i32)) as u32)))));
    (*((((&raw mut (roi_data))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (((((((*(cfg_param)).cfg_param_05) & ((((511 as i32)) as u32)))) << (((16 as i32)) as u32))) | ((((*(cfg_param)).cfg_param_06) & ((((511 as i32)) as u32)))));
    (*((((&raw mut (roi_data))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = (((((*(cfg_param)).cfg_param_05) & ((((33488896 as i32)) as u32)))) | ((((((*(cfg_param)).cfg_param_06) >> (((16 as i32)) as u32))) & ((((511 as i32)) as u32)))));
    reg_dmav1_setup_ltm_roi_v1_common(ctx, cfg, (((&raw mut (roi_data))) as *mut u32), reg_count);
}

// source line 4849
unsafe extern "C" fn ltm_vlutv1_disable(mut ctx: *mut sde_hw_dspp, mut clear: u32) {
    let mut idx: u32 = (0 as u32);
    let mut opmode: u32 = (0 as u32);
    let mut offset: u32 = (0 as u32);
    idx = (*(ctx)).idx;
    if ((idx) >= ((((5 as i32)) as u32))) {
        __drm_err(((b"invalid ltm idx %d\n\0".as_ptr()) as *const u8), (*(ctx)).idx);
        return;
    }
    offset = ((((*((*((*(ctx)).cap)).sblk)).ltm).base).wrapping_add((((4 as i32)) as u32)));
    { let __lp = ((((((((((&raw mut (ltm_vlut_ops_mask))) as *mut [u32; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut u32)).wrapping_offset(((*(ctx)).dpu_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((8 as u32))))); *__lp = __nv; __nv };
    opmode = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), offset)) as u32);
    if (((((opmode) as u64)) & ((1 as u64)))) != 0 {
        { let __old = opmode; let __nv = (__old & ((4278160557 as u32))); opmode = __nv; __nv };
    } else {
        { let __old = opmode; let __nv = (__old & (clear)); opmode = __nv; __nv };
    }
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), offset, opmode, ((b"offset\0".as_ptr()) as *const u8));
}

// source line 4871
unsafe extern "C" fn reg_dmav1_setup_ltm_vlutv1_common(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void, mut dma_ops: *mut sde_hw_reg_dma_ops, mut dma_write_cfg: *mut sde_reg_dma_setup_ops_cfg, mut opmode: *mut u32, mut dspp_idx: *mut u32) -> i32 {
    let mut payload: *mut drm_msm_ltm_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_ltm_data);
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut idx: u32 = (0 as u32);
    let mut offset: u32 = 0 as u32;
    let mut crs: u32 = (0 as u32);
    let mut index: u32 = (0 as u32);
    let mut len: u32 = (0 as u32);
    let mut blk: u32 = (0 as u32);
    let mut i: u32 = (0 as u32);
    let mut num_mixers: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    idx = (*(ctx)).idx;
    num_mixers = (*(hw_cfg)).num_of_mixers;
    rc = reg_dmav1_get_ltm_blk(hw_cfg, idx, ((((dspp_idx).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (((&raw mut (blk))) as *mut u32));
    if (rc) != 0 {
        if ((rc) != (((114 as i32)).wrapping_neg())) {
            __drm_err(((b"failed to get the blk info\n\0".as_ptr()) as *const u8));
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((((*((((((((&raw mut (ltm_vlut_ops_mask))) as *mut [u32; 2])).wrapping_offset(((*(dspp_idx).wrapping_offset((i) as isize))) as isize))) as *mut u32)).wrapping_offset(((*(ctx)).dpu_idx) as isize))) & ((16 as u32)))) != 0)) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"vlut is set before ltm init\n\0".as_ptr()) as *const u8));
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_ltm_vlutv1_common\0".as_ptr()) as *const u8), (4895 as i32), ((-1i128) as i32), (*(ctx)).idx, (8738 as i32), (3235823343 as u32));
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(hw_cfg)).len) as u64)) != ((4224u64))) {
        __drm_err(((b"invalid size of payload len %d exp %zd\n\0".as_ptr()) as *const u8), (*(hw_cfg)).len, (4224u64));
        return ((22 as i32)).wrapping_neg();
    }
    offset = ((((*((*((*(ctx)).cap)).sblk)).ltm).base).wrapping_add((((92 as i32)) as u32)));
    crs = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), offset)) as u32);
    if (!((((((crs) as u64)) & ((8 as u64)))) != 0)) {
        __drm_err(((b"LTM VLUT buffer is not ready: crs = %d\n\0".as_ptr()) as *const u8), crs);
        return ((22 as i32)).wrapping_neg();
    }
    dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        return ((22 as i32)).wrapping_neg();
    }
    (((*(dma_ops)).reset_reg_dma_buf).unwrap_unchecked())((*((((((((((((&raw mut (ltm_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((17 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset((idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)));
    {
        memset(((((dma_write_cfg) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
        ((*(dma_write_cfg))).blk = blk;
        ((*(dma_write_cfg))).feature = (((17 as i32)) as u32);
        ((*(dma_write_cfg))).dma_buf = (*((((((((((((&raw mut (ltm_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((17 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset((idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
    }
    {
        ((*(dma_write_cfg))).ops = (0 as u32);
        ((*(dma_write_cfg))).blk_offset = (0 as u32);
        ((*(dma_write_cfg))).data_size = (0 as u32);
        ((*(dma_write_cfg))).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        ((*(dma_write_cfg))).inc = (0 as u32);
        ((*(dma_write_cfg))).wrap_size = (0 as u32);
        ((*(dma_write_cfg))).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
    if (rc) != 0 {
        __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return ((22 as i32)).wrapping_neg();
    }
    {
        ((*(dma_write_cfg))).ops = (((1 as i32)) as u32);
        ((*(dma_write_cfg))).blk_offset = (((56 as i32)) as u32);
        ((*(dma_write_cfg))).data_size = (((4u64)) as u32);
        ((*(dma_write_cfg))).data = (((&raw mut (index))) as *mut u32);
        ((*(dma_write_cfg))).inc = (0 as u32);
        ((*(dma_write_cfg))).wrap_size = (0 as u32);
        ((*(dma_write_cfg))).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
    if (rc) != 0 {
        __drm_err(((b"write VLUT index reg failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return ((22 as i32)).wrapping_neg();
    }
    payload = (((*(hw_cfg)).payload) as *mut drm_msm_ltm_data);
    len = (((4224 as u64)) as u32);
    {
        ((*(dma_write_cfg))).ops = (((3 as i32)) as u32);
        ((*(dma_write_cfg))).blk_offset = (((60 as i32)) as u32);
        ((*(dma_write_cfg))).data_size = len;
        ((*(dma_write_cfg))).data = (((((((((((&raw mut (*(payload)).data)) as *mut [u32; 33])).wrapping_offset(((0 as i32)) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
        ((*(dma_write_cfg))).inc = (0 as u32);
        ((*(dma_write_cfg))).wrap_size = (0 as u32);
        ((*(dma_write_cfg))).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
    if (rc) != 0 {
        __drm_err(((b"write VLUT data failed rc %d\n\0".as_ptr()) as *const u8), rc);
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_mixers))) { break '__kf_loop_1; }
            (*(dma_write_cfg)).blk = (*((((&raw mut (ltm_mapping))) as *mut u32)).wrapping_offset(((*(dspp_idx).wrapping_offset((i) as isize))) as isize));
            {
                ((*(dma_write_cfg))).ops = (0 as u32);
                ((*(dma_write_cfg))).blk_offset = (0 as u32);
                ((*(dma_write_cfg))).data_size = (0 as u32);
                ((*(dma_write_cfg))).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
                ((*(dma_write_cfg))).inc = (0 as u32);
                ((*(dma_write_cfg))).wrap_size = (0 as u32);
                ((*(dma_write_cfg))).mask = (0 as u32);
            }
            rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
            if (rc) != 0 {
                __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
                return ((22 as i32)).wrapping_neg();
            }
            crs = (((1 as u64)) as u32);
            {
                ((*(dma_write_cfg))).ops = (((5 as i32)) as u32);
                ((*(dma_write_cfg))).blk_offset = (((92 as i32)) as u32);
                ((*(dma_write_cfg))).data_size = (((4u64)) as u32);
                ((*(dma_write_cfg))).data = (((&raw mut (crs))) as *mut u32);
                ((*(dma_write_cfg))).inc = (0 as u32);
                ((*(dma_write_cfg))).wrap_size = (0 as u32);
                ((*(dma_write_cfg))).mask = (4294967294 as u32);
            }
            rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
            if (rc) != 0 {
                __drm_err(((b"write UPDATE_REQ failed ret %d\n\0".as_ptr()) as *const u8), rc);
                return ((22 as i32)).wrapping_neg();
            }
            (*(opmode).wrapping_offset((i) as isize)) = (((2 as u64)) as u32);
            if ((((*((((((((&raw mut (ltm_vlut_ops_mask))) as *mut [u32; 2])).wrapping_offset(((*(dspp_idx).wrapping_offset((i) as isize))) as isize))) as *mut u32)).wrapping_offset(((*(ctx)).dpu_idx) as isize))) & ((1 as u32)))) != 0 {
                { let __lp = (((opmode).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16 as u64)) as u32))); *__lp = __nv; __nv };
            }
            if ((((*((((((((&raw mut (ltm_vlut_ops_mask))) as *mut [u32; 2])).wrapping_offset(((*(dspp_idx).wrapping_offset((i) as isize))) as isize))) as *mut u32)).wrapping_offset(((*(ctx)).dpu_idx) as isize))) & ((2 as u32)))) != 0 {
                { let __lp = (((opmode).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((64 as u64)) as u32))); *__lp = __nv; __nv };
            }
            if ((((*((((((((&raw mut (ltm_vlut_ops_mask))) as *mut [u32; 2])).wrapping_offset(((*(dspp_idx).wrapping_offset((i) as isize))) as isize))) as *mut u32)).wrapping_offset(((*(ctx)).dpu_idx) as isize))) & ((4 as u32)))) != 0 {
                { let __lp = (((opmode).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16777216 as u64)) as u32))); *__lp = __nv; __nv };
            }
            { let __lp = ((((((((((&raw mut (ltm_vlut_ops_mask))) as *mut [u32; 2])).wrapping_offset(((*(dspp_idx).wrapping_offset((i) as isize))) as isize))) as *mut u32)).wrapping_offset(((*(ctx)).dpu_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((8 as u32))); *__lp = __nv; __nv };
        }
    }
    return (0 as i32);
}

// source line 4979
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_ltm_vlutv1(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut phase: sde_ltm_phase_info = core::mem::zeroed::<sde_ltm_phase_info>();
    let mut kick_off: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    let mut opmode: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut i: u32 = 0 as u32;
    let mut num_mixers: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut hw_cfg: *mut sde_hw_cp_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_cp_cfg);
    let mut dspp_idx: [u32; 5] = core::mem::zeroed::<[u32; 5]>();
    let mut idx: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_vlut_exit: {
        i = (0 as u32);
        num_mixers = (0 as u32);
        rc = (0 as i32);
        hw_cfg = ((cfg) as *mut sde_hw_cp_cfg);
        dspp_idx = { let mut __init: [u32; 5] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
        idx = (0 as u32);
        rc = reg_dma_ltm_check(ctx, cfg, (((17 as i32)) as u32));
        if (rc) != 0 {
            return;
        }
        if (!(!((*(hw_cfg)).payload).is_null())) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"Disable LTM vlut feature\n\0".as_ptr()) as *const u8));
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_ltm_vlutv1\0".as_ptr()) as *const u8), (4999 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (0 as i32), (3235823343 as u32));
            ltm_vlutv1_disable(ctx, (((196608 as u64)) as u32));
            return;
        }
        idx = (*(ctx)).idx;
        num_mixers = (*(hw_cfg)).num_of_mixers;
        opmode = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(((((num_mixers) as u64)).wrapping_mul((4u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(((((num_mixers) as u64)).wrapping_mul((4u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut u32);
        dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
        rc = reg_dmav1_setup_ltm_vlutv1_common(ctx, cfg, dma_ops, (((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg), opmode, (((&raw mut (dspp_idx))) as *mut u32));
        if (rc) != 0 {
            break '__lbl_vlut_exit;
        }
        sde_ltm_get_phase_info(hw_cfg, (((&raw mut (phase))) as *mut sde_ltm_phase_info));
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_mixers))) { break '__kf_loop_1; }
                (dma_write_cfg).blk = (*((((&raw mut (ltm_mapping))) as *mut u32)).wrapping_offset(((*((((&raw mut (dspp_idx))) as *mut u32)).wrapping_offset((i) as isize))) as isize));
                {
                    (dma_write_cfg).ops = (0 as u32);
                    (dma_write_cfg).blk_offset = (0 as u32);
                    (dma_write_cfg).data_size = (0 as u32);
                    (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
                    (dma_write_cfg).inc = (0 as u32);
                    (dma_write_cfg).wrap_size = (0 as u32);
                    (dma_write_cfg).mask = (0 as u32);
                }
                rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
                if (rc) != 0 {
                    __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
                    break '__lbl_vlut_exit;
                }
                if (phase).merge_en {
                    { let __lp = (((opmode).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((65536 as u64)) as u32))); *__lp = __nv; __nv };
                } else {
                    { let __lp = (((opmode).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((196608 as u64)))) as u32))); *__lp = __nv; __nv };
                }
                {
                    (dma_write_cfg).ops = (((5 as i32)) as u32);
                    (dma_write_cfg).blk_offset = (((4 as i32)) as u32);
                    (dma_write_cfg).data_size = (((4u64)) as u32);
                    (dma_write_cfg).data = ((((opmode).wrapping_offset((i) as isize))) as *mut u32);
                    (dma_write_cfg).inc = (0 as u32);
                    (dma_write_cfg).wrap_size = (0 as u32);
                    (dma_write_cfg).mask = (4277993389 as u32);
                }
                rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
                if (rc) != 0 {
                    __drm_err(((b"write opmode failed ret %d\n\0".as_ptr()) as *const u8), rc);
                    break '__lbl_vlut_exit;
                }
            }
        }
        {
            memset((((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
            (kick_off).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
            (kick_off).dma_buf = (*((((((((((((&raw mut (ltm_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((17 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset((idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
            (kick_off).op = (((1 as i32)) as u32);
            (kick_off).dma_type = (0 as u32);
            (kick_off).queue_select = (0 as u32);
            (kick_off).trigger_mode = (0 as u32);
            (kick_off).feature = (((17 as i32)) as u32);
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_ltm_vlutv1\0".as_ptr()) as *const u8), (5043 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (1 as i32), (3235823343 as u32));
        rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
        if (rc) != 0 {
            __drm_err(((b"failed to kick off ret %d\n\0".as_ptr()) as *const u8), rc);
        }
    } // label: vlut_exit
    kvfree(((opmode) as *const core::ffi::c_void));
}

// source line 5051
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_ltm_vlutv1_2(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut phase: sde_ltm_phase_info = core::mem::zeroed::<sde_ltm_phase_info>();
    let mut kick_off: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    let mut merge_mode: u32 = 0 as u32;
    let mut opmode: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut i: u32 = 0 as u32;
    let mut num_mixers: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut hw_cfg: *mut sde_hw_cp_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_cp_cfg);
    let mut dspp_idx: [u32; 5] = core::mem::zeroed::<[u32; 5]>();
    let mut idx: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_vlut_exit: {
        merge_mode = (0 as u32);
        i = (0 as u32);
        num_mixers = (0 as u32);
        rc = (0 as i32);
        hw_cfg = ((cfg) as *mut sde_hw_cp_cfg);
        dspp_idx = { let mut __init: [u32; 5] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
        idx = (0 as u32);
        rc = reg_dma_ltm_check(ctx, cfg, (((17 as i32)) as u32));
        if (rc) != 0 {
            return;
        }
        if (!(!((*(hw_cfg)).payload).is_null())) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"Disable LTM vlut feature\n\0".as_ptr()) as *const u8));
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_ltm_vlutv1_2\0".as_ptr()) as *const u8), (5072 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (0 as i32), (3235823343 as u32));
            ltm_vlutv1_disable(ctx, (0 as u32));
            return;
        }
        idx = (*(ctx)).idx;
        num_mixers = (*(hw_cfg)).num_of_mixers;
        opmode = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(((((num_mixers) as u64)).wrapping_mul((4u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(((((num_mixers) as u64)).wrapping_mul((4u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut u32);
        dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
        rc = reg_dmav1_setup_ltm_vlutv1_common(ctx, cfg, dma_ops, (((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg), opmode, (((&raw mut (dspp_idx))) as *mut u32));
        if (rc) != 0 {
            break '__lbl_vlut_exit;
        }
        sde_ltm_get_phase_info(hw_cfg, (((&raw mut (phase))) as *mut sde_ltm_phase_info));
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_mixers))) { break '__kf_loop_1; }
                (dma_write_cfg).blk = (*((((&raw mut (ltm_mapping))) as *mut u32)).wrapping_offset(((*((((&raw mut (dspp_idx))) as *mut u32)).wrapping_offset((i) as isize))) as isize));
                {
                    (dma_write_cfg).ops = (0 as u32);
                    (dma_write_cfg).blk_offset = (0 as u32);
                    (dma_write_cfg).data_size = (0 as u32);
                    (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
                    (dma_write_cfg).inc = (0 as u32);
                    (dma_write_cfg).wrap_size = (0 as u32);
                    (dma_write_cfg).mask = (0 as u32);
                }
                rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
                if (rc) != 0 {
                    __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
                    break '__lbl_vlut_exit;
                }
                if (phase).merge_en {
                    merge_mode = (((1 as u64)) as u32);
                } else {
                    merge_mode = (0 as u32);
                }
                {
                    (dma_write_cfg).ops = (((5 as i32)) as u32);
                    (dma_write_cfg).blk_offset = (((24 as i32)) as u32);
                    (dma_write_cfg).data_size = (((4u64)) as u32);
                    (dma_write_cfg).data = (((&raw mut (merge_mode))) as *mut u32);
                    (dma_write_cfg).inc = (0 as u32);
                    (dma_write_cfg).wrap_size = (0 as u32);
                    (dma_write_cfg).mask = (4294967292 as u32);
                }
                rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
                if (rc) != 0 {
                    __drm_err(((b"write merge_ctrl failed ret %d\n\0".as_ptr()) as *const u8), rc);
                    break '__lbl_vlut_exit;
                }
                {
                    (dma_write_cfg).ops = (((5 as i32)) as u32);
                    (dma_write_cfg).blk_offset = (((4 as i32)) as u32);
                    (dma_write_cfg).data_size = (((4u64)) as u32);
                    (dma_write_cfg).data = ((((opmode).wrapping_offset((i) as isize))) as *mut u32);
                    (dma_write_cfg).inc = (0 as u32);
                    (dma_write_cfg).wrap_size = (0 as u32);
                    (dma_write_cfg).mask = (4277993389 as u32);
                }
                rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
                if (rc) != 0 {
                    __drm_err(((b"write opmode failed ret %d\n\0".as_ptr()) as *const u8), rc);
                    break '__lbl_vlut_exit;
                }
            }
        }
        {
            memset((((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
            (kick_off).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
            (kick_off).dma_buf = (*((((((((((((&raw mut (ltm_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((17 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset((idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
            (kick_off).op = (((1 as i32)) as u32);
            (kick_off).dma_type = (0 as u32);
            (kick_off).queue_select = (0 as u32);
            (kick_off).trigger_mode = (0 as u32);
            (kick_off).feature = (((17 as i32)) as u32);
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_ltm_vlutv1_2\0".as_ptr()) as *const u8), (5124 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (1 as i32), (3235823343 as u32));
        rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
        if (rc) != 0 {
            __drm_err(((b"failed to kick off ret %d\n\0".as_ptr()) as *const u8), rc);
        }
    } // label: vlut_exit
    kvfree(((opmode) as *const core::ffi::c_void));
}

// source line 5132
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav2_init_dspp_op_v4(mut feature: i32, mut ctx: *mut sde_hw_dspp) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut is_supported: bool = ((0 as i32)) != 0;
    let mut blk: u32 = 0 as u32;
    if ((((((feature) >= ((23 as i32)))) || ((((*(ctx)).idx) >= ((((5 as i32)) as u32)))))) || ((((*(ctx)).dpu_idx) >= ((((2 as i32)) as u32))))) {
        __drm_err(((b"invalid feature %d max %d dspp idx %d max %d dpu idx %d max %d\n\0".as_ptr()) as *const u8), feature, (23 as i32), (*(ctx)).idx, (5 as i32), (*(ctx)).dpu_idx, (2 as i32));
        return ((524 as i32)).wrapping_neg();
    }
    if (((*((((&raw mut (feature_map))) as *mut u32)).wrapping_offset((feature) as isize))) >= ((((25 as i32)) as u32))) {
        __drm_err(((b"invalid feature map %d for feature %d\n\0".as_ptr()) as *const u8), (*((((&raw mut (feature_map))) as *mut u32)).wrapping_offset((feature) as isize)), feature);
        return ((524 as i32)).wrapping_neg();
    }
    dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        return ((524 as i32)).wrapping_neg();
    }
    blk = (*((((&raw mut (dspp_mapping))) as *mut u32)).wrapping_offset(((*(ctx)).idx) as isize));
    rc = (((*(dma_ops)).check_support).unwrap_unchecked())((*((((&raw mut (feature_map))) as *mut u32)).wrapping_offset((feature) as isize)), blk, (((&raw mut (is_supported))) as *mut bool));
    if (!((rc) != 0)) {
        rc = (if (((is_supported) as i32)) != 0 { (0 as i32) } else { ((524 as i32)).wrapping_neg() });
    }
    if is_supported {
        _reg_dma_init_dspp_feature_buf(feature, ctx);
    }
    return rc;
}

// source line 5170
unsafe extern "C" fn _perform_sbdma_kickoff(mut ctx: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut dma_ops: *mut sde_hw_reg_dma_ops, mut blk: u32, mut feature: u32) {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut kick_off: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    if ((((((((feature) != ((((1 as i32)) as u32)))) && (((feature) != ((((2 as i32)) as u32)))))) && (((feature) != ((((9 as i32)) as u32)))))) || ((!((((blk) & ((3840 as u32)))) != 0)))) {
        __drm_err(((b"SB DMA invalid for feature / block - %d/%d\n\0".as_ptr()) as *const u8), feature, blk);
        return;
    }
    {
        memset((((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
        (kick_off).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
        (kick_off).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset((feature) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
        (kick_off).op = (((1 as i32)) as u32);
        (kick_off).dma_type = (0 as u32);
        (kick_off).queue_select = (((1 as i32)) as u32);
        (kick_off).trigger_mode = (0 as u32);
        (kick_off).feature = feature;
    }
    (kick_off).dma_type = (((1 as i32)) as u32);
    rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
    if (!((rc) != 0)) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(hw_cfg)).num_of_mixers))) { break '__kf_loop_1; }
                if (((blk) & ((*((((&raw mut (dspp_mapping))) as *mut u32)).wrapping_offset(((*((*((((&raw mut (*(hw_cfg)).dspp)) as *mut *mut sde_hw_dspp)).wrapping_offset((i) as isize)))).idx) as isize))))) != 0 {
                    (*((*((((&raw mut (*(hw_cfg)).dspp)) as *mut *mut sde_hw_dspp)).wrapping_offset((i) as isize)))).sb_dma_in_use = ((1 as i32)) != 0;
                }
            }
        }
    } else {
        if ((rc) == (((95 as i32)).wrapping_neg())) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"Falling back to dbdma, rc = %d\n\0".as_ptr()) as *const u8), rc);
            {
                memset((((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
                (kick_off).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
                (kick_off).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset((feature) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
                (kick_off).op = (((1 as i32)) as u32);
                (kick_off).dma_type = (0 as u32);
                (kick_off).queue_select = (0 as u32);
                (kick_off).trigger_mode = (0 as u32);
                (kick_off).feature = feature;
            }
            rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
            if (rc) != 0 {
                __drm_err(((b"failed dbdma kick off ret %d\n\0".as_ptr()) as *const u8), rc);
            }
        } else {
            __drm_err(((b"failed sbdma kick off ret %d\n\0".as_ptr()) as *const u8), rc);
        }
    }
}

// source line 5210
unsafe extern "C" fn _dspp_igcv4_off(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut rc: i32 = (0 as i32);
    let mut reg: u32 = (0 as u32);
    let mut num_of_mixers: u32 = (0 as u32);
    let mut blk: u32 = (0 as u32);
    rc = reg_dmav1_get_dspp_blk(hw_cfg, (*(ctx)).idx, (((&raw mut (blk))) as *mut u32), (((&raw mut (num_of_mixers))) as *mut u32));
    if ((rc) == (((22 as i32)).wrapping_neg())) {
        __drm_err(((b"unable to determine LUTDMA DSPP blocks\n\0".as_ptr()) as *const u8));
        return;
    } else {
        if ((rc) == (((114 as i32)).wrapping_neg())) {
            return;
        }
    }
    dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        return;
    }
    (((*(dma_ops)).reset_reg_dma_buf).unwrap_unchecked())((*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((2 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)));
    {
        memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
        (dma_write_cfg).blk = blk;
        (dma_write_cfg).feature = (((2 as i32)) as u32);
        (dma_write_cfg).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((2 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
    }
    {
        (dma_write_cfg).ops = (0 as u32);
        (dma_write_cfg).blk_offset = (0 as u32);
        (dma_write_cfg).data_size = (0 as u32);
        (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    reg = (0 as u32);
    {
        (dma_write_cfg).ops = (((1 as i32)) as u32);
        (dma_write_cfg).blk_offset = ((((*((*((*(ctx)).cap)).sblk)).igc).base).wrapping_add((((4 as i32)) as u32)));
        (dma_write_cfg).data_size = (((4u64)) as u32);
        (dma_write_cfg).data = (((&raw mut (reg))) as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"setting opcode failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    _perform_sbdma_kickoff(ctx, hw_cfg, dma_ops, blk, (((2 as i32)) as u32));
}

// source line 5254
unsafe extern "C" fn reg_dmav2_setup_dspp_igc_common(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void, mut len: u32, mut data: *mut u16, mut transfer_size_bytes: u32) {
    let mut lut_cfg: *mut drm_msm_igc_lut = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_igc_lut);
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut rc: i32 = (0 as i32);
    let mut reg: u32 = (0 as u32);
    let mut num_of_mixers: u32 = (0 as u32);
    let mut blk: u32 = (0 as u32);
    rc = reg_dmav1_get_dspp_blk(hw_cfg, (*(ctx)).idx, (((&raw mut (blk))) as *mut u32), (((&raw mut (num_of_mixers))) as *mut u32));
    if ((rc) == (((22 as i32)).wrapping_neg())) {
        __drm_err(((b"unable to determine LUTDMA DSPP blocks\n\0".as_ptr()) as *const u8));
        return;
    } else {
        if ((rc) == (((114 as i32)).wrapping_neg())) {
            return;
        } else {
            if ((num_of_mixers) > ((((5 as i32)) as u32))) {
                __drm_err(((b"unable to process more than %d DSPP blocks\n\0".as_ptr()) as *const u8), (5 as i32));
                return;
            }
        }
    }
    lut_cfg = (((*(hw_cfg)).payload) as *mut drm_msm_igc_lut);
    dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        return;
    }
    (((*(dma_ops)).reset_reg_dma_buf).unwrap_unchecked())((*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((2 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)));
    {
        memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
        (dma_write_cfg).blk = blk;
        (dma_write_cfg).feature = (((2 as i32)) as u32);
        (dma_write_cfg).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((2 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
    }
    {
        (dma_write_cfg).ops = (0 as u32);
        (dma_write_cfg).blk_offset = (0 as u32);
        (dma_write_cfg).data_size = (0 as u32);
        (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    {
        (dma_write_cfg).ops = (((6 as i32)) as u32);
        (dma_write_cfg).blk_offset = (0 as u32);
        (dma_write_cfg).data_size = len;
        (dma_write_cfg).data = ((data) as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    (dma_write_cfg).table_sel = (0 as u32);
    (dma_write_cfg).block_sel = (0 as u32);
    (dma_write_cfg).trans_size = (((3 as i32)) as u32);
    (dma_write_cfg).lut_size = { let __a: u32 = len; let __b: u32 = transfer_size_bytes; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"lut write failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    reg = (((256 as u64)) as u32);
    if ((((*(lut_cfg)).flags) & ((((1 as i32)) as u64)))) != 0 {
        { let __old = reg; let __nv = (__old | ((((16 as u64)) as u32))); reg = __nv; __nv };
        { let __old = reg; let __nv = (__old | ((((((((*(lut_cfg)).strength) as u64)) & ((15 as u64)))) as u32))); reg = __nv; __nv };
    }
    if ((((*(lut_cfg)).flags) & ((((2 as i32)) as u64)))) != 0 {
        { let __old = reg; let __nv = (__old | ((((65536 as u64)) as u32))); reg = __nv; __nv };
    }
    {
        (dma_write_cfg).ops = (((1 as i32)) as u32);
        (dma_write_cfg).blk_offset = ((((*((*((*(ctx)).cap)).sblk)).igc).base).wrapping_add((((4 as i32)) as u32)));
        (dma_write_cfg).data_size = (((4u64)) as u32);
        (dma_write_cfg).data = (((&raw mut (reg))) as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"setting opcode failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav2_setup_dspp_igc_common\0".as_ptr()) as *const u8), (5324 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (1 as i32), (3235823343 as u32));
    _perform_sbdma_kickoff(ctx, hw_cfg, dma_ops, blk, (((2 as i32)) as u32));
}

// source line 5328
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav2_setup_dspp_igcv4(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut lut_cfg: *mut drm_msm_igc_lut = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_igc_lut);
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut j: i32 = (0 as i32);
    let mut len: u32 = (0 as u32);
    let mut transfer_size_bytes: u32 = (0 as u32);
    let mut data: *mut u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
    rc = reg_dma_dspp_check(ctx, cfg, (((2 as i32)) as u32));
    if (rc) != 0 {
        return;
    }
    if (!(!((*(hw_cfg)).payload).is_null())) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"disable igc feature\n\0".as_ptr()) as *const u8));
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav2_setup_dspp_igcv4\0".as_ptr()) as *const u8), (5342 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (0 as i32), (3235823343 as u32));
        _dspp_igcv4_off(ctx, cfg);
        return;
    }
    if (((((*(hw_cfg)).len) as u64)) != ((4632u64))) {
        __drm_err(((b"invalid size of payload len %d exp %zd\n\0".as_ptr()) as *const u8), (*(hw_cfg)).len, (4632u64));
        return;
    }
    lut_cfg = (((*(hw_cfg)).payload) as *mut drm_msm_igc_lut);
    len = (((1542 as u64)) as u32);
    transfer_size_bytes = (((12 as u64)) as u32);
    if ({ let __a: u32 = len; let __b: u32 = transfer_size_bytes; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0 {
        len = ((len).wrapping_add(((transfer_size_bytes).wrapping_sub({ let __a: u32 = len; let __b: u32 = transfer_size_bytes; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }))));
    }
    data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(((len) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(((len) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut u16);
    if (!(!(data).is_null())) {
        return;
    }
    {
        { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: i32 = (0 as i32); j = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((256 as i32)))) { break '__kf_loop_1; }
            (*(data).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (((((*((((&raw mut (*(lut_cfg)).c2)) as *mut u32)).wrapping_offset((i) as isize))) << (((4 as i32)) as u32))) as u16);
            (*(data).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (((((*((((&raw mut (*(lut_cfg)).c0)) as *mut u32)).wrapping_offset((i) as isize))) << (((4 as i32)) as u32))) as u16);
            (*(data).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (((((*((((&raw mut (*(lut_cfg)).c1)) as *mut u32)).wrapping_offset((i) as isize))) << (((4 as i32)) as u32))) as u16);
        }
    }
    (*(data).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (((if ((*(lut_cfg)).c2_last) != 0 { (((((((*(lut_cfg)).c2_last) << (((4 as i32)) as u32))) as u16)) as i32) } else { (65520 as i32) })) as u16);
    (*(data).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (((if ((*(lut_cfg)).c0_last) != 0 { (((((((*(lut_cfg)).c0_last) << (((4 as i32)) as u32))) as u16)) as i32) } else { (65520 as i32) })) as u16);
    (*(data).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (((if ((*(lut_cfg)).c1_last) != 0 { (((((((*(lut_cfg)).c1_last) << (((4 as i32)) as u32))) as u16)) as i32) } else { (65520 as i32) })) as u16);
    reg_dmav2_setup_dspp_igc_common(ctx, cfg, len, data, transfer_size_bytes);
    kvfree(((data) as *const core::ffi::c_void));
}

// source line 5380
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav2_setup_dspp_igcv5(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut lut_cfg: *mut drm_msm_igc_lut = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_igc_lut);
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut j: i32 = (0 as i32);
    let mut len: u32 = (0 as u32);
    let mut transfer_size_bytes: u32 = (0 as u32);
    let mut data: *mut u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
    let mut use_high_prec: bool = ((0 as i32)) != 0;
    rc = reg_dma_dspp_check(ctx, cfg, (((2 as i32)) as u32));
    if (rc) != 0 {
        return;
    }
    if (!(!((*(hw_cfg)).payload).is_null())) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"disable igc feature\n\0".as_ptr()) as *const u8));
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav2_setup_dspp_igcv5\0".as_ptr()) as *const u8), (5395 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (0 as i32), (3235823343 as u32));
        _dspp_igcv4_off(ctx, cfg);
        return;
    }
    if (((((*(hw_cfg)).len) as u64)) != ((4632u64))) {
        __drm_err(((b"invalid size of payload len %d exp %zd\n\0".as_ptr()) as *const u8), (*(hw_cfg)).len, (4632u64));
        return;
    }
    lut_cfg = (((*(hw_cfg)).payload) as *mut drm_msm_igc_lut);
    use_high_prec = ((((*(lut_cfg)).flags) & ((((2 as i32)) as u64)))) != 0;
    if use_high_prec {
        len = (((2310 as u64)) as u32);
    } else {
        len = (((1542 as u64)) as u32);
    }
    transfer_size_bytes = (((12 as u64)) as u32);
    if ({ let __a: u32 = len; let __b: u32 = transfer_size_bytes; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0 {
        len = ((len).wrapping_add(((transfer_size_bytes).wrapping_sub({ let __a: u32 = len; let __b: u32 = transfer_size_bytes; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }))));
    }
    data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(((len) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(((len) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut u16);
    if (!(!(data).is_null())) {
        return;
    }
    {
        { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: i32 = (0 as i32); j = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((256 as i32)))) { break '__kf_loop_1; }
            (*(data).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (((*((((&raw mut (*(lut_cfg)).c2)) as *mut u32)).wrapping_offset((i) as isize))) as u16);
            (*(data).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (((*((((&raw mut (*(lut_cfg)).c0)) as *mut u32)).wrapping_offset((i) as isize))) as u16);
            (*(data).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (((*((((&raw mut (*(lut_cfg)).c1)) as *mut u32)).wrapping_offset((i) as isize))) as u16);
        }
    }
    (*(data).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (((if ((*(lut_cfg)).c2_last) != 0 { (((((*(lut_cfg)).c2_last) as u16)) as u64) } else { (65535 as u64) })) as u16);
    (*(data).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (((if ((*(lut_cfg)).c0_last) != 0 { (((((*(lut_cfg)).c0_last) as u16)) as u64) } else { (65535 as u64) })) as u16);
    (*(data).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (((if ((*(lut_cfg)).c1_last) != 0 { (((((*(lut_cfg)).c1_last) as u16)) as u64) } else { (65535 as u64) })) as u16);
    if use_high_prec {
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((128 as i32)))) { break '__kf_loop_2; }
                (*(data).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (((*((((&raw mut (*(lut_cfg)).c2_extended)) as *mut u32)).wrapping_offset((i) as isize))) as u16);
                (*(data).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (((*((((&raw mut (*(lut_cfg)).c0_extended)) as *mut u32)).wrapping_offset((i) as isize))) as u16);
                (*(data).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (((*((((&raw mut (*(lut_cfg)).c1_extended)) as *mut u32)).wrapping_offset((i) as isize))) as u16);
            }
        }
    }
    reg_dmav2_setup_dspp_igc_common(ctx, cfg, len, data, transfer_size_bytes);
    kvfree(((data) as *const core::ffi::c_void));
}

// source line 5447
unsafe extern "C" fn dspp_3d_gamutv43_off(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut rc: i32 = 0 as i32;
    let mut op_mode: u32 = (0 as u32);
    let mut num_of_mixers: u32 = 0 as u32;
    let mut blk: u32 = (0 as u32);
    rc = reg_dmav1_get_dspp_blk(hw_cfg, (*(ctx)).idx, (((&raw mut (blk))) as *mut u32), (((&raw mut (num_of_mixers))) as *mut u32));
    if ((rc) == (((22 as i32)).wrapping_neg())) {
        __drm_err(((b"unable to determine LUTDMA DSPP blocks\n\0".as_ptr()) as *const u8));
        return;
    } else {
        if ((rc) == (((114 as i32)).wrapping_neg())) {
            return;
        }
    }
    dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        return;
    }
    (((*(dma_ops)).reset_reg_dma_buf).unwrap_unchecked())((*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((1 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)));
    {
        memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
        (dma_write_cfg).blk = blk;
        (dma_write_cfg).feature = (((1 as i32)) as u32);
        (dma_write_cfg).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((1 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
    }
    {
        (dma_write_cfg).ops = (0 as u32);
        (dma_write_cfg).blk_offset = (0 as u32);
        (dma_write_cfg).data_size = (0 as u32);
        (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    {
        (dma_write_cfg).ops = (((1 as i32)) as u32);
        (dma_write_cfg).blk_offset = ((*((*((*(ctx)).cap)).sblk)).gamut).base;
        (dma_write_cfg).data_size = (((4u64)) as u32);
        (dma_write_cfg).data = (((&raw mut (op_mode))) as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"opmode modify single reg failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    _perform_sbdma_kickoff(ctx, hw_cfg, dma_ops, blk, (((1 as i32)) as u32));
}

// source line 5492
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav2_setup_dspp_3d_gamutv43(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut hw_cfg: *mut sde_hw_cp_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_cp_cfg);
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut payload: *mut drm_msm_3d_gamut = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_3d_gamut);
    let mut rc: i32 = 0 as i32;
    let mut num_of_mixers: u32 = 0 as u32;
    let mut blk: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut k: u32 = 0 as u32;
    let mut len: u32 = 0 as u32;
    let mut tmp: u32 = 0 as u32;
    let mut op_mode: u32 = 0 as u32;
    let mut scale_offset: u32 = 0 as u32;
    let mut scale_tbl_offset: u32 = 0 as u32;
    let mut transfer_size_bytes: u32 = 0 as u32;
    let mut data: *mut u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
    let mut scale_off: [[u32; 16]; 3] = core::mem::zeroed::<[[u32; 16]; 3]>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit: {
        hw_cfg = ((cfg) as *mut sde_hw_cp_cfg);
        blk = (0 as u32);
        k = (0 as u32);
        rc = reg_dma_dspp_check(ctx, cfg, (((1 as i32)) as u32));
        if (rc) != 0 {
            return;
        }
        if (!(!((*(hw_cfg)).payload).is_null())) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"disable gamut feature\n\0".as_ptr()) as *const u8));
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav2_setup_dspp_3d_gamutv43\0".as_ptr()) as *const u8), (5510 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (0 as i32), (3235823343 as u32));
            dspp_3d_gamutv43_off(ctx, cfg);
            return;
        }
        if (((((*(hw_cfg)).len) as u64)) != ((39536u64))) {
            __drm_err(((b"invalid size of payload len %d exp %zd\n\0".as_ptr()) as *const u8), (*(hw_cfg)).len, (39536u64));
            return;
        }
        rc = reg_dmav1_get_dspp_blk(hw_cfg, (*(ctx)).idx, (((&raw mut (blk))) as *mut u32), (((&raw mut (num_of_mixers))) as *mut u32));
        if ((rc) == (((22 as i32)).wrapping_neg())) {
            __drm_err(((b"unable to determine LUTDMA DSPP blocks\n\0".as_ptr()) as *const u8));
            return;
        } else {
            if ((rc) == (((114 as i32)).wrapping_neg())) {
                return;
            } else {
                if ((num_of_mixers) > ((((5 as i32)) as u32))) {
                    __drm_err(((b"unable to process more than %d DSPP blocks\n\0".as_ptr()) as *const u8), (5 as i32));
                    return;
                }
            }
        }
        payload = (((*(hw_cfg)).payload) as *mut drm_msm_3d_gamut);
        if (((*(payload)).mode) != ((((1 as i32)) as u32))) {
            __drm_err(((b"invalid mode %d\0".as_ptr()) as *const u8), (*(payload)).mode);
            return;
        }
        scale_offset = (((16 as i32)) as u32);
        op_mode = (0 as u32);
        if ((((*(payload)).flags) & ((((1 as i32)) as u64)))) != 0 {
            { let __old = op_mode; let __nv = (__old | ((((2 as u64)) as u32))); op_mode = __nv; __nv };
        }
        { let __old = op_mode; let __nv = (__old | ((((1 as u64)) as u32))); op_mode = __nv; __nv };
        dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
        if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
            return;
        }
        (((*(dma_ops)).reset_reg_dma_buf).unwrap_unchecked())((*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((1 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)));
        {
            memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
            (dma_write_cfg).blk = blk;
            (dma_write_cfg).feature = (((1 as i32)) as u32);
            (dma_write_cfg).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((1 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
        }
        {
            (dma_write_cfg).ops = (0 as u32);
            (dma_write_cfg).blk_offset = (0 as u32);
            (dma_write_cfg).data_size = (0 as u32);
            (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
            (dma_write_cfg).inc = (0 as u32);
            (dma_write_cfg).wrap_size = (0 as u32);
            (dma_write_cfg).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
        if (rc) != 0 {
            __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
            return;
        }
        len = (((29496 as u64)) as u32);
        transfer_size_bytes = (((24 as u64)) as u32);
        if ({ let __a: u32 = len; let __b: u32 = transfer_size_bytes; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0 {
            len = ((len).wrapping_add(((transfer_size_bytes).wrapping_sub({ let __a: u32 = len; let __b: u32 = transfer_size_bytes; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }))));
        }
        data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vzalloc_noprof(((len) as u64));
    {
    }
} else {
    _res = vzalloc_noprof(((len) as u64));
}
_res } }) as *mut u16);
        if (!(!(data).is_null())) {
            return;
        }
        k = (0 as u32);
        {
            j = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((j) < ((((1229 as i32)) as u32)))) { break '__kf_loop_1; }
                {
                    i = (0 as u32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_2; }
                        (*(data).wrapping_offset(({ let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }) as isize)) = ((((((*((((((((&raw mut (*(payload)).col)) as *mut [drm_msm_3d_col; 1229])).wrapping_offset((i) as isize))) as *mut drm_msm_3d_col)).wrapping_offset((j) as isize))).c0) << (((4 as i32)) as u32))) as u16);
                        (*(data).wrapping_offset(({ let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }) as isize)) = ((((((((*((((((((&raw mut (*(payload)).col)) as *mut [drm_msm_3d_col; 1229])).wrapping_offset((i) as isize))) as *mut drm_msm_3d_col)).wrapping_offset((j) as isize))).c2_c1) >> (((16 as i32)) as u32))) << (((4 as i32)) as u32))) as u16);
                        (*(data).wrapping_offset(({ let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }) as isize)) = ((((((*((((((((&raw mut (*(payload)).col)) as *mut [drm_msm_3d_col; 1229])).wrapping_offset((i) as isize))) as *mut drm_msm_3d_col)).wrapping_offset((j) as isize))).c2_c1) << (((4 as i32)) as u32))) as u16);
                    }
                }
            }
        }
        {
            (dma_write_cfg).ops = (((6 as i32)) as u32);
            (dma_write_cfg).blk_offset = (0 as u32);
            (dma_write_cfg).data_size = len;
            (dma_write_cfg).data = ((data) as *mut u32);
            (dma_write_cfg).inc = (0 as u32);
            (dma_write_cfg).wrap_size = (0 as u32);
            (dma_write_cfg).mask = (0 as u32);
        }
        (dma_write_cfg).table_sel = (0 as u32);
        (dma_write_cfg).block_sel = (((1 as i32)) as u32);
        (dma_write_cfg).trans_size = (((6 as i32)) as u32);
        (dma_write_cfg).lut_size = { let __a: u32 = len; let __b: u32 = transfer_size_bytes; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
        if (rc) != 0 {
            __drm_err(((b"lut write failed ret %d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_exit;
        }
        if ((!(payload).is_null()) && (((((*(payload)).flags) & ((((1 as i32)) as u64)))) != 0)) {
            {
                i = (0 as u32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((((3 as i32)) as u32)))) { break '__kf_loop_3; }
                    {
                        j = (0 as u32);
                        let mut __kf_first_4: bool = true;
                        '__kf_loop_4: loop {
                            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((j) < ((((16 as i32)) as u32)))) { break '__kf_loop_4; }
                            (*((((((((&raw mut (scale_off))) as *mut [u32; 16])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((j) as isize)) = (*((((((((&raw mut (*(payload)).scale_off)) as *mut [u32; 16])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((j) as isize));
                            tmp = (((*((((((((&raw mut (scale_off))) as *mut [u32; 16])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((j) as isize))) & ((((536866816 as i32)) as u32)));
                            { let __lp = ((((((((((&raw mut (scale_off))) as *mut [u32; 16])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((j) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((4095 as i32)) as u32))); *__lp = __nv; __nv };
                            tmp = ((tmp) << (((3 as i32)) as u32));
                            (*((((((((&raw mut (scale_off))) as *mut [u32; 16])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((j) as isize)) = ((tmp) | ((*((((((((&raw mut (scale_off))) as *mut [u32; 16])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((j) as isize))));
                        }
                    }
                }
            }
        }
        if (((((op_mode) as u64)) & ((2 as u64)))) != 0 {
            {
                i = (0 as u32);
                let mut __kf_first_5: bool = true;
                '__kf_loop_5: loop {
                    if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((((3 as i32)) as u32)))) { break '__kf_loop_5; }
                    scale_tbl_offset = ((((((((((*((*((*(ctx)).cap)).sblk)).gamut).base).wrapping_add(scale_offset))) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((64 as u64)))))) as u32);
                    {
                        (dma_write_cfg).ops = (((2 as i32)) as u32);
                        (dma_write_cfg).blk_offset = scale_tbl_offset;
                        (dma_write_cfg).data_size = (((64 as u64)) as u32);
                        (dma_write_cfg).data = (((((((((((&raw mut (scale_off))) as *mut [u32; 16])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
                        (dma_write_cfg).inc = (0 as u32);
                        (dma_write_cfg).wrap_size = (0 as u32);
                        (dma_write_cfg).mask = (0 as u32);
                    }
                    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
                    if (rc) != 0 {
                        __drm_err(((b"write scale/off reg failed ret %d\n\0".as_ptr()) as *const u8), rc);
                        break '__lbl_exit;
                    }
                }
            }
        }
        {
            (dma_write_cfg).ops = (((1 as i32)) as u32);
            (dma_write_cfg).blk_offset = ((*((*((*(ctx)).cap)).sblk)).gamut).base;
            (dma_write_cfg).data_size = (((4u64)) as u32);
            (dma_write_cfg).data = (((&raw mut (op_mode))) as *mut u32);
            (dma_write_cfg).inc = (0 as u32);
            (dma_write_cfg).wrap_size = (0 as u32);
            (dma_write_cfg).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
        if (rc) != 0 {
            __drm_err(((b"opmode write single reg failed ret %d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_exit;
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav2_setup_dspp_3d_gamutv43\0".as_ptr()) as *const u8), (5642 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (1 as i32), (3235823343 as u32));
        _perform_sbdma_kickoff(ctx, hw_cfg, dma_ops, blk, (((1 as i32)) as u32));
    } // label: exit
    vfree(((data) as *const core::ffi::c_void));
}

// source line 5649
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav2_setup_vig_gamutv61(mut ctx: *mut sde_hw_pipe, mut cfg: *mut core::ffi::c_void) {
    let mut hw_cfg: *mut sde_hw_cp_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_cp_cfg);
    let mut payload: *mut drm_msm_3d_gamut = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_3d_gamut);
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut kick_off: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    let mut rc: i32 = 0 as i32;
    let mut idx: u32 = 0 as u32;
    let mut gamut_base: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut k: u32 = 0 as u32;
    let mut len: u32 = 0 as u32;
    let mut table_select: u32 = 0 as u32;
    let mut op_mode: u32 = 0 as u32;
    let mut scale_offset: u32 = 0 as u32;
    let mut scale_tbl_offset: u32 = 0 as u32;
    let mut transfer_size_bytes: u32 = 0 as u32;
    let mut data: *mut u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit: {
        hw_cfg = ((cfg) as *mut sde_hw_cp_cfg);
        idx = (((1 as i32)) as u32);
        gamut_base = ((*((*((*(ctx)).cap)).sblk)).gamut_blk).regdma_base;
        k = (0 as u32);
        table_select = (0 as u32);
        rc = reg_dma_sspp_check(ctx, cfg, (((1 as i32)) as u32), idx);
        if (rc) != 0 {
            return;
        }
        if (!(!((*(hw_cfg)).payload).is_null())) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"disable gamut feature\n\0".as_ptr()) as *const u8));
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav2_setup_vig_gamutv61\0".as_ptr()) as *const u8), (5671 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (0 as i32), (3235823343 as u32));
            vig_gamutv5_off(ctx, cfg);
            return;
        }
        if (((((*(hw_cfg)).len) as u64)) != ((39536u64))) {
            __drm_err(((b"invalid size of payload len %d exp %zd\n\0".as_ptr()) as *const u8), (*(hw_cfg)).len, (39536u64));
            return;
        }
        payload = (((*(hw_cfg)).payload) as *mut drm_msm_3d_gamut);
        if (((*(payload)).mode) != ((((1 as i32)) as u32))) {
            __drm_err(((b"invalid mode %d\0".as_ptr()) as *const u8), (*(payload)).mode);
            return;
        }
        op_mode = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((*((*((*(ctx)).cap)).sblk)).gamut_blk).base)) as u32);
        op_mode = ((((((((op_mode) as u64)) & ((31 as u64)))) >> (((2 as i32)) as u32))) as u32);
        if ((op_mode) == ((((4 as i32)) as u32))) {
            op_mode = (0 as u32);
            table_select = (0 as u32);
            scale_offset = (((16 as i32)) as u32);
        } else {
            op_mode = (((4 as i32)) as u32);
            table_select = (((1 as i32)) as u32);
            scale_offset = (((224 as i32)) as u32);
        }
        { let __old = op_mode; let __nv = (__old << (((2 as i32)) as u32)); op_mode = __nv; __nv };
        if ((((*(payload)).flags) & ((((1 as i32)) as u64)))) != 0 {
            { let __old = op_mode; let __nv = (__old | ((((2 as u64)) as u32))); op_mode = __nv; __nv };
        }
        { let __old = op_mode; let __nv = (__old | ((((1 as u64)) as u32))); op_mode = __nv; __nv };
        dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
        if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
            return;
        }
        (((*(dma_ops)).reset_reg_dma_buf).unwrap_unchecked())((*((((((((((((((((&raw mut (sspp_buf))) as *mut [[[*mut sde_reg_dma_buffer; 2]; 15]; 25])).wrapping_offset((idx) as isize))) as *mut [[*mut sde_reg_dma_buffer; 2]; 15])).wrapping_offset(((1 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)));
        {
            memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
            (dma_write_cfg).blk = (*((((&raw mut (sspp_mapping))) as *mut u32)).wrapping_offset(((*(ctx)).idx) as isize));
            (dma_write_cfg).feature = (((1 as i32)) as u32);
            (dma_write_cfg).dma_buf = (*((((((((((((((((&raw mut (sspp_buf))) as *mut [[[*mut sde_reg_dma_buffer; 2]; 15]; 25])).wrapping_offset((idx) as isize))) as *mut [[*mut sde_reg_dma_buffer; 2]; 15])).wrapping_offset(((1 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
        }
        {
            (dma_write_cfg).ops = (0 as u32);
            (dma_write_cfg).blk_offset = (0 as u32);
            (dma_write_cfg).data_size = (0 as u32);
            (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
            (dma_write_cfg).inc = (0 as u32);
            (dma_write_cfg).wrap_size = (0 as u32);
            (dma_write_cfg).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
        if (rc) != 0 {
            __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
            return;
        }
        len = (((29496 as u64)) as u32);
        transfer_size_bytes = (((24 as u64)) as u32);
        if ({ let __a: u32 = len; let __b: u32 = transfer_size_bytes; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0 {
            len = ((len).wrapping_add(((transfer_size_bytes).wrapping_sub({ let __a: u32 = len; let __b: u32 = transfer_size_bytes; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }))));
        }
        data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(((len) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(((len) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut u16);
        if (!(!(data).is_null())) {
            return;
        }
        k = (0 as u32);
        {
            j = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((j) < ((((1229 as i32)) as u32)))) { break '__kf_loop_1; }
                {
                    i = (0 as u32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_2; }
                        (*(data).wrapping_offset(({ let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }) as isize)) = ((((((*((((((((&raw mut (*(payload)).col)) as *mut [drm_msm_3d_col; 1229])).wrapping_offset((i) as isize))) as *mut drm_msm_3d_col)).wrapping_offset((j) as isize))).c0) << (((6 as i32)) as u32))) as u16);
                        (*(data).wrapping_offset(({ let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }) as isize)) = ((((((((*((((((((&raw mut (*(payload)).col)) as *mut [drm_msm_3d_col; 1229])).wrapping_offset((i) as isize))) as *mut drm_msm_3d_col)).wrapping_offset((j) as isize))).c2_c1) >> (((16 as i32)) as u32))) << (((6 as i32)) as u32))) as u16);
                        (*(data).wrapping_offset(({ let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }) as isize)) = ((((((*((((((((&raw mut (*(payload)).col)) as *mut [drm_msm_3d_col; 1229])).wrapping_offset((i) as isize))) as *mut drm_msm_3d_col)).wrapping_offset((j) as isize))).c2_c1) << (((6 as i32)) as u32))) as u16);
                    }
                }
            }
        }
        {
            (dma_write_cfg).ops = (((6 as i32)) as u32);
            (dma_write_cfg).blk_offset = (0 as u32);
            (dma_write_cfg).data_size = len;
            (dma_write_cfg).data = ((data) as *mut u32);
            (dma_write_cfg).inc = (0 as u32);
            (dma_write_cfg).wrap_size = (0 as u32);
            (dma_write_cfg).mask = (0 as u32);
        }
        (dma_write_cfg).table_sel = table_select;
        (dma_write_cfg).block_sel = (((1 as i32)) as u32);
        (dma_write_cfg).trans_size = (((6 as i32)) as u32);
        (dma_write_cfg).lut_size = { let __a: u32 = len; let __b: u32 = transfer_size_bytes; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
        if (rc) != 0 {
            __drm_err(((b"lut write failed ret %d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_exit;
        }
        if (((((op_mode) as u64)) & ((2 as u64)))) != 0 {
            {
                i = (0 as u32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((((3 as i32)) as u32)))) { break '__kf_loop_3; }
                    scale_tbl_offset = ((((((((gamut_base).wrapping_add(scale_offset))) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((64 as u64)))))) as u32);
                    {
                        (dma_write_cfg).ops = (((2 as i32)) as u32);
                        (dma_write_cfg).blk_offset = scale_tbl_offset;
                        (dma_write_cfg).data_size = (((64 as u64)) as u32);
                        (dma_write_cfg).data = (((((((((((&raw mut (*(payload)).scale_off)) as *mut [u32; 16])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
                        (dma_write_cfg).inc = (0 as u32);
                        (dma_write_cfg).wrap_size = (0 as u32);
                        (dma_write_cfg).mask = (0 as u32);
                    }
                    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
                    if (rc) != 0 {
                        __drm_err(((b"write scale/off reg failed ret %d\n\0".as_ptr()) as *const u8), rc);
                        break '__lbl_exit;
                    }
                }
            }
        }
        {
            (dma_write_cfg).ops = (((1 as i32)) as u32);
            (dma_write_cfg).blk_offset = gamut_base;
            (dma_write_cfg).data_size = (((4u64)) as u32);
            (dma_write_cfg).data = (((&raw mut (op_mode))) as *mut u32);
            (dma_write_cfg).inc = (0 as u32);
            (dma_write_cfg).wrap_size = (0 as u32);
            (dma_write_cfg).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
        if (rc) != 0 {
            __drm_err(((b"opmode write single reg failed ret %d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_exit;
        }
        {
            memset((((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
            (kick_off).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
            (kick_off).dma_buf = (*((((((((((((((((&raw mut (sspp_buf))) as *mut [[[*mut sde_reg_dma_buffer; 2]; 15]; 25])).wrapping_offset((idx) as isize))) as *mut [[*mut sde_reg_dma_buffer; 2]; 15])).wrapping_offset(((1 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
            (kick_off).op = (((1 as i32)) as u32);
            (kick_off).dma_type = (0 as u32);
            (kick_off).queue_select = (0 as u32);
            (kick_off).trigger_mode = (0 as u32);
            (kick_off).feature = (((1 as i32)) as u32);
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav2_setup_vig_gamutv61\0".as_ptr()) as *const u8), (5786 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (1 as i32), (3235823343 as u32));
        rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
        if (rc) != 0 {
            __drm_err(((b"failed to kick off ret %d\n\0".as_ptr()) as *const u8), rc);
        }
    } // label: exit
    kvfree(((data) as *const core::ffi::c_void));
}

// source line 5795
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav2_init_spr_op_v1(mut feature: i32, mut ctx: *mut sde_hw_dspp) -> i32 {
    let mut rc: i32 = ((95 as i32)).wrapping_neg();
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut is_supported: bool = ((0 as i32)) != 0;
    let mut dma_features: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut i: u32 = 0 as u32;
    let mut blk: u32 = 0 as u32;
    let mut buffer_size: u32 = 0 as u32;
    let mut dma_feature_cnt: u32 = (0 as u32);
    if ((((((feature) >= ((3 as i32)))) || ((((*(ctx)).idx) >= ((((5 as i32)) as u32)))))) || ((((*(ctx)).dpu_idx) >= ((((2 as i32)) as u32))))) {
        __drm_err(((b"invalid feature %x max %x dspp idx %x max %xd dpu idx %x max %xd\n\0".as_ptr()) as *const u8), feature, (3 as i32), (*(ctx)).idx, (5 as i32), (*(ctx)).dpu_idx, (2 as i32));
        return rc;
    }
    dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        return ((95 as i32)).wrapping_neg();
    }
    if ((feature) == ((1 as i32))) {
        (*((((&raw mut (dma_features))) as *mut u32)).wrapping_offset(({ let __old = dma_feature_cnt; let __nv = (__old).wrapping_add(1); dma_feature_cnt = __nv; __old }) as isize)) = (((12 as i32)) as u32);
        (*((((&raw mut (dma_features))) as *mut u32)).wrapping_offset(({ let __old = dma_feature_cnt; let __nv = (__old).wrapping_add(1); dma_feature_cnt = __nv; __old }) as isize)) = (((14 as i32)) as u32);
        buffer_size = (((816 as u64)) as u32);
    } else {
        if ((feature) == ((2 as i32))) {
            (*((((&raw mut (dma_features))) as *mut u32)).wrapping_offset(({ let __old = dma_feature_cnt; let __nv = (__old).wrapping_add(1); dma_feature_cnt = __nv; __old }) as isize)) = (((13 as i32)) as u32);
            buffer_size = (((3656 as u64)) as u32);
        }
    }
    rc = (0 as i32);
    blk = (*((((&raw mut (dspp_mapping))) as *mut u32)).wrapping_offset(((*(ctx)).idx) as isize));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) < (dma_feature_cnt))) && ((!((rc) != 0))))) { break '__kf_loop_1; }
            rc = (((*(dma_ops)).check_support).unwrap_unchecked())((*((((&raw mut (dma_features))) as *mut u32)).wrapping_offset((i) as isize)), blk, (((&raw mut (is_supported))) as *mut bool));
            if (!((rc) != 0)) {
                if is_supported {
                    rc = reg_dma_buf_init((((((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((*((((&raw mut (dma_features))) as *mut u32)).wrapping_offset((i) as isize))) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize))) as *mut *mut sde_reg_dma_buffer), buffer_size, (*(ctx)).dpu_idx);
                } else {
                    rc = ((95 as i32)).wrapping_neg();
                }
            }
        }
    }
    return rc;
}

// source line 5840
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_spr_cfg3_params(mut ctx: *mut sde_hw_dspp, mut payload: *mut drm_msm_spr_init_cfg, mut dma_write_cfg: *mut sde_reg_dma_setup_ops_cfg, mut dma_ops: *mut sde_hw_reg_dma_ops) -> i32 {
    let mut reg_off: u32 = 0 as u32;
    let mut reg_cnt: u32 = 0 as u32;
    let mut base_off: u32 = 0 as u32;
    let mut reg: [u32; 16] = core::mem::zeroed::<[u32; 16]>();
    let mut i: i32 = 0 as i32;
    let mut index: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    if (!(((*(payload)).cfg3) != 0)) {
        return rc;
    }
    base_off = ((((*(ctx)).hw).blk_off).wrapping_add(((*((*((*(ctx)).cap)).sblk)).spr).base));
    reg_cnt = (((2 as i32)) as u32);
    reg_off = ((base_off).wrapping_add((((112 as i32)) as u32)));
    (*((((&raw mut (reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((((((*((((&raw mut (*(payload)).cfg13)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as u64)) & ((1023 as u64)))) | ((((((((*((((&raw mut (*(payload)).cfg13)) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as u64)) & ((1023 as u64)))) << (((10 as i32)) as u32))))) | ((((((((*((((&raw mut (*(payload)).cfg13)) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as u64)) & ((1023 as u64)))) << (((20 as i32)) as u32))))) as u32);
    (*((((&raw mut (reg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((((((*(payload)).cfg10) as u64)) & ((1073741823 as u64)))) as u32);
    {
        ((*(dma_write_cfg))).ops = (((2 as i32)) as u32);
        ((*(dma_write_cfg))).blk_offset = reg_off;
        ((*(dma_write_cfg))).data_size = ((((((reg_cnt) as u64)).wrapping_mul((4u64)))) as u32);
        ((*(dma_write_cfg))).data = (((&raw mut (reg))) as *mut u32);
        ((*(dma_write_cfg))).inc = (0 as u32);
        ((*(dma_write_cfg))).wrap_size = (0 as u32);
        ((*(dma_write_cfg))).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
    if (rc) != 0 {
        __drm_err(((b"write spr cfg13 failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return rc;
    }
    reg_cnt = (((16 as u64)) as u32);
    reg_off = ((base_off).wrapping_add((((160 as i32)) as u32)));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (reg_cnt))) { break '__kf_loop_1; }
            index = (((2 as i32)).wrapping_mul(i));
            (*((((&raw mut (reg))) as *mut u32)).wrapping_offset((i) as isize)) = (((((((((*((((&raw mut (*(payload)).cfg15)) as *mut u16)).wrapping_offset((index) as isize))) as u64)) & ((4095 as u64)))) | ((((((((*((((&raw mut (*(payload)).cfg15)) as *mut u16)).wrapping_offset((((index).wrapping_add((1 as i32)))) as isize))) as u64)) & ((4095 as u64)))) << (((16 as i32)) as u32))))) as u32);
        }
    }
    {
        ((*(dma_write_cfg))).ops = (((2 as i32)) as u32);
        ((*(dma_write_cfg))).blk_offset = reg_off;
        ((*(dma_write_cfg))).data_size = ((((((reg_cnt) as u64)).wrapping_mul((4u64)))) as u32);
        ((*(dma_write_cfg))).data = (((&raw mut (reg))) as *mut u32);
        ((*(dma_write_cfg))).inc = (0 as u32);
        ((*(dma_write_cfg))).wrap_size = (0 as u32);
        ((*(dma_write_cfg))).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
    if (rc) != 0 {
        __drm_err(((b"write spr cfg15 failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return rc;
    }
    return rc;
}

// source line 5887
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_spr_cfg4_params(mut ctx: *mut sde_hw_dspp, mut payload: *mut drm_msm_spr_init_cfg, mut dma_write_cfg: *mut sde_reg_dma_setup_ops_cfg, mut dma_ops: *mut sde_hw_reg_dma_ops) -> i32 {
    let mut reg_off: u32 = 0 as u32;
    let mut reg_cnt: u32 = 0 as u32;
    let mut base_off: u32 = 0 as u32;
    let mut reg: [u32; 16] = core::mem::zeroed::<[u32; 16]>();
    let mut rc: i32 = (0 as i32);
    if (!(((*(payload)).cfg4) != 0)) {
        return rc;
    }
    reg_cnt = (((3 as i32)) as u32);
    base_off = ((((*(ctx)).hw).blk_off).wrapping_add(((*((*((*(ctx)).cap)).sblk)).spr).base));
    reg_off = ((base_off).wrapping_add((((96 as i32)) as u32)));
    (*((((&raw mut (reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((*(payload)).cfg9) as i32)) & ((15 as i32)))) as u32);
    (*((((&raw mut (reg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((((((((*((((&raw mut (*(payload)).cfg12)) as *mut u16)).wrapping_offset(((3 as i32)) as isize))) as u64)) & ((1023 as u64)))) | ((((((((*((((&raw mut (*(payload)).cfg12)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as u64)) & ((2047 as u64)))) << (((16 as i32)) as u32))))) as u32);
    (*((((&raw mut (reg))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (((((((((*((((&raw mut (*(payload)).cfg12)) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as u64)) & ((2047 as u64)))) | ((((((((*((((&raw mut (*(payload)).cfg12)) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as u64)) & ((2047 as u64)))) << (((16 as i32)) as u32))))) as u32);
    {
        ((*(dma_write_cfg))).ops = (((2 as i32)) as u32);
        ((*(dma_write_cfg))).blk_offset = reg_off;
        ((*(dma_write_cfg))).data_size = ((((((reg_cnt) as u64)).wrapping_mul((4u64)))) as u32);
        ((*(dma_write_cfg))).data = (((&raw mut (reg))) as *mut u32);
        ((*(dma_write_cfg))).inc = (0 as u32);
        ((*(dma_write_cfg))).wrap_size = (0 as u32);
        ((*(dma_write_cfg))).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
    if (rc) != 0 {
        __drm_err(((b"write spr cfg12 failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return rc;
    }
    return rc;
}

// source line 5919
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_spr_cfg5_params(mut ctx: *mut sde_hw_dspp, mut payload: *mut drm_msm_spr_init_cfg, mut dma_write_cfg: *mut sde_reg_dma_setup_ops_cfg, mut dma_ops: *mut sde_hw_reg_dma_ops) -> i32 {
    let mut i: u32 = 0 as u32;
    let mut reg: [u32; 1] = core::mem::zeroed::<[u32; 1]>();
    let mut rc: i32 = (0 as i32);
    if (!(((*(payload)).cfg18_en) != 0)) {
        (*(ctx)).spr_cfg_18_default = (0 as u32);
        return rc;
    }
    (*((((&raw mut (reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((((((((*((((&raw mut (*(payload)).cfg18)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u64)) & ((7 as u64)))) << (((16 as i32)) as u32))) | ((((((((*((((&raw mut (*(payload)).cfg18)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u64)) & ((7 as u64)))) << (((20 as i32)) as u32))))) | ((((((((*((((&raw mut (*(payload)).cfg18)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u64)) & ((7 as u64)))) << (((24 as i32)) as u32))))) as u32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            let mut val: u32 = (0 as u32);
            match (((((*((((&raw mut (*(payload)).cfg18)) as *mut u8)).wrapping_offset(((((((3 as i32)) as u32)).wrapping_add(i))) as isize))) as i32)) as i128) {
                0 => '__kf_sw_2: {
                    val = (0 as u32);
                    break '__kf_sw_2;
                },
                2 => '__kf_sw_2: {
                    val = (((1 as i32)) as u32);
                    break '__kf_sw_2;
                },
                4 => '__kf_sw_2: {
                    val = (((2 as i32)) as u32);
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    __drm_err(((b"Invalid payload for cfg18. Val %u\n\0".as_ptr()) as *const u8), (((*((((&raw mut (*(payload)).cfg18)) as *mut u8)).wrapping_offset(((((((3 as i32)) as u32)).wrapping_add(i))) as isize))) as i32));
                    break '__kf_sw_2;
                },
            }
            { let __lp = ((((((&raw mut (reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((val) as u64)) & ((3 as u64)))) << (((((((4 as i32)) as u32)).wrapping_mul(i))) as u32))) as u32))); *__lp = __nv; __nv };
        }
    }
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(ctx)).cap)).sblk)).spr).base).wrapping_add((((124 as i32)) as u32))), (*((((&raw mut (reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), ((b"ctx->cap->sblk->spr.base + 0x7C\0".as_ptr()) as *const u8));
    (*(ctx)).spr_cfg_18_default = (*((((&raw mut (reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    return rc;
}

// source line 5963
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_disable_spr(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut kick_off: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut reg_off: u32 = ((((((*(ctx)).hw).blk_off).wrapping_add(((*((*((*(ctx)).cap)).sblk)).spr).base))).wrapping_add((((4 as i32)) as u32)));
    let mut reg: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        return;
    }
    (((*(dma_ops)).reset_reg_dma_buf).unwrap_unchecked())((*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((12 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)));
    {
        memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
        (dma_write_cfg).blk = (2147483648 as u32);
        (dma_write_cfg).feature = (((12 as i32)) as u32);
        (dma_write_cfg).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((12 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
    }
    {
        (dma_write_cfg).ops = (0 as u32);
        (dma_write_cfg).blk_offset = (0 as u32);
        (dma_write_cfg).data_size = (0 as u32);
        (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"spr write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    {
        (dma_write_cfg).ops = (((5 as i32)) as u32);
        (dma_write_cfg).blk_offset = reg_off;
        (dma_write_cfg).data_size = (((4u64)) as u32);
        (dma_write_cfg).data = (((&raw mut (reg))) as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (!((4261412863 as u32)));
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"write spr disable failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    {
        memset((((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
        (kick_off).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
        (kick_off).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((12 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
        (kick_off).op = (((1 as i32)) as u32);
        (kick_off).dma_type = (0 as u32);
        (kick_off).queue_select = (0 as u32);
        (kick_off).trigger_mode = (0 as u32);
        (kick_off).feature = (((12 as i32)) as u32);
    }
    rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
    if (rc) != 0 {
        __drm_err(((b"failed to kick off ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    (*(ctx)).spr_cfg_18_default = (0 as u32);
}

// source line 6009
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_spr_init_common(mut ctx: *mut sde_hw_dspp, mut payload: *mut drm_msm_spr_init_cfg, mut dma_write_cfg: *mut sde_reg_dma_setup_ops_cfg, mut dma_ops: *mut sde_hw_reg_dma_ops) -> i32 {
    let mut reg_off: u32 = 0 as u32;
    let mut reg_cnt: u32 = 0 as u32;
    let mut reg: [u32; 16] = core::mem::zeroed::<[u32; 16]>();
    let mut base_off: u32 = ((((*(ctx)).hw).blk_off).wrapping_add(((*((*((*(ctx)).cap)).sblk)).spr).base));
    let mut i: i32 = 0 as i32;
    let mut index: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    reg_cnt = (((4 as u64)) as u32);
    reg_off = ((base_off).wrapping_add((((36 as i32)) as u32)));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (reg_cnt))) { break '__kf_loop_1; }
            index = (((6 as i32)).wrapping_mul(i));
            (*((((&raw mut (reg))) as *mut u32)).wrapping_offset((i) as isize)) = (((((((((((((((((*((((&raw mut (*(payload)).cfg17)) as *mut i32)).wrapping_offset((index) as isize))) as u64)) & ((31 as u64)))) | ((((((((*((((&raw mut (*(payload)).cfg17)) as *mut i32)).wrapping_offset((((index).wrapping_add((1 as i32)))) as isize))) as u64)) & ((31 as u64)))) << (((5 as i32)) as u32))))) | ((((((((*((((&raw mut (*(payload)).cfg17)) as *mut i32)).wrapping_offset((((index).wrapping_add((2 as i32)))) as isize))) as u64)) & ((31 as u64)))) << (((10 as i32)) as u32))))) | ((((((((*((((&raw mut (*(payload)).cfg17)) as *mut i32)).wrapping_offset((((index).wrapping_add((3 as i32)))) as isize))) as u64)) & ((31 as u64)))) << (((15 as i32)) as u32))))) | ((((((((*((((&raw mut (*(payload)).cfg17)) as *mut i32)).wrapping_offset((((index).wrapping_add((4 as i32)))) as isize))) as u64)) & ((31 as u64)))) << (((20 as i32)) as u32))))) | ((((((((*((((&raw mut (*(payload)).cfg17)) as *mut i32)).wrapping_offset((((index).wrapping_add((5 as i32)))) as isize))) as u64)) & ((31 as u64)))) << (((25 as i32)) as u32))))) as u32);
        }
    }
    { let __lp = ((((((&raw mut (reg))) as *mut u32)).wrapping_offset((((reg_cnt).wrapping_sub((((1 as i32)) as u32)))) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((1023 as i32)) as u32))); *__lp = __nv; __nv };
    {
        ((*(dma_write_cfg))).ops = (((2 as i32)) as u32);
        ((*(dma_write_cfg))).blk_offset = reg_off;
        ((*(dma_write_cfg))).data_size = ((((((reg_cnt) as u64)).wrapping_mul((4u64)))) as u32);
        ((*(dma_write_cfg))).data = (((&raw mut (reg))) as *mut u32);
        ((*(dma_write_cfg))).inc = (0 as u32);
        ((*(dma_write_cfg))).wrap_size = (0 as u32);
        ((*(dma_write_cfg))).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
    if (rc) != 0 {
        __drm_err(((b"write spr cfg17 failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return rc;
    }
    reg_cnt = (((8 as u64)) as u32);
    reg_off = ((base_off).wrapping_add((((52 as i32)) as u32)));
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (reg_cnt))) { break '__kf_loop_2; }
            index = (((2 as i32)).wrapping_mul(i));
            (*((((&raw mut (reg))) as *mut u32)).wrapping_offset((i) as isize)) = (((((((((*((((&raw mut (*(payload)).cfg16)) as *mut i32)).wrapping_offset((index) as isize))) as u64)) & ((2047 as u64)))) | ((((((((*((((&raw mut (*(payload)).cfg16)) as *mut i32)).wrapping_offset((((index).wrapping_add((1 as i32)))) as isize))) as u64)) & ((2047 as u64)))) << (((16 as i32)) as u32))))) as u32);
        }
    }
    {
        ((*(dma_write_cfg))).ops = (((2 as i32)) as u32);
        ((*(dma_write_cfg))).blk_offset = reg_off;
        ((*(dma_write_cfg))).data_size = ((((((reg_cnt) as u64)).wrapping_mul((4u64)))) as u32);
        ((*(dma_write_cfg))).data = (((&raw mut (reg))) as *mut u32);
        ((*(dma_write_cfg))).inc = (0 as u32);
        ((*(dma_write_cfg))).wrap_size = (0 as u32);
        ((*(dma_write_cfg))).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
    if (rc) != 0 {
        __drm_err(((b"write spr cfg16 failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return rc;
    }
    rc = reg_dmav1_setup_spr_cfg3_params(ctx, payload, dma_write_cfg, dma_ops);
    if (rc) != 0 {
        return rc;
    }
    rc = reg_dmav1_setup_spr_cfg4_params(ctx, payload, dma_write_cfg, dma_ops);
    return rc;
}

// source line 6067
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_get_spr_target(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void, mut dma_ops: *mut *mut sde_hw_reg_dma_ops, mut base_off: *mut u32, mut buffer: *mut *mut sde_reg_dma_buffer, mut disable: *mut bool) -> i32 {
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut rc: i32 = reg_dma_dspp_check(ctx, cfg, (((12 as i32)) as u32));
    if (rc) != 0 {
        return rc;
    }
    (*(base_off)) = ((((*(ctx)).hw).blk_off).wrapping_add(((*((*((*(ctx)).cap)).sblk)).spr).base));
    (*(buffer)) = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((12 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
    (*(dma_ops)) = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        return ((22 as i32)).wrapping_neg();
    }
    (((*((*(dma_ops)))).reset_reg_dma_buf).unwrap_unchecked())((*(buffer)));
    if (!(!((*(hw_cfg)).payload).is_null())) {
        (*(disable)) = ((1 as i32)) != 0;
    } else {
        (*(disable)) = ((0 as i32)) != 0;
        if (((((*(hw_cfg)).len) as u64)) != ((304u64))) {
            __drm_err(((b"invalid payload size len %d exp %zd\n\0".as_ptr()) as *const u8), (*(hw_cfg)).len, (304u64));
            rc = ((22 as i32)).wrapping_neg();
        }
    }
    return rc;
}

// source line 6099
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_spr_init_kickoff(mut dpu_idx: u32, mut version: u32, mut base_off: u32, mut dma_ops: *mut sde_hw_reg_dma_ops, mut hw_cfg: *mut sde_hw_cp_cfg, mut payload: *mut drm_msm_spr_init_cfg, mut dma_write_cfg: *mut sde_reg_dma_setup_ops_cfg) -> i32 {
    let mut kick_off: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    let mut reg: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut reg_off: u32 = 0 as u32;
    let mut rc: i32 = (0 as i32);
    if ((((*(payload)).flags) & ((((1 as i32)) as u64)))) != 0 {
        (*((((&raw mut (reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((((((((*(payload)).cfg1) as u64)) & ((1 as u64)))) << (((1 as i32)) as u32))) | ((((((((*(payload)).cfg2) as u64)) & ((1 as u64)))) << (((2 as i32)) as u32))))) | ((((((((*(payload)).cfg3) as u64)) & ((1 as u64)))) << (((24 as i32)) as u32))))) as u32);
    } else {
        (*((((&raw mut (reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((((((((((*(payload)).cfg0) as u64)) & ((1 as u64)))) | ((((((((*(payload)).cfg1) as u64)) & ((1 as u64)))) << (((1 as i32)) as u32))))) | ((((((((*(payload)).cfg2) as u64)) & ((1 as u64)))) << (((2 as i32)) as u32))))) | ((((((((*(payload)).cfg4) as u64)) & ((1 as u64)))) << (((3 as i32)) as u32))))) | ((((((((*(payload)).cfg3) as u64)) & ((1 as u64)))) << (((24 as i32)) as u32))))) as u32);
        { let __lp = ((((((&raw mut (reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(payload)).cfg5) as u64)) & ((15 as u64)))) << (((16 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(payload)).cfg6) as u64)) & ((7 as u64)))) << (((20 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(payload)).cfg7) as u64)) & ((3 as u64)))) << (((4 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(payload)).cfg8) as u64)) & ((3 as u64)))) << (((6 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*((((&raw mut (*(payload)).cfg11)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as u64)) & ((3 as u64)))) << (((8 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*((((&raw mut (*(payload)).cfg11)) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as u64)) & ((3 as u64)))) << (((10 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*((((&raw mut (*(payload)).cfg11)) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as u64)) & ((3 as u64)))) << (((12 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*((((&raw mut (*(payload)).cfg11)) as *mut u16)).wrapping_offset(((3 as i32)) as isize))) as u64)) & ((1 as u64)))) << (((14 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
        if ((version) == ((((2 as i32)) as u32))) {
            { let __lp = ((((((&raw mut (reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((if ((((*(payload)).cfg18_en) as i32)) != 0 { (67108864 as i32) } else { (0 as i32) })) as u32))); *__lp = __nv; __nv };
            { let __lp = ((((((&raw mut (reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((if ((((((*(payload)).cfg7) as i32)) & ((4 as i32)))) != 0 { (32768 as i32) } else { (0 as i32) })) as u32))); *__lp = __nv; __nv };
        }
    }
    (*((((&raw mut (reg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (0 as u32);
    if (((*(hw_cfg)).num_of_mixers) == ((((2 as i32)) as u32))) {
        (*((((&raw mut (reg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((1 as i32)) as u32);
    } else {
        if (((*(hw_cfg)).num_of_mixers) == ((((4 as i32)) as u32))) {
            (*((((&raw mut (reg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((3 as i32)) as u32);
        }
    }
    reg_off = ((base_off).wrapping_add((((4 as i32)) as u32)));
    {
        ((*(dma_write_cfg))).ops = (((5 as i32)) as u32);
        ((*(dma_write_cfg))).blk_offset = reg_off;
        ((*(dma_write_cfg))).data_size = (((4u64)) as u32);
        ((*(dma_write_cfg))).data = (((((((&raw mut (reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
        ((*(dma_write_cfg))).inc = (0 as u32);
        ((*(dma_write_cfg))).wrap_size = (0 as u32);
        ((*(dma_write_cfg))).mask = (!((4261412863 as u32)));
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
    if (rc) != 0 {
        __drm_err(((b"write spr config pt1 failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return rc;
    }
    reg_off = ((base_off).wrapping_add((((8 as i32)) as u32)));
    {
        ((*(dma_write_cfg))).ops = (((2 as i32)) as u32);
        ((*(dma_write_cfg))).blk_offset = reg_off;
        ((*(dma_write_cfg))).data_size = (((4u64)) as u32);
        ((*(dma_write_cfg))).data = (((((((&raw mut (reg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32);
        ((*(dma_write_cfg))).inc = (0 as u32);
        ((*(dma_write_cfg))).wrap_size = (0 as u32);
        ((*(dma_write_cfg))).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
    if (rc) != 0 {
        __drm_err(((b"write spr config failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return rc;
    }
    {
        memset((((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
        (kick_off).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
        (kick_off).dma_buf = (*(dma_write_cfg)).dma_buf;
        (kick_off).op = (((1 as i32)) as u32);
        (kick_off).dma_type = (0 as u32);
        (kick_off).queue_select = (0 as u32);
        (kick_off).trigger_mode = (0 as u32);
        (kick_off).feature = (((12 as i32)) as u32);
    }
    rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), dpu_idx);
    if (rc) != 0 {
        __drm_err(((b"failed to kick off ret %d\n\0".as_ptr()) as *const u8), rc);
        return rc;
    }
    return rc;
}

// source line 6173
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_spr_init_cfgv1(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut payload: *mut drm_msm_spr_init_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_spr_init_cfg);
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut buffer: *mut sde_reg_dma_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_reg_dma_buffer);
    let mut base_off: u32 = 0 as u32;
    let mut rc: i32 = (0 as i32);
    let mut disable: bool = ((0 as i32)) != 0;
    if (reg_dmav1_get_spr_target(ctx, cfg, (((&raw mut (dma_ops))) as *mut *mut sde_hw_reg_dma_ops), (((&raw mut (base_off))) as *mut u32), (((&raw mut (buffer))) as *mut *mut sde_reg_dma_buffer), (((&raw mut (disable))) as *mut bool))) != 0 {
        return;
    }
    if disable {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_spr_init_cfgv1\0".as_ptr()) as *const u8), (6189 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (0 as i32), (3235823343 as u32));
        reg_dmav1_disable_spr(ctx, cfg);
        return;
    }
    payload = (((*(hw_cfg)).payload) as *mut drm_msm_spr_init_cfg);
    {
        memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
        (dma_write_cfg).blk = (2147483648 as u32);
        (dma_write_cfg).feature = (((12 as i32)) as u32);
        (dma_write_cfg).dma_buf = buffer;
    }
    {
        (dma_write_cfg).ops = (0 as u32);
        (dma_write_cfg).blk_offset = (0 as u32);
        (dma_write_cfg).data_size = (0 as u32);
        (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"spr write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    if (!(((((*(payload)).flags) & ((((1 as i32)) as u64)))) != 0)) {
        rc = reg_dmav1_setup_spr_init_common(ctx, payload, (((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg), dma_ops);
        if (rc) != 0 {
            return;
        }
    }
    if (!((reg_dmav1_setup_spr_init_kickoff((*(ctx)).dpu_idx, (((1 as i32)) as u32), base_off, dma_ops, hw_cfg, payload, (((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg))) != 0)) {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_spr_init_cfgv1\0".as_ptr()) as *const u8), (6210 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (1 as i32), (3235823343 as u32));
    }
}

// source line 6214
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_spr_init_cfgv2(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut payload: *mut drm_msm_spr_init_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_spr_init_cfg);
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut buffer: *mut sde_reg_dma_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_reg_dma_buffer);
    let mut base_off: u32 = 0 as u32;
    let mut rc: i32 = (0 as i32);
    let mut disable: bool = ((0 as i32)) != 0;
    if (reg_dmav1_get_spr_target(ctx, cfg, (((&raw mut (dma_ops))) as *mut *mut sde_hw_reg_dma_ops), (((&raw mut (base_off))) as *mut u32), (((&raw mut (buffer))) as *mut *mut sde_reg_dma_buffer), (((&raw mut (disable))) as *mut bool))) != 0 {
        return;
    }
    if disable {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_spr_init_cfgv2\0".as_ptr()) as *const u8), (6229 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (0 as i32), (3235823343 as u32));
        reg_dmav1_disable_spr(ctx, cfg);
        return;
    }
    payload = (((*(hw_cfg)).payload) as *mut drm_msm_spr_init_cfg);
    {
        memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
        (dma_write_cfg).blk = (2147483648 as u32);
        (dma_write_cfg).feature = (((12 as i32)) as u32);
        (dma_write_cfg).dma_buf = buffer;
    }
    {
        (dma_write_cfg).ops = (0 as u32);
        (dma_write_cfg).blk_offset = (0 as u32);
        (dma_write_cfg).data_size = (0 as u32);
        (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"spr write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    if (!(((((*(payload)).flags) & ((((1 as i32)) as u64)))) != 0)) {
        rc = reg_dmav1_setup_spr_init_common(ctx, payload, (((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg), dma_ops);
        if (rc) != 0 {
            return;
        }
        rc = reg_dmav1_setup_spr_cfg5_params(ctx, payload, (((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg), dma_ops);
        if (rc) != 0 {
            return;
        }
    } else {
        (*(ctx)).spr_cfg_18_default = (0 as u32);
    }
    if (!((reg_dmav1_setup_spr_init_kickoff((*(ctx)).dpu_idx, (((2 as i32)) as u32), base_off, dma_ops, hw_cfg, payload, (((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg))) != 0)) {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_spr_init_cfgv2\0".as_ptr()) as *const u8), (6256 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (1 as i32), (3235823343 as u32));
    }
}

// source line 6262
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_spr_udc_cfgv2(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut UDC_LENGTH: u64 = 0 as u64;
    let mut payload: *mut drm_msm_spr_udc_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_spr_udc_cfg);
    let mut kick_off: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut hw_cfg: *mut sde_hw_cp_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_cp_cfg);
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut buffer: *mut sde_reg_dma_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_reg_dma_buffer);
    let mut base_off: u32 = 0 as u32;
    let mut reg_off: u32 = 0 as u32;
    let mut reg_cnt: u32 = 0 as u32;
    let mut reg: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut rc: i32 = 0 as i32;
    let mut disable: bool = false;
    let mut lines: [u32; 3] = core::mem::zeroed::<[u32; 3]>();
    let mut index: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut line: u32 = 0 as u32;
    let mut index__1: u32 = 0 as u32;
    let mut line_cnt: u32 = 0 as u32;
    '__lbl_cleanup: {
        UDC_LENGTH = (1536 as u64);
        payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_spr_udc_cfg);
        hw_cfg = ((cfg) as *mut sde_hw_cp_cfg);
        reg = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(UDC_LENGTH, (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(UDC_LENGTH, (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut u32);
        rc = (0 as i32);
        disable = ((0 as i32)) != 0;
        if ((reg) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) {
            __drm_err(((b"Unable to allocate memory for UDC mask programming\n\0".as_ptr()) as *const u8));
            return;
        }
        if (!(!((*(hw_cfg)).payload).is_null())) {
            disable = ((1 as i32)) != 0;
        } else {
            disable = ((0 as i32)) != 0;
            if (((((*(hw_cfg)).len) as u64)) != ((3144u64))) {
                __drm_err(((b"invalid payload size len %d exp %zd\n\0".as_ptr()) as *const u8), (*(hw_cfg)).len, (3144u64));
                break '__lbl_cleanup;
            }
        }
        if (reg_dma_dspp_check(ctx, cfg, (((13 as i32)) as u32))) != 0 {
            break '__lbl_cleanup;
        }
        dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
        if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
            break '__lbl_cleanup;
        }
        buffer = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((13 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
        payload = (((*(hw_cfg)).payload) as *mut drm_msm_spr_udc_cfg);
        base_off = ((((*(ctx)).hw).blk_off).wrapping_add(((*((*((*(ctx)).cap)).sblk)).spr).base));
        (((*(dma_ops)).reset_reg_dma_buf).unwrap_unchecked())(buffer);
        {
            memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
            (dma_write_cfg).blk = (2147483648 as u32);
            (dma_write_cfg).feature = (((13 as i32)) as u32);
            (dma_write_cfg).dma_buf = buffer;
        }
        {
            (dma_write_cfg).ops = (0 as u32);
            (dma_write_cfg).blk_offset = (0 as u32);
            (dma_write_cfg).data_size = (0 as u32);
            (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
            (dma_write_cfg).inc = (0 as u32);
            (dma_write_cfg).wrap_size = (0 as u32);
            (dma_write_cfg).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
        if (rc) != 0 {
            __drm_err(((b"spr write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_cleanup;
        }
        if disable {
            (*(reg).wrapping_offset(((0 as i32)) as isize)) = (0 as u32);
        } else {
            index = (0 as u32);
            i = (0 as u32);
            j = (0 as u32);
            {
                i = (0 as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((((3 as i32)) as u32)))) { break '__kf_loop_1; }
                    index = ((i).wrapping_mul((((4 as i32)) as u32)));
                    (*(reg).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((((((((*((((&raw mut (*(payload)).cfg1)) as *mut u16)).wrapping_offset((j) as isize))) as u64)) & ((65535 as u64)))) | ((((((((*((((&raw mut (*(payload)).cfg1)) as *mut u16)).wrapping_offset((((j).wrapping_add((((1 as i32)) as u32)))) as isize))) as u64)) & ((65535 as u64)))) << (((16 as i32)) as u32))))) as u32);
                    { let __old = j; let __nv = __old.wrapping_add((((2 as i32)) as u32)); j = __nv; __nv };
                    (*((((&raw mut (lines))) as *mut u32)).wrapping_offset((i) as isize)) = (((((((*((((&raw mut (*(payload)).cfg1)) as *mut u16)).wrapping_offset((((j).wrapping_add((((1 as i32)) as u32)))) as isize))) as u64)) & ((511 as u64)))) as u32);
                    (*(reg).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((((((((*((((&raw mut (*(payload)).cfg1)) as *mut u16)).wrapping_offset((j) as isize))) as u64)) & ((1023 as u64)))) | ((((((*((((&raw mut (lines))) as *mut u32)).wrapping_offset((i) as isize))) << (((16 as i32)) as u32))) as u64)))) as u32);
                    { let __old = j; let __nv = __old.wrapping_add((((2 as i32)) as u32)); j = __nv; __nv };
                    (*(reg).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((((((((((((*((((&raw mut (*(payload)).cfg1)) as *mut u16)).wrapping_offset((j) as isize))) as u64)) & ((15 as u64)))) | ((((((((*((((&raw mut (*(payload)).cfg1)) as *mut u16)).wrapping_offset((((j).wrapping_add((((1 as i32)) as u32)))) as isize))) as u64)) & ((15 as u64)))) << (((8 as i32)) as u32))))) | ((((((((*((((&raw mut (*(payload)).cfg1)) as *mut u16)).wrapping_offset((((j).wrapping_add((((2 as i32)) as u32)))) as isize))) as u64)) & ((15 as u64)))) << (((16 as i32)) as u32))))) | ((((((((*((((&raw mut (*(payload)).cfg1)) as *mut u16)).wrapping_offset((((j).wrapping_add((((3 as i32)) as u32)))) as isize))) as u64)) & ((15 as u64)))) << (((24 as i32)) as u32))))) as u32);
                    { let __old = j; let __nv = __old.wrapping_add((((4 as i32)) as u32)); j = __nv; __nv };
                    (*(reg).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((((((*((((&raw mut (*(payload)).cfg1)) as *mut u16)).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize))) as u64)) & ((2047 as u64)))) as u32);
                }
            }
            reg_off = ((base_off).wrapping_add((((288 as i32)) as u32)));
            reg_cnt = index;
            {
                (dma_write_cfg).ops = (((2 as i32)) as u32);
                (dma_write_cfg).blk_offset = reg_off;
                (dma_write_cfg).data_size = ((((((reg_cnt) as u64)).wrapping_mul((4u64)))) as u32);
                (dma_write_cfg).data = reg;
                (dma_write_cfg).inc = (0 as u32);
                (dma_write_cfg).wrap_size = (0 as u32);
                (dma_write_cfg).mask = (0 as u32);
            }
            rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
            if (rc) != 0 {
                __drm_err(((b"write spr udc cfg p1 failed ret %d\n\0".as_ptr()) as *const u8), rc);
                break '__lbl_cleanup;
            }
            reg_off = ((base_off).wrapping_add((((336 as i32)) as u32)));
            (*(reg).wrapping_offset(((0 as i32)) as isize)) = (0 as u32);
            {
                (dma_write_cfg).ops = (((1 as i32)) as u32);
                (dma_write_cfg).blk_offset = reg_off;
                (dma_write_cfg).data_size = (((4u64)) as u32);
                (dma_write_cfg).data = reg;
                (dma_write_cfg).inc = (0 as u32);
                (dma_write_cfg).wrap_size = (0 as u32);
                (dma_write_cfg).mask = (0 as u32);
            }
            rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
            if (rc) != 0 {
                __drm_err(((b"write spr udc cfg p2 failed - ret %d\n\0".as_ptr()) as *const u8), rc);
                break '__lbl_cleanup;
            }
            memset(((reg) as *mut core::ffi::c_void), (0 as i32), UDC_LENGTH);
            {
                i = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((((3 as i32)) as u32)))) { break '__kf_loop_2; }
                    line = (0 as u32);
                    index__1 = ((i).wrapping_mul((((512 as i32)) as u32)));
                    line_cnt = (((((*((((&raw mut (lines))) as *mut u32)).wrapping_offset((i) as isize))).wrapping_add((((1 as i32)) as u32)))) >> (((1 as i32)) as u32));
                    if ((line_cnt) > ((((128 as i32)) as u32))) {
                        __drm_err(((b"invalid UDC line_cnt %u for region %u\n\0".as_ptr()) as *const u8), line_cnt, i);
                        break '__lbl_cleanup;
                    }
                    if ((i) == ((0 as u32))) {
                        j = (((256 as i32)) as u32);
                    } else {
                        if ((i) == ((((1 as i32)) as u32))) {
                            j = (0 as u32);
                        } else {
                            j = (((128 as i32)) as u32);
                        }
                    }
                    {
                        line = (0 as u32);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = line; let __nv = (__old).wrapping_add(1); line = __nv; __old }; }
                            if !(((line) < (line_cnt))) { break '__kf_loop_3; }
                            (*(reg).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (((((((((((((*((((&raw mut (*(payload)).cfg2)) as *mut u16)).wrapping_offset((index__1) as isize))) as i32)) & ((255 as i32)))) | ((((((((*((((&raw mut (*(payload)).cfg2)) as *mut u16)).wrapping_offset((((index__1).wrapping_add((((1 as i32)) as u32)))) as isize))) as i32)) & ((255 as i32)))) << (((8 as i32)) as u32))))) | ((((((((*((((&raw mut (*(payload)).cfg2)) as *mut u16)).wrapping_offset((((index__1).wrapping_add((((2 as i32)) as u32)))) as isize))) as i32)) & ((255 as i32)))) << (((16 as i32)) as u32))))) | ((((((((*((((&raw mut (*(payload)).cfg2)) as *mut u16)).wrapping_offset((((index__1).wrapping_add((((3 as i32)) as u32)))) as isize))) as i32)) & ((255 as i32)))) << (((24 as i32)) as u32))))) as u32);
                            { let __old = index__1; let __nv = __old.wrapping_add((((4 as i32)) as u32)); index__1 = __nv; __nv };
                        }
                    }
                }
            }
            reg_off = ((base_off).wrapping_add((((340 as i32)) as u32)));
            {
                (dma_write_cfg).ops = (((3 as i32)) as u32);
                (dma_write_cfg).blk_offset = reg_off;
                (dma_write_cfg).data_size = ((UDC_LENGTH) as u32);
                (dma_write_cfg).data = reg;
                (dma_write_cfg).inc = (0 as u32);
                (dma_write_cfg).wrap_size = (0 as u32);
                (dma_write_cfg).mask = (0 as u32);
            }
            rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
            if (rc) != 0 {
                __drm_err(((b"write spr udc cfg p3 failed - L%d\t ret %d\n\0".as_ptr()) as *const u8), i, rc);
                break '__lbl_cleanup;
            }
            (*(reg).wrapping_offset(((0 as i32)) as isize)) = (((33554432 as i32)) as u32);
        }
        reg_off = ((base_off).wrapping_add((((4 as i32)) as u32)));
        {
            (dma_write_cfg).ops = (((5 as i32)) as u32);
            (dma_write_cfg).blk_offset = reg_off;
            (dma_write_cfg).data_size = (((4u64)) as u32);
            (dma_write_cfg).data = reg;
            (dma_write_cfg).inc = (0 as u32);
            (dma_write_cfg).wrap_size = (0 as u32);
            (dma_write_cfg).mask = (((!((33554432 as i32)))) as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
        if (rc) != 0 {
            __drm_err(((b"write spr udc config failed ret %d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_cleanup;
        }
        {
            memset((((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
            (kick_off).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
            (kick_off).dma_buf = (dma_write_cfg).dma_buf;
            (kick_off).op = (((1 as i32)) as u32);
            (kick_off).dma_type = (0 as u32);
            (kick_off).queue_select = (0 as u32);
            (kick_off).trigger_mode = (0 as u32);
            (kick_off).feature = (((13 as i32)) as u32);
        }
        rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
        if (rc) != 0 {
            __drm_err(((b"failed to kick off ret %d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_cleanup;
        }
        if disable {
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_spr_udc_cfgv2\0".as_ptr()) as *const u8), (6419 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (0 as i32), (3235823343 as u32));
        } else {
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_spr_udc_cfgv2\0".as_ptr()) as *const u8), (6421 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (1 as i32), (3235823343 as u32));
        }
    } // label: cleanup
    kvfree(((reg) as *const core::ffi::c_void));
}

// source line 6427
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_spr_pu_config(mut ctx: *mut sde_hw_dspp, mut roi_list: *mut msm_roi_list, mut dma_ops: *mut sde_hw_reg_dma_ops, mut buffer: *mut sde_reg_dma_buffer) -> i32 {
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut reg_off: u32 = 0 as u32;
    let mut base_off: u32 = 0 as u32;
    let mut reg: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    base_off = ((((*(ctx)).hw).blk_off).wrapping_add(((*((*((*(ctx)).cap)).sblk)).spr).base));
    {
        memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
        (dma_write_cfg).blk = (2147483648 as u32);
        (dma_write_cfg).feature = (((14 as i32)) as u32);
        (dma_write_cfg).dma_buf = buffer;
    }
    {
        (dma_write_cfg).ops = (0 as u32);
        (dma_write_cfg).blk_offset = (0 as u32);
        (dma_write_cfg).data_size = (0 as u32);
        (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"spr pu write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return rc;
    }
    if ((!(roi_list).is_null()) && (((((((*((((&raw mut (*(roi_list)).spr_roi)) as *mut drm_clip_rect)).wrapping_offset(((0 as i32)) as isize))).y2) as i32)) != (((((*((((&raw mut (*(roi_list)).roi)) as *mut drm_clip_rect)).wrapping_offset(((0 as i32)) as isize))).y2) as i32))))) {
        reg = (((536870912 as u64)) as u32);
    }
    reg_off = ((base_off).wrapping_add((((4 as i32)) as u32)));
    {
        (dma_write_cfg).ops = (((5 as i32)) as u32);
        (dma_write_cfg).blk_offset = reg_off;
        (dma_write_cfg).data_size = (((4u64)) as u32);
        (dma_write_cfg).data = (((&raw mut (reg))) as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (3758096383 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"write pu config failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return rc;
    }
    return rc;
}

// source line 6462
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_spr_pu_common(mut ctx: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut roi_list: *mut msm_roi_list, mut dma_ops: *mut sde_hw_reg_dma_ops, mut buffer: *mut sde_reg_dma_buffer) -> i32 {
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut reg: u32 = 0 as u32;
    let mut reg_off: u32 = 0 as u32;
    let mut base_off: u32 = 0 as u32;
    let mut rc: i32 = (0 as i32);
    if (!(!(roi_list).is_null())) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"invalid payload of pu rects\n\0".as_ptr()) as *const u8));
        reg = (0 as u32);
    } else {
        roi_list = (((*(hw_cfg)).payload) as *mut msm_roi_list);
        if (((*(roi_list)).num_rects) > ((((1 as i32)) as u32))) {
            __drm_err(((b"multiple pu regions not supported with spr\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if ((((((((((*((((&raw mut (*(roi_list)).spr_roi)) as *mut drm_clip_rect)).wrapping_offset(((0 as i32)) as isize))).x2) as i32)).wrapping_sub(((((*((((&raw mut (*(roi_list)).spr_roi)) as *mut drm_clip_rect)).wrapping_offset(((0 as i32)) as isize))).x1) as i32)))) as u32)) != ((*(hw_cfg)).panel_width)) {
            __drm_err(((b"pu region not full width %d\n\0".as_ptr()) as *const u8), ((((((*((((&raw mut (*(roi_list)).spr_roi)) as *mut drm_clip_rect)).wrapping_offset(((0 as i32)) as isize))).x2) as i32)).wrapping_sub(((((*((((&raw mut (*(roi_list)).spr_roi)) as *mut drm_clip_rect)).wrapping_offset(((0 as i32)) as isize))).x1) as i32))));
            return ((22 as i32)).wrapping_neg();
        }
        reg = ((((((((((*((((&raw mut (*(roi_list)).spr_roi)) as *mut drm_clip_rect)).wrapping_offset(((0 as i32)) as isize))).x1) as u64)) & ((65535 as u64)))) | (((((((((*((((&raw mut (*(roi_list)).spr_roi)) as *mut drm_clip_rect)).wrapping_offset(((0 as i32)) as isize))).y1) as u64)) & ((65535 as u64)))) << (((16 as i32)) as u32))))) as u32);
    }
    {
        memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
        (dma_write_cfg).blk = (2147483648 as u32);
        (dma_write_cfg).feature = (((14 as i32)) as u32);
        (dma_write_cfg).dma_buf = buffer;
    }
    {
        (dma_write_cfg).ops = (0 as u32);
        (dma_write_cfg).blk_offset = (0 as u32);
        (dma_write_cfg).data_size = (0 as u32);
        (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"spr write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return rc;
    }
    base_off = ((((*(ctx)).hw).blk_off).wrapping_add(((*((*((*(ctx)).cap)).sblk)).spr).base));
    reg_off = ((base_off).wrapping_add((((32 as i32)) as u32)));
    {
        (dma_write_cfg).ops = (((1 as i32)) as u32);
        (dma_write_cfg).blk_offset = reg_off;
        (dma_write_cfg).data_size = (((4u64)) as u32);
        (dma_write_cfg).data = (((&raw mut (reg))) as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"write pu config failed ret %d\n\0".as_ptr()) as *const u8), rc);
    }
    return rc;
}

// source line 6511
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_spr_pu_cfgv1(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut kick_off: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut buffer: *mut sde_reg_dma_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_reg_dma_buffer);
    let mut roi_list: *mut msm_roi_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_roi_list);
    let mut rc: i32 = (0 as i32);
    rc = reg_dma_dspp_check(ctx, cfg, (((14 as i32)) as u32));
    if (rc) != 0 {
        return;
    }
    buffer = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((14 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
    dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        return;
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_spr_pu_cfgv1\0".as_ptr()) as *const u8), (6529 as i32), ((-1i128) as i32), (4369 as i32), (3235823343 as u32));
    (((*(dma_ops)).reset_reg_dma_buf).unwrap_unchecked())(buffer);
    if ((!((*(hw_cfg)).payload).is_null()) && ((((((*(hw_cfg)).len) as u64)) == ((72u64))))) {
        roi_list = (((*(hw_cfg)).payload) as *mut msm_roi_list);
    }
    rc = reg_dmav1_setup_spr_pu_common(ctx, ((cfg) as *mut sde_hw_cp_cfg), roi_list, dma_ops, buffer);
    if (rc) != 0 {
        return;
    }
    {
        memset((((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
        (kick_off).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
        (kick_off).dma_buf = buffer;
        (kick_off).op = (((1 as i32)) as u32);
        (kick_off).dma_type = (0 as u32);
        (kick_off).queue_select = (0 as u32);
        (kick_off).trigger_mode = (0 as u32);
        (kick_off).feature = (((14 as i32)) as u32);
    }
    rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
    if (rc) != 0 {
        __drm_err(((b"failed to kick off ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_spr_pu_cfgv1\0".as_ptr()) as *const u8), (6547 as i32), ((-1i128) as i32), (8738 as i32), (3235823343 as u32));
}

// source line 6550
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_spr_pu_cfgv2(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut kick_off: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut buffer: *mut sde_reg_dma_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_reg_dma_buffer);
    let mut roi_list: *mut msm_roi_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_roi_list);
    let mut rc: i32 = reg_dma_dspp_check(ctx, cfg, (((14 as i32)) as u32));
    if (rc) != 0 {
        return;
    }
    buffer = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((14 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
    dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        return;
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_spr_pu_cfgv2\0".as_ptr()) as *const u8), (6568 as i32), ((-1i128) as i32), (4369 as i32), (3235823343 as u32));
    (((*(dma_ops)).reset_reg_dma_buf).unwrap_unchecked())(buffer);
    if ((!((*(hw_cfg)).payload).is_null()) && ((((((*(hw_cfg)).len) as u64)) == ((72u64))))) {
        roi_list = (((*(hw_cfg)).payload) as *mut msm_roi_list);
    }
    rc = reg_dmav1_setup_spr_pu_common(ctx, ((cfg) as *mut sde_hw_cp_cfg), roi_list, dma_ops, buffer);
    if (rc) != 0 {
        return;
    }
    rc = reg_dmav1_setup_spr_pu_config(ctx, roi_list, dma_ops, buffer);
    if (rc) != 0 {
        return;
    }
    if (((*(ctx)).spr_cfg_18_default) != ((0 as u32))) {
        let mut reg: u32 = (*(ctx)).spr_cfg_18_default;
        if ((!(roi_list).is_null()) && (((((((*((((&raw mut (*(roi_list)).spr_roi)) as *mut drm_clip_rect)).wrapping_offset(((0 as i32)) as isize))).y1) as i32)) != ((0 as i32))))) {
            { let __old = reg; let __nv = (__old & ((4294967292 as u32))); reg = __nv; __nv };
        }
        if ((!(roi_list).is_null()) && (((((((*((((&raw mut (*(roi_list)).spr_roi)) as *mut drm_clip_rect)).wrapping_offset(((0 as i32)) as isize))).y2) as u32)) != ((*(hw_cfg)).panel_height)))) {
            { let __old = reg; let __nv = (__old & ((4294967247 as u32))); reg = __nv; __nv };
        }
        sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(ctx)).cap)).sblk)).spr).base).wrapping_add((((124 as i32)) as u32))), reg, ((b"ctx->cap->sblk->spr.base + 0x7C\0".as_ptr()) as *const u8));
    }
    {
        memset((((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
        (kick_off).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
        (kick_off).dma_buf = buffer;
        (kick_off).op = (((1 as i32)) as u32);
        (kick_off).dma_type = (0 as u32);
        (kick_off).queue_select = (0 as u32);
        (kick_off).trigger_mode = (0 as u32);
        (kick_off).feature = (((14 as i32)) as u32);
    }
    rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
    if (rc) != 0 {
        __drm_err(((b"failed to kick off ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_spr_pu_cfgv2\0".as_ptr()) as *const u8), (6603 as i32), ((-1i128) as i32), (8738 as i32), (3235823343 as u32));
}

// source line 6606
unsafe extern "C" fn reg_dma_demura_off(mut ctx: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg) {
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut kick_off: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    let mut demura_base: u32 = ((*((*((*(ctx)).cap)).sblk)).demura).base;
    let mut op_mode: u32 = (0 as u32);
    let mut rc: i32 = 0 as i32;
    dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        return;
    }
    (((*(dma_ops)).reset_reg_dma_buf).unwrap_unchecked())((*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((20 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)));
    {
        memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
        (dma_write_cfg).blk = (2147483648 as u32);
        (dma_write_cfg).feature = (((20 as i32)) as u32);
        (dma_write_cfg).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((20 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
    }
    {
        (dma_write_cfg).ops = (0 as u32);
        (dma_write_cfg).blk_offset = (0 as u32);
        (dma_write_cfg).data_size = (0 as u32);
        (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    {
        (dma_write_cfg).ops = (((1 as i32)) as u32);
        (dma_write_cfg).blk_offset = ((((((*(ctx)).hw).blk_off).wrapping_add(demura_base))).wrapping_add((((4 as i32)) as u32)));
        (dma_write_cfg).data_size = (((4u64)) as u32);
        (dma_write_cfg).data = (((&raw mut (op_mode))) as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"off(0x4): REG_SINGLE_WRITE failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dma_demura_off\0".as_ptr()) as *const u8), (6639 as i32), ((-1i128) as i32), (4369 as i32), (3235823343 as u32));
    {
        memset((((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
        (kick_off).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
        (kick_off).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((20 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
        (kick_off).op = (((1 as i32)) as u32);
        (kick_off).dma_type = (0 as u32);
        (kick_off).queue_select = (0 as u32);
        (kick_off).trigger_mode = (0 as u32);
        (kick_off).feature = (((20 as i32)) as u32);
    }
    rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
    if (rc) != 0 {
        __drm_err(((b"failed to kick off ret %d\n\0".as_ptr()) as *const u8), rc);
    }
}

// source line 6650
unsafe extern "C" fn __reg_dmav1_setup_demurav1_cfg0_c_params_cmn(mut dma_write_cfg: *mut sde_reg_dma_setup_ops_cfg, mut dma_ops: *mut sde_hw_reg_dma_ops, mut p: *mut u64, mut len: u32, mut temp: *mut u32, mut comp_index: u32, mut demura_base: u32) -> i32 {
    let mut i: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    i = ((((((((((comp_index) & ((((3 as i32)) as u32)))) << (((28 as i32)) as u32))) as u64)) | ((2147483648 as u64)))) as u32);
    {
        ((*(dma_write_cfg))).ops = (((1 as i32)) as u32);
        ((*(dma_write_cfg))).blk_offset = ((demura_base).wrapping_add((((104 as i32)) as u32)));
        ((*(dma_write_cfg))).data_size = (((4u64)) as u32);
        ((*(dma_write_cfg))).data = (((&raw mut (i))) as *mut u32);
        ((*(dma_write_cfg))).inc = (0 as u32);
        ((*(dma_write_cfg))).wrap_size = (0 as u32);
        ((*(dma_write_cfg))).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
    if (rc) != 0 {
        __drm_err(((b"0x68: REG_SINGLE_WRITE failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return rc;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (len))) { break '__kf_loop_1; }
            (*(temp).wrapping_offset((((i).wrapping_mul((((2 as i32)) as u32)))) as isize)) = (((((*(p).wrapping_offset((i) as isize))) & ((4294967295 as u64)))) as u32);
            (*(temp).wrapping_offset((((((i).wrapping_mul((((2 as i32)) as u32)))).wrapping_add((((1 as i32)) as u32)))) as isize)) = (((((((*(p).wrapping_offset((i) as isize))) & ((4393751543808 as u64)))) >> (((32 as i32)) as u32))) as u32);
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"0x6c: index %d value %x\n\0".as_ptr()) as *const u8), ((i).wrapping_mul((((2 as i32)) as u32))), (*(temp).wrapping_offset((((i).wrapping_mul((((2 as i32)) as u32)))) as isize)));
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"0x6c: index %d value %x\n\0".as_ptr()) as *const u8), ((((i).wrapping_mul((((2 as i32)) as u32)))).wrapping_add((((1 as i32)) as u32))), (*(temp).wrapping_offset((((((i).wrapping_mul((((2 as i32)) as u32)))).wrapping_add((((1 as i32)) as u32)))) as isize)));
        }
    }
    {
        ((*(dma_write_cfg))).ops = (((3 as i32)) as u32);
        ((*(dma_write_cfg))).blk_offset = ((demura_base).wrapping_add((((108 as i32)) as u32)));
        ((*(dma_write_cfg))).data_size = (((((8u64)).wrapping_mul(((len) as u64)))) as u32);
        ((*(dma_write_cfg))).data = temp;
        ((*(dma_write_cfg))).inc = (0 as u32);
        ((*(dma_write_cfg))).wrap_size = (0 as u32);
        ((*(dma_write_cfg))).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
    if (rc) != 0 {
        __drm_err(((b"0x6c: REG_BLK_WRITE_INC failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return rc;
    }
    return rc;
}

// source line 6686
unsafe extern "C" fn __reg_dmav1_setup_demurav1_cfg0_c_params(mut dma_write_cfg: *mut sde_reg_dma_setup_ops_cfg, mut dcfg: *mut drm_msm_dem_cfg, mut dma_ops: *mut sde_hw_reg_dma_ops, mut temp: *mut u32, mut temp_sz: u32, mut comp_index: u32, mut demura_base: u32) -> i32 {
    let mut len: u32 = 0 as u32;
    let mut p: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut rc: i32 = 0 as i32;
    if ((((((temp_sz) as u64)) < ((2048 as u64)))) || (((comp_index) > ((((2 as i32)) as u32))))) {
        __drm_err(((b"exp sz %zd act sz %d comp index %d\n\0".as_ptr()) as *const u8), (2048 as u64), temp_sz, comp_index);
        return ((22 as i32)).wrapping_neg();
    }
    memset(((temp) as *mut core::ffi::c_void), (0 as i32), (2048 as u64));
    if ((comp_index) == ((0 as u32))) {
        len = (((((1 as i32)) << (((*(dcfg)).c0_depth) as u32))) as u32);
        p = (((&raw mut (*(dcfg)).cfg0_param2_c0)) as *mut u64);
    } else {
        if ((comp_index) == ((((1 as i32)) as u32))) {
            len = (((((1 as i32)) << (((*(dcfg)).c1_depth) as u32))) as u32);
            p = (((&raw mut (*(dcfg)).cfg0_param2_c1)) as *mut u64);
        } else {
            len = (((((1 as i32)) << (((*(dcfg)).c2_depth) as u32))) as u32);
            p = (((&raw mut (*(dcfg)).cfg0_param2_c2)) as *mut u64);
        }
    }
    if (((!((len) != 0))) || (((len) > ((((256 as i32)) as u32))))) {
        __drm_err(((b"invalid len %d Max 256\n\0".as_ptr()) as *const u8), len);
        return ((22 as i32)).wrapping_neg();
    }
    rc = __reg_dmav1_setup_demurav1_cfg0_c_params_cmn(dma_write_cfg, dma_ops, p, len, temp, comp_index, demura_base);
    return rc;
}

// source line 6726
unsafe extern "C" fn __get_offset_idx(mut idx: u32, mut depth: u32) -> u32 {
    let mut offset: u32 = 0 as u32;
    if ((((((((depth) > ((((8 as i32)) as u32)))) || (((idx) > ((((3 as i32)) as u32)))))) || (((((depth) == ((((8 as i32)) as u32)))) && (((idx) > ((0 as u32)))))))) || (((((depth) == ((((7 as i32)) as u32)))) && (((idx) > ((((1 as i32)) as u32))))))) {
        __drm_err(((b"invalid depth %d index %d\n\0".as_ptr()) as *const u8), depth, idx);
        return (0 as u32);
    }
    offset = (((((((1 as i32)) << ((depth) as u32))) as u32)).wrapping_mul(idx));
    if ((((offset).wrapping_add((((((1 as i32)) << ((depth) as u32))) as u32)))) > ((((256 as i32)) as u32))) {
        __drm_err(((b"invalid offset %d end %d > 256\n\0".as_ptr()) as *const u8), offset, ((offset).wrapping_add((((((1 as i32)) << ((depth) as u32))) as u32))));
        return (0 as u32);
    }
    offset = ((((((offset) << (((16 as i32)) as u32))) | (((offset) << (((8 as i32)) as u32))))) | (offset));
    return offset;
}

// source line 6745
unsafe extern "C" fn __reg_dmav1_setup_demurav1_cfg0(mut ctx: *mut sde_hw_dspp, mut dcfg: *mut drm_msm_dem_cfg, mut dma_write_cfg: *mut sde_reg_dma_setup_ops_cfg, mut dma_ops: *mut sde_hw_reg_dma_ops, mut hw_cfg: *mut sde_hw_cp_cfg, mut cfg0_param0_mask: u32, mut cfg1_param0_mask: u32) -> i32 {
    let mut temp: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut i: u32 = 0 as u32;
    let mut p: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut shift: u32 = 0 as u32;
    let mut width: u32 = 0 as u32;
    let mut codebook_offset: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut demura_base: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_quit: {
        temp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        p = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        demura_base = ((((*((*((*(ctx)).cap)).sblk)).demura).base).wrapping_add(((*(ctx)).hw).blk_off));
        if (!(((*(dcfg)).cfg0_en) != 0)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"dcfg->cfg0_en is disabled\n\0".as_ptr()) as *const u8));
            return (0 as i32);
        }
        temp = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((8560u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((8560u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut u32);
        if (!(!(temp).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = __old.wrapping_add((((2 as i32)) as u32)); i = __nv; __nv }; }
                if !(((((i) as u64)) < ((8 as u64)))) { break '__kf_loop_1; }
                (*(temp).wrapping_offset((((i) >> (((1 as i32)) as u32))) as isize)) = (((((((((*((((&raw mut (*(dcfg)).cfg01_param0)) as *mut u32)).wrapping_offset((i) as isize))) as u64)) & ((((((1 as u64)) << ((cfg1_param0_mask) as u32))).wrapping_sub((((1 as i32)) as u64)))))) | ((((((((*((((&raw mut (*(dcfg)).cfg01_param0)) as *mut u32)).wrapping_offset((((i).wrapping_add((((1 as i32)) as u32)))) as isize))) as u64)) & ((((((1 as u64)) << ((cfg1_param0_mask) as u32))).wrapping_sub((((1 as i32)) as u64)))))) << (((16 as i32)) as u32))))) as u32);
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"0x1c: index %d value %x\n\0".as_ptr()) as *const u8), ((i) >> (((1 as i32)) as u32)), (*(temp).wrapping_offset((((i) >> (((1 as i32)) as u32))) as isize)));
            }
        }
        {
            ((*(dma_write_cfg))).ops = (((2 as i32)) as u32);
            ((*(dma_write_cfg))).blk_offset = ((demura_base).wrapping_add((((28 as i32)) as u32)));
            ((*(dma_write_cfg))).data_size = (((16 as u64)) as u32);
            ((*(dma_write_cfg))).data = temp;
            ((*(dma_write_cfg))).inc = (0 as u32);
            ((*(dma_write_cfg))).wrap_size = (0 as u32);
            ((*(dma_write_cfg))).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
        if (rc) != 0 {
            __drm_err(((b"0x1c: write err %d len %zd buffer index %d\n\0".as_ptr()) as *const u8), rc, (16 as u64), (*((*(dma_write_cfg)).dma_buf)).index);
            break '__lbl_quit;
        }
        memset(((temp) as *mut core::ffi::c_void), (0 as i32), (32 as u64));
        {
            i = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ((8 as u64)))) { break '__kf_loop_2; }
                p = (if ((i) < ((((4 as i32)) as u32))) { ((((temp).wrapping_offset(((0 as i32)) as isize))) as *mut u32) } else { ((((temp).wrapping_offset(((1 as i32)) as isize))) as *mut u32) });
                shift = { let __a: u32 = (((((8 as i32)) as u32)).wrapping_mul(i)); let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
                { let __lp = (p) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((((*((((&raw mut (*(dcfg)).cfg0_param1)) as *mut u32)).wrapping_offset((i) as isize))) & ((((63 as i32)) as u32)))) as u64)) & ((63 as u64)))) << ((shift) as u32))) as u32))); *__lp = __nv; __nv };
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"0xc: index %d value %x val %x shift %d\n\0".as_ptr()) as *const u8), i, (*(p)), (((*((((&raw mut (*(dcfg)).cfg0_param1)) as *mut u32)).wrapping_offset((i) as isize))) & ((((63 as i32)) as u32))), shift);
            }
        }
        {
            ((*(dma_write_cfg))).ops = (((2 as i32)) as u32);
            ((*(dma_write_cfg))).blk_offset = ((demura_base).wrapping_add((((12 as i32)) as u32)));
            ((*(dma_write_cfg))).data_size = (((8 as u64)) as u32);
            ((*(dma_write_cfg))).data = temp;
            ((*(dma_write_cfg))).inc = (0 as u32);
            ((*(dma_write_cfg))).wrap_size = (0 as u32);
            ((*(dma_write_cfg))).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
        if (rc) != 0 {
            __drm_err(((b"0xc: write err %d len %zd buffer index %d\n\0".as_ptr()) as *const u8), rc, (8 as u64), (*((*(dma_write_cfg)).dma_buf)).index);
            break '__lbl_quit;
        }
        memset(((temp) as *mut core::ffi::c_void), (0 as i32), (32 as u64));
        {
            i = (0 as u32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ((8 as u64)))) { break '__kf_loop_3; }
                (*(temp).wrapping_offset((i) as isize)) = (((((((*((((&raw mut (*(dcfg)).cfg0_param0)) as *mut u32)).wrapping_offset((i) as isize))) as u64)) & ((((((1 as u64)) << ((cfg0_param0_mask) as u32))).wrapping_sub((((1 as i32)) as u64)))))) as u32);
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"0x2c: index %d value %x\n\0".as_ptr()) as *const u8), i, (*((((&raw mut (*(dcfg)).cfg0_param0)) as *mut u32)).wrapping_offset((i) as isize)));
            }
        }
        {
            ((*(dma_write_cfg))).ops = (((2 as i32)) as u32);
            ((*(dma_write_cfg))).blk_offset = ((demura_base).wrapping_add((((44 as i32)) as u32)));
            ((*(dma_write_cfg))).data_size = (((32 as u64)) as u32);
            ((*(dma_write_cfg))).data = temp;
            ((*(dma_write_cfg))).inc = (0 as u32);
            ((*(dma_write_cfg))).wrap_size = (0 as u32);
            ((*(dma_write_cfg))).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
        if (rc) != 0 {
            __drm_err(((b"0x2c: write err %d len %zd buf idx %d\n\0".as_ptr()) as *const u8), rc, (32 as u64), (*((*(dma_write_cfg)).dma_buf)).index);
            break '__lbl_quit;
        }
        shift = (0 as u32);
        memset(((temp) as *mut core::ffi::c_void), (0 as i32), (24 as u64));
        {
            i = (0 as u32);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = __old.wrapping_add((((4 as i32)) as u32)); i = __nv; __nv }; }
                if !(((((i) as u64)) < ((8 as u64)))) { break '__kf_loop_4; }
                (*(temp).wrapping_offset((shift) as isize)) = (((((((((((((*((((&raw mut (*(dcfg)).cfg0_param3_c0)) as *mut u32)).wrapping_offset((i) as isize))) as u64)) & ((255 as u64)))) | ((((((*((((&raw mut (*(dcfg)).cfg0_param3_c0)) as *mut u32)).wrapping_offset((((i).wrapping_add((((1 as i32)) as u32)))) as isize))) as u64)) & ((65280 as u64)))))) | ((((((*((((&raw mut (*(dcfg)).cfg0_param3_c0)) as *mut u32)).wrapping_offset((((i).wrapping_add((((2 as i32)) as u32)))) as isize))) as u64)) & ((16711680 as u64)))))) | ((((((*((((&raw mut (*(dcfg)).cfg0_param3_c0)) as *mut u32)).wrapping_offset((((i).wrapping_add((((3 as i32)) as u32)))) as isize))) as u64)) & ((2139095040 as u64)))))) as u32);
                (*(temp).wrapping_offset((((shift).wrapping_add((((2 as i32)) as u32)))) as isize)) = (((((((((((((*((((&raw mut (*(dcfg)).cfg0_param3_c1)) as *mut u32)).wrapping_offset((i) as isize))) as u64)) & ((255 as u64)))) | ((((((*((((&raw mut (*(dcfg)).cfg0_param3_c1)) as *mut u32)).wrapping_offset((((i).wrapping_add((((1 as i32)) as u32)))) as isize))) as u64)) & ((65280 as u64)))))) | ((((((*((((&raw mut (*(dcfg)).cfg0_param3_c1)) as *mut u32)).wrapping_offset((((i).wrapping_add((((2 as i32)) as u32)))) as isize))) as u64)) & ((16711680 as u64)))))) | ((((((*((((&raw mut (*(dcfg)).cfg0_param3_c1)) as *mut u32)).wrapping_offset((((i).wrapping_add((((3 as i32)) as u32)))) as isize))) as u64)) & ((2139095040 as u64)))))) as u32);
                (*(temp).wrapping_offset((((shift).wrapping_add((((4 as i32)) as u32)))) as isize)) = (((((((((((((*((((&raw mut (*(dcfg)).cfg0_param3_c2)) as *mut u32)).wrapping_offset((i) as isize))) as u64)) & ((255 as u64)))) | ((((((*((((&raw mut (*(dcfg)).cfg0_param3_c2)) as *mut u32)).wrapping_offset((((i).wrapping_add((((1 as i32)) as u32)))) as isize))) as u64)) & ((65280 as u64)))))) | ((((((*((((&raw mut (*(dcfg)).cfg0_param3_c2)) as *mut u32)).wrapping_offset((((i).wrapping_add((((2 as i32)) as u32)))) as isize))) as u64)) & ((16711680 as u64)))))) | ((((((*((((&raw mut (*(dcfg)).cfg0_param3_c2)) as *mut u32)).wrapping_offset((((i).wrapping_add((((3 as i32)) as u32)))) as isize))) as u64)) & ((2139095040 as u64)))))) as u32);
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"0xb0: index %d value %x\n\0".as_ptr()) as *const u8), shift, (*(temp).wrapping_offset((shift) as isize)));
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"0xb0: index %d value %x\n\0".as_ptr()) as *const u8), ((shift).wrapping_add((((2 as i32)) as u32))), (*(temp).wrapping_offset((((shift).wrapping_add((((2 as i32)) as u32)))) as isize)));
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"0xb0: index %d value %x\n\0".as_ptr()) as *const u8), ((shift).wrapping_add((((4 as i32)) as u32))), (*(temp).wrapping_offset((((shift).wrapping_add((((4 as i32)) as u32)))) as isize)));
                { let __old = shift; let __nv = (__old).wrapping_add(1); shift = __nv; __old };
            }
        }
        {
            ((*(dma_write_cfg))).ops = (((2 as i32)) as u32);
            ((*(dma_write_cfg))).blk_offset = ((demura_base).wrapping_add((((176 as i32)) as u32)));
            ((*(dma_write_cfg))).data_size = (((24 as u64)) as u32);
            ((*(dma_write_cfg))).data = temp;
            ((*(dma_write_cfg))).inc = (0 as u32);
            ((*(dma_write_cfg))).wrap_size = (0 as u32);
            ((*(dma_write_cfg))).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
        if (rc) != 0 {
            __drm_err(((b"0xb0: write err %d len %zd buffer index %d\n\0".as_ptr()) as *const u8), rc, (24 as u64), (*((*(dma_write_cfg)).dma_buf)).index);
            break '__lbl_quit;
        }
        {
            i = (0 as u32);
            let mut __kf_first_5: bool = true;
            '__kf_loop_5: loop {
                if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) < ((((3 as i32)) as u32)))) && ((!(((((*(dcfg)).flags) & ((((16 as i32)) as u64)))) != 0))))) { break '__kf_loop_5; }
                rc = __reg_dmav1_setup_demurav1_cfg0_c_params(dma_write_cfg, dcfg, dma_ops, temp, (((8560u64)) as u32), i, demura_base);
                if (rc) != 0 {
                    break '__lbl_quit;
                }
            }
        }
        if (!(((((*(dcfg)).flags) & ((((16 as i32)) as u64)))) != 0)) {
            (*(dcfg)).cfg0_param2_idx = (0 as u32);
        }
        codebook_offset = __get_offset_idx((*(dcfg)).cfg0_param2_idx, (*(dcfg)).c0_depth);
        {
            ((*(dma_write_cfg))).ops = (((1 as i32)) as u32);
            ((*(dma_write_cfg))).blk_offset = ((demura_base).wrapping_add((((112 as i32)) as u32)));
            ((*(dma_write_cfg))).data_size = (((4u64)) as u32);
            ((*(dma_write_cfg))).data = (((&raw mut (codebook_offset))) as *mut u32);
            ((*(dma_write_cfg))).inc = (0 as u32);
            ((*(dma_write_cfg))).wrap_size = (0 as u32);
            ((*(dma_write_cfg))).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
        if (rc) != 0 {
            __drm_err(((b"0x70: REG_SINGLE_WRITE err %d len %zd buf idx %d\n\0".as_ptr()) as *const u8), rc, (4u64), (*((*(dma_write_cfg)).dma_buf)).index);
            break '__lbl_quit;
        }
        width = (((*(hw_cfg)).panel_width) >> (((if ((((*(dcfg)).flags) & ((((2 as i32)) as u64)))) != 0 { (2 as i32) } else { (1 as i32) })) as u32));
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"0x80: value %x\n\0".as_ptr()) as *const u8), width);
        {
            ((*(dma_write_cfg))).ops = (((1 as i32)) as u32);
            ((*(dma_write_cfg))).blk_offset = ((demura_base).wrapping_add((((128 as i32)) as u32)));
            ((*(dma_write_cfg))).data_size = (((4u64)) as u32);
            ((*(dma_write_cfg))).data = (((&raw mut (width))) as *mut u32);
            ((*(dma_write_cfg))).inc = (0 as u32);
            ((*(dma_write_cfg))).wrap_size = (0 as u32);
            ((*(dma_write_cfg))).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
        if (rc) != 0 {
            __drm_err(((b"0x80: REG_SINGLE_WRITE err %d len %zd buf idx %d\n\0".as_ptr()) as *const u8), rc, (4u64), (*((*(dma_write_cfg)).dma_buf)).index);
            break '__lbl_quit;
        }
        i = (((1024 as i32)) as u32);
        {
            ((*(dma_write_cfg))).ops = (((1 as i32)) as u32);
            ((*(dma_write_cfg))).blk_offset = ((demura_base).wrapping_add((((224 as i32)) as u32)));
            ((*(dma_write_cfg))).data_size = (((4u64)) as u32);
            ((*(dma_write_cfg))).data = (((&raw mut (i))) as *mut u32);
            ((*(dma_write_cfg))).inc = (0 as u32);
            ((*(dma_write_cfg))).wrap_size = (0 as u32);
            ((*(dma_write_cfg))).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
        if (rc) != 0 {
            __drm_err(((b"0xe0: REG_SINGLE_WRITE err %d len %zd buf idx %d\n\0".as_ptr()) as *const u8), rc, (4u64), (*((*(dma_write_cfg)).dma_buf)).index);
            break '__lbl_quit;
        }
    } // label: quit
    kvfree(((temp) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 6898
unsafe extern "C" fn __reg_dmav1_setup_demurav1_cfg1(mut ctx: *mut sde_hw_dspp, mut dcfg: *mut drm_msm_dem_cfg, mut dma_write_cfg: *mut sde_reg_dma_setup_ops_cfg, mut dma_ops: *mut sde_hw_reg_dma_ops, mut hw_cfg: *mut sde_hw_cp_cfg, mut cfg1_param0_mask: u32) -> i32 {
    let mut temp: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut i: u32 = 0 as u32;
    let mut shift: u32 = 0 as u32;
    let mut cfg1_data: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut len: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut width: u32 = 0 as u32;
    let mut demura_base: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_quit: {
        cfg1_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        len = (0 as u32);
        width = (0 as u32);
        demura_base = ((((*((*((*(ctx)).cap)).sblk)).demura).base).wrapping_add(((*(ctx)).hw).blk_off));
        len = (((153 as u64)) as u32);
        cfg1_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(((((len) as u64)).wrapping_mul((4u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(((((len) as u64)).wrapping_mul((4u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut u32);
        if (!(!(cfg1_data).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"dcfg->cfg1_high_idx %d dcfg->cfg1_low_idx %d\n\0".as_ptr()) as *const u8), (*(dcfg)).cfg1_high_idx, (*(dcfg)).cfg1_low_idx);
        if (((((*(dcfg)).cfg1_high_idx) as u64)) >= ((8 as u64))) {
            (*(dcfg)).cfg1_high_idx = (((7 as u64)) as u32);
        }
        if (((((*(dcfg)).cfg1_low_idx) as u64)) >= ((8 as u64))) {
            (*(dcfg)).cfg1_low_idx = (((7 as u64)) as u32);
        }
        (*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (*(dcfg)).cfg01_param0)) as *mut u32)).wrapping_offset(((*(dcfg)).cfg1_high_idx) as isize));
        (*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut (*(dcfg)).cfg01_param0)) as *mut u32)).wrapping_offset(((*(dcfg)).cfg1_low_idx) as isize));
        if (((*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) > ((*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)))) {
            shift = (((*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))).wrapping_sub((*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))));
            i = { let __a: u32 = (((((1 as i32)) << ((cfg1_param0_mask) as u32))) as u32); let __b: u32 = shift; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        } else {
            shift = (((1 as i32)) as u32);
            i = (0 as u32);
        }
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"0x14: value %x\n\0".as_ptr()) as *const u8), i);
        {
            ((*(dma_write_cfg))).ops = (((1 as i32)) as u32);
            ((*(dma_write_cfg))).blk_offset = ((demura_base).wrapping_add((((20 as i32)) as u32)));
            ((*(dma_write_cfg))).data_size = (((4u64)) as u32);
            ((*(dma_write_cfg))).data = (((&raw mut (i))) as *mut u32);
            ((*(dma_write_cfg))).inc = (0 as u32);
            ((*(dma_write_cfg))).wrap_size = (0 as u32);
            ((*(dma_write_cfg))).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
        if (rc) != 0 {
            __drm_err(((b"0x14: REG_SINGLE_WRITE failed ret %d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_quit;
        }
        width = (*(hw_cfg)).panel_width;
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"width for LFC calculation is %d\n\0".as_ptr()) as *const u8), width);
        if (((*(hw_cfg)).panel_width) < ((*(hw_cfg)).panel_height)) {
            (*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = { let __a: u32 = (((16777216 as i32)) as u32); let __b: u32 = width; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            (*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = { let __a: u32 = (((33554432 as i32)) as u32); let __b: u32 = (*(hw_cfg)).panel_height; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        } else {
            (*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = { let __a: u32 = (((33554432 as i32)) as u32); let __b: u32 = width; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            (*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = { let __a: u32 = (((16777216 as i32)) as u32); let __b: u32 = (*(hw_cfg)).panel_height; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        }
        (*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((if ((*(dcfg)).pentile) != 0 { (((((*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u64)) | ((2147483648 as u64))) } else { (((*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u64) })) as u32);
        {
            ((*(dma_write_cfg))).ops = (((1 as i32)) as u32);
            ((*(dma_write_cfg))).blk_offset = ((demura_base).wrapping_add((((84 as i32)) as u32)));
            ((*(dma_write_cfg))).data_size = (((4u64)) as u32);
            ((*(dma_write_cfg))).data = (((((((&raw mut (temp))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
            ((*(dma_write_cfg))).inc = (0 as u32);
            ((*(dma_write_cfg))).wrap_size = (0 as u32);
            ((*(dma_write_cfg))).mask = (0 as u32);
        }
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"0x54 value %x\n\0".as_ptr()) as *const u8), (*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
        if (rc) != 0 {
            __drm_err(((b"0x54: REG_SINGLE_WRITE ret %d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_quit;
        }
        {
            ((*(dma_write_cfg))).ops = (((1 as i32)) as u32);
            ((*(dma_write_cfg))).blk_offset = ((demura_base).wrapping_add((((92 as i32)) as u32)));
            ((*(dma_write_cfg))).data_size = (((4u64)) as u32);
            ((*(dma_write_cfg))).data = (((((((&raw mut (temp))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32);
            ((*(dma_write_cfg))).inc = (0 as u32);
            ((*(dma_write_cfg))).wrap_size = (0 as u32);
            ((*(dma_write_cfg))).mask = (0 as u32);
        }
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"0x5c value %x\n\0".as_ptr()) as *const u8), (*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
        if (rc) != 0 {
            __drm_err(((b"0x5c: REG_SINGLE_WRITE ret %d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_quit;
        }
        if ((*(dcfg)).cfg1_en) != 0 {
            (*(cfg1_data).wrapping_offset(((0 as i32)) as isize)) = (((((((((((((*((((&raw mut (*(dcfg)).cfg1_param0_c0)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u64)) & ((1023 as u64)))) | ((((((((*((((&raw mut (*(dcfg)).cfg1_param0_c1)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u64)) & ((1023 as u64)))) << (((10 as i32)) as u32))))) | ((((((((*((((&raw mut (*(dcfg)).cfg1_param0_c2)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u64)) & ((1023 as u64)))) << (((20 as i32)) as u32))))) | ((2147483648 as u64)))) as u32);
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"0x64: value %x\n\0".as_ptr()) as *const u8), (*(cfg1_data).wrapping_offset(((0 as i32)) as isize)));
            {
                i = (((1 as i32)) as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (len))) { break '__kf_loop_1; }
                    (*(cfg1_data).wrapping_offset((i) as isize)) = (((((((((((*((((&raw mut (*(dcfg)).cfg1_param0_c0)) as *mut u32)).wrapping_offset((i) as isize))) as u64)) & ((1023 as u64)))) | ((((((((*((((&raw mut (*(dcfg)).cfg1_param0_c1)) as *mut u32)).wrapping_offset((i) as isize))) as u64)) & ((1023 as u64)))) << (((10 as i32)) as u32))))) | ((((((((*((((&raw mut (*(dcfg)).cfg1_param0_c2)) as *mut u32)).wrapping_offset((i) as isize))) as u64)) & ((1023 as u64)))) << (((20 as i32)) as u32))))) as u32);
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"0x64 index %d value %x\n\0".as_ptr()) as *const u8), i, (*(cfg1_data).wrapping_offset((i) as isize)));
                }
            }
            {
                ((*(dma_write_cfg))).ops = (((3 as i32)) as u32);
                ((*(dma_write_cfg))).blk_offset = ((demura_base).wrapping_add((((100 as i32)) as u32)));
                ((*(dma_write_cfg))).data_size = ((((((len) as u64)).wrapping_mul((4u64)))) as u32);
                ((*(dma_write_cfg))).data = cfg1_data;
                ((*(dma_write_cfg))).inc = (0 as u32);
                ((*(dma_write_cfg))).wrap_size = (0 as u32);
                ((*(dma_write_cfg))).mask = (0 as u32);
            }
            rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
            if (rc) != 0 {
                __drm_err(((b"lut write failed ret %d\n\0".as_ptr()) as *const u8), rc);
                break '__lbl_quit;
            }
        }
    } // label: quit
    kvfree(((cfg1_data) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 6997
unsafe extern "C" fn __reg_dmav1_setup_demurav1_cfg3(mut ctx: *mut sde_hw_dspp, mut dcfg: *mut drm_msm_dem_cfg, mut dma_write_cfg: *mut sde_reg_dma_setup_ops_cfg, mut dma_ops: *mut sde_hw_reg_dma_ops) -> i32 {
    let mut temp: [u32; 5] = core::mem::zeroed::<[u32; 5]>();
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut demura_base: u32 = ((((*((*((*(ctx)).cap)).sblk)).demura).base).wrapping_add(((*(ctx)).hw).blk_off));
    if (!(((*(dcfg)).cfg3_en) != 0)) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"dcfg->cfg3_en is disabled\n\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    (*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((*((((&raw mut (*(dcfg)).cfg3_param0_a)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u64)) & ((1023 as u64)))) as u32);
    (*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((((*((((&raw mut (*(dcfg)).cfg3_param0_a)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as u64)) & ((1023 as u64)))) << (((16 as i32)) as u32))) as u32);
    (*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(dcfg)).cfg3_param0_a)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as u64)) & ((1023 as u64)))) as u32);
    (*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((((((((*((((&raw mut (*(dcfg)).cfg3_param0_a)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) as u64)) & ((1023 as u64)))) << (((16 as i32)) as u32))) as u32);
    (*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(dcfg)).cfg3_param0_b)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u64)) & ((2047 as u64)))) as u32);
    (*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (((((((((*((((&raw mut (*(dcfg)).cfg3_param0_b)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as u64)) & ((2047 as u64)))) << (((16 as i32)) as u32))) as u32);
    (*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(dcfg)).cfg3_param0_b)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as u64)) & ((2047 as u64)))) as u32);
    (*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = (((((((((*((((&raw mut (*(dcfg)).cfg3_param0_b)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) as u64)) & ((2047 as u64)))) << (((16 as i32)) as u32))) as u32);
    (*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((4 as i32)) as isize)) = (((((((*(dcfg)).cfg3_ab_adj) as u64)) & ((2047 as u64)))) as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((5 as u64)))) { break '__kf_loop_1; }
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"0xd0: index %i value %x\n\0".as_ptr()) as *const u8), i, (*((((&raw mut (temp))) as *mut u32)).wrapping_offset((i) as isize)));
        }
    }
    {
        ((*(dma_write_cfg))).ops = (((2 as i32)) as u32);
        ((*(dma_write_cfg))).blk_offset = ((demura_base).wrapping_add((((208 as i32)) as u32)));
        ((*(dma_write_cfg))).data_size = (((20 as u64)) as u32);
        ((*(dma_write_cfg))).data = (((&raw mut (temp))) as *mut u32);
        ((*(dma_write_cfg))).inc = (0 as u32);
        ((*(dma_write_cfg))).wrap_size = (0 as u32);
        ((*(dma_write_cfg))).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
    if (rc) != 0 {
        __drm_err(((b"0xd0: REG_BLK_WRITE_SINGLE failed ret %d\n\0".as_ptr()) as *const u8), rc);
    }
    return rc;
}

// source line 7033
unsafe extern "C" fn __reg_dmav1_setup_demurav1_cfg5(mut ctx: *mut sde_hw_dspp, mut dcfg: *mut drm_msm_dem_cfg, mut dma_write_cfg: *mut sde_reg_dma_setup_ops_cfg, mut dma_ops: *mut sde_hw_reg_dma_ops) -> i32 {
    let mut temp: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut demura_base: u32 = ((((*((*((*(ctx)).cap)).sblk)).demura).base).wrapping_add(((*(ctx)).hw).blk_off));
    if (!(((*(dcfg)).cfg5_en) != 0)) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"dcfg->cfg5_en is disabled\n\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    (*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((*((((&raw mut (*(dcfg)).cfg5_param0)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u64)) & ((1023 as u64)))) as u32);
    { let __lp = ((((((&raw mut (temp))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*((((&raw mut (*(dcfg)).cfg5_param0)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as u64)) & ((1023 as u64)))) << (((16 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    (*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(dcfg)).cfg5_param0)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as u64)) & ((1023 as u64)))) as u32);
    { let __lp = ((((((&raw mut (temp))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*((((&raw mut (*(dcfg)).cfg5_param0)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) as u64)) & ((1023 as u64)))) << (((16 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    (*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(dcfg)).cfg5_param1)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u64)) & ((2047 as u64)))) as u32);
    { let __lp = ((((((&raw mut (temp))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*((((&raw mut (*(dcfg)).cfg5_param1)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as u64)) & ((2047 as u64)))) << (((16 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    (*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(dcfg)).cfg5_param1)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as u64)) & ((2047 as u64)))) as u32);
    { let __lp = ((((((&raw mut (temp))) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*((((&raw mut (*(dcfg)).cfg5_param1)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) as u64)) & ((2047 as u64)))) << (((16 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((4 as u64)))) { break '__kf_loop_1; }
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"0xa0: index %i value %x\n\0".as_ptr()) as *const u8), i, (*((((&raw mut (temp))) as *mut u32)).wrapping_offset((i) as isize)));
        }
    }
    {
        ((*(dma_write_cfg))).ops = (((2 as i32)) as u32);
        ((*(dma_write_cfg))).blk_offset = ((demura_base).wrapping_add((((160 as i32)) as u32)));
        ((*(dma_write_cfg))).data_size = (((16 as u64)) as u32);
        ((*(dma_write_cfg))).data = (((&raw mut (temp))) as *mut u32);
        ((*(dma_write_cfg))).inc = (0 as u32);
        ((*(dma_write_cfg))).wrap_size = (0 as u32);
        ((*(dma_write_cfg))).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
    if (rc) != 0 {
        __drm_err(((b"0xa0: REG_BLK_WRITE_SINGLE failed ret %d\n\0".as_ptr()) as *const u8), rc);
    }
    return rc;
}

// source line 7068
unsafe extern "C" fn __reg_dmav1_valid_hfc_en_cfg(mut dcfg: *mut drm_msm_dem_cfg, mut hw_cfg: *mut sde_hw_cp_cfg) -> bool {
    let mut h: u32 = 0 as u32;
    let mut w: u32 = 0 as u32;
    let mut temp: u32 = 0 as u32;
    if (!(((*((((&raw mut (*(hw_cfg)).skip_planes)) as *mut sde_cp_skip_blend_plane)).wrapping_offset(((0 as i32)) as isize))).valid)) {
        { {
}
_printk(((b"\x014[drm] HFC plane not set\n\0".as_ptr()) as *const u8)) };
        return ((0 as i32)) != 0;
    }
    h = (if ((*(hw_cfg)).num_ds_enabled) != 0 { (*(hw_cfg)).panel_height } else { (*(hw_cfg)).displayv });
    w = (*(hw_cfg)).panel_width;
    temp = { let __a: u32 = (*(hw_cfg)).panel_width; let __b: u32 = (((((2 as i32)).wrapping_mul((if ((((*(dcfg)).flags) & ((((2 as i32)) as u64)))) != 0 { (2 as i32) } else { (1 as i32) })))) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    if ((*(dcfg)).pentile) != 0 {
        w = (((((((*(dcfg)).c0_depth).wrapping_mul({ let __a: u32 = temp; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))).wrapping_add((((*(dcfg)).c1_depth).wrapping_mul(temp))))).wrapping_add((((*(dcfg)).c2_depth).wrapping_mul({ let __a: u32 = temp; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))));
    } else {
        w = (((((((*(dcfg)).c0_depth).wrapping_mul(temp))).wrapping_add((((*(dcfg)).c1_depth).wrapping_mul(temp))))).wrapping_add((((*(dcfg)).c2_depth).wrapping_mul(temp))));
    }
    if ({ let __a: u32 = w; let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0 {
        w = (((((((32 as i32)) as u32)).wrapping_sub({ let __a: u32 = w; let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }))).wrapping_add(w));
    }
    w = (((((2 as i32)) as u32)).wrapping_mul({ let __a: u32 = w; let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }));
    w = { let __a: u32 = w; let __b: u32 = (if ((*(hw_cfg)).num_of_mixers) != 0 { (*(hw_cfg)).num_of_mixers } else { (((1 as i32)) as u32) }); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    if ((((h) != (((((((*((((&raw mut (*(hw_cfg)).skip_planes)) as *mut sde_cp_skip_blend_plane)).wrapping_offset(((0 as i32)) as isize))).plane_h).wrapping_add((*(hw_cfg)).overfetch_lines_on_top))).wrapping_add((*(hw_cfg)).overfetch_lines_on_bottom))))) || (((w) != (((*((((&raw mut (*(hw_cfg)).skip_planes)) as *mut sde_cp_skip_blend_plane)).wrapping_offset(((0 as i32)) as isize))).plane_w)))) {
        __drm_err(((b"invalid hfc cfg exp h %d exp w %d act h %d act w %d\n\0".as_ptr()) as *const u8), h, w, ((*((((&raw mut (*(hw_cfg)).skip_planes)) as *mut sde_cp_skip_blend_plane)).wrapping_offset(((0 as i32)) as isize))).plane_h, ((*((((&raw mut (*(hw_cfg)).skip_planes)) as *mut sde_cp_skip_blend_plane)).wrapping_offset(((0 as i32)) as isize))).plane_w);
        __drm_err(((b"c0_depth %d c1_depth %d c2 depth %d hw_cfg->panel_width %d\n\0".as_ptr()) as *const u8), (*(dcfg)).c0_depth, (*(dcfg)).c1_depth, (*(dcfg)).c2_depth, (*(hw_cfg)).panel_width);
        return ((0 as i32)) != 0;
    }
    if (((((((*(dcfg)).src_id) as u64)) == ((8 as u64)))) && (((((*((((&raw mut (*(hw_cfg)).skip_planes)) as *mut sde_cp_skip_blend_plane)).wrapping_offset(((0 as i32)) as isize))).plane) == ((((12 as i32)) as u32))))) {
        return ((1 as i32)) != 0;
    }
    if (((((((*(dcfg)).src_id) as u64)) == ((2 as u64)))) && (((((*((((&raw mut (*(hw_cfg)).skip_planes)) as *mut sde_cp_skip_blend_plane)).wrapping_offset(((0 as i32)) as isize))).plane) == ((((10 as i32)) as u32))))) {
        return ((1 as i32)) != 0;
    }
    __drm_err(((b"invalid HFC plane dcfg->src_id %d hw_cfg->skip_planes[SB_PLANE_REAL].plane %d\n\0".as_ptr()) as *const u8), (*(dcfg)).src_id, ((*((((&raw mut (*(hw_cfg)).skip_planes)) as *mut sde_cp_skip_blend_plane)).wrapping_offset(((0 as i32)) as isize))).plane);
    return ((0 as i32)) != 0;
}

// source line 7113
unsafe extern "C" fn __reg_dmav1_setup_demura_common_en(mut ctx: *mut sde_hw_dspp, mut dcfg: *mut drm_msm_dem_cfg, mut dma_write_cfg: *mut sde_reg_dma_setup_ops_cfg, mut dma_ops: *mut sde_hw_reg_dma_ops, mut hw_cfg: *mut sde_hw_cp_cfg, mut en: *mut u32) {
    let mut valid_hfc_cfg: bool = ((0 as i32)) != 0;
    (*(en)) = (((if (((((*(dcfg)).src_id) as u64)) == ((8 as u64))) { (0 as u64) } else { (2147483648 as u64) })) as u32);
    { let __lp = (en) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(dcfg)).cfg1_high_idx) as u64)) & ((7 as u64)))) << (((24 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    { let __lp = (en) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(dcfg)).cfg1_low_idx) as u64)) & ((7 as u64)))) << (((20 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    { let __lp = (en) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(dcfg)).c2_depth) as u64)) & ((15 as u64)))) << (((16 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    { let __lp = (en) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(dcfg)).c1_depth) as u64)) & ((15 as u64)))) << (((12 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    { let __lp = (en) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(dcfg)).c0_depth) as u64)) & ((15 as u64)))) << (((8 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    { let __lp = (en) as *mut u32; let __old = *__lp; let __nv = (__old | ((((if ((*(dcfg)).cfg3_en) != 0 { (32 as u64) } else { (0 as u64) })) as u32))); *__lp = __nv; __nv };
    { let __lp = (en) as *mut u32; let __old = *__lp; let __nv = (__old | ((((if ((*(dcfg)).cfg4_en) != 0 { (16 as u64) } else { (0 as u64) })) as u32))); *__lp = __nv; __nv };
    { let __lp = (en) as *mut u32; let __old = *__lp; let __nv = (__old | ((((if ((*(dcfg)).cfg2_en) != 0 { (8 as u64) } else { (0 as u64) })) as u32))); *__lp = __nv; __nv };
    if ((*(dcfg)).cfg0_en) != 0 {
        valid_hfc_cfg = __reg_dmav1_valid_hfc_en_cfg(dcfg, hw_cfg);
    }
    if valid_hfc_cfg {
        { let __lp = (en) as *mut u32; let __old = *__lp; let __nv = (__old | ((((if ((*(dcfg)).cfg0_en) != 0 { (4 as u64) } else { (0 as u64) })) as u32))); *__lp = __nv; __nv };
    }
    { let __lp = (en) as *mut u32; let __old = *__lp; let __nv = (__old | ((((if ((*(dcfg)).cfg1_en) != 0 { (2 as u64) } else { (0 as u64) })) as u32))); *__lp = __nv; __nv };
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"demura common en %x\n\0".as_ptr()) as *const u8), (*(en)));
}

// source line 7139
unsafe extern "C" fn __reg_dmav1_setup_demurav1_en(mut ctx: *mut sde_hw_dspp, mut dcfg: *mut drm_msm_dem_cfg, mut dma_write_cfg: *mut sde_reg_dma_setup_ops_cfg, mut dma_ops: *mut sde_hw_reg_dma_ops, mut hw_cfg: *mut sde_hw_cp_cfg) -> i32 {
    let mut en: u32 = (0 as u32);
    let mut rc: i32 = 0 as i32;
    let mut demura_base: u32 = ((((*((*((*(ctx)).cap)).sblk)).demura).base).wrapping_add(((*(ctx)).hw).blk_off));
    __reg_dmav1_setup_demura_common_en(ctx, dcfg, dma_write_cfg, dma_ops, hw_cfg, (((&raw mut (en))) as *mut u32));
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"demura v1 en 0x%x\n\0".as_ptr()) as *const u8), en);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"__reg_dmav1_setup_demurav1_en\0".as_ptr()) as *const u8), (7152 as i32), ((-1i128) as i32), en, (3235823343 as u32));
    {
        ((*(dma_write_cfg))).ops = (((1 as i32)) as u32);
        ((*(dma_write_cfg))).blk_offset = ((demura_base).wrapping_add((((4 as i32)) as u32)));
        ((*(dma_write_cfg))).data_size = (((4u64)) as u32);
        ((*(dma_write_cfg))).data = (((&raw mut (en))) as *mut u32);
        ((*(dma_write_cfg))).inc = (0 as u32);
        ((*(dma_write_cfg))).wrap_size = (0 as u32);
        ((*(dma_write_cfg))).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
    if (rc) != 0 {
        __drm_err(((b"0x4: REG_SINGLE_WRITE failed ret %d\n\0".as_ptr()) as *const u8), rc);
    }
    return rc;
}

// source line 7162
unsafe extern "C" fn __reg_dmav1_setup_demurav2_en(mut ctx: *mut sde_hw_dspp, mut dcfg: *mut drm_msm_dem_cfg, mut dma_write_cfg: *mut sde_reg_dma_setup_ops_cfg, mut dma_ops: *mut sde_hw_reg_dma_ops, mut hw_cfg: *mut sde_hw_cp_cfg) -> i32 {
    let mut en: u32 = (0 as u32);
    let mut rc: i32 = 0 as i32;
    let mut val: i32 = 0 as i32;
    let mut demura_base: u32 = ((((*((*((*(ctx)).cap)).sblk)).demura).base).wrapping_add(((*(ctx)).hw).blk_off));
    __reg_dmav1_setup_demura_common_en(ctx, dcfg, dma_write_cfg, dma_ops, hw_cfg, (((&raw mut (en))) as *mut u32));
    val = (((((((*(dcfg)).flags) & ((((12 as i32)) as u64)))) >> (((2 as i32)) as u32))) as i32);
    if (((val) != 0) && (((val) < ((3 as i32))))) {
        { let __old = en; let __nv = (__old | (((((((((val) as u64)) & ((3 as u64)))) << (((28 as i32)) as u32))) as u32))); en = __nv; __nv };
    }
    if ((((*(dcfg)).flags) & ((((2 as i32)) as u64)))) != 0 {
        { let __old = en; let __nv = (__old | ((((128 as u64)) as u32))); en = __nv; __nv };
    }
    if ((((*(dcfg)).flags) & ((((1 as i32)) as u64)))) != 0 {
        { let __old = en; let __nv = (__old | ((((64 as u64)) as u32))); en = __nv; __nv };
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"demura v2 en 0x%x\n\0".as_ptr()) as *const u8), en);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"__reg_dmav1_setup_demurav2_en\0".as_ptr()) as *const u8), (7186 as i32), ((-1i128) as i32), en, (3235823343 as u32));
    {
        ((*(dma_write_cfg))).ops = (((1 as i32)) as u32);
        ((*(dma_write_cfg))).blk_offset = ((demura_base).wrapping_add((((4 as i32)) as u32)));
        ((*(dma_write_cfg))).data_size = (((4u64)) as u32);
        ((*(dma_write_cfg))).data = (((&raw mut (en))) as *mut u32);
        ((*(dma_write_cfg))).inc = (0 as u32);
        ((*(dma_write_cfg))).wrap_size = (0 as u32);
        ((*(dma_write_cfg))).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
    if (rc) != 0 {
        __drm_err(((b"0x4: REG_SINGLE_WRITE failed ret %d\n\0".as_ptr()) as *const u8), rc);
    }
    return rc;
}

// source line 7196
unsafe extern "C" fn __reg_dmav1_setup_demura_cfg0_param4_common(mut ctx: *mut sde_hw_dspp, mut dcfg: *mut drm_msm_dem_cfg, mut dma_write_cfg: *mut sde_reg_dma_setup_ops_cfg, mut dma_ops: *mut sde_hw_reg_dma_ops, mut mask_bits: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut gain: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut demura_base: u32 = ((((*((*((*(ctx)).cap)).sblk)).demura).base).wrapping_add(((*(ctx)).hw).blk_off));
    if (!(((*(dcfg)).cfg0_en) != 0)) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"dcfg->cfg0_en is disabled\n\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    (*((((&raw mut (gain))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((((((((*((((&raw mut (*(dcfg)).cfg0_param4)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u64)) & ((((((1 as u64)) << ((mask_bits) as u32))).wrapping_sub((((1 as i32)) as u64)))))) | ((((((((*((((&raw mut (*(dcfg)).cfg0_param4)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as u64)) & ((((((1 as u64)) << ((mask_bits) as u32))).wrapping_sub((((1 as i32)) as u64)))))) << (((8 as i32)) as u32))))) | ((((((((*((((&raw mut (*(dcfg)).cfg0_param4)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as u64)) & ((((((1 as u64)) << ((mask_bits) as u32))).wrapping_sub((((1 as i32)) as u64)))))) << (((16 as i32)) as u32))))) | ((((((((*((((&raw mut (*(dcfg)).cfg0_param4)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) as u64)) & ((((((1 as u64)) << ((mask_bits) as u32))).wrapping_sub((((1 as i32)) as u64)))))) << (((24 as i32)) as u32))))) as u32);
    (*((((&raw mut (gain))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((((((((((((*((((&raw mut (*(dcfg)).cfg0_param4)) as *mut u32)).wrapping_offset(((4 as i32)) as isize))) as u64)) & ((((((1 as u64)) << ((mask_bits) as u32))).wrapping_sub((((1 as i32)) as u64)))))) | ((((((((*((((&raw mut (*(dcfg)).cfg0_param4)) as *mut u32)).wrapping_offset(((5 as i32)) as isize))) as u64)) & ((((((1 as u64)) << ((mask_bits) as u32))).wrapping_sub((((1 as i32)) as u64)))))) << (((8 as i32)) as u32))))) | ((((((((*((((&raw mut (*(dcfg)).cfg0_param4)) as *mut u32)).wrapping_offset(((6 as i32)) as isize))) as u64)) & ((((((1 as u64)) << ((mask_bits) as u32))).wrapping_sub((((1 as i32)) as u64)))))) << (((16 as i32)) as u32))))) | ((((((((*((((&raw mut (*(dcfg)).cfg0_param4)) as *mut u32)).wrapping_offset(((7 as i32)) as isize))) as u64)) & ((((((1 as u64)) << ((mask_bits) as u32))).wrapping_sub((((1 as i32)) as u64)))))) << (((24 as i32)) as u32))))) as u32);
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"0x4c: value is gain[0] %x gain[1] %x\n\0".as_ptr()) as *const u8), (*((((&raw mut (gain))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (gain))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
    {
        ((*(dma_write_cfg))).ops = (((2 as i32)) as u32);
        ((*(dma_write_cfg))).blk_offset = ((demura_base).wrapping_add((((76 as i32)) as u32)));
        ((*(dma_write_cfg))).data_size = (((8 as u64)) as u32);
        ((*(dma_write_cfg))).data = (((&raw mut (gain))) as *mut u32);
        ((*(dma_write_cfg))).inc = (0 as u32);
        ((*(dma_write_cfg))).wrap_size = (0 as u32);
        ((*(dma_write_cfg))).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
    if (rc) != 0 {
        __drm_err(((b"0x4c: REG_BLK_WRITE_SINGLE %d len %zd buf idx %d\n\0".as_ptr()) as *const u8), rc, (8 as u64), (*((*(dma_write_cfg)).dma_buf)).index);
        return rc;
    }
    return rc;
}

// source line 7236
unsafe extern "C" fn __reg_dmav1_setup_demurav1_dual_pipe(mut ctx: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut dma_write_cfg: *mut sde_reg_dma_setup_ops_cfg, mut dma_ops: *mut sde_hw_reg_dma_ops) -> i32 {
    let mut dspp: *mut sde_hw_dspp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_dspp);
    let mut temp: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut demura_base: u32 = ((((*((*((*(ctx)).cap)).sblk)).demura).base).wrapping_add(((*(ctx)).hw).blk_off));
    dspp = (*((((&raw mut (*(hw_cfg)).dspp)) as *mut *mut sde_hw_dspp)).wrapping_offset(((0 as i32)) as isize));
    if (((*(dspp)).idx) == ((*(ctx)).idx)) {
        temp = (0 as u32);
    } else {
        if (((*(hw_cfg)).panel_width) < ((*(hw_cfg)).panel_height)) {
            temp = { let __a: u32 = (((16777216 as i32)) as u32); let __b: u32 = (*(hw_cfg)).panel_width; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        } else {
            temp = { let __a: u32 = (((33554432 as i32)) as u32); let __b: u32 = (*(hw_cfg)).panel_width; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        }
        temp = ((temp).wrapping_mul((((*(hw_cfg)).panel_width) >> (((1 as i32)) as u32))));
    }
    {
        ((*(dma_write_cfg))).ops = (((1 as i32)) as u32);
        ((*(dma_write_cfg))).blk_offset = ((demura_base).wrapping_add((((88 as i32)) as u32)));
        ((*(dma_write_cfg))).data_size = (((4u64)) as u32);
        ((*(dma_write_cfg))).data = (((&raw mut (temp))) as *mut u32);
        ((*(dma_write_cfg))).inc = (0 as u32);
        ((*(dma_write_cfg))).wrap_size = (0 as u32);
        ((*(dma_write_cfg))).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
    if (rc) != 0 {
        __drm_err(((b"0x58: REG_SINGLE_WRITE failed ret %d\n\0".as_ptr()) as *const u8), rc);
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"__reg_dmav1_setup_demurav1_dual_pipe\0".as_ptr()) as *const u8), (7263 as i32), ((-1i128) as i32), (88 as i32), temp, (*(ctx)).idx, (3235823343 as u32));
    return rc;
}

// source line 7268
unsafe extern "C" fn __reg_dmav1_setup_demura_cfg_common(mut ctx: *mut sde_hw_dspp, mut dcfg: *mut drm_msm_dem_cfg, mut dma_write_cfg: *mut sde_reg_dma_setup_ops_cfg, mut dma_ops: *mut sde_hw_reg_dma_ops, mut hw_cfg: *mut sde_hw_cp_cfg, mut cfg0_param0_mask: u32, mut cfg1_param0_mask: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = __reg_dmav1_setup_demurav1_cfg0(ctx, dcfg, dma_write_cfg, dma_ops, hw_cfg, cfg0_param0_mask, cfg1_param0_mask);
    if (rc) != 0 {
        __drm_err(((b"failed setup_demurav1_cfg0 rc %d\0".as_ptr()) as *const u8), rc);
        return rc;
    }
    rc = __reg_dmav1_setup_demurav1_cfg1(ctx, dcfg, dma_write_cfg, dma_ops, hw_cfg, cfg1_param0_mask);
    if (rc) != 0 {
        __drm_err(((b"failed setup_demurav1_cfg1 rc %d\0".as_ptr()) as *const u8), rc);
        return rc;
    }
    rc = __reg_dmav1_setup_demurav1_cfg3(ctx, dcfg, dma_write_cfg, dma_ops);
    if (rc) != 0 {
        __drm_err(((b"failed setup_demurav1_cfg3 rc %d\0".as_ptr()) as *const u8), rc);
        return rc;
    }
    rc = __reg_dmav1_setup_demurav1_cfg5(ctx, dcfg, dma_write_cfg, dma_ops);
    if (rc) != 0 {
        __drm_err(((b"failed setup_demurav1_cfg5 rc %d\0".as_ptr()) as *const u8), rc);
        return rc;
    }
    rc = __reg_dmav1_setup_demurav1_dual_pipe(ctx, hw_cfg, dma_write_cfg, dma_ops);
    if (rc) != 0 {
        __drm_err(((b"failed setup_demurav1_dual_pipe rc %d\0".as_ptr()) as *const u8), rc);
        return rc;
    }
    return rc;
}

// source line 7314
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_demurav1(mut ctx: *mut sde_hw_dspp, mut cfx: *mut core::ffi::c_void) {
    let mut dcfg: *mut drm_msm_dem_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_dem_cfg);
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfx) as *mut sde_hw_cp_cfg);
    let mut rc: i32 = (0 as i32);
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut kick_off: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    rc = reg_dma_dspp_check(ctx, cfx, (((20 as i32)) as u32));
    if (rc) != 0 {
        return;
    }
    if (!(!((*(hw_cfg)).payload).is_null())) {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_demurav1\0".as_ptr()) as *const u8), (7328 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (0 as i32), (3235823343 as u32));
        reg_dma_demura_off(ctx, hw_cfg);
        return;
    }
    if (((((*(hw_cfg)).len) as u64)) != ((8560u64))) {
        __drm_err(((b"invalid sz of payload len %d exp %zd\n\0".as_ptr()) as *const u8), (*(hw_cfg)).len, (8560u64));
    }
    dcfg = (((*(hw_cfg)).payload) as *mut drm_msm_dem_cfg);
    dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        return;
    }
    (((*(dma_ops)).reset_reg_dma_buf).unwrap_unchecked())((*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((20 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)));
    {
        memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
        (dma_write_cfg).blk = (2147483648 as u32);
        (dma_write_cfg).feature = (((20 as i32)) as u32);
        (dma_write_cfg).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((20 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
    }
    {
        (dma_write_cfg).ops = (0 as u32);
        (dma_write_cfg).blk_offset = (0 as u32);
        (dma_write_cfg).data_size = (0 as u32);
        (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    rc = __reg_dmav1_setup_demura_cfg_common(ctx, dcfg, (((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg), dma_ops, hw_cfg, (((22 as i32)) as u32), (((12 as i32)) as u32));
    if (rc) != 0 {
        __drm_err(((b"failed to setup_demurav1_cfg rc %d\0".as_ptr()) as *const u8), rc);
        return;
    }
    rc = __reg_dmav1_setup_demura_cfg0_param4_common(ctx, dcfg, (((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg), dma_ops, (((6 as i32)) as u32));
    if (rc) != 0 {
        __drm_err(((b"failed setup demura v1 cfg0_param4 rc %d\0".as_ptr()) as *const u8), rc);
        return;
    }
    rc = __reg_dmav1_setup_demurav1_en(ctx, dcfg, (((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg), dma_ops, hw_cfg);
    if (rc) != 0 {
        __drm_err(((b"failed setup_demurav1_en rc %d\0".as_ptr()) as *const u8), rc);
        return;
    }
    {
        memset((((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
        (kick_off).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
        (kick_off).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((20 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
        (kick_off).op = (((1 as i32)) as u32);
        (kick_off).dma_type = (0 as u32);
        (kick_off).queue_select = (0 as u32);
        (kick_off).trigger_mode = (0 as u32);
        (kick_off).feature = (((20 as i32)) as u32);
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"enable demura v1 buffer size %d\n\0".as_ptr()) as *const u8), (*((*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((20 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)))).index);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_demurav1\0".as_ptr()) as *const u8), (7381 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (1 as i32), (3235823343 as u32));
    rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
    if (rc) != 0 {
        __drm_err(((b"failed to kick off demurav1 ret %d\n\0".as_ptr()) as *const u8), rc);
    }
}

// source line 7387
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_demurav2(mut ctx: *mut sde_hw_dspp, mut cfx: *mut core::ffi::c_void) {
    let mut rc: i32 = (0 as i32);
    let mut dcfg: *mut drm_msm_dem_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_dem_cfg);
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfx) as *mut sde_hw_cp_cfg);
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut kick_off: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    rc = reg_dma_dspp_check(ctx, cfx, (((20 as i32)) as u32));
    if (rc) != 0 {
        return;
    }
    if (!(!((*(hw_cfg)).payload).is_null())) {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_demurav2\0".as_ptr()) as *const u8), (7401 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (0 as i32), (3235823343 as u32));
        reg_dma_demura_off(ctx, hw_cfg);
        return;
    }
    if (((((*(hw_cfg)).len) as u64)) != ((8560u64))) {
        __drm_err(((b"invalid sz of payload len %d exp %zd\n\0".as_ptr()) as *const u8), (*(hw_cfg)).len, (8560u64));
    }
    dcfg = (((*(hw_cfg)).payload) as *mut drm_msm_dem_cfg);
    dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        return;
    }
    (((*(dma_ops)).reset_reg_dma_buf).unwrap_unchecked())((*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((20 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)));
    {
        memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
        (dma_write_cfg).blk = (2147483648 as u32);
        (dma_write_cfg).feature = (((20 as i32)) as u32);
        (dma_write_cfg).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((20 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
    }
    {
        (dma_write_cfg).ops = (0 as u32);
        (dma_write_cfg).blk_offset = (0 as u32);
        (dma_write_cfg).data_size = (0 as u32);
        (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    rc = __reg_dmav1_setup_demura_cfg_common(ctx, dcfg, (((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg), dma_ops, hw_cfg, (((22 as i32)) as u32), (((12 as i32)) as u32));
    if (rc) != 0 {
        __drm_err(((b"failed to setup_demurav2_cfg rc %d\0".as_ptr()) as *const u8), rc);
        return;
    }
    rc = __reg_dmav1_setup_demura_cfg0_param4_common(ctx, dcfg, (((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg), dma_ops, (((8 as i32)) as u32));
    if (rc) != 0 {
        __drm_err(((b"failed setup demura v2 cfg0_param4 rc %d\0".as_ptr()) as *const u8), rc);
        return;
    }
    rc = __reg_dmav1_setup_demurav2_en(ctx, dcfg, (((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg), dma_ops, hw_cfg);
    if (rc) != 0 {
        __drm_err(((b"failed setup_demurav2_en rc %d\0".as_ptr()) as *const u8), rc);
        return;
    }
    {
        memset((((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
        (kick_off).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
        (kick_off).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((20 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
        (kick_off).op = (((1 as i32)) as u32);
        (kick_off).dma_type = (0 as u32);
        (kick_off).queue_select = (0 as u32);
        (kick_off).trigger_mode = (0 as u32);
        (kick_off).feature = (((20 as i32)) as u32);
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"enable demura buffer size %d\n\0".as_ptr()) as *const u8), (*((*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((20 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)))).index);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_demurav2\0".as_ptr()) as *const u8), (7454 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (1 as i32), (3235823343 as u32));
    rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
    if (rc) != 0 {
        __drm_err(((b"failed to kick off demurav2 ret %d\n\0".as_ptr()) as *const u8), rc);
    }
}

// source line 7460
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_demura_cfg0_param2(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut dcfg: *mut drm_msm_dem_cfg0_param2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_dem_cfg0_param2);
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut rc: i32 = (0 as i32);
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut kick_off: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    let mut temp: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut i: u32 = 0 as u32;
    let mut len: u32 = 0 as u32;
    let mut p: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut demura_base: u32 = ((((*((*((*(ctx)).cap)).sblk)).demura).base).wrapping_add(((*(ctx)).hw).blk_off));
    rc = reg_dma_dspp_check(ctx, cfg, (((21 as i32)) as u32));
    if (rc) != 0 {
        return;
    }
    if (!(!((*(hw_cfg)).payload).is_null())) {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_demura_cfg0_param2\0".as_ptr()) as *const u8), (7477 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (0 as i32), (3235823343 as u32));
        return;
    }
    if (((((*(hw_cfg)).len) as u64)) != ((6152u64))) {
        __drm_err(((b"invalid sz of payload len %d exp %zd\n\0".as_ptr()) as *const u8), (*(hw_cfg)).len, (6152u64));
    }
    dcfg = (((*(hw_cfg)).payload) as *mut drm_msm_dem_cfg0_param2);
    dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        return;
    }
    (((*(dma_ops)).reset_reg_dma_buf).unwrap_unchecked())((*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((21 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)));
    {
        memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
        (dma_write_cfg).blk = (2147483648 as u32);
        (dma_write_cfg).feature = (((21 as i32)) as u32);
        (dma_write_cfg).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((21 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
    }
    {
        (dma_write_cfg).ops = (0 as u32);
        (dma_write_cfg).blk_offset = (0 as u32);
        (dma_write_cfg).data_size = (0 as u32);
        (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    len = (*(dcfg)).cfg0_param2_len;
    if (((!((len) != 0))) || (((len) > ((((256 as i32)) as u32))))) {
        __drm_err(((b"invalid cfg0_param2_len %d, max %d\n\0".as_ptr()) as *const u8), len, (256 as i32));
        return;
    }
    temp = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((6152u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((6152u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut u32);
    if (!(!(temp).is_null())) {
        return;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((3 as i32)) as u32)))) { break '__kf_loop_1; }
            if (!((i) != 0)) {
                p = (((&raw mut (*(dcfg)).cfg0_param2_c0)) as *mut u64);
            } else {
                if ((i) == ((((1 as i32)) as u32))) {
                    p = (((&raw mut (*(dcfg)).cfg0_param2_c1)) as *mut u64);
                } else {
                    if ((i) == ((((2 as i32)) as u32))) {
                        p = (((&raw mut (*(dcfg)).cfg0_param2_c2)) as *mut u64);
                    }
                }
            }
            __reg_dmav1_setup_demurav1_cfg0_c_params_cmn((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg), dma_ops, p, len, temp, i, demura_base);
        }
    }
    {
        memset((((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
        (kick_off).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
        (kick_off).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((21 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
        (kick_off).op = (((1 as i32)) as u32);
        (kick_off).dma_type = (0 as u32);
        (kick_off).queue_select = (0 as u32);
        (kick_off).trigger_mode = (0 as u32);
        (kick_off).feature = (((21 as i32)) as u32);
    }
    rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
    if (rc) != 0 {
        __drm_err(((b"failed to kick off ret %d\n\0".as_ptr()) as *const u8), rc);
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_demura_cfg0_param2\0".as_ptr()) as *const u8), (7528 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (1 as i32), (3235823343 as u32));
    kvfree(((temp) as *const core::ffi::c_void));
}

// source line 7532
unsafe extern "C" fn __reg_dmav1_setup_demura_cfg0_param4_5_6_v3(mut ctx: *mut sde_hw_dspp, mut dcfg: *mut drm_msm_dem_cfg, mut dma_write_cfg: *mut sde_reg_dma_setup_ops_cfg, mut dma_ops: *mut sde_hw_reg_dma_ops) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut temp: [u32; 12] = core::mem::zeroed::<[u32; 12]>();
    let mut demura_base: u32 = ((((*((*((*(ctx)).cap)).sblk)).demura).base).wrapping_add(((*(ctx)).hw).blk_off));
    let mut mask: u32 = (((65535 as u64)) as u32);
    if (!(((*(dcfg)).cfg0_en) != 0)) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"dcfg->cfg0_en is disabled\n\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    memset((((((&raw mut (temp))) as *mut u32)) as *mut core::ffi::c_void), (0 as i32), (48 as u64));
    (*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(dcfg)).cfg0_param4)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & (mask))) | ((((((*((((&raw mut (*(dcfg)).cfg0_param4)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & (mask))) << (((16 as i32)) as u32))));
    (*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((((*((((&raw mut (*(dcfg)).cfg0_param4)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) & (mask))) | ((((((*((((&raw mut (*(dcfg)).cfg0_param4)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) & (mask))) << (((16 as i32)) as u32))));
    (*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (((((*((((&raw mut (*(dcfg)).cfg0_param4)) as *mut u32)).wrapping_offset(((4 as i32)) as isize))) & (mask))) | ((((((*((((&raw mut (*(dcfg)).cfg0_param4)) as *mut u32)).wrapping_offset(((5 as i32)) as isize))) & (mask))) << (((16 as i32)) as u32))));
    (*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = (((((*((((&raw mut (*(dcfg)).cfg0_param4)) as *mut u32)).wrapping_offset(((6 as i32)) as isize))) & (mask))) | ((((((*((((&raw mut (*(dcfg)).cfg0_param4)) as *mut u32)).wrapping_offset(((7 as i32)) as isize))) & (mask))) << (((16 as i32)) as u32))));
    (*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(dcfg)).cfg0_param5)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & (mask))) | ((((((*((((&raw mut (*(dcfg)).cfg0_param5)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & (mask))) << (((16 as i32)) as u32))));
    (*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((5 as i32)) as isize)) = (((((*((((&raw mut (*(dcfg)).cfg0_param5)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) & (mask))) | ((((((*((((&raw mut (*(dcfg)).cfg0_param5)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) & (mask))) << (((16 as i32)) as u32))));
    (*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((6 as i32)) as isize)) = (((((*((((&raw mut (*(dcfg)).cfg0_param5)) as *mut u32)).wrapping_offset(((4 as i32)) as isize))) & (mask))) | ((((((*((((&raw mut (*(dcfg)).cfg0_param5)) as *mut u32)).wrapping_offset(((5 as i32)) as isize))) & (mask))) << (((16 as i32)) as u32))));
    (*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((7 as i32)) as isize)) = (((((*((((&raw mut (*(dcfg)).cfg0_param5)) as *mut u32)).wrapping_offset(((6 as i32)) as isize))) & (mask))) | ((((((*((((&raw mut (*(dcfg)).cfg0_param5)) as *mut u32)).wrapping_offset(((7 as i32)) as isize))) & (mask))) << (((16 as i32)) as u32))));
    (*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((8 as i32)) as isize)) = (((((*((((&raw mut (*(dcfg)).cfg0_param6)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & (mask))) | ((((((*((((&raw mut (*(dcfg)).cfg0_param6)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & (mask))) << (((16 as i32)) as u32))));
    (*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((9 as i32)) as isize)) = (((((*((((&raw mut (*(dcfg)).cfg0_param6)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) & (mask))) | ((((((*((((&raw mut (*(dcfg)).cfg0_param6)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) & (mask))) << (((16 as i32)) as u32))));
    (*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((10 as i32)) as isize)) = (((((*((((&raw mut (*(dcfg)).cfg0_param6)) as *mut u32)).wrapping_offset(((4 as i32)) as isize))) & (mask))) | ((((((*((((&raw mut (*(dcfg)).cfg0_param6)) as *mut u32)).wrapping_offset(((5 as i32)) as isize))) & (mask))) << (((16 as i32)) as u32))));
    (*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((11 as i32)) as isize)) = (((((*((((&raw mut (*(dcfg)).cfg0_param6)) as *mut u32)).wrapping_offset(((6 as i32)) as isize))) & (mask))) | ((((((*((((&raw mut (*(dcfg)).cfg0_param6)) as *mut u32)).wrapping_offset(((7 as i32)) as isize))) & (mask))) << (((16 as i32)) as u32))));
    {
        ((*(dma_write_cfg))).ops = (((2 as i32)) as u32);
        ((*(dma_write_cfg))).blk_offset = ((demura_base).wrapping_add((((240 as i32)) as u32)));
        ((*(dma_write_cfg))).data_size = (((48 as u64)) as u32);
        ((*(dma_write_cfg))).data = (((&raw mut (temp))) as *mut u32);
        ((*(dma_write_cfg))).inc = (0 as u32);
        ((*(dma_write_cfg))).wrap_size = (0 as u32);
        ((*(dma_write_cfg))).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
    if (rc) != 0 {
        __drm_err(((b"0xf0: REG_BLK_WRITE_SINGLE %d len %zd buf idx %d\n\0".as_ptr()) as *const u8), rc, (48 as u64), (*((*(dma_write_cfg)).dma_buf)).index);
        return rc;
    }
    if ((((*(dcfg)).flags) & ((((1 as i32)) as u64)))) != 0 {
        memset((((((&raw mut (temp))) as *mut u32)) as *mut core::ffi::c_void), (0 as i32), (48 as u64));
        (*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(dcfg)).cfg0_param4_1)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & (mask))) | ((((((*((((&raw mut (*(dcfg)).cfg0_param4_1)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & (mask))) << (((16 as i32)) as u32))));
        (*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((((*((((&raw mut (*(dcfg)).cfg0_param4_1)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) & (mask))) | ((((((*((((&raw mut (*(dcfg)).cfg0_param4_1)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) & (mask))) << (((16 as i32)) as u32))));
        (*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (((((*((((&raw mut (*(dcfg)).cfg0_param4_1)) as *mut u32)).wrapping_offset(((4 as i32)) as isize))) & (mask))) | ((((((*((((&raw mut (*(dcfg)).cfg0_param4_1)) as *mut u32)).wrapping_offset(((5 as i32)) as isize))) & (mask))) << (((16 as i32)) as u32))));
        (*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = (((((*((((&raw mut (*(dcfg)).cfg0_param4_1)) as *mut u32)).wrapping_offset(((6 as i32)) as isize))) & (mask))) | ((((((*((((&raw mut (*(dcfg)).cfg0_param4_1)) as *mut u32)).wrapping_offset(((7 as i32)) as isize))) & (mask))) << (((16 as i32)) as u32))));
        (*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(dcfg)).cfg0_param5_1)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & (mask))) | ((((((*((((&raw mut (*(dcfg)).cfg0_param5_1)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & (mask))) << (((16 as i32)) as u32))));
        (*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((5 as i32)) as isize)) = (((((*((((&raw mut (*(dcfg)).cfg0_param5_1)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) & (mask))) | ((((((*((((&raw mut (*(dcfg)).cfg0_param5_1)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) & (mask))) << (((16 as i32)) as u32))));
        (*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((6 as i32)) as isize)) = (((((*((((&raw mut (*(dcfg)).cfg0_param5_1)) as *mut u32)).wrapping_offset(((4 as i32)) as isize))) & (mask))) | ((((((*((((&raw mut (*(dcfg)).cfg0_param5_1)) as *mut u32)).wrapping_offset(((5 as i32)) as isize))) & (mask))) << (((16 as i32)) as u32))));
        (*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((7 as i32)) as isize)) = (((((*((((&raw mut (*(dcfg)).cfg0_param5_1)) as *mut u32)).wrapping_offset(((6 as i32)) as isize))) & (mask))) | ((((((*((((&raw mut (*(dcfg)).cfg0_param5_1)) as *mut u32)).wrapping_offset(((7 as i32)) as isize))) & (mask))) << (((16 as i32)) as u32))));
        (*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((8 as i32)) as isize)) = (((((*((((&raw mut (*(dcfg)).cfg0_param6_1)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & (mask))) | ((((((*((((&raw mut (*(dcfg)).cfg0_param6_1)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & (mask))) << (((16 as i32)) as u32))));
        (*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((9 as i32)) as isize)) = (((((*((((&raw mut (*(dcfg)).cfg0_param6_1)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) & (mask))) | ((((((*((((&raw mut (*(dcfg)).cfg0_param6_1)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) & (mask))) << (((16 as i32)) as u32))));
        (*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((10 as i32)) as isize)) = (((((*((((&raw mut (*(dcfg)).cfg0_param6_1)) as *mut u32)).wrapping_offset(((4 as i32)) as isize))) & (mask))) | ((((((*((((&raw mut (*(dcfg)).cfg0_param6_1)) as *mut u32)).wrapping_offset(((5 as i32)) as isize))) & (mask))) << (((16 as i32)) as u32))));
        (*((((&raw mut (temp))) as *mut u32)).wrapping_offset(((11 as i32)) as isize)) = (((((*((((&raw mut (*(dcfg)).cfg0_param6_1)) as *mut u32)).wrapping_offset(((6 as i32)) as isize))) & (mask))) | ((((((*((((&raw mut (*(dcfg)).cfg0_param6_1)) as *mut u32)).wrapping_offset(((7 as i32)) as isize))) & (mask))) << (((16 as i32)) as u32))));
        {
            ((*(dma_write_cfg))).ops = (((2 as i32)) as u32);
            ((*(dma_write_cfg))).blk_offset = ((demura_base).wrapping_add((((288 as i32)) as u32)));
            ((*(dma_write_cfg))).data_size = (((48 as u64)) as u32);
            ((*(dma_write_cfg))).data = (((&raw mut (temp))) as *mut u32);
            ((*(dma_write_cfg))).inc = (0 as u32);
            ((*(dma_write_cfg))).wrap_size = (0 as u32);
            ((*(dma_write_cfg))).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
        if (rc) != 0 {
            __drm_err(((b"0x120: REG_BLK_WRITE_SINGLE %d len %zd buf idx %d\n\0".as_ptr()) as *const u8), rc, (48 as u64), (*((*(dma_write_cfg)).dma_buf)).index);
            return rc;
        }
    }
    return rc;
}

// source line 7600
unsafe extern "C" fn __reg_dmav1_setup_demura_en_v3(mut ctx: *mut sde_hw_dspp, mut dcfg: *mut drm_msm_dem_cfg, mut dma_write_cfg: *mut sde_reg_dma_setup_ops_cfg, mut dma_ops: *mut sde_hw_reg_dma_ops, mut hw_cfg: *mut sde_hw_cp_cfg) -> i32 {
    let mut en: u32 = (0 as u32);
    let mut rc: i32 = 0 as i32;
    let mut val: i32 = 0 as i32;
    let mut demura_base: u32 = ((((*((*((*(ctx)).cap)).sblk)).demura).base).wrapping_add(((*(ctx)).hw).blk_off));
    __reg_dmav1_setup_demura_common_en(ctx, dcfg, dma_write_cfg, dma_ops, hw_cfg, (((&raw mut (en))) as *mut u32));
    { let __old = en; let __nv = (__old & ((((!((2147483648 as u64)))) as u32))); en = __nv; __nv };
    val = (((((((*(dcfg)).flags) & ((((12 as i32)) as u64)))) >> (((2 as i32)) as u32))) as i32);
    if (((val) != 0) && (((val) < ((3 as i32))))) {
        { let __old = en; let __nv = (__old | (((((((((val) as u64)) & ((3 as u64)))) << (((28 as i32)) as u32))) as u32))); en = __nv; __nv };
    }
    if ((((*(dcfg)).flags) & ((((2 as i32)) as u64)))) != 0 {
        { let __old = en; let __nv = (__old | ((((128 as u64)) as u32))); en = __nv; __nv };
    }
    if ((((*(dcfg)).flags) & ((((1 as i32)) as u64)))) != 0 {
        { let __old = en; let __nv = (__old | ((((64 as u64)) as u32))); en = __nv; __nv };
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"demura v21 en 0x%x\n\0".as_ptr()) as *const u8), en);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"__reg_dmav1_setup_demura_en_v3\0".as_ptr()) as *const u8), (7627 as i32), ((-1i128) as i32), en, (3235823343 as u32));
    {
        ((*(dma_write_cfg))).ops = (((1 as i32)) as u32);
        ((*(dma_write_cfg))).blk_offset = ((demura_base).wrapping_add((((4 as i32)) as u32)));
        ((*(dma_write_cfg))).data_size = (((4u64)) as u32);
        ((*(dma_write_cfg))).data = (((&raw mut (en))) as *mut u32);
        ((*(dma_write_cfg))).inc = (0 as u32);
        ((*(dma_write_cfg))).wrap_size = (0 as u32);
        ((*(dma_write_cfg))).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
    if (rc) != 0 {
        __drm_err(((b"0x4: REG_SINGLE_WRITE failed ret %d\n\0".as_ptr()) as *const u8), rc);
    } else {
        en = (((if (((((*(dcfg)).src_id) as u64)) == ((8 as u64))) { (3 as i32) } else { (1 as i32) })) as u32);
        {
            ((*(dma_write_cfg))).ops = (((1 as i32)) as u32);
            ((*(dma_write_cfg))).blk_offset = ((demura_base).wrapping_add((((24 as i32)) as u32)));
            ((*(dma_write_cfg))).data_size = (((4u64)) as u32);
            ((*(dma_write_cfg))).data = (((&raw mut (en))) as *mut u32);
            ((*(dma_write_cfg))).inc = (0 as u32);
            ((*(dma_write_cfg))).wrap_size = (0 as u32);
            ((*(dma_write_cfg))).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_write_cfg);
        if (rc) != 0 {
            __drm_err(((b"0x18: REG_SINGLE_WRITE failed ret %d\n\0".as_ptr()) as *const u8), rc);
        }
    }
    return rc;
}

// source line 7645
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_demurav3(mut ctx: *mut sde_hw_dspp, mut cfx: *mut core::ffi::c_void) {
    let mut rc: i32 = (0 as i32);
    let mut dcfg: *mut drm_msm_dem_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_dem_cfg);
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfx) as *mut sde_hw_cp_cfg);
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut kick_off: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    rc = reg_dma_dspp_check(ctx, cfx, (((20 as i32)) as u32));
    if (rc) != 0 {
        return;
    }
    if (!(!((*(hw_cfg)).payload).is_null())) {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_demurav3\0".as_ptr()) as *const u8), (7659 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (0 as i32), (3235823343 as u32));
        reg_dma_demura_off(ctx, hw_cfg);
        return;
    }
    if (((((*(hw_cfg)).len) as u64)) != ((8560u64))) {
        __drm_err(((b"invalid sz of payload len %d exp %zd\n\0".as_ptr()) as *const u8), (*(hw_cfg)).len, (8560u64));
    }
    dcfg = (((*(hw_cfg)).payload) as *mut drm_msm_dem_cfg);
    dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    if IS_ERR_OR_NULL(((dma_ops) as *const core::ffi::c_void)) {
        return;
    }
    (((*(dma_ops)).reset_reg_dma_buf).unwrap_unchecked())((*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((20 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)));
    {
        memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
        (dma_write_cfg).blk = (2147483648 as u32);
        (dma_write_cfg).feature = (((20 as i32)) as u32);
        (dma_write_cfg).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((20 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
    }
    {
        (dma_write_cfg).ops = (0 as u32);
        (dma_write_cfg).blk_offset = (0 as u32);
        (dma_write_cfg).data_size = (0 as u32);
        (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    rc = __reg_dmav1_setup_demura_cfg_common(ctx, dcfg, (((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg), dma_ops, hw_cfg, (((26 as i32)) as u32), (((16 as i32)) as u32));
    if (rc) != 0 {
        __drm_err(((b"failed to setup_demura_cfg_common rc %d\0".as_ptr()) as *const u8), rc);
        return;
    }
    rc = __reg_dmav1_setup_demura_cfg0_param4_5_6_v3(ctx, dcfg, (((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg), dma_ops);
    if (rc) != 0 {
        __drm_err(((b"failed setup_demura_cfg0_param4_5_6_v3 rc %d\0".as_ptr()) as *const u8), rc);
        return;
    }
    rc = __reg_dmav1_setup_demura_en_v3(ctx, dcfg, (((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg), dma_ops, hw_cfg);
    if (rc) != 0 {
        __drm_err(((b"failed setup_demura_en_v3 rc %d\0".as_ptr()) as *const u8), rc);
        return;
    }
    {
        memset((((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
        (kick_off).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
        (kick_off).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((20 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
        (kick_off).op = (((1 as i32)) as u32);
        (kick_off).dma_type = (0 as u32);
        (kick_off).queue_select = (0 as u32);
        (kick_off).trigger_mode = (0 as u32);
        (kick_off).feature = (((20 as i32)) as u32);
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"enable demura buffer size %d\n\0".as_ptr()) as *const u8), (*((*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((20 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)))).index);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_demurav3\0".as_ptr()) as *const u8), (7711 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (1 as i32), (3235823343 as u32));
    rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
    if (rc) != 0 {
        __drm_err(((b"failed to kick off demurav3 ret %d\n\0".as_ptr()) as *const u8), rc);
    }
}

