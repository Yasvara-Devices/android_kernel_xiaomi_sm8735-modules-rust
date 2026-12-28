// ===========================================================================
// LAYER 1: Module Core Logic — focaltech_ex_mode
// Source: qcom/opensource/touch-drivers/focaltech_touch/focaltech_ex_mode.c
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
    pub static mut dev_attr_fts_glove_mode: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"fts_glove_mode\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(fts_glove_mode_show);
__init.store = Some(fts_glove_mode_store);
__init } };
    pub static mut dev_attr_fts_cover_mode: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"fts_cover_mode\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(fts_cover_mode_show);
__init.store = Some(fts_cover_mode_store);
__init } };
    pub static mut dev_attr_fts_charger_mode: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"fts_charger_mode\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(fts_charger_mode_show);
__init.store = Some(fts_charger_mode_store);
__init } };
    pub static mut dev_attr_fts_report_rate: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"fts_report_rate\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(fts_report_rate_show);
__init.store = Some(fts_report_rate_store);
__init } };
    pub static mut fts_touch_mode_attrs: [*mut attribute; 5] = unsafe { { let mut __init: [*mut attribute; 5] = core::mem::zeroed();
__init[0] = (((&raw mut (dev_attr_fts_glove_mode).attr)) as *mut attribute);
__init[1] = (((&raw mut (dev_attr_fts_cover_mode).attr)) as *mut attribute);
__init[2] = (((&raw mut (dev_attr_fts_charger_mode).attr)) as *mut attribute);
__init[3] = (((&raw mut (dev_attr_fts_report_rate).attr)) as *mut attribute);
__init[4] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut attribute);
__init } };
    pub static mut fts_touch_mode_group: attribute_group = unsafe { { let mut __init: attribute_group = core::mem::zeroed();
__init.attrs = (((&raw mut (fts_touch_mode_attrs))) as *mut *mut attribute);
__init } };
}
use __globals::dev_attr_fts_glove_mode;
use __globals::dev_attr_fts_cover_mode;
use __globals::dev_attr_fts_charger_mode;
use __globals::dev_attr_fts_report_rate;
use __globals::fts_touch_mode_attrs;
use __globals::fts_touch_mode_group;

// source line 62
unsafe extern "C" fn fts_ex_mode_switch(mut mode: u32, mut value: u8) -> i32 {
    let mut ret: i32 = (0 as i32);
    match ((mode) as i128) {
        0 => '__kf_sw_1: {
            ret = fts_write_reg((((192 as i32)) as u8), (((if ((((value) as i32)) > ((0 as i32))) { (1 as i32) } else { (0 as i32) })) as u8));
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:MODE_GLOVE switch to %d fail\n\0".as_ptr()) as *const u8), ((b"fts_ex_mode_switch\0".as_ptr()) as *const u8), ((value) as i32)) };
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            ret = fts_write_reg((((193 as i32)) as u8), (((if ((((value) as i32)) > ((0 as i32))) { (1 as i32) } else { (0 as i32) })) as u8));
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:MODE_COVER switch to %d fail\n\0".as_ptr()) as *const u8), ((b"fts_ex_mode_switch\0".as_ptr()) as *const u8), ((value) as i32)) };
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            ret = fts_write_reg((((139 as i32)) as u8), (((if ((((value) as i32)) > ((0 as i32))) { (1 as i32) } else { (0 as i32) })) as u8));
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:MODE_CHARGER switch to %d fail\n\0".as_ptr()) as *const u8), ((b"fts_ex_mode_switch\0".as_ptr()) as *const u8), ((value) as i32)) };
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            ret = fts_write_reg((((136 as i32)) as u8), value);
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:REPORT_RATE switch to %d fail\n\0".as_ptr()) as *const u8), ((b"fts_ex_mode_switch\0".as_ptr()) as *const u8), ((value) as i32)) };
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:mode(%d) unsupport\n\0".as_ptr()) as *const u8), ((b"fts_ex_mode_switch\0".as_ptr()) as *const u8), mode) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 100
unsafe extern "C" fn fts_glove_mode_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut count: i32 = (0 as i32);
    let mut val: u8 = (0 as u8);
    let mut ts_data: *mut fts_ts_data = fts_data;
    let mut input_dev: *mut input_dev = (*(ts_data)).input_dev;
    mutex_lock((((&raw mut (*(input_dev)).mutex)) as *mut mutex));
    fts_read_reg((((192 as i32)) as u8), (((&raw mut (val))) as *mut u8));
    count = scnprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"Glove Mode:%s\n\0".as_ptr()) as *const u8), (if ((((*(ts_data)).glove_mode) as i32)) != 0 { ((b"On\0".as_ptr()) as *mut u8) } else { ((b"Off\0".as_ptr()) as *mut u8) }));
    { let __old = count; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((count) as isize), (((4096 as u64)).wrapping_sub(((count) as u64))), ((b"Glove Reg(0xC0):%d\n\0".as_ptr()) as *const u8), ((val) as i32))); count = __nv; __nv };
    mutex_unlock((((&raw mut (*(input_dev)).mutex)) as *mut mutex));
    return ((count) as i64);
}

