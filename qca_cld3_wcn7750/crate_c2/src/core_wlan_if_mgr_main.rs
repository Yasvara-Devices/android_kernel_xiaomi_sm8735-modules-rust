// ===========================================================================
// LAYER 1: Module Core Logic — wlan_if_mgr_main
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/interface_mgr/src/wlan_if_mgr_main.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 23
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_if_mgr_init() -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_fail_create_psoc: {
        '__lbl_fail_psoc_destroy: {
            status = wlan_objmgr_register_psoc_create_handler((((38 as i32)) as u32), Some(wlan_if_mgr_psoc_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((120 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register psoc create handler\0".as_ptr()) as *const u8), ((b"wlan_if_mgr_init\0".as_ptr()) as *const u8));
                break '__lbl_fail_create_psoc;
            }
            status = wlan_objmgr_register_psoc_destroy_handler((((38 as i32)) as u32), Some(wlan_if_mgr_psoc_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((120 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to create psoc delete handler\0".as_ptr()) as *const u8), ((b"wlan_if_mgr_init\0".as_ptr()) as *const u8));
                break '__lbl_fail_psoc_destroy;
            }
            __qdf_trace_noop((((120 as i32)) as u32), ((b"interface mgr psoc create and delete handler registered with objmgr\0".as_ptr()) as *const u8));
            return status;
        } // label: fail_psoc_destroy
        wlan_objmgr_unregister_psoc_create_handler((((38 as i32)) as u32), Some(wlan_if_mgr_psoc_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    } // label: fail_create_psoc
    return status;
    0 as u32
}

// source line 52
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_if_mgr_deinit() -> u32 {
    let mut status: u32 = wlan_objmgr_unregister_psoc_create_handler((((38 as i32)) as u32), Some(wlan_if_mgr_psoc_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((120 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to deregister psoc create handler\0".as_ptr()) as *const u8), ((b"wlan_if_mgr_deinit\0".as_ptr()) as *const u8));
    }
    status = wlan_objmgr_unregister_psoc_destroy_handler((((38 as i32)) as u32), Some(wlan_if_mgr_psoc_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((120 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to deregister psoc delete handler\0".as_ptr()) as *const u8), ((b"wlan_if_mgr_deinit\0".as_ptr()) as *const u8));
    }
    __qdf_trace_noop((((120 as i32)) as u32), ((b"interface mgr psoc create and delete handler deregistered with objmgr\0".as_ptr()) as *const u8));
    return status;
}

// source line 73
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_if_mgr_psoc_created_notification(mut psoc: *mut wlan_objmgr_psoc, mut arg_list: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = (0 as u32);
    return status;
}

// source line 82
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_if_mgr_psoc_destroyed_notification(mut psoc: *mut wlan_objmgr_psoc, mut arg_list: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = (0 as u32);
    return status;
}

