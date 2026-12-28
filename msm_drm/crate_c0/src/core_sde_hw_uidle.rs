// ===========================================================================
// LAYER 1: Module Core Logic — sde_hw_uidle
// Source: qcom/opensource/display-drivers/msm/sde/sde_hw_uidle.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 52
unsafe extern "C" fn _top_offset(mut uidle: u32, mut m: *mut sde_mdss_cfg, mut addr: *mut core::ffi::c_void, mut len: u64, mut b: *mut sde_hw_blk_reg_map) -> *const sde_uidle_cfg {
    if ((((uidle) == (((*(m)).uidle_cfg).id))) && (((((((((*(m)).uidle_cfg).base).wrapping_add(((*(m)).uidle_cfg).len))) as u64)) < (len)))) {
        (*(b)).base_off = addr;
        (*(b)).blk_off = ((*(m)).uidle_cfg).base;
        (*(b)).length = ((*(m)).uidle_cfg).len;
        (*(b)).hw_rev = (*(m)).hw_rev;
        (*(b)).log_mask = (((32768 as i32)) as u32);
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"base:0x%p blk_off:0x%x length:%d hw_rev:0x%x\n\0".as_ptr()) as *const u8), (*(b)).base_off, (*(b)).blk_off, (*(b)).length, (*(b)).hw_rev);
            } else {
                (0 as i32);
            }
        }
        return (((((&raw mut (*(m)).uidle_cfg)) as *mut sde_uidle_cfg)) as *const sde_uidle_cfg);
    }
    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]wrong uidle mapping params, will disable UIDLE!\n\0".as_ptr()) as *const u8), ((b"_top_offset\0".as_ptr()) as *const u8), (71 as i32)) };
    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]base_off:0x%pK id:%d base:0x%x len:%d mmio_len:%ld\n\0".as_ptr()) as *const u8), ((b"_top_offset\0".as_ptr()) as *const u8), (74 as i32), addr, ((*(m)).uidle_cfg).id, ((*(m)).uidle_cfg).base, ((*(m)).uidle_cfg).len, len) };
    ((*(m)).uidle_cfg).uidle_rev = (0 as u32);
    return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *const sde_uidle_cfg);
}

// source line 80
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_uidle_get_status(mut uidle: *mut sde_hw_uidle, mut status: *mut sde_uidle_status) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(uidle)).hw)) as *mut sde_hw_blk_reg_map);
    (*(status)).uidle_danger_status_0 = ((sde_reg_read(c, (((32 as i32)) as u32))) as u32);
    (*(status)).uidle_danger_status_1 = ((sde_reg_read(c, (((36 as i32)) as u32))) as u32);
    (*(status)).uidle_safe_status_0 = ((sde_reg_read(c, (((48 as i32)) as u32))) as u32);
    (*(status)).uidle_safe_status_1 = ((sde_reg_read(c, (((52 as i32)) as u32))) as u32);
    (*(status)).uidle_idle_status_0 = ((sde_reg_read(c, (((56 as i32)) as u32))) as u32);
    (*(status)).uidle_idle_status_1 = ((sde_reg_read(c, (((60 as i32)) as u32))) as u32);
    (*(status)).uidle_fal_status_0 = ((sde_reg_read(c, (((64 as i32)) as u32))) as u32);
    (*(status)).uidle_fal_status_1 = ((sde_reg_read(c, (((68 as i32)) as u32))) as u32);
    (*(status)).uidle_status = ((sde_reg_read(c, (((4 as i32)) as u32))) as u32);
    (*(status)).uidle_en_fal10 = (((if ((((((*(status)).uidle_status) as u64)) & ((4 as u64)))) != 0 { (1 as i32) } else { (0 as i32) })) as u32);
}

