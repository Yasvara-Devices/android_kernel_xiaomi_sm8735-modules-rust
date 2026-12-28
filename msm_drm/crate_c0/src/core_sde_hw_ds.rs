// ===========================================================================
// LAYER 1: Module Core Logic — sde_hw_ds
// Source: qcom/opensource/display-drivers/msm/sde/sde_hw_ds.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 18
unsafe extern "C" fn sde_hw_ds_setup_opmode(mut hw_ds: *mut sde_hw_ds, mut op_mode: u32, mut merge_mode: u32) {
    let mut hw: *mut sde_hw_blk_reg_map = (((&raw mut (*(hw_ds)).hw)) as *mut sde_hw_blk_reg_map);
    let mut op_mode_val: u32 = ((sde_reg_read(hw, (0 as u32))) as u32);
    if (op_mode) != 0 {
        { let __old = op_mode_val; let __nv = (__old | (op_mode)); op_mode_val = __nv; __nv };
    } else {
        if (((!((op_mode) != 0))) && ((((((op_mode_val) as u64)) & ((65536 as u64)))) != 0)) {
            op_mode_val = (0 as u32);
        } else {
            { let __old = op_mode_val; let __nv = (__old & ((((!((((1 as u64)) << (((((*(hw_ds)).idx).wrapping_sub((((1 as i32)) as u32)))) as u32))))) as u32))); op_mode_val = __nv; __nv };
        }
    }
    sde_reg_write(hw, (0 as u32), op_mode_val, ((b"DEST_SCALER_OP_MODE\0".as_ptr()) as *const u8));
}

// source line 36
unsafe extern "C" fn sde_hw_ds_setup_opmode_v1(mut hw_ds: *mut sde_hw_ds, mut op_mode: u32, mut merge_mode: u32) {
    let mut hw: *mut sde_hw_blk_reg_map = (((&raw mut (*(hw_ds)).hw)) as *mut sde_hw_blk_reg_map);
    match ((merge_mode) as i128) {
        1 => '__kf_sw_1: {
            op_mode = (0 as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            op_mode = (((1 as u64)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            op_mode = (((3 as u64)) as u32);
            break '__kf_sw_1;
        },
        _ => {}
    }
    sde_reg_write(hw, (((((12 as i32)) as u32)).wrapping_add((*((*(hw_ds)).scl)).base)), op_mode, ((b"DEST_SCALER_MERGE_CTRL + hw_ds->scl->base\0".as_ptr()) as *const u8));
}

// source line 56
unsafe extern "C" fn sde_hw_ds_setup_scaler3(mut hw_ds: *mut sde_hw_ds, mut scaler_cfg: *mut core::ffi::c_void, mut scaler_lut_cfg: *mut core::ffi::c_void) {
    let mut scl3_cfg: *mut sde_hw_scaler3_cfg = ((scaler_cfg) as *mut sde_hw_scaler3_cfg);
    let mut scl3_lut_cfg: *mut sde_hw_scaler3_lut_cfg = ((scaler_lut_cfg) as *mut sde_hw_scaler3_lut_cfg);
    let mut de_lpf_en: bool = ((0 as i32)) != 0;
    if (((((((!(!(hw_ds).is_null()))) || ((!(!((*(hw_ds)).scl).is_null()))))) || ((!(!(scl3_cfg).is_null()))))) || ((!(!(scl3_lut_cfg).is_null())))) {
        return;
    }
    if (*(scl3_lut_cfg)).is_configured {
        (*(scl3_cfg)).dir_lut = (*(scl3_lut_cfg)).dir_lut;
        (*(scl3_cfg)).dir_len = (*(scl3_lut_cfg)).dir_len;
        (*(scl3_cfg)).cir_lut = (*(scl3_lut_cfg)).cir_lut;
        (*(scl3_cfg)).cir_len = (*(scl3_lut_cfg)).cir_len;
        (*(scl3_cfg)).sep_lut = (*(scl3_lut_cfg)).sep_lut;
        (*(scl3_cfg)).sep_len = (*(scl3_lut_cfg)).sep_len;
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(hw_ds)).scl)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*((*(hw_ds)).scl)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*((*(hw_ds)).scl)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        de_lpf_en = ((1 as i32)) != 0;
    }
    sde_hw_setup_scaler3((((&raw mut (*(hw_ds)).hw)) as *mut sde_hw_blk_reg_map), scl3_cfg, (*((*(hw_ds)).scl)).version, (*((*(hw_ds)).scl)).base, sde_get_sde_format_ext((808665688 as u32), (0 as u64)), de_lpf_en);
}

