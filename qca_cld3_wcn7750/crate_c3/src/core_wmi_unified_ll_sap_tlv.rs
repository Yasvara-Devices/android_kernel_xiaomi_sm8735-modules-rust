// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified_ll_sap_tlv
// Source: qcom/opensource/wlan/qcacld-3.0/components/wmi/src/wmi_unified_ll_sap_tlv.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 24
unsafe extern "C" fn wmi_convert_host_to_target_audio_switch_status(mut status: u32) -> u32 {
    if ((status) == ((((1 as i32)) as u32))) {
        return (((1 as i32)) as u32);
    } else {
        if ((status) == ((0 as u32))) {
            return (0 as u32);
        } else {
            return (((2 as i32)) as u32);
        }
    }
    0 as u32
}

// source line 35
unsafe extern "C" fn wmi_convert_host_to_target_audio_switch_type(mut req_type: u32) -> u32 {
    if ((req_type) == ((0 as u32))) {
        return (0 as u32);
    } else {
        return (((1 as i32)) as u32);
    }
    0 as u32
}

// source line 45
unsafe extern "C" fn wmi_convert_target_to_host_audio_switch_type(mut req_type: u32) -> u32 {
    if ((req_type) == ((0 as u32))) {
        return (0 as u32);
    } else {
        if ((req_type) == ((((1 as i32)) as u32))) {
            return (((1 as i32)) as u32);
        } else {
            return (((2 as i32)) as u32);
        }
    }
    0 as u32
}

// source line 56
unsafe extern "C" fn wmi_convert_host_to_target_connect_req_type(mut req_type: u32) -> u32 {
    if ((req_type) == ((0 as u32))) {
        return (0 as u32);
    } else {
        return (((1 as i32)) as u32);
    }
    0 as u32
}

// source line 66
unsafe extern "C" fn wmi_convert_target_to_host_connect_resp_type(mut req_type: u32) -> u32 {
    if ((req_type) == ((((2 as i32)) as u32))) {
        return (((2 as i32)) as u32);
    } else {
        if ((req_type) == ((((3 as i32)) as u32))) {
            return (((3 as i32)) as u32);
        } else {
            if ((req_type) == ((((4 as i32)) as u32))) {
                return (((4 as i32)) as u32);
            } else {
                return (((5 as i32)) as u32);
            }
        }
    }
    0 as u32
}

