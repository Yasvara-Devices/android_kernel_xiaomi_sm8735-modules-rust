// ===========================================================================
// LAYER 1: Module Core Logic — wlan_if_mgr_sap
// Source: qcom/opensource/wlan/qcacld-3.0/components/cmn_services/interface_mgr/src/wlan_if_mgr_sap.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 40
#[unsafe(no_mangle)]
pub unsafe extern "C" fn if_mgr_ap_start_bss(mut vdev: *mut wlan_objmgr_vdev, mut event_data: *mut if_mgr_event_data) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut status: u32 = 0 as u32;
    let mut is_ll_lt_sap: bool = false;
    let mut vdev_id: u8 = 0 as u8;
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return (((16 as i32)) as u32);
    }
    vdev_id = wlan_vdev_get_id(vdev);
    wlan_tdls_notify_start_bss(psoc, vdev);
    is_ll_lt_sap = policy_mgr_is_vdev_ll_lt_sap(psoc, ((vdev_id) as u32));
    if is_ll_lt_sap {
        wlan_ll_sap_set_start_bss_in_progress(psoc, vdev_id, ((1 as i32)) != 0);
    }
    if ((((wlan_vdev_mlme_get_opmode(vdev)) == ((((1 as i32)) as u32)))) || (((wlan_vdev_mlme_get_opmode(vdev)) == ((((3 as i32)) as u32))))) {
        if wlan_mlme_is_aux_emlsr_support(psoc) {
            ml_nlink_conn_change_notify(psoc, vdev_id, (((10 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_nlink_change_event));
        } else {
            wlan_handle_emlsr_sta_concurrency(psoc, ((1 as i32)) != 0, ((0 as i32)) != 0);
        }
    }
    if (policy_mgr_is_hw_mode_change_in_progress(psoc)) != 0 {
        if (!((((0 as u32)) == (policy_mgr_wait_for_connection_update(psoc))))) {
            qdf_trace_msg((((120 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: qdf wait for event failed!!\0".as_ptr()) as *const u8), ((b"if_mgr_ap_start_bss\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
    }
    if policy_mgr_is_chan_switch_in_progress(psoc) {
        status = policy_mgr_wait_chan_switch_complete_evt(psoc);
        if (!((((0 as u32)) == (status)))) {
            qdf_trace_msg((((120 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: qdf wait for csa event failed!!\0".as_ptr()) as *const u8), ((b"if_mgr_ap_start_bss\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
    }
    if policy_mgr_is_sta_active_connection_exists(psoc) {
        if_mgr_disable_roaming(pdev, vdev, (((1 as i32)) as u32));
    }
    if is_ll_lt_sap {
        policy_mgr_ll_lt_sap_restart_concurrent_sap(psoc, (((1 as i32)) as u32));
    }
    ucfg_p2p_cleanup_roc_by_psoc(psoc);
    return (0 as u32);
}

// source line 106
unsafe extern "C" fn if_mgr_defer_rso_enable_for_set_link_on_vdev(mut pdev: *mut wlan_objmgr_pdev, mut object: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut vdev: *mut wlan_objmgr_vdev = ((object) as *mut wlan_objmgr_vdev);
    let mut roam_arg: *mut change_roam_state_arg = ((arg) as *mut change_roam_state_arg);
    let mut vdev_id: u8 = 0 as u8;
    let mut curr_vdev_id: u8 = 0 as u8;
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return;
    }
    vdev_id = wlan_vdev_get_id(vdev);
    curr_vdev_id = (*(roam_arg)).curr_vdev_id;
    if ((wlan_vdev_mlme_get_opmode(vdev)) != ((0 as u32))) {
        return;
    }
    if (((((wlan_vdev_mlme_is_mlo_link_vdev(vdev)) as i32)) != 0) || ((((if_mgr_is_assoc_link_of_vdev(pdev, vdev, curr_vdev_id)) as i32)) != 0)) {
        return;
    }
    __qdf_trace_noop((((120 as i32)) as u32), ((b"vdev_id %d, curr_vdev_id: %d, mlme_state: %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((curr_vdev_id) as i32), ((*(vdev)).vdev_mlme).mlme_state);
    if ((((((curr_vdev_id) as i32)) != (((vdev_id) as i32)))) && (((((*(vdev)).vdev_mlme).mlme_state) == ((((3 as i32)) as u32))))) {
        mlme_set_rso_disabled_bitmap(psoc, vdev_id, (*(roam_arg)).requestor, ((1 as i32)) != 0);
        mlme_set_rso_disabled_bitmap(psoc, vdev_id, (((64 as i32)) as u32), ((0 as i32)) != 0);
    }
}

// source line 141
unsafe extern "C" fn if_mgr_defer_rso_enable_for_set_link(mut pdev: *mut wlan_objmgr_pdev, mut vdev: *mut wlan_objmgr_vdev, mut requestor: u32) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut roam_arg: change_roam_state_arg = core::mem::zeroed::<change_roam_state_arg>();
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    (roam_arg).requestor = requestor;
    (roam_arg).curr_vdev_id = vdev_id;
    status = wlan_objmgr_pdev_iterate_obj_list(pdev, (((2 as i32)) as u32), Some(if_mgr_defer_rso_enable_for_set_link_on_vdev), (((((&raw mut (roam_arg))) as *mut change_roam_state_arg)) as *mut core::ffi::c_void), (0 as u8), (((78 as i32)) as u32));
    return status;
}

// source line 163
#[unsafe(no_mangle)]
pub unsafe extern "C" fn if_mgr_ap_start_bss_complete(mut vdev: *mut wlan_objmgr_vdev, mut event_data: *mut if_mgr_event_data) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut status: u32 = 0 as u32;
    let mut is_ll_lt_sap: bool = false;
    let mut vdev_id: u8 = 0 as u8;
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return (((16 as i32)) as u32);
    }
    vdev_id = wlan_vdev_get_id(vdev);
    is_ll_lt_sap = policy_mgr_is_vdev_ll_lt_sap(psoc, ((vdev_id) as u32));
    if ((((((!(event_data).is_null()) && ((((*(event_data)).status) != ((0 as u32)))))) && (((((wlan_vdev_mlme_get_opmode(vdev)) == ((((1 as i32)) as u32)))) || (((wlan_vdev_mlme_get_opmode(vdev)) == ((((3 as i32)) as u32)))))))) && ((((wlan_mlme_is_aux_emlsr_support(psoc)) as i32)) != 0)) {
        ml_nlink_conn_change_notify(psoc, vdev_id, (((11 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_nlink_change_event));
    }
    if (((((cfg_p2p_is_roam_config_disabled(psoc)) as i32)) != 0) && (((wlan_vdev_mlme_get_opmode(vdev)) == ((((3 as i32)) as u32))))) {
        __qdf_trace_noop((((120 as i32)) as u32), ((b"p2p go mode, keep roam disabled\0".as_ptr()) as *const u8));
    } else {
        if policy_mgr_is_set_link_in_progress(psoc) {
            __qdf_trace_noop((((120 as i32)) as u32), ((b"vdev: %d link switch in progress, Dont enable roaming\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            if_mgr_defer_rso_enable_for_set_link(pdev, vdev, (((1 as i32)) as u32));
        } else {
            __qdf_trace_noop((((120 as i32)) as u32), ((b"Enable Roaming after start bss complete\0".as_ptr()) as *const u8));
            if_mgr_enable_roaming(pdev, vdev, (((1 as i32)) as u32));
        }
    }
    if is_ll_lt_sap {
        wlan_ll_sap_set_start_bss_in_progress(psoc, vdev_id, ((0 as i32)) != 0);
    }
    if ((wlan_vdev_mlme_get_opmode(vdev)) == ((((3 as i32)) as u32))) {
        policy_mgr_check_sap_go_force_scc(psoc, vdev, (((13 as i32)) as u32));
    } else {
        if is_ll_lt_sap {
            policy_mgr_ll_lt_sap_restart_concurrent_sap(psoc, (((2 as i32)) as u32));
        } else {
            policy_mgr_check_concurrent_intf_and_restart_sap(psoc, wlan_util_vdev_mgr_get_acs_mode_for_vdev(vdev));
        }
    }
    if ((!(event_data).is_null()) && ((((0 as u32)) != ((*(event_data)).status)))) {
        wlan_tdls_notify_start_bss_failure(psoc);
    }
    if (((0 as u32)) == ((*(event_data)).status)) {
        policy_mgr_trigger_roam_for_sta_sap_mcc_non_dbs(psoc);
    }
    if ((((wlan_vdev_mlme_get_opmode(vdev)) == ((((3 as i32)) as u32)))) && ((((ucfg_p2p_is_sta_vdev_usage_allowed_for_p2p_dev(psoc)) as i32)) != 0)) {
        status = wlan_p2p_set_rand_mac_for_p2p_dev(psoc, ((wlan_p2p_psoc_priv_get_sta_vdev_id(psoc)) as u32), policy_mgr_mode_specific_get_channel(psoc, (((3 as i32)) as u32)), (0 as u64), (0 as u32));
    }
    return (0 as u32);
}

// source line 266
#[unsafe(no_mangle)]
pub unsafe extern "C" fn if_mgr_ap_stop_bss(mut vdev: *mut wlan_objmgr_vdev, mut event_data: *mut if_mgr_event_data) -> u32 {
    return (0 as u32);
}

// source line 273
#[unsafe(no_mangle)]
pub unsafe extern "C" fn if_mgr_ap_stop_bss_complete(mut vdev: *mut wlan_objmgr_vdev, mut event_data: *mut if_mgr_event_data) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut mcc_scc_switch: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return (((16 as i32)) as u32);
    }
    if ((((((wlan_vdev_mlme_get_opmode(vdev)) == ((((1 as i32)) as u32)))) || (((wlan_vdev_mlme_get_opmode(vdev)) == ((((3 as i32)) as u32)))))) && ((!(wlan_mlme_is_aux_emlsr_support(psoc))))) {
        wlan_handle_emlsr_sta_concurrency(psoc, ((0 as i32)) != 0, ((1 as i32)) != 0);
    }
    if (((((cfg_p2p_is_roam_config_disabled(psoc)) as i32)) != 0) && (((wlan_vdev_mlme_get_opmode(vdev)) == ((((3 as i32)) as u32))))) {
        if_mgr_enable_roaming(pdev, vdev, (((1 as i32)) as u32));
    }
    if_mgr_enable_roaming(pdev, vdev, (((8 as i32)) as u32));
    policy_mgr_get_mcc_scc_switch(psoc, (((&raw mut (mcc_scc_switch))) as *mut u8));
    if ((((wlan_vdev_mlme_get_opmode(vdev)) == ((((3 as i32)) as u32)))) && (((((mcc_scc_switch) as i32)) == ((4 as i32))))) {
        policy_mgr_check_concurrent_intf_and_restart_sap(psoc, ((0 as i32)) != 0);
    }
    if policy_mgr_is_vdev_ll_lt_sap(psoc, ((wlan_vdev_get_id(vdev)) as u32)) {
        policy_mgr_ll_lt_sap_restart_concurrent_sap(psoc, (((3 as i32)) as u32));
    }
    if ((((wlan_vdev_mlme_get_opmode(vdev)) == ((((3 as i32)) as u32)))) && ((((ucfg_p2p_is_sta_vdev_usage_allowed_for_p2p_dev(psoc)) as i32)) != 0)) {
        status = wlan_p2p_del_random_mac(psoc, ((wlan_p2p_psoc_priv_get_sta_vdev_id(psoc)) as u32), (0 as u64));
    }
    return (0 as u32);
}

// source line 330
#[unsafe(no_mangle)]
pub unsafe extern "C" fn if_mgr_ap_csa_complete(mut vdev: *mut wlan_objmgr_vdev, mut event_data: *mut if_mgr_event_data) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut status: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    let mut csa_reason: u32 = 0 as u32;
    let mut is_ll_sap: bool = false;
    '__lbl_skip_restart_check: {
        status = (0 as u32);
        csa_reason = (0 as u32);
        pdev = wlan_vdev_get_pdev(vdev);
        if (!(!(pdev).is_null())) {
            return (((16 as i32)) as u32);
        }
        psoc = wlan_pdev_get_psoc(pdev);
        if (!(!(psoc).is_null())) {
            return (((16 as i32)) as u32);
        }
        if !(event_data).is_null() {
            csa_reason = (*((((*(event_data)).data) as *mut u32)));
        }
        vdev_id = wlan_vdev_get_id(vdev);
        status = wlan_p2p_check_and_force_scc_go_plus_go(psoc, vdev);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((120 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: force scc failure with status: %d\0".as_ptr()) as *const u8), ((b"if_mgr_ap_csa_complete\0".as_ptr()) as *const u8), status);
        }
        is_ll_sap = policy_mgr_is_vdev_ll_lt_sap(psoc, ((vdev_id) as u32));
        if (((!(is_ll_sap))) && (((csa_reason) == ((((16 as i32)) as u32))))) {
            qdf_trace_msg((((120 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: For reason %d Skip check for channel change\0".as_ptr()) as *const u8), ((b"if_mgr_ap_csa_complete\0".as_ptr()) as *const u8), csa_reason);
            break '__lbl_skip_restart_check;
        }
        if ((wlan_vdev_mlme_get_opmode(vdev)) == ((((3 as i32)) as u32))) {
            policy_mgr_check_sap_go_force_scc(psoc, vdev, (((13 as i32)) as u32));
        } else {
            if is_ll_sap {
                policy_mgr_ll_lt_sap_restart_concurrent_sap(psoc, (((2 as i32)) as u32));
            } else {
                policy_mgr_check_concurrent_intf_and_restart_sap(psoc, wlan_util_vdev_mgr_get_acs_mode_for_vdev(vdev));
            }
        }
    } // label: skip_restart_check
    wlan_tdls_notify_channel_switch_complete(psoc, vdev_id);
    if wlan_ll_sap_is_bearer_switch_req_on_csa(psoc, vdev_id) {
        wlan_ll_sap_switch_bearer_on_ll_sap_csa_complete(psoc, vdev_id);
    }
    return status;
    0 as u32
}

// source line 386
#[unsafe(no_mangle)]
pub unsafe extern "C" fn if_mgr_ap_csa_start(mut vdev: *mut wlan_objmgr_vdev, mut event_data: *mut if_mgr_event_data) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut op_mode: u32 = 0 as u32;
    let mut status: u32 = (0 as u32);
    let mut vdev_id: u8 = 0 as u8;
    op_mode = wlan_vdev_mlme_get_opmode(vdev);
    if ((((op_mode) != ((((1 as i32)) as u32)))) && (((op_mode) != ((((3 as i32)) as u32))))) {
        return status;
    }
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return (((16 as i32)) as u32);
    }
    vdev_id = wlan_vdev_get_id(vdev);
    wlan_tdls_notify_channel_switch_start(psoc, vdev);
    if wlan_ll_sap_is_bearer_switch_req_on_csa(psoc, vdev_id) {
        status = wlan_ll_sap_switch_bearer_on_ll_sap_csa(psoc, vdev_id);
    }
    return status;
}

// source line 421
#[unsafe(no_mangle)]
pub unsafe extern "C" fn if_mgr_ap_channel_selected(mut vdev: *mut wlan_objmgr_vdev, mut event_data: *mut if_mgr_event_data) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut sta_count: u8 = 0 as u8;
    let mut i: u8 = 0 as u8;
    let mut freq_list: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut sap_freq: u32 = ((*(event_data)).ap_info).ap_freq;
    let mut is_mcc: bool = ((0 as i32)) != 0;
    psoc = wlan_vdev_get_psoc(vdev);
    sta_count = ((policy_mgr_get_mode_specific_conn_info(psoc, (((&raw mut (freq_list))) as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (0 as u32))) as u8);
    if (!((sta_count) != 0)) {
        return (0 as u32);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((sta_count) as i32)))) { break '__kf_loop_1; }
            if (((((*((((&raw mut (freq_list))) as *mut u32)).wrapping_offset((i) as isize))) != (sap_freq))) && ((((policy_mgr_are_2_freq_on_same_mac(psoc, (*((((&raw mut (freq_list))) as *mut u32)).wrapping_offset((i) as isize)), sap_freq)) as i32)) != 0)) {
                is_mcc = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if (!(is_mcc)) {
        return (0 as u32);
    }
    __qdf_trace_noop((((120 as i32)) as u32), ((b"STA and SAP are in MCC, teardown TDLS\0".as_ptr()) as *const u8));
    wlan_tdls_check_and_teardown_links_sync(psoc, vdev);
    return (0 as u32);
}