// source line 87
unsafe extern "C" fn _setup_ds_ops(mut ops: *mut sde_hw_ds_ops, mut features: u64) {
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        (*(ops)).setup_opmode = Some(sde_hw_ds_setup_opmode_v1);
    } else {
        (*(ops)).setup_opmode = Some(sde_hw_ds_setup_opmode);
    }
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((22 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((22 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        (*(ops)).setup_scaler = Some(sde_hw_ds_setup_scaler3);
    }
}

// source line 100
unsafe extern "C" fn _ds_offset(mut ds: u32, mut m: *mut sde_mdss_cfg, mut addr: *mut core::ffi::c_void, mut b: *mut sde_hw_blk_reg_map) -> *mut sde_ds_cfg {
    let mut i: i32 = 0 as i32;
    if (((((!(!(m).is_null()))) || ((!(!(addr).is_null()))))) || ((!(!(b).is_null())))) {
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_ds_cfg);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(m)).ds_count))) { break '__kf_loop_1; }
            if ((((ds) == (((*((((&raw mut (*(m)).ds)) as *mut sde_ds_cfg)).wrapping_offset((i) as isize))).id))) && (!(((*((((&raw mut (*(m)).ds)) as *mut sde_ds_cfg)).wrapping_offset((i) as isize))).top).is_null())) {
                (*(b)).base_off = addr;
                (*(b)).blk_off = (*(((*((((&raw mut (*(m)).ds)) as *mut sde_ds_cfg)).wrapping_offset((i) as isize))).top)).base;
                (*(b)).length = (*(((*((((&raw mut (*(m)).ds)) as *mut sde_ds_cfg)).wrapping_offset((i) as isize))).top)).len;
                (*(b)).hw_rev = (*(m)).hw_rev;
                (*(b)).log_mask = (((8192 as i32)) as u32);
                return (((((((&raw mut (*(m)).ds)) as *mut sde_ds_cfg)).wrapping_offset((i) as isize))) as *mut sde_ds_cfg);
            }
        }
    }
    return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_ds_cfg);
}

// source line 125
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_ds_init(mut idx: u32, mut addr: *mut core::ffi::c_void, mut m: *mut sde_mdss_cfg) -> *mut sde_hw_blk_reg_map {
    let mut hw_ds: *mut sde_hw_ds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ds);
    let mut cfg: *mut sde_ds_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_ds_cfg);
    if (((!(!(addr).is_null()))) || ((!(!(m).is_null())))) {
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_hw_blk_reg_map);
    }
    hw_ds = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((64u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((64u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_hw_ds);
    if (!(!(hw_ds).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_hw_blk_reg_map);
    }
    cfg = _ds_offset(idx, m, addr, (((&raw mut (*(hw_ds)).hw)) as *mut sde_hw_blk_reg_map));
    if IS_ERR_OR_NULL(((cfg) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to get ds cfg\n\0".as_ptr()) as *const u8), ((b"sde_hw_ds_init\0".as_ptr()) as *const u8), (141 as i32)) };
        kfree(((hw_ds) as *const core::ffi::c_void));
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_hw_blk_reg_map);
    }
    (*(hw_ds)).idx = idx;
    (*(hw_ds)).scl = cfg;
    _setup_ds_ops((((&raw mut (*(hw_ds)).ops)) as *mut sde_hw_ds_ops), (*((*(hw_ds)).scl)).features);
    if ((*(m)).qseed_hw_rev) != 0 {
        (*((*(hw_ds)).scl)).version = (*(m)).qseed_hw_rev;
    }
    if ((*(cfg)).len) != 0 {
        sde_dbg_reg_register_dump_range(((b"sde\0".as_ptr()) as *const u8), (((((&raw mut (*(cfg)).name)) as *mut u8)) as *const u8), ((((*(hw_ds)).hw).blk_off).wrapping_add((*(cfg)).base)), ((((((*(hw_ds)).hw).blk_off).wrapping_add((*(cfg)).base))).wrapping_add((*(cfg)).len)), ((*(hw_ds)).hw).xin_id);
    }
    return (((&raw mut (*(hw_ds)).hw)) as *mut sde_hw_blk_reg_map);
}

// source line 164
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_ds_destroy(mut hw: *mut sde_hw_blk_reg_map) {
    if !(hw).is_null() {
        kfree(((to_sde_hw_ds(hw)) as *const core::ffi::c_void));
    }
}

