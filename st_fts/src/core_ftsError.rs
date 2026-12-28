// ===========================================================================
// LAYER 1: Module Core Logic — ftsError
// Source: qcom/opensource/touch-drivers/st/fts_lib/ftsError.c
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
    pub static mut errors: ErrorList = unsafe { core::mem::zeroed() };
}
use __globals::errors;

// source line 55
#[unsafe(no_mangle)]
pub unsafe extern "C" fn logError(mut force: i32, mut msg: *const u8, mut __kforge_va: ...) {
    if ((((force) == ((1 as i32)))) || (((1 as i32)) != 0)) {
        let mut args: __va_list = core::mem::zeroed::<__va_list>();
        { let __dst = ((&raw mut (args))) as *mut u8; let __sz = core::mem::size_of::<__va_list>(); if core::mem::size_of_val(&__kforge_va) == __sz { core::ptr::copy_nonoverlapping((&raw const __kforge_va) as *const u8, __dst, __sz); } else { let __src = *((&raw const __kforge_va) as *const *const u8); core::ptr::copy_nonoverlapping(__src, __dst, __sz); } };
        vprintk(msg, args);
        ();
    }
}

// source line 74
#[unsafe(no_mangle)]
pub unsafe extern "C" fn isI2cError(mut error: i32) -> i32 {
    if ((((((error) & ((255 as i32)))) >= ((2 as i32)))) && (((((error) & ((255 as i32)))) <= ((5 as i32))))) {
        return (1 as i32);
    } else {
        return (0 as i32);
    }
    0 as i32
}

