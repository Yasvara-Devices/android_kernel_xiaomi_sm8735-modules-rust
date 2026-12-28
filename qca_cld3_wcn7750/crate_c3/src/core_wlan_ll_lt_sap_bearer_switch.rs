// ===========================================================================
// LAYER 1: Module Core Logic — wlan_ll_lt_sap_bearer_switch
// Source: qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/sap/ll_sap/core/src/wlan_ll_lt_sap_bearer_switch.c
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
    pub static mut bs_sm_info: [wlan_sm_state_info; 5] = unsafe { { let mut __init: [wlan_sm_state_info; 5] = core::mem::zeroed();
__init[0].state = (0 as u8);
__init[0].parent_state = (((255 as i32)) as u8);
__init[0].initial_substate = (((255 as i32)) as u8);
__init[0].has_substates = (0 as u8);
__init[0].name = ((b"NON_WLAN\0".as_ptr()) as *const u8);
__init[0].wlan_sm_entry = Some(bs_state_non_wlan_entry);
__init[0].wlan_sm_exit = Some(bs_state_non_wlan_exit);
__init[0].wlan_sm_event = Some(bs_state_non_wlan_event);
__init[1].state = (((1 as i32)) as u8);
__init[1].parent_state = (((255 as i32)) as u8);
__init[1].initial_substate = (((255 as i32)) as u8);
__init[1].has_substates = (0 as u8);
__init[1].name = ((b"NON_WLAN_REQUESTED\0".as_ptr()) as *const u8);
__init[1].wlan_sm_entry = Some(bs_state_non_wlan_req_entry);
__init[1].wlan_sm_exit = Some(bs_state_non_wlan_req_exit);
__init[1].wlan_sm_event = Some(bs_state_non_wlan_req_event);
__init[2].state = (((2 as i32)) as u8);
__init[2].parent_state = (((255 as i32)) as u8);
__init[2].initial_substate = (((255 as i32)) as u8);
__init[2].has_substates = (0 as u8);
__init[2].name = ((b"WLAN_REQUESTED\0".as_ptr()) as *const u8);
__init[2].wlan_sm_entry = Some(bs_state_wlan_req_entry);
__init[2].wlan_sm_exit = Some(bs_state_wlan_req_exit);
__init[2].wlan_sm_event = Some(bs_state_wlan_req_event);
__init[3].state = (((3 as i32)) as u8);
__init[3].parent_state = (((255 as i32)) as u8);
__init[3].initial_substate = (((255 as i32)) as u8);
__init[3].has_substates = (0 as u8);
__init[3].name = ((b"WLAN\0".as_ptr()) as *const u8);
__init[3].wlan_sm_entry = Some(bs_state_wlan_entry);
__init[3].wlan_sm_exit = Some(bs_state_wlan_exit);
__init[3].wlan_sm_event = Some(bs_state_wlan_event);
__init[4].state = (((4 as i32)) as u8);
__init[4].parent_state = (((255 as i32)) as u8);
__init[4].initial_substate = (((255 as i32)) as u8);
__init[4].has_substates = (0 as u8);
__init[4].name = ((b"INVALID\0".as_ptr()) as *const u8);
__init[4].wlan_sm_entry = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void)>::None);
__init[4].wlan_sm_exit = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void)>::None);
__init[4].wlan_sm_event = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u16, u16, *mut core::ffi::c_void) -> bool>::None);
__init } };
    pub static mut bs_sm_event_names: [*const u8; 8] = unsafe { { let mut __init: [*const u8; 8] = core::mem::zeroed();
__init[0] = ((b"EV_SW_TO_WLAN\0".as_ptr()) as *const u8);
__init[1] = ((b"EV_SW_TO_NON_WLAN\0".as_ptr()) as *const u8);
__init[2] = ((b"EV_SW_TO_WLAN_TIMEOUT\0".as_ptr()) as *const u8);
__init[3] = ((b"EV_SW_TO_NON_WLAN_TIMEOUT\0".as_ptr()) as *const u8);
__init[4] = ((b"EV_SW_TO_WLAN_COMPLETED\0".as_ptr()) as *const u8);
__init[5] = ((b"EV_SW_TO_NON_WLAN_COMPLETED\0".as_ptr()) as *const u8);
__init[6] = ((b"EV_SW_TO_WLAN_FAILURE\0".as_ptr()) as *const u8);
__init[7] = ((b"EV_SW_TO_NON_WLAN_FAILURE\0".as_ptr()) as *const u8);
__init } };
}
pub use __globals::bs_sm_info;
use __globals::bs_sm_event_names;

// source line 32
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ll_lt_sap_bearer_switch_get_id(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut request_id: u32 = 0 as u32;
    let mut ll_sap_obj: *mut ll_sap_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ll_sap_vdev_priv_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_id: u8 = 0 as u8;
    '__lbl_rel_ref: {
        request_id = (4294967295 as u32);
        vdev_id = wlan_policy_mgr_get_ll_lt_sap_vdev_id(psoc);
        if ((((vdev_id) as i32)) >= ((6 as i32))) {
            return request_id;
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((105 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: BS_SM_%d req_id 0x%x: Vdev is NULL\0".as_ptr()) as *const u8), ((b"ll_lt_sap_bearer_switch_get_id\0".as_ptr()) as *const u8), ((vdev_id) as i32), request_id);
            return request_id;
        }
        ll_sap_obj = ll_sap_get_vdev_priv_obj(vdev);
        if (!(!(ll_sap_obj).is_null())) {
            qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: BS_SM_%d req_id 0x%x: ll sap obj is NULL\0".as_ptr()) as *const u8), ((b"ll_lt_sap_bearer_switch_get_id\0".as_ptr()) as *const u8), ((vdev_id) as i32), request_id);
            break '__lbl_rel_ref;
        }
        request_id = ((qdf_atomic_inc_return((((&raw mut (*((*(ll_sap_obj)).bearer_switch_ctx)).request_id)) as *mut atomic_t))) as u32);
        __qdf_trace_noop((((161 as i32)) as u32), ((b"BS_SM_%d req_id 0x%x: \0".as_ptr()) as *const u8), ((vdev_id) as i32), request_id);
    } // label: rel_ref
    wlan_objmgr_vdev_release_ref(vdev, (((105 as i32)) as u32));
    return request_id;
    0 as u32
}

// source line 68
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __ll_lt_sap_is_bs_ctx_valid(mut bs_ctx: *mut bearer_switch_info, mut func: *const u8) -> bool {
    if (!(!(bs_ctx).is_null())) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"BS_SM context is null (via %s)\0".as_ptr()) as *const u8), func);
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 78
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __ll_lt_sap_is_bs_req_valid(mut bs_req: *mut wlan_bearer_switch_request, mut func: *const u8) -> bool {
    if (!(!(bs_req).is_null())) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"BS_SM request is null (via %s)\0".as_ptr()) as *const u8), func);
        return ((0 as i32)) != 0;
    }
    if (((((*(bs_req)).vdev_id) as i32)) >= ((6 as i32))) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"Invalid vdev id %d in BS_SM request\0".as_ptr()) as *const u8), (((*(bs_req)).vdev_id) as i32));
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 96
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ll_lt_sap_deliver_audio_transport_switch_resp_to_fw(mut psoc: *mut wlan_objmgr_psoc, mut req_type: u32, mut status: u32) {
    let mut psoc_ll_sap_obj: *mut ll_sap_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ll_sap_psoc_priv_obj);
    let mut tx_ops: *mut wlan_ll_sap_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ll_sap_tx_ops);
    psoc_ll_sap_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((52 as i32)) as u32))) as *mut ll_sap_psoc_priv_obj);
    if (!(!(psoc_ll_sap_obj).is_null())) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_ll_sap_obj is null\0".as_ptr()) as *const u8), ((b"ll_lt_sap_deliver_audio_transport_switch_resp_to_fw\0".as_ptr()) as *const u8));
        return;
    }
    tx_ops = (((&raw mut (*(psoc_ll_sap_obj)).tx_ops)) as *mut wlan_ll_sap_tx_ops);
    if (!(((*(tx_ops)).send_audio_transport_switch_resp).is_some())) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: deliver_audio_transport_switch_resp op is NULL\0".as_ptr()) as *const u8), ((b"ll_lt_sap_deliver_audio_transport_switch_resp_to_fw\0".as_ptr()) as *const u8));
        return;
    }
    (((*(tx_ops)).send_audio_transport_switch_resp).unwrap_unchecked())(psoc, req_type, status);
}

// source line 133
unsafe extern "C" fn bs_req_timeout_cb(mut user_data: *mut core::ffi::c_void) {
    let mut bs_ctx: *mut bearer_switch_info = ((user_data) as *mut bearer_switch_info);
    let mut bs_req: *mut wlan_bearer_switch_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_bearer_switch_request);
    let mut i: u8 = 0 as u8;
    let mut event: u32 = 0 as u32;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((5 as i32)))) { break '__kf_loop_1; }
            if (!((((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).requester_cb).is_some())) {
                continue '__kf_loop_1;
            }
            bs_req = (((((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))) as *mut wlan_bearer_switch_request);
            break '__kf_loop_1;
        }
    }
    if (!(!(bs_req).is_null())) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: BS_SM No request pending\0".as_ptr()) as *const u8), ((b"bs_req_timeout_cb\0".as_ptr()) as *const u8));
        return;
    }
    if (((*(bs_req)).req_type) == ((((1 as i32)) as u32))) {
        event = (((2 as i32)) as u32);
    } else {
        event = (((3 as i32)) as u32);
    }
    bs_sm_deliver_event(wlan_vdev_get_psoc((*(bs_ctx)).vdev), event, (((40u64)) as u16), ((bs_req) as *mut core::ffi::c_void));
}

