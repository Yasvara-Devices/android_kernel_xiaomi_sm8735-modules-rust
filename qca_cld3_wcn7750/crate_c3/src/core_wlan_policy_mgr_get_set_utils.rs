// ===========================================================================
// LAYER 1: Module Core Logic — wlan_policy_mgr_get_set_utils
// Source: qcom/opensource/wlan/qcacld-3.0/components/cmn_services/policy_mgr/src/wlan_policy_mgr_get_set_utils.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 76
unsafe extern "C" fn policy_mgr_debug_alert() {
    let mut module_id: i32 = 0 as i32;
    let mut qdf_print_idx: i32 = 0 as i32;
    qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fatal error detected to flush and pause host log\0".as_ptr()) as *const u8), ((b"policy_mgr_debug_alert\0".as_ptr()) as *const u8));
    qdf_logging_flush_logs();
    qdf_print_idx = qdf_get_pidx();
    {
        module_id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = module_id; let __nv = (__old).wrapping_add(1); module_id = __nv; __old }; }
            if !(((module_id) < ((167 as i32)))) { break '__kf_loop_1; }
            qdf_print_set_category_verbose(((qdf_print_idx) as u32), ((module_id) as u32), (0 as u32), ((0 as i32)) != 0);
        }
    }
}

// source line 92
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_allow_mcc_go_diff_bi(mut psoc: *mut wlan_objmgr_psoc, mut allow_mcc_go_diff_bi: *mut u8) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_ctx is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_get_allow_mcc_go_diff_bi\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(allow_mcc_go_diff_bi)) = ((*(pm_ctx)).cfg).allow_mcc_go_diff_bi;
    return (0 as u32);
}

// source line 107
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_set_dual_mac_feature(mut psoc: *mut wlan_objmgr_psoc, mut dual_mac_feature: u8) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_ctx is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_set_dual_mac_feature\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ((*(pm_ctx)).cfg).dual_mac_feature = dual_mac_feature;
    return (0 as u32);
}

// source line 123
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_dual_mac_feature(mut psoc: *mut wlan_objmgr_psoc, mut dual_mac_feature: *mut u8) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_ctx is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_get_dual_mac_feature\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(dual_mac_feature)) = ((*(pm_ctx)).cfg).dual_mac_feature;
    return (0 as u32);
}

// source line 138
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_force_1x1(mut psoc: *mut wlan_objmgr_psoc, mut force_1x1: *mut u8) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_ctx is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_get_force_1x1\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(force_1x1)) = ((((*(pm_ctx)).cfg).is_force_1x1_enable) as u8);
    return (0 as u32);
}

// source line 153
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_max_conc_cxns(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_ctx is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_get_max_conc_cxns\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    return ((((*(pm_ctx)).cfg).max_conc_cxns) as u32);
}

// source line 166
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_set_max_conc_cxns(mut psoc: *mut wlan_objmgr_psoc, mut max_conc_cxns: u32) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_ctx is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_set_max_conc_cxns\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"set max_conc_cxns %d old %d\0".as_ptr()) as *const u8), max_conc_cxns, ((((*(pm_ctx)).cfg).max_conc_cxns) as i32));
    ((*(pm_ctx)).cfg).max_conc_cxns = ((max_conc_cxns) as u8);
    return (0 as u32);
}

// source line 185
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_set_sta_sap_scc_on_dfs_chnl(mut psoc: *mut wlan_objmgr_psoc, mut sta_sap_scc_on_dfs_chnl: u8) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_ctx is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_set_sta_sap_scc_on_dfs_chnl\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ((*(pm_ctx)).cfg).sta_sap_scc_on_dfs_chnl = sta_sap_scc_on_dfs_chnl;
    return (0 as u32);
}

// source line 201
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_sta_sap_scc_on_dfs_chnl(mut psoc: *mut wlan_objmgr_psoc, mut sta_sap_scc_on_dfs_chnl: *mut u8) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_ctx is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_get_sta_sap_scc_on_dfs_chnl\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(sta_sap_scc_on_dfs_chnl)) = ((*(pm_ctx)).cfg).sta_sap_scc_on_dfs_chnl;
    return (0 as u32);
}

// source line 217
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_sta_sap_scc_allowed_on_indoor_chnl(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_ctx is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_get_sta_sap_scc_allowed_on_indoor_chnl\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return ((*(pm_ctx)).cfg).sta_sap_scc_on_indoor_channel;
}

// source line 231
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_set_multi_sap_allowed_on_same_band(mut psoc: *mut wlan_objmgr_psoc, mut multi_sap_allowed_on_same_band: bool) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_ctx is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_set_multi_sap_allowed_on_same_band\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ((*(pm_ctx)).cfg).multi_sap_allowed_on_same_band = multi_sap_allowed_on_same_band;
    return (0 as u32);
}

// source line 248
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_multi_sap_allowed_on_same_band(mut psoc: *mut wlan_objmgr_psoc, mut multi_sap_allowed_on_same_band: *mut bool) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_ctx is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_get_multi_sap_allowed_on_same_band\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(multi_sap_allowed_on_same_band)) = ((*(pm_ctx)).cfg).multi_sap_allowed_on_same_band;
    return (0 as u32);
}

// source line 265
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_set_original_bw_for_sap_restart(mut psoc: *mut wlan_objmgr_psoc, mut use_sap_original_bw: bool) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_ctx is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_set_original_bw_for_sap_restart\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ((*(pm_ctx)).cfg).use_sap_original_bw = use_sap_original_bw;
    return (0 as u32);
}

// source line 281
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_original_bw_for_sap_restart(mut psoc: *mut wlan_objmgr_psoc, mut use_sap_original_bw: *mut bool) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_ctx is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_get_original_bw_for_sap_restart\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(use_sap_original_bw)) = ((*(pm_ctx)).cfg).use_sap_original_bw;
    return (0 as u32);
}

// source line 297
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_dfs_sta_sap_go_scc_movement(mut psoc: *mut wlan_objmgr_psoc, mut move_sap_go_first: *mut bool) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_ctx is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_get_dfs_sta_sap_go_scc_movement\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(move_sap_go_first)) = ((*(pm_ctx)).cfg).move_sap_go_1st_on_dfs_sta_csa;
    return (0 as u32);
}

// source line 313
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_update_dfs_master_dynamic_enabled(mut psoc: *mut wlan_objmgr_psoc, mut always_update_target: bool, mut des_chan: *mut wlan_channel) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut sta_5g_freqs: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut ap_5g_freqs: [u32; 8] = core::mem::zeroed::<[u32; 8]>();
    let mut ap_ch_flagext: [u16; 8] = core::mem::zeroed::<[u16; 8]>();
    let mut num_5g_sta: u32 = 0 as u32;
    let mut num_5g_ap: u32 = 0 as u32;
    let mut sta_on_5g: bool = false;
    let mut sta_on_2g: bool = false;
    let mut ap_on_5g: bool = false;
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut enable: bool = false;
    let mut curr_enabled: bool = false;
    '__lbl_end: {
        num_5g_sta = (0 as u32);
        num_5g_ap = (0 as u32);
        sta_on_5g = ((0 as i32)) != 0;
        sta_on_2g = ((0 as i32)) != 0;
        ap_on_5g = ((0 as i32)) != 0;
        enable = ((1 as i32)) != 0;
        pm_ctx = policy_mgr_get_context(psoc);
        if (!(!(pm_ctx).is_null())) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_ctx is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_update_dfs_master_dynamic_enabled\0".as_ptr()) as *const u8));
            return ((1 as i32)) != 0;
        }
        if (!((((*(pm_ctx)).cfg).sta_sap_scc_on_dfs_chnl) != 0)) {
            enable = ((1 as i32)) != 0;
            break '__lbl_end;
        }
        if ((((((*(pm_ctx)).cfg).sta_sap_scc_on_dfs_chnl) as i32)) == ((1 as i32))) {
            enable = ((0 as i32)) != 0;
            break '__lbl_end;
        }
        if ((((((*(pm_ctx)).cfg).sta_sap_scc_on_dfs_chnl) as i32)) != ((2 as i32))) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"sta_sap_scc_on_dfs_chnl %d unknown\0".as_ptr()) as *const u8), ((((*(pm_ctx)).cfg).sta_sap_scc_on_dfs_chnl) as i32));
            enable = ((1 as i32)) != 0;
            break '__lbl_end;
        }
        if ((!(des_chan).is_null()) && ((((wlan_reg_is_5ghz_ch_freq((((*(des_chan)).ch_freq) as u32))) as i32)) != 0)) {
            (*((((&raw mut (ap_5g_freqs))) as *mut u32)).wrapping_offset((num_5g_ap) as isize)) = (((*(des_chan)).ch_freq) as u32);
            (*((((&raw mut (ap_ch_flagext))) as *mut u16)).wrapping_offset(({ let __old = num_5g_ap; let __nv = (__old).wrapping_add(1); num_5g_ap = __nv; __old }) as isize)) = (*(des_chan)).ch_flagext;
        }
        qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
                if (!(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).in_use)) {
                    continue '__kf_loop_1;
                }
                if ((((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).mode) == ((((1 as i32)) as u32)))) || (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).mode) == ((((3 as i32)) as u32)))))) && ((((wlan_reg_is_5ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).freq)) as i32)) != 0)) {
                    (*((((&raw mut (ap_5g_freqs))) as *mut u32)).wrapping_offset((num_5g_ap) as isize)) = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).freq;
                    (*((((&raw mut (ap_ch_flagext))) as *mut u16)).wrapping_offset(({ let __old = num_5g_ap; let __nv = (__old).wrapping_add(1); num_5g_ap = __nv; __old }) as isize)) = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).ch_flagext;
                    ap_on_5g = ((1 as i32)) != 0;
                    continue '__kf_loop_1;
                }
                if (!(((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).mode) == ((0 as u32)))) || (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).mode) == ((((2 as i32)) as u32))))))) {
                    continue '__kf_loop_1;
                }
                if wlan_reg_is_5ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).freq) {
                    sta_on_5g = ((1 as i32)) != 0;
                    (*((((&raw mut (sta_5g_freqs))) as *mut u32)).wrapping_offset(({ let __old = num_5g_sta; let __nv = (__old).wrapping_add(1); num_5g_sta = __nv; __old }) as isize)) = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).freq;
                } else {
                    sta_on_2g = ((1 as i32)) != 0;
                }
            }
        }
        qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
        if (((((policy_mgr_is_hw_dbs_capable(psoc)) as i32)) != 0) && ((!(sta_on_5g)))) {
            enable = ((1 as i32)) != 0;
        } else {
            if (((!(sta_on_5g))) && ((!(sta_on_2g)))) {
                enable = ((1 as i32)) != 0;
            } else {
                enable = ((0 as i32)) != 0;
            }
        }
        if policy_mgr_is_hw_sbs_capable(psoc) {
            enable = ((1 as i32)) != 0;
            {
                i = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (num_5g_sta))) { break '__kf_loop_2; }
                    {
                        j = (0 as u32);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((j) < (num_5g_ap))) { break '__kf_loop_3; }
                            if (((((policy_mgr_2_freq_always_on_same_mac(psoc, (*((((&raw mut (sta_5g_freqs))) as *mut u32)).wrapping_offset((i) as isize)), (*((((&raw mut (ap_5g_freqs))) as *mut u32)).wrapping_offset((j) as isize)))) as i32)) != 0) && (((((((*((((&raw mut (ap_ch_flagext))) as *mut u16)).wrapping_offset((j) as isize))) as i32)) & ((6 as i32)))) != 0)) {
                                __qdf_trace_noop((((79 as i32)) as u32), ((b"sta %d ap(dfs) %d on same mac\0".as_ptr()) as *const u8), (*((((&raw mut (sta_5g_freqs))) as *mut u32)).wrapping_offset((i) as isize)), (*((((&raw mut (ap_5g_freqs))) as *mut u32)).wrapping_offset((j) as isize)));
                                enable = ((0 as i32)) != 0;
                                break '__kf_loop_3;
                            }
                        }
                    }
                }
            }
        }
    } // label: end
    curr_enabled = (!((*(pm_ctx)).dynamic_dfs_master_disabled));
    (*(pm_ctx)).dynamic_dfs_master_disabled = (!(enable));
    if (!(enable)) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"sta_sap_scc_on_dfs_chnl %d sta_on_2g %d sta_on_5g %d enable %d curr %d\0".as_ptr()) as *const u8), ((((*(pm_ctx)).cfg).sta_sap_scc_on_dfs_chnl) as i32), ((sta_on_2g) as i32), ((sta_on_5g) as i32), ((enable) as i32), ((curr_enabled) as i32));
    }
    if ((((((curr_enabled) as i32)) != (((enable) as i32)))) && ((((ap_on_5g) as i32)) != 0)) {
        always_update_target = ((1 as i32)) != 0;
    }
    if always_update_target {
        tgt_dfs_radar_enable((*(pm_ctx)).pdev, (0 as i32), (0 as u32), enable);
    }
    return enable;
    false
}

// source line 429
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_dfs_master_dynamic_enabled(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_ctx is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_get_dfs_master_dynamic_enabled\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    if (*(pm_ctx)).dynamic_dfs_master_disabled {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"sta_sap_scc_on_dfs_chnl %d enable %d\0".as_ptr()) as *const u8), ((((*(pm_ctx)).cfg).sta_sap_scc_on_dfs_chnl) as i32), (((!((*(pm_ctx)).dynamic_dfs_master_disabled))) as i32));
    }
    return (!((*(pm_ctx)).dynamic_dfs_master_disabled));
}

// source line 449
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_dfs_master_cfg_changed(mut psoc: *mut wlan_objmgr_psoc, mut dfs_master_capable: bool) {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut cfg: *mut policy_mgr_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_cfg);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_ctx is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_dfs_master_cfg_changed\0".as_ptr()) as *const u8));
        return;
    }
    cfg = (((&raw mut (*(pm_ctx)).cfg)) as *mut policy_mgr_cfg);
    (*(cfg)).sta_sap_scc_on_dfs_chnl = (((*(cfg_psoc_get_values(psoc))).__CFG_STA_SAP_SCC_ON_DFS_CHAN_internal) as u8);
    if (!(dfs_master_capable)) {
        (*(cfg)).sta_sap_scc_on_dfs_chnl = (0 as u8);
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"sta_sap_scc_on_dfs_chnl %d, dfs_master_capable %d\0".as_ptr()) as *const u8), (((*(cfg)).sta_sap_scc_on_dfs_chnl) as i32), ((dfs_master_capable) as i32));
}

// source line 472
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_can_skip_radar_event(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_ctx is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_get_can_skip_radar_event\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (*(pm_ctx)).dynamic_dfs_master_disabled;
}

// source line 487
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_sta_sap_scc_lte_coex_chnl(mut psoc: *mut wlan_objmgr_psoc, mut sta_sap_scc_lte_coex: *mut u8) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_ctx is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_get_sta_sap_scc_lte_coex_chnl\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(sta_sap_scc_lte_coex)) = ((*(pm_ctx)).cfg).sta_sap_scc_on_lte_coex_chnl;
    return (0 as u32);
}

// source line 502
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_sap_mandt_chnl(mut psoc: *mut wlan_objmgr_psoc, mut sap_mandt_chnl: *mut u8) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_ctx is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_get_sap_mandt_chnl\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(sap_mandt_chnl)) = ((*(pm_ctx)).cfg).sap_mandatory_chnl_enable;
    return (0 as u32);
}

// source line 517
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_sap_force_20mhz_for_country_id(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut freq: u32) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut force_sap_20mhz_cc_id: bool = false;
    let mut country_code: [u8; 3] = { let mut __init: [u8; 3] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut opmode: u32 = 0 as u32;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_ctx is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_get_sap_force_20mhz_for_country_id\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_get_sap_force_20mhz_for_country_id\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    opmode = wlan_vdev_mlme_get_opmode(vdev);
    if ((opmode) != ((((1 as i32)) as u32))) {
        return ((0 as i32)) != 0;
    }
    force_sap_20mhz_cc_id = ((*(pm_ctx)).cfg).force_sap_20mhz_cc_id;
    wlan_reg_get_cc_and_src(psoc, (((&raw mut (country_code))) as *mut u8));
    if (((((((wlan_reg_is_5ghz_unii3_chan_freq(freq)) as i32)) != 0) && ((!((qdf_mem_cmp((((((&raw mut (country_code))) as *mut u8)) as *const core::ffi::c_void), ((b"ID\0".as_ptr()) as *const core::ffi::c_void), (((2 as i32)) as u64))) != 0))))) && ((((force_sap_20mhz_cc_id) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 558
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_indoor_chnl_marking(mut psoc: *mut wlan_objmgr_psoc, mut indoor_chnl_marking: *mut u8) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_ctx is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_get_indoor_chnl_marking\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(indoor_chnl_marking)) = ((*(pm_ctx)).cfg).mark_indoor_chnl_disable;
    return (0 as u32);
}

// source line 573
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_mcc_scc_switch(mut psoc: *mut wlan_objmgr_psoc, mut mcc_scc_switch: *mut u8) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_ctx is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_get_mcc_scc_switch\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(mcc_scc_switch)) = ((*(pm_ctx)).cfg).mcc_to_scc_switch;
    return (0 as u32);
}

// source line 588
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_sys_pref(mut psoc: *mut wlan_objmgr_psoc, mut sys_pref: *mut u8) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_ctx is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_get_sys_pref\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(sys_pref)) = ((*(pm_ctx)).cfg).sys_pref;
    return (0 as u32);
}

// source line 603
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_set_sys_pref(mut psoc: *mut wlan_objmgr_psoc, mut sys_pref: u8) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_ctx is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_set_sys_pref\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ((*(pm_ctx)).cfg).sys_pref = sys_pref;
    return (0 as u32);
}

// source line 618
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_conc_rule1(mut psoc: *mut wlan_objmgr_psoc, mut conc_rule1: *mut u8) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_ctx is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_get_conc_rule1\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(conc_rule1)) = ((*(pm_ctx)).cfg).conc_rule1;
    return (0 as u32);
}

// source line 633
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_conc_rule2(mut psoc: *mut wlan_objmgr_psoc, mut conc_rule2: *mut u8) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_ctx is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_get_conc_rule2\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(conc_rule2)) = ((*(pm_ctx)).cfg).conc_rule2;
    return (0 as u32);
}

// source line 648
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_chnl_select_plcy(mut psoc: *mut wlan_objmgr_psoc, mut chnl_select_plcy: *mut u32) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_ctx is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_get_chnl_select_plcy\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(chnl_select_plcy)) = ((*(pm_ctx)).cfg).chnl_select_plcy;
    return (0 as u32);
}

// source line 663
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_set_ch_select_plcy(mut psoc: *mut wlan_objmgr_psoc, mut ch_select_policy: u32) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_ctx is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_set_ch_select_plcy\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ((*(pm_ctx)).cfg).chnl_select_plcy = ch_select_policy;
    return (0 as u32);
}

// source line 678
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_set_dynamic_mcc_adaptive_sch(mut psoc: *mut wlan_objmgr_psoc, mut dynamic_mcc_adaptive_sched: bool) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_ctx is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_set_dynamic_mcc_adaptive_sch\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(pm_ctx)).dynamic_mcc_adaptive_sched = dynamic_mcc_adaptive_sched;
    return (0 as u32);
}

// source line 694
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_dynamic_mcc_adaptive_sch(mut psoc: *mut wlan_objmgr_psoc, mut dynamic_mcc_adaptive_sched: *mut bool) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_ctx is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_get_dynamic_mcc_adaptive_sch\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(dynamic_mcc_adaptive_sched)) = (*(pm_ctx)).dynamic_mcc_adaptive_sched;
    return (0 as u32);
}

// source line 710
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_mcc_adaptive_sch(mut psoc: *mut wlan_objmgr_psoc, mut enable_mcc_adaptive_sch: *mut bool) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_ctx is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_get_mcc_adaptive_sch\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(enable_mcc_adaptive_sch)) = ((*(pm_ctx)).cfg).enable_mcc_adaptive_sch;
    return (0 as u32);
}

// source line 725
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_sta_cxn_5g_band(mut psoc: *mut wlan_objmgr_psoc, mut enable_sta_cxn_5g_band: *mut u8) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_ctx is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_get_sta_cxn_5g_band\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(enable_sta_cxn_5g_band)) = ((*(pm_ctx)).cfg).enable_sta_cxn_5g_band;
    return (0 as u32);
}

// source line 740
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_update_new_hw_mode_index(mut psoc: *mut wlan_objmgr_psoc, mut new_hw_mode_index: u32) {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_update_new_hw_mode_index\0".as_ptr()) as *const u8));
        return;
    }
    (*(pm_ctx)).new_hw_mode_index = new_hw_mode_index;
}

// source line 753
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_update_old_hw_mode_index(mut psoc: *mut wlan_objmgr_psoc, mut old_hw_mode_index: u32) {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_update_old_hw_mode_index\0".as_ptr()) as *const u8));
        return;
    }
    (*(pm_ctx)).old_hw_mode_index = old_hw_mode_index;
}

// source line 766
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_update_hw_mode_index(mut psoc: *mut wlan_objmgr_psoc, mut new_hw_mode_index: u32) {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_update_hw_mode_index\0".as_ptr()) as *const u8));
        return;
    }
    if (((((65535 as i32)) as u32)) == ((*(pm_ctx)).new_hw_mode_index)) {
        (*(pm_ctx)).new_hw_mode_index = new_hw_mode_index;
    } else {
        (*(pm_ctx)).old_hw_mode_index = (*(pm_ctx)).new_hw_mode_index;
        (*(pm_ctx)).new_hw_mode_index = new_hw_mode_index;
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"Updated: old_hw_mode_index:%d new_hw_mode_index:%d\0".as_ptr()) as *const u8), (*(pm_ctx)).old_hw_mode_index, (*(pm_ctx)).new_hw_mode_index);
}

// source line 795
unsafe extern "C" fn policy_mgr_get_num_of_setbits_from_bitmask(mut mask: u32) -> u32 {
    let mut num_of_setbits: u32 = (0 as u32);
    '__kf_loop_1: while (mask) != 0 {
        { let __old = mask; let __nv = (__old & (((mask).wrapping_sub((((1 as i32)) as u32))))); mask = __nv; __nv };
        { let __old = num_of_setbits; let __nv = (__old).wrapping_add(1); num_of_setbits = __nv; __old };
    }
    return num_of_setbits;
}

// source line 815
unsafe extern "C" fn policy_mgr_map_wmi_channel_width_to_hw_mode_bw(mut width: u32) -> u32 {
    match ((width) as i128) {
        0 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        1 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        6 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        9 => '__kf_sw_1: {
            return (((8 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    return (0 as u32);
}

// source line 844
unsafe extern "C" fn policy_mgr_get_hw_mode_params(mut caps: *mut wlan_psoc_host_mac_phy_caps, mut info: *mut policy_mgr_mac_ss_bw_info) {
    let mut max_5g_freq: u32 = 0 as u32;
    if (!(!(caps).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid capabilities\0".as_ptr()) as *const u8), ((b"policy_mgr_get_hw_mode_params\0".as_ptr()) as *const u8));
        return;
    }
    (*(info)).mac_tx_stream = policy_mgr_get_num_of_setbits_from_bitmask((if (((*(caps)).tx_chain_mask_2G) > ((*(caps)).tx_chain_mask_5G)) { (*(caps)).tx_chain_mask_2G } else { (*(caps)).tx_chain_mask_5G }));
    (*(info)).mac_rx_stream = policy_mgr_get_num_of_setbits_from_bitmask((if (((*(caps)).rx_chain_mask_2G) > ((*(caps)).rx_chain_mask_5G)) { (*(caps)).rx_chain_mask_2G } else { (*(caps)).rx_chain_mask_5G }));
    (*(info)).mac_bw = policy_mgr_map_wmi_channel_width_to_hw_mode_bw((if (((*(caps)).max_bw_supported_2G) > ((*(caps)).max_bw_supported_5G)) { (*(caps)).max_bw_supported_2G } else { (*(caps)).max_bw_supported_5G }));
    (*(info)).mac_band_cap = (*(caps)).supported_bands;
    if ((((*(caps)).supported_bands) & ((((2 as i32)) as u32)))) != 0 {
        max_5g_freq = (if (((wlan_reg_max_6ghz_chan_freq()) as i32)) != 0 { ((wlan_reg_max_6ghz_chan_freq()) as u32) } else { wlan_reg_max_5ghz_chan_freq() });
        max_5g_freq = (if (((*(caps)).reg_cap_ext).high_5ghz_chan) != 0 { (if ((((*(caps)).reg_cap_ext).high_5ghz_chan) < (max_5g_freq)) { ((*(caps)).reg_cap_ext).high_5ghz_chan } else { max_5g_freq }) } else { max_5g_freq });
        (*(info)).support_6ghz_band = ((max_5g_freq) > (((wlan_reg_min_6ghz_chan_freq()) as u32)));
    }
}

// source line 878
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_update_nss_req(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut tgt_hdl: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    let mut tmp: *mut wlan_psoc_host_mac_phy_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_mac_phy_caps);
    let mut info: *mut tgt_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tgt_info);
    let mut mac_ss_bw_info: policy_mgr_mac_ss_bw_info = core::mem::zeroed::<policy_mgr_mac_ss_bw_info>();
    let mut i: u8 = 0 as u8;
    let mut mac_found: u8 = (0 as u8);
    let mut lmac_id: u32 = 0 as u32;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_update_nss_req\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    tgt_hdl = wlan_psoc_get_tgt_if_handle(psoc);
    if (!(!(tgt_hdl).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tgt_hdl not found\0".as_ptr()) as *const u8), ((b"policy_mgr_update_nss_req\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    info = (((&raw mut (*(tgt_hdl)).info)) as *mut tgt_info);
    lmac_id = policy_mgr_mode_get_macid_by_vdev_id(psoc, ((vdev_id) as u32));
    if ((lmac_id) == ((((255 as i32)) as u32))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mac_id not found\0".as_ptr()) as *const u8), ((b"policy_mgr_update_nss_req\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(pm_ctx)).num_dbs_hw_modes))) { break '__kf_loop_1; }
            tmp = (((((((&raw mut (*(info)).mac_phy_cap)) as *mut wlan_psoc_host_mac_phy_caps)).wrapping_offset((i) as isize))) as *mut wlan_psoc_host_mac_phy_caps);
            if (((*(tmp)).lmac_id) != (lmac_id)) {
                continue '__kf_loop_1;
            }
            policy_mgr_get_hw_mode_params(tmp, (((&raw mut (mac_ss_bw_info))) as *mut policy_mgr_mac_ss_bw_info));
            mac_found = (((1 as i32)) as u8);
            break '__kf_loop_1;
        }
    }
    if (!((mac_found) != 0)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mac_id : %d not found\0".as_ptr()) as *const u8), ((b"policy_mgr_update_nss_req\0".as_ptr()) as *const u8), lmac_id);
        return (((16 as i32)) as u32);
    }
    return ((((*(pm_ctx)).hdd_cbacks).wlan_set_tx_rx_nss_cb).unwrap_unchecked())(psoc, vdev_id, (((mac_ss_bw_info).mac_tx_stream) as u8), (((mac_ss_bw_info).mac_rx_stream) as u8));
}

// source line 946
unsafe extern "C" fn policy_mgr_set_hw_mode_params(mut psoc: *mut wlan_objmgr_psoc, mut mac0_ss_bw_info: policy_mgr_mac_ss_bw_info, mut mac1_ss_bw_info: policy_mgr_mac_ss_bw_info, mut pos: u32, mut hw_mode_id: u32, mut dbs_mode: u32, mut sbs_mode: u32, mut emlsr_mode: u64) {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut legacy_hwmode_lst: u64 = 0 as u64;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_set_hw_mode_params\0".as_ptr()) as *const u8));
        return;
    }
    {
        { let __lp = (((((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((pos) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old & ((((!((4026531840 as u32)))) as u64))); *__lp = __nv; __nv };
        { let __lp = (((((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((pos) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old | ((((((((mac0_ss_bw_info).mac_tx_stream) & ((15 as u32)))) << (((28 as i32)) as u32))) as u64))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((pos) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old & ((((!((251658240 as u32)))) as u64))); *__lp = __nv; __nv };
        { let __lp = (((((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((pos) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old | ((((((((mac0_ss_bw_info).mac_rx_stream) & ((15 as u32)))) << (((24 as i32)) as u32))) as u64))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((pos) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old & ((((!((61440 as u32)))) as u64))); *__lp = __nv; __nv };
        { let __lp = (((((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((pos) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old | ((((((((mac0_ss_bw_info).mac_bw) & ((15 as u32)))) << (((12 as i32)) as u32))) as u64))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((pos) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old & ((((!((15728640 as u32)))) as u64))); *__lp = __nv; __nv };
        { let __lp = (((((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((pos) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old | ((((((((mac1_ss_bw_info).mac_tx_stream) & ((15 as u32)))) << (((20 as i32)) as u32))) as u64))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((pos) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old & ((((!((983040 as u32)))) as u64))); *__lp = __nv; __nv };
        { let __lp = (((((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((pos) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old | ((((((((mac1_ss_bw_info).mac_rx_stream) & ((15 as u32)))) << (((16 as i32)) as u32))) as u64))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((pos) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old & ((((!((3840 as u32)))) as u64))); *__lp = __nv; __nv };
        { let __lp = (((((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((pos) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old | ((((((((mac1_ss_bw_info).mac_bw) & ((15 as u32)))) << (((8 as i32)) as u32))) as u64))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((pos) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old & ((((!((128 as u32)))) as u64))); *__lp = __nv; __nv };
        { let __lp = (((((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((pos) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old | (((((((dbs_mode) & ((1 as u32)))) << (((7 as i32)) as u32))) as u64))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((pos) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old & ((((!((64 as u32)))) as u64))); *__lp = __nv; __nv };
        { let __lp = (((((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((pos) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old | ((0 as u64))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((pos) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old & ((((!((32 as u32)))) as u64))); *__lp = __nv; __nv };
        { let __lp = (((((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((pos) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old | (((((((sbs_mode) & ((1 as u32)))) << (((5 as i32)) as u32))) as u64))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((pos) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old & ((((!((24 as u32)))) as u64))); *__lp = __nv; __nv };
        { let __lp = (((((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((pos) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old | ((((((((mac0_ss_bw_info).mac_band_cap) & ((3 as u32)))) << (((3 as i32)) as u32))) as u64))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((pos) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old & ((((!((7 as u32)))) as u64))); *__lp = __nv; __nv };
        { let __lp = (((((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((pos) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old | (((((hw_mode_id) & ((7 as u32)))) as u64))); *__lp = __nv; __nv };
    }
    legacy_hwmode_lst = (*(((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((pos) as isize));
    {
        (*(((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((pos) as isize)) = (((((*(((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((pos) as isize))) & ((18446744069414584320 as u64)))) >> (((32 as i32)) as u32));
        { let __lp = (((((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((pos) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old & ((((!((1 as i32)))) as u64))); *__lp = __nv; __nv };
        { let __lp = (((((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((pos) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old | (((emlsr_mode) & ((((1 as i32)) as u64))))); *__lp = __nv; __nv };
        (*(((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((pos) as isize)) = (((((*(((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((pos) as isize))) & ((((4294967295 as u32)) as u64)))) << (((32 as i32)) as u32));
        { let __lp = (((((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((pos) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old | (((legacy_hwmode_lst) & ((((4294967295 as u32)) as u64))))); *__lp = __nv; __nv };
    }
}

// source line 1001
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_radio_combinations(mut psoc: *mut wlan_objmgr_psoc, mut comb: *mut radio_combination, mut comb_max: u32, mut comb_num: *mut u32) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut radio_comb: *mut radio_combination = (core::ptr::null_mut::<core::ffi::c_void>() as *mut radio_combination);
    let mut i: u32 = 0 as u32;
    let mut dbs_or_sbs_enabled: bool = ((0 as i32)) != 0;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_radio_combinations\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(comb_num)) = (0 as u32);
    if (((((policy_mgr_is_hw_dbs_capable(psoc)) as i32)) != 0) || ((((policy_mgr_is_hw_sbs_capable(psoc)) as i32)) != 0)) {
        dbs_or_sbs_enabled = ((1 as i32)) != 0;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(pm_ctx)).radio_comb_num))) { break '__kf_loop_1; }
            radio_comb = (((((((&raw mut (*(pm_ctx)).radio_combinations)) as *mut radio_combination)).wrapping_offset((i) as isize))) as *mut radio_combination);
            if (((!(dbs_or_sbs_enabled))) && ((((*(radio_comb)).hw_mode) != ((0 as u32))))) {
                continue '__kf_loop_1;
            }
            if (((*(comb_num))) >= (comb_max)) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: out of buffer %d max %d\0".as_ptr()) as *const u8), ((b"policy_mgr_get_radio_combinations\0".as_ptr()) as *const u8), (*(pm_ctx)).radio_comb_num, comb_max);
                return (((16 as i32)) as u32);
            }
            __qdf_trace_noop((((79 as i32)) as u32), ((b"radio %d: mode %d mac0 (0x%x, 0x%x), mac1 (0x%x 0x%x)\0".as_ptr()) as *const u8), (*(comb_num)), (*(radio_comb)).hw_mode, (((*((((&raw mut (*(radio_comb)).band_mask)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (*(radio_comb)).antenna)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (*(radio_comb)).band_mask)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (*(radio_comb)).antenna)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32));
            qdf_mem_copy(((((((comb).wrapping_offset(((*(comb_num))) as isize))) as *mut radio_combination)) as *mut core::ffi::c_void), ((radio_comb) as *const core::ffi::c_void), (((8u64)) as u32));
            { let __lp = (comb_num) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
    }
    return (0 as u32);
}

// source line 1056
unsafe extern "C" fn policy_mgr_add_radio_comb(mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut radio: *mut radio_combination) {
    let mut i: u32 = 0 as u32;
    let mut comb: *mut radio_combination = (core::ptr::null_mut::<core::ffi::c_void>() as *mut radio_combination);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(pm_ctx)).radio_comb_num))) { break '__kf_loop_1; }
            comb = (((((((&raw mut (*(pm_ctx)).radio_combinations)) as *mut radio_combination)).wrapping_offset((i) as isize))) as *mut radio_combination);
            if (((((((((((*(radio)).hw_mode) == ((*(comb)).hw_mode))) && ((((((*((((&raw mut (*(radio)).band_mask)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((((*((((&raw mut (*(comb)).band_mask)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)))))) && ((((((*((((&raw mut (*(radio)).band_mask)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((((*((((&raw mut (*(comb)).band_mask)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)))))) && ((((((*((((&raw mut (*(radio)).antenna)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((((*((((&raw mut (*(comb)).antenna)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)))))) && ((((((*((((&raw mut (*(radio)).antenna)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((((*((((&raw mut (*(comb)).antenna)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32))))) {
                return;
            }
        }
    }
    if (((*(pm_ctx)).radio_comb_num) == ((((16 as i32)) as u32))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: radio combination overflow %d\0".as_ptr()) as *const u8), ((b"policy_mgr_add_radio_comb\0".as_ptr()) as *const u8), (*(pm_ctx)).radio_comb_num);
        return;
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"radio %d: mode %d mac0 (0x%x, 0x%x), mac1 (0x%x 0x%x)\0".as_ptr()) as *const u8), (*(pm_ctx)).radio_comb_num, (*(radio)).hw_mode, (((*((((&raw mut (*(radio)).band_mask)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (*(radio)).antenna)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (*(radio)).band_mask)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (*(radio)).antenna)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32));
    qdf_mem_copy((((((((((&raw mut (*(pm_ctx)).radio_combinations)) as *mut radio_combination)).wrapping_offset(((*(pm_ctx)).radio_comb_num) as isize))) as *mut radio_combination)) as *mut core::ffi::c_void), ((radio) as *const core::ffi::c_void), (((8u64)) as u32));
    { let __lp = ((&raw mut (*(pm_ctx)).radio_comb_num)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
}

// source line 1114
unsafe extern "C" fn policy_mgr_update_radio_combination_matrix(mut psoc: *mut wlan_objmgr_psoc, mut mac0_ss_bw_info: policy_mgr_mac_ss_bw_info, mut mac1_ss_bw_info: policy_mgr_mac_ss_bw_info, mut dbs_mode: u32, mut sbs_mode: u32) {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut radio: radio_combination = core::mem::zeroed::<radio_combination>();
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_update_radio_combination_matrix\0".as_ptr()) as *const u8));
        return;
    }
    if (((!((dbs_mode) != 0))) && ((!((sbs_mode) != 0)))) {
        if ((((mac0_ss_bw_info).mac_band_cap) & ((((1 as i32)) as u32)))) != 0 {
            {
                (*((((&raw mut (radio))) as *mut radio_combination))).hw_mode = (0 as u32);
                (*((((&raw mut (*((((&raw mut (radio))) as *mut radio_combination))).band_mask)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((1 as u64)) as u8);
                (*((((&raw mut (*((((&raw mut (radio))) as *mut radio_combination))).band_mask)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
                (*((((&raw mut (*((((&raw mut (radio))) as *mut radio_combination))).antenna)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((mac0_ss_bw_info).mac_tx_stream) as u8);
                (*((((&raw mut (*((((&raw mut (radio))) as *mut radio_combination))).antenna)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
            }
            policy_mgr_add_radio_comb(pm_ctx, (((&raw mut (radio))) as *mut radio_combination));
        }
        if ((((mac0_ss_bw_info).mac_band_cap) & ((((2 as i32)) as u32)))) != 0 {
            {
                (*((((&raw mut (radio))) as *mut radio_combination))).hw_mode = (0 as u32);
                (*((((&raw mut (*((((&raw mut (radio))) as *mut radio_combination))).band_mask)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((2 as u64)) as u8);
                (*((((&raw mut (*((((&raw mut (radio))) as *mut radio_combination))).band_mask)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
                (*((((&raw mut (*((((&raw mut (radio))) as *mut radio_combination))).antenna)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((mac0_ss_bw_info).mac_tx_stream) as u8);
                (*((((&raw mut (*((((&raw mut (radio))) as *mut radio_combination))).antenna)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
            }
            policy_mgr_add_radio_comb(pm_ctx, (((&raw mut (radio))) as *mut radio_combination));
            if (mac0_ss_bw_info).support_6ghz_band {
                {
                    (*((((&raw mut (radio))) as *mut radio_combination))).hw_mode = (0 as u32);
                    (*((((&raw mut (*((((&raw mut (radio))) as *mut radio_combination))).band_mask)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((4 as u64)) as u8);
                    (*((((&raw mut (*((((&raw mut (radio))) as *mut radio_combination))).band_mask)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
                    (*((((&raw mut (*((((&raw mut (radio))) as *mut radio_combination))).antenna)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((mac0_ss_bw_info).mac_tx_stream) as u8);
                    (*((((&raw mut (*((((&raw mut (radio))) as *mut radio_combination))).antenna)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
                }
                policy_mgr_add_radio_comb(pm_ctx, (((&raw mut (radio))) as *mut radio_combination));
            }
        }
        return;
    }
    if ((((((mac0_ss_bw_info).mac_band_cap) & ((((1 as i32)) as u32)))) != 0) && (((((mac1_ss_bw_info).mac_band_cap) & ((((2 as i32)) as u32)))) != 0)) {
        {
            (*((((&raw mut (radio))) as *mut radio_combination))).hw_mode = (((1 as i32)) as u32);
            (*((((&raw mut (*((((&raw mut (radio))) as *mut radio_combination))).band_mask)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((1 as u64)) as u8);
            (*((((&raw mut (*((((&raw mut (radio))) as *mut radio_combination))).band_mask)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((2 as u64)) as u8);
            (*((((&raw mut (*((((&raw mut (radio))) as *mut radio_combination))).antenna)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((mac0_ss_bw_info).mac_tx_stream) as u8);
            (*((((&raw mut (*((((&raw mut (radio))) as *mut radio_combination))).antenna)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((mac1_ss_bw_info).mac_tx_stream) as u8);
        }
        policy_mgr_add_radio_comb(pm_ctx, (((&raw mut (radio))) as *mut radio_combination));
        if (mac1_ss_bw_info).support_6ghz_band {
            {
                (*((((&raw mut (radio))) as *mut radio_combination))).hw_mode = (((1 as i32)) as u32);
                (*((((&raw mut (*((((&raw mut (radio))) as *mut radio_combination))).band_mask)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((1 as u64)) as u8);
                (*((((&raw mut (*((((&raw mut (radio))) as *mut radio_combination))).band_mask)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((4 as u64)) as u8);
                (*((((&raw mut (*((((&raw mut (radio))) as *mut radio_combination))).antenna)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((mac0_ss_bw_info).mac_tx_stream) as u8);
                (*((((&raw mut (*((((&raw mut (radio))) as *mut radio_combination))).antenna)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((mac1_ss_bw_info).mac_tx_stream) as u8);
            }
            policy_mgr_add_radio_comb(pm_ctx, (((&raw mut (radio))) as *mut radio_combination));
        }
    }
    if ((((((mac0_ss_bw_info).mac_band_cap) & ((((2 as i32)) as u32)))) != 0) && (((((mac1_ss_bw_info).mac_band_cap) & ((((1 as i32)) as u32)))) != 0)) {
        {
            (*((((&raw mut (radio))) as *mut radio_combination))).hw_mode = (((1 as i32)) as u32);
            (*((((&raw mut (*((((&raw mut (radio))) as *mut radio_combination))).band_mask)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((1 as u64)) as u8);
            (*((((&raw mut (*((((&raw mut (radio))) as *mut radio_combination))).band_mask)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((2 as u64)) as u8);
            (*((((&raw mut (*((((&raw mut (radio))) as *mut radio_combination))).antenna)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((mac1_ss_bw_info).mac_tx_stream) as u8);
            (*((((&raw mut (*((((&raw mut (radio))) as *mut radio_combination))).antenna)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((mac0_ss_bw_info).mac_tx_stream) as u8);
        }
        policy_mgr_add_radio_comb(pm_ctx, (((&raw mut (radio))) as *mut radio_combination));
        if (mac0_ss_bw_info).support_6ghz_band {
            {
                (*((((&raw mut (radio))) as *mut radio_combination))).hw_mode = (((1 as i32)) as u32);
                (*((((&raw mut (*((((&raw mut (radio))) as *mut radio_combination))).band_mask)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((1 as u64)) as u8);
                (*((((&raw mut (*((((&raw mut (radio))) as *mut radio_combination))).band_mask)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((4 as u64)) as u8);
                (*((((&raw mut (*((((&raw mut (radio))) as *mut radio_combination))).antenna)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((mac1_ss_bw_info).mac_tx_stream) as u8);
                (*((((&raw mut (*((((&raw mut (radio))) as *mut radio_combination))).antenna)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((mac0_ss_bw_info).mac_tx_stream) as u8);
            }
            policy_mgr_add_radio_comb(pm_ctx, (((&raw mut (radio))) as *mut radio_combination));
        }
    }
    if ((((((mac0_ss_bw_info).mac_band_cap) & ((((2 as i32)) as u32)))) != 0) && (((((mac1_ss_bw_info).mac_band_cap) & ((((2 as i32)) as u32)))) != 0)) {
        if (mac0_ss_bw_info).support_6ghz_band {
            {
                (*((((&raw mut (radio))) as *mut radio_combination))).hw_mode = (((2 as i32)) as u32);
                (*((((&raw mut (*((((&raw mut (radio))) as *mut radio_combination))).band_mask)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((2 as u64)) as u8);
                (*((((&raw mut (*((((&raw mut (radio))) as *mut radio_combination))).band_mask)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((4 as u64)) as u8);
                (*((((&raw mut (*((((&raw mut (radio))) as *mut radio_combination))).antenna)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((mac1_ss_bw_info).mac_tx_stream) as u8);
                (*((((&raw mut (*((((&raw mut (radio))) as *mut radio_combination))).antenna)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((mac0_ss_bw_info).mac_tx_stream) as u8);
            }
            policy_mgr_add_radio_comb(pm_ctx, (((&raw mut (radio))) as *mut radio_combination));
        } else {
            if (mac1_ss_bw_info).support_6ghz_band {
                {
                    (*((((&raw mut (radio))) as *mut radio_combination))).hw_mode = (((2 as i32)) as u32);
                    (*((((&raw mut (*((((&raw mut (radio))) as *mut radio_combination))).band_mask)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((2 as u64)) as u8);
                    (*((((&raw mut (*((((&raw mut (radio))) as *mut radio_combination))).band_mask)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((4 as u64)) as u8);
                    (*((((&raw mut (*((((&raw mut (radio))) as *mut radio_combination))).antenna)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((mac0_ss_bw_info).mac_tx_stream) as u8);
                    (*((((&raw mut (*((((&raw mut (radio))) as *mut radio_combination))).antenna)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((mac1_ss_bw_info).mac_tx_stream) as u8);
                }
                policy_mgr_add_radio_comb(pm_ctx, (((&raw mut (radio))) as *mut radio_combination));
            }
        }
    }
}

// source line 1196
unsafe extern "C" fn policy_mgr_update_24Ghz_freq_info(mut mac_range: *mut policy_mgr_freq_range, mut mac_cap: *mut wlan_psoc_host_mac_phy_caps) {
    (*(mac_range)).low_2ghz_freq = (if ((((*(mac_cap)).reg_cap_ext).low_2ghz_chan) > (wlan_reg_min_24ghz_chan_freq())) { ((*(mac_cap)).reg_cap_ext).low_2ghz_chan } else { wlan_reg_min_24ghz_chan_freq() });
    (*(mac_range)).high_2ghz_freq = (if (((*(mac_cap)).reg_cap_ext).high_2ghz_chan) != 0 { (if ((((*(mac_cap)).reg_cap_ext).high_2ghz_chan) < (wlan_reg_max_24ghz_chan_freq())) { ((*(mac_cap)).reg_cap_ext).high_2ghz_chan } else { wlan_reg_max_24ghz_chan_freq() }) } else { wlan_reg_max_24ghz_chan_freq() });
}

// source line 1208
unsafe extern "C" fn policy_mgr_update_5Ghz_freq_info(mut mac_range: *mut policy_mgr_freq_range, mut mac_cap: *mut wlan_psoc_host_mac_phy_caps) {
    let mut max_5g_freq: u32 = (if (((wlan_reg_max_6ghz_chan_freq()) as i32)) != 0 { ((wlan_reg_max_6ghz_chan_freq()) as u32) } else { wlan_reg_max_5ghz_chan_freq() });
    (*(mac_range)).low_5ghz_freq = (if ((((*(mac_cap)).reg_cap_ext).low_5ghz_chan) > (wlan_reg_min_5ghz_chan_freq())) { ((*(mac_cap)).reg_cap_ext).low_5ghz_chan } else { wlan_reg_min_5ghz_chan_freq() });
    (*(mac_range)).high_5ghz_freq = (if (((*(mac_cap)).reg_cap_ext).high_5ghz_chan) != 0 { (if ((((*(mac_cap)).reg_cap_ext).high_5ghz_chan) < (max_5g_freq)) { ((*(mac_cap)).reg_cap_ext).high_5ghz_chan } else { max_5g_freq }) } else { max_5g_freq });
}

// source line 1226
unsafe extern "C" fn policy_mgr_update_freq_info(mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut mac_cap: *mut wlan_psoc_host_mac_phy_caps, mut mode: u32, mut phy_id: u32) {
    let mut mac_range: *mut policy_mgr_freq_range = (((((((((((&raw mut ((*(pm_ctx)).hw_mode).freq_range_caps)) as *mut [policy_mgr_freq_range; 2])).wrapping_offset((mode) as isize))) as *mut policy_mgr_freq_range)).wrapping_offset((phy_id) as isize))) as *mut policy_mgr_freq_range);
    if ((((*(mac_cap)).supported_bands) & ((((1 as i32)) as u32)))) != 0 {
        policy_mgr_update_24Ghz_freq_info(mac_range, mac_cap);
    }
    if ((((*(mac_cap)).supported_bands) & ((((2 as i32)) as u32)))) != 0 {
        policy_mgr_update_5Ghz_freq_info(mac_range, mac_cap);
    }
}

// source line 1242
unsafe extern "C" fn policy_mgr_modify_sbs_freq(mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut phy_id: u8) -> u32 {
    let mut shared_phy_id: u8 = 0 as u8;
    let mut sbs_mac_range: *mut policy_mgr_freq_range = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_freq_range);
    let mut shared_mac_range: *mut policy_mgr_freq_range = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_freq_range);
    let mut non_shared_range: *mut policy_mgr_freq_range = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_freq_range);
    sbs_mac_range = (((((((((((&raw mut ((*(pm_ctx)).hw_mode).freq_range_caps)) as *mut [policy_mgr_freq_range; 2])).wrapping_offset(((2 as i32)) as isize))) as *mut policy_mgr_freq_range)).wrapping_offset((phy_id) as isize))) as *mut policy_mgr_freq_range);
    if ((((*(sbs_mac_range)).low_2ghz_freq) != 0) && (((*(sbs_mac_range)).low_5ghz_freq) != 0)) {
        return (0 as u32);
    }
    if ((((*(sbs_mac_range)).low_2ghz_freq) != 0) && ((!(((*(sbs_mac_range)).low_5ghz_freq) != 0)))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid DBS/SBS mode with only 2.4Ghz\0".as_ptr()) as *const u8), ((b"policy_mgr_modify_sbs_freq\0".as_ptr()) as *const u8));
        policy_mgr_dump_freq_range_per_mac(sbs_mac_range, (((2 as i32)) as u32));
        return (((4 as i32)) as u32);
    }
    non_shared_range = sbs_mac_range;
    shared_phy_id = (((if (((phy_id) as i32)) != 0 { (0 as i32) } else { (1 as i32) })) as u8);
    shared_mac_range = (((((((((((&raw mut ((*(pm_ctx)).hw_mode).freq_range_caps)) as *mut [policy_mgr_freq_range; 2])).wrapping_offset(((2 as i32)) as isize))) as *mut policy_mgr_freq_range)).wrapping_offset((shared_phy_id) as isize))) as *mut policy_mgr_freq_range);
    if (((*(shared_mac_range)).low_5ghz_freq) > ((*(non_shared_range)).low_5ghz_freq)) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"High 5Ghz shared\0".as_ptr()) as *const u8));
        if (((*(non_shared_range)).high_5ghz_freq) >= ((*(shared_mac_range)).low_5ghz_freq)) {
            (*(non_shared_range)).high_5ghz_freq = (if (((((*(shared_mac_range)).low_5ghz_freq).wrapping_sub((((10 as i32)) as u32)))) > ((*(non_shared_range)).low_5ghz_freq)) { (((*(shared_mac_range)).low_5ghz_freq).wrapping_sub((((10 as i32)) as u32))) } else { (*(non_shared_range)).low_5ghz_freq });
        }
    } else {
        if (((*(shared_mac_range)).high_5ghz_freq) < ((*(non_shared_range)).high_5ghz_freq)) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"LOW 5Ghz shared\0".as_ptr()) as *const u8));
            if (((*(shared_mac_range)).high_5ghz_freq) >= ((*(non_shared_range)).low_5ghz_freq)) {
                (*(non_shared_range)).low_5ghz_freq = (if (((((*(shared_mac_range)).high_5ghz_freq).wrapping_add((((10 as i32)) as u32)))) < ((*(non_shared_range)).high_5ghz_freq)) { (((*(shared_mac_range)).high_5ghz_freq).wrapping_add((((10 as i32)) as u32))) } else { (*(non_shared_range)).high_5ghz_freq });
            }
        } else {
            qdf_trace_msg((((79 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Invalid SBS range with all 5Ghz shared\0".as_ptr()) as *const u8), ((b"policy_mgr_modify_sbs_freq\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
    }
    return (0 as u32);
}

// source line 1308
unsafe extern "C" fn policy_mgr_get_highest_5ghz_freq_frm_range(mut range: *mut policy_mgr_freq_range) -> u32 {
    let mut phy_id: u8 = 0 as u8;
    let mut highest_freq: u32 = (0 as u32);
    let mut max_5g_freq: u32 = (if (((wlan_reg_max_6ghz_chan_freq()) as i32)) != 0 { ((wlan_reg_max_6ghz_chan_freq()) as u32) } else { wlan_reg_max_5ghz_chan_freq() });
    {
        phy_id = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = phy_id; let __nv = (__old).wrapping_add(1); phy_id = __nv; __old }; }
            if !(((((phy_id) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            if ((((*(range).wrapping_offset((phy_id) as isize))).high_5ghz_freq) > (highest_freq)) {
                highest_freq = ((*(range).wrapping_offset((phy_id) as isize))).high_5ghz_freq;
            }
        }
    }
    return (if (highest_freq) != 0 { highest_freq } else { max_5g_freq });
}

// source line 1325
unsafe extern "C" fn policy_mgr_get_lowest_5ghz_freq_frm_range(mut range: *mut policy_mgr_freq_range) -> u32 {
    let mut phy_id: u8 = 0 as u8;
    let mut lowest_freq: u32 = (0 as u32);
    {
        phy_id = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = phy_id; let __nv = (__old).wrapping_add(1); phy_id = __nv; __old }; }
            if !(((((phy_id) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            if (((((!((lowest_freq) != 0))) && ((((*(range).wrapping_offset((phy_id) as isize))).low_5ghz_freq) != 0))) || (((((*(range).wrapping_offset((phy_id) as isize))).low_5ghz_freq) < (lowest_freq)))) {
                lowest_freq = ((*(range).wrapping_offset((phy_id) as isize))).low_5ghz_freq;
            }
        }
    }
    return (if (lowest_freq) != 0 { lowest_freq } else { wlan_reg_min_5ghz_chan_freq() });
}

// source line 1340
unsafe extern "C" fn policy_mgr_fill_lower_share_sbs_freq(mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut sbs_range_sep: u16, mut ref_freq: *mut policy_mgr_freq_range) {
    let mut lower_sbs_freq_range: *mut policy_mgr_freq_range = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_freq_range);
    let mut phy_id: u8 = 0 as u8;
    lower_sbs_freq_range = (((((((&raw mut ((*(pm_ctx)).hw_mode).freq_range_caps)) as *mut [policy_mgr_freq_range; 2])).wrapping_offset(((4 as i32)) as isize))) as *mut policy_mgr_freq_range);
    {
        phy_id = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = phy_id; let __nv = (__old).wrapping_add(1); phy_id = __nv; __old }; }
            if !(((((phy_id) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            ((*(lower_sbs_freq_range).wrapping_offset((phy_id) as isize))).low_2ghz_freq = ((*(ref_freq).wrapping_offset((phy_id) as isize))).low_2ghz_freq;
            ((*(lower_sbs_freq_range).wrapping_offset((phy_id) as isize))).high_2ghz_freq = ((*(ref_freq).wrapping_offset((phy_id) as isize))).high_2ghz_freq;
            if (((*(lower_sbs_freq_range).wrapping_offset((phy_id) as isize))).low_2ghz_freq) != 0 {
                ((*(lower_sbs_freq_range).wrapping_offset((phy_id) as isize))).low_5ghz_freq = policy_mgr_get_lowest_5ghz_freq_frm_range(ref_freq);
                ((*(lower_sbs_freq_range).wrapping_offset((phy_id) as isize))).high_5ghz_freq = ((sbs_range_sep) as u32);
            } else {
                ((*(lower_sbs_freq_range).wrapping_offset((phy_id) as isize))).low_5ghz_freq = ((((((sbs_range_sep) as i32)).wrapping_add((10 as i32)))) as u32);
                ((*(lower_sbs_freq_range).wrapping_offset((phy_id) as isize))).high_5ghz_freq = policy_mgr_get_highest_5ghz_freq_frm_range(ref_freq);
            }
        }
    }
}

// source line 1372
unsafe extern "C" fn policy_mgr_fill_upper_share_sbs_freq(mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut sbs_range_sep: u16, mut ref_freq: *mut policy_mgr_freq_range) {
    let mut upper_sbs_freq_range: *mut policy_mgr_freq_range = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_freq_range);
    let mut phy_id: u8 = 0 as u8;
    upper_sbs_freq_range = (((((((&raw mut ((*(pm_ctx)).hw_mode).freq_range_caps)) as *mut [policy_mgr_freq_range; 2])).wrapping_offset(((3 as i32)) as isize))) as *mut policy_mgr_freq_range);
    {
        phy_id = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = phy_id; let __nv = (__old).wrapping_add(1); phy_id = __nv; __old }; }
            if !(((((phy_id) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            ((*(upper_sbs_freq_range).wrapping_offset((phy_id) as isize))).low_2ghz_freq = ((*(ref_freq).wrapping_offset((phy_id) as isize))).low_2ghz_freq;
            ((*(upper_sbs_freq_range).wrapping_offset((phy_id) as isize))).high_2ghz_freq = ((*(ref_freq).wrapping_offset((phy_id) as isize))).high_2ghz_freq;
            if (((*(upper_sbs_freq_range).wrapping_offset((phy_id) as isize))).low_2ghz_freq) != 0 {
                ((*(upper_sbs_freq_range).wrapping_offset((phy_id) as isize))).low_5ghz_freq = ((((((sbs_range_sep) as i32)).wrapping_add((10 as i32)))) as u32);
                ((*(upper_sbs_freq_range).wrapping_offset((phy_id) as isize))).high_5ghz_freq = policy_mgr_get_highest_5ghz_freq_frm_range(ref_freq);
            } else {
                ((*(upper_sbs_freq_range).wrapping_offset((phy_id) as isize))).low_5ghz_freq = policy_mgr_get_lowest_5ghz_freq_frm_range(ref_freq);
                ((*(upper_sbs_freq_range).wrapping_offset((phy_id) as isize))).high_5ghz_freq = ((sbs_range_sep) as u32);
            }
        }
    }
}

// source line 1404
unsafe extern "C" fn policy_mgr_both_phy_range_updated(mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut hwmode: u32) -> bool {
    let mut mac_range: *mut policy_mgr_freq_range = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_freq_range);
    let mut phy_id: u8 = 0 as u8;
    {
        phy_id = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = phy_id; let __nv = (__old).wrapping_add(1); phy_id = __nv; __old }; }
            if !(((((phy_id) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            mac_range = (((((((((((&raw mut ((*(pm_ctx)).hw_mode).freq_range_caps)) as *mut [policy_mgr_freq_range; 2])).wrapping_offset((hwmode) as isize))) as *mut policy_mgr_freq_range)).wrapping_offset((phy_id) as isize))) as *mut policy_mgr_freq_range);
            if (((!(((*(mac_range)).low_2ghz_freq) != 0))) && ((!(((*(mac_range)).low_5ghz_freq) != 0)))) {
                return ((0 as i32)) != 0;
            }
        }
    }
    return ((1 as i32)) != 0;
}

// source line 1422
unsafe extern "C" fn policy_mgr_update_sbs_freq_info(mut pm_ctx: *mut policy_mgr_psoc_priv_obj) {
    let mut sbs_range_sep: u16 = 0 as u16;
    let mut mac_range: *mut policy_mgr_freq_range = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_freq_range);
    let mut phy_id: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    mac_range = (((((((&raw mut ((*(pm_ctx)).hw_mode).freq_range_caps)) as *mut [policy_mgr_freq_range; 2])).wrapping_offset(((2 as i32)) as isize))) as *mut policy_mgr_freq_range);
    sbs_range_sep = ((((*(pm_ctx)).hw_mode).sbs_lower_band_end_freq) as u16);
    if (sbs_range_sep) != 0 {
        policy_mgr_fill_upper_share_sbs_freq(pm_ctx, sbs_range_sep, mac_range);
        policy_mgr_fill_lower_share_sbs_freq(pm_ctx, sbs_range_sep, mac_range);
        qdf_mem_zero(((mac_range) as *mut core::ffi::c_void), (((32 as u64)) as u32));
        return;
    }
    {
        phy_id = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = phy_id; let __nv = (__old).wrapping_add(1); phy_id = __nv; __old }; }
            if !(((((phy_id) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            status = policy_mgr_modify_sbs_freq(pm_ctx, phy_id);
            if (((0 as u32)) != (status)) {
                qdf_mem_zero(((mac_range) as *mut core::ffi::c_void), (((32 as u64)) as u32));
                break '__kf_loop_1;
            }
        }
    }
}

// source line 1461
unsafe extern "C" fn policy_mgr_update_dbs_freq_info(mut pm_ctx: *mut policy_mgr_psoc_priv_obj) {
    let mut mac_range: *mut policy_mgr_freq_range = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_freq_range);
    let mut phy_id: u8 = 0 as u8;
    mac_range = (((((((&raw mut ((*(pm_ctx)).hw_mode).freq_range_caps)) as *mut [policy_mgr_freq_range; 2])).wrapping_offset(((1 as i32)) as isize))) as *mut policy_mgr_freq_range);
    {
        phy_id = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = phy_id; let __nv = (__old).wrapping_add(1); phy_id = __nv; __old }; }
            if !(((((phy_id) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            if (((((*(mac_range).wrapping_offset((phy_id) as isize))).low_2ghz_freq) != 0) && ((((*(mac_range).wrapping_offset((phy_id) as isize))).low_5ghz_freq) != 0)) {
                ((*(mac_range).wrapping_offset((phy_id) as isize))).low_5ghz_freq = (0 as u32);
                ((*(mac_range).wrapping_offset((phy_id) as isize))).high_5ghz_freq = (0 as u32);
            }
        }
    }
}

// source line 1478
unsafe extern "C" fn policy_mgr_update_mac_freq_info(mut psoc: *mut wlan_objmgr_psoc, mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut hw_config_type: u32, mut phy_id: u32, mut mac_cap: *mut wlan_psoc_host_mac_phy_caps) {
    if ((phy_id) >= ((((2 as i32)) as u32))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mac more than two not supported: %d\0".as_ptr()) as *const u8), ((b"policy_mgr_update_mac_freq_info\0".as_ptr()) as *const u8), phy_id);
        return;
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"hw_mode_cfg: %d mac: %d band: 0x%x, SBS cutoff freq %d, 2Ghz: %d -> %d 5Ghz: %d -> %d\0".as_ptr()) as *const u8), hw_config_type, phy_id, (*(mac_cap)).supported_bands, ((*(pm_ctx)).hw_mode).sbs_lower_band_end_freq, ((*(mac_cap)).reg_cap_ext).low_2ghz_chan, ((*(mac_cap)).reg_cap_ext).high_2ghz_chan, ((*(mac_cap)).reg_cap_ext).low_5ghz_chan, ((*(mac_cap)).reg_cap_ext).high_5ghz_chan);
    match ((hw_config_type) as i128) {
        0 => '__kf_sw_1: {
            if (phy_id) != 0 {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"MAC Phy 1 is not supported\0".as_ptr()) as *const u8));
                break '__kf_sw_1;
            }
            policy_mgr_update_freq_info(pm_ctx, mac_cap, (0 as u32), phy_id);
            break '__kf_sw_1;
        },
        1 | 6 => '__kf_sw_1: {
            if (!(policy_mgr_both_phy_range_updated(pm_ctx, (((1 as i32)) as u32)))) {
                policy_mgr_update_freq_info(pm_ctx, mac_cap, (((1 as i32)) as u32), phy_id);
            }
            break '__kf_sw_1;
        },
        4 | 5 => '__kf_sw_1: {
            policy_mgr_update_freq_info(pm_ctx, mac_cap, (((1 as i32)) as u32), phy_id);
            if (((((((*(pm_ctx)).hw_mode).sbs_lower_band_end_freq) != 0) || ((((*(mac_cap)).reg_cap_ext).low_5ghz_chan) != 0))) || ((((*(mac_cap)).reg_cap_ext).low_2ghz_chan) != 0)) {
                policy_mgr_update_freq_info(pm_ctx, mac_cap, (((2 as i32)) as u32), phy_id);
            }
            if policy_mgr_both_phy_range_updated(pm_ctx, (((1 as i32)) as u32)) {
                policy_mgr_update_dbs_freq_info(pm_ctx);
            }
            if policy_mgr_both_phy_range_updated(pm_ctx, (((2 as i32)) as u32)) {
                policy_mgr_update_sbs_freq_info(pm_ctx);
            }
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            if (phy_id) != 0 {
                policy_mgr_update_freq_info(pm_ctx, mac_cap, (0 as u32), phy_id);
            }
            break '__kf_sw_1;
        },
        3 | 2 => '__kf_sw_1: {
            policy_mgr_update_freq_info(pm_ctx, mac_cap, (((2 as i32)) as u32), phy_id);
            if policy_mgr_both_phy_range_updated(pm_ctx, (((2 as i32)) as u32)) {
                policy_mgr_update_sbs_freq_info(pm_ctx);
            }
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            policy_mgr_update_freq_info(pm_ctx, mac_cap, (((5 as i32)) as u32), phy_id);
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            if (phy_id) != 0 {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"MAC Phy 1 is not supported\0".as_ptr()) as *const u8));
                break '__kf_sw_1;
            }
            policy_mgr_update_freq_info(pm_ctx, mac_cap, (((6 as i32)) as u32), phy_id);
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            policy_mgr_update_freq_info(pm_ctx, mac_cap, (((7 as i32)) as u32), phy_id);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HW mode not defined %d\0".as_ptr()) as *const u8), ((b"policy_mgr_update_mac_freq_info\0".as_ptr()) as *const u8), hw_config_type);
            break '__kf_sw_1;
        },
    }
}

// source line 1570
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_dump_curr_freq_range(mut pm_ctx: *mut policy_mgr_psoc_priv_obj) {
    let mut i: u32 = 0 as u32;
    let mut freq_range: *mut policy_mgr_freq_range = (((&raw mut ((*(pm_ctx)).hw_mode).cur_mac_freq_range)) as *mut policy_mgr_freq_range);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((2 as i32)) as u32)))) { break '__kf_loop_1; }
            if (((((*(freq_range).wrapping_offset((i) as isize))).low_2ghz_freq) != 0) || ((((*(freq_range).wrapping_offset((i) as isize))).low_5ghz_freq) != 0)) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"PLCY_MGR_FREQ_RANGE_CUR: mac %d: 2Ghz: %d -> %d, 5Ghz: %d -> %d\0".as_ptr()) as *const u8), i, ((*(freq_range).wrapping_offset((i) as isize))).low_2ghz_freq, ((*(freq_range).wrapping_offset((i) as isize))).high_2ghz_freq, ((*(freq_range).wrapping_offset((i) as isize))).low_5ghz_freq, ((*(freq_range).wrapping_offset((i) as isize))).high_5ghz_freq);
            }
        }
    }
}

// source line 1585
unsafe extern "C" fn policy_mgr_hw_mode_to_str(mut hw_mode: u32) -> *const u8 {
    if ((hw_mode) >= ((((8 as i32)) as u32))) {
        return ((b"Unknown\0".as_ptr()) as *const u8);
    }
    match ((hw_mode) as i128) {
        0 => '__kf_sw_1: {
            return ((b"MODE_SMM\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"MODE_DBS\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"MODE_SBS\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"MODE_SBS_UPPER_SHARE\0".as_ptr()) as *const u8);
        },
        4 => '__kf_sw_1: {
            return ((b"MODE_SBS_LOWER_SHARE\0".as_ptr()) as *const u8);
        },
        5 => '__kf_sw_1: {
            return ((b"MODE_EMLSR\0".as_ptr()) as *const u8);
        },
        6 => '__kf_sw_1: {
            return ((b"MODE_EMLSR_SINGLE\0".as_ptr()) as *const u8);
        },
        7 => '__kf_sw_1: {
            return ((b"MODE_EMLSR_SPLIT\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"Unknown\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 1605
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_dump_freq_range_per_mac(mut freq_range: *mut policy_mgr_freq_range, mut hw_mode: u32) {
    let mut i: u32 = 0 as u32;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((2 as i32)) as u32)))) { break '__kf_loop_1; }
            if (((((*(freq_range).wrapping_offset((i) as isize))).low_2ghz_freq) != 0) || ((((*(freq_range).wrapping_offset((i) as isize))).low_5ghz_freq) != 0)) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"PLCY_MGR_FREQ_RANGE: %s(%d): mac %d: 2Ghz: %d -> %d, 5Ghz: %d -> %d\0".as_ptr()) as *const u8), policy_mgr_hw_mode_to_str(hw_mode), hw_mode, i, ((*(freq_range).wrapping_offset((i) as isize))).low_2ghz_freq, ((*(freq_range).wrapping_offset((i) as isize))).high_2ghz_freq, ((*(freq_range).wrapping_offset((i) as isize))).low_5ghz_freq, ((*(freq_range).wrapping_offset((i) as isize))).high_5ghz_freq);
            }
        }
    }
}

// source line 1622
unsafe extern "C" fn policy_mgr_dump_hw_modes_freq_range(mut pm_ctx: *mut policy_mgr_psoc_priv_obj) {
    let mut i: u32 = 0 as u32;
    let mut freq_range: *mut policy_mgr_freq_range = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_freq_range);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((8 as i32)) as u32)))) { break '__kf_loop_1; }
            freq_range = (((((((&raw mut ((*(pm_ctx)).hw_mode).freq_range_caps)) as *mut [policy_mgr_freq_range; 2])).wrapping_offset((i) as isize))) as *mut policy_mgr_freq_range);
            policy_mgr_dump_freq_range_per_mac(freq_range, i);
        }
    }
}

// source line 1633
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_dump_sbs_freq_range(mut pm_ctx: *mut policy_mgr_psoc_priv_obj) {
    let mut i: u32 = 0 as u32;
    let mut freq_range: *mut policy_mgr_freq_range = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_freq_range);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((8 as i32)) as u32)))) { break '__kf_loop_1; }
            if ((((i) == ((((2 as i32)) as u32)))) || ((((((*(pm_ctx)).hw_mode).sbs_lower_band_end_freq) != 0) && (((((i) == ((((4 as i32)) as u32)))) || (((i) == ((((3 as i32)) as u32))))))))) {
                freq_range = (((((((&raw mut ((*(pm_ctx)).hw_mode).freq_range_caps)) as *mut [policy_mgr_freq_range; 2])).wrapping_offset((i) as isize))) as *mut policy_mgr_freq_range);
                policy_mgr_dump_freq_range_per_mac(freq_range, i);
            }
        }
    }
}

// source line 1649
unsafe extern "C" fn policy_mgr_sbs_range_present(mut pm_ctx: *mut policy_mgr_psoc_priv_obj) -> bool {
    if (((((policy_mgr_both_phy_range_updated(pm_ctx, (((2 as i32)) as u32))) as i32)) != 0) || ((((((((*(pm_ctx)).hw_mode).sbs_lower_band_end_freq) != 0) && ((((policy_mgr_both_phy_range_updated(pm_ctx, (((4 as i32)) as u32))) as i32)) != 0))) && ((((policy_mgr_both_phy_range_updated(pm_ctx, (((3 as i32)) as u32))) as i32)) != 0)))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1661
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_dump_freq_range(mut pm_ctx: *mut policy_mgr_psoc_priv_obj) {
    policy_mgr_dump_hw_modes_freq_range(pm_ctx);
    policy_mgr_dump_curr_freq_range(pm_ctx);
}

// source line 1668
unsafe extern "C" fn policy_mgr_update_sbs_lowr_band_end_frq(mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut info: *mut tgt_info) {
    if (((((wlan_reg_is_5ghz_ch_freq((*(info)).sbs_lower_band_end_freq)) as i32)) != 0) || ((((wlan_reg_is_6ghz_chan_freq((((*(info)).sbs_lower_band_end_freq) as u16))) as i32)) != 0)) {
        ((*(pm_ctx)).hw_mode).sbs_lower_band_end_freq = (*(info)).sbs_lower_band_end_freq;
    }
}

// source line 1677
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_update_hw_mode_list(mut psoc: *mut wlan_objmgr_psoc, mut tgt_hdl: *mut target_psoc_info) -> u32 {
    let mut tmp: *mut wlan_psoc_host_mac_phy_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_mac_phy_caps);
    let mut cap: *mut wlan_psoc_host_mac_phy_caps_ext2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_mac_phy_caps_ext2);
    let mut i: u32 = 0 as u32;
    let mut j: u32 = (0 as u32);
    let mut hw_config_type: u32 = 0 as u32;
    let mut dbs_mode: u32 = 0 as u32;
    let mut sbs_mode: u32 = 0 as u32;
    let mut emlsr_mode: u64 = 0 as u64;
    let mut mac0_ss_bw_info: policy_mgr_mac_ss_bw_info = { let mut __init: policy_mgr_mac_ss_bw_info = core::mem::zeroed();
__init.mac_tx_stream = (0 as u32);
__init };
    let mut mac1_ss_bw_info: policy_mgr_mac_ss_bw_info = { let mut __init: policy_mgr_mac_ss_bw_info = core::mem::zeroed();
__init.mac_tx_stream = (0 as u32);
__init };
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut info: *mut tgt_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tgt_info);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_update_hw_mode_list\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    info = (((&raw mut (*(tgt_hdl)).info)) as *mut tgt_info);
    if (!((((*(info)).service_ext_param).num_hw_modes) != 0)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Number of HW modes: %d\0".as_ptr()) as *const u8), ((b"policy_mgr_update_hw_mode_list\0".as_ptr()) as *const u8), ((*(info)).service_ext_param).num_hw_modes);
        return (((16 as i32)) as u32);
    }
    if !(((*(pm_ctx)).hw_mode).hw_mode_list).is_null() {
        __qdf_mem_free(((((*(pm_ctx)).hw_mode).hw_mode_list) as *mut core::ffi::c_void));
        ((*(pm_ctx)).hw_mode).hw_mode_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
        __qdf_trace_noop((((79 as i32)) as u32), ((b"DBS list is freed\0".as_ptr()) as *const u8));
    }
    qdf_mem_zero((((((&raw mut ((*(pm_ctx)).hw_mode).freq_range_caps)) as *mut [policy_mgr_freq_range; 2])) as *mut core::ffi::c_void), (((256u64)) as u32));
    qdf_mem_zero((((((&raw mut ((*(pm_ctx)).hw_mode).cur_mac_freq_range)) as *mut policy_mgr_freq_range)) as *mut core::ffi::c_void), (((32u64)) as u32));
    (*(pm_ctx)).num_dbs_hw_modes = ((*(info)).service_ext_param).num_hw_modes;
    ((*(pm_ctx)).hw_mode).hw_mode_list = ((__qdf_mem_malloc((((8u64)).wrapping_mul((((*(pm_ctx)).num_dbs_hw_modes) as u64))), ((b"policy_mgr_update_hw_mode_list\0".as_ptr()) as *const u8), (((1722 as i32)) as u32))) as *mut u64);
    if (!(!(((*(pm_ctx)).hw_mode).hw_mode_list).is_null())) {
        (*(pm_ctx)).num_dbs_hw_modes = (0 as u32);
        return (((2 as i32)) as u32);
    }
    (*(pm_ctx)).radio_comb_num = (0 as u32);
    qdf_mem_zero((((((&raw mut (*(pm_ctx)).radio_combinations)) as *mut radio_combination)) as *mut core::ffi::c_void), (((128u64)) as u32));
    __qdf_trace_noop((((79 as i32)) as u32), ((b"Updated HW mode list: Num modes:%d\0".as_ptr()) as *const u8), (*(pm_ctx)).num_dbs_hw_modes);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(pm_ctx)).num_dbs_hw_modes))) { break '__kf_loop_1; }
            tmp = (((((((&raw mut (*(info)).mac_phy_cap)) as *mut wlan_psoc_host_mac_phy_caps)).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize))) as *mut wlan_psoc_host_mac_phy_caps);
            policy_mgr_get_hw_mode_params(tmp, (((&raw mut (mac0_ss_bw_info))) as *mut policy_mgr_mac_ss_bw_info));
            dbs_mode = (0 as u32);
            sbs_mode = (0 as u32);
            emlsr_mode = (0 as u64);
            (mac1_ss_bw_info).mac_tx_stream = (0 as u32);
            (mac1_ss_bw_info).mac_rx_stream = (0 as u32);
            (mac1_ss_bw_info).mac_bw = (0 as u32);
            hw_config_type = (((*(tmp)).hw_mode_config_type) as u32);
            if ((((hw_config_type) & ((134217727 as u32)))) == ((((8 as i32)) as u32))) {
                hw_config_type = (((8 as i32)) as u32);
            } else {
                if ((((hw_config_type) & ((134217727 as u32)))) == ((((9 as i32)) as u32))) {
                    hw_config_type = (((9 as i32)) as u32);
                } else {
                    if ((((hw_config_type) & ((134217727 as u32)))) == ((((10 as i32)) as u32))) {
                        hw_config_type = (((10 as i32)) as u32);
                    }
                }
            }
            policy_mgr_update_mac_freq_info(psoc, pm_ctx, hw_config_type, (*(tmp)).phy_id, tmp);
            if ((((((((hw_config_type) == ((((1 as i32)) as u32)))) || (((hw_config_type) == ((((2 as i32)) as u32)))))) || (((hw_config_type) == ((((3 as i32)) as u32)))))) || (((hw_config_type) == ((((5 as i32)) as u32))))) {
                tmp = (((((((&raw mut (*(info)).mac_phy_cap)) as *mut wlan_psoc_host_mac_phy_caps)).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize))) as *mut wlan_psoc_host_mac_phy_caps);
                policy_mgr_get_hw_mode_params(tmp, (((&raw mut (mac1_ss_bw_info))) as *mut policy_mgr_mac_ss_bw_info));
                policy_mgr_update_mac_freq_info(psoc, pm_ctx, hw_config_type, (*(tmp)).phy_id, tmp);
                if ((((hw_config_type) == ((((1 as i32)) as u32)))) || (((hw_config_type) == ((((5 as i32)) as u32))))) {
                    dbs_mode = (((1 as i32)) as u32);
                }
                if (((((policy_mgr_sbs_range_present(pm_ctx)) as i32)) != 0) && (((((((hw_config_type) == ((((2 as i32)) as u32)))) || (((hw_config_type) == ((((3 as i32)) as u32)))))) || (((hw_config_type) == ((((5 as i32)) as u32))))))) {
                    sbs_mode = (((1 as i32)) as u32);
                }
            } else {
                if ((((hw_config_type) == ((((8 as i32)) as u32)))) || (((hw_config_type) == ((((10 as i32)) as u32))))) {
                    tmp = (((((((&raw mut (*(info)).mac_phy_cap)) as *mut wlan_psoc_host_mac_phy_caps)).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize))) as *mut wlan_psoc_host_mac_phy_caps);
                    cap = (((((((&raw mut (*(info)).mac_phy_caps_ext2)) as *mut wlan_psoc_host_mac_phy_caps_ext2)).wrapping_offset((i) as isize))) as *mut wlan_psoc_host_mac_phy_caps_ext2);
                    wlan_mlme_set_eml_params(psoc, cap);
                    policy_mgr_get_hw_mode_params(tmp, (((&raw mut (mac1_ss_bw_info))) as *mut policy_mgr_mac_ss_bw_info));
                    policy_mgr_update_mac_freq_info(psoc, pm_ctx, hw_config_type, (*(tmp)).phy_id, tmp);
                    emlsr_mode = (((1 as i32)) as u64);
                } else {
                    if ((hw_config_type) == ((((9 as i32)) as u32))) {
                        cap = (((((((&raw mut (*(info)).mac_phy_caps_ext2)) as *mut wlan_psoc_host_mac_phy_caps_ext2)).wrapping_offset((i) as isize))) as *mut wlan_psoc_host_mac_phy_caps_ext2);
                        wlan_mlme_set_eml_params(psoc, cap);
                        policy_mgr_get_hw_mode_params(tmp, (((&raw mut (mac1_ss_bw_info))) as *mut policy_mgr_mac_ss_bw_info));
                        emlsr_mode = (((1 as i32)) as u64);
                    }
                }
            }
            policy_mgr_set_hw_mode_params(psoc, mac0_ss_bw_info, mac1_ss_bw_info, i, (*(tmp)).hw_mode_id, dbs_mode, sbs_mode, emlsr_mode);
            policy_mgr_update_radio_combination_matrix(psoc, mac0_ss_bw_info, mac1_ss_bw_info, dbs_mode, sbs_mode);
        }
    }
    policy_mgr_fill_curr_mac_freq_by_hwmode(pm_ctx, (0 as u32));
    policy_mgr_dump_freq_range(pm_ctx);
    return (0 as u32);
}

// source line 1817
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_update_sbs_freq(mut psoc: *mut wlan_objmgr_psoc, mut tgt_hdl: *mut target_psoc_info) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut info: *mut tgt_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tgt_info);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_update_sbs_freq\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    info = (((&raw mut (*(tgt_hdl)).info)) as *mut tgt_info);
    __qdf_trace_noop((((79 as i32)) as u32), ((b"sbs_lower_band_end_freq %d\0".as_ptr()) as *const u8), (*(info)).sbs_lower_band_end_freq);
    policy_mgr_update_sbs_lowr_band_end_frq(pm_ctx, info);
    policy_mgr_update_hw_mode_list(psoc, tgt_hdl);
    return (0 as u32);
}

// source line 1839
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_sbs_cut_off_freq(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut first_mac_range: *mut policy_mgr_freq_range = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_freq_range);
    let mut second_mac_range: *mut policy_mgr_freq_range = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_freq_range);
    let mut sbs_cut_off_freq: u32 = (0 as u32);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_sbs_cut_off_freq\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    if (!(policy_mgr_is_hw_sbs_capable(psoc))) {
        return (0 as u32);
    }
    if (((*(pm_ctx)).hw_mode).sbs_lower_band_end_freq) != 0 {
        return ((*(pm_ctx)).hw_mode).sbs_lower_band_end_freq;
    }
    first_mac_range = (((((((((((&raw mut ((*(pm_ctx)).hw_mode).freq_range_caps)) as *mut [policy_mgr_freq_range; 2])).wrapping_offset(((2 as i32)) as isize))) as *mut policy_mgr_freq_range)).wrapping_offset(((0 as i32)) as isize))) as *mut policy_mgr_freq_range);
    second_mac_range = (((((((((((&raw mut ((*(pm_ctx)).hw_mode).freq_range_caps)) as *mut [policy_mgr_freq_range; 2])).wrapping_offset(((2 as i32)) as isize))) as *mut policy_mgr_freq_range)).wrapping_offset(((1 as i32)) as isize))) as *mut policy_mgr_freq_range);
    sbs_cut_off_freq = (((if (((*(second_mac_range)).low_5ghz_freq) > ((*(first_mac_range)).low_5ghz_freq)) { (*(second_mac_range)).low_5ghz_freq } else { (*(first_mac_range)).low_5ghz_freq })).wrapping_sub((((1 as i32)) as u32)));
    __qdf_trace_noop((((79 as i32)) as u32), ((b"sbs cutoff freq %d\0".as_ptr()) as *const u8), sbs_cut_off_freq);
    return sbs_cut_off_freq;
}

// source line 1884
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_init_5g_low_high_cut_freq(mut psoc: *mut wlan_objmgr_psoc) {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut cut_freq: u32 = 0 as u32;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_init_5g_low_high_cut_freq\0".as_ptr()) as *const u8));
        return;
    }
    cut_freq = policy_mgr_get_sbs_cut_off_freq(psoc);
    if (!((cut_freq) != 0)) {
        cut_freq = wlan_reg_max_5ghz_chan_freq();
    }
    (*(pm_ctx)).low_high_cut_off_freq = cut_freq;
    __qdf_trace_noop((((79 as i32)) as u32), ((b"5g low high cutoff freq %d\0".as_ptr()) as *const u8), cut_freq);
}

// source line 1909
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_5g_low_high_cut_freq(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_5g_low_high_cut_freq\0".as_ptr()) as *const u8));
        return wlan_reg_max_5ghz_chan_freq();
    }
    return (*(pm_ctx)).low_high_cut_off_freq;
}

// source line 1923
unsafe extern "C" fn policy_mgr_2_freq_same_mac_id_in_freq_range(mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut freq_range: *mut policy_mgr_freq_range, mut freq_1: u32, mut freq_2: u32, mut mac_id: *mut u8) -> bool {
    let mut i: u8 = 0 as u8;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            if ((((((((freq_1) >= (((*(freq_range).wrapping_offset((i) as isize))).low_2ghz_freq))) && (((freq_1) <= (((*(freq_range).wrapping_offset((i) as isize))).high_2ghz_freq))))) || (((((freq_1) >= (((*(freq_range).wrapping_offset((i) as isize))).low_5ghz_freq))) && (((freq_1) <= (((*(freq_range).wrapping_offset((i) as isize))).high_5ghz_freq))))))) && (((((((freq_2) >= (((*(freq_range).wrapping_offset((i) as isize))).low_2ghz_freq))) && (((freq_2) <= (((*(freq_range).wrapping_offset((i) as isize))).high_2ghz_freq))))) || (((((freq_2) >= (((*(freq_range).wrapping_offset((i) as isize))).low_5ghz_freq))) && (((freq_2) <= (((*(freq_range).wrapping_offset((i) as isize))).high_5ghz_freq)))))))) {
                if !(mac_id).is_null() {
                    (*(mac_id)) = i;
                }
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 1944
unsafe extern "C" fn policy_mgr_2_freq_same_mac_in_freq_range(mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut freq_range: *mut policy_mgr_freq_range, mut freq_1: u32, mut freq_2: u32) -> bool {
    return policy_mgr_2_freq_same_mac_id_in_freq_range(pm_ctx, freq_range, freq_1, freq_2, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
}

// source line 1954
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_can_2ghz_share_low_high_5ghz_sbs(mut pm_ctx: *mut policy_mgr_psoc_priv_obj) -> bool {
    if (((*(pm_ctx)).hw_mode).sbs_lower_band_end_freq) != 0 {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1964
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_sbs_24_shared_with_high_5(mut pm_ctx: *mut policy_mgr_psoc_priv_obj) -> bool {
    let mut sbs_cut_off_freq: u32 = 0 as u32;
    let mut freq_range: policy_mgr_freq_range = core::mem::zeroed::<policy_mgr_freq_range>();
    let mut i: u8 = (0 as u8);
    if policy_mgr_can_2ghz_share_low_high_5ghz_sbs(pm_ctx) {
        return ((1 as i32)) != 0;
    }
    sbs_cut_off_freq = policy_mgr_get_sbs_cut_off_freq((*(pm_ctx)).psoc);
    if (!((sbs_cut_off_freq) != 0)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid cut off freq\0".as_ptr()) as *const u8), ((b"policy_mgr_sbs_24_shared_with_high_5\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            freq_range = (*((((((((&raw mut ((*(pm_ctx)).hw_mode).freq_range_caps)) as *mut [policy_mgr_freq_range; 2])).wrapping_offset(((2 as i32)) as isize))) as *mut policy_mgr_freq_range)).wrapping_offset((i) as isize));
            if ((((freq_range).low_2ghz_freq) != 0) && (((freq_range).low_5ghz_freq) != 0)) {
                if ((sbs_cut_off_freq) < ((freq_range).low_5ghz_freq)) {
                    return ((1 as i32)) != 0;
                }
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 1995
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_sbs_24_shared_with_low_5(mut pm_ctx: *mut policy_mgr_psoc_priv_obj) -> bool {
    let mut sbs_cut_off_freq: u32 = 0 as u32;
    let mut freq_range: policy_mgr_freq_range = core::mem::zeroed::<policy_mgr_freq_range>();
    let mut i: u8 = (0 as u8);
    if policy_mgr_can_2ghz_share_low_high_5ghz_sbs(pm_ctx) {
        return ((1 as i32)) != 0;
    }
    sbs_cut_off_freq = policy_mgr_get_sbs_cut_off_freq((*(pm_ctx)).psoc);
    if (!((sbs_cut_off_freq) != 0)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid cut off freq\0".as_ptr()) as *const u8), ((b"policy_mgr_sbs_24_shared_with_low_5\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            freq_range = (*((((((((&raw mut ((*(pm_ctx)).hw_mode).freq_range_caps)) as *mut [policy_mgr_freq_range; 2])).wrapping_offset(((2 as i32)) as isize))) as *mut policy_mgr_freq_range)).wrapping_offset((i) as isize));
            if ((((freq_range).low_2ghz_freq) != 0) && (((freq_range).high_5ghz_freq) != 0)) {
                if ((sbs_cut_off_freq) > ((freq_range).high_5ghz_freq)) {
                    return ((1 as i32)) != 0;
                }
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 2025
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_init_rd_type(mut psoc: *mut wlan_objmgr_psoc) {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        return;
    }
    (*(pm_ctx)).rd_type = (0 as u32);
    if (!(policy_mgr_is_hw_dbs_capable(psoc))) {
        return;
    }
    (*(pm_ctx)).rd_type = (((1 as i32)) as u32);
    if (!(policy_mgr_is_hw_sbs_capable(psoc))) {
        return;
    }
    if policy_mgr_sbs_24_shared_with_low_5(pm_ctx) {
        (*(pm_ctx)).rd_type = (((2 as i32)) as u32);
    }
    if policy_mgr_sbs_24_shared_with_high_5(pm_ctx) {
        if (((*(pm_ctx)).rd_type) == ((((2 as i32)) as u32))) {
            (*(pm_ctx)).rd_type = (((4 as i32)) as u32);
        } else {
            (*(pm_ctx)).rd_type = (((3 as i32)) as u32);
        }
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"rd %d\0".as_ptr()) as *const u8), (*(pm_ctx)).rd_type);
}

// source line 2056
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_rd_type(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        return (0 as u32);
    }
    return (*(pm_ctx)).rd_type;
}

// source line 2068
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_2_freq_same_mac_in_dbs(mut psoc: *mut wlan_objmgr_psoc, mut freq_1: u32, mut freq_2: u32) -> bool {
    let mut freq_range: *mut policy_mgr_freq_range = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_freq_range);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_2_freq_same_mac_in_dbs\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (!(policy_mgr_is_hw_dbs_capable(psoc))) {
        return ((1 as i32)) != 0;
    }
    freq_range = (((((((&raw mut ((*(pm_ctx)).hw_mode).freq_range_caps)) as *mut [policy_mgr_freq_range; 2])).wrapping_offset(((1 as i32)) as isize))) as *mut policy_mgr_freq_range);
    return policy_mgr_2_freq_same_mac_in_freq_range(pm_ctx, freq_range, freq_1, freq_2);
}

// source line 2090
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_2_freq_same_mac_in_sbs(mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut freq_1: u32, mut freq_2: u32) -> bool {
    let mut sbs_low_share: *mut policy_mgr_freq_range = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_freq_range);
    let mut sbs_uppr_share: *mut policy_mgr_freq_range = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_freq_range);
    let mut sbs_range: *mut policy_mgr_freq_range = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_freq_range);
    if (!(policy_mgr_is_hw_sbs_capable((*(pm_ctx)).psoc))) {
        return ((1 as i32)) != 0;
    }
    if policy_mgr_can_2ghz_share_low_high_5ghz_sbs(pm_ctx) {
        sbs_uppr_share = (((((((&raw mut ((*(pm_ctx)).hw_mode).freq_range_caps)) as *mut [policy_mgr_freq_range; 2])).wrapping_offset(((3 as i32)) as isize))) as *mut policy_mgr_freq_range);
        sbs_low_share = (((((((&raw mut ((*(pm_ctx)).hw_mode).freq_range_caps)) as *mut [policy_mgr_freq_range; 2])).wrapping_offset(((4 as i32)) as isize))) as *mut policy_mgr_freq_range);
        if (((((policy_mgr_2_freq_same_mac_in_freq_range(pm_ctx, sbs_low_share, freq_1, freq_2)) as i32)) != 0) || ((((policy_mgr_2_freq_same_mac_in_freq_range(pm_ctx, sbs_uppr_share, freq_1, freq_2)) as i32)) != 0)) {
            return ((1 as i32)) != 0;
        }
        return ((0 as i32)) != 0;
    }
    sbs_range = (((((((&raw mut ((*(pm_ctx)).hw_mode).freq_range_caps)) as *mut [policy_mgr_freq_range; 2])).wrapping_offset(((2 as i32)) as isize))) as *mut policy_mgr_freq_range);
    return policy_mgr_2_freq_same_mac_in_freq_range(pm_ctx, sbs_range, freq_1, freq_2);
}

// source line 2124
unsafe extern "C" fn policy_mgr_is_cur_freq_range_sbs(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut freq_range: *mut policy_mgr_freq_range = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_freq_range);
    let mut i: u8 = 0 as u8;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        return ((0 as i32)) != 0;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            freq_range = (((((((&raw mut ((*(pm_ctx)).hw_mode).cur_mac_freq_range)) as *mut policy_mgr_freq_range)).wrapping_offset((i) as isize))) as *mut policy_mgr_freq_range);
            if ((((*(freq_range)).low_2ghz_freq) != 0) && (((*(freq_range)).low_5ghz_freq) != 0)) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 2144
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_2_freq_always_on_same_mac(mut psoc: *mut wlan_objmgr_psoc, mut freq_1: u32, mut freq_2: u32) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut is_dbs_mode_same_mac: bool = ((1 as i32)) != 0;
    let mut is_sbs_mode_same_mac: bool = ((1 as i32)) != 0;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        return ((0 as i32)) != 0;
    }
    is_dbs_mode_same_mac = policy_mgr_2_freq_same_mac_in_dbs(psoc, freq_1, freq_2);
    if is_dbs_mode_same_mac {
        is_sbs_mode_same_mac = policy_mgr_2_freq_same_mac_in_sbs(pm_ctx, freq_1, freq_2);
    }
    __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"freq1 %d freq2 %d: Same mac:: DBS:%d SBS:%d\0".as_ptr()) as *const u8), freq_1, freq_2, ((is_dbs_mode_same_mac) as i32), ((is_sbs_mode_same_mac) as i32));
    if (((((is_dbs_mode_same_mac) as i32)) != 0) && ((((is_sbs_mode_same_mac) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2177
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_are_2_freq_on_same_mac(mut psoc: *mut wlan_objmgr_psoc, mut freq_1: u32, mut freq_2: u32) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut freq_range: *mut policy_mgr_freq_range = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_freq_range);
    let mut hw_mode: policy_mgr_hw_mode_params = core::mem::zeroed::<policy_mgr_hw_mode_params>();
    let mut status: u32 = 0 as u32;
    let mut cur_range_sbs: bool = ((0 as i32)) != 0;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        return ((0 as i32)) != 0;
    }
    if (!(policy_mgr_is_hw_dbs_capable(psoc))) {
        return ((1 as i32)) != 0;
    }
    status = policy_mgr_get_current_hw_mode(psoc, (((&raw mut (hw_mode))) as *mut policy_mgr_hw_mode_params));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: policy_mgr_get_current_hw_mode failed\0".as_ptr()) as *const u8), ((b"policy_mgr_are_2_freq_on_same_mac\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if ((((((hw_mode).dbs_cap) as i32)) != 0) || (((((hw_mode).sbs_cap) as i32)) != 0)) {
        cur_range_sbs = policy_mgr_is_cur_freq_range_sbs(psoc);
    }
    freq_range = (((&raw mut ((*(pm_ctx)).hw_mode).cur_mac_freq_range)) as *mut policy_mgr_freq_range);
    if ((((((hw_mode).dbs_cap) as i32)) != 0) || (((((hw_mode).sbs_cap) as i32)) != 0)) {
        __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"freq1 %d freq2 %d dbs_cap %d sbs_cap %d, cur range is sbs %d\0".as_ptr()) as *const u8), freq_1, freq_2, (((hw_mode).dbs_cap) as i32), (((hw_mode).sbs_cap) as i32), ((cur_range_sbs) as i32));
        return policy_mgr_2_freq_same_mac_in_freq_range(pm_ctx, freq_range, freq_1, freq_2);
    }
    return policy_mgr_2_freq_always_on_same_mac(psoc, freq_1, freq_2);
}

// source line 2224
unsafe extern "C" fn policy_mgr_3_freq_same_mac_in_freq_range(mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut freq_range: *mut policy_mgr_freq_range, mut freq_1: u32, mut freq_2: u32, mut freq_3: u32) -> bool {
    let mut i: u8 = 0 as u8;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            if ((((((((((freq_1) >= (((*(freq_range).wrapping_offset((i) as isize))).low_2ghz_freq))) && (((freq_1) <= (((*(freq_range).wrapping_offset((i) as isize))).high_2ghz_freq))))) || (((((freq_1) >= (((*(freq_range).wrapping_offset((i) as isize))).low_5ghz_freq))) && (((freq_1) <= (((*(freq_range).wrapping_offset((i) as isize))).high_5ghz_freq))))))) && (((((((freq_2) >= (((*(freq_range).wrapping_offset((i) as isize))).low_2ghz_freq))) && (((freq_2) <= (((*(freq_range).wrapping_offset((i) as isize))).high_2ghz_freq))))) || (((((freq_2) >= (((*(freq_range).wrapping_offset((i) as isize))).low_5ghz_freq))) && (((freq_2) <= (((*(freq_range).wrapping_offset((i) as isize))).high_5ghz_freq))))))))) && (((((((freq_3) >= (((*(freq_range).wrapping_offset((i) as isize))).low_2ghz_freq))) && (((freq_3) <= (((*(freq_range).wrapping_offset((i) as isize))).high_2ghz_freq))))) || (((((freq_3) >= (((*(freq_range).wrapping_offset((i) as isize))).low_5ghz_freq))) && (((freq_3) <= (((*(freq_range).wrapping_offset((i) as isize))).high_5ghz_freq)))))))) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 2243
unsafe extern "C" fn policy_mgr_3_freq_same_mac_in_sbs(mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut freq_1: u32, mut freq_2: u32, mut freq_3: u32) -> bool {
    let mut sbs_low_share: *mut policy_mgr_freq_range = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_freq_range);
    let mut sbs_uppr_share: *mut policy_mgr_freq_range = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_freq_range);
    let mut sbs_range: *mut policy_mgr_freq_range = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_freq_range);
    if (!(policy_mgr_is_hw_sbs_capable((*(pm_ctx)).psoc))) {
        return ((1 as i32)) != 0;
    }
    if (((*(pm_ctx)).hw_mode).sbs_lower_band_end_freq) != 0 {
        sbs_uppr_share = (((((((&raw mut ((*(pm_ctx)).hw_mode).freq_range_caps)) as *mut [policy_mgr_freq_range; 2])).wrapping_offset(((3 as i32)) as isize))) as *mut policy_mgr_freq_range);
        sbs_low_share = (((((((&raw mut ((*(pm_ctx)).hw_mode).freq_range_caps)) as *mut [policy_mgr_freq_range; 2])).wrapping_offset(((4 as i32)) as isize))) as *mut policy_mgr_freq_range);
        if (((((policy_mgr_3_freq_same_mac_in_freq_range(pm_ctx, sbs_low_share, freq_1, freq_2, freq_3)) as i32)) != 0) || ((((policy_mgr_3_freq_same_mac_in_freq_range(pm_ctx, sbs_uppr_share, freq_1, freq_2, freq_3)) as i32)) != 0)) {
            return ((1 as i32)) != 0;
        }
        return ((0 as i32)) != 0;
    }
    sbs_range = (((((((&raw mut ((*(pm_ctx)).hw_mode).freq_range_caps)) as *mut [policy_mgr_freq_range; 2])).wrapping_offset(((2 as i32)) as isize))) as *mut policy_mgr_freq_range);
    return policy_mgr_3_freq_same_mac_in_freq_range(pm_ctx, sbs_range, freq_1, freq_2, freq_3);
}

// source line 2279
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_3_freq_always_on_same_mac(mut psoc: *mut wlan_objmgr_psoc, mut freq_1: u32, mut freq_2: u32, mut freq_3: u32) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut freq_range: *mut policy_mgr_freq_range = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_freq_range);
    let mut is_dbs_mode_same_mac: bool = ((1 as i32)) != 0;
    let mut is_sbs_mode_same_mac: bool = ((1 as i32)) != 0;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        return ((0 as i32)) != 0;
    }
    if (!(policy_mgr_is_hw_dbs_capable(psoc))) {
        return ((1 as i32)) != 0;
    }
    freq_range = (((((((&raw mut ((*(pm_ctx)).hw_mode).freq_range_caps)) as *mut [policy_mgr_freq_range; 2])).wrapping_offset(((1 as i32)) as isize))) as *mut policy_mgr_freq_range);
    is_dbs_mode_same_mac = policy_mgr_3_freq_same_mac_in_freq_range(pm_ctx, freq_range, freq_1, freq_2, freq_3);
    if is_dbs_mode_same_mac {
        is_sbs_mode_same_mac = policy_mgr_3_freq_same_mac_in_sbs(pm_ctx, freq_1, freq_2, freq_3);
    }
    __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"freq1 %d freq2 %d freq3 %d: Same mac:: DBS:%d SBS:%d\0".as_ptr()) as *const u8), freq_1, freq_2, freq_3, ((is_dbs_mode_same_mac) as i32), ((is_sbs_mode_same_mac) as i32));
    if (((((is_dbs_mode_same_mac) as i32)) != 0) && ((((is_sbs_mode_same_mac) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2323
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_are_3_freq_on_same_mac(mut psoc: *mut wlan_objmgr_psoc, mut freq_1: u32, mut freq_2: u32, mut freq_3: u32) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut freq_range: *mut policy_mgr_freq_range = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_freq_range);
    let mut status: u32 = 0 as u32;
    let mut hw_mode: policy_mgr_hw_mode_params = core::mem::zeroed::<policy_mgr_hw_mode_params>();
    let mut cur_range_sbs: bool = ((0 as i32)) != 0;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        return ((0 as i32)) != 0;
    }
    if (!(policy_mgr_is_hw_dbs_capable(psoc))) {
        return ((1 as i32)) != 0;
    }
    status = policy_mgr_get_current_hw_mode(psoc, (((&raw mut (hw_mode))) as *mut policy_mgr_hw_mode_params));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: policy_mgr_get_current_hw_mode failed\0".as_ptr()) as *const u8), ((b"policy_mgr_are_3_freq_on_same_mac\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if ((((((hw_mode).dbs_cap) as i32)) != 0) || (((((hw_mode).sbs_cap) as i32)) != 0)) {
        cur_range_sbs = policy_mgr_is_cur_freq_range_sbs(psoc);
    }
    freq_range = (((&raw mut ((*(pm_ctx)).hw_mode).cur_mac_freq_range)) as *mut policy_mgr_freq_range);
    if ((((((hw_mode).dbs_cap) as i32)) != 0) || (((((hw_mode).sbs_cap) as i32)) != 0)) {
        __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"freq1 %d freq2 %d freq3 %d dbs_cap %d sbs_cap %d, cur range is sbs %d\0".as_ptr()) as *const u8), freq_1, freq_2, freq_3, (((hw_mode).dbs_cap) as i32), (((hw_mode).sbs_cap) as i32), ((cur_range_sbs) as i32));
        return policy_mgr_3_freq_same_mac_in_freq_range(pm_ctx, freq_range, freq_1, freq_2, freq_3);
    }
    return policy_mgr_3_freq_always_on_same_mac(psoc, freq_1, freq_2, freq_3);
}

// source line 2371
unsafe extern "C" fn policy_mgr_get_mac_freq_list(mut freq_range: *mut policy_mgr_freq_range, mut mac_id: u8, mut mac_freq_list: *mut u32, mut mac_mode_list: *mut u8, mut mac_freq_num: *mut u8, mut freq_1: u32, mut mode_1: u32, mut freq_2: u32, mut mode_2: u32, mut freq_3: u32, mut mode_3: u32, mut freq_4: u32, mut mode_4: u32) {
    let mut j: u8 = (0 as u8);
    if (((freq_1) != 0) && (((((((freq_1) >= (((*(freq_range).wrapping_offset((mac_id) as isize))).low_2ghz_freq))) && (((freq_1) <= (((*(freq_range).wrapping_offset((mac_id) as isize))).high_2ghz_freq))))) || (((((freq_1) >= (((*(freq_range).wrapping_offset((mac_id) as isize))).low_5ghz_freq))) && (((freq_1) <= (((*(freq_range).wrapping_offset((mac_id) as isize))).high_5ghz_freq)))))))) {
        (*(mac_freq_list).wrapping_offset((j) as isize)) = freq_1;
        (*(mac_mode_list).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = ((mode_1) as u8);
    }
    if (((freq_2) != 0) && (((((((freq_2) >= (((*(freq_range).wrapping_offset((mac_id) as isize))).low_2ghz_freq))) && (((freq_2) <= (((*(freq_range).wrapping_offset((mac_id) as isize))).high_2ghz_freq))))) || (((((freq_2) >= (((*(freq_range).wrapping_offset((mac_id) as isize))).low_5ghz_freq))) && (((freq_2) <= (((*(freq_range).wrapping_offset((mac_id) as isize))).high_5ghz_freq)))))))) {
        (*(mac_freq_list).wrapping_offset((j) as isize)) = freq_2;
        (*(mac_mode_list).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = ((mode_2) as u8);
    }
    if (((freq_3) != 0) && (((((((freq_3) >= (((*(freq_range).wrapping_offset((mac_id) as isize))).low_2ghz_freq))) && (((freq_3) <= (((*(freq_range).wrapping_offset((mac_id) as isize))).high_2ghz_freq))))) || (((((freq_3) >= (((*(freq_range).wrapping_offset((mac_id) as isize))).low_5ghz_freq))) && (((freq_3) <= (((*(freq_range).wrapping_offset((mac_id) as isize))).high_5ghz_freq)))))))) {
        (*(mac_freq_list).wrapping_offset((j) as isize)) = freq_3;
        (*(mac_mode_list).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = ((mode_3) as u8);
    }
    if (((freq_4) != 0) && (((((((freq_4) >= (((*(freq_range).wrapping_offset((mac_id) as isize))).low_2ghz_freq))) && (((freq_4) <= (((*(freq_range).wrapping_offset((mac_id) as isize))).high_2ghz_freq))))) || (((((freq_4) >= (((*(freq_range).wrapping_offset((mac_id) as isize))).low_5ghz_freq))) && (((freq_4) <= (((*(freq_range).wrapping_offset((mac_id) as isize))).high_5ghz_freq)))))))) {
        (*(mac_freq_list).wrapping_offset((j) as isize)) = freq_4;
        (*(mac_mode_list).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = ((mode_4) as u8);
    }
    (*(mac_freq_num)) = j;
}

// source line 2405
unsafe extern "C" fn policy_mgr_is_supported_hw_mode(mut psoc: *mut wlan_objmgr_psoc, mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut hw_mode: u32) -> bool {
    if ((hw_mode) == ((0 as u32))) {
        return ((1 as i32)) != 0;
    }
    if ((hw_mode) == ((((1 as i32)) as u32))) {
        return policy_mgr_is_hw_dbs_capable(psoc);
    }
    if ((((hw_mode) == ((((3 as i32)) as u32)))) || (((hw_mode) == ((((4 as i32)) as u32))))) {
        return (((((policy_mgr_is_hw_sbs_capable(psoc)) as i32)) != 0) && ((((*(pm_ctx)).hw_mode).sbs_lower_band_end_freq) != 0));
    }
    if ((hw_mode) == ((((2 as i32)) as u32))) {
        return policy_mgr_is_hw_sbs_capable(psoc);
    }
    return ((0 as i32)) != 0;
}

// source line 2427
unsafe extern "C" fn policy_mgr_mac_freq_list_allow(mut mac_freq_list: *mut u32, mut mac_mode_list: *mut u8, mut mac_freq_num: u8, mut force_scc: bool) -> bool {
    let mut sta: u8 = (0 as u8);
    let mut ap: u8 = (0 as u8);
    let mut i: u8 = 0 as u8;
    match ((((mac_freq_num) as i32)) as i128) {
        1 | 2 => '__kf_sw_1: {
            return ((1 as i32)) != 0;
        },
        3 => '__kf_sw_1: {
            if (((!(force_scc))) && ((((((*(mac_freq_list).wrapping_offset(((0 as i32)) as isize))) != ((*(mac_freq_list).wrapping_offset(((1 as i32)) as isize))))) || ((((*(mac_freq_list).wrapping_offset(((0 as i32)) as isize))) != ((*(mac_freq_list).wrapping_offset(((2 as i32)) as isize)))))))) {
                return ((0 as i32)) != 0;
            }
            {
                i = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < (((mac_freq_num) as i32)))) { break '__kf_loop_2; }
                    if (((((((*(mac_mode_list).wrapping_offset((i) as isize))) as i32)) == ((0 as i32)))) || ((((((*(mac_mode_list).wrapping_offset((i) as isize))) as i32)) == ((2 as i32))))) {
                        { let __old = sta; let __nv = (__old).wrapping_add(1); sta = __nv; __old };
                    } else {
                        { let __old = ap; let __nv = (__old).wrapping_add(1); ap = __nv; __old };
                    }
                }
            }
            if ((((((sta) as i32)) == ((1 as i32)))) && (((((ap) as i32)) == ((2 as i32))))) {
                return ((1 as i32)) != 0;
            }
            if ((((ap) as i32)) == ((3 as i32))) {
                return ((1 as i32)) != 0;
            }
            return ((0 as i32)) != 0;
        },
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
    }
    false
}

// source line 2466
unsafe extern "C" fn policy_mgr_ml_sta_active_freq(mut psoc: *mut wlan_objmgr_psoc, mut ch_freq: u32, mut mode: u32, mut ext_flags: u32, mut ml_sta_link0_freq: *mut u32, mut ml_sta_link1_freq: *mut u32) {
    let mut num_ml_sta: u8 = (0 as u8);
    let mut num_disabled_ml_sta: u8 = (0 as u8);
    let mut num_active_ml_sta: u8 = 0 as u8;
    let mut ml_sta_vdev_lst: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut ml_freq_lst: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut conc_ext_flags: conc_ext_flag = core::mem::zeroed::<conc_ext_flag>();
    (conc_ext_flags).value = ext_flags;
    policy_mgr_get_ml_sta_info_psoc(psoc, (((&raw mut (num_ml_sta))) as *mut u8), (((&raw mut (num_disabled_ml_sta))) as *mut u8), (((&raw mut (ml_sta_vdev_lst))) as *mut u8), (((&raw mut (ml_freq_lst))) as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
    if ((((((((num_ml_sta) as i32)) > ((4 as i32)))) || (((((num_disabled_ml_sta) as i32)) > ((4 as i32)))))) || (((((num_ml_sta) as i32)) <= (((num_disabled_ml_sta) as i32))))) {
        if (((((num_ml_sta) as i32)) != 0) || ((((num_disabled_ml_sta) as i32)) != 0)) {
            __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"unexpected ml sta num %d %d\0".as_ptr()) as *const u8), ((num_ml_sta) as i32), ((num_disabled_ml_sta) as i32));
        }
        return;
    }
    num_active_ml_sta = num_ml_sta;
    if ((((num_ml_sta) as i32)) >= (((num_disabled_ml_sta) as i32))) {
        num_active_ml_sta = ((((((num_ml_sta) as i32)).wrapping_sub(((num_disabled_ml_sta) as i32)))) as u8);
    }
    if ((((num_active_ml_sta) as i32)) > ((1 as i32))) {
        (*(ml_sta_link0_freq)) = (*((((&raw mut (ml_freq_lst))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        (*(ml_sta_link1_freq)) = (*((((&raw mut (ml_freq_lst))) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
    } else {
        if ((((((((num_active_ml_sta) as i32)) > ((0 as i32)))) && ((((conc_ext_flag::__bf_get_mlo((((&raw mut (conc_ext_flags))) as *const conc_ext_flag))) as i32)) != 0))) && (((mode) == ((0 as u32))))) {
            (*(ml_sta_link0_freq)) = (*((((&raw mut (ml_freq_lst))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
            (*(ml_sta_link1_freq)) = ch_freq;
        }
    }
}

// source line 2517
unsafe extern "C" fn policy_mgr_if_max_two_home_channel_used(mut freq: *mut u32, mut mac_freq_num: u8) -> bool {
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut freq_sets: u8 = (0 as u8);
    let mut match_freq: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    match ((((mac_freq_num) as i32)) as i128) {
        1 | 2 => '__kf_sw_1: {
            return ((1 as i32)) != 0;
        },
        3 => '__kf_sw_1: {
            {
                i = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_2; }
                    {
                        j = ((((((i) as i32)).wrapping_add((1 as i32)))) as u8);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((((j) as i32)) < ((4 as i32)))) { break '__kf_loop_3; }
                            if (((((((*(freq).wrapping_offset((i) as isize))) == ((*(freq).wrapping_offset((j) as isize))))) && ((((*(freq).wrapping_offset((i) as isize))) != ((0 as u32)))))) && ((((*(freq).wrapping_offset((j) as isize))) != ((0 as u32))))) {
                                { let __lp = ((((((&raw mut (match_freq))) as *mut u8)).wrapping_offset((i) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                                (*(freq).wrapping_offset((i) as isize)) = (0 as u32);
                                (*(freq).wrapping_offset((j) as isize)) = (0 as u32);
                            }
                        }
                    }
                }
            }
            {
                i = (0 as u8);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_4; }
                    if (((((*((((&raw mut (match_freq))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) == ((1 as i32))) {
                        { let __old = freq_sets; let __nv = (__old).wrapping_add(1); freq_sets = __nv; __old };
                    }
                }
            }
            return ((((freq_sets) as i32)) >= ((1 as i32)));
        },
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
    }
    false
}

// source line 2552
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_allow_4th_new_freq(mut psoc: *mut wlan_objmgr_psoc, mut ch_freq: u32, mut mode: u32, mut ext_flags: u32) -> bool {
    let mut conn: *mut policy_mgr_conc_connection_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_conc_connection_info);
    let mut mac_freq_list: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut mac_mode_list: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut mac_freq_num: u8 = 0 as u8;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut ml_sta_link0_freq: u32 = 0 as u32;
    let mut ml_sta_link1_freq: u32 = 0 as u32;
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut k: u8 = 0 as u8;
    let mut nan: u8 = 0 as u8;
    let mut sap: u8 = 0 as u8;
    let mut sta: u8 = 0 as u8;
    let mut ndi: u8 = 0 as u8;
    let mut p2p: u8 = 0 as u8;
    let mut freq_range: *mut policy_mgr_freq_range = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_freq_range);
    let mut emlsr_links_with_aux: bool = false;
    let mut mac_id: u8 = 0 as u8;
    let mut force_scc: bool = false;
    let mut freq: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut max_freq_num: u8 = 0 as u8;
    '__lbl_end: {
        conn = (((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info);
        ml_sta_link0_freq = (0 as u32);
        ml_sta_link1_freq = (0 as u32);
        nan = (0 as u8);
        sap = (0 as u8);
        sta = (0 as u8);
        ndi = (0 as u8);
        emlsr_links_with_aux = ((0 as i32)) != 0;
        force_scc = policy_mgr_is_3vifs_mcc_to_scc_enabled(psoc);
        freq = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
        max_freq_num = (0 as u8);
        pm_ctx = policy_mgr_get_context(psoc);
        if (!(!(pm_ctx).is_null())) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_allow_4th_new_freq\0".as_ptr()) as *const u8));
            return ((0 as i32)) != 0;
        }
        if (!(policy_mgr_is_hw_dbs_capable(psoc))) {
            return ((0 as i32)) != 0;
        }
        policy_mgr_ml_sta_active_freq(psoc, ch_freq, mode, ext_flags, (((&raw mut (ml_sta_link0_freq))) as *mut u32), (((&raw mut (ml_sta_link1_freq))) as *mut u32));
        if (((((((((((ml_sta_link0_freq) != 0) && ((!(wlan_reg_is_24ghz_ch_freq(ml_sta_link0_freq)))))) && ((ml_sta_link1_freq) != 0))) && ((!(wlan_reg_is_24ghz_ch_freq(ml_sta_link1_freq)))))) && ((((policy_mgr_is_mlo_in_mode_emlsr(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) as i32)) != 0))) && ((((wlan_mlme_is_aux_emlsr_support(psoc)) as i32)) != 0)) {
            emlsr_links_with_aux = ((1 as i32)) != 0;
        }
        {
            j = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((((j) as i32)) < ((8 as i32)))) { break '__kf_loop_1; }
                if (!(policy_mgr_is_supported_hw_mode(psoc, pm_ctx, ((j) as u32)))) {
                    continue '__kf_loop_1;
                }
                freq_range = (((((((&raw mut ((*(pm_ctx)).hw_mode).freq_range_caps)) as *mut [policy_mgr_freq_range; 2])).wrapping_offset((j) as isize))) as *mut policy_mgr_freq_range);
                mac_id = (0 as u8);
                if (((((ml_sta_link0_freq) != 0) && ((ml_sta_link1_freq) != 0))) && ((((policy_mgr_2_freq_same_mac_id_in_freq_range(pm_ctx, freq_range, ml_sta_link0_freq, ml_sta_link1_freq, (((&raw mut (mac_id))) as *mut u8))) as i32)) != 0)) {
                    if (!((((((emlsr_links_with_aux) as i32)) != 0) && (((((mac_id) as i32)) == ((1 as i32))))))) {
                        continue '__kf_loop_1;
                    }
                }
                {
                    i = (0 as u8);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_2; }
                        policy_mgr_get_mac_freq_list(freq_range, i, (((&raw mut (mac_freq_list))) as *mut u32), (((&raw mut (mac_mode_list))) as *mut u8), (((&raw mut (mac_freq_num))) as *mut u8), ((*(conn).wrapping_offset(((0 as i32)) as isize))).freq, ((*(conn).wrapping_offset(((0 as i32)) as isize))).mode, ((*(conn).wrapping_offset(((1 as i32)) as isize))).freq, ((*(conn).wrapping_offset(((1 as i32)) as isize))).mode, ((*(conn).wrapping_offset(((2 as i32)) as isize))).freq, ((*(conn).wrapping_offset(((2 as i32)) as isize))).mode, ch_freq, mode);
                        if (!(policy_mgr_mac_freq_list_allow((((&raw mut (mac_freq_list))) as *mut u32), (((&raw mut (mac_mode_list))) as *mut u8), mac_freq_num, force_scc))) {
                            break '__kf_loop_2;
                        }
                    }
                }
                if ((((i) as i32)) == ((2 as i32))) {
                    __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"new freq %d mode %s is allowed in hw mode %s\0".as_ptr()) as *const u8), ch_freq, device_mode_to_string(mode), policy_mgr_hw_mode_to_str(((j) as u32)));
                    return ((1 as i32)) != 0;
                }
                { { { { { let __v: u8 = (0 as u8); sta = __v; __v }; { let __v: u8 = (0 as u8); p2p = __v; __v } }; { let __v: u8 = (0 as u8); nan = __v; __v } }; { let __v: u8 = (0 as u8); ndi = __v; __v } }; { let __v: u8 = (0 as u8); sap = __v; __v } };
                {
                    i = (0 as u8);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_3; }
                        if (((!(wlan_nan_is_sta_p2p_ndp_supported(psoc)))) && ((!(wlan_nan_is_sta_sap_nan_allowed(psoc))))) {
                            break '__kf_loop_3;
                        }
                        policy_mgr_get_mac_freq_list(freq_range, i, (((&raw mut (mac_freq_list))) as *mut u32), (((&raw mut (mac_mode_list))) as *mut u8), (((&raw mut (mac_freq_num))) as *mut u8), ((*(conn).wrapping_offset(((0 as i32)) as isize))).freq, ((*(conn).wrapping_offset(((0 as i32)) as isize))).mode, ((*(conn).wrapping_offset(((1 as i32)) as isize))).freq, ((*(conn).wrapping_offset(((1 as i32)) as isize))).mode, ((*(conn).wrapping_offset(((2 as i32)) as isize))).freq, ((*(conn).wrapping_offset(((2 as i32)) as isize))).mode, ch_freq, mode);
                        {
                            k = (0 as u8);
                            let mut __kf_first_4: bool = true;
                            '__kf_loop_4: loop {
                                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                                if !(((((k) as i32)) < (((mac_freq_num) as i32)))) { break '__kf_loop_4; }
                                if (((((*((((&raw mut (mac_mode_list))) as *mut u8)).wrapping_offset((k) as isize))) as i32)) == ((0 as i32))) {
                                    { let __old = sta; let __nv = (__old).wrapping_add(1); sta = __nv; __old };
                                } else {
                                    if (((((((*((((&raw mut (mac_mode_list))) as *mut u8)).wrapping_offset((k) as isize))) as i32)) == ((2 as i32)))) || ((((((*((((&raw mut (mac_mode_list))) as *mut u8)).wrapping_offset((k) as isize))) as i32)) == ((3 as i32))))) {
                                        { let __old = p2p; let __nv = (__old).wrapping_add(1); p2p = __nv; __old };
                                    } else {
                                        if (((((*((((&raw mut (mac_mode_list))) as *mut u8)).wrapping_offset((k) as isize))) as i32)) == ((5 as i32))) {
                                            { let __old = nan; let __nv = (__old).wrapping_add(1); nan = __nv; __old };
                                        } else {
                                            if (((((*((((&raw mut (mac_mode_list))) as *mut u8)).wrapping_offset((k) as isize))) as i32)) == ((4 as i32))) {
                                                { let __old = ndi; let __nv = (__old).wrapping_add(1); ndi = __nv; __old };
                                            } else {
                                                if (((((*((((&raw mut (mac_mode_list))) as *mut u8)).wrapping_offset((k) as isize))) as i32)) == ((1 as i32))) {
                                                    { let __old = sap; let __nv = (__old).wrapping_add(1); sap = __nv; __old };
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        {
                            i = (0 as u8);
                            let mut __kf_first_5: bool = true;
                            '__kf_loop_5: loop {
                                if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((((i) as u64)) < ((4 as u64)))) { break '__kf_loop_5; }
                                if (((((((((*((((&raw mut (mac_mode_list))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) != ((4 as i32)))) && ((((((*((((&raw mut (mac_mode_list))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) != ((5 as i32)))))) && ((((*((((&raw mut (mac_freq_list))) as *mut u32)).wrapping_offset((i) as isize))) != ((0 as u32))))) {
                                    (*((((&raw mut (freq))) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (mac_freq_list))) as *mut u32)).wrapping_offset((i) as isize));
                                    { let __old = max_freq_num; let __nv = (__old).wrapping_add(1); max_freq_num = __nv; __old };
                                }
                            }
                        }
                        if (!(policy_mgr_if_max_two_home_channel_used((((&raw mut (freq))) as *mut u32), max_freq_num))) {
                            break '__lbl_end;
                        }
                    }
                }
                if (((((wlan_nan_is_sta_p2p_ndp_supported(psoc)) as i32)) != 0) && (((((((((((sta) as i32)) == ((2 as i32)))) && (((((nan) as i32)) == ((1 as i32)))))) && (((((p2p) as i32)) == ((1 as i32)))))) || (((((((((((sta) as i32)) == ((1 as i32)))) && (((((nan) as i32)) == ((1 as i32)))))) && (((((ndi) as i32)) == ((1 as i32)))))) && (((((p2p) as i32)) == ((1 as i32))))))))) {
                    __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"new freq %d mode %s is allowed in hw mode %s sta %d nan %d p2p %d ndi %d\0".as_ptr()) as *const u8), ch_freq, device_mode_to_string(mode), policy_mgr_hw_mode_to_str(((j) as u32)), ((sta) as i32), ((nan) as i32), ((p2p) as i32), ((ndi) as i32));
                    return ((1 as i32)) != 0;
                }
                if ((((((((((((sta) as i32)) == ((2 as i32)))) && (((((nan) as i32)) == ((1 as i32)))))) && (((((sap) as i32)) == ((1 as i32)))))) || (((((((((((sta) as i32)) == ((1 as i32)))) && (((((nan) as i32)) == ((1 as i32)))))) && (((((ndi) as i32)) == ((1 as i32)))))) && (((((sap) as i32)) == ((1 as i32)))))))) && ((((wlan_nan_is_sta_sap_nan_allowed(psoc)) as i32)) != 0)) {
                    __qdf_trace_noop((((79 as i32)) as u32), ((b"new freq %d mode %s is allowed in hw mode %s sta %d nan %d sap %d ndi %d\0".as_ptr()) as *const u8), ch_freq, device_mode_to_string(mode), policy_mgr_hw_mode_to_str(((j) as u32)), ((sta) as i32), ((nan) as i32), ((sap) as i32), ((ndi) as i32));
                    return ((1 as i32)) != 0;
                }
            }
        }
    } // label: end
    __qdf_trace_noop((((79 as i32)) as u32), ((b"the 4th new freq %d mode %s is not allowed in any hw mode\0".as_ptr()) as *const u8), ch_freq, device_mode_to_string(mode));
    return ((0 as i32)) != 0;
    false
}

// source line 2731
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_are_sbs_chan(mut psoc: *mut wlan_objmgr_psoc, mut freq_1: u32, mut freq_2: u32) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        return ((0 as i32)) != 0;
    }
    if (!(policy_mgr_is_hw_sbs_capable(psoc))) {
        return ((0 as i32)) != 0;
    }
    if (((((wlan_reg_is_24ghz_ch_freq(freq_1)) as i32)) != 0) || ((((wlan_reg_is_24ghz_ch_freq(freq_2)) as i32)) != 0)) {
        return ((0 as i32)) != 0;
    }
    return (!(policy_mgr_2_freq_same_mac_in_sbs(pm_ctx, freq_1, freq_2)));
}

// source line 2750
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_current_hwmode_sbs(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut hw_mode: policy_mgr_hw_mode_params = core::mem::zeroed::<policy_mgr_hw_mode_params>();
    if (!(policy_mgr_is_hw_sbs_capable(psoc))) {
        return ((0 as i32)) != 0;
    }
    if (((0 as u32)) != (policy_mgr_get_current_hw_mode(psoc, (((&raw mut (hw_mode))) as *mut policy_mgr_hw_mode_params)))) {
        return ((0 as i32)) != 0;
    }
    if ((((((hw_mode).sbs_cap) as i32)) != 0) && ((((policy_mgr_is_cur_freq_range_sbs(psoc)) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2767
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_init_dbs_hw_mode(mut psoc: *mut wlan_objmgr_psoc, mut num_dbs_hw_modes: u32, mut ev_wlan_dbs_hw_mode_list: *mut u32) {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_init_dbs_hw_mode\0".as_ptr()) as *const u8));
        return;
    }
    (*(pm_ctx)).num_dbs_hw_modes = num_dbs_hw_modes;
    ((*(pm_ctx)).hw_mode).hw_mode_list = ((__qdf_mem_malloc((((8u64)).wrapping_mul((((*(pm_ctx)).num_dbs_hw_modes) as u64))), ((b"policy_mgr_init_dbs_hw_mode\0".as_ptr()) as *const u8), (((2782 as i32)) as u32))) as *mut u64);
    if (!(!(((*(pm_ctx)).hw_mode).hw_mode_list).is_null())) {
        (*(pm_ctx)).num_dbs_hw_modes = (0 as u32);
        return;
    }
    qdf_mem_copy(((((*(pm_ctx)).hw_mode).hw_mode_list) as *mut core::ffi::c_void), ((ev_wlan_dbs_hw_mode_list) as *const core::ffi::c_void), (((((8u64)).wrapping_mul((((*(pm_ctx)).num_dbs_hw_modes) as u64)))) as u32));
    policy_mgr_dump_dbs_hw_mode(psoc);
}

// source line 2796
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_dump_dbs_hw_mode(mut psoc: *mut wlan_objmgr_psoc) {
    let mut i: u32 = 0 as u32;
    let mut param: u32 = 0 as u32;
    let mut param1: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_dump_dbs_hw_mode\0".as_ptr()) as *const u8));
        return;
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"old_hw_mode_index=%d, new_hw_mode_index=%d\0".as_ptr()) as *const u8), (*(pm_ctx)).old_hw_mode_index, (*(pm_ctx)).new_hw_mode_index);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(pm_ctx)).num_dbs_hw_modes))) { break '__kf_loop_1; }
            param = (((*(((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((i) as isize))) as u32);
            param1 = (((((*(((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((i) as isize))) >> (((32 as i32)) as u32))) as u32);
            __qdf_trace_noop((((79 as i32)) as u32), ((b"[%d] 0x%x 0x%x\0".as_ptr()) as *const u8), i, param, param1);
            __qdf_trace_noop((((79 as i32)) as u32), ((b"[%d]-MAC0: tx_ss:%d rx_ss:%d bw_idx:%d band_cap:%d\0".as_ptr()) as *const u8), i, ((((param) & (((((-268435456i128) as i32)) as u32)))) >> (((28 as i32)) as u32)), ((((param) & ((((251658240 as i32)) as u32)))) >> (((24 as i32)) as u32)), ((((param) & ((((61440 as i32)) as u32)))) >> (((12 as i32)) as u32)), ((((param) & ((((24 as i32)) as u32)))) >> (((3 as i32)) as u32)));
            __qdf_trace_noop((((79 as i32)) as u32), ((b"[%d]-MAC1: tx_ss:%d rx_ss:%d bw_idx:%d\0".as_ptr()) as *const u8), i, ((((param) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32)), ((((param) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32)), ((((param) & ((((3840 as i32)) as u32)))) >> (((8 as i32)) as u32)));
            __qdf_trace_noop((((79 as i32)) as u32), ((b"[%d] DBS:%d SBS:%d hw_mode_id:%d\0".as_ptr()) as *const u8), i, ((((param) & ((((128 as i32)) as u32)))) >> (((7 as i32)) as u32)), ((((param) & ((((32 as i32)) as u32)))) >> (((5 as i32)) as u32)), ((param) & ((((7 as i32)) as u32))));
        }
    }
}

// source line 2834
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_init_dbs_config(mut psoc: *mut wlan_objmgr_psoc, mut scan_config: u32, mut fw_config: u32) {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut dual_mac_feature: u8 = 0 as u8;
    '__lbl_done: {
        pm_ctx = policy_mgr_get_context(psoc);
        if (!(!(pm_ctx).is_null())) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_init_dbs_config\0".as_ptr()) as *const u8));
            return;
        }
        ((*(pm_ctx)).dual_mac_cfg).cur_scan_config = (0 as u32);
        ((*(pm_ctx)).dual_mac_cfg).cur_fw_mode_config = (0 as u32);
        dual_mac_feature = ((*(pm_ctx)).cfg).dual_mac_feature;
        if ((((dual_mac_feature) as i32)) == ((1 as i32))) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Disabling dual mac capabilities\0".as_ptr()) as *const u8), ((b"policy_mgr_init_dbs_config\0".as_ptr()) as *const u8));
            break '__lbl_done;
        }
        {
            { let __lp = ((&raw mut ((*(pm_ctx)).dual_mac_cfg).cur_scan_config)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((268435456 as u32))))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut ((*(pm_ctx)).dual_mac_cfg).cur_scan_config)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((scan_config) & ((268435456 as u32)))) >> (((28 as i32)) as u32))) & ((1 as u32)))) << (((28 as i32)) as u32)))); *__lp = __nv; __nv };
        }
        {
            { let __lp = ((&raw mut ((*(pm_ctx)).dual_mac_cfg).cur_scan_config)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((134217728 as u32))))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut ((*(pm_ctx)).dual_mac_cfg).cur_scan_config)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((scan_config) & ((134217728 as u32)))) >> (((27 as i32)) as u32))) & ((1 as u32)))) << (((27 as i32)) as u32)))); *__lp = __nv; __nv };
        }
        {
            { let __lp = ((&raw mut ((*(pm_ctx)).dual_mac_cfg).cur_scan_config)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2147483648 as u32))))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut ((*(pm_ctx)).dual_mac_cfg).cur_scan_config)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((scan_config) & ((2147483648 as u32)))) >> (((31 as i32)) as u32))) & ((1 as u32)))) << (((31 as i32)) as u32)))); *__lp = __nv; __nv };
        }
        {
            { let __lp = ((&raw mut ((*(pm_ctx)).dual_mac_cfg).cur_scan_config)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((1073741824 as u32))))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut ((*(pm_ctx)).dual_mac_cfg).cur_scan_config)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((scan_config) & ((1073741824 as u32)))) >> (((30 as i32)) as u32))) & ((1 as u32)))) << (((30 as i32)) as u32)))); *__lp = __nv; __nv };
        }
        {
            { let __lp = ((&raw mut ((*(pm_ctx)).dual_mac_cfg).cur_scan_config)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((536870912 as u32))))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut ((*(pm_ctx)).dual_mac_cfg).cur_scan_config)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((scan_config) & ((536870912 as u32)))) >> (((29 as i32)) as u32))) & ((1 as u32)))) << (((29 as i32)) as u32)))); *__lp = __nv; __nv };
        }
        {
            { let __lp = ((&raw mut ((*(pm_ctx)).dual_mac_cfg).cur_fw_mode_config)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2147483648 as u32))))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut ((*(pm_ctx)).dual_mac_cfg).cur_fw_mode_config)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((fw_config) & ((2147483648 as u32)))) >> (((31 as i32)) as u32))) & ((1 as u32)))) << (((31 as i32)) as u32)))); *__lp = __nv; __nv };
        }
        {
            { let __lp = ((&raw mut ((*(pm_ctx)).dual_mac_cfg).cur_fw_mode_config)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((1073741824 as u32))))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut ((*(pm_ctx)).dual_mac_cfg).cur_fw_mode_config)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((fw_config) & ((1073741824 as u32)))) >> (((30 as i32)) as u32))) & ((1 as u32)))) << (((30 as i32)) as u32)))); *__lp = __nv; __nv };
        }
        {
            { let __lp = ((&raw mut ((*(pm_ctx)).dual_mac_cfg).cur_fw_mode_config)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((536870912 as u32))))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut ((*(pm_ctx)).dual_mac_cfg).cur_fw_mode_config)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((fw_config) & ((536870912 as u32)))) >> (((29 as i32)) as u32))) & ((1 as u32)))) << (((29 as i32)) as u32)))); *__lp = __nv; __nv };
        }
    } // label: done
    ((*(pm_ctx)).dual_mac_cfg).prev_scan_config = ((*(pm_ctx)).dual_mac_cfg).cur_scan_config;
    ((*(pm_ctx)).dual_mac_cfg).prev_fw_mode_config = ((*(pm_ctx)).dual_mac_cfg).cur_fw_mode_config;
    __qdf_trace_noop((((79 as i32)) as u32), ((b"cur_scan_config:%x cur_fw_mode_config:%x\0".as_ptr()) as *const u8), ((*(pm_ctx)).dual_mac_cfg).cur_scan_config, ((*(pm_ctx)).dual_mac_cfg).cur_fw_mode_config);
}

// source line 2897
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_init_sbs_fw_config(mut psoc: *mut wlan_objmgr_psoc, mut fw_config: u32) {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut sbs_enabled: bool = false;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_init_sbs_fw_config\0".as_ptr()) as *const u8));
        return;
    }
    sbs_enabled = ((*(pm_ctx)).cfg).sbs_enable;
    if (!(sbs_enabled)) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"SBS not enabled from ini\0".as_ptr()) as *const u8));
        return;
    }
    {
        { let __lp = ((&raw mut ((*(pm_ctx)).dual_mac_cfg).cur_fw_mode_config)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((67108864 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut ((*(pm_ctx)).dual_mac_cfg).cur_fw_mode_config)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((fw_config) & ((67108864 as u32)))) >> (((26 as i32)) as u32))) & ((1 as u32)))) << (((26 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"fw_mode config updated from %x to %x\0".as_ptr()) as *const u8), ((*(pm_ctx)).dual_mac_cfg).prev_fw_mode_config, ((*(pm_ctx)).dual_mac_cfg).cur_fw_mode_config);
    ((*(pm_ctx)).dual_mac_cfg).prev_fw_mode_config = ((*(pm_ctx)).dual_mac_cfg).cur_fw_mode_config;
}

// source line 2931
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_update_dbs_scan_config(mut psoc: *mut wlan_objmgr_psoc) {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_update_dbs_scan_config\0".as_ptr()) as *const u8));
        return;
    }
    ((*(pm_ctx)).dual_mac_cfg).prev_scan_config = ((*(pm_ctx)).dual_mac_cfg).cur_scan_config;
    ((*(pm_ctx)).dual_mac_cfg).cur_scan_config = ((*(pm_ctx)).dual_mac_cfg).req_scan_config;
}

// source line 2947
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_update_dbs_fw_config(mut psoc: *mut wlan_objmgr_psoc) {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_update_dbs_fw_config\0".as_ptr()) as *const u8));
        return;
    }
    ((*(pm_ctx)).dual_mac_cfg).prev_fw_mode_config = ((*(pm_ctx)).dual_mac_cfg).cur_fw_mode_config;
    ((*(pm_ctx)).dual_mac_cfg).cur_fw_mode_config = ((*(pm_ctx)).dual_mac_cfg).req_fw_mode_config;
}

// source line 2963
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_update_dbs_req_config(mut psoc: *mut wlan_objmgr_psoc, mut scan_config: u32, mut fw_mode_config: u32) {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_update_dbs_req_config\0".as_ptr()) as *const u8));
        return;
    }
    ((*(pm_ctx)).dual_mac_cfg).req_scan_config = scan_config;
    ((*(pm_ctx)).dual_mac_cfg).req_fw_mode_config = fw_mode_config;
}

// source line 2977
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_dbs_plus_agile_scan_config(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut scan_config: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    if policy_mgr_is_dual_mac_disabled_in_ini(psoc) {
        return ((0 as i32)) != 0;
    }
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_dbs_plus_agile_scan_config\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    scan_config = ((*(pm_ctx)).dual_mac_cfg).cur_scan_config;
    return (((((scan_config) & ((1073741824 as u32)))) >> (((30 as i32)) as u32))) != 0;
}

// source line 2997
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_single_mac_scan_with_dfs_config(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut scan_config: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    if policy_mgr_is_dual_mac_disabled_in_ini(psoc) {
        return ((0 as i32)) != 0;
    }
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_single_mac_scan_with_dfs_config\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    scan_config = ((*(pm_ctx)).dual_mac_cfg).cur_scan_config;
    return (((((scan_config) & ((536870912 as u32)))) >> (((29 as i32)) as u32))) != 0;
}

// source line 3018
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_num_dbs_hw_modes(mut psoc: *mut wlan_objmgr_psoc) -> i8 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_num_dbs_hw_modes\0".as_ptr()) as *const u8));
        return ((((22 as i32)).wrapping_neg()) as i8);
    }
    return (((*(pm_ctx)).num_dbs_hw_modes) as i8);
}

// source line 3030
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_find_if_fw_supports_dbs(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut dbs_support: bool = false;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_find_if_fw_supports_dbs\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"Invalid WMI handle\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    dbs_support = wmi_service_enabled(wmi_handle, (((85 as i32)) as u32));
    if (!(dbs_support)) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 3061
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_find_if_hwlist_has_dbs(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut param: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut found: u32 = (0 as u32);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_find_if_hwlist_has_dbs\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(pm_ctx)).num_dbs_hw_modes))) { break '__kf_loop_1; }
            param = (((*(((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((i) as isize))) as u32);
            if (((((param) & ((((128 as i32)) as u32)))) >> (((7 as i32)) as u32))) != 0 {
                found = (((1 as i32)) as u32);
                break '__kf_loop_1;
            }
        }
    }
    if (found) != 0 {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 3085
unsafe extern "C" fn policy_mgr_find_if_hwlist_has_sbs(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut param: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_find_if_hwlist_has_sbs\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(pm_ctx)).num_dbs_hw_modes))) { break '__kf_loop_1; }
            param = (((*(((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((i) as isize))) as u32);
            if (((((param) & ((((32 as i32)) as u32)))) >> (((5 as i32)) as u32))) != 0 {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 3106
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_dbs_scan_allowed(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut dbs_type: u8 = (((1 as i32)) as u8);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_is_dbs_scan_allowed\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (((!(policy_mgr_find_if_fw_supports_dbs(psoc)))) || ((!(policy_mgr_find_if_hwlist_has_dbs(psoc))))) {
        return ((0 as i32)) != 0;
    }
    policy_mgr_get_dual_mac_feature(psoc, (((&raw mut (dbs_type))) as *mut u8));
    match ((((dbs_type) as i32)) as i128) {
        1 | 5 => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
        _ => '__kf_sw_1: {
            return ((1 as i32)) != 0;
        },
    }
    false
}

// source line 3137
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_hw_dbs_capable(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    if (!(policy_mgr_is_dbs_enable(psoc))) {
        return ((0 as i32)) != 0;
    }
    if (!(policy_mgr_find_if_fw_supports_dbs(psoc))) {
        return ((0 as i32)) != 0;
    }
    if (!(policy_mgr_find_if_hwlist_has_dbs(psoc))) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"HW mode list has no DBS\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 3153
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_hw_emlsr_capable(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut param: u64 = 0 as u64;
    let mut i: u64 = 0 as u64;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_is_hw_emlsr_capable\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    {
        i = (0 as u64);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(pm_ctx)).num_dbs_hw_modes) as u64)))) { break '__kf_loop_1; }
            param = (*(((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((i) as isize));
            if (((((param) >> (((32 as i32)) as u32))) & ((1 as u64)))) != 0 {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 3173
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_current_hwmode_dbs(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut hw_mode: policy_mgr_hw_mode_params = core::mem::zeroed::<policy_mgr_hw_mode_params>();
    if (!(policy_mgr_is_hw_dbs_capable(psoc))) {
        return ((0 as i32)) != 0;
    }
    if (((0 as u32)) != (policy_mgr_get_current_hw_mode(psoc, (((&raw mut (hw_mode))) as *mut policy_mgr_hw_mode_params)))) {
        return ((0 as i32)) != 0;
    }
    if (!(((hw_mode).dbs_cap) != 0)) {
        return ((0 as i32)) != 0;
    }
    if (!(policy_mgr_is_hw_sbs_capable(psoc))) {
        return ((1 as i32)) != 0;
    }
    if (!(policy_mgr_is_cur_freq_range_sbs(psoc))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 3198
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_pcl_weightage_required(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut dual_sta_policy: *mut dual_sta_policy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dual_sta_policy);
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"policy_mgr_is_pcl_weightage_required\0".as_ptr()) as *const u8), (((3203 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return ((1 as i32)) != 0;
    }
    dual_sta_policy = (((&raw mut (((*(mlme_obj)).cfg).gen).dual_sta_policy)) as *mut dual_sta_policy);
    if (((((((*(dual_sta_policy)).concurrent_sta_policy) as i32)) == ((0 as i32)))) && ((((((*(dual_sta_policy)).primary_vdev_id) as i32)) != ((255 as i32))))) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 3219
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_sta_sap_mcc_weightage_required(mut psoc: *mut wlan_objmgr_psoc, mut sta_pdev: *mut wlan_objmgr_pdev, mut sta_freq: u32) -> bool {
    let mut mcc_to_scc_switch: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut sap_vdev_id_list: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut sap_op_ch_freq_list: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut sap_count: u8 = 0 as u8;
    let mut allow_2ghz_only: bool = ((0 as i32)) != 0;
    let mut allow_6ghz: bool = ((1 as i32)) != 0;
    let mut acs_band: u32 = (((4 as i32)) as u32);
    let mut status: u32 = 0 as u32;
    let mut sap_freq: u32 = 0 as u32;
    let mut sap_vdev_id: u8 = 0 as u8;
    let mut sta_sap_scc_on_dfs_chan: u32 = 0 as u32;
    let mut indoor_support: bool = false;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_is_sta_sap_mcc_weightage_required\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if policy_mgr_is_hw_dbs_capable(psoc) {
        return ((0 as i32)) != 0;
    }
    mcc_to_scc_switch = policy_mgr_get_mcc_to_scc_switch_mode(psoc);
    if ((mcc_to_scc_switch) != ((((6 as i32)) as u32))) {
        return ((0 as i32)) != 0;
    }
    sap_count = ((policy_mgr_get_mode_specific_conn_info(psoc, (((&raw mut (sap_op_ch_freq_list))) as *mut u32), (((&raw mut (sap_vdev_id_list))) as *mut u8), (((1 as i32)) as u32))) as u8);
    if (!((sap_count) != 0)) {
        return ((0 as i32)) != 0;
    }
    sap_freq = (*((((&raw mut (sap_op_ch_freq_list))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    sap_vdev_id = (*((((&raw mut (sap_vdev_id_list))) as *mut u8)).wrapping_offset(((0 as i32)) as isize));
    if (((*(pm_ctx)).hdd_cbacks).wlan_get_sap_acs_band).is_some() {
        status = ((((*(pm_ctx)).hdd_cbacks).wlan_get_sap_acs_band).unwrap_unchecked())(psoc, sap_vdev_id, (((&raw mut (acs_band))) as *mut u32));
        if (((0 as u32)) == (status)) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"acs_band: %d\0".as_ptr()) as *const u8), acs_band);
        }
    }
    if ((((((acs_band) == ((0 as u32)))) || (((acs_band) == ((((1 as i32)) as u32)))))) && ((((wlan_reg_is_24ghz_ch_freq(sap_freq)) as i32)) != 0)) {
        allow_2ghz_only = ((1 as i32)) != 0;
    }
    if (((((sap_freq) != 0) && ((!(wlan_reg_is_6ghz_chan_freq(((sap_freq) as u16))))))) && ((!(policy_mgr_get_ap_6ghz_capable(psoc, sap_vdev_id, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32)))))) {
        allow_6ghz = ((0 as i32)) != 0;
    }
    sta_sap_scc_on_dfs_chan = ((policy_mgr_is_sta_sap_scc_allowed_on_dfs_chan(psoc)) as u32);
    indoor_support = policy_mgr_get_sta_sap_scc_allowed_on_indoor_chnl(psoc);
    if (((((allow_2ghz_only) as i32)) != 0) && ((!(wlan_reg_is_24ghz_ch_freq(sta_freq))))) {
        return ((1 as i32)) != 0;
    } else {
        if (((((((!(allow_6ghz))) && ((((wlan_reg_is_6ghz_chan_freq(((sta_freq) as u16))) as i32)) != 0))) || ((((((wlan_reg_is_dfs_for_freq(sta_pdev, sta_freq)) as i32)) != 0) && ((!((sta_sap_scc_on_dfs_chan) != 0))))))) || ((((((wlan_reg_is_freq_indoor(sta_pdev, sta_freq)) as i32)) != 0) && ((!(indoor_support)))))) {
            return ((1 as i32)) != 0;
        }
    }
    return ((0 as i32)) != 0;
}

// source line 3300
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_interband_mcc_supported(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_is_interband_mcc_supported\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"Invalid WMI handle\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (!(wmi_service_enabled(wmi_handle, (((207 as i32)) as u32))));
}

// source line 3321
unsafe extern "C" fn policy_mgr_is_sbs_enable(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_is_sbs_enable\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (((((((*(pm_ctx)).dual_mac_cfg).cur_fw_mode_config) & ((67108864 as u32)))) >> (((26 as i32)) as u32))) != 0 {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 3342
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_hw_sbs_capable(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    if (!(policy_mgr_is_sbs_enable(psoc))) {
        __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"SBS INI is disabled\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (!(policy_mgr_find_if_fw_supports_dbs(psoc))) {
        __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"fw doesn't support dual band\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (!(policy_mgr_find_if_hwlist_has_sbs(psoc))) {
        __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"HW mode list has no SBS\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 3362
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_dbs_hw_modes(mut psoc: *mut wlan_objmgr_psoc, mut one_by_one_dbs: *mut bool, mut two_by_two_dbs: *mut bool) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut i: u32 = 0 as u32;
    let mut found_one_by_one: i8 = ((((22 as i32)).wrapping_neg()) as i8);
    let mut found_two_by_two: i8 = ((((22 as i32)).wrapping_neg()) as i8);
    let mut conf1_tx_ss: u32 = 0 as u32;
    let mut conf1_rx_ss: u32 = 0 as u32;
    let mut conf2_tx_ss: u32 = 0 as u32;
    let mut conf2_rx_ss: u32 = 0 as u32;
    (*(one_by_one_dbs)) = ((0 as i32)) != 0;
    (*(two_by_two_dbs)) = ((0 as i32)) != 0;
    if ((((policy_mgr_is_hw_dbs_capable(psoc)) as i32)) == ((0 as i32))) {
        __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"HW is not DBS capable\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_dbs_hw_modes\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    policy_mgr_get_tx_rx_ss_from_config((((1 as i32)) as u32), (((&raw mut (conf1_tx_ss))) as *mut u32), (((&raw mut (conf1_rx_ss))) as *mut u32));
    policy_mgr_get_tx_rx_ss_from_config((((2 as i32)) as u32), (((&raw mut (conf2_tx_ss))) as *mut u32), (((&raw mut (conf2_rx_ss))) as *mut u32));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(pm_ctx)).num_dbs_hw_modes))) { break '__kf_loop_1; }
            let mut t_conf0_tx_ss: u32 = 0 as u32;
            let mut t_conf0_rx_ss: u32 = 0 as u32;
            let mut t_conf1_tx_ss: u32 = 0 as u32;
            let mut t_conf1_rx_ss: u32 = 0 as u32;
            let mut dbs_mode: u32 = 0 as u32;
            t_conf0_tx_ss = (((((((*(((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((i) as isize))) & (((((-268435456i128) as i32)) as u64)))) >> (((28 as i32)) as u32))) as u32);
            t_conf0_rx_ss = (((((((*(((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((i) as isize))) & ((((251658240 as i32)) as u64)))) >> (((24 as i32)) as u32))) as u32);
            t_conf1_tx_ss = (((((((*(((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((i) as isize))) & ((((15728640 as i32)) as u64)))) >> (((20 as i32)) as u32))) as u32);
            t_conf1_rx_ss = (((((((*(((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((i) as isize))) & ((((983040 as i32)) as u64)))) >> (((16 as i32)) as u32))) as u32);
            dbs_mode = (((((((*(((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((i) as isize))) & ((((128 as i32)) as u64)))) >> (((7 as i32)) as u32))) as u32);
            if ((((((((((t_conf0_tx_ss) == (conf1_tx_ss))) && (((t_conf0_rx_ss) == (conf1_rx_ss))))) || (((((t_conf1_tx_ss) == (conf1_tx_ss))) && (((t_conf1_rx_ss) == (conf1_rx_ss))))))) && (((dbs_mode) == ((((1 as i32)) as u32)))))) && (((((found_one_by_one) as i32)) < ((0 as i32))))) {
                found_one_by_one = ((i) as i8);
                __qdf_trace_noop((((79 as i32)) as u32), ((b"1x1 hw_mode index %d found\0".as_ptr()) as *const u8), i);
                continue '__kf_loop_1;
            }
            if ((((((((((t_conf0_tx_ss) == (conf2_tx_ss))) && (((t_conf0_rx_ss) == (conf2_rx_ss))))) || (((((t_conf1_tx_ss) == (conf2_tx_ss))) && (((t_conf1_rx_ss) == (conf2_rx_ss))))))) && (((dbs_mode) == ((((1 as i32)) as u32)))))) && (((((found_two_by_two) as i32)) < ((0 as i32))))) {
                found_two_by_two = ((i) as i8);
                __qdf_trace_noop((((79 as i32)) as u32), ((b"2x2 hw_mode index %d found\0".as_ptr()) as *const u8), i);
                continue '__kf_loop_1;
            }
        }
    }
    if ((((found_one_by_one) as i32)) >= ((0 as i32))) {
        (*(one_by_one_dbs)) = ((1 as i32)) != 0;
    }
    if ((((found_two_by_two) as i32)) >= ((0 as i32))) {
        (*(two_by_two_dbs)) = ((1 as i32)) != 0;
    }
    return (0 as u32);
}

// source line 3447
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_current_hw_mode(mut psoc: *mut wlan_objmgr_psoc, mut hw_mode: *mut policy_mgr_hw_mode_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut old_hw_index: u32 = (0 as u32);
    let mut new_hw_index: u32 = (0 as u32);
    status = policy_mgr_get_old_and_new_hw_index(psoc, (((&raw mut (old_hw_index))) as *mut u32), (((&raw mut (new_hw_index))) as *mut u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get HW mode index\0".as_ptr()) as *const u8), ((b"policy_mgr_get_current_hw_mode\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((new_hw_index) == ((((65535 as i32)) as u32))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HW mode is not yet initialized\0".as_ptr()) as *const u8), ((b"policy_mgr_get_current_hw_mode\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = policy_mgr_get_hw_mode_from_idx(psoc, new_hw_index, hw_mode);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get HW mode index\0".as_ptr()) as *const u8), ((b"policy_mgr_get_current_hw_mode\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 3473
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_dbs_enable(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    if policy_mgr_is_dual_mac_disabled_in_ini(psoc) {
        __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"DBS is disabled from ini\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_is_dbs_enable\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (((((((*(pm_ctx)).dual_mac_cfg).cur_fw_mode_config) & ((2147483648 as u32)))) >> (((31 as i32)) as u32))) != 0 {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 3495
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_hw_dbs_2x2_capable(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut nss_dbs: dbs_nss = { let mut __init: dbs_nss = core::mem::zeroed();
__init.mac0_ss = (0 as u32);
__init };
    let mut nss: u32 = policy_mgr_get_hw_dbs_nss(psoc, (((&raw mut (nss_dbs))) as *mut dbs_nss));
    if ((((nss) >= ((((2 as i32)) as u32)))) && ((((nss_dbs).mac0_ss) == ((nss_dbs).mac1_ss)))) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 3507
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_hw_dbs_required_for_band(mut psoc: *mut wlan_objmgr_psoc, mut band: u32) -> bool {
    let mut nss_dbs: dbs_nss = { let mut __init: dbs_nss = core::mem::zeroed();
__init.mac0_ss = (0 as u32);
__init };
    let mut nss: u32 = policy_mgr_get_hw_dbs_nss(psoc, (((&raw mut (nss_dbs))) as *mut dbs_nss));
    if ((((((nss) >= ((((1 as i32)) as u32)))) && ((((nss_dbs).mac0_ss) >= ((nss_dbs).mac1_ss))))) && ((!(((((nss_dbs).single_mac0_band_cap) & (band))) != 0)))) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 3521
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_dp_hw_dbs_capable(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return policy_mgr_find_if_hwlist_has_dbs(psoc);
}

// source line 3536
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_2x2_1x1_dbs_capable(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut nss_dbs: dbs_nss = core::mem::zeroed::<dbs_nss>();
    let mut nss: u32 = policy_mgr_get_hw_dbs_nss(psoc, (((&raw mut (nss_dbs))) as *mut dbs_nss));
    if ((((nss) >= ((((2 as i32)) as u32)))) && ((((nss_dbs).mac0_ss) > ((nss_dbs).mac1_ss)))) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 3562
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_2x2_5G_1x1_2G_dbs_capable(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return (((((policy_mgr_is_2x2_1x1_dbs_capable(psoc)) as i32)) != 0) && (((((policy_mgr_get_hw_mode_idx_from_dbs_hw_list(psoc, (((2 as i32)) as u32), (((5 as i32)) as u32), (((1 as i32)) as u32), (((4 as i32)) as u32), (((2 as i32)) as u32), (((1 as i32)) as u32), (0 as u32), (0 as u32))) as i32)) >= ((0 as i32)))));
}

// source line 3585
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_2x2_2G_1x1_5G_dbs_capable(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return (((((policy_mgr_is_2x2_1x1_dbs_capable(psoc)) as i32)) != 0) && (((((policy_mgr_get_hw_mode_idx_from_dbs_hw_list(psoc, (((2 as i32)) as u32), (((4 as i32)) as u32), (((1 as i32)) as u32), (((4 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32), (0 as u32), (0 as u32))) as i32)) >= ((0 as i32)))));
}

// source line 3599
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_connection_count(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut conn_index: u32 = 0 as u32;
    let mut count: u32 = (0 as u32);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_connection_count\0".as_ptr()) as *const u8));
        return count;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        conn_index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }; }
            if !(((conn_index) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use {
                { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return count;
}

// source line 3622
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_connection_count_with_mlo(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut conn_index: u32 = 0 as u32;
    let mut count: u32 = (0 as u32);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut mode: u32 = 0 as u32;
    let mut is_mlo: bool = ((0 as i32)) != 0;
    let mut count_mlo: bool = ((0 as i32)) != 0;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_connection_count_with_mlo\0".as_ptr()) as *const u8));
        return count;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        conn_index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }; }
            if !(((conn_index) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use {
                is_mlo = policy_mgr_is_ml_vdev_id(psoc, ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).vdev_id) as u8));
                mode = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode;
                if (((((is_mlo) as i32)) != 0) && (((mode) == ((0 as u32))))) {
                    if (!(count_mlo)) {
                        count_mlo = ((1 as i32)) != 0;
                        { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
                    }
                } else {
                    { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
                }
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return count;
}

// source line 3658
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_mode_specific_connection_count_with_mlo(mut psoc: *mut wlan_objmgr_psoc, mut input_mode: u32) -> u32 {
    let mut conn_index: u32 = 0 as u32;
    let mut count: u32 = (0 as u32);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut mode: u32 = 0 as u32;
    let mut is_mlo: bool = ((0 as i32)) != 0;
    let mut count_mlo: bool = ((0 as i32)) != 0;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_mode_specific_connection_count_with_mlo\0".as_ptr()) as *const u8));
        return count;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        conn_index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }; }
            if !(((conn_index) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if (!(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use)) {
                continue '__kf_loop_1;
            }
            mode = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode;
            if ((input_mode) != (mode)) {
                continue '__kf_loop_1;
            }
            is_mlo = policy_mgr_is_ml_vdev_id(psoc, ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).vdev_id) as u8));
            if is_mlo {
                if (!(count_mlo)) {
                    count_mlo = ((1 as i32)) != 0;
                    { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
                }
            } else {
                { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return count;
}

// source line 3701
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_mode_specific_vdev_id(mut psoc: *mut wlan_objmgr_psoc, mut mode: u32) -> u32 {
    let mut conn_index: u32 = (0 as u32);
    let mut vdev_id: u32 = (((255 as i32)) as u32);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_mode_specific_vdev_id\0".as_ptr()) as *const u8));
        return vdev_id;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        conn_index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }; }
            if !(((conn_index) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode) == (mode))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0)) {
                vdev_id = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).vdev_id;
                break '__kf_loop_1;
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return vdev_id;
}

// source line 3731
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_mode_get_macid_by_vdev_id(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u32) -> u32 {
    let mut conn_index: u32 = (0 as u32);
    let mut mac_id: u32 = (((255 as i32)) as u32);
    let mut mode: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_mode_get_macid_by_vdev_id\0".as_ptr()) as *const u8));
        return vdev_id;
    }
    mode = policy_mgr_con_mode_by_vdev_id(psoc, ((vdev_id) as u8));
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        conn_index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }; }
            if !(((conn_index) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if ((((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode) == (mode))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0))) && (((vdev_id) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).vdev_id)))) {
                mac_id = ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mac) as u32);
                break '__kf_loop_1;
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return mac_id;
}

// source line 3761
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_mode_specific_connection_count(mut psoc: *mut wlan_objmgr_psoc, mut mode: u32, mut list: *mut u32) -> u32 {
    let mut conn_index: u32 = (0 as u32);
    let mut count: u32 = (0 as u32);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_mode_specific_connection_count\0".as_ptr()) as *const u8));
        return count;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        conn_index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }; }
            if !(((conn_index) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode) == (mode))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0)) {
                if !(list).is_null() {
                    (*(list).wrapping_offset((count) as isize)) = conn_index;
                }
                { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return count;
}

// source line 3789
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_sap_mode_count(mut psoc: *mut wlan_objmgr_psoc, mut list: *mut u32) -> u32 {
    let mut count: u32 = policy_mgr_mode_specific_connection_count(psoc, (((1 as i32)) as u32), list);
    { let __old = count; let __nv = __old.wrapping_add(policy_mgr_mode_specific_connection_count(psoc, (((6 as i32)) as u32), (if !(list).is_null() { ((((list).wrapping_offset((count) as isize))) as *mut u32) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32) }))); count = __nv; __nv };
    return count;
}

// source line 3804
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_beaconing_mode_count(mut psoc: *mut wlan_objmgr_psoc, mut list: *mut u32) -> u32 {
    let mut count: u32 = policy_mgr_get_sap_mode_count(psoc, list);
    { let __old = count; let __nv = __old.wrapping_add(policy_mgr_mode_specific_connection_count(psoc, (((3 as i32)) as u32), (if !(list).is_null() { ((((list).wrapping_offset((count) as isize))) as *mut u32) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32) }))); count = __nv; __nv };
    return count;
}

// source line 3818
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_check_conn_with_mode_and_vdev_id(mut psoc: *mut wlan_objmgr_psoc, mut mode: u32, mut vdev_id: u32) -> u32 {
    let mut qdf_status: u32 = (((16 as i32)) as u32);
    let mut conn_index: u32 = (0 as u32);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_check_conn_with_mode_and_vdev_id\0".as_ptr()) as *const u8));
        return qdf_status;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    '__kf_loop_1: while (((((((4 as i32)) as u32)) > (conn_index))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0)) {
        if ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode) == (mode))) && (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).vdev_id) == (vdev_id)))) {
            qdf_status = (0 as u32);
            break '__kf_loop_1;
        }
        { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old };
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return qdf_status;
}

// source line 3845
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_soc_set_dual_mac_cfg_cb(mut status: u32, mut scan_config: u32, mut fw_mode_config: u32) {
    __qdf_trace_noop((((79 as i32)) as u32), ((b"Status:%d for scan_config:%x fw_mode_config:%x\0".as_ptr()) as *const u8), status, scan_config, fw_mode_config);
}

// source line 3853
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_set_dual_mac_scan_config(mut psoc: *mut wlan_objmgr_psoc, mut dbs_val: u8, mut dbs_plus_agile_scan_val: u8, mut single_mac_scan_with_dbs_val: u8) {
    let mut cfg: policy_mgr_dual_mac_config = { let mut __init: policy_mgr_dual_mac_config = core::mem::zeroed();
__init.scan_config = (0 as u32);
__init };
    let mut status: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_set_dual_mac_scan_config\0".as_ptr()) as *const u8));
        return;
    }
    if ((((dbs_val) as i32)) != ((0 as i32))) {
        dbs_val = (((1 as i32)) as u8);
    }
    if ((((dbs_plus_agile_scan_val) as i32)) != ((0 as i32))) {
        dbs_plus_agile_scan_val = (((1 as i32)) as u8);
    }
    if ((((single_mac_scan_with_dbs_val) as i32)) != ((0 as i32))) {
        single_mac_scan_with_dbs_val = (((1 as i32)) as u8);
    }
    status = policy_mgr_get_updated_scan_config(psoc, (((&raw mut (cfg).scan_config)) as *mut u32), (dbs_val) != 0, (dbs_plus_agile_scan_val) != 0, (single_mac_scan_with_dbs_val) != 0);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: policy_mgr_get_updated_scan_config failed %d\0".as_ptr()) as *const u8), ((b"policy_mgr_set_dual_mac_scan_config\0".as_ptr()) as *const u8), status);
        return;
    }
    status = policy_mgr_get_updated_fw_mode_config(psoc, (((&raw mut (cfg).fw_mode_config)) as *mut u32), policy_mgr_get_dbs_config(psoc), policy_mgr_get_agile_dfs_config(psoc));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: policy_mgr_get_updated_fw_mode_config failed %d\0".as_ptr()) as *const u8), ((b"policy_mgr_set_dual_mac_scan_config\0".as_ptr()) as *const u8), status);
        return;
    }
    (cfg).set_dual_mac_cb = Some(policy_mgr_soc_set_dual_mac_cfg_cb);
    __qdf_trace_noop((((79 as i32)) as u32), ((b"scan_config:%x fw_mode_config:%x\0".as_ptr()) as *const u8), (cfg).scan_config, (cfg).fw_mode_config);
    status = ((((*(pm_ctx)).sme_cbacks).sme_soc_set_dual_mac_config).unwrap_unchecked())(cfg);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sme_soc_set_dual_mac_config failed %d\0".as_ptr()) as *const u8), ((b"policy_mgr_set_dual_mac_scan_config\0".as_ptr()) as *const u8), status);
    }
}

// source line 3906
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_set_dual_mac_fw_mode_config(mut psoc: *mut wlan_objmgr_psoc, mut dbs: u8, mut dfs: u8) {
    let mut cfg: policy_mgr_dual_mac_config = core::mem::zeroed::<policy_mgr_dual_mac_config>();
    let mut status: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_set_dual_mac_fw_mode_config\0".as_ptr()) as *const u8));
        return;
    }
    if ((((dbs) as i32)) != ((0 as i32))) {
        dbs = (((1 as i32)) as u8);
    }
    if ((((dfs) as i32)) != ((0 as i32))) {
        dfs = (((1 as i32)) as u8);
    }
    status = policy_mgr_get_updated_scan_config(psoc, (((&raw mut (cfg).scan_config)) as *mut u32), policy_mgr_get_dbs_scan_config(psoc), policy_mgr_get_dbs_plus_agile_scan_config(psoc), policy_mgr_get_single_mac_scan_with_dfs_config(psoc));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: policy_mgr_get_updated_scan_config failed %d\0".as_ptr()) as *const u8), ((b"policy_mgr_set_dual_mac_fw_mode_config\0".as_ptr()) as *const u8), status);
        return;
    }
    status = policy_mgr_get_updated_fw_mode_config(psoc, (((&raw mut (cfg).fw_mode_config)) as *mut u32), (dbs) != 0, (dfs) != 0);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: policy_mgr_get_updated_fw_mode_config failed %d\0".as_ptr()) as *const u8), ((b"policy_mgr_set_dual_mac_fw_mode_config\0".as_ptr()) as *const u8), status);
        return;
    }
    (cfg).set_dual_mac_cb = Some(policy_mgr_soc_set_dual_mac_cfg_cb);
    __qdf_trace_noop((((79 as i32)) as u32), ((b"scan_config:%x fw_mode_config:%x\0".as_ptr()) as *const u8), (cfg).scan_config, (cfg).fw_mode_config);
    status = ((((*(pm_ctx)).sme_cbacks).sme_soc_set_dual_mac_config).unwrap_unchecked())(cfg);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sme_soc_set_dual_mac_config failed %d\0".as_ptr()) as *const u8), ((b"policy_mgr_set_dual_mac_fw_mode_config\0".as_ptr()) as *const u8), status);
    }
}

// source line 3953
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_scc_with_this_vdev_id(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut i: u32 = 0 as u32;
    let mut ch_freq: u32 = 0 as u32;
    let mut status: u32 = (((16 as i32)) as u32);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_is_scc_with_this_vdev_id\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    status = policy_mgr_get_chan_by_session_id(psoc, vdev_id, (((&raw mut (ch_freq))) as *mut u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get channel for vdev:%d\0".as_ptr()) as *const u8), ((b"policy_mgr_is_scc_with_this_vdev_id\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return ((0 as i32)) != 0;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if ((((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).vdev_id) != (((vdev_id) as u32)))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).in_use) as i32)) != 0))) && (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).freq) == (ch_freq)))) {
                qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
                return ((1 as i32)) != 0;
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return ((0 as i32)) != 0;
}

// source line 4006
unsafe extern "C" fn policy_mgr_get_sta_p2p_conn_info(mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut info: *mut policy_mgr_conc_connection_info) -> u32 {
    let mut num_connections: u32 = (0 as u32);
    let mut i: u32 = 0 as u32;
    let mut sap_present: bool = (!((!((policy_mgr_mode_specific_connection_count((*(pm_ctx)).psoc, (((1 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) != 0))));
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if (!(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).in_use)) {
                continue '__kf_loop_1;
            }
            if (((!(sap_present))) && (((((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).mode) == ((((5 as i32)) as u32)))) || (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).mode) == ((((4 as i32)) as u32)))))) && ((((wlan_nan_is_sta_p2p_ndp_supported((*(pm_ctx)).psoc)) as i32)) != 0)))) {
                continue '__kf_loop_1;
            }
            (*(info).wrapping_offset(({ let __old = num_connections; let __nv = (__old).wrapping_add(1); num_connections = __nv; __old }) as isize)) = (*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize));
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return num_connections;
}

// source line 4033
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_mcc_with_this_vdev_id(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut mcc_vdev_id: *mut u8) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut i: u32 = 0 as u32;
    let mut ch_freq: u32 = 0 as u32;
    let mut num_connections: u32 = (0 as u32);
    let mut status: u32 = (((16 as i32)) as u32);
    let mut info: [policy_mgr_conc_connection_info; 4] = { let mut __init: [policy_mgr_conc_connection_info; 4] = core::mem::zeroed();
__init };
    if !(mcc_vdev_id).is_null() {
        (*(mcc_vdev_id)) = (((255 as i32)) as u8);
    }
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_is_mcc_with_this_vdev_id\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    status = policy_mgr_get_chan_by_session_id(psoc, vdev_id, (((&raw mut (ch_freq))) as *mut u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get channel for vdev:%d\0".as_ptr()) as *const u8), ((b"policy_mgr_is_mcc_with_this_vdev_id\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return ((0 as i32)) != 0;
    }
    num_connections = policy_mgr_get_sta_p2p_conn_info(pm_ctx, (((&raw mut (info))) as *mut policy_mgr_conc_connection_info));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_connections))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (info))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).vdev_id) == (((vdev_id) as u32))) {
                continue '__kf_loop_1;
            }
            if ((((((*((((&raw mut (info))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).freq) != (ch_freq))) && ((((policy_mgr_are_2_freq_on_same_mac(psoc, ((*((((&raw mut (info))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).freq, ch_freq)) as i32)) != 0)) {
                if !(mcc_vdev_id).is_null() {
                    (*(mcc_vdev_id)) = ((((*((((&raw mut (info))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).vdev_id) as u8);
                }
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 4079
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_mcc_on_any_sta_vdev(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut connection_count: u8 = 0 as u8;
    let mut i: u8 = 0 as u8;
    let mut vdev_id_list: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    connection_count = ((policy_mgr_get_mode_specific_conn_info(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (((&raw mut (vdev_id_list))) as *mut u8), (0 as u32))) as u8);
    if (!((connection_count) != 0)) {
        return ((0 as i32)) != 0;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((connection_count) as i32)))) { break '__kf_loop_1; }
            if policy_mgr_is_mcc_with_this_vdev_id(psoc, (*((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset((i) as isize)), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 4098
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_current_concurrency_is_scc(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut num_connections: u32 = (0 as u32);
    let mut is_scc: bool = ((0 as i32)) != 0;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut info: [policy_mgr_conc_connection_info; 4] = { let mut __init: [policy_mgr_conc_connection_info; 4] = core::mem::zeroed();
__init };
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_current_concurrency_is_scc\0".as_ptr()) as *const u8));
        return is_scc;
    }
    num_connections = policy_mgr_get_sta_p2p_conn_info(pm_ctx, (((&raw mut (info))) as *mut policy_mgr_conc_connection_info));
    match ((num_connections) as i128) {
        1 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if ((((((*((((&raw mut (info))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq) == (((*((((&raw mut (info))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq))) && ((((policy_mgr_are_2_freq_on_same_mac(psoc, ((*((((&raw mut (info))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq, ((*((((&raw mut (info))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq)) as i32)) != 0)) {
                is_scc = ((1 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            if (((((((policy_mgr_is_current_hwmode_dbs(psoc)) as i32)) != 0) || ((((policy_mgr_is_current_hwmode_sbs(psoc)) as i32)) != 0))) && (((((((((*((((&raw mut (info))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq) == (((*((((&raw mut (info))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq))) || (((((*((((&raw mut (info))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq) == (((*((((&raw mut (info))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((2 as i32)) as isize))).freq))))) || (((((*((((&raw mut (info))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq) == (((*((((&raw mut (info))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((2 as i32)) as isize))).freq)))))) {
                is_scc = ((1 as i32)) != 0;
            } else {
                if ((((((*((((&raw mut (info))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq) == (((*((((&raw mut (info))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq))) && (((((*((((&raw mut (info))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq) == (((*((((&raw mut (info))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((2 as i32)) as isize))).freq)))) {
                    is_scc = ((1 as i32)) != 0;
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"unexpected num_connections value %d\0".as_ptr()) as *const u8), num_connections);
            break '__kf_sw_1;
        },
    }
    return is_scc;
}

// source line 4150
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_current_concurrency_is_mcc(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut num_connections: u32 = (0 as u32);
    let mut is_mcc: bool = ((0 as i32)) != 0;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_current_concurrency_is_mcc\0".as_ptr()) as *const u8));
        return is_mcc;
    }
    num_connections = policy_mgr_get_connection_count(psoc);
    if (!((num_connections) != 0)) {
        return is_mcc;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    match ((num_connections) as i128) {
        1 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq) != (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq))) && ((((policy_mgr_are_2_freq_on_same_mac(psoc, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq)) as i32)) != 0)) {
                is_mcc = ((1 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            if ((((((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq) != (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq))) && ((((policy_mgr_are_2_freq_on_same_mac(psoc, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq)) as i32)) != 0))) || (((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq) != (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((2 as i32)) as isize))).freq))) && ((((policy_mgr_are_2_freq_on_same_mac(psoc, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((2 as i32)) as isize))).freq)) as i32)) != 0))))) || (((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq) != (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((2 as i32)) as isize))).freq))) && ((((policy_mgr_are_2_freq_on_same_mac(psoc, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((2 as i32)) as isize))).freq)) as i32)) != 0)))) {
                is_mcc = ((1 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"unexpected num_connections value %d\0".as_ptr()) as *const u8), num_connections);
            break '__kf_sw_1;
        },
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return is_mcc;
}

// source line 4210
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_sap_p2pgo_on_dfs(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut index: i32 = 0 as i32;
    let mut count: i32 = 0 as i32;
    let mut list: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    if !(psoc).is_null() {
        pm_ctx = policy_mgr_get_context(psoc);
    }
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_is_sap_p2pgo_on_dfs\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    index = (0 as i32);
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    count = ((policy_mgr_mode_specific_connection_count(psoc, (((1 as i32)) as u32), (((&raw mut (list))) as *mut u32))) as i32);
    '__kf_loop_1: while ((index) < (count)) {
        if (((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list))) as *mut u32)).wrapping_offset((index) as isize))) as isize))).ch_flagext) as i32)) & ((6 as i32)))) != 0 {
            qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
            return ((1 as i32)) != 0;
        }
        { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
    }
    count = ((policy_mgr_mode_specific_connection_count(psoc, (((3 as i32)) as u32), (((&raw mut (list))) as *mut u32))) as i32);
    index = (0 as i32);
    '__kf_loop_2: while ((index) < (count)) {
        if (((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list))) as *mut u32)).wrapping_offset((index) as isize))) as isize))).ch_flagext) as i32)) & ((6 as i32)))) != 0 {
            qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
            return ((1 as i32)) != 0;
        }
        { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return ((0 as i32)) != 0;
}

// source line 4262
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_set_concurrency_mode(mut psoc: *mut wlan_objmgr_psoc, mut mode: u32) {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid context\0".as_ptr()) as *const u8), ((b"policy_mgr_set_concurrency_mode\0".as_ptr()) as *const u8));
        return;
    }
    match ((mode) as i128) {
        0 | 2 | 3 | 1 | 6 | 17 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(pm_ctx)).concurrency_mode)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((mode) as u32))) as u32))); *__lp = __nv; __nv };
            { let __lp = ((((((&raw mut (*(pm_ctx)).no_of_open_sessions)) as *mut u8)).wrapping_offset((mode) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"concurrency_mode = 0x%x Number of open sessions for mode %d = %d\0".as_ptr()) as *const u8), (*(pm_ctx)).concurrency_mode, mode, (((*((((&raw mut (*(pm_ctx)).no_of_open_sessions)) as *mut u8)).wrapping_offset((mode) as isize))) as i32));
}

// source line 4301
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_clear_concurrency_mode(mut psoc: *mut wlan_objmgr_psoc, mut mode: u32) {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid context\0".as_ptr()) as *const u8), ((b"policy_mgr_clear_concurrency_mode\0".as_ptr()) as *const u8));
        return;
    }
    match ((mode) as i128) {
        0 | 2 | 3 | 1 | 6 | 17 => '__kf_sw_1: {
            { let __lp = ((((((&raw mut (*(pm_ctx)).no_of_open_sessions)) as *mut u8)).wrapping_offset((mode) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            if (!(((*((((&raw mut (*(pm_ctx)).no_of_open_sessions)) as *mut u8)).wrapping_offset((mode) as isize))) != 0)) {
                { let __lp = ((&raw mut (*(pm_ctx)).concurrency_mode)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((mode) as u32))))) as u32))); *__lp = __nv; __nv };
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"concurrency_mode = 0x%x Number of open sessions for mode %d = %d\0".as_ptr()) as *const u8), (*(pm_ctx)).concurrency_mode, mode, (((*((((&raw mut (*(pm_ctx)).no_of_open_sessions)) as *mut u8)).wrapping_offset((mode) as isize))) as i32));
}

// source line 4342
unsafe extern "C" fn policy_mgr_validate_conn_info(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut conn_num: u32 = (0 as u32);
    let mut panic: bool = ((0 as i32)) != 0;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_validate_conn_info\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).in_use {
                {
                    j = ((i).wrapping_add((((1 as i32)) as u32)));
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < ((((4 as i32)) as u32)))) { break '__kf_loop_2; }
                        if (((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((j) as isize))).in_use) as i32)) != 0) && (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).vdev_id) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((j) as isize))).vdev_id)))) {
                            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dup entry %d\0".as_ptr()) as *const u8), ((b"policy_mgr_validate_conn_info\0".as_ptr()) as *const u8), ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).vdev_id);
                            panic = ((1 as i32)) != 0;
                        }
                    }
                }
                { let __old = conn_num; let __nv = (__old).wrapping_add(1); conn_num = __nv; __old };
            }
        }
    }
    if panic {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dup entry\0".as_ptr()) as *const u8), ((b"policy_mgr_validate_conn_info\0".as_ptr()) as *const u8));
    }
    {
        { { let __v: u32 = (0 as u32); i = __v; __v }; { let __v: u32 = (0 as u32); j = __v; __v } };
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((18 as i32)) as u32)))) { break '__kf_loop_3; }
            { let __old = j; let __nv = __old.wrapping_add((((*((((&raw mut (*(pm_ctx)).no_of_active_sessions)) as *mut u8)).wrapping_offset((i) as isize))) as u32)); j = __nv; __nv };
        }
    }
    if ((j) != (conn_num)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: active session/conn count mismatch %d %d\0".as_ptr()) as *const u8), ((b"policy_mgr_validate_conn_info\0".as_ptr()) as *const u8), j, conn_num);
        panic = ((1 as i32)) != 0;
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return panic;
}

// source line 4387
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_ml_vdev_id(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> bool {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut is_mlo: bool = ((0 as i32)) != 0;
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((24 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return is_mlo;
    }
    if wlan_vdev_mlme_is_mlo_vdev(vdev) {
        is_mlo = ((1 as i32)) != 0;
    }
    wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
    return is_mlo;
}

// source line 4419
unsafe extern "C" fn policy_mgr_get_ml_sta_info(mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut num_ml_sta: *mut u8, mut num_disabled_ml_sta: *mut u8, mut ml_vdev_lst: *mut u8, mut ml_freq_lst: *mut u32, mut num_non_ml: *mut u8, mut non_ml_vdev_lst: *mut u8, mut non_ml_freq_lst: *mut u32) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_id: u8 = 0 as u8;
    let mut conn_index: u8 = 0 as u8;
    let mut freq: u32 = 0 as u32;
    (*(num_ml_sta)) = (0 as u8);
    (*(num_disabled_ml_sta)) = (0 as u8);
    if !(num_non_ml).is_null() {
        (*(num_non_ml)) = (0 as u8);
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        conn_index = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }; }
            if !(((((conn_index) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
            if (!(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use)) {
                continue '__kf_loop_1;
            }
            if ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode) != ((0 as u32))) {
                continue '__kf_loop_1;
            }
            vdev_id = ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).vdev_id) as u8);
            freq = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).freq;
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*(pm_ctx)).psoc, vdev_id, (((24 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev for id %d\0".as_ptr()) as *const u8), ((b"policy_mgr_get_ml_sta_info\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                continue '__kf_loop_1;
            }
            if wlan_vdev_mlme_is_mlo_vdev(vdev) {
                (*(ml_vdev_lst).wrapping_offset(((*(num_ml_sta))) as isize)) = vdev_id;
                (*(ml_freq_lst).wrapping_offset(({ let __lp = (num_ml_sta) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = freq;
            } else {
                if !(num_non_ml).is_null() {
                    if !(non_ml_vdev_lst).is_null() {
                        (*(non_ml_vdev_lst).wrapping_offset(((*(num_non_ml))) as isize)) = vdev_id;
                    }
                    if !(non_ml_freq_lst).is_null() {
                        (*(non_ml_freq_lst).wrapping_offset(((*(num_non_ml))) as isize)) = freq;
                    }
                    { let __lp = (num_non_ml) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                }
            }
            wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
        }
    }
    {
        conn_index = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }; }
            if !(((((conn_index) as i32)) < ((2 as i32)))) { break '__kf_loop_2; }
            if (!(((*((((&raw mut (pm_disabled_ml_links))) as *mut policy_mgr_disabled_ml_link_info)).wrapping_offset((conn_index) as isize))).in_use)) {
                continue '__kf_loop_2;
            }
            if ((((*((((&raw mut (pm_disabled_ml_links))) as *mut policy_mgr_disabled_ml_link_info)).wrapping_offset((conn_index) as isize))).mode) != ((0 as u32))) {
                continue '__kf_loop_2;
            }
            (*(ml_vdev_lst).wrapping_offset(((*(num_ml_sta))) as isize)) = ((*((((&raw mut (pm_disabled_ml_links))) as *mut policy_mgr_disabled_ml_link_info)).wrapping_offset((conn_index) as isize))).vdev_id;
            (*(ml_freq_lst).wrapping_offset(({ let __lp = (num_ml_sta) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = ((*((((&raw mut (pm_disabled_ml_links))) as *mut policy_mgr_disabled_ml_link_info)).wrapping_offset((conn_index) as isize))).freq;
            { let __lp = (num_disabled_ml_sta) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
}

// source line 4485
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_ml_sta_info_psoc(mut psoc: *mut wlan_objmgr_psoc, mut num_ml_sta: *mut u8, mut num_disabled_ml_sta: *mut u8, mut ml_vdev_lst: *mut u8, mut ml_freq_lst: *mut u32, mut num_non_ml: *mut u8, mut non_ml_vdev_lst: *mut u8, mut non_ml_freq_lst: *mut u32) {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pm_ctx\0".as_ptr()) as *const u8), ((b"policy_mgr_get_ml_sta_info_psoc\0".as_ptr()) as *const u8));
        return;
    }
    policy_mgr_get_ml_sta_info(pm_ctx, num_ml_sta, num_disabled_ml_sta, ml_vdev_lst, ml_freq_lst, num_non_ml, non_ml_vdev_lst, non_ml_freq_lst);
    return;
}

// source line 4513
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_disabled_ml_links_count(mut psoc: *mut wlan_objmgr_psoc, mut op_ch_freq_list: *mut u32, mut vdev_id_list: *mut u8, mut list_max_size: u32) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut count: u32 = (0 as u32);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pm_ctx\0".as_ptr()) as *const u8), ((b"policy_mgr_get_disabled_ml_links_count\0".as_ptr()) as *const u8));
        return count;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((2 as i32)) as u32)))) { break '__kf_loop_1; }
            if (!(((*((((&raw mut (pm_disabled_ml_links))) as *mut policy_mgr_disabled_ml_link_info)).wrapping_offset((i) as isize))).in_use)) {
                continue '__kf_loop_1;
            }
            if ((!(op_ch_freq_list).is_null()) && (!(vdev_id_list).is_null())) {
                if ((count) < (list_max_size)) {
                    (*(op_ch_freq_list).wrapping_offset((count) as isize)) = ((*((((&raw mut (pm_disabled_ml_links))) as *mut policy_mgr_disabled_ml_link_info)).wrapping_offset((i) as isize))).freq;
                    (*(vdev_id_list).wrapping_offset((count) as isize)) = ((*((((&raw mut (pm_disabled_ml_links))) as *mut policy_mgr_disabled_ml_link_info)).wrapping_offset((i) as isize))).vdev_id;
                    { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
                }
            } else {
                if ((!(op_ch_freq_list).is_null()) || (!(vdev_id_list).is_null())) {
                    __qdf_trace_noop((((79 as i32)) as u32), ((b"freq list or vdev list null\0".as_ptr()) as *const u8));
                } else {
                    { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
                }
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return count;
}

// source line 4551
unsafe extern "C" fn policy_mgr_delete_from_disabled_links(mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut vdev_id: u8) -> u32 {
    let mut i: i32 = 0 as i32;
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            if (((((((*((((&raw mut (pm_disabled_ml_links))) as *mut policy_mgr_disabled_ml_link_info)).wrapping_offset((i) as isize))).in_use) as i32)) != 0) && (((((((*((((&raw mut (pm_disabled_ml_links))) as *mut policy_mgr_disabled_ml_link_info)).wrapping_offset((i) as isize))).vdev_id) as i32)) == (((vdev_id) as i32))))) {
                ((*((((&raw mut (pm_disabled_ml_links))) as *mut policy_mgr_disabled_ml_link_info)).wrapping_offset((i) as isize))).in_use = ((0 as i32)) != 0;
                __qdf_trace_noop((((79 as i32)) as u32), ((b"Disabled link removed for vdev %d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                break '__kf_loop_1;
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    if ((i) >= ((2 as i32))) {
        return (((14 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 4574
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_move_vdev_from_disabled_to_connection_tbl(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut status: u32 = 0 as u32;
    let mut mode: u32 = 0 as u32;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pm_ctx\0".as_ptr()) as *const u8), ((b"policy_mgr_move_vdev_from_disabled_to_connection_tbl\0".as_ptr()) as *const u8));
        return;
    }
    mode = wlan_get_opmode_from_vdev_id((*(pm_ctx)).pdev, vdev_id);
    if ((mode) != ((0 as u32))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d opmode %d is not STA\0".as_ptr()) as *const u8), ((b"policy_mgr_move_vdev_from_disabled_to_connection_tbl\0".as_ptr()) as *const u8), ((vdev_id) as i32), mode);
        return;
    }
    if (!(policy_mgr_is_ml_vdev_id(psoc, vdev_id))) {
        if (!(wlan_cm_is_roam_sync_in_progress(psoc, vdev_id))) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d is not ML\0".as_ptr()) as *const u8), ((b"policy_mgr_move_vdev_from_disabled_to_connection_tbl\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            return;
        } else {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev %d is not ML in roam sync\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        }
    }
    status = policy_mgr_delete_from_disabled_links(pm_ctx, vdev_id);
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"Disabled link not found for vdev %d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    policy_mgr_incr_active_session(psoc, mode, vdev_id, ((0 as i32)) != 0);
}

// source line 4618
unsafe extern "C" fn policy_mgr_add_to_disabled_links(mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut freq: u32, mut mode: u32, mut vdev_id: u8) -> u32 {
    let mut i: i32 = 0 as i32;
    let mut pm_mode: u32 = policy_mgr_qdf_opmode_to_pm_con_mode((*(pm_ctx)).psoc, mode, vdev_id);
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            if (((((((*((((&raw mut (pm_disabled_ml_links))) as *mut policy_mgr_disabled_ml_link_info)).wrapping_offset((i) as isize))).in_use) as i32)) != 0) && (((((((*((((&raw mut (pm_disabled_ml_links))) as *mut policy_mgr_disabled_ml_link_info)).wrapping_offset((i) as isize))).vdev_id) as i32)) == (((vdev_id) as i32))))) {
                break '__kf_loop_1;
            }
        }
    }
    if ((i) < ((2 as i32))) {
        ((*((((&raw mut (pm_disabled_ml_links))) as *mut policy_mgr_disabled_ml_link_info)).wrapping_offset((i) as isize))).freq = freq;
        qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
        __qdf_trace_noop((((79 as i32)) as u32), ((b"Disabled link already present vdev %d, pm_mode %d, update freq %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), pm_mode, freq);
        return (((14 as i32)) as u32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_2; }
            if (!(((*((((&raw mut (pm_disabled_ml_links))) as *mut policy_mgr_disabled_ml_link_info)).wrapping_offset((i) as isize))).in_use)) {
                ((*((((&raw mut (pm_disabled_ml_links))) as *mut policy_mgr_disabled_ml_link_info)).wrapping_offset((i) as isize))).vdev_id = vdev_id;
                ((*((((&raw mut (pm_disabled_ml_links))) as *mut policy_mgr_disabled_ml_link_info)).wrapping_offset((i) as isize))).mode = pm_mode;
                ((*((((&raw mut (pm_disabled_ml_links))) as *mut policy_mgr_disabled_ml_link_info)).wrapping_offset((i) as isize))).in_use = ((1 as i32)) != 0;
                ((*((((&raw mut (pm_disabled_ml_links))) as *mut policy_mgr_disabled_ml_link_info)).wrapping_offset((i) as isize))).freq = freq;
                __qdf_trace_noop((((79 as i32)) as u32), ((b"Disabled link added vdev id: %d freq: %d pm_mode %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), freq, pm_mode);
                break '__kf_loop_2;
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    if ((i) >= ((2 as i32))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No empty entry found to disable link for vdev %d\0".as_ptr()) as *const u8), ((b"policy_mgr_add_to_disabled_links\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((1 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 4666
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_move_vdev_from_connection_to_disabled_tbl(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut freq: u32 = 0 as u32;
    let mut mode: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pm_ctx\0".as_ptr()) as *const u8), ((b"policy_mgr_move_vdev_from_connection_to_disabled_tbl\0".as_ptr()) as *const u8));
        return;
    }
    mode = wlan_get_opmode_from_vdev_id((*(pm_ctx)).pdev, vdev_id);
    if ((mode) != ((0 as u32))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d opmode %d is not STA\0".as_ptr()) as *const u8), ((b"policy_mgr_move_vdev_from_connection_to_disabled_tbl\0".as_ptr()) as *const u8), ((vdev_id) as i32), mode);
        return;
    }
    if (!(policy_mgr_is_ml_vdev_id(psoc, vdev_id))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d is not ML\0".as_ptr()) as *const u8), ((b"policy_mgr_move_vdev_from_connection_to_disabled_tbl\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    freq = wlan_get_operation_chan_freq_vdev_id((*(pm_ctx)).pdev, vdev_id);
    status = policy_mgr_check_conn_with_mode_and_vdev_id(psoc, (0 as u32), ((vdev_id) as u32));
    if (((0 as u32)) == (status)) {
        policy_mgr_decr_session_set_pcl(psoc, mode, vdev_id);
    } else {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"Connection tbl dont have vdev %d in STA mode, Add it in disabled tbl\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    }
    policy_mgr_add_to_disabled_links(pm_ctx, freq, mode, vdev_id);
    policy_mgr_dump_current_concurrency(psoc);
}

// source line 4709
unsafe extern "C" fn policy_mgr_vdev_disabled_by_link_force(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut peer_assoc: bool) -> bool {
    let mut dynamic_inactive: u16 = (0 as u16);
    let mut forced_inactive: u16 = (0 as u16);
    let mut link_id: u16 = 0 as u16;
    if (((((ml_is_nlink_service_supported(psoc)) as i32)) != 0) && ((!(peer_assoc)))) {
        ml_nlink_get_dynamic_inactive_links(psoc, vdev, (((&raw mut (dynamic_inactive))) as *mut u16), (((&raw mut (forced_inactive))) as *mut u16));
        link_id = ((wlan_vdev_get_link_id(vdev)) as u16);
        if (((((((forced_inactive) as i32)) | (((dynamic_inactive) as i32)))) & ((((1 as i32)) << ((((link_id) as i32)) as u32))))) != 0 {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev %d linkid %d is forced inactived 0x%0x dyn 0x%x\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), ((link_id) as i32), ((forced_inactive) as i32), ((dynamic_inactive) as i32));
            return ((1 as i32)) != 0;
        }
    }
    return ((0 as i32)) != 0;
}

// source line 4736
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_ml_link_vdev_need_to_be_disabled(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut peer_assoc: bool) -> bool {
    let mut conc_ext_flags: conc_ext_flag = core::mem::zeroed::<conc_ext_flag>();
    if ((wlan_vdev_mlme_get_opmode(vdev)) != ((0 as u32))) {
        return ((0 as i32)) != 0;
    }
    if (((!(wlan_vdev_mlme_is_mlo_vdev(vdev)))) || ((!(wlan_vdev_mlme_is_mlo_link_vdev(vdev))))) {
        return ((0 as i32)) != 0;
    }
    if policy_mgr_vdev_disabled_by_link_force(psoc, vdev, peer_assoc) {
        return ((1 as i32)) != 0;
    }
    (conc_ext_flags).value = policy_mgr_get_conc_ext_flags(vdev, ((0 as i32)) != 0);
    return (!(policy_mgr_is_concurrency_allowed(psoc, (0 as u32), wlan_get_operation_chan_freq(vdev), (((3 as i32)) as u32), (conc_ext_flags).value, (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_pcl_list))));
}

// source line 4767
unsafe extern "C" fn policy_mgr_enable_disable_link_from_vdev_bitmask(mut psoc: *mut wlan_objmgr_psoc, mut enable_vdev_mask: u64, mut disable_vdev_mask: u64, mut start_vdev_id: u8) {
    let mut i: u8 = 0 as u8;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !((((enable_vdev_mask) != 0) && (((((i) as i32)) < ((6 as i32)))))) { break '__kf_loop_1; }
            if __qdf_test_and_clear_bit(((i) as u32), (((&raw mut (enable_vdev_mask))) as *mut u64)) {
                policy_mgr_move_vdev_from_disabled_to_connection_tbl(psoc, ((((((i) as i32)).wrapping_add(((start_vdev_id) as i32)))) as u8));
            }
        }
    }
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !((((disable_vdev_mask) != 0) && (((((i) as i32)) < ((6 as i32)))))) { break '__kf_loop_2; }
            if __qdf_test_and_clear_bit(((i) as u32), (((&raw mut (disable_vdev_mask))) as *mut u64)) {
                policy_mgr_move_vdev_from_connection_to_disabled_tbl(psoc, ((((((i) as i32)).wrapping_add(((start_vdev_id) as i32)))) as u8));
            }
        }
    }
}

// source line 4792
unsafe extern "C" fn policy_mgr_set_link_in_progress(mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut set_link_in_progress: bool) {
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    if set_link_in_progress {
        qdf_atomic_inc((((&raw mut (*(pm_ctx)).link_in_progress)) as *mut atomic_t));
    } else {
        if ((qdf_atomic_read((((&raw mut (*(pm_ctx)).link_in_progress)) as *mut atomic_t))) > ((0 as i32))) {
            qdf_atomic_dec((((&raw mut (*(pm_ctx)).link_in_progress)) as *mut atomic_t));
        }
    }
    if (qdf_atomic_read((((&raw mut (*(pm_ctx)).link_in_progress)) as *mut atomic_t))) != 0 {
        qdf_event_reset((((&raw mut (*(pm_ctx)).set_link_update_done_evt)) as *mut qdf_evt));
    } else {
        qdf_event_set((((&raw mut (*(pm_ctx)).set_link_update_done_evt)) as *mut qdf_evt));
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"link_in_progress %d\0".as_ptr()) as *const u8), qdf_atomic_read((((&raw mut (*(pm_ctx)).link_in_progress)) as *mut atomic_t)));
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
}

// source line 4815
unsafe extern "C" fn policy_mgr_get_link_in_progress(mut pm_ctx: *mut policy_mgr_psoc_priv_obj) -> bool {
    let mut value: bool = false;
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    value = (qdf_atomic_read((((&raw mut (*(pm_ctx)).link_in_progress)) as *mut atomic_t))) != 0;
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    if value {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"set_link_in_progress %d\0".as_ptr()) as *const u8), ((value) as i32));
    }
    return value;
}

// source line 4828
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_set_link_in_progress(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_is_set_link_in_progress\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return policy_mgr_get_link_in_progress(pm_ctx);
}

// source line 4851
unsafe extern "C" fn policy_mgr_trigger_roam_on_link_removal(mut vdev: *mut wlan_objmgr_vdev) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut ml_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut num_ml_sta: u8 = (0 as u8);
    let mut num_disabled_ml_sta: u8 = (0 as u8);
    let mut num_active_ml_sta: u8 = 0 as u8;
    let mut ml_sta_vdev_lst: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut ml_freq_lst: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    let mut assoc_vdev_id: u8 = (((255 as i32)) as u8);
    let mut removed_vdev_id: u8 = (((255 as i32)) as u8);
    let mut bssid: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut status: u32 = 0 as u32;
    let mut ml_sta_is_not_connected: bool = ((0 as i32)) != 0;
    let mut i: u32 = 0 as u32;
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get psoc\0".as_ptr()) as *const u8), ((b"policy_mgr_trigger_roam_on_link_removal\0".as_ptr()) as *const u8));
        return;
    }
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get pdev\0".as_ptr()) as *const u8), ((b"policy_mgr_trigger_roam_on_link_removal\0".as_ptr()) as *const u8));
        return;
    }
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_trigger_roam_on_link_removal\0".as_ptr()) as *const u8));
        return;
    }
    policy_mgr_get_ml_sta_info(pm_ctx, (((&raw mut (num_ml_sta))) as *mut u8), (((&raw mut (num_disabled_ml_sta))) as *mut u8), (((&raw mut (ml_sta_vdev_lst))) as *mut u8), (((&raw mut (ml_freq_lst))) as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
    if (!((num_ml_sta) != 0)) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"unexpected event, no ml sta\0".as_ptr()) as *const u8));
        return;
    }
    if ((((((((num_ml_sta) as i32)) > ((4 as i32)))) || (((((num_disabled_ml_sta) as i32)) > ((4 as i32)))))) || (((((num_ml_sta) as i32)) <= (((num_disabled_ml_sta) as i32))))) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"unexpected ml sta num %d %d\0".as_ptr()) as *const u8), ((num_ml_sta) as i32), ((num_disabled_ml_sta) as i32));
        return;
    }
    num_active_ml_sta = num_ml_sta;
    if ((((num_ml_sta) as i32)) >= (((num_disabled_ml_sta) as i32))) {
        num_active_ml_sta = ((((((num_ml_sta) as i32)).wrapping_sub(((num_disabled_ml_sta) as i32)))) as u8);
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((num_active_ml_sta) as u32)))) { break '__kf_loop_1; }
            if (!(wlan_get_vdev_link_removed_flag_by_vdev_id(psoc, (*((((&raw mut (ml_sta_vdev_lst))) as *mut u8)).wrapping_offset((i) as isize))))) {
                break '__kf_loop_1;
            }
        }
    }
    if ((((i) < (((num_active_ml_sta) as u32)))) || (((((num_ml_sta) as i32)) < ((2 as i32))))) {
        return;
    }
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((num_ml_sta) as u32)))) { break '__kf_loop_2; }
            if ((((((removed_vdev_id) as i32)) == ((255 as i32)))) && ((((wlan_get_vdev_link_removed_flag_by_vdev_id(psoc, (*((((&raw mut (ml_sta_vdev_lst))) as *mut u8)).wrapping_offset((i) as isize)))) as i32)) != 0)) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"removal link vdev %d is removed \0".as_ptr()) as *const u8), ((vdev_id) as i32));
                removed_vdev_id = (*((((&raw mut (ml_sta_vdev_lst))) as *mut u8)).wrapping_offset((i) as isize));
            }
            ml_vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*(pm_ctx)).psoc, (*((((&raw mut (ml_sta_vdev_lst))) as *mut u8)).wrapping_offset((i) as isize)), (((24 as i32)) as u32));
            if (!(!(ml_vdev).is_null())) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev for id %d\0".as_ptr()) as *const u8), ((b"policy_mgr_trigger_roam_on_link_removal\0".as_ptr()) as *const u8), (((*((((&raw mut (ml_sta_vdev_lst))) as *mut u8)).wrapping_offset((i) as isize))) as i32));
                continue '__kf_loop_2;
            }
            if (!(wlan_cm_is_vdev_connected(ml_vdev))) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"ml sta vdev %d is not connected state\0".as_ptr()) as *const u8), (((*((((&raw mut (ml_sta_vdev_lst))) as *mut u8)).wrapping_offset((i) as isize))) as i32));
                ml_sta_is_not_connected = ((1 as i32)) != 0;
            }
            wlan_objmgr_vdev_release_ref(ml_vdev, (((24 as i32)) as u32));
            if ((((((assoc_vdev_id) as i32)) == ((255 as i32)))) && ((!(wlan_vdev_mlme_get_is_mlo_link(psoc, (*((((&raw mut (ml_sta_vdev_lst))) as *mut u8)).wrapping_offset((i) as isize))))))) {
                assoc_vdev_id = (*((((&raw mut (ml_sta_vdev_lst))) as *mut u8)).wrapping_offset((i) as isize));
            }
        }
    }
    if ((((removed_vdev_id) as i32)) == ((255 as i32))) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"no link removed, unexpected\0".as_ptr()) as *const u8));
        return;
    }
    if ((((assoc_vdev_id) as i32)) == ((255 as i32))) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"no find assoc vdev, unexpected\0".as_ptr()) as *const u8));
        return;
    }
    if ml_sta_is_not_connected {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"ml sta is non-connected state, don't trigger roam\0".as_ptr()) as *const u8));
        return;
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"link removal detected, try roaming on vdev id: %d\0".as_ptr()) as *const u8), ((assoc_vdev_id) as i32));
    qdf_zero_macaddr((((&raw mut (bssid))) as *mut qdf_mac_addr));
    status = wlan_cm_roam_invoke(pdev, assoc_vdev_id, (((&raw mut (bssid))) as *mut qdf_mac_addr), (0 as u32), (((4 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam invoke failed\0".as_ptr()) as *const u8), ((b"policy_mgr_trigger_roam_on_link_removal\0".as_ptr()) as *const u8));
    }
}

// source line 4987
unsafe extern "C" fn policy_mgr_update_dynamic_inactive_bitmap(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut req: *mut mlo_link_set_active_req, mut resp: *mut mlo_link_set_active_resp) {
    let mut candidate_inactive_links: u32 = 0 as u32;
    let mut inactive_links: u32 = 0 as u32;
    let mut standby_links: u32 = 0 as u32;
    let mut dyn_inactive_links: u32 = 0 as u32;
    let mut dyn_num: u8 = 0 as u8;
    let mut num: u8 = 0 as u8;
    let mut i: u8 = 0 as u8;
    let mut link_ids: [u8; 30] = core::mem::zeroed::<[u8; 30]>();
    let mut curr_state: ml_link_force_state = core::mem::zeroed::<ml_link_force_state>();
    let mut force_inactive_num: u8 = 0 as u8;
    let mut force_inactive_num_bitmap: u32 = 0 as u32;
    let mut force_inactive_bitmap: u32 = 0 as u32;
    '__lbl_update: {
        dyn_inactive_links = (0 as u32);
        dyn_num = (0 as u8);
        num = (0 as u8);
        curr_state = { let mut __init: ml_link_force_state = core::mem::zeroed();
__init.force_active_bitmap = (0 as u16);
__init };
        force_inactive_num = (0 as u8);
        force_inactive_num_bitmap = (0 as u32);
        ml_nlink_get_curr_force_state(psoc, vdev, (((&raw mut (curr_state))) as *mut ml_link_force_state));
        match ((((*(req)).param).force_mode) as i128) {
            1 | 2 | 6 | 3 | 5 => '__kf_sw_1: {
                if (!(((curr_state).curr_dynamic_inactive_bitmap) != 0)) {
                    return;
                }
                force_inactive_num = (curr_state).force_inactive_num;
                force_inactive_num_bitmap = (((curr_state).force_inactive_num_bitmap) as u32);
                force_inactive_bitmap = (((curr_state).force_inactive_bitmap) as u32);
                break '__kf_sw_1;
            },
            4 => '__kf_sw_1: {
                if (!((((*(req)).param).control_flags).dynamic_force_link_num)) {
                    if (!(((curr_state).curr_dynamic_inactive_bitmap) != 0)) {
                        return;
                    }
                    dyn_inactive_links = (0 as u32);
                    dyn_num = (0 as u8);
                    break '__lbl_update;
                }
                force_inactive_num = (curr_state).force_inactive_num;
                force_inactive_num_bitmap = (((curr_state).force_inactive_num_bitmap) as u32);
                force_inactive_bitmap = (((curr_state).force_inactive_bitmap) as u32);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                return;
            },
        }
        if (!((force_inactive_num) != 0)) {
            dyn_inactive_links = (0 as u32);
            dyn_num = (0 as u8);
            break '__lbl_update;
        }
        standby_links = ml_nlink_get_standby_link_bitmap(psoc, vdev);
        candidate_inactive_links = ((((force_inactive_num_bitmap) & (force_inactive_bitmap))) & (standby_links));
        inactive_links = candidate_inactive_links;
        num = ((ml_nlink_convert_link_bitmap_to_ids(candidate_inactive_links, (((30 as u64)) as u8), (((&raw mut (link_ids))) as *mut u8))) as u8);
        if ((((((num) as i32)) < (((force_inactive_num) as i32)))) && (((((num) as u64)) < ((30 as u64))))) {
            candidate_inactive_links = ((((force_inactive_num_bitmap) & (force_inactive_bitmap))) & ((!(inactive_links))));
            { let __old = num; let __nv = __old.wrapping_add(((ml_nlink_convert_link_bitmap_to_ids(candidate_inactive_links, (((((30 as u64)).wrapping_sub(((num) as u64)))) as u8), (((((((&raw mut (link_ids))) as *mut u8)).wrapping_offset((num) as isize))) as *mut u8))) as u8)); num = __nv; __nv };
            { let __old = inactive_links; let __nv = (__old | (candidate_inactive_links)); inactive_links = __nv; __nv };
        }
        if ((((((num) as i32)) < (((force_inactive_num) as i32)))) && (((((num) as u64)) < ((30 as u64))))) {
            candidate_inactive_links = ((force_inactive_num_bitmap) & (standby_links));
            { let __old = num; let __nv = __old.wrapping_add(((ml_nlink_convert_link_bitmap_to_ids(candidate_inactive_links, (((((30 as u64)).wrapping_sub(((num) as u64)))) as u8), (((((((&raw mut (link_ids))) as *mut u8)).wrapping_offset((num) as isize))) as *mut u8))) as u8)); num = __nv; __nv };
            { let __old = inactive_links; let __nv = (__old | (candidate_inactive_links)); inactive_links = __nv; __nv };
        }
        if ((((((num) as i32)) < (((force_inactive_num) as i32)))) && (((((num) as u64)) < ((30 as u64))))) {
            candidate_inactive_links = ((((force_inactive_num_bitmap) & ((*(resp)).curr_inactive_linkid_bitmap))) & ((!(inactive_links))));
            { let __old = num; let __nv = __old.wrapping_add(((ml_nlink_convert_link_bitmap_to_ids(candidate_inactive_links, (((((30 as u64)).wrapping_sub(((num) as u64)))) as u8), (((((((&raw mut (link_ids))) as *mut u8)).wrapping_offset((num) as isize))) as *mut u8))) as u8)); num = __nv; __nv };
            { let __old = inactive_links; let __nv = (__old | (candidate_inactive_links)); inactive_links = __nv; __nv };
        }
        {
            i = (0 as u8);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < (((num) as i32)))) { break '__kf_loop_2; }
                if ((((dyn_num) as i32)) >= (((force_inactive_num) as i32))) {
                    break '__kf_loop_2;
                }
                { let __old = dyn_inactive_links; let __nv = (__old | ((((((1 as i32)) << (((((*((((&raw mut (link_ids))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) as u32))) as u32))); dyn_inactive_links = __nv; __nv };
                { let __old = dyn_num; let __nv = (__old).wrapping_add(1); dyn_num = __nv; __old };
            }
        }
    } // label: update
    __qdf_trace_noop((((79 as i32)) as u32), ((b"inactive link num %d bitmap 0x%x force inactive 0x%x curr 0x%x dyn links 0x%x num %d\0".as_ptr()) as *const u8), ((force_inactive_num) as i32), force_inactive_num_bitmap, (*(resp)).inactive_linkid_bitmap, (*(resp)).curr_inactive_linkid_bitmap, dyn_inactive_links, ((dyn_num) as i32));
    ml_nlink_set_dynamic_inactive_links(psoc, vdev, ((dyn_inactive_links) as u16));
}

// source line 5127
unsafe extern "C" fn policy_mgr_handle_vdev_active_inactive_resp(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut req: *mut mlo_link_set_active_req, mut resp: *mut mlo_link_set_active_resp) {
    let mut i: u8 = 0 as u8;
    let mut vdev_id_num: u8 = (0 as u8);
    let mut vdev_ids: [u8; 2] = { let mut __init: [u8; 2] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut assoc_bitmap: u32 = (0 as u32);
    let mut dynamic_inactive_bitmap: u16 = (0 as u16);
    let mut forced_inactive_bitmap: u16 = (0 as u16);
    let mut inactive_linkid_bitmap: u16 = (0 as u16);
    inactive_linkid_bitmap = (((*(resp)).inactive_linkid_bitmap) as u16);
    if (((!(policy_mgr_is_hw_dbs_capable(psoc)))) && (((((((*(req)).param).force_mode) == ((((5 as i32)) as u32)))) || (((((*(req)).param).force_mode) == ((((6 as i32)) as u32))))))) {
        inactive_linkid_bitmap = (((*(resp)).curr_inactive_linkid_bitmap) as u16);
    }
    ml_nlink_get_dynamic_inactive_links(psoc, vdev, (((&raw mut (dynamic_inactive_bitmap))) as *mut u16), (((&raw mut (forced_inactive_bitmap))) as *mut u16));
    { let __old = inactive_linkid_bitmap; let __nv = (__old | (((((dynamic_inactive_bitmap) as i32)) as u16))); inactive_linkid_bitmap = __nv; __nv };
    ml_nlink_convert_linkid_bitmap_to_vdev_bitmap(psoc, vdev, ((inactive_linkid_bitmap) as u32), (((&raw mut (assoc_bitmap))) as *mut u32), (((&raw mut (*(resp)).inactive_sz)) as *mut u32), (((&raw mut (*(resp)).inactive)) as *mut u32), (((&raw mut (vdev_id_num))) as *mut u8), (((&raw mut (vdev_ids))) as *mut u8));
    ml_nlink_convert_linkid_bitmap_to_vdev_bitmap(psoc, vdev, (((((!(((inactive_linkid_bitmap) as i32)))) as u32)) & (assoc_bitmap)), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (((&raw mut (*(resp)).active_sz)) as *mut u32), (((&raw mut (*(resp)).active)) as *mut u32), (((&raw mut (vdev_id_num))) as *mut u8), (((&raw mut (vdev_ids))) as *mut u8));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(resp)).inactive_sz))) { break '__kf_loop_1; }
            policy_mgr_enable_disable_link_from_vdev_bitmask(psoc, (0 as u64), (((*((((&raw mut (*(resp)).inactive)) as *mut u32)).wrapping_offset((i) as isize))) as u64), ((((((i) as i32)).wrapping_mul((32 as i32)))) as u8));
        }
    }
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(resp)).active_sz))) { break '__kf_loop_2; }
            policy_mgr_enable_disable_link_from_vdev_bitmask(psoc, (((*((((&raw mut (*(resp)).active)) as *mut u32)).wrapping_offset((i) as isize))) as u64), (0 as u64), ((((((i) as i32)).wrapping_mul((32 as i32)))) as u8));
        }
    }
}

// source line 5182
unsafe extern "C" fn policy_mgr_handle_force_active_resp(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut req: *mut mlo_link_set_active_req, mut resp: *mut mlo_link_set_active_resp) {
    let mut i: u8 = 0 as u8;
    let mut assoc_bitmap: u32 = (0 as u32);
    if (*(resp)).use_ieee_link_id {
        ml_nlink_set_curr_force_active_state(psoc, vdev, (((*(req)).param).force_cmd).ieee_link_id_bitmap, (((if ((((((*(req)).param).control_flags).overwrite_force_active_bitmap) as i32)) != 0 { (0 as i32) } else { (2 as i32) })) as u32));
        policy_mgr_update_dynamic_inactive_bitmap(psoc, vdev, req, resp);
        policy_mgr_handle_vdev_active_inactive_resp(psoc, vdev, req, resp);
        return;
    }
    ml_nlink_convert_vdev_bitmap_to_linkid_bitmap(psoc, vdev, ((*(req)).param).num_vdev_bitmap, (((&raw mut ((*(req)).param).vdev_bitmap)) as *mut u32), (((&raw mut (*(resp)).active_linkid_bitmap)) as *mut u32), (((&raw mut (assoc_bitmap))) as *mut u32));
    ml_nlink_set_curr_force_active_state(psoc, vdev, (((*(resp)).active_linkid_bitmap) as u16), (((2 as i32)) as u32));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(resp)).active_sz))) { break '__kf_loop_1; }
            policy_mgr_enable_disable_link_from_vdev_bitmask(psoc, (((*((((&raw mut (*(resp)).active)) as *mut u32)).wrapping_offset((i) as isize))) as u64), (0 as u64), ((((((i) as i32)).wrapping_mul((32 as i32)))) as u8));
        }
    }
}

// source line 5218
unsafe extern "C" fn policy_mgr_handle_force_inactive_resp(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut req: *mut mlo_link_set_active_req, mut resp: *mut mlo_link_set_active_resp) {
    let mut i: u8 = 0 as u8;
    let mut assoc_bitmap: u32 = (0 as u32);
    if (*(resp)).use_ieee_link_id {
        ml_nlink_set_curr_force_inactive_state(psoc, vdev, (((*(req)).param).force_cmd).ieee_link_id_bitmap, (((if ((((((*(req)).param).control_flags).overwrite_force_inactive_bitmap) as i32)) != 0 { (0 as i32) } else { (2 as i32) })) as u32));
        policy_mgr_update_dynamic_inactive_bitmap(psoc, vdev, req, resp);
        policy_mgr_handle_vdev_active_inactive_resp(psoc, vdev, req, resp);
        return;
    }
    ml_nlink_convert_vdev_bitmap_to_linkid_bitmap(psoc, vdev, ((*(req)).param).num_vdev_bitmap, (((&raw mut ((*(req)).param).vdev_bitmap)) as *mut u32), (((&raw mut (*(resp)).inactive_linkid_bitmap)) as *mut u32), (((&raw mut (assoc_bitmap))) as *mut u32));
    ml_nlink_set_curr_force_inactive_state(psoc, vdev, (((*(resp)).inactive_linkid_bitmap) as u16), (((2 as i32)) as u32));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(resp)).inactive_sz))) { break '__kf_loop_1; }
            policy_mgr_enable_disable_link_from_vdev_bitmask(psoc, (0 as u64), (((*((((&raw mut (*(resp)).inactive)) as *mut u32)).wrapping_offset((i) as isize))) as u64), ((((((i) as i32)).wrapping_mul((32 as i32)))) as u8));
        }
    }
}

// source line 5254
unsafe extern "C" fn policy_mgr_handle_force_active_num_resp(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut req: *mut mlo_link_set_active_req, mut resp: *mut mlo_link_set_active_resp) {
    let mut i: u8 = 0 as u8;
    let mut assoc_bitmap: u32 = (0 as u32);
    let mut link_bitmap: u32 = (0 as u32);
    if (*(resp)).use_ieee_link_id {
        ml_nlink_set_curr_force_active_num_state(psoc, vdev, (((*(req)).param).force_cmd).link_num, (((*(req)).param).force_cmd).ieee_link_id_bitmap);
        policy_mgr_update_dynamic_inactive_bitmap(psoc, vdev, req, resp);
        policy_mgr_handle_vdev_active_inactive_resp(psoc, vdev, req, resp);
        return;
    }
    ml_nlink_convert_vdev_bitmap_to_linkid_bitmap(psoc, vdev, ((*(req)).param).num_vdev_bitmap, (((&raw mut ((*(req)).param).vdev_bitmap)) as *mut u32), (((&raw mut (link_bitmap))) as *mut u32), (((&raw mut (assoc_bitmap))) as *mut u32));
    ml_nlink_set_curr_force_active_num_state(psoc, vdev, ((((*((((&raw mut ((*(req)).param).link_num)) as *mut mlo_link_num_param)).wrapping_offset(((0 as i32)) as isize))).num_of_link) as u8), ((link_bitmap) as u16));
    if (((*(req)).param).control_flags).dynamic_force_link_num {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"Enable ML vdev(s) as sent in req\0".as_ptr()) as *const u8));
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (((*(req)).param).num_vdev_bitmap))) { break '__kf_loop_1; }
                policy_mgr_enable_disable_link_from_vdev_bitmask(psoc, (((*((((&raw mut ((*(req)).param).vdev_bitmap)) as *mut u32)).wrapping_offset((i) as isize))) as u64), (0 as u64), ((((((i) as i32)).wrapping_mul((32 as i32)))) as u8));
            }
        }
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(resp)).active_sz))) { break '__kf_loop_2; }
            policy_mgr_enable_disable_link_from_vdev_bitmask(psoc, (((*((((&raw mut (*(resp)).active)) as *mut u32)).wrapping_offset((i) as isize))) as u64), (((((*((((&raw mut (*(resp)).active)) as *mut u32)).wrapping_offset((i) as isize))) ^ ((*((((&raw mut ((*(req)).param).vdev_bitmap)) as *mut u32)).wrapping_offset((i) as isize))))) as u64), ((((((i) as i32)).wrapping_mul((32 as i32)))) as u8));
        }
    }
}

// source line 5317
unsafe extern "C" fn policy_mgr_handle_force_inactive_num_resp(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut req: *mut mlo_link_set_active_req, mut resp: *mut mlo_link_set_active_resp) {
    let mut i: u8 = 0 as u8;
    let mut assoc_bitmap: u32 = (0 as u32);
    let mut link_bitmap: u32 = (0 as u32);
    if (*(resp)).use_ieee_link_id {
        ml_nlink_set_curr_force_inactive_num_state(psoc, vdev, (((*(req)).param).force_cmd).link_num, (((*(req)).param).force_cmd).ieee_link_id_bitmap);
        policy_mgr_update_dynamic_inactive_bitmap(psoc, vdev, req, resp);
        policy_mgr_handle_vdev_active_inactive_resp(psoc, vdev, req, resp);
        return;
    }
    ml_nlink_convert_vdev_bitmap_to_linkid_bitmap(psoc, vdev, ((*(req)).param).num_vdev_bitmap, (((&raw mut ((*(req)).param).vdev_bitmap)) as *mut u32), (((&raw mut (link_bitmap))) as *mut u32), (((&raw mut (assoc_bitmap))) as *mut u32));
    ml_nlink_set_curr_force_inactive_num_state(psoc, vdev, ((((*((((&raw mut ((*(req)).param).link_num)) as *mut mlo_link_num_param)).wrapping_offset(((0 as i32)) as isize))).num_of_link) as u8), ((link_bitmap) as u16));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(resp)).inactive_sz))) { break '__kf_loop_1; }
            policy_mgr_enable_disable_link_from_vdev_bitmask(psoc, (((((*((((&raw mut (*(resp)).inactive)) as *mut u32)).wrapping_offset((i) as isize))) ^ ((*((((&raw mut ((*(req)).param).vdev_bitmap)) as *mut u32)).wrapping_offset((i) as isize))))) as u64), (((*((((&raw mut (*(resp)).inactive)) as *mut u32)).wrapping_offset((i) as isize))) as u64), ((((((i) as i32)).wrapping_mul((32 as i32)))) as u8));
        }
    }
}

// source line 5362
unsafe extern "C" fn policy_mgr_handle_force_active_inactive_resp(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut req: *mut mlo_link_set_active_req, mut resp: *mut mlo_link_set_active_resp) {
    let mut i: u8 = 0 as u8;
    let mut assoc_bitmap: u32 = (0 as u32);
    if (*(resp)).use_ieee_link_id {
        ml_nlink_set_curr_force_active_state(psoc, vdev, (((*(req)).param).force_cmd).ieee_link_id_bitmap, (((if ((((((*(req)).param).control_flags).overwrite_force_active_bitmap) as i32)) != 0 { (0 as i32) } else { (2 as i32) })) as u32));
        ml_nlink_set_curr_force_inactive_state(psoc, vdev, (((*(req)).param).force_cmd).ieee_link_id_bitmap2, (((if ((((((*(req)).param).control_flags).overwrite_force_inactive_bitmap) as i32)) != 0 { (0 as i32) } else { (2 as i32) })) as u32));
        policy_mgr_update_dynamic_inactive_bitmap(psoc, vdev, req, resp);
        policy_mgr_handle_vdev_active_inactive_resp(psoc, vdev, req, resp);
        return;
    }
    ml_nlink_convert_vdev_bitmap_to_linkid_bitmap(psoc, vdev, ((*(req)).param).num_inactive_vdev_bitmap, (((&raw mut ((*(req)).param).inactive_vdev_bitmap)) as *mut u32), (((&raw mut (*(resp)).inactive_linkid_bitmap)) as *mut u32), (((&raw mut (assoc_bitmap))) as *mut u32));
    ml_nlink_set_curr_force_inactive_state(psoc, vdev, (((*(resp)).inactive_linkid_bitmap) as u16), (((2 as i32)) as u32));
    ml_nlink_convert_vdev_bitmap_to_linkid_bitmap(psoc, vdev, ((*(req)).param).num_vdev_bitmap, (((&raw mut ((*(req)).param).vdev_bitmap)) as *mut u32), (((&raw mut (*(resp)).active_linkid_bitmap)) as *mut u32), (((&raw mut (assoc_bitmap))) as *mut u32));
    ml_nlink_set_curr_force_active_state(psoc, vdev, (((*(resp)).active_linkid_bitmap) as u16), (((2 as i32)) as u32));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(resp)).inactive_sz))) { break '__kf_loop_1; }
            policy_mgr_enable_disable_link_from_vdev_bitmask(psoc, (0 as u64), (((*((((&raw mut (*(resp)).inactive)) as *mut u32)).wrapping_offset((i) as isize))) as u64), ((((((i) as i32)).wrapping_mul((32 as i32)))) as u8));
        }
    }
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(resp)).active_sz))) { break '__kf_loop_2; }
            policy_mgr_enable_disable_link_from_vdev_bitmask(psoc, (((*((((&raw mut (*(resp)).active)) as *mut u32)).wrapping_offset((i) as isize))) as u64), (0 as u64), ((((((i) as i32)).wrapping_mul((32 as i32)))) as u8));
        }
    }
}

// source line 5414
unsafe extern "C" fn policy_mgr_handle_no_force_resp(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut req: *mut mlo_link_set_active_req, mut resp: *mut mlo_link_set_active_resp) {
    let mut i: u8 = 0 as u8;
    let mut assoc_bitmap: u32 = (0 as u32);
    let mut link_bitmap: u32 = (0 as u32);
    if (*(resp)).use_ieee_link_id {
        if ((((*(req)).param).force_cmd).ieee_link_id_bitmap) != 0 {
            ml_nlink_set_curr_force_inactive_state(psoc, vdev, (((*(req)).param).force_cmd).ieee_link_id_bitmap, (((1 as i32)) as u32));
            ml_nlink_set_curr_force_active_state(psoc, vdev, (((*(req)).param).force_cmd).ieee_link_id_bitmap, (((1 as i32)) as u32));
        } else {
            ml_nlink_clr_force_state(psoc, vdev);
        }
        policy_mgr_update_dynamic_inactive_bitmap(psoc, vdev, req, resp);
        policy_mgr_handle_vdev_active_inactive_resp(psoc, vdev, req, resp);
        return;
    }
    ml_nlink_convert_vdev_bitmap_to_linkid_bitmap(psoc, vdev, ((*(req)).param).num_vdev_bitmap, (((&raw mut ((*(req)).param).vdev_bitmap)) as *mut u32), (((&raw mut (link_bitmap))) as *mut u32), (((&raw mut (assoc_bitmap))) as *mut u32));
    ml_nlink_set_curr_force_inactive_state(psoc, vdev, ((link_bitmap) as u16), (((1 as i32)) as u32));
    ml_nlink_set_curr_force_active_state(psoc, vdev, ((link_bitmap) as u16), (((1 as i32)) as u32));
    ml_nlink_set_curr_force_active_num_state(psoc, vdev, (0 as u8), (0 as u16));
    ml_nlink_set_curr_force_inactive_num_state(psoc, vdev, (0 as u8), (0 as u16));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (((*(req)).param).num_vdev_bitmap))) { break '__kf_loop_1; }
            policy_mgr_enable_disable_link_from_vdev_bitmask(psoc, (((*((((&raw mut ((*(req)).param).vdev_bitmap)) as *mut u32)).wrapping_offset((i) as isize))) as u64), (0 as u64), ((((((i) as i32)).wrapping_mul((32 as i32)))) as u8));
        }
    }
}

// source line 5468
unsafe extern "C" fn policy_mgr_handle_link_enable_disable_resp(mut vdev: *mut wlan_objmgr_vdev, mut arg: *mut core::ffi::c_void, mut resp: *mut mlo_link_set_active_resp) {
    let mut req: *mut mlo_link_set_active_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_set_active_req);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut status: u32 = 0 as u32;
    let mut data: ml_nlink_change_event = core::mem::zeroed::<ml_nlink_change_event>();
    let mut reschedule_workqueue: bool = false;
    let mut vdev_id: u8 = 0 as u8;
    '__lbl_complete_evnt: {
        req = ((arg) as *mut mlo_link_set_active_req);
        status = (0 as u32);
        reschedule_workqueue = ((1 as i32)) != 0;
        vdev_id = wlan_vdev_get_id(vdev);
        psoc = wlan_vdev_get_psoc(vdev);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Psoc is Null\0".as_ptr()) as *const u8), ((b"policy_mgr_handle_link_enable_disable_resp\0".as_ptr()) as *const u8));
            return;
        }
        pm_ctx = policy_mgr_get_context(psoc);
        if (!(!(pm_ctx).is_null())) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_handle_link_enable_disable_resp\0".as_ptr()) as *const u8));
            return;
        }
        pdev = wlan_vdev_get_pdev(vdev);
        if (!(!(pdev).is_null())) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"Pdev is NULL\0".as_ptr()) as *const u8));
            return;
        }
        if ucfg_mlme_check_bit_in_rso_disabled_bitmap(psoc, vdev_id, (((64 as i32)) as u32)) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"enable roaming for RSO_SET_LINK\0".as_ptr()) as *const u8));
            wlan_cm_enable_rso(pdev, vdev_id, (((64 as i32)) as u32), (((43 as i32)) as u8));
        }
        qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
        if (((!(!(req).is_null()))) || ((!(!(resp).is_null())))) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: arguments or event empty for vdev %d\0".as_ptr()) as *const u8), ((b"policy_mgr_handle_link_enable_disable_resp\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
            break '__lbl_complete_evnt;
        }
        if ((*(resp)).status) != 0 {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Set link status %d, for mode %d reason %d vdev bitmask 0x%x\0".as_ptr()) as *const u8), ((b"policy_mgr_handle_link_enable_disable_resp\0".as_ptr()) as *const u8), (*(resp)).status, ((*(req)).param).force_mode, ((*(req)).param).reason, (*((((&raw mut ((*(req)).param).vdev_bitmap)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
            break '__lbl_complete_evnt;
        }
        __qdf_trace_noop((((79 as i32)) as u32), ((b"Req mode %d reason %d loop %d bitmask[0] = 0x%x, resp: active %d inactive %d, active[0] 0x%x inactive[0] 0x%x\0".as_ptr()) as *const u8), ((*(req)).param).force_mode, ((*(req)).param).reason, (((((*(req)).param).control_flags).post_re_evaluate_loops) as i32), (*((((&raw mut ((*(req)).param).vdev_bitmap)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*(resp)).active_sz, (*(resp)).inactive_sz, (*((((&raw mut (*(resp)).active)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(resp)).inactive)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
        match ((((*(req)).param).force_mode) as i128) {
            1 => '__kf_sw_1: {
                policy_mgr_handle_force_active_resp(psoc, vdev, req, resp);
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                policy_mgr_handle_force_inactive_resp(psoc, vdev, req, resp);
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                policy_mgr_handle_force_active_num_resp(psoc, vdev, req, resp);
                break '__kf_sw_1;
            },
            4 => '__kf_sw_1: {
                policy_mgr_handle_force_inactive_num_resp(psoc, vdev, req, resp);
                break '__kf_sw_1;
            },
            5 => '__kf_sw_1: {
                policy_mgr_handle_no_force_resp(psoc, vdev, req, resp);
                break '__kf_sw_1;
            },
            6 => '__kf_sw_1: {
                policy_mgr_handle_force_active_inactive_resp(psoc, vdev, req, resp);
                break '__kf_sw_1;
            },
            7 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid request req mode %d\0".as_ptr()) as *const u8), ((b"policy_mgr_handle_link_enable_disable_resp\0".as_ptr()) as *const u8), ((*(req)).param).force_mode);
                break '__kf_sw_1;
            },
        }
        if ((((*(req)).param).reason) == ((((3 as i32)) as u32))) {
            policy_mgr_trigger_roam_on_link_removal(vdev);
        }
    } // label: complete_evnt
    policy_mgr_set_link_in_progress(pm_ctx, ((0 as i32)) != 0);
    if (((((((((((ml_is_nlink_service_supported(psoc)) as i32)) != 0) && (!(req).is_null()))) && (!(resp).is_null()))) && ((!(((*(resp)).status) != 0))))) && (((((((*(req)).param).control_flags).post_re_evaluate) as i32)) != 0)) {
        if (((((((*(req)).param).control_flags).post_re_evaluate_loops) as i32)) < ((3 as i32))) {
            qdf_mem_zero((((((&raw mut (data))) as *mut ml_nlink_change_event)) as *mut core::ffi::c_void), (((24u64)) as u32));
            { let __lp = ((&raw mut (((data).evt).post_set_link).post_re_evaluate_loops)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            status = ml_nlink_conn_change_notify(psoc, wlan_vdev_get_id(vdev), (((19 as i32)) as u32), (((&raw mut (data))) as *mut ml_nlink_change_event));
        } else {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unexpected post_re_evaluate_loops %d\0".as_ptr()) as *const u8), ((b"policy_mgr_handle_link_enable_disable_resp\0".as_ptr()) as *const u8), (((((*(req)).param).control_flags).post_re_evaluate_loops) as i32));
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    if ((!(req).is_null()) && (((((((((*(req)).param).control_flags).dont_reschedule_workqueue) as i32)) != 0) || (((((*(req)).param).force_mode) == ((((7 as i32)) as u32))))))) {
        reschedule_workqueue = ((0 as i32)) != 0;
    }
    if ((((((((!(req).is_null()) && (!(resp).is_null()))) && ((!(((*(resp)).status) != 0))))) && (((status) == ((0 as u32)))))) && ((((reschedule_workqueue) as i32)) != 0)) {
        policy_mgr_check_concurrent_intf_and_restart_sap(psoc, ((0 as i32)) != 0);
    }
}

// source line 5600
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_mlo_sta_disconnected(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> bool {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut disconnected: bool = false;
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((24 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return ((1 as i32)) != 0;
    }
    disconnected = ucfg_mlo_is_mld_disconnected(vdev);
    wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
    return disconnected;
}

// source line 5620
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_incr_active_session(mut psoc: *mut wlan_objmgr_psoc, mut mode: u32, mut session_id: u8, mut update_flow_pool_map: bool) {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut conn_6ghz_flag: u32 = (0 as u32);
    let mut cur_freq: u32 = 0 as u32;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_incr_active_session\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    match ((mode) as i128) {
        0 | 2 | 3 | 1 | 16 | 11 | 17 => '__kf_sw_1: {
            { let __lp = ((((((&raw mut (*(pm_ctx)).no_of_active_sessions)) as *mut u8)).wrapping_offset((mode) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    if ((((mode) == ((((11 as i32)) as u32)))) && ((((*(pm_ctx)).hdd_cbacks).wlan_hdd_indicate_active_ndp_cnt).is_some())) {
        ((((*(pm_ctx)).hdd_cbacks).wlan_hdd_indicate_active_ndp_cnt).unwrap_unchecked())(psoc, session_id, (*((((&raw mut (*(pm_ctx)).no_of_active_sessions)) as *mut u8)).wrapping_offset((mode) as isize)));
    }
    if ((((((mode) != ((((16 as i32)) as u32)))) && ((((*(pm_ctx)).dp_cbacks).hdd_v2_flow_pool_map).is_some()))) && ((((update_flow_pool_map) as i32)) != 0)) {
        ((((*(pm_ctx)).dp_cbacks).hdd_v2_flow_pool_map).unwrap_unchecked())(((session_id) as i32));
    }
    if ((((mode) == ((((1 as i32)) as u32)))) || (((mode) == ((((3 as i32)) as u32))))) {
        policy_mgr_get_ap_6ghz_capable(psoc, session_id, (((&raw mut (conn_6ghz_flag))) as *mut u32));
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"No.# of active sessions for mode %d = %d\0".as_ptr()) as *const u8), mode, (((*((((&raw mut (*(pm_ctx)).no_of_active_sessions)) as *mut u8)).wrapping_offset((mode) as isize))) as i32));
    policy_mgr_incr_connection_count(psoc, ((session_id) as u32), mode);
    if ((((policy_mgr_mode_specific_connection_count(psoc, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) > ((0 as u32)))) && (((mode) != ((0 as u32))))) {
        qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
        polic_mgr_send_pcl_to_fw(psoc, mode);
        qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    }
    if (((*(pm_ctx)).tdls_cbacks).tdls_notify_increment_session).is_some() {
        ((((*(pm_ctx)).tdls_cbacks).tdls_notify_increment_session).unwrap_unchecked())(psoc);
    }
    if ((((((((policy_mgr_mode_specific_connection_count(psoc, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) > ((((1 as i32)) as u32)))) || (((policy_mgr_get_beaconing_mode_count(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) > ((0 as u32)))))) || (((policy_mgr_mode_specific_connection_count(psoc, (((2 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) > ((0 as u32)))))) || (((policy_mgr_mode_specific_connection_count(psoc, (((4 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) > ((0 as u32))))) {
        if (((*(pm_ctx)).dp_cbacks).hdd_disable_rx_ol_in_concurrency).is_some() {
            ((((*(pm_ctx)).dp_cbacks).hdd_disable_rx_ol_in_concurrency).unwrap_unchecked())(((1 as i32)) != 0);
        }
    }
    if ((policy_mgr_get_sap_mode_count(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) == ((((1 as i32)) as u32))) {
        if (((*(pm_ctx)).dp_cbacks).hdd_set_rx_mode_rps_cb).is_some() {
            ((((*(pm_ctx)).dp_cbacks).hdd_set_rx_mode_rps_cb).unwrap_unchecked())(((1 as i32)) != 0);
        }
    }
    if ((((mode) == ((((1 as i32)) as u32)))) || (((mode) == ((((3 as i32)) as u32))))) {
        policy_mgr_init_ap_6ghz_capable(psoc, session_id, conn_6ghz_flag);
    }
    if ((((((((mode) == ((((1 as i32)) as u32)))) || (((mode) == ((((3 as i32)) as u32)))))) || (((mode) == ((0 as u32)))))) || (((mode) == ((((2 as i32)) as u32))))) {
        policy_mgr_update_dfs_master_dynamic_enabled(psoc, ((0 as i32)) != 0, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel));
    }
    policy_mgr_dump_current_concurrency(psoc);
    if policy_mgr_update_indoor_concurrency(psoc, session_id, (0 as u32), (0 as u32)) {
        wlan_reg_recompute_current_chan_list(psoc, (*(pm_ctx)).pdev);
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    if ((((mode) == ((((1 as i32)) as u32)))) || (((mode) == ((((3 as i32)) as u32))))) {
        ml_nlink_conn_change_notify(psoc, session_id, (((12 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_nlink_change_event));
    }
    cur_freq = wlan_get_operation_chan_freq_vdev_id((*(pm_ctx)).pdev, session_id);
    if ((((((mode) == ((0 as u32)))) && ((((wlan_reg_is_dfs_for_freq((*(pm_ctx)).pdev, cur_freq)) as i32)) != 0))) && ((((*(pm_ctx)).conc_cbacks).ap_assist_dfs_group_notify).is_some())) {
        ((((*(pm_ctx)).conc_cbacks).ap_assist_dfs_group_notify).unwrap_unchecked())(((1 as i32)) != 0);
    }
}

// source line 5737
unsafe extern "C" fn policy_mgr_update_sta_scc_info_for_later_check(mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut mode: u32, mut vdev_id: u8) {
    let mut conn_index: u32 = 0 as u32;
    let mut sta_freq: u32 = 0 as u32;
    '__lbl_release_mutex: {
        conn_index = (0 as u32);
        sta_freq = (0 as u32);
        if ((((mode) != ((0 as u32)))) && (((mode) != ((((2 as i32)) as u32))))) {
            return;
        }
        qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
        '__kf_loop_1: while (((((((4 as i32)) as u32)) > (conn_index))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0)) {
            if ((((vdev_id) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).vdev_id)) {
                sta_freq = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).freq;
                break '__kf_loop_1;
            }
            { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old };
        }
        if (!((sta_freq) != 0)) {
            break '__lbl_release_mutex;
        }
        conn_index = (0 as u32);
        '__kf_loop_2: while (((((((4 as i32)) as u32)) > (conn_index))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0)) {
            if ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).freq) == (sta_freq))) && (((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode) == ((((1 as i32)) as u32)))) || (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode) == ((((3 as i32)) as u32))))))) {
                (*(pm_ctx)).last_disconn_sta_freq = sta_freq;
                break '__kf_loop_2;
            }
            { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old };
        }
    } // label: release_mutex
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
}

// source line 5798
unsafe extern "C" fn policy_mgr_get_disabled_ml_sta_idx(mut psoc: *mut wlan_objmgr_psoc, mut ml_sta: *mut u8, mut ml_idx: *mut u8, mut freq_list: *mut u32, mut vdev_id_list: *mut u8, mut next_idx: u8) {
    let mut conn_index: u8 = 0 as u8;
    let mut fill_index: u8 = next_idx;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_disabled_ml_sta_idx\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        conn_index = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }; }
            if !(((((conn_index) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            if (!(((*((((&raw mut (pm_disabled_ml_links))) as *mut policy_mgr_disabled_ml_link_info)).wrapping_offset((conn_index) as isize))).in_use)) {
                continue '__kf_loop_1;
            }
            if ((((*((((&raw mut (pm_disabled_ml_links))) as *mut policy_mgr_disabled_ml_link_info)).wrapping_offset((conn_index) as isize))).mode) != ((0 as u32))) {
                continue '__kf_loop_1;
            }
            if ((((((fill_index) as i32)) >= ((4 as i32)))) || ((((((*(ml_sta))) as i32)) >= ((4 as i32))))) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid fill_index: %d or ml_sta: %d\0".as_ptr()) as *const u8), ((b"policy_mgr_get_disabled_ml_sta_idx\0".as_ptr()) as *const u8), ((fill_index) as i32), (((*(ml_sta))) as i32));
                break '__kf_loop_1;
            }
            (*(vdev_id_list).wrapping_offset((fill_index) as isize)) = ((*((((&raw mut (pm_disabled_ml_links))) as *mut policy_mgr_disabled_ml_link_info)).wrapping_offset((conn_index) as isize))).vdev_id;
            (*(freq_list).wrapping_offset((fill_index) as isize)) = ((*((((&raw mut (pm_disabled_ml_links))) as *mut policy_mgr_disabled_ml_link_info)).wrapping_offset((conn_index) as isize))).freq;
            (*(ml_idx).wrapping_offset(({ let __lp = (ml_sta) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = { let __old = fill_index; let __nv = (__old).wrapping_add(1); fill_index = __nv; __old };
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
}

// source line 5845
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_decr_active_session(mut psoc: *mut wlan_objmgr_psoc, mut mode: u32, mut session_id: u8) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut qdf_status: u32 = 0 as u32;
    let mut mcc_mode: bool = false;
    let mut session_count: u32 = 0 as u32;
    let mut cur_freq: u32 = 0 as u32;
    let mut max_bw: u32 = 0 as u32;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: context is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_decr_active_session\0".as_ptr()) as *const u8));
        return (((13 as i32)) as u32);
    }
    qdf_status = policy_mgr_check_conn_with_mode_and_vdev_id(psoc, policy_mgr_qdf_opmode_to_pm_con_mode(psoc, mode, session_id), ((session_id) as u32));
    if (((0 as u32)) != (qdf_status)) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"No connection with mode:%d vdev_id:%d\0".as_ptr()) as *const u8), policy_mgr_qdf_opmode_to_pm_con_mode(psoc, mode, session_id), ((session_id) as i32));
        policy_mgr_delete_from_disabled_links(pm_ctx, session_id);
        policy_mgr_dump_current_concurrency(psoc);
        return qdf_status;
    }
    policy_mgr_update_sta_scc_info_for_later_check(pm_ctx, mode, session_id);
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    match ((mode) as i128) {
        0 | 2 | 3 | 1 | 16 | 11 | 17 => '__kf_sw_1: {
            if ((*((((&raw mut (*(pm_ctx)).no_of_active_sessions)) as *mut u8)).wrapping_offset((mode) as isize))) != 0 {
                { let __lp = ((((((&raw mut (*(pm_ctx)).no_of_active_sessions)) as *mut u8)).wrapping_offset((mode) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    policy_mgr_get_chan_by_session_id(psoc, session_id, (((&raw mut (cur_freq))) as *mut u32));
    policy_mgr_decr_connection_count(psoc, ((session_id) as u32));
    session_count = (((*((((&raw mut (*(pm_ctx)).no_of_active_sessions)) as *mut u8)).wrapping_offset((mode) as isize))) as u32);
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    if ((((mode) != ((((16 as i32)) as u32)))) && ((((*(pm_ctx)).dp_cbacks).hdd_v2_flow_pool_unmap).is_some())) {
        ((((*(pm_ctx)).dp_cbacks).hdd_v2_flow_pool_unmap).unwrap_unchecked())(((session_id) as i32));
    }
    if ((((mode) == ((((11 as i32)) as u32)))) && ((((*(pm_ctx)).hdd_cbacks).wlan_hdd_indicate_active_ndp_cnt).is_some())) {
        ((((*(pm_ctx)).hdd_cbacks).wlan_hdd_indicate_active_ndp_cnt).unwrap_unchecked())(psoc, session_id, ((session_count) as u8));
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"No.# of active sessions for mode %d = %d\0".as_ptr()) as *const u8), mode, session_count);
    if (((*(pm_ctx)).tdls_cbacks).tdls_notify_decrement_session).is_some() {
        ((((*(pm_ctx)).tdls_cbacks).tdls_notify_decrement_session).unwrap_unchecked())(psoc);
    }
    if ((((policy_mgr_get_connection_count(psoc)) == ((0 as u32)))) || (((((((((policy_mgr_mode_specific_connection_count(psoc, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) == ((((1 as i32)) as u32)))) && (((policy_mgr_get_beaconing_mode_count(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) == ((0 as u32)))))) && (((policy_mgr_mode_specific_connection_count(psoc, (((2 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) == ((0 as u32)))))) && (((policy_mgr_mode_specific_connection_count(psoc, (((4 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) == ((0 as u32))))))) {
        if (((*(pm_ctx)).dp_cbacks).hdd_disable_rx_ol_in_concurrency).is_some() {
            ((((*(pm_ctx)).dp_cbacks).hdd_disable_rx_ol_in_concurrency).unwrap_unchecked())(((0 as i32)) != 0);
        }
    }
    if ((policy_mgr_get_sap_mode_count(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) == ((0 as u32))) {
        if (((*(pm_ctx)).dp_cbacks).hdd_set_rx_mode_rps_cb).is_some() {
            ((((*(pm_ctx)).dp_cbacks).hdd_set_rx_mode_rps_cb).unwrap_unchecked())(((0 as i32)) != 0);
        }
    }
    policy_mgr_dump_current_concurrency(psoc);
    if ((((mode) == ((0 as u32)))) || (((mode) == ((((1 as i32)) as u32))))) {
        mcc_mode = policy_mgr_current_concurrency_is_mcc(psoc);
        if (((*(pm_ctx)).dp_cbacks).hdd_ipa_set_mcc_mode_cb).is_some() {
            ((((*(pm_ctx)).dp_cbacks).hdd_ipa_set_mcc_mode_cb).unwrap_unchecked())(mcc_mode);
        }
        if (((*(pm_ctx)).dp_cbacks).hdd_ipa_set_perf_level_bw).is_some() {
            max_bw = policy_mgr_get_connection_max_channel_width(psoc);
            __qdf_trace_noop((((79 as i32)) as u32), ((b"max channel width %d\0".as_ptr()) as *const u8), max_bw);
            ((((*(pm_ctx)).dp_cbacks).hdd_ipa_set_perf_level_bw).unwrap_unchecked())(max_bw);
        }
    }
    if ((((((((mode) == ((((1 as i32)) as u32)))) || (((mode) == ((((3 as i32)) as u32)))))) || (((mode) == ((0 as u32)))))) || (((mode) == ((((2 as i32)) as u32))))) {
        policy_mgr_update_dfs_master_dynamic_enabled(psoc, ((0 as i32)) != 0, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel));
    }
    if (!(((*(pm_ctx)).last_disconn_sta_freq) != 0)) {
        if policy_mgr_update_indoor_concurrency(psoc, session_id, cur_freq, (((1 as i32)) as u32)) {
            wlan_reg_recompute_current_chan_list(psoc, (*(pm_ctx)).pdev);
        }
    }
    if (((((wlan_reg_get_keep_6ghz_sta_cli_connection((*(pm_ctx)).pdev)) as i32)) != 0) && (((((mode) == ((0 as u32)))) || (((mode) == ((((2 as i32)) as u32))))))) {
        wlan_reg_recompute_current_chan_list(psoc, (*(pm_ctx)).pdev);
    }
    if ((((((mode) == ((0 as u32)))) && ((((wlan_reg_is_dfs_for_freq((*(pm_ctx)).pdev, cur_freq)) as i32)) != 0))) && ((((*(pm_ctx)).conc_cbacks).ap_assist_dfs_group_notify).is_some())) {
        ((((*(pm_ctx)).conc_cbacks).ap_assist_dfs_group_notify).unwrap_unchecked())(((0 as i32)) != 0);
    }
    return qdf_status;
}

// source line 5984
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_incr_connection_count(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u32, mut op_mode: u32) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    let mut conn_index: u32 = 0 as u32;
    let mut conn_table_entry: policy_mgr_vdev_entry_info = { let mut __init: policy_mgr_vdev_entry_info = core::mem::zeroed();
__init.r#type = (0 as u32);
__init };
    let mut chain_mask: u32 = (0 as u32);
    let mut nss_2g: u8 = (0 as u8);
    let mut nss_5g: u8 = (0 as u8);
    let mut mode: u32 = 0 as u32;
    let mut ch_freq: u32 = 0 as u32;
    let mut nss: u32 = (0 as u32);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut update_conn: bool = ((1 as i32)) != 0;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: context is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_incr_connection_count\0".as_ptr()) as *const u8));
        return status;
    }
    conn_index = policy_mgr_get_connection_count(psoc);
    if ((((((*(pm_ctx)).cfg).max_conc_cxns) as u32)) < (conn_index)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: exceeded max connection limit %d\0".as_ptr()) as *const u8), ((b"policy_mgr_incr_connection_count\0".as_ptr()) as *const u8), ((((*(pm_ctx)).cfg).max_conc_cxns) as i32));
        return status;
    }
    if ((op_mode) == ((((16 as i32)) as u32))) {
        status = wlan_nan_get_connection_info(psoc, (((&raw mut (conn_table_entry))) as *mut policy_mgr_vdev_entry_info));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Can't get NAN Connection info\0".as_ptr()) as *const u8), ((b"policy_mgr_incr_connection_count\0".as_ptr()) as *const u8));
            return status;
        }
    } else {
        status = policy_mgr_get_connection_table_entry_info((*(pm_ctx)).pdev, ((vdev_id) as u8), (((&raw mut (conn_table_entry))) as *mut policy_mgr_vdev_entry_info));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can't find vdev_id %d in connection table\0".as_ptr()) as *const u8), ((b"policy_mgr_incr_connection_count\0".as_ptr()) as *const u8), vdev_id);
            return status;
        }
    }
    mode = policy_mgr_qdf_opmode_to_pm_con_mode(psoc, op_mode, ((vdev_id) as u8));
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
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error in getting nss\0".as_ptr()) as *const u8), ((b"policy_mgr_incr_connection_count\0".as_ptr()) as *const u8));
    }
    if ((((mode) == ((0 as u32)))) || (((mode) == ((((2 as i32)) as u32))))) {
        update_conn = ((0 as i32)) != 0;
    }
    policy_mgr_update_conc_list(psoc, conn_index, mode, ch_freq, policy_mgr_get_bw((conn_table_entry).chan_width), (((conn_table_entry).mac_id) as u8), chain_mask, nss, vdev_id, ((1 as i32)) != 0, update_conn, (conn_table_entry).ch_flagext);
    __qdf_trace_noop((((79 as i32)) as u32), ((b"Add at idx:%d vdev %d mac=%d\0".as_ptr()) as *const u8), conn_index, vdev_id, (conn_table_entry).mac_id);
    return (0 as u32);
}

// source line 6063
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_decr_connection_count(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u32) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    let mut conn_index: u32 = (0 as u32);
    let mut next_conn_index: u32 = (0 as u32);
    let mut found: bool = ((0 as i32)) != 0;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut panic: bool = ((0 as i32)) != 0;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_decr_connection_count\0".as_ptr()) as *const u8));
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
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can't find vdev_id %d in pm_conc_connection_list\0".as_ptr()) as *const u8), ((b"policy_mgr_decr_connection_count\0".as_ptr()) as *const u8), vdev_id);
        qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
        return status;
    }
    next_conn_index = ((conn_index).wrapping_add((((1 as i32)) as u32)));
    '__kf_loop_2: while (((((((4 as i32)) as u32)) > (next_conn_index))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((next_conn_index) as isize))).in_use) as i32)) != 0)) {
        ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).vdev_id = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((next_conn_index) as isize))).vdev_id;
        ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((next_conn_index) as isize))).mode;
        ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mac = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((next_conn_index) as isize))).mac;
        ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).freq = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((next_conn_index) as isize))).freq;
        ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).bw = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((next_conn_index) as isize))).bw;
        ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).chain_mask = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((next_conn_index) as isize))).chain_mask;
        ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).original_nss = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((next_conn_index) as isize))).original_nss;
        ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((next_conn_index) as isize))).in_use;
        ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).ch_flagext = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((next_conn_index) as isize))).ch_flagext;
        ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).conn_6ghz_flag = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((next_conn_index) as isize))).conn_6ghz_flag;
        { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old };
        { let __old = next_conn_index; let __nv = (__old).wrapping_add(1); next_conn_index = __nv; __old };
    }
    qdf_mem_zero((((((((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((((next_conn_index).wrapping_sub((((1 as i32)) as u32)))) as isize))) as *mut policy_mgr_conc_connection_info)) as *mut core::ffi::c_void), (((36u64)) as u32));
    conn_index = (0 as u32);
    '__kf_loop_3: while (((((((4 as i32)) as u32)) > (conn_index))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0)) {
        if ((vdev_id) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).vdev_id)) {
            panic = ((1 as i32)) != 0;
            break '__kf_loop_3;
        }
        { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old };
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    if panic {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dup entry occur\0".as_ptr()) as *const u8), ((b"policy_mgr_decr_connection_count\0".as_ptr()) as *const u8));
        policy_mgr_debug_alert();
    }
    if (((*(pm_ctx)).conc_cbacks).connection_info_update).is_some() {
        ((((*(pm_ctx)).conc_cbacks).connection_info_update).unwrap_unchecked())();
    }
    return (0 as u32);
}

// source line 6143
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_mode_specific_conn_info(mut psoc: *mut wlan_objmgr_psoc, mut ch_freq_list: *mut u32, mut vdev_id: *mut u8, mut mode: u32) -> u32 {
    let mut count: u32 = (0 as u32);
    let mut index: u32 = (0 as u32);
    let mut list: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_mode_specific_conn_info\0".as_ptr()) as *const u8));
        return count;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    count = policy_mgr_mode_specific_connection_count(psoc, mode, (((&raw mut (list))) as *mut u32));
    if ((count) == ((((1 as i32)) as u32))) {
        if !(ch_freq_list).is_null() {
            (*(ch_freq_list)) = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list))) as *mut u32)).wrapping_offset((index) as isize))) as isize))).freq;
        }
        if !(vdev_id).is_null() {
            (*(vdev_id)) = ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list))) as *mut u32)).wrapping_offset((index) as isize))) as isize))).vdev_id) as u8);
        }
    } else {
        {
            index = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
                if !(((index) < (count))) { break '__kf_loop_1; }
                if !(ch_freq_list).is_null() {
                    (*(ch_freq_list).wrapping_offset((index) as isize)) = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list))) as *mut u32)).wrapping_offset((index) as isize))) as isize))).freq;
                }
                if !(vdev_id).is_null() {
                    (*(vdev_id).wrapping_offset((index) as isize)) = ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list))) as *mut u32)).wrapping_offset((index) as isize))) as isize))).vdev_id) as u8);
                }
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return count;
}

// source line 6185
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_sap_mode_info(mut psoc: *mut wlan_objmgr_psoc, mut ch_freq_list: *mut u32, mut vdev_id: *mut u8) -> u32 {
    let mut count: u32 = policy_mgr_get_mode_specific_conn_info(psoc, ch_freq_list, vdev_id, (((1 as i32)) as u32));
    { let __old = count; let __nv = __old.wrapping_add(policy_mgr_get_mode_specific_conn_info(psoc, (if !(ch_freq_list).is_null() { ((((ch_freq_list).wrapping_offset((count) as isize))) as *mut u32) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32) }), (if !(vdev_id).is_null() { ((((vdev_id).wrapping_offset((count) as isize))) as *mut u8) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8) }), (((6 as i32)) as u32))); count = __nv; __nv };
    return count;
}

// source line 6201
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_beaconing_mode_info(mut psoc: *mut wlan_objmgr_psoc, mut ch_freq_list: *mut u32, mut vdev_id: *mut u8) -> u32 {
    let mut count: u32 = policy_mgr_get_sap_mode_info(psoc, ch_freq_list, vdev_id);
    { let __old = count; let __nv = __old.wrapping_add(policy_mgr_get_mode_specific_conn_info(psoc, (if !(ch_freq_list).is_null() { ((((ch_freq_list).wrapping_offset((count) as isize))) as *mut u32) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32) }), (if !(vdev_id).is_null() { ((((vdev_id).wrapping_offset((count) as isize))) as *mut u8) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8) }), (((3 as i32)) as u32))); count = __nv; __nv };
    return count;
}

// source line 6217
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_ml_and_non_ml_sta_count(mut psoc: *mut wlan_objmgr_psoc, mut num_ml: *mut u8, mut ml_idx: *mut u8, mut num_non_ml: *mut u8, mut non_ml_idx: *mut u8, mut freq_list: *mut u32, mut vdev_id_list: *mut u8) {
    let mut sta_num: u32 = (0 as u32);
    let mut i: u8 = 0 as u8;
    let mut temp_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    (*(num_ml)) = (0 as u8);
    (*(num_non_ml)) = (0 as u8);
    sta_num = policy_mgr_get_mode_specific_conn_info(psoc, freq_list, vdev_id_list, (0 as u32));
    if (!((sta_num) != 0)) {
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (sta_num))) { break '__kf_loop_1; }
            temp_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (*(vdev_id_list).wrapping_offset((i) as isize)), (((24 as i32)) as u32));
            if (!(!(temp_vdev).is_null())) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev for id %d\0".as_ptr()) as *const u8), ((b"policy_mgr_get_ml_and_non_ml_sta_count\0".as_ptr()) as *const u8), (((*(vdev_id_list).wrapping_offset((i) as isize))) as i32));
                (*(num_ml)) = (0 as u8);
                (*(num_non_ml)) = (0 as u8);
                return;
            }
            if wlan_vdev_mlme_is_mlo_vdev(temp_vdev) {
                if !(ml_idx).is_null() {
                    (*(ml_idx).wrapping_offset(((*(num_ml))) as isize)) = i;
                }
                { let __lp = (num_ml) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            } else {
                if !(non_ml_idx).is_null() {
                    (*(non_ml_idx).wrapping_offset(((*(num_non_ml))) as isize)) = i;
                }
                { let __lp = (num_non_ml) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
            wlan_objmgr_vdev_release_ref(temp_vdev, (((24 as i32)) as u32));
        }
    }
}

// source line 6264
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_concurrent_sta_on_different_mac(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut num_ml: u8 = 0 as u8;
    let mut num_non_ml: u8 = 0 as u8;
    let mut next_idx: u8 = 0 as u8;
    let mut disabled_links: u8 = 0 as u8;
    let mut ml_idx: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut non_ml_idx: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut freq_list: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut vdev_id_list: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut is_different_mac: bool = false;
    let mut i: i32 = 0 as i32;
    '__lbl_out: {
        num_ml = (0 as u8);
        num_non_ml = (0 as u8);
        ml_idx = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        non_ml_idx = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        freq_list = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
        vdev_id_list = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        is_different_mac = ((0 as i32)) != 0;
        if wlan_mlme_support_non_dbs_dual_sta_roaming(psoc) {
            return ((1 as i32)) != 0;
        }
        if (!(policy_mgr_is_hw_dbs_capable(psoc))) {
            return ((0 as i32)) != 0;
        }
        pm_ctx = policy_mgr_get_context(psoc);
        if (!(!(pm_ctx).is_null())) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_concurrent_sta_on_different_mac\0".as_ptr()) as *const u8));
            return ((0 as i32)) != 0;
        }
        qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
        policy_mgr_get_ml_and_non_ml_sta_count(psoc, (((&raw mut (num_ml))) as *mut u8), (((&raw mut (ml_idx))) as *mut u8), (((&raw mut (num_non_ml))) as *mut u8), (((&raw mut (non_ml_idx))) as *mut u8), (((&raw mut (freq_list))) as *mut u32), (((&raw mut (vdev_id_list))) as *mut u8));
        if ((((((((num_ml) as i32)).wrapping_add(((num_non_ml) as i32)))) < ((2 as i32)))) || ((!((num_non_ml) != 0)))) {
            break '__lbl_out;
        }
        next_idx = ((((((num_ml) as i32)).wrapping_add(((num_non_ml) as i32)))) as u8);
        policy_mgr_get_disabled_ml_sta_idx(psoc, (((&raw mut (num_ml))) as *mut u8), (((&raw mut (ml_idx))) as *mut u8), (((&raw mut (freq_list))) as *mut u32), (((&raw mut (vdev_id_list))) as *mut u8), next_idx);
        disabled_links = ((((((num_ml) as i32)).wrapping_sub(((((next_idx) as i32)).wrapping_sub(((num_non_ml) as i32)))))) as u8);
        __qdf_trace_noop((((79 as i32)) as u32), ((b"num disabled_links: %d\0".as_ptr()) as *const u8), ((disabled_links) as i32));
        {
            i = (1 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((num_non_ml) as i32)))) { break '__kf_loop_1; }
                if (!(policy_mgr_2_freq_always_on_same_mac(psoc, (*((((&raw mut (freq_list))) as *mut u32)).wrapping_offset(((*((((&raw mut (non_ml_idx))) as *mut u8)).wrapping_offset((i) as isize))) as isize)), (*((((&raw mut (freq_list))) as *mut u32)).wrapping_offset(((*((((&raw mut (non_ml_idx))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as isize))))) {
                    is_different_mac = ((1 as i32)) != 0;
                    break '__lbl_out;
                }
            }
        }
        if ((((num_non_ml) as i32)) >= ((2 as i32))) {
            break '__lbl_out;
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((num_ml) as i32)))) { break '__kf_loop_2; }
                if (!(policy_mgr_2_freq_always_on_same_mac(psoc, (*((((&raw mut (freq_list))) as *mut u32)).wrapping_offset(((*((((&raw mut (ml_idx))) as *mut u8)).wrapping_offset((i) as isize))) as isize)), (*((((&raw mut (freq_list))) as *mut u32)).wrapping_offset(((*((((&raw mut (non_ml_idx))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as isize))))) {
                    is_different_mac = ((1 as i32)) != 0;
                    break '__lbl_out;
                }
            }
        }
    } // label: out
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    __qdf_trace_noop((((79 as i32)) as u32), ((b"Non-ML STA count %d, ML STA count %d, sta concurrency on different mac %d\0".as_ptr()) as *const u8), ((num_non_ml) as i32), ((num_ml) as i32), ((is_different_mac) as i32));
    return is_different_mac;
    false
}

// source line 6336
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_max_concurrent_connections_reached(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut i: u8 = (0 as u8);
    let mut j: u8 = (0 as u8);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if !(pm_ctx).is_null() {
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((18 as i32)))) { break '__kf_loop_1; }
                if ((((i) as i32)) != ((16 as i32))) {
                    { let __old = j; let __nv = __old.wrapping_add((((((*((((&raw mut (*(pm_ctx)).no_of_active_sessions)) as *mut u8)).wrapping_offset((i) as isize))) as i32)) as u8)); j = __nv; __nv };
                }
            }
        }
        return ((((j) as i32)) > (((((((*(pm_ctx)).cfg).max_conc_cxns) as i32)).wrapping_sub((1 as i32)))));
    }
    return ((0 as i32)) != 0;
}

// source line 6353
unsafe extern "C" fn policy_mgr_is_sub_20_mhz_enabled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_is_sub_20_mhz_enabled\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return ((*(pm_ctx)).user_cfg).sub_20_mhz_enabled;
}

// source line 6377
unsafe extern "C" fn policy_mgr_allow_wapi_concurrency(mut pm_ctx: *mut policy_mgr_psoc_priv_obj) -> bool {
    let mut pdev: *mut wlan_objmgr_pdev = (*(pm_ctx)).pdev;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    if (!(!(pdev).is_null())) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"pdev is Null\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return ((0 as i32)) != 0;
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"Invalid WMI handle\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (((((!(wmi_service_enabled(wmi_handle, (((229 as i32)) as u32))))) && ((((mlme_is_wapi_sta_active(pdev)) as i32)) != 0))) && (((policy_mgr_get_connection_count((*(pm_ctx)).psoc)) > ((0 as u32))))) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 6408
unsafe extern "C" fn policy_mgr_is_concurrency_allowed_4_port(mut psoc: *mut wlan_objmgr_psoc, mut mode: u32, mut ch_freq: u32, mut pcl: policy_mgr_pcl_list) -> bool {
    let mut i: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut sap_cnt: u8 = 0 as u8;
    let mut go_cnt: u8 = 0 as u8;
    let mut ll_lt_sap_vdev_id: u8 = 0 as u8;
    let mut nan_cnt: u8 = (0 as u8);
    let mut count_sta: u8 = (0 as u8);
    ll_lt_sap_vdev_id = wlan_policy_mgr_get_ll_lt_sap_vdev_id(psoc);
    if ((((ll_lt_sap_vdev_id) as i32)) != ((255 as i32))) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"LL_LT_SAP vdev %d present avoid 4th port concurrency\0".as_ptr()) as *const u8), ((ll_lt_sap_vdev_id) as i32));
        return ((0 as i32)) != 0;
    }
    if ((((ch_freq) == ((0 as u32)))) && (((mode) == ((0 as u32))))) {
        return ((1 as i32)) != 0;
    }
    sap_cnt = ((policy_mgr_mode_specific_connection_count(psoc, (((1 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) as u8);
    go_cnt = ((policy_mgr_mode_specific_connection_count(psoc, (((3 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) as u8);
    if (((((wlan_nan_is_sta_sap_nan_allowed(psoc)) as i32)) != 0) || ((((wlan_nan_is_sta_p2p_ndp_supported(psoc)) as i32)) != 0)) {
        nan_cnt = ((policy_mgr_mode_specific_connection_count(psoc, (((5 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) as u8);
        count_sta = ((policy_mgr_mode_specific_connection_count(psoc, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) as u8);
        { let __old = go_cnt; let __nv = __old.wrapping_add(((policy_mgr_mode_specific_connection_count(psoc, (((2 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) as u8)); go_cnt = __nv; __nv };
    }
    if (((((((((sap_cnt) as i32)) != 0) || ((((go_cnt) as i32)) != 0))) || ((((nan_cnt) as i32)) != 0))) || ((((count_sta) as i32)) != 0)) {
        pm_ctx = policy_mgr_get_context(psoc);
        if (!(!(pm_ctx).is_null())) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: context is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_is_concurrency_allowed_4_port\0".as_ptr()) as *const u8));
            return ((0 as i32)) != 0;
        }
        if (!(policy_mgr_is_force_scc(psoc))) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: couldn't start 4th port for bad force scc cfg\0".as_ptr()) as *const u8), ((b"policy_mgr_is_concurrency_allowed_4_port\0".as_ptr()) as *const u8));
            return ((0 as i32)) != 0;
        }
        if (!(policy_mgr_is_dbs_enable(psoc))) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Couldn't start 4th port for bad cfg of dual mac\0".as_ptr()) as *const u8), ((b"policy_mgr_is_concurrency_allowed_4_port\0".as_ptr()) as *const u8));
            return ((0 as i32)) != 0;
        }
        if ((((((mode) == ((((5 as i32)) as u32)))) || (((mode) == ((((4 as i32)) as u32)))))) && ((((((wlan_nan_is_sta_sap_nan_allowed(psoc)) as i32)) != 0) || ((((wlan_nan_is_sta_p2p_ndp_supported(psoc)) as i32)) != 0)))) {
            return ((1 as i32)) != 0;
        }
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((pcl).pcl_len))) { break '__kf_loop_1; }
                if ((ch_freq) == ((*((((&raw mut (pcl).pcl_list)) as *mut u32)).wrapping_offset((i) as isize)))) {
                    return ((1 as i32)) != 0;
                }
            }
        }
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: 4th port failed on ch freq %d with mode %d\0".as_ptr()) as *const u8), ((b"policy_mgr_is_concurrency_allowed_4_port\0".as_ptr()) as *const u8), ch_freq, mode);
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 6493
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_allow_multiple_sta_connections(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"Invalid WMI handle\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (!(wmi_service_enabled(wmi_handle, (((170 as i32)) as u32)))) {
        __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"STA+STA is not supported\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 6512
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_6ghz_conc_mode_supported(mut psoc: *mut wlan_objmgr_psoc, mut mode: u32) -> bool {
    if ((((((((mode) == ((0 as u32)))) || (((mode) == ((((2 as i32)) as u32)))))) || (((mode) == ((((7 as i32)) as u32)))))) || ((((policy_mgr_is_beaconing_mode(mode)) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 6536
unsafe extern "C" fn policy_mgr_is_6g_channel_allowed(mut psoc: *mut wlan_objmgr_psoc, mut mode: u32, mut ch_freq: u32) -> bool {
    let mut conn_index: u32 = (0 as u32);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut conn: *mut policy_mgr_conc_connection_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_conc_connection_info);
    let mut is_dfs: bool = false;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_is_6g_channel_allowed\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (!(wlan_reg_is_6ghz_chan_freq(((ch_freq) as u16)))) {
        return ((1 as i32)) != 0;
    }
    if (!(policy_mgr_is_6ghz_conc_mode_supported(psoc, mode))) {
        __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"mode %d for 6ghz not supported\0".as_ptr()) as *const u8), mode);
        return ((0 as i32)) != 0;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        conn_index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }; }
            if !(((conn_index) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            conn = (((((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))) as *mut policy_mgr_conc_connection_info);
            if (!((*(conn)).in_use)) {
                continue '__kf_loop_1;
            }
            is_dfs = ((((((((*(conn)).ch_flagext) as i32)) & ((6 as i32)))) != 0) && ((((wlan_reg_is_5ghz_ch_freq((*(conn)).freq)) as i32)) != 0));
            if (((((((policy_mgr_is_beaconing_mode((*(conn)).mode)) as i32)) != 0) && ((((is_dfs) as i32)) != 0))) && (((((ch_freq) != ((*(conn)).freq))) && ((!(policy_mgr_are_sbs_chan(psoc, ch_freq, (*(conn)).freq))))))) {
                __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"don't allow MCC if SAP/GO on DFS channel\0".as_ptr()) as *const u8));
                qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
                return ((0 as i32)) != 0;
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return ((1 as i32)) != 0;
}

// source line 6583
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_restart_emlsr_opportunistic_timer(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut policy_mgr_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(policy_mgr_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid context\0".as_ptr()) as *const u8), ((b"policy_mgr_restart_emlsr_opportunistic_timer\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    qdf_mc_timer_stop((((&raw mut (*(policy_mgr_ctx)).emlsr_opportunistic_timer)) as *mut qdf_mc_timer_s));
    status = qdf_mc_timer_start((((&raw mut (*(policy_mgr_ctx)).emlsr_opportunistic_timer)) as *mut qdf_mc_timer_s), (((5000 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to start emlsr timer, %d\0".as_ptr()) as *const u8), ((b"policy_mgr_restart_emlsr_opportunistic_timer\0".as_ptr()) as *const u8), status);
        return status;
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"emlsr timer restarted\0".as_ptr()) as *const u8));
    return status;
}

// source line 6610
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_stop_emlsr_opportunistic_timer(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    let mut policy_mgr_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(policy_mgr_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid context\0".as_ptr()) as *const u8), ((b"policy_mgr_stop_emlsr_opportunistic_timer\0".as_ptr()) as *const u8));
        return status;
    }
    if (((((21 as i32)) as u32)) != (qdf_mc_timer_get_current_state((((&raw mut (*(policy_mgr_ctx)).emlsr_opportunistic_timer)) as *mut qdf_mc_timer_s)))) {
        return (0 as u32);
    }
    status = qdf_mc_timer_stop((((&raw mut (*(policy_mgr_ctx)).emlsr_opportunistic_timer)) as *mut qdf_mc_timer_s));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to stop emlsr timer, %d\0".as_ptr()) as *const u8), ((b"policy_mgr_stop_emlsr_opportunistic_timer\0".as_ptr()) as *const u8), status);
    } else {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"emlsr timer stopped\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 6636
unsafe extern "C" fn policy_mgr_is_acs_2ghz_only_sap(mut psoc: *mut wlan_objmgr_psoc, mut sap_vdev_id: u8) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut acs_band: u32 = (((4 as i32)) as u32);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_is_acs_2ghz_only_sap\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (((*(pm_ctx)).hdd_cbacks).wlan_get_sap_acs_band).is_some() {
        ((((*(pm_ctx)).hdd_cbacks).wlan_get_sap_acs_band).unwrap_unchecked())(psoc, sap_vdev_id, (((&raw mut (acs_band))) as *mut u32));
    }
    if ((((acs_band) == ((0 as u32)))) || (((acs_band) == ((((1 as i32)) as u32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 6660
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_vdev_is_force_inactive(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> bool {
    let mut force_inactive: bool = ((0 as i32)) != 0;
    let mut conn_index: u8 = 0 as u8;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_vdev_is_force_inactive\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        conn_index = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }; }
            if !(((((conn_index) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            if (((((((((*((((&raw mut (pm_disabled_ml_links))) as *mut policy_mgr_disabled_ml_link_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0) && (((((*((((&raw mut (pm_disabled_ml_links))) as *mut policy_mgr_disabled_ml_link_info)).wrapping_offset((conn_index) as isize))).mode) == ((0 as u32)))))) && (((((((*((((&raw mut (pm_disabled_ml_links))) as *mut policy_mgr_disabled_ml_link_info)).wrapping_offset((conn_index) as isize))).vdev_id) as i32)) == (((vdev_id) as i32))))) {
                force_inactive = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return force_inactive;
}

// source line 6700
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_legacy_conn_info(mut psoc: *mut wlan_objmgr_psoc, mut vdev_lst: *mut u8, mut freq_lst: *mut u32, mut mode_lst: *mut u32, mut lst_sz: u8) -> u8 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut conn_index: u8 = 0 as u8;
    let mut j: u8 = (0 as u8);
    let mut i: u8 = 0 as u8;
    let mut k: u8 = 0 as u8;
    let mut n: u8 = 0 as u8;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_id: u8 = 0 as u8;
    let mut has_priority: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_legacy_conn_info\0".as_ptr()) as *const u8));
        return (0 as u8);
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        conn_index = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }; }
            if !(((((conn_index) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
            if ((((j) as i32)) >= (((lst_sz) as i32))) {
                break '__kf_loop_1;
            }
            if (!(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use)) {
                continue '__kf_loop_1;
            }
            vdev_id = ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).vdev_id) as u8);
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*(pm_ctx)).psoc, vdev_id, (((24 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev for id %d\0".as_ptr()) as *const u8), ((b"policy_mgr_get_legacy_conn_info\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                continue '__kf_loop_1;
            }
            if (((((wlan_vdev_mlme_is_mlo_vdev(vdev)) as i32)) != 0) && (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode) == ((0 as u32))))) {
                wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
                continue '__kf_loop_1;
            }
            if ((((((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode) != ((0 as u32)))) && (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode) != ((((1 as i32)) as u32)))))) && (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode) != ((((2 as i32)) as u32)))))) && (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode) != ((((3 as i32)) as u32))))) {
                wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
                continue '__kf_loop_1;
            }
            if ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode) == ((0 as u32))) {
                (*((((&raw mut (has_priority))) as *mut u8)).wrapping_offset((j) as isize)) = (((4 as i32)) as u8);
            } else {
                if ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode) == ((((1 as i32)) as u32)))) && ((((policy_mgr_is_acs_2ghz_only_sap(psoc, vdev_id)) as i32)) != 0)) {
                    (*((((&raw mut (has_priority))) as *mut u8)).wrapping_offset((j) as isize)) = (((3 as i32)) as u8);
                } else {
                    if ((((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode) == ((((2 as i32)) as u32)))) || (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode) == ((((3 as i32)) as u32)))))) && ((((policy_mgr_is_vdev_high_tput_or_low_latency(psoc, vdev_id)) as i32)) != 0)) {
                        (*((((&raw mut (has_priority))) as *mut u8)).wrapping_offset((j) as isize)) = (((2 as i32)) as u8);
                    } else {
                        if ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode) == ((((1 as i32)) as u32))) {
                            (*((((&raw mut (has_priority))) as *mut u8)).wrapping_offset((j) as isize)) = (((1 as i32)) as u8);
                        } else {
                            (*((((&raw mut (has_priority))) as *mut u8)).wrapping_offset((j) as isize)) = (0 as u8);
                        }
                    }
                }
            }
            (*(vdev_lst).wrapping_offset((j) as isize)) = vdev_id;
            (*(freq_lst).wrapping_offset((j) as isize)) = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).freq;
            (*(mode_lst).wrapping_offset((j) as isize)) = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode;
            __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev %d freq %d mode %s pri %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(freq_lst).wrapping_offset((j) as isize)), device_mode_to_string((*(mode_lst).wrapping_offset((j) as isize))), (((*((((&raw mut (has_priority))) as *mut u8)).wrapping_offset((j) as isize))) as i32));
            { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
            wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
        }
    }
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((j) as i32)))) { break '__kf_loop_2; }
            let mut tmp_vdev_lst: u8 = 0 as u8;
            let mut tmp_freq_lst: u32 = 0 as u32;
            let mut tmp_mode_lst: u32 = 0 as u32;
            n = i;
            {
                k = ((((((i) as i32)).wrapping_add((1 as i32)))) as u8);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                    if !(((((k) as i32)) < (((j) as i32)))) { break '__kf_loop_3; }
                    if (((((*((((&raw mut (has_priority))) as *mut u8)).wrapping_offset((n) as isize))) as i32)) < ((((*((((&raw mut (has_priority))) as *mut u8)).wrapping_offset((k) as isize))) as i32))) {
                        n = k;
                    } else {
                        if (((((((*((((&raw mut (has_priority))) as *mut u8)).wrapping_offset((n) as isize))) as i32)) == ((((*((((&raw mut (has_priority))) as *mut u8)).wrapping_offset((k) as isize))) as i32)))) && ((((((*(vdev_lst).wrapping_offset((n) as isize))) as i32)) > ((((*(vdev_lst).wrapping_offset((k) as isize))) as i32))))) {
                            n = k;
                        }
                    }
                }
            }
            if ((((n) as i32)) == (((i) as i32))) {
                continue '__kf_loop_2;
            }
            tmp_vdev_lst = (*(vdev_lst).wrapping_offset((i) as isize));
            tmp_freq_lst = (*(freq_lst).wrapping_offset((i) as isize));
            tmp_mode_lst = (*(mode_lst).wrapping_offset((i) as isize));
            (*(vdev_lst).wrapping_offset((i) as isize)) = (*(vdev_lst).wrapping_offset((n) as isize));
            (*(freq_lst).wrapping_offset((i) as isize)) = (*(freq_lst).wrapping_offset((n) as isize));
            (*(mode_lst).wrapping_offset((i) as isize)) = (*(mode_lst).wrapping_offset((n) as isize));
            (*(vdev_lst).wrapping_offset((n) as isize)) = tmp_vdev_lst;
            (*(freq_lst).wrapping_offset((n) as isize)) = tmp_freq_lst;
            (*(mode_lst).wrapping_offset((n) as isize)) = tmp_mode_lst;
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return j;
}

// source line 6819
unsafe extern "C" fn policy_mgr_fill_ml_active_link_vdev_bitmap(mut req: *mut mlo_link_set_active_req, mut mlo_vdev_lst: *mut u8, mut num_mlo_vdev: u32) {
    let mut entry_idx: u32 = 0 as u32;
    let mut entry_offset: u32 = 0 as u32;
    let mut vdev_idx: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    {
        vdev_idx = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = vdev_idx; let __nv = (__old).wrapping_add(1); vdev_idx = __nv; __old }; }
            if !(((vdev_idx) < (num_mlo_vdev))) { break '__kf_loop_1; }
            vdev_id = (*(mlo_vdev_lst).wrapping_offset((vdev_idx) as isize));
            entry_idx = (({ let __a: i32 = ((vdev_id) as i32); let __b: i32 = (32 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
            entry_offset = (({ let __a: i32 = ((vdev_id) as i32); let __b: i32 = (32 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u32);
            if ((entry_idx) >= ((((2 as i32)) as u32))) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid entry_idx %d num_mlo_vdev %d vdev %d\0".as_ptr()) as *const u8), ((b"policy_mgr_fill_ml_active_link_vdev_bitmap\0".as_ptr()) as *const u8), entry_idx, num_mlo_vdev, ((vdev_id) as i32));
                continue '__kf_loop_1;
            }
            { let __lp = ((((((&raw mut ((*(req)).param).vdev_bitmap)) as *mut u32)).wrapping_offset((entry_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((entry_offset) as u32))) as u32))); *__lp = __nv; __nv };
            if ((((*(req)).param).num_vdev_bitmap) < (((entry_idx).wrapping_add((((1 as i32)) as u32))))) {
                ((*(req)).param).num_vdev_bitmap = ((entry_idx).wrapping_add((((1 as i32)) as u32)));
            }
        }
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"num_vdev_bitmap %d vdev_bitmap[0] = 0x%x, vdev_bitmap[1] = 0x%x\0".as_ptr()) as *const u8), ((*(req)).param).num_vdev_bitmap, (*((((&raw mut ((*(req)).param).vdev_bitmap)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut ((*(req)).param).vdev_bitmap)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
}

// source line 6847
unsafe extern "C" fn policy_mgr_fill_ml_inactive_link_vdev_bitmap(mut req: *mut mlo_link_set_active_req, mut mlo_inactive_vdev_lst: *mut u8, mut num_mlo_inactive_vdev: u32) {
    let mut entry_idx: u32 = 0 as u32;
    let mut entry_offset: u32 = 0 as u32;
    let mut vdev_idx: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    {
        vdev_idx = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = vdev_idx; let __nv = (__old).wrapping_add(1); vdev_idx = __nv; __old }; }
            if !(((vdev_idx) < (num_mlo_inactive_vdev))) { break '__kf_loop_1; }
            vdev_id = (*(mlo_inactive_vdev_lst).wrapping_offset((vdev_idx) as isize));
            entry_idx = (({ let __a: i32 = ((vdev_id) as i32); let __b: i32 = (32 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
            entry_offset = (({ let __a: i32 = ((vdev_id) as i32); let __b: i32 = (32 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u32);
            if ((entry_idx) >= ((((2 as i32)) as u32))) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid entry_idx %d num_mlo_vdev %d vdev %d\0".as_ptr()) as *const u8), ((b"policy_mgr_fill_ml_inactive_link_vdev_bitmap\0".as_ptr()) as *const u8), entry_idx, num_mlo_inactive_vdev, ((vdev_id) as i32));
                continue '__kf_loop_1;
            }
            { let __lp = ((((((&raw mut ((*(req)).param).inactive_vdev_bitmap)) as *mut u32)).wrapping_offset((entry_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((entry_offset) as u32))) as u32))); *__lp = __nv; __nv };
            if ((((*(req)).param).num_inactive_vdev_bitmap) < (((entry_idx).wrapping_add((((1 as i32)) as u32))))) {
                ((*(req)).param).num_inactive_vdev_bitmap = ((entry_idx).wrapping_add((((1 as i32)) as u32)));
            }
        }
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"num_vdev_bitmap %d inactive_vdev_bitmap[0] = 0x%x, inactive_vdev_bitmap[1] = 0x%x\0".as_ptr()) as *const u8), ((*(req)).param).num_inactive_vdev_bitmap, (*((((&raw mut ((*(req)).param).inactive_vdev_bitmap)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut ((*(req)).param).inactive_vdev_bitmap)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
}

// source line 6892
unsafe extern "C" fn policy_mgr_handle_ml_sta_link_state_allowed(mut psoc: *mut wlan_objmgr_psoc, mut reason: u32) -> u32 {
    let mut num_ml_sta: u8 = (0 as u8);
    let mut num_disabled_ml_sta: u8 = (0 as u8);
    let mut num_non_ml: u8 = (0 as u8);
    let mut ml_sta_vdev_lst: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut ml_freq_lst: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut ml_sta_is_not_connected: bool = ((0 as i32)) != 0;
    let mut ml_sta_is_link_removal: bool = ((0 as i32)) != 0;
    let mut i: u8 = 0 as u8;
    let mut status: u32 = (0 as u32);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_handle_ml_sta_link_state_allowed\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    policy_mgr_get_ml_sta_info(pm_ctx, (((&raw mut (num_ml_sta))) as *mut u8), (((&raw mut (num_disabled_ml_sta))) as *mut u8), (((&raw mut (ml_sta_vdev_lst))) as *mut u8), (((&raw mut (ml_freq_lst))) as *mut u32), (((&raw mut (num_non_ml))) as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
    if (((!((num_ml_sta) != 0))) || (((((num_ml_sta) as i32)) > ((4 as i32))))) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"ml sta num is %d\0".as_ptr()) as *const u8), ((num_ml_sta) as i32));
        return (((4 as i32)) as u32);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_ml_sta) as i32)))) { break '__kf_loop_1; }
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*(pm_ctx)).psoc, (*((((&raw mut (ml_sta_vdev_lst))) as *mut u8)).wrapping_offset((i) as isize)), (((24 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev for id %d\0".as_ptr()) as *const u8), ((b"policy_mgr_handle_ml_sta_link_state_allowed\0".as_ptr()) as *const u8), (((*((((&raw mut (ml_sta_vdev_lst))) as *mut u8)).wrapping_offset((i) as isize))) as i32));
                continue '__kf_loop_1;
            }
            if (!(wlan_cm_is_vdev_connected(vdev))) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"ml sta vdev %d is not connected state\0".as_ptr()) as *const u8), (((*((((&raw mut (ml_sta_vdev_lst))) as *mut u8)).wrapping_offset((i) as isize))) as i32));
                ml_sta_is_not_connected = ((1 as i32)) != 0;
            }
            if wlan_get_vdev_link_removed_flag_by_vdev_id(psoc, (*((((&raw mut (ml_sta_vdev_lst))) as *mut u8)).wrapping_offset((i) as isize))) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"ml sta vdev %d link removed\0".as_ptr()) as *const u8), (((*((((&raw mut (ml_sta_vdev_lst))) as *mut u8)).wrapping_offset((i) as isize))) as i32));
                ml_sta_is_link_removal = ((1 as i32)) != 0;
            }
            wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
        }
    }
    if ml_sta_is_not_connected {
        status = (((16 as i32)) as u32);
    } else {
        if ((reason) != ((((3 as i32)) as u32))) {
            if ml_sta_is_link_removal {
                status = (((16 as i32)) as u32);
            }
        }
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"set link reason %d status %d rm %d\0".as_ptr()) as *const u8), reason, status, ((ml_sta_is_link_removal) as i32));
    return status;
}

// source line 6967
unsafe extern "C" fn policy_mgr_validate_set_mlo_link_cb(mut psoc: *mut wlan_objmgr_psoc, mut param: *mut mlo_link_set_active_param) -> u32 {
    return policy_mgr_handle_ml_sta_link_state_allowed(psoc, (*(param)).reason);
}

// source line 6975
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_active_vdev_bitmap(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_active_vdev_bitmap\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"active link bitmap value: %d\0".as_ptr()) as *const u8), (*(pm_ctx)).active_vdev_bitmap);
    return (*(pm_ctx)).active_vdev_bitmap;
}

// source line 7012
unsafe extern "C" fn policy_mgr_mlo_sta_set_link_by_linkid(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut reason: u32, mut mode: u32, mut link_num: u8, mut num_mlo_vdev: u8, mut mlo_vdev_lst: *mut u8, mut num_mlo_inactive_vdev: u8, mut mlo_inactive_vdev_lst: *mut u8) -> u32 {
    let mut link_bitmap: u32 = (0 as u32);
    let mut link_bitmap2: u32 = (0 as u32);
    let mut assoc_bitmap: u32 = (0 as u32);
    let mut vdev_bitmap: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut vdev_bitmap2: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut i: u8 = 0 as u8;
    let mut idx: u8 = 0 as u8;
    let mut link_control_flags: u32 = (0 as u32);
    let mut vdev_per_bitmap: u8 = (((32 as u64)) as u8);
    qdf_mem_zero((((((&raw mut (vdev_bitmap))) as *mut u32)) as *mut core::ffi::c_void), (((8u64)) as u32));
    qdf_mem_zero((((((&raw mut (vdev_bitmap2))) as *mut u32)) as *mut core::ffi::c_void), (((8u64)) as u32));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_mlo_vdev) as i32)))) { break '__kf_loop_1; }
            idx = (({ let __a: i32 = (((*(mlo_vdev_lst).wrapping_offset((i) as isize))) as i32); let __b: i32 = ((vdev_per_bitmap) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u8);
            if ((((idx) as i32)) >= ((2 as i32))) {
                return (((4 as i32)) as u32);
            }
            { let __lp = ((((((&raw mut (vdev_bitmap))) as *mut u32)).wrapping_offset((idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << (({ let __a: i32 = (((*(mlo_vdev_lst).wrapping_offset((i) as isize))) as i32); let __b: i32 = ((vdev_per_bitmap) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u32))) as u32))); *__lp = __nv; __nv };
        }
    }
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_mlo_inactive_vdev) as i32)))) { break '__kf_loop_2; }
            idx = (({ let __a: i32 = (((*(mlo_inactive_vdev_lst).wrapping_offset((i) as isize))) as i32); let __b: i32 = ((vdev_per_bitmap) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u8);
            if ((((idx) as i32)) >= ((2 as i32))) {
                return (((4 as i32)) as u32);
            }
            { let __lp = ((((((&raw mut (vdev_bitmap2))) as *mut u32)).wrapping_offset((idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << (({ let __a: i32 = (((*(mlo_inactive_vdev_lst).wrapping_offset((i) as isize))) as i32); let __b: i32 = ((vdev_per_bitmap) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u32))) as u32))); *__lp = __nv; __nv };
        }
    }
    ml_nlink_convert_vdev_bitmap_to_linkid_bitmap(psoc, vdev, (((2 as i32)) as u32), (((&raw mut (vdev_bitmap))) as *mut u32), (((&raw mut (link_bitmap))) as *mut u32), (((&raw mut (assoc_bitmap))) as *mut u32));
    ml_nlink_convert_vdev_bitmap_to_linkid_bitmap(psoc, vdev, (((2 as i32)) as u32), (((&raw mut (vdev_bitmap2))) as *mut u32), (((&raw mut (link_bitmap2))) as *mut u32), (((&raw mut (assoc_bitmap))) as *mut u32));
    match ((mode) as i128) {
        1 => '__kf_sw_3: {
            link_control_flags = (((1 as i32)) as u32);
            break '__kf_sw_3;
        },
        2 => '__kf_sw_3: {
            if ((reason) != ((((3 as i32)) as u32))) {
                link_control_flags = (((2 as i32)) as u32);
            }
            break '__kf_sw_3;
        },
        6 => '__kf_sw_3: {
            if ((reason) != ((((3 as i32)) as u32))) {
                link_control_flags = (((3 as i32)) as u32);
            }
            break '__kf_sw_3;
        },
        3 => '__kf_sw_3: {
            link_control_flags = (((4 as i32)) as u32);
            break '__kf_sw_3;
        },
        4 => '__kf_sw_3: {
            link_control_flags = (((4 as i32)) as u32);
            break '__kf_sw_3;
        },
        5 => '__kf_sw_3: {
            link_control_flags = (0 as u32);
            break '__kf_sw_3;
        },
        _ => '__kf_sw_3: {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid force mode: %d\0".as_ptr()) as *const u8), ((b"policy_mgr_mlo_sta_set_link_by_linkid\0".as_ptr()) as *const u8), mode);
            return (((4 as i32)) as u32);
        },
    }
    return policy_mgr_mlo_sta_set_nlink(psoc, wlan_vdev_get_id(vdev), reason, mode, link_num, ((link_bitmap) as u16), ((link_bitmap2) as u16), link_control_flags);
}

// source line 7108
unsafe extern "C" fn policy_mgr_mlo_sta_set_link_ext(mut psoc: *mut wlan_objmgr_psoc, mut reason: u32, mut mode: u32, mut num_mlo_vdev: u8, mut mlo_vdev_lst: *mut u8, mut num_mlo_inactive_vdev: u8, mut mlo_inactive_vdev_lst: *mut u8) -> u32 {
    let mut req: *mut mlo_link_set_active_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_set_active_req);
    let mut status: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (!((num_mlo_vdev) != 0)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid 0 num_mlo_vdev\0".as_ptr()) as *const u8), ((b"policy_mgr_mlo_sta_set_link_ext\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_mlo_sta_set_link_ext\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    req = ((__qdf_mem_malloc((160u64), ((b"policy_mgr_mlo_sta_set_link_ext\0".as_ptr()) as *const u8), (((7131 as i32)) as u32))) as *mut mlo_link_set_active_req);
    if (!(!(req).is_null())) {
        return (((2 as i32)) as u32);
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (*(mlo_vdev_lst).wrapping_offset(((0 as i32)) as isize)), (((24 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d: invalid vdev\0".as_ptr()) as *const u8), ((b"policy_mgr_mlo_sta_set_link_ext\0".as_ptr()) as *const u8), (((*(mlo_vdev_lst).wrapping_offset(((0 as i32)) as isize))) as i32));
        __qdf_mem_free(((req) as *mut core::ffi::c_void));
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev %d: mode %d num_mlo_vdev %d reason %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), mode, ((num_mlo_vdev) as i32), reason);
    ((*(req)).ctx).vdev = vdev;
    ((*(req)).param).reason = reason;
    ((*(req)).param).force_mode = mode;
    ((*(req)).ctx).set_mlo_link_cb = Some(policy_mgr_handle_link_enable_disable_resp);
    ((*(req)).ctx).validate_set_mlo_link_cb = Some(policy_mgr_validate_set_mlo_link_cb);
    ((*(req)).ctx).cb_arg = ((req) as *mut core::ffi::c_void);
    policy_mgr_fill_ml_active_link_vdev_bitmap(req, mlo_vdev_lst, ((num_mlo_vdev) as u32));
    (*(pm_ctx)).active_vdev_bitmap = (*((((&raw mut ((*(req)).param).vdev_bitmap)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    (*(pm_ctx)).inactive_vdev_bitmap = (*((((&raw mut ((*(req)).param).vdev_bitmap)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
    if ((mode) == ((((6 as i32)) as u32))) {
        policy_mgr_fill_ml_inactive_link_vdev_bitmap(req, mlo_inactive_vdev_lst, ((num_mlo_inactive_vdev) as u32));
    }
    if ((((mode) == ((((3 as i32)) as u32)))) || (((mode) == ((((4 as i32)) as u32))))) {
        ((*(req)).param).num_link_entry = (((1 as i32)) as u32);
        ((*((((&raw mut ((*(req)).param).link_num)) as *mut mlo_link_num_param)).wrapping_offset(((0 as i32)) as isize))).num_of_link = ((((((num_mlo_vdev) as i32)).wrapping_sub((1 as i32)))) as u32);
    }
    if ml_is_nlink_service_supported(psoc) {
        status = policy_mgr_mlo_sta_set_link_by_linkid(psoc, vdev, reason, mode, ((((*((((&raw mut ((*(req)).param).link_num)) as *mut mlo_link_num_param)).wrapping_offset(((0 as i32)) as isize))).num_of_link) as u8), num_mlo_vdev, mlo_vdev_lst, num_mlo_inactive_vdev, mlo_inactive_vdev_lst);
        __qdf_mem_free(((req) as *mut core::ffi::c_void));
        wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
        if ((status) != ((((24 as i32)) as u32))) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: set_link_by_linkid status %d\0".as_ptr()) as *const u8), ((b"policy_mgr_mlo_sta_set_link_ext\0".as_ptr()) as *const u8), status);
            return status;
        }
        return (0 as u32);
    }
    policy_mgr_set_link_in_progress(pm_ctx, ((1 as i32)) != 0);
    status = mlo_ser_set_link_req(req);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d: Failed to set link mode %d num_mlo_vdev %d reason %d\0".as_ptr()) as *const u8), ((b"policy_mgr_mlo_sta_set_link_ext\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), mode, ((num_mlo_vdev) as i32), reason);
        __qdf_mem_free(((req) as *mut core::ffi::c_void));
        policy_mgr_set_link_in_progress(pm_ctx, ((0 as i32)) != 0);
    }
    wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
    return status;
}

// source line 7214
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_mlo_sta_set_link(mut psoc: *mut wlan_objmgr_psoc, mut reason: u32, mut mode: u32, mut num_mlo_vdev: u8, mut mlo_vdev_lst: *mut u8) -> u32 {
    return policy_mgr_mlo_sta_set_link_ext(psoc, reason, mode, num_mlo_vdev, mlo_vdev_lst, (0 as u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
}

// source line 7224
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_mlo_sta_set_nlink(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut reason: u32, mut mode: u32, mut link_num: u8, mut link_bitmap: u16, mut link_bitmap2: u16, mut link_control_flags: u32) -> u32 {
    let mut req: *mut mlo_link_set_active_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_set_active_req);
    let mut status: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_end: {
        status = (((16 as i32)) as u32);
        pm_ctx = policy_mgr_get_context(psoc);
        if (!(!(pm_ctx).is_null())) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_mlo_sta_set_nlink\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        req = ((__qdf_mem_malloc((160u64), ((b"policy_mgr_mlo_sta_set_nlink\0".as_ptr()) as *const u8), (((7244 as i32)) as u32))) as *mut mlo_link_set_active_req);
        if (!(!(req).is_null())) {
            return (((2 as i32)) as u32);
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((24 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev for id %d\0".as_ptr()) as *const u8), ((b"policy_mgr_mlo_sta_set_nlink\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            __qdf_mem_free(((req) as *mut core::ffi::c_void));
            return (((4 as i32)) as u32);
        }
        policy_mgr_set_link_in_progress(pm_ctx, ((1 as i32)) != 0);
        __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev %d: mode %d %s reason %d bitmap 0x%x 0x%x ctrl 0x%x\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), mode, force_mode_to_string(mode), reason, ((link_bitmap) as i32), ((link_bitmap2) as i32), link_control_flags);
        ((*(req)).ctx).vdev = vdev;
        ((*(req)).param).reason = reason;
        ((*(req)).param).force_mode = mode;
        ((*(req)).param).use_ieee_link_id = ((1 as i32)) != 0;
        (((*(req)).param).force_cmd).ieee_link_id_bitmap = link_bitmap;
        (((*(req)).param).force_cmd).ieee_link_id_bitmap2 = link_bitmap2;
        (((*(req)).param).force_cmd).link_num = link_num;
        policy_mgr_update_disallowed_mode_bitmap(psoc, vdev, req, link_control_flags);
        if (((link_control_flags) & ((((1 as i32)) as u32)))) != 0 {
            (((*(req)).param).control_flags).overwrite_force_active_bitmap = ((1 as i32)) != 0;
        }
        if (((link_control_flags) & ((((2 as i32)) as u32)))) != 0 {
            (((*(req)).param).control_flags).overwrite_force_inactive_bitmap = ((1 as i32)) != 0;
        }
        if (((link_control_flags) & ((((4 as i32)) as u32)))) != 0 {
            (((*(req)).param).control_flags).dynamic_force_link_num = ((1 as i32)) != 0;
        }
        if (((link_control_flags) & ((((8 as i32)) as u32)))) != 0 {
            (((*(req)).param).control_flags).post_re_evaluate = ((1 as i32)) != 0;
            (((*(req)).param).control_flags).post_re_evaluate_loops = ((((((link_control_flags) >> (((30 as i32)) as u32))) & ((((3 as i32)) as u32)))) as u8);
        }
        if (((link_control_flags) & ((((64 as i32)) as u32)))) != 0 {
            (((*(req)).param).control_flags).dont_reschedule_workqueue = ((1 as i32)) != 0;
        }
        status = wlan_vdev_get_bss_peer_mld_mac(vdev, (((&raw mut (((*(req)).param).force_cmd).ap_mld_mac_addr)) as *mut qdf_mac_addr));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fail to get ap mld addr for vdev %d\0".as_ptr()) as *const u8), ((b"policy_mgr_mlo_sta_set_nlink\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
            break '__lbl_end;
        }
        if qdf_is_macaddr_zero((((((&raw mut (((*(req)).param).force_cmd).ap_mld_mac_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get ap zero mld addr for vdev %d\0".as_ptr()) as *const u8), ((b"policy_mgr_mlo_sta_set_nlink\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
            break '__lbl_end;
        }
        ((*(req)).ctx).set_mlo_link_cb = Some(policy_mgr_handle_link_enable_disable_resp);
        ((*(req)).ctx).validate_set_mlo_link_cb = Some(policy_mgr_validate_set_mlo_link_cb);
        ((*(req)).ctx).cb_arg = ((req) as *mut core::ffi::c_void);
        status = mlo_ser_set_link_req(req);
    } // label: end
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d: Failed to set link mode %d num_mlo_vdev %d reason %d\0".as_ptr()) as *const u8), ((b"policy_mgr_mlo_sta_set_nlink\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), mode, ((link_num) as i32), reason);
        __qdf_mem_free(((req) as *mut core::ffi::c_void));
        policy_mgr_set_link_in_progress(pm_ctx, ((0 as i32)) != 0);
    } else {
        status = (((24 as i32)) as u32);
    }
    wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
    return status;
    0 as u32
}

// source line 7329
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_conc_ext_flags(mut vdev: *mut wlan_objmgr_vdev, mut force_mlo: bool) -> u32 {
    let mut assoc_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut conc_ext_flags: conc_ext_flag = core::mem::zeroed::<conc_ext_flag>();
    (conc_ext_flags).value = (0 as u32);
    if (((!(!(vdev).is_null()))) || (((wlan_vdev_mlme_get_opmode(vdev)) != ((0 as u32))))) {
        return (conc_ext_flags).value;
    }
    if (((!(force_mlo))) && ((!(wlan_vdev_mlme_is_mlo_vdev(vdev))))) {
        return (conc_ext_flags).value;
    }
    conc_ext_flag::__bf_set_mlo((((&raw mut (conc_ext_flags))) as *mut conc_ext_flag), (((1 as i32)) as u32));
    if wlan_vdev_mlme_is_mlo_link_vdev(vdev) {
        assoc_vdev = ucfg_mlo_get_assoc_link_vdev(vdev);
        if ((!(assoc_vdev).is_null()) && ((((ucfg_cm_is_vdev_active(assoc_vdev)) as i32)) != 0)) {
            conc_ext_flag::__bf_set_mlo_link_assoc_connected((((&raw mut (conc_ext_flags))) as *mut conc_ext_flag), (((1 as i32)) as u32));
        }
    }
    return (conc_ext_flags).value;
}

// source line 7360
unsafe extern "C" fn policy_mgr_allow_sta_concurrency(mut psoc: *mut wlan_objmgr_psoc, mut freq: u32, mut ext_flags: u32) -> bool {
    let mut conn_index: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut is_mlo: bool = false;
    let mut mlo_sta_present: bool = false;
    let mut vdev_id: u8 = 0 as u8;
    let mut sta_cnt: u8 = 0 as u8;
    let mut mode: u32 = 0 as u32;
    let mut conc_ext_flags: conc_ext_flag = core::mem::zeroed::<conc_ext_flag>();
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                conn_index = (0 as u32);
                mlo_sta_present = ((0 as i32)) != 0;
                sta_cnt = (0 as u8);
                pm_ctx = policy_mgr_get_context(psoc);
                if (!(!(pm_ctx).is_null())) {
                    qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_allow_sta_concurrency\0".as_ptr()) as *const u8));
                    return ((0 as i32)) != 0;
                }
                (conc_ext_flags).value = ext_flags;
                qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
                conn_index = (0 as u32);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_0
            1 => {
                if (!(((conn_index) < ((((4 as i32)) as u32))))) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                mode = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode;
                if ((((mode) != ((0 as u32)))) || ((!(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use)))) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                vdev_id = ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).vdev_id) as u8);
                vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((24 as i32)) as u32));
                if (!(!(vdev).is_null())) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                is_mlo = wlan_vdev_mlme_is_mlo_vdev(vdev);
                if wlan_vdev_mlme_is_mlo_link_vdev(vdev) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                { let __old = sta_cnt; let __nv = (__old).wrapping_add(1); sta_cnt = __nv; __old };
                if (!(is_mlo)) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                mlo_sta_present = ((1 as i32)) != 0;
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: next
            2 => {
                wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_0
            3 => {
                { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old };
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_fend_0
            4 => {
                qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
                if (((((mlo_sta_present) as i32)) != 0) && ((((conc_ext_flag::__bf_get_mlo_link_assoc_connected((((&raw mut (conc_ext_flags))) as *const conc_ext_flag))) as i32)) != 0)) {
                    __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"Allow secondary MLO link\0".as_ptr()) as *const u8));
                    return ((1 as i32)) != 0;
                }
                if (((((sta_cnt) as i32)) != 0) && ((!(policy_mgr_allow_multiple_sta_connections(psoc))))) {
                    __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"Disallow Multiple STA connections\0".as_ptr()) as *const u8));
                    return ((0 as i32)) != 0;
                }
                if (((((conc_ext_flag::__bf_get_mlo((((&raw mut (conc_ext_flags))) as *const conc_ext_flag))) as i32)) != 0) && ((((mlo_sta_present) as i32)) != 0)) {
                    __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"Disallow ML STA when ML STA is present\0".as_ptr()) as *const u8));
                    return ((0 as i32)) != 0;
                }
                if ((((sta_cnt) as i32)) >= ((2 as i32))) {
                    __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"Disallow 3rd STA\0".as_ptr()) as *const u8));
                    return ((0 as i32)) != 0;
                }
                return ((1 as i32)) != 0;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    false
}

// source line 7441
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_mlo_sap_concurrency_allowed(mut psoc: *mut wlan_objmgr_psoc, mut is_new_vdev_mlo: bool, mut new_vdev_id: u8) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut conn_index: u32 = 0 as u32;
    let mut ret: bool = ((0 as i32)) != 0;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_id: u32 = 0 as u32;
    let mut mlo_sap_support_link_num: u8 = 0 as u8;
    let mut started_mlo_sap_vdev_num: u8 = (0 as u8);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_is_mlo_sap_concurrency_allowed\0".as_ptr()) as *const u8));
        return ret;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        conn_index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }; }
            if !(((conn_index) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if (((!(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use))) || (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode) != ((((1 as i32)) as u32))))) {
                continue '__kf_loop_1;
            }
            vdev_id = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).vdev_id;
            if ((vdev_id) == (((new_vdev_id) as u32))) {
                continue '__kf_loop_1;
            }
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, ((vdev_id) as u8), (((24 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev for vdev_id:%d is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_is_mlo_sap_concurrency_allowed\0".as_ptr()) as *const u8), vdev_id);
                qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
                return ret;
            }
            if wlan_vdev_mlme_is_mlo_vdev(vdev) {
                { let __old = started_mlo_sap_vdev_num; let __nv = (__old).wrapping_add(1); started_mlo_sap_vdev_num = __nv; __old };
            }
            wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    mlo_sap_support_link_num = wlan_mlme_get_mlo_sap_support_link(psoc);
    __qdf_trace_noop((((79 as i32)) as u32), ((b"is_new_vdev_mlo %u started_mlo_sap_vdev_num %u, mlo_sap_support_link_num %u\0".as_ptr()) as *const u8), ((is_new_vdev_mlo) as i32), ((started_mlo_sap_vdev_num) as i32), ((mlo_sap_support_link_num) as i32));
    if (((((is_new_vdev_mlo) as i32)) != 0) && (((((started_mlo_sap_vdev_num) as i32)) >= (((mlo_sap_support_link_num) as i32))))) {
        ret = ((0 as i32)) != 0;
    } else {
        ret = ((1 as i32)) != 0;
    }
    return ret;
}

// source line 7501
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_link_switch_notifier_cb(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_mlo_link_switch_req, mut notify_reason: u32) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = wlan_vdev_get_psoc(vdev);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut vdev_id: u8 = (*(req)).vdev_id;
    let mut curr_ieee_link_id: u8 = (*(req)).curr_ieee_link_id;
    let mut new_ieee_link_id: u8 = (*(req)).new_ieee_link_id;
    let mut new_primary_freq: u32 = (*(req)).new_primary_freq;
    let mut status: u32 = 0 as u32;
    let mut conc_ext_flags: conc_ext_flag = core::mem::zeroed::<conc_ext_flag>();
    let mut info: [policy_mgr_conc_connection_info; 4] = { let mut __init: [policy_mgr_conc_connection_info; 4] = core::mem::zeroed();
__init[0].mode = (0 as u32);
__init };
    let mut num_del: u8 = (0 as u8);
    let mut data: ml_nlink_change_event = core::mem::zeroed::<ml_nlink_change_event>();
    let mut dyn_inact_bmap: u16 = (0 as u16);
    let mut force_inact_bmap: u16 = (0 as u16);
    if ((notify_reason) > ((((1 as i32)) as u32))) {
        return (0 as u32);
    }
    if policy_mgr_is_chan_switch_in_progress(psoc) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"CSA is in progress for SAP/GO, reject the link switch\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_link_switch_notifier_cb\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"target link %d freq %d curr link %d notify reason %d link switch reason %d vdev %d\0".as_ptr()) as *const u8), ((new_ieee_link_id) as i32), new_primary_freq, ((curr_ieee_link_id) as i32), notify_reason, (*(req)).reason, ((vdev_id) as i32));
    qdf_mem_zero((((((&raw mut (data))) as *mut ml_nlink_change_event)) as *mut core::ffi::c_void), (((24u64)) as u32));
    (((data).evt).link_switch).curr_ieee_link_id = curr_ieee_link_id;
    (((data).evt).link_switch).new_ieee_link_id = new_ieee_link_id;
    (((data).evt).link_switch).new_primary_freq = new_primary_freq;
    (((data).evt).link_switch).reason = (*(req)).reason;
    status = ml_nlink_conn_change_notify(psoc, vdev_id, (0 as u32), (((&raw mut (data))) as *mut ml_nlink_change_event));
    if (((0 as u32)) != (status)) {
        return status;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    policy_mgr_store_and_del_conn_info_by_vdev_id(psoc, ((vdev_id) as u32), (((&raw mut (info))) as *mut policy_mgr_conc_connection_info), (((&raw mut (num_del))) as *mut u8));
    if (((!((num_del) != 0))) && ((!(policy_mgr_is_hw_dbs_capable(psoc))))) {
        vdev_id = ucfg_mlo_get_active_vdev_id(vdev);
        policy_mgr_store_and_del_conn_info_by_vdev_id(psoc, ((vdev_id) as u32), (((&raw mut (info))) as *mut policy_mgr_conc_connection_info), (((&raw mut (num_del))) as *mut u8));
    }
    (conc_ext_flags).value = policy_mgr_get_conc_ext_flags(vdev, ((1 as i32)) != 0);
    ml_nlink_get_dynamic_inactive_links(psoc, vdev, (((&raw mut (dyn_inact_bmap))) as *mut u16), (((&raw mut (force_inact_bmap))) as *mut u16));
    if (((!((((((dyn_inact_bmap) as u64)) & ((((1 as u64)) << ((((new_ieee_link_id) as i32)) as u32))))) != 0))) && ((!(policy_mgr_is_concurrency_allowed(psoc, (0 as u32), new_primary_freq, (((3 as i32)) as u32), (conc_ext_flags).value, (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_pcl_list)))))) {
        status = (((4 as i32)) as u32);
        __qdf_trace_noop((((79 as i32)) as u32), ((b"target link %d freq %d not allowed by conc rule\0".as_ptr()) as *const u8), ((new_ieee_link_id) as i32), new_primary_freq);
    }
    if ((((num_del) as i32)) > ((0 as i32))) {
        policy_mgr_restore_deleted_conn_info(psoc, (((&raw mut (info))) as *mut policy_mgr_conc_connection_info), num_del);
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return status;
}

// source line 7594
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_non_ml_sta_present(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut conn_index: u32 = (0 as u32);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut non_ml_sta_present: bool = ((0 as i32)) != 0;
    let mut vdev_id: u8 = 0 as u8;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_is_non_ml_sta_present\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        conn_index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }; }
            if !(((conn_index) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode) != ((0 as u32)))) || ((!(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use)))) {
                continue '__kf_loop_1;
            }
            vdev_id = ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).vdev_id) as u8);
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((24 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                continue '__kf_loop_1;
            }
            if (!(wlan_vdev_mlme_is_mlo_vdev(vdev))) {
                non_ml_sta_present = ((1 as i32)) != 0;
                wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
                break '__kf_loop_1;
            }
            wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return non_ml_sta_present;
}

// source line 7635
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_mlo_sta_present(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut conn_index: u32 = (0 as u32);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlo_sta_present: bool = ((0 as i32)) != 0;
    let mut vdev_id: u8 = 0 as u8;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_is_mlo_sta_present\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        conn_index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }; }
            if !(((((conn_index) < ((((4 as i32)) as u32)))) && ((!(mlo_sta_present))))) { break '__kf_loop_1; }
            if ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode) != ((0 as u32)))) || ((!(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use)))) {
                continue '__kf_loop_1;
            }
            vdev_id = ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).vdev_id) as u8);
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((24 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                continue '__kf_loop_1;
            }
            mlo_sta_present = wlan_vdev_mlme_is_mlo_vdev(vdev);
            wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return mlo_sta_present;
}

// source line 7671
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_mlo_in_mode_sbs(mut psoc: *mut wlan_objmgr_psoc, mut mode: u32, mut mlo_vdev_lst: *mut u8, mut num_mlo: *mut u8) -> bool {
    let mut mode_num: u32 = (0 as u32);
    let mut i: u8 = 0 as u8;
    let mut mlo_idx: u8 = (0 as u8);
    let mut temp_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlo_freq_list: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut vdev_id_list: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut is_sbs_link: bool = ((1 as i32)) != 0;
    mode_num = policy_mgr_get_mode_specific_conn_info(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (((&raw mut (vdev_id_list))) as *mut u8), mode);
    if (((!((mode_num) != 0))) || (((mode_num) < ((((2 as i32)) as u32))))) {
        return ((0 as i32)) != 0;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (mode_num))) { break '__kf_loop_1; }
            temp_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (*((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset((i) as isize)), (((24 as i32)) as u32));
            if (!(!(temp_vdev).is_null())) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev for id %d\0".as_ptr()) as *const u8), ((b"policy_mgr_is_mlo_in_mode_sbs\0".as_ptr()) as *const u8), (((*((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset((i) as isize))) as i32));
                return ((0 as i32)) != 0;
            }
            if wlan_vdev_mlme_is_mlo_vdev(temp_vdev) {
                if !(mlo_vdev_lst).is_null() {
                    (*(mlo_vdev_lst).wrapping_offset((mlo_idx) as isize)) = (*((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset((i) as isize));
                }
                (*((((&raw mut (mlo_freq_list))) as *mut u32)).wrapping_offset((mlo_idx) as isize)) = wlan_get_operation_chan_freq(temp_vdev);
                if wlan_reg_is_24ghz_ch_freq((*((((&raw mut (mlo_freq_list))) as *mut u32)).wrapping_offset((mlo_idx) as isize))) {
                    is_sbs_link = ((0 as i32)) != 0;
                }
                { let __old = mlo_idx; let __nv = (__old).wrapping_add(1); mlo_idx = __nv; __old };
            }
            wlan_objmgr_vdev_release_ref(temp_vdev, (((24 as i32)) as u32));
        }
    }
    if !(num_mlo).is_null() {
        (*(num_mlo)) = mlo_idx;
    }
    if ((((mlo_idx) as i32)) < ((2 as i32))) {
        is_sbs_link = ((0 as i32)) != 0;
    }
    if (((((is_sbs_link) as i32)) != 0) && ((!(policy_mgr_are_sbs_chan(psoc, (*((((&raw mut (mlo_freq_list))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (mlo_freq_list))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))))))) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"Freq %d and %d are not SBS, set SBS false\0".as_ptr()) as *const u8), (*((((&raw mut (mlo_freq_list))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (mlo_freq_list))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
        is_sbs_link = ((0 as i32)) != 0;
    }
    return is_sbs_link;
}

// source line 7725
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_mlo_in_mode_dbs(mut psoc: *mut wlan_objmgr_psoc, mut mode: u32, mut mlo_vdev_lst: *mut u8, mut num_mlo: *mut u8) -> bool {
    let mut mode_num: u32 = (0 as u32);
    let mut i: u8 = 0 as u8;
    let mut mlo_idx: u8 = (0 as u8);
    let mut temp_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_id_list: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut has_2g_link: bool = ((0 as i32)) != 0;
    let mut has_5g_link: bool = ((0 as i32)) != 0;
    let mut mlo_freq: u32 = 0 as u32;
    mode_num = policy_mgr_get_mode_specific_conn_info(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (((&raw mut (vdev_id_list))) as *mut u8), mode);
    if (((!((mode_num) != 0))) || (((mode_num) < ((((2 as i32)) as u32))))) {
        return ((0 as i32)) != 0;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (mode_num))) { break '__kf_loop_1; }
            temp_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (*((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset((i) as isize)), (((24 as i32)) as u32));
            if (!(!(temp_vdev).is_null())) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev for id %d\0".as_ptr()) as *const u8), ((b"policy_mgr_is_mlo_in_mode_dbs\0".as_ptr()) as *const u8), (((*((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset((i) as isize))) as i32));
                return ((0 as i32)) != 0;
            }
            if wlan_vdev_mlme_is_mlo_vdev(temp_vdev) {
                if !(mlo_vdev_lst).is_null() {
                    (*(mlo_vdev_lst).wrapping_offset((mlo_idx) as isize)) = (*((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset((i) as isize));
                }
                mlo_freq = wlan_get_operation_chan_freq(temp_vdev);
                if wlan_reg_is_24ghz_ch_freq(mlo_freq) {
                    has_2g_link = ((1 as i32)) != 0;
                } else {
                    has_5g_link = ((1 as i32)) != 0;
                }
                { let __old = mlo_idx; let __nv = (__old).wrapping_add(1); mlo_idx = __nv; __old };
            }
            wlan_objmgr_vdev_release_ref(temp_vdev, (((24 as i32)) as u32));
        }
    }
    if !(num_mlo).is_null() {
        (*(num_mlo)) = mlo_idx;
    }
    return (((((has_2g_link) as i32)) != 0) && ((((has_5g_link) as i32)) != 0));
}

// source line 7773
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_curr_hwmode_emlsr(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut hw_mode: policy_mgr_hw_mode_params = core::mem::zeroed::<policy_mgr_hw_mode_params>();
    if (!(policy_mgr_is_hw_emlsr_capable(psoc))) {
        return ((0 as i32)) != 0;
    }
    if (((0 as u32)) != (policy_mgr_get_current_hw_mode(psoc, (((&raw mut (hw_mode))) as *mut policy_mgr_hw_mode_params)))) {
        return ((0 as i32)) != 0;
    }
    if (!(((hw_mode).emlsr_cap) != 0)) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 7790
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_mlo_in_mode_emlsr(mut psoc: *mut wlan_objmgr_psoc, mut mlo_vdev_lst: *mut u8, mut num_mlo: *mut u8) -> bool {
    let mut emlsr_connection: bool = false;
    let mut mode_num: u32 = 0 as u32;
    let mut i: u8 = 0 as u8;
    let mut mlo_idx: u8 = 0 as u8;
    let mut temp_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_id_list: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    '__lbl_end: {
        emlsr_connection = ((0 as i32)) != 0;
        mode_num = (0 as u32);
        mlo_idx = (0 as u8);
        vdev_id_list = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        pm_ctx = policy_mgr_get_context(psoc);
        if (!(!(pm_ctx).is_null())) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_is_mlo_in_mode_emlsr\0".as_ptr()) as *const u8));
            return ((0 as i32)) != 0;
        }
        mode_num = policy_mgr_get_mode_specific_conn_info(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (((&raw mut (vdev_id_list))) as *mut u8), (0 as u32));
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (mode_num))) { break '__kf_loop_1; }
                temp_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (*((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset((i) as isize)), (((24 as i32)) as u32));
                if (!(!(temp_vdev).is_null())) {
                    qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev for id %d\0".as_ptr()) as *const u8), ((b"policy_mgr_is_mlo_in_mode_emlsr\0".as_ptr()) as *const u8), (((*((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset((i) as isize))) as i32));
                    break '__lbl_end;
                }
                if wlan_vdev_mlme_is_mlo_vdev(temp_vdev) {
                    if !(mlo_vdev_lst).is_null() {
                        (*(mlo_vdev_lst).wrapping_offset((mlo_idx) as isize)) = (*((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset((i) as isize));
                    }
                    { let __old = mlo_idx; let __nv = (__old).wrapping_add(1); mlo_idx = __nv; __old };
                }
                if (wlan_vdev_mlme_cap_get(temp_vdev, (((1024 as i32)) as u32))) != 0 {
                    emlsr_connection = ((1 as i32)) != 0;
                }
                wlan_objmgr_vdev_release_ref(temp_vdev, (((24 as i32)) as u32));
            }
        }
        qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
        {
            i = (0 as u8);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_2; }
                if (!(((*((((&raw mut (pm_disabled_ml_links))) as *mut policy_mgr_disabled_ml_link_info)).wrapping_offset((i) as isize))).in_use)) {
                    continue '__kf_loop_2;
                }
                if ((((*((((&raw mut (pm_disabled_ml_links))) as *mut policy_mgr_disabled_ml_link_info)).wrapping_offset((i) as isize))).mode) != ((0 as u32))) {
                    continue '__kf_loop_2;
                }
                temp_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, ((*((((&raw mut (pm_disabled_ml_links))) as *mut policy_mgr_disabled_ml_link_info)).wrapping_offset((i) as isize))).vdev_id, (((24 as i32)) as u32));
                if (!(!(temp_vdev).is_null())) {
                    qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid inactive vdev for id %d\0".as_ptr()) as *const u8), ((b"policy_mgr_is_mlo_in_mode_emlsr\0".as_ptr()) as *const u8), ((((*((((&raw mut (pm_disabled_ml_links))) as *mut policy_mgr_disabled_ml_link_info)).wrapping_offset((i) as isize))).vdev_id) as i32));
                    continue '__kf_loop_2;
                }
                if (wlan_vdev_mlme_cap_get(temp_vdev, (((1024 as i32)) as u32))) != 0 {
                    emlsr_connection = ((1 as i32)) != 0;
                }
                wlan_objmgr_vdev_release_ref(temp_vdev, (((24 as i32)) as u32));
            }
        }
        qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    } // label: end
    if !(num_mlo).is_null() {
        (*(num_mlo)) = mlo_idx;
    }
    return emlsr_connection;
    false
}

// source line 7859
unsafe extern "C" fn policy_mgr_restore_no_force(mut psoc: *mut wlan_objmgr_psoc, mut num_mlo: u8, mut mlo_vdev_lst: *mut u8, mut conc_con_coming_up: bool) {
    let mut force_cmd: ml_link_force_state = { let mut __init: ml_link_force_state = core::mem::zeroed();
__init.force_active_bitmap = (0 as u16);
__init };
    let mut status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if ((((num_mlo) as i32)) < ((1 as i32))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid num_mlo %d\0".as_ptr()) as *const u8), ((b"policy_mgr_restore_no_force\0".as_ptr()) as *const u8), ((num_mlo) as i32));
        return;
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (*(mlo_vdev_lst).wrapping_offset(((0 as i32)) as isize)), (((24 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev for id %d\0".as_ptr()) as *const u8), ((b"policy_mgr_restore_no_force\0".as_ptr()) as *const u8), (((*(mlo_vdev_lst).wrapping_offset(((0 as i32)) as isize))) as i32));
        return;
    }
    ml_nlink_get_curr_force_state(psoc, vdev, (((&raw mut (force_cmd))) as *mut ml_link_force_state));
    if (((!(conc_con_coming_up))) || (((((force_cmd).force_active_bitmap) as i32)) != 0)) {
        if ml_is_nlink_service_supported(psoc) {
            status = policy_mgr_mlo_sta_set_nlink(psoc, (*(mlo_vdev_lst).wrapping_offset(((0 as i32)) as isize)), (((2 as i32)) as u32), (((5 as i32)) as u32), (0 as u8), (0 as u16), (0 as u16), (0 as u32));
        } else {
            status = policy_mgr_mlo_sta_set_link(psoc, (((2 as i32)) as u32), (((5 as i32)) as u32), num_mlo, mlo_vdev_lst);
        }
        if ((((((force_cmd).force_active_bitmap) as i32)) != 0) && ((((conc_con_coming_up) as i32)) != 0)) {
            if ((status) == ((((24 as i32)) as u32))) {
                policy_mgr_wait_for_set_link_update(psoc);
            } else {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: status %d\0".as_ptr()) as *const u8), ((b"policy_mgr_restore_no_force\0".as_ptr()) as *const u8), status);
            }
            ml_nlink_get_curr_force_state(psoc, vdev, (((&raw mut (force_cmd))) as *mut ml_link_force_state));
            __qdf_trace_noop((((143 as i32)) as u32), ((b"inactive 0x%x active 0x%x inact num %d 0x%x act num %d 0x%x dyn 0x%x\0".as_ptr()) as *const u8), (((*((((&raw mut (force_cmd))) as *mut ml_link_force_state))).force_inactive_bitmap) as i32), (((*((((&raw mut (force_cmd))) as *mut ml_link_force_state))).force_active_bitmap) as i32), (((*((((&raw mut (force_cmd))) as *mut ml_link_force_state))).force_inactive_num) as i32), (((*((((&raw mut (force_cmd))) as *mut ml_link_force_state))).force_inactive_num_bitmap) as i32), (((*((((&raw mut (force_cmd))) as *mut ml_link_force_state))).force_active_num) as i32), (((*((((&raw mut (force_cmd))) as *mut ml_link_force_state))).force_active_num_bitmap) as i32), (((*((((&raw mut (force_cmd))) as *mut ml_link_force_state))).curr_dynamic_inactive_bitmap) as i32));
        }
    }
    wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
}

// source line 7917
unsafe extern "C" fn policy_mgr_update_emlsr_inactive_request(mut psoc: *mut wlan_objmgr_psoc, mut num_mlo: u8, mut mlo_vdev_lst: *mut u8, mut clr: bool) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut req: set_link_req = core::mem::zeroed::<set_link_req>();
    qdf_mem_zero((((((&raw mut (req))) as *mut set_link_req)) as *mut core::ffi::c_void), (((20u64)) as u32));
    if (!(clr)) {
        (req).mode = (((4 as i32)) as u32);
        (req).reason = (((1 as i32)) as u32);
        (req).force_inactive_num = ((((((num_mlo) as i32)).wrapping_sub((1 as i32)))) as u8);
        (req).force_inactive_num_bitmap = ((ml_nlink_convert_vdev_ids_to_link_bitmap(psoc, mlo_vdev_lst, num_mlo)) as u16);
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (*(mlo_vdev_lst).wrapping_offset(((0 as i32)) as isize)), (((24 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev not found for vdev_id %d \0".as_ptr()) as *const u8), ((b"policy_mgr_update_emlsr_inactive_request\0".as_ptr()) as *const u8), (((*(mlo_vdev_lst).wrapping_offset(((0 as i32)) as isize))) as i32));
        return;
    }
    ml_nlink_update_force_link_request(psoc, vdev, (((&raw mut (req))) as *mut set_link_req), (0 as u32));
    wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
}

// source line 7950
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_handle_emlsr_sta_concurrency(mut psoc: *mut wlan_objmgr_psoc, mut conc_con_coming_up: bool, mut emlsr_sta_coming_up: bool) {
    let mut num_mlo: u8 = (0 as u8);
    let mut mlo_vdev_lst: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut is_mlo_emlsr: bool = ((0 as i32)) != 0;
    let mut num_disabled_ml_sta: u8 = (0 as u8);
    let mut ml_freq_lst: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_handle_emlsr_sta_concurrency\0".as_ptr()) as *const u8));
        return;
    }
    is_mlo_emlsr = policy_mgr_is_mlo_in_mode_emlsr(psoc, (((&raw mut (mlo_vdev_lst))) as *mut u8), (((&raw mut (num_mlo))) as *mut u8));
    __qdf_trace_noop((((79 as i32)) as u32), ((b"num_mlo %d is_mlo_emlsr %d conc_con_coming_up: %d\0".as_ptr()) as *const u8), ((num_mlo) as i32), ((is_mlo_emlsr) as i32), ((conc_con_coming_up) as i32));
    if (!(is_mlo_emlsr)) {
        return;
    }
    if ((((num_mlo) as i32)) < ((2 as i32))) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"conc_con_coming_up %d num mlo sta links %d\0".as_ptr()) as *const u8), ((conc_con_coming_up) as i32), ((num_mlo) as i32));
        policy_mgr_get_ml_sta_info(pm_ctx, (((&raw mut (num_mlo))) as *mut u8), (((&raw mut (num_disabled_ml_sta))) as *mut u8), (((&raw mut (mlo_vdev_lst))) as *mut u8), (((&raw mut (ml_freq_lst))) as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
        if ((((policy_mgr_get_connection_count(psoc)) != ((((1 as i32)) as u32)))) || ((!((num_disabled_ml_sta) != 0)))) {
            return;
        }
    }
    if (((((conc_con_coming_up) as i32)) != 0) || ((((((emlsr_sta_coming_up) as i32)) != 0) && (((policy_mgr_get_connection_count(psoc)) > ((((2 as i32)) as u32))))))) {
        if conc_con_coming_up {
            policy_mgr_restore_no_force(psoc, num_mlo, (((&raw mut (mlo_vdev_lst))) as *mut u8), conc_con_coming_up);
        }
        policy_mgr_update_emlsr_inactive_request(psoc, num_mlo, (((&raw mut (mlo_vdev_lst))) as *mut u8), ((0 as i32)) != 0);
        policy_mgr_mlo_sta_set_link(psoc, (((1 as i32)) as u32), (((4 as i32)) as u32), num_mlo, (((&raw mut (mlo_vdev_lst))) as *mut u8));
        return;
    }
    if (((!(conc_con_coming_up))) && ((((emlsr_sta_coming_up) as i32)) != 0)) {
        policy_mgr_update_emlsr_inactive_request(psoc, num_mlo, (((&raw mut (mlo_vdev_lst))) as *mut u8), ((1 as i32)) != 0);
        policy_mgr_restore_no_force(psoc, num_mlo, (((&raw mut (mlo_vdev_lst))) as *mut u8), conc_con_coming_up);
    }
}

// source line 8037
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_emlsr_sta_concurrency_present(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut num_mlo: u8 = (0 as u8);
    if (((((policy_mgr_is_mlo_in_mode_emlsr(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (((&raw mut (num_mlo))) as *mut u8))) as i32)) != 0) && (((((num_mlo) as u32)) < (policy_mgr_get_connection_count(psoc))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 8049
unsafe extern "C" fn policy_mgr_get_affected_links_for_sta_sta(mut psoc: *mut wlan_objmgr_psoc, mut num_ml: u8, mut freq_list: *mut u32, mut vdev_id_list: *mut u8, mut ml_vdev_lst: *mut u8, mut ml_idx: *mut u8, mut freq: u32) -> u8 {
    let mut i: u8 = 0 as u8;
    let mut same_band_sta_allowed: bool = false;
    '__lbl_check_dbs_ml: {
        i = (0 as u8);
        if wlan_reg_is_24ghz_ch_freq(freq) {
            '__kf_loop_1: while ((((i) as i32)) < (((num_ml) as i32))) {
                if wlan_reg_is_24ghz_ch_freq((*(freq_list).wrapping_offset(((*(ml_idx).wrapping_offset((i) as isize))) as isize))) {
                    (*(ml_vdev_lst).wrapping_offset(((0 as i32)) as isize)) = (*(vdev_id_list).wrapping_offset(((*(ml_idx).wrapping_offset((i) as isize))) as isize));
                    return (((1 as i32)) as u8);
                }
                (*(ml_vdev_lst).wrapping_offset((i) as isize)) = (*(vdev_id_list).wrapping_offset(((*(ml_idx).wrapping_offset((i) as isize))) as isize));
                { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
            }
            return i;
        }
        i = (0 as u8);
        '__kf_loop_2: while ((((((i) as i32)) < (((num_ml) as i32)))) && ((!(wlan_reg_is_24ghz_ch_freq((*(freq_list).wrapping_offset(((*(ml_idx).wrapping_offset((i) as isize))) as isize))))))) {
            { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
        }
        same_band_sta_allowed = wlan_cm_same_band_sta_allowed(psoc);
        if ((((((i) as i32)) < (((num_ml) as i32)))) && ((!(same_band_sta_allowed)))) {
            break '__lbl_check_dbs_ml;
        }
        i = (0 as u8);
        '__kf_loop_3: while ((((((i) as i32)) < (((num_ml) as i32)))) && ((!(policy_mgr_are_sbs_chan(psoc, freq, (*(freq_list).wrapping_offset(((*(ml_idx).wrapping_offset((i) as isize))) as isize))))))) {
            { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
        }
        if ((((i) as i32)) < (((num_ml) as i32))) {
            i = (0 as u8);
            '__kf_loop_4: while ((((i) as i32)) < (((num_ml) as i32))) {
                if (!(policy_mgr_are_sbs_chan(psoc, freq, (*(freq_list).wrapping_offset(((*(ml_idx).wrapping_offset((i) as isize))) as isize))))) {
                    (*(ml_vdev_lst).wrapping_offset(((0 as i32)) as isize)) = (*(vdev_id_list).wrapping_offset(((*(ml_idx).wrapping_offset((i) as isize))) as isize));
                    return (((1 as i32)) as u8);
                }
                (*(ml_vdev_lst).wrapping_offset((i) as isize)) = (*(vdev_id_list).wrapping_offset(((*(ml_idx).wrapping_offset((i) as isize))) as isize));
                { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
            }
            return i;
        }
    } // label: check_dbs_ml
    i = (0 as u8);
    '__kf_loop_5: while ((((i) as i32)) < (((num_ml) as i32))) {
        if (!(wlan_reg_is_24ghz_ch_freq((*(freq_list).wrapping_offset(((*(ml_idx).wrapping_offset((i) as isize))) as isize))))) {
            (*(ml_vdev_lst).wrapping_offset(((0 as i32)) as isize)) = (*(vdev_id_list).wrapping_offset(((*(ml_idx).wrapping_offset((i) as isize))) as isize));
            return (((1 as i32)) as u8);
        }
        (*(ml_vdev_lst).wrapping_offset((i) as isize)) = (*(vdev_id_list).wrapping_offset(((*(ml_idx).wrapping_offset((i) as isize))) as isize));
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
    }
    return i;
    0 as u8
}

// source line 8166
unsafe extern "C" fn policy_mgr_get_concurrent_num_links(mut vdev: *mut wlan_objmgr_vdev, mut num_ml: u8, mut freq_list: *mut u32, mut vdev_id_list: *mut u8, mut ml_vdev_lst: *mut u8, mut ml_idx: *mut u8, mut freq: u32) -> u8 {
    let mut i: u8 = (0 as u8);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        return (0 as u8);
    }
    '__kf_loop_1: while ((((((i) as i32)) < (((num_ml) as i32)))) && ((((*(freq_list).wrapping_offset(((*(ml_idx).wrapping_offset((i) as isize))) as isize))) != (freq)))) {
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
    }
    if ((((i) as i32)) < (((num_ml) as i32))) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev %d: ML vdev %d lead to SCC, STA freq %d ML freq %d, no need to disable link\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), (((*(vdev_id_list).wrapping_offset(((*(ml_idx).wrapping_offset((i) as isize))) as isize))) as i32), freq, (*(freq_list).wrapping_offset(((*(ml_idx).wrapping_offset((i) as isize))) as isize)));
        return (0 as u8);
    }
    return policy_mgr_get_affected_links_for_sta_sta(psoc, num_ml, freq_list, vdev_id_list, ml_vdev_lst, ml_idx, freq);
}

// source line 8199
unsafe extern "C" fn policy_mgr_ml_sta_concurrency_on_connect(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut num_ml: u8, mut ml_idx: *mut u8, mut num_non_ml: u8, mut non_ml_idx: *mut u8, mut freq_list: *mut u32, mut vdev_id_list: *mut u8) {
    let mut freq: u32 = (0 as u32);
    let mut bss_chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    let mut ml_vdev_lst: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut affected_links: u8 = (0 as u8);
    let mut mode: u32 = (((3 as i32)) as u32);
    if (!((num_non_ml) != 0)) {
        return;
    }
    if wlan_vdev_mlme_is_mlo_vdev(vdev) {
        freq = (*(freq_list).wrapping_offset(((*(non_ml_idx).wrapping_offset(((0 as i32)) as isize))) as isize));
    } else {
        bss_chan = wlan_vdev_mlme_get_bss_chan(vdev);
        if !(bss_chan).is_null() {
            freq = (((*(bss_chan)).ch_freq) as u32);
        }
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev %d: Freq %d (non ML vdev id %d), is ML STA %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), freq, (((*(vdev_id_list).wrapping_offset(((*(non_ml_idx).wrapping_offset(((0 as i32)) as isize))) as isize))) as i32), ((wlan_vdev_mlme_is_mlo_vdev(vdev)) as i32));
    if (!((freq) != 0)) {
        return;
    }
    affected_links = policy_mgr_get_concurrent_num_links(vdev, num_ml, freq_list, vdev_id_list, (((&raw mut (ml_vdev_lst))) as *mut u8), ml_idx, freq);
    if (!((affected_links) != 0)) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev %d: no affected link found\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"affected link found: %u vdev_id: %u\0".as_ptr()) as *const u8), ((affected_links) as i32), (((*((((&raw mut (ml_vdev_lst))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32));
    if ((((((affected_links) as i32)) < (((num_ml) as i32)))) && (((((affected_links) as i32)) <= ((4 as i32))))) {
        if mlo_is_sta_inactivity_allowed_with_quiet(psoc, vdev_id_list, num_ml, ml_idx, affected_links, (((&raw mut (ml_vdev_lst))) as *mut u8)) {
            mode = (((2 as i32)) as u32);
        } else {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev %d: force inactivity is not allowed\0".as_ptr()) as *const u8), (((*((((&raw mut (ml_vdev_lst))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32));
            return;
        }
    }
    policy_mgr_mlo_sta_set_link(psoc, (((1 as i32)) as u32), mode, affected_links, (((&raw mut (ml_vdev_lst))) as *mut u8));
}

// source line 8272
unsafe extern "C" fn policy_mgr_handle_ml_sta_link_concurrency(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut num_ml: u8 = (0 as u8);
    let mut num_non_ml: u8 = (0 as u8);
    let mut next_idx: u8 = 0 as u8;
    let mut disabled_links: u8 = 0 as u8;
    let mut ml_idx: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut non_ml_idx: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut freq_list: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut vdev_id_list: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_handle_ml_sta_link_concurrency\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((wlan_vdev_mlme_get_opmode(vdev)) != ((0 as u32))) {
        return (((4 as i32)) as u32);
    }
    if (((policy_mgr_get_beaconing_mode_count(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) != 0) || ((policy_mgr_mode_specific_connection_count(psoc, (((2 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) != 0)) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"SAP/GO/CLI exist ignore this check\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    policy_mgr_get_ml_and_non_ml_sta_count(psoc, (((&raw mut (num_ml))) as *mut u8), (((&raw mut (ml_idx))) as *mut u8), (((&raw mut (num_non_ml))) as *mut u8), (((&raw mut (non_ml_idx))) as *mut u8), (((&raw mut (freq_list))) as *mut u32), (((&raw mut (vdev_id_list))) as *mut u8));
    if (((!((num_ml) != 0))) || ((!((num_non_ml) != 0)))) {
        return (((4 as i32)) as u32);
    }
    next_idx = ((((((num_ml) as i32)).wrapping_add(((num_non_ml) as i32)))) as u8);
    policy_mgr_get_disabled_ml_sta_idx(psoc, (((&raw mut (num_ml))) as *mut u8), (((&raw mut (ml_idx))) as *mut u8), (((&raw mut (freq_list))) as *mut u32), (((&raw mut (vdev_id_list))) as *mut u8), next_idx);
    disabled_links = ((((((num_ml) as i32)).wrapping_sub(((((next_idx) as i32)).wrapping_sub(((num_non_ml) as i32)))))) as u8);
    __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev %d: num_ml %d num_non_ml %d disabled_links: %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), ((num_ml) as i32), ((num_non_ml) as i32), ((disabled_links) as i32));
    if ((((((((num_ml) as i32)) < ((2 as i32)))) || (((((num_ml) as i32)) > ((4 as i32)))))) || (((((((num_ml) as i32)).wrapping_sub(((disabled_links) as i32)))) < ((2 as i32))))) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"ML STA is not up or not sufficient links to disable\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    policy_mgr_ml_sta_concurrency_on_connect(psoc, vdev, num_ml, (((&raw mut (ml_idx))) as *mut u8), num_non_ml, (((&raw mut (non_ml_idx))) as *mut u8), (((&raw mut (freq_list))) as *mut u32), (((&raw mut (vdev_id_list))) as *mut u8));
    return (0 as u32);
}

// source line 8340
unsafe extern "C" fn policy_mgr_is_mode_p2p_sap(mut mode: u32) -> bool {
    return (((((policy_mgr_is_beaconing_mode(mode)) as i32)) != 0) || (((mode) == ((((2 as i32)) as u32)))));
}

// source line 8347
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_vdev_high_tput_or_low_latency(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> bool {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut is_vdev_ll_ht: bool = false;
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((24 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev for id %d\0".as_ptr()) as *const u8), ((b"policy_mgr_is_vdev_high_tput_or_low_latency\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return ((0 as i32)) != 0;
    }
    is_vdev_ll_ht = wlan_is_vdev_traffic_ll_ht(vdev);
    wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
    return is_vdev_ll_ht;
}

// source line 8366
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_check_2ghz_only_sap_affected_link(mut psoc: *mut wlan_objmgr_psoc, mut sap_vdev_id: u8, mut sap_ch_freq: u32, mut ml_ch_freq_num: u8, mut ml_freq_lst: *mut u32) -> bool {
    let mut i: u8 = 0 as u8;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut op_mode: u32 = 0 as u32;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_check_2ghz_only_sap_affected_link\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (!(wlan_reg_is_24ghz_ch_freq(sap_ch_freq))) {
        return ((0 as i32)) != 0;
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, sap_vdev_id, (((24 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev is null %d\0".as_ptr()) as *const u8), ((sap_vdev_id) as i32));
        return ((0 as i32)) != 0;
    }
    op_mode = wlan_vdev_mlme_get_opmode(vdev);
    wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
    if ((op_mode) != ((((1 as i32)) as u32))) {
        return ((0 as i32)) != 0;
    }
    if (!(policy_mgr_is_acs_2ghz_only_sap(psoc, sap_vdev_id))) {
        return ((0 as i32)) != 0;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((ml_ch_freq_num) as i32)))) { break '__kf_loop_1; }
            if wlan_reg_is_24ghz_ch_freq((*(ml_freq_lst).wrapping_offset((i) as isize))) {
                return ((0 as i32)) != 0;
            }
        }
    }
    return ((1 as i32)) != 0;
}

// source line 8432
unsafe extern "C" fn policy_mgr_get_affected_links_for_go_sap_cli(mut psoc: *mut wlan_objmgr_psoc, mut num_ml_sta: u8, mut ml_vdev_lst: *mut u8, mut ml_freq_lst: *mut u32, mut num_p2p_sap: u8, mut p2p_sap_vdev_lst: *mut u8, mut p2p_sap_freq_lst: *mut u32) -> u8 {
    let mut i: u8 = (0 as u8);
    let mut k: u8 = (0 as u8);
    let mut num_affected_links: u8 = (0 as u8);
    if (((!((num_p2p_sap) != 0))) || (((((num_ml_sta) as i32)) < ((2 as i32))))) {
        return num_affected_links;
    }
    '__kf_loop_1: while ((((i) as i32)) < (((num_ml_sta) as i32))) {
        {
            k = (0 as u8);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                if !(((((k) as i32)) < (((num_p2p_sap) as i32)))) { break '__kf_loop_2; }
                if (((*(ml_freq_lst).wrapping_offset((i) as isize))) == ((*(p2p_sap_freq_lst).wrapping_offset((k) as isize)))) {
                    continue '__kf_loop_2;
                }
                if policy_mgr_check_2ghz_only_sap_affected_link(psoc, (*(p2p_sap_vdev_lst).wrapping_offset((k) as isize)), (*(p2p_sap_freq_lst).wrapping_offset((k) as isize)), num_ml_sta, ml_freq_lst) {
                    __qdf_trace_noop((((79 as i32)) as u32), ((b"2G only SAP vdev %d ch freq %d is not SCC with any MLO STA link\0".as_ptr()) as *const u8), (((*(p2p_sap_vdev_lst).wrapping_offset((k) as isize))) as i32), (*(p2p_sap_freq_lst).wrapping_offset((k) as isize)));
                    { let __old = num_affected_links; let __nv = (__old).wrapping_add(1); num_affected_links = __nv; __old };
                    continue '__kf_loop_2;
                }
                if (!(policy_mgr_is_vdev_high_tput_or_low_latency(psoc, (*(p2p_sap_vdev_lst).wrapping_offset((k) as isize))))) {
                    continue '__kf_loop_2;
                }
                if policy_mgr_are_2_freq_on_same_mac(psoc, (*(ml_freq_lst).wrapping_offset((i) as isize)), (*(p2p_sap_freq_lst).wrapping_offset((k) as isize))) {
                    __qdf_trace_noop((((79 as i32)) as u32), ((b"ml sta vdev %d (freq %d) and p2p/sap vdev %d (freq %d) are MCC\0".as_ptr()) as *const u8), (((*(ml_vdev_lst).wrapping_offset((i) as isize))) as i32), (*(ml_freq_lst).wrapping_offset((i) as isize)), (((*(p2p_sap_vdev_lst).wrapping_offset((k) as isize))) as i32), (*(p2p_sap_freq_lst).wrapping_offset((k) as isize)));
                    { let __old = num_affected_links; let __nv = (__old).wrapping_add(1); num_affected_links = __nv; __old };
                }
            }
        }
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
    }
    return num_affected_links;
}

// source line 8505
unsafe extern "C" fn policy_mgr_get_ml_sta_and_p2p_cli_go_sap_info(mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut num_ml_sta: *mut u8, mut num_disabled_ml_sta: *mut u8, mut ml_vdev_lst: *mut u8, mut ml_freq_lst: *mut u32, mut num_p2p_sap: *mut u8, mut p2p_sap_vdev_lst: *mut u8, mut p2p_sap_freq_lst: *mut u32) {
    let mut mode: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    let mut conn_index: u8 = 0 as u8;
    let mut freq: u32 = 0 as u32;
    (*(num_p2p_sap)) = (0 as u8);
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    policy_mgr_get_ml_sta_info(pm_ctx, num_ml_sta, num_disabled_ml_sta, ml_vdev_lst, ml_freq_lst, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
    {
        conn_index = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }; }
            if !(((((conn_index) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
            if (!(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use)) {
                continue '__kf_loop_1;
            }
            mode = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode;
            if (!(policy_mgr_is_mode_p2p_sap(mode))) {
                continue '__kf_loop_1;
            }
            vdev_id = ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).vdev_id) as u8);
            freq = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).freq;
            (*(p2p_sap_vdev_lst).wrapping_offset(((*(num_p2p_sap))) as isize)) = vdev_id;
            (*(p2p_sap_freq_lst).wrapping_offset(({ let __lp = (num_p2p_sap) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = freq;
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
}

// source line 8554
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_ml_sta_links_in_mcc(mut psoc: *mut wlan_objmgr_psoc, mut ml_freq_lst: *mut u32, mut ml_vdev_lst: *mut u8, mut ml_linkid_lst: *mut u8, mut num_ml_sta: u8, mut affected_linkid_bitmap: *mut u32) -> bool {
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut link_id_bitmap: u32 = 0 as u32;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_ml_sta) as i32)))) { break '__kf_loop_1; }
            link_id_bitmap = (0 as u32);
            if !(ml_linkid_lst).is_null() {
                link_id_bitmap = (((((1 as i32)) << (((((*(ml_linkid_lst).wrapping_offset((i) as isize))) as i32)) as u32))) as u32);
            }
            {
                j = ((((((i) as i32)).wrapping_add((1 as i32)))) as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as i32)) < (((num_ml_sta) as i32)))) { break '__kf_loop_2; }
                    if (((((*(ml_freq_lst).wrapping_offset((i) as isize))) != ((*(ml_freq_lst).wrapping_offset((j) as isize))))) && ((((policy_mgr_2_freq_always_on_same_mac(psoc, (*(ml_freq_lst).wrapping_offset((i) as isize)), (*(ml_freq_lst).wrapping_offset((j) as isize)))) as i32)) != 0)) {
                        if !(ml_vdev_lst).is_null() {
                            __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev %d and %d are in MCC with freq %d and freq %d\0".as_ptr()) as *const u8), (((*(ml_vdev_lst).wrapping_offset((i) as isize))) as i32), (((*(ml_vdev_lst).wrapping_offset((j) as isize))) as i32), (*(ml_freq_lst).wrapping_offset((i) as isize)), (*(ml_freq_lst).wrapping_offset((j) as isize)));
                        }
                        if !(ml_linkid_lst).is_null() {
                            { let __old = link_id_bitmap; let __nv = (__old | ((((((1 as i32)) << (((((*(ml_linkid_lst).wrapping_offset((j) as isize))) as i32)) as u32))) as u32))); link_id_bitmap = __nv; __nv };
                            __qdf_trace_noop((((79 as i32)) as u32), ((b"link %d and %d are in MCC with freq %d and freq %d\0".as_ptr()) as *const u8), (((*(ml_linkid_lst).wrapping_offset((i) as isize))) as i32), (((*(ml_linkid_lst).wrapping_offset((j) as isize))) as i32), (*(ml_freq_lst).wrapping_offset((i) as isize)), (*(ml_freq_lst).wrapping_offset((j) as isize)));
                            if !(affected_linkid_bitmap).is_null() {
                                (*(affected_linkid_bitmap)) = link_id_bitmap;
                            }
                        }
                        return ((1 as i32)) != 0;
                    }
                }
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 8598
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_ml_links_in_mcc_allowed(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut ml_sta_vdev_lst: *mut u8, mut num_ml_sta: *mut u8) -> u32 {
    let mut num_disabled_ml_sta: u8 = (0 as u8);
    let mut ml_freq_lst: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut op_ch_freq_list: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut vdev_id_list: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut go_count: u8 = 0 as u8;
    let mut cli_count: u8 = 0 as u8;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_is_ml_links_in_mcc_allowed\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    policy_mgr_get_ml_sta_info(pm_ctx, num_ml_sta, (((&raw mut (num_disabled_ml_sta))) as *mut u8), ml_sta_vdev_lst, (((&raw mut (ml_freq_lst))) as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
    if (((((((((*(num_ml_sta))) as i32)) < ((2 as i32)))) || ((((((*(num_ml_sta))) as i32)) > ((4 as i32)))))) || ((((num_disabled_ml_sta) as i32)) != 0)) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"num_ml_sta invalid %d or link already disabled%d\0".as_ptr()) as *const u8), (((*(num_ml_sta))) as i32), ((num_disabled_ml_sta) as i32));
        return (((16 as i32)) as u32);
    }
    if (!(policy_mgr_is_ml_sta_links_in_mcc(psoc, (((&raw mut (ml_freq_lst))) as *mut u32), ml_sta_vdev_lst, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (*(num_ml_sta)), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32)))) {
        return (((16 as i32)) as u32);
    }
    if policy_mgr_is_mlo_in_mode_emlsr(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"Don't disable eMLSR links\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    go_count = ((policy_mgr_get_mode_specific_conn_info(psoc, (((&raw mut (op_ch_freq_list))) as *mut u32), (((&raw mut (vdev_id_list))) as *mut u8), (((3 as i32)) as u32))) as u8);
    cli_count = ((policy_mgr_get_mode_specific_conn_info(psoc, (((&raw mut (op_ch_freq_list))) as *mut u32), (((&raw mut (vdev_id_list))) as *mut u8), (((2 as i32)) as u32))) as u8);
    if (((!(policy_mgr_is_hw_dbs_capable(psoc)))) && ((((((cli_count) as i32)) != 0) || ((((go_count) as i32)) != 0)))) {
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 8670
unsafe extern "C" fn policy_mgr_handle_mcc_ml_sta(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut num_ml_sta: u8 = (0 as u8);
    let mut ml_sta_vdev_lst: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut status: u32 = 0 as u32;
    if ((wlan_vdev_mlme_get_opmode(vdev)) != ((0 as u32))) {
        return (((16 as i32)) as u32);
    }
    status = policy_mgr_is_ml_links_in_mcc_allowed(psoc, vdev, (((&raw mut (ml_sta_vdev_lst))) as *mut u8), (((&raw mut (num_ml_sta))) as *mut u8));
    if (((0 as u32)) != (status)) {
        return (((16 as i32)) as u32);
    }
    policy_mgr_mlo_sta_set_link(psoc, (((1 as i32)) as u32), (((3 as i32)) as u32), num_ml_sta, (((&raw mut (ml_sta_vdev_lst))) as *mut u8));
    return (0 as u32);
}

// source line 8693
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_sta_ml_link_enable_allowed(mut psoc: *mut wlan_objmgr_psoc, mut num_disabled_ml_sta: u8, mut num_ml_sta: u8, mut ml_freq_lst: *mut u32, mut ml_vdev_lst: *mut u8) -> bool {
    let mut conc_ext_flags: conc_ext_flag = core::mem::zeroed::<conc_ext_flag>();
    let mut disabled_link_vdev_id: u8 = 0 as u8;
    let mut disabled_link_freq: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (((!((num_disabled_ml_sta) != 0))) || (((((num_ml_sta) as i32)) < ((2 as i32))))) {
        return ((0 as i32)) != 0;
    }
    if policy_mgr_is_ml_sta_links_in_mcc(psoc, ml_freq_lst, ml_vdev_lst, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), num_ml_sta, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32)) {
        return ((0 as i32)) != 0;
    }
    disabled_link_vdev_id = (*(ml_vdev_lst).wrapping_offset((((((num_ml_sta) as i32)).wrapping_sub((1 as i32)))) as isize));
    disabled_link_freq = (*(ml_freq_lst).wrapping_offset((((((num_ml_sta) as i32)).wrapping_sub((1 as i32)))) as isize));
    __qdf_trace_noop((((79 as i32)) as u32), ((b"disabled_link_vdev_id %d disabled_link_freq %d\0".as_ptr()) as *const u8), ((disabled_link_vdev_id) as i32), disabled_link_freq);
    if (!((disabled_link_freq) != 0)) {
        return ((0 as i32)) != 0;
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, disabled_link_vdev_id, (((24 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev for id %d\0".as_ptr()) as *const u8), ((b"policy_mgr_sta_ml_link_enable_allowed\0".as_ptr()) as *const u8), ((disabled_link_vdev_id) as i32));
        return ((0 as i32)) != 0;
    }
    (conc_ext_flags).value = policy_mgr_get_conc_ext_flags(vdev, ((0 as i32)) != 0);
    wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
    return policy_mgr_is_concurrency_allowed(psoc, (0 as u32), disabled_link_freq, (((3 as i32)) as u32), (conc_ext_flags).value, (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_pcl_list));
}

// source line 8742
unsafe extern "C" fn policy_mgr_handle_sap_cli_go_ml_sta_up_csa(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev) {
    let mut num_ml_sta: u8 = 0 as u8;
    let mut num_p2p_sap: u8 = 0 as u8;
    let mut num_disabled_ml_sta: u8 = 0 as u8;
    let mut num_affected_link: u8 = 0 as u8;
    let mut ml_sta_vdev_lst: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut p2p_sap_vdev_lst: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut ml_freq_lst: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut p2p_sap_freq_lst: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut vdev_id: u8 = 0 as u8;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut status: u32 = 0 as u32;
    '__lbl_enable_link: {
        num_ml_sta = (0 as u8);
        num_p2p_sap = (0 as u8);
        num_disabled_ml_sta = (0 as u8);
        ml_sta_vdev_lst = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        p2p_sap_vdev_lst = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        ml_freq_lst = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
        p2p_sap_freq_lst = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
        vdev_id = wlan_vdev_get_id(vdev);
        pm_ctx = policy_mgr_get_context(psoc);
        if (!(!(pm_ctx).is_null())) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_handle_sap_cli_go_ml_sta_up_csa\0".as_ptr()) as *const u8));
            return;
        }
        status = policy_mgr_handle_ml_sta_link_state_allowed(psoc, (((1 as i32)) as u32));
        if (((0 as u32)) != (status)) {
            return;
        }
        if policy_mgr_is_mlo_in_mode_emlsr(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"STA connected in eMLSR mode, don't enable/disable links\0".as_ptr()) as *const u8));
            return;
        }
        if (((0 as u32)) == (policy_mgr_handle_mcc_ml_sta(psoc, vdev))) {
            return;
        }
        status = policy_mgr_handle_ml_sta_link_concurrency(psoc, vdev);
        if (((0 as u32)) == (status)) {
            return;
        }
        policy_mgr_get_ml_sta_and_p2p_cli_go_sap_info(pm_ctx, (((&raw mut (num_ml_sta))) as *mut u8), (((&raw mut (num_disabled_ml_sta))) as *mut u8), (((&raw mut (ml_sta_vdev_lst))) as *mut u8), (((&raw mut (ml_freq_lst))) as *mut u32), (((&raw mut (num_p2p_sap))) as *mut u8), (((&raw mut (p2p_sap_vdev_lst))) as *mut u8), (((&raw mut (p2p_sap_freq_lst))) as *mut u32));
        __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev %d: num_ml_sta %d disabled %d num_p2p_sap %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((num_ml_sta) as i32), ((num_disabled_ml_sta) as i32), ((num_p2p_sap) as i32));
        if ((((((((num_ml_sta) as i32)) < ((2 as i32)))) || (((((num_ml_sta) as i32)) > ((4 as i32)))))) || (((((num_p2p_sap) as i32)) > ((4 as i32))))) {
            return;
        }
        num_affected_link = policy_mgr_get_affected_links_for_go_sap_cli(psoc, num_ml_sta, (((&raw mut (ml_sta_vdev_lst))) as *mut u8), (((&raw mut (ml_freq_lst))) as *mut u32), num_p2p_sap, (((&raw mut (p2p_sap_vdev_lst))) as *mut u8), (((&raw mut (p2p_sap_freq_lst))) as *mut u32));
        if (!((num_affected_link) != 0)) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev %d: no affected link found\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            break '__lbl_enable_link;
        }
        if (num_disabled_ml_sta) != 0 {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"As a link is already disabled and affected link present (%d), No action required\0".as_ptr()) as *const u8), ((num_affected_link) as i32));
            return;
        }
        policy_mgr_mlo_sta_set_link(psoc, (((1 as i32)) as u32), (((3 as i32)) as u32), num_ml_sta, (((&raw mut (ml_sta_vdev_lst))) as *mut u8));
        return;
    } // label: enable_link
    if policy_mgr_sta_ml_link_enable_allowed(psoc, num_disabled_ml_sta, num_ml_sta, (((&raw mut (ml_freq_lst))) as *mut u32), (((&raw mut (ml_sta_vdev_lst))) as *mut u8)) {
        policy_mgr_mlo_sta_set_link(psoc, (((2 as i32)) as u32), (((5 as i32)) as u32), num_ml_sta, (((&raw mut (ml_sta_vdev_lst))) as *mut u8));
    }
}

// source line 8835
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_handle_ml_sta_links_on_vdev_up_csa(mut psoc: *mut wlan_objmgr_psoc, mut mode: u32, mut vdev_id: u8) {
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((24 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d: invalid vdev\0".as_ptr()) as *const u8), ((b"policy_mgr_handle_ml_sta_links_on_vdev_up_csa\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    if ((((((((mode) == ((0 as u32)))) || (((mode) == ((((1 as i32)) as u32)))))) || (((mode) == ((((2 as i32)) as u32)))))) || (((mode) == ((((3 as i32)) as u32))))) {
        policy_mgr_handle_sap_cli_go_ml_sta_up_csa(psoc, vdev);
    }
    wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
}

// source line 8861
unsafe extern "C" fn policy_mgr_single_wait_for_set_link(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut status: u32 = 0 as u32;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_single_wait_for_set_link\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(policy_mgr_get_link_in_progress(pm_ctx))) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"link is not in progress\0".as_ptr()) as *const u8));
        return (((35 as i32)) as u32);
    }
    status = qdf_wait_for_event_completion((((&raw mut (*(pm_ctx)).set_link_update_done_evt)) as *mut qdf_evt), (((14000 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        policy_mgr_set_link_in_progress(pm_ctx, ((0 as i32)) != 0);
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wait for set_link_in_progress failed\0".as_ptr()) as *const u8), ((b"policy_mgr_single_wait_for_set_link\0".as_ptr()) as *const u8));
    } else {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"complete wait for set_link_in_progress\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 8891
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_wait_for_set_link_update(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut status: u32 = 0 as u32;
    let mut retry: u8 = (((2 as i32)) as u8);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_wait_for_set_link_update\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            status = policy_mgr_single_wait_for_set_link(psoc);
            if (((0 as u32)) != (status)) {
                break '__kf_loop_1;
            }
            if (!(policy_mgr_get_link_in_progress(pm_ctx))) {
                break '__kf_loop_1;
            }
            __qdf_trace_noop((((79 as i32)) as u32), ((b"retry %d\0".as_ptr()) as *const u8), ((retry) as i32));
            status = (((4 as i32)) as u32);
        }
        if !(({ let __old = retry; let __nv = (__old).wrapping_sub(1); retry = __nv; __old }) != 0) { break '__kf_loop_1; }
    }
    return status;
}

// source line 8916
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_handle_ml_sta_link_on_traffic_type_change(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev) {
    policy_mgr_wait_for_set_link_update(psoc);
    ml_nlink_conn_change_notify(psoc, wlan_vdev_get_id(vdev), (((16 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_nlink_change_event));
    policy_mgr_wait_for_set_link_update(psoc);
}

// source line 8935
unsafe extern "C" fn policy_mgr_handle_ml_sta_link_enable_on_sta_down(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut num_ml_sta: u8 = 0 as u8;
    let mut num_disabled_ml_sta: u8 = 0 as u8;
    let mut num_non_ml: u8 = 0 as u8;
    let mut ml_sta_vdev_lst: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut ml_freq_lst: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut vdev_id: u8 = 0 as u8;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    '__lbl_done: {
        num_ml_sta = (0 as u8);
        num_disabled_ml_sta = (0 as u8);
        num_non_ml = (0 as u8);
        ml_sta_vdev_lst = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        ml_freq_lst = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
        vdev_id = wlan_vdev_get_id(vdev);
        if ((wlan_vdev_mlme_get_opmode(vdev)) != ((0 as u32))) {
            return (((4 as i32)) as u32);
        }
        pm_ctx = policy_mgr_get_context(psoc);
        if (!(!(pm_ctx).is_null())) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_handle_ml_sta_link_enable_on_sta_down\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        policy_mgr_get_ml_sta_info(pm_ctx, (((&raw mut (num_ml_sta))) as *mut u8), (((&raw mut (num_disabled_ml_sta))) as *mut u8), (((&raw mut (ml_sta_vdev_lst))) as *mut u8), (((&raw mut (ml_freq_lst))) as *mut u32), (((&raw mut (num_non_ml))) as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
        __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev %d: num_ml_sta %d disabled %d num_non_ml: %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((num_ml_sta) as i32), ((num_disabled_ml_sta) as i32), ((num_non_ml) as i32));
        if ((((((num_ml_sta) as i32)) < ((2 as i32)))) || (((((num_ml_sta) as i32)) > ((4 as i32))))) {
            return (((4 as i32)) as u32);
        }
        if (num_non_ml) != 0 {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"non-ML STA is present\0".as_ptr()) as *const u8));
            return (0 as u32);
        }
        if (((!((num_disabled_ml_sta) != 0))) || ((!(policy_mgr_sta_ml_link_enable_allowed(psoc, num_disabled_ml_sta, num_ml_sta, (((&raw mut (ml_freq_lst))) as *mut u32), (((&raw mut (ml_sta_vdev_lst))) as *mut u8)))))) {
            if (num_disabled_ml_sta) != 0 {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"Not re-enabled due to disallowed concurrency\0".as_ptr()) as *const u8));
            }
            break '__lbl_done;
        }
        policy_mgr_mlo_sta_set_link(psoc, (((2 as i32)) as u32), (((5 as i32)) as u32), num_ml_sta, (((&raw mut (ml_sta_vdev_lst))) as *mut u8));
    } // label: done
    return (0 as u32);
    0 as u32
}

// source line 9006
unsafe extern "C" fn policy_mgr_re_enable_ml_sta_on_p2p_sap_sta_down(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev) {
    let mut num_ml_sta: u8 = (0 as u8);
    let mut num_p2p_sap: u8 = (0 as u8);
    let mut num_disabled_ml_sta: u8 = (0 as u8);
    let mut num_affected_link: u8 = (0 as u8);
    let mut ml_sta_vdev_lst: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut p2p_sap_vdev_lst: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut ml_freq_lst: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut p2p_sap_freq_lst: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut status: u32 = policy_mgr_handle_ml_sta_link_state_allowed(psoc, (((2 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        return;
    }
    status = policy_mgr_handle_ml_sta_link_enable_on_sta_down(psoc, vdev);
    if (((0 as u32)) == (status)) {
        return;
    }
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_re_enable_ml_sta_on_p2p_sap_sta_down\0".as_ptr()) as *const u8));
        return;
    }
    policy_mgr_get_ml_sta_and_p2p_cli_go_sap_info(pm_ctx, (((&raw mut (num_ml_sta))) as *mut u8), (((&raw mut (num_disabled_ml_sta))) as *mut u8), (((&raw mut (ml_sta_vdev_lst))) as *mut u8), (((&raw mut (ml_freq_lst))) as *mut u32), (((&raw mut (num_p2p_sap))) as *mut u8), (((&raw mut (p2p_sap_vdev_lst))) as *mut u8), (((&raw mut (p2p_sap_freq_lst))) as *mut u32));
    __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev %d: num_ml_sta %d disabled %d num_p2p_sap %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((num_ml_sta) as i32), ((num_disabled_ml_sta) as i32), ((num_p2p_sap) as i32));
    if ((((((((num_ml_sta) as i32)) < ((2 as i32)))) || (((((num_ml_sta) as i32)) > ((4 as i32)))))) || (((((num_p2p_sap) as i32)) > ((4 as i32))))) {
        return;
    }
    if (!(policy_mgr_sta_ml_link_enable_allowed(psoc, num_disabled_ml_sta, num_ml_sta, (((&raw mut (ml_freq_lst))) as *mut u32), (((&raw mut (ml_sta_vdev_lst))) as *mut u8)))) {
        return;
    }
    if (num_p2p_sap) != 0 {
        num_affected_link = policy_mgr_get_affected_links_for_go_sap_cli(psoc, num_ml_sta, (((&raw mut (ml_sta_vdev_lst))) as *mut u8), (((&raw mut (ml_freq_lst))) as *mut u32), num_p2p_sap, (((&raw mut (p2p_sap_vdev_lst))) as *mut u8), (((&raw mut (p2p_sap_freq_lst))) as *mut u32));
    }
    if (num_affected_link) != 0 {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev %d: Affected link present, dont reanabe ML link\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    } else {
        policy_mgr_mlo_sta_set_link(psoc, (((2 as i32)) as u32), (((5 as i32)) as u32), num_ml_sta, (((&raw mut (ml_sta_vdev_lst))) as *mut u8));
    }
}

// source line 9078
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_handle_ml_sta_links_on_vdev_down(mut psoc: *mut wlan_objmgr_psoc, mut mode: u32, mut vdev_id: u8) {
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((24 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d: invalid vdev\0".as_ptr()) as *const u8), ((b"policy_mgr_handle_ml_sta_links_on_vdev_down\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    if ((((((((mode) == ((0 as u32)))) || (((mode) == ((((1 as i32)) as u32)))))) || (((mode) == ((((2 as i32)) as u32)))))) || (((mode) == ((((3 as i32)) as u32))))) {
        policy_mgr_re_enable_ml_sta_on_p2p_sap_sta_down(psoc, vdev);
    }
    wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
}

// source line 9115
unsafe extern "C" fn policy_mgr_pick_link_vdev_from_inactive_list(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut inactive_vdev_num: u8, mut inactive_vdev_lst: *mut u8, mut inactive_freq_lst: *mut u32, mut picked_vdev_id: *mut u8, mut non_removed_vdev_id: *mut u8) {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut info: [policy_mgr_conc_connection_info; 4] = { let mut __init: [policy_mgr_conc_connection_info; 4] = core::mem::zeroed();
__init[0].mode = (0 as u32);
__init };
    let mut num_del: u8 = (0 as u8);
    let mut conc_ext_flags: conc_ext_flag = { let mut __init: conc_ext_flag = core::mem::zeroed();
conc_ext_flag::__bf_set_mlo(&raw mut __init, (0 as u32));
__init };
    let mut i: u8 = 0 as u8;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_pick_link_vdev_from_inactive_list\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    policy_mgr_store_and_del_conn_info_by_vdev_id(psoc, ((wlan_vdev_get_id(vdev)) as u32), (((&raw mut (info))) as *mut policy_mgr_conc_connection_info), (((&raw mut (num_del))) as *mut u8));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((inactive_vdev_num) as i32)))) { break '__kf_loop_1; }
            let mut partner_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
            if wlan_get_vdev_link_removed_flag_by_vdev_id(psoc, (*(inactive_vdev_lst).wrapping_offset((i) as isize))) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"skip removed link vdev %d\0".as_ptr()) as *const u8), (((*(inactive_vdev_lst).wrapping_offset((i) as isize))) as i32));
                continue '__kf_loop_1;
            }
            partner_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (*(inactive_vdev_lst).wrapping_offset((i) as isize)), (((24 as i32)) as u32));
            if (!(!(partner_vdev).is_null())) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid partner_vdev %d \0".as_ptr()) as *const u8), ((b"policy_mgr_pick_link_vdev_from_inactive_list\0".as_ptr()) as *const u8), (((*(inactive_vdev_lst).wrapping_offset((i) as isize))) as i32));
                continue '__kf_loop_1;
            }
            (*(non_removed_vdev_id)) = (*(inactive_vdev_lst).wrapping_offset((i) as isize));
            (conc_ext_flags).value = policy_mgr_get_conc_ext_flags(partner_vdev, ((0 as i32)) != 0);
            if policy_mgr_is_concurrency_allowed(psoc, (0 as u32), (*(inactive_freq_lst).wrapping_offset((i) as isize)), (((3 as i32)) as u32), (conc_ext_flags).value, (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_pcl_list)) {
                (*(picked_vdev_id)) = (*(inactive_vdev_lst).wrapping_offset((i) as isize));
                wlan_objmgr_vdev_release_ref(partner_vdev, (((24 as i32)) as u32));
                break '__kf_loop_1;
            }
            wlan_objmgr_vdev_release_ref(partner_vdev, (((24 as i32)) as u32));
        }
    }
    policy_mgr_restore_deleted_conn_info(psoc, (((&raw mut (info))) as *mut policy_mgr_conc_connection_info), num_del);
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
}

// source line 9181
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_handle_link_removal_on_standby(mut vdev: *mut wlan_objmgr_vdev, mut reconfig_info: *mut ml_rv_info) -> u32 {
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut i: u8 = 0 as u8;
    let mut link_id: u8 = 0 as u8;
    let mut removal_link_bitmap: u32 = (0 as u32);
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    if (((!(!(vdev).is_null()))) || ((!(!((*(vdev)).mlo_dev_ctx).is_null())))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev or mlo_dev_ctx\0".as_ptr()) as *const u8), ((b"policy_mgr_handle_link_removal_on_standby\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"policy_mgr_handle_link_removal_on_standby\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(reconfig_info)).num_links) as i32)))) { break '__kf_loop_1; }
            if (!((((((((*((((&raw mut (*(reconfig_info)).link_info)) as *mut ml_rv_partner_link_info)).wrapping_offset((i) as isize))).is_ap_removal_timer_p) as i32)) != 0) && ((((((*((((&raw mut (*(reconfig_info)).link_info)) as *mut ml_rv_partner_link_info)).wrapping_offset((i) as isize))).ap_removal_timer) as i32)) != 0)))) {
                continue '__kf_loop_1;
            }
            link_id = ((*((((&raw mut (*(reconfig_info)).link_info)) as *mut ml_rv_partner_link_info)).wrapping_offset((i) as isize))).link_id;
            link_info = mlo_mgr_get_ap_link_by_link_id((*(vdev)).mlo_dev_ctx, ((link_id) as i32));
            if (!(!(link_info).is_null())) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: link info null, id %d\0".as_ptr()) as *const u8), ((b"policy_mgr_handle_link_removal_on_standby\0".as_ptr()) as *const u8), ((link_id) as i32));
                return (((29 as i32)) as u32);
            }
            __qdf_trace_noop((((79 as i32)) as u32), ((b"AP removal tbtt %d vdev %d link %d flag 0x%x STA MAC %pM BSSID %pM\0".as_ptr()) as *const u8), ((((*((((&raw mut (*(reconfig_info)).link_info)) as *mut ml_rv_partner_link_info)).wrapping_offset((i) as isize))).ap_removal_timer) as i32), (((*(link_info)).vdev_id) as i32), ((link_id) as i32), (((*(link_info)).link_status_flags) as u32), (((&raw mut ((*(link_info)).link_addr).bytes)) as *mut u8), (((&raw mut ((*(link_info)).ap_link_addr).bytes)) as *mut u8));
            if qdf_is_macaddr_zero((((((&raw mut (*(link_info)).ap_link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                continue '__kf_loop_1;
            }
            if (((((*(link_info)).vdev_id) as i32)) != ((255 as i32))) {
                continue '__kf_loop_1;
            }
            if (qdf_atomic_test_and_set_bit((0 as i32), (((((&raw mut (*(link_info)).link_status_flags)) as *mut u64)) as *mut u64))) != 0 {
                continue '__kf_loop_1;
            }
            { let __old = removal_link_bitmap; let __nv = (__old | ((((((1 as i32)) << ((((link_id) as i32)) as u32))) as u32))); removal_link_bitmap = __nv; __nv };
        }
    }
    if (!((removal_link_bitmap) != 0)) {
        return (0 as u32);
    }
    status = policy_mgr_mlo_sta_set_nlink(psoc, wlan_vdev_get_id(vdev), (((3 as i32)) as u32), (((2 as i32)) as u32), (0 as u8), ((removal_link_bitmap) as u16), (0 as u16), (0 as u32));
    if ((status) == ((((24 as i32)) as u32))) {
        status = (0 as u32);
    } else {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: status %d\0".as_ptr()) as *const u8), ((b"policy_mgr_handle_link_removal_on_standby\0".as_ptr()) as *const u8), status);
    }
    return status;
}

// source line 9251
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_handle_link_removal_on_vdev(mut vdev: *mut wlan_objmgr_vdev) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut i: u32 = 0 as u32;
    let mut num_ml_sta: u8 = (0 as u8);
    let mut num_disabled_ml_sta: u8 = (0 as u8);
    let mut num_active_ml_sta: u8 = 0 as u8;
    let mut ml_sta_vdev_lst: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut ml_freq_lst: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    let mut non_removal_link_vdev_id: u8 = (((255 as i32)) as u8);
    let mut picked_vdev_id: u8 = (((255 as i32)) as u8);
    let mut status: u32 = 0 as u32;
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get psoc\0".as_ptr()) as *const u8), ((b"policy_mgr_handle_link_removal_on_vdev\0".as_ptr()) as *const u8));
        return;
    }
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_handle_link_removal_on_vdev\0".as_ptr()) as *const u8));
        return;
    }
    if wlan_get_vdev_link_removed_flag_by_vdev_id(psoc, vdev_id) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"removal link vdev %d is removed already\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    wlan_connectivity_mlo_reconfig_event(vdev);
    wlan_set_vdev_link_removed_flag_by_vdev_id(psoc, vdev_id, ((1 as i32)) != 0);
    status = policy_mgr_handle_ml_sta_link_state_allowed(psoc, (((3 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        wlan_set_vdev_link_removed_flag_by_vdev_id(psoc, vdev_id, ((0 as i32)) != 0);
        return;
    }
    policy_mgr_get_ml_sta_info(pm_ctx, (((&raw mut (num_ml_sta))) as *mut u8), (((&raw mut (num_disabled_ml_sta))) as *mut u8), (((&raw mut (ml_sta_vdev_lst))) as *mut u8), (((&raw mut (ml_freq_lst))) as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
    if (!((num_ml_sta) != 0)) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"unexpected event, no ml sta\0".as_ptr()) as *const u8));
        return;
    }
    if ((((((((num_ml_sta) as i32)) > ((4 as i32)))) || (((((num_disabled_ml_sta) as i32)) > ((4 as i32)))))) || (((((num_ml_sta) as i32)) <= (((num_disabled_ml_sta) as i32))))) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"unexpected ml sta num %d %d\0".as_ptr()) as *const u8), ((num_ml_sta) as i32), ((num_disabled_ml_sta) as i32));
        return;
    }
    if ((((num_ml_sta) as i32)) < ((2 as i32))) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"no op for single link mlo, num_ml_sta %d\0".as_ptr()) as *const u8), ((num_ml_sta) as i32));
        return;
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"removal link vdev %d num_ml_sta %d num_disabled_ml_sta %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((num_ml_sta) as i32), ((num_disabled_ml_sta) as i32));
    num_active_ml_sta = num_ml_sta;
    if ((((num_ml_sta) as i32)) >= (((num_disabled_ml_sta) as i32))) {
        num_active_ml_sta = ((((((num_ml_sta) as i32)).wrapping_sub(((num_disabled_ml_sta) as i32)))) as u8);
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((num_active_ml_sta) as u32)))) { break '__kf_loop_1; }
            if (((((*((((&raw mut (ml_sta_vdev_lst))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) == (((vdev_id) as i32))) {
                break '__kf_loop_1;
            }
        }
    }
    if ((i) == (((num_active_ml_sta) as u32))) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"removal link vdev %d is inactive already\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        policy_mgr_mlo_sta_set_link(psoc, (((3 as i32)) as u32), (((2 as i32)) as u32), (((1 as i32)) as u8), (((&raw mut (vdev_id))) as *mut u8));
        return;
    }
    if ((((num_active_ml_sta) as i32)) < (((num_ml_sta) as i32))) {
        policy_mgr_pick_link_vdev_from_inactive_list(psoc, vdev, num_disabled_ml_sta, (((((((&raw mut (ml_sta_vdev_lst))) as *mut u8)).wrapping_offset((num_active_ml_sta) as isize))) as *mut u8), (((((((&raw mut (ml_freq_lst))) as *mut u32)).wrapping_offset((num_active_ml_sta) as isize))) as *mut u32), (((&raw mut (picked_vdev_id))) as *mut u8), (((&raw mut (non_removal_link_vdev_id))) as *mut u8));
    }
    if ((((picked_vdev_id) as i32)) != ((255 as i32))) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"active parnter vdev %d, inactive removal vdev %d\0".as_ptr()) as *const u8), ((picked_vdev_id) as i32), ((vdev_id) as i32));
        policy_mgr_mlo_sta_set_link_ext(psoc, (((3 as i32)) as u32), (((6 as i32)) as u32), (((1 as i32)) as u8), (((&raw mut (picked_vdev_id))) as *mut u8), (((1 as i32)) as u8), (((&raw mut (vdev_id))) as *mut u8));
        return;
    }
    if ((((num_active_ml_sta) as i32)) < ((2 as i32))) {
        if ((((non_removal_link_vdev_id) as i32)) != ((255 as i32))) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"trigger roaming, non_removal_link_vdev_id %d\0".as_ptr()) as *const u8), ((non_removal_link_vdev_id) as i32));
            policy_mgr_trigger_roam_on_link_removal(vdev);
        }
        return;
    }
    policy_mgr_mlo_sta_set_link(psoc, (((3 as i32)) as u32), (((2 as i32)) as u32), (((1 as i32)) as u8), (((&raw mut (vdev_id))) as *mut u8));
}

// source line 9403
unsafe extern "C" fn policy_mgr_is_restart_sap_required_with_mlo_sta(mut psoc: *mut wlan_objmgr_psoc, mut sap_vdev_id: u8, mut sap_ch_freq: u32) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut i: u32 = 0 as u32;
    let mut same_freq_with_mlo_sta: bool = ((0 as i32)) != 0;
    let mut restart_required: bool = ((0 as i32)) != 0;
    let mut num_ml_sta: u8 = (0 as u8);
    let mut num_disabled_ml_sta: u8 = (0 as u8);
    let mut num_ml_active_sta: u8 = (0 as u8);
    let mut ml_sta_vdev_lst: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut ml_freq_lst: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_is_restart_sap_required_with_mlo_sta\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    policy_mgr_get_ml_sta_info(pm_ctx, (((&raw mut (num_ml_sta))) as *mut u8), (((&raw mut (num_disabled_ml_sta))) as *mut u8), (((&raw mut (ml_sta_vdev_lst))) as *mut u8), (((&raw mut (ml_freq_lst))) as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
    if ((((num_ml_sta) as i32)) > ((4 as i32))) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"unexpected num_ml_sta %d \0".as_ptr()) as *const u8), ((num_ml_sta) as i32));
        return ((0 as i32)) != 0;
    }
    num_ml_active_sta = num_ml_sta;
    if ((((num_ml_sta) as i32)) >= (((num_disabled_ml_sta) as i32))) {
        num_ml_active_sta = ((((((num_ml_sta) as i32)).wrapping_sub(((num_disabled_ml_sta) as i32)))) as u8);
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((num_ml_active_sta) as u32)))) { break '__kf_loop_1; }
            if (((*((((&raw mut (ml_freq_lst))) as *mut u32)).wrapping_offset((i) as isize))) == (sap_ch_freq)) {
                same_freq_with_mlo_sta = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if ((((((num_ml_active_sta) as i32)) >= ((2 as i32)))) && ((!(same_freq_with_mlo_sta)))) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"SAP is not SCC with any of active MLO STA link, restart SAP\0".as_ptr()) as *const u8));
        restart_required = ((1 as i32)) != 0;
    }
    return restart_required;
}

// source line 9447
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_activate_mlo_links_nlink(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut num_links: u8, mut active_link_addr: *mut qdf_mac_addr) {
    let mut link_mac_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut active_link_present: bool = false;
    let mut iter: u8 = 0 as u8;
    let mut link: u8 = 0 as u8;
    let mut active_link_bitmap: u32 = 0 as u32;
    let mut inactive_link_bitmap: u32 = 0 as u32;
    '__lbl_done: {
        active_link_present = ((0 as i32)) != 0;
        active_link_bitmap = (0 as u32);
        inactive_link_bitmap = (0 as u32);
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((24 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_id: %d vdev not found\0".as_ptr()) as *const u8), ((b"policy_mgr_activate_mlo_links_nlink\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            return;
        }
        if (!(wlan_cm_is_vdev_connected(vdev))) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is not in connected state\0".as_ptr()) as *const u8), ((b"policy_mgr_activate_mlo_links_nlink\0".as_ptr()) as *const u8));
            break '__lbl_done;
        }
        if (!(wlan_vdev_mlme_is_mlo_vdev(vdev))) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is not mlo vdev\0".as_ptr()) as *const u8), ((b"policy_mgr_activate_mlo_links_nlink\0".as_ptr()) as *const u8));
            break '__lbl_done;
        }
        __qdf_trace_noop((((79 as i32)) as u32), ((b"Num active links: %d\0".as_ptr()) as *const u8), ((num_links) as i32));
        link_info = (((((((&raw mut (*((*((*(vdev)).mlo_dev_ctx)).link_ctx)).links_info)) as *mut mlo_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut mlo_link_info);
        {
            iter = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = iter; let __nv = (__old).wrapping_add(1); iter = __nv; __old }; }
                if !(((((iter) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
                if (((((*(link_info)).link_id) as i32)) == ((255 as i32))) {
                    { let __old = link_info; let __nv = (__old).wrapping_offset(1); link_info = __nv; __old };
                    continue '__kf_loop_1;
                }
                link_mac_addr = (((((((&raw mut ((*(link_info)).link_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
                __qdf_trace_noop((((79 as i32)) as u32), ((b"link addr: %pM\0".as_ptr()) as *const u8), link_mac_addr);
                {
                    link = (0 as u8);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = link; let __nv = (__old).wrapping_add(1); link = __nv; __old }; }
                        if !(((((link) as i32)) < (((num_links) as i32)))) { break '__kf_loop_2; }
                        __qdf_trace_noop((((79 as i32)) as u32), ((b"active addr: %pM\0".as_ptr()) as *const u8), (((((((&raw mut ((*(active_link_addr).wrapping_offset((link) as isize))).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
                        if (!((qdf_mem_cmp(((link_mac_addr) as *const core::ffi::c_void), (((((((((&raw mut ((*(active_link_addr).wrapping_offset((link) as isize))).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)) {
                            { let __old = active_link_bitmap; let __nv = (__old | ((((((1 as i32)) << (((((*(link_info)).link_id) as i32)) as u32))) as u32))); active_link_bitmap = __nv; __nv };
                            active_link_present = ((1 as i32)) != 0;
                            __qdf_trace_noop((((79 as i32)) as u32), ((b"Link address match\0".as_ptr()) as *const u8));
                        }
                    }
                }
                if (!(active_link_present)) {
                    { let __old = inactive_link_bitmap; let __nv = (__old | ((((((1 as i32)) << (((((*(link_info)).link_id) as i32)) as u32))) as u32))); inactive_link_bitmap = __nv; __nv };
                    qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No link address match\0".as_ptr()) as *const u8), ((b"policy_mgr_activate_mlo_links_nlink\0".as_ptr()) as *const u8));
                }
                active_link_present = ((0 as i32)) != 0;
                { let __old = link_info; let __nv = (__old).wrapping_offset(1); link_info = __nv; __old };
            }
        }
        __qdf_trace_noop((((79 as i32)) as u32), ((b"active link bitmap: 0x%x, inactive link bitmap: 0x%x\0".as_ptr()) as *const u8), active_link_bitmap, inactive_link_bitmap);
        if (!((active_link_bitmap) != 0)) {
            break '__lbl_done;
        } else {
            if (((((policy_mgr_is_emlsr_sta_concurrency_present(psoc)) as i32)) != 0) && ((!(wlan_mlme_is_aux_emlsr_support(psoc))))) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"Concurrency exists, cannot enter EMLSR mode\0".as_ptr()) as *const u8));
                break '__lbl_done;
            }
        }
        if (((active_link_bitmap) != 0) && ((inactive_link_bitmap) != 0)) {
            ml_nlink_vendor_command_set_link(psoc, vdev_id, (((1 as i32)) as u32), (((1 as i32)) as u32), (((6 as i32)) as u32), (0 as u8), ((active_link_bitmap) as u16), ((inactive_link_bitmap) as u16));
        } else {
            if (active_link_bitmap) != 0 {
                ml_nlink_vendor_command_set_link(psoc, vdev_id, (((1 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32), (0 as u8), ((active_link_bitmap) as u16), (0 as u16));
            }
        }
    } // label: done
    wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
}

// source line 9538
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_activate_mlo_links(mut psoc: *mut wlan_objmgr_psoc, mut session_id: u8, mut num_links: u8, mut active_link_addr: *mut qdf_mac_addr) {
    let mut idx: u8 = 0 as u8;
    let mut link: u8 = 0 as u8;
    let mut active_vdev_cnt: u8 = 0 as u8;
    let mut inactive_vdev_cnt: u8 = 0 as u8;
    let mut ml_vdev_cnt: u16 = 0 as u16;
    let mut tmp_vdev_lst: [*mut wlan_objmgr_vdev; 2] = core::mem::zeroed::<[*mut wlan_objmgr_vdev; 2]>();
    let mut active_vdev_lst: [u8; 2] = core::mem::zeroed::<[u8; 2]>();
    let mut inactive_vdev_lst: [u8; 2] = core::mem::zeroed::<[u8; 2]>();
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut link_mac_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut active_vdev_present: bool = false;
    let mut active_link_bitmap: u16 = 0 as u16;
    let mut inactive_link_bitmap: u16 = 0 as u16;
    '__lbl_done: {
        '__lbl_ref_release: {
            active_vdev_cnt = (0 as u8);
            inactive_vdev_cnt = (0 as u8);
            ml_vdev_cnt = (0 as u16);
            tmp_vdev_lst = { let mut __init: [*mut wlan_objmgr_vdev; 2] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
__init };
            active_vdev_lst = { let mut __init: [u8; 2] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
            inactive_vdev_lst = { let mut __init: [u8; 2] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
            active_vdev_present = ((0 as i32)) != 0;
            active_link_bitmap = (0 as u16);
            inactive_link_bitmap = (0 as u16);
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, session_id, (((24 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_id: %d vdev not found\0".as_ptr()) as *const u8), ((b"policy_mgr_activate_mlo_links\0".as_ptr()) as *const u8), ((session_id) as i32));
                return;
            }
            if (!(wlan_cm_is_vdev_connected(vdev))) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is not in connected state\0".as_ptr()) as *const u8), ((b"policy_mgr_activate_mlo_links\0".as_ptr()) as *const u8));
                break '__lbl_done;
            }
            if (!(wlan_vdev_mlme_is_mlo_vdev(vdev))) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is not mlo vdev\0".as_ptr()) as *const u8), ((b"policy_mgr_activate_mlo_links\0".as_ptr()) as *const u8));
                break '__lbl_done;
            }
            mlo_get_ml_vdev_list(vdev, (((&raw mut (ml_vdev_cnt))) as *mut u16), (((&raw mut (tmp_vdev_lst))) as *mut *mut wlan_objmgr_vdev));
            __qdf_trace_noop((((79 as i32)) as u32), ((b"Num active links: %d, ML vdev cnt: %d\0".as_ptr()) as *const u8), ((num_links) as i32), ((ml_vdev_cnt) as i32));
            {
                idx = (0 as u8);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                    if !(((((idx) as i32)) < (((ml_vdev_cnt) as i32)))) { break '__kf_loop_1; }
                    link_mac_addr = wlan_vdev_mlme_get_macaddr((*((((&raw mut (tmp_vdev_lst))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((idx) as isize)));
                    __qdf_trace_noop((((79 as i32)) as u32), ((b"link addr: %pM\0".as_ptr()) as *const u8), link_mac_addr);
                    {
                        link = (0 as u8);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = link; let __nv = (__old).wrapping_add(1); link = __nv; __old }; }
                            if !(((((link) as i32)) < (((num_links) as i32)))) { break '__kf_loop_2; }
                            __qdf_trace_noop((((79 as i32)) as u32), ((b"active addr: %pM\0".as_ptr()) as *const u8), (((((((&raw mut ((*(active_link_addr).wrapping_offset((link) as isize))).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
                            if (!((qdf_mem_cmp(((link_mac_addr) as *const core::ffi::c_void), (((((((((&raw mut ((*(active_link_addr).wrapping_offset((link) as isize))).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)) {
                                (*((((&raw mut (active_vdev_lst))) as *mut u8)).wrapping_offset((active_vdev_cnt) as isize)) = wlan_vdev_get_id((*((((&raw mut (tmp_vdev_lst))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((idx) as isize)));
                                { let __old = active_link_bitmap; let __nv = (__old | ((((((1 as i32)) << ((((wlan_vdev_get_link_id((*((((&raw mut (tmp_vdev_lst))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((idx) as isize)))) as i32)) as u32))) as u16))); active_link_bitmap = __nv; __nv };
                                { let __old = active_vdev_cnt; let __nv = (__old).wrapping_add(1); active_vdev_cnt = __nv; __old };
                                active_vdev_present = ((1 as i32)) != 0;
                                __qdf_trace_noop((((79 as i32)) as u32), ((b"Link address match\0".as_ptr()) as *const u8));
                            }
                        }
                    }
                    if (!(active_vdev_present)) {
                        (*((((&raw mut (inactive_vdev_lst))) as *mut u8)).wrapping_offset((inactive_vdev_cnt) as isize)) = wlan_vdev_get_id((*((((&raw mut (tmp_vdev_lst))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((idx) as isize)));
                        { let __old = inactive_link_bitmap; let __nv = (__old | ((((((1 as i32)) << ((((wlan_vdev_get_link_id((*((((&raw mut (tmp_vdev_lst))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((idx) as isize)))) as i32)) as u32))) as u16))); inactive_link_bitmap = __nv; __nv };
                        { let __old = inactive_vdev_cnt; let __nv = (__old).wrapping_add(1); inactive_vdev_cnt = __nv; __old };
                        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No link address match\0".as_ptr()) as *const u8), ((b"policy_mgr_activate_mlo_links\0".as_ptr()) as *const u8));
                    }
                    active_vdev_present = ((0 as i32)) != 0;
                }
            }
            __qdf_trace_noop((((79 as i32)) as u32), ((b"active vdev cnt: %d, inactive vdev cnt: %d\0".as_ptr()) as *const u8), ((active_vdev_cnt) as i32), ((inactive_vdev_cnt) as i32));
            if (((((active_vdev_cnt) as i32)) != 0) && ((((policy_mgr_is_emlsr_sta_concurrency_present(psoc)) as i32)) != 0)) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"Concurrency exists, cannot enter EMLSR mode\0".as_ptr()) as *const u8));
                break '__lbl_ref_release;
            }
            if (((((active_vdev_cnt) as i32)) != 0) && ((((inactive_vdev_cnt) as i32)) != 0)) {
                policy_mgr_mlo_sta_set_link_ext(psoc, (((1 as i32)) as u32), (((6 as i32)) as u32), active_vdev_cnt, (((&raw mut (active_vdev_lst))) as *mut u8), inactive_vdev_cnt, (((&raw mut (inactive_vdev_lst))) as *mut u8));
            } else {
                if (((((active_vdev_cnt) as i32)) != 0) && ((!((inactive_vdev_cnt) != 0)))) {
                    policy_mgr_mlo_sta_set_link(psoc, (((2 as i32)) as u32), (((1 as i32)) as u32), active_vdev_cnt, (((&raw mut (active_vdev_lst))) as *mut u8));
                }
            }
        } // label: ref_release
        {
            idx = (0 as u8);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                if !(((((idx) as i32)) < (((ml_vdev_cnt) as i32)))) { break '__kf_loop_3; }
                mlo_release_vdev_ref((*((((&raw mut (tmp_vdev_lst))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((idx) as isize)));
            }
        }
    } // label: done
    wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
}

// source line 9638
unsafe extern "C" fn policy_mgr_is_link_active_allowed(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut active_link_bitmap: u32, mut num_links_to_active: u8) -> u32 {
    let mut ch_freq: u16 = 0 as u16;
    let mut iter: u16 = 0 as u16;
    let mut chan_info: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut act_link_bitmap: u64 = ((active_link_bitmap) as u64);
    let mut is_emlsr_supp: bool = false;
    let mut status: u32 = (((16 as i32)) as u32);
    status = wlan_mlme_get_emlsr_mode_enabled(psoc, (((&raw mut (is_emlsr_supp))) as *mut bool));
    if (!(is_emlsr_supp)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: eMLSR is disabled\0".as_ptr()) as *const u8), ((b"policy_mgr_is_link_active_allowed\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    link_info = (((((((&raw mut (*((*((*(vdev)).mlo_dev_ctx)).link_ctx)).links_info)) as *mut mlo_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut mlo_link_info);
    {
        iter = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = iter; let __nv = (__old).wrapping_add(1); iter = __nv; __old }; }
            if !(((((iter) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            if (((((*(link_info)).link_id) as i32)) >= ((15 as i32))) {
                { let __old = link_info; let __nv = (__old).wrapping_offset(1); link_info = __nv; __old };
                continue '__kf_loop_1;
            }
            if qdf_is_macaddr_zero((((((&raw mut (*(link_info)).ap_link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                { let __old = link_info; let __nv = (__old).wrapping_offset(1); link_info = __nv; __old };
                continue '__kf_loop_1;
            }
            chan_info = (*(link_info)).link_chan_info;
            ch_freq = (*(chan_info)).ch_freq;
            if (((((__qdf_test_bit((((*(link_info)).link_id) as u32), (((&raw mut (act_link_bitmap))) as *mut u64))) as i32)) != 0) && (((wlan_reg_freq_to_band(((ch_freq) as u32))) == ((0 as u32))))) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev: %d Invalid link activation for link: %d at freq: %d\0".as_ptr()) as *const u8), ((b"policy_mgr_is_link_active_allowed\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), (((*(link_info)).link_id) as i32), ((ch_freq) as i32));
                return (((16 as i32)) as u32);
            }
            { let __old = link_info; let __nv = (__old).wrapping_offset(1); link_info = __nv; __old };
        }
    }
    return (0 as u32);
}

// source line 9688
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_update_mlo_links_based_on_linkid_nlink(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut num_links: u8, mut link_id_list: *mut u8, mut config_state_list: *mut u32) -> u32 {
    let mut link_mac_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut iter: u8 = 0 as u8;
    let mut link: u8 = 0 as u8;
    let mut num_links_to_active: u8 = 0 as u8;
    let mut num_links_to_inactive: u8 = 0 as u8;
    let mut active_link_bitmap: u32 = 0 as u32;
    let mut inactive_link_bitmap: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    '__lbl_release_vdev_ref: {
        num_links_to_active = (0 as u8);
        num_links_to_inactive = (0 as u8);
        active_link_bitmap = (0 as u32);
        inactive_link_bitmap = (0 as u32);
        status = (((16 as i32)) as u32);
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((24 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_id: %d vdev not found\0".as_ptr()) as *const u8), ((b"policy_mgr_update_mlo_links_based_on_linkid_nlink\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            return status;
        }
        if (!(wlan_cm_is_vdev_connected(vdev))) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is not in connected state\0".as_ptr()) as *const u8), ((b"policy_mgr_update_mlo_links_based_on_linkid_nlink\0".as_ptr()) as *const u8));
            break '__lbl_release_vdev_ref;
        }
        if (!(wlan_vdev_mlme_is_mlo_vdev(vdev))) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is not mlo vdev\0".as_ptr()) as *const u8), ((b"policy_mgr_update_mlo_links_based_on_linkid_nlink\0".as_ptr()) as *const u8));
            break '__lbl_release_vdev_ref;
        }
        if (((((policy_mgr_is_emlsr_sta_concurrency_present(psoc)) as i32)) != 0) && ((!(wlan_mlme_is_aux_emlsr_support(psoc))))) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"Concurrency exists, cannot enter EMLSR mode\0".as_ptr()) as *const u8));
            break '__lbl_release_vdev_ref;
        }
        link_info = (((((((&raw mut (*((*((*(vdev)).mlo_dev_ctx)).link_ctx)).links_info)) as *mut mlo_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut mlo_link_info);
        {
            iter = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = iter; let __nv = (__old).wrapping_add(1); iter = __nv; __old }; }
                if !(((((iter) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
                if (((((*(link_info)).link_id) as i32)) == ((255 as i32))) {
                    { let __old = link_info; let __nv = (__old).wrapping_offset(1); link_info = __nv; __old };
                    continue '__kf_loop_1;
                }
                if qdf_is_macaddr_zero((((((&raw mut (*(link_info)).ap_link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                    { let __old = link_info; let __nv = (__old).wrapping_offset(1); link_info = __nv; __old };
                    continue '__kf_loop_1;
                }
                link_mac_addr = (((((((&raw mut ((*(link_info)).link_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
                __qdf_trace_noop((((79 as i32)) as u32), ((b"linkid %d freq %d link addr: %pM\0".as_ptr()) as *const u8), (((*(link_info)).link_id) as i32), (((*(link_info)).chan_freq) as i32), link_mac_addr);
                {
                    link = (0 as u8);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = link; let __nv = (__old).wrapping_add(1); link = __nv; __old }; }
                        if !(((((link) as i32)) < (((num_links) as i32)))) { break '__kf_loop_2; }
                        if (((((*(link_id_list).wrapping_offset((link) as isize))) as i32)) != ((((*(link_info)).link_id) as i32))) {
                            continue '__kf_loop_2;
                        }
                        if ((*(config_state_list).wrapping_offset((link) as isize))) != 0 {
                            { let __old = active_link_bitmap; let __nv = (__old | ((((((1 as i32)) << (((((*(link_info)).link_id) as i32)) as u32))) as u32))); active_link_bitmap = __nv; __nv };
                            __qdf_trace_noop((((79 as i32)) as u32), ((b"link id:%d matched to active\0".as_ptr()) as *const u8), (((*(link_info)).link_id) as i32));
                            { let __old = num_links_to_active; let __nv = (__old).wrapping_add(1); num_links_to_active = __nv; __old };
                        } else {
                            { let __old = inactive_link_bitmap; let __nv = (__old | ((((((1 as i32)) << (((((*(link_info)).link_id) as i32)) as u32))) as u32))); inactive_link_bitmap = __nv; __nv };
                            __qdf_trace_noop((((79 as i32)) as u32), ((b"link id:%d matched to inactive\0".as_ptr()) as *const u8), (((*(link_info)).link_id) as i32));
                            { let __old = num_links_to_inactive; let __nv = (__old).wrapping_add(1); num_links_to_inactive = __nv; __old };
                        }
                    }
                }
                { let __old = link_info; let __nv = (__old).wrapping_offset(1); link_info = __nv; __old };
            }
        }
        __qdf_trace_noop((((79 as i32)) as u32), ((b"active_bitmap: %d, num_active: %d, inactive_bitmap: %d, num_inactive: %d\0".as_ptr()) as *const u8), active_link_bitmap, ((num_links_to_active) as i32), inactive_link_bitmap, ((num_links_to_inactive) as i32));
        if (((((!(policy_mgr_is_hw_dbs_capable(psoc)))) && (((((num_links_to_active) as i32)) > ((1 as i32)))))) && (((policy_mgr_is_link_active_allowed(psoc, vdev, active_link_bitmap, num_links_to_active)) != ((0 as u32))))) {
            status = (((16 as i32)) as u32);
            break '__lbl_release_vdev_ref;
        }
        __qdf_trace_noop((((79 as i32)) as u32), ((b"active link bitmap: %d, inactive link bitmap: %d\0".as_ptr()) as *const u8), active_link_bitmap, inactive_link_bitmap);
        if (((active_link_bitmap) != 0) && ((inactive_link_bitmap) != 0)) {
            status = ml_nlink_vendor_command_set_link(psoc, vdev_id, (((1 as i32)) as u32), (((1 as i32)) as u32), (((6 as i32)) as u32), (0 as u8), ((active_link_bitmap) as u16), ((inactive_link_bitmap) as u16));
        } else {
            if (active_link_bitmap) != 0 {
                status = ml_nlink_vendor_command_set_link(psoc, vdev_id, (((1 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32), (0 as u8), ((active_link_bitmap) as u16), (0 as u16));
            }
        }
    } // label: release_vdev_ref
    wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
    return status;
    0 as u32
}

// source line 9800
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_update_mlo_links_based_on_linkid(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut num_links: u8, mut link_id_list: *mut u8, mut config_state_list: *mut u32) -> u32 {
    let mut idx: u8 = 0 as u8;
    let mut link: u8 = 0 as u8;
    let mut active_vdev_cnt: u8 = 0 as u8;
    let mut inactive_vdev_cnt: u8 = 0 as u8;
    let mut ml_vdev_cnt: u16 = 0 as u16;
    let mut vdev_lst: [*mut wlan_objmgr_vdev; 2] = core::mem::zeroed::<[*mut wlan_objmgr_vdev; 2]>();
    let mut active_vdev_lst: [u8; 2] = core::mem::zeroed::<[u8; 2]>();
    let mut inactive_vdev_lst: [u8; 2] = core::mem::zeroed::<[u8; 2]>();
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut link_id: u8 = 0 as u8;
    let mut num_links_to_disable: u8 = 0 as u8;
    let mut num_matched_linkid: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    let mut num_ml_sta: u8 = 0 as u8;
    let mut num_disabled_ml_sta: u8 = 0 as u8;
    let mut num_non_ml: u8 = 0 as u8;
    let mut ml_sta_vdev_lst: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut ml_freq_lst: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut active_link_bitmap: u32 = 0 as u32;
    let mut inactive_link_bitmap: u32 = 0 as u32;
    '__lbl_release_vdev_ref: {
        '__lbl_release_ml_vdev_ref: {
            active_vdev_cnt = (0 as u8);
            inactive_vdev_cnt = (0 as u8);
            ml_vdev_cnt = (0 as u16);
            vdev_lst = { let mut __init: [*mut wlan_objmgr_vdev; 2] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
__init };
            active_vdev_lst = { let mut __init: [u8; 2] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
            inactive_vdev_lst = { let mut __init: [u8; 2] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
            num_links_to_disable = (0 as u8);
            num_matched_linkid = (0 as u8);
            status = (((16 as i32)) as u32);
            num_ml_sta = (0 as u8);
            num_disabled_ml_sta = (0 as u8);
            num_non_ml = (0 as u8);
            ml_sta_vdev_lst = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
            ml_freq_lst = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
            active_link_bitmap = (0 as u32);
            inactive_link_bitmap = (0 as u32);
            {
                idx = (0 as u8);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                    if !(((((idx) as i32)) < (((num_links) as i32)))) { break '__kf_loop_1; }
                    if (((*(config_state_list).wrapping_offset((idx) as isize))) == ((0 as u32))) {
                        { let __old = num_links_to_disable; let __nv = (__old).wrapping_add(1); num_links_to_disable = __nv; __old };
                    }
                }
            }
            if ((((num_links_to_disable) as i32)) == (((num_links) as i32))) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev: %d num_links_to_disable: %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((num_links_to_disable) as i32));
                return (((16 as i32)) as u32);
            }
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((24 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev: %d vdev not found\0".as_ptr()) as *const u8), ((b"policy_mgr_update_mlo_links_based_on_linkid\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                return (((16 as i32)) as u32);
            }
            if (!(wlan_cm_is_vdev_connected(vdev))) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev: %d is not in connected state\0".as_ptr()) as *const u8), ((b"policy_mgr_update_mlo_links_based_on_linkid\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                break '__lbl_release_vdev_ref;
            }
            if (!(wlan_vdev_mlme_is_mlo_vdev(vdev))) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev:%d is not mlo vdev\0".as_ptr()) as *const u8), ((b"policy_mgr_update_mlo_links_based_on_linkid\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                break '__lbl_release_vdev_ref;
            }
            pm_ctx = policy_mgr_get_context(psoc);
            if (!(!(pm_ctx).is_null())) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pm context\0".as_ptr()) as *const u8), ((b"policy_mgr_update_mlo_links_based_on_linkid\0".as_ptr()) as *const u8));
                break '__lbl_release_vdev_ref;
            }
            mlo_get_ml_vdev_list(vdev, (((&raw mut (ml_vdev_cnt))) as *mut u16), (((&raw mut (vdev_lst))) as *mut *mut wlan_objmgr_vdev));
            {
                idx = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                    if !(((((idx) as i32)) < (((ml_vdev_cnt) as i32)))) { break '__kf_loop_2; }
                    link_id = wlan_vdev_get_link_id((*((((&raw mut (vdev_lst))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((idx) as isize)));
                    {
                        link = (0 as u8);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = link; let __nv = (__old).wrapping_add(1); link = __nv; __old }; }
                            if !(((((link) as i32)) < (((num_links) as i32)))) { break '__kf_loop_3; }
                            if (((((*(link_id_list).wrapping_offset((link) as isize))) as i32)) == (((link_id) as i32))) {
                                { let __old = num_matched_linkid; let __nv = (__old).wrapping_add(1); num_matched_linkid = __nv; __old };
                                __qdf_trace_noop((((79 as i32)) as u32), ((b"link id:%d match\0".as_ptr()) as *const u8), ((link_id) as i32));
                                if ((*(config_state_list).wrapping_offset((link) as isize))) != 0 {
                                    (*((((&raw mut (active_vdev_lst))) as *mut u8)).wrapping_offset((active_vdev_cnt) as isize)) = wlan_vdev_get_id((*((((&raw mut (vdev_lst))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((idx) as isize)));
                                    { let __old = active_link_bitmap; let __nv = (__old | ((((((1 as i32)) << ((((link_id) as i32)) as u32))) as u32))); active_link_bitmap = __nv; __nv };
                                    { let __old = active_vdev_cnt; let __nv = (__old).wrapping_add(1); active_vdev_cnt = __nv; __old };
                                } else {
                                    (*((((&raw mut (inactive_vdev_lst))) as *mut u8)).wrapping_offset((inactive_vdev_cnt) as isize)) = wlan_vdev_get_id((*((((&raw mut (vdev_lst))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((idx) as isize)));
                                    { let __old = inactive_link_bitmap; let __nv = (__old | ((((((1 as i32)) << ((((link_id) as i32)) as u32))) as u32))); inactive_link_bitmap = __nv; __nv };
                                    { let __old = inactive_vdev_cnt; let __nv = (__old).wrapping_add(1); inactive_vdev_cnt = __nv; __old };
                                }
                            }
                        }
                    }
                }
            }
            __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev: %d, active links: %d, ml count: %d, active count: %d, inactive count: %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((num_links) as i32), ((ml_vdev_cnt) as i32), ((active_vdev_cnt) as i32), ((inactive_vdev_cnt) as i32));
            if ((((num_links) as i32)) != (((num_matched_linkid) as i32))) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"invalid link id(s), num_matched_linkid: %d\0".as_ptr()) as *const u8), ((num_matched_linkid) as i32));
                break '__lbl_release_ml_vdev_ref;
            }
            if (((((active_vdev_cnt) as i32)) != 0) && ((((policy_mgr_is_emlsr_sta_concurrency_present(psoc)) as i32)) != 0)) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev: %d emlsr sta conn present\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                if ((((active_vdev_cnt) as i32)) == ((1 as i32))) {
                    status = (0 as u32);
                }
                break '__lbl_release_ml_vdev_ref;
            }
            policy_mgr_get_ml_sta_info(pm_ctx, (((&raw mut (num_ml_sta))) as *mut u8), (((&raw mut (num_disabled_ml_sta))) as *mut u8), (((&raw mut (ml_sta_vdev_lst))) as *mut u8), (((&raw mut (ml_freq_lst))) as *mut u32), (((&raw mut (num_non_ml))) as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
            __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev %d: num_ml_sta %d disabled %d num_non_ml: %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((num_ml_sta) as i32), ((num_disabled_ml_sta) as i32), ((num_non_ml) as i32));
            if (((((!((num_ml_sta) != 0))) || (((((num_ml_sta) as i32)) < ((2 as i32)))))) || (((((num_ml_sta) as i32)) > ((4 as i32))))) {
                break '__lbl_release_ml_vdev_ref;
            }
            if (!((num_disabled_ml_sta) != 0)) {
                if (((((active_vdev_cnt) as i32)) != 0) && ((!((inactive_vdev_cnt) != 0)))) {
                    status = (0 as u32);
                    break '__lbl_release_ml_vdev_ref;
                }
                if (((((active_vdev_cnt) as i32)) != 0) && ((((inactive_vdev_cnt) as i32)) != 0)) {
                    status = policy_mgr_mlo_sta_set_link_ext(psoc, (((1 as i32)) as u32), (((6 as i32)) as u32), active_vdev_cnt, (((&raw mut (active_vdev_lst))) as *mut u8), inactive_vdev_cnt, (((&raw mut (inactive_vdev_lst))) as *mut u8));
                    break '__lbl_release_ml_vdev_ref;
                }
            } else {
                if (((((active_vdev_cnt) as i32)) != 0) && ((!(policy_mgr_sta_ml_link_enable_allowed(psoc, num_disabled_ml_sta, num_ml_sta, (((&raw mut (ml_freq_lst))) as *mut u32), (((&raw mut (ml_sta_vdev_lst))) as *mut u8)))))) {
                    __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev %d: link enable not allowed\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                    break '__lbl_release_ml_vdev_ref;
                }
                if (((((active_vdev_cnt) as i32)) != 0) && ((((inactive_vdev_cnt) as i32)) != 0)) {
                    status = policy_mgr_mlo_sta_set_link_ext(psoc, (((1 as i32)) as u32), (((6 as i32)) as u32), active_vdev_cnt, (((&raw mut (active_vdev_lst))) as *mut u8), inactive_vdev_cnt, (((&raw mut (inactive_vdev_lst))) as *mut u8));
                } else {
                    if (((((active_vdev_cnt) as i32)) != 0) && ((!((inactive_vdev_cnt) != 0)))) {
                        status = policy_mgr_mlo_sta_set_link(psoc, (((2 as i32)) as u32), (((1 as i32)) as u32), active_vdev_cnt, (((&raw mut (active_vdev_lst))) as *mut u8));
                    }
                }
            }
        } // label: release_ml_vdev_ref
        {
            idx = (0 as u8);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                if !(((((idx) as i32)) < (((ml_vdev_cnt) as i32)))) { break '__kf_loop_4; }
                mlo_release_vdev_ref((*((((&raw mut (vdev_lst))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((idx) as isize)));
            }
        }
    } // label: release_vdev_ref
    wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
    return status;
    0 as u32
}

// source line 9995
unsafe extern "C" fn policy_mgr_process_mlo_sta_dynamic_force_num_link(mut psoc: *mut wlan_objmgr_psoc, mut reason: u32, mut mode: u32, mut num_mlo_vdev: u8, mut mlo_vdev_lst: *mut u8, mut force_active_cnt: u8) -> u32 {
    let mut req: *mut mlo_link_set_active_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_set_active_req);
    let mut status: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (!((num_mlo_vdev) != 0)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid 0 num_mlo_vdev\0".as_ptr()) as *const u8), ((b"policy_mgr_process_mlo_sta_dynamic_force_num_link\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_process_mlo_sta_dynamic_force_num_link\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    req = ((__qdf_mem_malloc((160u64), ((b"policy_mgr_process_mlo_sta_dynamic_force_num_link\0".as_ptr()) as *const u8), (((10017 as i32)) as u32))) as *mut mlo_link_set_active_req);
    if (!(!(req).is_null())) {
        return (((2 as i32)) as u32);
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (*(mlo_vdev_lst).wrapping_offset(((0 as i32)) as isize)), (((24 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d: invalid vdev\0".as_ptr()) as *const u8), ((b"policy_mgr_process_mlo_sta_dynamic_force_num_link\0".as_ptr()) as *const u8), (((*(mlo_vdev_lst).wrapping_offset(((0 as i32)) as isize))) as i32));
        __qdf_mem_free(((req) as *mut core::ffi::c_void));
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev %d: mode %d num_mlo_vdev %d reason %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), mode, ((num_mlo_vdev) as i32), reason);
    ((*(req)).ctx).vdev = vdev;
    ((*(req)).param).reason = reason;
    ((*(req)).param).force_mode = mode;
    ((*(req)).ctx).set_mlo_link_cb = Some(policy_mgr_handle_link_enable_disable_resp);
    ((*(req)).ctx).validate_set_mlo_link_cb = Some(policy_mgr_validate_set_mlo_link_cb);
    ((*(req)).ctx).cb_arg = ((req) as *mut core::ffi::c_void);
    policy_mgr_fill_ml_active_link_vdev_bitmap(req, mlo_vdev_lst, ((num_mlo_vdev) as u32));
    (*(pm_ctx)).active_vdev_bitmap = (*((((&raw mut ((*(req)).param).vdev_bitmap)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    (*(pm_ctx)).inactive_vdev_bitmap = (*((((&raw mut ((*(req)).param).vdev_bitmap)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
    ((*(req)).param).num_link_entry = (((1 as i32)) as u32);
    ((*((((&raw mut ((*(req)).param).link_num)) as *mut mlo_link_num_param)).wrapping_offset(((0 as i32)) as isize))).num_of_link = ((force_active_cnt) as u32);
    (((*(req)).param).control_flags).dynamic_force_link_num = ((1 as i32)) != 0;
    if ml_is_nlink_service_supported(psoc) {
        status = policy_mgr_mlo_sta_set_link_by_linkid(psoc, vdev, reason, mode, ((((*((((&raw mut ((*(req)).param).link_num)) as *mut mlo_link_num_param)).wrapping_offset(((0 as i32)) as isize))).num_of_link) as u8), num_mlo_vdev, mlo_vdev_lst, (0 as u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
        __qdf_mem_free(((req) as *mut core::ffi::c_void));
        wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
        if ((status) != ((((24 as i32)) as u32))) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: set_link_by_linkid status %d\0".as_ptr()) as *const u8), ((b"policy_mgr_process_mlo_sta_dynamic_force_num_link\0".as_ptr()) as *const u8), status);
            return status;
        }
        return (0 as u32);
    }
    policy_mgr_set_link_in_progress(pm_ctx, ((1 as i32)) != 0);
    status = mlo_ser_set_link_req(req);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d: Failed to set link mode %d num_mlo_vdev %d force_active_cnt: %d, reason %d\0".as_ptr()) as *const u8), ((b"policy_mgr_process_mlo_sta_dynamic_force_num_link\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), mode, ((num_mlo_vdev) as i32), ((force_active_cnt) as i32), reason);
        __qdf_mem_free(((req) as *mut core::ffi::c_void));
        policy_mgr_set_link_in_progress(pm_ctx, ((0 as i32)) != 0);
    }
    wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
    return status;
}

// source line 10093
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_update_active_mlo_num_nlink(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut force_active_cnt: u8) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut iter: u8 = 0 as u8;
    let mut cnt: u8 = 0 as u8;
    let mut link_mac_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut link_bitmap: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    '__lbl_release_vdev_ref: {
        cnt = (0 as u8);
        link_bitmap = (0 as u32);
        status = (((16 as i32)) as u32);
        if (((((policy_mgr_is_emlsr_sta_concurrency_present(psoc)) as i32)) != 0) && ((!(wlan_mlme_is_aux_emlsr_support(psoc))))) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"Concurrency exists, cannot enter EMLSR mode\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((24 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_id: %d vdev not found\0".as_ptr()) as *const u8), ((b"policy_mgr_update_active_mlo_num_nlink\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            return (((16 as i32)) as u32);
        }
        if ((wlan_vdev_mlme_get_opmode(vdev)) != ((0 as u32))) {
            break '__lbl_release_vdev_ref;
        }
        if (!(wlan_cm_is_vdev_connected(vdev))) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is not in connected state\0".as_ptr()) as *const u8), ((b"policy_mgr_update_active_mlo_num_nlink\0".as_ptr()) as *const u8));
            break '__lbl_release_vdev_ref;
        }
        if (!(wlan_vdev_mlme_is_mlo_vdev(vdev))) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is not mlo vdev\0".as_ptr()) as *const u8), ((b"policy_mgr_update_active_mlo_num_nlink\0".as_ptr()) as *const u8));
            break '__lbl_release_vdev_ref;
        }
        __qdf_trace_noop((((79 as i32)) as u32), ((b"Num active links: %d\0".as_ptr()) as *const u8), ((force_active_cnt) as i32));
        link_info = (((((((&raw mut (*((*((*(vdev)).mlo_dev_ctx)).link_ctx)).links_info)) as *mut mlo_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut mlo_link_info);
        {
            iter = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = iter; let __nv = (__old).wrapping_add(1); iter = __nv; __old }; }
                if !(((((iter) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
                if ((((cnt) as i32)) >= (((force_active_cnt) as i32))) {
                    break '__kf_loop_1;
                }
                if (((((*(link_info)).link_id) as i32)) == ((255 as i32))) {
                    { let __old = link_info; let __nv = (__old).wrapping_offset(1); link_info = __nv; __old };
                    continue '__kf_loop_1;
                }
                if qdf_is_macaddr_zero((((((&raw mut (*(link_info)).ap_link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                    { let __old = link_info; let __nv = (__old).wrapping_offset(1); link_info = __nv; __old };
                    continue '__kf_loop_1;
                }
                if (((((*(link_info)).vdev_id) as i32)) == ((255 as i32))) {
                    { let __old = link_info; let __nv = (__old).wrapping_offset(1); link_info = __nv; __old };
                    continue '__kf_loop_1;
                }
                link_mac_addr = (((((((&raw mut ((*(link_info)).link_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
                __qdf_trace_noop((((79 as i32)) as u32), ((b"linkid %d freq %d link addr: %pM\0".as_ptr()) as *const u8), (((*(link_info)).link_id) as i32), (((*(link_info)).chan_freq) as i32), link_mac_addr);
                { let __old = link_bitmap; let __nv = (__old | ((((((1 as i32)) << (((((*(link_info)).link_id) as i32)) as u32))) as u32))); link_bitmap = __nv; __nv };
                { let __old = link_info; let __nv = (__old).wrapping_offset(1); link_info = __nv; __old };
            }
        }
        __qdf_trace_noop((((79 as i32)) as u32), ((b"link_bitmap: %d, force_active_cnt: %d\0".as_ptr()) as *const u8), link_bitmap, ((force_active_cnt) as i32));
        status = ml_nlink_vendor_command_set_link(psoc, vdev_id, (((2 as i32)) as u32), (((1 as i32)) as u32), (((3 as i32)) as u32), force_active_cnt, ((link_bitmap) as u16), (0 as u16));
    } // label: release_vdev_ref
    wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
    return status;
    0 as u32
}

// source line 10176
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_update_active_mlo_num_links(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut force_active_cnt: u8) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut num_ml_sta: u8 = 0 as u8;
    let mut num_disabled_ml_sta: u8 = 0 as u8;
    let mut num_non_ml: u8 = 0 as u8;
    let mut num_enabled_ml_sta: u8 = 0 as u8;
    let mut conn_count: u8 = 0 as u8;
    let mut ml_sta_vdev_lst: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut ml_freq_lst: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut status: u32 = 0 as u32;
    '__lbl_release_vdev_ref: {
        '__lbl_set_link: {
            num_ml_sta = (0 as u8);
            num_disabled_ml_sta = (0 as u8);
            num_non_ml = (0 as u8);
            num_enabled_ml_sta = (0 as u8);
            ml_sta_vdev_lst = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
            ml_freq_lst = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
            status = (((16 as i32)) as u32);
            if policy_mgr_is_emlsr_sta_concurrency_present(psoc) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"Concurrency exists, cannot enter EMLSR mode\0".as_ptr()) as *const u8));
                return (((16 as i32)) as u32);
            }
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((24 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_id: %d vdev not found\0".as_ptr()) as *const u8), ((b"policy_mgr_update_active_mlo_num_links\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                return (((16 as i32)) as u32);
            }
            if ((wlan_vdev_mlme_get_opmode(vdev)) != ((0 as u32))) {
                break '__lbl_release_vdev_ref;
            }
            if (!(wlan_cm_is_vdev_connected(vdev))) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is not in connected state\0".as_ptr()) as *const u8), ((b"policy_mgr_update_active_mlo_num_links\0".as_ptr()) as *const u8));
                break '__lbl_release_vdev_ref;
            }
            if (!(wlan_vdev_mlme_is_mlo_vdev(vdev))) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is not mlo vdev\0".as_ptr()) as *const u8), ((b"policy_mgr_update_active_mlo_num_links\0".as_ptr()) as *const u8));
                break '__lbl_release_vdev_ref;
            }
            pm_ctx = policy_mgr_get_context(psoc);
            if (!(!(pm_ctx).is_null())) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_update_active_mlo_num_links\0".as_ptr()) as *const u8));
                break '__lbl_release_vdev_ref;
            }
            conn_count = ((policy_mgr_get_connection_count(psoc)) as u8);
            policy_mgr_get_ml_sta_info(pm_ctx, (((&raw mut (num_ml_sta))) as *mut u8), (((&raw mut (num_disabled_ml_sta))) as *mut u8), (((&raw mut (ml_sta_vdev_lst))) as *mut u8), (((&raw mut (ml_freq_lst))) as *mut u32), (((&raw mut (num_non_ml))) as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
            __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev %d: num_ml_sta %d disabled %d num_non_ml: %d conn cout %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((num_ml_sta) as i32), ((num_disabled_ml_sta) as i32), ((num_non_ml) as i32), ((conn_count) as i32));
            if (((!((num_ml_sta) != 0))) || (((((num_ml_sta) as i32)) > ((4 as i32))))) {
                break '__lbl_release_vdev_ref;
            }
            if ((((force_active_cnt) as i32)) == ((1 as i32))) {
                break '__lbl_set_link;
            }
            num_enabled_ml_sta = num_ml_sta;
            if ((((num_ml_sta) as i32)) >= (((num_disabled_ml_sta) as i32))) {
                num_enabled_ml_sta = ((((((num_ml_sta) as i32)).wrapping_sub(((num_disabled_ml_sta) as i32)))) as u8);
            }
            if ((((force_active_cnt) as i32)) >= ((2 as i32))) {
                if ((((num_ml_sta) as i32)) < ((2 as i32))) {
                    __qdf_trace_noop((((79 as i32)) as u32), ((b"num_ml_sta %d < 2, can't force active cnt %d\0".as_ptr()) as *const u8), ((num_ml_sta) as i32), ((force_active_cnt) as i32));
                    break '__lbl_release_vdev_ref;
                }
                if ((((((num_enabled_ml_sta) as i32)) < ((2 as i32)))) && (((((conn_count) as i32)) > (((num_enabled_ml_sta) as i32))))) {
                    __qdf_trace_noop((((79 as i32)) as u32), ((b"enabled link num %d < 2, concurrent conn present %d\0".as_ptr()) as *const u8), ((num_enabled_ml_sta) as i32), ((conn_count) as i32));
                    break '__lbl_release_vdev_ref;
                }
                if policy_mgr_is_ml_sta_links_in_mcc(psoc, (((&raw mut (ml_freq_lst))) as *mut u32), (((&raw mut (ml_sta_vdev_lst))) as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), num_ml_sta, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32)) {
                    __qdf_trace_noop((((79 as i32)) as u32), ((b"enabled links are mcc, concurrency disallow\0".as_ptr()) as *const u8));
                    break '__lbl_release_vdev_ref;
                }
            }
            if ((((((force_active_cnt) as i32)) == ((2 as i32)))) && (((((num_disabled_ml_sta) as i32)) == ((0 as i32))))) {
                break '__lbl_set_link;
            }
            if (!(policy_mgr_sta_ml_link_enable_allowed(psoc, num_disabled_ml_sta, num_ml_sta, (((&raw mut (ml_freq_lst))) as *mut u32), (((&raw mut (ml_sta_vdev_lst))) as *mut u8)))) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev %d: link enable not allowed\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                break '__lbl_release_vdev_ref;
            }
        } // label: set_link
        status = policy_mgr_mlo_sta_set_link(psoc, (((1 as i32)) as u32), (((5 as i32)) as u32), num_ml_sta, (((&raw mut (ml_sta_vdev_lst))) as *mut u8));
        if (((0 as u32)) != (status)) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"fail to send no force cmd for num_links:%d\0".as_ptr()) as *const u8), ((num_ml_sta) as i32));
            break '__lbl_release_vdev_ref;
        } else {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"clear force mode setting for num_links:%d\0".as_ptr()) as *const u8), ((num_ml_sta) as i32));
        }
        status = policy_mgr_process_mlo_sta_dynamic_force_num_link(psoc, (((1 as i32)) as u32), (((3 as i32)) as u32), num_ml_sta, (((&raw mut (ml_sta_vdev_lst))) as *mut u8), force_active_cnt);
        if (((0 as u32)) == (status)) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev %d: link enable allowed\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        }
    } // label: release_vdev_ref
    wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
    return status;
    0 as u32
}

// source line 10331
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_clear_ml_links_settings_in_fw_nlink(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    return ml_nlink_vendor_command_set_link(psoc, vdev_id, (0 as u32), (0 as u32), (0 as u32), (0 as u8), (0 as u16), (0 as u16));
}

// source line 10342
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_clear_ml_links_settings_in_fw(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut num_ml_sta: u8 = 0 as u8;
    let mut num_disabled_ml_sta: u8 = 0 as u8;
    let mut num_non_ml: u8 = 0 as u8;
    let mut ml_sta_vdev_lst: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut ml_freq_lst: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut num_link_to_no_force: u8 = 0 as u8;
    let mut num_active_ml_sta: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    '__lbl_release_vdev_ref: {
        num_ml_sta = (0 as u8);
        num_disabled_ml_sta = (0 as u8);
        num_non_ml = (0 as u8);
        ml_sta_vdev_lst = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        ml_freq_lst = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
        num_link_to_no_force = (0 as u8);
        num_active_ml_sta = (0 as u8);
        status = (((16 as i32)) as u32);
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((24 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev: %d vdev not found\0".as_ptr()) as *const u8), ((b"policy_mgr_clear_ml_links_settings_in_fw\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            return (((16 as i32)) as u32);
        }
        if ((wlan_vdev_mlme_get_opmode(vdev)) != ((0 as u32))) {
            break '__lbl_release_vdev_ref;
        }
        if (!(wlan_cm_is_vdev_connected(vdev))) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev: %d is not in connected state\0".as_ptr()) as *const u8), ((b"policy_mgr_clear_ml_links_settings_in_fw\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            break '__lbl_release_vdev_ref;
        }
        if (!(wlan_vdev_mlme_is_mlo_vdev(vdev))) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev: %d is not mlo vdev\0".as_ptr()) as *const u8), ((b"policy_mgr_clear_ml_links_settings_in_fw\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            break '__lbl_release_vdev_ref;
        }
        pm_ctx = policy_mgr_get_context(psoc);
        if (!(!(pm_ctx).is_null())) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev: %d Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_clear_ml_links_settings_in_fw\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            break '__lbl_release_vdev_ref;
        }
        policy_mgr_get_ml_sta_info(pm_ctx, (((&raw mut (num_ml_sta))) as *mut u8), (((&raw mut (num_disabled_ml_sta))) as *mut u8), (((&raw mut (ml_sta_vdev_lst))) as *mut u8), (((&raw mut (ml_freq_lst))) as *mut u32), (((&raw mut (num_non_ml))) as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
        __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev %d: num_ml_sta %d disabled %d num_non_ml: %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((num_ml_sta) as i32), ((num_disabled_ml_sta) as i32), ((num_non_ml) as i32));
        if (((((!((num_ml_sta) != 0))) || (((((num_ml_sta) as i32)) > ((4 as i32)))))) || (((((num_disabled_ml_sta) as i32)) > ((4 as i32))))) {
            break '__lbl_release_vdev_ref;
        }
        num_active_ml_sta = num_ml_sta;
        if ((((num_ml_sta) as i32)) >= (((num_disabled_ml_sta) as i32))) {
            num_active_ml_sta = ((((((num_ml_sta) as i32)).wrapping_sub(((num_disabled_ml_sta) as i32)))) as u8);
        }
        { let __old = num_link_to_no_force; let __nv = __old.wrapping_add(((((num_active_ml_sta) as i32)) as u8)); num_link_to_no_force = __nv; __nv };
        if policy_mgr_sta_ml_link_enable_allowed(psoc, num_disabled_ml_sta, num_ml_sta, (((&raw mut (ml_freq_lst))) as *mut u32), (((&raw mut (ml_sta_vdev_lst))) as *mut u8)) {
            { let __old = num_link_to_no_force; let __nv = __old.wrapping_add(((((num_disabled_ml_sta) as i32)) as u8)); num_link_to_no_force = __nv; __nv };
            __qdf_trace_noop((((79 as i32)) as u32), ((b"Link enable allowed, total num_links: %d\0".as_ptr()) as *const u8), ((num_link_to_no_force) as i32));
        }
        if ((((((num_link_to_no_force) as i32)) < ((1 as i32)))) || (((((num_link_to_no_force) as i32)) > ((4 as i32))))) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev %d: invalid num_link_to_no_force: %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((num_link_to_no_force) as i32));
            break '__lbl_release_vdev_ref;
        }
        status = policy_mgr_mlo_sta_set_link(psoc, (((1 as i32)) as u32), (((5 as i32)) as u32), num_link_to_no_force, (((&raw mut (ml_sta_vdev_lst))) as *mut u8));
        if (((0 as u32)) != (status)) {
            break '__lbl_release_vdev_ref;
        } else {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"clear user mode setting for num_links:%d\0".as_ptr()) as *const u8), ((num_link_to_no_force) as i32));
        }
        status = policy_mgr_process_mlo_sta_dynamic_force_num_link(psoc, (((1 as i32)) as u32), (((3 as i32)) as u32), num_link_to_no_force, (((&raw mut (ml_sta_vdev_lst))) as *mut u8), (0 as u8));
        if (((0 as u32)) == (status)) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"clear mixed mode setting for num_links:%d\0".as_ptr()) as *const u8), ((num_link_to_no_force) as i32));
        }
    } // label: release_vdev_ref
    wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
    return status;
    0 as u32
}

// source line 10443
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_validate_sta_start(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut link_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut allow: bool = ((1 as i32)) != 0;
    let mut info: [policy_mgr_conc_connection_info; 4] = core::mem::zeroed::<[policy_mgr_conc_connection_info; 4]>();
    let mut ml_vdev_list: [*mut wlan_objmgr_vdev; 2] = { let mut __init: [*mut wlan_objmgr_vdev; 2] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
__init };
    let mut ml_vdev_cnt: u16 = (0 as u16);
    let mut i: u8 = 0 as u8;
    let mut num_cxn_del: u8 = (0 as u8);
    let mut total_num_cxn_del: u8 = (0 as u8);
    let mut vdev_id: u8 = 0 as u8;
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid psoc\0".as_ptr()) as *const u8), ((b"policy_mgr_validate_sta_start\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pm_ctx\0".as_ptr()) as *const u8), ((b"policy_mgr_validate_sta_start\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if ((((wlan_vdev_mlme_get_opmode(vdev)) != ((0 as u32)))) || ((((wlan_vdev_mlme_is_mlo_link_vdev(vdev)) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    }
    if ((policy_mgr_get_connection_count(psoc)) < ((((2 as i32)) as u32))) {
        return ((1 as i32)) != 0;
    }
    mlo_get_ml_vdev_list(vdev, (((&raw mut (ml_vdev_cnt))) as *mut u16), (((&raw mut (ml_vdev_list))) as *mut *mut wlan_objmgr_vdev));
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    vdev_id = wlan_vdev_get_id(vdev);
    num_cxn_del = (0 as u8);
    policy_mgr_store_and_del_conn_info_by_vdev_id(psoc, ((vdev_id) as u32), (((&raw mut (info))) as *mut policy_mgr_conc_connection_info), (((&raw mut (num_cxn_del))) as *mut u8));
    { let __old = total_num_cxn_del; let __nv = __old.wrapping_add(((((num_cxn_del) as i32)) as u8)); total_num_cxn_del = __nv; __nv };
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((ml_vdev_cnt) as i32)))) { break '__kf_loop_1; }
            link_vdev = (*((((&raw mut (ml_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize));
            if ((((!(link_vdev).is_null()) && (((link_vdev) != (vdev))))) && (((((total_num_cxn_del) as u64)) < ((4 as u64))))) {
                vdev_id = wlan_vdev_get_id(link_vdev);
                num_cxn_del = (0 as u8);
                policy_mgr_store_and_del_conn_info_by_vdev_id(psoc, ((vdev_id) as u32), (((((((&raw mut (info))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((total_num_cxn_del) as isize))) as *mut policy_mgr_conc_connection_info), (((&raw mut (num_cxn_del))) as *mut u8));
                { let __old = total_num_cxn_del; let __nv = __old.wrapping_add(((((num_cxn_del) as i32)) as u8)); total_num_cxn_del = __nv; __nv };
            }
        }
    }
    if ((((policy_mgr_get_connection_count(psoc)) > ((((1 as i32)) as u32)))) && ((!(policy_mgr_allow_concurrency(psoc, (0 as u32), (0 as u32), (0 as u32), (0 as u32), wlan_vdev_get_id(vdev)))))) {
        allow = ((0 as i32)) != 0;
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sta 3 port conc check fail, can't allow sta\0".as_ptr()) as *const u8), ((b"policy_mgr_validate_sta_start\0".as_ptr()) as *const u8));
    }
    if ((((total_num_cxn_del) as i32)) > ((0 as i32))) {
        policy_mgr_restore_deleted_conn_info(psoc, (((&raw mut (info))) as *mut policy_mgr_conc_connection_info), total_num_cxn_del);
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((ml_vdev_cnt) as i32)))) { break '__kf_loop_2; }
            if !((*((((&raw mut (ml_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))).is_null() {
                mlo_release_vdev_ref((*((((&raw mut (ml_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)));
            }
        }
    }
    return allow;
}

// source line 10612
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_p2p_p2p_conc_supported(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return wlan_mlme_get_p2p_p2p_conc_support(psoc);
}

// source line 10626
unsafe extern "C" fn policy_mgr_is_third_conn_sta_p2p_p2p_valid(mut psoc: *mut wlan_objmgr_psoc, mut new_conn_mode: u32) -> bool {
    let mut num_sta: i32 = 0 as i32;
    let mut num_go: i32 = 0 as i32;
    let mut num_cli: i32 = 0 as i32;
    num_sta = ((policy_mgr_mode_specific_connection_count(psoc, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) as i32);
    num_go = ((policy_mgr_mode_specific_connection_count(psoc, (((3 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) as i32);
    num_cli = ((policy_mgr_mode_specific_connection_count(psoc, (((2 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) as i32);
    if ((((((num_sta).wrapping_add(num_go))).wrapping_add(num_cli))) != ((2 as i32))) {
        return ((1 as i32)) != 0;
    }
    if ((((num_sta) == ((1 as i32)))) && (((new_conn_mode) == ((0 as u32))))) {
        return ((1 as i32)) != 0;
    }
    if (((((((((((((((((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode))) && ((((((3 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode))))) || ((((((((3 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode))) && ((((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode))))))) || ((((((((3 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode))) && ((((((3 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode))))))) || ((((((((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode))) && ((((((2 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode))))) || ((((((((2 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode))) && ((((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode))))))))) || ((((((((2 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode))) && ((((((2 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode))))))) || ((((((((((3 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode))) && ((((((2 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode))))) || ((((((((2 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode))) && ((((((3 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode))))))))) && (((num_sta) <= ((1 as i32))))) {
        if ((((((((new_conn_mode) == ((0 as u32)))) || (((new_conn_mode) == ((((2 as i32)) as u32)))))) || (((new_conn_mode) == ((((3 as i32)) as u32)))))) && ((!(policy_mgr_is_p2p_p2p_conc_supported(psoc))))) {
            return ((0 as i32)) != 0;
        }
    }
    return ((1 as i32)) != 0;
}

// source line 10780
#[inline(always)]
unsafe extern "C" fn policy_mgr_allow_passthru_concurrency(mut psoc: *mut wlan_objmgr_psoc, mut mode: u32, mut ch_freq: u32, mut pcl: *mut policy_mgr_pcl_list) -> bool {
    return ((1 as i32)) != 0;
}

// source line 10789
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_concurrency_allowed(mut psoc: *mut wlan_objmgr_psoc, mut mode: u32, mut ch_freq: u32, mut bw: u32, mut ext_flags: u32, mut pcl: *mut policy_mgr_pcl_list) -> bool {
    let mut num_connections: u32 = (0 as u32);
    let mut count: u32 = (0 as u32);
    let mut index: u32 = (0 as u32);
    let mut i: u32 = 0 as u32;
    let mut status: bool = ((0 as i32)) != 0;
    let mut r#match: bool = ((0 as i32)) != 0;
    let mut list: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut sta_sap_scc_on_dfs_chan: bool = false;
    let mut go_force_scc: bool = false;
    let mut chan_state: u32 = 0 as u32;
    let mut is_dfs_ch: bool = ((0 as i32)) != 0;
    let mut ch_params: ch_params = core::mem::zeroed::<ch_params>();
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_is_concurrency_allowed\0".as_ptr()) as *const u8));
        return status;
    }
    num_connections = policy_mgr_get_connection_count(psoc);
    if (((num_connections) != 0) && ((((policy_mgr_is_sub_20_mhz_enabled(psoc)) as i32)) != 0)) {
        __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"dont allow concurrency if Sub 20 MHz is enabled\0".as_ptr()) as *const u8));
        return status;
    }
    if policy_mgr_max_concurrent_connections_reached(psoc) {
        __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"Reached max concurrent connections: %d\0".as_ptr()) as *const u8), ((((*(pm_ctx)).cfg).max_conc_cxns) as i32));
        policy_mgr_validate_conn_info(psoc);
        return status;
    }
    if (ch_freq) != 0 {
        if (!(policy_mgr_allow_passthru_concurrency(psoc, mode, ch_freq, pcl))) {
            return status;
        }
        if wlan_reg_is_5ghz_ch_freq(ch_freq) {
            qdf_mem_zero((((((&raw mut (ch_params))) as *mut ch_params)) as *mut core::ffi::c_void), (((24u64)) as u32));
            (ch_params).ch_width = policy_mgr_get_ch_width(bw);
            chan_state = wlan_reg_get_5g_bonded_channel_state_for_pwrmode((*(pm_ctx)).pdev, ch_freq, (((&raw mut (ch_params))) as *mut ch_params), (0 as i32));
            if ((chan_state) == ((((2 as i32)) as u32))) {
                is_dfs_ch = ((1 as i32)) != 0;
            }
        }
        if (!(policy_mgr_allow_new_home_channel(psoc, mode, ch_freq, num_connections, is_dfs_ch, ext_flags))) {
            return status;
        }
        if (!(policy_mgr_is_5g_channel_allowed(psoc, ch_freq, (((&raw mut (list))) as *mut u32), (((3 as i32)) as u32)))) {
            return status;
        }
        if (!(policy_mgr_is_5g_channel_allowed(psoc, ch_freq, (((&raw mut (list))) as *mut u32), (((1 as i32)) as u32)))) {
            return status;
        }
        if (!(policy_mgr_is_6g_channel_allowed(psoc, mode, ch_freq))) {
            return status;
        }
        sta_sap_scc_on_dfs_chan = policy_mgr_is_sta_sap_scc_allowed_on_dfs_chan(psoc);
        go_force_scc = policy_mgr_go_scc_enforced(psoc);
        if ((((((mode) == ((((1 as i32)) as u32)))) || (((mode) == ((((3 as i32)) as u32)))))) && ((((((!(sta_sap_scc_on_dfs_chan))) || ((!(policy_mgr_is_sta_sap_scc(psoc, ch_freq, ((0 as i32)) != 0)))))) || ((((!(go_force_scc))) && (((mode) == ((((3 as i32)) as u32))))))))) {
            if is_dfs_ch {
                r#match = policy_mgr_disallow_mcc(psoc, ch_freq);
            }
        }
        if (((1 as i32)) == (((r#match) as i32))) {
            __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"No MCC, SAP/GO about to come up on DFS channel\0".as_ptr()) as *const u8));
            return status;
        }
        if ((((((policy_mgr_is_hw_dbs_capable(psoc)) as i32)) != ((1 as i32)))) && ((num_connections) != 0)) {
            if wlan_reg_is_24ghz_ch_freq(ch_freq) {
                if policy_mgr_is_sap_p2pgo_on_dfs(psoc) {
                    __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"MCC not allowed: SAP/P2PGO on DFS\0".as_ptr()) as *const u8));
                    return status;
                }
            }
        }
    }
    if ((((mode) == ((0 as u32)))) && ((!(policy_mgr_allow_sta_concurrency(psoc, ch_freq, ext_flags))))) {
        return status;
    }
    if (!(policy_mgr_allow_sap_go_concurrency(psoc, mode, ch_freq, (((255 as i32)) as u32)))) {
        __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"This concurrency combination is not allowed\0".as_ptr()) as *const u8));
        return status;
    }
    if (((((((ch_freq) != 0) && (((mode) == ((((3 as i32)) as u32)))))) && ((num_connections) != 0))) && ((!(policy_mgr_is_p2p_p2p_conc_supported(psoc))))) {
        index = (0 as u32);
        count = policy_mgr_mode_specific_connection_count(psoc, (((3 as i32)) as u32), (((&raw mut (list))) as *mut u32));
        qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
        '__kf_loop_1: while ((index) < (count)) {
            if wlan_reg_is_same_band_freqs(ch_freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list))) as *mut u32)).wrapping_offset((index) as isize))) as isize))).freq) {
                __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"Don't allow P2P GO on same band\0".as_ptr()) as *const u8));
                qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
                return status;
            }
            { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
        }
        qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    }
    if (!(policy_mgr_allow_wapi_concurrency(pm_ctx))) {
        __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"Don't allow new conn when wapi security conn existing\0".as_ptr()) as *const u8));
        return status;
    }
    if (!(policy_mgr_is_third_conn_sta_p2p_p2p_valid(psoc, mode))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Don't allow third connection as GO or GC or STA with old fw\0".as_ptr()) as *const u8), ((b"policy_mgr_is_concurrency_allowed\0".as_ptr()) as *const u8));
        return status;
    }
    if ((((((mode) == ((((1 as i32)) as u32)))) && (!(pcl).is_null()))) && ((((wlan_reg_is_dfs_for_freq((*(pm_ctx)).pdev, ch_freq)) as i32)) != 0)) {
        {
            i = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(pcl)).pcl_len))) { break '__kf_loop_2; }
                if (((*((((&raw mut (*(pcl)).pcl_list)) as *mut u32)).wrapping_offset((i) as isize))) == (ch_freq)) {
                    status = ((1 as i32)) != 0;
                    break '__kf_loop_2;
                }
            }
        }
        if (!(status)) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SAP channel %d Not present in PCL\0".as_ptr()) as *const u8), ((b"policy_mgr_is_concurrency_allowed\0".as_ptr()) as *const u8), ch_freq);
            return status;
        }
    }
    status = ((1 as i32)) != 0;
    return status;
}

// source line 10967
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_allow_concurrency(mut psoc: *mut wlan_objmgr_psoc, mut mode: u32, mut ch_freq: u32, mut bw: u32, mut ext_flags: u32, mut vdev_id: u8) -> bool {
    let mut status: u32 = 0 as u32;
    let mut pcl: policy_mgr_pcl_list = core::mem::zeroed::<policy_mgr_pcl_list>();
    let mut allowed: bool = false;
    let mut i: u8 = (0 as u8);
    qdf_mem_zero((((((&raw mut (pcl))) as *mut policy_mgr_pcl_list)) as *mut core::ffi::c_void), (((516u64)) as u32));
    status = policy_mgr_get_pcl(psoc, mode, (((&raw mut (pcl).pcl_list)) as *mut u32), (((&raw mut (pcl).pcl_len)) as *mut u32), (((&raw mut (pcl).weight_list)) as *mut u8), (((102 as u64)) as u32), vdev_id);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: disallow connection:%d\0".as_ptr()) as *const u8), ((b"policy_mgr_allow_concurrency\0".as_ptr()) as *const u8), status);
        return ((0 as i32)) != 0;
    }
    allowed = policy_mgr_is_concurrency_allowed(psoc, mode, ch_freq, bw, ext_flags, (((&raw mut (pcl))) as *mut policy_mgr_pcl_list));
    if (((((allowed) as i32)) != 0) && (((policy_mgr_get_connection_count(psoc)) == ((((3 as i32)) as u32))))) {
        allowed = policy_mgr_is_concurrency_allowed_4_port(psoc, mode, ch_freq, pcl);
    }
    if (((((((allowed) as i32)) != 0) && (((policy_mgr_get_connection_count(psoc)) == ((((4 as i32)) as u32)))))) && ((((((wlan_nan_is_sta_sap_nan_allowed(psoc)) as i32)) != 0) || ((((wlan_nan_is_sta_p2p_ndp_supported(psoc)) as i32)) != 0)))) {
        if ((mode) == ((((4 as i32)) as u32))) {
            return ((1 as i32)) != 0;
        } else {
            if ((((mode) == ((((1 as i32)) as u32)))) || (((mode) == ((((3 as i32)) as u32))))) {
                {
                    i = (0 as u8);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((pcl).pcl_len))) { break '__kf_loop_1; }
                        if ((ch_freq) == ((*((((&raw mut (pcl).pcl_list)) as *mut u32)).wrapping_offset((i) as isize)))) {
                            return ((1 as i32)) != 0;
                        }
                    }
                }
            }
        }
    }
    return allowed;
}

// source line 11013
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_allow_concurrency_csa(mut psoc: *mut wlan_objmgr_psoc, mut mode: u32, mut ch_freq: u32, mut bw: u32, mut vdev_id: u32, mut forced: bool, mut reason: u32) -> bool {
    let mut allow: bool = ((0 as i32)) != 0;
    let mut info: [policy_mgr_conc_connection_info; 4] = core::mem::zeroed::<[policy_mgr_conc_connection_info; 4]>();
    let mut info_sap: [policy_mgr_conc_connection_info; 4] = core::mem::zeroed::<[policy_mgr_conc_connection_info; 4]>();
    let mut info_go: [policy_mgr_conc_connection_info; 4] = core::mem::zeroed::<[policy_mgr_conc_connection_info; 4]>();
    let mut num_cxn_del: u8 = (0 as u8);
    let mut num_cxn_del_sap: u8 = (0 as u8);
    let mut num_cxn_del_go: u8 = (0 as u8);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut old_ch_freq: u32 = 0 as u32;
    let mut conc_ext_flags: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_allow_concurrency_csa\0".as_ptr()) as *const u8));
        return allow;
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"check concurrency_csa vdev:%d ch %d bw %d, forced %d, reason %d\0".as_ptr()) as *const u8), vdev_id, ch_freq, bw, ((forced) as i32), reason);
    status = policy_mgr_get_chan_by_session_id(psoc, ((vdev_id) as u8), (((&raw mut (old_ch_freq))) as *mut u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get channel for vdev:%d\0".as_ptr()) as *const u8), ((b"policy_mgr_allow_concurrency_csa\0".as_ptr()) as *const u8), vdev_id);
        return allow;
    }
    qdf_mem_zero((((((&raw mut (info))) as *mut policy_mgr_conc_connection_info)) as *mut core::ffi::c_void), (((144u64)) as u32));
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    if (((((forced) as i32)) != 0) && (((((reason) == ((((6 as i32)) as u32)))) || (((reason) == ((((10 as i32)) as u32))))))) {
        policy_mgr_store_and_del_conn_info_by_chan_and_mode(psoc, old_ch_freq, mode, (((&raw mut (info))) as *mut policy_mgr_conc_connection_info), (((&raw mut (num_cxn_del))) as *mut u8));
    } else {
        policy_mgr_store_and_del_conn_info_by_vdev_id(psoc, vdev_id, (((&raw mut (info))) as *mut policy_mgr_conc_connection_info), (((&raw mut (num_cxn_del))) as *mut u8));
    }
    if policy_mgr_is_3vifs_mcc_to_scc_enabled(psoc) {
        if ((reason) == ((((5 as i32)) as u32))) {
            policy_mgr_store_and_del_conn_info_by_chan_and_mode(psoc, old_ch_freq, (((1 as i32)) as u32), (((&raw mut (info_sap))) as *mut policy_mgr_conc_connection_info), (((&raw mut (num_cxn_del_sap))) as *mut u8));
            policy_mgr_store_and_del_conn_info_by_chan_and_mode(psoc, old_ch_freq, (((3 as i32)) as u32), (((&raw mut (info_go))) as *mut policy_mgr_conc_connection_info), (((&raw mut (num_cxn_del_go))) as *mut u8));
        }
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, ((vdev_id) as u8), (((24 as i32)) as u32));
    conc_ext_flags = policy_mgr_get_conc_ext_flags(vdev, ((0 as i32)) != 0);
    allow = policy_mgr_allow_concurrency(psoc, mode, ch_freq, bw, conc_ext_flags, ((vdev_id) as u8));
    if !(vdev).is_null() {
        wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
    }
    if ((((num_cxn_del) as i32)) > ((0 as i32))) {
        policy_mgr_restore_deleted_conn_info(psoc, (((&raw mut (info))) as *mut policy_mgr_conc_connection_info), num_cxn_del);
    }
    if policy_mgr_is_3vifs_mcc_to_scc_enabled(psoc) {
        if ((((num_cxn_del_sap) as i32)) > ((0 as i32))) {
            policy_mgr_restore_deleted_conn_info(psoc, (((&raw mut (info_sap))) as *mut policy_mgr_conc_connection_info), num_cxn_del_sap);
        }
        if ((((num_cxn_del_go) as i32)) > ((0 as i32))) {
            policy_mgr_restore_deleted_conn_info(psoc, (((&raw mut (info_go))) as *mut policy_mgr_conc_connection_info), num_cxn_del_go);
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    if (!(allow)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CSA concurrency check failed\0".as_ptr()) as *const u8), ((b"policy_mgr_allow_concurrency_csa\0".as_ptr()) as *const u8));
    }
    return allow;
}

// source line 11128
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_concurrency_mode(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_concurrency_mode\0".as_ptr()) as *const u8));
        return (((1 as i32)) as u32);
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"concurrency_mode: 0x%x\0".as_ptr()) as *const u8), (*(pm_ctx)).concurrency_mode);
    return (*(pm_ctx)).concurrency_mode;
}

// source line 11144
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_set_user_cfg(mut psoc: *mut wlan_objmgr_psoc, mut user_cfg: *mut policy_mgr_user_cfg) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid context\0".as_ptr()) as *const u8), ((b"policy_mgr_set_user_cfg\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!(!(user_cfg).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid User Config\0".as_ptr()) as *const u8), ((b"policy_mgr_set_user_cfg\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(pm_ctx)).user_cfg = (*(user_cfg));
    __qdf_trace_noop((((79 as i32)) as u32), ((b"dbs_selection_plcy 0x%x\0".as_ptr()) as *const u8), ((*(pm_ctx)).cfg).dbs_selection_plcy);
    __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev_priority_list 0x%x\0".as_ptr()) as *const u8), ((*(pm_ctx)).cfg).vdev_priority_list);
    (*(pm_ctx)).cur_conc_system_pref = ((*(pm_ctx)).cfg).sys_pref;
    return (0 as u32);
}

// source line 11170
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_will_freq_lead_to_mcc(mut psoc: *mut wlan_objmgr_psoc, mut freq: u32) -> bool {
    let mut is_mcc: bool = ((0 as i32)) != 0;
    let mut conn_index: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_will_freq_lead_to_mcc\0".as_ptr()) as *const u8));
        return is_mcc;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        conn_index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }; }
            if !(((conn_index) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if (((((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0) && (((freq) != (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).freq))))) && ((((policy_mgr_2_freq_always_on_same_mac(psoc, freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).freq)) as i32)) != 0)) {
                is_mcc = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return is_mcc;
}

// source line 11210
unsafe extern "C" fn policy_mgr_is_two_connection_mcc(mut psoc: *mut wlan_objmgr_psoc, mut info: *mut policy_mgr_conc_connection_info) -> bool {
    return ((if ((((((((((*(info).wrapping_offset(((0 as i32)) as isize))).freq) != (((*(info).wrapping_offset(((1 as i32)) as isize))).freq))) && ((((policy_mgr_are_2_freq_on_same_mac(psoc, ((*(info).wrapping_offset(((0 as i32)) as isize))).freq, ((*(info).wrapping_offset(((1 as i32)) as isize))).freq)) as i32)) != 0))) && (((((*(info).wrapping_offset(((0 as i32)) as isize))).freq) <= (wlan_reg_max_24ghz_chan_freq()))))) && (((((*(info).wrapping_offset(((1 as i32)) as isize))).freq) <= (wlan_reg_max_24ghz_chan_freq())))) { (1 as i32) } else { (0 as i32) })) != 0;
}

// source line 11231
unsafe extern "C" fn policy_mgr_is_three_connection_mcc(mut info: *mut policy_mgr_conc_connection_info) -> bool {
    return ((if ((((((((((((((*(info).wrapping_offset(((0 as i32)) as isize))).freq) != (((*(info).wrapping_offset(((1 as i32)) as isize))).freq))) || (((((*(info).wrapping_offset(((0 as i32)) as isize))).freq) != (((*(info).wrapping_offset(((2 as i32)) as isize))).freq))))) || (((((*(info).wrapping_offset(((1 as i32)) as isize))).freq) != (((*(info).wrapping_offset(((2 as i32)) as isize))).freq))))) && (((((*(info).wrapping_offset(((0 as i32)) as isize))).freq) <= (wlan_reg_max_24ghz_chan_freq()))))) && (((((*(info).wrapping_offset(((1 as i32)) as isize))).freq) <= (wlan_reg_max_24ghz_chan_freq()))))) && (((((*(info).wrapping_offset(((2 as i32)) as isize))).freq) <= (wlan_reg_max_24ghz_chan_freq())))) { (1 as i32) } else { (0 as i32) })) != 0;
}

// source line 11241
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_conc_vdev_on_same_mac(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u32, mut mac_id: u8) -> u32 {
    let mut id: u32 = (((255 as i32)) as u32);
    let mut conn_index: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_conc_vdev_on_same_mac\0".as_ptr()) as *const u8));
        return id;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        conn_index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }; }
            if !(((conn_index) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if (((((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0) && (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).vdev_id) != (vdev_id))))) && (((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mac) as i32)) == (((mac_id) as i32))))) {
                id = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).vdev_id;
                break '__kf_loop_1;
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return id;
}

// source line 11270
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_mcc_in_24G(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut num_connections: u32 = (0 as u32);
    let mut is_24G_mcc: bool = ((0 as i32)) != 0;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut info: [policy_mgr_conc_connection_info; 4] = { let mut __init: [policy_mgr_conc_connection_info; 4] = core::mem::zeroed();
__init };
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_is_mcc_in_24G\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    num_connections = policy_mgr_get_sta_p2p_conn_info(pm_ctx, (((&raw mut (info))) as *mut policy_mgr_conc_connection_info));
    match ((num_connections) as i128) {
        1 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if policy_mgr_is_two_connection_mcc(psoc, (((&raw mut (info))) as *mut policy_mgr_conc_connection_info)) {
                is_24G_mcc = ((1 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            if policy_mgr_is_three_connection_mcc((((&raw mut (info))) as *mut policy_mgr_conc_connection_info)) {
                is_24G_mcc = ((1 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unexpected num_connections value %d\0".as_ptr()) as *const u8), ((b"policy_mgr_is_mcc_in_24G\0".as_ptr()) as *const u8), num_connections);
            break '__kf_sw_1;
        },
    }
    return is_24G_mcc;
}

// source line 11306
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_check_for_session_conc(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut ch_freq: u32) -> bool {
    let mut mode: u32 = 0 as u32;
    let mut ret: bool = false;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut conc_ext_flags: u32 = 0 as u32;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_check_for_session_conc\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (((*(pm_ctx)).hdd_cbacks).get_mode_for_non_connected_vdev).is_some() {
        mode = ((((*(pm_ctx)).hdd_cbacks).get_mode_for_non_connected_vdev).unwrap_unchecked())(psoc, vdev_id);
        if (((((8 as i32)) as u32)) == (mode)) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid mode\0".as_ptr()) as *const u8), ((b"policy_mgr_check_for_session_conc\0".as_ptr()) as *const u8));
            return ((0 as i32)) != 0;
        }
    } else {
        return ((0 as i32)) != 0;
    }
    if ((ch_freq) == ((0 as u32))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid channel number 0\0".as_ptr()) as *const u8), ((b"policy_mgr_check_for_session_conc\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((24 as i32)) as u32));
    conc_ext_flags = policy_mgr_get_conc_ext_flags(vdev, ((0 as i32)) != 0);
    ret = policy_mgr_allow_concurrency(psoc, mode, ch_freq, (((3 as i32)) as u32), conc_ext_flags, vdev_id);
    if !(vdev).is_null() {
        wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
    }
    if (((0 as i32)) == (((ret) as i32))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Connection failed due to conc check fail\0".as_ptr()) as *const u8), ((b"policy_mgr_check_for_session_conc\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 11364
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_change_mcc_go_beacon_interval(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut dev_mode: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid context\0".as_ptr()) as *const u8), ((b"policy_mgr_change_mcc_go_beacon_interval\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"UPDATE Beacon Params\0".as_ptr()) as *const u8));
    if (((((1 as i32)) as u32)) == (dev_mode)) {
        if (((*(pm_ctx)).sme_cbacks).sme_change_mcc_beacon_interval).is_some() {
            status = ((((*(pm_ctx)).sme_cbacks).sme_change_mcc_beacon_interval).unwrap_unchecked())(vdev_id);
            if ((status) == ((((16 as i32)) as u32))) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to update Beacon Params\0".as_ptr()) as *const u8), ((b"policy_mgr_change_mcc_go_beacon_interval\0".as_ptr()) as *const u8));
                return (((16 as i32)) as u32);
            }
        } else {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sme_change_mcc_beacon_interval callback is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_change_mcc_go_beacon_interval\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
    }
    return (0 as u32);
}

// source line 11397
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_conn_info(mut len: *mut u32) -> *mut policy_mgr_conc_connection_info {
    let mut conn_ptr: *mut policy_mgr_conc_connection_info = (((((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))) as *mut policy_mgr_conc_connection_info);
    (*(len)) = (((4 as i32)) as u32);
    return conn_ptr;
}

// source line 11407
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_qdf_opmode_to_pm_con_mode(mut psoc: *mut wlan_objmgr_psoc, mut device_mode: u32, mut vdev_id: u8) -> u32 {
    let mut mode: u32 = (((8 as i32)) as u32);
    match ((device_mode) as i128) {
        0 => '__kf_sw_1: {
            mode = (0 as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            mode = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            mode = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if policy_mgr_is_vdev_ll_lt_sap(psoc, ((vdev_id) as u32)) {
                mode = (((6 as i32)) as u32);
            } else {
                mode = (((1 as i32)) as u32);
            }
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            mode = (((5 as i32)) as u32);
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            mode = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            mode = (((7 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"Unsupported mode (%d)\0".as_ptr()) as *const u8), device_mode);
        },
    }
    return mode;
}

// source line 11448
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_qdf_mode_from_pm(mut device_mode: u32) -> u32 {
    let mut mode: u32 = (((18 as i32)) as u32);
    match ((device_mode) as i128) {
        0 => '__kf_sw_1: {
            mode = (0 as u32);
            break '__kf_sw_1;
        },
        1 | 6 => '__kf_sw_1: {
            mode = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            mode = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            mode = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            mode = (((16 as i32)) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            mode = (((11 as i32)) as u32);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            mode = (((17 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"Unsupported policy mgr mode (%d)\0".as_ptr()) as *const u8), device_mode);
        },
    }
    return mode;
}

// source line 11483
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_mode_specific_num_open_sessions(mut psoc: *mut wlan_objmgr_psoc, mut mode: u32, mut num_sessions: *mut u8) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid context\0".as_ptr()) as *const u8), ((b"policy_mgr_mode_specific_num_open_sessions\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(num_sessions)) = (*((((&raw mut (*(pm_ctx)).no_of_open_sessions)) as *mut u8)).wrapping_offset((mode) as isize));
    return (0 as u32);
}

// source line 11499
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_mode_specific_num_active_sessions(mut psoc: *mut wlan_objmgr_psoc, mut mode: u32, mut num_sessions: *mut u8) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid context\0".as_ptr()) as *const u8), ((b"policy_mgr_mode_specific_num_active_sessions\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(num_sessions)) = (*((((&raw mut (*(pm_ctx)).no_of_active_sessions)) as *mut u8)).wrapping_offset((mode) as isize));
    return (0 as u32);
}

// source line 11525
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_concurrent_open_sessions_running(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut i: u8 = (0 as u8);
    let mut j: u8 = (0 as u8);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid context\0".as_ptr()) as *const u8), ((b"policy_mgr_concurrent_open_sessions_running\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((18 as i32)))) { break '__kf_loop_1; }
            { let __old = j; let __nv = __old.wrapping_add((((((*((((&raw mut (*(pm_ctx)).no_of_open_sessions)) as *mut u8)).wrapping_offset((i) as isize))) as i32)) as u8)); j = __nv; __nv };
        }
    }
    return ((((j) as i32)) > ((1 as i32)));
}

// source line 11554
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_concurrent_beaconing_sessions_running(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid context\0".as_ptr()) as *const u8), ((b"policy_mgr_concurrent_beaconing_sessions_running\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return ((if (((((((*((((&raw mut (*(pm_ctx)).no_of_open_sessions)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((((*((((&raw mut (*(pm_ctx)).no_of_open_sessions)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)))) > ((1 as i32))) { (1 as i32) } else { (0 as i32) })) != 0;
}

// source line 11571
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_clear_concurrent_session_count(mut psoc: *mut wlan_objmgr_psoc) {
    let mut i: u8 = (0 as u8);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if !(pm_ctx).is_null() {
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((18 as i32)))) { break '__kf_loop_1; }
                (*((((&raw mut (*(pm_ctx)).no_of_active_sessions)) as *mut u8)).wrapping_offset((i) as isize)) = (0 as u8);
            }
        }
    }
}

// source line 11583
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_multiple_active_sta_sessions(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return ((policy_mgr_mode_specific_connection_count(psoc, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) > ((((1 as i32)) as u32)));
}

// source line 11589
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_sta_present_on_dfs_channel(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: *mut u8, mut ch_freq: *mut u32, mut ch_width: *mut u32) -> bool {
    let mut conn_info: *mut policy_mgr_conc_connection_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_conc_connection_info);
    let mut status: bool = ((0 as i32)) != 0;
    let mut conn_index: u32 = (0 as u32);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_is_sta_present_on_dfs_channel\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        conn_index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }; }
            if !(((conn_index) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            conn_info = (((((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))) as *mut policy_mgr_conc_connection_info);
            if ((((((((*(conn_info)).in_use) as i32)) != 0) && ((((((*(conn_info)).mode) == ((0 as u32)))) || ((((*(conn_info)).mode) == ((((2 as i32)) as u32)))))))) && ((((((wlan_reg_is_dfs_for_freq((*(pm_ctx)).pdev, (*(conn_info)).freq)) as i32)) != 0) || ((((((wlan_reg_is_5ghz_ch_freq((*(conn_info)).freq)) as i32)) != 0) && ((((*(conn_info)).bw) == ((((7 as i32)) as u32))))))))) {
                (*(vdev_id)) = (((*(conn_info)).vdev_id) as u8);
                (*(ch_freq)) = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).freq;
                (*(ch_width)) = (*(conn_info)).bw;
                status = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return status;
}

// source line 11626
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_sta_present_on_freq(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: *mut u8, mut ch_freq: u32, mut ch_width: *mut u32) -> bool {
    let mut conn_info: *mut policy_mgr_conc_connection_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_conc_connection_info);
    let mut status: bool = ((0 as i32)) != 0;
    let mut conn_index: u32 = (0 as u32);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_is_sta_present_on_freq\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        conn_index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }; }
            if !(((conn_index) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            conn_info = (((((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))) as *mut policy_mgr_conc_connection_info);
            if ((((((((*(conn_info)).in_use) as i32)) != 0) && ((((((*(conn_info)).mode) == ((0 as u32)))) || ((((*(conn_info)).mode) == ((((2 as i32)) as u32)))))))) && (((ch_freq) == ((*(conn_info)).freq)))) {
                (*(vdev_id)) = (((*(conn_info)).vdev_id) as u8);
                (*(ch_width)) = (*(conn_info)).bw;
                status = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return status;
}

// source line 11660
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_sta_gc_active_on_mac(mut psoc: *mut wlan_objmgr_psoc, mut mac_id: u8) -> bool {
    let mut list: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut index: u32 = 0 as u32;
    let mut count: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_is_sta_gc_active_on_mac\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    count = policy_mgr_mode_specific_connection_count(psoc, (0 as u32), (((&raw mut (list))) as *mut u32));
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
            if !(((index) < (count))) { break '__kf_loop_1; }
            if ((((mac_id) as i32)) == (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list))) as *mut u32)).wrapping_offset((index) as isize))) as isize))).mac) as i32))) {
                qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
                return ((1 as i32)) != 0;
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    count = policy_mgr_mode_specific_connection_count(psoc, (((2 as i32)) as u32), (((&raw mut (list))) as *mut u32));
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        index = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
            if !(((index) < (count))) { break '__kf_loop_2; }
            if ((((mac_id) as i32)) == (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list))) as *mut u32)).wrapping_offset((index) as isize))) as isize))).mac) as i32))) {
                qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
                return ((1 as i32)) != 0;
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return ((0 as i32)) != 0;
}

// source line 11707
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_sta_active_connection_exists(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return ((if (!((policy_mgr_mode_specific_connection_count(psoc, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) != 0)) { (0 as i32) } else { (1 as i32) })) != 0;
}

// source line 11714
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_any_nondfs_chnl_present(mut psoc: *mut wlan_objmgr_psoc, mut ch_freq: *mut u32) -> bool {
    let mut status: bool = ((0 as i32)) != 0;
    let mut conn_index: u32 = (0 as u32);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_is_any_nondfs_chnl_present\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        conn_index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }; }
            if !(((conn_index) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if (((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0) && ((!(wlan_reg_is_dfs_for_freq((*(pm_ctx)).pdev, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).freq))))) {
                (*(ch_freq)) = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).freq;
                status = ((1 as i32)) != 0;
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return status;
}

// source line 11741
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_dfs_beaconing_session_id(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut session_id: u32 = (((255 as i32)) as u32);
    let mut conn_info: *mut policy_mgr_conc_connection_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_conc_connection_info);
    let mut conn_index: u32 = (0 as u32);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_dfs_beaconing_session_id\0".as_ptr()) as *const u8));
        return session_id;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        conn_index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }; }
            if !(((conn_index) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            conn_info = (((((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))) as *mut policy_mgr_conc_connection_info);
            if ((((((((((*(conn_info)).in_use) as i32)) != 0) && ((((wlan_reg_is_5ghz_ch_freq((*(conn_info)).freq)) as i32)) != 0))) && (((((((*(conn_info)).ch_flagext) as i32)) & ((6 as i32)))) != 0))) && ((((((*(conn_info)).mode) == ((((1 as i32)) as u32)))) || ((((*(conn_info)).mode) == ((((3 as i32)) as u32))))))) {
                session_id = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).vdev_id;
                break '__kf_loop_1;
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return session_id;
}

// source line 11774
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_any_dfs_beaconing_session_present(mut psoc: *mut wlan_objmgr_psoc, mut ch_freq: *mut u32, mut ch_width: *mut u32) -> bool {
    let mut conn_info: *mut policy_mgr_conc_connection_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_conc_connection_info);
    let mut status: bool = ((0 as i32)) != 0;
    let mut conn_index: u32 = (0 as u32);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_is_any_dfs_beaconing_session_present\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        conn_index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }; }
            if !(((conn_index) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            conn_info = (((((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))) as *mut policy_mgr_conc_connection_info);
            if ((((((((*(conn_info)).in_use) as i32)) != 0) && ((((((*(conn_info)).mode) == ((((1 as i32)) as u32)))) || ((((*(conn_info)).mode) == ((((3 as i32)) as u32)))))))) && ((((((wlan_reg_is_dfs_for_freq((*(pm_ctx)).pdev, (*(conn_info)).freq)) as i32)) != 0) || ((((((wlan_reg_is_5ghz_ch_freq((*(conn_info)).freq)) as i32)) != 0) && ((((*(conn_info)).bw) == ((((7 as i32)) as u32))))))))) {
                (*(ch_freq)) = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).freq;
                (*(ch_width)) = (*(conn_info)).bw;
                status = ((1 as i32)) != 0;
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return status;
}

// source line 11808
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_scan_trim_5g_chnls_for_dfs_ap(mut psoc: *mut wlan_objmgr_psoc, mut freq: *mut u32) -> bool {
    let mut dfs_ch_frq: u32 = (0 as u32);
    let mut dfs_sta_frq: u32 = (0 as u32);
    let mut vdev_id: u8 = 0 as u8;
    let mut ch_width: u32 = 0 as u32;
    let mut ch_sta_width: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut sta_sap_scc_on_dfs_chnl: u8 = 0 as u8;
    policy_mgr_is_any_dfs_beaconing_session_present(psoc, (((&raw mut (dfs_ch_frq))) as *mut u32), (((&raw mut (ch_width))) as *mut u32));
    if (!((dfs_ch_frq) != 0)) {
        return ((0 as i32)) != 0;
    }
    (*(freq)) = dfs_ch_frq;
    status = policy_mgr_get_sta_sap_scc_on_dfs_chnl(psoc, (((&raw mut (sta_sap_scc_on_dfs_chnl))) as *mut u8));
    if (((0 as u32)) != (status)) {
        return ((0 as i32)) != 0;
    }
    if (((((((policy_mgr_is_sta_present_on_dfs_channel(psoc, (((&raw mut (vdev_id))) as *mut u8), (((&raw mut (dfs_sta_frq))) as *mut u32), (((&raw mut (ch_sta_width))) as *mut u32))) as i32)) != 0) && ((!(policy_mgr_is_hw_dbs_capable(psoc)))))) && (((((sta_sap_scc_on_dfs_chnl) as i32)) != ((0 as i32))))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"DFS STA present vdev_id %d ch_feq %d ch_width %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), dfs_sta_frq, ch_sta_width);
        return ((0 as i32)) != 0;
    }
    if (((((((((policy_mgr_is_hw_dbs_capable(psoc)) as i32)) != 0) && ((!(policy_mgr_is_current_hwmode_dbs(psoc)))))) && ((((policy_mgr_get_dbs_plus_agile_scan_config(psoc)) as i32)) != 0))) && ((((policy_mgr_get_single_mac_scan_with_dfs_config(psoc)) as i32)) != 0)) {
        return ((0 as i32)) != 0;
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"scan skip 5g chan due to dfs ap(ch %d / ch_width %d) present\0".as_ptr()) as *const u8), dfs_ch_frq, ch_width);
    return ((1 as i32)) != 0;
}

// source line 11861
unsafe extern "C" fn policy_mgr_fill_trim_chan(mut pdev: *mut wlan_objmgr_pdev, mut object: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut vdev: *mut wlan_objmgr_vdev = ((object) as *mut wlan_objmgr_vdev);
    let mut trim_info: *mut trim_chan_info = ((arg) as *mut trim_chan_info);
    let mut sap_peer_count: u16 = (0 as u16);
    let mut chan_freq: u32 = 0 as u32;
    if ((wlan_vdev_mlme_get_opmode(vdev)) != ((((1 as i32)) as u32))) {
        return;
    }
    if ((wlan_vdev_is_up(vdev)) != ((0 as u32))) {
        return;
    }
    sap_peer_count = wlan_vdev_get_peer_count(vdev);
    __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev %d - peer count %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), ((sap_peer_count) as i32));
    if ((((sap_peer_count) as i32)) <= ((1 as i32))) {
        return;
    }
    chan_freq = wlan_get_operation_chan_freq(vdev);
    if (!((chan_freq) != 0)) {
        return;
    }
    if wlan_reg_is_5ghz_ch_freq(chan_freq) {
        { let __lp = ((&raw mut (*(trim_info)).trim)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u16))); *__lp = __nv; __nv };
    } else {
        if wlan_reg_is_24ghz_ch_freq(chan_freq) {
            if (((*(trim_info)).sap_count) != ((((1 as i32)) as u32))) {
                return;
            }
            if (((((((*(trim_info)).band_capability) as u64)) & ((2 as u64)))) == ((2 as u64))) {
                return;
            }
            { let __lp = ((&raw mut (*(trim_info)).trim)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u16))); *__lp = __nv; __nv };
        }
    }
}

// source line 11900
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_scan_trim_chnls_for_connected_ap(mut pdev: *mut wlan_objmgr_pdev) -> u16 {
    let mut trim_info: trim_chan_info = core::mem::zeroed::<trim_chan_info>();
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = 0 as u32;
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return (0 as u16);
    }
    status = wlan_mlme_get_band_capability(psoc, (((&raw mut (trim_info).band_capability)) as *mut u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Could not get band capability\0".as_ptr()) as *const u8), ((b"policy_mgr_scan_trim_chnls_for_connected_ap\0".as_ptr()) as *const u8));
        return (0 as u16);
    }
    (trim_info).sap_count = policy_mgr_mode_specific_connection_count(psoc, (((1 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
    if (!(((trim_info).sap_count) != 0)) {
        return (0 as u16);
    }
    (trim_info).trim = (0 as u16);
    wlan_objmgr_pdev_iterate_obj_list(pdev, (((2 as i32)) as u32), Some(policy_mgr_fill_trim_chan), (((((&raw mut (trim_info))) as *mut trim_chan_info)) as *mut core::ffi::c_void), (0 as u8), (((24 as i32)) as u32));
    __qdf_trace_noop((((79 as i32)) as u32), ((b"band_capability %d, sap_count %d, trim %d\0".as_ptr()) as *const u8), (trim_info).band_capability, (trim_info).sap_count, (((trim_info).trim) as i32));
    return (trim_info).trim;
}

// source line 11934
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_nss_for_vdev(mut psoc: *mut wlan_objmgr_psoc, mut mode: u32, mut nss_2g: *mut u8, mut nss_5g: *mut u8) -> u32 {
    let mut dev_mode: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    dev_mode = policy_mgr_get_qdf_mode_from_pm(mode);
    if ((dev_mode) == ((((18 as i32)) as u32))) {
        return (((16 as i32)) as u32);
    }
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_nss_for_vdev\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((*(pm_ctx)).sme_cbacks).sme_get_nss_for_vdev).is_some() {
        ((((*(pm_ctx)).sme_cbacks).sme_get_nss_for_vdev).unwrap_unchecked())(dev_mode, nss_2g, nss_5g);
    } else {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sme_get_nss_for_vdev callback is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_get_nss_for_vdev\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 11962
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_dump_connection_status_info(mut psoc: *mut wlan_objmgr_psoc) {
    let mut i: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_dump_connection_status_info\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if (!(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).in_use)) {
                continue '__kf_loop_1;
            }
            __qdf_trace_noop((((79 as i32)) as u32), ((b"%d: use:%d vdev:%d mode:%d mac:%d freq:%d orig chainmask:%d orig nss:%d bw:%d, ch_flags %0X\0".as_ptr()) as *const u8), i, ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).in_use) as i32), ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).vdev_id, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).mode, ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).mac) as i32), ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).chain_mask, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).original_nss, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).bw, ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).ch_flagext) as i32));
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    policy_mgr_dump_curr_freq_range(pm_ctx);
    policy_mgr_validate_conn_info(psoc);
}

// source line 11994
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_any_mode_active_on_band_along_with_session(mut psoc: *mut wlan_objmgr_psoc, mut session_id: u8, mut band: u32) -> bool {
    let mut i: u32 = 0 as u32;
    let mut status: bool = false;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    '__lbl_send_status: {
        '__lbl_release_mutex_and_send_status: {
            status = ((0 as i32)) != 0;
            pm_ctx = policy_mgr_get_context(psoc);
            if (!(!(pm_ctx).is_null())) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_is_any_mode_active_on_band_along_with_session\0".as_ptr()) as *const u8));
                status = ((0 as i32)) != 0;
                break '__lbl_send_status;
            }
            qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
            {
                i = (0 as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
                    match ((band) as i128) {
                        0 => '__kf_sw_2: {
                            if ((((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).vdev_id) != (((session_id) as u32)))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).in_use) as i32)) != 0))) && ((((wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).freq)) as i32)) != 0)) {
                                status = ((1 as i32)) != 0;
                                break '__lbl_release_mutex_and_send_status;
                            }
                            break '__kf_sw_2;
                        },
                        1 => '__kf_sw_2: {
                            if ((((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).vdev_id) != (((session_id) as u32)))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).in_use) as i32)) != 0))) && ((((wlan_reg_is_5ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).freq)) as i32)) != 0)) {
                                status = ((1 as i32)) != 0;
                                break '__lbl_release_mutex_and_send_status;
                            }
                            break '__kf_sw_2;
                        },
                        _ => '__kf_sw_2: {
                            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalidband option:%d\0".as_ptr()) as *const u8), ((b"policy_mgr_is_any_mode_active_on_band_along_with_session\0".as_ptr()) as *const u8), band);
                            status = ((0 as i32)) != 0;
                            break '__lbl_release_mutex_and_send_status;
                        },
                    }
                }
            }
        } // label: release_mutex_and_send_status
        qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    } // label: send_status
    return status;
    false
}

// source line 12044
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_bw_by_session_id(mut psoc: *mut wlan_objmgr_psoc, mut session_id: u8) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut bw: u32 = (0 as u32);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_bw_by_session_id\0".as_ptr()) as *const u8));
        return (((8 as i32)) as u32);
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).vdev_id) == (((session_id) as u32)))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).in_use) as i32)) != 0)) {
                bw = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).bw;
                break '__kf_loop_1;
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return policy_mgr_get_ch_width(bw);
}

// source line 12069
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_chan_by_session_id(mut psoc: *mut wlan_objmgr_psoc, mut session_id: u8, mut ch_freq: *mut u32) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_chan_by_session_id\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).vdev_id) == (((session_id) as u32)))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).in_use) as i32)) != 0)) {
                (*(ch_freq)) = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).freq;
                qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
                return (0 as u32);
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return (((16 as i32)) as u32);
}

// source line 12096
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_mac_id_by_session_id(mut psoc: *mut wlan_objmgr_psoc, mut session_id: u8, mut mac_id: *mut u8) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_mac_id_by_session_id\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).vdev_id) == (((session_id) as u32)))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).in_use) as i32)) != 0)) {
                (*(mac_id)) = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).mac;
                qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
                return (0 as u32);
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return (((16 as i32)) as u32);
}

// source line 12123
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_sap_go_count_on_mac(mut psoc: *mut wlan_objmgr_psoc, mut list: *mut u32, mut mac_id: u8) -> u32 {
    let mut conn_index: u32 = 0 as u32;
    let mut count: u32 = (0 as u32);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_sap_go_count_on_mac\0".as_ptr()) as *const u8));
        return count;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        conn_index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }; }
            if !(((conn_index) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if ((((((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mac) as i32)) == (((mac_id) as i32)))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0))) && ((((policy_mgr_is_beaconing_mode(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode)) as i32)) != 0)) {
                if !(list).is_null() {
                    (*(list).wrapping_offset((count) as isize)) = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).vdev_id;
                }
                { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return count;
}

// source line 12154
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_mcc_operating_channel(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    let mut mcc_vdev_id: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    let mut ch_freq: u32 = 0 as u32;
    if (!(policy_mgr_is_mcc_with_this_vdev_id(psoc, vdev_id, (((&raw mut (mcc_vdev_id))) as *mut u8)))) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"No concurrent MCC vdev for id:%d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (0 as u32);
    }
    status = policy_mgr_get_chan_by_session_id(psoc, mcc_vdev_id, (((&raw mut (ch_freq))) as *mut u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get channel for MCC vdev:%d\0".as_ptr()) as *const u8), ((b"policy_mgr_get_mcc_operating_channel\0".as_ptr()) as *const u8), ((mcc_vdev_id) as i32));
        return (0 as u32);
    }
    return ch_freq;
}

// source line 12176
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_dnsc_set(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut roffchan: bool = false;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid parameter\0".as_ptr()) as *const u8), ((b"policy_mgr_is_dnsc_set\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    roffchan = (wlan_vdev_mlme_cap_get(vdev, (((512 as i32)) as u32))) != 0;
    if roffchan {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"Restrict offchannel is set\0".as_ptr()) as *const u8));
    }
    return roffchan;
}

// source line 12193
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_chan_ok_for_dnbs(mut psoc: *mut wlan_objmgr_psoc, mut ch_freq: u32, mut ok: *mut bool) -> u32 {
    let mut cc_count: u32 = (0 as u32);
    let mut i: u32 = 0 as u32;
    let mut op_ch_freq_list: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut vdev_id: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (!(!(ok).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid parameter\0".as_ptr()) as *const u8), ((b"policy_mgr_is_chan_ok_for_dnbs\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    cc_count = policy_mgr_get_sap_mode_info(psoc, (((((((&raw mut (op_ch_freq_list))) as *mut u32)).wrapping_offset((cc_count) as isize))) as *mut u32), (((((((&raw mut (vdev_id))) as *mut u8)).wrapping_offset((cc_count) as isize))) as *mut u8));
    if ((cc_count) < ((((4 as i32)) as u32))) {
        cc_count = ((cc_count).wrapping_add(policy_mgr_get_mode_specific_conn_info(psoc, (((((((&raw mut (op_ch_freq_list))) as *mut u32)).wrapping_offset((cc_count) as isize))) as *mut u32), (((((((&raw mut (vdev_id))) as *mut u8)).wrapping_offset((cc_count) as isize))) as *mut u8), (((3 as i32)) as u32))));
    }
    if ((cc_count) < ((((4 as i32)) as u32))) {
        cc_count = ((cc_count).wrapping_add(policy_mgr_get_mode_specific_conn_info(psoc, (((((((&raw mut (op_ch_freq_list))) as *mut u32)).wrapping_offset((cc_count) as isize))) as *mut u32), (((((((&raw mut (vdev_id))) as *mut u8)).wrapping_offset((cc_count) as isize))) as *mut u8), (((7 as i32)) as u32))));
    }
    if (!((cc_count) != 0)) {
        (*(ok)) = ((1 as i32)) != 0;
        return (0 as u32);
    }
    if (!((ch_freq) != 0)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: channel is 0, cc count %d\0".as_ptr()) as *const u8), ((b"policy_mgr_is_chan_ok_for_dnbs\0".as_ptr()) as *const u8), cc_count);
        return (((4 as i32)) as u32);
    }
    if ((cc_count) <= ((((4 as i32)) as u32))) {
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (cc_count))) { break '__kf_loop_1; }
                vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (*((((&raw mut (vdev_id))) as *mut u8)).wrapping_offset((i) as isize)), (((24 as i32)) as u32));
                if (!(!(vdev).is_null())) {
                    qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev for vdev_id:%d is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_is_chan_ok_for_dnbs\0".as_ptr()) as *const u8), (((*((((&raw mut (vdev_id))) as *mut u8)).wrapping_offset((i) as isize))) as i32));
                    return (((4 as i32)) as u32);
                }
                if policy_mgr_is_dnsc_set(vdev) {
                    if (((*((((&raw mut (op_ch_freq_list))) as *mut u32)).wrapping_offset((i) as isize))) == (ch_freq)) {
                        (*(ok)) = ((1 as i32)) != 0;
                        wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
                        break '__kf_loop_1;
                    } else {
                        if policy_mgr_2_freq_always_on_same_mac(psoc, (*((((&raw mut (op_ch_freq_list))) as *mut u32)).wrapping_offset((i) as isize)), ch_freq) {
                            (*(ok)) = ((0 as i32)) != 0;
                            wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
                            break '__kf_loop_1;
                        } else {
                            if policy_mgr_is_hw_dbs_capable(psoc) {
                                (*(ok)) = ((1 as i32)) != 0;
                                wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
                                break '__kf_loop_1;
                            } else {
                                (*(ok)) = ((0 as i32)) != 0;
                                wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
                                break '__kf_loop_1;
                            }
                        }
                    }
                } else {
                    (*(ok)) = ((1 as i32)) != 0;
                }
                wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
            }
        }
    }
    return (0 as u32);
}

// source line 12293
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_hw_dbs_max_bw(mut psoc: *mut wlan_objmgr_psoc, mut bw_dbs: *mut dbs_bw) {
    let mut dbs: u32 = 0 as u32;
    let mut sbs: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut param: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_hw_dbs_max_bw\0".as_ptr()) as *const u8));
        return;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(pm_ctx)).num_dbs_hw_modes))) { break '__kf_loop_1; }
            param = (((*(((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((i) as isize))) as u32);
            dbs = ((((param) & ((((128 as i32)) as u32)))) >> (((7 as i32)) as u32));
            sbs = ((((param) & ((((32 as i32)) as u32)))) >> (((5 as i32)) as u32));
            if (((!((dbs) != 0))) && ((!((sbs) != 0)))) {
                (*(bw_dbs)).mac0_bw = ((((param) & ((((61440 as i32)) as u32)))) >> (((12 as i32)) as u32));
            }
            if (dbs) != 0 {
                (*(bw_dbs)).mac0_bw = ((((param) & ((((61440 as i32)) as u32)))) >> (((12 as i32)) as u32));
                (*(bw_dbs)).mac1_bw = ((((param) & ((((3840 as i32)) as u32)))) >> (((8 as i32)) as u32));
            } else {
                continue '__kf_loop_1;
            }
        }
    }
}

// source line 12325
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_hw_dbs_nss(mut psoc: *mut wlan_objmgr_psoc, mut nss_dbs: *mut dbs_nss) -> u32 {
    let mut i: i32 = 0 as i32;
    let mut param: i32 = 0 as i32;
    let mut dbs: u32 = 0 as u32;
    let mut sbs: u32 = 0 as u32;
    let mut tx_chain0: u32 = 0 as u32;
    let mut rx_chain0: u32 = 0 as u32;
    let mut tx_chain1: u32 = 0 as u32;
    let mut rx_chain1: u32 = 0 as u32;
    let mut min_mac0_rf_chains: u32 = 0 as u32;
    let mut min_mac1_rf_chains: u32 = 0 as u32;
    let mut max_rf_chains: u32 = 0 as u32;
    let mut final_max_rf_chains: u32 = (0 as u32);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_hw_dbs_nss\0".as_ptr()) as *const u8));
        return final_max_rf_chains;
    }
    (*(nss_dbs)).single_mac0_band_cap = (0 as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(pm_ctx)).num_dbs_hw_modes))) { break '__kf_loop_1; }
            param = (((*(((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((i) as isize))) as i32);
            dbs = ((((((param) & ((128 as i32)))) >> (((7 as i32)) as u32))) as u32);
            sbs = ((((((param) & ((32 as i32)))) >> (((5 as i32)) as u32))) as u32);
            if (((((!((dbs) != 0))) && ((!((sbs) != 0))))) && ((!(((*(nss_dbs)).single_mac0_band_cap) != 0)))) {
                (*(nss_dbs)).single_mac0_band_cap = ((((((param) & ((24 as i32)))) >> (((3 as i32)) as u32))) as u32);
            }
            if (dbs) != 0 {
                tx_chain0 = ((((((param) & (((-268435456i128) as i32)))) >> (((28 as i32)) as u32))) as u32);
                rx_chain0 = ((((((param) & ((251658240 as i32)))) >> (((24 as i32)) as u32))) as u32);
                tx_chain1 = ((((((param) & ((15728640 as i32)))) >> (((20 as i32)) as u32))) as u32);
                rx_chain1 = ((((((param) & ((983040 as i32)))) >> (((16 as i32)) as u32))) as u32);
                min_mac0_rf_chains = (if ((tx_chain0) < (rx_chain0)) { tx_chain0 } else { rx_chain0 });
                min_mac1_rf_chains = (if ((tx_chain1) < (rx_chain1)) { tx_chain1 } else { rx_chain1 });
                max_rf_chains = (if ((min_mac0_rf_chains) > (min_mac1_rf_chains)) { min_mac0_rf_chains } else { min_mac1_rf_chains });
                if ((final_max_rf_chains) < (max_rf_chains)) {
                    final_max_rf_chains = (((if ((max_rf_chains) == ((((2 as i32)) as u32))) { (2 as i32) } else { (1 as i32) })) as u32);
                    (*(nss_dbs)).mac0_ss = (((if ((min_mac0_rf_chains) == ((((2 as i32)) as u32))) { (2 as i32) } else { (1 as i32) })) as u32);
                    (*(nss_dbs)).mac1_ss = (((if ((min_mac1_rf_chains) == ((((2 as i32)) as u32))) { (2 as i32) } else { (1 as i32) })) as u32);
                }
            } else {
                continue '__kf_loop_1;
            }
        }
    }
    return final_max_rf_chains;
}

// source line 12388
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_scan_simultaneous_capable(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut dual_mac_feature: u8 = (((1 as i32)) as u8);
    policy_mgr_get_dual_mac_feature(psoc, (((&raw mut (dual_mac_feature))) as *mut u8));
    if ((((((((((dual_mac_feature) as i32)) == ((1 as i32)))) || (((((dual_mac_feature) as i32)) == ((5 as i32)))))) || (((((dual_mac_feature) as i32)) == ((6 as i32)))))) || ((!(policy_mgr_is_hw_dbs_capable(psoc))))) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 12403
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_set_cur_conc_system_pref(mut psoc: *mut wlan_objmgr_psoc, mut conc_system_pref: u8) {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_set_cur_conc_system_pref\0".as_ptr()) as *const u8));
        return;
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"conc_system_pref %hu\0".as_ptr()) as *const u8), ((conc_system_pref) as i32));
    (*(pm_ctx)).cur_conc_system_pref = conc_system_pref;
}

// source line 12419
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_cur_conc_system_pref(mut psoc: *mut wlan_objmgr_psoc) -> u8 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_cur_conc_system_pref\0".as_ptr()) as *const u8));
        return (0 as u8);
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"conc_system_pref %hu\0".as_ptr()) as *const u8), (((*(pm_ctx)).cur_conc_system_pref) as i32));
    return (*(pm_ctx)).cur_conc_system_pref;
}

// source line 12433
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_updated_scan_and_fw_mode_config(mut psoc: *mut wlan_objmgr_psoc, mut scan_config: *mut u32, mut fw_mode_config: *mut u32, mut dual_mac_disable_ini: u32, mut channel_select_logic_conc: u32) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_updated_scan_and_fw_mode_config\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(scan_config)) = ((*(pm_ctx)).dual_mac_cfg).cur_scan_config;
    (*(fw_mode_config)) = ((*(pm_ctx)).dual_mac_cfg).cur_fw_mode_config;
    match ((dual_mac_disable_ini) as i128) {
        3 => '__kf_sw_1: {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"dual_mac_disable_ini:%d async/dbs off\0".as_ptr()) as *const u8), dual_mac_disable_ini);
            {
                { let __lp = (scan_config) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((268435456 as u32))))); *__lp = __nv; __nv };
                { let __lp = (scan_config) as *mut u32; let __old = *__lp; let __nv = (__old | ((0 as u32))); *__lp = __nv; __nv };
            }
            {
                { let __lp = (fw_mode_config) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((536870912 as u32))))); *__lp = __nv; __nv };
                { let __lp = (fw_mode_config) as *mut u32; let __old = *__lp; let __nv = (__old | ((0 as u32))); *__lp = __nv; __nv };
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"dual_mac_disable_ini:%d dbs_cxn off\0".as_ptr()) as *const u8), dual_mac_disable_ini);
            {
                { let __lp = (fw_mode_config) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((536870912 as u32))))); *__lp = __nv; __nv };
                { let __lp = (fw_mode_config) as *mut u32; let __old = *__lp; let __nv = (__old | ((0 as u32))); *__lp = __nv; __nv };
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"dual_mac_disable_ini:%d async off\0".as_ptr()) as *const u8), dual_mac_disable_ini);
            {
                { let __lp = (scan_config) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((268435456 as u32))))); *__lp = __nv; __nv };
                { let __lp = (scan_config) as *mut u32; let __old = *__lp; let __nv = (__old | ((0 as u32))); *__lp = __nv; __nv };
            }
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"dual_mac_disable_ini:%d \0".as_ptr()) as *const u8), dual_mac_disable_ini);
            {
                { let __lp = (scan_config) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2147483648 as u32))))); *__lp = __nv; __nv };
                { let __lp = (scan_config) as *mut u32; let __old = *__lp; let __nv = (__old | ((0 as u32))); *__lp = __nv; __nv };
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    {
        { let __lp = (fw_mode_config) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((268435456 as u32))))); *__lp = __nv; __nv };
        { let __lp = (fw_mode_config) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((channel_select_logic_conc) & ((((1 as i32)) as u32)))) & ((1 as u32)))) << (((28 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (fw_mode_config) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((134217728 as u32))))); *__lp = __nv; __nv };
        { let __lp = (fw_mode_config) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((channel_select_logic_conc) & ((((2 as i32)) as u32)))) >> (((1 as i32)) as u32))) & ((1 as u32)))) << (((27 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"*scan_config:%x \0".as_ptr()) as *const u8), (*(scan_config)));
    __qdf_trace_noop((((79 as i32)) as u32), ((b"*fw_mode_config:%x \0".as_ptr()) as *const u8), (*(fw_mode_config)));
    return (0 as u32);
}

// source line 12485
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_force_scc(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_is_force_scc\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return ((((((((((((*(pm_ctx)).cfg).mcc_to_scc_switch) as i32)) == ((3 as i32)))) || (((((((*(pm_ctx)).cfg).mcc_to_scc_switch) as i32)) == ((4 as i32)))))) || (((((((*(pm_ctx)).cfg).mcc_to_scc_switch) as i32)) == ((5 as i32)))))) || (((((((*(pm_ctx)).cfg).mcc_to_scc_switch) as i32)) == ((6 as i32)))));
}

// source line 12505
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_sap_allowed_on_dfs_freq(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut ch_freq: u32) -> bool {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut sta_sap_scc_on_dfs_chan: u32 = 0 as u32;
    let mut sta_cnt: u32 = 0 as u32;
    let mut gc_cnt: u32 = 0 as u32;
    let mut idx: u32 = 0 as u32;
    let mut vdev_id_list: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (!(wlan_reg_is_dfs_for_freq(pdev, ch_freq))) {
        return ((1 as i32)) != 0;
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return ((0 as i32)) != 0;
    }
    sta_sap_scc_on_dfs_chan = ((policy_mgr_is_sta_sap_scc_allowed_on_dfs_chan(psoc)) as u32);
    sta_cnt = policy_mgr_get_mode_specific_conn_info(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (((&raw mut (vdev_id_list))) as *mut u8), (0 as u32));
    if ((sta_cnt) >= ((((4 as i32)) as u32))) {
        return ((0 as i32)) != 0;
    }
    gc_cnt = policy_mgr_get_mode_specific_conn_info(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (((((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset((sta_cnt) as isize))) as *mut u8), (((2 as i32)) as u32));
    __qdf_trace_noop((((79 as i32)) as u32), ((b"sta_sap_scc_on_dfs_chan %u, sta_cnt %u, gc_cnt %u\0".as_ptr()) as *const u8), sta_sap_scc_on_dfs_chan, sta_cnt, gc_cnt);
    if ((((((((((wlan_reg_get_channel_state_for_pwrmode(pdev, ch_freq, (0 as i32))) == ((((2 as i32)) as u32)))) && ((!((sta_cnt) != 0))))) && ((!((gc_cnt) != 0))))) && ((sta_sap_scc_on_dfs_chan) != 0))) && ((!(policy_mgr_get_dfs_master_dynamic_enabled(psoc, vdev_id))))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SAP not allowed on DFS channel if no dfs master capability!!\0".as_ptr()) as *const u8), ((b"policy_mgr_is_sap_allowed_on_dfs_freq\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((24 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev\0".as_ptr()) as *const u8), ((b"policy_mgr_is_sap_allowed_on_dfs_freq\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (((!((wlan_vdev_mlme_is_init_state(vdev)) != 0))) && ((!((wlan_vdev_is_up_active_state(vdev)) != 0)))) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"SAP is not yet UP: vdev %d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
        return ((1 as i32)) != 0;
    }
    wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
    {
        idx = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((idx) < (((sta_cnt).wrapping_add(gc_cnt))))) { break '__kf_loop_1; }
            if ((idx) >= ((((4 as i32)) as u32))) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: idx:%u is out of bounds\0".as_ptr()) as *const u8), ((b"policy_mgr_is_sap_allowed_on_dfs_freq\0".as_ptr()) as *const u8), idx);
                return ((0 as i32)) != 0;
            }
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (*((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset((idx) as isize)), (((24 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev\0".as_ptr()) as *const u8), ((b"policy_mgr_is_sap_allowed_on_dfs_freq\0".as_ptr()) as *const u8));
                return ((0 as i32)) != 0;
            }
            if (((((wlan_cm_is_vdev_disconnecting(vdev)) as i32)) != 0) || ((((mlo_is_any_link_disconnecting(vdev)) as i32)) != 0)) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SAP is not allowed to move to DFS channel at this time, vdev %d\0".as_ptr()) as *const u8), ((b"policy_mgr_is_sap_allowed_on_dfs_freq\0".as_ptr()) as *const u8), (((*((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset((idx) as isize))) as i32));
                wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
                return ((0 as i32)) != 0;
            }
            wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
        }
    }
    return ((1 as i32)) != 0;
}

// source line 12599
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_sap_override_dfs_required(mut pdev: *mut wlan_objmgr_pdev, mut chan_freq: u32, mut ch_width: u32, mut acs_start_freq: u32, mut acs_end_freq: u32, mut puncture_enable: bool, mut con_vdev_id: *mut u32, mut con_ch_freq: *mut u32) -> bool {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = 0 as u32;
    let mut sap_on_dfs: bool = ((0 as i32)) != 0;
    let mut cac_in_progress: bool = false;
    let mut on_non_2ghz: bool = false;
    let mut chan_params: ch_params = { let mut __init: ch_params = core::mem::zeroed();
__init.ch_width = (0 as u32);
__init };
    let mut cut_off_freq: u32 = 0 as u32;
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return ((0 as i32)) != 0;
    }
    if (((!(!(con_vdev_id).is_null()))) || ((!(!(con_ch_freq).is_null())))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid NULL pointer\0".as_ptr()) as *const u8), ((b"policy_mgr_is_sap_override_dfs_required\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    (*(con_vdev_id)) = policy_mgr_get_dfs_beaconing_session_id(psoc);
    if (((*(con_vdev_id))) == ((((255 as i32)) as u32))) {
        return ((0 as i32)) != 0;
    }
    status = policy_mgr_get_chan_by_session_id(psoc, (((*(con_vdev_id))) as u8), con_ch_freq);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Fail to get channel by vdev id %d\0".as_ptr()) as *const u8), ((b"policy_mgr_is_sap_override_dfs_required\0".as_ptr()) as *const u8), (*(con_vdev_id)));
        return ((0 as i32)) != 0;
    }
    cac_in_progress = wlan_util_is_vdev_in_cac_wait(pdev, (((24 as i32)) as u32));
    on_non_2ghz = ((if (chan_freq) != 0 { (((!(wlan_reg_is_24ghz_ch_freq(chan_freq)))) as i32) } else { (((!(wlan_reg_is_24ghz_ch_freq(acs_start_freq)))) as i32) })) != 0;
    if cac_in_progress {
        if (((!(policy_mgr_is_current_hwmode_dbs(psoc)))) && ((!(policy_mgr_is_current_hwmode_sbs(psoc))))) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"CAC in progress, current SMM mode\0".as_ptr()) as *const u8));
            return ((1 as i32)) != 0;
        }
        if (((((policy_mgr_is_current_hwmode_dbs(psoc)) as i32)) != 0) && ((((on_non_2ghz) as i32)) != 0)) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"CAC in progress, current DBS mode\0".as_ptr()) as *const u8));
            return ((1 as i32)) != 0;
        }
    }
    if (((!(policy_mgr_is_hw_dbs_capable(psoc)))) && ((!(policy_mgr_is_hw_sbs_capable(psoc))))) {
        return ((1 as i32)) != 0;
    }
    if (!(policy_mgr_is_hw_sbs_capable(psoc))) {
        if on_non_2ghz {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"DBS capable, new SAP on non 2ghz\0".as_ptr()) as *const u8));
            return ((1 as i32)) != 0;
        }
        return ((0 as i32)) != 0;
    }
    cut_off_freq = policy_mgr_get_sbs_cut_off_freq(psoc);
    if (((((!((chan_freq) != 0))) && ((acs_start_freq) != 0))) && ((acs_end_freq) != 0)) {
        if (((((on_non_2ghz) as i32)) != 0) && ((((((((*(con_ch_freq))) > (cut_off_freq))) && (((acs_start_freq) > (cut_off_freq))))) || ((((((*(con_ch_freq))) < (cut_off_freq))) && (((acs_end_freq) < (cut_off_freq)))))))) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"con DFS freq %d acs start %d end %d\0".as_ptr()) as *const u8), (*(con_ch_freq)), acs_start_freq, acs_end_freq);
            return ((1 as i32)) != 0;
        }
        return ((0 as i32)) != 0;
    }
    (chan_params).ch_width = ch_width;
    if puncture_enable {
        wlan_reg_set_create_punc_bitmap((((&raw mut (chan_params))) as *mut ch_params), ((1 as i32)) != 0);
    }
    if (((((wlan_reg_is_5ghz_ch_freq(chan_freq)) as i32)) != 0) && (((wlan_reg_get_5g_bonded_channel_state_for_pwrmode(pdev, chan_freq, (((&raw mut (chan_params))) as *mut ch_params), (0 as i32))) == ((((2 as i32)) as u32))))) {
        sap_on_dfs = ((1 as i32)) != 0;
    }
    if (((!(policy_mgr_2_freq_always_on_same_mac(psoc, chan_freq, (*(con_ch_freq)))))) && ((!(sap_on_dfs)))) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 12718
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_sap_go_interface_allowed_on_indoor(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut ch_freq: u32) -> bool {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut is_scc: bool = ((0 as i32)) != 0;
    let mut indoor_support: bool = ((0 as i32)) != 0;
    let mut mode: u32 = 0 as u32;
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return ((1 as i32)) != 0;
    }
    if (!(wlan_reg_is_freq_indoor(pdev, ch_freq))) {
        return ((1 as i32)) != 0;
    }
    is_scc = policy_mgr_is_sta_sap_scc(psoc, ch_freq, ((1 as i32)) != 0);
    mode = wlan_get_opmode_from_vdev_id(pdev, vdev_id);
    ucfg_mlme_get_indoor_channel_support(psoc, (((&raw mut (indoor_support))) as *mut bool));
    if indoor_support {
        return ((1 as i32)) != 0;
    }
    if wlan_reg_is_6ghz_chan_freq(((ch_freq) as u16)) {
        __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"SAP operation is not allowed on 6 GHz indoor channel\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if ((mode) == ((((1 as i32)) as u32))) {
        if (((((is_scc) as i32)) != 0) && ((((policy_mgr_get_sta_sap_scc_allowed_on_indoor_chnl(psoc)) as i32)) != 0)) {
            return ((1 as i32)) != 0;
        }
        __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"SAP operation is not allowed on indoor channel\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if ((mode) == ((((3 as i32)) as u32))) {
        if (((((ucfg_p2p_get_indoor_ch_support(psoc)) as i32)) != 0) || ((((((is_scc) as i32)) != 0) && ((((policy_mgr_get_sta_sap_scc_allowed_on_indoor_chnl(psoc)) as i32)) != 0)))) {
            return ((1 as i32)) != 0;
        }
        __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"GO operation is not allowed on indoor channel\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"SAP operation is not allowed on indoor channel\0".as_ptr()) as *const u8));
    return ((0 as i32)) != 0;
}

// source line 12782
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_sta_sap_scc_allowed_on_dfs_chan(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut sta_sap_scc_on_dfs_chnl: u8 = (0 as u8);
    let mut status: bool = ((0 as i32)) != 0;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_is_sta_sap_scc_allowed_on_dfs_chan\0".as_ptr()) as *const u8));
        return status;
    }
    policy_mgr_get_sta_sap_scc_on_dfs_chnl(psoc, (((&raw mut (sta_sap_scc_on_dfs_chnl))) as *mut u8));
    if (((((policy_mgr_is_force_scc(psoc)) as i32)) != 0) && ((((sta_sap_scc_on_dfs_chnl) as i32)) != 0)) {
        status = ((1 as i32)) != 0;
    }
    return status;
}

// source line 12803
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_multi_sap_allowed_on_same_band(mut pdev: *mut wlan_objmgr_pdev, mut mode: u32, mut ch_freq: u32) -> bool {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut multi_sap_allowed_on_same_band: bool = false;
    let mut status: u32 = 0 as u32;
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return ((0 as i32)) != 0;
    }
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_is_multi_sap_allowed_on_same_band\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (((!((ch_freq) != 0))) || ((!(policy_mgr_is_sap_mode(mode))))) {
        return ((1 as i32)) != 0;
    }
    status = policy_mgr_get_multi_sap_allowed_on_same_band(psoc, (((&raw mut (multi_sap_allowed_on_same_band))) as *mut bool));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get multi_sap_allowed_on_same_band\0".as_ptr()) as *const u8), ((b"policy_mgr_is_multi_sap_allowed_on_same_band\0".as_ptr()) as *const u8));
        multi_sap_allowed_on_same_band = ((1 as i32)) != 0;
    }
    if (!(multi_sap_allowed_on_same_band)) {
        let mut ap_cnt: u32 = 0 as u32;
        let mut index: u32 = (0 as u32);
        let mut list: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
        let mut ap_info: *mut policy_mgr_conc_connection_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_conc_connection_info);
        ap_cnt = policy_mgr_get_sap_mode_count(psoc, (((&raw mut (list))) as *mut u32));
        if (!((ap_cnt) != 0)) {
            return ((1 as i32)) != 0;
        }
        qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
        '__kf_loop_1: while ((index) < (ap_cnt)) {
            ap_info = (((((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list))) as *mut u32)).wrapping_offset((index) as isize))) as isize))) as *mut policy_mgr_conc_connection_info);
            if wlan_reg_is_same_band_freqs(ch_freq, (*(ap_info)).freq) {
                __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"Don't allow SAP on same band\0".as_ptr()) as *const u8));
                qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
                return ((0 as i32)) != 0;
            }
            { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
        }
        qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    }
    return ((1 as i32)) != 0;
}

// source line 12859
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_special_mode_active_5g(mut psoc: *mut wlan_objmgr_psoc, mut mode: u32) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut conn_index: u32 = 0 as u32;
    let mut ret: bool = ((0 as i32)) != 0;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_is_special_mode_active_5g\0".as_ptr()) as *const u8));
        return ret;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        conn_index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }; }
            if !(((conn_index) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if ((((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode) == (mode))) && (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).freq) >= (wlan_reg_min_5ghz_chan_freq()))))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0)) {
                ret = ((1 as i32)) != 0;
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return ret;
}

// source line 12885
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_sta_connected_2g(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut conn_index: u32 = 0 as u32;
    let mut ret: bool = ((0 as i32)) != 0;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_is_sta_connected_2g\0".as_ptr()) as *const u8));
        return ret;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        conn_index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }; }
            if !(((conn_index) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if ((((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode) == ((0 as u32)))) && (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).freq) <= (wlan_reg_max_24ghz_chan_freq()))))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0)) {
                ret = ((1 as i32)) != 0;
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return ret;
}

// source line 12911
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_connected_sta_5g(mut psoc: *mut wlan_objmgr_psoc, mut freq: *mut u32) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut conn_index: u32 = 0 as u32;
    let mut ret: bool = ((0 as i32)) != 0;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_is_connected_sta_5g\0".as_ptr()) as *const u8));
        return ret;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        conn_index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }; }
            if !(((conn_index) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            (*(freq)) = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).freq;
            if ((((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode) == ((0 as u32)))) && ((((wlan_reg_is_5ghz_ch_freq((*(freq)))) as i32)) != 0))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0)) {
                ret = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return ret;
}

// source line 12939
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_connection_info(mut psoc: *mut wlan_objmgr_psoc, mut info: *mut connection_info) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut conn_index: u32 = 0 as u32;
    let mut count: u32 = (0 as u32);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_connection_info\0".as_ptr()) as *const u8));
        return count;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        conn_index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }; }
            if !(((conn_index) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if (((((((4 as i32)) as u32)) > (conn_index))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0)) {
                ((*(info).wrapping_offset((count) as isize))).vdev_id = ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).vdev_id) as u8);
                ((*(info).wrapping_offset((count) as isize))).mac_id = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mac;
                ((*(info).wrapping_offset((count) as isize))).channel = wlan_reg_freq_to_chan((*(pm_ctx)).pdev, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).freq);
                ((*(info).wrapping_offset((count) as isize))).ch_freq = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).freq;
                { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return count;
}

// source line 12971
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_allow_sap_go_concurrency(mut psoc: *mut wlan_objmgr_psoc, mut mode: u32, mut ch_freq: u32, mut vdev_id: u32) -> bool {
    let mut con_mode: u32 = 0 as u32;
    let mut id: i32 = 0 as i32;
    let mut vdev: u32 = 0 as u32;
    let mut con_freq: u32 = 0 as u32;
    let mut dbs: bool = false;
    if ((((mode) != ((((1 as i32)) as u32)))) && (((mode) != ((((3 as i32)) as u32))))) {
        return ((1 as i32)) != 0;
    }
    dbs = policy_mgr_is_hw_dbs_capable(psoc);
    {
        id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old }; }
            if !(((id) < ((4 as i32)))) { break '__kf_loop_1; }
            if (!(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((id) as isize))).in_use)) {
                continue '__kf_loop_1;
            }
            vdev = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((id) as isize))).vdev_id;
            if ((vdev_id) == (vdev)) {
                continue '__kf_loop_1;
            }
            con_mode = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((id) as isize))).mode;
            if ((((con_mode) != ((((1 as i32)) as u32)))) && (((con_mode) != ((((3 as i32)) as u32))))) {
                continue '__kf_loop_1;
            }
            con_freq = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((id) as isize))).freq;
            if (((((((policy_mgr_is_p2p_p2p_conc_supported(psoc)) as i32)) != 0) && (((mode) == ((((3 as i32)) as u32)))))) && (((con_mode) == ((((3 as i32)) as u32))))) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"GO+GO scc is allowed freq = %d \0".as_ptr()) as *const u8), ch_freq);
                return ((1 as i32)) != 0;
            }
            if (((((((policy_mgr_dual_beacon_on_single_mac_mcc_capable(psoc)) as i32)) != 0) && (((((mode) == ((((1 as i32)) as u32)))) || (((mode) == ((((3 as i32)) as u32)))))))) && (((((con_mode) == ((((1 as i32)) as u32)))) || (((con_mode) == ((((3 as i32)) as u32))))))) {
                return ((1 as i32)) != 0;
            }
            if (((((policy_mgr_dual_beacon_on_single_mac_scc_capable(psoc)) as i32)) != 0) && (((ch_freq) == (con_freq)))) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"SCC enabled, 2 AP on same channel, allow 2nd AP\0".as_ptr()) as *const u8));
                return ((1 as i32)) != 0;
            }
            if (!(dbs)) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"DBS unsupported, mcc and scc unsupported too, don't allow 2nd AP\0".as_ptr()) as *const u8));
                return ((0 as i32)) != 0;
            }
            if policy_mgr_are_2_freq_on_same_mac(psoc, ch_freq, con_freq) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"DBS supported, 2 SAP on same band, reject 2nd AP\0".as_ptr()) as *const u8));
                return ((0 as i32)) != 0;
            }
        }
    }
    return ((1 as i32)) != 0;
}

// source line 13028
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_dual_beacon_on_single_mac_scc_capable(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"Invalid WMI handle\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if wmi_service_enabled(wmi_handle, (((152 as i32)) as u32)) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"Dual beaconing on same channel on single MAC supported\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"Dual beaconing on same channel on single MAC is not supported\0".as_ptr()) as *const u8));
    return ((0 as i32)) != 0;
}

// source line 13049
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_dual_beacon_on_single_mac_mcc_capable(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"Invalid WMI handle\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if wmi_service_enabled(wmi_handle, (((153 as i32)) as u32)) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"Dual beaconing on different channel on single MAC supported\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"Dual beaconing on different channel on single MAC is not supported\0".as_ptr()) as *const u8));
    return ((0 as i32)) != 0;
}

// source line 13070
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_sta_sap_scc_on_lte_coex_chan(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut scc_lte_coex: u8 = (0 as u8);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_sta_sap_scc_on_lte_coex_chan\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    policy_mgr_get_sta_sap_scc_lte_coex_chnl(psoc, (((&raw mut (scc_lte_coex))) as *mut u8));
    return (scc_lte_coex) != 0;
}

// source line 13087
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_init_ap_6ghz_capable(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut ap_6ghz_capable: u32) {
    let mut conn_info: *mut policy_mgr_conc_connection_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_conc_connection_info);
    let mut conn_index: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut conn_6ghz_flag: u32 = (0 as u32);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_init_ap_6ghz_capable\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        conn_index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }; }
            if !(((conn_index) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            conn_info = (((((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))) as *mut policy_mgr_conc_connection_info);
            if ((((((((*(conn_info)).in_use) as i32)) != 0) && ((((policy_mgr_is_sap_mode((*(conn_info)).mode)) as i32)) != 0))) && (((((vdev_id) as u32)) == ((*(conn_info)).vdev_id)))) {
                (*(conn_info)).conn_6ghz_flag = ap_6ghz_capable;
                { let __lp = ((&raw mut (*(conn_info)).conn_6ghz_flag)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
                conn_6ghz_flag = (*(conn_info)).conn_6ghz_flag;
                break '__kf_loop_1;
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev %d init conn_6ghz_flag %x new %x\0".as_ptr()) as *const u8), ((vdev_id) as i32), ap_6ghz_capable, conn_6ghz_flag);
}

// source line 13119
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_set_ap_6ghz_capable(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut set: bool, mut ap_6ghz_capable: u32) {
    let mut conn_info: *mut policy_mgr_conc_connection_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_conc_connection_info);
    let mut conn_index: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut conn_6ghz_flag: u32 = (0 as u32);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_set_ap_6ghz_capable\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        conn_index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }; }
            if !(((conn_index) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            conn_info = (((((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))) as *mut policy_mgr_conc_connection_info);
            if ((((((((((*(conn_info)).in_use) as i32)) != 0) && ((((policy_mgr_is_beaconing_mode((*(conn_info)).mode)) as i32)) != 0))) && ((((policy_mgr_is_6ghz_conc_mode_supported(psoc, (*(conn_info)).mode)) as i32)) != 0))) && (((((vdev_id) as u32)) == ((*(conn_info)).vdev_id)))) {
                if set {
                    { let __lp = ((&raw mut (*(conn_info)).conn_6ghz_flag)) as *mut u32; let __old = *__lp; let __nv = (__old | (ap_6ghz_capable)); *__lp = __nv; __nv };
                } else {
                    { let __lp = ((&raw mut (*(conn_info)).conn_6ghz_flag)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!(ap_6ghz_capable)))); *__lp = __nv; __nv };
                }
                { let __lp = ((&raw mut (*(conn_info)).conn_6ghz_flag)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
                conn_6ghz_flag = (*(conn_info)).conn_6ghz_flag;
                break '__kf_loop_1;
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev %d %s conn_6ghz_flag %x new %x\0".as_ptr()) as *const u8), ((vdev_id) as i32), (if (((set) as i32)) != 0 { ((b"set\0".as_ptr()) as *mut u8) } else { ((b"clr\0".as_ptr()) as *mut u8) }), ap_6ghz_capable, conn_6ghz_flag);
}

// source line 13158
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_ap_6ghz_capable(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut conn_flag: *mut u32) -> bool {
    let mut conn_info: *mut policy_mgr_conc_connection_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_conc_connection_info);
    let mut conn_index: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut conn_6ghz_flag: u32 = (0 as u32);
    let mut is_6g_allowed: bool = ((0 as i32)) != 0;
    let mut conn_6ghz_capable: u32 = (((15 as i32)) as u32);
    if !(conn_flag).is_null() {
        (*(conn_flag)) = (0 as u32);
    }
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_ap_6ghz_capable\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        conn_index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }; }
            if !(((conn_index) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            conn_info = (((((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))) as *mut policy_mgr_conc_connection_info);
            if ((((((((((*(conn_info)).in_use) as i32)) != 0) && ((((policy_mgr_is_beaconing_mode((*(conn_info)).mode)) as i32)) != 0))) && ((((policy_mgr_is_6ghz_conc_mode_supported(psoc, (*(conn_info)).mode)) as i32)) != 0))) && (((((vdev_id) as u32)) == ((*(conn_info)).vdev_id)))) {
                conn_6ghz_flag = (*(conn_info)).conn_6ghz_flag;
                break '__kf_loop_1;
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    if (((!((((conn_6ghz_flag) & ((((1 as i32)) as u32)))) != 0))) && ((((*(pm_ctx)).hdd_cbacks).hdd_get_ap_6ghz_capable).is_some())) {
        conn_6ghz_flag = ((((((*(pm_ctx)).hdd_cbacks).hdd_get_ap_6ghz_capable).unwrap_unchecked())(psoc, vdev_id)) | ((((8 as i32)) as u32)));
    }
    if wlan_reg_is_afc_power_event_received((*(pm_ctx)).pdev) {
        { let __old = conn_6ghz_capable; let __nv = (__old & ((((!((2 as i32)))) as u32))); conn_6ghz_capable = __nv; __nv };
    }
    if ((((conn_6ghz_flag) & (conn_6ghz_capable))) == (conn_6ghz_capable)) {
        is_6g_allowed = ((1 as i32)) != 0;
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev %d conn_6ghz_flag %x 6ghz capable %x 6ghz %s\0".as_ptr()) as *const u8), ((vdev_id) as i32), conn_6ghz_flag, conn_6ghz_capable, (if (((is_6g_allowed) as i32)) != 0 { ((b"allowed\0".as_ptr()) as *mut u8) } else { ((b"deny\0".as_ptr()) as *mut u8) }));
    if !(conn_flag).is_null() {
        (*(conn_flag)) = conn_6ghz_flag;
    }
    return is_6g_allowed;
}

// source line 13217
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_sta_sap_scc(mut psoc: *mut wlan_objmgr_psoc, mut sap_freq: u32, mut check_for_inactive_links: bool) -> bool {
    let mut conn_index: u32 = 0 as u32;
    let mut is_scc: bool = ((0 as i32)) != 0;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_is_sta_sap_scc\0".as_ptr()) as *const u8));
        return is_scc;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        conn_index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }; }
            if !(((conn_index) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if (((((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0) && (((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode) == ((0 as u32)))) || (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode) == ((((2 as i32)) as u32)))))))) && (((sap_freq) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).freq)))) {
                is_scc = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    if (((((((!(is_scc))) && ((((check_for_inactive_links) as i32)) != 0))) && ((!(policy_mgr_is_hw_dbs_capable(psoc)))))) && ((((policy_mgr_if_freq_n_inactive_links_freq_same(psoc, sap_freq)) as i32)) != 0)) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"Standby/inactive link present for freq %d\0".as_ptr()) as *const u8), sap_freq);
        is_scc = ((1 as i32)) != 0;
    }
    return is_scc;
}

// source line 13256
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_go_scc_enforced(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut mcc_to_scc_switch: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_go_scc_enforced\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    mcc_to_scc_switch = policy_mgr_get_mcc_to_scc_switch_mode(psoc);
    if ((mcc_to_scc_switch) == ((((5 as i32)) as u32))) {
        return ((1 as i32)) != 0;
    }
    if (((((((*(pm_ctx)).cfg).go_force_scc) as i32)) != 0) && ((((policy_mgr_is_force_scc(psoc)) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 13278
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_fetch_existing_con_info(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut freq: u32, mut mode: *mut u32, mut existing_con_freq: *mut u32, mut existing_ch_width: *mut u32) -> u8 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut conn_index: u32 = 0 as u32;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_fetch_existing_con_info\0".as_ptr()) as *const u8));
        return (((255 as i32)) as u8);
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        conn_index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }; }
            if !(((conn_index) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if (((((((((((((((policy_mgr_is_beaconing_mode(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode)) as i32)) != 0) || (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode) == ((((2 as i32)) as u32)))))) || (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode) == ((0 as u32)))))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0))) && ((((policy_mgr_are_2_freq_on_same_mac(psoc, freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).freq)) as i32)) != 0))) && (((freq) != (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).freq))))) && (((((vdev_id) as u32)) != (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).vdev_id)))) {
                qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
                __qdf_trace_noop((((79 as i32)) as u32), ((b"Existing vdev_id for mode %d is %d\0".as_ptr()) as *const u8), ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).vdev_id);
                (*(mode)) = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode;
                (*(existing_con_freq)) = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).freq;
                (*(existing_ch_width)) = policy_mgr_get_ch_width(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).bw);
                return ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).vdev_id) as u8);
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return (((255 as i32)) as u8);
}

// source line 13326
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_go_scc_strict(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut ret: bool = false;
    '__lbl_return_val: {
        ret = ((0 as i32)) != 0;
        pm_ctx = policy_mgr_get_context(psoc);
        if (!(!(pm_ctx).is_null())) {
            ret = ((0 as i32)) != 0;
            break '__lbl_return_val;
        }
        if (((((((*(pm_ctx)).cfg).go_force_scc) as i32)) & ((1 as i32)))) != 0 {
            ret = ((1 as i32)) != 0;
            break '__lbl_return_val;
        }
        ret = ((0 as i32)) != 0;
    } // label: return_val
    __qdf_trace_noop((((79 as i32)) as u32), ((b"ret val is %d\0".as_ptr()) as *const u8), ((ret) as i32));
    return ret;
    false
}

// source line 13347
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_update_nan_vdev_mac_info(mut psoc: *mut wlan_objmgr_psoc, mut nan_vdev_id: u8, mut mac_id: u8) -> u32 {
    let mut hw_mode: policy_mgr_hw_mode_params = { let mut __init: policy_mgr_hw_mode_params = core::mem::zeroed();
__init.mac0_tx_ss = (0 as u8);
__init };
    let mut vdev_mac_map: policy_mgr_vdev_mac_map = { let mut __init: policy_mgr_vdev_mac_map = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    let mut status: u32 = 0 as u32;
    (vdev_mac_map).vdev_id = ((nan_vdev_id) as u32);
    (vdev_mac_map).mac_id = ((mac_id) as u32);
    status = policy_mgr_get_current_hw_mode(psoc, (((&raw mut (hw_mode))) as *mut policy_mgr_hw_mode_params));
    if (((0 as u32)) == (status)) {
        policy_mgr_update_hw_mode_conn_info(psoc, (((1 as i32)) as u32), (((&raw mut (vdev_mac_map))) as *mut policy_mgr_vdev_mac_map), hw_mode, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_pdev_mac_freq_map));
    }
    return status;
}

// source line 13367
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_sap_go_on_2g(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut conn_index: u32 = 0 as u32;
    let mut ret: bool = ((0 as i32)) != 0;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_is_sap_go_on_2g\0".as_ptr()) as *const u8));
        return ret;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        conn_index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }; }
            if !(((conn_index) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if ((((((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode) == ((((1 as i32)) as u32)))) || (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode) == ((((3 as i32)) as u32)))))) && (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).freq) <= (wlan_reg_max_24ghz_chan_freq()))))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0)) {
                ret = ((1 as i32)) != 0;
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return ret;
}

// source line 13395
#[inline(always)]
unsafe extern "C" fn policy_mgr_is_chan_eligible_for_sap(mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut vdev_id: u8, mut freq: u32) -> bool {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut ch_state: u32 = 0 as u32;
    let mut sta_connected_pwr_type: u32 = 0 as u32;
    let mut ap_power_type_6g: u32 = (0 as u32);
    let mut is_eligible: bool = ((0 as i32)) != 0;
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*(pm_ctx)).psoc, vdev_id, (((24 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return ((0 as i32)) != 0;
    }
    ch_state = wlan_reg_get_channel_state_for_pwrmode((*(pm_ctx)).pdev, freq, (0 as i32));
    sta_connected_pwr_type = mlme_get_best_6g_power_type(vdev);
    wlan_reg_get_cur_6g_ap_pwr_type((*(pm_ctx)).pdev, (((&raw mut (ap_power_type_6g))) as *mut u32));
    if (((((((((wlan_reg_is_6ghz_psc_chan_freq(((freq) as u16))) as i32)) != 0) && (((ap_power_type_6g) == ((((2 as i32)) as u32)))))) && (((ch_state) == ((((3 as i32)) as u32)))))) && (((((sta_connected_pwr_type) == ((((2 as i32)) as u32)))) || (((sta_connected_pwr_type) == ((0 as u32))))))) {
        is_eligible = ((1 as i32)) != 0;
    }
    wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
    return is_eligible;
}

// source line 13437
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_restart_sap_required(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut freq: u32, mut scc_mode: u32) -> bool {
    let mut i: u8 = 0 as u8;
    let mut restart_required: bool = ((0 as i32)) != 0;
    let mut is_sta_p2p_cli: bool = false;
    let mut sap_on_dfs: bool = ((0 as i32)) != 0;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut connection: *mut policy_mgr_conc_connection_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_conc_connection_info);
    let mut sta_sap_scc_on_dfs_chan: bool = false;
    let mut sta_sap_scc_allowed_on_indoor_ch: bool = false;
    let mut user_config_freq: u32 = 0 as u32;
    let mut sap_found: bool = ((0 as i32)) != 0;
    let mut num_mcc_conn: u8 = (0 as u8);
    let mut num_scc_conn: u8 = (0 as u8);
    let mut num_5_or_6_conn: u8 = (0 as u8);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid psoc\0".as_ptr()) as *const u8), ((b"policy_mgr_is_restart_sap_required\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if policy_mgr_is_vdev_ll_lt_sap(psoc, ((vdev_id) as u32)) {
        if __policy_mgr_is_ll_lt_sap_restart_required(psoc, (0 as u32), ((b"policy_mgr_is_restart_sap_required\0".as_ptr()) as *const u8)) {
            return ((1 as i32)) != 0;
        }
        return ((0 as i32)) != 0;
    }
    if ((scc_mode) == ((0 as u32))) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"No scc required\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (((((wlan_nan_is_disc_active(psoc)) as i32)) != 0) && (((freq) == (wlan_nan_get_disc_24g_ch_freq(psoc))))) {
        return ((0 as i32)) != 0;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    connection = (((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
            if (!(((*(connection).wrapping_offset((i) as isize))).in_use)) {
                continue '__kf_loop_1;
            }
            if ((((*(connection).wrapping_offset((i) as isize))).vdev_id) == (((vdev_id) as u32))) {
                if (((((wlan_reg_is_5ghz_ch_freq(((*(connection).wrapping_offset((i) as isize))).freq)) as i32)) != 0) && ((((((((*(connection).wrapping_offset((i) as isize))).ch_flagext) as i32)) & ((6 as i32)))) != 0)) {
                    sap_on_dfs = ((1 as i32)) != 0;
                }
                sap_found = ((1 as i32)) != 0;
            } else {
                if ((((*(connection).wrapping_offset((i) as isize))).freq) == (freq)) {
                    { let __old = num_scc_conn; let __nv = (__old).wrapping_add(1); num_scc_conn = __nv; __old };
                } else {
                    { let __old = num_mcc_conn; let __nv = (__old).wrapping_add(1); num_mcc_conn = __nv; __old };
                }
                if (!(wlan_reg_is_24ghz_ch_freq(((*(connection).wrapping_offset((i) as isize))).freq))) {
                    { let __old = num_5_or_6_conn; let __nv = (__old).wrapping_add(1); num_5_or_6_conn = __nv; __old };
                }
            }
        }
    }
    if (!(sap_found)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev id: %d\0".as_ptr()) as *const u8), ((b"policy_mgr_is_restart_sap_required\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
        return ((0 as i32)) != 0;
    }
    if ((((((num_mcc_conn) as i32)) > ((1 as i32)))) && ((!((num_scc_conn) != 0)))) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"sap vdev %d has chan %d diff with %d exsting conn\0".as_ptr()) as *const u8), ((vdev_id) as i32), freq, ((num_mcc_conn) as i32));
        qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
        return ((1 as i32)) != 0;
    }
    sta_sap_scc_on_dfs_chan = policy_mgr_is_sta_sap_scc_allowed_on_dfs_chan(psoc);
    sta_sap_scc_allowed_on_indoor_ch = policy_mgr_get_sta_sap_scc_allowed_on_indoor_chnl(psoc);
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_2; }
            if (!(((*(connection).wrapping_offset((i) as isize))).in_use)) {
                continue '__kf_loop_2;
            }
            if ((((((((scc_mode) == ((((4 as i32)) as u32)))) && (((((*(connection).wrapping_offset((i) as isize))).mode) == ((((3 as i32)) as u32)))))) && (((((*(connection).wrapping_offset((i) as isize))).vdev_id) != (((vdev_id) as u32)))))) && ((((policy_mgr_2_freq_always_on_same_mac(psoc, freq, ((*(connection).wrapping_offset((i) as isize))).freq)) as i32)) != 0)) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"SAP:%d and GO:%d on same mac. Restart SAP \0".as_ptr()) as *const u8), freq, ((*(connection).wrapping_offset((i) as isize))).freq);
                restart_required = ((1 as i32)) != 0;
                break '__kf_loop_2;
            }
            is_sta_p2p_cli = ((((((*(connection).wrapping_offset((i) as isize))).mode) == ((0 as u32)))) || (((((*(connection).wrapping_offset((i) as isize))).mode) == ((((2 as i32)) as u32)))));
            if (!(is_sta_p2p_cli)) {
                continue '__kf_loop_2;
            }
            if ((((((*(connection).wrapping_offset((i) as isize))).freq) != (freq))) && ((((policy_mgr_are_2_freq_on_same_mac(psoc, freq, ((*(connection).wrapping_offset((i) as isize))).freq)) as i32)) != 0)) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"SAP:%d and STA:%d on same mac. Restart SAP \0".as_ptr()) as *const u8), freq, ((*(connection).wrapping_offset((i) as isize))).freq);
                restart_required = ((1 as i32)) != 0;
                break '__kf_loop_2;
            }
            if ((((((((*(connection).wrapping_offset((i) as isize))).freq) == (freq))) && ((!(sta_sap_scc_on_dfs_chan))))) && ((((sap_on_dfs) as i32)) != 0)) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"Move SAP out of DFS ch:%d\0".as_ptr()) as *const u8), freq);
                restart_required = ((1 as i32)) != 0;
                break '__kf_loop_2;
            }
            if ((((((((*(connection).wrapping_offset((i) as isize))).freq) == (freq))) && ((!(sta_sap_scc_allowed_on_indoor_ch))))) && ((((wlan_reg_is_freq_indoor((*(pm_ctx)).pdev, ((*(connection).wrapping_offset((i) as isize))).freq)) as i32)) != 0)) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"Move SAP out of indoor ch:%d\0".as_ptr()) as *const u8), freq);
                restart_required = ((1 as i32)) != 0;
                break '__kf_loop_2;
            }
            user_config_freq = policy_mgr_get_user_config_sap_freq(psoc, vdev_id);
            if ((((((((((((*(connection).wrapping_offset((i) as isize))).freq) != (freq))) && ((((wlan_reg_is_24ghz_ch_freq(freq)) as i32)) != 0))) && ((((wlan_reg_is_5ghz_ch_freq(((*(connection).wrapping_offset((i) as isize))).freq)) as i32)) != 0))) && ((!(wlan_reg_is_dfs_for_freq((*(pm_ctx)).pdev, ((*(connection).wrapping_offset((i) as isize))).freq)))))) && ((((wlan_reg_is_5ghz_ch_freq(user_config_freq)) as i32)) != 0)) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"Move SAP from:%d to STA ch:%d  (sap start freq:%d)\0".as_ptr()) as *const u8), freq, ((*(connection).wrapping_offset((i) as isize))).freq, user_config_freq);
                restart_required = ((1 as i32)) != 0;
                if (((((wlan_reg_is_freq_indoor((*(pm_ctx)).pdev, ((*(connection).wrapping_offset((i) as isize))).freq)) as i32)) != 0) && ((!(sta_sap_scc_allowed_on_indoor_ch)))) {
                    restart_required = ((0 as i32)) != 0;
                }
                break '__kf_loop_2;
            }
            if ((((((((((*(connection).wrapping_offset((i) as isize))).freq) != (freq))) && ((((wlan_reg_is_24ghz_ch_freq(((*(connection).wrapping_offset((i) as isize))).freq)) as i32)) != 0))) && ((((wlan_reg_is_5ghz_ch_freq(freq)) as i32)) != 0))) && ((!(policy_mgr_is_sap_go_interface_allowed_on_indoor((*(pm_ctx)).pdev, vdev_id, freq))))) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"SAP in indoor freq: sta:%d sap:%d\0".as_ptr()) as *const u8), ((*(connection).wrapping_offset((i) as isize))).freq, freq);
                restart_required = ((1 as i32)) != 0;
            }
            if ((((((scc_mode) == ((((4 as i32)) as u32)))) && ((((wlan_reg_is_24ghz_ch_freq(freq)) as i32)) != 0))) && ((user_config_freq) != 0)) {
                if ((((((((*(connection).wrapping_offset((i) as isize))).freq) == (freq))) && ((!((num_5_or_6_conn) != 0))))) && ((!(wlan_reg_is_24ghz_ch_freq(user_config_freq))))) {
                    __qdf_trace_noop((((79 as i32)) as u32), ((b"SAP move to user configure %d from %d\0".as_ptr()) as *const u8), user_config_freq, freq);
                    restart_required = ((1 as i32)) != 0;
                } else {
                    if ((((((((*(connection).wrapping_offset((i) as isize))).freq) != (freq))) && ((((wlan_reg_is_6ghz_chan_freq(((user_config_freq) as u16))) as i32)) != 0))) && ((((policy_mgr_is_chan_eligible_for_sap(pm_ctx, ((((*(connection).wrapping_offset((i) as isize))).vdev_id) as u8), ((*(connection).wrapping_offset((i) as isize))).freq)) as i32)) != 0)) {
                        __qdf_trace_noop((((79 as i32)) as u32), ((b"Move SAP to STA 6 GHz channel\0".as_ptr()) as *const u8));
                        restart_required = ((1 as i32)) != 0;
                    }
                }
            }
        }
    }
    if (((!(restart_required))) && ((((policy_mgr_is_restart_sap_required_with_mlo_sta(psoc, vdev_id, freq)) as i32)) != 0)) {
        restart_required = ((1 as i32)) != 0;
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return restart_required;
}

// source line 13649
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_roam_enabled_sta_session_id(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u8 {
    let mut list: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut index: u32 = 0 as u32;
    let mut count: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut assoc_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_roam_enabled_sta_session_id\0".as_ptr()) as *const u8));
        return (((255 as i32)) as u8);
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((24 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev\0".as_ptr()) as *const u8), ((b"policy_mgr_get_roam_enabled_sta_session_id\0".as_ptr()) as *const u8));
        return (((255 as i32)) as u8);
    }
    if wlan_vdev_mlme_is_link_sta_vdev(vdev) {
        assoc_vdev = ucfg_mlo_get_assoc_link_vdev(vdev);
        if ((!(assoc_vdev).is_null()) && ((((ucfg_cm_is_vdev_active(assoc_vdev)) as i32)) != 0)) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"replace link vdev %d with assoc vdev %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((wlan_vdev_get_id(assoc_vdev)) as i32));
            vdev_id = wlan_vdev_get_id(assoc_vdev);
        }
    }
    wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
    count = policy_mgr_mode_specific_connection_count(psoc, (0 as u32), (((&raw mut (list))) as *mut u32));
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
            if !(((index) < (count))) { break '__kf_loop_1; }
            if ((((vdev_id) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list))) as *mut u32)).wrapping_offset((index) as isize))) as isize))).vdev_id)) {
                continue '__kf_loop_1;
            }
            if ((mlme_get_roam_state(psoc, ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list))) as *mut u32)).wrapping_offset((index) as isize))) as isize))).vdev_id) as u8))) >= ((((1 as i32)) as u32))) {
                qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
                return ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list))) as *mut u32)).wrapping_offset((index) as isize))) as isize))).vdev_id) as u8);
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return (((255 as i32)) as u8);
}

// source line 13699
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_sta_mon_concurrency(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut conc_mode: u32 = 0 as u32;
    if wlan_mlme_is_sta_mon_conc_supported(psoc) {
        conc_mode = policy_mgr_get_concurrency_mode(psoc);
        if (((((conc_mode) & ((((1 as i32)) as u32)))) != 0) && ((((conc_mode) & ((((64 as i32)) as u32)))) != 0)) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STA + MON mode is UP\0".as_ptr()) as *const u8), ((b"policy_mgr_is_sta_mon_concurrency\0".as_ptr()) as *const u8));
            return ((1 as i32)) != 0;
        }
    }
    return ((0 as i32)) != 0;
}

// source line 13714
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_check_mon_concurrency(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut num_open_session: u8 = (0 as u8);
    if ((policy_mgr_mode_specific_num_open_sessions(psoc, (((6 as i32)) as u32), (((&raw mut (num_open_session))) as *mut u8))) != ((0 as u32))) {
        return (((4 as i32)) as u32);
    }
    if (num_open_session) != 0 {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: monitor mode already exists, only one is possible\0".as_ptr()) as *const u8), ((b"policy_mgr_check_mon_concurrency\0".as_ptr()) as *const u8));
        return (((8 as i32)) as u32);
    }
    num_open_session = ((policy_mgr_get_sap_mode_count(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) as u8);
    if (num_open_session) != 0 {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cannot add monitor mode, due to SAP concurrency\0".as_ptr()) as *const u8), ((b"policy_mgr_check_mon_concurrency\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    num_open_session = ((policy_mgr_mode_specific_connection_count(psoc, (((2 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) as u8);
    if (num_open_session) != 0 {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cannot add monitor mode, due to P2P CLIENT concurrency\0".as_ptr()) as *const u8), ((b"policy_mgr_check_mon_concurrency\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    num_open_session = ((policy_mgr_mode_specific_connection_count(psoc, (((3 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) as u8);
    if (num_open_session) != 0 {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cannot add monitor mode, due to P2P GO concurrency\0".as_ptr()) as *const u8), ((b"policy_mgr_check_mon_concurrency\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    num_open_session = ((policy_mgr_mode_specific_connection_count(psoc, (((5 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) as u8);
    if (num_open_session) != 0 {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cannot add monitor mode, due to NAN concurrency\0".as_ptr()) as *const u8), ((b"policy_mgr_check_mon_concurrency\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    num_open_session = ((policy_mgr_mode_specific_connection_count(psoc, (((7 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) as u8);
    if (num_open_session) != 0 {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cannot add monitor mode, due to Passthru concurrency\0".as_ptr()) as *const u8), ((b"policy_mgr_check_mon_concurrency\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 13779
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_hwmode_offload_enabled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid WMI handle\0".as_ptr()) as *const u8), ((b"policy_mgr_is_hwmode_offload_enabled\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return wmi_service_enabled(wmi_handle, (((256 as i32)) as u32));
}

// source line 13793
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_ap_ap_mcc_allow(mut psoc: *mut wlan_objmgr_psoc, mut pdev: *mut wlan_objmgr_pdev, mut vdev: *mut wlan_objmgr_vdev, mut ch_freq: u32, mut ch_width: u32, mut con_vdev_id: *mut u8, mut con_freq: *mut u32) -> bool {
    let mut mode: u32 = 0 as u32;
    let mut con_mode: u32 = 0 as u32;
    let mut conc_ext_flags: conc_ext_flag = core::mem::zeroed::<conc_ext_flag>();
    let mut cc_count: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut ap_index: u32 = 0 as u32;
    let mut found: bool = ((0 as i32)) != 0;
    let mut op_freq: [u32; 8] = core::mem::zeroed::<[u32; 8]>();
    let mut vdev_id: [u8; 8] = core::mem::zeroed::<[u8; 8]>();
    let mut status: u32 = 0 as u32;
    let mut pcl: policy_mgr_pcl_list = core::mem::zeroed::<policy_mgr_pcl_list>();
    if (((((!(!(psoc).is_null()))) || ((!(!(vdev).is_null()))))) || ((!(!(pdev).is_null())))) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"psoc or vdev or pdev is NULL\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    cc_count = policy_mgr_get_mode_specific_conn_info(psoc, (((((((&raw mut (op_freq))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (((((((&raw mut (vdev_id))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((1 as i32)) as u32));
    if ((cc_count) < ((((4 as i32)) as u32))) {
        cc_count = ((cc_count).wrapping_add(policy_mgr_get_mode_specific_conn_info(psoc, (((((((&raw mut (op_freq))) as *mut u32)).wrapping_offset((cc_count) as isize))) as *mut u32), (((((((&raw mut (vdev_id))) as *mut u8)).wrapping_offset((cc_count) as isize))) as *mut u8), (((3 as i32)) as u32))));
    }
    if (!((cc_count) != 0)) {
        return ((1 as i32)) != 0;
    }
    mode = wlan_vdev_mlme_get_opmode(vdev);
    con_mode = policy_mgr_qdf_opmode_to_pm_con_mode(psoc, mode, wlan_vdev_get_id(vdev));
    qdf_mem_zero((((((&raw mut (pcl))) as *mut policy_mgr_pcl_list)) as *mut core::ffi::c_void), (((516u64)) as u32));
    status = policy_mgr_get_pcl(psoc, con_mode, (((&raw mut (pcl).pcl_list)) as *mut u32), (((&raw mut (pcl).pcl_len)) as *mut u32), (((&raw mut (pcl).weight_list)) as *mut u8), (((102 as u64)) as u32), wlan_vdev_get_id(vdev));
    if (!(((pcl).pcl_len) != 0)) {
        return ((1 as i32)) != 0;
    }
    ap_index = cc_count;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((pcl).pcl_len))) { break '__kf_loop_1; }
            {
                j = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (cc_count))) { break '__kf_loop_2; }
                    if (((*((((&raw mut (op_freq))) as *mut u32)).wrapping_offset((j) as isize))) == ((*((((&raw mut (pcl).pcl_list)) as *mut u32)).wrapping_offset((i) as isize)))) {
                        break '__kf_loop_2;
                    }
                }
            }
            if ((j) >= (cc_count)) {
                continue '__kf_loop_1;
            }
            if ((ch_freq) == ((*((((&raw mut (op_freq))) as *mut u32)).wrapping_offset((j) as isize)))) {
                ap_index = j;
                break '__kf_loop_1;
            }
            if (!(policy_mgr_is_hw_dbs_capable(psoc))) {
                ap_index = j;
                break '__kf_loop_1;
            }
            if (((((wlan_reg_is_same_band_freqs(ch_freq, (*((((&raw mut (op_freq))) as *mut u32)).wrapping_offset((j) as isize)))) as i32)) != 0) && ((!(policy_mgr_are_sbs_chan(psoc, ch_freq, (*((((&raw mut (op_freq))) as *mut u32)).wrapping_offset((j) as isize))))))) {
                ap_index = j;
                break '__kf_loop_1;
            }
            if (((((wlan_reg_is_same_band_freqs(ch_freq, (*((((&raw mut (op_freq))) as *mut u32)).wrapping_offset((j) as isize)))) as i32)) != 0) && (((policy_mgr_get_connection_count(psoc)) > ((((2 as i32)) as u32))))) {
                ap_index = j;
                break '__kf_loop_1;
            }
            if ((((policy_mgr_get_connection_count(psoc)) >= ((((3 as i32)) as u32)))) && ((!(found)))) {
                if ((ch_freq) == ((*((((&raw mut (pcl).pcl_list)) as *mut u32)).wrapping_offset((i) as isize)))) {
                    found = ((1 as i32)) != 0;
                }
            }
        }
    }
    if ((((policy_mgr_get_connection_count(psoc)) >= ((((3 as i32)) as u32)))) && ((!(found)))) {
        ap_index = (0 as u32);
    }
    if ((ap_index) >= (cc_count)) {
        return ((1 as i32)) != 0;
    }
    (*(con_freq)) = (*((((&raw mut (op_freq))) as *mut u32)).wrapping_offset((ap_index) as isize));
    (*(con_vdev_id)) = (*((((&raw mut (vdev_id))) as *mut u8)).wrapping_offset((ap_index) as isize));
    (conc_ext_flags).value = policy_mgr_get_conc_ext_flags(vdev, ((0 as i32)) != 0);
    if (!(policy_mgr_allow_concurrency(psoc, con_mode, ch_freq, policy_mgr_get_bw(ch_width), (conc_ext_flags).value, wlan_vdev_get_id(vdev)))) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"AP AP mcc not allowed, try to override 2nd SAP/GO chan\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (((((*(con_freq))) == (ch_freq))) && (((((wlan_reg_get_bw_value(ch_width)) as i32)) > ((20 as i32))))) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 13913
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_any_other_vdev_on_same_mac_as_freq(mut psoc: *mut wlan_objmgr_psoc, mut freq: u32, mut vdev_id: u8) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut conn_index: u32 = (0 as u32);
    let mut same_mac: bool = ((0 as i32)) != 0;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_any_other_vdev_on_same_mac_as_freq\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        conn_index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }; }
            if !(((conn_index) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if (!(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use)) {
                continue '__kf_loop_1;
            }
            if ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).vdev_id) == (((vdev_id) as u32))) {
                continue '__kf_loop_1;
            }
            if ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode) == ((((4 as i32)) as u32)))) || (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode) == ((((5 as i32)) as u32))))) {
                continue '__kf_loop_1;
            }
            if policy_mgr_are_2_freq_on_same_mac(psoc, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).freq, freq) {
                same_mac = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return same_mac;
}

// source line 13954
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_sbs_cfg(mut psoc: *mut wlan_objmgr_psoc, mut sbs: *mut bool) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_ctx is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_get_sbs_cfg\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(sbs)) = ((*(pm_ctx)).cfg).sbs_enable;
    return (0 as u32);
}

// source line 13969
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_sr_same_mac_conc_enabled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut sr_conc_enabled: bool = false;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_sr_same_mac_conc_enabled\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"policy_mgr_sr_same_mac_conc_enabled\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    sr_conc_enabled = policy_mgr_get_same_mac_conc_sr_status(psoc);
    return (((((sr_conc_enabled) as i32)) != 0) && ((((wmi_service_enabled(wmi_handle, (((286 as i32)) as u32))) as i32)) != 0));
}

// source line 14002
unsafe extern "C" fn _policy_mgr_get_ll_sap_freq(mut psoc: *mut wlan_objmgr_psoc, mut ap_type: u32) -> u32 {
    let mut sap_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut conn_idx: u32 = (0 as u32);
    let mut vdev_id: u32 = 0 as u32;
    let mut is_ll_sap_present: bool = ((0 as i32)) != 0;
    let mut freq: u32 = (0 as u32);
    let mut profile: u32 = (0 as u32);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_ctx is NULL\0".as_ptr()) as *const u8), ((b"_policy_mgr_get_ll_sap_freq\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        conn_idx = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_idx; let __nv = (__old).wrapping_add(1); conn_idx = __nv; __old }; }
            if !(((conn_idx) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if (!((((((policy_mgr_is_sap_mode(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_idx) as isize))).mode)) as i32)) != 0) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_idx) as isize))).in_use) as i32)) != 0)))) {
                continue '__kf_loop_1;
            }
            vdev_id = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_idx) as isize))).vdev_id;
            freq = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_idx) as isize))).freq;
            sap_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, ((vdev_id) as u8), (((24 as i32)) as u32));
            if (!(!(sap_vdev).is_null())) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d: not a sap vdev\0".as_ptr()) as *const u8), ((b"_policy_mgr_get_ll_sap_freq\0".as_ptr()) as *const u8), vdev_id);
                continue '__kf_loop_1;
            }
            profile = wlan_mlme_get_ap_policy(sap_vdev);
            wlan_objmgr_vdev_release_ref(sap_vdev, (((24 as i32)) as u32));
            match ((ap_type) as i128) {
                0 => '__kf_sw_2: {
                    if ((profile) == ((((3 as i32)) as u32))) {
                        is_ll_sap_present = ((1 as i32)) != 0;
                    }
                    break '__kf_sw_2;
                },
                1 => '__kf_sw_2: {
                    if ((((profile) == ((((1 as i32)) as u32)))) || (((profile) == ((((2 as i32)) as u32))))) {
                        is_ll_sap_present = ((1 as i32)) != 0;
                    }
                    break '__kf_sw_2;
                },
                2 => '__kf_sw_2: {
                    if ((((((profile) == ((((1 as i32)) as u32)))) || (((profile) == ((((3 as i32)) as u32)))))) || (((profile) == ((((2 as i32)) as u32))))) {
                        is_ll_sap_present = ((1 as i32)) != 0;
                    }
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
            }
            if (!(is_ll_sap_present)) {
                continue '__kf_loop_1;
            }
            __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"LL SAP %d present with vdev_id %d and freq %d\0".as_ptr()) as *const u8), ap_type, vdev_id, freq);
            qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
            return freq;
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return (0 as u32);
}

// source line 14077
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_ll_sap_freq(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return _policy_mgr_get_ll_sap_freq(psoc, (((2 as i32)) as u32));
}

// source line 14082
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_ll_ht_sap_freq(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return _policy_mgr_get_ll_sap_freq(psoc, (0 as u32));
}

// source line 14087
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_ll_lt_sap_freq(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return _policy_mgr_get_ll_sap_freq(psoc, (((1 as i32)) as u32));
}

// source line 14093
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_update_indoor_concurrency(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut discon_freq: u32, mut r#type: u32) -> bool {
    let mut ch_freq: u32 = 0 as u32;
    let mut mode: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut ch_width: u32 = (((8 as i32)) as u32);
    let mut indoor_support: bool = ((0 as i32)) != 0;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pm context\0".as_ptr()) as *const u8), ((b"policy_mgr_update_indoor_concurrency\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    ucfg_mlme_get_indoor_channel_support(psoc, (((&raw mut (indoor_support))) as *mut bool));
    if (((((indoor_support) as i32)) != 0) || ((!(policy_mgr_get_sta_sap_scc_allowed_on_indoor_chnl(psoc))))) {
        return ((0 as i32)) != 0;
    }
    mode = wlan_get_opmode_from_vdev_id((*(pm_ctx)).pdev, vdev_id);
    if ((((r#type) != ((((2 as i32)) as u32)))) && (((((mode) != ((0 as u32)))) && (((mode) != ((((2 as i32)) as u32))))))) {
        return ((0 as i32)) != 0;
    } else {
        if ((((r#type) == ((((2 as i32)) as u32)))) && (((((mode) != ((((1 as i32)) as u32)))) && (((mode) != ((((3 as i32)) as u32))))))) {
            return ((0 as i32)) != 0;
        }
    }
    match ((r#type) as i128) {
        0 | 3 | 4 => '__kf_sw_1: {
            policy_mgr_get_chan_by_session_id(psoc, vdev_id, (((&raw mut (ch_freq))) as *mut u32));
            ch_width = policy_mgr_get_bw_by_session_id(psoc, vdev_id);
            break '__kf_sw_1;
        },
        1 | 2 => '__kf_sw_1: {
            ch_freq = discon_freq;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
    }
    if ((((r#type) != ((((3 as i32)) as u32)))) && ((!((((((wlan_reg_is_5ghz_ch_freq(ch_freq)) as i32)) != 0) && ((((wlan_reg_is_freq_indoor((*(pm_ctx)).pdev, ch_freq)) as i32)) != 0)))))) {
        return ((0 as i32)) != 0;
    } else {
        if ((r#type) == ((((3 as i32)) as u32))) {
            if (!((((((((wlan_reg_is_5ghz_ch_freq(ch_freq)) as i32)) != 0) && ((((wlan_reg_is_freq_indoor((*(pm_ctx)).pdev, ch_freq)) as i32)) != 0))) || ((((((wlan_reg_is_5ghz_ch_freq(discon_freq)) as i32)) != 0) && ((((wlan_reg_is_freq_indoor((*(pm_ctx)).pdev, discon_freq)) as i32)) != 0)))))) {
                return ((0 as i32)) != 0;
            }
        }
    }
    match ((r#type) as i128) {
        0 => '__kf_sw_2: {
            wlan_reg_modify_indoor_concurrency((*(pm_ctx)).pdev, vdev_id, ch_freq, ch_width, ((1 as i32)) != 0);
            break '__kf_sw_2;
        },
        1 => '__kf_sw_2: {
            wlan_reg_modify_indoor_concurrency((*(pm_ctx)).pdev, vdev_id, (0 as u32), (((8 as i32)) as u32), ((0 as i32)) != 0);
            break '__kf_sw_2;
        },
        3 => '__kf_sw_2: {
            wlan_reg_modify_indoor_concurrency((*(pm_ctx)).pdev, vdev_id, (0 as u32), (((8 as i32)) as u32), ((0 as i32)) != 0);
            if wlan_reg_is_freq_indoor((*(pm_ctx)).pdev, ch_freq) {
                wlan_reg_modify_indoor_concurrency((*(pm_ctx)).pdev, vdev_id, ch_freq, ch_width, ((1 as i32)) != 0);
            }
            break '__kf_sw_2;
        },
        2 => '__kf_sw_2: {
            if ((policy_mgr_get_connection_count_with_ch_freq(ch_freq)) > ((((1 as i32)) as u32))) {
                return ((0 as i32)) != 0;
            }
            wlan_reg_modify_indoor_concurrency((*(pm_ctx)).pdev, (((255 as i32)) as u8), ch_freq, (((8 as i32)) as u32), ((0 as i32)) != 0);
            break '__kf_sw_2;
        },
        4 => '__kf_sw_2: {
            wlan_reg_modify_indoor_concurrency((*(pm_ctx)).pdev, vdev_id, ch_freq, ch_width, ((1 as i32)) != 0);
            return ((0 as i32)) != 0;
        },
        _ => {}
    }
    return ((1 as i32)) != 0;
}

// source line 14198
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_conc_sap_present_on_sta_freq(mut psoc: *mut wlan_objmgr_psoc, mut mode: u32, mut ch_freq: u32) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut i: u8 = 0 as u8;
    let mut sap_go_exists: bool = ((0 as i32)) != 0;
    let mut cmode: u32 = 0 as u32;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pm context\0".as_ptr()) as *const u8), ((b"policy_mgr_is_conc_sap_present_on_sta_freq\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if ((((mode) != ((0 as u32)))) && (((mode) != ((((2 as i32)) as u32))))) {
        return ((0 as i32)) != 0;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
            cmode = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).mode;
            if (((((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).in_use) as i32)) != 0) && (((ch_freq) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).freq))))) && (((((cmode) == ((((1 as i32)) as u32)))) || (((cmode) == ((((3 as i32)) as u32))))))) {
                sap_go_exists = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return sap_go_exists;
}

// source line 14231
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_sap_mode(mut mode: u32) -> bool {
    if ((((mode) == ((((1 as i32)) as u32)))) || (((mode) == ((((6 as i32)) as u32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 14239
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_beaconing_mode(mut mode: u32) -> bool {
    if ((((((mode) == ((((1 as i32)) as u32)))) || (((mode) == ((((6 as i32)) as u32)))))) || (((mode) == ((((3 as i32)) as u32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 14248
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_nan_sap_scc_on_lte_coex_chnl(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_ctx is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_get_nan_sap_scc_on_lte_coex_chnl\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (((*(pm_ctx)).cfg).nan_sap_scc_on_lte_coex_chnl) != 0;
}

// source line 14261
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_reset_sap_mandatory_channels(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_reset_sap_mandatory_channels\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(pm_ctx)).sap_mandatory_channels_len = (0 as u32);
    qdf_mem_zero((((((&raw mut (*(pm_ctx)).sap_mandatory_channels)) as *mut u32)) as *mut core::ffi::c_void), (((408 as u64)) as u32));
    return (0 as u32);
}

// source line 14279
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_freq_on_mac_id(mut freq_range: *mut policy_mgr_freq_range, mut freq: u32, mut mac_id: u8) -> bool {
    return ((((((freq) >= (((*(freq_range).wrapping_offset((mac_id) as isize))).low_2ghz_freq))) && (((freq) <= (((*(freq_range).wrapping_offset((mac_id) as isize))).high_2ghz_freq))))) || (((((freq) >= (((*(freq_range).wrapping_offset((mac_id) as isize))).low_5ghz_freq))) && (((freq) <= (((*(freq_range).wrapping_offset((mac_id) as isize))).high_5ghz_freq))))));
}

// source line 14285
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_vdev_same_freq_new_conn(mut psoc: *mut wlan_objmgr_psoc, mut self_vdev_id: u8, mut new_freq: u32, mut vdev_id: *mut u8) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut r#match: bool = ((0 as i32)) != 0;
    let mut i: u32 = 0 as u32;
    pm_ctx = policy_mgr_get_context(psoc);
    if core::hint::unlikely((!(!(pm_ctx).is_null()))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pm_ctx\0".as_ptr()) as *const u8), ((b"policy_mgr_get_vdev_same_freq_new_conn\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if (((((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).in_use) as i32)) != 0) && (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).freq) == (new_freq))))) && (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).vdev_id) != (((self_vdev_id) as u32))))) {
                r#match = ((1 as i32)) != 0;
                (*(vdev_id)) = ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).vdev_id) as u8);
                __qdf_trace_noop((((79 as i32)) as u32), ((b"new_freq %d matched with vdev_id %d\0".as_ptr()) as *const u8), new_freq, (((*(vdev_id))) as i32));
                break '__kf_loop_1;
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return r#match;
}

// source line 14317
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_vdev_diff_freq_new_conn(mut psoc: *mut wlan_objmgr_psoc, mut new_freq: u32, mut vdev_id: *mut u8) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut r#match: bool = ((0 as i32)) != 0;
    let mut i: u32 = 0 as u32;
    pm_ctx = policy_mgr_get_context(psoc);
    if core::hint::unlikely((!(!(pm_ctx).is_null()))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pm_ctx\0".as_ptr()) as *const u8), ((b"policy_mgr_get_vdev_diff_freq_new_conn\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if (((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).in_use) as i32)) != 0) && (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).freq) != (new_freq)))) {
                r#match = ((1 as i32)) != 0;
                (*(vdev_id)) = ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).vdev_id) as u8);
                __qdf_trace_noop((((79 as i32)) as u32), ((b"new_freq %d matched with vdev_id %d\0".as_ptr()) as *const u8), new_freq, (((*(vdev_id))) as i32));
                break '__kf_loop_1;
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return r#match;
}

// source line 14348
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_connection_max_channel_width(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut bw: u32 = (((3 as i32)) as u32);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut conn_index: u32 = (0 as u32);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_ctx is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_get_connection_max_channel_width\0".as_ptr()) as *const u8));
        return (((3 as i32)) as u32);
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        conn_index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }; }
            if !(((conn_index) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if (((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0) && (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).bw) > (bw)))) {
                bw = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).bw;
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return bw;
}

// source line 14375
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_allow_non_force_link_bitmap(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut no_forced_bitmap: u16, mut force_inactive_bitmap: u16) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut vdev_id_num: u8 = 0 as u8;
    let mut vdev_ids: [u8; 2] = core::mem::zeroed::<[u8; 2]>();
    let mut vdev_id_bitmap_sz: u32 = 0 as u32;
    let mut vdev_id_bitmap: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut i: u8 = 0 as u8;
    let mut conc_ext_flags: conc_ext_flag = core::mem::zeroed::<conc_ext_flag>();
    let mut ml_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut allow: bool = false;
    let mut freq: u32 = 0 as u32;
    let mut bss_chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut info: [policy_mgr_conc_connection_info; 4] = core::mem::zeroed::<[policy_mgr_conc_connection_info; 4]>();
    let mut num_del: u8 = 0 as u8;
    let mut num_del_total: u8 = 0 as u8;
    let mut vdev_id_num2: u8 = 0 as u8;
    let mut vdev_ids2: [u8; 2] = core::mem::zeroed::<[u8; 2]>();
    let mut standby_link_bitmap: u32 = 0 as u32;
    let mut standby_freq: u32 = 0 as u32;
    '__lbl_restore_conn: {
        vdev_id_num = (0 as u8);
        allow = ((1 as i32)) != 0;
        freq = (0 as u32);
        info = { let mut __init: [policy_mgr_conc_connection_info; 4] = core::mem::zeroed();
__init[0].mode = (0 as u32);
__init };
        num_del_total = (0 as u8);
        vdev_id_num2 = (0 as u8);
        standby_freq = (0 as u32);
        pm_ctx = policy_mgr_get_context(psoc);
        if (!(!(pm_ctx).is_null())) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_allow_non_force_link_bitmap\0".as_ptr()) as *const u8));
            return ((0 as i32)) != 0;
        }
        standby_link_bitmap = ml_nlink_get_standby_link_bitmap(psoc, vdev);
        { let __old = standby_link_bitmap; let __nv = (__old & (((no_forced_bitmap) as u32))); standby_link_bitmap = __nv; __nv };
        if (standby_link_bitmap) != 0 {
            standby_freq = ml_nlink_get_standby_link_freq(psoc, vdev, standby_link_bitmap);
        }
        ml_nlink_convert_linkid_bitmap_to_vdev_bitmap(psoc, vdev, ((no_forced_bitmap) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (((&raw mut (vdev_id_bitmap_sz))) as *mut u32), (((&raw mut (vdev_id_bitmap))) as *mut u32), (((&raw mut (vdev_id_num))) as *mut u8), (((&raw mut (vdev_ids))) as *mut u8));
        if (((!((vdev_id_num) != 0))) && ((!((standby_freq) != 0)))) {
            return ((1 as i32)) != 0;
        }
        vdev_id_num2 = (0 as u8);
        if (force_inactive_bitmap) != 0 {
            ml_nlink_convert_linkid_bitmap_to_vdev_bitmap(psoc, vdev, ((force_inactive_bitmap) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (((&raw mut (vdev_id_bitmap_sz))) as *mut u32), (((&raw mut (vdev_id_bitmap))) as *mut u32), (((&raw mut (vdev_id_num2))) as *mut u8), (((&raw mut (vdev_ids2))) as *mut u8));
        }
        qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < (((vdev_id_num2) as i32)))) { break '__kf_loop_1; }
                if ((((num_del_total) as u64)) >= ((4 as u64))) {
                    break '__kf_loop_1;
                }
                num_del = (0 as u8);
                policy_mgr_store_and_del_conn_info_by_vdev_id(psoc, (((*((((&raw mut (vdev_ids2))) as *mut u8)).wrapping_offset((i) as isize))) as u32), (((((((&raw mut (info))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((num_del_total) as isize))) as *mut policy_mgr_conc_connection_info), (((&raw mut (num_del))) as *mut u8));
                { let __old = num_del_total; let __nv = __old.wrapping_add(((((num_del) as i32)) as u8)); num_del_total = __nv; __nv };
            }
        }
        if (standby_freq) != 0 {
            (conc_ext_flags).value = (0 as u32);
            conc_ext_flag::__bf_set_mlo((((&raw mut (conc_ext_flags))) as *mut conc_ext_flag), (((1 as i32)) as u32));
            conc_ext_flag::__bf_set_mlo_link_assoc_connected((((&raw mut (conc_ext_flags))) as *mut conc_ext_flag), (((1 as i32)) as u32));
            if (!(policy_mgr_is_concurrency_allowed(psoc, (0 as u32), standby_freq, (((3 as i32)) as u32), (conc_ext_flags).value, (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_pcl_list)))) {
                allow = ((0 as i32)) != 0;
                __qdf_trace_noop((((79 as i32)) as u32), ((b"not allow - standby link 0x%x freq %d active due to conc\0".as_ptr()) as *const u8), standby_link_bitmap, standby_freq);
                break '__lbl_restore_conn;
            }
        }
        {
            i = (0 as u8);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < (((vdev_id_num) as i32)))) { break '__kf_loop_2; }
                ml_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (*((((&raw mut (vdev_ids))) as *mut u8)).wrapping_offset((i) as isize)), (((90 as i32)) as u32));
                if (!(!(ml_vdev).is_null())) {
                    qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev id %d \0".as_ptr()) as *const u8), ((b"policy_mgr_allow_non_force_link_bitmap\0".as_ptr()) as *const u8), (((*((((&raw mut (vdev_ids))) as *mut u8)).wrapping_offset((i) as isize))) as i32));
                    continue '__kf_loop_2;
                }
                if (!(policy_mgr_vdev_is_force_inactive(psoc, (*((((&raw mut (vdev_ids))) as *mut u8)).wrapping_offset((i) as isize))))) {
                    wlan_objmgr_vdev_release_ref(ml_vdev, (((90 as i32)) as u32));
                    continue '__kf_loop_2;
                }
                (conc_ext_flags).value = policy_mgr_get_conc_ext_flags(ml_vdev, ((1 as i32)) != 0);
                bss_chan = wlan_vdev_mlme_get_bss_chan(ml_vdev);
                if !(bss_chan).is_null() {
                    freq = (((*(bss_chan)).ch_freq) as u32);
                }
                if (!(policy_mgr_is_concurrency_allowed(psoc, (0 as u32), freq, (((3 as i32)) as u32), (conc_ext_flags).value, (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_pcl_list)))) {
                    wlan_objmgr_vdev_release_ref(ml_vdev, (((90 as i32)) as u32));
                    break '__kf_loop_2;
                }
                wlan_objmgr_vdev_release_ref(ml_vdev, (((90 as i32)) as u32));
            }
        }
        if ((((i) as i32)) < (((vdev_id_num) as i32))) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"not allow - vdev %d freq %d active due to conc\0".as_ptr()) as *const u8), (((*((((&raw mut (vdev_ids))) as *mut u8)).wrapping_offset((i) as isize))) as i32), freq);
            allow = ((0 as i32)) != 0;
        }
    } // label: restore_conn
    if ((((num_del_total) as i32)) > ((0 as i32))) {
        policy_mgr_restore_deleted_conn_info(psoc, (((&raw mut (info))) as *mut policy_mgr_conc_connection_info), num_del_total);
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return allow;
    false
}

// source line 14513
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_update_disallowed_mode_bitmap(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut req: *mut mlo_link_set_active_req, mut link_control_flags: u32) -> bool {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut emlsr_disable_req: u32 = 0 as u32;
    if (!(!(vdev).is_null())) {
        return ((0 as i32)) != 0;
    }
    if (!(!(req).is_null())) {
        return ((0 as i32)) != 0;
    }
    mlo_dev_ctx = (*(vdev)).mlo_dev_ctx;
    if (!(!(mlo_dev_ctx).is_null())) {
        return ((0 as i32)) != 0;
    }
    if (((!(policy_mgr_is_mlo_in_mode_emlsr(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))))) || ((!(wlan_mlme_is_aux_emlsr_support(psoc))))) {
        return ((0 as i32)) != 0;
    }
    emlsr_disable_req = ml_nlink_get_emlsr_mode_disable_req(psoc, vdev);
    { let __old = emlsr_disable_req; let __nv = (__old & ((((510 as i32)) as u32))); emlsr_disable_req = __nv; __nv };
    policy_mgr_init_disallow_mode_bmap(req);
    if (((!((emlsr_disable_req) != 0))) && (((policy_mgr_get_connection_count_with_mlo(psoc)) == ((((1 as i32)) as u32))))) {
        ml_nlink_clr_emlsr_mode_disable_req(psoc, vdev, (((1 as i32)) as u32));
        ml_nlink_populate_disallow_modes(psoc, vdev, req, link_control_flags);
    } else {
        ml_nlink_populate_disallow_modes(psoc, vdev, req, link_control_flags);
    }
    return ((1 as i32)) != 0;
}

// source line 14560
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_init_disallow_mode_bmap(mut req: *mut mlo_link_set_active_req) -> bool {
    let mut i: u8 = 0 as u8;
    if (!(!(req).is_null())) {
        return ((0 as i32)) != 0;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
            ((*((((&raw mut ((*(req)).param).disallow_mode_link_bmap)) as *mut ml_link_disallow_mode_bitmap)).wrapping_offset((i) as isize))).ieee_link_id_comb = (4294967295 as u32);
        }
    }
    return ((1 as i32)) != 0;
}

// source line 14575
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_find_current_hw_mode(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut old_hw_index: u32 = 0 as u32;
    let mut new_hw_index: u32 = 0 as u32;
    let mut hw_mode: policy_mgr_hw_mode_params = core::mem::zeroed::<policy_mgr_hw_mode_params>();
    '__lbl_end: {
        old_hw_index = (0 as u32);
        new_hw_index = (0 as u32);
        status = policy_mgr_get_old_and_new_hw_index(psoc, (((&raw mut (old_hw_index))) as *mut u32), (((&raw mut (new_hw_index))) as *mut u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get HW mode index\0".as_ptr()) as *const u8), ((b"policy_mgr_find_current_hw_mode\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        if ((new_hw_index) == ((((65535 as i32)) as u32))) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HW mode is not yet initialized\0".as_ptr()) as *const u8), ((b"policy_mgr_find_current_hw_mode\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        status = policy_mgr_get_hw_mode_from_idx(psoc, new_hw_index, (((&raw mut (hw_mode))) as *mut policy_mgr_hw_mode_params));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get HW mode index\0".as_ptr()) as *const u8), ((b"policy_mgr_find_current_hw_mode\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        __qdf_trace_noop((((79 as i32)) as u32), ((b"Old hw_mode: %d New HW mode: %d\0".as_ptr()) as *const u8), old_hw_index, new_hw_index);
        if ((((new_hw_index) >= ((0 as u32)))) && (((new_hw_index) <= ((((10 as i32)) as u32))))) {
            return new_hw_index;
        }
    } // label: end
    return (((255 as i32)) as u32);
    0 as u32
}

// source line 14609
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_allow_concurrency_sta_csa(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut mode: u32, mut csa_freq: u32, mut new_ch_width: u32) -> bool {
    let mut is_allowed: bool = ((1 as i32)) != 0;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut info: [policy_mgr_conc_connection_info; 4] = { let mut __init: [policy_mgr_conc_connection_info; 4] = core::mem::zeroed();
__init[0].mode = (0 as u32);
__init };
    let mut num_del: u8 = (0 as u8);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_allow_concurrency_sta_csa\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    policy_mgr_store_and_del_conn_info_by_vdev_id(psoc, ((vdev_id) as u32), (((&raw mut (info))) as *mut policy_mgr_conc_connection_info), (((&raw mut (num_del))) as *mut u8));
    is_allowed = policy_mgr_is_concurrency_allowed(psoc, policy_mgr_qdf_opmode_to_pm_con_mode(psoc, mode, vdev_id), csa_freq, policy_mgr_get_bw(new_ch_width), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_pcl_list));
    if ((((num_del) as i32)) > ((0 as i32))) {
        policy_mgr_restore_deleted_conn_info(psoc, (((&raw mut (info))) as *mut policy_mgr_conc_connection_info), num_del);
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return is_allowed;
}

// source line 14659
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_update_flow_pool_map(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev) {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut op_mode: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    if (!(!(vdev).is_null())) {
        return;
    }
    vdev_id = wlan_vdev_get_id(vdev);
    if (((((wlan_vdev_mlme_is_mlo_link_switch_in_progress(vdev)) as i32)) != 0) || ((((policy_mgr_is_set_link_in_progress(wlan_vdev_get_psoc(vdev))) as i32)) != 0)) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev:%d Link switch/set_link is ongoing, don't update flow pool map\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_ctx is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_update_flow_pool_map\0".as_ptr()) as *const u8));
        return;
    }
    op_mode = wlan_vdev_mlme_get_opmode(vdev);
    if ((((op_mode) != ((((16 as i32)) as u32)))) && ((((*(pm_ctx)).dp_cbacks).hdd_v2_flow_pool_map).is_some())) {
        ((((*(pm_ctx)).dp_cbacks).hdd_v2_flow_pool_map).unwrap_unchecked())(((vdev_id) as i32));
    }
}

// source line 14691
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_fetch_scc_vdev_id(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut freq: u32) -> u8 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut conn_index: u32 = 0 as u32;
    let mut scc_vdev_id: u8 = (((255 as i32)) as u8);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_fetch_scc_vdev_id\0".as_ptr()) as *const u8));
        return (((255 as i32)) as u8);
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        conn_index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }; }
            if !(((conn_index) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if (((((((((((((policy_mgr_is_beaconing_mode(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode)) as i32)) != 0) || (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode) == ((((2 as i32)) as u32)))))) || (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode) == ((0 as u32)))))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0))) && (((freq) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).freq))))) && (((((vdev_id) as u32)) != (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).vdev_id)))) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"Found a SCC vdev %d freq %d mode %d\0".as_ptr()) as *const u8), ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).vdev_id, freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode);
                scc_vdev_id = ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).vdev_id) as u8);
                break '__kf_loop_1;
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return scc_vdev_id;
}

// source line 14732
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_conc_sap_ready_for_mcc_to_scc_trans(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut sap_ch_freq: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut vdev_id: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut i: u8 = 0 as u8;
    let mut sap_count: u8 = 0 as u8;
    let mut mcc_to_scc_switch: u8 = (0 as u8);
    sap_count = ((policy_mgr_get_mode_specific_conn_info(psoc, (((&raw mut (sap_ch_freq))) as *mut u32), (((&raw mut (vdev_id))) as *mut u8), (((1 as i32)) as u32))) as u8);
    policy_mgr_get_mcc_scc_switch(psoc, (((&raw mut (mcc_to_scc_switch))) as *mut u8));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((sap_count) as i32)))) { break '__kf_loop_1; }
            if policy_mgr_is_restart_sap_required(psoc, (*((((&raw mut (vdev_id))) as *mut u8)).wrapping_offset((i) as isize)), (*((((&raw mut (sap_ch_freq))) as *mut u32)).wrapping_offset((i) as isize)), ((mcc_to_scc_switch) as u32)) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev %d SAP is in MCC, freq: %d\0".as_ptr()) as *const u8), (((*((((&raw mut (vdev_id))) as *mut u8)).wrapping_offset((i) as isize))) as i32), (*((((&raw mut (sap_ch_freq))) as *mut u32)).wrapping_offset((i) as isize)));
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

