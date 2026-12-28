// ===========================================================================
// LAYER 1: Module Core Logic — wlan_cfg80211_scan
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/scan/src/wlan_cfg80211_scan.c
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
    pub static cfg80211_scan_policy: [nla_policy; 17] = unsafe { { let mut __init: [nla_policy; 17] = core::mem::zeroed();
__init[6].r#type = (((3 as i32)) as u8);
__init[5].r#type = (((6 as i32)) as u8);
__init[7].r#type = (((4 as i32)) as u8);
__init } };
}
pub use __globals::cfg80211_scan_policy;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_abort_scan: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_abort_scan ; .previous");

// source line 73
unsafe extern "C" fn wlan_cfg80211_is_colocated_6ghz_scan_supported(mut scan_flag: u32) -> bool {
    return (!((!((((scan_flag) & ((((16384 as i32)) as u32)))) != 0))));
}

// source line 99
unsafe extern "C" fn wlan_fill_scan_rand_attrs(mut vdev: *mut wlan_objmgr_vdev, mut flags: u32, mut mac_addr: *mut u8, mut mac_addr_mask: *mut u8, mut randomize: *mut bool, mut addr: *mut u8, mut mask: *mut u8) {
    (*(randomize)) = ((0 as i32)) != 0;
    if (!((((flags) & ((((8 as i32)) as u32)))) != 0)) {
        return;
    }
    if ((wlan_vdev_mlme_get_opmode(vdev)) != ((0 as u32))) {
        return;
    }
    if ((wlan_vdev_is_up(vdev)) == ((0 as u32))) {
        return;
    }
    (*(randomize)) = ((1 as i32)) != 0;
    memcpy(((addr) as *mut core::ffi::c_void), ((mac_addr) as *const core::ffi::c_void), (((6 as i32)) as u64));
    memcpy(((mask) as *mut core::ffi::c_void), ((mac_addr_mask) as *const core::ffi::c_void), (((6 as i32)) as u64));
    __qdf_trace_noop((((72 as i32)) as u32), ((b"Random mac addr: %pM and Random mac mask: %pM\0".as_ptr()) as *const u8), addr, mask);
}

// source line 135
unsafe extern "C" fn wlan_scan_rand_attrs(mut vdev: *mut wlan_objmgr_vdev, mut request: *mut cfg80211_scan_request, mut req: *mut scan_start_request) {
    let mut randomize: *mut bool = (((&raw mut (((*(req)).scan_req).scan_random).randomize)) as *mut bool);
    let mut mac_addr: *mut u8 = (((&raw mut (((*(req)).scan_req).scan_random).mac_addr)) as *mut u8);
    let mut mac_mask: *mut u8 = (((&raw mut (((*(req)).scan_req).scan_random).mac_mask)) as *mut u8);
    wlan_fill_scan_rand_attrs(vdev, (*(request)).flags, (((&raw mut (*(request)).mac_addr)) as *mut u8), (((&raw mut (*(request)).mac_addr_mask)) as *mut u8), randomize, mac_addr, mac_mask);
    if (!((*(randomize)))) {
        return;
    }
    scan_req_params::__bf_set_scan_f_add_spoofed_mac_in_probe((((&raw mut (*(req)).scan_req)) as *mut scan_req_params), (((1 as i32)) as u32));
    scan_req_params::__bf_set_scan_f_add_rand_seq_in_probe((((&raw mut (*(req)).scan_req)) as *mut scan_req_params), (((1 as i32)) as u32));
}

// source line 185
unsafe extern "C" fn wlan_config_sched_scan_plan(mut psoc: *mut wlan_objmgr_psoc, mut pno_req: *mut pno_scan_req_params, mut request: *mut cfg80211_sched_scan_request) {
    if (((!(ucfg_scan_get_user_config_sched_scan_plan(psoc)))) || ((((*(request)).n_scan_plans) == ((1 as i32))))) {
        (*(pno_req)).fast_scan_period = ((((((((*((*(request)).scan_plans).wrapping_offset(((0 as i32)) as isize))).interval) as i64)).wrapping_mul((1000 as i64)))) as u32);
        (*(pno_req)).fast_scan_max_cycles = (((1 as i32)) as u32);
        (*(pno_req)).slow_scan_period = ((((((((*((*(request)).scan_plans).wrapping_offset(((0 as i32)) as isize))).interval) as i64)).wrapping_mul((1000 as i64)))) as u32);
    } else {
        if (((*(request)).n_scan_plans) == ((2 as i32))) {
            (*(pno_req)).fast_scan_period = ((((((((*((*(request)).scan_plans).wrapping_offset(((0 as i32)) as isize))).interval) as i64)).wrapping_mul((1000 as i64)))) as u32);
            (*(pno_req)).fast_scan_max_cycles = ((*((*(request)).scan_plans).wrapping_offset(((0 as i32)) as isize))).iterations;
            (*(pno_req)).slow_scan_period = ((((((((*((*(request)).scan_plans).wrapping_offset(((1 as i32)) as isize))).interval) as i64)).wrapping_mul((1000 as i64)))) as u32);
        } else {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid number of scan plans %d !!\0".as_ptr()) as *const u8), ((b"wlan_config_sched_scan_plan\0".as_ptr()) as *const u8), (*(request)).n_scan_plans);
        }
    }
}

// source line 248
#[inline(always)]
unsafe extern "C" fn wlan_cfg80211_sched_scan_results(mut wiphy: *mut wiphy, mut reqid: u64) {
    cfg80211_sched_scan_results(wiphy, reqid);
}

// source line 263
unsafe extern "C" fn wlan_cfg80211_pno_callback(mut vdev: *mut wlan_objmgr_vdev, mut event: *mut scan_event, mut args: *mut core::ffi::c_void) {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut pdev_ospriv: *mut pdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_osif_priv);
    if (((*(event)).r#type) != ((((11 as i32)) as u32))) {
        return;
    }
    __qdf_trace_noop((((72 as i32)) as u32), ((b"vdev id = %d\0".as_ptr()) as *const u8), (*(event)).vdev_id);
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_pno_callback\0".as_ptr()) as *const u8));
        return;
    }
    pdev_ospriv = wlan_pdev_get_ospriv(pdev);
    if (!(!(pdev_ospriv).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev_ospriv is NULL\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_pno_callback\0".as_ptr()) as *const u8));
        return;
    }
    wlan_cfg80211_sched_scan_results((*(pdev_ospriv)).wiphy, (0 as u64));
}

// source line 290
unsafe extern "C" fn wlan_cfg80211_is_ap_go_present(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return (policy_mgr_get_beaconing_mode_count(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) != 0;
}

// source line 295
unsafe extern "C" fn wlan_cfg80211_is_chan_ok_for_dnbs(mut psoc: *mut wlan_objmgr_psoc, mut chan_freq: u16, mut ok: *mut bool) -> u32 {
    let mut status: u32 = policy_mgr_is_chan_ok_for_dnbs(psoc, ((chan_freq) as u32), ok);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DNBS check failed\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_is_chan_ok_for_dnbs\0".as_ptr()) as *const u8));
        return status;
    }
    return (0 as u32);
}

// source line 342
unsafe extern "C" fn wlan_pno_scan_rand_attr(mut vdev: *mut wlan_objmgr_vdev, mut request: *mut cfg80211_sched_scan_request, mut req: *mut pno_scan_req_params) {
    let mut randomize: *mut bool = (((&raw mut ((*(req)).scan_random).randomize)) as *mut bool);
    let mut mac_addr: *mut u8 = (((&raw mut ((*(req)).scan_random).mac_addr)) as *mut u8);
    let mut mac_mask: *mut u8 = (((&raw mut ((*(req)).scan_random).mac_mask)) as *mut u8);
    wlan_fill_scan_rand_attrs(vdev, (*(request)).flags, (((&raw mut (*(request)).mac_addr)) as *mut u8), (((&raw mut (*(request)).mac_addr_mask)) as *mut u8), randomize, mac_addr, mac_mask);
}

// source line 385
#[inline(always)]
unsafe extern "C" fn wlan_hdd_sched_scan_update_relative_rssi(mut pno_request: *mut pno_scan_req_params, mut request: *mut cfg80211_sched_scan_request) {
    (*(pno_request)).relative_rssi_set = (*(request)).relative_rssi_set;
    (*(pno_request)).relative_rssi = (*(request)).relative_rssi;
    if (((0 as u32)) == (((*(request)).rssi_adjust).band)) {
        ((*(pno_request)).band_rssi_pref).band = (((1 as i32)) as i8);
    } else {
        if (((((1 as i32)) as u32)) == (((*(request)).rssi_adjust).band)) {
            ((*(pno_request)).band_rssi_pref).band = (((2 as i32)) as i8);
        }
    }
    ((*(pno_request)).band_rssi_pref).rssi = ((*(request)).rssi_adjust).delta;
}

// source line 407
unsafe extern "C" fn wlan_config_sched_scan_start_delay(mut request: *mut cfg80211_sched_scan_request) -> u32 {
    return (*(request)).delay;
}

