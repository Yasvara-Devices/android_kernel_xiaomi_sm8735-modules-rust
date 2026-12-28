// ===========================================================================
// LAYER 1: Module Core Logic — wlan_tdls_tgt_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/tdls/dispatcher/src/wlan_tdls_tgt_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 33
#[inline(always)]
unsafe extern "C" fn wlan_psoc_get_tdls_txops(mut psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_tdls_tx_ops {
    return (((&raw mut (*(((*(psoc)).soc_cb).tx_ops)).tdls_tx_ops)) as *mut wlan_lmac_if_tdls_tx_ops);
}

// source line 44
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_tdls_set_fw_state(mut psoc: *mut wlan_objmgr_psoc, mut tdls_param: *mut tdls_info) -> u32 {
    let mut tdls_ops: *mut wlan_lmac_if_tdls_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tdls_tx_ops);
    tdls_ops = wlan_psoc_get_tdls_txops(psoc);
    if ((!(tdls_ops).is_null()) && (((*(tdls_ops)).update_fw_state).is_some())) {
        return (((*(tdls_ops)).update_fw_state).unwrap_unchecked())(psoc, tdls_param);
    } else {
        return (0 as u32);
    }
    0 as u32
}

// source line 56
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_tdls_set_offchan_mode(mut psoc: *mut wlan_objmgr_psoc, mut param: *mut tdls_channel_switch_params) -> u32 {
    let mut tdls_ops: *mut wlan_lmac_if_tdls_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tdls_tx_ops);
    tdls_ops = wlan_psoc_get_tdls_txops(psoc);
    if ((!(tdls_ops).is_null()) && (((*(tdls_ops)).set_offchan_mode).is_some())) {
        return (((*(tdls_ops)).set_offchan_mode).unwrap_unchecked())(psoc, param);
    } else {
        return (0 as u32);
    }
    0 as u32
}

// source line 68
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_tdls_send_mgmt_tx_completion(mut pmsg: *mut scheduler_msg) -> u32 {
    let mut status: u32 = (0 as u32);
    if (((!(!(pmsg).is_null()))) || ((!(!((*(pmsg)).bodyptr).is_null())))) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: msg: 0x%pK\0".as_ptr()) as *const u8), ((b"tgt_tdls_send_mgmt_tx_completion\0".as_ptr()) as *const u8), pmsg);
        {
            {
            }
        }
        return (((29 as i32)) as u32);
    }
    status = tdls_send_mgmt_tx_completion((((*(pmsg)).bodyptr) as *mut tdls_mgmt_tx_completion_ind));
    return status;
}

// source line 83
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_tdls_send_mgmt_rsp(mut pmsg: *mut scheduler_msg) -> u32 {
    let mut status: u32 = (0 as u32);
    if (((!(!(pmsg).is_null()))) || ((!(!((*(pmsg)).bodyptr).is_null())))) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: msg: 0x%pK\0".as_ptr()) as *const u8), ((b"tgt_tdls_send_mgmt_rsp\0".as_ptr()) as *const u8), pmsg);
        {
            {
            }
        }
        return (((29 as i32)) as u32);
    }
    status = tdls_process_send_mgmt_rsp((((*(pmsg)).bodyptr) as *mut tdls_send_mgmt_rsp));
    return status;
}

// source line 98
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_tdls_add_peer_rsp(mut pmsg: *mut scheduler_msg) -> u32 {
    let mut status: u32 = (0 as u32);
    if (((!(!(pmsg).is_null()))) || ((!(!((*(pmsg)).bodyptr).is_null())))) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: msg: 0x%pK\0".as_ptr()) as *const u8), ((b"tgt_tdls_add_peer_rsp\0".as_ptr()) as *const u8), pmsg);
        {
            {
            }
        }
        return (((29 as i32)) as u32);
    }
    status = tdls_process_add_peer_rsp((((*(pmsg)).bodyptr) as *mut tdls_add_sta_rsp));
    return status;
}

