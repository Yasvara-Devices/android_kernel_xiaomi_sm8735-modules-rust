// ===========================================================================
// LAYER 1: Module Core Logic — qdf_str
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/qdf/src/qdf_str.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_str_dup: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_str_dup ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_str_right_trim: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_str_right_trim ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_str_copy_all_before_char: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_str_copy_all_before_char ; .previous");

// source line 24
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_str_dup(mut dest: *mut *mut u8, mut src: *const u8) -> u32 {
    let mut size: u64 = 0 as u64;
    let mut dup: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    (*(dest)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    {
        if (!(!(src).is_null())) {
        }
    }
    if (!(!(src).is_null())) {
        return (((4 as i32)) as u32);
    }
    size = ((qdf_str_len(src)).wrapping_add((((1 as i32)) as u64)));
    dup = ((__qdf_mem_malloc(size, ((b"qdf_str_dup\0".as_ptr()) as *const u8), (((37 as i32)) as u32))) as *mut u8);
    if (!(!(dup).is_null())) {
        return (((2 as i32)) as u32);
    }
    qdf_mem_copy(((dup) as *mut core::ffi::c_void), ((src) as *const core::ffi::c_void), ((size) as u32));
    (*(dest)) = dup;
    return (0 as u32);
}

// source line 48
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_str_right_trim(mut str: *mut u8) {
    let mut end: *mut u8 = ((str).wrapping_offset((qdf_str_len(((str) as *const u8))) as isize)).wrapping_offset((((1 as i32)) as isize).wrapping_neg());
    '__kf_loop_1: while ((((end) >= (str))) && ((((qdf_is_space((*(end)))) as i32)) != 0)) {
        { let __old = end; let __nv = (__old).wrapping_offset(-1); end = __nv; __old };
    }
    (*(end).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
}

// source line 60
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_str_copy_all_before_char(mut str: *mut u8, mut str_len: u32, mut dst: *mut u8, mut dst_len: u32, mut c: u8) -> u32 {
    let mut len: u32 = (0 as u32);
    if (!(!(str).is_null())) {
        return len;
    }
    '__kf_loop_1: while ((((((((len) < (str_len))) && (((len) < (dst_len))))) && ((((((*(str))) as i32)) != ((0 as i32)))))) && ((((((*(str))) as i32)) != (((c) as i32))))) {
        (*({ let __old = dst; let __nv = (__old).wrapping_offset(1); dst = __nv; __old })) = (*({ let __old = str; let __nv = (__old).wrapping_offset(1); str = __nv; __old }));
        { let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old };
    }
    return len;
}

