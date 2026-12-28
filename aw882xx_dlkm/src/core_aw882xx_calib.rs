// ===========================================================================
// LAYER 1: Module Core Logic — aw882xx_calib
// Source: qcom/opensource/audio-kernel/asoc/codecs/aw882xx/aw882xx_calib.c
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
    pub static mut is_single_cali: bool = false;
    pub static mut cali_str: [*const u8; 17] = unsafe { { let mut __init: [*const u8; 17] = core::mem::zeroed();
__init[0] = ((b"none\0".as_ptr()) as *const u8);
__init[1] = ((b"start_cali\0".as_ptr()) as *const u8);
__init[2] = ((b"cali_re\0".as_ptr()) as *const u8);
__init[3] = ((b"cali_f0\0".as_ptr()) as *const u8);
__init[4] = ((b"store_re\0".as_ptr()) as *const u8);
__init[5] = ((b"show_re\0".as_ptr()) as *const u8);
__init[6] = ((b"show_r0\0".as_ptr()) as *const u8);
__init[7] = ((b"show_cali_f0\0".as_ptr()) as *const u8);
__init[8] = ((b"show_f0\0".as_ptr()) as *const u8);
__init[9] = ((b"show_te\0".as_ptr()) as *const u8);
__init[10] = ((b"show_st\0".as_ptr()) as *const u8);
__init[11] = ((b"dev_sel\0".as_ptr()) as *const u8);
__init[12] = ((b"get_ver\0".as_ptr()) as *const u8);
__init[13] = ((b"get_dev_num\0".as_ptr()) as *const u8);
__init[14] = ((b"cali_q_f0\0".as_ptr()) as *const u8);
__init[15] = ((b"show_q_f0\0".as_ptr()) as *const u8);
__init[16] = ((b"get_re_range\0".as_ptr()) as *const u8);
__init } };
    pub static mut ch_name: [*mut u8; 8] = unsafe { { let mut __init: [*mut u8; 8] = core::mem::zeroed();
__init[0] = ((b"pri_l\0".as_ptr()) as *mut u8);
__init[1] = ((b"pri_r\0".as_ptr()) as *mut u8);
__init[2] = ((b"sec_l\0".as_ptr()) as *mut u8);
__init[3] = ((b"sec_r\0".as_ptr()) as *mut u8);
__init[4] = ((b"tert_l\0".as_ptr()) as *mut u8);
__init[5] = ((b"tert_r\0".as_ptr()) as *mut u8);
__init[6] = ((b"quat_l\0".as_ptr()) as *mut u8);
__init[7] = ((b"quat_r\0".as_ptr()) as *mut u8);
__init } };
    pub static mut g_cali_re_time: u32 = (((3000 as i32)) as u32);
    pub static mut g_msic_wr_flag: u32 = (0 as u32);
    pub static mut g_dev_select: u32 = (0 as u32);
    pub static mut g_cali_status: u32 = 0 as u32;
    pub static mut g_misc_dev: *mut miscdevice = (core::ptr::null_mut::<core::ffi::c_void>() as *mut miscdevice);
    pub static mut g_cali_lock: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static mut dev_attr_cali_time: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"cali_time\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(cali_time_show);
__init.store = Some(cali_time_store);
__init } };
    pub static mut dev_attr_cali: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"cali\0".as_ptr()) as *const u8);
__init.attr.mode = (((128 as i32)) as u16);
__init.show = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *mut u8) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init.store = Some(cali_store);
__init } };
    pub static mut dev_attr_cali_re: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"cali_re\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(cali_re_show);
__init.store = Some(cali_re_store);
__init } };
    pub static mut dev_attr_cali_f0: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"cali_f0\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(cali_f0_show);
