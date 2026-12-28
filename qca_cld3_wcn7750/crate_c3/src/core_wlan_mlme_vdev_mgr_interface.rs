// ===========================================================================
// LAYER 1: Module Core Logic — wlan_mlme_vdev_mgr_interface
// Source: qcom/opensource/wlan/qcacld-3.0/components/mlme/core/src/wlan_mlme_vdev_mgr_interface.c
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
    pub static mut sta_mlme_ops: vdev_mlme_ops = unsafe { { let mut __init: vdev_mlme_ops = core::mem::zeroed();
__init.mlme_vdev_start_send = Some(sta_mlme_vdev_start_send);
__init.mlme_vdev_restart_send = Some(sta_mlme_vdev_restart_send);
__init.mlme_vdev_start_continue = Some(sta_mlme_start_continue);
__init.mlme_vdev_start_req_failed = Some(sta_mlme_vdev_start_req_failed);
__init.mlme_vdev_sta_conn_start = Some(sta_mlme_vdev_start_connection);
__init.mlme_vdev_up_send = Some(sta_mlme_vdev_up_send);
__init.mlme_vdev_notify_up_complete = Some(sta_mlme_vdev_notify_up_complete);
__init.mlme_vdev_notify_roam_start = Some(sta_mlme_vdev_notify_roam_start);
__init.mlme_vdev_disconnect_peers = Some(sta_mlme_vdev_disconnect_bss);
__init.mlme_vdev_stop_send = Some(sta_mlme_vdev_stop_send);
__init.mlme_vdev_stop_continue = Some(vdevmgr_mlme_stop_continue);
__init.mlme_vdev_down_send = Some(vdevmgr_mlme_vdev_down_send);
__init.mlme_vdev_notify_down_complete = Some(vdevmgr_notify_down_complete);
__init.mlme_vdev_ext_stop_rsp = Some(vdevmgr_vdev_stop_rsp_handle);
__init.mlme_vdev_ext_start_rsp = Some(vdevmgr_vdev_start_rsp_handle);
__init.mlme_vdev_sta_disconn_start = Some(sta_mlme_vdev_sta_disconnect_start);
__init.mlme_vdev_ext_peer_delete_all_rsp = Some(vdevmgr_vdev_peer_delete_all_rsp_handle);
__init.mlme_vdev_reconfig_notify = Some(vdevmgr_vdev_reconfig_notify);
__init.mlme_vdev_reconfig_timer_complete = Some(vdevmgr_vdev_reconfig_timer_complete);
__init.mlme_vdev_reconfig_notify_standby = Some(vdevmgr_vdev_reconfig_notify_standby);
__init } };
    pub static mut ap_mlme_ops: vdev_mlme_ops = unsafe { { let mut __init: vdev_mlme_ops = core::mem::zeroed();
__init.mlme_vdev_start_send = Some(ap_mlme_vdev_start_send);
__init.mlme_vdev_restart_send = Some(ap_mlme_vdev_restart_send);
__init.mlme_vdev_stop_start_send = Some(ap_mlme_vdev_stop_start_send);
__init.mlme_vdev_start_continue = Some(ap_mlme_start_continue);
__init.mlme_vdev_start_req_failed = Some(ap_mlme_vdev_start_req_failed);
__init.mlme_vdev_up_send = Some(ap_mlme_vdev_up_send);
__init.mlme_vdev_notify_up_complete = Some(ap_mlme_vdev_notify_up_complete);
__init.mlme_vdev_update_beacon = Some(ap_mlme_vdev_update_beacon);
__init.mlme_vdev_disconnect_peers = Some(ap_mlme_vdev_disconnect_peers);
__init.mlme_vdev_dfs_cac_timer_stop = Some(ap_vdev_dfs_cac_timer_stop);
__init.mlme_vdev_stop_send = Some(ap_mlme_vdev_stop_send);
__init.mlme_vdev_stop_continue = Some(vdevmgr_mlme_stop_continue);
__init.mlme_vdev_down_send = Some(vdevmgr_mlme_vdev_down_send);
__init.mlme_vdev_notify_down_complete = Some(vdevmgr_notify_down_complete);
__init.mlme_vdev_is_newchan_no_cac = Some(ap_mlme_vdev_is_newchan_no_cac);
__init.mlme_vdev_ext_stop_rsp = Some(vdevmgr_vdev_stop_rsp_handle);
__init.mlme_vdev_ext_start_rsp = Some(vdevmgr_vdev_start_rsp_handle);
__init.mlme_vdev_ext_peer_delete_all_rsp = Some(vdevmgr_vdev_peer_delete_all_rsp_handle);
__init.mlme_vdev_csa_complete = Some(ap_mlme_vdev_csa_complete);
__init } };
    pub static mut mon_mlme_ops: vdev_mlme_ops = unsafe { { let mut __init: vdev_mlme_ops = core::mem::zeroed();
__init.mlme_vdev_start_send = Some(mon_mlme_vdev_start_restart_send);
__init.mlme_vdev_restart_send = Some(mon_mlme_vdev_start_restart_send);
__init.mlme_vdev_start_continue = Some(mon_mlme_start_continue);
__init.mlme_vdev_up_send = Some(mon_mlme_vdev_up_send);
__init.mlme_vdev_disconnect_peers = Some(mon_mlme_vdev_disconnect_peers);
__init.mlme_vdev_stop_send = Some(mon_mlme_vdev_stop_send);
__init.mlme_vdev_down_send = Some(mon_mlme_vdev_down_send);
__init.mlme_vdev_ext_stop_rsp = Some(mon_mlme_vdev_stop_resp);
__init.mlme_vdev_ext_start_rsp = Some(vdevmgr_vdev_start_rsp_handle);
__init.mlme_vdev_init_down = Some(mon_mlme_vdev_down);
__init } };
    pub static mut ext_ops: mlme_ext_ops = unsafe { { let mut __init: mlme_ext_ops = core::mem::zeroed();
__init.mlme_psoc_ext_hdl_create = Some(psoc_mlme_ext_hdl_create);
__init.mlme_psoc_ext_hdl_destroy = Some(psoc_mlme_ext_hdl_destroy);
__init.mlme_vdev_ext_hdl_create = Some(vdevmgr_mlme_ext_hdl_create);
__init.mlme_vdev_ext_hdl_destroy = Some(vdevmgr_mlme_ext_hdl_destroy);
__init.mlme_vdev_ext_hdl_post_create = Some(vdevmgr_mlme_ext_post_hdl_create);
__init.mlme_vdev_ext_delete_rsp = Some(vdevmgr_vdev_delete_rsp_handle);
__init.mlme_cm_ext_hdl_create_cb = Some(cm_ext_hdl_create);
__init.mlme_cm_ext_hdl_destroy_cb = Some(cm_ext_hdl_destroy);
__init.mlme_cm_ext_connect_start_ind_cb = Some(cm_connect_start_ind);
__init.mlme_cm_ext_connect_req_cb = Some(cm_handle_connect_req);
__init.mlme_cm_ext_bss_peer_create_req_cb = Some(cm_send_bss_peer_create_req);
__init.mlme_cm_ext_connect_complete_ind_cb = Some(cm_connect_complete_ind);
__init.mlme_cm_ext_disconnect_start_ind_cb = Some(cm_disconnect_start_ind);
__init.mlme_cm_ext_disconnect_req_cb = Some(cm_handle_disconnect_req);
__init.mlme_cm_ext_bss_peer_delete_req_cb = Some(cm_send_bss_peer_delete_req);
__init.mlme_cm_ext_force_bss_peer_delete_req_cb = Some(cm_send_force_bss_peer_delete_req);
__init.mlme_cm_ext_disconnect_complete_ind_cb = Some(cm_disconnect_complete_ind);
__init.mlme_cm_ext_vdev_down_req_cb = Some(cm_send_vdev_down_req);
__init.mlme_cm_ext_reassoc_req_cb = Some(cm_handle_reassoc_req);
__init.mlme_cm_ext_roam_start_ind_cb = Some(cm_handle_roam_start);
__init.mlme_psoc_ext_hdl_enable = Some(psoc_mlme_ext_hdl_enable);
__init.mlme_psoc_ext_hdl_disable = Some(psoc_mlme_ext_hdl_disable);
__init.mlme_vdev_send_set_mac_addr = Some(vdevmgr_mlme_vdev_send_set_mac_addr);
__init.mlme_cm_ext_rso_stop_cb = Some(cm_send_rso_stop);
__init } };
    pub static mut mlo_ext_ops: mlo_mlme_ext_ops = unsafe { { let mut __init: mlo_mlme_ext_ops = core::mem::zeroed();
__init.mlo_mlme_ext_peer_create = Some(lim_mlo_proc_assoc_req_frm);
__init.mlo_mlme_ext_peer_delete = Some(lim_mlo_cleanup_partner_peer);
__init.mlo_mlme_ext_peer_assoc_fail = Some(lim_mlo_ap_sta_assoc_fail);
__init.mlo_mlme_ext_assoc_resp = Some(lim_mlo_ap_sta_assoc_suc);
__init.mlo_mlme_ext_handle_sta_csa_param = Some(lim_handle_mlo_sta_csa_param);
__init.mlo_mlme_ext_teardown_tdls = Some(wlan_tdls_teardown_links_for_non_dbs);
__init } };
}
use __globals::sta_mlme_ops;
use __globals::ap_mlme_ops;
use __globals::mon_mlme_ops;
use __globals::ext_ops;
use __globals::mlo_ext_ops;

// source line 65
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_is_vdev_in_beaconning_mode(mut vdev_opmode: u32) -> bool {
    match ((vdev_opmode) as i128) {
        1 | 3 | 5 | 11 => '__kf_sw_1: {
            return ((1 as i32)) != 0;
        },
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
    }
    false
}

// source line 83
unsafe extern "C" fn mlme_get_global_ops() -> *mut mlme_ext_ops {
    return (((&raw mut (ext_ops))) as *mut mlme_ext_ops);
}

