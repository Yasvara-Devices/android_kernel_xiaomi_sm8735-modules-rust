// ===========================================================================
// LAYER 1: Module Core Logic — hdmi_util
// Source: qcom/opensource/display-drivers/msm/hdmi/hdmi_util.c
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
    pub static hdmi_i2c_algorithm: i2c_algorithm = unsafe { { let mut __init: i2c_algorithm = core::mem::zeroed();
__init.master_xfer = Some(hdmi_i2c_xfer);
__init.functionality = Some(hdmi_i2c_func);
__init } };
}
use __globals::hdmi_i2c_algorithm;

// source line 29
#[inline(always)]
unsafe extern "C" fn HDMI_DDC_CTRL_TRANSACTION_CNT(mut val: u32) -> u32 {
    return ((((val) << (((20 as i32)) as u32))) & ((((3145728 as i32)) as u32)));
}

// source line 35
#[inline(always)]
unsafe extern "C" fn HDMI_DDC_SPEED_THRESHOLD(mut val: u32) -> u32 {
    return ((val) & ((((3 as i32)) as u32)));
}

// source line 41
#[inline(always)]
unsafe extern "C" fn HDMI_DDC_SPEED_PRESCALE(mut val: u32) -> u32 {
    return ((((val) << (((16 as i32)) as u32))) & ((4294901760 as u32)));
}

// source line 48
#[inline(always)]
unsafe extern "C" fn HDMI_DDC_SETUP_TIMEOUT(mut val: u32) -> u32 {
    return ((((val) << (((24 as i32)) as u32))) & ((4278190080 as u32)));
}

// source line 55
#[inline(always)]
unsafe extern "C" fn HDMI_I2C_TRANSACTION_REG_RW(mut val: u32) -> u32 {
    return ((val) & ((((1 as i32)) as u32)));
}

// source line 61
#[inline(always)]
unsafe extern "C" fn HDMI_I2C_TRANSACTION(mut i0: u32) -> u32 {
    return (((((552 as i32)) as u32)).wrapping_add((((((4 as i32)) as u32)).wrapping_mul(i0))));
}

// source line 67
#[inline(always)]
unsafe extern "C" fn HDMI_DDC_DATA_DATA_RW(mut val: u32) -> u32 {
    return ((val) & ((((1 as i32)) as u32)));
}

// source line 73
#[inline(always)]
unsafe extern "C" fn HDMI_DDC_DATA_DATA(mut val: u32) -> u32 {
    return ((((val) << (((8 as i32)) as u32))) & ((((65280 as i32)) as u32)));
}

// source line 78
#[inline(always)]
unsafe extern "C" fn HDMI_DDC_DATA_INDEX(mut val: u32) -> u32 {
    return ((((val) << (((16 as i32)) as u32))) & ((((16711680 as i32)) as u32)));
}

// source line 84
#[inline(always)]
unsafe extern "C" fn HDMI_DDC_REF_REFTIMER(mut val: u32) -> u32 {
    return ((val) & ((((65535 as i32)) as u32)));
}