__init.store = Some(cali_f0_store);
__init } };
    pub static mut dev_attr_re_show: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"re_show\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(re_show_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_f0_show: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"f0_show\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(f0_show_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_re_range: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"re_range\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(re_range_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut aw_cali_attr: [*mut attribute; 8] = unsafe { { let mut __init: [*mut attribute; 8] = core::mem::zeroed();
__init[0] = (((&raw mut (dev_attr_cali_time).attr)) as *mut attribute);
__init[1] = (((&raw mut (dev_attr_cali).attr)) as *mut attribute);
__init[2] = (((&raw mut (dev_attr_cali_re).attr)) as *mut attribute);
__init[3] = (((&raw mut (dev_attr_cali_f0).attr)) as *mut attribute);
__init[4] = (((&raw mut (dev_attr_re_show).attr)) as *mut attribute);
__init[5] = (((&raw mut (dev_attr_f0_show).attr)) as *mut attribute);
__init[6] = (((&raw mut (dev_attr_re_range).attr)) as *mut attribute);
__init[7] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut attribute);
__init } };
    pub static mut aw_cali_attr_group: attribute_group = unsafe { { let mut __init: attribute_group = core::mem::zeroed();
__init.attrs = (((&raw mut (aw_cali_attr))) as *mut *mut attribute);
__init } };
    pub static mut class_attr_cali_time: class_attribute = unsafe { { let mut __init: class_attribute = core::mem::zeroed();
__init.attr.name = ((b"cali_time\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(aw_cali_class_time_show);
__init.store = Some(aw_cali_class_time_store);
__init } };
    pub static mut class_attr_re25_calib: class_attribute = unsafe { { let mut __init: class_attribute = core::mem::zeroed();
__init.attr.name = ((b"re25_calib\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(aw_cali_class_cali_re_show);
__init.store = Some(aw_cali_class_cali_re_store);
__init } };
    pub static mut class_attr_f0_calib: class_attribute = unsafe { { let mut __init: class_attribute = core::mem::zeroed();
__init.attr.name = ((b"f0_calib\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(aw_cali_class_cali_f0_show);
__init.store = Some(aw_cali_class_cali_f0_store);
__init } };
    pub static mut class_attr_re_show: class_attribute = unsafe { { let mut __init: class_attribute = core::mem::zeroed();
__init.attr.name = ((b"re_show\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(aw_cali_class_re_show);
__init.store = (Option::<unsafe extern "C" fn(*const class, *const class_attribute, *const u8, u64) -> i64>::None);
__init } };
    pub static mut class_attr_f0_show: class_attribute = unsafe { { let mut __init: class_attribute = core::mem::zeroed();
__init.attr.name = ((b"f0_show\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(aw_cali_class_f0_show);
__init.store = (Option::<unsafe extern "C" fn(*const class, *const class_attribute, *const u8, u64) -> i64>::None);
__init } };
    pub static mut class_att_re_range: class_attribute = unsafe { { let mut __init: class_attribute = core::mem::zeroed();
__init.attr.name = ((b"re_range\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(aw_class_re_range_show);
__init.store = (Option::<unsafe extern "C" fn(*const class, *const class_attribute, *const u8, u64) -> i64>::None);
__init } };
    pub static mut aw_cali_class: class = unsafe { { let mut __init: class = core::mem::zeroed();
__init.name = ((b"smartpa\0".as_ptr()) as *const u8);
__init } };
    pub static aw_cali_misc_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(aw_cali_misc_open);
__init.read = Some(aw_cali_misc_read);
__init.write = Some(aw_cali_misc_write);
__init.release = Some(aw_cali_misc_release);
__init.unlocked_ioctl = Some(aw_cali_misc_unlocked_ioctl);
__init } };
    pub static mut misc_cali: miscdevice = unsafe { { let mut __init: miscdevice = core::mem::zeroed();
__init.name = ((b"aw882xx_smartpa\0".as_ptr()) as *const u8);
__init.minor = (255 as i32);
__init.fops = (((&raw const (aw_cali_misc_fops))) as *const file_operations);
__init } };
}
use __globals::is_single_cali;
use __globals::cali_str;
use __globals::ch_name;
use __globals::g_cali_re_time;
use __globals::g_msic_wr_flag;
use __globals::g_dev_select;
use __globals::g_cali_status;
use __globals::g_misc_dev;
use __globals::g_cali_lock;
use __globals::dev_attr_cali_time;
use __globals::dev_attr_cali;
use __globals::dev_attr_cali_re;
use __globals::dev_attr_cali_f0;
use __globals::dev_attr_re_show;
use __globals::dev_attr_f0_show;
use __globals::dev_attr_re_range;
use __globals::aw_cali_attr;
use __globals::aw_cali_attr_group;
use __globals::class_attr_cali_time;
use __globals::class_attr_re25_calib;
use __globals::class_attr_f0_calib;
use __globals::class_attr_re_show;
use __globals::class_attr_f0_show;
use __globals::class_att_re_range;
use __globals::aw_cali_class;
use __globals::aw_cali_misc_fops;
use __globals::misc_cali;

// source line 192
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw_cali_write_re_to_nvram(mut cali_re: i32, mut channel: i32) -> i32 {
    return (0 as i32);
}

// source line 205
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_cali_read_re_from_nvram(mut cali_re: *mut i32, mut channel: i32) -> i32 {
    return (0 as i32);
}

// source line 219
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_cali_check_result(mut cali_desc: *mut aw_cali_desc) -> bool {
    if ((((((*(cali_desc)).cali_check_st) as i32)) != 0) && ((((((*(cali_desc)).cali_result) as i32)) == (((-1i128) as i32))))) {
        return ((0 as i32)) != 0;
    } else {
        return ((1 as i32)) != 0;
    }
    false
}

// source line 229
unsafe extern "C" fn aw_cali_svc_run_mute(mut aw_dev: *mut aw_device, mut cali_result: i8) {
    (0 as i32);
    if (((*(aw_dev)).cali_desc).cali_check_st) != 0 {
        if ((((cali_result) as i32)) == (((-1i128) as i32))) {
            aw882xx_dev_mute(aw_dev, ((1 as i32)) != 0);
        } else {
            if ((((cali_result) as i32)) == ((1 as i32))) {
                aw882xx_dev_mute(aw_dev, ((0 as i32)) != 0);
            } else {
                (0 as i32);
            }
        }
    } else {
        (0 as i32);
    }
    (0 as i32);
}

// source line 247
unsafe extern "C" fn aw_cali_svc_get_dev_re_range(mut aw_dev: *mut aw_device, mut data_buf: *mut u32) -> i32 {
    (*(data_buf).wrapping_offset(((0 as i32)) as isize)) = (*(aw_dev)).re_min;
    (*(data_buf).wrapping_offset(((1 as i32)) as isize)) = (*(aw_dev)).re_max;
    return (0 as i32);
}

// source line 256
unsafe extern "C" fn aw_cali_svc_get_devs_re_range(mut aw_dev: *mut aw_device, mut data_buf: *mut u32, mut num: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut cnt: i32 = (0 as i32);
    let mut dev_list: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut pos: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut local_dev: *mut aw_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_device);
    ret = aw882xx_dev_get_list_head((((&raw mut (dev_list))) as *mut *mut list_head));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: get dev list failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_svc_get_devs_re_range\0".as_ptr()) as *const u8)) };
        return ret;
    }
    {
        pos = (*(dev_list)).next;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut list_head = (*(pos)).next; pos = __v; __v }; }
            if !((!((list_is_head(((pos) as *const list_head), ((dev_list) as *const list_head))) != 0))) { break '__kf_loop_1; }
            local_dev = { {
}
(((((((pos) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1152 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aw_device) };
            if (((*(local_dev)).channel) < (((num) as u32))) {
                (*(data_buf).wrapping_offset(((((0 as u32)).wrapping_add((((*(local_dev)).channel).wrapping_mul((((2 as i32)) as u32)))))) as isize)) = (*(local_dev)).re_min;
                (*(data_buf).wrapping_offset(((((((1 as i32)) as u32)).wrapping_add((((*(local_dev)).channel).wrapping_mul((((2 as i32)) as u32)))))) as isize)) = (*(local_dev)).re_max;
                { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old };
            } else {
                { {
}
_printk(((b"\x013[Awinic][%s]%s: channel num[%d] overflow buf num[%d]\n\0".as_ptr()) as *const u8), dev_name((((*(local_dev)).dev) as *const device)), ((b"aw_cali_svc_get_devs_re_range\0".as_ptr()) as *const u8), (*(local_dev)).channel, num) };
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    return cnt;
}

// source line 291
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw_cali_store_cali_re(mut aw_dev: *mut aw_device, mut re: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_store_cali_re_failed: {
        ret = (0 as i32);
        if ((((((((re) as u32)) >= ((*(aw_dev)).re_min))) && (((((re) as u32)) <= ((*(aw_dev)).re_max))))) || ((((((*(aw_dev)).cali_desc).cali_check_st) as i32)) != 0)) {
            ((*(aw_dev)).cali_desc).cali_re = re;
            ret = aw_cali_write_re_to_nvram(re, (((*(aw_dev)).channel) as i32));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[Awinic][%s]%s: write re to nvram failed!\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_store_cali_re\0".as_ptr()) as *const u8)) };
                break '__lbl_store_cali_re_failed;
            }
            (0 as i32);
        }
        if ((((((re) as u32)) < ((*(aw_dev)).re_min))) || (((((re) as u32)) > ((*(aw_dev)).re_max)))) {
            (0 as i32);
            break '__lbl_store_cali_re_failed;
        }
        if (((*(aw_dev)).cali_desc).cali_check_st) != 0 {
            ((*(aw_dev)).cali_desc).cali_result = (((1 as i32)) as i8);
        }
        return (0 as i32);
    } // label: store_cali_re_failed
    if (((*(aw_dev)).cali_desc).cali_check_st) != 0 {
        ((*(aw_dev)).cali_desc).cali_result = ((((-1i128) as i32)) as i8);
        aw_cali_svc_run_mute(aw_dev, ((*(aw_dev)).cali_desc).cali_result);
    }
    return ret;
    0 as i32
}

// source line 326
unsafe extern "C" fn aw_cali_svc_set_cali_status(mut aw_dev: *mut aw_device, mut status: i32) {
    if (status) != 0 {
        g_cali_status = (((1 as i32)) as u32);
    } else {
        g_cali_status = (0 as u32);
    }
    (0 as i32);
}

// source line 337
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_cali_svc_get_cali_status() -> i32 {
    return ((g_cali_status) as i32);
}

// source line 342
unsafe extern "C" fn aw_cali_svc_dev_get_re(mut aw_dev: *mut aw_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut re: [i32; 8] = { let mut __init: [i32; 8] = core::mem::zeroed();
__init[0] = (0 as i32);
__init };
    let mut sum: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            ret = aw882xx_dsp_read_r0(aw_dev, (((((((&raw mut (re))) as *mut i32)).wrapping_offset((i) as isize))) as *mut i32));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[Awinic][%s]%s: get re failed!\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_svc_dev_get_re\0".as_ptr()) as *const u8)) };
                if (((*(aw_dev)).cali_desc).cali_check_st) != 0 {
                    ((*(aw_dev)).cali_desc).cali_result = ((((-1i128) as i32)) as i8);
                    aw_cali_svc_run_mute(aw_dev, ((*(aw_dev)).cali_desc).cali_result);
                }
                return ret;
            }
            { let __old = sum; let __nv = __old.wrapping_add((*((((&raw mut (re))) as *mut i32)).wrapping_offset((i) as isize))); sum = __nv; __nv };
            usleep_range((((32000 as i32)) as u64), (((32010 as i32)) as u64));
        }
    }
    (*((((&raw mut (re))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = { let __a: i32 = sum; let __b: i32 = (8 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    ((*(aw_dev)).cali_desc).cali_re = (*((((&raw mut (re))) as *mut i32)).wrapping_offset(((0 as i32)) as isize));
    ret = aw_cali_store_cali_re(aw_dev, ((*(aw_dev)).cali_desc).cali_re);
    return ret;
}

// source line 371
unsafe extern "C" fn aw_cali_svc_dev_get_f0(mut aw_dev: *mut aw_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut f0: [i32; 5] = { let mut __init: [i32; 5] = core::mem::zeroed();
__init[0] = (0 as i32);
__init };
    let mut sum: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((5 as i32)))) { break '__kf_loop_1; }
            ret = aw882xx_dsp_read_f0(aw_dev, (((((((&raw mut (f0))) as *mut i32)).wrapping_offset((i) as isize))) as *mut i32));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[Awinic][%s]%s: get f0 failed!\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_svc_dev_get_f0\0".as_ptr()) as *const u8)) };
                return ret;
            }
            { let __old = sum; let __nv = __old.wrapping_add((*((((&raw mut (f0))) as *mut i32)).wrapping_offset((i) as isize))); sum = __nv; __nv };
            usleep_range((((70000 as i32)) as u64), (((70010 as i32)) as u64));
        }
    }
    (*((((&raw mut (f0))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = { let __a: i32 = sum; let __b: i32 = (5 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    ((*(aw_dev)).cali_desc).cali_f0 = (*((((&raw mut (f0))) as *mut i32)).wrapping_offset(((0 as i32)) as isize));
    return (0 as i32);
}

// source line 392
unsafe extern "C" fn aw_cali_svc_dev_get_f0_q(mut aw_dev: *mut aw_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut f0: [i32; 5] = { let mut __init: [i32; 5] = core::mem::zeroed();
__init[0] = (0 as i32);
__init };
    let mut q: [i32; 5] = { let mut __init: [i32; 5] = core::mem::zeroed();
__init[0] = (0 as i32);
__init };
    let mut sum_f0: i32 = (0 as i32);
    let mut sum_q: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((5 as i32)))) { break '__kf_loop_1; }
            ret = aw882xx_dsp_read_f0_q(aw_dev, (((((((&raw mut (f0))) as *mut i32)).wrapping_offset((i) as isize))) as *mut i32), (((((((&raw mut (q))) as *mut i32)).wrapping_offset((i) as isize))) as *mut i32));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[Awinic][%s]%s: get f0 failed!\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_svc_dev_get_f0_q\0".as_ptr()) as *const u8)) };
                return ret;
            }
            { let __old = sum_f0; let __nv = __old.wrapping_add((*((((&raw mut (f0))) as *mut i32)).wrapping_offset((i) as isize))); sum_f0 = __nv; __nv };
            { let __old = sum_q; let __nv = __old.wrapping_add((*((((&raw mut (q))) as *mut i32)).wrapping_offset((i) as isize))); sum_q = __nv; __nv };
            usleep_range((((70000 as i32)) as u64), (((70010 as i32)) as u64));
        }
    }
    (*((((&raw mut (f0))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = { let __a: i32 = sum_f0; let __b: i32 = (5 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    (*((((&raw mut (q))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = { let __a: i32 = sum_q; let __b: i32 = (5 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    ((*(aw_dev)).cali_desc).cali_f0 = (*((((&raw mut (f0))) as *mut i32)).wrapping_offset(((0 as i32)) as isize));
    ((*(aw_dev)).cali_desc).cali_q = (*((((&raw mut (q))) as *mut i32)).wrapping_offset(((0 as i32)) as isize));
    (0 as i32);
    return (0 as i32);
}

// source line 418
unsafe extern "C" fn aw_cali_svc_dev_cali_mode_en(mut aw_dev: *mut aw_device, mut r#type: i32, mut is_enable: bool, mut flag: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    if is_enable {
        aw882xx_dev_iv_forbidden_output(aw_dev, ((0 as i32)) != 0);
        aw_cali_svc_set_cali_status(aw_dev, (1 as i32));
        if ((r#type) == ((0 as i32))) {
            if (((flag) & ((((1 as i32)) as u32)))) != 0 {
                ret = aw882xx_dsp_hmute_en(aw_dev, ((1 as i32)) != 0);
                if ((ret) < ((0 as i32))) {
                    return ret;
                }
            }
            ret = aw882xx_dsp_cali_en(aw_dev, (1 as i32));
            if ((ret) < ((0 as i32))) {
                return ret;
            }
        } else {
            if (((flag) & ((((2 as i32)) as u32)))) != 0 {
                ret = aw882xx_dsp_noise_en(aw_dev, ((1 as i32)) != 0);
                if ((ret) < ((0 as i32))) {
                    return ret;
                }
            }
            ret = aw882xx_dsp_cali_en(aw_dev, (2 as i32));
            if ((ret) < ((0 as i32))) {
                return ret;
            }
        }
    } else {
        aw882xx_dsp_cali_en(aw_dev, (0 as i32));
        if ((r#type) == ((0 as i32))) {
            if (((flag) & ((((1 as i32)) as u32)))) != 0 {
                aw882xx_dsp_hmute_en(aw_dev, ((0 as i32)) != 0);
            }
        } else {
            if (((flag) & ((((2 as i32)) as u32)))) != 0 {
                aw882xx_dsp_noise_en(aw_dev, ((0 as i32)) != 0);
            }
        }
        aw_cali_svc_set_cali_status(aw_dev, (0 as i32));
        aw882xx_dev_iv_forbidden_output(aw_dev, ((1 as i32)) != 0);
    }
    return (0 as i32);
}

// source line 471
unsafe extern "C" fn aw_cali_svc_dev_cali_re(mut aw_dev: *mut aw_device, mut flag: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_exit: {
        aw_cali_svc_run_mute(aw_dev, (((1 as i32)) as i8));
        ret = aw_cali_svc_dev_cali_mode_en(aw_dev, (0 as i32), ((1 as i32)) != 0, flag);
        if ((ret) < ((0 as i32))) {
            break '__lbl_exit;
        }
        msleep(g_cali_re_time);
        ret = aw_cali_svc_dev_get_re(aw_dev);
    } // label: exit
    aw_cali_svc_dev_cali_mode_en(aw_dev, (0 as i32), ((0 as i32)) != 0, flag);
    return ret;
    0 as i32
}

// source line 491
unsafe extern "C" fn aw_cali_svc_devs_get_cali_cali_data(mut dev_list: *mut list_head, mut data_type: u32) -> i32 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut pos: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut local_dev: *mut aw_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_device);
    {
        pos = (*(dev_list)).next;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut list_head = (*(pos)).next; pos = __v; __v }; }
            if !((!((list_is_head(((pos) as *const list_head), ((dev_list) as *const list_head))) != 0))) { break '__kf_loop_1; }
            local_dev = { {
}
(((((((pos) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1152 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aw_device) };
            if ((data_type) == ((0 as u32))) {
                ret = aw_cali_svc_dev_get_re(local_dev);
            } else {
                if ((data_type) == ((((1 as i32)) as u32))) {
                    ret = aw_cali_svc_dev_get_f0(local_dev);
                } else {
                    if ((data_type) == ((((2 as i32)) as u32))) {
                        ret = aw_cali_svc_dev_get_f0_q(local_dev);
                    } else {
                        { {
}
_printk(((b"\x013[Awinic][%s]%s: unsupport cali data type :%d\n\0".as_ptr()) as *const u8), dev_name((((*(local_dev)).dev) as *const device)), ((b"aw_cali_svc_devs_get_cali_cali_data\0".as_ptr()) as *const u8), data_type) };
                        return ((22 as i32)).wrapping_neg();
                    }
                }
            }
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013[Awinic][%s]%s: get cali data type[%d] failed\n\0".as_ptr()) as *const u8), dev_name((((*(local_dev)).dev) as *const device)), ((b"aw_cali_svc_devs_get_cali_cali_data\0".as_ptr()) as *const u8), data_type) };
                return ret;
            }
        }
    }
    return ret;
}

// source line 521
unsafe extern "C" fn aw_cali_svc_devs_cali_mode_enable(mut dev_list: *mut list_head, mut r#type: i32, mut flag: u32, mut is_enable: bool) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut pos: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut local_dev: *mut aw_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_device);
    {
        pos = (*(dev_list)).next;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut list_head = (*(pos)).next; pos = __v; __v }; }
            if !((!((list_is_head(((pos) as *const list_head), ((dev_list) as *const list_head))) != 0))) { break '__kf_loop_1; }
            local_dev = { {
}
(((((((pos) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1152 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aw_device) };
            if is_enable {
                aw_cali_svc_run_mute(local_dev, (((1 as i32)) as i8));
            }
            ret = aw_cali_svc_dev_cali_mode_en(local_dev, r#type, is_enable, flag);
            if ((ret) < ((0 as i32))) {
                return ret;
            }
            if (((!(is_enable))) && (((r#type) == ((1 as i32))))) {
                aw_cali_svc_run_mute(local_dev, ((*(local_dev)).cali_desc).cali_result);
            }
        }
    }
    return ret;
}

// source line 545
unsafe extern "C" fn aw_cali_svc_devs_cali_re(mut aw_dev: *mut aw_device, mut flag: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut dev_list: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    '__lbl_exit: {
        dev_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
        (0 as i32);
        ret = aw882xx_dev_get_list_head((((&raw mut (dev_list))) as *mut *mut list_head));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[Awinic][%s]%s:  get dev list failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_svc_devs_cali_re\0".as_ptr()) as *const u8)) };
            return ret;
        }
        ret = aw_cali_svc_devs_cali_mode_enable(dev_list, (0 as i32), flag, ((1 as i32)) != 0);
        if ((ret) < ((0 as i32))) {
            break '__lbl_exit;
        }
        msleep(g_cali_re_time);
        ret = aw_cali_svc_devs_get_cali_cali_data(dev_list, (0 as u32));
    } // label: exit
    aw_cali_svc_devs_cali_mode_enable(dev_list, (0 as i32), flag, ((0 as i32)) != 0);
    return ret;
    0 as i32
}

// source line 571
unsafe extern "C" fn aw_cali_svc_cali_re(mut aw_dev: *mut aw_device, mut is_single: bool, mut flag: u32) -> i32 {
    if is_single {
        return aw_cali_svc_dev_cali_re(aw_dev, flag);
    } else {
        return aw_cali_svc_devs_cali_re(aw_dev, flag);
    }
    return (0 as i32);
}

// source line 581
unsafe extern "C" fn aw_cali_svc_dev_cali_f0(mut aw_dev: *mut aw_device, mut flag: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_exit: {
        aw_cali_svc_run_mute(aw_dev, (((1 as i32)) as i8));
        ret = aw_cali_svc_dev_cali_mode_en(aw_dev, (1 as i32), ((1 as i32)) != 0, flag);
        if ((ret) < ((0 as i32))) {
            break '__lbl_exit;
        }
        msleep((((5000 as i32)) as u32));
        ret = aw_cali_svc_dev_get_f0(aw_dev);
    } // label: exit
    aw_cali_svc_dev_cali_mode_en(aw_dev, (1 as i32), ((0 as i32)) != 0, flag);
    aw_cali_svc_run_mute(aw_dev, ((*(aw_dev)).cali_desc).cali_result);
    return ret;
    0 as i32
}

// source line 602
unsafe extern "C" fn aw_cali_svc_devs_cali_f0(mut aw_dev: *mut aw_device, mut flag: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut dev_list: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    '__lbl_exit: {
        dev_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
        ret = aw882xx_dev_get_list_head((((&raw mut (dev_list))) as *mut *mut list_head));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[Awinic][%s]%s:  get dev list failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_svc_devs_cali_f0\0".as_ptr()) as *const u8)) };
            return ret;
        }
        ret = aw_cali_svc_devs_cali_mode_enable(dev_list, (1 as i32), flag, ((1 as i32)) != 0);
        if ((ret) < ((0 as i32))) {
            break '__lbl_exit;
        }
        msleep((((5000 as i32)) as u32));
        ret = aw_cali_svc_devs_get_cali_cali_data(dev_list, (((1 as i32)) as u32));
    } // label: exit
    aw_cali_svc_devs_cali_mode_enable(dev_list, (1 as i32), flag, ((0 as i32)) != 0);
    return ret;
    0 as i32
}

// source line 627
unsafe extern "C" fn aw_cali_svc_cali_f0(mut aw_dev: *mut aw_device, mut is_single: bool, mut flag: u32) -> i32 {
    if is_single {
        return aw_cali_svc_dev_cali_f0(aw_dev, flag);
    } else {
        return aw_cali_svc_devs_cali_f0(aw_dev, flag);
    }
    return (0 as i32);
}

// source line 637
unsafe extern "C" fn aw_cali_svc_dev_cali_f0_q(mut aw_dev: *mut aw_device, mut flag: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_exit: {
        aw_cali_svc_run_mute(aw_dev, (((1 as i32)) as i8));
        ret = aw_cali_svc_dev_cali_mode_en(aw_dev, (1 as i32), ((1 as i32)) != 0, flag);
        if ((ret) < ((0 as i32))) {
            break '__lbl_exit;
        }
        msleep((((5000 as i32)) as u32));
        ret = aw_cali_svc_dev_get_f0_q(aw_dev);
    } // label: exit
    aw_cali_svc_dev_cali_mode_en(aw_dev, (1 as i32), ((0 as i32)) != 0, flag);
    aw_cali_svc_run_mute(aw_dev, ((*(aw_dev)).cali_desc).cali_result);
    return ret;
    0 as i32
}

// source line 659
unsafe extern "C" fn aw_cali_svc_devs_cali_f0_q(mut aw_dev: *mut aw_device, mut flag: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut dev_list: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    '__lbl_exit: {
        dev_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
        ret = aw882xx_dev_get_list_head((((&raw mut (dev_list))) as *mut *mut list_head));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: get dev list failed \n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_svc_devs_cali_f0_q\0".as_ptr()) as *const u8)) };
            return ret;
        }
        ret = aw_cali_svc_devs_cali_mode_enable(dev_list, (1 as i32), flag, ((1 as i32)) != 0);
        if ((ret) < ((0 as i32))) {
            break '__lbl_exit;
        }
        msleep((((5000 as i32)) as u32));
        ret = aw_cali_svc_devs_get_cali_cali_data(dev_list, (((2 as i32)) as u32));
    } // label: exit
    aw_cali_svc_devs_cali_mode_enable(dev_list, (1 as i32), flag, ((0 as i32)) != 0);
    return ret;
    0 as i32
}

// source line 686
unsafe extern "C" fn aw_cali_svc_cali_f0_q(mut aw_dev: *mut aw_device, mut is_single: bool, mut flag: u32) -> i32 {
    if is_single {
        return aw_cali_svc_dev_cali_f0_q(aw_dev, flag);
    } else {
        return aw_cali_svc_devs_cali_f0_q(aw_dev, flag);
    }
    return (0 as i32);
}

// source line 697
unsafe extern "C" fn aw_cali_svc_cali_re_f0(mut aw_dev: *mut aw_device, mut is_single: bool, mut flag: u32) -> i32 {
    let mut ret: i32 = aw_cali_svc_cali_re(aw_dev, is_single, flag);
    if (ret) != 0 {
        return ret;
    }
    ret = aw_cali_svc_cali_f0(aw_dev, is_single, flag);
    if (ret) != 0 {
        return ret;
    }
    return (0 as i32);
}

// source line 713
unsafe extern "C" fn aw_cali_svc_cali_re_f0_q(mut aw_dev: *mut aw_device, mut is_single: bool, mut flag: u32) -> i32 {
    let mut ret: i32 = aw_cali_svc_cali_re(aw_dev, is_single, flag);
    if (ret) != 0 {
        return ret;
    }
    ret = aw_cali_svc_cali_f0_q(aw_dev, is_single, flag);
    if (ret) != 0 {
        return ret;
    }
    return (0 as i32);
}

// source line 729
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw_cali_svc_cali_cmd(mut aw_dev: *mut aw_device, mut cali_cmd: i32, mut is_single: bool, mut flag: u32) -> i32 {
    match ((cali_cmd) as i128) {
        0 => '__kf_sw_1: {
            return aw_cali_svc_cali_re(aw_dev, is_single, flag);
        },
        1 => '__kf_sw_1: {
            return aw_cali_svc_cali_f0(aw_dev, is_single, flag);
        },
        3 => '__kf_sw_1: {
            return aw_cali_svc_cali_f0_q(aw_dev, is_single, flag);
        },
        2 => '__kf_sw_1: {
            return aw_cali_svc_cali_re_f0(aw_dev, is_single, flag);
        },
        4 => '__kf_sw_1: {
            return aw_cali_svc_cali_re_f0_q(aw_dev, is_single, flag);
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: unsupported cmd %d\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_svc_cali_cmd\0".as_ptr()) as *const u8), cali_cmd) };
            return ((22 as i32)).wrapping_neg();
        },
    }
    return (0 as i32);
}

// source line 750
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw_cali_svc_get_devs_cali_re(mut aw_dev: *mut aw_device, mut re_buf: *mut i32, mut num: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut cnt: i32 = (0 as i32);
    let mut dev_list: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut pos: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut local_dev: *mut aw_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_device);
    ret = aw882xx_dev_get_list_head((((&raw mut (dev_list))) as *mut *mut list_head));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: get dev list failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_svc_get_devs_cali_re\0".as_ptr()) as *const u8)) };
        return ret;
    }
    {
        pos = (*(dev_list)).next;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut list_head = (*(pos)).next; pos = __v; __v }; }
            if !((!((list_is_head(((pos) as *const list_head), ((dev_list) as *const list_head))) != 0))) { break '__kf_loop_1; }
            local_dev = { {
}
(((((((pos) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1152 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aw_device) };
            if (((*(local_dev)).channel) < (((num) as u32))) {
                (*(re_buf).wrapping_offset(((*(local_dev)).channel) as isize)) = ((*(local_dev)).cali_desc).cali_re;
                { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old };
            } else {
                { {
}
_printk(((b"\x013[Awinic][%s]%s: channel num[%d] overflow buf num[%d]\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_svc_get_devs_cali_re\0".as_ptr()) as *const u8), (*(local_dev)).channel, num) };
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    return cnt;
}

// source line 782
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw_cali_svc_get_devs_r0(mut aw_dev: *mut aw_device, mut re_buf: *mut i32, mut num: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut cnt: i32 = (0 as i32);
    let mut dev_list: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut pos: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut local_dev: *mut aw_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_device);
    ret = aw882xx_dev_get_list_head((((&raw mut (dev_list))) as *mut *mut list_head));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: get dev list failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_svc_get_devs_r0\0".as_ptr()) as *const u8)) };
        return ret;
    }
    {
        pos = (*(dev_list)).next;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut list_head = (*(pos)).next; pos = __v; __v }; }
            if !((!((list_is_head(((pos) as *const list_head), ((dev_list) as *const list_head))) != 0))) { break '__kf_loop_1; }
            local_dev = { {
}
(((((((pos) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1152 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aw_device) };
            if (((*(local_dev)).channel) < (((num) as u32))) {
                ret = aw882xx_dsp_read_r0(local_dev, ((((re_buf).wrapping_offset(((*(local_dev)).channel) as isize))) as *mut i32));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013[Awinic][%s]%s: get re failed!\n\0".as_ptr()) as *const u8), dev_name((((*(local_dev)).dev) as *const device)), ((b"aw_cali_svc_get_devs_r0\0".as_ptr()) as *const u8)) };
                    return ret;
                }
                { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old };
            } else {
                { {
}
_printk(((b"\x013[Awinic][%s]%s: channel num[%d] overflow buf num[%d] \n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_svc_get_devs_r0\0".as_ptr()) as *const u8), (*(local_dev)).channel, num) };
            }
        }
    }
    return cnt;
}

// source line 815
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw_cali_svc_get_devs_te(mut aw_dev: *mut aw_device, mut te_buf: *mut i32, mut num: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut cnt: i32 = (0 as i32);
    let mut dev_list: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut pos: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut local_dev: *mut aw_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_device);
    ret = aw882xx_dev_get_list_head((((&raw mut (dev_list))) as *mut *mut list_head));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: get dev list failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_svc_get_devs_te\0".as_ptr()) as *const u8)) };
        return ret;
    }
    {
        pos = (*(dev_list)).next;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut list_head = (*(pos)).next; pos = __v; __v }; }
            if !((!((list_is_head(((pos) as *const list_head), ((dev_list) as *const list_head))) != 0))) { break '__kf_loop_1; }
            local_dev = { {
}
(((((((pos) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1152 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aw_device) };
            if (((*(local_dev)).channel) < (((num) as u32))) {
                ret = aw882xx_dsp_read_te(local_dev, ((((te_buf).wrapping_offset(((*(local_dev)).channel) as isize))) as *mut i32));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013[Awinic][%s]%s: get re failed!\n\0".as_ptr()) as *const u8), dev_name((((*(local_dev)).dev) as *const device)), ((b"aw_cali_svc_get_devs_te\0".as_ptr()) as *const u8)) };
                    return ret;
                }
                { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old };
            } else {
                { {
}
_printk(((b"\x013[Awinic][%s]%s: channel num[%d] overflow buf num[%d]\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_svc_get_devs_te\0".as_ptr()) as *const u8), (*(local_dev)).channel, num) };
            }
        }
    }
    return cnt;
}

// source line 849
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw_cali_svc_get_devs_st(mut aw_dev: *mut aw_device, mut st_buf: *mut i32, mut num: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut cnt: i32 = (0 as i32);
    let mut dev_list: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut pos: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut local_dev: *mut aw_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_device);
    ret = aw882xx_dev_get_list_head((((&raw mut (dev_list))) as *mut *mut list_head));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: get dev list failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_svc_get_devs_st\0".as_ptr()) as *const u8)) };
        return ret;
    }
    {
        pos = (*(dev_list)).next;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut list_head = (*(pos)).next; pos = __v; __v }; }
            if !((!((list_is_head(((pos) as *const list_head), ((dev_list) as *const list_head))) != 0))) { break '__kf_loop_1; }
            local_dev = { {
}
(((((((pos) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1152 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aw_device) };
            if (((*(local_dev)).channel) < (((num) as u32))) {
                ret = aw882xx_dsp_read_st(local_dev, ((((st_buf).wrapping_offset(((((*(local_dev)).channel) << (((1 as i32)) as u32))) as isize))) as *mut i32), ((((st_buf).wrapping_offset(((((((*(local_dev)).channel) << (((1 as i32)) as u32))).wrapping_add((((1 as i32)) as u32)))) as isize))) as *mut i32));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013[Awinic][%s]%s: get re failed!\n\0".as_ptr()) as *const u8), dev_name((((*(local_dev)).dev) as *const device)), ((b"aw_cali_svc_get_devs_st\0".as_ptr()) as *const u8)) };
                    return ret;
                }
                { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old };
            } else {
                { {
}
_printk(((b"\x013[Awinic][%s]%s: channel num[%d] overflow buf num[%d]\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_svc_get_devs_st\0".as_ptr()) as *const u8), (*(local_dev)).channel, num) };
            }
        }
    }
    return cnt;
}

// source line 883
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw_cali_svc_get_devs_cali_f0(mut aw_dev: *mut aw_device, mut f0_buf: *mut i32, mut num: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut cnt: i32 = (0 as i32);
    let mut dev_list: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut pos: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut local_dev: *mut aw_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_device);
    ret = aw882xx_dev_get_list_head((((&raw mut (dev_list))) as *mut *mut list_head));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: get dev list failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_svc_get_devs_cali_f0\0".as_ptr()) as *const u8)) };
        return ret;
    }
    {
        pos = (*(dev_list)).next;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut list_head = (*(pos)).next; pos = __v; __v }; }
            if !((!((list_is_head(((pos) as *const list_head), ((dev_list) as *const list_head))) != 0))) { break '__kf_loop_1; }
            local_dev = { {
}
(((((((pos) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1152 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aw_device) };
            if (((*(local_dev)).channel) < (((num) as u32))) {
                (*(f0_buf).wrapping_offset(((*(local_dev)).channel) as isize)) = ((*(local_dev)).cali_desc).cali_f0;
                { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old };
            } else {
                { {
}
_printk(((b"\x013[Awinic][%s]%s: channel num[%d] overflow buf num[%d]\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_svc_get_devs_cali_f0\0".as_ptr()) as *const u8), (*(local_dev)).channel, num) };
            }
        }
    }
    return cnt;
}

// source line 914
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw_cali_svc_get_devs_f0(mut aw_dev: *mut aw_device, mut f0_buf: *mut i32, mut num: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut cnt: i32 = (0 as i32);
    let mut dev_list: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut pos: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut local_dev: *mut aw_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_device);
    ret = aw882xx_dev_get_list_head((((&raw mut (dev_list))) as *mut *mut list_head));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: get dev list failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_svc_get_devs_f0\0".as_ptr()) as *const u8)) };
        return ret;
    }
    {
        pos = (*(dev_list)).next;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut list_head = (*(pos)).next; pos = __v; __v }; }
            if !((!((list_is_head(((pos) as *const list_head), ((dev_list) as *const list_head))) != 0))) { break '__kf_loop_1; }
            local_dev = { {
}
(((((((pos) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1152 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aw_device) };
            if (((*(local_dev)).channel) < (((num) as u32))) {
                ret = aw882xx_dsp_read_f0(local_dev, ((((f0_buf).wrapping_offset(((*(local_dev)).channel) as isize))) as *mut i32));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013[Awinic][%s]%s: get re failed!\n\0".as_ptr()) as *const u8), dev_name((((*(local_dev)).dev) as *const device)), ((b"aw_cali_svc_get_devs_f0\0".as_ptr()) as *const u8)) };
                    return ret;
                }
                { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old };
            } else {
                { {
}
_printk(((b"\x013[Awinic][%s]%s: channel num[%d] overflow buf num[%d]\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_svc_get_devs_f0\0".as_ptr()) as *const u8), (*(local_dev)).channel, num) };
            }
        }
    }
    return cnt;
}

// source line 947
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw_cali_svc_get_devs_cali_f0_q(mut aw_dev: *mut aw_device, mut f0_buf: *mut i32, mut q_buf: *mut i32, mut num: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut cnt: i32 = (0 as i32);
    let mut dev_list: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut pos: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut local_dev: *mut aw_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_device);
    ret = aw882xx_dev_get_list_head((((&raw mut (dev_list))) as *mut *mut list_head));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: get dev list failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_svc_get_devs_cali_f0_q\0".as_ptr()) as *const u8)) };
        return ret;
    }
    {
        pos = (*(dev_list)).next;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut list_head = (*(pos)).next; pos = __v; __v }; }
            if !((!((list_is_head(((pos) as *const list_head), ((dev_list) as *const list_head))) != 0))) { break '__kf_loop_1; }
            local_dev = { {
}
(((((((pos) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1152 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aw_device) };
            if (((*(local_dev)).channel) < (((num) as u32))) {
                (*(f0_buf).wrapping_offset(((*(local_dev)).channel) as isize)) = ((*(local_dev)).cali_desc).cali_f0;
                (*(q_buf).wrapping_offset(((*(local_dev)).channel) as isize)) = ((*(local_dev)).cali_desc).cali_q;
                { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old };
            } else {
                { {
}
_printk(((b"\x013[Awinic][%s]%s: channel num[%d] overflow buf num[%d]\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_svc_get_devs_cali_f0_q\0".as_ptr()) as *const u8), (*(local_dev)).channel, num) };
            }
        }
    }
    return cnt;
}

// source line 978
unsafe extern "C" fn aw_cali_svc_set_devs_re_str(mut aw_dev: *mut aw_device, mut re_str: *const u8) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut cnt: i32 = (0 as i32);
    let mut dev_list: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut pos: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut local_dev: *mut aw_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_device);
    let mut re_data: [i32; 8] = { let mut __init: [i32; 8] = core::mem::zeroed();
__init[0] = (0 as i32);
__init };
    ret = aw882xx_dev_get_list_head((((&raw mut (dev_list))) as *mut *mut list_head));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: get dev list failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_svc_set_devs_re_str\0".as_ptr()) as *const u8)) };
        return ret;
    }
    ret = sscanf(re_str, ((b"pri_l:%d pri_r:%d sec_l:%d sec_r:%d tert_l:%d tert_r:%d quat_l:%d quat_r:%d\0".as_ptr()) as *const u8), (((((((&raw mut (re_data))) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) as *mut i32), (((((((&raw mut (re_data))) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) as *mut i32), (((((((&raw mut (re_data))) as *mut i32)).wrapping_offset(((2 as i32)) as isize))) as *mut i32), (((((((&raw mut (re_data))) as *mut i32)).wrapping_offset(((3 as i32)) as isize))) as *mut i32), (((((((&raw mut (re_data))) as *mut i32)).wrapping_offset(((4 as i32)) as isize))) as *mut i32), (((((((&raw mut (re_data))) as *mut i32)).wrapping_offset(((5 as i32)) as isize))) as *mut i32), (((((((&raw mut (re_data))) as *mut i32)).wrapping_offset(((6 as i32)) as isize))) as *mut i32), (((((((&raw mut (re_data))) as *mut i32)).wrapping_offset(((7 as i32)) as isize))) as *mut i32));
    if ((ret) <= ((0 as i32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: unsupport str[%s]\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_svc_set_devs_re_str\0".as_ptr()) as *const u8), re_str) };
        return ret;
    }
    (0 as i32);
    {
        pos = (*(dev_list)).next;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut list_head = (*(pos)).next; pos = __v; __v }; }
            if !((!((list_is_head(((pos) as *const list_head), ((dev_list) as *const list_head))) != 0))) { break '__kf_loop_1; }
            local_dev = { {
}
(((((((pos) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1152 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aw_device) };
            if (((*(local_dev)).channel) < ((((8 as i32)) as u32))) {
                ret = aw_cali_store_cali_re(local_dev, (*((((&raw mut (re_data))) as *mut i32)).wrapping_offset(((*(local_dev)).channel) as isize)));
                if ((ret) < ((0 as i32))) {
                    return ret;
                }
                { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old };
            }
        }
    }
    return cnt;
}

// source line 1027
unsafe extern "C" fn aw_cali_svc_get_cmd_form_str(mut aw_dev: *mut aw_device, mut buf: *const u8) -> i32 {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((17 as i32)))) { break '__kf_loop_1; }
            if (!((strncmp((*((((&raw mut (cali_str))) as *mut *const u8)).wrapping_offset((i) as isize)), buf, strlen((*((((&raw mut (cali_str))) as *mut *const u8)).wrapping_offset((i) as isize))))) != 0)) {
                break '__kf_loop_1;
            }
        }
    }
    if ((i) == ((17 as i32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: supported cmd [%s]!\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_svc_get_cmd_form_str\0".as_ptr()) as *const u8), buf) };
        return ((22 as i32)).wrapping_neg();
    }
    (0 as i32);
    return i;
}

// source line 1049
unsafe extern "C" fn cali_time_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut time: u32 = 0 as u32;
    let mut aw882xx: *mut aw882xx = ((dev_get_drvdata(((dev) as *const device))) as *mut aw882xx);
    let mut aw_dev: *mut aw_device = (*(aw882xx)).aw_pa;
    ret = kstrtoint(buf, (0 as u32), (((((&raw mut (time))) as *mut u32)) as *mut i32));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: read buf %s failed\n\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"cali_time_store\0".as_ptr()) as *const u8), buf) };
        return ((ret) as i64);
    }
    if ((time) < ((((400 as i32)) as u32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: time:%d is too short, no set\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"cali_time_store\0".as_ptr()) as *const u8), time) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    g_cali_re_time = time;
    (0 as i32);
    return ((count) as i64);
}

// source line 1075
unsafe extern "C" fn cali_time_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut len: i64 = (0 as i64);
    { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b"time: %d\n\0".as_ptr()) as *const u8), g_cali_re_time)) as i64)); len = __nv; __nv };
    return len;
}

// source line 1086
unsafe extern "C" fn cali_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut aw882xx: *mut aw882xx = ((dev_get_drvdata(((dev) as *const device))) as *mut aw882xx);
    let mut aw_dev: *mut aw_device = (*(aw882xx)).aw_pa;
    ret = aw_cali_svc_get_cmd_form_str(aw_dev, buf);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: supported cmd [%s]!\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"cali_store\0".as_ptr()) as *const u8), buf) };
        return ((((1 as i32)).wrapping_neg()) as i64);
    }
    match ((ret) as i128) {
        1 => '__kf_sw_1: {
            aw_cali_svc_cali_cmd(aw_dev, (2 as i32), is_single_cali, (((3 as i32)) as u32));
            return ((count) as i64);
        },
        2 => '__kf_sw_1: {
            aw_cali_svc_cali_cmd(aw_dev, (0 as i32), is_single_cali, (((1 as i32)) as u32));
            return ((count) as i64);
        },
        3 => '__kf_sw_1: {
            aw_cali_svc_cali_cmd(aw_dev, (1 as i32), is_single_cali, (((2 as i32)) as u32));
            return ((count) as i64);
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: supported cmd [%s]!\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"cali_store\0".as_ptr()) as *const u8), buf) };
            return ((((1 as i32)).wrapping_neg()) as i64);
        },
    }
    0 as i64
}

// source line 1118
unsafe extern "C" fn cali_re_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut aw882xx: *mut aw882xx = ((dev_get_drvdata(((dev) as *const device))) as *mut aw882xx);
    let mut aw_dev: *mut aw_device = (*(aw882xx)).aw_pa;
    let mut data: i32 = (0 as i32);
    if is_single_cali {
        ret = kstrtoint(buf, (0 as u32), (((&raw mut (data))) as *mut i32));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[Awinic][%s]%s:  read buf %s failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw882xx)).dev) as *const device)), ((b"cali_re_store\0".as_ptr()) as *const u8), buf) };
            return ((ret) as i64);
        }
        ret = aw_cali_store_cali_re(aw_dev, data);
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: set re %d failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"cali_re_store\0".as_ptr()) as *const u8), data) };
            return ((((1 as i32)).wrapping_neg()) as i64);
        }
    } else {
        ret = aw_cali_svc_set_devs_re_str(aw_dev, buf);
        if ((ret) <= ((0 as i32))) {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: set re str %s failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"cali_re_store\0".as_ptr()) as *const u8), buf) };
            return ((((1 as i32)).wrapping_neg()) as i64);
        }
    }
    return ((count) as i64);
}

