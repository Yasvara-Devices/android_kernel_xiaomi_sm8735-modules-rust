// ===========================================================================
// LAYER 1: Module Core Logic — osif_twt_req
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/twt/src/osif_twt_req.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 31
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_twt_requestor_enable(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut twt_enable_param) -> i32 {
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut ret: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    let mut twt_en_priv: *mut twt_en_dis_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_en_dis_priv);
    let mut context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((8u64)) as u32);
__init.timeout_ms = (((1000 as i32)) as u32);
__init } };
    '__lbl_cleanup: {
        request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
        if (!(!(request).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request allocation failure\0".as_ptr()) as *const u8), ((b"osif_twt_requestor_enable\0".as_ptr()) as *const u8));
            return ((12 as i32)).wrapping_neg();
        }
        context = osif_request_cookie(request);
        status = ucfg_twt_requestor_enable(psoc, req, context);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Failed to send TWT requestor enable command\0".as_ptr()) as *const u8), ((b"osif_twt_requestor_enable\0".as_ptr()) as *const u8));
            ret = qdf_status_to_os_return(status);
            break '__lbl_cleanup;
        }
        ret = osif_request_wait_for_response(request);
        if (ret) != 0 {
            qdf_trace_msg((((72 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: TWT Requestor Enable timedout ret:%d\0".as_ptr()) as *const u8), ((b"osif_twt_requestor_enable\0".as_ptr()) as *const u8), ret);
            ret = ((110 as i32)).wrapping_neg();
            break '__lbl_cleanup;
        }
        twt_en_priv = ((osif_request_priv(request)) as *mut twt_en_dis_priv);
        if (((((*(twt_en_priv)).status) != ((0 as u32)))) && ((((*(twt_en_priv)).status) != ((((1 as i32)) as u32))))) {
            ret = ((16 as i32)).wrapping_neg();
        }
    } // label: cleanup
    osif_request_put(request);
    return ret;
    0 as i32
}

// source line 74
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_twt_responder_enable(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut twt_enable_param) -> i32 {
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut ret: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    let mut twt_en_priv: *mut twt_en_dis_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_en_dis_priv);
    let mut context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((8u64)) as u32);
__init.timeout_ms = (((1000 as i32)) as u32);
__init } };
    '__lbl_cleanup: {
        request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
        if (!(!(request).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request allocation failure\0".as_ptr()) as *const u8), ((b"osif_twt_responder_enable\0".as_ptr()) as *const u8));
            return ((12 as i32)).wrapping_neg();
        }
        context = osif_request_cookie(request);
        status = ucfg_twt_responder_enable(psoc, req, context);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Failed to send TWT responder enable command\0".as_ptr()) as *const u8), ((b"osif_twt_responder_enable\0".as_ptr()) as *const u8));
            ret = qdf_status_to_os_return(status);
            break '__lbl_cleanup;
        }
        ret = osif_request_wait_for_response(request);
        if (ret) != 0 {
            qdf_trace_msg((((72 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: TWT Responder Enable timedout ret:%d\0".as_ptr()) as *const u8), ((b"osif_twt_responder_enable\0".as_ptr()) as *const u8), ret);
            ret = ((110 as i32)).wrapping_neg();
            break '__lbl_cleanup;
        }
    } // label: cleanup
    osif_request_put(request);
    return ret;
    0 as i32
}

// source line 113
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_twt_requestor_disable(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut twt_disable_param) -> i32 {
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut ret: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    let mut twt_en_priv: *mut twt_en_dis_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_en_dis_priv);
    let mut context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((8u64)) as u32);
__init.timeout_ms = (((1000 as i32)) as u32);
__init } };
    '__lbl_cleanup: {
        request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
        if (!(!(request).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request allocation failure\0".as_ptr()) as *const u8), ((b"osif_twt_requestor_disable\0".as_ptr()) as *const u8));
            return ((12 as i32)).wrapping_neg();
        }
        context = osif_request_cookie(request);
        status = ucfg_twt_requestor_disable(psoc, req, context);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Failed to send TWT requestor disable command\0".as_ptr()) as *const u8), ((b"osif_twt_requestor_disable\0".as_ptr()) as *const u8));
            ret = qdf_status_to_os_return(status);
            break '__lbl_cleanup;
        }
        ret = osif_request_wait_for_response(request);
        if (ret) != 0 {
            qdf_trace_msg((((72 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: TWT Requestor disable timedout ret:%d\0".as_ptr()) as *const u8), ((b"osif_twt_requestor_disable\0".as_ptr()) as *const u8), ret);
            ret = ((110 as i32)).wrapping_neg();
            break '__lbl_cleanup;
        }
        twt_en_priv = ((osif_request_priv(request)) as *mut twt_en_dis_priv);
        if (((*(twt_en_priv)).status) != ((0 as u32))) {
            ret = ((16 as i32)).wrapping_neg();
        }
    } // label: cleanup
    osif_request_put(request);
    return ret;
    0 as i32
}

// source line 155
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_twt_responder_disable(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut twt_disable_param) -> i32 {
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut ret: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    let mut twt_en_priv: *mut twt_en_dis_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_en_dis_priv);
    let mut context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((8u64)) as u32);
__init.timeout_ms = (((1000 as i32)) as u32);
__init } };
    '__lbl_cleanup: {
        request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
        if (!(!(request).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request allocation failure\0".as_ptr()) as *const u8), ((b"osif_twt_responder_disable\0".as_ptr()) as *const u8));
            return ((12 as i32)).wrapping_neg();
        }
        context = osif_request_cookie(request);
        status = ucfg_twt_responder_disable(psoc, req, context);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Failed to send TWT responder disable command\0".as_ptr()) as *const u8), ((b"osif_twt_responder_disable\0".as_ptr()) as *const u8));
            ret = qdf_status_to_os_return(status);
            break '__lbl_cleanup;
        }
        ret = osif_request_wait_for_response(request);
        if (ret) != 0 {
            qdf_trace_msg((((72 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: TWT Responder disable timedout ret:%d\0".as_ptr()) as *const u8), ((b"osif_twt_responder_disable\0".as_ptr()) as *const u8), ret);
            ret = ((110 as i32)).wrapping_neg();
            break '__lbl_cleanup;
        }
    } // label: cleanup
    osif_request_put(request);
    return ret;
    0 as i32
}

