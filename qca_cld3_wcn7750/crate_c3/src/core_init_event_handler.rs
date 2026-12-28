// ===========================================================================
// LAYER 1: Module Core Logic — init_event_handler
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/target_if/init_deinit/src/init_event_handler.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 52
unsafe extern "C" fn init_deinit_set_send_init_cmd(mut psoc: *mut wlan_objmgr_psoc, mut tgt_hdl: *mut target_psoc_info) {
    ((*(tgt_hdl)).info).wmi_service_ready = ((1 as i32)) != 0;
    init_deinit_prepare_send_init_cmd(psoc, tgt_hdl);
}

// source line 62
unsafe extern "C" fn init_deinit_update_p2p_p2p_conc_support(mut wmi_handle: *mut wmi_unified, mut psoc: *mut wlan_objmgr_psoc) {
    if wmi_service_enabled(wmi_handle, (((254 as i32)) as u32)) {
        wlan_psoc_nif_fw_ext_cap_set(psoc, (((536870912 as i32)) as u32));
    } else {
        __qdf_trace_noop((((73 as i32)) as u32), ((b"P2P + P2P conc disabled\0".as_ptr()) as *const u8));
    }
}

// source line 91
#[inline(always)]
unsafe extern "C" fn init_deinit_update_rssi_dbm_conv_support(mut wmi_handle: *mut wmi_unified, mut psoc: *mut wlan_objmgr_psoc) {
}

// source line 98
#[inline(always)]
unsafe extern "C" fn init_deinit_update_wifi_pos_caps(mut wmi_handle: *mut wmi_unified, mut psoc: *mut wlan_objmgr_psoc) {
    if wmi_service_enabled(wmi_handle, (((272 as i32)) as u32)) {
        wlan_psoc_nif_fw_ext_cap_set(psoc, (2147483648 as u32));
    }
    if wmi_service_enabled(wmi_handle, (((273 as i32)) as u32)) {
        wlan_psoc_nif_fw_ext2_cap_set(psoc, (((1 as i32)) as u32));
    }
    if wmi_service_enabled(wmi_handle, (((274 as i32)) as u32)) {
        wlan_psoc_nif_fw_ext2_cap_set(psoc, (((512 as i32)) as u32));
    }
    if wmi_service_enabled(wmi_handle, (((271 as i32)) as u32)) {
        wlan_psoc_nif_fw_ext2_cap_set(psoc, (((2 as i32)) as u32));
    }
    if wmi_service_enabled(wmi_handle, (((270 as i32)) as u32)) {
        wlan_psoc_nif_fw_ext2_cap_set(psoc, (((4 as i32)) as u32));
    }
}

// source line 133
unsafe extern "C" fn init_deinit_update_roam_stats_cap(mut wmi_handle: *mut wmi_unified, mut psoc: *mut wlan_objmgr_psoc) {
    if wmi_service_enabled(wmi_handle, (((276 as i32)) as u32)) {
        wlan_psoc_nif_fw_ext2_cap_set(psoc, (((8 as i32)) as u32));
    }
}

// source line 163
unsafe extern "C" fn init_deinit_update_tx_ilp_cap(mut psoc: *mut wlan_objmgr_psoc, mut info: *mut tgt_info) {
}

// source line 179
unsafe extern "C" fn init_deinit_update_multi_client_ll_caps(mut wmi_handle: *mut wmi_unified, mut psoc: *mut wlan_objmgr_psoc) {
    if wmi_service_enabled(wmi_handle, (((277 as i32)) as u32)) {
        wlan_psoc_nif_fw_ext2_cap_set(psoc, (((16 as i32)) as u32));
    }
}

// source line 204
unsafe extern "C" fn init_deinit_update_vendor_handoff_control_caps(mut wmi_handle: *mut wmi_unified, mut psoc: *mut wlan_objmgr_psoc) {
    if wmi_service_enabled(wmi_handle, (((278 as i32)) as u32)) {
        wlan_psoc_nif_fw_ext2_cap_set(psoc, (((32 as i32)) as u32));
    }
}

// source line 220
unsafe extern "C" fn init_deinit_update_tdls_caps(mut wmi: *mut wmi_unified, mut psoc: *mut wlan_objmgr_psoc) {
    if wmi_service_enabled(wmi, (((281 as i32)) as u32)) {
        wlan_psoc_nif_fw_ext2_cap_set(psoc, (((256 as i32)) as u32));
    }
}

