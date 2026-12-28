// ===========================================================================
// LAYER 1: Module Core Logic — cam_parklens_thread
// Source: qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_sensor_utils/cam_parklens_thread.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_camera_c1_t20_init_completion"]
    fn init_completion(x: *mut completion);
}

// source line 3
#[unsafe(no_mangle)]
pub unsafe extern "C" fn parklens_thread_run(mut thread_handler: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, mut data: *mut core::ffi::c_void, mut thread_name: *mut u8) -> *mut task_struct {
    let mut task: *mut task_struct = kthread_create_on_node(thread_handler, data, ((1 as i32)).wrapping_neg(), thread_name);
    if __kforge_is_err(((task) as *const core::ffi::c_void)) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
    }
    wake_up_process(task);
    return task;
}

// source line 18
#[unsafe(no_mangle)]
pub unsafe extern "C" fn parklens_wake_up_process(mut thread: *mut task_struct) -> i32 {
    return wake_up_process(thread);
}

// source line 23
#[unsafe(no_mangle)]
pub unsafe extern "C" fn parklens_exit_thread(mut status: bool) -> bool {
    { if core::hint::unlikely((((((debug_mdl) & ((8192 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (13 as i32), (4 as i32), ((b"parklens_exit_thread\0".as_ptr()) as *const u8), (25 as i32), ((b"[ParklensLog] exit - parklens thread\0".as_ptr()) as *const u8));
 };
}
 };
    if ((((status) as i32)) == ((1 as i32))) {
        kthread_complete_and_exit((core::ptr::null_mut::<core::ffi::c_void>() as *mut completion), (0 as i64));
    } else {
        kthread_complete_and_exit((core::ptr::null_mut::<core::ffi::c_void>() as *mut completion), (((9 as i32)) as i64));
    }
    return ((1 as i32)) != 0;
}

// source line 35
#[unsafe(no_mangle)]
pub unsafe extern "C" fn parklens_event_create(mut event: *mut parklens_event) -> i32 {
    if (!(!(event).is_null())) {
        return ((1 as i32)).wrapping_neg();
    }
    if (((*(event)).cookie) == ((((305402420 as i32)) as u32))) {
        return ((2 as i32)).wrapping_neg();
    }
    init_completion((((&raw mut (*(event)).complete)) as *mut completion));
    (*(event)).cookie = (((305402420 as i32)) as u32);
    return (0 as i32);
}

// source line 51
#[unsafe(no_mangle)]
pub unsafe extern "C" fn parklens_event_set(mut event: *mut parklens_event) -> i32 {
    if (!(!(event).is_null())) {
        return ((1 as i32)).wrapping_neg();
    }
    if (((*(event)).cookie) != ((((305402420 as i32)) as u32))) {
        return ((2 as i32)).wrapping_neg();
    }
    (*(event)).done = ((1 as i32)) != 0;
    complete((((&raw mut (*(event)).complete)) as *mut completion));
    return (0 as i32);
}

// source line 66
#[unsafe(no_mangle)]
pub unsafe extern "C" fn parklens_event_reset(mut event: *mut parklens_event) -> i32 {
    if (!(!(event).is_null())) {
        return ((1 as i32)).wrapping_neg();
    }
    if (((*(event)).cookie) != ((((305402420 as i32)) as u32))) {
        return ((2 as i32)).wrapping_neg();
    }
    (*(event)).done = ((0 as i32)) != 0;
    (*(event)).force_set = ((0 as i32)) != 0;
    reinit_completion((((&raw mut (*(event)).complete)) as *mut completion));
    return (0 as i32);
}

// source line 83
#[unsafe(no_mangle)]
pub unsafe extern "C" fn parklens_wait_single_event(mut event: *mut parklens_event, mut timeout: u32) -> i32 {
    if (((((preempt_count()) as u64)) & ((4278255360 as u64)))) != 0 {
        return ((1 as i32)).wrapping_neg();
    }
    if (!(!(event).is_null())) {
        return ((2 as i32)).wrapping_neg();
    }
    if (((*(event)).cookie) != ((((305402420 as i32)) as u32))) {
        return ((3 as i32)).wrapping_neg();
    }
    if (timeout) != 0 {
        let mut ret: i64 = ((wait_for_completion_timeout((((&raw mut (*(event)).complete)) as *mut completion), msecs_to_jiffies(timeout))) as i64);
        if ((ret) <= ((0 as i64))) {
            return ((4 as i32)).wrapping_neg();
        }
    } else {
        wait_for_completion((((&raw mut (*(event)).complete)) as *mut completion));
    }
    return (0 as i32);
}

// source line 111
#[unsafe(no_mangle)]
pub unsafe extern "C" fn parklens_event_destroy(mut event: *mut parklens_event) -> i32 {
    if (!(!(event).is_null())) {
        return ((1 as i32)).wrapping_neg();
    }
    if (((*(event)).cookie) != ((((305402420 as i32)) as u32))) {
        return ((2 as i32)).wrapping_neg();
    }
    complete_all((((&raw mut (*(event)).complete)) as *mut completion));
    memset(((event) as *mut core::ffi::c_void), (0 as i32), (40u64));
    return (0 as i32);
}

// source line 129
#[unsafe(no_mangle)]
pub unsafe extern "C" fn parklens_wake_lock_create(mut lock: *mut parklens_wake_lock, mut name: *const u8) -> i32 {
    memset(((lock) as *mut core::ffi::c_void), (0 as i32), (200u64));
    (*(lock)).r#priv = wakeup_source_register(((*(lock)).lock).dev, name);
    if (!(!((*(lock)).r#priv).is_null())) {
        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"parklens_wake_lock_create\0".as_ptr()) as *const u8), (136 as i32), ((b"[ParklensLog] Failed to create wake lock\0".as_ptr()) as *const u8));
 };
        return ((1 as i32)).wrapping_neg();
    }
    (*(lock)).lock = (*((*(lock)).r#priv));
    return (0 as i32);
}

// source line 144
#[unsafe(no_mangle)]
pub unsafe extern "C" fn parklens_wake_lock_acquire(mut lock: *mut parklens_wake_lock) -> i32 {
    __pm_stay_awake((*(lock)).r#priv);
    return (0 as i32);
}

// source line 151
#[unsafe(no_mangle)]
pub unsafe extern "C" fn parklens_wake_lock_release(mut lock: *mut parklens_wake_lock) -> i32 {
    __pm_relax((*(lock)).r#priv);
    return (0 as i32);
}

// source line 158
#[unsafe(no_mangle)]
pub unsafe extern "C" fn parklens_wake_lock_destroy(mut lock: *mut parklens_wake_lock) -> i32 {
    wakeup_source_unregister((*(lock)).r#priv);
    return (0 as i32);
}

