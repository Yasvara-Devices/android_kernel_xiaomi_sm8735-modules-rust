// ===========================================================================
// LAYER 1: Module Core Logic — qdf_notifier
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/qdf/src/qdf_notifier.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 20
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_register_blocking_notifier_chain(mut head: *mut blocking_notifier_head, mut qnb: *mut qdf_notif_block) -> u32 {
    let mut ret: i32 = __qdf_register_blocking_notifier_chain(head, (((&raw mut (*(qnb)).notif_block)) as *mut notifier_block));
    return qdf_status_from_os_return(ret);
}

// source line 30
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_unregister_blocking_notifier_chain(mut head: *mut blocking_notifier_head, mut qnb: *mut qdf_notif_block) -> u32 {
    let mut ret: i32 = __qdf_unregister_blocking_notifier_chain(head, (((&raw mut (*(qnb)).notif_block)) as *mut notifier_block));
    return qdf_status_from_os_return(ret);
}

// source line 41
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_blocking_notfier_call(mut head: *mut blocking_notifier_head, mut state: u64, mut data: *mut core::ffi::c_void) -> u32 {
    let mut ret: i32 = __qdf_blocking_notfier_call(head, state, data);
    return qdf_status_from_os_return(ret);
}

// source line 51
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_register_atomic_notifier_chain(mut head: *mut atomic_notifier_head, mut qnb: *mut qdf_notif_block) -> u32 {
    let mut ret: i32 = __qdf_register_atomic_notifier_chain(head, (((&raw mut (*(qnb)).notif_block)) as *mut notifier_block));
    return qdf_status_from_os_return(ret);
}

// source line 61
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_unregister_atomic_notifier_chain(mut head: *mut atomic_notifier_head, mut qnb: *mut qdf_notif_block) -> u32 {
    let mut ret: i32 = __qdf_unregister_atomic_notifier_chain(head, (((&raw mut (*(qnb)).notif_block)) as *mut notifier_block));
    return qdf_status_from_os_return(ret);
}

// source line 71
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_atomic_notfier_call(mut head: *mut atomic_notifier_head, mut v: u64, mut data: *mut core::ffi::c_void) -> u32 {
    let mut ret: i32 = __qdf_atomic_notifier_call(head, v, data);
    return qdf_status_from_os_return(ret);
}

