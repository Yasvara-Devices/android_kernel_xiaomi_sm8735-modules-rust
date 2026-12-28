// ===========================================================================
// LAYER 1: Module Core Logic — target_if_mc_cp_stats
// Source: qcom/opensource/wlan/qcacld-3.0/components/target_if/cp_stats/src/target_if_mc_cp_stats.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 50
unsafe extern "C" fn target_if_twt_session_params_unregister_evt_hdlr(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return (0 as u32);
}

// source line 56
unsafe extern "C" fn target_if_twt_session_params_register_evt_hdlr(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return (0 as u32);
}

// source line 329
unsafe extern "C" fn target_if_cp_stats_free_mib_stats(mut ev: *mut stats_event) {
    __qdf_mem_free((((*(ev)).mib_stats) as *mut core::ffi::c_void));
    (*(ev)).mib_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mib_stats_metrics);
}

// source line 347
unsafe extern "C" fn target_if_cp_stats_free_peer_stats_info_ext(mut ev: *mut stats_event) {
    let mut peer_stats_info: *mut peer_stats_info_ext_event = (*(ev)).peer_stats_info_ext;
    let mut i: u16 = 0 as u16;
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(ev)).num_peer_stats_info_ext))) { break '__kf_loop_1; }
            __qdf_mem_free((((*(peer_stats_info)).tx_pkt_per_mcs) as *mut core::ffi::c_void));
            (*(peer_stats_info)).tx_pkt_per_mcs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
            __qdf_mem_free((((*(peer_stats_info)).rx_pkt_per_mcs) as *mut core::ffi::c_void));
            (*(peer_stats_info)).rx_pkt_per_mcs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
            { let __old = peer_stats_info; let __nv = (__old).wrapping_offset(1); peer_stats_info = __nv; __old };
        }
    }
    __qdf_mem_free((((*(ev)).peer_stats_info_ext) as *mut core::ffi::c_void));
    (*(ev)).peer_stats_info_ext = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_stats_info_ext_event);
    (*(ev)).num_peer_stats_info_ext = (0 as u32);
}

// source line 366
unsafe extern "C" fn target_if_cp_stats_free_stats_event(mut ev: *mut stats_event) {
    if !((*(ev)).bcn_stats).is_null() {
        __qdf_mem_free((((*(ev)).bcn_stats) as *mut core::ffi::c_void));
        (*(ev)).bcn_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut recv_bcn_stats);
    }
    __qdf_mem_free((((*(ev)).pdev_stats) as *mut core::ffi::c_void));
    (*(ev)).pdev_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_mc_cp_stats);
    __qdf_mem_free((((*(ev)).pdev_extd_stats) as *mut core::ffi::c_void));
    (*(ev)).pdev_extd_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_mc_cp_extd_stats);
    __qdf_mem_free((((*(ev)).peer_stats) as *mut core::ffi::c_void));
    (*(ev)).peer_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_mc_cp_stats);
    __qdf_mem_free((((*(ev)).peer_adv_stats) as *mut core::ffi::c_void));
    (*(ev)).peer_adv_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_adv_mc_cp_stats);
    __qdf_mem_free((((*(ev)).peer_extended_stats) as *mut core::ffi::c_void));
    (*(ev)).peer_extended_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_extd_stats);
    __qdf_mem_free((((*(ev)).cca_stats) as *mut core::ffi::c_void));
    (*(ev)).cca_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut congestion_stats_event);
    __qdf_mem_free((((*(ev)).vdev_summary_stats) as *mut core::ffi::c_void));
    (*(ev)).vdev_summary_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut summary_stats_event);
    __qdf_mem_free((((*(ev)).vdev_chain_rssi) as *mut core::ffi::c_void));
    (*(ev)).vdev_chain_rssi = (core::ptr::null_mut::<core::ffi::c_void>() as *mut chain_rssi_event);
    target_if_cp_stats_free_mib_stats(ev);
    target_if_cp_stats_free_peer_stats_info_ext(ev);
    __qdf_mem_free((((*(ev)).vdev_extd_stats) as *mut core::ffi::c_void));
    (*(ev)).vdev_extd_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_summary_extd_stats);
}

// source line 394
unsafe extern "C" fn target_if_cp_stats_extract_pdev_stats(mut wmi_hdl: *mut wmi_unified, mut stats_param: *mut wmi_host_stats_event, mut ev: *mut stats_event, mut data: *mut u8) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut pdev_stats: *mut wmi_host_pdev_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_host_pdev_stats);
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"target_if_cp_stats_extract_pdev_stats\0".as_ptr()) as *const u8));
    let mut val: cdp_config_param_t = core::mem::zeroed::<cdp_config_param_t>();
    (*(ev)).num_pdev_stats = (*(stats_param)).num_pdev_stats;
    if (!(((*(ev)).num_pdev_stats) != 0)) {
        return (0 as u32);
    }
    (*(ev)).pdev_stats = ((__qdf_mem_malloc((((12672u64)).wrapping_mul((((*(ev)).num_pdev_stats) as u64))), ((b"target_if_cp_stats_extract_pdev_stats\0".as_ptr()) as *const u8), (((415 as i32)) as u32))) as *mut pdev_mc_cp_stats);
    if (!(!((*(ev)).pdev_stats).is_null())) {
        return (((2 as i32)) as u32);
    }
    pdev_stats = ((__qdf_mem_malloc((280u64), ((b"target_if_cp_stats_extract_pdev_stats\0".as_ptr()) as *const u8), (((419 as i32)) as u32))) as *mut wmi_host_pdev_stats);
    if (!(!(pdev_stats).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: malloc failed for pdev_stats\0".as_ptr()) as *const u8), ((b"target_if_cp_stats_extract_pdev_stats\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(ev)).num_pdev_stats))) { break '__kf_loop_1; }
            status = wmi_extract_pdev_stats(wmi_hdl, ((data) as *mut core::ffi::c_void), i, pdev_stats);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_extract_pdev_stats failed\0".as_ptr()) as *const u8), ((b"target_if_cp_stats_extract_pdev_stats\0".as_ptr()) as *const u8));
                __qdf_mem_free(((pdev_stats) as *mut core::ffi::c_void));
                return status;
            }
            ((*((*(ev)).pdev_stats).wrapping_offset((i) as isize))).max_pwr = (((((*(pdev_stats)).chan_tx_pwr) >> (((1 as i32)) as u32))) as i32);
            if ((((*((*(ev)).pdev_stats).wrapping_offset((i) as isize))).max_pwr) == ((63 as i32))) {
                ((*((*(ev)).pdev_stats).wrapping_offset((i) as isize))).max_pwr = (0 as i32);
            }
            ((*((*(ev)).pdev_stats).wrapping_offset((i) as isize))).pdev_id = (*(pdev_stats)).pdev_id;
            ((*((*(ev)).pdev_stats).wrapping_offset((i) as isize))).rx_clear_count = (*(pdev_stats)).rx_clear_count;
            ((*((*(ev)).pdev_stats).wrapping_offset((i) as isize))).tx_frame_count = (*(pdev_stats)).tx_frame_count;
            ((*((*(ev)).pdev_stats).wrapping_offset((i) as isize))).cycle_count = (*(pdev_stats)).cycle_count;
            (val).cdp_pdev_param_chn_noise_flr = (((*(pdev_stats)).chan_nf) as u16);
            cdp_txrx_set_pdev_param(((soc) as *mut cdp_soc_t), (0 as u8), (((15 as i32)) as u32), val);
        }
    }
    __qdf_mem_free(((pdev_stats) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 453
unsafe extern "C" fn target_if_cp_stats_extract_pmf_bcn_protect_stats(mut wmi_hdl: *mut wmi_unified, mut stats_param: *mut wmi_host_stats_event, mut ev: *mut stats_event, mut data: *mut u8) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut pmf_bcn_stats: wmi_host_pmf_bcn_protect_stats = { let mut __init: wmi_host_pmf_bcn_protect_stats = core::mem::zeroed();
__init.igtk_mic_fail_cnt = (0 as u32);
__init };
    if (!(((((*(stats_param)).stats_id) & ((((32768 as i32)) as u32)))) != 0)) {
        return (0 as u32);
    }
    qdf_mem_zero((((((&raw mut (*(ev)).bcn_protect_stats)) as *mut pmf_bcn_protect_stats)) as *mut core::ffi::c_void), (((20u64)) as u32));
    status = wmi_extract_pmf_bcn_protect_stats(wmi_hdl, ((data) as *mut core::ffi::c_void), (((&raw mut (pmf_bcn_stats))) as *mut wmi_host_pmf_bcn_protect_stats));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_extract_pmf_bcn_protect_stats failed\0".as_ptr()) as *const u8), ((b"target_if_cp_stats_extract_pmf_bcn_protect_stats\0".as_ptr()) as *const u8));
        return status;
    }
    ((*(ev)).bcn_protect_stats).pmf_bcn_stats_valid = ((1 as i32)) != 0;
    ((*(ev)).bcn_protect_stats).igtk_mic_fail_cnt = (pmf_bcn_stats).igtk_mic_fail_cnt;
    ((*(ev)).bcn_protect_stats).igtk_replay_cnt = (pmf_bcn_stats).igtk_replay_cnt;
    ((*(ev)).bcn_protect_stats).bcn_mic_fail_cnt = (pmf_bcn_stats).bcn_mic_fail_cnt;
    ((*(ev)).bcn_protect_stats).bcn_replay_cnt = (pmf_bcn_stats).bcn_replay_cnt;
    return (0 as u32);
}

