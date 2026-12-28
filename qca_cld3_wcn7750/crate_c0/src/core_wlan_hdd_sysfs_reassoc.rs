// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_sysfs_reassoc
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_sysfs_reassoc.c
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
    pub static mut dev_attr_reassoc: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"reassoc\0".as_ptr()) as *const u8);
__init.attr.mode = (((144 as i32)) as u16);
__init.show = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *mut u8) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init.store = Some(wlan_hdd_store_reassoc_sysfs);
__init } };
}
use __globals::dev_attr_reassoc;

// source line 32
unsafe extern "C" fn __wlan_hdd_store_reassoc_sysfs(mut net_dev: *mut net_device, mut buf: *const u8, mut count: u64) -> i64 {
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((net_dev) as *const net_device))) as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    let mut operating_ch: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut target_bssid: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    if (__hdd_validate_adapter(adapter, ((b"__wlan_hdd_store_reassoc_sysfs\0".as_ptr()) as *const u8))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    hdd_ctx = (*(adapter)).hdd_ctx;
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_store_reassoc_sysfs\0".as_ptr()) as *const u8));
    if ((ret) != ((0 as i32))) {
        return ((ret) as i64);
    }
    if (!(wlan_hdd_validate_modules_state(hdd_ctx))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    mac_handle = (*(hdd_ctx)).mac_handle;
    operating_ch = wlan_get_operation_chan_freq((*((*(adapter)).deflink)).vdev);
    wlan_mlme_get_bssid_vdev_id((*(hdd_ctx)).pdev, (*((*(adapter)).deflink)).vdev_id, (((&raw mut (target_bssid))) as *mut qdf_mac_addr));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"reassoc: net_devname %s\0".as_ptr()) as *const u8), (((&raw mut (*(net_dev)).name)) as *mut u8));
    ucfg_wlan_cm_roam_invoke((*(hdd_ctx)).pdev, (*((*(adapter)).deflink)).vdev_id, (((&raw mut (target_bssid))) as *mut qdf_mac_addr), operating_ch, (((18 as i32)) as u32));
    return ((count) as i64);
}

// source line 64
unsafe extern "C" fn wlan_hdd_store_reassoc_sysfs(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut net_dev: *mut net_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1536 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut net_device) };
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut err_size: i64 = ((__osif_vdev_sync_op_start(net_dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_store_reassoc_sysfs\0".as_ptr()) as *const u8))) as i64);
    if (err_size) != 0 {
        return err_size;
    }
    err_size = __wlan_hdd_store_reassoc_sysfs(net_dev, buf, count);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_store_reassoc_sysfs\0".as_ptr()) as *const u8));
    return err_size;
}

// source line 86
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_reassoc_create(mut adapter: *mut hdd_adapter) -> i32 {
    let mut error: i32 = device_create_file((((&raw mut (*((*(adapter)).dev)).dev)) as *mut device), (((((&raw mut (dev_attr_reassoc))) as *mut device_attribute)) as *const device_attribute));
    if (error) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not create reassoc sysfs file\0".as_ptr()) as *const u8), ((b"hdd_sysfs_reassoc_create\0".as_ptr()) as *const u8));
    }
    return error;
}

// source line 97
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_reassoc_destroy(mut adapter: *mut hdd_adapter) {
    device_remove_file((((&raw mut (*((*(adapter)).dev)).dev)) as *mut device), (((((&raw mut (dev_attr_reassoc))) as *mut device_attribute)) as *const device_attribute));
}

