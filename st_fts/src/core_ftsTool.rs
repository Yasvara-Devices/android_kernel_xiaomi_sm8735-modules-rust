// ===========================================================================
// LAYER 1: Module Core Logic — ftsTool
// Source: qcom/opensource/touch-drivers/st/fts_lib/ftsTool.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 71
#[unsafe(no_mangle)]
pub unsafe extern "C" fn printHex(mut label: *mut u8, mut buff: *mut u8, mut count: i32, mut result: *mut u8) -> *mut u8 {
    let mut i: i32 = 0 as i32;
    let mut offset: i32 = 0 as i32;
    offset = ((strlen(((label) as *const u8))) as i32);
    sized_strscpy(result, ((label) as *const u8), ((((offset).wrapping_add((1 as i32)))) as u64));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (count))) { break '__kf_loop_1; }
            snprintf(((((result).wrapping_offset((offset) as isize))) as *mut u8), (((4 as i32)) as u64), ((b"%02X \0".as_ptr()) as *const u8), (((*(buff).wrapping_offset((i) as isize))) as i32));
            { let __old = offset; let __nv = __old.wrapping_add((3 as i32)); offset = __nv; __nv };
        }
    }
    return result;
}

// source line 90
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flushFIFO(mut info: *mut fts_ts_info) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut sett: u8 = (((1 as i32)) as u8);
    ret = writeSysCmd(info, (0 as u8), (((&raw mut (sett))) as *mut u8), (1 as i32));
    if ((ret) < ((0 as i32))) {
        logError((1 as i32), ((b"%s flushFIFO: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
        return ret;
    }
    logError((0 as i32), ((b"%s FIFO flushed!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    return (0 as i32);
}

// source line 116
#[unsafe(no_mangle)]
pub unsafe extern "C" fn u8ToU16n(mut src: *mut u8, mut src_length: i32, mut dst: *mut u16) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    if (({ let __a: i32 = src_length; let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) != ((0 as i32))) {
        return (((2147483654 as u32)) as i32);
    } else {
        j = (0 as i32);
        dst = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((((({ let __a: i32 = src_length; let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64)).wrapping_mul((2u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((((({ let __a: i32 = src_length; let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64)).wrapping_mul((2u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u16);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = __old.wrapping_add((2 as i32)); i = __nv; __nv }; }
                if !(((i) < (src_length))) { break '__kf_loop_1; }
                (*(dst).wrapping_offset((j) as isize)) = (((((((((((*(src).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))) as i32)) & ((255 as i32)))) << (((8 as i32)) as u32))).wrapping_add((((((*(src).wrapping_offset((i) as isize))) as i32)) & ((255 as i32)))))) as u16);
                { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
            }
        }
    }
    return { let __a: i32 = src_length; let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
}

// source line 142
#[unsafe(no_mangle)]
pub unsafe extern "C" fn u8ToU16(mut src: *mut u8, mut dst: *mut u16) -> i32 {
    (*(dst)) = (((((((((((*(src).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((255 as i32)))) << (((8 as i32)) as u32))).wrapping_add((((((*(src).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((255 as i32)))))) as u16);
    return (0 as i32);
}

// source line 154
#[unsafe(no_mangle)]
pub unsafe extern "C" fn u8ToU16_be(mut src: *mut u8, mut dst: *mut u16) -> i32 {
    (*(dst)) = (((((((((((*(src).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((255 as i32)))) << (((8 as i32)) as u32))).wrapping_add((((((*(src).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((255 as i32)))))) as u16);
    return (0 as i32);
}

// source line 168
#[unsafe(no_mangle)]
pub unsafe extern "C" fn u16ToU8n_be(mut src: *mut u16, mut src_length: i32, mut dst: *mut u8) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    dst = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((((((2 as i32)).wrapping_mul(src_length))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((((((2 as i32)).wrapping_mul(src_length))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    j = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (src_length))) { break '__kf_loop_1; }
            (*(dst).wrapping_offset((j) as isize)) = (((((((((((((*(src).wrapping_offset((i) as isize))) as i32)) & ((65280 as i32)))) as u8)) as i32)) >> (((8 as i32)) as u32))) as u8);
            (*(dst).wrapping_offset((((j).wrapping_add((1 as i32)))) as isize)) = (((((((*(src).wrapping_offset((i) as isize))) as i32)) & ((255 as i32)))) as u8);
            { let __old = j; let __nv = __old.wrapping_add((2 as i32)); j = __nv; __nv };
        }
    }
    return ((src_length).wrapping_mul((2 as i32)));
}

// source line 189
#[unsafe(no_mangle)]
pub unsafe extern "C" fn u16ToU8_be(mut src: u16, mut dst: *mut u8) -> i32 {
    (*(dst).wrapping_offset(((0 as i32)) as isize)) = ((((((((src) as i32)) & ((65280 as i32)))) >> (((8 as i32)) as u32))) as u8);
    (*(dst).wrapping_offset(((1 as i32)) as isize)) = ((((((src) as i32)) & ((255 as i32)))) as u8);
    return (0 as i32);
}

// source line 203
#[unsafe(no_mangle)]
pub unsafe extern "C" fn u16ToU8(mut src: u16, mut dst: *mut u8) -> i32 {
    (*(dst).wrapping_offset(((1 as i32)) as isize)) = ((((((((src) as i32)) & ((65280 as i32)))) >> (((8 as i32)) as u32))) as u8);
    (*(dst).wrapping_offset(((0 as i32)) as isize)) = ((((((src) as i32)) & ((255 as i32)))) as u8);
    return (0 as i32);
}

// source line 216
#[unsafe(no_mangle)]
pub unsafe extern "C" fn u8ToU32(mut src: *mut u8, mut dst: *mut u32) -> i32 {
    (*(dst)) = (((((((((((((((*(src).wrapping_offset(((3 as i32)) as isize))) as i32)) & ((255 as i32)))) << (((24 as i32)) as u32))).wrapping_add((((((((*(src).wrapping_offset(((2 as i32)) as isize))) as i32)) & ((255 as i32)))) << (((16 as i32)) as u32))))).wrapping_add((((((((*(src).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((255 as i32)))) << (((8 as i32)) as u32))))).wrapping_add((((((*(src).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((255 as i32)))))) as u32);
    return (0 as i32);
}

// source line 229
#[unsafe(no_mangle)]
pub unsafe extern "C" fn u8ToU32_be(mut src: *mut u8, mut dst: *mut u32) -> i32 {
    (*(dst)) = (((((((((((((((*(src).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((255 as i32)))) << (((24 as i32)) as u32))).wrapping_add((((((((*(src).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((255 as i32)))) << (((16 as i32)) as u32))))).wrapping_add((((((((*(src).wrapping_offset(((2 as i32)) as isize))) as i32)) & ((255 as i32)))) << (((8 as i32)) as u32))))).wrapping_add((((((*(src).wrapping_offset(((3 as i32)) as isize))) as i32)) & ((255 as i32)))))) as u32);
    return (0 as i32);
}

// source line 243
#[unsafe(no_mangle)]
pub unsafe extern "C" fn u32ToU8(mut src: u32, mut dst: *mut u8) -> i32 {
    (*(dst).wrapping_offset(((3 as i32)) as isize)) = ((((((src) & ((4278190080 as u32)))) >> (((24 as i32)) as u32))) as u8);
    (*(dst).wrapping_offset(((2 as i32)) as isize)) = ((((((src) & ((((16711680 as i32)) as u32)))) >> (((16 as i32)) as u32))) as u8);
    (*(dst).wrapping_offset(((1 as i32)) as isize)) = ((((((src) & ((((65280 as i32)) as u32)))) >> (((8 as i32)) as u32))) as u8);
    (*(dst).wrapping_offset(((0 as i32)) as isize)) = ((((src) & ((((255 as i32)) as u32)))) as u8);
    return (0 as i32);
}

// source line 258
#[unsafe(no_mangle)]
pub unsafe extern "C" fn u32ToU8_be(mut src: u32, mut dst: *mut u8) -> i32 {
    (*(dst).wrapping_offset(((0 as i32)) as isize)) = ((((((src) & ((4278190080 as u32)))) >> (((24 as i32)) as u32))) as u8);
    (*(dst).wrapping_offset(((1 as i32)) as isize)) = ((((((src) & ((((16711680 as i32)) as u32)))) >> (((16 as i32)) as u32))) as u8);
    (*(dst).wrapping_offset(((2 as i32)) as isize)) = ((((((src) & ((((65280 as i32)) as u32)))) >> (((8 as i32)) as u32))) as u8);
    (*(dst).wrapping_offset(((3 as i32)) as isize)) = ((((src) & ((((255 as i32)) as u32)))) as u8);
    return (0 as i32);
}

// source line 278
#[unsafe(no_mangle)]
pub unsafe extern "C" fn attempt_function(mut code: Option<unsafe extern "C" fn() -> i32>, mut wait_before_retry: u64, mut retry_count: i32) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut count: i32 = (0 as i32);
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            result = ((code).unwrap_unchecked())();
            { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
            msleep(((wait_before_retry) as u32));
        }
        if !(((((count) < (retry_count))) && (((result) < ((0 as i32)))))) { break '__kf_loop_1; }
    }
    if ((count) == (retry_count)) {
        return ((result) | ((((2147483655 as u32)) as i32)));
    } else {
        return result;
    }
    0 as i32
}

// source line 301
#[unsafe(no_mangle)]
pub unsafe extern "C" fn senseOn(mut info: *mut fts_ts_info) -> i32 {
    let mut ret: i32 = setScanMode(info, (0 as u8), (((255 as i32)) as u8));
    if ((ret) < ((0 as i32))) {
        logError((1 as i32), ((b"%s senseOn: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
        return ret;
    }
    logError((0 as i32), ((b"%s senseOn: SENSE ON\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    return (0 as i32);
}

// source line 319
#[unsafe(no_mangle)]
pub unsafe extern "C" fn senseOff(mut info: *mut fts_ts_info) -> i32 {
    let mut ret: i32 = setScanMode(info, (0 as u8), (0 as u8));
    if ((ret) < ((0 as i32))) {
        logError((1 as i32), ((b"%s senseOff: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
        return ret;
    }
    logError((0 as i32), ((b"%s senseOff: SENSE OFF\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    return (0 as i32);
}

// source line 341
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cleanUp(mut info: *mut fts_ts_info, mut enableTouch: i32) -> i32 {
    let mut res: i32 = 0 as i32;
    logError((0 as i32), ((b"%s cleanUp: system reset...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    res = fts_system_reset(info);
    if ((res) < ((0 as i32))) {
        return res;
    }
    if (enableTouch) != 0 {
        logError((0 as i32), ((b"%s cleanUp: enabling touches...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        res = senseOn(info);
        if ((res) < ((0 as i32))) {
            return res;
        }
        logError((0 as i32), ((b"%s cleanUp: enabling interrupts...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        res = fts_enableInterrupt(info);
        if ((res) < ((0 as i32))) {
            return res;
        }
    }
    return (0 as i32);
}

// source line 373
#[unsafe(no_mangle)]
pub unsafe extern "C" fn array1dTo2d_short(mut data: *mut i16, mut size: i32, mut columns: i32) -> *mut *mut i16 {
    let mut i: i32 = 0 as i32;
    let mut matrix: *mut *mut i16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut i16);
    if ((size) == ((0 as i32))) {
        matrix = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((8 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((8 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut *mut i16);
        (*(matrix).wrapping_offset(((0 as i32)) as isize)) = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((0 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((0 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut i16);
    } else {
        matrix = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((((({ let __a: i32 = size; let __b: i32 = columns; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64)).wrapping_mul((8u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((((({ let __a: i32 = size; let __b: i32 = columns; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64)).wrapping_mul((8u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut *mut i16);
        if ((matrix) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut i16))) {
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ({ let __a: i32 = size; let __b: i32 = columns; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }))) { break '__kf_loop_1; }
                    (*(matrix).wrapping_offset((i) as isize)) = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((((columns) as u64)).wrapping_mul((2u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((((columns) as u64)).wrapping_mul((2u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut i16);
                }
            }
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (size))) { break '__kf_loop_2; }
                    (*((*(matrix).wrapping_offset(({ let __a: i32 = i; let __b: i32 = columns; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = columns; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize)) = (*(data).wrapping_offset((i) as isize));
                }
            }
        }
    }
    return matrix;
}

// source line 410
#[unsafe(no_mangle)]
pub unsafe extern "C" fn array1dTo2d_u16(mut data: *mut u16, mut size: i32, mut columns: i32) -> *mut *mut u16 {
    let mut i: i32 = 0 as i32;
    let mut matrix: *mut *mut u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut u16);
    if ((size) == ((0 as i32))) {
        matrix = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((8 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((8 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut *mut u16);
        (*(matrix).wrapping_offset(((0 as i32)) as isize)) = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((0 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((0 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u16);
    } else {
        matrix = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((((({ let __a: i32 = size; let __b: i32 = columns; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64)).wrapping_mul((8u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((((({ let __a: i32 = size; let __b: i32 = columns; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64)).wrapping_mul((8u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut *mut u16);
        if ((matrix) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut u16))) {
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ({ let __a: i32 = size; let __b: i32 = columns; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }))) { break '__kf_loop_1; }
                    (*(matrix).wrapping_offset((i) as isize)) = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((((columns) as u64)).wrapping_mul((2u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((((columns) as u64)).wrapping_mul((2u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u16);
                }
            }
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (size))) { break '__kf_loop_2; }
                    (*((*(matrix).wrapping_offset(({ let __a: i32 = i; let __b: i32 = columns; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = columns; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize)) = (*(data).wrapping_offset((i) as isize));
                }
            }
        }
    }
    return matrix;
}

// source line 449
#[unsafe(no_mangle)]
pub unsafe extern "C" fn array1dTo2d_u8(mut data: *mut u8, mut size: i32, mut columns: i32) -> *mut *mut u8 {
    let mut i: i32 = 0 as i32;
    let mut matrix: *mut *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut u8);
    if ((size) == ((0 as i32))) {
        matrix = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((8 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((8 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut *mut u8);
        (*(matrix).wrapping_offset(((0 as i32)) as isize)) = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((0 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((0 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    } else {
        matrix = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((((({ let __a: i32 = size; let __b: i32 = columns; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64)).wrapping_mul((8u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((((({ let __a: i32 = size; let __b: i32 = columns; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64)).wrapping_mul((8u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut *mut u8);
        if ((matrix) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut u8))) {
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ({ let __a: i32 = size; let __b: i32 = columns; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }))) { break '__kf_loop_1; }
                    (*(matrix).wrapping_offset((i) as isize)) = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((columns) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((columns) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
                }
            }
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (size))) { break '__kf_loop_2; }
                    (*((*(matrix).wrapping_offset(({ let __a: i32 = i; let __b: i32 = columns; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = columns; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize)) = (*(data).wrapping_offset((i) as isize));
                }
            }
        }
    }
    return matrix;
}

// source line 490
#[unsafe(no_mangle)]
pub unsafe extern "C" fn array1dTo2d_i8(mut data: *mut i8, mut size: i32, mut columns: i32) -> *mut *mut i8 {
    let mut i: i32 = 0 as i32;
    let mut matrix: *mut *mut i8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut i8);
    if ((size) == ((0 as i32))) {
        matrix = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((8 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((8 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut *mut i8);
        (*(matrix).wrapping_offset(((0 as i32)) as isize)) = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((0 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((0 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut i8);
    } else {
        matrix = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((((({ let __a: i32 = size; let __b: i32 = columns; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64)).wrapping_mul((8u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((((({ let __a: i32 = size; let __b: i32 = columns; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64)).wrapping_mul((8u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut *mut i8);
        if ((matrix) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut i8))) {
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ({ let __a: i32 = size; let __b: i32 = columns; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }))) { break '__kf_loop_1; }
                    (*(matrix).wrapping_offset((i) as isize)) = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((columns) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((columns) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut i8);
                }
            }
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (size))) { break '__kf_loop_2; }
                    (*((*(matrix).wrapping_offset(({ let __a: i32 = i; let __b: i32 = columns; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = i; let __b: i32 = columns; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize)) = (*(data).wrapping_offset((i) as isize));
                }
            }
        }
    }
    return matrix;
}

// source line 525
#[unsafe(no_mangle)]
pub unsafe extern "C" fn print_frame_short(mut label: *mut u8, mut matrix: *mut *mut i16, mut row: i32, mut column: i32) {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    logError((0 as i32), ((b"%s %s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), label);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (row))) { break '__kf_loop_1; }
            logError((0 as i32), ((b"%s \0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (column))) { break '__kf_loop_2; }
                    { {
}
_printk(((b"%d \0".as_ptr()) as *const u8), (((*((*(matrix).wrapping_offset((i) as isize))).wrapping_offset((j) as isize))) as i32)) };
                }
            }
            logError((0 as i32), ((b"\n\0".as_ptr()) as *const u8));
            kfree((((*(matrix).wrapping_offset((i) as isize))) as *const core::ffi::c_void));
        }
    }
    kfree(((matrix) as *const core::ffi::c_void));
}

// source line 548
#[unsafe(no_mangle)]
pub unsafe extern "C" fn print_frame_u16(mut label: *mut u8, mut matrix: *mut *mut u16, mut row: i32, mut column: i32) {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    logError((0 as i32), ((b"%s %s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), label);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (row))) { break '__kf_loop_1; }
            logError((0 as i32), ((b"%s \0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (column))) { break '__kf_loop_2; }
                    { {
}
_printk(((b"%d \0".as_ptr()) as *const u8), (((*((*(matrix).wrapping_offset((i) as isize))).wrapping_offset((j) as isize))) as i32)) };
                }
            }
            logError((0 as i32), ((b"\n\0".as_ptr()) as *const u8));
            kfree((((*(matrix).wrapping_offset((i) as isize))) as *const core::ffi::c_void));
        }
    }
    kfree(((matrix) as *const core::ffi::c_void));
}

// source line 571
#[unsafe(no_mangle)]
pub unsafe extern "C" fn print_frame_u8(mut label: *mut u8, mut matrix: *mut *mut u8, mut row: i32, mut column: i32) {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    logError((0 as i32), ((b"%s %s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), label);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (row))) { break '__kf_loop_1; }
            logError((0 as i32), ((b"%s \0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (column))) { break '__kf_loop_2; }
                    { {
}
_printk(((b"%d \0".as_ptr()) as *const u8), (((*((*(matrix).wrapping_offset((i) as isize))).wrapping_offset((j) as isize))) as i32)) };
                }
            }
            logError((0 as i32), ((b"\n\0".as_ptr()) as *const u8));
            kfree((((*(matrix).wrapping_offset((i) as isize))) as *const core::ffi::c_void));
        }
    }
    kfree(((matrix) as *const core::ffi::c_void));
}

// source line 594
#[unsafe(no_mangle)]
pub unsafe extern "C" fn print_frame_i8(mut label: *mut u8, mut matrix: *mut *mut i8, mut row: i32, mut column: i32) {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    logError((0 as i32), ((b"%s %s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), label);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (row))) { break '__kf_loop_1; }
            logError((0 as i32), ((b"%s \0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (column))) { break '__kf_loop_2; }
                    { {
}
_printk(((b"%d \0".as_ptr()) as *const u8), (((*((*(matrix).wrapping_offset((i) as isize))).wrapping_offset((j) as isize))) as i32)) };
                }
            }
            logError((0 as i32), ((b"\n\0".as_ptr()) as *const u8));
            kfree((((*(matrix).wrapping_offset((i) as isize))) as *const core::ffi::c_void));
        }
    }
    kfree(((matrix) as *const core::ffi::c_void));
}

// source line 617
#[unsafe(no_mangle)]
pub unsafe extern "C" fn print_frame_u32(mut label: *mut u8, mut matrix: *mut *mut u32, mut row: i32, mut column: i32) {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    logError((0 as i32), ((b"%s %s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), label);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (row))) { break '__kf_loop_1; }
            logError((0 as i32), ((b"%s \0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (column))) { break '__kf_loop_2; }
                    { {
}
_printk(((b"%d \0".as_ptr()) as *const u8), (*((*(matrix).wrapping_offset((i) as isize))).wrapping_offset((j) as isize))) };
                }
            }
            logError((0 as i32), ((b"\n\0".as_ptr()) as *const u8));
            kfree((((*(matrix).wrapping_offset((i) as isize))) as *const core::ffi::c_void));
        }
    }
    kfree(((matrix) as *const core::ffi::c_void));
}

// source line 640
#[unsafe(no_mangle)]
pub unsafe extern "C" fn print_frame_int(mut label: *mut u8, mut matrix: *mut *mut i32, mut row: i32, mut column: i32) {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    logError((0 as i32), ((b"%s %s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), label);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (row))) { break '__kf_loop_1; }
            logError((0 as i32), ((b"%s \0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (column))) { break '__kf_loop_2; }
                    { {
}
_printk(((b"%d \0".as_ptr()) as *const u8), (*((*(matrix).wrapping_offset((i) as isize))).wrapping_offset((j) as isize))) };
                }
            }
            logError((0 as i32), ((b"\n\0".as_ptr()) as *const u8));
            kfree((((*(matrix).wrapping_offset((i) as isize))) as *const core::ffi::c_void));
        }
    }
    kfree(((matrix) as *const core::ffi::c_void));
}

// source line 663
#[unsafe(no_mangle)]
pub unsafe extern "C" fn u8ToU64_be(mut src: *mut u8, mut dest: *mut u64, mut size: i32) -> i32 {
    let mut i: i32 = (0 as i32);
    if ((((size) as u64)) > ((8u64))) {
        return (((2147483654 as u32)) as i32);
    } else {
        (*(dest)) = (0 as u64);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (size))) { break '__kf_loop_1; }
                { let __lp = (dest) as *mut u64; let __old = *__lp; let __nv = (__old | ((((((*(src).wrapping_offset((i) as isize))) as u64)) << ((((((((size).wrapping_sub((1 as i32)))).wrapping_sub(i))).wrapping_mul((8 as i32)))) as u32)))); *__lp = __nv; __nv };
            }
        }
        return (0 as i32);
    }
    0 as i32
}

// source line 688
#[unsafe(no_mangle)]
pub unsafe extern "C" fn u64ToU8_be(mut src: u64, mut dest: *mut u8, mut size: i32) -> i32 {
    let mut i: i32 = (0 as i32);
    if ((((size) as u64)) > ((8u64))) {
        return (((2147483654 as u32)) as i32);
    } else {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (size))) { break '__kf_loop_1; }
                (*(dest).wrapping_offset((i) as isize)) = ((((((src) >> ((((((((size).wrapping_sub((1 as i32)))).wrapping_sub(i))).wrapping_mul((8 as i32)))) as u32))) & ((((255 as i32)) as u64)))) as u8);
            }
        }
    }
    return (0 as i32);
}

// source line 714
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fromIDtoMask(mut id: u8, mut mask: *mut u8, mut size: i32) -> i32 {
    if (({ let __a: i32 = ((id) as i32); let __b: i32 = (8 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) < (size)) {
        logError((0 as i32), ((b"%s %s: ID = %d Index = %d Position = %d !\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fromIDtoMask\0".as_ptr()) as *const u8), ((id) as i32), { let __a: i32 = ((id) as i32); let __b: i32 = (8 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, { let __a: i32 = ((id) as i32); let __b: i32 = (8 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b });
        { let __lp = (((mask).wrapping_offset(({ let __a: i32 = ((id) as i32); let __b: i32 = (8 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << (({ let __a: i32 = ((id) as i32); let __b: i32 = (8 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u32))) as u8))); *__lp = __nv; __nv };
        return (0 as i32);
    } else {
        logError((1 as i32), ((b"%s %s: Bitmask too small! Impossible contain ID = %d %d>=%d! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fromIDtoMask\0".as_ptr()) as *const u8), ((id) as i32), { let __a: i32 = ((id) as i32); let __b: i32 = (8 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, size, (((2147483654 as u32)) as i32));
        return (((2147483654 as u32)) as i32);
    }
    0 as i32
}

