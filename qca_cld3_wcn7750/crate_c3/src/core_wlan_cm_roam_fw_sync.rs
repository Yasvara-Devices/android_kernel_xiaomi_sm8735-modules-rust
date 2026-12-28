// ===========================================================================
// LAYER 1: Module Core Logic — wlan_cm_roam_fw_sync
// Source: qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/connection_mgr/core/src/wlan_cm_roam_fw_sync.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 67
unsafe extern "C" fn cm_is_peer_preset_on_other_sta(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut vdev_id: u8, mut event: *mut core::ffi::c_void) -> bool {
    let mut peer_exists_other_sta: bool = ((0 as i32)) != 0;
    let mut sync_ind: *mut roam_offload_synch_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_offload_synch_ind);
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"cm_is_peer_preset_on_other_sta\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut peer_vdev_id: u8 = 0 as u8;
    if (!(!(wma).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wma_handle is NULL\0".as_ptr()) as *const u8), ((b"cm_is_peer_preset_on_other_sta\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    sync_ind = ((event) as *mut roam_offload_synch_ind);
    if wma_objmgr_peer_exist(wma, (((&raw mut ((*(sync_ind)).bssid).bytes)) as *mut u8), (((&raw mut (peer_vdev_id))) as *mut u8)) {
        if ((((((vdev_id) as i32)) != (((peer_vdev_id) as i32)))) && ((!(mlo_check_is_given_vdevs_on_same_mld(psoc, vdev_id, peer_vdev_id))))) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"Peer %pM already exists on vdev %d, current vdev %d\0".as_ptr()) as *const u8), (((&raw mut ((*(sync_ind)).bssid).bytes)) as *mut u8), ((peer_vdev_id) as i32), ((vdev_id) as i32));
            peer_exists_other_sta = ((1 as i32)) != 0;
        }
    }
    return peer_exists_other_sta;
}

// source line 98
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_fw_roam_sync_req(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut event: *mut core::ffi::c_void, mut event_data_len: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((1 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL\0".as_ptr()) as *const u8), ((b"cm_fw_roam_sync_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (((((cm_is_vdev_disconnecting(vdev)) as i32)) != 0) || ((((mlo_is_any_link_disconnecting(vdev)) as i32)) != 0)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Roam sync for vdev %d is not handled, since vdev is disconnecting\0".as_ptr()) as *const u8), ((b"cm_fw_roam_sync_req\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        wlan_objmgr_vdev_release_ref(vdev, (((1 as i32)) as u32));
        return (((4 as i32)) as u32);
    }
    if (((((((mlo_is_mld_connecting(vdev)) as i32)) != 0) || ((((cm_is_vdev_connecting(vdev)) as i32)) != 0))) || ((((cm_is_peer_preset_on_other_sta(psoc, vdev, vdev_id, event)) as i32)) != 0)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d Roam sync not handled in connecting state\0".as_ptr()) as *const u8), ((b"cm_fw_roam_sync_req\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        wlan_cm_roam_state_change(wlan_vdev_get_pdev(vdev), vdev_id, (((3 as i32)) as u32), (((36 as i32)) as u8));
        wlan_objmgr_vdev_release_ref(vdev, (((1 as i32)) as u32));
        return (((4 as i32)) as u32);
    }
    mlo_sta_stop_reconfig_timer(vdev);
    wlan_clear_mlo_sta_link_removed_flag(vdev);
    status = cm_sm_deliver_event(vdev, (((18 as i32)) as u32), ((event_data_len) as u16), event);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Roam sync was not handled\0".as_ptr()) as *const u8), ((b"cm_fw_roam_sync_req\0".as_ptr()) as *const u8));
        wlan_cm_roam_state_change(wlan_vdev_get_pdev(vdev), vdev_id, (((3 as i32)) as u32), (((36 as i32)) as u8));
    }
    wlan_objmgr_vdev_release_ref(vdev, (((1 as i32)) as u32));
    return status;
}

// source line 160
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_fw_send_vdev_roam_event(mut cm_ctx: *mut cnx_mgr, mut data_len: u16, mut data: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut cm_id: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut roam_req: *mut cm_roam_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_roam_req);
    '__lbl_error: {
        roam_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_roam_req);
        roam_req = cm_get_first_roam_command((*(cm_ctx)).vdev);
        if (!(!(roam_req).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to find roam req from list\0".as_ptr()) as *const u8), ((b"cm_fw_send_vdev_roam_event\0".as_ptr()) as *const u8));
            cm_id = (4294967295 as u32);
            status = (((16 as i32)) as u32);
            break '__lbl_error;
        }
        cm_id = (*(roam_req)).cm_id;
        psoc = wlan_vdev_get_psoc((*(cm_ctx)).vdev);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Failed to find psoc\0".as_ptr()) as *const u8), ((b"cm_fw_send_vdev_roam_event\0".as_ptr()) as *const u8), ((((*(roam_req)).req).vdev_id) as i32), (*(roam_req)).cm_id);
            status = (((16 as i32)) as u32);
            break '__lbl_error;
        }
        status = wlan_vdev_mlme_sm_deliver_evt((*(cm_ctx)).vdev, (((28 as i32)) as u32), data_len, data);
    } // label: error
    return status;
    0 as u32
}

