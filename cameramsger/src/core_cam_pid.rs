// ===========================================================================
// LAYER 1: Module Core Logic — cam_pid
// Source: qcom/opensource/camera-kernel/drivers/cam_msger/cam_pid.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 11
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_tgid_by_cmdline(mut fp: *mut file, mut buff: *mut u8, mut length: i32, mut hit: *mut u8) -> i32 {
    let mut idx: i32 = (0 as i32);
    let mut token_len: i32 = (0 as i32);
    let mut pid: i32 = ((3003 as i32)).wrapping_neg();
    let mut rest: *mut u8 = buff;
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if ((((buff) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)))) || (((length) <= ((4 as i32))))) {
        return ((3001 as i32)).wrapping_neg();
    }
    (*(hit)) = (0 as u8);
    if (!((((msger_siwtches) & ((((4 as i32)) as u32)))) != 0)) {
        return ((1 as i32)).wrapping_neg();
    }
    if ((strncmp(((buff) as *const u8), ((b"ctp\0".as_ptr()) as *const u8), (((3 as i32)) as u64))) == ((0 as i32))) {
        (*(hit)) = (((1 as i32)) as u8);
    }
    if (!(((*(hit))) != 0)) {
        return ((1 as i32)).wrapping_neg();
    }
    if ((strstr(((buff) as *const u8), ((b"|\0".as_ptr()) as *const u8))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        return ((3002 as i32)).wrapping_neg();
    }
    '__kf_loop_1: while (({ let __v: *mut u8 = strsep((((&raw mut (rest))) as *mut *mut u8), ((b"|\0".as_ptr()) as *const u8)); token = __v; __v }) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        if ((idx) > ((1 as i32))) {
            break '__kf_loop_1;
        }
        if ((idx) == ((1 as i32))) {
            token_len = ((((strnlen(((token) as *const u8), (((60 as i32)) as u64))).wrapping_sub((((1 as i32)) as u64)))) as i32);
            if ((token_len) <= ((0 as i32))) {
                pid = ((3001 as i32)).wrapping_neg();
                return pid;
            }
            if (({ let __v: i32 = find_pid_cmdline(token); pid = __v; __v }) < ((0 as i32))) {
                pid = ((3005 as i32)).wrapping_neg();
                break '__kf_loop_1;
            }
        }
        { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
    }
    return pid;
}

