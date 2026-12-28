// ===========================================================================
// LAYER 1: Module Core Logic — wlan_twt_common
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/twt/core/src/wlan_twt_common.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 29
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_tgt_caps_get_responder(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut twt_psoc: *mut twt_psoc_priv_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((44 as i32)) as u32))) as *mut twt_psoc_priv_obj);
    if (!(!(twt_psoc).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null twt psoc priv obj\0".as_ptr()) as *const u8), ((b"wlan_twt_tgt_caps_get_responder\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(val)) = ((*(twt_psoc)).twt_caps).twt_responder;
    return (0 as u32);
}

// source line 45
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_tgt_caps_get_nudge_enabled(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut twt_psoc: *mut twt_psoc_priv_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((44 as i32)) as u32))) as *mut twt_psoc_priv_obj);
    if (!(!(twt_psoc).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null twt psoc priv obj\0".as_ptr()) as *const u8), ((b"wlan_twt_tgt_caps_get_nudge_enabled\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(val)) = ((*(twt_psoc)).twt_caps).twt_nudge_enabled;
    return (0 as u32);
}

// source line 62
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_tgt_caps_get_all_twt_enabled(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut twt_psoc: *mut twt_psoc_priv_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((44 as i32)) as u32))) as *mut twt_psoc_priv_obj);
    if (!(!(twt_psoc).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null twt psoc priv obj\0".as_ptr()) as *const u8), ((b"wlan_twt_tgt_caps_get_all_twt_enabled\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(val)) = ((*(twt_psoc)).twt_caps).all_twt_enabled;
    return (0 as u32);
}

// source line 79
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_tgt_caps_get_stats_enabled(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut twt_psoc: *mut twt_psoc_priv_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((44 as i32)) as u32))) as *mut twt_psoc_priv_obj);
    if (!(!(twt_psoc).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null twt psoc priv obj\0".as_ptr()) as *const u8), ((b"wlan_twt_tgt_caps_get_stats_enabled\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(val)) = ((*(twt_psoc)).twt_caps).twt_stats_enabled;
    return (0 as u32);
}

