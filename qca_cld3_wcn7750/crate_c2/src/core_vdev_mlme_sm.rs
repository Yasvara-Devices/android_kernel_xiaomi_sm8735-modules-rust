// ===========================================================================
// LAYER 1: Module Core Logic — vdev_mlme_sm
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/vdev_mgr/core/src/vdev_mlme_sm.c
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
    pub static mut vdev_sm_event_names: [*const u8; 33] = unsafe { { let mut __init: [*const u8; 33] = core::mem::zeroed();
__init[0] = ((b"EV_START\0".as_ptr()) as *const u8);
__init[1] = ((b"EV_START_REQ\0".as_ptr()) as *const u8);
__init[2] = ((b"EV_RESTART_REQ\0".as_ptr()) as *const u8);
__init[3] = ((b"EV_START_RESP\0".as_ptr()) as *const u8);
__init[4] = ((b"EV_RESTART_RESP\0".as_ptr()) as *const u8);
__init[5] = ((b"EV_START_REQ_FAIL\0".as_ptr()) as *const u8);
__init[6] = ((b"EV_RESTART_REQ_FAIL\0".as_ptr()) as *const u8);
__init[7] = ((b"EV_START_SUCCESS\0".as_ptr()) as *const u8);
__init[8] = ((b"EV_CONN_PROGRESS\0".as_ptr()) as *const u8);
__init[9] = ((b"EV_STA_CONN_START\0".as_ptr()) as *const u8);
__init[10] = ((b"EV_DFS_CAC_WAIT\0".as_ptr()) as *const u8);
__init[11] = ((b"EV_DFS_CAC_COMPLETED\0".as_ptr()) as *const u8);
__init[12] = ((b"EV_DOWN\0".as_ptr()) as *const u8);
__init[13] = ((b"EV_CONNECTION_FAIL\0".as_ptr()) as *const u8);
__init[14] = ((b"EV_STOP_RESP\0".as_ptr()) as *const u8);
__init[15] = ((b"EV_STOP_FAIL\0".as_ptr()) as *const u8);
__init[16] = ((b"EV_DOWN_FAIL\0".as_ptr()) as *const u8);
__init[17] = ((b"EV_DISCONNECT_COMPLETE\0".as_ptr()) as *const u8);
__init[18] = ((b"EV_SUSPEND_RESTART\0".as_ptr()) as *const u8);
__init[19] = ((b"EV_HOST_RESTART\0".as_ptr()) as *const u8);
__init[20] = ((b"EV_UP_HOST_RESTART\0".as_ptr()) as *const u8);
__init[21] = ((b"EV_FW_VDEV_RESTART\0".as_ptr()) as *const u8);
__init[22] = ((b"EV_UP_FAIL\0".as_ptr()) as *const u8);
__init[23] = ((b"EV_RADAR_DETECTED\0".as_ptr()) as *const u8);
__init[24] = ((b"EV_CSA_RESTART\0".as_ptr()) as *const u8);
__init[25] = ((b"EV_CSA_COMPLETE\0".as_ptr()) as *const u8);
__init[26] = ((b"EV_MLME_DOWN_REQ\0".as_ptr()) as *const u8);
__init[27] = ((b"EV_DOWN_COMPLETE\0".as_ptr()) as *const u8);
__init[28] = ((b"EV_ROAM\0".as_ptr()) as *const u8);
__init[29] = ((b"EV_STOP_REQ\0".as_ptr()) as *const u8);
__init[30] = ((b"EV_CHAN_SWITCH_DISABLED\0".as_ptr()) as *const u8);
__init[31] = ((b"EV_MLO_SYNC_COMPLETE\0".as_ptr()) as *const u8);
__init[32] = ((b"EV_SUSPEND_CSA_RESTART\0".as_ptr()) as *const u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut sm_info: [wlan_sm_state_info; 21] = unsafe { { let mut __init: [wlan_sm_state_info; 21] = core::mem::zeroed();
__init[0].state = (0 as u8);
__init[0].parent_state = (((255 as i32)) as u8);
__init[0].initial_substate = (((255 as i32)) as u8);
__init[0].has_substates = (((1 as i32)) as u8);
__init[0].name = ((b"INIT\0".as_ptr()) as *const u8);
__init[0].wlan_sm_entry = Some(mlme_vdev_state_init_entry);
__init[0].wlan_sm_exit = Some(mlme_vdev_state_init_exit);
__init[0].wlan_sm_event = Some(mlme_vdev_state_init_event);
__init[1].state = (((1 as i32)) as u8);
__init[1].parent_state = (((255 as i32)) as u8);
__init[1].initial_substate = (((255 as i32)) as u8);
__init[1].has_substates = (((1 as i32)) as u8);
__init[1].name = ((b"START\0".as_ptr()) as *const u8);
__init[1].wlan_sm_entry = Some(mlme_vdev_state_start_entry);
__init[1].wlan_sm_exit = Some(mlme_vdev_state_start_exit);
__init[1].wlan_sm_event = Some(mlme_vdev_state_start_event);
__init[2].state = (((2 as i32)) as u8);
__init[2].parent_state = (((255 as i32)) as u8);
__init[2].initial_substate = (((255 as i32)) as u8);
__init[2].has_substates = (((1 as i32)) as u8);
__init[2].name = ((b"DFS_CAC_WAIT\0".as_ptr()) as *const u8);
__init[2].wlan_sm_entry = Some(mlme_vdev_state_dfs_cac_wait_entry);
__init[2].wlan_sm_exit = Some(mlme_vdev_state_dfs_cac_wait_exit);
__init[2].wlan_sm_event = Some(mlme_vdev_state_dfs_cac_wait_event);
__init[3].state = (((3 as i32)) as u8);
__init[3].parent_state = (((255 as i32)) as u8);
__init[3].initial_substate = (((255 as i32)) as u8);
__init[3].has_substates = (((1 as i32)) as u8);
__init[3].name = ((b"UP\0".as_ptr()) as *const u8);
__init[3].wlan_sm_entry = Some(mlme_vdev_state_up_entry);
__init[3].wlan_sm_exit = Some(mlme_vdev_state_up_exit);
__init[3].wlan_sm_event = Some(mlme_vdev_state_up_event);
__init[4].state = (((4 as i32)) as u8);
__init[4].parent_state = (((255 as i32)) as u8);
__init[4].initial_substate = (((255 as i32)) as u8);
__init[4].has_substates = (((1 as i32)) as u8);
__init[4].name = ((b"SUSPEND\0".as_ptr()) as *const u8);
__init[4].wlan_sm_entry = Some(mlme_vdev_state_suspend_entry);
__init[4].wlan_sm_exit = Some(mlme_vdev_state_suspend_exit);
__init[4].wlan_sm_event = Some(mlme_vdev_state_suspend_event);
__init[5].state = (((5 as i32)) as u8);
__init[5].parent_state = (((255 as i32)) as u8);
__init[5].initial_substate = (((15 as i32)) as u8);
__init[5].has_substates = (((1 as i32)) as u8);
__init[5].name = ((b"STOP\0".as_ptr()) as *const u8);
__init[5].wlan_sm_entry = Some(mlme_vdev_state_stop_entry);
__init[5].wlan_sm_exit = Some(mlme_vdev_state_stop_exit);
__init[5].wlan_sm_event = Some(mlme_vdev_state_stop_event);
__init[6].state = (((6 as i32)) as u8);
__init[6].parent_state = (((255 as i32)) as u8);
__init[6].initial_substate = (((255 as i32)) as u8);
__init[6].has_substates = (0 as u8);
__init[6].name = ((b"INVALID\0".as_ptr()) as *const u8);
__init[6].wlan_sm_entry = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void)>::None);
__init[6].wlan_sm_exit = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void)>::None);
__init[6].wlan_sm_event = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u16, u16, *mut core::ffi::c_void) -> bool>::None);
__init[7].state = (((7 as i32)) as u8);
__init[7].parent_state = (((1 as i32)) as u8);
__init[7].initial_substate = (((255 as i32)) as u8);
__init[7].has_substates = (0 as u8);
__init[7].name = ((b"ST-START_PROG\0".as_ptr()) as *const u8);
__init[7].wlan_sm_entry = Some(mlme_vdev_subst_start_start_progress_entry);
__init[7].wlan_sm_exit = Some(mlme_vdev_subst_start_start_progress_exit);
__init[7].wlan_sm_event = Some(mlme_vdev_subst_start_start_progress_event);
__init[8].state = (((8 as i32)) as u8);
__init[8].parent_state = (((1 as i32)) as u8);
__init[8].initial_substate = (((255 as i32)) as u8);
__init[8].has_substates = (0 as u8);
__init[8].name = ((b"ST-RESTART_PROG\0".as_ptr()) as *const u8);
__init[8].wlan_sm_entry = Some(mlme_vdev_subst_start_restart_progress_entry);
__init[8].wlan_sm_exit = Some(mlme_vdev_subst_start_restart_progress_exit);
__init[8].wlan_sm_event = Some(mlme_vdev_subst_start_restart_progress_event);
__init[9].state = (((9 as i32)) as u8);
__init[9].parent_state = (((1 as i32)) as u8);
__init[9].initial_substate = (((255 as i32)) as u8);
__init[9].has_substates = (0 as u8);
__init[9].name = ((b"ST-CONN_PROG\0".as_ptr()) as *const u8);
__init[9].wlan_sm_entry = Some(mlme_vdev_subst_start_conn_progress_entry);
__init[9].wlan_sm_exit = Some(mlme_vdev_subst_start_conn_progress_exit);
__init[9].wlan_sm_event = Some(mlme_vdev_subst_start_conn_progress_event);
__init[10].state = (((10 as i32)) as u8);
__init[10].parent_state = (((1 as i32)) as u8);
__init[10].initial_substate = (((255 as i32)) as u8);
__init[10].has_substates = (0 as u8);
__init[10].name = ((b"ST-DISCONN_PROG\0".as_ptr()) as *const u8);
__init[10].wlan_sm_entry = Some(mlme_vdev_subst_start_disconn_progress_entry);
__init[10].wlan_sm_exit = Some(mlme_vdev_subst_start_disconn_progress_exit);
__init[10].wlan_sm_event = Some(mlme_vdev_subst_start_disconn_progress_event);
__init[11].state = (((11 as i32)) as u8);
__init[11].parent_state = (((4 as i32)) as u8);
__init[11].initial_substate = (((255 as i32)) as u8);
__init[11].has_substates = (0 as u8);
__init[11].name = ((b"SP-SUSPEND_DOWN\0".as_ptr()) as *const u8);
__init[11].wlan_sm_entry = Some(mlme_vdev_subst_suspend_suspend_down_entry);
__init[11].wlan_sm_exit = Some(mlme_vdev_subst_suspend_suspend_down_exit);
__init[11].wlan_sm_event = Some(mlme_vdev_subst_suspend_suspend_down_event);
__init[12].state = (((12 as i32)) as u8);
__init[12].parent_state = (((4 as i32)) as u8);
__init[12].initial_substate = (((255 as i32)) as u8);
__init[12].has_substates = (0 as u8);
__init[12].name = ((b"SP-SUSPEND_RESTART\0".as_ptr()) as *const u8);
__init[12].wlan_sm_entry = Some(mlme_vdev_subst_suspend_suspend_restart_entry);
__init[12].wlan_sm_exit = Some(mlme_vdev_subst_suspend_suspend_restart_exit);
__init[12].wlan_sm_event = Some(mlme_vdev_subst_suspend_suspend_restart_event);
__init[13].state = (((13 as i32)) as u8);
__init[13].parent_state = (((4 as i32)) as u8);
__init[13].initial_substate = (((255 as i32)) as u8);
__init[13].has_substates = (0 as u8);
__init[13].name = ((b"SP-HOST_RESTART\0".as_ptr()) as *const u8);
__init[13].wlan_sm_entry = Some(mlme_vdev_subst_suspend_host_restart_entry);
__init[13].wlan_sm_exit = Some(mlme_vdev_subst_suspend_host_restart_exit);
__init[13].wlan_sm_event = Some(mlme_vdev_subst_suspend_host_restart_event);
__init[14].state = (((14 as i32)) as u8);
__init[14].parent_state = (((4 as i32)) as u8);
__init[14].initial_substate = (((255 as i32)) as u8);
__init[14].has_substates = (0 as u8);
__init[14].name = ((b"SP-CSA_RESTART\0".as_ptr()) as *const u8);
__init[14].wlan_sm_entry = Some(mlme_vdev_subst_suspend_csa_restart_entry);
__init[14].wlan_sm_exit = Some(mlme_vdev_subst_suspend_csa_restart_exit);
__init[14].wlan_sm_event = Some(mlme_vdev_subst_suspend_csa_restart_event);
__init[15].state = (((15 as i32)) as u8);
__init[15].parent_state = (((5 as i32)) as u8);
__init[15].initial_substate = (((255 as i32)) as u8);
__init[15].has_substates = (0 as u8);
__init[15].name = ((b"STOP-STOP_PROG\0".as_ptr()) as *const u8);
__init[15].wlan_sm_entry = Some(mlme_vdev_subst_stop_stop_progress_entry);
__init[15].wlan_sm_exit = Some(mlme_vdev_subst_stop_stop_progress_exit);
__init[15].wlan_sm_event = Some(mlme_vdev_subst_stop_stop_progress_event);
__init[16].state = (((16 as i32)) as u8);
__init[16].parent_state = (((5 as i32)) as u8);
__init[16].initial_substate = (((255 as i32)) as u8);
__init[16].has_substates = (0 as u8);
__init[16].name = ((b"STOP-DOWN_PROG\0".as_ptr()) as *const u8);
__init[16].wlan_sm_entry = Some(mlme_vdev_subst_stop_down_progress_entry);
__init[16].wlan_sm_exit = Some(mlme_vdev_subst_stop_down_progress_exit);
__init[16].wlan_sm_event = Some(mlme_vdev_subst_stop_down_progress_event);
__init[17].state = (((17 as i32)) as u8);
__init[17].parent_state = (((255 as i32)) as u8);
__init[17].initial_substate = (((255 as i32)) as u8);
__init[17].has_substates = (0 as u8);
__init[17].name = ((b"IDLE\0".as_ptr()) as *const u8);
__init[17].wlan_sm_entry = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void)>::None);
__init[17].wlan_sm_exit = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void)>::None);
__init[17].wlan_sm_event = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u16, u16, *mut core::ffi::c_void) -> bool>::None);
__init[18].state = (((18 as i32)) as u8);
__init[18].parent_state = (((3 as i32)) as u8);
__init[18].initial_substate = (((255 as i32)) as u8);
__init[18].has_substates = (0 as u8);
__init[18].name = ((b"UP-MLO_SYNC_WAIT\0".as_ptr()) as *const u8);
__init[18].wlan_sm_entry = Some(mlme_vdev_subst_mlo_sync_wait_entry);
__init[18].wlan_sm_exit = Some(mlme_vdev_subst_mlo_sync_wait_exit);
__init[18].wlan_sm_event = Some(mlme_vdev_subst_mlo_sync_wait_event);
__init[19].state = (((19 as i32)) as u8);
__init[19].parent_state = (((3 as i32)) as u8);
__init[19].initial_substate = (((255 as i32)) as u8);
__init[19].has_substates = (0 as u8);
__init[19].name = ((b"UP-UP_ACTIVE\0".as_ptr()) as *const u8);
__init[19].wlan_sm_entry = Some(mlme_vdev_subst_up_active_entry);
__init[19].wlan_sm_exit = Some(mlme_vdev_subst_up_active_exit);
__init[19].wlan_sm_event = Some(mlme_vdev_subst_up_active_event);
__init[20].state = (((20 as i32)) as u8);
__init[20].parent_state = (((255 as i32)) as u8);
__init[20].initial_substate = (((255 as i32)) as u8);
__init[20].has_substates = (0 as u8);
__init[20].name = ((b"INVALID\0".as_ptr()) as *const u8);
__init[20].wlan_sm_entry = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void)>::None);
__init[20].wlan_sm_exit = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void)>::None);
__init[20].wlan_sm_event = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u16, u16, *mut core::ffi::c_void) -> bool>::None);
__init } };
}
use __globals::vdev_sm_event_names;
pub use __globals::sm_info;

