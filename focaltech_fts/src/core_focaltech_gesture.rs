// ===========================================================================
// LAYER 1: Module Core Logic — focaltech_gesture
// Source: qcom/opensource/touch-drivers/focaltech_touch/focaltech_gesture.c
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
    pub static mut fts_gesture_data: fts_gesture_st = unsafe { core::mem::zeroed() };
    pub static mut dev_attr_fts_gesture_mode: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"fts_gesture_mode\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(fts_gesture_show);
__init.store = Some(fts_gesture_store);
__init } };
    pub static mut dev_attr_fts_gesture_buf: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"fts_gesture_buf\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(fts_gesture_buf_show);
__init.store = Some(fts_gesture_buf_store);
__init } };
    pub static mut fts_gesture_mode_attrs: [*mut attribute; 3] = unsafe { { let mut __init: [*mut attribute; 3] = core::mem::zeroed();
__init[0] = (((&raw mut (dev_attr_fts_gesture_mode).attr)) as *mut attribute);
__init[1] = (((&raw mut (dev_attr_fts_gesture_buf).attr)) as *mut attribute);
__init[2] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut attribute);
__init } };
    pub static mut fts_gesture_group: attribute_group = unsafe { { let mut __init: attribute_group = core::mem::zeroed();
__init.attrs = (((&raw mut (fts_gesture_mode_attrs))) as *mut *mut attribute);
__init } };
}
use __globals::fts_gesture_data;
use __globals::dev_attr_fts_gesture_mode;
use __globals::dev_attr_fts_gesture_buf;
use __globals::fts_gesture_mode_attrs;
use __globals::fts_gesture_group;

// source line 102
unsafe extern "C" fn fts_gesture_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut count: i32 = (0 as i32);
    let mut val: u8 = (0 as u8);
    let mut ts_data: *mut fts_ts_data = fts_data;
    mutex_lock((((&raw mut (*((*(ts_data)).input_dev)).mutex)) as *mut mutex));
    fts_read_reg((((208 as i32)) as u8), (((&raw mut (val))) as *mut u8));
    count = snprintf(buf, (4096 as u64), ((b"Gesture Mode:%s\n\0".as_ptr()) as *const u8), (if ((((*(ts_data)).gesture_mode) as i32)) != 0 { ((b"On\0".as_ptr()) as *mut u8) } else { ((b"Off\0".as_ptr()) as *mut u8) }));
    { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"Reg(0xD0)=%d\n\0".as_ptr()) as *const u8), ((val) as i32))); count = __nv; __nv };
    mutex_unlock((((&raw mut (*((*(ts_data)).input_dev)).mutex)) as *mut mutex));
    return ((count) as i64);
}

// source line 119
unsafe extern "C" fn fts_gesture_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut ts_data: *mut fts_ts_data = fts_data;
    mutex_lock((((&raw mut (*((*(ts_data)).input_dev)).mutex)) as *mut mutex));
    if (((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((49 as i32))) {
        (*(ts_data)).gesture_mode = ((1 as i32)) != 0;
    } else {
        if (((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((48 as i32))) {
            (*(ts_data)).gesture_mode = ((0 as i32)) != 0;
        }
    }
    mutex_unlock((((&raw mut (*((*(ts_data)).input_dev)).mutex)) as *mut mutex));
    return ((count) as i64);
}

// source line 138
unsafe extern "C" fn fts_gesture_buf_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut count: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut input_dev: *mut input_dev = (*(fts_data)).input_dev;
    let mut gesture: *mut fts_gesture_st = (((&raw mut (fts_gesture_data))) as *mut fts_gesture_st);
    mutex_lock((((&raw mut (*(input_dev)).mutex)) as *mut mutex));
    count = snprintf(buf, (4096 as u64), ((b"Gesture ID:%d\n\0".as_ptr()) as *const u8), (((*(gesture)).gesture_id) as i32));
    { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"Gesture PointNum:%d\n\0".as_ptr()) as *const u8), (((*(gesture)).point_num) as i32))); count = __nv; __nv };
    { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"Gesture Points Buffer:\n\0".as_ptr()) as *const u8))); count = __nv; __nv };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
            { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"%3d(%4d,%4d) \0".as_ptr()) as *const u8), i, (((*((((&raw mut (*(gesture)).coordinate_x)) as *mut u16)).wrapping_offset((i) as isize))) as i32), (((*((((&raw mut (*(gesture)).coordinate_y)) as *mut u16)).wrapping_offset((i) as isize))) as i32))); count = __nv; __nv };
            if (({ let __a: i32 = ((i).wrapping_add((1 as i32))); let __b: i32 = (4 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as i32))) {
                { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"\n\0".as_ptr()) as *const u8))); count = __nv; __nv };
            }
        }
    }
    { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"\n\0".as_ptr()) as *const u8))); count = __nv; __nv };
    mutex_unlock((((&raw mut (*(input_dev)).mutex)) as *mut mutex));
    return ((count) as i64);
}