// source line 421
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_sched_scan_start(mut vdev: *mut wlan_objmgr_vdev, mut request: *mut cfg80211_sched_scan_request, mut scan_backoff_multiplier: u8) -> i32 {
    let mut req: *mut pno_scan_req_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pno_scan_req_params);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    let mut num_chan: u8 = 0 as u8;
    let mut updated_num_chan: u8 = 0 as u8;
    let mut chan_freq: u16 = 0 as u16;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut valid_ch: [u32; 102] = core::mem::zeroed::<[u32; 102]>();
    let mut enable_dfs_pno_chnl_scan: bool = false;
    let mut buff_len: u32 = 0 as u32;
    let mut chl: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: i32 = 0 as i32;
    let mut ap_or_go_present: bool = false;
    let mut ok: bool = false;
    let mut user_req: *mut cfg80211_match_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cfg80211_match_set);
    let mut tgt_req: *mut pno_nw_type = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pno_nw_type);
    let mut short_ssid: u32 = 0 as u32;
    '__lbl_error: {
        ret = (0 as i32);
        num_chan = (0 as u8);
        updated_num_chan = (0 as u8);
        pdev = wlan_vdev_get_pdev(vdev);
        valid_ch = { let mut __init: [u32; 102] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
        if ucfg_scan_get_pno_in_progress(vdev) {
            __qdf_trace_noop((((72 as i32)) as u32), ((b"pno is already in progress\0".as_ptr()) as *const u8));
            return ((16 as i32)).wrapping_neg();
        }
        if ((ucfg_scan_get_pdev_status(pdev)) != ((0 as u32))) {
            status = wlan_abort_scan(pdev, ((wlan_objmgr_pdev_get_pdev_id(pdev)) as u32), (4294967295 as u32), (4294967294 as u32), ((1 as i32)) != 0);
            if (((0 as u32)) != (status)) {
                return ((16 as i32)).wrapping_neg();
            }
        }
        req = ((__qdf_mem_malloc((20696u64), ((b"wlan_cfg80211_sched_scan_start\0".as_ptr()) as *const u8), (((450 as i32)) as u32))) as *mut pno_scan_req_params);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        wlan_pdev_obj_lock(pdev);
        psoc = wlan_pdev_get_psoc(pdev);
        wlan_pdev_obj_unlock(pdev);
        (*(req)).networks_cnt = (((*(request)).n_match_sets) as u32);
        (*(req)).vdev_id = ((wlan_vdev_get_id(vdev)) as u32);
        (*(req)).vdev = vdev;
        (*(req)).scan_policy_colocated_6ghz = wlan_cfg80211_is_colocated_6ghz_scan_supported((*(request)).flags);
        if (((!(((*(req)).networks_cnt) != 0))) || ((((*(req)).networks_cnt) > ((((16 as i32)) as u32))))) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Network input is not correct %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_sched_scan_start\0".as_ptr()) as *const u8), (*(req)).networks_cnt);
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if (((*(request)).n_channels) > ((((102 as i32)) as u32))) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Incorrect number of channels %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_sched_scan_start\0".as_ptr()) as *const u8), (*(request)).n_channels);
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        enable_dfs_pno_chnl_scan = ucfg_scan_is_dfs_chnl_scan_enabled(psoc);
        if ((*(request)).n_channels) != 0 {
            len = (0 as i32);
            ap_or_go_present = wlan_cfg80211_is_ap_go_present(psoc);
            buff_len = (((((*(request)).n_channels).wrapping_mul((((5 as i32)) as u32)))).wrapping_add((((1 as i32)) as u32)));
            chl = ((__qdf_mem_malloc(((buff_len) as u64), ((b"wlan_cfg80211_sched_scan_start\0".as_ptr()) as *const u8), (((487 as i32)) as u32))) as *mut u8);
            if (!(!(chl).is_null())) {
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(request)).n_channels))) { break '__kf_loop_1; }
                    chan_freq = (((*((*((((&raw mut (*(request)).channels)) as *mut *mut ieee80211_channel)).wrapping_offset((i) as isize)))).center_freq) as u16);
                    if (((!(enable_dfs_pno_chnl_scan))) && ((((wlan_reg_is_dfs_for_freq(pdev, ((chan_freq) as u32))) as i32)) != 0)) {
                        __qdf_trace_noop((((72 as i32)) as u32), ((b"Dropping DFS channel freq :%d\0".as_ptr()) as *const u8), ((chan_freq) as i32));
                        continue '__kf_loop_1;
                    }
                    if wlan_reg_is_dsrc_freq(((chan_freq) as u32)) {
                        continue '__kf_loop_1;
                    }
                    if ap_or_go_present {
                        status = wlan_cfg80211_is_chan_ok_for_dnbs(psoc, chan_freq, (((&raw mut (ok))) as *mut bool));
                        if (((0 as u32)) != (status)) {
                            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DNBS check failed\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_sched_scan_start\0".as_ptr()) as *const u8));
                            __qdf_mem_free(((chl) as *mut core::ffi::c_void));
                            chl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                            ret = ((22 as i32)).wrapping_neg();
                            break '__lbl_error;
                        }
                        if (!(ok)) {
                            continue '__kf_loop_1;
                        }
                    }
                    { let __old = len; let __nv = __old.wrapping_add(scnprintf((chl).wrapping_offset((len) as isize), ((((buff_len).wrapping_sub(((len) as u32)))) as u64), ((b" %d\0".as_ptr()) as *const u8), ((chan_freq) as i32))); len = __nv; __nv };
                    (*((((&raw mut (valid_ch))) as *mut u32)).wrapping_offset(({ let __old = num_chan; let __nv = (__old).wrapping_add(1); num_chan = __nv; __old }) as isize)) = ((chan_freq) as u32);
                }
            }
            __qdf_trace_noop((((72 as i32)) as u32), ((b"Channel-List[%d]:%s\0".as_ptr()) as *const u8), ((num_chan) as i32), chl);
            __qdf_mem_free(((chl) as *mut core::ffi::c_void));
            chl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            if (!((num_chan) != 0)) {
                qdf_trace_msg((((72 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Channel list empty due to filtering of DSRC\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_sched_scan_start\0".as_ptr()) as *const u8));
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_error;
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(req)).networks_cnt))) { break '__kf_loop_2; }
                user_req = (((((*(request)).match_sets).wrapping_offset((i) as isize))) as *mut cfg80211_match_set);
                tgt_req = (((((((&raw mut (*(req)).networks_list)) as *mut pno_nw_type)).wrapping_offset((i) as isize))) as *mut pno_nw_type);
                ((*(tgt_req)).ssid).length = ((*(user_req)).ssid).ssid_len;
                if (((!((((*(tgt_req)).ssid).length) != 0))) || (((((((*(tgt_req)).ssid).length) as i32)) > ((32 as i32))))) {
                    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  SSID Len %d is not correct for network %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_sched_scan_start\0".as_ptr()) as *const u8), ((((*(tgt_req)).ssid).length) as i32), i);
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_error;
                }
                qdf_mem_copy((((((&raw mut ((*(tgt_req)).ssid).ssid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(user_req)).ssid).ssid)) as *mut u8)) as *const core::ffi::c_void), ((((*(tgt_req)).ssid).length) as u32));
                (*(tgt_req)).authentication = (0 as u32);
                (*(tgt_req)).encryption = (0 as u32);
                (*(tgt_req)).bc_new_type = (0 as u32);
                {
                    j = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < (((num_chan) as i32)))) { break '__kf_loop_3; }
                        ((*((((&raw mut ((*(tgt_req)).pno_chan_list).chan)) as *mut chan_info)).wrapping_offset((j) as isize))).freq = (*((((&raw mut (valid_ch))) as *mut u32)).wrapping_offset((j) as isize));
                    }
                }
                ((*(tgt_req)).pno_chan_list).num_chan = num_chan;
                if ucfg_is_6ghz_pno_scan_optimization_supported(psoc) {
                    short_ssid = wlan_construct_shortssid((((&raw mut ((*(tgt_req)).ssid).ssid)) as *mut u8), ((*(tgt_req)).ssid).length);
                    updated_num_chan = num_chan;
                    ucfg_scan_add_flags_to_pno_chan_list(vdev, req, (((&raw mut (updated_num_chan))) as *mut u8), short_ssid, i);
                }
                (*(tgt_req)).rssi_thresh = (*(user_req)).rssi_thold;
            }
        }
        if (((0 as i32)) == ((*(request)).n_ssids)) {
            (*(req)).do_passive_scan = ((1 as i32)) != 0;
        } else {
            (*(req)).do_passive_scan = ((0 as i32)) != 0;
        }
        {
            i = (0 as i32);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(request)).n_ssids))) { break '__kf_loop_4; }
                j = (0 as i32);
                '__kf_loop_5: while ((((j) as u32)) < ((*(req)).networks_cnt)) {
                    if (((((((((*((((&raw mut (*(req)).networks_list)) as *mut pno_nw_type)).wrapping_offset((j) as isize))).ssid).length) as i32)) == (((((*((*(request)).ssids).wrapping_offset((i) as isize))).ssid_len) as i32)))) && ((!((qdf_mem_cmp((((((&raw mut (((*((((&raw mut (*(req)).networks_list)) as *mut pno_nw_type)).wrapping_offset((j) as isize))).ssid).ssid)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut ((*((*(request)).ssids).wrapping_offset((i) as isize))).ssid)) as *mut u8)) as *const core::ffi::c_void), (((((*((((&raw mut (*(req)).networks_list)) as *mut pno_nw_type)).wrapping_offset((j) as isize))).ssid).length) as u64))) != 0)))) {
                        ((*((((&raw mut (*(req)).networks_list)) as *mut pno_nw_type)).wrapping_offset((j) as isize))).bc_new_type = (((2 as i32)) as u32);
                        break '__kf_loop_5;
                    }
                    { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
                }
            }
        }
        wlan_config_sched_scan_plan(psoc, req, request);
        (*(req)).delay_start_time = wlan_config_sched_scan_start_delay(request);
        (*(req)).scan_backoff_multiplier = scan_backoff_multiplier;
        wlan_hdd_sched_scan_update_relative_rssi(req, request);
        psoc = wlan_pdev_get_psoc(pdev);
        ucfg_scan_register_pno_cb(psoc, Some(wlan_cfg80211_pno_callback), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        ucfg_scan_get_pno_def_params(vdev, req);
        if ((*(req)).scan_random).randomize {
            wlan_pno_scan_rand_attr(vdev, request, req);
        }
        if ucfg_ie_allowlist_enabled(psoc, vdev) {
            ucfg_copy_ie_allowlist_attrs(psoc, (((&raw mut (*(req)).ie_allowlist)) as *mut probe_req_allowlist_attr));
        }
        __qdf_trace_noop((((72 as i32)) as u32), ((b"Network count %d n_ssids %d fast_scan_period: %d msec slow_scan_period: %d msec, fast_scan_max_cycles: %d, relative_rssi %d band_pref %d, rssi_pref %d\0".as_ptr()) as *const u8), (*(req)).networks_cnt, (*(request)).n_ssids, (*(req)).fast_scan_period, (*(req)).slow_scan_period, (*(req)).fast_scan_max_cycles, (((*(req)).relative_rssi) as i32), ((((*(req)).band_rssi_pref).band) as i32), ((((*(req)).band_rssi_pref).rssi) as i32));
        {
            i = (0 as i32);
            let mut __kf_first_6: bool = true;
            '__kf_loop_6: loop {
                if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(req)).networks_cnt))) { break '__kf_loop_6; }
                __qdf_trace_noop((((72 as i32)) as u32), ((b"[%d] ssid: %.*s, RSSI th %d bc NW type %u\0".as_ptr()) as *const u8), i, (((((*((((&raw mut (*(req)).networks_list)) as *mut pno_nw_type)).wrapping_offset((i) as isize))).ssid).length) as i32), (((&raw mut (((*((((&raw mut (*(req)).networks_list)) as *mut pno_nw_type)).wrapping_offset((i) as isize))).ssid).ssid)) as *mut u8), ((*((((&raw mut (*(req)).networks_list)) as *mut pno_nw_type)).wrapping_offset((i) as isize))).rssi_thresh, ((*((((&raw mut (*(req)).networks_list)) as *mut pno_nw_type)).wrapping_offset((i) as isize))).bc_new_type);
            }
        }
        status = ucfg_scan_pno_start(vdev, req);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to enable PNO\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_sched_scan_start\0".as_ptr()) as *const u8));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
    } // label: error
    __qdf_mem_free(((req) as *mut core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 658
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_sched_scan_stop(mut vdev: *mut wlan_objmgr_vdev) -> i32 {
    let mut status: u32 = ucfg_scan_pno_stop(vdev);
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"Failed to disable PNO\0".as_ptr()) as *const u8));
    }
    return (0 as i32);
}

// source line 683
#[inline(always)]
unsafe extern "C" fn wlan_copy_bssid_scan_request(mut scan_req: *mut scan_start_request, mut request: *mut cfg80211_scan_request) {
    qdf_mem_copy((((((&raw mut ((*((((&raw mut ((*(scan_req)).scan_req).bssid_list)) as *mut qdf_mac_addr)).wrapping_offset(((0 as i32)) as isize))).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(request)).bssid)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
}

// source line 711
unsafe extern "C" fn wlan_schedule_scan_start_request(mut pdev: *mut wlan_objmgr_pdev, mut req: *mut cfg80211_scan_request, mut source: u8, mut scan_start_req: *mut scan_start_request) -> u32 {
    let mut scan_req: *mut scan_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_req);
    let mut status: u32 = 0 as u32;
    let mut osif_ctx: *mut pdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_osif_priv);
    let mut osif_scan: *mut osif_scan_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_scan_pdev);
    scan_req = ((__qdf_mem_malloc((48u64), ((b"wlan_schedule_scan_start_request\0".as_ptr()) as *const u8), (((721 as i32)) as u32))) as *mut scan_req);
    if (!(!(scan_req).is_null())) {
        ucfg_scm_scan_free_scan_request_mem(scan_start_req);
        return (((2 as i32)) as u32);
    }
    osif_ctx = wlan_pdev_get_ospriv(pdev);
    osif_scan = (*(osif_ctx)).osif_scan;
    (*(scan_req)).scan_request = req;
    (*(scan_req)).source = source;
    (*(scan_req)).scan_id = ((*(scan_start_req)).scan_req).scan_id;
    (*(scan_req)).dev = (*((*(req)).wdev)).netdev;
    (*(scan_req)).scan_start_timestamp = qdf_get_time_of_the_day_ms();
    qdf_mutex_acquire((((&raw mut (*(osif_scan)).scan_req_q_lock)) as *mut qdf_lock_s));
    if ((qdf_list_size((((&raw mut (*(osif_scan)).scan_req_q)) as *mut qdf_list_s))) < ((((8 as i32)) as u32))) {
        status = ucfg_scan_start(scan_start_req);
        if (((0 as u32)) == (status)) {
            qdf_list_insert_back((((&raw mut (*(osif_scan)).scan_req_q)) as *mut qdf_list_s), (((&raw mut (*(scan_req)).node)) as *mut list_head));
        } else {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan req failed with error %d\0".as_ptr()) as *const u8), ((b"wlan_schedule_scan_start_request\0".as_ptr()) as *const u8), status);
            if ((status) == ((((1 as i32)) as u32))) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HO is in progress.So defer the scan by informing busy\0".as_ptr()) as *const u8), ((b"wlan_schedule_scan_start_request\0".as_ptr()) as *const u8));
            }
        }
    } else {
        ucfg_scm_scan_free_scan_request_mem(scan_start_req);
        status = (((1 as i32)) as u32);
    }
    qdf_mutex_release((((&raw mut (*(osif_scan)).scan_req_q_lock)) as *mut qdf_lock_s));
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop_ret((((72 as i32)) as u32), ((b"Failed to enqueue Scan Req as max scan %d already queued\0".as_ptr()) as *const u8), qdf_list_size((((&raw mut (*(osif_scan)).scan_req_q)) as *mut qdf_list_s)));
        __qdf_mem_free(((scan_req) as *mut core::ffi::c_void));
    }
    return status;
}

