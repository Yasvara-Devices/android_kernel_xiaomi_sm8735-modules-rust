// ===========================================================================
// LAYER 1: Module Core Logic — wlan_dlm_core
// Source: qcom/opensource/wlan/qcacld-3.0/components/denylist_mgr/core/src/wlan_dlm_core.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 40
unsafe extern "C" fn dlm_update_ap_info(mut dlm_entry: *mut dlm_reject_ap, mut cfg: *mut dlm_config, mut scan_entry: *mut scan_cache_entry) {
    let mut cur_timestamp: u64 = qdf_mc_timer_get_system_time();
    let mut entry_add_time: u64 = (0 as u64);
    let mut update_done: bool = ((0 as i32)) != 0;
    let mut old_reject_ap_type: u8 = (*(dlm_entry)).reject_ap_type;
    if (dlm_reject_ap::__bf_get_userspace_avoidlist(((dlm_entry) as *const dlm_reject_ap))) != 0 {
        entry_add_time = ((*(dlm_entry)).ap_timestamp).userspace_avoid_timestamp;
        if ((((cur_timestamp).wrapping_sub(entry_add_time))) >= ((((((*(cfg)).avoid_list_exipry_time).wrapping_mul((((1000 as i32)) as u64)))).wrapping_mul((((60 as i32)) as u64))))) {
            dlm_reject_ap::__bf_set_userspace_avoidlist(((dlm_entry) as *mut dlm_reject_ap), (0 as u8));
            dlm_reject_ap::__bf_set_avoid_userspace(((dlm_entry) as *mut dlm_reject_ap), (0 as u32));
            dlm_reject_ap::__bf_set_driver_monitorlist(((dlm_entry) as *mut dlm_reject_ap), (((1 as i32)) as u8));
            ((*(dlm_entry)).ap_timestamp).driver_monitor_timestamp = cur_timestamp;
            __qdf_trace_noop((((109 as i32)) as u32), ((b"Userspace avoid list timer expired, moved to monitor list\0".as_ptr()) as *const u8));
            update_done = ((1 as i32)) != 0;
        }
    }
    if (dlm_reject_ap::__bf_get_driver_avoidlist(((dlm_entry) as *const dlm_reject_ap))) != 0 {
        entry_add_time = ((*(dlm_entry)).ap_timestamp).driver_avoid_timestamp;
        if ((((cur_timestamp).wrapping_sub(entry_add_time))) >= ((((((*(cfg)).avoid_list_exipry_time).wrapping_mul((((1000 as i32)) as u64)))).wrapping_mul((((60 as i32)) as u64))))) {
            dlm_reject_ap::__bf_set_driver_avoidlist(((dlm_entry) as *mut dlm_reject_ap), (0 as u8));
            dlm_reject_ap::__bf_set_nud_fail(((dlm_entry) as *mut dlm_reject_ap), (0 as u32));
            dlm_reject_ap::__bf_set_sta_kickout(((dlm_entry) as *mut dlm_reject_ap), (0 as u32));
            dlm_reject_ap::__bf_set_ho_fail(((dlm_entry) as *mut dlm_reject_ap), (0 as u32));
            dlm_reject_ap::__bf_set_driver_monitorlist(((dlm_entry) as *mut dlm_reject_ap), (((1 as i32)) as u8));
            ((*(dlm_entry)).ap_timestamp).driver_monitor_timestamp = cur_timestamp;
            __qdf_trace_noop((((109 as i32)) as u32), ((b"Driver avoid list timer expired, moved to monitor list\0".as_ptr()) as *const u8));
            update_done = ((1 as i32)) != 0;
        }
    }
    if (dlm_reject_ap::__bf_get_driver_denylist(((dlm_entry) as *const dlm_reject_ap))) != 0 {
        entry_add_time = ((*(dlm_entry)).ap_timestamp).driver_denylist_timestamp;
        if ((((cur_timestamp).wrapping_sub(entry_add_time))) >= ((((((*(cfg)).deny_list_exipry_time).wrapping_mul((((1000 as i32)) as u64)))).wrapping_mul((((60 as i32)) as u64))))) {
            dlm_reject_ap::__bf_set_driver_denylist(((dlm_entry) as *mut dlm_reject_ap), (0 as u8));
            dlm_reject_ap::__bf_set_driver_monitorlist(((dlm_entry) as *mut dlm_reject_ap), (((1 as i32)) as u8));
            dlm_reject_ap::__bf_set_nud_fail(((dlm_entry) as *mut dlm_reject_ap), (0 as u32));
            dlm_reject_ap::__bf_set_sta_kickout(((dlm_entry) as *mut dlm_reject_ap), (0 as u32));
            dlm_reject_ap::__bf_set_ho_fail(((dlm_entry) as *mut dlm_reject_ap), (0 as u32));
            ((*(dlm_entry)).ap_timestamp).driver_monitor_timestamp = cur_timestamp;
            __qdf_trace_noop((((109 as i32)) as u32), ((b"Driver denylist timer expired, moved to monitor list\0".as_ptr()) as *const u8));
            update_done = ((1 as i32)) != 0;
        }
    }
    if (dlm_reject_ap::__bf_get_rssi_reject_list(((dlm_entry) as *const dlm_reject_ap))) != 0 {
        let mut entry_age: u64 = ((cur_timestamp).wrapping_sub(((*(dlm_entry)).ap_timestamp).rssi_reject_timestamp));
        if (((((((*(dlm_entry)).rssi_reject_params).retry_delay) != 0) && (((entry_age) >= (((((*(dlm_entry)).rssi_reject_params).retry_delay) as u64)))))) || (((!(scan_entry).is_null()) && ((((((*(scan_entry)).rssi_raw) as i32)) >= (((((*(dlm_entry)).rssi_reject_params).expected_rssi) as i32))))))) {
            dlm_reject_ap::__bf_set_poor_rssi(((dlm_entry) as *mut dlm_reject_ap), (0 as u32));
            dlm_reject_ap::__bf_set_oce_assoc_reject(((dlm_entry) as *mut dlm_reject_ap), (0 as u32));
            dlm_reject_ap::__bf_set_btm_bss_termination(((dlm_entry) as *mut dlm_reject_ap), (0 as u32));
            dlm_reject_ap::__bf_set_btm_disassoc_imminent(((dlm_entry) as *mut dlm_reject_ap), (0 as u32));
            dlm_reject_ap::__bf_set_btm_mbo_retry(((dlm_entry) as *mut dlm_reject_ap), (0 as u32));
            dlm_reject_ap::__bf_set_no_more_stas(((dlm_entry) as *mut dlm_reject_ap), (0 as u32));
            dlm_reject_ap::__bf_set_reassoc_rssi_reject(((dlm_entry) as *mut dlm_reject_ap), (0 as u32));
            dlm_reject_ap::__bf_set_rssi_reject_list(((dlm_entry) as *mut dlm_reject_ap), (0 as u8));
            __qdf_trace_noop((((109 as i32)) as u32), ((b"Remove BSSID from rssi reject expected RSSI = %d, current RSSI = %d, retry delay required = %d ms, delay = %lu ms\0".as_ptr()) as *const u8), ((((*(dlm_entry)).rssi_reject_params).expected_rssi) as i32), (if !(scan_entry).is_null() { (((*(scan_entry)).rssi_raw) as i32) } else { (0 as i32) }), ((*(dlm_entry)).rssi_reject_params).retry_delay, entry_age);
            update_done = ((1 as i32)) != 0;
        }
    }
    if (!(update_done)) {
        return;
    }
    __qdf_trace_noop((((109 as i32)) as u32), ((b"%pM Old %d Updated reject ap type = %x\0".as_ptr()) as *const u8), (((&raw mut ((*(dlm_entry)).bssid).bytes)) as *mut u8), ((old_reject_ap_type) as i32), (((*(dlm_entry)).reject_ap_type) as i32));
}

