// ===========================================================================
// LAYER 1: Module Core Logic — wlan_vdev_mgr_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/vdev_mgr/dispatcher/src/wlan_vdev_mgr_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_vdev_mgr_get_param_bssid: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_vdev_mgr_get_param_bssid ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_vdev_mgr_set_param_bssid: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_vdev_mgr_set_param_bssid ; .previous");

// source line 29
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_mgr_get_param_bssid(mut vdev: *mut wlan_objmgr_vdev, mut bssid: *mut u8) {
    let mut mlme_mgmt: *mut vdev_mlme_mgmt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_mgmt);
    let mut vdev_mlme: *mut vdev_mlme_obj = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (0 as u32))) as *mut vdev_mlme_obj);
    if (!(!(vdev_mlme).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_MLME is NULL\0".as_ptr()) as *const u8), ((b"wlan_vdev_mgr_get_param_bssid\0".as_ptr()) as *const u8));
        return;
    }
    mlme_mgmt = (((&raw mut (*(vdev_mlme)).mgmt)) as *mut vdev_mlme_mgmt);
    qdf_mem_copy(((bssid) as *mut core::ffi::c_void), (((((&raw mut ((*(mlme_mgmt)).generic).bssid)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
}

// source line 51
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_mgr_set_param_bssid(mut vdev: *mut wlan_objmgr_vdev, mut bssid: *const u8) -> u32 {
    let mut mlme_mgmt: *mut vdev_mlme_mgmt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_mgmt);
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    if (!(!(bssid).is_null())) {
        return (((4 as i32)) as u32);
    }
    vdev_mlme = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (0 as u32))) as *mut vdev_mlme_obj);
    if (!(!(vdev_mlme).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_MLME is NULL\0".as_ptr()) as *const u8), ((b"wlan_vdev_mgr_set_param_bssid\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    mlme_mgmt = (((&raw mut (*(vdev_mlme)).mgmt)) as *mut vdev_mlme_mgmt);
    qdf_mem_copy((((((&raw mut ((*(mlme_mgmt)).generic).bssid)) as *mut u8)) as *mut core::ffi::c_void), ((bssid) as *const core::ffi::c_void), (((6 as i32)) as u32));
    return (0 as u32);
}

