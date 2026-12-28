// ===========================================================================
// LAYER 1: Module Core Logic — reg_callbacks
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/regulatory/core/src/reg_callbacks.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 44
unsafe extern "C" fn reg_call_chan_change_cbks(mut psoc: *mut wlan_objmgr_psoc, mut pdev: *mut wlan_objmgr_pdev, mut ch_avoid_ind: bool, mut avoid_info: *mut avoid_freq_ind_data) {
    let mut cbk_list: *mut chan_change_cbk_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut chan_change_cbk_entry);
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut cur_chan_list: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut ctr: u32 = 0 as u32;
    let mut avoid_freq_ind: *mut avoid_freq_ind_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut avoid_freq_ind_data);
    let mut callback: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut wlan_objmgr_pdev, *mut regulatory_channel, *mut avoid_freq_ind_data, *mut core::ffi::c_void)> = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut wlan_objmgr_pdev, *mut regulatory_channel, *mut avoid_freq_ind_data, *mut core::ffi::c_void)>::None);
    let mut status: u32 = 0 as u32;
    psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: psoc reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_call_chan_change_cbks\0".as_ptr()) as *const u8));
        return;
    }
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: pdev reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_call_chan_change_cbks\0".as_ptr()) as *const u8));
        return;
    }
    cur_chan_list = ((__qdf_mem_malloc((3672 as u64), ((b"reg_call_chan_change_cbks\0".as_ptr()) as *const u8), (((70 as i32)) as u32))) as *mut regulatory_channel);
    if (!(!(cur_chan_list).is_null())) {
        return;
    }
    status = reg_get_pwrmode_chan_list(pdev, cur_chan_list, (0 as i32));
    if (!((((0 as u32)) == (status)))) {
        __qdf_mem_free(((cur_chan_list) as *mut core::ffi::c_void));
        return;
    }
    if ch_avoid_ind {
        avoid_freq_ind = avoid_info;
    }
    cbk_list = (((&raw mut (*(psoc_priv_obj)).cbk_list)) as *mut chan_change_cbk_entry);
    {
        ctr = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ctr; let __nv = (__old).wrapping_add(1); ctr = __nv; __old }; }
            if !(((ctr) < ((((30 as i32)) as u32)))) { break '__kf_loop_1; }
            callback = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut wlan_objmgr_pdev, *mut regulatory_channel, *mut avoid_freq_ind_data, *mut core::ffi::c_void)>::None);
            qdf_spin_lock_bh((((&raw mut (*(psoc_priv_obj)).cbk_list_lock)) as *mut qdf_spinlock), ((b"reg_call_chan_change_cbks\0".as_ptr()) as *const u8));
            if (((*(cbk_list).wrapping_offset((ctr) as isize))).cbk).is_some() {
                callback = ((*(cbk_list).wrapping_offset((ctr) as isize))).cbk;
            }
            qdf_spin_unlock_bh((((&raw mut (*(psoc_priv_obj)).cbk_list_lock)) as *mut qdf_spinlock));
            if (callback).is_some() {
                ((callback).unwrap_unchecked())(psoc, pdev, cur_chan_list, avoid_freq_ind, ((*(cbk_list).wrapping_offset((ctr) as isize))).arg);
            }
        }
    }
    __qdf_mem_free(((cur_chan_list) as *mut core::ffi::c_void));
}

// source line 100
#[inline(always)]
unsafe extern "C" fn reg_fill_freq_ext_payload(mut payload: *mut *mut reg_sched_payload, mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj) {
    (*((*(payload)))).ch_avoid_ind = (!((!((*(psoc_priv_obj)).ch_avoid_ext_ind))));
    qdf_mem_copy((((((&raw mut ((*((*(payload)))).avoid_info).freq_list)) as *mut ch_avoid_ind_type)) as *mut core::ffi::c_void), (((((&raw mut (*(psoc_priv_obj)).avoid_freq_ext_list)) as *mut ch_avoid_ind_type)) as *const core::ffi::c_void), (((680u64)) as u32));
    (*(psoc_priv_obj)).ch_avoid_ext_ind = ((0 as i32)) != 0;
}