// source line 93
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dumpErrorInfo(mut info: *mut fts_ts_info, mut outBuf: *mut u8, mut size: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut data: [u8; 128] = { let mut __init: [u8; 128] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut sign: u32 = (0 as u32);
    logError((0 as i32), ((b"%s %s: Starting dump of error info...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"dumpErrorInfo\0".as_ptr()) as *const u8));
    ret = fts_writeReadU8UX(info, (((167 as i32)) as u8), (((2 as i32)) as u32), (((61312 as i32)) as u64), (((&raw mut (data))) as *mut u8), (128 as i32), (1 as i32));
    if ((ret) < ((0 as i32))) {
        logError((1 as i32), ((b"%s %s: reading data ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"dumpErrorInfo\0".as_ptr()) as *const u8), ret);
        return ret;
    } else {
        if ((outBuf) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
            sign = (((if ((size) > ((128 as i32))) { (128 as i32) } else { size })) as u32);
            memcpy(((outBuf) as *mut core::ffi::c_void), (((((&raw mut (data))) as *mut u8)) as *const core::ffi::c_void), ((sign) as u64));
            logError((0 as i32), ((b"%s %s: error info copied in the buffer!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"dumpErrorInfo\0".as_ptr()) as *const u8));
        }
        logError((1 as i32), ((b"%s %s: Error Info =\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"dumpErrorInfo\0".as_ptr()) as *const u8));
        u8ToU32((((&raw mut (data))) as *mut u8), (((&raw mut (sign))) as *mut u32));
        if ((sign) != ((4199548335 as u32))) {
            logError((1 as i32), ((b"%s %s: Wrong Error Signature! Data may be invalid!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"dumpErrorInfo\0".as_ptr()) as *const u8));
        } else {
            logError((1 as i32), ((b"%s %s: Error Signature OK! Data are valid!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"dumpErrorInfo\0".as_ptr()) as *const u8));
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((128 as i32)))) { break '__kf_loop_1; }
                if (({ let __a: i32 = i; let __b: i32 = (4 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as i32))) {
                    logError((1 as i32), ((b"\x013\n%s %s: %d) \0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"dumpErrorInfo\0".as_ptr()) as *const u8), { let __a: i32 = i; let __b: i32 = (4 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b });
                }
                logError((1 as i32), ((b"%02X \0".as_ptr()) as *const u8), (((*((((&raw mut (data))) as *mut u8)).wrapping_offset((i) as isize))) as i32));
            }
        }
        logError((1 as i32), ((b"\n\0".as_ptr()) as *const u8));
        logError((0 as i32), ((b"%s %s: dump of error info FINISHED!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"dumpErrorInfo\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    0 as i32
}

// source line 155
#[unsafe(no_mangle)]
pub unsafe extern "C" fn errorHandler(mut info: *mut fts_ts_info, mut event: *mut u8, mut size: i32) -> i32 {
    let mut res: i32 = (0 as i32);
    if ((((((((info) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut fts_ts_info)))) && (((event) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)))))) && (((size) > ((1 as i32)))))) && ((((((*(event).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((243 as i32))))) {
        logError((1 as i32), ((b"%s errorHandler: Starting handling...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        addErrorIntoList(event, size);
        match (((((*(event).wrapping_offset(((1 as i32)) as isize))) as i32)) as i128) {
            240 => '__kf_sw_1: {
                res = fts_chip_powercycle(info);
                if ((res) < ((0 as i32))) {
                    logError((1 as i32), ((b"%s errorHandler: Error performing powercycle ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), res);
                }
                res = fts_system_reset(info);
                if ((res) < ((0 as i32))) {
                    logError((1 as i32), ((b"%s errorHandler: Cannot reset the device ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), res);
                }
                res = (((((2148335616 as u32)) as i32)) | (res));
                break '__kf_sw_1;
            },
            6 => '__kf_sw_1: {
                dumpErrorInfo(info, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (0 as i32));
                res = fts_system_reset(info);
                if ((res) < ((0 as i32))) {
                    logError((1 as i32), ((b"%s errorHandler: Cannot reset the device ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), res);
                }
                res = (((((2148335616 as u32)) as i32)) | (res));
                break '__kf_sw_1;
            },
            96 => '__kf_sw_1: {
                logError((1 as i32), ((b"%s errorHandler: Force Short to GND!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                break '__kf_sw_1;
            },
            97 => '__kf_sw_1: {
                logError((1 as i32), ((b"%s errorHandler: Sense short to GND!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                break '__kf_sw_1;
            },
            98 => '__kf_sw_1: {
                logError((1 as i32), ((b"%s errorHandler: Force short to VDD!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                break '__kf_sw_1;
            },
            99 => '__kf_sw_1: {
                logError((1 as i32), ((b"%s errorHandler: Sense short to VDD!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                break '__kf_sw_1;
            },
            100 => '__kf_sw_1: {
                logError((1 as i32), ((b"%s errorHandler: Force Pin to Pin Short!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                break '__kf_sw_1;
            },
            101 => '__kf_sw_1: {
                logError((1 as i32), ((b"%s errorHandler: Sense Pin to Pin Short!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                break '__kf_sw_1;
            },
            102 => '__kf_sw_1: {
                logError((1 as i32), ((b"%s errorHandler: Force Open !\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                break '__kf_sw_1;
            },
            103 => '__kf_sw_1: {
                logError((1 as i32), ((b"%s errorHandler: Sense Open !\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                break '__kf_sw_1;
            },
            104 => '__kf_sw_1: {
                logError((1 as i32), ((b"%s errorHandler: Key Open !\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                logError((1 as i32), ((b"%s errorHandler: No Action taken!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                break '__kf_sw_1;
            },
        }
        logError((1 as i32), ((b"%s errorHandler: handling Finished! res = %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), res);
        return res;
    } else {
        logError((1 as i32), ((b"%s errorHandler: event Null or not correct size! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483654 as u32)) as i32));
        return (((2147483654 as u32)) as i32);
    }
    0 as i32
}

// source line 248
#[unsafe(no_mangle)]
pub unsafe extern "C" fn addErrorIntoList(mut event: *mut u8, mut size: i32) -> i32 {
    let mut i: i32 = (0 as i32);
    logError((0 as i32), ((b"%s Adding error in to ErrorList...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    memcpy((((((((((&raw mut (errors).list)) as *mut u8)).wrapping_offset(((((errors).last_index).wrapping_mul((8 as i32)))) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((event) as *const core::ffi::c_void), ((size) as u64));
    i = (((8 as i32)).wrapping_sub(size));
    if ((i) > ((0 as i32))) {
        logError((0 as i32), ((b"%s Filling last %d bytes of the event with zero...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), i);
        memset((((((((((&raw mut (errors).list)) as *mut u8)).wrapping_offset(((((((errors).last_index).wrapping_mul((8 as i32)))).wrapping_add(size))) as isize))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), ((i) as u64));
    }
    logError((0 as i32), ((b"%s Adding error in to ErrorList... FINISHED!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    { let __lp = ((&raw mut (errors).count)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add((1 as i32)); *__lp = __nv; __nv };
    if (((errors).count) > ((32 as i32))) {
        logError((1 as i32), ((b"%s ErrorList is going in overflow... the first %d event(s) were override!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((errors).count).wrapping_sub((32 as i32))));
    }
    (errors).last_index = { let __a: i32 = (((errors).last_index).wrapping_add((1 as i32))); let __b: i32 = (32 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b };
    return (0 as i32);
}

// source line 279
#[unsafe(no_mangle)]
pub unsafe extern "C" fn resetErrorList() -> i32 {
    (errors).count = (0 as i32);
    (errors).last_index = (0 as i32);
    memset((((((&raw mut (errors).list)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((256 as i32)) as u64));
    return (0 as i32);
}

// source line 293
#[unsafe(no_mangle)]
pub unsafe extern "C" fn getErrorListCount() -> i32 {
    if (((errors).count) > ((32 as i32))) {
        return (32 as i32);
    } else {
        return (errors).count;
    }
    0 as i32
}

// source line 312
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pollErrorList(mut event_to_search: *mut i32, mut event_bytes: i32) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut j: i32 = (0 as i32);
    let mut find: i32 = (0 as i32);
    let mut count: i32 = getErrorListCount();
    logError((1 as i32), ((b"%s Starting to poll ErrorList...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    '__kf_loop_1: while ((((find) != ((1 as i32)))) && (((i) < (count)))) {
        find = (1 as i32);
        {
            j = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((j) < (event_bytes))) { break '__kf_loop_2; }
                if (((((*(event_to_search).wrapping_offset((i) as isize))) != (((1 as i32)).wrapping_neg()))) && ((((((*((((&raw mut (errors).list)) as *mut u8)).wrapping_offset((((((i).wrapping_mul((8 as i32)))).wrapping_add(j))) as isize))) as i32)) != ((*(event_to_search).wrapping_offset((i) as isize)))))) {
                    find = (0 as i32);
                    break '__kf_loop_2;
                }
            }
        }
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
    }
    if ((find) == ((1 as i32))) {
        logError((1 as i32), ((b"%s Error Found into ErrorList!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        return ((i).wrapping_sub((1 as i32)));
    } else {
        logError((1 as i32), ((b"%s Error Not Found into ErrorList! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483655 as u32)) as i32));
        return (((2147483655 as u32)) as i32);
    }
    0 as i32
}

// source line 349
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pollForErrorType(mut list: *mut u8, mut size: i32) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut j: i32 = (0 as i32);
    let mut find: i32 = (0 as i32);
    let mut count: i32 = getErrorListCount();
    logError((1 as i32), ((b"%s %s: Starting to poll ErrorList... count = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"pollForErrorType\0".as_ptr()) as *const u8), count);
    '__kf_loop_1: while ((((find) != ((1 as i32)))) && (((i) < (count)))) {
        {
            j = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((j) < (size))) { break '__kf_loop_2; }
                if (((((*(list).wrapping_offset((j) as isize))) as i32)) == ((((*((((&raw mut (errors).list)) as *mut u8)).wrapping_offset((((((i).wrapping_mul((8 as i32)))).wrapping_add((1 as i32)))) as isize))) as i32))) {
                    find = (1 as i32);
                    break '__kf_loop_2;
                }
            }
        }
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
    }
    if ((find) == ((1 as i32))) {
        logError((1 as i32), ((b"%s %s: Error Type %02X into ErrorList!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"pollForErrorType\0".as_ptr()) as *const u8), (((*(list).wrapping_offset((j) as isize))) as i32));
        return (((*(list).wrapping_offset((j) as isize))) as i32);
    } else {
        logError((1 as i32), ((b"%s %s: Error Type Not Found into ErrorList! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"pollForErrorType\0".as_ptr()) as *const u8), (((2147483655 as u32)) as i32));
        return (((2147483655 as u32)) as i32);
    }
    0 as i32
}