// source line 175
unsafe extern "C" fn ll_lt_sap_stop_bs_req_timer(mut bs_ctx: *mut bearer_switch_info, mut req_id: u32) {
    let mut status: u32 = 0 as u32;
    if (((((21 as i32)) as u32)) == (qdf_mc_timer_get_current_state((((&raw mut (*(bs_ctx)).bs_request_timer)) as *mut qdf_mc_timer_s)))) {
        status = qdf_mc_timer_stop((((&raw mut (*(bs_ctx)).bs_request_timer)) as *mut qdf_mc_timer_s));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: BS_SM_%d req_id 0x%x: failed to stop timer\0".as_ptr()) as *const u8), ((b"ll_lt_sap_stop_bs_req_timer\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(bs_ctx)).vdev)) as i32), req_id);
        }
    } else {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: BS_SM_%d req_id 0x%x: timer is not running\0".as_ptr()) as *const u8), ((b"ll_lt_sap_stop_bs_req_timer\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(bs_ctx)).vdev)) as i32), req_id);
    }
}

// source line 203
unsafe extern "C" fn ll_lt_sap_stop_bs_wlan_req_timer(mut bs_ctx: *mut bearer_switch_info, mut req_id: u32) {
    let mut status: u32 = 0 as u32;
    if (((((21 as i32)) as u32)) != (qdf_mc_timer_get_current_state((((&raw mut (*(bs_ctx)).bs_wlan_request_timer)) as *mut qdf_mc_timer_s)))) {
        return;
    }
    status = qdf_mc_timer_stop((((&raw mut (*(bs_ctx)).bs_wlan_request_timer)) as *mut qdf_mc_timer_s));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: BS_SM_%d req_id 0x%x: failed to stop timer\0".as_ptr()) as *const u8), ((b"ll_lt_sap_stop_bs_wlan_req_timer\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(bs_ctx)).vdev)) as i32), req_id);
    }
}

// source line 228
unsafe extern "C" fn bs_set_state(mut bs_ctx: *mut bearer_switch_info, mut state: u32) {
    if ((state) < ((((4 as i32)) as u32))) {
        ((*(bs_ctx)).sm).bs_state = state;
    } else {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: BS_SM vdev %d state (%d) is invalid\0".as_ptr()) as *const u8), ((b"bs_set_state\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(bs_ctx)).vdev)) as i32), state);
    }
}

// source line 248
unsafe extern "C" fn bs_sm_state_update(mut bs_ctx: *mut bearer_switch_info, mut state: u32) {
    if (!(__ll_lt_sap_is_bs_ctx_valid(bs_ctx, ((b"bs_sm_state_update\0".as_ptr()) as *const u8)))) {
        return;
    }
    bs_set_state(bs_ctx, state);
}

// source line 258
unsafe extern "C" fn ll_lt_sap_invoke_req_callback_f(mut bs_ctx: *mut bearer_switch_info, mut bs_req: *mut wlan_bearer_switch_request, mut status: u32, mut func: *const u8) {
    let mut psoc: *mut wlan_objmgr_psoc = wlan_vdev_get_psoc((*(bs_ctx)).vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: BS_SM invalid psoc\0".as_ptr()) as *const u8), ((b"ll_lt_sap_invoke_req_callback_f\0".as_ptr()) as *const u8));
        return;
    }
    if (((*(bs_req)).source) == ((((2 as i32)) as u32))) {
        if ((((status) == ((((6 as i32)) as u32)))) || (((status) == ((0 as u32))))) {
            ll_lt_sap_deliver_audio_transport_switch_resp_to_fw(psoc, (*(bs_req)).req_type, (((1 as i32)) as u32));
        } else {
            qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid response for FW request\0".as_ptr()) as *const u8), ((b"ll_lt_sap_invoke_req_callback_f\0".as_ptr()) as *const u8));
        }
        return;
    }
    if (!(((*(bs_req)).requester_cb).is_some())) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s BS_SM vdev %d NULL cbk, req_vdev %d src %d req %d arg val %d\0".as_ptr()) as *const u8), ((b"ll_lt_sap_invoke_req_callback_f\0".as_ptr()) as *const u8), func, ((wlan_vdev_get_id((*(bs_ctx)).vdev)) as i32), (((*(bs_req)).vdev_id) as i32), (*(bs_req)).source, (*(bs_req)).request_id, (*(bs_req)).arg_value);
        return;
    }
    (((*(bs_req)).requester_cb).unwrap_unchecked())(wlan_vdev_get_psoc((*(bs_ctx)).vdev), (*(bs_req)).vdev_id, (*(bs_req)).request_id, status, (*(bs_req)).arg_value, (*(bs_req)).arg);
}