// source line 39
unsafe extern "C" fn mlme_vdev_set_state(mut vdev: *mut wlan_objmgr_vdev, mut state: u32) {
    if ((state) < ((((6 as i32)) as u32))) {
        ((*(vdev)).vdev_mlme).mlme_state = state;
    } else {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlme state (%d) is invalid\0".as_ptr()) as *const u8), ((b"mlme_vdev_set_state\0".as_ptr()) as *const u8), state);
        {
            {
            }
        }
    }
}

// source line 59
unsafe extern "C" fn mlme_vdev_set_substate(mut vdev: *mut wlan_objmgr_vdev, mut substate: u32) {
    if ((((substate) > ((((6 as i32)) as u32)))) && (((substate) < ((((20 as i32)) as u32))))) {
        ((*(vdev)).vdev_mlme).mlme_substate = substate;
    } else {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  mlme sub state (%d) is invalid\0".as_ptr()) as *const u8), ((b"mlme_vdev_set_substate\0".as_ptr()) as *const u8), substate);
        {
            {
            }
        }
    }
}

// source line 80
unsafe extern "C" fn mlme_vdev_sm_state_update(mut vdev_mlme: *mut vdev_mlme_obj, mut state: u32, mut substate: u32) {
    let mut vdev: *mut wlan_objmgr_vdev = (*(vdev_mlme)).vdev;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  VDEV is NULL\0".as_ptr()) as *const u8), ((b"mlme_vdev_sm_state_update\0".as_ptr()) as *const u8));
        {
            {
            }
        }
    }
    mlme_vdev_set_state(vdev, state);
    mlme_vdev_set_substate(vdev, substate);
}

