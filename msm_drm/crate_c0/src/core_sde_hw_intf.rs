// ===========================================================================
// LAYER 1: Module Core Logic — sde_hw_intf
// Source: qcom/opensource/display-drivers/msm/sde/sde_hw_intf.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 153
unsafe extern "C" fn _intf_offset(mut intf: u32, mut m: *mut sde_mdss_cfg, mut addr: *mut core::ffi::c_void, mut b: *mut sde_hw_blk_reg_map) -> *mut sde_intf_cfg {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(m)).intf_count))) { break '__kf_loop_1; }
            if ((((intf) == (((*((((&raw mut (*(m)).intf)) as *mut sde_intf_cfg)).wrapping_offset((i) as isize))).id))) && (((((*((((&raw mut (*(m)).intf)) as *mut sde_intf_cfg)).wrapping_offset((i) as isize))).r#type) != ((0 as u32))))) {
                (*(b)).base_off = addr;
                (*(b)).blk_off = ((*((((&raw mut (*(m)).intf)) as *mut sde_intf_cfg)).wrapping_offset((i) as isize))).base;
                (*(b)).length = ((*((((&raw mut (*(m)).intf)) as *mut sde_intf_cfg)).wrapping_offset((i) as isize))).len;
                (*(b)).hw_rev = (*(m)).hw_rev;
                (*(b)).log_mask = (((8 as i32)) as u32);
                return (((((((&raw mut (*(m)).intf)) as *mut sde_intf_cfg)).wrapping_offset((i) as isize))) as *mut sde_intf_cfg);
            }
        }
    }
    return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_intf_cfg);
}

// source line 175
unsafe extern "C" fn sde_hw_intf_avr_trigger(mut ctx: *mut sde_hw_intf) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    if (!(!(ctx).is_null())) {
        return;
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    sde_reg_write(c, (((632 as i32)) as u32), (((1 as i32)) as u32), ((b"INTF_AVR_TRIGGER\0".as_ptr()) as *const u8));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"AVR Triggered\n\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
}

