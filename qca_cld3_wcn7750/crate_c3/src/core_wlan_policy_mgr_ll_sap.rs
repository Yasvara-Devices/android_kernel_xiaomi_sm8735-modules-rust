// ===========================================================================
// LAYER 1: Module Core Logic — wlan_policy_mgr_ll_sap
// Source: qcom/opensource/wlan/qcacld-3.0/components/cmn_services/policy_mgr/src/wlan_policy_mgr_ll_sap.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 39
unsafe extern "C" fn policy_mgr_vdev_is_ll_sap(mut pdev: *mut wlan_objmgr_pdev, mut object: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut ll_lt_sap_vdev_id: *mut u8 = ((arg) as *mut u8);
    let mut vdev: *mut wlan_objmgr_vdev = ((object) as *mut wlan_objmgr_vdev);
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    let mut opmode: u32 = wlan_vdev_mlme_get_opmode(vdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    if (!(!(ll_lt_sap_vdev_id).is_null())) {
        return;
    }
    if (((((*(ll_lt_sap_vdev_id))) as i32)) != ((255 as i32))) {
        return;
    }
    if ((opmode) != ((((1 as i32)) as u32))) {
        return;
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if ((!(psoc).is_null()) && ((((policy_mgr_is_vdev_ll_lt_sap(psoc, ((vdev_id) as u32))) as i32)) != 0)) {
        (*(ll_lt_sap_vdev_id)) = vdev_id;
    }
}

// source line 70
unsafe extern "C" fn policy_mgr_get_active_ll_sap_vdev_id(mut pdev: *mut wlan_objmgr_pdev) -> u8 {
    let mut ll_lt_sap_vdev_id: u8 = (((255 as i32)) as u8);
    wlan_objmgr_pdev_iterate_obj_list(pdev, (((2 as i32)) as u32), Some(policy_mgr_vdev_is_ll_sap), (((((&raw mut (ll_lt_sap_vdev_id))) as *mut u8)) as *mut core::ffi::c_void), (0 as u8), (((24 as i32)) as u32));
    if ((((((ll_lt_sap_vdev_id) as i32)) != ((255 as i32)))) && ((((wlan_is_vdev_id_up(pdev, ll_lt_sap_vdev_id)) as i32)) != 0)) {
        return ll_lt_sap_vdev_id;
    }
    return (((255 as i32)) as u8);
}

// source line 87
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_policy_mgr_get_ll_lt_sap_vdev_id(mut psoc: *mut wlan_objmgr_psoc) -> u8 {
    let mut ll_lt_sap_cnt: u8 = 0 as u8;
    let mut vdev_id_list: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"wlan_policy_mgr_get_ll_lt_sap_vdev_id\0".as_ptr()) as *const u8));
        return (((255 as i32)) as u8);
    }
    ll_lt_sap_cnt = ((policy_mgr_get_mode_specific_conn_info(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (((&raw mut (vdev_id_list))) as *mut u8), (((6 as i32)) as u32))) as u8);
    if (!((ll_lt_sap_cnt) != 0)) {
        qdf_trace_msg((((79 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Get ll lt sap vdev from vdev list, as its not yet added in connection table\0".as_ptr()) as *const u8), ((b"wlan_policy_mgr_get_ll_lt_sap_vdev_id\0".as_ptr()) as *const u8));
        return policy_mgr_get_active_ll_sap_vdev_id((*(pm_ctx)).pdev);
    }
    return (*((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset(((0 as i32)) as isize));
}

// source line 116
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __policy_mgr_is_ll_lt_freq_allowed(mut psoc: *mut wlan_objmgr_psoc, mut ll_lt_sap_freq: u32, mut ll_lt_sap_vdev_id: u8, mut func: *const u8) -> bool {
    let mut scc_vdev_id: u8 = 0 as u8;
    let mut inactive_scc_vdev: u8 = 0 as u8;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_ctx is NULL\0".as_ptr()) as *const u8), ((b"__policy_mgr_is_ll_lt_freq_allowed\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (((((((wlan_reg_is_24ghz_ch_freq(ll_lt_sap_freq)) as i32)) != 0) || ((((wlan_reg_is_passive_for_freq((*(pm_ctx)).pdev, ll_lt_sap_freq)) as i32)) != 0))) || ((((wlan_reg_is_dfs_for_freq((*(pm_ctx)).pdev, ll_lt_sap_freq)) as i32)) != 0)) {
        __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"%s: LL SAP %d with freq %d not allowed due to 2.4 Ghz/indoor/dfs\0".as_ptr()) as *const u8), func, ((ll_lt_sap_vdev_id) as i32), ll_lt_sap_freq);
        return ((0 as i32)) != 0;
    }
    if (((((wlan_reg_is_6ghz_chan_freq(((ll_lt_sap_freq) as u16))) as i32)) != 0) && ((!(policy_mgr_is_6G_chan_valid_for_ll_sap(ll_lt_sap_freq))))) {
        __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"%s: LL SAP %d with freq %d not allowed on 6 Ghz as only unii5 allowed\0".as_ptr()) as *const u8), func, ((ll_lt_sap_vdev_id) as i32), ll_lt_sap_freq);
        return ((0 as i32)) != 0;
    }
    if wlan_ll_lt_sap_is_freq_in_avoid_list(psoc, ll_lt_sap_freq) {
        __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"%s: LL SAP %d with freq %d not allowed as it is in avoid list\0".as_ptr()) as *const u8), func, ((ll_lt_sap_vdev_id) as i32), ll_lt_sap_freq);
        return ((0 as i32)) != 0;
    }
    inactive_scc_vdev = policy_mgr_get_inact_vdev_present_with_freq(pm_ctx, ll_lt_sap_freq, ll_lt_sap_vdev_id);
    scc_vdev_id = policy_mgr_get_vdev_present_with_freq(pm_ctx, ll_lt_sap_freq, ll_lt_sap_vdev_id);
    if ((((((scc_vdev_id) as i32)) != ((255 as i32)))) || (((((inactive_scc_vdev) as i32)) != ((255 as i32))))) {
        __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"%s: LL SAP %d with freq %d not allowed as vdev (%d or %d) is scc\0".as_ptr()) as *const u8), func, ((ll_lt_sap_vdev_id) as i32), ll_lt_sap_freq, ((scc_vdev_id) as i32), ((inactive_scc_vdev) as i32));
        return ((0 as i32)) != 0;
    }
    if policy_mgr_if_freq_n_inactive_links_freq_same(psoc, ll_lt_sap_freq) {
        __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"%s: LL SAP %d with freq %d not allowed as standby link is scc\0".as_ptr()) as *const u8), func, ((ll_lt_sap_vdev_id) as i32), ll_lt_sap_freq);
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 181
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __policy_mgr_is_ll_lt_sap_restart_required(mut psoc: *mut wlan_objmgr_psoc, mut ll_lt_sap_start_freq: u32, mut func: *const u8) -> bool {
    let mut ll_lt_sap_freq: u32 = (0 as u32);
    let mut ll_lt_sap_vdev_id: u8 = 0 as u8;
    ll_lt_sap_freq = policy_mgr_get_ll_lt_sap_freq(psoc);
    if (((!((ll_lt_sap_freq) != 0))) && ((ll_lt_sap_start_freq) != 0)) {
        ll_lt_sap_freq = ll_lt_sap_start_freq;
        __qdf_trace_noop((((79 as i32)) as u32), ((b"LL LT SAP is not UP, validate starting freq %d\0".as_ptr()) as *const u8), ll_lt_sap_start_freq);
    }
    if (!((ll_lt_sap_freq) != 0)) {
        return ((0 as i32)) != 0;
    }
    ll_lt_sap_vdev_id = wlan_policy_mgr_get_ll_lt_sap_vdev_id(psoc);
    return (!(__policy_mgr_is_ll_lt_freq_allowed(psoc, ll_lt_sap_freq, ll_lt_sap_vdev_id, func)));
}