// source line 1148
unsafe extern "C" fn cali_re_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut aw882xx: *mut aw882xx = ((dev_get_drvdata(((dev) as *const device))) as *mut aw882xx);
    let mut aw_dev: *mut aw_device = (*(aw882xx)).aw_pa;
    let mut len: i64 = (0 as i64);
    let mut cali_re: [i32; 8] = { let mut __init: [i32; 8] = core::mem::zeroed();
__init[0] = (0 as i32);
__init };
    ret = aw_cali_svc_cali_cmd(aw_dev, (0 as i32), is_single_cali, (((1 as i32)) as u32));
    if ((ret) < ((0 as i32))) {
        { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b"cali Re cmd failed\n\0".as_ptr()) as *const u8))) as i64)); len = __nv; __nv };
        return len;
    }
    if is_single_cali {
        { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b"%d\n\0".as_ptr()) as *const u8), ((*(aw_dev)).cali_desc).cali_re)) as i64)); len = __nv; __nv };
    } else {
        ret = aw_cali_svc_get_devs_cali_re(aw_dev, (((&raw mut (cali_re))) as *mut i32), (8 as i32));
        if ((ret) <= ((0 as i32))) {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: get re failed \n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"cali_re_show\0".as_ptr()) as *const u8)) };
            { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b"get re failed\n\0".as_ptr()) as *const u8))) as i64)); len = __nv; __nv };
        } else {
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (ret))) { break '__kf_loop_1; }
                    { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b"%s:%d mOhms \0".as_ptr()) as *const u8), (*((((&raw mut (ch_name))) as *mut *mut u8)).wrapping_offset((i) as isize)), (*((((&raw mut (cali_re))) as *mut i32)).wrapping_offset((i) as isize)))) as i64)); len = __nv; __nv };
                }
            }
            { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b"\n\0".as_ptr()) as *const u8))) as i64)); len = __nv; __nv };
        }
    }
    return len;
}