// source line 125
unsafe extern "C" fn reg_alloc_and_fill_payload(mut psoc: *mut wlan_objmgr_psoc, mut pdev: *mut wlan_objmgr_pdev, mut payload: *mut *mut reg_sched_payload) {
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg psoc private obj is NULL\0".as_ptr()) as *const u8), ((b"reg_alloc_and_fill_payload\0".as_ptr()) as *const u8));
        (*(payload)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reg_sched_payload);
        return;
    }
    (*(payload)) = ((__qdf_mem_malloc((1424u64), ((b"reg_alloc_and_fill_payload\0".as_ptr()) as *const u8), (((138 as i32)) as u32))) as *mut reg_sched_payload);
    if !((*(payload))).is_null() {
        (*((*(payload)))).psoc = psoc;
        (*((*(payload)))).pdev = pdev;
        if reg_check_coex_unsafe_nb_user_prefer(psoc) {
            reg_fill_freq_ext_payload(payload, psoc_priv_obj);
        } else {
            (*((*(payload)))).ch_avoid_ind = (!((!(((*(psoc_priv_obj)).ch_avoid_ind) != 0))));
            qdf_mem_copy((((((&raw mut ((*((*(payload)))).avoid_info).freq_list)) as *mut ch_avoid_ind_type)) as *mut core::ffi::c_void), (((((&raw mut (*(psoc_priv_obj)).avoid_freq_list)) as *mut ch_avoid_ind_type)) as *const core::ffi::c_void), (((680u64)) as u32));
            (*(psoc_priv_obj)).ch_avoid_ind = (0 as u8);
        }
        qdf_mem_copy((((((&raw mut ((*((*(payload)))).avoid_info).chan_list)) as *mut unsafe_ch_list)) as *mut core::ffi::c_void), (((((&raw mut (*(psoc_priv_obj)).unsafe_chan_list)) as *mut unsafe_ch_list)) as *const core::ffi::c_void), (((720u64)) as u32));
    }
}

