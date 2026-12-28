// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_sysfs_monitor_mode_channel
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_sysfs_monitor_mode_channel.c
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
    pub static mut dev_attr_monitor_mode_channel: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"monitor_mode_channel\0".as_ptr()) as *const u8);
__init.attr.mode = (((144 as i32)) as u16);
__init.show = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *mut u8) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init.store = Some(hdd_sysfs_monitor_mode_channel_store);
__init } };
}
use __globals::dev_attr_monitor_mode_channel;

// source line 32
unsafe extern "C" fn __hdd_sysfs_monitor_mode_channel_store(mut net_dev: *mut net_device, mut buf: *const u8, mut count: u64) -> i64 {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut buf_local: [u8; 33] = core::mem::zeroed::<[u8; 33]>();
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut mon_ctx: [hdd_monitor_ctx; 2] = core::mem::zeroed::<[hdd_monitor_ctx; 2]>();
    let mut sptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut val1: u32 = 0 as u32;
    let mut val2: u32 = 0 as u32;
    let mut val3: u32 = 0 as u32;
    let mut val4: u32 = 0 as u32;
    let mut index: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    '__lbl_set_mon_channel: {
        adapter = ((netdev_priv(((net_dev) as *const net_device))) as *mut hdd_adapter);
        mon_ctx = { let mut __init: [hdd_monitor_ctx; 2] = core::mem::zeroed();
__init };
        index = (0 as u32);
        if (__hdd_validate_adapter(adapter, ((b"__hdd_sysfs_monitor_mode_channel_store\0".as_ptr()) as *const u8))) != 0 {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        hdd_ctx = (*(adapter)).hdd_ctx;
        ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__hdd_sysfs_monitor_mode_channel_store\0".as_ptr()) as *const u8));
        if ((ret) != ((0 as i32))) {
            return ((ret) as i64);
        }
        if (!(wlan_hdd_validate_modules_state(hdd_ctx))) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        ret = hdd_sysfs_validate_and_copy_buf((((&raw mut (buf_local))) as *mut u8), (33u64), buf, count);
        if (ret) != 0 {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid input\0".as_ptr()) as *const u8), ((b"__hdd_sysfs_monitor_mode_channel_store\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return ((ret) as i64);
        }
        sptr = (((&raw mut (buf_local))) as *mut u8);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"set_mon_chan: count %zu buf_local:(%s) net_devname %s\0".as_ptr()) as *const u8), count, (((&raw mut (buf_local))) as *mut u8), (((&raw mut (*(net_dev)).name)) as *mut u8));
        token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
        if (!(!(token).is_null())) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        if (kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (val1))) as *mut u32))) != 0 {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
        if (!(!(token).is_null())) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        if (kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (val2))) as *mut u32))) != 0 {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        if (!((val1) != 0)) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        if ((val1) > ((((256 as i32)) as u32))) {
            ((*((((&raw mut (mon_ctx))) as *mut hdd_monitor_ctx)).wrapping_offset((index) as isize))).freq = val1;
        } else {
            ((*((((&raw mut (mon_ctx))) as *mut hdd_monitor_ctx)).wrapping_offset((index) as isize))).freq = wlan_reg_legacy_chan_to_freq((*(hdd_ctx)).pdev, ((val1) as u8));
        }
        ((*((((&raw mut (mon_ctx))) as *mut hdd_monitor_ctx)).wrapping_offset((index) as isize))).bandwidth = val2;
        { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
        token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
        if (!(!(token).is_null())) {
            break '__lbl_set_mon_channel;
        }
        if (kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (val3))) as *mut u32))) != 0 {
            break '__lbl_set_mon_channel;
        }
        token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
        if (!(!(token).is_null())) {
            break '__lbl_set_mon_channel;
        }
        if (kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (val4))) as *mut u32))) != 0 {
            break '__lbl_set_mon_channel;
        }
        if (!((val3) != 0)) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        if ((val3) > ((((256 as i32)) as u32))) {
            ((*((((&raw mut (mon_ctx))) as *mut hdd_monitor_ctx)).wrapping_offset((index) as isize))).freq = val3;
        } else {
            ((*((((&raw mut (mon_ctx))) as *mut hdd_monitor_ctx)).wrapping_offset((index) as isize))).freq = wlan_reg_legacy_chan_to_freq((*(hdd_ctx)).pdev, ((val3) as u8));
        }
        ((*((((&raw mut (mon_ctx))) as *mut hdd_monitor_ctx)).wrapping_offset((index) as isize))).bandwidth = val4;
    } // label: set_mon_channel
    ret = wlan_hdd_validate_mon_params(adapter, (((&raw mut (mon_ctx))) as *mut hdd_monitor_ctx), (((2 as i32)) as u8));
    if (ret) != 0 {
        return ((count) as i64);
    }
    ret = wlan_hdd_set_mon_chan(adapter);
    return ((count) as i64);
    0 as i64
}

// source line 126
unsafe extern "C" fn hdd_sysfs_monitor_mode_channel_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut net_dev: *mut net_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1536 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut net_device) };
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut errno_size: i64 = ((__osif_vdev_sync_op_start(net_dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"hdd_sysfs_monitor_mode_channel_store\0".as_ptr()) as *const u8))) as i64);
    if (errno_size) != 0 {
        return errno_size;
    }
    errno_size = __hdd_sysfs_monitor_mode_channel_store(net_dev, buf, count);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"hdd_sysfs_monitor_mode_channel_store\0".as_ptr()) as *const u8));
    return errno_size;
}

// source line 149
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_monitor_mode_channel_create(mut adapter: *mut hdd_adapter) -> i32 {
    let mut error: i32 = device_create_file((((&raw mut (*((*(adapter)).dev)).dev)) as *mut device), (((((&raw mut (dev_attr_monitor_mode_channel))) as *mut device_attribute)) as *const device_attribute));
    if (error) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not create monitor_mode_channel sysfs file\0".as_ptr()) as *const u8), ((b"hdd_sysfs_monitor_mode_channel_create\0".as_ptr()) as *const u8));
    }
    return error;
}

// source line 161
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_monitor_mode_channel_destroy(mut adapter: *mut hdd_adapter) {
    device_remove_file((((&raw mut (*((*(adapter)).dev)).dev)) as *mut device), (((((&raw mut (dev_attr_monitor_mode_channel))) as *mut device_attribute)) as *const device_attribute));
}

