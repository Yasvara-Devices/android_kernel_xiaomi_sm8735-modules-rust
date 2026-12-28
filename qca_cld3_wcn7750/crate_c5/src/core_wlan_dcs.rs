// ===========================================================================
// LAYER 1: Module Core Logic — wlan_dcs
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/dcs/core/src/wlan_dcs.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 42
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dcs_get_pdev_private_obj(mut psoc: *mut wlan_objmgr_psoc, mut pdev_id: u32) -> *mut dcs_pdev_priv_obj {
    let mut dcs_psoc_obj: *mut dcs_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dcs_psoc_priv_obj);
    let mut dcs_pdev_priv: *mut dcs_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dcs_pdev_priv_obj);
    '__lbl_end: {
        dcs_pdev_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dcs_pdev_priv_obj);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"wlan_dcs_get_pdev_private_obj\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        dcs_psoc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((36 as i32)) as u32))) as *mut dcs_psoc_priv_obj);
        if (!(!(dcs_psoc_obj).is_null())) {
            qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dcs psoc object is null\0".as_ptr()) as *const u8), ((b"wlan_dcs_get_pdev_private_obj\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        if ((pdev_id) >= ((((3 as i32)) as u32))) {
            qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid pdev_id: %u\0".as_ptr()) as *const u8), ((b"wlan_dcs_get_pdev_private_obj\0".as_ptr()) as *const u8), pdev_id);
            break '__lbl_end;
        }
        dcs_pdev_priv = (((((((&raw mut (*(dcs_psoc_obj)).dcs_pdev_priv)) as *mut dcs_pdev_priv_obj)).wrapping_offset((pdev_id) as isize))) as *mut dcs_pdev_priv_obj);
    } // label: end
    return dcs_pdev_priv;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut dcs_pdev_priv_obj)
}

// source line 71
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dcs_attach(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut dcs_tx_ops: *mut wlan_target_if_dcs_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_target_if_dcs_tx_ops);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"wlan_dcs_attach\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    dcs_tx_ops = target_if_dcs_get_tx_ops(psoc);
    if (!(!(dcs_tx_ops).is_null())) {
        qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is null!\0".as_ptr()) as *const u8), ((b"wlan_dcs_attach\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(((*(dcs_tx_ops)).dcs_attach).is_some())) {
        qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dcs_attach function is null!\0".as_ptr()) as *const u8), ((b"wlan_dcs_attach\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    return (((*(dcs_tx_ops)).dcs_attach).unwrap_unchecked())(psoc);
}

// source line 94
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dcs_detach(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut dcs_tx_ops: *mut wlan_target_if_dcs_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_target_if_dcs_tx_ops);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"wlan_dcs_detach\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    dcs_tx_ops = target_if_dcs_get_tx_ops(psoc);
    if (!(!(dcs_tx_ops).is_null())) {
        qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is null!\0".as_ptr()) as *const u8), ((b"wlan_dcs_detach\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(((*(dcs_tx_ops)).dcs_detach).is_some())) {
        qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dcs_detach function is null!\0".as_ptr()) as *const u8), ((b"wlan_dcs_detach\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    return (((*(dcs_tx_ops)).dcs_detach).unwrap_unchecked())(psoc);
}

// source line 117
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dcs_cmd_send(mut psoc: *mut wlan_objmgr_psoc, mut pdev_id: u32, mut is_host_pdev_id: bool) -> u32 {
    let mut dcs_tx_ops: *mut wlan_target_if_dcs_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_target_if_dcs_tx_ops);
    let mut dcs_pdev_priv: *mut dcs_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dcs_pdev_priv_obj);
    let mut dcs_enable: u32 = 0 as u32;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"wlan_dcs_cmd_send\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    dcs_pdev_priv = wlan_dcs_get_pdev_private_obj(psoc, pdev_id);
    if (!(!(dcs_pdev_priv).is_null())) {
        qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dcs pdev private object is null\0".as_ptr()) as *const u8), ((b"wlan_dcs_cmd_send\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    dcs_enable = ((((((((*(dcs_pdev_priv)).dcs_host_params).dcs_enable) as i32)) & (((((*(dcs_pdev_priv)).dcs_host_params).dcs_enable_cfg) as i32)))) as u32);
    dcs_tx_ops = target_if_dcs_get_tx_ops(psoc);
    if ((!(dcs_tx_ops).is_null()) && (((*(dcs_tx_ops)).dcs_cmd_send).is_some())) {
        __qdf_trace_noop((((116 as i32)) as u32), ((b"dcs_enable: %u, pdev_id: %u\0".as_ptr()) as *const u8), dcs_enable, pdev_id);
        return (((*(dcs_tx_ops)).dcs_cmd_send).unwrap_unchecked())(psoc, pdev_id, is_host_pdev_id, dcs_enable);
    }
    return (0 as u32);
}