// source line 486
unsafe extern "C" fn target_if_cp_stats_extract_pdev_extd_stats(mut wmi_hdl: *mut wmi_unified, mut stats_param: *mut wmi_host_stats_event, mut ev: *mut stats_event, mut data: *mut u8) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut pdev_extd_stats: *mut wmi_host_pdev_ext_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_host_pdev_ext_stats);
    if (!(((((*(stats_param)).stats_id) & ((((131072 as i32)) as u32)))) != 0)) {
        return (0 as u32);
    }
    if (((*(stats_param)).num_pdev_ext_stats) > ((((2 as i32)) as u32))) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid PDEV stats received from FW: received=%u, max=%u\0".as_ptr()) as *const u8), ((b"target_if_cp_stats_extract_pdev_extd_stats\0".as_ptr()) as *const u8), (*(stats_param)).num_pdev_ext_stats, (2 as i32));
        return (((4 as i32)) as u32);
    }
    (*(ev)).pdev_extd_stats = ((__qdf_mem_malloc((32 as u64), ((b"target_if_cp_stats_extract_pdev_extd_stats\0".as_ptr()) as *const u8), (((506 as i32)) as u32))) as *mut pdev_mc_cp_extd_stats);
    if (!(!((*(ev)).pdev_extd_stats).is_null())) {
        return (((2 as i32)) as u32);
    }
    pdev_extd_stats = ((__qdf_mem_malloc((120u64), ((b"target_if_cp_stats_extract_pdev_extd_stats\0".as_ptr()) as *const u8), (((510 as i32)) as u32))) as *mut wmi_host_pdev_ext_stats);
    if (!(!(pdev_extd_stats).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(ev)).num_pdev_extd_stats = (0 as u32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(stats_param)).num_pdev_ext_stats))) { break '__kf_loop_1; }
            qdf_mem_set(((pdev_extd_stats) as *mut core::ffi::c_void), (((120u64)) as u32), (0 as u32));
            status = wmi_extract_pdev_ext_stats(wmi_hdl, ((data) as *mut core::ffi::c_void), i, pdev_extd_stats);
            if (((0 as u32)) != (status)) {
                __qdf_mem_free(((pdev_extd_stats) as *mut core::ffi::c_void));
                qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_extract_pdev_ext_stats failed\0".as_ptr()) as *const u8), ((b"target_if_cp_stats_extract_pdev_extd_stats\0".as_ptr()) as *const u8));
                return status;
            }
            { let __lp = ((&raw mut (*(ev)).num_pdev_extd_stats)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            ((*((*(ev)).pdev_extd_stats).wrapping_offset((i) as isize))).pdev_id = (*(pdev_extd_stats)).pdev_id;
            ((*((*(ev)).pdev_extd_stats).wrapping_offset((i) as isize))).my_rx_count = (*(pdev_extd_stats)).my_rx_count;
            ((*((*(ev)).pdev_extd_stats).wrapping_offset((i) as isize))).rx_matched_11ax_msdu_cnt = (*(pdev_extd_stats)).rx_matched_11ax_msdu_cnt;
            ((*((*(ev)).pdev_extd_stats).wrapping_offset((i) as isize))).rx_other_11ax_msdu_cnt = (*(pdev_extd_stats)).rx_other_11ax_msdu_cnt;
        }
    }
    __qdf_mem_free(((pdev_extd_stats) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 541
unsafe extern "C" fn target_if_cp_stats_extract_peer_extd_stats(mut wmi_hdl: *mut wmi_unified, mut stats_param: *mut wmi_host_stats_event, mut ev: *mut stats_event, mut data: *mut u8) {
    let mut status: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut peer_extd_stats: wmi_host_peer_extd_stats = core::mem::zeroed::<wmi_host_peer_extd_stats>();
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"target_if_cp_stats_extract_peer_extd_stats\0".as_ptr()) as *const u8));
    let mut peer_stats: *mut cdp_peer_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_peer_stats);
    if (!(((*(stats_param)).num_peer_extd_stats) != 0)) {
        return;
    }
    (*(ev)).peer_extended_stats = ((__qdf_mem_malloc((((32u64)).wrapping_mul((((*(stats_param)).num_peer_extd_stats) as u64))), ((b"target_if_cp_stats_extract_peer_extd_stats\0".as_ptr()) as *const u8), (((559 as i32)) as u32))) as *mut peer_extd_stats);
    if (!(!((*(ev)).peer_extended_stats).is_null())) {
        return;
    }
    (*(ev)).num_peer_extd_stats = (*(stats_param)).num_peer_extd_stats;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(ev)).num_peer_extd_stats))) { break '__kf_loop_1; }
            status = wmi_extract_peer_extd_stats(wmi_hdl, ((data) as *mut core::ffi::c_void), i, (((&raw mut (peer_extd_stats))) as *mut wmi_host_peer_extd_stats));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_extract_peer_extd_stats failed\0".as_ptr()) as *const u8), ((b"target_if_cp_stats_extract_peer_extd_stats\0".as_ptr()) as *const u8));
                continue '__kf_loop_1;
            }
            {
                (*((((&raw mut ((*((*(ev)).peer_extended_stats).wrapping_offset((i) as isize))).peer_macaddr)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (peer_extd_stats).peer_macaddr)) as *mut wmi_host_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut ((*((*(ev)).peer_extended_stats).wrapping_offset((i) as isize))).peer_macaddr)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (peer_extd_stats).peer_macaddr)) as *mut wmi_host_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut ((*((*(ev)).peer_extended_stats).wrapping_offset((i) as isize))).peer_macaddr)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (peer_extd_stats).peer_macaddr)) as *mut wmi_host_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut ((*((*(ev)).peer_extended_stats).wrapping_offset((i) as isize))).peer_macaddr)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (peer_extd_stats).peer_macaddr)) as *mut wmi_host_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut ((*((*(ev)).peer_extended_stats).wrapping_offset((i) as isize))).peer_macaddr)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (peer_extd_stats).peer_macaddr)) as *mut wmi_host_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut ((*((*(ev)).peer_extended_stats).wrapping_offset((i) as isize))).peer_macaddr)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (peer_extd_stats).peer_macaddr)) as *mut wmi_host_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
            }
            ((*((*(ev)).peer_extended_stats).wrapping_offset((i) as isize))).rx_mc_bc_cnt = (peer_extd_stats).rx_mc_bc_cnt;
            peer_stats = ((__qdf_mem_malloc((4032u64), ((b"target_if_cp_stats_extract_peer_extd_stats\0".as_ptr()) as *const u8), (((578 as i32)) as u32))) as *mut cdp_peer_stats);
            if (!(!(peer_stats).is_null())) {
                continue '__kf_loop_1;
            }
            status = cdp_host_get_peer_stats(((soc) as *mut cdp_soc_t), (((255 as i32)) as u8), (((&raw mut ((*((*(ev)).peer_extended_stats).wrapping_offset((i) as isize))).peer_macaddr)) as *mut u8), peer_stats);
            if ((status) == ((0 as u32))) {
                ((*((*(ev)).peer_extended_stats).wrapping_offset((i) as isize))).rx_mc_bc_cnt = (((((((*(peer_stats)).rx).multicast).num).wrapping_add((((*(peer_stats)).rx).bcast).num))) as u32);
            }
            __qdf_mem_free(((peer_stats) as *mut core::ffi::c_void));
        }
    }
}