// source line 197
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_fw_roam_sync_start_ind(mut vdev: *mut wlan_objmgr_vdev, mut sync_ind: *mut roam_offload_synch_ind) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut connected_bssid: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut vdev_id: u8 = 0 as u8;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut good_rssi_cfg: u8 = 0 as u8;
    let mut mlme_psoc_obj: *mut psoc_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_mlme_obj);
    let mut score_config: *mut scoring_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scoring_cfg);
    pdev = wlan_vdev_get_pdev(vdev);
    vdev_id = wlan_vdev_get_id(vdev);
    psoc = wlan_pdev_get_psoc(pdev);
    mlme_psoc_obj = wlan_psoc_mlme_get_cmpt_obj(psoc);
    if (!(!(mlme_psoc_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    if wlan_vdev_mlme_is_mlo_link_vdev(vdev) {
        if (!(((mlme_get_roam_state(psoc, (*(sync_ind)).roamed_vdev_id)) == ((((5 as i32)) as u32))))) {
            status = wlan_cm_roam_state_change(pdev, (*(sync_ind)).roamed_vdev_id, (((5 as i32)) as u32), (((52 as i32)) as u8));
        }
        status = wlan_cm_roam_state_change(pdev, vdev_id, (((6 as i32)) as u32), (((52 as i32)) as u8));
        return status;
    }
    wlan_mlme_get_bssid_vdev_id(pdev, vdev_id, (((&raw mut (connected_bssid))) as *mut qdf_mac_addr));
    wlan_dlm_update_bssid_connect_params(pdev, connected_bssid, (((1 as i32)) as u32));
    if (((((((*(sync_ind)).roam_reason) as i32)) & ((15 as i32)))) == ((15 as i32))) {
        let mut ap_info: reject_ap_info = core::mem::zeroed::<reject_ap_info>();
        score_config = (((&raw mut ((*(mlme_psoc_obj)).psoc_cfg).score_config)) as *mut scoring_cfg);
        good_rssi_cfg = ((*(score_config)).rssi_score).good_rssi_threshold;
        if ((((good_rssi_cfg) as i32)) > ((((*(sync_ind)).rssi) as i32))) {
            qdf_mem_zero((((((&raw mut (ap_info))) as *mut reject_ap_info)) as *mut core::ffi::c_void), (((104u64)) as u32));
            (ap_info).bssid = connected_bssid;
            (ap_info).reject_ap_type = (((2 as i32)) as u32);
            (ap_info).reject_reason = (((2 as i32)) as u32);
            (ap_info).source = (((1 as i32)) as u32);
            wlan_update_mlo_reject_ap_info(pdev, vdev_id, (((&raw mut (ap_info))) as *mut reject_ap_info));
            wlan_dlm_add_bssid_to_reject_list(pdev, (((&raw mut (ap_info))) as *mut reject_ap_info));
        }
    }
    cm_update_scan_mlme_on_roam(vdev, (((&raw mut (connected_bssid))) as *mut qdf_mac_addr), (0 as u32));
    if (!(((mlme_get_roam_state(psoc, vdev_id)) == ((((5 as i32)) as u32))))) {
        status = wlan_cm_roam_state_change(pdev, vdev_id, (((5 as i32)) as u32), (((52 as i32)) as u8));
    }
    mlme_init_twt_context(wlan_pdev_get_psoc(pdev), (((&raw mut (connected_bssid))) as *mut qdf_mac_addr), (((255 as i32)) as u8));
    mlme_cm_osif_roam_sync_ind(vdev);
    return status;
}

// source line 278
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_update_scan_mlme_on_roam(mut vdev: *mut wlan_objmgr_vdev, mut connected_bssid: *mut qdf_mac_addr, mut state: u32) {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut bss_info: bss_info = core::mem::zeroed::<bss_info>();
    let mut mlme: mlme_info = core::mem::zeroed::<mlme_info>();
    let mut chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut status: u32 = 0 as u32;
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to find pdev\0".as_ptr()) as *const u8), ((b"cm_update_scan_mlme_on_roam\0".as_ptr()) as *const u8));
        return;
    }
    chan = wlan_vdev_get_active_channel(vdev);
    if (!(!(chan).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get active channel\0".as_ptr()) as *const u8), ((b"cm_update_scan_mlme_on_roam\0".as_ptr()) as *const u8));
        return;
    }
    status = wlan_vdev_mlme_get_ssid(vdev, (((&raw mut ((bss_info).ssid).ssid)) as *mut u8), (((&raw mut ((bss_info).ssid).length)) as *mut u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get ssid\0".as_ptr()) as *const u8), ((b"cm_update_scan_mlme_on_roam\0".as_ptr()) as *const u8));
        return;
    }
    (mlme).assoc_state = state;
    qdf_copy_macaddr((((&raw mut (bss_info).bssid)) as *mut qdf_mac_addr), ((connected_bssid) as *const qdf_mac_addr));
    (bss_info).freq = (((*(chan)).ch_freq) as u32);
    wlan_scan_update_mlme_by_bssinfo(pdev, (((&raw mut (bss_info))) as *mut bss_info), (((&raw mut (mlme))) as *mut mlme_info));
}

// source line 318
unsafe extern "C" fn cm_fill_fils_ie(mut connect_ies: *mut wlan_connect_rsp_ies, mut roam_synch_data: *mut roam_offload_synch_ind) -> u32 {
    let mut fils_ie: *mut fils_connect_rsp_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fils_connect_rsp_params);
    if (!(((*(roam_synch_data)).hlp_data_len) != 0)) {
        return (0 as u32);
    }
    (*(connect_ies)).fils_ie = ((__qdf_mem_malloc((2448u64), ((b"cm_fill_fils_ie\0".as_ptr()) as *const u8), (((326 as i32)) as u32))) as *mut fils_connect_rsp_params);
    if (!(!((*(connect_ies)).fils_ie).is_null())) {
        return (((2 as i32)) as u32);
    }
    fils_ie = (*(connect_ies)).fils_ie;
    cds_copy_hlp_info((((&raw mut (*(roam_synch_data)).dst_mac)) as *mut qdf_mac_addr), (((&raw mut (*(roam_synch_data)).src_mac)) as *mut qdf_mac_addr), (*(roam_synch_data)).hlp_data_len, (((&raw mut (*(roam_synch_data)).hlp_data)) as *mut u8), (((&raw mut (*(fils_ie)).dst_mac)) as *mut qdf_mac_addr), (((&raw mut (*(fils_ie)).src_mac)) as *mut qdf_mac_addr), (((&raw mut (*(fils_ie)).hlp_data_len)) as *mut u16), (((&raw mut (*(fils_ie)).hlp_data)) as *mut u8));
    (*(fils_ie)).fils_seq_num = (*(roam_synch_data)).next_erp_seq_num;
    return (0 as u32);
}

// source line 354
unsafe extern "C" fn cm_roam_fetch_link_specific_assoc_rsp(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut data: *mut roam_offload_synch_ind, mut assoc_rsp: *mut element_info) -> u32 {
    let mut link_id: u8 = 0 as u8;
    let mut reassoc_rsp: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut sta_link_addr: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut status: u32 = (0 as u32);
    link_id = ((mlo_roam_get_link_id(vdev_id, data)) as u8);
    status = wlan_get_self_macaddr_from_vdev_id(psoc, vdev_id, (((1 as i32)) as u32), (((&raw mut (sta_link_addr))) as *mut qdf_mac_addr));
    if (((0 as u32)) != (status)) {
        return status;
    }
    if (((((*(data)).reassoc_resp_length) as u64)) > ((24u64))) {
        (*(assoc_rsp)).len = (((*(data)).reassoc_resp_length) as u32);
        (*(assoc_rsp)).ptr = ((__qdf_mem_malloc((((*(assoc_rsp)).len) as u64), ((b"cm_roam_fetch_link_specific_assoc_rsp\0".as_ptr()) as *const u8), (((373 as i32)) as u32))) as *mut u8);
        if (!(!((*(assoc_rsp)).ptr).is_null())) {
            return (((2 as i32)) as u32);
        }
        reassoc_rsp = ((((data) as *mut u8)).wrapping_offset(((((*(data)).reassoc_resp_offset) as i32)) as isize)).wrapping_offset(((24 as i32)) as isize);
        status = util_gen_link_assoc_rsp(reassoc_rsp, (((((((*(data)).reassoc_resp_length) as i32)).wrapping_sub((24 as i32)))) as u64), ((1 as i32)) != 0, link_id, sta_link_addr, (*(assoc_rsp)).ptr, (((*(data)).reassoc_resp_length) as u64), (((((&raw mut (*(assoc_rsp)).len)) as *mut u32)) as *mut u64));
        if (((0 as u32)) != (status)) {
            __qdf_mem_free((((*(assoc_rsp)).ptr) as *mut core::ffi::c_void));
            (*(assoc_rsp)).ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            (*(assoc_rsp)).len = (0 as u32);
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MLO ROAM: link_id:%d vdev:%d Reassoc generation failed %d\0".as_ptr()) as *const u8), ((b"cm_roam_fetch_link_specific_assoc_rsp\0".as_ptr()) as *const u8), ((link_id) as i32), ((vdev_id) as i32), status);
            return status;
        }
    }
    return status;
}

// source line 401
unsafe extern "C" fn cm_populate_connect_ies(mut roam_synch_data: *mut roam_offload_synch_ind, mut rsp: *mut cm_vdev_join_rsp) -> u32 {
    let mut connect_ies: *mut wlan_connect_rsp_ies = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_connect_rsp_ies);
    let mut bcn_probe_rsp_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut reassoc_rsp_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut reassoc_req_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut status: u32 = 0 as u32;
    let mut link_assoc_rsp: element_info = { let mut __init: element_info = core::mem::zeroed();
__init.len = (0 as u32);
__init };
    let mut reassoc_rsp_len: u32 = 0 as u32;
    connect_ies = (((&raw mut ((*(rsp)).connect_rsp).connect_ies)) as *mut wlan_connect_rsp_ies);
    if ((*(roam_synch_data)).beacon_probe_resp_length) != 0 {
        ((*(connect_ies)).bcn_probe_rsp).len = (((*(roam_synch_data)).beacon_probe_resp_length) as u32);
        bcn_probe_rsp_ptr = (((roam_synch_data) as *mut u8)).wrapping_offset(((((*(roam_synch_data)).beacon_probe_resp_offset) as i32)) as isize);
        ((*(connect_ies)).bcn_probe_rsp).ptr = ((__qdf_mem_malloc(((((*(connect_ies)).bcn_probe_rsp).len) as u64), ((b"cm_populate_connect_ies\0".as_ptr()) as *const u8), (((422 as i32)) as u32))) as *mut u8);
        if (!(!(((*(connect_ies)).bcn_probe_rsp).ptr).is_null())) {
            return (((2 as i32)) as u32);
        }
        qdf_mem_copy(((((*(connect_ies)).bcn_probe_rsp).ptr) as *mut core::ffi::c_void), ((bcn_probe_rsp_ptr) as *const core::ffi::c_void), ((*(connect_ies)).bcn_probe_rsp).len);
    }
    if ((*(roam_synch_data)).link_beacon_probe_resp_length) != 0 {
        ((*(connect_ies)).link_bcn_probe_rsp).len = (((*(roam_synch_data)).link_beacon_probe_resp_length) as u32);
        bcn_probe_rsp_ptr = (((roam_synch_data) as *mut u8)).wrapping_offset(((((*(roam_synch_data)).link_beacon_probe_resp_offset) as i32)) as isize);
        ((*(connect_ies)).link_bcn_probe_rsp).ptr = ((__qdf_mem_malloc(((((*(connect_ies)).link_bcn_probe_rsp).len) as u64), ((b"cm_populate_connect_ies\0".as_ptr()) as *const u8), (((437 as i32)) as u32))) as *mut u8);
        if (!(!(((*(connect_ies)).link_bcn_probe_rsp).ptr).is_null())) {
            return (((2 as i32)) as u32);
        }
        qdf_mem_copy(((((*(connect_ies)).link_bcn_probe_rsp).ptr) as *mut core::ffi::c_void), ((bcn_probe_rsp_ptr) as *const core::ffi::c_void), ((*(connect_ies)).link_bcn_probe_rsp).len);
    }
    if (((((*(roam_synch_data)).reassoc_resp_length) as u64)) > ((24u64))) {
        if wlan_vdev_mlme_get_is_mlo_link((*(rsp)).psoc, ((*(rsp)).connect_rsp).vdev_id) {
            status = cm_roam_fetch_link_specific_assoc_rsp((*(rsp)).psoc, ((*(rsp)).connect_rsp).vdev_id, roam_synch_data, (((&raw mut (link_assoc_rsp))) as *mut element_info));
            if (((0 as u32)) != (status)) {
                return status;
            }
            reassoc_rsp_ptr = (link_assoc_rsp).ptr;
            reassoc_rsp_len = (link_assoc_rsp).len;
        } else {
            reassoc_rsp_ptr = (((roam_synch_data) as *mut u8)).wrapping_offset(((((*(roam_synch_data)).reassoc_resp_offset) as i32)) as isize);
            reassoc_rsp_len = (((*(roam_synch_data)).reassoc_resp_length) as u32);
        }
        __qdf_trace_noop((((104 as i32)) as u32), ((b"vdevid: %d Assoc Rsp\0".as_ptr()) as *const u8), ((((*(rsp)).connect_rsp).vdev_id) as i32));
        qdf_trace_hex_dump((((31 as i32)) as u32), (((8 as i32)) as u32), ((reassoc_rsp_ptr) as *mut core::ffi::c_void), ((reassoc_rsp_len) as i32));
        ((*(connect_ies)).assoc_rsp).len = ((((((reassoc_rsp_len) as u64)).wrapping_sub((24u64)))) as u32);
        ((*(connect_ies)).assoc_rsp).ptr = ((__qdf_mem_malloc(((((*(connect_ies)).assoc_rsp).len) as u64), ((b"cm_populate_connect_ies\0".as_ptr()) as *const u8), (((473 as i32)) as u32))) as *mut u8);
        if (!(!(((*(connect_ies)).assoc_rsp).ptr).is_null())) {
            __qdf_mem_free((((link_assoc_rsp).ptr) as *mut core::ffi::c_void));
            return (((2 as i32)) as u32);
        }
        qdf_mem_copy(((((*(connect_ies)).assoc_rsp).ptr) as *mut core::ffi::c_void), (((reassoc_rsp_ptr).wrapping_offset(((24u64)) as isize)) as *const core::ffi::c_void), ((*(connect_ies)).assoc_rsp).len);
        __qdf_mem_free((((link_assoc_rsp).ptr) as *mut core::ffi::c_void));
    }
    if (((((*(roam_synch_data)).reassoc_req_length) as u64)) > ((24u64))) {
        ((*(connect_ies)).assoc_req).len = (((((((*(roam_synch_data)).reassoc_req_length) as u64)).wrapping_sub((24u64)))) as u32);
        reassoc_req_ptr = ((((roam_synch_data) as *mut u8)).wrapping_offset(((((*(roam_synch_data)).reassoc_req_offset) as i32)) as isize)).wrapping_offset(((24u64)) as isize);
        ((*(connect_ies)).assoc_req).ptr = ((__qdf_mem_malloc(((((*(connect_ies)).assoc_req).len) as u64), ((b"cm_populate_connect_ies\0".as_ptr()) as *const u8), (((494 as i32)) as u32))) as *mut u8);
        if (!(!(((*(connect_ies)).assoc_req).ptr).is_null())) {
            return (((2 as i32)) as u32);
        }
        qdf_mem_copy(((((*(connect_ies)).assoc_req).ptr) as *mut core::ffi::c_void), ((reassoc_req_ptr) as *const core::ffi::c_void), ((*(connect_ies)).assoc_req).len);
    }
    wlan_cm_connect_resp::__bf_set_is_assoc((((&raw mut (*(rsp)).connect_rsp)) as *mut wlan_cm_connect_resp), (*(roam_synch_data)).is_assoc);
    cm_fill_fils_ie(connect_ies, roam_synch_data);
    return (0 as u32);
}

// source line 509
unsafe extern "C" fn cm_copy_tspec_ie(mut rsp: *mut cm_vdev_join_rsp, mut roam_synch_data: *mut roam_offload_synch_ind) -> u32 {
    if ((*(roam_synch_data)).tspec_len) != 0 {
        ((*(rsp)).tspec_ie).len = (*(roam_synch_data)).tspec_len;
        ((*(rsp)).tspec_ie).ptr = ((__qdf_mem_malloc(((((*(rsp)).tspec_ie).len) as u64), ((b"cm_copy_tspec_ie\0".as_ptr()) as *const u8), (((515 as i32)) as u32))) as *mut u8);
        if (!(!(((*(rsp)).tspec_ie).ptr).is_null())) {
            return (((2 as i32)) as u32);
        }
        qdf_mem_copy(((((*(rsp)).tspec_ie).ptr) as *mut core::ffi::c_void), ((((*(roam_synch_data)).ric_tspec_data).wrapping_offset(((*(roam_synch_data)).ric_data_len) as isize)) as *const core::ffi::c_void), ((*(rsp)).tspec_ie).len);
    }
    return (0 as u32);
}

// source line 538
unsafe extern "C" fn cm_fils_update_erp_seq_num(mut vdev: *mut wlan_objmgr_vdev, mut next_erp_seq_num: u16, mut cm_id: u32) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut fils_info: *mut wlan_fils_connection_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_fils_connection_info);
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Failed to find pdev\0".as_ptr()) as *const u8), ((b"cm_fils_update_erp_seq_num\0".as_ptr()) as *const u8), ((vdev_id) as i32), cm_id);
        return;
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Failed to find psoc\0".as_ptr()) as *const u8), ((b"cm_fils_update_erp_seq_num\0".as_ptr()) as *const u8), ((vdev_id) as i32), cm_id);
        return;
    }
    fils_info = wlan_cm_get_fils_connection_info(psoc, vdev_id);
    if (!(!(fils_info).is_null())) {
        return;
    }
    (*(fils_info)).erp_sequence_number = ((next_erp_seq_num) as u32);
}