// source line 773
unsafe extern "C" fn wlan_scan_request_dequeue(mut pdev: *mut wlan_objmgr_pdev, mut scan_id: u32, mut req: *mut *mut cfg80211_scan_request, mut source: *mut u8, mut dev: *mut *mut net_device, mut scan_start_timestamp: *mut u64) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    let mut scan_req: *mut scan_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_req);
    let mut node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut osif_ctx: *mut pdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_osif_priv);
    let mut scan_priv: *mut osif_scan_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_scan_pdev);
    if (((!(!(source).is_null()))) || ((!(!(req).is_null())))) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: source or request is NULL\0".as_ptr()) as *const u8), ((b"wlan_scan_request_dequeue\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    osif_ctx = wlan_pdev_get_ospriv(pdev);
    if (!(!(osif_ctx).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to retrieve osif context\0".as_ptr()) as *const u8), ((b"wlan_scan_request_dequeue\0".as_ptr()) as *const u8));
        return status;
    }
    scan_priv = (*(osif_ctx)).osif_scan;
    qdf_mutex_acquire((((&raw mut (*(scan_priv)).scan_req_q_lock)) as *mut qdf_lock_s));
    if qdf_list_empty((((&raw mut (*(scan_priv)).scan_req_q)) as *mut qdf_list_s)) {
        qdf_trace_msg((((72 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Scan List is empty\0".as_ptr()) as *const u8), ((b"wlan_scan_request_dequeue\0".as_ptr()) as *const u8));
        qdf_mutex_release((((&raw mut (*(scan_priv)).scan_req_q_lock)) as *mut qdf_lock_s));
        return (((16 as i32)) as u32);
    }
    if (((0 as u32)) != (qdf_list_peek_front((((&raw mut (*(scan_priv)).scan_req_q)) as *mut qdf_list_s), (((&raw mut (next_node))) as *mut *mut list_head)))) {
        qdf_mutex_release((((&raw mut (*(scan_priv)).scan_req_q_lock)) as *mut qdf_lock_s));
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to remove Scan Req from queue\0".as_ptr()) as *const u8), ((b"wlan_scan_request_dequeue\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            node = next_node;
            scan_req = { {
}
(((((((node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut scan_req) };
            if (((*(scan_req)).scan_id) == (scan_id)) {
                status = qdf_list_remove_node((((&raw mut (*(scan_priv)).scan_req_q)) as *mut qdf_list_s), node);
                if ((status) == ((0 as u32))) {
                    (*(req)) = (*(scan_req)).scan_request;
                    (*(source)) = (*(scan_req)).source;
                    (*(dev)) = (*(scan_req)).dev;
                    (*(scan_start_timestamp)) = (*(scan_req)).scan_start_timestamp;
                    __qdf_mem_free(((scan_req) as *mut core::ffi::c_void));
                    qdf_mutex_release((((&raw mut (*(scan_priv)).scan_req_q_lock)) as *mut qdf_lock_s));
                    __qdf_trace_noop((((72 as i32)) as u32), ((b"removed Scan id: %d, req = %pK, pending scans %d\0".as_ptr()) as *const u8), scan_id, req, qdf_list_size((((&raw mut (*(scan_priv)).scan_req_q)) as *mut qdf_list_s)));
                    return (0 as u32);
                } else {
                    qdf_mutex_release((((&raw mut (*(scan_priv)).scan_req_q_lock)) as *mut qdf_lock_s));
                    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to remove scan id %d, pending scans %d\0".as_ptr()) as *const u8), ((b"wlan_scan_request_dequeue\0".as_ptr()) as *const u8), scan_id, qdf_list_size((((&raw mut (*(scan_priv)).scan_req_q)) as *mut qdf_list_s)));
                    return status;
                }
            }
        }
        if !((((0 as u32)) == (qdf_list_peek_next((((&raw mut (*(scan_priv)).scan_req_q)) as *mut qdf_list_s), node, (((&raw mut (next_node))) as *mut *mut list_head))))) { break '__kf_loop_1; }
    }
    qdf_mutex_release((((&raw mut (*(scan_priv)).scan_req_q_lock)) as *mut qdf_lock_s));
    __qdf_trace_noop((((72 as i32)) as u32), ((b"Failed to find scan id %d\0".as_ptr()) as *const u8), scan_id);
    return status;
}

// source line 880
unsafe extern "C" fn wlan_cfg80211_scan_get_status(mut netdev: *mut net_device, mut req: *mut *mut cfg80211_scan_request, mut osif_priv: *mut pdev_osif_priv) -> u32 {
    return (0 as u32);
}

// source line 887
unsafe extern "C" fn wlan_cfg80211_update_scan_status(mut netdev: *mut net_device, mut req: *mut *mut cfg80211_scan_request, mut osif_priv: *mut pdev_osif_priv, mut suspend: bool) {
}

// source line 906
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_scan_done(mut netdev: *mut net_device, mut req: *mut cfg80211_scan_request, mut aborted: bool, mut osif_priv: *mut pdev_osif_priv) {
    let mut info: cfg80211_scan_info = { let mut __init: cfg80211_scan_info = core::mem::zeroed();
__init.aborted = aborted;
__init };
    let mut driver_internal_netdev_state: bool = false;
    let mut status: u32 = (0 as u32);
    driver_internal_netdev_state = ((((*(netdev)).flags) & ((((1 as i32)) as u32)))) != 0;
    if ((*(osif_priv)).osif_check_netdev_state).is_some() {
        driver_internal_netdev_state = ((((*(osif_priv)).osif_check_netdev_state).unwrap_unchecked())(netdev)) != 0;
    }
    wlan_cfg80211_update_scan_status(netdev, (((&raw mut (req))) as *mut *mut cfg80211_scan_request), osif_priv, ((0 as i32)) != 0);
    status = wlan_cfg80211_scan_get_status(netdev, (((&raw mut (req))) as *mut *mut cfg80211_scan_request), osif_priv);
    if (((((driver_internal_netdev_state) as i32)) != 0) && ((((0 as u32)) == (status)))) {
        cfg80211_scan_done(req, (((&raw mut (info))) as *mut cfg80211_scan_info));
    } else {
        if (((0 as u32)) == (status)) {
            __qdf_trace_noop((((72 as i32)) as u32), ((b"scan done callback has been dropped :%s\0".as_ptr()) as *const u8), (((&raw mut (*(netdev)).name)) as *mut u8));
        } else {
            __qdf_trace_noop((((72 as i32)) as u32), ((b"hold scan done event for completion\0".as_ptr()) as *const u8));
        }
    }
}

// source line 979
unsafe extern "C" fn wlan_vendor_scan_callback(mut req: *mut cfg80211_scan_request, mut aborted: bool, mut link_id: i32) {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut i: i32 = 0 as i32;
    let mut scan_status: u8 = 0 as u8;
    let mut cookie: u64 = 0 as u64;
    let mut index: i32 = 0 as i32;
    '__lbl_nla_put_failure: {
        index = (22 as i32);
        skb = cfg80211_vendor_event_alloc((*((*(req)).wdev)).wiphy, (*(req)).wdev, (4116 as i32), index, (2080 as u32));
        if (!(!(skb).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: skb alloc failed\0".as_ptr()) as *const u8), ((b"wlan_vendor_scan_callback\0".as_ptr()) as *const u8));
            __qdf_mem_free(((req) as *mut core::ffi::c_void));
            return;
        }
        cookie = ((req) as u64);
        attr = nla_nest_start(skb, (3 as i32));
        if (!(!(attr).is_null())) {
            break '__lbl_nla_put_failure;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(req)).n_ssids))) { break '__kf_loop_1; }
                if (nla_put(skb, i, ((((*((*(req)).ssids).wrapping_offset((i) as isize))).ssid_len) as i32), (((((&raw mut ((*((*(req)).ssids).wrapping_offset((i) as isize))).ssid)) as *mut u8)) as *const core::ffi::c_void))) != 0 {
                    break '__lbl_nla_put_failure;
                }
            }
        }
        nla_nest_end(skb, attr);
        attr = nla_nest_start(skb, (2 as i32));
        if (!(!(attr).is_null())) {
            break '__lbl_nla_put_failure;
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(req)).n_channels))) { break '__kf_loop_2; }
                if (nla_put_u32(skb, i, (*((*((((&raw mut (*(req)).channels)) as *mut *mut ieee80211_channel)).wrapping_offset((i) as isize)))).center_freq)) != 0 {
                    break '__lbl_nla_put_failure;
                }
            }
        }
        nla_nest_end(skb, attr);
        if ((!((*(req)).ie).is_null()) && ((nla_put(skb, (1 as i32), (((*(req)).ie_len) as i32), (((*(req)).ie) as *const core::ffi::c_void))) != 0)) {
            break '__lbl_nla_put_failure;
        }
        if ((((*(req)).flags) != 0) && ((nla_put_u32(skb, (6 as i32), (*(req)).flags)) != 0)) {
            break '__lbl_nla_put_failure;
        }
        if (wlan_cfg80211_nla_put_u64(skb, (7 as i32), cookie)) != 0 {
            break '__lbl_nla_put_failure;
        }
        scan_status = (((if ((((aborted) as i32)) == ((1 as i32))) { (1 as i32) } else { (0 as i32) })) as u8);
        if (nla_put_u8(skb, (8 as i32), scan_status)) != 0 {
            break '__lbl_nla_put_failure;
        }
        if (nla_put_u8(skb, (15 as i32), ((link_id) as u8))) != 0 {
            break '__lbl_nla_put_failure;
        }
        cfg80211_vendor_event(skb, (2080 as u32));
        __qdf_mem_free(((req) as *mut core::ffi::c_void));
        return;
    } // label: nla_put_failure
    kfree_skb(skb);
    __qdf_mem_free(((req) as *mut core::ffi::c_void));
}

// source line 1061
#[inline(always)]
unsafe extern "C" fn wlan_scan_acquire_wake_lock_timeout(mut psoc: *mut wlan_objmgr_psoc, mut scan_wake_lock: *mut qdf_wake_lock, mut timeout: u32) {
    if (((!(!(psoc).is_null()))) || ((!(!(scan_wake_lock).is_null())))) {
        return;
    }
    if ucfg_scan_wake_lock_in_user_scan(psoc) {
        qdf_wake_lock_timeout_acquire(scan_wake_lock, timeout);
    }
}

// source line 1082
#[inline(always)]
unsafe extern "C" fn wlan_scan_release_wake_lock(mut psoc: *mut wlan_objmgr_psoc, mut scan_wake_lock: *mut qdf_wake_lock) {
    if (((!(!(psoc).is_null()))) || ((!(!(scan_wake_lock).is_null())))) {
        return;
    }
    if ucfg_scan_wake_lock_in_user_scan(psoc) {
        qdf_wake_lock_release(scan_wake_lock, (((3 as i32)) as u32));
    }
}

// source line 1106
unsafe extern "C" fn wlan_scan_get_bss_count_for_scan(mut pdev: *mut wlan_objmgr_pdev, mut scan_start_ts: u64) -> u32 {
    let mut filter: *mut scan_filter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_filter);
    let mut list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut count: u32 = (0 as u32);
    if (!((scan_start_ts) != 0)) {
        return count;
    }
    filter = ((__qdf_mem_malloc((728u64), ((b"wlan_scan_get_bss_count_for_scan\0".as_ptr()) as *const u8), (((1116 as i32)) as u32))) as *mut scan_filter);
    if (!(!(filter).is_null())) {
        return count;
    }
    scan_filter::__bf_set_ignore_auth_enc_type(((filter) as *mut scan_filter), (((1 as i32)) as u16));
    (*(filter)).age_threshold = ((qdf_get_time_of_the_day_ms()).wrapping_sub(scan_start_ts));
    list = ucfg_scan_get_result(pdev, filter);
    __qdf_mem_free(((filter) as *mut core::ffi::c_void));
    if !(list).is_null() {
        count = qdf_list_size(list);
        ucfg_scan_purge_results(list);
    }
    return count;
}

// source line 1144
unsafe extern "C" fn wlan_cfg80211_scan_done_callback(mut vdev: *mut wlan_objmgr_vdev, mut event: *mut scan_event, mut args: *mut core::ffi::c_void) {
    let mut req: *mut cfg80211_scan_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cfg80211_scan_request);
    let mut success: bool = false;
    let mut scan_id: u32 = 0 as u32;
    let mut source: u8 = 0 as u8;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut osif_priv: *mut pdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_osif_priv);
    let mut netdev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut status: u32 = 0 as u32;
    let mut scan_start_timestamp: u64 = 0 as u64;
    let mut unique_bss_count: u32 = 0 as u32;
    let mut link_id: u8 = 0 as u8;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    '__lbl_allow_suspend: {
        req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cfg80211_scan_request);
        success = ((0 as i32)) != 0;
        source = (0 as u8);
        netdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
        scan_start_timestamp = (0 as u64);
        unique_bss_count = (0 as u32);
        link_id = (((255 as i32)) as u8);
        if (!(!(event).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"Invalid scan event received\0".as_ptr()) as *const u8));
            return;
        }
        scan_id = (*(event)).scan_id;
        qdf_mtrace((((21 as i32)) as u32), (((72 as i32)) as u32), (((*(event)).r#type) as u16), (((*(event)).vdev_id) as u8), scan_id);
        if (((*(event)).r#type) == ((0 as u32))) {
            qdf_trace_msg((((72 as i32)) as u32), (((4 as i32)) as u32), ((b"scan start scan id %d\0".as_ptr()) as *const u8), scan_id);
        }
        if (!(util_is_scan_completed(event, (((&raw mut (success))) as *mut bool)))) {
            return;
        }
        pdev = wlan_vdev_get_pdev(vdev);
        osif_priv = wlan_pdev_get_ospriv(pdev);
        status = wlan_scan_request_dequeue(pdev, scan_id, (((&raw mut (req))) as *mut *mut cfg80211_scan_request), (((&raw mut (source))) as *mut u8), (((&raw mut (netdev))) as *mut *mut net_device), (((&raw mut (scan_start_timestamp))) as *mut u64));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Dequeue of scan request failed ID: %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_scan_done_callback\0".as_ptr()) as *const u8), scan_id);
            break '__lbl_allow_suspend;
        }
        if (!(!(netdev).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: net dev is NULL,Drop scan event Id: %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_scan_done_callback\0".as_ptr()) as *const u8), scan_id);
            if ((((source) as i32)) == ((1 as i32))) {
                __qdf_mem_free(((req) as *mut core::ffi::c_void));
            } else {
                wlan_cfg80211_update_scan_status(netdev, (((&raw mut (req))) as *mut *mut cfg80211_scan_request), osif_priv, ((1 as i32)) != 0);
            }
            break '__lbl_allow_suspend;
        }
        status = wlan_objmgr_vdev_try_get_ref(vdev, (((6 as i32)) as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get vdev reference: scan Id: %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_scan_done_callback\0".as_ptr()) as *const u8), scan_id);
            if ((((source) as i32)) == ((1 as i32))) {
                __qdf_mem_free(((req) as *mut core::ffi::c_void));
            } else {
                wlan_cfg80211_update_scan_status(netdev, (((&raw mut (req))) as *mut *mut cfg80211_scan_request), osif_priv, ((1 as i32)) != 0);
            }
            break '__lbl_allow_suspend;
        }
        link_id = wlan_vdev_get_link_id(vdev);
        if (((0 as i32)) == (((source) as i32))) {
            wlan_cfg80211_scan_done(netdev, req, (!(success)), osif_priv);
        } else {
            wlan_vendor_scan_callback(req, (!(success)), ((link_id) as i32));
        }
        wlan_objmgr_vdev_release_ref(vdev, (((6 as i32)) as u32));
        unique_bss_count = wlan_scan_get_bss_count_for_scan(pdev, scan_start_timestamp);
        qdf_trace_msg((((72 as i32)) as u32), (((4 as i32)) as u32), ((b"vdev %d, scan id %d type %s(%d) reason %s(%d) scan found %d bss\0".as_ptr()) as *const u8), (*(event)).vdev_id, scan_id, util_scan_get_ev_type_name((*(event)).r#type), (*(event)).r#type, util_scan_get_ev_reason_name((*(event)).reason), (*(event)).reason, unique_bss_count);
    } // label: allow_suspend
    qdf_mutex_acquire((((&raw mut (*((*(osif_priv)).osif_scan)).scan_req_q_lock)) as *mut qdf_lock_s));
    if qdf_list_empty((((&raw mut (*((*(osif_priv)).osif_scan)).scan_req_q)) as *mut qdf_list_s)) {
        qdf_mutex_release((((&raw mut (*((*(osif_priv)).osif_scan)).scan_req_q_lock)) as *mut qdf_lock_s));
        qdf_runtime_pm_allow_suspend((((&raw mut (*((*(osif_priv)).osif_scan)).runtime_pm_lock)) as *mut qdf_runtime_lock));
        psoc = wlan_pdev_get_psoc(pdev);
        wlan_scan_release_wake_lock(psoc, (((&raw mut (*((*(osif_priv)).osif_scan)).scan_wake_lock)) as *mut qdf_wake_lock));
        wlan_scan_acquire_wake_lock_timeout(psoc, (((&raw mut (*((*(osif_priv)).osif_scan)).scan_wake_lock)) as *mut qdf_wake_lock), (((1000 as i32)) as u32));
    } else {
        qdf_mutex_release((((&raw mut (*((*(osif_priv)).osif_scan)).scan_req_q_lock)) as *mut qdf_lock_s));
    }
}

// source line 1279
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_runtime_pm_init(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut osif_priv: *mut pdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_osif_priv);
    let mut scan_priv: *mut osif_scan_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_scan_pdev);
    wlan_pdev_obj_lock(pdev);
    osif_priv = wlan_pdev_get_ospriv(pdev);
    wlan_pdev_obj_unlock(pdev);
    scan_priv = (*(osif_priv)).osif_scan;
    return __qdf_runtime_lock_init((((&raw mut (*(scan_priv)).runtime_pm_lock)) as *mut qdf_runtime_lock), ((b"&scan_priv->runtime_pm_lock\0".as_ptr()) as *const u8));
}

// source line 1293
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_runtime_pm_deinit(mut pdev: *mut wlan_objmgr_pdev) {
    let mut osif_priv: *mut pdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_osif_priv);
    let mut scan_priv: *mut osif_scan_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_scan_pdev);
    wlan_pdev_obj_lock(pdev);
    osif_priv = wlan_pdev_get_ospriv(pdev);
    wlan_pdev_obj_unlock(pdev);
    scan_priv = (*(osif_priv)).osif_scan;
    qdf_runtime_lock_deinit((((&raw mut (*(scan_priv)).runtime_pm_lock)) as *mut qdf_runtime_lock));
}

// source line 1308
#[inline(always)]
unsafe extern "C" fn wlan_cfg80211_scan_deinit_cache_scan(mut scan_priv: *mut osif_scan_pdev) {
    if !((*(scan_priv)).cache_scan_report).is_null() {
        __qdf_mem_free((((*((*(scan_priv)).cache_scan_report)).freq_list) as *mut core::ffi::c_void));
        __qdf_mem_free((((*((*(scan_priv)).cache_scan_report)).bss_list) as *mut core::ffi::c_void));
        __qdf_mem_free((((*(scan_priv)).cache_scan_report) as *mut core::ffi::c_void));
        (*(scan_priv)).cache_scan_report = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_cache_scan_report);
    }
    qdf_event_destroy((((&raw mut (*(scan_priv)).cache_scan_report_event)) as *mut qdf_evt));
    qdf_atomic_init((((&raw mut (*(scan_priv)).cache_scan_report_req_cnt)) as *mut atomic_t));
}

