// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified_twt_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/wmi/src/wmi_unified_twt_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 30
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_twt_enable_cmd(mut wmi_handle: *mut wmi_unified, mut params: *mut twt_enable_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_twt_enable_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_twt_enable_cmd).unwrap_unchecked())(wmi_handle, params);
    }
    return (((16 as i32)) as u32);
}

// source line 41
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_twt_disable_cmd(mut wmi_handle: *mut wmi_unified, mut params: *mut twt_disable_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_twt_disable_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_twt_disable_cmd).unwrap_unchecked())(wmi_handle, params);
    }
    return (((16 as i32)) as u32);
}

// source line 52
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_twt_add_dialog_cmd(mut wmi_handle: *mut wmi_unified, mut params: *mut twt_add_dialog_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_twt_add_dialog_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_twt_add_dialog_cmd).unwrap_unchecked())(wmi_handle, params);
    }
    return (((16 as i32)) as u32);
}

// source line 63
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_twt_del_dialog_cmd(mut wmi_handle: *mut wmi_unified, mut params: *mut twt_del_dialog_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_twt_del_dialog_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_twt_del_dialog_cmd).unwrap_unchecked())(wmi_handle, params);
    }
    return (((16 as i32)) as u32);
}

// source line 74
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_twt_pause_dialog_cmd(mut wmi_handle: *mut wmi_unified, mut params: *mut twt_pause_dialog_cmd_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_twt_pause_dialog_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_twt_pause_dialog_cmd).unwrap_unchecked())(wmi_handle, params);
    }
    return (((16 as i32)) as u32);
}

// source line 85
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_twt_nudge_dialog_cmd(mut wmi_handle: *mut wmi_unified, mut params: *mut twt_nudge_dialog_cmd_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_twt_nudge_dialog_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_twt_nudge_dialog_cmd).unwrap_unchecked())(wmi_handle, params);
    }
    return (((16 as i32)) as u32);
}

// source line 95
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_twt_resume_dialog_cmd(mut wmi_handle: *mut wmi_unified, mut params: *mut twt_resume_dialog_cmd_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_twt_resume_dialog_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_twt_resume_dialog_cmd).unwrap_unchecked())(wmi_handle, params);
    }
    return (((16 as i32)) as u32);
}

// source line 130
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_twt_enable_comp_event(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut params: *mut twt_enable_complete_event_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_twt_enable_comp_event).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_twt_enable_comp_event).unwrap_unchecked())(wmi_handle, evt_buf, params);
    }
    return (((16 as i32)) as u32);
}

// source line 142
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_twt_disable_comp_event(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut params: *mut twt_disable_complete_event_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_twt_disable_comp_event).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_twt_disable_comp_event).unwrap_unchecked())(wmi_handle, evt_buf, params);
    }
    return (((16 as i32)) as u32);
}

// source line 154
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_twt_add_dialog_comp_event(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut params: *mut twt_add_dialog_complete_event_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_twt_add_dialog_comp_event).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_twt_add_dialog_comp_event).unwrap_unchecked())(wmi_handle, evt_buf, params);
    }
    return (((16 as i32)) as u32);
}

// source line 166
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_twt_add_dialog_comp_additional_params(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut evt_buf_len: u32, mut idx: u32, mut additional_params: *mut twt_add_dialog_additional_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_twt_add_dialog_comp_additional_params).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_twt_add_dialog_comp_additional_params).unwrap_unchecked())(wmi_handle, evt_buf, evt_buf_len, idx, additional_params);
    }
    return (((16 as i32)) as u32);
}

// source line 180
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_twt_del_dialog_comp_event(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut params: *mut twt_del_dialog_complete_event_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_twt_del_dialog_comp_event).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_twt_del_dialog_comp_event).unwrap_unchecked())(wmi_handle, evt_buf, params);
    }
    return (((16 as i32)) as u32);
}

// source line 192
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_twt_pause_dialog_comp_event(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut params: *mut twt_pause_dialog_complete_event_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_twt_pause_dialog_comp_event).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_twt_pause_dialog_comp_event).unwrap_unchecked())(wmi_handle, evt_buf, params);
    }
    return (((16 as i32)) as u32);
}

// source line 204
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_twt_nudge_dialog_comp_event(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut params: *mut twt_nudge_dialog_complete_event_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_twt_nudge_dialog_comp_event).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_twt_nudge_dialog_comp_event).unwrap_unchecked())(wmi_handle, evt_buf, params);
    }
    return (((16 as i32)) as u32);
}

// source line 216
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_twt_resume_dialog_comp_event(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut params: *mut twt_resume_dialog_complete_event_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_twt_resume_dialog_comp_event).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_twt_resume_dialog_comp_event).unwrap_unchecked())(wmi_handle, evt_buf, params);
    }
    return (((16 as i32)) as u32);
}

// source line 228
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_twt_notify_event(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut params: *mut twt_notify_event_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_twt_notify_event).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_twt_notify_event).unwrap_unchecked())(wmi_handle, evt_buf, params);
    }
    return (((16 as i32)) as u32);
}

// source line 267
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_twt_session_stats_event(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut params: *mut twt_session_stats_event_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_twt_session_stats_event).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_twt_session_stats_event).unwrap_unchecked())(wmi_handle, evt_buf, params);
    }
    return (((16 as i32)) as u32);
}

// source line 279
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_twt_session_stats_data(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut params: *mut twt_session_stats_event_param, mut session: *mut twt_session_stats_info, mut idx: u32) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_twt_session_stats_data).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_twt_session_stats_data).unwrap_unchecked())(wmi_handle, evt_buf, params, session, idx);
    }
    return (((16 as i32)) as u32);
}

// source line 293
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_twt_cap_service_ready_ext2(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut params: *mut wmi_twt_cap_bitmap_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_twt_cap_service_ready_ext2).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_twt_cap_service_ready_ext2).unwrap_unchecked())(wmi_handle, evt_buf, params);
    }
    return (((16 as i32)) as u32);
}

// source line 305
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_twt_ack_comp_event(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut params: *mut twt_ack_complete_event_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_twt_ack_comp_event).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_twt_ack_comp_event).unwrap_unchecked())(wmi_handle, evt_buf, params);
    }
    return (((16 as i32)) as u32);
}