// source line 119
unsafe extern "C" fn fts_glove_mode_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut ret: i32 = (0 as i32);
    let mut ts_data: *mut fts_ts_data = fts_data;
    if (((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((49 as i32))) {
        if (!((*(ts_data)).glove_mode)) {
            ret = fts_ex_mode_switch((0 as u32), (((1 as i32)) as u8));
            if ((ret) >= ((0 as i32))) {
                (*(ts_data)).glove_mode = ((1 as i32)) != 0;
            }
        }
    } else {
        if (((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((48 as i32))) {
            if (*(ts_data)).glove_mode {
                ret = fts_ex_mode_switch((0 as u32), (0 as u8));
                if ((ret) >= ((0 as i32))) {
                    (*(ts_data)).glove_mode = ((0 as i32)) != 0;
                }
            }
        }
    }
    return ((count) as i64);
}

// source line 149
unsafe extern "C" fn fts_cover_mode_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut count: i32 = (0 as i32);
    let mut val: u8 = (0 as u8);
    let mut ts_data: *mut fts_ts_data = fts_data;
    let mut input_dev: *mut input_dev = (*(ts_data)).input_dev;
    mutex_lock((((&raw mut (*(input_dev)).mutex)) as *mut mutex));
    fts_read_reg((((193 as i32)) as u8), (((&raw mut (val))) as *mut u8));
    count = scnprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"Cover Mode:%s\n\0".as_ptr()) as *const u8), (if ((((*(ts_data)).cover_mode) as i32)) != 0 { ((b"On\0".as_ptr()) as *mut u8) } else { ((b"Off\0".as_ptr()) as *mut u8) }));
    { let __old = count; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((count) as isize), (((4096 as u64)).wrapping_sub(((count) as u64))), ((b"Cover Reg(0xC1):%d\n\0".as_ptr()) as *const u8), ((val) as i32))); count = __nv; __nv };
    mutex_unlock((((&raw mut (*(input_dev)).mutex)) as *mut mutex));
    return ((count) as i64);
}

// source line 168
unsafe extern "C" fn fts_cover_mode_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut ret: i32 = (0 as i32);
    let mut ts_data: *mut fts_ts_data = fts_data;
    if (((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((49 as i32))) {
        if (!((*(ts_data)).cover_mode)) {
            ret = fts_ex_mode_switch((((1 as i32)) as u32), (((1 as i32)) as u8));
            if ((ret) >= ((0 as i32))) {
                (*(ts_data)).cover_mode = ((1 as i32)) != 0;
            }
        }
    } else {
        if (((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((48 as i32))) {
            if (*(ts_data)).cover_mode {
                ret = fts_ex_mode_switch((((1 as i32)) as u32), (0 as u8));
                if ((ret) >= ((0 as i32))) {
                    (*(ts_data)).cover_mode = ((0 as i32)) != 0;
                }
            }
        }
    }
    return ((count) as i64);
}

// source line 197
unsafe extern "C" fn fts_charger_mode_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut count: i32 = (0 as i32);
    let mut val: u8 = (0 as u8);
    let mut ts_data: *mut fts_ts_data = fts_data;
    let mut input_dev: *mut input_dev = (*(ts_data)).input_dev;
    mutex_lock((((&raw mut (*(input_dev)).mutex)) as *mut mutex));
    fts_read_reg((((139 as i32)) as u8), (((&raw mut (val))) as *mut u8));
    count = scnprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"Charger Mode:%s\n\0".as_ptr()) as *const u8), (if ((((*(ts_data)).charger_mode) as i32)) != 0 { ((b"On\0".as_ptr()) as *mut u8) } else { ((b"Off\0".as_ptr()) as *mut u8) }));
    { let __old = count; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((count) as isize), (((4096 as u64)).wrapping_sub(((count) as u64))), ((b"Charger Reg(0x8B):%d\n\0".as_ptr()) as *const u8), ((val) as i32))); count = __nv; __nv };
    mutex_unlock((((&raw mut (*(input_dev)).mutex)) as *mut mutex));
    return ((count) as i64);
}