// source line 594
unsafe extern "C" fn target_if_cp_stats_extract_peer_stats(mut wmi_hdl: *mut wmi_unified, mut stats_param: *mut wmi_host_stats_event, mut ev: *mut stats_event, mut data: *mut u8) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut peer_stats: wmi_host_peer_stats = core::mem::zeroed::<wmi_host_peer_stats>();
    let mut db2dbm_enabled: bool = false;
    let mut peer_adv_stats: *mut wmi_host_peer_adv_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_host_peer_adv_stats);
    '__lbl_adv_stats: {
        if (!(((*(stats_param)).num_peer_stats) != 0)) {
            break '__lbl_adv_stats;
        }
        (*(ev)).peer_stats = ((__qdf_mem_malloc((((88u64)).wrapping_mul((((*(stats_param)).num_peer_stats) as u64))), ((b"target_if_cp_stats_extract_peer_stats\0".as_ptr()) as *const u8), (((611 as i32)) as u32))) as *mut peer_mc_cp_stats);
        if (!(!((*(ev)).peer_stats).is_null())) {
            return (((2 as i32)) as u32);
        }
        (*(ev)).num_peer_stats = (*(stats_param)).num_peer_stats;
        db2dbm_enabled = wmi_service_enabled(wmi_hdl, (((171 as i32)) as u32));
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(ev)).num_peer_stats))) { break '__kf_loop_1; }
                status = wmi_extract_peer_stats(wmi_hdl, ((data) as *mut core::ffi::c_void), i, (((&raw mut (peer_stats))) as *mut wmi_host_peer_stats));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_extract_peer_stats failed\0".as_ptr()) as *const u8), ((b"target_if_cp_stats_extract_peer_stats\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                }
                {
                    (*((((&raw mut ((*((*(ev)).peer_stats).wrapping_offset((i) as isize))).peer_macaddr)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (peer_stats).peer_macaddr)) as *mut wmi_host_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
                    (*((((&raw mut ((*((*(ev)).peer_stats).wrapping_offset((i) as isize))).peer_macaddr)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (peer_stats).peer_macaddr)) as *mut wmi_host_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                    (*((((&raw mut ((*((*(ev)).peer_stats).wrapping_offset((i) as isize))).peer_macaddr)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (peer_stats).peer_macaddr)) as *mut wmi_host_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                    (*((((&raw mut ((*((*(ev)).peer_stats).wrapping_offset((i) as isize))).peer_macaddr)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (peer_stats).peer_macaddr)) as *mut wmi_host_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                    (*((((&raw mut ((*((*(ev)).peer_stats).wrapping_offset((i) as isize))).peer_macaddr)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (peer_stats).peer_macaddr)) as *mut wmi_host_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
                    (*((((&raw mut ((*((*(ev)).peer_stats).wrapping_offset((i) as isize))).peer_macaddr)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (peer_stats).peer_macaddr)) as *mut wmi_host_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                }
                ((*((*(ev)).peer_stats).wrapping_offset((i) as isize))).tx_rate = (peer_stats).peer_tx_rate;
                ((*((*(ev)).peer_stats).wrapping_offset((i) as isize))).rx_rate = (peer_stats).peer_rx_rate;
                if db2dbm_enabled {
                    ((*((*(ev)).peer_stats).wrapping_offset((i) as isize))).peer_rssi = (peer_stats).peer_rssi;
                } else {
                    ((*((*(ev)).peer_stats).wrapping_offset((i) as isize))).peer_rssi = (((((((peer_stats).peer_rssi) as i32)).wrapping_add(((96 as i32)).wrapping_neg()))) as i8);
                }
            }
        }
    } // label: adv_stats
    target_if_cp_stats_extract_peer_extd_stats(wmi_hdl, stats_param, ev, data);
    (*(ev)).num_peer_adv_stats = (*(stats_param)).num_peer_adv_stats;
    if (!(((*(ev)).num_peer_adv_stats) != 0)) {
        return (0 as u32);
    }
    (*(ev)).peer_adv_stats = ((__qdf_mem_malloc((((24u64)).wrapping_mul((((*(ev)).num_peer_adv_stats) as u64))), ((b"target_if_cp_stats_extract_peer_stats\0".as_ptr()) as *const u8), (((645 as i32)) as u32))) as *mut peer_adv_mc_cp_stats);
    if (!(!((*(ev)).peer_adv_stats).is_null())) {
        return (((2 as i32)) as u32);
    }
    peer_adv_stats = ((__qdf_mem_malloc((((24u64)).wrapping_mul((((*(ev)).num_peer_adv_stats) as u64))), ((b"target_if_cp_stats_extract_peer_stats\0".as_ptr()) as *const u8), (((650 as i32)) as u32))) as *mut wmi_host_peer_adv_stats);
    if (!(!(peer_adv_stats).is_null())) {
        __qdf_mem_free((((*(ev)).peer_adv_stats) as *mut core::ffi::c_void));
        return (((2 as i32)) as u32);
    }
    status = wmi_extract_peer_adv_stats(wmi_hdl, ((data) as *mut core::ffi::c_void), peer_adv_stats);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_extract_peer_stats failed\0".as_ptr()) as *const u8), ((b"target_if_cp_stats_extract_peer_stats\0".as_ptr()) as *const u8));
        __qdf_mem_free(((peer_adv_stats) as *mut core::ffi::c_void));
        __qdf_mem_free((((*(ev)).peer_adv_stats) as *mut core::ffi::c_void));
        (*(ev)).peer_adv_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_adv_mc_cp_stats);
        return (0 as u32);
    }
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(ev)).num_peer_adv_stats))) { break '__kf_loop_2; }
            qdf_mem_copy((((((&raw mut ((*((*(ev)).peer_adv_stats).wrapping_offset((i) as isize))).peer_macaddr)) as *mut [u8; 6])) as *mut core::ffi::c_void), (((((&raw mut ((*(peer_adv_stats).wrapping_offset((i) as isize))).peer_macaddr)) as *mut [u8; 6])) as *const core::ffi::c_void), (((6 as i32)) as u32));
            ((*((*(ev)).peer_adv_stats).wrapping_offset((i) as isize))).fcs_count = ((*(peer_adv_stats).wrapping_offset((i) as isize))).fcs_count;
            ((*((*(ev)).peer_adv_stats).wrapping_offset((i) as isize))).rx_bytes = ((*(peer_adv_stats).wrapping_offset((i) as isize))).rx_bytes;
            ((*((*(ev)).peer_adv_stats).wrapping_offset((i) as isize))).rx_count = ((*(peer_adv_stats).wrapping_offset((i) as isize))).rx_count;
        }
    }
    __qdf_mem_free(((peer_adv_stats) as *mut core::ffi::c_void));
    return (0 as u32);
    0 as u32
}

// source line 677
unsafe extern "C" fn target_if_cp_stats_extract_cca_stats(mut wmi_hdl: *mut wmi_unified, mut stats_param: *mut wmi_host_stats_event, mut ev: *mut stats_event, mut data: *mut u8) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut stats: wmi_host_congestion_stats = { let mut __init: wmi_host_congestion_stats = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    status = wmi_extract_cca_stats(wmi_hdl, ((data) as *mut core::ffi::c_void), (((&raw mut (stats))) as *mut wmi_host_congestion_stats));
    if (((0 as u32)) != (status)) {
        return (0 as u32);
    }
    (*(ev)).cca_stats = ((__qdf_mem_malloc((8u64), ((b"target_if_cp_stats_extract_cca_stats\0".as_ptr()) as *const u8), (((689 as i32)) as u32))) as *mut congestion_stats_event);
    if (!(!((*(ev)).cca_stats).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*((*(ev)).cca_stats)).vdev_id = (((stats).vdev_id) as u8);
    (*((*(ev)).cca_stats)).congestion = (stats).congestion;
    return (0 as u32);
}

// source line 700
unsafe extern "C" fn target_if_cp_stats_extract_mib_stats(mut wmi_hdl: *mut wmi_unified, mut stats_param: *mut wmi_host_stats_event, mut ev: *mut stats_event, mut data: *mut u8) -> u32 {
    let mut status: u32 = 0 as u32;
    if (!(((*(stats_param)).num_mib_stats) != 0)) {
        return (0 as u32);
    }
    if (((((*(stats_param)).num_mib_stats) != ((((1 as i32)) as u32)))) || (((((*(stats_param)).num_mib_extd_stats) != 0) && ((((*(stats_param)).num_mib_extd_stats) != ((((1 as i32)) as u32))))))) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: number of mib stats wrong, num_mib_stats %d, num_mib_extd_stats %d\0".as_ptr()) as *const u8), ((b"target_if_cp_stats_extract_mib_stats\0".as_ptr()) as *const u8), (*(stats_param)).num_mib_stats, (*(stats_param)).num_mib_extd_stats);
        return (((4 as i32)) as u32);
    }
    (*(ev)).num_mib_stats = (*(stats_param)).num_mib_stats;
    (*(ev)).mib_stats = ((__qdf_mem_malloc((176u64), ((b"target_if_cp_stats_extract_mib_stats\0".as_ptr()) as *const u8), (((721 as i32)) as u32))) as *mut mib_stats_metrics);
    if (!(!((*(ev)).mib_stats).is_null())) {
        return (((2 as i32)) as u32);
    }
    status = wmi_extract_mib_stats(wmi_hdl, ((data) as *mut core::ffi::c_void), (*(ev)).mib_stats);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_extract_mib_stats failed\0".as_ptr()) as *const u8), ((b"target_if_cp_stats_extract_mib_stats\0".as_ptr()) as *const u8));
        return status;
    }
    return (0 as u32);
}

