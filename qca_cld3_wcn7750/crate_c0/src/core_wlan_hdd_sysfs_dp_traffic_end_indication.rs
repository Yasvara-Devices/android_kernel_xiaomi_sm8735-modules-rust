// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_sysfs_dp_traffic_end_indication
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_sysfs_dp_traffic_end_indication.c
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
    pub static mut dev_attr_dp_traffic_end_indication: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"dp_traffic_end_indication\0".as_ptr()) as *const u8);
__init.attr.mode = (((432 as i32)) as u16);
__init.show = Some(hdd_sysfs_dp_traffic_end_indication_show);
__init.store = Some(hdd_sysfs_dp_traffic_end_indication_store);
__init } };
}
use __globals::dev_attr_dp_traffic_end_indication;

// source line 32
unsafe extern "C" fn __hdd_sysfs_dp_traffic_end_indication_show(mut net_dev: *mut net_device, mut buf: *mut u8) -> i64 {
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((net_dev) as *const net_device))) as *mut hdd_adapter);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut info: dp_traffic_end_indication = { let mut __init: dp_traffic_end_indication = core::mem::zeroed();
__init.enabled = ((0 as i32)) != 0;
__init };
    let mut status: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    if (__hdd_validate_adapter(adapter, ((b"__hdd_sysfs_dp_traffic_end_indication_show\0".as_ptr()) as *const u8))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    ret = __wlan_hdd_validate_context((*(adapter)).hdd_ctx, ((b"__hdd_sysfs_dp_traffic_end_indication_show\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    if (!(wlan_hdd_validate_modules_state((*(adapter)).hdd_ctx))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((97 as i32)) as u32), ((b"__hdd_sysfs_dp_traffic_end_indication_show\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    status = ucfg_dp_traffic_end_indication_get(vdev, (((&raw mut (info))) as *mut dp_traffic_end_indication));
    __hdd_objmgr_put_vdev_by_user(vdev, (((97 as i32)) as u32), ((b"__hdd_sysfs_dp_traffic_end_indication_show\0".as_ptr()) as *const u8));
    if (!((((0 as u32)) == (status)))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev_id:%u traffic end indication:%u defdscp:%u spldscp:%u\0".as_ptr()) as *const u8), (((*((*(adapter)).deflink)).vdev_id) as i32), (((info).enabled) as i32), (((info).def_dscp) as i32), (((info).spl_dscp) as i32));
    ret = scnprintf(buf, (4096 as u64), ((b"%u %u %u\n\0".as_ptr()) as *const u8), (((info).enabled) as i32), (((info).def_dscp) as i32), (((info).def_dscp) as i32));
    return ((ret) as i64);
}

// source line 71
unsafe extern "C" fn hdd_sysfs_dp_traffic_end_indication_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut net_dev: *mut net_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1536 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut net_device) };
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut err_size: i64 = ((__osif_vdev_sync_op_start(net_dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"hdd_sysfs_dp_traffic_end_indication_show\0".as_ptr()) as *const u8))) as i64);
    if (err_size) != 0 {
        return err_size;
    }
    err_size = __hdd_sysfs_dp_traffic_end_indication_show(net_dev, buf);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"hdd_sysfs_dp_traffic_end_indication_show\0".as_ptr()) as *const u8));
    return err_size;
}