// source line 1321
#[inline(always)]
unsafe extern "C" fn wlan_cfg80211_scan_init_cache_scan(mut scan_priv: *mut osif_scan_pdev) {
    qdf_atomic_init((((&raw mut (*(scan_priv)).cache_scan_report_req_cnt)) as *mut atomic_t));
    qdf_event_create((((&raw mut (*(scan_priv)).cache_scan_report_event)) as *mut qdf_evt));
}

// source line 1338
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_scan_priv_init(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut osif_priv: *mut pdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_osif_priv);
    let mut scan_priv: *mut osif_scan_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_scan_pdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut req_id: u16 = 0 as u16;
    psoc = wlan_pdev_get_psoc(pdev);
    req_id = ucfg_scan_register_requester(psoc, ((b"CFG\0".as_ptr()) as *mut u8), Some(wlan_cfg80211_scan_done_callback), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    osif_priv = wlan_pdev_get_ospriv(pdev);
    scan_priv = ((__qdf_mem_malloc((336u64), ((b"wlan_cfg80211_scan_priv_init\0".as_ptr()) as *const u8), (((1351 as i32)) as u32))) as *mut osif_scan_pdev);
    if (!(!(scan_priv).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(osif_priv)).osif_scan = scan_priv;
    (*(scan_priv)).req_id = req_id;
    qdf_list_create((((&raw mut (*(scan_priv)).scan_req_q)) as *mut qdf_list_s), (((8 as i32)) as u32));
    qdf_mutex_create((((&raw mut (*(scan_priv)).scan_req_q_lock)) as *mut qdf_lock_s), ((b"wlan_cfg80211_scan_priv_init\0".as_ptr()) as *const u8), (1359 as i32));
    __qdf_wake_lock_create((((&raw mut (*(scan_priv)).scan_wake_lock)) as *mut qdf_wake_lock), ((b"scan_wake_lock\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_scan_priv_init\0".as_ptr()) as *const u8), (((1360 as i32)) as u32));
    wlan_cfg80211_scan_init_cache_scan(scan_priv);
    wlan_scan_register_cached_scan_ev_handler(pdev);
    return (0 as u32);
}

// source line 1367
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_scan_priv_deinit(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut osif_priv: *mut pdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_osif_priv);
    let mut scan_priv: *mut osif_scan_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_scan_pdev);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    osif_priv = wlan_pdev_get_ospriv(pdev);
    wlan_cfg80211_cleanup_scan_queue(pdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device));
    scan_priv = (*(osif_priv)).osif_scan;
    wlan_scan_deregister_cached_scan_ev_handler(pdev);
    wlan_cfg80211_scan_deinit_cache_scan(scan_priv);
    __qdf_wake_lock_destroy((((&raw mut (*(scan_priv)).scan_wake_lock)) as *mut qdf_wake_lock), ((b"wlan_cfg80211_scan_priv_deinit\0".as_ptr()) as *const u8), (((1380 as i32)) as u32));
    qdf_mutex_destroy((((&raw mut (*(scan_priv)).scan_req_q_lock)) as *mut qdf_lock_s));
    qdf_list_destroy((((&raw mut (*(scan_priv)).scan_req_q)) as *mut qdf_list_s));
    ucfg_scan_unregister_requester(psoc, (*(scan_priv)).req_id);
    (*(osif_priv)).osif_scan = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_scan_pdev);
    __qdf_mem_free(((scan_priv) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 1404
unsafe extern "C" fn wlan_cfg80211_enqueue_for_cleanup(mut scan_cleanup_q: *mut qdf_list_s, mut scan_priv: *mut osif_scan_pdev, mut dev: *mut net_device) {
    let mut scan_req: *mut scan_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_req);
    let mut scan_cleanup: *mut scan_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_req);
    let mut node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    qdf_mutex_acquire((((&raw mut (*(scan_priv)).scan_req_q_lock)) as *mut qdf_lock_s));
    if (((0 as u32)) != (qdf_list_peek_front((((&raw mut (*(scan_priv)).scan_req_q)) as *mut qdf_list_s), (((&raw mut (node))) as *mut *mut list_head)))) {
        qdf_mutex_release((((&raw mut (*(scan_priv)).scan_req_q_lock)) as *mut qdf_lock_s));
        return;
    }
    '__kf_loop_1: while !(node).is_null() {
        qdf_list_peek_next((((&raw mut (*(scan_priv)).scan_req_q)) as *mut qdf_list_s), node, (((&raw mut (next_node))) as *mut *mut list_head));
        scan_req = { {
}
(((((((node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut scan_req) };
        if (((!(!(dev).is_null()))) || (((dev) == ((*(scan_req)).dev)))) {
            scan_cleanup = ((__qdf_mem_malloc((48u64), ((b"wlan_cfg80211_enqueue_for_cleanup\0".as_ptr()) as *const u8), (((1428 as i32)) as u32))) as *mut scan_req);
            if (!(!(scan_cleanup).is_null())) {
                qdf_mutex_release((((&raw mut (*(scan_priv)).scan_req_q_lock)) as *mut qdf_lock_s));
                return;
            }
            (*(scan_cleanup)).scan_request = (*(scan_req)).scan_request;
            (*(scan_cleanup)).scan_id = (*(scan_req)).scan_id;
            (*(scan_cleanup)).source = (*(scan_req)).source;
            (*(scan_cleanup)).dev = (*(scan_req)).dev;
            qdf_list_insert_back(scan_cleanup_q, (((&raw mut (*(scan_cleanup)).node)) as *mut list_head));
            if (((0 as u32)) != (qdf_list_remove_node((((&raw mut (*(scan_priv)).scan_req_q)) as *mut qdf_list_s), node))) {
                qdf_mutex_release((((&raw mut (*(scan_priv)).scan_req_q_lock)) as *mut qdf_lock_s));
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to remove scan request\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_enqueue_for_cleanup\0".as_ptr()) as *const u8));
                return;
            }
            __qdf_mem_free(((scan_req) as *mut core::ffi::c_void));
        }
        node = next_node;
        next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    }
    qdf_mutex_release((((&raw mut (*(scan_priv)).scan_req_q_lock)) as *mut qdf_lock_s));
}

// source line 1454
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_cleanup_scan_queue(mut pdev: *mut wlan_objmgr_pdev, mut dev: *mut net_device) {
    let mut scan_req: *mut scan_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_req);
    let mut req: *mut cfg80211_scan_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cfg80211_scan_request);
    let mut source: u8 = 0 as u8;
    let mut aborted: bool = ((1 as i32)) != 0;
    let mut osif_priv: *mut pdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_osif_priv);
    let mut scan_cleanup_q: qdf_list_s = core::mem::zeroed::<qdf_list_s>();
    let mut node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut link_id: i32 = (255 as i32);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is Null\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_cleanup_scan_queue\0".as_ptr()) as *const u8));
        return;
    }
    osif_priv = wlan_pdev_get_ospriv(pdev);
    qdf_list_create((((&raw mut (scan_cleanup_q))) as *mut qdf_list_s), (((8 as i32)) as u32));
    wlan_cfg80211_enqueue_for_cleanup((((&raw mut (scan_cleanup_q))) as *mut qdf_list_s), (*(osif_priv)).osif_scan, dev);
    '__kf_loop_1: while (!(qdf_list_empty((((&raw mut (scan_cleanup_q))) as *mut qdf_list_s)))) {
        if (((0 as u32)) != (qdf_list_remove_front((((&raw mut (scan_cleanup_q))) as *mut qdf_list_s), (((&raw mut (node))) as *mut *mut list_head)))) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to remove scan request\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_cleanup_scan_queue\0".as_ptr()) as *const u8));
            return;
        }
        scan_req = { {
}
(((((((node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut scan_req) };
        req = (*(scan_req)).scan_request;
        source = (*(scan_req)).source;
        if (((0 as i32)) == (((source) as i32))) {
            wlan_cfg80211_scan_done((*(scan_req)).dev, req, aborted, osif_priv);
        } else {
            wlan_vendor_scan_callback(req, aborted, link_id);
        }
        __qdf_mem_free(((scan_req) as *mut core::ffi::c_void));
    }
    qdf_list_destroy((((&raw mut (scan_cleanup_q))) as *mut qdf_list_s));
    return;
}

// source line 1514
unsafe extern "C" fn wlan_cfg80211_update_scan_policy_type_flags(mut req: *mut cfg80211_scan_request, mut scan_req: *mut scan_req_params) {
    if ((((*(req)).flags) & ((((1024 as i32)) as u32)))) != 0 {
        scan_req_params::__bf_set_scan_policy_high_accuracy(((scan_req) as *mut scan_req_params), (((1 as i32)) as u32));
    }
    if ((((*(req)).flags) & ((((256 as i32)) as u32)))) != 0 {
        scan_req_params::__bf_set_scan_policy_low_span(((scan_req) as *mut scan_req_params), (((1 as i32)) as u32));
    }
    if ((((*(req)).flags) & ((((512 as i32)) as u32)))) != 0 {
        scan_req_params::__bf_set_scan_policy_low_power(((scan_req) as *mut scan_req_params), (((1 as i32)) as u32));
    }
    if wlan_cfg80211_is_colocated_6ghz_scan_supported((*(req)).flags) {
        scan_req_params::__bf_set_scan_policy_colocated_6ghz(((scan_req) as *mut scan_req_params), (((1 as i32)) as u32));
    }
}

// source line 1538
unsafe extern "C" fn wlan_cfg80211_allow_simultaneous_scan(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return policy_mgr_is_scan_simultaneous_capable(psoc);
}

// source line 1560
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_cached_scan_report_ev_handler(mut pdev: *mut wlan_objmgr_pdev, mut data: *mut core::ffi::c_void) -> u32 {
    let mut osif_priv: *mut pdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_osif_priv);
    let mut osif_scan: *mut osif_scan_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_scan_pdev);
    let mut cached_scan_report: *mut wlan_scan_cache_scan_report = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_cache_scan_report);
    let mut ev_data: *mut wlan_scan_cache_scan_report = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_cache_scan_report);
    '__lbl_mem_free: {
        ev_data = ((data) as *mut wlan_scan_cache_scan_report);
        osif_priv = wlan_pdev_get_ospriv(pdev);
        if (!(!(osif_priv).is_null())) {
            __qdf_trace_noop((((72 as i32)) as u32), ((b"Invalid osif priv object\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        osif_scan = (*(osif_priv)).osif_scan;
        if (!(!(osif_scan).is_null())) {
            __qdf_trace_noop((((72 as i32)) as u32), ((b"osif scan priv NULL\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        cached_scan_report = ((__qdf_mem_malloc((32u64), ((b"wlan_scan_cached_scan_report_ev_handler\0".as_ptr()) as *const u8), (((1579 as i32)) as u32))) as *mut wlan_scan_cache_scan_report);
        if (!(!(cached_scan_report).is_null())) {
            break '__lbl_mem_free;
        }
        if ((*(ev_data)).num_bss) != 0 {
            (*(cached_scan_report)).bss_list = ((__qdf_mem_malloc((((68u64)).wrapping_mul((((*(ev_data)).num_bss) as u64))), ((b"wlan_scan_cached_scan_report_ev_handler\0".as_ptr()) as *const u8), (((1586 as i32)) as u32))) as *mut wlan_scan_cache_bss);
            if (!(!((*(cached_scan_report)).bss_list).is_null())) {
                break '__lbl_mem_free;
            }
            qdf_mem_copy((((*(cached_scan_report)).bss_list) as *mut core::ffi::c_void), (((*(ev_data)).bss_list) as *const core::ffi::c_void), (((((68u64)).wrapping_mul((((*(ev_data)).num_bss) as u64)))) as u32));
            (*(cached_scan_report)).num_bss = (*(ev_data)).num_bss;
        }
        if ((*(ev_data)).num_freq) != 0 {
            (*(cached_scan_report)).freq_list = ((__qdf_mem_malloc((((4u64)).wrapping_mul((((*(ev_data)).num_freq) as u64))), ((b"wlan_scan_cached_scan_report_ev_handler\0".as_ptr()) as *const u8), (((1599 as i32)) as u32))) as *mut u32);
            if (!(!((*(cached_scan_report)).freq_list).is_null())) {
                break '__lbl_mem_free;
            }
            qdf_mem_copy((((*(cached_scan_report)).freq_list) as *mut core::ffi::c_void), (((*(ev_data)).freq_list) as *const core::ffi::c_void), (((((4u64)).wrapping_mul((((*(ev_data)).num_freq) as u64)))) as u32));
            (*(cached_scan_report)).num_freq = (*(ev_data)).num_freq;
        }
        if (qdf_atomic_read((((&raw mut (*(osif_scan)).cache_scan_report_req_cnt)) as *mut atomic_t))) != 0 {
            (*(cached_scan_report)).ts = qdf_get_monotonic_boottime();
            (*(osif_scan)).cache_scan_report = cached_scan_report;
            qdf_event_set_all((((&raw mut (*(osif_scan)).cache_scan_report_event)) as *mut qdf_evt));
            return (0 as u32);
        }
    } // label: mem_free
    '__kf_loop_1: while !(cached_scan_report).is_null() {
        __qdf_mem_free((((*(cached_scan_report)).bss_list) as *mut core::ffi::c_void));
        __qdf_mem_free((((*(cached_scan_report)).freq_list) as *mut core::ffi::c_void));
        __qdf_mem_free(((cached_scan_report) as *mut core::ffi::c_void));
        cached_scan_report = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_cache_scan_report);
    }
    return (((2 as i32)) as u32);
    0 as u32
}

// source line 1624
unsafe extern "C" fn wlan_cfg80211_fill_cached_scan_bss_flags(mut bss_info: *mut wlan_scan_cache_bss, mut bss_flags_bitmap: *mut u8) {
    let mut flag: u32 = 0 as u32;
    if (!(((*(bss_info)).flags) != 0)) {
        return;
    }
    flag = (0 as u32);
    '__kf_loop_1: while ((flag) < ((((5 as i32)) as u32))) {
        if ((((((*(bss_info)).flags) >> ((flag) as u32))) & ((((1 as i32)) as u32)))) != 0 {
            wlan_cfg80211_set_feature(bss_flags_bitmap, ((flag) as u8));
        }
        { let __old = flag; let __nv = (__old).wrapping_add(1); flag = __nv; __old };
    }
}

// source line 1642
unsafe extern "C" fn wlan_scan_send_cached_scan_report(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut pdev: *mut wlan_objmgr_pdev, mut scan_report: *mut wlan_scan_cache_scan_report, mut is_cached_scan_reported_allowed: bool, mut curent_ts: u64) -> u32 {
    let mut ev_size: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut bss_flags_bitmap: u8 = 0 as u8;
    let mut attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut bss_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut nl_chwidth: u32 = 0 as u32;
    let mut bss_info: *mut wlan_scan_cache_bss = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_cache_bss);
    let mut time_delta: u64 = 0 as u64;
    let mut bss_time_ms: u32 = 0 as u32;
    '__lbl_free_skb: {
        '__lbl_send_evt: {
            '__lbl_fill_bss_info: {
                ev_size = (((((((24 as u64)).wrapping_add((((8 as u64)).wrapping_mul((((*(scan_report)).num_freq) as u64)))))).wrapping_add((((108 as u64)).wrapping_mul((((*(scan_report)).num_bss) as u64)))))) as u32);
                skb = cfg80211_vendor_cmd_alloc_reply_skb(wiphy, ((ev_size) as i32));
                if (!(!(skb).is_null())) {
                    __qdf_trace_noop((((72 as i32)) as u32), ((b"SKB alloc failed\0".as_ptr()) as *const u8));
                    return (((2 as i32)) as u32);
                }
                if is_cached_scan_reported_allowed {
                    nla_put_u64_64bit(skb, (1 as i32), curent_ts, (0 as i32));
                } else {
                    nla_put_u64_64bit(skb, (1 as i32), (*(scan_report)).ts, (0 as i32));
                }
                if (!(((*(scan_report)).num_freq) != 0)) {
                    break '__lbl_fill_bss_info;
                }
                attr = nla_nest_start(skb, (2 as i32));
                if (!(!(attr).is_null())) {
                    break '__lbl_free_skb;
                }
                {
                    i = (0 as u32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((((*(scan_report)).num_freq) as u32)))) { break '__kf_loop_1; }
                        if (nla_put_u32(skb, ((i) as i32), (*((*(scan_report)).freq_list).wrapping_offset((i) as isize)))) != 0 {
                            break '__lbl_free_skb;
                        }
                    }
                }
                nla_nest_end(skb, attr);
            } // label: fill_bss_info
            if (!(((*(scan_report)).num_bss) != 0)) {
                break '__lbl_send_evt;
            }
            attr = nla_nest_start(skb, (3 as i32));
            if (!(!(attr).is_null())) {
                break '__lbl_free_skb;
            }
            time_delta = ((curent_ts).wrapping_sub((*(scan_report)).ts));
            {
                i = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((((*(scan_report)).num_bss) as u32)))) { break '__kf_loop_2; }
                    bss_attr = nla_nest_start(skb, ((i) as i32));
                    if (!(!(bss_attr).is_null())) {
                        break '__lbl_free_skb;
                    }
                    bss_info = (((((*(scan_report)).bss_list).wrapping_offset((i) as isize))) as *mut wlan_scan_cache_bss);
                    nl_chwidth = wlan_cfg80211_get_nl80211_chwidth((*(bss_info)).ch_width);
                    bss_flags_bitmap = (0 as u8);
                    wlan_cfg80211_fill_cached_scan_bss_flags(bss_info, (((&raw mut (bss_flags_bitmap))) as *mut u8));
                    if is_cached_scan_reported_allowed {
                        bss_time_ms = (((((((*(bss_info)).age_ms) as u64)).wrapping_add({ let __a: u64 = time_delta; let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) as u32);
                    } else {
                        bss_time_ms = (*(bss_info)).age_ms;
                    }
                    if (((((((((((((((((((nla_put_u32(skb, (1 as i32), bss_time_ms)) != 0) || ((nla_put(skb, (2 as i32), (6 as i32), (((((&raw mut ((*(bss_info)).bssid).bytes)) as *mut u8)) as *const core::ffi::c_void))) != 0))) || ((nla_put(skb, (3 as i32), ((((*(bss_info)).ssid).length) as i32), (((((&raw mut ((*(bss_info)).ssid).ssid)) as *mut u8)) as *const core::ffi::c_void))) != 0))) || ((nla_put_s8(skb, (4 as i32), (*(bss_info)).rssi)) != 0))) || ((nla_put_u16(skb, (5 as i32), (*(bss_info)).cap_info)) != 0))) || ((nla_put(skb, (6 as i32), (((1u64)) as i32), (((((&raw mut (bss_flags_bitmap))) as *mut u8)) as *const core::ffi::c_void))) != 0))) || ((nla_put_u32(skb, (7 as i32), (*(bss_info)).primary_freq)) != 0))) || ((nla_put_u8(skb, (8 as i32), ((nl_chwidth) as u8))) != 0))) || ((nla_put_u32(skb, (9 as i32), (*(bss_info)).ccfs0_mhz)) != 0))) || ((nla_put_u32(skb, (10 as i32), (*(bss_info)).ccfs1_mhz)) != 0)) {
                        break '__lbl_free_skb;
                    }
                    nla_nest_end(skb, bss_attr);
                    __qdf_trace_noop((((72 as i32)) as u32), ((b"age %d, cap 0x%x, flags 0x%x, rssi %d, freq %d, ccfs0 %d, ccfs1 %d, bw %d, BSSID: %pM, SSID: %.*s\0".as_ptr()) as *const u8), bss_time_ms, (((*(bss_info)).cap_info) as i32), ((bss_flags_bitmap) as i32), (((*(bss_info)).rssi) as i32), (*(bss_info)).primary_freq, (*(bss_info)).ccfs0_mhz, (*(bss_info)).ccfs1_mhz, nl_chwidth, (((&raw mut ((*(bss_info)).bssid).bytes)) as *mut u8), ((((*(bss_info)).ssid).length) as i32), (((&raw mut ((*(bss_info)).ssid).ssid)) as *mut u8));
                }
            }
            nla_nest_end(skb, attr);
        } // label: send_evt
        return ((cfg80211_vendor_cmd_reply(skb)) as u32);
    } // label: free_skb
    __qdf_trace_noop((((72 as i32)) as u32), ((b"Failed to send event to userspace\0".as_ptr()) as *const u8));
    kfree_skb(skb);
    return (((16 as i32)) as u32);
    0 as u32
}

// source line 1768
unsafe extern "C" fn wlan_cfg80211_send_scan_request_cached_report(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut pdev: *mut wlan_objmgr_pdev, mut osif_scan: *mut osif_scan_pdev, mut is_cached_scan_reported_allowed: bool, mut current_ts: u64) -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_cleanup: {
        if (!(is_cached_scan_reported_allowed)) {
            __qdf_trace_noop((((72 as i32)) as u32), ((b"Get scan cache from FW\0".as_ptr()) as *const u8));
            qdf_wake_lock_acquire((((&raw mut (*(osif_scan)).scan_wake_lock)) as *mut qdf_wake_lock), (((3 as i32)) as u32));
            qdf_runtime_pm_prevent_suspend((((&raw mut (*(osif_scan)).runtime_pm_lock)) as *mut qdf_runtime_lock));
            status = qdf_event_reset((((&raw mut (*(osif_scan)).cache_scan_report_event)) as *mut qdf_evt));
            if ((qdf_atomic_inc_return((((&raw mut (*(osif_scan)).cache_scan_report_req_cnt)) as *mut atomic_t))) == ((1 as i32))) {
                '__kf_loop_1: while !((*(osif_scan)).cache_scan_report).is_null() {
                    __qdf_mem_free((((*((*(osif_scan)).cache_scan_report)).bss_list) as *mut core::ffi::c_void));
                    __qdf_mem_free((((*((*(osif_scan)).cache_scan_report)).freq_list) as *mut core::ffi::c_void));
                    __qdf_mem_free((((*(osif_scan)).cache_scan_report) as *mut core::ffi::c_void));
                    (*(osif_scan)).cache_scan_report = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_cache_scan_report);
                }
                status = wlan_scan_request_cached_scan_report(pdev);
                if (((0 as u32)) != (status)) {
                    break '__lbl_cleanup;
                }
            }
            status = qdf_wait_for_event_completion((((&raw mut (*(osif_scan)).cache_scan_report_event)) as *mut qdf_evt), (((10000 as i32)) as u32));
            if (((0 as u32)) != (status)) {
                break '__lbl_cleanup;
            }
        }
        status = wlan_scan_send_cached_scan_report(wiphy, wdev, pdev, (*(osif_scan)).cache_scan_report, is_cached_scan_reported_allowed, current_ts);
        if is_cached_scan_reported_allowed {
            return status;
        }
    } // label: cleanup
    qdf_atomic_dec((((&raw mut (*(osif_scan)).cache_scan_report_req_cnt)) as *mut atomic_t));
    qdf_runtime_pm_allow_suspend((((&raw mut (*(osif_scan)).runtime_pm_lock)) as *mut qdf_runtime_lock));
    qdf_wake_lock_release((((&raw mut (*(osif_scan)).scan_wake_lock)) as *mut qdf_wake_lock), (((3 as i32)) as u32));
    return status;
    0 as u32
}

