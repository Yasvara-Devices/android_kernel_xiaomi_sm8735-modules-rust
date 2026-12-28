// ===========================================================================
// LAYER 1: Module Core Logic — sde_hw_vbif
// Source: qcom/opensource/display-drivers/msm/sde/sde_hw_vbif.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 44
unsafe extern "C" fn sde_hw_clear_errors(mut vbif: *mut sde_hw_vbif, mut pnd_errors: *mut u32, mut src_errors: *mut u32) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut pnd: u32 = 0 as u32;
    let mut src: u32 = 0 as u32;
    if (!(!(vbif).is_null())) {
        return;
    }
    c = (((&raw mut (*(vbif)).hw)) as *mut sde_hw_blk_reg_map);
    pnd = ((sde_reg_read(c, (((400 as i32)) as u32))) as u32);
    src = ((sde_reg_read(c, (((404 as i32)) as u32))) as u32);
    if !(pnd_errors).is_null() {
        (*(pnd_errors)) = pnd;
    }
    if !(src_errors).is_null() {
        (*(src_errors)) = src;
    }
    sde_reg_write(c, (((412 as i32)) as u32), ((pnd) | (src)), ((b"VBIF_XIN_CLR_ERR\0".as_ptr()) as *const u8));
}

// source line 64
unsafe extern "C" fn sde_hw_set_mem_type(mut vbif: *mut sde_hw_vbif, mut xin_id: u32, mut value: u32) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut reg_off: u32 = 0 as u32;
    let mut bit_off: u32 = 0 as u32;
    let mut reg_val: u32 = 0 as u32;
    if (((!(!(vbif).is_null()))) || (((xin_id) >= ((((16 as i32)) as u32))))) {
        return;
    }
    c = (((&raw mut (*(vbif)).hw)) as *mut sde_hw_blk_reg_map);
    if ((xin_id) >= ((((8 as i32)) as u32))) {
        { let __old = xin_id; let __nv = __old.wrapping_sub((((8 as i32)) as u32)); xin_id = __nv; __nv };
        reg_off = (((356 as i32)) as u32);
    } else {
        reg_off = (((352 as i32)) as u32);
    }
    bit_off = ((((xin_id) & ((((7 as i32)) as u32)))).wrapping_mul((((4 as i32)) as u32)));
    reg_val = ((sde_reg_read(c, reg_off)) as u32);
    { let __old = reg_val; let __nv = (__old & ((((!((((7 as i32)) << ((bit_off) as u32))))) as u32))); reg_val = __nv; __nv };
    { let __old = reg_val; let __nv = (__old | (((((value) & ((((7 as i32)) as u32)))) << ((bit_off) as u32)))); reg_val = __nv; __nv };
    sde_reg_write(c, reg_off, reg_val, ((b"reg_off\0".as_ptr()) as *const u8));
}

// source line 95
unsafe extern "C" fn sde_hw_set_mem_type_v1(mut vbif: *mut sde_hw_vbif, mut xin_id: u32, mut value: u32) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut reg_val: u32 = 0 as u32;
    if (((!(!(vbif).is_null()))) || (((xin_id) >= ((((16 as i32)) as u32))))) {
        return;
    }
    sde_hw_set_mem_type(vbif, xin_id, value);
    c = (((&raw mut (*(vbif)).hw)) as *mut sde_hw_blk_reg_map);
    reg_val = ((sde_reg_read(c, (((368 as i32)) as u32))) as u32);
    { let __old = reg_val; let __nv = (__old & ((((!((((1 as u64)) << ((xin_id) as u32))))) as u32))); reg_val = __nv; __nv };
    sde_reg_write(c, (((368 as i32)) as u32), (0 as u32), ((b"VBIF_OUT_AXI_ASHARED\0".as_ptr()) as *const u8));
    reg_val = ((sde_reg_read(c, (((372 as i32)) as u32))) as u32);
    { let __old = reg_val; let __nv = (__old & ((((!((((1 as u64)) << ((xin_id) as u32))))) as u32))); reg_val = __nv; __nv };
    sde_reg_write(c, (((372 as i32)) as u32), (0 as u32), ((b"VBIF_OUT_AXI_AINNERSHARED\0".as_ptr()) as *const u8));
}

