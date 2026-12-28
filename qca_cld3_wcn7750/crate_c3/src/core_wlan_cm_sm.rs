// ===========================================================================
// LAYER 1: Module Core Logic — wlan_cm_sm
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/connection_mgr/core/src/wlan_cm_sm.c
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
    pub static mut cm_sm_info: [wlan_sm_state_info; 16] = unsafe { { let mut __init: [wlan_sm_state_info; 16] = core::mem::zeroed();
__init[0].state = (0 as u8);
__init[0].parent_state = (((255 as i32)) as u8);
__init[0].initial_substate = (((255 as i32)) as u8);
__init[0].has_substates = (((1 as i32)) as u8);
__init[0].name = ((b"INIT\0".as_ptr()) as *const u8);
__init[0].wlan_sm_entry = Some(cm_state_init_entry);
__init[0].wlan_sm_exit = Some(cm_state_init_exit);
__init[0].wlan_sm_event = Some(cm_state_init_event);
__init[1].state = (((1 as i32)) as u8);
__init[1].parent_state = (((255 as i32)) as u8);
__init[1].initial_substate = (((255 as i32)) as u8);
__init[1].has_substates = (((1 as i32)) as u8);
__init[1].name = ((b"CONNECTING\0".as_ptr()) as *const u8);
__init[1].wlan_sm_entry = Some(cm_state_connecting_entry);
__init[1].wlan_sm_exit = Some(cm_state_connecting_exit);
__init[1].wlan_sm_event = Some(cm_state_connecting_event);
__init[2].state = (((2 as i32)) as u8);
__init[2].parent_state = (((255 as i32)) as u8);
__init[2].initial_substate = (((255 as i32)) as u8);
__init[2].has_substates = (((1 as i32)) as u8);
__init[2].name = ((b"CONNECTED\0".as_ptr()) as *const u8);
__init[2].wlan_sm_entry = Some(cm_state_connected_entry);
__init[2].wlan_sm_exit = Some(cm_state_connected_exit);
__init[2].wlan_sm_event = Some(cm_state_connected_event);
__init[3].state = (((3 as i32)) as u8);
__init[3].parent_state = (((255 as i32)) as u8);
__init[3].initial_substate = (((255 as i32)) as u8);
__init[3].has_substates = (((1 as i32)) as u8);
__init[3].name = ((b"DISCONNECTING\0".as_ptr()) as *const u8);
__init[3].wlan_sm_entry = Some(cm_state_disconnecting_entry);
__init[3].wlan_sm_exit = Some(cm_state_disconnecting_exit);
__init[3].wlan_sm_event = Some(cm_state_disconnecting_event);
__init[4].state = (((4 as i32)) as u8);
__init[4].parent_state = (((255 as i32)) as u8);
__init[4].initial_substate = (((255 as i32)) as u8);
__init[4].has_substates = (((1 as i32)) as u8);
__init[4].name = ((b"ROAMING\0".as_ptr()) as *const u8);
__init[4].wlan_sm_entry = Some(cm_state_roaming_entry);
__init[4].wlan_sm_exit = Some(cm_state_roaming_exit);
__init[4].wlan_sm_event = Some(cm_state_roaming_event);
__init[5].state = (((5 as i32)) as u8);
__init[5].parent_state = (((255 as i32)) as u8);
__init[5].initial_substate = (((255 as i32)) as u8);
__init[5].has_substates = (0 as u8);
__init[5].name = ((b"INVALID\0".as_ptr()) as *const u8);
__init[5].wlan_sm_entry = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void)>::None);
__init[5].wlan_sm_exit = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void)>::None);
__init[5].wlan_sm_event = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u16, u16, *mut core::ffi::c_void) -> bool>::None);
__init[6].state = (((6 as i32)) as u8);
__init[6].parent_state = (((255 as i32)) as u8);
__init[6].initial_substate = (((255 as i32)) as u8);
__init[6].has_substates = (0 as u8);
__init[6].name = ((b"IDLE\0".as_ptr()) as *const u8);
__init[6].wlan_sm_entry = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void)>::None);
__init[6].wlan_sm_exit = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void)>::None);
__init[6].wlan_sm_event = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u16, u16, *mut core::ffi::c_void) -> bool>::None);
__init[7].state = (((7 as i32)) as u8);
__init[7].parent_state = (((1 as i32)) as u8);
__init[7].initial_substate = (((255 as i32)) as u8);
__init[7].has_substates = (0 as u8);
__init[7].name = ((b"JOIN_PENDING\0".as_ptr()) as *const u8);
__init[7].wlan_sm_entry = Some(cm_subst_join_pending_entry);
__init[7].wlan_sm_exit = Some(cm_subst_join_pending_exit);
__init[7].wlan_sm_event = Some(cm_subst_join_pending_event);
__init[8].state = (((8 as i32)) as u8);
__init[8].parent_state = (((1 as i32)) as u8);
__init[8].initial_substate = (((255 as i32)) as u8);
__init[8].has_substates = (0 as u8);
__init[8].name = ((b"SCAN\0".as_ptr()) as *const u8);
__init[8].wlan_sm_entry = Some(cm_subst_scan_entry);
__init[8].wlan_sm_exit = Some(cm_subst_scan_exit);
__init[8].wlan_sm_event = Some(cm_subst_scan_event);
__init[9].state = (((9 as i32)) as u8);
__init[9].parent_state = (((1 as i32)) as u8);
__init[9].initial_substate = (((255 as i32)) as u8);
__init[9].has_substates = (0 as u8);
__init[9].name = ((b"JOIN_ACTIVE\0".as_ptr()) as *const u8);
__init[9].wlan_sm_entry = Some(cm_subst_join_active_entry);
__init[9].wlan_sm_exit = Some(cm_subst_join_active_exit);
__init[9].wlan_sm_event = Some(cm_subst_join_active_event);
__init[10].state = (((10 as i32)) as u8);
__init[10].parent_state = (((4 as i32)) as u8);
__init[10].initial_substate = (((255 as i32)) as u8);
__init[10].has_substates = (0 as u8);
__init[10].name = ((b"PREAUTH\0".as_ptr()) as *const u8);
__init[10].wlan_sm_entry = Some(cm_subst_preauth_entry);
__init[10].wlan_sm_exit = Some(cm_subst_preauth_exit);
__init[10].wlan_sm_event = Some(cm_subst_preauth_event);
__init[11].state = (((11 as i32)) as u8);
__init[11].parent_state = (((4 as i32)) as u8);
__init[11].initial_substate = (((255 as i32)) as u8);
__init[11].has_substates = (0 as u8);
__init[11].name = ((b"REASSOC\0".as_ptr()) as *const u8);
__init[11].wlan_sm_entry = Some(cm_subst_reassoc_entry);
__init[11].wlan_sm_exit = Some(cm_subst_reassoc_exit);
__init[11].wlan_sm_event = Some(cm_subst_reassoc_event);
__init[12].state = (((12 as i32)) as u8);
__init[12].parent_state = (((4 as i32)) as u8);
__init[12].initial_substate = (((255 as i32)) as u8);
__init[12].has_substates = (0 as u8);
__init[12].name = ((b"ROAM_START\0".as_ptr()) as *const u8);
__init[12].wlan_sm_entry = Some(cm_subst_roam_start_entry);
__init[12].wlan_sm_exit = Some(cm_subst_roam_start_exit);
__init[12].wlan_sm_event = Some(cm_subst_roam_start_event);
__init[13].state = (((13 as i32)) as u8);
__init[13].parent_state = (((4 as i32)) as u8);
__init[13].initial_substate = (((255 as i32)) as u8);
__init[13].has_substates = (0 as u8);
__init[13].name = ((b"ROAM_SYNC\0".as_ptr()) as *const u8);
__init[13].wlan_sm_entry = Some(cm_subst_roam_sync_entry);
__init[13].wlan_sm_exit = Some(cm_subst_roam_sync_exit);
__init[13].wlan_sm_event = Some(cm_subst_roam_sync_event);
__init[14].state = (((14 as i32)) as u8);
__init[14].parent_state = (((255 as i32)) as u8);
__init[14].initial_substate = (((255 as i32)) as u8);
__init[14].has_substates = (0 as u8);
__init[14].name = ((b"IDLE_DUE_TO_LINK_SWITCH\0".as_ptr()) as *const u8);
__init[14].wlan_sm_entry = Some(cm_subst_idle_due_to_link_switch_entry);
__init[14].wlan_sm_exit = Some(cm_subst_idle_due_to_link_switch_exit);
__init[14].wlan_sm_event = Some(cm_subst_idle_due_to_link_switch_event);
__init[15].state = (((15 as i32)) as u8);
__init[15].parent_state = (((255 as i32)) as u8);
__init[15].initial_substate = (((255 as i32)) as u8);
__init[15].has_substates = (0 as u8);
__init[15].name = ((b"INVALID\0".as_ptr()) as *const u8);
__init[15].wlan_sm_entry = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void)>::None);
__init[15].wlan_sm_exit = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void)>::None);
__init[15].wlan_sm_event = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u16, u16, *mut core::ffi::c_void) -> bool>::None);
__init } };
    pub static mut cm_sm_event_names: [*const u8; 39] = unsafe { { let mut __init: [*const u8; 39] = core::mem::zeroed();
__init[0] = ((b"EV_CONNECT_REQ\0".as_ptr()) as *const u8);
__init[1] = ((b"EV_SCAN\0".as_ptr()) as *const u8);
__init[2] = ((b"EV_SCAN_SUCCESS\0".as_ptr()) as *const u8);
__init[3] = ((b"EV_SCAN_FAILURE\0".as_ptr()) as *const u8);
__init[4] = ((b"EV_HW_MODE_SUCCESS\0".as_ptr()) as *const u8);
__init[5] = ((b"EV_HW_MODE_FAILURE\0".as_ptr()) as *const u8);
__init[6] = ((b"EV_CONNECT_START\0".as_ptr()) as *const u8);
__init[7] = ((b"EV_CONNECT_ACTIVE\0".as_ptr()) as *const u8);
__init[8] = ((b"EV_CONNECT_SUCCESS\0".as_ptr()) as *const u8);
__init[9] = ((b"EV_BSS_SELECT_IND_SUCCESS\0".as_ptr()) as *const u8);
__init[10] = ((b"EV_BSS_CREATE_PEER_SUCCESS\0".as_ptr()) as *const u8);
__init[11] = ((b"EV_CONNECT_GET_NXT_CANDIDATE\0".as_ptr()) as *const u8);
__init[12] = ((b"EV_CONNECT_FAILURE\0".as_ptr()) as *const u8);
__init[13] = ((b"EV_DISCONNECT_REQ\0".as_ptr()) as *const u8);
__init[14] = ((b"EV_DISCONNECT_START\0".as_ptr()) as *const u8);
__init[15] = ((b"EV_DISCONNECT_ACTIVE\0".as_ptr()) as *const u8);
__init[16] = ((b"EV_DISCONNECT_DONE\0".as_ptr()) as *const u8);
__init[17] = ((b"EV_ROAM_START\0".as_ptr()) as *const u8);
__init[18] = ((b"EV_ROAM_SYNC\0".as_ptr()) as *const u8);
__init[19] = ((b"EV_ROAM_INVOKE_FAIL\0".as_ptr()) as *const u8);
__init[20] = ((b"EV_ROAM_HO_FAIL\0".as_ptr()) as *const u8);
__init[21] = ((b"EV_PREAUTH_DONE\0".as_ptr()) as *const u8);
__init[22] = ((b"EV_GET_NEXT_PREAUTH_AP\0".as_ptr()) as *const u8);
__init[23] = ((b"EV_PREAUTH_FAIL\0".as_ptr()) as *const u8);
__init[24] = ((b"EV_START_REASSOC\0".as_ptr()) as *const u8);
__init[25] = ((b"EV_REASSOC_ACTIVE\0".as_ptr()) as *const u8);
__init[26] = ((b"EV_REASSOC_DONE\0".as_ptr()) as *const u8);
__init[27] = ((b"EV_REASSOC_FAILURE\0".as_ptr()) as *const u8);
__init[28] = ((b"EV_ROAM_COMPLETE\0".as_ptr()) as *const u8);
__init[29] = ((b"EV_ROAM_REQ\0".as_ptr()) as *const u8);
__init[30] = ((b"EV_ROAM_INVOKE\0".as_ptr()) as *const u8);
__init[31] = ((b"EV_ROAM_ABORT\0".as_ptr()) as *const u8);
__init[32] = ((b"EV_ROAM_DONE\0".as_ptr()) as *const u8);
__init[33] = ((b"EV_PREAUTH_ACTIVE\0".as_ptr()) as *const u8);
__init[34] = ((b"EV_PREAUTH_RESP\0".as_ptr()) as *const u8);
__init[35] = ((b"EV_REASSOC_TIMER\0".as_ptr()) as *const u8);
__init[36] = ((b"EV_HO_ROAM_DISCONNECT_DONE\0".as_ptr()) as *const u8);
__init[37] = ((b"EV_RSO_STOP_RSP\0".as_ptr()) as *const u8);
__init[38] = ((b"EV_BEARER_SWITCH_COMPLETE\0".as_ptr()) as *const u8);
__init } };
}
pub use __globals::cm_sm_info;
use __globals::cm_sm_event_names;

