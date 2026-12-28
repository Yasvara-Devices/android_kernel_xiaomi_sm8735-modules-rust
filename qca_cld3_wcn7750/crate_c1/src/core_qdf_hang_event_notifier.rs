// ===========================================================================
// LAYER 1: Module Core Logic — qdf_hang_event_notifier
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/qdf/src/qdf_hang_event_notifier.c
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
    pub static mut qdf_hang_event_notif_head: atomic_notifier_head = unsafe { { let mut __init: atomic_notifier_head = core::mem::zeroed();
__init.lock.rlock.raw_lock.val.counter = (0 as i32);
__init.head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut notifier_block);
__init } };
}
use __globals::qdf_hang_event_notif_head;

// source line 28
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_hang_event_register_notifier(mut nb: *mut qdf_notif_block) -> u32 {
    return qdf_register_atomic_notifier_chain((((&raw mut (qdf_hang_event_notif_head))) as *mut atomic_notifier_head), nb);
}

// source line 34
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_hang_event_unregister_notifier(mut nb: *mut qdf_notif_block) -> u32 {
    return qdf_unregister_atomic_notifier_chain((((&raw mut (qdf_hang_event_notif_head))) as *mut atomic_notifier_head), nb);
}

// source line 40
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_hang_event_notifier_call(mut v: u64, mut data: *mut core::ffi::c_void) -> u32 {
    return qdf_atomic_notfier_call((((&raw mut (qdf_hang_event_notif_head))) as *mut atomic_notifier_head), v, data);
}