// source line 88
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_register_mlme_ext_ops() -> u32 {
    mlme_set_ops_register_cb(Some(mlme_get_global_ops));
    cm_utf_set_mlme_ops(mlme_get_global_ops());
    return (0 as u32);
}

// source line 98
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_register_mlo_ext_ops() -> u32 {
    let mut status: u32 = 0 as u32;
    let mut mlo_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    if (!(!(mlo_ctx).is_null())) {
        return (((16 as i32)) as u32);
    }
    mlo_reg_mlme_ext_cb(mlo_ctx, (((&raw mut (mlo_ext_ops))) as *mut mlo_mlme_ext_ops));
    status = mlo_mgr_register_link_switch_notifier((0 as u32), Some(wlan_cm_link_switch_notif_cb));
    if ((status) == ((((11 as i32)) as u32))) {
        status = (0 as u32);
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Link switch not supported\0".as_ptr()) as *const u8));
    } else {
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register link switch notifier for mlme!\0".as_ptr()) as *const u8), ((b"mlme_register_mlo_ext_ops\0".as_ptr()) as *const u8));
        }
    }
    return status;
}

// source line 120
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_unregister_mlo_ext_ops() -> u32 {
    let mut mlo_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    if !(mlo_ctx).is_null() {
        mlo_unreg_mlme_ext_cb(mlo_ctx);
    }
    return (0 as u32);
}

// source line 148
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_register_vdev_mgr_ops(mut vdev_mlme: *mut vdev_mlme_obj) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (*(vdev_mlme)).vdev;
    if mlme_is_vdev_in_beaconning_mode(((*(vdev)).vdev_mlme).vdev_opmode) {
        (*(vdev_mlme)).ops = (((&raw mut (ap_mlme_ops))) as *mut vdev_mlme_ops);
    } else {
        if ((((((*(vdev)).vdev_mlme).vdev_opmode) == ((((6 as i32)) as u32)))) || (((((*(vdev)).vdev_mlme).vdev_opmode) == ((((17 as i32)) as u32))))) {
            (*(vdev_mlme)).ops = (((&raw mut (mon_mlme_ops))) as *mut vdev_mlme_ops);
        } else {
            (*(vdev_mlme)).ops = (((&raw mut (sta_mlme_ops))) as *mut vdev_mlme_ops);
        }
    }
    return (0 as u32);
}

// source line 173
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_unregister_vdev_mgr_ops(mut vdev_mlme: *mut vdev_mlme_obj) -> u32 {
    return (0 as u32);
}

// source line 188
unsafe extern "C" fn sta_mlme_vdev_start_send(mut vdev_mlme: *mut vdev_mlme_obj, mut event_data_len: u16, mut event_data: *mut core::ffi::c_void) -> u32 {
    __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev id = %d \0".as_ptr()) as *const u8), ((((*((*(vdev_mlme)).vdev)).vdev_objmgr).vdev_id) as i32));
    return lim_sta_mlme_vdev_start_send(vdev_mlme, event_data_len, event_data);
}

// source line 208
unsafe extern "C" fn sta_mlme_start_continue(mut vdev_mlme: *mut vdev_mlme_obj, mut data_len: u16, mut data: *mut core::ffi::c_void) -> u32 {
    __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev id = %d \0".as_ptr()) as *const u8), ((((*((*(vdev_mlme)).vdev)).vdev_objmgr).vdev_id) as i32));
    return wma_sta_mlme_vdev_start_continue(vdev_mlme, data_len, data);
}

// source line 226
unsafe extern "C" fn sta_mlme_vdev_restart_send(mut vdev_mlme: *mut vdev_mlme_obj, mut event_data_len: u16, mut event_data: *mut core::ffi::c_void) -> u32 {
    __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev id = %d \0".as_ptr()) as *const u8), ((((*((*(vdev_mlme)).vdev)).vdev_objmgr).vdev_id) as i32));
    return lim_sta_mlme_vdev_restart_send(vdev_mlme, event_data_len, event_data);
}

// source line 246
unsafe extern "C" fn sta_mlme_vdev_start_req_failed(mut vdev_mlme: *mut vdev_mlme_obj, mut data_len: u16, mut data: *mut core::ffi::c_void) -> u32 {
    __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev id = %d \0".as_ptr()) as *const u8), ((((*((*(vdev_mlme)).vdev)).vdev_objmgr).vdev_id) as i32));
    return lim_sta_mlme_vdev_req_fail(vdev_mlme, data_len, data);
}

// source line 265
unsafe extern "C" fn sta_mlme_vdev_start_connection(mut vdev_mlme: *mut vdev_mlme_obj, mut event_data_len: u16, mut event_data: *mut core::ffi::c_void) -> u32 {
    __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev id = %d \0".as_ptr()) as *const u8), ((((*((*(vdev_mlme)).vdev)).vdev_objmgr).vdev_id) as i32));
    return (0 as u32);
}

// source line 275
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_sr_is_enable(mut vdev: *mut wlan_objmgr_vdev) -> i32 {
    let mut sr_ctrl: u8 = wlan_vdev_mlme_get_sr_ctrl(vdev);
    return (((((((!((sr_ctrl) != 0))) || ((!((((((sr_ctrl) as i32)) & ((2 as i32)))) != 0))))) || ((((((sr_ctrl) as i32)) & ((8 as i32)))) != 0))) as i32);
}

// source line 295
unsafe extern "C" fn mlme_sr_handle_conc(mut vdev: *mut wlan_objmgr_vdev, mut conc_vdev: *mut wlan_objmgr_vdev, mut en_sr_curr_vdev: bool) {
    let mut val: u32 = (0 as u32);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    let mut sr_tx_ops: *mut wlan_lmac_if_spatial_reuse_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_spatial_reuse_tx_ops);
    let mut conc_vdev_id: u8 = wlan_vdev_get_id(conc_vdev);
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"mlme_sr_handle_conc\0".as_ptr()) as *const u8));
        return;
    }
    psoc = wlan_vdev_get_psoc(vdev);
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"mlme_sr_handle_conc\0".as_ptr()) as *const u8));
        return;
    }
    sr_tx_ops = (((&raw mut (*(tx_ops)).spatial_reuse_tx_ops)) as *mut wlan_lmac_if_spatial_reuse_tx_ops);
    if en_sr_curr_vdev {
        wlan_vdev_mlme_set_sr_disable_due_conc(vdev, ((1 as i32)) != 0);
        wlan_vdev_mlme_set_sr_disable_due_conc(conc_vdev, ((1 as i32)) != 0);
        if (!(wlan_vdev_mlme_get_he_spr_enabled(conc_vdev))) {
            return;
        }
        if (mlme_sr_is_enable(conc_vdev)) != 0 {
            if ((*(sr_tx_ops)).target_if_sr_update).is_some() {
                (((*(sr_tx_ops)).target_if_sr_update).unwrap_unchecked())(pdev, conc_vdev_id, val);
            }
            wlan_spatial_reuse_osif_event(conc_vdev, (0 as u32), (((1 as i32)) as u32));
        }
    } else {
        if wlan_vdev_mlme_is_sr_disable_due_conc(conc_vdev) {
            wlan_vdev_mlme_set_sr_disable_due_conc(conc_vdev, ((0 as i32)) != 0);
            if (!(wlan_vdev_mlme_get_he_spr_enabled(conc_vdev))) {
                return;
            }
            if (mlme_sr_is_enable(conc_vdev)) != 0 {
                wlan_mlme_update_sr_data(conc_vdev, (((((&raw mut (val))) as *mut u32)) as *mut i32), (0 as i32), (0 as i32), ((1 as i32)) != 0);
                if ((*(sr_tx_ops)).target_if_sr_update).is_some() {
                    (((*(sr_tx_ops)).target_if_sr_update).unwrap_unchecked())(pdev, conc_vdev_id, val);
                }
                wlan_spatial_reuse_osif_event(conc_vdev, (((1 as i32)) as u32), (((1 as i32)) as u32));
            } else {
                __qdf_trace_noop((((104 as i32)) as u32), ((b"SR Disabled in SR Control\0".as_ptr()) as *const u8));
            }
        }
    }
}

// source line 357
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_sr_update(mut vdev: *mut wlan_objmgr_vdev, mut enable: bool) {
    let mut conc_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    let mut conc_vdev_id: u32 = 0 as u32;
    let mut val: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    let mut mac_id: u8 = 0 as u8;
    '__lbl_err: {
        val = (0 as u32);
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"mlme_sr_update\0".as_ptr()) as *const u8));
            return;
        }
        vdev_id = wlan_vdev_get_id(vdev);
        pdev = wlan_vdev_get_pdev(vdev);
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"mlme_sr_update\0".as_ptr()) as *const u8));
            return;
        }
        psoc = wlan_vdev_get_psoc(vdev);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"mlme_sr_update\0".as_ptr()) as *const u8));
            return;
        }
        policy_mgr_get_mac_id_by_session_id(psoc, vdev_id, (((&raw mut (mac_id))) as *mut u8));
        conc_vdev_id = policy_mgr_get_conc_vdev_on_same_mac(psoc, ((vdev_id) as u32), mac_id);
        if ((((conc_vdev_id) != ((((255 as i32)) as u32)))) && ((!(policy_mgr_sr_same_mac_conc_enabled(psoc))))) {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"SR with concurrency is not allowed\0".as_ptr()) as *const u8));
            conc_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, ((conc_vdev_id) as u8), (((1 as i32)) as u32));
            if (!(!(conc_vdev).is_null())) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Can't get vdev by vdev_id:%d\0".as_ptr()) as *const u8), ((b"mlme_sr_update\0".as_ptr()) as *const u8), conc_vdev_id);
            } else {
                mlme_sr_handle_conc(vdev, conc_vdev, enable);
                wlan_objmgr_vdev_release_ref(conc_vdev, (((1 as i32)) as u32));
                break '__lbl_err;
            }
        }
        if (!(wlan_vdev_mlme_get_he_spr_enabled(vdev))) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Spatial Reuse disabled for vdev_id: %d\0".as_ptr()) as *const u8), ((b"mlme_sr_update\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            break '__lbl_err;
        }
        if (mlme_sr_is_enable(vdev)) != 0 {
            if enable {
                wlan_mlme_update_sr_data(vdev, (((((&raw mut (val))) as *mut u32)) as *mut i32), (0 as i32), (0 as i32), ((1 as i32)) != 0);
            } else {
                wlan_vdev_mlme_set_he_spr_enabled(vdev, ((0 as i32)) != 0);
                wlan_vdev_mlme_set_sr_ctrl(vdev, (0 as u8));
                wlan_vdev_mlme_set_non_srg_pd_offset(vdev, (0 as u8));
            }
            __qdf_trace_noop((((104 as i32)) as u32), ((b"SR param val: %x, Enable: %x\0".as_ptr()) as *const u8), val, ((enable) as i32));
            tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
            if ((!(tx_ops).is_null()) && ((((*(tx_ops)).spatial_reuse_tx_ops).target_if_sr_update).is_some())) {
                ((((*(tx_ops)).spatial_reuse_tx_ops).target_if_sr_update).unwrap_unchecked())(pdev, vdev_id, val);
            }
        } else {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"Spatial reuse is disabled in SR control\0".as_ptr()) as *const u8));
        }
    } // label: err
    return;
}

