// ===========================================================================
// LAYER 1: Module Core Logic — wlan_pdev_mlme_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/pdev_mgr/dispatcher/src/wlan_pdev_mlme_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_pdev_mlme_get_ext_hdl: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_pdev_mlme_get_ext_hdl ; .previous");

// source line 27
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_pdev_mlme_get_cmpt_obj(mut pdev: *mut wlan_objmgr_pdev) -> *mut pdev_mlme_obj {
    let mut pdev_mlme: *mut pdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_mlme_obj);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_pdev_mlme_get_cmpt_obj\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_mlme_obj);
    }
    pdev_mlme = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (0 as u32))) as *mut pdev_mlme_obj);
    if (!(!(pdev_mlme).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  MLME component object is NULL\0".as_ptr()) as *const u8), ((b"wlan_pdev_mlme_get_cmpt_obj\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_mlme_obj);
    }
    return pdev_mlme;
}

// source line 46
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_pdev_mlme_get_ext_hdl(mut pdev: *mut wlan_objmgr_pdev) -> *mut opaque_mlme_pdev_ext {
    let mut pdev_mlme: *mut pdev_mlme_obj = wlan_pdev_mlme_get_cmpt_obj(pdev);
    if !(pdev_mlme).is_null() {
        return (*(pdev_mlme)).ext_pdev_ptr;
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mlme_pdev_ext);
}

