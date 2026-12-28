// ===========================================================================
// LAYER 1: Module Core Logic — digital_cdc_rsc_mgr
// Source: qcom/opensource/audio-kernel/dsp/digital-cdc-rsc-mgr.c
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
    #[unsafe(no_mangle)]
    pub static mut hw_vote_lock: mutex = unsafe { core::mem::zeroed() };
    pub static mut is_init_done: bool = false;
}
pub use __globals::hw_vote_lock;
use __globals::is_init_done;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_digital_cdc_rsc_mgr_hw_vote_enable: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad digital_cdc_rsc_mgr_hw_vote_enable ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_digital_cdc_rsc_mgr_hw_vote_disable: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad digital_cdc_rsc_mgr_hw_vote_disable ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_digital_cdc_rsc_mgr_hw_vote_reset: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad digital_cdc_rsc_mgr_hw_vote_reset ; .previous");

// source line 24
#[unsafe(no_mangle)]
pub unsafe extern "C" fn digital_cdc_rsc_mgr_hw_vote_enable(mut vote_handle: *mut clk, mut dev: *mut device) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((!(is_init_done))) || (((vote_handle) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"digital_cdc_rsc_mgr_hw_vote_enable\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: init failed or vote handle NULL\n\0".as_ptr()) as *const u8), ((b"digital_cdc_rsc_mgr_hw_vote_enable\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (hw_vote_lock))) as *mut mutex));
    ret = clk_prepare_enable(vote_handle);
    mutex_unlock((((&raw mut (hw_vote_lock))) as *mut mutex));
    {  };
    return ret;
}

// source line 50
#[unsafe(no_mangle)]
pub unsafe extern "C" fn digital_cdc_rsc_mgr_hw_vote_disable(mut vote_handle: *mut clk, mut dev: *mut device) {
    if (((!(is_init_done))) || (((vote_handle) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"digital_cdc_rsc_mgr_hw_vote_disable\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: init failed or vote handle NULL\n\0".as_ptr()) as *const u8), ((b"digital_cdc_rsc_mgr_hw_vote_disable\0".as_ptr()) as *const u8)) };
}
 };
        return;
    }
    mutex_lock((((&raw mut (hw_vote_lock))) as *mut mutex));
    clk_disable_unprepare(vote_handle);
    mutex_unlock((((&raw mut (hw_vote_lock))) as *mut mutex));
    {  };
}

// source line 69
#[unsafe(no_mangle)]
pub unsafe extern "C" fn digital_cdc_rsc_mgr_hw_vote_reset(mut vote_handle: *mut clk) {
    let mut count: i32 = (0 as i32);
    if (((!(is_init_done))) || (((vote_handle) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"digital_cdc_rsc_mgr_hw_vote_reset\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: init failed or vote handle NULL\n\0".as_ptr()) as *const u8), ((b"digital_cdc_rsc_mgr_hw_vote_reset\0".as_ptr()) as *const u8)) };
}
 };
        return;
    }
    mutex_lock((((&raw mut (hw_vote_lock))) as *mut mutex));
    '__kf_loop_1: while __clk_is_enabled(vote_handle) {
        clk_disable_unprepare(vote_handle);
        { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
    }
    (0 as i32);
    '__kf_loop_2: while ({ let __old = count; let __nv = (__old).wrapping_sub(1); count = __nv; __old }) != 0 {
        clk_prepare_enable(vote_handle);
    }
    mutex_unlock((((&raw mut (hw_vote_lock))) as *mut mutex));
}

// source line 92
#[unsafe(no_mangle)]
pub unsafe extern "C" fn digital_cdc_rsc_mgr_init() {
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (hw_vote_lock))) as *mut mutex), ((b"&hw_vote_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    is_init_done = ((1 as i32)) != 0;
}

// source line 98
#[unsafe(no_mangle)]
pub unsafe extern "C" fn digital_cdc_rsc_mgr_exit() {
    mutex_destroy((((&raw mut (hw_vote_lock))) as *mut mutex));
    is_init_done = ((0 as i32)) != 0;
}

