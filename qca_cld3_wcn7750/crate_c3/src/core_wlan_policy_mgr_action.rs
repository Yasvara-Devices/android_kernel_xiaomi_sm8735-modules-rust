// ===========================================================================
// LAYER 1: Module Core Logic — wlan_policy_mgr_action
// Source: qcom/opensource/wlan/qcacld-3.0/components/cmn_services/policy_mgr/src/wlan_policy_mgr_action.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    #[unsafe(no_mangle)]
    pub static mut policy_mgr_get_current_pref_hw_mode_ptr: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> u32> = None;
}
pub use __globals::policy_mgr_get_current_pref_hw_mode_ptr;

// source line 56
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_dump_freq_range_n_vdev_map(mut num_vdev_mac_entries: u32, mut vdev_mac_map: *mut policy_mgr_vdev_mac_map, mut num_mac_freq: u32, mut mac_freq_range: *mut policy_mgr_pdev_mac_freq_map) {
    let mut log_str: [u8; 100] = { let mut __init: [u8; 100] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut str_len: u32 = (((100 as i32)) as u32);
    let mut len: u32 = (0 as u32);
    let mut i: u32 = 0 as u32;
    if !(mac_freq_range).is_null() {
        {
            { { let __v: u32 = (0 as u32); i = __v; __v }; { let __v: u32 = (0 as u32); len = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_mac_freq))) { break '__kf_loop_1; }
                { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (log_str))) as *mut u8)).wrapping_offset((len) as isize), ((((str_len).wrapping_sub(len))) as u64), ((b"mac %d: %d => %d \0".as_ptr()) as *const u8), ((*(mac_freq_range).wrapping_offset((i) as isize))).mac_id, ((*(mac_freq_range).wrapping_offset((i) as isize))).start_freq, ((*(mac_freq_range).wrapping_offset((i) as isize))).end_freq)) as u32)); len = __nv; __nv };
            }
        }
        if (num_mac_freq) != 0 {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"Freq range:: %s\0".as_ptr()) as *const u8), (((&raw mut (log_str))) as *mut u8));
        }
    }
    if (((!(!(vdev_mac_map).is_null()))) || ((!((num_vdev_mac_entries) != 0)))) {
        return;
    }
    {
        { { let __v: u32 = (0 as u32); i = __v; __v }; { let __v: u32 = (0 as u32); len = __v; __v } };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_vdev_mac_entries))) { break '__kf_loop_2; }
            { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (log_str))) as *mut u8)).wrapping_offset((len) as isize), ((((str_len).wrapping_sub(len))) as u64), ((b"vdev %d -> mac %d \0".as_ptr()) as *const u8), ((*(vdev_mac_map).wrapping_offset((i) as isize))).vdev_id, ((*(vdev_mac_map).wrapping_offset((i) as isize))).mac_id)) as u32)); len = __nv; __nv };
        }
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"Vdev Map:: %s\0".as_ptr()) as *const u8), (((&raw mut (log_str))) as *mut u8));
}

// source line 88
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_hw_mode_transition_cb(mut old_hw_mode_index: u32, mut new_hw_mode_index: u32, mut num_vdev_mac_entries: u32, mut vdev_mac_map: *mut policy_mgr_vdev_mac_map, mut num_mac_freq: u32, mut mac_freq_range: *mut policy_mgr_pdev_mac_freq_map, mut context: *mut wlan_objmgr_psoc) {
    let mut status: u32 = 0 as u32;
    let mut hw_mode: policy_mgr_hw_mode_params = core::mem::zeroed::<policy_mgr_hw_mode_params>();
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(context);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid context\0".as_ptr()) as *const u8), ((b"policy_mgr_hw_mode_transition_cb\0".as_ptr()) as *const u8));
        return;
    }
    if (!(!(vdev_mac_map).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_mac_map is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_hw_mode_transition_cb\0".as_ptr()) as *const u8));
        return;
    }
    status = policy_mgr_get_hw_mode_from_idx(context, new_hw_mode_index, (((&raw mut (hw_mode))) as *mut policy_mgr_hw_mode_params));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get HW mode for index %d reason: %d\0".as_ptr()) as *const u8), ((b"policy_mgr_hw_mode_transition_cb\0".as_ptr()) as *const u8), new_hw_mode_index, status);
        return;
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"HW mode: old %d new %d, DBS %d Agile %d SBS %d, MAC0:: SS:Tx %d Rx %d, BW %d band %d, MAC1:: SS:Tx %d Rx %d, BW %d\0".as_ptr()) as *const u8), old_hw_mode_index, new_hw_mode_index, (((hw_mode).dbs_cap) as i32), (((hw_mode).agile_dfs_cap) as i32), (((hw_mode).sbs_cap) as i32), (((hw_mode).mac0_tx_ss) as i32), (((hw_mode).mac0_rx_ss) as i32), (((hw_mode).mac0_bw) as i32), (((hw_mode).mac0_band_cap) as i32), (((hw_mode).mac1_tx_ss) as i32), (((hw_mode).mac1_rx_ss) as i32), (((hw_mode).mac1_bw) as i32));
    policy_mgr_dump_freq_range_n_vdev_map(num_vdev_mac_entries, vdev_mac_map, num_mac_freq, mac_freq_range);
    policy_mgr_update_hw_mode_conn_info(context, num_vdev_mac_entries, vdev_mac_map, hw_mode, num_mac_freq, mac_freq_range);
    if ((*(pm_ctx)).mode_change_cb).is_some() {
        (((*(pm_ctx)).mode_change_cb).unwrap_unchecked())();
    }
    return;
}

// source line 141
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_check_n_start_opportunistic_timer(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut status: u32 = (((16 as i32)) as u32);
    let mut reason: u32 = (0 as u32);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PM ctx not valid. Oppurtunistic timer cannot start\0".as_ptr()) as *const u8), ((b"policy_mgr_check_n_start_opportunistic_timer\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (policy_mgr_need_opportunistic_upgrade(psoc, (((&raw mut (reason))) as *mut u32))) != 0 {
        qdf_mc_timer_stop((((&raw mut (*(pm_ctx)).dbs_opportunistic_timer)) as *mut qdf_mc_timer_s));
        status = qdf_mc_timer_start((((&raw mut (*(pm_ctx)).dbs_opportunistic_timer)) as *mut qdf_mc_timer_s), (((5000 as i32)) as u32));
        if (!((((0 as u32)) == (status)))) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to start dbs opportunistic timer\0".as_ptr()) as *const u8), ((b"policy_mgr_check_n_start_opportunistic_timer\0".as_ptr()) as *const u8));
        }
    }
    return status;
}

// source line 166
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_pdev_set_hw_mode(mut psoc: *mut wlan_objmgr_psoc, mut session_id: u32, mut mac0_ss: u32, mut mac0_bw: u32, mut mac1_ss: u32, mut mac1_bw: u32, mut mac0_band_cap: u32, mut dbs: u32, mut dfs: u32, mut sbs: u32, mut reason: u32, mut next_action: u8, mut action: u32, mut request_id: u32) -> u32 {
    let mut hw_mode_index: i8 = 0 as i8;
    let mut msg: policy_mgr_hw_mode = core::mem::zeroed::<policy_mgr_hw_mode>();
    let mut status: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid context\0".as_ptr()) as *const u8), ((b"policy_mgr_pdev_set_hw_mode\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!((((*(pm_ctx)).sme_cbacks).sme_pdev_set_hw_mode).is_some())) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"NOT supported\0".as_ptr()) as *const u8));
        return (((11 as i32)) as u32);
    }
    if (((((((2 as i32)) as u32)) == (mac0_ss))) && ((!(((*(pm_ctx)).user_cfg).enable2x2)))) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"2x2 is not allowed downgrading to 1x1 for mac0\0".as_ptr()) as *const u8));
        mac0_ss = (((1 as i32)) as u32);
    }
    if (((((((2 as i32)) as u32)) == (mac1_ss))) && ((!(((*(pm_ctx)).user_cfg).enable2x2)))) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"2x2 is not allowed downgrading to 1x1 for mac1\0".as_ptr()) as *const u8));
        mac1_ss = (((1 as i32)) as u32);
    }
    hw_mode_index = policy_mgr_get_hw_mode_idx_from_dbs_hw_list(psoc, mac0_ss, mac0_bw, mac1_ss, mac1_bw, mac0_band_cap, dbs, dfs, sbs);
    if ((((hw_mode_index) as i32)) < ((0 as i32))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid HW mode index obtained\0".as_ptr()) as *const u8), ((b"policy_mgr_pdev_set_hw_mode\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((((((*(pm_ctx)).hdd_cbacks).hdd_is_cac_in_progress).is_some()) && ((((((((*(pm_ctx)).hdd_cbacks).hdd_is_cac_in_progress).unwrap_unchecked())()) as i32)) != 0))) && ((!(policy_mgr_is_hw_dbs_2x2_capable(psoc))))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SAP CAC_IN_PROGRESS state, drop WMI_PDEV_SET_HW_MODE_CMDID\0".as_ptr()) as *const u8), ((b"policy_mgr_pdev_set_hw_mode\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (msg).hw_mode_index = ((hw_mode_index) as u32);
    (msg).set_hw_mode_cb = ((policy_mgr_pdev_set_hw_mode_cb as *const ()) as *mut core::ffi::c_void);
    (msg).reason = reason;
    (msg).session_id = session_id;
    (msg).next_action = next_action;
    (msg).action = action;
    (msg).context = psoc;
    (msg).request_id = request_id;
    __qdf_trace_noop((((79 as i32)) as u32), ((b"set hw mode to sme: hw_mode_index: %d session:%d reason:%d action %d request_id %d\0".as_ptr()) as *const u8), (msg).hw_mode_index, (msg).session_id, (msg).reason, action, (msg).request_id);
    status = ((((*(pm_ctx)).sme_cbacks).sme_pdev_set_hw_mode).unwrap_unchecked())(msg);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set hw mode to SME\0".as_ptr()) as *const u8), ((b"policy_mgr_pdev_set_hw_mode\0".as_ptr()) as *const u8));
        return status;
    }
    return (0 as u32);
}

// source line 262
unsafe extern "C" fn policy_mgr_get_sap_bw(mut psoc: *mut wlan_objmgr_psoc, mut bw: *mut u32) -> u32 {
    let mut freq_list: [u32; 5] = core::mem::zeroed::<[u32; 5]>();
    let mut vdev_id_list: [u8; 5] = core::mem::zeroed::<[u8; 5]>();
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if ((((policy_mgr_get_mode_specific_conn_info(psoc, (((((((&raw mut (freq_list))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (((((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((1 as i32)) as u32))) != ((((1 as i32)) as u32)))) || ((!(wlan_reg_is_6ghz_chan_freq((((*((((&raw mut (freq_list))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u16)))))) {
        return (((11 as i32)) as u32);
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (*((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)), (((24 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_get_sap_bw\0".as_ptr()) as *const u8), (((*((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32));
        return (((4 as i32)) as u32);
    }
    (*(bw)) = wlan_mlme_get_ap_oper_ch_width(vdev);
    wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
    return (0 as u32);
}

// source line 301
unsafe extern "C" fn policy_mgr_get_sap_ch_width_update_action(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut ch_freq: u32, mut next_action: *mut u32, mut reason: *mut u32) {
    let mut cur_bw: u32 = 0 as u32;
    let mut freq_list: [u32; 5] = core::mem::zeroed::<[u32; 5]>();
    let mut vdev_id_list: [u8; 5] = core::mem::zeroed::<[u8; 5]>();
    let mut eht_capab: bool = ((0 as i32)) != 0;
    policy_mgr_stop_opportunistic_timer(psoc);
    if (((((((((0 as u32)) != (wlan_psoc_mlme_get_11be_capab(psoc, (((&raw mut (eht_capab))) as *mut bool))))) || ((!(eht_capab))))) || ((((0 as u32)) != (policy_mgr_get_sap_bw(psoc, (((&raw mut (cur_bw))) as *mut u32))))))) || (((cur_bw) < ((((3 as i32)) as u32))))) {
        return;
    }
    policy_mgr_get_mode_specific_conn_info(psoc, (((((((&raw mut (freq_list))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (((((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((1 as i32)) as u32));
    if ((((((cur_bw) == ((((7 as i32)) as u32)))) && ((ch_freq) != 0))) && ((((policy_mgr_is_conn_lead_to_dbs_sbs(psoc, vdev_id, ch_freq)) as i32)) != 0)) {
        (*(next_action)) = (((16 as i32)) as u32);
    } else {
        if ((((((((cur_bw) == ((((3 as i32)) as u32)))) && ((!((ch_freq) != 0))))) && ((!(policy_mgr_is_conn_lead_to_dbs_sbs(psoc, (*((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (freq_list))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))))))) && (((!(reason).is_null()) && ((((((*(reason))) == ((0 as u32)))) || ((((*(reason))) == ((((4 as i32)) as u32))))))))) {
            (*(next_action)) = (((17 as i32)) as u32);
        }
    }
}

// source line 338
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_need_opportunistic_upgrade(mut psoc: *mut wlan_objmgr_psoc, mut reason: *mut u32) -> u32 {
    let mut conn_index: u32 = 0 as u32;
    let mut upgrade: u32 = 0 as u32;
    let mut preferred_dbs_action: u32 = 0 as u32;
    let mut mac: u8 = 0 as u8;
    let mut hw_mode: policy_mgr_hw_mode_params = core::mem::zeroed::<policy_mgr_hw_mode_params>();
    let mut status: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    '__lbl_exit: {
        '__lbl_done: {
            upgrade = (0 as u32);
            mac = (0 as u8);
            status = (((16 as i32)) as u32);
            if policy_mgr_is_hwmode_offload_enabled(psoc) {
                policy_mgr_get_sap_ch_width_update_action(psoc, (((255 as i32)) as u8), (0 as u32), (((&raw mut (upgrade))) as *mut u32), reason);
                return upgrade;
            }
            pm_ctx = policy_mgr_get_context(psoc);
            if (!(!(pm_ctx).is_null())) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_need_opportunistic_upgrade\0".as_ptr()) as *const u8));
                break '__lbl_exit;
            }
            if ((((policy_mgr_is_hw_dbs_capable(psoc)) as i32)) == ((0 as i32))) {
                __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"driver isn't dbs capable, no further action needed\0".as_ptr()) as *const u8));
                break '__lbl_exit;
            }
            status = policy_mgr_get_current_hw_mode(psoc, (((&raw mut (hw_mode))) as *mut policy_mgr_hw_mode_params));
            if (!((((0 as u32)) == (status)))) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: policy_mgr_get_current_hw_mode failed\0".as_ptr()) as *const u8), ((b"policy_mgr_need_opportunistic_upgrade\0".as_ptr()) as *const u8));
                break '__lbl_exit;
            }
            if (!(((hw_mode).dbs_cap) != 0)) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"current HW mode is non-DBS capable\0".as_ptr()) as *const u8));
                break '__lbl_exit;
            }
            qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
            {
                conn_index = (0 as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }; }
                    if !(((conn_index) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
                    __qdf_trace_noop((((79 as i32)) as u32), ((b"index:%d mac:%d in_use:%d chan:%d org_nss:%d\0".as_ptr()) as *const u8), conn_index, ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mac) as i32), ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32), ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).original_nss);
                    if ((((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mac) as i32)) == ((0 as i32)))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0)) {
                        { let __old = mac; let __nv = (__old | ((((1 as i32)) as u8))); mac = __nv; __nv };
                        if (((3 as i32)) == (((mac) as i32))) {
                            qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
                            break '__lbl_done;
                        }
                    } else {
                        if ((((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mac) as i32)) == ((1 as i32)))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0)) {
                            { let __old = mac; let __nv = (__old | ((((2 as i32)) as u8))); mac = __nv; __nv };
                            if (((((policy_mgr_is_hw_dbs_required_for_band(psoc, (((1 as i32)) as u32))) as i32)) != 0) && ((((wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).freq)) as i32)) != 0)) {
                                qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
                                __qdf_trace_noop((((79 as i32)) as u32), ((b"2X2 DBS capable with 2.4 GHZ connection\0".as_ptr()) as *const u8));
                                break '__lbl_done;
                            }
                            if (((3 as i32)) == (((mac) as i32))) {
                                qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
                                break '__lbl_done;
                            }
                        }
                    }
                }
            }
            upgrade = (((4 as i32)) as u32);
            if !(reason).is_null() {
                (*(reason)) = (((4 as i32)) as u32);
            }
            {
                conn_index = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }; }
                    if !(((conn_index) < ((((4 as i32)) as u32)))) { break '__kf_loop_2; }
                    if ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).original_nss) == ((((2 as i32)) as u32)))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0)) {
                        upgrade = (((5 as i32)) as u32);
                        qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
                        break '__lbl_done;
                    }
                }
            }
            qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
        } // label: done
        if ((((((upgrade) == ((0 as u32)))) && (((((hw_mode).dbs_cap) as i32)) != 0))) && ((((policy_mgr_is_2x2_1x1_dbs_capable(psoc)) as i32)) != 0)) {
            preferred_dbs_action = policy_mgr_get_preferred_dbs_action_table(psoc, (((255 as i32)) as u32), (0 as u32), (0 as u32));
            if (((((hw_mode).action_type) == ((((10 as i32)) as u32)))) && (((preferred_dbs_action) == ((((12 as i32)) as u32))))) {
                upgrade = (((13 as i32)) as u32);
                if !(reason).is_null() {
                    (*(reason)) = (((10 as i32)) as u32);
                }
            } else {
                if (((((hw_mode).action_type) == ((((12 as i32)) as u32)))) && (((preferred_dbs_action) == ((((10 as i32)) as u32))))) {
                    upgrade = (((11 as i32)) as u32);
                    if !(reason).is_null() {
                        (*(reason)) = (((10 as i32)) as u32);
                    }
                }
            }
        }
    } // label: exit
    return upgrade;
    0 as u32
}

// source line 454
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_connection_table_entry_info(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut conn_table_entry: *mut policy_mgr_vdev_entry_info) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut status: u32 = 0 as u32;
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut mac_id: u32 = 0 as u32;
    '__lbl_rel_ref: {
        status = (((4 as i32)) as u32);
        vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, vdev_id, (((24 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_get_connection_table_entry_info\0".as_ptr()) as *const u8));
            return status;
        }
        chan = wlan_vdev_get_active_channel(vdev);
        if (!(!(chan).is_null())) {
            break '__lbl_rel_ref;
        }
        vdev_mlme = wlan_vdev_mlme_get_cmpt_obj(vdev);
        if (!(!(vdev_mlme).is_null())) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d component object is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_get_connection_table_entry_info\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            break '__lbl_rel_ref;
        }
        mac_id = wlan_mlme_get_vdev_mac_id(vdev);
        if ((mac_id) > ((((2 as i32)) as u32))) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid mac for vdev %d\0".as_ptr()) as *const u8), ((b"policy_mgr_get_connection_table_entry_info\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            break '__lbl_rel_ref;
        }
        (*(conn_table_entry)).r#type = (((((*(vdev_mlme)).mgmt).generic).r#type) as u32);
        (*(conn_table_entry)).sub_type = (((((*(vdev_mlme)).mgmt).generic).subtype) as u32);
        (*(conn_table_entry)).vdev_id = vdev_id;
        (*(conn_table_entry)).mhz = (((*(chan)).ch_freq) as u32);
        (*(conn_table_entry)).chan_width = (*(chan)).ch_width;
        (*(conn_table_entry)).ch_flagext = (*(chan)).ch_flagext;
        (*(conn_table_entry)).mac_id = mac_id;
        status = (0 as u32);
    } // label: rel_ref
    wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
    return status;
    0 as u32
}

// source line 500
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_update_connection_info(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u32) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    let mut conn_index: u32 = (0 as u32);
    let mut ch_freq: u32 = 0 as u32;
    let mut cur_freq: u32 = 0 as u32;
    let mut found: bool = ((0 as i32)) != 0;
    let mut conn_table_entry: policy_mgr_vdev_entry_info = core::mem::zeroed::<policy_mgr_vdev_entry_info>();
    let mut chain_mask: u32 = (0 as u32);
    let mut nss_2g: u8 = 0 as u8;
    let mut nss_5g: u8 = 0 as u8;
    let mut mode: u32 = 0 as u32;
    let mut nss: u32 = (0 as u32);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_update_connection_info\0".as_ptr()) as *const u8));
        return status;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    '__kf_loop_1: while (((((((4 as i32)) as u32)) > (conn_index))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0)) {
        if ((vdev_id) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).vdev_id)) {
            found = ((1 as i32)) != 0;
            break '__kf_loop_1;
        }
        { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old };
    }
    if (!(found)) {
        qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can't find vdev_id %d in pm_conc_connection_list\0".as_ptr()) as *const u8), ((b"policy_mgr_update_connection_info\0".as_ptr()) as *const u8), vdev_id);
        return (((28 as i32)) as u32);
    }
    status = policy_mgr_get_connection_table_entry_info((*(pm_ctx)).pdev, ((vdev_id) as u8), (((&raw mut (conn_table_entry))) as *mut policy_mgr_vdev_entry_info));
    if (((0 as u32)) != (status)) {
        qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can't find vdev_id %d in connection table\0".as_ptr()) as *const u8), ((b"policy_mgr_update_connection_info\0".as_ptr()) as *const u8), vdev_id);
        return status;
    }
    cur_freq = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).freq;
    mode = policy_mgr_qdf_opmode_to_pm_con_mode(psoc, wlan_get_opmode_from_vdev_id((*(pm_ctx)).pdev, ((vdev_id) as u8)), ((vdev_id) as u8));
    ch_freq = (conn_table_entry).mhz;
    status = policy_mgr_get_nss_for_vdev(psoc, mode, (((&raw mut (nss_2g))) as *mut u8), (((&raw mut (nss_5g))) as *mut u8));
    if (((0 as u32)) == (status)) {
        if (((((((wlan_reg_is_24ghz_ch_freq(ch_freq)) as i32)) != 0) && (((((nss_2g) as i32)) > ((1 as i32)))))) || ((((((wlan_reg_is_5ghz_ch_freq(ch_freq)) as i32)) != 0) && (((((nss_5g) as i32)) > ((1 as i32))))))) {
            chain_mask = (((1 as i32)) as u32);
        } else {
            chain_mask = (0 as u32);
        }
        nss = (((if (((wlan_reg_is_24ghz_ch_freq(ch_freq)) as i32)) != 0 { ((nss_2g) as i32) } else { ((nss_5g) as i32) })) as u32);
    } else {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error in getting nss\0".as_ptr()) as *const u8), ((b"policy_mgr_update_connection_info\0".as_ptr()) as *const u8));
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"update PM connection table for vdev:%d\0".as_ptr()) as *const u8), vdev_id);
    policy_mgr_update_conc_list(psoc, conn_index, mode, ch_freq, policy_mgr_get_bw((conn_table_entry).chan_width), (((conn_table_entry).mac_id) as u8), chain_mask, nss, vdev_id, ((1 as i32)) != 0, ((1 as i32)) != 0, (conn_table_entry).ch_flagext);
    policy_mgr_dump_current_concurrency(psoc);
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    if ((((((((mode) == ((((1 as i32)) as u32)))) || (((mode) == ((((3 as i32)) as u32)))))) || (((mode) == ((0 as u32)))))) || (((mode) == ((((2 as i32)) as u32))))) {
        policy_mgr_update_dfs_master_dynamic_enabled(psoc, ((0 as i32)) != 0, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel));
    }
    policy_mgr_check_n_start_opportunistic_timer(psoc);
    if (((((policy_mgr_is_conc_sap_present_on_sta_freq(psoc, mode, cur_freq)) as i32)) != 0) && ((((policy_mgr_update_indoor_concurrency(psoc, ((vdev_id) as u8), (0 as u32), (((4 as i32)) as u32))) as i32)) != 0)) {
        wlan_reg_recompute_current_chan_list(psoc, (*(pm_ctx)).pdev);
    } else {
        if policy_mgr_update_indoor_concurrency(psoc, ((vdev_id) as u8), cur_freq, (((3 as i32)) as u32)) {
            wlan_reg_recompute_current_chan_list(psoc, (*(pm_ctx)).pdev);
        } else {
            if (((((wlan_reg_get_keep_6ghz_sta_cli_connection((*(pm_ctx)).pdev)) as i32)) != 0) && (((((mode) == ((0 as u32)))) || (((mode) == ((((2 as i32)) as u32))))))) {
                wlan_reg_recompute_current_chan_list(psoc, (*(pm_ctx)).pdev);
            }
        }
    }
    ml_nlink_conn_change_notify(psoc, ((vdev_id) as u8), (((16 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_nlink_change_event));
    return (0 as u32);
}

// source line 606
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_update_and_wait_for_connection_update(mut psoc: *mut wlan_objmgr_psoc, mut session_id: u8, mut ch_freq: u32, mut reason: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((79 as i32)) as u32), ((b"session:%d ch_freq:%d reason:%d\0".as_ptr()) as *const u8), ((session_id) as i32), ch_freq, reason);
    status = policy_mgr_reset_connection_update(psoc);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: clearing event failed\0".as_ptr()) as *const u8), ((b"policy_mgr_update_and_wait_for_connection_update\0".as_ptr()) as *const u8));
    }
    status = policy_mgr_current_connections_update(psoc, ((session_id) as u32), ch_freq, reason, (0 as u32));
    if (((((16 as i32)) as u32)) == (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: connections update failed\0".as_ptr()) as *const u8), ((b"policy_mgr_update_and_wait_for_connection_update\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((0 as u32)) == (status)) {
        status = policy_mgr_wait_for_connection_update(psoc);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: qdf wait for event failed\0".as_ptr()) as *const u8), ((b"policy_mgr_update_and_wait_for_connection_update\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
    }
    return (0 as u32);
}