// source line 108
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_uidle_get_status_ext1(mut uidle: *mut sde_hw_uidle, mut status: *mut sde_uidle_status) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(uidle)).hw)) as *mut sde_hw_blk_reg_map);
    (*(status)).uidle_danger_status_2 = ((sde_reg_read(c, (((112 as i32)) as u32))) as u32);
    (*(status)).uidle_danger_status_3 = ((sde_reg_read(c, (((128 as i32)) as u32))) as u32);
    (*(status)).uidle_safe_status_2 = ((sde_reg_read(c, (((116 as i32)) as u32))) as u32);
    (*(status)).uidle_safe_status_3 = ((sde_reg_read(c, (((132 as i32)) as u32))) as u32);
    (*(status)).uidle_idle_status_2 = ((sde_reg_read(c, (((120 as i32)) as u32))) as u32);
    (*(status)).uidle_idle_status_3 = ((sde_reg_read(c, (((136 as i32)) as u32))) as u32);
    (*(status)).uidle_fal_status_2 = ((sde_reg_read(c, (((124 as i32)) as u32))) as u32);
    (*(status)).uidle_fal_status_3 = ((sde_reg_read(c, (((140 as i32)) as u32))) as u32);
}

// source line 123
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_uidle_get_cntr(mut uidle: *mut sde_hw_uidle, mut cntr: *mut sde_uidle_cntr) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(uidle)).hw)) as *mut sde_hw_blk_reg_map);
    let mut reg_val: u32 = 0 as u32;
    (*(cntr)).fal1_gate_cntr = ((sde_reg_read(c, (((84 as i32)) as u32))) as u32);
    (*(cntr)).fal10_gate_cntr = ((sde_reg_read(c, (((88 as i32)) as u32))) as u32);
    (*(cntr)).fal_wait_gate_cntr = ((sde_reg_read(c, (((92 as i32)) as u32))) as u32);
    (*(cntr)).fal1_num_transitions_cntr = ((sde_reg_read(c, (((96 as i32)) as u32))) as u32);
    (*(cntr)).fal10_num_transitions_cntr = ((sde_reg_read(c, (((100 as i32)) as u32))) as u32);
    (*(cntr)).min_gate_cntr = ((sde_reg_read(c, (((104 as i32)) as u32))) as u32);
    (*(cntr)).max_gate_cntr = ((sde_reg_read(c, (((108 as i32)) as u32))) as u32);
    reg_val = ((sde_reg_read(c, (((80 as i32)) as u32))) as u32);
    reg_val = ((((((reg_val) as u64)) | ((2147483648 as u64)))) as u32);
    sde_reg_write(c, (((80 as i32)) as u32), reg_val, ((b"UIDLE_GATE_CNTR_CTL\0".as_ptr()) as *const u8));
    reg_val = ((((((reg_val) as u64)) & ((!((2147483648 as u64)))))) as u32);
    sde_reg_write(c, (((80 as i32)) as u32), reg_val, ((b"UIDLE_GATE_CNTR_CTL\0".as_ptr()) as *const u8));
}

// source line 152
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_uidle_setup_cntr(mut uidle: *mut sde_hw_uidle, mut enable: bool) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(uidle)).hw)) as *mut sde_hw_blk_reg_map);
    let mut reg_val: u32 = ((sde_reg_read(c, (((80 as i32)) as u32))) as u32);
    reg_val = ((((((((reg_val) as u64)) & ((!((256 as u64)))))) | ((if (((enable) as i32)) != 0 { (256 as u64) } else { (0 as u64) })))) as u32);
    sde_reg_write(c, (((80 as i32)) as u32), reg_val, ((b"UIDLE_GATE_CNTR_CTL\0".as_ptr()) as *const u8));
}

