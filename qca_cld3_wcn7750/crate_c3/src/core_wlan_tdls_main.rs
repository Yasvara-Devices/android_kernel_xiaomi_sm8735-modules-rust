// ===========================================================================
// LAYER 1: Module Core Logic — wlan_tdls_main
// Source: qcom/opensource/wlan/qcacld-3.0/components/tdls/core/src/wlan_tdls_main.c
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
    pub static mut tdls_soc_global: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
}
use __globals::tdls_soc_global;

// source line 56
unsafe extern "C" fn tdls_get_cmd_type_str(mut cmd_type: u32) -> *mut u8 {
    match ((cmd_type) as i128) {
        1 => '__kf_sw_1: {
            return ((b"TDLS_CMD_TX_ACTION\0".as_ptr()) as *mut u8);
        },
        2 => '__kf_sw_1: {
            return ((b"TDLS_CMD_ADD_STA\0".as_ptr()) as *mut u8);
        },
        3 => '__kf_sw_1: {
            return ((b"TDLS_CMD_CHANGE_STA\0".as_ptr()) as *mut u8);
        },
        4 => '__kf_sw_1: {
            return ((b"TDLS_CMD_ENABLE_LINK\0".as_ptr()) as *mut u8);
        },
        5 => '__kf_sw_1: {
            return ((b"TDLS_CMD_DISABLE_LINK\0".as_ptr()) as *mut u8);
        },
        6 => '__kf_sw_1: {
            return ((b"TDLS_CMD_CONFIG_FORCE_PEER\0".as_ptr()) as *mut u8);
        },
        7 => '__kf_sw_1: {
            return ((b"TDLS_CMD_REMOVE_FORCE_PEER\0".as_ptr()) as *mut u8);
        },
        8 => '__kf_sw_1: {
            return ((b"TDLS_CMD_STATS_UPDATE\0".as_ptr()) as *mut u8);
        },
        9 => '__kf_sw_1: {
            return ((b"TDLS_CMD_CONFIG_UPDATE\0".as_ptr()) as *mut u8);
        },
        10 => '__kf_sw_1: {
            return ((b"TDLS_CMD_SCAN_DONE\0".as_ptr()) as *mut u8);
        },
        11 => '__kf_sw_1: {
            return ((b"TDLS_CMD_SET_RESPONDER\0".as_ptr()) as *mut u8);
        },
        12 => '__kf_sw_1: {
            return ((b"TDLS_NOTIFY_STA_CONNECTION\0".as_ptr()) as *mut u8);
        },
        13 => '__kf_sw_1: {
            return ((b"TDLS_NOTIFY_STA_DISCONNECTION\0".as_ptr()) as *mut u8);
        },
        14 => '__kf_sw_1: {
            return ((b"TDLS_CMD_SET_TDLS_MODE\0".as_ptr()) as *mut u8);
        },
        15 => '__kf_sw_1: {
            return ((b"TDLS_CMD_SESSION_INCREMENT\0".as_ptr()) as *mut u8);
        },
        16 => '__kf_sw_1: {
            return ((b"TDLS_CMD_SESSION_DECREMENT\0".as_ptr()) as *mut u8);
        },
        17 => '__kf_sw_1: {
            return ((b"TDLS_CMD_TEARDOWN_LINKS\0".as_ptr()) as *mut u8);
        },
        18 => '__kf_sw_1: {
            return ((b"TDLS_NOTIFY_RESET_ADAPTERS\0".as_ptr()) as *mut u8);
        },
        19 => '__kf_sw_1: {
            return ((b"TDLS_CMD_GET_ALL_PEERS\0".as_ptr()) as *mut u8);
        },
        20 => '__kf_sw_1: {
            return ((b"TDLS_CMD_ANTENNA_SWITCH\0".as_ptr()) as *mut u8);
        },
        22 => '__kf_sw_1: {
            return ((b"TDLS_CMD_SET_OFFCHANMODE\0".as_ptr()) as *mut u8);
        },
        21 => '__kf_sw_1: {
            return ((b"TDLS_CMD_SET_OFFCHANNEL\0".as_ptr()) as *mut u8);
        },
        23 => '__kf_sw_1: {
            return ((b"TDLS_CMD_SET_SECOFFCHANOFFSET\0".as_ptr()) as *mut u8);
        },
        24 => '__kf_sw_1: {
            return ((b"TDLS_DELETE_ALL_PEERS_INDICATION\0".as_ptr()) as *mut u8);
        },
        25 => '__kf_sw_1: {
            return ((b"TDLS_CMD_START_BSS\0".as_ptr()) as *mut u8);
        },
        26 => '__kf_sw_1: {
            return ((b"TDLS_CMD_SET_LINK_UNFORCE\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"Invalid TDLS command\0".as_ptr()) as *mut u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 98
unsafe extern "C" fn tdls_get_event_type_str(mut event_type: u32) -> *mut u8 {
    match ((event_type) as i128) {
        0 => '__kf_sw_1: {
            return ((b"TDLS_SHOULD_DISCOVER\0".as_ptr()) as *mut u8);
        },
        1 => '__kf_sw_1: {
            return ((b"TDLS_SHOULD_TEARDOWN\0".as_ptr()) as *mut u8);
        },
        2 => '__kf_sw_1: {
            return ((b"TDLS_PEER_DISCONNECTED\0".as_ptr()) as *mut u8);
        },
        3 => '__kf_sw_1: {
            return ((b"TDLS_CONNECTION_TRACKER_NOTIFY\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"Invalid TDLS event\0".as_ptr()) as *mut u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 126
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_psoc_obj_create_notification(mut psoc: *mut wlan_objmgr_psoc, mut arg_list: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut tdls_soc_obj: *mut tdls_soc_priv_obj = ((__qdf_mem_malloc((648u64), ((b"tdls_psoc_obj_create_notification\0".as_ptr()) as *const u8), (((132 as i32)) as u32))) as *mut tdls_soc_priv_obj);
    if (!(!(tdls_soc_obj).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(tdls_soc_obj)).soc = psoc;
    status = wlan_objmgr_psoc_component_obj_attach(psoc, (((10 as i32)) as u32), ((tdls_soc_obj) as *mut core::ffi::c_void), (0 as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Failed to attach psoc tdls component\0".as_ptr()) as *const u8), ((b"tdls_psoc_obj_create_notification\0".as_ptr()) as *const u8));
        __qdf_mem_free(((tdls_soc_obj) as *mut core::ffi::c_void));
        return status;
    }
    tdls_soc_global = tdls_soc_obj;
    qdf_trace_msg((0 as u32), (((4 as i32)) as u32), ((b"%s: TDLS obj attach to psoc successfully\0".as_ptr()) as *const u8), ((b"tdls_psoc_obj_create_notification\0".as_ptr()) as *const u8));
    return status;
}

// source line 155
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_psoc_obj_destroy_notification(mut psoc: *mut wlan_objmgr_psoc, mut arg_list: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut tdls_soc_obj: *mut tdls_soc_priv_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((10 as i32)) as u32))) as *mut tdls_soc_priv_obj);
    if (!(!(tdls_soc_obj).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Failed to get tdls obj in psoc\0".as_ptr()) as *const u8), ((b"tdls_psoc_obj_destroy_notification\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = wlan_objmgr_psoc_component_obj_detach(psoc, (((10 as i32)) as u32), ((tdls_soc_obj) as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Failed to detach psoc tdls component\0".as_ptr()) as *const u8), ((b"tdls_psoc_obj_destroy_notification\0".as_ptr()) as *const u8));
    }
    __qdf_mem_free(((tdls_soc_obj) as *mut core::ffi::c_void));
    return status;
}

// source line 179
unsafe extern "C" fn tdls_vdev_init(mut vdev_obj: *mut tdls_vdev_priv_obj) -> u32 {
    let mut i: u8 = 0 as u8;
    let mut config: *mut tdls_config_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_config_params);
    let mut user_config: *mut tdls_user_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_user_config);
    let mut soc_obj: *mut tdls_soc_priv_obj = wlan_vdev_get_tdls_soc_obj((*(vdev_obj)).vdev);
    if (!(!(soc_obj).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: tdls soc obj NULL\0".as_ptr()) as *const u8), ((b"tdls_vdev_init\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    config = (((&raw mut (*(vdev_obj)).threshold_config)) as *mut tdls_config_params);
    user_config = (((&raw mut (*(soc_obj)).tdls_configs)) as *mut tdls_user_config);
    (*(config)).tx_period_t = (*(user_config)).tdls_tx_states_period;
    (*(config)).tx_packet_n = (*(user_config)).tdls_tx_pkt_threshold;
    (*(config)).discovery_tries_n = (*(user_config)).tdls_max_discovery_attempt;
    (*(config)).idle_timeout_t = (*(user_config)).tdls_idle_timeout;
    (*(config)).idle_packet_n = (*(user_config)).tdls_idle_pkt_threshold;
    (*(config)).rssi_trigger_threshold = (*(user_config)).tdls_rssi_trigger_threshold;
    (*(config)).rssi_teardown_threshold = (*(user_config)).tdls_rssi_teardown_threshold;
    (*(config)).rssi_delta = (((*(user_config)).tdls_rssi_delta) as i32);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((16 as i32)))) { break '__kf_loop_1; }
            qdf_list_create((((((((&raw mut (*(vdev_obj)).peer_list)) as *mut qdf_list_s)).wrapping_offset((i) as isize))) as *mut qdf_list_s), (((10 as i32)) as u32));
        }
    }
    qdf_mc_timer_init((((&raw mut (*(vdev_obj)).peer_update_timer)) as *mut qdf_mc_timer_s), (0 as u32), Some(tdls_ct_handler), (((*(vdev_obj)).vdev) as *mut core::ffi::c_void));
    qdf_mc_timer_init((((&raw mut (*(vdev_obj)).peer_discovery_timer)) as *mut qdf_mc_timer_s), (0 as u32), Some(tdls_discovery_timeout_peer_cb), (((*(vdev_obj)).vdev) as *mut core::ffi::c_void));
    (*(vdev_obj)).rx_mgmt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_rx_mgmt_frame);
    return (0 as u32);
}

// source line 219
unsafe extern "C" fn tdls_vdev_deinit(mut vdev_obj: *mut tdls_vdev_priv_obj) {
    qdf_mc_timer_stop_sync((((&raw mut (*(vdev_obj)).peer_update_timer)) as *mut qdf_mc_timer_s));
    qdf_mc_timer_stop_sync((((&raw mut (*(vdev_obj)).peer_discovery_timer)) as *mut qdf_mc_timer_s));
    qdf_mc_timer_destroy((((&raw mut (*(vdev_obj)).peer_update_timer)) as *mut qdf_mc_timer_s));
    qdf_mc_timer_destroy((((&raw mut (*(vdev_obj)).peer_discovery_timer)) as *mut qdf_mc_timer_s));
    __qdf_mem_free((((*(vdev_obj)).rx_mgmt) as *mut core::ffi::c_void));
    (*(vdev_obj)).rx_mgmt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_rx_mgmt_frame);
    tdls_peer_idle_timers_destroy(vdev_obj);
    tdls_free_peer_list(vdev_obj);
}