// source line 221
unsafe extern "C" fn policy_mgr_ll_lt_sap_get_restart_freq_for_concurent_sap(mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut vdev_id: u8, mut curr_freq: u32, mut event: u32, mut mode: u32) -> u32 {
    let mut user_config_freq: u32 = 0 as u32;
    let mut i: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    let mut restart_freq: u32 = 0 as u32;
    let mut intf_ch_freq: u32 = 0 as u32;
    let mut mcc_to_scc_switch: u8 = 0 as u8;
    let mut pcl: *mut policy_mgr_pcl_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_pcl_list);
    let mut channel_list: [u32; 102] = core::mem::zeroed::<[u32; 102]>();
    let mut num_channels: u32 = 0 as u32;
    '__lbl_ret_freq: {
        '__lbl_free_pcl: {
            restart_freq = (0 as u32);
            intf_ch_freq = (0 as u32);
            policy_mgr_get_mcc_scc_switch((*(pm_ctx)).psoc, (((&raw mut (mcc_to_scc_switch))) as *mut u8));
            if ((event) == ((((3 as i32)) as u32))) {
                user_config_freq = policy_mgr_get_user_config_sap_freq((*(pm_ctx)).psoc, vdev_id);
                if ((user_config_freq) == (curr_freq)) {
                    return user_config_freq;
                }
                if ((((mode) == ((((1 as i32)) as u32)))) || (((((mode) == ((((3 as i32)) as u32)))) && ((((policy_mgr_go_scc_enforced((*(pm_ctx)).psoc)) as i32)) != 0)))) {
                    policy_mgr_check_scc_channel((*(pm_ctx)).psoc, (((&raw mut (intf_ch_freq))) as *mut u32), user_config_freq, vdev_id, mcc_to_scc_switch);
                } else {
                    if ((((mode) == ((((3 as i32)) as u32)))) && ((!(policy_mgr_allow_concurrency((*(pm_ctx)).psoc, mode, user_config_freq, (((3 as i32)) as u32), (0 as u32), vdev_id))))) {
                        __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev %d User freq %d not allowed, keep current freq %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), user_config_freq, curr_freq);
                        return curr_freq;
                    }
                }
                if (((intf_ch_freq) != 0) && (((intf_ch_freq) != (user_config_freq)))) {
                    user_config_freq = intf_ch_freq;
                }
                return user_config_freq;
            }
            pcl = ((__qdf_mem_malloc((516u64), ((b"policy_mgr_ll_lt_sap_get_restart_freq_for_concurent_sap\0".as_ptr()) as *const u8), (((274 as i32)) as u32))) as *mut policy_mgr_pcl_list);
            if (!(!(pcl).is_null())) {
                return (0 as u32);
            }
            status = policy_mgr_get_pcl_for_vdev_id((*(pm_ctx)).psoc, mode, (((&raw mut (*(pcl)).pcl_list)) as *mut u32), (((&raw mut (*(pcl)).pcl_len)) as *mut u32), (((&raw mut (*(pcl)).weight_list)) as *mut u8), (((102 as u64)) as u32), vdev_id);
            if (((0 as u32)) != (status)) {
                break '__lbl_free_pcl;
            }
            {
                i = (0 as u8);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(pcl)).pcl_len))) { break '__kf_loop_1; }
                    if (((!(wlan_reg_is_24ghz_ch_freq((*((((&raw mut (*(pcl)).pcl_list)) as *mut u32)).wrapping_offset((i) as isize)))))) || ((!(policy_mgr_is_safe_channel((*(pm_ctx)).psoc, (*((((&raw mut (*(pcl)).pcl_list)) as *mut u32)).wrapping_offset((i) as isize))))))) {
                        continue '__kf_loop_1;
                    }
                    if (!((restart_freq) != 0)) {
                        restart_freq = (*((((&raw mut (*(pcl)).pcl_list)) as *mut u32)).wrapping_offset((i) as isize));
                    }
                    if ((((((mode) == ((((1 as i32)) as u32)))) || ((((policy_mgr_go_scc_enforced((*(pm_ctx)).psoc)) as i32)) != 0))) && ((policy_mgr_get_connection_count_with_ch_freq((*((((&raw mut (*(pcl)).pcl_list)) as *mut u32)).wrapping_offset((i) as isize)))) != 0)) {
                        restart_freq = (*((((&raw mut (*(pcl)).pcl_list)) as *mut u32)).wrapping_offset((i) as isize));
                        break '__kf_loop_1;
                    }
                }
            }
        } // label: free_pcl
        __qdf_mem_free(((pcl) as *mut core::ffi::c_void));
        if (restart_freq) != 0 {
            break '__lbl_ret_freq;
        }
        status = policy_mgr_get_valid_chans((*(pm_ctx)).psoc, (((&raw mut (channel_list))) as *mut u32), (((&raw mut (num_channels))) as *mut u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error in getting valid channels\0".as_ptr()) as *const u8), ((b"policy_mgr_ll_lt_sap_get_restart_freq_for_concurent_sap\0".as_ptr()) as *const u8));
            return restart_freq;
        }
        {
            i = (0 as u8);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (num_channels))) { break '__kf_loop_2; }
                if (((((wlan_reg_is_24ghz_ch_freq((*((((&raw mut (channel_list))) as *mut u32)).wrapping_offset((i) as isize)))) as i32)) != 0) && ((((policy_mgr_is_safe_channel((*(pm_ctx)).psoc, (*((((&raw mut (channel_list))) as *mut u32)).wrapping_offset((i) as isize)))) as i32)) != 0)) {
                    restart_freq = (*((((&raw mut (channel_list))) as *mut u32)).wrapping_offset((i) as isize));
                    __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev %d Selected first valid 2.4 Ghz freq %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), restart_freq);
                    break '__kf_loop_2;
                }
            }
        }
    } // label: ret_freq
    return restart_freq;
    0 as u32
}