// source line 1187
unsafe extern "C" fn cali_f0_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut aw882xx: *mut aw882xx = ((dev_get_drvdata(((dev) as *const device))) as *mut aw882xx);
    let mut aw_dev: *mut aw_device = (*(aw882xx)).aw_pa;
    aw_cali_svc_cali_cmd(aw_dev, (1 as i32), is_single_cali, (((2 as i32)) as u32));
    return ((count) as i64);
}

// source line 1198
unsafe extern "C" fn cali_f0_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut aw882xx: *mut aw882xx = ((dev_get_drvdata(((dev) as *const device))) as *mut aw882xx);
    let mut aw_dev: *mut aw_device = (*(aw882xx)).aw_pa;
    let mut len: i64 = (0 as i64);
    let mut cali_f0: [i32; 8] = { let mut __init: [i32; 8] = core::mem::zeroed();
__init[0] = (0 as i32);
__init };
    ret = aw_cali_svc_cali_cmd(aw_dev, (1 as i32), is_single_cali, (((2 as i32)) as u32));
    if ((ret) < ((0 as i32))) {
        { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b"cali f0 cmd failed\n\0".as_ptr()) as *const u8))) as i64)); len = __nv; __nv };
        return len;
    }
    if is_single_cali {
        { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b"%d\n\0".as_ptr()) as *const u8), ((*(aw_dev)).cali_desc).cali_f0)) as i64)); len = __nv; __nv };
    } else {
        ret = aw_cali_svc_get_devs_cali_f0(aw_dev, (((&raw mut (cali_f0))) as *mut i32), (8 as i32));
        if ((ret) <= ((0 as i32))) {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: get f0 failed \n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"cali_f0_show\0".as_ptr()) as *const u8)) };
            { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b"get f0 failed\n\0".as_ptr()) as *const u8))) as i64)); len = __nv; __nv };
        } else {
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (ret))) { break '__kf_loop_1; }
                    { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b"%s:%d \0".as_ptr()) as *const u8), (*((((&raw mut (ch_name))) as *mut *mut u8)).wrapping_offset((i) as isize)), (*((((&raw mut (cali_f0))) as *mut i32)).wrapping_offset((i) as isize)))) as i64)); len = __nv; __nv };
                }
            }
            { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b"\n\0".as_ptr()) as *const u8))) as i64)); len = __nv; __nv };
        }
    }
    return len;
}

// source line 1237
unsafe extern "C" fn re_show_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut aw882xx: *mut aw882xx = ((dev_get_drvdata(((dev) as *const device))) as *mut aw882xx);
    let mut aw_dev: *mut aw_device = (*(aw882xx)).aw_pa;
    let mut len: i64 = (0 as i64);
    let mut cali_re: [i32; 8] = { let mut __init: [i32; 8] = core::mem::zeroed();
__init[0] = (0 as i32);
__init };
    if is_single_cali {
        { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b"%d\n\0".as_ptr()) as *const u8), ((*(aw_dev)).cali_desc).cali_re)) as i64)); len = __nv; __nv };
    } else {
        ret = aw_cali_svc_get_devs_cali_re(aw_dev, (((&raw mut (cali_re))) as *mut i32), (8 as i32));
        if ((ret) <= ((0 as i32))) {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: get re failed \n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"re_show_show\0".as_ptr()) as *const u8)) };
        } else {
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (ret))) { break '__kf_loop_1; }
                    { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b"%s:%d mOhms \0".as_ptr()) as *const u8), (*((((&raw mut (ch_name))) as *mut *mut u8)).wrapping_offset((i) as isize)), (*((((&raw mut (cali_re))) as *mut i32)).wrapping_offset((i) as isize)))) as i64)); len = __nv; __nv };
                }
            }
        }
        { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b"\n\0".as_ptr()) as *const u8))) as i64)); len = __nv; __nv };
    }
    return len;
}

// source line 1266
unsafe extern "C" fn f0_show_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut aw882xx: *mut aw882xx = ((dev_get_drvdata(((dev) as *const device))) as *mut aw882xx);
    let mut aw_dev: *mut aw_device = (*(aw882xx)).aw_pa;
    let mut len: i64 = (0 as i64);
    let mut cali_f0: [i32; 8] = { let mut __init: [i32; 8] = core::mem::zeroed();
__init[0] = (0 as i32);
__init };
    if is_single_cali {
        { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b"%d\n\0".as_ptr()) as *const u8), ((*(aw_dev)).cali_desc).cali_f0)) as i64)); len = __nv; __nv };
    } else {
        ret = aw_cali_svc_get_devs_cali_f0(aw_dev, (((&raw mut (cali_f0))) as *mut i32), (8 as i32));
        if ((ret) <= ((0 as i32))) {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: get f0 failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"f0_show_show\0".as_ptr()) as *const u8)) };
        } else {
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (ret))) { break '__kf_loop_1; }
                    { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b"%s:%d\0".as_ptr()) as *const u8), (*((((&raw mut (ch_name))) as *mut *mut u8)).wrapping_offset((i) as isize)), (*((((&raw mut (cali_f0))) as *mut i32)).wrapping_offset((i) as isize)))) as i64)); len = __nv; __nv };
                }
            }
            { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b"\n\0".as_ptr()) as *const u8))) as i64)); len = __nv; __nv };
        }
    }
    return len;
}

