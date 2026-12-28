// ===========================================================================
// LAYER 1: Module Core Logic — wlan_t2lm_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/mlo_mgr/src/wlan_t2lm_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 33
unsafe extern "C" fn t2lm_get_event_str(mut event: u32) -> *const u8 {
    if ((event) > ((((6 as i32)) as u32))) {
        return ((b"\0".as_ptr()) as *const u8);
    }
    match ((event) as i128) {
        0 => '__kf_sw_1: {
            return ((b"WLAN_T2LM_EV_ACTION_FRAME_RX_REQ\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"WLAN_T2LM_EV_ACTION_FRAME_TX_RESP\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"WLAN_T2LM_EV_ACTION_FRAME_TX_REQ\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"WLAN_T2LM_EV_ACTION_FRAME_RX_RESP\0".as_ptr()) as *const u8);
        },
        4 => '__kf_sw_1: {
            return ((b"WLAN_T2LM_EV_ACTION_FRAME_RX_TEARDOWN\0".as_ptr()) as *const u8);
        },
        5 => '__kf_sw_1: {
            return ((b"WLAN_T2LM_EV_ACTION_FRAME_TX_TEARDOWN\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"Unknown\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 51
unsafe extern "C" fn t2lm_get_connected_link_id(mut vdev: *mut wlan_objmgr_vdev) -> u16 {
    let mut ieee_link_mask: u16 = (0 as u16);
    let mut i: u8 = 0 as u8;
    let mut link_id: u8 = 0 as u8;
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    if (!(!((*(vdev)).mlo_dev_ctx).is_null())) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MLO dev context failed\0".as_ptr()) as *const u8), ((b"t2lm_get_connected_link_id\0".as_ptr()) as *const u8));
        return (0 as u16);
    }
    link_info = (((((((&raw mut (*((*((*(vdev)).mlo_dev_ctx)).link_ctx)).links_info)) as *mut mlo_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut mlo_link_info);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            link_id = ((*(link_info).wrapping_offset((i) as isize))).link_id;
            if ((((link_id) as i32)) == ((255 as i32))) {
                continue '__kf_loop_1;
            }
            { let __old = ieee_link_mask; let __nv = (__old | ((((((1 as u64)) << ((((link_id) as i32)) as u32))) as u16))); ieee_link_mask = __nv; __nv };
        }
    }
    return ieee_link_mask;
}

// source line 76
unsafe extern "C" fn t2lm_is_valid_t2lm_link_map(mut vdev: *mut wlan_objmgr_vdev, mut t2lm_req: *mut wlan_t2lm_onging_negotiation_info, mut valid_dir: *mut u32) -> bool {
    let mut i: u8 = 0 as u8;
    let mut tid: u8 = (0 as u8);
    let mut dir: u32 = (((4 as i32)) as u32);
    let mut ieee_link_mask: u16 = (0 as u16);
    let mut provisioned_links: u16 = (0 as u16);
    let mut is_valid_link_mask: bool = ((0 as i32)) != 0;
    let mut curr_force_state: ml_link_force_state = { let mut __init: ml_link_force_state = core::mem::zeroed();
__init.force_active_bitmap = (0 as u16);
__init };
    let mut psoc: *mut wlan_objmgr_psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL\0".as_ptr()) as *const u8), ((b"t2lm_is_valid_t2lm_link_map\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    ieee_link_mask = t2lm_get_connected_link_id(vdev);
    {
        dir = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = dir; let __nv = (__old).wrapping_add(1); dir = __nv; __old }; }
            if !(((dir) < ((((3 as i32)) as u32)))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (*(t2lm_req)).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset((dir) as isize))).direction) == ((((4 as i32)) as u32))) {
                continue '__kf_loop_1;
            }
            if (((((((*((((&raw mut (*(t2lm_req)).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset((dir) as isize))).default_link_mapping) as i32)) != 0) && (((((*((((&raw mut (*(t2lm_req)).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset((dir) as isize))).direction) == ((((2 as i32)) as u32))))) {
                is_valid_link_mask = ((1 as i32)) != 0;
                (*(valid_dir)) = dir;
                continue '__kf_loop_1;
            }
            {
                tid = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = tid; let __nv = (__old).wrapping_add(1); tid = __nv; __old }; }
                    if !(((((tid) as i32)) < ((8 as i32)))) { break '__kf_loop_2; }
                    provisioned_links = (*((((&raw mut ((*((((&raw mut (*(t2lm_req)).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset((dir) as isize))).ieee_link_map_tid)) as *mut u16)).wrapping_offset((tid) as isize));
                    {
                        i = (0 as u8);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as i32)) < ((16 as i32)))) { break '__kf_loop_3; }
                            if (!((((((provisioned_links) as u64)) & ((((1 as u64)) << ((((i) as i32)) as u32))))) != 0)) {
                                continue '__kf_loop_3;
                            }
                            if (((((ieee_link_mask) as u64)) & ((((1 as u64)) << ((((i) as i32)) as u32))))) != 0 {
                                is_valid_link_mask = ((1 as i32)) != 0;
                                (*(valid_dir)) = dir;
                                continue '__kf_loop_3;
                            } else {
                                return ((0 as i32)) != 0;
                            }
                        }
                    }
                }
            }
        }
    }
    ml_nlink_get_curr_force_state(psoc, vdev, (((&raw mut (curr_force_state))) as *mut ml_link_force_state));
    __qdf_trace_noop((((153 as i32)) as u32), ((b"Current force state force_inactive_bitmap: %d force_active_bitmap: %d curr_dynamic_inactive_bitmap: %d curr_active_bitmap: %d curr_inactive_bitmap: %d\0".as_ptr()) as *const u8), (((curr_force_state).force_inactive_bitmap) as i32), (((curr_force_state).force_active_bitmap) as i32), (((curr_force_state).curr_dynamic_inactive_bitmap) as i32), (((curr_force_state).curr_active_bitmap) as i32), (((curr_force_state).curr_inactive_bitmap) as i32));
    if (((((!(((*((((&raw mut (*(t2lm_req)).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset(((2 as i32)) as isize))).default_link_mapping))) && (((((*((((&raw mut ((*((((&raw mut (*(t2lm_req)).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset(((2 as i32)) as isize))).ieee_link_map_tid)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32)) != 0))) && ((((((((*((((&raw mut ((*((((&raw mut (*(t2lm_req)).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset(((2 as i32)) as isize))).ieee_link_map_tid)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((((curr_force_state).force_inactive_bitmap) as i32)))) == ((((*((((&raw mut ((*((((&raw mut (*(t2lm_req)).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset(((2 as i32)) as isize))).ieee_link_map_tid)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32))))) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TTLM req: 0x%x failed due to force_inactive link: 0x%x\0".as_ptr()) as *const u8), ((b"t2lm_is_valid_t2lm_link_map\0".as_ptr()) as *const u8), (((*((((&raw mut ((*((((&raw mut (*(t2lm_req)).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset(((2 as i32)) as isize))).ieee_link_map_tid)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32), (((curr_force_state).force_inactive_bitmap) as i32));
        return ((0 as i32)) != 0;
    }
    return is_valid_link_mask;
}

// source line 153
#[unsafe(no_mangle)]
pub unsafe extern "C" fn t2lm_gen_dialog_token(mut t2lm_policy: *mut wlan_mlo_peer_t2lm_policy) -> u8 {
    if (!(!(t2lm_policy).is_null())) {
        return (0 as u8);
    }
    if (((((*(t2lm_policy)).self_gen_dialog_token) as i32)) == ((255 as i32))) {
        (*(t2lm_policy)).self_gen_dialog_token = (((1 as i32)) as u8);
    } else {
        { let __lp = ((&raw mut (*(t2lm_policy)).self_gen_dialog_token)) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u8)); *__lp = __nv; __nv };
    }
    __qdf_trace_noop((((153 as i32)) as u32), ((b"gen dialog token %d\0".as_ptr()) as *const u8), (((*(t2lm_policy)).self_gen_dialog_token) as i32));
    return (*(t2lm_policy)).self_gen_dialog_token;
}

// source line 168
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ttlm_valid_n_copy_for_rx_req(mut vdev: *mut wlan_objmgr_vdev, mut peer: *mut wlan_objmgr_peer, mut t2lm_req: *mut wlan_t2lm_onging_negotiation_info) -> u32 {
    let mut dir: u32 = (((3 as i32)) as u32);
    let mut valid_map: bool = ((0 as i32)) != 0;
    let mut status: u32 = (0 as u32);
    let mut ml_peer: *mut wlan_mlo_peer_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
    let mut t2lm: *mut wlan_t2lm_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_t2lm_info);
    ml_peer = (*(peer)).mlo_peer_ctx;
    if (!(!(ml_peer).is_null())) {
        return (((16 as i32)) as u32);
    }
    valid_map = t2lm_is_valid_t2lm_link_map(vdev, t2lm_req, (((&raw mut (dir))) as *mut u32));
    if (((!(valid_map))) || (((dir) >= ((((3 as i32)) as u32))))) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reject t2lm conf, dir %d\0".as_ptr()) as *const u8), ((b"ttlm_valid_n_copy_for_rx_req\0".as_ptr()) as *const u8), dir);
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((153 as i32)) as u32), ((b"Link match found, accept t2lm conf dir:%d\0".as_ptr()) as *const u8), dir);
    if ((((*((((&raw mut (*(t2lm_req)).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset((dir) as isize))).direction) != ((((4 as i32)) as u32))) {
        wlan_t2lm_clear_peer_negotiation(peer);
        t2lm = (((((((&raw mut (((*(ml_peer)).t2lm_policy).t2lm_negotiated_info).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset((dir) as isize))) as *mut wlan_t2lm_info);
        qdf_mem_copy(((t2lm) as *mut core::ffi::c_void), (((((((((&raw mut (*(t2lm_req)).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset((dir) as isize))) as *mut wlan_t2lm_info)) as *const core::ffi::c_void), (((52u64)) as u32));
    }
    wlan_connectivity_t2lm_req_resp_event(vdev, (*(t2lm_req)).dialog_token, (0 as u32), (0 as u32), (((*(wlan_vdev_mlme_get_bss_chan(vdev))).ch_freq) as u32), ((1 as i32)) != 0, (((45 as i32)) as u8));
    return status;
}

// source line 212
unsafe extern "C" fn ttlm_handle_rx_req_in_sm(mut vdev: *mut wlan_objmgr_vdev, mut peer: *mut wlan_objmgr_peer, mut t2lm_req: *mut wlan_t2lm_onging_negotiation_info) -> u32 {
    let mut ml_peer: *mut wlan_mlo_peer_context = (*(peer)).mlo_peer_ctx;
    if (!(!(ml_peer).is_null())) {
        return (((16 as i32)) as u32);
    }
    return ttlm_sm_deliver_event(ml_peer, (((4 as i32)) as u32), (((172u64)) as u16), ((t2lm_req) as *mut core::ffi::c_void));
}

// source line 236
#[unsafe(no_mangle)]
pub unsafe extern "C" fn t2lm_handle_rx_req(mut vdev: *mut wlan_objmgr_vdev, mut peer: *mut wlan_objmgr_peer, mut event_data: *mut core::ffi::c_void, mut frame_len: u32, mut token: *mut u8) -> u32 {
    let mut t2lm_req: wlan_t2lm_onging_negotiation_info = { let mut __init: wlan_t2lm_onging_negotiation_info = core::mem::zeroed();
__init.category = (0 as u32);
__init };
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    if (!(!(vdev).is_null())) {
        return (((29 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        return (((29 as i32)) as u32);
    }
    if (!((wlan_mlme_get_t2lm_negotiation_supported(psoc)) != 0)) {
        __qdf_trace_noop_ret((((104 as i32)) as u32), ((b"T2LM negotiation not supported\0".as_ptr()) as *const u8));
        return (((11 as i32)) as u32);
    }
    status = ((wlan_mlo_parse_t2lm_action_frame((((&raw mut (t2lm_req))) as *mut wlan_t2lm_onging_negotiation_info), ((event_data) as *mut wlan_action_frame), frame_len, (((1 as i32)) as u32))) as u32);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to parse T2LM request action frame\0".as_ptr()) as *const u8), ((b"t2lm_handle_rx_req\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = ttlm_handle_rx_req_in_sm(vdev, peer, (((&raw mut (t2lm_req))) as *mut wlan_t2lm_onging_negotiation_info));
    (*(token)) = (t2lm_req).dialog_token;
    return status;
}

// source line 272
#[unsafe(no_mangle)]
pub unsafe extern "C" fn t2lm_handle_tx_resp(mut vdev: *mut wlan_objmgr_vdev, mut event_data: *mut core::ffi::c_void, mut token: *mut u8) -> u32 {
    return (0 as u32);
}

// source line 278
#[unsafe(no_mangle)]
pub unsafe extern "C" fn t2lm_handle_tx_req(mut vdev: *mut wlan_objmgr_vdev, mut peer: *mut wlan_objmgr_peer, mut event_data: *mut core::ffi::c_void, mut token: *mut u8) -> u32 {
    let mut t2lm_neg: *mut wlan_t2lm_onging_negotiation_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_t2lm_onging_negotiation_info);
    let mut args: wlan_action_frame_args = core::mem::zeroed::<wlan_action_frame_args>();
    let mut status: u32 = 0 as u32;
    if (!(!(vdev).is_null())) {
        return (((29 as i32)) as u32);
    }
    if (!(!(event_data).is_null())) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null event data ptr\0".as_ptr()) as *const u8), ((b"t2lm_handle_tx_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    t2lm_neg = ((event_data) as *mut wlan_t2lm_onging_negotiation_info);
    (args).category = (((37 as i32)) as u8);
    (args).action = (0 as u8);
    (args).arg1 = (((*(token))) as u32);
    status = lim_send_t2lm_action_req_frame(vdev, wlan_peer_get_macaddr(peer), (((&raw mut (args))) as *mut wlan_action_frame_args), t2lm_neg, (*(token)));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send T2LM action request frame\0".as_ptr()) as *const u8), ((b"t2lm_handle_tx_req\0".as_ptr()) as *const u8));
    } else {
        __qdf_trace_noop((((153 as i32)) as u32), ((b"Copy the ongoing neg to peer\0".as_ptr()) as *const u8));
        qdf_mem_copy((((((&raw mut ((*((*(peer)).mlo_peer_ctx)).t2lm_policy).ongoing_tid_to_link_mapping)) as *mut wlan_t2lm_onging_negotiation_info)) as *mut core::ffi::c_void), ((t2lm_neg) as *const core::ffi::c_void), (((172u64)) as u32));
    }
    return status;
}

// source line 317
unsafe extern "C" fn t2lm_populate_peer_level_tid_to_link_mapping(mut vdev: *mut wlan_objmgr_vdev, mut ml_peer: *mut wlan_mlo_peer_context, mut t2lm_rsp: *mut wlan_t2lm_onging_negotiation_info) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut t2lm_req: *mut wlan_t2lm_onging_negotiation_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_t2lm_onging_negotiation_info);
    let mut dir: u8 = 0 as u8;
    let mut t2lm_info: *mut wlan_t2lm_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_t2lm_info);
    let mut t2lm_rsp_info: ttlm_rsp_info = core::mem::zeroed::<ttlm_rsp_info>();
    t2lm_req = (((&raw mut ((*(ml_peer)).t2lm_policy).ongoing_tid_to_link_mapping)) as *mut wlan_t2lm_onging_negotiation_info);
    if (!(!(t2lm_req).is_null())) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Ongoing tid neg is null\0".as_ptr()) as *const u8), ((b"t2lm_populate_peer_level_tid_to_link_mapping\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    {
        dir = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = dir; let __nv = (__old).wrapping_add(1); dir = __nv; __old }; }
            if !(((((dir) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            t2lm_info = (((((((&raw mut (*(t2lm_req)).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset((dir) as isize))) as *mut wlan_t2lm_info);
            if ((!(t2lm_info).is_null()) && ((((*(t2lm_info)).direction) != ((((4 as i32)) as u32))))) {
                if (((((*(t2lm_rsp)).dialog_token) as i32)) == ((((*(t2lm_req)).dialog_token) as i32))) {
                    (t2lm_rsp_info).t2lm_info = t2lm_info;
                    (t2lm_rsp_info).t2lm_resp_type = (*(t2lm_rsp)).t2lm_resp_type;
                    status = ttlm_sm_deliver_event(ml_peer, (((5 as i32)) as u32), (((24u64)) as u16), (((((&raw mut (t2lm_rsp_info))) as *mut ttlm_rsp_info)) as *mut core::ffi::c_void));
                    if (((0 as u32)) != (status)) {
                        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sending t2lm wmi failed\0".as_ptr()) as *const u8), ((b"t2lm_populate_peer_level_tid_to_link_mapping\0".as_ptr()) as *const u8));
                        break '__kf_loop_1;
                    }
                }
            }
        }
    }
    return status;
}

// source line 411
#[unsafe(no_mangle)]
pub unsafe extern "C" fn t2lm_handle_rx_resp(mut vdev: *mut wlan_objmgr_vdev, mut peer: *mut wlan_objmgr_peer, mut event_data: *mut core::ffi::c_void, mut frame_len: u32, mut token: *mut u8) -> u32 {
    let mut t2lm_rsp: wlan_t2lm_onging_negotiation_info = { let mut __init: wlan_t2lm_onging_negotiation_info = core::mem::zeroed();
__init.category = (0 as u32);
__init };
    let mut t2lm_req: *mut wlan_t2lm_onging_negotiation_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_t2lm_onging_negotiation_info);
    let mut status: u32 = 0 as u32;
    let mut ml_peer: *mut wlan_mlo_peer_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
    let mut channel: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer is null\0".as_ptr()) as *const u8), ((b"t2lm_handle_rx_resp\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    ml_peer = (*(peer)).mlo_peer_ctx;
    if (!(!(ml_peer).is_null())) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ml peer is null\0".as_ptr()) as *const u8), ((b"t2lm_handle_rx_resp\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(mlo_check_if_all_links_up(vdev))) {
        return (0 as u32);
    }
    status = ((wlan_mlo_parse_t2lm_action_frame((((&raw mut (t2lm_rsp))) as *mut wlan_t2lm_onging_negotiation_info), ((event_data) as *mut wlan_action_frame), frame_len, (((2 as i32)) as u32))) as u32);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to parse T2LM request action frame\0".as_ptr()) as *const u8), ((b"t2lm_handle_rx_resp\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"t2lm rsp dialog token %d\0".as_ptr()) as *const u8), (((t2lm_rsp).dialog_token) as i32));
    __qdf_trace_noop((((104 as i32)) as u32), ((b"t2lm rsp is %d\0".as_ptr()) as *const u8), (t2lm_rsp).t2lm_resp_type);
    t2lm_req = (((&raw mut ((*(ml_peer)).t2lm_policy).ongoing_tid_to_link_mapping)) as *mut wlan_t2lm_onging_negotiation_info);
    if (!(!(t2lm_req).is_null())) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Ongoing tid neg is null\0".as_ptr()) as *const u8), ((b"t2lm_handle_rx_resp\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = t2lm_populate_peer_level_tid_to_link_mapping(vdev, ml_peer, (((&raw mut (t2lm_rsp))) as *mut wlan_t2lm_onging_negotiation_info));
    channel = wlan_vdev_mlme_get_bss_chan(vdev);
    if (!(!(channel).is_null())) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev: %d channel infio not found\0".as_ptr()) as *const u8), ((b"t2lm_handle_rx_resp\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return (((16 as i32)) as u32);
    }
    wlan_connectivity_t2lm_req_resp_event(vdev, (t2lm_rsp).dialog_token, (0 as u32), (0 as u32), (((*(channel)).ch_freq) as u32), ((1 as i32)) != 0, (((46 as i32)) as u8));
    return status;
}

// source line 472
#[unsafe(no_mangle)]
pub unsafe extern "C" fn t2lm_handle_rx_teardown(mut vdev: *mut wlan_objmgr_vdev, mut peer: *mut wlan_objmgr_peer, mut event_data: *mut core::ffi::c_void) -> u32 {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut t2lm_ctx: *mut wlan_t2lm_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_t2lm_context);
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer is null\0".as_ptr()) as *const u8), ((b"t2lm_handle_rx_teardown\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"t2lm_handle_rx_teardown\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    mlo_dev_ctx = (*(vdev)).mlo_dev_ctx;
    if (!(!(mlo_dev_ctx).is_null())) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlo dev ctx is null\0".as_ptr()) as *const u8), ((b"t2lm_handle_rx_teardown\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    t2lm_ctx = (((&raw mut (*(mlo_dev_ctx)).t2lm_ctx)) as *mut wlan_t2lm_context);
    if (!(!(t2lm_ctx).is_null())) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: t2lm ctx is null\0".as_ptr()) as *const u8), ((b"t2lm_handle_rx_teardown\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    wlan_t2lm_clear_peer_negotiation(peer);
    wlan_mlo_dev_t2lm_notify_link_update(vdev, (((&raw mut ((*(t2lm_ctx)).established_t2lm).t2lm)) as *mut wlan_t2lm_info));
    wlan_send_tid_to_link_mapping(vdev, (((&raw mut ((*(t2lm_ctx)).established_t2lm).t2lm)) as *mut wlan_t2lm_info));
    return (0 as u32);
}

// source line 512
#[unsafe(no_mangle)]
pub unsafe extern "C" fn t2lm_handle_tx_teardown(mut vdev: *mut wlan_objmgr_vdev, mut event_data: *mut core::ffi::c_void) -> u32 {
    return (0 as u32);
}

// source line 518
#[unsafe(no_mangle)]
pub unsafe extern "C" fn t2lm_deliver_event(mut vdev: *mut wlan_objmgr_vdev, mut peer: *mut wlan_objmgr_peer, mut event: u32, mut event_data: *mut core::ffi::c_void, mut frame_len: u32, mut token: *mut u8) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = 0 as u32;
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"T2LM event received: %s(%d)\0".as_ptr()) as *const u8), t2lm_get_event_str(event), event);
    match ((event) as i128) {
        0 => '__kf_sw_1: {
            status = t2lm_handle_rx_req(vdev, peer, event_data, frame_len, token);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            status = t2lm_handle_tx_resp(vdev, event_data, token);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            status = t2lm_handle_tx_req(vdev, peer, event_data, token);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            status = t2lm_handle_rx_resp(vdev, peer, event_data, frame_len, token);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            status = t2lm_handle_rx_teardown(vdev, peer, event_data);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            status = t2lm_handle_tx_teardown(vdev, event_data);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            status = (((16 as i32)) as u32);
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unhandled T2LM event\0".as_ptr()) as *const u8), ((b"t2lm_deliver_event\0".as_ptr()) as *const u8));
        },
    }
    return status;
}

// source line 564
#[unsafe(no_mangle)]
pub unsafe extern "C" fn t2lm_get_tids_mapped_link_id(mut link_map_tid: u16) -> u16 {
    let mut all_tids_mapped_link_id: u16 = (0 as u16);
    let mut i: u8 = 0 as u8;
    let mut bit_mask: u8 = (((1 as i32)) as u8);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((16 as i32)))) { break '__kf_loop_1; }
            if (((((link_map_tid) as i32)) & (((bit_mask) as i32)))) != 0 {
                all_tids_mapped_link_id = ((i) as u16);
            }
            bit_mask = ((((((bit_mask) as i32)) << (((1 as i32)) as u32))) as u8);
        }
    }
    return all_tids_mapped_link_id;
}

// source line 580
#[unsafe(no_mangle)]
pub unsafe extern "C" fn t2lm_find_tid_mapped_link_id(mut t2lm_info: *mut wlan_t2lm_info, mut tid_mapped_link_id: *mut u16) -> u32 {
    let mut link_map_tid: u16 = 0 as u16;
    let mut tid: u8 = 0 as u8;
    if (!(!(t2lm_info).is_null())) {
        return (((29 as i32)) as u32);
    }
    if (*(t2lm_info)).default_link_mapping {
        __qdf_trace_noop((((153 as i32)) as u32), ((b"T2LM ie has default link mapping\0".as_ptr()) as *const u8));
        (*(tid_mapped_link_id)) = (((65535 as i32)) as u16);
        return (0 as u32);
    }
    link_map_tid = (*((((&raw mut (*(t2lm_info)).ieee_link_map_tid)) as *mut u16)).wrapping_offset(((0 as i32)) as isize));
    {
        tid = (((1 as i32)) as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = tid; let __nv = (__old).wrapping_add(1); tid = __nv; __old }; }
            if !(((((tid) as i32)) < ((8 as i32)))) { break '__kf_loop_1; }
            if ((((link_map_tid) as i32)) != ((((*((((&raw mut (*(t2lm_info)).ieee_link_map_tid)) as *mut u16)).wrapping_offset((tid) as isize))) as i32))) {
                __qdf_trace_noop((((104 as i32)) as u32), ((b"all tids are not mapped to same link set\0".as_ptr()) as *const u8));
                return (((16 as i32)) as u32);
            }
        }
    }
    (*(tid_mapped_link_id)) = link_map_tid;
    return (0 as u32);
}

// source line 608
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_t2lm_validate_candidate(mut scan_entry: *mut scan_cache_entry) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut t2lm_ctx: wlan_t2lm_context = core::mem::zeroed::<wlan_t2lm_context>();
    let mut tid_map_link_id: u16 = 0 as u16;
    let mut established_tid_mapped_link_id: u16 = 0 as u16;
    let mut upcoming_tid_mapped_link_id: u16 = 0 as u16;
    let mut established_tid_mapped: u16 = 0 as u16;
    let mut upcoming_tid_mapped: u16 = 0 as u16;
    '__lbl_end: {
        status = (0 as u32);
        established_tid_mapped_link_id = (0 as u16);
        upcoming_tid_mapped_link_id = (0 as u16);
        established_tid_mapped = (0 as u16);
        upcoming_tid_mapped = (0 as u16);
        status = wlan_mlo_parse_bcn_prbresp_t2lm_ie((((&raw mut (t2lm_ctx))) as *mut wlan_t2lm_context), util_scan_entry_t2lm(scan_entry), util_scan_entry_t2lm_len(scan_entry));
        if (((0 as u32)) != (status)) {
            break '__lbl_end;
        }
        status = t2lm_find_tid_mapped_link_id((((&raw mut ((t2lm_ctx).established_t2lm).t2lm)) as *mut wlan_t2lm_info), (((&raw mut (established_tid_mapped))) as *mut u16));
        if (((0 as u32)) != (status)) {
            break '__lbl_end;
        }
        status = t2lm_find_tid_mapped_link_id((((&raw mut ((t2lm_ctx).upcoming_t2lm).t2lm)) as *mut wlan_t2lm_info), (((&raw mut (upcoming_tid_mapped))) as *mut u16));
        if (((0 as u32)) != (status)) {
            break '__lbl_end;
        }
        if (!((established_tid_mapped) != 0)) {
            __qdf_trace_noop((((153 as i32)) as u32), ((b"established TID mapping: 0x%x not present, upcoming TID mapping: 0x%x\0".as_ptr()) as *const u8), ((established_tid_mapped) as i32), ((upcoming_tid_mapped) as i32));
            return (0 as u32);
        }
        established_tid_mapped_link_id = t2lm_get_tids_mapped_link_id(established_tid_mapped);
        upcoming_tid_mapped_link_id = t2lm_get_tids_mapped_link_id(upcoming_tid_mapped);
        __qdf_trace_noop((((153 as i32)) as u32), ((b"self link id %d established_tid_mapped_link_id 0x%x upcoming_tid_mapped_link_id 0x%x\0".as_ptr()) as *const u8), ((((*(scan_entry)).ml_info).self_link_id) as i32), ((established_tid_mapped_link_id) as i32), ((upcoming_tid_mapped_link_id) as i32));
        tid_map_link_id = ((((((established_tid_mapped_link_id) as i32)) & (((upcoming_tid_mapped_link_id) as i32)))) as u16);
        if (!((tid_map_link_id) != 0)) {
            tid_map_link_id = established_tid_mapped_link_id;
        }
        if ((((tid_map_link_id) as i32)) == (((((*(scan_entry)).ml_info).self_link_id) as i32))) {
            status = (0 as u32);
        } else {
            status = (((16 as i32)) as u32);
        }
    } // label: end
    return status;
    0 as u32
}

// source line 666
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_t2lm_clear_ongoing_negotiation(mut peer: *mut wlan_objmgr_peer) {
    let mut ml_peer: *mut wlan_mlo_peer_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
    let mut ongoing_tid_to_link_mapping: *mut wlan_t2lm_onging_negotiation_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_t2lm_onging_negotiation_info);
    let mut i: u8 = 0 as u8;
    ml_peer = (*(peer)).mlo_peer_ctx;
    if (!(!(ml_peer).is_null())) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ml peer is null\0".as_ptr()) as *const u8), ((b"wlan_t2lm_clear_ongoing_negotiation\0".as_ptr()) as *const u8));
        return;
    }
    ongoing_tid_to_link_mapping = (((&raw mut ((*(ml_peer)).t2lm_policy).ongoing_tid_to_link_mapping)) as *mut wlan_t2lm_onging_negotiation_info);
    if (!(!(ongoing_tid_to_link_mapping).is_null())) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ongoing tid mapping is null\0".as_ptr()) as *const u8), ((b"wlan_t2lm_clear_ongoing_negotiation\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mem_zero((((((&raw mut (*(ongoing_tid_to_link_mapping)).t2lm_info)) as *mut [wlan_t2lm_info; 3])) as *mut core::ffi::c_void), (((156 as u64)) as u32));
    (*(ongoing_tid_to_link_mapping)).dialog_token = (0 as u8);
    (*(ongoing_tid_to_link_mapping)).category = (0 as u32);
    (*(ongoing_tid_to_link_mapping)).t2lm_resp_type = (((135 as i32)) as u32);
    (*(ongoing_tid_to_link_mapping)).t2lm_tx_status = (0 as u32);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            ((*((((&raw mut (*(ongoing_tid_to_link_mapping)).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset((i) as isize))).direction = (((4 as i32)) as u32);
        }
    }
}

// source line 698
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_t2lm_clear_peer_negotiation(mut peer: *mut wlan_objmgr_peer) {
    let mut ml_peer: *mut wlan_mlo_peer_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
    let mut t2lm_negotiated_info: *mut wlan_prev_t2lm_negotiated_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_prev_t2lm_negotiated_info);
    let mut i: u8 = 0 as u8;
    ml_peer = (*(peer)).mlo_peer_ctx;
    if (!(!(ml_peer).is_null())) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ml peer is null\0".as_ptr()) as *const u8), ((b"wlan_t2lm_clear_peer_negotiation\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mem_zero((((((&raw mut (((*(ml_peer)).t2lm_policy).t2lm_negotiated_info).t2lm_info)) as *mut [wlan_t2lm_info; 3])) as *mut core::ffi::c_void), (((156 as u64)) as u32));
    (((*(ml_peer)).t2lm_policy).t2lm_negotiated_info).dialog_token = (0 as u16);
    t2lm_negotiated_info = (((&raw mut ((*(ml_peer)).t2lm_policy).t2lm_negotiated_info)) as *mut wlan_prev_t2lm_negotiated_info);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            ((*((((&raw mut (*(t2lm_negotiated_info)).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset((i) as isize))).direction = (((4 as i32)) as u32);
        }
    }
}

// source line 721
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_t2lm_clear_all_tid_mapping(mut vdev: *mut wlan_objmgr_vdev) {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut t2lm_ctx: *mut wlan_t2lm_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_t2lm_context);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev is null\0".as_ptr()) as *const u8), ((b"wlan_t2lm_clear_all_tid_mapping\0".as_ptr()) as *const u8));
        return;
    }
    if (!(wlan_vdev_mlme_is_mlo_vdev(vdev))) {
        return;
    }
    if (!(!((*(vdev)).mlo_dev_ctx).is_null())) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlo dev ctx is null\0".as_ptr()) as *const u8), ((b"wlan_t2lm_clear_all_tid_mapping\0".as_ptr()) as *const u8));
        return;
    }
    t2lm_ctx = (((&raw mut (*((*(vdev)).mlo_dev_ctx)).t2lm_ctx)) as *mut wlan_t2lm_context);
    peer = wlan_objmgr_vdev_try_get_bsspeer(vdev, (((90 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer is null\0".as_ptr()) as *const u8), ((b"wlan_t2lm_clear_all_tid_mapping\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mem_zero((((((&raw mut (*(t2lm_ctx)).established_t2lm)) as *mut wlan_mlo_t2lm_ie)) as *mut core::ffi::c_void), (((56u64)) as u32));
    (((*(t2lm_ctx)).established_t2lm).t2lm).direction = (((2 as i32)) as u32);
    (((*(t2lm_ctx)).established_t2lm).t2lm).default_link_mapping = ((1 as i32)) != 0;
    (((*(t2lm_ctx)).established_t2lm).t2lm).link_mapping_size = ((0 as i32)) != 0;
    qdf_mem_zero((((((&raw mut (*(t2lm_ctx)).upcoming_t2lm)) as *mut wlan_mlo_t2lm_ie)) as *mut core::ffi::c_void), (((56u64)) as u32));
    (((*(t2lm_ctx)).upcoming_t2lm).t2lm).direction = (((4 as i32)) as u32);
    __qdf_trace_noop((((153 as i32)) as u32), ((b"Clear the T2LM info received in assoc rsp\0".as_ptr()) as *const u8));
    t2lm_ctx = (((&raw mut (*((*((*(vdev)).mlo_dev_ctx)).sta_ctx)).copied_t2lm_ie_assoc_rsp)) as *mut wlan_t2lm_context);
    qdf_mem_zero((((((&raw mut (*(t2lm_ctx)).established_t2lm)) as *mut wlan_mlo_t2lm_ie)) as *mut core::ffi::c_void), (((56u64)) as u32));
    (((*(t2lm_ctx)).established_t2lm).t2lm).direction = (((4 as i32)) as u32);
    qdf_mem_zero((((((&raw mut (*(t2lm_ctx)).upcoming_t2lm)) as *mut wlan_mlo_t2lm_ie)) as *mut core::ffi::c_void), (((56u64)) as u32));
    (((*(t2lm_ctx)).upcoming_t2lm).t2lm).direction = (((4 as i32)) as u32);
    wlan_t2lm_clear_peer_negotiation(peer);
    wlan_t2lm_clear_ongoing_negotiation(peer);
    wlan_mlo_t2lm_timer_stop(vdev);
    wlan_objmgr_peer_release_ref(peer, (((90 as i32)) as u32));
}

// source line 775
unsafe extern "C" fn wlan_is_ml_link_disabled(mut link_id_bitmap: u32, mut ml_link_id: u8) -> bool {
    let mut link: u8 = 0 as u8;
    if (!((link_id_bitmap) != 0)) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Link id bitmap is 0\0".as_ptr()) as *const u8), ((b"wlan_is_ml_link_disabled\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    {
        link = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = link; let __nv = (__old).wrapping_add(1); link = __nv; __old }; }
            if !(((((link) as i32)) < ((16 as i32)))) { break '__kf_loop_1; }
            if ((((((link) as i32)) == (((ml_link_id) as i32)))) && ((((((link_id_bitmap) as u64)) & ((((1 as u64)) << ((((link) as i32)) as u32))))) != 0)) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 796
unsafe extern "C" fn wlan_t2lm_set_link_mapping_of_tids(mut link_id: u8, mut t2lm_info: *mut wlan_t2lm_info, mut set: bool) {
    let mut tid_num: u8 = 0 as u8;
    if ((((link_id) as i32)) >= ((16 as i32))) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Max 16 t2lm links are supported\0".as_ptr()) as *const u8), ((b"wlan_t2lm_set_link_mapping_of_tids\0".as_ptr()) as *const u8));
        return;
    }
    {
        tid_num = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = tid_num; let __nv = (__old).wrapping_add(1); tid_num = __nv; __old }; }
            if !(((((tid_num) as i32)) < ((8 as i32)))) { break '__kf_loop_1; }
            if set {
                { let __lp = ((((((&raw mut (*(t2lm_info)).ieee_link_map_tid)) as *mut u16)).wrapping_offset((tid_num) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << ((((link_id) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
            } else {
                { let __lp = ((((((&raw mut (*(t2lm_info)).ieee_link_map_tid)) as *mut u16)).wrapping_offset((tid_num) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((((1 as u64)) << ((((link_id) as i32)) as u32))))) as u16))); *__lp = __nv; __nv };
            }
        }
    }
}

// source line 817
unsafe extern "C" fn wlan_ttlm_populate_link_disable_in_sm(mut vdev: *mut wlan_objmgr_vdev, mut peer: *mut wlan_objmgr_peer, mut t2lm_neg: *mut wlan_t2lm_onging_negotiation_info) -> u32 {
    let mut ml_peer: *mut wlan_mlo_peer_context = (*(peer)).mlo_peer_ctx;
    if (!(!(ml_peer).is_null())) {
        return (((16 as i32)) as u32);
    }
    return ttlm_sm_deliver_event(ml_peer, (((7 as i32)) as u32), (((172u64)) as u16), ((t2lm_neg) as *mut core::ffi::c_void));
}

// source line 846
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_populate_link_disable_t2lm_frame(mut vdev: *mut wlan_objmgr_vdev, mut params: *mut mlo_link_disable_request_evt_params) -> u32 {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut t2lm_policy: *mut wlan_mlo_peer_t2lm_policy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_t2lm_policy);
    let mut t2lm_neg: wlan_t2lm_onging_negotiation_info = { let mut __init: wlan_t2lm_onging_negotiation_info = core::mem::zeroed();
__init.category = (0 as u32);
__init };
    let mut dir: u8 = (((2 as i32)) as u8);
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut link_info_iter: u8 = 0 as u8;
    let mut i: u8 = (0 as u8);
    let mut status: u32 = 0 as u32;
    let mut link_id: u8 = 0 as u8;
    peer = wlan_objmgr_vdev_try_get_bsspeer(vdev, (((90 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer is null\0".as_ptr()) as *const u8), ((b"wlan_populate_link_disable_t2lm_frame\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(!((*(vdev)).mlo_dev_ctx).is_null())) {
        return (((29 as i32)) as u32);
    }
    t2lm_policy = (((&raw mut (*((*(peer)).mlo_peer_ctx)).t2lm_policy)) as *mut wlan_mlo_peer_t2lm_policy);
    t2lm_neg = (*(t2lm_policy)).ongoing_tid_to_link_mapping;
    (t2lm_neg).category = (((1 as i32)) as u32);
    (t2lm_neg).dialog_token = t2lm_gen_dialog_token(t2lm_policy);
    qdf_mem_zero((((((&raw mut (t2lm_neg).t2lm_info)) as *mut [wlan_t2lm_info; 3])) as *mut core::ffi::c_void), (((156 as u64)) as u32));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            ((*((((&raw mut (t2lm_neg).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset((i) as isize))).direction = (((4 as i32)) as u32);
        }
    }
    ((*((((&raw mut (t2lm_neg).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset((dir) as isize))).default_link_mapping = ((0 as i32)) != 0;
    ((*((((&raw mut (t2lm_neg).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset((dir) as isize))).direction = (((2 as i32)) as u32);
    ((*((((&raw mut (t2lm_neg).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset((dir) as isize))).mapping_switch_time_present = ((0 as i32)) != 0;
    ((*((((&raw mut (t2lm_neg).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset((dir) as isize))).expected_duration_present = ((0 as i32)) != 0;
    ((*((((&raw mut (t2lm_neg).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset((dir) as isize))).link_mapping_size = ((1 as i32)) != 0;
    __qdf_trace_noop((((153 as i32)) as u32), ((b"dir %d\0".as_ptr()) as *const u8), ((*((((&raw mut (t2lm_neg).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset((dir) as isize))).direction);
    link_info = mlo_mgr_get_ap_link(vdev);
    {
        link_info_iter = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = link_info_iter; let __nv = (__old).wrapping_add(1); link_info_iter = __nv; __old }; }
            if !(((((link_info_iter) as i32)) < ((3 as i32)))) { break '__kf_loop_2; }
            if (!(!(link_info).is_null())) {
                continue '__kf_loop_2;
            }
            link_id = (*(link_info)).link_id;
            if wlan_is_ml_link_disabled((*(params)).link_id_bitmap, link_id) {
                wlan_t2lm_set_link_mapping_of_tids(link_id, (((((((&raw mut (t2lm_neg).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset((dir) as isize))) as *mut wlan_t2lm_info), ((0 as i32)) != 0);
                __qdf_trace_noop((((153 as i32)) as u32), ((b"Disabled link id %d\0".as_ptr()) as *const u8), ((link_id) as i32));
            } else {
                wlan_t2lm_set_link_mapping_of_tids(link_id, (((((((&raw mut (t2lm_neg).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset((dir) as isize))) as *mut wlan_t2lm_info), ((1 as i32)) != 0);
                __qdf_trace_noop((((153 as i32)) as u32), ((b"Enabled link id %d\0".as_ptr()) as *const u8), ((link_id) as i32));
            }
            { let __old = link_info; let __nv = (__old).wrapping_offset(1); link_info = __nv; __old };
        }
    }
    status = wlan_ttlm_populate_link_disable_in_sm(vdev, peer, (((&raw mut (t2lm_neg))) as *mut wlan_t2lm_onging_negotiation_info));
    wlan_objmgr_peer_release_ref(peer, (((90 as i32)) as u32));
    return status;
}

// source line 918
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_t2lm_deliver_event(mut vdev: *mut wlan_objmgr_vdev, mut peer: *mut wlan_objmgr_peer, mut event: u32, mut event_data: *mut core::ffi::c_void, mut frame_len: u32, mut dialog_token: *mut u8) -> u32 {
    return t2lm_deliver_event(vdev, peer, event, event_data, frame_len, dialog_token);
}

// source line 930
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_t2lm_init_default_mapping(mut t2lm_ctx: *mut wlan_t2lm_context) -> u32 {
    if (!(!(t2lm_ctx).is_null())) {
        return (((29 as i32)) as u32);
    }
    qdf_mem_zero((((((&raw mut (*(t2lm_ctx)).established_t2lm)) as *mut wlan_mlo_t2lm_ie)) as *mut core::ffi::c_void), (((56u64)) as u32));
    qdf_mem_zero((((((&raw mut (*(t2lm_ctx)).upcoming_t2lm)) as *mut wlan_mlo_t2lm_ie)) as *mut core::ffi::c_void), (((56u64)) as u32));
    (*(t2lm_ctx)).mst_start_tsf = (0 as u64);
    (*(t2lm_ctx)).mst_end_tsf = (0 as u64);
    (((*(t2lm_ctx)).established_t2lm).t2lm).default_link_mapping = ((1 as i32)) != 0;
    (((*(t2lm_ctx)).established_t2lm).t2lm).direction = (((2 as i32)) as u32);
    (((*(t2lm_ctx)).established_t2lm).t2lm).link_mapping_size = ((0 as i32)) != 0;
    return (0 as u32);
}

// source line 949
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_update_t2lm_mapping(mut vdev: *mut wlan_objmgr_vdev, mut rx_t2lm: *mut wlan_t2lm_context, mut tsf: u64) -> u32 {
    let mut t2lm_ctx: *mut wlan_t2lm_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_t2lm_context);
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut mst_start_tsf: u64 = 0 as u64;
    let mut mst_end_tsf: u64 = 0 as u64;
    let mut rx_bcn_tsf_exp_dur: u64 = 0 as u64;
    let mut mst_end_tsf_low: u64 = 0 as u64;
    let mut mst_end_tsf_high: u64 = 0 as u64;
    let mut mst: u16 = 0 as u16;
    let mut exp_dur: u32 = 0 as u32;
    if (!(!(vdev).is_null())) {
        return (((29 as i32)) as u32);
    }
    mlo_dev_ctx = wlan_vdev_get_mlo_dev_ctx(vdev);
    if (!(!(mlo_dev_ctx).is_null())) {
        return (((29 as i32)) as u32);
    }
    t2lm_ctx = (((&raw mut (*(mlo_dev_ctx)).t2lm_ctx)) as *mut wlan_t2lm_context);
    if (((((((*(rx_t2lm)).upcoming_t2lm).t2lm).direction) == ((((4 as i32)) as u32)))) && ((((((*(rx_t2lm)).established_t2lm).t2lm).direction) == ((((4 as i32)) as u32))))) {
        if (!((((*(t2lm_ctx)).established_t2lm).t2lm).default_link_mapping)) {
            wlan_t2lm_init_default_mapping(t2lm_ctx);
            __qdf_trace_noop((((153 as i32)) as u32), ((b"initialize to default T2LM mapping\0".as_ptr()) as *const u8));
            wlan_mlo_dev_t2lm_notify_link_update(vdev, (((&raw mut ((*(t2lm_ctx)).established_t2lm).t2lm)) as *mut wlan_t2lm_info));
        }
        return (0 as u32);
    }
    if ((((((((((*(rx_t2lm)).established_t2lm).t2lm).expected_duration) != 0) && ((!((((*(rx_t2lm)).established_t2lm).t2lm).mapping_switch_time_present))))) && (((((*(rx_t2lm)).upcoming_t2lm).t2lm).expected_duration) != 0))) && (((((((*(rx_t2lm)).upcoming_t2lm).t2lm).mapping_switch_time_present) as i32)) != 0)) {
        if (!((qdf_mem_cmp((((((&raw mut (((*(t2lm_ctx)).established_t2lm).t2lm).ieee_link_map_tid)) as *mut u16)) as *const core::ffi::c_void), (((((&raw mut (((*(rx_t2lm)).established_t2lm).t2lm).ieee_link_map_tid)) as *mut u16)) as *const core::ffi::c_void), (16 as u64))) != 0)) {
            __qdf_trace_noop((((153 as i32)) as u32), ((b"T2LM mapping is already configured\0".as_ptr()) as *const u8));
            return (((6 as i32)) as u32);
        }
        qdf_mem_copy((((((&raw mut ((*(t2lm_ctx)).established_t2lm).t2lm)) as *mut wlan_t2lm_info)) as *mut core::ffi::c_void), (((((&raw mut ((*(rx_t2lm)).established_t2lm).t2lm)) as *mut wlan_t2lm_info)) as *const core::ffi::c_void), (((52u64)) as u32));
        (((*(t2lm_ctx)).established_t2lm).t2lm).expected_duration = (0 as u32);
        (((*(t2lm_ctx)).established_t2lm).t2lm).expected_duration_present = ((0 as i32)) != 0;
        (((*(t2lm_ctx)).established_t2lm).t2lm).mapping_switch_time = (0 as u16);
        (((*(t2lm_ctx)).established_t2lm).t2lm).mapping_switch_time_present = ((0 as i32)) != 0;
        wlan_mlo_dev_t2lm_notify_link_update(vdev, (((&raw mut ((*(t2lm_ctx)).established_t2lm).t2lm)) as *mut wlan_t2lm_info));
        wlan_clear_peer_level_tid_to_link_mapping(vdev);
        __qdf_trace_noop((((153 as i32)) as u32), ((b"Update T2LM established mapping to FW\0".as_ptr()) as *const u8));
        wlan_send_tid_to_link_mapping(vdev, (((&raw mut ((*(t2lm_ctx)).established_t2lm).t2lm)) as *mut wlan_t2lm_info));
        if (!((qdf_mem_cmp((((((&raw mut (((*(t2lm_ctx)).upcoming_t2lm).t2lm).ieee_link_map_tid)) as *mut u16)) as *const core::ffi::c_void), (((((&raw mut (((*(rx_t2lm)).upcoming_t2lm).t2lm).ieee_link_map_tid)) as *mut u16)) as *const core::ffi::c_void), (16 as u64))) != 0)) {
            __qdf_trace_noop((((153 as i32)) as u32), ((b"Ongoing mapping is already established\0".as_ptr()) as *const u8));
            return (((6 as i32)) as u32);
        }
        qdf_mem_copy((((((&raw mut ((*(t2lm_ctx)).upcoming_t2lm).t2lm)) as *mut wlan_t2lm_info)) as *mut core::ffi::c_void), (((((&raw mut ((*(rx_t2lm)).upcoming_t2lm).t2lm)) as *mut wlan_t2lm_info)) as *const core::ffi::c_void), (((52u64)) as u32));
        __qdf_trace_noop((((153 as i32)) as u32), ((b"Update T2LM upcoming mapping to FW\0".as_ptr()) as *const u8));
        wlan_send_tid_to_link_mapping(vdev, (((&raw mut ((*(t2lm_ctx)).upcoming_t2lm).t2lm)) as *mut wlan_t2lm_info));
    }
    if ((((((((*(t2lm_ctx)).established_t2lm).t2lm).expected_duration_present) as i32)) != 0) && (((((((*(rx_t2lm)).established_t2lm).t2lm).expected_duration_present) as i32)) != 0)) {
        if (!((qdf_mem_cmp((((((&raw mut (((*(t2lm_ctx)).established_t2lm).t2lm).ieee_link_map_tid)) as *mut u16)) as *const core::ffi::c_void), (((((&raw mut (((*(rx_t2lm)).established_t2lm).t2lm).ieee_link_map_tid)) as *mut u16)) as *const core::ffi::c_void), (16 as u64))) != 0)) {
            if (!(((*(t2lm_ctx)).mst_start_tsf) != 0)) {
                (*(t2lm_ctx)).mst_end_tsf = ((tsf).wrapping_add((((((((*(rx_t2lm)).established_t2lm).t2lm).expected_duration) << (((10 as i32)) as u32))) as u64)));
                (*(t2lm_ctx)).mst_start_tsf = tsf;
            }
            rx_bcn_tsf_exp_dur = ((tsf).wrapping_add((((((((*(rx_t2lm)).established_t2lm).t2lm).expected_duration) << (((10 as i32)) as u32))) as u64)));
            mst_end_tsf_low = (((*(t2lm_ctx)).mst_end_tsf).wrapping_sub((((204800 as i32)) as u64)));
            mst_end_tsf_high = (((*(t2lm_ctx)).mst_end_tsf).wrapping_add((((204800 as i32)) as u64)));
            if ((((((*(t2lm_ctx)).mst_end_tsf) != 0) && (((rx_bcn_tsf_exp_dur) < (mst_end_tsf_low))))) && (((rx_bcn_tsf_exp_dur) > (mst_end_tsf_high)))) {
                (((*(t2lm_ctx)).established_t2lm).t2lm).expected_duration = (((*(rx_t2lm)).established_t2lm).t2lm).expected_duration;
                wlan_send_tid_to_link_mapping(vdev, (((&raw mut ((*(t2lm_ctx)).established_t2lm).t2lm)) as *mut wlan_t2lm_info));
            } else {
                __qdf_trace_noop((((153 as i32)) as u32), ((b"T2LM exp duration in range\0".as_ptr()) as *const u8));
            }
        }
    } else {
        if ((((((((*(rx_t2lm)).established_t2lm).t2lm).expected_duration_present) as i32)) != 0) && ((!((((*(rx_t2lm)).established_t2lm).t2lm).mapping_switch_time_present)))) {
            if (!((qdf_mem_cmp((((((&raw mut (((*(t2lm_ctx)).established_t2lm).t2lm).ieee_link_map_tid)) as *mut u16)) as *const core::ffi::c_void), (((((&raw mut (((*(rx_t2lm)).established_t2lm).t2lm).ieee_link_map_tid)) as *mut u16)) as *const core::ffi::c_void), (16 as u64))) != 0)) {
                __qdf_trace_noop((((153 as i32)) as u32), ((b"T2LM mapping is already configured\0".as_ptr()) as *const u8));
                return (((6 as i32)) as u32);
            }
            mst_start_tsf = tsf;
            (*(t2lm_ctx)).mst_start_tsf = mst_start_tsf;
            mst_end_tsf = ((mst_start_tsf).wrapping_add((((((((*(rx_t2lm)).established_t2lm).t2lm).expected_duration) << (((10 as i32)) as u32))) as u64)));
            (*(t2lm_ctx)).mst_end_tsf = mst_end_tsf;
            qdf_mem_copy((((((&raw mut ((*(t2lm_ctx)).established_t2lm).t2lm)) as *mut wlan_t2lm_info)) as *mut core::ffi::c_void), (((((&raw mut ((*(rx_t2lm)).established_t2lm).t2lm)) as *mut wlan_t2lm_info)) as *const core::ffi::c_void), (((52u64)) as u32));
            wlan_mlo_dev_t2lm_notify_link_update(vdev, (((&raw mut ((*(t2lm_ctx)).established_t2lm).t2lm)) as *mut wlan_t2lm_info));
            wlan_clear_peer_level_tid_to_link_mapping(vdev);
            __qdf_trace_noop((((153 as i32)) as u32), ((b"MST expired, update established T2LM mapping to FW\0".as_ptr()) as *const u8));
            wlan_send_tid_to_link_mapping(vdev, (((&raw mut ((*(t2lm_ctx)).established_t2lm).t2lm)) as *mut wlan_t2lm_info));
        }
    }
    if (((*(rx_t2lm)).upcoming_t2lm).t2lm).mapping_switch_time_present {
        if (!((qdf_mem_cmp((((((&raw mut (((*(t2lm_ctx)).upcoming_t2lm).t2lm).ieee_link_map_tid)) as *mut u16)) as *const core::ffi::c_void), (((((&raw mut (((*(rx_t2lm)).upcoming_t2lm).t2lm).ieee_link_map_tid)) as *mut u16)) as *const core::ffi::c_void), (16 as u64))) != 0)) {
            __qdf_trace_noop((((153 as i32)) as u32), ((b"Ongoing mapping is already established\0".as_ptr()) as *const u8));
            return (((6 as i32)) as u32);
        }
        mst = (((*(rx_t2lm)).upcoming_t2lm).t2lm).mapping_switch_time;
        exp_dur = (((*(rx_t2lm)).upcoming_t2lm).t2lm).expected_duration;
        if (mst) != 0 {
            mst_start_tsf = ((((tsf) & ((((!((67107840 as i32)))) as u64)))) | (((((((mst) as i32)) << (((10 as i32)) as u32))) as u64)));
            mst_end_tsf = ((mst_start_tsf).wrapping_add(((exp_dur) as u64)));
            (*(t2lm_ctx)).mst_start_tsf = mst_start_tsf;
            (*(t2lm_ctx)).mst_end_tsf = mst_end_tsf;
        }
        qdf_mem_copy((((((&raw mut ((*(t2lm_ctx)).upcoming_t2lm).t2lm)) as *mut wlan_t2lm_info)) as *mut core::ffi::c_void), (((((&raw mut ((*(rx_t2lm)).upcoming_t2lm).t2lm)) as *mut wlan_t2lm_info)) as *const core::ffi::c_void), (((52u64)) as u32));
        __qdf_trace_noop((((153 as i32)) as u32), ((b"Update T2LM upcoming mapping to FW\0".as_ptr()) as *const u8));
        wlan_send_tid_to_link_mapping(vdev, (((&raw mut ((*(t2lm_ctx)).upcoming_t2lm).t2lm)) as *mut wlan_t2lm_info));
    } else {
        if (((((((*(t2lm_ctx)).established_t2lm).t2lm).direction) == ((((4 as i32)) as u32)))) && ((((((*(t2lm_ctx)).upcoming_t2lm).t2lm).direction) != ((((4 as i32)) as u32))))) {
            __qdf_trace_noop((((153 as i32)) as u32), ((b"Copy upcoming T2LM mapping to expected T2LM\0".as_ptr()) as *const u8));
            qdf_mem_copy((((((&raw mut (*(t2lm_ctx)).established_t2lm)) as *mut wlan_mlo_t2lm_ie)) as *mut core::ffi::c_void), (((((&raw mut (*(t2lm_ctx)).upcoming_t2lm)) as *mut wlan_mlo_t2lm_ie)) as *const core::ffi::c_void), (((56u64)) as u32));
        }
        qdf_mem_zero((((((&raw mut (*(t2lm_ctx)).upcoming_t2lm)) as *mut wlan_mlo_t2lm_ie)) as *mut core::ffi::c_void), (((56u64)) as u32));
        (((*(t2lm_ctx)).upcoming_t2lm).t2lm).direction = (((4 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 1137
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_set_ttlm_mapping(mut vdev: *mut wlan_objmgr_vdev, mut t2lm: *mut wlan_t2lm_info) -> u32 {
    let mut bss_peer: *mut wlan_objmgr_peer = wlan_vdev_get_bsspeer(vdev);
    if (((!(!(bss_peer).is_null()))) || ((!(!((*(bss_peer)).mlo_peer_ctx).is_null())))) {
        return (((4 as i32)) as u32);
    }
    return ttlm_sm_deliver_event((*(bss_peer)).mlo_peer_ctx, (0 as u32), (((52u64)) as u16), ((t2lm) as *mut core::ffi::c_void));
}

