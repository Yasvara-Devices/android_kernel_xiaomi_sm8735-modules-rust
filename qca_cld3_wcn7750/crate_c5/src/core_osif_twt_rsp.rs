// ===========================================================================
// LAYER 1: Module Core Logic — osif_twt_rsp
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/twt/src/osif_twt_rsp.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 36
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_twt_enable_complete_cb(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut twt_enable_complete_event_param, mut context: *mut core::ffi::c_void) -> u32 {
    let mut twt_en_priv: *mut twt_en_dis_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_en_dis_priv);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"osif_twt_enable_complete_cb\0".as_ptr()) as *const u8));
    request = osif_request_get(context);
    if (!(!(request).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: obsolete request\0".as_ptr()) as *const u8), ((b"osif_twt_enable_complete_cb\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    twt_en_priv = ((osif_request_priv(request)) as *mut twt_en_dis_priv);
    if (!(!(twt_en_priv).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: obsolete twt_en_priv\0".as_ptr()) as *const u8), ((b"osif_twt_enable_complete_cb\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(twt_en_priv)).pdev_id = (*(event)).pdev_id;
    (*(twt_en_priv)).status = (*(event)).status;
    osif_request_complete(request);
    osif_request_put(request);
    return (0 as u32);
}

// source line 73
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_twt_disable_complete_cb(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut twt_disable_complete_event_param, mut context: *mut core::ffi::c_void) -> u32 {
    let mut twt_en_priv: *mut twt_en_dis_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_en_dis_priv);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"osif_handle_twt_disable_complete\0".as_ptr()) as *const u8));
    request = osif_request_get(context);
    if (!(!(request).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: obsolete request\0".as_ptr()) as *const u8), ((b"osif_twt_disable_complete_cb\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    twt_en_priv = ((osif_request_priv(request)) as *mut twt_en_dis_priv);
    if (!(!(twt_en_priv).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: obsolete twt_en_priv\0".as_ptr()) as *const u8), ((b"osif_twt_disable_complete_cb\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(twt_en_priv)).pdev_id = (*(event)).pdev_id;
    (*(twt_en_priv)).status = (*(event)).status;
    osif_request_complete(request);
    osif_request_put(request);
    return (0 as u32);
}

