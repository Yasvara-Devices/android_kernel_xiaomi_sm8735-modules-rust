// ===========================================================================
// LAYER 1: Module Core Logic — wlan_ll_sap_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/sap/ll_sap/dispatcher/src/wlan_ll_sap_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 35
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ll_lt_sap_bearer_switch_get_id(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return ll_lt_sap_bearer_switch_get_id(psoc);
}

// source line 41
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ll_lt_sap_switch_bearer_to_ble(mut psoc: *mut wlan_objmgr_psoc, mut bs_request: *mut wlan_bearer_switch_request) -> u32 {
    return ll_lt_sap_switch_bearer_to_ble(psoc, bs_request);
}

// source line 48
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ll_lt_sap_extract_ll_sap_cap(mut psoc: *mut wlan_objmgr_psoc) {
    ll_lt_sap_extract_ll_sap_cap(psoc);
}

// source line 54
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ll_lt_sap_switch_bearer_to_wlan(mut psoc: *mut wlan_objmgr_psoc, mut bs_request: *mut wlan_bearer_switch_request) -> u32 {
    return ll_lt_sap_switch_bearer_to_wlan(psoc, bs_request);
}

// source line 62
unsafe extern "C" fn connect_start_bearer_switch_requester_cb(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut request_id: u32, mut status: u32, mut req_value: u32, mut request_params: *mut core::ffi::c_void) {
    let mut cm_id: u32 = req_value;
    wlan_cm_bearer_switch_resp(psoc, vdev_id, cm_id, status);
}