// source line 119
unsafe extern "C" fn sde_hw_set_limit_conf(mut vbif: *mut sde_hw_vbif, mut xin_id: u32, mut rd: bool, mut limit: u32) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(vbif)).hw)) as *mut sde_hw_blk_reg_map);
    let mut reg_val: u32 = 0 as u32;
    let mut reg_off: u32 = 0 as u32;
    let mut bit_off: u32 = 0 as u32;
    if rd {
        reg_off = (((176 as i32)) as u32);
    } else {
        reg_off = (((192 as i32)) as u32);
    }
    { let __old = reg_off; let __nv = __old.wrapping_add((({ let __a: u32 = xin_id; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((4 as i32)) as u32)))); reg_off = __nv; __nv };
    bit_off = (({ let __a: u32 = xin_id; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }).wrapping_mul((((8 as i32)) as u32)));
    reg_val = ((sde_reg_read(c, reg_off)) as u32);
    { let __old = reg_val; let __nv = (__old & ((((!((((255 as i32)) << ((bit_off) as u32))))) as u32))); reg_val = __nv; __nv };
    { let __old = reg_val; let __nv = (__old | (((limit) << ((bit_off) as u32)))); reg_val = __nv; __nv };
    sde_reg_write(c, reg_off, reg_val, ((b"reg_off\0".as_ptr()) as *const u8));
}

// source line 140
unsafe extern "C" fn sde_hw_get_limit_conf(mut vbif: *mut sde_hw_vbif, mut xin_id: u32, mut rd: bool) -> u32 {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(vbif)).hw)) as *mut sde_hw_blk_reg_map);
    let mut reg_val: u32 = 0 as u32;
    let mut reg_off: u32 = 0 as u32;
    let mut bit_off: u32 = 0 as u32;
    let mut limit: u32 = 0 as u32;
    if rd {
        reg_off = (((176 as i32)) as u32);
    } else {
        reg_off = (((192 as i32)) as u32);
    }
    { let __old = reg_off; let __nv = __old.wrapping_add((({ let __a: u32 = xin_id; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((4 as i32)) as u32)))); reg_off = __nv; __nv };
    bit_off = (({ let __a: u32 = xin_id; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }).wrapping_mul((((8 as i32)) as u32)));
    reg_val = ((sde_reg_read(c, reg_off)) as u32);
    limit = ((((reg_val) >> ((bit_off) as u32))) & ((((255 as i32)) as u32)));
    return limit;
}

// source line 162
unsafe extern "C" fn sde_hw_set_xin_halt(mut vbif: *mut sde_hw_vbif, mut xin_id: u32, mut enable: bool) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(vbif)).hw)) as *mut sde_hw_blk_reg_map);
    let mut reg_val: u32 = ((sde_reg_read(c, (((512 as i32)) as u32))) as u32);
    if enable {
        { let __old = reg_val; let __nv = (__old | ((((((1 as u64)) << ((xin_id) as u32))) as u32))); reg_val = __nv; __nv };
    } else {
        { let __old = reg_val; let __nv = (__old & ((((!((((1 as u64)) << ((xin_id) as u32))))) as u32))); reg_val = __nv; __nv };
    }
    sde_reg_write(c, (((512 as i32)) as u32), reg_val, ((b"VBIF_XIN_HALT_CTRL0\0".as_ptr()) as *const u8));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 179