// source line 95
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_check_all_twt_support(mut psoc: *mut wlan_objmgr_psoc, mut dialog_id: u32) -> u32 {
    let mut is_all_twt_enabled: bool = ((0 as i32)) != 0;
    let mut status: u32 = 0 as u32;
    if ((dialog_id) != ((((255 as i32)) as u32))) {
        return (0 as u32);
    }
    status = wlan_twt_tgt_caps_get_all_twt_enabled(psoc, (((&raw mut (is_all_twt_enabled))) as *mut bool));
    if (((0 as u32)) != (status)) {
        return (((4 as i32)) as u32);
    }
    if (!(is_all_twt_enabled)) {
        return (((11 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 117
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_tgt_caps_get_ack_supported(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut twt_psoc: *mut twt_psoc_priv_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((44 as i32)) as u32))) as *mut twt_psoc_priv_obj);
    if (!(!(twt_psoc).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null twt psoc priv obj\0".as_ptr()) as *const u8), ((b"wlan_twt_tgt_caps_get_ack_supported\0".as_ptr()) as *const u8));
        (*(val)) = ((0 as i32)) != 0;
        return (((16 as i32)) as u32);
    }
    (*(val)) = ((*(twt_psoc)).twt_caps).twt_ack_supported;
    return (0 as u32);
}

// source line 135
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_tgt_caps_get_restricted_support(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut twt_psoc: *mut twt_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_psoc_priv_obj);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"wlan_twt_tgt_caps_get_restricted_support\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    twt_psoc = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((44 as i32)) as u32))) as *mut twt_psoc_priv_obj);
    if (!(!(twt_psoc).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null twt psoc priv obj\0".as_ptr()) as *const u8), ((b"wlan_twt_tgt_caps_get_restricted_support\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(val)) = ((*(twt_psoc)).twt_caps).restricted_twt_support;
    return (0 as u32);
}

// source line 157
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_requestor_disable(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut twt_disable_param, mut context: *mut core::ffi::c_void) -> u32 {
    let mut twt_psoc: *mut twt_psoc_priv_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((44 as i32)) as u32))) as *mut twt_psoc_priv_obj);
    if (!(!(twt_psoc).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null twt psoc priv obj\0".as_ptr()) as *const u8), ((b"wlan_twt_requestor_disable\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ((*(twt_psoc)).disable_context).twt_role = (0 as u32);
    ((*(twt_psoc)).disable_context).context = context;
    (*(req)).twt_role = (0 as u32);
    __qdf_trace_noop((((150 as i32)) as u32), ((b"TWT req disable: pdev_id:%d role:%d ext:%d reason_code:%d\0".as_ptr()) as *const u8), (*(req)).pdev_id, (*(req)).twt_role, (((*(req)).ext_conf_present) as i32), (*(req)).dis_reason_code);
    return tgt_twt_disable_req_send(psoc, req);
}

// source line 183
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_responder_disable(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut twt_disable_param, mut context: *mut core::ffi::c_void) -> u32 {
    let mut twt_psoc: *mut twt_psoc_priv_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((44 as i32)) as u32))) as *mut twt_psoc_priv_obj);
    if (!(!(twt_psoc).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null twt psoc priv obj\0".as_ptr()) as *const u8), ((b"wlan_twt_responder_disable\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ((*(twt_psoc)).disable_context).twt_role = (((1 as i32)) as u32);
    ((*(twt_psoc)).disable_context).context = context;
    (*(req)).twt_role = (((1 as i32)) as u32);
    __qdf_trace_noop((((150 as i32)) as u32), ((b"TWT res disable: pdev_id:%d role:%d ext:%d reason_code:%d\0".as_ptr()) as *const u8), (*(req)).pdev_id, (*(req)).twt_role, (((*(req)).ext_conf_present) as i32), (*(req)).dis_reason_code);
    return tgt_twt_disable_req_send(psoc, req);
}

// source line 209
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_requestor_enable(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut twt_enable_param, mut context: *mut core::ffi::c_void) -> u32 {
    let mut twt_psoc: *mut twt_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_psoc_priv_obj);
    let mut requestor_en: bool = ((0 as i32)) != 0;
    let mut twt_bcast_requestor: bool = ((0 as i32)) != 0;
    let mut rtwt_requestor: bool = ((0 as i32)) != 0;
    let mut restricted_support: bool = ((0 as i32)) != 0;
    twt_psoc = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((44 as i32)) as u32))) as *mut twt_psoc_priv_obj);
    if (!(!(twt_psoc).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null twt psoc priv obj\0".as_ptr()) as *const u8), ((b"wlan_twt_requestor_enable\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    wlan_twt_cfg_get_requestor(psoc, (((&raw mut (requestor_en))) as *mut bool));
    if (!(requestor_en)) {
        qdf_trace_msg((((150 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: twt requestor ini is not enabled\0".as_ptr()) as *const u8), ((b"wlan_twt_requestor_enable\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ((*(twt_psoc)).enable_context).twt_role = (0 as u32);
    ((*(twt_psoc)).enable_context).context = context;
    wlan_twt_cfg_get_congestion_timeout(psoc, (((&raw mut (*(req)).sta_cong_timer_ms)) as *mut u32));
    wlan_twt_cfg_get_bcast_requestor(psoc, (((&raw mut (twt_bcast_requestor))) as *mut bool));
    twt_enable_param::__bf_set_b_twt_enable(((req) as *mut twt_enable_param), ((twt_bcast_requestor) as u32));
    (*(req)).twt_role = (0 as u32);
    if twt_bcast_requestor {
        (*(req)).twt_oper = (((1 as i32)) as u32);
    } else {
        (*(req)).twt_oper = (0 as u32);
    }
    wlan_twt_cfg_get_rtwt_requestor(psoc, (((&raw mut (rtwt_requestor))) as *mut bool));
    wlan_twt_tgt_caps_get_restricted_support(psoc, (((&raw mut (restricted_support))) as *mut bool));
    (*(req)).r_twt_enable = ((if ((((restricted_support) as i32)) < (((rtwt_requestor) as i32))) { ((restricted_support) as i32) } else { ((rtwt_requestor) as i32) })) != 0;
    __qdf_trace_noop((((150 as i32)) as u32), ((b"TWT req enable: pdev_id:%d cong:%d bcast:%d rtwt:%d\0".as_ptr()) as *const u8), (*(req)).pdev_id, (*(req)).sta_cong_timer_ms, ((twt_enable_param::__bf_get_b_twt_enable(((req) as *const twt_enable_param))) as i32), (((*(req)).r_twt_enable) as i32));
    __qdf_trace_noop((((150 as i32)) as u32), ((b"TWT req enable: role:%d ext:%d oper:%d\0".as_ptr()) as *const u8), (*(req)).twt_role, (((*(req)).ext_conf_present) as i32), (*(req)).twt_oper);
    return tgt_twt_enable_req_send(psoc, req);
}

// source line 257
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_responder_enable(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut twt_enable_param, mut context: *mut core::ffi::c_void) -> u32 {
    let mut twt_psoc: *mut twt_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_psoc_priv_obj);
    let mut responder_en: bool = ((0 as i32)) != 0;
    let mut twt_bcast_responder: bool = ((0 as i32)) != 0;
    twt_psoc = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((44 as i32)) as u32))) as *mut twt_psoc_priv_obj);
    if (!(!(twt_psoc).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null twt psoc priv obj\0".as_ptr()) as *const u8), ((b"wlan_twt_responder_enable\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    wlan_twt_cfg_get_responder(psoc, (((&raw mut (responder_en))) as *mut bool));
    if (!(responder_en)) {
        qdf_trace_msg((((150 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: twt responder ini is not enabled\0".as_ptr()) as *const u8), ((b"wlan_twt_responder_enable\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ((*(twt_psoc)).enable_context).twt_role = (((1 as i32)) as u32);
    ((*(twt_psoc)).enable_context).context = context;
    wlan_twt_cfg_get_bcast_responder(psoc, (((&raw mut (twt_bcast_responder))) as *mut bool));
    twt_enable_param::__bf_set_b_twt_enable(((req) as *mut twt_enable_param), ((twt_bcast_responder) as u32));
    (*(req)).twt_role = (((1 as i32)) as u32);
    if twt_bcast_responder {
        (*(req)).twt_oper = (((1 as i32)) as u32);
    } else {
        (*(req)).twt_oper = (0 as u32);
    }
    __qdf_trace_noop((((150 as i32)) as u32), ((b"TWT res enable: pdev_id:%d bcast:%d\0".as_ptr()) as *const u8), (*(req)).pdev_id, ((twt_enable_param::__bf_get_b_twt_enable(((req) as *const twt_enable_param))) as i32));
    __qdf_trace_noop((((150 as i32)) as u32), ((b"TWT res enable: role:%d ext:%d oper:%d\0".as_ptr()) as *const u8), (*(req)).twt_role, (((*(req)).ext_conf_present) as i32), (*(req)).twt_oper);
    return tgt_twt_enable_req_send(psoc, req);
}

// source line 297
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_set_peer_capabilities(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut qdf_mac_addr, mut peer_cap: u8) -> u32 {
    let mut peer_priv: *mut twt_peer_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_peer_priv_obj);
    let mut peer: *mut wlan_objmgr_peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut (*(peer_mac)).bytes)) as *mut u8), (((94 as i32)) as u32));
    if (!(!(peer).is_null())) {
        __qdf_trace_noop((((150 as i32)) as u32), ((b"Peer object not found %pM\0".as_ptr()) as *const u8), (((&raw mut (*(peer_mac)).bytes)) as *mut u8));
        return (((16 as i32)) as u32);
    }
    peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (((44 as i32)) as u32))) as *mut twt_peer_priv_obj);
    if (!(!(peer_priv).is_null())) {
        wlan_objmgr_peer_release_ref(peer, (((94 as i32)) as u32));
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer twt component object is NULL\0".as_ptr()) as *const u8), ((b"wlan_twt_set_peer_capabilities\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    twt_lock_acquire((((&raw mut (*(peer_priv)).twt_peer_lock)) as *mut qdf_lock_s));
    (*(peer_priv)).peer_capability = peer_cap;
    twt_lock_release((((&raw mut (*(peer_priv)).twt_peer_lock)) as *mut qdf_lock_s));
    __qdf_trace_noop((((150 as i32)) as u32), ((b"set peer cap: 0x%x\0".as_ptr()) as *const u8), ((peer_cap) as i32));
    wlan_objmgr_peer_release_ref(peer, (((94 as i32)) as u32));
    return (0 as u32);
}

// source line 330
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_get_peer_capabilities(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut qdf_mac_addr, mut peer_cap: *mut u8) -> u32 {
    let mut peer_priv: *mut twt_peer_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_peer_priv_obj);
    let mut peer: *mut wlan_objmgr_peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut (*(peer_mac)).bytes)) as *mut u8), (((94 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer object not found %pM\0".as_ptr()) as *const u8), ((b"wlan_twt_get_peer_capabilities\0".as_ptr()) as *const u8), (((&raw mut (*(peer_mac)).bytes)) as *mut u8));
        (*(peer_cap)) = (0 as u8);
        return (((16 as i32)) as u32);
    }
    peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (((44 as i32)) as u32))) as *mut twt_peer_priv_obj);
    if (!(!(peer_priv).is_null())) {
        wlan_objmgr_peer_release_ref(peer, (((94 as i32)) as u32));
        (*(peer_cap)) = (0 as u8);
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer twt component object is NULL\0".as_ptr()) as *const u8), ((b"wlan_twt_get_peer_capabilities\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    twt_lock_acquire((((&raw mut (*(peer_priv)).twt_peer_lock)) as *mut qdf_lock_s));
    (*(peer_cap)) = (*(peer_priv)).peer_capability;
    twt_lock_release((((&raw mut (*(peer_priv)).twt_peer_lock)) as *mut qdf_lock_s));
    __qdf_trace_noop((((150 as i32)) as u32), ((b"get peer cap: 0x%x\0".as_ptr()) as *const u8), (((*(peer_cap))) as i32));
    wlan_objmgr_peer_release_ref(peer, (((94 as i32)) as u32));
    return (0 as u32);
}