// source line 234
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_vdev_obj_create_notification(mut vdev: *mut wlan_objmgr_vdev, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut tdls_vdev_obj: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut tdls_soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut tdls_feature_flags: u32 = 0 as u32;
    '__lbl_err_attach: {
        '__lbl_err_vdev_init: {
            '__lbl_err_event_create: {
                '__lbl_err_register: {
                    __qdf_trace_noop((0 as u32), ((b"tdls vdev mode %d\0".as_ptr()) as *const u8), wlan_vdev_mlme_get_opmode(vdev));
                    if ((((wlan_vdev_mlme_get_opmode(vdev)) != ((0 as u32)))) && (((wlan_vdev_mlme_get_opmode(vdev)) != ((((2 as i32)) as u32))))) {
                        return (0 as u32);
                    }
                    tdls_soc_obj = wlan_vdev_get_tdls_soc_obj(vdev);
                    if (!(!(tdls_soc_obj).is_null())) {
                        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: get soc by vdev failed\0".as_ptr()) as *const u8), ((b"tdls_vdev_obj_create_notification\0".as_ptr()) as *const u8));
                        return (((2 as i32)) as u32);
                    }
                    tdls_feature_flags = ((*(tdls_soc_obj)).tdls_configs).tdls_feature_flags;
                    if (!((((tdls_feature_flags) & ((((32 as i32)) as u32)))) != 0)) {
                        __qdf_trace_noop((0 as u32), ((b"disabled in ini\0".as_ptr()) as *const u8));
                        return (((11 as i32)) as u32);
                    }
                    if ((*(tdls_soc_obj)).tdls_osif_init_cb).is_some() {
                        status = (((*(tdls_soc_obj)).tdls_osif_init_cb).unwrap_unchecked())(vdev);
                        if (((0 as u32)) != (status)) {
                            return status;
                        }
                    }
                    tdls_vdev_obj = ((__qdf_mem_malloc((992u64), ((b"tdls_vdev_obj_create_notification\0".as_ptr()) as *const u8), (((268 as i32)) as u32))) as *mut tdls_vdev_priv_obj);
                    if (!(!(tdls_vdev_obj).is_null())) {
                        status = (((2 as i32)) as u32);
                        break '__lbl_err_attach;
                    }
                    status = wlan_objmgr_vdev_component_obj_attach(vdev, (((10 as i32)) as u32), ((tdls_vdev_obj) as *mut core::ffi::c_void), (0 as u32));
                    if (((0 as u32)) != (status)) {
                        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Failed to attach vdev tdls component\0".as_ptr()) as *const u8), ((b"tdls_vdev_obj_create_notification\0".as_ptr()) as *const u8));
                        break '__lbl_err_attach;
                    }
                    (*(tdls_vdev_obj)).vdev = vdev;
                    status = tdls_vdev_init(tdls_vdev_obj);
                    if (((0 as u32)) != (status)) {
                        break '__lbl_err_vdev_init;
                    }
                    status = qdf_event_create((((&raw mut (*(tdls_vdev_obj)).tdls_teardown_comp)) as *mut qdf_evt));
                    if (((0 as u32)) != (status)) {
                        break '__lbl_err_event_create;
                    }
                    pdev = wlan_vdev_get_pdev(vdev);
                    status = ucfg_scan_register_event_handler(pdev, Some(tdls_scan_complete_event_handler), ((tdls_soc_obj) as *mut core::ffi::c_void));
                    if (((0 as u32)) != (status)) {
                        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: scan event register failed \0".as_ptr()) as *const u8), ((b"tdls_vdev_obj_create_notification\0".as_ptr()) as *const u8));
                        break '__lbl_err_register;
                    }
                    __qdf_trace_noop((0 as u32), ((b"tdls object attach to vdev successfully\0".as_ptr()) as *const u8));
                    return status;
                } // label: err_register
                qdf_event_destroy((((&raw mut (*(tdls_vdev_obj)).tdls_teardown_comp)) as *mut qdf_evt));
            } // label: err_event_create
            tdls_vdev_deinit(tdls_vdev_obj);
        } // label: err_vdev_init
        wlan_objmgr_vdev_component_obj_detach(vdev, (((10 as i32)) as u32), ((tdls_vdev_obj) as *mut core::ffi::c_void));
    } // label: err_attach
    if ((*(tdls_soc_obj)).tdls_osif_deinit_cb).is_some() {
        (((*(tdls_soc_obj)).tdls_osif_deinit_cb).unwrap_unchecked())(vdev);
    }
    if !(tdls_vdev_obj).is_null() {
        __qdf_mem_free(((tdls_vdev_obj) as *mut core::ffi::c_void));
        tdls_vdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    }
    return status;
    0 as u32
}

// source line 324
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_vdev_obj_destroy_notification(mut vdev: *mut wlan_objmgr_vdev, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut tdls_vdev_obj: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut tdls_soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut tdls_feature_flags: u32 = 0 as u32;
    __qdf_trace_noop((0 as u32), ((b"tdls vdev mode %d\0".as_ptr()) as *const u8), wlan_vdev_mlme_get_opmode(vdev));
    if ((((wlan_vdev_mlme_get_opmode(vdev)) != ((0 as u32)))) && (((wlan_vdev_mlme_get_opmode(vdev)) != ((((2 as i32)) as u32))))) {
        return (0 as u32);
    }
    tdls_soc_obj = wlan_vdev_get_tdls_soc_obj(vdev);
    if (!(!(tdls_soc_obj).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: get soc by vdev failed\0".as_ptr()) as *const u8), ((b"tdls_vdev_obj_destroy_notification\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    tdls_feature_flags = ((*(tdls_soc_obj)).tdls_configs).tdls_feature_flags;
    if (!((((tdls_feature_flags) & ((((32 as i32)) as u32)))) != 0)) {
        __qdf_trace_noop((0 as u32), ((b"disabled in ini\0".as_ptr()) as *const u8));
        return (((11 as i32)) as u32);
    }
    tdls_vdev_obj = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (((10 as i32)) as u32))) as *mut tdls_vdev_priv_obj);
    if (!(!(tdls_vdev_obj).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Failed to get tdls vdev object\0".as_ptr()) as *const u8), ((b"tdls_vdev_obj_destroy_notification\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if wlan_vdev_mlme_is_mlo_vdev(vdev) {
        if (((((19 as i32)) as u32)) != (qdf_mc_timer_get_current_state((((&raw mut (*(tdls_vdev_obj)).peer_discovery_timer)) as *mut qdf_mc_timer_s)))) {
            qdf_mc_timer_stop((((&raw mut (*(tdls_vdev_obj)).peer_discovery_timer)) as *mut qdf_mc_timer_s));
        }
        if !((*(tdls_vdev_obj)).rx_mgmt).is_null() {
            __qdf_mem_free((((*(tdls_vdev_obj)).rx_mgmt) as *mut core::ffi::c_void));
            (*(tdls_vdev_obj)).rx_mgmt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_rx_mgmt_frame);
        }
    }
    qdf_event_destroy((((&raw mut (*(tdls_vdev_obj)).tdls_teardown_comp)) as *mut qdf_evt));
    tdls_vdev_deinit(tdls_vdev_obj);
    status = wlan_objmgr_vdev_component_obj_detach(vdev, (((10 as i32)) as u32), ((tdls_vdev_obj) as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Failed to detach vdev tdls component\0".as_ptr()) as *const u8), ((b"tdls_vdev_obj_destroy_notification\0".as_ptr()) as *const u8));
    }
    if ((*(tdls_soc_obj)).tdls_osif_deinit_cb).is_some() {
        (((*(tdls_soc_obj)).tdls_osif_deinit_cb).unwrap_unchecked())(vdev);
    }
    __qdf_mem_free(((tdls_vdev_obj) as *mut core::ffi::c_void));
    return status;
}

// source line 390
unsafe extern "C" fn __tdls_get_all_peers_from_list(mut get_tdls_peers: *mut tdls_get_all_peers) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut len: i32 = 0 as i32;
    let mut init_len: i32 = 0 as i32;
    let mut head: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut p_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut curr_peer: *mut tdls_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buf_len: i32 = 0 as i32;
    let mut tdls_vdev: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut status: u32 = 0 as u32;
    qdf_trace_msg((0 as u32), (((4 as i32)) as u32), ((b"%s: Enter \0".as_ptr()) as *const u8), ((b"__tdls_get_all_peers_from_list\0".as_ptr()) as *const u8));
    buf = (*(get_tdls_peers)).buf;
    buf_len = (*(get_tdls_peers)).buf_len;
    if ((wlan_vdev_is_up((*(get_tdls_peers)).vdev)) != ((0 as u32))) {
        len = scnprintf(buf, ((buf_len) as u64), ((b"\nSTA is not associated\n\0".as_ptr()) as *const u8));
        return len;
    }
    tdls_vdev = wlan_vdev_get_tdls_vdev_obj((*(get_tdls_peers)).vdev);
    if (!(!(tdls_vdev).is_null())) {
        len = scnprintf(buf, ((buf_len) as u64), ((b"TDLS not enabled\n\0".as_ptr()) as *const u8));
        return len;
    }
    init_len = buf_len;
    len = scnprintf(buf, ((buf_len) as u64), ((b"\n%-18s%-3s%-4s%-3s%-5s\n\0".as_ptr()) as *const u8), ((b"MAC\0".as_ptr()) as *mut u8), ((b"Id\0".as_ptr()) as *mut u8), ((b"cap\0".as_ptr()) as *mut u8), ((b"up\0".as_ptr()) as *mut u8), ((b"RSSI\0".as_ptr()) as *mut u8));
    { let __old = buf; let __nv = __old.wrapping_offset((len) as isize); buf = __nv; __nv };
    { let __old = buf_len; let __nv = __old.wrapping_sub(len); buf_len = __nv; __nv };
    len = scnprintf(buf, ((buf_len) as u64), ((b"---------------------------------\n\0".as_ptr()) as *const u8));
    { let __old = buf; let __nv = __old.wrapping_offset((len) as isize); buf = __nv; __nv };
    { let __old = buf_len; let __nv = __old.wrapping_sub(len); buf_len = __nv; __nv };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((16 as i32)))) { break '__kf_loop_1; }
            head = (((((((&raw mut (*(tdls_vdev)).peer_list)) as *mut qdf_list_s)).wrapping_offset((i) as isize))) as *mut qdf_list_s);
            status = qdf_list_peek_front(head, (((&raw mut (p_node))) as *mut *mut list_head));
            '__kf_loop_2: while (((0 as u32)) == (status)) {
                curr_peer = { {
}
(((((((p_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut tdls_peer) };
                if ((buf_len) < ((33 as i32))) {
                    break '__kf_loop_2;
                }
                len = scnprintf(buf, ((buf_len) as u64), ((b"%pM%4s%3s%5d\n\0".as_ptr()) as *const u8), (((&raw mut ((*(curr_peer)).peer_mac).bytes)) as *mut u8), (if (((*(curr_peer)).tdls_support) == ((1 as i32))) { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }), (if (((((((4 as i32)) as u32)) == ((*(curr_peer)).link_status))) || ((((((5 as i32)) as u32)) == ((*(curr_peer)).link_status)))) { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }), (((*(curr_peer)).rssi) as i32));
                { let __old = buf; let __nv = __old.wrapping_offset((len) as isize); buf = __nv; __nv };
                { let __old = buf_len; let __nv = __old.wrapping_sub(len); buf_len = __nv; __nv };
                status = qdf_list_peek_next(head, p_node, (((&raw mut (p_node))) as *mut *mut list_head));
            }
        }
    }
    qdf_trace_msg((0 as u32), (((4 as i32)) as u32), ((b"%s: Exit \0".as_ptr()) as *const u8), ((b"__tdls_get_all_peers_from_list\0".as_ptr()) as *const u8));
    return ((init_len).wrapping_sub(buf_len));
}

// source line 463
unsafe extern "C" fn tdls_get_all_peers_from_list(mut get_tdls_peers: *mut tdls_get_all_peers) {
    let mut len: i32 = 0 as i32;
    let mut tdls_soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut indication: tdls_osif_indication = core::mem::zeroed::<tdls_osif_indication>();
    if (!(!(get_tdls_peers).is_null())) {
        return;
    }
    if (((!(!((*(get_tdls_peers)).vdev).is_null()))) || ((!(!((*(get_tdls_peers)).buf).is_null())))) {
        __qdf_mem_free(((get_tdls_peers) as *mut core::ffi::c_void));
        return;
    }
    len = __tdls_get_all_peers_from_list(get_tdls_peers);
    (indication).status = ((len) as u32);
    (indication).vdev = (*(get_tdls_peers)).vdev;
    tdls_soc_obj = wlan_vdev_get_tdls_soc_obj((*(get_tdls_peers)).vdev);
    if ((!(tdls_soc_obj).is_null()) && (((*(tdls_soc_obj)).tdls_event_cb).is_some())) {
        (((*(tdls_soc_obj)).tdls_event_cb).unwrap_unchecked())((*(tdls_soc_obj)).tdls_evt_cb_data, (((9 as i32)) as u32), (((&raw mut (indication))) as *mut tdls_osif_indication));
    }
    __qdf_mem_free(((get_tdls_peers) as *mut core::ffi::c_void));
}

// source line 501
unsafe extern "C" fn tdls_process_reset_all_peers(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut staidx: u8 = 0 as u8;
    let mut curr_peer: *mut tdls_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    let mut tdls_vdev: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut tdls_soc: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut reset_session_id: u8 = 0 as u8;
    status = tdls_get_vdev_objects(vdev, (((&raw mut (tdls_vdev))) as *mut *mut tdls_vdev_priv_obj), (((&raw mut (tdls_soc))) as *mut *mut tdls_soc_priv_obj));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: tdls objects are NULL \0".as_ptr()) as *const u8), ((b"tdls_process_reset_all_peers\0".as_ptr()) as *const u8));
        return status;
    }
    reset_session_id = (*(tdls_vdev)).session_id;
    {
        staidx = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = staidx; let __nv = (__old).wrapping_add(1); staidx = __nv; __old }; }
            if !(((((staidx) as i32)) < ((((*(tdls_soc)).max_num_tdls_sta) as i32)))) { break '__kf_loop_1; }
            if (!(((*((((&raw mut (*(tdls_soc)).tdls_conn_info)) as *mut tdls_conn_info)).wrapping_offset((staidx) as isize))).valid_entry)) {
                continue '__kf_loop_1;
            }
            if ((((((*((((&raw mut (*(tdls_soc)).tdls_conn_info)) as *mut tdls_conn_info)).wrapping_offset((staidx) as isize))).session_id) as i32)) != (((reset_session_id) as i32))) {
                continue '__kf_loop_1;
            }
            curr_peer = tdls_find_all_peer(tdls_soc, (((((&raw mut (((*((((&raw mut (*(tdls_soc)).tdls_conn_info)) as *mut tdls_conn_info)).wrapping_offset((staidx) as isize))).peer_mac).bytes)) as *mut u8)) as *const u8));
            if (!(!(curr_peer).is_null())) {
                continue '__kf_loop_1;
            }
            qdf_trace_msg((0 as u32), (((4 as i32)) as u32), ((b"%s: vdev %d indicate TDLS teardown %pM\0".as_ptr()) as *const u8), ((b"tdls_process_reset_all_peers\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(tdls_vdev)).vdev)) as i32), (((&raw mut ((*(curr_peer)).peer_mac).bytes)) as *mut u8));
            status = tdls_indicate_teardown(tdls_vdev, curr_peer, (((26 as i32)) as u16));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: vdev %d teardown indication failed for peer %pM\0".as_ptr()) as *const u8), ((b"tdls_process_reset_all_peers\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(tdls_vdev)).vdev)) as i32), (((&raw mut ((*(curr_peer)).peer_mac).bytes)) as *mut u8));
                continue '__kf_loop_1;
            }
            tdls_reset_peer(tdls_vdev, (((((&raw mut ((*(curr_peer)).peer_mac).bytes)) as *mut u8)) as *const u8));
            tdls_decrement_peer_count(vdev, tdls_soc);
            ((*((((&raw mut (*(tdls_soc)).tdls_conn_info)) as *mut tdls_conn_info)).wrapping_offset((staidx) as isize))).valid_entry = ((0 as i32)) != 0;
            ((*((((&raw mut (*(tdls_soc)).tdls_conn_info)) as *mut tdls_conn_info)).wrapping_offset((staidx) as isize))).session_id = (((255 as i32)) as u8);
            ((*((((&raw mut (*(tdls_soc)).tdls_conn_info)) as *mut tdls_conn_info)).wrapping_offset((staidx) as isize))).index = (((255 as i32)) as u8);
            qdf_mem_zero((((((&raw mut ((*((((&raw mut (*(tdls_soc)).tdls_conn_info)) as *mut tdls_conn_info)).wrapping_offset((staidx) as isize))).peer_mac)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((6u64)) as u32));
        }
    }
    return status;
}