// source line 26
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_set_state(mut cm_ctx: *mut cnx_mgr, mut state: u32) {
    if ((state) < ((((5 as i32)) as u32))) {
        ((*(cm_ctx)).sm).cm_state = state;
    } else {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d mlme state (%d) is invalid\0".as_ptr()) as *const u8), ((b"cm_set_state\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(cm_ctx)).vdev)) as i32), state);
    }
}

// source line 35
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_set_substate(mut cm_ctx: *mut cnx_mgr, mut substate: u32) {
    if ((((substate) > ((((5 as i32)) as u32)))) && (((substate) < ((((15 as i32)) as u32))))) {
        ((*(cm_ctx)).sm).cm_substate = substate;
    } else {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d mlme sub state (%d) is invalid\0".as_ptr()) as *const u8), ((b"cm_set_substate\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(cm_ctx)).vdev)) as i32), substate);
    }
}

// source line 44
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_sm_state_update(mut cm_ctx: *mut cnx_mgr, mut state: u32, mut substate: u32) {
    if (!(!(cm_ctx).is_null())) {
        return;
    }
    cm_set_state(cm_ctx, state);
    cm_set_substate(cm_ctx, substate);
}

// source line 63
unsafe extern "C" fn cm_state_init_entry(mut ctx: *mut core::ffi::c_void) {
    let mut cm_ctx: *mut cnx_mgr = ((ctx) as *mut cnx_mgr);
    cm_sm_state_update(cm_ctx, (0 as u32), (((6 as i32)) as u32));
}

