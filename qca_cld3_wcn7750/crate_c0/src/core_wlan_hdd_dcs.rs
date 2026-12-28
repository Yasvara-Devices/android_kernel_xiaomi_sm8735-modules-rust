// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_dcs
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_dcs.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 52
unsafe extern "C" fn hdd_dcs_add_bssid_to_reject_list(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut bssid: *mut qdf_mac_addr) -> u32 {
    let mut ap_info: reject_ap_info = core::mem::zeroed::<reject_ap_info>();
    qdf_mem_zero((((((&raw mut (ap_info))) as *mut reject_ap_info)) as *mut core::ffi::c_void), (((104u64)) as u32));
    qdf_copy_macaddr((((&raw mut (ap_info).bssid)) as *mut qdf_mac_addr), ((bssid) as *const qdf_mac_addr));
    ((ap_info).rssi_reject_params).retry_delay = (((300000 as i32)) as u32);
    (ap_info).reject_ap_type = (((4 as i32)) as u32);
    (ap_info).reject_reason = (((2 as i32)) as u32);
    (ap_info).source = (((1 as i32)) as u32);
    wlan_update_mlo_reject_ap_info(pdev, vdev_id, (((&raw mut (ap_info))) as *mut reject_ap_info));
    return ucfg_dlm_add_bssid_to_reject_list(pdev, (((&raw mut (ap_info))) as *mut reject_ap_info));
}

// source line 80
unsafe extern "C" fn hdd_dcs_switch_chan_cb(mut vdev: *mut wlan_objmgr_vdev, mut tgt_freq: u32, mut tgt_width: u32) -> u32 {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    let mut bssid: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut ret: i32 = 0 as i32;
    let mut status: u32 = (0 as u32);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    link_info = wlan_hdd_get_link_info_from_objmgr(vdev);
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev %d\0".as_ptr()) as *const u8), ((b"hdd_dcs_switch_chan_cb\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return (((4 as i32)) as u32);
    }
    adapter = (*(link_info)).adapter;
    match (((*(adapter)).device_mode) as i128) {
        0 => '__kf_sw_1: {
            if (!(hdd_cm_is_vdev_associated(link_info))) {
                return (((4 as i32)) as u32);
            }
            bssid = (((&raw mut ((((*(link_info)).session).station).conn_info).bssid)) as *mut qdf_mac_addr);
            if ((((tgt_freq) == ((0 as u32)))) || (((tgt_width) == ((((8 as i32)) as u32))))) {
                pdev = wlan_vdev_get_pdev(vdev);
                if (!(!(pdev).is_null())) {
                    return (((4 as i32)) as u32);
                }
                hdd_dcs_add_bssid_to_reject_list(pdev, (*(link_info)).vdev_id, bssid);
                wlan_hdd_cm_issue_disconnect(link_info, (((1 as i32)) as u32), ((1 as i32)) != 0);
                return (0 as u32);
            }
            mac_handle = hdd_context_get_mac_handle((*(adapter)).hdd_ctx);
            if (!(!(mac_handle).is_null())) {
                return (((4 as i32)) as u32);
            }
            status = sme_switch_channel(mac_handle, bssid, tgt_freq, tgt_width);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                return (((4 as i32)) as u32);
            }
            if ((((tgt_freq) == ((0 as u32)))) || (((tgt_width) == ((((8 as i32)) as u32))))) {
                schedule_work((((&raw mut (*(link_info)).sap_stop_bss_work)) as *mut work_struct));
                return (0 as u32);
            }
            psoc = wlan_vdev_get_psoc(vdev);
            if (!(!(psoc).is_null())) {
                return (((4 as i32)) as u32);
            }
            wlan_hdd_set_sap_csa_reason(psoc, (*(link_info)).vdev_id, (((10 as i32)) as u8));
            ret = hdd_softap_set_channel_change(link_info, ((tgt_freq) as i32), (0 as u32), tgt_width, (0 as u32), ((1 as i32)) != 0, ((0 as i32)) != 0);
            status = qdf_status_from_os_return(ret);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: OP mode %d not supported\0".as_ptr()) as *const u8), ((b"hdd_dcs_switch_chan_cb\0".as_ptr()) as *const u8), (*(adapter)).device_mode);
            break '__kf_sw_1;
        },
    }
    return status;
}