// source line 171
unsafe extern "C" fn dlm_is_11be_trial_reach_max(mut pdev: *mut wlan_objmgr_pdev, mut entry: *mut scan_cache_entry, mut reject_ap_list: *mut qdf_list_s) -> bool {
    let mut dlm_entry: *mut dlm_reject_ap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dlm_reject_ap);
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut mlo_connection_trial: u8 = (0 as u8);
    if (!(!(((*(entry)).ie_list).multi_link_bv).is_null())) {
        return ((0 as i32)) != 0;
    }
    qdf_list_peek_front(reject_ap_list, (((&raw mut (cur_node))) as *mut *mut list_head));
    '__kf_loop_1: while !(cur_node).is_null() {
        qdf_list_peek_next(reject_ap_list, cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
        dlm_entry = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dlm_reject_ap) };
        if qdf_is_macaddr_equal((((((&raw mut ((*(dlm_entry)).dlm_reject_mlo_ap_info).mld_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), (((((&raw mut ((*(entry)).ml_info).mld_mac_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
            { let __old = mlo_connection_trial; let __nv = __old.wrapping_add(((((((*(dlm_entry)).dlm_reject_mlo_ap_info).tried_link_count) as i32)) as u8)); mlo_connection_trial = __nv; __nv };
            if ((((mlo_connection_trial) as i32)) > (((wlan_dlm_get_max_allowed_11be_failure(pdev)) as i32))) {
                return ((1 as i32)) != 0;
            }
        }
        cur_node = next_node;
        next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    }
    return ((0 as i32)) != 0;
}

// source line 215
unsafe extern "C" fn dlm_is_11be_entry_allowed(mut pdev: *mut wlan_objmgr_pdev, mut entry: *mut scan_cache_entry, mut dlm_entry: *mut dlm_reject_ap, mut reject_ap_list: *mut qdf_list_s) -> bool {
    let mut allowed: bool = false;
    let mut i: i32 = 0 as i32;
    '__lbl_exit: {
        allowed = ((1 as i32)) != 0;
        if (!(!(((*(entry)).ie_list).multi_link_bv).is_null())) {
            return allowed;
        }
        if ((((((*(dlm_entry)).dlm_reject_mlo_ap_info).link_action) as i32)) == ((16 as i32))) {
            __qdf_trace_noop((((109 as i32)) as u32), ((b"%pM with no of links %d, rejected as bssid %pM is not allowed for 11BE\0".as_ptr()) as *const u8), (((&raw mut ((*(entry)).bssid).bytes)) as *mut u8), ((((*(entry)).ml_info).num_links) as i32), (((&raw mut ((*(dlm_entry)).bssid).bytes)) as *mut u8));
            allowed = ((0 as i32)) != 0;
            break '__lbl_exit;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((((*(entry)).ml_info).num_links) as i32)))) { break '__kf_loop_1; }
                if (((((qdf_is_macaddr_equal((((((&raw mut (*(dlm_entry)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), (((((&raw mut ((*((((&raw mut ((*(entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((i) as isize))).link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) != 0) && (((((((*(dlm_entry)).dlm_reject_mlo_ap_info).link_action) as i32)) == ((2 as i32))))) {
                    __qdf_trace_noop((((109 as i32)) as u32), ((b"%pM with no of links %d, rejected as partner link %pM is not allowed for 11BE\0".as_ptr()) as *const u8), (((&raw mut ((*(entry)).bssid).bytes)) as *mut u8), ((((*(entry)).ml_info).num_links) as i32), (((&raw mut ((*(dlm_entry)).bssid).bytes)) as *mut u8));
                    allowed = ((0 as i32)) != 0;
                    break '__lbl_exit;
                }
            }
        }
        if qdf_is_macaddr_equal((((((&raw mut (*(dlm_entry)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), (((((&raw mut (*(entry)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
            if ((((((((*(entry)).ml_info).num_links) as i32)) == ((3 as i32)))) && (((((((*(dlm_entry)).dlm_reject_mlo_ap_info).link_action) as i32)) == ((4 as i32))))) {
                __qdf_trace_noop((((109 as i32)) as u32), ((b"%pM with no of links %d, as 3 link not allowed \0".as_ptr()) as *const u8), (((&raw mut ((*(entry)).bssid).bytes)) as *mut u8), ((((*(entry)).ml_info).num_links) as i32));
                allowed = ((0 as i32)) != 0;
                break '__lbl_exit;
            }
            if ((((((((*(entry)).ml_info).num_links) as i32)) == ((2 as i32)))) && (((((((*(dlm_entry)).dlm_reject_mlo_ap_info).link_action) as i32)) == ((8 as i32))))) {
                __qdf_trace_noop((((109 as i32)) as u32), ((b"%pM with no of links %d, as 2 link not allowed \0".as_ptr()) as *const u8), (((&raw mut ((*(entry)).bssid).bytes)) as *mut u8), ((((*(entry)).ml_info).num_links) as i32));
                allowed = ((0 as i32)) != 0;
                break '__lbl_exit;
            }
        }
        if dlm_is_11be_trial_reach_max(pdev, entry, reject_ap_list) {
            __qdf_trace_noop((((109 as i32)) as u32), ((b"%pM MAX trial reach for the MLD %pM\0".as_ptr()) as *const u8), (((&raw mut ((*(dlm_entry)).bssid).bytes)) as *mut u8), (((&raw mut (((*(dlm_entry)).dlm_reject_mlo_ap_info).mld_addr).bytes)) as *mut u8));
            allowed = ((0 as i32)) != 0;
        }
    } // label: exit
    return allowed;
    false
}

// source line 294
unsafe extern "C" fn dlm_is_entry_11be(mut dlm_entry: *mut dlm_reject_ap) -> bool {
    if (!(qdf_is_macaddr_zero((((((&raw mut ((*(dlm_entry)).dlm_reject_mlo_ap_info).mld_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 303
unsafe extern "C" fn dlm_is_11be_action(mut dlm_entry: *mut dlm_reject_ap) -> bool {
    return ((if (((((*(dlm_entry)).dlm_reject_mlo_ap_info).link_action) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
}

// source line 308
unsafe extern "C" fn dlm_is_mld_address_match(mut dlm_entry: *mut dlm_reject_ap, mut entry: *mut scan_cache_entry) -> bool {
    if (!(!(((*(entry)).ie_list).multi_link_bv).is_null())) {
        return ((0 as i32)) != 0;
    }
    __qdf_trace_noop((((109 as i32)) as u32), ((b"dlm entry mld %pM entry mld%pM\0".as_ptr()) as *const u8), (((&raw mut (((*(dlm_entry)).dlm_reject_mlo_ap_info).mld_addr).bytes)) as *mut u8), (((&raw mut (((*(entry)).ml_info).mld_mac_addr).bytes)) as *mut u8));
    if qdf_is_macaddr_equal((((((&raw mut ((*(dlm_entry)).dlm_reject_mlo_ap_info).mld_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), (((((&raw mut ((*(entry)).ml_info).mld_mac_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 353
unsafe extern "C" fn dlm_prune_old_entries_and_get_action(mut pdev: *mut wlan_objmgr_pdev, mut dlm_entry: *mut dlm_reject_ap, mut cfg: *mut dlm_config, mut entry: *mut scan_cache_entry, mut reject_ap_list: *mut qdf_list_s) -> u32 {
    dlm_update_ap_info(dlm_entry, cfg, entry);
    if (!(((*(dlm_entry)).reject_ap_type) != 0)) {
        __qdf_trace_noop((((109 as i32)) as u32), ((b"%pM cleared from list\0".as_ptr()) as *const u8), (((&raw mut ((*(dlm_entry)).bssid).bytes)) as *mut u8));
        qdf_list_remove_node(reject_ap_list, (((&raw mut (*(dlm_entry)).node)) as *mut list_head));
        __qdf_mem_free(((dlm_entry) as *mut core::ffi::c_void));
        return (0 as u32);
    }
    if (((((((((((qdf_is_macaddr_equal((((((&raw mut (*(dlm_entry)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), (((((&raw mut (*(entry)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) != 0) && ((((dlm_reject_ap::__bf_get_rssi_reject_list(((dlm_entry) as *const dlm_reject_ap))) as i32)) != 0))) && ((!((dlm_reject_ap::__bf_get_userspace_denylist(((dlm_entry) as *const dlm_reject_ap))) != 0))))) && ((!((dlm_reject_ap::__bf_get_driver_denylist(((dlm_entry) as *const dlm_reject_ap))) != 0))))) && (((((*(dlm_entry)).rssi_reject_params).original_timeout) > ((((255000 as i32)) as u32))))) {
        qdf_trace_msg((((109 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Allow BSSID %pM as the retry delay is greater than %u ms, expected RSSI = %d, current RSSI = %d, retry delay = %u ms original timeout %u time added %lu source %d reason %d\0".as_ptr()) as *const u8), ((b"dlm_prune_old_entries_and_get_action\0".as_ptr()) as *const u8), (((&raw mut ((*(dlm_entry)).bssid).bytes)) as *mut u8), (255000 as i32), ((((*(dlm_entry)).rssi_reject_params).expected_rssi) as i32), (if !(entry).is_null() { (((*(entry)).rssi_raw) as i32) } else { (0 as i32) }), ((*(dlm_entry)).rssi_reject_params).retry_delay, ((*(dlm_entry)).rssi_reject_params).original_timeout, ((*(dlm_entry)).rssi_reject_params).received_time, (*(dlm_entry)).source, (*(dlm_entry)).reject_ap_reason);
        if (((((dlm_reject_ap::__bf_get_userspace_avoidlist(((dlm_entry) as *const dlm_reject_ap))) as i32)) | (((dlm_reject_ap::__bf_get_driver_avoidlist(((dlm_entry) as *const dlm_reject_ap))) as i32)))) != 0 {
            __qdf_trace_noop((((109 as i32)) as u32), ((b"%pM in avoid list, deprioritize it\0".as_ptr()) as *const u8), (((&raw mut ((*(dlm_entry)).bssid).bytes)) as *mut u8));
            return (((3 as i32)) as u32);
        }
        return (0 as u32);
    }
    if (((((((dlm_reject_ap::__bf_get_userspace_denylist(((dlm_entry) as *const dlm_reject_ap))) as i32)) | (((dlm_reject_ap::__bf_get_driver_denylist(((dlm_entry) as *const dlm_reject_ap))) as i32)))) | (((dlm_reject_ap::__bf_get_rssi_reject_list(((dlm_entry) as *const dlm_reject_ap))) as i32)))) != 0 {
        if (((((((dlm_reject_ap::__bf_get_driver_denylist(((dlm_entry) as *const dlm_reject_ap))) as i32)) != 0) && ((((dlm_is_entry_11be(dlm_entry)) as i32)) != 0))) && ((((dlm_is_11be_action(dlm_entry)) as i32)) != 0)) {
            if (!(dlm_is_11be_entry_allowed(pdev, entry, dlm_entry, reject_ap_list))) {
                return (((1 as i32)) as u32);
            } else {
                return (0 as u32);
            }
        }
        if (!(qdf_is_macaddr_equal((((((&raw mut (*(dlm_entry)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), (((((&raw mut (*(entry)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)))) {
            return (0 as u32);
        }
        __qdf_trace_noop((((109 as i32)) as u32), ((b"%pM in deny list, reject ap type %d removing from candidate list\0".as_ptr()) as *const u8), (((&raw mut ((*(entry)).bssid).bytes)) as *mut u8), (((*(dlm_entry)).reject_ap_type) as i32));
        if (((((dlm_reject_ap::__bf_get_userspace_denylist(((dlm_entry) as *const dlm_reject_ap))) as i32)) != 0) || ((((dlm_reject_ap::__bf_get_rssi_reject_list(((dlm_entry) as *const dlm_reject_ap))) as i32)) != 0)) {
            if (((((((((*(dlm_entry)).reject_ap_reason) == ((0 as u32)))) || ((((*(dlm_entry)).reject_ap_reason) == ((((1 as i32)) as u32)))))) || ((((*(dlm_entry)).reject_ap_reason) == ((((2 as i32)) as u32)))))) || ((((*(dlm_entry)).reject_ap_reason) == ((((3 as i32)) as u32))))) {
                return (((1 as i32)) as u32);
            } else {
                return (((2 as i32)) as u32);
            }
        }
        return (((1 as i32)) as u32);
    }
    if (((((dlm_reject_ap::__bf_get_userspace_avoidlist(((dlm_entry) as *const dlm_reject_ap))) as i32)) | (((dlm_reject_ap::__bf_get_driver_avoidlist(((dlm_entry) as *const dlm_reject_ap))) as i32)))) != 0 {
        if (((((((dlm_reject_ap::__bf_get_driver_avoidlist(((dlm_entry) as *const dlm_reject_ap))) as i32)) != 0) && ((((dlm_is_entry_11be(dlm_entry)) as i32)) != 0))) && ((((dlm_is_11be_action(dlm_entry)) as i32)) != 0)) {
            if (!(dlm_is_11be_entry_allowed(pdev, entry, dlm_entry, reject_ap_list))) {
                return (((3 as i32)) as u32);
            } else {
                return (0 as u32);
            }
        }
        if (!(qdf_is_macaddr_equal((((((&raw mut (*(dlm_entry)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), (((((&raw mut (*(entry)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)))) {
            return (0 as u32);
        }
        __qdf_trace_noop((((109 as i32)) as u32), ((b"%pM in avoid list, reject ap type %d removing from candidate list\0".as_ptr()) as *const u8), (((&raw mut ((*(entry)).bssid).bytes)) as *mut u8), (((*(dlm_entry)).reject_ap_type) as i32));
        return (((3 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 449
unsafe extern "C" fn dlm_action_on_bssid(mut pdev: *mut wlan_objmgr_pdev, mut entry: *mut scan_cache_entry) -> u32 {
    let mut dlm_ctx: *mut dlm_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dlm_pdev_priv_obj);
    let mut dlm_psoc_obj: *mut dlm_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dlm_psoc_priv_obj);
    let mut cfg: *mut dlm_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dlm_config);
    let mut dlm_entry: *mut dlm_reject_ap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dlm_reject_ap);
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut status: u32 = 0 as u32;
    let mut action: u32 = (0 as u32);
    dlm_ctx = dlm_get_pdev_obj(pdev);
    dlm_psoc_obj = dlm_get_psoc_obj(wlan_pdev_get_psoc(pdev));
    if (((!(!(dlm_ctx).is_null()))) || ((!(!(dlm_psoc_obj).is_null())))) {
        qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dlm_ctx or dlm_psoc_obj is NULL\0".as_ptr()) as *const u8), ((b"dlm_action_on_bssid\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    status = qdf_mutex_acquire((((&raw mut (*(dlm_ctx)).reject_ap_list_lock)) as *mut qdf_lock_s));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to acquire reject_ap_list_lock\0".as_ptr()) as *const u8), ((b"dlm_action_on_bssid\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    cfg = (((&raw mut (*(dlm_psoc_obj)).dlm_cfg)) as *mut dlm_config);
    qdf_list_peek_front((((&raw mut (*(dlm_ctx)).reject_ap_list)) as *mut qdf_list_s), (((&raw mut (cur_node))) as *mut *mut list_head));
    '__kf_loop_1: while !(cur_node).is_null() {
        qdf_list_peek_next((((&raw mut (*(dlm_ctx)).reject_ap_list)) as *mut qdf_list_s), cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
        dlm_entry = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dlm_reject_ap) };
        if (((((qdf_is_macaddr_equal((((((&raw mut (*(dlm_entry)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), (((((&raw mut (*(entry)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) != 0) || ((((dlm_is_mld_address_match(dlm_entry, entry)) as i32)) != 0)) {
            action = dlm_prune_old_entries_and_get_action(pdev, dlm_entry, cfg, entry, (((&raw mut (*(dlm_ctx)).reject_ap_list)) as *mut qdf_list_s));
            qdf_mutex_release((((&raw mut (*(dlm_ctx)).reject_ap_list_lock)) as *mut qdf_lock_s));
            return action;
        }
        cur_node = next_node;
        next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    }
    qdf_mutex_release((((&raw mut (*(dlm_ctx)).reject_ap_list_lock)) as *mut qdf_lock_s));
    return (0 as u32);
}

// source line 500
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_denylist_action_on_bssid(mut pdev: *mut wlan_objmgr_pdev, mut entry: *mut scan_cache_entry) -> u32 {
    return dlm_action_on_bssid(pdev, entry);
}

// source line 507
unsafe extern "C" fn dlm_update_avoidlist_reject_reason(mut entry: *mut dlm_reject_ap, mut reject_reason: u32) {
    dlm_reject_ap::__bf_set_nud_fail(((entry) as *mut dlm_reject_ap), (0 as u32));
    dlm_reject_ap::__bf_set_sta_kickout(((entry) as *mut dlm_reject_ap), (0 as u32));
    dlm_reject_ap::__bf_set_ho_fail(((entry) as *mut dlm_reject_ap), (0 as u32));
    dlm_reject_ap::__bf_set_no_more_stas(((entry) as *mut dlm_reject_ap), (0 as u32));
    dlm_reject_ap::__bf_set_basic_rates_mismatched(((entry) as *mut dlm_reject_ap), (0 as u32));
    dlm_reject_ap::__bf_set_eht_not_supported(((entry) as *mut dlm_reject_ap), (0 as u32));
    dlm_reject_ap::__bf_set_tx_link_denied(((entry) as *mut dlm_reject_ap), (0 as u32));
    dlm_reject_ap::__bf_set_same_address_present_in_ap(((entry) as *mut dlm_reject_ap), (0 as u32));
    dlm_reject_ap::__bf_set_other(((entry) as *mut dlm_reject_ap), (0 as u32));
    match ((reject_reason) as i128) {
        1 => '__kf_sw_1: {
            dlm_reject_ap::__bf_set_nud_fail(((entry) as *mut dlm_reject_ap), (((1 as i32)) as u32));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            dlm_reject_ap::__bf_set_sta_kickout(((entry) as *mut dlm_reject_ap), (((1 as i32)) as u32));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            dlm_reject_ap::__bf_set_ho_fail(((entry) as *mut dlm_reject_ap), (((1 as i32)) as u32));
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            dlm_reject_ap::__bf_set_no_more_stas(((entry) as *mut dlm_reject_ap), (((1 as i32)) as u32));
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            dlm_reject_ap::__bf_set_basic_rates_mismatched(((entry) as *mut dlm_reject_ap), (((1 as i32)) as u32));
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            dlm_reject_ap::__bf_set_other(((entry) as *mut dlm_reject_ap), (((1 as i32)) as u32));
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            dlm_reject_ap::__bf_set_same_address_present_in_ap(((entry) as *mut dlm_reject_ap), (((1 as i32)) as u32));
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            dlm_reject_ap::__bf_set_eht_not_supported(((entry) as *mut dlm_reject_ap), (((1 as i32)) as u32));
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            dlm_reject_ap::__bf_set_tx_link_denied(((entry) as *mut dlm_reject_ap), (((1 as i32)) as u32));
            break '__kf_sw_1;
        },
        19 => '__kf_sw_1: {
            dlm_reject_ap::__bf_set_eapol_timeout(((entry) as *mut dlm_reject_ap), (((1 as i32)) as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid reason passed %d\0".as_ptr()) as *const u8), ((b"dlm_update_avoidlist_reject_reason\0".as_ptr()) as *const u8), reject_reason);
        },
    }
}

// source line 558
unsafe extern "C" fn dlm_update_reject_mlo_info(mut entry: *mut dlm_reject_ap, mut ap_info: *mut reject_ap_info) {
    ((*(entry)).dlm_reject_mlo_ap_info).tried_link_count = ((*(ap_info)).reject_mlo_ap_info).tried_link_count;
    ((*(entry)).dlm_reject_mlo_ap_info).link_action = ((*(ap_info)).reject_mlo_ap_info).link_action;
    qdf_copy_macaddr((((&raw mut ((*(entry)).dlm_reject_mlo_ap_info).mld_addr)) as *mut qdf_mac_addr), (((((&raw mut ((*(ap_info)).reject_mlo_ap_info).mld_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    qdf_mem_copy((((((&raw mut ((*(entry)).dlm_reject_mlo_ap_info).tried_links)) as *mut [u16; 10])) as *mut core::ffi::c_void), (((((&raw mut ((*(ap_info)).reject_mlo_ap_info).tried_links)) as *mut [u32; 10])) as *const core::ffi::c_void), ((((((((*(entry)).dlm_reject_mlo_ap_info).tried_link_count) as u64)).wrapping_mul((2u64)))) as u32));
}

// source line 574
unsafe extern "C" fn dlm_update_reject_mlo_config(mut dlm_entry: *mut dlm_reject_ap, mut reject_list: *mut reject_ap_config_params) {
    qdf_copy_macaddr((((&raw mut ((*(reject_list)).reject_mlo_ap_config_param).mld_addr)) as *mut qdf_mac_addr), (((((&raw mut ((*(dlm_entry)).dlm_reject_mlo_ap_info).mld_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    ((*(reject_list)).reject_mlo_ap_config_param).tried_link_count = ((*(dlm_entry)).dlm_reject_mlo_ap_info).tried_link_count;
    qdf_mem_copy((((((&raw mut ((*(reject_list)).reject_mlo_ap_config_param).tried_links)) as *mut [u32; 10])) as *mut core::ffi::c_void), (((((&raw mut ((*(dlm_entry)).dlm_reject_mlo_ap_info).tried_links)) as *mut [u16; 10])) as *const core::ffi::c_void), ((((((((*(reject_list)).reject_mlo_ap_config_param).tried_link_count) as u64)).wrapping_mul((2u64)))) as u32));
    __qdf_trace_noop((((109 as i32)) as u32), ((b"Added MLO AP%pM to avoid list with tried link count %d\0".as_ptr()) as *const u8), (((&raw mut (((*(reject_list)).reject_mlo_ap_config_param).mld_addr).bytes)) as *mut u8), ((((*(reject_list)).reject_mlo_ap_config_param).tried_link_count) as i32));
}

// source line 604
unsafe extern "C" fn dlm_handle_avoid_list(mut entry: *mut dlm_reject_ap, mut cfg: *mut dlm_config, mut ap_info: *mut reject_ap_info) {
    let mut cur_timestamp: u64 = qdf_mc_timer_get_system_time();
    if (((*(ap_info)).reject_ap_type) == ((0 as u32))) {
        dlm_reject_ap::__bf_set_userspace_avoidlist(((entry) as *mut dlm_reject_ap), (((1 as i32)) as u8));
        dlm_reject_ap::__bf_set_avoid_userspace(((entry) as *mut dlm_reject_ap), (((1 as i32)) as u32));
        ((*(entry)).ap_timestamp).userspace_avoid_timestamp = cur_timestamp;
    } else {
        if (((*(ap_info)).reject_ap_type) == ((((2 as i32)) as u32))) {
            dlm_reject_ap::__bf_set_driver_avoidlist(((entry) as *mut dlm_reject_ap), (((1 as i32)) as u8));
            dlm_update_avoidlist_reject_reason(entry, (*(ap_info)).reject_reason);
            ((*(entry)).ap_timestamp).driver_avoid_timestamp = cur_timestamp;
        } else {
            return;
        }
    }
    dlm_update_reject_mlo_info(entry, ap_info);
    (*(entry)).source = (*(ap_info)).source;
    (*(entry)).bssid = (*(ap_info)).bssid;
    dlm_reject_ap::__bf_set_driver_monitorlist(((entry) as *mut dlm_reject_ap), (0 as u8));
    { let __lp = ((&raw mut (*(entry)).bad_bssid_counter)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    if (((((*(entry)).bad_bssid_counter) as i32)) >= ((((*(cfg)).bad_bssid_counter_thresh) as i32))) {
        if (((*(ap_info)).reject_ap_type) == ((0 as u32))) {
            dlm_reject_ap::__bf_set_userspace_avoidlist(((entry) as *mut dlm_reject_ap), (0 as u8));
        } else {
            if (((*(ap_info)).reject_ap_type) == ((((2 as i32)) as u32))) {
                dlm_reject_ap::__bf_set_driver_avoidlist(((entry) as *mut dlm_reject_ap), (0 as u8));
            }
        }
        dlm_reject_ap::__bf_set_driver_denylist(((entry) as *mut dlm_reject_ap), (((1 as i32)) as u8));
        ((*(entry)).ap_timestamp).driver_denylist_timestamp = cur_timestamp;
        __qdf_trace_noop((((109 as i32)) as u32), ((b"%pM moved to deny list with counter %d\0".as_ptr()) as *const u8), (((&raw mut ((*(entry)).bssid).bytes)) as *mut u8), (((*(entry)).bad_bssid_counter) as i32));
        return;
    }
    __qdf_trace_noop((((109 as i32)) as u32), ((b"Added %pM to avoid list type %d, counter %d reason %d updated reject reason %d source %d\0".as_ptr()) as *const u8), (((&raw mut ((*(entry)).bssid).bytes)) as *mut u8), (*(ap_info)).reject_ap_type, (((*(entry)).bad_bssid_counter) as i32), (*(ap_info)).reject_reason, (*(entry)).reject_ap_reason, (*(entry)).source);
    (*(entry)).connect_timestamp = qdf_mc_timer_get_system_time();
}

// source line 659
unsafe extern "C" fn dlm_handle_denylist(mut entry: *mut dlm_reject_ap, mut ap_info: *mut reject_ap_info) {
    (*(entry)).bssid = (*(ap_info)).bssid;
    dlm_reject_ap::__bf_set_userspace_denylist(((entry) as *mut dlm_reject_ap), (((1 as i32)) as u8));
    ((*(entry)).ap_timestamp).userspace_denylist_timestamp = qdf_mc_timer_get_system_time();
    (*(entry)).source = (((1 as i32)) as u32);
    dlm_reject_ap::__bf_set_denylist_userspace(((entry) as *mut dlm_reject_ap), (((1 as i32)) as u32));
    __qdf_trace_noop((((109 as i32)) as u32), ((b"%pM added to userspace denylist\0".as_ptr()) as *const u8), (((&raw mut ((*(entry)).bssid).bytes)) as *mut u8));
}

// source line 680
unsafe extern "C" fn dlm_update_rssi_reject_reason(mut entry: *mut dlm_reject_ap, mut reject_reason: u32) {
    dlm_reject_ap::__bf_set_poor_rssi(((entry) as *mut dlm_reject_ap), (0 as u32));
    dlm_reject_ap::__bf_set_oce_assoc_reject(((entry) as *mut dlm_reject_ap), (0 as u32));
    dlm_reject_ap::__bf_set_btm_bss_termination(((entry) as *mut dlm_reject_ap), (0 as u32));
    dlm_reject_ap::__bf_set_btm_disassoc_imminent(((entry) as *mut dlm_reject_ap), (0 as u32));
    dlm_reject_ap::__bf_set_btm_mbo_retry(((entry) as *mut dlm_reject_ap), (0 as u32));
    dlm_reject_ap::__bf_set_no_more_stas(((entry) as *mut dlm_reject_ap), (0 as u32));
    dlm_reject_ap::__bf_set_reassoc_rssi_reject(((entry) as *mut dlm_reject_ap), (0 as u32));
    match ((reject_reason) as i128) {
        4 => '__kf_sw_1: {
            dlm_reject_ap::__bf_set_poor_rssi(((entry) as *mut dlm_reject_ap), (((1 as i32)) as u32));
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            dlm_reject_ap::__bf_set_oce_assoc_reject(((entry) as *mut dlm_reject_ap), (((1 as i32)) as u32));
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            dlm_reject_ap::__bf_set_btm_disassoc_imminent(((entry) as *mut dlm_reject_ap), (((1 as i32)) as u32));
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            dlm_reject_ap::__bf_set_btm_bss_termination(((entry) as *mut dlm_reject_ap), (((1 as i32)) as u32));
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            dlm_reject_ap::__bf_set_btm_mbo_retry(((entry) as *mut dlm_reject_ap), (((1 as i32)) as u32));
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            dlm_reject_ap::__bf_set_reassoc_rssi_reject(((entry) as *mut dlm_reject_ap), (((1 as i32)) as u32));
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            dlm_reject_ap::__bf_set_no_more_stas(((entry) as *mut dlm_reject_ap), (((1 as i32)) as u32));
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            dlm_reject_ap::__bf_set_basic_rates_mismatched(((entry) as *mut dlm_reject_ap), (((1 as i32)) as u32));
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            dlm_reject_ap::__bf_set_other(((entry) as *mut dlm_reject_ap), (((1 as i32)) as u32));
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            dlm_reject_ap::__bf_set_same_address_present_in_ap(((entry) as *mut dlm_reject_ap), (((1 as i32)) as u32));
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            dlm_reject_ap::__bf_set_eht_not_supported(((entry) as *mut dlm_reject_ap), (((1 as i32)) as u32));
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            dlm_reject_ap::__bf_set_tx_link_denied(((entry) as *mut dlm_reject_ap), (((1 as i32)) as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid reason passed %d\0".as_ptr()) as *const u8), ((b"dlm_update_rssi_reject_reason\0".as_ptr()) as *const u8), reject_reason);
        },
    }
}

// source line 734
unsafe extern "C" fn dlm_handle_rssi_reject_list(mut entry: *mut dlm_reject_ap, mut ap_info: *mut reject_ap_info) {
    let mut bssid_newly_added: bool = false;
    if (dlm_reject_ap::__bf_get_rssi_reject_list(((entry) as *const dlm_reject_ap))) != 0 {
        bssid_newly_added = ((0 as i32)) != 0;
    } else {
        ((*(entry)).rssi_reject_params).source = (*(ap_info)).source;
        (*(entry)).bssid = (*(ap_info)).bssid;
        dlm_reject_ap::__bf_set_rssi_reject_list(((entry) as *mut dlm_reject_ap), (((1 as i32)) as u8));
        bssid_newly_added = ((1 as i32)) != 0;
    }
    dlm_update_reject_mlo_info(entry, ap_info);
    ((*(entry)).ap_timestamp).rssi_reject_timestamp = qdf_mc_timer_get_system_time();
    (*(entry)).rssi_reject_params = (*(ap_info)).rssi_reject_params;
    dlm_update_rssi_reject_reason(entry, (*(ap_info)).reject_reason);
    qdf_trace_msg((((109 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: %pM %s to rssi reject list, expected RSSI %d retry delay %u source %d original timeout %u received time %lu reject reason %d updated reason %d\0".as_ptr()) as *const u8), ((b"dlm_handle_rssi_reject_list\0".as_ptr()) as *const u8), (((&raw mut ((*(entry)).bssid).bytes)) as *mut u8), (if (((bssid_newly_added) as i32)) != 0 { ((b"ADDED\0".as_ptr()) as *mut u8) } else { ((b"UPDATED\0".as_ptr()) as *mut u8) }), ((((*(entry)).rssi_reject_params).expected_rssi) as i32), ((*(entry)).rssi_reject_params).retry_delay, ((*(entry)).rssi_reject_params).source, ((*(entry)).rssi_reject_params).original_timeout, ((*(entry)).rssi_reject_params).received_time, (*(ap_info)).reject_reason, (*(entry)).reject_ap_reason);
}

// source line 765
unsafe extern "C" fn dlm_modify_entry(mut entry: *mut dlm_reject_ap, mut cfg: *mut dlm_config, mut ap_info: *mut reject_ap_info) {
    match (((*(ap_info)).reject_ap_type) as i128) {
        0 | 2 => '__kf_sw_1: {
            dlm_handle_avoid_list(entry, cfg, ap_info);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            dlm_handle_denylist(entry, ap_info);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            dlm_handle_rssi_reject_list(entry, ap_info);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __qdf_trace_noop((((109 as i32)) as u32), ((b"Invalid input of ap type %d\0".as_ptr()) as *const u8), (*(ap_info)).reject_ap_type);
        },
    }
}

// source line 787
unsafe extern "C" fn dlm_is_bssid_present_only_in_list_type(mut list_type: u32, mut dlm_entry: *mut dlm_reject_ap) -> bool {
    match ((list_type) as i128) {
        0 => '__kf_sw_1: {
            return (((((dlm_reject_ap::__bf_get_userspace_avoidlist(((dlm_entry) as *const dlm_reject_ap))) as i32)) & ((((!((((((((dlm_reject_ap::__bf_get_driver_avoidlist(((dlm_entry) as *const dlm_reject_ap))) as i32)) | (((dlm_reject_ap::__bf_get_driver_monitorlist(((dlm_entry) as *const dlm_reject_ap))) as i32)))) | (((((((dlm_reject_ap::__bf_get_userspace_denylist(((dlm_entry) as *const dlm_reject_ap))) as i32)) | (((dlm_reject_ap::__bf_get_driver_denylist(((dlm_entry) as *const dlm_reject_ap))) as i32)))) | (((dlm_reject_ap::__bf_get_rssi_reject_list(((dlm_entry) as *const dlm_reject_ap))) as i32)))))) != 0))) as i32)))) != 0;
        },
        1 => '__kf_sw_1: {
            return (((((dlm_reject_ap::__bf_get_userspace_denylist(((dlm_entry) as *const dlm_reject_ap))) as i32)) & ((((!((((((((((((dlm_reject_ap::__bf_get_userspace_avoidlist(((dlm_entry) as *const dlm_reject_ap))) as i32)) | (((dlm_reject_ap::__bf_get_driver_avoidlist(((dlm_entry) as *const dlm_reject_ap))) as i32)))) | (((dlm_reject_ap::__bf_get_driver_monitorlist(((dlm_entry) as *const dlm_reject_ap))) as i32)))) | (((dlm_reject_ap::__bf_get_rssi_reject_list(((dlm_entry) as *const dlm_reject_ap))) as i32)))) | (((dlm_reject_ap::__bf_get_driver_denylist(((dlm_entry) as *const dlm_reject_ap))) as i32)))) != 0))) as i32)))) != 0;
        },
        2 => '__kf_sw_1: {
            return (((((dlm_reject_ap::__bf_get_driver_avoidlist(((dlm_entry) as *const dlm_reject_ap))) as i32)) & ((((!((((((((dlm_reject_ap::__bf_get_userspace_avoidlist(((dlm_entry) as *const dlm_reject_ap))) as i32)) | (((dlm_reject_ap::__bf_get_driver_monitorlist(((dlm_entry) as *const dlm_reject_ap))) as i32)))) | (((((((dlm_reject_ap::__bf_get_userspace_denylist(((dlm_entry) as *const dlm_reject_ap))) as i32)) | (((dlm_reject_ap::__bf_get_driver_denylist(((dlm_entry) as *const dlm_reject_ap))) as i32)))) | (((dlm_reject_ap::__bf_get_rssi_reject_list(((dlm_entry) as *const dlm_reject_ap))) as i32)))))) != 0))) as i32)))) != 0;
        },
        3 => '__kf_sw_1: {
            return (((((dlm_reject_ap::__bf_get_driver_denylist(((dlm_entry) as *const dlm_reject_ap))) as i32)) & ((((!((((((((((((dlm_reject_ap::__bf_get_userspace_avoidlist(((dlm_entry) as *const dlm_reject_ap))) as i32)) | (((dlm_reject_ap::__bf_get_driver_avoidlist(((dlm_entry) as *const dlm_reject_ap))) as i32)))) | (((dlm_reject_ap::__bf_get_driver_monitorlist(((dlm_entry) as *const dlm_reject_ap))) as i32)))) | (((dlm_reject_ap::__bf_get_rssi_reject_list(((dlm_entry) as *const dlm_reject_ap))) as i32)))) | (((dlm_reject_ap::__bf_get_userspace_denylist(((dlm_entry) as *const dlm_reject_ap))) as i32)))) != 0))) as i32)))) != 0;
        },
        4 => '__kf_sw_1: {
            return (((((dlm_reject_ap::__bf_get_rssi_reject_list(((dlm_entry) as *const dlm_reject_ap))) as i32)) & ((((!((((((((((((dlm_reject_ap::__bf_get_userspace_avoidlist(((dlm_entry) as *const dlm_reject_ap))) as i32)) | (((dlm_reject_ap::__bf_get_driver_avoidlist(((dlm_entry) as *const dlm_reject_ap))) as i32)))) | (((dlm_reject_ap::__bf_get_driver_monitorlist(((dlm_entry) as *const dlm_reject_ap))) as i32)))) | (((dlm_reject_ap::__bf_get_driver_denylist(((dlm_entry) as *const dlm_reject_ap))) as i32)))) | (((dlm_reject_ap::__bf_get_userspace_denylist(((dlm_entry) as *const dlm_reject_ap))) as i32)))) != 0))) as i32)))) != 0;
        },
        5 => '__kf_sw_1: {
            return (((((dlm_reject_ap::__bf_get_driver_monitorlist(((dlm_entry) as *const dlm_reject_ap))) as i32)) & ((((!((((((((dlm_reject_ap::__bf_get_userspace_avoidlist(((dlm_entry) as *const dlm_reject_ap))) as i32)) | (((dlm_reject_ap::__bf_get_driver_avoidlist(((dlm_entry) as *const dlm_reject_ap))) as i32)))) | (((((((dlm_reject_ap::__bf_get_userspace_denylist(((dlm_entry) as *const dlm_reject_ap))) as i32)) | (((dlm_reject_ap::__bf_get_driver_denylist(((dlm_entry) as *const dlm_reject_ap))) as i32)))) | (((dlm_reject_ap::__bf_get_rssi_reject_list(((dlm_entry) as *const dlm_reject_ap))) as i32)))))) != 0))) as i32)))) != 0;
        },
        _ => '__kf_sw_1: {
            __qdf_trace_noop((((109 as i32)) as u32), ((b"Wrong list type %d passed\0".as_ptr()) as *const u8), list_type);
            return ((0 as i32)) != 0;
        },
    }
    false
}

// source line 810
unsafe extern "C" fn dlm_is_bssid_of_type(mut reject_ap_type: u32, mut dlm_entry: *mut dlm_reject_ap) -> bool {
    match ((reject_ap_type) as i128) {
        0 => '__kf_sw_1: {
            return (dlm_reject_ap::__bf_get_userspace_avoidlist(((dlm_entry) as *const dlm_reject_ap))) != 0;
        },
        1 => '__kf_sw_1: {
            return (dlm_reject_ap::__bf_get_userspace_denylist(((dlm_entry) as *const dlm_reject_ap))) != 0;
        },
        2 => '__kf_sw_1: {
            return (dlm_reject_ap::__bf_get_driver_avoidlist(((dlm_entry) as *const dlm_reject_ap))) != 0;
        },
        3 => '__kf_sw_1: {
            return (dlm_reject_ap::__bf_get_driver_denylist(((dlm_entry) as *const dlm_reject_ap))) != 0;
        },
        4 => '__kf_sw_1: {
            return (dlm_reject_ap::__bf_get_rssi_reject_list(((dlm_entry) as *const dlm_reject_ap))) != 0;
        },
        5 => '__kf_sw_1: {
            return (dlm_reject_ap::__bf_get_driver_monitorlist(((dlm_entry) as *const dlm_reject_ap))) != 0;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Wrong list type %d passed\0".as_ptr()) as *const u8), ((b"dlm_is_bssid_of_type\0".as_ptr()) as *const u8), reject_ap_type);
            return ((0 as i32)) != 0;
        },
    }
    false
}

// source line 833
unsafe extern "C" fn dlm_get_delta_of_bssid(mut list_type: u32, mut dlm_entry: *mut dlm_reject_ap, mut cfg: *mut dlm_config) -> u64 {
    let mut cur_timestamp: u64 = qdf_mc_timer_get_system_time();
    let mut disallowed_time: i32 = 0 as i32;
    match ((list_type) as i128) {
        0 => '__kf_sw_1: {
            return (((((((*(cfg)).avoid_list_exipry_time).wrapping_mul((((1000 as i32)) as u64)))).wrapping_mul((((60 as i32)) as u64)))).wrapping_sub(((cur_timestamp).wrapping_sub(((*(dlm_entry)).ap_timestamp).userspace_avoid_timestamp))));
        },
        1 => '__kf_sw_1: {
            return ((cur_timestamp).wrapping_sub(((*(dlm_entry)).ap_timestamp).userspace_denylist_timestamp));
        },
        2 => '__kf_sw_1: {
            return (((((((*(cfg)).avoid_list_exipry_time).wrapping_mul((((1000 as i32)) as u64)))).wrapping_mul((((60 as i32)) as u64)))).wrapping_sub(((cur_timestamp).wrapping_sub(((*(dlm_entry)).ap_timestamp).driver_avoid_timestamp))));
        },
        3 => '__kf_sw_1: {
            return (((((((*(cfg)).deny_list_exipry_time).wrapping_mul((((1000 as i32)) as u64)))).wrapping_mul((((60 as i32)) as u64)))).wrapping_sub(((cur_timestamp).wrapping_sub(((*(dlm_entry)).ap_timestamp).driver_denylist_timestamp))));
        },
        4 => '__kf_sw_1: {
            if (((*(dlm_entry)).rssi_reject_params).retry_delay) != 0 {
                disallowed_time = ((((((((*(dlm_entry)).rssi_reject_params).retry_delay) as u64)).wrapping_sub(((cur_timestamp).wrapping_sub(((*(dlm_entry)).ap_timestamp).rssi_reject_timestamp))))) as i32);
            } else {
                disallowed_time = (((((((3600000 as i32)) as u64)).wrapping_sub(((cur_timestamp).wrapping_sub(((*(dlm_entry)).ap_timestamp).rssi_reject_timestamp))))) as i32);
            }
            return (((if ((disallowed_time) < ((0 as i32))) { (0 as i32) } else { disallowed_time })) as u64);
        },
        5 => '__kf_sw_1: {
            return ((cur_timestamp).wrapping_sub(((*(dlm_entry)).ap_timestamp).driver_monitor_timestamp));
        },
        _ => '__kf_sw_1: {
            __qdf_trace_noop((((109 as i32)) as u32), ((b"Wrong list type %d passed\0".as_ptr()) as *const u8), list_type);
            return (0 as u64);
        },
    }
    0 as u64
}

// source line 890
unsafe extern "C" fn dlm_is_oldest_entry(mut list_type: u32, mut cur_node_delta: u64, mut oldest_node_delta: u64) -> bool {
    match ((list_type) as i128) {
        4 | 0 | 2 | 3 => '__kf_sw_1: {
            if (((!((oldest_node_delta) != 0))) || (((cur_node_delta) < (oldest_node_delta)))) {
                return ((1 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        1 | 5 => '__kf_sw_1: {
            if ((cur_node_delta) > (oldest_node_delta)) {
                return ((1 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __qdf_trace_noop((((109 as i32)) as u32), ((b"Wrong list type passed %d\0".as_ptr()) as *const u8), list_type);
            return ((0 as i32)) != 0;
        },
    }
    return ((0 as i32)) != 0;
}

// source line 923
unsafe extern "C" fn dlm_try_delete_bssid_in_list(mut reject_ap_list: *mut qdf_list_s, mut list_type: u32, mut cfg: *mut dlm_config) -> u32 {
    let mut dlm_entry: *mut dlm_reject_ap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dlm_reject_ap);
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut oldest_dlm_entry: *mut dlm_reject_ap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dlm_reject_ap);
    let mut oldest_node_delta: u64 = (0 as u64);
    let mut cur_node_delta: u64 = (0 as u64);
    qdf_list_peek_front(reject_ap_list, (((&raw mut (cur_node))) as *mut *mut list_head));
    '__kf_loop_1: while !(cur_node).is_null() {
        qdf_list_peek_next(reject_ap_list, cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
        dlm_entry = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dlm_reject_ap) };
        if dlm_is_bssid_present_only_in_list_type(list_type, dlm_entry) {
            cur_node_delta = dlm_get_delta_of_bssid(list_type, dlm_entry, cfg);
            if dlm_is_oldest_entry(list_type, cur_node_delta, oldest_node_delta) {
                oldest_dlm_entry = dlm_entry;
                oldest_node_delta = cur_node_delta;
            }
        }
        cur_node = next_node;
        next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    }
    if !(oldest_dlm_entry).is_null() {
        __qdf_trace_noop((((109 as i32)) as u32), ((b"Removed %pM, type = %d\0".as_ptr()) as *const u8), (((&raw mut ((*(oldest_dlm_entry)).bssid).bytes)) as *mut u8), list_type);
        qdf_list_remove_node(reject_ap_list, (((&raw mut (*(oldest_dlm_entry)).node)) as *mut list_head));
        __qdf_mem_free(((oldest_dlm_entry) as *mut core::ffi::c_void));
        return (0 as u32);
    }
    return (((16 as i32)) as u32);
}

// source line 972
unsafe extern "C" fn dlm_remove_lowest_delta_entry(mut reject_ap_list: *mut qdf_list_s, mut cfg: *mut dlm_config) -> u32 {
    let mut status: u32 = dlm_try_delete_bssid_in_list(reject_ap_list, (((5 as i32)) as u32), cfg);
    if (((0 as u32)) == (status)) {
        return (0 as u32);
    }
    status = dlm_try_delete_bssid_in_list(reject_ap_list, (((2 as i32)) as u32), cfg);
    if (((0 as u32)) == (status)) {
        return (0 as u32);
    }
    status = dlm_try_delete_bssid_in_list(reject_ap_list, (0 as u32), cfg);
    if (((0 as u32)) == (status)) {
        return (0 as u32);
    }
    status = dlm_try_delete_bssid_in_list(reject_ap_list, (((4 as i32)) as u32), cfg);
    if (((0 as u32)) == (status)) {
        return (0 as u32);
    }
    status = dlm_try_delete_bssid_in_list(reject_ap_list, (((3 as i32)) as u32), cfg);
    if (((0 as u32)) == (status)) {
        return (0 as u32);
    }
    status = dlm_try_delete_bssid_in_list(reject_ap_list, (((1 as i32)) as u32), cfg);
    if (((0 as u32)) == (status)) {
        return (0 as u32);
    }
    __qdf_trace_noop((((109 as i32)) as u32), ((b"Failed to remove AP from denylist manager\0".as_ptr()) as *const u8));
    return (((16 as i32)) as u32);
}

// source line 1025
unsafe extern "C" fn dlm_get_rssi_reject_reason(mut dlm_entry: *mut dlm_reject_ap) -> u32 {
    if (dlm_reject_ap::__bf_get_poor_rssi(((dlm_entry) as *const dlm_reject_ap))) != 0 {
        return (((4 as i32)) as u32);
    } else {
        if (dlm_reject_ap::__bf_get_oce_assoc_reject(((dlm_entry) as *const dlm_reject_ap))) != 0 {
            return (((5 as i32)) as u32);
        } else {
            if (dlm_reject_ap::__bf_get_btm_bss_termination(((dlm_entry) as *const dlm_reject_ap))) != 0 {
                return (((9 as i32)) as u32);
            } else {
                if (dlm_reject_ap::__bf_get_btm_disassoc_imminent(((dlm_entry) as *const dlm_reject_ap))) != 0 {
                    return (((8 as i32)) as u32);
                } else {
                    if (dlm_reject_ap::__bf_get_btm_mbo_retry(((dlm_entry) as *const dlm_reject_ap))) != 0 {
                        return (((10 as i32)) as u32);
                    } else {
                        if (dlm_reject_ap::__bf_get_no_more_stas(((dlm_entry) as *const dlm_reject_ap))) != 0 {
                            return (((12 as i32)) as u32);
                        } else {
                            if (dlm_reject_ap::__bf_get_reassoc_rssi_reject(((dlm_entry) as *const dlm_reject_ap))) != 0 {
                                return (((11 as i32)) as u32);
                            } else {
                                if (dlm_reject_ap::__bf_get_basic_rates_mismatched(((dlm_entry) as *const dlm_reject_ap))) != 0 {
                                    return (((13 as i32)) as u32);
                                } else {
                                    if (dlm_reject_ap::__bf_get_eht_not_supported(((dlm_entry) as *const dlm_reject_ap))) != 0 {
                                        return (((16 as i32)) as u32);
                                    } else {
                                        if (dlm_reject_ap::__bf_get_tx_link_denied(((dlm_entry) as *const dlm_reject_ap))) != 0 {
                                            return (((17 as i32)) as u32);
                                        } else {
                                            if (dlm_reject_ap::__bf_get_same_address_present_in_ap(((dlm_entry) as *const dlm_reject_ap))) != 0 {
                                                return (((15 as i32)) as u32);
                                            } else {
                                                if (dlm_reject_ap::__bf_get_other(((dlm_entry) as *const dlm_reject_ap))) != 0 {
                                                    return (((14 as i32)) as u32);
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    return (0 as u32);
}

// source line 1056
unsafe extern "C" fn dlm_fill_rssi_reject_params(mut dlm_entry: *mut dlm_reject_ap, mut reject_ap_type: u32, mut dlm_reject_list: *mut reject_ap_config_params) {
    if ((reject_ap_type) != ((((4 as i32)) as u32))) {
        return;
    }
    (*(dlm_reject_list)).source = ((*(dlm_entry)).rssi_reject_params).source;
    (*(dlm_reject_list)).original_timeout = ((*(dlm_entry)).rssi_reject_params).original_timeout;
    (*(dlm_reject_list)).received_time = ((*(dlm_entry)).rssi_reject_params).received_time;
    (*(dlm_reject_list)).reject_reason = dlm_get_rssi_reject_reason(dlm_entry);
    __qdf_trace_noop((((109 as i32)) as u32), ((b"%pM source %d original timeout %u received time %lu reject reason %d\0".as_ptr()) as *const u8), (((&raw mut ((*(dlm_entry)).bssid).bytes)) as *mut u8), (*(dlm_reject_list)).source, (*(dlm_reject_list)).original_timeout, (*(dlm_reject_list)).received_time, (*(dlm_reject_list)).reject_reason);
}

// source line 1088
unsafe extern "C" fn dlm_find_reject_type_string(mut reject_ap_type: u32) -> *const u8 {
    match ((reject_ap_type) as i128) {
        0 => '__kf_sw_1: {
            return ((b"USERSPACE_AVOID_TYPE\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"USERSPACE_DENYLIST_TYPE\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"DRIVER_AVOID_TYPE\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"DRIVER_DENYLIST_TYPE\0".as_ptr()) as *const u8);
        },
        4 => '__kf_sw_1: {
            return ((b"DRIVER_RSSI_REJECT_TYPE\0".as_ptr()) as *const u8);
        },
        5 => '__kf_sw_1: {
            return ((b"DRIVER_MONITOR_TYPE\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"REJECT_REASON_UNKNOWN\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 1112
unsafe extern "C" fn dlm_get_reject_ap_type(mut dlm_entry: *mut dlm_reject_ap) -> u32 {
    if (dlm_reject_ap::__bf_get_userspace_avoidlist(((dlm_entry) as *const dlm_reject_ap))) != 0 {
        return (0 as u32);
    }
    if (dlm_reject_ap::__bf_get_userspace_denylist(((dlm_entry) as *const dlm_reject_ap))) != 0 {
        return (((1 as i32)) as u32);
    }
    if (dlm_reject_ap::__bf_get_driver_avoidlist(((dlm_entry) as *const dlm_reject_ap))) != 0 {
        return (((2 as i32)) as u32);
    }
    if (dlm_reject_ap::__bf_get_driver_denylist(((dlm_entry) as *const dlm_reject_ap))) != 0 {
        return (((3 as i32)) as u32);
    }
    if (dlm_reject_ap::__bf_get_rssi_reject_list(((dlm_entry) as *const dlm_reject_ap))) != 0 {
        return (((4 as i32)) as u32);
    }
    if (dlm_reject_ap::__bf_get_driver_monitorlist(((dlm_entry) as *const dlm_reject_ap))) != 0 {
        return (((5 as i32)) as u32);
    }
    return (((6 as i32)) as u32);
}

// source line 1130
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dlm_is_bssid_in_reject_list(mut pdev: *mut wlan_objmgr_pdev, mut bssid: *mut qdf_mac_addr) -> bool {
    let mut dlm_ctx: *mut dlm_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dlm_pdev_priv_obj);
    let mut dlm_psoc_obj: *mut dlm_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dlm_psoc_priv_obj);
    let mut dlm_entry: *mut dlm_reject_ap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dlm_reject_ap);
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut status: u32 = 0 as u32;
    dlm_ctx = dlm_get_pdev_obj(pdev);
    if (!(!(dlm_ctx).is_null())) {
        qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dlm_ctx is NULL\0".as_ptr()) as *const u8), ((b"dlm_is_bssid_in_reject_list\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    dlm_psoc_obj = dlm_get_psoc_obj(wlan_pdev_get_psoc(pdev));
    if (!(!(dlm_psoc_obj).is_null())) {
        qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dlm_ctx or dlm_psoc_obj is NULL\0".as_ptr()) as *const u8), ((b"dlm_is_bssid_in_reject_list\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    status = qdf_mutex_acquire((((&raw mut (*(dlm_ctx)).reject_ap_list_lock)) as *mut qdf_lock_s));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to acquire reject_ap_list_lock\0".as_ptr()) as *const u8), ((b"dlm_is_bssid_in_reject_list\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    qdf_list_peek_front((((&raw mut (*(dlm_ctx)).reject_ap_list)) as *mut qdf_list_s), (((&raw mut (cur_node))) as *mut *mut list_head));
    '__kf_loop_1: while !(cur_node).is_null() {
        qdf_list_peek_next((((&raw mut (*(dlm_ctx)).reject_ap_list)) as *mut qdf_list_s), cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
        dlm_entry = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dlm_reject_ap) };
        dlm_update_ap_info(dlm_entry, (((&raw mut (*(dlm_psoc_obj)).dlm_cfg)) as *mut dlm_config), (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry));
        if (!(((*(dlm_entry)).reject_ap_type) != 0)) {
            __qdf_trace_noop((((109 as i32)) as u32), ((b"%pM cleared from list\0".as_ptr()) as *const u8), (((&raw mut ((*(dlm_entry)).bssid).bytes)) as *mut u8));
            qdf_list_remove_node((((&raw mut (*(dlm_ctx)).reject_ap_list)) as *mut qdf_list_s), (((&raw mut (*(dlm_entry)).node)) as *mut list_head));
            __qdf_mem_free(((dlm_entry) as *mut core::ffi::c_void));
            cur_node = next_node;
            next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
            continue '__kf_loop_1;
        }
        if qdf_is_macaddr_equal((((((&raw mut (*(dlm_entry)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), ((bssid) as *const qdf_mac_addr)) {
            __qdf_trace_noop((((109 as i32)) as u32), ((b"BSSID reject_ap_type 0x%x\0".as_ptr()) as *const u8), (((*(dlm_entry)).reject_ap_type) as i32));
            if (((((((dlm_reject_ap::__bf_get_userspace_denylist(((dlm_entry) as *const dlm_reject_ap))) as i32)) | (((dlm_reject_ap::__bf_get_driver_denylist(((dlm_entry) as *const dlm_reject_ap))) as i32)))) | (((dlm_reject_ap::__bf_get_rssi_reject_list(((dlm_entry) as *const dlm_reject_ap))) as i32)))) != 0 {
                __qdf_trace_noop((((109 as i32)) as u32), ((b"BSSID is present in deny list\0".as_ptr()) as *const u8));
                qdf_mutex_release((((&raw mut (*(dlm_ctx)).reject_ap_list_lock)) as *mut qdf_lock_s));
                return ((1 as i32)) != 0;
            }
            qdf_mutex_release((((&raw mut (*(dlm_ctx)).reject_ap_list_lock)) as *mut qdf_lock_s));
            return ((0 as i32)) != 0;
        }
        cur_node = next_node;
        next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    }
    qdf_mutex_release((((&raw mut (*(dlm_ctx)).reject_ap_list_lock)) as *mut qdf_lock_s));
    return ((0 as i32)) != 0;
}

// source line 1207
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dlm_dump_denylist_bssid(mut pdev: *mut wlan_objmgr_pdev) {
    let mut dlm_entry: *mut dlm_reject_ap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dlm_reject_ap);
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut dlm_ctx: *mut dlm_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dlm_pdev_priv_obj);
    let mut dlm_psoc_obj: *mut dlm_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dlm_psoc_priv_obj);
    let mut reject_duration: u32 = 0 as u32;
    let mut reject_ap_type: u32 = 0 as u32;
    let mut reject_db_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut status: u32 = 0 as u32;
    dlm_ctx = dlm_get_pdev_obj(pdev);
    dlm_psoc_obj = dlm_get_psoc_obj(wlan_pdev_get_psoc(pdev));
    if (((!(!(dlm_ctx).is_null()))) || ((!(!(dlm_psoc_obj).is_null())))) {
        qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dlm_ctx or dlm_psoc_obj is NULL\0".as_ptr()) as *const u8), ((b"dlm_dump_denylist_bssid\0".as_ptr()) as *const u8));
        return;
    }
    status = qdf_mutex_acquire((((&raw mut (*(dlm_ctx)).reject_ap_list_lock)) as *mut qdf_lock_s));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to acquire reject_ap_list_lock\0".as_ptr()) as *const u8), ((b"dlm_dump_denylist_bssid\0".as_ptr()) as *const u8));
        return;
    }
    reject_db_list = (((&raw mut (*(dlm_ctx)).reject_ap_list)) as *mut qdf_list_s);
    qdf_list_peek_front(reject_db_list, (((&raw mut (cur_node))) as *mut *mut list_head));
    '__kf_loop_1: while !(cur_node).is_null() {
        qdf_list_peek_next(reject_db_list, cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
        dlm_entry = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dlm_reject_ap) };
        reject_ap_type = dlm_get_reject_ap_type(dlm_entry);
        reject_duration = ((dlm_get_delta_of_bssid(reject_ap_type, dlm_entry, (((&raw mut (*(dlm_psoc_obj)).dlm_cfg)) as *mut dlm_config))) as u32);
        __qdf_trace_noop((((109 as i32)) as u32), ((b"DENYLIST BSSID %pM type %s retry delay %dms expected RSSI %d reject reason %d rejection source %d\0".as_ptr()) as *const u8), (((&raw mut ((*(dlm_entry)).bssid).bytes)) as *mut u8), dlm_find_reject_type_string(reject_ap_type), reject_duration, ((((*(dlm_entry)).rssi_reject_params).expected_rssi) as i32), (*(dlm_entry)).reject_ap_reason, ((*(dlm_entry)).rssi_reject_params).source);
        cur_node = next_node;
        next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    }
    qdf_mutex_release((((&raw mut (*(dlm_ctx)).reject_ap_list_lock)) as *mut qdf_lock_s));
}

// source line 1261
unsafe extern "C" fn dlm_get_reject_ap_reason(mut dlm_entry: *mut dlm_reject_ap) -> u32 {
    if (dlm_reject_ap::__bf_get_no_more_stas(((dlm_entry) as *const dlm_reject_ap))) != 0 {
        return (((12 as i32)) as u32);
    } else {
        if (dlm_reject_ap::__bf_get_basic_rates_mismatched(((dlm_entry) as *const dlm_reject_ap))) != 0 {
            return (((13 as i32)) as u32);
        } else {
            if (dlm_reject_ap::__bf_get_eht_not_supported(((dlm_entry) as *const dlm_reject_ap))) != 0 {
                return (((16 as i32)) as u32);
            } else {
                if (dlm_reject_ap::__bf_get_tx_link_denied(((dlm_entry) as *const dlm_reject_ap))) != 0 {
                    return (((17 as i32)) as u32);
                } else {
                    if (dlm_reject_ap::__bf_get_same_address_present_in_ap(((dlm_entry) as *const dlm_reject_ap))) != 0 {
                        return (((15 as i32)) as u32);
                    } else {
                        if (dlm_reject_ap::__bf_get_eapol_timeout(((dlm_entry) as *const dlm_reject_ap))) != 0 {
                            return (((19 as i32)) as u32);
                        } else {
                            if (dlm_reject_ap::__bf_get_other(((dlm_entry) as *const dlm_reject_ap))) != 0 {
                                return (((14 as i32)) as u32);
                            }
                        }
                    }
                }
            }
        }
    }
    return (((14 as i32)) as u32);
}

// source line 1281
unsafe extern "C" fn dlm_fill_reject_list(mut reject_db_list: *mut qdf_list_s, mut reject_list: *mut reject_ap_config_params, mut num_of_reject_bssid: *mut u8, mut reject_ap_type: u32, mut max_bssid_to_be_filled: u8, mut cfg: *mut dlm_config) {
    let mut dlm_entry: *mut dlm_reject_ap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dlm_reject_ap);
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    qdf_list_peek_front(reject_db_list, (((&raw mut (cur_node))) as *mut *mut list_head));
    '__kf_loop_1: while !(cur_node).is_null() {
        if (((((*(num_of_reject_bssid))) as i32)) == (((max_bssid_to_be_filled) as i32))) {
            __qdf_trace_noop((((109 as i32)) as u32), ((b"Max size reached in list, reject_ap_type %d\0".as_ptr()) as *const u8), reject_ap_type);
            return;
        }
        qdf_list_peek_next(reject_db_list, cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
        dlm_entry = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dlm_reject_ap) };
        dlm_update_ap_info(dlm_entry, cfg, (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry));
        if (!(((*(dlm_entry)).reject_ap_type) != 0)) {
            __qdf_trace_noop((((109 as i32)) as u32), ((b"%pM cleared from list\0".as_ptr()) as *const u8), (((&raw mut ((*(dlm_entry)).bssid).bytes)) as *mut u8));
            qdf_list_remove_node(reject_db_list, (((&raw mut (*(dlm_entry)).node)) as *mut list_head));
            __qdf_mem_free(((dlm_entry) as *mut core::ffi::c_void));
            cur_node = next_node;
            next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
            continue '__kf_loop_1;
        }
        if dlm_is_bssid_of_type(reject_ap_type, dlm_entry) {
            let mut dlm_reject_list: *mut reject_ap_config_params = ((((reject_list).wrapping_offset(((*(num_of_reject_bssid))) as isize))) as *mut reject_ap_config_params);
            (*(dlm_reject_list)).expected_rssi = ((((*(dlm_entry)).rssi_reject_params).expected_rssi) as i32);
            (*(dlm_reject_list)).reject_duration = ((dlm_get_delta_of_bssid(reject_ap_type, dlm_entry, cfg)) as u32);
            dlm_fill_rssi_reject_params(dlm_entry, reject_ap_type, dlm_reject_list);
            (*(dlm_reject_list)).reject_ap_type = reject_ap_type;
            (*(dlm_reject_list)).bssid = (*(dlm_entry)).bssid;
            (*(dlm_reject_list)).reject_reason = dlm_get_reject_ap_reason(dlm_entry);
            { let __lp = (num_of_reject_bssid) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            dlm_update_reject_mlo_config(dlm_entry, dlm_reject_list);
            __qdf_trace_noop((((109 as i32)) as u32), ((b"Adding BSSID %pM of type %d retry delay %d expected RSSI %d, entries added = %d reject reason %d\0".as_ptr()) as *const u8), (((&raw mut ((*(dlm_entry)).bssid).bytes)) as *mut u8), reject_ap_type, ((*(reject_list).wrapping_offset(((((((*(num_of_reject_bssid))) as i32)).wrapping_sub((1 as i32)))) as isize))).reject_duration, ((((*(dlm_entry)).rssi_reject_params).expected_rssi) as i32), (((*(num_of_reject_bssid))) as i32), (*(dlm_entry)).reject_ap_reason);
            dlm_update_reject_mlo_config(dlm_entry, dlm_reject_list);
        }
        cur_node = next_node;
        next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    }
}

// source line 1349
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dlm_update_reject_ap_list_to_fw(mut psoc: *mut wlan_objmgr_psoc) {
    let mut cfg: *mut dlm_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dlm_config);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut dlm_ctx: *mut dlm_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dlm_pdev_priv_obj);
    let mut dlm_psoc_obj: *mut dlm_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dlm_psoc_priv_obj);
    let mut status: u32 = 0 as u32;
    '__lbl_end: {
        dlm_psoc_obj = dlm_get_psoc_obj(psoc);
        if (!(!(dlm_psoc_obj).is_null())) {
            qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DLM psoc obj NULL\0".as_ptr()) as *const u8), ((b"dlm_update_reject_ap_list_to_fw\0".as_ptr()) as *const u8));
            return;
        }
        pdev = wlan_objmgr_get_pdev_by_id(psoc, (*(dlm_psoc_obj)).pdev_id, (((77 as i32)) as u32));
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev obj NULL\0".as_ptr()) as *const u8), ((b"dlm_update_reject_ap_list_to_fw\0".as_ptr()) as *const u8));
            return;
        }
        dlm_ctx = dlm_get_pdev_obj(pdev);
        if (!(!(dlm_ctx).is_null())) {
            qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DLM pdev obj NULL\0".as_ptr()) as *const u8), ((b"dlm_update_reject_ap_list_to_fw\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        status = qdf_mutex_acquire((((&raw mut (*(dlm_ctx)).reject_ap_list_lock)) as *mut qdf_lock_s));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to acquire reject_ap_list_lock\0".as_ptr()) as *const u8), ((b"dlm_update_reject_ap_list_to_fw\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        cfg = (((&raw mut (*(dlm_psoc_obj)).dlm_cfg)) as *mut dlm_config);
        dlm_send_reject_ap_list_to_fw(pdev, (((&raw mut (*(dlm_ctx)).reject_ap_list)) as *mut qdf_list_s), cfg);
        qdf_mutex_release((((&raw mut (*(dlm_ctx)).reject_ap_list_lock)) as *mut qdf_lock_s));
    } // label: end
    wlan_objmgr_pdev_release_ref(pdev, (((77 as i32)) as u32));
}

// source line 1390
unsafe extern "C" fn dlm_store_pdevid_in_dlm_psocpriv(mut pdev: *mut wlan_objmgr_pdev) {
    let mut dlm_psoc_obj: *mut dlm_psoc_priv_obj = dlm_get_psoc_obj(wlan_pdev_get_psoc(pdev));
    if (!(!(dlm_psoc_obj).is_null())) {
        qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DLM psoc obj NULL\0".as_ptr()) as *const u8), ((b"dlm_store_pdevid_in_dlm_psocpriv\0".as_ptr()) as *const u8));
        return;
    }
    (*(dlm_psoc_obj)).pdev_id = ((*(pdev)).pdev_objmgr).wlan_pdev_id;
}

// source line 1405
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dlm_send_reject_ap_list_to_fw(mut pdev: *mut wlan_objmgr_pdev, mut reject_db_list: *mut qdf_list_s, mut cfg: *mut dlm_config) {
    let mut status: u32 = 0 as u32;
    let mut is_dlm_suspended: bool = false;
    let mut reject_params: reject_ap_params = { let mut __init: reject_ap_params = core::mem::zeroed();
__init.num_of_reject_bssid = (0 as u8);
__init };
    ucfg_dlm_psoc_get_suspended(wlan_pdev_get_psoc(pdev), (((&raw mut (is_dlm_suspended))) as *mut bool));
    if is_dlm_suspended {
        dlm_store_pdevid_in_dlm_psocpriv(pdev);
        __qdf_trace_noop((((109 as i32)) as u32), ((b"Failed to send reject AP list to FW as DLM is suspended\0".as_ptr()) as *const u8));
        return;
    }
    (reject_params).bssid_list = ((__qdf_mem_malloc((2112 as u64), ((b"dlm_send_reject_ap_list_to_fw\0".as_ptr()) as *const u8), (((1423 as i32)) as u32))) as *mut reject_ap_config_params);
    if (!(!((reject_params).bssid_list).is_null())) {
        return;
    }
    dlm_fill_reject_list(reject_db_list, (reject_params).bssid_list, (((&raw mut (reject_params).num_of_reject_bssid)) as *mut u8), (((1 as i32)) as u32), (((22 as i32)) as u8), cfg);
    dlm_fill_reject_list(reject_db_list, (reject_params).bssid_list, (((&raw mut (reject_params).num_of_reject_bssid)) as *mut u8), (((3 as i32)) as u32), (((22 as i32)) as u8), cfg);
    dlm_fill_reject_list(reject_db_list, (reject_params).bssid_list, (((&raw mut (reject_params).num_of_reject_bssid)) as *mut u8), (((4 as i32)) as u32), (((22 as i32)) as u8), cfg);
    dlm_fill_reject_list(reject_db_list, (reject_params).bssid_list, (((&raw mut (reject_params).num_of_reject_bssid)) as *mut u8), (0 as u32), (((22 as i32)) as u8), cfg);
    dlm_fill_reject_list(reject_db_list, (reject_params).bssid_list, (((&raw mut (reject_params).num_of_reject_bssid)) as *mut u8), (((2 as i32)) as u32), (((22 as i32)) as u8), cfg);
    status = tgt_dlm_send_reject_list_to_fw(pdev, (((&raw mut (reject_params))) as *mut reject_ap_params));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to send the reject Ap list to FW\0".as_ptr()) as *const u8), ((b"dlm_send_reject_ap_list_to_fw\0".as_ptr()) as *const u8));
    }
    __qdf_mem_free((((reject_params).bssid_list) as *mut core::ffi::c_void));
}

// source line 1459
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dlm_add_bssid_to_reject_list(mut pdev: *mut wlan_objmgr_pdev, mut ap_info: *mut reject_ap_info) -> u32 {
    let mut dlm_ctx: *mut dlm_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dlm_pdev_priv_obj);
    let mut dlm_psoc_obj: *mut dlm_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dlm_psoc_priv_obj);
    let mut cfg: *mut dlm_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dlm_config);
    let mut dlm_entry: *mut dlm_reject_ap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dlm_reject_ap);
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut status: u32 = 0 as u32;
    '__lbl_end: {
        cur_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
        next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
        dlm_ctx = dlm_get_pdev_obj(pdev);
        dlm_psoc_obj = dlm_get_psoc_obj(wlan_pdev_get_psoc(pdev));
        if (((!(!(dlm_ctx).is_null()))) || ((!(!(dlm_psoc_obj).is_null())))) {
            qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dlm_ctx or dlm_psoc_obj is NULL\0".as_ptr()) as *const u8), ((b"dlm_add_bssid_to_reject_list\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        if (((((qdf_is_macaddr_zero((((((&raw mut (*(ap_info)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) != 0) || ((((qdf_is_macaddr_group((((&raw mut (*(ap_info)).bssid)) as *mut qdf_mac_addr))) as i32)) != 0)) {
            qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Zero/Broadcast BSSID received, entry not added\0".as_ptr()) as *const u8), ((b"dlm_add_bssid_to_reject_list\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        status = qdf_mutex_acquire((((&raw mut (*(dlm_ctx)).reject_ap_list_lock)) as *mut qdf_lock_s));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to acquire reject_ap_list_lock\0".as_ptr()) as *const u8), ((b"dlm_add_bssid_to_reject_list\0".as_ptr()) as *const u8));
            return status;
        }
        cfg = (((&raw mut (*(dlm_psoc_obj)).dlm_cfg)) as *mut dlm_config);
        qdf_list_peek_front((((&raw mut (*(dlm_ctx)).reject_ap_list)) as *mut qdf_list_s), (((&raw mut (cur_node))) as *mut *mut list_head));
        '__kf_loop_1: while !(cur_node).is_null() {
            qdf_list_peek_next((((&raw mut (*(dlm_ctx)).reject_ap_list)) as *mut qdf_list_s), cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
            dlm_entry = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dlm_reject_ap) };
            dlm_update_ap_info(dlm_entry, cfg, (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry));
            if (!(((*(dlm_entry)).reject_ap_type) != 0)) {
                __qdf_trace_noop((((109 as i32)) as u32), ((b"%pM cleared from list\0".as_ptr()) as *const u8), (((&raw mut ((*(dlm_entry)).bssid).bytes)) as *mut u8));
                qdf_list_remove_node((((&raw mut (*(dlm_ctx)).reject_ap_list)) as *mut qdf_list_s), (((&raw mut (*(dlm_entry)).node)) as *mut list_head));
                __qdf_mem_free(((dlm_entry) as *mut core::ffi::c_void));
                cur_node = next_node;
                next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                continue '__kf_loop_1;
            }
            if qdf_is_macaddr_equal((((((&raw mut (*(dlm_entry)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), (((((&raw mut (*(ap_info)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                dlm_modify_entry(dlm_entry, cfg, ap_info);
                break '__lbl_end;
            }
            cur_node = next_node;
            next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
        }
        if ((qdf_list_size((((&raw mut (*(dlm_ctx)).reject_ap_list)) as *mut qdf_list_s))) == ((((22 as i32)) as u32))) {
            status = dlm_remove_lowest_delta_entry((((&raw mut (*(dlm_ctx)).reject_ap_list)) as *mut qdf_list_s), cfg);
            if (((0 as u32)) != (status)) {
                qdf_mutex_release((((&raw mut (*(dlm_ctx)).reject_ap_list_lock)) as *mut qdf_lock_s));
                return status;
            }
        }
        dlm_entry = ((__qdf_mem_malloc((160u64), ((b"dlm_add_bssid_to_reject_list\0".as_ptr()) as *const u8), (((1534 as i32)) as u32))) as *mut dlm_reject_ap);
        if (!(!(dlm_entry).is_null())) {
            qdf_mutex_release((((&raw mut (*(dlm_ctx)).reject_ap_list_lock)) as *mut qdf_lock_s));
            return (((16 as i32)) as u32);
        }
        qdf_list_insert_back((((&raw mut (*(dlm_ctx)).reject_ap_list)) as *mut qdf_list_s), (((&raw mut (*(dlm_entry)).node)) as *mut list_head));
        dlm_modify_entry(dlm_entry, cfg, ap_info);
    } // label: end
    dlm_send_reject_ap_list_to_fw(pdev, (((&raw mut (*(dlm_ctx)).reject_ap_list)) as *mut qdf_list_s), cfg);
    qdf_mutex_release((((&raw mut (*(dlm_ctx)).reject_ap_list_lock)) as *mut qdf_lock_s));
    return (0 as u32);
    0 as u32
}

// source line 1551
unsafe extern "C" fn dlm_clear_userspace_denylist_info(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut dlm_ctx: *mut dlm_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dlm_pdev_priv_obj);
    let mut dlm_entry: *mut dlm_reject_ap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dlm_reject_ap);
    let mut status: u32 = 0 as u32;
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    dlm_ctx = dlm_get_pdev_obj(pdev);
    if (!(!(dlm_ctx).is_null())) {
        qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dlm_ctx is NULL\0".as_ptr()) as *const u8), ((b"dlm_clear_userspace_denylist_info\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = qdf_mutex_acquire((((&raw mut (*(dlm_ctx)).reject_ap_list_lock)) as *mut qdf_lock_s));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to acquire reject_ap_list_lock\0".as_ptr()) as *const u8), ((b"dlm_clear_userspace_denylist_info\0".as_ptr()) as *const u8));
        return (((1 as i32)) as u32);
    }
    qdf_list_peek_front((((&raw mut (*(dlm_ctx)).reject_ap_list)) as *mut qdf_list_s), (((&raw mut (cur_node))) as *mut *mut list_head));
    '__kf_loop_1: while !(cur_node).is_null() {
        qdf_list_peek_next((((&raw mut (*(dlm_ctx)).reject_ap_list)) as *mut qdf_list_s), cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
        dlm_entry = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dlm_reject_ap) };
        if (((((dlm_reject_ap::__bf_get_userspace_denylist(((dlm_entry) as *const dlm_reject_ap))) as i32)) & ((((!((((((((((((dlm_reject_ap::__bf_get_userspace_avoidlist(((dlm_entry) as *const dlm_reject_ap))) as i32)) | (((dlm_reject_ap::__bf_get_driver_avoidlist(((dlm_entry) as *const dlm_reject_ap))) as i32)))) | (((dlm_reject_ap::__bf_get_driver_monitorlist(((dlm_entry) as *const dlm_reject_ap))) as i32)))) | (((dlm_reject_ap::__bf_get_rssi_reject_list(((dlm_entry) as *const dlm_reject_ap))) as i32)))) | (((dlm_reject_ap::__bf_get_driver_denylist(((dlm_entry) as *const dlm_reject_ap))) as i32)))) != 0))) as i32)))) != 0 {
            __qdf_trace_noop((((109 as i32)) as u32), ((b"removing bssid: %pM\0".as_ptr()) as *const u8), (((&raw mut ((*(dlm_entry)).bssid).bytes)) as *mut u8));
            qdf_list_remove_node((((&raw mut (*(dlm_ctx)).reject_ap_list)) as *mut qdf_list_s), (((&raw mut (*(dlm_entry)).node)) as *mut list_head));
            __qdf_mem_free(((dlm_entry) as *mut core::ffi::c_void));
        } else {
            if (dlm_reject_ap::__bf_get_userspace_denylist(((dlm_entry) as *const dlm_reject_ap))) != 0 {
                __qdf_trace_noop((((109 as i32)) as u32), ((b"Clearing userspace denylist bit for %pM\0".as_ptr()) as *const u8), (((&raw mut ((*(dlm_entry)).bssid).bytes)) as *mut u8));
                dlm_reject_ap::__bf_set_userspace_denylist(((dlm_entry) as *mut dlm_reject_ap), (0 as u8));
                dlm_reject_ap::__bf_set_denylist_userspace(((dlm_entry) as *mut dlm_reject_ap), (0 as u32));
            }
        }
        cur_node = next_node;
        next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    }
    qdf_mutex_release((((&raw mut (*(dlm_ctx)).reject_ap_list_lock)) as *mut qdf_lock_s));
    return (0 as u32);
}

// source line 1600
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dlm_add_userspace_deny_list(mut pdev: *mut wlan_objmgr_pdev, mut bssid_deny_list: *mut qdf_mac_addr, mut num_of_bssid: u8) -> u32 {
    let mut i: u8 = (0 as u8);
    let mut ap_info: reject_ap_info = core::mem::zeroed::<reject_ap_info>();
    let mut status: u32 = 0 as u32;
    let mut dlm_ctx: *mut dlm_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dlm_pdev_priv_obj);
    let mut dlm_psoc_obj: *mut dlm_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dlm_psoc_priv_obj);
    let mut cfg: *mut dlm_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dlm_config);
    dlm_ctx = dlm_get_pdev_obj(pdev);
    dlm_psoc_obj = dlm_get_psoc_obj(wlan_pdev_get_psoc(pdev));
    if (((!(!(dlm_ctx).is_null()))) || ((!(!(dlm_psoc_obj).is_null())))) {
        qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dlm_ctx or dlm_psoc_obj is NULL\0".as_ptr()) as *const u8), ((b"dlm_add_userspace_deny_list\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    dlm_clear_userspace_denylist_info(pdev);
    cfg = (((&raw mut (*(dlm_psoc_obj)).dlm_cfg)) as *mut dlm_config);
    status = qdf_mutex_acquire((((&raw mut (*(dlm_ctx)).reject_ap_list_lock)) as *mut qdf_lock_s));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to acquire reject_ap_list_lock\0".as_ptr()) as *const u8), ((b"dlm_add_userspace_deny_list\0".as_ptr()) as *const u8));
        return status;
    }
    dlm_send_reject_ap_list_to_fw(pdev, (((&raw mut (*(dlm_ctx)).reject_ap_list)) as *mut qdf_list_s), cfg);
    qdf_mutex_release((((&raw mut (*(dlm_ctx)).reject_ap_list_lock)) as *mut qdf_lock_s));
    if (((!(!(bssid_deny_list).is_null()))) || ((!((num_of_bssid) != 0)))) {
        __qdf_trace_noop((((109 as i32)) as u32), ((b"Userspace denylist/num of denylist NULL\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_of_bssid) as i32)))) { break '__kf_loop_1; }
            qdf_mem_zero((((((&raw mut (ap_info))) as *mut reject_ap_info)) as *mut core::ffi::c_void), (((104u64)) as u32));
            (ap_info).bssid = (*(bssid_deny_list).wrapping_offset((i) as isize));
            (ap_info).reject_ap_type = (((1 as i32)) as u32);
            (ap_info).source = (((1 as i32)) as u32);
            (ap_info).reject_reason = (((6 as i32)) as u32);
            status = dlm_add_bssid_to_reject_list(pdev, (((&raw mut (ap_info))) as *mut reject_ap_info));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to add bssid to userspace denylist\0".as_ptr()) as *const u8), ((b"dlm_add_userspace_deny_list\0".as_ptr()) as *const u8));
                return (((16 as i32)) as u32);
            }
        }
    }
    return (0 as u32);
}

// source line 1654
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dlm_flush_reject_ap_list(mut dlm_ctx: *mut dlm_pdev_priv_obj) {
    let mut dlm_entry: *mut dlm_reject_ap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dlm_reject_ap);
    let mut status: u32 = 0 as u32;
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    status = qdf_mutex_acquire((((&raw mut (*(dlm_ctx)).reject_ap_list_lock)) as *mut qdf_lock_s));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to acquire reject_ap_list_lock\0".as_ptr()) as *const u8), ((b"dlm_flush_reject_ap_list\0".as_ptr()) as *const u8));
        return;
    }
    qdf_list_peek_front((((&raw mut (*(dlm_ctx)).reject_ap_list)) as *mut qdf_list_s), (((&raw mut (cur_node))) as *mut *mut list_head));
    '__kf_loop_1: while !(cur_node).is_null() {
        qdf_list_peek_next((((&raw mut (*(dlm_ctx)).reject_ap_list)) as *mut qdf_list_s), cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
        dlm_entry = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dlm_reject_ap) };
        qdf_list_remove_node((((&raw mut (*(dlm_ctx)).reject_ap_list)) as *mut qdf_list_s), (((&raw mut (*(dlm_entry)).node)) as *mut list_head));
        __qdf_mem_free(((dlm_entry) as *mut core::ffi::c_void));
        cur_node = next_node;
        next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    }
    __qdf_trace_noop((((109 as i32)) as u32), ((b"DLM reject ap list flushed\0".as_ptr()) as *const u8));
    qdf_mutex_release((((&raw mut (*(dlm_ctx)).reject_ap_list_lock)) as *mut qdf_lock_s));
}

// source line 1685
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dlm_get_bssid_reject_list(mut pdev: *mut wlan_objmgr_pdev, mut reject_list: *mut reject_ap_config_params, mut max_bssid_to_be_filled: u8, mut reject_ap_type: u32) -> u8 {
    let mut dlm_ctx: *mut dlm_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dlm_pdev_priv_obj);
    let mut dlm_psoc_obj: *mut dlm_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dlm_psoc_priv_obj);
    let mut num_of_reject_bssid: u8 = (0 as u8);
    let mut status: u32 = 0 as u32;
    dlm_ctx = dlm_get_pdev_obj(pdev);
    dlm_psoc_obj = dlm_get_psoc_obj(wlan_pdev_get_psoc(pdev));
    if (((!(!(dlm_ctx).is_null()))) || ((!(!(dlm_psoc_obj).is_null())))) {
        qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dlm_ctx or dlm_psoc_obj is NULL\0".as_ptr()) as *const u8), ((b"dlm_get_bssid_reject_list\0".as_ptr()) as *const u8));
        return (0 as u8);
    }
    status = qdf_mutex_acquire((((&raw mut (*(dlm_ctx)).reject_ap_list_lock)) as *mut qdf_lock_s));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to acquire reject_ap_list_lock\0".as_ptr()) as *const u8), ((b"dlm_get_bssid_reject_list\0".as_ptr()) as *const u8));
        return (0 as u8);
    }
    dlm_fill_reject_list((((&raw mut (*(dlm_ctx)).reject_ap_list)) as *mut qdf_list_s), reject_list, (((&raw mut (num_of_reject_bssid))) as *mut u8), reject_ap_type, max_bssid_to_be_filled, (((&raw mut (*(dlm_psoc_obj)).dlm_cfg)) as *mut dlm_config));
    qdf_mutex_release((((&raw mut (*(dlm_ctx)).reject_ap_list_lock)) as *mut qdf_lock_s));
    return num_of_reject_bssid;
}

// source line 1719
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dlm_update_bssid_connect_params(mut pdev: *mut wlan_objmgr_pdev, mut bssid: qdf_mac_addr, mut con_state: u32) {
    let mut dlm_ctx: *mut dlm_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dlm_pdev_priv_obj);
    let mut dlm_psoc_obj: *mut dlm_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dlm_psoc_priv_obj);
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut status: u32 = 0 as u32;
    let mut dlm_entry: *mut dlm_reject_ap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dlm_reject_ap);
    let mut connection_age: u64 = (0 as u64);
    let mut entry_found: bool = ((0 as i32)) != 0;
    let mut max_entry_time: u64 = 0 as u64;
    let mut bad_bssid_reset_time: u64 = 0 as u64;
    dlm_ctx = dlm_get_pdev_obj(pdev);
    dlm_psoc_obj = dlm_get_psoc_obj(wlan_pdev_get_psoc(pdev));
    if (((!(!(dlm_ctx).is_null()))) || ((!(!(dlm_psoc_obj).is_null())))) {
        qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dlm_ctx or dlm_psoc_obj is NULL\0".as_ptr()) as *const u8), ((b"dlm_update_bssid_connect_params\0".as_ptr()) as *const u8));
        return;
    }
    status = qdf_mutex_acquire((((&raw mut (*(dlm_ctx)).reject_ap_list_lock)) as *mut qdf_lock_s));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to acquire reject_ap_list_lock\0".as_ptr()) as *const u8), ((b"dlm_update_bssid_connect_params\0".as_ptr()) as *const u8));
        return;
    }
    qdf_list_peek_front((((&raw mut (*(dlm_ctx)).reject_ap_list)) as *mut qdf_list_s), (((&raw mut (cur_node))) as *mut *mut list_head));
    '__kf_loop_1: while !(cur_node).is_null() {
        qdf_list_peek_next((((&raw mut (*(dlm_ctx)).reject_ap_list)) as *mut qdf_list_s), cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
        dlm_entry = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dlm_reject_ap) };
        if (((!(!(dlm_entry).is_null()))) && (!(next_node).is_null())) {
            cur_node = next_node;
            next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
            continue '__kf_loop_1;
        }
        if (!((qdf_mem_cmp((((((&raw mut ((*(dlm_entry)).bssid).bytes)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut (bssid).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)) {
            __qdf_trace_noop((((109 as i32)) as u32), ((b"%pM present in DLM reject list, updating connect info con_state = %d\0".as_ptr()) as *const u8), (((&raw mut ((*(dlm_entry)).bssid).bytes)) as *mut u8), con_state);
            entry_found = ((1 as i32)) != 0;
            break '__kf_loop_1;
        }
        cur_node = next_node;
        next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    }
    if (((!(entry_found))) || ((!(!(dlm_entry).is_null())))) {
        qdf_mutex_release((((&raw mut (*(dlm_ctx)).reject_ap_list_lock)) as *mut qdf_lock_s));
        return;
    }
    match ((con_state) as i128) {
        0 => '__kf_sw_2: {
            (*(dlm_entry)).connect_timestamp = qdf_mc_timer_get_system_time();
            break '__kf_sw_2;
        },
        1 => '__kf_sw_2: {
            dlm_update_ap_info(dlm_entry, (((&raw mut (*(dlm_psoc_obj)).dlm_cfg)) as *mut dlm_config), (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry));
            max_entry_time = (*(dlm_entry)).connect_timestamp;
            if (dlm_reject_ap::__bf_get_driver_denylist(((dlm_entry) as *const dlm_reject_ap))) != 0 {
                max_entry_time = ((*(dlm_entry)).ap_timestamp).driver_denylist_timestamp;
            } else {
                if (dlm_reject_ap::__bf_get_driver_avoidlist(((dlm_entry) as *const dlm_reject_ap))) != 0 {
                    max_entry_time = (if ((((*(dlm_entry)).ap_timestamp).driver_avoid_timestamp) > ((*(dlm_entry)).connect_timestamp)) { ((*(dlm_entry)).ap_timestamp).driver_avoid_timestamp } else { (*(dlm_entry)).connect_timestamp });
                }
            }
            connection_age = ((qdf_mc_timer_get_system_time()).wrapping_sub(max_entry_time));
            bad_bssid_reset_time = ((*(dlm_psoc_obj)).dlm_cfg).bad_bssid_counter_reset_time;
            if ((connection_age) > (((bad_bssid_reset_time).wrapping_mul((((1000 as i32)) as u64))))) {
                dlm_reject_ap::__bf_set_driver_avoidlist(((dlm_entry) as *mut dlm_reject_ap), (0 as u8));
                dlm_reject_ap::__bf_set_driver_denylist(((dlm_entry) as *mut dlm_reject_ap), (0 as u8));
                dlm_reject_ap::__bf_set_driver_monitorlist(((dlm_entry) as *mut dlm_reject_ap), (0 as u8));
                dlm_reject_ap::__bf_set_userspace_avoidlist(((dlm_entry) as *mut dlm_reject_ap), (0 as u8));
                __qdf_trace_noop((((109 as i32)) as u32), ((b"updated reject ap type %d \0".as_ptr()) as *const u8), (((*(dlm_entry)).reject_ap_type) as i32));
                if (!(((*(dlm_entry)).reject_ap_type) != 0)) {
                    __qdf_trace_noop((((109 as i32)) as u32), ((b"Bad Bssid timer expired/AP cleared from all denylisting, removed %pM from list\0".as_ptr()) as *const u8), (((&raw mut ((*(dlm_entry)).bssid).bytes)) as *mut u8));
                    qdf_list_remove_node((((&raw mut (*(dlm_ctx)).reject_ap_list)) as *mut qdf_list_s), (((&raw mut (*(dlm_entry)).node)) as *mut list_head));
                    __qdf_mem_free(((dlm_entry) as *mut core::ffi::c_void));
                    dlm_send_reject_ap_list_to_fw(pdev, (((&raw mut (*(dlm_ctx)).reject_ap_list)) as *mut qdf_list_s), (((&raw mut (*(dlm_psoc_obj)).dlm_cfg)) as *mut dlm_config));
                }
            }
            break '__kf_sw_2;
        },
        _ => '__kf_sw_2: {
            __qdf_trace_noop((((109 as i32)) as u32), ((b"Invalid AP connection state received %d\0".as_ptr()) as *const u8), con_state);
        },
    }
    qdf_mutex_release((((&raw mut (*(dlm_ctx)).reject_ap_list_lock)) as *mut qdf_lock_s));
}

// source line 1824
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dlm_get_rssi_denylist_threshold(mut pdev: *mut wlan_objmgr_pdev) -> i32 {
    let mut dlm_ctx: *mut dlm_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dlm_pdev_priv_obj);
    let mut dlm_psoc_obj: *mut dlm_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dlm_psoc_priv_obj);
    let mut cfg: *mut dlm_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dlm_config);
    dlm_ctx = dlm_get_pdev_obj(pdev);
    dlm_psoc_obj = dlm_get_psoc_obj(wlan_pdev_get_psoc(pdev));
    if (((!(!(dlm_ctx).is_null()))) || ((!(!(dlm_psoc_obj).is_null())))) {
        qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dlm_ctx or dlm_psoc_obj is NULL\0".as_ptr()) as *const u8), ((b"dlm_get_rssi_denylist_threshold\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    cfg = (((&raw mut (*(dlm_psoc_obj)).dlm_cfg)) as *mut dlm_config);
    return (((*(cfg)).delta_rssi) as i32);
}

// source line 1844
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dlm_get_max_allowed_11be_failure(mut pdev: *mut wlan_objmgr_pdev) -> u8 {
    let mut dlm_ctx: *mut dlm_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dlm_pdev_priv_obj);
    let mut dlm_psoc_obj: *mut dlm_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dlm_psoc_priv_obj);
    let mut cfg: *mut dlm_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dlm_config);
    dlm_ctx = dlm_get_pdev_obj(pdev);
    dlm_psoc_obj = dlm_get_psoc_obj(wlan_pdev_get_psoc(pdev));
    if (((!(!(dlm_ctx).is_null()))) || ((!(!(dlm_psoc_obj).is_null())))) {
        qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s is NULL\0".as_ptr()) as *const u8), ((b"dlm_get_max_allowed_11be_failure\0".as_ptr()) as *const u8), (if !(dlm_ctx).is_null() { ((b"dlm_ctx\0".as_ptr()) as *mut u8) } else { ((b"dlm_psoc_obj\0".as_ptr()) as *mut u8) }));
        return (((7 as i32)) as u8);
    }
    cfg = (((&raw mut (*(dlm_psoc_obj)).dlm_cfg)) as *mut dlm_config);
    return (*(cfg)).max_11be_con_failure_allowed;
}

// source line 1864
unsafe extern "C" fn dlm_get_link_action(mut vdev: *mut wlan_objmgr_vdev, mut reject_ap_reason: u32) -> u8 {
    let mut link_info: mlo_link_info = core::mem::zeroed::<mlo_link_info>();
    let mut i: u8 = (0 as u8);
    let mut link_count: u8 = (0 as u8);
    match ((reject_ap_reason) as i128) {
        1 | 2 => '__kf_sw_1: {
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev\0".as_ptr()) as *const u8), ((b"dlm_get_link_action\0".as_ptr()) as *const u8));
                return (((1 as i32)) as u8);
            }
            {
                i = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((3 as i32)))) { break '__kf_loop_2; }
                    link_info = (*((((&raw mut (*((*((*(vdev)).mlo_dev_ctx)).link_ctx)).links_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize));
                    if qdf_is_macaddr_zero((((((&raw mut (link_info).ap_link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                        break '__kf_loop_2;
                    }
                    { let __old = link_count; let __nv = (__old).wrapping_add(1); link_count = __nv; __old };
                }
            }
            if ((((link_count) as i32)) == ((3 as i32))) {
                return (((4 as i32)) as u8);
            }
            if ((((link_count) as i32)) == ((2 as i32))) {
                return (((8 as i32)) as u8);
            }
            if ((((link_count) as i32)) == ((0 as i32))) {
                return (((16 as i32)) as u8);
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            return (((2 as i32)) as u8);
        },
        16 => '__kf_sw_1: {
            return (((16 as i32)) as u8);
        },
        12 => '__kf_sw_1: {
            return (((1 as i32)) as u8);
        },
        13 => '__kf_sw_1: {
            return (((1 as i32)) as u8);
        },
        14 => '__kf_sw_1: {
            return (((1 as i32)) as u8);
        },
        15 => '__kf_sw_1: {
            return (((1 as i32)) as u8);
        },
        17 => '__kf_sw_1: {
            return (((1 as i32)) as u8);
        },
        _ => '__kf_sw_1: {
            return (((1 as i32)) as u8);
        },
    }
    return (((1 as i32)) as u8);
}

// source line 1915
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dlm_update_mlo_reject_ap_info(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut ap_info: *mut reject_ap_info) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mld_addr: qdf_mac_addr = { let mut __init: qdf_mac_addr = core::mem::zeroed();
__init };
    vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, vdev_id, (0 as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get vdev with vdev id %d\0".as_ptr()) as *const u8), ((b"dlm_update_mlo_reject_ap_info\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    if (!(wlan_vdev_mlme_is_mlo_vdev(vdev))) {
        __qdf_trace_noop((((109 as i32)) as u32), ((b"not mlo vdev\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (0 as u32));
        return;
    }
    if qdf_is_macaddr_zero((((((&raw mut ((*(ap_info)).reject_mlo_ap_info).mld_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
        if (((*(ap_info)).reject_reason) != ((((18 as i32)) as u32))) {
            __qdf_trace_noop((((109 as i32)) as u32), ((b"reject reason is not link rejected\0".as_ptr()) as *const u8));
            wlan_objmgr_vdev_release_ref(vdev, (0 as u32));
            return;
        }
        wlan_vdev_get_bss_peer_mld_mac(vdev, (((&raw mut (mld_addr))) as *mut qdf_mac_addr));
        qdf_copy_macaddr((((&raw mut ((*(ap_info)).reject_mlo_ap_info).mld_addr)) as *mut qdf_mac_addr), (((((&raw mut (mld_addr))) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
        (*((((&raw mut ((*(ap_info)).reject_mlo_ap_info).tried_links)) as *mut u32)).wrapping_offset((((*(ap_info)).reject_mlo_ap_info).tried_link_count) as isize)) = ((mlo_get_curr_link_combination(vdev)) as u32);
        { let __lp = ((&raw mut ((*(ap_info)).reject_mlo_ap_info).tried_link_count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    ((*(ap_info)).reject_mlo_ap_info).link_action = dlm_get_link_action(vdev, (*(ap_info)).reject_reason);
    wlan_objmgr_vdev_release_ref(vdev, (0 as u32));
}

// source line 1967
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dlm_get_connection_monitor_time(mut pdev: *mut wlan_objmgr_pdev) -> u64 {
    let mut dlm_ctx: *mut dlm_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dlm_pdev_priv_obj);
    let mut dlm_psoc_obj: *mut dlm_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dlm_psoc_priv_obj);
    let mut cfg: *mut dlm_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dlm_config);
    dlm_ctx = dlm_get_pdev_obj(pdev);
    dlm_psoc_obj = dlm_get_psoc_obj(wlan_pdev_get_psoc(pdev));
    if (((!(!(dlm_ctx).is_null()))) || ((!(!(dlm_psoc_obj).is_null())))) {
        qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s is NULL\0".as_ptr()) as *const u8), ((b"dlm_get_connection_monitor_time\0".as_ptr()) as *const u8), (if !(dlm_ctx).is_null() { ((b"dlm_ctx\0".as_ptr()) as *mut u8) } else { ((b"dlm_psoc_obj\0".as_ptr()) as *mut u8) }));
        return (((20 as i32)) as u64);
    }
    cfg = (((&raw mut (*(dlm_psoc_obj)).dlm_cfg)) as *mut dlm_config);
    return (*(cfg)).monitor_con_stability_time;
}

