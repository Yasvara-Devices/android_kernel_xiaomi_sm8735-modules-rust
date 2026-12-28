// ===========================================================================
// LAYER 1: Module Core Logic — wlan_qmi_main
// Source: qcom/opensource/wlan/qcacld-3.0/components/qmi/core/src/wlan_qmi_main.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 28
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qmi_psoc_obj_create_notification(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut qmi_ctx: *mut wlan_qmi_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_qmi_psoc_context);
    let mut status: u32 = 0 as u32;
    qmi_ctx = ((__qdf_mem_malloc((56u64), ((b"qmi_psoc_obj_create_notification\0".as_ptr()) as *const u8), (((33 as i32)) as u32))) as *mut wlan_qmi_psoc_context);
    if (!(!(qmi_ctx).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(qmi_ctx)).psoc = psoc;
    status = wlan_objmgr_psoc_component_obj_attach(psoc, (((49 as i32)) as u32), ((qmi_ctx) as *mut core::ffi::c_void), (0 as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((157 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to attach psoc QMI component obj\0".as_ptr()) as *const u8), ((b"qmi_psoc_obj_create_notification\0".as_ptr()) as *const u8));
        __qdf_mem_free(((qmi_ctx) as *mut core::ffi::c_void));
        return status;
    }
    return status;
}

// source line 52
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qmi_psoc_obj_destroy_notification(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut qmi_ctx: *mut wlan_qmi_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_qmi_psoc_context);
    let mut status: u32 = 0 as u32;
    qmi_ctx = qmi_psoc_get_priv(psoc);
    if (!(!(qmi_ctx).is_null())) {
        qdf_trace_msg((((157 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc priv is NULL\0".as_ptr()) as *const u8), ((b"qmi_psoc_obj_destroy_notification\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = wlan_objmgr_psoc_component_obj_detach(psoc, (((49 as i32)) as u32), ((qmi_ctx) as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((157 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to detach psoc QMI component obj\0".as_ptr()) as *const u8), ((b"qmi_psoc_obj_destroy_notification\0".as_ptr()) as *const u8));
    }
    __qdf_mem_free(((qmi_ctx) as *mut core::ffi::c_void));
    return status;
}