// source line 641
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_dbs_allowed_for_concurrency(mut psoc: *mut wlan_objmgr_psoc, mut new_conn_mode: u32) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut count: u32 = 0 as u32;
    let mut dbs_for_sta_sta: u32 = 0 as u32;
    let mut dbs_for_sta_p2p: u32 = 0 as u32;
    let mut ret: bool = ((1 as i32)) != 0;
    let mut ch_sel_plcy: u32 = 0 as u32;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid context\0".as_ptr()) as *const u8), ((b"policy_mgr_is_dbs_allowed_for_concurrency\0".as_ptr()) as *const u8));
        return ret;
    }
    count = policy_mgr_get_connection_count(psoc);
    if ((((count) != ((((1 as i32)) as u32)))) || (((new_conn_mode) == ((((18 as i32)) as u32))))) {
        return ret;
    }
    ch_sel_plcy = ((*(pm_ctx)).cfg).chnl_select_plcy;
    dbs_for_sta_sta = ((ch_sel_plcy) & ((((1 as i32)) as u32)));
    dbs_for_sta_p2p = ((((ch_sel_plcy) & ((((2 as i32)) as u32)))) >> (((1 as i32)) as u32));
    match ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode) as i128) {
        0 => '__kf_sw_1: {
            match ((new_conn_mode) as i128) {
                0 => '__kf_sw_2: {
                    if (!((dbs_for_sta_sta) != 0)) {
                        return ((0 as i32)) != 0;
                    }
                    break '__kf_sw_2;
                },
                7 | 2 | 3 => '__kf_sw_2: {
                    if (!((dbs_for_sta_p2p) != 0)) {
                        return ((0 as i32)) != 0;
                    }
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
            }
            break '__kf_sw_1;
        },
        2 | 3 => '__kf_sw_1: {
            match ((new_conn_mode) as i128) {
                0 => '__kf_sw_3: {
                    if (!((dbs_for_sta_p2p) != 0)) {
                        return ((0 as i32)) != 0;
                    }
                    break '__kf_sw_3;
                },
                _ => '__kf_sw_3: {
                    break '__kf_sw_3;
                },
            }
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            match ((new_conn_mode) as i128) {
                0 | 1 | 11 => '__kf_sw_4: {
                    return ((1 as i32)) != 0;
                },
                _ => '__kf_sw_4: {
                    return ((0 as i32)) != 0;
                },
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 709
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_chnl_in_diff_band(mut psoc: *mut wlan_objmgr_psoc, mut ch_freq: u32) -> bool {
    let mut i: u8 = 0 as u8;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_is_chnl_in_diff_band\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
            if ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).in_use {
                if (!(wlan_reg_is_same_band_freqs(ch_freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).freq))) {
                    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
                    __qdf_trace_noop((((79 as i32)) as u32), ((b"channel is in diff band\0".as_ptr()) as *const u8));
                    return ((1 as i32)) != 0;
                }
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return ((0 as i32)) != 0;
}

// source line 740
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_hwmode_set_for_given_chnl(mut psoc: *mut wlan_objmgr_psoc, mut ch_freq: u32) -> bool {
    let mut band: u32 = 0 as u32;
    let mut is_hwmode_dbs: bool = false;
    let mut dbs_required_for_2g: bool = false;
    if policy_mgr_is_hwmode_offload_enabled(psoc) {
        return ((1 as i32)) != 0;
    }
    if ((((policy_mgr_is_hw_dbs_capable(psoc)) as i32)) == ((0 as i32))) {
        return ((1 as i32)) != 0;
    }
    if wlan_reg_is_24ghz_ch_freq(ch_freq) {
        band = (0 as u32);
    } else {
        band = (((1 as i32)) as u32);
    }
    is_hwmode_dbs = policy_mgr_is_current_hwmode_dbs(psoc);
    dbs_required_for_2g = policy_mgr_is_hw_dbs_required_for_band(psoc, (((1 as i32)) as u32));
    if ((((((band) == ((0 as u32)))) && ((((dbs_required_for_2g) as i32)) != 0))) && ((!(is_hwmode_dbs)))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HW mode is not yet in DBS!!!!!\0".as_ptr()) as *const u8), ((b"policy_mgr_is_hwmode_set_for_given_chnl\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 784
unsafe extern "C" fn policy_mgr_pri_id_to_con_mode(mut pri_id: u32) -> u32 {
    match ((pri_id) as i128) {
        1 => '__kf_sw_1: {
            return (0 as u32);
        },
        2 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((8 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 802
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_preferred_dbs_action_table(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u32, mut ch_freq: u32, mut reason: u32) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut pri_conn_mode: u32 = 0 as u32;
    let mut new_conn_mode: u32 = 0 as u32;
    let mut new_conn_op_mode: u32 = 0 as u32;
    let mut band_pref_5g: bool = false;
    let mut vdev_priority_enabled: bool = false;
    let mut dbs_2x2_5g_1x1_2g_supported: bool = false;
    let mut dbs_2x2_2g_1x1_5g_supported: bool = false;
    let mut vdev_pri_list: u32 = 0 as u32;
    let mut vdev_pri_id: u32 = 0 as u32;
    let mut ch_freq_list: [u32; 5] = core::mem::zeroed::<[u32; 5]>();
    let mut vdev_list: [u8; 5] = core::mem::zeroed::<[u8; 5]>();
    let mut vdev_count: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut found: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                pri_conn_mode = (((8 as i32)) as u32);
                new_conn_mode = (((8 as i32)) as u32);
                new_conn_op_mode = (((18 as i32)) as u32);
                band_pref_5g = ((1 as i32)) != 0;
                vdev_priority_enabled = ((0 as i32)) != 0;
                vdev_count = (0 as u32);
                pm_ctx = policy_mgr_get_context(psoc);
                if (!(!(pm_ctx).is_null())) {
                    qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_preferred_dbs_action_table\0".as_ptr()) as *const u8));
                    return (0 as u32);
                }
                dbs_2x2_5g_1x1_2g_supported = policy_mgr_is_2x2_5G_1x1_2G_dbs_capable(psoc);
                dbs_2x2_2g_1x1_5g_supported = policy_mgr_is_2x2_2G_1x1_5G_dbs_capable(psoc);
                __qdf_trace_noop((((79 as i32)) as u32), ((b"target support DBS1 %d DBS2 %d\0".as_ptr()) as *const u8), ((dbs_2x2_5g_1x1_2g_supported) as i32), ((dbs_2x2_2g_1x1_5g_supported) as i32));
                if (((!(dbs_2x2_5g_1x1_2g_supported))) && ((!(dbs_2x2_2g_1x1_5g_supported)))) {
                    return (0 as u32);
                }
                if (!(dbs_2x2_5g_1x1_2g_supported)) {
                    band_pref_5g = ((0 as i32)) != 0;
                    __qdf_trace_noop((((79 as i32)) as u32), ((b"target only supports DBS2!\0".as_ptr()) as *const u8));
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                if (!(dbs_2x2_2g_1x1_5g_supported)) {
                    __qdf_trace_noop((((79 as i32)) as u32), ((b"target only supports DBS1!\0".as_ptr()) as *const u8));
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                if ((((((*(pm_ctx)).cfg).dbs_selection_plcy) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))) {
                    band_pref_5g = ((0 as i32)) != 0;
                }
                if ((((((((((*(pm_ctx)).cfg).dbs_selection_plcy) & ((((2 as i32)) as u32)))) >> (((1 as i32)) as u32))) == ((((1 as i32)) as u32)))) && ((((*(pm_ctx)).cfg).vdev_priority_list) != 0)) {
                    vdev_priority_enabled = ((1 as i32)) != 0;
                }
                if (!(vdev_priority_enabled)) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                if ((((vdev_id) != ((((255 as i32)) as u32)))) && ((ch_freq) != 0)) {
                    if (((*(pm_ctx)).hdd_cbacks).hdd_get_device_mode).is_some() {
                        new_conn_op_mode = ((((*(pm_ctx)).hdd_cbacks).hdd_get_device_mode).unwrap_unchecked())(vdev_id);
                    }
                    new_conn_mode = policy_mgr_qdf_opmode_to_pm_con_mode(psoc, new_conn_op_mode, ((vdev_id) as u8));
                    if ((new_conn_mode) == ((((8 as i32)) as u32))) {
                        __qdf_trace_noop((((79 as i32)) as u32), ((b"new vdev %d op_mode %d freq %d reason %d: not prioritized\0".as_ptr()) as *const u8), vdev_id, new_conn_op_mode, ch_freq, reason);
                    } else {
                        __qdf_trace_noop((((79 as i32)) as u32), ((b"new vdev %d op_mode %d freq %d : reason %d\0".as_ptr()) as *const u8), vdev_id, new_conn_op_mode, ch_freq, reason);
                    }
                }
                vdev_pri_list = ((*(pm_ctx)).cfg).vdev_priority_list;
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_wcond_0
            1 => {
                if (!((vdev_pri_list) != 0)) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                vdev_pri_id = ((vdev_pri_list) & ((((15 as i32)) as u32)));
                pri_conn_mode = policy_mgr_pri_id_to_con_mode(vdev_pri_id);
                if ((pri_conn_mode) == ((((8 as i32)) as u32))) {
                    __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev_pri_id %d prioritization not supported\0".as_ptr()) as *const u8), vdev_pri_id);
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                vdev_count = policy_mgr_get_mode_specific_conn_info(psoc, (((&raw mut (ch_freq_list))) as *mut u32), (((&raw mut (vdev_list))) as *mut u8), pri_conn_mode);
                found = ((0 as i32)) != 0;
                {
                    i = (0 as u32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < (vdev_count))) { break '__kf_loop_1; }
                        __qdf_trace_noop((((79 as i32)) as u32), ((b"[%d] vdev %d chan %d conn_mode %d\0".as_ptr()) as *const u8), i, (((*((((&raw mut (vdev_list))) as *mut u8)).wrapping_offset((i) as isize))) as i32), (*((((&raw mut (ch_freq_list))) as *mut u32)).wrapping_offset((i) as isize)), pri_conn_mode);
                        if ((((new_conn_mode) == (pri_conn_mode))) && ((((((*((((&raw mut (vdev_list))) as *mut u8)).wrapping_offset((i) as isize))) as u32)) == (vdev_id)))) {
                            (*((((&raw mut (ch_freq_list))) as *mut u32)).wrapping_offset((i) as isize)) = ch_freq;
                            found = ((1 as i32)) != 0;
                        }
                    }
                }
                if (((!(found))) && (((new_conn_mode) == (pri_conn_mode)))) {
                    (*((((&raw mut (ch_freq_list))) as *mut u32)).wrapping_offset((vdev_count) as isize)) = ch_freq;
                    (*((((&raw mut (vdev_list))) as *mut u8)).wrapping_offset(({ let __old = vdev_count; let __nv = (__old).wrapping_add(1); vdev_count = __nv; __old }) as isize)) = ((vdev_id) as u8);
                }
                if ((vdev_count) > ((((1 as i32)) as u32))) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                if ((vdev_count) > ((0 as u32))) {
                    band_pref_5g = wlan_reg_is_5ghz_ch_freq((*((((&raw mut (ch_freq_list))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: NEXT
            2 => {
                { let __old = vdev_pri_list; let __nv = (__old >> (((4 as i32)) as u32)); vdev_pri_list = __nv; __nv };
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_wend_0
            3 => {
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: DONE
            4 => {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"band_pref_5g %d\0".as_ptr()) as *const u8), ((band_pref_5g) as i32));
                if band_pref_5g {
                    return (((10 as i32)) as u32);
                } else {
                    return (((12 as i32)) as u32);
                }
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as u32
}

// source line 956
unsafe extern "C" fn policy_mgr_get_second_conn_action_table(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u32, mut ch_freq: u32, mut reason: u32) -> *mut [[u32; 2]; 25] {
    let mut preferred_action: u32 = 0 as u32;
    if (!(policy_mgr_is_2x2_1x1_dbs_capable(psoc))) {
        return next_action_two_connection_table;
    }
    preferred_action = policy_mgr_get_preferred_dbs_action_table(psoc, vdev_id, ch_freq, reason);
    match ((preferred_action) as i128) {
        12 => '__kf_sw_1: {
            return next_action_two_connection_2x2_2g_1x1_5g_table;
        },
        _ => '__kf_sw_1: {
            return next_action_two_connection_table;
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut [[u32; 2]; 25])
}

// source line 991
unsafe extern "C" fn policy_mgr_get_third_conn_action_table(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u32, mut ch_freq: u32, mut reason: u32) -> *mut [[u32; 2]; 164] {
    let mut preferred_action: u32 = 0 as u32;
    if (!(policy_mgr_is_2x2_1x1_dbs_capable(psoc))) {
        return next_action_three_connection_table;
    }
    preferred_action = policy_mgr_get_preferred_dbs_action_table(psoc, vdev_id, ch_freq, reason);
    match ((preferred_action) as i128) {
        12 => '__kf_sw_1: {
            return next_action_three_connection_2x2_2g_1x1_5g_table;
        },
        _ => '__kf_sw_1: {
            return next_action_three_connection_table;
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut [[u32; 2]; 164])
}

// source line 1026
unsafe extern "C" fn policy_mgr_get_fourth_conn_action_table(mut psoc: *mut wlan_objmgr_psoc, mut band: u32, mut next_action: *mut u32) -> u32 {
    let mut fourth_index: u32 = (0 as u32);
    let mut fourth_conn_table: *mut [[u32; 2]; 34] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut [[u32; 2]; 34]);
    fourth_index = policy_mgr_get_fourth_connection_pcl_table_index(psoc);
    if (((((34 as i32)) as u32)) == (fourth_index)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: couldn't find index for 4th connection next action table\0".as_ptr()) as *const u8), ((b"policy_mgr_get_fourth_conn_action_table\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    fourth_conn_table = next_action_four_connection_table;
    if (!(!(fourth_conn_table).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(next_action)) = (*(((((((fourth_conn_table) as *mut [u32; 2])).wrapping_offset((fourth_index) as isize))) as *const u32)).wrapping_offset((band) as isize));
    return (0 as u32);
}

// source line 1062
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_conn_lead_to_dbs_sbs(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut freq: u32) -> bool {
    let mut info: [connection_info; 4] = { let mut __init: [connection_info; 4] = core::mem::zeroed();
__init };
    let mut connection_count: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    connection_count = policy_mgr_get_connection_info(psoc, (((&raw mut (info))) as *mut connection_info));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (connection_count))) { break '__kf_loop_1; }
            if ((((vdev_id) as i32)) == (((((*((((&raw mut (info))) as *mut connection_info)).wrapping_offset((i) as isize))).vdev_id) as i32))) {
                continue '__kf_loop_1;
            }
            if (!(policy_mgr_2_freq_always_on_same_mac(psoc, freq, ((*((((&raw mut (info))) as *mut connection_info)).wrapping_offset((i) as isize))).ch_freq))) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 1081
unsafe extern "C" fn policy_mgr_get_next_action(mut psoc: *mut wlan_objmgr_psoc, mut session_id: u32, mut ch_freq: u32, mut reason: u32, mut next_action: *mut u32) -> u32 {
    let mut num_connections: u32 = (0 as u32);
    let mut second_index: u32 = (0 as u32);
    let mut third_index: u32 = (0 as u32);
    let mut second_conn_table: *mut [[u32; 2]; 25] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut [[u32; 2]; 25]);
    let mut third_conn_table: *mut [[u32; 2]; 164] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut [[u32; 2]; 164]);
    let mut band: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut new_conn_mode: u32 = (((18 as i32)) as u32);
    if (!(!(next_action).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: next_action is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_get_next_action\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if policy_mgr_is_hwmode_offload_enabled(psoc) {
        (*(next_action)) = (0 as u32);
        policy_mgr_get_sap_ch_width_update_action(psoc, ((session_id) as u8), ch_freq, next_action, (((&raw mut (reason))) as *mut u32));
        return (0 as u32);
    }
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_next_action\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if wlan_reg_is_24ghz_ch_freq(ch_freq) {
        band = (0 as u32);
    } else {
        band = (((1 as i32)) as u32);
    }
    num_connections = policy_mgr_get_connection_count(psoc);
    __qdf_trace_noop((((79 as i32)) as u32), ((b"num_connections=%d freq=%d\0".as_ptr()) as *const u8), num_connections, ch_freq);
    match ((num_connections) as i128) {
        0 => '__kf_sw_1: {
            if ((band) == ((0 as u32))) {
                if policy_mgr_is_hw_dbs_required_for_band(psoc, (((1 as i32)) as u32)) {
                    (*(next_action)) = (((1 as i32)) as u32);
                } else {
                    (*(next_action)) = (0 as u32);
                }
            } else {
                (*(next_action)) = (0 as u32);
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            second_index = policy_mgr_get_second_connection_pcl_table_index(psoc);
            if (((((25 as i32)) as u32)) == (second_index)) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: couldn't find index for 2nd connection next action table\0".as_ptr()) as *const u8), ((b"policy_mgr_get_next_action\0".as_ptr()) as *const u8));
                return (((16 as i32)) as u32);
            }
            second_conn_table = policy_mgr_get_second_conn_action_table(psoc, session_id, ch_freq, reason);
            (*(next_action)) = (*(((((((second_conn_table) as *mut [u32; 2])).wrapping_offset((second_index) as isize))) as *const u32)).wrapping_offset((band) as isize));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            third_index = policy_mgr_get_third_connection_pcl_table_index(psoc);
            if (((((164 as i32)) as u32)) == (third_index)) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: couldn't find index for 3rd connection next action table\0".as_ptr()) as *const u8), ((b"policy_mgr_get_next_action\0".as_ptr()) as *const u8));
                return (((16 as i32)) as u32);
            }
            third_conn_table = policy_mgr_get_third_conn_action_table(psoc, session_id, ch_freq, reason);
            (*(next_action)) = (*(((((((third_conn_table) as *mut [u32; 2])).wrapping_offset((third_index) as isize))) as *const u32)).wrapping_offset((band) as isize));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            if (policy_mgr_get_fourth_conn_action_table(psoc, band, next_action)) != 0 {
                return (((16 as i32)) as u32);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unexpected num_connections value %d\0".as_ptr()) as *const u8), ((b"policy_mgr_get_next_action\0".as_ptr()) as *const u8), num_connections);
            break '__kf_sw_1;
        },
    }
    if ((reason) == ((((11 as i32)) as u32))) {
        new_conn_mode = (((16 as i32)) as u32);
    } else {
        if (((*(pm_ctx)).hdd_cbacks).hdd_get_device_mode).is_some() {
            new_conn_mode = ((((*(pm_ctx)).hdd_cbacks).hdd_get_device_mode).unwrap_unchecked())(session_id);
        }
    }
    if (((((policy_mgr_is_current_hwmode_dbs(psoc)) as i32)) != 0) && ((!(policy_mgr_is_dbs_allowed_for_concurrency(psoc, new_conn_mode))))) {
        (*(next_action)) = (((4 as i32)) as u32);
    } else {
        if (((!(policy_mgr_is_current_hwmode_dbs(psoc)))) && ((!(policy_mgr_is_dbs_allowed_for_concurrency(psoc, new_conn_mode))))) {
            (*(next_action)) = (0 as u32);
        }
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"idx2=%d idx3=%d next_action=%d, band=%d reason=%d session_id=%d\0".as_ptr()) as *const u8), second_index, third_index, (*(next_action)), band, reason, session_id);
    return (0 as u32);
}

// source line 1205
unsafe extern "C" fn policy_mgr_is_hw_mode_change_required(mut psoc: *mut wlan_objmgr_psoc, mut ch_freq: u32, mut vdev_id: u8) -> bool {
    if policy_mgr_is_hw_dbs_required_for_band(psoc, (((1 as i32)) as u32)) {
        if wlan_reg_is_24ghz_ch_freq(ch_freq) {
            return ((1 as i32)) != 0;
        }
    } else {
        if (((((wlan_reg_is_24ghz_ch_freq(ch_freq)) as i32)) != 0) && ((((policy_mgr_is_any_mode_active_on_band_along_with_session(psoc, vdev_id, (((1 as i32)) as u32))) as i32)) != 0)) {
            return ((1 as i32)) != 0;
        }
        if (((((wlan_reg_is_5ghz_ch_freq(ch_freq)) as i32)) != 0) && ((((policy_mgr_is_any_mode_active_on_band_along_with_session(psoc, vdev_id, (0 as u32))) as i32)) != 0)) {
            return ((1 as i32)) != 0;
        }
    }
    return ((0 as i32)) != 0;
}

// source line 1227
unsafe extern "C" fn policy_mgr_is_ch_width_downgrade_required(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut entry: *mut scan_cache_entry, mut scan_list: *mut qdf_list_s) -> bool {
    if (((((policy_mgr_is_conn_lead_to_dbs_sbs(psoc, vdev_id, ((*(entry)).channel).chan_freq)) as i32)) != 0) || ((wlan_cm_bss_mlo_type(psoc, entry, scan_list)) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1242
unsafe extern "C" fn policy_mgr_check_for_hw_mode_change(mut psoc: *mut wlan_objmgr_psoc, mut scan_list: *mut qdf_list_s, mut vdev_id: u8) -> u32 {
    let mut scan_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut ch_freq: u32 = 0 as u32;
    let mut entry: *mut scan_cache_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry);
    let mut eht_capab: bool = false;
    let mut check_sap_bw_downgrade: bool = false;
    let mut cur_bw: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_end: {
        '__lbl_ch_width_update: {
            scan_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
            cur_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
            next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
            ch_freq = (0 as u32);
            eht_capab = ((0 as i32)) != 0;
            check_sap_bw_downgrade = ((0 as i32)) != 0;
            cur_bw = (((8 as i32)) as u32);
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((24 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                break '__lbl_end;
            }
            if policy_mgr_is_hwmode_offload_enabled(psoc) {
                policy_mgr_stop_opportunistic_timer(psoc);
                wlan_psoc_mlme_get_11be_capab(psoc, (((&raw mut (eht_capab))) as *mut bool));
                if (((((((((eht_capab) as i32)) != 0) && ((((0 as u32)) == (policy_mgr_get_sap_bw(psoc, (((&raw mut (cur_bw))) as *mut u32))))))) && (((cur_bw) == ((((7 as i32)) as u32)))))) && ((!(mlo_mgr_is_link_switch_in_progress(vdev))))) {
                    check_sap_bw_downgrade = ((1 as i32)) != 0;
                } else {
                    break '__lbl_end;
                }
            }
            if (((!(!(scan_list).is_null()))) || ((!((qdf_list_size(scan_list)) != 0)))) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"Scan list is NULL or No BSSIDs present\0".as_ptr()) as *const u8));
                break '__lbl_end;
            }
            if (!(policy_mgr_is_hw_dbs_capable(psoc))) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"Driver isn't DBS capable\0".as_ptr()) as *const u8));
                break '__lbl_end;
            }
            if check_sap_bw_downgrade {
                break '__lbl_ch_width_update;
            }
            if (!(policy_mgr_is_dbs_allowed_for_concurrency(psoc, (0 as u32)))) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"DBS not allowed for concurrency combo\0".as_ptr()) as *const u8));
                break '__lbl_end;
            }
            if (((((!(policy_mgr_is_hw_dbs_2x2_capable(psoc)))) && ((!(policy_mgr_is_hw_dbs_required_for_band(psoc, (((1 as i32)) as u32))))))) && ((!((policy_mgr_get_connection_count(psoc)) != 0)))) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"1x1 DBS with no existing connection, HW mode change not required\0".as_ptr()) as *const u8));
                break '__lbl_end;
            }
        } // label: ch_width_update
        qdf_list_peek_front(scan_list, (((&raw mut (cur_node))) as *mut *mut list_head));
        '__kf_loop_1: while !(cur_node).is_null() {
            qdf_list_peek_next(scan_list, cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
            scan_node = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut scan_cache_node) };
            entry = (*(scan_node)).entry;
            ch_freq = ((*(entry)).channel).chan_freq;
            if (((((policy_mgr_is_hw_mode_change_required(psoc, ch_freq, vdev_id)) as i32)) != 0) || ((((policy_mgr_is_ch_width_downgrade_required(psoc, vdev_id, entry, scan_list)) as i32)) != 0)) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"Scan list has BSS of freq %d hw mode/SAP ch_width:%d update required\0".as_ptr()) as *const u8), ch_freq, cur_bw);
                break '__kf_loop_1;
            }
            ch_freq = (0 as u32);
            cur_node = next_node;
            next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
        }
    } // label: end
    if !(vdev).is_null() {
        wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
    }
    return ch_freq;
    0 as u32
}