// source line 90
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hdmi_ddc_scrambling_isr(mut hdmi_ddc: *mut core::ffi::c_void) {
    let mut scrambler_timer_off: bool = ((0 as i32)) != 0;
    let mut intr2: u32 = 0 as u32;
    let mut intr5: u32 = 0 as u32;
    let mut ddc: *mut hdmi_ddc = ((hdmi_ddc) as *mut hdmi_ddc);
    if (!(!(ddc).is_null())) {
        { {
}
_printk(((b"\x013invalid input\n\0".as_ptr()) as *const u8)) };
        return;
    }
    intr2 = readl_relaxed((((((((*((*(ddc)).io_data)).io).base) as *mut u8).wrapping_offset(((1080 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    intr5 = readl_relaxed((((((((*((*(ddc)).io_data)).io).base) as *mut u8).wrapping_offset(((1092 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]intr2: 0x%x, intr5: 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, intr2, intr5);
        } else {
            (0 as i32);
        }
    }
    if (((((intr2) as u64)) & ((4096 as u64)))) != 0 {
        { {
}
_printk(((b"\x013SCRAMBLER_STATUS_NOT\n\0".as_ptr()) as *const u8)) };
        { let __old = intr2; let __nv = (__old | ((((16384 as u64)) as u32))); intr2 = __nv; __nv };
        scrambler_timer_off = ((1 as i32)) != 0;
    }
    if (((((intr2) as u64)) & ((256 as u64)))) != 0 {
        { {
}
_printk(((b"\x013SCRAMBLER_STATUS_DDC_FAILED\n\0".as_ptr()) as *const u8)) };
        { let __old = intr2; let __nv = (__old | ((((512 as u64)) as u32))); intr2 = __nv; __nv };
        scrambler_timer_off = ((1 as i32)) != 0;
    }
    writel_relaxed(intr2, (((((((*((*(ddc)).io_data)).io).base) as *mut u8).wrapping_offset(((1080 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    if (((((intr5) as u64)) & ((256 as u64)))) != 0 {
        { {
}
_printk(((b"\x013SCRAMBLER_STATUS_DDC_REQ_TIMEOUT\n\0".as_ptr()) as *const u8)) };
        { let __old = intr5; let __nv = (__old | ((((512 as u64)) as u32))); intr5 = __nv; __nv };
        { let __old = intr5; let __nv = (__old & ((((!((1024 as u64)))) as u32))); intr5 = __nv; __nv };
        scrambler_timer_off = ((1 as i32)) != 0;
    }
    writel_relaxed(intr5, (((((((*((*(ddc)).io_data)).io).base) as *mut u8).wrapping_offset(((1092 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    if scrambler_timer_off {
        _sde_hdmi_scrambler_ddc_disable(((ddc) as *mut core::ffi::c_void));
    }
}

// source line 137
unsafe extern "C" fn _sde_hdmi_scrambler_ddc_reset(mut ddc: *mut hdmi_ddc) {
    let mut reg_val: u32 = (((16930 as u64)) as u32);
    writel_relaxed(reg_val, (((((((*((*(ddc)).io_data)).io).base) as *mut u8).wrapping_offset(((1080 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    reg_val = (((((1 as u64)) | (((readl_relaxed((((((((*((*(ddc)).io_data)).io).base) as *mut u8).wrapping_offset(((1124 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) as u64)))) as u32);
    writel_relaxed(reg_val, (((((((*((*(ddc)).io_data)).io).base) as *mut u8).wrapping_offset(((1124 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    reg_val = readl_relaxed((((((((*((*(ddc)).io_data)).io).base) as *mut u8).wrapping_offset(((1124 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    { let __old = reg_val; let __nv = (__old & ((((!((1 as u64)))) as u32))); reg_val = __nv; __nv };
    writel_relaxed(reg_val, (((((((*((*(ddc)).io_data)).io).base) as *mut u8).wrapping_offset(((1124 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
}

// source line 155
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _sde_hdmi_scrambler_ddc_disable(mut hdmi_ddc: *mut core::ffi::c_void) {
    let mut reg_val: u32 = 0 as u32;
    let mut ddc: *mut hdmi_ddc = ((hdmi_ddc) as *mut hdmi_ddc);
    if (!(!(ddc).is_null())) {
        { {
}
_printk(((b"\x013Invalid parameters\n\0".as_ptr()) as *const u8)) };
        return;
    }
    _sde_hdmi_scrambler_ddc_reset(ddc);
    reg_val = readl_relaxed((((((((*((*(ddc)).io_data)).io).base) as *mut u8).wrapping_offset(((1228 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    { let __old = reg_val; let __nv = (__old & ((((!((768 as u64)))) as u32))); reg_val = __nv; __nv };
    writel_relaxed(reg_val, (((((((*((*(ddc)).io_data)).io).base) as *mut u8).wrapping_offset(((1228 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
}

// source line 173
unsafe extern "C" fn ddc_clear_irq(mut ddc: *mut hdmi_ddc) -> i32 {
    let mut hdmi_i2c: *mut hdmi_i2c_adapter = { {
}
((((((((*(ddc)).i2c) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_i2c_adapter) };
    let mut retry: u32 = (((65535 as i32)) as u32);
    let mut ddc_int_ctrl: u32 = 0 as u32;
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            { let __old = retry; let __nv = (__old).wrapping_sub(1); retry = __nv; __nv };
            writel_relaxed((((6 as i32)) as u32), (((((((*((*(ddc)).io_data)).io).base) as *mut u8).wrapping_offset(((532 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            ddc_int_ctrl = readl_relaxed((((((((*((*(ddc)).io_data)).io).base) as *mut u8).wrapping_offset(((532 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        }
        if !((((((ddc_int_ctrl) & ((((1 as i32)) as u32)))) != 0) && ((retry) != 0))) { break '__kf_loop_1; }
    }
    if (!((retry) != 0)) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]timeout waiting for DDC\n\0".as_ptr()) as *const u8), ((b"ddc_clear_irq\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return ((110 as i32)).wrapping_neg();
    }
    (*(hdmi_i2c)).sw_done = ((0 as i32)) != 0;
    return (0 as i32);
}

// source line 200
unsafe extern "C" fn hdmi_ddc_init(mut ddc: *mut hdmi_ddc) {
    let mut ddc_speed: u32 = 0 as u32;
    writel_relaxed((((8 as i32)) as u32), (((((((*((*(ddc)).io_data)).io).base) as *mut u8).wrapping_offset(((524 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed((((2 as i32)) as u32), (((((((*((*(ddc)).io_data)).io).base) as *mut u8).wrapping_offset(((524 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    ddc_speed = readl_relaxed((((((((*((*(ddc)).io_data)).io).base) as *mut u8).wrapping_offset(((544 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    { let __old = ddc_speed; let __nv = (__old | (HDMI_DDC_SPEED_THRESHOLD((((2 as i32)) as u32)))); ddc_speed = __nv; __nv };
    { let __old = ddc_speed; let __nv = (__old | (HDMI_DDC_SPEED_PRESCALE((((12 as i32)) as u32)))); ddc_speed = __nv; __nv };
    writel_relaxed(ddc_speed, (((((((*((*(ddc)).io_data)).io).base) as *mut u8).wrapping_offset(((544 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed(HDMI_DDC_SETUP_TIMEOUT((((255 as i32)) as u32)), (((((((*((*(ddc)).io_data)).io).base) as *mut u8).wrapping_offset(((548 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed((((((65536 as i32)) as u32)) | (HDMI_DDC_REF_REFTIMER((((19 as i32)) as u32)))), (((((((*((*(ddc)).io_data)).io).base) as *mut u8).wrapping_offset(((636 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
}

// source line 230
#[inline(always)]
unsafe extern "C" fn hdmi_i2c_transaction_reg_cnt(mut val: u32) -> u32 {
    return ((((val) << (((16 as i32)) as u32))) & ((((134152192 as i32)) as u32)));
}

// source line 235
unsafe extern "C" fn sw_done(mut hdmi_i2c: *mut hdmi_i2c_adapter) -> bool {
    let mut ddc: *mut hdmi_ddc = (*(hdmi_i2c)).ddc;
    if (!((*(hdmi_i2c)).sw_done)) {
        let mut ddc_int_ctrl: u32 = readl_relaxed((((((((*((*(ddc)).io_data)).io).base) as *mut u8).wrapping_offset(((532 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        if (((((ddc_int_ctrl) & ((((4 as i32)) as u32)))) != 0) && ((((ddc_int_ctrl) & ((((1 as i32)) as u32)))) != 0)) {
            (*(hdmi_i2c)).sw_done = ((1 as i32)) != 0;
            writel_relaxed((((2 as i32)) as u32), (((((((*((*(ddc)).io_data)).io).base) as *mut u8).wrapping_offset(((532 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
    }
    return (*(hdmi_i2c)).sw_done;
}

// source line 255
unsafe extern "C" fn hdmi_i2c_xfer(mut i2c: *mut i2c_adapter, mut msgs: *mut i2c_msg, mut num: i32) -> i32 {
    let mut hdmi_i2c: *mut hdmi_i2c_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_i2c_adapter);
    let mut ddc: *mut hdmi_ddc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_ddc);
    let mut indices: [i32; 4] = core::mem::zeroed::<[i32; 4]>();
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut index: i32 = 0 as i32;
    let mut ddc_status: u32 = 0 as u32;
    let mut ddc_data: u32 = 0 as u32;
    let mut i2c_trans: u32 = 0 as u32;
    let mut __UNIQUE_ID_x__719: i32 = 0 as i32;
    let mut __UNIQUE_ID_y__720: i32 = 0 as i32;
    let mut __ret_warn_on: i32 = 0 as i32;
    let mut p: *mut i2c_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_msg);
    let mut raw_addr: u32 = 0 as u32;
    let mut __ret: i64 = 0 as i64;
    let mut __cond: bool = false;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __cond__2: bool = false;
    let mut __cond__3: bool = false;
    let mut p__4: *mut i2c_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_msg);
    static nack: [u32; 4] = unsafe { { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((4096 as i32)) as u32);
__init[1] = (((8192 as i32)) as u32);
__init[2] = (((16384 as i32)) as u32);
__init[3] = (((32768 as i32)) as u32);
__init } };
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                hdmi_i2c = { {
}
(((((((i2c) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_i2c_adapter) };
                ddc = (*(hdmi_i2c)).ddc;
                index = (0 as i32);
                num = { let mut __UNIQUE_ID_x__719: i32 = num;
let mut __UNIQUE_ID_y__720: i32 = (4 as i32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__719) < (__UNIQUE_ID_y__720)) { __UNIQUE_ID_x__719 } else { __UNIQUE_ID_y__720 }) };
                { let mut __ret_warn_on: i32 = (((!((!((!((((readl_relaxed((((((((*((*(ddc)).io_data)).io).base) as *mut u8).wrapping_offset(((0 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) & ((((1 as i32)) as u32)))) != 0))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_drm_c1_hdmi_util_1();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                if ((num) == ((0 as i32))) {
                    return num;
                }
                hdmi_ddc_init(ddc);
                ret = ddc_clear_irq(ddc);
                if (ret) != 0 {
                    return ret;
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < (num))) { break '__kf_loop_1; }
                        p = ((((msgs).wrapping_offset((i) as isize))) as *mut i2c_msg);
                        raw_addr = (((((((*(p)).addr) as i32)) << (((1 as i32)) as u32))) as u32);
                        if ((((((*(p)).flags) as i32)) & ((1 as i32)))) != 0 {
                            { let __old = raw_addr; let __nv = (__old | ((((1 as i32)) as u32))); raw_addr = __nv; __nv };
                        }
                        ddc_data = ((HDMI_DDC_DATA_DATA(raw_addr)) | (HDMI_DDC_DATA_DATA_RW((0 as u32))));
                        if ((i) == ((0 as i32))) {
                            { let __old = ddc_data; let __nv = (__old | (((HDMI_DDC_DATA_INDEX((0 as u32))) | ((2147483648 as u32))))); ddc_data = __nv; __nv };
                        }
                        writel_relaxed(ddc_data, (((((((*((*(ddc)).io_data)).io).base) as *mut u8).wrapping_offset(((568 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
                        { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
                        (*((((&raw mut (indices))) as *mut i32)).wrapping_offset((i) as isize)) = index;
                        if ((((((*(p)).flags) as i32)) & ((1 as i32)))) != 0 {
                            { let __old = index; let __nv = __old.wrapping_add((((*(p)).len) as i32)); index = __nv; __nv };
                        } else {
                            {
                                j = (0 as i32);
                                let mut __kf_first_2: bool = true;
                                '__kf_loop_2: loop {
                                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                    if !(((j) < ((((*(p)).len) as i32)))) { break '__kf_loop_2; }
                                    ddc_data = ((HDMI_DDC_DATA_DATA((((*((*(p)).buf).wrapping_offset((j) as isize))) as u32))) | (HDMI_DDC_DATA_DATA_RW((0 as u32))));
                                    writel_relaxed(ddc_data, (((((((*((*(ddc)).io_data)).io).base) as *mut u8).wrapping_offset(((568 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
                                    { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
                                }
                            }
                        }
                        i2c_trans = ((((hdmi_i2c_transaction_reg_cnt((((*(p)).len) as u32))) | (HDMI_I2C_TRANSACTION_REG_RW((((if ((((((*(p)).flags) as i32)) & ((1 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) as u32))))) | ((((4096 as i32)) as u32)));
                        if ((i) == (((num).wrapping_sub((1 as i32))))) {
                            { let __old = i2c_trans; let __nv = (__old | ((((8192 as i32)) as u32))); i2c_trans = __nv; __nv };
                        }
                        writel_relaxed(i2c_trans, (((((((*((*(ddc)).io_data)).io).base) as *mut u8).wrapping_offset((HDMI_I2C_TRANSACTION(((i) as u32))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
                    }
                }
                writel_relaxed(((HDMI_DDC_CTRL_TRANSACTION_CNT(((((num).wrapping_sub((1 as i32)))) as u32))) | ((((1 as i32)) as u32))), (((((((*((*(ddc)).io_data)).io).base) as *mut u8).wrapping_offset(((524 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
                ret = (({ let mut __ret: i64 = (((75 as i32)) as i64);
{
    {
    }
}
if (!(({ let mut __cond: bool = sw_done(hdmi_i2c);
if (((((__cond) as i32)) != 0) && ((!((__ret) != 0)))) {
    __ret = (((1 as i32)) as i64);
}
(((((((__cond) as i32)) != 0) || ((!((__ret) != 0))))) as i32) }) != 0)) {
    __ret = { let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__1: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __cond__2: bool = false;
let mut __cond__3: bool = false;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__1 = (((75 as i32)) as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_203: loop {
        __int = prepare_to_wait_event((((&raw mut (*(hdmi_i2c)).ddc_event)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (2 as i32));
        if ({ let mut __cond__2: bool = sw_done(hdmi_i2c);
if (((((__cond__2) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__2) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_203;
        }
        if ((((false) || (((0 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        __ret__1 = schedule_timeout(__ret__1);
        if ({ let mut __cond__3: bool = sw_done(hdmi_i2c);
if (((((__cond__3) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__3) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_203;
        }
    }
}
finish_wait((((&raw mut (*(hdmi_i2c)).ddc_event)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 };
}
__ret }) as i32);
                if ((ret) <= ((0 as i32))) {
                    if ((ret) == ((0 as i32))) {
                        ret = ((110 as i32)).wrapping_neg();
                    }
                    { {
}
_printk(((b"\x014[drm:%s][msm-hdmi-warn][%-4d]DDC timeout: %d\n\0".as_ptr()) as *const u8), ((b"hdmi_i2c_xfer\0".as_ptr()) as *const u8), (*(get_current())).pid, ret) };
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]sw_status=%08x, hw_status=%08x, int_ctrl=%08x\0".as_ptr()) as *const u8), (*(get_current())).pid, readl_relaxed((((((((*((*(ddc)).io_data)).io).base) as *mut u8).wrapping_offset(((536 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void)), readl_relaxed((((((((*((*(ddc)).io_data)).io).base) as *mut u8).wrapping_offset(((540 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void)), readl_relaxed((((((((*((*(ddc)).io_data)).io).base) as *mut u8).wrapping_offset(((532 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void)));
                        } else {
                            (0 as i32);
                        }
                    }
                    if (*(ddc)).use_hard_timeout {
                        (*(ddc)).use_hard_timeout = ((0 as i32)) != 0;
                        (*(ddc)).timeout_count = (0 as u32);
                    }
                    return ret;
                }
                ddc_status = readl_relaxed((((((((*((*(ddc)).io_data)).io).base) as *mut u8).wrapping_offset(((536 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
                {
                    i = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < (num))) { break '__kf_loop_3; }
                        p__4 = ((((msgs).wrapping_offset((i) as isize))) as *mut i2c_msg);
                        if (!(((((((*(p__4)).flags) as i32)) & ((1 as i32)))) != 0)) {
                            continue '__kf_loop_3;
                        }
                        if (((ddc_status) & ((*((((&raw const (nack))) as *const u32)).wrapping_offset((i) as isize))))) != 0 {
                            {
                                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]ddc_status=%08x\0".as_ptr()) as *const u8), (*(get_current())).pid, ddc_status);
                                } else {
                                    (0 as i32);
                                }
                            }
                            break '__kf_loop_3;
                        }
                        ddc_data = ((((HDMI_DDC_DATA_DATA_RW((((1 as i32)) as u32))) | (HDMI_DDC_DATA_INDEX((((*((((&raw mut (indices))) as *mut i32)).wrapping_offset((i) as isize))) as u32))))) | ((2147483648 as u32)));
                        writel_relaxed(ddc_data, (((((((*((*(ddc)).io_data)).io).base) as *mut u8).wrapping_offset(((568 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
                        readl_relaxed((((((((*((*(ddc)).io_data)).io).base) as *mut u8).wrapping_offset(((568 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
                        {
                            j = (0 as i32);
                            let mut __kf_first_4: bool = true;
                            '__kf_loop_4: loop {
                                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                if !(((j) < ((((*(p__4)).len) as i32)))) { break '__kf_loop_4; }
                                ddc_data = readl_relaxed((((((((*((*(ddc)).io_data)).io).base) as *mut u8).wrapping_offset(((568 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
                                (*((*(p__4)).buf).wrapping_offset((j) as isize)) = ((((((ddc_data) & ((((65280 as i32)) as u32)))) >> (((8 as i32)) as u32))) as u8);
                            }
                        }
                    }
                }
                if (*(ddc)).use_hard_timeout {
                    (*(ddc)).use_hard_timeout = ((0 as i32)) != 0;
                    (*(ddc)).timeout_count = jiffies_to_msecs(((ret) as u64));
                }
                return i;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 381
unsafe extern "C" fn hdmi_i2c_func(mut adapter: *mut i2c_adapter) -> u32 {
    return (((251592713 as i32)) as u32);
}

// source line 391
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdmi_ddc_isr(mut i2c: *mut i2c_adapter) {
    let mut hdmi_i2c: *mut hdmi_i2c_adapter = { {
}
(((((((i2c) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_i2c_adapter) };
    if sw_done(hdmi_i2c) {
        __wake_up((((&raw mut (*(hdmi_i2c)).ddc_event)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
}

// source line 399
unsafe extern "C" fn hdmi_i2c_destroy(mut i2c: *mut i2c_adapter) {
    i2c_del_adapter(i2c);
}

// source line 404
unsafe extern "C" fn hdmi_i2c_init(mut ddc: *mut hdmi_ddc) -> *mut i2c_adapter {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut hdmi_i2c: *mut hdmi_i2c_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_i2c_adapter);
    let mut i2c: *mut i2c_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_adapter);
    let mut ret: i32 = 0 as i32;
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_fail: {
        dev = (*(ddc)).dev;
        i2c = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_adapter);
        hdmi_i2c = ((devm_kzalloc(dev, (1168u64), (3264 as u32))) as *mut hdmi_i2c_adapter);
        if (!(!(hdmi_i2c).is_null())) {
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_fail;
        }
        i2c = (((&raw mut (*(hdmi_i2c)).base)) as *mut i2c_adapter);
        (*(hdmi_i2c)).ddc = ddc;
        {
            __init_waitqueue_head((((&raw mut (*(hdmi_i2c)).ddc_event)) as *mut wait_queue_head), ((b"&hdmi_i2c->ddc_event\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
        }
        (*(i2c)).owner = (((&raw mut (__this_module))) as *mut module);
        snprintf((((&raw mut (*(i2c)).name)) as *mut u8), (48u64), ((b"msm hdmi i2c\0".as_ptr()) as *const u8));
        ((*(i2c)).dev).parent = dev;
        (*(i2c)).algo = (((&raw const (hdmi_i2c_algorithm))) as *const i2c_algorithm);
        ret = i2c_add_adapter(i2c);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]failed to register hdmi i2c: %d\n\0".as_ptr()) as *const u8), ((b"hdmi_i2c_init\0".as_ptr()) as *const u8), (*(get_current())).pid, ret) };
            break '__lbl_fail;
        }
        return i2c;
    } // label: fail
    if !(i2c).is_null() {
        hdmi_i2c_destroy(i2c);
    }
    return ((__kforge_err_ptr((((ret) as i64)) as i64)) as *mut i2c_adapter);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_adapter)
}

// source line 443
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdmi_ddc_get(mut dev: *mut device, mut parser: *mut hdmi_parser) -> *mut hdmi_ddc {
    let mut ddc: *mut hdmi_ddc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_ddc);
    if (!(!(dev).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"hdmi_ddc_get\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut hdmi_ddc);
    }
    ddc = ((devm_kzalloc(dev, (56u64), (3264 as u32))) as *mut hdmi_ddc);
    if (!(!(ddc).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut hdmi_ddc);
    }
    (*(ddc)).dev = dev;
    (*(ddc)).io_data = (((*(parser)).get_io).unwrap_unchecked())(parser, ((b"hdmi_ctrl\0".as_ptr()) as *mut u8));
    (*(ddc)).i2c = hdmi_i2c_init(ddc);
    (*(ddc)).isr = Some(hdmi_ddc_isr);
    (*(ddc)).scrambling_isr = Some(sde_hdmi_ddc_scrambling_isr);
    return ddc;
}

// source line 466
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdmi_ddc_put(mut ddc: *mut hdmi_ddc) {
    if !((*(ddc)).i2c).is_null() {
        hdmi_i2c_destroy((*(ddc)).i2c);
    }
}

