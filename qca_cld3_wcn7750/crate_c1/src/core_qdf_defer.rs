// ===========================================================================
// LAYER 1: Module Core Logic — qdf_defer
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/qdf/linux/src/qdf_defer.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_defer_func: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_defer_func ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_bh_func: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_bh_func ; .previous");

// source line 33
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_defer_func(mut work: *mut work_struct) {
    let mut ctx: *mut __qdf_work_t = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut __qdf_work_t) };
    if (!(((*(ctx)).r#fn).is_some())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"No callback registered !!\0".as_ptr()) as *const u8));
        return;
    }
    (((*(ctx)).r#fn).unwrap_unchecked())((*(ctx)).arg);
}

// source line 46
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_bh_func(mut arg: u64) {
    let mut ctx: *mut __qdf_bh_t = ((arg) as *mut __qdf_bh_t);
    if (!(((*(ctx)).r#fn).is_some())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"No callback registered !!\0".as_ptr()) as *const u8));
        return;
    }
    (((*(ctx)).r#fn).unwrap_unchecked())((*(ctx)).arg);
}