// source line 1336
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_change_hw_mode_sta_connect(mut psoc: *mut wlan_objmgr_psoc, mut scan_list: *mut qdf_list_s, mut vdev_id: u8, mut connect_id: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut ch_freq: u32 = policy_mgr_check_for_hw_mode_change(psoc, scan_list, vdev_id);
    if (!((ch_freq) != 0)) {
        return (((6 as i32)) as u32);
    }
    status = policy_mgr_current_connections_update(psoc, ((vdev_id) as u32), ch_freq, (((14 as i32)) as u32), connect_id);
    if ((status) == ((((16 as i32)) as u32))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Hw mode change failed\0".as_ptr()) as *const u8), ((b"policy_mgr_change_hw_mode_sta_connect\0".as_ptr()) as *const u8));
    } else {
        if ((status) == ((((11 as i32)) as u32))) {
            status = (((6 as i32)) as u32);
        }
    }
    return status;
}

// source line 1365
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_current_connections_update(mut psoc: *mut wlan_objmgr_psoc, mut session_id: u32, mut ch_freq: u32, mut reason: u32, mut request_id: u32) -> u32 {
    let mut next_action: u32 = (0 as u32);
    let mut status: u32 = 0 as u32;
    if (!(policy_mgr_is_hw_dbs_capable(psoc))) {
        __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"driver isn't dbs capable, no further action needed\0".as_ptr()) as *const u8));
        return (((11 as i32)) as u32);
    }
    status = policy_mgr_get_next_action(psoc, session_id, ch_freq, reason, (((&raw mut (next_action))) as *mut u32));
    if (((0 as u32)) != (status)) {
        return status;
    }
    if (((0 as u32)) != (next_action)) {
        status = policy_mgr_next_actions(psoc, session_id, next_action, reason, request_id);
    } else {
        status = (((11 as i32)) as u32);
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"next_action %d reason=%d session_id=%d request_id %x\0".as_ptr()) as *const u8), next_action, reason, session_id, request_id);
    return status;
}

// source line 1409
unsafe extern "C" fn policy_mgr_dbs1_dbs2_need_action(mut psoc: *mut wlan_objmgr_psoc, mut action: u32, mut hw_mode: *mut policy_mgr_hw_mode_params) -> bool {
    if (((((policy_mgr_is_2x2_5G_1x1_2G_dbs_capable(psoc)) as i32)) != 0) || ((((policy_mgr_is_2x2_2G_1x1_5G_dbs_capable(psoc)) as i32)) != 0)) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"curr dbs action %d new action %d\0".as_ptr()) as *const u8), (*(hw_mode)).action_type, action);
        if (((((*(hw_mode)).action_type) == ((((10 as i32)) as u32)))) && (((((action) == ((((10 as i32)) as u32)))) || (((action) == ((((11 as i32)) as u32))))))) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"driver is already in DBS_5G_2x2_24G_1x1 (%d), no further action %d needed\0".as_ptr()) as *const u8), (*(hw_mode)).action_type, action);
            return ((0 as i32)) != 0;
        } else {
            if (((((*(hw_mode)).action_type) == ((((12 as i32)) as u32)))) && (((((action) == ((((12 as i32)) as u32)))) || (((action) == ((((13 as i32)) as u32))))))) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"driver is already in DBS_24G_2x2_5G_1x1 (%d), no further action %d needed\0".as_ptr()) as *const u8), (*(hw_mode)).action_type, action);
                return ((0 as i32)) != 0;
            }
        }
    }
    return ((1 as i32)) != 0;
}

// source line 1436
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_validate_dbs_switch(mut psoc: *mut wlan_objmgr_psoc, mut action: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut hw_mode: policy_mgr_hw_mode_params = core::mem::zeroed::<policy_mgr_hw_mode_params>();
    status = policy_mgr_get_current_hw_mode(psoc, (((&raw mut (hw_mode))) as *mut policy_mgr_hw_mode_params));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: policy_mgr_get_current_hw_mode failed\0".as_ptr()) as *const u8), ((b"policy_mgr_validate_dbs_switch\0".as_ptr()) as *const u8));
        return status;
    }
    if ((((action) == ((((6 as i32)) as u32)))) || (((action) == ((((7 as i32)) as u32))))) {
        if (!(policy_mgr_is_hw_sbs_capable(psoc))) {
            qdf_trace_msg((((79 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: firmware is not sbs capable\0".as_ptr()) as *const u8), ((b"policy_mgr_validate_dbs_switch\0".as_ptr()) as *const u8));
            return (((11 as i32)) as u32);
        }
        if ((hw_mode).sbs_cap) != 0 {
            qdf_trace_msg((((79 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: current mode is already SBS\0".as_ptr()) as *const u8), ((b"policy_mgr_validate_dbs_switch\0".as_ptr()) as *const u8));
            return (((6 as i32)) as u32);
        }
        return (0 as u32);
    }
    if (!(((hw_mode).dbs_cap) != 0)) {
        if ((((action) == ((((4 as i32)) as u32)))) || (((action) == ((((5 as i32)) as u32))))) {
            qdf_trace_msg((((79 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: current mode is already single MAC\0".as_ptr()) as *const u8), ((b"policy_mgr_validate_dbs_switch\0".as_ptr()) as *const u8));
            return (((6 as i32)) as u32);
        } else {
            return (0 as u32);
        }
    }
    if (((((policy_mgr_is_2x2_5G_1x1_2G_dbs_capable(psoc)) as i32)) != 0) || ((((policy_mgr_is_2x2_2G_1x1_5G_dbs_capable(psoc)) as i32)) != 0)) {
        if (!(policy_mgr_dbs1_dbs2_need_action(psoc, action, (((&raw mut (hw_mode))) as *mut policy_mgr_hw_mode_params)))) {
            return (((6 as i32)) as u32);
        }
    } else {
        if ((((((action) == ((((2 as i32)) as u32)))) || (((action) == ((((1 as i32)) as u32)))))) || (((action) == ((((3 as i32)) as u32))))) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"driver is already in %s mode, no further action needed\0".as_ptr()) as *const u8), (if ((((hw_mode).dbs_cap) as i32)) != 0 { ((b"dbs\0".as_ptr()) as *mut u8) } else { ((b"non dbs\0".as_ptr()) as *mut u8) }));
            return (((6 as i32)) as u32);
        }
    }
    return (0 as u32);
}

// source line 1503
unsafe extern "C" fn policy_mgr_validate_unsupported_action(mut psoc: *mut wlan_objmgr_psoc, mut action: u32) -> u32 {
    if ((((action) == ((((6 as i32)) as u32)))) || (((action) == ((((7 as i32)) as u32))))) {
        if (!(policy_mgr_is_hw_sbs_capable(psoc))) {
            qdf_trace_msg((((79 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: firmware is not sbs capable\0".as_ptr()) as *const u8), ((b"policy_mgr_validate_unsupported_action\0".as_ptr()) as *const u8));
            return (((11 as i32)) as u32);
        }
    }
    return (0 as u32);
}

// source line 1518
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_next_actions(mut psoc: *mut wlan_objmgr_psoc, mut session_id: u32, mut action: u32, mut reason: u32, mut request_id: u32) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    let mut nss_dbs: dbs_nss = { let mut __init: dbs_nss = core::mem::zeroed();
__init.mac0_ss = (0 as u32);
__init };
    let mut bw_dbs: dbs_bw = { let mut __init: dbs_bw = core::mem::zeroed();
__init.mac0_bw = (0 as u32);
__init };
    let mut hw_mode: policy_mgr_hw_mode_params = core::mem::zeroed::<policy_mgr_hw_mode_params>();
    let mut next_action: u32 = 0 as u32;
    let mut is_sbs_supported: bool = false;
    let mut sbs_capab: u32 = 0 as u32;
    if ((((policy_mgr_is_hw_dbs_capable(psoc)) as i32)) == ((0 as i32))) {
        __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"driver isn't dbs capable, no further action needed\0".as_ptr()) as *const u8));
        return (((11 as i32)) as u32);
    }
    status = policy_mgr_validate_unsupported_action(psoc, action);
    if (!((((0 as u32)) == (status)))) {
        return status;
    }
    status = policy_mgr_get_current_hw_mode(psoc, (((&raw mut (hw_mode))) as *mut policy_mgr_hw_mode_params));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: policy_mgr_get_current_hw_mode failed\0".as_ptr()) as *const u8), ((b"policy_mgr_next_actions\0".as_ptr()) as *const u8));
        return status;
    }
    match ((action) as i128) {
        2 => '__kf_sw_1: {
            status = policy_mgr_complete_action(psoc, (0 as u8), (((1 as i32)) as u8), reason, session_id, request_id);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            policy_mgr_get_hw_dbs_nss(psoc, (((&raw mut (nss_dbs))) as *mut dbs_nss));
            policy_mgr_get_hw_dbs_max_bw(psoc, (((&raw mut (bw_dbs))) as *mut dbs_bw));
            is_sbs_supported = policy_mgr_is_hw_sbs_capable(psoc);
            sbs_capab = (((if (((is_sbs_supported) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u32);
            status = policy_mgr_pdev_set_hw_mode(psoc, session_id, (nss_dbs).mac0_ss, (bw_dbs).mac0_bw, (nss_dbs).mac1_ss, (bw_dbs).mac1_bw, (0 as u32), (((1 as i32)) as u32), (0 as u32), sbs_capab, reason, (0 as u8), (((1 as i32)) as u32), request_id);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            status = policy_mgr_pdev_set_hw_mode(psoc, session_id, (((2 as i32)) as u32), (((5 as i32)) as u32), (0 as u32), (0 as u32), (0 as u32), (0 as u32), (0 as u32), (0 as u32), reason, (((9 as i32)) as u8), (((5 as i32)) as u32), request_id);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            status = policy_mgr_pdev_set_hw_mode(psoc, session_id, (((2 as i32)) as u32), (((5 as i32)) as u32), (0 as u32), (0 as u32), (0 as u32), (0 as u32), (0 as u32), (0 as u32), reason, (0 as u8), (((4 as i32)) as u32), request_id);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            status = policy_mgr_pdev_set_hw_mode(psoc, session_id, (((2 as i32)) as u32), (((5 as i32)) as u32), (((2 as i32)) as u32), (((5 as i32)) as u32), (0 as u32), (((1 as i32)) as u32), (0 as u32), (0 as u32), reason, (((9 as i32)) as u8), (((3 as i32)) as u32), request_id);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            status = policy_mgr_complete_action(psoc, (0 as u8), (((6 as i32)) as u8), reason, session_id, request_id);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            status = policy_mgr_pdev_set_hw_mode(psoc, session_id, (((1 as i32)) as u32), (((5 as i32)) as u32), (((1 as i32)) as u32), (((5 as i32)) as u32), (0 as u32), (((1 as i32)) as u32), (0 as u32), (((1 as i32)) as u32), reason, (0 as u8), (((6 as i32)) as u32), request_id);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            status = policy_mgr_nss_update(psoc, (0 as u8), (0 as u8), (((2 as i32)) as u32), reason, session_id, request_id);
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            status = policy_mgr_nss_update(psoc, (((1 as i32)) as u8), (0 as u8), (((2 as i32)) as u32), reason, session_id, request_id);
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            if policy_mgr_dbs1_dbs2_need_action(psoc, action, (((&raw mut (hw_mode))) as *mut policy_mgr_hw_mode_params)) {
                status = policy_mgr_complete_action(psoc, (0 as u8), (((10 as i32)) as u8), reason, session_id, request_id);
            } else {
                status = (((6 as i32)) as u32);
            }
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            if policy_mgr_dbs1_dbs2_need_action(psoc, action, (((&raw mut (hw_mode))) as *mut policy_mgr_hw_mode_params)) {
                status = policy_mgr_complete_action(psoc, (0 as u8), (((12 as i32)) as u8), reason, session_id, request_id);
            } else {
                status = (((6 as i32)) as u32);
            }
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            if policy_mgr_dbs1_dbs2_need_action(psoc, action, (((&raw mut (hw_mode))) as *mut policy_mgr_hw_mode_params)) {
                if ((hw_mode).dbs_cap) != 0 {
                    next_action = (((14 as i32)) as u32);
                } else {
                    next_action = (0 as u32);
                }
                status = policy_mgr_pdev_set_hw_mode(psoc, session_id, (((2 as i32)) as u32), (((5 as i32)) as u32), (((1 as i32)) as u32), (((4 as i32)) as u32), (((2 as i32)) as u32), (((1 as i32)) as u32), (0 as u32), (0 as u32), reason, ((next_action) as u8), (((10 as i32)) as u32), request_id);
            } else {
                status = (((6 as i32)) as u32);
            }
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            if policy_mgr_dbs1_dbs2_need_action(psoc, action, (((&raw mut (hw_mode))) as *mut policy_mgr_hw_mode_params)) {
                if ((hw_mode).dbs_cap) != 0 {
                    next_action = (((15 as i32)) as u32);
                } else {
                    next_action = (0 as u32);
                }
                status = policy_mgr_pdev_set_hw_mode(psoc, session_id, (((2 as i32)) as u32), (((4 as i32)) as u32), (((1 as i32)) as u32), (((4 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32), (0 as u32), (0 as u32), reason, ((next_action) as u8), (((12 as i32)) as u32), request_id);
            } else {
                status = (((6 as i32)) as u32);
            }
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            status = policy_mgr_nss_update(psoc, (((1 as i32)) as u8), (0 as u8), (((1 as i32)) as u32), reason, session_id, request_id);
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            status = policy_mgr_nss_update(psoc, (((1 as i32)) as u8), (0 as u8), (0 as u32), reason, session_id, request_id);
            break '__kf_sw_1;
        },
        16 | 17 => '__kf_sw_1: {
            policy_mgr_sap_ch_width_update(psoc, action, reason, ((session_id) as u8), request_id);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unexpected action value %d\0".as_ptr()) as *const u8), ((b"policy_mgr_next_actions\0".as_ptr()) as *const u8), action);
            status = (((16 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    return status;
}

// source line 1749
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_handle_conc_multiport(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut ch_freq: u32, mut reason: u32, mut request_id: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut num_cxn_del: u8 = (0 as u8);
    let mut info: policy_mgr_conc_connection_info = { let mut __init: policy_mgr_conc_connection_info = core::mem::zeroed();
__init.mode = (0 as u32);
__init };
    policy_mgr_store_and_del_conn_info_by_vdev_id(psoc, ((vdev_id) as u32), (((&raw mut (info))) as *mut policy_mgr_conc_connection_info), (((&raw mut (num_cxn_del))) as *mut u8));
    if (!(policy_mgr_check_for_session_conc(psoc, vdev_id, ch_freq))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Conc not allowed for the vdev %d\0".as_ptr()) as *const u8), ((b"policy_mgr_handle_conc_multiport\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((16 as i32)) as u32);
    }
    status = policy_mgr_reset_connection_update(psoc);
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: clearing event failed\0".as_ptr()) as *const u8), ((b"policy_mgr_handle_conc_multiport\0".as_ptr()) as *const u8));
    }
    status = policy_mgr_current_connections_update(psoc, ((vdev_id) as u32), ch_freq, reason, request_id);
    if (((((16 as i32)) as u32)) == (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: connections update failed\0".as_ptr()) as *const u8), ((b"policy_mgr_handle_conc_multiport\0".as_ptr()) as *const u8));
    }
    if ((((num_cxn_del) as i32)) > ((0 as i32))) {
        policy_mgr_restore_deleted_conn_info(psoc, (((&raw mut (info))) as *mut policy_mgr_conc_connection_info), num_cxn_del);
    }
    return status;
}

// source line 1784
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_con_mode_by_vdev_id(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut mode: u32 = (((8 as i32)) as u32);
    let mut op_mode: u32 = 0 as u32;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_con_mode_by_vdev_id\0".as_ptr()) as *const u8));
        return mode;
    }
    op_mode = wlan_get_opmode_from_vdev_id((*(pm_ctx)).pdev, vdev_id);
    return policy_mgr_qdf_opmode_to_pm_con_mode(psoc, op_mode, vdev_id);
}

// source line 1803
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_user_config_sap_freq(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut freq: u32 = 0 as u32;
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((24 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_get_user_config_sap_freq\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    freq = wlan_get_sap_user_config_freq(vdev);
    wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
    return freq;
}

// source line 1829
unsafe extern "C" fn policy_mgr_is_sap_go_existed(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut ap_present: u32 = 0 as u32;
    let mut go_present: u32 = 0 as u32;
    ap_present = policy_mgr_get_sap_mode_count(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
    if (ap_present) != 0 {
        return ((1 as i32)) != 0;
    }
    go_present = policy_mgr_mode_specific_connection_count(psoc, (((3 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
    if (go_present) != 0 {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1846
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_safe_channel(mut psoc: *mut wlan_objmgr_psoc, mut ch_freq: u32) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut is_safe: bool = ((1 as i32)) != 0;
    let mut j: u8 = 0 as u8;
    let mut restriction_mask: u64 = 0 as u64;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid context\0".as_ptr()) as *const u8), ((b"policy_mgr_is_safe_channel\0".as_ptr()) as *const u8));
        return is_safe;
    }
    if (((((*(pm_ctx)).unsafe_channel_count) as i32)) == ((0 as i32))) {
        return is_safe;
    }
    restriction_mask = ((policy_mgr_get_freq_restriction_mask(pm_ctx)) as u64);
    {
        j = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((j) as i32)) < ((((*(pm_ctx)).unsafe_channel_count) as i32)))) { break '__kf_loop_1; }
            if ((((ch_freq) == ((*((((&raw mut (*(pm_ctx)).unsafe_channel_list)) as *mut u32)).wrapping_offset((j) as isize))))) && ((((((__qdf_test_bit((((1 as i32)) as u32), (((&raw mut (restriction_mask))) as *mut u64))) as i32)) != 0) || ((!(wlan_mlme_get_coex_unsafe_chan_nb_user_prefer_for_sap(psoc))))))) {
                is_safe = ((0 as i32)) != 0;
                qdf_trace_msg((((79 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Freq %d is not safe, restriction mask %lu\0".as_ptr()) as *const u8), ((b"policy_mgr_is_safe_channel\0".as_ptr()) as *const u8), ch_freq, restriction_mask);
                break '__kf_loop_1;
            }
        }
    }
    return is_safe;
}

// source line 1879
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_restrict_sap_on_unsafe_chan(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut restriction_mask: u64 = 0 as u64;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid context\0".as_ptr()) as *const u8), ((b"policy_mgr_restrict_sap_on_unsafe_chan\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    restriction_mask = ((policy_mgr_get_freq_restriction_mask(pm_ctx)) as u64);
    return __qdf_test_bit((((1 as i32)) as u32), (((&raw mut (restriction_mask))) as *mut u64));
}

// source line 1923
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_sap_freq_allowed(mut psoc: *mut wlan_objmgr_psoc, mut opmode: u32, mut sap_freq: u32) -> bool {
    let mut nan_2g_freq: u32 = 0 as u32;
    let mut nan_5g_freq: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: context is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_is_sap_freq_allowed\0".as_ptr()) as *const u8));
        return ((4 as i32)) != 0;
    }
    if ((((((opmode) == ((((3 as i32)) as u32)))) && ((((wlan_mlme_get_coex_unsafe_chan_nb_user_prefer_for_p2p_go(psoc)) as i32)) != 0))) || ((((policy_mgr_is_safe_channel(psoc, sap_freq)) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    }
    if (((((policy_mgr_sta_sap_scc_on_lte_coex_chan(psoc)) as i32)) != 0) && ((((policy_mgr_is_sta_sap_scc(psoc, sap_freq, ((0 as i32)) != 0)) as i32)) != 0)) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"unsafe freq %d for sap is allowed\0".as_ptr()) as *const u8), sap_freq);
        return ((1 as i32)) != 0;
    }
    nan_2g_freq = policy_mgr_mode_specific_get_channel(psoc, (((5 as i32)) as u32));
    nan_5g_freq = wlan_nan_get_5ghz_social_ch_freq((*(pm_ctx)).pdev);
    if (((((((((wlan_reg_is_same_band_freqs(nan_2g_freq, sap_freq)) as i32)) != 0) || ((((wlan_reg_is_same_band_freqs(nan_5g_freq, sap_freq)) as i32)) != 0))) && ((((policy_mgr_is_force_scc(psoc)) as i32)) != 0))) && ((((policy_mgr_get_nan_sap_scc_on_lte_coex_chnl(psoc)) as i32)) != 0)) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"NAN+SAP SCC on unsafe freq %d is allowed\0".as_ptr()) as *const u8), sap_freq);
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1971
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_sap_restart_required_after_sta_disconnect(mut psoc: *mut wlan_objmgr_psoc, mut sap_vdev_id: u32, mut intf_ch_freq: *mut u32, mut is_acs_mode: bool) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut curr_sap_freq: u32 = (0 as u32);
    let mut new_sap_freq: u32 = (0 as u32);
    let mut sta_sap_scc_on_dfs_chan: bool = policy_mgr_is_sta_sap_scc_allowed_on_dfs_chan(psoc);
    let mut sta_sap_scc_on_lte_coex_chan: bool = policy_mgr_sta_sap_scc_on_lte_coex_chan(psoc);
    let mut sta_sap_scc_on_dfs_chnl_config_value: u8 = (0 as u8);
    let mut cc_count: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut go_index_start: u32 = 0 as u32;
    let mut pcl_len: u32 = (0 as u32);
    let mut op_ch_freq_list: [u32; 8] = core::mem::zeroed::<[u32; 8]>();
    let mut vdev_id: [u8; 8] = core::mem::zeroed::<[u8; 8]>();
    let mut mode: u32 = 0 as u32;
    let mut pcl_channels: [u32; 103] = core::mem::zeroed::<[u32; 103]>();
    let mut pcl_weight: [u8; 103] = core::mem::zeroed::<[u8; 103]>();
    let mut info: policy_mgr_conc_connection_info = { let mut __init: policy_mgr_conc_connection_info = core::mem::zeroed();
__init.mode = (0 as u32);
__init };
    let mut num_cxn_del: u8 = (0 as u8);
    let mut status: u32 = 0 as u32;
    let mut sta_gc_present: u32 = (0 as u32);
    let mut user_config_freq: u32 = (0 as u32);
    let mut user_band: u32 = 0 as u32;
    let mut op_band: u32 = 0 as u32;
    let mut ll_sap_freq: u32 = 0 as u32;
    if !(intf_ch_freq).is_null() {
        (*(intf_ch_freq)) = (0 as u32);
    }
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pm context\0".as_ptr()) as *const u8), ((b"policy_mgr_is_sap_restart_required_after_sta_disconnect\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    ll_sap_freq = policy_mgr_get_ll_lt_sap_freq(psoc);
    policy_mgr_get_sta_sap_scc_on_dfs_chnl(psoc, (((&raw mut (sta_sap_scc_on_dfs_chnl_config_value))) as *mut u8));
    if (!(policy_mgr_is_hw_dbs_capable(psoc))) {
        if ((policy_mgr_get_connection_count(psoc)) > ((((1 as i32)) as u32))) {
            return ((0 as i32)) != 0;
        }
    }
    cc_count = policy_mgr_get_mode_specific_conn_info(psoc, (((((((&raw mut (op_ch_freq_list))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (((((((&raw mut (vdev_id))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((1 as i32)) as u32));
    go_index_start = cc_count;
    if ((cc_count) < ((((4 as i32)) as u32))) {
        { let __old = cc_count; let __nv = __old.wrapping_add(policy_mgr_get_mode_specific_conn_info(psoc, (((((((&raw mut (op_ch_freq_list))) as *mut u32)).wrapping_offset((cc_count) as isize))) as *mut u32), (((((((&raw mut (vdev_id))) as *mut u8)).wrapping_offset((cc_count) as isize))) as *mut u8), (((3 as i32)) as u32))); cc_count = __nv; __nv };
    }
    sta_gc_present = ((policy_mgr_mode_specific_connection_count(psoc, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))).wrapping_add(policy_mgr_mode_specific_connection_count(psoc, (((2 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (cc_count))) { break '__kf_loop_1; }
            if ((((sap_vdev_id) != ((((255 as i32)) as u32)))) && (((sap_vdev_id) != ((((*((((&raw mut (vdev_id))) as *mut u8)).wrapping_offset((i) as isize))) as u32))))) {
                continue '__kf_loop_1;
            }
            sap_vdev_id = (((*((((&raw mut (vdev_id))) as *mut u8)).wrapping_offset((i) as isize))) as u32);
            user_config_freq = policy_mgr_get_user_config_sap_freq(psoc, ((sap_vdev_id) as u8));
            if policy_mgr_is_any_mode_active_on_band_along_with_session(psoc, (*((((&raw mut (vdev_id))) as *mut u8)).wrapping_offset((i) as isize)), (((if (((wlan_reg_is_24ghz_ch_freq((*((((&raw mut (op_ch_freq_list))) as *mut u32)).wrapping_offset((i) as isize)))) as i32)) != 0 { (0 as i32) } else { (1 as i32) })) as u32)) {
                continue '__kf_loop_1;
            }
            if (((((((((sta_sap_scc_on_dfs_chan) as i32)) != 0) && (((((sta_sap_scc_on_dfs_chnl_config_value) as i32)) != ((2 as i32)))))) && ((((wlan_reg_is_dfs_for_freq((*(pm_ctx)).pdev, (*((((&raw mut (op_ch_freq_list))) as *mut u32)).wrapping_offset((i) as isize)))) as i32)) != 0))) && ((((*(pm_ctx)).last_disconn_sta_freq) == ((*((((&raw mut (op_ch_freq_list))) as *mut u32)).wrapping_offset((i) as isize)))))) {
                curr_sap_freq = (*((((&raw mut (op_ch_freq_list))) as *mut u32)).wrapping_offset((i) as isize));
                __qdf_trace_noop((((79 as i32)) as u32), ((b"sta_sap_scc_on_dfs_chan %u, sta_sap_scc_on_dfs_chnl_config_value %u, dfs sap_ch_freq %u\0".as_ptr()) as *const u8), ((sta_sap_scc_on_dfs_chan) as i32), ((sta_sap_scc_on_dfs_chnl_config_value) as i32), curr_sap_freq);
                break '__kf_loop_1;
            }
            if (((((((((((is_acs_mode) as i32)) != 0) || ((((policy_mgr_restrict_sap_on_unsafe_chan(psoc)) as i32)) != 0))) && ((((sta_sap_scc_on_lte_coex_chan) as i32)) != 0))) && ((!(policy_mgr_is_safe_channel(psoc, (*((((&raw mut (op_ch_freq_list))) as *mut u32)).wrapping_offset((i) as isize)))))))) && ((((*(pm_ctx)).last_disconn_sta_freq) == ((*((((&raw mut (op_ch_freq_list))) as *mut u32)).wrapping_offset((i) as isize)))))) {
                curr_sap_freq = (*((((&raw mut (op_ch_freq_list))) as *mut u32)).wrapping_offset((i) as isize));
                __qdf_trace_noop((((79 as i32)) as u32), ((b"sta_sap_scc_on_lte_coex_chan %u unsafe sap_ch_freq %u\0".as_ptr()) as *const u8), ((sta_sap_scc_on_lte_coex_chan) as i32), curr_sap_freq);
                break '__kf_loop_1;
            }
            if (((((*(pm_ctx)).last_disconn_sta_freq) == ((*((((&raw mut (op_ch_freq_list))) as *mut u32)).wrapping_offset((i) as isize))))) && ((!(policy_mgr_is_sap_go_interface_allowed_on_indoor((*(pm_ctx)).pdev, ((sap_vdev_id) as u8), (*((((&raw mut (op_ch_freq_list))) as *mut u32)).wrapping_offset((i) as isize))))))) {
                curr_sap_freq = (*((((&raw mut (op_ch_freq_list))) as *mut u32)).wrapping_offset((i) as isize));
                __qdf_trace_noop((((79 as i32)) as u32), ((b"indoor sap_ch_freq %u\0".as_ptr()) as *const u8), curr_sap_freq);
                break '__kf_loop_1;
            }
            op_band = wlan_reg_freq_to_band((*((((&raw mut (op_ch_freq_list))) as *mut u32)).wrapping_offset((i) as isize)));
            user_band = wlan_reg_freq_to_band(user_config_freq);
            if (((((((!((ll_sap_freq) != 0))) && ((!((sta_gc_present) != 0))))) && ((user_config_freq) != 0))) && (((op_band) < (user_band)))) {
                curr_sap_freq = (*((((&raw mut (op_ch_freq_list))) as *mut u32)).wrapping_offset((i) as isize));
                __qdf_trace_noop((((79 as i32)) as u32), ((b"Move sap to user configured freq: %d\0".as_ptr()) as *const u8), user_config_freq);
                break '__kf_loop_1;
            }
        }
    }
    if (!((curr_sap_freq) != 0)) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"SAP restart is not required\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    mode = (((if ((i) >= (go_index_start)) { (3 as i32) } else { (1 as i32) })) as u32);
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    policy_mgr_store_and_del_conn_info_by_vdev_id(psoc, sap_vdev_id, (((&raw mut (info))) as *mut policy_mgr_conc_connection_info), (((&raw mut (num_cxn_del))) as *mut u8));
    (*((((&raw mut (pcl_channels))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = user_config_freq;
    (*((((&raw mut (pcl_weight))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
    status = policy_mgr_get_pcl(psoc, mode, (((((((&raw mut (pcl_channels))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32), (((&raw mut (pcl_len))) as *mut u32), (((((((&raw mut (pcl_weight))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as *mut u8), (((102 as u64)) as u32), ((sap_vdev_id) as u8));
    if ((status) == ((0 as u32))) {
        { let __old = pcl_len; let __nv = (__old).wrapping_add(1); pcl_len = __nv; __old };
    } else {
        pcl_len = (((1 as i32)) as u32);
    }
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (pcl_len))) { break '__kf_loop_2; }
            if (((*((((&raw mut (pcl_channels))) as *mut u32)).wrapping_offset((i) as isize))) == (curr_sap_freq)) {
                continue '__kf_loop_2;
            }
            if (((((ll_sap_freq) != 0) && (((wlan_get_opmode_from_vdev_id((*(pm_ctx)).pdev, ((sap_vdev_id) as u8))) == ((((1 as i32)) as u32)))))) && ((((policy_mgr_are_2_freq_on_same_mac(psoc, (*((((&raw mut (pcl_channels))) as *mut u32)).wrapping_offset((i) as isize)), ll_sap_freq)) as i32)) != 0)) {
                continue '__kf_loop_2;
            }
            if (((!(policy_mgr_is_safe_channel(psoc, (*((((&raw mut (pcl_channels))) as *mut u32)).wrapping_offset((i) as isize)))))) || ((((wlan_reg_is_dfs_for_freq((*(pm_ctx)).pdev, (*((((&raw mut (pcl_channels))) as *mut u32)).wrapping_offset((i) as isize)))) as i32)) != 0)) {
                continue '__kf_loop_2;
            }
            if (((!((sta_gc_present) != 0))) && ((!(policy_mgr_is_sap_go_interface_allowed_on_indoor((*(pm_ctx)).pdev, ((sap_vdev_id) as u8), (*((((&raw mut (pcl_channels))) as *mut u32)).wrapping_offset((i) as isize))))))) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"Do not allow SAP on indoor frequency, STA is absent\0".as_ptr()) as *const u8));
                continue '__kf_loop_2;
            }
            new_sap_freq = (*((((&raw mut (pcl_channels))) as *mut u32)).wrapping_offset((i) as isize));
            break '__kf_loop_2;
        }
    }
    if ((((num_cxn_del) as i32)) > ((0 as i32))) {
        policy_mgr_restore_deleted_conn_info(psoc, (((&raw mut (info))) as *mut policy_mgr_conc_connection_info), num_cxn_del);
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    if ((((new_sap_freq) == ((0 as u32)))) || (((curr_sap_freq) == (new_sap_freq)))) {
        return ((0 as i32)) != 0;
    }
    if (!(!(intf_ch_freq).is_null())) {
        return ((1 as i32)) != 0;
    }
    (*(intf_ch_freq)) = new_sap_freq;
    __qdf_trace_noop((((79 as i32)) as u32), ((b"Standalone SAP(vdev_id %d) will be moved to channel %u\0".as_ptr()) as *const u8), sap_vdev_id, (*(intf_ch_freq)));
    return ((1 as i32)) != 0;
}

// source line 2189
unsafe extern "C" fn policy_mgr_is_nan_sap_unsafe_ch_scc_allowed(mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut ch_freq: u32) -> bool {
    if (((((policy_mgr_is_safe_channel((*(pm_ctx)).psoc, ch_freq)) as i32)) != 0) || ((((((*(pm_ctx)).cfg).nan_sap_scc_on_lte_coex_chnl) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2205
unsafe extern "C" fn policy_mgr_nan_disable_work(mut data: *mut core::ffi::c_void) {
    let mut psoc: *mut wlan_objmgr_psoc = ((data) as *mut wlan_objmgr_psoc);
    ucfg_nan_disable_concurrency(psoc);
}

// source line 2212
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_nan_sap_scc_on_unsafe_ch_chk(mut psoc: *mut wlan_objmgr_psoc, mut sap_freq: u32) -> bool {
    let mut nan_2g_freq: u32 = 0 as u32;
    let mut nan_5g_freq: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_nan_sap_scc_on_unsafe_ch_chk\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    nan_2g_freq = policy_mgr_mode_specific_get_channel(psoc, (((5 as i32)) as u32));
    if ((nan_2g_freq) == ((0 as u32))) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"No NAN+SAP SCC\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    nan_5g_freq = wlan_nan_get_5ghz_social_ch_freq((*(pm_ctx)).pdev);
    __qdf_trace_noop((((79 as i32)) as u32), ((b"Freq SAP: %d NAN: %d %d\0".as_ptr()) as *const u8), sap_freq, nan_2g_freq, nan_5g_freq);
    if wlan_reg_is_same_band_freqs(nan_2g_freq, sap_freq) {
        if (((((policy_mgr_is_force_scc((*(pm_ctx)).psoc)) as i32)) != 0) && ((((policy_mgr_is_nan_sap_unsafe_ch_scc_allowed(pm_ctx, nan_2g_freq)) as i32)) != 0)) {
            return ((1 as i32)) != 0;
        }
    } else {
        if wlan_reg_is_same_band_freqs(nan_5g_freq, sap_freq) {
            if (((((policy_mgr_is_force_scc((*(pm_ctx)).psoc)) as i32)) != 0) && ((((policy_mgr_is_nan_sap_unsafe_ch_scc_allowed(pm_ctx, nan_5g_freq)) as i32)) != 0)) {
                return ((1 as i32)) != 0;
            }
        } else {
            return ((0 as i32)) != 0;
        }
    }
    qdf_trace_msg((((79 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: NAN+SAP unsafe ch SCC not allowed. Disabling NAN\0".as_ptr()) as *const u8), ((b"policy_mgr_nan_sap_scc_on_unsafe_ch_chk\0".as_ptr()) as *const u8));
    qdf_create_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(pm_ctx)).nan_sap_conc_work)) as *mut __qdf_work_t), Some(policy_mgr_nan_disable_work), ((psoc) as *mut core::ffi::c_void));
    qdf_sched_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(pm_ctx)).nan_sap_conc_work)) as *mut __qdf_work_t));
    return ((0 as i32)) != 0;
}

// source line 2261
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_nan_sap_pre_enable_conc_check(mut psoc: *mut wlan_objmgr_psoc, mut mode: u32, mut ch_freq: u32) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut sap_freq: u32 = 0 as u32;
    let mut nan_2g_freq: u32 = 0 as u32;
    let mut nan_5g_freq: u32 = 0 as u32;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_nan_sap_pre_enable_conc_check\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (((!(policy_mgr_is_sap_mode(mode)))) || (((mode) == ((((5 as i32)) as u32))))) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"Not NAN or SAP mode\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    if (!((ch_freq) != 0)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid channel\0".as_ptr()) as *const u8), ((b"policy_mgr_nan_sap_pre_enable_conc_check\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (!(wlan_nan_get_sap_conc_support((*(pm_ctx)).psoc))) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"NAN+SAP not supported in fw\0".as_ptr()) as *const u8));
        if ((mode) == ((((5 as i32)) as u32))) {
            return ((0 as i32)) != 0;
        }
        ucfg_nan_disable_concurrency((*(pm_ctx)).psoc);
        return ((1 as i32)) != 0;
    }
    if ((mode) == ((((5 as i32)) as u32))) {
        sap_freq = policy_mgr_mode_specific_get_channel((*(pm_ctx)).psoc, (((1 as i32)) as u32));
        __qdf_trace_noop((((79 as i32)) as u32), ((b"FREQ SAP: %d NAN: %d\0".as_ptr()) as *const u8), sap_freq, ch_freq);
        if (!((sap_freq) != 0)) {
            sap_freq = policy_mgr_mode_specific_get_channel((*(pm_ctx)).psoc, (((6 as i32)) as u32));
            __qdf_trace_noop((((79 as i32)) as u32), ((b"FREQ LL_LT_SAP: %d NAN: %d\0".as_ptr()) as *const u8), sap_freq, ch_freq);
        }
        if (((((ucfg_is_nan_dbs_supported((*(pm_ctx)).psoc)) as i32)) != 0) && ((!(wlan_reg_is_same_band_freqs(sap_freq, ch_freq))))) {
            return ((1 as i32)) != 0;
        }
        if ((sap_freq) == (ch_freq)) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"NAN+SAP SCC\0".as_ptr()) as *const u8));
            return ((1 as i32)) != 0;
        }
        if (!(policy_mgr_is_force_scc((*(pm_ctx)).psoc))) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"SAP force SCC disabled\0".as_ptr()) as *const u8));
            return ((0 as i32)) != 0;
        }
        if (!(policy_mgr_is_nan_sap_unsafe_ch_scc_allowed(pm_ctx, ch_freq))) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"NAN+SAP unsafe ch SCC disabled\0".as_ptr()) as *const u8));
            return ((0 as i32)) != 0;
        }
        if (((((*(pm_ctx)).hdd_cbacks).hdd_is_cac_in_progress).is_some()) && ((((((((*(pm_ctx)).hdd_cbacks).hdd_is_cac_in_progress).unwrap_unchecked())()) as i32)) != 0)) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"DFS CAC in progress, reject NAN enable\0".as_ptr()) as *const u8));
            return ((0 as i32)) != 0;
        }
    } else {
        if policy_mgr_is_sap_mode(mode) {
            nan_2g_freq = policy_mgr_mode_specific_get_channel((*(pm_ctx)).psoc, (((5 as i32)) as u32));
            nan_5g_freq = wlan_nan_get_5ghz_social_ch_freq((*(pm_ctx)).pdev);
            __qdf_trace_noop((((79 as i32)) as u32), ((b"SAP CH: %d NAN Ch: %d %d\0".as_ptr()) as *const u8), ch_freq, nan_2g_freq, nan_5g_freq);
            if (((((((ucfg_is_nan_conc_control_supported((*(pm_ctx)).psoc)) as i32)) != 0) && ((!(ucfg_is_nan_dbs_supported((*(pm_ctx)).psoc)))))) && ((!(wlan_reg_is_same_band_freqs(nan_2g_freq, ch_freq))))) {
                if (!(policy_mgr_is_force_scc((*(pm_ctx)).psoc))) {
                    __qdf_trace_noop((((79 as i32)) as u32), ((b"NAN and SAP are in different bands but SAP force SCC disabled\0".as_ptr()) as *const u8));
                    ucfg_nan_disable_concurrency((*(pm_ctx)).psoc);
                    return ((1 as i32)) != 0;
                }
            } else {
                if (((((wlan_reg_is_same_band_freqs(nan_2g_freq, ch_freq)) as i32)) != 0) || ((((wlan_reg_is_same_band_freqs(nan_5g_freq, ch_freq)) as i32)) != 0)) {
                    if ((((ch_freq) == (nan_2g_freq))) || (((ch_freq) == (nan_5g_freq)))) {
                        __qdf_trace_noop((((79 as i32)) as u32), ((b"NAN+SAP SCC\0".as_ptr()) as *const u8));
                        return ((1 as i32)) != 0;
                    }
                    if (!(policy_mgr_is_force_scc((*(pm_ctx)).psoc))) {
                        __qdf_trace_noop((((79 as i32)) as u32), ((b"SAP force SCC disabled\0".as_ptr()) as *const u8));
                        ucfg_nan_disable_concurrency((*(pm_ctx)).psoc);
                        return ((1 as i32)) != 0;
                    }
                    if (((((((wlan_reg_is_5ghz_ch_freq(ch_freq)) as i32)) != 0) && ((!(policy_mgr_is_nan_sap_unsafe_ch_scc_allowed(pm_ctx, nan_5g_freq)))))) || ((((((wlan_reg_is_24ghz_ch_freq(ch_freq)) as i32)) != 0) && ((!(policy_mgr_is_nan_sap_unsafe_ch_scc_allowed(pm_ctx, nan_2g_freq))))))) {
                        __qdf_trace_noop((((79 as i32)) as u32), ((b"NAN+SAP unsafe ch SCC disabled\0".as_ptr()) as *const u8));
                        ucfg_nan_disable_concurrency((*(pm_ctx)).psoc);
                        return ((1 as i32)) != 0;
                    }
                }
            }
        }
    }
    return ((1 as i32)) != 0;
}

// source line 2370
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_nan_sap_post_enable_conc_check(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut sap_info: *mut policy_mgr_conc_connection_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_conc_connection_info);
    let mut i: u8 = 0 as u8;
    let mut sta_cnt: u8 = 0 as u8;
    let mut nan_freq_2g: u32 = 0 as u32;
    let mut nan_freq_5g: u32 = 0 as u32;
    let mut freq_2g: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut list_sta: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut vdev_id: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut num_ml_sta: u8 = 0 as u8;
    let mut num_non_ml_sta: u8 = 0 as u8;
    let mut ml_sta_idx: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut non_ml_sta_idx: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut freq_list: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut vdev_id_list: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    '__lbl_end: {
        sap_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_conc_connection_info);
        sta_cnt = (0 as u8);
        status = (0 as u32);
        list_sta = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
        vdev_id = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        num_ml_sta = (0 as u8);
        num_non_ml_sta = (0 as u8);
        ml_sta_idx = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        non_ml_sta_idx = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        freq_list = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
        vdev_id_list = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        pm_ctx = policy_mgr_get_context(psoc);
        if (!(!(pm_ctx).is_null())) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pm context\0".as_ptr()) as *const u8), ((b"policy_mgr_nan_sap_post_enable_conc_check\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
                if (((((policy_mgr_is_sap_mode(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).mode)) as i32)) != 0) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).in_use) as i32)) != 0)) {
                    sap_info = (((((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))) as *mut policy_mgr_conc_connection_info);
                    break '__kf_loop_1;
                }
            }
        }
        qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
        sta_cnt = ((policy_mgr_get_mode_specific_conn_info(psoc, (((((((&raw mut (list_sta))) as *mut u32)).wrapping_offset((sta_cnt) as isize))) as *mut u32), (((((((&raw mut (vdev_id))) as *mut u8)).wrapping_offset((sta_cnt) as isize))) as *mut u8), (0 as u32))) as u8);
        policy_mgr_get_ml_and_non_ml_sta_count(psoc, (((&raw mut (num_ml_sta))) as *mut u8), (((&raw mut (ml_sta_idx))) as *mut u8), (((&raw mut (num_non_ml_sta))) as *mut u8), (((&raw mut (non_ml_sta_idx))) as *mut u8), (((&raw mut (freq_list))) as *mut u32), (((&raw mut (vdev_id_list))) as *mut u8));
        if (!(!(sap_info).is_null())) {
            break '__lbl_end;
        }
        if (((*(sap_info)).freq) == ((0 as u32))) {
            break '__lbl_end;
        }
        nan_freq_2g = policy_mgr_mode_specific_get_channel(psoc, (((5 as i32)) as u32));
        nan_freq_5g = wlan_nan_get_5ghz_social_ch_freq((*(pm_ctx)).pdev);
        if (((((*(sap_info)).freq) == (nan_freq_2g))) && ((!((sta_cnt) != 0)))) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"NAN and SAP already in SCC\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        if ((nan_freq_2g) == ((0 as u32))) {
            break '__lbl_end;
        }
        if (((((*(pm_ctx)).hdd_cbacks).hdd_is_chan_switch_in_progress).is_some()) && ((((((((*(pm_ctx)).hdd_cbacks).hdd_is_chan_switch_in_progress).unwrap_unchecked())()) as i32)) != 0)) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"channel switch is already in progress\0".as_ptr()) as *const u8));
            return status;
        }
        if (((*(pm_ctx)).hdd_cbacks).wlan_hdd_set_sap_csa_reason).is_some() {
            ((((*(pm_ctx)).hdd_cbacks).wlan_hdd_set_sap_csa_reason).unwrap_unchecked())(psoc, (((*(sap_info)).vdev_id) as u8), (((8 as i32)) as u8));
        }
        if (((((!(ucfg_is_nan_dbs_supported((*(pm_ctx)).psoc)))) || ((((wlan_reg_is_24ghz_ch_freq((*(sap_info)).freq)) as i32)) != 0))) && ((!(wlan_nan_is_sta_sap_nan_allowed(psoc))))) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"Force SCC for NAN+SAP Ch freq: %d\0".as_ptr()) as *const u8), nan_freq_2g);
            status = policy_mgr_change_sap_channel_with_csa(psoc, (((*(sap_info)).vdev_id) as u8), nan_freq_2g, policy_mgr_get_ch_width((*(sap_info)).bw), ((1 as i32)) != 0);
            if ((status) == ((0 as u32))) {
                status = (((24 as i32)) as u32);
            }
        } else {
            if (((((nan_freq_5g) != 0) && ((((wlan_reg_is_5ghz_ch_freq((*(sap_info)).freq)) as i32)) != 0))) && ((!(wlan_nan_is_sta_sap_nan_allowed(psoc))))) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"Force SCC for NAN+SAP Ch freq: %d\0".as_ptr()) as *const u8), nan_freq_5g);
                status = policy_mgr_change_sap_channel_with_csa(psoc, (((*(sap_info)).vdev_id) as u8), nan_freq_5g, policy_mgr_get_ch_width((*(sap_info)).bw), ((1 as i32)) != 0);
                if ((status) == ((0 as u32))) {
                    status = (((24 as i32)) as u32);
                }
            } else {
                if wlan_nan_is_sta_sap_nan_allowed(psoc) {
                    freq_2g = nan_freq_2g;
                    if (((((sta_cnt) as i32)) != 0) && (((((num_ml_sta) as i32)) < ((2 as i32))))) {
                        {
                            i = (0 as u8);
                            let mut __kf_first_2: bool = true;
                            '__kf_loop_2: loop {
                                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((((i) as i32)) < (((sta_cnt) as i32)))) { break '__kf_loop_2; }
                                if wlan_reg_is_24ghz_ch_freq((*((((&raw mut (list_sta))) as *mut u32)).wrapping_offset((i) as isize))) {
                                    freq_2g = (*((((&raw mut (list_sta))) as *mut u32)).wrapping_offset((i) as isize));
                                }
                            }
                        }
                    }
                    if (((*(sap_info)).freq) != (freq_2g)) {
                        status = policy_mgr_change_sap_channel_with_csa(psoc, (((*(sap_info)).vdev_id) as u8), freq_2g, (((1 as i32)) as u32), ((1 as i32)) != 0);
                        __qdf_trace_noop((((79 as i32)) as u32), ((b"Force SCC for SAP Ch freq: %d\0".as_ptr()) as *const u8), freq_2g);
                        if ((status) == ((0 as u32))) {
                            status = (((24 as i32)) as u32);
                        }
                    }
                }
            }
        }
    } // label: end
    (*((*(pm_ctx)).sta_ap_intf_check_work_info)).nan_force_scc_in_progress = (0 as u8);
    return status;
    0 as u32
}

