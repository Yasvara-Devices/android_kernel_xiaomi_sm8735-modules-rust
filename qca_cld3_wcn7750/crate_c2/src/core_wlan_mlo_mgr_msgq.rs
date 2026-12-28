// ===========================================================================
// LAYER 1: Module Core Logic — wlan_mlo_mgr_msgq
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/src/wlan_mlo_mgr_msgq.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 25
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_msgq_post(mut r#type: u32, mut ml_dev: *mut wlan_mlo_dev_context, mut payload: *mut core::ffi::c_void) -> u32 {
    let mut peer_create: *mut peer_create_notif_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_create_notif_s);
    let mut peer_assoc: *mut peer_assoc_notify_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_assoc_notify_s);
    let mut peer_assoc_fail: *mut peer_assoc_fail_notify_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_assoc_fail_notify_s);
    let mut peer_disconn: *mut peer_discon_notify_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_discon_notify_s);
    let mut peer_deauth: *mut peer_deauth_notify_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_deauth_notify_s);
    let mut peer_auth: *mut peer_auth_process_notif_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_auth_process_notif_s);
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            peer_create = ((payload) as *mut peer_create_notif_s);
            mlo_mlme_peer_create((*(peer_create)).vdev_link, (*(peer_create)).ml_peer, (((&raw mut (*(peer_create)).addr)) as *mut qdf_mac_addr), (*(peer_create)).frm_buf);
            qdf_nbuf_free((*(peer_create)).frm_buf);
            wlan_mlo_peer_release_ref((*(peer_create)).ml_peer);
            wlan_objmgr_vdev_release_ref((*(peer_create)).vdev_link, (((90 as i32)) as u32));
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            peer_create = ((payload) as *mut peer_create_notif_s);
            mlo_mlme_bridge_peer_create((*(peer_create)).vdev_link, (*(peer_create)).ml_peer, (((&raw mut (*(peer_create)).addr)) as *mut qdf_mac_addr), (*(peer_create)).frm_buf);
            wlan_mlo_peer_release_ref((*(peer_create)).ml_peer);
            wlan_objmgr_vdev_release_ref((*(peer_create)).vdev_link, (((90 as i32)) as u32));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            peer_assoc = ((payload) as *mut peer_assoc_notify_s);
            mlo_mlme_peer_assoc((*(peer_assoc)).peer);
            wlan_objmgr_peer_release_ref((*(peer_assoc)).peer, (((90 as i32)) as u32));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            peer_assoc_fail = ((payload) as *mut peer_assoc_fail_notify_s);
            mlo_mlme_peer_assoc_fail((*(peer_assoc_fail)).peer);
            wlan_objmgr_peer_release_ref((*(peer_assoc_fail)).peer, (((90 as i32)) as u32));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            peer_disconn = ((payload) as *mut peer_discon_notify_s);
            mlo_mlme_peer_delete((*(peer_disconn)).peer);
            wlan_objmgr_peer_release_ref((*(peer_disconn)).peer, (((90 as i32)) as u32));
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            peer_deauth = ((payload) as *mut peer_deauth_notify_s);
            mlo_mlme_peer_deauth((*(peer_deauth)).peer, (*(peer_deauth)).is_disassoc);
            wlan_objmgr_peer_release_ref((*(peer_deauth)).peer, (((90 as i32)) as u32));
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            peer_auth = ((payload) as *mut peer_auth_process_notif_s);
            mlo_mlme_peer_process_auth((*(peer_auth)).auth_params);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            peer_create = ((payload) as *mut peer_create_notif_s);
            mlo_mlme_peer_reassoc((*(peer_create)).vdev_link, (*(peer_create)).ml_peer, (((&raw mut (*(peer_create)).addr)) as *mut qdf_mac_addr), (*(peer_create)).frm_buf);
            qdf_nbuf_free((*(peer_create)).frm_buf);
            wlan_mlo_peer_release_ref((*(peer_create)).ml_peer);
            wlan_objmgr_vdev_release_ref((*(peer_create)).vdev_link, (((90 as i32)) as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as u32);
}

// source line 113
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_msgq_init() {
}

// source line 117
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_msgq_free() {
}