// source line 166
unsafe extern "C" fn fts_gesture_buf_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    return ((((1 as i32)).wrapping_neg()) as i64);
}

// source line 197
unsafe extern "C" fn fts_create_gesture_sysfs(mut dev: *mut device) -> i32 {
    let mut ret: i32 = (0 as i32);
    ret = sysfs_create_group((((&raw mut (*(dev)).kobj)) as *mut kobject), (((((&raw mut (fts_gesture_group))) as *mut attribute_group)) as *const attribute_group));
    if (ret) != 0 {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:gesture sys node create fail\n\0".as_ptr()) as *const u8), ((b"fts_create_gesture_sysfs\0".as_ptr()) as *const u8)) };
        }
        sysfs_remove_group((((&raw mut (*(dev)).kobj)) as *mut kobject), (((((&raw mut (fts_gesture_group))) as *mut attribute_group)) as *const attribute_group));
        return ret;
    }
    return (0 as i32);
}

// source line 211
unsafe extern "C" fn fts_gesture_report(mut input_dev: *mut input_dev, mut gesture_id: i32) {
    let mut gesture: i32 = 0 as i32;
    match ((gesture_id) as i128) {
        32 => '__kf_sw_1: {
            gesture = (105 as i32);
            break '__kf_sw_1;
        },
        33 => '__kf_sw_1: {
            gesture = (106 as i32);
            break '__kf_sw_1;
        },
        34 => '__kf_sw_1: {
            gesture = (103 as i32);
            break '__kf_sw_1;
        },
        35 => '__kf_sw_1: {
            gesture = (108 as i32);
            break '__kf_sw_1;
        },
        36 => '__kf_sw_1: {
            gesture = (116 as i32);
            break '__kf_sw_1;
        },
        48 => '__kf_sw_1: {
            gesture = (24 as i32);
            break '__kf_sw_1;
        },
        49 => '__kf_sw_1: {
            gesture = (17 as i32);
            break '__kf_sw_1;
        },
        50 => '__kf_sw_1: {
            gesture = (50 as i32);
            break '__kf_sw_1;
        },
        51 => '__kf_sw_1: {
            gesture = (18 as i32);
            break '__kf_sw_1;
        },
        68 => '__kf_sw_1: {
            gesture = (38 as i32);
            break '__kf_sw_1;
        },
        70 => '__kf_sw_1: {
            gesture = (31 as i32);
            break '__kf_sw_1;
        },
        84 => '__kf_sw_1: {
            gesture = (47 as i32);
            break '__kf_sw_1;
        },
        65 => '__kf_sw_1: {
            gesture = (44 as i32);
            break '__kf_sw_1;
        },
        52 => '__kf_sw_1: {
            gesture = (46 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            gesture = ((1 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    if ((gesture) != (((1 as i32)).wrapping_neg())) {
        input_report_key(input_dev, ((gesture) as u32), (1 as i32));
        input_sync(input_dev);
        input_report_key(input_dev, ((gesture) as u32), (0 as i32));
        input_sync(input_dev);
    }
}

// source line 303
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_gesture_readdata(mut ts_data: *mut fts_ts_data, mut data: *mut u8) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut index: i32 = (0 as i32);
    let mut buf: [u8; 28] = { let mut __init: [u8; 28] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut input_dev: *mut input_dev = (*(ts_data)).input_dev;
    let mut gesture: *mut fts_gesture_st = (((&raw mut (fts_gesture_data))) as *mut fts_gesture_st);
    if (((!((*(ts_data)).suspended))) || ((!((*(ts_data)).gesture_mode)))) {
        return (1 as i32);
    }
    ret = fts_read_reg((((208 as i32)) as u8), (((((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
    if ((((ret) < ((0 as i32)))) || ((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((1 as i32))))) {
        return (1 as i32);
    }
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((211 as i32)) as u8);
    ret = fts_read((((((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as *mut u8), (((1 as i32)) as u32), (((((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as *mut u8), (((26 as i32)) as u32));
    if ((ret) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:read gesture header data fail\n\0".as_ptr()) as *const u8), ((b"fts_gesture_readdata\0".as_ptr()) as *const u8)) };
        }
        return ret;
    }
    memset((((((&raw mut (*(gesture)).coordinate_x)) as *mut u16)) as *mut core::ffi::c_void), (0 as i32), (12 as u64));
    memset((((((&raw mut (*(gesture)).coordinate_y)) as *mut u16)) as *mut core::ffi::c_void), (0 as i32), (12 as u64));
    (*(gesture)).gesture_id = (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize));
    (*(gesture)).point_num = (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
            index = (((((4 as i32)).wrapping_mul(i))).wrapping_add((4 as i32)));
            (*((((&raw mut (*(gesture)).coordinate_x)) as *mut u16)).wrapping_offset((i) as isize)) = (((((((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((((0 as i32)).wrapping_add(index))) as isize))) as i32)) & ((15 as i32)))) << (((8 as i32)) as u32))).wrapping_add((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((((1 as i32)).wrapping_add(index))) as isize))) as i32)))) as u16);
            (*((((&raw mut (*(gesture)).coordinate_y)) as *mut u16)).wrapping_offset((i) as isize)) = (((((((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((((2 as i32)).wrapping_add(index))) as isize))) as i32)) & ((15 as i32)))) << (((8 as i32)) as u32))).wrapping_add((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((((3 as i32)).wrapping_add(index))) as isize))) as i32)))) as u16);
        }
    }
    fts_gesture_report(input_dev, (((*(gesture)).gesture_id) as i32));
    return (0 as i32);
}

