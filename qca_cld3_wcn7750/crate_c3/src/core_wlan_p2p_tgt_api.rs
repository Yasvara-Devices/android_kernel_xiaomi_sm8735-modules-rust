// ===========================================================================
// LAYER 1: Module Core Logic — wlan_p2p_tgt_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/p2p/dispatcher/src/wlan_p2p_tgt_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 45
#[inline(always)]
unsafe extern "C" fn wlan_psoc_get_p2p_tx_ops(mut psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_p2p_tx_ops {
    return (((&raw mut (*(((*(psoc)).soc_cb).tx_ops)).p2p)) as *mut wlan_lmac_if_p2p_tx_ops);
}

// source line 51
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_p2p_unregister_ap_assist_bmiss_ev_handler(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut p2p_ops: *mut wlan_lmac_if_p2p_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_p2p_tx_ops);
    let mut status: u32 = (((16 as i32)) as u32);
    p2p_ops = wlan_psoc_get_p2p_tx_ops(psoc);
    if ((!(p2p_ops).is_null()) && (((*(p2p_ops)).unreg_ap_assist_bmiss_ev_handler).is_some())) {
        status = (((*(p2p_ops)).unreg_ap_assist_bmiss_ev_handler).unwrap_unchecked())(psoc);
        if (((0 as u32)) != (status)) {
            __qdf_trace_noop((((78 as i32)) as u32), ((b"unreg ap assist bmiss event status %d\0".as_ptr()) as *const u8), status);
        }
    }
    return status;
}

// source line 68
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_p2p_register_ap_assist_bmiss_ev_handler(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut p2p_ops: *mut wlan_lmac_if_p2p_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_p2p_tx_ops);
    let mut status: u32 = (((16 as i32)) as u32);
    p2p_ops = wlan_psoc_get_p2p_tx_ops(psoc);
    if ((!(p2p_ops).is_null()) && (((*(p2p_ops)).reg_ap_assist_bmiss_ev_handler).is_some())) {
        status = (((*(p2p_ops)).reg_ap_assist_bmiss_ev_handler).unwrap_unchecked())(psoc);
        if (((0 as u32)) != (status)) {
            __qdf_trace_noop((((78 as i32)) as u32), ((b"reg ap assist bmiss event status %d\0".as_ptr()) as *const u8), status);
        }
    }
    return status;
}

// source line 85
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_p2p_register_lo_ev_handler(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut p2p_ops: *mut wlan_lmac_if_p2p_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_p2p_tx_ops);
    let mut status: u32 = (((16 as i32)) as u32);
    p2p_ops = wlan_psoc_get_p2p_tx_ops(psoc);
    if ((!(p2p_ops).is_null()) && (((*(p2p_ops)).reg_lo_ev_handler).is_some())) {
        status = (((*(p2p_ops)).reg_lo_ev_handler).unwrap_unchecked())(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        __qdf_trace_noop((((78 as i32)) as u32), ((b"register lo event, status:%d\0".as_ptr()) as *const u8), status);
    }
    return status;
}

// source line 100
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_p2p_unregister_lo_ev_handler(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut p2p_ops: *mut wlan_lmac_if_p2p_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_p2p_tx_ops);
    let mut status: u32 = (((16 as i32)) as u32);
    p2p_ops = wlan_psoc_get_p2p_tx_ops(psoc);
    if ((!(p2p_ops).is_null()) && (((*(p2p_ops)).unreg_lo_ev_handler).is_some())) {
        status = (((*(p2p_ops)).unreg_lo_ev_handler).unwrap_unchecked())(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        __qdf_trace_noop((((78 as i32)) as u32), ((b"unregister lo event, status:%d\0".as_ptr()) as *const u8), status);
    }
    return status;
}