// source line 581
unsafe extern "C" fn cm_roam_update_mlo_mgr_info(mut vdev: *mut wlan_objmgr_vdev, mut roam_synch_data: *mut roam_offload_synch_ind) {
    let mut channel: wlan_channel = { let mut __init: wlan_channel = core::mem::zeroed();
__init.ch_freq = (0 as u16);
__init };
    let mut ml_link: *mut ml_setup_link_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_setup_link_param);
    let mut i: u8 = 0 as u8;
    if (!(is_multi_link_roam(roam_synch_data))) {
        return;
    }
    mlo_mgr_reset_ap_link_info(vdev);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(roam_synch_data)).num_setup_links) as i32)))) { break '__kf_loop_1; }
            ml_link = (((((((&raw mut (*(roam_synch_data)).ml_link)) as *mut ml_setup_link_param)).wrapping_offset((i) as isize))) as *mut ml_setup_link_param);
            qdf_mem_zero((((((&raw mut (channel))) as *mut wlan_channel)) as *mut core::ffi::c_void), (((40u64)) as u32));
            (channel).ch_freq = ((((*(ml_link)).channel).mhz) as u16);
            (channel).ch_cfreq1 = ((*(ml_link)).channel).band_center_freq1;
            (channel).ch_cfreq2 = ((*(ml_link)).channel).band_center_freq2;
            mlo_mgr_roam_update_ap_link_info(vdev, ml_link, (((&raw mut (channel))) as *mut wlan_channel));
        }
    }
}