// source line 105
unsafe extern "C" fn mlme_vdev_sm_transition_to(mut vdev_mlme: *mut vdev_mlme_obj, mut state: u32) {
    wlan_sm_transition_to((*(vdev_mlme)).sm_hdl, ((state) as u8));
}

// source line 119
unsafe extern "C" fn mlme_vdev_state_init_entry(mut ctx: *mut core::ffi::c_void) {
    let mut vdev_mlme: *mut vdev_mlme_obj = ((ctx) as *mut vdev_mlme_obj);
    mlme_vdev_sm_state_update(vdev_mlme, (0 as u32), (((17 as i32)) as u32));
}

// source line 135
unsafe extern "C" fn mlme_vdev_state_init_exit(mut ctx: *mut core::ffi::c_void) {
}

// source line 152
unsafe extern "C" fn mlme_vdev_state_init_event(mut ctx: *mut core::ffi::c_void, mut event: u16, mut event_data_len: u16, mut event_data: *mut core::ffi::c_void) -> bool {
    let mut vdev_mlme: *mut vdev_mlme_obj = ((ctx) as *mut vdev_mlme_obj);
    let mut status: bool = false;
    let mut mode: u32 = 0 as u32;
    let mut sm_status: u32 = 0 as u32;
    mode = wlan_vdev_mlme_get_opmode((*(vdev_mlme)).vdev);
    let __kf_sw_s_1: usize = match ((((event) as i32)) as i128) {
        0 => 0,
        12 => 1,
        27 => 2,
        5 => 3,
        28 => 4,
        _ => 5,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 0 {
            if ((mlme_vdev_validate_basic_params(vdev_mlme, event_data_len, event_data)) == ((0 as u32))) {
                mlme_vdev_sm_transition_to(vdev_mlme, (((1 as i32)) as u32));
                mlme_vdev_sm_deliver_event(vdev_mlme, (((1 as i32)) as u32), event_data_len, event_data);
                status = ((1 as i32)) != 0;
            } else {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to validate vdev init params to move to START state\0".as_ptr()) as *const u8), ((b"mlme_vdev_state_init_event\0".as_ptr()) as *const u8));
                if ((mode) == ((0 as u32))) {
                    status = ((0 as i32)) != 0;
                } else {
                    status = ((1 as i32)) != 0;
                }
                mlme_vdev_notify_down_complete(vdev_mlme, event_data_len, event_data);
            }
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 1 {
            mlme_vdev_init_down(vdev_mlme);
        }
        if __kf_sw_s_1 <= 3 {
            mlme_vdev_notify_down_complete(vdev_mlme, event_data_len, event_data);
            mlme_vdev_down_cmpl_notify_mlo_mgr(vdev_mlme);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 4 {
            if wlan_vdev_mlme_is_mlo_link_vdev((*(vdev_mlme)).vdev) {
                mlme_vdev_sm_transition_to(vdev_mlme, (((3 as i32)) as u32));
                sm_status = mlme_vdev_sm_deliver_event(vdev_mlme, ((event) as u32), event_data_len, event_data);
                status = (!((sm_status) != 0));
                if (((0 as u32)) != (sm_status)) {
                    mlme_vdev_sm_transition_to(vdev_mlme, (0 as u32));
                }
            } else {
                status = ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 5 {
            status = ((0 as i32)) != 0;
            break '__kf_sw_1;
        }
    }
    return status;
}

// source line 249
unsafe extern "C" fn mlme_vdev_state_start_entry(mut ctx: *mut core::ffi::c_void) {
    let mut vdev_mlme: *mut vdev_mlme_obj = ((ctx) as *mut vdev_mlme_obj);
    mlme_vdev_sm_state_update(vdev_mlme, (((1 as i32)) as u32), (((17 as i32)) as u32));
}

// source line 265
unsafe extern "C" fn mlme_vdev_state_start_exit(mut ctx: *mut core::ffi::c_void) {
}

// source line 282
unsafe extern "C" fn mlme_vdev_state_start_event(mut ctx: *mut core::ffi::c_void, mut event: u16, mut event_data_len: u16, mut event_data: *mut core::ffi::c_void) -> bool {
    let mut vdev_mlme: *mut vdev_mlme_obj = ((ctx) as *mut vdev_mlme_obj);
    let mut status: bool = false;
    match ((((event) as i32)) as i128) {
        1 => '__kf_sw_1: {
            mlme_vdev_sm_transition_to(vdev_mlme, (((7 as i32)) as u32));
            mlme_vdev_sm_deliver_event(vdev_mlme, ((event) as u32), event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        2 | 23 => '__kf_sw_1: {
            mlme_vdev_sm_transition_to(vdev_mlme, (((8 as i32)) as u32));
            mlme_vdev_sm_deliver_event(vdev_mlme, ((event) as u32), event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            mlme_vdev_sm_transition_to(vdev_mlme, (((9 as i32)) as u32));
            mlme_vdev_sm_deliver_event(vdev_mlme, ((event) as u32), event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            status = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
    }
    return status;
}

// source line 331
unsafe extern "C" fn mlme_vdev_state_dfs_cac_wait_entry(mut ctx: *mut core::ffi::c_void) {
    let mut vdev_mlme: *mut vdev_mlme_obj = ((ctx) as *mut vdev_mlme_obj);
    mlme_vdev_sm_state_update(vdev_mlme, (((2 as i32)) as u32), (((17 as i32)) as u32));
}

// source line 347
unsafe extern "C" fn mlme_vdev_state_dfs_cac_wait_exit(mut ctx: *mut core::ffi::c_void) {
}

// source line 364
unsafe extern "C" fn mlme_vdev_state_dfs_cac_wait_event(mut ctx: *mut core::ffi::c_void, mut event: u16, mut event_data_len: u16, mut event_data: *mut core::ffi::c_void) -> bool {
    let mut vdev_mlme: *mut vdev_mlme_obj = ((ctx) as *mut vdev_mlme_obj);
    let mut mode: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: bool = false;
    vdev = (*(vdev_mlme)).vdev;
    mode = wlan_vdev_mlme_get_opmode(vdev);
    match ((((event) as i32)) as i128) {
        10 => '__kf_sw_1: {
            mlme_vdev_dfs_cac_wait_notify(vdev_mlme);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            mlme_vdev_dfs_cac_timer_stop(vdev_mlme, event_data_len, event_data);
            mlme_vdev_sm_transition_to(vdev_mlme, (((4 as i32)) as u32));
            mlme_vdev_sm_deliver_event(vdev_mlme, (((12 as i32)) as u32), event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        23 => '__kf_sw_1: {
            mlme_vdev_sm_transition_to(vdev_mlme, (((1 as i32)) as u32));
            mlme_vdev_sm_deliver_event(vdev_mlme, (((2 as i32)) as u32), event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            if ((mode) == ((0 as u32))) {
                mlme_vdev_sm_transition_to(vdev_mlme, (((1 as i32)) as u32));
                mlme_vdev_sm_deliver_event(vdev_mlme, (((9 as i32)) as u32), event_data_len, event_data);
            } else {
                mlme_vdev_sm_transition_to(vdev_mlme, (((3 as i32)) as u32));
                mlme_vdev_sm_deliver_event(vdev_mlme, (((7 as i32)) as u32), event_data_len, event_data);
            }
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            status = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
    }
    return status;
}

// source line 442
unsafe extern "C" fn mlme_vdev_state_up_entry(mut ctx: *mut core::ffi::c_void) {
    let mut vdev_mlme: *mut vdev_mlme_obj = ((ctx) as *mut vdev_mlme_obj);
    mlme_vdev_sm_state_update(vdev_mlme, (((3 as i32)) as u32), (((17 as i32)) as u32));
}

// source line 458
unsafe extern "C" fn mlme_vdev_state_up_exit(mut ctx: *mut core::ffi::c_void) {
}

// source line 475
unsafe extern "C" fn mlme_vdev_state_up_event(mut ctx: *mut core::ffi::c_void, mut event: u16, mut event_data_len: u16, mut event_data: *mut core::ffi::c_void) -> bool {
    let mut vdev_mlme: *mut vdev_mlme_obj = ((ctx) as *mut vdev_mlme_obj);
    let mut mode: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: bool = false;
    let mut sm_status: u32 = 0 as u32;
    vdev = (*(vdev_mlme)).vdev;
    mode = wlan_vdev_mlme_get_opmode(vdev);
    match ((((event) as i32)) as i128) {
        7 => '__kf_sw_1: {
            if (((((wlan_vdev_mlme_is_mlo_ap(vdev)) as i32)) != 0) && ((!(wlan_vdev_mlme_is_mlo_ap_sync_disabled(vdev))))) {
                mlme_vdev_sm_transition_to(vdev_mlme, (((18 as i32)) as u32));
                mlme_vdev_notify_mlo_sync_wait_entry(vdev_mlme);
            } else {
                mlme_vdev_sm_transition_to(vdev_mlme, (((19 as i32)) as u32));
            }
            mlme_vdev_sm_deliver_event(vdev_mlme, ((event) as u32), event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        20 => '__kf_sw_1: {
            mlme_vdev_sm_transition_to(vdev_mlme, (((19 as i32)) as u32));
            mlme_vdev_sm_deliver_event(vdev_mlme, ((event) as u32), event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        28 => '__kf_sw_1: {
            if wlan_vdev_mlme_is_mlo_link_vdev((*(vdev_mlme)).vdev) {
                mlme_vdev_sm_transition_to(vdev_mlme, (((19 as i32)) as u32));
                sm_status = mlme_vdev_sm_deliver_event(vdev_mlme, ((event) as u32), event_data_len, event_data);
                status = (!((sm_status) != 0));
            } else {
                status = ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            status = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
    }
    return status;
}

// source line 554
unsafe extern "C" fn mlme_vdev_state_suspend_entry(mut ctx: *mut core::ffi::c_void) {
    let mut vdev_mlme: *mut vdev_mlme_obj = ((ctx) as *mut vdev_mlme_obj);
    mlme_vdev_sm_state_update(vdev_mlme, (((4 as i32)) as u32), (((17 as i32)) as u32));
}

// source line 570
unsafe extern "C" fn mlme_vdev_state_suspend_exit(mut ctx: *mut core::ffi::c_void) {
}

// source line 587
unsafe extern "C" fn mlme_vdev_state_suspend_event(mut ctx: *mut core::ffi::c_void, mut event: u16, mut event_data_len: u16, mut event_data: *mut core::ffi::c_void) -> bool {
    let mut vdev_mlme: *mut vdev_mlme_obj = ((ctx) as *mut vdev_mlme_obj);
    let mut status: bool = false;
    match ((((event) as i32)) as i128) {
        12 | 6 => '__kf_sw_1: {
            mlme_vdev_sm_transition_to(vdev_mlme, (((11 as i32)) as u32));
            mlme_vdev_sm_deliver_event(vdev_mlme, ((event) as u32), event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        18 => '__kf_sw_1: {
            mlme_vdev_sm_transition_to(vdev_mlme, (((12 as i32)) as u32));
            mlme_vdev_sm_deliver_event(vdev_mlme, ((event) as u32), event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        19 => '__kf_sw_1: {
            mlme_vdev_sm_transition_to(vdev_mlme, (((13 as i32)) as u32));
            mlme_vdev_sm_deliver_event(vdev_mlme, ((event) as u32), event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        24 => '__kf_sw_1: {
            mlme_vdev_sm_transition_to(vdev_mlme, (((14 as i32)) as u32));
            mlme_vdev_sm_deliver_event(vdev_mlme, ((event) as u32), event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        22 => '__kf_sw_1: {
            mlme_vdev_sm_transition_to(vdev_mlme, (((11 as i32)) as u32));
            mlme_vdev_sm_deliver_event(vdev_mlme, (((12 as i32)) as u32), event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            status = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
    }
    return status;
}

// source line 652
unsafe extern "C" fn mlme_vdev_state_stop_entry(mut ctx: *mut core::ffi::c_void) {
    let mut vdev_mlme: *mut vdev_mlme_obj = ((ctx) as *mut vdev_mlme_obj);
    mlme_vdev_sm_state_update(vdev_mlme, (((5 as i32)) as u32), (((17 as i32)) as u32));
}

// source line 668
unsafe extern "C" fn mlme_vdev_state_stop_exit(mut ctx: *mut core::ffi::c_void) {
}

// source line 685
unsafe extern "C" fn mlme_vdev_state_stop_event(mut ctx: *mut core::ffi::c_void, mut event: u16, mut event_data_len: u16, mut event_data: *mut core::ffi::c_void) -> bool {
    {
        {
        }
    }
    return ((0 as i32)) != 0;
}

// source line 702
unsafe extern "C" fn mlme_vdev_subst_start_start_progress_entry(mut ctx: *mut core::ffi::c_void) {
    let mut vdev_mlme: *mut vdev_mlme_obj = ((ctx) as *mut vdev_mlme_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (*(vdev_mlme)).vdev;
    if ((wlan_vdev_mlme_get_state(vdev)) != ((((1 as i32)) as u32))) {
        {
        }
    }
    mlme_vdev_set_substate(vdev, (((7 as i32)) as u32));
}

// source line 724
unsafe extern "C" fn mlme_vdev_subst_start_start_progress_exit(mut ctx: *mut core::ffi::c_void) {
}

// source line 742
unsafe extern "C" fn mlme_vdev_subst_start_start_progress_event(mut ctx: *mut core::ffi::c_void, mut event: u16, mut event_data_len: u16, mut event_data: *mut core::ffi::c_void) -> bool {
    let mut vdev_mlme: *mut vdev_mlme_obj = ((ctx) as *mut vdev_mlme_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: bool = false;
    vdev = (*(vdev_mlme)).vdev;
    match ((((event) as i32)) as i128) {
        1 => '__kf_sw_1: {
            mlme_vdev_start_send(vdev_mlme, event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        23 => '__kf_sw_1: {
            mlme_vdev_sm_transition_to(vdev_mlme, (((8 as i32)) as u32));
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        3 | 4 => '__kf_sw_1: {
            mlme_vdev_sm_transition_to(vdev_mlme, (((9 as i32)) as u32));
            mlme_vdev_sm_deliver_event(vdev_mlme, (((8 as i32)) as u32), event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            mlme_vdev_start_req_failed(vdev_mlme, event_data_len, event_data);
            mlme_vdev_sm_transition_to(vdev_mlme, (0 as u32));
            mlme_vdev_sm_deliver_event(vdev_mlme, ((event) as u32), event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            mlme_vdev_sm_transition_to(vdev_mlme, (((10 as i32)) as u32));
            mlme_vdev_stop_start_send(vdev_mlme, (0 as u8), event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            status = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
    }
    return status;
}

// source line 809
unsafe extern "C" fn mlme_vdev_subst_start_restart_progress_entry(mut ctx: *mut core::ffi::c_void) {
    let mut vdev_mlme: *mut vdev_mlme_obj = ((ctx) as *mut vdev_mlme_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (*(vdev_mlme)).vdev;
    if ((wlan_vdev_mlme_get_state(vdev)) != ((((1 as i32)) as u32))) {
        {
        }
    }
    mlme_vdev_set_substate(vdev, (((8 as i32)) as u32));
}

// source line 831
unsafe extern "C" fn mlme_vdev_subst_start_restart_progress_exit(mut ctx: *mut core::ffi::c_void) {
}

// source line 849
unsafe extern "C" fn mlme_vdev_subst_start_restart_progress_event(mut ctx: *mut core::ffi::c_void, mut event: u16, mut event_data_len: u16, mut event_data: *mut core::ffi::c_void) -> bool {
    let mut vdev_mlme: *mut vdev_mlme_obj = ((ctx) as *mut vdev_mlme_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: bool = false;
    vdev = (*(vdev_mlme)).vdev;
    match ((((event) as i32)) as i128) {
        2 | 3 => '__kf_sw_1: {
            mlme_vdev_restart_send(vdev_mlme, event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            mlme_vdev_sm_transition_to(vdev_mlme, (((9 as i32)) as u32));
            mlme_vdev_sm_deliver_event(vdev_mlme, (((8 as i32)) as u32), event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            mlme_vdev_sm_transition_to(vdev_mlme, (((4 as i32)) as u32));
            mlme_vdev_sm_deliver_event(vdev_mlme, ((event) as u32), event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            mlme_vdev_sm_transition_to(vdev_mlme, (((10 as i32)) as u32));
            mlme_vdev_stop_start_send(vdev_mlme, (((1 as i32)) as u8), event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        23 => '__kf_sw_1: {
            {
                {
                }
            }
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            status = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
    }
    return status;
}

// source line 917
unsafe extern "C" fn mlme_vdev_subst_start_conn_progress_entry(mut ctx: *mut core::ffi::c_void) {
    let mut vdev_mlme: *mut vdev_mlme_obj = ((ctx) as *mut vdev_mlme_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (*(vdev_mlme)).vdev;
    if ((wlan_vdev_mlme_get_state(vdev)) != ((((1 as i32)) as u32))) {
        {
        }
    }
    mlme_vdev_set_substate(vdev, (((9 as i32)) as u32));
}

// source line 939
unsafe extern "C" fn mlme_vdev_subst_start_conn_progress_exit(mut ctx: *mut core::ffi::c_void) {
    let mut vdev_mlme: *mut vdev_mlme_obj = ((ctx) as *mut vdev_mlme_obj);
    mlme_vdev_notify_start_state_exit(vdev_mlme);
}

// source line 959
unsafe extern "C" fn mlme_vdev_subst_start_conn_progress_event(mut ctx: *mut core::ffi::c_void, mut event: u16, mut event_data_len: u16, mut event_data: *mut core::ffi::c_void) -> bool {
    let mut vdev_mlme: *mut vdev_mlme_obj = ((ctx) as *mut vdev_mlme_obj);
    let mut mode: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: bool = false;
    vdev = (*(vdev_mlme)).vdev;
    mode = wlan_vdev_mlme_get_opmode(vdev);
    match ((((event) as i32)) as i128) {
        8 => '__kf_sw_1: {
            if ((mlme_vdev_start_continue(vdev_mlme, event_data_len, event_data)) != ((0 as u32))) {
                mlme_vdev_sm_deliver_event(vdev_mlme, (((13 as i32)) as u32), event_data_len, event_data);
            } else {
                mlme_vdev_start_rsp_notify_mlo_mgr(vdev_mlme);
            }
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            mlme_vdev_sm_transition_to(vdev_mlme, (((2 as i32)) as u32));
            mlme_vdev_sm_deliver_event(vdev_mlme, ((event) as u32), event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            mlme_vdev_sm_transition_to(vdev_mlme, (((3 as i32)) as u32));
            mlme_vdev_sm_deliver_event(vdev_mlme, ((event) as u32), event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            if ((mode) != ((0 as u32))) {
                {
                }
            }
            mlme_vdev_sta_conn_start(vdev_mlme, event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        23 => '__kf_sw_1: {
            if ((mode) != ((0 as u32))) {
                {
                }
            }
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        12 | 13 => '__kf_sw_1: {
            mlme_vdev_sm_transition_to(vdev_mlme, (((10 as i32)) as u32));
            mlme_vdev_sm_deliver_event(vdev_mlme, ((event) as u32), event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            status = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
    }
    return status;
}

// source line 1047
unsafe extern "C" fn mlme_vdev_subst_start_disconn_progress_entry(mut ctx: *mut core::ffi::c_void) {
    let mut vdev_mlme: *mut vdev_mlme_obj = ((ctx) as *mut vdev_mlme_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (*(vdev_mlme)).vdev;
    if ((wlan_vdev_mlme_get_state(vdev)) != ((((1 as i32)) as u32))) {
        {
        }
    }
    mlme_vdev_set_substate(vdev, (((10 as i32)) as u32));
}

// source line 1069
unsafe extern "C" fn mlme_vdev_subst_start_disconn_progress_exit(mut ctx: *mut core::ffi::c_void) {
}

// source line 1087
unsafe extern "C" fn mlme_vdev_subst_start_disconn_progress_event(mut ctx: *mut core::ffi::c_void, mut event: u16, mut event_data_len: u16, mut event_data: *mut core::ffi::c_void) -> bool {
    let mut vdev_mlme: *mut vdev_mlme_obj = ((ctx) as *mut vdev_mlme_obj);
    let mut status: bool = false;
    match ((((event) as i32)) as i128) {
        3 | 13 => '__kf_sw_1: {
            mlme_vdev_sm_transition_to(vdev_mlme, (((5 as i32)) as u32));
            mlme_vdev_sm_deliver_event(vdev_mlme, (((29 as i32)) as u32), event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        4 | 6 => '__kf_sw_1: {
            mlme_vdev_sm_transition_to(vdev_mlme, (((4 as i32)) as u32));
            mlme_vdev_sm_deliver_event(vdev_mlme, (((12 as i32)) as u32), event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            mlme_vdev_sm_transition_to(vdev_mlme, (0 as u32));
            mlme_vdev_sm_deliver_event(vdev_mlme, ((event) as u32), event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            mlme_vdev_sta_disconn_start(vdev_mlme, event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            status = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
    }
    return status;
}

// source line 1140
unsafe extern "C" fn mlme_vdev_subst_suspend_suspend_down_entry(mut ctx: *mut core::ffi::c_void) {
    let mut vdev_mlme: *mut vdev_mlme_obj = ((ctx) as *mut vdev_mlme_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (*(vdev_mlme)).vdev;
    if ((wlan_vdev_mlme_get_state(vdev)) != ((((4 as i32)) as u32))) {
        {
        }
    }
    mlme_vdev_set_substate(vdev, (((11 as i32)) as u32));
}

// source line 1162
unsafe extern "C" fn mlme_vdev_subst_suspend_suspend_down_exit(mut ctx: *mut core::ffi::c_void) {
}

// source line 1180
unsafe extern "C" fn mlme_vdev_subst_suspend_suspend_down_event(mut ctx: *mut core::ffi::c_void, mut event: u16, mut event_data_len: u16, mut event_data: *mut core::ffi::c_void) -> bool {
    let mut vdev_mlme: *mut vdev_mlme_obj = ((ctx) as *mut vdev_mlme_obj);
    let mut status: bool = false;
    match ((((event) as i32)) as i128) {
        12 | 6 => '__kf_sw_1: {
            mlme_vdev_disconnect_peers(vdev_mlme, event_data_len, event_data, ((0 as i32)) != 0);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            mlme_vdev_sm_transition_to(vdev_mlme, (((5 as i32)) as u32));
            mlme_vdev_sm_deliver_event(vdev_mlme, (((29 as i32)) as u32), event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            status = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
    }
    return status;
}

// source line 1219
unsafe extern "C" fn mlme_vdev_subst_suspend_suspend_restart_entry(mut ctx: *mut core::ffi::c_void) {
    let mut vdev_mlme: *mut vdev_mlme_obj = ((ctx) as *mut vdev_mlme_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (*(vdev_mlme)).vdev;
    if ((wlan_vdev_mlme_get_state(vdev)) != ((((4 as i32)) as u32))) {
        {
        }
    }
    mlme_vdev_set_substate(vdev, (((12 as i32)) as u32));
}

// source line 1241
unsafe extern "C" fn mlme_vdev_subst_suspend_suspend_restart_exit(mut ctx: *mut core::ffi::c_void) {
}

// source line 1259
unsafe extern "C" fn mlme_vdev_subst_suspend_suspend_restart_event(mut ctx: *mut core::ffi::c_void, mut event: u16, mut event_data_len: u16, mut event_data: *mut core::ffi::c_void) -> bool {
    let mut vdev_mlme: *mut vdev_mlme_obj = ((ctx) as *mut vdev_mlme_obj);
    let mut status: bool = false;
    match ((((event) as i32)) as i128) {
        18 => '__kf_sw_1: {
            mlme_vdev_disconnect_peers(vdev_mlme, event_data_len, event_data, ((0 as i32)) != 0);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            mlme_vdev_sm_transition_to(vdev_mlme, (((1 as i32)) as u32));
            mlme_vdev_sm_deliver_event(vdev_mlme, (((2 as i32)) as u32), event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            mlme_vdev_sm_transition_to(vdev_mlme, (((11 as i32)) as u32));
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        23 => '__kf_sw_1: {
            mlme_vdev_sm_transition_to(vdev_mlme, (((14 as i32)) as u32));
            mlme_vdev_sm_deliver_event(vdev_mlme, (((24 as i32)) as u32), event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        32 => '__kf_sw_1: {
            mlme_vdev_disconnect_peers(vdev_mlme, event_data_len, event_data, ((1 as i32)) != 0);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            status = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
    }
    return status;
}

// source line 1319
unsafe extern "C" fn mlme_vdev_subst_suspend_host_restart_entry(mut ctx: *mut core::ffi::c_void) {
    let mut vdev_mlme: *mut vdev_mlme_obj = ((ctx) as *mut vdev_mlme_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (*(vdev_mlme)).vdev;
    if ((wlan_vdev_mlme_get_state(vdev)) != ((((4 as i32)) as u32))) {
        {
        }
    }
    mlme_vdev_set_substate(vdev, (((13 as i32)) as u32));
}

// source line 1341
unsafe extern "C" fn mlme_vdev_subst_suspend_host_restart_exit(mut ctx: *mut core::ffi::c_void) {
}

// source line 1358
unsafe extern "C" fn mlme_vdev_subst_suspend_host_restart_event(mut ctx: *mut core::ffi::c_void, mut event: u16, mut event_data_len: u16, mut event_data: *mut core::ffi::c_void) -> bool {
    let mut vdev_mlme: *mut vdev_mlme_obj = ((ctx) as *mut vdev_mlme_obj);
    let mut status: bool = false;
    match ((((event) as i32)) as i128) {
        19 => '__kf_sw_1: {
            mlme_vdev_disconnect_peers(vdev_mlme, event_data_len, event_data, ((0 as i32)) != 0);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            mlme_vdev_sm_transition_to(vdev_mlme, (((3 as i32)) as u32));
            mlme_vdev_sm_deliver_event(vdev_mlme, (((20 as i32)) as u32), event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            mlme_vdev_sm_transition_to(vdev_mlme, (((11 as i32)) as u32));
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        23 => '__kf_sw_1: {
            mlme_vdev_sm_transition_to(vdev_mlme, (((14 as i32)) as u32));
            mlme_vdev_sm_deliver_event(vdev_mlme, (((24 as i32)) as u32), event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            status = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
    }
    return status;
}

// source line 1412
unsafe extern "C" fn mlme_vdev_subst_suspend_csa_restart_entry(mut ctx: *mut core::ffi::c_void) {
    let mut vdev_mlme: *mut vdev_mlme_obj = ((ctx) as *mut vdev_mlme_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (*(vdev_mlme)).vdev;
    if ((wlan_vdev_mlme_get_state(vdev)) != ((((4 as i32)) as u32))) {
        {
        }
    }
    mlme_vdev_set_substate(vdev, (((14 as i32)) as u32));
}

// source line 1434
unsafe extern "C" fn mlme_vdev_subst_suspend_csa_restart_exit(mut ctx: *mut core::ffi::c_void) {
}

// source line 1452
unsafe extern "C" fn mlme_vdev_subst_suspend_csa_restart_event(mut ctx: *mut core::ffi::c_void, mut event: u16, mut event_data_len: u16, mut event_data: *mut core::ffi::c_void) -> bool {
    let mut vdev_mlme: *mut vdev_mlme_obj = ((ctx) as *mut vdev_mlme_obj);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_vdev_get_psoc((*(vdev_mlme)).vdev);
    let mut status: bool = false;
    match ((((event) as i32)) as i128) {
        30 => '__kf_sw_1: {
            mlme_vdev_chan_switch_disable_notify_dfs(vdev_mlme);
            mlme_vdev_sm_transition_to(vdev_mlme, (((3 as i32)) as u32));
            mlme_vdev_sm_deliver_event(vdev_mlme, (((20 as i32)) as u32), event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        24 => '__kf_sw_1: {
            mlme_vdev_update_beacon(vdev_mlme, (((3 as i32)) as u32), event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        25 => '__kf_sw_1: {
            if ((((mlme_vdev_is_newchan_no_cac(vdev_mlme)) == ((0 as u32)))) || ((((mlme_max_chan_switch_is_set(psoc)) as i32)) != 0)) {
                mlme_vdev_sm_transition_to(vdev_mlme, (((1 as i32)) as u32));
                mlme_vdev_sm_deliver_event(vdev_mlme, (((2 as i32)) as u32), event_data_len, event_data);
            } else {
                mlme_vdev_sm_transition_to(vdev_mlme, (((12 as i32)) as u32));
                mlme_vdev_sm_deliver_event(vdev_mlme, (((32 as i32)) as u32), event_data_len, event_data);
            }
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            mlme_vdev_sm_transition_to(vdev_mlme, (((11 as i32)) as u32));
            mlme_vdev_sm_deliver_event(vdev_mlme, ((event) as u32), event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        23 => '__kf_sw_1: {
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            status = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
    }
    return status;
}

// source line 1530
unsafe extern "C" fn mlme_vdev_subst_stop_stop_progress_entry(mut ctx: *mut core::ffi::c_void) {
    let mut vdev_mlme: *mut vdev_mlme_obj = ((ctx) as *mut vdev_mlme_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (*(vdev_mlme)).vdev;
    if ((wlan_vdev_mlme_get_state(vdev)) != ((((5 as i32)) as u32))) {
        {
        }
    }
    mlme_vdev_set_substate(vdev, (((15 as i32)) as u32));
}

// source line 1552
unsafe extern "C" fn mlme_vdev_subst_stop_stop_progress_exit(mut ctx: *mut core::ffi::c_void) {
}

// source line 1570
unsafe extern "C" fn mlme_vdev_subst_stop_stop_progress_event(mut ctx: *mut core::ffi::c_void, mut event: u16, mut event_data_len: u16, mut event_data: *mut core::ffi::c_void) -> bool {
    let mut vdev_mlme: *mut vdev_mlme_obj = ((ctx) as *mut vdev_mlme_obj);
    let mut status: bool = false;
    match ((((event) as i32)) as i128) {
        29 => '__kf_sw_1: {
            mlme_vdev_stop_send(vdev_mlme, event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            mlme_vdev_stop_continue(vdev_mlme, event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        26 => '__kf_sw_1: {
            mlme_vdev_sm_transition_to(vdev_mlme, (((16 as i32)) as u32));
            mlme_vdev_sm_deliver_event(vdev_mlme, (((26 as i32)) as u32), event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            mlme_vdev_sm_transition_to(vdev_mlme, (((16 as i32)) as u32));
            mlme_vdev_sm_deliver_event(vdev_mlme, (((26 as i32)) as u32), event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            status = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
    }
    return status;
}

// source line 1631
unsafe extern "C" fn mlme_vdev_subst_stop_down_progress_entry(mut ctx: *mut core::ffi::c_void) {
    let mut vdev_mlme: *mut vdev_mlme_obj = ((ctx) as *mut vdev_mlme_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (*(vdev_mlme)).vdev;
    if ((wlan_vdev_mlme_get_state(vdev)) != ((((5 as i32)) as u32))) {
        {
        }
    }
    mlme_vdev_set_substate(vdev, (((16 as i32)) as u32));
}

// source line 1653
unsafe extern "C" fn mlme_vdev_subst_stop_down_progress_exit(mut ctx: *mut core::ffi::c_void) {
}

// source line 1671
unsafe extern "C" fn mlme_vdev_subst_stop_down_progress_event(mut ctx: *mut core::ffi::c_void, mut event: u16, mut event_data_len: u16, mut event_data: *mut core::ffi::c_void) -> bool {
    let mut vdev_mlme: *mut vdev_mlme_obj = ((ctx) as *mut vdev_mlme_obj);
    let mut status: bool = false;
    match ((((event) as i32)) as i128) {
        12 => '__kf_sw_1: {
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        26 => '__kf_sw_1: {
            mlme_vdev_down_send(vdev_mlme, event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        27 => '__kf_sw_1: {
            mlme_vdev_sm_transition_to(vdev_mlme, (0 as u32));
            mlme_vdev_sm_deliver_event(vdev_mlme, (((27 as i32)) as u32), event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            mlme_vdev_sm_transition_to(vdev_mlme, (0 as u32));
            mlme_vdev_sm_deliver_event(vdev_mlme, (((27 as i32)) as u32), event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            status = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
    }
    return status;
}

// source line 1722
unsafe extern "C" fn mlme_vdev_subst_mlo_sync_wait_entry(mut ctx: *mut core::ffi::c_void) {
    let mut vdev_mlme: *mut vdev_mlme_obj = ((ctx) as *mut vdev_mlme_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (*(vdev_mlme)).vdev;
    if ((wlan_vdev_mlme_get_state(vdev)) != ((((3 as i32)) as u32))) {
        {
        }
    }
    mlme_vdev_set_substate(vdev, (((18 as i32)) as u32));
}

// source line 1744
unsafe extern "C" fn mlme_vdev_subst_mlo_sync_wait_exit(mut ctx: *mut core::ffi::c_void) {
    let mut vdev_mlme: *mut vdev_mlme_obj = ((ctx) as *mut vdev_mlme_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (*(vdev_mlme)).vdev;
    let mut mld_ctx: *mut wlan_mlo_dev_context = (*(vdev)).mlo_dev_ctx;
    let mut mode: u32 = 0 as u32;
    let mut idx: u8 = 0 as u8;
    if (!(!((*(vdev)).mlo_dev_ctx).is_null())) {
        return;
    }
    idx = mlo_get_link_vdev_ix(mld_ctx, vdev);
    if ((((idx) as i32)) == ((255 as i32))) {
        return;
    }
    mode = wlan_vdev_mlme_get_opmode(vdev);
    if ((mode) != ((((1 as i32)) as u32))) {
        return;
    }
    wlan_util_change_map_index((((&raw mut (*((*(mld_ctx)).ap_ctx)).mlo_vdev_up_bmap)) as *mut u64), idx, (0 as u8));
}

// source line 1786
unsafe extern "C" fn mlme_vdev_subst_mlo_sync_wait_event(mut ctx: *mut core::ffi::c_void, mut event: u16, mut event_data_len: u16, mut event_data: *mut core::ffi::c_void) -> bool {
    let mut vdev_mlme: *mut vdev_mlme_obj = ((ctx) as *mut vdev_mlme_obj);
    let mut status: bool = false;
    match ((((event) as i32)) as i128) {
        7 => '__kf_sw_1: {
            if mlme_vdev_up_notify_mlo_mgr(vdev_mlme) {
                mlme_vdev_sm_deliver_event(vdev_mlme, (((31 as i32)) as u32), event_data_len, event_data);
            }
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        31 => '__kf_sw_1: {
            mlme_vdev_sm_transition_to(vdev_mlme, (((19 as i32)) as u32));
            mlme_vdev_sm_deliver_event(vdev_mlme, ((event) as u32), event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            mlme_vdev_sm_transition_to(vdev_mlme, (((4 as i32)) as u32));
            mlme_vdev_sm_deliver_event(vdev_mlme, ((event) as u32), event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        23 | 24 | 21 => '__kf_sw_1: {
            mlme_vdev_sm_transition_to(vdev_mlme, (((1 as i32)) as u32));
            mlme_vdev_sm_deliver_event(vdev_mlme, (((2 as i32)) as u32), event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            status = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
    }
    return status;
}

// source line 1843
unsafe extern "C" fn mlme_vdev_subst_up_active_entry(mut ctx: *mut core::ffi::c_void) {
    let mut vdev_mlme: *mut vdev_mlme_obj = ((ctx) as *mut vdev_mlme_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (*(vdev_mlme)).vdev;
    if ((wlan_vdev_mlme_get_state(vdev)) != ((((3 as i32)) as u32))) {
        {
        }
    }
    mlme_vdev_set_substate(vdev, (((19 as i32)) as u32));
}

// source line 1864
unsafe extern "C" fn mlme_vdev_subst_up_active_exit(mut ctx: *mut core::ffi::c_void) {
}

// source line 1881
unsafe extern "C" fn mlme_vdev_subst_up_active_event(mut ctx: *mut core::ffi::c_void, mut event: u16, mut event_data_len: u16, mut event_data: *mut core::ffi::c_void) -> bool {
    let mut vdev_mlme: *mut vdev_mlme_obj = ((ctx) as *mut vdev_mlme_obj);
    let mut mode: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: bool = false;
    let mut sm_status: u32 = 0 as u32;
    vdev = (*(vdev_mlme)).vdev;
    mode = wlan_vdev_mlme_get_opmode(vdev);
    let __kf_sw_s_1: usize = match ((((event) as i32)) as i128) {
        7 => 0,
        31 => 1,
        18 => 2,
        19 => 3,
        24 => 4,
        12 => 5,
        23 => 6,
        20 => 7,
        0 => 8,
        21 => 9,
        22 => 10,
        28 => 11,
        _ => 12,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 0 {
            if (((((wlan_vdev_mlme_is_mlo_ap(vdev)) as i32)) != 0) && ((!(wlan_vdev_mlme_is_mlo_ap_sync_disabled(vdev))))) {
                {
                }
            }
        }
        if __kf_sw_s_1 <= 1 {
            mlme_vdev_update_beacon(vdev_mlme, (0 as u32), event_data_len, event_data);
            if ((mlme_vdev_up_send(vdev_mlme, event_data_len, event_data)) != ((0 as u32))) {
                mlme_vdev_sm_deliver_event(vdev_mlme, (((22 as i32)) as u32), event_data_len, event_data);
            } else {
                mlme_vdev_notify_up_complete(vdev_mlme, event_data_len, event_data);
                mlme_vdev_up_active_notify_mlo_mgr(vdev_mlme);
            }
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 4 {
            if ((mode) == ((0 as u32))) {
                {
                }
            }
        }
        if __kf_sw_s_1 <= 5 {
            mlme_vdev_sm_transition_to(vdev_mlme, (((4 as i32)) as u32));
            mlme_vdev_sm_deliver_event(vdev_mlme, ((event) as u32), event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 6 {
            if ((mode) == ((0 as u32))) {
                {
                }
            }
            mlme_vdev_sm_transition_to(vdev_mlme, (((4 as i32)) as u32));
            mlme_vdev_sm_deliver_event(vdev_mlme, (((24 as i32)) as u32), event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 7 {
            mlme_vdev_update_beacon(vdev_mlme, (((2 as i32)) as u32), event_data_len, event_data);
        }
        if __kf_sw_s_1 <= 8 {
            mlme_vdev_notify_up_complete(vdev_mlme, event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 9 {
            mlme_vdev_sm_transition_to(vdev_mlme, (((1 as i32)) as u32));
            mlme_vdev_sm_deliver_event(vdev_mlme, (((2 as i32)) as u32), event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 10 {
            mlme_vdev_sm_transition_to(vdev_mlme, (((4 as i32)) as u32));
            mlme_vdev_sm_deliver_event(vdev_mlme, ((event) as u32), event_data_len, event_data);
            status = ((1 as i32)) != 0;
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 11 {
            sm_status = mlme_vdev_notify_roam_start(vdev_mlme, event_data_len, event_data);
            status = (!((sm_status) != 0));
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 12 {
            status = ((0 as i32)) != 0;
            break '__kf_sw_1;
        }
    }
    return status;
}

// source line 2233
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_vdev_sm_deliver_event(mut vdev_mlme: *mut vdev_mlme_obj, mut event: u32, mut event_data_len: u16, mut event_data: *mut core::ffi::c_void) -> u32 {
    return wlan_sm_dispatch((*(vdev_mlme)).sm_hdl, ((event) as u16), event_data_len, event_data);
}

// source line 2248
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_vdev_sm_create(mut vdev_mlme: *mut vdev_mlme_obj) -> u32 {
    let mut sm: *mut wlan_sm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_sm);
    let mut name: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    let mut vdev: *mut wlan_objmgr_vdev = (*(vdev_mlme)).vdev;
    scnprintf((((&raw mut (name))) as *mut u8), (64u64), ((b"VM-PS_%d-VD_%d\0".as_ptr()) as *const u8), ((wlan_psoc_get_id(wlan_vdev_get_psoc(vdev))) as i32), ((wlan_vdev_get_id(vdev)) as i32));
    sm = wlan_sm_create((((((&raw mut (name))) as *mut u8)) as *const u8), ((vdev_mlme) as *mut core::ffi::c_void), (0 as u8), (((&raw mut (sm_info))) as *mut wlan_sm_state_info), (((21 as u64)) as u8), (((&raw mut (vdev_sm_event_names))) as *mut *const u8), (((33 as u64)) as u32));
    if (!(!(sm).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV MLME SM allocation failed\0".as_ptr()) as *const u8), ((b"mlme_vdev_sm_create\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(vdev_mlme)).sm_hdl = sm;
    wlan_minidump_log(((sm) as *mut core::ffi::c_void), (112u64), ((wlan_vdev_get_psoc(vdev)) as *mut core::ffi::c_void), (((58 as i32)) as u32), ((b"wlan_sm\0".as_ptr()) as *const u8));
    mlme_vdev_sm_spinlock_create(vdev_mlme);
    mlme_vdev_cmd_mutex_create(vdev_mlme);
    return (0 as u32);
}

// source line 2279
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_vdev_sm_destroy(mut vdev_mlme: *mut vdev_mlme_obj) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (*(vdev_mlme)).vdev;
    mlme_vdev_cmd_mutex_destroy(vdev_mlme);
    mlme_vdev_sm_spinlock_destroy(vdev_mlme);
    wlan_minidump_remove((((*(vdev_mlme)).sm_hdl) as *mut core::ffi::c_void), (112u64), ((wlan_vdev_get_psoc(vdev)) as *mut core::ffi::c_void), (((58 as i32)) as u32), ((b"wlan_sm\0".as_ptr()) as *const u8));
    wlan_sm_delete((*(vdev_mlme)).sm_hdl);
    return (0 as u32);
}

