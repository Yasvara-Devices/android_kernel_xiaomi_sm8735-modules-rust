// ===========================================================================
// LAYER 1: Module Core Logic — target_if_ll_sap
// Source: qcom/opensource/wlan/qcacld-3.0/components/target_if/sap/ll_sap/src/target_if_ll_sap.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 31
unsafe extern "C" fn target_if_send_oob_connect_request(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut ll_sap_oob_connect_request) -> u32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut request: wmi_oob_connect_request = core::mem::zeroed::<wmi_oob_connect_request>();
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null.\0".as_ptr()) as *const u8), ((b"target_if_send_oob_connect_request\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (request).vdev_id = (*(req)).vdev_id;
    (request).vdev_available_duration = (*(req)).vdev_available_duration;
    (request).connect_req_type = (*(req)).connect_req_type;
    return wmi_unified_oob_connect_request_send(wmi_handle, request);
}

// source line 51
unsafe extern "C" fn target_if_oob_connect_response_event_handler(mut scn: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut psoc_ll_sap_obj: *mut ll_sap_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ll_sap_psoc_priv_obj);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut rx_ops: *mut wlan_ll_sap_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ll_sap_rx_ops);
    let mut qdf_status: u32 = 0 as u32;
    let mut response: wmi_oob_connect_response_event = core::mem::zeroed::<wmi_oob_connect_response_event>();
    let mut ll_sap_response: ll_sap_oob_connect_response_event = core::mem::zeroed::<ll_sap_oob_connect_response_event>();
    psoc = target_if_get_psoc_from_scn_hdl(scn);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_oob_connect_response_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_oob_connect_response_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    psoc_ll_sap_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((52 as i32)) as u32))) as *mut ll_sap_psoc_priv_obj);
    if (!(!(psoc_ll_sap_obj).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_ll_sap_obj is null\0".as_ptr()) as *const u8), ((b"target_if_oob_connect_response_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    rx_ops = (((&raw mut (*(psoc_ll_sap_obj)).rx_ops)) as *mut wlan_ll_sap_rx_ops);
    if (((!(!(rx_ops).is_null()))) || ((!(((*(rx_ops)).oob_connect_response).is_some())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid ll_sap rx ops\0".as_ptr()) as *const u8), ((b"target_if_oob_connect_response_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    qdf_status = wmi_extract_oob_connect_response_event(wmi_handle, event, len, (((&raw mut (response))) as *mut wmi_oob_connect_response_event));
    if (((0 as u32)) != (qdf_status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: parsing of event failed, %d\0".as_ptr()) as *const u8), ((b"target_if_oob_connect_response_event_handler\0".as_ptr()) as *const u8), qdf_status);
        return ((22 as i32)).wrapping_neg();
    }
    (ll_sap_response).vdev_id = (response).vdev_id;
    (ll_sap_response).connect_resp_type = (response).connect_resp_type;
    (((*(rx_ops)).oob_connect_response).unwrap_unchecked())(psoc, ll_sap_response);
    return (0 as i32);
}

// source line 114
unsafe extern "C" fn target_if_send_audio_transport_switch_resp(mut psoc: *mut wlan_objmgr_psoc, mut req_type: u32, mut status: u32) -> u32 {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null.\0".as_ptr()) as *const u8), ((b"target_if_send_audio_transport_switch_resp\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    return wmi_unified_audio_transport_switch_resp_send(wmi_handle, req_type, status);
}

// source line 131
unsafe extern "C" fn target_if_send_audio_transport_switch_req_event_handler(mut scn: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut psoc_ll_sap_obj: *mut ll_sap_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ll_sap_psoc_priv_obj);
    let mut req_type: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut rx_ops: *mut wlan_ll_sap_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ll_sap_rx_ops);
    let mut qdf_status: u32 = 0 as u32;
    psoc = target_if_get_psoc_from_scn_hdl(scn);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_send_audio_transport_switch_req_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_send_audio_transport_switch_req_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    psoc_ll_sap_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((52 as i32)) as u32))) as *mut ll_sap_psoc_priv_obj);
    if (!(!(psoc_ll_sap_obj).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_ll_sap_obj is null\0".as_ptr()) as *const u8), ((b"target_if_send_audio_transport_switch_req_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    rx_ops = (((&raw mut (*(psoc_ll_sap_obj)).rx_ops)) as *mut wlan_ll_sap_rx_ops);
    if (((!(!(rx_ops).is_null()))) || ((!(((*(rx_ops)).audio_transport_switch_req).is_some())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid ll_sap rx ops\0".as_ptr()) as *const u8), ((b"target_if_send_audio_transport_switch_req_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    qdf_status = wmi_extract_audio_transport_switch_req_event(wmi_handle, event, len, (((&raw mut (req_type))) as *mut u32));
    if (((0 as u32)) != (qdf_status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: parsing of event failed, %d\0".as_ptr()) as *const u8), ((b"target_if_send_audio_transport_switch_req_event_handler\0".as_ptr()) as *const u8), qdf_status);
        return ((22 as i32)).wrapping_neg();
    }
    (((*(rx_ops)).audio_transport_switch_req).unwrap_unchecked())(psoc, req_type);
    return (0 as i32);
}

// source line 192
unsafe extern "C" fn target_if_get_tsf_stats_for_csa(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut ll_sap_psoc_obj: *mut ll_sap_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ll_sap_psoc_priv_obj);
    let mut status: u32 = 0 as u32;
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null.\0".as_ptr()) as *const u8), ((b"target_if_get_tsf_stats_for_csa\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    ll_sap_psoc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((52 as i32)) as u32))) as *mut ll_sap_psoc_priv_obj);
    if (!(!(ll_sap_psoc_obj).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_ll_sap_obj is null\0".as_ptr()) as *const u8), ((b"target_if_get_tsf_stats_for_csa\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = qdf_mc_timer_start((((&raw mut (*(ll_sap_psoc_obj)).tsf_timer)) as *mut qdf_mc_timer_s), (((1000 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to start tsf timer\0".as_ptr()) as *const u8), ((b"target_if_get_tsf_stats_for_csa\0".as_ptr()) as *const u8));
        return status;
    }
    (*(ll_sap_psoc_obj)).timer_vdev_id = vdev_id;
    status = wmi_unified_get_tsf_stats_for_csa(wmi_handle, vdev_id);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get tsf stats for csa\0".as_ptr()) as *const u8), ((b"target_if_get_tsf_stats_for_csa\0".as_ptr()) as *const u8));
        if (((((21 as i32)) as u32)) == (qdf_mc_timer_get_current_state((((&raw mut (*(ll_sap_psoc_obj)).tsf_timer)) as *mut qdf_mc_timer_s)))) {
            qdf_mc_timer_stop((((&raw mut (*(ll_sap_psoc_obj)).tsf_timer)) as *mut qdf_mc_timer_s));
        }
    }
    return status;
}

// source line 234
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_ll_sap_is_twt_event_type_query_rsp(mut psoc: *mut wlan_objmgr_psoc, mut evt_buf: *mut u8, mut params: *mut twt_session_stats_event_param, mut twt_params: *mut twt_session_stats_info) -> bool {
    let mut wmi_hdl: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut status: u32 = (0 as u32);
    let mut ll_sap_psoc_obj: *mut ll_sap_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ll_sap_psoc_priv_obj);
    wmi_hdl = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_hdl).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null!\0".as_ptr()) as *const u8), ((b"target_if_ll_sap_is_twt_event_type_query_rsp\0".as_ptr()) as *const u8));
        return ((16 as i32)) != 0;
    }
    status = wmi_extract_twt_session_stats_data(wmi_hdl, evt_buf, params, twt_params, (0 as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to extract twt params\0".as_ptr()) as *const u8), ((b"target_if_ll_sap_is_twt_event_type_query_rsp\0".as_ptr()) as *const u8));
        ll_sap_psoc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((52 as i32)) as u32))) as *mut ll_sap_psoc_priv_obj);
        if (!(!(ll_sap_psoc_obj).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ll_sap_psoc_obj is null\0".as_ptr()) as *const u8), ((b"target_if_ll_sap_is_twt_event_type_query_rsp\0".as_ptr()) as *const u8));
            return ((0 as i32)) != 0;
        }
        if (((((21 as i32)) as u32)) == (qdf_mc_timer_get_current_state((((&raw mut (*(ll_sap_psoc_obj)).tsf_timer)) as *mut qdf_mc_timer_s)))) {
            return ((1 as i32)) != 0;
        }
        return ((0 as i32)) != 0;
    }
    if (((*(twt_params)).event_type) == ((((4 as i32)) as u32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 276
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_ll_sap_continue_csa_after_tsf_rsp(mut psoc: *mut wlan_objmgr_psoc, mut twt_params: *mut twt_session_stats_info) -> u32 {
    let mut ll_sap_psoc_obj: *mut ll_sap_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ll_sap_psoc_priv_obj);
    let mut rsp: *mut ll_sap_csa_tsf_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ll_sap_csa_tsf_rsp);
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut status: u32 = 0 as u32;
    ll_sap_psoc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((52 as i32)) as u32))) as *mut ll_sap_psoc_priv_obj);
    if (!(!(ll_sap_psoc_obj).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_ll_sap_obj is null\0".as_ptr()) as *const u8), ((b"target_if_ll_sap_continue_csa_after_tsf_rsp\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    rsp = ((__qdf_mem_malloc((64u64), ((b"target_if_ll_sap_continue_csa_after_tsf_rsp\0".as_ptr()) as *const u8), (((294 as i32)) as u32))) as *mut ll_sap_csa_tsf_rsp);
    if (!(!(rsp).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(rsp)).psoc = psoc;
    qdf_mem_copy((((((&raw mut (*(rsp)).twt_params)) as *mut twt_session_stats_info)) as *mut core::ffi::c_void), ((twt_params) as *const core::ffi::c_void), (((52u64)) as u32));
    (msg).bodyptr = ((rsp) as *mut core::ffi::c_void);
    (msg).callback = Some(wlan_ll_lt_sap_continue_csa_after_tsf_rsp);
    (msg).flush_callback = (Option::<unsafe extern "C" fn(*mut scheduler_msg) -> u32>::None);
    status = scheduler_post_message_debug((((73 as i32)) as u32), (((161 as i32)) as u32), (((73 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (307 as i32), ((b"target_if_ll_sap_continue_csa_after_tsf_rsp\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_id %d failed to post tsf stats rsp\0".as_ptr()) as *const u8), ((b"target_if_ll_sap_continue_csa_after_tsf_rsp\0".as_ptr()) as *const u8), (*(twt_params)).vdev_id);
        __qdf_mem_free(((rsp) as *mut core::ffi::c_void));
    }
    return status;
}

// source line 319
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_ll_sap_register_tx_ops(mut tx_ops: *mut wlan_ll_sap_tx_ops) {
    (*(tx_ops)).send_audio_transport_switch_resp = Some(target_if_send_audio_transport_switch_resp);
    (*(tx_ops)).send_oob_connect_request = Some(target_if_send_oob_connect_request);
    (*(tx_ops)).get_tsf_stats_for_csa = Some(target_if_get_tsf_stats_for_csa);
}

// source line 328
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_ll_sap_register_rx_ops(mut rx_ops: *mut wlan_ll_sap_rx_ops) {
    (*(rx_ops)).audio_transport_switch_req = Some(wlan_ll_sap_fw_bearer_switch_req);
    (*(rx_ops)).oob_connect_response = Some(wlan_ll_sap_oob_connect_response);
}

// source line 337
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_ll_sap_register_events(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut ret: u32 = 0 as u32;
    let mut handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: handle is NULL\0".as_ptr()) as *const u8), ((b"target_if_ll_sap_register_events\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ret = wmi_unified_register_event_handler(handle, (((276 as i32)) as u32), Some(target_if_send_audio_transport_switch_req_event_handler), (((2 as i32)) as u8));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: audio_transport_switch_req_event_handler registration failed\0".as_ptr()) as *const u8), ((b"target_if_ll_sap_register_events\0".as_ptr()) as *const u8));
        return ret;
    }
    ret = wmi_unified_register_event_handler(handle, (((277 as i32)) as u32), Some(target_if_oob_connect_response_event_handler), (((2 as i32)) as u8));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: oob_connect_response_event_handler registration failed\0".as_ptr()) as *const u8), ((b"target_if_ll_sap_register_events\0".as_ptr()) as *const u8));
    }
    return ret;
}

// source line 369
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_ll_sap_deregister_events(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut ret: u32 = 0 as u32;
    let mut handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: handle is NULL\0".as_ptr()) as *const u8), ((b"target_if_ll_sap_deregister_events\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ret = wmi_unified_unregister_event_handler(handle, (((276 as i32)) as u32));
    ret = wmi_unified_unregister_event_handler(handle, (((277 as i32)) as u32));
    return ret;
}

