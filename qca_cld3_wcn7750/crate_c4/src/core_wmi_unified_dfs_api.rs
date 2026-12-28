// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified_dfs_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/wmi/src/wmi_unified_dfs_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wmi_extract_dfs_cac_complete_event: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wmi_extract_dfs_cac_complete_event ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wmi_extract_dfs_ocac_complete_event: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wmi_extract_dfs_ocac_complete_event ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wmi_extract_dfs_radar_detection_event: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wmi_extract_dfs_radar_detection_event ; .previous");

// source line 33
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_dfs_cac_complete_event(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut vdev_id: *mut u32, mut len: u32) -> u32 {
    if ((!(wmi_handle).is_null()) && (((*((*(wmi_handle)).ops)).extract_dfs_cac_complete_event).is_some())) {
        return (((*((*(wmi_handle)).ops)).extract_dfs_cac_complete_event).unwrap_unchecked())(wmi_handle, evt_buf, vdev_id, len);
    }
    return (((16 as i32)) as u32);
}

// source line 48
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_dfs_ocac_complete_event(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut param: *mut vdev_adfs_complete_status) -> u32 {
    if ((!(wmi_handle).is_null()) && (((*((*(wmi_handle)).ops)).extract_dfs_ocac_complete_event).is_some())) {
        return (((*((*(wmi_handle)).ops)).extract_dfs_ocac_complete_event).unwrap_unchecked())(wmi_handle, evt_buf, param);
    }
    return (((16 as i32)) as u32);
}

// source line 61
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_dfs_radar_detection_event(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut radar_found: *mut radar_found_info, mut len: u32) -> u32 {
    if ((!(wmi_handle).is_null()) && (((*((*(wmi_handle)).ops)).extract_dfs_radar_detection_event).is_some())) {
        return (((*((*(wmi_handle)).ops)).extract_dfs_radar_detection_event).unwrap_unchecked())(wmi_handle, evt_buf, radar_found, len);
    }
    return (((16 as i32)) as u32);
}

// source line 75
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_wlan_radar_event_info(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut wlan_radar_event: *mut radar_event_info, mut len: u32) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_wlan_radar_event_info).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_wlan_radar_event_info).unwrap_unchecked())(wmi_handle, evt_buf, wlan_radar_event, len);
    }
    return (((16 as i32)) as u32);
}