// source line 1819
unsafe extern "C" fn wlan_if_cached_scan_reported_allowed(mut pdev: *mut wlan_objmgr_pdev, mut osif_scan: *mut osif_scan_pdev, mut current_ts: u64) -> bool {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut scan_cache_report_max_time_in_sec: u64 = 0 as u64;
    let mut scan_cache_report_max_time_in_usec: u64 = 0 as u64;
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid psoc object\0".as_ptr()) as *const u8), ((b"wlan_if_cached_scan_reported_allowed\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    scan_cache_report_max_time_in_sec = ucfg_scan_get_scan_cache_report_max_time_in_sec(psoc);
    scan_cache_report_max_time_in_usec = ((((scan_cache_report_max_time_in_sec).wrapping_mul((((1000 as i32)) as u64)))).wrapping_mul((((1000 as i32)) as u64)));
    if (((((((ucfg_pmo_tgt_psoc_get_runtime_pm_in_progress(psoc)) as i32)) != 0) && (!((*(osif_scan)).cache_scan_report).is_null()))) && (((((current_ts).wrapping_sub((*((*(osif_scan)).cache_scan_report)).ts))) < (scan_cache_report_max_time_in_usec)))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1851
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_scan_request_cached_scan_report(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut osif_priv: *mut pdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_osif_priv);
    let mut osif_scan: *mut osif_scan_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_scan_pdev);
    let mut current_ts: u64 = 0 as u64;
    let mut is_cached_scan_reported_allowed: bool = ((0 as i32)) != 0;
    if (!(!(pdev).is_null())) {
        return (((29 as i32)) as u32);
    }
    if (!(wlan_scan_get_cached_scan_report_fw_cap(pdev))) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"No FW support\0".as_ptr()) as *const u8));
        return (((11 as i32)) as u32);
    }
    osif_priv = wlan_pdev_get_ospriv(pdev);
    if (!(!(osif_priv).is_null())) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"Invalid osif priv object\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    status = wlan_objmgr_pdev_try_get_ref(pdev, (((12 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        return status;
    }
    osif_scan = (*(osif_priv)).osif_scan;
    current_ts = qdf_get_monotonic_boottime();
    is_cached_scan_reported_allowed = wlan_if_cached_scan_reported_allowed(pdev, osif_scan, current_ts);
    wlan_cfg80211_send_scan_request_cached_report(wiphy, wdev, pdev, osif_scan, is_cached_scan_reported_allowed, current_ts);
    wlan_objmgr_pdev_release_ref(pdev, (((12 as i32)) as u32));
    return status;
}

