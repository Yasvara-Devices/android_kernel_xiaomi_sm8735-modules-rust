// ===========================================================================
// LAYER 1: Module Core Logic — msm_audio_event_notify
// Source: qcom/opensource/audio-kernel/dsp/msm-audio-event-notify.c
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
    pub static mut msm_aud_evt_notifier_list: atomic_notifier_head = unsafe { { let mut __init: atomic_notifier_head = core::mem::zeroed();
__init.lock.rlock.raw_lock.val.counter = (0 as i32);
__init.head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut notifier_block);
__init } };
    pub static mut msm_aud_evt_blocking_notifier_list: blocking_notifier_head = unsafe { { let mut __init: blocking_notifier_head = core::mem::zeroed();
__init.rwsem.count.counter = (0 as i64);
__init.rwsem.owner.counter = (0 as i64);
__init.rwsem.osq.tail.counter = (0 as i32);
__init.rwsem.wait_lock.raw_lock.val.counter = (0 as i32);
__init.rwsem.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rwsem_waiter);
__init.head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut notifier_block);
__init } };
}
use __globals::msm_aud_evt_notifier_list;
use __globals::msm_aud_evt_blocking_notifier_list;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_aud_evt_register_client: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_aud_evt_register_client ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_aud_evt_unregister_client: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_aud_evt_unregister_client ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_aud_evt_notifier_call_chain: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_aud_evt_notifier_call_chain ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_aud_evt_blocking_register_client: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_aud_evt_blocking_register_client ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_aud_evt_blocking_unregister_client: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_aud_evt_blocking_unregister_client ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_aud_evt_blocking_notifier_call_chain: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_aud_evt_blocking_notifier_call_chain ; .previous");

// source line 15
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_aud_evt_register_client(mut nb: *mut notifier_block) -> i32 {
    return atomic_notifier_chain_register((((&raw mut (msm_aud_evt_notifier_list))) as *mut atomic_notifier_head), nb);
}

// source line 25
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_aud_evt_unregister_client(mut nb: *mut notifier_block) -> i32 {
    return atomic_notifier_chain_unregister((((&raw mut (msm_aud_evt_notifier_list))) as *mut atomic_notifier_head), nb);
}

// source line 35
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_aud_evt_notifier_call_chain(mut val: u64, mut v: *mut core::ffi::c_void) -> i32 {
    return atomic_notifier_call_chain((((&raw mut (msm_aud_evt_notifier_list))) as *mut atomic_notifier_head), val, v);
}

// source line 45
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_aud_evt_blocking_register_client(mut nb: *mut notifier_block) -> i32 {
    return blocking_notifier_chain_register((((&raw mut (msm_aud_evt_blocking_notifier_list))) as *mut blocking_notifier_head), nb);
}

// source line 56
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_aud_evt_blocking_unregister_client(mut nb: *mut notifier_block) -> i32 {
    return blocking_notifier_chain_unregister((((&raw mut (msm_aud_evt_blocking_notifier_list))) as *mut blocking_notifier_head), nb);
}

// source line 69
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_aud_evt_blocking_notifier_call_chain(mut val: u64, mut v: *mut core::ffi::c_void) -> i32 {
    return blocking_notifier_call_chain((((&raw mut (msm_aud_evt_blocking_notifier_list))) as *mut blocking_notifier_head), val, v);
}

