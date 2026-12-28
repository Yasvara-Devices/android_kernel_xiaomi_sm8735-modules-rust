// ===========================================================================
// LAYER 1: Module Core Logic — qdf_file
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/qdf/linux/src/qdf_file.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_file_read: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_file_read ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_file_buf_free: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_file_buf_free ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_file_read_bytes: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_file_read_bytes ; .previous");

// source line 30
#[inline(always)]
unsafe extern "C" fn qdf_firmware_request_nowarn(mut fw: *mut *const firmware, mut name: *const u8, mut device: *mut device) -> i32 {
    return firmware_request_nowarn(fw, name, device);
}

// source line 47
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_file_read(mut path: *const u8, mut out_buf: *mut *mut u8) -> u32 {
    let mut errno: i32 = 0 as i32;
    let mut fw: *const firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    (*(out_buf)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    errno = qdf_firmware_request_nowarn((((&raw mut (fw))) as *mut *const firmware), path, (core::ptr::null_mut::<core::ffi::c_void>() as *mut device));
    if (errno) != 0 {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to read file %s\0".as_ptr()) as *const u8), ((b"qdf_file_read\0".as_ptr()) as *const u8), path);
        return (((16 as i32)) as u32);
    }
    buf = ((__qdf_mem_malloc((((*(fw)).size).wrapping_add((((1 as i32)) as u64))), ((b"qdf_file_read\0".as_ptr()) as *const u8), (((62 as i32)) as u32))) as *mut u8);
    if (!(!(buf).is_null())) {
        release_firmware(fw);
        return (((2 as i32)) as u32);
    }
    qdf_mem_copy(((buf) as *mut core::ffi::c_void), (((*(fw)).data) as *const core::ffi::c_void), (((*(fw)).size) as u32));
    release_firmware(fw);
    (*(out_buf)) = buf;
    return (0 as u32);
}

// source line 76
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_file_buf_free(mut file_buf: *mut u8) {
    {
        if (!(!(file_buf).is_null())) {
        }
    }
    if (!(!(file_buf).is_null())) {
        return;
    }
    __qdf_mem_free(((file_buf) as *mut core::ffi::c_void));
}

// source line 126
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_file_read_bytes(mut path: *const u8, mut out_buf: *mut *mut u8, mut out_buff_size: *mut u32) -> u32 {
    let mut errno: i32 = 0 as i32;
    let mut fw: *const firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    (*(out_buf)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    errno = qdf_firmware_request_nowarn((((&raw mut (fw))) as *mut *const firmware), path, (core::ptr::null_mut::<core::ffi::c_void>() as *mut device));
    if (errno) != 0 {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to read file %s\0".as_ptr()) as *const u8), ((b"qdf_file_read_bytes\0".as_ptr()) as *const u8), path);
        return (((16 as i32)) as u32);
    }
    buf = ((__qdf_mem_malloc((*(fw)).size, ((b"qdf_file_read_bytes\0".as_ptr()) as *const u8), (((141 as i32)) as u32))) as *mut u8);
    if (!(!(buf).is_null())) {
        release_firmware(fw);
        return (((2 as i32)) as u32);
    }
    qdf_mem_copy(((buf) as *mut core::ffi::c_void), (((*(fw)).data) as *const core::ffi::c_void), (((*(fw)).size) as u32));
    (*(out_buff_size)) = (((*(fw)).size) as u32);
    (*(out_buf)) = buf;
    release_firmware(fw);
    return (0 as u32);
}

