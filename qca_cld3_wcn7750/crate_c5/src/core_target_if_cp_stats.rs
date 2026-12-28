// ===========================================================================
// LAYER 1: Module Core Logic — target_if_cp_stats
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/target_if/cp_stats/src/target_if_cp_stats.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 57
unsafe extern "C" fn target_if_infra_cp_stats_twt_event_free(mut ev: *mut infra_cp_stats_event) {
    __qdf_mem_free((((*(ev)).twt_infra_cp_stats) as *mut core::ffi::c_void));
    (*(ev)).twt_infra_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_infra_cp_stats_event);
}

// source line 72
unsafe extern "C" fn target_if_infra_cp_stats_twt_event_alloc(mut ev: *mut infra_cp_stats_event) -> u32 {
    (*(ev)).twt_infra_cp_stats = ((__qdf_mem_malloc((56 as u64), ((b"target_if_infra_cp_stats_twt_event_alloc\0".as_ptr()) as *const u8), (((76 as i32)) as u32))) as *mut twt_infra_cp_stats_event);
    if (!(!((*(ev)).twt_infra_cp_stats).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mem alloc failed for ev.twt_infra_cp_stats\0".as_ptr()) as *const u8), ((b"target_if_infra_cp_stats_twt_event_alloc\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 104
unsafe extern "C" fn target_if_infra_cp_stats_rrm_sta_stats_event_free(mut ev: *mut infra_cp_stats_event) {
    __qdf_mem_free((((*(ev)).sta_stats) as *mut core::ffi::c_void));
    (*(ev)).sta_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cp_sta_stats);
}

// source line 112
unsafe extern "C" fn target_if_infra_cp_stats_rrm_sta_stats_event_alloc(mut ev: *mut infra_cp_stats_event) -> u32 {
    (*(ev)).sta_stats = ((__qdf_mem_malloc((36u64), ((b"target_if_infra_cp_stats_rrm_sta_stats_event_alloc\0".as_ptr()) as *const u8), (((116 as i32)) as u32))) as *mut cp_sta_stats);
    if (!(!((*(ev)).sta_stats).is_null())) {
        return (((2 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 132
unsafe extern "C" fn target_if_infra_cp_stats_bmiss_event_free(mut ev: *mut infra_cp_stats_event) {
    __qdf_mem_free((((*(ev)).bmiss_infra_cp_stats) as *mut core::ffi::c_void));
    (*(ev)).bmiss_infra_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bmiss_infra_cp_stats_event);
}

// source line 147
unsafe extern "C" fn target_if_infra_cp_stats_bmiss_event_alloc(mut ev: *mut infra_cp_stats_event) -> u32 {
    (*(ev)).bmiss_infra_cp_stats = ((__qdf_mem_malloc((132u64), ((b"target_if_infra_cp_stats_bmiss_event_alloc\0".as_ptr()) as *const u8), (((150 as i32)) as u32))) as *mut bmiss_infra_cp_stats_event);
    if (!(!((*(ev)).bmiss_infra_cp_stats).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mem alloc failed for ev.bmiss_infra_cp_stats\0".as_ptr()) as *const u8), ((b"target_if_infra_cp_stats_bmiss_event_alloc\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 179
unsafe extern "C" fn target_if_infra_cp_stats_event_free(mut ev: *mut infra_cp_stats_event) {
    target_if_infra_cp_stats_twt_event_free(ev);
    target_if_infra_cp_stats_bmiss_event_free(ev);
    target_if_infra_cp_stats_rrm_sta_stats_event_free(ev);
}

// source line 195
unsafe extern "C" fn target_if_infra_cp_stats_event_alloc(mut ev: *mut infra_cp_stats_event) -> u32 {
    let mut status: u32 = target_if_infra_cp_stats_twt_event_alloc(ev);
    if (((0 as u32)) != (status)) {
        return (((2 as i32)) as u32);
    }
    status = target_if_infra_cp_stats_bmiss_event_alloc(ev);
    if (((0 as u32)) != (status)) {
        return (((2 as i32)) as u32);
    }
    status = target_if_infra_cp_stats_rrm_sta_stats_event_alloc(ev);
    if (((0 as u32)) != (status)) {
        return (((2 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 225
unsafe extern "C" fn target_if_extract_infra_cp_stats_event(mut wmi_hdl: *mut wmi_unified, mut data: *mut u8, mut data_len: u32, mut ev: *mut infra_cp_stats_event) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut more_flag: u32 = (0 as u32);
    status = wmi_unified_extract_cp_stats_more_pending(wmi_hdl, ((data) as *mut core::ffi::c_void), (((&raw mut (more_flag))) as *mut u32));
    status = wmi_unified_extract_infra_cp_stats(wmi_hdl, ((data) as *mut core::ffi::c_void), data_len, ev);
    __qdf_trace_noop((((98 as i32)) as u32), ((b"request_id %d\0".as_ptr()) as *const u8), (*(ev)).request_id);
    return (0 as u32);
}

// source line 253
unsafe extern "C" fn target_if_infra_cp_stats_event_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut datalen: u32) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut ev: infra_cp_stats_event = core::mem::zeroed::<infra_cp_stats_event>();
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut rx_ops: *mut wlan_lmac_if_cp_stats_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_cp_stats_rx_ops);
    '__lbl_end: {
        ev = { let mut __init: infra_cp_stats_event = core::mem::zeroed();
__init.action = (0 as u32);
__init };
        __qdf_trace_noop((((98 as i32)) as u32), ((b"Enter\0".as_ptr()) as *const u8));
        if (((!(!(scn).is_null()))) || ((!(!(data).is_null())))) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scn: 0x%pK, data: 0x%pK\0".as_ptr()) as *const u8), ((b"target_if_infra_cp_stats_event_handler\0".as_ptr()) as *const u8), scn, data);
            return ((22 as i32)).wrapping_neg();
        }
        psoc = target_if_get_psoc_from_scn_hdl(scn);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"target_if_infra_cp_stats_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        rx_ops = target_if_cp_stats_get_rx_ops(psoc);
        if (((!(!(rx_ops).is_null()))) || ((!(((*(rx_ops)).process_stats_event).is_some())))) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: callback not registered\0".as_ptr()) as *const u8), ((b"target_if_infra_cp_stats_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
        if (!(!(wmi_handle).is_null())) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_infra_cp_stats_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        status = target_if_infra_cp_stats_event_alloc((((&raw mut (ev))) as *mut infra_cp_stats_event));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Alloc event mem failed\0".as_ptr()) as *const u8), ((b"target_if_infra_cp_stats_event_handler\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        status = target_if_extract_infra_cp_stats_event(wmi_handle, data, datalen, (((&raw mut (ev))) as *mut infra_cp_stats_event));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: extract event failed\0".as_ptr()) as *const u8), ((b"target_if_infra_cp_stats_event_handler\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        status = (((*(rx_ops)).process_infra_stats_event).unwrap_unchecked())(psoc, (((&raw mut (ev))) as *mut infra_cp_stats_event));
    } // label: end
    target_if_infra_cp_stats_event_free((((&raw mut (ev))) as *mut infra_cp_stats_event));
    return qdf_status_to_os_return(status);
    0 as i32
}

// source line 325
unsafe extern "C" fn target_if_ll_sap_twt_session_params(mut psoc: *mut wlan_objmgr_psoc, mut evt_buf: *mut u8, mut params: *mut twt_session_stats_event_param, mut twt_params: *mut twt_session_stats_info) -> u32 {
    if target_if_ll_sap_is_twt_event_type_query_rsp(psoc, evt_buf, params, twt_params) {
        target_if_ll_sap_continue_csa_after_tsf_rsp(psoc, twt_params);
        return (0 as u32);
    }
    return (((4 as i32)) as u32);
}

// source line 355
unsafe extern "C" fn target_if_twt_session_params_event_handler(mut scn: *mut core::ffi::c_void, mut evt_buf: *mut u8, mut evt_data_len: u32) -> i32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut peer_obj: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut wmi_hdl: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut twt_params: twt_session_stats_info = core::mem::zeroed::<twt_session_stats_info>();
    let mut params: twt_session_stats_event_param = { let mut __init: twt_session_stats_event_param = core::mem::zeroed();
__init.pdev_id = (0 as u32);
__init };
    let mut peer_cp_stats: *mut peer_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_cp_stats);
    let mut i: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    let mut ev: u32 = 0 as u32;
    let mut val: cdp_config_param_t = { let mut __init: cdp_config_param_t = core::mem::zeroed();
__init.cdp_peer_param_nawds = ((0 as i32)) != 0;
__init };
    let mut soc_txrx_handle: *mut cdp_soc_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_soc_t);
    let mut rx_ops: *mut wlan_lmac_if_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_rx_ops);
    __qdf_trace_noop((((73 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    if (((!(!(scn).is_null()))) || ((!(!(evt_buf).is_null())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scn: 0x%pK, evt_buf: 0x%pK\0".as_ptr()) as *const u8), ((b"target_if_twt_session_params_event_handler\0".as_ptr()) as *const u8), scn, evt_buf);
        return ((22 as i32)).wrapping_neg();
    }
    psoc = target_if_get_psoc_from_scn_hdl(scn);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc object is null!\0".as_ptr()) as *const u8), ((b"target_if_twt_session_params_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    soc_txrx_handle = ((wlan_psoc_get_dp_handle(psoc)) as *mut cdp_soc_t);
    if (!(!(soc_txrx_handle).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    wmi_hdl = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_hdl).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null!\0".as_ptr()) as *const u8), ((b"target_if_twt_session_params_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    rx_ops = wlan_psoc_get_lmac_if_rxops(psoc);
    if (!(!(rx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No valid twt session stats rx ops\0".as_ptr()) as *const u8), ((b"target_if_twt_session_params_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    status = wmi_extract_twt_session_stats_event(wmi_hdl, evt_buf, (((&raw mut (params))) as *mut twt_session_stats_event_param));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Could not extract twt session stats event\0".as_ptr()) as *const u8), ((b"target_if_twt_session_params_event_handler\0".as_ptr()) as *const u8));
        return qdf_status_to_os_return(status);
    }
    if (((params).num_sessions) > ((((1 as i32)) as u32))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Number of twt sessions exceeded, num:%d max:%d\0".as_ptr()) as *const u8), ((b"target_if_twt_session_params_event_handler\0".as_ptr()) as *const u8), (params).num_sessions, (1 as i32));
        return ((22 as i32)).wrapping_neg();
    }
    status = target_if_ll_sap_twt_session_params(psoc, evt_buf, (((&raw mut (params))) as *mut twt_session_stats_event_param), (((&raw mut (twt_params))) as *mut twt_session_stats_info));
    if (((0 as u32)) == (status)) {
        return (0 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((params).num_sessions))) { break '__kf_loop_1; }
            status = wmi_extract_twt_session_stats_data(wmi_hdl, evt_buf, (((&raw mut (params))) as *mut twt_session_stats_event_param), (((&raw mut (twt_params))) as *mut twt_session_stats_info), ((i) as u32));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to extract twt params for idx %d\0".as_ptr()) as *const u8), ((b"target_if_twt_session_params_event_handler\0".as_ptr()) as *const u8), i);
                return ((22 as i32)).wrapping_neg();
            }
            peer_obj = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut ((twt_params).peer_mac).bytes)) as *mut u8), (((38 as i32)) as u32));
            if (!(!(peer_obj).is_null())) {
                qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer obj not found for %pM\0".as_ptr()) as *const u8), ((b"target_if_twt_session_params_event_handler\0".as_ptr()) as *const u8), (((&raw mut ((twt_params).peer_mac).bytes)) as *mut u8));
                continue '__kf_loop_1;
            }
            ev = (twt_params).event_type;
            if ((ev) == ((((1 as i32)) as u32))) {
                (val).cdp_peer_param_in_twt = ((1 as i32)) != 0;
            } else {
                if ((ev) == ((((2 as i32)) as u32))) {
                    (val).cdp_peer_param_in_twt = ((0 as i32)) != 0;
                }
            }
            cdp_txrx_set_peer_param(soc_txrx_handle, (((twt_params).vdev_id) as u8), (((&raw mut ((twt_params).peer_mac).bytes)) as *mut u8), (((3 as i32)) as u32), val);
            peer_cp_stats = wlan_cp_stats_get_peer_stats_obj(peer_obj);
            if (!(!(peer_cp_stats).is_null())) {
                qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer_cp_stats is null\0".as_ptr()) as *const u8), ((b"target_if_twt_session_params_event_handler\0".as_ptr()) as *const u8));
                continue '__kf_loop_1;
            }
            wlan_cp_stats_peer_obj_lock(peer_cp_stats);
            ((((*(rx_ops)).cp_stats_rx_ops).twt_get_session_param_resp).unwrap_unchecked())(psoc, (((&raw mut (twt_params))) as *mut twt_session_stats_info));
            wlan_cp_stats_peer_obj_unlock(peer_cp_stats);
            wlan_objmgr_peer_release_ref(peer_obj, (((38 as i32)) as u32));
        }
    }
    return (0 as i32);
}

// source line 466
unsafe extern "C" fn target_if_cp_stats_register_twt_session_event(mut wmi_handle: *mut wmi_unified) -> u32 {
    let mut ret_val: u32 = wmi_unified_register_event_handler(wmi_handle, (((197 as i32)) as u32), Some(target_if_twt_session_params_event_handler), (0 as u8));
    return ret_val;
}

// source line 479
unsafe extern "C" fn target_if_cp_stats_unregister_twt_session_event(mut wmi_handle: *mut wmi_unified) {
    wmi_unified_unregister_event_handler(wmi_handle, (((197 as i32)) as u32));
}

// source line 499
unsafe extern "C" fn target_if_cp_stats_infra_register_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut wmi_handle: *mut wmi_unified) -> u32 {
    let mut ret_val: u32 = 0 as u32;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL!\0".as_ptr()) as *const u8), ((b"target_if_cp_stats_infra_register_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_cp_stats_infra_register_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ret_val = wmi_unified_register_event_handler(wmi_handle, (((238 as i32)) as u32), Some(target_if_infra_cp_stats_event_handler), (0 as u8));
    if (((0 as u32)) != (ret_val)) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register for pdev_cp_fwstats_event\0".as_ptr()) as *const u8), ((b"target_if_cp_stats_infra_register_event_handler\0".as_ptr()) as *const u8));
        return ret_val;
    }
    return (0 as u32);
}

// source line 535
unsafe extern "C" fn target_if_cp_stats_register_event_handler(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut ret_val: u32 = 0 as u32;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL!\0".as_ptr()) as *const u8), ((b"target_if_cp_stats_register_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_cp_stats_register_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ret_val = target_if_cp_stats_infra_register_event_handler(psoc, wmi_handle);
    if (((0 as u32)) != (ret_val)) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register for pdev_cp_fwstats_event\0".as_ptr()) as *const u8), ((b"target_if_cp_stats_register_event_handler\0".as_ptr()) as *const u8));
        return ret_val;
    }
    ret_val = target_if_cp_stats_register_twt_session_event(wmi_handle);
    if (((0 as u32)) != (ret_val)) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register twt session stats event\0".as_ptr()) as *const u8), ((b"target_if_cp_stats_register_event_handler\0".as_ptr()) as *const u8));
        return ret_val;
    }
    return (0 as u32);
}

// source line 568
unsafe extern "C" fn target_if_cp_stats_unregister_event_handler(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL!\0".as_ptr()) as *const u8), ((b"target_if_cp_stats_unregister_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_cp_stats_unregister_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_unified_unregister_event_handler(wmi_handle, (((238 as i32)) as u32));
    target_if_cp_stats_unregister_twt_session_event(wmi_handle);
    return (0 as u32);
}

// source line 598
unsafe extern "C" fn target_if_infra_cp_stats_req(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut infra_cp_stats_cmd_info) -> u32 {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null.\0".as_ptr()) as *const u8), ((b"target_if_infra_cp_stats_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    return wmi_unified_infra_cp_stats_request_send(wmi_handle, req);
}

// source line 613
unsafe extern "C" fn target_if_register_infra_cp_stats_txops(mut tx_ops: *mut wlan_lmac_if_cp_stats_tx_ops) {
    (*(tx_ops)).send_req_infra_cp_stats = Some(target_if_infra_cp_stats_req);
}

// source line 653
unsafe extern "C" fn target_if_register_telemetry_cp_stats_txops(mut tx_ops: *mut wlan_lmac_if_cp_stats_tx_ops) {
}

// source line 659
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_cp_stats_is_service_cstats_enabled(mut psoc: *mut wlan_objmgr_psoc, mut is_fw_support_cstats: *mut bool) -> u32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL!\0".as_ptr()) as *const u8), ((b"target_if_cp_stats_is_service_cstats_enabled\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_cp_stats_is_service_cstats_enabled\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (*(is_fw_support_cstats)) = wmi_service_enabled(wmi_handle, (((319 as i32)) as u32));
    return (0 as u32);
}

// source line 682
unsafe extern "C" fn target_if_cp_stats_enable_cstats(mut psoc: *mut wlan_objmgr_psoc, mut param_val: u32, mut mac_id: u8) -> u32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut params: pdev_params = { let mut __init: pdev_params = core::mem::zeroed();
__init.param_id = (0 as u32);
__init };
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_cp_stats_enable_cstats\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (params).param_id = (((242 as i32)) as u32);
    (params).param_value = param_val;
    return wmi_unified_pdev_param_send(wmi_handle, (((&raw mut (params))) as *mut pdev_params), mac_id);
}

// source line 708
unsafe extern "C" fn target_if_register_cstats_enable_txops(mut ops: *mut wlan_lmac_if_cp_stats_tx_ops) {
    (*(ops)).send_cstats_enable = Some(target_if_cp_stats_enable_cstats);
}

// source line 720
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_cp_stats_register_tx_ops(mut tx_ops: *mut wlan_lmac_if_tx_ops) -> u32 {
    let mut cp_stats_tx_ops: *mut wlan_lmac_if_cp_stats_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_cp_stats_tx_ops);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: lmac tx ops is NULL!\0".as_ptr()) as *const u8), ((b"target_if_cp_stats_register_tx_ops\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    cp_stats_tx_ops = (((&raw mut (*(tx_ops)).cp_stats_tx_ops)) as *mut wlan_lmac_if_cp_stats_tx_ops);
    if (!(!(cp_stats_tx_ops).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: lmac tx ops is NULL!\0".as_ptr()) as *const u8), ((b"target_if_cp_stats_register_tx_ops\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    target_if_register_cstats_enable_txops(cp_stats_tx_ops);
    target_if_register_infra_cp_stats_txops(cp_stats_tx_ops);
    target_if_register_telemetry_cp_stats_txops(cp_stats_tx_ops);
    (*(cp_stats_tx_ops)).cp_stats_attach = Some(target_if_cp_stats_register_event_handler);
    (*(cp_stats_tx_ops)).cp_stats_detach = Some(target_if_cp_stats_unregister_event_handler);
    (*(cp_stats_tx_ops)).cp_stats_legacy_attach = Some(target_if_cp_stats_register_legacy_event_handler);
    (*(cp_stats_tx_ops)).cp_stats_legacy_detach = Some(target_if_cp_stats_unregister_legacy_event_handler);
    return (0 as u32);
}