// source line 310
#[inline(always)]
unsafe extern "C" fn ll_lt_sap_bs_increament_ref_count(mut bs_ctx: *mut bearer_switch_info, mut bs_req: *mut wlan_bearer_switch_request) {
    let mut ref_count: u32 = 0 as u32;
    let mut total_ref_count: u32 = ((qdf_atomic_inc_return((((&raw mut (*(bs_ctx)).total_ref_count)) as *mut atomic_t))) as u32);
    if (((*(bs_req)).source) == ((((2 as i32)) as u32))) {
        ref_count = ((qdf_atomic_inc_return((((&raw mut (*(bs_ctx)).fw_ref_count)) as *mut atomic_t))) as u32);
    } else {
        ref_count = ((qdf_atomic_inc_return((((((((((((&raw mut (*(bs_ctx)).ref_count)) as *mut [atomic_t; 6])).wrapping_offset(((*(bs_req)).vdev_id) as isize))) as *mut atomic_t)).wrapping_offset(((*(bs_req)).source) as isize))) as *mut atomic_t))) as u32);
    }
    __qdf_trace_noop((((161 as i32)) as u32), ((b"BS_SM_%d req_id 0x%x: vdev %d src %d count %d Total req count %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(bs_ctx)).vdev)) as i32), (*(bs_req)).request_id, (((*(bs_req)).vdev_id) as i32), (*(bs_req)).source, ref_count, total_ref_count);
}

// source line 341
#[inline(always)]
unsafe extern "C" fn ll_lt_sap_bs_decreament_ref_count(mut bs_ctx: *mut bearer_switch_info, mut bs_req: *mut wlan_bearer_switch_request) -> u32 {
    let mut ref_count: u32 = 0 as u32;
    let mut total_ref_count: u32 = 0 as u32;
    if (((*(bs_req)).source) == ((((2 as i32)) as u32))) {
        if (!((qdf_atomic_read((((&raw mut (*(bs_ctx)).fw_ref_count)) as *mut atomic_t))) != 0)) {
            __qdf_trace_noop((((161 as i32)) as u32), ((b"BS_SM_%d req_id 0x%x: ref_count is zero for FW\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(bs_ctx)).vdev)) as i32), (*(bs_req)).request_id);
            return (((4 as i32)) as u32);
        }
        ref_count = ((qdf_atomic_dec_return((((&raw mut (*(bs_ctx)).fw_ref_count)) as *mut atomic_t))) as u32);
    } else {
        if (!((qdf_atomic_read((((((((((((&raw mut (*(bs_ctx)).ref_count)) as *mut [atomic_t; 6])).wrapping_offset(((*(bs_req)).vdev_id) as isize))) as *mut atomic_t)).wrapping_offset(((*(bs_req)).source) as isize))) as *mut atomic_t))) != 0)) {
            __qdf_trace_noop((((161 as i32)) as u32), ((b"BS_SM_%d req_id 0x%x: vdev %d src %d count is zero\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(bs_ctx)).vdev)) as i32), (*(bs_req)).request_id, (((*(bs_req)).vdev_id) as i32), (*(bs_req)).source);
            return (((4 as i32)) as u32);
        } else {
            ref_count = ((qdf_atomic_dec_return((((((((((((&raw mut (*(bs_ctx)).ref_count)) as *mut [atomic_t; 6])).wrapping_offset(((*(bs_req)).vdev_id) as isize))) as *mut atomic_t)).wrapping_offset(((*(bs_req)).source) as isize))) as *mut atomic_t))) as u32);
        }
    }
    total_ref_count = ((qdf_atomic_dec_return((((&raw mut (*(bs_ctx)).total_ref_count)) as *mut atomic_t))) as u32);
    __qdf_trace_noop((((161 as i32)) as u32), ((b"BS_SM_%d req_id 0x%x: vdev %d src %d count %d Total req count %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(bs_ctx)).vdev)) as i32), (*(bs_req)).request_id, (((*(bs_req)).vdev_id) as i32), (*(bs_req)).source, ref_count, total_ref_count);
    return (0 as u32);
}

// source line 392
unsafe extern "C" fn ll_lt_sap_cache_bs_request(mut bs_ctx: *mut bearer_switch_info, mut bs_req: *mut wlan_bearer_switch_request) {
    let mut i: u8 = 0 as u8;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((5 as i32)))) { break '__kf_loop_1; }
            if ((((((((((((((match (((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).requester_cb) { Some(__f) => __f as usize, None => 0usize }) as u64)) == (((match ((*(bs_req)).requester_cb) { Some(__f) => __f as usize, None => 0usize }) as u64)))) && (((((((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).vdev_id) as i32)) == ((((*(bs_req)).vdev_id) as i32)))))) && (((((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).req_type) == ((*(bs_req)).req_type))))) && (((((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).arg_value) == ((*(bs_req)).arg_value))))) && (((((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).arg) == ((*(bs_req)).arg))))) && (((((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).source) == ((*(bs_req)).source)))) {
                qdf_trace_msg((((161 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: BS_SM_%d req_id 0x%x: req_vdev %d have already cached request %d at %d\0".as_ptr()) as *const u8), ((b"ll_lt_sap_cache_bs_request\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(bs_ctx)).vdev)) as i32), (*(bs_req)).request_id, (((*(bs_req)).vdev_id) as i32), (*(bs_req)).req_type, ((i) as i32));
                break '__kf_loop_1;
            }
            if (((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).requester_cb).is_some() {
                continue '__kf_loop_1;
            }
            __qdf_trace_noop((((161 as i32)) as u32), ((b"BS_SM_%d req_id 0x%x: req_vdev %d cache %d request at %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(bs_ctx)).vdev)) as i32), (*(bs_req)).request_id, (((*(bs_req)).vdev_id) as i32), (*(bs_req)).req_type, ((i) as i32));
            ((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).vdev_id = (*(bs_req)).vdev_id;
            ((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).request_id = (*(bs_req)).request_id;
            ((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).req_type = (*(bs_req)).req_type;
            ((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).source = (*(bs_req)).source;
            ((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).requester_cb = (*(bs_req)).requester_cb;
            ((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).arg_value = (*(bs_req)).arg_value;
            ((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).arg = (*(bs_req)).arg;
            break '__kf_loop_1;
        }
    }
    if ((((i) as i32)) >= ((5 as i32))) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: BS_SM_%d req_id 0x%x: Max number of requests reached\0".as_ptr()) as *const u8), ((b"ll_lt_sap_cache_bs_request\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(bs_ctx)).vdev)) as i32), (*(bs_req)).request_id);
    }
}

// source line 437
unsafe extern "C" fn ll_lt_sap_reorder_bs_req(mut bs_ctx: *mut bearer_switch_info) {
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((5 as i32)))) { break '__kf_loop_1; }
            if (!((((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).requester_cb).is_some())) {
                continue '__kf_loop_1;
            }
            {
                j = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as i32)) < (((i) as i32)))) { break '__kf_loop_2; }
                    if (((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((j) as isize))).requester_cb).is_some() {
                        continue '__kf_loop_2;
                    }
                    ((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((j) as isize))).requester_cb = ((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).requester_cb;
                    ((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((j) as isize))).arg = ((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).arg;
                    ((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((j) as isize))).arg_value = ((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).arg_value;
                    ((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((j) as isize))).req_type = ((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).req_type;
                    ((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((j) as isize))).vdev_id = ((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).vdev_id;
                    ((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((j) as isize))).request_id = ((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).request_id;
                    ((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((j) as isize))).source = ((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).source;
                    ((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).requester_cb = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u8, u32, u32, u32, *mut core::ffi::c_void)>::None);
                    ((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).arg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                    ((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).arg_value = (0 as u32);
                }
            }
        }
    }
}

// source line 483
unsafe extern "C" fn ll_lt_sap_flush_bs_wlan_req(mut bs_ctx: *mut bearer_switch_info) {
    let mut i: u8 = 0 as u8;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((5 as i32)))) { break '__kf_loop_1; }
            if (((((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).requester_cb).is_some()) && (((((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).req_type) != ((((1 as i32)) as u32))))) {
                continue '__kf_loop_1;
            }
            ((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).requester_cb = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u8, u32, u32, u32, *mut core::ffi::c_void)>::None);
            ((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).arg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            ((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).arg_value = (0 as u32);
        }
    }
    ll_lt_sap_reorder_bs_req(bs_ctx);
}

// source line 511
unsafe extern "C" fn ll_lt_sap_invoke_bs_requester_cbks(mut bs_ctx: *mut bearer_switch_info, mut status: u32) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut req: [wlan_bearer_switch_request; 5] = core::mem::zeroed::<[wlan_bearer_switch_request; 5]>();
    psoc = wlan_vdev_get_psoc((*(bs_ctx)).vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: BS_SM invalid psoc\0".as_ptr()) as *const u8), ((b"ll_lt_sap_invoke_bs_requester_cbks\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mem_zero((((((&raw mut (req))) as *mut wlan_bearer_switch_request)) as *mut core::ffi::c_void), (((200u64)) as u32));
    {
        { { let __v: u8 = (0 as u8); i = __v; __v }; { let __v: u8 = (0 as u8); j = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((5 as i32)))) { break '__kf_loop_1; }
            if (!((((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).requester_cb).is_some())) {
                continue '__kf_loop_1;
            }
            if ((((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).req_type) == ((((1 as i32)) as u32))) {
                continue '__kf_loop_1;
            }
            (*((((&raw mut (req))) as *mut wlan_bearer_switch_request)).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize));
            ((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).requester_cb = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u8, u32, u32, u32, *mut core::ffi::c_void)>::None);
            ((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).arg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            ((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).arg_value = (0 as u32);
        }
    }
    ll_lt_sap_reorder_bs_req(bs_ctx);
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((j) as i32)))) { break '__kf_loop_2; }
            if ((((((*((((&raw mut (req))) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).source) == ((((2 as i32)) as u32)))) && (((status) == ((((15 as i32)) as u32))))) {
                ll_lt_sap_deliver_audio_transport_switch_resp_to_fw(psoc, ((*((((&raw mut (req))) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).req_type, (((2 as i32)) as u32));
            } else {
                ((((*((((&raw mut (req))) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).requester_cb).unwrap_unchecked())(psoc, ((*((((&raw mut (req))) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).vdev_id, ((*((((&raw mut (req))) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).request_id, status, ((*((((&raw mut (req))) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).arg_value, ((*((((&raw mut (req))) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).arg);
            }
        }
    }
}

// source line 572
unsafe extern "C" fn ll_lt_sap_find_first_valid_bs_wlan_req(mut bs_ctx: *mut bearer_switch_info) -> *mut wlan_bearer_switch_request {
    let mut i: u8 = 0 as u8;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((5 as i32)))) { break '__kf_loop_1; }
            if (((((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).requester_cb).is_some()) && (((((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).req_type) == ((((1 as i32)) as u32))))) {
                return (((((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))) as *mut wlan_bearer_switch_request);
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_bearer_switch_request);
}

// source line 594
unsafe extern "C" fn ll_lt_sap_find_first_valid_bs_non_wlan_req(mut bs_ctx: *mut bearer_switch_info) -> *mut wlan_bearer_switch_request {
    let mut i: u8 = 0 as u8;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((5 as i32)))) { break '__kf_loop_1; }
            if (((((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).requester_cb).is_some()) && (((((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).req_type) == ((0 as u32))))) {
                return (((((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))) as *mut wlan_bearer_switch_request);
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_bearer_switch_request);
}

// source line 614
unsafe extern "C" fn ll_lt_sap_find_bs_req_by_id(mut bs_ctx: *mut bearer_switch_info, mut request_id: u32) -> *mut wlan_bearer_switch_request {
    let mut i: u8 = 0 as u8;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((5 as i32)))) { break '__kf_loop_1; }
            if (((((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).requester_cb).is_some()) && (((((*((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))).request_id) == (request_id)))) {
                return (((((((&raw mut (*(bs_ctx)).requests)) as *mut wlan_bearer_switch_request)).wrapping_offset((i) as isize))) as *mut wlan_bearer_switch_request);
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_bearer_switch_request);
}

// source line 639
unsafe extern "C" fn ll_lt_sap_send_bs_req_to_userspace(mut vdev: *mut wlan_objmgr_vdev, mut req_type: u32, mut source: u32) {
    let mut osif_cbk: *mut ll_sap_ops = ll_sap_get_osif_cbk();
    if ((!(osif_cbk).is_null()) && (((*(osif_cbk)).ll_sap_send_audio_transport_switch_req_cb).is_some())) {
        (((*(osif_cbk)).ll_sap_send_audio_transport_switch_req_cb).unwrap_unchecked())(vdev, req_type, source);
    }
}

// source line 665
unsafe extern "C" fn ll_lt_sap_handle_bs_request_on_stop_ap(mut bs_ctx: *mut bearer_switch_info, mut bs_req: *mut wlan_bearer_switch_request) {
    ll_lt_sap_send_bs_req_to_userspace((*(bs_ctx)).vdev, (*(bs_req)).req_type, (*(bs_req)).source);
    bs_sm_transition_to(bs_ctx, (0 as u32));
    return;
}

// source line 687
unsafe extern "C" fn bs_wlan_request_timeout_cb(mut user_data: *mut core::ffi::c_void) {
    let mut bs_ctx: *mut bearer_switch_info = ((user_data) as *mut bearer_switch_info);
    let mut bs_req: *mut wlan_bearer_switch_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_bearer_switch_request);
    let mut status: u32 = 0 as u32;
    let mut cu_greater_than_th: bool = false;
    let mut vdev_id: u8 = wlan_vdev_get_id((*(bs_ctx)).vdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut unused_cu: u32 = 0 as u32;
    psoc = wlan_vdev_get_psoc((*(bs_ctx)).vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d PSOC is NULL\0".as_ptr()) as *const u8), ((b"bs_wlan_request_timeout_cb\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    unused_cu = ll_sap_get_cur_freq_unused_cu(psoc, vdev_id);
    __qdf_trace_noop((((161 as i32)) as u32), ((b"vdev %d: BS_SM bs_wlan_request_timer Timeout, CU %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), unused_cu);
    cu_greater_than_th = wlan_ll_sap_is_cur_cu_greater_than_th(psoc, vdev_id);
    if (((qdf_atomic_read((((&raw mut (*(bs_ctx)).total_ref_count)) as *mut atomic_t))) != 0) || ((((cu_greater_than_th) as i32)) != 0)) {
        qdf_trace_msg((((161 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: vdev %d: Flush wlan req, as nonwlan ref count is %d or cu is %d\0".as_ptr()) as *const u8), ((b"bs_wlan_request_timeout_cb\0".as_ptr()) as *const u8), ((vdev_id) as i32), qdf_atomic_read((((&raw mut (*(bs_ctx)).total_ref_count)) as *mut atomic_t)), unused_cu);
        ll_lt_sap_flush_bs_wlan_req(bs_ctx);
        return;
    }
    bs_req = ll_lt_sap_find_first_valid_bs_wlan_req(bs_ctx);
    if (!(__ll_lt_sap_is_bs_req_valid(bs_req, ((b"bs_wlan_request_timeout_cb\0".as_ptr()) as *const u8)))) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: BS_SM vdev %d Invalid total ref count %d\0".as_ptr()) as *const u8), ((b"bs_wlan_request_timeout_cb\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(bs_ctx)).vdev)) as i32), qdf_atomic_read((((&raw mut (*(bs_ctx)).total_ref_count)) as *mut atomic_t)));
        return;
    }
    ll_lt_sap_send_bs_req_to_userspace((*(bs_ctx)).vdev, (*(bs_req)).req_type, (*(bs_req)).source);
    ((*(bs_ctx)).sm).is_non_wlan_requested = ((0 as i32)) != 0;
    status = qdf_mc_timer_start((((&raw mut (*(bs_ctx)).bs_request_timer)) as *mut qdf_mc_timer_s), (((5000 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: BS_SM_%d req_id 0x%x: Failed to start timer\0".as_ptr()) as *const u8), ((b"bs_wlan_request_timeout_cb\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(bs_ctx)).vdev)) as i32), (*(bs_req)).request_id);
    }
    bs_sm_transition_to(bs_ctx, (((2 as i32)) as u32));
}

// source line 776
unsafe extern "C" fn ll_lt_sap_handle_bs_to_wlan_in_non_wlan_state(mut bs_ctx: *mut bearer_switch_info, mut bs_req: *mut wlan_bearer_switch_request) {
    let mut status: u32 = 0 as u32;
    let mut is_bs_req_cached: bool = false;
    let mut cu_greater_than_th: bool = false;
    let mut vdev_id: u8 = 0 as u8;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    '__lbl_invoke_requester_cb: {
        status = (0 as u32);
        is_bs_req_cached = ((0 as i32)) != 0;
        vdev_id = wlan_vdev_get_id((*(bs_ctx)).vdev);
        psoc = wlan_vdev_get_psoc((*(bs_ctx)).vdev);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: BS_SM_%d req_id 0x%x: PSOC is NULL\0".as_ptr()) as *const u8), ((b"ll_lt_sap_handle_bs_to_wlan_in_non_wlan_state\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(bs_req)).request_id);
            return;
        }
        if !(ll_lt_sap_find_bs_req_by_id(bs_ctx, (*(bs_req)).request_id)).is_null() {
            is_bs_req_cached = ((1 as i32)) != 0;
        }
        if (!(is_bs_req_cached)) {
            status = ll_lt_sap_bs_decreament_ref_count(bs_ctx, bs_req);
            if (((0 as u32)) != (status)) {
                return;
            }
        }
        cu_greater_than_th = wlan_ll_sap_is_cur_cu_greater_than_th(psoc, vdev_id);
        if (((!(((*(bs_ctx)).sm).is_non_wlan_requested))) || ((((!(is_bs_req_cached))) && ((((cu_greater_than_th) as i32)) != 0)))) {
            __qdf_trace_noop((((161 as i32)) as u32), ((b"BS_SM_%d req_id 0x%x:  Non wlan requested %d or cu_greater_than_th %d (cached %d), don't switch to wlan\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(bs_req)).request_id, ((((*(bs_ctx)).sm).is_non_wlan_requested) as i32), ((cu_greater_than_th) as i32), ((is_bs_req_cached) as i32));
            break '__lbl_invoke_requester_cb;
        }
        if (qdf_atomic_read((((&raw mut (*(bs_ctx)).total_ref_count)) as *mut atomic_t))) != 0 {
            break '__lbl_invoke_requester_cb;
        }
        if (!(is_bs_req_cached)) {
            ll_lt_sap_cache_bs_request(bs_ctx, bs_req);
        }
        status = qdf_mc_timer_start((((&raw mut (*(bs_ctx)).bs_wlan_request_timer)) as *mut qdf_mc_timer_s), (((5000 as i32)) as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: BS_SM_%d req_id 0x%x: Failed to start timer\0".as_ptr()) as *const u8), ((b"ll_lt_sap_handle_bs_to_wlan_in_non_wlan_state\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(bs_ctx)).vdev)) as i32), (*(bs_req)).request_id);
            bs_wlan_request_timeout_cb(((bs_ctx) as *mut core::ffi::c_void));
        }
    } // label: invoke_requester_cb
    ll_lt_sap_invoke_req_callback_f(bs_ctx, bs_req, status, ((b"ll_lt_sap_handle_bs_to_wlan_in_non_wlan_state\0".as_ptr()) as *const u8));
}

// source line 866
unsafe extern "C" fn ll_lt_sap_handle_bs_to_wlan_completed_wlan_in_non_wlan_state(mut bs_ctx: *mut bearer_switch_info) {
    bs_sm_transition_to(bs_ctx, (((3 as i32)) as u32));
}

// source line 888
unsafe extern "C" fn ll_lt_sap_handle_bs_to_non_wlan_in_non_wlan_state(mut bs_ctx: *mut bearer_switch_info, mut bs_req: *mut wlan_bearer_switch_request) {
    let mut status: u32 = 0 as u32;
    if (((*(bs_req)).source) == ((((5 as i32)) as u32))) {
        __qdf_trace_noop((((161 as i32)) as u32), ((b"Bearer is already non-wlan\0".as_ptr()) as *const u8));
        return;
    }
    ll_lt_sap_bs_increament_ref_count(bs_ctx, bs_req);
    ll_lt_sap_stop_bs_wlan_req_timer(bs_ctx, (*(bs_req)).request_id);
    ll_lt_sap_flush_bs_wlan_req(bs_ctx);
    if (((0 as u32)) == ((*(bs_ctx)).last_status)) {
        ll_lt_sap_invoke_req_callback_f(bs_ctx, bs_req, (((6 as i32)) as u32), ((b"ll_lt_sap_handle_bs_to_non_wlan_in_non_wlan_state\0".as_ptr()) as *const u8));
        return;
    }
    ll_lt_sap_cache_bs_request(bs_ctx, bs_req);
    ll_lt_sap_send_bs_req_to_userspace((*(bs_ctx)).vdev, (*(bs_req)).req_type, (*(bs_req)).source);
    ((*(bs_ctx)).sm).is_non_wlan_requested = ((1 as i32)) != 0;
    status = qdf_mc_timer_start((((&raw mut (*(bs_ctx)).bs_request_timer)) as *mut qdf_mc_timer_s), (((5000 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: BS_SM_%d req_id 0x%x: Failed to start timer\0".as_ptr()) as *const u8), ((b"ll_lt_sap_handle_bs_to_non_wlan_in_non_wlan_state\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(bs_ctx)).vdev)) as i32), (*(bs_req)).request_id);
    }
    bs_sm_transition_to(bs_ctx, (((1 as i32)) as u32));
}

// source line 955
unsafe extern "C" fn ll_lt_sap_handle_bs_to_wlan_in_non_wlan_requested_state(mut bs_ctx: *mut bearer_switch_info, mut bs_req: *mut wlan_bearer_switch_request) {
    let mut status: u32 = ll_lt_sap_bs_decreament_ref_count(bs_ctx, bs_req);
    if (((0 as u32)) != (status)) {
        return;
    }
    if (!(((*(bs_req)).requester_cb).is_some())) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: BS_SM_%d req_id 0x%x: NULL cbk, req_vdev %d src %d arg val %d\0".as_ptr()) as *const u8), ((b"ll_lt_sap_handle_bs_to_wlan_in_non_wlan_requested_state\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(bs_ctx)).vdev)) as i32), (*(bs_req)).request_id, (((*(bs_req)).vdev_id) as i32), (*(bs_req)).source, (*(bs_req)).arg_value);
        return;
    }
    ll_lt_sap_cache_bs_request(bs_ctx, bs_req);
    ll_lt_sap_invoke_req_callback_f(bs_ctx, bs_req, status, ((b"ll_lt_sap_handle_bs_to_wlan_in_non_wlan_requested_state\0".as_ptr()) as *const u8));
}

// source line 994
unsafe extern "C" fn ll_lt_sap_handle_bs_to_non_wlan_in_non_wlan_requested_state(mut bs_ctx: *mut bearer_switch_info, mut bs_req: *mut wlan_bearer_switch_request) {
    ll_lt_sap_bs_increament_ref_count(bs_ctx, bs_req);
    ll_lt_sap_cache_bs_request(bs_ctx, bs_req);
}

// source line 1027
unsafe extern "C" fn ll_lt_sap_handle_bs_to_non_wlan_timeout(mut bs_ctx: *mut bearer_switch_info, mut bs_req: *mut wlan_bearer_switch_request) {
    let mut first_bs_req: *mut wlan_bearer_switch_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_bearer_switch_request);
    bs_sm_transition_to(bs_ctx, (0 as u32));
    (*(bs_ctx)).last_status = (((15 as i32)) as u32);
    ll_lt_sap_invoke_bs_requester_cbks(bs_ctx, (((15 as i32)) as u32));
    if (qdf_atomic_read((((&raw mut (*(bs_ctx)).total_ref_count)) as *mut atomic_t))) != 0 {
        return;
    }
    first_bs_req = ll_lt_sap_find_first_valid_bs_wlan_req(bs_ctx);
    if (!(__ll_lt_sap_is_bs_req_valid(first_bs_req, ((b"ll_lt_sap_handle_bs_to_non_wlan_timeout\0".as_ptr()) as *const u8)))) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: BS_SM vdev %d Invalid total ref count %d\0".as_ptr()) as *const u8), ((b"ll_lt_sap_handle_bs_to_non_wlan_timeout\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(bs_ctx)).vdev)) as i32), qdf_atomic_read((((&raw mut (*(bs_ctx)).total_ref_count)) as *mut atomic_t)));
    }
    bs_sm_deliver_event(wlan_vdev_get_psoc((*(bs_ctx)).vdev), (0 as u32), (((40u64)) as u16), ((first_bs_req) as *mut core::ffi::c_void));
}

// source line 1076
unsafe extern "C" fn ll_lt_sap_handle_bs_to_non_wlan_completed(mut bs_ctx: *mut bearer_switch_info, mut bs_req: *mut wlan_bearer_switch_request) {
    let mut first_bs_req: *mut wlan_bearer_switch_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_bearer_switch_request);
    ll_lt_sap_stop_bs_req_timer(bs_ctx, (*(bs_req)).request_id);
    bs_sm_transition_to(bs_ctx, (0 as u32));
    (*(bs_ctx)).last_status = (0 as u32);
    ll_lt_sap_invoke_bs_requester_cbks(bs_ctx, (0 as u32));
    if (qdf_atomic_read((((&raw mut (*(bs_ctx)).total_ref_count)) as *mut atomic_t))) != 0 {
        return;
    }
    first_bs_req = ll_lt_sap_find_first_valid_bs_wlan_req(bs_ctx);
    if (!(__ll_lt_sap_is_bs_req_valid(first_bs_req, ((b"ll_lt_sap_handle_bs_to_non_wlan_completed\0".as_ptr()) as *const u8)))) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: BS_SM vdev %d Invalid total ref count %d\0".as_ptr()) as *const u8), ((b"ll_lt_sap_handle_bs_to_non_wlan_completed\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(bs_ctx)).vdev)) as i32), qdf_atomic_read((((&raw mut (*(bs_ctx)).total_ref_count)) as *mut atomic_t)));
    }
    bs_sm_deliver_event(wlan_vdev_get_psoc((*(bs_ctx)).vdev), (0 as u32), (((40u64)) as u16), ((first_bs_req) as *mut core::ffi::c_void));
}

// source line 1134
unsafe extern "C" fn ll_lt_sap_handle_bs_to_non_wlan_failure(mut bs_ctx: *mut bearer_switch_info, mut bs_req: *mut wlan_bearer_switch_request) {
    let mut first_bs_req: *mut wlan_bearer_switch_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_bearer_switch_request);
    ll_lt_sap_stop_bs_req_timer(bs_ctx, (*(bs_req)).request_id);
    bs_sm_transition_to(bs_ctx, (0 as u32));
    (*(bs_ctx)).last_status = (((16 as i32)) as u32);
    ll_lt_sap_invoke_bs_requester_cbks(bs_ctx, (((16 as i32)) as u32));
    if (qdf_atomic_read((((&raw mut (*(bs_ctx)).total_ref_count)) as *mut atomic_t))) != 0 {
        return;
    }
    first_bs_req = ll_lt_sap_find_first_valid_bs_wlan_req(bs_ctx);
    if (!(__ll_lt_sap_is_bs_req_valid(first_bs_req, ((b"ll_lt_sap_handle_bs_to_non_wlan_failure\0".as_ptr()) as *const u8)))) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: BS_SM vdev %d Invalid total ref count %d\0".as_ptr()) as *const u8), ((b"ll_lt_sap_handle_bs_to_non_wlan_failure\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(bs_ctx)).vdev)) as i32), qdf_atomic_read((((&raw mut (*(bs_ctx)).total_ref_count)) as *mut atomic_t)));
    }
    bs_sm_deliver_event(wlan_vdev_get_psoc((*(bs_ctx)).vdev), (0 as u32), (((40u64)) as u16), ((first_bs_req) as *mut core::ffi::c_void));
}

// source line 1180
unsafe extern "C" fn ll_lt_sap_handle_bs_to_wlan_in_wlan_state(mut bs_ctx: *mut bearer_switch_info, mut bs_req: *mut wlan_bearer_switch_request) {
    ll_lt_sap_invoke_req_callback_f(bs_ctx, bs_req, (((6 as i32)) as u32), ((b"ll_lt_sap_handle_bs_to_wlan_in_wlan_state\0".as_ptr()) as *const u8));
}

// source line 1199
unsafe extern "C" fn ll_lt_sap_handle_bs_to_non_wlan_in_wlan_state(mut bs_ctx: *mut bearer_switch_info, mut bs_req: *mut wlan_bearer_switch_request) {
    let mut status: u32 = 0 as u32;
    if (!(((*(bs_req)).requester_cb).is_some())) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: BS_SM_%d req_id 0x%x: NULL cbk, req_vdev %d src %d arg val %d\0".as_ptr()) as *const u8), ((b"ll_lt_sap_handle_bs_to_non_wlan_in_wlan_state\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(bs_ctx)).vdev)) as i32), (*(bs_req)).request_id, (((*(bs_req)).vdev_id) as i32), (*(bs_req)).source, (*(bs_req)).arg_value);
        return;
    }
    if (((*(bs_req)).source) == ((((5 as i32)) as u32))) {
        ll_lt_sap_handle_bs_request_on_stop_ap(bs_ctx, bs_req);
        return;
    }
    if (!(!(ll_lt_sap_find_bs_req_by_id(bs_ctx, (*(bs_req)).request_id)).is_null())) {
        ll_lt_sap_bs_increament_ref_count(bs_ctx, bs_req);
        ll_lt_sap_cache_bs_request(bs_ctx, bs_req);
    }
    ll_lt_sap_send_bs_req_to_userspace((*(bs_ctx)).vdev, (*(bs_req)).req_type, (*(bs_req)).source);
    ((*(bs_ctx)).sm).is_non_wlan_requested = ((1 as i32)) != 0;
    bs_sm_transition_to(bs_ctx, (((1 as i32)) as u32));
    status = qdf_mc_timer_start((((&raw mut (*(bs_ctx)).bs_request_timer)) as *mut qdf_mc_timer_s), (((5000 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: BS_SM_%d req_id 0x%x: Failed to start timer\0".as_ptr()) as *const u8), ((b"ll_lt_sap_handle_bs_to_non_wlan_in_wlan_state\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(bs_ctx)).vdev)) as i32), (*(bs_req)).request_id);
    }
}

// source line 1262
unsafe extern "C" fn ll_lt_sap_handle_bs_to_wlan_in_wlan_req_state(mut bs_ctx: *mut bearer_switch_info, mut bs_req: *mut wlan_bearer_switch_request) {
    ll_lt_sap_bs_decreament_ref_count(bs_ctx, bs_req);
}

// source line 1284
unsafe extern "C" fn ll_lt_sap_handle_bs_to_non_wlan_in_wlan_req_state(mut bs_ctx: *mut bearer_switch_info, mut bs_req: *mut wlan_bearer_switch_request) {
    ll_lt_sap_bs_increament_ref_count(bs_ctx, bs_req);
    ll_lt_sap_cache_bs_request(bs_ctx, bs_req);
}

// source line 1306
unsafe extern "C" fn ll_lt_sap_switch_to_non_wlan_from_wlan(mut bs_ctx: *mut bearer_switch_info) {
    let mut bs_req: *mut wlan_bearer_switch_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_bearer_switch_request);
    if (!((qdf_atomic_read((((&raw mut (*(bs_ctx)).total_ref_count)) as *mut atomic_t))) != 0)) {
        return;
    }
    bs_req = ll_lt_sap_find_first_valid_bs_non_wlan_req(bs_ctx);
    if (!(__ll_lt_sap_is_bs_req_valid(bs_req, ((b"ll_lt_sap_switch_to_non_wlan_from_wlan\0".as_ptr()) as *const u8)))) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: BS_SM vdev %d Invalid total ref count %d\0".as_ptr()) as *const u8), ((b"ll_lt_sap_switch_to_non_wlan_from_wlan\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(bs_ctx)).vdev)) as i32), qdf_atomic_read((((&raw mut (*(bs_ctx)).total_ref_count)) as *mut atomic_t)));
    }
    bs_sm_deliver_event(wlan_vdev_get_psoc((*(bs_ctx)).vdev), (((1 as i32)) as u32), (((40u64)) as u16), ((bs_req) as *mut core::ffi::c_void));
}