// source line 2496
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_nan_sap_post_disable_conc_check(mut psoc: *mut wlan_objmgr_psoc) {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut sap_info: *mut policy_mgr_conc_connection_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_conc_connection_info);
    let mut sap_freq: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut user_config_freq: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    let mut intf_ch_freq: u32 = 0 as u32;
    let mut mcc_to_scc_switch: u8 = 0 as u8;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_vdev_release: {
        sap_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_conc_connection_info);
        sap_freq = (0 as u32);
        {
        }
        intf_ch_freq = (0 as u32);
        pm_ctx = policy_mgr_get_context(psoc);
        if (!(!(pm_ctx).is_null())) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pm context\0".as_ptr()) as *const u8), ((b"policy_mgr_nan_sap_post_disable_conc_check\0".as_ptr()) as *const u8));
            return;
        }
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
                if ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).mode) == ((((1 as i32)) as u32)))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).in_use) as i32)) != 0)) {
                    sap_info = (((((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))) as *mut policy_mgr_conc_connection_info);
                    sap_freq = (*(sap_info)).freq;
                    break '__kf_loop_1;
                }
            }
        }
        if ((sap_freq) == ((0 as u32))) {
            return;
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (((*(sap_info)).vdev_id) as u8), (((24 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get vdev for vdev_id[%u]\0".as_ptr()) as *const u8), ((b"policy_mgr_nan_sap_post_disable_conc_check\0".as_ptr()) as *const u8), (*(sap_info)).vdev_id);
            return;
        }
        vdev_id = wlan_vdev_get_id(vdev);
        user_config_freq = policy_mgr_get_user_config_sap_freq(psoc, vdev_id);
        __qdf_trace_noop((((79 as i32)) as u32), ((b"user_config_freq %d sap_freq %d\0".as_ptr()) as *const u8), user_config_freq, sap_freq);
        if ((((user_config_freq) == (sap_freq))) && ((((policy_mgr_is_safe_channel(psoc, sap_freq)) as i32)) != 0)) {
            break '__lbl_vdev_release;
        }
        policy_mgr_get_mcc_scc_switch((*(pm_ctx)).psoc, (((&raw mut (mcc_to_scc_switch))) as *mut u8));
        policy_mgr_check_scc_channel((*(pm_ctx)).psoc, (((&raw mut (intf_ch_freq))) as *mut u32), user_config_freq, vdev_id, mcc_to_scc_switch);
        if (((intf_ch_freq) != 0) && (((intf_ch_freq) != (user_config_freq)))) {
            user_config_freq = intf_ch_freq;
        }
        __qdf_trace_noop((((79 as i32)) as u32), ((b"user_config_freq %d intf_ch_freq: %d\0".as_ptr()) as *const u8), user_config_freq, intf_ch_freq);
        if (!(policy_mgr_is_safe_channel((*(pm_ctx)).psoc, user_config_freq))) {
            break '__lbl_vdev_release;
        }
        sap_freq = user_config_freq;
        if (((((*(pm_ctx)).hdd_cbacks).hdd_is_chan_switch_in_progress).is_some()) && ((((((((*(pm_ctx)).hdd_cbacks).hdd_is_chan_switch_in_progress).unwrap_unchecked())()) as i32)) != 0)) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"wait as channel switch is already in progress\0".as_ptr()) as *const u8));
            status = qdf_wait_single_event((((&raw mut (*(pm_ctx)).channel_switch_complete_evt)) as *mut qdf_evt), (((2000 as i32)) as u32));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wait for event failed, still continue with channel switch\0".as_ptr()) as *const u8), ((b"policy_mgr_nan_sap_post_disable_conc_check\0".as_ptr()) as *const u8));
            }
        }
        if (((*(pm_ctx)).hdd_cbacks).wlan_hdd_set_sap_csa_reason).is_some() {
            ((((*(pm_ctx)).hdd_cbacks).wlan_hdd_set_sap_csa_reason).unwrap_unchecked())(psoc, vdev_id, (((8 as i32)) as u8));
        }
        policy_mgr_change_sap_channel_with_csa(psoc, vdev_id, sap_freq, (((9 as i32)) as u32), ((1 as i32)) != 0);
    } // label: vdev_release
    wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
}