// source line 115
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_p2p_lo_event_cb(mut psoc: *mut wlan_objmgr_psoc, mut event_info: *mut p2p_lo_event) -> u32 {
    let mut lo_stop_event: *mut p2p_lo_stop_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_lo_stop_event);
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((78 as i32)) as u32), ((b"soc:%pK, event_info:%pK\0".as_ptr()) as *const u8), psoc, event_info);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc context passed is NULL\0".as_ptr()) as *const u8), ((b"tgt_p2p_lo_event_cb\0".as_ptr()) as *const u8));
        if !(event_info).is_null() {
            __qdf_mem_free(((event_info) as *mut core::ffi::c_void));
        }
        return (((4 as i32)) as u32);
    }
    p2p_soc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((5 as i32)) as u32))) as *mut p2p_soc_priv_obj);
    if (!(!(p2p_soc_obj).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: p2p soc object is NULL\0".as_ptr()) as *const u8), ((b"tgt_p2p_lo_event_cb\0".as_ptr()) as *const u8));
        if !(event_info).is_null() {
            __qdf_mem_free(((event_info) as *mut core::ffi::c_void));
        }
        return (((4 as i32)) as u32);
    }
    if (!(!(event_info).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid lo stop event information\0".as_ptr()) as *const u8), ((b"tgt_p2p_lo_event_cb\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    lo_stop_event = ((__qdf_mem_malloc((16u64), ((b"tgt_p2p_lo_event_cb\0".as_ptr()) as *const u8), (((146 as i32)) as u32))) as *mut p2p_lo_stop_event);
    if (!(!(lo_stop_event).is_null())) {
        __qdf_mem_free(((event_info) as *mut core::ffi::c_void));
        return (((2 as i32)) as u32);
    }
    (*(lo_stop_event)).p2p_soc_obj = p2p_soc_obj;
    (*(lo_stop_event)).lo_event = event_info;
    (msg).r#type = (((3 as i32)) as u16);
    (msg).bodyptr = ((lo_stop_event) as *mut core::ffi::c_void);
    (msg).callback = Some(p2p_process_evt);
    (msg).flush_callback = Some(p2p_event_flush_callback);
    status = scheduler_post_message_debug((((78 as i32)) as u32), (((78 as i32)) as u32), (((73 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (161 as i32), ((b"tgt_p2p_lo_event_cb\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        __qdf_mem_free((((*(lo_stop_event)).lo_event) as *mut core::ffi::c_void));
        __qdf_mem_free(((lo_stop_event) as *mut core::ffi::c_void));
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: post msg fail:%d\0".as_ptr()) as *const u8), ((b"tgt_p2p_lo_event_cb\0".as_ptr()) as *const u8), status);
    }
    return status;
}

// source line 173
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_p2p_add_mac_addr_status_event_cb(mut psoc: *mut wlan_objmgr_psoc, mut event_info: *mut p2p_set_mac_filter_evt) -> u32 {
    let mut mac_filter_rsp: *mut p2p_mac_filter_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_mac_filter_rsp);
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    let mut status: u32 = 0 as u32;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: random_mac:psoc context passed is NULL\0".as_ptr()) as *const u8), ((b"tgt_p2p_add_mac_addr_status_event_cb\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!(event_info).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: random_mac:invalid event_info\0".as_ptr()) as *const u8), ((b"tgt_p2p_add_mac_addr_status_event_cb\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    p2p_soc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((5 as i32)) as u32))) as *mut p2p_soc_priv_obj);
    if (!(!(p2p_soc_obj).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: random_mac:p2p soc object is NULL\0".as_ptr()) as *const u8), ((b"tgt_p2p_add_mac_addr_status_event_cb\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    mac_filter_rsp = ((__qdf_mem_malloc((16u64), ((b"tgt_p2p_add_mac_addr_status_event_cb\0".as_ptr()) as *const u8), (((197 as i32)) as u32))) as *mut p2p_mac_filter_rsp);
    if (!(!(mac_filter_rsp).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(mac_filter_rsp)).p2p_soc_obj = p2p_soc_obj;
    (*(mac_filter_rsp)).vdev_id = (*(event_info)).vdev_id;
    (*(mac_filter_rsp)).status = (*(event_info)).status;
    (msg).r#type = (((5 as i32)) as u16);
    (msg).bodyptr = ((mac_filter_rsp) as *mut core::ffi::c_void);
    (msg).callback = Some(p2p_process_evt);
    status = scheduler_post_message_debug((((78 as i32)) as u32), (((78 as i32)) as u32), (((73 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (209 as i32), ((b"tgt_p2p_add_mac_addr_status_event_cb\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        __qdf_mem_free(((mac_filter_rsp) as *mut core::ffi::c_void));
    }
    return status;
}

// source line 216
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_p2p_register_macaddr_rx_filter_evt_handler(mut psoc: *mut wlan_objmgr_psoc, mut reg: bool) -> u32 {
    let mut p2p_ops: *mut wlan_lmac_if_p2p_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_p2p_tx_ops);
    let mut status: u32 = (((16 as i32)) as u32);
    p2p_ops = wlan_psoc_get_p2p_tx_ops(psoc);
    if ((!(p2p_ops).is_null()) && (((*(p2p_ops)).reg_mac_addr_rx_filter_handler).is_some())) {
        status = (((*(p2p_ops)).reg_mac_addr_rx_filter_handler).unwrap_unchecked())(psoc, reg);
        __qdf_trace_noop((((78 as i32)) as u32), ((b"register mac addr rx filter event,  register %d status:%d\0".as_ptr()) as *const u8), ((reg) as i32), status);
    }
    return status;
}

// source line 232
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_p2p_register_noa_ev_handler(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut p2p_ops: *mut wlan_lmac_if_p2p_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_p2p_tx_ops);
    let mut status: u32 = (((16 as i32)) as u32);
    p2p_ops = wlan_psoc_get_p2p_tx_ops(psoc);
    if ((!(p2p_ops).is_null()) && (((*(p2p_ops)).reg_noa_ev_handler).is_some())) {
        status = (((*(p2p_ops)).reg_noa_ev_handler).unwrap_unchecked())(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        __qdf_trace_noop((((78 as i32)) as u32), ((b"register noa event, status:%d\0".as_ptr()) as *const u8), status);
    }
    return status;
}

// source line 247
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_p2p_unregister_noa_ev_handler(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut p2p_ops: *mut wlan_lmac_if_p2p_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_p2p_tx_ops);
    let mut status: u32 = (((16 as i32)) as u32);
    p2p_ops = wlan_psoc_get_p2p_tx_ops(psoc);
    if ((!(p2p_ops).is_null()) && (((*(p2p_ops)).unreg_noa_ev_handler).is_some())) {
        status = (((*(p2p_ops)).unreg_noa_ev_handler).unwrap_unchecked())(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        __qdf_trace_noop((((78 as i32)) as u32), ((b"unregister noa event, status:%d\0".as_ptr()) as *const u8), status);
    }
    return status;
}

// source line 262
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_p2p_scan_event_cb(mut vdev: *mut wlan_objmgr_vdev, mut event: *mut scan_event, mut arg: *mut core::ffi::c_void) {
    p2p_scan_event_cb(vdev, event, arg);
}

// source line 268
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_p2p_mgmt_download_comp_cb(mut context: *mut core::ffi::c_void, mut buf: *mut sk_buff, mut free: bool) -> u32 {
    __qdf_trace_noop((((78 as i32)) as u32), ((b"context:%pK, buf:%pK, free:%d\0".as_ptr()) as *const u8), context, qdf_nbuf_data(buf), ((free) as i32));
    qdf_nbuf_free(buf);
    return (0 as u32);
}

// source line 279
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_p2p_mgmt_ota_comp_cb(mut context: *mut core::ffi::c_void, mut buf: *mut sk_buff, mut status: u32, mut tx_compl_params: *mut core::ffi::c_void) -> u32 {
    let mut tx_conf_event: *mut p2p_tx_conf_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_tx_conf_event);
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut ret: u32 = 0 as u32;
    __qdf_trace_noop((((78 as i32)) as u32), ((b"context:%pK, buf:%pK, status:%d, tx complete params:%pK\0".as_ptr()) as *const u8), context, buf, status, tx_compl_params);
    if (!(!(context).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid context\0".as_ptr()) as *const u8), ((b"tgt_p2p_mgmt_ota_comp_cb\0".as_ptr()) as *const u8));
        qdf_nbuf_free(buf);
        return (((4 as i32)) as u32);
    }
    tx_conf_event = ((__qdf_mem_malloc((24u64), ((b"tgt_p2p_mgmt_ota_comp_cb\0".as_ptr()) as *const u8), (((295 as i32)) as u32))) as *mut p2p_tx_conf_event);
    if (!(!(tx_conf_event).is_null())) {
        qdf_nbuf_free(buf);
        return (((2 as i32)) as u32);
    }
    (*(tx_conf_event)).status = status;
    (*(tx_conf_event)).nbuf = buf;
    (*(tx_conf_event)).p2p_soc_obj = ((context) as *mut p2p_soc_priv_obj);
    (msg).r#type = (((1 as i32)) as u16);
    (msg).bodyptr = ((tx_conf_event) as *mut core::ffi::c_void);
    (msg).callback = Some(p2p_process_evt);
    (msg).flush_callback = Some(p2p_event_flush_callback);
    ret = scheduler_post_message_debug((((78 as i32)) as u32), (((78 as i32)) as u32), (((73 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (311 as i32), ((b"tgt_p2p_mgmt_ota_comp_cb\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (ret)) {
        __qdf_mem_free(((tx_conf_event) as *mut core::ffi::c_void));
        qdf_nbuf_free(buf);
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: post msg fail:%d\0".as_ptr()) as *const u8), ((b"tgt_p2p_mgmt_ota_comp_cb\0".as_ptr()) as *const u8), status);
    }
    return ret;
}

// source line 322
unsafe extern "C" fn p2p_is_p2p_discovery_frame(mut psoc: *mut wlan_objmgr_psoc, mut frame: *mut u8, mut frame_len: u32) -> bool {
    let mut frame_info: p2p_frame_info = core::mem::zeroed::<p2p_frame_info>();
    p2p_get_frame_info(frame, frame_len, (((&raw mut (frame_info))) as *mut p2p_frame_info));
    if (((frame_info).public_action_type) == ((((17 as i32)) as u32))) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 335
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_p2p_mgmt_frame_rx_cb(mut psoc: *mut wlan_objmgr_psoc, mut peer: *mut wlan_objmgr_peer, mut buf: *mut sk_buff, mut mgmt_rx_params: *mut mgmt_rx_event_params, mut frm_type: i32) -> u32 {
    let mut rx_mgmt: *mut p2p_rx_mgmt_frame = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_rx_mgmt_frame);
    let mut rx_mgmt_event: *mut p2p_rx_mgmt_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_rx_mgmt_event);
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_id: u32 = 0 as u32;
    let mut pdata: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((78 as i32)) as u32), ((b"psoc:%pK, peer:%pK, type:%d\0".as_ptr()) as *const u8), psoc, peer, frm_type);
    if (!(!(mgmt_rx_params).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mgmt rx params is NULL\0".as_ptr()) as *const u8), ((b"tgt_p2p_mgmt_frame_rx_cb\0".as_ptr()) as *const u8));
        qdf_nbuf_free(buf);
        return (((4 as i32)) as u32);
    }
    p2p_soc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((5 as i32)) as u32))) as *mut p2p_soc_priv_obj);
    if (!(!(p2p_soc_obj).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: p2p ctx is NULL, drop this frame\0".as_ptr()) as *const u8), ((b"tgt_p2p_mgmt_frame_rx_cb\0".as_ptr()) as *const u8));
        qdf_nbuf_free(buf);
        return (((16 as i32)) as u32);
    }
    if (!(!(peer).is_null())) {
        if (((*(p2p_soc_obj)).cur_roc_vdev_id) != ((4294967295 as u32))) {
            vdev_id = (*(p2p_soc_obj)).cur_roc_vdev_id;
        } else {
            if (((((((p2p_is_sta_vdev_usage_allowed_for_p2p_dev(psoc)) as i32)) != 0) && ((policy_mgr_mode_specific_connection_count(psoc, (((3 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) != 0))) && ((((p2p_is_p2p_discovery_frame(psoc, qdf_nbuf_data(buf), (*(mgmt_rx_params)).buf_len)) as i32)) != 0)) {
                vdev_id = ((p2p_psoc_priv_get_sta_vdev_id(psoc)) as u32);
            } else {
                __qdf_trace_noop((((78 as i32)) as u32), ((b"vdev id of current roc invalid\0".as_ptr()) as *const u8));
                qdf_nbuf_free(buf);
                return (((16 as i32)) as u32);
            }
        }
    } else {
        vdev = wlan_peer_get_vdev(peer);
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL in peer, drop this frame\0".as_ptr()) as *const u8), ((b"tgt_p2p_mgmt_frame_rx_cb\0".as_ptr()) as *const u8));
            qdf_nbuf_free(buf);
            return (((16 as i32)) as u32);
        }
        vdev_id = ((wlan_vdev_get_id(vdev)) as u32);
    }
    rx_mgmt_event = ((qdf_mem_malloc_atomic_fl((16u64), ((b"tgt_p2p_mgmt_frame_rx_cb\0".as_ptr()) as *const u8), (((398 as i32)) as u32))) as *mut p2p_rx_mgmt_event);
    if (!(!(rx_mgmt_event).is_null())) {
        __qdf_trace_noop_ret((((78 as i32)) as u32), ((b"Failed to allocate rx mgmt event\0".as_ptr()) as *const u8));
        qdf_nbuf_free(buf);
        return (((2 as i32)) as u32);
    }
    rx_mgmt = ((qdf_mem_malloc_atomic_fl((((24u64)).wrapping_add((((*(mgmt_rx_params)).buf_len) as u64))), ((b"tgt_p2p_mgmt_frame_rx_cb\0".as_ptr()) as *const u8), (((406 as i32)) as u32))) as *mut p2p_rx_mgmt_frame);
    if (!(!(rx_mgmt).is_null())) {
        __qdf_trace_noop_ret((((78 as i32)) as u32), ((b"Failed to allocate rx mgmt frame\0".as_ptr()) as *const u8));
        qdf_nbuf_free(buf);
        return (((2 as i32)) as u32);
    }
    pdata = qdf_nbuf_data(buf);
    (*(rx_mgmt)).frame_len = (*(mgmt_rx_params)).buf_len;
    (*(rx_mgmt)).rx_freq = (*(mgmt_rx_params)).chan_freq;
    (*(rx_mgmt)).vdev_id = vdev_id;
    (*(rx_mgmt)).frm_type = ((frm_type) as u32);
    (*(rx_mgmt)).rx_rssi = (((*(mgmt_rx_params)).snr).wrapping_add(((((96 as i32)).wrapping_neg()) as u32)));
    (*(rx_mgmt_event)).rx_mgmt = rx_mgmt;
    (*(rx_mgmt_event)).p2p_soc_obj = p2p_soc_obj;
    qdf_mem_copy((((((&raw mut (*(rx_mgmt)).buf)) as *mut u8)) as *mut core::ffi::c_void), ((pdata) as *const core::ffi::c_void), (*(mgmt_rx_params)).buf_len);
    (msg).r#type = (((2 as i32)) as u16);
    (msg).bodyptr = ((rx_mgmt_event) as *mut core::ffi::c_void);
    (msg).callback = Some(p2p_process_evt);
    (msg).flush_callback = Some(p2p_event_flush_callback);
    status = scheduler_post_message_debug((((78 as i32)) as u32), (((78 as i32)) as u32), (((73 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (430 as i32), ((b"tgt_p2p_mgmt_frame_rx_cb\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        __qdf_mem_free((((*(rx_mgmt_event)).rx_mgmt) as *mut core::ffi::c_void));
        __qdf_mem_free(((rx_mgmt_event) as *mut core::ffi::c_void));
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: post msg fail:%d\0".as_ptr()) as *const u8), ((b"tgt_p2p_mgmt_frame_rx_cb\0".as_ptr()) as *const u8), status);
    }
    qdf_nbuf_free(buf);
    return status;
}

// source line 441
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_p2p_noa_event_cb(mut psoc: *mut wlan_objmgr_psoc, mut event_info: *mut p2p_noa_info) -> u32 {
    let mut noa_event: *mut p2p_noa_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_noa_event);
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((78 as i32)) as u32), ((b"soc:%pK, event_info:%pK\0".as_ptr()) as *const u8), psoc, event_info);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc context passed is NULL\0".as_ptr()) as *const u8), ((b"tgt_p2p_noa_event_cb\0".as_ptr()) as *const u8));
        if !(event_info).is_null() {
            __qdf_mem_free(((event_info) as *mut core::ffi::c_void));
        }
        return (((4 as i32)) as u32);
    }
    p2p_soc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((5 as i32)) as u32))) as *mut p2p_soc_priv_obj);
    if (!(!(p2p_soc_obj).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: p2p soc object is NULL\0".as_ptr()) as *const u8), ((b"tgt_p2p_noa_event_cb\0".as_ptr()) as *const u8));
        if !(event_info).is_null() {
            __qdf_mem_free(((event_info) as *mut core::ffi::c_void));
        }
        return (((4 as i32)) as u32);
    }
    if (!(!(event_info).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid noa event information\0".as_ptr()) as *const u8), ((b"tgt_p2p_noa_event_cb\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    noa_event = ((__qdf_mem_malloc((16u64), ((b"tgt_p2p_noa_event_cb\0".as_ptr()) as *const u8), (((472 as i32)) as u32))) as *mut p2p_noa_event);
    if (!(!(noa_event).is_null())) {
        __qdf_mem_free(((event_info) as *mut core::ffi::c_void));
        return (((2 as i32)) as u32);
    }
    (*(noa_event)).p2p_soc_obj = p2p_soc_obj;
    (*(noa_event)).noa_info = event_info;
    (msg).r#type = (((4 as i32)) as u16);
    (msg).bodyptr = ((noa_event) as *mut core::ffi::c_void);
    (msg).callback = Some(p2p_process_evt);
    (msg).flush_callback = Some(p2p_event_flush_callback);
    status = scheduler_post_message_debug((((78 as i32)) as u32), (((78 as i32)) as u32), (((73 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (487 as i32), ((b"tgt_p2p_noa_event_cb\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        __qdf_mem_free((((*(noa_event)).noa_info) as *mut core::ffi::c_void));
        __qdf_mem_free(((noa_event) as *mut core::ffi::c_void));
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: post msg fail:%d\0".as_ptr()) as *const u8), ((b"tgt_p2p_noa_event_cb\0".as_ptr()) as *const u8), status);
    }
    return status;
}

// source line 511
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_p2p_ap_assist_dfs_group_bmiss_ev_handler(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    let mut ev_data: *mut p2p_ap_assist_dfs_group_bmiss = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_ap_assist_dfs_group_bmiss);
    p2p_soc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((5 as i32)) as u32))) as *mut p2p_soc_priv_obj);
    if (!(!(p2p_soc_obj).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: p2p soc object is NULL\0".as_ptr()) as *const u8), ((b"tgt_p2p_ap_assist_dfs_group_bmiss_ev_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ev_data = ((__qdf_mem_malloc((16u64), ((b"tgt_p2p_ap_assist_dfs_group_bmiss_ev_handler\0".as_ptr()) as *const u8), (((526 as i32)) as u32))) as *mut p2p_ap_assist_dfs_group_bmiss);
    if (!(!(ev_data).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(ev_data)).p2p_soc_obj = p2p_soc_obj;
    (*(ev_data)).vdev_id = vdev_id;
    (msg).r#type = (((6 as i32)) as u16);
    (msg).bodyptr = ((ev_data) as *mut core::ffi::c_void);
    (msg).callback = Some(p2p_process_evt);
    (msg).flush_callback = Some(p2p_event_flush_callback);
    status = scheduler_post_message_debug((((78 as i32)) as u32), (((78 as i32)) as u32), (((73 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (539 as i32), ((b"tgt_p2p_ap_assist_dfs_group_bmiss_ev_handler\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"p2p failed to post msg (%d), status (%d)\0".as_ptr()) as *const u8), (6 as i32), status);
        __qdf_mem_free(((ev_data) as *mut core::ffi::c_void));
    }
    return status;
}

// source line 549
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_p2p_is_fw_cancel_one_shot_noa_supported(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return target_if_p2p_is_fw_cancel_one_shot_noa_supported(psoc);
}

