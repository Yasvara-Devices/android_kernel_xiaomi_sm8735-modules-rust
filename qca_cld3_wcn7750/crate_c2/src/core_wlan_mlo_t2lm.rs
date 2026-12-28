// ===========================================================================
// LAYER 1: Module Core Logic — wlan_mlo_t2lm
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/src/wlan_mlo_t2lm.c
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
    #[unsafe(no_mangle)]
    pub static mut ttlm_sm_info: [wlan_sm_state_info; 10] = unsafe { { let mut __init: [wlan_sm_state_info; 10] = core::mem::zeroed();
__init[0].state = (0 as u8);
__init[0].parent_state = (((255 as i32)) as u8);
__init[0].initial_substate = (((255 as i32)) as u8);
__init[0].has_substates = (0 as u8);
__init[0].name = ((b"TTLM_INIT\0".as_ptr()) as *const u8);
__init[0].wlan_sm_entry = Some(ttlm_state_init_entry);
__init[0].wlan_sm_exit = Some(ttlm_state_init_exit);
__init[0].wlan_sm_event = Some(ttlm_state_init_event);
__init[1].state = (((1 as i32)) as u8);
__init[1].parent_state = (((255 as i32)) as u8);
__init[1].initial_substate = (((255 as i32)) as u8);
__init[1].has_substates = (((1 as i32)) as u8);
__init[1].name = ((b"TTLM_INPROGRESS\0".as_ptr()) as *const u8);
__init[1].wlan_sm_entry = Some(ttlm_state_inprogress_entry);
__init[1].wlan_sm_exit = Some(ttlm_state_inprogress_exit);
__init[1].wlan_sm_event = Some(ttlm_state_inprogress_event);
__init[2].state = (((2 as i32)) as u8);
__init[2].parent_state = (((255 as i32)) as u8);
__init[2].initial_substate = (((255 as i32)) as u8);
__init[2].has_substates = (0 as u8);
__init[2].name = ((b"TTLM_NEGOTIATED\0".as_ptr()) as *const u8);
__init[2].wlan_sm_entry = Some(ttlm_state_negotiated_entry);
__init[2].wlan_sm_exit = Some(ttlm_state_negotiated_exit);
__init[2].wlan_sm_event = Some(ttlm_state_negotiated_event);
__init[3].state = (((3 as i32)) as u8);
__init[3].parent_state = (((255 as i32)) as u8);
__init[3].initial_substate = (((255 as i32)) as u8);
__init[3].has_substates = (0 as u8);
__init[3].name = ((b"INVALID\0".as_ptr()) as *const u8);
__init[3].wlan_sm_entry = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void)>::None);
__init[3].wlan_sm_exit = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void)>::None);
__init[3].wlan_sm_event = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u16, u16, *mut core::ffi::c_void) -> bool>::None);
__init[4].state = (((4 as i32)) as u8);
__init[4].parent_state = (((1 as i32)) as u8);
__init[4].initial_substate = (((255 as i32)) as u8);
__init[4].has_substates = (0 as u8);
__init[4].name = ((b"ST-STA_INPROGRESS\0".as_ptr()) as *const u8);
__init[4].wlan_sm_entry = Some(ttlm_subst_sta_inprogress_entry);
__init[4].wlan_sm_exit = Some(ttlm_subst_sta_inprogress_exit);
__init[4].wlan_sm_event = Some(ttlm_subst_sta_inprogress_event);
__init[5].state = (((5 as i32)) as u8);
__init[5].parent_state = (((1 as i32)) as u8);
__init[5].initial_substate = (((255 as i32)) as u8);
__init[5].has_substates = (0 as u8);
__init[5].name = ((b"ST-AP_ACTION_INPROGRESS\0".as_ptr()) as *const u8);
__init[5].wlan_sm_entry = Some(ttlm_subst_ap_action_inprogress_entry);
__init[5].wlan_sm_exit = Some(ttlm_subst_ap_action_inprogress_exit);
__init[5].wlan_sm_event = Some(ttlm_subst_ap_action_inprogress_event);
__init[6].state = (((6 as i32)) as u8);
__init[6].parent_state = (((1 as i32)) as u8);
__init[6].initial_substate = (((255 as i32)) as u8);
__init[6].has_substates = (0 as u8);
__init[6].name = ((b"ST-AP_BEACON_INPROGRESS\0".as_ptr()) as *const u8);
__init[6].wlan_sm_entry = Some(ttlm_subst_ap_beacon_inprogress_entry);
__init[6].wlan_sm_exit = Some(ttlm_subst_ap_beacon_inprogress_exit);
__init[6].wlan_sm_event = Some(ttlm_subst_ap_beacon_inprogress_event);
__init[7].state = (((7 as i32)) as u8);
__init[7].parent_state = (((1 as i32)) as u8);
__init[7].initial_substate = (((255 as i32)) as u8);
__init[7].has_substates = (0 as u8);
__init[7].name = ((b"ST-AP_BTM_INPROGRESS\0".as_ptr()) as *const u8);
__init[7].wlan_sm_entry = Some(ttlm_subst_ap_btm_inprogress_entry);
__init[7].wlan_sm_exit = Some(ttlm_subst_ap_btm_inprogress_exit);
__init[7].wlan_sm_event = Some(ttlm_subst_ap_btm_inprogress_event);
__init[8].state = (((8 as i32)) as u8);
__init[8].parent_state = (((1 as i32)) as u8);
__init[8].initial_substate = (((255 as i32)) as u8);
__init[8].has_substates = (0 as u8);
__init[8].name = ((b"ST-TEARDOWN_INPROGRESS\0".as_ptr()) as *const u8);
__init[8].wlan_sm_entry = Some(ttlm_subst_teardown_inprogress_entry);
__init[8].wlan_sm_exit = Some(ttlm_subst_teardown_inprogress_exit);
__init[8].wlan_sm_event = Some(ttlm_subst_teardown_inprogress_event);
__init[9].state = (((9 as i32)) as u8);
__init[9].parent_state = (((255 as i32)) as u8);
__init[9].initial_substate = (((255 as i32)) as u8);
__init[9].has_substates = (0 as u8);
__init[9].name = ((b"INVALID\0".as_ptr()) as *const u8);
__init[9].wlan_sm_entry = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void)>::None);
__init[9].wlan_sm_exit = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void)>::None);
__init[9].wlan_sm_event = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u16, u16, *mut core::ffi::c_void) -> bool>::None);
__init } };
    pub static mut ttlm_sm_event_names: [*const u8; 13] = unsafe { { let mut __init: [*const u8; 13] = core::mem::zeroed();
__init[0] = ((b"EV_TX_ACTION_REQ\0".as_ptr()) as *const u8);
__init[1] = ((b"EV_TX_ACTION_REQ_START\0".as_ptr()) as *const u8);
__init[2] = ((b"EV_TX_ACTION_REQ_ACTIVE\0".as_ptr()) as *const u8);
__init[3] = ((b"EV_TX_ACTION_RSP\0".as_ptr()) as *const u8);
__init[4] = ((b"EV_RX_ACTION_REQ\0".as_ptr()) as *const u8);
__init[5] = ((b"EV_RX_ACTION_RSP\0".as_ptr()) as *const u8);
__init[6] = ((b"EV_BEACON\0".as_ptr()) as *const u8);
__init[7] = ((b"EV_BTM_LINK_DISABLE\0".as_ptr()) as *const u8);
__init[8] = ((b"EV_TX_TEARDOWN\0".as_ptr()) as *const u8);
__init[9] = ((b"EV_RX_TEARDOWN\0".as_ptr()) as *const u8);
__init[10] = ((b"EV_TIMEOUT\0".as_ptr()) as *const u8);
__init[11] = ((b"EV_TTLM_REQ_TIMEOUT\0".as_ptr()) as *const u8);
__init[12] = ((b"EV_MAX\0".as_ptr()) as *const u8);
__init } };
}
pub use __globals::ttlm_sm_info;
use __globals::ttlm_sm_event_names;

// source line 41
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ttlm_set_state(mut ml_peer: *mut wlan_mlo_peer_context, mut state: u32) {
    if ((state) < ((((3 as i32)) as u32))) {
        ((*(ml_peer)).ttlm_sm).ttlm_state = state;
    } else {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML peer %d state (%d) is invalid\0".as_ptr()) as *const u8), ((b"ttlm_set_state\0".as_ptr()) as *const u8), (*(ml_peer)).mlo_peer_id, state);
    }
}

// source line 51
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ttlm_set_substate(mut ml_peer: *mut wlan_mlo_peer_context, mut substate: u32) {
    if ((((substate) > ((((3 as i32)) as u32)))) && (((substate) < ((((9 as i32)) as u32))))) {
        ((*(ml_peer)).ttlm_sm).ttlm_substate = substate;
    } else {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML peer %d sub state (%d) is invalid\0".as_ptr()) as *const u8), ((b"ttlm_set_substate\0".as_ptr()) as *const u8), (*(ml_peer)).mlo_peer_id, substate);
    }
}

// source line 61
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ttlm_sm_state_update(mut ml_peer: *mut wlan_mlo_peer_context, mut state: u32, mut substate: u32) {
    if (!(!(ml_peer).is_null())) {
        return;
    }
    ttlm_set_state(ml_peer, state);
    ttlm_set_substate(ml_peer, substate);
}

// source line 72
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ttlm_lock_create(mut ml_peer: *mut wlan_mlo_peer_context) {
    qdf_mutex_create((((&raw mut ((*(ml_peer)).ttlm_sm).ttlm_sm_lock)) as *mut qdf_lock_s), ((b"ttlm_lock_create\0".as_ptr()) as *const u8), (74 as i32));
}

// source line 77
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ttlm_timer_init(mut ml_peer: *mut wlan_mlo_peer_context) {
    qdf_mc_timer_init((((&raw mut (*(ml_peer)).ttlm_request_timer)) as *mut qdf_mc_timer_s), (0 as u32), Some(ttlm_req_timeout_cb), ((ml_peer) as *mut core::ffi::c_void));
}

// source line 83
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ttlm_timer_deinit(mut ml_peer: *mut wlan_mlo_peer_context) {
    if (((((21 as i32)) as u32)) == (qdf_mc_timer_get_current_state((((&raw mut (*(ml_peer)).ttlm_request_timer)) as *mut qdf_mc_timer_s)))) {
        qdf_mc_timer_stop((((&raw mut (*(ml_peer)).ttlm_request_timer)) as *mut qdf_mc_timer_s));
    }
    qdf_mc_timer_destroy((((&raw mut (*(ml_peer)).ttlm_request_timer)) as *mut qdf_mc_timer_s));
}