// source line 610
unsafe extern "C" fn cm_fill_bssid_freq_info(mut vdev_id: u8, mut roam_synch_data: *mut roam_offload_synch_ind, mut rsp: *mut cm_vdev_join_rsp) -> u32 {
    let mut i: u8 = 0 as u8;
    let mut ml_link: *mut ml_setup_link_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_setup_link_param);
    if is_multi_link_roam(roam_synch_data) {
        qdf_copy_macaddr((((&raw mut ((*(rsp)).connect_rsp).mld_addr)) as *mut qdf_mac_addr), (((((&raw mut (*(roam_synch_data)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    } else {
        qdf_zero_macaddr((((&raw mut ((*(rsp)).connect_rsp).mld_addr)) as *mut qdf_mac_addr));
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(roam_synch_data)).num_setup_links) as i32)))) { break '__kf_loop_1; }
            ml_link = (((((((&raw mut (*(roam_synch_data)).ml_link)) as *mut ml_setup_link_param)).wrapping_offset((i) as isize))) as *mut ml_setup_link_param);
            if ((((vdev_id) as u32)) == ((*(ml_link)).vdev_id)) {
                qdf_copy_macaddr((((&raw mut ((*(rsp)).connect_rsp).bssid)) as *mut qdf_mac_addr), (((((&raw mut (*(ml_link)).link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
                ((*(rsp)).connect_rsp).freq = ((*(ml_link)).channel).mhz;
                return (0 as u32);
            }
        }
    }
    qdf_copy_macaddr((((&raw mut ((*(rsp)).connect_rsp).bssid)) as *mut qdf_mac_addr), (((((&raw mut (*(roam_synch_data)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    ((*(rsp)).connect_rsp).freq = (*(roam_synch_data)).chan_freq;
    return (0 as u32);
}

// source line 646
unsafe extern "C" fn cm_mlo_roam_copy_partner_info(mut connect_rsp: *mut wlan_cm_connect_resp, mut roam_synch_data: *mut roam_offload_synch_ind) {
    mlo_roam_copy_partner_info((((&raw mut (*(connect_rsp)).ml_parnter_info)) as *mut mlo_partner_info), roam_synch_data, (((255 as i32)) as u8), ((1 as i32)) != 0);
}

// source line 677
unsafe extern "C" fn cm_update_assoc_btm_cap(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut cm_vdev_join_rsp) {
    let mut connect_ies: *mut wlan_connect_rsp_ies = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_connect_rsp_ies);
    let mut ext_cap_ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut extcap: *mut s_ext_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut s_ext_cap);
    let mut offset: u8 = 0 as u8;
    connect_ies = (((&raw mut ((*(rsp)).connect_rsp).connect_ies)) as *mut wlan_connect_rsp_ies);
    if (((!(!(((*(connect_ies)).assoc_req).ptr).is_null()))) || ((!((((*(connect_ies)).assoc_req).len) != 0)))) {
        return;
    }
    if (wlan_cm_connect_resp::__bf_get_is_assoc((((&raw mut (*(rsp)).connect_rsp)) as *const wlan_cm_connect_resp))) != 0 {
        offset = (((4 as i32)) as u8);
    } else {
        offset = (((10 as i32)) as u8);
    }
    ext_cap_ie = wlan_get_ie_ptr_from_eid((((127 as i32)) as u8), (((((*(connect_ies)).assoc_req).ptr).wrapping_offset((((offset) as i32)) as isize)) as *const u8), ((((((*(connect_ies)).assoc_req).len).wrapping_sub(((offset) as u32)))) as i32));
    if (!(!(ext_cap_ie).is_null())) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Ext cap is not present, disable btm\0".as_ptr()) as *const u8));
        wlan_cm_set_assoc_btm_cap(vdev, ((0 as i32)) != 0);
        return;
    }
    extcap = ((((((ext_cap_ie).wrapping_offset(((2 as i32)) as isize))) as *const u8)) as *mut s_ext_cap);
    wlan_cm_set_assoc_btm_cap(vdev, (s_ext_cap::__bf_get_bss_transition(((extcap) as *const s_ext_cap))) != 0);
}

// source line 715
#[inline(always)]
unsafe extern "C" fn cm_fill_num_roam_links_info(mut roam_info: *mut wlan_roam_sync_info, mut roam_synch_ind: *mut roam_offload_synch_ind) {
    (*(roam_info)).num_setup_links = (*(roam_synch_ind)).num_setup_links;
}

// source line 729
unsafe extern "C" fn cm_fill_roam_info(mut vdev: *mut wlan_objmgr_vdev, mut roam_synch_data: *mut roam_offload_synch_ind, mut rsp: *mut cm_vdev_join_rsp, mut cm_id: u32) -> u32 {
    let mut roaming_info: *mut wlan_roam_sync_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_roam_sync_info);
    let mut status: u32 = (0 as u32);
    ((*(rsp)).connect_rsp).roaming_info = ((__qdf_mem_malloc((200u64), ((b"cm_fill_roam_info\0".as_ptr()) as *const u8), (((736 as i32)) as u32))) as *mut wlan_roam_sync_info);
    if (!(!(((*(rsp)).connect_rsp).roaming_info).is_null())) {
        return (((2 as i32)) as u32);
    }
    ((*(rsp)).connect_rsp).vdev_id = wlan_vdev_get_id(vdev);
    status = cm_fill_bssid_freq_info(wlan_vdev_get_id(vdev), roam_synch_data, rsp);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Failed to get bssid and freq\0".as_ptr()) as *const u8), ((b"cm_fill_roam_info\0".as_ptr()) as *const u8), ((((*(rsp)).connect_rsp).vdev_id) as i32), cm_id);
        return (((16 as i32)) as u32);
    }
    if (!(util_scan_is_null_ssid((((&raw mut (*(roam_synch_data)).ssid)) as *mut wlan_ssid)))) {
        wlan_vdev_mlme_set_ssid(vdev, (((((&raw mut ((*(roam_synch_data)).ssid).ssid)) as *mut u8)) as *const u8), ((*(roam_synch_data)).ssid).length);
    }
    status = wlan_vdev_mlme_get_ssid(vdev, (((&raw mut (((*(rsp)).connect_rsp).ssid).ssid)) as *mut u8), (((&raw mut (((*(rsp)).connect_rsp).ssid).length)) as *mut u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Failed to get ssid\0".as_ptr()) as *const u8), ((b"cm_fill_roam_info\0".as_ptr()) as *const u8), ((((*(rsp)).connect_rsp).vdev_id) as i32), cm_id);
        return (((16 as i32)) as u32);
    }
    wlan_cm_connect_resp::__bf_set_is_reassoc((((&raw mut (*(rsp)).connect_rsp)) as *mut wlan_cm_connect_resp), (((1 as i32)) as u8));
    ((*(rsp)).connect_rsp).connect_status = (0 as u32);
    ((*(rsp)).connect_rsp).cm_id = cm_id;
    (*(rsp)).nss = (*(roam_synch_data)).nss;
    if ((*(roam_synch_data)).ric_data_len) != 0 {
        ((*(rsp)).ric_resp_ie).len = (*(roam_synch_data)).ric_data_len;
        ((*(rsp)).ric_resp_ie).ptr = ((__qdf_mem_malloc(((((*(rsp)).ric_resp_ie).len) as u64), ((b"cm_fill_roam_info\0".as_ptr()) as *const u8), (((771 as i32)) as u32))) as *mut u8);
        if (!(!(((*(rsp)).ric_resp_ie).ptr).is_null())) {
            return (((2 as i32)) as u32);
        }
        qdf_mem_copy(((((*(rsp)).ric_resp_ie).ptr) as *mut core::ffi::c_void), (((*(roam_synch_data)).ric_tspec_data) as *const core::ffi::c_void), ((*(rsp)).ric_resp_ie).len);
    }
    cm_copy_tspec_ie(rsp, roam_synch_data);
    status = cm_populate_connect_ies(roam_synch_data, rsp);
    if (((0 as u32)) != (status)) {
        return status;
    }
    roaming_info = ((*(rsp)).connect_rsp).roaming_info;
    (*(roaming_info)).auth_status = (((*(roam_synch_data)).auth_status) as u8);
    cm_fill_num_roam_links_info(roaming_info, roam_synch_data);
    (*(roaming_info)).kck_len = (*(roam_synch_data)).kck_len;
    if ((*(roaming_info)).kck_len) != 0 {
        qdf_mem_copy((((((&raw mut (*(roaming_info)).kck)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(roam_synch_data)).kck)) as *mut u8)) as *const core::ffi::c_void), (((*(roam_synch_data)).kck_len) as u32));
    }
    (*(roaming_info)).kek_len = (((*(roam_synch_data)).kek_len) as u8);
    if ((*(roaming_info)).kek_len) != 0 {
        qdf_mem_copy((((((&raw mut (*(roaming_info)).kek)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(roam_synch_data)).kek)) as *mut u8)) as *const core::ffi::c_void), (*(roam_synch_data)).kek_len);
    }
    qdf_mem_copy((((((&raw mut (*(roaming_info)).replay_ctr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(roam_synch_data)).replay_ctr)) as *mut u8)) as *const core::ffi::c_void), (((8 as i32)) as u32));
    (*(roaming_info)).roam_reason = (((((((*(roam_synch_data)).roam_reason) as i32)) & ((15 as i32)))) as u16);
    (*(roaming_info)).subnet_change_status = (((((((((*(roam_synch_data)).roam_reason) as i32)) & ((48 as i32)))) >> (((4 as i32)) as u32))) as u8);
    (*(roaming_info)).pmk_len = (*(roam_synch_data)).pmk_len;
    if ((*(roaming_info)).pmk_len) != 0 {
        qdf_mem_copy((((((&raw mut (*(roaming_info)).pmk)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(roam_synch_data)).pmk)) as *mut u8)) as *const core::ffi::c_void), (*(roaming_info)).pmk_len);
    }
    qdf_mem_copy((((((&raw mut (*(roaming_info)).pmkid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(roam_synch_data)).pmkid)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
    (*(roaming_info)).update_erp_next_seq_num = (*(roam_synch_data)).update_erp_next_seq_num;
    (*(roaming_info)).next_erp_seq_num = (*(roam_synch_data)).next_erp_seq_num;
    cm_fils_update_erp_seq_num(vdev, (*(roaming_info)).next_erp_seq_num, cm_id);
    cm_update_assoc_btm_cap(vdev, rsp);
    return status;
}

// source line 819
unsafe extern "C" fn cm_process_roam_keys(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut cm_vdev_join_rsp, mut cm_id: u32) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut roaming_info: *mut wlan_roam_sync_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_roam_sync_info);
    let mut vdev_id: u8 = 0 as u8;
    let mut config: cm_roam_values_copy = core::mem::zeroed::<cm_roam_values_copy>();
    let mut mdie_present: u8 = 0 as u8;
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut status: u32 = 0 as u32;
    let mut akm: i32 = 0 as i32;
    let mut pmkid_cache: *mut wlan_crypto_pmksa = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_pmksa);
    let mut pmksa: *mut wlan_crypto_pmksa = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_pmksa);
    '__lbl_end: {
        vdev_id = wlan_vdev_get_id(vdev);
        status = (0 as u32);
        pdev = wlan_vdev_get_pdev(vdev);
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Failed to find pdev\0".as_ptr()) as *const u8), ((b"cm_process_roam_keys\0".as_ptr()) as *const u8), ((vdev_id) as i32), cm_id);
            status = (((16 as i32)) as u32);
            break '__lbl_end;
        }
        psoc = wlan_pdev_get_psoc(pdev);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Failed to find psoc\0".as_ptr()) as *const u8), ((b"cm_process_roam_keys\0".as_ptr()) as *const u8), ((vdev_id) as i32), cm_id);
            status = (((16 as i32)) as u32);
            break '__lbl_end;
        }
        mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"cm_process_roam_keys\0".as_ptr()) as *const u8), (((847 as i32)) as u32));
        if (!(!(mlme_obj).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Failed to mlme psoc obj\0".as_ptr()) as *const u8), ((b"cm_process_roam_keys\0".as_ptr()) as *const u8), ((vdev_id) as i32), cm_id);
            status = (((16 as i32)) as u32);
            break '__lbl_end;
        }
        roaming_info = ((*(rsp)).connect_rsp).roaming_info;
        akm = wlan_crypto_get_param(vdev, (((7 as i32)) as u32));
        if (((((((((((((((*(roaming_info)).auth_status) as i32)) == ((2 as i32)))) || ((((akm) & ((1024 as i32)))) != 0))) || ((((akm) & ((2048 as i32)))) != 0))) || ((((akm) & ((4194304 as i32)))) != 0))) || ((((akm) & ((268435456 as i32)))) != 0))) || ((((akm) & ((134217728 as i32)))) != 0)) {
            cm_csr_set_ss_none(vdev_id);
            pmkid_cache = ((__qdf_mem_malloc((152u64), ((b"cm_process_roam_keys\0".as_ptr()) as *const u8), (((903 as i32)) as u32))) as *mut wlan_crypto_pmksa);
            if (!(!(pmkid_cache).is_null())) {
                status = (((2 as i32)) as u32);
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Mem alloc failed\0".as_ptr()) as *const u8), ((b"cm_process_roam_keys\0".as_ptr()) as *const u8), ((vdev_id) as i32), cm_id);
                break '__lbl_end;
            }
            wlan_vdev_get_bss_peer_mac_for_pmksa(vdev, (((&raw mut (*(pmkid_cache)).bssid)) as *mut qdf_mac_addr));
            __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: Trying to find PMKID for %pM AKM Type:%d\0".as_ptr()) as *const u8), ((vdev_id) as i32), cm_id, (((&raw mut ((*(pmkid_cache)).bssid).bytes)) as *mut u8), akm);
            wlan_cm_roam_cfg_get_value(psoc, vdev_id, (((20 as i32)) as u32), (((&raw mut (config))) as *mut cm_roam_values_copy));
            mdie_present = (((config).bool_value) as u8);
            if cm_lookup_pmkid_using_bssid(psoc, vdev_id, pmkid_cache) {
                if ((*(roaming_info)).pmk_len) != 0 {
                    pmksa = ((__qdf_mem_malloc((152u64), ((b"cm_process_roam_keys\0".as_ptr()) as *const u8), (((969 as i32)) as u32))) as *mut wlan_crypto_pmksa);
                    if (!(!(pmksa).is_null())) {
                        status = (((2 as i32)) as u32);
                        qdf_mem_zero(((pmkid_cache) as *mut core::ffi::c_void), (((152u64)) as u32));
                        __qdf_mem_free(((pmkid_cache) as *mut core::ffi::c_void));
                        break '__lbl_end;
                    }
                    wlan_vdev_get_bss_peer_mac_for_pmksa(vdev, (((&raw mut (*(pmksa)).bssid)) as *mut qdf_mac_addr));
                    qdf_mem_copy((((((&raw mut (*(pmksa)).pmkid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(roaming_info)).pmkid)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
                    qdf_mem_copy((((((&raw mut (*(pmksa)).pmk)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(roaming_info)).pmk)) as *mut u8)) as *const core::ffi::c_void), (*(roaming_info)).pmk_len);
                    (*(pmksa)).pmk_len = (((*(roaming_info)).pmk_len) as u8);
                    status = wlan_crypto_set_del_pmksa(vdev, pmksa, ((1 as i32)) != 0);
                    if (((0 as u32)) != (status)) {
                        qdf_mem_zero(((pmksa) as *mut core::ffi::c_void), (((152u64)) as u32));
                        __qdf_mem_free(((pmksa) as *mut core::ffi::c_void));
                    }
                    qdf_mem_copy((((((&raw mut (*(pmkid_cache)).pmkid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(roaming_info)).pmkid)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
                    qdf_mem_copy((((((&raw mut (*(pmkid_cache)).pmk)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(roaming_info)).pmk)) as *mut u8)) as *const core::ffi::c_void), (*(roaming_info)).pmk_len);
                    (*(pmkid_cache)).pmk_len = (((*(roaming_info)).pmk_len) as u8);
                } else {
                    __qdf_trace_noop((((104 as i32)) as u32), ((b"PMK not received from fw\0".as_ptr()) as *const u8));
                }
                wlan_cm_set_psk_pmk(pdev, vdev_id, (((&raw mut (*(pmkid_cache)).pmk)) as *mut u8), (*(pmkid_cache)).pmk_len);
                __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: pmkid found for %pM len %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), cm_id, (((&raw mut ((*(pmkid_cache)).bssid).bytes)) as *mut u8), (((*(pmkid_cache)).pmk_len) as i32));
            } else {
                __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: PMKID Not found in cache for %pM\0".as_ptr()) as *const u8), ((vdev_id) as i32), cm_id, (((&raw mut ((*(pmkid_cache)).bssid).bytes)) as *mut u8));
                if (((!(cm_is_auth_type_11r(mlme_obj, vdev, (mdie_present) != 0)))) && (((*(roaming_info)).pmk_len) != 0)) {
                    pmksa = ((__qdf_mem_malloc((152u64), ((b"cm_process_roam_keys\0".as_ptr()) as *const u8), (((1037 as i32)) as u32))) as *mut wlan_crypto_pmksa);
                    if (!(!(pmksa).is_null())) {
                        status = (((2 as i32)) as u32);
                        qdf_mem_zero(((pmkid_cache) as *mut core::ffi::c_void), (((152u64)) as u32));
                        __qdf_mem_free(((pmkid_cache) as *mut core::ffi::c_void));
                        break '__lbl_end;
                    }
                    wlan_cm_set_psk_pmk(pdev, vdev_id, (((&raw mut (*(roaming_info)).pmk)) as *mut u8), (((*(roaming_info)).pmk_len) as u8));
                    wlan_vdev_get_bss_peer_mac_for_pmksa(vdev, (((&raw mut (*(pmksa)).bssid)) as *mut qdf_mac_addr));
                    qdf_mem_copy((((((&raw mut (*(pmksa)).pmkid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(roaming_info)).pmkid)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
                    qdf_mem_copy((((((&raw mut (*(pmksa)).pmk)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(roaming_info)).pmk)) as *mut u8)) as *const core::ffi::c_void), (*(roaming_info)).pmk_len);
                    (*(pmksa)).pmk_len = (((*(roaming_info)).pmk_len) as u8);
                    status = wlan_crypto_set_del_pmksa(vdev, pmksa, ((1 as i32)) != 0);
                    if (((0 as u32)) != (status)) {
                        qdf_mem_zero(((pmksa) as *mut core::ffi::c_void), (((152u64)) as u32));
                        __qdf_mem_free(((pmksa) as *mut core::ffi::c_void));
                    }
                }
            }
            qdf_mem_zero(((pmkid_cache) as *mut core::ffi::c_void), (((152u64)) as u32));
            __qdf_mem_free(((pmkid_cache) as *mut core::ffi::c_void));
        }
        if (((((*(roaming_info)).auth_status) as i32)) != ((2 as i32))) {
            cm_update_wait_for_key_timer(vdev, vdev_id, (((70000000 as i32)) as u32));
        }
    } // label: end
    return status;
    0 as u32
}

// source line 1078
unsafe extern "C" fn cm_update_scan_db_on_roam_success(mut vdev: *mut wlan_objmgr_vdev, mut resp: *mut wlan_cm_connect_resp, mut roam_synch_ind: *mut roam_offload_synch_ind, mut cm_id: u32) {
    let mut cm_ctx: *mut cnx_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnx_mgr);
    let mut frame_freq: u32 = 0 as u32;
    let mut ies: *mut wlan_connect_rsp_ies = (((&raw mut (*(resp)).connect_ies)) as *mut wlan_connect_rsp_ies);
    cm_ctx = cm_get_cm_ctx_fl(vdev, ((b"cm_update_scan_db_on_roam_success\0".as_ptr()) as *const u8), (((1087 as i32)) as u32));
    if (!(!(cm_ctx).is_null())) {
        return;
    }
    if (((*(ies)).link_bcn_probe_rsp).len) != 0 {
        frame_freq = mlo_roam_get_link_freq_from_mac_addr(roam_synch_ind, wlan_mlme_get_src_addr_from_frame((((&raw mut (*(ies)).link_bcn_probe_rsp)) as *mut element_info)));
        cm_inform_bcn_probe(cm_ctx, ((*(ies)).link_bcn_probe_rsp).ptr, ((*(ies)).link_bcn_probe_rsp).len, frame_freq, (((*(roam_synch_ind)).rssi) as i32), cm_id);
    }
    frame_freq = mlo_roam_get_link_freq_from_mac_addr(roam_synch_ind, wlan_mlme_get_src_addr_from_frame((((&raw mut (*(ies)).bcn_probe_rsp)) as *mut element_info)));
    if (frame_freq) != 0 {
        cm_inform_bcn_probe(cm_ctx, ((*(ies)).bcn_probe_rsp).ptr, ((*(ies)).bcn_probe_rsp).len, frame_freq, (((*(roam_synch_ind)).rssi) as i32), cm_id);
    }
    cm_update_scan_mlme_on_roam(vdev, (((&raw mut (*(resp)).bssid)) as *mut qdf_mac_addr), (((2 as i32)) as u32));
    cm_standby_link_update_mlme_by_bssid(vdev, (((2 as i32)) as u32), (*(resp)).ssid);
}

// source line 1132
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_delete_crypto_keys_for_all_links(mut vdev: *mut wlan_objmgr_vdev) {
    let mut ml_dev: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut i: u8 = 0 as u8;
    ml_dev = (*(vdev)).mlo_dev_ctx;
    if (((!(!(ml_dev).is_null()))) || ((!(!((*(ml_dev)).link_ctx).is_null())))) {
        return;
    }
    link_info = (((((((&raw mut (*((*(ml_dev)).link_ctx)).links_info)) as *mut mlo_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut mlo_link_info);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            if qdf_is_macaddr_zero((((((&raw mut (*(link_info)).ap_link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                continue '__kf_loop_1;
            }
            if qdf_is_macaddr_zero((((((&raw mut (*(link_info)).link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                continue '__kf_loop_1;
            }
            wlan_crypto_free_key_by_link_id(wlan_vdev_get_psoc(vdev), (((&raw mut (*(link_info)).link_addr)) as *mut qdf_mac_addr), (*(link_info)).link_id);
            { let __old = link_info; let __nv = (__old).wrapping_offset(1); link_info = __nv; __old };
        }
    }
}

// source line 1159
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_fw_roam_sync_propagation(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut roam_synch_data: *mut roam_offload_synch_ind) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut cm_ctx: *mut cnx_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnx_mgr);
    let mut roam_req: *mut cm_roam_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_roam_req);
    let mut rsp: *mut cm_vdev_join_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_vdev_join_rsp);
    let mut cm_id: u32 = 0 as u32;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut connect_rsp: *mut wlan_cm_connect_resp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_connect_resp);
    let mut eht_capab: bool = false;
    let mut session: *mut pe_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session);
    let mut mac_ctx: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    '__lbl_rel_ref: {
        '__lbl_error: {
            roam_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_roam_req);
            rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_vdev_join_rsp);
            eht_capab = ((0 as i32)) != 0;
            mac_ctx = ((__cds_get_context((((53 as i32)) as u32), ((b"cm_fw_roam_sync_propagation\0".as_ptr()) as *const u8))) as *mut mac_context);
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((1 as i32)) as u32));
            session = pe_find_session_by_vdev_id(mac_ctx, vdev_id);
            if (!(!(session).is_null())) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Session not found for vdev_id: %d\0".as_ptr()) as *const u8), ((b"cm_fw_roam_sync_propagation\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                return (((16 as i32)) as u32);
            }
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL\0".as_ptr()) as *const u8), ((b"cm_fw_roam_sync_propagation\0".as_ptr()) as *const u8));
                return (((29 as i32)) as u32);
            }
            pdev = wlan_vdev_get_pdev(vdev);
            if (!(!(pdev).is_null())) {
                status = (((16 as i32)) as u32);
                break '__lbl_rel_ref;
            }
            cm_ctx = cm_get_cm_ctx_fl(vdev, ((b"cm_fw_roam_sync_propagation\0".as_ptr()) as *const u8), (((1194 as i32)) as u32));
            if (!(!(cm_ctx).is_null())) {
                status = (((16 as i32)) as u32);
                break '__lbl_rel_ref;
            }
            roam_req = cm_get_first_roam_command(vdev);
            if (!(!(roam_req).is_null())) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to find roam req from list\0".as_ptr()) as *const u8), ((b"cm_fw_roam_sync_propagation\0".as_ptr()) as *const u8));
                cm_id = (4294967295 as u32);
                status = (((16 as i32)) as u32);
                break '__lbl_error;
            }
            wlan_rec_debug_log((((1 as i32)) as u32), vdev_id, (((19 as i32)) as u8), (0 as u16), (((((&raw mut ((*(roam_synch_data)).bssid).bytes)) as *mut u8)) as *const core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32), (0 as u32));
            cm_roam_update_mlo_mgr_info(vdev, roam_synch_data);
            cm_delete_crypto_keys_for_all_links(vdev);
            cm_id = (*(roam_req)).cm_id;
            rsp = ((__qdf_mem_malloc((384u64), ((b"cm_fw_roam_sync_propagation\0".as_ptr()) as *const u8), (((1214 as i32)) as u32))) as *mut cm_vdev_join_rsp);
            if (!(!(rsp).is_null())) {
                status = (((2 as i32)) as u32);
                break '__lbl_error;
            }
            (*(rsp)).psoc = wlan_vdev_get_psoc(vdev);
            if (!(!((*(rsp)).psoc).is_null())) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Failed to find psoc\0".as_ptr()) as *const u8), ((b"cm_fw_roam_sync_propagation\0".as_ptr()) as *const u8), ((vdev_id) as i32), cm_id);
                status = (((16 as i32)) as u32);
                break '__lbl_error;
            }
            status = cm_fill_roam_info(vdev, roam_synch_data, rsp, cm_id);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x:  fail to prepare rsp\0".as_ptr()) as *const u8), ((b"cm_fw_roam_sync_propagation\0".as_ptr()) as *const u8), ((vdev_id) as i32), cm_id);
                break '__lbl_error;
            }
            connect_rsp = (((&raw mut (*(rsp)).connect_rsp)) as *mut wlan_cm_connect_resp);
            cm_update_scan_db_on_roam_success(vdev, connect_rsp, roam_synch_data, cm_id);
            status = cm_csr_connect_rsp(vdev, rsp);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Roam sync propagation failed, abort roaming\0".as_ptr()) as *const u8), ((b"cm_fw_roam_sync_propagation\0".as_ptr()) as *const u8));
                break '__lbl_error;
            }
            cm_process_roam_keys(vdev, rsp, cm_id);
            policy_mgr_move_vdev_from_disabled_to_connection_tbl(psoc, vdev_id);
            cm_mlo_roam_copy_partner_info(connect_rsp, roam_synch_data);
            mlo_roam_set_link_id(vdev, roam_synch_data);
            if (!(wlan_vdev_mlme_is_mlo_link_vdev(vdev))) {
                cm_inform_dlm_connect_complete((*(cm_ctx)).vdev, connect_rsp);
                wlan_p2p_status_connect(vdev);
                if (!(cm_csr_is_ss_wait_for_key(vdev_id))) {
                    __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: WLAN link up with AP = %pM\0".as_ptr()) as *const u8), ((vdev_id) as i32), cm_id, (((&raw mut ((*(connect_rsp)).bssid).bytes)) as *mut u8));
                    cm_roam_start_init_on_connect(pdev, vdev_id);
                }
                wlan_cm_tgt_send_roam_sync_complete_cmd(psoc, vdev_id);
                mlo_roam_update_connected_links(vdev, connect_rsp);
                mlo_set_single_link_ml_roaming(psoc, vdev_id, ((0 as i32)) != 0);
            }
            cm_connect_info(vdev, ((1 as i32)) != 0, (((&raw mut (*(connect_rsp)).bssid)) as *mut qdf_mac_addr), (((&raw mut (*(connect_rsp)).ssid)) as *mut wlan_ssid), (*(connect_rsp)).freq);
            wlan_tdls_notify_sta_connect(vdev_id, mlme_get_tdls_chan_switch_prohibited(vdev), mlme_get_tdls_prohibited(vdev), vdev);
            wlan_cm_update_scan_mlme_info(vdev, connect_rsp);
            cm_update_associated_ch_info(vdev, ((1 as i32)) != 0);
            status = cm_sm_deliver_event_sync(cm_ctx, (((32 as i32)) as u32), (((2816u64)) as u16), ((roam_synch_data) as *mut core::ffi::c_void));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x:  fail to post WLAN_CM_SM_EV_ROAM_DONE\0".as_ptr()) as *const u8), ((b"cm_fw_roam_sync_propagation\0".as_ptr()) as *const u8), ((vdev_id) as i32), cm_id);
                break '__lbl_error;
            }
            if (((((wlan_vdev_mlme_is_mlo_vdev(vdev)) as i32)) != 0) && ((!(wlan_vdev_mlme_is_mlo_link_vdev(vdev))))) {
                status = mlo_roam_copy_reassoc_rsp(vdev, connect_rsp, (*(roam_synch_data)).auth_status);
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x:  fail to copy reassoc resp status %d\0".as_ptr()) as *const u8), ((b"cm_fw_roam_sync_propagation\0".as_ptr()) as *const u8), ((vdev_id) as i32), cm_id, status);
                    break '__lbl_error;
                }
            }
            if (!(wlan_vdev_mlme_is_mlo_link_vdev(vdev))) {
                mlo_roam_update_connected_links(vdev, connect_rsp);
            }
            mlme_cm_osif_connect_complete(vdev, connect_rsp);
            mlme_cm_osif_roam_complete(vdev);
            lim_set_tpc_power(mac_ctx, session, (core::ptr::null_mut::<core::ffi::c_void>() as *mut bss_description));
            __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: \0".as_ptr()) as *const u8), ((vdev_id) as i32), cm_id);
            cm_remove_cmd(cm_ctx, (((&raw mut (cm_id))) as *mut u32));
            wlan_psoc_mlme_get_11be_capab(psoc, (((&raw mut (eht_capab))) as *mut bool));
            if eht_capab {
                status = policy_mgr_current_connections_update(psoc, ((vdev_id) as u32), (*(connect_rsp)).freq, (((15 as i32)) as u32), (0 as u32));
                if ((status) == ((((11 as i32)) as u32))) {
                    status = (0 as u32);
                } else {
                    if ((status) == ((((16 as i32)) as u32))) {
                        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to take next action LFR3_ROAM\0".as_ptr()) as *const u8), ((b"cm_fw_roam_sync_propagation\0".as_ptr()) as *const u8));
                    }
                }
            }
        } // label: error
        if !(rsp).is_null() {
            wlan_cm_free_connect_rsp(rsp);
        }
        if (((0 as u32)) != (status)) {
            mlo_update_connected_links(vdev, (0 as u8));
        }
    } // label: rel_ref
    wlan_objmgr_vdev_release_ref(vdev, (((1 as i32)) as u32));
    return status;
    0 as u32
}

