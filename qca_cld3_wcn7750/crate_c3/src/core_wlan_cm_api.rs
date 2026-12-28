// ===========================================================================
// LAYER 1: Module Core Logic — wlan_cm_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/connection_mgr/dispatcher/src/wlan_cm_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 34
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_start_connect(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_cm_connect_req) -> u32 {
    return cm_connect_start_req(vdev, req);
}

// source line 40
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_disconnect(mut vdev: *mut wlan_objmgr_vdev, mut source: u32, mut reason_code: u32, mut bssid: *mut qdf_mac_addr) -> u32 {
    let mut req: wlan_cm_disconnect_req = { let mut __init: wlan_cm_disconnect_req = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    (req).vdev_id = wlan_vdev_get_id(vdev);
    (req).source = source;
    (req).reason_code = reason_code;
    if !(bssid).is_null() {
        qdf_copy_macaddr((((&raw mut (req).bssid)) as *mut qdf_mac_addr), ((bssid) as *const qdf_mac_addr));
    }
    return cm_disconnect_start_req(vdev, (((&raw mut (req))) as *mut wlan_cm_disconnect_req));
}

// source line 56
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_disconnect_sync(mut vdev: *mut wlan_objmgr_vdev, mut source: u32, mut reason_code: u32) -> u32 {
    let mut req: wlan_cm_disconnect_req = { let mut __init: wlan_cm_disconnect_req = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    (req).vdev_id = wlan_vdev_get_id(vdev);
    (req).source = source;
    (req).reason_code = reason_code;
    return cm_disconnect_start_req_sync(vdev, (((&raw mut (req))) as *mut wlan_cm_disconnect_req));
}

// source line 69
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_bss_select_ind_rsp(mut vdev: *mut wlan_objmgr_vdev, mut status: u32) -> u32 {
    return cm_bss_select_ind_rsp(vdev, status);
}

// source line 75
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_bss_peer_create_rsp(mut vdev: *mut wlan_objmgr_vdev, mut status: u32, mut peer_mac: *mut qdf_mac_addr) -> u32 {
    let mut prefix: u32 = 0 as u32;
    let mut cm_ctx: *mut cnx_mgr = cm_get_cm_ctx_fl(vdev, ((b"wlan_cm_bss_peer_create_rsp\0".as_ptr()) as *const u8), (((80 as i32)) as u32));
    if (!(!(cm_ctx).is_null())) {
        return (((4 as i32)) as u32);
    }
    prefix = (((*(cm_ctx)).active_cm_id) & ((((251658240 as i32)) as u32)));
    if ((prefix) == ((((251658240 as i32)) as u32))) {
        return cm_roam_bss_peer_create_rsp(vdev, status, peer_mac);
    } else {
        return cm_bss_peer_create_rsp(vdev, status, peer_mac);
    }
    0 as u32
}

// source line 92
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_update_scan_mlme_info(mut vdev: *mut wlan_objmgr_vdev, mut resp: *mut wlan_cm_connect_resp) {
    let mut cm_ctx: *mut cnx_mgr = cm_get_cm_ctx_fl(vdev, ((b"wlan_cm_update_scan_mlme_info\0".as_ptr()) as *const u8), (((95 as i32)) as u32));
    if (!(!(cm_ctx).is_null())) {
        return;
    }
    cm_update_scan_mlme_info(cm_ctx, resp);
    return;
}

// source line 103
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_connect_rsp(mut vdev: *mut wlan_objmgr_vdev, mut resp: *mut wlan_cm_connect_resp) -> u32 {
    return cm_connect_rsp(vdev, resp);
}

// source line 109
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_bss_peer_delete_ind(mut vdev: *mut wlan_objmgr_vdev, mut peer_mac: *mut qdf_mac_addr) -> u32 {
    return cm_bss_peer_delete_req(vdev, peer_mac);
}

// source line 115
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_bss_peer_delete_rsp(mut vdev: *mut wlan_objmgr_vdev, mut status: u32) -> u32 {
    return cm_vdev_down_req(vdev, status);
}

// source line 121
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_disconnect_rsp(mut vdev: *mut wlan_objmgr_vdev, mut resp: *mut wlan_cm_discon_rsp) -> u32 {
    let mut prefix: u32 = 0 as u32;
    let mut cm_ctx: *mut cnx_mgr = cm_get_cm_ctx_fl(vdev, ((b"wlan_cm_disconnect_rsp\0".as_ptr()) as *const u8), (((125 as i32)) as u32));
    if (!(!(cm_ctx).is_null())) {
        return (((4 as i32)) as u32);
    }
    prefix = (((*(cm_ctx)).active_cm_id) & ((((251658240 as i32)) as u32)));
    if ((prefix) == ((((251658240 as i32)) as u32))) {
        return cm_roam_disconnect_rsp(vdev, resp);
    } else {
        return cm_disconnect_rsp(vdev, resp);
    }
    0 as u32
}

// source line 145
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_free_connect_req(mut connect_req: *mut wlan_cm_connect_req) {
    if (!(!(connect_req).is_null())) {
        return;
    }
    cm_free_connect_req(connect_req);
}

// source line 153
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_free_connect_resp(mut connect_rsp: *mut wlan_cm_connect_resp) {
    if (!(!(connect_rsp).is_null())) {
        return;
    }
    cm_free_connect_rsp(connect_rsp);
}

// source line 161
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_free_connect_req_param(mut req: *mut wlan_cm_connect_req) {
    if (!(!(req).is_null())) {
        return;
    }
    cm_free_connect_req_param(req);
}

// source line 169
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_set_max_connect_attempts(mut vdev: *mut wlan_objmgr_vdev, mut max_connect_attempts: u8) {
    cm_set_max_connect_attempts(vdev, max_connect_attempts);
}

// source line 175
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_set_max_connect_timeout(mut vdev: *mut wlan_objmgr_vdev, mut max_connect_timeout: u32) {
    cm_set_max_connect_timeout(vdev, max_connect_timeout);
}

// source line 181
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_is_vdev_connecting(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    return cm_is_vdev_connecting(vdev);
}

// source line 186
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_is_vdev_connected(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    return cm_is_vdev_connected(vdev);
}

// source line 191
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_is_vdev_active(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    return cm_is_vdev_active(vdev);
}

// source line 196
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_is_vdev_disconnecting(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    return cm_is_vdev_disconnecting(vdev);
}

// source line 201
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_is_vdev_disconnected(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    return cm_is_vdev_disconnected(vdev);
}

// source line 206
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_is_vdev_idle_due_to_link_switch(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    return cm_is_vdev_idle_due_to_link_switch(vdev);
}

// source line 211
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_is_vdev_roaming(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    return cm_is_vdev_roaming(vdev);
}

// source line 217
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_is_vdev_roam_started(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    return cm_is_vdev_roam_started(vdev);
}

// source line 222
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_is_vdev_roam_sync_inprogress(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    return cm_is_vdev_roam_sync_inprogress(vdev);
}

// source line 241
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_get_active_req_type(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    return cm_get_active_req_type(vdev);
}

// source line 246
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_get_active_connect_req(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_cm_vdev_connect_req) -> bool {
    return cm_get_active_connect_req(vdev, req);
}

// source line 253
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_get_active_connect_req_param(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_cm_connect_req) -> u32 {
    return cm_get_active_connect_req_param(vdev, req);
}

// source line 259
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_get_ext_hdl(mut vdev: *mut wlan_objmgr_vdev) -> *mut cm_ext_obj {
    return cm_get_ext_hdl_fl(vdev, ((b"wlan_cm_get_ext_hdl\0".as_ptr()) as *const u8), (((261 as i32)) as u32));
}

// source line 264
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_is_first_candidate_connect_attempt(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    return cm_is_first_candidate_connect_attempt(vdev);
}

// source line 269
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_is_link_switch_disconnect_resp(mut resp: *mut wlan_cm_discon_rsp) -> bool {
    return cm_is_link_switch_disconnect_resp(resp);
}

// source line 274
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_is_link_switch_connect_resp(mut resp: *mut wlan_cm_connect_resp) -> bool {
    return cm_is_link_switch_connect_resp(resp);
}

// source line 279
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_trigger_panic_on_cmd_timeout(mut vdev: *mut wlan_objmgr_vdev, mut reason: u32) {
    cm_trigger_panic_on_cmd_timeout(vdev, reason);
}

// source line 293
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_get_active_disconnect_req(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_cm_vdev_discon_req) -> bool {
    return cm_get_active_disconnect_req(vdev, req);
}

// source line 299
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_reason_code_to_str(mut reason: u32) -> *const u8 {
    if ((reason) > ((((65515 as i32)) as u32))) {
        return ((b"\0".as_ptr()) as *const u8);
    }
    match ((reason) as i128) {
        1 => '__kf_sw_1: {
            return ((b"REASON_UNSPEC_FAILURE\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"REASON_PREV_AUTH_NOT_VALID\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"REASON_DEAUTH_NETWORK_LEAVING\0".as_ptr()) as *const u8);
        },
        4 => '__kf_sw_1: {
            return ((b"REASON_DISASSOC_DUE_TO_INACTIVITY\0".as_ptr()) as *const u8);
        },
        5 => '__kf_sw_1: {
            return ((b"REASON_DISASSOC_AP_BUSY\0".as_ptr()) as *const u8);
        },
        6 => '__kf_sw_1: {
            return ((b"REASON_CLASS2_FRAME_FROM_NON_AUTH_STA\0".as_ptr()) as *const u8);
        },
        7 => '__kf_sw_1: {
            return ((b"REASON_CLASS3_FRAME_FROM_NON_ASSOC_STA\0".as_ptr()) as *const u8);
        },
        8 => '__kf_sw_1: {
            return ((b"REASON_DISASSOC_NETWORK_LEAVING\0".as_ptr()) as *const u8);
        },
        9 => '__kf_sw_1: {
            return ((b"REASON_STA_NOT_AUTHENTICATED\0".as_ptr()) as *const u8);
        },
        10 => '__kf_sw_1: {
            return ((b"REASON_BAD_PWR_CAPABILITY\0".as_ptr()) as *const u8);
        },
        11 => '__kf_sw_1: {
            return ((b"REASON_BAD_SUPPORTED_CHANNELS\0".as_ptr()) as *const u8);
        },
        12 => '__kf_sw_1: {
            return ((b"REASON_DISASSOC_BSS_TRANSITION\0".as_ptr()) as *const u8);
        },
        13 => '__kf_sw_1: {
            return ((b"REASON_INVALID_IE\0".as_ptr()) as *const u8);
        },
        14 => '__kf_sw_1: {
            return ((b"REASON_MIC_FAILURE\0".as_ptr()) as *const u8);
        },
        15 => '__kf_sw_1: {
            return ((b"REASON_4WAY_HANDSHAKE_TIMEOUT\0".as_ptr()) as *const u8);
        },
        16 => '__kf_sw_1: {
            return ((b"REASON_GROUP_KEY_UPDATE_TIMEOUT\0".as_ptr()) as *const u8);
        },
        17 => '__kf_sw_1: {
            return ((b"REASON_IN_4WAY_DIFFERS\0".as_ptr()) as *const u8);
        },
        18 => '__kf_sw_1: {
            return ((b"REASON_INVALID_GROUP_CIPHER\0".as_ptr()) as *const u8);
        },
        19 => '__kf_sw_1: {
            return ((b"REASON_INVALID_PAIRWISE_CIPHER\0".as_ptr()) as *const u8);
        },
        20 => '__kf_sw_1: {
            return ((b"REASON_INVALID_AKMP\0".as_ptr()) as *const u8);
        },
        21 => '__kf_sw_1: {
            return ((b"REASON_UNSUPPORTED_RSNE_VER\0".as_ptr()) as *const u8);
        },
        22 => '__kf_sw_1: {
            return ((b"REASON_INVALID_RSNE_CAPABILITIES\0".as_ptr()) as *const u8);
        },
        23 => '__kf_sw_1: {
            return ((b"REASON_1X_AUTH_FAILURE\0".as_ptr()) as *const u8);
        },
        24 => '__kf_sw_1: {
            return ((b"REASON_CIPHER_SUITE_REJECTED\0".as_ptr()) as *const u8);
        },
        25 => '__kf_sw_1: {
            return ((b"REASON_TDLS_PEER_UNREACHABLE\0".as_ptr()) as *const u8);
        },
        26 => '__kf_sw_1: {
            return ((b"REASON_TDLS_UNSPEC\0".as_ptr()) as *const u8);
        },
        27 => '__kf_sw_1: {
            return ((b"REASON_DISASSOC_SSP_REQUESTED\0".as_ptr()) as *const u8);
        },
        28 => '__kf_sw_1: {
            return ((b"REASON_NO_SSP_ROAMING_AGREEMENT\0".as_ptr()) as *const u8);
        },
        29 => '__kf_sw_1: {
            return ((b"REASON_BAD_CIPHER_OR_AKM\0".as_ptr()) as *const u8);
        },
        30 => '__kf_sw_1: {
            return ((b"REASON_LOCATION_NOT_AUTHORIZED\0".as_ptr()) as *const u8);
        },
        31 => '__kf_sw_1: {
            return ((b"REASON_SERVICE_CHANGE_PRECLUDES_TS\0".as_ptr()) as *const u8);
        },
        32 => '__kf_sw_1: {
            return ((b"REASON_QOS_UNSPECIFIED\0".as_ptr()) as *const u8);
        },
        33 => '__kf_sw_1: {
            return ((b"REASON_NO_BANDWIDTH\0".as_ptr()) as *const u8);
        },
        34 => '__kf_sw_1: {
            return ((b"REASON_XS_UNACKED_FRAMES\0".as_ptr()) as *const u8);
        },
        35 => '__kf_sw_1: {
            return ((b"REASON_EXCEEDED_TXOP\0".as_ptr()) as *const u8);
        },
        36 => '__kf_sw_1: {
            return ((b"REASON_STA_LEAVING\0".as_ptr()) as *const u8);
        },
        37 => '__kf_sw_1: {
            return ((b"REASON_END_TS_BA_DLS\0".as_ptr()) as *const u8);
        },
        38 => '__kf_sw_1: {
            return ((b"REASON_UNKNOWN_TS_BA\0".as_ptr()) as *const u8);
        },
        39 => '__kf_sw_1: {
            return ((b"REASON_TIMEDOUT\0".as_ptr()) as *const u8);
        },
        45 => '__kf_sw_1: {
            return ((b"REASON_PEERKEY_MISMATCH\0".as_ptr()) as *const u8);
        },
        46 => '__kf_sw_1: {
            return ((b"REASON_AUTHORIZED_ACCESS_LIMIT_REACHED\0".as_ptr()) as *const u8);
        },
        47 => '__kf_sw_1: {
            return ((b"REASON_EXTERNAL_SERVICE_REQUIREMENTS\0".as_ptr()) as *const u8);
        },
        48 => '__kf_sw_1: {
            return ((b"REASON_INVALID_FT_ACTION_FRAME_COUNT\0".as_ptr()) as *const u8);
        },
        49 => '__kf_sw_1: {
            return ((b"REASON_INVALID_PMKID\0".as_ptr()) as *const u8);
        },
        50 => '__kf_sw_1: {
            return ((b"REASON_INVALID_MDE\0".as_ptr()) as *const u8);
        },
        51 => '__kf_sw_1: {
            return ((b"REASON_INVALID_FTE\0".as_ptr()) as *const u8);
        },
        52 => '__kf_sw_1: {
            return ((b"REASON_MESH_PEERING_CANCELLED\0".as_ptr()) as *const u8);
        },
        53 => '__kf_sw_1: {
            return ((b"REASON_MESH_MAX_PEERS\0".as_ptr()) as *const u8);
        },
        54 => '__kf_sw_1: {
            return ((b"REASON_MESH_CONFIG_POLICY_VIOLATION\0".as_ptr()) as *const u8);
        },
        55 => '__kf_sw_1: {
            return ((b"REASON_MESH_CLOSE_RCVD\0".as_ptr()) as *const u8);
        },
        56 => '__kf_sw_1: {
            return ((b"REASON_MESH_MAX_RETRIES\0".as_ptr()) as *const u8);
        },
        57 => '__kf_sw_1: {
            return ((b"REASON_MESH_CONFIRM_TIMEOUT\0".as_ptr()) as *const u8);
        },
        58 => '__kf_sw_1: {
            return ((b"REASON_MESH_INVALID_GTK\0".as_ptr()) as *const u8);
        },
        59 => '__kf_sw_1: {
            return ((b"REASON_MESH_INCONSISTENT_PARAMS\0".as_ptr()) as *const u8);
        },
        60 => '__kf_sw_1: {
            return ((b"REASON_MESH_INVALID_SECURITY_CAP\0".as_ptr()) as *const u8);
        },
        61 => '__kf_sw_1: {
            return ((b"REASON_MESH_PATH_ERROR_NO_PROXY_INFO\0".as_ptr()) as *const u8);
        },
        62 => '__kf_sw_1: {
            return ((b"REASON_MESH_PATH_ERROR_NO_FORWARDING_INFO\0".as_ptr()) as *const u8);
        },
        63 => '__kf_sw_1: {
            return ((b"REASON_MESH_PATH_ERROR_DEST_UNREACHABLE\0".as_ptr()) as *const u8);
        },
        64 => '__kf_sw_1: {
            return ((b"REASON_MAC_ADDRESS_ALREADY_EXISTS_IN_MBSS\0".as_ptr()) as *const u8);
        },
        65 => '__kf_sw_1: {
            return ((b"REASON_MESH_CHANNEL_SWITCH_REGULATORY_REQ\0".as_ptr()) as *const u8);
        },
        66 => '__kf_sw_1: {
            return ((b"REASON_MESH_CHANNEL_SWITCH_UNSPECIFIED\0".as_ptr()) as *const u8);
        },
        71 => '__kf_sw_1: {
            return ((b"REASON_POOR_RSSI_CONDITIONS\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"Unknown\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 373
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_hw_mode_change_resp(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut cm_id: u32, mut status: u32) {
    let mut prefix: u32 = ((cm_id) & ((((251658240 as i32)) as u32)));
    if ((prefix) == ((((251658240 as i32)) as u32))) {
        cm_reassoc_hw_mode_change_resp(pdev, vdev_id, cm_id, status);
    } else {
        cm_hw_mode_change_resp(pdev, vdev_id, cm_id, status);
    }
}

// source line 387
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_bearer_switch_resp(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut cm_id: u32, mut status: u32) {
    cm_bearer_switch_resp(psoc, vdev_id, cm_id, status);
}

// source line 430
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_get_rnr(mut vdev: *mut wlan_objmgr_vdev, mut cm_id: u32, mut rnr: *mut reduced_neighbor_report) -> u32 {
    let mut op_mode: u32 = wlan_vdev_mlme_get_opmode(vdev);
    if ((((op_mode) != ((0 as u32)))) && (((op_mode) != ((((2 as i32)) as u32))))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d Invalid mode %d\0".as_ptr()) as *const u8), ((b"wlan_cm_get_rnr\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), op_mode);
        return (((11 as i32)) as u32);
    }
    return cm_get_rnr(vdev, cm_id, rnr);
}

