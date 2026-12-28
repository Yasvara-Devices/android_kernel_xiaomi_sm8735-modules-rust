// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified_concurrency_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/wmi/src/wmi_unified_concurrency_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 26
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_set_enable_disable_mcc_adaptive_scheduler_cmd(mut wmi_handle: *mut wmi_unified, mut mcc_adaptive_scheduler: u32, mut pdev_id: u32) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_set_enable_disable_mcc_adaptive_scheduler_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_set_enable_disable_mcc_adaptive_scheduler_cmd).unwrap_unchecked())(wmi_handle, mcc_adaptive_scheduler, pdev_id);
    }
    return (((16 as i32)) as u32);
}

// source line 37
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_set_mcc_channel_time_latency_cmd(mut wmi_handle: *mut wmi_unified, mut mcc_channel_freq: u32, mut mcc_channel_time_latency: u32) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_set_mcc_channel_time_latency_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_set_mcc_channel_time_latency_cmd).unwrap_unchecked())(wmi_handle, mcc_channel_freq, mcc_channel_time_latency);
    }
    return (((16 as i32)) as u32);
}

// source line 49
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_set_mcc_channel_time_quota_cmd(mut wmi_handle: *mut wmi_unified, mut adapter_1_chan_freq: u32, mut adapter_1_quota: u32, mut adapter_2_chan_freq: u32) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_set_mcc_channel_time_quota_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_set_mcc_channel_time_quota_cmd).unwrap_unchecked())(wmi_handle, adapter_1_chan_freq, adapter_1_quota, adapter_2_chan_freq);
    }
    return (((16 as i32)) as u32);
}

// source line 64
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_mcc_quota_ev_param(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut param: *mut mcc_quota_info) -> u32 {
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi handle is null\0".as_ptr()) as *const u8), ((b"wmi_extract_mcc_quota_ev_param\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((*((*(wmi_handle)).ops)).extract_mcc_quota_ev_param).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_mcc_quota_ev_param).unwrap_unchecked())(wmi_handle, evt_buf, param);
    }
    return (((16 as i32)) as u32);
}

