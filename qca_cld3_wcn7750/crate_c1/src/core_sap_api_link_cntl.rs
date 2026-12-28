// ===========================================================================
// LAYER 1: Module Core Logic — sap_api_link_cntl
// Source: qcom/opensource/wlan/qcacld-3.0/core/sap/src/sap_api_link_cntl.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 92
#[inline(always)]
unsafe extern "C" fn sap_acs_cfg_is_chwidth_320mhz(mut width: u16) -> bool {
    return ((((width) as i32)) == ((7 as i32)));
}

// source line 104
unsafe extern "C" fn sap_acs_set_puncture_bitmap(mut sap_ctx: *mut sap_context, mut ch_params: *mut ch_params) {
    __qdf_trace_noop((((57 as i32)) as u32), ((b"ccfs0 %d ch_width %d, punct 0x%x\0".as_ptr()) as *const u8), (((*(ch_params)).center_freq_seg0) as i32), (*(ch_params)).ch_width, (((*(ch_params)).reg_punc_bitmap) as i32));
    (*((*(sap_ctx)).acs_cfg)).acs_puncture_bitmap = (*(ch_params)).reg_punc_bitmap;
}

// source line 132
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_config_acs_result(mut mac_handle: *mut opaque_mac_handle, mut sap_ctx: *mut sap_context, mut sec_ch_freq: u32) {
    let mut ch_params: ch_params = { let mut __init: ch_params = core::mem::zeroed();
__init.ch_width = (0 as u32);
__init };
    let mut mac_ctx: *mut mac_context = MAC_CONTEXT(mac_handle);
    let mut new_ch_width: u32 = 0 as u32;
    (ch_params).ch_width = (((*((*(sap_ctx)).acs_cfg)).ch_width) as u32);
    if sap_phymode_is_eht((*(sap_ctx)).phyMode) {
        wlan_reg_set_create_punc_bitmap((((&raw mut (ch_params))) as *mut ch_params), ((1 as i32)) != 0);
    }
    new_ch_width = wlan_sap_get_concurrent_bw((*(mac_ctx)).pdev, (*(mac_ctx)).psoc, (*((*(sap_ctx)).acs_cfg)).pri_ch_freq, (ch_params).ch_width);
    if (((ch_params).ch_width) != (new_ch_width)) {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"Width: %d -> %d\0".as_ptr()) as *const u8), (ch_params).ch_width, new_ch_width);
        (ch_params).ch_width = new_ch_width;
    }
    wlan_reg_set_channel_params_for_pwrmode((*(mac_ctx)).pdev, (*((*(sap_ctx)).acs_cfg)).pri_ch_freq, sec_ch_freq, (((&raw mut (ch_params))) as *mut ch_params), (0 as i32));
    (*((*(sap_ctx)).acs_cfg)).ch_width = (((ch_params).ch_width) as u16);
    if (((((((*((*(sap_ctx)).acs_cfg)).ch_width) as i32)) > ((1 as i32)))) || ((((wlan_reg_is_6ghz_chan_freq((((*((*(sap_ctx)).acs_cfg)).pri_ch_freq) as u16))) as i32)) != 0)) {
        (*((*(sap_ctx)).acs_cfg)).vht_seg0_center_ch_freq = (ch_params).mhz_freq_seg0;
    } else {
        (*((*(sap_ctx)).acs_cfg)).vht_seg0_center_ch_freq = (0 as u32);
    }
    if (((((((((*((*(sap_ctx)).acs_cfg)).ch_width) as i32)) == ((4 as i32)))) || ((((((*((*(sap_ctx)).acs_cfg)).ch_width) as i32)) == ((3 as i32)))))) || ((((sap_acs_cfg_is_chwidth_320mhz((*((*(sap_ctx)).acs_cfg)).ch_width)) as i32)) != 0)) {
        (*((*(sap_ctx)).acs_cfg)).vht_seg1_center_ch_freq = (ch_params).mhz_freq_seg1;
    } else {
        (*((*(sap_ctx)).acs_cfg)).vht_seg1_center_ch_freq = (0 as u32);
    }
    if (((((ch_params).sec_ch_offset) as i32)) == ((3 as i32))) {
        (*((*(sap_ctx)).acs_cfg)).ht_sec_ch_freq = (((*((*(sap_ctx)).acs_cfg)).pri_ch_freq).wrapping_sub((((20 as i32)) as u32)));
    } else {
        if (((((ch_params).sec_ch_offset) as i32)) == ((1 as i32))) {
            (*((*(sap_ctx)).acs_cfg)).ht_sec_ch_freq = (((*((*(sap_ctx)).acs_cfg)).pri_ch_freq).wrapping_add((((20 as i32)) as u32)));
        } else {
            (*((*(sap_ctx)).acs_cfg)).ht_sec_ch_freq = (0 as u32);
        }
    }
    sap_acs_set_puncture_bitmap(sap_ctx, (((&raw mut (ch_params))) as *mut ch_params));
}

// source line 193
unsafe extern "C" fn sap_hdd_signal_event_handler(mut ctx: *mut core::ffi::c_void) -> u32 {
    let mut sap_ctx: *mut sap_context = ((ctx) as *mut sap_context);
    let mut status: u32 = 0 as u32;
    if (!(!(sap_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sap context is not valid\0".as_ptr()) as *const u8), ((b"sap_hdd_signal_event_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = sap_signal_hdd_event(sap_ctx, (core::ptr::null_mut::<core::ffi::c_void>() as *mut csr_roam_info), (*(sap_ctx)).sap_state, (((*(sap_ctx)).sap_status) as *mut core::ffi::c_void));
    return status;
}

// source line 217
unsafe extern "C" fn acs_scan_done_status_str(mut status: u32) -> *const u8 {
    match ((status) as i128) {
        0 => '__kf_sw_1: {
            return ((b"Success\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"Failure\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"Abort\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"Found peer\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"Unknown\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 247
#[inline(always)]
unsafe extern "C" fn wlansap_send_acs_success_event(mut sap_ctx: *mut sap_context, mut scan_id: u32) {
}

// source line 254
unsafe extern "C" fn wlansap_calculate_chan_from_scan_result(mut mac_handle: *mut opaque_mac_handle, mut sap_ctx: *mut sap_context, mut scan_id: u32) -> u32 {
    let mut mac_ctx: *mut mac_context = MAC_CONTEXT(mac_handle);
    let mut list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut filter: *mut scan_filter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_filter);
    let mut oper_channel: u32 = (0 as u32);
    filter = ((__qdf_mem_malloc((728u64), ((b"wlansap_calculate_chan_from_scan_result\0".as_ptr()) as *const u8), (((263 as i32)) as u32))) as *mut scan_filter);
    if !(filter).is_null() {
        if (*(sap_ctx)).partial_acs_scan {
            (*(filter)).age_threshold = (((*((*(sap_ctx)).acs_cfg)).last_scan_ageout_time) as u64);
        } else {
            (*(filter)).age_threshold = ((qdf_get_time_of_the_day_ms()).wrapping_sub((*(sap_ctx)).acs_req_timestamp));
        }
    }
    list = wlan_scan_get_result((*(mac_ctx)).pdev, filter);
    if !(filter).is_null() {
        __qdf_mem_free(((filter) as *mut core::ffi::c_void));
    }
    if !(list).is_null() {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"num_entries %d\0".as_ptr()) as *const u8), qdf_list_size(list));
    }
    wlansap_send_acs_success_event(sap_ctx, scan_id);
    oper_channel = sap_select_channel(mac_handle, sap_ctx, list);
    wlan_scan_purge_results(list);
    return oper_channel;
}

// source line 291
unsafe extern "C" fn wlansap_filter_unsafe_ch(mut psoc: *mut wlan_objmgr_psoc, mut sap_ctx: *mut sap_context) {
    let mut i: u16 = 0 as u16;
    let mut num_safe_ch: u16 = (0 as u16);
    let mut freq: u32 = 0 as u32;
    let mut len: u32 = (0 as u32);
    let mut num_freq: u8 = (0 as u8);
    let mut info: *mut u8 = ((__qdf_mem_malloc((((150 as i32)) as u64), ((b"wlansap_filter_unsafe_ch\0".as_ptr()) as *const u8), (((301 as i32)) as u32))) as *mut u8);
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*((*(sap_ctx)).acs_cfg)).ch_list_count) as i32)))) { break '__kf_loop_1; }
            freq = (*((*((*(sap_ctx)).acs_cfg)).freq_list).wrapping_offset((i) as isize));
            if (!(policy_mgr_is_sap_freq_allowed(psoc, wlan_vdev_mlme_get_opmode((*(sap_ctx)).vdev), freq))) {
                if !(info).is_null() {
                    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((info).wrapping_offset((len) as isize), (((((((150 as i32)) as u32)).wrapping_sub(len))) as u64), ((b"%d \0".as_ptr()) as *const u8), freq)) as u32)); len = __nv; __nv };
                    { let __old = num_freq; let __nv = (__old).wrapping_add(1); num_freq = __nv; __old };
                    if ((len) >= ((((144 as i32)) as u32))) {
                        __qdf_trace_noop((((57 as i32)) as u32), ((b"Remove unsafe freq(%d): %s\0".as_ptr()) as *const u8), ((num_freq) as i32), info);
                        num_freq = (0 as u8);
                        len = (0 as u32);
                    }
                }
                continue '__kf_loop_1;
            }
            (*((*((*(sap_ctx)).acs_cfg)).freq_list).wrapping_offset(({ let __old = num_safe_ch; let __nv = (__old).wrapping_add(1); num_safe_ch = __nv; __old }) as isize)) = (*((*((*(sap_ctx)).acs_cfg)).freq_list).wrapping_offset((i) as isize));
        }
    }
    if (((len) != 0) && (!(info).is_null())) {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"Remove unsafe freq(%d): %s\0".as_ptr()) as *const u8), ((num_freq) as i32), info);
    }
    if !(info).is_null() {
        __qdf_mem_free(((info) as *mut core::ffi::c_void));
    }
    if ((((num_safe_ch) as i32)) != ((((*((*(sap_ctx)).acs_cfg)).ch_list_count) as i32))) {
        (*((*(sap_ctx)).acs_cfg)).ch_list_count = ((num_safe_ch) as u8);
    }
}