// source line 743
unsafe extern "C" fn target_if_cp_stats_extract_vdev_summary_stats(mut wmi_hdl: *mut wmi_unified, mut stats_param: *mut wmi_host_stats_event, mut ev: *mut stats_event, mut data: *mut u8) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut bcn_snr: i32 = 0 as i32;
    let mut dat_snr: i32 = 0 as i32;
    let mut vdev_stats: *mut wmi_host_vdev_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_host_vdev_stats);
    let mut db2dbm_enabled: bool = false;
    (*(ev)).num_summary_stats = (*(stats_param)).num_vdev_stats;
    if (!(((*(ev)).num_summary_stats) != 0)) {
        return (0 as u32);
    }
    (*(ev)).vdev_summary_stats = ((__qdf_mem_malloc((((104u64)).wrapping_mul((((*(ev)).num_summary_stats) as u64))), ((b"target_if_cp_stats_extract_vdev_summary_stats\0".as_ptr()) as *const u8), (((759 as i32)) as u32))) as *mut summary_stats_event);
    if (!(!((*(ev)).vdev_summary_stats).is_null())) {
        return (((2 as i32)) as u32);
    }
    db2dbm_enabled = wmi_service_enabled(wmi_hdl, (((171 as i32)) as u32));
    vdev_stats = ((__qdf_mem_malloc((164u64), ((b"target_if_cp_stats_extract_vdev_summary_stats\0".as_ptr()) as *const u8), (((767 as i32)) as u32))) as *mut wmi_host_vdev_stats);
    if (!(!(vdev_stats).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: malloc failed for vdev stats\0".as_ptr()) as *const u8), ((b"target_if_cp_stats_extract_vdev_summary_stats\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(ev)).num_summary_stats))) { break '__kf_loop_1; }
            status = wmi_extract_vdev_stats(wmi_hdl, ((data) as *mut core::ffi::c_void), i, vdev_stats);
            if (((0 as u32)) != (status)) {
                continue '__kf_loop_1;
            }
            bcn_snr = ((*(vdev_stats)).vdev_snr).bcn_snr;
            dat_snr = ((*(vdev_stats)).vdev_snr).dat_snr;
            ((*((*(ev)).vdev_summary_stats).wrapping_offset((i) as isize))).vdev_id = (((*(vdev_stats)).vdev_id) as u8);
            if (!(db2dbm_enabled)) {
                __qdf_trace_noop((((98 as i32)) as u32), ((b"vdev %d SNR bcn: %d data: %d\0".as_ptr()) as *const u8), ((((*((*(ev)).vdev_summary_stats).wrapping_offset((i) as isize))).vdev_id) as i32), bcn_snr, dat_snr);
            } else {
                __qdf_trace_noop((((98 as i32)) as u32), ((b"vdev %d RSSI bcn: %d data: %d\0".as_ptr()) as *const u8), ((((*((*(ev)).vdev_summary_stats).wrapping_offset((i) as isize))).vdev_id) as i32), bcn_snr, dat_snr);
            }
            {
                j = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((((4 as i32)) as u32)))) { break '__kf_loop_2; }
                    (*((((&raw mut (((*((*(ev)).vdev_summary_stats).wrapping_offset((i) as isize))).stats).tx_frm_cnt)) as *mut u32)).wrapping_offset((j) as isize)) = (*((((&raw mut (*(vdev_stats)).tx_frm_cnt)) as *mut u32)).wrapping_offset((j) as isize));
                    (*((((&raw mut (((*((*(ev)).vdev_summary_stats).wrapping_offset((i) as isize))).stats).fail_cnt)) as *mut u32)).wrapping_offset((j) as isize)) = (*((((&raw mut (*(vdev_stats)).fail_cnt)) as *mut u32)).wrapping_offset((j) as isize));
                    (*((((&raw mut (((*((*(ev)).vdev_summary_stats).wrapping_offset((i) as isize))).stats).multiple_retry_cnt)) as *mut u32)).wrapping_offset((j) as isize)) = (*((((&raw mut (*(vdev_stats)).multiple_retry_cnt)) as *mut u32)).wrapping_offset((j) as isize));
                }
            }
            (((*((*(ev)).vdev_summary_stats).wrapping_offset((i) as isize))).stats).rx_frm_cnt = (*(vdev_stats)).rx_frm_cnt;
            (((*((*(ev)).vdev_summary_stats).wrapping_offset((i) as isize))).stats).rx_error_cnt = (*(vdev_stats)).rx_err_cnt;
            (((*((*(ev)).vdev_summary_stats).wrapping_offset((i) as isize))).stats).rx_discard_cnt = (*(vdev_stats)).rx_discard_cnt;
            (((*((*(ev)).vdev_summary_stats).wrapping_offset((i) as isize))).stats).ack_fail_cnt = (*(vdev_stats)).ack_fail_cnt;
            (((*((*(ev)).vdev_summary_stats).wrapping_offset((i) as isize))).stats).rts_succ_cnt = (*(vdev_stats)).rts_succ_cnt;
            (((*((*(ev)).vdev_summary_stats).wrapping_offset((i) as isize))).stats).rts_fail_cnt = (*(vdev_stats)).rts_fail_cnt;
            wlan_util_stats_get_rssi(db2dbm_enabled, bcn_snr, dat_snr, (((&raw mut (((*((*(ev)).vdev_summary_stats).wrapping_offset((i) as isize))).stats).rssi)) as *mut i8));
            (((*((*(ev)).vdev_summary_stats).wrapping_offset((i) as isize))).stats).snr = (((((((((*((*(ev)).vdev_summary_stats).wrapping_offset((i) as isize))).stats).rssi) as i32)).wrapping_sub(((96 as i32)).wrapping_neg()))) as u32);
        }
    }
    __qdf_mem_free(((vdev_stats) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 826
unsafe extern "C" fn target_if_cp_stats_extract_vdev_chain_rssi_stats(mut wmi_hdl: *mut wmi_unified, mut stats_param: *mut wmi_host_stats_event, mut ev: *mut stats_event, mut data: *mut u8) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut bcn_snr: i32 = 0 as i32;
    let mut dat_snr: i32 = 0 as i32;
    let mut rssi_stats: wmi_host_per_chain_rssi_stats = core::mem::zeroed::<wmi_host_per_chain_rssi_stats>();
    let mut db2dbm_enabled: bool = false;
    (*(ev)).num_chain_rssi_stats = (*(stats_param)).num_rssi_stats;
    if (!(((*(ev)).num_chain_rssi_stats) != 0)) {
        return (0 as u32);
    }
    (*(ev)).vdev_chain_rssi = ((__qdf_mem_malloc((((3u64)).wrapping_mul((((*(ev)).num_chain_rssi_stats) as u64))), ((b"target_if_cp_stats_extract_vdev_chain_rssi_stats\0".as_ptr()) as *const u8), (((842 as i32)) as u32))) as *mut chain_rssi_event);
    if (!(!((*(ev)).vdev_chain_rssi).is_null())) {
        return (((2 as i32)) as u32);
    }
    db2dbm_enabled = wmi_service_enabled(wmi_hdl, (((171 as i32)) as u32));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(ev)).num_chain_rssi_stats))) { break '__kf_loop_1; }
            status = wmi_extract_per_chain_rssi_stats(wmi_hdl, ((data) as *mut core::ffi::c_void), i, (((&raw mut (rssi_stats))) as *mut wmi_host_per_chain_rssi_stats));
            if (((0 as u32)) != (status)) {
                continue '__kf_loop_1;
            }
            ((*((*(ev)).vdev_chain_rssi).wrapping_offset((i) as isize))).vdev_id = (((rssi_stats).vdev_id) as u8);
            {
                j = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((((2 as i32)) as u32)))) { break '__kf_loop_2; }
                    dat_snr = (*((((&raw mut (rssi_stats).rssi_avg_data)) as *mut i32)).wrapping_offset((j) as isize));
                    bcn_snr = (*((((&raw mut (rssi_stats).rssi_avg_beacon)) as *mut i32)).wrapping_offset((j) as isize));
                    __qdf_trace_noop((((98 as i32)) as u32), ((b"vdev %d Chain %d %s bcn: %d data: %d\0".as_ptr()) as *const u8), (rssi_stats).vdev_id, j, (if (((db2dbm_enabled) as i32)) != 0 { ((b"RSSI\0".as_ptr()) as *mut u8) } else { ((b"SNR\0".as_ptr()) as *mut u8) }), bcn_snr, dat_snr);
                    wlan_util_stats_get_rssi(db2dbm_enabled, bcn_snr, dat_snr, (((((((&raw mut ((*((*(ev)).vdev_chain_rssi).wrapping_offset((i) as isize))).chain_rssi)) as *mut i8)).wrapping_offset((j) as isize))) as *mut i8));
                }
            }
        }
    }
    return (0 as u32);
}

