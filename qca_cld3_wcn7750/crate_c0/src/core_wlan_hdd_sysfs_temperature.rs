// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_sysfs_temperature
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_sysfs_temperature.c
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
    pub static mut dev_attr_temperature: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"temperature\0".as_ptr()) as *const u8);
__init.attr.mode = (((288 as i32)) as u16);
__init.show = Some(hdd_sysfs_temperature_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
}
use __globals::dev_attr_temperature;

// source line 30
unsafe extern "C" fn __hdd_sysfs_temperature_show(mut net_dev: *mut net_device, mut buf: *mut u8) -> i64 {
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((net_dev) as *const net_device))) as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut value: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    if (__hdd_validate_adapter(adapter, ((b"__hdd_sysfs_temperature_show\0".as_ptr()) as *const u8))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    hdd_ctx = (*(adapter)).hdd_ctx;
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__hdd_sysfs_temperature_show\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    if (!(wlan_hdd_validate_modules_state(hdd_ctx))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"SYSFS_GET_TEMPERATURE\0".as_ptr()) as *const u8));
    ret = wlan_hdd_get_temperature(adapter, (((&raw mut (value))) as *mut i32));
    if (ret) != 0 {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: GET_TEMP failed: %d\0".as_ptr()) as *const u8), ((b"__hdd_sysfs_temperature_show\0".as_ptr()) as *const u8), ret);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((ret) as i64);
    }
    return ((scnprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), value)) as i64);
}

// source line 60
unsafe extern "C" fn hdd_sysfs_temperature_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut net_dev: *mut net_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1536 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut net_device) };
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut err_size: i64 = ((__osif_vdev_sync_op_start(net_dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"hdd_sysfs_temperature_show\0".as_ptr()) as *const u8))) as i64);
    if (err_size) != 0 {
        return err_size;
    }
    err_size = __hdd_sysfs_temperature_show(net_dev, buf);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"hdd_sysfs_temperature_show\0".as_ptr()) as *const u8));
    return err_size;
}

// source line 82
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_temperature_create(mut adapter: *mut hdd_adapter) -> i32 {
    let mut error: i32 = device_create_file((((&raw mut (*((*(adapter)).dev)).dev)) as *mut device), (((((&raw mut (dev_attr_temperature))) as *mut device_attribute)) as *const device_attribute));
    if (error) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not create temperature sysfs file\0".as_ptr()) as *const u8), ((b"hdd_sysfs_temperature_create\0".as_ptr()) as *const u8));
    }
    return error;
}

// source line 94
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_temperature_destroy(mut adapter: *mut hdd_adapter) {
    device_remove_file((((&raw mut (*((*(adapter)).dev)).dev)) as *mut device), (((((&raw mut (dev_attr_temperature))) as *mut device_attribute)) as *const device_attribute));
}