// source line 365
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_enable_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut twt_enable_complete_event_param) -> u32 {
    let mut twt_psoc: *mut twt_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_psoc_priv_obj);
    let mut twt_context: *mut twt_en_dis_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_en_dis_context);
    twt_psoc = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((44 as i32)) as u32))) as *mut twt_psoc_priv_obj);
    if (!(!(twt_psoc).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null twt psoc priv obj\0".as_ptr()) as *const u8), ((b"wlan_twt_enable_event_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    twt_context = (((&raw mut (*(twt_psoc)).enable_context)) as *mut twt_en_dis_context);
    __qdf_trace_noop((((150 as i32)) as u32), ((b"pdev_id:%d status:%d twt_role:%d\0".as_ptr()) as *const u8), (*(event)).pdev_id, (*(event)).status, (*(twt_context)).twt_role);
    match (((*(event)).status) as i128) {
        0 | 1 => '__kf_sw_1: {
            if (((*(twt_context)).twt_role) == ((0 as u32))) {
                wlan_twt_cfg_set_requestor_flag(psoc, ((1 as i32)) != 0);
            } else {
                if (((*(twt_context)).twt_role) == ((((1 as i32)) as u32))) {
                    wlan_twt_cfg_set_responder_flag(psoc, ((1 as i32)) != 0);
                } else {
                    qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid role:%d\0".as_ptr()) as *const u8), ((b"wlan_twt_enable_event_handler\0".as_ptr()) as *const u8), (*(twt_context)).twt_role);
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: twt enable status:%d\0".as_ptr()) as *const u8), ((b"wlan_twt_enable_event_handler\0".as_ptr()) as *const u8), (*(event)).status);
            break '__kf_sw_1;
        },
    }
    return mlme_twt_osif_enable_complete_ind(psoc, event, (*(twt_context)).context);
}

// source line 404
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_disable_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut twt_disable_complete_event_param) -> u32 {
    let mut twt_psoc: *mut twt_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_psoc_priv_obj);
    let mut twt_context: *mut twt_en_dis_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_en_dis_context);
    twt_psoc = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((44 as i32)) as u32))) as *mut twt_psoc_priv_obj);
    if (!(!(twt_psoc).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null twt psoc priv obj\0".as_ptr()) as *const u8), ((b"wlan_twt_disable_event_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    twt_context = (((&raw mut (*(twt_psoc)).disable_context)) as *mut twt_en_dis_context);
    __qdf_trace_noop((((150 as i32)) as u32), ((b"pdev_id:%d status:%d twt_role:%d\0".as_ptr()) as *const u8), (*(event)).pdev_id, (*(event)).status, (*(twt_context)).twt_role);
    match (((*(event)).status) as i128) {
        0 => '__kf_sw_1: {
            if (((*(twt_context)).twt_role) == ((0 as u32))) {
                wlan_twt_cfg_set_requestor_flag(psoc, ((0 as i32)) != 0);
            } else {
                if (((*(twt_context)).twt_role) == ((((1 as i32)) as u32))) {
                    wlan_twt_cfg_set_responder_flag(psoc, ((0 as i32)) != 0);
                } else {
                    qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid role:%d\0".as_ptr()) as *const u8), ((b"wlan_twt_disable_event_handler\0".as_ptr()) as *const u8), (*(twt_context)).twt_role);
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: twt disable status:%d\0".as_ptr()) as *const u8), ((b"wlan_twt_disable_event_handler\0".as_ptr()) as *const u8), (*(event)).status);
            break '__kf_sw_1;
        },
    }
    return mlme_twt_osif_disable_complete_ind(psoc, event, (*(twt_context)).context);
}

// source line 442
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_tgt_caps_get_p2p_go_concurrency_support(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut twt_psoc: *mut twt_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_psoc_priv_obj);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"wlan_twt_tgt_caps_get_p2p_go_concurrency_support\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    twt_psoc = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((44 as i32)) as u32))) as *mut twt_psoc_priv_obj);
    if (!(!(twt_psoc).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: twt psoc priv obj is null\0".as_ptr()) as *const u8), ((b"wlan_twt_tgt_caps_get_p2p_go_concurrency_support\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(val)) = ((*(twt_psoc)).twt_caps).p2p_go_concurrency_support;
    return (0 as u32);
}

