// ===========================================================================
// LAYER 1: Module Core Logic — audio_ssr
// Source: qcom/opensource/audio-kernel/dsp/audio_ssr.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_audio_ssr_register: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad audio_ssr_register ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_audio_ssr_deregister: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad audio_ssr_deregister ; .previous");

// source line 21
#[unsafe(no_mangle)]
pub unsafe extern "C" fn audio_ssr_register(mut domain_name: *const u8, mut nb: *mut notifier_block) -> *mut core::ffi::c_void {
    if ((domain_name) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const u8))) {
        { {
}
_printk(((b"\x013%s: Invalid domain name\n\0".as_ptr()) as *const u8), ((b"audio_ssr_register\0".as_ptr()) as *const u8)) };
        return __kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64);
    }
    return qcom_register_ssr_notifier(domain_name, nb);
}

// source line 41
#[unsafe(no_mangle)]
pub unsafe extern "C" fn audio_ssr_deregister(mut handle: *mut core::ffi::c_void, mut nb: *mut notifier_block) -> i32 {
    return qcom_unregister_ssr_notifier(handle, nb);
}