// source line 344
unsafe extern "C" fn policy_mgr_ll_lt_sap_check_for_restart_sap_go(mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut sap_info: *mut policy_mgr_conc_connection_info, mut event: u32) {
    let mut restart_freq: u32 = 0 as u32;
    let mut ch_params: ch_params = { let mut __init: ch_params = core::mem::zeroed();
__init.ch_width = (0 as u32);
__init };
    let mut csa_reason: u32 = (((16 as i32)) as u32);
    let mut status: u32 = 0 as u32;
    if (((((*(sap_info)).mode) == ((((1 as i32)) as u32)))) || ((((*(sap_info)).mode) == ((((3 as i32)) as u32))))) {
        if (((((((policy_mgr_is_dynamic_sbs_enabled((*(pm_ctx)).psoc)) as i32)) != 0) || (((((((event) == ((((1 as i32)) as u32)))) || (((event) == ((((2 as i32)) as u32)))))) && ((((wlan_reg_is_24ghz_ch_freq((*(sap_info)).freq)) as i32)) != 0))))) || (((((event) == ((((3 as i32)) as u32)))) && ((!(wlan_reg_is_24ghz_ch_freq((*(sap_info)).freq))))))) {
            return;
        }
        if (((((*(sap_info)).mode) == ((((3 as i32)) as u32)))) && (((((event) == ((((2 as i32)) as u32)))) || (((((event) == ((((1 as i32)) as u32)))) && ((!(policy_mgr_any_other_vdev_on_same_mac_as_freq((*(pm_ctx)).psoc, (*(sap_info)).freq, (((*(sap_info)).vdev_id) as u8)))))))))) {
            return;
        }
        restart_freq = policy_mgr_ll_lt_sap_get_restart_freq_for_concurent_sap(pm_ctx, (((*(sap_info)).vdev_id) as u8), (*(sap_info)).freq, event, (*(sap_info)).mode);
    } else {
        restart_freq = wlan_get_ll_lt_sap_restart_freq((*(pm_ctx)).pdev, (*(sap_info)).freq, (((*(sap_info)).vdev_id) as u8), (((&raw mut (csa_reason))) as *mut u32));
    }
    if (!((restart_freq) != 0)) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev %d Restart freq not found, curr freq %d\0".as_ptr()) as *const u8), (*(sap_info)).vdev_id, (*(sap_info)).freq);
        return;
    }
    if ((restart_freq) == ((*(sap_info)).freq)) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev %d restart freq %d same as current freq\0".as_ptr()) as *const u8), (*(sap_info)).vdev_id, restart_freq);
        return;
    }
    if policy_mgr_is_chan_switch_in_progress((*(pm_ctx)).psoc) {
        status = policy_mgr_wait_chan_switch_complete_evt((*(pm_ctx)).psoc);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev %d pre wait for csa event failed!!\0".as_ptr()) as *const u8), ((b"policy_mgr_ll_lt_sap_check_for_restart_sap_go\0".as_ptr()) as *const u8), (*(sap_info)).vdev_id);
            return;
        }
    }
    (ch_params).ch_width = (((9 as i32)) as u32);
    wlan_reg_set_channel_params_for_pwrmode((*(pm_ctx)).pdev, restart_freq, (0 as u32), (((&raw mut (ch_params))) as *mut ch_params), (0 as i32));
    __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev %d event %d mode %d, %d -> %d, width %d\0".as_ptr()) as *const u8), (*(sap_info)).vdev_id, event, (*(sap_info)).mode, (*(sap_info)).freq, restart_freq, (ch_params).ch_width);
    if (((*(pm_ctx)).hdd_cbacks).wlan_hdd_set_sap_csa_reason).is_some() {
        ((((*(pm_ctx)).hdd_cbacks).wlan_hdd_set_sap_csa_reason).unwrap_unchecked())((*(pm_ctx)).psoc, (((*(sap_info)).vdev_id) as u8), ((csa_reason) as u8));
    }
    policy_mgr_change_sap_channel_with_csa((*(pm_ctx)).psoc, (((*(sap_info)).vdev_id) as u8), restart_freq, (ch_params).ch_width, ((1 as i32)) != 0);
    if policy_mgr_is_chan_switch_in_progress((*(pm_ctx)).psoc) {
        status = policy_mgr_wait_chan_switch_complete_evt((*(pm_ctx)).psoc);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev %d wait for csa event failed!!\0".as_ptr()) as *const u8), ((b"policy_mgr_ll_lt_sap_check_for_restart_sap_go\0".as_ptr()) as *const u8), (*(sap_info)).vdev_id);
            return;
        }
    }
}