// source line 113
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_tdls_del_peer_rsp(mut pmsg: *mut scheduler_msg) -> u32 {
    let mut status: u32 = (0 as u32);
    if (((!(!(pmsg).is_null()))) || ((!(!((*(pmsg)).bodyptr).is_null())))) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: msg: 0x%pK\0".as_ptr()) as *const u8), ((b"tgt_tdls_del_peer_rsp\0".as_ptr()) as *const u8), pmsg);
        {
            {
            }
        }
        return (((29 as i32)) as u32);
    }
    status = tdls_process_del_peer_rsp((((*(pmsg)).bodyptr) as *mut tdls_del_sta_rsp));
    return status;
}

// source line 128
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_tdls_register_ev_handler(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut tdls_ops: *mut wlan_lmac_if_tdls_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tdls_tx_ops);
    tdls_ops = wlan_psoc_get_tdls_txops(psoc);
    if ((!(tdls_ops).is_null()) && (((*(tdls_ops)).tdls_reg_ev_handler).is_some())) {
        return (((*(tdls_ops)).tdls_reg_ev_handler).unwrap_unchecked())(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
    return (0 as u32);
}

// source line 139
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_tdls_unregister_ev_handler(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut tdls_ops: *mut wlan_lmac_if_tdls_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tdls_tx_ops);
    tdls_ops = wlan_psoc_get_tdls_txops(psoc);
    if ((*(tdls_ops)).tdls_unreg_ev_handler).is_some() {
        return (((*(tdls_ops)).tdls_unreg_ev_handler).unwrap_unchecked())(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    } else {
        return (0 as u32);
    }
    0 as u32
}

// source line 150
unsafe extern "C" fn tgt_tdls_event_flush_cb(mut msg: *mut scheduler_msg) -> u32 {
    let mut notify: *mut tdls_event_notify = (((*(msg)).bodyptr) as *mut tdls_event_notify);
    if ((!(notify).is_null()) && (!((*(notify)).vdev).is_null())) {
        wlan_objmgr_vdev_release_ref((*(notify)).vdev, (((16 as i32)) as u32));
        __qdf_mem_free(((notify) as *mut core::ffi::c_void));
    }
    return (0 as u32);
}

// source line 164
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_tdls_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut info: *mut tdls_event_info) -> u32 {
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut notify: *mut tdls_event_notify = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_event_notify);
    let mut vdev_id: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    if (((!(!(psoc).is_null()))) || ((!(!(info).is_null())))) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: psoc: 0x%pK, info: 0x%pK\0".as_ptr()) as *const u8), ((b"tgt_tdls_event_handler\0".as_ptr()) as *const u8), psoc, info);
        return (((29 as i32)) as u32);
    }
    __qdf_trace_noop((0 as u32), ((b"vdev: %d, type: %d, reason: %d%pM\0".as_ptr()) as *const u8), (((*(info)).vdev_id) as i32), (((*(info)).message_type) as i32), (*(info)).peer_reason, (((&raw mut ((*(info)).peermac).bytes)) as *mut u8));
    notify = ((__qdf_mem_malloc((24u64), ((b"tgt_tdls_event_handler\0".as_ptr()) as *const u8), (((179 as i32)) as u32))) as *mut tdls_event_notify);
    if (!(!(notify).is_null())) {
        return (((2 as i32)) as u32);
    }
    vdev_id = (*(info)).vdev_id;
    (*(notify)).vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((16 as i32)) as u32));
    if (!(!((*(notify)).vdev).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: null vdev, vdev_id: %d, psoc: 0x%pK\0".as_ptr()) as *const u8), ((b"tgt_tdls_event_handler\0".as_ptr()) as *const u8), ((vdev_id) as i32), psoc);
        return (((4 as i32)) as u32);
    }
    qdf_mem_copy((((((&raw mut (*(notify)).event)) as *mut tdls_event_info)) as *mut core::ffi::c_void), ((info) as *const core::ffi::c_void), (((16u64)) as u32));
    (msg).bodyptr = ((notify) as *mut core::ffi::c_void);
    (msg).callback = Some(tdls_process_evt);
    (msg).flush_callback = Some(tgt_tdls_event_flush_cb);
    status = scheduler_post_message_debug((0 as u32), (0 as u32), (((73 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (199 as i32), ((b"tgt_tdls_event_handler\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: can't post msg to handle tdls event\0".as_ptr()) as *const u8), ((b"tgt_tdls_event_handler\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref((*(notify)).vdev, (((16 as i32)) as u32));
        __qdf_mem_free(((notify) as *mut core::ffi::c_void));
    }
    return status;
}

// source line 209
unsafe extern "C" fn tgt_tdls_mgmt_frame_rx_flush_cb(mut msg: *mut scheduler_msg) -> u32 {
    let mut rx_mgmt_event: *mut tdls_rx_mgmt_event = (((*(msg)).bodyptr) as *mut tdls_rx_mgmt_event);
    if !(rx_mgmt_event).is_null() {
        if !((*(rx_mgmt_event)).rx_mgmt).is_null() {
            __qdf_mem_free((((*(rx_mgmt_event)).rx_mgmt) as *mut core::ffi::c_void));
        }
        __qdf_mem_free(((rx_mgmt_event) as *mut core::ffi::c_void));
    }
    (*(msg)).bodyptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    return (0 as u32);
}

// source line 227
unsafe extern "C" fn tgt_tdls_mgmt_frame_process_rx_cb(mut psoc: *mut wlan_objmgr_psoc, mut peer: *mut wlan_objmgr_peer, mut buf: *mut sk_buff, mut mgmt_rx_params: *mut mgmt_rx_event_params, mut frm_type: i32) -> u32 {
    let mut rx_mgmt: *mut tdls_rx_mgmt_frame = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_rx_mgmt_frame);
    let mut rx_mgmt_event: *mut tdls_rx_mgmt_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_rx_mgmt_event);
    let mut tdls_soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_id: u32 = 0 as u32;
    let mut pdata: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut status: u32 = 0 as u32;
    tdls_soc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((10 as i32)) as u32))) as *mut tdls_soc_priv_obj);
    if (!(!(tdls_soc_obj).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: tdls ctx is NULL, drop this frame\0".as_ptr()) as *const u8), ((b"tgt_tdls_mgmt_frame_process_rx_cb\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!(!(peer).is_null())) {
        vdev = tdls_get_vdev(psoc, (((16 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: current tdls vdev is null, can't get vdev id\0".as_ptr()) as *const u8), ((b"tgt_tdls_mgmt_frame_process_rx_cb\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        vdev_id = ((wlan_vdev_get_id(vdev)) as u32);
        wlan_objmgr_vdev_release_ref(vdev, (((16 as i32)) as u32));
    } else {
        vdev = wlan_peer_get_vdev(peer);
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL in peer, drop this frame\0".as_ptr()) as *const u8), ((b"tgt_tdls_mgmt_frame_process_rx_cb\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        vdev_id = ((wlan_vdev_get_id(vdev)) as u32);
    }
    rx_mgmt_event = ((qdf_mem_malloc_atomic_fl((16u64), ((b"tgt_tdls_mgmt_frame_process_rx_cb\0".as_ptr()) as *const u8), (((267 as i32)) as u32))) as *mut tdls_rx_mgmt_event);
    if (!(!(rx_mgmt_event).is_null())) {
        return (((2 as i32)) as u32);
    }
    rx_mgmt = ((qdf_mem_malloc_atomic_fl((((24u64)).wrapping_add((((*(mgmt_rx_params)).buf_len) as u64))), ((b"tgt_tdls_mgmt_frame_process_rx_cb\0".as_ptr()) as *const u8), (((272 as i32)) as u32))) as *mut tdls_rx_mgmt_frame);
    if (!(!(rx_mgmt).is_null())) {
        __qdf_trace_noop_ret((0 as u32), ((b"Failed to allocate rx mgmt frame\0".as_ptr()) as *const u8));
        __qdf_mem_free(((rx_mgmt_event) as *mut core::ffi::c_void));
        return (((2 as i32)) as u32);
    }
    pdata = qdf_nbuf_data(buf);
    (*(rx_mgmt)).frame_len = (*(mgmt_rx_params)).buf_len;
    (*(rx_mgmt)).rx_freq = (*(mgmt_rx_params)).chan_freq;
    (*(rx_mgmt)).vdev_id = vdev_id;
    (*(rx_mgmt)).frm_type = ((frm_type) as u32);
    (*(rx_mgmt)).rx_rssi = (((*(mgmt_rx_params)).rssi) as u32);
    (*(rx_mgmt_event)).rx_mgmt = rx_mgmt;
    (*(rx_mgmt_event)).tdls_soc_obj = tdls_soc_obj;
    qdf_mem_copy((((((&raw mut (*(rx_mgmt)).buf)) as *mut u8)) as *mut core::ffi::c_void), ((pdata) as *const core::ffi::c_void), (*(mgmt_rx_params)).buf_len);
    (msg).r#type = (((2 as i32)) as u16);
    (msg).bodyptr = ((rx_mgmt_event) as *mut core::ffi::c_void);
    (msg).callback = Some(tdls_process_rx_frame);
    (msg).flush_callback = Some(tgt_tdls_mgmt_frame_rx_flush_cb);
    status = scheduler_post_message_debug((0 as u32), (0 as u32), (((73 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (295 as i32), ((b"tgt_tdls_mgmt_frame_process_rx_cb\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        __qdf_mem_free(((rx_mgmt) as *mut core::ffi::c_void));
        __qdf_mem_free(((rx_mgmt_event) as *mut core::ffi::c_void));
    }
    qdf_nbuf_free(buf);
    return status;
}

// source line 306
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_tdls_mgmt_frame_rx_cb(mut psoc: *mut wlan_objmgr_psoc, mut peer: *mut wlan_objmgr_peer, mut buf: *mut sk_buff, mut mgmt_rx_params: *mut mgmt_rx_event_params, mut frm_type: i32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                __qdf_trace_noop((0 as u32), ((b"psoc:%pK, peer:%pK, type:%d\0".as_ptr()) as *const u8), psoc, peer, frm_type);
                if (!(!(buf).is_null())) {
                    qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: rx frame buff is null buf:%pK\0".as_ptr()) as *const u8), ((b"tgt_tdls_mgmt_frame_rx_cb\0".as_ptr()) as *const u8), buf);
                    return (((4 as i32)) as u32);
                }
                if (((!(!(mgmt_rx_params).is_null()))) || ((!(!(psoc).is_null())))) {
                    qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: input is NULL mgmt_rx_params:%pK psoc:%pK, peer:%pK\0".as_ptr()) as *const u8), ((b"tgt_tdls_mgmt_frame_rx_cb\0".as_ptr()) as *const u8), mgmt_rx_params, psoc, peer);
                    status = (((4 as i32)) as u32);
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                status = wlan_objmgr_peer_try_get_ref(peer, (((16 as i32)) as u32));
                if (((0 as u32)) != (status)) {
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                status = tgt_tdls_mgmt_frame_process_rx_cb(psoc, peer, buf, mgmt_rx_params, frm_type);
                wlan_objmgr_peer_release_ref(peer, (((16 as i32)) as u32));
                if (!((((0 as u32)) != (status)))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: release_nbuf
            1 => {
                qdf_nbuf_free(buf);
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_0
            2 => {
                return status;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as u32
}

// source line 345
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_tdls_peers_deleted_notification(mut psoc: *mut wlan_objmgr_psoc, mut session_id: u32) {
    tdls_peers_deleted_notification(psoc, ((session_id) as u8));
}

// source line 351
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_tdls_delete_all_peers_indication(mut psoc: *mut wlan_objmgr_psoc, mut session_id: u32) {
    tdls_check_and_indicate_delete_all_peers(psoc, ((session_id) as u8));
}

