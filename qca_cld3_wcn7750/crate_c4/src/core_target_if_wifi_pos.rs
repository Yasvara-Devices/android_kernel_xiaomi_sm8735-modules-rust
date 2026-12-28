// ===========================================================================
// LAYER 1: Module Core Logic — target_if_wifi_pos
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/target_if/wifi_pos/src/target_if_wifi_pos.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 136
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_wifi_pos_get_vht_ch_width(mut psoc: *mut wlan_objmgr_psoc, mut ch_width: *mut u32) -> u32 {
    let mut tgt_hdl: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    let mut vht_cap_info: i32 = 0 as i32;
    (*(ch_width)) = (((8 as i32)) as u32);
    if (!(!(psoc).is_null())) {
        return (((4 as i32)) as u32);
    }
    tgt_hdl = wlan_psoc_get_tgt_if_handle(psoc);
    if (!(!(tgt_hdl).is_null())) {
        return (((4 as i32)) as u32);
    }
    (*(ch_width)) = (((2 as i32)) as u32);
    vht_cap_info = target_if_get_vht_cap_info(tgt_hdl);
    if (((vht_cap_info) & ((8 as i32)))) != 0 {
        (*(ch_width)) = (((4 as i32)) as u32);
    } else {
        if (((vht_cap_info) & ((4 as i32)))) != 0 {
            (*(ch_width)) = (((3 as i32)) as u32);
        }
    }
    return (0 as u32);
}