// source line 352
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_gesture_recovery(mut ts_data: *mut fts_ts_data) {
    if ((((((*(ts_data)).gesture_mode) as i32)) != 0) && (((((*(ts_data)).suspended) as i32)) != 0)) {
        fts_write_reg((((209 as i32)) as u8), (((255 as i32)) as u8));
        fts_write_reg((((210 as i32)) as u8), (((255 as i32)) as u8));
        fts_write_reg((((213 as i32)) as u8), (((255 as i32)) as u8));
        fts_write_reg((((214 as i32)) as u8), (((255 as i32)) as u8));
        fts_write_reg((((215 as i32)) as u8), (((255 as i32)) as u8));
        fts_write_reg((((216 as i32)) as u8), (((255 as i32)) as u8));
        fts_write_reg((((208 as i32)) as u8), (((1 as i32)) as u8));
    }
}

// source line 366
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_gesture_suspend(mut ts_data: *mut fts_ts_data) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut state: u8 = (((255 as i32)) as u8);
    if (enable_irq_wake((((*(ts_data)).irq) as u32))) != 0 {
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((5 as i32)))) { break '__kf_loop_1; }
            fts_write_reg((((209 as i32)) as u8), (((255 as i32)) as u8));
            fts_write_reg((((210 as i32)) as u8), (((255 as i32)) as u8));
            fts_write_reg((((213 as i32)) as u8), (((255 as i32)) as u8));
            fts_write_reg((((214 as i32)) as u8), (((255 as i32)) as u8));
            fts_write_reg((((215 as i32)) as u8), (((255 as i32)) as u8));
            fts_write_reg((((216 as i32)) as u8), (((255 as i32)) as u8));
            fts_write_reg((((208 as i32)) as u8), (((1 as i32)) as u8));
            msleep((((1 as i32)) as u32));
            fts_read_reg((((208 as i32)) as u8), (((&raw mut (state))) as *mut u8));
            if ((((state) as i32)) == ((1 as i32))) {
                break '__kf_loop_1;
            }
        }
    }
    if ((i) >= ((5 as i32))) {
        { {
}
_printk(((b"\x013[FTS_TS/E]%s:make IC enter into gesture(suspend) fail,state:%x\n\0".as_ptr()) as *const u8), ((b"fts_gesture_suspend\0".as_ptr()) as *const u8), ((state) as i32)) };
    } else {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:Enter into gesture(suspend) successfully\n\0".as_ptr()) as *const u8), ((b"fts_gesture_suspend\0".as_ptr()) as *const u8)) };
    }
    return (0 as i32);
}

// source line 399
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_gesture_resume(mut ts_data: *mut fts_ts_data) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut state: u8 = (((255 as i32)) as u8);
    if (disable_irq_wake((((*(ts_data)).irq) as u32))) != 0 {
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((5 as i32)))) { break '__kf_loop_1; }
            fts_write_reg((((208 as i32)) as u8), (0 as u8));
            msleep((((1 as i32)) as u32));
            fts_read_reg((((208 as i32)) as u8), (((&raw mut (state))) as *mut u8));
            if ((((state) as i32)) == ((0 as i32))) {
                break '__kf_loop_1;
            }
        }
    }
    if ((i) >= ((5 as i32))) {
        { {
}
_printk(((b"\x013[FTS_TS/E]%s:make IC exit gesture(resume) fail,state:%x\n\0".as_ptr()) as *const u8), ((b"fts_gesture_resume\0".as_ptr()) as *const u8), ((state) as i32)) };
    } else {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:resume from gesture successfully\n\0".as_ptr()) as *const u8), ((b"fts_gesture_resume\0".as_ptr()) as *const u8)) };
    }
    return (0 as i32);
}