// source line 74
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ll_sap_switch_bearer_on_sta_connect_start(mut psoc: *mut wlan_objmgr_psoc, mut scan_list: *mut qdf_list_s, mut vdev_id: u8, mut cm_id: u32) -> u32 {
    let mut scan_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut ch_freq: u32 = 0 as u32;
    let mut entry: *mut scan_cache_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut ll_lt_sap_freq: u32 = 0 as u32;
    let mut is_bearer_switch_required: bool = false;
    let mut status: u32 = 0 as u32;
    let mut ll_lt_sap_vdev_id: u8 = 0 as u8;
    '__lbl_rel_ref: {
        scan_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
        cur_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
        next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
        ch_freq = (0 as u32);
        is_bearer_switch_required = ((0 as i32)) != 0;
        status = (((6 as i32)) as u32);
        ll_lt_sap_vdev_id = wlan_policy_mgr_get_ll_lt_sap_vdev_id(psoc);
        if ((((ll_lt_sap_vdev_id) as i32)) == ((255 as i32))) {
            return status;
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, ll_lt_sap_vdev_id, (((105 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            return status;
        }
        if (((!(!(scan_list).is_null()))) || ((!((qdf_list_size(scan_list)) != 0)))) {
            break '__lbl_rel_ref;
        }
        ll_lt_sap_freq = policy_mgr_get_ll_lt_sap_freq(psoc);
        qdf_list_peek_front(scan_list, (((&raw mut (cur_node))) as *mut *mut list_head));
        '__kf_loop_1: while !(cur_node).is_null() {
            qdf_list_peek_next(scan_list, cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
            scan_node = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut scan_cache_node) };
            entry = (*(scan_node)).entry;
            ch_freq = ((*(entry)).channel).chan_freq;
            if policy_mgr_2_freq_always_on_same_mac(psoc, ch_freq, ll_lt_sap_freq) {
                __qdf_trace_noop((((161 as i32)) as u32), ((b"Scan list has BSS of freq %d on same mac with ll_lt sap %d\0".as_ptr()) as *const u8), ch_freq, ll_lt_sap_freq);
                is_bearer_switch_required = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
            ch_freq = (0 as u32);
            cur_node = next_node;
            next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
        }
        if (!(is_bearer_switch_required)) {
            break '__lbl_rel_ref;
        }
        status = ll_lt_sap_switch_bearer(psoc, vdev_id, (0 as u32), (0 as u32), Some(connect_start_bearer_switch_requester_cb), cm_id, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    } // label: rel_ref
    wlan_objmgr_vdev_release_ref(vdev, (((105 as i32)) as u32));
    return status;
    0 as u32
}

// source line 142
unsafe extern "C" fn connect_complete_bearer_switch_requester_cb(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut request_id: u32, mut status: u32, mut req_value: u32, mut request_params: *mut core::ffi::c_void) {
}

// source line 153
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ll_sap_switch_bearer_on_sta_connect_complete(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    let mut status: u32 = (((6 as i32)) as u32);
    let mut ll_lt_sap_vdev_id: u8 = wlan_policy_mgr_get_ll_lt_sap_vdev_id(psoc);
    if ((((ll_lt_sap_vdev_id) as i32)) == ((255 as i32))) {
        return status;
    }
    status = ll_lt_sap_switch_bearer(psoc, vdev_id, (((1 as i32)) as u32), (0 as u32), Some(connect_complete_bearer_switch_requester_cb), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        return (((6 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 177
unsafe extern "C" fn ll_sap_csa_bearer_switch_requester_cb(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut request_id: u32, mut status: u32, mut req_value: u32, mut request_params: *mut core::ffi::c_void) {
    wlan_ll_sap_csa_bearer_switch_rsp(vdev_id);
}

// source line 188
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ll_sap_switch_bearer_on_ll_sap_csa(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    return ll_lt_sap_switch_bearer(psoc, vdev_id, (0 as u32), (((1 as i32)) as u32), Some(ll_sap_csa_bearer_switch_requester_cb), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 199
unsafe extern "C" fn wlan_ll_sap_csa_complete_bearer_switch_requester_cb(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut request_id: u32, mut status: u32, mut req_value: u32, mut request_params: *mut core::ffi::c_void) {
}

// source line 210
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ll_sap_switch_bearer_on_ll_sap_csa_complete(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    return ll_lt_sap_switch_bearer(psoc, vdev_id, (((1 as i32)) as u32), (((1 as i32)) as u32), Some(wlan_ll_sap_csa_complete_bearer_switch_requester_cb), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 221
unsafe extern "C" fn wlan_ll_sap_stop_ap_bearer_switch_requester_cb(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut request_id: u32, mut status: u32, mut req_value: u32, mut request_params: *mut core::ffi::c_void) {
}

// source line 232
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ll_sap_switch_bearer_on_stop_ap(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    return ll_lt_sap_switch_bearer(psoc, vdev_id, (0 as u32), (((5 as i32)) as u32), Some(wlan_ll_sap_stop_ap_bearer_switch_requester_cb), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 243
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ll_lt_sap_get_freq_list(mut psoc: *mut wlan_objmgr_psoc, mut freq_list: *mut wlan_ll_lt_sap_freq_list, mut vdev_id: u8, mut csa_src: u32) -> u32 {
    return ll_lt_sap_get_freq_list(psoc, freq_list, vdev_id, csa_src);
}

// source line 253
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ll_lt_sap_override_freq(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u32, mut chan_freq: u32) -> u32 {
    let mut freq: u32 = 0 as u32;
    '__lbl_get_valid_freq: {
        if (!(policy_mgr_is_vdev_ll_lt_sap(psoc, vdev_id))) {
            return chan_freq;
        }
        if wlan_reg_is_24ghz_ch_freq(chan_freq) {
            break '__lbl_get_valid_freq;
        }
        if (!((policy_mgr_get_connection_count_with_ch_freq(chan_freq)) != 0)) {
            return chan_freq;
        }
    } // label: get_valid_freq
    freq = ll_lt_sap_get_valid_freq(psoc, ((vdev_id) as u8), (0 as u32), (0 as u32));
    __qdf_trace_noop((((161 as i32)) as u32), ((b"Vdev %d ll_lt_sap old freq %d new freq %d\0".as_ptr()) as *const u8), vdev_id, chan_freq, freq);
    return freq;
    0 as u32
}

// source line 281
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_ll_lt_sap_restart_freq(mut pdev: *mut wlan_objmgr_pdev, mut chan_freq: u32, mut vdev_id: u8, mut csa_reason: *mut u32) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut restart_freq: u32 = 0 as u32;
    '__lbl_get_new_ll_lt_sap_freq: {
        psoc = wlan_pdev_get_psoc(pdev);
        if (((((wlan_reg_is_disable_in_secondary_list_for_freq(pdev, chan_freq)) as i32)) != 0) && ((!(utils_dfs_is_freq_in_nol(pdev, chan_freq))))) {
            (*(csa_reason)) = (((11 as i32)) as u32);
            break '__lbl_get_new_ll_lt_sap_freq;
        } else {
            if wlan_reg_is_passive_for_freq(pdev, chan_freq) {
                (*(csa_reason)) = (((12 as i32)) as u32);
                break '__lbl_get_new_ll_lt_sap_freq;
            } else {
                if (!(policy_mgr_is_sap_freq_allowed(psoc, wlan_get_opmode_from_vdev_id(pdev, vdev_id), chan_freq))) {
                    (*(csa_reason)) = (((6 as i32)) as u32);
                    break '__lbl_get_new_ll_lt_sap_freq;
                } else {
                    if __policy_mgr_is_ll_lt_sap_restart_required(psoc, chan_freq, ((b"wlan_get_ll_lt_sap_restart_freq\0".as_ptr()) as *const u8)) {
                        (*(csa_reason)) = (((5 as i32)) as u32);
                        break '__lbl_get_new_ll_lt_sap_freq;
                    }
                }
            }
        }
        return chan_freq;
    } // label: get_new_ll_lt_sap_freq
    restart_freq = ll_lt_sap_get_valid_freq(psoc, vdev_id, (0 as u32), (0 as u32));
    __qdf_trace_noop((((161 as i32)) as u32), ((b"vdev %d old freq %d restart freq %d CSA reason %d \0".as_ptr()) as *const u8), ((vdev_id) as i32), chan_freq, restart_freq, (*(csa_reason)));
    return restart_freq;
    0 as u32
}

// source line 317
unsafe extern "C" fn fw_bearer_switch_requester_cb(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut request_id: u32, mut status: u32, mut req_value: u32, mut request_params: *mut core::ffi::c_void) {
}

// source line 331
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ll_sap_fw_bearer_switch_req(mut psoc: *mut wlan_objmgr_psoc, mut req_type: u32) -> u32 {
    let mut bs_request: wlan_bearer_switch_request = { let mut __init: wlan_bearer_switch_request = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    let mut status: u32 = 0 as u32;
    let mut ll_lt_sap_vdev_id: u8 = wlan_policy_mgr_get_ll_lt_sap_vdev_id(psoc);
    (bs_request).vdev_id = ll_lt_sap_vdev_id;
    (bs_request).request_id = ll_lt_sap_bearer_switch_get_id(psoc);
    (bs_request).req_type = req_type;
    (bs_request).source = (((2 as i32)) as u32);
    (bs_request).requester_cb = Some(fw_bearer_switch_requester_cb);
    if ((req_type) == ((((1 as i32)) as u32))) {
        status = ll_lt_sap_switch_bearer_to_wlan(psoc, (((&raw mut (bs_request))) as *mut wlan_bearer_switch_request));
    } else {
        status = ll_lt_sap_switch_bearer_to_ble(psoc, (((&raw mut (bs_request))) as *mut wlan_bearer_switch_request));
    }
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d Bearer req failed type %d\0".as_ptr()) as *const u8), ((b"wlan_ll_sap_fw_bearer_switch_req\0".as_ptr()) as *const u8), ((ll_lt_sap_vdev_id) as i32), req_type);
        ll_lt_sap_deliver_audio_transport_switch_resp_to_fw(psoc, req_type, (0 as u32));
        return (((4 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 363
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ll_sap_oob_connect_response(mut psoc: *mut wlan_objmgr_psoc, mut rsp: ll_sap_oob_connect_response_event) -> u32 {
    let mut osif_cbk: *mut ll_sap_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ll_sap_ops);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut i: u8 = 0 as u8;
    let mut ll_sap_obj: *mut ll_sap_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ll_sap_vdev_priv_obj);
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (rsp).vdev_id, (((105 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev %d for oob connect response\0".as_ptr()) as *const u8), ((b"wlan_ll_sap_oob_connect_response\0".as_ptr()) as *const u8), (((rsp).vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    ll_sap_obj = ll_sap_get_vdev_priv_obj(vdev);
    if (!(!(ll_sap_obj).is_null())) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d ll_sap obj null\0".as_ptr()) as *const u8), ((b"wlan_ll_sap_oob_connect_response\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return (((4 as i32)) as u32);
    }
    osif_cbk = ll_sap_get_osif_cbk();
    if (((!(!(osif_cbk).is_null()))) || ((!(((*(osif_cbk)).ll_sap_send_high_ap_availability_resp_cb).is_some())))) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid high ap availability ops\0".as_ptr()) as *const u8), ((b"wlan_ll_sap_oob_connect_response\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            if (((((*((((&raw mut (*(ll_sap_obj)).high_ap_availability_cookie)) as *mut u16)).wrapping_offset((i) as isize))) as i32)) == ((65535 as i32))) {
                continue '__kf_loop_1;
            }
            (((*(osif_cbk)).ll_sap_send_high_ap_availability_resp_cb).unwrap_unchecked())(vdev, (rsp).connect_resp_type, (*((((&raw mut (*(ll_sap_obj)).high_ap_availability_cookie)) as *mut u16)).wrapping_offset((i) as isize)));
            if (((((rsp).connect_resp_type) == ((((3 as i32)) as u32)))) || ((((rsp).connect_resp_type) == ((((4 as i32)) as u32))))) {
                (*((((&raw mut (*(ll_sap_obj)).high_ap_availability_cookie)) as *mut u16)).wrapping_offset((i) as isize)) = (((65535 as i32)) as u16);
                ll_lt_sap_high_ap_availability_ser_cmd_remove(vdev, (((31 as i32)) as u32));
            }
        }
    }
    wlan_objmgr_vdev_release_ref(vdev, (((105 as i32)) as u32));
    return (0 as u32);
}

// source line 428
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ll_lt_sap_get_mcs(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut mcs_set: *mut u8) {
    if (!(policy_mgr_is_vdev_ll_lt_sap(psoc, ((vdev_id) as u32)))) {
        return;
    }
    {
        (*(mcs_set).wrapping_offset(((0 as i32)) as isize)) = (((15 as i32)) as u8);
        (*(mcs_set).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
    }
}

// source line 439
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ll_sap_get_target_tsf(mut vdev: *mut wlan_objmgr_vdev, mut get_tsf: u32) -> u64 {
    let mut ll_sap_obj: *mut ll_sap_vdev_priv_obj = ll_sap_get_vdev_priv_obj(vdev);
    if (!(!(ll_sap_obj).is_null())) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d ll_sap obj null\0".as_ptr()) as *const u8), ((b"wlan_ll_sap_get_target_tsf\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        wlan_objmgr_vdev_release_ref(vdev, (((105 as i32)) as u32));
        return (((4 as i32)) as u64);
    }
    match ((get_tsf) as i128) {
        0 => '__kf_sw_1: {
            return ((*(ll_sap_obj)).target_tsf).twt_target_tsf;
        },
        1 => '__kf_sw_1: {
            if (((*(ll_sap_obj)).target_tsf).twt_target_tsf) != 0 {
                return ((*(ll_sap_obj)).target_tsf).twt_target_tsf;
            } else {
                return ((*(ll_sap_obj)).target_tsf).non_twt_target_tsf;
            }
        },
        2 => '__kf_sw_1: {
            return ((*(ll_sap_obj)).target_tsf).non_twt_target_tsf;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as u64);
}

// source line 469
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ll_sap_get_cu_for_freq(mut pdev: *mut wlan_objmgr_pdev, mut ch_freq: u32) -> u32 {
    let mut cu: u32 = (0 as u32);
    let mut rx_clear_count: u32 = (0 as u32);
    let mut ch_stats: *mut channel_status = (core::ptr::null_mut::<core::ffi::c_void>() as *mut channel_status);
    ch_stats = ucfg_mc_cp_stats_get_channel_status(pdev, ch_freq);
    if (!(!(ch_stats).is_null())) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Stats not found for freq %d\0".as_ptr()) as *const u8), ((b"wlan_ll_sap_get_cu_for_freq\0".as_ptr()) as *const u8), ch_freq);
        return cu;
    }
    if (!(((*(ch_stats)).cycle_count) != 0)) {
        __qdf_trace_noop((((161 as i32)) as u32), ((b"Stats not valid for freq %d as cc is 0\0".as_ptr()) as *const u8), ch_freq);
        return cu;
    }
    if (((*(ch_stats)).rx_clear_count) > ((((*(ch_stats)).tx_frame_count).wrapping_add((*(ch_stats)).bss_rx_cycle_count)))) {
        rx_clear_count = (((((*(ch_stats)).rx_clear_count).wrapping_sub((*(ch_stats)).tx_frame_count))).wrapping_sub((*(ch_stats)).bss_rx_cycle_count));
    } else {
        rx_clear_count = (*(ch_stats)).rx_clear_count;
    }
    cu = { let __a: u32 = ((rx_clear_count).wrapping_mul((((100 as i32)) as u32))); let __b: u32 = (*(ch_stats)).cycle_count; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    __qdf_trace_noop((((161 as i32)) as u32), ((b"cu: %u, rx_cc %u, tx_fc %u, bss_rx_cc %u cc %d\0".as_ptr()) as *const u8), cu, (*(ch_stats)).rx_clear_count, (*(ch_stats)).tx_frame_count, (*(ch_stats)).bss_rx_cycle_count, (*(ch_stats)).cycle_count);
    return cu;
}

// source line 503
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ll_sap_get_cur_freq_unused_cu(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    return ll_sap_get_cur_freq_unused_cu(psoc, vdev_id);
}

// source line 510
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ll_sap_set_cur_freq_unused_cu(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut unused_cu: u32) -> u32 {
    return ll_sap_set_cur_freq_unused_cu(psoc, vdev_id, unused_cu);
}

// source line 517
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ll_sap_is_start_bss_in_progress(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> bool {
    return ll_sap_is_start_bss_in_progress(psoc, vdev_id);
}

// source line 524
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ll_sap_set_start_bss_in_progress(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut start_bss: bool) -> u32 {
    return ll_sap_set_start_bss_in_progress(psoc, vdev_id, start_bss);
}

// source line 531
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ll_sap_get_target_tsf_for_vdev_restart(mut vdev: *mut wlan_objmgr_vdev) -> u64 {
    let mut psoc: *mut wlan_objmgr_psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        return (0 as u64);
    }
    if (!(policy_mgr_is_vdev_ll_lt_sap(psoc, ((wlan_vdev_get_id(vdev)) as u32)))) {
        return (0 as u64);
    }
    return wlan_ll_sap_get_target_tsf(vdev, (((1 as i32)) as u32));
}

// source line 546
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ll_lt_sap_continue_csa_after_tsf_rsp(mut msg: *mut scheduler_msg) -> u32 {
    if (((!(!(msg).is_null()))) || ((!(!((*(msg)).bodyptr).is_null())))) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: msg: 0x%pK\0".as_ptr()) as *const u8), ((b"wlan_ll_lt_sap_continue_csa_after_tsf_rsp\0".as_ptr()) as *const u8), msg);
        return (((29 as i32)) as u32);
    }
    ll_lt_sap_continue_csa_after_tsf_rsp((((*(msg)).bodyptr) as *mut ll_sap_csa_tsf_rsp));
    __qdf_mem_free((*(msg)).bodyptr);
    return (0 as u32);
}

// source line 559
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ll_sap_reset_target_tsf_before_csa(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut ll_sap_vdev_obj: *mut ll_sap_vdev_priv_obj = ll_sap_get_vdev_priv_obj(vdev);
    if (!(!(ll_sap_vdev_obj).is_null())) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d ll_sap obj null\0".as_ptr()) as *const u8), ((b"wlan_ll_sap_reset_target_tsf_before_csa\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return (((4 as i32)) as u32);
    }
    ((*(ll_sap_vdev_obj)).target_tsf).twt_target_tsf = (0 as u64);
    ((*(ll_sap_vdev_obj)).target_tsf).non_twt_target_tsf = (0 as u64);
    return (0 as u32);
}

// source line 578
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ll_sap_get_tsf_stats_before_csa(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    if (((!(!(psoc).is_null()))) || ((!(!(vdev).is_null())))) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc or vdev is null\0".as_ptr()) as *const u8), ((b"wlan_ll_sap_get_tsf_stats_before_csa\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    vdev_id = wlan_vdev_get_id(vdev);
    status = ll_lt_sap_get_tsf_stats_for_csa(psoc, vdev_id);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d get next_sp_start_tsf and curr_tsf failed\0".as_ptr()) as *const u8), ((b"wlan_ll_sap_get_tsf_stats_before_csa\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        wlan_ll_sap_notify_chan_switch_started(vdev);
        wlan_ll_sap_send_continue_vdev_restart(vdev);
    }
    return status;
}

// source line 607
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ll_sap_is_bearer_switch_req_on_csa(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> bool {
    if (((((policy_mgr_is_vdev_ll_lt_sap(psoc, ((vdev_id) as u32))) as i32)) != 0) && ((((ll_lt_sap_get_bearer_switch_cap_for_csa(psoc)) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 617
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ll_lt_sap_is_freq_in_avoid_list(mut psoc: *mut wlan_objmgr_psoc, mut freq: u32) -> bool {
    let mut ll_sap_psoc_obj: *mut ll_sap_psoc_priv_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((52 as i32)) as u32))) as *mut ll_sap_psoc_priv_obj);
    if (!(!(ll_sap_psoc_obj).is_null())) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_ll_sap_obj is null\0".as_ptr()) as *const u8), ((b"wlan_ll_lt_sap_is_freq_in_avoid_list\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    ll_lt_sap_flush_old_entries(ll_sap_psoc_obj);
    return ll_lt_sap_is_freq_in_avoid_list(ll_sap_psoc_obj, freq);
}

// source line 635
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ll_lt_store_to_avoid_list_and_flush_old(mut psoc: *mut wlan_objmgr_psoc, mut freq: u32, mut csa_src: u32) {
    ll_lt_store_to_avoid_list_and_flush_old(psoc, freq, csa_src);
}

// source line 644
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ll_sap_get_valid_freq_for_csa(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut curr_freq: u32, mut csa_src: u32) -> u32 {
    return ll_lt_sap_get_valid_freq(psoc, vdev_id, curr_freq, csa_src);
}

// source line 651
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ll_sap_is_cur_cu_greater_than_th(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> bool {
    let mut cu: u32 = 0 as u32;
    let mut coch_intfr_threshold: u32 = 0 as u32;
    let mut mac_id: u8 = (((1 as i32)) as u8);
    policy_mgr_get_mac_id_by_session_id(psoc, vdev_id, (((&raw mut (mac_id))) as *mut u8));
    cu = ll_sap_get_cur_freq_unused_cu(psoc, vdev_id);
    coch_intfr_threshold = wlan_dcs_get_trnsprt_switch_rjt_th_cu(psoc, mac_id);
    if (((cu) != 0) && (((cu) > (coch_intfr_threshold)))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