// source line 1338
unsafe extern "C" fn cm_get_and_disable_link_from_roam_ind(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut synch_data: *mut roam_offload_synch_ind) {
    let mut i: u8 = 0 as u8;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(synch_data)).num_setup_links) as i32)))) { break '__kf_loop_1; }
            if ((((((*((((&raw mut (*(synch_data)).ml_link)) as *mut ml_setup_link_param)).wrapping_offset((i) as isize))).vdev_id) == (((vdev_id) as u32)))) && ((((((*((((&raw mut (*(synch_data)).ml_link)) as *mut ml_setup_link_param)).wrapping_offset((i) as isize))).flags) & ((((1 as i32)) as u32)))) != 0)) {
                qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Vdev %d: link id %d flags 0x%x, indicate link disable\0".as_ptr()) as *const u8), ((b"cm_get_and_disable_link_from_roam_ind\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((*((((&raw mut (*(synch_data)).ml_link)) as *mut ml_setup_link_param)).wrapping_offset((i) as isize))).link_id, ((*((((&raw mut (*(synch_data)).ml_link)) as *mut ml_setup_link_param)).wrapping_offset((i) as isize))).flags);
                policy_mgr_move_vdev_from_connection_to_disabled_tbl(psoc, vdev_id);
                vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((1 as i32)) as u32));
                if (!(!(vdev).is_null())) {
                    __qdf_trace_noop((((104 as i32)) as u32), ((b"no vdev for id %d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                    break '__kf_loop_1;
                }
                ml_nlink_set_curr_force_inactive_state(psoc, vdev, (((((1 as i32)) << ((((*((((&raw mut (*(synch_data)).ml_link)) as *mut ml_setup_link_param)).wrapping_offset((i) as isize))).link_id) as u32))) as u16), (((2 as i32)) as u32));
                ml_nlink_init_concurrency_link_request(psoc, vdev);
                wlan_objmgr_vdev_release_ref(vdev, (((1 as i32)) as u32));
                break '__kf_loop_1;
            }
        }
    }
}

