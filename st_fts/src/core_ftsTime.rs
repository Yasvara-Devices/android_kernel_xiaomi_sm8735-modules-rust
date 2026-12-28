// ===========================================================================
// LAYER 1: Module Core Logic — ftsTime
// Source: qcom/opensource/touch-drivers/st/fts_lib/ftsTime.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 53
#[unsafe(no_mangle)]
pub unsafe extern "C" fn startStopWatch(mut w: *mut StopWatch) {
    (*(w)).start = ns_to_timespec64(ktime_get());
}

// source line 62
#[unsafe(no_mangle)]
pub unsafe extern "C" fn stopStopWatch(mut w: *mut StopWatch) {
    (*(w)).end = ns_to_timespec64(ktime_get());
}

// source line 74
#[unsafe(no_mangle)]
pub unsafe extern "C" fn elapsedMillisecond(mut w: *mut StopWatch) -> i32 {
    let mut result: i32 = ((((((((((*(w)).end).tv_sec).wrapping_sub(((*(w)).start).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_add({ let __a: i64 = ((((*(w)).end).tv_nsec).wrapping_sub(((*(w)).start).tv_nsec)); let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }))) as i32);
    return result;
}

// source line 91
#[unsafe(no_mangle)]
pub unsafe extern "C" fn elapsedNanosecond(mut w: *mut StopWatch) -> i32 {
    let mut result: i32 = ((((((((((*(w)).end).tv_sec).wrapping_sub(((*(w)).start).tv_sec))).wrapping_mul((((1000000000 as i32)) as i64)))).wrapping_add(((((*(w)).end).tv_nsec).wrapping_sub(((*(w)).start).tv_nsec))))) as i32);
    return result;
}