// source line 187
unsafe extern "C" fn sde_hw_intf_avr_setup(mut ctx: *mut sde_hw_intf, mut params: *const intf_timing_params, mut avr_params: *const intf_avr_params) -> i32 {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut hsync_period: u32 = 0 as u32;
    let mut vsync_period: u32 = 0 as u32;
    let mut min_fps: u32 = 0 as u32;
    let mut default_fps: u32 = 0 as u32;
    let mut diff_fps: u32 = 0 as u32;
    let mut vsync_period_slow: u32 = 0 as u32;
    let mut avr_vtotal: u32 = 0 as u32;
    let mut add_porches: u32 = (0 as u32);
    if (((((!(!(ctx).is_null()))) || ((!(!(params).is_null()))))) || ((!(!(avr_params).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid input parameter(s)\n\0".as_ptr()) as *const u8), ((b"sde_hw_intf_avr_setup\0".as_ptr()) as *const u8), (199 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    min_fps = (*(avr_params)).min_fps;
    default_fps = (*(avr_params)).default_fps;
    diff_fps = ((default_fps).wrapping_sub(min_fps));
    hsync_period = (((((((*(params)).hsync_pulse_width).wrapping_add((*(params)).h_back_porch))).wrapping_add((*(params)).width))).wrapping_add((*(params)).h_front_porch));
    vsync_period = (((((((*(params)).vsync_pulse_width).wrapping_add((*(params)).v_back_porch))).wrapping_add((*(params)).height))).wrapping_add((*(params)).v_front_porch));
    if (diff_fps) != 0 {
        add_porches = { let mut x_: u32 = vsync_period;
let mut n_: u32 = diff_fps;
let mut d_: u32 = min_fps;
let mut q: u32 = { let __a: u32 = x_; let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
let mut r: u32 = { let __a: u32 = x_; let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
((((q).wrapping_mul(n_))).wrapping_add({ let __a: u32 = ((r).wrapping_mul(n_)); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) };
    }
    vsync_period_slow = ((vsync_period).wrapping_add(add_porches));
    avr_vtotal = ((vsync_period_slow).wrapping_mul(hsync_period));
    sde_reg_write(c, (((636 as i32)) as u32), avr_vtotal, ((b"INTF_AVR_VTOTAL\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 225
unsafe extern "C" fn sde_hw_intf_avr_ctrl(mut ctx: *mut sde_hw_intf, mut avr_params: *const intf_avr_params) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut avr_mode: u32 = (0 as u32);
    let mut avr_ctrl: u32 = (0 as u32);
    if (((!(!(ctx).is_null()))) || ((!(!(avr_params).is_null())))) {
        return;
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    if ((*(avr_params)).avr_mode) != 0 {
        avr_ctrl = (((1 as u64)) as u32);
        avr_mode = (((if (((*(avr_params)).avr_mode) == ((((2 as i32)) as u32))) { (257 as u64) } else { (0 as u64) })) as u32);
        if ((*(avr_params)).avr_step_lines) != 0 {
            { let __old = avr_mode; let __nv = (__old | ((((*(avr_params)).avr_step_lines) << (((16 as i32)) as u32)))); avr_mode = __nv; __nv };
        }
    }
    if (*(avr_params)).infinite_mode {
        avr_mode = ((((((avr_mode) as u64)) | ((512 as u64)))) as u32);
    }
    if (*(avr_params)).hw_avr_trigger {
        avr_mode = ((((((avr_mode) as u64)) | ((1024 as u64)))) as u32);
    }
    sde_reg_write(c, (((624 as i32)) as u32), avr_ctrl, ((b"INTF_AVR_CONTROL\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((628 as i32)) as u32), avr_mode, ((b"INTF_AVR_MODE\0".as_ptr()) as *const u8));
}

// source line 254
unsafe extern "C" fn sde_hw_intf_raw_te_setup(mut ctx: *mut sde_hw_intf, mut enabled: bool) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut raw_te: u32 = (0 as u32);
    if (!(!(ctx).is_null())) {
        return;
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    if enabled {
        { let __old = raw_te; let __nv = (__old | ((((2 as u64)) as u32))); raw_te = __nv; __nv };
    } else {
        { let __old = raw_te; let __nv = (__old & ((((!((2 as u64)))) as u32))); raw_te = __nv; __nv };
    }
    sde_reg_write(c, (((208 as i32)) as u32), raw_te, ((b"INTF_RSCC_PANIC_CTRL\0".as_ptr()) as *const u8));
}

// source line 272
unsafe extern "C" fn sde_hw_intf_get_avr_status(mut ctx: *mut sde_hw_intf) -> u32 {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut avr_ctrl: u32 = 0 as u32;
    if (!(!(ctx).is_null())) {
        return (0 as u32);
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    avr_ctrl = ((sde_reg_read(c, (((624 as i32)) as u32))) as u32);
    return ((avr_ctrl) >> (((31 as i32)) as u32));
}

// source line 286
unsafe extern "C" fn sde_hw_intf_set_num_avr_step(mut ctx: *mut sde_hw_intf, mut num_avr_step: u32) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    if (!(!(ctx).is_null())) {
        return;
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    sde_reg_write(c, (((1120 as i32)) as u32), ((num_avr_step) & ((((4095 as i32)) as u32))), ((b"MDP_INTF_NUM_AVR_STEP\0".as_ptr()) as *const u8));
}

// source line 299
unsafe extern "C" fn sde_hw_intf_get_cur_num_avr_step(mut ctx: *mut sde_hw_intf) -> u32 {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    if (!(!(ctx).is_null())) {
        return (0 as u32);
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    return ((sde_reg_read(c, (((1124 as i32)) as u32))) as u32);
}

// source line 311
unsafe extern "C" fn _sde_hw_intf_wait_for_esync_disable(mut ctx: *mut sde_hw_intf, mut backup: bool) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    let mut status_bit: u32 = (((if (((backup) as i32)) != 0 { (16 as u64) } else { (8 as u64) })) as u32);
    let mut addr: *mut core::ffi::c_void = (((((((*(c)).base_off) as *mut u8).wrapping_offset(((*(c)).blk_off) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((620 as i32)) as isize) as *mut core::ffi::c_void);
    let mut val: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    rc = { let mut __timeout_us: u64 = (((10000 as i32)) as u64);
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
        val = readl_relaxed(((addr) as *const core::ffi::c_void));
        if (!((((val) & (status_bit))) != 0)) {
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
    if (rc) != 0 {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_hw_intf_wait_for_esync_disable\0".as_ptr()) as *const u8), (321 as i32), ((-1i128) as i32), ((backup) as i32), (60333 as i32), (3235823343 as u32));
    }
}

// source line 324
unsafe extern "C" fn sde_hw_intf_prepare_esync(mut ctx: *mut sde_hw_intf, mut params: *mut intf_esync_params) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    let mut val: u32 = 0 as u32;
    let mut mask: u32 = (((65535 as u64)) as u32);
    val = (((((((*(params)).avr_step_lines) & (mask))) << (((16 as i32)) as u32))) | ((((8 as i32)) as u32)));
    sde_reg_write(c, (((1036 as i32)) as u32), val, ((b"INTF_ESYNC_VSYNC_CTL\0".as_ptr()) as *const u8));
    val = (((((((*(params)).emsync_period_lines) & (mask))) << (((16 as i32)) as u32))) | ((((*(params)).emsync_pulse_width) & (mask))));
    sde_reg_write(c, (((1048 as i32)) as u32), val, ((b"INTF_ESYNC_EMSYNC_CTL\0".as_ptr()) as *const u8));
    val = (((((((*(params)).hsync_period_cycles) & (mask))) << (((16 as i32)) as u32))) | ((((*(params)).hsync_pulse_width) & (mask))));
    sde_reg_write(c, (((1040 as i32)) as u32), val, ((b"INTF_ESYNC_HSYNC_CTL\0".as_ptr()) as *const u8));
    val = (((*(params)).prog_fetch_start) & (mask));
    sde_reg_write(c, (((1032 as i32)) as u32), val, ((b"INTF_ESYNC_MDP_VSYNC_CTL\0".as_ptr()) as *const u8));
    val = (0 as u32);
    sde_reg_write(c, (((1052 as i32)) as u32), val, ((b"INTF_ESYNC_PROG_INIT\0".as_ptr()) as *const u8));
    val = (((*(params)).skew) & (mask));
    sde_reg_write(c, (((1044 as i32)) as u32), val, ((b"INTF_ESYNC_SKEW_CTL\0".as_ptr()) as *const u8));
    val = (((16 as i32)) as u32);
    if (*(params)).align_backup {
        { let __old = val; let __nv = (__old | ((((1792 as i32)) as u32))); val = __nv; __nv };
    }
    sde_reg_write(c, (((1028 as i32)) as u32), val, ((b"INTF_ESYNC_CTRL\0".as_ptr()) as *const u8));
    val = (0 as u32);
    sde_reg_write(c, (((1168 as i32)) as u32), val, ((b"INTF_ESYNC_HYBRID_CTRL\0".as_ptr()) as *const u8));
}

// source line 357
unsafe extern "C" fn sde_hw_intf_enable_esync(mut ctx: *mut sde_hw_intf, mut enable: bool) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    let mut val: u32 = (((if (((enable) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u32);
    sde_reg_write(c, (((1024 as i32)) as u32), val, ((b"INTF_ESYNC_EN\0".as_ptr()) as *const u8));
    if enable {
        sde_reg_write(c, (((1184 as i32)) as u32), (((5 as u64)) as u32), ((b"INTF_ESYNC_TIMESTAMP_CTRL\0".as_ptr()) as *const u8));
    } else {
        sde_reg_write(c, (((1164 as i32)) as u32), (((1 as i32)) as u32), ((b"INTF_ESYNC_SW_RESET\0".as_ptr()) as *const u8));
        _sde_hw_intf_wait_for_esync_disable(ctx, ((0 as i32)) != 0);
        sde_reg_write(c, (((1164 as i32)) as u32), (0 as u32), ((b"INTF_ESYNC_SW_RESET\0".as_ptr()) as *const u8));
    }
}

// source line 374
unsafe extern "C" fn sde_hw_intf_prepare_backup_esync(mut ctx: *mut sde_hw_intf, mut params: *mut intf_esync_params) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    let mut val: u32 = 0 as u32;
    let mut mask: u32 = (((65535 as u64)) as u32);
    val = (((((((*(params)).avr_step_lines) & (mask))) << (((16 as i32)) as u32))) | ((((8 as i32)) as u32)));
    sde_reg_write(c, (((1148 as i32)) as u32), val, ((b"INTF_BKUP_ESYNC_VSYNC_CTL\0".as_ptr()) as *const u8));
    val = (((((*(params)).emsync_pulse_width) & (mask))) | ((((((*(params)).emsync_period_lines) & (mask))) << (((16 as i32)) as u32))));
    sde_reg_write(c, (((1156 as i32)) as u32), val, ((b"INTF_BKUP_ESYNC_EMSYNC_CTL\0".as_ptr()) as *const u8));
    val = (((((*(params)).hsync_pulse_width) & (mask))) | ((((((*(params)).hsync_period_cycles) & (mask))) << (((16 as i32)) as u32))));
    sde_reg_write(c, (((1152 as i32)) as u32), val, ((b"INTF_BKUP_ESYNC_HSYNC_CTL\0".as_ptr()) as *const u8));
    val = (((16 as i32)) as u32);
    if (*(params)).align_backup {
        { let __old = val; let __nv = (__old | ((((1792 as i32)) as u32))); val = __nv; __nv };
    }
    sde_reg_write(c, (((1140 as i32)) as u32), val, ((b"INTF_BKUP_ESYNC_CTRL\0".as_ptr()) as *const u8));
    val = (((1 as i32)) as u32);
    sde_reg_write(c, (((1168 as i32)) as u32), val, ((b"INTF_ESYNC_HYBRID_CTRL\0".as_ptr()) as *const u8));
}

// source line 399
unsafe extern "C" fn sde_hw_intf_enable_backup_esync(mut ctx: *mut sde_hw_intf, mut enable: bool) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    let mut val: u32 = (((if (((enable) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u32);
    sde_reg_write(c, (((1136 as i32)) as u32), val, ((b"INTF_BKUP_ESYNC_EN\0".as_ptr()) as *const u8));
    if (!(enable)) {
        sde_reg_write(c, (((1160 as i32)) as u32), (((1 as i32)) as u32), ((b"INTF_BKUP_ESYNC_SW_RESET\0".as_ptr()) as *const u8));
        _sde_hw_intf_wait_for_esync_disable(ctx, ((1 as i32)) != 0);
        sde_reg_write(c, (((1160 as i32)) as u32), (0 as u32), ((b"INTF_BKUP_ESYNC_SW_RESET\0".as_ptr()) as *const u8));
    }
}

// source line 413
unsafe extern "C" fn sde_hw_intf_wait_for_esync_src_switch(mut ctx: *mut sde_hw_intf, mut backup: bool) -> i32 {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    let mut val: u32 = 0 as u32;
    let mut target: u32 = (((!((!(backup))))) as u32);
    return { let mut __timeout_us: u64 = (((5000 as i32)) as u64);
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
        val = readl_relaxed((((((((((*(c)).base_off) as *mut u8).wrapping_offset(((*(c)).blk_off) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((1168 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        if ((val) == (target)) {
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
}

// source line 424
unsafe extern "C" fn sde_hw_intf_get_esync_timestamp(mut ctx: *mut sde_hw_intf) -> u64 {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    let mut timestamp_lo: u32 = 0 as u32;
    let mut timestamp_hi: u32 = 0 as u32;
    let mut timestamp_total: u64 = 0 as u64;
    timestamp_lo = ((sde_reg_read(c, (((1188 as i32)) as u32))) as u32);
    timestamp_hi = ((sde_reg_read(c, (((1192 as i32)) as u32))) as u32);
    timestamp_total = ((timestamp_hi) as u64);
    timestamp_total = ((((timestamp_total) << (((32 as i32)) as u32))) | (((timestamp_lo) as u64)));
    return timestamp_total;
}

// source line 438
unsafe extern "C" fn sde_hw_intf_enable_infinite_vfp(mut ctx: *mut sde_hw_intf, mut enable: bool) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    let mut val: u32 = (((if (((enable) as i32)) != 0 { (512 as u64) } else { (0 as u64) })) as u32);
    val = ((sde_reg_read(c, (((628 as i32)) as u32))) as u32);
    if enable {
        { let __old = val; let __nv = (__old | ((((512 as u64)) as u32))); val = __nv; __nv };
    }
    sde_reg_write(c, (((628 as i32)) as u32), val, ((b"INTF_AVR_MODE\0".as_ptr()) as *const u8));
}

// source line 451
#[inline(always)]
unsafe extern "C" fn _check_and_set_comp_bit(mut ctx: *mut sde_hw_intf, mut dsc_4hs_merge: bool, mut compression_en: bool, mut intf_cfg2: *mut u32) {
    if (((((((((*((*(ctx)).mdss)).hw_rev) >> (((28 as i32)) as u32))) >= ((7 as u32)))) && ((((compression_en) as i32)) != 0))) || ((((((((*((*(ctx)).mdss)).hw_rev) >> (((28 as i32)) as u32))) == ((6 as u32)))) && ((((dsc_4hs_merge) as i32)) != 0)))) {
        { let __lp = (intf_cfg2) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4096 as u64)) as u32))); *__lp = __nv; __nv };
    } else {
        if (!(compression_en)) {
            { let __lp = (intf_cfg2) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((4096 as u64)))) as u32))); *__lp = __nv; __nv };
        }
    }
}

// source line 461
unsafe extern "C" fn sde_hw_intf_reset_counter(mut ctx: *mut sde_hw_intf) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    sde_reg_write(c, (((176 as i32)) as u32), (((2147483648 as u64)) as u32), ((b"INTF_LINE_COUNT\0".as_ptr()) as *const u8));
}

// source line 468
unsafe extern "C" fn sde_hw_intf_get_panel_vsync_timestamp(mut ctx: *mut sde_hw_intf) -> u64 {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    let mut timestamp_lo: u32 = 0 as u32;
    let mut timestamp_hi: u32 = 0 as u32;
    let mut timestamp: u64 = (0 as u64);
    timestamp_hi = ((sde_reg_read(c, (((536 as i32)) as u32))) as u32);
    timestamp_lo = ((sde_reg_read(c, (((532 as i32)) as u32))) as u32);
    timestamp = ((timestamp_hi) as u64);
    timestamp = ((((timestamp) << (((32 as i32)) as u32))) | (((timestamp_lo) as u64)));
    return timestamp;
}

// source line 482
unsafe extern "C" fn sde_hw_intf_get_vsync_timestamp(mut ctx: *mut sde_hw_intf, mut is_vid: bool) -> u64 {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    let mut timestamp_lo: u32 = 0 as u32;
    let mut timestamp_hi: u32 = 0 as u32;
    let mut timestamp: u64 = (0 as u64);
    let mut reg_ts_0: u32 = 0 as u32;
    let mut reg_ts_1: u32 = 0 as u32;
    if ((((((*((*(ctx)).cap)).features) & ((1024 as u64)))) != 0) && ((((is_vid) as i32)) != 0)) {
        reg_ts_0 = (((540 as i32)) as u32);
        reg_ts_1 = (((544 as i32)) as u32);
    } else {
        reg_ts_0 = (((532 as i32)) as u32);
        reg_ts_1 = (((536 as i32)) as u32);
    }
    timestamp_hi = ((sde_reg_read(c, reg_ts_1)) as u32);
    timestamp_lo = ((sde_reg_read(c, reg_ts_0)) as u32);
    timestamp = ((timestamp_hi) as u64);
    timestamp = ((((timestamp) << (((32 as i32)) as u32))) | (((timestamp_lo) as u64)));
    return timestamp;
}

// source line 505
unsafe extern "C" fn sde_hw_intf_setup_timing_engine(mut ctx: *mut sde_hw_intf, mut p: *const intf_timing_params, mut fmt: *const sde_format, mut align_esync: bool, mut align_avr: bool) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    let mut hsync_period: u32 = 0 as u32;
    let mut vsync_period: u32 = 0 as u32;
    let mut display_v_start: u32 = 0 as u32;
    let mut display_v_end: u32 = 0 as u32;
    let mut hsync_start_x: u32 = 0 as u32;
    let mut hsync_end_x: u32 = 0 as u32;
    let mut hsync_data_start_x: u32 = 0 as u32;
    let mut hsync_data_end_x: u32 = 0 as u32;
    let mut active_h_start: u32 = 0 as u32;
    let mut active_h_end: u32 = 0 as u32;
    let mut active_v_start: u32 = 0 as u32;
    let mut active_v_end: u32 = 0 as u32;
    let mut active_hctl: u32 = 0 as u32;
    let mut display_hctl: u32 = 0 as u32;
    let mut hsync_ctl: u32 = 0 as u32;
    let mut polarity_ctl: u32 = 0 as u32;
    let mut den_polarity: u32 = 0 as u32;
    let mut hsync_polarity: u32 = 0 as u32;
    let mut vsync_polarity: u32 = 0 as u32;
    let mut panel_format: u32 = 0 as u32;
    let mut intf_cfg: u32 = 0 as u32;
    let mut intf_cfg2: u32 = (0 as u32);
    let mut display_data_hctl: u32 = (0 as u32);
    let mut active_data_hctl: u32 = (0 as u32);
    let mut data_width: u32 = 0 as u32;
    let mut dp_intf: bool = ((0 as i32)) != 0;
    let mut hdmi_intf: bool = ((0 as i32)) != 0;
    let mut alignment: u32 = (0 as u32);
    intf_cfg = ((sde_reg_read(c, (((4 as i32)) as u32))) as u32);
    if (((((*((*(ctx)).cap)).r#type) == ((((9 as i32)) as u32)))) || ((((*((*(ctx)).cap)).r#type) == ((((10 as i32)) as u32))))) {
        dp_intf = ((1 as i32)) != 0;
    }
    if (((*((*(ctx)).cap)).r#type) == ((((3 as i32)) as u32))) {
        hdmi_intf = ((1 as i32)) != 0;
    }
    hsync_period = (((((((*(p)).hsync_pulse_width).wrapping_add((*(p)).h_back_porch))).wrapping_add((*(p)).width))).wrapping_add((*(p)).h_front_porch));
    vsync_period = (((((((*(p)).vsync_pulse_width).wrapping_add((*(p)).v_back_porch))).wrapping_add((*(p)).height))).wrapping_add((*(p)).v_front_porch));
    display_v_start = (((((((*(p)).vsync_pulse_width).wrapping_add((*(p)).v_back_porch))).wrapping_mul(hsync_period))).wrapping_add((*(p)).hsync_skew));
    display_v_end = ((((((((vsync_period).wrapping_sub((*(p)).v_front_porch))).wrapping_mul(hsync_period))).wrapping_add((*(p)).hsync_skew))).wrapping_sub((((1 as i32)) as u32)));
    hsync_ctl = ((((hsync_period) << (((16 as i32)) as u32))) | ((*(p)).hsync_pulse_width));
    hsync_start_x = (((*(p)).h_back_porch).wrapping_add((*(p)).hsync_pulse_width));
    hsync_end_x = ((((hsync_period).wrapping_sub((*(p)).h_front_porch))).wrapping_sub((((1 as i32)) as u32)));
    if (((!((*(p)).compression_en))) || (((((*(p)).wide_bus_en) as i32)) != 0)) {
        { let __old = intf_cfg2; let __nv = (__old | ((((16 as u64)) as u32))); intf_cfg2 = __nv; __nv };
    }
    if (*(p)).wide_bus_en {
        { let __old = intf_cfg2; let __nv = (__old | ((((1 as u64)) as u32))); intf_cfg2 = __nv; __nv };
    }
    data_width = (*(p)).width;
    if (*(p)).compression_en {
        if (*(p)).wide_bus_en {
            data_width = { let __a: u32 = (((((*(p)).dce_bytes_per_line).wrapping_add((((6 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((6 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        } else {
            data_width = { let __a: u32 = (((((*(p)).dce_bytes_per_line).wrapping_add((((3 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((3 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        }
    } else {
        if (((!(dp_intf))) && (((((*(p)).wide_bus_en) as i32)) != 0)) {
            data_width = (((*(p)).width) >> (((1 as i32)) as u32));
        } else {
            data_width = (*(p)).width;
        }
    }
    hsync_data_start_x = hsync_start_x;
    hsync_data_end_x = ((((hsync_start_x).wrapping_add(data_width))).wrapping_sub((((1 as i32)) as u32)));
    display_hctl = ((((hsync_end_x) << (((16 as i32)) as u32))) | (hsync_start_x));
    display_data_hctl = ((((hsync_data_end_x) << (((16 as i32)) as u32))) | (hsync_data_start_x));
    if dp_intf {
        { let __old = display_v_start; let __nv = __old.wrapping_add((((*(p)).hsync_pulse_width).wrapping_add((*(p)).h_back_porch))); display_v_start = __nv; __nv };
        { let __old = display_v_end; let __nv = __old.wrapping_sub((*(p)).h_front_porch); display_v_end = __nv; __nv };
    }
    { let __old = intf_cfg; let __nv = (__old | ((((536870912 as u64)) as u32))); intf_cfg = __nv; __nv };
    { let __old = intf_cfg; let __nv = (__old | ((((1073741824 as u64)) as u32))); intf_cfg = __nv; __nv };
    active_h_start = hsync_start_x;
    active_h_end = ((((active_h_start).wrapping_add((*(p)).xres))).wrapping_sub((((1 as i32)) as u32)));
    active_v_start = display_v_start;
    active_v_end = ((((active_v_start).wrapping_add((((*(p)).yres).wrapping_mul(hsync_period))))).wrapping_sub((((1 as i32)) as u32)));
    active_hctl = ((((active_h_end) << (((16 as i32)) as u32))) | (active_h_start));
    if (((((dp_intf) as i32)) != 0) || ((((hdmi_intf) as i32)) != 0)) {
        display_hctl = active_hctl;
        if (*(p)).compression_en {
            active_data_hctl = ((((hsync_start_x).wrapping_add((*(p)).extra_dto_cycles))) << (((16 as i32)) as u32));
            { let __old = active_data_hctl; let __nv = __old.wrapping_add(hsync_start_x); active_data_hctl = __nv; __nv };
            display_data_hctl = active_data_hctl;
        }
    }
    _check_and_set_comp_bit(ctx, (*(p)).dsc_4hs_merge, (*(p)).compression_en, (((&raw mut (intf_cfg2))) as *mut u32));
    den_polarity = (0 as u32);
    if hdmi_intf {
        hsync_polarity = (((if (((*(p)).yres) >= ((((720 as i32)) as u32))) { (0 as i32) } else { (1 as i32) })) as u32);
        vsync_polarity = (((if (((*(p)).yres) >= ((((720 as i32)) as u32))) { (0 as i32) } else { (1 as i32) })) as u32);
    } else {
        if (((*((*(ctx)).cap)).r#type) == ((((10 as i32)) as u32))) {
            hsync_polarity = (*(p)).hsync_polarity;
            vsync_polarity = (*(p)).vsync_polarity;
        } else {
            hsync_polarity = (0 as u32);
            vsync_polarity = (0 as u32);
        }
    }
    polarity_ctl = ((((((den_polarity) << (((2 as i32)) as u32))) | (((vsync_polarity) << (((1 as i32)) as u32))))) | (hsync_polarity));
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0)) {
        panel_format = (((((((((((*((((&raw const (*(fmt)).bits)) as *const u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) | ((((((*((((&raw const (*(fmt)).bits)) as *const u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((2 as i32)) as u32))))) | ((((((*((((&raw const (*(fmt)).bits)) as *const u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((4 as i32)) as u32))))) | ((8448 as i32)))) as u32);
    } else {
        panel_format = (((8511 as i32)) as u32);
    }
    if (*(p)).wide_bus_en {
        { let __old = intf_cfg2; let __nv = (__old | ((((1 as u64)) as u32))); intf_cfg2 = __nv; __nv };
    }
    if ((((((*((*(ctx)).cap)).features) & ((8 as u64)))) != 0) && (((((*(p)).poms_align_vsync) as i32)) != 0)) {
        { let __old = intf_cfg2; let __nv = (__old | ((((65536 as u64)) as u32))); intf_cfg2 = __nv; __nv };
    }
    if align_esync {
        alignment = (((1105 as i32)) as u32);
        if align_avr {
            alignment = (((70 as i32)) as u32);
        }
        { let __old = intf_cfg2; let __nv = (__old | ((((8388608 as u64)) as u32))); intf_cfg2 = __nv; __nv };
    }
    if (((!((((((dp_intf) as i32)) != 0) || ((((hdmi_intf) as i32)) != 0))))) && (((((*((*(ctx)).cap)).features) & ((4194304 as u64)))) != 0)) {
        { let __old = intf_cfg2; let __nv = (__old | ((((16777216 as u64)) as u32))); intf_cfg2 = __nv; __nv };
    }
    if ((((*((*(ctx)).cap)).features) & ((8388608 as u64)))) != 0 {
        { let __old = intf_cfg2; let __nv = (__old | ((((268435456 as u64)) as u32))); intf_cfg2 = __nv; __nv };
    }
    if ((*(ctx)).cfg).split_link_en {
        sde_reg_write(c, (((128 as i32)) as u32), (((3 as i32)) as u32), ((b"INTF_REG_SPLIT_LINK\0".as_ptr()) as *const u8));
    }
    sde_reg_write(c, (((8 as i32)) as u32), hsync_ctl, ((b"INTF_HSYNC_CTL\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((12 as i32)) as u32), ((vsync_period).wrapping_mul(hsync_period)), ((b"INTF_VSYNC_PERIOD_F0\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((20 as i32)) as u32), (((*(p)).vsync_pulse_width).wrapping_mul(hsync_period)), ((b"INTF_VSYNC_PULSE_WIDTH_F0\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((60 as i32)) as u32), display_hctl, ((b"INTF_DISPLAY_HCTL\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((28 as i32)) as u32), display_v_start, ((b"INTF_DISPLAY_V_START_F0\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((36 as i32)) as u32), display_v_end, ((b"INTF_DISPLAY_V_END_F0\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((64 as i32)) as u32), active_hctl, ((b"INTF_ACTIVE_HCTL\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((44 as i32)) as u32), active_v_start, ((b"INTF_ACTIVE_V_START_F0\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((52 as i32)) as u32), active_v_end, ((b"INTF_ACTIVE_V_END_F0\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((68 as i32)) as u32), (*(p)).border_clr, ((b"INTF_BORDER_COLOR\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((72 as i32)) as u32), (*(p)).underflow_clr, ((b"INTF_UNDERFLOW_COLOR\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((76 as i32)) as u32), (*(p)).hsync_skew, ((b"INTF_HSYNC_SKEW\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((80 as i32)) as u32), polarity_ctl, ((b"INTF_POLARITY_CTL\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((168 as i32)) as u32), (((3 as i32)) as u32), ((b"INTF_FRAME_LINE_COUNT_EN\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((4 as i32)) as u32), intf_cfg, ((b"INTF_CONFIG\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((144 as i32)) as u32), panel_format, ((b"INTF_PANEL_FORMAT\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((100 as i32)) as u32), display_data_hctl, ((b"INTF_DISPLAY_DATA_HCTL\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((104 as i32)) as u32), active_data_hctl, ((b"INTF_ACTIVE_DATA_HCTL\0".as_ptr()) as *const u8));
    if align_esync {
        sde_reg_write(c, (((108 as i32)) as u32), alignment, ((b"INTF_TIMING_ENGINE_ALIGN_CTRL\0".as_ptr()) as *const u8));
    }
    sde_reg_write(c, (((96 as i32)) as u32), intf_cfg2, ((b"INTF_CONFIG2\0".as_ptr()) as *const u8));
}

// source line 713
unsafe extern "C" fn sde_hw_intf_enable_timing_engine(mut intf: *mut sde_hw_intf, mut enable: u8) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(intf)).hw)) as *mut sde_hw_blk_reg_map);
    let mut val: u32 = 0 as u32;
    sde_reg_write(c, (0 as u32), ((((((enable) as i32)) != ((0 as i32)))) as u32), ((b"INTF_TIMING_ENGINE_EN\0".as_ptr()) as *const u8));
    if (((((enable) as i32)) != 0) && (((((*((*(intf)).cap)).features) & ((1536 as u64)))) != 0)) {
        val = (((1 as u64)) as u32);
        if ((((*((*(intf)).cap)).features) & ((((17 as i32)) as u64)))) != 0 {
            { let __old = val; let __nv = (__old | ((((16 as u64)) as u32))); val = __nv; __nv };
        }
        sde_reg_write(c, (((528 as i32)) as u32), val, ((b"INTF_VSYNC_TIMESTAMP_CTRL\0".as_ptr()) as *const u8));
    }
}

// source line 731
unsafe extern "C" fn sde_hw_intf_enable_te_level_trigger(mut intf: *mut sde_hw_intf, mut enable: bool) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(intf)).hw)) as *mut sde_hw_blk_reg_map);
    let mut intf_cfg: u32 = (0 as u32);
    intf_cfg = ((sde_reg_read(c, (((4 as i32)) as u32))) as u32);
    if enable {
        { let __old = intf_cfg; let __nv = (__old | ((((4194304 as u64)) as u32))); intf_cfg = __nv; __nv };
    } else {
        { let __old = intf_cfg; let __nv = (__old & ((((!((4194304 as u64)))) as u32))); intf_cfg = __nv; __nv };
    }
    sde_reg_write(c, (((4 as i32)) as u32), intf_cfg, ((b"INTF_CONFIG\0".as_ptr()) as *const u8));
}

// source line 746
unsafe extern "C" fn sde_hw_intf_setup_prg_fetch(mut intf: *mut sde_hw_intf, mut fetch: *const intf_prog_fetch) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(intf)).hw)) as *mut sde_hw_blk_reg_map);
    let mut fetch_enable: i32 = sde_reg_read(c, (((4 as i32)) as u32));
    if ((*(fetch)).enable) != 0 {
        { let __old = fetch_enable; let __nv = (__old | ((((2147483648 as u64)) as i32))); fetch_enable = __nv; __nv };
        sde_reg_write(c, (((368 as i32)) as u32), (*(fetch)).fetch_start, ((b"INTF_PROG_FETCH_START\0".as_ptr()) as *const u8));
    } else {
        { let __old = fetch_enable; let __nv = (__old & ((((!((2147483648 as u64)))) as i32))); fetch_enable = __nv; __nv };
    }
    sde_reg_write(c, (((4 as i32)) as u32), ((fetch_enable) as u32), ((b"INTF_CONFIG\0".as_ptr()) as *const u8));
}

// source line 770
unsafe extern "C" fn sde_hw_intf_setup_prog_dynref(mut intf: *mut sde_hw_intf, mut prog_dr_start_line: u32) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(intf)).hw)) as *mut sde_hw_blk_reg_map);
    sde_reg_write(c, (((1056 as i32)) as u32), prog_dr_start_line, ((b"INTF_PROG_DR_START\0".as_ptr()) as *const u8));
}

// source line 777
unsafe extern "C" fn sde_hw_intf_configure_wd_timer_jitter(mut intf: *mut sde_hw_intf, mut wd_jitter: *mut intf_wd_jitter_params) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut reg: u32 = 0 as u32;
    let mut jitter_ctl: u32 = (0 as u32);
    c = (((&raw mut (*(intf)).hw)) as *mut sde_hw_blk_reg_map);
    sde_reg_write(c, (((548 as i32)) as u32), (((1 as i32)) as u32), ((b"INTF_WD_TIMER_0_JITTER_CTL\0".as_ptr()) as *const u8));
    if ((*(wd_jitter)).jitter) != 0 {
        { let __old = jitter_ctl; let __nv = (__old | ((((((*(wd_jitter)).jitter) & ((((1023 as i32)) as u32)))) << (((16 as i32)) as u32)))); jitter_ctl = __nv; __nv };
    }
    if ((*(wd_jitter)).ltj_max) != 0 {
        sde_reg_write(c, (((556 as i32)) as u32), (*(wd_jitter)).ltj_max, ((b"INTF_WD_TIMER_0_LTJ_MAX\0".as_ptr()) as *const u8));
        sde_reg_write(c, (((552 as i32)) as u32), (*(wd_jitter)).ltj_slope, ((b"INTF_WD_TIMER_0_LTJ_SLOPE\0".as_ptr()) as *const u8));
    }
    reg = ((sde_reg_read(c, (((548 as i32)) as u32))) as u32);
    { let __old = reg; let __nv = (__old | (jitter_ctl)); reg = __nv; __nv };
    sde_reg_write(c, (((548 as i32)) as u32), reg, ((b"INTF_WD_TIMER_0_JITTER_CTL\0".as_ptr()) as *const u8));
    if ((*(wd_jitter)).jitter) != 0 {
        { let __old = reg; let __nv = (__old | ((((2147483648 as u64)) as u32))); reg = __nv; __nv };
    }
    if ((*(wd_jitter)).ltj_max) != 0 {
        { let __old = reg; let __nv = (__old | ((((1073741824 as u64)) as u32))); reg = __nv; __nv };
    }
    sde_reg_write(c, (((548 as i32)) as u32), reg, ((b"INTF_WD_TIMER_0_JITTER_CTL\0".as_ptr()) as *const u8));
    if ((((*((*(intf)).cap)).features) & ((32768 as u64)))) != 0 {
        if ((((((*(wd_jitter)).ltj_step_dir) as i32)) != 0) && (((*(wd_jitter)).ltj_initial_val) != 0)) {
            reg = (((((((((((*(wd_jitter)).ltj_step_dir) as i32)) & ((1 as i32)))) << (((31 as i32)) as u32))) as u32)) | ((((*(wd_jitter)).ltj_initial_val) & ((((2097151 as i32)) as u32)))));
            sde_reg_write(c, (((512 as i32)) as u32), reg, ((b"INTF_WD_TIMER_0_LTJ_CTL\0".as_ptr()) as *const u8));
            (*(wd_jitter)).ltj_step_dir = (0 as u8);
            (*(wd_jitter)).ltj_initial_val = (0 as u32);
        }
        if ((*(wd_jitter)).ltj_fractional_val) != 0 {
            sde_reg_write(c, (((516 as i32)) as u32), (*(wd_jitter)).ltj_fractional_val, ((b"INTF_WD_TIMER_0_LTJ_CTL1\0".as_ptr()) as *const u8));
            (*(wd_jitter)).ltj_fractional_val = (0 as u32);
        }
    }
}

// source line 825
unsafe extern "C" fn sde_hw_intf_read_wd_ltj_ctl(mut intf: *mut sde_hw_intf, mut wd_jitter: *mut intf_wd_jitter_params) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut reg: u32 = 0 as u32;
    c = (((&raw mut (*(intf)).hw)) as *mut sde_hw_blk_reg_map);
    if ((((*((*(intf)).cap)).features) & ((32768 as u64)))) != 0 {
        reg = ((sde_reg_read(c, (((576 as i32)) as u32))) as u32);
        (*(wd_jitter)).ltj_step_dir = ((((((reg) as u64)) & ((2147483648 as u64)))) as u8);
        (*(wd_jitter)).ltj_initial_val = ((reg) & ((((2097151 as i32)) as u32)));
        reg = ((sde_reg_read(c, (((580 as i32)) as u32))) as u32);
        (*(wd_jitter)).ltj_fractional_val = ((reg) & ((((65535 as i32)) as u32)));
    }
}

// source line 843
unsafe extern "C" fn sde_hw_intf_setup_dpu_sync_prog_intf_offset(mut intf: *mut sde_hw_intf, mut fetch: *const intf_prog_fetch) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(intf)).hw)) as *mut sde_hw_blk_reg_map);
    let mut fetch_start: u32 = (if ((((*(fetch)).enable) as i32)) != 0 { (*(fetch)).fetch_start } else { (0 as u32) });
    sde_reg_write(c, (((404 as i32)) as u32), fetch_start, ((b"INTF_DPU_SYNC_PROG_INTF_OFFSET_EN\0".as_ptr()) as *const u8));
}

// source line 853
unsafe extern "C" fn sde_hw_intf_enable_dpu_sync_ctrl(mut intf: *mut sde_hw_intf, mut timing_en_mux_sel: u32) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(intf)).hw)) as *mut sde_hw_blk_reg_map);
    let mut dpu_sync_ctrl: u32 = ((sde_reg_read(c, (((400 as i32)) as u32))) as u32);
    if (timing_en_mux_sel) != 0 {
        { let __old = dpu_sync_ctrl; let __nv = (__old | ((((1 as u64)) as u32))); dpu_sync_ctrl = __nv; __nv };
    } else {
        { let __old = dpu_sync_ctrl; let __nv = (__old & ((((!((1 as u64)))) as u32))); dpu_sync_ctrl = __nv; __nv };
    }
    if (timing_en_mux_sel) != 0 {
        sde_reg_write(c, (((400 as i32)) as u32), dpu_sync_ctrl, ((b"INTF_DPU_SYNC_CTRL\0".as_ptr()) as *const u8));
    } else {
        sde_reg_write(c, (0 as u32), (((1 as i32)) as u32), ((b"INTF_TIMING_ENGINE_EN\0".as_ptr()) as *const u8));
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
        sde_reg_write(c, (((400 as i32)) as u32), dpu_sync_ctrl, ((b"INTF_DPU_SYNC_CTRL\0".as_ptr()) as *const u8));
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
    }
}

// source line 877
unsafe extern "C" fn sde_hw_intf_setup_vsync_source(mut intf: *mut sde_hw_intf, mut frame_rate: u32) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut reg: u32 = (0 as u32);
    if (!(!(intf).is_null())) {
        return;
    }
    c = (((&raw mut (*(intf)).hw)) as *mut sde_hw_blk_reg_map);
    reg = { let __a: u32 = (((19200000 as i32)) as u32); let __b: u32 = (((((16 as i32)) as u32)).wrapping_mul(frame_rate)); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    sde_reg_write(c, (((568 as i32)) as u32), reg, ((b"INTF_WD_TIMER_0_LOAD_VALUE\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((560 as i32)) as u32), (((1 as u64)) as u32), ((b"INTF_WD_TIMER_0_CTL\0".as_ptr()) as *const u8));
    reg = (((256 as u64)) as u32);
    { let __old = reg; let __nv = (__old | ((((1 as u64)) as u32))); reg = __nv; __nv };
    { let __old = reg; let __nv = (__old | ((((2 as u64)) as u32))); reg = __nv; __nv };
    sde_reg_write(c, (((564 as i32)) as u32), reg, ((b"INTF_WD_TIMER_0_CTL2\0".as_ptr()) as *const u8));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 900
unsafe extern "C" fn sde_hw_intf_bind_pingpong_blk(mut intf: *mut sde_hw_intf, mut enable: bool, mut pp: u32) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut mux_cfg: u32 = 0 as u32;
    if (!(!(intf).is_null())) {
        return;
    }
    c = (((&raw mut (*(intf)).hw)) as *mut sde_hw_blk_reg_map);
    if enable {
        mux_cfg = ((sde_reg_read(c, (((604 as i32)) as u32))) as u32);
        { let __old = mux_cfg; let __nv = (__old & ((((!((15 as i32)))) as u32))); mux_cfg = __nv; __nv };
        { let __old = mux_cfg; let __nv = (__old | (((((pp).wrapping_sub((((1 as i32)) as u32)))) & ((((7 as i32)) as u32))))); mux_cfg = __nv; __nv };
        if ((*(intf)).cfg).split_link_en {
            mux_cfg = (((65536 as i32)) as u32);
        }
    } else {
        mux_cfg = (((983055 as i32)) as u32);
    }
    sde_reg_write(c, (((604 as i32)) as u32), mux_cfg, ((b"INTF_MUX\0".as_ptr()) as *const u8));
}

// source line 927
unsafe extern "C" fn sde_hw_intf_get_frame_count(mut intf: *mut sde_hw_intf) -> u32 {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(intf)).hw)) as *mut sde_hw_blk_reg_map);
    let mut en: bool = (((((((sde_reg_read(c, (((692 as i32)) as u32))) as u64)) & ((2147483648 as u64)))) | (((((sde_reg_read(c, (((4 as i32)) as u32))) as u64)) & ((2147483648 as u64)))))) != 0;
    if (((((en) as i32)) != 0) && (((((*((*(intf)).cap)).features) & ((2048 as u64)))) != 0)) {
        return ((sde_reg_read(c, (((164 as i32)) as u32))) as u32);
    } else {
        return ((sde_reg_read(c, (((172 as i32)) as u32))) as u32);
    }
    0 as u32
}

// source line 945
unsafe extern "C" fn sde_hw_intf_get_status(mut intf: *mut sde_hw_intf, mut s: *mut intf_status) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(intf)).hw)) as *mut sde_hw_blk_reg_map);
    (*(s)).is_en = ((sde_reg_read(c, (0 as u32))) as u8);
    if ((*(s)).is_en) != 0 {
        (*(s)).frame_count = ((sde_reg_read(c, (((172 as i32)) as u32))) as u32);
        (*(s)).line_count = ((((sde_reg_read(c, (((176 as i32)) as u32))) & ((65535 as i32)))) as u32);
    } else {
        (*(s)).line_count = (0 as u32);
        (*(s)).frame_count = (0 as u32);
    }
}

// source line 961
unsafe extern "C" fn sde_hw_intf_v1_get_status(mut intf: *mut sde_hw_intf, mut s: *mut intf_status) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(intf)).hw)) as *mut sde_hw_blk_reg_map);
    (*(s)).is_en = ((((((sde_reg_read(c, (((620 as i32)) as u32))) as u64)) & ((1 as u64)))) as u8);
    (*(s)).is_prog_fetch_en = (((((sde_reg_read(c, (((4 as i32)) as u32))) as u64)) & ((2147483648 as u64)))) != 0;
    (*(s)).intf_status_val = ((sde_reg_read(c, (((620 as i32)) as u32))) as u32);
    if ((((*((*(intf)).cap)).features) & ((8192 as u64)))) != 0 {
        (*(s)).esync_vsync_counter = ((sde_reg_read(c, (((1196 as i32)) as u32))) as u32);
        (*(s)).esync_emsync_counter = ((sde_reg_read(c, (((1200 as i32)) as u32))) as u32);
    }
    if ((*(s)).is_en) != 0 {
        (*(s)).frame_count = sde_hw_intf_get_frame_count(intf);
        (*(s)).line_count = ((((sde_reg_read(c, (((176 as i32)) as u32))) & ((65535 as i32)))) as u32);
    } else {
        (*(s)).line_count = (0 as u32);
        (*(s)).frame_count = (0 as u32);
    }
}

// source line 985
unsafe extern "C" fn sde_hw_intf_setup_misr(mut intf: *mut sde_hw_intf, mut enable: bool, mut frame_count: u32) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(intf)).hw)) as *mut sde_hw_blk_reg_map);
    let mut config: u32 = (0 as u32);
    sde_reg_write(c, (((384 as i32)) as u32), (((1024 as u64)) as u32), ((b"INTF_MISR_CTRL\0".as_ptr()) as *const u8));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    if enable {
        config = ((((((((((((frame_count) & ((((255 as i32)) as u32)))) as u64)) | ((256 as u64)))) | ((2147483648 as u64)))) | ((16777216 as u64)))) as u32);
    }
    sde_reg_write(c, (((384 as i32)) as u32), config, ((b"INTF_MISR_CTRL\0".as_ptr()) as *const u8));
}

// source line 1004
unsafe extern "C" fn sde_hw_intf_collect_misr(mut intf: *mut sde_hw_intf, mut nonblock: bool, mut misr_value: *mut u32) -> i32 {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(intf)).hw)) as *mut sde_hw_blk_reg_map);
    let mut ctrl: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    if (!(!(misr_value).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    ctrl = ((sde_reg_read(c, (((384 as i32)) as u32))) as u32);
    if (!(nonblock)) {
        if (((((ctrl) as u64)) & ((256 as u64)))) != 0 {
            rc = { let mut __timeout_us: u64 = (((84000 as i32)) as u64);
let mut __sleep_us: u64 = (((500 as i32)) as u64);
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
        ctrl = ((sde_reg_read(c, (((384 as i32)) as u32))) as u32);
        if ((((((ctrl) as u64)) & ((512 as u64)))) > ((0 as u64))) {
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
            if (rc) != 0 {
                return rc;
            }
        } else {
            return ((22 as i32)).wrapping_neg();
        }
    }
    (*(misr_value)) = ((sde_reg_read(c, (((388 as i32)) as u32))) as u32);
    return rc;
}

// source line 1030
unsafe extern "C" fn sde_hw_intf_get_line_count(mut intf: *mut sde_hw_intf) -> u32 {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    if (!(!(intf).is_null())) {
        return (0 as u32);
    }
    c = (((&raw mut (*(intf)).hw)) as *mut sde_hw_blk_reg_map);
    return ((((sde_reg_read(c, (((176 as i32)) as u32))) & ((65535 as i32)))) as u32);
}

// source line 1042
unsafe extern "C" fn sde_hw_intf_get_underrun_line_count(mut intf: *mut sde_hw_intf) -> u32 {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut hsync_period: u32 = 0 as u32;
    if (!(!(intf).is_null())) {
        return (0 as u32);
    }
    c = (((&raw mut (*(intf)).hw)) as *mut sde_hw_blk_reg_map);
    hsync_period = ((sde_reg_read(c, (((8 as i32)) as u32))) as u32);
    hsync_period = ((((hsync_period) & ((4294901760 as u32)))) >> (((16 as i32)) as u32));
    return (if (hsync_period) != 0 { { let __a: u32 = ((sde_reg_read(c, (((616 as i32)) as u32))) as u32); let __b: u32 = hsync_period; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b } } else { (3954043821 as u32) });
}

// source line 1059
unsafe extern "C" fn sde_hw_intf_get_intr_status(mut intf: *mut sde_hw_intf) -> u32 {
    if (!(!(intf).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    return ((sde_reg_read((((&raw mut (*(intf)).hw)) as *mut sde_hw_blk_reg_map), (((452 as i32)) as u32))) as u32);
}

// source line 1067
unsafe extern "C" fn sde_hw_intf_setup_te_config(mut intf: *mut sde_hw_intf, mut te: *mut sde_hw_tear_check) -> i32 {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut cfg: u32 = (0 as u32);
    let mut val: u32 = 0 as u32;
    let mut tearcheck_spinlock: spinlock = core::mem::zeroed::<spinlock>();
    if (!(!(intf).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        spinlock_check((((&raw mut (tearcheck_spinlock))) as *mut spinlock));
        (*((((&raw mut (tearcheck_spinlock))) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    c = (((&raw mut (*(intf)).hw)) as *mut sde_hw_blk_reg_map);
    if ((*(te)).hw_vsync_mode) != 0 {
        { let __old = cfg; let __nv = (__old | ((((1048576 as u64)) as u32))); cfg = __nv; __nv };
    }
    { let __old = cfg; let __nv = (__old | ((*(te)).vsync_count)); cfg = __nv; __nv };
    spin_lock((((&raw mut (tearcheck_spinlock))) as *mut spinlock));
    val = (((((*(te)).start_pos).wrapping_add((*(te)).sync_threshold_start))).wrapping_add((((1 as i32)) as u32)));
    sde_reg_write(c, (((648 as i32)) as u32), cfg, ((b"INTF_TEAR_SYNC_CONFIG_VSYNC\0".as_ptr()) as *const u8));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    sde_reg_write(c, (((652 as i32)) as u32), (*(te)).sync_cfg_height, ((b"INTF_TEAR_SYNC_CONFIG_HEIGHT\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((660 as i32)) as u32), (*(te)).vsync_init_val, ((b"INTF_TEAR_VSYNC_INIT_VAL\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((676 as i32)) as u32), (*(te)).rd_ptr_irq, ((b"INTF_TEAR_RD_PTR_IRQ\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((680 as i32)) as u32), (*(te)).wr_ptr_irq, ((b"INTF_TEAR_WR_PTR_IRQ\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((672 as i32)) as u32), (*(te)).start_pos, ((b"INTF_TEAR_START_POS\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((696 as i32)) as u32), (*(te)).detect_ctrl, ((b"INTF_TEAR_TEAR_DETECT_CTRL\0".as_ptr()) as *const u8));
    if ((((*((*(intf)).cap)).features) & ((16 as u64)))) != 0 {
        sde_reg_write(c, (((736 as i32)) as u32), (((((*(te)).sync_threshold_continue) & ((4294901760 as u32)))) | ((((*(te)).sync_threshold_start) >> (((16 as i32)) as u32)))), ((b"INTF_TEAR_SYNC_THRESH_EXT\0".as_ptr()) as *const u8));
    }
    sde_reg_write(c, (((668 as i32)) as u32), (((((*(te)).sync_threshold_continue) << (((16 as i32)) as u32))) | ((((*(te)).sync_threshold_start) & ((((65535 as i32)) as u32))))), ((b"INTF_TEAR_SYNC_THRESH\0".as_ptr()) as *const u8));
    { let __old = cfg; let __nv = (__old | ((((524288 as u64)) as u32))); cfg = __nv; __nv };
    sde_reg_write(c, (((648 as i32)) as u32), cfg, ((b"INTF_TEAR_SYNC_CONFIG_VSYNC\0".as_ptr()) as *const u8));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    if ((((*((*(intf)).cap)).features) & ((16 as u64)))) != 0 {
        sde_reg_write(c, (((740 as i32)) as u32), ((val) >> (((16 as i32)) as u32)), ((b"INTF_TEAR_SYNC_WRCOUNT_EXT\0".as_ptr()) as *const u8));
    }
    sde_reg_write(c, (((656 as i32)) as u32), ((val) & ((((65535 as i32)) as u32))), ((b"INTF_TEAR_SYNC_WRCOUNT\0".as_ptr()) as *const u8));
    spin_unlock((((&raw mut (tearcheck_spinlock))) as *mut spinlock));
    return (0 as i32);
}

// source line 1119
unsafe extern "C" fn sde_hw_intf_setup_autorefresh_config(mut intf: *mut sde_hw_intf, mut cfg: *mut sde_hw_autorefresh) -> i32 {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut refresh_cfg: u32 = 0 as u32;
    if (((!(!(intf).is_null()))) || ((!(!(cfg).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    c = (((&raw mut (*(intf)).hw)) as *mut sde_hw_blk_reg_map);
    refresh_cfg = ((sde_reg_read(c, (((692 as i32)) as u32))) as u32);
    if (*(cfg)).enable {
        refresh_cfg = (((((2147483648 as u64)) | ((((*(cfg)).frame_count) as u64)))) as u32);
    } else {
        { let __old = refresh_cfg; let __nv = (__old & ((((!((2147483648 as u64)))) as u32))); refresh_cfg = __nv; __nv };
    }
    sde_reg_write(c, (((692 as i32)) as u32), refresh_cfg, ((b"INTF_TEAR_AUTOREFRESH_CONFIG\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 1141
unsafe extern "C" fn sde_hw_intf_get_autorefresh_config(mut intf: *mut sde_hw_intf, mut cfg: *mut sde_hw_autorefresh) -> i32 {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut val: u32 = 0 as u32;
    if (((!(!(intf).is_null()))) || ((!(!(cfg).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    c = (((&raw mut (*(intf)).hw)) as *mut sde_hw_blk_reg_map);
    val = ((sde_reg_read(c, (((692 as i32)) as u32))) as u32);
    (*(cfg)).enable = (((((((val) as u64)) & ((2147483648 as u64)))) >> (((31 as i32)) as u32))) != 0;
    (*(cfg)).frame_count = ((val) & ((((65535 as i32)) as u32)));
    return (0 as i32);
}

// source line 1158
unsafe extern "C" fn sde_hw_intf_get_autorefresh_status(mut intf: *mut sde_hw_intf) -> u32 {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut val: u32 = 0 as u32;
    c = (((&raw mut (*(intf)).hw)) as *mut sde_hw_blk_reg_map);
    val = ((sde_reg_read(c, (((704 as i32)) as u32))) as u32);
    return val;
}

// source line 1169
unsafe extern "C" fn sde_hw_intf_poll_timeout_wr_ptr(mut intf: *mut sde_hw_intf, mut timeout_us: u32) -> i32 {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut val: u32 = 0 as u32;
    let mut mask: u32 = (0 as u32);
    if (!(!(intf).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((*((*(intf)).cap)).features) & ((16 as u64)))) != 0 {
        mask = (4294967295 as u32);
    } else {
        mask = (((65535 as i32)) as u32);
    }
    c = (((&raw mut (*(intf)).hw)) as *mut sde_hw_blk_reg_map);
    return { let mut __timeout_us: u64 = ((timeout_us) as u64);
let mut __sleep_us: u64 = (((10 as i32)) as u64);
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
        val = ((sde_reg_read(c, (((688 as i32)) as u32))) as u32);
        if ((((val) & (mask))) >= ((((1 as i32)) as u32))) {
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
}

// source line 1188
unsafe extern "C" fn sde_hw_intf_enable_te(mut intf: *mut sde_hw_intf, mut enable: bool) -> i32 {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut val: u32 = (0 as u32);
    if (!(!(intf).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    c = (((&raw mut (*(intf)).hw)) as *mut sde_hw_blk_reg_map);
    if enable {
        { let __old = val; let __nv = (__old | ((((1 as u64)) as u32))); val = __nv; __nv };
    }
    if ((((*((*(intf)).cap)).features) & ((32 as u64)))) != 0 {
        { let __old = val; let __nv = (__old | ((((8 as u64)) as u32))); val = __nv; __nv };
    }
    sde_reg_write(c, (((644 as i32)) as u32), val, ((b"INTF_TEAR_TEAR_CHECK_EN\0".as_ptr()) as *const u8));
    if (((((enable) as i32)) != 0) && (((((*((*(intf)).cap)).features) & ((1536 as u64)))) != 0)) {
        val = (((1 as u64)) as u32);
        if ((((*((*(intf)).cap)).features) & ((((17 as i32)) as u64)))) != 0 {
            { let __old = val; let __nv = (__old | ((((32 as u64)) as u32))); val = __nv; __nv };
        }
        sde_reg_write(c, (((528 as i32)) as u32), val, ((b"INTF_VSYNC_TIMESTAMP_CTRL\0".as_ptr()) as *const u8));
    }
    return (0 as i32);
}

// source line 1218
unsafe extern "C" fn sde_hw_intf_enable_te_level_mode(mut intf: *mut sde_hw_intf, mut enable: bool) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(intf)).hw)) as *mut sde_hw_blk_reg_map);
    let mut val: u32 = (0 as u32);
    val = ((sde_reg_read(c, (((644 as i32)) as u32))) as u32);
    if enable {
        { let __old = val; let __nv = (__old | ((((128 as u64)) as u32))); val = __nv; __nv };
    } else {
        { let __old = val; let __nv = (__old & ((((!((128 as u64)))) as u32))); val = __nv; __nv };
    }
    sde_reg_write(c, (((644 as i32)) as u32), val, ((b"INTF_TEAR_TEAR_CHECK_EN\0".as_ptr()) as *const u8));
}

// source line 1233
unsafe extern "C" fn sde_hw_intf_update_te(mut intf: *mut sde_hw_intf, mut te: *mut sde_hw_tear_check) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut cfg: i32 = 0 as i32;
    if (((!(!(intf).is_null()))) || ((!(!(te).is_null())))) {
        return;
    }
    c = (((&raw mut (*(intf)).hw)) as *mut sde_hw_blk_reg_map);
    cfg = sde_reg_read(c, (((668 as i32)) as u32));
    { let __old = cfg; let __nv = (__old & ((!((65535 as i32))))); cfg = __nv; __nv };
    { let __old = cfg; let __nv = (__old | ((((*(te)).sync_threshold_start) as i32))); cfg = __nv; __nv };
    sde_reg_write(c, (((668 as i32)) as u32), ((cfg) as u32), ((b"INTF_TEAR_SYNC_THRESH\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((672 as i32)) as u32), (*(te)).start_pos, ((b"INTF_TEAR_START_POS\0".as_ptr()) as *const u8));
}

// source line 1250
unsafe extern "C" fn sde_hw_intf_connect_external_te(mut intf: *mut sde_hw_intf, mut enable_external_te: bool) -> i32 {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(intf)).hw)) as *mut sde_hw_blk_reg_map);
    let mut cfg: u32 = 0 as u32;
    let mut orig: i32 = 0 as i32;
    if (!(!(intf).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    c = (((&raw mut (*(intf)).hw)) as *mut sde_hw_blk_reg_map);
    cfg = ((sde_reg_read(c, (((648 as i32)) as u32))) as u32);
    orig = (((((((cfg) as u64)) & ((1048576 as u64)))) != 0) as i32);
    if enable_external_te {
        { let __old = cfg; let __nv = (__old | ((((1048576 as u64)) as u32))); cfg = __nv; __nv };
    } else {
        { let __old = cfg; let __nv = (__old & ((((!((1048576 as u64)))) as u32))); cfg = __nv; __nv };
    }
    sde_reg_write(c, (((648 as i32)) as u32), cfg, ((b"INTF_TEAR_SYNC_CONFIG_VSYNC\0".as_ptr()) as *const u8));
    return orig;
}

// source line 1272
unsafe extern "C" fn sde_hw_intf_update_tearcheck_vsync_count(mut intf: *mut sde_hw_intf, mut val: u32) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(intf)).hw)) as *mut sde_hw_blk_reg_map);
    let mut cfg: u32 = 0 as u32;
    if (!(!(intf).is_null())) {
        return;
    }
    c = (((&raw mut (*(intf)).hw)) as *mut sde_hw_blk_reg_map);
    cfg = ((sde_reg_read(c, (((648 as i32)) as u32))) as u32);
    { let __old = cfg; let __nv = (__old & ((((!((1048576 as u64)))) as u32))); cfg = __nv; __nv };
    sde_reg_write(c, (((648 as i32)) as u32), cfg, ((b"INTF_TEAR_SYNC_CONFIG_VSYNC\0".as_ptr()) as *const u8));
    cfg = ((val) & ((((524287 as i32)) as u32)));
    { let __old = cfg; let __nv = (__old | ((((1572864 as u64)) as u32))); cfg = __nv; __nv };
    sde_reg_write(c, (((648 as i32)) as u32), cfg, ((b"INTF_TEAR_SYNC_CONFIG_VSYNC\0".as_ptr()) as *const u8));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 1295
unsafe extern "C" fn sde_hw_intf_get_vsync_info(mut intf: *mut sde_hw_intf, mut info: *mut sde_hw_pp_vsync_info) -> i32 {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(intf)).hw)) as *mut sde_hw_blk_reg_map);
    let mut val: u32 = 0 as u32;
    if (((!(!(intf).is_null()))) || ((!(!(info).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    c = (((&raw mut (*(intf)).hw)) as *mut sde_hw_blk_reg_map);
    val = ((sde_reg_read(c, (((660 as i32)) as u32))) as u32);
    if ((((*((*(intf)).cap)).features) & ((16 as u64)))) != 0 {
        (*(info)).rd_ptr_init_val = val;
    } else {
        (*(info)).rd_ptr_init_val = ((val) & ((((65535 as i32)) as u32)));
    }
    val = ((sde_reg_read(c, (((664 as i32)) as u32))) as u32);
    (*(info)).rd_ptr_frame_count = ((((val) & ((4294901760 as u32)))) >> (((16 as i32)) as u32));
    (*(info)).rd_ptr_line_count = ((val) & ((((65535 as i32)) as u32)));
    if ((((*((*(intf)).cap)).features) & ((16 as u64)))) != 0 {
        val = ((sde_reg_read(c, (((732 as i32)) as u32))) as u32);
        { let __lp = ((&raw mut (*(info)).rd_ptr_line_count)) as *mut u32; let __old = *__lp; let __nv = (__old | (((val) << (((16 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    val = ((sde_reg_read(c, (((688 as i32)) as u32))) as u32);
    (*(info)).wr_ptr_line_count = val;
    val = sde_hw_intf_get_frame_count(intf);
    (*(info)).intf_frame_count = val;
    return (0 as i32);
}

// source line 1330
unsafe extern "C" fn sde_hw_intf_v1_check_and_reset_tearcheck(mut intf: *mut sde_hw_intf, mut status: *mut intf_tear_status) -> i32 {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(intf)).hw)) as *mut sde_hw_blk_reg_map);
    let mut start_pos: u32 = 0 as u32;
    let mut val: u32 = 0 as u32;
    if (((!(!(intf).is_null()))) || ((!(!(status).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    c = (((&raw mut (*(intf)).hw)) as *mut sde_hw_blk_reg_map);
    (*(status)).read_line_count = ((sde_reg_read(c, (((664 as i32)) as u32))) as u32);
    if ((((*((*(intf)).cap)).features) & ((16 as u64)))) != 0 {
        { let __lp = ((&raw mut (*(status)).read_line_count)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sde_reg_read(c, (((732 as i32)) as u32))) << (((16 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    }
    start_pos = ((sde_reg_read(c, (((672 as i32)) as u32))) as u32);
    val = ((sde_reg_read(c, (((656 as i32)) as u32))) as u32);
    (*(status)).write_frame_count = ((val) >> (((16 as i32)) as u32));
    (*(status)).write_line_count = start_pos;
    if ((((*((*(intf)).cap)).features) & ((16 as u64)))) != 0 {
        val = (((((*(status)).write_line_count) & ((4294901760 as u32)))) >> (((16 as i32)) as u32));
        sde_reg_write(c, (((740 as i32)) as u32), val, ((b"INTF_TEAR_SYNC_WRCOUNT_EXT\0".as_ptr()) as *const u8));
    }
    val = (((((*(status)).write_frame_count) << (((16 as i32)) as u32))) | ((((*(status)).write_line_count) & ((((65535 as i32)) as u32)))));
    sde_reg_write(c, (((656 as i32)) as u32), val, ((b"INTF_TEAR_SYNC_WRCOUNT\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 1360
unsafe extern "C" fn sde_hw_intf_override_tear_rd_ptr_val(mut intf: *mut sde_hw_intf, mut adjusted_rd_ptr_val: u32) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    if (((!(!(intf).is_null()))) || ((!((adjusted_rd_ptr_val) != 0)))) {
        return;
    }
    c = (((&raw mut (*(intf)).hw)) as *mut sde_hw_blk_reg_map);
    sde_reg_write(c, (((656 as i32)) as u32), ((adjusted_rd_ptr_val) & ((((65535 as i32)) as u32))), ((b"INTF_TEAR_SYNC_WRCOUNT\0".as_ptr()) as *const u8));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 1375
unsafe extern "C" fn sde_hw_intf_vsync_sel(mut intf: *mut sde_hw_intf, mut vsync_source: u32) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    if (!(!(intf).is_null())) {
        return;
    }
    c = (((&raw mut (*(intf)).hw)) as *mut sde_hw_blk_reg_map);
    sde_reg_write(c, (((640 as i32)) as u32), ((vsync_source) & ((((15 as i32)) as u32))), ((b"INTF_TEAR_MDP_VSYNC_SEL\0".as_ptr()) as *const u8));
}

// source line 1388
unsafe extern "C" fn sde_hw_intf_flush_snapshot_setup(mut intf: *mut sde_hw_intf, mut value: u32, mut enable: bool) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut intf_cfg: u32 = 0 as u32;
    if (!(!(intf).is_null())) {
        return;
    }
    c = (((&raw mut (*(intf)).hw)) as *mut sde_hw_blk_reg_map);
    intf_cfg = ((sde_reg_read(c, (((4 as i32)) as u32))) as u32);
    if enable {
        { let __old = intf_cfg; let __nv = (__old | ((((16384 as u64)) as u32))); intf_cfg = __nv; __nv };
    } else {
        { let __old = intf_cfg; let __nv = (__old & ((((16384 as u64)) as u32))); intf_cfg = __nv; __nv };
    }
    sde_reg_write(c, (((432 as i32)) as u32), value, ((b"INTF_PROG_FLUSH_SNAPSHOT\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((4 as i32)) as u32), intf_cfg, ((b"INTF_CONFIG\0".as_ptr()) as *const u8));
}

// source line 1408
unsafe extern "C" fn sde_hw_intf_enable_compressed_input(mut intf: *mut sde_hw_intf, mut compression_en: bool, mut dsc_4hs_merge: bool) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut intf_cfg2: u32 = 0 as u32;
    if (!(!(intf).is_null())) {
        return;
    }
    c = (((&raw mut (*(intf)).hw)) as *mut sde_hw_blk_reg_map);
    intf_cfg2 = ((sde_reg_read(c, (((96 as i32)) as u32))) as u32);
    _check_and_set_comp_bit(intf, dsc_4hs_merge, compression_en, (((&raw mut (intf_cfg2))) as *mut u32));
    sde_reg_write(c, (((96 as i32)) as u32), intf_cfg2, ((b"INTF_CONFIG2\0".as_ptr()) as *const u8));
}

// source line 1432
unsafe extern "C" fn sde_hw_intf_enable_wide_bus(mut intf: *mut sde_hw_intf, mut enable: bool) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut intf_cfg2: u32 = 0 as u32;
    if (!(!(intf).is_null())) {
        return;
    }
    c = (((&raw mut (*(intf)).hw)) as *mut sde_hw_blk_reg_map);
    intf_cfg2 = ((sde_reg_read(c, (((96 as i32)) as u32))) as u32);
    { let __old = intf_cfg2; let __nv = (__old & ((((!((1 as u64)))) as u32))); intf_cfg2 = __nv; __nv };
    { let __old = intf_cfg2; let __nv = (__old | ((((if (((enable) as i32)) != 0 { (1 as u64) } else { (0 as u64) })) as u32))); intf_cfg2 = __nv; __nv };
    sde_reg_write(c, (((96 as i32)) as u32), intf_cfg2, ((b"INTF_CONFIG2\0".as_ptr()) as *const u8));
}

// source line 1450
unsafe extern "C" fn sde_hw_intf_is_te_32bit_supported(mut intf: *mut sde_hw_intf) -> bool {
    return ((((*((*(intf)).cap)).features) & ((16 as u64)))) != 0;
}

// source line 1455
unsafe extern "C" fn sde_hw_intf_setup_panic_wakeup(mut intf: *mut sde_hw_intf, mut cfg: *mut intf_panic_wakeup_cfg) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut val: u32 = 0 as u32;
    if (((!(!(intf).is_null()))) || ((!(!(cfg).is_null())))) {
        return;
    }
    c = (((&raw mut (*(intf)).hw)) as *mut sde_hw_blk_reg_map);
    sde_reg_write(c, (((744 as i32)) as u32), (*(cfg)).panic_start, ((b"INTF_TEAR_PANIC_START\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((748 as i32)) as u32), (*(cfg)).panic_window, ((b"INTF_TEAR_PANIC_WINDOW\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((752 as i32)) as u32), (*(cfg)).wakeup_start, ((b"INTF_TEAR_WAKEUP_START\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((756 as i32)) as u32), (*(cfg)).wakeup_window, ((b"INTF_TEAR_WAKEUP_WINDOW\0".as_ptr()) as *const u8));
    val = ((sde_reg_read(c, (((644 as i32)) as u32))) as u32);
    if (*(cfg)).enable {
        { let __old = val; let __nv = (__old | ((((48 as u64)) as u32))); val = __nv; __nv };
    } else {
        { let __old = val; let __nv = (__old & ((((!((48 as u64)))) as u32))); val = __nv; __nv };
    }
    sde_reg_write(c, (((644 as i32)) as u32), val, ((b"INTF_TEAR_TEAR_CHECK_EN\0".as_ptr()) as *const u8));
}

// source line 1479
unsafe extern "C" fn sde_hw_intf_setup_panic_ctrl(mut intf: *mut sde_hw_intf, mut cfg: *mut intf_panic_ctrl_cfg) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    if (((!(!(intf).is_null()))) || ((!(!(cfg).is_null())))) {
        return;
    }
    c = (((&raw mut (*(intf)).hw)) as *mut sde_hw_blk_reg_map);
    sde_reg_write(c, (((208 as i32)) as u32), (((if ((((*(cfg)).enable) as i32)) != 0 { (1 as u64) } else { (0 as u64) })) as u32), ((b"INTF_RSCC_PANIC_CTRL\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((212 as i32)) as u32), (*(cfg)).panic_level, ((b"INTF_RSCC_PANIC_LEVEL\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((216 as i32)) as u32), (if ((((*(cfg)).enable) as i32)) != 0 { (*(cfg)).ext_vfp_start } else { (4294967295 as u32) }), ((b"INTF_RSCC_PANIC_EXT_VFP_START\0".as_ptr()) as *const u8));
}

// source line 1495
unsafe extern "C" fn _setup_intf_ops(mut ops: *mut sde_hw_intf_ops, mut cap: u64, mut mdss_cap: u64) {
    (*(ops)).setup_timing_gen = Some(sde_hw_intf_setup_timing_engine);
    (*(ops)).setup_prg_fetch = Some(sde_hw_intf_setup_prg_fetch);
    (*(ops)).enable_timing = Some(sde_hw_intf_enable_timing_engine);
    (*(ops)).setup_misr = Some(sde_hw_intf_setup_misr);
    (*(ops)).collect_misr = Some(sde_hw_intf_collect_misr);
    (*(ops)).get_line_count = Some(sde_hw_intf_get_line_count);
    (*(ops)).get_underrun_line_count = Some(sde_hw_intf_get_underrun_line_count);
    (*(ops)).get_intr_status = Some(sde_hw_intf_get_intr_status);
    (*(ops)).avr_setup = Some(sde_hw_intf_avr_setup);
    (*(ops)).avr_trigger = Some(sde_hw_intf_avr_trigger);
    (*(ops)).avr_ctrl = Some(sde_hw_intf_avr_ctrl);
    (*(ops)).enable_compressed_input = Some(sde_hw_intf_enable_compressed_input);
    (*(ops)).enable_wide_bus = Some(sde_hw_intf_enable_wide_bus);
    (*(ops)).is_te_32bit_supported = Some(sde_hw_intf_is_te_32bit_supported);
    if (((cap) & ((2097152 as u64)))) != 0 {
        (*(ops)).raw_te_setup = Some(sde_hw_intf_raw_te_setup);
        (*(ops)).setup_intf_panic_ctrl = Some(sde_hw_intf_setup_panic_ctrl);
    }
    if (((cap) & ((128 as u64)))) != 0 {
        (*(ops)).get_status = Some(sde_hw_intf_v1_get_status);
    } else {
        (*(ops)).get_status = Some(sde_hw_intf_get_status);
    }
    if (((cap) & ((2 as u64)))) != 0 {
        (*(ops)).bind_pingpong_blk = Some(sde_hw_intf_bind_pingpong_blk);
    }
    if (((cap) & ((64 as u64)))) != 0 {
        (*(ops)).setup_vsync_source = Some(sde_hw_intf_setup_vsync_source);
    }
    if (((cap) & ((4096 as u64)))) != 0 {
        (*(ops)).get_avr_status = Some(sde_hw_intf_get_avr_status);
    }
    if (((cap) & ((1048576 as u64)))) != 0 {
        (*(ops)).set_num_avr_step = Some(sde_hw_intf_set_num_avr_step);
        (*(ops)).get_cur_num_avr_step = Some(sde_hw_intf_get_cur_num_avr_step);
    }
    if (((cap) & ((8192 as u64)))) != 0 {
        (*(ops)).prepare_esync = Some(sde_hw_intf_prepare_esync);
        (*(ops)).enable_esync = Some(sde_hw_intf_enable_esync);
        (*(ops)).prepare_backup_esync = Some(sde_hw_intf_prepare_backup_esync);
        (*(ops)).enable_backup_esync = Some(sde_hw_intf_enable_backup_esync);
        (*(ops)).wait_for_esync_src_switch = Some(sde_hw_intf_wait_for_esync_src_switch);
        (*(ops)).enable_infinite_vfp = Some(sde_hw_intf_enable_infinite_vfp);
        (*(ops)).get_esync_timestamp = Some(sde_hw_intf_get_esync_timestamp);
    }
    if (((cap) & ((4 as u64)))) != 0 {
        (*(ops)).setup_tearcheck = Some(sde_hw_intf_setup_te_config);
        (*(ops)).enable_tearcheck = Some(sde_hw_intf_enable_te);
        (*(ops)).update_tearcheck = Some(sde_hw_intf_update_te);
        (*(ops)).connect_external_te = Some(sde_hw_intf_connect_external_te);
        (*(ops)).get_vsync_info = Some(sde_hw_intf_get_vsync_info);
        (*(ops)).setup_autorefresh = Some(sde_hw_intf_setup_autorefresh_config);
        (*(ops)).get_autorefresh = Some(sde_hw_intf_get_autorefresh_config);
        (*(ops)).get_autorefresh_status = Some(sde_hw_intf_get_autorefresh_status);
        (*(ops)).poll_timeout_wr_ptr = Some(sde_hw_intf_poll_timeout_wr_ptr);
        (*(ops)).vsync_sel = Some(sde_hw_intf_vsync_sel);
        (*(ops)).check_and_reset_tearcheck = Some(sde_hw_intf_v1_check_and_reset_tearcheck);
        (*(ops)).override_tear_rd_ptr_val = Some(sde_hw_intf_override_tear_rd_ptr_val);
        (*(ops)).update_tearcheck_vsync_count = Some(sde_hw_intf_update_tearcheck_vsync_count);
        if (((cap) & ((2097152 as u64)))) != 0 {
            (*(ops)).setup_te_panic_wakeup = Some(sde_hw_intf_setup_panic_wakeup);
        }
        if (((cap) & ((524288 as u64)))) != 0 {
            (*(ops)).enable_te_level_trigger = Some(sde_hw_intf_enable_te_level_mode);
        } else {
            if (((cap) & ((262144 as u64)))) != 0 {
                (*(ops)).enable_te_level_trigger = Some(sde_hw_intf_enable_te_level_trigger);
            }
        }
    }
    if (((cap) & ((256 as u64)))) != 0 {
        (*(ops)).reset_counter = Some(sde_hw_intf_reset_counter);
    }
    if (((cap) & ((1536 as u64)))) != 0 {
        (*(ops)).get_vsync_timestamp = Some(sde_hw_intf_get_vsync_timestamp);
        (*(ops)).get_panel_vsync_timestamp = Some(sde_hw_intf_get_panel_vsync_timestamp);
    }
    if (((mdss_cap) & ((8192 as u64)))) != 0 {
        (*(ops)).setup_dpu_sync_prog_intf_offset = Some(sde_hw_intf_setup_dpu_sync_prog_intf_offset);
        (*(ops)).enable_dpu_sync_ctrl = Some(sde_hw_intf_enable_dpu_sync_ctrl);
    }
    if (((cap) & ((16384 as u64)))) != 0 {
        (*(ops)).configure_wd_jitter = Some(sde_hw_intf_configure_wd_timer_jitter);
    }
    if (((cap) & ((32768 as u64)))) != 0 {
        (*(ops)).get_wd_ltj_status = Some(sde_hw_intf_read_wd_ltj_ctl);
    }
    if (((mdss_cap) & ((16384 as u64)))) != 0 {
        (*(ops)).setup_flush_snapshot = Some(sde_hw_intf_flush_snapshot_setup);
    }
    if (((cap) & ((8388608 as u64)))) != 0 {
        (*(ops)).setup_prog_dynref = Some(sde_hw_intf_setup_prog_dynref);
    }
}

// source line 1600
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_intf_init(mut idx: u32, mut addr: *mut core::ffi::c_void, mut m: *mut sde_mdss_cfg) -> *mut sde_hw_blk_reg_map {
    let mut c: *mut sde_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_intf);
    let mut cfg: *mut sde_intf_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_intf_cfg);
    c = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((520u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((520u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_hw_intf);
    if (!(!(c).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_hw_blk_reg_map);
    }
    cfg = _intf_offset(idx, m, addr, (((&raw mut (*(c)).hw)) as *mut sde_hw_blk_reg_map));
    if IS_ERR_OR_NULL(((cfg) as *const core::ffi::c_void)) {
        kfree(((c) as *const core::ffi::c_void));
        { {
}
_printk(((b"\x013[drm:%s:%d] failed to create sde_hw_intf %d\n\0".as_ptr()) as *const u8), ((b"sde_hw_intf_init\0".as_ptr()) as *const u8), (1614 as i32), idx) };
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_hw_blk_reg_map);
    }
    (*(c)).idx = idx;
    (*(c)).cap = ((cfg) as *const sde_intf_cfg);
    (*(c)).mdss = ((m) as *const sde_mdss_cfg);
    _setup_intf_ops((((&raw mut (*(c)).ops)) as *mut sde_hw_intf_ops), (*((*(c)).cap)).features, ((*((((&raw mut (*(m)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).features);
    sde_dbg_reg_register_dump_range(((b"sde\0".as_ptr()) as *const u8), (((((&raw mut (*(cfg)).name)) as *mut u8)) as *const u8), ((*(c)).hw).blk_off, ((((*(c)).hw).blk_off).wrapping_add(((*(c)).hw).length)), ((*(c)).hw).xin_id);
    return (((&raw mut (*(c)).hw)) as *mut sde_hw_blk_reg_map);
}

// source line 1632
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_intf_destroy(mut hw: *mut sde_hw_blk_reg_map) {
    if !(hw).is_null() {
        kfree(((to_sde_hw_intf(hw)) as *const core::ffi::c_void));
    }
}