// source line 1377
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_fw_roam_complete(mut cm_ctx: *mut cnx_mgr, mut data: *mut core::ffi::c_void) -> u32 {
    let mut roam_synch_data: *mut roam_offload_synch_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_offload_synch_ind);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    let mut rso_stop_req_bitmap: u8 = 0 as u8;
    let mut rso_cmd: u32 = 0 as u32;
    '__lbl_end: {
        status = (0 as u32);
        rso_cmd = (((2 as i32)) as u32);
        roam_synch_data = ((data) as *mut roam_offload_synch_ind);
        vdev_id = wlan_vdev_get_id((*(cm_ctx)).vdev);
        pdev = wlan_vdev_get_pdev((*(cm_ctx)).vdev);
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to find pdev\0".as_ptr()) as *const u8), ((b"cm_fw_roam_complete\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__lbl_end;
        }
        psoc = wlan_pdev_get_psoc(pdev);
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to find psoc\0".as_ptr()) as *const u8), ((b"cm_fw_roam_complete\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__lbl_end;
        }
        if wlan_reg_is_disable_for_pwrmode(pdev, (*(roam_synch_data)).chan_freq, (0 as i32)) {
            mlo_disconnect((*(cm_ctx)).vdev, (((10 as i32)) as u32), (((65527 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr));
            status = (((16 as i32)) as u32);
            break '__lbl_end;
        }
        if (((((wlan_vdev_mlme_is_mlo_link_vdev((*(cm_ctx)).vdev)) as i32)) != 0) && ((!(policy_mgr_is_hw_dbs_capable(psoc))))) {
            policy_mgr_move_vdev_from_connection_to_disabled_tbl(psoc, vdev_id);
        } else {
            status = policy_mgr_update_connection_info(psoc, ((vdev_id) as u32));
            if ((status) == ((((28 as i32)) as u32))) {
                policy_mgr_incr_active_session(psoc, (0 as u32), vdev_id, ((1 as i32)) != 0);
            }
        }
        cm_get_and_disable_link_from_roam_ind(psoc, vdev_id, roam_synch_data);
        if (*(roam_synch_data)).hw_mode_trans_present {
            policy_mgr_hw_mode_transition_cb(((*(roam_synch_data)).hw_mode_trans_ind).old_hw_mode_index, ((*(roam_synch_data)).hw_mode_trans_ind).new_hw_mode_index, ((*(roam_synch_data)).hw_mode_trans_ind).num_vdev_mac_entries, (((&raw mut ((*(roam_synch_data)).hw_mode_trans_ind).vdev_mac_map)) as *mut policy_mgr_vdev_mac_map), ((*(roam_synch_data)).hw_mode_trans_ind).num_freq_map, (((&raw mut ((*(roam_synch_data)).hw_mode_trans_ind).mac_freq_map)) as *mut policy_mgr_pdev_mac_freq_map), psoc);
        }
        ml_nlink_conn_change_notify(psoc, vdev_id, (((3 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_nlink_change_event));
        if ((*(roam_synch_data)).pmk_len) != 0 {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"Received pmk in roam sync. Length: %d\0".as_ptr()) as *const u8), (*(roam_synch_data)).pmk_len);
            cm_check_and_set_sae_single_pmk_cap(psoc, vdev_id, (((&raw mut (*(roam_synch_data)).pmk)) as *mut u8), (((*(roam_synch_data)).pmk_len) as u8));
        }
        cm_csr_send_set_ie((*(cm_ctx)).vdev);
        if (ucfg_pkt_capture_get_pktcap_mode(psoc)) != 0 {
            ucfg_pkt_capture_record_channel((*(cm_ctx)).vdev);
        }
        if (!(wlan_cm_is_self_mld_roam_supported(psoc))) {
            if wlan_reg_is_24ghz_ch_freq((*(roam_synch_data)).chan_freq) {
                wlan_cm_set_disable_hi_rssi(pdev, vdev_id, ((0 as i32)) != 0);
            } else {
                wlan_cm_set_disable_hi_rssi(pdev, vdev_id, ((1 as i32)) != 0);
                __qdf_trace_noop((((104 as i32)) as u32), ((b"Disabling HI_RSSI, AP freq=%d rssi %d vdev id %d\0".as_ptr()) as *const u8), (*(roam_synch_data)).chan_freq, (((*(roam_synch_data)).rssi) as i32), ((vdev_id) as i32));
            }
        }
        policy_mgr_check_n_start_opportunistic_timer(psoc);
        wlan_cm_handle_sta_sta_roaming_enablement(psoc, vdev_id);
        if wlan_vdev_mlme_is_mlo_link_vdev((*(cm_ctx)).vdev) {
            status = wlan_cm_roam_state_change(pdev, vdev_id, (0 as u32), (((52 as i32)) as u8));
        }
        if (((*(roam_synch_data)).auth_status) == ((((2 as i32)) as u32))) {
            if (((((policy_mgr_is_chan_switch_in_progress(psoc)) as i32)) != 0) || ((((policy_mgr_is_conc_sap_ready_for_mcc_to_scc_trans(psoc)) as i32)) != 0)) {
                rso_cmd = (((3 as i32)) as u32);
            }
            wlan_cm_roam_state_change(pdev, vdev_id, rso_cmd, (((1 as i32)) as u8));
        } else {
            wlan_cm_roam_state_change(pdev, vdev_id, (((3 as i32)) as u32), (((4 as i32)) as u8));
        }
        policy_mgr_check_concurrent_intf_and_restart_sap(psoc, wlan_util_vdev_mgr_get_acs_mode_for_vdev((*(cm_ctx)).vdev));
        rso_stop_req_bitmap = mlme_get_rso_pending_disable_req_bitmap(psoc, vdev_id);
        if (rso_stop_req_bitmap) != 0 {
            mlme_clear_rso_pending_disable_req_bitmap(psoc, vdev_id);
            wlan_cm_disable_rso(pdev, vdev_id, ((rso_stop_req_bitmap) as u32), (((48 as i32)) as u8));
        }
    } // label: end
    return status;
    0 as u32
}