// source line 449
unsafe extern "C" fn sta_mlme_vdev_up_send(mut vdev_mlme: *mut vdev_mlme_obj, mut event_data_len: u16, mut event_data: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev id = %d \0".as_ptr()) as *const u8), ((((*((*(vdev_mlme)).vdev)).vdev_objmgr).vdev_id) as i32));
    status = wma_sta_vdev_up_send(vdev_mlme, event_data_len, event_data);
    if (((0 as u32)) == (status)) {
        mlme_sr_update((*(vdev_mlme)).vdev, ((1 as i32)) != 0);
        wlan_p2p_validate_ap_assist_dfs_group((*(vdev_mlme)).vdev);
    }
    return status;
}

// source line 478
unsafe extern "C" fn sta_mlme_vdev_notify_up_complete(mut vdev_mlme: *mut vdev_mlme_obj, mut event_data_len: u16, mut event_data: *mut core::ffi::c_void) -> u32 {
    __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev id = %d \0".as_ptr()) as *const u8), ((((*((*(vdev_mlme)).vdev)).vdev_objmgr).vdev_id) as i32));
    return (0 as u32);
}

// source line 499
unsafe extern "C" fn sta_mlme_vdev_notify_roam_start(mut vdev_mlme: *mut vdev_mlme_obj, mut event_data_len: u16, mut event_data: *mut core::ffi::c_void) -> u32 {
    __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev id = %d \0".as_ptr()) as *const u8), ((((*((*(vdev_mlme)).vdev)).vdev_objmgr).vdev_id) as i32));
    return wlan_cm_sta_mlme_vdev_roam_notify(vdev_mlme, event_data_len, event_data);
}

// source line 520
unsafe extern "C" fn sta_mlme_vdev_disconnect_bss(mut vdev_mlme: *mut vdev_mlme_obj, mut event_data_len: u16, mut event_data: *mut core::ffi::c_void, mut is_disconnect_legacy_only: bool) -> u32 {
    __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev id = %d \0".as_ptr()) as *const u8), ((((*((*(vdev_mlme)).vdev)).vdev_objmgr).vdev_id) as i32));
    return lim_sta_mlme_vdev_disconnect_bss(vdev_mlme, event_data_len, event_data);
}

// source line 541
unsafe extern "C" fn sta_mlme_vdev_stop_send(mut vdev_mlme: *mut vdev_mlme_obj, mut data_len: u16, mut data: *mut core::ffi::c_void) -> u32 {
    __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev id = %d \0".as_ptr()) as *const u8), ((((*((*(vdev_mlme)).vdev)).vdev_objmgr).vdev_id) as i32));
    return lim_sta_mlme_vdev_stop_send(vdev_mlme, data_len, data);
}

// source line 562
unsafe extern "C" fn sta_mlme_vdev_sta_disconnect_start(mut vdev_mlme: *mut vdev_mlme_obj, mut data_len: u16, mut data: *mut core::ffi::c_void) -> u32 {
    __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev id = %d \0".as_ptr()) as *const u8), ((((*((*(vdev_mlme)).vdev)).vdev_objmgr).vdev_id) as i32));
    return lim_sta_mlme_vdev_sta_disconnect_start(vdev_mlme, data_len, data);
}

// source line 582
unsafe extern "C" fn vdevmgr_mlme_stop_continue(mut vdev_mlme: *mut vdev_mlme_obj, mut data_len: u16, mut data: *mut core::ffi::c_void) -> u32 {
    __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev id = %d \0".as_ptr()) as *const u8), ((((*((*(vdev_mlme)).vdev)).vdev_objmgr).vdev_id) as i32));
    return wma_mlme_vdev_stop_continue(vdev_mlme, data_len, data);
}

// source line 601
unsafe extern "C" fn ap_mlme_vdev_start_send(mut vdev_mlme: *mut vdev_mlme_obj, mut data_len: u16, mut data: *mut core::ffi::c_void) -> u32 {
    __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev id = %d \0".as_ptr()) as *const u8), ((((*((*(vdev_mlme)).vdev)).vdev_objmgr).vdev_id) as i32));
    return lim_ap_mlme_vdev_start_send(vdev_mlme, data_len, data);
}

// source line 619
unsafe extern "C" fn ap_mlme_start_continue(mut vdev_mlme: *mut vdev_mlme_obj, mut data_len: u16, mut data: *mut core::ffi::c_void) -> u32 {
    __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev id = %d \0".as_ptr()) as *const u8), ((((*((*(vdev_mlme)).vdev)).vdev_objmgr).vdev_id) as i32));
    mlme_set_notify_co_located_ap_update_rnr((*(vdev_mlme)).vdev, ((1 as i32)) != 0);
    return wma_ap_mlme_vdev_start_continue(vdev_mlme, data_len, data);
}

// source line 640
unsafe extern "C" fn ap_mlme_vdev_update_beacon(mut vdev_mlme: *mut vdev_mlme_obj, mut op: u32, mut data_len: u16, mut data: *mut core::ffi::c_void) -> u32 {
    __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev id = %d \0".as_ptr()) as *const u8), ((((*((*(vdev_mlme)).vdev)).vdev_objmgr).vdev_id) as i32));
    return lim_ap_mlme_vdev_update_beacon(vdev_mlme, op, data_len, data);
}

// source line 659
unsafe extern "C" fn ap_mlme_vdev_up_send(mut vdev_mlme: *mut vdev_mlme_obj, mut data_len: u16, mut data: *mut core::ffi::c_void) -> u32 {
    __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev id = %d \0".as_ptr()) as *const u8), ((((*((*(vdev_mlme)).vdev)).vdev_objmgr).vdev_id) as i32));
    return lim_ap_mlme_vdev_up_send(vdev_mlme, data_len, data);
}

// source line 668
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_handle_emlsr_sta_concurrency(mut psoc: *mut wlan_objmgr_psoc, mut conc_con_coming_up: bool, mut emlsr_sta_coming_up: bool) {
    policy_mgr_handle_emlsr_sta_concurrency(psoc, conc_con_coming_up, emlsr_sta_coming_up);
}