// source line 2586
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_sta_post_disconnect_conc_check(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut sap_info: *mut policy_mgr_conc_connection_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_conc_connection_info);
    let mut status: u32 = 0 as u32;
    let mut i: u8 = 0 as u8;
    let mut nan_freq_2g: u32 = 0 as u32;
    '__lbl_end: {
        sap_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_conc_connection_info);
        status = (0 as u32);
        pm_ctx = policy_mgr_get_context(psoc);
        if (!(!(pm_ctx).is_null())) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pm context\0".as_ptr()) as *const u8), ((b"policy_mgr_sta_post_disconnect_conc_check\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
                if (((((policy_mgr_is_sap_mode(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).mode)) as i32)) != 0) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).in_use) as i32)) != 0)) {
                    sap_info = (((((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))) as *mut policy_mgr_conc_connection_info);
                    break '__kf_loop_1;
                }
            }
        }
        qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
        if (!(!(sap_info).is_null())) {
            break '__lbl_end;
        }
        if (((*(sap_info)).freq) == ((0 as u32))) {
            break '__lbl_end;
        }
        nan_freq_2g = policy_mgr_mode_specific_get_channel(psoc, (((5 as i32)) as u32));
        if (((*(sap_info)).freq) == (nan_freq_2g)) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"NAN and SAP already in SCC\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        if ((nan_freq_2g) == ((0 as u32))) {
            break '__lbl_end;
        }
        if (((((*(pm_ctx)).hdd_cbacks).hdd_is_chan_switch_in_progress).is_some()) && ((((((((*(pm_ctx)).hdd_cbacks).hdd_is_chan_switch_in_progress).unwrap_unchecked())()) as i32)) != 0)) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"channel switch is already in progress\0".as_ptr()) as *const u8));
            return status;
        }
        if (((((*(pm_ctx)).hdd_cbacks).wlan_hdd_set_sap_csa_reason).is_some()) && ((((wlan_nan_is_sta_sap_nan_allowed(psoc)) as i32)) != 0)) {
            ((((*(pm_ctx)).hdd_cbacks).wlan_hdd_set_sap_csa_reason).unwrap_unchecked())(psoc, (((*(sap_info)).vdev_id) as u8), (((8 as i32)) as u8));
            status = policy_mgr_change_sap_channel_with_csa(psoc, (((*(sap_info)).vdev_id) as u8), nan_freq_2g, (((1 as i32)) as u32), ((1 as i32)) != 0);
            __qdf_trace_noop((((79 as i32)) as u32), ((b"Force SCC for SAP Ch freq: %d\0".as_ptr()) as *const u8), nan_freq_2g);
            if ((status) == ((0 as u32))) {
                status = (((24 as i32)) as u32);
            }
        }
    } // label: end
    (*((*(pm_ctx)).sta_ap_intf_check_work_info)).nan_force_scc_in_progress = (0 as u8);
    return status;
    0 as u32
}

// source line 2654
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_check_sap_restart(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) {
    let mut status: u32 = 0 as u32;
    let mut ch_freq: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    '__lbl_end: {
        pm_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid psoc\0".as_ptr()) as *const u8), ((b"policy_mgr_check_sap_restart\0".as_ptr()) as *const u8));
            return;
        }
        pm_ctx = policy_mgr_get_context(psoc);
        if (!(!(pm_ctx).is_null())) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid context\0".as_ptr()) as *const u8), ((b"policy_mgr_check_sap_restart\0".as_ptr()) as *const u8));
            return;
        }
        if (((((*(pm_ctx)).hdd_cbacks).hdd_is_chan_switch_in_progress).is_some()) && ((((((((*(pm_ctx)).hdd_cbacks).hdd_is_chan_switch_in_progress).unwrap_unchecked())()) as i32)) != 0)) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"channel switch is already in progress\0".as_ptr()) as *const u8));
            return;
        }
        if (((((*(pm_ctx)).hdd_cbacks).hdd_is_cac_in_progress).is_some()) && ((((((((*(pm_ctx)).hdd_cbacks).hdd_is_cac_in_progress).unwrap_unchecked())()) as i32)) != 0)) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"DFS CAC in progress, do not restart SAP\0".as_ptr()) as *const u8));
            return;
        }
        if (!((((*(pm_ctx)).hdd_cbacks).wlan_hdd_get_channel_for_sap_restart).is_some())) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SAP restart get channel callback in NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_check_sap_restart\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        status = ((((*(pm_ctx)).hdd_cbacks).wlan_hdd_get_channel_for_sap_restart).unwrap_unchecked())(psoc, vdev_id, (((&raw mut (ch_freq))) as *mut u32));
        if ((status) == ((0 as u32))) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"SAP vdev id %d switch to new ch freq: %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), ch_freq);
        }
    } // label: end
    (*(pm_ctx)).last_disconn_sta_freq = (0 as u32);
}

// source line 2714
unsafe extern "C" fn policy_mgr_handle_sap_plus_go_force_scc(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut existing_vdev_id: u8 = 0 as u8;
    let mut existing_vdev_mode: u32 = 0 as u32;
    let mut vdev_con_mode: u32 = 0 as u32;
    let mut existing_ch_freq: u32 = 0 as u32;
    let mut chan_freq: u32 = 0 as u32;
    let mut intf_ch_freq: u32 = 0 as u32;
    let mut existing_ch_width: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut work_info: *mut sta_ap_intf_check_work_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sta_ap_intf_check_work_ctx);
    let mut ch_params: ch_params = core::mem::zeroed::<ch_params>();
    let mut opmode: u32 = 0 as u32;
    '__lbl_force_scc_done: {
        status = (((4 as i32)) as u32);
        existing_vdev_id = (((255 as i32)) as u8);
        existing_vdev_mode = (((8 as i32)) as u32);
        ch_params = { let mut __init: ch_params = core::mem::zeroed();
__init.ch_width = (0 as u32);
__init };
        pm_ctx = policy_mgr_get_context(psoc);
        if (!(!(pm_ctx).is_null())) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_handle_sap_plus_go_force_scc\0".as_ptr()) as *const u8));
            return status;
        }
        work_info = (*(pm_ctx)).sta_ap_intf_check_work_info;
        if (!(!(work_info).is_null())) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid work info\0".as_ptr()) as *const u8), ((b"policy_mgr_handle_sap_plus_go_force_scc\0".as_ptr()) as *const u8));
            return status;
        }
        if ((((*(work_info)).sap_plus_go_force_scc).reason) == ((0 as u32))) {
            return status;
        }
        vdev_id = ((*(work_info)).sap_plus_go_force_scc).initiator_vdev_id;
        chan_freq = wlan_get_operation_chan_freq_vdev_id((*(pm_ctx)).pdev, vdev_id);
        opmode = wlan_get_opmode_from_vdev_id((*(pm_ctx)).pdev, vdev_id);
        vdev_con_mode = policy_mgr_qdf_opmode_to_pm_con_mode(psoc, opmode, vdev_id);
        existing_vdev_id = policy_mgr_fetch_existing_con_info(psoc, vdev_id, chan_freq, (((&raw mut (existing_vdev_mode))) as *mut u32), (((&raw mut (existing_ch_freq))) as *mut u32), (((&raw mut (existing_ch_width))) as *mut u32));
        __qdf_trace_noop((((79 as i32)) as u32), ((b"initiator vdev %d mode %d freq %d, existing vdev %d mode %d freq %d reason %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), vdev_con_mode, chan_freq, ((existing_vdev_id) as i32), existing_vdev_mode, existing_ch_freq, ((*(work_info)).sap_plus_go_force_scc).reason);
        if ((((existing_vdev_id) as i32)) == ((255 as i32))) {
            break '__lbl_force_scc_done;
        }
        if (!(((((((((vdev_con_mode) == ((((3 as i32)) as u32)))) && (((existing_vdev_mode) == ((((1 as i32)) as u32)))))) || (((((vdev_con_mode) == ((((1 as i32)) as u32)))) && (((existing_vdev_mode) == ((((3 as i32)) as u32)))))))) || (((((vdev_con_mode) == ((((1 as i32)) as u32)))) && (((existing_vdev_mode) == ((((1 as i32)) as u32))))))))) {
            break '__lbl_force_scc_done;
        }
        if (!((((*(pm_ctx)).hdd_cbacks).wlan_check_cc_intf_cb).is_some())) {
            break '__lbl_force_scc_done;
        }
        intf_ch_freq = (0 as u32);
        status = ((((*(pm_ctx)).hdd_cbacks).wlan_check_cc_intf_cb).unwrap_unchecked())(psoc, existing_vdev_id, (((&raw mut (intf_ch_freq))) as *mut u32));
        __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev %d freq %d intf %d status %d\0".as_ptr()) as *const u8), ((existing_vdev_id) as i32), existing_ch_freq, intf_ch_freq, status);
        if (((0 as u32)) != (status)) {
            break '__lbl_force_scc_done;
        }
        if (((!((intf_ch_freq) != 0))) || (((intf_ch_freq) == (existing_ch_freq)))) {
            break '__lbl_force_scc_done;
        }
        (ch_params).ch_width = existing_ch_width;
        if (((*(pm_ctx)).hdd_cbacks).wlan_get_ap_prefer_conc_ch_params).is_some() {
            status = ((((*(pm_ctx)).hdd_cbacks).wlan_get_ap_prefer_conc_ch_params).unwrap_unchecked())(psoc, existing_vdev_id, intf_ch_freq, (((&raw mut (ch_params))) as *mut ch_params));
            if (((0 as u32)) != (status)) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"no candidate valid bw for vdev %d intf %d\0".as_ptr()) as *const u8), ((existing_vdev_id) as i32), intf_ch_freq);
            }
        }
        status = policy_mgr_valid_sap_conc_channel_check(psoc, (((&raw mut (intf_ch_freq))) as *mut u32), existing_ch_freq, existing_vdev_id, (((&raw mut (ch_params))) as *mut ch_params));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: warning no candidate freq for vdev %d freq %d intf %d\0".as_ptr()) as *const u8), ((b"policy_mgr_handle_sap_plus_go_force_scc\0".as_ptr()) as *const u8), ((existing_vdev_id) as i32), existing_ch_freq, intf_ch_freq);
            break '__lbl_force_scc_done;
        }
        if (((*(pm_ctx)).hdd_cbacks).wlan_hdd_set_sap_csa_reason).is_some() {
            ((((*(pm_ctx)).hdd_cbacks).wlan_hdd_set_sap_csa_reason).unwrap_unchecked())(psoc, existing_vdev_id, ((((*(work_info)).sap_plus_go_force_scc).reason) as u8));
        }
        status = policy_mgr_change_sap_channel_with_csa(psoc, existing_vdev_id, intf_ch_freq, (ch_params).ch_width, ((1 as i32)) != 0);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: warning sap/go vdev %d freq %d intf %d csa failed\0".as_ptr()) as *const u8), ((b"policy_mgr_handle_sap_plus_go_force_scc\0".as_ptr()) as *const u8), ((existing_vdev_id) as i32), existing_ch_freq, intf_ch_freq);
        }
    } // label: force_scc_done
    ((*(work_info)).sap_plus_go_force_scc).reason = (0 as u32);
    ((*(work_info)).sap_plus_go_force_scc).initiator_vdev_id = (((255 as i32)) as u8);
    ((*(work_info)).sap_plus_go_force_scc).responder_vdev_id = (((255 as i32)) as u8);
    return status;
    0 as u32
}

// source line 2830
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_check_sap_go_force_scc(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut reason_code: u32) -> u32 {
    let mut existing_vdev_id: u8 = (((255 as i32)) as u8);
    let mut existing_vdev_mode: u32 = (((8 as i32)) as u32);
    let mut vdev_con_mode: u32 = 0 as u32;
    let mut con_freq: u32 = 0 as u32;
    let mut chan_freq: u32 = 0 as u32;
    let mut ch_width: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut work_info: *mut sta_ap_intf_check_work_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sta_ap_intf_check_work_ctx);
    let mut opmode: u32 = 0 as u32;
    if ((((reason_code) != ((((13 as i32)) as u32)))) && (((reason_code) != ((((2 as i32)) as u32))))) {
        return (0 as u32);
    }
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_check_sap_go_force_scc\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((((((*(pm_ctx)).cfg).mcc_to_scc_switch) as i32)) == ((4 as i32))) {
        return (0 as u32);
    }
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"policy_mgr_check_sap_go_force_scc\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    vdev_id = wlan_vdev_get_id(vdev);
    opmode = wlan_vdev_mlme_get_opmode(vdev);
    work_info = (*(pm_ctx)).sta_ap_intf_check_work_info;
    if (!(!(work_info).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid work info\0".as_ptr()) as *const u8), ((b"policy_mgr_check_sap_go_force_scc\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    chan_freq = wlan_get_operation_chan_freq(vdev);
    vdev_con_mode = policy_mgr_qdf_opmode_to_pm_con_mode(psoc, opmode, vdev_id);
    existing_vdev_id = policy_mgr_fetch_existing_con_info(psoc, vdev_id, chan_freq, (((&raw mut (existing_vdev_mode))) as *mut u32), (((&raw mut (con_freq))) as *mut u32), (((&raw mut (ch_width))) as *mut u32));
    if ((((existing_vdev_id) as i32)) == ((255 as i32))) {
        return (0 as u32);
    }
    if (!(((((((((vdev_con_mode) == ((((3 as i32)) as u32)))) && (((existing_vdev_mode) == ((((1 as i32)) as u32)))))) || (((((vdev_con_mode) == ((((1 as i32)) as u32)))) && (((existing_vdev_mode) == ((((3 as i32)) as u32)))))))) || (((((vdev_con_mode) == ((((1 as i32)) as u32)))) && (((existing_vdev_mode) == ((((1 as i32)) as u32))))))))) {
        return (0 as u32);
    }
    ((*(work_info)).sap_plus_go_force_scc).reason = reason_code;
    ((*(work_info)).sap_plus_go_force_scc).initiator_vdev_id = vdev_id;
    ((*(work_info)).sap_plus_go_force_scc).responder_vdev_id = existing_vdev_id;
    __qdf_trace_noop((((79 as i32)) as u32), ((b"initiator vdev %d freq %d, existing vdev %d freq %d reason %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), chan_freq, ((existing_vdev_id) as i32), con_freq, reason_code);
    if (!(__qdf_delayed_work_start((((&raw mut (*(pm_ctx)).sta_ap_intf_check_work)) as *mut qdf_delayed_work), (((1000 as i32)) as u32)))) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"change interface request already queued\0".as_ptr()) as *const u8));
    }
    return (((24 as i32)) as u32);
}

// source line 2916
unsafe extern "C" fn policy_mgr_is_any_conn_in_transition(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut i: u32 = 0 as u32;
    let mut conn_info: *mut policy_mgr_conc_connection_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_conc_connection_info);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut non_connected: bool = ((0 as i32)) != 0;
    let mut in_link_switch: bool = ((0 as i32)) != 0;
    let mut vdev_id: u8 = 0 as u8;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pm context\0".as_ptr()) as *const u8), ((b"policy_mgr_is_any_conn_in_transition\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            conn_info = (((((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))) as *mut policy_mgr_conc_connection_info);
            if (!(((((((*(conn_info)).in_use) as i32)) != 0) && ((((((*(conn_info)).mode) == ((0 as u32)))) || ((((*(conn_info)).mode) == ((((2 as i32)) as u32))))))))) {
                continue '__kf_loop_1;
            }
            vdev_id = (((*(conn_info)).vdev_id) as u8);
            vdev = wlan_objmgr_get_vdev_by_id_from_pdev((*(pm_ctx)).pdev, vdev_id, (((24 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d: not found\0".as_ptr()) as *const u8), ((b"policy_mgr_is_any_conn_in_transition\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                continue '__kf_loop_1;
            }
            non_connected = (!(wlan_cm_is_vdev_connected(vdev)));
            if (((((mlo_is_mld_sta(vdev)) as i32)) != 0) && ((((mlo_mgr_is_link_switch_in_progress(vdev)) as i32)) != 0)) {
                in_link_switch = ((1 as i32)) != 0;
            }
            wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
            if non_connected {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev %d: is in transition state\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                break '__kf_loop_1;
            }
            if in_link_switch {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev %d: sta mld is in link switch state\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                break '__kf_loop_1;
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return (((((non_connected) as i32)) != 0) || ((((in_link_switch) as i32)) != 0));
}

// source line 2972
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_ap_csa_request(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut curr_ch_freq: u32, mut csa_reason: u32, mut target_chan_freq: u32, mut target_bw: u32, mut forced: bool, mut always_wait_set_link: bool) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut defer_request: *mut defer_csa_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut defer_csa_request);
    let mut status: u32 = 0 as u32;
    let mut data: ml_nlink_change_event = core::mem::zeroed::<ml_nlink_change_event>();
    let mut work_info: *mut sta_ap_intf_check_work_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sta_ap_intf_check_work_ctx);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid context\0".as_ptr()) as *const u8), ((b"policy_mgr_ap_csa_request\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    work_info = (*(pm_ctx)).sta_ap_intf_check_work_info;
    if (!(!(work_info).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid work_info context\0".as_ptr()) as *const u8), ((b"policy_mgr_ap_csa_request\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(wlan_mlme_is_aux_emlsr_support(psoc))) {
        return (0 as u32);
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    defer_request = (((&raw mut (*(work_info)).defer_csa_request)) as *mut defer_csa_request);
    if ((*(defer_request)).target_chan_freq) != 0 {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"has pending csa vdev %d reason %d %d to %d forced %d\0".as_ptr()) as *const u8), (((*(defer_request)).vdev_id) as i32), (*(defer_request)).csa_reason, (*(defer_request)).curr_ch_freq, (*(defer_request)).target_chan_freq, (((*(defer_request)).forced) as i32));
        qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
        return (((8 as i32)) as u32);
    }
    if (((*(pm_ctx)).defer_thread) == (qdf_get_current_task())) {
        always_wait_set_link = ((1 as i32)) != 0;
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    qdf_mem_zero((((((&raw mut (data))) as *mut ml_nlink_change_event)) as *mut core::ffi::c_void), (((24u64)) as u32));
    (((data).evt).csa_start).curr_ch_freq = curr_ch_freq;
    (((data).evt).csa_start).tgt_ch_freq = target_chan_freq;
    (((data).evt).csa_start).wait_set_link = always_wait_set_link;
    status = ml_nlink_conn_change_notify(psoc, vdev_id, (((14 as i32)) as u32), (((&raw mut (data))) as *mut ml_nlink_change_event));
    if ((((status) != ((((24 as i32)) as u32)))) || ((((always_wait_set_link) as i32)) != 0)) {
        return status;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    defer_request = (((&raw mut (*(work_info)).defer_csa_request)) as *mut defer_csa_request);
    (*(defer_request)).vdev_id = vdev_id;
    (*(defer_request)).csa_reason = csa_reason;
    (*(defer_request)).curr_ch_freq = curr_ch_freq;
    (*(defer_request)).target_chan_freq = target_chan_freq;
    (*(defer_request)).target_bw = target_bw;
    (*(defer_request)).forced = forced;
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    __qdf_trace_noop((((79 as i32)) as u32), ((b"defer csa for vdev %d reason %d %d to %d forced %d\0".as_ptr()) as *const u8), (((*(defer_request)).vdev_id) as i32), (*(defer_request)).csa_reason, (*(defer_request)).curr_ch_freq, (*(defer_request)).target_chan_freq, (((*(defer_request)).forced) as i32));
    if (!(__qdf_delayed_work_start((((&raw mut (*(pm_ctx)).sta_ap_intf_check_work)) as *mut qdf_delayed_work), (0 as u32)))) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"sta_ap check_work already queued\0".as_ptr()) as *const u8));
    }
    return (((24 as i32)) as u32);
}

// source line 3058
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_ap_csa_end(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut failed: bool, mut update_target: bool) {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut status: u32 = (0 as u32);
    let mut data: ml_nlink_change_event = core::mem::zeroed::<ml_nlink_change_event>();
    let mut work_info: *mut sta_ap_intf_check_work_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sta_ap_intf_check_work_ctx);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid context\0".as_ptr()) as *const u8), ((b"policy_mgr_ap_csa_end\0".as_ptr()) as *const u8));
        return;
    }
    work_info = (*(pm_ctx)).sta_ap_intf_check_work_info;
    if (!(!(work_info).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid work_info context\0".as_ptr()) as *const u8), ((b"policy_mgr_ap_csa_end\0".as_ptr()) as *const u8));
        return;
    }
    if (!(wlan_mlme_is_aux_emlsr_support(psoc))) {
        return;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    qdf_mem_zero((((((&raw mut (*(work_info)).defer_csa_request)) as *mut defer_csa_request)) as *mut core::ffi::c_void), (((24u64)) as u32));
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    qdf_mem_zero((((((&raw mut (data))) as *mut ml_nlink_change_event)) as *mut core::ffi::c_void), (((24u64)) as u32));
    (((data).evt).csa_end).csa_failed = failed;
    (((data).evt).csa_end).update_target = update_target;
    status = ml_nlink_conn_change_notify(psoc, vdev_id, (((15 as i32)) as u32), (((&raw mut (data))) as *mut ml_nlink_change_event));
}

// source line 3095
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_flush_deferred_csa(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut work_info: *mut sta_ap_intf_check_work_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sta_ap_intf_check_work_ctx);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid context\0".as_ptr()) as *const u8), ((b"policy_mgr_flush_deferred_csa\0".as_ptr()) as *const u8));
        return;
    }
    work_info = (*(pm_ctx)).sta_ap_intf_check_work_info;
    if (!(!(work_info).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid work_info context\0".as_ptr()) as *const u8), ((b"policy_mgr_flush_deferred_csa\0".as_ptr()) as *const u8));
        return;
    }
    if (!(wlan_mlme_is_aux_emlsr_support(psoc))) {
        return;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    if (((((*(work_info)).defer_csa_request).target_chan_freq) != 0) && (((((((vdev_id) as i32)) == ((255 as i32)))) || (((((vdev_id) as i32)) == (((((*(work_info)).defer_csa_request).vdev_id) as i32))))))) {
        qdf_mem_zero((((((&raw mut (*(work_info)).defer_csa_request)) as *mut defer_csa_request)) as *mut core::ffi::c_void), (((24u64)) as u32));
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
}

// source line 3123
unsafe extern "C" fn policy_mgr_proc_deferred_csa(mut psoc: *mut wlan_objmgr_psoc, mut handled: *mut bool) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut defer_request: defer_csa_request = core::mem::zeroed::<defer_csa_request>();
    let mut work_info: *mut sta_ap_intf_check_work_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sta_ap_intf_check_work_ctx);
    let mut conn_idx: u8 = 0 as u8;
    '__lbl_end: {
        pm_ctx = policy_mgr_get_context(psoc);
        if (!(!(pm_ctx).is_null())) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid context\0".as_ptr()) as *const u8), ((b"policy_mgr_proc_deferred_csa\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        work_info = (*(pm_ctx)).sta_ap_intf_check_work_info;
        if (!(!(work_info).is_null())) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid work_info context\0".as_ptr()) as *const u8), ((b"policy_mgr_proc_deferred_csa\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        if (!(wlan_mlme_is_aux_emlsr_support(psoc))) {
            return (0 as u32);
        }
        qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
        if (!((((*(work_info)).defer_csa_request).target_chan_freq) != 0)) {
            qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
            return (0 as u32);
        }
        qdf_mem_copy((((((&raw mut (defer_request))) as *mut defer_csa_request)) as *mut core::ffi::c_void), (((((&raw mut (*(work_info)).defer_csa_request)) as *mut defer_csa_request)) as *const core::ffi::c_void), (((24u64)) as u32));
        qdf_mem_zero((((((&raw mut (*(work_info)).defer_csa_request)) as *mut defer_csa_request)) as *mut core::ffi::c_void), (((24u64)) as u32));
        qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (defer_request).vdev_id, (((24 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d: not found\0".as_ptr()) as *const u8), ((b"policy_mgr_proc_deferred_csa\0".as_ptr()) as *const u8), (((defer_request).vdev_id) as i32));
            status = (((4 as i32)) as u32);
            break '__lbl_end;
        }
        conn_idx = ((policy_mgr_get_connection_for_vdev_id(psoc, (((defer_request).vdev_id) as u32))) as u8);
        if ((((conn_idx) as i32)) == ((4 as i32))) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d not in conn tbl\0".as_ptr()) as *const u8), ((b"policy_mgr_proc_deferred_csa\0".as_ptr()) as *const u8), (((defer_request).vdev_id) as i32));
            status = (((4 as i32)) as u32);
            break '__lbl_end;
        }
        __qdf_trace_noop((((79 as i32)) as u32), ((b"proc deferred csa vdev %d reason %d tgt %d bw %d forced %d\0".as_ptr()) as *const u8), (((defer_request).vdev_id) as i32), (defer_request).csa_reason, (defer_request).target_chan_freq, (defer_request).target_bw, (((defer_request).forced) as i32));
        if (((*(pm_ctx)).hdd_cbacks).wlan_hdd_set_sap_csa_reason).is_some() {
            ((((*(pm_ctx)).hdd_cbacks).wlan_hdd_set_sap_csa_reason).unwrap_unchecked())(psoc, (defer_request).vdev_id, (((defer_request).csa_reason) as u8));
        }
        status = policy_mgr_change_sap_channel_with_csa(psoc, (defer_request).vdev_id, (defer_request).target_chan_freq, (defer_request).target_bw, (defer_request).forced);
        if (((0 as u32)) == (status)) {
            (*(handled)) = ((1 as i32)) != 0;
        } else {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"status %d vdev %d\0".as_ptr()) as *const u8), status, (((defer_request).vdev_id) as i32));
            policy_mgr_ap_csa_end(psoc, (defer_request).vdev_id, ((1 as i32)) != 0, ((1 as i32)) != 0);
        }
    } // label: end
    if !(vdev).is_null() {
        wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
    }
    return status;
    0 as u32
}