// source line 1342
unsafe extern "C" fn ll_lt_sap_handle_bs_to_wlan_timeout(mut bs_ctx: *mut bearer_switch_info, mut bs_req: *mut wlan_bearer_switch_request) {
    let mut psoc: *mut wlan_objmgr_psoc = wlan_vdev_get_psoc((*(bs_ctx)).vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: BS_SM invalid psoc\0".as_ptr()) as *const u8), ((b"ll_lt_sap_handle_bs_to_wlan_timeout\0".as_ptr()) as *const u8));
        return;
    }
    bs_sm_transition_to(bs_ctx, (((3 as i32)) as u32));
    if (((*(bs_req)).source) == ((((2 as i32)) as u32))) {
        ll_lt_sap_deliver_audio_transport_switch_resp_to_fw(psoc, (*(bs_req)).req_type, (((2 as i32)) as u32));
    }
    (*(bs_ctx)).last_status = (((15 as i32)) as u32);
    ll_lt_sap_flush_bs_wlan_req(bs_ctx);
    ll_lt_sap_switch_to_non_wlan_from_wlan(bs_ctx);
}

// source line 1385
unsafe extern "C" fn ll_lt_sap_handle_bs_to_wlan_completed(mut bs_ctx: *mut bearer_switch_info, mut bs_req: *mut wlan_bearer_switch_request) {
    ll_lt_sap_stop_bs_req_timer(bs_ctx, (*(bs_req)).request_id);
    bs_sm_transition_to(bs_ctx, (((3 as i32)) as u32));
    (*(bs_ctx)).last_status = (0 as u32);
    ll_lt_sap_flush_bs_wlan_req(bs_ctx);
    ll_lt_sap_switch_to_non_wlan_from_wlan(bs_ctx);
}

