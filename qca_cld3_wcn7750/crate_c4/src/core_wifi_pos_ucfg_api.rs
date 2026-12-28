// ===========================================================================
// LAYER 1: Module Core Logic — wifi_pos_ucfg_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/wifi_pos/dispatcher/src/wifi_pos_ucfg_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 26
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_wifi_pos_psoc_open(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = osif_wifi_pos_register_ops(psoc);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Register OSIF ops failed\0".as_ptr()) as *const u8), ((b"ucfg_wifi_pos_psoc_open\0".as_ptr()) as *const u8));
    }
    status = wifi_pos_register_legacy_ops(psoc);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Set legacy ops failed\0".as_ptr()) as *const u8), ((b"ucfg_wifi_pos_psoc_open\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 42
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_wifi_pos_psoc_close(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = wifi_pos_deregister_legacy_ops(psoc);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Set legacy ops failed\0".as_ptr()) as *const u8), ((b"ucfg_wifi_pos_psoc_close\0".as_ptr()) as *const u8));
    }
    status = osif_wifi_pos_deregister_ops(psoc);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Register OSIF ops failed\0".as_ptr()) as *const u8), ((b"ucfg_wifi_pos_psoc_close\0".as_ptr()) as *const u8));
    }
    return status;
}

