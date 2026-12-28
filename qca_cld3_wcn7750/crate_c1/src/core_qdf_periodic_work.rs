// ===========================================================================
// LAYER 1: Module Core Logic — qdf_periodic_work
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/qdf/linux/src/qdf_periodic_work.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 60
#[inline(always)]
unsafe extern "C" fn qdf_pwork_dbg_track(mut pwork: *mut qdf_periodic_work, mut func: *const u8, mut line: u32) -> u32 {
    return (0 as u32);
}

// source line 66
#[inline(always)]
unsafe extern "C" fn qdf_pwork_dbg_untrack(mut pwork: *mut qdf_periodic_work, mut func: *const u8, mut line: u32) {
}

// source line 71
unsafe extern "C" fn __qdf_periodic_work_handler(mut work: *mut work_struct) {
    let mut pwork: *mut qdf_periodic_work = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qdf_periodic_work) };
    let mut msec: u32 = 0 as u32;
    (((*(pwork)).callback).unwrap_unchecked())((*(pwork)).context);
    msec = (*(pwork)).msec;
    if (msec) != 0 {
        schedule_delayed_work((((&raw mut (*(pwork)).dwork)) as *mut delayed_work), msecs_to_jiffies(msec));
    }
}

// source line 85
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_periodic_work_create(mut pwork: *mut qdf_periodic_work, mut callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, mut context: *mut core::ffi::c_void, mut func: *const u8, mut line: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    {
        if (!(!(pwork).is_null())) {
        }
    }
    {
        if (!((callback).is_some())) {
        }
    }
    if (((!(!(pwork).is_null()))) || ((!((callback).is_some())))) {
        return (((4 as i32)) as u32);
    }
    status = qdf_pwork_dbg_track(pwork, func, line);
    if (((0 as u32)) != (status)) {
        return status;
    }
    {
        {
            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
            {
                __init_work((((&raw mut (*((((&raw mut (*(pwork)).dwork)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                (*((((&raw mut (*((((&raw mut (*(pwork)).dwork)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(pwork)).dwork)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                (*((((&raw mut (*((((&raw mut (*(pwork)).dwork)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(__qdf_periodic_work_handler);
            }
        }
        timer_init_key((((&raw mut (*((((&raw mut (*(pwork)).dwork)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2621440 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
    }
    (*(pwork)).callback = callback;
    (*(pwork)).context = context;
    (*(pwork)).msec = (0 as u32);
    return (0 as u32);
}

// source line 109
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_periodic_work_destroy(mut pwork: *mut qdf_periodic_work, mut func: *const u8, mut line: u32) {
    qdf_periodic_work_stop_sync(pwork);
    qdf_pwork_dbg_untrack(pwork, func, line);
}

// source line 116
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_periodic_work_start(mut pwork: *mut qdf_periodic_work, mut msec: u32) -> bool {
    {
        if (!((msec) != 0)) {
        }
    }
    if (!((msec) != 0)) {
        return ((0 as i32)) != 0;
    }
    (*(pwork)).msec = msec;
    return schedule_delayed_work((((&raw mut (*(pwork)).dwork)) as *mut delayed_work), msecs_to_jiffies(msec));
}

// source line 127
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_periodic_work_stop_async(mut pwork: *mut qdf_periodic_work) -> bool {
    let mut pending: bool = (((*(pwork)).msec) != ((0 as u32)));
    (*(pwork)).msec = (0 as u32);
    cancel_delayed_work((((&raw mut (*(pwork)).dwork)) as *mut delayed_work));
    return pending;
}

// source line 137
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_periodic_work_stop_sync(mut pwork: *mut qdf_periodic_work) -> bool {
    let mut pending: bool = (((*(pwork)).msec) != ((0 as u32)));
    (*(pwork)).msec = (0 as u32);
    '__kf_loop_1: while cancel_delayed_work_sync((((&raw mut (*(pwork)).dwork)) as *mut delayed_work)) {
    }
    return pending;
}