// source line 1418
unsafe extern "C" fn ll_lt_sap_handle_bs_to_wlan_failure(mut bs_ctx: *mut bearer_switch_info, mut bs_req: *mut wlan_bearer_switch_request) {
    ll_lt_sap_stop_bs_req_timer(bs_ctx, (*(bs_req)).request_id);
    bs_sm_transition_to(bs_ctx, (((3 as i32)) as u32));
    (*(bs_ctx)).last_status = (((16 as i32)) as u32);
    ll_lt_sap_flush_bs_wlan_req(bs_ctx);
    ll_lt_sap_switch_to_non_wlan_from_wlan(bs_ctx);
}

// source line 1443
unsafe extern "C" fn bs_state_non_wlan_entry(mut ctx: *mut core::ffi::c_void) {
    let mut bs_ctx: *mut bearer_switch_info = ((ctx) as *mut bearer_switch_info);
    bs_sm_state_update(bs_ctx, (0 as u32));
}

// source line 1459
unsafe extern "C" fn bs_state_non_wlan_exit(mut ctx: *mut core::ffi::c_void) {
}

// source line 1475
unsafe extern "C" fn bs_state_non_wlan_event(mut ctx: *mut core::ffi::c_void, mut event: u16, mut data_len: u16, mut data: *mut core::ffi::c_void) -> bool {
    let mut event_handled: bool = ((1 as i32)) != 0;
    let mut bs_ctx: *mut bearer_switch_info = ((ctx) as *mut bearer_switch_info);
    let mut bs_req: *mut wlan_bearer_switch_request = ((data) as *mut wlan_bearer_switch_request);
    if ((((((event) as i32)) != ((4 as i32)))) && ((!(__ll_lt_sap_is_bs_req_valid(bs_req, ((b"bs_state_non_wlan_event\0".as_ptr()) as *const u8)))))) {
        return ((0 as i32)) != 0;
    }
    if (!(__ll_lt_sap_is_bs_ctx_valid(bs_ctx, ((b"bs_state_non_wlan_event\0".as_ptr()) as *const u8)))) {
        return ((0 as i32)) != 0;
    }
    match ((((event) as i32)) as i128) {
        0 => '__kf_sw_1: {
            ll_lt_sap_handle_bs_to_wlan_in_non_wlan_state(bs_ctx, bs_req);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            ll_lt_sap_handle_bs_to_non_wlan_in_non_wlan_state(bs_ctx, bs_req);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            ll_lt_sap_handle_bs_to_wlan_completed_wlan_in_non_wlan_state(bs_ctx);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            event_handled = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
    }
    return event_handled;
}