// source line 3232
unsafe extern "C" fn policy_mgr_switch_sap_vdev_table_sequence(mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut vdev_id: *mut u8, mut cc_count: u32) {
    let mut i: u8 = 0 as u8;
    let mut sta_5g_freq: u32 = (0 as u32);
    let mut sap_5g_freq: u32 = (0 as u32);
    let mut sta_6g_freq: u32 = (0 as u32);
    let mut sap_6g_freq: u32 = (0 as u32);
    let mut sap_5g_vdev_id: u8 = (0 as u8);
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
            if ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).mode) == ((((1 as i32)) as u32)))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).in_use) as i32)) != 0)) {
                if wlan_reg_is_5ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).freq) {
                    sap_5g_freq = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).freq;
                    sap_5g_vdev_id = ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).vdev_id) as u8);
                } else {
                    if wlan_reg_is_6ghz_chan_freq(((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).freq) as u16)) {
                        sap_6g_freq = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).freq;
                    }
                }
            } else {
                if ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).mode) == ((0 as u32)))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).in_use) as i32)) != 0)) {
                    if wlan_reg_is_5ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).freq) {
                        sta_5g_freq = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).freq;
                    } else {
                        if wlan_reg_is_6ghz_chan_freq(((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).freq) as u16)) {
                            sta_6g_freq = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).freq;
                        }
                    }
                }
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    if (((((((((((((sta_5g_freq) != 0) && ((sap_5g_freq) != 0))) && (((sta_5g_freq) != (sap_5g_freq))))) && ((sta_6g_freq) != 0))) && ((sap_6g_freq) != 0))) && (((sta_6g_freq) != (sap_6g_freq))))) && ((!(wlan_reg_is_6ghz_psc_chan_freq(((sta_6g_freq) as u16)))))) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"5g sta:%d, sap:%d, 6g: sta:%d, sap:%d vdev_id:%d\0".as_ptr()) as *const u8), sta_5g_freq, sap_5g_freq, sta_6g_freq, sap_6g_freq, ((sap_5g_vdev_id) as i32));
        __qdf_trace_noop((((79 as i32)) as u32), ((b"before exchange vdev restart table\0".as_ptr()) as *const u8));
        {
            i = (0 as u8);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (cc_count))) { break '__kf_loop_2; }
                __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev_id:%d\0".as_ptr()) as *const u8), (((*(vdev_id).wrapping_offset((i) as isize))) as i32));
            }
        }
        {
            i = (0 as u8);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (cc_count))) { break '__kf_loop_3; }
                if (((((*(vdev_id).wrapping_offset((i) as isize))) as i32)) == (((sap_5g_vdev_id) as i32))) {
                    (*(vdev_id).wrapping_offset((i) as isize)) = (*(vdev_id).wrapping_offset(((0 as i32)) as isize));
                    (*(vdev_id).wrapping_offset(((0 as i32)) as isize)) = sap_5g_vdev_id;
                    break '__kf_loop_3;
                }
            }
        }
        __qdf_trace_noop((((79 as i32)) as u32), ((b"after exchange vdev restart table\0".as_ptr()) as *const u8));
        {
            i = (0 as u8);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (cc_count))) { break '__kf_loop_4; }
                __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev_id:%d\0".as_ptr()) as *const u8), (((*(vdev_id).wrapping_offset((i) as isize))) as i32));
            }
        }
    }
}

// source line 3286
unsafe extern "C" fn policy_mgr_get_assoc_link_vdev_id(mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut sta_vdev_id: u8) -> u8 {
    let mut sta_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut sta_assoc_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut assoc_link_vdev_id: u8 = sta_vdev_id;
    sta_vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*(pm_ctx)).psoc, sta_vdev_id, (((24 as i32)) as u32));
    if (!(!(sta_vdev).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d object is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_get_assoc_link_vdev_id\0".as_ptr()) as *const u8), ((sta_vdev_id) as i32));
        return assoc_link_vdev_id;
    }
    if wlan_vdev_mlme_is_mlo_vdev(sta_vdev) {
        sta_assoc_vdev = wlan_mlo_get_assoc_link_vdev(sta_vdev);
        if !(sta_assoc_vdev).is_null() {
            assoc_link_vdev_id = wlan_vdev_get_id(sta_assoc_vdev);
        }
    }
    wlan_objmgr_vdev_release_ref(sta_vdev, (((24 as i32)) as u32));
    return assoc_link_vdev_id;
}

// source line 3333
unsafe extern "C" fn policy_mgr_roam_invoke_on_sta_for_mcc(mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut sta_vdev_id: u8, mut sta_freq: u32, mut sap_freq: u32) {
    let mut status: u32 = 0 as u32;
    let mut bssid: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut roam_invoke_vdev_id: u8 = policy_mgr_get_assoc_link_vdev_id(pm_ctx, sta_vdev_id);
    __qdf_trace_noop((((79 as i32)) as u32), ((b"STA(%d) + SAP(%d) in MCC, try roam on sta vdev %d (RSO enabled %d)\0".as_ptr()) as *const u8), sta_freq, sap_freq, ((roam_invoke_vdev_id) as i32), ((((mlme_get_roam_state((*(pm_ctx)).psoc, roam_invoke_vdev_id)) == ((((2 as i32)) as u32)))) as i32));
    if (!(((mlme_get_roam_state((*(pm_ctx)).psoc, roam_invoke_vdev_id)) == ((((2 as i32)) as u32))))) {
        return;
    }
    qdf_set_macaddr_broadcast((((&raw mut (bssid))) as *mut qdf_mac_addr));
    status = wlan_cm_roam_invoke((*(pm_ctx)).pdev, sta_vdev_id, (((&raw mut (bssid))) as *mut qdf_mac_addr), (0 as u32), (((19 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev %d roam invoke failed\0".as_ptr()) as *const u8), ((b"policy_mgr_roam_invoke_on_sta_for_mcc\0".as_ptr()) as *const u8), ((sta_vdev_id) as i32));
    }
}

// source line 3366
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_trigger_roam_for_sta_sap_mcc_non_dbs(mut psoc: *mut wlan_objmgr_psoc) {
    let mut sta_count: u8 = 0 as u8;
    let mut sap_count: u8 = 0 as u8;
    let mut mcc_to_scc_switch: u8 = 0 as u8;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut sta_vdev_id_list: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut sta_op_ch_freq_list: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut sap_vdev_id_list: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut sap_op_ch_freq_list: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut target_ch_freq: u32 = (0 as u32);
    if policy_mgr_is_hw_dbs_capable(psoc) {
        return;
    }
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid context\0".as_ptr()) as *const u8), ((b"policy_mgr_trigger_roam_for_sta_sap_mcc_non_dbs\0".as_ptr()) as *const u8));
        return;
    }
    policy_mgr_get_mcc_scc_switch((*(pm_ctx)).psoc, (((&raw mut (mcc_to_scc_switch))) as *mut u8));
    if ((((mcc_to_scc_switch) as i32)) != ((6 as i32))) {
        return;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    sta_count = ((policy_mgr_get_mode_specific_conn_info((*(pm_ctx)).psoc, (((&raw mut (sta_op_ch_freq_list))) as *mut u32), (((&raw mut (sta_vdev_id_list))) as *mut u8), (0 as u32))) as u8);
    if ((((sta_count) as i32)) != ((1 as i32))) {
        qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
        return;
    }
    sap_count = ((policy_mgr_get_mode_specific_conn_info((*(pm_ctx)).psoc, (((&raw mut (sap_op_ch_freq_list))) as *mut u32), (((&raw mut (sap_vdev_id_list))) as *mut u8), (((1 as i32)) as u32))) as u8);
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    if ((((sap_count) as i32)) != ((1 as i32))) {
        return;
    }
    if (((((*((((&raw mut (sap_op_ch_freq_list))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) == ((*((((&raw mut (sta_op_ch_freq_list))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))))) || ((((policy_mgr_if_freq_n_inactive_links_freq_same((*(pm_ctx)).psoc, (*((((&raw mut (sap_op_ch_freq_list))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) as i32)) != 0)) {
        return;
    }
    policy_mgr_check_scc_channel(psoc, (((&raw mut (target_ch_freq))) as *mut u32), (*((((&raw mut (sap_op_ch_freq_list))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (sap_vdev_id_list))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)), mcc_to_scc_switch);
    if (((target_ch_freq) != 0) && (((target_ch_freq) != ((*((((&raw mut (sap_op_ch_freq_list))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))))) {
        return;
    }
    policy_mgr_roam_invoke_on_sta_for_mcc(pm_ctx, (*((((&raw mut (sta_vdev_id_list))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (sta_op_ch_freq_list))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (sap_op_ch_freq_list))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
}

// source line 3444
unsafe extern "C" fn __policy_mgr_check_sta_ap_concurrent_ch_intf(mut pm_ctx: *mut policy_mgr_psoc_priv_obj) {
    let mut mcc_to_scc_switch: u32 = 0 as u32;
    let mut cc_count: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut ch_freq: u32 = 0 as u32;
    let mut op_ch_freq_list: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut vdev_id: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut work_info: *mut sta_ap_intf_check_work_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sta_ap_intf_check_work_ctx);
    let mut handled: bool = false;
    '__lbl_end: {
        cc_count = (0 as u32);
        handled = ((0 as i32)) != 0;
        if (!(!(pm_ctx).is_null())) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid context\0".as_ptr()) as *const u8), ((b"__policy_mgr_check_sta_ap_concurrent_ch_intf\0".as_ptr()) as *const u8));
            return;
        }
        work_info = (*(pm_ctx)).sta_ap_intf_check_work_info;
        if (!(!(work_info).is_null())) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid work_info context\0".as_ptr()) as *const u8), ((b"__policy_mgr_check_sta_ap_concurrent_ch_intf\0".as_ptr()) as *const u8));
            return;
        }
        (*(pm_ctx)).defer_thread = qdf_get_current_task();
        if (((*(work_info)).defer_csa_request).target_chan_freq) != 0 {
            status = policy_mgr_proc_deferred_csa((*(pm_ctx)).psoc, (((&raw mut (handled))) as *mut bool));
            if ((((status) == ((0 as u32)))) && ((((handled) as i32)) != 0)) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"deferred csa is handled\0".as_ptr()) as *const u8));
                break '__lbl_end;
            } else {
                if (((0 as u32)) != (status)) {
                    __qdf_trace_noop((((79 as i32)) as u32), ((b"deferred csa failed %d\0".as_ptr()) as *const u8), status);
                    break '__lbl_end;
                }
            }
        }
        if ((*(work_info)).nan_force_scc_in_progress) != 0 {
            status = policy_mgr_nan_sap_post_enable_conc_check((*(pm_ctx)).psoc);
            if ((status) == ((((24 as i32)) as u32))) {
                break '__lbl_end;
            }
        }
        __qdf_trace_noop((((79 as i32)) as u32), ((b"p2p go vdev id: %d csa reason: %d\0".as_ptr()) as *const u8), ((((*(work_info)).go_plus_go_force_scc).vdev_id) as i32), ((*(work_info)).sap_plus_go_force_scc).reason);
        if ((((((*((*(pm_ctx)).sta_ap_intf_check_work_info)).go_plus_go_force_scc).vdev_id) as i32)) < ((255 as i32))) {
            policy_mgr_do_go_plus_go_force_scc((*(pm_ctx)).psoc, ((*(work_info)).go_plus_go_force_scc).vdev_id, ((*(work_info)).go_plus_go_force_scc).ch_freq, ((*(work_info)).go_plus_go_force_scc).ch_width);
            ((*(work_info)).go_plus_go_force_scc).vdev_id = (((255 as i32)) as u8);
            break '__lbl_end;
        }
        if ((((*((*(pm_ctx)).sta_ap_intf_check_work_info)).sap_plus_go_force_scc).reason) != ((0 as u32))) {
            status = policy_mgr_handle_sap_plus_go_force_scc((*(pm_ctx)).psoc);
            break '__lbl_end;
        }
        mcc_to_scc_switch = policy_mgr_get_mcc_to_scc_switch_mode((*(pm_ctx)).psoc);
        if (!(policy_mgr_is_sap_go_existed((*(pm_ctx)).psoc))) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"No beaconing interface present\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        cc_count = policy_mgr_get_sap_mode_info((*(pm_ctx)).psoc, (((((((&raw mut (op_ch_freq_list))) as *mut u32)).wrapping_offset((cc_count) as isize))) as *mut u32), (((((((&raw mut (vdev_id))) as *mut u8)).wrapping_offset((cc_count) as isize))) as *mut u8));
        if ((cc_count) < ((((4 as i32)) as u32))) {
            cc_count = ((cc_count).wrapping_add(policy_mgr_get_mode_specific_conn_info((*(pm_ctx)).psoc, (((((((&raw mut (op_ch_freq_list))) as *mut u32)).wrapping_offset((cc_count) as isize))) as *mut u32), (((((((&raw mut (vdev_id))) as *mut u8)).wrapping_offset((cc_count) as isize))) as *mut u8), (((3 as i32)) as u32))));
        }
        __qdf_trace_noop((((79 as i32)) as u32), ((b"No. of beaconing interface (SAP + LL LT SAP + GO):%d\0".as_ptr()) as *const u8), cc_count);
        if (!((cc_count) != 0)) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Could not retrieve SAP/GO operating channel&vdevid\0".as_ptr()) as *const u8), ((b"__policy_mgr_check_sta_ap_concurrent_ch_intf\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        if policy_mgr_is_any_conn_in_transition((*(pm_ctx)).psoc) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"defer sap conc check to a later time due to another sta/cli dicon/roam pending\0".as_ptr()) as *const u8));
            __qdf_delayed_work_start((((&raw mut (*(pm_ctx)).sta_ap_intf_check_work)) as *mut qdf_delayed_work), (((2000 as i32)) as u32));
            break '__lbl_end;
        }
        if policy_mgr_is_ap_start_in_progress((*(pm_ctx)).psoc) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"defer sap conc check to a later time due to another sap/go start pending\0".as_ptr()) as *const u8));
            __qdf_delayed_work_start((((&raw mut (*(pm_ctx)).sta_ap_intf_check_work)) as *mut qdf_delayed_work), (((2000 as i32)) as u32));
            break '__lbl_end;
        }
        if policy_mgr_is_set_link_in_progress((*(pm_ctx)).psoc) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"defer sap conc check to a later time due to ml sta set link in progress\0".as_ptr()) as *const u8));
            __qdf_delayed_work_start((((&raw mut (*(pm_ctx)).sta_ap_intf_check_work)) as *mut qdf_delayed_work), (((2000 as i32)) as u32));
            break '__lbl_end;
        }
        if (((((*(pm_ctx)).hdd_cbacks).hdd_is_chan_switch_in_progress).is_some()) && ((((((((*(pm_ctx)).hdd_cbacks).hdd_is_chan_switch_in_progress).unwrap_unchecked())()) as i32)) != 0)) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"wait as channel switch is already in progress\0".as_ptr()) as *const u8));
            status = qdf_wait_single_event((((&raw mut (*(pm_ctx)).channel_switch_complete_evt)) as *mut qdf_evt), (((2000 as i32)) as u32));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wait for event failed, still continue with channel switch\0".as_ptr()) as *const u8), ((b"__policy_mgr_check_sta_ap_concurrent_ch_intf\0".as_ptr()) as *const u8));
            }
        }
        if (!((((*(pm_ctx)).hdd_cbacks).wlan_hdd_get_channel_for_sap_restart).is_some())) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SAP restart get channel callback in NULL\0".as_ptr()) as *const u8), ((b"__policy_mgr_check_sta_ap_concurrent_ch_intf\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        policy_mgr_switch_sap_vdev_table_sequence(pm_ctx, (((((((&raw mut (vdev_id))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), cc_count);
        if ((cc_count) <= ((((4 as i32)) as u32))) {
            {
                i = (0 as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (cc_count))) { break '__kf_loop_1; }
                    status = ((((*(pm_ctx)).hdd_cbacks).wlan_hdd_get_channel_for_sap_restart).unwrap_unchecked())((*(pm_ctx)).psoc, (*((((&raw mut (vdev_id))) as *mut u8)).wrapping_offset((i) as isize)), (((&raw mut (ch_freq))) as *mut u32));
                    if (((0 as u32)) == (status)) {
                        __qdf_trace_noop((((79 as i32)) as u32), ((b"SAP vdev id %d restarts, old ch freq :%d new ch freq: %d\0".as_ptr()) as *const u8), (((*((((&raw mut (vdev_id))) as *mut u8)).wrapping_offset((i) as isize))) as i32), (*((((&raw mut (op_ch_freq_list))) as *mut u32)).wrapping_offset((i) as isize)), ch_freq);
                    }
                }
            }
        }
    } // label: end
    (*(pm_ctx)).last_disconn_sta_freq = (0 as u32);
    (*(pm_ctx)).defer_thread = (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
}

// source line 3596
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_check_sta_ap_concurrent_ch_intf(mut data: *mut core::ffi::c_void) {
    let mut op_sync: *mut qdf_op_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_op_sync);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = ((data) as *mut policy_mgr_psoc_priv_obj);
    let mut ret: i32 = 0 as i32;
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid context\0".as_ptr()) as *const u8), ((b"policy_mgr_check_sta_ap_concurrent_ch_intf\0".as_ptr()) as *const u8));
        return;
    }
    ret = __qdf_op_protect((((&raw mut (op_sync))) as *mut *mut qdf_op_sync), ((b"policy_mgr_check_sta_ap_concurrent_ch_intf\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        if ((ret) == (((11 as i32)).wrapping_neg())) {
            if (((((((qdf_is_driver_unloading()) as i32)) != 0) || ((((qdf_is_recovering()) as i32)) != 0))) || ((((qdf_is_driver_state_module_stop()) as i32)) != 0)) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"driver not ready\0".as_ptr()) as *const u8));
                return;
            }
            if (!(!((*(pm_ctx)).sta_ap_intf_check_work_info).is_null())) {
                return;
            }
            { let __lp = ((&raw mut (*(pm_ctx)).work_fail_count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            __qdf_trace_noop((((79 as i32)) as u32), ((b"qdf_op start fail, ret %d, work_fail_count %d\0".as_ptr()) as *const u8), ret, (((*(pm_ctx)).work_fail_count) as i32));
            if (((((*(pm_ctx)).work_fail_count) as i32)) > ((1 as i32))) {
                (*(pm_ctx)).work_fail_count = (0 as u8);
                return;
            }
            __qdf_delayed_work_start((((&raw mut (*(pm_ctx)).sta_ap_intf_check_work)) as *mut qdf_delayed_work), (((2000 as i32)) as u32));
        }
        return;
    }
    (*(pm_ctx)).work_fail_count = (0 as u8);
    __policy_mgr_check_sta_ap_concurrent_ch_intf(((data) as *mut policy_mgr_psoc_priv_obj));
    __qdf_op_unprotect(op_sync, ((b"policy_mgr_check_sta_ap_concurrent_ch_intf\0".as_ptr()) as *const u8));
}

// source line 3638
unsafe extern "C" fn policy_mgr_valid_sta_channel_check(mut psoc: *mut wlan_objmgr_psoc, mut sta_ch_freq: u32) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut sta_sap_scc_on_dfs_chan: bool = false;
    let mut sta_sap_scc_on_indoor_channel: bool = false;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid context\0".as_ptr()) as *const u8), ((b"policy_mgr_valid_sta_channel_check\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    sta_sap_scc_on_dfs_chan = policy_mgr_is_sta_sap_scc_allowed_on_dfs_chan(psoc);
    if (((((wlan_reg_is_dfs_for_freq((*(pm_ctx)).pdev, sta_ch_freq)) as i32)) != 0) && ((((sta_sap_scc_on_dfs_chan) as i32)) != 0)) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"STA, SAP SCC is allowed on DFS chan %u\0".as_ptr()) as *const u8), sta_ch_freq);
        return ((1 as i32)) != 0;
    }
    sta_sap_scc_on_indoor_channel = policy_mgr_get_sta_sap_scc_allowed_on_indoor_chnl(psoc);
    if (((((wlan_reg_is_freq_indoor((*(pm_ctx)).pdev, sta_ch_freq)) as i32)) != 0) && ((((sta_sap_scc_on_indoor_channel) as i32)) != 0)) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"STA, SAP SCC is allowed on indoor chan %u\0".as_ptr()) as *const u8), sta_ch_freq);
        return ((1 as i32)) != 0;
    }
    if (((((((((((wlan_reg_is_dfs_for_freq((*(pm_ctx)).pdev, sta_ch_freq)) as i32)) != 0) && ((!(sta_sap_scc_on_dfs_chan))))) || ((((wlan_reg_is_passive_or_disable_for_pwrmode((*(pm_ctx)).pdev, sta_ch_freq, (0 as i32))) as i32)) != 0))) || ((((((wlan_reg_is_freq_indoor((*(pm_ctx)).pdev, sta_ch_freq)) as i32)) != 0) && ((!(sta_sap_scc_on_indoor_channel))))))) || ((((!(policy_mgr_sta_sap_scc_on_lte_coex_chan(psoc)))) && ((!(policy_mgr_is_safe_channel(psoc, sta_ch_freq))))))) {
        if policy_mgr_is_hw_dbs_capable(psoc) {
            return ((1 as i32)) != 0;
        } else {
            return ((0 as i32)) != 0;
        }
    } else {
        return ((1 as i32)) != 0;
    }
    false
}