// source line 1295
unsafe extern "C" fn re_range_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut len: i64 = (0 as i64);
    let mut aw882xx: *mut aw882xx = ((dev_get_drvdata(((dev) as *const device))) as *mut aw882xx);
    let mut aw_dev: *mut aw_device = (*(aw882xx)).aw_pa;
    let mut range_buf: [u32; 2] = { let mut __init: [u32; 2] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    aw_cali_svc_get_dev_re_range(aw_dev, (((&raw mut (range_buf))) as *mut u32));
    { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b"re_min value: [%d] mOhms\n\0".as_ptr()) as *const u8), (*((((&raw mut (range_buf))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) as i64)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b"re_max value: [%d] mOhms\n\0".as_ptr()) as *const u8), (*((((&raw mut (range_buf))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)))) as i64)); len = __nv; __nv };
    return len;
}

// source line 1337
unsafe extern "C" fn aw_cali_attr_init(mut aw_dev: *mut aw_device) {
    let mut ret: i32 = 0 as i32;
    (0 as i32);
    ret = sysfs_create_group((((&raw mut (*((*(aw_dev)).dev)).kobj)) as *mut kobject), (((((&raw mut (aw_cali_attr_group))) as *mut attribute_group)) as *const attribute_group));
    if ((ret) < ((0 as i32))) {
        (0 as i32);
    }
}

// source line 1349
unsafe extern "C" fn aw_cali_attr_deinit(mut aw_dev: *mut aw_device) {
    sysfs_remove_group((((&raw mut (*((*(aw_dev)).dev)).kobj)) as *mut kobject), (((((&raw mut (aw_cali_attr_group))) as *mut attribute_group)) as *const attribute_group));
    (0 as i32);
}

// source line 1359
unsafe extern "C" fn aw_cali_class_time_show(mut class: *const class, mut attr: *const class_attribute, mut buf: *mut u8) -> i64 {
    let mut len: i64 = (0 as i64);
    { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b"time: %d\n\0".as_ptr()) as *const u8), g_cali_re_time)) as i64)); len = __nv; __nv };
    return len;
}

// source line 1376
unsafe extern "C" fn aw_cali_class_time_store(mut class: *const class, mut attr: *const class_attribute, mut buf: *const u8, mut len: u64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut time: u32 = 0 as u32;
    ret = kstrtoint(buf, (0 as u32), (((((&raw mut (time))) as *mut u32)) as *mut i32));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[Awinic]%s: read buf %s failed\n\0".as_ptr()) as *const u8), ((b"aw_cali_class_time_store\0".as_ptr()) as *const u8), buf) };
        return ((ret) as i64);
    }
    if ((time) < ((((400 as i32)) as u32))) {
        { {
}
_printk(((b"\x013[Awinic]%s: time:%d is too short, no set\n\0".as_ptr()) as *const u8), ((b"aw_cali_class_time_store\0".as_ptr()) as *const u8), time) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    g_cali_re_time = time;
    (0 as i32);
    return ((len) as i64);
}

// source line 1406
unsafe extern "C" fn aw_cali_class_cali_re_show(mut class: *const class, mut attr: *const class_attribute, mut buf: *mut u8) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut dev_list: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut local_dev: *mut aw_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_device);
    let mut len: i64 = (0 as i64);
    let mut cali_re: [i32; 8] = { let mut __init: [i32; 8] = core::mem::zeroed();
__init[0] = (0 as i32);
__init };
    ret = aw882xx_dev_get_list_head((((&raw mut (dev_list))) as *mut *mut list_head));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[Awinic]%s: get dev list failed\n\0".as_ptr()) as *const u8), ((b"aw_cali_class_cali_re_show\0".as_ptr()) as *const u8)) };
        return ((ret) as i64);
    }
    local_dev = { {
}
((((((((*(dev_list)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1152 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aw_device) };
    ret = aw_cali_svc_cali_cmd(local_dev, (0 as i32), ((0 as i32)) != 0, (((1 as i32)) as u32));
    if ((ret) < ((0 as i32))) {
        { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b"cali Re cmd failed\n\0".as_ptr()) as *const u8))) as i64)); len = __nv; __nv };
        return len;
    }
    ret = aw_cali_svc_get_devs_cali_re(local_dev, (((&raw mut (cali_re))) as *mut i32), (8 as i32));
    if ((ret) <= ((0 as i32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: get re failed\n\0".as_ptr()) as *const u8), dev_name((((*(local_dev)).dev) as *const device)), ((b"aw_cali_class_cali_re_show\0".as_ptr()) as *const u8)) };
        { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b"get re failed\n\0".as_ptr()) as *const u8))) as i64)); len = __nv; __nv };
    } else {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (ret))) { break '__kf_loop_1; }
                { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b"%s:%d mOhms \0".as_ptr()) as *const u8), (*((((&raw mut (ch_name))) as *mut *mut u8)).wrapping_offset((i) as isize)), (*((((&raw mut (cali_re))) as *mut i32)).wrapping_offset((i) as isize)))) as i64)); len = __nv; __nv };
            }
        }
        { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b"\n\0".as_ptr()) as *const u8))) as i64)); len = __nv; __nv };
    }
    return len;
}

// source line 1452
unsafe extern "C" fn aw_cali_class_cali_re_store(mut class: *const class, mut attr: *const class_attribute, mut buf: *const u8, mut len: u64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut dev_list: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut local_dev: *mut aw_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_device);
    ret = aw882xx_dev_get_list_head((((&raw mut (dev_list))) as *mut *mut list_head));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[Awinic]%s: get dev list failed\n\0".as_ptr()) as *const u8), ((b"aw_cali_class_cali_re_store\0".as_ptr()) as *const u8)) };
        return ((ret) as i64);
    }
    local_dev = { {
}
((((((((*(dev_list)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1152 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aw_device) };
    ret = aw_cali_svc_set_devs_re_str(local_dev, buf);
    if ((ret) <= ((0 as i32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: set re str %s failed\n\0".as_ptr()) as *const u8), dev_name((((*(local_dev)).dev) as *const device)), ((b"aw_cali_class_cali_re_store\0".as_ptr()) as *const u8), buf) };
        return ((((1 as i32)).wrapping_neg()) as i64);
    }
    return ((len) as i64);
}

// source line 1483
unsafe extern "C" fn aw_cali_class_cali_f0_show(mut class: *const class, mut attr: *const class_attribute, mut buf: *mut u8) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut dev_list: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut local_dev: *mut aw_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_device);
    let mut len: i64 = (0 as i64);
    let mut cali_f0: [i32; 8] = { let mut __init: [i32; 8] = core::mem::zeroed();
__init[0] = (0 as i32);
__init };
    ret = aw882xx_dev_get_list_head((((&raw mut (dev_list))) as *mut *mut list_head));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[Awinic]%s: get dev list failed\n\0".as_ptr()) as *const u8), ((b"aw_cali_class_cali_f0_show\0".as_ptr()) as *const u8)) };
        return ((ret) as i64);
    }
    local_dev = { {
}
((((((((*(dev_list)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1152 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aw_device) };
    ret = aw_cali_svc_cali_cmd(local_dev, (1 as i32), ((0 as i32)) != 0, (((2 as i32)) as u32));
    if ((ret) < ((0 as i32))) {
        { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b"cali f0 cmd failed\n\0".as_ptr()) as *const u8))) as i64)); len = __nv; __nv };
        return len;
    }
    ret = aw_cali_svc_get_devs_cali_f0(local_dev, (((&raw mut (cali_f0))) as *mut i32), (8 as i32));
    if ((ret) <= ((0 as i32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: get f0 failed \n\0".as_ptr()) as *const u8), dev_name((((*(local_dev)).dev) as *const device)), ((b"aw_cali_class_cali_f0_show\0".as_ptr()) as *const u8)) };
        { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b"get f0 failed\n\0".as_ptr()) as *const u8))) as i64)); len = __nv; __nv };
    } else {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (ret))) { break '__kf_loop_1; }
                { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b"%s:%d \0".as_ptr()) as *const u8), (*((((&raw mut (ch_name))) as *mut *mut u8)).wrapping_offset((i) as isize)), (*((((&raw mut (cali_f0))) as *mut i32)).wrapping_offset((i) as isize)))) as i64)); len = __nv; __nv };
            }
        }
        { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b"\n\0".as_ptr()) as *const u8))) as i64)); len = __nv; __nv };
    }
    return len;
}

// source line 1529
unsafe extern "C" fn aw_cali_class_cali_f0_store(mut class: *const class, mut attr: *const class_attribute, mut buf: *const u8, mut len: u64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut dev_list: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut local_dev: *mut aw_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_device);
    ret = aw882xx_dev_get_list_head((((&raw mut (dev_list))) as *mut *mut list_head));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[Awinic]%s: get dev list failed\n\0".as_ptr()) as *const u8), ((b"aw_cali_class_cali_f0_store\0".as_ptr()) as *const u8)) };
        return ((ret) as i64);
    }
    local_dev = { {
}
((((((((*(dev_list)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1152 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aw_device) };
    aw_cali_svc_cali_cmd(local_dev, (1 as i32), ((0 as i32)) != 0, (((2 as i32)) as u32));
    return ((len) as i64);
}

// source line 1556
unsafe extern "C" fn aw_cali_class_f0_show(mut class: *const class, mut attr: *const class_attribute, mut buf: *mut u8) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut dev_list: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut local_dev: *mut aw_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_device);
    let mut len: i64 = (0 as i64);
    let mut cali_f0: [i32; 8] = { let mut __init: [i32; 8] = core::mem::zeroed();
__init[0] = (0 as i32);
__init };
    ret = aw882xx_dev_get_list_head((((&raw mut (dev_list))) as *mut *mut list_head));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[Awinic]%s: get dev list failed\n\0".as_ptr()) as *const u8), ((b"aw_cali_class_f0_show\0".as_ptr()) as *const u8)) };
        return ((ret) as i64);
    }
    local_dev = { {
}
((((((((*(dev_list)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1152 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aw_device) };
    ret = aw_cali_svc_get_devs_cali_f0(local_dev, (((&raw mut (cali_f0))) as *mut i32), (8 as i32));
    if ((ret) <= ((0 as i32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: get re failed\n\0".as_ptr()) as *const u8), dev_name((((*(local_dev)).dev) as *const device)), ((b"aw_cali_class_f0_show\0".as_ptr()) as *const u8)) };
    } else {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (ret))) { break '__kf_loop_1; }
                { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b"%s:%d\0".as_ptr()) as *const u8), (*((((&raw mut (ch_name))) as *mut *mut u8)).wrapping_offset((i) as isize)), (*((((&raw mut (cali_f0))) as *mut i32)).wrapping_offset((i) as isize)))) as i64)); len = __nv; __nv };
            }
        }
        { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b"\n\0".as_ptr()) as *const u8))) as i64)); len = __nv; __nv };
    }
    return len;
}

// source line 1592
unsafe extern "C" fn aw_cali_class_re_show(mut class: *const class, mut attr: *const class_attribute, mut buf: *mut u8) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut dev_list: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut local_dev: *mut aw_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_device);
    let mut len: i64 = (0 as i64);
    let mut cali_re: [i32; 8] = { let mut __init: [i32; 8] = core::mem::zeroed();
__init[0] = (0 as i32);
__init };
    ret = aw882xx_dev_get_list_head((((&raw mut (dev_list))) as *mut *mut list_head));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[Awinic]%s: get dev list failed\n\0".as_ptr()) as *const u8), ((b"aw_cali_class_re_show\0".as_ptr()) as *const u8)) };
        return ((ret) as i64);
    }
    local_dev = { {
}
((((((((*(dev_list)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1152 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aw_device) };
    ret = aw_cali_svc_get_devs_cali_re(local_dev, (((&raw mut (cali_re))) as *mut i32), (8 as i32));
    if ((ret) <= ((0 as i32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: get re failed\n\0".as_ptr()) as *const u8), dev_name((((*(local_dev)).dev) as *const device)), ((b"aw_cali_class_re_show\0".as_ptr()) as *const u8)) };
    } else {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (ret))) { break '__kf_loop_1; }
                { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b"%s:%d mOhms\0".as_ptr()) as *const u8), (*((((&raw mut (ch_name))) as *mut *mut u8)).wrapping_offset((i) as isize)), (*((((&raw mut (cali_re))) as *mut i32)).wrapping_offset((i) as isize)))) as i64)); len = __nv; __nv };
            }
        }
        { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b"\n\0".as_ptr()) as *const u8))) as i64)); len = __nv; __nv };
    }
    return len;
}

// source line 1628
unsafe extern "C" fn aw_class_re_range_show(mut class: *const class, mut attr: *const class_attribute, mut buf: *mut u8) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut len: i64 = (0 as i64);
    let mut dev_list: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut local_dev: *mut aw_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_device);
    let mut re_value: [u32; 16] = { let mut __init: [u32; 16] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    (0 as i32);
    ret = aw882xx_dev_get_list_head((((&raw mut (dev_list))) as *mut *mut list_head));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[Awinic]%s: get dev list failed\n\0".as_ptr()) as *const u8), ((b"aw_class_re_range_show\0".as_ptr()) as *const u8)) };
        return ((ret) as i64);
    }
    local_dev = { {
}
((((((((*(dev_list)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1152 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aw_device) };
    ret = aw_cali_svc_get_devs_re_range(local_dev, (((&raw mut (re_value))) as *mut u32), (8 as i32));
    if ((ret) <= ((0 as i32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: get re range failed\n\0".as_ptr()) as *const u8), dev_name((((*(local_dev)).dev) as *const device)), ((b"aw_class_re_range_show\0".as_ptr()) as *const u8)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (ret))) { break '__kf_loop_1; }
            { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b"%s:re_min:%d mOhms re_max:%d mOhms \0".as_ptr()) as *const u8), (*((((&raw mut (ch_name))) as *mut *mut u8)).wrapping_offset((i) as isize)), (*((((&raw mut (re_value))) as *mut u32)).wrapping_offset(((((0 as i32)).wrapping_add(((i).wrapping_mul((2 as i32)))))) as isize)), (*((((&raw mut (re_value))) as *mut u32)).wrapping_offset(((((1 as i32)).wrapping_add(((i).wrapping_mul((2 as i32)))))) as isize)))) as i64)); len = __nv; __nv };
        }
    }
    { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b"\n\0".as_ptr()) as *const u8))) as i64)); len = __nv; __nv };
    return len;
}

