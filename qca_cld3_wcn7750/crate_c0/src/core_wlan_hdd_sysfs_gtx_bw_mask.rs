// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_sysfs_gtx_bw_mask
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_sysfs_gtx_bw_mask.c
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
    pub static mut dev_attr_gtx_bw_mask: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"gtx_bw_mask\0".as_ptr()) as *const u8);
__init.attr.mode = (((432 as i32)) as u16);
__init.show = Some(hdd_sysfs_gtx_bw_mask_show);
__init.store = Some(hdd_sysfs_gtx_bw_mask_store);
__init } };
}
use __globals::dev_attr_gtx_bw_mask;

// source line 31
unsafe extern "C" fn hdd_sysfs_set_green_tx_param(mut adapter: *mut hdd_adapter, mut id: u32, mut id_string: *const u8, mut value: i32) -> i32 {
    let mut errno: i32 = 0 as i32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"%s %d\0".as_ptr()) as *const u8), id_string, value);
    errno = wma_cli_set_command((((*((*(adapter)).deflink)).vdev_id) as i32), ((id) as i32), ((value) as u32), (7 as i32));
    if (errno) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set firmware, errno %d\0".as_ptr()) as *const u8), ((b"hdd_sysfs_set_green_tx_param\0".as_ptr()) as *const u8), errno);
    }
    return errno;
}

// source line 50
unsafe extern "C" fn hdd_sysfs_get_green_tx_param(mut adapter: *mut hdd_adapter, mut id: u32, mut id_string: *const u8) -> i32 {
    let mut value: i32 = wma_cli_get_command((((*((*(adapter)).deflink)).vdev_id) as i32), ((id) as i32), (7 as i32));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"%s %d\0".as_ptr()) as *const u8), id_string, value);
    return value;
}

// source line 67
unsafe extern "C" fn __hdd_sysfs_gtx_bw_mask_store(mut net_dev: *mut net_device, mut buf: *const u8, mut count: u64) -> i64 {
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((net_dev) as *const net_device))) as *mut hdd_adapter);
    let mut buf_local: [u8; 33] = core::mem::zeroed::<[u8; 33]>();
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut sptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut value: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    if (__hdd_validate_adapter(adapter, ((b"__hdd_sysfs_gtx_bw_mask_store\0".as_ptr()) as *const u8))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    hdd_ctx = (*(adapter)).hdd_ctx;
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__hdd_sysfs_gtx_bw_mask_store\0".as_ptr()) as *const u8));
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
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid input\0".as_ptr()) as *const u8), ((b"__hdd_sysfs_gtx_bw_mask_store\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((ret) as i64);
    }
    sptr = (((&raw mut (buf_local))) as *mut u8);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"gtx_bw_mask: count %zu buf_local:(%s) net_devname %s\0".as_ptr()) as *const u8), count, (((&raw mut (buf_local))) as *mut u8), (((&raw mut (*(net_dev)).name)) as *mut u8));
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (value))) as *mut u32))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    ret = hdd_sysfs_set_green_tx_param(adapter, (((7 as i32)) as u32), ((b"wmi_vdev_param_gtx_bw_mask\0".as_ptr()) as *const u8), ((value) as i32));
    if (ret) != 0 {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to set green tx BW Mask: %d\0".as_ptr()) as *const u8), ((b"__hdd_sysfs_gtx_bw_mask_store\0".as_ptr()) as *const u8), ret);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((ret) as i64);
    }
    return ((count) as i64);
}

// source line 120
unsafe extern "C" fn hdd_sysfs_gtx_bw_mask_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut net_dev: *mut net_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1536 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut net_device) };
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut errno_size: i64 = ((__osif_vdev_sync_op_start(net_dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"hdd_sysfs_gtx_bw_mask_store\0".as_ptr()) as *const u8))) as i64);
    if (errno_size) != 0 {
        return errno_size;
    }
    errno_size = __hdd_sysfs_gtx_bw_mask_store(net_dev, buf, count);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"hdd_sysfs_gtx_bw_mask_store\0".as_ptr()) as *const u8));
    return errno_size;
}

// source line 140
unsafe extern "C" fn __hdd_sysfs_gtx_bw_mask_show(mut net_dev: *mut net_device, mut buf: *mut u8) -> i64 {
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((net_dev) as *const net_device))) as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut ret: i32 = 0 as i32;
    let mut value: i32 = 0 as i32;
    if (__hdd_validate_adapter(adapter, ((b"__hdd_sysfs_gtx_bw_mask_show\0".as_ptr()) as *const u8))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    hdd_ctx = (*(adapter)).hdd_ctx;
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__hdd_sysfs_gtx_bw_mask_show\0".as_ptr()) as *const u8));
    if ((ret) != ((0 as i32))) {
        return ((ret) as i64);
    }
    if (!(wlan_hdd_validate_modules_state(hdd_ctx))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    value = hdd_sysfs_get_green_tx_param(adapter, (((7 as i32)) as u32), ((b"wmi_vdev_param_gtx_bw_mask\0".as_ptr()) as *const u8));
    if ((value) < ((0 as i32))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get green tx BW Mask\0".as_ptr()) as *const u8), ((b"__hdd_sysfs_gtx_bw_mask_show\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    return ((scnprintf(buf, (4096 as u64), ((b"%d\0".as_ptr()) as *const u8), value)) as i64);
}

// source line 168
unsafe extern "C" fn hdd_sysfs_gtx_bw_mask_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut net_dev: *mut net_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1536 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut net_device) };
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut errno_size: i64 = ((__osif_vdev_sync_op_start(net_dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"hdd_sysfs_gtx_bw_mask_show\0".as_ptr()) as *const u8))) as i64);
    if (errno_size) != 0 {
        return errno_size;
    }
    errno_size = __hdd_sysfs_gtx_bw_mask_show(net_dev, buf);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"hdd_sysfs_gtx_bw_mask_show\0".as_ptr()) as *const u8));
    return errno_size;
}

// source line 190
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_gtx_bw_mask_create(mut adapter: *mut hdd_adapter) -> i32 {
    let mut error: i32 = device_create_file((((&raw mut (*((*(adapter)).dev)).dev)) as *mut device), (((((&raw mut (dev_attr_gtx_bw_mask))) as *mut device_attribute)) as *const device_attribute));
    if (error) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not create gtx_bw_mask sysfs file\0".as_ptr()) as *const u8), ((b"hdd_sysfs_gtx_bw_mask_create\0".as_ptr()) as *const u8));
    }
    return error;
}

// source line 202
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_gtx_bw_mask_destroy(mut adapter: *mut hdd_adapter) {
    device_remove_file((((&raw mut (*((*(adapter)).dev)).dev)) as *mut device), (((((&raw mut (dev_attr_gtx_bw_mask))) as *mut device_attribute)) as *const device_attribute));
}