// source line 878
unsafe extern "C" fn target_if_cp_stats_extract_vdev_extd_stats(mut wmi_hdl: *mut wmi_unified, mut stats_param: *mut wmi_host_stats_event, mut ev: *mut stats_event, mut data: *mut u8) -> u32 {
    let mut i: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    let mut stats: *mut wmi_host_vdev_prb_fils_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_host_vdev_prb_fils_stats);
    '__lbl_end: {
        (*(ev)).num_vdev_extd_stats = (*(stats_param)).num_vdev_extd_stats;
        if (!(((*(ev)).num_vdev_extd_stats) != 0)) {
            return (0 as u32);
        }
        if (((*(ev)).num_vdev_extd_stats) > ((((6 as i32)) as u32))) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: num_vdev_extd_stats is invalid: %u\0".as_ptr()) as *const u8), ((b"target_if_cp_stats_extract_vdev_extd_stats\0".as_ptr()) as *const u8), (*(ev)).num_vdev_extd_stats);
            return (((4 as i32)) as u32);
        }
        (*(ev)).vdev_extd_stats = ((__qdf_mem_malloc((((8u64)).wrapping_mul((((*(ev)).num_vdev_extd_stats) as u64))), ((b"target_if_cp_stats_extract_vdev_extd_stats\0".as_ptr()) as *const u8), (((898 as i32)) as u32))) as *mut vdev_summary_extd_stats);
        if (!(!((*(ev)).vdev_extd_stats).is_null())) {
            return (((2 as i32)) as u32);
        }
        stats = ((__qdf_mem_malloc((((28u64)).wrapping_mul((((*(ev)).num_vdev_extd_stats) as u64))), ((b"target_if_cp_stats_extract_vdev_extd_stats\0".as_ptr()) as *const u8), (((902 as i32)) as u32))) as *mut wmi_host_vdev_prb_fils_stats);
        if (!(!(stats).is_null())) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: malloc failed for vdev extended stats\0".as_ptr()) as *const u8), ((b"target_if_cp_stats_extract_vdev_extd_stats\0".as_ptr()) as *const u8));
            status = (((2 as i32)) as u32);
            break '__lbl_end;
        }
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(ev)).num_vdev_extd_stats))) { break '__kf_loop_1; }
                status = wmi_extract_vdev_prb_fils_stats(wmi_hdl, ((data) as *mut core::ffi::c_void), ((i) as u32), stats);
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_extract_vdev_extd_stats failed\0".as_ptr()) as *const u8), ((b"target_if_cp_stats_extract_vdev_extd_stats\0".as_ptr()) as *const u8));
                    __qdf_mem_free(((stats) as *mut core::ffi::c_void));
                    break '__lbl_end;
                }
                ((*((*(ev)).vdev_extd_stats).wrapping_offset((i) as isize))).vdev_id = ((((*(stats).wrapping_offset(((0 as i32)) as isize))).vdev_id) as u8);
                ((*((*(ev)).vdev_extd_stats).wrapping_offset((i) as isize))).is_mlo_vdev_active = ((*(stats).wrapping_offset(((0 as i32)) as isize))).is_mlo_vdev_active;
                ((*((*(ev)).vdev_extd_stats).wrapping_offset((i) as isize))).vdev_tx_power = ((*(stats).wrapping_offset(((0 as i32)) as isize))).vdev_tx_power;
            }
        }
        __qdf_mem_free(((stats) as *mut core::ffi::c_void));
        return status;
    } // label: end
    __qdf_mem_free((((*(ev)).vdev_extd_stats) as *mut core::ffi::c_void));
    (*(ev)).vdev_extd_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_summary_extd_stats);
    return status;
    0 as u32
}

// source line 934
unsafe extern "C" fn target_if_extract_bcn_rssi_history(mut wmi_hdl: *mut wmi_unified, mut stats_param: *mut wmi_host_stats_event, mut ev: *mut stats_event, mut data: *mut u8) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut recv_bcn_stats: *mut wmi_host_recv_bcn_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_host_recv_bcn_stats);
    if (((!(((((*(stats_param)).stats_id) & ((((524288 as i32)) as u32)))) != 0))) || ((!(((*(stats_param)).num_recv_bcn_stats) != 0)))) {
        return (0 as u32);
    }
    (*(ev)).bcn_stats = ((__qdf_mem_malloc((((84u64)).wrapping_mul((((*(stats_param)).num_recv_bcn_stats) as u64))), ((b"target_if_extract_bcn_rssi_history\0".as_ptr()) as *const u8), (((948 as i32)) as u32))) as *mut recv_bcn_stats);
    if (!(!((*(ev)).bcn_stats).is_null())) {
        return (((2 as i32)) as u32);
    }
    recv_bcn_stats = ((__qdf_mem_malloc((84u64), ((b"target_if_extract_bcn_rssi_history\0".as_ptr()) as *const u8), (((952 as i32)) as u32))) as *mut wmi_host_recv_bcn_stats);
    if (!(!(recv_bcn_stats).is_null())) {
        __qdf_mem_free((((*(ev)).bcn_stats) as *mut core::ffi::c_void));
        (*(ev)).bcn_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut recv_bcn_stats);
        return (((2 as i32)) as u32);
    }
    (*(ev)).num_recv_bcn_stats = (0 as u32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(stats_param)).num_recv_bcn_stats))) { break '__kf_loop_1; }
            qdf_mem_set(((recv_bcn_stats) as *mut core::ffi::c_void), (((84u64)) as u32), (0 as u32));
            status = wmi_extract_recv_bcn_stats(wmi_hdl, ((data) as *mut core::ffi::c_void), i, recv_bcn_stats);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error:%d wmi_extract_recv_bcn_stats failed\0".as_ptr()) as *const u8), ((b"target_if_extract_bcn_rssi_history\0".as_ptr()) as *const u8), status);
                __qdf_mem_free(((recv_bcn_stats) as *mut core::ffi::c_void));
                return status;
            }
            { let __lp = ((&raw mut (*(ev)).num_recv_bcn_stats)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            ((*((*(ev)).bcn_stats).wrapping_offset((i) as isize))).vdev_id = (((*(recv_bcn_stats)).vdev_id) as u8);
            qdf_mem_copy((((((&raw mut ((*((*(ev)).bcn_stats).wrapping_offset((i) as isize))).bcn_history)) as *mut [bcn_his_info; 10])) as *mut core::ffi::c_void), (((((&raw mut (*(recv_bcn_stats)).bcn_history)) as *mut wmi_bcn_his_info)) as *const core::ffi::c_void), (((80 as u64)) as u32));
        }
    }
    __qdf_mem_free(((recv_bcn_stats) as *mut core::ffi::c_void));
    return status;
}

// source line 989
unsafe extern "C" fn target_if_cp_stats_extract_event(mut wmi_hdl: *mut wmi_unified, mut ev: *mut stats_event, mut data: *mut u8) -> u32 {
    let mut status: u32 = 0 as u32;
    static mut mac_seq: u8 = (0 as u8);
    let mut stats_param: wmi_host_stats_event = { let mut __init: wmi_host_stats_event = core::mem::zeroed();
__init.stats_id = (0 as u32);
__init };
    status = wmi_extract_stats_param(wmi_hdl, ((data) as *mut core::ffi::c_void), (((&raw mut (stats_param))) as *mut wmi_host_stats_event));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: stats param extract failed: %d\0".as_ptr()) as *const u8), ((b"target_if_cp_stats_extract_event\0".as_ptr()) as *const u8), status);
        return status;
    }
    __qdf_trace_noop((((98 as i32)) as u32), ((b"num: pdev: %d, pdev_extd: %d, vdev: %d, vdev_extd: %d, peer: %d, peer_extd: %d rssi: %d, mib %d, mib_extd %d, bcnflt: %d, channel: %d, bcn: %d, peer_extd2: %d, recv_bcn: %d last_event: %x, stats id: %u\0".as_ptr()) as *const u8), (stats_param).num_pdev_stats, (stats_param).num_pdev_ext_stats, (stats_param).num_vdev_stats, (stats_param).num_vdev_extd_stats, (stats_param).num_peer_stats, (stats_param).num_peer_extd_stats, (stats_param).num_rssi_stats, (stats_param).num_mib_stats, (stats_param).num_mib_extd_stats, (stats_param).num_bcnflt_stats, (stats_param).num_chan_stats, (stats_param).num_bcn_stats, (stats_param).num_peer_adv_stats, (stats_param).num_recv_bcn_stats, (stats_param).last_event, (stats_param).stats_id);
    (*(ev)).last_event = (stats_param).last_event;
    (*(ev)).mac_seq_num = mac_seq;
    if ((((((((*(ev)).last_event) as u64)) & ((2147483648 as u64)))) != 0) && (((((((*(ev)).last_event) as u64)) & ((1 as u64)))) != 0)) {
        mac_seq = (0 as u8);
    } else {
        { let __old = mac_seq; let __nv = (__old).wrapping_add(1); mac_seq = __nv; __old };
    }
    status = target_if_cp_stats_extract_pdev_stats(wmi_hdl, (((&raw mut (stats_param))) as *mut wmi_host_stats_event), ev, data);
    if (((0 as u32)) != (status)) {
        return status;
    }
    status = target_if_cp_stats_extract_peer_stats(wmi_hdl, (((&raw mut (stats_param))) as *mut wmi_host_stats_event), ev, data);
    if (((0 as u32)) != (status)) {
        return status;
    }
    status = target_if_cp_stats_extract_cca_stats(wmi_hdl, (((&raw mut (stats_param))) as *mut wmi_host_stats_event), ev, data);
    if (((0 as u32)) != (status)) {
        return status;
    }
    status = target_if_cp_stats_extract_vdev_summary_stats(wmi_hdl, (((&raw mut (stats_param))) as *mut wmi_host_stats_event), ev, data);
    if (((0 as u32)) != (status)) {
        return status;
    }
    status = target_if_cp_stats_extract_vdev_chain_rssi_stats(wmi_hdl, (((&raw mut (stats_param))) as *mut wmi_host_stats_event), ev, data);
    if (((0 as u32)) != (status)) {
        return status;
    }
    status = target_if_cp_stats_extract_mib_stats(wmi_hdl, (((&raw mut (stats_param))) as *mut wmi_host_stats_event), ev, data);
    if (((0 as u32)) != (status)) {
        return status;
    }
    status = target_if_cp_stats_extract_pmf_bcn_protect_stats(wmi_hdl, (((&raw mut (stats_param))) as *mut wmi_host_stats_event), ev, data);
    if (((0 as u32)) != (status)) {
        return status;
    }
    status = target_if_cp_stats_extract_pdev_extd_stats(wmi_hdl, (((&raw mut (stats_param))) as *mut wmi_host_stats_event), ev, data);
    if (((0 as u32)) != (status)) {
        return status;
    }
    status = target_if_cp_stats_extract_vdev_extd_stats(wmi_hdl, (((&raw mut (stats_param))) as *mut wmi_host_stats_event), ev, data);
    if (((0 as u32)) != (status)) {
        return status;
    }
    status = target_if_extract_bcn_rssi_history(wmi_hdl, (((&raw mut (stats_param))) as *mut wmi_host_stats_event), ev, data);
    return status;
}

