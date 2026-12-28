// ===========================================================================
// LAYER 1: Module Core Logic — vdev_mgr_ops
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/vdev_mgr/core/src/vdev_mgr_ops.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_vdev_mgr_multiple_restart_send: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad vdev_mgr_multiple_restart_send ; .previous");

// source line 113
unsafe extern "C" fn vdev_mgr_alloc_vdev_stats_id(mut vdev: *mut wlan_objmgr_vdev, mut param: *mut vdev_create_params) {
    (*(param)).vdev_stats_id = (((255 as i32)) as u8);
}

// source line 120
unsafe extern "C" fn vdev_mgr_reset_vdev_stats_id(mut vdev: *mut wlan_objmgr_vdev, mut vdev_stats_id: u8) {
}

// source line 127
#[inline(always)]
unsafe extern "C" fn vdev_mgr_param_mld_mac_addr_copy(mut vdev: *mut wlan_objmgr_vdev, mut param: *mut vdev_create_params) {
    qdf_mem_copy((((((&raw mut (*(param)).mlo_mac)) as *mut u8)) as *mut core::ffi::c_void), ((wlan_vdev_mlme_get_mldaddr(vdev)) as *const core::ffi::c_void), (((6 as i32)) as u32));
}

// source line 155
#[inline(always)]
unsafe extern "C" fn vdev_mgr_update_wfd_mode(mut vdev: *mut wlan_objmgr_vdev, mut param: *mut vdev_create_params) {
}

// source line 161
unsafe extern "C" fn vdev_mgr_create_param_update(mut mlme_obj: *mut vdev_mlme_obj, mut param: *mut vdev_create_params) -> u32 {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mbss: *mut vdev_mlme_mbss_11ax = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_mbss_11ax);
    vdev = (*(mlme_obj)).vdev;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV is NULL\0".as_ptr()) as *const u8), ((b"vdev_mgr_create_param_update\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV is NULL\0".as_ptr()) as *const u8), ((b"vdev_mgr_create_param_update\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    mbss = (((&raw mut ((*(mlme_obj)).mgmt).mbss_11ax)) as *mut vdev_mlme_mbss_11ax);
    (*(param)).pdev_id = ((wlan_objmgr_pdev_get_pdev_id(pdev)) as u32);
    (*(param)).vdev_id = wlan_vdev_get_id(vdev);
    (*(param)).nss_2g = (((*(mlme_obj)).proto).generic).nss_2g;
    (*(param)).nss_5g = (((*(mlme_obj)).proto).generic).nss_5g;
    (*(param)).r#type = (((((*(mlme_obj)).mgmt).generic).r#type) as u32);
    (*(param)).subtype = (((((*(mlme_obj)).mgmt).generic).subtype) as u32);
    (*(param)).mbssid_flags = (*(mbss)).mbssid_flags;
    (*(param)).vdevid_trans = (*(mbss)).vdevid_trans;
    (*(param)).special_vdev_mode = (((*(mlme_obj)).mgmt).generic).special_vdev_mode;
    vdev_mgr_alloc_vdev_stats_id(vdev, param);
    (*(param)).vdev_stats_id_valid = ((if (((((*(param)).vdev_stats_id) as i32)) != ((255 as i32))) { (1 as i32) } else { (0 as i32) })) != 0;
    vdev_mgr_param_mld_mac_addr_copy(vdev, param);
    vdev_mgr_update_wfd_mode(vdev, param);
    return (0 as u32);
}

// source line 201
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vdev_mgr_create_send(mut mlme_obj: *mut vdev_mlme_obj) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut param: vdev_create_params = { let mut __init: vdev_create_params = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_MLME is NULL\0".as_ptr()) as *const u8), ((b"vdev_mgr_create_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = vdev_mgr_create_param_update(mlme_obj, (((&raw mut (param))) as *mut vdev_create_params));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Param Update Error: %d\0".as_ptr()) as *const u8), ((b"vdev_mgr_create_send\0".as_ptr()) as *const u8), status);
        return status;
    }
    status = tgt_vdev_mgr_create_send(mlme_obj, (((&raw mut (param))) as *mut vdev_create_params));
    if (((0 as u32)) != (status)) {
        vdev_mgr_reset_vdev_stats_id((*(mlme_obj)).vdev, (param).vdev_stats_id);
    }
    return status;
}

// source line 227
unsafe extern "C" fn vdev_mgr_is_opmode_sap_or_p2p_go(mut op_mode: u32) -> bool {
    return ((((op_mode) == ((((1 as i32)) as u32)))) || (((op_mode) == ((((3 as i32)) as u32)))));
}

// source line 232
unsafe extern "C" fn vdev_mgr_is_49G_5G_chan_freq(mut chan_freq: u16) -> bool {
    return (((((wlan_reg_is_5ghz_ch_freq(((chan_freq) as u32))) as i32)) != 0) || ((((wlan_reg_is_49ghz_freq(((chan_freq) as u32))) as i32)) != 0));
}

// source line 251
unsafe extern "C" fn vdev_mgr_start_param_update_11be(mut mlme_obj: *mut vdev_mlme_obj, mut param: *mut vdev_start_params, mut des_chan: *mut wlan_channel) {
    (*(param)).eht_ops = (((*(mlme_obj)).proto).eht_ops_info).eht_ops;
    ((*(param)).channel).puncture_bitmap = (*(des_chan)).puncture_bitmap;
}