// source line 163
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_uidle_setup_wd_timer(mut uidle: *mut sde_hw_uidle, mut cfg: *mut sde_uidle_wd_cfg) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(uidle)).hw)) as *mut sde_hw_blk_reg_map);
    let mut val_ctl: u32 = 0 as u32;
    let mut val_ctl2: u32 = 0 as u32;
    let mut val_ld: u32 = 0 as u32;
    val_ctl = ((sde_reg_read(c, (((16 as i32)) as u32))) as u32);
    val_ctl2 = ((sde_reg_read(c, (((20 as i32)) as u32))) as u32);
    val_ld = ((sde_reg_read(c, (((24 as i32)) as u32))) as u32);
    val_ctl = ((((((((val_ctl) as u64)) & ((!((1 as u64)))))) | ((if ((((*(cfg)).clear) as i32)) != 0 { (1 as u64) } else { (0 as u64) })))) as u32);
    val_ctl2 = ((((((((val_ctl2) as u64)) & ((!((1 as u64)))))) | ((if ((((*(cfg)).enable) as i32)) != 0 { (1 as u64) } else { (0 as u64) })))) as u32);
    val_ctl2 = ((((((((val_ctl2) as u64)) & ((!((30 as u64)))))) | ((((((((*(cfg)).granularity) & ((((15 as i32)) as u32)))) << (((1 as i32)) as u32))) as u64)))) as u32);
    val_ctl2 = ((((((((val_ctl2) as u64)) & ((!((256 as u64)))))) | ((if ((*(cfg)).heart_beat) != 0 { (256 as u64) } else { (0 as u64) })))) as u32);
    val_ld = (*(cfg)).load_value;
    sde_reg_write(c, (((16 as i32)) as u32), val_ctl, ((b"UIDLE_WD_TIMER_CTL\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((20 as i32)) as u32), val_ctl2, ((b"UIDLE_WD_TIMER_CTL2\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((24 as i32)) as u32), val_ld, ((b"UIDLE_WD_TIMER_LOAD_VALUE\0".as_ptr()) as *const u8));
}

// source line 187
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_uidle_setup_ctl(mut uidle: *mut sde_hw_uidle, mut cfg: *mut sde_uidle_ctl_cfg) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(uidle)).hw)) as *mut sde_hw_blk_reg_map);
    let mut enable: bool = ((0 as i32)) != 0;
    let mut reg_val: u32 = 0 as u32;
    let mut fal10_veto_regval: u32 = (0 as u32);
    reg_val = ((sde_reg_read(c, (0 as u32))) as u32);
    enable = (((((*(cfg)).uidle_state) > ((0 as u32)))) && ((((*(cfg)).uidle_state) < ((((3 as i32)) as u32)))));
    reg_val = ((((((((reg_val) as u64)) & ((!((2147483648 as u64)))))) | ((if (((enable) as i32)) != 0 { (2147483648 as u64) } else { (0 as u64) })))) as u32);
    reg_val = ((((((((reg_val) as u64)) & ((!((1073741824 as u64)))))) | ((if (((*(cfg)).uidle_state) == ((((1 as i32)) as u32))) { (1073741824 as u64) } else { (0 as u64) })))) as u32);
    reg_val = ((((((((reg_val) as u64)) & ((!((7 as u64)))))) | ((((((*(cfg)).fal10_danger) as u64)) & ((7 as u64)))))) as u32);
    reg_val = ((((((((reg_val) as u64)) & ((!((112 as u64)))))) | ((((((((*(cfg)).fal10_exit_danger) << (((4 as i32)) as u32))) as u64)) & ((112 as u64)))))) as u32);
    reg_val = ((((((((reg_val) as u64)) & ((!((16711680 as u64)))))) | ((((((((*(cfg)).fal10_exit_cnt) << (((16 as i32)) as u32))) as u64)) & ((16711680 as u64)))))) as u32);
    sde_reg_write(c, (0 as u32), reg_val, ((b"UIDLE_CTL\0".as_ptr()) as *const u8));
    if (((!(enable))) || (((((*(cfg)).fal10_override) as i32)) != 0)) {
        { let __old = fal10_veto_regval; let __nv = (__old | ((((2147483649 as u64)) as u32))); fal10_veto_regval = __nv; __nv };
    }
    sde_reg_write(c, (((8 as i32)) as u32), fal10_veto_regval, ((b"UIDLE_FAL10_VETO_OVERRIDE\0".as_ptr()) as *const u8));
}