// source line 445
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_get_curr_candidate_entry(mut vdev: *mut wlan_objmgr_vdev, mut cm_id: u32) -> *mut scan_cache_entry {
    return cm_get_curr_candidate_entry(vdev, cm_id);
}

// source line 452
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_connect_resp_fill_mld_addr_from_cm_id(mut vdev: *mut wlan_objmgr_vdev, mut cm_id: u32, mut rsp: *mut wlan_cm_connect_resp) {
    cm_connect_resp_fill_mld_addr_from_cm_id(vdev, cm_id, rsp);
    return;
}

// source line 461
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_connect_resp_fill_mld_addr_from_vdev_id(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut entry: *mut scan_cache_entry, mut rsp: *mut wlan_cm_connect_resp) {
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((77 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return;
    }
    cm_connect_resp_fill_mld_addr_from_candidate(vdev, entry, rsp);
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
}

// source line 479
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_disc_cont_after_rso_stop(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_cm_vdev_discon_req) -> u32 {
    return cm_handle_rso_stop_rsp(vdev, req);
}

// source line 486
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_sta_set_chan_param(mut vdev: *mut wlan_objmgr_vdev, mut ch_freq: u32, mut ori_bw: u32, mut ori_punc: u16, mut ccfs0: u8, mut ccfs1: u8, mut chan_param: *mut ch_params) -> u32 {
    let mut primary_puncture_bitmap: u16 = (0 as u16);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut chan_list: reg_channel_list = core::mem::zeroed::<reg_channel_list>();
    let mut sec_ch_2g_freq: u32 = (0 as u32);
    let mut center_freq_320: u32 = (0 as u32);
    let mut center_freq_40: u32 = (0 as u32);
    let mut band_mask: u8 = 0 as u8;
    let mut new_punc: u16 = (0 as u16);
    if (((!(!(vdev).is_null()))) || ((!(!(chan_param).is_null())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid input parameters\0".as_ptr()) as *const u8), ((b"wlan_cm_sta_set_chan_param\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid pdev\0".as_ptr()) as *const u8), ((b"wlan_cm_sta_set_chan_param\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((ori_bw) == ((((7 as i32)) as u32))) {
        if wlan_reg_is_6ghz_chan_freq(((ch_freq) as u16)) {
            band_mask = (((4 as u64)) as u8);
        } else {
            band_mask = (((2 as u64)) as u8);
        }
        center_freq_320 = wlan_reg_chan_band_to_freq(pdev, ccfs1, band_mask);
    } else {
        if ((ori_bw) == ((((1 as i32)) as u32))) {
            if wlan_reg_is_24ghz_ch_freq(ch_freq) {
                band_mask = (((1 as u64)) as u8);
                center_freq_40 = wlan_reg_chan_band_to_freq(pdev, ccfs0, band_mask);
                if ((center_freq_40) == (((ch_freq).wrapping_add((((10 as i32)) as u32))))) {
                    sec_ch_2g_freq = ((ch_freq).wrapping_add((((20 as i32)) as u32)));
                }
                if ((center_freq_40) == (((ch_freq).wrapping_sub((((10 as i32)) as u32))))) {
                    sec_ch_2g_freq = ((ch_freq).wrapping_sub((((20 as i32)) as u32)));
                }
            }
        }
    }
    wlan_reg_extract_puncture_by_bw(ori_bw, ori_punc, ch_freq, center_freq_320, (0 as u32), (((&raw mut (primary_puncture_bitmap))) as *mut u16));
    if (primary_puncture_bitmap) != 0 {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sta vdev %d freq %d RX bw %d puncture 0x%x primary chan is punctured\0".as_ptr()) as *const u8), ((b"wlan_cm_sta_set_chan_param\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), ch_freq, ori_bw, ((ori_punc) as i32));
        return (((5 as i32)) as u32);
    }
    if (((*(chan_param)).ch_width) != ((((7 as i32)) as u32))) {
        center_freq_320 = (0 as u32);
    }
    qdf_mem_zero((((((&raw mut (chan_list))) as *mut reg_channel_list)) as *mut core::ffi::c_void), (((52u64)) as u32));
    wlan_reg_fill_channel_list_for_pwrmode(pdev, ch_freq, sec_ch_2g_freq, (*(chan_param)).ch_width, center_freq_320, (((&raw mut (chan_list))) as *mut reg_channel_list), (0 as i32), ((1 as i32)) != 0);
    (*(chan_param)) = (*((((&raw mut (chan_list).chan_param)) as *mut ch_params)).wrapping_offset(((0 as i32)) as isize));
    if (((*(chan_param)).ch_width) == (ori_bw)) {
        new_punc = ori_punc;
    } else {
        wlan_reg_extract_puncture_by_bw(ori_bw, ori_punc, ch_freq, (*(chan_param)).mhz_freq_seg1, (*(chan_param)).ch_width, (((&raw mut (new_punc))) as *mut u16));
    }
    (*(chan_param)).reg_punc_bitmap = new_punc;
    return (0 as u32);
}

// source line 564
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_sta_update_bw_puncture(mut vdev: *mut wlan_objmgr_vdev, mut peer_mac: *mut u8, mut ori_punc: u16, mut ori_bw: u32, mut ccfs0: u8, mut ccfs1: u8, mut new_bw: u32) -> u32 {
    let mut des_chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut ch_param: ch_params = core::mem::zeroed::<ch_params>();
    let mut bw_puncture: u32 = (0 as u32);
    let mut status: u32 = (((4 as i32)) as u32);
    if (((!(!(vdev).is_null()))) || ((!(!(peer_mac).is_null())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid input parameters\0".as_ptr()) as *const u8), ((b"wlan_cm_sta_update_bw_puncture\0".as_ptr()) as *const u8));
        return status;
    }
    des_chan = wlan_vdev_mlme_get_des_chan(vdev);
    if (!(!(des_chan).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid des chan\0".as_ptr()) as *const u8), ((b"wlan_cm_sta_update_bw_puncture\0".as_ptr()) as *const u8));
        return status;
    }
    qdf_mem_zero((((((&raw mut (ch_param))) as *mut ch_params)) as *mut core::ffi::c_void), (((24u64)) as u32));
    (ch_param).ch_width = new_bw;
    status = wlan_cm_sta_set_chan_param(vdev, (((*(des_chan)).ch_freq) as u32), ori_bw, ori_punc, ccfs0, ccfs1, (((&raw mut (ch_param))) as *mut ch_params));
    if (((0 as u32)) != (status)) {
        return status;
    }
    if (((((((*(des_chan)).puncture_bitmap) as i32)) == ((((ch_param).reg_punc_bitmap) as i32)))) && ((((*(des_chan)).ch_width) == ((ch_param).ch_width)))) {
        return (((4 as i32)) as u32);
    }
    (*(des_chan)).ch_freq_seg1 = (ch_param).center_freq_seg0;
    (*(des_chan)).ch_freq_seg2 = (ch_param).center_freq_seg1;
    (*(des_chan)).ch_cfreq1 = (ch_param).mhz_freq_seg0;
    (*(des_chan)).ch_cfreq2 = (ch_param).mhz_freq_seg1;
    (*(des_chan)).puncture_bitmap = (ch_param).reg_punc_bitmap;
    (*(des_chan)).ch_width = (ch_param).ch_width;
    __qdf_trace_noop((((104 as i32)) as u32), ((b"sta vdev %d freq %d bw %d puncture 0x%x ch_cfreq1 %d ch_cfreq2 %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), (((*(des_chan)).ch_freq) as i32), (*(des_chan)).ch_width, (((*(des_chan)).puncture_bitmap) as i32), (*(des_chan)).ch_cfreq1, (*(des_chan)).ch_cfreq2);
    {
        { let __old = bw_puncture; let __nv = (__old & ((((!((255 as i32)))) as u32))); bw_puncture = __nv; __nv };
        { let __old = bw_puncture; let __nv = (__old | ((((*(des_chan)).ch_width) & ((((255 as i32)) as u32))))); bw_puncture = __nv; __nv };
    }
    {
        { let __old = bw_puncture; let __nv = (__old & ((((!((16776960 as i32)))) as u32))); bw_puncture = __nv; __nv };
        { let __old = bw_puncture; let __nv = (__old | ((((((((((*(des_chan)).puncture_bitmap) as i32)) & ((65535 as i32)))) << (((8 as i32)) as u32))) as u32))); bw_puncture = __nv; __nv };
    }
    return wlan_util_vdev_peer_set_param_send(vdev, peer_mac, (0 as u32), bw_puncture);
}

// source line 618
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_check_mlo_roam_auth_status(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    return mlo_roam_is_auth_status_connected(wlan_vdev_get_psoc(vdev), wlan_vdev_get_id(vdev));
}

// source line 626
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_bss_mlo_type(mut psoc: *mut wlan_objmgr_psoc, mut entry: *mut scan_cache_entry, mut scan_list: *mut qdf_list_s) -> u32 {
    return cm_bss_mlo_type(psoc, entry, scan_list);
}