// source line 571
unsafe extern "C" fn tdls_reset_all_peers(mut delete_all_peers_ind: *mut tdls_delete_all_peers_params) -> u32 {
    let mut status: u32 = 0 as u32;
    if (((!(!(delete_all_peers_ind).is_null()))) || ((!(!((*(delete_all_peers_ind)).vdev).is_null())))) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: invalid param\0".as_ptr()) as *const u8), ((b"tdls_reset_all_peers\0".as_ptr()) as *const u8));
        __qdf_mem_free(((delete_all_peers_ind) as *mut core::ffi::c_void));
        return (((4 as i32)) as u32);
    }
    status = tdls_process_reset_all_peers((*(delete_all_peers_ind)).vdev);
    wlan_objmgr_vdev_release_ref((*(delete_all_peers_ind)).vdev, (((16 as i32)) as u32));
    __qdf_mem_free(((delete_all_peers_ind) as *mut core::ffi::c_void));
    return status;
}

// source line 592
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_handle_start_bss(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut tdls_vdev: *mut wlan_objmgr_vdev = tdls_get_vdev(psoc, (((17 as i32)) as u32));
    if (!(!(tdls_vdev).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Unable get the tdls vdev\0".as_ptr()) as *const u8), ((b"tdls_handle_start_bss\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    tdls_set_tdls_offchannelmode(tdls_vdev, (3 as i32));
    wlan_objmgr_vdev_release_ref(tdls_vdev, (((17 as i32)) as u32));
    return (0 as u32);
}

// source line 609
unsafe extern "C" fn tdls_handle_link_unforce(mut vdev: *mut wlan_objmgr_vdev) {
    let mut req: tdls_action_frame_request = { let mut __init: tdls_action_frame_request = core::mem::zeroed();
__init.vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
__init };
    (req).vdev = vdev;
    ((req).tdls_mgmt).frame_type = (((15 as i32)) as u8);
    __qdf_trace_noop((0 as u32), ((b"set vdev %d unforce\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
    tdls_set_link_mode((((&raw mut (req))) as *mut tdls_action_frame_request));
}

// source line 620
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_process_cmd(mut msg: *mut scheduler_msg) -> u32 {
    let mut status: u32 = (0 as u32);
    if (((!(!(msg).is_null()))) || ((!(!((*(msg)).bodyptr).is_null())))) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: msg %s is NULL\0".as_ptr()) as *const u8), ((b"tdls_process_cmd\0".as_ptr()) as *const u8), (if (!(!(msg).is_null())) { ((b"\0".as_ptr()) as *mut u8) } else { ((b"body ptr\0".as_ptr()) as *mut u8) }));
        {
            {
            }
        }
        return (((29 as i32)) as u32);
    }
    __qdf_trace_noop((0 as u32), ((b" %s(%d)\0".as_ptr()) as *const u8), tdls_get_cmd_type_str((((*(msg)).r#type) as u32)), (((*(msg)).r#type) as i32));
    match (((((*(msg)).r#type) as i32)) as i128) {
        1 => '__kf_sw_1: {
            tdls_process_mgmt_req((((*(msg)).bodyptr) as *mut tdls_action_frame_request));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            tdls_process_add_peer((((*(msg)).bodyptr) as *mut tdls_add_peer_request));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            tdls_process_update_peer((((*(msg)).bodyptr) as *mut tdls_update_peer_request));
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            tdls_process_enable_link((((*(msg)).bodyptr) as *mut tdls_oper_request));
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            tdls_process_del_peer((((*(msg)).bodyptr) as *mut tdls_oper_request));
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            tdls_process_setup_peer((((*(msg)).bodyptr) as *mut tdls_oper_request));
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            tdls_process_remove_force_peer((((*(msg)).bodyptr) as *mut tdls_oper_request));
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            tdls_set_responder((((*(msg)).bodyptr) as *mut tdls_set_responder_req));
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            tdls_scan_done_callback((((*(msg)).bodyptr) as *mut tdls_soc_priv_obj));
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            tdls_notify_sta_connect((((*(msg)).bodyptr) as *mut tdls_sta_notify_params));
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            tdls_notify_sta_disconnect((((*(msg)).bodyptr) as *mut tdls_sta_notify_params));
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            tdls_set_operation_mode((((*(msg)).bodyptr) as *mut tdls_set_mode_params));
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            tdls_process_decrement_active_session((((*(msg)).bodyptr) as *mut wlan_objmgr_psoc));
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            tdls_process_policy_mgr_notification((((*(msg)).bodyptr) as *mut wlan_objmgr_psoc));
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            tdls_teardown_connections((((*(msg)).bodyptr) as *mut tdls_link_teardown));
            break '__kf_sw_1;
        },
        18 => '__kf_sw_1: {
            tdls_notify_reset_adapter((((*(msg)).bodyptr) as *mut wlan_objmgr_vdev));
            break '__kf_sw_1;
        },
        20 => '__kf_sw_1: {
            tdls_process_antenna_switch((((*(msg)).bodyptr) as *mut tdls_antenna_switch_request));
            break '__kf_sw_1;
        },
        19 => '__kf_sw_1: {
            tdls_get_all_peers_from_list((((*(msg)).bodyptr) as *mut tdls_get_all_peers));
            break '__kf_sw_1;
        },
        21 => '__kf_sw_1: {
            tdls_process_set_offchannel((((*(msg)).bodyptr) as *mut tdls_set_offchannel));
            break '__kf_sw_1;
        },
        22 => '__kf_sw_1: {
            tdls_process_set_offchan_mode((((*(msg)).bodyptr) as *mut tdls_set_offchanmode));
            break '__kf_sw_1;
        },
        23 => '__kf_sw_1: {
            tdls_process_set_secoffchanneloffset((((*(msg)).bodyptr) as *mut tdls_set_secoffchanneloffset));
            break '__kf_sw_1;
        },
        24 => '__kf_sw_1: {
            tdls_reset_all_peers((((*(msg)).bodyptr) as *mut tdls_delete_all_peers_params));
            break '__kf_sw_1;
        },
        25 => '__kf_sw_1: {
            tdls_handle_start_bss((((*(msg)).bodyptr) as *mut wlan_objmgr_psoc));
            break '__kf_sw_1;
        },
        26 => '__kf_sw_1: {
            tdls_handle_link_unforce((((*(msg)).bodyptr) as *mut wlan_objmgr_vdev));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return status;
}

// source line 716
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_process_evt(mut msg: *mut scheduler_msg) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut notify: *mut tdls_event_notify = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_event_notify);
    let mut event: *mut tdls_event_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_event_info);
    if (((!(!(msg).is_null()))) || ((!(!((*(msg)).bodyptr).is_null())))) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: msg is not valid: %pK\0".as_ptr()) as *const u8), ((b"tdls_process_evt\0".as_ptr()) as *const u8), msg);
        return (((29 as i32)) as u32);
    }
    notify = (((*(msg)).bodyptr) as *mut tdls_event_notify);
    vdev = (*(notify)).vdev;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: NULL vdev object\0".as_ptr()) as *const u8), ((b"tdls_process_evt\0".as_ptr()) as *const u8));
        __qdf_mem_free(((notify) as *mut core::ffi::c_void));
        return (((29 as i32)) as u32);
    }
    event = (((&raw mut (*(notify)).event)) as *mut tdls_event_info);
    __qdf_trace_noop((0 as u32), ((b" %s(%d)\0".as_ptr()) as *const u8), tdls_get_event_type_str((((*(event)).message_type) as u32)), (((*(event)).message_type) as i32));
    match (((((*(event)).message_type) as i32)) as i128) {
        0 => '__kf_sw_1: {
            tdls_process_should_discover(vdev, event);
            break '__kf_sw_1;
        },
        1 | 2 => '__kf_sw_1: {
            tdls_process_should_teardown(vdev, event);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            tdls_process_connection_tracker_notify(vdev, event);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    wlan_objmgr_vdev_release_ref(vdev, (((16 as i32)) as u32));
    __qdf_mem_free(((notify) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 759
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_timer_restart(mut vdev: *mut wlan_objmgr_vdev, mut timer: *mut qdf_mc_timer_s, mut expiration_time: u32) {
    if (!(wlan_cm_is_vdev_connected(vdev))) {
        __qdf_trace_noop((0 as u32), ((b"vdev:%d is not connected. Can't restart timer\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return;
    }
    if (((((21 as i32)) as u32)) != (qdf_mc_timer_get_current_state(timer))) {
        qdf_mc_timer_start(timer, expiration_time);
    }
}

// source line 779
unsafe extern "C" fn tdls_monitor_timers_stop(mut tdls_vdev: *mut tdls_vdev_priv_obj) {
    if (!(wlan_vdev_mlme_is_mlo_vdev((*(tdls_vdev)).vdev))) {
        qdf_mc_timer_stop_sync((((&raw mut (*(tdls_vdev)).peer_discovery_timer)) as *mut qdf_mc_timer_s));
    }
}

// source line 793
unsafe extern "C" fn tdls_peer_idle_timers_stop(mut tdls_vdev: *mut tdls_vdev_priv_obj) {
    let mut i: i32 = 0 as i32;
    let mut head: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut p_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut curr_peer: *mut tdls_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    let mut status: u32 = 0 as u32;
    (*(tdls_vdev)).discovery_peer_cnt = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((16 as i32)))) { break '__kf_loop_1; }
            head = (((((((&raw mut (*(tdls_vdev)).peer_list)) as *mut qdf_list_s)).wrapping_offset((i) as isize))) as *mut qdf_list_s);
            status = qdf_list_peek_front(head, (((&raw mut (p_node))) as *mut *mut list_head));
            '__kf_loop_2: while (((0 as u32)) == (status)) {
                curr_peer = { {
}
(((((((p_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut tdls_peer) };
                if (*(curr_peer)).is_peer_idle_timer_initialised {
                    qdf_mc_timer_stop_sync((((&raw mut (*(curr_peer)).peer_idle_timer)) as *mut qdf_mc_timer_s));
                }
                status = qdf_list_peek_next(head, p_node, (((&raw mut (p_node))) as *mut *mut list_head));
            }
        }
    }
}

// source line 823
unsafe extern "C" fn tdls_ct_timers_stop(mut tdls_vdev: *mut tdls_vdev_priv_obj) {
    qdf_mc_timer_stop_sync((((&raw mut (*(tdls_vdev)).peer_update_timer)) as *mut qdf_mc_timer_s));
    tdls_peer_idle_timers_stop(tdls_vdev);
}

// source line 836
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_timers_stop(mut tdls_vdev: *mut tdls_vdev_priv_obj) {
    __qdf_trace_noop((0 as u32), ((b"Stop TDLS timers\0".as_ptr()) as *const u8));
    tdls_monitor_timers_stop(tdls_vdev);
    tdls_ct_timers_stop(tdls_vdev);
}

// source line 843
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_get_vdev_objects(mut vdev: *mut wlan_objmgr_vdev, mut tdls_vdev_obj: *mut *mut tdls_vdev_priv_obj, mut tdls_soc_obj: *mut *mut tdls_soc_priv_obj) -> u32 {
    let mut device_mode: u32 = 0 as u32;
    if (!(!(vdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(tdls_vdev_obj)) = wlan_vdev_get_tdls_vdev_obj(vdev);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj)) == ((*(tdls_vdev_obj)))) {
        return (((16 as i32)) as u32);
    }
    (*(tdls_soc_obj)) = wlan_vdev_get_tdls_soc_obj(vdev);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj)) == ((*(tdls_soc_obj)))) {
        return (((16 as i32)) as u32);
    }
    device_mode = wlan_vdev_mlme_get_opmode(vdev);
    if ((((device_mode) != ((0 as u32)))) && (((device_mode) != ((((2 as i32)) as u32))))) {
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 870
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_get_6g_pwr_for_power_type(mut vdev: *mut wlan_objmgr_vdev, mut freq: u32, mut pwr_typ: i32) -> u32 {
    let mut pdev: *mut wlan_objmgr_pdev = wlan_vdev_get_pdev(vdev);
    let mut chan: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut chn_idx: u8 = 0 as u8;
    let mut num_chan: u8 = 0 as u8;
    let mut band_mask: u8 = (((4 as u64)) as u8);
    let mut tx_power: u32 = (0 as u32);
    if (!(!(pdev).is_null())) {
        return (0 as u32);
    }
    if (!(wlan_reg_is_6ghz_chan_freq(((freq) as u16)))) {
        return (0 as u32);
    }
    chan = ((__qdf_mem_malloc((3672 as u64), ((b"tdls_get_6g_pwr_for_power_type\0".as_ptr()) as *const u8), (((887 as i32)) as u32))) as *mut regulatory_channel);
    if (!(!(chan).is_null())) {
        return (0 as u32);
    }
    num_chan = ((wlan_reg_get_band_channel_list_for_pwrmode(pdev, band_mask, chan, (6 as i32), ((0 as i32)) != 0)) as u8);
    {
        chn_idx = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = chn_idx; let __nv = (__old).wrapping_add(1); chn_idx = __nv; __old }; }
            if !(((((chn_idx) as i32)) < (((num_chan) as i32)))) { break '__kf_loop_1; }
            if ((((*(chan).wrapping_offset((chn_idx) as isize))).center_freq) == (freq)) {
                __qdf_trace_noop((0 as u32), ((b"VLP power for channel %d is %d\0".as_ptr()) as *const u8), ((*(chan).wrapping_offset((chn_idx) as isize))).center_freq, ((*(chan).wrapping_offset((chn_idx) as isize))).tx_power);
                tx_power = ((((*(chan).wrapping_offset((chn_idx) as isize))).tx_power) as u32);
            }
        }
    }
    __qdf_mem_free(((chan) as *mut core::ffi::c_void));
    return tx_power;
}

// source line 910
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_is_6g_freq_allowed(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> bool {
    let mut is_allowed: bool = ((0 as i32)) != 0;
    let mut chan_idx: u8 = 0 as u8;
    if (!(!(pdev).is_null())) {
        return ((0 as i32)) != 0;
    }
    if (!(wlan_reg_is_6ghz_chan_freq(((freq) as u16)))) {
        return ((0 as i32)) != 0;
    }
    if (!(wlan_cfg80211_tdls_is_fw_6ghz_capable(pdev))) {
        return ((0 as i32)) != 0;
    }
    chan_idx = ((wlan_reg_get_chan_enum_for_freq(freq)) as u8);
    if (((((wlan_reg_is_6ghz_psc_chan_freq(((freq) as u16))) as i32)) != 0) && ((((wlan_reg_is_freq_idx_enabled(pdev, ((chan_idx) as u32), (6 as i32))) as i32)) != 0)) {
        is_allowed = ((1 as i32)) != 0;
    }
    return is_allowed;
}

// source line 958
unsafe extern "C" fn tdls_check_support_upto_11be(mut tdls_support_enable: u8, mut bss_chan: *mut wlan_channel) -> bool {
    if (((((((((tdls_support_enable) as i32)) & ((4 as i32)))) != 0) && (!(bss_chan).is_null()))) && ((((*(bss_chan)).ch_phymode) > ((((40 as i32)) as u32))))) {
        return ((0 as i32)) != 0;
    } else {
        return ((1 as i32)) != 0;
    }
    false
}

// source line 984
unsafe extern "C" fn tdls_check_support_bit(mut vdev: *mut wlan_objmgr_vdev, mut tdls_soc_obj: *mut tdls_soc_priv_obj) -> bool {
    let mut bss_chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut support_enable: u8 = ((*(tdls_soc_obj)).tdls_configs).tdls_support_enable;
    if (((((support_enable) as i32)) & ((1 as i32)))) != 0 {
        return ((1 as i32)) != 0;
    }
    bss_chan = wlan_vdev_mlme_get_bss_chan(vdev);
    if (((((((((support_enable) as i32)) & ((2 as i32)))) != 0) && (!(bss_chan).is_null()))) && ((((*(bss_chan)).ch_phymode) > ((((30 as i32)) as u32))))) {
        return ((0 as i32)) != 0;
    }
    if (!(tdls_check_support_upto_11be(support_enable, bss_chan))) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 1005
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_check_is_user_tdls_enable(mut tdls_soc_obj: *mut tdls_soc_priv_obj) -> bool {
    return (*(tdls_soc_obj)).is_user_tdls_enable;
}

// source line 1010
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_check_is_tdls_allowed(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut tdls_vdev_obj: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut tdls_soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut state: bool = false;
    let mut ch_freq: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut connection_count: u32 = 0 as u32;
    let mut sta_count: u8 = 0 as u8;
    let mut p2p_cli_count: u8 = 0 as u8;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    '__lbl_exit: {
        state = ((0 as i32)) != 0;
        pdev = wlan_vdev_get_pdev(vdev);
        if (!(!(pdev).is_null())) {
            return ((0 as i32)) != 0;
        }
        status = wlan_objmgr_vdev_try_get_ref(vdev, (((17 as i32)) as u32));
        if (((0 as u32)) != (status)) {
            return state;
        }
        status = tdls_get_vdev_objects(vdev, (((&raw mut (tdls_vdev_obj))) as *mut *mut tdls_vdev_priv_obj), (((&raw mut (tdls_soc_obj))) as *mut *mut tdls_soc_priv_obj));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Failed to get TDLS objects\0".as_ptr()) as *const u8), ((b"tdls_check_is_tdls_allowed\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        if (!(tdls_check_support_bit(vdev, tdls_soc_obj))) {
            __qdf_trace_noop((0 as u32), ((b"tdls not enabled %d\0".as_ptr()) as *const u8), ((((*(tdls_soc_obj)).tdls_configs).tdls_support_enable) as i32));
            break '__lbl_exit;
        }
        if (((((wlan_vdev_mlme_is_mlo_vdev(vdev)) as i32)) != 0) && ((!(wlan_tdls_is_fw_11be_mlo_capable((*(tdls_soc_obj)).soc))))) {
            __qdf_trace_noop((0 as u32), ((b"TDLS not supported on MLO vdev\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        if wlan_nan_is_disc_active((*(tdls_soc_obj)).soc) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: NAN active. NAN+TDLS not supported\0".as_ptr()) as *const u8), ((b"tdls_check_is_tdls_allowed\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        if (!(tdls_check_is_user_tdls_enable(tdls_soc_obj))) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: TDLS Disabled from userspace\0".as_ptr()) as *const u8), ((b"tdls_check_is_tdls_allowed\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        connection_count = policy_mgr_get_connection_count_with_mlo((*(tdls_soc_obj)).soc);
        sta_count = ((policy_mgr_mode_specific_connection_count((*(tdls_soc_obj)).soc, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) as u8);
        p2p_cli_count = ((policy_mgr_mode_specific_connection_count((*(tdls_soc_obj)).soc, (((2 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) as u8);
        if ((((((connection_count) == ((((1 as i32)) as u32)))) && ((((((sta_count) as i32)) != 0) || ((((p2p_cli_count) as i32)) != 0))))) || (((((connection_count) > ((((1 as i32)) as u32)))) && ((((tdls_is_concurrency_allowed((*(tdls_soc_obj)).soc)) as i32)) != 0)))) {
            state = ((1 as i32)) != 0;
        } else {
            qdf_trace_msg((0 as u32), (((3 as i32)) as u32), ((b"%s: vdev:%d Concurrent sessions exist disable TDLS\0".as_ptr()) as *const u8), ((b"tdls_check_is_tdls_allowed\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
            state = ((0 as i32)) != 0;
            break '__lbl_exit;
        }
        if ((((wlan_vdev_mlme_get_opmode(vdev)) == ((((2 as i32)) as u32)))) && ((((sta_count) as i32)) != 0)) {
            qdf_trace_msg((0 as u32), (((3 as i32)) as u32), ((b"%s: vdev:%d Concurrent STA exists. TDLS not allowed for P2P vdev\0".as_ptr()) as *const u8), ((b"tdls_check_is_tdls_allowed\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
            state = ((0 as i32)) != 0;
            break '__lbl_exit;
        }
        ch_freq = wlan_get_operation_chan_freq(vdev);
        if (((((wlan_reg_is_6ghz_chan_freq(((ch_freq) as u16))) as i32)) != 0) && ((!(tdls_is_6g_freq_allowed(pdev, ch_freq))))) {
            __qdf_trace_noop((0 as u32), ((b"6GHz freq:%d not allowed for TDLS\0".as_ptr()) as *const u8), ch_freq);
            state = ((0 as i32)) != 0;
        }
    } // label: exit
    wlan_objmgr_vdev_release_ref(vdev, (((17 as i32)) as u32));
    return state;
    false
}

// source line 1097
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_is_concurrency_allowed(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    if policy_mgr_is_mlo_in_mode_emlsr(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)) {
        __qdf_trace_noop((0 as u32), ((b"eMLSR STA present. Don't allow TDLS\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (!((wlan_psoc_nif_fw_ext2_cap_get(psoc, (((256 as i32)) as u32))) != 0)) {
        __qdf_trace_noop((0 as u32), ((b"fw cap is not advertised\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if ((policy_mgr_get_connection_count_with_mlo(psoc)) > ((((3 as i32)) as u32))) {
        return ((0 as i32)) != 0;
    }
    if ((policy_mgr_mode_specific_connection_count_with_mlo(psoc, (0 as u32))) > ((((1 as i32)) as u32))) {
        __qdf_trace_noop((0 as u32), ((b"More than one STA exist. Don't allow TDLS\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if policy_mgr_is_mcc_on_any_sta_vdev(psoc) {
        __qdf_trace_noop((0 as u32), ((b"Base channel MCC. Don't allow TDLS\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if ((((policy_mgr_get_connection_count_with_mlo(psoc)) > ((((1 as i32)) as u32)))) && ((!((policy_mgr_mode_specific_connection_count(psoc, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) != 0)))) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 1137
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_check_if_offchannel_allowed(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut psoc: *mut wlan_objmgr_psoc = wlan_vdev_get_psoc(vdev);
    let mut mac_id: u32 = wlan_mlme_get_vdev_mac_id(vdev);
    if (policy_mgr_mode_specific_connection_count(psoc, (((7 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) != 0 {
        __qdf_trace_noop((0 as u32), ((b"TDLS offchannel disallowed: wondertap concurrency\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if policy_mgr_is_hw_dbs_capable(psoc) {
        return ((1 as i32)) != 0;
    }
    if ((mac_id) > ((((2 as i32)) as u32))) {
        return ((0 as i32)) != 0;
    }
    if ((policy_mgr_get_conc_vdev_on_same_mac(psoc, ((wlan_vdev_get_id(vdev)) as u32), ((mac_id) as u8))) != ((((255 as i32)) as u32))) {
        __qdf_trace_noop((0 as u32), ((b"TDLS offchannel is not allowed due to concurrency\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 1166
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_set_ct_mode(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev) {
    let mut tdls_soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut tdls_vdev_obj: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut tdls_feature_flags: u32 = 0 as u32;
    let mut sta_count: u32 = 0 as u32;
    let mut p2p_count: u32 = 0 as u32;
    let mut state: bool = false;
    let mut tdls_mlo: bool = false;
    let mut status: u32 = 0 as u32;
    '__lbl_set_state: {
        tdls_feature_flags = (0 as u32);
        state = ((0 as i32)) != 0;
        if (!(tdls_check_is_tdls_allowed(vdev))) {
            return;
        }
        status = tdls_get_vdev_objects(vdev, (((&raw mut (tdls_vdev_obj))) as *mut *mut tdls_vdev_priv_obj), (((&raw mut (tdls_soc_obj))) as *mut *mut tdls_soc_priv_obj));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Failed to get TDLS objects\0".as_ptr()) as *const u8), ((b"tdls_set_ct_mode\0".as_ptr()) as *const u8));
            return;
        }
        qdf_atomic_set((((&raw mut (*(tdls_soc_obj)).timer_cnt)) as *mut atomic_t), (0 as i32));
        __qdf_mem_free((((*(tdls_vdev_obj)).rx_mgmt) as *mut core::ffi::c_void));
        (*(tdls_vdev_obj)).rx_mgmt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_rx_mgmt_frame);
        tdls_feature_flags = ((*(tdls_soc_obj)).tdls_configs).tdls_feature_flags;
        if (((((((0 as u32)) == ((*(tdls_soc_obj)).tdls_current_mode))) || ((((((1 as i32)) as u32)) == ((*(tdls_soc_obj)).tdls_current_mode))))) || ((!((((tdls_feature_flags) & ((((64 as i32)) as u32)))) != 0)))) {
            state = ((0 as i32)) != 0;
            break '__lbl_set_state;
        }
        sta_count = policy_mgr_mode_specific_connection_count(psoc, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
        p2p_count = policy_mgr_mode_specific_connection_count(psoc, (((2 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
        tdls_mlo = wlan_tdls_is_fw_11be_mlo_capable(psoc);
        if ((((((sta_count) == ((((1 as i32)) as u32)))) || (((((sta_count) >= ((((2 as i32)) as u32)))) && ((((tdls_mlo) as i32)) != 0))))) || (((((policy_mgr_get_connection_count_with_mlo(psoc)) == ((((1 as i32)) as u32)))) && (((p2p_count) == ((((1 as i32)) as u32))))))) {
            state = ((1 as i32)) != 0;
            if (((((tdls_feature_flags) & ((((128 as i32)) as u32)))) != 0) && ((!(((*(tdls_soc_obj)).tdls_external_peer_count) != 0)))) {
                state = ((0 as i32)) != 0;
            }
            break '__lbl_set_state;
        }
        state = ((0 as i32)) != 0;
    } // label: set_state
    (*(tdls_soc_obj)).enable_tdls_connection_tracker = state;
    if (*(tdls_soc_obj)).enable_tdls_connection_tracker {
        tdls_implicit_enable(tdls_vdev_obj);
    } else {
        tdls_implicit_disable(tdls_vdev_obj);
    }
    __qdf_trace_noop((0 as u32), ((b"vdev:%d enable_tdls_connection_tracker %d current_mode:%d feature_flags:0x%x\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), (((*(tdls_soc_obj)).enable_tdls_connection_tracker) as i32), (*(tdls_soc_obj)).tdls_current_mode, tdls_feature_flags);
}

// source line 1234
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_set_user_tdls_enable(mut vdev: *mut wlan_objmgr_vdev, mut is_user_tdls_enable: bool) {
    let mut status: u32 = 0 as u32;
    let mut tdls_vdev_obj: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut tdls_soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    '__lbl_exit: {
        status = wlan_objmgr_vdev_try_get_ref(vdev, (((17 as i32)) as u32));
        if (((0 as u32)) != (status)) {
            return;
        }
        status = tdls_get_vdev_objects(vdev, (((&raw mut (tdls_vdev_obj))) as *mut *mut tdls_vdev_priv_obj), (((&raw mut (tdls_soc_obj))) as *mut *mut tdls_soc_priv_obj));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Failed to get TDLS objects\0".as_ptr()) as *const u8), ((b"tdls_set_user_tdls_enable\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        (*(tdls_soc_obj)).is_user_tdls_enable = is_user_tdls_enable;
        __qdf_trace_noop((0 as u32), ((b"TDLS enable:%d via userspace\0".as_ptr()) as *const u8), (((*(tdls_soc_obj)).is_user_tdls_enable) as i32));
    } // label: exit
    wlan_objmgr_vdev_release_ref(vdev, (((17 as i32)) as u32));
}

// source line 1260
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_process_policy_mgr_notification(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut tdls_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut tdls_priv_vdev: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut tdls_priv_soc: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut status: u32 = 0 as u32;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"tdls_process_policy_mgr_notification\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    tdls_vdev = tdls_get_vdev(psoc, (((17 as i32)) as u32));
    if (!(!(tdls_vdev).is_null())) {
        __qdf_trace_noop((0 as u32), ((b"No TDLS vdev\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    status = tdls_get_vdev_objects(tdls_vdev, (((&raw mut (tdls_priv_vdev))) as *mut *mut tdls_vdev_priv_obj), (((&raw mut (tdls_priv_soc))) as *mut *mut tdls_soc_priv_obj));
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((0 as u32), ((b"TDLS vdev objects NULL\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(tdls_vdev, (((17 as i32)) as u32));
        return (((29 as i32)) as u32);
    }
    __qdf_trace_noop((0 as u32), ((b"vdev:%d enter\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(tdls_vdev)) as i32));
    if (!(tdls_check_is_tdls_allowed(tdls_vdev))) {
        __qdf_trace_noop((0 as u32), ((b"Disable the tdls in FW due to concurrency\0".as_ptr()) as *const u8));
        if wlan_vdev_mlme_is_mlo_vdev(tdls_vdev) {
            tdls_process_enable_disable_for_ml_vdev(tdls_vdev, ((0 as i32)) != 0);
        } else {
            tdls_disable_offchan_and_teardown_links(tdls_vdev);
        }
        wlan_objmgr_vdev_release_ref(tdls_vdev, (((17 as i32)) as u32));
        return (((29 as i32)) as u32);
    }
    if tdls_check_if_offchannel_allowed(tdls_vdev) {
        tdls_set_tdls_offchannelmode(tdls_vdev, (1 as i32));
    } else {
        if (((*(tdls_priv_soc)).tdls_fw_off_chan_mode) != ((3 as i32))) {
            tdls_set_tdls_offchannelmode(tdls_vdev, (3 as i32));
        }
    }
    tdls_set_ct_mode(psoc, tdls_vdev);
    wlan_objmgr_vdev_release_ref(tdls_vdev, (((17 as i32)) as u32));
    __qdf_trace_noop((0 as u32), ((b"exit \0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 1318
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_process_decrement_active_session(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut tdls_obj_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut tdls_priv_vdev: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut tdls_priv_soc: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut status: u32 = 0 as u32;
    '__lbl_release_ref: {
        __qdf_trace_noop((0 as u32), ((b"Enter\0".as_ptr()) as *const u8));
        if (!(!(psoc).is_null())) {
            return (((29 as i32)) as u32);
        }
        if (((((!(policy_mgr_is_hw_dbs_2x2_capable(psoc)))) && ((!(policy_mgr_is_hw_dbs_required_for_band(psoc, (((1 as i32)) as u32))))))) && ((((policy_mgr_is_current_hwmode_dbs(psoc)) as i32)) != 0)) {
            __qdf_trace_noop((0 as u32), ((b"Current HW mode is 1*1 DBS. Wait for Opportunistic timer to expire to enable TDLS in FW\0".as_ptr()) as *const u8));
            return (0 as u32);
        }
        tdls_obj_vdev = tdls_get_vdev(psoc, (((17 as i32)) as u32));
        if (!(!(tdls_obj_vdev).is_null())) {
            return (((16 as i32)) as u32);
        }
        status = tdls_get_vdev_objects(tdls_obj_vdev, (((&raw mut (tdls_priv_vdev))) as *mut *mut tdls_vdev_priv_obj), (((&raw mut (tdls_priv_soc))) as *mut *mut tdls_soc_priv_obj));
        if (((0 as u32)) != (status)) {
            __qdf_trace_noop((0 as u32), ((b"TDLS vdev objects NULL\0".as_ptr()) as *const u8));
            wlan_objmgr_vdev_release_ref(tdls_obj_vdev, (((17 as i32)) as u32));
            return (((16 as i32)) as u32);
        }
        if (!(tdls_check_is_tdls_allowed(tdls_obj_vdev))) {
            break '__lbl_release_ref;
        }
        __qdf_trace_noop((0 as u32), ((b"Enable TDLS as active sta/p2p_cli interface is present\0".as_ptr()) as *const u8));
        if wlan_vdev_mlme_is_mlo_vdev(tdls_obj_vdev) {
            tdls_process_enable_disable_for_ml_vdev(tdls_obj_vdev, ((1 as i32)) != 0);
        } else {
            tdls_process_enable_for_vdev(tdls_obj_vdev);
        }
        if (((((((tdls_check_if_offchannel_allowed(tdls_obj_vdev)) as i32)) != 0) && ((((*(tdls_priv_soc)).tdls_fw_off_chan_mode) != ((1 as i32)))))) && ((((((*(tdls_priv_soc)).connected_peer_count) as i32)) == ((1 as i32))))) {
            tdls_set_tdls_offchannelmode(tdls_obj_vdev, (1 as i32));
        }
    } // label: release_ref
    wlan_objmgr_vdev_release_ref(tdls_obj_vdev, (((17 as i32)) as u32));
    return (0 as u32);
    0 as u32
}

// source line 1375
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_tdls_get_mlo_vdev(mut vdev: *mut wlan_objmgr_vdev, mut index: u8, mut dbg_id: u32) -> *mut wlan_objmgr_vdev {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut mlo_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (!(!(vdev).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    mlo_dev_ctx = (*(vdev)).mlo_dev_ctx;
    if (!(!(mlo_dev_ctx).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    mlo_vdev = (*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((index) as isize));
    if ((!(mlo_vdev).is_null()) && (((wlan_objmgr_vdev_try_get_ref(mlo_vdev, dbg_id)) == ((0 as u32))))) {
        return mlo_vdev;
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
}

// source line 1398
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_tdls_release_mlo_vdev(mut vdev: *mut wlan_objmgr_vdev, mut dbg_id: u32) {
    if (!(!(vdev).is_null())) {
        return;
    }
    wlan_objmgr_vdev_release_ref(vdev, dbg_id);
}

// source line 1429
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_get_vdev(mut psoc: *mut wlan_objmgr_psoc, mut dbg_id: u32) -> *mut wlan_objmgr_vdev {
    let mut vdev_id: u32 = policy_mgr_mode_specific_vdev_id(psoc, (0 as u32));
    if (((((255 as i32)) as u32)) != (vdev_id)) {
        return wlan_objmgr_get_vdev_by_id_from_psoc(psoc, ((vdev_id) as u8), dbg_id);
    }
    vdev_id = policy_mgr_mode_specific_vdev_id(psoc, (((2 as i32)) as u32));
    if (((((((255 as i32)) as u32)) != (vdev_id))) && (((policy_mgr_get_connection_count_with_mlo(psoc)) == ((((1 as i32)) as u32))))) {
        return wlan_objmgr_get_vdev_by_id_from_psoc(psoc, ((vdev_id) as u8), dbg_id);
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
}

// source line 1452
unsafe extern "C" fn tdls_post_msg_flush_cb(mut msg: *mut scheduler_msg) -> u32 {
    let mut ptr: *mut core::ffi::c_void = (*(msg)).bodyptr;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    match (((((*(msg)).r#type) as i32)) as i128) {
        13 => '__kf_sw_1: {
            vdev = (*(((ptr) as *mut tdls_sta_notify_params))).vdev;
            wlan_objmgr_vdev_release_ref(vdev, (((17 as i32)) as u32));
            __qdf_mem_free(ptr);
            break '__kf_sw_1;
        },
        24 => '__kf_sw_1: {
            vdev = (*(((ptr) as *mut tdls_delete_all_peers_params))).vdev;
            wlan_objmgr_vdev_release_ref(vdev, (((16 as i32)) as u32));
            __qdf_mem_free(ptr);
            break '__kf_sw_1;
        },
        10 | 15 | 16 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => {}
    }
    return (0 as u32);
}

// source line 1488
unsafe extern "C" fn tdls_process_session_update(mut psoc: *mut wlan_objmgr_psoc, mut cmd_type: u32) {
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut status: u32 = 0 as u32;
    (msg).bodyptr = ((psoc) as *mut core::ffi::c_void);
    (msg).callback = Some(tdls_process_cmd);
    (msg).flush_callback = Some(tdls_post_msg_flush_cb);
    (msg).r#type = ((cmd_type) as u16);
    status = scheduler_post_message_debug((0 as u32), (0 as u32), (((72 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (1501 as i32), ((b"tdls_process_session_update\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((0 as u32), (((1 as i32)) as u32), ((b"%s: message post failed \0".as_ptr()) as *const u8), ((b"tdls_process_session_update\0".as_ptr()) as *const u8));
    }
}

// source line 1506
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_notify_increment_session(mut psoc: *mut wlan_objmgr_psoc) {
    tdls_process_session_update(psoc, (((15 as i32)) as u32));
}

// source line 1511
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_notify_decrement_session(mut psoc: *mut wlan_objmgr_psoc) {
    tdls_process_session_update(psoc, (((16 as i32)) as u32));
}

// source line 1516
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_send_update_to_fw(mut tdls_vdev_obj: *mut tdls_vdev_priv_obj, mut tdls_soc_obj: *mut tdls_soc_priv_obj, mut tdls_prohibited: bool, mut tdls_chan_swit_prohibited: bool, mut sta_connect_event: bool, mut session_id: u8) {
    let mut tdls_info_to_fw: *mut tdls_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_info);
    let mut threshold_params: *mut tdls_config_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_config_params);
    let mut tdls_feature_flags: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut current_mode: u32 = 0 as u32;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut __ticks__2: u64 = 0 as u64;
    let mut rate_limited__3: bool = false;
    '__lbl_done: {
        current_mode = (0 as u32);
        tdls_feature_flags = ((*(tdls_soc_obj)).tdls_configs).tdls_feature_flags;
        if (!((((tdls_feature_flags) & ((((32 as i32)) as u32)))) != 0)) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((0 as u32), (((4 as i32)) as u32), ((b"%s: vdev:%d TDLS mode is not enabled\0".as_ptr()) as *const u8), ((b"tdls_send_update_to_fw\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(tdls_vdev_obj)).vdev)) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return;
        }
        if sta_connect_event {
            if tdls_prohibited {
                current_mode = (0 as u32);
            } else {
                if (!((((tdls_feature_flags) & ((((64 as i32)) as u32)))) != 0)) {
                    current_mode = (((2 as i32)) as u32);
                } else {
                    if (((tdls_feature_flags) & ((((128 as i32)) as u32)))) != 0 {
                        current_mode = (((4 as i32)) as u32);
                    } else {
                        current_mode = (((3 as i32)) as u32);
                    }
                }
            }
        } else {
            current_mode = (0 as u32);
        }
        if (((((!(wlan_cm_is_vdev_connected((*(tdls_vdev_obj)).vdev)))) && ((((sta_connect_event) as i32)) != 0))) && (((current_mode) != ((0 as u32))))) {
            { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((0 as u32), (((4 as i32)) as u32), ((b"%s: Vdev:%d is not connected. Don't enable TDLS\0".as_ptr()) as *const u8), ((b"tdls_send_update_to_fw\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(tdls_vdev_obj)).vdev)) as i32));
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
            return;
        }
        (*(tdls_soc_obj)).tdls_current_mode = current_mode;
        (*(tdls_soc_obj)).tdls_last_mode = current_mode;
        tdls_info_to_fw = ((__qdf_mem_malloc((64u64), ((b"tdls_send_update_to_fw\0".as_ptr()) as *const u8), (((1567 as i32)) as u32))) as *mut tdls_info);
        if (!(!(tdls_info_to_fw).is_null())) {
            return;
        }
        threshold_params = (((&raw mut (*(tdls_vdev_obj)).threshold_config)) as *mut tdls_config_params);
        (*(tdls_info_to_fw)).notification_interval_ms = (*(threshold_params)).tx_period_t;
        (*(tdls_info_to_fw)).tx_discovery_threshold = (*(threshold_params)).tx_packet_n;
        (*(tdls_info_to_fw)).tx_teardown_threshold = (*(threshold_params)).idle_packet_n;
        (*(tdls_info_to_fw)).rssi_teardown_threshold = (*(threshold_params)).rssi_teardown_threshold;
        (*(tdls_info_to_fw)).rssi_delta = (*(threshold_params)).rssi_delta;
        (*(tdls_info_to_fw)).vdev_id = ((session_id) as u32);
        (*(tdls_vdev_obj)).session_id = session_id;
        (*(tdls_info_to_fw)).tdls_state = (*(tdls_soc_obj)).tdls_current_mode;
        (*(tdls_info_to_fw)).tdls_options = (0 as u32);
        if (((((tdls_feature_flags) & ((((1 as i32)) as u32)))) != 0) && ((!(tdls_chan_swit_prohibited)))) {
            (*(tdls_info_to_fw)).tdls_options = (((1 as i32)) as u32);
        }
        if (((tdls_feature_flags) & ((((4 as i32)) as u32)))) != 0 {
            { let __lp = ((&raw mut (*(tdls_info_to_fw)).tdls_options)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
        }
        if (((tdls_feature_flags) & ((((8 as i32)) as u32)))) != 0 {
            { let __lp = ((&raw mut (*(tdls_info_to_fw)).tdls_options)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u32))); *__lp = __nv; __nv };
        }
        (*(tdls_info_to_fw)).peer_traffic_ind_window = ((*(tdls_soc_obj)).tdls_configs).tdls_uapsd_pti_window;
        (*(tdls_info_to_fw)).peer_traffic_response_timeout = ((*(tdls_soc_obj)).tdls_configs).tdls_uapsd_ptr_timeout;
        (*(tdls_info_to_fw)).puapsd_mask = ((*(tdls_soc_obj)).tdls_configs).tdls_uapsd_mask;
        (*(tdls_info_to_fw)).puapsd_inactivity_time = ((*(tdls_soc_obj)).tdls_configs).tdls_uapsd_inactivity_time;
        (*(tdls_info_to_fw)).puapsd_rx_frame_threshold = ((*(tdls_soc_obj)).tdls_configs).tdls_rx_pkt_threshold;
        (*(tdls_info_to_fw)).teardown_notification_ms = ((*(tdls_soc_obj)).tdls_configs).tdls_idle_timeout;
        (*(tdls_info_to_fw)).tdls_peer_kickout_threshold = ((*(tdls_soc_obj)).tdls_configs).tdls_peer_kickout_threshold;
        (*(tdls_info_to_fw)).tdls_discovery_wake_timeout = ((*(tdls_soc_obj)).tdls_configs).tdls_discovery_wake_timeout;
        status = tgt_tdls_set_fw_state((*(tdls_soc_obj)).soc, tdls_info_to_fw);
        if (((0 as u32)) != (status)) {
            break '__lbl_done;
        }
        if sta_connect_event {
            ((*(tdls_soc_obj)).set_state_info).vdev_id = session_id;
        }
        __qdf_trace_noop((0 as u32), ((b"FW tdls state%d sent for vdev id %d\0".as_ptr()) as *const u8), (*(tdls_info_to_fw)).tdls_state, ((session_id) as i32));
    } // label: done
    __qdf_mem_free(((tdls_info_to_fw) as *mut core::ffi::c_void));
    return;
}

// source line 1633
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_process_enable_for_vdev(mut vdev: *mut wlan_objmgr_vdev) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut tdls_vdev_obj: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut tdls_soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut opmode: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut sta_count: u8 = 0 as u8;
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        return;
    }
    sta_count = ((policy_mgr_mode_specific_connection_count(psoc, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) as u8);
    opmode = wlan_vdev_mlme_get_opmode(vdev);
    if ((((opmode) == ((((2 as i32)) as u32)))) && ((((sta_count) as i32)) != 0)) {
        __qdf_trace_noop((0 as u32), ((b"STA + P2P concurrency. Don't allow TDLS on P2P vdev:%d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return;
    }
    status = tdls_get_vdev_objects(vdev, (((&raw mut (tdls_vdev_obj))) as *mut *mut tdls_vdev_priv_obj), (((&raw mut (tdls_soc_obj))) as *mut *mut tdls_soc_priv_obj));
    if (((0 as u32)) != (status)) {
        return;
    }
    tdls_send_update_to_fw(tdls_vdev_obj, tdls_soc_obj, mlme_get_tdls_prohibited(vdev), mlme_get_tdls_chan_switch_prohibited(vdev), ((1 as i32)) != 0, wlan_vdev_get_id(vdev));
    tdls_set_ct_mode((*(tdls_soc_obj)).soc, vdev);
}

// source line 1669
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_process_enable_disable_for_ml_vdev(mut vdev: *mut wlan_objmgr_vdev, mut is_enable: bool) {
    let mut ml_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut vdev_iter: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    let mut i: u8 = 0 as u8;
    ml_dev_ctx = (*(vdev)).mlo_dev_ctx;
    if (!(!(ml_dev_ctx).is_null())) {
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(ml_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            vdev_iter = (*((((&raw mut (*(ml_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize));
            status = wlan_objmgr_vdev_try_get_ref(vdev_iter, (((17 as i32)) as u32));
            if (((0 as u32)) != (status)) {
                continue '__kf_loop_1;
            }
            if is_enable {
                tdls_process_enable_for_vdev(vdev_iter);
            } else {
                tdls_disable_offchan_and_teardown_links(vdev_iter);
            }
            wlan_objmgr_vdev_release_ref(vdev_iter, (((17 as i32)) as u32));
        }
    }
}

// source line 1702
unsafe extern "C" fn tdls_process_sta_connect(mut notify: *mut tdls_sta_notify_params) -> u32 {
    if (!(tdls_check_is_tdls_allowed((*(notify)).vdev))) {
        return (((11 as i32)) as u32);
    }
    tdls_process_enable_for_vdev((*(notify)).vdev);
    return (0 as u32);
}

// source line 1713
unsafe extern "C" fn tdls_update_discovery_tries(mut vdev: *mut wlan_objmgr_vdev) {
    let mut soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut vdev_obj: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut tdls_config: *mut tdls_user_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_user_config);
    let mut vdev_config: *mut tdls_config_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_config_params);
    let mut status: u32 = tdls_get_vdev_objects(vdev, (((&raw mut (vdev_obj))) as *mut *mut tdls_vdev_priv_obj), (((&raw mut (soc_obj))) as *mut *mut tdls_soc_priv_obj));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: can't get vdev_obj & soc_obj\0".as_ptr()) as *const u8), ((b"tdls_update_discovery_tries\0".as_ptr()) as *const u8));
        return;
    }
    vdev_config = (((&raw mut (*(vdev_obj)).threshold_config)) as *mut tdls_config_params);
    tdls_config = (((&raw mut (*(soc_obj)).tdls_configs)) as *mut tdls_user_config);
    (*(vdev_config)).discovery_tries_n = (*(tdls_config)).tdls_max_discovery_attempt;
}

// source line 1734
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_notify_sta_connect(mut notify: *mut tdls_sta_notify_params) -> u32 {
    let mut status: u32 = 0 as u32;
    if (!(!(notify).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: invalid param\0".as_ptr()) as *const u8), ((b"tdls_notify_sta_connect\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!((*(notify)).vdev).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: invalid param\0".as_ptr()) as *const u8), ((b"tdls_notify_sta_connect\0".as_ptr()) as *const u8));
        __qdf_mem_free(((notify) as *mut core::ffi::c_void));
        return (((4 as i32)) as u32);
    }
    status = tdls_process_sta_connect(notify);
    if (((0 as u32)) == (status)) {
        tdls_update_discovery_tries((*(notify)).vdev);
    }
    wlan_objmgr_vdev_release_ref((*(notify)).vdev, (((17 as i32)) as u32));
    __qdf_mem_free(((notify) as *mut core::ffi::c_void));
    return status;
}

// source line 1760
unsafe extern "C" fn tdls_process_sta_disconnect(mut notify: *mut tdls_sta_notify_params) -> u32 {
    let mut tdls_vdev_obj: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut tdls_soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut temp_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = tdls_get_vdev_objects((*(notify)).vdev, (((&raw mut (tdls_vdev_obj))) as *mut *mut tdls_vdev_priv_obj), (((&raw mut (tdls_soc_obj))) as *mut *mut tdls_soc_priv_obj));
    if (((0 as u32)) != (status)) {
        return status;
    }
    if (*(notify)).user_disconnect {
        return tdls_delete_all_tdls_peers((*(notify)).vdev, tdls_soc_obj);
    }
    __qdf_trace_noop((0 as u32), ((b"vdev:%d Disable TDLS peer_count:%d\0".as_ptr()) as *const u8), (((*(notify)).session_id) as i32), (((*(tdls_soc_obj)).connected_peer_count) as i32));
    tdls_send_update_to_fw(tdls_vdev_obj, tdls_soc_obj, ((0 as i32)) != 0, ((0 as i32)) != 0, ((0 as i32)) != 0, (*(notify)).session_id);
    tdls_timers_stop(tdls_vdev_obj);
    if (*(notify)).lfr_roam {
        return status;
    }
    temp_vdev = tdls_get_vdev((*(tdls_soc_obj)).soc, (((17 as i32)) as u32));
    if (!(!(temp_vdev).is_null())) {
        return status;
    }
    if wlan_vdev_mlme_is_mlo_vdev(temp_vdev) {
        tdls_process_enable_disable_for_ml_vdev(temp_vdev, ((1 as i32)) != 0);
    } else {
        tdls_process_enable_for_vdev(temp_vdev);
    }
    wlan_objmgr_vdev_release_ref(temp_vdev, (((17 as i32)) as u32));
    wlan_vdev_mlme_feat_ext2_cap_clear((*(notify)).vdev, (((16 as i32)) as u32));
    return status;
}

// source line 1812
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_notify_sta_disconnect(mut notify: *mut tdls_sta_notify_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut opmode: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut sta_count: u8 = 0 as u8;
    if (!(!(notify).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: invalid param\0".as_ptr()) as *const u8), ((b"tdls_notify_sta_disconnect\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    vdev = (*(notify)).vdev;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: invalid param\0".as_ptr()) as *const u8), ((b"tdls_notify_sta_disconnect\0".as_ptr()) as *const u8));
        __qdf_mem_free(((notify) as *mut core::ffi::c_void));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        wlan_objmgr_vdev_release_ref((*(notify)).vdev, (((17 as i32)) as u32));
        __qdf_mem_free(((notify) as *mut core::ffi::c_void));
        return (((4 as i32)) as u32);
    }
    opmode = wlan_vdev_mlme_get_opmode(vdev);
    sta_count = ((policy_mgr_mode_specific_connection_count(psoc, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) as u8);
    if ((((opmode) == ((((2 as i32)) as u32)))) && ((((sta_count) as i32)) != 0)) {
        __qdf_trace_noop((0 as u32), ((b"STA + P2P concurrency. No action on P2P vdev\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref((*(notify)).vdev, (((17 as i32)) as u32));
        __qdf_mem_free(((notify) as *mut core::ffi::c_void));
        return (((4 as i32)) as u32);
    }
    status = tdls_process_sta_disconnect(notify);
    wlan_objmgr_vdev_release_ref((*(notify)).vdev, (((17 as i32)) as u32));
    __qdf_mem_free(((notify) as *mut core::ffi::c_void));
    return status;
}

// source line 1857
unsafe extern "C" fn tdls_process_reset_adapter(mut vdev: *mut wlan_objmgr_vdev) {
    let mut tdls_vdev: *mut tdls_vdev_priv_obj = wlan_vdev_get_tdls_vdev_obj(vdev);
    if (!(!(tdls_vdev).is_null())) {
        return;
    }
    tdls_timers_stop(tdls_vdev);
}

// source line 1867
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_notify_reset_adapter(mut vdev: *mut wlan_objmgr_vdev) {
    if (!(!(vdev).is_null())) {
        {
            {
            }
        }
        return;
    }
    if (((0 as u32)) != (wlan_objmgr_vdev_try_get_ref(vdev, (((17 as i32)) as u32)))) {
        return;
    }
    tdls_process_reset_adapter(vdev);
    wlan_objmgr_vdev_release_ref(vdev, (((17 as i32)) as u32));
}

// source line 1882
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_peers_deleted_notification(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut notify: *mut tdls_sta_notify_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_sta_notify_params);
    let mut status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    notify = ((__qdf_mem_malloc((16u64), ((b"tdls_peers_deleted_notification\0".as_ptr()) as *const u8), (((1890 as i32)) as u32))) as *mut tdls_sta_notify_params);
    if (!(!(notify).is_null())) {
        return (((29 as i32)) as u32);
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((17 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: vdev not exist for the vdev id %d\0".as_ptr()) as *const u8), ((b"tdls_peers_deleted_notification\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        __qdf_mem_free(((notify) as *mut core::ffi::c_void));
        return (((4 as i32)) as u32);
    }
    (*(notify)).lfr_roam = ((1 as i32)) != 0;
    (*(notify)).tdls_chan_swit_prohibited = ((0 as i32)) != 0;
    (*(notify)).tdls_prohibited = ((0 as i32)) != 0;
    (*(notify)).session_id = vdev_id;
    (*(notify)).vdev = vdev;
    (*(notify)).user_disconnect = ((0 as i32)) != 0;
    (msg).bodyptr = ((notify) as *mut core::ffi::c_void);
    (msg).callback = Some(tdls_process_cmd);
    (msg).flush_callback = Some(tdls_post_msg_flush_cb);
    (msg).r#type = (((13 as i32)) as u16);
    status = scheduler_post_message_debug((0 as u32), (0 as u32), (((72 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (1919 as i32), ((b"tdls_peers_deleted_notification\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        wlan_objmgr_vdev_release_ref(vdev, (((17 as i32)) as u32));
        __qdf_mem_free(((notify) as *mut core::ffi::c_void));
        qdf_trace_msg((0 as u32), (((1 as i32)) as u32), ((b"%s: message post failed \0".as_ptr()) as *const u8), ((b"tdls_peers_deleted_notification\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 1932
unsafe extern "C" fn tdls_delete_all_peers_indication(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut indication: *mut tdls_delete_all_peers_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_delete_all_peers_params);
    let mut status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    indication = ((__qdf_mem_malloc((8u64), ((b"tdls_delete_all_peers_indication\0".as_ptr()) as *const u8), (((1940 as i32)) as u32))) as *mut tdls_delete_all_peers_params);
    if (!(!(indication).is_null())) {
        return (((29 as i32)) as u32);
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((16 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: vdev:%d does not exist\0".as_ptr()) as *const u8), ((b"tdls_delete_all_peers_indication\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        __qdf_mem_free(((indication) as *mut core::ffi::c_void));
        return (((4 as i32)) as u32);
    }
    (*(indication)).vdev = vdev;
    (msg).bodyptr = ((indication) as *mut core::ffi::c_void);
    (msg).callback = Some(tdls_process_cmd);
    (msg).r#type = (((24 as i32)) as u16);
    (msg).flush_callback = Some(tdls_post_msg_flush_cb);
    status = scheduler_post_message_debug((0 as u32), (0 as u32), (((72 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (1961 as i32), ((b"tdls_delete_all_peers_indication\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        wlan_objmgr_vdev_release_ref(vdev, (((16 as i32)) as u32));
        __qdf_mem_free(((indication) as *mut core::ffi::c_void));
        qdf_trace_msg((0 as u32), (((1 as i32)) as u32), ((b"%s: message post failed \0".as_ptr()) as *const u8), ((b"tdls_delete_all_peers_indication\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 1973
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_check_and_indicate_delete_all_peers(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut pdev_id: u32 = 0 as u32;
    let mut opmode: u32 = 0 as u32;
    let mut sta_count: u8 = ((policy_mgr_mode_specific_connection_count(psoc, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) as u8);
    pdev_id = wlan_get_pdev_id_from_vdev_id(psoc, vdev_id, (((16 as i32)) as u32));
    if ((pdev_id) == ((4294967295 as u32))) {
        __qdf_trace_noop((0 as u32), ((b"Invalid pdev id\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    pdev = wlan_objmgr_get_pdev_by_id(psoc, ((pdev_id) as u8), (((16 as i32)) as u32));
    if (!(!(pdev).is_null())) {
        __qdf_trace_noop((0 as u32), ((b"pdev is NULL\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    opmode = wlan_get_opmode_from_vdev_id(pdev, vdev_id);
    wlan_objmgr_pdev_release_ref(pdev, (((16 as i32)) as u32));
    if ((((opmode) == ((((2 as i32)) as u32)))) && ((((sta_count) as i32)) != 0)) {
        __qdf_trace_noop((0 as u32), ((b"STA + P2P concurrency. No action on P2P vdev\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return tdls_delete_all_peers_indication(psoc, vdev_id);
}

// source line 2015
unsafe extern "C" fn tdls_set_mode_in_vdev(mut tdls_vdev: *mut tdls_vdev_priv_obj, mut tdls_soc: *mut tdls_soc_priv_obj, mut tdls_mode: u32, mut source: u32) {
    __qdf_trace_noop((0 as u32), ((b"set tdls mode: %d source:%d\0".as_ptr()) as *const u8), tdls_mode, source);
    match ((tdls_mode) as i128) {
        3 | 4 => '__kf_sw_1: {
            clear_bit(((((source) as u64)) as i64), (((((&raw mut (*(tdls_soc)).tdls_source_bitmap)) as *mut u64)) as *mut u64));
            if ((*(tdls_soc)).tdls_source_bitmap) != 0 {
                qdf_trace_msg((0 as u32), (((4 as i32)) as u32), ((b"%s: Don't enable TDLS, source bitmap: %lu\0".as_ptr()) as *const u8), ((b"tdls_set_mode_in_vdev\0".as_ptr()) as *const u8), (*(tdls_soc)).tdls_source_bitmap);
                return;
            }
            tdls_implicit_enable(tdls_vdev);
            (*(tdls_soc)).enable_tdls_connection_tracker = ((1 as i32)) != 0;
            return;
        },
        0 => '__kf_sw_1: {
            set_bit(((((source) as u64)) as i64), (((((&raw mut (*(tdls_soc)).tdls_source_bitmap)) as *mut u64)) as *mut u64));
            tdls_implicit_disable(tdls_vdev);
            (*(tdls_soc)).enable_tdls_connection_tracker = ((0 as i32)) != 0;
            return;
        },
        2 => '__kf_sw_1: {
            clear_bit(((((source) as u64)) as i64), (((((&raw mut (*(tdls_soc)).tdls_source_bitmap)) as *mut u64)) as *mut u64));
            tdls_implicit_disable(tdls_vdev);
            (*(tdls_soc)).enable_tdls_connection_tracker = ((0 as i32)) != 0;
            if ((*(tdls_soc)).tdls_source_bitmap) != 0 {
                return;
            }
            return;
        },
        _ => '__kf_sw_1: {
            return;
        },
    }
}

// source line 2089
unsafe extern "C" fn tdls_set_current_mode(mut tdls_soc: *mut tdls_soc_priv_obj, mut tdls_mode: u32, mut update_last: bool, mut source: u32) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut tdls_vdev: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    '__lbl_exit: {
        '__lbl_lookup_p2p_client: {
            if (!(!(tdls_soc).is_null())) {
                return;
            }
            __qdf_trace_noop((0 as u32), ((b"mode %d source %d\0".as_ptr()) as *const u8), ((tdls_mode) as i32), source);
            if update_last {
                (*(tdls_soc)).tdls_last_mode = tdls_mode;
            }
            if (((*(tdls_soc)).tdls_current_mode) == (tdls_mode)) {
                __qdf_trace_noop((0 as u32), ((b"already in mode %d\0".as_ptr()) as *const u8), tdls_mode);
                match ((tdls_mode) as i128) {
                    3 | 2 | 4 => '__kf_sw_1: {
                        clear_bit(((((source) as u64)) as i64), (((((&raw mut (*(tdls_soc)).tdls_source_bitmap)) as *mut u64)) as *mut u64));
                        __qdf_trace_noop((0 as u32), ((b"clear source mask:%d\0".as_ptr()) as *const u8), source);
                        return;
                    },
                    0 => '__kf_sw_1: {
                        set_bit(((((source) as u64)) as i64), (((((&raw mut (*(tdls_soc)).tdls_source_bitmap)) as *mut u64)) as *mut u64));
                        __qdf_trace_noop((0 as u32), ((b"set source mask:%d\0".as_ptr()) as *const u8), source);
                        return;
                    },
                    _ => '__kf_sw_1: {
                        return;
                    },
                }
            }
            vdev = wlan_objmgr_get_vdev_by_opmode_from_psoc((*(tdls_soc)).soc, (0 as u32), (((17 as i32)) as u32));
            if !(vdev).is_null() {
                if (!(wlan_cm_is_vdev_connected(vdev))) {
                    wlan_objmgr_vdev_release_ref(vdev, (((17 as i32)) as u32));
                    break '__lbl_lookup_p2p_client;
                }
                __qdf_trace_noop((0 as u32), ((b"set mode in tdls STA vdev:%d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
                tdls_vdev = wlan_vdev_get_tdls_vdev_obj(vdev);
                if !(tdls_vdev).is_null() {
                    tdls_set_mode_in_vdev(tdls_vdev, tdls_soc, tdls_mode, source);
                }
                wlan_objmgr_vdev_release_ref(vdev, (((17 as i32)) as u32));
                break '__lbl_exit;
            }
        } // label: lookup_p2p_client
        vdev = wlan_objmgr_get_vdev_by_opmode_from_psoc((*(tdls_soc)).soc, (((2 as i32)) as u32), (((17 as i32)) as u32));
        if !(vdev).is_null() {
            if (!(wlan_cm_is_vdev_connected(vdev))) {
                wlan_objmgr_vdev_release_ref(vdev, (((17 as i32)) as u32));
                break '__lbl_exit;
            }
            __qdf_trace_noop((0 as u32), ((b"set mode in tdls P2P cli vdev:%d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
            tdls_vdev = wlan_vdev_get_tdls_vdev_obj(vdev);
            if !(tdls_vdev).is_null() {
                tdls_set_mode_in_vdev(tdls_vdev, tdls_soc, tdls_mode, source);
            }
            wlan_objmgr_vdev_release_ref(vdev, (((17 as i32)) as u32));
        }
    } // label: exit
    if (!(update_last)) {
        (*(tdls_soc)).tdls_last_mode = (*(tdls_soc)).tdls_current_mode;
    }
    (*(tdls_soc)).tdls_current_mode = tdls_mode;
}

// source line 2175
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_set_operation_mode(mut tdls_set_mode: *mut tdls_set_mode_params) -> u32 {
    let mut tdls_soc: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut tdls_vdev: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut status: u32 = 0 as u32;
    '__lbl_release_mode_ref: {
        if (!(!(tdls_set_mode).is_null())) {
            return (((4 as i32)) as u32);
        }
        if (!(!((*(tdls_set_mode)).vdev).is_null())) {
            __qdf_mem_free(((tdls_set_mode) as *mut core::ffi::c_void));
            return (((4 as i32)) as u32);
        }
        status = tdls_get_vdev_objects((*(tdls_set_mode)).vdev, (((&raw mut (tdls_vdev))) as *mut *mut tdls_vdev_priv_obj), (((&raw mut (tdls_soc))) as *mut *mut tdls_soc_priv_obj));
        if (((0 as u32)) != (status)) {
            break '__lbl_release_mode_ref;
        }
        tdls_set_current_mode(tdls_soc, (*(tdls_set_mode)).tdls_mode, (*(tdls_set_mode)).update_last, (*(tdls_set_mode)).source);
    } // label: release_mode_ref
    wlan_objmgr_vdev_release_ref((*(tdls_set_mode)).vdev, (((17 as i32)) as u32));
    __qdf_mem_free(((tdls_set_mode) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 2212
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_scan_done_callback(mut tdls_soc: *mut tdls_soc_priv_obj) {
    if (!(!(tdls_soc).is_null())) {
        return;
    }
    if (((((((((3 as i32)) as u32)) == ((*(tdls_soc)).tdls_last_mode))) || ((((((4 as i32)) as u32)) == ((*(tdls_soc)).tdls_last_mode))))) || ((((((2 as i32)) as u32)) == ((*(tdls_soc)).tdls_last_mode)))) {
        tdls_set_current_mode(tdls_soc, (*(tdls_soc)).tdls_last_mode, ((0 as i32)) != 0, (((1 as i32)) as u32));
    }
}

// source line 2231
unsafe extern "C" fn tdls_post_scan_done_msg(mut tdls_soc: *mut tdls_soc_priv_obj) -> u32 {
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    if (!(!(tdls_soc).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: tdls_soc: %pK \0".as_ptr()) as *const u8), ((b"tdls_post_scan_done_msg\0".as_ptr()) as *const u8), tdls_soc);
        return (((29 as i32)) as u32);
    }
    (msg).bodyptr = ((tdls_soc) as *mut core::ffi::c_void);
    (msg).callback = Some(tdls_process_cmd);
    (msg).flush_callback = Some(tdls_post_msg_flush_cb);
    (msg).r#type = (((10 as i32)) as u16);
    return scheduler_post_message_debug((0 as u32), (0 as u32), (((72 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (2247 as i32), ((b"tdls_post_scan_done_msg\0".as_ptr()) as *const u8));
}

// source line 2250
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_scan_complete_event_handler(mut vdev: *mut wlan_objmgr_vdev, mut event: *mut scan_event, mut arg: *mut core::ffi::c_void) {
    let mut device_mode: u32 = 0 as u32;
    let mut tdls_soc: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    if (((((!(!(vdev).is_null()))) || ((!(!(event).is_null()))))) || ((!(!(arg).is_null())))) {
        return;
    }
    if (((((1 as i32)) as u32)) != ((*(event)).r#type)) {
        return;
    }
    device_mode = wlan_vdev_mlme_get_opmode(vdev);
    tdls_soc = ((arg) as *mut tdls_soc_priv_obj);
    tdls_post_scan_done_msg(tdls_soc);
}

// source line 2269
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_set_link_unforce(mut vdev: *mut wlan_objmgr_vdev) {
    let mut status: u32 = 0 as u32;
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    (msg).callback = Some(tdls_process_cmd);
    (msg).r#type = (((26 as i32)) as u16);
    (msg).bodyptr = ((vdev) as *mut core::ffi::c_void);
    status = scheduler_post_message_debug((0 as u32), (0 as u32), (((72 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (2279 as i32), ((b"tdls_set_link_unforce\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: failed to set tdls link mode\0".as_ptr()) as *const u8), ((b"tdls_set_link_unforce\0".as_ptr()) as *const u8));
    }
}

// source line 2292
unsafe extern "C" fn tdls_check_peer_buf_capable(mut tdls_vdev: *mut tdls_vdev_priv_obj) -> bool {
    let mut i: u16 = 0 as u16;
    let mut peer: *mut tdls_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    let mut head: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut p_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut status: u32 = 0 as u32;
    if (!(!(tdls_vdev).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: invalid tdls vdev object\0".as_ptr()) as *const u8), ((b"tdls_check_peer_buf_capable\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((16 as i32)))) { break '__kf_loop_1; }
            head = (((((((&raw mut (*(tdls_vdev)).peer_list)) as *mut qdf_list_s)).wrapping_offset((i) as isize))) as *mut qdf_list_s);
            status = qdf_list_peek_front(head, (((&raw mut (p_node))) as *mut *mut list_head));
            '__kf_loop_2: while (((0 as u32)) == (status)) {
                peer = { {
}
(((((((p_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut tdls_peer) };
                if ((((!(peer).is_null()) && ((((((4 as i32)) as u32)) == ((*(peer)).link_status))))) && ((!(((*(peer)).buf_sta_capable) != 0)))) {
                    return ((0 as i32)) != 0;
                }
                status = qdf_list_peek_next(head, p_node, (((&raw mut (p_node))) as *mut *mut list_head));
            }
        }
    }
    return ((1 as i32)) != 0;
}

// source line 2324
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_scan_callback(mut tdls_soc: *mut tdls_soc_priv_obj) -> u32 {
    let mut tdls_vdev: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut tdls_peer_count: u16 = 0 as u16;
    let mut feature: u32 = 0 as u32;
    let mut peer_buf_capable: bool = false;
    let mut status: u32 = 0 as u32;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut __ticks__2: u64 = 0 as u64;
    let mut rate_limited__3: bool = false;
    '__lbl_return_success: {
        '__lbl_disable_tdls: {
            status = (0 as u32);
            if (((0 as u32)) == ((*(tdls_soc)).tdls_current_mode)) {
                return status;
            }
            vdev = tdls_get_vdev((*(tdls_soc)).soc, (((17 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                return status;
            }
            tdls_vdev = wlan_vdev_get_tdls_vdev_obj(vdev);
            if (!(!(tdls_vdev).is_null())) {
                break '__lbl_return_success;
            }
            if !(tdls_is_progress(tdls_vdev, (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (0 as u8))).is_null() {
                if (({ let __lp = ((&raw mut (*(tdls_soc)).scan_reject_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) >= ((5 as i32))) {
                    { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((0 as u32), (((4 as i32)) as u32), ((b"%s: Allow scan during tdls, as scan reject count %d reached threshold\0".as_ptr()) as *const u8), ((b"tdls_scan_callback\0".as_ptr()) as *const u8), (*(tdls_soc)).scan_reject_count);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                    (*(tdls_soc)).scan_reject_count = (0 as i32);
                    status = (0 as u32);
                } else {
                    { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((0 as u32), (((3 as i32)) as u32), ((b"%s: tdls in progress. scan rejected %d\0".as_ptr()) as *const u8), ((b"tdls_scan_callback\0".as_ptr()) as *const u8), (*(tdls_soc)).scan_reject_count);
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
                    status = (((8 as i32)) as u32);
                }
            }
            tdls_peer_count = (*(tdls_soc)).connected_peer_count;
            if (!((tdls_peer_count) != 0)) {
                break '__lbl_disable_tdls;
            }
            feature = ((*(tdls_soc)).tdls_configs).tdls_feature_flags;
            if (((feature) & ((((16 as i32)) as u32)))) != 0 {
                __qdf_trace_noop((0 as u32), ((b"TDLS Scan enabled so allow scan, tdls peers cnt %d\0".as_ptr()) as *const u8), ((tdls_peer_count) as i32));
                break '__lbl_disable_tdls;
            }
            if (((((feature) & ((((4 as i32)) as u32)))) != 0) && (((((tdls_peer_count) as i32)) <= ((1 as i32))))) {
                peer_buf_capable = tdls_check_peer_buf_capable(tdls_vdev);
                if peer_buf_capable {
                    __qdf_trace_noop((0 as u32), ((b"All peers (num %d) bufSTAs, we can be sleep sta, so allow scan, tdls mode changed to %d\0".as_ptr()) as *const u8), ((tdls_peer_count) as i32), (*(tdls_soc)).tdls_current_mode);
                    break '__lbl_disable_tdls;
                }
            }
            tdls_disable_offchan_and_teardown_links(vdev);
        } // label: disable_tdls
        tdls_set_current_mode(tdls_soc, (0 as u32), ((0 as i32)) != 0, (((1 as i32)) as u32));
    } // label: return_success
    wlan_objmgr_vdev_release_ref(vdev, (((17 as i32)) as u32));
    return status;
    0 as u32
}

// source line 2394
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_scan_serialization_comp_info_cb(mut vdev: *mut wlan_objmgr_vdev, mut comp_info: *mut wlan_serialization_rules_info, mut cmd: *mut wlan_serialization_command) {
    let mut tdls_soc: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut status: u32 = 0 as u32;
    if (!(!(comp_info).is_null())) {
        return;
    }
    tdls_soc = tdls_soc_global;
    ((*(comp_info)).scan_info).is_tdls_in_progress = ((0 as i32)) != 0;
    status = tdls_scan_callback(tdls_soc);
    if (((((8 as i32)) as u32)) == (status)) {
        ((*(comp_info)).scan_info).is_tdls_in_progress = ((1 as i32)) != 0;
    }
}

// source line 2410
unsafe extern "C" fn tdls_find_opclass_frm_freq(mut vdev: *mut wlan_objmgr_vdev, mut ch_freq: u32, mut bw_offset: u8, mut behav_limit: u16) -> u8 {
    let mut pdev: *mut wlan_objmgr_pdev = wlan_vdev_get_pdev(vdev);
    let mut channel: u8 = 0 as u8;
    let mut opclass: u8 = 0 as u8;
    let mut global_tbl_lookup: bool = ((0 as i32)) != 0;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"tdls_find_opclass_frm_freq\0".as_ptr()) as *const u8));
        return (0 as u8);
    }
    if wlan_reg_is_6ghz_chan_freq(((ch_freq) as u16)) {
        __qdf_trace_noop_ret((0 as u32), ((b"allow to set op class with global_op_class\0".as_ptr()) as *const u8));
        global_tbl_lookup = ((1 as i32)) != 0;
    }
    wlan_reg_freq_width_to_chan_op_class(pdev, ch_freq, ((bw_offset) as u16), global_tbl_lookup, (((((1 as u64)) << ((((behav_limit) as i32)) as u32))) as u16), (((&raw mut (opclass))) as *mut u8), (((&raw mut (channel))) as *mut u8));
    return opclass;
}

// source line 2436
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_get_opclass_from_bandwidth(mut vdev: *mut wlan_objmgr_vdev, mut freq: u32, mut bw_offset: u8, mut reg_bw_offset: *mut u8) -> u8 {
    let mut opclass: u8 = 0 as u8;
    if (((((bw_offset) as i32)) & ((8 as i32)))) != 0 {
        opclass = tdls_find_opclass_frm_freq(vdev, freq, (((160 as i32)) as u8), (0 as u16));
        (*(reg_bw_offset)) = (((5 as i32)) as u8);
    } else {
        if (((((bw_offset) as i32)) & ((4 as i32)))) != 0 {
            opclass = tdls_find_opclass_frm_freq(vdev, freq, (((80 as i32)) as u8), (0 as u16));
            (*(reg_bw_offset)) = (((4 as i32)) as u8);
        } else {
            if (((((bw_offset) as i32)) & ((2 as i32)))) != 0 {
                opclass = tdls_find_opclass_frm_freq(vdev, freq, (((40 as i32)) as u8), (((1 as i32)) as u16));
                (*(reg_bw_offset)) = (((1 as i32)) as u8);
                if (!((opclass) != 0)) {
                    opclass = tdls_find_opclass_frm_freq(vdev, freq, (((40 as i32)) as u8), (((2 as i32)) as u16));
                    (*(reg_bw_offset)) = (((3 as i32)) as u8);
                }
            } else {
                if (((((bw_offset) as i32)) & ((1 as i32)))) != 0 {
                    opclass = tdls_find_opclass_frm_freq(vdev, freq, (((20 as i32)) as u8), (0 as u16));
                    (*(reg_bw_offset)) = (0 as u8);
                } else {
                    opclass = tdls_find_opclass_frm_freq(vdev, freq, (((160 as i32)) as u8), (0 as u16));
                    (*(reg_bw_offset)) = (((5 as i32)) as u8);
                }
            }
        }
    }
    return opclass;
}

