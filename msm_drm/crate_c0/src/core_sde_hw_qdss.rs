// ===========================================================================
// LAYER 1: Module Core Logic — sde_hw_qdss
// Source: qcom/opensource/display-drivers/msm/sde/sde_hw_qdss.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 17
unsafe extern "C" fn _qdss_offset(mut qdss: u32, mut m: *mut sde_mdss_cfg, mut addr: *mut core::ffi::c_void, mut b: *mut sde_hw_blk_reg_map) -> *mut sde_qdss_cfg {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(m)).qdss_count))) { break '__kf_loop_1; }
            if ((qdss) == (((*((((&raw mut (*(m)).qdss)) as *mut sde_qdss_cfg)).wrapping_offset((i) as isize))).id)) {
                (*(b)).base_off = addr;
                (*(b)).blk_off = ((*((((&raw mut (*(m)).qdss)) as *mut sde_qdss_cfg)).wrapping_offset((i) as isize))).base;
                (*(b)).length = ((*((((&raw mut (*(m)).qdss)) as *mut sde_qdss_cfg)).wrapping_offset((i) as isize))).len;
                (*(b)).hw_rev = (*(m)).hw_rev;
                (*(b)).log_mask = (((65536 as i32)) as u32);
                return (((((((&raw mut (*(m)).qdss)) as *mut sde_qdss_cfg)).wrapping_offset((i) as isize))) as *mut sde_qdss_cfg);
            }
        }
    }
    return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_qdss_cfg);
}

// source line 38
unsafe extern "C" fn sde_hw_qdss_enable_qdss_events(mut hw_qdss: *mut sde_hw_qdss, mut enable: bool) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(hw_qdss)).hw)) as *mut sde_hw_blk_reg_map);
    let mut val: u32 = (((if (((enable) as i32)) != 0 { (256 as i32) } else { (0 as i32) })) as u32);
    if !(c).is_null() {
        sde_reg_write(c, (0 as u32), val, ((b"QDSS_CONFIG\0".as_ptr()) as *const u8));
    }
}

// source line 50
unsafe extern "C" fn _setup_qdss_ops(mut ops: *mut sde_hw_qdss_ops) {
    (*(ops)).enable_qdss_events = Some(sde_hw_qdss_enable_qdss_events);
}

// source line 55
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_qdss_init(mut idx: u32, mut addr: *mut core::ffi::c_void, mut m: *mut sde_mdss_cfg) -> *mut sde_hw_blk_reg_map {
    let mut c: *mut sde_hw_qdss = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_qdss);
    let mut cfg: *mut sde_qdss_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_qdss_cfg);
    c = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((56u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((56u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_hw_qdss);
    if (!(!(c).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_hw_blk_reg_map);
    }
    cfg = _qdss_offset(idx, m, addr, (((&raw mut (*(c)).hw)) as *mut sde_hw_blk_reg_map));
    if IS_ERR_OR_NULL(((cfg) as *const core::ffi::c_void)) {
        kfree(((c) as *const core::ffi::c_void));
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_hw_blk_reg_map);
    }
    (*(c)).idx = idx;
    (*(c)).caps = ((cfg) as *const sde_qdss_cfg);
    _setup_qdss_ops((((&raw mut (*(c)).ops)) as *mut sde_hw_qdss_ops));
    sde_dbg_reg_register_dump_range(((b"sde\0".as_ptr()) as *const u8), (((((&raw mut (*(cfg)).name)) as *mut u8)) as *const u8), ((*(c)).hw).blk_off, ((((*(c)).hw).blk_off).wrapping_add(((*(c)).hw).length)), ((*(c)).hw).xin_id);
    return (((&raw mut (*(c)).hw)) as *mut sde_hw_blk_reg_map);
}

// source line 82
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_qdss_destroy(mut hw: *mut sde_hw_blk_reg_map) {
    if !(hw).is_null() {
        kfree(((to_sde_hw_qdss(hw)) as *const core::ffi::c_void));
    }
}