// source line 1087
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_mc_cp_get_mac_id(mut vdev_mlme: *mut vdev_mlme_obj) -> u8 {
    let mut mac_id: u8 = (0 as u8);
    if wlan_reg_is_24ghz_ch_freq((((*(((*((*(vdev_mlme)).vdev)).vdev_mlme).des_chan)).ch_freq) as u32)) {
        mac_id = (0 as u8);
    } else {
        mac_id = (0 as u8);
    }
    return mac_id;
}

// source line 1108
unsafe extern "C" fn target_if_mc_cp_stats_stats_event_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut datalen: u32) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut ev: *mut stats_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut stats_event);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut rx_ops: *mut wlan_lmac_if_cp_stats_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_cp_stats_rx_ops);
    '__lbl_end: {
        if (((!(!(scn).is_null()))) || ((!(!(data).is_null())))) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scn: 0x%pK, data: 0x%pK\0".as_ptr()) as *const u8), ((b"target_if_mc_cp_stats_stats_event_handler\0".as_ptr()) as *const u8), scn, data);
            return ((22 as i32)).wrapping_neg();
        }
        psoc = target_if_get_psoc_from_scn_hdl(scn);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"target_if_mc_cp_stats_stats_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        rx_ops = target_if_cp_stats_get_rx_ops(psoc);
        if (((!(!(rx_ops).is_null()))) || ((!(((*(rx_ops)).process_stats_event).is_some())))) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: callback not registered\0".as_ptr()) as *const u8), ((b"target_if_mc_cp_stats_stats_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
        if (!(!(wmi_handle).is_null())) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_mc_cp_stats_stats_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        ev = ((__qdf_mem_malloc((216u64), ((b"target_if_mc_cp_stats_stats_event_handler\0".as_ptr()) as *const u8), (((1140 as i32)) as u32))) as *mut stats_event);
        if (!(!(ev).is_null())) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: \0".as_ptr()) as *const u8), ((b"target_if_mc_cp_stats_stats_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        status = target_if_cp_stats_extract_event(wmi_handle, ev, data);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: extract event failed\0".as_ptr()) as *const u8), ((b"target_if_mc_cp_stats_stats_event_handler\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        status = (((*(rx_ops)).process_stats_event).unwrap_unchecked())(psoc, ev);
    } // label: end
    target_if_cp_stats_free_stats_event(ev);
    __qdf_mem_free(((ev) as *mut core::ffi::c_void));
    return qdf_status_to_os_return(status);
    0 as i32
}

// source line 1162
unsafe extern "C" fn target_if_mc_cp_stats_big_data_stats_event_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut datalen: u32) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut ev: big_data_stats_event = core::mem::zeroed::<big_data_stats_event>();
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut rx_ops: *mut wlan_lmac_if_cp_stats_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_cp_stats_rx_ops);
    '__lbl_end: {
        ev = { let mut __init: big_data_stats_event = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
        if (((!(!(scn).is_null()))) || ((!(!(data).is_null())))) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scn: 0x%pK, data: 0x%pK\0".as_ptr()) as *const u8), ((b"target_if_mc_cp_stats_big_data_stats_event_handler\0".as_ptr()) as *const u8), scn, data);
            return ((22 as i32)).wrapping_neg();
        }
        psoc = target_if_get_psoc_from_scn_hdl(scn);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"target_if_mc_cp_stats_big_data_stats_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        rx_ops = target_if_cp_stats_get_rx_ops(psoc);
        if (((!(!(rx_ops).is_null()))) || ((!(((*(rx_ops)).process_big_data_stats_event).is_some())))) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: callback not registered\0".as_ptr()) as *const u8), ((b"target_if_mc_cp_stats_big_data_stats_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
        if (!(!(wmi_handle).is_null())) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_mc_cp_stats_big_data_stats_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        status = wmi_extract_big_data_stats_param(wmi_handle, ((data) as *mut core::ffi::c_void), (((&raw mut (ev))) as *mut big_data_stats_event));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: extract event failed\0".as_ptr()) as *const u8), ((b"target_if_mc_cp_stats_big_data_stats_event_handler\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        status = (((*(rx_ops)).process_big_data_stats_event).unwrap_unchecked())(psoc, (((&raw mut (ev))) as *mut big_data_stats_event));
    } // label: end
    return qdf_status_to_os_return(status);
    0 as i32
}

// source line 1213
unsafe extern "C" fn target_if_cp_stats_send_big_data_stats_req(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut request_info) -> u32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut param: stats_request_params = { let mut __init: stats_request_params = core::mem::zeroed();
__init.stats_id = (0 as u32);
__init };
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null.\0".as_ptr()) as *const u8), ((b"target_if_cp_stats_send_big_data_stats_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (param).vdev_id = (((*(req)).vdev_id) as u8);
    return wmi_unified_big_data_stats_request_send(wmi_handle, (((&raw mut (param))) as *mut stats_request_params));
}

