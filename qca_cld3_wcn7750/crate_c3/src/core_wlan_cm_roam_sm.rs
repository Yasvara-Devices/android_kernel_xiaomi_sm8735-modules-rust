// ===========================================================================
// LAYER 1: Module Core Logic — wlan_cm_roam_sm
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/connection_mgr/core/src/wlan_cm_roam_sm.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 32
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_state_roaming_entry(mut ctx: *mut core::ffi::c_void) {
    let mut cm_ctx: *mut cnx_mgr = ((ctx) as *mut cnx_mgr);
    cm_sm_state_update(cm_ctx, (((4 as i32)) as u32), (((6 as i32)) as u32));
}

// source line 39
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_state_roaming_exit(mut ctx: *mut core::ffi::c_void) {
}

// source line 45
unsafe extern "C" fn cm_handle_fw_roaming_event(mut cm_ctx: *mut cnx_mgr, mut event: u16, mut data_len: u16, mut data: *mut core::ffi::c_void) -> bool {
    let mut event_handled: bool = ((1 as i32)) != 0;
    let mut status: u32 = 0 as u32;
    match ((((event) as i32)) as i128) {
        30 => '__kf_sw_1: {
            status = cm_add_fw_roam_cmd_to_list_n_ser(cm_ctx, ((data) as *mut cm_req));
            if (((0 as u32)) != (status)) {
                event_handled = ((0 as i32)) != 0;
                break '__kf_sw_1;
            }
            cm_sm_transition_to(cm_ctx, (((12 as i32)) as u32));
            cm_sm_deliver_event_sync(cm_ctx, (((30 as i32)) as u32), data_len, data);
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            status = cm_add_fw_roam_cmd_to_list_n_ser(cm_ctx, ((data) as *mut cm_req));
            if (((0 as u32)) != (status)) {
                event_handled = ((0 as i32)) != 0;
                break '__kf_sw_1;
            }
            cm_sm_transition_to(cm_ctx, (((12 as i32)) as u32));
            cm_sm_deliver_event_sync(cm_ctx, (((17 as i32)) as u32), (0 as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            break '__kf_sw_1;
        },
        31 => '__kf_sw_1: {
            cm_sm_transition_to(cm_ctx, (((2 as i32)) as u32));
            cm_sm_deliver_event_sync(cm_ctx, ((event) as u32), data_len, data);
            break '__kf_sw_1;
        },
        18 => '__kf_sw_1: {
            cm_sm_transition_to(cm_ctx, (((13 as i32)) as u32));
            status = cm_sm_deliver_event_sync(cm_ctx, ((event) as u32), data_len, data);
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

// source line 102
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_state_roaming_event(mut ctx: *mut core::ffi::c_void, mut event: u16, mut data_len: u16, mut data: *mut core::ffi::c_void) -> bool {
    let mut cm_ctx: *mut cnx_mgr = ((ctx) as *mut cnx_mgr);
    let mut event_handled: bool = ((1 as i32)) != 0;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    match ((((event) as i32)) as i128) {
        29 => '__kf_sw_1: {
            psoc = wlan_vdev_get_psoc((*(cm_ctx)).vdev);
            if (!(!(psoc).is_null())) {
                event_handled = ((0 as i32)) != 0;
                break '__kf_sw_1;
            }
            if cm_roam_offload_enabled(psoc) {
                cm_sm_deliver_event_sync(cm_ctx, (((30 as i32)) as u32), data_len, data);
            } else {
                cm_add_roam_req_to_list(cm_ctx, ((data) as *mut cm_req));
                cm_sm_transition_to(cm_ctx, (((10 as i32)) as u32));
                cm_sm_deliver_event_sync(cm_ctx, (((17 as i32)) as u32), data_len, data);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            event_handled = cm_handle_fw_roaming_event(cm_ctx, event, data_len, data);
            break '__kf_sw_1;
        },
    }
    return event_handled;
}

// source line 137
unsafe extern "C" fn cm_handle_connect_disconnect_in_roam(mut cm_ctx: *mut cnx_mgr, mut event: u16, mut data_len: u16, mut data: *mut core::ffi::c_void) -> bool {
    let mut status: u32 = 0 as u32;
    match ((((event) as i32)) as i128) {
        0 => '__kf_sw_1: {
            status = cm_handle_connect_req_in_non_init_state(cm_ctx, ((data) as *mut cm_connect_req), (((4 as i32)) as u32));
            if (((0 as u32)) != (status)) {
                return ((0 as i32)) != 0;
            }
            cm_sm_transition_to(cm_ctx, (((1 as i32)) as u32));
            cm_sm_deliver_event_sync(cm_ctx, (((6 as i32)) as u32), data_len, data);
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            status = cm_handle_discon_req_in_non_connected_state(cm_ctx, ((data) as *mut cm_disconnect_req), (((4 as i32)) as u32));
            if (((0 as u32)) != (status)) {
                return ((0 as i32)) != 0;
            }
            cm_sm_transition_to(cm_ctx, (((3 as i32)) as u32));
            cm_sm_deliver_event_sync(cm_ctx, (((14 as i32)) as u32), data_len, data);
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            cm_disconnect_active(cm_ctx, ((data) as *mut u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
    }
    return ((1 as i32)) != 0;
}

// source line 376
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_subst_roam_start_entry(mut ctx: *mut core::ffi::c_void) {
    let mut cm_ctx: *mut cnx_mgr = ((ctx) as *mut cnx_mgr);
    if ((cm_get_state(cm_ctx)) != ((((4 as i32)) as u32))) {
        {
        }
    }
    cm_set_substate(cm_ctx, (((12 as i32)) as u32));
}

// source line 386
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_subst_roam_start_exit(mut ctx: *mut core::ffi::c_void) {
}

// source line 390
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_subst_roam_start_event(mut ctx: *mut core::ffi::c_void, mut event: u16, mut data_len: u16, mut data: *mut core::ffi::c_void) -> bool {
    let mut event_handled: bool = ((1 as i32)) != 0;
    let mut cm_ctx: *mut cnx_mgr = ((ctx) as *mut cnx_mgr);
    let mut status: u32 = 0 as u32;
    match ((((event) as i32)) as i128) {
        0 | 13 | 15 => '__kf_sw_1: {
            event_handled = cm_handle_connect_disconnect_in_roam(cm_ctx, event, data_len, data);
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            cm_fw_roam_start(((ctx) as *mut cnx_mgr));
            break '__kf_sw_1;
        },
        30 => '__kf_sw_1: {
            cm_send_roam_invoke_req(cm_ctx, ((data) as *mut cm_req));
            break '__kf_sw_1;
        },
        31 | 19 | 20 => '__kf_sw_1: {
            cm_sm_transition_to(cm_ctx, (((2 as i32)) as u32));
            cm_sm_deliver_event_sync(cm_ctx, ((event) as u32), data_len, data);
            break '__kf_sw_1;
        },
        18 => '__kf_sw_1: {
            cm_sm_transition_to(cm_ctx, (((13 as i32)) as u32));
            status = cm_sm_deliver_event_sync(cm_ctx, ((event) as u32), data_len, data);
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

// source line 433
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_subst_roam_sync_entry(mut ctx: *mut core::ffi::c_void) {
    let mut cm_ctx: *mut cnx_mgr = ((ctx) as *mut cnx_mgr);
    if ((cm_get_state(cm_ctx)) != ((((4 as i32)) as u32))) {
        {
        }
    }
    cm_set_substate(cm_ctx, (((13 as i32)) as u32));
}

// source line 443
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_subst_roam_sync_exit(mut ctx: *mut core::ffi::c_void) {
}

// source line 447
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_subst_roam_sync_event(mut ctx: *mut core::ffi::c_void, mut event: u16, mut data_len: u16, mut data: *mut core::ffi::c_void) -> bool {
    let mut event_handled: bool = ((1 as i32)) != 0;
    let mut cm_ctx: *mut cnx_mgr = ((ctx) as *mut cnx_mgr);
    let mut status: u32 = 0 as u32;
    match ((((event) as i32)) as i128) {
        0 | 13 | 15 => '__kf_sw_1: {
            event_handled = cm_handle_connect_disconnect_in_roam(cm_ctx, event, data_len, data);
            break '__kf_sw_1;
        },
        18 => '__kf_sw_1: {
            status = mlo_cm_roam_sync_cb((*(cm_ctx)).vdev, data, ((data_len) as u32));
            if (((0 as u32)) != (status)) {
                event_handled = ((0 as i32)) != 0;
                break '__kf_sw_1;
            }
            status = cm_fw_send_vdev_roam_event(cm_ctx, data_len, data);
            if (((0 as u32)) != (status)) {
                event_handled = ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        32 => '__kf_sw_1: {
            cm_sm_transition_to(cm_ctx, (((2 as i32)) as u32));
            cm_sm_deliver_event_sync(cm_ctx, ((event) as u32), data_len, data);
            break '__kf_sw_1;
        },
        31 | 20 => '__kf_sw_1: {
            cm_sm_transition_to(cm_ctx, (((2 as i32)) as u32));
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