unsafe extern "C" fn sde_hw_get_xin_halt_status(mut vbif: *mut sde_hw_vbif, mut xin_id: u32) -> bool {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(vbif)).hw)) as *mut sde_hw_blk_reg_map);
    let mut reg_val: u32 = ((sde_reg_read(c, (((516 as i32)) as u32))) as u32);
    return ((if (((((((reg_val) >> (((16 as i32)) as u32))) as u64)) & ((((1 as u64)) << ((xin_id) as u32))))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
}

// source line 190
unsafe extern "C" fn sde_hw_set_axi_halt(mut vbif: *mut sde_hw_vbif) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(vbif)).hw)) as *mut sde_hw_blk_reg_map);
    sde_reg_write(c, (((4 as i32)) as u32), (((1 as u64)) as u32), ((b"VBIF_CLKON\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((520 as i32)) as u32), (((1 as u64)) as u32), ((b"VBIF_AXI_HALT_CTRL0\0".as_ptr()) as *const u8));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 199
unsafe extern "C" fn sde_hw_get_axi_halt_status(mut vbif: *mut sde_hw_vbif) -> i32 {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(vbif)).hw)) as *mut sde_hw_blk_reg_map);
    let mut ctrl: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    let mut val: u32 = 0 as u32;
    ret = { let mut __timeout_us: u64 = (((4000 as i32)) as u64);
let mut __sleep_us: u64 = (((100 as i32)) as u64);
let mut __timeout: i64 = ktime_add_us(ktime_get(), __timeout_us);
let mut ___ret: i32 = 0 as i32;
{
    if ((__sleep_us) != ((0 as u64))) {
        {
        }
    }
}
{
    '__kf_loop_101: loop {
        let mut __expired: bool = (((__timeout_us) != 0) && (((ktime_compare(ktime_get(), __timeout)) > ((0 as i32)))));
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
        ctrl = sde_reg_read(c, (((524 as i32)) as u32));
        if (((((ctrl) as u64)) & ((1 as u64)))) != 0 {
            ___ret = (0 as i32);
            break '__kf_loop_101;
        }
        if __expired {
            ___ret = ((110 as i32)).wrapping_neg();
            break '__kf_loop_101;
        }
        if (__sleep_us) != 0 {
            usleep_range(((((__sleep_us) >> (((2 as i32)) as u32))).wrapping_add((((1 as i32)) as u64))), __sleep_us);
        }
        cpu_relax();
    }
}
___ret };
    if (ret) != 0 {
        val = ((sde_reg_read(c, (((524 as i32)) as u32))) as u32);
        ret = (if (((((val) as u64)) & ((48 as u64)))) != 0 { (0 as i32) } else { ret });
    }
    return ret;
}

// source line 217
unsafe extern "C" fn sde_hw_set_qos_remap(mut vbif: *mut sde_hw_vbif, mut xin_id: u32, mut level: u32, mut rp_remap: u32, mut lvl_remap: u32) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut reg_val: u32 = 0 as u32;
    let mut reg_val_lvl: u32 = 0 as u32;
    let mut mask: u32 = 0 as u32;
    let mut reg_high: u32 = 0 as u32;
    let mut reg_shift: u32 = 0 as u32;
    if (!(!(vbif).is_null())) {
        return;
    }
    c = (((&raw mut (*(vbif)).hw)) as *mut sde_hw_blk_reg_map);
    reg_high = ((((((((xin_id) & ((((8 as i32)) as u32)))) >> (((3 as i32)) as u32))).wrapping_mul((((4 as i32)) as u32)))).wrapping_add(((level).wrapping_mul((((8 as i32)) as u32)))));
    reg_shift = ((((xin_id) & ((((7 as i32)) as u32)))).wrapping_mul((((4 as i32)) as u32)));
    reg_val = ((sde_reg_read(c, (((((1360 as i32)) as u32)).wrapping_add(reg_high)))) as u32);
    reg_val_lvl = ((sde_reg_read(c, (((((1424 as i32)) as u32)).wrapping_add(reg_high)))) as u32);
    mask = (((((7 as i32)) << ((reg_shift) as u32))) as u32);
    { let __old = reg_val; let __nv = (__old & ((!(mask)))); reg_val = __nv; __nv };
    { let __old = reg_val; let __nv = (__old | (((((rp_remap) << ((reg_shift) as u32))) & (mask)))); reg_val = __nv; __nv };
    { let __old = reg_val_lvl; let __nv = (__old & ((!(mask)))); reg_val_lvl = __nv; __nv };
    { let __old = reg_val_lvl; let __nv = (__old | (((((lvl_remap) << ((reg_shift) as u32))) & (mask)))); reg_val_lvl = __nv; __nv };
    sde_reg_write(c, (((((1360 as i32)) as u32)).wrapping_add(reg_high)), reg_val, ((b"VBIF_XINL_QOS_RP_REMAP_000 + reg_high\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((1424 as i32)) as u32)).wrapping_add(reg_high)), reg_val_lvl, ((b"VBIF_XINL_QOS_LVL_REMAP_000 + reg_high\0".as_ptr()) as *const u8));
}

// source line 246
unsafe extern "C" fn sde_hw_set_write_gather_en(mut vbif: *mut sde_hw_vbif, mut xin_id: u32) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut reg_val: u32 = 0 as u32;
    if (((!(!(vbif).is_null()))) || (((xin_id) >= ((((16 as i32)) as u32))))) {
        return;
    }
    c = (((&raw mut (*(vbif)).hw)) as *mut sde_hw_blk_reg_map);
    reg_val = ((sde_reg_read(c, (((172 as i32)) as u32))) as u32);
    { let __old = reg_val; let __nv = (__old | ((((((1 as u64)) << ((xin_id) as u32))) as u32))); reg_val = __nv; __nv };
    sde_reg_write(c, (((172 as i32)) as u32), reg_val, ((b"VBIF_WRITE_GATHER_EN\0".as_ptr()) as *const u8));
}

// source line 261
unsafe extern "C" fn _setup_vbif_ops(mut m: *const sde_mdss_cfg, mut ops: *mut sde_hw_vbif_ops, mut cap: u64) {
    (*(ops)).set_limit_conf = Some(sde_hw_set_limit_conf);
    (*(ops)).get_limit_conf = Some(sde_hw_get_limit_conf);
    (*(ops)).set_axi_halt = Some(sde_hw_set_axi_halt);
    (*(ops)).get_axi_halt_status = Some(sde_hw_get_axi_halt_status);
    (*(ops)).set_xin_halt = Some(sde_hw_set_xin_halt);
    (*(ops)).get_xin_halt_status = Some(sde_hw_get_xin_halt_status);
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (cap))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (cap))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (cap))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        (*(ops)).set_qos_remap = Some(sde_hw_set_qos_remap);
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (cap))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (cap))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (cap))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        (*(ops)).set_mem_type = Some(sde_hw_set_mem_type_v1);
    } else {
        (*(ops)).set_mem_type = Some(sde_hw_set_mem_type);
    }
    (*(ops)).clear_errors = Some(sde_hw_clear_errors);
    (*(ops)).set_write_gather_en = Some(sde_hw_set_write_gather_en);
}

