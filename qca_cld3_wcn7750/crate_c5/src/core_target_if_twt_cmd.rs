// ===========================================================================
// LAYER 1: Module Core Logic — target_if_twt_cmd
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/target_if/twt/src/target_if_twt_cmd.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 27
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_twt_enable_req(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut twt_enable_param) -> u32 {
    let mut ret: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"target_if_twt_enable_req\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null wmi handle\0".as_ptr()) as *const u8), ((b"target_if_twt_enable_req\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ret = wmi_unified_twt_enable_cmd(wmi_handle, req);
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to enable TWT(ret=%d)\0".as_ptr()) as *const u8), ((b"target_if_twt_enable_req\0".as_ptr()) as *const u8), ret);
    }
    return ret;
}

// source line 52
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_twt_disable_req(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut twt_disable_param) -> u32 {
    let mut ret: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"target_if_twt_disable_req\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null wmi handle\0".as_ptr()) as *const u8), ((b"target_if_twt_disable_req\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ret = wmi_unified_twt_disable_cmd(wmi_handle, req);
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to disable TWT(ret=%d)\0".as_ptr()) as *const u8), ((b"target_if_twt_disable_req\0".as_ptr()) as *const u8), ret);
    }
    return ret;
}