// source line 216
unsafe extern "C" fn fts_charger_mode_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut ret: i32 = (0 as i32);
    let mut ts_data: *mut fts_ts_data = fts_data;
    if (((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((49 as i32))) {
        if (!((*(ts_data)).charger_mode)) {
            ret = fts_ex_mode_switch((((2 as i32)) as u32), (((1 as i32)) as u8));
            if ((ret) >= ((0 as i32))) {
                (*(ts_data)).charger_mode = ((1 as i32)) != 0;
            }
        }
    } else {
        if (((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((48 as i32))) {
            if (*(ts_data)).charger_mode {
                ret = fts_ex_mode_switch((((2 as i32)) as u32), (0 as u8));
                if ((ret) >= ((0 as i32))) {
                    (*(ts_data)).charger_mode = ((0 as i32)) != 0;
                }
            }
        }
    }
    return ((count) as i64);
}

// source line 245
unsafe extern "C" fn fts_report_rate_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut count: i32 = (0 as i32);
    let mut val: u8 = (0 as u8);
    let mut ts_data: *mut fts_ts_data = fts_data;
    let mut input_dev: *mut input_dev = (*(ts_data)).input_dev;
    mutex_lock((((&raw mut (*(input_dev)).mutex)) as *mut mutex));
    fts_read_reg((((136 as i32)) as u8), (((&raw mut (val))) as *mut u8));
    count = scnprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"Report Rate:%d\n\0".as_ptr()) as *const u8), (*(ts_data)).report_rate);
    { let __old = count; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((count) as isize), (((4096 as u64)).wrapping_sub(((count) as u64))), ((b"Report Rate Reg(0x88):%d\n\0".as_ptr()) as *const u8), ((val) as i32))); count = __nv; __nv };
    mutex_unlock((((&raw mut (*(input_dev)).mutex)) as *mut mutex));
    return ((count) as i64);
}

// source line 264
unsafe extern "C" fn fts_report_rate_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut ret: i32 = (0 as i32);
    let mut ts_data: *mut fts_ts_data = fts_data;
    let mut rate: i32 = 0 as i32;
    ret = kstrtoint(buf, (((16 as i32)) as u32), (((&raw mut (rate))) as *mut i32));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    if ((rate) != ((*(ts_data)).report_rate)) {
        ret = fts_ex_mode_switch((((3 as i32)) as u32), ((rate) as u8));
        if ((ret) >= ((0 as i32))) {
            (*(ts_data)).report_rate = rate;
        }
    }
    return ((count) as i64);
}

// source line 314
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_ex_mode_recovery(mut ts_data: *mut fts_ts_data) -> i32 {
    if (*(ts_data)).glove_mode {
        fts_ex_mode_switch((0 as u32), (((1 as i32)) as u8));
    }
    if (*(ts_data)).cover_mode {
        fts_ex_mode_switch((((1 as i32)) as u32), (((1 as i32)) as u8));
    }
    if (*(ts_data)).charger_mode {
        fts_ex_mode_switch((((2 as i32)) as u32), (((1 as i32)) as u8));
    }
    if (((*(ts_data)).report_rate) > ((0 as i32))) {
        fts_ex_mode_switch((((3 as i32)) as u32), (((*(ts_data)).report_rate) as u8));
    }
    return (0 as i32);
}

// source line 334
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_ex_mode_init(mut ts_data: *mut fts_ts_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    (*(ts_data)).glove_mode = ((0 as i32)) != 0;
    (*(ts_data)).cover_mode = ((0 as i32)) != 0;
    (*(ts_data)).charger_mode = ((0 as i32)) != 0;
    (*(ts_data)).report_rate = (0 as i32);
    ret = sysfs_create_group((((&raw mut (*((*(ts_data)).dev)).kobj)) as *mut kobject), (((((&raw mut (fts_touch_mode_group))) as *mut attribute_group)) as *const attribute_group));
    if ((ret) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:create sysfs(ex_mode) fail\n\0".as_ptr()) as *const u8), ((b"fts_ex_mode_init\0".as_ptr()) as *const u8)) };
        }
        sysfs_remove_group((((&raw mut (*((*(ts_data)).dev)).kobj)) as *mut kobject), (((((&raw mut (fts_touch_mode_group))) as *mut attribute_group)) as *const attribute_group));
        return ret;
    } else {
    }
    return (0 as i32);
}

// source line 355
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_ex_mode_exit(mut ts_data: *mut fts_ts_data) -> i32 {
    sysfs_remove_group((((&raw mut (*((*(ts_data)).dev)).kobj)) as *mut kobject), (((((&raw mut (fts_touch_mode_group))) as *mut attribute_group)) as *const attribute_group));
    return (0 as i32);
}