// source line 1521
unsafe extern "C" fn bs_state_non_wlan_req_entry(mut ctx: *mut core::ffi::c_void) {
    let mut bs_ctx: *mut bearer_switch_info = ((ctx) as *mut bearer_switch_info);
    bs_sm_state_update(bs_ctx, (((1 as i32)) as u32));
}

// source line 1537
unsafe extern "C" fn bs_state_non_wlan_req_exit(mut ctx: *mut core::ffi::c_void) {
}

// source line 1553
unsafe extern "C" fn bs_state_non_wlan_req_event(mut ctx: *mut core::ffi::c_void, mut event: u16, mut data_len: u16, mut data: *mut core::ffi::c_void) -> bool {
    let mut event_handled: bool = ((1 as i32)) != 0;
    let mut bs_ctx: *mut bearer_switch_info = ((ctx) as *mut bearer_switch_info);
    let mut bs_req: *mut wlan_bearer_switch_request = ((data) as *mut wlan_bearer_switch_request);
    if (!(__ll_lt_sap_is_bs_req_valid(bs_req, ((b"bs_state_non_wlan_req_event\0".as_ptr()) as *const u8)))) {
        return ((0 as i32)) != 0;
    }
    if (!(__ll_lt_sap_is_bs_ctx_valid(bs_ctx, ((b"bs_state_non_wlan_req_event\0".as_ptr()) as *const u8)))) {
        return ((0 as i32)) != 0;
    }
    match ((((event) as i32)) as i128) {
        0 => '__kf_sw_1: {
            ll_lt_sap_handle_bs_to_wlan_in_non_wlan_requested_state(bs_ctx, bs_req);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            ll_lt_sap_handle_bs_to_non_wlan_in_non_wlan_requested_state(bs_ctx, bs_req);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            ll_lt_sap_handle_bs_to_non_wlan_timeout(bs_ctx, bs_req);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            ll_lt_sap_handle_bs_to_non_wlan_completed(bs_ctx, bs_req);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            ll_lt_sap_handle_bs_to_non_wlan_failure(bs_ctx, bs_req);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            event_handled = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
    }
    return event_handled;
}

// source line 1601
unsafe extern "C" fn bs_state_wlan_entry(mut ctx: *mut core::ffi::c_void) {
    let mut bs_ctx: *mut bearer_switch_info = ((ctx) as *mut bearer_switch_info);
    bs_sm_state_update(bs_ctx, (((3 as i32)) as u32));
}

// source line 1617
unsafe extern "C" fn bs_state_wlan_exit(mut ctx: *mut core::ffi::c_void) {
}

// source line 1633
unsafe extern "C" fn bs_state_wlan_event(mut ctx: *mut core::ffi::c_void, mut event: u16, mut data_len: u16, mut data: *mut core::ffi::c_void) -> bool {
    let mut event_handled: bool = ((1 as i32)) != 0;
    let mut bs_ctx: *mut bearer_switch_info = ((ctx) as *mut bearer_switch_info);
    let mut bs_req: *mut wlan_bearer_switch_request = ((data) as *mut wlan_bearer_switch_request);
    if (!(__ll_lt_sap_is_bs_req_valid(bs_req, ((b"bs_state_wlan_event\0".as_ptr()) as *const u8)))) {
        return ((0 as i32)) != 0;
    }
    if (!(__ll_lt_sap_is_bs_ctx_valid(bs_ctx, ((b"bs_state_wlan_event\0".as_ptr()) as *const u8)))) {
        return ((0 as i32)) != 0;
    }
    match ((((event) as i32)) as i128) {
        0 => '__kf_sw_1: {
            ll_lt_sap_handle_bs_to_wlan_in_wlan_state(bs_ctx, bs_req);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            ll_lt_sap_handle_bs_to_non_wlan_in_wlan_state(bs_ctx, bs_req);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            event_handled = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
    }
    return event_handled;
}

// source line 1669
unsafe extern "C" fn bs_state_wlan_req_entry(mut ctx: *mut core::ffi::c_void) {
    let mut bs_ctx: *mut bearer_switch_info = ((ctx) as *mut bearer_switch_info);
    bs_sm_state_update(bs_ctx, (((2 as i32)) as u32));
}

// source line 1685
unsafe extern "C" fn bs_state_wlan_req_exit(mut ctx: *mut core::ffi::c_void) {
}

// source line 1701
unsafe extern "C" fn bs_state_wlan_req_event(mut ctx: *mut core::ffi::c_void, mut event: u16, mut data_len: u16, mut data: *mut core::ffi::c_void) -> bool {
    let mut event_handled: bool = ((1 as i32)) != 0;
    let mut bs_ctx: *mut bearer_switch_info = ((ctx) as *mut bearer_switch_info);
    let mut bs_req: *mut wlan_bearer_switch_request = ((data) as *mut wlan_bearer_switch_request);
    if (!(__ll_lt_sap_is_bs_req_valid(bs_req, ((b"bs_state_wlan_req_event\0".as_ptr()) as *const u8)))) {
        return ((0 as i32)) != 0;
    }
    if (!(__ll_lt_sap_is_bs_ctx_valid(bs_ctx, ((b"bs_state_wlan_req_event\0".as_ptr()) as *const u8)))) {
        return ((0 as i32)) != 0;
    }
    match ((((event) as i32)) as i128) {
        0 => '__kf_sw_1: {
            ll_lt_sap_handle_bs_to_wlan_in_wlan_req_state(bs_ctx, bs_req);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            ll_lt_sap_handle_bs_to_non_wlan_in_wlan_req_state(bs_ctx, bs_req);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            ll_lt_sap_handle_bs_to_wlan_timeout(bs_ctx, bs_req);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            ll_lt_sap_handle_bs_to_wlan_failure(bs_ctx, bs_req);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            ll_lt_sap_handle_bs_to_wlan_completed(bs_ctx, bs_req);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            event_handled = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
    }
    return event_handled;
}

// source line 1808
unsafe extern "C" fn bs_events_init(mut bs_ctx: *mut bearer_switch_info) {
    qdf_event_create((((&raw mut (*(bs_ctx)).p2p_go_bs_copletion_event)) as *mut qdf_evt));
}

// source line 1819
unsafe extern "C" fn bs_events_deinit(mut bs_ctx: *mut bearer_switch_info) {
    qdf_event_destroy((((&raw mut (*(bs_ctx)).p2p_go_bs_copletion_event)) as *mut qdf_evt));
}

// source line 1831
unsafe extern "C" fn bs_timers_init(mut bs_ctx: *mut bearer_switch_info) {
    qdf_mc_timer_init((((&raw mut (*(bs_ctx)).bs_request_timer)) as *mut qdf_mc_timer_s), (0 as u32), Some(bs_req_timeout_cb), ((bs_ctx) as *mut core::ffi::c_void));
    qdf_mc_timer_init((((&raw mut (*(bs_ctx)).bs_wlan_request_timer)) as *mut qdf_mc_timer_s), (0 as u32), Some(bs_wlan_request_timeout_cb), ((bs_ctx) as *mut core::ffi::c_void));
}

// source line 1845
unsafe extern "C" fn bs_timers_deinit(mut bs_ctx: *mut bearer_switch_info) {
    if (((((21 as i32)) as u32)) == (qdf_mc_timer_get_current_state((((&raw mut (*(bs_ctx)).bs_request_timer)) as *mut qdf_mc_timer_s)))) {
        qdf_mc_timer_stop((((&raw mut (*(bs_ctx)).bs_request_timer)) as *mut qdf_mc_timer_s));
    }
    qdf_mc_timer_destroy((((&raw mut (*(bs_ctx)).bs_request_timer)) as *mut qdf_mc_timer_s));
    if (((((21 as i32)) as u32)) == (qdf_mc_timer_get_current_state((((&raw mut (*(bs_ctx)).bs_wlan_request_timer)) as *mut qdf_mc_timer_s)))) {
        qdf_mc_timer_stop((((&raw mut (*(bs_ctx)).bs_wlan_request_timer)) as *mut qdf_mc_timer_s));
    }
    qdf_mc_timer_destroy((((&raw mut (*(bs_ctx)).bs_wlan_request_timer)) as *mut qdf_mc_timer_s));
}

