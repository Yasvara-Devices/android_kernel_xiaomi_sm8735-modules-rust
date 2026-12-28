// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_sysfs_tdls_peers
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_sysfs_tdls_peers.c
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
    pub static mut dev_attr_tdls_peers: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"tdls_peers\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(show_tdls_all_peers);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
}
use __globals::dev_attr_tdls_peers;

// source line 36
unsafe extern "C" fn __show_tdls_all_peers(mut net_dev: *mut net_device, mut buf: *mut u8) -> i32 {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut ret_val: i32 = 0 as i32;
    '__lbl_exit: {
        adapter = ((netdev_priv(((net_dev) as *const net_device))) as *mut hdd_adapter);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(net_dev)).name)) as *mut u8));
        ret_val = scnprintf(buf, (4096 as u64), ((b"%s     getTdlsPeers:\0".as_ptr()) as *const u8), (((&raw mut (*(net_dev)).name)) as *mut u8));
        if (__hdd_validate_adapter(adapter, ((b"__show_tdls_all_peers\0".as_ptr()) as *const u8))) != 0 {
            { let __old = ret_val; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((ret_val) as isize), (((4096 as u64)).wrapping_sub(((ret_val) as u64))), ((b"\nHDD adapter is not valid\n\0".as_ptr()) as *const u8))); ret_val = __nv; __nv };
            break '__lbl_exit;
        }
        hdd_ctx = (*(adapter)).hdd_ctx;
        if (((0 as i32)) != (__wlan_hdd_validate_context(hdd_ctx, ((b"__show_tdls_all_peers\0".as_ptr()) as *const u8)))) {
            { let __old = ret_val; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((ret_val) as isize), (((4096 as u64)).wrapping_sub(((ret_val) as u64))), ((b"\nHDD context is not valid\n\0".as_ptr()) as *const u8))); ret_val = __nv; __nv };
            break '__lbl_exit;
        }
        if (((((0 as u32)) != ((*(adapter)).device_mode))) && ((((((2 as i32)) as u32)) != ((*(adapter)).device_mode)))) {
            { let __old = ret_val; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((ret_val) as isize), (((4096 as u64)).wrapping_sub(((ret_val) as u64))), ((b"\nNo TDLS support for this adapter\n\0".as_ptr()) as *const u8))); ret_val = __nv; __nv };
            break '__lbl_exit;
        }
        vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((87 as i32)) as u32), ((b"__show_tdls_all_peers\0".as_ptr()) as *const u8));
        if (!(!(vdev).is_null())) {
            { let __old = ret_val; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((ret_val) as isize), (((4096 as u64)).wrapping_sub(((ret_val) as u64))), ((b"\nVDEV is NULL\n\0".as_ptr()) as *const u8))); ret_val = __nv; __nv };
            break '__lbl_exit;
        }
        { let __old = ret_val; let __nv = __old.wrapping_add(wlan_cfg80211_tdls_get_all_peers(vdev, (buf).wrapping_offset((ret_val) as isize), (((((4096 as u64)).wrapping_sub(((ret_val) as u64)))) as i32))); ret_val = __nv; __nv };
        __hdd_objmgr_put_vdev_by_user(vdev, (((87 as i32)) as u32), ((b"__show_tdls_all_peers\0".as_ptr()) as *const u8));
    } // label: exit
    if (((((4096 as u64)).wrapping_sub(((ret_val) as u64)))) > ((0 as u64))) {
        { let __old = ret_val; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((ret_val) as isize), (((4096 as u64)).wrapping_sub(((ret_val) as u64))), ((b"\n\0".as_ptr()) as *const u8))); ret_val = __nv; __nv };
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return ret_val;
    0 as i32
}

// source line 86
unsafe extern "C" fn show_tdls_all_peers(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut net_dev: *mut net_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1536 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut net_device) };
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut err_size: i64 = ((__osif_vdev_sync_op_start(net_dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"show_tdls_all_peers\0".as_ptr()) as *const u8))) as i64);
    if (err_size) != 0 {
        return err_size;
    }
    err_size = ((__show_tdls_all_peers(net_dev, buf)) as i64);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"show_tdls_all_peers\0".as_ptr()) as *const u8));
    return err_size;
}

// source line 106
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_tdls_peers_interface_create(mut adapter: *mut hdd_adapter) {
    let mut error: i32 = device_create_file((((&raw mut (*((*(adapter)).dev)).dev)) as *mut device), (((((&raw mut (dev_attr_tdls_peers))) as *mut device_attribute)) as *const device_attribute));
    if (error) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not create tdls_peers sysfs file\0".as_ptr()) as *const u8), ((b"hdd_sysfs_tdls_peers_interface_create\0".as_ptr()) as *const u8));
    }
}

// source line 116
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_tdls_peers_interface_destroy(mut adapter: *mut hdd_adapter) {
    device_remove_file((((&raw mut (*((*(adapter)).dev)).dev)) as *mut device), (((((&raw mut (dev_attr_tdls_peers))) as *mut device_attribute)) as *const device_attribute));
}