// source line 1234
unsafe extern "C" fn target_if_cp_stats_extract_peer_stats_event(mut wmi_hdl: *mut wmi_unified, mut ev: *mut stats_event, mut data: *mut u8) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut stats_param: wmi_host_stats_event = { let mut __init: wmi_host_stats_event = core::mem::zeroed();
__init.stats_id = (0 as u32);
__init };
    let mut peer_stats_info: *mut peer_stats_info_ext_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_stats_info_ext_event);
    let mut stats_info: wmi_host_peer_stats_info = { let mut __init: wmi_host_peer_stats_info = core::mem::zeroed();
__init };
    let mut peer_stats_info_size: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut tx_rate_count_idx: u32 = (0 as u32);
    let mut rx_rate_count_idx: u32 = (0 as u32);
    status = wmi_extract_peer_stats_param(wmi_hdl, ((data) as *mut core::ffi::c_void), (((&raw mut (stats_param))) as *mut wmi_host_stats_event));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer stats param extract failed: %d\0".as_ptr()) as *const u8), ((b"target_if_cp_stats_extract_peer_stats_event\0".as_ptr()) as *const u8), status);
        return status;
    }
    if (((stats_param).num_peer_stats_info_ext) == ((0 as u32))) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: num_peer_stats_info_ext is 0\0".as_ptr()) as *const u8), ((b"target_if_cp_stats_extract_peer_stats_event\0".as_ptr()) as *const u8));
        return status;
    }
    (*(ev)).num_peer_stats_info_ext = (stats_param).num_peer_stats_info_ext;
    peer_stats_info_size = (((((128u64)).wrapping_mul((((*(ev)).num_peer_stats_info_ext) as u64)))) as u32);
    (*(ev)).peer_stats_info_ext = ((__qdf_mem_malloc(((peer_stats_info_size) as u64), ((b"target_if_cp_stats_extract_peer_stats_event\0".as_ptr()) as *const u8), (((1260 as i32)) as u32))) as *mut peer_stats_info_ext_event);
    if (!(!((*(ev)).peer_stats_info_ext).is_null())) {
        (*(ev)).num_peer_stats_info_ext = (0 as u32);
        return (((2 as i32)) as u32);
    }
    peer_stats_info = (*(ev)).peer_stats_info_ext;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(ev)).num_peer_stats_info_ext))) { break '__kf_loop_1; }
            status = wmi_extract_peer_stats_info(wmi_hdl, ((data) as *mut core::ffi::c_void), ((i) as u32), (((&raw mut (stats_info))) as *mut wmi_host_peer_stats_info));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer stats info extract failed: %d\0".as_ptr()) as *const u8), ((b"target_if_cp_stats_extract_peer_stats_event\0".as_ptr()) as *const u8), status);
                target_if_cp_stats_free_peer_stats_info_ext(ev);
                return status;
            }
            qdf_mem_copy((((((&raw mut (*(peer_stats_info)).peer_macaddr)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((((&raw mut (stats_info).peer_macaddr)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((6u64)) as u32));
            (*(peer_stats_info)).tx_packets = (stats_info).tx_packets;
            (*(peer_stats_info)).tx_bytes = (stats_info).tx_bytes;
            (*(peer_stats_info)).rx_packets = (stats_info).rx_packets;
            (*(peer_stats_info)).rx_bytes = (stats_info).rx_bytes;
            (*(peer_stats_info)).tx_retries = (stats_info).tx_retries;
            (*(peer_stats_info)).tx_failed = (stats_info).tx_failed;
            (*(peer_stats_info)).tx_succeed = (stats_info).tx_succeed;
            (*(peer_stats_info)).rssi = (stats_info).peer_rssi;
            (*(peer_stats_info)).tx_rate = (stats_info).last_tx_bitrate_kbps;
            (*(peer_stats_info)).tx_rate_code = (stats_info).last_tx_rate_code;
            (*(peer_stats_info)).rx_rate = (stats_info).last_rx_bitrate_kbps;
            (*(peer_stats_info)).rx_rate_code = (stats_info).last_rx_rate_code;
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((8 as i32)))) { break '__kf_loop_2; }
                    (*((((&raw mut (*(peer_stats_info)).peer_rssi_per_chain)) as *mut i32)).wrapping_offset((j) as isize)) = (*((((&raw mut (stats_info).peer_rssi_per_chain)) as *mut i32)).wrapping_offset((j) as isize));
                }
            }
            if ((stats_info).num_tx_rate_counts) != 0 {
                (*(peer_stats_info)).num_tx_rate_counts = (stats_info).num_tx_rate_counts;
                status = wmi_extract_peer_tx_pkt_per_mcs(wmi_hdl, ((data) as *mut core::ffi::c_void), tx_rate_count_idx, (((&raw mut (stats_info))) as *mut wmi_host_peer_stats_info));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx rate count extract failed\0".as_ptr()) as *const u8), ((b"target_if_cp_stats_extract_peer_stats_event\0".as_ptr()) as *const u8));
                    target_if_cp_stats_free_peer_stats_info_ext(ev);
                    return status;
                }
                { let __old = tx_rate_count_idx; let __nv = __old.wrapping_add((*(peer_stats_info)).num_tx_rate_counts); tx_rate_count_idx = __nv; __nv };
                (*(peer_stats_info)).tx_pkt_per_mcs = (stats_info).tx_pkt_per_mcs;
                (stats_info).tx_pkt_per_mcs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
            }
            if ((stats_info).num_rx_rate_counts) != 0 {
                (*(peer_stats_info)).num_rx_rate_counts = (stats_info).num_rx_rate_counts;
                status = wmi_extract_peer_rx_pkt_per_mcs(wmi_hdl, ((data) as *mut core::ffi::c_void), rx_rate_count_idx, (((&raw mut (stats_info))) as *mut wmi_host_peer_stats_info));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rx rate count extract failed\0".as_ptr()) as *const u8), ((b"target_if_cp_stats_extract_peer_stats_event\0".as_ptr()) as *const u8));
                    target_if_cp_stats_free_peer_stats_info_ext(ev);
                    return status;
                }
                { let __old = rx_rate_count_idx; let __nv = __old.wrapping_add((*(peer_stats_info)).num_rx_rate_counts); rx_rate_count_idx = __nv; __nv };
                (*(peer_stats_info)).rx_pkt_per_mcs = (stats_info).rx_pkt_per_mcs;
                (stats_info).rx_pkt_per_mcs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
            }
            { let __old = peer_stats_info; let __nv = (__old).wrapping_offset(1); peer_stats_info = __nv; __old };
        }
    }
    return (0 as u32);
}

// source line 1348
unsafe extern "C" fn target_if_mc_cp_stats_peer_stats_info_event_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut datalen: u32) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut ev: stats_event = core::mem::zeroed::<stats_event>();
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut rx_ops: *mut wlan_lmac_if_cp_stats_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_cp_stats_rx_ops);
    '__lbl_end: {
        ev = { let mut __init: stats_event = core::mem::zeroed();
__init.num_pdev_stats = (0 as u32);
__init };
        if (((!(!(scn).is_null()))) || ((!(!(data).is_null())))) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scn: 0x%pK, data: 0x%pK\0".as_ptr()) as *const u8), ((b"target_if_mc_cp_stats_peer_stats_info_event_handler\0".as_ptr()) as *const u8), scn, data);
            return ((22 as i32)).wrapping_neg();
        }
        psoc = target_if_get_psoc_from_scn_hdl(scn);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"target_if_mc_cp_stats_peer_stats_info_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        rx_ops = target_if_cp_stats_get_rx_ops(psoc);
        if (((!(!(rx_ops).is_null()))) || ((!(((*(rx_ops)).process_stats_event).is_some())))) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: callback not registered\0".as_ptr()) as *const u8), ((b"target_if_mc_cp_stats_peer_stats_info_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
        if (!(!(wmi_handle).is_null())) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_mc_cp_stats_peer_stats_info_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        status = target_if_cp_stats_extract_peer_stats_event(wmi_handle, (((&raw mut (ev))) as *mut stats_event), data);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: extract event failed\0".as_ptr()) as *const u8), ((b"target_if_mc_cp_stats_peer_stats_info_event_handler\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        status = (((*(rx_ops)).process_stats_event).unwrap_unchecked())(psoc, (((&raw mut (ev))) as *mut stats_event));
    } // label: end
    target_if_cp_stats_free_stats_event((((&raw mut (ev))) as *mut stats_event));
    return qdf_status_to_os_return(status);
    0 as i32
}

// source line 1395
unsafe extern "C" fn target_if_cp_stats_inc_wake_lock_stats(mut reason: u32, mut stats: *mut wake_lock_stats, mut unspecified_wake_count: *mut u32) {
    match ((reason) as i128) {
        4294967295 => '__kf_sw_1: {
            { let __lp = (unspecified_wake_count) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(stats)).mgmt_assoc)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(stats)).mgmt_disassoc)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__kf_sw_1;
        },
        35 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(stats)).mgmt_assoc_resp)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__kf_sw_1;
        },
        36 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(stats)).mgmt_reassoc)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__kf_sw_1;
        },
        37 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(stats)).mgmt_reassoc_resp)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(stats)).mgmt_auth)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(stats)).mgmt_deauth)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__kf_sw_1;
        },
        38 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(stats)).mgmt_action)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(stats)).pno_match_wake_up_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__kf_sw_1;
        },
        33 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(stats)).pno_complete_wake_up_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(stats)).low_rssi_wake_up_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__kf_sw_1;
        },
        29 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(stats)).gscan_wake_up_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__kf_sw_1;
        },
        30 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(stats)).rssi_breach_wake_up_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__kf_sw_1;
        },
        41 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(stats)).oem_response_wake_up_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__kf_sw_1;
        },
        47 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(stats)).scan_11d)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__kf_sw_1;
        },
        46 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(stats)).pwr_save_fail_detected)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__kf_sw_1;
        },
        64 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(stats)).uc_drop_wake_up_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__kf_sw_1;
        },
        68 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(stats)).fatal_event_wake_up_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 1483
unsafe extern "C" fn target_if_register_big_data_event_handler(mut wmi_handle: *mut wmi_unified) -> u32 {
    return wmi_unified_register_event_handler(wmi_handle, (((240 as i32)) as u32), Some(target_if_mc_cp_stats_big_data_stats_event_handler), (0 as u8));
}

// source line 1492
unsafe extern "C" fn target_if_unregister_big_data_event_handler(mut wmi_handle: *mut wmi_unified) {
    wmi_unified_unregister_event_handler(wmi_handle, (((240 as i32)) as u32));
}

// source line 1499
unsafe extern "C" fn target_if_big_data_stats_register_tx_ops(mut cp_stats_tx_ops: *mut wlan_lmac_if_cp_stats_tx_ops) -> u32 {
    (*(cp_stats_tx_ops)).send_req_big_data_stats = Some(target_if_cp_stats_send_big_data_stats_req);
    return (0 as u32);
}

// source line 1508
unsafe extern "C" fn target_if_big_data_stats_unregister_tx_ops(mut cp_stats_tx_ops: *mut wlan_lmac_if_cp_stats_tx_ops) {
    (*(cp_stats_tx_ops)).send_req_big_data_stats = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut request_info) -> u32>::None);
}

// source line 1605
unsafe extern "C" fn target_if_register_inst_rssi_event_handler(mut wmi_handle: *mut wmi_unified) -> u32 {
    return (0 as u32);
}

// source line 1611
unsafe extern "C" fn target_if_unregister_inst_rssi_event_handler(mut wmi_handle: *mut wmi_unified) {
}