// source line 168
unsafe extern "C" fn hdd_get_bw_for_freq(mut res_msg: *mut get_usable_chan_res_params, mut freq: u16, mut total_chan: u16) -> u32 {
    let mut i: u16 = 0 as u16;
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((total_chan) as i32)))) { break '__kf_loop_1; }
            if ((((*(res_msg).wrapping_offset((i) as isize))).freq) == (((freq) as u32))) {
                return ((*(res_msg).wrapping_offset((i) as isize))).bw;
            }
        }
    }
    return (((8 as i32)) as u32);
}

// source line 189
unsafe extern "C" fn hdd_dcs_select_random_chan(mut pdev: *mut wlan_objmgr_pdev, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut req_msg: get_usable_chan_req_params = core::mem::zeroed::<get_usable_chan_req_params>();
    let mut res_msg: *mut get_usable_chan_res_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut get_usable_chan_res_params);
    let mut tgt_width: u32 = 0 as u32;
    let mut final_lst: [u16; 102] = { let mut __init: [u16; 102] = core::mem::zeroed();
__init[0] = (0 as u16);
__init };
    let mut intf_ch_freq: u16 = (0 as u16);
    let mut count: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut status: u32 = (((13 as i32)) as u32);
    res_msg = ((__qdf_mem_malloc((2448 as u64), ((b"hdd_dcs_select_random_chan\0".as_ptr()) as *const u8), (((202 as i32)) as u32))) as *mut get_usable_chan_res_params);
    if (!(!(res_msg).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: res_msg invalid\0".as_ptr()) as *const u8), ((b"hdd_dcs_select_random_chan\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    (req_msg).band_mask = (((4 as u64)) as u32);
    (req_msg).iface_mode_mask = (((8 as u64)) as u32);
    (req_msg).filter_mask = (0 as u32);
    status = wlan_reg_get_usable_channel(pdev, req_msg, res_msg, (((&raw mut (count))) as *mut u32), (0 as i32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get usable channel failed %d\0".as_ptr()) as *const u8), ((b"hdd_dcs_select_random_chan\0".as_ptr()) as *const u8), status);
        __qdf_mem_free(((res_msg) as *mut core::ffi::c_void));
        return (((4 as i32)) as u32);
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (count))) { break '__kf_loop_1; }
            (*((((&raw mut (final_lst))) as *mut u16)).wrapping_offset((i) as isize)) = ((((*(res_msg).wrapping_offset((i) as isize))).freq) as u16);
        }
    }
    hdd_remove_vlp_depriority_channels(pdev, (((&raw mut (final_lst))) as *mut u16), (((&raw mut (count))) as *mut u32));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"channel count %d for band %d\0".as_ptr()) as *const u8), count, (2 as i32));
    intf_ch_freq = wlan_get_rand_from_lst_for_freq((((&raw mut (final_lst))) as *mut u16), ((count) as u8));
    if (((!((intf_ch_freq) != 0))) || (((((intf_ch_freq) as i32)) > (((wlan_reg_max_6ghz_chan_freq()) as i32))))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"ch freq gt max 6g freq %d\0".as_ptr()) as *const u8), ((wlan_reg_max_6ghz_chan_freq()) as i32));
        __qdf_mem_free(((res_msg) as *mut core::ffi::c_void));
        return (((4 as i32)) as u32);
    }
    tgt_width = hdd_get_bw_for_freq(res_msg, intf_ch_freq, ((count) as u16));
    if ((tgt_width) >= ((((8 as i32)) as u32))) {
        __qdf_mem_free(((res_msg) as *mut core::ffi::c_void));
        return (((4 as i32)) as u32);
    }
    if ((tgt_width) > ((((3 as i32)) as u32))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"restrict max bw to 160\0".as_ptr()) as *const u8));
        tgt_width = (((3 as i32)) as u32);
    }
    __qdf_mem_free(((res_msg) as *mut core::ffi::c_void));
    return ucfg_dcs_switch_chan(vdev, ((intf_ch_freq) as u32), tgt_width);
}

