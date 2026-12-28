// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified_nan_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/wmi/src/wmi_unified_nan_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 26
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_nan_req_cmd(mut wmi_handle: *mut wmi_unified, mut nan_msg: *mut nan_msg_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_nan_req_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_nan_req_cmd).unwrap_unchecked())(wmi_handle, nan_msg);
    }
    return (((16 as i32)) as u32);
}

// source line 36
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_nan_disable_req_cmd(mut wmi_handle: *mut wmi_unified, mut nan_msg: *mut nan_disable_req) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_nan_disable_req_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_nan_disable_req_cmd).unwrap_unchecked())(wmi_handle, nan_msg);
    }
    return (((16 as i32)) as u32);
}

// source line 46
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_nan_event_rsp(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut nan_evt_params: *mut nan_event_params, mut nan_msg_buf: *mut *mut u8, mut nan_config: u32) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_nan_event_rsp).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_nan_event_rsp).unwrap_unchecked())(wmi_handle, evt_buf, nan_evt_params, nan_msg_buf, nan_config);
    }
    return (((16 as i32)) as u32);
}

// source line 61
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_ndp_initiator_req_cmd_send(mut wmi_handle: *mut wmi_unified, mut req: *mut nan_datapath_initiator_req) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_ndp_initiator_req_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_ndp_initiator_req_cmd).unwrap_unchecked())(wmi_handle, req);
    }
    return (((16 as i32)) as u32);
}

// source line 72
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_ndp_responder_req_cmd_send(mut wmi_handle: *mut wmi_unified, mut req: *mut nan_datapath_responder_req) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_ndp_responder_req_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_ndp_responder_req_cmd).unwrap_unchecked())(wmi_handle, req);
    }
    return (((16 as i32)) as u32);
}

// source line 82
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_terminate_all_ndps_req_cmd(mut wmi_handle: *mut wmi_unified, mut vdev_id: u32) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_terminate_all_ndps_req_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_terminate_all_ndps_req_cmd).unwrap_unchecked())(wmi_handle, vdev_id);
    }
    return (((16 as i32)) as u32);
}

// source line 93
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_ndp_end_req_cmd_send(mut wmi_handle: *mut wmi_unified, mut req: *mut nan_datapath_end_req) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_ndp_end_req_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_ndp_end_req_cmd).unwrap_unchecked())(wmi_handle, req);
    }
    return (((16 as i32)) as u32);
}

// source line 103
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_nan_msg(mut wmi_handle: *mut wmi_unified, mut data: *mut u8, mut msg: *mut nan_dump_msg) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_nan_msg).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_nan_msg).unwrap_unchecked())(data, msg);
    }
    return (((16 as i32)) as u32);
}

// source line 113
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_ndp_initiator_rsp(mut wmi_handle: *mut wmi_unified, mut data: *mut u8, mut rsp: *mut nan_datapath_initiator_rsp) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_ndp_initiator_rsp).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_ndp_initiator_rsp).unwrap_unchecked())(wmi_handle, data, rsp);
    }
    return (((16 as i32)) as u32);
}

// source line 123
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_ndp_ind(mut wmi_handle: *mut wmi_unified, mut data: *mut u8, mut ind: *mut nan_datapath_indication_event) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_ndp_ind).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_ndp_ind).unwrap_unchecked())(wmi_handle, data, ind);
    }
    return (((16 as i32)) as u32);
}

// source line 133
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_ndp_confirm(mut wmi_handle: *mut wmi_unified, mut data: *mut u8, mut ev: *mut nan_datapath_confirm_event) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_ndp_confirm).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_ndp_confirm).unwrap_unchecked())(wmi_handle, data, ev);
    }
    return (((16 as i32)) as u32);
}

// source line 143
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_ndp_responder_rsp(mut wmi_handle: *mut wmi_unified, mut data: *mut u8, mut rsp: *mut nan_datapath_responder_rsp) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_ndp_responder_rsp).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_ndp_responder_rsp).unwrap_unchecked())(wmi_handle, data, rsp);
    }
    return (((16 as i32)) as u32);
}

// source line 154
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_ndp_end_rsp(mut wmi_handle: *mut wmi_unified, mut data: *mut u8, mut rsp: *mut nan_datapath_end_rsp_event) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_ndp_end_rsp).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_ndp_end_rsp).unwrap_unchecked())(wmi_handle, data, rsp);
    }
    return (((16 as i32)) as u32);
}

// source line 164
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_ndp_end_ind(mut wmi_handle: *mut wmi_unified, mut data: *mut u8, mut ind: *mut *mut nan_datapath_end_indication_event) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_ndp_end_ind).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_ndp_end_ind).unwrap_unchecked())(wmi_handle, data, ind);
    }
    return (((16 as i32)) as u32);
}

// source line 174
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_ndp_sch_update(mut wmi_handle: *mut wmi_unified, mut data: *mut u8, mut ind: *mut nan_datapath_sch_update_event) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_ndp_sch_update).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_ndp_sch_update).unwrap_unchecked())(wmi_handle, data, ind);
    }
    return (((16 as i32)) as u32);
}

// source line 184
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_ndp_host_event(mut wmi_handle: *mut wmi_unified, mut data: *mut u8, mut evt: *mut nan_datapath_host_event) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_ndp_host_event).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_ndp_host_event).unwrap_unchecked())(wmi_handle, data, evt);
    }
    return (((16 as i32)) as u32);
}