// source line 79
#[unsafe(no_mangle)]
pub unsafe extern "C" fn audio_transport_switch_resp_tlv(mut wmi_hdl: *mut wmi_unified, mut req_type: u32, mut status: u32) -> u32 {
    let mut cmd: *mut wmi_audio_transport_switch_resp_status_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_audio_transport_switch_resp_status_cmd_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut qdf_status: u32 = 0 as u32;
    buf = wmi_buf_alloc_fl(wmi_hdl, (((12u64)) as u32), ((b"audio_transport_switch_resp_tlv\0".as_ptr()) as *const u8), (((88 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((16 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_audio_transport_switch_resp_status_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (79822856 as u32);
    (*(cmd)).switch_type = wmi_convert_host_to_target_audio_switch_type(req_type);
    (*(cmd)).switch_response_status = wmi_convert_host_to_target_audio_switch_status(status);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"LL_LT_SAP Audio switch type %d status %d\0".as_ptr()) as *const u8), (*(cmd)).switch_type, (*(cmd)).switch_response_status);
    qdf_status = wmi_unified_cmd_send_fl(wmi_hdl, buf, (((12u64)) as u32), (((118820 as i32)) as u32), ((b"audio_transport_switch_resp_tlv\0".as_ptr()) as *const u8), (((110 as i32)) as u32));
    if (((0 as u32)) != (qdf_status)) {
        wmi_buf_free(buf);
    }
    return qdf_status;
}

// source line 119
#[unsafe(no_mangle)]
pub unsafe extern "C" fn extract_audio_transport_switch_req_event_tlv(mut wmi_handle: *mut wmi_unified, mut event: *mut u8, mut len: u32, mut req_type: *mut u32) -> u32 {
    let mut param_buf: *mut WMI_AUDIO_TRANSPORT_SWITCH_TYPE_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_AUDIO_TRANSPORT_SWITCH_TYPE_EVENTID_param_tlvs);
    let mut fixed_param: *mut wmi_audio_transport_switch_type_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_audio_transport_switch_type_event_fixed_param);
    if (((!(!(event).is_null()))) || ((!((len) != 0)))) {
        __qdf_trace_noop((((49 as i32)) as u32), ((b"Empty transport switch request event\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    param_buf = ((event) as *mut WMI_AUDIO_TRANSPORT_SWITCH_TYPE_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: received null buf from target\0".as_ptr()) as *const u8), ((b"extract_audio_transport_switch_req_event_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    fixed_param = (*(param_buf)).fixed_param;
    if (!(!(fixed_param).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: received null event data from target\0".as_ptr()) as *const u8), ((b"extract_audio_transport_switch_req_event_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(req_type)) = wmi_convert_target_to_host_audio_switch_type((*(fixed_param)).switch_type);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"LL_LT_SAP FW requested bearer switch to %d\0".as_ptr()) as *const u8), (*(req_type)));
    if (((*(req_type))) == ((((2 as i32)) as u32))) {
        return (((4 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 156
#[unsafe(no_mangle)]
pub unsafe extern "C" fn oob_connect_request_tlv(mut wmi_hdl: *mut wmi_unified, mut request: wmi_oob_connect_request) -> u32 {
    let mut cmd: *mut wmi_vdev_oob_connection_req_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_oob_connection_req_cmd_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut qdf_status: u32 = 0 as u32;
    buf = wmi_buf_alloc_fl(wmi_hdl, (((16u64)) as u32), ((b"oob_connect_request_tlv\0".as_ptr()) as *const u8), (((163 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((16 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_vdev_oob_connection_req_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (79691788 as u32);
    (*(cmd)).connect_req_type = wmi_convert_host_to_target_connect_req_type((request).connect_req_type);
    (*(cmd)).vdev_id = (((request).vdev_id) as u32);
    (*(cmd)).vdev_available_duration = (request).vdev_available_duration;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"LL_LT_SAP vdev %d OOB connect req type %d duration %d\0".as_ptr()) as *const u8), (*(cmd)).vdev_id, (*(cmd)).connect_req_type, (*(cmd)).vdev_available_duration);
    qdf_status = wmi_unified_cmd_send_fl(wmi_hdl, buf, (((16u64)) as u32), (((20536 as i32)) as u32), ((b"oob_connect_request_tlv\0".as_ptr()) as *const u8), (((185 as i32)) as u32));
    if (((0 as u32)) != (qdf_status)) {
        wmi_buf_free(buf);
    }
    return qdf_status;
}

// source line 193
#[unsafe(no_mangle)]
pub unsafe extern "C" fn extract_oob_connect_response_event_tlv(mut wmi_handle: *mut wmi_unified, mut event: *mut u8, mut len: u32, mut response: *mut wmi_oob_connect_response_event) -> u32 {
    let mut param_buf: *mut WMI_VDEV_OOB_CONNECTION_RESP_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_VDEV_OOB_CONNECTION_RESP_EVENTID_param_tlvs);
    let mut fixed_param: *mut wmi_vdev_oob_connection_resp_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_oob_connection_resp_event_fixed_param);
    if (((!(!(event).is_null()))) || ((!((len) != 0)))) {
        __qdf_trace_noop((((49 as i32)) as u32), ((b"Empty transport switch request event\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    param_buf = ((event) as *mut WMI_VDEV_OOB_CONNECTION_RESP_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: received null buf from target\0".as_ptr()) as *const u8), ((b"extract_oob_connect_response_event_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    fixed_param = (*(param_buf)).fixed_param;
    if (!(!(fixed_param).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: received null event data from target\0".as_ptr()) as *const u8), ((b"extract_oob_connect_response_event_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(response)).connect_resp_type = wmi_convert_target_to_host_connect_resp_type((*(fixed_param)).connect_resp_type);
    (*(response)).vdev_id = (((*(fixed_param)).vdev_id) as u8);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"LL_LT_SAP FW vdev %d OOB connect response %d\0".as_ptr()) as *const u8), (((*(response)).vdev_id) as i32), (*(response)).connect_resp_type);
    if (((*(response)).connect_resp_type) == ((((5 as i32)) as u32))) {
        return (((4 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 234
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_tsf_stats_for_csa_tlv(mut wmi_hdl: *mut wmi_unified, mut vdev_id: u8) -> u32 {
    let mut cmd: *mut wmi_vdev_get_twt_session_stats_info_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_get_twt_session_stats_info_cmd_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut qdf_status: u32 = 0 as u32;
    buf = wmi_buf_alloc_fl(wmi_hdl, (((8u64)) as u32), ((b"get_tsf_stats_for_csa_tlv\0".as_ptr()) as *const u8), (((240 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((16 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_vdev_get_twt_session_stats_info_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (80412676 as u32);
    (*(cmd)).vdev_id = ((vdev_id) as u32);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"get tsf stats for vdev_id %d\0".as_ptr()) as *const u8), (*(cmd)).vdev_id);
    qdf_status = wmi_unified_cmd_send_fl(wmi_hdl, buf, (((8u64)) as u32), (((253963 as i32)) as u32), ((b"get_tsf_stats_for_csa_tlv\0".as_ptr()) as *const u8), (((257 as i32)) as u32));
    if (((0 as u32)) != (qdf_status)) {
        wmi_buf_free(buf);
    }
    return qdf_status;
}

