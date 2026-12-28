// ===========================================================================
// LAYER 1: Module Core Logic — wlan_if_mgr_nan
// Source: qcom/opensource/wlan/qcacld-3.0/components/cmn_services/interface_mgr/src/wlan_if_mgr_nan.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 14
#[unsafe(no_mangle)]
pub unsafe extern "C" fn if_mgr_nan_post_enable(mut vdev: *mut wlan_objmgr_vdev, mut event_data: *mut if_mgr_event_data) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut status: u32 = 0 as u32;
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return (((16 as i32)) as u32);
    }
    status = ml_nlink_conn_change_notify(psoc, wlan_vdev_get_id(vdev), (((22 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_nlink_change_event));
    return (0 as u32);
}

// source line 33
#[unsafe(no_mangle)]
pub unsafe extern "C" fn if_mgr_nan_pre_enable(mut vdev: *mut wlan_objmgr_vdev, mut event_data: *mut if_mgr_event_data) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut status: u32 = 0 as u32;
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return (((16 as i32)) as u32);
    }
    status = ml_nlink_conn_change_notify(psoc, wlan_vdev_get_id(vdev), (((21 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_nlink_change_event));
    return (0 as u32);
}

// source line 52
#[unsafe(no_mangle)]
pub unsafe extern "C" fn if_mgr_nan_post_disable(mut vdev: *mut wlan_objmgr_vdev, mut event_data: *mut if_mgr_event_data) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut status: u32 = 0 as u32;
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return (((16 as i32)) as u32);
    }
    status = ml_nlink_conn_change_notify(psoc, wlan_vdev_get_id(vdev), (((23 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_nlink_change_event));
    return (0 as u32);
}