// source line 1860
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bs_sm_create(mut bs_ctx: *mut bearer_switch_info) -> u32 {
    let mut sm: *mut wlan_sm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_sm);
    let mut name: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    scnprintf((((&raw mut (name))) as *mut u8), (64u64), ((b"BS_%d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(bs_ctx)).vdev)) as i32));
    sm = wlan_sm_create((((((&raw mut (name))) as *mut u8)) as *const u8), ((bs_ctx) as *mut core::ffi::c_void), (0 as u8), (((&raw mut (bs_sm_info))) as *mut wlan_sm_state_info), (((5 as u64)) as u8), (((&raw mut (bs_sm_event_names))) as *mut *const u8), (((8 as u64)) as u32));
    if (!(!(sm).is_null())) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev %d BS_SM State Machine creation failed\0".as_ptr()) as *const u8), ((b"bs_sm_create\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(bs_ctx)).vdev)) as i32));
        return (((2 as i32)) as u32);
    }
    ((*(bs_ctx)).sm).sm_hdl = sm;
    bs_lock_create(bs_ctx);
    bs_timers_init(bs_ctx);
    bs_events_init(bs_ctx);
    return (0 as u32);
}

// source line 1889
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bs_sm_destroy(mut bs_ctx: *mut bearer_switch_info) -> u32 {
    bs_events_deinit(bs_ctx);
    bs_timers_deinit(bs_ctx);
    bs_lock_destroy(bs_ctx);
    wlan_sm_delete(((*(bs_ctx)).sm).sm_hdl);
    return (0 as u32);
}

// source line 1900
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bs_get_state(mut bearer_switch_ctx: *mut bearer_switch_info) -> u32 {
    if (((!(!(bearer_switch_ctx).is_null()))) || ((!(!((*(bearer_switch_ctx)).vdev).is_null())))) {
        return (((4 as i32)) as u32);
    }
    return ((*(bearer_switch_ctx)).sm).bs_state;
}

// source line 1908
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bs_sm_deliver_event(mut psoc: *mut wlan_objmgr_psoc, mut event: u32, mut data_len: u16, mut data: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut bearer_switch_ctx: *mut bearer_switch_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bearer_switch_info);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut ll_sap_obj: *mut ll_sap_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ll_sap_vdev_priv_obj);
    let mut vdev_id: u8 = 0 as u8;
    '__lbl_rel_ref: {
        vdev_id = wlan_policy_mgr_get_ll_lt_sap_vdev_id(psoc);
        if ((((vdev_id) as i32)) == ((255 as i32))) {
            return (((4 as i32)) as u32);
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((105 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            return (((4 as i32)) as u32);
        }
        ll_sap_obj = ll_sap_get_vdev_priv_obj(vdev);
        if (!(!(ll_sap_obj).is_null())) {
            qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: BS_SM vdev %d ll_sap obj null\0".as_ptr()) as *const u8), ((b"bs_sm_deliver_event\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
            status = (((4 as i32)) as u32);
            break '__lbl_rel_ref;
        }
        bearer_switch_ctx = (*(ll_sap_obj)).bearer_switch_ctx;
        if (!(!(bearer_switch_ctx).is_null())) {
            status = (((16 as i32)) as u32);
            break '__lbl_rel_ref;
        }
        bs_lock_acquire(bearer_switch_ctx);
        status = wlan_sm_dispatch(((*(bearer_switch_ctx)).sm).sm_hdl, ((event) as u16), data_len, data);
        bs_lock_release(bearer_switch_ctx);
    } // label: rel_ref
    wlan_objmgr_vdev_release_ref(vdev, (((105 as i32)) as u32));
    return status;
    0 as u32
}

// source line 1954
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ll_lt_sap_switch_bearer_to_ble(mut psoc: *mut wlan_objmgr_psoc, mut bs_request: *mut wlan_bearer_switch_request) -> u32 {
    return bs_sm_deliver_event(psoc, (((1 as i32)) as u32), (((40u64)) as u16), ((bs_request) as *mut core::ffi::c_void));
}

// source line 1962
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ll_lt_sap_switch_bearer_to_wlan(mut psoc: *mut wlan_objmgr_psoc, mut bs_request: *mut wlan_bearer_switch_request) -> u32 {
    return bs_sm_deliver_event(psoc, (0 as u32), (((40u64)) as u16), ((bs_request) as *mut core::ffi::c_void));
}

// source line 1970
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ll_lt_sap_request_for_audio_transport_switch(mut vdev: *mut wlan_objmgr_vdev, mut req_type: u32) -> u32 {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut ll_sap_obj: *mut ll_sap_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ll_sap_vdev_priv_obj);
    let mut bearer_switch_ctx: *mut bearer_switch_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bearer_switch_info);
    let mut pdev_id: u8 = 0 as u8;
    ll_sap_obj = ll_sap_get_vdev_priv_obj(vdev);
    if (!(!(ll_sap_obj).is_null())) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: BS_SM vdev %d ll_sap obj null\0".as_ptr()) as *const u8), ((b"ll_lt_sap_request_for_audio_transport_switch\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return (((4 as i32)) as u32);
    }
    bearer_switch_ctx = (*(ll_sap_obj)).bearer_switch_ctx;
    if (!(!(bearer_switch_ctx).is_null())) {
        return (((4 as i32)) as u32);
    }
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        __qdf_trace_noop((((161 as i32)) as u32), ((b"pdev is NULL\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    pdev_id = wlan_objmgr_pdev_get_pdev_id(pdev);
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        __qdf_trace_noop((((161 as i32)) as u32), ((b"psoc is NULL\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((req_type) == ((0 as u32))) {
        __qdf_trace_noop((((161 as i32)) as u32), ((b"BS_SM vdev %d WLAN_BS_REQ_TO_NON_WLAN accepted\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return (0 as u32);
    } else {
        if ((req_type) == ((((1 as i32)) as u32))) {
            let mut coch_int_thrsld: u32 = wlan_dcs_get_trnsprt_switch_rjt_th_cu(psoc, pdev_id);
            let mut timer_state: u32 = qdf_mc_timer_get_current_state((((&raw mut (*(bearer_switch_ctx)).bs_wlan_request_timer)) as *mut qdf_mc_timer_s));
            if (((((qdf_atomic_read((((&raw mut (*(bearer_switch_ctx)).total_ref_count)) as *mut atomic_t))) != 0) || (((timer_state) == ((((21 as i32)) as u32)))))) || ((((*(ll_sap_obj)).cur_freq_unused_cu) > (coch_int_thrsld)))) {
                __qdf_trace_noop((((161 as i32)) as u32), ((b"BS_SM vdev %d WLAN_BS_REQ_TO_WLAN rejected, total ref count %d timer state %d cur_freq_unused_cu %u (threshold %u)\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), qdf_atomic_read((((&raw mut (*(bearer_switch_ctx)).total_ref_count)) as *mut atomic_t)), timer_state, (*(ll_sap_obj)).cur_freq_unused_cu, coch_int_thrsld);
                return (((16 as i32)) as u32);
            }
            __qdf_trace_noop((((161 as i32)) as u32), ((b"BS_SM vdev %d WLAN_BS_REQ_TO_WLAN accepted, timer state %d ref %d cur_freq_unused_cu %u (threshold %u)\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), timer_state, qdf_atomic_read((((&raw mut (*(bearer_switch_ctx)).total_ref_count)) as *mut atomic_t)), (*(ll_sap_obj)).cur_freq_unused_cu, coch_int_thrsld);
            return (0 as u32);
        }
    }
    qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: BS_SM vdev %d Invalid audio transport type %d\0".as_ptr()) as *const u8), ((b"ll_lt_sap_request_for_audio_transport_switch\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), req_type);
    return (((4 as i32)) as u32);
}

// source line 2055
unsafe extern "C" fn ll_lt_sap_deliver_wlan_audio_transport_switch_resp(mut vdev: *mut wlan_objmgr_vdev, mut status: u32) {
    let mut bs_request: *mut wlan_bearer_switch_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_bearer_switch_request);
    let mut ll_sap_obj: *mut ll_sap_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ll_sap_vdev_priv_obj);
    let mut bs_ctx: *mut bearer_switch_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bearer_switch_info);
    ll_sap_obj = ll_sap_get_vdev_priv_obj(vdev);
    if (!(!(ll_sap_obj).is_null())) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: BS_SM vdev %d ll_sap obj null\0".as_ptr()) as *const u8), ((b"ll_lt_sap_deliver_wlan_audio_transport_switch_resp\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return;
    }
    bs_ctx = (*(ll_sap_obj)).bearer_switch_ctx;
    if (!(!(bs_ctx).is_null())) {
        return;
    }
    bs_request = ll_lt_sap_find_first_valid_bs_wlan_req(bs_ctx);
    if ((status) == ((((1 as i32)) as u32))) {
        bs_sm_deliver_event(wlan_vdev_get_psoc(vdev), (((4 as i32)) as u32), (((40u64)) as u16), ((bs_request) as *mut core::ffi::c_void));
    } else {
        if ((status) == ((0 as u32))) {
            bs_sm_deliver_event(wlan_vdev_get_psoc(vdev), (((6 as i32)) as u32), (((40u64)) as u16), ((bs_request) as *mut core::ffi::c_void));
        } else {
            qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: BS_SM vdev %d Invalid BS status %d\0".as_ptr()) as *const u8), ((b"ll_lt_sap_deliver_wlan_audio_transport_switch_resp\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), status);
        }
    }
}

// source line 2106
unsafe extern "C" fn ll_lt_sap_deliver_non_wlan_audio_transport_switch_resp(mut vdev: *mut wlan_objmgr_vdev, mut status: u32) {
    let mut bs_request: *mut wlan_bearer_switch_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_bearer_switch_request);
    let mut ll_sap_obj: *mut ll_sap_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ll_sap_vdev_priv_obj);
    let mut bs_ctx: *mut bearer_switch_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bearer_switch_info);
    ll_sap_obj = ll_sap_get_vdev_priv_obj(vdev);
    if (!(!(ll_sap_obj).is_null())) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: BS_SM vdev %d ll_sap obj null\0".as_ptr()) as *const u8), ((b"ll_lt_sap_deliver_non_wlan_audio_transport_switch_resp\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return;
    }
    bs_ctx = (*(ll_sap_obj)).bearer_switch_ctx;
    if (!(!(bs_ctx).is_null())) {
        return;
    }
    bs_request = ll_lt_sap_find_first_valid_bs_non_wlan_req(bs_ctx);
    if !(bs_request).is_null() {
        if ((status) == ((((1 as i32)) as u32))) {
            bs_sm_deliver_event(wlan_vdev_get_psoc(vdev), (((5 as i32)) as u32), (((40u64)) as u16), ((bs_request) as *mut core::ffi::c_void));
        } else {
            if ((status) == ((0 as u32))) {
                bs_sm_deliver_event(wlan_vdev_get_psoc(vdev), (((7 as i32)) as u32), (((40u64)) as u16), ((bs_request) as *mut core::ffi::c_void));
            } else {
                qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: BS_SM_%d req_id 0x%x: Invalid BS status %d\0".as_ptr()) as *const u8), ((b"ll_lt_sap_deliver_non_wlan_audio_transport_switch_resp\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), (*(bs_request)).request_id, status);
            }
        }
        return;
    }
    if ((status) != ((((1 as i32)) as u32))) {
        __qdf_trace_noop((((161 as i32)) as u32), ((b"Vdev %d, Bearer switch to non-WLAN by other module failed %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), status);
        return;
    }
    bs_sm_transition_to(bs_ctx, (0 as u32));
}

// source line 2169
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ll_lt_sap_deliver_audio_transport_switch_resp(mut vdev: *mut wlan_objmgr_vdev, mut req_type: u32, mut status: u32) {
    let mut psoc: *mut wlan_objmgr_psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: BS_SM invalid psoc\0".as_ptr()) as *const u8), ((b"ll_lt_sap_deliver_audio_transport_switch_resp\0".as_ptr()) as *const u8));
        return;
    }
    ll_lt_sap_deliver_audio_transport_switch_resp_to_fw(psoc, req_type, status);
    if ((req_type) == ((0 as u32))) {
        ll_lt_sap_deliver_non_wlan_audio_transport_switch_resp(vdev, status);
    } else {
        if ((req_type) == ((((1 as i32)) as u32))) {
            let mut ll_sap_obj: *mut ll_sap_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ll_sap_vdev_priv_obj);
            let mut bs_ctx: *mut bearer_switch_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bearer_switch_info);
            ll_sap_obj = ll_sap_get_vdev_priv_obj(vdev);
            if (!(!(ll_sap_obj).is_null())) {
                qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: BS_SM vdev %d ll_sap obj null\0".as_ptr()) as *const u8), ((b"ll_lt_sap_deliver_audio_transport_switch_resp\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
                return;
            }
            bs_ctx = (*(ll_sap_obj)).bearer_switch_ctx;
            if (!(!(bs_ctx).is_null())) {
                return;
            }
            if (qdf_atomic_read((((&raw mut (*(bs_ctx)).total_ref_count)) as *mut atomic_t))) != 0 {
                __qdf_trace_noop((((161 as i32)) as u32), ((b"Reject bearer switch to wlan, ref_count %d\0".as_ptr()) as *const u8), qdf_atomic_read((((&raw mut (*(bs_ctx)).total_ref_count)) as *mut atomic_t)));
                return;
            }
            ll_lt_sap_deliver_wlan_audio_transport_switch_resp(vdev, status);
        } else {
            qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev %d Invalid req_type %d \0".as_ptr()) as *const u8), ((b"ll_lt_sap_deliver_audio_transport_switch_resp\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), req_type);
        }
    }
}

