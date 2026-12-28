// ===========================================================================
// LAYER 1: Module Core Logic — wlan_if_mgr_core
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/interface_mgr/src/wlan_if_mgr_core.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 31
#[unsafe(no_mangle)]
pub unsafe extern "C" fn if_mgr_get_event_str(mut event: u32) -> *const u8 {
    if ((event) > ((((25 as i32)) as u32))) {
        return ((b"\0".as_ptr()) as *const u8);
    }
    match ((event) as i128) {
        0 => '__kf_sw_1: {
            return ((b"WLAN_IF_MGR_EV_CONNECT_START\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"WLAN_IF_MGR_EV_CONNECT_COMPLETE\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"WLAN_IF_MGR_EV_DISCONNECT_START\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"WLAN_IF_MGR_EV_DISCONNECT_COMPLETE\0".as_ptr()) as *const u8);
        },
        4 => '__kf_sw_1: {
            return ((b"WLAN_IF_MGR_EV_VALIDATE_CANDIDATE\0".as_ptr()) as *const u8);
        },
        5 => '__kf_sw_1: {
            return ((b"WLAN_IF_MGR_EV_AP_START_BSS\0".as_ptr()) as *const u8);
        },
        6 => '__kf_sw_1: {
            return ((b"WLAN_IF_MGR_EV_AP_START_BSS_COMPLETE\0".as_ptr()) as *const u8);
        },
        7 => '__kf_sw_1: {
            return ((b"WLAN_IF_MGR_EV_AP_STOP_BSS\0".as_ptr()) as *const u8);
        },
        8 => '__kf_sw_1: {
            return ((b"WLAN_IF_MGR_EV_AP_STOP_BSS_COMPLETE\0".as_ptr()) as *const u8);
        },
        9 => '__kf_sw_1: {
            return ((b"WLAN_IF_MGR_EV_AP_START_ACS\0".as_ptr()) as *const u8);
        },
        10 => '__kf_sw_1: {
            return ((b"WLAN_IF_MGR_EV_AP_STOP_ACS\0".as_ptr()) as *const u8);
        },
        11 => '__kf_sw_1: {
            return ((b"WLAN_IF_MGR_EV_AP_DONE_ACS\0".as_ptr()) as *const u8);
        },
        12 => '__kf_sw_1: {
            return ((b"WLAN_IF_MGR_EV_AP_CANCEL_ACS\0".as_ptr()) as *const u8);
        },
        13 => '__kf_sw_1: {
            return ((b"WLAN_IF_MGR_EV_AP_START_HT40\0".as_ptr()) as *const u8);
        },
        14 => '__kf_sw_1: {
            return ((b"WLAN_IF_MGR_EV_AP_STOP_HT40\0".as_ptr()) as *const u8);
        },
        15 => '__kf_sw_1: {
            return ((b"WLAN_IF_MGR_EV_AP_DONE_HT40\0".as_ptr()) as *const u8);
        },
        16 => '__kf_sw_1: {
            return ((b"WLAN_IF_MGR_EV_AP_CANCEL_HT40\0".as_ptr()) as *const u8);
        },
        17 => '__kf_sw_1: {
            return ((b"WLAN_IF_MGR_EV_AP_CSA_START\0".as_ptr()) as *const u8);
        },
        18 => '__kf_sw_1: {
            return ((b"WLAN_IF_MGR_EV_AP_CSA_COMPLETE\0".as_ptr()) as *const u8);
        },
        19 => '__kf_sw_1: {
            return ((b"WLAN_IF_MGR_EV_STA_CSA_COMPLETE\0".as_ptr()) as *const u8);
        },
        20 => '__kf_sw_1: {
            return ((b"WLAN_IF_MGR_EV_CONNECT_ACTIVE\0".as_ptr()) as *const u8);
        },
        21 => '__kf_sw_1: {
            return ((b"WLAN_IF_MGR_EV_NAN_PRE_ENABLE\0".as_ptr()) as *const u8);
        },
        22 => '__kf_sw_1: {
            return ((b"WLAN_IF_MGR_EV_NAN_POST_ENABLE\0".as_ptr()) as *const u8);
        },
        23 => '__kf_sw_1: {
            return ((b"WLAN_IF_MGR_EV_NAN_POST_DISABLE\0".as_ptr()) as *const u8);
        },
        24 => '__kf_sw_1: {
            return ((b"WLAN_IF_MGR_EV_AP_CHANNEL_SELECTED\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"Unknown\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 107
#[unsafe(no_mangle)]
pub unsafe extern "C" fn if_mgr_deliver_mbss_event(mut vdev: *mut wlan_objmgr_vdev, mut event: u32, mut event_data: *mut if_mgr_event_data) -> u32 {
    let mut status: u32 = 0 as u32;
    match ((event) as i128) {
        _ => '__kf_sw_1: {
            status = (((4 as i32)) as u32);
            qdf_trace_msg((((120 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid event\0".as_ptr()) as *const u8), ((b"if_mgr_deliver_mbss_event\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
    }
    return status;
}

// source line 124
#[unsafe(no_mangle)]
pub unsafe extern "C" fn if_mgr_deliver_event(mut vdev: *mut wlan_objmgr_vdev, mut event: u32, mut event_data: *mut if_mgr_event_data) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = 0 as u32;
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((120 as i32)) as u32), ((b"vdev %d event: %s(%d)\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), if_mgr_get_event_str(event), event);
    match ((event) as i128) {
        0 => '__kf_sw_1: {
            status = if_mgr_connect_start(vdev, event_data);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            status = if_mgr_connect_complete(vdev, event_data);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            status = if_mgr_ap_start_bss(vdev, event_data);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            status = if_mgr_ap_start_bss_complete(vdev, event_data);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            status = if_mgr_ap_stop_bss(vdev, event_data);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            status = if_mgr_ap_stop_bss_complete(vdev, event_data);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            status = if_mgr_disconnect_start(vdev, event_data);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            status = if_mgr_disconnect_complete(vdev, event_data);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            status = if_mgr_validate_candidate(vdev, event_data);
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            status = if_mgr_ap_csa_start(vdev, event_data);
            break '__kf_sw_1;
        },
        18 => '__kf_sw_1: {
            status = if_mgr_ap_csa_complete(vdev, event_data);
            break '__kf_sw_1;
        },
        19 => '__kf_sw_1: {
            status = if_mgr_sta_csa_complete(vdev, event_data);
            break '__kf_sw_1;
        },
        20 => '__kf_sw_1: {
            status = if_mgr_connect_active(vdev, event_data);
            break '__kf_sw_1;
        },
        21 => '__kf_sw_1: {
            status = if_mgr_nan_pre_enable(vdev, event_data);
            break '__kf_sw_1;
        },
        22 => '__kf_sw_1: {
            status = if_mgr_nan_post_enable(vdev, event_data);
            break '__kf_sw_1;
        },
        23 => '__kf_sw_1: {
            status = if_mgr_nan_post_disable(vdev, event_data);
            break '__kf_sw_1;
        },
        24 => '__kf_sw_1: {
            status = if_mgr_ap_channel_selected(vdev, event_data);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            status = if_mgr_deliver_mbss_event(vdev, event, event_data);
        },
    }
    return status;
}