// source line 1897
#[unsafe(no_mangle)]
pub unsafe extern "C" fn convert_nl_scan_priority_to_internal(mut nl_scan_priority: u32) -> u32 {
    match ((nl_scan_priority) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 1921
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_is_scan_allowed(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut pdev: *mut wlan_objmgr_pdev = wlan_vdev_get_pdev(vdev);
    let mut osif_priv: *mut pdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_osif_priv);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut opmode: u32 = wlan_vdev_mlme_get_opmode(vdev);
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid psoc object\0".as_ptr()) as *const u8), ((b"wlan_is_scan_allowed\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    osif_priv = wlan_pdev_get_ospriv(pdev);
    if (!(!(osif_priv).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid osif priv object\0".as_ptr()) as *const u8), ((b"wlan_is_scan_allowed\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    qdf_mutex_acquire((((&raw mut (*((*(osif_priv)).osif_scan)).scan_req_q_lock)) as *mut qdf_lock_s));
    if (((((!(wlan_cfg80211_allow_simultaneous_scan(psoc)))) && ((!(qdf_list_empty((((&raw mut (*((*(osif_priv)).osif_scan)).scan_req_q)) as *mut qdf_list_s))))))) && (((opmode) != ((((1 as i32)) as u32))))) {
        qdf_mutex_release((((&raw mut (*((*(osif_priv)).osif_scan)).scan_req_q_lock)) as *mut qdf_lock_s));
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Simultaneous scan disabled, reject scan\0".as_ptr()) as *const u8), ((b"wlan_is_scan_allowed\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((0 as i32)) != 0;
    }
    qdf_mutex_release((((&raw mut (*((*(osif_priv)).osif_scan)).scan_req_q_lock)) as *mut qdf_lock_s));
    return ((1 as i32)) != 0;
}

// source line 1959
unsafe extern "C" fn wlan_handle_sta_vdev_for_p2p_device(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut scan_start_request) {
    let mut mac_addr: qdf_mac_addr = { let mut __init: qdf_mac_addr = core::mem::zeroed();
__init };
    if ucfg_p2p_is_sta_vdev_usage_allowed_for_p2p_dev(psoc) {
        wlan_mlme_get_p2p_device_mac_addr((*(req)).vdev, (((&raw mut (mac_addr))) as *mut qdf_mac_addr));
        qdf_mem_copy((((((&raw mut (((*(req)).scan_req).scan_random).mac_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (mac_addr))) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        (((*(req)).scan_req).scan_random).randomize = ((1 as i32)) != 0;
        { let __lp = ((&raw mut ((*(req)).scan_req).scan_ctrl_flags_ext)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1048576 as i32)) as u32))); *__lp = __nv; __nv };
    }
}

// source line 1979
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_scan(mut vdev: *mut wlan_objmgr_vdev, mut request: *mut cfg80211_scan_request, mut params: *mut scan_params) -> i32 {
    let mut req: *mut scan_start_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_start_request);
    let mut pssid: *mut wlan_ssid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ssid);
    let mut i: u8 = 0 as u8;
    let mut ret: i32 = 0 as i32;
    let mut num_chan: u8 = 0 as u8;
    let mut c_freq: u32 = 0 as u32;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut req_id: u16 = 0 as u16;
    let mut osif_priv: *mut pdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_osif_priv);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut scan_id: u32 = 0 as u32;
    let mut is_p2p_scan: bool = false;
    let mut band: u32 = 0 as u32;
    let mut qdf_status: u32 = 0 as u32;
    let mut opmode: u32 = 0 as u32;
    let mut extra_ie_len: u32 = 0 as u32;
    let mut filter: *mut scan_filter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_filter);
    let mut is_passthru_present: bool = false;
    let mut num_6g_chan: u8 = 0 as u8;
    let mut j: i32 = 0 as i32;
    let mut ap_or_go_present: bool = false;
    let mut ok: bool = false;
    '__lbl_err: {
        ret = (0 as i32);
        num_chan = (0 as u8);
        pdev = wlan_vdev_get_pdev(vdev);
        is_p2p_scan = ((0 as i32)) != 0;
        extra_ie_len = (0 as u32);
        filter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_filter);
        num_6g_chan = (0 as u8);
        psoc = wlan_pdev_get_psoc(pdev);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid psoc object\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_scan\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        opmode = wlan_vdev_mlme_get_opmode(vdev);
        __qdf_trace_noop((((72 as i32)) as u32), ((b"%s(vdev%d): mode %d flags 0x%x\0".as_ptr()) as *const u8), (((&raw mut (*((*((*(request)).wdev)).netdev)).name)) as *mut u8), ((wlan_vdev_get_id(vdev)) as i32), opmode, (*(request)).flags);
        if (!(wlan_is_scan_allowed(vdev))) {
            return ((16 as i32)).wrapping_neg();
        }
        osif_priv = wlan_pdev_get_ospriv(pdev);
        if (!(!(osif_priv).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid osif priv object\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_scan\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        req = ((__qdf_mem_malloc((2288u64), ((b"wlan_cfg80211_scan\0".as_ptr()) as *const u8), (((2024 as i32)) as u32))) as *mut scan_start_request);
        if (!(!(req).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        ucfg_scan_init_default_params(vdev, req);
        req_id = (*((*(osif_priv)).osif_scan)).req_id;
        scan_id = ucfg_scan_get_scan_id(psoc);
        if (!((scan_id) != 0)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid scan id\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_scan\0".as_ptr()) as *const u8));
            __qdf_mem_free(((req) as *mut core::ffi::c_void));
            return ((22 as i32)).wrapping_neg();
        }
        (*(req)).vdev = vdev;
        ((*(req)).scan_req).vdev_id = ((wlan_vdev_get_id(vdev)) as u32);
        ((*(req)).scan_req).scan_id = scan_id;
        ((*(req)).scan_req).scan_req_id = ((req_id) as u32);
        wlan_cfg80211_update_scan_policy_type_flags(request, (((&raw mut (*(req)).scan_req)) as *mut scan_req_params));
        if ((((!((*(request)).ssids).is_null()) && ((((*(request)).n_ssids) == ((1 as i32)))))) && ((((0 as i32)) == ((((*((((&raw mut (*((*(request)).ssids)).ssid)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32))))) {
            (*(request)).n_ssids = (0 as i32);
        }
        if ((!((*(request)).ssids).is_null()) && ((((0 as i32)) < ((*(request)).n_ssids)))) {
            ((*(req)).scan_req).num_ssids = (((*(request)).n_ssids) as u32);
            if ((((*(req)).scan_req).num_ssids) > ((((16 as i32)) as u32))) {
                qdf_trace_msg((((72 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: number of ssid %d greater than MAX %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_scan\0".as_ptr()) as *const u8), ((*(req)).scan_req).num_ssids, (16 as i32));
                ((*(req)).scan_req).num_ssids = (((16 as i32)) as u32);
            }
            {
                j = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < (((*(req)).scan_req).num_ssids))) { break '__kf_loop_1; }
                    pssid = (((((((&raw mut ((*(req)).scan_req).ssid)) as *mut wlan_ssid)).wrapping_offset((j) as isize))) as *mut wlan_ssid);
                    (*(pssid)).length = ((*((*(request)).ssids).wrapping_offset((j) as isize))).ssid_len;
                    if (((((*(pssid)).length) as i32)) > ((32 as i32))) {
                        (*(pssid)).length = (((32 as i32)) as u8);
                    }
                    qdf_mem_copy((((((&raw mut (*(pssid)).ssid)) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut ((*((*(request)).ssids).wrapping_offset((j) as isize))).ssid)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((*(pssid)).length) as u32));
                }
            }
        }
        if ((((!((*(request)).ssids).is_null()) || (((opmode) == ((((3 as i32)) as u32)))))) || (((opmode) == ((((7 as i32)) as u32))))) {
            scan_req_params::__bf_set_scan_f_passive((((&raw mut (*(req)).scan_req)) as *mut scan_req_params), (0 as u32));
        }
        if (*(params)).half_rate {
            scan_req_params::__bf_set_scan_f_half_rate((((&raw mut (*(req)).scan_req)) as *mut scan_req_params), (((1 as i32)) as u32));
        } else {
            if (*(params)).quarter_rate {
                scan_req_params::__bf_set_scan_f_quarter_rate((((&raw mut (*(req)).scan_req)) as *mut scan_req_params), (((1 as i32)) as u32));
            }
        }
        if (*(params)).strict_pscan {
            scan_req_params::__bf_set_scan_f_strict_passive_pch((((&raw mut (*(req)).scan_req)) as *mut scan_req_params), (((1 as i32)) as u32));
        }
        if (((((((*(request)).n_ssids) == ((1 as i32)))) && (!((*(request)).ssids).is_null()))) && ((!((qdf_mem_cmp((((((((*(request)).ssids).wrapping_offset(((0 as i32)) as isize))) as *mut cfg80211_ssid)) as *const core::ffi::c_void), ((b"DIRECT-\0".as_ptr()) as *const core::ffi::c_void), (((7 as i32)) as u64))) != 0)))) {
            is_p2p_scan = ((1 as i32)) != 0;
        }
        if (((((is_p2p_scan) as i32)) != 0) && (((((*(request)).no_cck) as i32)) != 0)) {
            ((*(req)).scan_req).scan_type = (((1 as i32)) as u32);
        }
        if ((*(params)).dwell_time_active) != 0 {
            ((*(req)).scan_req).dwell_time_active = (*(params)).dwell_time_active;
        }
        if ((*(params)).dwell_time_active_2g) != 0 {
            ((*(req)).scan_req).dwell_time_active_2g = (*(params)).dwell_time_active_2g;
        }
        if ((*(params)).dwell_time_passive) != 0 {
            ((*(req)).scan_req).dwell_time_passive = (*(params)).dwell_time_passive;
        }
        if ((*(params)).dwell_time_active_6g) != 0 {
            ((*(req)).scan_req).dwell_time_active_6g = (*(params)).dwell_time_active_6g;
        }
        if ((*(params)).dwell_time_passive_6g) != 0 {
            ((*(req)).scan_req).dwell_time_passive_6g = (*(params)).dwell_time_passive_6g;
        }
        if ucfg_scan_cfg_honour_nl_scan_policy_flags(psoc) {
            if (scan_req_params::__bf_get_scan_policy_high_accuracy((((&raw mut (*(req)).scan_req)) as *const scan_req_params))) != 0 {
                ((*(req)).scan_req).adaptive_dwell_time_mode = (((4 as i32)) as u32);
            }
            if (scan_req_params::__bf_get_scan_policy_low_power((((&raw mut (*(req)).scan_req)) as *const scan_req_params))) != 0 {
                ((*(req)).scan_req).adaptive_dwell_time_mode = (((3 as i32)) as u32);
            }
        }
        ((*(req)).scan_req).num_bssid = (((1 as i32)) as u32);
        wlan_copy_bssid_scan_request(req, request);
        if qdf_is_macaddr_zero((((((((((&raw mut ((*(req)).scan_req).bssid_list)) as *mut qdf_mac_addr)).wrapping_offset(((0 as i32)) as isize))) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
            qdf_set_macaddr_broadcast((((((((&raw mut ((*(req)).scan_req).bssid_list)) as *mut qdf_mac_addr)).wrapping_offset(((0 as i32)) as isize))) as *mut qdf_mac_addr));
        }
        if ((((((*(params)).scan_f_2ghz) as i32)) != 0) && ((!((*(params)).scan_f_5ghz)))) {
            scan_req_params::__bf_set_scan_f_2ghz((((&raw mut (*(req)).scan_req)) as *mut scan_req_params), (((1 as i32)) as u32));
            scan_req_params::__bf_set_scan_f_5ghz((((&raw mut (*(req)).scan_req)) as *mut scan_req_params), (0 as u32));
        } else {
            if (((!((*(params)).scan_f_2ghz))) && (((((*(params)).scan_f_5ghz) as i32)) != 0)) {
                scan_req_params::__bf_set_scan_f_2ghz((((&raw mut (*(req)).scan_req)) as *mut scan_req_params), (0 as u32));
                scan_req_params::__bf_set_scan_f_5ghz((((&raw mut (*(req)).scan_req)) as *mut scan_req_params), (((1 as i32)) as u32));
            }
        }
        is_passthru_present = (policy_mgr_mode_specific_connection_count(psoc, (((7 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) != 0;
        if ((*(request)).n_channels) != 0 {
            ap_or_go_present = wlan_cfg80211_is_ap_go_present(psoc);
            {
                i = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(request)).n_channels))) { break '__kf_loop_2; }
                    c_freq = (*((*((((&raw mut (*(request)).channels)) as *mut *mut ieee80211_channel)).wrapping_offset((i) as isize)))).center_freq;
                    if wlan_reg_is_dsrc_freq(c_freq) {
                        continue '__kf_loop_2;
                    }
                    if (((((ap_or_go_present) as i32)) != 0) || ((((is_passthru_present) as i32)) != 0)) {
                        qdf_status = policy_mgr_is_chan_ok_for_dnbs(psoc, c_freq, (((&raw mut (ok))) as *mut bool));
                        if (((0 as u32)) != (qdf_status)) {
                            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DNBS check failed\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_scan\0".as_ptr()) as *const u8));
                            ret = ((22 as i32)).wrapping_neg();
                            break '__lbl_err;
                        }
                        if (!(ok)) {
                            continue '__kf_loop_2;
                        }
                    }
                    if (((((((scan_req_params::__bf_get_scan_f_2ghz((((&raw mut (*(req)).scan_req)) as *const scan_req_params))) as i32)) != 0) && ((((wlan_reg_is_24ghz_ch_freq(c_freq)) as i32)) != 0))) || ((((((scan_req_params::__bf_get_scan_f_5ghz((((&raw mut (*(req)).scan_req)) as *const scan_req_params))) as i32)) != 0) && ((((((((wlan_reg_is_5ghz_ch_freq(c_freq)) as i32)) != 0) || ((((wlan_reg_is_49ghz_freq(c_freq)) as i32)) != 0))) || ((((wlan_reg_is_6ghz_chan_freq(((c_freq) as u16))) as i32)) != 0)))))) {
                        ((*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset((num_chan) as isize))).freq = c_freq;
                        band = util_scan_scm_freq_to_band(((c_freq) as u16));
                        if ((band) == ((((1 as i32)) as u32))) {
                            ((*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset((num_chan) as isize))).phymode = (((1 as i32)) as u32);
                        } else {
                            ((*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset((num_chan) as isize))).phymode = (0 as u32);
                        }
                        if wlan_reg_is_6ghz_chan_freq(((c_freq) as u16)) {
                            { let __old = num_6g_chan; let __nv = (__old).wrapping_add(1); num_6g_chan = __nv; __old };
                        }
                        { let __old = num_chan; let __nv = (__old).wrapping_add(1); num_chan = __nv; __old };
                        if ((((num_chan) as i32)) >= ((102 as i32))) {
                            break '__kf_loop_2;
                        }
                    }
                }
            }
        }
        if (!((num_chan) != 0)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Received zero non-dsrc channels\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_scan\0".as_ptr()) as *const u8));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        (((*(req)).scan_req).chan_list).num_chan = num_chan;
        if (((((is_passthru_present) as i32)) != 0) && ((!((num_6g_chan) != 0)))) {
            scan_req_params::__bf_set_scan_f_skip_6ghz((((&raw mut (*(req)).scan_req)) as *mut scan_req_params), (((1 as i32)) as u32));
        }
        if is_p2p_scan {
            ((*(req)).scan_req).scan_priority = (((3 as i32)) as u32);
        }
        if (((*(params)).priority) != ((((5 as i32)) as u32))) {
            ((*(req)).scan_req).scan_priority = (*(params)).priority;
        }
        if ((*(request)).ie_len) != 0 {
            extra_ie_len = (((*(request)).ie_len) as u32);
        } else {
            if ((!(((*(params)).default_ie).ptr).is_null()) && ((((*(params)).default_ie).len) != 0)) {
                extra_ie_len = ((*(params)).default_ie).len;
            }
        }
        if ((!(((*(params)).vendor_ie).ptr).is_null()) && ((((*(params)).vendor_ie).len) != 0)) {
            { let __old = extra_ie_len; let __nv = __old.wrapping_add(((*(params)).vendor_ie).len); extra_ie_len = __nv; __nv };
        }
        if (extra_ie_len) != 0 {
            (((*(req)).scan_req).extraie).ptr = ((__qdf_mem_malloc(((extra_ie_len) as u64), ((b"wlan_cfg80211_scan\0".as_ptr()) as *const u8), (((2226 as i32)) as u32))) as *mut u8);
            if (!(!((((*(req)).scan_req).extraie).ptr).is_null())) {
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_err;
            }
        }
        if ((*(request)).ie_len) != 0 {
            (((*(req)).scan_req).extraie).len = (((*(request)).ie_len) as u32);
            qdf_mem_copy((((((*(req)).scan_req).extraie).ptr) as *mut core::ffi::c_void), (((*(request)).ie) as *const core::ffi::c_void), (((*(request)).ie_len) as u32));
        } else {
            if ((!(((*(params)).default_ie).ptr).is_null()) && ((((*(params)).default_ie).len) != 0)) {
                (((*(req)).scan_req).extraie).len = ((*(params)).default_ie).len;
                qdf_mem_copy((((((*(req)).scan_req).extraie).ptr) as *mut core::ffi::c_void), ((((*(params)).default_ie).ptr) as *const core::ffi::c_void), ((*(params)).default_ie).len);
            }
        }
        if ((!(((*(params)).vendor_ie).ptr).is_null()) && ((((*(params)).vendor_ie).len) != 0)) {
            qdf_mem_copy(((((((*(req)).scan_req).extraie).ptr).wrapping_offset(((((*(req)).scan_req).extraie).len) as isize)) as *mut core::ffi::c_void), ((((*(params)).vendor_ie).ptr) as *const core::ffi::c_void), ((*(params)).vendor_ie).len);
            { let __lp = ((&raw mut (((*(req)).scan_req).extraie).len)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(params)).vendor_ie).len); *__lp = __nv; __nv };
        }
        if (!(is_p2p_scan)) {
            if (((*(req)).scan_req).scan_random).randomize {
                wlan_scan_rand_attrs(vdev, request, req);
            }
            if (((((ucfg_ie_allowlist_enabled(psoc, vdev)) as i32)) != 0) && ((((ucfg_copy_ie_allowlist_attrs(psoc, (((&raw mut ((*(req)).scan_req).ie_allowlist)) as *mut probe_req_allowlist_attr))) as i32)) != 0)) {
                scan_req_params::__bf_set_scan_f_en_ie_allowlist_in_probe((((&raw mut (*(req)).scan_req)) as *mut scan_req_params), (((1 as i32)) as u32));
            }
        }
        filter = ((__qdf_mem_malloc((728u64), ((b"wlan_cfg80211_scan\0".as_ptr()) as *const u8), (((2260 as i32)) as u32))) as *mut scan_filter);
        if !(filter).is_null() {
            scan_filter::__bf_set_flush_all_except_conn_entry(((filter) as *mut scan_filter), (((1 as i32)) as u16));
        }
        if ((((*(request)).flags) & ((((2 as i32)) as u32)))) != 0 {
            ucfg_scan_flush_results(pdev, filter);
        }
        if !(filter).is_null() {
            __qdf_mem_free(((filter) as *mut core::ffi::c_void));
        }
        if (*(params)).scan_probe_unicast_ra {
            { let __lp = ((&raw mut ((*(req)).scan_req).scan_ctrl_flags_ext)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4096 as i32)) as u32))); *__lp = __nv; __nv };
        }
        if (((((is_p2p_scan) as i32)) != 0) && ((((*(params)).opmode) == ((((7 as i32)) as u32))))) {
            wlan_handle_sta_vdev_for_p2p_device(psoc, req);
        }
        __qdf_trace_noop((((72 as i32)) as u32), ((b"scan_ctrl_flags_ext %0x\0".as_ptr()) as *const u8), ((*(req)).scan_req).scan_ctrl_flags_ext);
        ((*(req)).scan_req).mld_id = (*(params)).mld_id;
        wlan_scan_acquire_wake_lock_timeout(psoc, (((&raw mut (*((*(osif_priv)).osif_scan)).scan_wake_lock)) as *mut qdf_wake_lock), (((5000 as i32)) as u32));
        qdf_runtime_pm_prevent_suspend((((&raw mut (*((*(osif_priv)).osif_scan)).runtime_pm_lock)) as *mut qdf_runtime_lock));
        qdf_status = wlan_schedule_scan_start_request(pdev, request, (*(params)).source, req);
        if (((0 as u32)) != (qdf_status)) {
            qdf_mutex_acquire((((&raw mut (*((*(osif_priv)).osif_scan)).scan_req_q_lock)) as *mut qdf_lock_s));
            if qdf_list_empty((((&raw mut (*((*(osif_priv)).osif_scan)).scan_req_q)) as *mut qdf_list_s)) {
                qdf_mutex_release((((&raw mut (*((*(osif_priv)).osif_scan)).scan_req_q_lock)) as *mut qdf_lock_s));
                qdf_runtime_pm_allow_suspend((((&raw mut (*((*(osif_priv)).osif_scan)).runtime_pm_lock)) as *mut qdf_runtime_lock));
                wlan_scan_release_wake_lock(psoc, (((&raw mut (*((*(osif_priv)).osif_scan)).scan_wake_lock)) as *mut qdf_wake_lock));
            } else {
                qdf_mutex_release((((&raw mut (*((*(osif_priv)).osif_scan)).scan_req_q_lock)) as *mut qdf_lock_s));
            }
        }
        return qdf_status_to_os_return(qdf_status);
    } // label: err
    __qdf_mem_free(((req) as *mut core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 2332
unsafe extern "C" fn wlan_get_scanid(mut pdev: *mut wlan_objmgr_pdev, mut scan_id: *mut u32, mut cookie: u64) -> i32 {
    let mut scan_req: *mut scan_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_req);
    let mut node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut ptr_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut ret: i32 = ((22 as i32)).wrapping_neg();
    let mut osif_ctx: *mut pdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_osif_priv);
    let mut scan_priv: *mut osif_scan_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_scan_pdev);
    osif_ctx = wlan_pdev_get_ospriv(pdev);
    if (!(!(osif_ctx).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to retrieve osif context\0".as_ptr()) as *const u8), ((b"wlan_get_scanid\0".as_ptr()) as *const u8));
        return ret;
    }
    scan_priv = (*(osif_ctx)).osif_scan;
    qdf_mutex_acquire((((&raw mut (*(scan_priv)).scan_req_q_lock)) as *mut qdf_lock_s));
    if qdf_list_empty((((&raw mut (*(scan_priv)).scan_req_q)) as *mut qdf_list_s)) {
        qdf_mutex_release((((&raw mut (*(scan_priv)).scan_req_q_lock)) as *mut qdf_lock_s));
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to retrieve scan id\0".as_ptr()) as *const u8), ((b"wlan_get_scanid\0".as_ptr()) as *const u8));
        return ret;
    }
    if (((0 as u32)) != (qdf_list_peek_front((((&raw mut (*(scan_priv)).scan_req_q)) as *mut qdf_list_s), (((&raw mut (ptr_node))) as *mut *mut list_head)))) {
        qdf_mutex_release((((&raw mut (*(scan_priv)).scan_req_q_lock)) as *mut qdf_lock_s));
        return ret;
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            node = ptr_node;
            scan_req = { {
}
(((((((node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut scan_req) };
            if ((cookie) == ((((*(scan_req)).scan_request) as u64))) {
                (*(scan_id)) = (*(scan_req)).scan_id;
                ret = (0 as i32);
                break '__kf_loop_1;
            }
        }
        if !((((0 as u32)) == (qdf_list_peek_next((((&raw mut (*(scan_priv)).scan_req_q)) as *mut qdf_list_s), node, (((&raw mut (ptr_node))) as *mut *mut list_head))))) { break '__kf_loop_1; }
    }
    qdf_mutex_release((((&raw mut (*(scan_priv)).scan_req_q_lock)) as *mut qdf_lock_s));
    return ret;
}

// source line 2381
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_abort_scan(mut pdev: *mut wlan_objmgr_pdev, mut pdev_id: u32, mut vdev_id: u32, mut scan_id: u32, mut sync: bool) -> u32 {
    let mut req: *mut scan_cancel_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cancel_request);
    let mut osif_ctx: *mut pdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_osif_priv);
    let mut scan_priv: *mut osif_scan_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_scan_pdev);
    let mut status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    req = ((__qdf_mem_malloc((32u64), ((b"wlan_abort_scan\0".as_ptr()) as *const u8), (((2391 as i32)) as u32))) as *mut scan_cancel_request);
    if (!(!(req).is_null())) {
        return (((2 as i32)) as u32);
    }
    osif_ctx = wlan_pdev_get_ospriv(pdev);
    if (!(!(osif_ctx).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to retrieve osif context\0".as_ptr()) as *const u8), ((b"wlan_abort_scan\0".as_ptr()) as *const u8));
        __qdf_mem_free(((req) as *mut core::ffi::c_void));
        return (((16 as i32)) as u32);
    }
    if ((vdev_id) == ((4294967295 as u32))) {
        vdev = wlan_objmgr_pdev_get_first_vdev(pdev, (((6 as i32)) as u32));
    } else {
        vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, ((vdev_id) as u8), (((6 as i32)) as u32));
    }
    if (!(!(vdev).is_null())) {
        __qdf_mem_free(((req) as *mut core::ffi::c_void));
        return (((4 as i32)) as u32);
    }
    scan_priv = (*(osif_ctx)).osif_scan;
    ((*(req)).cancel_req).requester = (((*(scan_priv)).req_id) as u32);
    (*(req)).vdev = vdev;
    ((*(req)).cancel_req).scan_id = scan_id;
    ((*(req)).cancel_req).pdev_id = pdev_id;
    ((*(req)).cancel_req).vdev_id = vdev_id;
    if ((((scan_id) != ((4294967295 as u32)))) && (((scan_id) != ((4294967294 as u32))))) {
        ((*(req)).cancel_req).req_type = (((1 as i32)) as u32);
    } else {
        if ((scan_id) == ((4294967294 as u32))) {
            ((*(req)).cancel_req).req_type = (((4 as i32)) as u32);
        } else {
            if ((vdev_id) == ((4294967295 as u32))) {
                ((*(req)).cancel_req).req_type = (((3 as i32)) as u32);
            } else {
                ((*(req)).cancel_req).req_type = (((2 as i32)) as u32);
            }
        }
    }
    __qdf_trace_noop((((72 as i32)) as u32), ((b"Type %d Vdev %d pdev %d scan id %d sync %d\0".as_ptr()) as *const u8), ((*(req)).cancel_req).req_type, ((*(req)).cancel_req).vdev_id, ((*(req)).cancel_req).pdev_id, ((*(req)).cancel_req).scan_id, ((sync) as i32));
    if sync {
        status = ucfg_scan_cancel_sync(req);
    } else {
        status = ucfg_scan_cancel(req);
    }
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Cancel scan request failed\0".as_ptr()) as *const u8), ((b"wlan_abort_scan\0".as_ptr()) as *const u8));
    }
    wlan_objmgr_vdev_release_ref(vdev, (((6 as i32)) as u32));
    return status;
}

// source line 2445
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_abort_scan(mut pdev: *mut wlan_objmgr_pdev) -> i32 {
    let mut pdev_id: u8 = wlan_objmgr_pdev_get_pdev_id(pdev);
    if ((ucfg_scan_get_pdev_status(pdev)) != ((0 as u32))) {
        wlan_abort_scan(pdev, ((pdev_id) as u32), (4294967295 as u32), (4294967295 as u32), ((1 as i32)) != 0);
    }
    return (0 as i32);
}

// source line 2459
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vendor_abort_scan(mut pdev: *mut wlan_objmgr_pdev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut tb: [*mut nlattr; 17] = core::mem::zeroed::<[*mut nlattr; 17]>();
    let mut ret: i32 = ((22 as i32)).wrapping_neg();
    let mut scan_id: u32 = 0 as u32;
    let mut cookie: u64 = 0 as u64;
    let mut pdev_id: u8 = wlan_objmgr_pdev_get_pdev_id(pdev);
    if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (16 as i32), ((data) as *const nlattr), data_len, (((&raw const (cfg80211_scan_policy))) as *const nla_policy))) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid ATTR\0".as_ptr()) as *const u8), ((b"wlan_vendor_abort_scan\0".as_ptr()) as *const u8));
        return ret;
    }
    if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((7 as i32)) as isize))).is_null() {
        cookie = nla_get_u64((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((7 as i32)) as isize))) as *const nlattr));
        ret = wlan_get_scanid(pdev, (((&raw mut (scan_id))) as *mut u32), cookie);
        if ((ret) != ((0 as i32))) {
            return ret;
        }
        if ((ucfg_scan_get_pdev_status(pdev)) != ((0 as u32))) {
            wlan_abort_scan(pdev, (4294967295 as u32), (4294967295 as u32), scan_id, ((1 as i32)) != 0);
        }
    }
    return (0 as i32);
}

// source line 2490
#[inline(always)]
unsafe extern "C" fn wlan_get_ieee80211_channel(mut wiphy: *mut wiphy, mut pdev: *mut wlan_objmgr_pdev, mut chan_freq: i32) -> *mut ieee80211_channel {
    let mut chan: *mut ieee80211_channel = ieee80211_get_channel(wiphy, chan_freq);
    if (!(!(chan).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: chan is NULL, freq: %d\0".as_ptr()) as *const u8), ((b"wlan_get_ieee80211_channel\0".as_ptr()) as *const u8), chan_freq);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
    }
    return chan;
}

// source line 2514
unsafe extern "C" fn wlan_fill_per_chain_rssi(mut data: *mut cfg80211_inform_bss, mut bss: *mut wlan_cfg80211_inform_bss) {
    let mut i: u32 = 0 as u32;
    if (((!(!(bss).is_null()))) || ((!(!(data).is_null())))) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Received bss is NULL\0".as_ptr()) as *const u8), ((b"wlan_fill_per_chain_rssi\0".as_ptr()) as *const u8));
        return;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if (((!(((*((((&raw mut (*(bss)).per_chain_rssi)) as *mut u8)).wrapping_offset((i) as isize))) != 0))) || ((((((*((((&raw mut (*(bss)).per_chain_rssi)) as *mut u8)).wrapping_offset((i) as isize))) as i32)) == ((255 as i32))))) {
                continue '__kf_loop_1;
            }
            (*((((&raw mut (*(data)).chain_signal)) as *mut i8)).wrapping_offset((i) as isize)) = (((*((((&raw mut (*(bss)).per_chain_rssi)) as *mut u8)).wrapping_offset((i) as isize))) as i8);
            { let __lp = ((&raw mut (*(data)).chains)) as *mut u8; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << ((i) as u32))) as u8))); *__lp = __nv; __nv };
        }
    }
}