// source line 2224
unsafe extern "C" fn p2p_go_start_bearer_switch_requester_cb(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut request_id: u32, mut status: u32, mut req_value: u32, mut request_params: *mut core::ffi::c_void) {
    let mut bearer_switch_ctx: *mut bearer_switch_info = ((request_params) as *mut bearer_switch_info);
    qdf_event_set((((&raw mut (*(bearer_switch_ctx)).p2p_go_bs_copletion_event)) as *mut qdf_evt));
}

// source line 2236
unsafe extern "C" fn p2p_go_complete_bearer_switch_requester_cb(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut request_id: u32, mut status: u32, mut req_value: u32, mut request_params: *mut core::ffi::c_void) {
}

// source line 2248
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ll_lt_sap_switch_bearer(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut req_type: u32, mut source: u32, mut requester_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u8, u32, u32, u32, *mut core::ffi::c_void)>, mut arg_value: u32, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut bs_request: wlan_bearer_switch_request = { let mut __init: wlan_bearer_switch_request = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    let mut status: u32 = 0 as u32;
    (bs_request).vdev_id = vdev_id;
    (bs_request).request_id = ll_lt_sap_bearer_switch_get_id(psoc);
    (bs_request).req_type = req_type;
    (bs_request).source = source;
    (bs_request).requester_cb = requester_cb;
    (bs_request).arg_value = arg_value;
    (bs_request).arg = arg;
    if (((bs_request).req_type) == ((0 as u32))) {
        status = ll_lt_sap_switch_bearer_to_ble(psoc, (((&raw mut (bs_request))) as *mut wlan_bearer_switch_request));
    } else {
        if (((bs_request).req_type) == ((((1 as i32)) as u32))) {
            status = ll_lt_sap_switch_bearer_to_wlan(psoc, (((&raw mut (bs_request))) as *mut wlan_bearer_switch_request));
        } else {
            status = (((4 as i32)) as u32);
        }
    }
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d beaer_switch failed for req_type %d source %d status %d\0".as_ptr()) as *const u8), ((b"ll_lt_sap_switch_bearer\0".as_ptr()) as *const u8), (((bs_request).vdev_id) as i32), (bs_request).req_type, (bs_request).source, status);
    }
    return status;
}

// source line 2280
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ll_lt_sap_switch_bearer_for_p2p_go_start(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut oper_freq: u32, mut device_mode: u32) {
    let mut ll_lt_sap_freq: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut bearer_switch_ctx: *mut bearer_switch_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bearer_switch_info);
    let mut ll_sap_obj: *mut ll_sap_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ll_sap_vdev_priv_obj);
    let mut ll_lt_sap_vdev_id: u8 = 0 as u8;
    let mut ll_lt_sap_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_rel_ref: {
        ll_lt_sap_freq = (0 as u32);
        if ((device_mode) != ((((3 as i32)) as u32))) {
            return;
        }
        ll_lt_sap_vdev_id = wlan_policy_mgr_get_ll_lt_sap_vdev_id(psoc);
        if ((((ll_lt_sap_vdev_id) as i32)) == ((255 as i32))) {
            return;
        }
        ll_lt_sap_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, ll_lt_sap_vdev_id, (((105 as i32)) as u32));
        if (!(!(ll_lt_sap_vdev).is_null())) {
            return;
        }
        ll_sap_obj = ll_sap_get_vdev_priv_obj(ll_lt_sap_vdev);
        if (!(!(ll_sap_obj).is_null())) {
            qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: BS_SM vdev %d ll_sap obj null\0".as_ptr()) as *const u8), ((b"ll_lt_sap_switch_bearer_for_p2p_go_start\0".as_ptr()) as *const u8), ((ll_lt_sap_vdev_id) as i32));
            break '__lbl_rel_ref;
        }
        bearer_switch_ctx = (*(ll_sap_obj)).bearer_switch_ctx;
        if (!(!(bearer_switch_ctx).is_null())) {
            break '__lbl_rel_ref;
        }
        ll_lt_sap_freq = policy_mgr_get_ll_lt_sap_freq(psoc);
        if (!((ll_lt_sap_freq) != 0)) {
            break '__lbl_rel_ref;
        }
        if (!(policy_mgr_2_freq_always_on_same_mac(psoc, oper_freq, ll_lt_sap_freq))) {
            break '__lbl_rel_ref;
        }
        __qdf_trace_noop((((161 as i32)) as u32), ((b"P2P GO freq %d on same mac with ll_lt sap %d\0".as_ptr()) as *const u8), oper_freq, ll_lt_sap_freq);
        status = ll_lt_sap_switch_bearer(psoc, vdev_id, (0 as u32), (((3 as i32)) as u32), Some(p2p_go_start_bearer_switch_requester_cb), (0 as u32), ((bearer_switch_ctx) as *mut core::ffi::c_void));
        if (((0 as u32)) != (status)) {
            break '__lbl_rel_ref;
        }
        qdf_event_reset((((&raw mut (*(bearer_switch_ctx)).p2p_go_bs_copletion_event)) as *mut qdf_evt));
        status = qdf_wait_for_event_completion((((&raw mut (*(bearer_switch_ctx)).p2p_go_bs_copletion_event)) as *mut qdf_evt), (((5000 as i32)) as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: bearer switch to non-wlan failed for vdev %d\0".as_ptr()) as *const u8), ((b"ll_lt_sap_switch_bearer_for_p2p_go_start\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        }
    } // label: rel_ref
    wlan_objmgr_vdev_release_ref(ll_lt_sap_vdev, (((105 as i32)) as u32));
}

// source line 2354
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ll_lt_sap_switch_bearer_on_p2p_go_complete(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut device_mode: u32) {
    let mut ll_lt_sap_vdev_id: u8 = 0 as u8;
    if ((device_mode) != ((((3 as i32)) as u32))) {
        return;
    }
    ll_lt_sap_vdev_id = wlan_policy_mgr_get_ll_lt_sap_vdev_id(psoc);
    if ((((ll_lt_sap_vdev_id) as i32)) == ((255 as i32))) {
        return;
    }
    ll_lt_sap_switch_bearer(psoc, vdev_id, (((1 as i32)) as u32), (((3 as i32)) as u32), Some(p2p_go_complete_bearer_switch_requester_cb), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