// source line 1693
unsafe extern "C" fn aw_cali_class_attr_init(mut aw_dev: *mut aw_device) {
    let mut ret: i32 = 0 as i32;
    if (((*(aw_dev)).channel) != ((0 as u32))) {
        (0 as i32);
        return;
    }
    ret = class_register((((((&raw mut (aw_cali_class))) as *mut class)) as *const class));
    if ((ret) < ((0 as i32))) {
        (0 as i32);
        return;
    }
    ret = class_create_file((((((&raw mut (aw_cali_class))) as *mut class)) as *const class), (((((&raw mut (class_attr_re25_calib))) as *mut class_attribute)) as *const class_attribute));
    if (ret) != 0 {
        (0 as i32);
    }
    ret = class_create_file((((((&raw mut (aw_cali_class))) as *mut class)) as *const class), (((((&raw mut (class_attr_f0_calib))) as *mut class_attribute)) as *const class_attribute));
    if (ret) != 0 {
        (0 as i32);
    }
    ret = class_create_file((((((&raw mut (aw_cali_class))) as *mut class)) as *const class), (((((&raw mut (class_attr_cali_time))) as *mut class_attribute)) as *const class_attribute));
    if (ret) != 0 {
        (0 as i32);
    }
    ret = class_create_file((((((&raw mut (aw_cali_class))) as *mut class)) as *const class), (((((&raw mut (class_attr_re_show))) as *mut class_attribute)) as *const class_attribute));
    if (ret) != 0 {
        (0 as i32);
    }
    ret = class_create_file((((((&raw mut (aw_cali_class))) as *mut class)) as *const class), (((((&raw mut (class_attr_f0_show))) as *mut class_attribute)) as *const class_attribute));
    if (ret) != 0 {
        (0 as i32);
    }
    ret = class_create_file((((((&raw mut (aw_cali_class))) as *mut class)) as *const class), (((((&raw mut (class_att_re_range))) as *mut class_attribute)) as *const class_attribute));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: creat class_att_re_range fail\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_class_attr_init\0".as_ptr()) as *const u8)) };
    }
}

// source line 1732
unsafe extern "C" fn aw_cali_class_attr_deinit(mut aw_dev: *mut aw_device) {
    class_remove_file((((((&raw mut (aw_cali_class))) as *mut class)) as *const class), (((((&raw mut (class_att_re_range))) as *mut class_attribute)) as *const class_attribute));
    class_remove_file((((((&raw mut (aw_cali_class))) as *mut class)) as *const class), (((((&raw mut (class_attr_re25_calib))) as *mut class_attribute)) as *const class_attribute));
    class_remove_file((((((&raw mut (aw_cali_class))) as *mut class)) as *const class), (((((&raw mut (class_attr_f0_calib))) as *mut class_attribute)) as *const class_attribute));
    class_remove_file((((((&raw mut (aw_cali_class))) as *mut class)) as *const class), (((((&raw mut (class_attr_cali_time))) as *mut class_attribute)) as *const class_attribute));
    class_remove_file((((((&raw mut (aw_cali_class))) as *mut class)) as *const class), (((((&raw mut (class_attr_re_show))) as *mut class_attribute)) as *const class_attribute));
    class_remove_file((((((&raw mut (aw_cali_class))) as *mut class)) as *const class), (((((&raw mut (class_attr_f0_show))) as *mut class_attribute)) as *const class_attribute));
    class_unregister((((((&raw mut (aw_cali_class))) as *mut class)) as *const class));
    (0 as i32);
}