// source line 2581
unsafe extern "C" fn check_persta_info_in_probe_resp(mut bss: *mut wlan_cfg80211_inform_bss) -> u32 {
    return (0 as u32);
}

// source line 2588
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_inform_bss_frame_data(mut wiphy: *mut wiphy, mut bss: *mut wlan_cfg80211_inform_bss) -> *mut cfg80211_bss {
    let mut data: cfg80211_inform_bss = { let mut __init: cfg80211_inform_bss = core::mem::zeroed();
__init.chan = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_channel);
__init };
    let mut qdf_status: u32 = 0 as u32;
    if (!(!(bss).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: bss is null\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_inform_bss_frame_data\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut cfg80211_bss);
    }
    qdf_status = check_persta_info_in_probe_resp(bss);
    if (!((((0 as u32)) == (qdf_status)))) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Skip sending ML Probe to kernel for STA\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_inform_bss_frame_data\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut cfg80211_bss);
    }
    wlan_fill_per_chain_rssi((((&raw mut (data))) as *mut cfg80211_inform_bss), bss);
    (data).chan = (*(bss)).chan;
    (data).boottime_ns = (*(bss)).boottime_ns;
    (data).signal = (*(bss)).rssi;
    return cfg80211_inform_bss_frame_data(wiphy, (((&raw mut (data))) as *mut cfg80211_inform_bss), (*(bss)).mgmt, (*(bss)).frame_len, (2080 as u32));
}