// source line 3685
unsafe extern "C" fn policy_mgr_get_srd_enable_for_vdev(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> bool {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_opmode: u32 = 0 as u32;
    let mut enable_srd_channel: bool = ((0 as i32)) != 0;
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((24 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_get_srd_enable_for_vdev\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    vdev_opmode = wlan_vdev_mlme_get_opmode(vdev);
    wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
    wlan_mlme_get_srd_master_mode_for_vdev(psoc, vdev_opmode, (((&raw mut (enable_srd_channel))) as *mut bool));
    return enable_srd_channel;
}

// source line 3709
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_valid_sap_conc_channel_check(mut psoc: *mut wlan_objmgr_psoc, mut con_ch_freq: *mut u32, mut sap_ch_freq: u32, mut sap_vdev_id: u8, mut ch_params: *mut ch_params) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut ch_freq: u32 = (*(con_ch_freq));
    let mut find_alternate: bool = ((0 as i32)) != 0;
    let mut old_ch_width: u32 = 0 as u32;
    let mut sta_sap_scc_on_dfs_chan: bool = false;
    let mut sta_sap_scc_on_indoor_channel: bool = false;
    let mut is_dfs: bool = false;
    let mut is_6ghz_cap: bool = false;
    let mut is_sta_sap_scc: bool = false;
    let mut con_mode: u32 = 0 as u32;
    let mut nan_2g_freq: u32 = 0 as u32;
    let mut nan_5g_freq: u32 = 0 as u32;
    let mut cc_mode: u8 = 0 as u8;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid context\0".as_ptr()) as *const u8), ((b"policy_mgr_valid_sap_conc_channel_check\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!(policy_mgr_is_force_scc(psoc))) {
        return (0 as u32);
    }
    policy_mgr_get_mcc_scc_switch(psoc, (((&raw mut (cc_mode))) as *mut u8));
    con_mode = policy_mgr_con_mode_by_vdev_id(psoc, sap_vdev_id);
    if (!((ch_freq) != 0)) {
        if (!(policy_mgr_any_other_vdev_on_same_mac_as_freq(psoc, sap_ch_freq, sap_vdev_id))) {
            return (0 as u32);
        }
        ch_freq = sap_ch_freq;
    }
    if (!((ch_freq) != 0)) {
        return (0 as u32);
    }
    is_sta_sap_scc = policy_mgr_is_sta_sap_scc(psoc, ch_freq, ((1 as i32)) != 0);
    nan_2g_freq = policy_mgr_mode_specific_get_channel(psoc, (((5 as i32)) as u32));
    nan_5g_freq = wlan_nan_get_5ghz_social_ch_freq((*(pm_ctx)).pdev);
    sta_sap_scc_on_dfs_chan = policy_mgr_is_sta_sap_scc_allowed_on_dfs_chan(psoc);
    sta_sap_scc_on_indoor_channel = policy_mgr_get_sta_sap_scc_allowed_on_indoor_chnl(psoc);
    old_ch_width = (*(ch_params)).ch_width;
    if (((*(pm_ctx)).hdd_cbacks).wlan_get_ap_prefer_conc_ch_params).is_some() {
        ((((*(pm_ctx)).hdd_cbacks).wlan_get_ap_prefer_conc_ch_params).unwrap_unchecked())(psoc, sap_vdev_id, ch_freq, ch_params);
    }
    is_dfs = wlan_mlme_check_chan_param_has_dfs((*(pm_ctx)).pdev, ch_params, ch_freq);
    is_6ghz_cap = policy_mgr_get_ap_6ghz_capable(psoc, sap_vdev_id, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
    if (((((((((wlan_reg_is_5ghz_ch_freq(ch_freq)) as i32)) != 0) && ((((is_dfs) as i32)) != 0))) && ((!(sta_sap_scc_on_dfs_chan))))) && ((((is_sta_sap_scc) as i32)) != 0)) {
        find_alternate = ((1 as i32)) != 0;
        __qdf_trace_noop((((79 as i32)) as u32), ((b"sap not capable of DFS SCC on con ch_freq %d\0".as_ptr()) as *const u8), ch_freq);
    } else {
        if wlan_reg_is_disable_for_pwrmode((*(pm_ctx)).pdev, ch_freq, (0 as i32)) {
            find_alternate = ((1 as i32)) != 0;
            __qdf_trace_noop((((79 as i32)) as u32), ((b"sap not capable on disabled con ch_freq %d\0".as_ptr()) as *const u8), ch_freq);
        } else {
            if ((((((con_mode) == ((((3 as i32)) as u32)))) && ((((wlan_reg_is_passive_or_disable_for_pwrmode((*(pm_ctx)).pdev, ch_freq, (0 as i32))) as i32)) != 0))) && ((!((((((policy_mgr_is_go_scc_strict(psoc)) as i32)) != 0) && ((((!(is_sta_sap_scc))) || ((((sta_sap_scc_on_dfs_chan) as i32)) != 0)))))))) {
                find_alternate = ((1 as i32)) != 0;
                __qdf_trace_noop((((79 as i32)) as u32), ((b"Go not capable on dfs/disabled con ch_freq %d\0".as_ptr()) as *const u8), ch_freq);
            } else {
                if (((((!(policy_mgr_is_safe_channel(psoc, ch_freq)))) && ((!((((((policy_mgr_sta_sap_scc_on_lte_coex_chan(psoc)) as i32)) != 0) && ((((is_sta_sap_scc) as i32)) != 0))))))) && ((!((((((policy_mgr_get_nan_sap_scc_on_lte_coex_chnl(psoc)) as i32)) != 0) && ((((((wlan_reg_is_same_band_freqs(nan_2g_freq, ch_freq)) as i32)) != 0) || ((((wlan_reg_is_same_band_freqs(nan_5g_freq, ch_freq)) as i32)) != 0)))))))) {
                    find_alternate = ((1 as i32)) != 0;
                    __qdf_trace_noop((((79 as i32)) as u32), ((b"sap not capable unsafe con ch_freq %d\0".as_ptr()) as *const u8), ch_freq);
                } else {
                    if (((((((wlan_reg_is_6ghz_chan_freq(((ch_freq) as u16))) as i32)) != 0) && ((!(wlan_reg_is_6ghz_chan_freq(((sap_ch_freq) as u16))))))) && ((!(is_6ghz_cap)))) {
                        __qdf_trace_noop((((79 as i32)) as u32), ((b"sap not capable on 6GHZ con ch_freq %d\0".as_ptr()) as *const u8), ch_freq);
                        find_alternate = ((1 as i32)) != 0;
                    } else {
                        if (((((wlan_reg_is_etsi_srd_chan_for_freq((*(pm_ctx)).pdev, ch_freq)) as i32)) != 0) && ((!(policy_mgr_get_srd_enable_for_vdev(psoc, sap_vdev_id))))) {
                            find_alternate = ((1 as i32)) != 0;
                            __qdf_trace_noop((((79 as i32)) as u32), ((b"sap not capable on SRD con ch_freq %d\0".as_ptr()) as *const u8), ch_freq);
                        } else {
                            if (!(policy_mgr_is_sap_go_interface_allowed_on_indoor((*(pm_ctx)).pdev, sap_vdev_id, ch_freq))) {
                                __qdf_trace_noop((((79 as i32)) as u32), ((b"sap not capable on indoor con ch_freq %d is_sta_sap_scc:%d\0".as_ptr()) as *const u8), ch_freq, ((is_sta_sap_scc) as i32));
                                find_alternate = ((1 as i32)) != 0;
                            }
                        }
                    }
                }
            }
        }
    }
    if find_alternate {
        if policy_mgr_is_hw_dbs_capable(psoc) {
            ch_freq = policy_mgr_get_alternate_channel_for_sap(psoc, sap_vdev_id, sap_ch_freq, (((3 as i32)) as u32));
            __qdf_trace_noop((((79 as i32)) as u32), ((b"selected alternate ch %d\0".as_ptr()) as *const u8), ch_freq);
            if (!((ch_freq) != 0)) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"Sap can't have concurrency on %d in dbs hw\0".as_ptr()) as *const u8), (*(con_ch_freq)));
                return (((16 as i32)) as u32);
            }
        } else {
            ch_freq = (0 as u32);
            if ((con_mode) == ((((1 as i32)) as u32))) {
                if ((((cc_mode) as i32)) != ((6 as i32))) {
                    __qdf_trace_noop((((79 as i32)) as u32), ((b"MCC situation in non-dbs hw STA freq %d SAP freq %d not supported\0".as_ptr()) as *const u8), (*(con_ch_freq)), sap_ch_freq);
                    return (((16 as i32)) as u32);
                }
                __qdf_trace_noop((((79 as i32)) as u32), ((b"MCC situation in non-dbs hw STA freq %d SAP freq %d cc_mode %d\0".as_ptr()) as *const u8), (*(con_ch_freq)), sap_ch_freq, ((cc_mode) as i32));
            } else {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"MCC situation in non-dbs hw STA freq %d GO freq %d SCC not supported\0".as_ptr()) as *const u8), (*(con_ch_freq)), sap_ch_freq);
            }
        }
    }
    if ((((ch_freq) != (sap_ch_freq))) || (((old_ch_width) != ((*(ch_params)).ch_width)))) {
        (*(con_ch_freq)) = ch_freq;
        __qdf_trace_noop((((79 as i32)) as u32), ((b"sap conc result con freq %d bw %d org freq %d bw %d\0".as_ptr()) as *const u8), ch_freq, (*(ch_params)).ch_width, sap_ch_freq, old_ch_width);
    }
    if ((((*(con_ch_freq))) != 0) && ((((*(pm_ctx)).hdd_cbacks).wlan_get_ap_prefer_conc_ch_params).is_some())) {
        ((((*(pm_ctx)).hdd_cbacks).wlan_get_ap_prefer_conc_ch_params).unwrap_unchecked())(psoc, sap_vdev_id, ch_freq, ch_params);
    }
    return (0 as u32);
}

// source line 3882
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_check_concurrent_intf_and_restart_sap(mut psoc: *mut wlan_objmgr_psoc, mut is_acs_mode: bool) {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut mcc_to_scc_switch: u32 = 0 as u32;
    let mut op_ch_freq_list: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut vdev_id: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut cc_count: u32 = 0 as u32;
    let mut sta_count: u32 = 0 as u32;
    let mut timeout_ms: u32 = 0 as u32;
    let mut restart_sap: bool = false;
    let mut sap_freq: u32 = 0 as u32;
    let mut sta_check: bool = false;
    let mut gc_check: bool = false;
    '__lbl_sap_restart: {
        op_ch_freq_list = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
        vdev_id = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        cc_count = (0 as u32);
        timeout_ms = (0 as u32);
        restart_sap = ((0 as i32)) != 0;
        sta_check = ((0 as i32)) != 0;
        gc_check = ((0 as i32)) != 0;
        pm_ctx = policy_mgr_get_context(psoc);
        if (!(!(pm_ctx).is_null())) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid context\0".as_ptr()) as *const u8), ((b"policy_mgr_check_concurrent_intf_and_restart_sap\0".as_ptr()) as *const u8));
            return;
        }
        if (!(!((*(pm_ctx)).sta_ap_intf_check_work_info).is_null())) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid sta_ap_intf_check_work_info\0".as_ptr()) as *const u8), ((b"policy_mgr_check_concurrent_intf_and_restart_sap\0".as_ptr()) as *const u8));
            return;
        }
        if (!(policy_mgr_is_sap_go_existed(psoc))) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"No action taken at check_concurrent_intf_and_restart_sap\0".as_ptr()) as *const u8));
            return;
        }
        if __policy_mgr_is_ll_lt_sap_restart_required(psoc, (0 as u32), ((b"policy_mgr_check_concurrent_intf_and_restart_sap\0".as_ptr()) as *const u8)) {
            restart_sap = ((1 as i32)) != 0;
            break '__lbl_sap_restart;
        }
        if policy_mgr_is_sap_restart_required_after_sta_disconnect(psoc, (((255 as i32)) as u32), (((&raw mut (sap_freq))) as *mut u32), is_acs_mode) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"move the SAP to configured channel %u\0".as_ptr()) as *const u8), sap_freq);
            restart_sap = ((1 as i32)) != 0;
            break '__lbl_sap_restart;
        }
        cc_count = policy_mgr_get_mode_specific_conn_info(psoc, (((((((&raw mut (op_ch_freq_list))) as *mut u32)).wrapping_offset((cc_count) as isize))) as *mut u32), (((((((&raw mut (vdev_id))) as *mut u8)).wrapping_offset((cc_count) as isize))) as *mut u8), (0 as u32));
        sta_count = cc_count;
        sta_check = (((!((cc_count) != 0))) || ((((policy_mgr_valid_sta_channel_check(psoc, (*((((&raw mut (op_ch_freq_list))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) as i32)) != 0));
        cc_count = (0 as u32);
        cc_count = policy_mgr_get_mode_specific_conn_info(psoc, (((((((&raw mut (op_ch_freq_list))) as *mut u32)).wrapping_offset((cc_count) as isize))) as *mut u32), (((((((&raw mut (vdev_id))) as *mut u8)).wrapping_offset((cc_count) as isize))) as *mut u8), (((2 as i32)) as u32));
        gc_check = (!((!((cc_count) != 0))));
        mcc_to_scc_switch = policy_mgr_get_mcc_to_scc_switch_mode(psoc);
        __qdf_trace_noop((((79 as i32)) as u32), ((b"MCC to SCC switch: %d chan: %d sta_count: %d  sta_check: %d, gc_check: %d\0".as_ptr()) as *const u8), mcc_to_scc_switch, (*((((&raw mut (op_ch_freq_list))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), sta_count, ((sta_check) as i32), ((gc_check) as i32));
        cc_count = (0 as u32);
        cc_count = policy_mgr_get_mode_specific_conn_info(psoc, (((((((&raw mut (op_ch_freq_list))) as *mut u32)).wrapping_offset((cc_count) as isize))) as *mut u32), (((((((&raw mut (vdev_id))) as *mut u8)).wrapping_offset((cc_count) as isize))) as *mut u8), (((1 as i32)) as u32));
        if ((((((((cc_count) == ((((1 as i32)) as u32)))) && ((!(is_acs_mode))))) && ((((target_psoc_get_sap_coex_fixed_chan_cap(wlan_psoc_get_tgt_if_handle(psoc))) as i32)) != 0))) && ((!(policy_mgr_is_safe_channel(psoc, (*((((&raw mut (op_ch_freq_list))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))))))) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"Avoid channel switch as it's allowed to operate on unsafe channel: %d\0".as_ptr()) as *const u8), (*((((&raw mut (op_ch_freq_list))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
            return;
        }
    } // label: sap_restart
    if (((((restart_sap) as i32)) != 0) || (((((mcc_to_scc_switch) != ((0 as u32)))) && ((((((((sta_check) as i32)) != 0) || ((((gc_check) as i32)) != 0))) || ((((((sta_count) != 0) && ((!(sta_check))))) && ((!(policy_mgr_is_hw_dbs_capable(psoc))))))))))) {
        if (!(!((*(pm_ctx)).sta_ap_intf_check_work_info).is_null())) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid sta_ap_intf_check_work_info\0".as_ptr()) as *const u8), ((b"policy_mgr_check_concurrent_intf_and_restart_sap\0".as_ptr()) as *const u8));
            return;
        }
        if (policy_mgr_mode_specific_connection_count(psoc, (((3 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) != 0 {
            timeout_ms = (((3000 as i32)) as u32);
        }
        __qdf_trace_noop((((79 as i32)) as u32), ((b"Queue check interface work with timeout %d\0".as_ptr()) as *const u8), timeout_ms);
        if (!(__qdf_delayed_work_start((((&raw mut (*(pm_ctx)).sta_ap_intf_check_work)) as *mut qdf_delayed_work), timeout_ms))) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"change interface request already queued\0".as_ptr()) as *const u8));
            return;
        }
    }
}

// source line 4011
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_check_bw_with_unsafe_chan_freq(mut psoc: *mut wlan_objmgr_psoc, mut center_freq: u32, mut ch_width: u32) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut freq_start: u32 = 0 as u32;
    let mut freq_end: u32 = 0 as u32;
    let mut bw: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut unsafe_chan_freq: u32 = 0 as u32;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_check_bw_with_unsafe_chan_freq\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    if ((((ch_width) <= ((0 as u32)))) || ((!((center_freq) != 0)))) {
        return ((1 as i32)) != 0;
    }
    if (!(((*(pm_ctx)).unsafe_channel_count) != 0)) {
        return ((1 as i32)) != 0;
    }
    bw = ((wlan_reg_get_bw_value(ch_width)) as u32);
    freq_start = ((center_freq).wrapping_sub({ let __a: u32 = bw; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }));
    freq_end = ((center_freq).wrapping_add({ let __a: u32 = bw; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(pm_ctx)).unsafe_channel_count) as u32)))) { break '__kf_loop_1; }
            unsafe_chan_freq = (*((((&raw mut (*(pm_ctx)).unsafe_channel_list)) as *mut u32)).wrapping_offset((i) as isize));
            if ((((unsafe_chan_freq) > (freq_start))) && (((unsafe_chan_freq) < (freq_end)))) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"unsafe ch freq %d is in range %d-%d\0".as_ptr()) as *const u8), unsafe_chan_freq, freq_start, freq_end);
                return ((0 as i32)) != 0;
            }
        }
    }
    return ((1 as i32)) != 0;
}

// source line 4061
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_change_sap_channel_with_csa(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut ch_freq: u32, mut ch_width: u32, mut forced: bool) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut ch_params: ch_params = { let mut __init: ch_params = core::mem::zeroed();
__init.ch_width = (0 as u32);
__init };
    let mut center_freq: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid context\0".as_ptr()) as *const u8), ((b"policy_mgr_change_sap_channel_with_csa\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (((*(pm_ctx)).hdd_cbacks).wlan_get_ap_prefer_conc_ch_params).is_some() {
        (ch_params).ch_width = ch_width;
        status = ((((*(pm_ctx)).hdd_cbacks).wlan_get_ap_prefer_conc_ch_params).unwrap_unchecked())(psoc, vdev_id, ch_freq, (((&raw mut (ch_params))) as *mut ch_params));
        if (((((0 as u32)) == (status))) && (((ch_width) > ((ch_params).ch_width)))) {
            ch_width = (ch_params).ch_width;
        }
    }
    if ((ch_params).mhz_freq_seg1) != 0 {
        center_freq = (ch_params).mhz_freq_seg1;
    } else {
        center_freq = (ch_params).mhz_freq_seg0;
    }
    if (!(policy_mgr_check_bw_with_unsafe_chan_freq(psoc, center_freq, ch_width))) {
        qdf_trace_msg((((79 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: SAP bw shrink to 20M for unsafe\0".as_ptr()) as *const u8), ((b"policy_mgr_change_sap_channel_with_csa\0".as_ptr()) as *const u8));
        ch_width = (0 as u32);
    }
    if (((*(pm_ctx)).hdd_cbacks).sap_restart_chan_switch_cb).is_some() {
        qdf_trace_msg((((79 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: SAP change change without restart\0".as_ptr()) as *const u8), ((b"policy_mgr_change_sap_channel_with_csa\0".as_ptr()) as *const u8));
        status = ((((*(pm_ctx)).hdd_cbacks).sap_restart_chan_switch_cb).unwrap_unchecked())(psoc, vdev_id, ch_freq, ch_width, forced);
    } else {
        status = (((4 as i32)) as u32);
    }
    return status;
}

// source line 4112
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_sta_sap_dfs_scc_conc_check(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut csa_event: *mut csa_offload_params) -> u32 {
    let mut concur_vdev_id: u8 = 0 as u8;
    let mut i: u8 = 0 as u8;
    let mut move_sap_go_first: bool = false;
    let mut bw: u32 = 0 as u32;
    let mut cur_freq: u32 = 0 as u32;
    let mut new_freq: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut conc_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut cur_mode: u32 = 0 as u32;
    let mut concur_mode: u32 = (((8 as i32)) as u32);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid context\0".as_ptr()) as *const u8), ((b"policy_mgr_sta_sap_dfs_scc_conc_check\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!(csa_event).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CSA IE Received event is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_sta_sap_dfs_scc_conc_check\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    policy_mgr_get_dfs_sta_sap_go_scc_movement(psoc, (((&raw mut (move_sap_go_first))) as *mut bool));
    if (!(move_sap_go_first)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: g_move_sap_go_1st_on_dfs_sta_csa is disabled\0".as_ptr()) as *const u8), ((b"policy_mgr_sta_sap_dfs_scc_conc_check\0".as_ptr()) as *const u8));
        return (((11 as i32)) as u32);
    }
    cur_mode = policy_mgr_get_mode_by_vdev_id(psoc, vdev_id);
    if ((cur_mode) != ((0 as u32))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CSA received on non-STA connection\0".as_ptr()) as *const u8), ((b"policy_mgr_sta_sap_dfs_scc_conc_check\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((24 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_sta_sap_dfs_scc_conc_check\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    pdev = wlan_vdev_get_pdev(vdev);
    cur_freq = wlan_get_operation_chan_freq_vdev_id(pdev, vdev_id);
    if (((!(wlan_reg_is_dfs_for_freq(pdev, cur_freq)))) && ((!(wlan_reg_is_freq_indoor(pdev, cur_freq))))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SAP / GO operating channel is non-DFS\0".as_ptr()) as *const u8), ((b"policy_mgr_sta_sap_dfs_scc_conc_check\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
        return (((4 as i32)) as u32);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
            if (((((((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).in_use) as i32)) != 0) && (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).freq) == (cur_freq))))) && (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).vdev_id) != (((vdev_id) as u32)))))) && (((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).mode) == ((((3 as i32)) as u32)))) || (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).mode) == ((((1 as i32)) as u32))))))) {
                concur_mode = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).mode;
                bw = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).bw;
                concur_vdev_id = ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).vdev_id) as u8);
                break '__kf_loop_1;
            }
        }
    }
    if ((concur_mode) == ((((8 as i32)) as u32))) {
        wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
        return (((4 as i32)) as u32);
    }
    conc_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, concur_vdev_id, (((24 as i32)) as u32));
    if (!(!(conc_vdev).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: conc_vdev is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_sta_sap_dfs_scc_conc_check\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
        return (((4 as i32)) as u32);
    }
    wlan_vdev_mlme_set_sap_go_move_before_sta(conc_vdev, ((1 as i32)) != 0);
    wlan_vdev_mlme_set_sap_go_move_before_sta(vdev, ((1 as i32)) != 0);
    wlan_objmgr_vdev_release_ref(conc_vdev, (((24 as i32)) as u32));
    wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
    if (((*(pm_ctx)).sme_cbacks).sme_change_sap_csa_count).is_some() {
        ((((*(pm_ctx)).sme_cbacks).sme_change_sap_csa_count).unwrap_unchecked())((((4 as i32)) as u8));
    }
    new_freq = (*(csa_event)).csa_chan_freq;
    if (((((wlan_reg_is_dfs_for_freq(pdev, new_freq)) as i32)) != 0) || ((((wlan_reg_is_freq_indoor(pdev, new_freq)) as i32)) != 0)) {
        if wlan_reg_is_24ghz_ch_freq(new_freq) {
            new_freq = wlan_reg_min_24ghz_chan_freq();
        } else {
            if wlan_reg_is_5ghz_ch_freq(new_freq) {
                new_freq = wlan_reg_min_5ghz_chan_freq();
                if (((((wlan_reg_is_dfs_for_freq(pdev, new_freq)) as i32)) != 0) || ((((wlan_reg_is_freq_indoor(pdev, new_freq)) as i32)) != 0)) {
                    new_freq = policy_mgr_get_nondfs_preferred_channel(psoc, concur_mode, ((1 as i32)) != 0, concur_vdev_id);
                }
            } else {
                new_freq = ((wlan_reg_min_6ghz_chan_freq()) as u32);
            }
        }
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"Restart vdev: %u on freq: %u\0".as_ptr()) as *const u8), ((concur_vdev_id) as i32), new_freq);
    return policy_mgr_change_sap_channel_with_csa(psoc, concur_vdev_id, new_freq, bw, ((1 as i32)) != 0);
}

// source line 4238
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_sta_sap_dfs_enforce_scc(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) {
    let mut is_sap_go_moved_before_sta: bool = false;
    let mut move_sap_go_first: bool = false;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut cur_mode: u32 = 0 as u32;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid context\0".as_ptr()) as *const u8), ((b"policy_mgr_sta_sap_dfs_enforce_scc\0".as_ptr()) as *const u8));
        return;
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((24 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_sta_sap_dfs_enforce_scc\0".as_ptr()) as *const u8));
        return;
    }
    is_sap_go_moved_before_sta = wlan_vdev_mlme_is_sap_go_move_before_sta(vdev);
    pdev = wlan_vdev_get_pdev(vdev);
    wlan_vdev_mlme_set_sap_go_move_before_sta(vdev, ((0 as i32)) != 0);
    wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
    policy_mgr_get_dfs_sta_sap_go_scc_movement(psoc, (((&raw mut (move_sap_go_first))) as *mut bool));
    if (((!(is_sap_go_moved_before_sta))) || ((!(move_sap_go_first)))) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"SAP / GO moved before STA: %u INI g_move_sap_go_1st_on_dfs_sta_csa: %u\0".as_ptr()) as *const u8), ((is_sap_go_moved_before_sta) as i32), ((move_sap_go_first) as i32));
        return;
    }
    cur_mode = policy_mgr_get_mode_by_vdev_id(psoc, vdev_id);
    if ((cur_mode) != ((0 as u32))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CSA received on non-STA connection\0".as_ptr()) as *const u8), ((b"policy_mgr_sta_sap_dfs_enforce_scc\0".as_ptr()) as *const u8));
        return;
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"Enforce SCC\0".as_ptr()) as *const u8));
    policy_mgr_check_concurrent_intf_and_restart_sap(psoc, ((0 as i32)) != 0);
}

// source line 4282
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_do_go_plus_go_force_scc(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut ch_freq: u32, mut ch_width: u32) {
    let mut total_connection: u8 = 0 as u8;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_do_go_plus_go_force_scc\0".as_ptr()) as *const u8));
        return;
    }
    total_connection = ((policy_mgr_mode_specific_connection_count(psoc, (((3 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) as u8);
    __qdf_trace_noop((((79 as i32)) as u32), ((b"Total p2p go connection %d\0".as_ptr()) as *const u8), ((total_connection) as i32));
    if ((((total_connection) as i32)) > ((1 as i32))) {
        if (((*(pm_ctx)).hdd_cbacks).wlan_hdd_set_sap_csa_reason).is_some() {
            ((((*(pm_ctx)).hdd_cbacks).wlan_hdd_set_sap_csa_reason).unwrap_unchecked())(psoc, vdev_id, (((5 as i32)) as u8));
        }
        policy_mgr_change_sap_channel_with_csa(psoc, vdev_id, ch_freq, ch_width, ((1 as i32)) != 0);
    }
}

// source line 4312
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_process_forcescc_for_go(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut ch_freq: u32, mut ch_width: u32, mut mode: u32) {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut work_info: *mut sta_ap_intf_check_work_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sta_ap_intf_check_work_ctx);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_process_forcescc_for_go\0".as_ptr()) as *const u8));
        return;
    }
    if (!(!((*(pm_ctx)).sta_ap_intf_check_work_info).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid work info\0".as_ptr()) as *const u8), ((b"policy_mgr_process_forcescc_for_go\0".as_ptr()) as *const u8));
        return;
    }
    work_info = (*(pm_ctx)).sta_ap_intf_check_work_info;
    if ((mode) == ((((3 as i32)) as u32))) {
        ((*(work_info)).go_plus_go_force_scc).vdev_id = vdev_id;
        ((*(work_info)).go_plus_go_force_scc).ch_freq = ch_freq;
        ((*(work_info)).go_plus_go_force_scc).ch_width = ch_width;
    }
    if (!(__qdf_delayed_work_start((((&raw mut (*(pm_ctx)).sta_ap_intf_check_work)) as *mut qdf_delayed_work), (((1000 as i32)) as u32)))) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"change interface request already queued\0".as_ptr()) as *const u8));
    }
}