// source line 267
unsafe extern "C" fn ll_lt_sap_acs_complete_bearer_switch_req_cb(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut request_id: u32, mut status: u32, mut req_value: u32, mut request_params: *mut core::ffi::c_void) {
}

// source line 289
unsafe extern "C" fn hdd_switch_bearer_to_wlan_on_ll_lt_sap_acs_complete(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) {
    let mut bs_request: wlan_bearer_switch_request = { let mut __init: wlan_bearer_switch_request = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    let mut ll_lt_sap_freq: u32 = policy_mgr_get_ll_lt_sap_freq(psoc);
    if (!((ll_lt_sap_freq) != 0)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"ll_lt_sap is not resent\0".as_ptr()) as *const u8));
        return;
    }
    (bs_request).vdev_id = vdev_id;
    (bs_request).request_id = wlan_ll_lt_sap_bearer_switch_get_id(psoc);
    (bs_request).req_type = (((1 as i32)) as u32);
    (bs_request).source = (((4 as i32)) as u32);
    (bs_request).requester_cb = Some(ll_lt_sap_acs_complete_bearer_switch_req_cb);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Vdev %d ACS completed, switch bearer back to wlan\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    wlan_ll_lt_sap_switch_bearer_to_wlan(psoc, (((&raw mut (bs_request))) as *mut wlan_bearer_switch_request));
}

// source line 315
unsafe extern "C" fn hdd_dcs_continue_csa_for_ll_lt_sap_post_bearer_switch(mut hdd_ctx: *mut hdd_context, mut vdev_id: u8) {
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut mac_id: u8 = (0 as u8);
    link_info = hdd_get_link_info_by_vdev(hdd_ctx, ((vdev_id) as u32));
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ll_sap vdev_id %u does not exist with host\0".as_ptr()) as *const u8), ((b"hdd_dcs_continue_csa_for_ll_lt_sap_post_bearer_switch\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    policy_mgr_get_mac_id_by_session_id((*(hdd_ctx)).psoc, vdev_id, (((&raw mut (mac_id))) as *mut u8));
    if (wlan_hdd_cfg80211_start_acs(link_info)) != 0 {
        hdd_switch_bearer_to_wlan_on_ll_lt_sap_acs_complete((*(hdd_ctx)).psoc, vdev_id);
        ucfg_config_dcs_event_data((*(hdd_ctx)).psoc, ((mac_id) as u32), ((1 as i32)) != 0);
    }
}

// source line 355
unsafe extern "C" fn hdd_ll_lt_sap_acs_start_bearer_switch_requester_cb(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut request_id: u32, mut status: u32, mut req_value: u32, mut request_params: *mut core::ffi::c_void) {
    let mut hdd_ctx: *mut hdd_context = ((request_params) as *mut hdd_context);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Vdev %d Continue ACS post bearer switch\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    hdd_dcs_continue_csa_for_ll_lt_sap_post_bearer_switch(hdd_ctx, vdev_id);
}

