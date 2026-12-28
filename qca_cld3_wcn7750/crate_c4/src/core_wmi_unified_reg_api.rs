// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified_reg_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/wmi/src/wmi_unified_reg_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wmi_extract_reg_chan_list_update_event: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wmi_extract_reg_chan_list_update_event ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wmi_extract_reg_chan_list_ext_update_event: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wmi_extract_reg_chan_list_ext_update_event ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wmi_unified_send_start_11d_scan_cmd: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wmi_unified_send_start_11d_scan_cmd ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wmi_unified_send_stop_11d_scan_cmd: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wmi_unified_send_stop_11d_scan_cmd ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wmi_extract_reg_11d_new_cc_event: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wmi_extract_reg_11d_new_cc_event ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wmi_unified_set_user_country_code_cmd_send: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wmi_unified_set_user_country_code_cmd_send ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wmi_extract_reg_ch_avoid_event: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wmi_extract_reg_ch_avoid_event ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wmi_extract_tgtr2p_table_event: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wmi_extract_tgtr2p_table_event ; .previous");

// source line 30
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_reg_chan_list_update_event(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut reg_info: *mut cur_regulatory_info, mut len: u32) -> u32 {
    if ((!(wmi_handle).is_null()) && (((*((*(wmi_handle)).ops)).extract_reg_chan_list_update_event).is_some())) {
        return (((*((*(wmi_handle)).ops)).extract_reg_chan_list_update_event).unwrap_unchecked())(wmi_handle, evt_buf, reg_info, len);
    }
    return (((16 as i32)) as u32);
}

// source line 46
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_reg_chan_list_ext_update_event(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut reg_info: *mut cur_regulatory_info, mut len: u32) -> u32 {
    if ((!(wmi_handle).is_null()) && (((*((*(wmi_handle)).ops)).extract_reg_chan_list_ext_update_event).is_some())) {
        return (((*((*(wmi_handle)).ops)).extract_reg_chan_list_ext_update_event).unwrap_unchecked())(wmi_handle, evt_buf, reg_info, len);
    }
    return (((16 as i32)) as u32);
}

// source line 87
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_start_11d_scan_cmd(mut wmi_handle: *mut wmi_unified, mut start_11d_scan: *mut reg_start_11d_scan_req) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_start_11d_scan_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_start_11d_scan_cmd).unwrap_unchecked())(wmi_handle, start_11d_scan);
    }
    return (((16 as i32)) as u32);
}

// source line 105
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_stop_11d_scan_cmd(mut wmi_handle: *mut wmi_unified, mut stop_11d_scan: *mut reg_stop_11d_scan_req) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_stop_11d_scan_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_stop_11d_scan_cmd).unwrap_unchecked())(wmi_handle, stop_11d_scan);
    }
    return (((16 as i32)) as u32);
}

// source line 116
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_reg_11d_new_cc_event(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut reg_11d_new_cc: *mut reg_11d_new_country, mut len: u32) -> u32 {
    if ((!(wmi_handle).is_null()) && (((*((*(wmi_handle)).ops)).extract_reg_11d_new_country_event).is_some())) {
        return (((*((*(wmi_handle)).ops)).extract_reg_11d_new_country_event).unwrap_unchecked())(wmi_handle, evt_buf, reg_11d_new_cc, len);
    }
    return (((16 as i32)) as u32);
}

// source line 130
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_set_user_country_code_cmd_send(mut wmi_handle: *mut wmi_unified, mut pdev_id: u8, mut rd: *mut cc_regdmn_s) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_user_country_code_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_user_country_code_cmd).unwrap_unchecked())(wmi_handle, pdev_id, rd);
    }
    return (((16 as i32)) as u32);
}

// source line 142
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_reg_ch_avoid_event(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut ch_avoid_ind: *mut ch_avoid_ind_type, mut len: u32) -> u32 {
    if ((!(wmi_handle).is_null()) && (((*((*(wmi_handle)).ops)).extract_reg_ch_avoid_event).is_some())) {
        return (((*((*(wmi_handle)).ops)).extract_reg_ch_avoid_event).unwrap_unchecked())(wmi_handle, evt_buf, ch_avoid_ind, len);
    }
    return (((16 as i32)) as u32);
}

// source line 156
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_tgtr2p_table_event(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut update_status: *mut r2p_table_update_status_obj, mut len: u32) -> u32 {
    if ((!(wmi_handle).is_null()) && (((*((*(wmi_handle)).ops)).extract_tgtr2p_table_event).is_some())) {
        return (((*((*(wmi_handle)).ops)).extract_tgtr2p_table_event).unwrap_unchecked())(wmi_handle, evt_buf, update_status, len);
    }
    return (((16 as i32)) as u32);
}