// source line 426
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_gesture_init(mut ts_data: *mut fts_ts_data) -> i32 {
    let mut input_dev: *mut input_dev = (*(ts_data)).input_dev;
    input_set_capability(input_dev, (((1 as i32)) as u32), (((116 as i32)) as u32));
    input_set_capability(input_dev, (((1 as i32)) as u32), (((22 as i32)) as u32));
    input_set_capability(input_dev, (((1 as i32)) as u32), (((103 as i32)) as u32));
    input_set_capability(input_dev, (((1 as i32)) as u32), (((108 as i32)) as u32));
    input_set_capability(input_dev, (((1 as i32)) as u32), (((105 as i32)) as u32));
    input_set_capability(input_dev, (((1 as i32)) as u32), (((106 as i32)) as u32));
    input_set_capability(input_dev, (((1 as i32)) as u32), (((24 as i32)) as u32));
    input_set_capability(input_dev, (((1 as i32)) as u32), (((18 as i32)) as u32));
    input_set_capability(input_dev, (((1 as i32)) as u32), (((50 as i32)) as u32));
    input_set_capability(input_dev, (((1 as i32)) as u32), (((38 as i32)) as u32));
    input_set_capability(input_dev, (((1 as i32)) as u32), (((17 as i32)) as u32));
    input_set_capability(input_dev, (((1 as i32)) as u32), (((31 as i32)) as u32));
    input_set_capability(input_dev, (((1 as i32)) as u32), (((47 as i32)) as u32));
    input_set_capability(input_dev, (((1 as i32)) as u32), (((44 as i32)) as u32));
    input_set_capability(input_dev, (((1 as i32)) as u32), (((46 as i32)) as u32));
    (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { { generic___set_bit((((106 as i32)) as u64), (((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as *mut u64)); } } else { { generic___set_bit((((106 as i32)) as u64), (((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as *mut u64)); } });
    (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { { generic___set_bit((((105 as i32)) as u64), (((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as *mut u64)); } } else { { generic___set_bit((((105 as i32)) as u64), (((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as *mut u64)); } });
    (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { { generic___set_bit((((103 as i32)) as u64), (((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as *mut u64)); } } else { { generic___set_bit((((103 as i32)) as u64), (((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as *mut u64)); } });
    (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { { generic___set_bit((((108 as i32)) as u64), (((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as *mut u64)); } } else { { generic___set_bit((((108 as i32)) as u64), (((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as *mut u64)); } });
    (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { { generic___set_bit((((22 as i32)) as u64), (((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as *mut u64)); } } else { { generic___set_bit((((22 as i32)) as u64), (((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as *mut u64)); } });
    (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { { generic___set_bit((((24 as i32)) as u64), (((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as *mut u64)); } } else { { generic___set_bit((((24 as i32)) as u64), (((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as *mut u64)); } });
    (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { { generic___set_bit((((18 as i32)) as u64), (((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as *mut u64)); } } else { { generic___set_bit((((18 as i32)) as u64), (((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as *mut u64)); } });
    (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { { generic___set_bit((((50 as i32)) as u64), (((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as *mut u64)); } } else { { generic___set_bit((((50 as i32)) as u64), (((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as *mut u64)); } });
    (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { { generic___set_bit((((17 as i32)) as u64), (((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as *mut u64)); } } else { { generic___set_bit((((17 as i32)) as u64), (((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as *mut u64)); } });
    (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { { generic___set_bit((((38 as i32)) as u64), (((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as *mut u64)); } } else { { generic___set_bit((((38 as i32)) as u64), (((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as *mut u64)); } });
    (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { { generic___set_bit((((31 as i32)) as u64), (((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as *mut u64)); } } else { { generic___set_bit((((31 as i32)) as u64), (((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as *mut u64)); } });
    (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { { generic___set_bit((((47 as i32)) as u64), (((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as *mut u64)); } } else { { generic___set_bit((((47 as i32)) as u64), (((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as *mut u64)); } });
    (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { { generic___set_bit((((46 as i32)) as u64), (((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as *mut u64)); } } else { { generic___set_bit((((46 as i32)) as u64), (((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as *mut u64)); } });
    (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { { generic___set_bit((((44 as i32)) as u64), (((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as *mut u64)); } } else { { generic___set_bit((((44 as i32)) as u64), (((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as *mut u64)); } });
    fts_create_gesture_sysfs((*(ts_data)).dev);
    memset((((((&raw mut (fts_gesture_data))) as *mut fts_gesture_st)) as *mut core::ffi::c_void), (0 as i32), (26u64));
    (*(ts_data)).gesture_mode = ((0 as i32)) != 0;
    return (0 as i32);
}

// source line 471
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_gesture_exit(mut ts_data: *mut fts_ts_data) -> i32 {
    sysfs_remove_group((((&raw mut (*((*(ts_data)).dev)).kobj)) as *mut kobject), (((((&raw mut (fts_gesture_group))) as *mut attribute_group)) as *const attribute_group));
    return (0 as i32);
}