// source line 1617
unsafe extern "C" fn target_if_mc_cp_stats_register_event_handler(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut ret_val: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL!\0".as_ptr()) as *const u8), ((b"target_if_mc_cp_stats_register_event_handler\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_mc_cp_stats_register_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ret_val = wmi_unified_register_event_handler(wmi_handle, (((5 as i32)) as u32), Some(target_if_mc_cp_stats_stats_event_handler), (0 as u8));
    if (((0 as u32)) != (ret_val)) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register stats event cb\0".as_ptr()) as *const u8), ((b"target_if_mc_cp_stats_register_event_handler\0".as_ptr()) as *const u8));
    }
    ret_val = wmi_unified_register_event_handler(wmi_handle, (((167 as i32)) as u32), Some(target_if_mc_cp_stats_peer_stats_info_event_handler), (0 as u8));
    if (((0 as u32)) != (ret_val)) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register peer stats info event cb\0".as_ptr()) as *const u8), ((b"target_if_mc_cp_stats_register_event_handler\0".as_ptr()) as *const u8));
    }
    ret_val = target_if_register_big_data_event_handler(wmi_handle);
    if (((0 as u32)) != (ret_val)) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register big data stats info event cb\0".as_ptr()) as *const u8), ((b"target_if_mc_cp_stats_register_event_handler\0".as_ptr()) as *const u8));
    }
    ret_val = target_if_register_inst_rssi_event_handler(wmi_handle);
    if (((0 as u32)) != (ret_val)) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register inst rssi stats event cb\0".as_ptr()) as *const u8), ((b"target_if_mc_cp_stats_register_event_handler\0".as_ptr()) as *const u8));
    }
    return ret_val;
}

// source line 1660
unsafe extern "C" fn target_if_mc_cp_stats_unregister_event_handler(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL!\0".as_ptr()) as *const u8), ((b"target_if_mc_cp_stats_unregister_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_mc_cp_stats_unregister_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    target_if_unregister_inst_rssi_event_handler(wmi_handle);
    target_if_unregister_big_data_event_handler(wmi_handle);
    wmi_unified_unregister_event_handler(wmi_handle, (((167 as i32)) as u32));
    wmi_unified_unregister_event_handler(wmi_handle, (((5 as i32)) as u32));
    return (0 as u32);
}

// source line 1686
unsafe extern "C" fn get_stats_id(mut r#type: u32) -> u32 {
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            return (((65540 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((131076 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((1025 as i32)) as u32);
        },
        1 => '__kf_sw_1: {
            return (((106767 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((16512 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as u32);
}

// source line 1721
unsafe extern "C" fn target_if_cp_stats_send_stats_req(mut psoc: *mut wlan_objmgr_psoc, mut r#type: u32, mut req: *mut request_info) -> u32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut param: stats_request_params = { let mut __init: stats_request_params = core::mem::zeroed();
__init.stats_id = (0 as u32);
__init };
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null.\0".as_ptr()) as *const u8), ((b"target_if_cp_stats_send_stats_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (param).stats_id = get_stats_id(r#type);
    if wlan_cp_stats_is_bcn_rssi_history_report_cfg_enable(psoc) {
        { let __lp = ((&raw mut (param).stats_id)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((524288 as i32)) as u32))); *__lp = __nv; __nv };
    }
    (param).vdev_id = (((*(req)).vdev_id) as u8);
    (param).pdev_id = (((*(req)).pdev_id) as u8);
    if (((((1 as i32)) as u32)) == (r#type)) {
        (param).is_qmi_send_support = ((1 as i32)) != 0;
    }
    return wmi_unified_stats_request_send(wmi_handle, (((&raw mut (*(req)).peer_mac_addr)) as *mut u8), (((&raw mut (param))) as *mut stats_request_params));
}

// source line 1765
unsafe extern "C" fn target_if_set_pdev_stats_update_period(mut psoc: *mut wlan_objmgr_psoc, mut pdev_id: u8, mut val: u32) -> u32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut pdev_param: pdev_params = { let mut __init: pdev_params = core::mem::zeroed();
__init.param_id = (0 as u32);
__init };
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_set_pdev_stats_update_period\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (pdev_param).param_id = (((30 as i32)) as u32);
    (pdev_param).param_value = val;
    return wmi_unified_pdev_param_send(wmi_handle, (((&raw mut (pdev_param))) as *mut pdev_params), pdev_id);
}

// source line 1793
unsafe extern "C" fn target_if_mc_cp_stats_unregister_handlers(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut qdf_status: u32 = target_if_twt_session_params_unregister_evt_hdlr(psoc);
    if ((qdf_status) == ((0 as u32))) {
        qdf_status = target_if_mc_cp_stats_unregister_event_handler(psoc);
    }
    return qdf_status;
}

// source line 1813
unsafe extern "C" fn target_if_mc_cp_stats_register_handlers(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut qdf_status: u32 = target_if_mc_cp_stats_register_event_handler(psoc);
    if ((qdf_status) != ((0 as u32))) {
        return qdf_status;
    }
    qdf_status = target_if_twt_session_params_register_evt_hdlr(psoc);
    if ((qdf_status) != ((0 as u32))) {
        target_if_mc_cp_stats_unregister_event_handler(psoc);
    }
    return qdf_status;
}

// source line 1837
unsafe extern "C" fn target_if_cp_stats_send_peer_stats_req(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut request_info) -> u32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut param: peer_stats_request_params = { let mut __init: peer_stats_request_params = core::mem::zeroed();
__init.request_type = (0 as u32);
__init };
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null.\0".as_ptr()) as *const u8), ((b"target_if_cp_stats_send_peer_stats_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (param).request_type = (((1 as i32)) as u32);
    (param).vdev_id = (*(req)).vdev_id;
    qdf_mem_copy((((((&raw mut (param).peer_mac_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(req)).peer_mac_addr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    (param).reset_after_request = (0 as u32);
    return wmi_unified_peer_stats_request_send(wmi_handle, (((&raw mut (param))) as *mut peer_stats_request_params));
}

// source line 1859
unsafe extern "C" fn target_if_mc_cp_stats_register_tx_ops(mut tx_ops: *mut wlan_lmac_if_tx_ops) -> u32 {
    let mut cp_stats_tx_ops: *mut wlan_lmac_if_cp_stats_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_cp_stats_tx_ops);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: lmac tx ops is NULL!\0".as_ptr()) as *const u8), ((b"target_if_mc_cp_stats_register_tx_ops\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    cp_stats_tx_ops = (((&raw mut (*(tx_ops)).cp_stats_tx_ops)) as *mut wlan_lmac_if_cp_stats_tx_ops);
    if (!(!(cp_stats_tx_ops).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: lmac tx ops is NULL!\0".as_ptr()) as *const u8), ((b"target_if_mc_cp_stats_register_tx_ops\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(cp_stats_tx_ops)).inc_wake_lock_stats = Some(target_if_cp_stats_inc_wake_lock_stats);
    (*(cp_stats_tx_ops)).send_req_stats = Some(target_if_cp_stats_send_stats_req);
    (*(cp_stats_tx_ops)).set_pdev_stats_update_period = Some(target_if_set_pdev_stats_update_period);
    (*(cp_stats_tx_ops)).send_req_peer_stats = Some(target_if_cp_stats_send_peer_stats_req);
    target_if_big_data_stats_register_tx_ops(cp_stats_tx_ops);
    return (0 as u32);
}

// source line 1888
unsafe extern "C" fn target_if_mc_cp_stats_unregister_tx_ops(mut tx_ops: *mut wlan_lmac_if_tx_ops) -> u32 {
    let mut cp_stats_tx_ops: *mut wlan_lmac_if_cp_stats_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_cp_stats_tx_ops);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: lmac tx ops is NULL!\0".as_ptr()) as *const u8), ((b"target_if_mc_cp_stats_unregister_tx_ops\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    cp_stats_tx_ops = (((&raw mut (*(tx_ops)).cp_stats_tx_ops)) as *mut wlan_lmac_if_cp_stats_tx_ops);
    if (!(!(cp_stats_tx_ops).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: lmac tx ops is NULL!\0".as_ptr()) as *const u8), ((b"target_if_mc_cp_stats_unregister_tx_ops\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    target_if_big_data_stats_unregister_tx_ops(cp_stats_tx_ops);
    (*(cp_stats_tx_ops)).inc_wake_lock_stats = (Option::<unsafe extern "C" fn(u32, *mut wake_lock_stats, *mut u32)>::None);
    (*(cp_stats_tx_ops)).send_req_stats = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u32, *mut request_info) -> u32>::None);
    (*(cp_stats_tx_ops)).set_pdev_stats_update_period = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u8, u32) -> u32>::None);
    (*(cp_stats_tx_ops)).send_req_peer_stats = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut request_info) -> u32>::None);
    return (0 as u32);
}

// source line 1914
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_cp_stats_register_legacy_event_handler(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: lmac tx ops is NULL!\0".as_ptr()) as *const u8), ((b"target_if_cp_stats_register_legacy_event_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = target_if_mc_cp_stats_register_tx_ops(tx_ops);
    if (((0 as u32)) != (status)) {
        return status;
    }
    return target_if_mc_cp_stats_register_handlers(psoc);
}

// source line 1933
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_cp_stats_unregister_legacy_event_handler(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: lmac tx ops is NULL!\0".as_ptr()) as *const u8), ((b"target_if_cp_stats_unregister_legacy_event_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = target_if_mc_cp_stats_unregister_tx_ops(tx_ops);
    if (((0 as u32)) != (status)) {
        return status;
    }
    return target_if_mc_cp_stats_unregister_handlers(psoc);
}

