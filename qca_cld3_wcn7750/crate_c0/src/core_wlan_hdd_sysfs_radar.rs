// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_sysfs_radar
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_sysfs_radar.c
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
    pub static mut dev_attr_radar: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"radar\0".as_ptr()) as *const u8);
__init.attr.mode = (((144 as i32)) as u16);
__init.show = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *mut u8) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init.store = Some(hdd_sysfs_radar_store);
__init } };
}
use __globals::dev_attr_radar;

// source line 31
unsafe extern "C" fn __hdd_sysfs_radar_store(mut net_dev: *mut net_device, mut buf: *const u8, mut count: u64) -> i64 {
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((net_dev) as *const net_device))) as *mut hdd_adapter);
    let mut ap_ctx: *mut hdd_ap_ctx = (((&raw mut ((*((*(adapter)).deflink)).session).ap)) as *mut hdd_ap_ctx);
    let mut buf_local: [u8; 33] = core::mem::zeroed::<[u8; 33]>();
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut radar: radar_found_info = core::mem::zeroed::<radar_found_info>();
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut sptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut set_value: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    if (__hdd_validate_adapter(adapter, ((b"__hdd_sysfs_radar_store\0".as_ptr()) as *const u8))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    hdd_ctx = (*(adapter)).hdd_ctx;
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__hdd_sysfs_radar_store\0".as_ptr()) as *const u8));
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
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid input\0".as_ptr()) as *const u8), ((b"__hdd_sysfs_radar_store\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((ret) as i64);
    }
    sptr = (((&raw mut (buf_local))) as *mut u8);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"set_radar: count %zu buf_local:(%s) net_devname %s\0".as_ptr()) as *const u8), count, (((&raw mut (buf_local))) as *mut u8), (((&raw mut (*(net_dev)).name)) as *mut u8));
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou32(((token) as *const u8), (0 as u32), (((((&raw mut (set_value))) as *mut i32)) as *mut u32))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Set QCASAP_SET_RADAR_CMD val %d\0".as_ptr()) as *const u8), set_value);
    pdev = (*(hdd_ctx)).pdev;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null pdev\0".as_ptr()) as *const u8), ((b"__hdd_sysfs_radar_store\0".as_ptr()) as *const u8));
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    qdf_mem_zero((((((&raw mut (radar))) as *mut radar_found_info)) as *mut core::ffi::c_void), (((48u64)) as u32));
    if ((policy_mgr_get_dfs_beaconing_session_id((*(hdd_ctx)).psoc)) != ((((255 as i32)) as u32))) {
        tgt_dfs_process_radar_ind(pdev, (((&raw mut (radar))) as *mut radar_found_info));
    } else {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Ignore set radar, op ch_freq(%d) is not dfs\0".as_ptr()) as *const u8), (*(ap_ctx)).operating_chan_freq);
    }
    return ((count) as i64);
}

// source line 94
unsafe extern "C" fn hdd_sysfs_radar_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut net_dev: *mut net_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1536 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut net_device) };
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut errno_size: i64 = ((__osif_vdev_sync_op_start(net_dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"hdd_sysfs_radar_store\0".as_ptr()) as *const u8))) as i64);
    if (errno_size) != 0 {
        return errno_size;
    }
    errno_size = __hdd_sysfs_radar_store(net_dev, buf, count);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"hdd_sysfs_radar_store\0".as_ptr()) as *const u8));
    return errno_size;
}

// source line 116
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_radar_create(mut adapter: *mut hdd_adapter) -> i32 {
    let mut error: i32 = device_create_file((((&raw mut (*((*(adapter)).dev)).dev)) as *mut device), (((((&raw mut (dev_attr_radar))) as *mut device_attribute)) as *const device_attribute));
    if (error) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not create radar sysfs file\0".as_ptr()) as *const u8), ((b"hdd_sysfs_radar_create\0".as_ptr()) as *const u8));
    }
    return error;
}

// source line 127
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_radar_destroy(mut adapter: *mut hdd_adapter) {
    device_remove_file((((&raw mut (*((*(adapter)).dev)).dev)) as *mut device), (((((&raw mut (dev_attr_radar))) as *mut device_attribute)) as *const device_attribute));
}