// source line 1747
unsafe extern "C" fn aw_cali_misc_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut dev_list: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut pos: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut local_dev: *mut aw_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_device);
    ret = aw882xx_dev_get_list_head((((&raw mut (dev_list))) as *mut *mut list_head));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[Awinic]%s: get dev list failed\n\0".as_ptr()) as *const u8), ((b"aw_cali_misc_open\0".as_ptr()) as *const u8)) };
        (*(file)).private_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        return ((22 as i32)).wrapping_neg();
    }
    {
        pos = (*(dev_list)).next;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut list_head = (*(pos)).next; pos = __v; __v }; }
            if !((!((list_is_head(((pos) as *const list_head), ((dev_list) as *const list_head))) != 0))) { break '__kf_loop_1; }
            local_dev = { {
}
(((((((pos) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1152 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aw_device) };
            if (((*(local_dev)).channel) == (g_dev_select)) {
                break '__kf_loop_1;
            }
        }
    }
    if ((local_dev) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_device))) {
        { {
}
_printk(((b"\x013[Awinic]%s: can't find dev num %d\n\0".as_ptr()) as *const u8), ((b"aw_cali_misc_open\0".as_ptr()) as *const u8), g_dev_select) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(local_dev)).channel) != (g_dev_select)) {
        local_dev = { {
}
((((((((*(dev_list)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1152 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aw_device) };
        (0 as i32);
    }
    (*(file)).private_data = ((local_dev) as *mut core::ffi::c_void);
    (0 as i32);
    return (0 as i32);
}

// source line 1788
unsafe extern "C" fn aw_cali_misc_release(mut inode: *mut inode, mut file: *mut file) -> i32 {
    (*(file)).private_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (0 as i32);
    return (0 as i32);
}

// source line 1796
unsafe extern "C" fn aw_cali_misc_params_ptr(mut aw_dev: *mut aw_device, mut p_params: *mut ptr_params_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut p_data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit: {
        ret = (0 as i32);
        p_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        if (((((*(p_params)).data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32)))) || ((!(((*(p_params)).len) != 0)))) {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: p_params error\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_misc_params_ptr\0".as_ptr()) as *const u8)) };
            ret = ((14 as i32)).wrapping_neg();
            return ret;
        }
        p_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((*(p_params)).len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((*(p_params)).len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if ((p_data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        if (copy_from_user(((p_data) as *mut core::ffi::c_void), (((((*(p_params)).data) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((*(p_params)).len) as u64))) != 0 {
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        ret = aw882xx_dsp_write_params(aw_dev, p_data, (((*(p_params)).len) as u32));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: write params failed \n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_misc_params_ptr\0".as_ptr()) as *const u8)) };
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
    } // label: exit
    if ((p_data) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        kfree(((p_data) as *const core::ffi::c_void));
        p_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    return ret;
    0 as i32
}

// source line 1836
unsafe extern "C" fn aw_cali_misc_ops_write(mut aw_dev: *mut aw_device, mut cmd: u32, mut arg: u64) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut data_len: u32 = 0 as u32;
    let mut data_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut data: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit: {
        ret = (0 as i32);
        data_len = ((((cmd) >> (((16 as i32)) as u32))) & ((((16383 as i32)) as u32)));
        data_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        data = (0 as i32);
        data_ptr = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((data_len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((data_len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(data_ptr).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        if (copy_from_user(((data_ptr) as *mut core::ffi::c_void), ((((arg) as *mut core::ffi::c_void)) as *const core::ffi::c_void), ((data_len) as u64))) != 0 {
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        match ((cmd) as i128) {
            3221315851 => '__kf_sw_1: {
                {
                    if (((*(aw_dev)).cali_desc).cali_check_st) != 0 {
                        if ((*(data_ptr).wrapping_offset(((0 as i32)) as isize))) != 0 {
                            aw_cali_svc_run_mute(aw_dev, (((1 as i32)) as i8));
                        } else {
                            aw_cali_svc_run_mute(aw_dev, ((*(aw_dev)).cali_desc).cali_result);
                        }
                    }
                    aw_cali_svc_set_cali_status(aw_dev, (((*(data_ptr).wrapping_offset(((0 as i32)) as isize))) as i32));
                }
                break '__kf_sw_1;
            },
            3222036737 => '__kf_sw_1: {
                {
                    ret = aw882xx_dsp_write_cali_cfg(aw_dev, data_ptr, data_len);
                }
                break '__kf_sw_1;
            },
            3221512452 => '__kf_sw_1: {
                {
                    data = (*(((data_ptr) as *mut i32)));
                    ret = aw882xx_dsp_noise_en(aw_dev, (data) != 0);
                }
                break '__kf_sw_1;
            },
            3221512456 => '__kf_sw_1: {
                {
                    ret = aw882xx_dsp_write_vmax(aw_dev, data_ptr, data_len);
                }
                break '__kf_sw_1;
            },
            3378536714 => '__kf_sw_1: {
                {
                    ret = aw882xx_dsp_write_params(aw_dev, data_ptr, data_len);
                }
                break '__kf_sw_1;
            },
            3222298892 => '__kf_sw_1: {
                {
                    ret = aw_cali_misc_params_ptr(aw_dev, ((data_ptr) as *mut ptr_params_data));
                }
                break '__kf_sw_1;
            },
            3221512454 => '__kf_sw_1: {
                {
                    ret = aw_cali_store_cali_re(aw_dev, (*(((data_ptr) as *mut i32))));
                }
                break '__kf_sw_1;
            },
            3221512462 => '__kf_sw_1: {
                {
                    data = (*(((data_ptr) as *mut i32)));
                    ret = aw882xx_dsp_hmute_en(aw_dev, (data) != 0);
                }
                break '__kf_sw_1;
            },
            3221512463 => '__kf_sw_1: {
                {
                    data = (*(((data_ptr) as *mut i32)));
                    ret = aw882xx_dsp_cali_en(aw_dev, data);
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                {
                    { {
}
_printk(((b"\x013[Awinic][%s]%s: unsupported  cmd %d\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_misc_ops_write\0".as_ptr()) as *const u8), cmd) };
                    ret = ((22 as i32)).wrapping_neg();
                }
                break '__kf_sw_1;
            },
        }
    } // label: exit
    kfree(((data_ptr) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 1906
unsafe extern "C" fn aw_cali_misc_ops_read(mut aw_dev: *mut aw_device, mut cmd: u32, mut arg: u64) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut data_len: i16 = ((((((cmd) >> (((16 as i32)) as u32))) & ((((16383 as i32)) as u32)))) as i16);
    let mut data_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut data_32_ptr: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    data_ptr = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((data_len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((data_len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!(data_ptr).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    match ((cmd) as i128) {
        3222036738 => '__kf_sw_1: {
            {
                ret = aw882xx_dsp_read_cali_cfg(aw_dev, data_ptr, ((data_len) as u32));
            }
            break '__kf_sw_1;
        },
        3222823171 => '__kf_sw_1: {
            {
                ret = aw882xx_dsp_read_cali_data(aw_dev, data_ptr, ((data_len) as u32));
            }
            break '__kf_sw_1;
        },
        3221512453 => '__kf_sw_1: {
            {
                data_32_ptr = ((data_ptr) as *mut i32);
                ret = aw882xx_dsp_read_f0(aw_dev, data_32_ptr);
            }
            break '__kf_sw_1;
        },
        3221512455 => '__kf_sw_1: {
            {
                data_32_ptr = ((data_ptr) as *mut i32);
                ret = aw882xx_dsp_read_cali_re(aw_dev, data_32_ptr);
            }
            break '__kf_sw_1;
        },
        3221512457 => '__kf_sw_1: {
            {
                ret = aw882xx_dsp_read_vmax(aw_dev, data_ptr, ((data_len) as u32));
            }
            break '__kf_sw_1;
        },
        3222298893 => '__kf_sw_1: {
            {
                data_32_ptr = ((data_ptr) as *mut i32);
                ret = aw882xx_dsp_read_f0_q(aw_dev, ((((data_32_ptr).wrapping_offset(((0 as i32)) as isize))) as *mut i32), ((((data_32_ptr).wrapping_offset(((1 as i32)) as isize))) as *mut i32));
            }
            break '__kf_sw_1;
        },
        3221774609 => '__kf_sw_1: {
            {
                data_32_ptr = ((((data_ptr) as *mut u32)) as *mut i32);
                ret = aw_cali_svc_get_dev_re_range(aw_dev, ((data_32_ptr) as *mut u32));
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013[Awinic][%s]%s: unsupported  cmd %d\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_misc_ops_read\0".as_ptr()) as *const u8), cmd) };
                ret = ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
    }
    if (copy_to_user(((arg) as *mut core::ffi::c_void), ((data_ptr) as *const core::ffi::c_void), ((data_len) as u64))) != 0 {
        ret = ((14 as i32)).wrapping_neg();
    }
    kfree(((data_ptr) as *const core::ffi::c_void));
    return ret;
}

// source line 1959
unsafe extern "C" fn aw_cali_misc_read_dsp(mut aw_dev: *mut aw_device, mut msg: *mut aw_ioctl_msg_t) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut user_data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut dsp_msg_id: u32 = 0 as u32;
    let mut data_len: i32 = 0 as i32;
    let mut data_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit: {
        user_data = (*(msg)).data_buf;
        dsp_msg_id = (((*(msg)).opcode_id) as u32);
        data_len = (*(msg)).data_len;
        data_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        data_ptr = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((data_len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((data_len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(data_ptr).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        ret = aw882xx_dsp_read_dsp_msg(aw_dev, dsp_msg_id, data_ptr, ((data_len) as u32));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[Awinic][%s]%s:  write failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_misc_read_dsp\0".as_ptr()) as *const u8)) };
            break '__lbl_exit;
        }
        if (copy_to_user(((user_data) as *mut core::ffi::c_void), ((data_ptr) as *const core::ffi::c_void), ((data_len) as u64))) != 0 {
            ret = ((14 as i32)).wrapping_neg();
        }
    } // label: exit
    kfree(((data_ptr) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 1984
unsafe extern "C" fn aw_cali_misc_write_dsp(mut aw_dev: *mut aw_device, mut msg: *mut aw_ioctl_msg_t) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut user_data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut dsp_msg_id: u32 = 0 as u32;
    let mut data_len: i32 = 0 as i32;
    let mut data_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit: {
        user_data = (*(msg)).data_buf;
        dsp_msg_id = (((*(msg)).opcode_id) as u32);
        data_len = (*(msg)).data_len;
        data_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        data_ptr = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((data_len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((data_len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(data_ptr).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        if (copy_from_user(((data_ptr) as *mut core::ffi::c_void), ((((user_data) as *mut core::ffi::c_void)) as *const core::ffi::c_void), ((data_len) as u64))) != 0 {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: copy data failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_misc_write_dsp\0".as_ptr()) as *const u8)) };
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        ret = aw882xx_dsp_write_dsp_msg(aw_dev, dsp_msg_id, data_ptr, ((data_len) as u32));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: write failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_misc_write_dsp\0".as_ptr()) as *const u8)) };
        }
    } // label: exit
    kfree(((data_ptr) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 2013
unsafe extern "C" fn aw_cali_misc_ops_msg(mut aw_dev: *mut aw_device, mut arg: u64) -> i32 {
    let mut ioctl_msg: aw_ioctl_msg_t = core::mem::zeroed::<aw_ioctl_msg_t>();
    if (copy_from_user((((((&raw mut (ioctl_msg))) as *mut aw_ioctl_msg_t)) as *mut core::ffi::c_void), ((((arg) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (32u64))) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    if (((ioctl_msg).version) != ((0 as i32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: unsupported msg version %d\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_misc_ops_msg\0".as_ptr()) as *const u8), (ioctl_msg).version) };
        return ((22 as i32)).wrapping_neg();
    }
    match (((ioctl_msg).r#type) as i128) {
        1 => '__kf_sw_1: {
            return aw_cali_misc_read_dsp(aw_dev, (((&raw mut (ioctl_msg))) as *mut aw_ioctl_msg_t));
        },
        2 => '__kf_sw_1: {
            return aw_cali_misc_write_dsp(aw_dev, (((&raw mut (ioctl_msg))) as *mut aw_ioctl_msg_t));
        },
        0 => '__kf_sw_1: {
            return aw_cali_misc_ops(aw_dev, (((ioctl_msg).opcode_id) as u32), (((ioctl_msg).data_buf) as u64));
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: unsupported msg type %d\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_misc_ops_msg\0".as_ptr()) as *const u8), (ioctl_msg).r#type) };
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 2042
unsafe extern "C" fn aw_cali_misc_ops(mut aw_dev: *mut aw_device, mut cmd: u32, mut arg: u64) -> i32 {
    let mut ret: i32 = (0 as i32);
    match ((cmd) as i128) {
        3221315851 | 3222036737 | 3221512452 | 3221512456 | 3378536714 | 3222298892 | 3221512454 | 3221512462 | 3221512463 => '__kf_sw_1: {
            ret = aw_cali_misc_ops_write(aw_dev, cmd, arg);
            break '__kf_sw_1;
        },
        3222036738 | 3222823171 | 3221512453 | 3221512455 | 3221512457 | 3222298893 | 3221774609 => '__kf_sw_1: {
            ret = aw_cali_misc_ops_read(aw_dev, cmd, arg);
            break '__kf_sw_1;
        },
        3223347472 => '__kf_sw_1: {
            {
                ret = aw_cali_misc_ops_msg(aw_dev, arg);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: unsupported  cmd %d\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_misc_ops\0".as_ptr()) as *const u8), cmd) };
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 2080
unsafe extern "C" fn aw_cali_misc_unlocked_ioctl(mut file: *mut file, mut cmd: u32, mut arg: u64) -> i64 {
    let mut ret: i32 = (0 as i32);
    let mut aw_dev: *mut aw_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_device);
    if ((((((cmd) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) != ((((97 as i32)) as u32))) {
        { {
}
_printk(((b"\x013[Awinic]%s: cmd magic err\n\0".as_ptr()) as *const u8), ((b"aw_cali_misc_unlocked_ioctl\0".as_ptr()) as *const u8)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    aw_dev = (((*(file)).private_data) as *mut aw_device);
    ret = aw_cali_misc_ops(aw_dev, cmd, arg);
    if (ret) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    return (0 as i64);
}

// source line 2118
unsafe extern "C" fn aw_cali_misc_read(mut filp: *mut file, mut buf: *mut u8, mut size: u64, mut pos: *mut i64) -> i64 {
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut len: i32 = (0 as i32);
    let mut aw_dev: *mut aw_device = (((*(filp)).private_data) as *mut aw_device);
    let mut local_buf: [u8; 256] = { let mut __init: [u8; 256] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut dev_num: u32 = 0 as u32;
    let mut temp_data: [i32; 16] = { let mut __init: [i32; 16] = core::mem::zeroed();
__init[0] = (0 as i32);
__init };
    let mut temp_data1: [i32; 16] = { let mut __init: [i32; 16] = core::mem::zeroed();
__init[0] = (0 as i32);
__init };
    let mut re_value: [u32; 16] = { let mut __init: [u32; 16] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    (0 as i32);
    if ((*(pos))) != 0 {
        (*(pos)) = (0 as i64);
        return (0 as i64);
    }
    match ((g_msic_wr_flag) as i128) {
        5 => '__kf_sw_1: {
            {
                ret = aw_cali_svc_get_devs_cali_re(aw_dev, (((&raw mut (temp_data))) as *mut i32), (8 as i32));
                if ((ret) <= ((0 as i32))) {
                    { {
}
_printk(((b"\x013[Awinic][%s]%s: get cali_re failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_misc_read\0".as_ptr()) as *const u8)) };
                    return ((ret) as i64);
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < (ret))) { break '__kf_loop_2; }
                        { let __old = len; let __nv = __old.wrapping_add(snprintf(((((&raw mut (local_buf))) as *mut u8)).wrapping_offset((len) as isize), (((256u64)).wrapping_sub(((len) as u64))), ((b"%s:%d mOhms \0".as_ptr()) as *const u8), (*((((&raw mut (ch_name))) as *mut *mut u8)).wrapping_offset((i) as isize)), (*((((&raw mut (temp_data))) as *mut i32)).wrapping_offset((i) as isize)))); len = __nv; __nv };
                    }
                }
                { let __old = len; let __nv = __old.wrapping_add(snprintf(((((&raw mut (local_buf))) as *mut u8)).wrapping_offset((len) as isize), (((256u64)).wrapping_sub(((len) as u64))), ((b"\n\0".as_ptr()) as *const u8))); len = __nv; __nv };
            }
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            {
                ret = aw_cali_svc_get_devs_cali_f0(aw_dev, (((&raw mut (temp_data))) as *mut i32), (8 as i32));
                if ((ret) <= ((0 as i32))) {
                    { {
}
_printk(((b"\x013[Awinic][%s]%s: get cali f0 failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_misc_read\0".as_ptr()) as *const u8)) };
                    return ((ret) as i64);
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < (ret))) { break '__kf_loop_3; }
                        { let __old = len; let __nv = __old.wrapping_add(snprintf(((((&raw mut (local_buf))) as *mut u8)).wrapping_offset((len) as isize), (((256u64)).wrapping_sub(((len) as u64))), ((b"%s:%d \0".as_ptr()) as *const u8), (*((((&raw mut (ch_name))) as *mut *mut u8)).wrapping_offset((i) as isize)), (*((((&raw mut (temp_data))) as *mut i32)).wrapping_offset((i) as isize)))); len = __nv; __nv };
                    }
                }
                { let __old = len; let __nv = __old.wrapping_add(snprintf(((((&raw mut (local_buf))) as *mut u8)).wrapping_offset((len) as isize), (((256u64)).wrapping_sub(((len) as u64))), ((b"\n\0".as_ptr()) as *const u8))); len = __nv; __nv };
            }
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            {
                ret = aw_cali_svc_get_devs_r0(aw_dev, (((&raw mut (temp_data))) as *mut i32), (8 as i32));
                if ((ret) <= ((0 as i32))) {
                    { {
}
_printk(((b"\x013[Awinic][%s]%s: get r0 failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_misc_read\0".as_ptr()) as *const u8)) };
                    return ((ret) as i64);
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_4: bool = true;
                    '__kf_loop_4: loop {
                        if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < (ret))) { break '__kf_loop_4; }
                        { let __old = len; let __nv = __old.wrapping_add(snprintf(((((&raw mut (local_buf))) as *mut u8)).wrapping_offset((len) as isize), (((256u64)).wrapping_sub(((len) as u64))), ((b"%s:%d mOhms \0".as_ptr()) as *const u8), (*((((&raw mut (ch_name))) as *mut *mut u8)).wrapping_offset((i) as isize)), (*((((&raw mut (temp_data))) as *mut i32)).wrapping_offset((i) as isize)))); len = __nv; __nv };
                    }
                }
                { let __old = len; let __nv = __old.wrapping_add(snprintf(((((&raw mut (local_buf))) as *mut u8)).wrapping_offset((len) as isize), (((256u64)).wrapping_sub(((len) as u64))), ((b"\n\0".as_ptr()) as *const u8))); len = __nv; __nv };
            }
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            {
                ret = aw_cali_svc_get_devs_te(aw_dev, (((&raw mut (temp_data))) as *mut i32), (8 as i32));
                if ((ret) <= ((0 as i32))) {
                    { {
}
_printk(((b"\x013[Awinic][%s]%s: get te failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_misc_read\0".as_ptr()) as *const u8)) };
                    return ((ret) as i64);
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_5: bool = true;
                    '__kf_loop_5: loop {
                        if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < (ret))) { break '__kf_loop_5; }
                        { let __old = len; let __nv = __old.wrapping_add(snprintf(((((&raw mut (local_buf))) as *mut u8)).wrapping_offset((len) as isize), (((256u64)).wrapping_sub(((len) as u64))), ((b"%s:%d \0".as_ptr()) as *const u8), (*((((&raw mut (ch_name))) as *mut *mut u8)).wrapping_offset((i) as isize)), (*((((&raw mut (temp_data))) as *mut i32)).wrapping_offset((i) as isize)))); len = __nv; __nv };
                    }
                }
                { let __old = len; let __nv = __old.wrapping_add(snprintf(((((&raw mut (local_buf))) as *mut u8)).wrapping_offset((len) as isize), (((256u64)).wrapping_sub(((len) as u64))), ((b"\n\0".as_ptr()) as *const u8))); len = __nv; __nv };
            }
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            {
                ret = aw_cali_svc_get_devs_st(aw_dev, (((&raw mut (temp_data))) as *mut i32), (8 as i32));
                if ((ret) <= ((0 as i32))) {
                    { {
}
_printk(((b"\x013[Awinic][%s]%s: get spkr status failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_misc_read\0".as_ptr()) as *const u8)) };
                    return ((ret) as i64);
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_6: bool = true;
                    '__kf_loop_6: loop {
                        if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < (ret))) { break '__kf_loop_6; }
                        { let __old = len; let __nv = __old.wrapping_add(snprintf(((((&raw mut (local_buf))) as *mut u8)).wrapping_offset((len) as isize), (((256u64)).wrapping_sub(((len) as u64))), ((b"%s:R0 %d mOhms Te %d \0".as_ptr()) as *const u8), (*((((&raw mut (ch_name))) as *mut *mut u8)).wrapping_offset((i) as isize)), (*((((&raw mut (temp_data))) as *mut i32)).wrapping_offset((((i) << (((1 as i32)) as u32))) as isize)), (*((((&raw mut (temp_data))) as *mut i32)).wrapping_offset((((((i) << (((1 as i32)) as u32))).wrapping_add((1 as i32)))) as isize)))); len = __nv; __nv };
                    }
                }
                { let __old = len; let __nv = __old.wrapping_add(snprintf(((((&raw mut (local_buf))) as *mut u8)).wrapping_offset((len) as isize), (((256u64)).wrapping_sub(((len) as u64))), ((b"\n\0".as_ptr()) as *const u8))); len = __nv; __nv };
            }
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            {
                ret = aw_cali_svc_get_devs_f0(aw_dev, (((&raw mut (temp_data))) as *mut i32), (8 as i32));
                if ((ret) <= ((0 as i32))) {
                    { {
}
_printk(((b"\x013[Awinic][%s]%s: get f0 failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_misc_read\0".as_ptr()) as *const u8)) };
                    return ((ret) as i64);
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_7: bool = true;
                    '__kf_loop_7: loop {
                        if __kf_first_7 { __kf_first_7 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < (ret))) { break '__kf_loop_7; }
                        { let __old = len; let __nv = __old.wrapping_add(snprintf(((((&raw mut (local_buf))) as *mut u8)).wrapping_offset((len) as isize), (((256u64)).wrapping_sub(((len) as u64))), ((b"%s:%d \0".as_ptr()) as *const u8), (*((((&raw mut (ch_name))) as *mut *mut u8)).wrapping_offset((i) as isize)), (*((((&raw mut (temp_data))) as *mut i32)).wrapping_offset((i) as isize)))); len = __nv; __nv };
                    }
                }
                { let __old = len; let __nv = __old.wrapping_add(snprintf(((((&raw mut (local_buf))) as *mut u8)).wrapping_offset((len) as isize), (((256u64)).wrapping_sub(((len) as u64))), ((b"\n\0".as_ptr()) as *const u8))); len = __nv; __nv };
            }
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            {
                if (((*(aw_dev)).ops).aw_get_version).is_some() {
                    len = ((((*(aw_dev)).ops).aw_get_version).unwrap_unchecked())((((&raw mut (local_buf))) as *mut u8), (((256u64)) as i32));
                    if ((len) < ((0 as i32))) {
                        { {
}
_printk(((b"\x013[Awinic][%s]%s: get version failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_misc_read\0".as_ptr()) as *const u8)) };
                        return ((((22 as i32)).wrapping_neg()) as i64);
                    }
                    { let __old = len; let __nv = __old.wrapping_add(snprintf(((((&raw mut (local_buf))) as *mut u8)).wrapping_offset((len) as isize), (((256u64)).wrapping_sub(((len) as u64))), ((b"\n\0".as_ptr()) as *const u8))); len = __nv; __nv };
                } else {
                    { {
}
_printk(((b"\x013[Awinic][%s]%s: get version is NULL\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_misc_read\0".as_ptr()) as *const u8)) };
                    return ((((22 as i32)).wrapping_neg()) as i64);
                }
            }
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            {
                if (((*(aw_dev)).ops).aw_get_dev_num).is_some() {
                    dev_num = ((((((*(aw_dev)).ops).aw_get_dev_num).unwrap_unchecked())()) as u32);
                    { let __old = len; let __nv = __old.wrapping_add(snprintf(((((&raw mut (local_buf))) as *mut u8)).wrapping_offset((len) as isize), (((256u64)).wrapping_sub(((len) as u64))), ((b"dev_num:%d\n\0".as_ptr()) as *const u8), dev_num)); len = __nv; __nv };
                } else {
                    { {
}
_printk(((b"\x013[Awinic][%s]%s: get dev num is NULL\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_misc_read\0".as_ptr()) as *const u8)) };
                    return ((((22 as i32)).wrapping_neg()) as i64);
                }
                break '__kf_sw_1;
            }
        },
        15 => '__kf_sw_1: {
            {
                ret = aw_cali_svc_get_devs_cali_f0_q(aw_dev, (((&raw mut (temp_data))) as *mut i32), (((&raw mut (temp_data1))) as *mut i32), (8 as i32));
                if ((ret) <= ((0 as i32))) {
                    { {
}
_printk(((b"\x013[Awinic][%s]%s: get q f0 failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_misc_read\0".as_ptr()) as *const u8)) };
                    return ((ret) as i64);
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_8: bool = true;
                    '__kf_loop_8: loop {
                        if __kf_first_8 { __kf_first_8 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < (ret))) { break '__kf_loop_8; }
                        { let __old = len; let __nv = __old.wrapping_add(snprintf(((((&raw mut (local_buf))) as *mut u8)).wrapping_offset((len) as isize), (((256u64)).wrapping_sub(((len) as u64))), ((b"%s:f0:%d q:%d\0".as_ptr()) as *const u8), (*((((&raw mut (ch_name))) as *mut *mut u8)).wrapping_offset((i) as isize)), (*((((&raw mut (temp_data))) as *mut i32)).wrapping_offset((i) as isize)), (*((((&raw mut (temp_data1))) as *mut i32)).wrapping_offset((i) as isize)))); len = __nv; __nv };
                    }
                }
                { let __old = len; let __nv = __old.wrapping_add(snprintf(((((&raw mut (local_buf))) as *mut u8)).wrapping_offset((len) as isize), (((256u64)).wrapping_sub(((len) as u64))), ((b"\n\0".as_ptr()) as *const u8))); len = __nv; __nv };
            }
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            {
                ret = aw_cali_svc_get_devs_re_range(aw_dev, (((&raw mut (re_value))) as *mut u32), (8 as i32));
                if ((ret) <= ((0 as i32))) {
                    { {
}
_printk(((b"\x013[Awinic][%s]%s: get re range failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_misc_read\0".as_ptr()) as *const u8)) };
                    return ((((22 as i32)).wrapping_neg()) as i64);
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_9: bool = true;
                    '__kf_loop_9: loop {
                        if __kf_first_9 { __kf_first_9 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < (ret))) { break '__kf_loop_9; }
                        { let __old = len; let __nv = __old.wrapping_add(snprintf(((((&raw mut (local_buf))) as *mut u8)).wrapping_offset((len) as isize), (((256u64)).wrapping_sub(((len) as u64))), ((b"%s:re_min:%d re_max:%d \0".as_ptr()) as *const u8), (*((((&raw mut (ch_name))) as *mut *mut u8)).wrapping_offset((i) as isize)), (*((((&raw mut (re_value))) as *mut u32)).wrapping_offset(((((0 as i32)).wrapping_add(((i).wrapping_mul((2 as i32)))))) as isize)), (*((((&raw mut (re_value))) as *mut u32)).wrapping_offset(((((1 as i32)).wrapping_add(((i).wrapping_mul((2 as i32)))))) as isize)))); len = __nv; __nv };
                    }
                }
                { let __old = len; let __nv = __old.wrapping_add(snprintf(((((&raw mut (local_buf))) as *mut u8)).wrapping_offset((len) as isize), (((256u64)).wrapping_sub(((len) as u64))), ((b"\n\0".as_ptr()) as *const u8))); len = __nv; __nv };
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                if ((g_msic_wr_flag) == ((0 as u32))) {
                    (0 as i32);
                    return ((((22 as i32)).wrapping_neg()) as i64);
                }
                { {
}
_printk(((b"\x013[Awinic][%s]%s: unsupported flag [%d]\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_misc_read\0".as_ptr()) as *const u8), g_msic_wr_flag) };
                g_msic_wr_flag = (0 as u32);
                return ((((22 as i32)).wrapping_neg()) as i64);
            }
            break '__kf_sw_1;
        },
    }
    if (copy_to_user(((buf) as *mut core::ffi::c_void), (((((&raw mut (local_buf))) as *mut u8)) as *const core::ffi::c_void), ((len) as u64))) != 0 {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: copy_to_user error\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_misc_read\0".as_ptr()) as *const u8)) };
        g_msic_wr_flag = (0 as u32);
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    g_msic_wr_flag = (0 as u32);
    { let __lp = (pos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as i64)); *__lp = __nv; __nv };
    return ((len) as i64);
}

// source line 2308
unsafe extern "C" fn aw_cali_misc_switch_dev(mut filp: *mut file, mut aw_dev: *mut aw_device, mut cmd_buf: *mut u8) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut dev_select: [u8; 50] = { let mut __init: [u8; 50] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut dev_list: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut pos: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut local_dev: *mut aw_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_device);
    ret = sscanf(((cmd_buf) as *const u8), ((b"dev_sel:%s\0".as_ptr()) as *const u8), (((&raw mut (dev_select))) as *mut u8));
    if ((ret) <= ((0 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            if !(strnstr((((((&raw mut (dev_select))) as *mut u8)) as *const u8), (((*((((&raw mut (ch_name))) as *mut *mut u8)).wrapping_offset((i) as isize))) as *const u8), strlen((((*((((&raw mut (ch_name))) as *mut *mut u8)).wrapping_offset((i) as isize))) as *const u8)))).is_null() {
                break '__kf_loop_1;
            }
        }
    }
    if ((i) == ((8 as i32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: unsupport dev [%s]\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_misc_switch_dev\0".as_ptr()) as *const u8), (((&raw mut (dev_select))) as *mut u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    ret = aw882xx_dev_get_list_head((((&raw mut (dev_list))) as *mut *mut list_head));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: get dev list failed \n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_misc_switch_dev\0".as_ptr()) as *const u8)) };
        return ret;
    }
    {
        pos = (*(dev_list)).next;
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut list_head = (*(pos)).next; pos = __v; __v }; }
            if !((!((list_is_head(((pos) as *const list_head), ((dev_list) as *const list_head))) != 0))) { break '__kf_loop_2; }
            local_dev = { {
}
(((((((pos) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1152 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aw_device) };
            if (((*(local_dev)).channel) == (((i) as u32))) {
                (*(filp)).private_data = ((local_dev) as *mut core::ffi::c_void);
                g_dev_select = ((i) as u32);
                (0 as i32);
                return (0 as i32);
            }
        }
    }
    { {
}
_printk(((b"\x013[Awinic][%s]%s:  unsupport [%s]\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_misc_switch_dev\0".as_ptr()) as *const u8), (((&raw mut (dev_select))) as *mut u8)) };
    return ((22 as i32)).wrapping_neg();
}

// source line 2355
unsafe extern "C" fn aw_cali_misc_write(mut filp: *mut file, mut buf: *const u8, mut size: u64, mut pos: *mut i64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut kernel_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut aw_dev: *mut aw_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_device);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit: {
        ret = (0 as i32);
        kernel_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        aw_dev = (((*(filp)).private_data) as *mut aw_device);
        (0 as i32);
        kernel_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((size).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((size).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if ((kernel_buf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        if (copy_from_user(((kernel_buf) as *mut core::ffi::c_void), ((((buf) as *mut core::ffi::c_void)) as *const core::ffi::c_void), size)) != 0 {
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        ret = aw_cali_svc_get_cmd_form_str(aw_dev, ((kernel_buf) as *const u8));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: upported cmd [%s]! \n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_misc_write\0".as_ptr()) as *const u8), kernel_buf) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        match ((ret) as i128) {
            1 => '__kf_sw_1: {
                {
                    ret = aw_cali_svc_cali_cmd(aw_dev, (2 as i32), is_single_cali, (((3 as i32)) as u32));
                }
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                {
                    ret = aw_cali_svc_cali_cmd(aw_dev, (0 as i32), is_single_cali, (((1 as i32)) as u32));
                }
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                {
                    ret = aw_cali_svc_cali_cmd(aw_dev, (1 as i32), is_single_cali, (((3 as i32)) as u32));
                }
                break '__kf_sw_1;
            },
            4 => '__kf_sw_1: {
                {
                    (*(kernel_buf).wrapping_offset((size) as isize)) = (0 as u8);
                    ret = aw_cali_svc_set_devs_re_str(aw_dev, ((((kernel_buf).wrapping_offset((strlen((*((((&raw mut (cali_str))) as *mut *const u8)).wrapping_offset(((4 as i32)) as isize)))) as isize)).wrapping_offset(((1 as i32)) as isize)) as *const u8));
                }
                break '__kf_sw_1;
            },
            11 => '__kf_sw_1: {
                {
                    ret = aw_cali_misc_switch_dev(filp, aw_dev, kernel_buf);
                }
                break '__kf_sw_1;
            },
            14 => '__kf_sw_1: {
                {
                    ret = aw_cali_svc_cali_cmd(aw_dev, (3 as i32), is_single_cali, (((3 as i32)) as u32));
                }
                break '__kf_sw_1;
            },
            5 | 6 | 7 | 8 | 9 | 10 | 12 | 13 | 15 | 16 => '__kf_sw_1: {
                {
                    g_msic_wr_flag = ((ret) as u32);
                    ret = (0 as i32);
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                {
                    { {
}
_printk(((b"\x013[Awinic][%s]%s: unsupported [%s]! \n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_misc_write\0".as_ptr()) as *const u8), kernel_buf) };
                    ret = ((22 as i32)).wrapping_neg();
                }
                break '__kf_sw_1;
            },
        }
    } // label: exit
    (0 as i32);
    kfree(((kernel_buf) as *const core::ffi::c_void));
    kernel_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if ((ret) < ((0 as i32))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    } else {
        return ((size) as i64);
    }
    0 as i64
}

// source line 2460
unsafe extern "C" fn aw_cali_misc_init(mut aw_dev: *mut aw_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    mutex_lock((((&raw mut (g_cali_lock))) as *mut mutex));
    if ((g_misc_dev) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut miscdevice))) {
        ret = misc_register((((&raw mut (misc_cali))) as *mut miscdevice));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: misc register fail: %d\n\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_misc_init\0".as_ptr()) as *const u8), ret) };
            mutex_unlock((((&raw mut (g_cali_lock))) as *mut mutex));
            return ((22 as i32)).wrapping_neg();
        }
        g_misc_dev = (((&raw mut (misc_cali))) as *mut miscdevice);
        (0 as i32);
    } else {
        (0 as i32);
    }
    mutex_unlock((((&raw mut (g_cali_lock))) as *mut mutex));
    return (0 as i32);
}

// source line 2483
unsafe extern "C" fn aw_cali_misc_deinit(mut aw_dev: *mut aw_device) {
    mutex_lock((((&raw mut (g_cali_lock))) as *mut mutex));
    if !(g_misc_dev).is_null() {
        misc_deregister(g_misc_dev);
        g_misc_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut miscdevice);
    }
    mutex_unlock((((&raw mut (g_cali_lock))) as *mut mutex));
    (0 as i32);
}

// source line 2495
unsafe extern "C" fn aw_cali_parse_dt(mut aw_dev: *mut aw_device) {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut np: *mut device_node = (*((*(aw_dev)).dev)).of_node;
    let mut cali_mode_str: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut cali_check: u32 = (0 as u32);
    let mut desc: *mut aw_cali_desc = (((&raw mut (*(aw_dev)).cali_desc)) as *mut aw_cali_desc);
    ret = of_property_read_u32(((np) as *const device_node), ((b"aw-cali-check\0".as_ptr()) as *const u8), (((&raw mut (cali_check))) as *mut u32));
    if ((ret) < ((0 as i32))) {
        (0 as i32);
        cali_check = (0 as u32);
    }
    (*(desc)).cali_check_st = ((cali_check) as u8);
    (0 as i32);
    ret = of_property_read_string(((np) as *const device_node), ((b"aw-cali-mode\0".as_ptr()) as *const u8), (((&raw mut (cali_mode_str))) as *mut *const u8));
    if ((ret) < ((0 as i32))) {
        (*(desc)).mode = (((1 as i32)) as u8);
        (0 as i32);
        return;
    }
    if (!((strcmp(cali_mode_str, ((b"none\0".as_ptr()) as *const u8))) != 0)) {
        (*(desc)).mode = (0 as u8);
    } else {
        (*(desc)).mode = (((1 as i32)) as u8);
    }
    (0 as i32);
}

// source line 2529
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw_cali_parse_re_dt(mut aw_dev: *mut aw_device) -> i32 {
    let mut ret: i32 = of_property_read_u32((((*((*(aw_dev)).dev)).of_node) as *const device_node), ((b"aw-re-min\0".as_ptr()) as *const u8), (((&raw mut (*(aw_dev)).re_min)) as *mut u32));
    if ((ret) < ((0 as i32))) {
        (*(aw_dev)).re_min = (((1000 as i32)) as u32);
        (0 as i32);
    }
    ret = of_property_read_u32((((*((*(aw_dev)).dev)).of_node) as *const device_node), ((b"aw-re-max\0".as_ptr()) as *const u8), (((&raw mut (*(aw_dev)).re_max)) as *mut u32));
    if ((ret) < ((0 as i32))) {
        (*(aw_dev)).re_max = (((50000 as i32)) as u32);
        (0 as i32);
    }
    if (((*(aw_dev)).re_min) >= ((*(aw_dev)).re_max)) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: re max must be greater than re min\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_cali_parse_re_dt\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    (0 as i32);
    return (0 as i32);
}

// source line 2557
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_cali_init(mut cali_desc: *mut aw_cali_desc) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut aw_dev: *mut aw_device = { {
}
(((((((cali_desc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((592 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aw_device) };
    (*(cali_desc)).cali_f0 = (0 as i32);
    (*(cali_desc)).cali_re = (0 as i32);
    (*(cali_desc)).cali_q = (0 as i32);
    (*(cali_desc)).status = (0 as u8);
    aw_cali_parse_dt(aw_dev);
    if (((((*(cali_desc)).mode) as i32)) == ((1 as i32))) {
        aw_cali_attr_init(aw_dev);
        aw_cali_class_attr_init(aw_dev);
    } else {
        (0 as i32);
    }
    aw_cali_misc_init(aw_dev);
    ret = aw_cali_parse_re_dt(aw_dev);
    (*(cali_desc)).cali_result = (0 as i8);
    return ret;
}

// source line 2587
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_cali_deinit(mut cali_desc: *mut aw_cali_desc) {
    let mut aw_dev: *mut aw_device = { {
}
(((((((cali_desc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((592 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aw_device) };
    if (((((*(cali_desc)).mode) as i32)) == ((1 as i32))) {
        aw_cali_attr_deinit(aw_dev);
        aw_cali_class_attr_deinit(aw_dev);
    }
    aw_cali_misc_deinit(aw_dev);
}

