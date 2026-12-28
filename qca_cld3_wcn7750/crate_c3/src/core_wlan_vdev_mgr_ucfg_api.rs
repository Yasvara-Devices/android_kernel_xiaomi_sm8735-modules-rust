// ===========================================================================
// LAYER 1: Module Core Logic — wlan_vdev_mgr_ucfg_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/vdev_mgr/dispatcher/src/wlan_vdev_mgr_ucfg_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ucfg_wlan_vdev_mgr_get_param_bssid: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ucfg_wlan_vdev_mgr_get_param_bssid ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ucfg_wlan_vdev_mgr_get_param_ssid: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ucfg_wlan_vdev_mgr_get_param_ssid ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ucfg_wlan_vdev_mgr_get_trans_bssid: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ucfg_wlan_vdev_mgr_get_trans_bssid ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ucfg_wlan_vdev_mgr_get_tsf_adjust: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ucfg_wlan_vdev_mgr_get_tsf_adjust ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ucfg_wlan_vdev_mgr_set_param: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ucfg_wlan_vdev_mgr_set_param ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ucfg_wlan_vdev_mgr_get_param: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ucfg_wlan_vdev_mgr_get_param ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ucfg_vdev_mgr_cdp_vdev_attach: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ucfg_vdev_mgr_cdp_vdev_attach ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ucfg_vdev_mgr_cdp_vdev_detach: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ucfg_vdev_mgr_cdp_vdev_detach ; .previous");

// source line 35
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_wlan_vdev_mgr_get_param_bssid(mut vdev: *mut wlan_objmgr_vdev, mut bssid: *mut u8) {
    wlan_vdev_mgr_get_param_bssid(vdev, bssid);
}

// source line 43
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_wlan_vdev_mgr_get_param_ssid(mut vdev: *mut wlan_objmgr_vdev, mut ssid: *mut u8, mut ssid_len: *mut u8) {
    let mut mlme_mgmt: *mut vdev_mlme_mgmt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_mgmt);
    let mut vdev_mlme: *mut vdev_mlme_obj = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (0 as u32))) as *mut vdev_mlme_obj);
    if (!(!(vdev_mlme).is_null())) {
        {
            {
            }
        }
        return;
    }
    mlme_mgmt = (((&raw mut (*(vdev_mlme)).mgmt)) as *mut vdev_mlme_mgmt);
    (*(ssid_len)) = ((*(mlme_mgmt)).generic).ssid_len;
    qdf_mem_copy(((ssid) as *mut core::ffi::c_void), (((((&raw mut ((*(mlme_mgmt)).generic).ssid)) as *mut u8)) as *const core::ffi::c_void), ((((*(mlme_mgmt)).generic).ssid_len) as u32));
}

// source line 67
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_wlan_vdev_mgr_get_trans_bssid(mut vdev: *mut wlan_objmgr_vdev, mut addr: *mut u8) {
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut mlme_mgmt: *mut vdev_mlme_mgmt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_mgmt);
    vdev_mlme = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (0 as u32))) as *mut vdev_mlme_obj);
    if (!(!(vdev_mlme).is_null())) {
        {
            {
            }
        }
        return;
    }
    mlme_mgmt = (((&raw mut (*(vdev_mlme)).mgmt)) as *mut vdev_mlme_mgmt);
    qdf_mem_copy(((addr) as *mut core::ffi::c_void), (((((&raw mut ((*(mlme_mgmt)).mbss_11ax).trans_bssid)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
}

// source line 89
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_wlan_vdev_mgr_get_tsf_adjust(mut vdev: *mut wlan_objmgr_vdev, mut tsf_adjust: *mut u64) {
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut mlme_proto: *mut vdev_mlme_proto = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_proto);
    vdev_mlme = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(vdev_mlme).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV MLME is NULL\0".as_ptr()) as *const u8), ((b"ucfg_wlan_vdev_mgr_get_tsf_adjust\0".as_ptr()) as *const u8));
        return;
    }
    mlme_proto = (((&raw mut (*(vdev_mlme)).proto)) as *mut vdev_mlme_proto);
    (*(tsf_adjust)) = ((*(mlme_proto)).generic).tsfadjust;
}

// source line 110
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_wlan_vdev_mgr_set_param(mut vdev: *mut wlan_objmgr_vdev, mut param_id: u32, mut mlme_cfg: wlan_vdev_mgr_cfg) -> u32 {
    let mut vdev_mlme: *mut vdev_mlme_obj = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (0 as u32))) as *mut vdev_mlme_obj);
    if (!(!(vdev_mlme).is_null())) {
        {
            {
            }
        }
        return (((16 as i32)) as u32);
    }
    return wlan_util_vdev_mlme_set_param(vdev_mlme, param_id, mlme_cfg);
}

// source line 131
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_wlan_vdev_mgr_get_param(mut vdev: *mut wlan_objmgr_vdev, mut param_id: u32, mut value: *mut u32) {
    let mut vdev_mlme: *mut vdev_mlme_obj = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (0 as u32))) as *mut vdev_mlme_obj);
    if (!(!(vdev_mlme).is_null())) {
        {
            {
            }
        }
        return;
    }
    wlan_util_vdev_mlme_get_param(vdev_mlme, param_id, value);
}

// source line 153
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_vdev_mgr_cdp_vdev_attach(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut vdev_mlme: *mut vdev_mlme_obj = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (0 as u32))) as *mut vdev_mlme_obj);
    if (!(!(vdev_mlme).is_null())) {
        return (((16 as i32)) as u32);
    }
    return vdev_mgr_cdp_vdev_attach(vdev_mlme);
}

// source line 169
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_vdev_mgr_cdp_vdev_detach(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut vdev_mlme: *mut vdev_mlme_obj = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (0 as u32))) as *mut vdev_mlme_obj);
    if (!(!(vdev_mlme).is_null())) {
        {
            {
            }
        }
        return (((16 as i32)) as u32);
    }
    return vdev_mgr_cdp_vdev_detach(vdev_mlme);
}

// source line 189
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_util_vdev_mgr_set_acs_mode_for_vdev(mut vdev: *mut wlan_objmgr_vdev, mut is_acs_mode: bool) {
    wlan_util_vdev_mgr_set_acs_mode_for_vdev(vdev, is_acs_mode);
}