// source line 92
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ttlm_req_timeout_cb(mut user_data: *mut core::ffi::c_void) {
    let mut ml_peer: *mut wlan_mlo_peer_context = ((user_data) as *mut wlan_mlo_peer_context);
    qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get the TTLM req response\0".as_ptr()) as *const u8), ((b"ttlm_req_timeout_cb\0".as_ptr()) as *const u8));
    ttlm_sm_deliver_event(ml_peer, (((11 as i32)) as u32), (0 as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 101
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ttlm_lock_destroy(mut ml_peer: *mut wlan_mlo_peer_context) {
    qdf_mutex_destroy((((&raw mut ((*(ml_peer)).ttlm_sm).ttlm_sm_lock)) as *mut qdf_lock_s));
}

// source line 106
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ttlm_lock_acquire(mut ml_peer: *mut wlan_mlo_peer_context) {
    qdf_mutex_acquire((((&raw mut ((*(ml_peer)).ttlm_sm).ttlm_sm_lock)) as *mut qdf_lock_s));
}

// source line 111
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ttlm_lock_release(mut ml_peer: *mut wlan_mlo_peer_context) {
    qdf_mutex_release((((&raw mut ((*(ml_peer)).ttlm_sm).ttlm_sm_lock)) as *mut qdf_lock_s));
}

// source line 116
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ttlm_sm_transition_to(mut ml_peer: *mut wlan_mlo_peer_context, mut state: u32) {
    wlan_sm_transition_to(((*(ml_peer)).ttlm_sm).sm_hdl, ((state) as u8));
}

// source line 122
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ttlm_sm_deliver_event_sync(mut ml_peer: *mut wlan_mlo_peer_context, mut event: u32, mut data_len: u16, mut data: *mut core::ffi::c_void) -> u32 {
    return wlan_sm_dispatch(((*(ml_peer)).ttlm_sm).sm_hdl, ((event) as u16), data_len, data);
}

// source line 129
unsafe extern "C" fn ttlm_tx_action_req_cb(mut msg: *mut scheduler_msg) -> u32 {
    let mut ttlm_req: *mut ttlm_req_params = (((*(msg)).bodyptr) as *mut ttlm_req_params);
    let mut status: u32 = 0 as u32;
    let mut dir: u8 = (((2 as i32)) as u8);
    status = ttlm_sm_deliver_event((*(ttlm_req)).ml_peer, (((2 as i32)) as u32), (((52u64)) as u16), (((((((((&raw mut (*(ttlm_req)).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset((dir) as isize))) as *mut wlan_t2lm_info)) as *mut core::ffi::c_void));
    __qdf_mem_free((*(msg)).bodyptr);
    return status;
}

// source line 145
unsafe extern "C" fn wlan_ttlm_handle_tx_action_req(mut ml_peer: *mut wlan_mlo_peer_context, mut ttlm_info: *mut wlan_t2lm_info) -> u32 {
    let mut ttlm_msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut qdf_status: u32 = 0 as u32;
    let mut ttlm_req_info: *mut ttlm_req_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ttlm_req_params);
    let mut i: u8 = 0 as u8;
    let mut dir: u8 = (((2 as i32)) as u8);
    ttlm_req_info = ((__qdf_mem_malloc((168u64), ((b"wlan_ttlm_handle_tx_action_req\0".as_ptr()) as *const u8), (((154 as i32)) as u32))) as *mut ttlm_req_params);
    if (!(!(ttlm_req_info).is_null())) {
        return (((16 as i32)) as u32);
    }
    qdf_mem_zero(((ttlm_req_info) as *mut core::ffi::c_void), (((168u64)) as u32));
    (*(ttlm_req_info)).ml_peer = ml_peer;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            ((*((((&raw mut (*(ttlm_req_info)).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset((i) as isize))).direction = (((4 as i32)) as u32);
        }
    }
    qdf_mem_copy((((((((((&raw mut (*(ttlm_req_info)).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset((dir) as isize))) as *mut wlan_t2lm_info)) as *mut core::ffi::c_void), ((ttlm_info) as *const core::ffi::c_void), (((52u64)) as u32));
    (ttlm_msg).bodyptr = ((ttlm_req_info) as *mut core::ffi::c_void);
    (ttlm_msg).callback = Some(ttlm_tx_action_req_cb);
    qdf_status = scheduler_post_message_debug((((72 as i32)) as u32), (((31 as i32)) as u32), (((72 as i32)) as u32), (((&raw mut (ttlm_msg))) as *mut scheduler_msg), (172 as i32), ((b"wlan_ttlm_handle_tx_action_req\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (qdf_status)) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Post TTLM STA Request msg fail\0".as_ptr()) as *const u8), ((b"wlan_ttlm_handle_tx_action_req\0".as_ptr()) as *const u8));
        __qdf_mem_free(((ttlm_req_info) as *mut core::ffi::c_void));
    }
    return qdf_status;
}

// source line 183
unsafe extern "C" fn ttlm_populate_tx_action_req(mut ml_peer: *mut wlan_mlo_peer_context, mut ttlm_info: *mut wlan_t2lm_info, mut dialog_token: *mut u8) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut t2lm_policy: *mut wlan_mlo_peer_t2lm_policy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_t2lm_policy);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut t2lm_neg: wlan_t2lm_onging_negotiation_info = core::mem::zeroed::<wlan_t2lm_onging_negotiation_info>();
    let mut dir: u8 = 0 as u8;
    let mut i: u8 = 0 as u8;
    let mut ttlm_req_info: *mut wlan_t2lm_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_t2lm_info);
    let mut tid_num: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    let mut curr_force_state: ml_link_force_state = core::mem::zeroed::<ml_link_force_state>();
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    '__lbl_release_vdev: {
        '__lbl_release_peer: {
            '__lbl_deliver_event: {
                t2lm_neg = { let mut __init: wlan_t2lm_onging_negotiation_info = core::mem::zeroed();
__init.category = (0 as u32);
__init };
                dir = (((2 as i32)) as u8);
                i = (0 as u8);
                curr_force_state = { let mut __init: ml_link_force_state = core::mem::zeroed();
__init.force_active_bitmap = (0 as u16);
__init };
                if (!(!(ml_peer).is_null())) {
                    qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML peer is NULL\0".as_ptr()) as *const u8), ((b"ttlm_populate_tx_action_req\0".as_ptr()) as *const u8));
                    return (((29 as i32)) as u32);
                }
                vdev = mlo_get_first_vdev_by_ml_peer(ml_peer);
                if (!(!(vdev).is_null())) {
                    qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV is null\0".as_ptr()) as *const u8), ((b"ttlm_populate_tx_action_req\0".as_ptr()) as *const u8));
                    return (((29 as i32)) as u32);
                }
                peer = wlan_objmgr_vdev_try_get_bsspeer(vdev, (((90 as i32)) as u32));
                if (!(!(peer).is_null())) {
                    qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer is null\0".as_ptr()) as *const u8), ((b"ttlm_populate_tx_action_req\0".as_ptr()) as *const u8));
                    status = (((29 as i32)) as u32);
                    break '__lbl_release_vdev;
                }
                if (!(!((*(vdev)).mlo_dev_ctx).is_null())) {
                    status = (((29 as i32)) as u32);
                    break '__lbl_release_peer;
                }
                psoc = wlan_vdev_get_psoc(vdev);
                if (!(!(psoc).is_null())) {
                    status = (((29 as i32)) as u32);
                    break '__lbl_release_peer;
                }
                ml_nlink_get_curr_force_state(psoc, vdev, (((&raw mut (curr_force_state))) as *mut ml_link_force_state));
                __qdf_trace_noop((((153 as i32)) as u32), ((b"Current force state force_inactive_bitmap: %d force_active_bitmap: %d curr_dynamic_inactive_bitmap: %d curr_active_bitmap: %d curr_inactive_bitmap: %d\0".as_ptr()) as *const u8), (((curr_force_state).force_inactive_bitmap) as i32), (((curr_force_state).force_active_bitmap) as i32), (((curr_force_state).curr_dynamic_inactive_bitmap) as i32), (((curr_force_state).curr_active_bitmap) as i32), (((curr_force_state).curr_inactive_bitmap) as i32));
                if (((((!((*(ttlm_info)).default_link_mapping))) && (((((*((((&raw mut (*(ttlm_info)).ieee_link_map_tid)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32)) != 0))) && ((((((((*((((&raw mut (*(ttlm_info)).ieee_link_map_tid)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((((curr_force_state).force_inactive_bitmap) as i32)))) == ((((*((((&raw mut (*(ttlm_info)).ieee_link_map_tid)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32))))) {
                    qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TTLM req: 0x%x failed due to force_inactive link: 0x%x\0".as_ptr()) as *const u8), ((b"ttlm_populate_tx_action_req\0".as_ptr()) as *const u8), (((*((((&raw mut (*(ttlm_info)).ieee_link_map_tid)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32), (((curr_force_state).force_inactive_bitmap) as i32));
                    status = (((4 as i32)) as u32);
                    break '__lbl_release_peer;
                }
                t2lm_policy = (((&raw mut (*((*(peer)).mlo_peer_ctx)).t2lm_policy)) as *mut wlan_mlo_peer_t2lm_policy);
                t2lm_neg = (*(t2lm_policy)).ongoing_tid_to_link_mapping;
                (t2lm_neg).category = (((1 as i32)) as u32);
                (t2lm_neg).dialog_token = t2lm_gen_dialog_token(t2lm_policy);
                (*(dialog_token)) = (t2lm_neg).dialog_token;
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
                ((*((((&raw mut (t2lm_neg).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset((dir) as isize))).direction = (((2 as i32)) as u32);
                if (*(ttlm_info)).default_link_mapping {
                    ((*((((&raw mut (t2lm_neg).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset((dir) as isize))).default_link_mapping = (*(ttlm_info)).default_link_mapping;
                    __qdf_trace_noop((((153 as i32)) as u32), ((b"Default mapping: %d dialog_token: %d\0".as_ptr()) as *const u8), ((((*((((&raw mut (t2lm_neg).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset((dir) as isize))).default_link_mapping) as i32), (((t2lm_neg).dialog_token) as i32));
                    break '__lbl_deliver_event;
                }
                ((*((((&raw mut (t2lm_neg).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset((dir) as isize))).default_link_mapping = ((0 as i32)) != 0;
                ((*((((&raw mut (t2lm_neg).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset((dir) as isize))).mapping_switch_time_present = ((0 as i32)) != 0;
                ((*((((&raw mut (t2lm_neg).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset((dir) as isize))).expected_duration_present = ((0 as i32)) != 0;
                ((*((((&raw mut (t2lm_neg).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset((dir) as isize))).link_mapping_size = ((1 as i32)) != 0;
                __qdf_trace_noop((((153 as i32)) as u32), ((b"dir %d dialog_token: %d\0".as_ptr()) as *const u8), ((*((((&raw mut (t2lm_neg).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset((dir) as isize))).direction, (((t2lm_neg).dialog_token) as i32));
                ttlm_req_info = (((((((&raw mut (t2lm_neg).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset((dir) as isize))) as *mut wlan_t2lm_info);
                {
                    tid_num = (0 as u8);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = tid_num; let __nv = (__old).wrapping_add(1); tid_num = __nv; __old }; }
                        if !(((((tid_num) as i32)) < ((8 as i32)))) { break '__kf_loop_2; }
                        (*((((&raw mut (*(ttlm_req_info)).ieee_link_map_tid)) as *mut u16)).wrapping_offset((tid_num) as isize)) = (*((((&raw mut (*(ttlm_info)).ieee_link_map_tid)) as *mut u16)).wrapping_offset((tid_num) as isize));
                        __qdf_trace_noop((((153 as i32)) as u32), ((b"TID[%d]: %d\0".as_ptr()) as *const u8), ((tid_num) as i32), (((*((((&raw mut (*(ttlm_req_info)).ieee_link_map_tid)) as *mut u16)).wrapping_offset((tid_num) as isize))) as i32));
                    }
                }
            } // label: deliver_event
            status = t2lm_deliver_event(vdev, peer, (((2 as i32)) as u32), (((((&raw mut (t2lm_neg))) as *mut wlan_t2lm_onging_negotiation_info)) as *mut core::ffi::c_void), (0 as u32), (((&raw mut (t2lm_neg).dialog_token)) as *mut u8));
        } // label: release_peer
        wlan_objmgr_peer_release_ref(peer, (((90 as i32)) as u32));
    } // label: release_vdev
    wlan_objmgr_vdev_release_ref(vdev, (((90 as i32)) as u32));
    return status;
    0 as u32
}

// source line 310
unsafe extern "C" fn ttlm_handle_ap_action_req(mut ml_peer: *mut wlan_mlo_peer_context, mut t2lm_req: *mut wlan_t2lm_onging_negotiation_info) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut status: u32 = 0 as u32;
    '__lbl_release_vdev: {
        vdev = mlo_get_first_vdev_by_ml_peer(ml_peer);
        if (!(!(vdev).is_null())) {
            return (((29 as i32)) as u32);
        }
        peer = wlan_objmgr_vdev_try_get_bsspeer(vdev, (((90 as i32)) as u32));
        if (!(!(peer).is_null())) {
            status = (((29 as i32)) as u32);
            break '__lbl_release_vdev;
        }
        status = ttlm_valid_n_copy_for_rx_req(vdev, peer, t2lm_req);
        wlan_objmgr_peer_release_ref(peer, (((90 as i32)) as u32));
    } // label: release_vdev
    wlan_objmgr_vdev_release_ref(vdev, (((90 as i32)) as u32));
    return status;
    0 as u32
}

// source line 337
unsafe extern "C" fn ttlm_send_ttlm_action_rsp(mut ml_peer: *mut wlan_mlo_peer_context, mut t2lm_rsp_info: *mut ttlm_rsp_info) -> u32 {
    lim_send_ttlm_action_rsp_frame((*(t2lm_rsp_info)).token, (*(t2lm_rsp_info)).t2lm_resp_type, (((((&raw mut (*(t2lm_rsp_info)).dest_addr)) as *mut qdf_mac_addr)) as *mut u8));
    return (0 as u32);
}

// source line 354
unsafe extern "C" fn ttlm_state_init_entry(mut ctx: *mut core::ffi::c_void) {
    let mut ml_peer: *mut wlan_mlo_peer_context = ((ctx) as *mut wlan_mlo_peer_context);
    ttlm_set_state(ml_peer, (0 as u32));
}

// source line 369
unsafe extern "C" fn ttlm_state_init_exit(mut ctx: *mut core::ffi::c_void) {
}

// source line 384
unsafe extern "C" fn ttlm_state_init_event(mut ctx: *mut core::ffi::c_void, mut event: u16, mut data_len: u16, mut data: *mut core::ffi::c_void) -> bool {
    let mut event_handled: bool = ((1 as i32)) != 0;
    let mut ml_peer: *mut wlan_mlo_peer_context = ((ctx) as *mut wlan_mlo_peer_context);
    let mut status: u32 = 0 as u32;
    match ((((event) as i32)) as i128) {
        0 => '__kf_sw_1: {
            ttlm_sm_transition_to(ml_peer, (((1 as i32)) as u32));
            status = ttlm_sm_deliver_event_sync(ml_peer, (((1 as i32)) as u32), data_len, data);
            if (((0 as u32)) != (status)) {
                event_handled = ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            ttlm_sm_transition_to(ml_peer, (((1 as i32)) as u32));
            status = ttlm_sm_deliver_event_sync(ml_peer, ((event) as u32), data_len, data);
            if (((0 as u32)) != (status)) {
                event_handled = ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            ttlm_sm_transition_to(ml_peer, (((1 as i32)) as u32));
            status = ttlm_sm_deliver_event_sync(ml_peer, ((event) as u32), data_len, data);
            if (((0 as u32)) != (status)) {
                event_handled = ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            event_handled = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
    }
    return event_handled;
}

// source line 432
unsafe extern "C" fn ttlm_state_inprogress_entry(mut ctx: *mut core::ffi::c_void) {
    let mut ml_peer: *mut wlan_mlo_peer_context = ((ctx) as *mut wlan_mlo_peer_context);
    ttlm_set_state(ml_peer, (((1 as i32)) as u32));
}

// source line 447
unsafe extern "C" fn ttlm_state_inprogress_exit(mut ctx: *mut core::ffi::c_void) {
}

// source line 462
unsafe extern "C" fn ttlm_state_inprogress_event(mut ctx: *mut core::ffi::c_void, mut event: u16, mut data_len: u16, mut data: *mut core::ffi::c_void) -> bool {
    let mut ml_peer: *mut wlan_mlo_peer_context = ((ctx) as *mut wlan_mlo_peer_context);
    let mut event_handled: bool = ((1 as i32)) != 0;
    let mut status: u32 = 0 as u32;
    match ((((event) as i32)) as i128) {
        1 => '__kf_sw_1: {
            ttlm_sm_transition_to(ml_peer, (((4 as i32)) as u32));
            status = ttlm_sm_deliver_event_sync(ml_peer, ((event) as u32), data_len, data);
            if (((0 as u32)) != (status)) {
                event_handled = ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            ttlm_sm_transition_to(ml_peer, (((5 as i32)) as u32));
            status = ttlm_sm_deliver_event_sync(ml_peer, ((event) as u32), data_len, data);
            if (((0 as u32)) != (status)) {
                event_handled = ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            ttlm_sm_transition_to(ml_peer, (((7 as i32)) as u32));
            status = ttlm_sm_deliver_event_sync(ml_peer, ((event) as u32), data_len, data);
            if (((0 as u32)) != (status)) {
                event_handled = ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            event_handled = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
    }
    return event_handled;
}

// source line 508
unsafe extern "C" fn ttlm_state_negotiated_entry(mut ctx: *mut core::ffi::c_void) {
    let mut ml_peer: *mut wlan_mlo_peer_context = ((ctx) as *mut wlan_mlo_peer_context);
    ttlm_set_state(ml_peer, (((2 as i32)) as u32));
}

// source line 523
unsafe extern "C" fn ttlm_state_negotiated_exit(mut ctx: *mut core::ffi::c_void) {
}

// source line 538
unsafe extern "C" fn ttlm_state_negotiated_event(mut ctx: *mut core::ffi::c_void, mut event: u16, mut data_len: u16, mut data: *mut core::ffi::c_void) -> bool {
    let mut event_handled: bool = ((1 as i32)) != 0;
    let mut ml_peer: *mut wlan_mlo_peer_context = ((ctx) as *mut wlan_mlo_peer_context);
    let mut status: u32 = 0 as u32;
    match ((((event) as i32)) as i128) {
        0 => '__kf_sw_1: {
            ttlm_sm_transition_to(ml_peer, (((1 as i32)) as u32));
            status = ttlm_sm_deliver_event_sync(ml_peer, (((1 as i32)) as u32), data_len, data);
            if (((0 as u32)) != (status)) {
                event_handled = ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            ttlm_sm_transition_to(ml_peer, (((1 as i32)) as u32));
            status = ttlm_sm_deliver_event_sync(ml_peer, ((event) as u32), data_len, data);
            if (((0 as u32)) != (status)) {
                event_handled = ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            ttlm_sm_transition_to(ml_peer, (((1 as i32)) as u32));
            status = ttlm_sm_deliver_event_sync(ml_peer, ((event) as u32), data_len, data);
            if (((0 as u32)) != (status)) {
                event_handled = ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            event_handled = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
    }
    return event_handled;
}

// source line 585
unsafe extern "C" fn ttlm_subst_sta_inprogress_entry(mut ctx: *mut core::ffi::c_void) {
    let mut ml_peer: *mut wlan_mlo_peer_context = ((ctx) as *mut wlan_mlo_peer_context);
    if ((ttlm_get_state(ml_peer)) != ((((1 as i32)) as u32))) {
        {
        }
    }
    ttlm_set_substate(ml_peer, (((4 as i32)) as u32));
}

// source line 604
unsafe extern "C" fn ttlm_subst_sta_inprogress_exit(mut ctx: *mut core::ffi::c_void) {
}

// source line 608
unsafe extern "C" fn ttlm_handle_status_ind(mut ml_peer: *mut wlan_mlo_peer_context, mut dialog_token: u8, mut status: u32) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlo_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut sta_ctx: *mut wlan_mlo_sta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta);
    let mut context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut r#priv: ttlm_comp_priv = { let mut __init: ttlm_comp_priv = core::mem::zeroed();
__init.ml_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
__init };
    let mut resp_cb: Option<unsafe extern "C" fn(*mut ttlm_comp_priv, *mut core::ffi::c_void)> = (Option::<unsafe extern "C" fn(*mut ttlm_comp_priv, *mut core::ffi::c_void)>::None);
    vdev = mlo_get_first_vdev_by_ml_peer(ml_peer);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV is null\0".as_ptr()) as *const u8), ((b"ttlm_handle_status_ind\0".as_ptr()) as *const u8));
        return;
    }
    mlo_ctx = (*(vdev)).mlo_dev_ctx;
    if (!(!(mlo_ctx).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null mlo_dev_ctx\0".as_ptr()) as *const u8), ((b"ttlm_handle_status_ind\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((90 as i32)) as u32));
        return;
    }
    sta_ctx = (*(mlo_ctx)).sta_ctx;
    if (!(!(sta_ctx).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((90 as i32)) as u32));
        return;
    }
    mlo_dev_lock_acquire(mlo_ctx);
    resp_cb = ((*(sta_ctx)).ttlm_send_info).ttlm_send_cmd_resp_cb;
    context = ((*(sta_ctx)).ttlm_send_info).context;
    mlo_dev_lock_release(mlo_ctx);
    wlan_objmgr_vdev_release_ref(vdev, (((90 as i32)) as u32));
    (r#priv).ml_peer = ml_peer;
    (r#priv).dialog_token = dialog_token;
    (r#priv).status = status;
    if (((resp_cb).is_some()) && (!(context).is_null())) {
        ((resp_cb).unwrap_unchecked())((((&raw mut (r#priv))) as *mut ttlm_comp_priv), context);
    }
}

// source line 655
unsafe extern "C" fn ttlm_handle_rx_action_rsp_in_sta_in_progress_state(mut ml_peer: *mut wlan_mlo_peer_context, mut t2lm_rsp_info: *mut ttlm_rsp_info) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut t2lm_nego: *mut wlan_t2lm_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_t2lm_info);
    let mut status: u32 = 0 as u32;
    vdev = mlo_get_first_vdev_by_ml_peer(ml_peer);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV is null\0".as_ptr()) as *const u8), ((b"ttlm_handle_rx_action_rsp_in_sta_in_progress_state\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    peer = wlan_objmgr_vdev_try_get_bsspeer(vdev, (((90 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer is NULL\0".as_ptr()) as *const u8), ((b"ttlm_handle_rx_action_rsp_in_sta_in_progress_state\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((90 as i32)) as u32));
        return (((29 as i32)) as u32);
    }
    if (((((21 as i32)) as u32)) == (qdf_mc_timer_get_current_state((((&raw mut (*(ml_peer)).ttlm_request_timer)) as *mut qdf_mc_timer_s)))) {
        status = qdf_mc_timer_stop((((&raw mut (*(ml_peer)).ttlm_request_timer)) as *mut qdf_mc_timer_s));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to stop the TTLM request timer\0".as_ptr()) as *const u8), ((b"ttlm_handle_rx_action_rsp_in_sta_in_progress_state\0".as_ptr()) as *const u8));
            wlan_objmgr_peer_release_ref(peer, (((90 as i32)) as u32));
            wlan_objmgr_vdev_release_ref(vdev, (((90 as i32)) as u32));
            return (((16 as i32)) as u32);
        }
    }
    if (((*(t2lm_rsp_info)).t2lm_resp_type) == ((0 as u32))) {
        wlan_t2lm_clear_peer_negotiation(peer);
        t2lm_nego = (((((((&raw mut (((*(ml_peer)).t2lm_policy).t2lm_negotiated_info).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset(((2 as i32)) as isize))) as *mut wlan_t2lm_info);
        qdf_mem_copy(((t2lm_nego) as *mut core::ffi::c_void), (((*(t2lm_rsp_info)).t2lm_info) as *const core::ffi::c_void), (((52u64)) as u32));
        status = wlan_send_tid_to_link_mapping(vdev, (*(t2lm_rsp_info)).t2lm_info);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sending t2lm wmi failed\0".as_ptr()) as *const u8), ((b"ttlm_handle_rx_action_rsp_in_sta_in_progress_state\0".as_ptr()) as *const u8));
            wlan_objmgr_peer_release_ref(peer, (((90 as i32)) as u32));
            wlan_objmgr_vdev_release_ref(vdev, (((90 as i32)) as u32));
            return (((29 as i32)) as u32);
        }
        ttlm_sm_transition_to(ml_peer, (((2 as i32)) as u32));
        wlan_mlo_dev_t2lm_notify_link_update(vdev, (*(t2lm_rsp_info)).t2lm_info);
    } else {
        __qdf_trace_noop((((153 as i32)) as u32), ((b"T2LM rsp status: %d, clear ongoing tid mapping\0".as_ptr()) as *const u8), (*(t2lm_rsp_info)).t2lm_resp_type);
        wlan_t2lm_clear_ongoing_negotiation(peer);
        ttlm_sm_transition_to(ml_peer, (((2 as i32)) as u32));
    }
    wlan_objmgr_peer_release_ref(peer, (((90 as i32)) as u32));
    wlan_objmgr_vdev_release_ref(vdev, (((90 as i32)) as u32));
    return (0 as u32);
}

// source line 727
unsafe extern "C" fn ttlm_handle_timer_timeout(mut ml_peer: *mut wlan_mlo_peer_context) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    vdev = mlo_get_first_vdev_by_ml_peer(ml_peer);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV is null\0".as_ptr()) as *const u8), ((b"ttlm_handle_timer_timeout\0".as_ptr()) as *const u8));
        return;
    }
    peer = wlan_objmgr_vdev_try_get_bsspeer(vdev, (((90 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer is NULL\0".as_ptr()) as *const u8), ((b"ttlm_handle_timer_timeout\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((90 as i32)) as u32));
        return;
    }
    wlan_t2lm_clear_ongoing_negotiation(peer);
    ttlm_sm_transition_to(ml_peer, (((2 as i32)) as u32));
    wlan_objmgr_peer_release_ref(peer, (((90 as i32)) as u32));
    wlan_objmgr_vdev_release_ref(vdev, (((90 as i32)) as u32));
}

// source line 764
unsafe extern "C" fn ttlm_subst_sta_inprogress_event(mut ctx: *mut core::ffi::c_void, mut event: u16, mut data_len: u16, mut data: *mut core::ffi::c_void) -> bool {
    let mut ml_peer: *mut wlan_mlo_peer_context = ((ctx) as *mut wlan_mlo_peer_context);
    let mut event_handled: bool = ((1 as i32)) != 0;
    let mut ttlm_info: *mut wlan_t2lm_info = ((data) as *mut wlan_t2lm_info);
    let mut status: u32 = 0 as u32;
    let mut qdf_status: u32 = 0 as u32;
    let mut dialog_token: u8 = (0 as u8);
    match ((((event) as i32)) as i128) {
        1 => '__kf_sw_1: {
            status = wlan_ttlm_handle_tx_action_req(ml_peer, ttlm_info);
            if (((0 as u32)) != (status)) {
                event_handled = ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            status = ttlm_populate_tx_action_req(ml_peer, ttlm_info, (((&raw mut (dialog_token))) as *mut u8));
            if (((0 as u32)) != (status)) {
                ttlm_sm_transition_to(ml_peer, (((2 as i32)) as u32));
                event_handled = ((0 as i32)) != 0;
            }
            if (((0 as u32)) == (status)) {
                qdf_status = qdf_mc_timer_start((((&raw mut (*(ml_peer)).ttlm_request_timer)) as *mut qdf_mc_timer_s), (((5000 as i32)) as u32));
                if (((0 as u32)) != (qdf_status)) {
                    qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to start the timer\0".as_ptr()) as *const u8), ((b"ttlm_subst_sta_inprogress_event\0".as_ptr()) as *const u8));
                }
            }
            ttlm_handle_status_ind(ml_peer, dialog_token, status);
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            ttlm_sm_transition_to(ml_peer, (((2 as i32)) as u32));
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            status = ttlm_handle_rx_action_rsp_in_sta_in_progress_state(ml_peer, ((data) as *mut ttlm_rsp_info));
            if (((0 as u32)) != (status)) {
                event_handled = ((0 as i32)) != 0;
            }
            ttlm_sm_transition_to(ml_peer, (((2 as i32)) as u32));
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            ttlm_handle_timer_timeout(ml_peer);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            event_handled = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
    }
    return event_handled;
}

// source line 827
unsafe extern "C" fn ttlm_subst_ap_action_inprogress_entry(mut ctx: *mut core::ffi::c_void) {
    let mut ml_peer: *mut wlan_mlo_peer_context = ((ctx) as *mut wlan_mlo_peer_context);
    if ((ttlm_get_state(ml_peer)) != ((((1 as i32)) as u32))) {
        {
        }
    }
    ttlm_set_substate(ml_peer, (((5 as i32)) as u32));
}

// source line 846
unsafe extern "C" fn ttlm_subst_ap_action_inprogress_exit(mut ctx: *mut core::ffi::c_void) {
}

// source line 862
unsafe extern "C" fn ttlm_subst_ap_action_inprogress_event(mut ctx: *mut core::ffi::c_void, mut event: u16, mut data_len: u16, mut data: *mut core::ffi::c_void) -> bool {
    let mut event_handled: bool = ((1 as i32)) != 0;
    let mut ml_peer: *mut wlan_mlo_peer_context = ((ctx) as *mut wlan_mlo_peer_context);
    let mut status: u32 = 0 as u32;
    match ((((event) as i32)) as i128) {
        4 => '__kf_sw_1: {
            status = ttlm_handle_ap_action_req(ml_peer, ((data) as *mut wlan_t2lm_onging_negotiation_info));
            if (((0 as u32)) != (status)) {
                event_handled = ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            status = ttlm_send_ttlm_action_rsp(ml_peer, ((data) as *mut ttlm_rsp_info));
            if (((0 as u32)) != (status)) {
                event_handled = ((0 as i32)) != 0;
            }
            ttlm_sm_transition_to(ml_peer, (((2 as i32)) as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            event_handled = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
    }
    return event_handled;
}

// source line 898
unsafe extern "C" fn ttlm_subst_ap_beacon_inprogress_entry(mut ctx: *mut core::ffi::c_void) {
    let mut ml_peer: *mut wlan_mlo_peer_context = ((ctx) as *mut wlan_mlo_peer_context);
    if ((ttlm_get_state(ml_peer)) != ((((1 as i32)) as u32))) {
        {
        }
    }
    ttlm_set_substate(ml_peer, (((6 as i32)) as u32));
}

// source line 917
unsafe extern "C" fn ttlm_subst_ap_beacon_inprogress_exit(mut ctx: *mut core::ffi::c_void) {
}

// source line 933
unsafe extern "C" fn ttlm_subst_ap_beacon_inprogress_event(mut ctx: *mut core::ffi::c_void, mut event: u16, mut data_len: u16, mut data: *mut core::ffi::c_void) -> bool {
    let mut event_handled: bool = ((1 as i32)) != 0;
    match ((((event) as i32)) as i128) {
        _ => '__kf_sw_1: {
            event_handled = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
    }
    return event_handled;
}

// source line 956
unsafe extern "C" fn ttlm_subst_ap_btm_inprogress_entry(mut ctx: *mut core::ffi::c_void) {
    let mut ml_peer: *mut wlan_mlo_peer_context = ((ctx) as *mut wlan_mlo_peer_context);
    if ((ttlm_get_state(ml_peer)) != ((((1 as i32)) as u32))) {
        {
        }
    }
    ttlm_set_substate(ml_peer, (((7 as i32)) as u32));
}

// source line 975
unsafe extern "C" fn ttlm_subst_ap_btm_inprogress_exit(mut ctx: *mut core::ffi::c_void) {
}

// source line 980
unsafe extern "C" fn ttlm_handle_btm_link_disable_t2lm_frame(mut ml_peer: *mut wlan_mlo_peer_context, mut t2lm_neg: *mut wlan_t2lm_onging_negotiation_info) -> u32 {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    '__lbl_release_vdev: {
        status = (0 as u32);
        vdev = mlo_get_first_vdev_by_ml_peer(ml_peer);
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"ttlm_handle_btm_link_disable_t2lm_frame\0".as_ptr()) as *const u8));
            return (((29 as i32)) as u32);
        }
        peer = wlan_objmgr_vdev_try_get_bsspeer(vdev, (((90 as i32)) as u32));
        if (!(!(peer).is_null())) {
            qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer is null\0".as_ptr()) as *const u8), ((b"ttlm_handle_btm_link_disable_t2lm_frame\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_release_vdev;
        }
        status = t2lm_deliver_event(vdev, peer, (((2 as i32)) as u32), ((t2lm_neg) as *mut core::ffi::c_void), (0 as u32), (((&raw mut (*(t2lm_neg)).dialog_token)) as *mut u8));
        wlan_objmgr_peer_release_ref(peer, (((90 as i32)) as u32));
    } // label: release_vdev
    wlan_objmgr_vdev_release_ref(vdev, (((90 as i32)) as u32));
    return status;
    0 as u32
}

// source line 1024
unsafe extern "C" fn ttlm_subst_ap_btm_inprogress_event(mut ctx: *mut core::ffi::c_void, mut event: u16, mut data_len: u16, mut data: *mut core::ffi::c_void) -> bool {
    let mut event_handled: bool = ((1 as i32)) != 0;
    let mut status: u32 = 0 as u32;
    let mut ml_peer: *mut wlan_mlo_peer_context = ((ctx) as *mut wlan_mlo_peer_context);
    match ((((event) as i32)) as i128) {
        7 => '__kf_sw_1: {
            status = ttlm_handle_btm_link_disable_t2lm_frame(ml_peer, ((data) as *mut wlan_t2lm_onging_negotiation_info));
            if (((0 as u32)) != (status)) {
                ttlm_sm_transition_to(ml_peer, (((2 as i32)) as u32));
                event_handled = ((0 as i32)) != 0;
                break '__kf_sw_1;
            }
            status = qdf_mc_timer_start((((&raw mut (*(ml_peer)).ttlm_request_timer)) as *mut qdf_mc_timer_s), (((5000 as i32)) as u32));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to start the timer\0".as_ptr()) as *const u8), ((b"ttlm_subst_ap_btm_inprogress_event\0".as_ptr()) as *const u8));
            }
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            status = ttlm_handle_rx_action_rsp_in_sta_in_progress_state(ml_peer, ((data) as *mut ttlm_rsp_info));
            if (((0 as u32)) != (status)) {
                event_handled = ((0 as i32)) != 0;
            }
            ttlm_sm_transition_to(ml_peer, (((2 as i32)) as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            event_handled = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
    }
    return event_handled;
}

// source line 1068
unsafe extern "C" fn ttlm_subst_teardown_inprogress_entry(mut ctx: *mut core::ffi::c_void) {
    let mut ml_peer: *mut wlan_mlo_peer_context = ((ctx) as *mut wlan_mlo_peer_context);
    if ((ttlm_get_state(ml_peer)) != ((((1 as i32)) as u32))) {
        {
        }
    }
    ttlm_set_substate(ml_peer, (((8 as i32)) as u32));
}

// source line 1087
unsafe extern "C" fn ttlm_subst_teardown_inprogress_exit(mut ctx: *mut core::ffi::c_void) {
}

// source line 1103
unsafe extern "C" fn ttlm_subst_teardown_inprogress_event(mut ctx: *mut core::ffi::c_void, mut event: u16, mut data_len: u16, mut data: *mut core::ffi::c_void) -> bool {
    let mut event_handled: bool = ((1 as i32)) != 0;
    match ((((event) as i32)) as i128) {
        _ => '__kf_sw_1: {
            event_handled = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
    }
    return event_handled;
}

// source line 1355
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ttlm_get_state(mut ml_peer: *mut wlan_mlo_peer_context) -> u32 {
    if (!(!(ml_peer).is_null())) {
        return (((3 as i32)) as u32);
    }
    return ((*(ml_peer)).ttlm_sm).ttlm_state;
}

// source line 1363
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ttlm_get_sub_state(mut ml_peer: *mut wlan_mlo_peer_context) -> u32 {
    if (!(!(ml_peer).is_null())) {
        return (((9 as i32)) as u32);
    }
    return ((*(ml_peer)).ttlm_sm).ttlm_substate;
}

// source line 1372
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ttlm_sm_deliver_event(mut ml_peer: *mut wlan_mlo_peer_context, mut event: u32, mut data_len: u16, mut data: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    ttlm_lock_acquire(ml_peer);
    status = ttlm_sm_deliver_event_sync(ml_peer, event, data_len, data);
    ttlm_lock_release(ml_peer);
    return status;
}

// source line 1387
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ttlm_sm_create(mut ml_peer: *mut wlan_mlo_peer_context) -> u32 {
    let mut sm: *mut wlan_sm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_sm);
    let mut name: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    scnprintf((((&raw mut (name))) as *mut u8), (64u64), ((b"TTLM-Peer MLD:%pM\0".as_ptr()) as *const u8), (((&raw mut ((*(ml_peer)).peer_mld_addr).bytes)) as *mut u8));
    sm = wlan_sm_create((((((&raw mut (name))) as *mut u8)) as *const u8), ((ml_peer) as *mut core::ffi::c_void), (0 as u8), (((&raw mut (ttlm_sm_info))) as *mut wlan_sm_state_info), (((10 as u64)) as u8), (((&raw mut (ttlm_sm_event_names))) as *mut *const u8), (((13 as u64)) as u32));
    if (!(!(sm).is_null())) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TTLM state machine creation failed\0".as_ptr()) as *const u8), ((b"ttlm_sm_create\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    ((*(ml_peer)).ttlm_sm).sm_hdl = sm;
    ttlm_lock_create(ml_peer);
    ttlm_timer_init(ml_peer);
    return (0 as u32);
}

// source line 1411
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ttlm_sm_destroy(mut ml_peer: *mut wlan_mlo_peer_context) -> u32 {
    ttlm_timer_deinit(ml_peer);
    ttlm_lock_destroy(ml_peer);
    wlan_sm_delete(((*(ml_peer)).ttlm_sm).sm_hdl);
    return (0 as u32);
}

// source line 1421
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_parse_t2lm_info(mut ie: *mut u8, mut t2lm: *mut wlan_t2lm_info) -> u32 {
    let mut t2lm_ie: *mut wlan_ie_tid_to_link_mapping = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ie_tid_to_link_mapping);
    let mut dir: u32 = 0 as u32;
    let mut t2lm_control_field: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut t2lm_control: u16 = 0 as u16;
    let mut link_mapping_presence_ind: u8 = (0 as u8);
    let mut link_mapping_of_tids: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tid_num: u8 = 0 as u8;
    let mut ie_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ie_len_parsed: u32 = (0 as u32);
    let mut ie_len: u32 = (0 as u32);
    if (((!(!(ie).is_null()))) || ((!(!(t2lm).is_null())))) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: IE buffer is null\0".as_ptr()) as *const u8), ((b"wlan_mlo_parse_t2lm_info\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    t2lm_ie = ((ie) as *mut wlan_ie_tid_to_link_mapping);
    ie_len = ((core::ptr::read_unaligned(((&raw mut (*(t2lm_ie)).elem_len)) as *const u8)) as u32);
    if ((ie_len) < ((((2 as i32)) as u32))) {
        __qdf_trace_noop((((153 as i32)) as u32), ((b"T2LM IE min length (%u) is invalid\0".as_ptr()) as *const u8), ie_len);
        return (((27 as i32)) as u32);
    }
    { let __old = ie_len_parsed; let __nv = (__old).wrapping_add(1); ie_len_parsed = __nv; __old };
    t2lm_control_field = (((&raw mut (*(t2lm_ie)).data)) as *mut u8);
    if (!(!(t2lm_control_field).is_null())) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: t2lm_control_field is null\0".as_ptr()) as *const u8), ((b"wlan_mlo_parse_t2lm_info\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    t2lm_control = (((*(t2lm_control_field))) as u16);
    if ((ie_len) > ((((2 as i32)) as u32))) {
        t2lm_control = (*(((t2lm_control_field) as *mut u16)));
    }
    dir = ((((((t2lm_control) as i32)) & ((3 as i32)))) as u32);
    if ((dir) > ((((2 as i32)) as u32))) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid direction\0".as_ptr()) as *const u8), ((b"wlan_mlo_parse_t2lm_info\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (*(t2lm)).direction = dir;
    (*(t2lm)).default_link_mapping = (((((((t2lm_control) as i32)) >> (((2 as i32)) as u32))) & ((1 as i32)))) != 0;
    (*(t2lm)).mapping_switch_time_present = (((((((t2lm_control) as i32)) >> (((3 as i32)) as u32))) & ((1 as i32)))) != 0;
    (*(t2lm)).expected_duration_present = (((((((t2lm_control) as i32)) >> (((4 as i32)) as u32))) & ((1 as i32)))) != 0;
    (*(t2lm)).link_mapping_size = (((((((t2lm_control) as i32)) >> (((5 as i32)) as u32))) & ((1 as i32)))) != 0;
    __qdf_trace_noop((((153 as i32)) as u32), ((b"direction:%d default_link_mapping:%d mapping_switch_time_present:%d expected_duration_present:%d link_mapping_size:%d\0".as_ptr()) as *const u8), (*(t2lm)).direction, (((*(t2lm)).default_link_mapping) as i32), (((*(t2lm)).mapping_switch_time_present) as i32), (((*(t2lm)).expected_duration_present) as i32), (((*(t2lm)).link_mapping_size) as i32));
    if (*(t2lm)).default_link_mapping {
        if ((((ie_len) as u64)) < (((((ie_len_parsed) as u64)).wrapping_add((1u64))))) {
            __qdf_trace_noop_ret((((153 as i32)) as u32), ((b"Failed to parse Default link mapping=1\0".as_ptr()) as *const u8));
            return (((27 as i32)) as u32);
        }
        { let __old = ie_len_parsed; let __nv = __old.wrapping_add((((1u64)) as u32)); ie_len_parsed = __nv; __nv };
        ie_ptr = (t2lm_control_field).wrapping_offset(((1u64)) as isize);
    } else {
        if ((((ie_len) as u64)) < (((((ie_len_parsed) as u64)).wrapping_add((2u64))))) {
            __qdf_trace_noop_ret((((153 as i32)) as u32), ((b"Failed to parse Default link mapping=0\0".as_ptr()) as *const u8));
            return (((27 as i32)) as u32);
        }
        { let __old = ie_len_parsed; let __nv = __old.wrapping_add((((2u64)) as u32)); ie_len_parsed = __nv; __nv };
        link_mapping_presence_ind = ((((((((t2lm_control) as i32)) >> (((8 as i32)) as u32))) & ((255 as i32)))) as u8);
        ie_ptr = (t2lm_control_field).wrapping_offset(((2u64)) as isize);
    }
    if (*(t2lm)).mapping_switch_time_present {
        if ((((ie_len) as u64)) < (((((ie_len_parsed) as u64)).wrapping_add((2u64))))) {
            __qdf_trace_noop_ret((((153 as i32)) as u32), ((b"Failed to parse Mapping switch time\0".as_ptr()) as *const u8));
            return (((27 as i32)) as u32);
        }
        { let __old = ie_len_parsed; let __nv = __old.wrapping_add((((2u64)) as u32)); ie_len_parsed = __nv; __nv };
        (*(t2lm)).mapping_switch_time = (*(((ie_ptr) as *mut u16)));
        { let __old = ie_ptr; let __nv = __old.wrapping_offset(((2u64)) as isize); ie_ptr = __nv; __nv };
    }
    if (*(t2lm)).expected_duration_present {
        if ((ie_len) < (((ie_len_parsed).wrapping_add((((3 as i32)) as u32))))) {
            __qdf_trace_noop_ret((((153 as i32)) as u32), ((b"Failed to parse Expected duration\0".as_ptr()) as *const u8));
            return (((27 as i32)) as u32);
        }
        { let __old = ie_len_parsed; let __nv = __old.wrapping_add((((3 as i32)) as u32)); ie_len_parsed = __nv; __nv };
        qdf_mem_copy((((((&raw mut (*(t2lm)).expected_duration)) as *mut u32)) as *mut core::ffi::c_void), ((ie_ptr) as *const core::ffi::c_void), (((3 as u64)) as u32));
        { let __old = ie_ptr; let __nv = __old.wrapping_offset(((3 as u64)) as isize); ie_ptr = __nv; __nv };
    }
    __qdf_trace_noop((((153 as i32)) as u32), ((b"mapping_switch_time:%d expected_duration:%d\0".as_ptr()) as *const u8), (((*(t2lm)).mapping_switch_time) as i32), (*(t2lm)).expected_duration);
    if (*(t2lm)).default_link_mapping {
        if ((ie_len) > (ie_len_parsed)) {
            __qdf_trace_noop_ret((((153 as i32)) as u32), ((b"Link mapping of TID present when default link mapping is set\0".as_ptr()) as *const u8));
            return (((27 as i32)) as u32);
        }
        return (0 as u32);
    }
    link_mapping_of_tids = ie_ptr;
    {
        tid_num = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = tid_num; let __nv = (__old).wrapping_add(1); tid_num = __nv; __old }; }
            if !(((((tid_num) as i32)) < ((8 as i32)))) { break '__kf_loop_1; }
            if (!((((((link_mapping_presence_ind) as u64)) & ((((1 as u64)) << ((((tid_num) as i32)) as u32))))) != 0)) {
                continue '__kf_loop_1;
            }
            if (!((*(t2lm)).link_mapping_size)) {
                if ((((ie_len) as u64)) < (((((ie_len_parsed) as u64)).wrapping_add((2u64))))) {
                    __qdf_trace_noop_ret((((153 as i32)) as u32), ((b"Failed to parse Link mapping for tid=%u\0".as_ptr()) as *const u8), ((tid_num) as i32));
                    return (((27 as i32)) as u32);
                }
                { let __old = ie_len_parsed; let __nv = __old.wrapping_add((((2u64)) as u32)); ie_len_parsed = __nv; __nv };
                (*((((&raw mut (*(t2lm)).ieee_link_map_tid)) as *mut u16)).wrapping_offset((tid_num) as isize)) = (*(((link_mapping_of_tids) as *mut u16)));
                { let __old = link_mapping_of_tids; let __nv = __old.wrapping_offset(((2u64)) as isize); link_mapping_of_tids = __nv; __nv };
            } else {
                if ((((ie_len) as u64)) < (((((ie_len_parsed) as u64)).wrapping_add((1u64))))) {
                    __qdf_trace_noop_ret((((153 as i32)) as u32), ((b"Failed to parse Link mapping for tid=%u\0".as_ptr()) as *const u8), ((tid_num) as i32));
                    return (((27 as i32)) as u32);
                }
                { let __old = ie_len_parsed; let __nv = __old.wrapping_add((((1u64)) as u32)); ie_len_parsed = __nv; __nv };
                (*((((&raw mut (*(t2lm)).ieee_link_map_tid)) as *mut u16)).wrapping_offset((tid_num) as isize)) = (((*(link_mapping_of_tids))) as u16);
                { let __old = link_mapping_of_tids; let __nv = __old.wrapping_offset(((1u64)) as isize); link_mapping_of_tids = __nv; __nv };
            }
            __qdf_trace_noop_ret((((153 as i32)) as u32), ((b"link mapping of TID%d is %x\0".as_ptr()) as *const u8), ((tid_num) as i32), (((*((((&raw mut (*(t2lm)).ieee_link_map_tid)) as *mut u16)).wrapping_offset((tid_num) as isize))) as i32));
        }
    }
    if ((ie_len) > (ie_len_parsed)) {
        __qdf_trace_noop_ret((((153 as i32)) as u32), ((b"More data present at the end of T2LM element\0".as_ptr()) as *const u8));
        return (((27 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 1599
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_parse_bcn_prbresp_t2lm_ie(mut t2lm_ctx: *mut wlan_t2lm_context, mut ie: *mut u8, mut frame_len: u32) -> u32 {
    let mut t2lm: wlan_t2lm_info = { let mut __init: wlan_t2lm_info = core::mem::zeroed();
__init.direction = (0 as u32);
__init };
    let mut ext_ie_hdr: *mut extn_ie_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut extn_ie_header);
    let mut retval: u32 = 0 as u32;
    let mut i: i32 = (0 as i32);
    let mut ie_len_parsed: u32 = (0 as u32);
    qdf_mem_zero((((((&raw mut (*(t2lm_ctx)).established_t2lm)) as *mut wlan_mlo_t2lm_ie)) as *mut core::ffi::c_void), (((56u64)) as u32));
    qdf_mem_zero((((((&raw mut (*(t2lm_ctx)).upcoming_t2lm)) as *mut wlan_mlo_t2lm_ie)) as *mut core::ffi::c_void), (((56u64)) as u32));
    (((*(t2lm_ctx)).established_t2lm).t2lm).direction = (((4 as i32)) as u32);
    (((*(t2lm_ctx)).upcoming_t2lm).t2lm).direction = (((4 as i32)) as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            if (((!(!(ie).is_null()))) || ((!((frame_len) != 0)))) {
                __qdf_trace_noop((((153 as i32)) as u32), ((b"ie is null or len is 0\0".as_ptr()) as *const u8));
                return (((29 as i32)) as u32);
            }
            if ((frame_len) == (ie_len_parsed)) {
                return (0 as u32);
            }
            if ((((frame_len) as u64)) < (((((ie_len_parsed) as u64)).wrapping_add((3u64))))) {
                __qdf_trace_noop((((153 as i32)) as u32), ((b"Frame length is lesser than parsed T2LM IE header length\0".as_ptr()) as *const u8));
                continue '__kf_loop_1;
            }
            ext_ie_hdr = ((ie) as *mut extn_ie_header);
            if (!(((((((core::ptr::read_unaligned(((&raw mut (*(ext_ie_hdr)).ie_id)) as *const u8)) as i32)) == ((255 as i32)))) && (((((core::ptr::read_unaligned(((&raw mut (*(ext_ie_hdr)).ie_extn_id)) as *const u8)) as i32)) == ((109 as i32))))))) {
                continue '__kf_loop_1;
            }
            { let __old = ie_len_parsed; let __nv = __old.wrapping_add(((((((core::ptr::read_unaligned(((&raw mut (*(ext_ie_hdr)).ie_len)) as *const u8)) as u64)).wrapping_add((2u64)))) as u32)); ie_len_parsed = __nv; __nv };
            if ((frame_len) < (ie_len_parsed)) {
                __qdf_trace_noop((((153 as i32)) as u32), ((b"Frame length is lesser than parsed T2LM IE length\0".as_ptr()) as *const u8));
                continue '__kf_loop_1;
            }
            (t2lm).direction = (((4 as i32)) as u32);
            retval = wlan_mlo_parse_t2lm_info(ie, (((&raw mut (t2lm))) as *mut wlan_t2lm_info));
            if (retval) != 0 {
                qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to parse the T2LM IE\0".as_ptr()) as *const u8), ((b"wlan_mlo_parse_bcn_prbresp_t2lm_ie\0".as_ptr()) as *const u8));
                return retval;
            }
            if (((!((t2lm).mapping_switch_time_present))) && (((((t2lm).expected_duration_present) as i32)) != 0)) {
                qdf_mem_copy((((((&raw mut ((*(t2lm_ctx)).established_t2lm).t2lm)) as *mut wlan_t2lm_info)) as *mut core::ffi::c_void), (((((&raw mut (t2lm))) as *mut wlan_t2lm_info)) as *const core::ffi::c_void), (((52u64)) as u32));
            } else {
                if (t2lm).mapping_switch_time_present {
                    qdf_mem_copy((((((&raw mut ((*(t2lm_ctx)).upcoming_t2lm).t2lm)) as *mut wlan_t2lm_info)) as *mut core::ffi::c_void), (((((&raw mut (t2lm))) as *mut wlan_t2lm_info)) as *const core::ffi::c_void), (((52u64)) as u32));
                }
            }
            { let __old = ie; let __nv = __old.wrapping_offset((((((core::ptr::read_unaligned(((&raw mut (*(ext_ie_hdr)).ie_len)) as *const u8)) as u64)).wrapping_add((2u64)))) as isize); ie = __nv; __nv };
        }
    }
    return (0 as u32);
}

// source line 1665
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_parse_t2lm_ie(mut t2lm: *mut wlan_t2lm_onging_negotiation_info, mut ie: *mut u8, mut frame_len: u32) -> u32 {
    let mut ext_ie_hdr: *mut extn_ie_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut extn_ie_header);
    let mut retval: u32 = 0 as u32;
    let mut dir: u32 = 0 as u32;
    let mut t2lm_info: wlan_t2lm_info = core::mem::zeroed::<wlan_t2lm_info>();
    let mut ie_len_parsed: u32 = (0 as u32);
    {
        dir = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = dir; let __nv = (__old).wrapping_add(1); dir = __nv; __old }; }
            if !(((dir) < ((((3 as i32)) as u32)))) { break '__kf_loop_1; }
            ((*((((&raw mut (*(t2lm)).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset((dir) as isize))).direction = (((4 as i32)) as u32);
        }
    }
    {
        dir = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = dir; let __nv = (__old).wrapping_add(1); dir = __nv; __old }; }
            if !(((dir) < ((((3 as i32)) as u32)))) { break '__kf_loop_2; }
            if (((!(!(ie).is_null()))) || ((!((frame_len) != 0)))) {
                qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ie is null or len is 0\0".as_ptr()) as *const u8), ((b"wlan_mlo_parse_t2lm_ie\0".as_ptr()) as *const u8));
                return (((29 as i32)) as u32);
            }
            if ((frame_len) == (ie_len_parsed)) {
                __qdf_trace_noop((((153 as i32)) as u32), ((b"Received T2LM IEs are parsed successfully\0".as_ptr()) as *const u8));
                return (0 as u32);
            }
            if ((((frame_len) as u64)) < (((((ie_len_parsed) as u64)).wrapping_add((3u64))))) {
                qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Frame length %d is lesser than parsed T2LM IE header length %zu\0".as_ptr()) as *const u8), ((b"wlan_mlo_parse_t2lm_ie\0".as_ptr()) as *const u8), frame_len, ((((ie_len_parsed) as u64)).wrapping_add((3u64))));
                return (((27 as i32)) as u32);
            }
            ext_ie_hdr = ((ie) as *mut extn_ie_header);
            if ((((((core::ptr::read_unaligned(((&raw mut (*(ext_ie_hdr)).ie_id)) as *const u8)) as i32)) == ((255 as i32)))) && (((((core::ptr::read_unaligned(((&raw mut (*(ext_ie_hdr)).ie_extn_id)) as *const u8)) as i32)) == ((109 as i32))))) {
                { let __old = ie_len_parsed; let __nv = __old.wrapping_add(((((((core::ptr::read_unaligned(((&raw mut (*(ext_ie_hdr)).ie_len)) as *const u8)) as u64)).wrapping_add((2u64)))) as u32)); ie_len_parsed = __nv; __nv };
                if ((frame_len) < (ie_len_parsed)) {
                    qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Frame length is lesser than parsed T2LM IE length\0".as_ptr()) as *const u8), ((b"wlan_mlo_parse_t2lm_ie\0".as_ptr()) as *const u8));
                    return (((27 as i32)) as u32);
                }
                qdf_mem_zero((((((&raw mut (t2lm_info))) as *mut wlan_t2lm_info)) as *mut core::ffi::c_void), (((52u64)) as u32));
                retval = wlan_mlo_parse_t2lm_info(ie, (((&raw mut (t2lm_info))) as *mut wlan_t2lm_info));
                if (((!((retval) != 0))) && ((((t2lm_info).direction) < ((((3 as i32)) as u32))))) {
                    qdf_mem_copy((((((((((&raw mut (*(t2lm)).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset(((t2lm_info).direction) as isize))) as *mut wlan_t2lm_info)) as *mut core::ffi::c_void), (((((&raw mut (t2lm_info))) as *mut wlan_t2lm_info)) as *const core::ffi::c_void), (((52u64)) as u32));
                } else {
                    qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to parse the T2LM IE\0".as_ptr()) as *const u8), ((b"wlan_mlo_parse_t2lm_ie\0".as_ptr()) as *const u8));
                    return retval;
                }
                { let __old = ie; let __nv = __old.wrapping_offset((((((core::ptr::read_unaligned(((&raw mut (*(ext_ie_hdr)).ie_len)) as *const u8)) as u64)).wrapping_add((2u64)))) as isize); ie = __nv; __nv };
            }
        }
    }
    if ((((((((*((((&raw mut (*(t2lm)).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset(((0 as i32)) as isize))).direction) == ((0 as u32)))) || (((((*((((&raw mut (*(t2lm)).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset(((1 as i32)) as isize))).direction) == ((((1 as i32)) as u32)))))) && (((((*((((&raw mut (*(t2lm)).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset(((2 as i32)) as isize))).direction) == ((((2 as i32)) as u32))))) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Both DL/UL and BIDI T2LM IEs should not be present at the same time\0".as_ptr()) as *const u8), ((b"wlan_mlo_parse_t2lm_ie\0".as_ptr()) as *const u8));
        qdf_mem_zero(((t2lm) as *mut core::ffi::c_void), (((172u64)) as u32));
        {
            dir = (0 as u32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = dir; let __nv = (__old).wrapping_add(1); dir = __nv; __old }; }
                if !(((dir) < ((((3 as i32)) as u32)))) { break '__kf_loop_3; }
                ((*((((&raw mut (*(t2lm)).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset((dir) as isize))).direction = (((4 as i32)) as u32);
            }
        }
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 1741
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_add_t2lm_info_ie(mut frm: *mut u8, mut t2lm: *mut wlan_t2lm_info, mut vdev: *mut wlan_objmgr_vdev) -> *mut u8 {
    let mut t2lm_ie: *mut wlan_ie_tid_to_link_mapping = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ie_tid_to_link_mapping);
    let mut t2lm_control: u16 = (0 as u16);
    let mut t2lm_control_field: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut link_mapping_of_tids: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tid_num: u8 = 0 as u8;
    let mut num_tids: u8 = (0 as u8);
    let mut link_mapping_presence_indicator: u8 = (0 as u8);
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut tmp_frm: *mut u8 = frm;
    t2lm_ie = ((frm) as *mut wlan_ie_tid_to_link_mapping);
    core::ptr::write_unaligned(((&raw mut (*(t2lm_ie)).elem_id)) as *mut u8, (((255 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(t2lm_ie)).elem_id_extn)) as *mut u8, (((109 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(t2lm_ie)).elem_len)) as *mut u8, (((1 as u64)) as u8));
    t2lm_control_field = (((&raw mut (*(t2lm_ie)).data)) as *mut u8);
    {
        { let __old = t2lm_control; let __nv = (__old & ((((!((3 as i32)))) as u16))); t2lm_control = __nv; __nv };
        { let __old = t2lm_control; let __nv = (__old | ((((((*(t2lm)).direction) & ((((3 as i32)) as u32)))) as u16))); t2lm_control = __nv; __nv };
    }
    {
        { let __old = t2lm_control; let __nv = (__old & ((((!((4 as i32)))) as u16))); t2lm_control = __nv; __nv };
        { let __old = t2lm_control; let __nv = (__old | ((((((((((*(t2lm)).default_link_mapping) as i32)) & ((1 as i32)))) << (((2 as i32)) as u32))) as u16))); t2lm_control = __nv; __nv };
    }
    {
        { let __old = t2lm_control; let __nv = (__old & ((((!((8 as i32)))) as u16))); t2lm_control = __nv; __nv };
        { let __old = t2lm_control; let __nv = (__old | ((((((((((*(t2lm)).mapping_switch_time_present) as i32)) & ((1 as i32)))) << (((3 as i32)) as u32))) as u16))); t2lm_control = __nv; __nv };
    }
    {
        { let __old = t2lm_control; let __nv = (__old & ((((!((16 as i32)))) as u16))); t2lm_control = __nv; __nv };
        { let __old = t2lm_control; let __nv = (__old | ((((((((((*(t2lm)).expected_duration_present) as i32)) & ((1 as i32)))) << (((4 as i32)) as u32))) as u16))); t2lm_control = __nv; __nv };
    }
    {
        { let __old = t2lm_control; let __nv = (__old & ((((!((32 as i32)))) as u16))); t2lm_control = __nv; __nv };
        { let __old = t2lm_control; let __nv = (__old | ((((((((((*(t2lm)).link_mapping_size) as i32)) & ((1 as i32)))) << (((5 as i32)) as u32))) as u16))); t2lm_control = __nv; __nv };
    }
    if (*(t2lm)).default_link_mapping {
        (*(t2lm_control_field)) = ((t2lm_control) as u8);
        { let __up = ((&raw mut (*(t2lm_ie)).elem_len)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = __old.wrapping_add((((1u64)) as u8)); core::ptr::write_unaligned(__up, __nv); __nv };
        __qdf_trace_noop_ret((((153 as i32)) as u32), ((b"T2LM IE added, default_link_mapping: %d dir:%d\0".as_ptr()) as *const u8), (((*(t2lm)).default_link_mapping) as i32), (*(t2lm)).direction);
        { let __old = frm; let __nv = __old.wrapping_offset(((4 as u64)) as isize); frm = __nv; __nv };
    } else {
        {
            tid_num = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = tid_num; let __nv = (__old).wrapping_add(1); tid_num = __nv; __old }; }
                if !(((((tid_num) as i32)) < ((8 as i32)))) { break '__kf_loop_1; }
                if ((((((*((((&raw mut (*(t2lm)).hw_link_map_tid)) as *mut u16)).wrapping_offset((tid_num) as isize))) as i32)) != 0) || (((((*((((&raw mut (*(t2lm)).ieee_link_map_tid)) as *mut u16)).wrapping_offset((tid_num) as isize))) as i32)) != 0)) {
                    { let __old = link_mapping_presence_indicator; let __nv = (__old | ((((((1 as u64)) << ((((tid_num) as i32)) as u32))) as u8))); link_mapping_presence_indicator = __nv; __nv };
                }
            }
        }
        {
            { let __old = t2lm_control; let __nv = (__old & ((((!((65280 as i32)))) as u16))); t2lm_control = __nv; __nv };
            { let __old = t2lm_control; let __nv = (__old | (((((((((link_mapping_presence_indicator) as i32)) & ((255 as i32)))) << (((8 as i32)) as u32))) as u16))); t2lm_control = __nv; __nv };
        }
        __qdf_trace_noop_ret((((153 as i32)) as u32), ((b"T2LM IE added, direction:%d link_mapping_presence_indicator:%x\0".as_ptr()) as *const u8), (*(t2lm)).direction, ((link_mapping_presence_indicator) as i32));
        (*(((t2lm_control_field) as *mut u16))) = t2lm_control;
        { let __old = frm; let __nv = __old.wrapping_offset(((5 as u64)) as isize); frm = __nv; __nv };
        { let __up = ((&raw mut (*(t2lm_ie)).elem_len)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = __old.wrapping_add((((2u64)) as u8)); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (*(t2lm)).mapping_switch_time_present {
        vdev_mlme = wlan_vdev_mlme_get_cmpt_obj(vdev);
        if (!(!(vdev_mlme).is_null())) {
            qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null vdev_mlme\0".as_ptr()) as *const u8), ((b"wlan_mlo_add_t2lm_info_ie\0".as_ptr()) as *const u8));
            return tmp_frm;
        }
        (*(((frm) as *mut u16))) = (((*(vdev_mlme)).proto).ap).mapping_switch_time;
        { let __old = frm; let __nv = __old.wrapping_offset(((2u64)) as isize); frm = __nv; __nv };
        { let __up = ((&raw mut (*(t2lm_ie)).elem_len)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = __old.wrapping_add((((2u64)) as u8)); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (*(t2lm)).expected_duration_present {
        qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((&raw mut (*(t2lm)).expected_duration)) as *mut u32)) as *const core::ffi::c_void), (((3 as u64)) as u32));
        { let __old = frm; let __nv = __old.wrapping_offset(((3 as u64)) as isize); frm = __nv; __nv };
        { let __up = ((&raw mut (*(t2lm_ie)).elem_len)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = __old.wrapping_add((((3 as u64)) as u8)); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    __qdf_trace_noop_ret((((153 as i32)) as u32), ((b"mapping_switch_time:%d expected_duration:%u\0".as_ptr()) as *const u8), (((*(t2lm)).mapping_switch_time) as i32), (*(t2lm)).expected_duration);
    if (*(t2lm)).default_link_mapping {
        return frm;
    }
    link_mapping_of_tids = frm;
    {
        tid_num = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = tid_num; let __nv = (__old).wrapping_add(1); tid_num = __nv; __old }; }
            if !(((((tid_num) as i32)) < ((8 as i32)))) { break '__kf_loop_2; }
            if (!(((*((((&raw mut (*(t2lm)).ieee_link_map_tid)) as *mut u16)).wrapping_offset((tid_num) as isize))) != 0)) {
                continue '__kf_loop_2;
            }
            if (!((*(t2lm)).link_mapping_size)) {
                (*(((link_mapping_of_tids) as *mut u16))) = (*((((&raw mut (*(t2lm)).ieee_link_map_tid)) as *mut u16)).wrapping_offset((tid_num) as isize));
                __qdf_trace_noop_ret((((153 as i32)) as u32), ((b"link mapping of TID%d is %x\0".as_ptr()) as *const u8), ((tid_num) as i32), (((*((((&raw mut (*(t2lm)).ieee_link_map_tid)) as *mut u16)).wrapping_offset((tid_num) as isize))) as i32));
                { let __old = link_mapping_of_tids; let __nv = __old.wrapping_offset(((2u64)) as isize); link_mapping_of_tids = __nv; __nv };
            } else {
                (*(link_mapping_of_tids)) = (((*((((&raw mut (*(t2lm)).ieee_link_map_tid)) as *mut u16)).wrapping_offset((tid_num) as isize))) as u8);
                __qdf_trace_noop_ret((((153 as i32)) as u32), ((b"link mapping of TID%d is %x\0".as_ptr()) as *const u8), ((tid_num) as i32), (((*((((&raw mut (*(t2lm)).ieee_link_map_tid)) as *mut u16)).wrapping_offset((tid_num) as isize))) as i32));
                { let __old = link_mapping_of_tids; let __nv = __old.wrapping_offset(((1u64)) as isize); link_mapping_of_tids = __nv; __nv };
            }
            { let __old = num_tids; let __nv = (__old).wrapping_add(1); num_tids = __nv; __old };
        }
    }
    if (!((*(t2lm)).link_mapping_size)) {
        { let __old = frm; let __nv = __old.wrapping_offset((((((num_tids) as u64)).wrapping_mul((2u64)))) as isize); frm = __nv; __nv };
        { let __up = ((&raw mut (*(t2lm_ie)).elem_len)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = __old.wrapping_add(((((((num_tids) as u64)).wrapping_mul((2u64)))) as u8)); core::ptr::write_unaligned(__up, __nv); __nv };
    } else {
        { let __old = frm; let __nv = __old.wrapping_offset((((num_tids) as u64)) as isize); frm = __nv; __nv };
        { let __up = ((&raw mut (*(t2lm_ie)).elem_len)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = __old.wrapping_add(((((num_tids) as u64)) as u8)); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    return frm;
}

// source line 1884
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_add_t2lm_ie(mut frm: *mut u8, mut t2lm: *mut wlan_t2lm_onging_negotiation_info, mut vdev: *mut wlan_objmgr_vdev) -> *mut u8 {
    let mut dir: u8 = 0 as u8;
    if (!(!(frm).is_null())) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: frm is null\0".as_ptr()) as *const u8), ((b"wlan_mlo_add_t2lm_ie\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    if (!(!(t2lm).is_null())) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: t2lm is null\0".as_ptr()) as *const u8), ((b"wlan_mlo_add_t2lm_ie\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    if ((((((((*((((&raw mut (*(t2lm)).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset(((0 as i32)) as isize))).direction) == ((0 as u32)))) || (((((*((((&raw mut (*(t2lm)).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset(((1 as i32)) as isize))).direction) == ((((1 as i32)) as u32)))))) && (((((*((((&raw mut (*(t2lm)).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset(((2 as i32)) as isize))).direction) == ((((2 as i32)) as u32))))) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Both DL/UL and BIDI T2LM IEs should not be present at the same time\0".as_ptr()) as *const u8), ((b"wlan_mlo_add_t2lm_ie\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    {
        dir = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = dir; let __nv = (__old).wrapping_add(1); dir = __nv; __old }; }
            if !(((((dir) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (*(t2lm)).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset((dir) as isize))).direction) != ((((4 as i32)) as u32))) {
                frm = wlan_mlo_add_t2lm_info_ie(frm, (((((((&raw mut (*(t2lm)).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset((dir) as isize))) as *mut wlan_t2lm_info), vdev);
            }
        }
    }
    return frm;
}

// source line 1934
unsafe extern "C" fn wlan_mlo_parse_t2lm_request_action_frame(mut t2lm: *mut wlan_t2lm_onging_negotiation_info, mut action_frm: *mut wlan_action_frame, mut frame_len: u32, mut category: u32) -> u32 {
    let mut t2lm_action_frm: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ie_len_parsed: u32 = 0 as u32;
    (*(t2lm)).category = category;
    ie_len_parsed = (((3 as u64)) as u32);
    if ((frame_len) < (ie_len_parsed)) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Action frame length %d too short\0".as_ptr()) as *const u8), ((b"wlan_mlo_parse_t2lm_request_action_frame\0".as_ptr()) as *const u8), frame_len);
        return (((16 as i32)) as u32);
    }
    t2lm_action_frm = (((action_frm) as *mut u8)).wrapping_offset(((2u64)) as isize);
    (*(t2lm)).dialog_token = (*(t2lm_action_frm));
    return wlan_mlo_parse_t2lm_ie(t2lm, (t2lm_action_frm).wrapping_offset(((1u64)) as isize), ((frame_len).wrapping_sub(ie_len_parsed)));
}

// source line 1983
unsafe extern "C" fn wlan_mlo_parse_t2lm_response_action_frame(mut t2lm: *mut wlan_t2lm_onging_negotiation_info, mut action_frm: *mut wlan_action_frame, mut frame_len: u32, mut category: u32) -> u32 {
    let mut t2lm_action_frm: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret_val: u32 = (0 as u32);
    let mut ie_len_parsed: u32 = 0 as u32;
    (*(t2lm)).category = (((2 as i32)) as u32);
    ie_len_parsed = (((5 as u64)) as u32);
    if ((frame_len) < (ie_len_parsed)) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Action frame length %d too short\0".as_ptr()) as *const u8), ((b"wlan_mlo_parse_t2lm_response_action_frame\0".as_ptr()) as *const u8), frame_len);
        return (((16 as i32)) as u32);
    }
    t2lm_action_frm = (((action_frm) as *mut u8)).wrapping_offset(((2u64)) as isize);
    (*(t2lm)).dialog_token = (*(t2lm_action_frm));
    (*(t2lm)).t2lm_resp_type = (((*((((t2lm_action_frm).wrapping_offset(((1u64)) as isize)) as *mut u16)))) as u32);
    if (((*(t2lm)).t2lm_resp_type) == ((((134 as i32)) as u32))) {
        { let __old = t2lm_action_frm; let __nv = __old.wrapping_offset(((3 as u64)) as isize); t2lm_action_frm = __nv; __nv };
        ret_val = wlan_mlo_parse_t2lm_ie(t2lm, t2lm_action_frm, ((frame_len).wrapping_sub(ie_len_parsed)));
    }
    return ret_val;
}

// source line 2030
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_parse_t2lm_action_frame(mut t2lm: *mut wlan_t2lm_onging_negotiation_info, mut action_frm: *mut wlan_action_frame, mut frame_len: u32, mut category: u32) -> i32 {
    let mut ret_val: u32 = (0 as u32);
    match ((category) as i128) {
        1 => '__kf_sw_1: {
            {
                ret_val = wlan_mlo_parse_t2lm_request_action_frame(t2lm, action_frm, frame_len, category);
                return qdf_status_to_os_return(ret_val);
            }
        },
        2 => '__kf_sw_1: {
            {
                ret_val = wlan_mlo_parse_t2lm_response_action_frame(t2lm, action_frm, frame_len, category);
                return qdf_status_to_os_return(ret_val);
            }
        },
        3 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid category:%d\0".as_ptr()) as *const u8), ((b"wlan_mlo_parse_t2lm_action_frame\0".as_ptr()) as *const u8), category);
        },
    }
    return ((ret_val) as i32);
}

// source line 2074
unsafe extern "C" fn wlan_mlo_add_t2lm_request_action_frame(mut frm: *mut u8, mut args: *mut wlan_action_frame_args, mut buf: *mut u8, mut category: u32) -> *mut u8 {
    (*({ let __old = frm; let __nv = (__old).wrapping_offset(1); frm = __nv; __old })) = (*(args)).category;
    (*({ let __old = frm; let __nv = (__old).wrapping_offset(1); frm = __nv; __old })) = (*(args)).action;
    (*({ let __old = frm; let __nv = (__old).wrapping_offset(1); frm = __nv; __old })) = (((*(args)).arg1) as u8);
    qdf_trace_msg((((153 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: T2LM request frame: category:%d action:%d dialog_token:%d\0".as_ptr()) as *const u8), ((b"wlan_mlo_add_t2lm_request_action_frame\0".as_ptr()) as *const u8), (((*(args)).category) as i32), (((*(args)).action) as i32), (*(args)).arg1);
    return wlan_mlo_add_t2lm_ie(frm, ((((buf) as *mut core::ffi::c_void)) as *mut wlan_t2lm_onging_negotiation_info), (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev));
}

// source line 2089
unsafe extern "C" fn wlan_mlo_add_t2lm_response_action_frame(mut frm: *mut u8, mut args: *mut wlan_action_frame_args, mut buf: *mut u8, mut category: u32) -> *mut u8 {
    (*({ let __old = frm; let __nv = (__old).wrapping_offset(1); frm = __nv; __old })) = (*(args)).category;
    (*({ let __old = frm; let __nv = (__old).wrapping_offset(1); frm = __nv; __old })) = (*(args)).action;
    (*({ let __old = frm; let __nv = (__old).wrapping_offset(1); frm = __nv; __old })) = (((*(args)).arg1) as u8);
    (*(((frm) as *mut u16))) = (((*(args)).arg2) as u16);
    { let __old = frm; let __nv = __old.wrapping_offset(((2u64)) as isize); frm = __nv; __nv };
    qdf_trace_msg((((153 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: T2LM response frame: category:%d action:%d dialog_token:%d status_code:%d\0".as_ptr()) as *const u8), ((b"wlan_mlo_add_t2lm_response_action_frame\0".as_ptr()) as *const u8), (((*(args)).category) as i32), (((*(args)).action) as i32), (*(args)).arg1, (*(args)).arg2);
    if (((*(args)).arg2) == ((((134 as i32)) as u32))) {
        frm = wlan_mlo_add_t2lm_ie(frm, ((((buf) as *mut core::ffi::c_void)) as *mut wlan_t2lm_onging_negotiation_info), (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev));
    }
    return frm;
}

// source line 2111
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_add_t2lm_action_frame(mut frm: *mut u8, mut args: *mut wlan_action_frame_args, mut buf: *mut u8, mut category: u32) -> *mut u8 {
    match ((category) as i128) {
        1 => '__kf_sw_1: {
            return wlan_mlo_add_t2lm_request_action_frame(frm, args, buf, category);
        },
        2 => '__kf_sw_1: {
            return wlan_mlo_add_t2lm_response_action_frame(frm, args, buf, category);
        },
        3 => '__kf_sw_1: {
            (*({ let __old = frm; let __nv = (__old).wrapping_offset(1); frm = __nv; __old })) = (*(args)).category;
            (*({ let __old = frm; let __nv = (__old).wrapping_offset(1); frm = __nv; __old })) = (*(args)).action;
            return frm;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid category:%d\0".as_ptr()) as *const u8), ((b"wlan_mlo_add_t2lm_action_frame\0".as_ptr()) as *const u8), category);
        },
    }
    return frm;
}

// source line 2143
unsafe extern "C" fn wlan_mlo_t2lm_handle_mapping_switch_time_expiry(mut t2lm_ctx: *mut wlan_t2lm_context, mut vdev: *mut wlan_objmgr_vdev) {
    let mut t2lm: *mut wlan_t2lm_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_t2lm_info);
    __qdf_trace_noop((((153 as i32)) as u32), ((b"Mapping switch time expired for vdev_id:%d \0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
    qdf_mem_copy((((((&raw mut (*(t2lm_ctx)).established_t2lm)) as *mut wlan_mlo_t2lm_ie)) as *mut core::ffi::c_void), (((((&raw mut (*(t2lm_ctx)).upcoming_t2lm)) as *mut wlan_mlo_t2lm_ie)) as *const core::ffi::c_void), (((56u64)) as u32));
    (((*(t2lm_ctx)).established_t2lm).t2lm).mapping_switch_time_present = ((0 as i32)) != 0;
    (((*(t2lm_ctx)).established_t2lm).t2lm).mapping_switch_time = (0 as u16);
    t2lm = (((&raw mut ((*(t2lm_ctx)).established_t2lm).t2lm)) as *mut wlan_t2lm_info);
    __qdf_trace_noop((((153 as i32)) as u32), ((b"Established mapping: disabled_link_bitmap:%x dir:%d default_map:%d MSTP:%d EDP:%d MST:%d ED:%d ieee_link_map:%x hw_link_map:%x\0".as_ptr()) as *const u8), ((((*(t2lm_ctx)).established_t2lm).disabled_link_bitmap) as i32), (*(t2lm)).direction, (((*(t2lm)).default_link_mapping) as i32), (((*(t2lm)).mapping_switch_time_present) as i32), (((*(t2lm)).expected_duration_present) as i32), (((*(t2lm)).mapping_switch_time) as i32), (*(t2lm)).expected_duration, (((*((((&raw mut (*(t2lm)).ieee_link_map_tid)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (*(t2lm)).hw_link_map_tid)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32));
    qdf_mem_zero((((((&raw mut (*(t2lm_ctx)).upcoming_t2lm)) as *mut wlan_mlo_t2lm_ie)) as *mut core::ffi::c_void), (((56u64)) as u32));
    (((*(t2lm_ctx)).upcoming_t2lm).t2lm).direction = (((4 as i32)) as u32);
}

// source line 2179
unsafe extern "C" fn wlan_mlo_t2lm_handle_expected_duration_expiry(mut t2lm_ctx: *mut wlan_t2lm_context, mut vdev: *mut wlan_objmgr_vdev) {
    __qdf_trace_noop((((153 as i32)) as u32), ((b"Expected duration expired for vdev_id:%d \0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
    if (((*(t2lm_ctx)).upcoming_t2lm).t2lm).mapping_switch_time_present {
        wlan_mlo_t2lm_handle_mapping_switch_time_expiry(t2lm_ctx, vdev);
        return;
    }
    qdf_mem_zero((((((&raw mut (*(t2lm_ctx)).established_t2lm)) as *mut wlan_mlo_t2lm_ie)) as *mut core::ffi::c_void), (((56u64)) as u32));
    (((*(t2lm_ctx)).established_t2lm).t2lm).direction = (((2 as i32)) as u32);
    (((*(t2lm_ctx)).established_t2lm).t2lm).default_link_mapping = ((1 as i32)) != 0;
    ((*(t2lm_ctx)).established_t2lm).disabled_link_bitmap = (0 as u16);
    (((*(t2lm_ctx)).established_t2lm).t2lm).link_mapping_size = ((0 as i32)) != 0;
    __qdf_trace_noop((((153 as i32)) as u32), ((b"Set established mapping to default mapping\0".as_ptr()) as *const u8));
    wlan_clear_peer_level_tid_to_link_mapping(vdev);
}

// source line 2212
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_vdev_tid_to_link_map_event(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut mlo_vdev_host_tid_to_link_map_resp) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut t2lm_ctx: *mut wlan_t2lm_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_t2lm_context);
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (*(event)).vdev_id, (((90 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null vdev\0".as_ptr()) as *const u8), ((b"wlan_mlo_vdev_tid_to_link_map_event\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(!((*(vdev)).mlo_dev_ctx).is_null())) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null mlo_dev_ctx\0".as_ptr()) as *const u8), ((b"wlan_mlo_vdev_tid_to_link_map_event\0".as_ptr()) as *const u8));
        mlo_release_vdev_ref(vdev);
        return (((29 as i32)) as u32);
    }
    vdev_mlme = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(vdev_mlme).is_null())) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null vdev_mlme\0".as_ptr()) as *const u8), ((b"wlan_mlo_vdev_tid_to_link_map_event\0".as_ptr()) as *const u8));
        mlo_release_vdev_ref(vdev);
        return (((16 as i32)) as u32);
    }
    t2lm_ctx = (((&raw mut (*((*(vdev)).mlo_dev_ctx)).t2lm_ctx)) as *mut wlan_t2lm_context);
    __qdf_trace_noop((((153 as i32)) as u32), ((b"psoc_id:%d vdev_id:%d status:%d\0".as_ptr()) as *const u8), ((wlan_psoc_get_id(psoc)) as i32), (((*(event)).vdev_id) as i32), (*(event)).status);
    t2lm_dev_lock_acquire(t2lm_ctx);
    match (((*(event)).status) as i128) {
        0 => '__kf_sw_1: {
            if (((*(t2lm_ctx)).upcoming_t2lm).t2lm).mapping_switch_time_present {
                (((*(vdev_mlme)).proto).ap).mapping_switch_time = (((((((*(event)).mapping_switch_tsf) & ((((67107840 as i32)) as u32)))) >> (((10 as i32)) as u32))) as u16);
            }
            __qdf_trace_noop((((153 as i32)) as u32), ((b"vdev_id:%d updated mapping switch time:%d\0".as_ptr()) as *const u8), (((*(event)).vdev_id) as i32), (((((*(vdev_mlme)).proto).ap).mapping_switch_time) as i32));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (((*(vdev_mlme)).proto).ap).mapping_switch_time = (0 as u16);
            wlan_mlo_t2lm_handle_mapping_switch_time_expiry(t2lm_ctx, vdev);
            wlan_mlo_dev_t2lm_notify_link_update(vdev, (((&raw mut ((*(t2lm_ctx)).established_t2lm).t2lm)) as *mut wlan_t2lm_info));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            wlan_mlo_t2lm_handle_expected_duration_expiry(t2lm_ctx, vdev);
            wlan_mlo_dev_t2lm_notify_link_update(vdev, (((&raw mut ((*(t2lm_ctx)).established_t2lm).t2lm)) as *mut wlan_t2lm_info));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid status\0".as_ptr()) as *const u8), ((b"wlan_mlo_vdev_tid_to_link_map_event\0".as_ptr()) as *const u8));
        },
    }
    t2lm_dev_lock_release(t2lm_ctx);
    mlo_release_vdev_ref(vdev);
    return (0 as u32);
}

// source line 2288
unsafe extern "C" fn wlan_send_t2lm_info(mut vdev: *mut wlan_objmgr_vdev, mut t2lm: *mut wlan_t2lm_info, mut mlo_tx_ops: *mut wlan_lmac_if_mlo_tx_ops) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    if (!(wlan_vdev_mlme_is_mlo_vdev(vdev))) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is not MLO vdev\0".as_ptr()) as *const u8), ((b"wlan_send_t2lm_info\0".as_ptr()) as *const u8));
        return status;
    }
    status = (((*(mlo_tx_ops)).send_tid_to_link_mapping).unwrap_unchecked())(vdev, t2lm);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send T2LM command to FW\0".as_ptr()) as *const u8), ((b"wlan_send_t2lm_info\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 2348
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_send_tid_to_link_mapping(mut vdev: *mut wlan_objmgr_vdev, mut t2lm: *mut wlan_t2lm_info) -> u32 {
    let mut mlo_tx_ops: *mut wlan_lmac_if_mlo_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlo_tx_ops);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = (((16 as i32)) as u32);
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"wlan_send_tid_to_link_mapping\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    mlo_tx_ops = (((&raw mut (*(((*(psoc)).soc_cb).tx_ops)).mlo_ops)) as *mut wlan_lmac_if_mlo_tx_ops);
    if (!(!(mlo_tx_ops).is_null())) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is null!\0".as_ptr()) as *const u8), ((b"wlan_send_tid_to_link_mapping\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(((*(mlo_tx_ops)).send_tid_to_link_mapping).is_some())) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: send_tid_to_link_mapping is null\0".as_ptr()) as *const u8), ((b"wlan_send_tid_to_link_mapping\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    status = wlan_send_t2lm_info(vdev, t2lm, mlo_tx_ops);
    return status;
}

// source line 2385
unsafe extern "C" fn wlan_get_vdev_t2lm_mapping_status(mut vdev: *mut wlan_objmgr_vdev, mut t2lm: *mut wlan_t2lm_info) -> u32 {
    let mut t2lm_ctx: *mut wlan_t2lm_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_t2lm_context);
    let mut i: i32 = (0 as i32);
    t2lm_ctx = (((&raw mut (*((*(vdev)).mlo_dev_ctx)).t2lm_ctx)) as *mut wlan_t2lm_context);
    t2lm_dev_lock_acquire(t2lm_ctx);
    qdf_mem_copy(((((((t2lm).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize))) as *mut wlan_t2lm_info)) as *mut core::ffi::c_void), (((((&raw mut ((*(t2lm_ctx)).established_t2lm).t2lm)) as *mut wlan_t2lm_info)) as *const core::ffi::c_void), (((52u64)) as u32));
    t2lm_dev_lock_release(t2lm_ctx);
    return (0 as u32);
}

// source line 2409
unsafe extern "C" fn wlan_get_peer_t2lm_mapping_status(mut peer: *mut wlan_objmgr_peer, mut t2lm: *mut wlan_t2lm_info) -> u32 {
    let mut dir: u32 = (((4 as i32)) as u32);
    let mut ml_peer: *mut wlan_mlo_peer_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
    let mut t2lm_req: *mut wlan_prev_t2lm_negotiated_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_prev_t2lm_negotiated_info);
    let mut i: i32 = (0 as i32);
    ml_peer = (*(peer)).mlo_peer_ctx;
    if (!(!(ml_peer).is_null())) {
        return (((16 as i32)) as u32);
    }
    t2lm_req = (((&raw mut ((*(ml_peer)).t2lm_policy).t2lm_negotiated_info)) as *mut wlan_prev_t2lm_negotiated_info);
    if ((((((((*((((&raw mut (*(t2lm_req)).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset(((0 as i32)) as isize))).direction) == ((0 as u32)))) || (((((*((((&raw mut (*(t2lm_req)).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset(((1 as i32)) as isize))).direction) == ((((1 as i32)) as u32)))))) && (((((*((((&raw mut (*(t2lm_req)).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset(((2 as i32)) as isize))).direction) == ((((2 as i32)) as u32))))) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Both DL/UL and BIDI T2LM IEs should not be present at the same time\0".as_ptr()) as *const u8), ((b"wlan_get_peer_t2lm_mapping_status\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    {
        dir = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = dir; let __nv = (__old).wrapping_add(1); dir = __nv; __old }; }
            if !(((dir) < ((((3 as i32)) as u32)))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (*(t2lm_req)).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset((dir) as isize))).direction) != ((((4 as i32)) as u32))) {
                qdf_mem_copy(((((((t2lm).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize))) as *mut wlan_t2lm_info)) as *mut core::ffi::c_void), (((((((((&raw mut (*(t2lm_req)).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset((dir) as isize))) as *mut wlan_t2lm_info)) as *const core::ffi::c_void), (((52u64)) as u32));
            }
        }
    }
    if ((i) == ((0 as i32))) {
        return (((13 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 2445
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_t2lm_mapping_status(mut vdev: *mut wlan_objmgr_vdev, mut t2lm: *mut wlan_t2lm_info) -> u32 {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut status: u32 = 0 as u32;
    '__lbl_peer_release: {
        status = (((16 as i32)) as u32);
        peer = wlan_objmgr_vdev_try_get_bsspeer(vdev, (((90 as i32)) as u32));
        if (!(!(peer).is_null())) {
            qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer not found\0".as_ptr()) as *const u8), ((b"wlan_get_t2lm_mapping_status\0".as_ptr()) as *const u8));
            return (((29 as i32)) as u32);
        }
        status = wlan_get_peer_t2lm_mapping_status(peer, t2lm);
        if (((0 as u32)) == (status)) {
            __qdf_trace_noop((((153 as i32)) as u32), ((b"peer level T2LM info\0".as_ptr()) as *const u8));
            break '__lbl_peer_release;
        }
        __qdf_trace_noop((((153 as i32)) as u32), ((b"vdev level T2LM info\0".as_ptr()) as *const u8));
        status = wlan_get_vdev_t2lm_mapping_status(vdev, t2lm);
    } // label: peer_release
    wlan_objmgr_peer_release_ref(peer, (((90 as i32)) as u32));
    return status;
    0 as u32
}

// source line 2473
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_send_peer_level_tid_to_link_mapping(mut vdev: *mut wlan_objmgr_vdev, mut peer: *mut wlan_objmgr_peer) -> u32 {
    let mut dir: u8 = 0 as u8;
    let mut idx: u8 = (0 as u8);
    let mut ml_peer: *mut wlan_mlo_peer_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
    let mut t2lm_info: *mut wlan_t2lm_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_t2lm_info);
    let mut status: u32 = (((29 as i32)) as u32);
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer is null\0".as_ptr()) as *const u8), ((b"wlan_send_peer_level_tid_to_link_mapping\0".as_ptr()) as *const u8));
        return status;
    }
    ml_peer = (*(peer)).mlo_peer_ctx;
    if (!(!(ml_peer).is_null())) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ml peer is null\0".as_ptr()) as *const u8), ((b"wlan_send_peer_level_tid_to_link_mapping\0".as_ptr()) as *const u8));
        return status;
    }
    {
        dir = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = dir; let __nv = (__old).wrapping_add(1); dir = __nv; __old }; }
            if !(((((dir) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            t2lm_info = (((((((&raw mut (((*(ml_peer)).t2lm_policy).t2lm_negotiated_info).t2lm_info)) as *mut wlan_t2lm_info)).wrapping_offset((dir) as isize))) as *mut wlan_t2lm_info);
            if ((!(t2lm_info).is_null()) && ((((*(t2lm_info)).direction) != ((((4 as i32)) as u32))))) {
                __qdf_trace_noop((((153 as i32)) as u32), ((b"send peer-level mapping to FW for dir: %d\0".as_ptr()) as *const u8), ((dir) as i32));
                wlan_mlo_dev_t2lm_notify_link_update(vdev, t2lm_info);
                status = wlan_send_tid_to_link_mapping(vdev, t2lm_info);
                { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
            }
        }
    }
    if (!((idx) != 0)) {
        __qdf_trace_noop((((153 as i32)) as u32), ((b"No peer-level mapping present\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 2513
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_clear_peer_level_tid_to_link_mapping(mut vdev: *mut wlan_objmgr_vdev) {
    let mut peer: *mut wlan_objmgr_peer = wlan_objmgr_vdev_try_get_bsspeer(vdev, (((90 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer not found\0".as_ptr()) as *const u8), ((b"wlan_clear_peer_level_tid_to_link_mapping\0".as_ptr()) as *const u8));
        return;
    }
    wlan_t2lm_clear_peer_negotiation(peer);
    wlan_objmgr_peer_release_ref(peer, (((90 as i32)) as u32));
}

// source line 2530
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_t2lm_timer_expiry_handler(mut arg: *mut __qdf_hrtimer_data_internal_t) -> u32 {
    let mut timer_ctx: *mut wlan_t2lm_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_t2lm_timer);
    let mut t2lm_ctx: *mut wlan_t2lm_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_t2lm_context);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    timer_ctx = { {
}
(((((((arg) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_t2lm_timer) };
    (*(timer_ctx)).timer_started = ((0 as i32)) != 0;
    (*(timer_ctx)).timer_interval = (0 as u32);
    (*(timer_ctx)).timer_out_time = (0 as u32);
    t2lm_ctx = (*(timer_ctx)).t2lm_ctx;
    vdev = mlo_get_first_active_vdev_by_ml_dev_ctx((*(t2lm_ctx)).mlo_dev_ctx);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null vdev\0".as_ptr()) as *const u8), ((b"wlan_mlo_t2lm_timer_expiry_handler\0".as_ptr()) as *const u8));
        mlo_t2lm_reset_established_and_upcoming_mapping((*(t2lm_ctx)).mlo_dev_ctx);
        return (0 as u32);
    }
    if (((*(t2lm_ctx)).established_t2lm).t2lm).expected_duration_present {
        wlan_mlo_t2lm_handle_expected_duration_expiry(t2lm_ctx, vdev);
        wlan_mlo_dev_t2lm_notify_link_update(vdev, (((&raw mut ((*(t2lm_ctx)).established_t2lm).t2lm)) as *mut wlan_t2lm_info));
        wlan_send_tid_to_link_mapping(vdev, (((&raw mut ((*(t2lm_ctx)).established_t2lm).t2lm)) as *mut wlan_t2lm_info));
        wlan_handle_t2lm_timer(vdev);
    } else {
        if (((*(t2lm_ctx)).upcoming_t2lm).t2lm).mapping_switch_time_present {
            wlan_mlo_t2lm_handle_mapping_switch_time_expiry(t2lm_ctx, vdev);
            wlan_mlo_dev_t2lm_notify_link_update(vdev, (((&raw mut ((*(t2lm_ctx)).established_t2lm).t2lm)) as *mut wlan_t2lm_info));
            wlan_send_tid_to_link_mapping(vdev, (((&raw mut ((*(t2lm_ctx)).established_t2lm).t2lm)) as *mut wlan_t2lm_info));
            wlan_handle_t2lm_timer(vdev);
        }
    }
    mlo_release_vdev_ref(vdev);
    return (0 as u32);
}

// source line 2699
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_t2lm_timer_init(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut t2lm_timer: *mut wlan_t2lm_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_t2lm_timer);
    if (((!(!(vdev).is_null()))) || ((!(!((*(vdev)).mlo_dev_ctx).is_null())))) {
        return (((16 as i32)) as u32);
    }
    t2lm_timer = (((&raw mut ((*((*(vdev)).mlo_dev_ctx)).t2lm_ctx).t2lm_timer)) as *mut wlan_t2lm_timer);
    if (!(!(t2lm_timer).is_null())) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: t2lm timer ctx is null\0".as_ptr()) as *const u8), ((b"wlan_mlo_t2lm_timer_init\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    t2lm_dev_lock_create((((&raw mut (*((*(vdev)).mlo_dev_ctx)).t2lm_ctx)) as *mut wlan_t2lm_context));
    t2lm_dev_lock_acquire((((&raw mut (*((*(vdev)).mlo_dev_ctx)).t2lm_ctx)) as *mut wlan_t2lm_context));
    qdf_hrtimer_init((((&raw mut (*(t2lm_timer)).t2lm_timer)) as *mut __qdf_hrtimer_data_internal_t), Some(wlan_mlo_t2lm_timer_expiry_handler), (((1 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
    (*(t2lm_timer)).timer_started = ((0 as i32)) != 0;
    (*(t2lm_timer)).timer_interval = (0 as u32);
    (*(t2lm_timer)).timer_out_time = (0 as u32);
    t2lm_dev_lock_release((((&raw mut (*((*(vdev)).mlo_dev_ctx)).t2lm_ctx)) as *mut wlan_t2lm_context));
    return (0 as u32);
}

// source line 2728
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_t2lm_timer_start(mut vdev: *mut wlan_objmgr_vdev, mut interval: u32) -> u32 {
    let mut t2lm_timer: *mut wlan_t2lm_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_t2lm_timer);
    let mut t2lm_ctx: *mut wlan_t2lm_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_t2lm_context);
    let mut target_out_time: u32 = 0 as u32;
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    if (!((interval) != 0)) {
        __qdf_trace_noop((((153 as i32)) as u32), ((b"Timer interval is 0\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(!(vdev).is_null())) {
        return (((29 as i32)) as u32);
    }
    mlo_dev_ctx = wlan_vdev_get_mlo_dev_ctx(vdev);
    if (!(!(mlo_dev_ctx).is_null())) {
        return (((29 as i32)) as u32);
    }
    t2lm_ctx = (((&raw mut (*(mlo_dev_ctx)).t2lm_ctx)) as *mut wlan_t2lm_context);
    t2lm_timer = (((&raw mut ((*((*(vdev)).mlo_dev_ctx)).t2lm_ctx).t2lm_timer)) as *mut wlan_t2lm_timer);
    if (!(!(t2lm_timer).is_null())) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: t2lm timer ctx is null\0".as_ptr()) as *const u8), ((b"wlan_mlo_t2lm_timer_start\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    interval = { let __a: u32 = ((interval).wrapping_mul((((1024 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    target_out_time = qdf_system_ticks_to_msecs(qdf_system_ticks());
    { let __old = target_out_time; let __nv = __old.wrapping_add(interval); target_out_time = __nv; __nv };
    __qdf_trace_noop((((153 as i32)) as u32), ((b"earlier timer @%u ms out, new @%u ms out\0".as_ptr()) as *const u8), (*(t2lm_timer)).timer_out_time, target_out_time);
    if ((((*(t2lm_timer)).timer_out_time) != 0) && (((((target_out_time) > ((*(t2lm_timer)).timer_out_time))) || ((((((*(t2lm_timer)).timer_out_time).wrapping_sub(target_out_time))) < ((((98 as i32)) as u32))))))) {
        return (((29 as i32)) as u32);
    }
    if (*(t2lm_timer)).timer_started {
        qdf_hrtimer_cancel((((&raw mut (*(t2lm_timer)).t2lm_timer)) as *mut __qdf_hrtimer_data_internal_t));
    }
    __qdf_trace_noop((((153 as i32)) as u32), ((b"t2lm timer started with interval %d ms\0".as_ptr()) as *const u8), interval);
    (*(t2lm_timer)).timer_interval = interval;
    (*(t2lm_timer)).timer_started = ((1 as i32)) != 0;
    (*(t2lm_timer)).timer_out_time = target_out_time;
    qdf_hrtimer_start((((&raw mut (*(t2lm_timer)).t2lm_timer)) as *mut __qdf_hrtimer_data_internal_t), qdf_time_ms_to_ktime((((*(t2lm_timer)).timer_interval) as u64)), (((1 as i32)) as u32));
    return (0 as u32);
}

// source line 2785
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_t2lm_timer_stop(mut t2lm_timer: *mut wlan_t2lm_timer) {
    if (!((*(t2lm_timer)).timer_started)) {
        return;
    }
    qdf_hrtimer_cancel((((&raw mut (*(t2lm_timer)).t2lm_timer)) as *mut __qdf_hrtimer_data_internal_t));
    (*(t2lm_timer)).timer_started = ((0 as i32)) != 0;
    (*(t2lm_timer)).timer_interval = (0 as u32);
    (*(t2lm_timer)).timer_out_time = (0 as u32);
}

// source line 2797
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_t2lm_timer_stop(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut t2lm_timer: *mut wlan_t2lm_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_t2lm_timer);
    if (((!(!(vdev).is_null()))) || ((!(!((*(vdev)).mlo_dev_ctx).is_null())))) {
        return (((29 as i32)) as u32);
    }
    t2lm_timer = (((&raw mut ((*((*(vdev)).mlo_dev_ctx)).t2lm_ctx).t2lm_timer)) as *mut wlan_t2lm_timer);
    if (!(!(t2lm_timer).is_null())) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: t2lm timer ctx is null\0".as_ptr()) as *const u8), ((b"wlan_mlo_t2lm_timer_stop\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    wlan_t2lm_timer_stop(t2lm_timer);
    return (0 as u32);
}

// source line 2815
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_handle_t2lm_timer(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut t2lm_ctx: *mut wlan_t2lm_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_t2lm_context);
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut status: u32 = (0 as u32);
    if (((!(!(vdev).is_null()))) || ((!(!((*(vdev)).mlo_dev_ctx).is_null())))) {
        return (((29 as i32)) as u32);
    }
    t2lm_ctx = (((&raw mut (*((*(vdev)).mlo_dev_ctx)).t2lm_ctx)) as *mut wlan_t2lm_context);
    vdev_mlme = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(vdev_mlme).is_null())) {
        return (((16 as i32)) as u32);
    }
    if (((*(t2lm_ctx)).established_t2lm).t2lm).expected_duration_present {
        if (((((*(t2lm_ctx)).established_t2lm).t2lm).expected_duration) == ((((16777215 as i32)) as u32))) {
            return status;
        }
        status = wlan_mlo_t2lm_timer_start(vdev, (((*(t2lm_ctx)).established_t2lm).t2lm).expected_duration);
    } else {
        if (((*(t2lm_ctx)).upcoming_t2lm).t2lm).mapping_switch_time_present {
            status = wlan_mlo_t2lm_timer_start(vdev, (((((*(t2lm_ctx)).upcoming_t2lm).t2lm).mapping_switch_time) as u32));
        }
    }
    return status;
}

// source line 2857
unsafe extern "C" fn wlan_update_mapping_switch_time_expected_dur(mut vdev: *mut wlan_objmgr_vdev, mut rx_t2lm: *mut wlan_t2lm_context, mut tsf: u64) -> u32 {
    let mut t2lm_ctx: *mut wlan_t2lm_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_t2lm_context);
    let mut tsf_bit25_10: u16 = 0 as u16;
    let mut ms_time: u16 = 0 as u16;
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    if (!(!(vdev).is_null())) {
        return (((29 as i32)) as u32);
    }
    mlo_dev_ctx = wlan_vdev_get_mlo_dev_ctx(vdev);
    if (!(!(mlo_dev_ctx).is_null())) {
        return (((29 as i32)) as u32);
    }
    tsf_bit25_10 = ((((((tsf) & ((((67107840 as i32)) as u64)))) >> (((10 as i32)) as u32))) as u16);
    t2lm_ctx = (((&raw mut (*(mlo_dev_ctx)).t2lm_ctx)) as *mut wlan_t2lm_context);
    t2lm_dev_lock_acquire(t2lm_ctx);
    if ((((((((((*(t2lm_ctx)).established_t2lm).t2lm).expected_duration_present) as i32)) != 0) && (((((((*(rx_t2lm)).established_t2lm).t2lm).expected_duration_present) as i32)) != 0))) && ((((((*(rx_t2lm)).established_t2lm).t2lm).expected_duration) < ((((*(t2lm_ctx)).established_t2lm).t2lm).expected_duration)))) {
        if (!((qdf_mem_cmp((((((&raw mut (((*(t2lm_ctx)).established_t2lm).t2lm).ieee_link_map_tid)) as *mut u16)) as *const core::ffi::c_void), (((((&raw mut (((*(rx_t2lm)).established_t2lm).t2lm).ieee_link_map_tid)) as *mut u16)) as *const core::ffi::c_void), (16 as u64))) != 0)) {
            (((*(t2lm_ctx)).established_t2lm).t2lm).expected_duration = (((*(rx_t2lm)).established_t2lm).t2lm).expected_duration;
        }
    } else {
        if ((((((((*(rx_t2lm)).established_t2lm).t2lm).expected_duration_present) as i32)) != 0) && ((!((((*(rx_t2lm)).established_t2lm).t2lm).mapping_switch_time_present)))) {
            if (!((qdf_mem_cmp((((((&raw mut (((*(t2lm_ctx)).established_t2lm).t2lm).ieee_link_map_tid)) as *mut u16)) as *const core::ffi::c_void), (((((&raw mut (((*(rx_t2lm)).established_t2lm).t2lm).ieee_link_map_tid)) as *mut u16)) as *const core::ffi::c_void), (16 as u64))) != 0)) {
                __qdf_trace_noop((((153 as i32)) as u32), ((b"T2LM mapping is already configured\0".as_ptr()) as *const u8));
                t2lm_dev_lock_release(t2lm_ctx);
                return (((6 as i32)) as u32);
            }
            qdf_mem_copy((((((&raw mut ((*(t2lm_ctx)).established_t2lm).t2lm)) as *mut wlan_t2lm_info)) as *mut core::ffi::c_void), (((((&raw mut ((*(rx_t2lm)).established_t2lm).t2lm)) as *mut wlan_t2lm_info)) as *const core::ffi::c_void), (((52u64)) as u32));
            wlan_mlo_dev_t2lm_notify_link_update(vdev, (((&raw mut ((*(t2lm_ctx)).established_t2lm).t2lm)) as *mut wlan_t2lm_info));
            wlan_clear_peer_level_tid_to_link_mapping(vdev);
            wlan_send_tid_to_link_mapping(vdev, (((&raw mut ((*(t2lm_ctx)).established_t2lm).t2lm)) as *mut wlan_t2lm_info));
        }
    }
    if (((*(rx_t2lm)).upcoming_t2lm).t2lm).mapping_switch_time_present {
        if (!((qdf_mem_cmp((((((&raw mut (((*(t2lm_ctx)).established_t2lm).t2lm).ieee_link_map_tid)) as *mut u16)) as *const core::ffi::c_void), (((((&raw mut (((*(rx_t2lm)).upcoming_t2lm).t2lm).ieee_link_map_tid)) as *mut u16)) as *const core::ffi::c_void), (16 as u64))) != 0)) {
            __qdf_trace_noop((((153 as i32)) as u32), ((b"Ongoing mapping is already established\0".as_ptr()) as *const u8));
            t2lm_dev_lock_release(t2lm_ctx);
            return (((6 as i32)) as u32);
        }
        qdf_mem_copy((((((&raw mut ((*(t2lm_ctx)).upcoming_t2lm).t2lm)) as *mut wlan_t2lm_info)) as *mut core::ffi::c_void), (((((&raw mut ((*(rx_t2lm)).upcoming_t2lm).t2lm)) as *mut wlan_t2lm_info)) as *const core::ffi::c_void), (((52u64)) as u32));
        ms_time = (((*(t2lm_ctx)).upcoming_t2lm).t2lm).mapping_switch_time;
        if ((((ms_time) as i32)) > (((tsf_bit25_10) as i32))) {
            (((*(t2lm_ctx)).upcoming_t2lm).t2lm).mapping_switch_time = ((((((((ms_time) as i32)).wrapping_sub(((tsf_bit25_10) as i32)))).wrapping_sub((294 as i32)))) as u16);
        } else {
            (((*(t2lm_ctx)).upcoming_t2lm).t2lm).mapping_switch_time = (((((((65535 as i32)).wrapping_sub(((((tsf_bit25_10) as i32)).wrapping_sub(((ms_time) as i32)))))).wrapping_sub((294 as i32)))) as u16);
        }
    }
    t2lm_dev_lock_release(t2lm_ctx);
    return (0 as u32);
}

// source line 2945
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_process_bcn_prbrsp_t2lm_ie(mut vdev: *mut wlan_objmgr_vdev, mut rx_t2lm_ie: *mut wlan_t2lm_context, mut tsf: u64) -> u32 {
    let mut t2lm_ctx: *mut wlan_t2lm_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_t2lm_context);
    let mut status: u32 = 0 as u32;
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    if (!(wlan_cm_is_vdev_connected(vdev))) {
        return (0 as u32);
    }
    if (!(!(vdev).is_null())) {
        return (((29 as i32)) as u32);
    }
    mlo_dev_ctx = wlan_vdev_get_mlo_dev_ctx(vdev);
    if (!(!(mlo_dev_ctx).is_null())) {
        return (((29 as i32)) as u32);
    }
    t2lm_ctx = (((&raw mut (*(mlo_dev_ctx)).t2lm_ctx)) as *mut wlan_t2lm_context);
    status = wlan_update_mapping_switch_time_expected_dur(vdev, rx_t2lm_ie, tsf);
    if (((0 as u32)) != (status)) {
        return status;
    }
    t2lm_dev_lock_acquire(t2lm_ctx);
    if ((((((((*(t2lm_ctx)).established_t2lm).t2lm).expected_duration_present) as i32)) != 0) || (((((((*(t2lm_ctx)).upcoming_t2lm).t2lm).mapping_switch_time_present) as i32)) != 0)) {
        wlan_handle_t2lm_timer(vdev);
    }
    t2lm_dev_lock_release(t2lm_ctx);
    return (0 as u32);
}

// source line 2981
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_register_t2lm_link_update_notify_handler(mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut wlan_t2lm_info) -> u32>, mut mldev: *mut wlan_mlo_dev_context) -> i32 {
    let mut t2lm_ctx: *mut wlan_t2lm_context = (((&raw mut (*(mldev)).t2lm_ctx)) as *mut wlan_t2lm_context);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((50 as i32)))) { break '__kf_loop_1; }
            if (*((((&raw mut (*(t2lm_ctx)).is_valid_handler)) as *mut bool)).wrapping_offset((i) as isize)) {
                continue '__kf_loop_1;
            }
            (*((((&raw mut (*(t2lm_ctx)).link_update_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut wlan_t2lm_info) -> u32>)).wrapping_offset((i) as isize)) = handler;
            (*((((&raw mut (*(t2lm_ctx)).is_valid_handler)) as *mut bool)).wrapping_offset((i) as isize)) = ((1 as i32)) != 0;
            break '__kf_loop_1;
        }
    }
    if ((i) == ((50 as i32))) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register the link disablement callback\0".as_ptr()) as *const u8), ((b"wlan_register_t2lm_link_update_notify_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    return i;
}

// source line 3005
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_unregister_t2lm_link_update_notify_handler(mut mldev: *mut wlan_mlo_dev_context, mut index: u8) {
    if ((((index) as i32)) >= ((50 as i32))) {
        return;
    }
    (*((((&raw mut ((*(mldev)).t2lm_ctx).link_update_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut wlan_t2lm_info) -> u32>)).wrapping_offset((index) as isize)) = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut wlan_t2lm_info) -> u32>::None);
    (*((((&raw mut ((*(mldev)).t2lm_ctx).is_valid_handler)) as *mut bool)).wrapping_offset((index) as isize)) = ((0 as i32)) != 0;
}

// source line 3016
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_dev_t2lm_notify_link_update(mut vdev: *mut wlan_objmgr_vdev, mut t2lm: *mut wlan_t2lm_info) -> u32 {
    let mut t2lm_ctx: *mut wlan_t2lm_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_t2lm_context);
    let mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut wlan_t2lm_info) -> u32> = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut wlan_t2lm_info) -> u32>::None);
    let mut i: i32 = 0 as i32;
    if (((!(!(vdev).is_null()))) || ((!(!((*(vdev)).mlo_dev_ctx).is_null())))) {
        return (((16 as i32)) as u32);
    }
    if ((((((*(vdev)).vdev_mlme).vdev_opmode) == ((0 as u32)))) && ((!(wlan_cm_is_vdev_connected(vdev))))) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Not associated!\0".as_ptr()) as *const u8), ((b"wlan_mlo_dev_t2lm_notify_link_update\0".as_ptr()) as *const u8));
        return (((3 as i32)) as u32);
    }
    if (!(wlan_vdev_mlme_is_mlo_vdev(vdev))) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed due to non-ML connection\0".as_ptr()) as *const u8), ((b"wlan_mlo_dev_t2lm_notify_link_update\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    t2lm_ctx = (((&raw mut (*((*(vdev)).mlo_dev_ctx)).t2lm_ctx)) as *mut wlan_t2lm_context);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((50 as i32)))) { break '__kf_loop_1; }
            if (!((*((((&raw mut (*(t2lm_ctx)).is_valid_handler)) as *mut bool)).wrapping_offset((i) as isize)))) {
                continue '__kf_loop_1;
            }
            handler = (*((((&raw mut (*(t2lm_ctx)).link_update_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut wlan_t2lm_info) -> u32>)).wrapping_offset((i) as isize));
            if (!((handler).is_some())) {
                continue '__kf_loop_1;
            }
            ((handler).unwrap_unchecked())(vdev, t2lm);
            return (0 as u32);
        }
    }
    return (0 as u32);
}

// source line 3055
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_t2lm_timer_deinit(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut t2lm_timer: *mut wlan_t2lm_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_t2lm_timer);
    if (((!(!(vdev).is_null()))) || ((!(!((*(vdev)).mlo_dev_ctx).is_null())))) {
        return (((16 as i32)) as u32);
    }
    t2lm_timer = (((&raw mut ((*((*(vdev)).mlo_dev_ctx)).t2lm_ctx).t2lm_timer)) as *mut wlan_t2lm_timer);
    if (!(!(t2lm_timer).is_null())) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: t2lm timer ctx is null\0".as_ptr()) as *const u8), ((b"wlan_mlo_t2lm_timer_deinit\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    t2lm_dev_lock_acquire((((&raw mut (*((*(vdev)).mlo_dev_ctx)).t2lm_ctx)) as *mut wlan_t2lm_context));
    (*(t2lm_timer)).timer_started = ((0 as i32)) != 0;
    (*(t2lm_timer)).timer_interval = (0 as u32);
    t2lm_dev_lock_release((((&raw mut (*((*(vdev)).mlo_dev_ctx)).t2lm_ctx)) as *mut wlan_t2lm_context));
    qdf_hrtimer_kill((((&raw mut (*(t2lm_timer)).t2lm_timer)) as *mut __qdf_hrtimer_data_internal_t));
    t2lm_dev_lock_destroy((((&raw mut (*((*(vdev)).mlo_dev_ctx)).t2lm_ctx)) as *mut wlan_t2lm_context));
    return (0 as u32);
}

// source line 3079
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_link_disable_request_handler(mut psoc: *mut wlan_objmgr_psoc, mut evt_params: *mut core::ffi::c_void) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = (0 as u32);
    let mut vdev_id: u8 = 0 as u8;
    let mut is_connected: bool = ((0 as i32)) != 0;
    let mut params: *mut mlo_link_disable_request_evt_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_disable_request_evt_params);
    if (!(!(psoc).is_null())) {
        return (((29 as i32)) as u32);
    }
    if (!(!(evt_params).is_null())) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: event params is null\0".as_ptr()) as *const u8), ((b"wlan_mlo_link_disable_request_handler\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    params = ((evt_params) as *mut mlo_link_disable_request_evt_params);
    if qdf_is_macaddr_zero((((((&raw mut (*(params)).mld_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mld mac addr in event params is null\0".as_ptr()) as *const u8), ((b"wlan_mlo_link_disable_request_handler\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(((*(params)).link_id_bitmap) != 0)) {
        __qdf_trace_noop((((153 as i32)) as u32), ((b"Link id bitmap is 0, no action frame to be sent\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    is_connected = wlan_get_connected_vdev_by_mld_addr(psoc, (((&raw mut ((*(params)).mld_addr).bytes)) as *mut u8), (((&raw mut (vdev_id))) as *mut u8));
    if (!(is_connected)) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Not connected to peer MLD %pM\0".as_ptr()) as *const u8), ((b"wlan_mlo_link_disable_request_handler\0".as_ptr()) as *const u8), (((&raw mut ((*(params)).mld_addr).bytes)) as *mut u8));
        return (((16 as i32)) as u32);
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((90 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"wlan_mlo_link_disable_request_handler\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    status = wlan_populate_link_disable_t2lm_frame(vdev, params);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to handle link disable\0".as_ptr()) as *const u8), ((b"wlan_mlo_link_disable_request_handler\0".as_ptr()) as *const u8));
    }
    wlan_objmgr_vdev_release_ref(vdev, (((90 as i32)) as u32));
    return status;
}

