// ===========================================================================
// LAYER 1: Module Core Logic — wlan_if_mgr_sta
// Source: qcom/opensource/wlan/qcacld-3.0/components/cmn_services/interface_mgr/src/wlan_if_mgr_sta.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 44
#[unsafe(no_mangle)]
pub unsafe extern "C" fn if_mgr_connect_start(mut vdev: *mut wlan_objmgr_vdev, mut event_data: *mut if_mgr_event_data) -> u32 {
    let mut sta_cnt: u8 = 0 as u8;
    let mut sap_cnt: u8 = 0 as u8;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut op_mode: u32 = 0 as u32;
    let mut vdev_id_list: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut i: u8 = 0 as u8;
    let mut disable_nan: bool = ((1 as i32)) != 0;
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return (((16 as i32)) as u32);
    }
    sta_cnt = ((policy_mgr_get_mode_specific_conn_info(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (((&raw mut (vdev_id_list))) as *mut u8), (0 as u32))) as u8);
    sap_cnt = ((policy_mgr_get_sap_mode_info(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (((((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset((sta_cnt) as isize))) as *mut u8))) as u8);
    op_mode = wlan_vdev_mlme_get_opmode(vdev);
    if ((((((op_mode) == ((0 as u32)))) || (((op_mode) == ((((2 as i32)) as u32)))))) && ((!(wlan_mlme_is_aux_emlsr_support(psoc))))) {
        wlan_handle_emlsr_sta_concurrency(psoc, ((1 as i32)) != 0, ((0 as i32)) != 0);
    }
    if ((((((op_mode) == ((((2 as i32)) as u32)))) || ((((sap_cnt) as i32)) != 0))) || ((((sta_cnt) as i32)) != 0)) {
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < (((((sta_cnt) as i32)).wrapping_add(((sap_cnt) as i32)))))) { break '__kf_loop_1; }
                if (((((*((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) == (((wlan_vdev_get_id(vdev)) as i32))) {
                    disable_nan = ((0 as i32)) != 0;
                }
                if (((((wlan_vdev_mlme_is_mlo_link_vdev(vdev)) as i32)) != 0) && ((((wlan_is_mlo_sta_nan_ndi_allowed(psoc)) as i32)) != 0)) {
                    disable_nan = ((0 as i32)) != 0;
                } else {
                    if ((((((((op_mode) == ((0 as u32)))) && (((((sap_cnt) as i32)) == ((1 as i32)))))) && ((((ucfg_nan_is_sta_sap_ndp_supported(psoc)) as i32)) != 0))) && ((!(wlan_vdev_mlme_is_mlo_link_vdev(vdev))))) {
                        disable_nan = ((0 as i32)) != 0;
                    }
                }
            }
        }
        if ((((op_mode) == ((((2 as i32)) as u32)))) && ((((ucfg_nan_is_sta_p2p_ndp_supported(psoc)) as i32)) != 0)) {
            disable_nan = ((0 as i32)) != 0;
        }
        if disable_nan {
            ucfg_nan_disable_concurrency(psoc);
        }
    }
    if ((op_mode) == ((((2 as i32)) as u32))) {
        wlan_tdls_handle_p2p_client_connect(psoc, vdev);
    }
    if (!(ucfg_nan_is_sta_nan_ndi_4_port_allowed(psoc))) {
        ucfg_nan_check_and_disable_unsupported_ndi(psoc, ((0 as i32)) != 0);
    }
    return (0 as u32);
}

// source line 119
#[unsafe(no_mangle)]
pub unsafe extern "C" fn if_mgr_connect_active(mut vdev: *mut wlan_objmgr_vdev, mut event_data: *mut if_mgr_event_data) -> u32 {
    let mut pdev: *mut wlan_objmgr_pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    if (!(wlan_vdev_mlme_is_mlo_link_vdev(vdev))) {
        if (!(policy_mgr_validate_sta_start(vdev))) {
            return (((4 as i32)) as u32);
        }
        if_mgr_disable_roaming(pdev, vdev, (((4 as i32)) as u32));
    }
    return (0 as u32);
}

// source line 144
#[unsafe(no_mangle)]
pub unsafe extern "C" fn if_mgr_connect_complete(mut vdev: *mut wlan_objmgr_vdev, mut event_data: *mut if_mgr_event_data) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut status: u32 = (*(event_data)).status;
    let mut vdev_id: u8 = 0 as u8;
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return (((16 as i32)) as u32);
    }
    vdev_id = wlan_vdev_get_id(vdev);
    if (((0 as u32)) == (status)) {
        if (((((ucfg_p2p_is_roam_config_disabled(psoc)) as i32)) != 0) && (((wlan_vdev_mlme_get_opmode(vdev)) == ((((2 as i32)) as u32))))) {
            __qdf_trace_noop((((120 as i32)) as u32), ((b"p2p client active, keep roam disabled\0".as_ptr()) as *const u8));
        } else {
            __qdf_trace_noop((((120 as i32)) as u32), ((b"set pcl when connection on vdev id:%d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            policy_mgr_set_pcl_for_connected_vdev(psoc, vdev_id, ((0 as i32)) != 0);
            if_mgr_enable_roaming(pdev, vdev, (((4 as i32)) as u32));
        }
    } else {
        ucfg_tdls_notify_connect_failure(psoc);
        if_mgr_enable_roaming(pdev, vdev, (((4 as i32)) as u32));
    }
    policy_mgr_check_n_start_opportunistic_timer(psoc);
    if ((((((wlan_vdev_mlme_get_opmode(vdev)) == ((0 as u32)))) && ((((wlan_vdev_mlme_is_mlo_vdev(vdev)) as i32)) != 0))) && ((!(wlan_mlme_is_aux_emlsr_support(psoc))))) {
        wlan_handle_emlsr_sta_concurrency(psoc, ((0 as i32)) != 0, ((1 as i32)) != 0);
    }
    if (!(wlan_cm_is_vdev_roaming(vdev))) {
        policy_mgr_check_concurrent_intf_and_restart_sap(psoc, wlan_util_vdev_mgr_get_acs_mode_for_vdev(vdev));
    }
    if (((0 as u32)) == (status)) {
        policy_mgr_trigger_roam_for_sta_sap_mcc_non_dbs(psoc);
    }
    wlan_ll_sap_switch_bearer_on_sta_connect_complete(psoc, vdev_id);
    return (0 as u32);
}

// source line 214
#[unsafe(no_mangle)]
pub unsafe extern "C" fn if_mgr_disconnect_start(mut vdev: *mut wlan_objmgr_vdev, mut event_data: *mut if_mgr_event_data) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return (((16 as i32)) as u32);
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        return (((16 as i32)) as u32);
    }
    qdf_runtime_pm_prevent_suspend((((&raw mut (*(mlme_priv)).disconnect_runtime_lock)) as *mut qdf_runtime_lock));
    if mlo_mgr_is_link_switch_in_progress(vdev) {
        wlan_tdls_delete_all_peers(vdev, (((2 as i32)) as u32));
    }
    return (0 as u32);
}

// source line 242
#[unsafe(no_mangle)]
pub unsafe extern "C" fn if_mgr_disconnect_complete(mut vdev: *mut wlan_objmgr_vdev, mut event_data: *mut if_mgr_event_data) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut status: u32 = 0 as u32;
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return (((16 as i32)) as u32);
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        return (((16 as i32)) as u32);
    }
    qdf_runtime_pm_allow_suspend((((&raw mut (*(mlme_priv)).disconnect_runtime_lock)) as *mut qdf_runtime_lock));
    if ((((((wlan_vdev_mlme_get_opmode(vdev)) == ((0 as u32)))) || (((wlan_vdev_mlme_get_opmode(vdev)) == ((((2 as i32)) as u32)))))) && ((!(wlan_mlme_is_aux_emlsr_support(psoc))))) {
        wlan_handle_emlsr_sta_concurrency(psoc, ((0 as i32)) != 0, ((1 as i32)) != 0);
    }
    status = if_mgr_enable_roaming_after_p2p_disconnect(pdev, vdev, (((4 as i32)) as u32));
    if (status) != 0 {
        qdf_trace_msg((((120 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to enable roaming after p2p disconnect\0".as_ptr()) as *const u8), ((b"if_mgr_disconnect_complete\0".as_ptr()) as *const u8));
        return status;
    }
    if (((!(mlo_is_mld_sta(vdev)))) || ((!(mlo_mgr_is_link_switch_in_progress(vdev))))) {
        policy_mgr_check_concurrent_intf_and_restart_sap(psoc, wlan_util_vdev_mgr_get_acs_mode_for_vdev(vdev));
    }
    status = if_mgr_enable_roaming_on_connected_sta(pdev, vdev);
    if (status) != 0 {
        qdf_trace_msg((((120 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to enable roaming on connected sta\0".as_ptr()) as *const u8), ((b"if_mgr_disconnect_complete\0".as_ptr()) as *const u8));
        return status;
    }
    policy_mgr_sta_post_disconnect_conc_check(psoc);
    return (0 as u32);
}

// source line 291
#[unsafe(no_mangle)]
pub unsafe extern "C" fn if_mgr_sta_csa_complete(mut vdev: *mut wlan_objmgr_vdev, mut event_data: *mut if_mgr_event_data) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return (((16 as i32)) as u32);
    }
    wlan_tdls_notify_channel_switch_complete(psoc, wlan_vdev_get_id(vdev));
    policy_mgr_trigger_roam_for_sta_sap_mcc_non_dbs(psoc);
    return (0 as u32);
}