// source line 1537
unsafe extern "C" fn cm_disconnect_roam_invoke_fail(mut vdev: *mut wlan_objmgr_vdev, mut cm_id: u32) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut nud_disconnect: bool = false;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    let mut rso_cfg: *mut rso_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: psoc not found\0".as_ptr()) as *const u8), ((b"cm_disconnect_roam_invoke_fail\0".as_ptr()) as *const u8), ((vdev_id) as i32), cm_id);
        return (((4 as i32)) as u32);
    }
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"cm_disconnect_roam_invoke_fail\0".as_ptr()) as *const u8), (((1554 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((29 as i32)) as u32);
    }
    rso_cfg = wlan_cm_get_rso_config_fl(vdev, ((b"cm_disconnect_roam_invoke_fail\0".as_ptr()) as *const u8), (((1558 as i32)) as u32));
    if (!(!(rso_cfg).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: rso cfg not found\0".as_ptr()) as *const u8), ((b"cm_disconnect_roam_invoke_fail\0".as_ptr()) as *const u8), ((vdev_id) as i32), cm_id);
        return (((29 as i32)) as u32);
    }
    nud_disconnect = (((*(mlme_obj)).cfg).lfr).disconnect_on_nud_roam_invoke_fail;
    __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: disconnect on NUD %d, source %d forced roaming %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), cm_id, ((nud_disconnect) as i32), (*(rso_cfg)).roam_invoke_source, (((*(rso_cfg)).is_forced_roaming) as i32));
    if qdf_is_macaddr_broadcast((((((&raw mut (*(rso_cfg)).roam_invoke_bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
        qdf_zero_macaddr((((&raw mut (*(rso_cfg)).roam_invoke_bssid)) as *mut qdf_mac_addr));
        return status;
    }
    if (((((((*(rso_cfg)).roam_invoke_source) == ((((1 as i32)) as u32)))) || ((((((*(rso_cfg)).roam_invoke_source) == ((((2 as i32)) as u32)))) && ((((((nud_disconnect) as i32)) != 0) || (((((*(rso_cfg)).is_forced_roaming) as i32)) != 0))))))) || ((((*(rso_cfg)).roam_invoke_source) == ((((4 as i32)) as u32))))) {
        (*(rso_cfg)).roam_invoke_source = (((20 as i32)) as u32);
        if (*(rso_cfg)).is_forced_roaming {
            (*(rso_cfg)).is_forced_roaming = ((0 as i32)) != 0;
        }
        status = mlo_disconnect(vdev, (((10 as i32)) as u32), (((65534 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr));
    }
    return status;
}

// source line 1599
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_fw_roam_invoke_fail(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut cm_id: u32 = 0 as u32;
    let mut cm_ctx: *mut cnx_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnx_mgr);
    let mut roam_req: *mut cm_roam_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_roam_req);
    '__lbl_error: {
        cm_id = (4294967295 as u32);
        roam_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_roam_req);
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((1 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL\0".as_ptr()) as *const u8), ((b"cm_fw_roam_invoke_fail\0".as_ptr()) as *const u8));
            return (((29 as i32)) as u32);
        }
        cm_ctx = cm_get_cm_ctx_fl(vdev, ((b"cm_fw_roam_invoke_fail\0".as_ptr()) as *const u8), (((1616 as i32)) as u32));
        if (!(!(cm_ctx).is_null())) {
            status = (((29 as i32)) as u32);
            break '__lbl_error;
        }
        roam_req = cm_get_first_roam_command(vdev);
        if !(roam_req).is_null() {
            cm_id = (*(roam_req)).cm_id;
        }
        status = cm_sm_deliver_event(vdev, (((19 as i32)) as u32), (((4u64)) as u16), (((((&raw mut (cm_id))) as *mut u32)) as *mut core::ffi::c_void));
        if (((0 as u32)) != (status)) {
            cm_remove_cmd(cm_ctx, (((&raw mut (cm_id))) as *mut u32));
        }
        cm_disconnect_roam_invoke_fail(vdev, cm_id);
    } // label: error
    wlan_objmgr_vdev_release_ref(vdev, (((1 as i32)) as u32));
    return status;
    0 as u32
}

// source line 1638
unsafe extern "C" fn cm_ho_fail_diag_event() {
    let mut roam_connection: host_event_wlan_status_payload_type = core::mem::zeroed::<host_event_wlan_status_payload_type>();
    qdf_mem_zero((((((&raw mut (roam_connection))) as *mut host_event_wlan_status_payload_type)) as *mut core::ffi::c_void), (((41u64)) as u32));
    (roam_connection).eventId = (((1 as i32)) as u8);
    (roam_connection).reason = (((8 as i32)) as u8);
    {
        host_diag_event_report_payload((((2739 as i32)) as u16), (((41u64)) as u16), (((((&raw mut (roam_connection))) as *mut host_event_wlan_status_payload_type)) as *mut core::ffi::c_void));
    }
}

// source line 1655
unsafe extern "C" fn cm_ho_fail_is_avoid_list_candidate(mut vdev: *mut wlan_objmgr_vdev, mut ho_fail_ind: *mut cm_ho_fail_ind) -> bool {
    let mut link_info_iter: u8 = (0 as u8);
    let mut peer_macaddr: qdf_mac_addr = { let mut __init: qdf_mac_addr = core::mem::zeroed();
__init };
    let mut mlo_link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut akm: u32 = 0 as u32;
    if (!(wlan_vdev_mlme_is_mlo_vdev(vdev))) {
        wlan_vdev_get_bss_peer_mac(vdev, (((&raw mut (peer_macaddr))) as *mut qdf_mac_addr));
        akm = ((wlan_crypto_get_param(vdev, (((7 as i32)) as u32))) as u32);
        if (((((((((((((((((((((((((((((((((((((akm) & ((((1 as i32)) as u32)))) != 0) || ((((akm) & ((((2 as i32)) as u32)))) != 0))) || ((((akm) & ((((32 as i32)) as u32)))) != 0))) || ((((akm) & ((((64 as i32)) as u32)))) != 0))) || ((((akm) & ((((128 as i32)) as u32)))) != 0))) || ((((akm) & ((((256 as i32)) as u32)))) != 0))) || ((((akm) & ((((512 as i32)) as u32)))) != 0))) || ((((akm) & ((((4096 as i32)) as u32)))) != 0))) || ((((akm) & ((((8192 as i32)) as u32)))) != 0))) || ((((akm) & ((((16384 as i32)) as u32)))) != 0))) || ((((akm) & ((((32768 as i32)) as u32)))) != 0))) || ((((akm) & ((((65536 as i32)) as u32)))) != 0))) || ((((akm) & ((((262144 as i32)) as u32)))) != 0))) || ((((akm) & ((((524288 as i32)) as u32)))) != 0))) || ((((akm) & ((((1048576 as i32)) as u32)))) != 0))) || ((((akm) & ((((2097152 as i32)) as u32)))) != 0))) || ((((akm) & ((((33554432 as i32)) as u32)))) != 0))) || ((((akm) & ((((67108864 as i32)) as u32)))) != 0)) {
            return ((1 as i32)) != 0;
        }
        if qdf_is_macaddr_equal((((((&raw mut (peer_macaddr))) as *mut qdf_mac_addr)) as *const qdf_mac_addr), (((((&raw mut (*(ho_fail_ind)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
            return ((0 as i32)) != 0;
        } else {
            return ((1 as i32)) != 0;
        }
    }
    mlo_link_info = (((((((&raw mut (*((*((*(vdev)).mlo_dev_ctx)).link_ctx)).links_info)) as *mut mlo_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut mlo_link_info);
    {
        link_info_iter = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = link_info_iter; let __nv = (__old).wrapping_add(1); link_info_iter = __nv; __old }; { let __old = mlo_link_info; let __nv = (__old).wrapping_offset(1); mlo_link_info = __nv; __old } }; }
            if !(((((link_info_iter) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            if qdf_is_macaddr_equal((((((&raw mut (*(mlo_link_info)).ap_link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), (((((&raw mut (*(ho_fail_ind)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                return ((0 as i32)) != 0;
            }
        }
    }
    return ((1 as i32)) != 0;
}

// source line 1705
unsafe extern "C" fn cm_handle_ho_fail(mut msg: *mut scheduler_msg) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut ind: *mut cm_ho_fail_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_ho_fail_ind);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut cm_ctx: *mut cnx_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnx_mgr);
    let mut cm_id: u32 = 0 as u32;
    let mut ap_info: reject_ap_info = core::mem::zeroed::<reject_ap_info>();
    let mut roam_req: *mut cm_roam_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_roam_req);
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    '__lbl_error: {
        ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_ho_fail_ind);
        cm_id = (4294967295 as u32);
        roam_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_roam_req);
        if (((!(!(msg).is_null()))) || ((!(!((*(msg)).bodyptr).is_null())))) {
            return (((16 as i32)) as u32);
        }
        ind = (((*(msg)).bodyptr) as *mut cm_ho_fail_ind);
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*(ind)).psoc, (*(ind)).vdev_id, (((77 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_id: %d : vdev not found\0".as_ptr()) as *const u8), ((b"cm_handle_ho_fail\0".as_ptr()) as *const u8), (((*(ind)).vdev_id) as i32));
            __qdf_mem_free(((ind) as *mut core::ffi::c_void));
            return (((4 as i32)) as u32);
        }
        pdev = wlan_vdev_get_pdev(vdev);
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev object is NULL\0".as_ptr()) as *const u8), ((b"cm_handle_ho_fail\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_error;
        }
        psoc = wlan_pdev_get_psoc(pdev);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc object is NULL\0".as_ptr()) as *const u8), ((b"cm_handle_ho_fail\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_error;
        }
        mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"cm_handle_ho_fail\0".as_ptr()) as *const u8), (((1744 as i32)) as u32));
        if (!(!(mlme_obj).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to mlme psoc obj\0".as_ptr()) as *const u8), ((b"cm_handle_ho_fail\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__lbl_error;
        }
        cm_ctx = cm_get_cm_ctx_fl(vdev, ((b"cm_handle_ho_fail\0".as_ptr()) as *const u8), (((1751 as i32)) as u32));
        if (!(!(cm_ctx).is_null())) {
            status = (((29 as i32)) as u32);
            break '__lbl_error;
        }
        roam_req = cm_get_first_roam_command(vdev);
        if !(roam_req).is_null() {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"Roam req found, get cm id to remove it, before disconnect\0".as_ptr()) as *const u8));
            cm_id = (*(roam_req)).cm_id;
        }
        mlme_cm_osif_perfd_reset_cpufreq();
        cm_sm_deliver_event(vdev, (((20 as i32)) as u32), (((4u64)) as u16), (((((&raw mut (cm_id))) as *mut u32)) as *mut core::ffi::c_void));
        qdf_mem_zero((((((&raw mut (ap_info))) as *mut reject_ap_info)) as *mut core::ffi::c_void), (((104u64)) as u32));
        if cm_ho_fail_is_avoid_list_candidate(vdev, ind) {
            (ap_info).bssid = (*(ind)).bssid;
            (ap_info).reject_ap_type = (((2 as i32)) as u32);
            (ap_info).reject_reason = (((3 as i32)) as u32);
            (ap_info).source = (((1 as i32)) as u32);
            wlan_update_mlo_reject_ap_info(pdev, (*(ind)).vdev_id, (((&raw mut (ap_info))) as *mut reject_ap_info));
            wlan_dlm_add_bssid_to_reject_list(pdev, (((&raw mut (ap_info))) as *mut reject_ap_info));
        }
        cm_ho_fail_diag_event();
        wlan_roam_debug_log((*(ind)).vdev_id, (((10 as i32)) as u8), (((65535 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32), (0 as u32));
        status = mlo_disconnect(vdev, (((8 as i32)) as u32), (((65520 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr));
        if (((*(mlme_obj)).cfg).gen).fatal_event_trigger {
            cds_flush_logs((((1 as i32)) as u32), (((2 as i32)) as u32), (((13 as i32)) as u32), ((0 as i32)) != 0, ((0 as i32)) != 0);
        }
        if (((0 as u32)) != (status)) {
            cm_remove_cmd(cm_ctx, (((&raw mut (cm_id))) as *mut u32));
        }
    } // label: error
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
    __qdf_mem_free(((ind) as *mut core::ffi::c_void));
    return (0 as u32);
    0 as u32
}

// source line 1803
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_fw_ho_fail_req(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut bssid: qdf_mac_addr) {
    let mut status: u32 = 0 as u32;
    let mut ind_msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut ind: *mut cm_ho_fail_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_ho_fail_ind);
    ind = ((__qdf_mem_malloc((24u64), ((b"cm_fw_ho_fail_req\0".as_ptr()) as *const u8), (((1810 as i32)) as u32))) as *mut cm_ho_fail_ind);
    if (!(!(ind).is_null())) {
        return;
    }
    (*(ind)).vdev_id = vdev_id;
    (*(ind)).psoc = psoc;
    (*(ind)).bssid = bssid;
    (ind_msg).bodyptr = ((ind) as *mut core::ffi::c_void);
    (ind_msg).callback = Some(cm_handle_ho_fail);
    status = scheduler_post_message_debug((((31 as i32)) as u32), (((72 as i32)) as u32), (((72 as i32)) as u32), (((&raw mut (ind_msg))) as *mut scheduler_msg), (1822 as i32), ((b"cm_fw_ho_fail_req\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to post HO fail indication on vdev_id %d\0".as_ptr()) as *const u8), ((b"cm_fw_ho_fail_req\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        __qdf_mem_free(((ind) as *mut core::ffi::c_void));
        return;
    }
}

// source line 1832
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_free_roam_synch_frame_ind(mut rso_cfg: *mut rso_config) -> u32 {
    let mut frame_ind: *mut roam_synch_frame_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_synch_frame_ind);
    if (!(!(rso_cfg).is_null())) {
        return (((16 as i32)) as u32);
    }
    frame_ind = (((&raw mut (*(rso_cfg)).roam_sync_frame_ind)) as *mut roam_synch_frame_ind);
    if !((*(frame_ind)).bcn_probe_rsp).is_null() {
        __qdf_mem_free((((*(frame_ind)).bcn_probe_rsp) as *mut core::ffi::c_void));
        (*(frame_ind)).bcn_probe_rsp_len = (0 as u32);
        (*(frame_ind)).bcn_probe_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    if !((*(frame_ind)).link_bcn_probe_rsp).is_null() {
        __qdf_mem_free((((*(frame_ind)).link_bcn_probe_rsp) as *mut core::ffi::c_void));
        (*(frame_ind)).link_bcn_probe_rsp_len = (0 as u32);
        (*(frame_ind)).link_bcn_probe_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    if !((*(frame_ind)).reassoc_req).is_null() {
        __qdf_mem_free((((*(frame_ind)).reassoc_req) as *mut core::ffi::c_void));
        (*(frame_ind)).reassoc_req_len = (0 as u32);
        (*(frame_ind)).reassoc_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    if !((*(frame_ind)).reassoc_rsp).is_null() {
        __qdf_mem_free((((*(frame_ind)).reassoc_rsp) as *mut core::ffi::c_void));
        (*(frame_ind)).reassoc_rsp_len = (0 as u32);
        (*(frame_ind)).reassoc_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    return (0 as u32);
}

// source line 1865
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_update_ext_cap_ie_at_source(mut psoc: *mut wlan_objmgr_psoc, mut assoc_ie: *mut element_info) {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    let mut ext_cap_ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut extcap: *mut s_ext_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut s_ext_cap);
    if (!(!(wmi_handle).is_null())) {
        return;
    }
    if (!(wmi_service_enabled(wmi_handle, (((157 as i32)) as u32)))) {
        return;
    }
    ext_cap_ie = wlan_get_ie_ptr_from_eid((((127 as i32)) as u8), (((*(assoc_ie)).ptr) as *const u8), (((*(assoc_ie)).len) as i32));
    if (!(!(ext_cap_ie).is_null())) {
        return;
    }
    extcap = ((((((ext_cap_ie).wrapping_offset(((2 as i32)) as isize))) as *const u8)) as *mut s_ext_cap);
    s_ext_cap::__bf_set_multi_bssid(((extcap) as *mut s_ext_cap), (((1 as i32)) as u8));
}

