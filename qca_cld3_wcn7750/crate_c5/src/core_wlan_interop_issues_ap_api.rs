// ===========================================================================
// LAYER 1: Module Core Logic — wlan_interop_issues_ap_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/interop_issues_ap/core/src/wlan_interop_issues_ap_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 37
unsafe extern "C" fn interop_issues_ap_psoc_obj_created_notification(mut psoc: *mut wlan_objmgr_psoc, mut arg_list: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut interop_issues_ap_obj: *mut interop_issues_ap_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut interop_issues_ap_psoc_priv_obj);
    '__lbl_interop_issues_ap_psoc_attach_failed: {
        status = (0 as u32);
        interop_issues_ap_obj = ((__qdf_mem_malloc((40u64), ((b"interop_issues_ap_psoc_obj_created_notification\0".as_ptr()) as *const u8), (((43 as i32)) as u32))) as *mut interop_issues_ap_psoc_priv_obj);
        if (!(!(interop_issues_ap_obj).is_null())) {
            return (((2 as i32)) as u32);
        }
        qdf_spinlock_create((((&raw mut (*(interop_issues_ap_obj)).lock)) as *mut qdf_spinlock), ((b"interop_issues_ap_psoc_obj_created_notification\0".as_ptr()) as *const u8), (47 as i32));
        status = wlan_objmgr_psoc_component_obj_attach(psoc, (((31 as i32)) as u32), ((interop_issues_ap_obj) as *mut core::ffi::c_void), (0 as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((108 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: obj attach with psoc failed\0".as_ptr()) as *const u8), ((b"interop_issues_ap_psoc_obj_created_notification\0".as_ptr()) as *const u8));
            break '__lbl_interop_issues_ap_psoc_attach_failed;
        }
        target_if_interop_issues_ap_register_tx_ops(psoc, (((&raw mut (*(interop_issues_ap_obj)).tx_ops)) as *mut wlan_interop_issues_ap_tx_ops));
        return (0 as u32);
    } // label: interop_issues_ap_psoc_attach_failed
    qdf_spinlock_destroy((((&raw mut (*(interop_issues_ap_obj)).lock)) as *mut qdf_spinlock));
    __qdf_mem_free(((interop_issues_ap_obj) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 79
unsafe extern "C" fn interop_issues_ap_psoc_obj_destroyed_notification(mut psoc: *mut wlan_objmgr_psoc, mut arg_list: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut interop_issues_ap_obj: *mut interop_issues_ap_psoc_priv_obj = interop_issues_ap_get_psoc_priv_obj(psoc);
    if (!(!(interop_issues_ap_obj).is_null())) {
        qdf_trace_msg((((108 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: interop_issues_ap_obj is NULL\0".as_ptr()) as *const u8), ((b"interop_issues_ap_psoc_obj_destroyed_notification\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    target_if_interop_issues_ap_unregister_tx_ops(psoc, (((&raw mut (*(interop_issues_ap_obj)).tx_ops)) as *mut wlan_interop_issues_ap_tx_ops));
    status = wlan_objmgr_psoc_component_obj_detach(psoc, (((31 as i32)) as u32), ((interop_issues_ap_obj) as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((108 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: interop_issues_ap_obj detach failed\0".as_ptr()) as *const u8), ((b"interop_issues_ap_psoc_obj_destroyed_notification\0".as_ptr()) as *const u8));
    }
    qdf_spinlock_destroy((((&raw mut (*(interop_issues_ap_obj)).lock)) as *mut qdf_spinlock));
    __qdf_mem_free(((interop_issues_ap_obj) as *mut core::ffi::c_void));
    return status;
}

// source line 106
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_interop_issues_ap_psoc_enable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return target_if_interop_issues_ap_register_event_handler(psoc);
}

// source line 111
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_interop_issues_ap_psoc_disable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return target_if_interop_issues_ap_unregister_event_handler(psoc);
}

// source line 116
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_interop_issues_ap_init() -> u32 {
    let mut status: u32 = wlan_objmgr_register_psoc_create_handler((((31 as i32)) as u32), Some(interop_issues_ap_psoc_obj_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((108 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: register create handler failed\0".as_ptr()) as *const u8), ((b"wlan_interop_issues_ap_init\0".as_ptr()) as *const u8));
        return status;
    }
    status = wlan_objmgr_register_psoc_destroy_handler((((31 as i32)) as u32), Some(interop_issues_ap_psoc_obj_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((108 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: register destroy handler failed\0".as_ptr()) as *const u8), ((b"wlan_interop_issues_ap_init\0".as_ptr()) as *const u8));
        status = wlan_objmgr_unregister_psoc_create_handler((((31 as i32)) as u32), Some(interop_issues_ap_psoc_obj_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
    return status;
}

// source line 146
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_interop_issues_ap_deinit() -> u32 {
    let mut ret: u32 = (0 as u32);
    let mut status: u32 = 0 as u32;
    status = wlan_objmgr_unregister_psoc_destroy_handler((((31 as i32)) as u32), Some(interop_issues_ap_psoc_obj_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((108 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unregister destroy handler failed\0".as_ptr()) as *const u8), ((b"wlan_interop_issues_ap_deinit\0".as_ptr()) as *const u8));
        ret = status;
    }
    status = wlan_objmgr_unregister_psoc_create_handler((((31 as i32)) as u32), Some(interop_issues_ap_psoc_obj_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((108 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unregister create handler failed\0".as_ptr()) as *const u8), ((b"wlan_interop_issues_ap_deinit\0".as_ptr()) as *const u8));
        ret = status;
    }
    return ret;
}

