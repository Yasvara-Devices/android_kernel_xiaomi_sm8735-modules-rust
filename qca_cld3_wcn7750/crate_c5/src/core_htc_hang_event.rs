// ===========================================================================
// LAYER 1: Module Core Logic — htc_hang_event
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/htc/htc_hang_event.c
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
    pub static mut htc_recovery_notifier: qdf_notif_block = unsafe { { let mut __init: qdf_notif_block = core::mem::zeroed();
__init.notif_block.notifier_call = Some(htc_recovery_notifier_call);
__init } };
}
use __globals::htc_recovery_notifier;

// source line 22
unsafe extern "C" fn htc_recovery_notifier_call(mut block: *mut notifier_block, mut state: u64, mut data: *mut core::ffi::c_void) -> i32 {
    htc_log_hang_credit_history(block, data);
    return (1 as i32);
}

// source line 35
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_hang_event_notifier_register(mut target: *mut _HTC_TARGET) -> u32 {
    (htc_recovery_notifier).priv_data = ((target) as *mut core::ffi::c_void);
    return qdf_hang_event_register_notifier((((&raw mut (htc_recovery_notifier))) as *mut qdf_notif_block));
}

// source line 41
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_hang_event_notifier_unregister() -> u32 {
    return qdf_hang_event_unregister_notifier((((&raw mut (htc_recovery_notifier))) as *mut qdf_notif_block));
}