// source line 219
unsafe extern "C" fn sde_hw_uidle_active_override(mut uidle: *mut sde_hw_uidle, mut enable: bool) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(uidle)).hw)) as *mut sde_hw_blk_reg_map);
    let mut reg_val: u32 = (0 as u32);
    if enable {
        reg_val = (((2147483649 as u64)) as u32);
    }
    sde_reg_write(c, (((12 as i32)) as u32), reg_val, ((b"UIDLE_QACTIVE_HF_OVERRIDE\0".as_ptr()) as *const u8));
}

// source line 237
unsafe extern "C" fn sde_hw_uidle_fal10_override(mut uidle: *mut sde_hw_uidle, mut enable: bool) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(uidle)).hw)) as *mut sde_hw_blk_reg_map);
    let mut reg_val: u32 = (0 as u32);
    if enable {
        reg_val = (((2147483649 as u64)) as u32);
    }
    sde_reg_write(c, (((8 as i32)) as u32), reg_val, ((b"UIDLE_FAL10_VETO_OVERRIDE\0".as_ptr()) as *const u8));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 250
#[inline(always)]
unsafe extern "C" fn _setup_uidle_ops(mut ops: *mut sde_hw_uidle_ops, mut cfg: *const sde_uidle_cfg) {
    let mut cap: u64 = (*(cfg)).features;
    if (!(((*(cfg)).uidle_rev) != 0)) {
        (*(ops)).active_override_enable = Some(sde_hw_uidle_active_override);
        return;
    }
    (*(ops)).set_uidle_ctl = Some(sde_hw_uidle_setup_ctl);
    (*(ops)).setup_wd_timer = Some(sde_hw_uidle_setup_wd_timer);
    (*(ops)).uidle_setup_cntr = Some(sde_hw_uidle_setup_cntr);
    (*(ops)).uidle_get_cntr = Some(sde_hw_uidle_get_cntr);
    (*(ops)).uidle_get_status = Some(sde_hw_uidle_get_status);
    if (((cap) & ((8 as u64)))) != 0 {
        (*(ops)).uidle_get_status_ext1 = Some(sde_hw_uidle_get_status_ext1);
    }
    if (((cap) & ((2 as u64)))) != 0 {
        (*(ops)).active_override_enable = Some(sde_hw_uidle_active_override);
    }
    (*(ops)).uidle_fal10_override = Some(sde_hw_uidle_fal10_override);
}

// source line 275
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_uidle_init(mut idx: u32, mut addr: *mut core::ffi::c_void, mut len: u64, mut m: *mut sde_mdss_cfg) -> *mut sde_hw_uidle {
    let mut c: *mut sde_hw_uidle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_uidle);
    let mut cfg: *const sde_uidle_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_uidle_cfg);
    c = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((136u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((136u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_hw_uidle);
    if (!(!(c).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_hw_uidle);
    }
    cfg = _top_offset(idx, m, addr, len, (((&raw mut (*(c)).hw)) as *mut sde_hw_blk_reg_map));
    if IS_ERR_OR_NULL(((cfg) as *const core::ffi::c_void)) {
        kfree(((c) as *const core::ffi::c_void));
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_hw_uidle);
    }
    (*(c)).idx = idx;
    (*(c)).cap = cfg;
    _setup_uidle_ops((((&raw mut (*(c)).ops)) as *mut sde_hw_uidle_ops), (*(c)).cap);
    sde_dbg_reg_register_dump_range(((b"sde\0".as_ptr()) as *const u8), ((b"uidle\0".as_ptr()) as *const u8), ((*(c)).hw).blk_off, ((((*(c)).hw).blk_off).wrapping_add(((*(c)).hw).length)), (0 as u32));
    return c;
}