// source line 348
unsafe extern "C" fn wlan_sap_filter_non_preferred_channels(mut pdev: *mut wlan_objmgr_pdev, mut sap_ctx: *mut sap_context) {
    let mut i: u16 = 0 as u16;
    let mut num_ch: u16 = (0 as u16);
    let mut preferred_freq_found: bool = ((0 as i32)) != 0;
    let mut len: u32 = (0 as u32);
    let mut num_freq: u8 = (0 as u8);
    let mut info: *mut u8 = ((__qdf_mem_malloc((((150 as i32)) as u64), ((b"wlan_sap_filter_non_preferred_channels\0".as_ptr()) as *const u8), (((358 as i32)) as u32))) as *mut u8);
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*((*(sap_ctx)).acs_cfg)).ch_list_count) as i32)))) { break '__kf_loop_1; }
            if (((((((*((*((*(sap_ctx)).acs_cfg)).freq_list).wrapping_offset((i) as isize))) == ((((2467 as i32)) as u32)))) || ((((*((*((*(sap_ctx)).acs_cfg)).freq_list).wrapping_offset((i) as isize))) == ((((2472 as i32)) as u32)))))) || ((((*((*((*(sap_ctx)).acs_cfg)).freq_list).wrapping_offset((i) as isize))) == ((((2477 as i32)) as u32))))) {
                if !(info).is_null() {
                    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((info).wrapping_offset((len) as isize), (((((((150 as i32)) as u32)).wrapping_sub(len))) as u64), ((b"%d \0".as_ptr()) as *const u8), (*((*((*(sap_ctx)).acs_cfg)).freq_list).wrapping_offset((i) as isize)))) as u32)); len = __nv; __nv };
                    { let __old = num_freq; let __nv = (__old).wrapping_add(1); num_freq = __nv; __old };
                    if ((len) >= ((((144 as i32)) as u32))) {
                        __qdf_trace_noop((((57 as i32)) as u32), ((b"Remove non pref freq(%d): %s\0".as_ptr()) as *const u8), ((num_freq) as i32), info);
                        num_freq = (0 as u8);
                        len = (0 as u32);
                    }
                }
                continue '__kf_loop_1;
            }
            (*((*((*(sap_ctx)).acs_cfg)).freq_list).wrapping_offset(({ let __old = num_ch; let __nv = (__old).wrapping_add(1); num_ch = __nv; __old }) as isize)) = (*((*((*(sap_ctx)).acs_cfg)).freq_list).wrapping_offset((i) as isize));
            preferred_freq_found = ((1 as i32)) != 0;
        }
    }
    if (((len) != 0) && (!(info).is_null())) {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"Remove non pref freq(%d): %s\0".as_ptr()) as *const u8), ((num_freq) as i32), info);
    }
    if !(info).is_null() {
        __qdf_mem_free(((info) as *mut core::ffi::c_void));
    }
    if (!(preferred_freq_found)) {
        return;
    }
    (*((*(sap_ctx)).acs_cfg)).ch_list_count = ((num_ch) as u8);
}