// source line 2638
#[inline(always)]
unsafe extern "C" fn wlan_cfg80211_put_bss(mut wiphy: *mut wiphy, mut bss: *mut cfg80211_bss) {
    cfg80211_put_bss(wiphy, bss);
}

// source line 2651
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_inform_bss_frame(mut pdev: *mut wlan_objmgr_pdev, mut scan_params: *mut scan_cache_entry) {
    let mut pdev_ospriv: *mut pdev_osif_priv = wlan_pdev_get_ospriv(pdev);
    let mut wiphy: *mut wiphy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wiphy);
    let mut bss: *mut cfg80211_bss = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cfg80211_bss);
    let mut bss_data: wlan_cfg80211_inform_bss = { let mut __init: wlan_cfg80211_inform_bss = core::mem::zeroed();
__init.chan = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_channel);
__init };
    if (!(!(pdev_ospriv).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: os_priv is NULL\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_inform_bss_frame\0".as_ptr()) as *const u8));
        return;
    }
    wiphy = (*(pdev_ospriv)).wiphy;
    (bss_data).frame_len = ((ucfg_scan_get_entry_frame_len(scan_params)) as u64);
    (bss_data).mgmt = ((qdf_mem_malloc_atomic_fl((bss_data).frame_len, ((b"wlan_cfg80211_inform_bss_frame\0".as_ptr()) as *const u8), (((2667 as i32)) as u32))) as *mut ieee80211_mgmt);
    if (!(!((bss_data).mgmt).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: bss mem alloc failed for seq %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_inform_bss_frame\0".as_ptr()) as *const u8), (((*(scan_params)).seq_num) as i32));
        return;
    }
    qdf_mem_copy((((bss_data).mgmt) as *mut core::ffi::c_void), ((util_scan_entry_frame_ptr(scan_params)) as *const core::ffi::c_void), util_scan_entry_frame_len(scan_params));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*((bss_data).mgmt)).u)) as *mut __anon_rec_917472d50c86)).probe_resp)) as *mut __anon_rec_e25a56c707db)).timestamp)) as *mut u64, qdf_get_monotonic_boottime());
    (bss_data).rssi = (((*(scan_params)).rssi_raw) as i32);
    (bss_data).chan = wlan_get_ieee80211_channel(wiphy, pdev, ((((*(scan_params)).channel).chan_freq) as i32));
    if (!(!((bss_data).chan).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Channel not found for bss %pM seq %d chan_freq %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_inform_bss_frame\0".as_ptr()) as *const u8), (((&raw mut (*((bss_data).mgmt)).bssid)) as *mut u8), (((*(scan_params)).seq_num) as i32), ((*(scan_params)).channel).chan_freq);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        __qdf_mem_free((((bss_data).mgmt) as *mut core::ffi::c_void));
        return;
    }
    (bss_data).rssi = (((if (((bss_data).rssi) < ((0 as i32))) { (bss_data).rssi } else { (0 as i32) })).wrapping_mul((100 as i32)));
    (bss_data).boottime_ns = (*(scan_params)).boottime_ns;
    qdf_mem_copy((((((&raw mut (bss_data).per_chain_rssi)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(scan_params)).per_chain_rssi)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
    bss = wlan_cfg80211_inform_bss_frame_data(wiphy, (((&raw mut (bss_data))) as *mut wlan_cfg80211_inform_bss));
    if (!(!(bss).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to inform bss %pM seq %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_inform_bss_frame\0".as_ptr()) as *const u8), (((&raw mut (*((bss_data).mgmt)).bssid)) as *mut u8), (((*(scan_params)).seq_num) as i32));
    } else {
        wlan_cfg80211_put_bss(wiphy, bss);
    }
    __qdf_mem_free((((bss_data).mgmt) as *mut core::ffi::c_void));
}

// source line 2733
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_get_bss(mut wiphy: *mut wiphy, mut channel: *mut ieee80211_channel, mut bssid: *const u8, mut ssid: *const u8, mut ssid_len: u64) -> *mut cfg80211_bss {
    return cfg80211_get_bss(wiphy, channel, bssid, ssid, ssid_len, (0 as u32), (((2 as i32)) as u32));
}

// source line 2745
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __wlan_cfg80211_unlink_bss_list(mut wiphy: *mut wiphy, mut pdev: *mut wlan_objmgr_pdev, mut bssid: *mut u8, mut ssid: *mut u8, mut ssid_len: u8) -> u32 {
    let mut bss: *mut cfg80211_bss = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cfg80211_bss);
    let mut vdev_id: u8 = 0 as u8;
    if ((!(bssid).is_null()) && ((((wlan_get_connected_vdev_by_bssid(pdev, bssid, (((&raw mut (vdev_id))) as *mut u8))) as i32)) != 0)) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"BSS %pM connected on vdev %d dont unlink\0".as_ptr()) as *const u8), bssid, ((vdev_id) as i32));
        return (((16 as i32)) as u32);
    }
    bss = wlan_cfg80211_get_bss(wiphy, (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_channel), ((bssid) as *const u8), ((ssid) as *const u8), ((ssid_len) as u64));
    if (!(!(bss).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: BSS %pM not found\0".as_ptr()) as *const u8), ((b"__wlan_cfg80211_unlink_bss_list\0".as_ptr()) as *const u8), bssid);
    } else {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"unlink entry for ssid:%.*s and BSSID %pM\0".as_ptr()) as *const u8), ((ssid_len) as i32), ssid, bssid);
        cfg80211_unlink_bss(wiphy, bss);
        wlan_cfg80211_put_bss(wiphy, bss);
    }
    bss = wlan_cfg80211_get_bss(wiphy, (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_channel), ((bssid) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (0 as u64));
    if (!(!(bss).is_null())) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"Hidden bss not found for ssid:%.*s BSSID: %pM sid_len %d\0".as_ptr()) as *const u8), ((ssid_len) as i32), ssid, bssid, ((ssid_len) as i32));
    } else {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"unlink entry for Hidden ssid:%.*s and BSSID %pM\0".as_ptr()) as *const u8), ((ssid_len) as i32), ssid, bssid);
        cfg80211_unlink_bss(wiphy, bss);
        wlan_cfg80211_put_bss(wiphy, bss);
    }
    return (0 as u32);
}

// source line 2798
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_unlink_bss_list(mut pdev: *mut wlan_objmgr_pdev, mut scan_entry: *mut scan_cache_entry) {
    let mut pdev_ospriv: *mut pdev_osif_priv = wlan_pdev_get_ospriv(pdev);
    let mut wiphy: *mut wiphy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wiphy);
    if (!(!(pdev_ospriv).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: os_priv is NULL\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_unlink_bss_list\0".as_ptr()) as *const u8));
        return;
    }
    wiphy = (*(pdev_ospriv)).wiphy;
    __wlan_cfg80211_unlink_bss_list(wiphy, pdev, (((&raw mut ((*(scan_entry)).bssid).bytes)) as *mut u8), (((&raw mut ((*(scan_entry)).ssid).ssid)) as *mut u8), ((*(scan_entry)).ssid).length);
}

// source line 2834
#[inline(always)]
unsafe extern "C" fn wlan_scan_wiphy_set_max_sched_scans(mut wiphy: *mut wiphy, mut max_scans: u8) {
    (*(wiphy)).max_sched_scan_reqs = max_scans;
}

// source line 2842
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_cfg80211_add_connected_pno_support(mut wiphy: *mut wiphy) {
    wiphy_ext_feature_set(wiphy, (((12 as i32)) as u32));
}

// source line 2852
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_config_sched_scan_plans_to_wiphy(mut wiphy: *mut wiphy, mut psoc: *mut wlan_objmgr_psoc) {
    if ucfg_scan_get_pno_scan_support(psoc) {
        wlan_scan_wiphy_set_max_sched_scans(wiphy, (((1 as i32)) as u8));
        (*(wiphy)).max_sched_scan_ssids = (((16 as i32)) as u8);
        (*(wiphy)).max_match_sets = (((16 as i32)) as u8);
        (*(wiphy)).max_sched_scan_ie_len = (((255 as i32)) as u16);
        (*(wiphy)).max_sched_scan_plans = (((2 as i32)) as u32);
        (*(wiphy)).max_sched_scan_plan_interval = ucfg_scan_get_max_sched_scan_plan_interval(psoc);
        (*(wiphy)).max_sched_scan_plan_iterations = ucfg_scan_get_max_sched_scan_plan_iterations(psoc);
    }
}

