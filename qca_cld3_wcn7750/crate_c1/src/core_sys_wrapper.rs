// ===========================================================================
// LAYER 1: Module Core Logic — sys_wrapper
// Source: qcom/opensource/wlan/qcacld-3.0/core/mac/src/sys/legacy/src/platform/src/sys_wrapper.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 82
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tx_timer_activate(mut timer_ptr: *mut TX_TIMER_STRUCT) -> u32 {
    let mut status: u32 = 0 as u32;
    if (!(!(timer_ptr).is_null())) {
        return (((21 as i32)) as u32);
    }
    if (((((3735928559 as u32)) as u64)) != ((*(timer_ptr)).tmrSignature)) {
        {
            if (!((((*(timer_ptr)).tmrSignature) == ((0 as u64))))) {
            }
        }
        return (((21 as i32)) as u32);
    }
    {
        if (!((((0 as u64)) != (strlen((((((&raw mut (*(timer_ptr)).timerName)) as *mut u8)) as *const u8)))))) {
        }
    }
    status = qdf_mc_timer_start((((&raw mut (*(timer_ptr)).qdf_timer)) as *mut qdf_mc_timer_s), (((*(timer_ptr)).initScheduleTimeInMsecs) as u32));
    if (((0 as u32)) == (status)) {
        return (0 as u32);
    } else {
        if (((((6 as i32)) as u32)) == (status)) {
            qdf_trace_msg((((55 as i32)) as u32), (((8 as i32)) as u32), ((b"Timer %s is already running\n\0".as_ptr()) as *const u8), (((&raw mut (*(timer_ptr)).timerName)) as *mut u8));
            return (0 as u32);
        } else {
            qdf_trace_msg((((55 as i32)) as u32), (((2 as i32)) as u32), ((b"Timer %s fails to activate\n\0".as_ptr()) as *const u8), (((&raw mut (*(timer_ptr)).timerName)) as *mut u8));
            return (((21 as i32)) as u32);
        }
    }
    0 as u32
}

// source line 141
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tx_timer_change(mut timer_ptr: *mut TX_TIMER_STRUCT, mut initScheduleTimeInTicks: u64, mut rescheduleTimeInTicks: u64) -> u32 {
    if (((((3735928559 as u32)) as u64)) != ((*(timer_ptr)).tmrSignature)) {
        {
            if (!((((*(timer_ptr)).tmrSignature) == ((0 as u64))))) {
            }
        }
        return (((21 as i32)) as u32);
    }
    if (((((19 as i32)) as u32)) == (qdf_mc_timer_get_current_state((((&raw mut (*(timer_ptr)).qdf_timer)) as *mut qdf_mc_timer_s)))) {
        (*(timer_ptr)).initScheduleTimeInMsecs = (((((10 as i32)) as u64)).wrapping_mul(initScheduleTimeInTicks));
        (*(timer_ptr)).rescheduleTimeInMsecs = (((((10 as i32)) as u64)).wrapping_mul(rescheduleTimeInTicks));
        return (0 as u32);
    } else {
        return (((21 as i32)) as u32);
    }
    0 as u32
}

// source line 179
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tx_timer_change_context(mut timer_ptr: *mut TX_TIMER_STRUCT, mut expiration_input: u32) -> u32 {
    if (((((3735928559 as u32)) as u64)) != ((*(timer_ptr)).tmrSignature)) {
        {
            if (!((((*(timer_ptr)).tmrSignature) == ((0 as u64))))) {
            }
        }
        return (((21 as i32)) as u32);
    }
    if (((((19 as i32)) as u32)) == (qdf_mc_timer_get_current_state((((&raw mut (*(timer_ptr)).qdf_timer)) as *mut qdf_mc_timer_s)))) {
        (*(timer_ptr)).expireInput = expiration_input;
        return (0 as u32);
    } else {
        return (((21 as i32)) as u32);
    }
    0 as u32
}

// source line 215
unsafe extern "C" fn tx_main_timer_func(mut functionContext: *mut core::ffi::c_void) {
    let mut timer_ptr: *mut TX_TIMER_STRUCT = ((functionContext) as *mut TX_TIMER_STRUCT);
    if (!(!(timer_ptr).is_null())) {
        {
            {
            }
        }
        return;
    }
    if (!(((*(timer_ptr)).pExpireFunc).is_some())) {
        {
            {
            }
        }
        return;
    }
    (((*(timer_ptr)).pExpireFunc).unwrap_unchecked())((*(timer_ptr)).mac, (*(timer_ptr)).expireInput);
    if (((0 as u64)) != ((*(timer_ptr)).rescheduleTimeInMsecs)) {
        let mut status: u32 = qdf_mc_timer_start((((&raw mut (*(timer_ptr)).qdf_timer)) as *mut qdf_mc_timer_s), (((*(timer_ptr)).rescheduleTimeInMsecs) as u32));
        (*(timer_ptr)).rescheduleTimeInMsecs = (0 as u64);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((55 as i32)) as u32), (((3 as i32)) as u32), ((b"Unable to reschedule timer %s; status=%d\0".as_ptr()) as *const u8), (((&raw mut (*(timer_ptr)).timerName)) as *mut u8), status);
        }
    }
}

