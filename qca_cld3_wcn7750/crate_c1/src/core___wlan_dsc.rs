// ===========================================================================
// LAYER 1: Module Core Logic — __wlan_dsc
// Source: qcom/opensource/wlan/qcacld-3.0/components/dsc/src/__wlan_dsc.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 125
#[inline(always)]
unsafe extern "C" fn __dsc_dbg_ops_init(mut ops: *mut dsc_ops) {
}

// source line 127
#[inline(always)]
unsafe extern "C" fn __dsc_dbg_ops_deinit(mut ops: *mut dsc_ops) {
}

// source line 130
#[inline(always)]
unsafe extern "C" fn __dsc_dbg_ops_insert(mut ops: *mut dsc_ops, mut func: *const u8) -> u32 {
    return (0 as u32);
}

// source line 136
#[inline(always)]
unsafe extern "C" fn __dsc_dbg_ops_remove(mut ops: *mut dsc_ops, mut func: *const u8) {
}

// source line 139
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __dsc_ops_init(mut ops: *mut dsc_ops) {
    (*(ops)).count = (0 as u32);
    qdf_event_create((((&raw mut (*(ops)).event)) as *mut qdf_evt));
    __dsc_dbg_ops_init(ops);
}

// source line 146
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __dsc_ops_deinit(mut ops: *mut dsc_ops) {
    __dsc_assert((!(((*(ops)).count) != 0)), ((b"!ops->count\0".as_ptr()) as *const u8), ((b"__dsc_ops_deinit\0".as_ptr()) as *const u8), (((149 as i32)) as u32));
    __dsc_dbg_ops_deinit(ops);
    qdf_event_destroy((((&raw mut (*(ops)).event)) as *mut qdf_evt));
}