// source line 447
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_ll_lt_sap_restart_concurrent_sap(mut psoc: *mut wlan_objmgr_psoc, mut event: u32) {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut sap_info: [policy_mgr_conc_connection_info; 4] = { let mut __init: [policy_mgr_conc_connection_info; 4] = core::mem::zeroed();
__init };
    let mut i: u8 = 0 as u8;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pm context\0".as_ptr()) as *const u8), ((b"policy_mgr_ll_lt_sap_restart_concurrent_sap\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    qdf_mem_copy((((((&raw mut (sap_info))) as *mut [policy_mgr_conc_connection_info; 4])) as *mut core::ffi::c_void), (((((&raw mut (pm_conc_connection_list))) as *mut [policy_mgr_conc_connection_info; 4])) as *const core::ffi::c_void), (((144u64)) as u32));
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
            if (!(((*((((&raw mut (sap_info))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).in_use)) {
                continue '__kf_loop_1;
            }
            if ((((((((*((((&raw mut (sap_info))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).mode) == ((((1 as i32)) as u32)))) || (((((*((((&raw mut (sap_info))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).mode) == ((((6 as i32)) as u32)))))) || (((((*((((&raw mut (sap_info))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).mode) == ((((3 as i32)) as u32))))) {
                policy_mgr_ll_lt_sap_check_for_restart_sap_go(pm_ctx, (((((((&raw mut (sap_info))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))) as *mut policy_mgr_conc_connection_info), event);
            }
        }
    }
}

// source line 482
unsafe extern "C" fn policy_mgr_get_ll_sap_vdev_id(mut pdev: *mut wlan_objmgr_pdev) -> u8 {
    let mut ll_lt_sap_vdev_id: u8 = (((255 as i32)) as u8);
    wlan_objmgr_pdev_iterate_obj_list(pdev, (((2 as i32)) as u32), Some(policy_mgr_vdev_is_ll_sap), (((((&raw mut (ll_lt_sap_vdev_id))) as *mut u8)) as *mut core::ffi::c_void), (0 as u8), (((24 as i32)) as u32));
    return ll_lt_sap_vdev_id;
}

// source line 494
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_ll_lt_sap_allow_csa(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut target_freq: u32, mut pm_con_mode: u32) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut ll_lt_sap_vdev_id: u8 = 0 as u8;
    let mut ll_sap_freq: u32 = 0 as u32;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pm context\0".as_ptr()) as *const u8), ((b"policy_mgr_ll_lt_sap_allow_csa\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    ll_lt_sap_vdev_id = policy_mgr_get_ll_sap_vdev_id((*(pm_ctx)).pdev);
    if ((((ll_lt_sap_vdev_id) as i32)) == ((255 as i32))) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev %d, mode %d freq %d, LL LT SAP not present\0".as_ptr()) as *const u8), ((vdev_id) as i32), pm_con_mode, target_freq);
        return ((1 as i32)) != 0;
    }
    ll_sap_freq = policy_mgr_get_ll_lt_sap_freq(psoc);
    if ((((pm_con_mode) == ((((6 as i32)) as u32)))) && ((!(__policy_mgr_is_ll_lt_freq_allowed(psoc, target_freq, vdev_id, ((b"policy_mgr_ll_lt_sap_allow_csa\0".as_ptr()) as *const u8)))))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ll_sap %d new freq %d not allowed as it creating SCC\0".as_ptr()) as *const u8), ((b"policy_mgr_ll_lt_sap_allow_csa\0".as_ptr()) as *const u8), ((vdev_id) as i32), target_freq);
        return ((0 as i32)) != 0;
    } else {
        if (((((ll_sap_freq) != 0) && (((pm_con_mode) == ((((1 as i32)) as u32)))))) && ((((policy_mgr_are_2_freq_on_same_mac(psoc, target_freq, ll_sap_freq)) as i32)) != 0)) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ll_sap freq %d and sap freq %d are on same mac\0".as_ptr()) as *const u8), ((b"policy_mgr_ll_lt_sap_allow_csa\0".as_ptr()) as *const u8), ll_sap_freq, target_freq);
            return ((0 as i32)) != 0;
        } else {
            if (((((ll_sap_freq) != 0) && (((pm_con_mode) == ((((3 as i32)) as u32)))))) && (((ll_sap_freq) == (target_freq)))) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ll_sap freq %d and GO freq %d will lead to SCC\0".as_ptr()) as *const u8), ((b"policy_mgr_ll_lt_sap_allow_csa\0".as_ptr()) as *const u8), ll_sap_freq, target_freq);
                return ((0 as i32)) != 0;
            } else {
                if ((((((pm_con_mode) == ((((1 as i32)) as u32)))) && ((!(wlan_reg_is_24ghz_ch_freq(target_freq)))))) && ((((wlan_ll_sap_is_start_bss_in_progress(psoc, ll_lt_sap_vdev_id)) as i32)) != 0)) {
                    qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ll_sap vdev %d start in progress so avoid SAP (%d) csa on non 2.4 Ghz freq %d\0".as_ptr()) as *const u8), ((b"policy_mgr_ll_lt_sap_allow_csa\0".as_ptr()) as *const u8), ((ll_lt_sap_vdev_id) as i32), ((vdev_id) as i32), target_freq);
                    return ((0 as i32)) != 0;
                }
            }
        }
    }
    return ((1 as i32)) != 0;
}