// source line 393
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_pre_start_bss_acs_scan_callback(mut mac_handle: *mut opaque_mac_handle, mut sap_ctx: *mut sap_context, mut sessionid: u8, mut scanid: u32, mut scan_status: u32) -> u32 {
    let mut oper_channel: u32 = 0 as u32;
    let mut mac_ctx: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_close_session: {
        oper_channel = (0 as u32);
        mac_ctx = MAC_CONTEXT(mac_handle);
        host_log_acs_scan_done(acs_scan_done_status_str(scan_status), sessionid, scanid);
        if (*(sap_ctx)).optimize_acs_chan_selected {
            __qdf_trace_noop((((57 as i32)) as u32), ((b"SAP channel selected using first clean channel, ignore scan complete event\0".as_ptr()) as *const u8));
            return (0 as u32);
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_pdev((*(mac_ctx)).pdev, (*(sap_ctx)).vdev_id, (((44 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get vdev ref vdev_id:%d\0".as_ptr()) as *const u8), ((b"wlansap_pre_start_bss_acs_scan_callback\0".as_ptr()) as *const u8), (((*(sap_ctx)).vdev_id) as i32));
            break '__lbl_close_session;
        }
        wlansap_filter_unsafe_ch((*(mac_ctx)).psoc, sap_ctx);
        wlan_sap_filter_non_preferred_channels((*(mac_ctx)).pdev, sap_ctx);
        if (!(((*((*(sap_ctx)).acs_cfg)).ch_list_count) != 0)) {
            oper_channel = sap_select_default_oper_chan(mac_ctx, sap_ctx);
            (*(sap_ctx)).chan_freq = oper_channel;
            (*((*(sap_ctx)).acs_cfg)).pri_ch_freq = oper_channel;
            sap_config_acs_result(mac_handle, sap_ctx, (*((*(sap_ctx)).acs_cfg)).ht_sec_ch_freq);
            (*(sap_ctx)).sap_state = (((21 as i32)) as u32);
            (*(sap_ctx)).sap_status = (0 as u32);
            break '__lbl_close_session;
        }
        if (((0 as u32)) != (scan_status)) {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ACS scan failued (%d), choose default channel\0".as_ptr()) as *const u8), ((b"wlansap_pre_start_bss_acs_scan_callback\0".as_ptr()) as *const u8), scan_status);
            oper_channel = sap_select_default_oper_chan(mac_ctx, sap_ctx);
            wlansap_set_acs_ch_freq(mac_ctx, sap_ctx, oper_channel);
            (*((*(sap_ctx)).acs_cfg)).pri_ch_freq = oper_channel;
            sap_config_acs_result(mac_handle, sap_ctx, (*((*(sap_ctx)).acs_cfg)).ht_sec_ch_freq);
            (*(sap_ctx)).sap_state = (((21 as i32)) as u32);
            (*(sap_ctx)).sap_status = (0 as u32);
            break '__lbl_close_session;
        }
        __qdf_trace_noop((((57 as i32)) as u32), ((b"ACS scan completed\0".as_ptr()) as *const u8));
        if (((((policy_mgr_is_vdev_ll_lt_sap((*(mac_ctx)).psoc, (((*(sap_ctx)).vdev_id) as u32))) as i32)) != 0) && ((((*(sap_ctx)).fsm_state) == ((((2 as i32)) as u32))))) {
            oper_channel = wlan_ll_sap_get_valid_freq_for_csa((*(mac_ctx)).psoc, (*(sap_ctx)).vdev_id, (*(sap_ctx)).chan_freq, (0 as u32));
        } else {
            oper_channel = wlansap_calculate_chan_from_scan_result(mac_handle, sap_ctx, scanid);
        }
        if ((oper_channel) == ((0 as u32))) {
            qdf_trace_msg((((57 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: No suitable channel, so select default channel\0".as_ptr()) as *const u8), ((b"wlansap_pre_start_bss_acs_scan_callback\0".as_ptr()) as *const u8));
            oper_channel = sap_select_default_oper_chan(mac_ctx, sap_ctx);
        }
        wlansap_set_acs_ch_freq(mac_ctx, sap_ctx, oper_channel);
        (*((*(sap_ctx)).acs_cfg)).pri_ch_freq = oper_channel;
        sap_config_acs_result(mac_handle, sap_ctx, (*((*(sap_ctx)).acs_cfg)).ht_sec_ch_freq);
        (*(sap_ctx)).sap_state = (((21 as i32)) as u32);
        (*(sap_ctx)).sap_status = (0 as u32);
    } // label: close_session
    if !(vdev).is_null() {
        wlan_objmgr_vdev_release_ref(vdev, (((44 as i32)) as u32));
    }
    if !((*(sap_ctx)).freq_list).is_null() {
        __qdf_mem_free((((*(sap_ctx)).freq_list) as *mut core::ffi::c_void));
        (*(sap_ctx)).freq_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        (*(sap_ctx)).num_of_channel = (0 as u8);
    }
    sap_hdd_signal_event_handler(((sap_ctx) as *mut core::ffi::c_void));
    return (0 as u32);
    0 as u32
}

// source line 506
unsafe extern "C" fn wlansap_roam_process_ch_change_success(mut mac_ctx: *mut mac_context, mut sap_ctx: *mut sap_context, mut csr_roam_info: *mut csr_roam_info, mut ret_status: *mut u32) {
    let mut sap_event: sap_sm_event = core::mem::zeroed::<sap_sm_event>();
    let mut qdf_status: u32 = 0 as u32;
    let mut is_ch_dfs: bool = ((0 as i32)) != 0;
    let mut target_chan_freq: u32 = 0 as u32;
    let mut cac_state: u32 = (0 as u32);
    __qdf_trace_noop((((57 as i32)) as u32), ((b"sap_fsm: vdev %d: sapdfs: SAP CSA: freq %d state %d evt freq %d\0".as_ptr()) as *const u8), (((*(sap_ctx)).vdev_id) as i32), (((*(mac_ctx)).sap).SapDfsInfo).target_chan_freq, (*(sap_ctx)).fsm_state, (*((*(csr_roam_info)).channelChangeRespEvent)).new_op_freq);
    target_chan_freq = (((*(mac_ctx)).sap).SapDfsInfo).target_chan_freq;
    if (((((*(sap_ctx)).fsm_state) == ((0 as u32)))) || ((((*(sap_ctx)).fsm_state) == ((((3 as i32)) as u32))))) {
        qdf_trace_msg((((57 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: sap_fsm: vdev %d: sapdfs: state %d, not starting SAP after channel change\0".as_ptr()) as *const u8), ((b"wlansap_roam_process_ch_change_success\0".as_ptr()) as *const u8), (((*(sap_ctx)).vdev_id) as i32), (*(sap_ctx)).fsm_state);
        return;
    }
    if ((((*(sap_ctx)).ch_params).ch_width) == ((((3 as i32)) as u32))) {
        let mut ch_params: ch_params = { let mut __init: ch_params = core::mem::zeroed();
__init.ch_width = (0 as u32);
__init };
        wlan_reg_set_create_punc_bitmap((((&raw mut (ch_params))) as *mut ch_params), ((1 as i32)) != 0);
        (ch_params).ch_width = ((*(sap_ctx)).ch_params).ch_width;
        if ((wlan_reg_get_5g_bonded_channel_state_for_pwrmode((*(mac_ctx)).pdev, target_chan_freq, (((&raw mut (ch_params))) as *mut ch_params), (0 as i32))) == ((((2 as i32)) as u32))) {
            is_ch_dfs = ((1 as i32)) != 0;
        }
    } else {
        if ((((*(sap_ctx)).ch_params).ch_width) == ((((4 as i32)) as u32))) {
            if ((((wlan_reg_get_channel_state_for_pwrmode((*(mac_ctx)).pdev, target_chan_freq, (0 as i32))) == ((((2 as i32)) as u32)))) || (((wlan_reg_get_channel_state_for_pwrmode((*(mac_ctx)).pdev, ((*(sap_ctx)).ch_params).mhz_freq_seg1, (0 as i32))) == ((((2 as i32)) as u32))))) {
                is_ch_dfs = ((1 as i32)) != 0;
            }
        } else {
            if wlan_reg_is_dfs_for_freq((*(mac_ctx)).pdev, target_chan_freq) {
                is_ch_dfs = ((1 as i32)) != 0;
            }
        }
    }
    if wlan_reg_is_6ghz_chan_freq((((*(sap_ctx)).chan_freq) as u16)) {
        is_ch_dfs = ((0 as i32)) != 0;
    }
    (*(sap_ctx)).fsm_state = (((1 as i32)) as u32);
    __qdf_trace_noop((((57 as i32)) as u32), ((b"sap_fsm: vdev %d: => SAP_STARTING\0".as_ptr()) as *const u8), (((*(sap_ctx)).vdev_id) as i32));
    (*(sap_ctx)).chan_freq = target_chan_freq;
    if (((((is_ch_dfs) as i32)) != 0) && ((((wlan_pre_cac_complete_get((*(sap_ctx)).vdev)) as i32)) != 0)) {
        (*(sap_ctx)).sap_radar_found_status = (0 as u8);
        (sap_event).event = (((7 as i32)) as u32);
        (sap_event).params = ((csr_roam_info) as *mut core::ffi::c_void);
        (sap_event).u1 = (((18 as i32)) as u32);
        (sap_event).u2 = (((7 as i32)) as u32);
    } else {
        if is_ch_dfs {
            if sap_plus_sap_cac_skip(mac_ctx, sap_ctx, (*(sap_ctx)).chan_freq) {
                cac_state = (((1 as i32)) as u32);
            }
            if (((((((((0 as i32)) == ((((((*(mac_ctx)).sap).SapDfsInfo).ignore_cac) as i32)))) && (((cac_state) == ((0 as u32)))))) && ((!(wlan_is_dnw_in_progress((*(mac_ctx)).pdev, (*(sap_ctx)).vdev_id)))))) && ((((policy_mgr_get_dfs_master_dynamic_enabled((*(mac_ctx)).psoc, sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context)))) as i32)) != 0)) {
                (sap_event).event = (((13 as i32)) as u32);
                (sap_event).params = ((csr_roam_info) as *mut core::ffi::c_void);
                (sap_event).u1 = (0 as u32);
                (sap_event).u2 = (0 as u32);
            } else {
                (*(sap_ctx)).sap_radar_found_status = (0 as u8);
                (sap_event).event = (((7 as i32)) as u32);
                (sap_event).params = ((csr_roam_info) as *mut core::ffi::c_void);
                (sap_event).u1 = (((18 as i32)) as u32);
                (sap_event).u2 = (((7 as i32)) as u32);
            }
        } else {
            (*(sap_ctx)).sap_radar_found_status = (0 as u8);
            (sap_event).event = (((7 as i32)) as u32);
            (sap_event).params = ((csr_roam_info) as *mut core::ffi::c_void);
            (sap_event).u1 = (((18 as i32)) as u32);
            (sap_event).u2 = (((7 as i32)) as u32);
        }
    }
    qdf_status = sap_fsm(sap_ctx, (((&raw mut (sap_event))) as *mut sap_sm_event));
    if (!((((0 as u32)) == (qdf_status)))) {
        (*(ret_status)) = (((16 as i32)) as u32);
    }
}

// source line 627
unsafe extern "C" fn wlansap_roam_process_dfs_chansw_update(mut mac_handle: *mut opaque_mac_handle, mut sap_ctx: *mut sap_context, mut ret_status: *mut u32) {
    let mut intf: u8 = 0 as u8;
    let mut qdf_status: u32 = 0 as u32;
    let mut mac_ctx: *mut mac_context = MAC_CONTEXT(mac_handle);
    let mut dfs_beacon_start_req: u8 = (0 as u8);
    let mut sap_scc_dfs: bool = false;
    if ((*((*(mac_ctx)).mlme_cfg)).dfs_cfg).dfs_disable_channel_switch {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sapdfs: DFS channel switch disabled\0".as_ptr()) as *const u8), ((b"wlansap_roam_process_dfs_chansw_update\0".as_ptr()) as *const u8));
        dfs_beacon_start_req = (((1 as i32)) as u8);
        wlan_pre_cac_complete_set((*(sap_ctx)).vdev, ((0 as i32)) != 0);
        (*(ret_status)) = sme_roam_start_beacon_req(mac_handle, (*(sap_ctx)).bssid, dfs_beacon_start_req);
        return;
    }
    if (((*(sap_ctx)).fsm_state) != ((((2 as i32)) as u32))) {
        qdf_trace_msg((((57 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: eCSR_ROAM_RESULT_DFS_RADAR_FOUND_IND received in (%d) state\0".as_ptr()) as *const u8), ((b"wlansap_roam_process_dfs_chansw_update\0".as_ptr()) as *const u8), (*(sap_ctx)).fsm_state);
        return;
    }
    (*(sap_ctx)).is_chan_change_inprogress = ((1 as i32)) != 0;
    if ((((*(mac_ctx)).sap).SapDfsInfo).target_chan_freq) != 0 {
        if sap_phymode_is_eht((*(sap_ctx)).phyMode) {
            wlan_reg_set_create_punc_bitmap((((&raw mut (*(sap_ctx)).ch_params)) as *mut ch_params), ((1 as i32)) != 0);
        }
        wlan_reg_set_channel_params_for_pwrmode((*(mac_ctx)).pdev, (((*(mac_ctx)).sap).SapDfsInfo).target_chan_freq, (0 as u32), (((&raw mut (*(sap_ctx)).ch_params)) as *mut ch_params), (0 as i32));
    }
    sap_scc_dfs = sap_is_conc_sap_doing_scc_dfs(mac_handle, sap_ctx);
    if ((((((((((((sap_get_total_number_sap_intf(mac_handle)) as i32)) <= ((1 as i32)))) || ((((policy_mgr_is_current_hwmode_dbs((*(mac_ctx)).psoc)) as i32)) != 0))) || ((((policy_mgr_is_current_hwmode_sbs((*(mac_ctx)).psoc)) as i32)) != 0))) || ((((*(sap_ctx)).csa_reason) == ((((10 as i32)) as u32)))))) || ((!(sap_scc_dfs)))) {
        qdf_status = wlansap_channel_change_request(sap_ctx, (((*(mac_ctx)).sap).SapDfsInfo).target_chan_freq);
        if (!((((0 as u32)) == (qdf_status)))) {
            (*(ret_status)) = (((16 as i32)) as u32);
        }
        return;
    }
    (*(sap_ctx)).is_sap_ready_for_chnl_chng = ((1 as i32)) != 0;
    if (((0 as i32)) == (((is_concurrent_sap_ready_for_channel_change(mac_handle, sap_ctx)) as i32))) {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"sapdfs: sapctx[%pK] ready but not concurrent sap\0".as_ptr()) as *const u8), sap_ctx);
        (*(ret_status)) = (0 as u32);
        return;
    }
    {
        intf = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = intf; let __nv = (__old).wrapping_add(1); intf = __nv; __old }; }
            if !(((((intf) as i32)) < ((6 as i32)))) { break '__kf_loop_1; }
            let mut sap_context: *mut sap_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
            if (!((((((((((1 as i32)) as u32)) == (((*((((&raw mut ((*(mac_ctx)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sapPersona))) || ((((((3 as i32)) as u32)) == (((*((((&raw mut ((*(mac_ctx)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sapPersona))))) && (!(((*((((&raw mut ((*(mac_ctx)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sap_context).is_null())))) {
                continue '__kf_loop_1;
            }
            sap_context = ((((*((((&raw mut ((*(mac_ctx)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sap_context) as *mut sap_context);
            __qdf_trace_noop((((57 as i32)) as u32), ((b"sapdfs:issue chnl change for sapctx[%pK]\0".as_ptr()) as *const u8), sap_context);
            qdf_status = wlansap_channel_change_request(sap_context, (((*(mac_ctx)).sap).SapDfsInfo).target_chan_freq);
            if (!((((0 as u32)) == (qdf_status)))) {
                qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: post chnl chng req failed, sap[%pK]\0".as_ptr()) as *const u8), ((b"wlansap_roam_process_dfs_chansw_update\0".as_ptr()) as *const u8), sap_ctx);
                (*(ret_status)) = (((16 as i32)) as u32);
            } else {
                (*(sap_context)).is_sap_ready_for_chnl_chng = ((0 as i32)) != 0;
            }
        }
    }
    return;
}

// source line 784
unsafe extern "C" fn wlansap_roam_process_dfs_radar_found(mut mac_ctx: *mut mac_context, mut sap_ctx: *mut sap_context, mut ret_status: *mut u32) {
    let mut qdf_status: u32 = 0 as u32;
    let mut sap_event: sap_sm_event = core::mem::zeroed::<sap_sm_event>();
    if sap_is_dfs_cac_wait_state(sap_ctx) {
        if ((*((*(mac_ctx)).mlme_cfg)).dfs_cfg).dfs_disable_channel_switch {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sapdfs: DFS channel switch disabled\0".as_ptr()) as *const u8), ((b"wlansap_roam_process_dfs_radar_found\0".as_ptr()) as *const u8));
            return;
        }
        if (!(((*(sap_ctx)).sap_radar_found_status) != 0)) {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sapdfs: sap_radar_found_status is false\0".as_ptr()) as *const u8), ((b"wlansap_roam_process_dfs_radar_found\0".as_ptr()) as *const u8));
            return;
        }
        __qdf_trace_noop((((57 as i32)) as u32), ((b"sapdfs:Posting event eSAP_DFS_CHANNEL_CAC_RADAR_FOUND\0".as_ptr()) as *const u8));
        if (!((*(sap_ctx)).dfs_cac_offload)) {
            qdf_mc_timer_stop((((&raw mut (((*(mac_ctx)).sap).SapDfsInfo).sap_dfs_cac_timer)) as *mut qdf_mc_timer_s));
            qdf_mc_timer_destroy((((&raw mut (((*(mac_ctx)).sap).SapDfsInfo).sap_dfs_cac_timer)) as *mut qdf_mc_timer_s));
        }
        (((*(mac_ctx)).sap).SapDfsInfo).is_dfs_cac_timer_running = (0 as u8);
        qdf_status = sap_signal_hdd_event(sap_ctx, (core::ptr::null_mut::<core::ffi::c_void>() as *mut csr_roam_info), (((15 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        if (((0 as u32)) != (qdf_status)) {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send CAC end\0".as_ptr()) as *const u8), ((b"wlansap_roam_process_dfs_radar_found\0".as_ptr()) as *const u8));
        }
        (sap_event).event = (((14 as i32)) as u32);
        (sap_event).params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        (sap_event).u1 = (0 as u32);
        (sap_event).u2 = (0 as u32);
        qdf_status = sap_fsm(sap_ctx, (((&raw mut (sap_event))) as *mut sap_sm_event));
        if (!((((0 as u32)) == (qdf_status)))) {
            (*(ret_status)) = (((16 as i32)) as u32);
        }
        return;
    }
    if (((*(sap_ctx)).fsm_state) == ((((2 as i32)) as u32))) {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"sapdfs:Posting event eSAP_DFS_CHNL_SWITCH_ANNOUNCEMENT_START\0".as_ptr()) as *const u8));
        (sap_event).event = (((16 as i32)) as u32);
        (sap_event).params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        (sap_event).u1 = (0 as u32);
        (sap_event).u2 = (0 as u32);
        qdf_status = sap_fsm(sap_ctx, (((&raw mut (sap_event))) as *mut sap_sm_event));
        if (!((((0 as u32)) == (qdf_status)))) {
            (*(ret_status)) = (((16 as i32)) as u32);
        }
        return;
    }
    qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: eCSR_ROAM_RESULT_DFS_RADAR_FOUND_IND received in (%d) state\0".as_ptr()) as *const u8), ((b"wlansap_roam_process_dfs_radar_found\0".as_ptr()) as *const u8), (*(sap_ctx)).fsm_state);
    return;
}

// source line 874
unsafe extern "C" fn wlansap_roam_process_infra_assoc_ind(mut sap_ctx: *mut sap_context, mut roam_result: u32, mut csr_roam_info: *mut csr_roam_info, mut ret_status: *mut u32) {
    let mut qdf_status: u32 = 0 as u32;
    __qdf_trace_noop((((57 as i32)) as u32), ((b"CSR roam_result = eCSR_ROAM_RESULT_INFRA_ASSOCIATION_IND (%d)\0".as_ptr()) as *const u8), roam_result);
    (*(sap_ctx)).nStaWPARSnReqIeLength = (((*(csr_roam_info)).rsnIELen) as u32);
    if ((*(sap_ctx)).nStaWPARSnReqIeLength) != 0 {
        qdf_mem_copy((((((&raw mut (*(sap_ctx)).pStaWpaRsnReqIE)) as *mut u8)) as *mut core::ffi::c_void), (((*(csr_roam_info)).prsnIE) as *const core::ffi::c_void), (*(sap_ctx)).nStaWPARSnReqIeLength);
    }
    qdf_status = sap_is_peer_mac_allowed(sap_ctx, (((&raw mut ((*(csr_roam_info)).peerMac).bytes)) as *mut u8));
    if (((0 as u32)) == (qdf_status)) {
        qdf_status = sap_signal_hdd_event(sap_ctx, csr_roam_info, (((2 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        if (!((((0 as u32)) == (qdf_status)))) {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CSR roam_result = (%d) MAC (%pM) fail\0".as_ptr()) as *const u8), ((b"wlansap_roam_process_infra_assoc_ind\0".as_ptr()) as *const u8), roam_result, (((&raw mut ((*(csr_roam_info)).peerMac).bytes)) as *mut u8));
            (*(ret_status)) = (((16 as i32)) as u32);
        }
    } else {
        qdf_trace_msg((((57 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: CSR roam_result = (%d) MAC (%pM) not allowed\0".as_ptr()) as *const u8), ((b"wlansap_roam_process_infra_assoc_ind\0".as_ptr()) as *const u8), roam_result, (((&raw mut ((*(csr_roam_info)).peerMac).bytes)) as *mut u8));
        (*(ret_status)) = (((16 as i32)) as u32);
    }
    return;
}

// source line 910
unsafe extern "C" fn wlansap_update_vendor_acs_chan(mut mac_ctx: *mut mac_context, mut sap_ctx: *mut sap_context) {
    let mut intf: i32 = 0 as i32;
    if (!(!(mac_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"wlansap_update_vendor_acs_chan\0".as_ptr()) as *const u8));
        return;
    }
    (((*(mac_ctx)).sap).SapDfsInfo).target_chan_freq = wlan_reg_legacy_chan_to_freq((*(mac_ctx)).pdev, (*(sap_ctx)).dfs_vendor_channel);
    (((*(mac_ctx)).sap).SapDfsInfo).new_chanWidth = (((*(sap_ctx)).dfs_vendor_chan_bw) as u32);
    ((((*(mac_ctx)).sap).SapDfsInfo).new_ch_params).ch_width = (((*(sap_ctx)).dfs_vendor_chan_bw) as u32);
    if (((((*(mac_ctx)).sap).SapDfsInfo).target_chan_freq) != ((0 as u32))) {
        sap_cac_reset_notify(MAC_HANDLE(mac_ctx));
        return;
    }
    qdf_trace_msg((((57 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Failed to get channel from userspace\0".as_ptr()) as *const u8), ((b"wlansap_update_vendor_acs_chan\0".as_ptr()) as *const u8));
    {
        intf = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = intf; let __nv = (__old).wrapping_add(1); intf = __nv; __old }; }
            if !(((intf) < ((6 as i32)))) { break '__kf_loop_1; }
            let mut sap_context: *mut sap_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
            if (((((((((1 as i32)) as u32)) == (((*((((&raw mut ((*(mac_ctx)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sapPersona))) || ((((((3 as i32)) as u32)) == (((*((((&raw mut ((*(mac_ctx)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sapPersona))))) && (((((*((((&raw mut ((*(mac_ctx)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sap_context) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))))) {
                sap_context = ((((*((((&raw mut ((*(mac_ctx)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sap_context) as *mut sap_context);
                qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sapdfs: no available channel for sapctx[%pK], StopBss\0".as_ptr()) as *const u8), ((b"wlansap_update_vendor_acs_chan\0".as_ptr()) as *const u8), sap_context);
                wlansap_stop_bss(sap_context);
            }
        }
    }
}

// source line 966
unsafe extern "C" fn sap_check_and_process_forcescc_for_go_plus_go(mut cur_sap_ctx: *mut sap_context) {
    let mut sap_ctx: *mut sap_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
    let mut mac_ctx: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut i: u8 = 0 as u8;
    mac_ctx = sap_get_mac_context();
    if (!(!(mac_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"sap_check_and_process_forcescc_for_go_plus_go\0".as_ptr()) as *const u8));
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((6 as i32)))) { break '__kf_loop_1; }
            sap_ctx = ((((*((((&raw mut ((*(mac_ctx)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((i) as isize))).sap_context) as *mut sap_context);
            if ((((((!(sap_ctx).is_null()) && ((((((3 as i32)) as u32)) == (((*((((&raw mut ((*(mac_ctx)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((i) as isize))).sapPersona))))) && (((((*(sap_ctx)).is_forcescc_restart_required) as i32)) != 0))) && (((((sap_context::__fld_get_sessionId(((cur_sap_ctx) as *const sap_context))) as i32)) != (((sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context))) as i32))))) {
                __qdf_trace_noop((((57 as i32)) as u32), ((b"update chan_freq %d of sessionId %d with chan_freq %d\0".as_ptr()) as *const u8), (*(sap_ctx)).chan_freq, ((sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context))) as i32), (*(cur_sap_ctx)).chan_freq);
                policy_mgr_process_forcescc_for_go((*(mac_ctx)).psoc, sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context)), (*(cur_sap_ctx)).chan_freq, ((*(cur_sap_ctx)).ch_params).ch_width, (((3 as i32)) as u32));
                (*(sap_ctx)).is_forcescc_restart_required = ((0 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
}

// source line 1007
unsafe extern "C" fn sap_check_and_process_go_force_scc(mut sap_ctx: *mut sap_context) {
    let mut mac_ctx: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut con_freq: u32 = 0 as u32;
    let mut ch_width: u32 = 0 as u32;
    let mut existing_vdev_mode: u32 = (((8 as i32)) as u32);
    mac_ctx = sap_get_mac_context();
    if (!(!(mac_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"sap_check_and_process_go_force_scc\0".as_ptr()) as *const u8));
        return;
    }
    if ((((((((*((*(sap_ctx)).vdev)).vdev_mlme).vdev_opmode) == ((((3 as i32)) as u32)))) && (((((wlan_vdev_get_peer_count((*(sap_ctx)).vdev)) as i32)) == ((2 as i32)))))) && (((policy_mgr_mode_specific_connection_count((*(mac_ctx)).psoc, (((3 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) > ((((1 as i32)) as u32))))) {
        sap_check_and_process_forcescc_for_go_plus_go(sap_ctx);
        return;
    }
    policy_mgr_fetch_existing_con_info((*(mac_ctx)).psoc, sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context)), (*(sap_ctx)).chan_freq, (((&raw mut (existing_vdev_mode))) as *mut u32), (((&raw mut (con_freq))) as *mut u32), (((&raw mut (ch_width))) as *mut u32));
    if ((((((((((((*((*(sap_ctx)).vdev)).vdev_mlme).vdev_opmode) == ((((3 as i32)) as u32)))) && ((((policy_mgr_go_scc_enforced((*(mac_ctx)).psoc)) as i32)) != 0))) && ((!(policy_mgr_is_go_scc_strict((*(mac_ctx)).psoc)))))) && (((((wlan_vdev_get_peer_count((*(sap_ctx)).vdev)) as i32)) == ((2 as i32)))))) && (((((existing_vdev_mode) == ((((2 as i32)) as u32)))) || (((existing_vdev_mode) == ((0 as u32))))))) {
        policy_mgr_process_forcescc_for_go((*(mac_ctx)).psoc, sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context)), con_freq, ch_width, existing_vdev_mode);
    }
}

// source line 1061
unsafe extern "C" fn sap_is_csa_restart_state(mut psoc: *mut wlan_objmgr_psoc, mut sap_ctx: *mut sap_context) -> bool {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    if (((!(!(psoc).is_null()))) || ((!(!(sap_ctx).is_null())))) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid params\0".as_ptr()) as *const u8), ((b"sap_is_csa_restart_state\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context)), (((14 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL for vdev_id: %u\0".as_ptr()) as *const u8), ((b"sap_is_csa_restart_state\0".as_ptr()) as *const u8), ((sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context))) as i32));
        return ((0 as i32)) != 0;
    }
    status = wlan_vdev_mlme_is_csa_restart(vdev);
    wlan_objmgr_vdev_release_ref(vdev, (((14 as i32)) as u32));
    return (((0 as u32)) == (status));
}

// source line 1087
unsafe extern "C" fn wlan_sap_pre_cac_radar_ind(mut sap_ctx: *mut sap_context, mut mac_ctx: *mut mac_context) {
    let mut dfs_timer: *mut qdf_mc_timer_s = (((&raw mut (((*(mac_ctx)).sap).SapDfsInfo).sap_dfs_cac_timer)) as *mut qdf_mc_timer_s);
    __qdf_trace_noop((((57 as i32)) as u32), ((b"sapdfs: Radar detect on pre cac:%d\0".as_ptr()) as *const u8), ((sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context))) as i32));
    if (!((*(sap_ctx)).dfs_cac_offload)) {
        qdf_mc_timer_stop(dfs_timer);
        qdf_mc_timer_destroy(dfs_timer);
    }
    (((*(mac_ctx)).sap).SapDfsInfo).is_dfs_cac_timer_running = (0 as u8);
    wlan_pre_cac_handle_radar_ind((*(sap_ctx)).vdev);
}

// source line 1109
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_roam_callback(mut ctx: *mut core::ffi::c_void, mut csr_roam_info: *mut csr_roam_info, mut roam_status: u32, mut roam_result: u32) -> u32 {
    let mut sap_ctx: *mut sap_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
    let mut sap_event: sap_sm_event = core::mem::zeroed::<sap_sm_event>();
    let mut qdf_status: u32 = 0 as u32;
    let mut qdf_ret_status: u32 = 0 as u32;
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    let mut mac_ctx: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut intf: u8 = 0 as u8;
    let mut is_csa_needed: bool = false;
    let mut chan_freq: u32 = 0 as u32;
    let mut csa_complete_ev_data: if_mgr_event_data = core::mem::zeroed::<if_mgr_event_data>();
    let mut sap_context: *mut sap_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
    '__lbl_EXIT: {
        sap_ctx = ((ctx) as *mut sap_context);
        qdf_status = (0 as u32);
        qdf_ret_status = (0 as u32);
        chan_freq = (0 as u32);
        if (((0 as u32)) != (wlansap_context_get(sap_ctx))) {
            return (((16 as i32)) as u32);
        }
        mac_ctx = sap_get_mac_context();
        if (!(!(mac_ctx).is_null())) {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"wlansap_roam_callback\0".as_ptr()) as *const u8));
            wlansap_context_put(sap_ctx);
            return (((2 as i32)) as u32);
        }
        __qdf_trace_noop((((57 as i32)) as u32), ((b"vdev %d status %s(%d) result %s(%d)\0".as_ptr()) as *const u8), (((*(sap_ctx)).vdev_id) as i32), get_e_roam_cmd_status_str(roam_status), roam_status, get_e_csr_roam_result_str(roam_result), roam_result);
        mac_handle = MAC_HANDLE(mac_ctx);
        match ((roam_status) as i128) {
            18 => '__kf_sw_1: {
                if ((roam_result) == ((((8 as i32)) as u32))) {
                    (sap_event).event = (((10 as i32)) as u32);
                    (sap_event).params = ((csr_roam_info) as *mut core::ffi::c_void);
                    (sap_event).u1 = roam_status;
                    (sap_event).u2 = roam_result;
                    qdf_status = sap_fsm(sap_ctx, (((&raw mut (sap_event))) as *mut sap_sm_event));
                    if (!((((0 as u32)) == (qdf_status)))) {
                        qdf_ret_status = (((16 as i32)) as u32);
                    }
                }
                break '__kf_sw_1;
            },
            12 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            14 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            17 => '__kf_sw_1: {
                if ((roam_result) == ((((1 as i32)) as u32))) {
                    sap_signal_hdd_event(sap_ctx, csr_roam_info, (((6 as i32)) as u32), (((1 as i32)) as *mut core::ffi::c_void));
                }
                break '__kf_sw_1;
            },
            19 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            31 => '__kf_sw_1: {
                sap_signal_hdd_event(sap_ctx, csr_roam_info, (((9 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                break '__kf_sw_1;
            },
            32 => '__kf_sw_1: {
                sap_signal_hdd_event(sap_ctx, csr_roam_info, (((10 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                break '__kf_sw_1;
            },
            47 => '__kf_sw_1: {
                wlansap_update_vendor_acs_chan(mac_ctx, sap_ctx);
                break '__kf_sw_1;
            },
            38 => '__kf_sw_1: {
                __qdf_trace_noop((((57 as i32)) as u32), ((b"Rcvd Radar Indication on sap ch freq %d, session %d\0".as_ptr()) as *const u8), (*(sap_ctx)).chan_freq, ((sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context))) as i32));
                if (!(policy_mgr_get_dfs_master_dynamic_enabled((*(mac_ctx)).psoc, sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context))))) {
                    __qdf_trace_noop((((57 as i32)) as u32), ((b"Ignore the Radar indication\0".as_ptr()) as *const u8));
                    break '__lbl_EXIT;
                }
                if (((((*(sap_ctx)).fsm_state) != ((((2 as i32)) as u32)))) && ((!(sap_is_dfs_cac_wait_state(sap_ctx))))) {
                    __qdf_trace_noop((((57 as i32)) as u32), ((b"Ignore Radar event in sap state %d cac wait state %d\0".as_ptr()) as *const u8), (*(sap_ctx)).fsm_state, ((sap_is_dfs_cac_wait_state(sap_ctx)) as i32));
                    break '__lbl_EXIT;
                }
                if (((((*(sap_ctx)).fsm_state) == ((((2 as i32)) as u32)))) && ((((sap_is_csa_restart_state((*(mac_ctx)).psoc, sap_ctx)) as i32)) != 0)) {
                    __qdf_trace_noop((((57 as i32)) as u32), ((b"Ignore Radar event in csa restart state\0".as_ptr()) as *const u8));
                    break '__lbl_EXIT;
                }
                if (!(sap_chan_bond_dfs_sub_chan(sap_ctx, (*(sap_ctx)).chan_freq, (((11 as i32)) as u32)))) {
                    __qdf_trace_noop((((57 as i32)) as u32), ((b"Ignore Radar event for sap ch freq: %d\0".as_ptr()) as *const u8), (*(sap_ctx)).chan_freq);
                    break '__lbl_EXIT;
                }
                if wlan_pre_cac_get_status((*(mac_ctx)).psoc) {
                    wlan_sap_pre_cac_radar_ind(sap_ctx, mac_ctx);
                    break '__kf_sw_1;
                }
                is_csa_needed = sap_is_chan_change_needed_for_radar(sap_ctx, (((&raw mut (chan_freq))) as *mut u32));
                if (((!(is_csa_needed))) && ((!((chan_freq) != 0)))) {
                    (((*(mac_ctx)).sap).SapDfsInfo).target_chan_freq = (0 as u32);
                    break '__kf_sw_1;
                } else {
                    if (((!(is_csa_needed))) && ((chan_freq) != 0)) {
                        (((*(mac_ctx)).sap).SapDfsInfo).target_chan_freq = chan_freq;
                        (*(sap_ctx)).sap_radar_found_status = (((1 as i32)) as u8);
                        break '__kf_sw_1;
                    } else {
                        (((*(mac_ctx)).sap).SapDfsInfo).target_chan_freq = sap_indicate_radar(sap_ctx);
                    }
                }
                __qdf_trace_noop((((57 as i32)) as u32), ((b"sapdfs: Indicate eSAP_DFS_RADAR_DETECT to HDD\0".as_ptr()) as *const u8));
                sap_signal_hdd_event(sap_ctx, (core::ptr::null_mut::<core::ffi::c_void>() as *mut csr_roam_info), (((17 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                if (((0 as u32)) < ((((*(mac_ctx)).sap).SapDfsInfo).user_provided_target_chan_freq)) {
                    (((*(mac_ctx)).sap).SapDfsInfo).target_chan_freq = (((*(mac_ctx)).sap).SapDfsInfo).user_provided_target_chan_freq;
                    (((*(mac_ctx)).sap).SapDfsInfo).user_provided_target_chan_freq = (0 as u32);
                }
                if ((((((*(sap_ctx)).vendor_acs_dfs_lte_enabled) as i32)) != 0) && ((!(((((*(mac_ctx)).sap).SapDfsInfo).target_chan_freq) != 0)))) {
                    break '__lbl_EXIT;
                }
                if (((((*(mac_ctx)).sap).SapDfsInfo).target_chan_freq) != ((0 as u32))) {
                    sap_cac_reset_notify(mac_handle);
                    break '__kf_sw_1;
                }
                {
                    intf = (0 as u8);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = intf; let __nv = (__old).wrapping_add(1); intf = __nv; __old }; }
                        if !(((((intf) as i32)) < ((6 as i32)))) { break '__kf_loop_2; }
                        if (((((((((1 as i32)) as u32)) == (((*((((&raw mut ((*(mac_ctx)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sapPersona))) || ((((((3 as i32)) as u32)) == (((*((((&raw mut ((*(mac_ctx)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sapPersona))))) && (((((*((((&raw mut ((*(mac_ctx)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sap_context) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))))) {
                            sap_context = ((((*((((&raw mut ((*(mac_ctx)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sap_context) as *mut sap_context);
                            if (!(wlan_reg_is_passive_or_disable_for_pwrmode((*(mac_ctx)).pdev, (*(sap_context)).chan_freq, (0 as i32)))) {
                                continue '__kf_loop_2;
                            }
                            __qdf_trace_noop((((57 as i32)) as u32), ((b"Vdev %d no channel available , stop bss\0".as_ptr()) as *const u8), ((sap_context::__fld_get_sessionId(((sap_context) as *const sap_context))) as i32));
                            sap_signal_hdd_event(sap_context, (core::ptr::null_mut::<core::ffi::c_void>() as *mut csr_roam_info), (((19 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                        }
                    }
                }
                break '__kf_sw_1;
            },
            40 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            39 => '__kf_sw_1: {
                (csa_complete_ev_data).data = (((((&raw mut (*(sap_ctx)).csa_reason)) as *mut u32)) as *mut core::ffi::c_void);
                ucfg_if_mgr_deliver_event((*(sap_ctx)).vdev, (((18 as i32)) as u32), (((&raw mut (csa_complete_ev_data))) as *mut if_mgr_event_data));
                break '__kf_sw_1;
            },
            48 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            41 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            50 => '__kf_sw_1: {
                wlansap_process_chan_info_event(sap_ctx, csr_roam_info);
                break '__kf_sw_1;
            },
            51 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                break '__kf_sw_1;
            },
        }
        match ((roam_result) as i128) {
            10 => '__kf_sw_3: {
                if !(csr_roam_info).is_null() {
                    wlansap_roam_process_infra_assoc_ind(sap_ctx, roam_result, csr_roam_info, (((&raw mut (qdf_ret_status))) as *mut u32));
                }
                break '__kf_sw_3;
            },
            11 => '__kf_sw_3: {
                if (!(!(csr_roam_info).is_null())) {
                    qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: csr_roam_info is NULL\0".as_ptr()) as *const u8), ((b"wlansap_roam_callback\0".as_ptr()) as *const u8));
                    qdf_ret_status = (((29 as i32)) as u32);
                    break '__kf_sw_3;
                }
                (*(sap_ctx)).nStaWPARSnReqIeLength = (((*(csr_roam_info)).rsnIELen) as u32);
                if ((*(sap_ctx)).nStaWPARSnReqIeLength) != 0 {
                    qdf_mem_copy((((((&raw mut (*(sap_ctx)).pStaWpaRsnReqIE)) as *mut u8)) as *mut core::ffi::c_void), (((*(csr_roam_info)).prsnIE) as *const core::ffi::c_void), (*(sap_ctx)).nStaWPARSnReqIeLength);
                }
                qdf_status = sap_signal_hdd_event(sap_ctx, csr_roam_info, (((3 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                if (!((((0 as u32)) == (qdf_status)))) {
                    qdf_ret_status = (((16 as i32)) as u32);
                }
                break '__kf_sw_3;
            },
            3 => '__kf_sw_3: {
                qdf_status = sap_signal_hdd_event(sap_ctx, csr_roam_info, (((5 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                if (!((((0 as u32)) == (qdf_status)))) {
                    qdf_ret_status = (((16 as i32)) as u32);
                }
                break '__kf_sw_3;
            },
            5 => '__kf_sw_3: {
                qdf_status = sap_signal_hdd_event(sap_ctx, csr_roam_info, (((7 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                if (!((((0 as u32)) == (qdf_status)))) {
                    qdf_ret_status = (((16 as i32)) as u32);
                }
                break '__kf_sw_3;
            },
            4 => '__kf_sw_3: {
                qdf_status = sap_signal_hdd_event(sap_ctx, csr_roam_info, (((7 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                if (!((((0 as u32)) == (qdf_status)))) {
                    qdf_ret_status = (((16 as i32)) as u32);
                }
                break '__kf_sw_3;
            },
            6 => '__kf_sw_3: {
                sap_signal_hdd_event(sap_ctx, csr_roam_info, (((6 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                if (!((((0 as u32)) == (qdf_status)))) {
                    qdf_ret_status = (((16 as i32)) as u32);
                }
                break '__kf_sw_3;
            },
            7 => '__kf_sw_3: {
                if (!(!(csr_roam_info).is_null())) {
                    qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: csr_roam_info is NULL\0".as_ptr()) as *const u8), ((b"wlansap_roam_callback\0".as_ptr()) as *const u8));
                    qdf_ret_status = (((29 as i32)) as u32);
                    break '__kf_sw_3;
                }
                (sap_event).event = (((7 as i32)) as u32);
                (sap_event).params = ((csr_roam_info) as *mut core::ffi::c_void);
                (*(sap_ctx)).sap_sta_id = (*(csr_roam_info)).staId;
                (sap_event).u1 = roam_status;
                (sap_event).u2 = roam_result;
                qdf_status = sap_fsm(sap_ctx, (((&raw mut (sap_event))) as *mut sap_sm_event));
                if (!((((0 as u32)) == (qdf_status)))) {
                    qdf_ret_status = (((16 as i32)) as u32);
                }
                break '__kf_sw_3;
            },
            9 => '__kf_sw_3: {
                (sap_event).event = (((6 as i32)) as u32);
                (sap_event).params = ((csr_roam_info) as *mut core::ffi::c_void);
                (sap_event).u1 = roam_status;
                (sap_event).u2 = roam_result;
                qdf_status = sap_fsm(sap_ctx, (((&raw mut (sap_event))) as *mut sap_sm_event));
                if (!((((0 as u32)) == (qdf_status)))) {
                    qdf_ret_status = (((16 as i32)) as u32);
                }
                break '__kf_sw_3;
            },
            12 => '__kf_sw_3: {
                qdf_status = sap_signal_hdd_event(sap_ctx, csr_roam_info, (((8 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                if (!((((0 as u32)) == (qdf_status)))) {
                    qdf_ret_status = (((16 as i32)) as u32);
                }
                break '__kf_sw_3;
            },
            2 => '__kf_sw_3: {
                sap_signal_hdd_event(sap_ctx, csr_roam_info, (((5 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                break '__kf_sw_3;
            },
            0 => '__kf_sw_3: {
                if ((roam_status) == ((((17 as i32)) as u32))) {
                    sap_signal_hdd_event(sap_ctx, csr_roam_info, (((6 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                    sap_check_and_process_go_force_scc(sap_ctx);
                }
                break '__kf_sw_3;
            },
            13 => '__kf_sw_3: {
                qdf_status = sap_signal_hdd_event(sap_ctx, csr_roam_info, (((12 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                if (!((((0 as u32)) == (qdf_status)))) {
                    qdf_ret_status = (((16 as i32)) as u32);
                }
                break '__kf_sw_3;
            },
            14 => '__kf_sw_3: {
                if (!(policy_mgr_get_dfs_master_dynamic_enabled((*(mac_ctx)).psoc, sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context))))) {
                    break '__kf_sw_3;
                }
                wlansap_roam_process_dfs_radar_found(mac_ctx, sap_ctx, (((&raw mut (qdf_ret_status))) as *mut u32));
                break '__kf_sw_3;
            },
            17 => '__kf_sw_3: {
                qdf_ret_status = wlansap_dfs_send_csa_ie_request(sap_ctx);
                if (!((((0 as u32)) == (qdf_ret_status)))) {
                    __qdf_trace_noop((((57 as i32)) as u32), ((b"CSR roam_result = eCSR_ROAM_RESULT_CSA_RESTART_RSP %d\0".as_ptr()) as *const u8), roam_result);
                }
                break '__kf_sw_3;
            },
            18 => '__kf_sw_3: {
                wlansap_roam_process_dfs_chansw_update(mac_handle, sap_ctx, (((&raw mut (qdf_ret_status))) as *mut u32));
                break '__kf_sw_3;
            },
            22 => '__kf_sw_3: {
                sap_dfs_cac_timer_callback(((mac_handle) as *mut core::ffi::c_void));
                break '__kf_sw_3;
            },
            15 => '__kf_sw_3: {
                wlansap_roam_process_ch_change_success(mac_ctx, sap_ctx, csr_roam_info, (((&raw mut (qdf_ret_status))) as *mut u32));
                if (((0 as u32)) != (qdf_ret_status)) {
                    qdf_ret_status = sap_signal_hdd_event(sap_ctx, csr_roam_info, (((24 as i32)) as u32), (((1 as i32)) as *mut core::ffi::c_void));
                } else {
                    qdf_ret_status = sap_signal_hdd_event(sap_ctx, csr_roam_info, (((24 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                }
                break '__kf_sw_3;
            },
            16 => '__kf_sw_3: {
                qdf_ret_status = sap_signal_hdd_event(sap_ctx, csr_roam_info, (((24 as i32)) as u32), (((1 as i32)) as *mut core::ffi::c_void));
                break '__kf_sw_3;
            },
            19 => '__kf_sw_3: {
                qdf_status = sap_signal_hdd_event(sap_ctx, csr_roam_info, (((22 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                if (!((((0 as u32)) == (qdf_status)))) {
                    qdf_ret_status = (((16 as i32)) as u32);
                }
                break '__kf_sw_3;
            },
            23 => '__kf_sw_3: {
                qdf_ret_status = sap_signal_hdd_event(sap_ctx, csr_roam_info, (((25 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                break '__kf_sw_3;
            },
            _ => '__kf_sw_3: {
                qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: result %s(%d) not handled\0".as_ptr()) as *const u8), ((b"wlansap_roam_callback\0".as_ptr()) as *const u8), get_e_csr_roam_result_str(roam_result), roam_result);
                break '__kf_sw_3;
            },
        }
    } // label: EXIT
    wlansap_context_put(sap_ctx);
    return qdf_ret_status;
    0 as u32
}

// source line 1514
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_scan_event_callback(mut vdev: *mut wlan_objmgr_vdev, mut event: *mut scan_event, mut arg: *mut core::ffi::c_void) {
    let mut scan_id: u32 = 0 as u32;
    let mut session_id: u8 = 0 as u8;
    let mut success: bool = ((0 as i32)) != 0;
    let mut scan_status: u32 = (((1 as i32)) as u32);
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    let mut status: u32 = wlan_objmgr_vdev_try_get_ref(vdev, (((44 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Hotspot fail, vdev ref get error\0".as_ptr()) as *const u8), ((b"sap_scan_event_callback\0".as_ptr()) as *const u8));
        return;
    }
    wlan_objmgr_vdev_release_ref(vdev, (((44 as i32)) as u32));
    session_id = wlan_vdev_get_id(vdev);
    scan_id = (*(event)).scan_id;
    mac_handle = ((__cds_get_context((((52 as i32)) as u32), ((b"sap_scan_event_callback\0".as_ptr()) as *const u8))) as *mut opaque_mac_handle);
    if (!(!(mac_handle).is_null())) {
        return;
    }
    qdf_mtrace((((21 as i32)) as u32), (((57 as i32)) as u32), (((*(event)).r#type) as u16), (((*(event)).vdev_id) as u8), (*(event)).scan_id);
    if (!(util_is_scan_completed(event, (((&raw mut (success))) as *mut bool)))) {
        return;
    }
    if success {
        scan_status = (0 as u32);
    }
    wlansap_pre_start_bss_acs_scan_callback(mac_handle, ((arg) as *mut sap_context), session_id, scan_id, scan_status);
}

// source line 1570
unsafe extern "C" fn sap_mark_freq_as_clean(mut clean_channel_array: *mut bool, mut freq: u32) {
    let mut ch_index: u32 = wlan_reg_get_chan_enum_for_freq(freq);
    if ((ch_index) >= ((((102 as i32)) as u32))) {
        return;
    }
    (*(clean_channel_array).wrapping_offset((ch_index) as isize)) = ((1 as i32)) != 0;
}

// source line 1591
unsafe extern "C" fn sap_is_prev_n_freqs_free(mut clean_channel_array: *mut bool, mut curr_index: u32, mut prev_n_freq_count: u32, mut range: *const bonded_channel_freq) -> bool {
    let mut index: u32 = 0 as u32;
    let mut min_index: u32 = wlan_reg_get_chan_enum_for_freq((((*(range)).start_freq) as u32));
    let mut max_index: u32 = wlan_reg_get_chan_enum_for_freq((((*(range)).end_freq) as u32));
    if ((((max_index) >= ((((102 as i32)) as u32)))) || (((min_index) >= ((((102 as i32)) as u32))))) {
        return ((0 as i32)) != 0;
    }
    if ((((curr_index) > (max_index))) || (((curr_index) < (min_index)))) {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"invalid chan index %d\0".as_ptr()) as *const u8), curr_index);
        return ((0 as i32)) != 0;
    }
    {
        index = min_index;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
            if !(((((index) > ((0 as u32)))) && (((index) <= (max_index))))) { break '__kf_loop_1; }
            if (!((*(clean_channel_array).wrapping_offset((index) as isize)))) {
                __qdf_trace_noop((((57 as i32)) as u32), ((b"chan_index %d not free\0".as_ptr()) as *const u8), index);
                return ((0 as i32)) != 0;
            }
        }
    }
    if ((((index).wrapping_sub(min_index))) < (prev_n_freq_count)) {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"previous %d are not validated\0".as_ptr()) as *const u8), prev_n_freq_count);
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 1634
unsafe extern "C" fn is_freq_allowed_for_sap(mut pdev: *mut wlan_objmgr_pdev, mut sap_ctx: *mut sap_context, mut freq: u32) -> bool {
    let mut min_bw: u16 = (0 as u16);
    let mut max_bw: u16 = (0 as u16);
    let mut curr_bw: u16 = 0 as u16;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = 0 as u32;
    let mut clean_channel_array: *mut bool = (((&raw mut (*(sap_ctx)).clean_channel_array)) as *mut bool);
    let mut ch_width: u32 = (((*((*(sap_ctx)).acs_cfg)).ch_width) as u32);
    let mut vdev: *mut wlan_objmgr_vdev = (*(sap_ctx)).vdev;
    let mut range: *const bonded_channel_freq = (core::ptr::null_mut::<core::ffi::c_void>() as *const bonded_channel_freq);
    let mut curr_index: u32 = wlan_reg_get_chan_enum_for_freq(freq);
    if ((curr_index) >= ((((102 as i32)) as u32))) {
        return ((0 as i32)) != 0;
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid psoc\0".as_ptr()) as *const u8), ((b"is_freq_allowed_for_sap\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if ((((wlan_mlme_get_ap_policy(vdev)) == ((0 as u32)))) && ((!((*((*(sap_ctx)).acs_cfg)).is_early_terminate_enabled)))) {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"low latency sap is not present\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if policy_mgr_2_freq_always_on_same_mac(psoc, wlan_reg_min_24ghz_chan_freq(), freq) {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"frequency can be shared by 2G MAC\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    status = wlan_reg_get_min_max_bw_for_chan_index(pdev, curr_index, (((&raw mut (min_bw))) as *mut u16), (((&raw mut (max_bw))) as *mut u16));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get bw for curr channel failed\0".as_ptr()) as *const u8), ((b"is_freq_allowed_for_sap\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    curr_bw = wlan_reg_get_bw_value(ch_width);
    if ((((((curr_bw) as i32)) < (((min_bw) as i32)))) || (((((curr_bw) as i32)) > (((max_bw) as i32))))) {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"frequency doesn't support configured bw\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    range = wlan_reg_get_bonded_chan_entry(freq, ch_width, (0 as u32));
    if (!(!(range).is_null())) {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"Invalid freq range for freq: %d and ch_width: %d\0".as_ptr()) as *const u8), freq, ch_width);
        return ((0 as i32)) != 0;
    }
    __qdf_trace_noop((((57 as i32)) as u32), ((b"freq range for bw %d is %d-%d\0".as_ptr()) as *const u8), ch_width, (((*(range)).start_freq) as i32), (((*(range)).end_freq) as i32));
    match ((ch_width) as i128) {
        1 => '__kf_sw_1: {
            return sap_is_prev_n_freqs_free(clean_channel_array, curr_index, (((2 as i32)) as u32), range);
        },
        2 => '__kf_sw_1: {
            return sap_is_prev_n_freqs_free(clean_channel_array, curr_index, (((4 as i32)) as u32), range);
        },
        3 => '__kf_sw_1: {
            return sap_is_prev_n_freqs_free(clean_channel_array, curr_index, (((8 as i32)) as u32), range);
        },
        7 => '__kf_sw_1: {
            return sap_is_prev_n_freqs_free(clean_channel_array, curr_index, (((16 as i32)) as u32), range);
        },
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
    }
    return ((0 as i32)) != 0;
}

// source line 1718
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_process_chan_info_event(mut sap_ctx: *mut sap_context, mut roam_info: *mut csr_roam_info) {
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut filter: *mut scan_filter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_filter);
    let mut list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut state: u32 = 0 as u32;
    '__lbl_exit: {
        list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
        mac = sap_get_mac_context();
        if (!(!(mac).is_null())) {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"wlansap_process_chan_info_event\0".as_ptr()) as *const u8));
            return;
        }
        if (!(hdd_sap_is_acs_in_progress((*(sap_ctx)).vdev))) {
            return;
        }
        if (((0 as u32)) != ((*(sap_ctx)).fsm_state)) {
            return;
        }
        if (((((wlan_reg_is_24ghz_ch_freq((*(roam_info)).chan_info_freq)) as i32)) != 0) && ((!((*((*(sap_ctx)).acs_cfg)).is_early_terminate_enabled)))) {
            return;
        }
        state = wlan_reg_get_channel_state_for_pwrmode((*(mac)).pdev, (*(roam_info)).chan_info_freq, (0 as i32));
        if ((state) != ((((3 as i32)) as u32))) {
            return;
        }
        if (*(sap_ctx)).optimize_acs_chan_selected {
            return;
        }
        if (!(!((*(sap_ctx)).acs_cfg).is_null())) {
            __qdf_trace_noop((((57 as i32)) as u32), ((b"acs_cfg is null\0".as_ptr()) as *const u8));
            return;
        }
        if ((((((*((*(sap_ctx)).acs_cfg)).ch_list_count) as i32)) != 0) && ((!(wlan_reg_is_same_band_freqs((*((*((*(sap_ctx)).acs_cfg)).freq_list).wrapping_offset(((((((*((*(sap_ctx)).acs_cfg)).ch_list_count) as i32)).wrapping_sub((1 as i32)))) as isize)), (*(roam_info)).chan_info_freq))))) {
            return;
        }
        if (!(wlansap_is_channel_present_in_acs_list((*(roam_info)).chan_info_freq, (*((*(sap_ctx)).acs_cfg)).freq_list, (*((*(sap_ctx)).acs_cfg)).ch_list_count))) {
            return;
        }
        if (((((wlan_reg_is_6ghz_chan_freq((((*(roam_info)).chan_info_freq) as u16))) as i32)) != 0) && ((!(wlan_reg_is_6ghz_psc_chan_freq((((*(roam_info)).chan_info_freq) as u16)))))) {
            return;
        }
        if (((((policy_mgr_is_vdev_ll_lt_sap((*(mac)).psoc, (((*(sap_ctx)).vdev_id) as u32))) as i32)) != 0) && ((!((*((*(sap_ctx)).acs_cfg)).is_early_terminate_enabled)))) {
            return;
        }
        filter = ((__qdf_mem_malloc((728u64), ((b"wlansap_process_chan_info_event\0".as_ptr()) as *const u8), (((1783 as i32)) as u32))) as *mut scan_filter);
        if (!(!(filter).is_null())) {
            return;
        }
        (*(filter)).age_threshold = ((qdf_get_time_of_the_day_ms()).wrapping_sub((*(sap_ctx)).acs_req_timestamp));
        (*(filter)).num_of_channels = (((1 as i32)) as u16);
        (*((((&raw mut (*(filter)).chan_freq_list)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*(roam_info)).chan_info_freq;
        list = ucfg_scan_get_result((*(mac)).pdev, filter);
        __qdf_mem_free(((filter) as *mut core::ffi::c_void));
        if (!(!(list).is_null())) {
            return;
        }
        if (qdf_list_size(list)) != 0 {
            break '__lbl_exit;
        }
        if (!(policy_mgr_is_sap_freq_allowed((*(mac)).psoc, wlan_vdev_mlme_get_opmode((*(sap_ctx)).vdev), (*(roam_info)).chan_info_freq))) {
            break '__lbl_exit;
        }
        if (((((*((*(sap_ctx)).acs_cfg)).ch_width) as i32)) > ((0 as i32))) {
            sap_mark_freq_as_clean((((&raw mut (*(sap_ctx)).clean_channel_array)) as *mut bool), (*(roam_info)).chan_info_freq);
            if (!(is_freq_allowed_for_sap((*(mac)).pdev, sap_ctx, (*(roam_info)).chan_info_freq))) {
                break '__lbl_exit;
            }
        }
        __qdf_trace_noop((((57 as i32)) as u32), ((b"ACS Best channel %d as no beacon/probe rsp found\n\0".as_ptr()) as *const u8), (*(roam_info)).chan_info_freq);
        (*(sap_ctx)).optimize_acs_chan_selected = ((1 as i32)) != 0;
        wlan_abort_scan((*(mac)).pdev, (4294967295 as u32), ((sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context))) as u32), (4294967295 as u32), ((0 as i32)) != 0);
        wlansap_set_acs_ch_freq(mac, sap_ctx, (*(roam_info)).chan_info_freq);
        (*((*(sap_ctx)).acs_cfg)).pri_ch_freq = (*(roam_info)).chan_info_freq;
        sap_config_acs_result(MAC_HANDLE(mac), sap_ctx, (*((*(sap_ctx)).acs_cfg)).ht_sec_ch_freq);
        (*(sap_ctx)).sap_state = (((21 as i32)) as u32);
        (*(sap_ctx)).sap_status = (0 as u32);
        if !((*(sap_ctx)).freq_list).is_null() {
            __qdf_mem_free((((*(sap_ctx)).freq_list) as *mut core::ffi::c_void));
            (*(sap_ctx)).freq_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
            (*(sap_ctx)).num_of_channel = (0 as u8);
        }
        sap_hdd_signal_event_handler(((sap_ctx) as *mut core::ffi::c_void));
    } // label: exit
    ucfg_scan_purge_results(list);
}