// source line 78
unsafe extern "C" fn cm_state_init_exit(mut ctx: *mut core::ffi::c_void) {
}

// source line 93
unsafe extern "C" fn cm_state_init_event(mut ctx: *mut core::ffi::c_void, mut event: u16, mut data_len: u16, mut data: *mut core::ffi::c_void) -> bool {
    let mut cm_ctx: *mut cnx_mgr = ((ctx) as *mut cnx_mgr);
    let mut event_handled: bool = ((1 as i32)) != 0;
    let mut status: u32 = 0 as u32;
    match ((((event) as i32)) as i128) {
        0 => '__kf_sw_1: {
            status = cm_add_connect_req_to_list(cm_ctx, ((data) as *mut cm_connect_req));
            if (((0 as u32)) != (status)) {
                event_handled = ((0 as i32)) != 0;
                break '__kf_sw_1;
            }
            cm_sm_transition_to(cm_ctx, (((1 as i32)) as u32));
            cm_sm_deliver_event_sync(cm_ctx, (((6 as i32)) as u32), data_len, data);
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            if cm_is_link_switch_connect_resp(((data) as *mut wlan_cm_connect_resp)) {
                cm_sm_transition_to(cm_ctx, (((14 as i32)) as u32));
            }
            cm_connect_complete(cm_ctx, ((data) as *mut wlan_cm_connect_resp));
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            if cm_is_link_switch_disconnect_resp(((data) as *mut wlan_cm_discon_rsp)) {
                cm_sm_transition_to(cm_ctx, (((14 as i32)) as u32));
            }
            cm_disconnect_complete(cm_ctx, ((data) as *mut wlan_cm_discon_rsp));
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            status = cm_handle_discon_req_in_non_connected_state(cm_ctx, ((data) as *mut cm_disconnect_req), (0 as u32));
            if (((0 as u32)) != (status)) {
                event_handled = ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        18 => '__kf_sw_1: {
            if wlan_vdev_mlme_is_mlo_link_vdev((*(cm_ctx)).vdev) {
                cm_sm_transition_to(cm_ctx, (((2 as i32)) as u32));
                status = cm_sm_deliver_event_sync(cm_ctx, (((18 as i32)) as u32), data_len, data);
                if (((0 as u32)) != (status)) {
                    cm_sm_transition_to(cm_ctx, (0 as u32));
                    event_handled = ((0 as i32)) != 0;
                }
            } else {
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

// source line 192
unsafe extern "C" fn cm_state_connecting_entry(mut ctx: *mut core::ffi::c_void) {
    let mut cm_ctx: *mut cnx_mgr = ((ctx) as *mut cnx_mgr);
    cm_sm_state_update(cm_ctx, (((1 as i32)) as u32), (((6 as i32)) as u32));
}

// source line 208
unsafe extern "C" fn cm_state_connecting_exit(mut ctx: *mut core::ffi::c_void) {
}

// source line 224
unsafe extern "C" fn cm_state_connecting_event(mut ctx: *mut core::ffi::c_void, mut event: u16, mut data_len: u16, mut data: *mut core::ffi::c_void) -> bool {
    let mut cm_ctx: *mut cnx_mgr = ((ctx) as *mut cnx_mgr);
    let mut event_handled: bool = ((1 as i32)) != 0;
    match ((((event) as i32)) as i128) {
        6 => '__kf_sw_1: {
            cm_sm_transition_to(cm_ctx, (((7 as i32)) as u32));
            cm_sm_deliver_event_sync(cm_ctx, ((event) as u32), data_len, data);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            event_handled = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
    }
    return event_handled;
}

// source line 252
unsafe extern "C" fn cm_state_connected_entry(mut ctx: *mut core::ffi::c_void) {
    let mut cm_ctx: *mut cnx_mgr = ((ctx) as *mut cnx_mgr);
    cm_sm_state_update(cm_ctx, (((2 as i32)) as u32), (((6 as i32)) as u32));
}

// source line 268
unsafe extern "C" fn cm_state_connected_exit(mut ctx: *mut core::ffi::c_void) {
}

// source line 275
unsafe extern "C" fn cm_handle_fw_roam_connected_event(mut cm_ctx: *mut cnx_mgr, mut event: u16, mut data_len: u16, mut data: *mut core::ffi::c_void) -> bool {
    let mut event_handled: bool = ((1 as i32)) != 0;
    let mut status: u32 = 0 as u32;
    let mut roam_cm_req: *mut cm_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
    let __kf_sw_s_1: usize = match ((((event) as i32)) as i128) {
        30 => 0,
        31 => 1,
        19 => 2,
        20 => 3,
        17 => 4,
        18 => 5,
        32 => 6,
        _ => 7,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 0 {
            cm_sm_transition_to(cm_ctx, (((4 as i32)) as u32));
            cm_sm_deliver_event_sync(cm_ctx, ((event) as u32), data_len, data);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 2 {
            cm_roam_abort_event((*(cm_ctx)).vdev);
        }
        if __kf_sw_s_1 <= 3 {
            cm_remove_cmd(cm_ctx, ((data) as *mut u32));
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 4 {
            status = cm_prepare_roam_cmd(cm_ctx, (((&raw mut (roam_cm_req))) as *mut *mut cm_req), (((3 as i32)) as u32));
            if (((0 as u32)) != (status)) {
                event_handled = ((0 as i32)) != 0;
                break '__kf_sw_1;
            }
            cm_sm_transition_to(cm_ctx, (((4 as i32)) as u32));
            cm_sm_deliver_event_sync(cm_ctx, ((event) as u32), (((2536u64)) as u16), ((roam_cm_req) as *mut core::ffi::c_void));
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 5 {
            status = cm_prepare_roam_cmd(cm_ctx, (((&raw mut (roam_cm_req))) as *mut *mut cm_req), (((3 as i32)) as u32));
            if (((0 as u32)) != (status)) {
                event_handled = ((0 as i32)) != 0;
                break '__kf_sw_1;
            }
            status = cm_add_fw_roam_cmd_to_list_n_ser(cm_ctx, roam_cm_req);
            if (((0 as u32)) != (status)) {
                event_handled = ((0 as i32)) != 0;
                break '__kf_sw_1;
            }
            cm_sm_transition_to(cm_ctx, (((4 as i32)) as u32));
            status = cm_sm_deliver_event_sync(cm_ctx, ((event) as u32), data_len, data);
            if (((0 as u32)) != (status)) {
                event_handled = ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 6 {
            cm_fw_roam_complete(cm_ctx, data);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 7 {
            event_handled = ((0 as i32)) != 0;
            break '__kf_sw_1;
        }
    }
    return event_handled;
}

// source line 343
unsafe extern "C" fn cm_handle_roam_connected_event(mut cm_ctx: *mut cnx_mgr, mut event: u16, mut data_len: u16, mut data: *mut core::ffi::c_void) -> bool {
    let mut event_handled: bool = ((1 as i32)) != 0;
    if (!(cm_is_roam_enabled(wlan_vdev_get_psoc((*(cm_ctx)).vdev)))) {
        return ((0 as i32)) != 0;
    }
    match ((((event) as i32)) as i128) {
        29 => '__kf_sw_1: {
            cm_sm_transition_to(cm_ctx, (((4 as i32)) as u32));
            cm_sm_deliver_event_sync(cm_ctx, (((29 as i32)) as u32), data_len, data);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            event_handled = cm_handle_fw_roam_connected_event(cm_ctx, event, data_len, data);
            break '__kf_sw_1;
        },
    }
    return event_handled;
}

// source line 389
unsafe extern "C" fn cm_state_connected_event(mut ctx: *mut core::ffi::c_void, mut event: u16, mut data_len: u16, mut data: *mut core::ffi::c_void) -> bool {
    let mut cm_ctx: *mut cnx_mgr = ((ctx) as *mut cnx_mgr);
    let mut event_handled: bool = ((1 as i32)) != 0;
    let mut status: u32 = 0 as u32;
    let mut roam_cm_req: *mut cm_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
    match ((((event) as i32)) as i128) {
        0 => '__kf_sw_1: {
            status = cm_check_and_prepare_roam_req(cm_ctx, ((data) as *mut cm_connect_req), (((&raw mut (roam_cm_req))) as *mut *mut cm_req));
            if (((0 as u32)) == (status)) {
                cm_sm_deliver_event_sync(cm_ctx, (((29 as i32)) as u32), (((2536u64)) as u16), ((roam_cm_req) as *mut core::ffi::c_void));
                break '__kf_sw_1;
            }
            status = cm_handle_connect_req_in_non_init_state(cm_ctx, ((data) as *mut cm_connect_req), (((2 as i32)) as u32));
            if (((0 as u32)) != (status)) {
                event_handled = ((0 as i32)) != 0;
                break '__kf_sw_1;
            }
            cm_sm_transition_to(cm_ctx, (((1 as i32)) as u32));
            cm_sm_deliver_event_sync(cm_ctx, (((6 as i32)) as u32), data_len, data);
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            cm_disconnect_active(cm_ctx, ((data) as *mut u32));
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            cm_connect_complete(cm_ctx, ((data) as *mut wlan_cm_connect_resp));
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            status = cm_add_disconnect_req_to_list(cm_ctx, ((data) as *mut cm_disconnect_req));
            if (((0 as u32)) != (status)) {
                event_handled = ((0 as i32)) != 0;
                break '__kf_sw_1;
            }
            cm_sm_transition_to(cm_ctx, (((3 as i32)) as u32));
            cm_sm_deliver_event_sync(cm_ctx, (((14 as i32)) as u32), data_len, data);
            break '__kf_sw_1;
        },
        26 => '__kf_sw_1: {
            cm_reassoc_complete(cm_ctx, ((data) as *mut wlan_cm_connect_resp));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            event_handled = cm_handle_roam_connected_event(cm_ctx, event, data_len, data);
            break '__kf_sw_1;
        },
    }
    return event_handled;
}

// source line 457
unsafe extern "C" fn cm_state_disconnecting_entry(mut ctx: *mut core::ffi::c_void) {
    let mut cm_ctx: *mut cnx_mgr = ((ctx) as *mut cnx_mgr);
    cm_sm_state_update(cm_ctx, (((3 as i32)) as u32), (((6 as i32)) as u32));
}

// source line 473
unsafe extern "C" fn cm_state_disconnecting_exit(mut ctx: *mut core::ffi::c_void) {
}

// source line 489
unsafe extern "C" fn cm_state_disconnecting_event(mut ctx: *mut core::ffi::c_void, mut event: u16, mut data_len: u16, mut data: *mut core::ffi::c_void) -> bool {
    let mut cm_ctx: *mut cnx_mgr = ((ctx) as *mut cnx_mgr);
    let mut event_handled: bool = ((1 as i32)) != 0;
    let mut status: u32 = 0 as u32;
    match ((((event) as i32)) as i128) {
        0 => '__kf_sw_1: {
            status = cm_handle_connect_req_in_non_init_state(cm_ctx, ((data) as *mut cm_connect_req), (((3 as i32)) as u32));
            if (((0 as u32)) != (status)) {
                event_handled = ((0 as i32)) != 0;
                break '__kf_sw_1;
            }
            cm_sm_transition_to(cm_ctx, (((1 as i32)) as u32));
            cm_sm_deliver_event_sync(cm_ctx, (((6 as i32)) as u32), data_len, data);
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            cm_disconnect_start(cm_ctx, ((data) as *mut cm_disconnect_req));
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            cm_disconnect_active(cm_ctx, ((data) as *mut u32));
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            cm_sm_transition_to(cm_ctx, (0 as u32));
            cm_sm_deliver_event_sync(cm_ctx, ((event) as u32), data_len, data);
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            status = cm_handle_discon_req_in_non_connected_state(cm_ctx, ((data) as *mut cm_disconnect_req), (((3 as i32)) as u32));
            if (((0 as u32)) != (status)) {
                event_handled = ((0 as i32)) != 0;
                break '__kf_sw_1;
            }
            cm_sm_deliver_event_sync(cm_ctx, (((14 as i32)) as u32), data_len, data);
            break '__kf_sw_1;
        },
        37 => '__kf_sw_1: {
            cm_disconnect_continue_after_rso_stop((*(cm_ctx)).vdev, ((data) as *mut wlan_cm_vdev_discon_req));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            event_handled = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
    }
    return event_handled;
}

// source line 550
unsafe extern "C" fn cm_subst_join_pending_entry(mut ctx: *mut core::ffi::c_void) {
    let mut cm_ctx: *mut cnx_mgr = ((ctx) as *mut cnx_mgr);
    if ((cm_get_state(cm_ctx)) != ((((1 as i32)) as u32))) {
        {
        }
    }
    cm_set_substate(cm_ctx, (((7 as i32)) as u32));
}

// source line 569
unsafe extern "C" fn cm_subst_join_pending_exit(mut ctx: *mut core::ffi::c_void) {
}

// source line 585
unsafe extern "C" fn cm_subst_join_pending_event(mut ctx: *mut core::ffi::c_void, mut event: u16, mut data_len: u16, mut data: *mut core::ffi::c_void) -> bool {
    let mut cm_ctx: *mut cnx_mgr = ((ctx) as *mut cnx_mgr);
    let mut event_handled: bool = ((1 as i32)) != 0;
    let mut status: u32 = (0 as u32);
    let mut resp: *mut wlan_cm_connect_resp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_connect_resp);
    let mut cm_req: *mut cm_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
    let __kf_sw_s_1: usize = match ((((event) as i32)) as i128) {
        0 => 0,
        6 => 1,
        7 => 2,
        4 => 3,
        5 => 4,
        38 => 5,
        1 => 6,
        3 => 7,
        2 => 8,
        12 => 9,
        15 => 10,
        16 => 11,
        13 => 12,
        37 => 13,
        _ => 14,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 0 {
            status = cm_handle_connect_req_in_non_init_state(cm_ctx, ((data) as *mut cm_connect_req), (((7 as i32)) as u32));
            if (((0 as u32)) != (status)) {
                event_handled = ((0 as i32)) != 0;
                break '__kf_sw_1;
            }
            cm_sm_deliver_event_sync(cm_ctx, (((6 as i32)) as u32), data_len, data);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 1 {
            cm_connect_start(cm_ctx, ((data) as *mut cm_connect_req));
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 2 {
            if (!(cm_check_cmid_match_list_head(cm_ctx, ((data) as *mut u32)))) {
                event_handled = ((0 as i32)) != 0;
                break '__kf_sw_1;
            }
            cm_sm_transition_to(cm_ctx, (((9 as i32)) as u32));
            cm_sm_deliver_event_sync(cm_ctx, ((event) as u32), data_len, data);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 5 {
            if (!(cm_check_cmid_match_list_head(cm_ctx, ((data) as *mut u32)))) {
                event_handled = ((0 as i32)) != 0;
                break '__kf_sw_1;
            }
            cm_ser_connect_after_mode_change_resp(cm_ctx, ((data) as *mut u32), ((event) as u32));
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 6 {
            cm_sm_transition_to(cm_ctx, (((8 as i32)) as u32));
            cm_sm_deliver_event_sync(cm_ctx, ((event) as u32), data_len, data);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 7 {
            status = (((16 as i32)) as u32);
        }
        if __kf_sw_s_1 <= 8 {
            cm_connect_scan_resp(cm_ctx, ((data) as *mut u32), status);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 9 {
            if (!(cm_connect_resp_cmid_match_list_head(cm_ctx, ((data) as *mut wlan_cm_connect_resp)))) {
                event_handled = ((0 as i32)) != 0;
                break '__kf_sw_1;
            }
            if ((*(cm_ctx)).disconnect_count) != 0 {
                resp = ((data) as *mut wlan_cm_connect_resp);
                __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: disconnect_count %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(cm_ctx)).vdev)) as i32), (*(resp)).cm_id, (((*(cm_ctx)).disconnect_count) as i32));
                cm_req = cm_get_req_by_cm_id_fl(cm_ctx, (*(resp)).cm_id, ((b"cm_subst_join_pending_event\0".as_ptr()) as *const u8), (((664 as i32)) as u32));
                if !(cm_req).is_null() {
                    (*(cm_req)).failed_req = ((1 as i32)) != 0;
                }
                cm_sm_transition_to(cm_ctx, (((3 as i32)) as u32));
                break '__kf_sw_1;
            }
            cm_sm_transition_to(cm_ctx, (0 as u32));
            cm_sm_deliver_event_sync(cm_ctx, ((event) as u32), data_len, data);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 10 {
            cm_disconnect_active(cm_ctx, ((data) as *mut u32));
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 11 {
            cm_disconnect_complete(cm_ctx, ((data) as *mut wlan_cm_discon_rsp));
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 12 {
            status = cm_handle_discon_req_in_non_connected_state(cm_ctx, ((data) as *mut cm_disconnect_req), (((7 as i32)) as u32));
            if (((0 as u32)) != (status)) {
                event_handled = ((0 as i32)) != 0;
                break '__kf_sw_1;
            }
            cm_sm_transition_to(cm_ctx, (((3 as i32)) as u32));
            cm_sm_deliver_event_sync(cm_ctx, (((14 as i32)) as u32), data_len, data);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 13 {
            cm_disconnect_continue_after_rso_stop((*(cm_ctx)).vdev, ((data) as *mut wlan_cm_vdev_discon_req));
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 14 {
            event_handled = ((0 as i32)) != 0;
            break '__kf_sw_1;
        }
    }
    return event_handled;
}

// source line 711
unsafe extern "C" fn cm_subst_scan_entry(mut ctx: *mut core::ffi::c_void) {
    let mut cm_ctx: *mut cnx_mgr = ((ctx) as *mut cnx_mgr);
    if ((cm_get_state(cm_ctx)) != ((((1 as i32)) as u32))) {
        {
        }
    }
    cm_set_substate(cm_ctx, (((8 as i32)) as u32));
}

// source line 730
unsafe extern "C" fn cm_subst_scan_exit(mut ctx: *mut core::ffi::c_void) {
}

// source line 746
unsafe extern "C" fn cm_subst_scan_event(mut ctx: *mut core::ffi::c_void, mut event: u16, mut data_len: u16, mut data: *mut core::ffi::c_void) -> bool {
    let mut cm_ctx: *mut cnx_mgr = ((ctx) as *mut cnx_mgr);
    let mut event_handled: bool = ((1 as i32)) != 0;
    let mut status: u32 = 0 as u32;
    match ((((event) as i32)) as i128) {
        0 => '__kf_sw_1: {
            status = cm_handle_connect_req_in_non_init_state(cm_ctx, ((data) as *mut cm_connect_req), (((8 as i32)) as u32));
            if (((0 as u32)) != (status)) {
                event_handled = ((0 as i32)) != 0;
                break '__kf_sw_1;
            }
            cm_sm_transition_to(cm_ctx, (((7 as i32)) as u32));
            cm_sm_deliver_event_sync(cm_ctx, (((6 as i32)) as u32), data_len, data);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            cm_connect_scan_start(cm_ctx, ((data) as *mut cm_connect_req));
            break '__kf_sw_1;
        },
        2 | 3 => '__kf_sw_1: {
            if (!(cm_check_scanid_match_list_head(cm_ctx, ((data) as *mut u32)))) {
                event_handled = ((0 as i32)) != 0;
                break '__kf_sw_1;
            }
            cm_sm_transition_to(cm_ctx, (((7 as i32)) as u32));
            cm_sm_deliver_event_sync(cm_ctx, ((event) as u32), data_len, data);
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            cm_disconnect_active(cm_ctx, ((data) as *mut u32));
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            cm_disconnect_complete(cm_ctx, ((data) as *mut wlan_cm_discon_rsp));
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            status = cm_handle_discon_req_in_non_connected_state(cm_ctx, ((data) as *mut cm_disconnect_req), (((8 as i32)) as u32));
            if (((0 as u32)) != (status)) {
                event_handled = ((0 as i32)) != 0;
                break '__kf_sw_1;
            }
            cm_sm_transition_to(cm_ctx, (((3 as i32)) as u32));
            cm_sm_deliver_event_sync(cm_ctx, (((14 as i32)) as u32), data_len, data);
            break '__kf_sw_1;
        },
        37 => '__kf_sw_1: {
            cm_disconnect_continue_after_rso_stop((*(cm_ctx)).vdev, ((data) as *mut wlan_cm_vdev_discon_req));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            event_handled = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
    }
    return event_handled;
}

// source line 817
unsafe extern "C" fn cm_subst_join_active_entry(mut ctx: *mut core::ffi::c_void) {
    let mut cm_ctx: *mut cnx_mgr = ((ctx) as *mut cnx_mgr);
    if ((cm_get_state(cm_ctx)) != ((((1 as i32)) as u32))) {
        {
        }
    }
    cm_set_substate(cm_ctx, (((9 as i32)) as u32));
}

// source line 836
unsafe extern "C" fn cm_subst_join_active_exit(mut ctx: *mut core::ffi::c_void) {
}

// source line 852
unsafe extern "C" fn cm_subst_join_active_event(mut ctx: *mut core::ffi::c_void, mut event: u16, mut data_len: u16, mut data: *mut core::ffi::c_void) -> bool {
    let mut cm_ctx: *mut cnx_mgr = ((ctx) as *mut cnx_mgr);
    let mut event_handled: bool = ((1 as i32)) != 0;
    let mut status: u32 = 0 as u32;
    match ((((event) as i32)) as i128) {
        0 => '__kf_sw_1: {
            status = cm_handle_connect_req_in_non_init_state(cm_ctx, ((data) as *mut cm_connect_req), (((9 as i32)) as u32));
            if (((0 as u32)) != (status)) {
                event_handled = ((0 as i32)) != 0;
                break '__kf_sw_1;
            }
            cm_sm_transition_to(cm_ctx, (((7 as i32)) as u32));
            cm_sm_deliver_event_sync(cm_ctx, (((6 as i32)) as u32), data_len, data);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            cm_connect_active(cm_ctx, ((data) as *mut u32));
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            if (!(cm_connect_resp_cmid_match_list_head(cm_ctx, ((data) as *mut wlan_cm_connect_resp)))) {
                event_handled = ((0 as i32)) != 0;
                break '__kf_sw_1;
            }
            cm_sm_transition_to(cm_ctx, (((2 as i32)) as u32));
            cm_sm_deliver_event_sync(cm_ctx, ((event) as u32), data_len, data);
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            if (!(cm_connect_resp_cmid_match_list_head(cm_ctx, ((data) as *mut wlan_cm_connect_resp)))) {
                event_handled = ((0 as i32)) != 0;
                break '__kf_sw_1;
            }
            cm_try_next_candidate(cm_ctx, ((data) as *mut wlan_cm_connect_resp));
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            if (!(cm_connect_resp_cmid_match_list_head(cm_ctx, ((data) as *mut wlan_cm_connect_resp)))) {
                event_handled = ((0 as i32)) != 0;
                break '__kf_sw_1;
            }
            cm_sm_transition_to(cm_ctx, (0 as u32));
            cm_sm_deliver_event_sync(cm_ctx, ((event) as u32), data_len, data);
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            if (!(cm_check_cmid_match_list_head(cm_ctx, ((data) as *mut u32)))) {
                event_handled = ((0 as i32)) != 0;
                break '__kf_sw_1;
            }
            cm_peer_create_on_bss_select_ind_resp(cm_ctx, ((data) as *mut u32));
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            if (!(cm_check_cmid_match_list_head(cm_ctx, ((data) as *mut u32)))) {
                event_handled = ((0 as i32)) != 0;
                break '__kf_sw_1;
            }
            cm_resume_connect_after_peer_create(cm_ctx, ((data) as *mut u32));
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            status = cm_handle_discon_req_in_non_connected_state(cm_ctx, ((data) as *mut cm_disconnect_req), (((9 as i32)) as u32));
            if (((0 as u32)) != (status)) {
                event_handled = ((0 as i32)) != 0;
                break '__kf_sw_1;
            }
            cm_sm_transition_to(cm_ctx, (((3 as i32)) as u32));
            cm_sm_deliver_event_sync(cm_ctx, (((14 as i32)) as u32), data_len, data);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            event_handled = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
    }
    return event_handled;
}

// source line 945
unsafe extern "C" fn cm_subst_idle_due_to_link_switch_entry(mut ctx: *mut core::ffi::c_void) {
    let mut cm_ctx: *mut cnx_mgr = ((ctx) as *mut cnx_mgr);
    if ((cm_get_state(cm_ctx)) != ((0 as u32))) {
        {
        }
    }
    cm_set_substate(cm_ctx, (((14 as i32)) as u32));
}

// source line 962
#[inline(always)]
unsafe extern "C" fn cm_subst_idle_due_to_link_switch_exit(mut ctx: *mut core::ffi::c_void) {
}

// source line 979
unsafe extern "C" fn cm_subst_idle_due_to_link_switch_event(mut ctx: *mut core::ffi::c_void, mut event: u16, mut data_len: u16, mut data: *mut core::ffi::c_void) -> bool {
    let mut cm_ctx: *mut cnx_mgr = ((ctx) as *mut cnx_mgr);
    let mut event_handled: bool = ((1 as i32)) != 0;
    let mut status: u32 = 0 as u32;
    let mut cm_state: u32 = (((14 as i32)) as u32);
    match ((((event) as i32)) as i128) {
        0 => '__kf_sw_1: {
            if cm_is_link_switch_connect_req(((data) as *mut cm_connect_req)) {
                cm_sm_transition_to(cm_ctx, (0 as u32));
            } else {
                cm_sm_transition_to(cm_ctx, (((2 as i32)) as u32));
            }
            status = cm_sm_deliver_event_sync(cm_ctx, ((event) as u32), data_len, data);
            if (((0 as u32)) != (status)) {
                event_handled = ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            status = cm_handle_discon_req_in_non_connected_state(cm_ctx, ((data) as *mut cm_disconnect_req), cm_state);
            if (((0 as u32)) != (status)) {
                event_handled = ((0 as i32)) != 0;
                break '__kf_sw_1;
            }
            cm_sm_transition_to(cm_ctx, (((3 as i32)) as u32));
            status = cm_sm_deliver_event_sync(cm_ctx, (((14 as i32)) as u32), data_len, data);
            if (((0 as u32)) != (status)) {
                event_handled = ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        18 => '__kf_sw_1: {
            cm_sm_transition_to(cm_ctx, (((2 as i32)) as u32));
            status = cm_sm_deliver_event_sync(cm_ctx, ((event) as u32), data_len, data);
            if (((0 as u32)) != (status)) {
                cm_sm_transition_to(cm_ctx, (0 as u32));
                event_handled = ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            cm_sm_transition_to(cm_ctx, (0 as u32));
            status = cm_sm_deliver_event_sync(cm_ctx, ((event) as u32), data_len, data);
            if (((0 as u32)) != (status)) {
                event_handled = ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
    }
    return event_handled;
}

// source line 1286
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_get_state(mut cm_ctx: *mut cnx_mgr) -> u32 {
    let mut op_mode: u32 = 0 as u32;
    if (((!(!(cm_ctx).is_null()))) || ((!(!((*(cm_ctx)).vdev).is_null())))) {
        return (((5 as i32)) as u32);
    }
    op_mode = wlan_vdev_mlme_get_opmode((*(cm_ctx)).vdev);
    if ((((op_mode) != ((0 as u32)))) && (((op_mode) != ((((2 as i32)) as u32))))) {
        return (((5 as i32)) as u32);
    }
    return ((*(cm_ctx)).sm).cm_state;
}

// source line 1301
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_get_sub_state(mut cm_ctx: *mut cnx_mgr) -> u32 {
    let mut op_mode: u32 = 0 as u32;
    if (((!(!(cm_ctx).is_null()))) || ((!(!((*(cm_ctx)).vdev).is_null())))) {
        return (((15 as i32)) as u32);
    }
    op_mode = wlan_vdev_mlme_get_opmode((*(cm_ctx)).vdev);
    if ((((op_mode) != ((0 as u32)))) && (((op_mode) != ((((2 as i32)) as u32))))) {
        return (((15 as i32)) as u32);
    }
    return ((*(cm_ctx)).sm).cm_substate;
}

// source line 1316
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_sm_deliver_event(mut vdev: *mut wlan_objmgr_vdev, mut event: u32, mut data_len: u16, mut data: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut op_mode: u32 = wlan_vdev_mlme_get_opmode(vdev);
    let mut cm_ctx: *mut cnx_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnx_mgr);
    if ((((op_mode) != ((0 as u32)))) && (((op_mode) != ((((2 as i32)) as u32))))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d Invalid mode %d\0".as_ptr()) as *const u8), ((b"cm_sm_deliver_event\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), op_mode);
        return (((11 as i32)) as u32);
    }
    cm_ctx = cm_get_cm_ctx_fl(vdev, ((b"cm_sm_deliver_event\0".as_ptr()) as *const u8), (((1330 as i32)) as u32));
    if (!(!(cm_ctx).is_null())) {
        return (((16 as i32)) as u32);
    }
    cm_lock_acquire(cm_ctx);
    status = cm_sm_deliver_event_sync(cm_ctx, event, data_len, data);
    cm_lock_release(cm_ctx);
    return status;
}

// source line 1341
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_sm_create(mut cm_ctx: *mut cnx_mgr) -> u32 {
    let mut sm: *mut wlan_sm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_sm);
    let mut name: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    scnprintf((((&raw mut (name))) as *mut u8), (64u64), ((b"CM-PS_%d-VD_%d\0".as_ptr()) as *const u8), ((wlan_psoc_get_id(wlan_vdev_get_psoc((*(cm_ctx)).vdev))) as i32), ((wlan_vdev_get_id((*(cm_ctx)).vdev)) as i32));
    sm = wlan_sm_create((((((&raw mut (name))) as *mut u8)) as *const u8), ((cm_ctx) as *mut core::ffi::c_void), (0 as u8), (((&raw mut (cm_sm_info))) as *mut wlan_sm_state_info), (((16 as u64)) as u8), (((&raw mut (cm_sm_event_names))) as *mut *const u8), (((39 as u64)) as u32));
    if (!(!(sm).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d CM State Machine allocation failed\0".as_ptr()) as *const u8), ((b"cm_sm_create\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(cm_ctx)).vdev)) as i32));
        return (((2 as i32)) as u32);
    }
    ((*(cm_ctx)).sm).sm_hdl = sm;
    cm_lock_create(cm_ctx);
    return (0 as u32);
}

// source line 1367
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_sm_destroy(mut cm_ctx: *mut cnx_mgr) -> u32 {
    cm_lock_destroy(cm_ctx);
    wlan_sm_delete(((*(cm_ctx)).sm).sm_hdl);
    return (0 as u32);
}