// source line 322
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tx_timer_create_intern(mut pMacGlobal: *mut core::ffi::c_void, mut timer_ptr: *mut TX_TIMER_STRUCT, mut name_ptr: *mut u8, mut expiration_function: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32)>, mut expiration_input: u32, mut initScheduleTimeInTicks: u64, mut rescheduleTimeInTicks: u64, mut auto_activate: u64) -> u32 {
    let mut status: u32 = 0 as u32;
    if (((!(!(name_ptr).is_null()))) || ((!((expiration_function).is_some())))) {
        return (((21 as i32)) as u32);
    }
    if (!((initScheduleTimeInTicks) != 0)) {
        return (((22 as i32)) as u32);
    }
    if (!(!(timer_ptr).is_null())) {
        return (((21 as i32)) as u32);
    }
    (*(timer_ptr)).pExpireFunc = expiration_function;
    (*(timer_ptr)).expireInput = expiration_input;
    (*(timer_ptr)).initScheduleTimeInMsecs = (((((10 as i32)) as u64)).wrapping_mul(initScheduleTimeInTicks));
    (*(timer_ptr)).rescheduleTimeInMsecs = (((((10 as i32)) as u64)).wrapping_mul(rescheduleTimeInTicks));
    (*(timer_ptr)).mac = pMacGlobal;
    (*(timer_ptr)).tmrSignature = (((3735928559 as u32)) as u64);
    sized_strscpy((((&raw mut (*(timer_ptr)).timerName)) as *mut u8), ((name_ptr) as *const u8), (50 as u64));
    status = qdf_mc_timer_init((((&raw mut (*(timer_ptr)).qdf_timer)) as *mut qdf_mc_timer_s), (0 as u32), Some(tx_main_timer_func), ((timer_ptr) as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((55 as i32)) as u32), (((2 as i32)) as u32), ((b"Cannot create timer for %s\n\0".as_ptr()) as *const u8), (((&raw mut (*(timer_ptr)).timerName)) as *mut u8));
        return (((21 as i32)) as u32);
    }
    if (((0 as u64)) != (rescheduleTimeInTicks)) {
        qdf_trace_msg((((55 as i32)) as u32), (((4 as i32)) as u32), ((b"Creating periodic timer for %s\n\0".as_ptr()) as *const u8), (((&raw mut (*(timer_ptr)).timerName)) as *mut u8));
    }
    if (auto_activate) != 0 {
        tx_timer_activate(timer_ptr);
    }
    return (0 as u32);
}

// source line 397
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tx_timer_deactivate(mut timer_ptr: *mut TX_TIMER_STRUCT) -> u32 {
    let mut vStatus: u32 = 0 as u32;
    if (((((3735928559 as u32)) as u64)) != ((*(timer_ptr)).tmrSignature)) {
        return (((21 as i32)) as u32);
    }
    vStatus = qdf_mc_timer_stop((((&raw mut (*(timer_ptr)).qdf_timer)) as *mut qdf_mc_timer_s));
    if (((0 as u32)) != (vStatus)) {
        qdf_trace_msg((((55 as i32)) as u32), (((5 as i32)) as u32), ((b"Unable to stop timer %s; status =%d\n\0".as_ptr()) as *const u8), (((&raw mut (*(timer_ptr)).timerName)) as *mut u8), vStatus);
    }
    return (0 as u32);
}

// source line 417
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tx_timer_delete(mut timer_ptr: *mut TX_TIMER_STRUCT) -> u32 {
    if (((((3735928559 as u32)) as u64)) != ((*(timer_ptr)).tmrSignature)) {
        return (((21 as i32)) as u32);
    }
    qdf_mc_timer_destroy((((&raw mut (*(timer_ptr)).qdf_timer)) as *mut qdf_mc_timer_s));
    (*(timer_ptr)).tmrSignature = (0 as u64);
    return (0 as u32);
}

// source line 446
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tx_timer_running(mut timer_ptr: *mut TX_TIMER_STRUCT) -> bool {
    if (((((3735928559 as u32)) as u64)) != ((*(timer_ptr)).tmrSignature)) {
        return ((0 as i32)) != 0;
    }
    if (((((21 as i32)) as u32)) == (qdf_mc_timer_get_current_state((((&raw mut (*(timer_ptr)).qdf_timer)) as *mut qdf_mc_timer_s)))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

