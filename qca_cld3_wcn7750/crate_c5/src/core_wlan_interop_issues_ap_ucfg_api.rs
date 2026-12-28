// ===========================================================================
// LAYER 1: Module Core Logic — wlan_interop_issues_ap_ucfg_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/interop_issues_ap/dispatcher/src/wlan_interop_issues_ap_ucfg_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 29
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_set_interop_issues_ap_config(mut psoc: *mut wlan_objmgr_psoc, mut rap: *mut wlan_interop_issues_ap_info) -> u32 {
    return tgt_set_interop_issues_ap_req(psoc, rap);
}

// source line 35
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_register_interop_issues_ap_callback(mut pdev: *mut wlan_objmgr_pdev, mut cb: *mut wlan_interop_issues_ap_callbacks) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut obj: *mut interop_issues_ap_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut interop_issues_ap_psoc_priv_obj);
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((108 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc object is NULL\0".as_ptr()) as *const u8), ((b"ucfg_register_interop_issues_ap_callback\0".as_ptr()) as *const u8));
        return;
    }
    obj = interop_issues_ap_get_psoc_priv_obj(psoc);
    if (!(!(obj).is_null())) {
        qdf_trace_msg((((108 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: interop issues ap priv obj is NULL\0".as_ptr()) as *const u8), ((b"ucfg_register_interop_issues_ap_callback\0".as_ptr()) as *const u8));
        return;
    }
    ((*(obj)).cbs).os_if_interop_issues_ap_event_handler = (*(cb)).os_if_interop_issues_ap_event_handler;
}

// source line 57
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_interop_issues_ap_psoc_enable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return wlan_interop_issues_ap_psoc_enable(psoc);
}

// source line 62
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_interop_issues_ap_psoc_disable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return wlan_interop_issues_ap_psoc_disable(psoc);
}

// source line 67
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_interop_issues_ap_init() -> u32 {
    return wlan_interop_issues_ap_init();
}

// source line 72
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_interop_issues_ap_deinit() -> u32 {
    return wlan_interop_issues_ap_deinit();
}