// source line 280
unsafe extern "C" fn _top_offset(mut vbif: u32, mut m: *const sde_mdss_cfg, mut addr: *mut core::ffi::c_void, mut b: *mut sde_hw_blk_reg_map) -> *const sde_vbif_cfg {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(m)).vbif_count))) { break '__kf_loop_1; }
            if ((vbif) == (((*((((&raw const (*(m)).vbif)) as *const sde_vbif_cfg)).wrapping_offset((i) as isize))).id)) {
                (*(b)).base_off = addr;
                (*(b)).blk_off = ((*((((&raw const (*(m)).vbif)) as *const sde_vbif_cfg)).wrapping_offset((i) as isize))).base;
                (*(b)).length = ((*((((&raw const (*(m)).vbif)) as *const sde_vbif_cfg)).wrapping_offset((i) as isize))).len;
                (*(b)).hw_rev = (*(m)).hw_rev;
                (*(b)).log_mask = (((1024 as i32)) as u32);
                return (((((((&raw const (*(m)).vbif)) as *const sde_vbif_cfg)).wrapping_offset((i) as isize))) as *const sde_vbif_cfg);
            }
        }
    }
    return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *const sde_vbif_cfg);
}

// source line 301
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_vbif_init(mut idx: u32, mut addr: *mut core::ffi::c_void, mut m: *const sde_mdss_cfg) -> *mut sde_hw_vbif {
    let mut c: *mut sde_hw_vbif = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_vbif);
    let mut cfg: *const sde_vbif_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_vbif_cfg);
    c = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((152u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((152u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_hw_vbif);
    if (!(!(c).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_hw_vbif);
    }
    cfg = _top_offset(idx, m, addr, (((&raw mut (*(c)).hw)) as *mut sde_hw_blk_reg_map));
    if IS_ERR_OR_NULL(((cfg) as *const core::ffi::c_void)) {
        kfree(((c) as *const core::ffi::c_void));
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_hw_vbif);
    }
    (*(c)).idx = idx;
    (*(c)).cap = cfg;
    _setup_vbif_ops(m, (((&raw mut (*(c)).ops)) as *mut sde_hw_vbif_ops), (*((*(c)).cap)).features);
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(c)).mutex)) as *mut mutex), ((b"&c->mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    return c;
}

// source line 332
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_vbif_destroy(mut vbif: *mut sde_hw_vbif) {
    if !(vbif).is_null() {
        mutex_destroy((((&raw mut (*(vbif)).mutex)) as *mut mutex));
    }
    kfree(((vbif) as *const core::ffi::c_void));
}