// source line 381
unsafe extern "C" fn hdd_switch_bearer_to_ble_on_ll_lt_sap_acs_start(mut psoc: *mut wlan_objmgr_psoc, mut hdd_ctx: *mut hdd_context, mut vdev_id: u8, mut src: u32) -> u32 {
    let mut bs_request: wlan_bearer_switch_request = { let mut __init: wlan_bearer_switch_request = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    let mut status: u32 = (((6 as i32)) as u32);
    let mut ll_lt_sap_freq: u32 = policy_mgr_get_ll_lt_sap_freq(psoc);
    if (!((ll_lt_sap_freq) != 0)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"ll_lt_sap is not resent\0".as_ptr()) as *const u8));
        return status;
    }
    wlan_ll_lt_store_to_avoid_list_and_flush_old(psoc, ll_lt_sap_freq, src);
    (bs_request).vdev_id = vdev_id;
    (bs_request).request_id = wlan_ll_lt_sap_bearer_switch_get_id(psoc);
    (bs_request).req_type = (0 as u32);
    (bs_request).source = (((4 as i32)) as u32);
    (bs_request).requester_cb = Some(hdd_ll_lt_sap_acs_start_bearer_switch_requester_cb);
    (bs_request).arg = ((hdd_ctx) as *mut core::ffi::c_void);
    status = wlan_ll_lt_sap_switch_bearer_to_ble(psoc, (((&raw mut (bs_request))) as *mut wlan_bearer_switch_request));
    return status;
}

// source line 432
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_dcs_trigger_csa_for_ll_lt_sap(mut psoc: *mut wlan_objmgr_psoc, mut hdd_ctx: *mut hdd_context, mut vdev_id: u8, mut src: u32) {
    hdd_switch_bearer_to_ble_on_ll_lt_sap_acs_start(psoc, hdd_ctx, vdev_id, src);
}