// source line 688
unsafe extern "C" fn ap_mlme_vdev_notify_up_complete(mut vdev_mlme: *mut vdev_mlme_obj, mut data_len: u16, mut data: *mut core::ffi::c_void) -> u32 {
    if (!(!(vdev_mlme).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: data is NULL\0".as_ptr()) as *const u8), ((b"ap_mlme_vdev_notify_up_complete\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    __qdf_trace_noop((((53 as i32)) as u32), ((b"Vdev %d is up\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(vdev_mlme)).vdev)) as i32));
    return (0 as u32);
}

// source line 712
unsafe extern "C" fn ap_mlme_vdev_disconnect_peers(mut vdev_mlme: *mut vdev_mlme_obj, mut data_len: u16, mut data: *mut core::ffi::c_void, mut is_disconnect_legacy_only: bool) -> u32 {
    __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev id = %d \0".as_ptr()) as *const u8), ((((*((*(vdev_mlme)).vdev)).vdev_objmgr).vdev_id) as i32));
    return lim_ap_mlme_vdev_disconnect_peers(vdev_mlme, data_len, data);
}

// source line 731
unsafe extern "C" fn ap_mlme_vdev_stop_send(mut vdev_mlme: *mut vdev_mlme_obj, mut data_len: u16, mut data: *mut core::ffi::c_void) -> u32 {
    __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev id = %d \0".as_ptr()) as *const u8), ((((*((*(vdev_mlme)).vdev)).vdev_objmgr).vdev_id) as i32));
    return lim_ap_mlme_vdev_stop_send(vdev_mlme, data_len, data);
}

// source line 750
unsafe extern "C" fn ap_mlme_vdev_is_newchan_no_cac(mut vdev_mlme: *mut vdev_mlme_obj) -> u32 {
    let mut cac_required: bool = mlme_get_cac_required((*(vdev_mlme)).vdev);
    __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev id = %d cac_required %d\0".as_ptr()) as *const u8), ((((*((*(vdev_mlme)).vdev)).vdev_objmgr).vdev_id) as i32), ((cac_required) as i32));
    if (!(cac_required)) {
        return (0 as u32);
    }
    mlme_set_cac_required((*(vdev_mlme)).vdev, ((0 as i32)) != 0);
    return (((16 as i32)) as u32);
}

// source line 776
unsafe extern "C" fn vdevmgr_mlme_vdev_down_send(mut vdev_mlme: *mut vdev_mlme_obj, mut data_len: u16, mut data: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev_id: u8 = wlan_vdev_get_id((*(vdev_mlme)).vdev);
    __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev id = %d \0".as_ptr()) as *const u8), ((vdev_id) as i32));
    status = wma_ap_mlme_vdev_down_send(vdev_mlme, data_len, data);
    if (((0 as u32)) == (status)) {
        mlme_sr_update((*(vdev_mlme)).vdev, ((0 as i32)) != 0);
    }
    return status;
}

// source line 802
unsafe extern "C" fn vdevmgr_notify_down_complete(mut vdev_mlme: *mut vdev_mlme_obj, mut data_len: u16, mut data: *mut core::ffi::c_void) -> u32 {
    __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev id = %d \0".as_ptr()) as *const u8), ((((*((*(vdev_mlme)).vdev)).vdev_objmgr).vdev_id) as i32));
    return wma_mlme_vdev_notify_down_complete(vdev_mlme, data_len, data);
}

// source line 821
unsafe extern "C" fn ap_mlme_vdev_start_req_failed(mut vdev_mlme: *mut vdev_mlme_obj, mut data_len: u16, mut data: *mut core::ffi::c_void) -> u32 {
    __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev id = %d \0".as_ptr()) as *const u8), ((((*((*(vdev_mlme)).vdev)).vdev_objmgr).vdev_id) as i32));
    return lim_ap_mlme_vdev_start_req_failed(vdev_mlme, data_len, data);
}

// source line 839
unsafe extern "C" fn ap_mlme_vdev_restart_send(mut vdev_mlme: *mut vdev_mlme_obj, mut data_len: u16, mut data: *mut core::ffi::c_void) -> u32 {
    __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev id = %d \0".as_ptr()) as *const u8), ((((*((*(vdev_mlme)).vdev)).vdev_objmgr).vdev_id) as i32));
    return lim_ap_mlme_vdev_restart_send(vdev_mlme, data_len, data);
}

// source line 858
unsafe extern "C" fn ap_mlme_vdev_stop_start_send(mut vdev_mlme: *mut vdev_mlme_obj, mut r#type: u32, mut data_len: u16, mut data: *mut core::ffi::c_void) -> u32 {
    __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev id = %d \0".as_ptr()) as *const u8), ((((*((*(vdev_mlme)).vdev)).vdev_objmgr).vdev_id) as i32));
    return wma_ap_mlme_vdev_stop_start_send(vdev_mlme, r#type, data_len, data);
}

// source line 868
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_set_chan_switch_in_progress(mut vdev: *mut wlan_objmgr_vdev, mut val: bool) -> u32 {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_set_chan_switch_in_progress\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(mlme_priv)).chan_switch_in_progress = val;
    mlo_set_chan_switch_in_progress(vdev, val);
    qdf_trace_msg((((31 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Set chan_switch_in_progress: %d vdev %d\0".as_ptr()) as *const u8), ((b"mlme_set_chan_switch_in_progress\0".as_ptr()) as *const u8), ((val) as i32), ((wlan_vdev_get_id(vdev)) as i32));
    return (0 as u32);
}

// source line 889
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_set_is_mscs_req_sent(mut vdev: *mut wlan_objmgr_vdev, mut val: bool) -> u32 {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_set_is_mscs_req_sent\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ((*(mlme_priv)).mscs_req_info).is_mscs_req_sent = val;
    return (0 as u32);
}

// source line 904
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_is_mscs_req_sent(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_get_is_mscs_req_sent\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return ((*(mlme_priv)).mscs_req_info).is_mscs_req_sent;
}

// source line 918
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_is_chan_switch_in_progress(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_is_chan_switch_in_progress\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (*(mlme_priv)).chan_switch_in_progress;
}

// source line 932
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ap_mlme_set_hidden_ssid_restart_in_progress(mut vdev: *mut wlan_objmgr_vdev, mut val: bool) -> u32 {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"ap_mlme_set_hidden_ssid_restart_in_progress\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(mlme_priv)).hidden_ssid_restart_in_progress = val;
    return (0 as u32);
}

// source line 948
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ap_mlme_is_hidden_ssid_restart_in_progress(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"ap_mlme_is_hidden_ssid_restart_in_progress\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (*(mlme_priv)).hidden_ssid_restart_in_progress;
}

// source line 961
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_set_bigtk_support(mut vdev: *mut wlan_objmgr_vdev, mut val: bool) -> u32 {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_set_bigtk_support\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(mlme_priv)).bigtk_vdev_support = val;
    return (0 as u32);
}

// source line 976
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_bigtk_support(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_get_bigtk_support\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (*(mlme_priv)).bigtk_vdev_support;
}

// source line 991
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_set_tdls_chan_switch_prohibited(mut vdev: *mut wlan_objmgr_vdev, mut val: bool) -> u32 {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_set_tdls_chan_switch_prohibited\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ((*(mlme_priv)).connect_info).tdls_chan_swit_prohibited = val;
    return (0 as u32);
}

// source line 1006
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_tdls_chan_switch_prohibited(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_get_tdls_chan_switch_prohibited\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return ((*(mlme_priv)).connect_info).tdls_chan_swit_prohibited;
}

// source line 1020
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_set_tdls_prohibited(mut vdev: *mut wlan_objmgr_vdev, mut val: bool) -> u32 {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_set_tdls_prohibited\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ((*(mlme_priv)).connect_info).tdls_prohibited = val;
    return (0 as u32);
}

// source line 1035
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_tdls_prohibited(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_get_tdls_prohibited\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return ((*(mlme_priv)).connect_info).tdls_prohibited;
}

// source line 1050
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_set_roam_reason_better_ap(mut vdev: *mut wlan_objmgr_vdev, mut val: bool) -> u32 {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_set_roam_reason_better_ap\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(mlme_priv)).roam_reason_better_ap = val;
    return (0 as u32);
}

// source line 1065
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_roam_reason_better_ap(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_get_roam_reason_better_ap\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (*(mlme_priv)).roam_reason_better_ap;
}

// source line 1079
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_set_hb_ap_rssi(mut vdev: *mut wlan_objmgr_vdev, mut val: u32) -> u32 {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_set_hb_ap_rssi\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(mlme_priv)).hb_failure_rssi = val;
    return (0 as u32);
}

// source line 1094
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_hb_ap_rssi(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_get_hb_ap_rssi\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    return (*(mlme_priv)).hb_failure_rssi;
}

// source line 1108
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_set_connection_fail(mut vdev: *mut wlan_objmgr_vdev, mut val: bool) -> u32 {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_set_connection_fail\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(mlme_priv)).connection_fail = val;
    return (0 as u32);
}

// source line 1123
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_is_connection_fail(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_is_connection_fail\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (*(mlme_priv)).connection_fail;
}

// source line 1137
unsafe extern "C" fn mlme_is_sta_vdev_wapi(mut pdev: *mut wlan_objmgr_pdev, mut object: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut vdev: *mut wlan_objmgr_vdev = ((object) as *mut wlan_objmgr_vdev);
    let mut keymgmt: i32 = 0 as i32;
    let mut is_wapi_sta_exist: *mut bool = ((arg) as *mut bool);
    let mut status: u32 = 0 as u32;
    if (*(is_wapi_sta_exist)) {
        return;
    }
    if ((wlan_vdev_mlme_get_opmode(vdev)) != ((0 as u32))) {
        return;
    }
    status = wlan_vdev_is_up(vdev);
    if (((0 as u32)) != (status)) {
        return;
    }
    keymgmt = wlan_crypto_get_param(vdev, (((7 as i32)) as u32));
    if ((keymgmt) < ((0 as i32))) {
        return;
    }
    if (((keymgmt) & ((12288 as i32)))) != 0 {
        (*(is_wapi_sta_exist)) = ((1 as i32)) != 0;
        __qdf_trace_noop((((104 as i32)) as u32), ((b"wapi exist for Vdev: %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
    }
}

// source line 1166
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_is_wapi_sta_active(mut pdev: *mut wlan_objmgr_pdev) -> bool {
    let mut is_wapi_sta_exist: bool = ((0 as i32)) != 0;
    wlan_objmgr_pdev_iterate_obj_list(pdev, (((2 as i32)) as u32), Some(mlme_is_sta_vdev_wapi), (((((&raw mut (is_wapi_sta_exist))) as *mut bool)) as *mut core::ffi::c_void), (0 as u8), (((67 as i32)) as u32));
    return is_wapi_sta_exist;
}

// source line 1180
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_set_assoc_type(mut vdev: *mut wlan_objmgr_vdev, mut assoc_type: u32) -> u32 {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_set_assoc_type\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(mlme_priv)).assoc_type = assoc_type;
    return (0 as u32);
}

// source line 1196
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_vdev_stop_type(mut vdev: *mut wlan_objmgr_vdev, mut vdev_stop_type: *mut u32) -> u32 {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_get_vdev_stop_type\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(vdev_stop_type)) = (*(mlme_priv)).vdev_stop_type;
    return (0 as u32);
}

// source line 1212
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_set_vdev_stop_type(mut vdev: *mut wlan_objmgr_vdev, mut vdev_stop_type: u32) -> u32 {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_set_vdev_stop_type\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(mlme_priv)).vdev_stop_type = vdev_stop_type;
    return (0 as u32);
}

// source line 1228
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_set_notify_co_located_ap_update_rnr(mut vdev: *mut wlan_objmgr_vdev, mut upt_rnr: bool) {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_set_notify_co_located_ap_update_rnr\0".as_ptr()) as *const u8));
        return;
    }
    (*(mlme_priv)).notify_co_located_ap_upt_rnr = upt_rnr;
}

// source line 1242
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_is_notify_co_located_ap_update_rnr(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_is_notify_co_located_ap_update_rnr\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (*(mlme_priv)).notify_co_located_ap_upt_rnr;
}

// source line 1255
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_is_vdev_traffic_ll_ht(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_is_vdev_traffic_ll_ht\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if ((((((((*(mlme_priv)).vdev_traffic_type) as i32)) & ((1 as i32)))) != 0) || (((((((*(mlme_priv)).vdev_traffic_type) as i32)) & ((2 as i32)))) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1272
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_vdev_wifi_std(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_get_vdev_wifi_std\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!((*(mlme_priv)).is_user_std_set)) {
        return (((4 as i32)) as u32);
    }
    return (*(mlme_priv)).wifi_std;
}

// source line 1288
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_assoc_type(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_get_assoc_type\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    return (*(mlme_priv)).assoc_type;
}

// source line 1302
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_set_vdev_start_failed(mut vdev: *mut wlan_objmgr_vdev, mut val: bool) -> u32 {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_set_vdev_start_failed\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(mlme_priv)).vdev_start_failed = val;
    return (0 as u32);
}

// source line 1317
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_vdev_start_failed(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_get_vdev_start_failed\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (*(mlme_priv)).vdev_start_failed;
}

// source line 1330
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_set_cac_required(mut vdev: *mut wlan_objmgr_vdev, mut val: bool) -> u32 {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_set_cac_required\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(mlme_priv)).cac_required_for_new_channel = val;
    return (0 as u32);
}

// source line 1345
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_cac_required(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_get_cac_required\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (*(mlme_priv)).cac_required_for_new_channel;
}

// source line 1358
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_set_mbssid_info(mut vdev: *mut wlan_objmgr_vdev, mut mbssid_info: *mut scan_mbssid_info, mut freq: u32) -> u32 {
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut mbss_11ax: *mut vdev_mlme_mbss_11ax = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_mbss_11ax);
    let mut bssid: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut bcast_addr: qdf_mac_addr = { let mut __init: qdf_mac_addr = core::mem::zeroed();
__init.bytes[0] = (((255 as i32)) as u8);
__init.bytes[1] = (((255 as i32)) as u8);
__init.bytes[2] = (((255 as i32)) as u8);
__init.bytes[3] = (((255 as i32)) as u8);
__init.bytes[4] = (((255 as i32)) as u8);
__init.bytes[5] = (((255 as i32)) as u8);
__init };
    vdev_mlme = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(vdev_mlme).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev component object is NULL\0".as_ptr()) as *const u8), ((b"mlme_set_mbssid_info\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    mbss_11ax = (((&raw mut ((*(vdev_mlme)).mgmt).mbss_11ax)) as *mut vdev_mlme_mbss_11ax);
    (*(mbss_11ax)).profile_idx = (((*(mbssid_info)).profile_num) as u32);
    (*(mbss_11ax)).profile_num = (((*(mbssid_info)).profile_count) as u32);
    qdf_mem_copy((((((&raw mut (*(mbss_11ax)).trans_bssid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(mbssid_info)).trans_bssid)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    qdf_mem_copy((((((&raw mut (*(mbss_11ax)).non_trans_bssid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(mbssid_info)).non_trans_bssid)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    qdf_mem_copy((((((&raw mut (bssid).bytes)) as *mut [u8; 6])) as *mut core::ffi::c_void), (((((&raw mut (((*(vdev_mlme)).mgmt).generic).bssid)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    if ((((((((freq) != ((0 as u32)))) && ((!(((*(mbss_11ax)).profile_idx) != 0))))) && ((((qdf_is_macaddr_zero((((((((&raw mut (*(mbss_11ax)).trans_bssid)) as *mut [u8; 6])) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) != 0))) && ((((util_is_bssid_non_tx(wlan_vdev_get_psoc(vdev), (((&raw mut (bssid))) as *mut qdf_mac_addr), freq)) as i32)) != 0)) {
        qdf_mem_copy((((((&raw mut (*(mbss_11ax)).trans_bssid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (bcast_addr).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    }
    return (0 as u32);
}

// source line 1411
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_set_tx_power(mut vdev: *mut wlan_objmgr_vdev, mut tx_power: i8) -> u32 {
    let mut vdev_mlme: *mut vdev_mlme_obj = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(vdev_mlme).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev component object is NULL\0".as_ptr()) as *const u8), ((b"mlme_set_tx_power\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (((*(vdev_mlme)).mgmt).generic).tx_power = ((tx_power) as u8);
    return (0 as u32);
}

// source line 1428
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_tx_power(mut vdev: *mut wlan_objmgr_vdev) -> i8 {
    let mut vdev_mlme: *mut vdev_mlme_obj = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(vdev_mlme).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev component object is NULL\0".as_ptr()) as *const u8), ((b"mlme_get_tx_power\0".as_ptr()) as *const u8));
        return (((4 as i32)) as i8);
    }
    return (((((*(vdev_mlme)).mgmt).generic).tx_power) as i8);
}

// source line 1441
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_set_max_reg_power(mut vdev: *mut wlan_objmgr_vdev, mut max_reg_power: i8) -> u32 {
    let mut vdev_mlme: *mut vdev_mlme_obj = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(vdev_mlme).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev component object is NULL\0".as_ptr()) as *const u8), ((b"mlme_set_max_reg_power\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (((*(vdev_mlme)).mgmt).generic).maxregpower = ((max_reg_power) as u8);
    return (0 as u32);
}

// source line 1458
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_max_reg_power(mut vdev: *mut wlan_objmgr_vdev) -> i8 {
    let mut vdev_mlme: *mut vdev_mlme_obj = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(vdev_mlme).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev component object is NULL\0".as_ptr()) as *const u8), ((b"mlme_get_max_reg_power\0".as_ptr()) as *const u8));
        return (((4 as i32)) as i8);
    }
    return (((((*(vdev_mlme)).mgmt).generic).maxregpower) as i8);
}

// source line 1473
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_set_single_link_mlo_roaming(mut vdev: *mut wlan_objmgr_vdev, mut val: bool) -> u32 {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_set_single_link_mlo_roaming\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(mlme_priv)).is_single_link_mlo_roam = val;
    return (0 as u32);
}

// source line 1488
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_single_link_mlo_roaming(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_get_single_link_mlo_roaming\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (*(mlme_priv)).is_single_link_mlo_roam;
}

// source line 1521
unsafe extern "C" fn mlme_get_vdev_types(mut mode: u32, mut r#type: *mut u8, mut sub_type: *mut u8) -> u32 {
    let mut status: u32 = (0 as u32);
    (*(r#type)) = (0 as u8);
    (*(sub_type)) = (0 as u8);
    match ((mode) as i128) {
        0 => '__kf_sw_1: {
            (*(r#type)) = (((2 as i32)) as u8);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(r#type)) = (((1 as i32)) as u8);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            (*(r#type)) = (((1 as i32)) as u8);
            (*(sub_type)) = (((1 as i32)) as u8);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (*(r#type)) = (((2 as i32)) as u8);
            (*(sub_type)) = (((2 as i32)) as u8);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (*(r#type)) = (((1 as i32)) as u8);
            (*(sub_type)) = (((3 as i32)) as u8);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            (*(r#type)) = (((6 as i32)) as u8);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            (*(r#type)) = (((3 as i32)) as u8);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            (*(r#type)) = (((4 as i32)) as u8);
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            (*(r#type)) = (((7 as i32)) as u8);
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            (*(r#type)) = (((5 as i32)) as u8);
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            (*(r#type)) = (((9 as i32)) as u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid device mode %d\0".as_ptr()) as *const u8), ((b"mlme_get_vdev_types\0".as_ptr()) as *const u8), mode);
            status = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    return status;
}

// source line 1574
#[inline(always)]
unsafe extern "C" fn mlme_free_fils_info(mut connect_info: *mut mlme_connect_info) {
    __qdf_mem_free((((*(connect_info)).fils_con_info) as *mut core::ffi::c_void));
    __qdf_mem_free((((*(connect_info)).hlp_ie) as *mut core::ffi::c_void));
    (*(connect_info)).hlp_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    (*(connect_info)).hlp_ie_len = (0 as u32);
    (*(connect_info)).fils_con_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_fils_connection_info);
}

// source line 1588
unsafe extern "C" fn mlme_init_wait_for_key_timer(mut vdev: *mut wlan_objmgr_vdev, mut wait_key_timer: *mut wait_for_key_timer) {
    let mut status: u32 = 0 as u32;
    if (((!(!(vdev).is_null()))) || ((!(!(wait_key_timer).is_null())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev or wait for key is NULL\0".as_ptr()) as *const u8), ((b"mlme_init_wait_for_key_timer\0".as_ptr()) as *const u8));
        return;
    }
    (*(wait_key_timer)).vdev = vdev;
    status = qdf_mc_timer_init((((&raw mut (*(wait_key_timer)).timer)) as *mut qdf_mc_timer_s), (0 as u32), Some(cm_wait_for_key_time_out_handler), ((wait_key_timer) as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cannot allocate memory for WaitForKey time out timer\0".as_ptr()) as *const u8), ((b"mlme_init_wait_for_key_timer\0".as_ptr()) as *const u8));
    }
}

// source line 1607
unsafe extern "C" fn mlme_deinit_wait_for_key_timer(mut wait_key_timer: *mut wait_for_key_timer) {
    qdf_mc_timer_stop((((&raw mut (*(wait_key_timer)).timer)) as *mut qdf_mc_timer_s));
    qdf_mc_timer_destroy((((&raw mut (*(wait_key_timer)).timer)) as *mut qdf_mc_timer_s));
}

// source line 1613
unsafe extern "C" fn mlme_ext_handler_destroy(mut vdev_mlme: *mut vdev_mlme_obj) {
    if (((!(!(vdev_mlme).is_null()))) || ((!(!((*(vdev_mlme)).ext_vdev_ptr).is_null())))) {
        return;
    }
    qdf_runtime_lock_deinit((((&raw mut (*((*(vdev_mlme)).ext_vdev_ptr)).bss_color_change_runtime_lock)) as *mut qdf_runtime_lock));
    __qdf_wake_lock_destroy((((&raw mut (*((*(vdev_mlme)).ext_vdev_ptr)).bss_color_change_wakelock)) as *mut qdf_wake_lock), ((b"mlme_ext_handler_destroy\0".as_ptr()) as *const u8), (((1620 as i32)) as u32));
    qdf_runtime_lock_deinit((((&raw mut (*((*(vdev_mlme)).ext_vdev_ptr)).disconnect_runtime_lock)) as *mut qdf_runtime_lock));
    qdf_runtime_lock_deinit((((&raw mut (*((*(vdev_mlme)).ext_vdev_ptr)).peer_set_key_rt_wakelock)) as *mut qdf_runtime_lock));
    __qdf_wake_lock_destroy((((&raw mut (*((*(vdev_mlme)).ext_vdev_ptr)).peer_set_key_wakelock)) as *mut qdf_wake_lock), ((b"mlme_ext_handler_destroy\0".as_ptr()) as *const u8), (((1626 as i32)) as u32));
    qdf_atomic_set((((&raw mut (*((*(vdev_mlme)).ext_vdev_ptr)).set_key_wakelock_counter)) as *mut atomic_t), (0 as i32));
    mlme_free_peer_disconnect_ies((*(vdev_mlme)).vdev);
    mlme_free_sae_auth_retry((*(vdev_mlme)).vdev);
    mlme_deinit_wait_for_key_timer((((&raw mut (*((*(vdev_mlme)).ext_vdev_ptr)).wait_key_timer)) as *mut wait_for_key_timer));
    mlme_free_fils_info((((&raw mut (*((*(vdev_mlme)).ext_vdev_ptr)).connect_info)) as *mut mlme_connect_info));
    mlme_cm_free_roam_stats_info((*(vdev_mlme)).ext_vdev_ptr);
    __qdf_mem_free((((*(vdev_mlme)).ext_vdev_ptr) as *mut core::ffi::c_void));
    (*(vdev_mlme)).ext_vdev_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
}

// source line 1638
unsafe extern "C" fn mlme_wma_vdev_detach_post_cb(mut msg: *mut scheduler_msg) -> u32 {
    let mut rsp: vdev_delete_response = { let mut __init: vdev_delete_response = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    if (!(!(msg).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Msg is NULL\0".as_ptr()) as *const u8), ((b"mlme_wma_vdev_detach_post_cb\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (rsp).vdev_id = (((*(msg)).bodyval) as u8);
    wma_vdev_detach_callback((((&raw mut (rsp))) as *mut vdev_delete_response));
    return (0 as u32);
}

// source line 1653
unsafe extern "C" fn mlme_wma_vdev_detach_handler(mut vdev_id: u8) {
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    (msg).bodyptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (msg).bodyval = ((vdev_id) as u32);
    (msg).callback = Some(mlme_wma_vdev_detach_post_cb);
    if ((scheduler_post_message_debug((((31 as i32)) as u32), (((73 as i32)) as u32), (((73 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (1663 as i32), ((b"mlme_wma_vdev_detach_handler\0".as_ptr()) as *const u8))) == ((0 as u32))) {
        return;
    }
    qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to post wma vdev detach\0".as_ptr()) as *const u8), ((b"mlme_wma_vdev_detach_handler\0".as_ptr()) as *const u8));
}

// source line 1677
unsafe extern "C" fn vdevmgr_mlme_ext_hdl_destroy(mut vdev_mlme: *mut vdev_mlme_obj) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    let mut vdev_id: u8 = ((*((*(vdev_mlme)).vdev)).vdev_objmgr).vdev_id;
    __qdf_trace_noop((((31 as i32)) as u32), ((b"Sending vdev delete to firmware for vdev id = %d \0".as_ptr()) as *const u8), ((vdev_id) as i32));
    if (!(!((*(vdev_mlme)).ext_vdev_ptr).is_null())) {
        return status;
    }
    status = vdev_mgr_delete_send(vdev_mlme);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send vdev delete to firmware\0".as_ptr()) as *const u8), ((b"vdevmgr_mlme_ext_hdl_destroy\0".as_ptr()) as *const u8));
        mlme_wma_vdev_detach_handler(vdev_id);
    }
    mlme_ext_handler_destroy(vdev_mlme);
    return (0 as u32);
}

// source line 1707
unsafe extern "C" fn vdevmgr_mlme_ext_hdl_create(mut vdev_mlme: *mut vdev_mlme_obj) -> u32 {
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev id = %d \0".as_ptr()) as *const u8), ((((*((*(vdev_mlme)).vdev)).vdev_objmgr).vdev_id) as i32));
    (*(vdev_mlme)).ext_vdev_ptr = ((__qdf_mem_malloc((24992u64), ((b"vdevmgr_mlme_ext_hdl_create\0".as_ptr()) as *const u8), (((1714 as i32)) as u32))) as *mut mlme_legacy_priv);
    if (!(!((*(vdev_mlme)).ext_vdev_ptr).is_null())) {
        return (((2 as i32)) as u32);
    }
    mlme_init_rate_config(vdev_mlme);
    mlme_init_connect_chan_info_config(vdev_mlme);
    mlme_cm_alloc_roam_stats_info(vdev_mlme);
    ((*((*(vdev_mlme)).ext_vdev_ptr)).connect_info).fils_con_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_fils_connection_info);
    mlme_init_wait_for_key_timer((*(vdev_mlme)).vdev, (((&raw mut (*((*(vdev_mlme)).ext_vdev_ptr)).wait_key_timer)) as *mut wait_for_key_timer));
    __qdf_wake_lock_create((((&raw mut (*((*(vdev_mlme)).ext_vdev_ptr)).bss_color_change_wakelock)) as *mut qdf_wake_lock), ((b"bss_color_change_wakelock\0".as_ptr()) as *const u8), ((b"vdevmgr_mlme_ext_hdl_create\0".as_ptr()) as *const u8), (((1727 as i32)) as u32));
    __qdf_runtime_lock_init((((&raw mut (*((*(vdev_mlme)).ext_vdev_ptr)).bss_color_change_runtime_lock)) as *mut qdf_runtime_lock), ((b"&vdev_mlme->ext_vdev_ptr->bss_color_change_runtime_lock\0".as_ptr()) as *const u8));
    __qdf_runtime_lock_init((((&raw mut (*((*(vdev_mlme)).ext_vdev_ptr)).disconnect_runtime_lock)) as *mut qdf_runtime_lock), ((b"&vdev_mlme->ext_vdev_ptr->disconnect_runtime_lock\0".as_ptr()) as *const u8));
    sme_get_vdev_type_nss(wlan_vdev_mlme_get_opmode((*(vdev_mlme)).vdev), (((&raw mut (((*(vdev_mlme)).proto).generic).nss_2g)) as *mut u8), (((&raw mut (((*(vdev_mlme)).proto).generic).nss_5g)) as *mut u8));
    status = mlme_get_vdev_types(wlan_vdev_mlme_get_opmode((*(vdev_mlme)).vdev), (((&raw mut (((*(vdev_mlme)).mgmt).generic).r#type)) as *mut u8), (((&raw mut (((*(vdev_mlme)).mgmt).generic).subtype)) as *mut u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get vdev type failed; status:%d\0".as_ptr()) as *const u8), ((b"vdevmgr_mlme_ext_hdl_create\0".as_ptr()) as *const u8), status);
        mlme_ext_handler_destroy(vdev_mlme);
        return status;
    }
    qdf_atomic_init((((&raw mut (*((*(vdev_mlme)).ext_vdev_ptr)).set_key_wakelock_counter)) as *mut atomic_t));
    __qdf_wake_lock_create((((&raw mut (*((*(vdev_mlme)).ext_vdev_ptr)).peer_set_key_wakelock)) as *mut qdf_wake_lock), ((b"peer_set_key\0".as_ptr()) as *const u8), ((b"vdevmgr_mlme_ext_hdl_create\0".as_ptr()) as *const u8), (((1748 as i32)) as u32));
    __qdf_runtime_lock_init((((&raw mut (*((*(vdev_mlme)).ext_vdev_ptr)).peer_set_key_rt_wakelock)) as *mut qdf_runtime_lock), ((b"&vdev_mlme->ext_vdev_ptr->peer_set_key_rt_wakelock\0".as_ptr()) as *const u8));
    status = vdev_mgr_create_send(vdev_mlme);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to create vdev for vdev id %d\0".as_ptr()) as *const u8), ((b"vdevmgr_mlme_ext_hdl_create\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(vdev_mlme)).vdev)) as i32));
        vdevmgr_mlme_ext_hdl_destroy(vdev_mlme);
        return status;
    }
    return status;
}

// source line 1765
unsafe extern "C" fn vdevmgr_mlme_vdev_send_set_mac_addr(mut mac_addr: qdf_mac_addr, mut mld_addr: qdf_mac_addr, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    return vdev_mgr_send_set_mac_addr(mac_addr, mld_addr, vdev);
}

// source line 1783
unsafe extern "C" fn ap_vdev_dfs_cac_timer_stop(mut vdev_mlme: *mut vdev_mlme_obj, mut event_data_len: u16, mut event_data: *mut core::ffi::c_void) -> u32 {
    __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev id = %d \0".as_ptr()) as *const u8), ((((*((*(vdev_mlme)).vdev)).vdev_objmgr).vdev_id) as i32));
    return (0 as u32);
}

// source line 1802
unsafe extern "C" fn mon_mlme_vdev_start_restart_send(mut vdev_mlme: *mut vdev_mlme_obj, mut data_len: u16, mut data: *mut core::ffi::c_void) -> u32 {
    __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev id = %d\0".as_ptr()) as *const u8), ((((*((*(vdev_mlme)).vdev)).vdev_objmgr).vdev_id) as i32));
    return lim_mon_mlme_vdev_start_send(vdev_mlme, data_len, data);
}

// source line 1821
unsafe extern "C" fn mon_mlme_start_continue(mut vdev_mlme: *mut vdev_mlme_obj, mut data_len: u16, mut data: *mut core::ffi::c_void) -> u32 {
    __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev id = %d\0".as_ptr()) as *const u8), ((((*((*(vdev_mlme)).vdev)).vdev_objmgr).vdev_id) as i32));
    return wma_mon_mlme_vdev_start_continue(vdev_mlme, data_len, data);
}

// source line 1839
unsafe extern "C" fn mon_mlme_vdev_up_send(mut vdev_mlme: *mut vdev_mlme_obj, mut data_len: u16, mut data: *mut core::ffi::c_void) -> u32 {
    __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev id = %d\0".as_ptr()) as *const u8), ((((*((*(vdev_mlme)).vdev)).vdev_objmgr).vdev_id) as i32));
    return wma_mon_mlme_vdev_up_send(vdev_mlme, data_len, data);
}

// source line 1858
unsafe extern "C" fn mon_mlme_vdev_disconnect_peers(mut vdev_mlme: *mut vdev_mlme_obj, mut data_len: u16, mut data: *mut core::ffi::c_void, mut is_disconnect_legacy_only: bool) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut pdev_id: u32 = 0 as u32;
    psoc = wlan_vdev_get_psoc((*(vdev_mlme)).vdev);
    if (!(!(psoc).is_null())) {
        __qdf_trace_noop((((31 as i32)) as u32), ((b"Invalid psoc\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    pdev = wlan_vdev_get_pdev((*(vdev_mlme)).vdev);
    if (!(!(pdev).is_null())) {
        __qdf_trace_noop((((31 as i32)) as u32), ((b"Invalid pdev\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    pdev_id = ((wlan_objmgr_pdev_get_pdev_id(pdev)) as u32);
    if ((pdev_id) == ((4294967295 as u32))) {
        __qdf_trace_noop((((31 as i32)) as u32), ((b"Invalid pdev id\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    tgt_set_pdev_stats_update_period(psoc, ((pdev_id) as u8), (0 as u32));
    __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev id = %d\0".as_ptr()) as *const u8), ((((*((*(vdev_mlme)).vdev)).vdev_objmgr).vdev_id) as i32));
    return wlan_vdev_mlme_sm_deliver_evt((*(vdev_mlme)).vdev, (((17 as i32)) as u32), (0 as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 1909
unsafe extern "C" fn mon_mlme_vdev_stop_send(mut vdev_mlme: *mut vdev_mlme_obj, mut data_len: u16, mut data: *mut core::ffi::c_void) -> u32 {
    __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev id = %d\0".as_ptr()) as *const u8), ((((*((*(vdev_mlme)).vdev)).vdev_objmgr).vdev_id) as i32));
    return wma_mon_mlme_vdev_stop_send(vdev_mlme, data_len, data);
}

// source line 1917
unsafe extern "C" fn mon_mlme_vdev_stop_resp(mut vdev_mlme: *mut vdev_mlme_obj, mut rsp: *mut vdev_stop_response) -> u32 {
    __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev id = %d\0".as_ptr()) as *const u8), ((((*((*(vdev_mlme)).vdev)).vdev_objmgr).vdev_id) as i32));
    return wma_mon_mlme_vdev_stop_resp(vdev_mlme);
}

// source line 1935
unsafe extern "C" fn mon_mlme_vdev_down_send(mut vdev_mlme: *mut vdev_mlme_obj, mut data_len: u16, mut data: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev id = %d\0".as_ptr()) as *const u8), ((((*((*(vdev_mlme)).vdev)).vdev_objmgr).vdev_id) as i32));
    status = wma_mon_mlme_vdev_down_send(vdev_mlme, data_len, data);
    if (((((0 as u32)) != (status))) && (((wlan_vdev_mlme_get_opmode((*(vdev_mlme)).vdev)) == ((((17 as i32)) as u32))))) {
        mon_mlme_vdev_stop_resp(vdev_mlme, (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_stop_response));
    }
    return status;
}

// source line 1952
unsafe extern "C" fn mon_mlme_vdev_down(mut vdev_mlme: *mut vdev_mlme_obj) {
    __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev id = %d\0".as_ptr()) as *const u8), ((((*((*(vdev_mlme)).vdev)).vdev_objmgr).vdev_id) as i32));
    wma_mon_mlme_vdev_stop_resp(vdev_mlme);
}

// source line 1970
unsafe extern "C" fn vdevmgr_vdev_delete_rsp_handle(mut psoc: *mut wlan_objmgr_psoc, mut rsp: *mut vdev_delete_response) -> u32 {
    __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev id = %d \0".as_ptr()) as *const u8), (((*(rsp)).vdev_id) as i32));
    return wma_vdev_detach_callback(rsp);
}

// source line 1988
unsafe extern "C" fn vdevmgr_vdev_stop_rsp_handle(mut vdev_mlme: *mut vdev_mlme_obj, mut rsp: *mut vdev_stop_response) -> u32 {
    __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev id = %d \0".as_ptr()) as *const u8), ((((*((*(vdev_mlme)).vdev)).vdev_objmgr).vdev_id) as i32));
    return wma_vdev_stop_resp_handler(vdev_mlme, rsp);
}

// source line 2002
unsafe extern "C" fn psoc_mlme_ext_hdl_enable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"psoc_mlme_ext_hdl_enable\0".as_ptr()) as *const u8), (((2006 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(mlme_obj)).scan_requester_id = wlan_scan_register_requester(psoc, ((b"MLME_EXT\0".as_ptr()) as *mut u8), Some(wlan_mlme_chan_stats_scan_event_cb), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 2024
unsafe extern "C" fn psoc_mlme_ext_hdl_disable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"psoc_mlme_ext_hdl_disable\0".as_ptr()) as *const u8), (((2028 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    wlan_scan_unregister_requester(psoc, (*(mlme_obj)).scan_requester_id);
    return (0 as u32);
}

// source line 2044
unsafe extern "C" fn psoc_mlme_ext_hdl_create(mut psoc_mlme: *mut psoc_mlme_obj) -> u32 {
    (*(psoc_mlme)).ext_psoc_ptr = ((__qdf_mem_malloc((7776u64), ((b"psoc_mlme_ext_hdl_create\0".as_ptr()) as *const u8), (((2047 as i32)) as u32))) as *mut wlan_mlme_psoc_ext_obj);
    if (!(!((*(psoc_mlme)).ext_psoc_ptr).is_null())) {
        return (((2 as i32)) as u32);
    }
    target_if_cm_roam_register_tx_ops((((&raw mut (*((*(psoc_mlme)).ext_psoc_ptr)).rso_tx_ops)) as *mut wlan_cm_roam_tx_ops));
    target_if_wfatestcmd_register_tx_ops((((&raw mut ((*((*(psoc_mlme)).ext_psoc_ptr)).wfa_testcmd).tx_ops)) as *mut wlan_wfa_cmd_tx_ops));
    target_if_cm_roam_register_rx_ops((((&raw mut (*((*(psoc_mlme)).ext_psoc_ptr)).rso_rx_ops)) as *mut wlan_cm_roam_rx_ops));
    wlan_mlme_register_rx_ops((((&raw mut (*((*(psoc_mlme)).ext_psoc_ptr)).mlme_rx_ops)) as *mut wlan_mlme_rx_ops));
    target_if_mlme_register_tx_ops((((&raw mut (*((*(psoc_mlme)).ext_psoc_ptr)).mlme_tx_ops)) as *mut wlan_mlme_tx_ops));
    return (0 as u32);
}

// source line 2073
unsafe extern "C" fn psoc_mlme_ext_hdl_destroy(mut psoc_mlme: *mut psoc_mlme_obj) -> u32 {
    if (!(!(psoc_mlme).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC MLME is NULL\0".as_ptr()) as *const u8), ((b"psoc_mlme_ext_hdl_destroy\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if !((*(psoc_mlme)).ext_psoc_ptr).is_null() {
        __qdf_mem_free((((*(psoc_mlme)).ext_psoc_ptr) as *mut core::ffi::c_void));
        (*(psoc_mlme)).ext_psoc_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    }
    return (0 as u32);
}

// source line 2098
unsafe extern "C" fn vdevmgr_vdev_start_rsp_handle(mut vdev_mlme: *mut vdev_mlme_obj, mut rsp: *mut vdev_start_response) -> u32 {
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev id = %d \0".as_ptr()) as *const u8), ((((*((*(vdev_mlme)).vdev)).vdev_objmgr).vdev_id) as i32));
    status = wma_vdev_start_resp_handler(vdev_mlme, rsp);
    return status;
}

// source line 2122
unsafe extern "C" fn vdevmgr_vdev_peer_delete_all_rsp_handle(mut vdev_mlme: *mut vdev_mlme_obj, mut rsp: *mut peer_delete_all_response) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut rx_ops: *mut wlan_lmac_if_wifi_pos_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_wifi_pos_rx_ops);
    let mut status: u32 = 0 as u32;
    psoc = wlan_vdev_get_psoc((*(vdev_mlme)).vdev);
    if (!(!(psoc).is_null())) {
        return ((((4 as i32)).wrapping_neg()) as u32);
    }
    if ((((*(rsp)).peer_type_bitmap) & ((((4096 as i32)) as u32)))) != 0 {
        rx_ops = wifi_pos_get_rx_ops(psoc);
        if (((!(!(rx_ops).is_null()))) || ((!(((*(rx_ops)).wifi_pos_vdev_delete_all_ranging_peers_rsp_cb).is_some())))) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rx_ops is NULL\0".as_ptr()) as *const u8), ((b"vdevmgr_vdev_peer_delete_all_rsp_handle\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        status = (((*(rx_ops)).wifi_pos_vdev_delete_all_ranging_peers_rsp_cb).unwrap_unchecked())(psoc, (*(rsp)).vdev_id);
        return status;
    } else {
        if ((((*(rsp)).peer_type_bitmap) & ((((16384 as i32)) as u32)))) != 0 {
            status = wlan_nan_handle_delete_all_pasn_peers(psoc, (*(rsp)).vdev_id);
            return status;
        }
    }
    status = lim_process_mlm_del_all_sta_rsp(vdev_mlme, rsp);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to call lim_process_mlm_del_all_sta_rsp\0".as_ptr()) as *const u8), ((b"vdevmgr_vdev_peer_delete_all_rsp_handle\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 2158
unsafe extern "C" fn vdevmgr_reconfig_req_cb(mut msg: *mut scheduler_msg) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (((*(msg)).bodyptr) as *mut wlan_objmgr_vdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev_id: u8 = 0 as u8;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev null\0".as_ptr()) as *const u8), ((b"vdevmgr_reconfig_req_cb\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get psoc\0".as_ptr()) as *const u8), ((b"vdevmgr_reconfig_req_cb\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    vdev_id = wlan_vdev_get_id(vdev);
    if (!(wlan_get_vdev_link_removed_flag_by_vdev_id(psoc, vdev_id))) {
        mlme_cm_osif_link_reconfig_notify(vdev);
    }
    policy_mgr_handle_link_removal_on_vdev(vdev);
    mlo_sta_stop_reconfig_timer_by_vdev(vdev);
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
    return (0 as u32);
}

// source line 2187
unsafe extern "C" fn vdevmgr_reconfig_req_flush_cb(mut msg: *mut scheduler_msg) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (((*(msg)).bodyptr) as *mut wlan_objmgr_vdev);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev null\0".as_ptr()) as *const u8), ((b"vdevmgr_reconfig_req_flush_cb\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
    return (0 as u32);
}

// source line 2201
unsafe extern "C" fn vdevmgr_vdev_reconfig_notify(mut vdev_mlme: *mut vdev_mlme_obj, mut tbtt_count: *mut u16, mut bcn_int: u16) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (*(vdev_mlme)).vdev;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev\0".as_ptr()) as *const u8), ((b"vdevmgr_vdev_reconfig_notify\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d link removal notify tbtt %d bcn_int %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), (((*(tbtt_count))) as i32), ((bcn_int) as i32));
    if (((((((*(tbtt_count))) as i32)).wrapping_mul(((bcn_int) as i32)))) <= ((1000 as i32))) {
        (*(tbtt_count)) = (0 as u16);
    } else {
        if (bcn_int) != 0 {
            { let __lp = (tbtt_count) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_sub((({ let __a: i32 = (1000 as i32); let __b: i32 = ((bcn_int) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u16)); *__lp = __nv; __nv };
        }
    }
    return (0 as u32);
}

// source line 2221
unsafe extern "C" fn vdevmgr_vdev_reconfig_notify_standby(mut vdev_mlme: *mut vdev_mlme_obj, mut reconfig_info: *mut ml_rv_info) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (*(vdev_mlme)).vdev;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev\0".as_ptr()) as *const u8), ((b"vdevmgr_vdev_reconfig_notify_standby\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return policy_mgr_handle_link_removal_on_standby(vdev, reconfig_info);
}

// source line 2235
unsafe extern "C" fn vdevmgr_vdev_reconfig_timer_complete(mut vdev_mlme: *mut vdev_mlme_obj) {
    let mut vdev: *mut wlan_objmgr_vdev = (*(vdev_mlme)).vdev;
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut ret: u32 = 0 as u32;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev\0".as_ptr()) as *const u8), ((b"vdevmgr_vdev_reconfig_timer_complete\0".as_ptr()) as *const u8));
        return;
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d link removal timed out\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
    (msg).bodyptr = ((vdev) as *mut core::ffi::c_void);
    (msg).callback = Some(vdevmgr_reconfig_req_cb);
    (msg).flush_callback = Some(vdevmgr_reconfig_req_flush_cb);
    ret = wlan_objmgr_vdev_try_get_ref(vdev, (((77 as i32)) as u32));
    if (((0 as u32)) != (ret)) {
        return;
    }
    ret = scheduler_post_message_debug((((31 as i32)) as u32), (((73 as i32)) as u32), (((73 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (2257 as i32), ((b"vdevmgr_vdev_reconfig_timer_complete\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d failed to post scheduler_msg\0".as_ptr()) as *const u8), ((b"vdevmgr_vdev_reconfig_timer_complete\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
        return;
    }
}

// source line 2268
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_vdev_self_peer_create(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut vdev_mlme: *mut vdev_mlme_obj = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(vdev_mlme).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get vdev mlme obj for vdev id %d\0".as_ptr()) as *const u8), ((b"mlme_vdev_self_peer_create\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return (((4 as i32)) as u32);
    }
    return wma_vdev_self_peer_create(vdev_mlme);
}

// source line 2283
unsafe extern "C" fn vdevmgr_mlme_ext_post_hdl_create(mut vdev_mlme: *mut vdev_mlme_obj) -> u32 {
    return (0 as u32);
}

// source line 2288
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_vdev_uses_self_peer(mut vdev_type: u32, mut vdev_subtype: u32) -> bool {
    match ((vdev_type) as i128) {
        1 => '__kf_sw_1: {
            return ((vdev_subtype) == ((((1 as i32)) as u32)));
        },
        4 | 6 | 9 => '__kf_sw_1: {
            return ((1 as i32)) != 0;
        },
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
    }
    false
}

// source line 2304
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_vdev_del_resp(mut vdev_id: u8) {
    sme_vdev_del_resp(vdev_id);
}

// source line 2310
unsafe extern "C" fn mlme_vdev_self_peer_delete_resp_flush_cb(mut msg: *mut scheduler_msg) -> u32 {
    sme_vdev_self_peer_delete_resp((((*(msg)).bodyptr) as *mut del_vdev_params));
    return (0 as u32);
}

// source line 2320
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_vdev_self_peer_delete_resp(mut param: *mut del_vdev_params) {
    let mut peer_del_rsp: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut status: u32 = 0 as u32;
    (peer_del_rsp).r#type = (((5277 as i32)) as u16);
    (peer_del_rsp).bodyptr = ((param) as *mut core::ffi::c_void);
    (peer_del_rsp).flush_callback = Some(mlme_vdev_self_peer_delete_resp_flush_cb);
    status = scheduler_post_message_debug((((31 as i32)) as u32), (((52 as i32)) as u32), (((52 as i32)) as u32), (((&raw mut (peer_del_rsp))) as *mut scheduler_msg), (2331 as i32), ((b"mlme_vdev_self_peer_delete_resp\0".as_ptr()) as *const u8));
    if (!((((0 as u32)) == (status)))) {
        wlan_objmgr_vdev_release_ref((*(param)).vdev, (((11 as i32)) as u32));
        __qdf_mem_free(((param) as *mut core::ffi::c_void));
    }
}

// source line 2339
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_vdev_self_peer_delete(mut self_peer_del_msg: *mut scheduler_msg) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut del_vdev: *mut del_vdev_params = (((*(self_peer_del_msg)).bodyptr) as *mut del_vdev_params);
    if (!(!(del_vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid del self peer params\0".as_ptr()) as *const u8), ((b"mlme_vdev_self_peer_delete\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wma_vdev_detach(del_vdev);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to detach vdev\0".as_ptr()) as *const u8), ((b"mlme_vdev_self_peer_delete\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 2356
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_sap_disconnect_all_p2p_client(mut vdev_id: u8) -> u32 {
    return csr_mlme_vdev_disconnect_all_p2p_client_event(vdev_id);
}

// source line 2361
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_sap_stop_bss(mut vdev_id: u8) -> u32 {
    return csr_mlme_vdev_stop_bss(vdev_id);
}

// source line 2366
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_conc_freq() -> u32 {
    return csr_mlme_get_concurrent_operation_freq();
}

// source line 2380
unsafe extern "C" fn ap_mlme_vdev_csa_complete(mut vdev_mlme: *mut vdev_mlme_obj) -> u32 {
    let mut vdev_id: u8 = wlan_vdev_get_id((*(vdev_mlme)).vdev);
    __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev id = %d \0".as_ptr()) as *const u8), ((vdev_id) as i32));
    if lim_is_csa_tx_pending(vdev_id) {
        lim_send_csa_tx_complete(vdev_id);
    } else {
        __qdf_trace_noop((((31 as i32)) as u32), ((b"CSAIE_TX_COMPLETE_IND already sent\0".as_ptr()) as *const u8));
    }
    return (0 as u32);
}

// source line 2398
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ll_sap_sort_channel_list(mut vdev_id: u8, mut list: *mut qdf_list_s, mut ch_info: *mut sap_sel_ch_info) -> u32 {
    return wlansap_sort_channel_list(vdev_id, list, ch_info);
}

// source line 2404
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ll_sap_free_chan_info(mut ch_param: *mut sap_sel_ch_info) {
    wlansap_free_chan_info(ch_param);
    return;
}

// source line 2409
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ll_sap_freq_present_in_pcl(mut pcl: *mut policy_mgr_pcl_list, mut freq: u32) -> bool {
    let mut i: u8 = 0 as u8;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(pcl)).pcl_len))) { break '__kf_loop_1; }
            if (((*((((&raw mut (*(pcl)).pcl_list)) as *mut u32)).wrapping_offset((i) as isize))) == (freq)) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 2422
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ll_sap_send_continue_vdev_restart(mut vdev: *mut wlan_objmgr_vdev) {
    lim_ll_sap_continue_vdev_restart(vdev);
}

// source line 2427
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ll_sap_send_action_frame(mut vdev: *mut wlan_objmgr_vdev, mut macaddr: *mut u8) {
    lim_ll_sap_send_ecsa_action_frame(vdev, macaddr);
}

// source line 2433
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ll_sap_notify_chan_switch_started(mut vdev: *mut wlan_objmgr_vdev) {
    lim_ll_sap_notify_chan_switch_started(vdev);
}

// source line 2438
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ll_sap_csa_bearer_switch_rsp(mut vdev_id: u8) {
    csr_send_csa_restart_req(vdev_id);
}

// source line 2445
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_sap_get_user_config_acs_ch_list(mut vdev_id: u8, mut filter: *mut scan_filter) -> u32 {
    return wlansap_get_user_config_acs_ch_list(vdev_id, filter);
}