// source line 251
unsafe extern "C" fn init_deinit_service_ready_event_handler(mut scn_handle: *mut core::ffi::c_void, mut event: *mut u8, mut data_len: u32) -> i32 {
    let mut err_code: i32 = 0 as i32;
    let mut grp_id: u8 = 0 as u8;
    let mut chip_id: u8 = 0 as u8;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut tgt_hdl: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    let mut legacy_callback: Option<unsafe extern "C" fn(u32, *mut core::ffi::c_void, *mut u8, u32) -> i32> = (Option::<unsafe extern "C" fn(u32, *mut core::ffi::c_void, *mut u8, u32) -> i32>::None);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut ret_val: u32 = 0 as u32;
    '__lbl_exit: {
        if (!(!(scn_handle).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scn handle NULL in service ready handler\0".as_ptr()) as *const u8), ((b"init_deinit_service_ready_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        psoc = target_if_get_psoc_from_scn_hdl(scn_handle);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null in service ready handler\0".as_ptr()) as *const u8), ((b"init_deinit_service_ready_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        tgt_hdl = wlan_psoc_get_tgt_if_handle(psoc);
        if (!(!(tgt_hdl).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_psoc_info is null in service ready ev\0".as_ptr()) as *const u8), ((b"init_deinit_service_ready_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        ret_val = target_if_sw_version_check(psoc, tgt_hdl, event);
        wmi_handle = target_psoc_get_wmi_hdl(tgt_hdl);
        err_code = init_deinit_populate_service_bitmap(wmi_handle, event, (((&raw mut ((*(tgt_hdl)).info).service_bitmap)) as *mut u32));
        if (err_code) != 0 {
            break '__lbl_exit;
        }
        err_code = init_deinit_populate_fw_version_cmd(wmi_handle, event);
        if (err_code) != 0 {
            break '__lbl_exit;
        }
        err_code = init_deinit_populate_target_cap(wmi_handle, event, (((&raw mut ((*(tgt_hdl)).info).target_caps)) as *mut wlan_psoc_target_capability_info));
        if (err_code) != 0 {
            break '__lbl_exit;
        }
        err_code = init_deinit_populate_phy_reg_cap(psoc, wmi_handle, event, (((&raw mut (*(tgt_hdl)).info)) as *mut tgt_info), ((1 as i32)) != 0);
        if (err_code) != 0 {
            break '__lbl_exit;
        }
        if ((init_deinit_validate_160_80p80_fw_caps(psoc, tgt_hdl)) != ((0 as u32))) {
            wlan_psoc_nif_op_flag_set(psoc, (((1 as i32)) as u32));
        }
        if (((((wmi_service_enabled(wmi_handle, (((35 as i32)) as u32))) as i32)) != 0) || ((((wmi_service_enabled(wmi_handle, (((62 as i32)) as u32))) as i32)) != 0)) {
            wlan_psoc_nif_fw_ext_cap_set(psoc, (((1024 as i32)) as u32));
        }
        if wmi_service_enabled(wmi_handle, (((139 as i32)) as u32)) {
            wlan_psoc_nif_fw_ext_cap_set(psoc, (((4096 as i32)) as u32));
        }
        if wmi_service_enabled(wmi_handle, (((100 as i32)) as u32)) {
            wlan_psoc_nif_fw_ext_cap_set(psoc, (((256 as i32)) as u32));
        }
        if wmi_service_enabled(wmi_handle, (((154 as i32)) as u32)) {
            wlan_psoc_nif_fw_ext_cap_set(psoc, (((8192 as i32)) as u32));
        }
        if wmi_service_enabled(wmi_handle, (((155 as i32)) as u32)) {
            wlan_psoc_nif_fw_ext_cap_set(psoc, (((16384 as i32)) as u32));
        }
        if wmi_service_enabled(wmi_handle, (((149 as i32)) as u32)) {
            __qdf_trace_noop((((73 as i32)) as u32), ((b" BSS COLOR OFFLOAD supported\0".as_ptr()) as *const u8));
        }
        if wmi_service_enabled(wmi_handle, (((173 as i32)) as u32)) {
            wlan_psoc_nif_fw_ext_cap_set(psoc, (((65536 as i32)) as u32));
        }
        if wmi_service_enabled(wmi_handle, (((157 as i32)) as u32)) {
            wlan_psoc_nif_fw_ext_cap_set(psoc, (((131072 as i32)) as u32));
        }
        if wmi_service_enabled(wmi_handle, (((217 as i32)) as u32)) {
            wlan_psoc_nif_fw_ext_cap_set(psoc, (((8388608 as i32)) as u32));
        }
        if wmi_service_enabled(wmi_handle, (((186 as i32)) as u32)) {
            wlan_psoc_nif_fw_ext_cap_set(psoc, (((524288 as i32)) as u32));
        }
        if wmi_service_enabled(wmi_handle, (((192 as i32)) as u32)) {
            wlan_psoc_nif_fw_ext_cap_set(psoc, (((1048576 as i32)) as u32));
        }
        if wmi_service_enabled(wmi_handle, (((198 as i32)) as u32)) {
            wlan_psoc_nif_fw_ext_cap_set(psoc, (((2097152 as i32)) as u32));
        }
        if wmi_service_enabled(wmi_handle, (((249 as i32)) as u32)) {
            wlan_psoc_nif_fw_ext_cap_set(psoc, (((67108864 as i32)) as u32));
        }
        if wmi_service_enabled(wmi_handle, (((250 as i32)) as u32)) {
            wlan_psoc_nif_fw_ext_cap_set(psoc, (((134217728 as i32)) as u32));
        }
        __qdf_trace_noop((((73 as i32)) as u32), ((b" TT support %d, Wide BW Scan %d, SW cal %d\0".as_ptr()) as *const u8), ((wlan_psoc_nif_fw_ext_cap_get(psoc, (((1024 as i32)) as u32))) as i32), ((wlan_psoc_nif_fw_ext_cap_get(psoc, (((4096 as i32)) as u32))) as i32), ((wlan_psoc_nif_fw_ext_cap_get(psoc, (((256 as i32)) as u32))) as i32));
        target_if_mesh_support_enable(psoc, tgt_hdl, event);
        target_if_eapol_minrate_enable(psoc, tgt_hdl, event);
        target_if_smart_antenna_enable(psoc, tgt_hdl, event);
        target_if_cfr_support_enable(psoc, tgt_hdl, event);
        target_if_peer_cfg_enable(psoc, tgt_hdl, event);
        target_if_atf_cfg_enable(psoc, tgt_hdl, event);
        if wmi_service_enabled(wmi_handle, (((257 as i32)) as u32)) {
            if (((((((init_deinit_mlo_get_group_id(psoc, (((&raw mut (grp_id))) as *mut u8))) as i32)) != 0) && ((((init_deinit_mlo_get_chip_id(psoc, (((&raw mut (chip_id))) as *mut u8))) as i32)) != 0))) && ((((init_deinit_mlo_is_shmem_capable(psoc, grp_id, chip_id)) as i32)) != 0)) {
                wlan_psoc_nif_feat_cap_set(psoc, (((1073741824 as i32)) as u32));
            }
        }
        target_if_lteu_cfg_enable(psoc, tgt_hdl, event);
        if wmi_service_enabled(wmi_handle, (((185 as i32)) as u32)) {
            wlan_psoc_nif_fw_ext_cap_set(psoc, (((262144 as i32)) as u32));
        }
        if wmi_service_enabled(wmi_handle, (((220 as i32)) as u32)) {
            wlan_psoc_nif_fw_ext_cap_set(psoc, (((16777216 as i32)) as u32));
        }
        if wmi_service_enabled(wmi_handle, (((264 as i32)) as u32)) {
            wlan_psoc_nif_fw_ext_cap_set(psoc, (((1073741824 as i32)) as u32));
        }
        if wmi_service_enabled(wmi_handle, (((221 as i32)) as u32)) {
            wlan_psoc_nif_fw_ext_cap_set(psoc, (((33554432 as i32)) as u32));
        }
        init_deinit_update_roam_stats_cap(wmi_handle, psoc);
        init_deinit_update_wifi_pos_caps(wmi_handle, psoc);
        init_deinit_update_tdls_caps(wmi_handle, psoc);
        init_deinit_pdev_wsi_stats_info_support(wmi_handle, psoc);
        init_deinit_mlo_tsf_sync_support(wmi_handle, psoc);
        if ((((((wlan_psoc_get_max_peer_count(psoc)) as u32)) > ((((*(tgt_hdl)).info).wlan_res_cfg).num_active_peers))) && (((((wlan_psoc_get_max_peer_count(psoc)) as u32)) < ((((((*(tgt_hdl)).info).wlan_res_cfg).num_peers).wrapping_sub((((*(tgt_hdl)).info).wlan_res_cfg).num_vdevs)))))) {
            (((*(tgt_hdl)).info).wlan_res_cfg).num_peers = ((((wlan_psoc_get_max_peer_count(psoc)) as u32)).wrapping_add((((*(tgt_hdl)).info).wlan_res_cfg).num_vdevs));
        }
        legacy_callback = target_if_get_psoc_legacy_service_ready_cb();
        if (!((legacy_callback).is_some())) {
            err_code = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        err_code = ((legacy_callback).unwrap_unchecked())((0 as u32), scn_handle, event, data_len);
        init_deinit_chainmask_config(psoc, tgt_hdl);
        if wmi_service_enabled(wmi_handle, (((91 as i32)) as u32)) {
            wlan_psoc_nif_fw_ext_cap_set(psoc, (((2048 as i32)) as u32));
            __qdf_trace_noop((((73 as i32)) as u32), ((b"WMI mgmt service enabled\0".as_ptr()) as *const u8));
        } else {
            wlan_psoc_nif_fw_ext_cap_clear(psoc, (((2048 as i32)) as u32));
            __qdf_trace_noop((((73 as i32)) as u32), ((b"WMI mgmt service disabled\0".as_ptr()) as *const u8));
        }
        init_deinit_update_p2p_p2p_conc_support(wmi_handle, psoc);
        err_code = ((init_deinit_handle_host_mem_req(psoc, tgt_hdl, event)) as i32);
        if ((err_code) != ((0 as i32))) {
            break '__lbl_exit;
        }
        target_if_reg_set_offloaded_info(psoc);
        target_if_reg_set_6ghz_info(psoc);
        target_if_reg_set_5dot9_ghz_info(psoc);
        target_if_twt_fill_tgt_caps(psoc, wmi_handle);
        cdp_soc_set_param(((wlan_psoc_get_dp_handle(psoc)) as *mut cdp_soc_t), (0 as u32), (((*(tgt_hdl)).info).target_caps).num_msdu_desc);
        if wmi_service_enabled(wmi_handle, (((267 as i32)) as u32)) {
            cdp_soc_set_param(((wlan_psoc_get_dp_handle(psoc)) as *mut cdp_soc_t), (((4 as i32)) as u32), (((1 as i32)) as u32));
        }
        if wmi_service_enabled(wmi_handle, (((260 as i32)) as u32)) {
            cdp_soc_set_param(((wlan_psoc_get_dp_handle(psoc)) as *mut cdp_soc_t), (((6 as i32)) as u32), (((1 as i32)) as u32));
        }
        if wmi_service_enabled(wmi_handle, (((182 as i32)) as u32)) {
            wlan_psoc_nif_fw_ext2_cap_set(psoc, (((64 as i32)) as u32));
        }
        init_deinit_update_rssi_dbm_conv_support(wmi_handle, psoc);
        init_deinit_update_multi_client_ll_caps(wmi_handle, psoc);
        init_deinit_update_vendor_handoff_control_caps(wmi_handle, psoc);
        if wmi_service_enabled(wmi_handle, (((293 as i32)) as u32)) {
            wlan_psoc_nif_fw_ext2_cap_set(psoc, (((1024 as i32)) as u32));
        }
        if wmi_service_enabled(wmi_handle, (((294 as i32)) as u32)) {
            wlan_psoc_nif_fw_ext2_cap_set(psoc, (((2048 as i32)) as u32));
        }
        if wmi_service_enabled(wmi_handle, (((324 as i32)) as u32)) {
            wlan_psoc_nif_fw_ext2_cap_set(psoc, (((4096 as i32)) as u32));
        }
        if wmi_service_enabled(wmi_handle, (((92 as i32)) as u32)) {
            __qdf_trace_noop((((73 as i32)) as u32), ((b"Wait for EXT message\0".as_ptr()) as *const u8));
        } else {
            __qdf_trace_noop((((73 as i32)) as u32), ((b"No EXT message, send init command\0".as_ptr()) as *const u8));
            target_psoc_set_num_radios(tgt_hdl, (((1 as i32)) as u8));
            init_deinit_set_send_init_cmd(psoc, tgt_hdl);
        }
        if wmi_service_enabled(wmi_handle, (((306 as i32)) as u32)) {
            cdp_soc_set_param(((wlan_psoc_get_dp_handle(psoc)) as *mut cdp_soc_t), (((7 as i32)) as u32), (((1 as i32)) as u32));
        }
        init_deinit_pdev_wsi_remap_support(wmi_handle, psoc);
    } // label: exit
    return err_code;
    0 as i32
}

// source line 521
unsafe extern "C" fn init_deinit_service_ext2_ready_event_handler(mut scn_handle: *mut core::ffi::c_void, mut event: *mut u8, mut data_len: u32) -> i32 {
    let mut err_code: i32 = 0 as i32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut tgt_hdl: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut info: *mut tgt_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tgt_info);
    let mut legacy_callback: Option<unsafe extern "C" fn(u32, *mut core::ffi::c_void, *mut u8, u32) -> i32> = (Option::<unsafe extern "C" fn(u32, *mut core::ffi::c_void, *mut u8, u32) -> i32>::None);
    let mut val: cdp_config_param_t = core::mem::zeroed::<cdp_config_param_t>();
    let mut status: u32 = 0 as u32;
    let mut opt_power: bool = false;
    '__lbl_exit: {
        err_code = (0 as i32);
        opt_power = ((0 as i32)) != 0;
        if (!(!(scn_handle).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scn handle NULL in service ready ext2 handler\0".as_ptr()) as *const u8), ((b"init_deinit_service_ext2_ready_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        psoc = target_if_get_psoc_from_scn_hdl(scn_handle);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null in service ready ext2 handler\0".as_ptr()) as *const u8), ((b"init_deinit_service_ext2_ready_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        tgt_hdl = wlan_psoc_get_tgt_if_handle(psoc);
        if (!(!(tgt_hdl).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_psoc_info is null in service ready ext2 handler\0".as_ptr()) as *const u8), ((b"init_deinit_service_ext2_ready_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        wmi_handle = target_psoc_get_wmi_hdl(tgt_hdl);
        if (!(!(wmi_handle).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null in service ready ext2 handler\0".as_ptr()) as *const u8), ((b"init_deinit_service_ext2_ready_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        info = (((&raw mut (*(tgt_hdl)).info)) as *mut tgt_info);
        if (((*(info)).wmi_service_status) == ((((1 as i32)) as u32))) {
            return ((22 as i32)).wrapping_neg();
        }
        err_code = init_deinit_populate_service_ready_ext2_param(wmi_handle, event, info);
        if (err_code) != 0 {
            break '__lbl_exit;
        }
        if wmi_service_enabled(wmi_handle, (((234 as i32)) as u32)) {
            target_if_set_reg_cc_ext_supp(tgt_hdl, psoc);
            wlan_psoc_nif_fw_ext_cap_set(psoc, (((268435456 as i32)) as u32));
        }
        if wmi_service_enabled(wmi_handle, (((235 as i32)) as u32)) {
            ((*(info)).wlan_res_cfg).is_host_dfs_320mhz_bangradar_supported = ((1 as i32)) != 0;
        }
        if (((*(info)).service_ext2_param).num_dbr_ring_caps) != 0 {
            err_code = init_deinit_populate_dbr_ring_cap_ext2(psoc, wmi_handle, event, info);
            if (err_code) != 0 {
                break '__lbl_exit;
            }
        }
        err_code = init_deinit_populate_hal_reg_cap_ext2(wmi_handle, event, info);
        if (err_code) != 0 {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to populate hal reg cap ext2\0".as_ptr()) as *const u8), ((b"init_deinit_service_ext2_ready_event_handler\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        err_code = init_deinit_populate_mac_phy_cap_ext2(wmi_handle, event, info);
        if (err_code) != 0 {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to populate mac phy cap ext2\0".as_ptr()) as *const u8), ((b"init_deinit_service_ext2_ready_event_handler\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        target_if_add_11ax_modes(psoc, tgt_hdl);
        err_code = init_deinit_populate_scan_radio_cap_ext2(wmi_handle, event, info);
        if (err_code) != 0 {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to populate scan radio cap ext2\0".as_ptr()) as *const u8), ((b"init_deinit_service_ext2_ready_event_handler\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        err_code = init_deinit_populate_msdu_idx_qtype_map_ext2(wmi_handle, event, info);
        if (err_code) != 0 {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to populate msdu index qtype map ext2\0".as_ptr()) as *const u8), ((b"init_deinit_service_ext2_ready_event_handler\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        init_deinit_update_tx_ilp_cap(psoc, info);
        err_code = init_deinit_populate_twt_cap_ext2(psoc, wmi_handle, event, info);
        if (err_code) != 0 {
            __qdf_trace_noop((((73 as i32)) as u32), ((b"failed to populate twt cap ext2\0".as_ptr()) as *const u8));
        }
        err_code = init_deinit_populate_dbs_or_sbs_cap_ext2(psoc, wmi_handle, event, info);
        if (err_code) != 0 {
            __qdf_trace_noop((((73 as i32)) as u32), ((b"failed to populate dbs_or_sbs cap ext2\0".as_ptr()) as *const u8));
        }
        err_code = init_deinit_populate_sap_coex_capability(psoc, wmi_handle, event);
        if (err_code) != 0 {
            __qdf_trace_noop((((73 as i32)) as u32), ((b"failed to populate sap_coex_capability ext2\0".as_ptr()) as *const u8));
        }
        if (((*(info)).service_ext2_param).num_aux_dev_caps) != 0 {
            err_code = init_deinit_populate_aux_dev_cap_ext2(psoc, wmi_handle, event, info);
            if (err_code) != 0 {
                __qdf_trace_noop((((73 as i32)) as u32), ((b"failed to populate aux_dev cap ext2\0".as_ptr()) as *const u8));
            } else {
                opt_power = ((((((2 as i32)) as u32)) & (((*((*(info)).aux_dev_caps).wrapping_offset(((0 as i32)) as isize))).supported_modes_bitmap))) != 0;
                __qdf_trace_noop((((73 as i32)) as u32), ((b"FW optimize power: %d\0".as_ptr()) as *const u8), ((opt_power) as i32));
                { let __lp = ((&raw mut ((*(info)).wlan_res_cfg).enable_optimize_power)) as *mut bool; let __old = *__lp; let __nv = (__old & ((((opt_power) as i32)) != 0)); *__lp = __nv; __nv };
            }
        }
        if wmi_service_enabled(wmi_handle, (((253 as i32)) as u32)) {
            err_code = init_deinit_populate_rcc_aoa_cap_ext2(psoc, wmi_handle, event, info);
            if (err_code) != 0 {
                __qdf_trace_noop((((73 as i32)) as u32), ((b"failed to populate aoa cap ext2\0".as_ptr()) as *const u8));
            }
        }
        legacy_callback = target_if_get_psoc_legacy_service_ready_cb();
        if (legacy_callback).is_some() {
            if (((legacy_callback).unwrap_unchecked())((((220 as i32)) as u32), scn_handle, event, data_len)) != 0 {
                qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Legacy callback return error!\0".as_ptr()) as *const u8), ((b"init_deinit_service_ext2_ready_event_handler\0".as_ptr()) as *const u8));
                break '__lbl_exit;
            }
        }
        if wmi_service_enabled(wmi_handle, (((302 as i32)) as u32)) {
            __qdf_trace_noop((((73 as i32)) as u32), ((b"Full bw nol supported\0".as_ptr()) as *const u8));
            ((*(info)).wlan_res_cfg).is_full_bw_nol_supported = ((1 as i32)) != 0;
        }
        target_if_wifi_radar_support_enable(psoc, tgt_hdl, event);
        (val).cdp_fw_support_ml_mon = ((*(info)).service_ext2_param).fw_support_ml_mon;
        status = cdp_txrx_set_psoc_param(((wlan_psoc_get_dp_handle(psoc)) as *mut cdp_soc_t), (((26 as i32)) as u32), val);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set fw_support_ml_mon\0".as_ptr()) as *const u8), ((b"init_deinit_service_ext2_ready_event_handler\0".as_ptr()) as *const u8));
        }
        (val).cdp_tx_vdev_nss_support = ((*(info)).service_ext2_param).tx_vdev_nss_support;
        status = cdp_txrx_set_psoc_param(((wlan_psoc_get_dp_handle(psoc)) as *mut cdp_soc_t), (((30 as i32)) as u32), val);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set tx_vdev_nss_support\0".as_ptr()) as *const u8), ((b"init_deinit_service_ext2_ready_event_handler\0".as_ptr()) as *const u8));
        }
        (val).cdp_passthru_ampdu_support = wmi_service_enabled(wmi_handle, (((332 as i32)) as u32));
        status = cdp_txrx_set_psoc_param(((wlan_psoc_get_dp_handle(psoc)) as *mut cdp_soc_t), (((32 as i32)) as u32), val);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set passthru ampdu support\0".as_ptr()) as *const u8), ((b"init_deinit_service_ext2_ready_event_handler\0".as_ptr()) as *const u8));
        }
        wlan_ipa_set_fw_cap_opt_dp_ctrl(((psoc) as *mut core::ffi::c_void), ((*(info)).service_ext2_param).fw_support_opt_dp_ctrl);
        target_if_regulatory_set_ext_tpc(psoc);
        target_if_reg_set_lower_6g_edge_ch_info(psoc);
        target_if_reg_set_disable_upper_6g_edge_ch_info(psoc);
        target_if_reg_set_afc_dev_type(psoc, tgt_hdl);
        target_if_set_regulatory_eirp_preferred_support(psoc);
        target_if_set_regulatory_is_both_psd_eirp_support_for_sp(psoc);
        tgt_if_set_reg_afc_configure(tgt_hdl, psoc);
        init_deinit_set_send_init_cmd(psoc, tgt_hdl);
        return (0 as i32);
    } // label: exit
    (*(info)).wmi_ready = ((0 as i32)) != 0;
    (*(info)).wmi_service_status = (((2 as i32)) as u32);
    return err_code;
    0 as i32
}

// source line 726
unsafe extern "C" fn init_deinit_service_ext_ready_event_handler(mut scn_handle: *mut core::ffi::c_void, mut event: *mut u8, mut data_len: u32) -> i32 {
    let mut err_code: i32 = 0 as i32;
    let mut num_radios: u8 = 0 as u8;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut tgt_hdl: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut info: *mut tgt_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tgt_info);
    let mut legacy_callback: Option<unsafe extern "C" fn(u32, *mut core::ffi::c_void, *mut u8, u32) -> i32> = (Option::<unsafe extern "C" fn(u32, *mut core::ffi::c_void, *mut u8, u32) -> i32>::None);
    let mut status: u32 = 0 as u32;
    '__lbl_exit: {
        if (!(!(scn_handle).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scn handle NULL in service ready handler\0".as_ptr()) as *const u8), ((b"init_deinit_service_ext_ready_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        psoc = target_if_get_psoc_from_scn_hdl(scn_handle);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null in service ready handler\0".as_ptr()) as *const u8), ((b"init_deinit_service_ext_ready_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        tgt_hdl = wlan_psoc_get_tgt_if_handle(psoc);
        if (!(!(tgt_hdl).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_psoc_info is null in service ready ev\0".as_ptr()) as *const u8), ((b"init_deinit_service_ext_ready_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        wmi_handle = target_psoc_get_wmi_hdl(tgt_hdl);
        info = (((&raw mut (*(tgt_hdl)).info)) as *mut tgt_info);
        err_code = init_deinit_populate_service_ready_ext_param(wmi_handle, event, (((&raw mut (*(info)).service_ext_param)) as *mut wlan_psoc_host_service_ext_param));
        if (err_code) != 0 {
            break '__lbl_exit;
        }
        target_psoc_set_num_radios(tgt_hdl, (0 as u8));
        err_code = init_deinit_populate_hw_mode_capability(wmi_handle, event, tgt_hdl);
        if (err_code) != 0 {
            break '__lbl_exit;
        }
        if ((((init_deinit_is_preferred_hw_mode_supported(psoc, tgt_hdl)) as i32)) == ((0 as i32))) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Preferred mode %d not supported\0".as_ptr()) as *const u8), ((b"init_deinit_service_ext_ready_event_handler\0".as_ptr()) as *const u8), (*(info)).preferred_hw_mode);
            break '__lbl_exit;
        }
        num_radios = target_psoc_get_num_radios_for_mode(tgt_hdl, (((*(info)).preferred_hw_mode) as u8));
        target_psoc_set_num_radios(tgt_hdl, num_radios);
        target_if_print_service_ready_ext_param(psoc, tgt_hdl);
        err_code = init_deinit_populate_phy_reg_cap(psoc, wmi_handle, event, info, ((0 as i32)) != 0);
        if (err_code) != 0 {
            break '__lbl_exit;
        }
        if (!(wmi_service_enabled(wmi_handle, (((189 as i32)) as u32)))) {
            target_if_add_11ax_modes(psoc, tgt_hdl);
        }
        status = init_deinit_chainmask_table_alloc((((&raw mut (*(info)).service_ext_param)) as *mut wlan_psoc_host_service_ext_param));
        if (((0 as u32)) == (status)) {
            err_code = init_deinit_populate_chainmask_tables(wmi_handle, event, (((((((&raw mut ((*(info)).service_ext_param).chainmask_table)) as *mut wlan_psoc_host_chainmask_table)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_psoc_host_chainmask_table));
            if (err_code) != 0 {
                break '__lbl_exit;
            }
        } else {
            if ((status) != ((((11 as i32)) as u32))) {
                qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to init chainmask table\0".as_ptr()) as *const u8), ((b"init_deinit_service_ext_ready_event_handler\0".as_ptr()) as *const u8));
                break '__lbl_exit;
            }
        }
        if (((*(info)).service_ext_param).num_dbr_ring_caps) != 0 {
            err_code = init_deinit_populate_dbr_ring_cap(psoc, wmi_handle, event, info);
            if (err_code) != 0 {
                break '__lbl_exit;
            }
        }
        err_code = init_deinit_populate_spectral_bin_scale_params(psoc, wmi_handle, event, info);
        if (err_code) != 0 {
            break '__lbl_exit;
        }
        legacy_callback = target_if_get_psoc_legacy_service_ready_cb();
        if (legacy_callback).is_some() {
            if (((legacy_callback).unwrap_unchecked())((((62 as i32)) as u32), scn_handle, event, data_len)) != 0 {
                qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error Code %d\0".as_ptr()) as *const u8), ((b"init_deinit_service_ext_ready_event_handler\0".as_ptr()) as *const u8), err_code);
                break '__lbl_exit;
            }
        }
        target_if_set_twt_ap_pdev_count(info, tgt_hdl);
        ((*(info)).wlan_res_cfg).max_bssid_indicator = ((*(info)).service_ext_param).max_bssid_indicator;
        if wmi_service_enabled(wmi_handle, (((189 as i32)) as u32)) {
            __qdf_trace_noop((((73 as i32)) as u32), ((b"Wait for EXT2 message\0".as_ptr()) as *const u8));
        } else {
            __qdf_trace_noop((((73 as i32)) as u32), ((b"No EXT2 message, send init command\0".as_ptr()) as *const u8));
            init_deinit_set_send_init_cmd(psoc, tgt_hdl);
        }
        return (0 as i32);
    } // label: exit
    (*(info)).wmi_ready = ((0 as i32)) != 0;
    (*(info)).wmi_service_status = (((1 as i32)) as u32);
    init_deinit_wakeup_host_wait(psoc, tgt_hdl);
    return err_code;
    0 as i32
}

// source line 852
unsafe extern "C" fn init_deinit_service_available_handler(mut scn_handle: *mut core::ffi::c_void, mut event: *mut u8, mut data_len: u32) -> i32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut tgt_hdl: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(scn_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scn handle NULL\0".as_ptr()) as *const u8), ((b"init_deinit_service_available_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    psoc = target_if_get_psoc_from_scn_hdl(scn_handle);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"init_deinit_service_available_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    tgt_hdl = wlan_psoc_get_tgt_if_handle(psoc);
    if (!(!(tgt_hdl).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_psoc_info is null\0".as_ptr()) as *const u8), ((b"init_deinit_service_available_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = target_psoc_get_wmi_hdl(tgt_hdl);
    if ((wmi_save_ext_service_bitmap(wmi_handle, ((event) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) != ((0 as u32))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to save ext service bitmap\0".as_ptr()) as *const u8), ((b"init_deinit_service_available_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1076
unsafe extern "C" fn init_deinit_mlo_update_soc_ready(mut psoc: *mut wlan_objmgr_psoc) {
}

// source line 1078
unsafe extern "C" fn init_deinit_mlo_update_pdev_ready(mut psoc: *mut wlan_objmgr_psoc, mut num_radios: u8) {
}

// source line 1082
unsafe extern "C" fn init_deinit_pdev_wsi_stats_info_support(mut wmi_handle: *mut wmi_unified, mut psoc: *mut wlan_objmgr_psoc) {
}

// source line 1085
unsafe extern "C" fn init_deinit_mlo_tsf_sync_support(mut wmi_handle: *mut wmi_unified, mut psoc: *mut wlan_objmgr_psoc) {
    let mut mlo_tsf_sync_enab: bool = ((0 as i32)) != 0;
    if wmi_service_enabled(wmi_handle, (((295 as i32)) as u32)) {
        mlo_tsf_sync_enab = ((1 as i32)) != 0;
    }
    __qdf_trace_noop((((73 as i32)) as u32), ((b"mlo_tsf_sync_enab %d\0".as_ptr()) as *const u8), ((mlo_tsf_sync_enab) as i32));
    mlo_update_tsf_sync_support(psoc, mlo_tsf_sync_enab);
}

// source line 1098
unsafe extern "C" fn init_deinit_pdev_wsi_remap_support(mut wmi_handle: *mut wmi_unified, mut psoc: *mut wlan_objmgr_psoc) {
}

// source line 1102
unsafe extern "C" fn init_deinit_mlo_get_group_id(mut psoc: *mut wlan_objmgr_psoc, mut grp_id: *mut u8) -> bool {
    return ((0 as i32)) != 0;
}

// source line 1108
unsafe extern "C" fn init_deinit_mlo_get_chip_id(mut psoc: *mut wlan_objmgr_psoc, mut chip_id: *mut u8) -> bool {
    return ((0 as i32)) != 0;
}

// source line 1114
unsafe extern "C" fn init_deinit_mlo_is_shmem_capable(mut psoc: *mut wlan_objmgr_psoc, mut grp_id: u8, mut chip_id: u8) -> bool {
    return ((0 as i32)) != 0;
}

// source line 1158
unsafe extern "C" fn init_deinit_ready_event_handler(mut scn_handle: *mut core::ffi::c_void, mut event: *mut u8, mut data_len: u32) -> i32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut tgt_hdl: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut fw_ver: wmi_host_fw_abi_ver = core::mem::zeroed::<wmi_host_fw_abi_ver>();
    let mut myaddr: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut info: *mut tgt_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tgt_info);
    let mut ready_ev: wmi_host_ready_ev_param = core::mem::zeroed::<wmi_host_ready_ev_param>();
    let mut legacy_callback: Option<unsafe extern "C" fn(u32, *mut core::ffi::c_void, *mut u8, u32) -> i32> = (Option::<unsafe extern "C" fn(u32, *mut core::ffi::c_void, *mut u8, u32) -> i32>::None);
    let mut num_radios: u8 = 0 as u8;
    let mut i: u8 = 0 as u8;
    let mut max_peers: u32 = 0 as u32;
    let mut max_ast_index: u32 = 0 as u32;
    let mut tgt_cfg: *mut target_resource_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_resource_config);
    let mut num_peers: u16 = 0 as u16;
    let mut num_mac_addr: u8 = 0 as u8;
    let mut addr_list: *mut wmi_host_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_host_mac_addr);
    let mut i__1: i32 = 0 as i32;
    '__lbl_exit: {
        '__lbl_out: {
            if (!(!(scn_handle).is_null())) {
                qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scn handle NULL\0".as_ptr()) as *const u8), ((b"init_deinit_ready_event_handler\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            psoc = target_if_get_psoc_from_scn_hdl(scn_handle);
            if (!(!(psoc).is_null())) {
                qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"init_deinit_ready_event_handler\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            tgt_hdl = wlan_psoc_get_tgt_if_handle(psoc);
            if (!(!(tgt_hdl).is_null())) {
                qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_psoc_info is null\0".as_ptr()) as *const u8), ((b"init_deinit_ready_event_handler\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            wmi_handle = target_psoc_get_wmi_hdl(tgt_hdl);
            info = (((&raw mut (*(tgt_hdl)).info)) as *mut tgt_info);
            if ((wmi_extract_fw_abi_version(wmi_handle, ((event) as *mut core::ffi::c_void), (((&raw mut (fw_ver))) as *mut wmi_host_fw_abi_ver))) == ((0 as u32))) {
                ((*(info)).version).wlan_ver = (fw_ver).sw_version;
                ((*(info)).version).wlan_ver = (fw_ver).abi_version;
            }
            if ((wmi_check_and_update_fw_version(wmi_handle, ((event) as *mut core::ffi::c_void))) < ((0 as u32))) {
                qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Version mismatch with FW\0".as_ptr()) as *const u8), ((b"init_deinit_ready_event_handler\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if ((wmi_extract_ready_event_params(wmi_handle, ((event) as *mut core::ffi::c_void), (((&raw mut (ready_ev))) as *mut wmi_host_ready_ev_param))) != ((0 as u32))) {
                qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to extract ready event\0".as_ptr()) as *const u8), ((b"init_deinit_ready_event_handler\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if (!((ready_ev).agile_capability)) {
                qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: agile capability disabled in HW\0".as_ptr()) as *const u8), ((b"init_deinit_ready_event_handler\0".as_ptr()) as *const u8));
            } else {
                ((*(info)).wlan_res_cfg).agile_capability = (((ready_ev).agile_capability) as u32);
            }
            if ((ready_ev).num_max_active_vdevs) != 0 {
                if (((ready_ev).num_max_active_vdevs) < (((*(info)).wlan_res_cfg).num_max_active_vdevs)) {
                    qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unexpected num_max_active_vdevs fw %d host %d\0".as_ptr()) as *const u8), ((b"init_deinit_ready_event_handler\0".as_ptr()) as *const u8), (ready_ev).num_max_active_vdevs, ((*(info)).wlan_res_cfg).num_max_active_vdevs);
                    ((*(info)).wlan_res_cfg).num_max_active_vdevs = (ready_ev).num_max_active_vdevs;
                }
            }
            (*(info)).wlan_init_status = wmi_ready_extract_init_status(wmi_handle, ((event) as *mut core::ffi::c_void));
            legacy_callback = target_if_get_psoc_legacy_service_ready_cb();
            if (legacy_callback).is_some() {
                if (((legacy_callback).unwrap_unchecked())((((1 as i32)) as u32), scn_handle, event, data_len)) != 0 {
                    qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Legacy callback returned error!\0".as_ptr()) as *const u8), ((b"init_deinit_ready_event_handler\0".as_ptr()) as *const u8));
                    ((*(tgt_hdl)).info).wmi_ready = ((0 as i32)) != 0;
                    break '__lbl_exit;
                }
            }
            init_deinit_mlo_update_soc_ready(psoc);
            num_radios = target_psoc_get_num_radios(tgt_hdl);
            if (((((ready_ev).num_total_peer) != ((0 as u32)))) && (((((*(info)).wlan_res_cfg).num_peers) != ((ready_ev).num_total_peer)))) {
                num_peers = (0 as u16);
                qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Host Requested %d peers. FW Supports %d peers\0".as_ptr()) as *const u8), ((b"init_deinit_ready_event_handler\0".as_ptr()) as *const u8), ((*(info)).wlan_res_cfg).num_peers, (ready_ev).num_total_peer);
                ((*(info)).wlan_res_cfg).num_peers = (ready_ev).num_total_peer;
                num_peers = (({ let __a: u32 = ((*(info)).wlan_res_cfg).num_peers; let __b: u32 = ((num_radios) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u16);
                {
                    i = (0 as u8);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < (((num_radios) as i32)))) { break '__kf_loop_1; }
                        pdev = wlan_objmgr_get_pdev_by_id(psoc, i, (((36 as i32)) as u32));
                        if (!(!(pdev).is_null())) {
                            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  PDEV %d is NULL\0".as_ptr()) as *const u8), ((b"init_deinit_ready_event_handler\0".as_ptr()) as *const u8), ((i) as i32));
                            return ((22 as i32)).wrapping_neg();
                        }
                        wlan_pdev_set_max_peer_count(pdev, num_peers);
                        wlan_objmgr_pdev_release_ref(pdev, (((36 as i32)) as u32));
                    }
                }
                wlan_psoc_set_max_peer_count(psoc, ((((*(info)).wlan_res_cfg).num_peers) as u16));
            }
            if (((ready_ev).num_total_peer) != ((0 as u32))) {
                tgt_cfg = (((&raw mut (*(info)).wlan_res_cfg)) as *mut target_resource_config);
                max_peers = (((((*(tgt_cfg)).num_peers).wrapping_add((ready_ev).num_extra_peer))).wrapping_add((((1 as i32)) as u32)));
                max_ast_index = (((ready_ev).max_ast_index).wrapping_add((((1 as i32)) as u32)));
                if ((cdp_peer_map_attach(((wlan_psoc_get_dp_handle(psoc)) as *mut cdp_soc_t), max_peers, max_ast_index, (*(tgt_cfg)).peer_map_unmap_version)) != ((0 as u32))) {
                    qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP peer map attach failed\0".as_ptr()) as *const u8), ((b"init_deinit_ready_event_handler\0".as_ptr()) as *const u8));
                    return ((22 as i32)).wrapping_neg();
                }
            }
            if ((ready_ev).pktlog_defs_checksum) != 0 {
                {
                    i = (0 as u8);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < (((num_radios) as i32)))) { break '__kf_loop_2; }
                        pdev = wlan_objmgr_get_pdev_by_id(psoc, i, (((36 as i32)) as u32));
                        if (!(!(pdev).is_null())) {
                            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  PDEV %d is NULL\0".as_ptr()) as *const u8), ((b"init_deinit_ready_event_handler\0".as_ptr()) as *const u8), ((i) as i32));
                            return ((22 as i32)).wrapping_neg();
                        }
                        target_if_set_pktlog_checksum(pdev, tgt_hdl, (ready_ev).pktlog_defs_checksum);
                        wlan_objmgr_pdev_release_ref(pdev, (((36 as i32)) as u32));
                    }
                }
            }
            if ((((num_radios) as i32)) > ((1 as i32))) {
                addr_list = wmi_ready_extract_mac_addr_list(wmi_handle, ((event) as *mut core::ffi::c_void), (((&raw mut (num_mac_addr))) as *mut u8));
                if ((((((num_mac_addr) as i32)) >= (((num_radios) as i32)))) && (!(addr_list).is_null())) {
                    {
                        i__1 = (0 as i32);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i__1; let __nv = (__old).wrapping_add(1); i__1 = __nv; __old }; }
                            if !(((i__1) < (((num_radios) as i32)))) { break '__kf_loop_3; }
                            {
                                (*((((&raw mut (myaddr))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*(((((addr_list).wrapping_offset((i__1) as isize))) as *mut wmi_host_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
                                (*((((&raw mut (myaddr))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*(((((addr_list).wrapping_offset((i__1) as isize))) as *mut wmi_host_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                                (*((((&raw mut (myaddr))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*(((((addr_list).wrapping_offset((i__1) as isize))) as *mut wmi_host_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                                (*((((&raw mut (myaddr))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*(((((addr_list).wrapping_offset((i__1) as isize))) as *mut wmi_host_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                                (*((((&raw mut (myaddr))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*(((((addr_list).wrapping_offset((i__1) as isize))) as *mut wmi_host_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
                                (*((((&raw mut (myaddr))) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*(((((addr_list).wrapping_offset((i__1) as isize))) as *mut wmi_host_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                            }
                            pdev = wlan_objmgr_get_pdev_by_id(psoc, ((i__1) as u8), (((36 as i32)) as u32));
                            if (!(!(pdev).is_null())) {
                                qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  PDEV %d is NULL\0".as_ptr()) as *const u8), ((b"init_deinit_ready_event_handler\0".as_ptr()) as *const u8), i__1);
                                return ((22 as i32)).wrapping_neg();
                            }
                            wlan_pdev_set_hw_macaddr(pdev, (((&raw mut (myaddr))) as *mut u8));
                            wlan_objmgr_pdev_release_ref(pdev, (((36 as i32)) as u32));
                            if ((i__1) == ((0 as i32))) {
                                wlan_psoc_set_hw_macaddr(psoc, (((&raw mut (myaddr))) as *mut u8));
                            }
                        }
                    }
                    break '__lbl_out;
                } else {
                    qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Using default MAC addr for all radios..\0".as_ptr()) as *const u8), ((b"init_deinit_ready_event_handler\0".as_ptr()) as *const u8));
                }
            }
            {
                i = (0 as u8);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < (((num_radios) as i32)))) { break '__kf_loop_4; }
                    wmi_ready_extract_mac_addr(wmi_handle, ((event) as *mut core::ffi::c_void), (((&raw mut (myaddr))) as *mut u8));
                    { let __lp = ((((((&raw mut (myaddr))) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add(((((i) as i32)) as u8)); *__lp = __nv; __nv };
                    pdev = wlan_objmgr_get_pdev_by_id(psoc, i, (((36 as i32)) as u32));
                    if (!(!(pdev).is_null())) {
                        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  PDEV %d is NULL\0".as_ptr()) as *const u8), ((b"init_deinit_ready_event_handler\0".as_ptr()) as *const u8), ((i) as i32));
                        return ((22 as i32)).wrapping_neg();
                    }
                    wlan_pdev_set_hw_macaddr(pdev, (((&raw mut (myaddr))) as *mut u8));
                    wlan_objmgr_pdev_release_ref(pdev, (((36 as i32)) as u32));
                    if ((((i) as i32)) == ((0 as i32))) {
                        wlan_psoc_set_hw_macaddr(psoc, (((&raw mut (myaddr))) as *mut u8));
                    }
                }
            }
        } // label: out
        target_if_btcoex_cfg_enable(psoc, tgt_hdl, event);
        ((*(tgt_hdl)).info).wmi_ready = ((1 as i32)) != 0;
        init_deinit_mlo_update_pdev_ready(psoc, num_radios);
    } // label: exit
    init_deinit_wakeup_host_wait(psoc, tgt_hdl);
    return (0 as i32);
    0 as i32
}

// source line 1548
unsafe extern "C" fn init_deinit_register_mlo_ev_handlers(mut wmi_handle: *mut wmi_unified) -> u32 {
    return (0 as u32);
}

// source line 1554
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_deinit_register_tgt_psoc_ev_handlers(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut tgt_hdl: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut retval: u32 = (0 as u32);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null in register wmi handler\0".as_ptr()) as *const u8), ((b"init_deinit_register_tgt_psoc_ev_handlers\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    tgt_hdl = wlan_psoc_get_tgt_if_handle(psoc);
    if (!(!(tgt_hdl).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_psoc_info null in register wmi hadler\0".as_ptr()) as *const u8), ((b"init_deinit_register_tgt_psoc_ev_handlers\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    wmi_handle = target_psoc_get_wmi_hdl(tgt_hdl);
    retval = wmi_unified_register_event_handler(wmi_handle, (0 as u32), Some(init_deinit_service_ready_event_handler), (0 as u8));
    retval = wmi_unified_register_event_handler(wmi_handle, (((62 as i32)) as u32), Some(init_deinit_service_ext_ready_event_handler), (0 as u8));
    retval = wmi_unified_register_event_handler(wmi_handle, (((154 as i32)) as u32), Some(init_deinit_service_available_handler), (((1 as i32)) as u8));
    retval = wmi_unified_register_event_handler(wmi_handle, (((1 as i32)) as u32), Some(init_deinit_ready_event_handler), (0 as u8));
    retval = wmi_unified_register_event_handler(wmi_handle, (((220 as i32)) as u32), Some(init_deinit_service_ext2_ready_event_handler), (0 as u8));
    retval = init_deinit_register_mlo_ev_handlers(wmi_handle);
    return retval;
}