// source line 4342
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_chan_switch_in_progress(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pm context\0".as_ptr()) as *const u8), ((b"policy_mgr_is_chan_switch_in_progress\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (((((*(pm_ctx)).hdd_cbacks).hdd_is_chan_switch_in_progress).is_some()) && ((((((((*(pm_ctx)).hdd_cbacks).hdd_is_chan_switch_in_progress).unwrap_unchecked())()) as i32)) != 0)) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"channel switch is in progress\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 4360
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_wait_chan_switch_complete_evt(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid context\0".as_ptr()) as *const u8), ((b"policy_mgr_wait_chan_switch_complete_evt\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = qdf_wait_single_event((((&raw mut (*(pm_ctx)).channel_switch_complete_evt)) as *mut qdf_evt), (((2000 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wait for event failed, still continue with channel switch\0".as_ptr()) as *const u8), ((b"policy_mgr_wait_chan_switch_complete_evt\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 4382
unsafe extern "C" fn __policy_mgr_is_ap_start_in_progress(mut pdev: *mut wlan_objmgr_pdev, mut object: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut vdev: *mut wlan_objmgr_vdev = ((object) as *mut wlan_objmgr_vdev);
    let mut ap_starting_vdev_id: *mut u32 = ((arg) as *mut u32);
    let mut cmd_type: u32 = 0 as u32;
    let mut op_mode: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev_id: u8 = 0 as u8;
    if (((!(!(vdev).is_null()))) || ((!(!(ap_starting_vdev_id).is_null())))) {
        return;
    }
    if (((*(ap_starting_vdev_id))) != ((((255 as i32)) as u32))) {
        return;
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return;
    }
    op_mode = wlan_vdev_mlme_get_opmode(vdev);
    if ((((((op_mode) != ((((1 as i32)) as u32)))) && (((op_mode) != ((((3 as i32)) as u32)))))) && (((op_mode) != ((((11 as i32)) as u32))))) {
        return;
    }
    vdev_id = wlan_vdev_get_id(vdev);
    if (((((policy_mgr_is_vdev_ll_lt_sap(psoc, ((vdev_id) as u32))) as i32)) != 0) && ((((wlan_ll_sap_is_start_bss_in_progress(psoc, vdev_id)) as i32)) != 0)) {
        (*(ap_starting_vdev_id)) = ((vdev_id) as u32);
        __qdf_trace_noop((((79 as i32)) as u32), ((b"LL SAP vdev %d op mode %d start bss in progress\0".as_ptr()) as *const u8), (*(ap_starting_vdev_id)), op_mode);
        return;
    }
    cmd_type = wlan_serialization_get_vdev_active_cmd_type(vdev);
    if ((((cmd_type) == ((((20 as i32)) as u32)))) || ((((wlan_ser_is_non_scan_cmd_type_in_vdev_queue(vdev, (((20 as i32)) as u32))) as i32)) != 0)) {
        (*(ap_starting_vdev_id)) = ((vdev_id) as u32);
        __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev %d op mode %d start bss is pending\0".as_ptr()) as *const u8), (*(ap_starting_vdev_id)), op_mode);
    }
}

// source line 4425
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_ap_start_in_progress(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut ap_starting_vdev_id: u32 = (((255 as i32)) as u32);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pm context\0".as_ptr()) as *const u8), ((b"policy_mgr_is_ap_start_in_progress\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    wlan_objmgr_pdev_iterate_obj_list((*(pm_ctx)).pdev, (((2 as i32)) as u32), Some(__policy_mgr_is_ap_start_in_progress), (((((&raw mut (ap_starting_vdev_id))) as *mut u32)) as *mut core::ffi::c_void), (0 as u8), (((24 as i32)) as u32));
    return ((ap_starting_vdev_id) != ((((255 as i32)) as u32)));
}

// source line 4444
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_process_force_scc_for_nan(mut psoc: *mut wlan_objmgr_psoc) {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_process_force_scc_for_nan\0".as_ptr()) as *const u8));
        return;
    }
    if (!(!((*(pm_ctx)).sta_ap_intf_check_work_info).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid work info\0".as_ptr()) as *const u8), ((b"policy_mgr_process_force_scc_for_nan\0".as_ptr()) as *const u8));
        return;
    }
    (*((*(pm_ctx)).sta_ap_intf_check_work_info)).nan_force_scc_in_progress = (((1 as i32)) as u8);
    if (!(__qdf_delayed_work_start((((&raw mut (*(pm_ctx)).sta_ap_intf_check_work)) as *mut qdf_delayed_work), (0 as u32)))) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"change interface request already queued\0".as_ptr()) as *const u8));
    }
}

// source line 4464
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_wait_for_connection_update(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut policy_mgr_context: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(policy_mgr_context).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid context\0".as_ptr()) as *const u8), ((b"policy_mgr_wait_for_connection_update\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = qdf_wait_single_event((((&raw mut (*(policy_mgr_context)).connection_update_done_evt)) as *mut qdf_evt), (((6000 as i32)) as u32));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wait for event failed\0".as_ptr()) as *const u8), ((b"policy_mgr_wait_for_connection_update\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 4487
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_reset_connection_update(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut policy_mgr_context: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(policy_mgr_context).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid context\0".as_ptr()) as *const u8), ((b"policy_mgr_reset_connection_update\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = qdf_event_reset((((&raw mut (*(policy_mgr_context)).connection_update_done_evt)) as *mut qdf_evt));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: clear event failed\0".as_ptr()) as *const u8), ((b"policy_mgr_reset_connection_update\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 4509
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_reset_hw_mode_change(mut psoc: *mut wlan_objmgr_psoc) {
    qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Clear hw mode change and connection update evt\0".as_ptr()) as *const u8), ((b"policy_mgr_reset_hw_mode_change\0".as_ptr()) as *const u8));
    policy_mgr_set_hw_mode_change_in_progress(psoc, (0 as u32));
    policy_mgr_reset_connection_update(psoc);
}

// source line 4517
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_set_connection_update(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut policy_mgr_context: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(policy_mgr_context).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid context\0".as_ptr()) as *const u8), ((b"policy_mgr_set_connection_update\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = qdf_event_set((((&raw mut (*(policy_mgr_context)).connection_update_done_evt)) as *mut qdf_evt));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: set event failed\0".as_ptr()) as *const u8), ((b"policy_mgr_set_connection_update\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 4538
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_set_chan_switch_complete_evt(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid context\0".as_ptr()) as *const u8), ((b"policy_mgr_set_chan_switch_complete_evt\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((((*(pm_ctx)).hdd_cbacks).hdd_is_chan_switch_in_progress).is_some()) && ((((((((*(pm_ctx)).hdd_cbacks).hdd_is_chan_switch_in_progress).unwrap_unchecked())()) as i32)) != 0)) {
        qdf_trace_msg((((79 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Not all channel switch completed\0".as_ptr()) as *const u8), ((b"policy_mgr_set_chan_switch_complete_evt\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    status = qdf_event_set_all((((&raw mut (*(pm_ctx)).channel_switch_complete_evt)) as *mut qdf_evt));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: set event failed\0".as_ptr()) as *const u8), ((b"policy_mgr_set_chan_switch_complete_evt\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 4571
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_reset_chan_switch_complete_evt(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut policy_mgr_context: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(policy_mgr_context).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid context\0".as_ptr()) as *const u8), ((b"policy_mgr_reset_chan_switch_complete_evt\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = qdf_event_reset((((&raw mut (*(policy_mgr_context)).channel_switch_complete_evt)) as *mut qdf_evt));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reset event failed\0".as_ptr()) as *const u8), ((b"policy_mgr_reset_chan_switch_complete_evt\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 4594
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_set_opportunistic_update(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut policy_mgr_context: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(policy_mgr_context).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid context\0".as_ptr()) as *const u8), ((b"policy_mgr_set_opportunistic_update\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = qdf_event_set((((&raw mut (*(policy_mgr_context)).opportunistic_update_done_evt)) as *mut qdf_evt));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: set event failed\0".as_ptr()) as *const u8), ((b"policy_mgr_set_opportunistic_update\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 4616
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_stop_opportunistic_timer(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut policy_mgr_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(policy_mgr_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid context\0".as_ptr()) as *const u8), ((b"policy_mgr_stop_opportunistic_timer\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((((*(policy_mgr_ctx)).dbs_opportunistic_timer).state) != ((((21 as i32)) as u32))) {
        return (0 as u32);
    }
    qdf_mc_timer_stop((((&raw mut (*(policy_mgr_ctx)).dbs_opportunistic_timer)) as *mut qdf_mc_timer_s));
    return (0 as u32);
}

// source line 4634
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_restart_opportunistic_timer(mut psoc: *mut wlan_objmgr_psoc, mut check_state: bool) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    let mut policy_mgr_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    if policy_mgr_is_hwmode_offload_enabled(psoc) {
        return (((11 as i32)) as u32);
    }
    policy_mgr_ctx = policy_mgr_get_context(psoc);
    if (!(!(policy_mgr_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid context\0".as_ptr()) as *const u8), ((b"policy_mgr_restart_opportunistic_timer\0".as_ptr()) as *const u8));
        return status;
    }
    if (((((check_state) as i32)) != 0) && ((((((21 as i32)) as u32)) != (((*(policy_mgr_ctx)).dbs_opportunistic_timer).state)))) {
        return status;
    }
    qdf_mc_timer_stop((((&raw mut (*(policy_mgr_ctx)).dbs_opportunistic_timer)) as *mut qdf_mc_timer_s));
    status = qdf_mc_timer_start((((&raw mut (*(policy_mgr_ctx)).dbs_opportunistic_timer)) as *mut qdf_mc_timer_s), (((5000 as i32)) as u32));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to start opportunistic timer\0".as_ptr()) as *const u8), ((b"policy_mgr_restart_opportunistic_timer\0".as_ptr()) as *const u8));
        return status;
    }
    return status;
}

// source line 4668
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_set_hw_mode_on_channel_switch(mut psoc: *mut wlan_objmgr_psoc, mut session_id: u8) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut qdf_status: u32 = 0 as u32;
    let mut action: u32 = 0 as u32;
    '__lbl_done: {
        status = (((16 as i32)) as u32);
        if policy_mgr_is_hwmode_offload_enabled(psoc) {
            return (((11 as i32)) as u32);
        }
        if (!(policy_mgr_is_hw_dbs_capable(psoc))) {
            __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"PM/DBS is disabled\0".as_ptr()) as *const u8));
            return status;
        }
        action = ((policy_mgr_get_current_pref_hw_mode_ptr).unwrap_unchecked())(psoc);
        if ((((((((action) != ((((2 as i32)) as u32)))) && (((action) != ((((5 as i32)) as u32)))))) && (((action) != ((((11 as i32)) as u32)))))) && (((action) != ((((13 as i32)) as u32))))) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid action: %d\0".as_ptr()) as *const u8), ((b"policy_mgr_set_hw_mode_on_channel_switch\0".as_ptr()) as *const u8), action);
            status = (0 as u32);
            break '__lbl_done;
        }
        __qdf_trace_noop((((79 as i32)) as u32), ((b"action:%d session id:%d\0".as_ptr()) as *const u8), action, ((session_id) as i32));
        if ((action) == ((((5 as i32)) as u32))) {
            qdf_status = policy_mgr_restart_opportunistic_timer(psoc, ((0 as i32)) != 0);
            if (((0 as u32)) == (qdf_status)) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"opportunistic timer for MCC upgrade\0".as_ptr()) as *const u8));
            }
            break '__lbl_done;
        }
        status = policy_mgr_next_actions(psoc, ((session_id) as u32), action, (((6 as i32)) as u32), (0 as u32));
        if (!((((0 as u32)) == (status)))) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no set hw mode command was issued\0".as_ptr()) as *const u8), ((b"policy_mgr_set_hw_mode_on_channel_switch\0".as_ptr()) as *const u8));
            break '__lbl_done;
        }
    } // label: done
    return status;
    0 as u32
}

// source line 4719
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_check_and_set_hw_mode_for_channel_switch(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut ch_freq: u32, mut reason: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut info: policy_mgr_conc_connection_info = core::mem::zeroed::<policy_mgr_conc_connection_info>();
    let mut num_cxn_del: u8 = 0 as u8;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut next_action: u32 = 0 as u32;
    let mut eht_capab: bool = false;
    '__lbl_chk_opportunistic_timer: {
        '__lbl_ch_width_update: {
            num_cxn_del = (0 as u8);
            next_action = (0 as u32);
            eht_capab = ((0 as i32)) != 0;
            pm_ctx = policy_mgr_get_context(psoc);
            if (!(!(pm_ctx).is_null())) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid context\0".as_ptr()) as *const u8), ((b"policy_mgr_check_and_set_hw_mode_for_channel_switch\0".as_ptr()) as *const u8));
                return (((16 as i32)) as u32);
            }
            wlan_psoc_mlme_get_11be_capab(psoc, (((&raw mut (eht_capab))) as *mut bool));
            if (((((eht_capab) as i32)) != 0) && (((policy_mgr_mode_specific_connection_count(psoc, (((1 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) == ((((1 as i32)) as u32))))) {
                policy_mgr_stop_opportunistic_timer(psoc);
                break '__lbl_ch_width_update;
            }
            if (((!(policy_mgr_is_hw_dbs_capable(psoc)))) || ((((!(policy_mgr_is_hw_dbs_2x2_capable(psoc)))) && ((!(policy_mgr_is_hw_dbs_required_for_band(psoc, (((1 as i32)) as u32)))))))) {
                return (((11 as i32)) as u32);
            }
            policy_mgr_stop_opportunistic_timer(psoc);
            if ((wlan_reg_freq_to_band(ch_freq)) != ((0 as u32))) {
                return (((11 as i32)) as u32);
            }
        } // label: ch_width_update
        qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
        policy_mgr_store_and_del_conn_info_by_vdev_id(psoc, ((vdev_id) as u32), (((&raw mut (info))) as *mut policy_mgr_conc_connection_info), (((&raw mut (num_cxn_del))) as *mut u8));
        status = policy_mgr_get_next_action(psoc, ((vdev_id) as u32), ch_freq, reason, (((&raw mut (next_action))) as *mut u32));
        if (num_cxn_del) != 0 {
            policy_mgr_restore_deleted_conn_info(psoc, (((&raw mut (info))) as *mut policy_mgr_conc_connection_info), num_cxn_del);
        }
        qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
        if (((0 as u32)) != (status)) {
            break '__lbl_chk_opportunistic_timer;
        }
        if (((0 as u32)) != (next_action)) {
            status = policy_mgr_next_actions(psoc, ((vdev_id) as u32), next_action, reason, (0 as u32));
        } else {
            status = (((11 as i32)) as u32);
        }
    } // label: chk_opportunistic_timer
    if ((status) == ((((16 as i32)) as u32))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to update HW modeStatus %d\0".as_ptr()) as *const u8), ((b"policy_mgr_check_and_set_hw_mode_for_channel_switch\0".as_ptr()) as *const u8), status);
        policy_mgr_check_n_start_opportunistic_timer(psoc);
    }
    return status;
    0 as u32
}

// source line 4802
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_checkn_update_hw_mode_single_mac_mode(mut psoc: *mut wlan_objmgr_psoc, mut ch_freq: u32) {
    let mut i: u8 = 0 as u8;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut dbs_required_2g: bool = false;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_checkn_update_hw_mode_single_mac_mode\0".as_ptr()) as *const u8));
        return;
    }
    if (!(policy_mgr_is_hw_dbs_capable(psoc))) {
        return;
    }
    if (((((21 as i32)) as u32)) == (((*(pm_ctx)).dbs_opportunistic_timer).state)) {
        qdf_mc_timer_stop((((&raw mut (*(pm_ctx)).dbs_opportunistic_timer)) as *mut qdf_mc_timer_s));
    }
    dbs_required_2g = policy_mgr_is_hw_dbs_required_for_band(psoc, (((1 as i32)) as u32));
    if (((((dbs_required_2g) as i32)) != 0) && ((((wlan_reg_is_24ghz_ch_freq(ch_freq)) as i32)) != 0)) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"DBS required for new connection\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
            if ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).in_use {
                if (((!(wlan_reg_is_same_band_freqs(ch_freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).freq)))) && ((((((wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).freq)) as i32)) != 0) || ((((wlan_reg_is_24ghz_ch_freq(ch_freq)) as i32)) != 0)))) {
                    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
                    __qdf_trace_noop((((79 as i32)) as u32), ((b"DBS required\0".as_ptr()) as *const u8));
                    return;
                }
                if (((((dbs_required_2g) as i32)) != 0) && ((((wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).freq)) as i32)) != 0)) {
                    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
                    __qdf_trace_noop((((79 as i32)) as u32), ((b"DBS required\0".as_ptr()) as *const u8));
                    return;
                }
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    pm_dbs_opportunistic_timer_handler(((psoc) as *mut core::ffi::c_void));
}

// source line 4852
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_check_and_stop_opportunistic_timer(mut psoc: *mut wlan_objmgr_psoc, mut id: u8) {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut action: u32 = (0 as u32);
    let mut status: u32 = (((16 as i32)) as u32);
    let mut reason: u32 = (((16 as i32)) as u32);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_check_and_stop_opportunistic_timer\0".as_ptr()) as *const u8));
        return;
    }
    if (((((21 as i32)) as u32)) == (((*(pm_ctx)).dbs_opportunistic_timer).state)) {
        qdf_mc_timer_stop((((&raw mut (*(pm_ctx)).dbs_opportunistic_timer)) as *mut qdf_mc_timer_s));
        action = policy_mgr_need_opportunistic_upgrade(psoc, (((&raw mut (reason))) as *mut u32));
        if (action) != 0 {
            qdf_event_reset((((&raw mut (*(pm_ctx)).opportunistic_update_done_evt)) as *mut qdf_evt));
            status = policy_mgr_next_actions(psoc, ((id) as u32), action, reason, (0 as u32));
            if ((status) != ((0 as u32))) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed in policy_mgr_next_actions\0".as_ptr()) as *const u8), ((b"policy_mgr_check_and_stop_opportunistic_timer\0".as_ptr()) as *const u8));
                return;
            }
            status = qdf_wait_single_event((((&raw mut (*(pm_ctx)).opportunistic_update_done_evt)) as *mut qdf_evt), (((6000 as i32)) as u32));
            if (!((((0 as u32)) == (status)))) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wait for event failed\0".as_ptr()) as *const u8), ((b"policy_mgr_check_and_stop_opportunistic_timer\0".as_ptr()) as *const u8));
                return;
            }
        }
    }
}

// source line 4891
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_set_hw_mode_change_in_progress(mut psoc: *mut wlan_objmgr_psoc, mut value: u32) {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_set_hw_mode_change_in_progress\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    (*(pm_ctx)).hw_mode_change_in_progress = value;
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    __qdf_trace_noop((((79 as i32)) as u32), ((b"hw_mode_change_in_progress:%d\0".as_ptr()) as *const u8), value);
}

// source line 4909
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_hw_mode_change_in_progress(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut value: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    value = (0 as u32);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_is_hw_mode_change_in_progress\0".as_ptr()) as *const u8));
        return value;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    value = (*(pm_ctx)).hw_mode_change_in_progress;
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return value;
}

// source line 4929
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_hw_mode_change_from_hw_mode_index(mut psoc: *mut wlan_objmgr_psoc, mut hw_mode_index: u32) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut hw_mode: policy_mgr_hw_mode_params = core::mem::zeroed::<policy_mgr_hw_mode_params>();
    let mut value: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    '__lbl_ret_value: {
        value = (0 as u32);
        pm_ctx = policy_mgr_get_context(psoc);
        if (!(!(pm_ctx).is_null())) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_hw_mode_change_from_hw_mode_index\0".as_ptr()) as *const u8));
            return value;
        }
        status = policy_mgr_get_hw_mode_from_idx(psoc, hw_mode_index, (((&raw mut (hw_mode))) as *mut policy_mgr_hw_mode_params));
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get HW mode index\0".as_ptr()) as *const u8), ((b"policy_mgr_get_hw_mode_change_from_hw_mode_index\0".as_ptr()) as *const u8));
            return value;
        }
        if ((hw_mode).dbs_cap) != 0 {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"DBS is requested with HW (%d)\0".as_ptr()) as *const u8), hw_mode_index);
            value = (((2 as i32)) as u32);
            break '__lbl_ret_value;
        }
        if ((hw_mode).sbs_cap) != 0 {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"SBS is requested with HW (%d)\0".as_ptr()) as *const u8), hw_mode_index);
            value = (((3 as i32)) as u32);
            break '__lbl_ret_value;
        }
        value = (((1 as i32)) as u32);
        __qdf_trace_noop((((79 as i32)) as u32), ((b"SMM is requested with HW (%d)\0".as_ptr()) as *const u8), hw_mode_index);
    } // label: ret_value
    return value;
    0 as u32
}

// source line 4973
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_allowed_tdls_offchannel_freq(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut ch_freq: *mut u32) -> bool {
    let mut info: [connection_info; 4] = { let mut __init: [connection_info; 4] = core::mem::zeroed();
__init };
    let mut connection_count: u8 = 0 as u8;
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut sta_vdev_id: u8 = 0 as u8;
    (*(ch_freq)) = (0 as u32);
    if policy_mgr_current_concurrency_is_mcc(psoc) {
        policy_mgr_dump_current_concurrency(psoc);
        __qdf_trace_noop((((79 as i32)) as u32), ((b"TDLS off channel not allowed in MCC\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (!(policy_mgr_is_sta_connected_2g(psoc))) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"STA not-connected on 2.4 Ghz\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    sta_vdev_id = wlan_vdev_get_id(vdev);
    connection_count = ((policy_mgr_get_connection_info(psoc, (((&raw mut (info))) as *mut connection_info))) as u8);
    match ((((connection_count) as i32)) as i128) {
        1 => '__kf_sw_1: {
            return ((1 as i32)) != 0;
        },
        2 => '__kf_sw_1: {
            if (!(policy_mgr_is_hw_dbs_capable(psoc))) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"Disable TDLS Off-Channel on non-DBS solution\0".as_ptr()) as *const u8));
                return ((0 as i32)) != 0;
            }
            if policy_mgr_current_concurrency_is_scc(psoc) {
                (*(ch_freq)) = (0 as u32);
                return ((1 as i32)) != 0;
            } else {
                if policy_mgr_is_current_hwmode_dbs(psoc) {
                    if ((((sta_vdev_id) as i32)) == (((((*((((&raw mut (info))) as *mut connection_info)).wrapping_offset(((0 as i32)) as isize))).vdev_id) as i32))) {
                        (*(ch_freq)) = ((*((((&raw mut (info))) as *mut connection_info)).wrapping_offset(((1 as i32)) as isize))).ch_freq;
                    } else {
                        (*(ch_freq)) = ((*((((&raw mut (info))) as *mut connection_info)).wrapping_offset(((0 as i32)) as isize))).ch_freq;
                    }
                    return ((1 as i32)) != 0;
                }
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            if ((((((*((((&raw mut (info))) as *mut connection_info)).wrapping_offset(((0 as i32)) as isize))).ch_freq) == (((*((((&raw mut (info))) as *mut connection_info)).wrapping_offset(((1 as i32)) as isize))).ch_freq))) && (((((*((((&raw mut (info))) as *mut connection_info)).wrapping_offset(((0 as i32)) as isize))).ch_freq) == (((*((((&raw mut (info))) as *mut connection_info)).wrapping_offset(((2 as i32)) as isize))).ch_freq)))) {
                (*(ch_freq)) = (0 as u32);
                return ((1 as i32)) != 0;
            }
            {
                i = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < (((connection_count) as i32)))) { break '__kf_loop_2; }
                    {
                        j = ((((((i) as i32)).wrapping_add((1 as i32)))) as u8);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((((j) as i32)) < (((connection_count) as i32)))) { break '__kf_loop_3; }
                            if (!(policy_mgr_2_freq_always_on_same_mac(psoc, ((*((((&raw mut (info))) as *mut connection_info)).wrapping_offset((i) as isize))).ch_freq, ((*((((&raw mut (info))) as *mut connection_info)).wrapping_offset((j) as isize))).ch_freq))) {
                                if ((((sta_vdev_id) as i32)) == (((((*((((&raw mut (info))) as *mut connection_info)).wrapping_offset((i) as isize))).vdev_id) as i32))) {
                                    (*(ch_freq)) = ((*((((&raw mut (info))) as *mut connection_info)).wrapping_offset((j) as isize))).ch_freq;
                                    return ((1 as i32)) != 0;
                                } else {
                                    if ((((sta_vdev_id) as i32)) == (((((*((((&raw mut (info))) as *mut connection_info)).wrapping_offset((j) as isize))).vdev_id) as i32))) {
                                        (*(ch_freq)) = ((*((((&raw mut (info))) as *mut connection_info)).wrapping_offset((i) as isize))).ch_freq;
                                        return ((1 as i32)) != 0;
                                    }
                                }
                            }
                        }
                    }
                }
            }
            return ((0 as i32)) != 0;
        },
        _ => '__kf_sw_1: {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"TDLS off channel not allowed on > 3 port conc\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
    }
    return ((0 as i32)) != 0;
}

