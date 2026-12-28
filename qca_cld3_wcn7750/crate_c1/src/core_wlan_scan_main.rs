// ===========================================================================
// LAYER 1: Module Core Logic — wlan_scan_main
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/core/src/wlan_scan_main.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 28
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_psoc_created_notification(mut psoc: *mut wlan_objmgr_psoc, mut arg_list: *mut core::ffi::c_void) -> u32 {
    let mut scan_obj: *mut wlan_scan_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_obj);
    let mut status: u32 = (0 as u32);
    scan_obj = ((__qdf_mem_malloc((23968u64), ((b"wlan_scan_psoc_created_notification\0".as_ptr()) as *const u8), (((34 as i32)) as u32))) as *mut wlan_scan_obj);
    if (!(!(scan_obj).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate memory\0".as_ptr()) as *const u8), ((b"wlan_scan_psoc_created_notification\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    status = wlan_objmgr_psoc_component_obj_attach(psoc, (((3 as i32)) as u32), ((scan_obj) as *mut core::ffi::c_void), (0 as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to attach psoc scan component\0".as_ptr()) as *const u8), ((b"wlan_scan_psoc_created_notification\0".as_ptr()) as *const u8));
    } else {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"Scan object attach to psoc successful\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 52
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_psoc_destroyed_notification(mut psoc: *mut wlan_objmgr_psoc, mut arg_list: *mut core::ffi::c_void) -> u32 {
    let mut scan_obj: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut status: u32 = (0 as u32);
    scan_obj = wlan_objmgr_psoc_get_comp_private_obj(psoc, (((3 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to detach scan in psoc ctx\0".as_ptr()) as *const u8), ((b"wlan_scan_psoc_destroyed_notification\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = wlan_objmgr_psoc_component_obj_detach(psoc, (((3 as i32)) as u32), scan_obj);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to detach psoc scan component\0".as_ptr()) as *const u8), ((b"wlan_scan_psoc_destroyed_notification\0".as_ptr()) as *const u8));
    }
    __qdf_mem_free(scan_obj);
    return status;
}

// source line 77
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_vdev_created_notification(mut vdev: *mut wlan_objmgr_vdev, mut arg_list: *mut core::ffi::c_void) -> u32 {
    let mut scan_vdev_obj: *mut scan_vdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_vdev_obj);
    let mut status: u32 = (0 as u32);
    scan_vdev_obj = ((qdf_mem_malloc_atomic_fl((12u64), ((b"wlan_scan_vdev_created_notification\0".as_ptr()) as *const u8), (((83 as i32)) as u32))) as *mut scan_vdev_obj);
    if (!(!(scan_vdev_obj).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate memory\0".as_ptr()) as *const u8), ((b"wlan_scan_vdev_created_notification\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    status = wlan_objmgr_vdev_component_obj_attach(vdev, (((3 as i32)) as u32), ((scan_vdev_obj) as *mut core::ffi::c_void), (0 as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to attach vdev scan component\0".as_ptr()) as *const u8), ((b"wlan_scan_vdev_created_notification\0".as_ptr()) as *const u8));
        __qdf_mem_free(((scan_vdev_obj) as *mut core::ffi::c_void));
    } else {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"vdev scan object attach successful\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 103
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_vdev_destroyed_notification(mut vdev: *mut wlan_objmgr_vdev, mut arg_list: *mut core::ffi::c_void) -> u32 {
    let mut scan_vdev_obj: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut status: u32 = (0 as u32);
    scan_vdev_obj = wlan_objmgr_vdev_get_comp_private_obj(vdev, (((3 as i32)) as u32));
    if (!(!(scan_vdev_obj).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to detach scan in vdev ctx\0".as_ptr()) as *const u8), ((b"wlan_scan_vdev_destroyed_notification\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = wlan_objmgr_vdev_component_obj_detach(vdev, (((3 as i32)) as u32), scan_vdev_obj);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to detach vdev scan component\0".as_ptr()) as *const u8), ((b"wlan_scan_vdev_destroyed_notification\0".as_ptr()) as *const u8));
    }
    __qdf_mem_free(scan_vdev_obj);
    return status;
}

// source line 129
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_scan_get_cached_scan_report_fw_cap(mut pdev: *mut wlan_objmgr_pdev) -> bool {
    return tgt_scan_get_cached_scan_report_fw_cap(pdev);
}

// source line 134
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_scan_request_cached_scan_report(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    return tgt_scan_request_cached_scan_report(pdev);
}

// source line 139
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_scan_cached_scan_report_ev_handler(mut pdev: *mut wlan_objmgr_pdev, mut cached_scan_report: *mut core::ffi::c_void) -> u32 {
    wlan_scan_cached_scan_report_ev_handler(pdev, cached_scan_report);
    return (0 as u32);
}