// source line 153
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dcs_get_trnsprt_switch_rjt_th_cu(mut psoc: *mut wlan_objmgr_psoc, mut pdev_id: u8) -> u32 {
    let mut dcs_pdev_priv: *mut dcs_pdev_priv_obj = wlan_dcs_get_pdev_private_obj(psoc, ((pdev_id) as u32));
    if (!(!(dcs_pdev_priv).is_null())) {
        qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dcs pdev private object is null\0".as_ptr()) as *const u8), ((b"dcs_get_trnsprt_switch_rjt_th_cu\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    return ((*(dcs_pdev_priv)).dcs_host_params).dcs_trnsprt_rjt_threshold_cu;
}

// source line 177
unsafe extern "C" fn wlan_get_dcs_mode(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u32) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mode: u32 = 0 as u32;
    let mut profile: u32 = (0 as u32);
    let mut dcs_mode: u32 = 0 as u32;
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, ((vdev_id) as u8), (((24 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        __qdf_trace_noop((((116 as i32)) as u32), ((b"Invalid vdev %d: \0".as_ptr()) as *const u8), vdev_id);
        return (((4 as i32)) as u32);
    }
    mode = wlan_vdev_mlme_get_opmode(vdev);
    if ((((mode) != ((((1 as i32)) as u32)))) && (((mode) != ((((3 as i32)) as u32))))) {
        wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
        __qdf_trace_noop((((116 as i32)) as u32), ((b"Invalid vdev opmode %d\0".as_ptr()) as *const u8), mode);
        return (((4 as i32)) as u32);
    }
    if ((mode) == ((((3 as i32)) as u32))) {
        dcs_mode = (((3 as i32)) as u32);
    }
    profile = wlan_mlme_get_ap_policy(vdev);
    wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
    if ((profile) == ((((3 as i32)) as u32))) {
        dcs_mode = (((2 as i32)) as u32);
    } else {
        if ((((profile) == ((((1 as i32)) as u32)))) || (((profile) == ((((2 as i32)) as u32))))) {
            dcs_mode = (((1 as i32)) as u32);
        } else {
            dcs_mode = (0 as u32);
        }
    }
    __qdf_trace_noop((((116 as i32)) as u32), ((b"vdev id %d dcs mode %d\0".as_ptr()) as *const u8), vdev_id, dcs_mode);
    return dcs_mode;
}

// source line 218
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_send_dcs_cmd_for_vdev(mut psoc: *mut wlan_objmgr_psoc, mut mac_id: u32, mut vdev_id: u8) -> u32 {
    let mut dcs_tx_ops: *mut wlan_target_if_dcs_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_target_if_dcs_tx_ops);
    let mut dcs_pdev_priv: *mut dcs_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dcs_pdev_priv_obj);
    let mut dcs_enable: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut mode: u32 = 0 as u32;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"wlan_send_dcs_cmd_for_vdev\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    dcs_pdev_priv = wlan_dcs_get_pdev_private_obj(psoc, mac_id);
    if (!(!(dcs_pdev_priv).is_null())) {
        qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dcs pdev private object is null\0".as_ptr()) as *const u8), ((b"wlan_send_dcs_cmd_for_vdev\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    mode = wlan_get_dcs_mode(psoc, ((vdev_id) as u32));
    if ((mode) >= ((((4 as i32)) as u32))) {
        qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid mode %d\0".as_ptr()) as *const u8), ((b"wlan_send_dcs_cmd_for_vdev\0".as_ptr()) as *const u8), mode);
        return (((29 as i32)) as u32);
    }
    dcs_enable = ((((((((*(dcs_pdev_priv)).dcs_host_params).dcs_enable) as i32)) & (((((*((((&raw mut ((*(dcs_pdev_priv)).dcs_host_params).dcs_enable_cfg_per_mode)) as *mut wlan_dcs_cfg)).wrapping_offset((mode) as isize))).val) as i32)))) as u32);
    dcs_tx_ops = target_if_dcs_get_tx_ops(psoc);
    if (((!(!(dcs_tx_ops).is_null()))) || ((!(((*(dcs_tx_ops)).dcs_cmd_send_for_vdev).is_some())))) {
        qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dcs_cmd_send_for_vdev tx_ops is null\0".as_ptr()) as *const u8), ((b"wlan_send_dcs_cmd_for_vdev\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    __qdf_trace_noop((((116 as i32)) as u32), ((b"vdev %d mode %d enable: %u pdev_id %u mode ini %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), mode, dcs_enable, mac_id, ((((*((((&raw mut ((*(dcs_pdev_priv)).dcs_host_params).dcs_enable_cfg_per_mode)) as *mut wlan_dcs_cfg)).wrapping_offset((mode) as isize))).val) as i32));
    status = (((*(dcs_tx_ops)).dcs_cmd_send_for_vdev).unwrap_unchecked())(psoc, vdev_id, dcs_enable);
    return status;
}

// source line 266
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_is_vdev_level_dcs_supported(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut dcs_tx_ops: *mut wlan_target_if_dcs_tx_ops = target_if_dcs_get_tx_ops(psoc);
    if (((!(!(dcs_tx_ops).is_null()))) || ((!(((*(dcs_tx_ops)).dcs_vdev_support).is_some())))) {
        qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dcs_vdev_support tx_ops is null\0".as_ptr()) as *const u8), ((b"wlan_is_vdev_level_dcs_supported\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (((*(dcs_tx_ops)).dcs_vdev_support).unwrap_unchecked())(psoc);
}

// source line 287
#[inline(always)]
unsafe extern "C" fn wlan_dcs_im_copy_stats(mut prev_stats: *mut wlan_host_dcs_im_tgt_stats, mut curr_stats: *mut wlan_host_dcs_im_tgt_stats) {
    if (((!(!(prev_stats).is_null()))) || ((!(!(curr_stats).is_null())))) {
        qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: previous or current stats is null\0".as_ptr()) as *const u8), ((b"wlan_dcs_im_copy_stats\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mem_copy(((prev_stats) as *mut core::ffi::c_void), ((curr_stats) as *const core::ffi::c_void), (((68u64)) as u32));
}

// source line 312
unsafe extern "C" fn wlan_dcs_im_print_stats(mut prev_stats: *mut wlan_host_dcs_im_tgt_stats, mut curr_stats: *mut wlan_host_dcs_im_tgt_stats, mut vdev_id: u8) {
    if (((!(!(prev_stats).is_null()))) || ((!(!(curr_stats).is_null())))) {
        qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: previous or current stats is null\0".as_ptr()) as *const u8), ((b"wlan_dcs_im_print_stats\0".as_ptr()) as *const u8));
        return;
    }
    __qdf_trace_noop((((116 as i32)) as u32), ((b"vdev %d: PREV:tsf %u Cnts:tx %u rx %u my_rx %u clr %u cyc %u clr_e %d ofdm %u cck %u\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(prev_stats)).reg_tsf32, ((*(prev_stats)).mib_stats).reg_tx_frame_cnt, ((*(prev_stats)).mib_stats).reg_rx_frame_cnt, (*(prev_stats)).my_bss_rx_cycle_count, ((*(prev_stats)).mib_stats).reg_rxclr_cnt, ((*(prev_stats)).mib_stats).reg_cycle_cnt, ((*(prev_stats)).mib_stats).reg_rxclr_ext_cnt, ((*(prev_stats)).mib_stats).reg_ofdm_phyerr_cnt, ((*(prev_stats)).mib_stats).reg_cck_phyerr_cnt);
    __qdf_trace_noop((((116 as i32)) as u32), ((b"CUR:tsf %u Cnts:tx %u rx %u my_rx %u clr %u cyc %u clr_e %d ofdm %u cck %u phy_e %u, lst ack %u Time: waste %u rx %u lst %u\0".as_ptr()) as *const u8), (*(curr_stats)).reg_tsf32, ((*(curr_stats)).mib_stats).reg_tx_frame_cnt, ((*(curr_stats)).mib_stats).reg_rx_frame_cnt, (*(curr_stats)).my_bss_rx_cycle_count, ((*(curr_stats)).mib_stats).reg_rxclr_cnt, ((*(curr_stats)).mib_stats).reg_cycle_cnt, ((*(curr_stats)).mib_stats).reg_rxclr_ext_cnt, ((*(curr_stats)).mib_stats).reg_ofdm_phyerr_cnt, ((*(curr_stats)).mib_stats).reg_cck_phyerr_cnt, (*(curr_stats)).phyerr_cnt, (*(curr_stats)).last_ack_rssi, (*(curr_stats)).tx_waste_time, (*(curr_stats)).rx_time, ((*(curr_stats)).mib_stats).listen_time);
}

// source line 358
unsafe extern "C" fn wlan_dcs_update_chan_util(mut p_dcs_im_stats: *mut pdev_dcs_im_stats, mut rx_cu: u32, mut tx_cu: u32, mut obss_rx_cu: u32, mut total_cu: u32, mut chan_nf: u32) {
    if !(p_dcs_im_stats).is_null() {
        ((*(p_dcs_im_stats)).dcs_ch_util_im_stats).rx_cu = rx_cu;
        ((*(p_dcs_im_stats)).dcs_ch_util_im_stats).tx_cu = tx_cu;
        ((*(p_dcs_im_stats)).dcs_ch_util_im_stats).obss_rx_cu = obss_rx_cu;
        ((*(p_dcs_im_stats)).dcs_ch_util_im_stats).total_cu = total_cu;
        ((*(p_dcs_im_stats)).dcs_ch_util_im_stats).chan_nf = chan_nf;
    }
}

// source line 392
unsafe extern "C" fn wlan_dcs_wlan_interference_get_stats_delta(mut curr_stats: *mut wlan_host_dcs_im_tgt_stats, mut prev_stats: *mut wlan_host_dcs_im_tgt_stats, mut dcs_host_params: *mut pdev_dcs_params, mut rxclr_delta: *mut u32, mut rxclr_ext_delta: *mut u32, mut tx_frame_delta: *mut u32, mut rx_frame_delta: *mut u32, mut cycle_count_delta: *mut u32, mut my_bss_rx_delta: *mut u32, mut reg_tsf_delta: *mut u32) -> u32 {
    if ((((((*(curr_stats)).mib_stats).listen_time) <= ((0 as i32)))) || ((((*(curr_stats)).reg_tsf32) <= ((*(prev_stats)).reg_tsf32)))) {
        if core::hint::unlikely((((*(dcs_host_params)).dcs_debug) >= ((((1 as i32)) as u32)))) {
            __qdf_trace_noop((((116 as i32)) as u32), ((b"ignoring due to negative TSF value: Listen time %u cur tsf %u prev %u\0".as_ptr()) as *const u8), ((*(curr_stats)).mib_stats).listen_time, (*(curr_stats)).reg_tsf32, (*(prev_stats)).reg_tsf32);
        }
        return (((16 as i32)) as u32);
    }
    (*(reg_tsf_delta)) = (((*(curr_stats)).reg_tsf32).wrapping_sub((*(prev_stats)).reg_tsf32));
    if ((((*(prev_stats)).mib_stats).reg_rxclr_cnt) > (((*(curr_stats)).mib_stats).reg_rxclr_cnt)) {
        if core::hint::unlikely((((*(dcs_host_params)).dcs_debug) >= ((((1 as i32)) as u32)))) {
            __qdf_trace_noop((((116 as i32)) as u32), ((b"ignoring due to negative rxclr count prev %u, cur %u\0".as_ptr()) as *const u8), ((*(prev_stats)).mib_stats).reg_rxclr_cnt, ((*(curr_stats)).mib_stats).reg_rxclr_cnt);
        }
        return (((16 as i32)) as u32);
    }
    (*(rxclr_delta)) = (if ((((*(curr_stats)).mib_stats).reg_rxclr_cnt) >= (((*(prev_stats)).mib_stats).reg_rxclr_cnt)) { ((((*(curr_stats)).mib_stats).reg_rxclr_cnt).wrapping_sub(((*(prev_stats)).mib_stats).reg_rxclr_cnt)) } else { ((((((*(curr_stats)).mib_stats).reg_rxclr_cnt).wrapping_add((4294967295 as u32)))).wrapping_sub(((*(prev_stats)).mib_stats).reg_rxclr_cnt)) });
    (*(rxclr_ext_delta)) = (if ((((*(curr_stats)).mib_stats).reg_rxclr_ext_cnt) >= (((*(prev_stats)).mib_stats).reg_rxclr_ext_cnt)) { ((((*(curr_stats)).mib_stats).reg_rxclr_ext_cnt).wrapping_sub(((*(prev_stats)).mib_stats).reg_rxclr_ext_cnt)) } else { ((((((*(curr_stats)).mib_stats).reg_rxclr_ext_cnt).wrapping_add((4294967295 as u32)))).wrapping_sub(((*(prev_stats)).mib_stats).reg_rxclr_ext_cnt)) });
    (*(tx_frame_delta)) = (if ((((*(curr_stats)).mib_stats).reg_tx_frame_cnt) >= (((*(prev_stats)).mib_stats).reg_tx_frame_cnt)) { ((((*(curr_stats)).mib_stats).reg_tx_frame_cnt).wrapping_sub(((*(prev_stats)).mib_stats).reg_tx_frame_cnt)) } else { ((((((*(curr_stats)).mib_stats).reg_tx_frame_cnt).wrapping_add((4294967295 as u32)))).wrapping_sub(((*(prev_stats)).mib_stats).reg_tx_frame_cnt)) });
    (*(rx_frame_delta)) = (if ((((*(curr_stats)).mib_stats).reg_rx_frame_cnt) >= (((*(prev_stats)).mib_stats).reg_rx_frame_cnt)) { ((((*(curr_stats)).mib_stats).reg_rx_frame_cnt).wrapping_sub(((*(prev_stats)).mib_stats).reg_rx_frame_cnt)) } else { ((((((*(curr_stats)).mib_stats).reg_rx_frame_cnt).wrapping_add((4294967295 as u32)))).wrapping_sub(((*(prev_stats)).mib_stats).reg_rx_frame_cnt)) });
    (*(cycle_count_delta)) = (if ((((*(curr_stats)).mib_stats).reg_cycle_cnt) >= (((*(prev_stats)).mib_stats).reg_cycle_cnt)) { ((((*(curr_stats)).mib_stats).reg_cycle_cnt).wrapping_sub(((*(prev_stats)).mib_stats).reg_cycle_cnt)) } else { ((((((*(curr_stats)).mib_stats).reg_cycle_cnt).wrapping_add((4294967295 as u32)))).wrapping_sub(((*(prev_stats)).mib_stats).reg_cycle_cnt)) });
    (*(my_bss_rx_delta)) = (if (((*(curr_stats)).my_bss_rx_cycle_count) >= ((*(prev_stats)).my_bss_rx_cycle_count)) { (((*(curr_stats)).my_bss_rx_cycle_count).wrapping_sub((*(prev_stats)).my_bss_rx_cycle_count)) } else { (((((*(curr_stats)).my_bss_rx_cycle_count).wrapping_add((4294967295 as u32)))).wrapping_sub((*(prev_stats)).my_bss_rx_cycle_count)) });
    return (0 as u32);
}

// source line 451
unsafe extern "C" fn wlan_dcs_get_intfr_detection_threshold(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut dcs_host_params: pdev_dcs_params) -> u32 {
    let mut mode: u32 = 0 as u32;
    if target_if_vdev_level_dcs_is_supported(psoc) {
        mode = wlan_get_dcs_mode(psoc, ((vdev_id) as u32));
        if ((mode) >= ((((4 as i32)) as u32))) {
            return (((*((((&raw mut (dcs_host_params).intfr_detection_threshold_per_mode)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32);
        }
        return (((*((((&raw mut (dcs_host_params).intfr_detection_threshold_per_mode)) as *mut u8)).wrapping_offset((mode) as isize))) as u32);
    } else {
        return (dcs_host_params).intfr_detection_threshold;
    }
    0 as u32
}

// source line 487
unsafe extern "C" fn wlan_dcs_wlan_interference_process(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut curr_stats: *mut wlan_host_dcs_im_tgt_stats, mut dcs_pdev_priv: *mut dcs_pdev_priv_obj) -> bool {
    let mut prev_stats: *mut wlan_host_dcs_im_tgt_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_host_dcs_im_tgt_stats);
    let mut dcs_host_params: pdev_dcs_params = core::mem::zeroed::<pdev_dcs_params>();
    let mut p_dcs_im_stats: *mut pdev_dcs_im_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_dcs_im_stats);
    let mut start_dcs_cbk_handler: bool = false;
    let mut intfr_detection_threshold: u32 = 0 as u32;
    let mut reg_tsf_delta: u32 = 0 as u32;
    let mut scaled_reg_tsf_delta: u32 = 0 as u32;
    let mut rxclr_delta: u32 = 0 as u32;
    let mut rxclr_ext_delta: u32 = 0 as u32;
    let mut cycle_count_delta: u32 = 0 as u32;
    let mut scaled_cycle_count_delta: u32 = 0 as u32;
    let mut tx_frame_delta: u32 = 0 as u32;
    let mut rx_frame_delta: u32 = 0 as u32;
    let mut my_bss_rx_delta: u32 = 0 as u32;
    let mut reg_total_cu: u32 = 0 as u32;
    let mut reg_tx_cu: u32 = 0 as u32;
    let mut reg_rx_cu: u32 = 0 as u32;
    let mut obss_rx_cu: u32 = 0 as u32;
    let mut reg_unused_cu: u32 = 0 as u32;
    let mut rx_time_cu: u32 = 0 as u32;
    let mut reg_ofdm_phyerr_delta: u32 = 0 as u32;
    let mut reg_cck_phyerr_delta: u32 = 0 as u32;
    let mut reg_ofdm_phyerr_cu: u32 = 0 as u32;
    let mut ofdm_phy_err_rate: u32 = 0 as u32;
    let mut cck_phy_err_rate: u32 = 0 as u32;
    let mut max_phy_err_rate: u32 = 0 as u32;
    let mut max_phy_err_count: u32 = 0 as u32;
    let mut total_wasted_cu: u32 = 0 as u32;
    let mut wasted_tx_cu: u32 = 0 as u32;
    let mut tx_err: u32 = 0 as u32;
    let mut too_many_phy_errors: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut print_stats: bool = false;
    let mut p_user_stats: *mut wlan_host_dcs_im_user_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_host_dcs_im_user_stats);
    '__lbl_end: {
        '__lbl_copy_stats: {
            start_dcs_cbk_handler = ((0 as i32)) != 0;
            reg_tsf_delta = (0 as u32);
            rxclr_delta = (0 as u32);
            rxclr_ext_delta = (0 as u32);
            cycle_count_delta = (0 as u32);
            tx_frame_delta = (0 as u32);
            rx_frame_delta = (0 as u32);
            my_bss_rx_delta = (0 as u32);
            reg_total_cu = (0 as u32);
            reg_tx_cu = (0 as u32);
            reg_rx_cu = (0 as u32);
            obss_rx_cu = (0 as u32);
            reg_unused_cu = (0 as u32);
            rx_time_cu = (0 as u32);
            reg_ofdm_phyerr_delta = (0 as u32);
            reg_cck_phyerr_delta = (0 as u32);
            reg_ofdm_phyerr_cu = (0 as u32);
            ofdm_phy_err_rate = (0 as u32);
            cck_phy_err_rate = (0 as u32);
            max_phy_err_rate = (0 as u32);
            max_phy_err_count = (0 as u32);
            total_wasted_cu = (0 as u32);
            wasted_tx_cu = (0 as u32);
            tx_err = (0 as u32);
            too_many_phy_errors = (0 as u32);
            print_stats = ((1 as i32)) != 0;
            if (!(!(curr_stats).is_null())) {
                qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: curr_stats is NULL\0".as_ptr()) as *const u8), ((b"wlan_dcs_wlan_interference_process\0".as_ptr()) as *const u8));
                break '__lbl_end;
            }
            if (!(!(dcs_pdev_priv).is_null())) {
                qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dcs pdev private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_dcs_wlan_interference_process\0".as_ptr()) as *const u8));
                break '__lbl_end;
            }
            dcs_host_params = (*(dcs_pdev_priv)).dcs_host_params;
            p_dcs_im_stats = (((&raw mut (*(dcs_pdev_priv)).dcs_im_stats)) as *mut pdev_dcs_im_stats);
            prev_stats = (((&raw mut ((*(dcs_pdev_priv)).dcs_im_stats).prev_dcs_im_stats)) as *mut wlan_host_dcs_im_tgt_stats);
            if core::hint::unlikely((((dcs_host_params).dcs_debug) >= ((((2 as i32)) as u32)))) {
                wlan_dcs_im_print_stats(prev_stats, curr_stats, vdev_id);
            }
            status = wlan_dcs_wlan_interference_get_stats_delta(curr_stats, prev_stats, (((&raw mut (dcs_host_params))) as *mut pdev_dcs_params), (((&raw mut (rxclr_delta))) as *mut u32), (((&raw mut (rxclr_ext_delta))) as *mut u32), (((&raw mut (tx_frame_delta))) as *mut u32), (((&raw mut (rx_frame_delta))) as *mut u32), (((&raw mut (cycle_count_delta))) as *mut u32), (((&raw mut (my_bss_rx_delta))) as *mut u32), (((&raw mut (reg_tsf_delta))) as *mut u32));
            if (((0 as u32)) != (status)) {
                if core::hint::unlikely((((dcs_host_params).dcs_debug) == ((((1 as i32)) as u32)))) {
                    wlan_dcs_im_print_stats(prev_stats, curr_stats, vdev_id);
                }
                break '__lbl_copy_stats;
            }
            if ((cycle_count_delta) < (rxclr_delta)) {
                if core::hint::unlikely((((dcs_host_params).dcs_debug) >= ((((1 as i32)) as u32)))) {
                    __qdf_trace_noop((((116 as i32)) as u32), ((b"cycle count %d is less than rxclr_delta %d, need to investigate!!\0".as_ptr()) as *const u8), cycle_count_delta, rxclr_delta);
                }
                break '__lbl_copy_stats;
            }
            if core::hint::unlikely((((dcs_host_params).dcs_debug) >= ((((2 as i32)) as u32)))) {
                __qdf_trace_noop((((116 as i32)) as u32), ((b"Deltas: rxclr %u rxclr_ext %u tx_frame %u rx_frame %u cycle_cnt %u my_bss_rx %u reg_tsf %u\0".as_ptr()) as *const u8), rxclr_delta, rxclr_ext_delta, tx_frame_delta, rx_frame_delta, cycle_count_delta, my_bss_rx_delta, reg_tsf_delta);
            }
            wlan_dcs_pdev_obj_lock(dcs_pdev_priv);
            if (((*(dcs_pdev_priv)).dcs_host_params).user_request_count) != 0 {
                p_user_stats = (((&raw mut (*(p_dcs_im_stats)).user_dcs_im_stats)) as *mut wlan_host_dcs_im_user_stats);
                { let __lp = ((&raw mut (*(p_user_stats)).cycle_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(cycle_count_delta); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (*(p_user_stats)).rxclr_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(rxclr_delta); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (*(p_user_stats)).rx_frame_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(rx_frame_delta); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (*(p_user_stats)).my_bss_rx_cycle_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(my_bss_rx_delta); *__lp = __nv; __nv };
                if (((((0 as u32)) == ((*(p_user_stats)).max_rssi))) && ((((0 as u32)) == ((*(p_user_stats)).min_rssi)))) {
                    (*(p_user_stats)).max_rssi = (*(curr_stats)).last_ack_rssi;
                    (*(p_user_stats)).min_rssi = (*(curr_stats)).last_ack_rssi;
                } else {
                    if (((*(curr_stats)).last_ack_rssi) > ((*(p_user_stats)).max_rssi)) {
                        (*(p_user_stats)).max_rssi = (*(curr_stats)).last_ack_rssi;
                    }
                    if (((*(curr_stats)).last_ack_rssi) < ((*(p_user_stats)).min_rssi)) {
                        (*(p_user_stats)).min_rssi = (*(curr_stats)).last_ack_rssi;
                    }
                }
                { let __lp = ((&raw mut ((*(dcs_pdev_priv)).dcs_host_params).user_request_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                if (((0 as u32)) == (((*(dcs_pdev_priv)).dcs_host_params).user_request_count)) {
                    ((*(dcs_pdev_priv)).dcs_host_params).notify_user = (((1 as i32)) as u8);
                }
            }
            wlan_dcs_pdev_obj_unlock(dcs_pdev_priv);
            scaled_cycle_count_delta = ((cycle_count_delta) >> (((8 as i32)) as u32));
            scaled_reg_tsf_delta = ((reg_tsf_delta) >> (((8 as i32)) as u32));
            if (((!((scaled_cycle_count_delta) != 0))) || ((!((scaled_reg_tsf_delta) != 0)))) {
                if core::hint::unlikely((((dcs_host_params).dcs_debug) >= ((((1 as i32)) as u32)))) {
                    __qdf_trace_noop((((116 as i32)) as u32), ((b"cycle count %d or TSF %d is NULL --Investigate--\0".as_ptr()) as *const u8), scaled_cycle_count_delta, scaled_reg_tsf_delta);
                }
                break '__lbl_copy_stats;
            }
            reg_total_cu = { let __a: u32 = ((((rxclr_delta) >> (((8 as i32)) as u32))).wrapping_mul((((100 as i32)) as u32))); let __b: u32 = scaled_cycle_count_delta; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            reg_tx_cu = { let __a: u32 = ((((tx_frame_delta) >> (((8 as i32)) as u32))).wrapping_mul((((100 as i32)) as u32))); let __b: u32 = scaled_cycle_count_delta; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            reg_rx_cu = { let __a: u32 = ((((rx_frame_delta) >> (((8 as i32)) as u32))).wrapping_mul((((100 as i32)) as u32))); let __b: u32 = scaled_cycle_count_delta; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            rx_time_cu = { let __a: u32 = (((((*(curr_stats)).rx_time) >> (((8 as i32)) as u32))).wrapping_mul((((100 as i32)) as u32))); let __b: u32 = scaled_reg_tsf_delta; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            obss_rx_cu = { let __a: u32 = ((((((rx_frame_delta).wrapping_sub(my_bss_rx_delta))) >> (((8 as i32)) as u32))).wrapping_mul((((100 as i32)) as u32))); let __b: u32 = scaled_cycle_count_delta; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            wlan_dcs_update_chan_util(p_dcs_im_stats, reg_rx_cu, reg_tx_cu, obss_rx_cu, reg_total_cu, (*(curr_stats)).chan_nf);
            if ((rx_time_cu) > (reg_rx_cu)) {
                rx_time_cu = reg_rx_cu;
            }
            if core::hint::unlikely((((dcs_host_params).dcs_debug) >= ((((2 as i32)) as u32)))) {
                __qdf_trace_noop((((116 as i32)) as u32), ((b"total_cu: %u, tx_cu: %u, rx_cu: %u, rx_time_cu: %u, obss_rx_cu: %u dcs_algorithm: %d\0".as_ptr()) as *const u8), reg_total_cu, reg_tx_cu, reg_rx_cu, rx_time_cu, obss_rx_cu, (((dcs_host_params).dcs_algorithm_process) as i32));
            }
            if (!((dcs_host_params).dcs_algorithm_process)) {
                if core::hint::unlikely((((dcs_host_params).dcs_debug) >= ((((1 as i32)) as u32)))) {
                    __qdf_trace_noop_ret((((116 as i32)) as u32), ((b"skip as dcs_algorithm_process disabled\0".as_ptr()) as *const u8));
                }
                break '__lbl_copy_stats;
            }
            wasted_tx_cu = { let __a: u32 = (((((*(curr_stats)).tx_waste_time) >> (((8 as i32)) as u32))).wrapping_mul((((100 as i32)) as u32))); let __b: u32 = scaled_reg_tsf_delta; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            if ((reg_tx_cu) < (wasted_tx_cu)) {
                wasted_tx_cu = reg_tx_cu;
            }
            tx_err = (if (((reg_tx_cu) != 0) && ((wasted_tx_cu) != 0)) { { let __a: u32 = ((wasted_tx_cu).wrapping_mul((((100 as i32)) as u32))); let __b: u32 = reg_tx_cu; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b } } else { (0 as u32) });
            reg_unused_cu = (if ((reg_total_cu) >= (((reg_tx_cu).wrapping_add(rx_time_cu)))) { ((reg_total_cu).wrapping_sub(((reg_tx_cu).wrapping_add(rx_time_cu)))) } else { (0 as u32) });
            total_wasted_cu = ((reg_unused_cu).wrapping_add(wasted_tx_cu));
            if core::hint::unlikely(((((*(curr_stats)).mib_stats).reg_ofdm_phyerr_cnt) < (((*(prev_stats)).mib_stats).reg_ofdm_phyerr_cnt))) {
                reg_ofdm_phyerr_delta = ((*(curr_stats)).mib_stats).reg_ofdm_phyerr_cnt;
            } else {
                reg_ofdm_phyerr_delta = ((((*(curr_stats)).mib_stats).reg_ofdm_phyerr_cnt).wrapping_sub(((*(prev_stats)).mib_stats).reg_ofdm_phyerr_cnt));
            }
            if core::hint::unlikely(((((*(curr_stats)).mib_stats).reg_cck_phyerr_cnt) < (((*(prev_stats)).mib_stats).reg_cck_phyerr_cnt))) {
                reg_cck_phyerr_delta = ((*(curr_stats)).mib_stats).reg_cck_phyerr_cnt;
            } else {
                reg_cck_phyerr_delta = ((((*(curr_stats)).mib_stats).reg_cck_phyerr_cnt).wrapping_sub(((*(prev_stats)).mib_stats).reg_cck_phyerr_cnt));
            }
            reg_ofdm_phyerr_cu = ((reg_ofdm_phyerr_delta).wrapping_mul((dcs_host_params).phy_err_penalty));
            { let __old = total_wasted_cu; let __nv = __old.wrapping_add((if ((reg_ofdm_phyerr_cu) > ((0 as u32))) { { let __a: u32 = ((((reg_ofdm_phyerr_cu) >> (((8 as i32)) as u32))).wrapping_mul((((100 as i32)) as u32))); let __b: u32 = scaled_reg_tsf_delta; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b } } else { (0 as u32) })); total_wasted_cu = __nv; __nv };
            ofdm_phy_err_rate = { let __a: u32 = ((((*(curr_stats)).mib_stats).reg_ofdm_phyerr_cnt).wrapping_mul((((1000 as i32)) as u32))); let __b: u32 = ((((*(curr_stats)).mib_stats).listen_time) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            cck_phy_err_rate = { let __a: u32 = ((((*(curr_stats)).mib_stats).reg_cck_phyerr_cnt).wrapping_mul((((1000 as i32)) as u32))); let __b: u32 = ((((*(curr_stats)).mib_stats).listen_time) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            max_phy_err_rate = (if ((ofdm_phy_err_rate) > (cck_phy_err_rate)) { ofdm_phy_err_rate } else { cck_phy_err_rate });
            max_phy_err_count = (if ((((*(curr_stats)).mib_stats).reg_ofdm_phyerr_cnt) > (((*(curr_stats)).mib_stats).reg_cck_phyerr_cnt)) { ((*(curr_stats)).mib_stats).reg_ofdm_phyerr_cnt } else { ((*(curr_stats)).mib_stats).reg_cck_phyerr_cnt });
            if core::hint::unlikely((((dcs_host_params).dcs_debug) >= ((((2 as i32)) as u32)))) {
                __qdf_trace_noop((((116 as i32)) as u32), ((b"unused_cu %u, ofdm_phyerr_delta %u, cck_phyerr_delta %u, ofdm_phyerr_cu %u\0".as_ptr()) as *const u8), reg_unused_cu, reg_ofdm_phyerr_delta, reg_cck_phyerr_delta, reg_ofdm_phyerr_cu);
                __qdf_trace_noop((((116 as i32)) as u32), ((b"wasted_cu %u, ofdm_err %u, cck_err %u, ofdm_error_cu %u, max err: rate %u cnt %d\0".as_ptr()) as *const u8), total_wasted_cu, ofdm_phy_err_rate, cck_phy_err_rate, { let __a: u32 = ((((*(curr_stats)).mib_stats).reg_ofdm_phyerr_cnt).wrapping_mul((((100 as i32)) as u32))); let __b: u32 = ((((*(curr_stats)).mib_stats).listen_time) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }, max_phy_err_rate, max_phy_err_count);
            }
            if ((((((max_phy_err_rate) >= ((dcs_host_params).phy_err_threshold))) && (((max_phy_err_count) > ((dcs_host_params).phy_err_threshold))))) || ((((*(curr_stats)).phyerr_cnt) > ((dcs_host_params).radar_err_threshold)))) {
                too_many_phy_errors = (((1 as i32)) as u32);
            }
            if policy_mgr_is_vdev_ll_lt_sap(psoc, ((vdev_id) as u32)) {
                wlan_ll_sap_set_cur_freq_unused_cu(psoc, vdev_id, reg_unused_cu);
            }
            if ((reg_unused_cu) >= ((dcs_host_params).coch_intfr_threshold)) {
                { let __lp = ((&raw mut (*(p_dcs_im_stats)).im_intfr_cnt)) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add((((2 as i32)) as u8)); *__lp = __nv; __nv };
            } else {
                if (((too_many_phy_errors) != 0) && (((((((total_wasted_cu) > ((((dcs_host_params).coch_intfr_threshold).wrapping_add((((10 as i32)) as u32)))))) && (((((reg_tx_cu).wrapping_add(reg_rx_cu))) > ((dcs_host_params).user_max_cu))))) || (((((reg_tx_cu) > ((((30 as i32)) as u32)))) && (((tx_err) >= ((dcs_host_params).tx_err_threshold)))))))) {
                    { let __lp = ((&raw mut (*(p_dcs_im_stats)).im_intfr_cnt)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                } else {
                    print_stats = ((0 as i32)) != 0;
                }
            }
            intfr_detection_threshold = wlan_dcs_get_intfr_detection_threshold(psoc, vdev_id, dcs_host_params);
            if (((((print_stats) as i32)) != 0) && (core::hint::unlikely((((dcs_host_params).dcs_debug) >= ((((1 as i32)) as u32)))))) {
                __qdf_trace_noop_ret((((116 as i32)) as u32), ((b"intfr_th %u phy_err_th %u radar_err_th %u usr_max_cu %u tx_err_th %u intfr_detection_th %u detection_win %u\0".as_ptr()) as *const u8), (dcs_host_params).coch_intfr_threshold, (dcs_host_params).phy_err_threshold, (dcs_host_params).radar_err_threshold, (dcs_host_params).user_max_cu, (dcs_host_params).tx_err_threshold, intfr_detection_threshold, (dcs_host_params).intfr_detection_window);
                __qdf_trace_noop((((116 as i32)) as u32), ((b"vdev %d, unused cu: %u: Scaled: rx_clr %u tx_cu %u rx_t_cu %u cc %u, orig: cu %u tx_cu %u rx_t_cu %u cc %u\0".as_ptr()) as *const u8), ((vdev_id) as i32), reg_unused_cu, reg_total_cu, reg_tx_cu, rx_time_cu, scaled_cycle_count_delta, rxclr_delta, tx_frame_delta, (*(curr_stats)).rx_time, cycle_count_delta);
                __qdf_trace_noop((((116 as i32)) as u32), ((b"phyerr %u: ofdm %u cck %u listen time %u, phyerr cnt %u, rx_cu %u wasted_cu %u tx_err %u intfr_cnt %d samp_cnt %d\0".as_ptr()) as *const u8), too_many_phy_errors, ((*(curr_stats)).mib_stats).reg_ofdm_phyerr_cnt, ((*(curr_stats)).mib_stats).reg_cck_phyerr_cnt, ((*(curr_stats)).mib_stats).listen_time, (*(curr_stats)).phyerr_cnt, reg_rx_cu, total_wasted_cu, tx_err, (((*(p_dcs_im_stats)).im_intfr_cnt) as i32), (((*(p_dcs_im_stats)).im_samp_cnt) as i32));
            } else {
                if core::hint::unlikely((((dcs_host_params).dcs_debug) >= ((((2 as i32)) as u32)))) {
                    __qdf_trace_noop((((116 as i32)) as u32), ((b"intfr_detection_th %u detection_win %u, intfr cnt %d sample cnt %d\0".as_ptr()) as *const u8), intfr_detection_threshold, (dcs_host_params).intfr_detection_window, (((*(p_dcs_im_stats)).im_intfr_cnt) as i32), (((*(p_dcs_im_stats)).im_samp_cnt) as i32));
                }
            }
            if (((((*(p_dcs_im_stats)).im_intfr_cnt) as u32)) >= (intfr_detection_threshold)) {
                (*(p_dcs_im_stats)).im_intfr_cnt = (0 as u8);
                (*(p_dcs_im_stats)).im_samp_cnt = (0 as u8);
                start_dcs_cbk_handler = ((1 as i32)) != 0;
            } else {
                if (((!(((*(p_dcs_im_stats)).im_intfr_cnt) != 0))) || ((((((*(p_dcs_im_stats)).im_samp_cnt) as u32)) >= ((dcs_host_params).intfr_detection_window)))) {
                    (*(p_dcs_im_stats)).im_intfr_cnt = (0 as u8);
                    (*(p_dcs_im_stats)).im_samp_cnt = (0 as u8);
                }
            }
            { let __lp = ((&raw mut (*(p_dcs_im_stats)).im_samp_cnt)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        } // label: copy_stats
        wlan_dcs_im_copy_stats(prev_stats, curr_stats);
    } // label: end
    return start_dcs_cbk_handler;
    false
}

// source line 831
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dcs_disable_timer_fn(mut dcs_timer_args: *mut core::ffi::c_void) {
    let mut dcs_timer_args_ctx: *mut pdev_dcs_timer_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_dcs_timer_args);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev_id: u32 = 0 as u32;
    let mut dcs_psoc_priv: *mut dcs_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dcs_psoc_priv_obj);
    let mut dcs_pdev_priv: *mut dcs_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dcs_pdev_priv_obj);
    if (!(!(dcs_timer_args).is_null())) {
        qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dcs timer args is null\0".as_ptr()) as *const u8), ((b"wlan_dcs_disable_timer_fn\0".as_ptr()) as *const u8));
        return;
    }
    dcs_timer_args_ctx = ((dcs_timer_args) as *mut pdev_dcs_timer_args);
    psoc = (*(dcs_timer_args_ctx)).psoc;
    pdev_id = (*(dcs_timer_args_ctx)).pdev_id;
    dcs_psoc_priv = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((36 as i32)) as u32))) as *mut dcs_psoc_priv_obj);
    if (!(!(dcs_psoc_priv).is_null())) {
        qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dcs psoc private object is null\0".as_ptr()) as *const u8), ((b"wlan_dcs_disable_timer_fn\0".as_ptr()) as *const u8));
        return;
    }
    dcs_pdev_priv = (((((((&raw mut (*(dcs_psoc_priv)).dcs_pdev_priv)) as *mut dcs_pdev_priv_obj)).wrapping_offset((pdev_id) as isize))) as *mut dcs_pdev_priv_obj);
    ((*(dcs_pdev_priv)).dcs_freq_ctrl_params).disable_delay_process = ((0 as i32)) != 0;
    qdf_trace_msg((((116 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: pdev %d dcs disable timeout, enable dcs detection again\0".as_ptr()) as *const u8), ((b"wlan_dcs_disable_timer_fn\0".as_ptr()) as *const u8), pdev_id);
    wlan_dcs_set_algorithm_process(psoc, pdev_id, ((1 as i32)) != 0);
}

// source line 864
unsafe extern "C" fn wlan_dcs_is_vdev_ll_lt_sap(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u32) -> bool {
    return policy_mgr_is_vdev_ll_lt_sap(psoc, vdev_id);
}

// source line 884
unsafe extern "C" fn wlan_dcs_frequency_control(mut psoc: *mut wlan_objmgr_psoc, mut dcs_pdev_priv: *mut dcs_pdev_priv_obj, mut event: *mut wlan_host_dcs_event) {
    let mut dcs_psoc_priv: *mut dcs_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dcs_psoc_priv_obj);
    let mut dcs_freq_ctrl_params: *mut pdev_dcs_freq_ctrl_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_dcs_freq_ctrl_params);
    let mut timestamp_pos: u8 = 0 as u8;
    let mut current_time: u64 = 0 as u64;
    let mut delta_pos: u8 = 0 as u8;
    let mut delta_time: u64 = 0 as u64;
    let mut disable_dcs_sometime: bool = ((0 as i32)) != 0;
    let mut param: dcs_param = core::mem::zeroed::<dcs_param>();
    if (((((!(!(psoc).is_null()))) || ((!(!(dcs_pdev_priv).is_null()))))) || ((!(!(event).is_null())))) {
        qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc or dcs_pdev_priv or event is null\0".as_ptr()) as *const u8), ((b"wlan_dcs_frequency_control\0".as_ptr()) as *const u8));
        return;
    }
    dcs_freq_ctrl_params = (((&raw mut (*(dcs_pdev_priv)).dcs_freq_ctrl_params)) as *mut pdev_dcs_freq_ctrl_params);
    if (*(dcs_freq_ctrl_params)).disable_delay_process {
        qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: In the process of dcs disable, shouldn't go to here\0".as_ptr()) as *const u8), ((b"wlan_dcs_frequency_control\0".as_ptr()) as *const u8));
        return;
    }
    current_time = qdf_get_system_timestamp();
    if (((((*(dcs_freq_ctrl_params)).dcs_happened_count) >= ((((*(dcs_freq_ctrl_params)).disable_threshold_per_5mins) as u64)))) && ((!(wlan_dcs_is_vdev_ll_lt_sap(psoc, ((((*(event)).dcs_param).vdev_id) as u32)))))) {
        delta_pos = (((((*(dcs_freq_ctrl_params)).dcs_happened_count).wrapping_sub((((*(dcs_freq_ctrl_params)).disable_threshold_per_5mins) as u64)))) as u8);
        delta_pos = (({ let __a: i32 = ((delta_pos) as i32); let __b: i32 = (10 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u8);
        delta_time = ((current_time).wrapping_sub((*((((&raw mut (*(dcs_freq_ctrl_params)).timestamp)) as *mut u64)).wrapping_offset((delta_pos) as isize))));
        if ((delta_time) < ((((300000 as i32)) as u64))) {
            disable_dcs_sometime = ((1 as i32)) != 0;
        }
    }
    if (!(disable_dcs_sometime)) {
        timestamp_pos = (({ let __a: u64 = (*(dcs_freq_ctrl_params)).dcs_happened_count; let __b: u64 = (((10 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u8);
        (*((((&raw mut (*(dcs_freq_ctrl_params)).timestamp)) as *mut u64)).wrapping_offset((timestamp_pos) as isize)) = current_time;
        { let __lp = ((&raw mut (*(dcs_freq_ctrl_params)).dcs_happened_count)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    wlan_dcs_set_algorithm_process(psoc, ((*(event)).dcs_param).pdev_id, ((0 as i32)) != 0);
    if disable_dcs_sometime {
        (*(dcs_freq_ctrl_params)).disable_delay_process = ((1 as i32)) != 0;
        ((*(dcs_pdev_priv)).dcs_timer_args).psoc = psoc;
        ((*(dcs_pdev_priv)).dcs_timer_args).pdev_id = ((*(event)).dcs_param).pdev_id;
        qdf_timer_start((((&raw mut (*(dcs_pdev_priv)).dcs_disable_timer)) as *mut __qdf_timer_t), ((((((((*(dcs_pdev_priv)).dcs_freq_ctrl_params).restart_delay).wrapping_mul((((60 as i32)) as u32)))).wrapping_mul((((1000 as i32)) as u32)))) as i32));
        qdf_trace_msg((((116 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: vdev %d start dcs disable timer\0".as_ptr()) as *const u8), ((b"wlan_dcs_frequency_control\0".as_ptr()) as *const u8), ((((*(event)).dcs_param).vdev_id) as i32));
    } else {
        dcs_psoc_priv = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((36 as i32)) as u32))) as *mut dcs_psoc_priv_obj);
        if (!(!(dcs_psoc_priv).is_null())) {
            qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dcs private psoc object is null\0".as_ptr()) as *const u8), ((b"wlan_dcs_frequency_control\0".as_ptr()) as *const u8));
            return;
        }
        (param).mac_id = ((*(event)).dcs_param).pdev_id;
        (param).vdev_id = ((*(event)).dcs_param).vdev_id;
        (param).interference_type = ((((*(event)).dcs_param).interference_type) as u8);
        qdf_trace_msg((((116 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: vdev %d: start dcs callback handler\0".as_ptr()) as *const u8), ((b"wlan_dcs_frequency_control\0".as_ptr()) as *const u8), (((param).vdev_id) as i32));
        ((((*(dcs_psoc_priv)).dcs_cbk).cbk).unwrap_unchecked())(psoc, (((&raw mut (param))) as *mut dcs_param), ((*(dcs_psoc_priv)).dcs_cbk).arg);
    }
}

// source line 965
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dcs_trigger_dcs(mut psoc: *mut wlan_objmgr_psoc, mut pdev_id: u8, mut vdev_id: u8, mut dcs_type: u32) {
    let mut dcs_psoc_priv: *mut dcs_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dcs_psoc_priv_obj);
    let mut param: dcs_param = core::mem::zeroed::<dcs_param>();
    dcs_psoc_priv = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((36 as i32)) as u32))) as *mut dcs_psoc_priv_obj);
    if (!(!(dcs_psoc_priv).is_null())) {
        qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dcs private psoc object is null\0".as_ptr()) as *const u8), ((b"wlan_dcs_trigger_dcs\0".as_ptr()) as *const u8));
        return;
    }
    (param).mac_id = ((pdev_id) as u32);
    (param).vdev_id = vdev_id;
    (param).interference_type = ((dcs_type) as u8);
    qdf_trace_msg((((116 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: vdev: %d start dcs callback handler\0".as_ptr()) as *const u8), ((b"wlan_dcs_trigger_dcs\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    ((((*(dcs_psoc_priv)).dcs_cbk).cbk).unwrap_unchecked())(psoc, (((&raw mut (param))) as *mut dcs_param), ((*(dcs_psoc_priv)).dcs_cbk).arg);
}

// source line 990
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dcs_switch_chan(mut vdev: *mut wlan_objmgr_vdev, mut tgt_freq: u32, mut tgt_width: u32) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut dcs_psoc_priv: *mut dcs_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dcs_psoc_priv_obj);
    let mut switch_chan_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, u32, u32) -> u32> = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_vdev, u32, u32) -> u32>::None);
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        return (((4 as i32)) as u32);
    }
    dcs_psoc_priv = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((36 as i32)) as u32))) as *mut dcs_psoc_priv_obj);
    if (!(!(dcs_psoc_priv).is_null())) {
        return (((4 as i32)) as u32);
    }
    switch_chan_cb = (*(dcs_psoc_priv)).switch_chan_cb;
    if (!((switch_chan_cb).is_some())) {
        return (((11 as i32)) as u32);
    }
    return ((switch_chan_cb).unwrap_unchecked())(vdev, tgt_freq, tgt_width);
}

// source line 1022
unsafe extern "C" fn wlan_dcs_get_pcl_for_sap(mut vdev: *mut wlan_objmgr_vdev, mut freq_list: *mut u32, mut freq_list_sz: u32) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut pcl: *mut policy_mgr_pcl_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_pcl_list);
    let mut freq: u32 = 0 as u32;
    let mut state: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut mode: u32 = 0 as u32;
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        return (0 as u32);
    }
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        return (0 as u32);
    }
    pcl = ((__qdf_mem_malloc((516u64), ((b"wlan_dcs_get_pcl_for_sap\0".as_ptr()) as *const u8), (((1043 as i32)) as u32))) as *mut policy_mgr_pcl_list);
    if (!(!(pcl).is_null())) {
        return (0 as u32);
    }
    mode = policy_mgr_qdf_opmode_to_pm_con_mode(psoc, (((1 as i32)) as u32), wlan_vdev_get_id(vdev));
    status = policy_mgr_get_pcl_for_vdev_id(psoc, mode, (((&raw mut (*(pcl)).pcl_list)) as *mut u32), (((&raw mut (*(pcl)).pcl_len)) as *mut u32), (((&raw mut (*(pcl)).weight_list)) as *mut u8), (((102 as u64)) as u32), wlan_vdev_get_id(vdev));
    if (((((0 as u32)) != (status))) || ((!(((*(pcl)).pcl_len) != 0)))) {
        __qdf_mem_free(((pcl) as *mut core::ffi::c_void));
        return (0 as u32);
    }
    {
        { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: i32 = (0 as i32); j = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(pcl)).pcl_len))) && (((((i) as u32)) < (freq_list_sz))))) { break '__kf_loop_1; }
            freq = (*((((&raw mut (*(pcl)).pcl_list)) as *mut u32)).wrapping_offset((i) as isize));
            state = wlan_reg_get_channel_state_for_pwrmode(pdev, freq, (0 as i32));
            if ((state) != ((((3 as i32)) as u32))) {
                continue '__kf_loop_1;
            }
            (*(freq_list).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = freq;
        }
    }
    __qdf_mem_free(((pcl) as *mut core::ffi::c_void));
    return ((j) as u32);
}

// source line 1129
unsafe extern "C" fn wlan_dcs_awgn_get_intf_for_seg(mut awgn_info: *mut wlan_host_dcs_awgn_info, mut segment: u32) -> bool {
    let mut seg_mask: u32 = 0 as u32;
    match ((segment) as i128) {
        1 => '__kf_sw_1: {
            seg_mask = (((1 as u64)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            seg_mask = (((2 as u64)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            seg_mask = (((12 as u64)) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            seg_mask = (((240 as u64)) as u32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            seg_mask = (((65280 as u64)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            seg_mask = (4294967295 as u32);
            break '__kf_sw_1;
        },
    }
    return ((((*(awgn_info)).chan_bw_intf_bitmap) & (seg_mask))) != 0;
}

// source line 1164
unsafe extern "C" fn wlan_dcs_get_max_seg_idx(mut width: u32) -> u32 {
    match ((width) as i128) {
        3 | 4 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        1 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        0 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid ch width %d\0".as_ptr()) as *const u8), ((b"wlan_dcs_get_max_seg_idx\0".as_ptr()) as *const u8), width);
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 1189
unsafe extern "C" fn wlan_dcs_get_chan_width_for_seg(mut seg_idx: u32) -> u32 {
    match ((seg_idx) as i128) {
        4 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        1 => '__kf_sw_1: {
            return (0 as u32);
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid seg idx %d\0".as_ptr()) as *const u8), ((b"wlan_dcs_get_chan_width_for_seg\0".as_ptr()) as *const u8), seg_idx);
            return (((8 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 1217
unsafe extern "C" fn wlan_dcs_get_max_no_intf_bw(mut awgn_info: *mut wlan_host_dcs_awgn_info, mut width: *mut u32) -> bool {
    let mut seg_idx: u32 = 0 as u32;
    let mut max_seg_idx: u32 = 0 as u32;
    max_seg_idx = wlan_dcs_get_max_seg_idx((*(awgn_info)).channel_width);
    if ((max_seg_idx) == ((0 as u32))) {
        return ((0 as i32)) != 0;
    }
    seg_idx = (((1 as i32)) as u32);
    '__kf_loop_1: while ((seg_idx) <= (max_seg_idx)) {
        if wlan_dcs_awgn_get_intf_for_seg(awgn_info, seg_idx) {
            __qdf_trace_noop((((116 as i32)) as u32), ((b"Intf found for seg idx %d\0".as_ptr()) as *const u8), seg_idx);
            break '__kf_loop_1;
        }
        { let __old = seg_idx; let __nv = (__old).wrapping_add(1); seg_idx = __nv; __old };
    }
    { let __old = seg_idx; let __nv = (__old).wrapping_sub(1); seg_idx = __nv; __old };
    if ((seg_idx) == ((0 as u32))) {
        __qdf_trace_noop((((116 as i32)) as u32), ((b"Primary 20MHz Channel interference detected\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    (*(width)) = wlan_dcs_get_chan_width_for_seg(seg_idx);
    if (((((*(width))) == ((((3 as i32)) as u32)))) && ((((*(awgn_info)).channel_width) == ((((4 as i32)) as u32))))) {
        (*(width)) = (((4 as i32)) as u32);
    }
    __qdf_trace_noop((((116 as i32)) as u32), ((b"Found the max no intf width %d\0".as_ptr()) as *const u8), (*(width)));
    return (((*(width))) != ((((8 as i32)) as u32)));
}

// source line 1266
unsafe extern "C" fn wlan_dcs_get_available_chan_for_bw(mut pdev: *mut wlan_objmgr_pdev, mut awgn_info: *mut wlan_host_dcs_awgn_info, mut bw: u32, mut freq_list: *mut u32, mut freq_num: u32, mut random: bool) -> u32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = (0 as i32);
    let mut random_chan_idx: u32 = 0 as u32;
    let mut freq: u32 = 0 as u32;
    let mut selected_freq: u32 = (0 as u32);
    let mut bonded_chan_ptr: *const bonded_channel_freq = (core::ptr::null_mut::<core::ffi::c_void>() as *const bonded_channel_freq);
    let mut state: u32 = 0 as u32;
    let mut chan_cfreq: u16 = 0 as u16;
    let mut is_safe: bool = ((1 as i32)) != 0;
    if (((!(!(freq_list).is_null()))) || ((!((freq_num) != 0)))) {
        return selected_freq;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (freq_num))) { break '__kf_loop_1; }
            if (((j) != 0) && ((!(random)))) {
                selected_freq = (*(freq_list).wrapping_offset(((0 as i32)) as isize));
                __qdf_trace_noop((((116 as i32)) as u32), ((b"get the first available freq %u for bw %u\0".as_ptr()) as *const u8), selected_freq, bw);
                break '__kf_loop_1;
            }
            freq = (*(freq_list).wrapping_offset((i) as isize));
            if (!(wlan_reg_is_same_band_freqs(freq, (*(awgn_info)).center_freq))) {
                continue '__kf_loop_1;
            }
            if wlan_reg_is_dfs_for_freq(pdev, freq) {
                __qdf_trace_noop((((116 as i32)) as u32), ((b"skip dfs freq %u\0".as_ptr()) as *const u8), freq);
                continue '__kf_loop_1;
            }
            if ((((!(bonded_chan_ptr).is_null()) && (((freq) >= ((((*(bonded_chan_ptr)).start_freq) as u32)))))) && (((freq) <= ((((*(bonded_chan_ptr)).end_freq) as u32))))) {
                if is_safe {
                    __qdf_trace_noop((((116 as i32)) as u32), ((b"add freq directly [%d] = %u\0".as_ptr()) as *const u8), j, freq);
                    (*(freq_list).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = freq;
                }
                continue '__kf_loop_1;
            }
            state = wlan_reg_get_5g_bonded_channel_and_state_for_pwrmode(pdev, ((freq) as u16), bw, (((&raw mut (bonded_chan_ptr))) as *mut *const bonded_channel_freq), (0 as i32), (0 as u16));
            if ((state) != ((((3 as i32)) as u32))) {
                continue '__kf_loop_1;
            }
            if ((bw) == ((0 as u32))) {
                if (((((((((((((*(awgn_info)).channel_width) == ((0 as u32)))) && ((((*(awgn_info)).center_freq) == (freq))))) || ((((((*(awgn_info)).channel_width) == ((((1 as i32)) as u32)))) && (((((freq) >= ((((*(awgn_info)).center_freq0).wrapping_sub((((10 as i32)) as u32)))))) && (((freq) <= ((((*(awgn_info)).center_freq0).wrapping_add((((10 as i32)) as u32)))))))))))) || ((((((*(awgn_info)).channel_width) == ((((2 as i32)) as u32)))) && (((((freq) >= ((((*(awgn_info)).center_freq0).wrapping_sub((((30 as i32)) as u32)))))) && (((freq) <= ((((*(awgn_info)).center_freq0).wrapping_add((((30 as i32)) as u32)))))))))))) || ((((((*(awgn_info)).channel_width) == ((((3 as i32)) as u32)))) && (((((freq) >= ((((*(awgn_info)).center_freq1).wrapping_sub((((70 as i32)) as u32)))))) && (((freq) <= ((((*(awgn_info)).center_freq1).wrapping_add((((70 as i32)) as u32)))))))))))) || ((((((*(awgn_info)).channel_width) == ((((4 as i32)) as u32)))) && (((((((freq) >= ((((*(awgn_info)).center_freq0).wrapping_sub((((30 as i32)) as u32)))))) && (((freq) <= ((((*(awgn_info)).center_freq0).wrapping_add((((30 as i32)) as u32)))))))) || (((((freq) >= ((((*(awgn_info)).center_freq1).wrapping_sub((((30 as i32)) as u32)))))) && (((freq) <= ((((*(awgn_info)).center_freq1).wrapping_add((((30 as i32)) as u32))))))))))))) {
                    continue '__kf_loop_1;
                }
                __qdf_trace_noop((((116 as i32)) as u32), ((b"add freq[%d] = %u\0".as_ptr()) as *const u8), j, freq);
                (*(freq_list).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = freq;
                continue '__kf_loop_1;
            }
            is_safe = ((1 as i32)) != 0;
            chan_cfreq = (*(bonded_chan_ptr)).start_freq;
            '__kf_loop_2: while ((((chan_cfreq) as i32)) <= ((((*(bonded_chan_ptr)).end_freq) as i32))) {
                if (((((((((((((*(awgn_info)).channel_width) == ((0 as u32)))) && ((((*(awgn_info)).center_freq) == (((chan_cfreq) as u32)))))) || ((((((*(awgn_info)).channel_width) == ((((1 as i32)) as u32)))) && (((((((chan_cfreq) as u32)) >= ((((*(awgn_info)).center_freq0).wrapping_sub((((10 as i32)) as u32)))))) && (((((chan_cfreq) as u32)) <= ((((*(awgn_info)).center_freq0).wrapping_add((((10 as i32)) as u32)))))))))))) || ((((((*(awgn_info)).channel_width) == ((((2 as i32)) as u32)))) && (((((((chan_cfreq) as u32)) >= ((((*(awgn_info)).center_freq0).wrapping_sub((((30 as i32)) as u32)))))) && (((((chan_cfreq) as u32)) <= ((((*(awgn_info)).center_freq0).wrapping_add((((30 as i32)) as u32)))))))))))) || ((((((*(awgn_info)).channel_width) == ((((3 as i32)) as u32)))) && (((((((chan_cfreq) as u32)) >= ((((*(awgn_info)).center_freq1).wrapping_sub((((70 as i32)) as u32)))))) && (((((chan_cfreq) as u32)) <= ((((*(awgn_info)).center_freq1).wrapping_add((((70 as i32)) as u32)))))))))))) || ((((((*(awgn_info)).channel_width) == ((((4 as i32)) as u32)))) && (((((((((chan_cfreq) as u32)) >= ((((*(awgn_info)).center_freq0).wrapping_sub((((30 as i32)) as u32)))))) && (((((chan_cfreq) as u32)) <= ((((*(awgn_info)).center_freq0).wrapping_add((((30 as i32)) as u32)))))))) || (((((((chan_cfreq) as u32)) >= ((((*(awgn_info)).center_freq1).wrapping_sub((((30 as i32)) as u32)))))) && (((((chan_cfreq) as u32)) <= ((((*(awgn_info)).center_freq1).wrapping_add((((30 as i32)) as u32))))))))))))) {
                    is_safe = ((0 as i32)) != 0;
                    break '__kf_loop_2;
                }
                chan_cfreq = ((((((chan_cfreq) as i32)).wrapping_add((20 as i32)))) as u16);
            }
            if is_safe {
                __qdf_trace_noop((((116 as i32)) as u32), ((b"add freq[%d] = %u\0".as_ptr()) as *const u8), j, freq);
                (*(freq_list).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = freq;
            }
        }
    }
    if (((j) != 0) && ((((random) as i32)) != 0)) {
        qdf_get_random_bytes((((((&raw mut (random_chan_idx))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as i32));
        random_chan_idx = { let __a: u32 = random_chan_idx; let __b: u32 = ((j) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
        selected_freq = (*(freq_list).wrapping_offset((random_chan_idx) as isize));
        __qdf_trace_noop((((116 as i32)) as u32), ((b"get freq[%d] = %u for bw %u\0".as_ptr()) as *const u8), random_chan_idx, selected_freq, bw);
    }
    return selected_freq;
}

// source line 1379
unsafe extern "C" fn wlan_dcs_sap_select_chan(mut vdev: *mut wlan_objmgr_vdev, mut awgn_info: *mut wlan_host_dcs_awgn_info, mut tgt_freq: *mut u32, mut tgt_width: *mut u32, mut random: bool) -> bool {
    let mut tmp_width: i32 = 0 as i32;
    let mut tmp_freq: u32 = (0 as u32);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut freq_list: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut freq_num: u32 = 0 as u32;
    freq_list = ((__qdf_mem_malloc((408 as u64), ((b"wlan_dcs_sap_select_chan\0".as_ptr()) as *const u8), (((1390 as i32)) as u32))) as *mut u32);
    if (!(!(freq_list).is_null())) {
        return ((0 as i32)) != 0;
    }
    freq_num = wlan_dcs_get_pcl_for_sap(vdev, freq_list, (((102 as i32)) as u32));
    if (!((freq_num) != 0)) {
        __qdf_mem_free(((freq_list) as *mut core::ffi::c_void));
        return ((0 as i32)) != 0;
    }
    tmp_width = (((*(awgn_info)).channel_width) as i32);
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        __qdf_mem_free(((freq_list) as *mut core::ffi::c_void));
        return ((0 as i32)) != 0;
    }
    '__kf_loop_1: while ((tmp_width) >= ((0 as i32))) {
        tmp_freq = wlan_dcs_get_available_chan_for_bw(pdev, awgn_info, ((tmp_width) as u32), freq_list, freq_num, random);
        if (tmp_freq) != 0 {
            break '__kf_loop_1;
        }
        { let __old = tmp_width; let __nv = (__old).wrapping_sub(1); tmp_width = __nv; __old };
    }
    if (tmp_freq) != 0 {
        (*(tgt_width)) = ((tmp_width) as u32);
        (*(tgt_freq)) = tmp_freq;
        __qdf_trace_noop((((116 as i32)) as u32), ((b"new_width: %d new_freq %u\0".as_ptr()) as *const u8), tmp_width, tmp_freq);
        __qdf_mem_free(((freq_list) as *mut core::ffi::c_void));
        return ((1 as i32)) != 0;
    }
    __qdf_mem_free(((freq_list) as *mut core::ffi::c_void));
    return ((0 as i32)) != 0;
}

// source line 1438
#[inline(always)]
unsafe extern "C" fn wlan_dcs_is_awgnim_valid(mut awgn_info: *mut wlan_host_dcs_awgn_info) -> bool {
    return ((((((((!(awgn_info).is_null()) && (((*(awgn_info)).center_freq) != 0))) && (((*(awgn_info)).chan_bw_intf_bitmap) != 0))) && ((((*(awgn_info)).channel_width) != ((((8 as i32)) as u32)))))) && ((((wlan_reg_is_6ghz_chan_freq((((*(awgn_info)).center_freq) as u16))) as i32)) != 0));
}

// source line 1457
unsafe extern "C" fn wlan_dcs_vdev_get_op_chan_info(mut vdev: *mut wlan_objmgr_vdev, mut cfreq: *mut u32, mut cfreq0: *mut u32, mut cfreq1: *mut u32, mut ch_width: *mut u32) -> u32 {
    let mut chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    if (!(!(vdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    (*(cfreq)) = (0 as u32);
    (*(cfreq0)) = (0 as u32);
    (*(cfreq1)) = (0 as u32);
    (*(ch_width)) = (0 as u32);
    if ((wlan_vdev_mlme_is_active(vdev)) != ((0 as u32))) {
        return (((4 as i32)) as u32);
    }
    chan = wlan_vdev_get_active_channel(vdev);
    if (!(!(chan).is_null())) {
        return (((4 as i32)) as u32);
    }
    (*(cfreq)) = (((*(chan)).ch_freq) as u32);
    (*(cfreq0)) = (*(chan)).ch_cfreq1;
    (*(cfreq1)) = (*(chan)).ch_cfreq2;
    (*(ch_width)) = (*(chan)).ch_width;
    return (0 as u32);
}

// source line 1494
unsafe extern "C" fn wlan_dcs_process_awgn_sta(mut pdev: *mut wlan_objmgr_pdev, mut object: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut vdev: *mut wlan_objmgr_vdev = ((object) as *mut wlan_objmgr_vdev);
    let mut awgn_info: *mut wlan_host_dcs_awgn_info = ((arg) as *mut wlan_host_dcs_awgn_info);
    let mut ch_width: u32 = 0 as u32;
    let mut tgt_width: u32 = (((8 as i32)) as u32);
    let mut op_freq: u32 = 0 as u32;
    let mut cfreq0: u32 = 0 as u32;
    let mut cfreq1: u32 = 0 as u32;
    let mut tgt_freq: u32 = (0 as u32);
    let mut status: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    let mut found: bool = false;
    if (((!(!(vdev).is_null()))) || ((!(!(pdev).is_null())))) {
        return;
    }
    if ((wlan_vdev_mlme_get_opmode(vdev)) != ((0 as u32))) {
        return;
    }
    vdev_id = wlan_vdev_get_id(vdev);
    status = wlan_dcs_vdev_get_op_chan_info(vdev, (((&raw mut (op_freq))) as *mut u32), (((&raw mut (cfreq0))) as *mut u32), (((&raw mut (cfreq1))) as *mut u32), (((&raw mut (ch_width))) as *mut u32));
    if (((0 as u32)) != (status)) {
        return;
    }
    if (((*(awgn_info)).center_freq) != (op_freq)) {
        __qdf_trace_noop((((116 as i32)) as u32), ((b"STA-%d: freq not match\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    found = wlan_dcs_get_max_no_intf_bw(awgn_info, (((&raw mut (tgt_width))) as *mut u32));
    if found {
        if ((ch_width) <= (tgt_width)) {
            __qdf_trace_noop((((116 as i32)) as u32), ((b"STA-%d: freq and bw are unchanged\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            return;
        }
        tgt_freq = op_freq;
    }
    __qdf_trace_noop((((116 as i32)) as u32), ((b"STA-%d: target freq %u width %u\0".as_ptr()) as *const u8), ((vdev_id) as i32), tgt_freq, tgt_width);
    wlan_dcs_switch_chan(vdev, tgt_freq, tgt_width);
}

// source line 1548
unsafe extern "C" fn wlan_dcs_process_awgn_sap(mut pdev: *mut wlan_objmgr_pdev, mut object: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut vdev: *mut wlan_objmgr_vdev = ((object) as *mut wlan_objmgr_vdev);
    let mut awgn_info: *mut wlan_host_dcs_awgn_info = ((arg) as *mut wlan_host_dcs_awgn_info);
    let mut ch_width: u32 = 0 as u32;
    let mut tgt_width: u32 = (((8 as i32)) as u32);
    let mut op_freq: u32 = 0 as u32;
    let mut cfreq0: u32 = 0 as u32;
    let mut cfreq1: u32 = 0 as u32;
    let mut tgt_freq: u32 = (0 as u32);
    let mut status: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    let mut found: bool = false;
    if (((!(!(vdev).is_null()))) || ((!(!(pdev).is_null())))) {
        return;
    }
    if ((wlan_vdev_mlme_get_opmode(vdev)) != ((((1 as i32)) as u32))) {
        return;
    }
    vdev_id = wlan_vdev_get_id(vdev);
    status = wlan_dcs_vdev_get_op_chan_info(vdev, (((&raw mut (op_freq))) as *mut u32), (((&raw mut (cfreq0))) as *mut u32), (((&raw mut (cfreq1))) as *mut u32), (((&raw mut (ch_width))) as *mut u32));
    if (((0 as u32)) != (status)) {
        return;
    }
    if (((*(awgn_info)).center_freq) != (op_freq)) {
        __qdf_trace_noop((((116 as i32)) as u32), ((b"SAP-%d: freq not match rpt:%u - op:%u\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(awgn_info)).center_freq, op_freq);
        return;
    }
    found = wlan_dcs_get_max_no_intf_bw(awgn_info, (((&raw mut (tgt_width))) as *mut u32));
    if found {
        if ((ch_width) <= (tgt_width)) {
            __qdf_trace_noop((((116 as i32)) as u32), ((b"SAP-%d: both freq and bw are unchanged\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            return;
        }
        tgt_freq = op_freq;
    } else {
        wlan_dcs_sap_select_chan(vdev, awgn_info, (((&raw mut (tgt_freq))) as *mut u32), (((&raw mut (tgt_width))) as *mut u32), ((1 as i32)) != 0);
    }
    __qdf_trace_noop((((116 as i32)) as u32), ((b"SAP-%d: target freq %u width %u\0".as_ptr()) as *const u8), ((vdev_id) as i32), tgt_freq, tgt_width);
    wlan_dcs_switch_chan(vdev, tgt_freq, tgt_width);
}

// source line 1610
unsafe extern "C" fn wlan_dcs_awgn_process(mut psoc: *mut wlan_objmgr_psoc, mut pdev_id: u8, mut awgn_info: *mut wlan_host_dcs_awgn_info) {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    if (!(wlan_dcs_is_awgnim_valid(awgn_info))) {
        qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid awgnim event\0".as_ptr()) as *const u8), ((b"wlan_dcs_awgn_process\0".as_ptr()) as *const u8));
        return;
    }
    pdev = wlan_objmgr_get_pdev_by_id(psoc, pdev_id, (((75 as i32)) as u32));
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pdev id %d\0".as_ptr()) as *const u8), ((b"wlan_dcs_awgn_process\0".as_ptr()) as *const u8), ((pdev_id) as i32));
        return;
    }
    __qdf_trace_noop((((116 as i32)) as u32), ((b"pdev id %u width %u freq %u freq0 %u fre1 %u bitmap 0x%x\0".as_ptr()) as *const u8), ((pdev_id) as i32), (*(awgn_info)).channel_width, (*(awgn_info)).center_freq, (*(awgn_info)).center_freq0, (*(awgn_info)).center_freq1, (*(awgn_info)).chan_bw_intf_bitmap);
    wlan_objmgr_pdev_iterate_obj_list(pdev, (((2 as i32)) as u32), Some(wlan_dcs_process_awgn_sta), ((awgn_info) as *mut core::ffi::c_void), (0 as u8), (((75 as i32)) as u32));
    wlan_objmgr_pdev_iterate_obj_list(pdev, (((2 as i32)) as u32), Some(wlan_dcs_process_awgn_sap), ((awgn_info) as *mut core::ffi::c_void), (0 as u8), (((75 as i32)) as u32));
    wlan_objmgr_pdev_release_ref(pdev, (((75 as i32)) as u32));
}

// source line 2120
#[inline(always)]
unsafe extern "C" fn wlan_dcs_afc_process(mut psoc: *mut wlan_objmgr_psoc, mut pdev_id: u8) {
}

// source line 2124
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dcs_process(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut wlan_host_dcs_event) -> u32 {
    let mut dcs_pdev_priv: *mut dcs_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dcs_pdev_priv_obj);
    let mut start_dcs_cbk_handler: bool = ((0 as i32)) != 0;
    let mut vdev_id: u8 = 0 as u8;
    if (((!(!(psoc).is_null()))) || ((!(!(event).is_null())))) {
        qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc or event is NULL\0".as_ptr()) as *const u8), ((b"wlan_dcs_process\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    dcs_pdev_priv = wlan_dcs_get_pdev_private_obj(psoc, ((*(event)).dcs_param).pdev_id);
    if (!(!(dcs_pdev_priv).is_null())) {
        qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dcs pdev private object is null\0".as_ptr()) as *const u8), ((b"wlan_dcs_process\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if core::hint::unlikely(((((*(dcs_pdev_priv)).dcs_host_params).dcs_debug) >= ((((2 as i32)) as u32)))) {
        __qdf_trace_noop((((116 as i32)) as u32), ((b"dcs_enable: %u, interference_type: %u, pdev_id: %u, vdev_id: %d \0".as_ptr()) as *const u8), ((((*(dcs_pdev_priv)).dcs_host_params).dcs_enable) as i32), ((*(event)).dcs_param).interference_type, ((*(event)).dcs_param).pdev_id, ((((*(event)).dcs_param).vdev_id) as i32));
    }
    match ((((*(event)).dcs_param).interference_type) as i128) {
        1 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if (!((((*(dcs_pdev_priv)).dcs_host_params).dcs_enable) != 0)) {
                break '__kf_sw_1;
            }
            if (((((((*(dcs_pdev_priv)).dcs_host_params).dcs_enable) as i32)) & ((2 as i32)))) != 0 {
                vdev_id = ((*(event)).dcs_param).vdev_id;
                start_dcs_cbk_handler = wlan_dcs_wlan_interference_process(psoc, vdev_id, (((&raw mut (*(event)).wlan_stat)) as *mut wlan_host_dcs_im_tgt_stats), dcs_pdev_priv);
            }
            if ((((*(dcs_pdev_priv)).user_cb).is_some()) && ((((((*(dcs_pdev_priv)).dcs_host_params).notify_user) as i32)) != 0)) {
                ((*(dcs_pdev_priv)).dcs_host_params).notify_user = (0 as u8);
                (((*(dcs_pdev_priv)).user_cb).unwrap_unchecked())((*(dcs_pdev_priv)).requestor_vdev_id, (((&raw mut ((*(dcs_pdev_priv)).dcs_im_stats).user_dcs_im_stats)) as *mut wlan_host_dcs_im_user_stats), (0 as i32));
            }
            if start_dcs_cbk_handler {
                wlan_dcs_frequency_control(psoc, dcs_pdev_priv, event);
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            wlan_dcs_awgn_process(psoc, ((((*(event)).dcs_param).pdev_id) as u8), (((&raw mut (*(event)).awgn_info)) as *mut wlan_host_dcs_awgn_info));
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            wlan_dcs_afc_process(psoc, ((((*(event)).dcs_param).pdev_id) as u8));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unidentified interference type reported\0".as_ptr()) as *const u8), ((b"wlan_dcs_process\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
    }
    return (0 as u32);
}

// source line 2195
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dcs_clear(mut psoc: *mut wlan_objmgr_psoc, mut pdev_id: u32) {
    let mut dcs_pdev_priv: *mut dcs_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dcs_pdev_priv_obj);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"wlan_dcs_clear\0".as_ptr()) as *const u8));
        return;
    }
    dcs_pdev_priv = wlan_dcs_get_pdev_private_obj(psoc, pdev_id);
    if (!(!(dcs_pdev_priv).is_null())) {
        qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dcs pdev private object is null\0".as_ptr()) as *const u8), ((b"wlan_dcs_clear\0".as_ptr()) as *const u8));
        return;
    }
    qdf_timer_stop((((&raw mut (*(dcs_pdev_priv)).dcs_disable_timer)) as *mut __qdf_timer_t));
    qdf_mem_set((((((&raw mut (*(dcs_pdev_priv)).dcs_im_stats)) as *mut pdev_dcs_im_stats)) as *mut core::ffi::c_void), (((116u64)) as u32), (0 as u32));
    qdf_mem_set((((((&raw mut ((*(dcs_pdev_priv)).dcs_freq_ctrl_params).timestamp)) as *mut u64)) as *mut core::ffi::c_void), (((80 as u64)) as u32), (0 as u32));
    ((*(dcs_pdev_priv)).dcs_freq_ctrl_params).dcs_happened_count = (0 as u64);
    ((*(dcs_pdev_priv)).dcs_freq_ctrl_params).disable_delay_process = ((0 as i32)) != 0;
    wlan_dcs_set_algorithm_process(psoc, pdev_id, ((0 as i32)) != 0);
}

// source line 2220
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dcs_set_algorithm_process(mut psoc: *mut wlan_objmgr_psoc, mut pdev_id: u32, mut dcs_algorithm_process: bool) {
    let mut dcs_pdev_priv: *mut dcs_pdev_priv_obj = wlan_dcs_get_pdev_private_obj(psoc, pdev_id);
    if (!(!(dcs_pdev_priv).is_null())) {
        qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dcs pdev private object is null\0".as_ptr()) as *const u8), ((b"wlan_dcs_set_algorithm_process\0".as_ptr()) as *const u8));
        return;
    }
    if ((*(dcs_pdev_priv)).dcs_host_params).force_disable_algorithm {
        __qdf_trace_noop((((116 as i32)) as u32), ((b"dcs algorithm is disabled forcely\0".as_ptr()) as *const u8));
        ((*(dcs_pdev_priv)).dcs_host_params).dcs_algorithm_process = ((0 as i32)) != 0;
        return;
    }
    ((*(dcs_pdev_priv)).dcs_host_params).dcs_algorithm_process = dcs_algorithm_process;
}