// source line 91
unsafe extern "C" fn __hdd_sysfs_dp_traffic_end_indication_store(mut net_dev: *mut net_device, mut buf: *const u8, mut count: u64) -> i64 {
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((net_dev) as *const net_device))) as *mut hdd_adapter);
    let mut info: dp_traffic_end_indication = { let mut __init: dp_traffic_end_indication = core::mem::zeroed();
__init.enabled = ((0 as i32)) != 0;
__init };
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut buf_local: [u8; 33] = core::mem::zeroed::<[u8; 33]>();
    let mut sptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut value: u8 = 0 as u8;
    let mut defdscp: u8 = 0 as u8;
    let mut spldscp: u8 = 0 as u8;
    let mut ret: i32 = 0 as i32;
    if (__hdd_validate_adapter(adapter, ((b"__hdd_sysfs_dp_traffic_end_indication_store\0".as_ptr()) as *const u8))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    ret = __wlan_hdd_validate_context((*(adapter)).hdd_ctx, ((b"__hdd_sysfs_dp_traffic_end_indication_store\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    if (!(wlan_hdd_validate_modules_state((*(adapter)).hdd_ctx))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    ret = hdd_sysfs_validate_and_copy_buf((((&raw mut (buf_local))) as *mut u8), (33u64), buf, count);
    if (ret) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid input\0".as_ptr()) as *const u8), ((b"__hdd_sysfs_dp_traffic_end_indication_store\0".as_ptr()) as *const u8));
        return ((ret) as i64);
    }
    sptr = (((&raw mut (buf_local))) as *mut u8);
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou8(((token) as *const u8), (0 as u32), (((&raw mut (value))) as *mut u8))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou8(((token) as *const u8), (0 as u32), (((&raw mut (defdscp))) as *mut u8))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou8(((token) as *const u8), (0 as u32), (((&raw mut (spldscp))) as *mut u8))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((((((defdscp) as i32)) > ((63 as i32)))) || (((((spldscp) as i32)) > ((63 as i32))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid dscp value\0".as_ptr()) as *const u8), ((b"__hdd_sysfs_dp_traffic_end_indication_store\0".as_ptr()) as *const u8));
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((97 as i32)) as u32), ((b"__hdd_sysfs_dp_traffic_end_indication_store\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    (info).enabled = (!((!((value) != 0))));
    (*(adapter)).traffic_end_ind_en = (info).enabled;
    if (info).enabled {
        (info).def_dscp = defdscp;
        (info).spl_dscp = spldscp;
    } else {
        (info).def_dscp = (0 as u8);
        (info).spl_dscp = (0 as u8);
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev_id:%u traffic end indication:%u defdscp:%u spldscp:%u\0".as_ptr()) as *const u8), (((*((*(adapter)).deflink)).vdev_id) as i32), ((value) as i32), ((defdscp) as i32), ((spldscp) as i32));
    ucfg_dp_traffic_end_indication_set(vdev, info);
    wlan_objmgr_vdev_release_ref(vdev, (((97 as i32)) as u32));
    return ((count) as i64);
}

// source line 171
unsafe extern "C" fn hdd_sysfs_dp_traffic_end_indication_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut net_dev: *mut net_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1536 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut net_device) };
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut errno_size: i64 = ((__osif_vdev_sync_op_start(net_dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"hdd_sysfs_dp_traffic_end_indication_store\0".as_ptr()) as *const u8))) as i64);
    if (errno_size) != 0 {
        return errno_size;
    }
    errno_size = __hdd_sysfs_dp_traffic_end_indication_store(net_dev, buf, count);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"hdd_sysfs_dp_traffic_end_indication_store\0".as_ptr()) as *const u8));
    return errno_size;
}

// source line 195
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_dp_traffic_end_indication_create(mut adapter: *mut hdd_adapter) -> i32 {
    let mut error: i32 = device_create_file((((&raw mut (*((*(adapter)).dev)).dev)) as *mut device), (((((&raw mut (dev_attr_dp_traffic_end_indication))) as *mut device_attribute)) as *const device_attribute));
    if (error) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not create traffic_end_indication sysfs file\0".as_ptr()) as *const u8), ((b"hdd_sysfs_dp_traffic_end_indication_create\0".as_ptr()) as *const u8));
    }
    return error;
}

// source line 208
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_dp_traffic_end_indication_destroy(mut adapter: *mut hdd_adapter) {
    device_remove_file((((&raw mut (*((*(adapter)).dev)).dev)) as *mut device), (((((&raw mut (dev_attr_dp_traffic_end_indication))) as *mut device_attribute)) as *const device_attribute));
}