// source line 260
#[inline(always)]
unsafe extern "C" fn vdev_mgr_set_cur_chan_punc_bitmap(mut des_chan: *mut wlan_channel, mut puncture_bitmap: *mut u16) {
    (*(puncture_bitmap)) = (*(des_chan)).puncture_bitmap;
}

// source line 348
#[inline(always)]
unsafe extern "C" fn mlo_ap_append_bridge_vdevs(mut vdev: *mut wlan_objmgr_vdev, mut mlo_ptr: *mut mlo_vdev_start_partner_links, mut p_idx: u8) -> u32 {
    return (0 as u32);
}

// source line 357
unsafe extern "C" fn vdev_mgr_start_param_update_mlo_partner(mut vdev: *mut wlan_objmgr_vdev, mut param: *mut vdev_start_params) {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut mlo_ptr: *mut mlo_vdev_start_partner_links = (((&raw mut (*(param)).mlo_partner)) as *mut mlo_vdev_start_partner_links);
    let mut vdev_list: [*mut wlan_objmgr_vdev; 2] = { let mut __init: [*mut wlan_objmgr_vdev; 2] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
__init };
    let mut num_links: u16 = (0 as u16);
    let mut i: u8 = (0 as u8);
    let mut p_idx: u8 = (0 as u8);
    let mut status: u32 = 0 as u32;
    if wlan_vdev_mlme_is_mlo_bridge_vdev(vdev) {
        mlo_ap_get_vdev_list_no_flag(vdev, (((&raw mut (num_links))) as *mut u16), (((&raw mut (vdev_list))) as *mut *mut wlan_objmgr_vdev));
    } else {
        mlo_ap_get_vdev_list(vdev, (((&raw mut (num_links))) as *mut u16), (((&raw mut (vdev_list))) as *mut *mut wlan_objmgr_vdev));
    }
    if (!((num_links) != 0)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No VDEVs under AP-MLD\0".as_ptr()) as *const u8), ((b"vdev_mgr_start_param_update_mlo_partner\0".as_ptr()) as *const u8));
        return;
    }
    if ((((num_links) as u64)) > ((2 as u64))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid number of VDEVs under AP-MLD num_links:%u\0".as_ptr()) as *const u8), ((b"vdev_mgr_start_param_update_mlo_partner\0".as_ptr()) as *const u8), ((num_links) as i32));
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ((2 as u64)))) { break '__kf_loop_1; }
                mlo_release_vdev_ref((*((((&raw mut (vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)));
            }
        }
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_links) as i32)))) { break '__kf_loop_2; }
            if (((*((((&raw mut (vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))) == (vdev)) {
                mlo_release_vdev_ref((*((((&raw mut (vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)));
                continue '__kf_loop_2;
            }
            pdev = wlan_vdev_get_pdev((*((((&raw mut (vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)));
            ((*((((&raw mut (*(mlo_ptr)).partner_info)) as *mut ml_vdev_start_partner_info)).wrapping_offset((p_idx) as isize))).vdev_id = ((wlan_vdev_get_id((*((((&raw mut (vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)))) as u32);
            ((*((((&raw mut (*(mlo_ptr)).partner_info)) as *mut ml_vdev_start_partner_info)).wrapping_offset((p_idx) as isize))).hw_mld_link_id = ((wlan_mlo_get_pdev_hw_link_id(pdev)) as u32);
            qdf_mem_copy((((((&raw mut ((*((((&raw mut (*(mlo_ptr)).partner_info)) as *mut ml_vdev_start_partner_info)).wrapping_offset((p_idx) as isize))).mac_addr)) as *mut u8)) as *mut core::ffi::c_void), ((wlan_vdev_mlme_get_macaddr((*((((&raw mut (vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)))) as *const core::ffi::c_void), (((6 as i32)) as u32));
            mlo_release_vdev_ref((*((((&raw mut (vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)));
            { let __old = p_idx; let __nv = (__old).wrapping_add(1); p_idx = __nv; __old };
        }
    }
    (*(mlo_ptr)).num_links = p_idx;
    status = mlo_ap_append_bridge_vdevs(vdev, mlo_ptr, p_idx);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to append bridge vdev to partner link list\0".as_ptr()) as *const u8), ((b"vdev_mgr_start_param_update_mlo_partner\0".as_ptr()) as *const u8));
    }
}

// source line 410
unsafe extern "C" fn vdev_mgr_start_param_update_mlo(mut mlme_obj: *mut vdev_mlme_obj, mut param: *mut vdev_start_params) {
    let mut vdev: *mut wlan_objmgr_vdev = (*(mlme_obj)).vdev;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV is NULL\0".as_ptr()) as *const u8), ((b"vdev_mgr_start_param_update_mlo\0".as_ptr()) as *const u8));
        return;
    }
    if (((!(wlan_vdev_mlme_is_mlo_vdev(vdev)))) && ((!(wlan_vdev_mlme_is_mlo_bridge_vdev(vdev))))) {
        return;
    }
    mlo_vdev_start_flags::__bf_set_mlo_enabled((((&raw mut (*(param)).mlo_flags)) as *mut mlo_vdev_start_flags), (((1 as i32)) as u32));
    if ((((wlan_vdev_mlme_get_opmode(vdev)) == ((0 as u32)))) && ((!(wlan_vdev_mlme_is_mlo_link_vdev(vdev))))) {
        mlo_vdev_start_flags::__bf_set_mlo_assoc_link((((&raw mut (*(param)).mlo_flags)) as *mut mlo_vdev_start_flags), (((1 as i32)) as u32));
    }
    if ((((wlan_vdev_mlme_get_opmode(vdev)) == ((0 as u32)))) && ((((wlan_vdev_mlme_cap_get(vdev, (((1024 as i32)) as u32))) as i32)) != 0)) {
        mlo_vdev_start_flags::__bf_set_emlsr_support((((&raw mut (*(param)).mlo_flags)) as *mut mlo_vdev_start_flags), (((1 as i32)) as u32));
        __qdf_trace_noop((((104 as i32)) as u32), ((b"eMLSR support=%d\0".as_ptr()) as *const u8), ((mlo_vdev_start_flags::__bf_get_emlsr_support((((&raw mut (*(param)).mlo_flags)) as *const mlo_vdev_start_flags))) as i32));
    }
    if ((wlan_vdev_mlme_get_opmode(vdev)) == ((((1 as i32)) as u32))) {
        if (wlan_vdev_mlme_op_flags_get(vdev, (((4194304 as i32)) as u32))) != 0 {
            mlo_vdev_start_flags::__bf_set_mlo_link_add((((&raw mut (*(param)).mlo_flags)) as *mut mlo_vdev_start_flags), (((1 as i32)) as u32));
        }
        mlo_vdev_start_flags::__bf_set_is_bridge_vdev((((&raw mut (*(param)).mlo_flags)) as *mut mlo_vdev_start_flags), ((wlan_vdev_mlme_is_mlo_bridge_vdev(vdev)) as u32));
        vdev_mgr_start_param_update_mlo_partner(vdev, param);
    }
}

// source line 458
unsafe extern "C" fn vdev_mgr_start_param_update_cac_ms(mut vdev: *mut wlan_objmgr_vdev, mut param: *mut vdev_start_params) {
    (*(param)).cac_duration_ms = ((wlan_util_vdev_mgr_get_cac_timeout_for_vdev(vdev)) as u32);
}

// source line 466
#[inline(always)]
unsafe extern "C" fn vdev_mgr_is_sta_max_phy_enabled(mut op_mode: u32, mut pdev: *mut wlan_objmgr_pdev) -> bool {
    return ((0 as i32)) != 0;
}

// source line 486
unsafe extern "C" fn vdev_mgr_start_param_update(mut mlme_obj: *mut vdev_mlme_obj, mut param: *mut vdev_start_params) -> u32 {
    let mut des_chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut dfs_reg: u32 = 0 as u32;
    let mut is_stadfs_en: bool = ((0 as i32)) != 0;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut op_mode: u32 = 0 as u32;
    let mut is_dfs_chan_updated: bool = ((0 as i32)) != 0;
    let mut mbss: *mut vdev_mlme_mbss_11ax = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_mbss_11ax);
    let mut puncture_bitmap: u16 = 0 as u16;
    vdev = (*(mlme_obj)).vdev;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV is NULL\0".as_ptr()) as *const u8), ((b"vdev_mgr_start_param_update\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV is NULL\0".as_ptr()) as *const u8), ((b"vdev_mgr_start_param_update\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((wlan_objmgr_pdev_try_get_ref(pdev, (((1 as i32)) as u32))) != ((0 as u32))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get pdev reference\0".as_ptr()) as *const u8), ((b"vdev_mgr_start_param_update\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    des_chan = wlan_vdev_mlme_get_des_chan(vdev);
    (*(param)).vdev_id = wlan_vdev_get_id(vdev);
    op_mode = wlan_vdev_mlme_get_opmode(vdev);
    if (((((!(vdev_mgr_is_sta_max_phy_enabled(op_mode, pdev)))) && ((((vdev_mgr_is_opmode_sap_or_p2p_go(op_mode)) as i32)) != 0))) && ((((vdev_mgr_is_49G_5G_chan_freq((*(des_chan)).ch_freq)) as i32)) != 0)) {
        vdev_mgr_set_cur_chan_punc_bitmap(des_chan, (((&raw mut (puncture_bitmap))) as *mut u16));
        tgt_dfs_set_current_channel_for_freq(pdev, (*(des_chan)).ch_freq, (*(des_chan)).ch_flags, (*(des_chan)).ch_flagext, (*(des_chan)).ch_ieee, (*(des_chan)).ch_freq_seg1, (*(des_chan)).ch_freq_seg2, (((*(des_chan)).ch_cfreq1) as u16), (((*(des_chan)).ch_cfreq2) as u16), puncture_bitmap, (((&raw mut (is_dfs_chan_updated))) as *mut bool));
        if ((*(des_chan)).ch_cfreq2) != 0 {
            mlme_channel_param::__bf_set_dfs_set_cfreq2((((&raw mut (*(param)).channel)) as *mut mlme_channel_param), ((utils_is_dfs_cfreq2_ch(pdev)) as u32));
        }
    }
    if is_dfs_chan_updated {
        utils_dfs_agile_sm_deliver_evt(pdev, (((1 as i32)) as u32));
    }
    is_stadfs_en = tgt_dfs_is_stadfs_enabled(pdev);
    mlme_channel_param::__bf_set_is_stadfs_en((((&raw mut (*(param)).channel)) as *mut mlme_channel_param), ((is_stadfs_en) as u32));
    (*(param)).beacon_interval = (((((*(mlme_obj)).proto).generic).beacon_interval) as u32);
    (*(param)).dtim_period = (((((*(mlme_obj)).proto).generic).dtim_period) as u32);
    (*(param)).disable_hw_ack = (((((*(mlme_obj)).mgmt).generic).disable_hw_ack) as u32);
    (*(param)).preferred_rx_streams = (((((*(mlme_obj)).mgmt).chainmask_info).num_rx_chain) as u32);
    (*(param)).preferred_tx_streams = (((((*(mlme_obj)).mgmt).chainmask_info).num_tx_chain) as u32);
    wlan_reg_get_dfs_region(pdev, (((&raw mut (dfs_reg))) as *mut u32));
    (*(param)).regdomain = dfs_reg;
    (*(param)).he_ops = (((*(mlme_obj)).proto).he_ops_info).he_ops;
    vdev_mgr_start_param_update_11be(mlme_obj, param, des_chan);
    vdev_mgr_start_param_update_mlo(mlme_obj, param);
    ((*(param)).channel).chan_id = (*(des_chan)).ch_ieee;
    ((*(param)).channel).pwr = (((*(mlme_obj)).mgmt).generic).tx_power;
    ((*(param)).channel).mhz = (((*(des_chan)).ch_freq) as u32);
    mlme_channel_param::__bf_set_half_rate((((&raw mut (*(param)).channel)) as *mut mlme_channel_param), (((((*(mlme_obj)).mgmt).rate_info).half_rate) as u32));
    mlme_channel_param::__bf_set_quarter_rate((((&raw mut (*(param)).channel)) as *mut mlme_channel_param), (((((*(mlme_obj)).mgmt).rate_info).quarter_rate) as u32));
    if vdev_mgr_is_opmode_sap_or_p2p_go(op_mode) {
        mlme_channel_param::__bf_set_dfs_set((((&raw mut (*(param)).channel)) as *mut mlme_channel_param), ((wlan_reg_is_dfs_for_freq(pdev, (((*(des_chan)).ch_freq) as u32))) as u32));
    }
    mlme_channel_param::__bf_set_is_chan_passive((((&raw mut (*(param)).channel)) as *mut mlme_channel_param), ((utils_is_dfs_chan_for_freq(pdev, ((*(param)).channel).mhz)) as u32));
    mlme_channel_param::__bf_set_allow_ht((((&raw mut (*(param)).channel)) as *mut mlme_channel_param), (((((*(mlme_obj)).proto).ht_info).allow_ht) as u32));
    mlme_channel_param::__bf_set_allow_vht((((&raw mut (*(param)).channel)) as *mut mlme_channel_param), (((((*(mlme_obj)).proto).vht_info).allow_vht) as u32));
    ((*(param)).channel).phy_mode = (((*(mlme_obj)).mgmt).generic).phy_mode;
    ((*(param)).channel).cfreq1 = (*(des_chan)).ch_cfreq1;
    ((*(param)).channel).cfreq2 = (*(des_chan)).ch_cfreq2;
    ((*(param)).channel).maxpower = (((((*(mlme_obj)).mgmt).generic).maxpower) as i8);
    ((*(param)).channel).minpower = (((((*(mlme_obj)).mgmt).generic).minpower) as i8);
    ((*(param)).channel).maxregpower = (((((*(mlme_obj)).mgmt).generic).maxregpower) as i8);
    ((*(param)).channel).antennamax = (((*(mlme_obj)).mgmt).generic).antennamax;
    ((*(param)).channel).reg_class_id = (((*(mlme_obj)).mgmt).generic).reg_class_id;
    (*(param)).bcn_tx_rate_code = vdev_mgr_fetch_ratecode(mlme_obj);
    (*(param)).ldpc_rx_enabled = ((((*(mlme_obj)).proto).generic).ldpc) != 0;
    mbss = (((&raw mut ((*(mlme_obj)).mgmt).mbss_11ax)) as *mut vdev_mlme_mbss_11ax);
    (*(param)).mbssid_flags = (*(mbss)).mbssid_flags;
    (*(param)).mbssid_multi_group_flag = (((*(mbss)).is_multi_mbssid) as u8);
    (*(param)).mbssid_multi_group_id = (*(mbss)).grp_id;
    (*(param)).vdevid_trans = (*(mbss)).vdevid_trans;
    if (((((((*(mlme_obj)).mgmt).generic).r#type) as i32)) == ((1 as i32))) {
        (*(param)).hidden_ssid = (((*(mlme_obj)).mgmt).ap).hidden_ssid;
        vdev_mgr_start_param_update_cac_ms(vdev, param);
    }
    wlan_vdev_mlme_get_ssid(vdev, (((&raw mut ((*(param)).ssid).ssid)) as *mut u8), (((&raw mut ((*(param)).ssid).length)) as *mut u8));
    wlan_objmgr_pdev_release_ref(pdev, (((1 as i32)) as u32));
    return (0 as u32);
}

// source line 620
unsafe extern "C" fn vdev_mgr_get_target_tsf(mut param: *mut vdev_start_params, mut vdev: *mut wlan_objmgr_vdev) {
    let mut target_tsf: u64 = (0 as u64);
    (*(param)).target_tsf_us_lo = (0 as u32);
    (*(param)).target_tsf_us_hi = (0 as u32);
    target_tsf = wlan_ll_sap_get_target_tsf_for_vdev_restart(vdev);
    if (target_tsf) != 0 {
        (*(param)).target_tsf_us_lo = ((((target_tsf) & ((((4294967295 as u32)) as u64)))) as u32);
        (*(param)).target_tsf_us_hi = ((((((target_tsf) & ((18446744069414584320 as u64)))) >> (((32 as i32)) as u32))) as u32);
    }
}

// source line 644
unsafe extern "C" fn vdev_update_dfs_master_state(mut vdev: *mut wlan_objmgr_vdev) {
    let mut op_mode: u32 = wlan_vdev_mlme_get_opmode(vdev);
    if ((((op_mode) == ((((1 as i32)) as u32)))) || (((op_mode) == ((((3 as i32)) as u32))))) {
        policy_mgr_update_dfs_master_dynamic_enabled(wlan_vdev_get_psoc(vdev), ((1 as i32)) != 0, ((*(vdev)).vdev_mlme).des_chan);
    }
}

// source line 662
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vdev_mgr_start_send(mut mlme_obj: *mut vdev_mlme_obj, mut restart: bool) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut param: vdev_start_params = { let mut __init: vdev_start_params = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_MLME is NULL\0".as_ptr()) as *const u8), ((b"vdev_mgr_start_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = vdev_mgr_start_param_update(mlme_obj, (((&raw mut (param))) as *mut vdev_start_params));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Param Update Error: %d\0".as_ptr()) as *const u8), ((b"vdev_mgr_start_send\0".as_ptr()) as *const u8), status);
        return status;
    }
    (param).is_restart = restart;
    if (param).is_restart {
        vdev_mgr_get_target_tsf((((&raw mut (param))) as *mut vdev_start_params), (*(mlme_obj)).vdev);
    }
    vdev_update_dfs_master_state((*(mlme_obj)).vdev);
    status = tgt_vdev_mgr_start_send(mlme_obj, (((&raw mut (param))) as *mut vdev_start_params));
    return status;
}

// source line 691
unsafe extern "C" fn vdev_mgr_delete_param_update(mut mlme_obj: *mut vdev_mlme_obj, mut param: *mut vdev_delete_params) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (*(mlme_obj)).vdev;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV is NULL\0".as_ptr()) as *const u8), ((b"vdev_mgr_delete_param_update\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(param)).vdev_id = wlan_vdev_get_id(vdev);
    return (0 as u32);
}

// source line 707
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vdev_mgr_delete_send(mut mlme_obj: *mut vdev_mlme_obj) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut param: vdev_delete_params = core::mem::zeroed::<vdev_delete_params>();
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_MLME is NULL\0".as_ptr()) as *const u8), ((b"vdev_mgr_delete_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = vdev_mgr_delete_param_update(mlme_obj, (((&raw mut (param))) as *mut vdev_delete_params));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Param Update Error: %d\0".as_ptr()) as *const u8), ((b"vdev_mgr_delete_send\0".as_ptr()) as *const u8), status);
        return status;
    }
    status = tgt_vdev_mgr_delete_send(mlme_obj, (((&raw mut (param))) as *mut vdev_delete_params));
    return status;
}

// source line 728
unsafe extern "C" fn vdev_mgr_stop_param_update(mut mlme_obj: *mut vdev_mlme_obj, mut param: *mut vdev_stop_params) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (*(mlme_obj)).vdev;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV is NULL\0".as_ptr()) as *const u8), ((b"vdev_mgr_stop_param_update\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(param)).vdev_id = wlan_vdev_get_id(vdev);
    (*(param)).is_mlo_link_switch = wlan_vdev_mlme_is_mlo_link_switch_in_progress(vdev);
    return (0 as u32);
}

// source line 747
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vdev_mgr_stop_send(mut mlme_obj: *mut vdev_mlme_obj) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut param: vdev_stop_params = { let mut __init: vdev_stop_params = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_MLME is NULL\0".as_ptr()) as *const u8), ((b"vdev_mgr_stop_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = vdev_mgr_stop_param_update(mlme_obj, (((&raw mut (param))) as *mut vdev_stop_params));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Param Update Error: %d\0".as_ptr()) as *const u8), ((b"vdev_mgr_stop_send\0".as_ptr()) as *const u8), status);
        return status;
    }
    status = tgt_vdev_mgr_stop_send(mlme_obj, (((&raw mut (param))) as *mut vdev_stop_params));
    return status;
}

// source line 768
unsafe extern "C" fn vdev_mgr_bcn_tmpl_param_update(mut mlme_obj: *mut vdev_mlme_obj, mut param: *mut beacon_tmpl_params) -> u32 {
    return (0 as u32);
}

// source line 775
unsafe extern "C" fn vdev_mgr_sta_ps_param_update(mut mlme_obj: *mut vdev_mlme_obj, mut param: *mut sta_ps_params) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (*(mlme_obj)).vdev;
    (*(param)).vdev_id = ((wlan_vdev_get_id(vdev)) as u32);
    (*(param)).param_id = (((60 as i32)) as u32);
    (*(param)).value = (((((*(mlme_obj)).proto).sta).uapsd_cfg) as u32);
    return (0 as u32);
}

// source line 788
unsafe extern "C" fn vdev_mgr_up_param_update(mut mlme_obj: *mut vdev_mlme_obj, mut param: *mut vdev_up_params) -> u32 {
    let mut mbss: *mut vdev_mlme_mbss_11ax = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_mbss_11ax);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut bssid: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut bcast_mac: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut entry: *mut scan_cache_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry);
    let mut chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    '__lbl_update_tx_prof: {
        bcast_mac = { let mut __init: qdf_mac_addr = core::mem::zeroed();
__init.bytes[0] = (((255 as i32)) as u8);
__init.bytes[1] = (((255 as i32)) as u8);
__init.bytes[2] = (((255 as i32)) as u8);
__init.bytes[3] = (((255 as i32)) as u8);
__init.bytes[4] = (((255 as i32)) as u8);
__init.bytes[5] = (((255 as i32)) as u8);
__init };
        vdev = (*(mlme_obj)).vdev;
        (*(param)).vdev_id = wlan_vdev_get_id(vdev);
        (*(param)).assoc_id = (((*(mlme_obj)).proto).sta).assoc_id;
        mbss = (((&raw mut ((*(mlme_obj)).mgmt).mbss_11ax)) as *mut vdev_mlme_mbss_11ax);
        wlan_vdev_mgr_get_param_bssid(vdev, (((&raw mut (bssid))) as *mut u8));
        if ((wlan_vdev_mlme_get_opmode(vdev)) == ((0 as u32))) {
            if (!(((*(mbss)).profile_num) != 0)) {
                entry = wlan_scan_get_entry_by_bssid(wlan_vdev_get_pdev(vdev), (((((&raw mut (bssid))) as *mut u8)) as *mut qdf_mac_addr));
                if !(entry).is_null() {
                    chan = wlan_vdev_mlme_get_bss_chan(vdev);
                    mlme_set_mbssid_info(vdev, (((&raw mut (*(entry)).mbssid_info)) as *mut scan_mbssid_info), (((*(chan)).ch_freq) as u32));
                    util_scan_free_cache_entry(entry);
                }
            }
            __qdf_trace_noop((((104 as i32)) as u32), ((b"trans BSSID %pM non-trans BSSID %pM profile_idx %d, profile_num %d\0".as_ptr()) as *const u8), (((&raw mut (*(mbss)).trans_bssid)) as *mut u8), (((&raw mut (*(mbss)).non_trans_bssid)) as *mut u8), (*(mbss)).profile_idx, (*(mbss)).profile_num);
            if (!((qdf_mem_cmp((((((&raw mut (bcast_mac).bytes)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut (*(mbss)).trans_bssid)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)) {
                break '__lbl_update_tx_prof;
            }
            if (((qdf_mem_cmp((((((&raw mut (bssid))) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut (*(mbss)).trans_bssid)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0) && ((qdf_mem_cmp((((((&raw mut (bssid))) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut (*(mbss)).non_trans_bssid)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)) {
                return (0 as u32);
            }
        }
    } // label: update_tx_prof
    (*(param)).profile_idx = (*(mbss)).profile_idx;
    (*(param)).profile_num = (*(mbss)).profile_num;
    qdf_mem_copy((((((&raw mut (*(param)).trans_bssid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(mbss)).trans_bssid)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    return (0 as u32);
    0 as u32
}

// source line 841
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vdev_mgr_configure_fd_for_sap(mut mlme_obj: *mut vdev_mlme_obj) -> u32 {
    let mut fils_param: config_fils_params = core::mem::zeroed::<config_fils_params>();
    let mut mbss: *mut vdev_mlme_mbss_11ax = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_mbss_11ax);
    let mut is_non_tx_vdev: bool = false;
    let mut is_6g_sap_fd_enabled: bool = false;
    '__lbl_send_cmd: {
        fils_param = { let mut __init: config_fils_params = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
        if (((!(!(((*((*(mlme_obj)).vdev)).vdev_mlme).des_chan).is_null()))) || ((!(wlan_reg_is_6ghz_chan_freq((*(((*((*(mlme_obj)).vdev)).vdev_mlme).des_chan)).ch_freq))))) {
            return (0 as u32);
        }
        mbss = (((&raw mut ((*(mlme_obj)).mgmt).mbss_11ax)) as *mut vdev_mlme_mbss_11ax);
        is_non_tx_vdev = ((((!(mbss).is_null()) && (((*(mbss)).profile_idx) != 0))) && (((*(mbss)).profile_num) != 0));
        if is_non_tx_vdev {
            return (0 as u32);
        }
        is_6g_sap_fd_enabled = (wlan_vdev_mlme_feat_ext_cap_get((*(mlme_obj)).vdev, (2147483648 as u32))) != 0;
        __qdf_trace_noop((((104 as i32)) as u32), ((b"SAP FD enabled %d\0".as_ptr()) as *const u8), ((is_6g_sap_fd_enabled) as i32));
        (fils_param).vdev_id = wlan_vdev_get_id((*(mlme_obj)).vdev);
        if wlan_mlme_is_fd_disabled_in_6ghz_band((*(mlme_obj)).vdev) {
            break '__lbl_send_cmd;
        }
        if is_6g_sap_fd_enabled {
            (fils_param).fd_period = (((20 as i32)) as u32);
        } else {
            if (wlan_vdev_mlme_feat_ext2_cap_get((*(mlme_obj)).vdev, (((8 as i32)) as u32))) != 0 {
                config_fils_params::__bf_set_send_prb_rsp_frame((((&raw mut (fils_param))) as *mut config_fils_params), (((1 as i32)) as u32));
                (fils_param).fd_period = (((20 as i32)) as u32);
            } else {
                __qdf_trace_noop((((104 as i32)) as u32), ((b"SAP FD and 20TU Prb both are disabled\0".as_ptr()) as *const u8));
            }
        }
    } // label: send_cmd
    return tgt_vdev_mgr_fils_enable_send(mlme_obj, (((&raw mut (fils_param))) as *mut config_fils_params));
    0 as u32
}

// source line 886
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vdev_mgr_up_send(mut mlme_obj: *mut vdev_mlme_obj) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut param: vdev_up_params = { let mut __init: vdev_up_params = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    let mut ps_param: sta_ps_params = { let mut __init: sta_ps_params = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    let mut bcn_tmpl_param: beacon_tmpl_params = { let mut __init: beacon_tmpl_params = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    let mut opmode: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_MLME is NULL\0".as_ptr()) as *const u8), ((b"vdev_mgr_up_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    vdev = (*(mlme_obj)).vdev;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV is NULL\0".as_ptr()) as *const u8), ((b"vdev_mgr_up_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    vdev_mgr_up_param_update(mlme_obj, (((&raw mut (param))) as *mut vdev_up_params));
    vdev_mgr_bcn_tmpl_param_update(mlme_obj, (((&raw mut (bcn_tmpl_param))) as *mut beacon_tmpl_params));
    opmode = wlan_vdev_mlme_get_opmode(vdev);
    if ((opmode) == ((0 as u32))) {
        vdev_mgr_sta_ps_param_update(mlme_obj, (((&raw mut (ps_param))) as *mut sta_ps_params));
        status = tgt_vdev_mgr_sta_ps_param_send(mlme_obj, (((&raw mut (ps_param))) as *mut sta_ps_params));
    }
    status = tgt_vdev_mgr_beacon_tmpl_send(mlme_obj, (((&raw mut (bcn_tmpl_param))) as *mut beacon_tmpl_params));
    if (((0 as u32)) != (status)) {
        return status;
    }
    status = tgt_vdev_mgr_up_send(mlme_obj, (((&raw mut (param))) as *mut vdev_up_params));
    if (((0 as u32)) != (status)) {
        return status;
    }
    (((*(mlme_obj)).mgmt).ap).max_chan_switch_time = (0 as u32);
    (((*(mlme_obj)).mgmt).ap).last_bcn_ts_ms = (0 as u64);
    if ((opmode) == ((((1 as i32)) as u32))) {
        status = vdev_mgr_configure_fd_for_sap(mlme_obj);
    }
    return status;
}

// source line 935
unsafe extern "C" fn vdev_mgr_down_param_update(mut mlme_obj: *mut vdev_mlme_obj, mut param: *mut vdev_down_params) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (*(mlme_obj)).vdev;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV is NULL\0".as_ptr()) as *const u8), ((b"vdev_mgr_down_param_update\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(param)).vdev_id = wlan_vdev_get_id(vdev);
    return (0 as u32);
}

// source line 952
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vdev_mgr_down_send(mut mlme_obj: *mut vdev_mlme_obj) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut param: vdev_down_params = { let mut __init: vdev_down_params = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_MLME is NULL\0".as_ptr()) as *const u8), ((b"vdev_mgr_down_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = vdev_mgr_down_param_update(mlme_obj, (((&raw mut (param))) as *mut vdev_down_params));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Param Update Error: %d\0".as_ptr()) as *const u8), ((b"vdev_mgr_down_send\0".as_ptr()) as *const u8), status);
        return status;
    }
    status = tgt_vdev_mgr_down_send(mlme_obj, (((&raw mut (param))) as *mut vdev_down_params));
    return status;
}

// source line 973
unsafe extern "C" fn vdev_mgr_peer_flush_tids_param_update(mut mlme_obj: *mut vdev_mlme_obj, mut param: *mut peer_flush_params, mut mac: *mut u8, mut peer_tid_bitmap: u32) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (*(mlme_obj)).vdev;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV is NULL\0".as_ptr()) as *const u8), ((b"vdev_mgr_peer_flush_tids_param_update\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(param)).vdev_id = wlan_vdev_get_id(vdev);
    (*(param)).peer_tid_bitmap = peer_tid_bitmap;
    qdf_mem_copy((((((&raw mut (*(param)).peer_mac)) as *mut u8)) as *mut core::ffi::c_void), ((mac) as *const core::ffi::c_void), (((6 as i32)) as u32));
    return (0 as u32);
}

// source line 993
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vdev_mgr_peer_flush_tids_send(mut mlme_obj: *mut vdev_mlme_obj, mut mac: *mut u8, mut peer_tid_bitmap: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut param: peer_flush_params = { let mut __init: peer_flush_params = core::mem::zeroed();
__init.peer_tid_bitmap = (0 as u32);
__init };
    if (((!(!(mlme_obj).is_null()))) || ((!(!(mac).is_null())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"vdev_mgr_peer_flush_tids_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = vdev_mgr_peer_flush_tids_param_update(mlme_obj, (((&raw mut (param))) as *mut peer_flush_params), mac, peer_tid_bitmap);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Param Update Error: %d\0".as_ptr()) as *const u8), ((b"vdev_mgr_peer_flush_tids_send\0".as_ptr()) as *const u8), status);
        return status;
    }
    status = tgt_vdev_mgr_peer_flush_tids_send(mlme_obj, (((&raw mut (param))) as *mut peer_flush_params));
    return status;
}

// source line 1017
unsafe extern "C" fn vdev_mgr_multiple_restart_param_update(mut pdev: *mut wlan_objmgr_pdev, mut chan: *mut mlme_channel_param, mut disable_hw_ack: u32, mut vdev_ids: *mut u32, mut num_vdevs: u32, mut mvr_param: *mut vdev_mlme_mvr_param, mut param: *mut multiple_vdev_restart_params) -> u32 {
    (*(param)).pdev_id = ((wlan_objmgr_pdev_get_pdev_id(pdev)) as u32);
    (*(param)).requestor_id = (((4660 as i32)) as u32);
    (*(param)).disable_hw_ack = disable_hw_ack;
    (*(param)).cac_duration_ms = (((67000 as i32)) as u32);
    (*(param)).num_vdevs = num_vdevs;
    qdf_mem_copy((((((&raw mut (*(param)).ch_param)) as *mut mlme_channel_param)) as *mut core::ffi::c_void), ((chan) as *const core::ffi::c_void), (((32u64)) as u32));
    (*(param)).vdev_ids = vdev_ids;
    (*(param)).mvr_param = mvr_param;
    (*(param)).max_vdevs = ((wlan_pdev_get_max_vdev_count(pdev)) as u32);
    (*(param)).mvr_bmap_enabled = wlan_pdev_nif_feat_cap_get(pdev, (((67108864 as i32)) as u32));
    return (0 as u32);
}

// source line 1044
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vdev_mgr_multiple_restart_send(mut pdev: *mut wlan_objmgr_pdev, mut chan: *mut mlme_channel_param, mut disable_hw_ack: u32, mut vdev_ids: *mut u32, mut num_vdevs: u32, mut mvr_param: *mut vdev_mlme_mvr_param) -> u32 {
    let mut param: multiple_vdev_restart_params = { let mut __init: multiple_vdev_restart_params = core::mem::zeroed();
__init.pdev_id = (0 as u32);
__init };
    vdev_mgr_multiple_restart_param_update(pdev, chan, disable_hw_ack, vdev_ids, num_vdevs, mvr_param, (((&raw mut (param))) as *mut multiple_vdev_restart_params));
    return tgt_vdev_mgr_multiple_vdev_restart_send(pdev, (((&raw mut (param))) as *mut multiple_vdev_restart_params));
}

// source line 1063
unsafe extern "C" fn vdev_mgr_set_custom_aggr_size_param_update(mut mlme_obj: *mut vdev_mlme_obj, mut param: *mut set_custom_aggr_size_params, mut is_amsdu: bool) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (*(mlme_obj)).vdev;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV is NULL\0".as_ptr()) as *const u8), ((b"vdev_mgr_set_custom_aggr_size_param_update\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    set_custom_aggr_size_params::__bf_set_aggr_type(((param) as *mut set_custom_aggr_size_params), (((if (((is_amsdu) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u32));
    set_custom_aggr_size_params::__bf_set_rx_aggr_size_disable(((param) as *mut set_custom_aggr_size_params), (((1 as i32)) as u32));
    (*(param)).tx_aggr_size = (((if (((is_amsdu) as i32)) != 0 { (((((*(mlme_obj)).mgmt).generic).amsdu) as i32) } else { (((((*(mlme_obj)).mgmt).generic).ampdu) as i32) })) as u32);
    (*(param)).vdev_id = ((wlan_vdev_get_id(vdev)) as u32);
    return (0 as u32);
}

// source line 1090
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vdev_mgr_set_custom_aggr_size_send(mut vdev_mlme: *mut vdev_mlme_obj, mut is_amsdu: bool) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut param: set_custom_aggr_size_params = { let mut __init: set_custom_aggr_size_params = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    status = vdev_mgr_set_custom_aggr_size_param_update(vdev_mlme, (((&raw mut (param))) as *mut set_custom_aggr_size_params), is_amsdu);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Param Update Error: %d\0".as_ptr()) as *const u8), ((b"vdev_mgr_set_custom_aggr_size_send\0".as_ptr()) as *const u8), status);
        return status;
    }
    return tgt_vdev_mgr_set_custom_aggr_size_send(vdev_mlme, (((&raw mut (param))) as *mut set_custom_aggr_size_params));
}

// source line 1107
unsafe extern "C" fn vdev_mgr_peer_delete_all_param_update(mut mlme_obj: *mut vdev_mlme_obj, mut param: *mut peer_delete_all_params) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (*(mlme_obj)).vdev;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV is NULL\0".as_ptr()) as *const u8), ((b"vdev_mgr_peer_delete_all_param_update\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(param)).vdev_id = wlan_vdev_get_id(vdev);
    return (0 as u32);
}

// source line 1123
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vdev_mgr_peer_delete_all_send(mut mlme_obj: *mut vdev_mlme_obj) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut param: peer_delete_all_params = { let mut __init: peer_delete_all_params = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"vdev_mgr_peer_delete_all_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = vdev_mgr_peer_delete_all_param_update(mlme_obj, (((&raw mut (param))) as *mut peer_delete_all_params));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Param Update Error: %d\0".as_ptr()) as *const u8), ((b"vdev_mgr_peer_delete_all_send\0".as_ptr()) as *const u8), status);
        return status;
    }
    vdev = (*(mlme_obj)).vdev;
    status = tgt_vdev_mgr_peer_delete_all_send(vdev, (((&raw mut (param))) as *mut peer_delete_all_params));
    return status;
}

// source line 1148
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vdev_mgr_send_set_mac_addr(mut mac_addr: qdf_mac_addr, mut mld_addr: qdf_mac_addr, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    return tgt_vdev_mgr_send_set_mac_addr(mac_addr, mld_addr, vdev);
}

// source line 1155
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vdev_mgr_cdp_vdev_attach(mut mlme_obj: *mut vdev_mlme_obj) -> u32 {
    return tgt_vdev_mgr_cdp_vdev_attach(mlme_obj);
}

// source line 1160
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vdev_mgr_cdp_vdev_detach(mut mlme_obj: *mut vdev_mlme_obj) -> u32 {
    return tgt_vdev_mgr_cdp_vdev_detach(mlme_obj);
}