// source line 155
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __dsc_ops_insert(mut ops: *mut dsc_ops, mut func: *const u8) -> u32 {
    let mut status: u32 = __dsc_dbg_ops_insert(ops, func);
    if (((0 as u32)) != (status)) {
        return status;
    }
    { let __lp = ((&raw mut (*(ops)).count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return (0 as u32);
}

// source line 168
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __dsc_ops_remove(mut ops: *mut dsc_ops, mut func: *const u8) -> bool {
    __dsc_assert(((*(ops)).count) != 0, ((b"ops->count\0".as_ptr()) as *const u8), ((b"__dsc_ops_remove\0".as_ptr()) as *const u8), (((170 as i32)) as u32));
    { let __lp = ((&raw mut (*(ops)).count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    __dsc_dbg_ops_remove(ops, func);
    return (((*(ops)).count) == ((0 as u32)));
}

// source line 270
#[inline(always)]
unsafe extern "C" fn __dsc_dbg_trans_timeout_start(mut trans: *mut dsc_trans) -> u32 {
    return (0 as u32);
}

// source line 275
#[inline(always)]
unsafe extern "C" fn __dsc_dbg_trans_timeout_stop(mut trans: *mut dsc_trans) {
}

// source line 278
#[inline(always)]
unsafe extern "C" fn __dsc_dbg_tran_wait_timeout_start(mut tran: *mut dsc_tran) -> u32 {
    return (0 as u32);
}

// source line 283
#[inline(always)]
unsafe extern "C" fn __dsc_dbg_tran_wait_timeout_stop(mut tran: *mut dsc_tran) {
}

// source line 286
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __dsc_trans_init(mut trans: *mut dsc_trans) {
    (*(trans)).active_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    qdf_list_create((((&raw mut (*(trans)).queue)) as *mut qdf_list_s), (0 as u32));
}

// source line 292
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __dsc_trans_deinit(mut trans: *mut dsc_trans) {
    qdf_list_destroy((((&raw mut (*(trans)).queue)) as *mut qdf_list_s));
    (*(trans)).active_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
}

// source line 298
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __dsc_trans_start(mut trans: *mut dsc_trans, mut desc: *const u8) -> u32 {
    let mut status: u32 = __dsc_dbg_trans_timeout_start(trans);
    if (((0 as u32)) != (status)) {
        return status;
    }
    __dsc_assert((!(!((*(trans)).active_desc).is_null())), ((b"!trans->active_desc\0".as_ptr()) as *const u8), ((b"__dsc_trans_start\0".as_ptr()) as *const u8), (((306 as i32)) as u32));
    (*(trans)).active_desc = desc;
    return (0 as u32);
}

// source line 312
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __dsc_trans_stop(mut trans: *mut dsc_trans) {
    __dsc_assert(!((*(trans)).active_desc).is_null(), ((b"trans->active_desc\0".as_ptr()) as *const u8), ((b"__dsc_trans_stop\0".as_ptr()) as *const u8), (((314 as i32)) as u32));
    (*(trans)).active_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    __dsc_dbg_trans_timeout_stop(trans);
}

// source line 319
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __dsc_trans_queue(mut trans: *mut dsc_trans, mut tran: *mut dsc_tran, mut desc: *const u8) -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_event_destroy: {
        (*(tran)).abort = ((0 as i32)) != 0;
        (*(tran)).desc = desc;
        qdf_event_create((((&raw mut (*(tran)).event)) as *mut qdf_evt));
        status = __dsc_dbg_tran_wait_timeout_start(tran);
        if (((0 as u32)) != (status)) {
            break '__lbl_event_destroy;
        }
        qdf_list_insert_back((((&raw mut (*(trans)).queue)) as *mut qdf_list_s), (((&raw mut (*(tran)).node)) as *mut list_head));
        return (0 as u32);
    } // label: event_destroy
    qdf_event_destroy((((&raw mut (*(tran)).event)) as *mut qdf_evt));
    return status;
    0 as u32
}

// source line 348
unsafe extern "C" fn __dsc_trans_dequeue(mut trans: *mut dsc_trans) -> *mut dsc_tran {
    let mut status: u32 = 0 as u32;
    let mut node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut tran: *mut dsc_tran = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsc_tran);
    status = qdf_list_remove_front((((&raw mut (*(trans)).queue)) as *mut qdf_list_s), (((&raw mut (node))) as *mut *mut list_head));
    if (((0 as u32)) != (status)) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsc_tran);
    }
    tran = { {
}
(((((((node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsc_tran) };
    __dsc_dbg_tran_wait_timeout_stop(tran);
    return tran;
}

// source line 364
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __dsc_trans_abort(mut trans: *mut dsc_trans) -> bool {
    let mut tran: *mut dsc_tran = __dsc_trans_dequeue(trans);
    if (!(!(tran).is_null())) {
        return ((0 as i32)) != 0;
    }
    (*(tran)).abort = ((1 as i32)) != 0;
    qdf_event_set((((&raw mut (*(tran)).event)) as *mut qdf_evt));
    return ((1 as i32)) != 0;
}

// source line 378
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __dsc_trans_trigger(mut trans: *mut dsc_trans) -> bool {
    let mut tran: *mut dsc_tran = __dsc_trans_dequeue(trans);
    if (!(!(tran).is_null())) {
        return ((0 as i32)) != 0;
    }
    __dsc_trans_start(trans, (*(tran)).desc);
    qdf_event_set((((&raw mut (*(tran)).event)) as *mut qdf_evt));
    return ((1 as i32)) != 0;
}

// source line 392
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __dsc_trans_active(mut trans: *mut dsc_trans) -> bool {
    return (!((!(!((*(trans)).active_desc).is_null()))));
}

// source line 397
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __dsc_trans_queued(mut trans: *mut dsc_trans) -> bool {
    return (!(qdf_list_empty((((&raw mut (*(trans)).queue)) as *mut qdf_list_s))));
}

// source line 402
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __dsc_trans_active_or_queued(mut trans: *mut dsc_trans) -> bool {
    return (((((__dsc_trans_active(trans)) as i32)) != 0) || ((((__dsc_trans_queued(trans)) as i32)) != 0));
}

// source line 407
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __dsc_tran_wait(mut tran: *mut dsc_tran) -> u32 {
    let mut status: u32 = qdf_wait_single_event((((&raw mut (*(tran)).event)) as *mut qdf_evt), (0 as u32));
    qdf_event_destroy((((&raw mut (*(tran)).event)) as *mut qdf_evt));
    if (((0 as u32)) != (status)) {
        return status;
    }
    if (*(tran)).abort {
        return (((10 as i32)) as u32);
    }
    return (0 as u32);
}