// source line 450
unsafe extern "C" fn hdd_dcs_cb(mut psoc: *mut wlan_objmgr_psoc, mut param: *mut dcs_param, mut arg: *mut core::ffi::c_void) {
    let mut hdd_ctx: *mut hdd_context = ((arg) as *mut hdd_context);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut sap_ctx: *mut sap_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
    let mut count: u32 = 0 as u32;
    let mut list: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut index: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    if (((((*(param)).interference_type) as i32)) == ((1 as i32))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"CW interference mitigation is not supported\0".as_ptr()) as *const u8));
        return;
    }
    if policy_mgr_is_vdev_ll_lt_sap(psoc, (((*(param)).vdev_id) as u32)) {
        hdd_dcs_trigger_csa_for_ll_lt_sap(psoc, hdd_ctx, (*(param)).vdev_id, (((1 as i32)) as u32));
        return;
    }
    if (((((policy_mgr_is_force_scc(psoc)) as i32)) != 0) && ((((policy_mgr_is_sta_gc_active_on_mac(psoc, (((*(param)).mac_id) as u8))) as i32)) != 0)) {
        ucfg_config_dcs_event_data(psoc, (*(param)).mac_id, ((1 as i32)) != 0);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"force scc %d, mac id %d sta gc count %d\0".as_ptr()) as *const u8), ((policy_mgr_is_force_scc(psoc)) as i32), (*(param)).mac_id, ((policy_mgr_is_sta_gc_active_on_mac(psoc, (((*(param)).mac_id) as u8))) as i32));
        return;
    }
    count = policy_mgr_get_sap_go_count_on_mac(psoc, (((&raw mut (list))) as *mut u32), (((*(param)).mac_id) as u8));
    {
        index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
            if !(((index) < (count))) { break '__kf_loop_1; }
            link_info = hdd_get_link_info_by_vdev(hdd_ctx, (*((((&raw mut (list))) as *mut u32)).wrapping_offset((index) as isize)));
            if (!(!(link_info).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_id %u does not exist with host\0".as_ptr()) as *const u8), ((b"hdd_dcs_cb\0".as_ptr()) as *const u8), (*((((&raw mut (list))) as *mut u32)).wrapping_offset((index) as isize)));
                return;
            }
            sap_ctx = (*((((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx))).sap_context;
            if (!(wlansap_dcs_is_wlan_interference_mitigation_enabled(sap_ctx))) {
                continue '__kf_loop_1;
            }
            __qdf_trace_noop((((51 as i32)) as u32), ((b"DCS triggers ACS on vdev_id=%u, mac_id=%u\0".as_ptr()) as *const u8), (*((((&raw mut (list))) as *mut u32)).wrapping_offset((index) as isize)), (*(param)).mac_id);
            if ((wlan_mlme_get_ap_policy((*(link_info)).vdev)) != ((0 as u32))) {
                status = hdd_dcs_select_random_chan((*(hdd_ctx)).pdev, (*(link_info)).vdev);
                if (((0 as u32)) == (status)) {
                    return;
                }
            }
            wlan_hdd_cfg80211_start_acs(link_info);
            return;
        }
    }
}

// source line 560
#[inline(always)]
unsafe extern "C" fn hdd_dcs_afc_sel_chan_cb(mut arg: *mut core::ffi::c_void, mut vdev_id: u32, mut cur_freq: u32, mut cur_bw: u32, mut pref_bw: *mut u32) -> u32 {
    return (0 as u32);
}

// source line 570
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_dcs_register_cb(mut hdd_ctx: *mut hdd_context) {
    ucfg_dcs_register_cb((*(hdd_ctx)).psoc, Some(hdd_dcs_cb), ((hdd_ctx) as *mut core::ffi::c_void));
    ucfg_dcs_register_awgn_cb((*(hdd_ctx)).psoc, Some(hdd_dcs_switch_chan_cb));
    ucfg_dcs_register_afc_sel_chan_cb((*(hdd_ctx)).psoc, Some(hdd_dcs_afc_sel_chan_cb), ((hdd_ctx) as *mut core::ffi::c_void));
}

// source line 579
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_dcs_hostapd_set_chan(mut hdd_ctx: *mut hdd_context, mut vdev_id: u8, mut dcs_ch_freq: u32) -> u32 {
    let mut ap_ctx: *mut hdd_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_ap_ctx);
    let mut sap_ctx: *mut sap_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
    let mut status: u32 = 0 as u32;
    let mut mac_id: u8 = 0 as u8;
    let mut list: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut conn_idx: u32 = 0 as u32;
    let mut count: u32 = 0 as u32;
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut dcs_ch_width: u16 = 0 as u16;
    status = policy_mgr_get_mac_id_by_session_id((*(hdd_ctx)).psoc, vdev_id, (((&raw mut (mac_id))) as *mut u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d get mac id failed\0".as_ptr()) as *const u8), ((b"hdd_dcs_hostapd_set_chan\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    if policy_mgr_is_vdev_ll_lt_sap((*(hdd_ctx)).psoc, ((vdev_id) as u32)) {
        hdd_switch_bearer_to_wlan_on_ll_lt_sap_acs_complete((*(hdd_ctx)).psoc, vdev_id);
        if (!(policy_mgr_is_scc_with_this_vdev_id((*(hdd_ctx)).psoc, vdev_id))) {
            let mut cu: u32 = 0 as u32;
            let mut coch_intfr_threshold: u32 = 0 as u32;
            cu = wlan_ll_sap_get_cu_for_freq((*(hdd_ctx)).pdev, dcs_ch_freq);
            coch_intfr_threshold = wlan_dcs_get_trnsprt_switch_rjt_th_cu((*(hdd_ctx)).psoc, mac_id);
            if (((cu) != 0) && (((cu) > (coch_intfr_threshold)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Congested channel cu %d > coch_intfr_threshold %d, no need to do CSA\0".as_ptr()) as *const u8), ((b"hdd_dcs_hostapd_set_chan\0".as_ptr()) as *const u8), cu, coch_intfr_threshold);
                ucfg_config_dcs_event_data((*(hdd_ctx)).psoc, ((mac_id) as u32), ((1 as i32)) != 0);
                return (((4 as i32)) as u32);
            }
        }
        count = (((1 as i32)) as u32);
        (*((((&raw mut (list))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((vdev_id) as u32);
    } else {
        count = policy_mgr_get_sap_go_count_on_mac((*(hdd_ctx)).psoc, (((&raw mut (list))) as *mut u32), mac_id);
    }
    {
        conn_idx = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_idx; let __nv = (__old).wrapping_add(1); conn_idx = __nv; __old }; }
            if !(((conn_idx) < (count))) { break '__kf_loop_1; }
            link_info = hdd_get_link_info_by_vdev(hdd_ctx, (*((((&raw mut (list))) as *mut u32)).wrapping_offset((conn_idx) as isize)));
            if (!(!(link_info).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_id %u does not exist with host\0".as_ptr()) as *const u8), ((b"hdd_dcs_hostapd_set_chan\0".as_ptr()) as *const u8), (*((((&raw mut (list))) as *mut u32)).wrapping_offset((conn_idx) as isize)));
                return (((4 as i32)) as u32);
            }
            ap_ctx = (((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx);
            sap_ctx = (*((((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx))).sap_context;
            if (((*(ap_ctx)).operating_chan_freq) != (dcs_ch_freq)) {
                wlansap_dcs_set_vdev_starting(sap_ctx, ((1 as i32)) != 0);
            } else {
                wlansap_dcs_set_vdev_starting(sap_ctx, ((0 as i32)) != 0);
            }
        }
    }
    {
        conn_idx = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = conn_idx; let __nv = (__old).wrapping_add(1); conn_idx = __nv; __old }; }
            if !(((conn_idx) < (count))) { break '__kf_loop_2; }
            link_info = hdd_get_link_info_by_vdev(hdd_ctx, (*((((&raw mut (list))) as *mut u32)).wrapping_offset((conn_idx) as isize)));
            if (!(!(link_info).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_id %u does not exist with host\0".as_ptr()) as *const u8), ((b"hdd_dcs_hostapd_set_chan\0".as_ptr()) as *const u8), (*((((&raw mut (list))) as *mut u32)).wrapping_offset((conn_idx) as isize)));
                return (((4 as i32)) as u32);
            }
            ap_ctx = (((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx);
            if (((*(ap_ctx)).operating_chan_freq) == (dcs_ch_freq)) {
                continue '__kf_loop_2;
            }
            ((*(hdd_ctx)).acs_policy).acs_chan_freq = (0 as u32);
            dcs_ch_width = (((*(ap_ctx)).sap_config).acs_cfg).ch_width;
            __qdf_trace_noop((((51 as i32)) as u32), ((b"dcs triggers old ch:%d new ch:%d new BW:%d\0".as_ptr()) as *const u8), (*(ap_ctx)).operating_chan_freq, dcs_ch_freq, ((dcs_ch_width) as i32));
            wlan_hdd_set_sap_csa_reason((*(hdd_ctx)).psoc, (*(link_info)).vdev_id, (((10 as i32)) as u8));
            status = hdd_switch_sap_chan_freq((*(link_info)).adapter, dcs_ch_freq, ((dcs_ch_width) as u32), ((1 as i32)) != 0);
            if ((status) == ((0 as u32))) {
                status = (((24 as i32)) as u32);
            }
            return status;
        }
    }
    return (0 as u32);
}

// source line 690
unsafe extern "C" fn hdd_dcs_hostapd_enable_wlan_interference_mitigation(mut hdd_ctx: *mut hdd_context, mut vdev_id: u8) {
    let mut status: u32 = 0 as u32;
    let mut mac_id: u8 = 0 as u8;
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut ap_ctx: *mut hdd_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_ap_ctx);
    let mut sap_ctx: *mut sap_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
    status = policy_mgr_get_mac_id_by_session_id((*(hdd_ctx)).psoc, vdev_id, (((&raw mut (mac_id))) as *mut u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get mac id failed\0".as_ptr()) as *const u8), ((b"hdd_dcs_hostapd_enable_wlan_interference_mitigation\0".as_ptr()) as *const u8));
        return;
    }
    link_info = hdd_get_link_info_by_vdev(hdd_ctx, ((vdev_id) as u32));
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_id %u does not exist with host\0".as_ptr()) as *const u8), ((b"hdd_dcs_hostapd_enable_wlan_interference_mitigation\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    ap_ctx = (((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx);
    sap_ctx = (*((((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx))).sap_context;
    if (((((wlansap_dcs_is_wlan_interference_mitigation_enabled(sap_ctx)) as i32)) != 0) && ((!(wlan_reg_is_24ghz_ch_freq((*(ap_ctx)).operating_chan_freq))))) {
        ucfg_config_dcs_event_data((*(hdd_ctx)).psoc, ((mac_id) as u32), ((1 as i32)) != 0);
    }
}

// source line 720
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_dcs_chan_select_complete(mut adapter: *mut hdd_adapter) {
    let mut dcs_freq: u32 = 0 as u32;
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut chan_freq: u32 = 0 as u32;
    let mut ap_ctx: *mut hdd_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_ap_ctx);
    hdd_ctx = (*(adapter)).hdd_ctx;
    if (!(!(hdd_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid HDD context pointer\0".as_ptr()) as *const u8), ((b"hdd_dcs_chan_select_complete\0".as_ptr()) as *const u8));
        return;
    }
    ap_ctx = (((&raw mut ((*((*(adapter)).deflink)).session).ap)) as *mut hdd_ap_ctx);
    dcs_freq = wlansap_dcs_get_freq((*(ap_ctx)).sap_context);
    chan_freq = (*(ap_ctx)).operating_chan_freq;
    if (((dcs_freq) != 0) && (((dcs_freq) != (chan_freq)))) {
        hdd_dcs_hostapd_set_chan(hdd_ctx, (*((*(adapter)).deflink)).vdev_id, dcs_freq);
    } else {
        hdd_dcs_hostapd_enable_wlan_interference_mitigation(hdd_ctx, (*((*(adapter)).deflink)).vdev_id);
    }
    qdf_atomic_set((((&raw mut (*(ap_ctx)).acs_in_progress)) as *mut atomic_t), (0 as i32));
}

// source line 755
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_send_dcs_cmd(mut psoc: *mut wlan_objmgr_psoc, mut mac_id: u32, mut vdev_id: u8) {
    if ucfg_is_vdev_level_dcs_supported(psoc) {
        ucfg_wlan_dcs_cmd_for_vdev(psoc, mac_id, vdev_id);
    } else {
        ucfg_wlan_dcs_cmd(psoc, mac_id, ((1 as i32)) != 0);
    }
}

// source line 765
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_dcs_clear(mut adapter: *mut hdd_adapter) {
    let mut status: u32 = 0 as u32;
    let mut mac_id: u8 = 0 as u8;
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut list: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut sap_ctx: *mut sap_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
    hdd_ctx = (*(adapter)).hdd_ctx;
    if (!(!(hdd_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid HDD context pointer\0".as_ptr()) as *const u8), ((b"hdd_dcs_clear\0".as_ptr()) as *const u8));
        return;
    }
    psoc = (*(hdd_ctx)).psoc;
    status = policy_mgr_get_mac_id_by_session_id(psoc, (*((*(adapter)).deflink)).vdev_id, (((&raw mut (mac_id))) as *mut u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get mac id failed\0".as_ptr()) as *const u8), ((b"hdd_dcs_clear\0".as_ptr()) as *const u8));
        return;
    }
    sap_ctx = (*((((&raw mut ((*((*(adapter)).deflink)).session).ap)) as *mut hdd_ap_ctx))).sap_context;
    if ((policy_mgr_get_sap_go_count_on_mac(psoc, (((&raw mut (list))) as *mut u32), mac_id)) <= ((((1 as i32)) as u32))) {
        ucfg_config_dcs_disable(psoc, ((mac_id) as u32), (((2 as i32)) as u8));
        hdd_send_dcs_cmd(psoc, ((mac_id) as u32), (*((*(adapter)).deflink)).vdev_id);
        if wlansap_dcs_is_wlan_interference_mitigation_enabled(sap_ctx) {
            ucfg_dcs_clear(psoc, ((mac_id) as u32));
        }
    }
    wlansap_dcs_set_vdev_wlan_interference_mitigation(sap_ctx, ((0 as i32)) != 0);
    wlansap_dcs_set_vdev_starting(sap_ctx, ((0 as i32)) != 0);
}