// source line 163
unsafe extern "C" fn reg_chan_change_flush_cbk_sb(mut msg: *mut scheduler_msg) -> u32 {
    let mut load: *mut reg_sched_payload = (((*(msg)).bodyptr) as *mut reg_sched_payload);
    let mut psoc: *mut wlan_objmgr_psoc = (*(load)).psoc;
    let mut pdev: *mut wlan_objmgr_pdev = (*(load)).pdev;
    wlan_objmgr_pdev_release_ref(pdev, (((21 as i32)) as u32));
    wlan_objmgr_psoc_release_ref(psoc, (((21 as i32)) as u32));
    __qdf_mem_free(((load) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 181
unsafe extern "C" fn reg_sched_chan_change_cbks_sb(mut msg: *mut scheduler_msg) -> u32 {
    let mut load: *mut reg_sched_payload = (((*(msg)).bodyptr) as *mut reg_sched_payload);
    let mut psoc: *mut wlan_objmgr_psoc = (*(load)).psoc;
    let mut pdev: *mut wlan_objmgr_pdev = (*(load)).pdev;
    reg_call_chan_change_cbks(psoc, pdev, (*(load)).ch_avoid_ind, (((&raw mut (*(load)).avoid_info)) as *mut avoid_freq_ind_data));
    wlan_objmgr_pdev_release_ref(pdev, (((21 as i32)) as u32));
    wlan_objmgr_psoc_release_ref(psoc, (((21 as i32)) as u32));
    __qdf_mem_free(((load) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 201
unsafe extern "C" fn reg_chan_change_flush_cbk_nb(mut msg: *mut scheduler_msg) -> u32 {
    let mut load: *mut reg_sched_payload = (((*(msg)).bodyptr) as *mut reg_sched_payload);
    let mut psoc: *mut wlan_objmgr_psoc = (*(load)).psoc;
    let mut pdev: *mut wlan_objmgr_pdev = (*(load)).pdev;
    wlan_objmgr_pdev_release_ref(pdev, (((22 as i32)) as u32));
    wlan_objmgr_psoc_release_ref(psoc, (((22 as i32)) as u32));
    __qdf_mem_free(((load) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 219
unsafe extern "C" fn reg_sched_chan_change_cbks_nb(mut msg: *mut scheduler_msg) -> u32 {
    let mut load: *mut reg_sched_payload = (((*(msg)).bodyptr) as *mut reg_sched_payload);
    let mut psoc: *mut wlan_objmgr_psoc = (*(load)).psoc;
    let mut pdev: *mut wlan_objmgr_pdev = (*(load)).pdev;
    reg_call_chan_change_cbks(psoc, pdev, (*(load)).ch_avoid_ind, (((&raw mut (*(load)).avoid_info)) as *mut avoid_freq_ind_data));
    wlan_objmgr_pdev_release_ref(pdev, (((22 as i32)) as u32));
    wlan_objmgr_psoc_release_ref(psoc, (((22 as i32)) as u32));
    __qdf_mem_free(((load) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 235
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_send_scheduler_msg_sb(mut psoc: *mut wlan_objmgr_psoc, mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut payload: *mut reg_sched_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reg_sched_payload);
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut status: u32 = 0 as u32;
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: pdev reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_send_scheduler_msg_sb\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!((*(pdev_priv_obj)).chan_list_recvd)) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Empty channel list\0".as_ptr()) as *const u8), ((b"reg_send_scheduler_msg_sb\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = wlan_objmgr_psoc_try_get_ref(psoc, (((21 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: error taking psoc ref cnt\0".as_ptr()) as *const u8), ((b"reg_send_scheduler_msg_sb\0".as_ptr()) as *const u8));
        return status;
    }
    status = wlan_objmgr_pdev_try_get_ref(pdev, (((21 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        wlan_objmgr_psoc_release_ref(psoc, (((21 as i32)) as u32));
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: error taking pdev ref cnt\0".as_ptr()) as *const u8), ((b"reg_send_scheduler_msg_sb\0".as_ptr()) as *const u8));
        return status;
    }
    reg_alloc_and_fill_payload(psoc, pdev, (((&raw mut (payload))) as *mut *mut reg_sched_payload));
    if (!(!(payload).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: malloc failed\0".as_ptr()) as *const u8), ((b"reg_send_scheduler_msg_sb\0".as_ptr()) as *const u8));
        wlan_objmgr_pdev_release_ref(pdev, (((21 as i32)) as u32));
        wlan_objmgr_psoc_release_ref(psoc, (((21 as i32)) as u32));
        return (((2 as i32)) as u32);
    }
    (msg).bodyptr = ((payload) as *mut core::ffi::c_void);
    (msg).callback = Some(reg_sched_chan_change_cbks_sb);
    (msg).flush_callback = Some(reg_chan_change_flush_cbk_sb);
    status = scheduler_post_message_debug((((81 as i32)) as u32), (((81 as i32)) as u32), (((73 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (281 as i32), ((b"reg_send_scheduler_msg_sb\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        wlan_objmgr_pdev_release_ref(pdev, (((21 as i32)) as u32));
        wlan_objmgr_psoc_release_ref(psoc, (((21 as i32)) as u32));
        __qdf_mem_free(((payload) as *mut core::ffi::c_void));
    }
    return status;
}

// source line 291
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_send_scheduler_msg_nb(mut psoc: *mut wlan_objmgr_psoc, mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut payload: *mut reg_sched_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reg_sched_payload);
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut status: u32 = 0 as u32;
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: pdev reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_send_scheduler_msg_nb\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!((*(pdev_priv_obj)).chan_list_recvd)) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Empty channel list\0".as_ptr()) as *const u8), ((b"reg_send_scheduler_msg_nb\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = wlan_objmgr_psoc_try_get_ref(psoc, (((22 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: error taking psoc ref cnt\0".as_ptr()) as *const u8), ((b"reg_send_scheduler_msg_nb\0".as_ptr()) as *const u8));
        return status;
    }
    status = wlan_objmgr_pdev_try_get_ref(pdev, (((22 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        wlan_objmgr_psoc_release_ref(psoc, (((22 as i32)) as u32));
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: error taking pdev ref cnt\0".as_ptr()) as *const u8), ((b"reg_send_scheduler_msg_nb\0".as_ptr()) as *const u8));
        return status;
    }
    reg_alloc_and_fill_payload(psoc, pdev, (((&raw mut (payload))) as *mut *mut reg_sched_payload));
    if (!(!(payload).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: malloc failed\0".as_ptr()) as *const u8), ((b"reg_send_scheduler_msg_nb\0".as_ptr()) as *const u8));
        wlan_objmgr_pdev_release_ref(pdev, (((22 as i32)) as u32));
        wlan_objmgr_psoc_release_ref(psoc, (((22 as i32)) as u32));
        return (((2 as i32)) as u32);
    }
    (msg).bodyptr = ((payload) as *mut core::ffi::c_void);
    (msg).callback = Some(reg_sched_chan_change_cbks_nb);
    (msg).flush_callback = Some(reg_chan_change_flush_cbk_nb);
    status = scheduler_post_message_debug((((81 as i32)) as u32), (((81 as i32)) as u32), (((72 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (336 as i32), ((b"reg_send_scheduler_msg_nb\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        wlan_objmgr_pdev_release_ref(pdev, (((22 as i32)) as u32));
        wlan_objmgr_psoc_release_ref(psoc, (((22 as i32)) as u32));
        __qdf_mem_free(((payload) as *mut core::ffi::c_void));
    }
    return status;
}

// source line 346
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_notify_sap_event(mut pdev: *mut wlan_objmgr_pdev, mut sap_state: bool) -> u32 {
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = 0 as u32;
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_notify_sap_event\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"reg_notify_sap_event\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_notify_sap_event\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_trace_msg((((81 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: sap_state: %d\0".as_ptr()) as *const u8), ((b"reg_notify_sap_event\0".as_ptr()) as *const u8), ((sap_state) as i32));
    if (((((*(pdev_priv_obj)).sap_state) as i32)) == (((sap_state) as i32))) {
        return (0 as u32);
    }
    (*(pdev_priv_obj)).sap_state = sap_state;
    reg_compute_pdev_current_chan_list(pdev_priv_obj);
    status = reg_send_scheduler_msg_sb(psoc, pdev);
    return status;
}

// source line 386
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_register_chan_change_callback(mut psoc: *mut wlan_objmgr_psoc, mut cbk: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut wlan_objmgr_pdev, *mut regulatory_channel, *mut avoid_freq_ind_data, *mut core::ffi::c_void)>, mut arg: *mut core::ffi::c_void) {
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut count: u32 = 0 as u32;
    psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg psoc private obj is NULL\0".as_ptr()) as *const u8), ((b"reg_register_chan_change_callback\0".as_ptr()) as *const u8));
        return;
    }
    qdf_spin_lock_bh((((&raw mut (*(psoc_priv_obj)).cbk_list_lock)) as *mut qdf_spinlock), ((b"reg_register_chan_change_callback\0".as_ptr()) as *const u8));
    {
        count = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
            if !(((count) < ((((30 as i32)) as u32)))) { break '__kf_loop_1; }
            if (!((((*((((&raw mut (*(psoc_priv_obj)).cbk_list)) as *mut chan_change_cbk_entry)).wrapping_offset((count) as isize))).cbk).is_some())) {
                ((*((((&raw mut (*(psoc_priv_obj)).cbk_list)) as *mut chan_change_cbk_entry)).wrapping_offset((count) as isize))).cbk = cbk;
                ((*((((&raw mut (*(psoc_priv_obj)).cbk_list)) as *mut chan_change_cbk_entry)).wrapping_offset((count) as isize))).arg = arg;
                { let __lp = ((&raw mut (*(psoc_priv_obj)).num_chan_change_cbks)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                break '__kf_loop_1;
            }
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(psoc_priv_obj)).cbk_list_lock)) as *mut qdf_spinlock));
    if ((count) == ((((30 as i32)) as u32))) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: callback list is full\0".as_ptr()) as *const u8), ((b"reg_register_chan_change_callback\0".as_ptr()) as *const u8));
    }
}

// source line 412
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_register_ctry_change_callback(mut psoc: *mut wlan_objmgr_psoc, mut cbk: Option<unsafe extern "C" fn(u8)>) {
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg psoc private obj is NULL\0".as_ptr()) as *const u8), ((b"reg_register_ctry_change_callback\0".as_ptr()) as *const u8));
        return;
    }
    qdf_spin_lock_bh((((&raw mut (*(psoc_priv_obj)).cbk_list_lock)) as *mut qdf_spinlock), ((b"reg_register_ctry_change_callback\0".as_ptr()) as *const u8));
    if (!((((*(psoc_priv_obj)).cc_cbk).cbk).is_some())) {
        ((*(psoc_priv_obj)).cc_cbk).cbk = cbk;
    }
    qdf_spin_unlock_bh((((&raw mut (*(psoc_priv_obj)).cbk_list_lock)) as *mut qdf_spinlock));
}

// source line 429
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_unregister_chan_change_callback(mut psoc: *mut wlan_objmgr_psoc, mut cbk: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut wlan_objmgr_pdev, *mut regulatory_channel, *mut avoid_freq_ind_data, *mut core::ffi::c_void)>) {
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut count: u32 = 0 as u32;
    psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg psoc private obj is NULL\0".as_ptr()) as *const u8), ((b"reg_unregister_chan_change_callback\0".as_ptr()) as *const u8));
        return;
    }
    qdf_spin_lock_bh((((&raw mut (*(psoc_priv_obj)).cbk_list_lock)) as *mut qdf_spinlock), ((b"reg_unregister_chan_change_callback\0".as_ptr()) as *const u8));
    {
        count = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
            if !(((count) < ((((30 as i32)) as u32)))) { break '__kf_loop_1; }
            if ((((match (((*((((&raw mut (*(psoc_priv_obj)).cbk_list)) as *mut chan_change_cbk_entry)).wrapping_offset((count) as isize))).cbk) { Some(__f) => __f as usize, None => 0usize }) as u64)) == (((match (cbk) { Some(__f) => __f as usize, None => 0usize }) as u64))) {
                ((*((((&raw mut (*(psoc_priv_obj)).cbk_list)) as *mut chan_change_cbk_entry)).wrapping_offset((count) as isize))).cbk = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut wlan_objmgr_pdev, *mut regulatory_channel, *mut avoid_freq_ind_data, *mut core::ffi::c_void)>::None);
                { let __lp = ((&raw mut (*(psoc_priv_obj)).num_chan_change_cbks)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                break '__kf_loop_1;
            }
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(psoc_priv_obj)).cbk_list_lock)) as *mut qdf_spinlock));
    if ((count) == ((((30 as i32)) as u32))) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: callback not found in the list\0".as_ptr()) as *const u8), ((b"reg_unregister_chan_change_callback\0".as_ptr()) as *const u8));
    }
}

// source line 454
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_unregister_ctry_change_callback(mut psoc: *mut wlan_objmgr_psoc, mut cbk: Option<unsafe extern "C" fn(u8)>) {
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg psoc private obj is NULL\0".as_ptr()) as *const u8), ((b"reg_unregister_ctry_change_callback\0".as_ptr()) as *const u8));
        return;
    }
    qdf_spin_lock_bh((((&raw mut (*(psoc_priv_obj)).cbk_list_lock)) as *mut qdf_spinlock), ((b"reg_unregister_ctry_change_callback\0".as_ptr()) as *const u8));
    if ((((match (((*(psoc_priv_obj)).cc_cbk).cbk) { Some(__f) => __f as usize, None => 0usize }) as u64)) == (((match (cbk) { Some(__f) => __f as usize, None => 0usize }) as u64))) {
        ((*(psoc_priv_obj)).cc_cbk).cbk = (Option::<unsafe extern "C" fn(u8)>::None);
    }
    qdf_spin_unlock_bh((((&raw mut (*(psoc_priv_obj)).cbk_list_lock)) as *mut qdf_spinlock));
}

// source line 472
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_register_is_chan_connected_callback(mut psoc: *mut wlan_objmgr_psoc, mut cbk: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u32, u32, u32) -> *mut wlan_channel>) {
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg psoc private obj is NULL\0".as_ptr()) as *const u8), ((b"reg_register_is_chan_connected_callback\0".as_ptr()) as *const u8));
        return;
    }
    qdf_spin_lock_bh((((&raw mut (*(psoc_priv_obj)).cbk_list_lock)) as *mut qdf_spinlock), ((b"reg_register_is_chan_connected_callback\0".as_ptr()) as *const u8));
    if (!((((*(psoc_priv_obj)).conn_chan_cb).cbk).is_some())) {
        ((*(psoc_priv_obj)).conn_chan_cb).cbk = cbk;
    }
    qdf_spin_unlock_bh((((&raw mut (*(psoc_priv_obj)).cbk_list_lock)) as *mut qdf_spinlock));
}

// source line 490
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_unregister_is_chan_connected_callback(mut psoc: *mut wlan_objmgr_psoc, mut cbk: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u32, u32, u32) -> *mut wlan_channel>) {
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg psoc private obj is NULL\0".as_ptr()) as *const u8), ((b"reg_unregister_is_chan_connected_callback\0".as_ptr()) as *const u8));
        return;
    }
    qdf_spin_lock_bh((((&raw mut (*(psoc_priv_obj)).cbk_list_lock)) as *mut qdf_spinlock), ((b"reg_unregister_is_chan_connected_callback\0".as_ptr()) as *const u8));
    if ((((match (((*(psoc_priv_obj)).conn_chan_cb).cbk) { Some(__f) => __f as usize, None => 0usize }) as u64)) == (((match (cbk) { Some(__f) => __f as usize, None => 0usize }) as u64))) {
        ((*(psoc_priv_obj)).conn_chan_cb).cbk = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u32, u32, u32) -> *mut wlan_channel>::None);
    }
    qdf_spin_unlock_bh((((&raw mut (*(psoc_priv_obj)).cbk_list_lock)) as *mut qdf_spinlock));
}

