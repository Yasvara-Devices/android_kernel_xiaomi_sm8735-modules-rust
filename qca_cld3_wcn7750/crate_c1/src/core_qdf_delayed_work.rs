// ===========================================================================
// LAYER 1: Module Core Logic — qdf_delayed_work
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/qdf/linux/src/qdf_delayed_work.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_delayed_work_create: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_delayed_work_create ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_delayed_work_destroy: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_delayed_work_destroy ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_delayed_work_start: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_delayed_work_start ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_delayed_work_stop_sync: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_delayed_work_stop_sync ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_delayed_work_stop: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_delayed_work_stop ; .previous");

// source line 60
#[inline(always)]
unsafe extern "C" fn qdf_dwork_dbg_track(mut dwork: *mut qdf_delayed_work, mut func: *const u8, mut line: u32) -> u32 {
    return (0 as u32);
}

// source line 66
#[inline(always)]
unsafe extern "C" fn qdf_dwork_dbg_untrack(mut dwork: *mut qdf_delayed_work, mut func: *const u8, mut line: u32) {
}

// source line 71
unsafe extern "C" fn __qdf_delayed_work_handler(mut work: *mut work_struct) {
    let mut dwork: *mut qdf_delayed_work = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qdf_delayed_work) };
    (((*(dwork)).callback).unwrap_unchecked())((*(dwork)).context);
}

// source line 79
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_delayed_work_create(mut dwork: *mut qdf_delayed_work, mut callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, mut context: *mut core::ffi::c_void, mut func: *const u8, mut line: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    {
        if (!(!(dwork).is_null())) {
        }
    }
    {
        if (!((callback).is_some())) {
        }
    }
    if (((!(!(dwork).is_null()))) || ((!((callback).is_some())))) {
        return (((4 as i32)) as u32);
    }
    status = qdf_dwork_dbg_track(dwork, func, line);
    if (((0 as u32)) != (status)) {
        return status;
    }
    {
        {
            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
            {
                __init_work((((&raw mut (*((((&raw mut (*(dwork)).dwork)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                (*((((&raw mut (*((((&raw mut (*(dwork)).dwork)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(dwork)).dwork)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                (*((((&raw mut (*((((&raw mut (*(dwork)).dwork)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(__qdf_delayed_work_handler);
            }
        }
        timer_init_key((((&raw mut (*((((&raw mut (*(dwork)).dwork)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
    }
    (*(dwork)).callback = callback;
    (*(dwork)).context = context;
    return (0 as u32);
}

// source line 104
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_delayed_work_destroy(mut dwork: *mut qdf_delayed_work, mut func: *const u8, mut line: u32) {
    __qdf_delayed_work_stop_sync(dwork);
    qdf_dwork_dbg_untrack(dwork, func, line);
}

// source line 113
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_delayed_work_start(mut dwork: *mut qdf_delayed_work, mut msec: u32) -> bool {
    return schedule_delayed_work((((&raw mut (*(dwork)).dwork)) as *mut delayed_work), msecs_to_jiffies(msec));
}

// source line 120
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_delayed_work_stop_sync(mut dwork: *mut qdf_delayed_work) -> bool {
    return cancel_delayed_work_sync((((&raw mut (*(dwork)).dwork)) as *mut delayed_work));
}

// source line 127
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_delayed_work_stop(mut dwork: *mut qdf_delayed_work) -> bool {
    return cancel_delayed_work((((&raw mut (*(dwork)).dwork)) as *mut delayed_work));
}

