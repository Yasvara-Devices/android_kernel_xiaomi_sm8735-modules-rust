// ===========================================================================
// LAYER 1: Module Core Logic — dp_hist
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_hist.c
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
    pub static mut dp_hist_sw_enq_dbucket: [u16; 13] = unsafe { { let mut __init: [u16; 13] = core::mem::zeroed();
__init[0] = (0 as u16);
__init[1] = (((1 as i32)) as u16);
__init[2] = (((2 as i32)) as u16);
__init[3] = (((3 as i32)) as u16);
__init[4] = (((4 as i32)) as u16);
__init[5] = (((5 as i32)) as u16);
__init[6] = (((6 as i32)) as u16);
__init[7] = (((7 as i32)) as u16);
__init[8] = (((8 as i32)) as u16);
__init[9] = (((9 as i32)) as u16);
__init[10] = (((10 as i32)) as u16);
__init[11] = (((11 as i32)) as u16);
__init[12] = (((12 as i32)) as u16);
__init } };
    pub static mut dp_hist_fw2hw_dbucket: [u16; 13] = unsafe { { let mut __init: [u16; 13] = core::mem::zeroed();
__init[0] = (0 as u16);
__init[1] = (((10 as i32)) as u16);
__init[2] = (((20 as i32)) as u16);
__init[3] = (((30 as i32)) as u16);
__init[4] = (((40 as i32)) as u16);
__init[5] = (((50 as i32)) as u16);
__init[6] = (((60 as i32)) as u16);
__init[7] = (((70 as i32)) as u16);
__init[8] = (((80 as i32)) as u16);
__init[9] = (((90 as i32)) as u16);
__init[10] = (((100 as i32)) as u16);
__init[11] = (((250 as i32)) as u16);
__init[12] = (((500 as i32)) as u16);
__init } };
    pub static mut dp_hist_reap2stack_bucket: [u16; 13] = unsafe { { let mut __init: [u16; 13] = core::mem::zeroed();
__init[0] = (0 as u16);
__init[1] = (((5 as i32)) as u16);
__init[2] = (((10 as i32)) as u16);
__init[3] = (((15 as i32)) as u16);
__init[4] = (((20 as i32)) as u16);
__init[5] = (((25 as i32)) as u16);
__init[6] = (((30 as i32)) as u16);
__init[7] = (((35 as i32)) as u16);
__init[8] = (((40 as i32)) as u16);
__init[9] = (((45 as i32)) as u16);
__init[10] = (((50 as i32)) as u16);
__init[11] = (((55 as i32)) as u16);
__init[12] = (((60 as i32)) as u16);
__init } };
    pub static mut dp_hist_hw_tx_comp_dbucket: [u16; 13] = unsafe { { let mut __init: [u16; 13] = core::mem::zeroed();
__init[0] = (0 as u16);
__init[1] = (((250 as i32)) as u16);
__init[2] = (((500 as i32)) as u16);
__init[3] = (((750 as i32)) as u16);
__init[4] = (((1000 as i32)) as u16);
__init[5] = (((1500 as i32)) as u16);
__init[6] = (((2000 as i32)) as u16);
__init[7] = (((2500 as i32)) as u16);
__init[8] = (((5000 as i32)) as u16);
__init[9] = (((6000 as i32)) as u16);
__init[10] = (((7000 as i32)) as u16);
__init[11] = (((8000 as i32)) as u16);
__init[12] = (((9000 as i32)) as u16);
__init } };
    pub static mut dp_hist_hw_tx_comp_dbucket_str: [*const u8; 14] = unsafe { { let mut __init: [*const u8; 14] = core::mem::zeroed();
__init[0] = ((b"0 to 250 us\0".as_ptr()) as *const u8);
__init[1] = ((b"250 to 500 us\0".as_ptr()) as *const u8);
__init[2] = ((b"500 to 750 us\0".as_ptr()) as *const u8);
__init[3] = ((b"750 to 1000 us\0".as_ptr()) as *const u8);
__init[4] = ((b"1000 to 1500 us\0".as_ptr()) as *const u8);
__init[5] = ((b"1500 to 2000 us\0".as_ptr()) as *const u8);
__init[6] = ((b"2000 to 2500 us\0".as_ptr()) as *const u8);
__init[7] = ((b"2500 to 5000 us\0".as_ptr()) as *const u8);
__init[8] = ((b"5000 to 6000 us\0".as_ptr()) as *const u8);
__init[9] = ((b"6000 to 7000 ms\0".as_ptr()) as *const u8);
__init[10] = ((b"7000 to 8000 us\0".as_ptr()) as *const u8);
__init[11] = ((b"8000 to 9000 us\0".as_ptr()) as *const u8);
__init[12] = ((b"9000+ us\0".as_ptr()) as *const u8);
__init } };
    pub static mut dp_hist_delay_percentile_dbucket: [u16; 13] = unsafe { { let mut __init: [u16; 13] = core::mem::zeroed();
__init[0] = (0 as u16);
__init[1] = (((10 as i32)) as u16);
__init[2] = (((20 as i32)) as u16);
__init[3] = (((30 as i32)) as u16);
__init[4] = (((40 as i32)) as u16);
__init[5] = (((50 as i32)) as u16);
__init[6] = (((60 as i32)) as u16);
__init[7] = (((70 as i32)) as u16);
__init[8] = (((80 as i32)) as u16);
__init[9] = (((90 as i32)) as u16);
__init[10] = (((100 as i32)) as u16);
__init[11] = (((150 as i32)) as u16);
__init[12] = (((200 as i32)) as u16);
__init } };
    pub static mut dp_hist_delay_percentile_dbucket_str: [*const u8; 14] = unsafe { { let mut __init: [*const u8; 14] = core::mem::zeroed();
__init[0] = ((b"0 to 10%\0".as_ptr()) as *const u8);
__init[1] = ((b"10 to 20%\0".as_ptr()) as *const u8);
__init[2] = ((b"20 to  30%\0".as_ptr()) as *const u8);
__init[3] = ((b"30 to 40%\0".as_ptr()) as *const u8);
__init[4] = ((b"40 to 50%\0".as_ptr()) as *const u8);
__init[5] = ((b"50 to 60%\0".as_ptr()) as *const u8);
__init[6] = ((b"60 to 70%\0".as_ptr()) as *const u8);
__init[7] = ((b"70 to 80%\0".as_ptr()) as *const u8);
__init[8] = ((b"80 to 90% \0".as_ptr()) as *const u8);
__init[9] = ((b"90 to 100%\0".as_ptr()) as *const u8);
__init[10] = ((b"100 to 150% \0".as_ptr()) as *const u8);
__init[11] = ((b"150 to 200%\0".as_ptr()) as *const u8);
__init[12] = ((b"200+%\0".as_ptr()) as *const u8);
__init } };
}
use __globals::dp_hist_sw_enq_dbucket;
use __globals::dp_hist_fw2hw_dbucket;
use __globals::dp_hist_reap2stack_bucket;
use __globals::dp_hist_hw_tx_comp_dbucket;
use __globals::dp_hist_hw_tx_comp_dbucket_str;
use __globals::dp_hist_delay_percentile_dbucket;
use __globals::dp_hist_delay_percentile_dbucket_str;

// source line 173
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_hist_tx_hw_delay_str(mut index: u8) -> *const u8 {
    if ((((index) as i32)) > ((13 as i32))) {
        return ((b"Invalid index\0".as_ptr()) as *const u8);
    }
    return (*((((&raw mut (dp_hist_hw_tx_comp_dbucket_str))) as *mut *const u8)).wrapping_offset((index) as isize));
}

// source line 210
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_hist_delay_percentile_str(mut index: u8) -> *const u8 {
    if ((((index) as i32)) > ((13 as i32))) {
        return ((b"Invalid index\0".as_ptr()) as *const u8);
    }
    return (*((((&raw mut (dp_hist_delay_percentile_dbucket_str))) as *mut *const u8)).wrapping_offset((index) as isize));
}

// source line 224
unsafe extern "C" fn dp_hist_find_bucket_idx(mut bucket_array: *mut i16, mut value: i32) -> i32 {
    let mut idx: u8 = (0 as u8);
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((((idx) as i32)) < ((12 as i32)))) { break '__kf_loop_1; }
            if ((value) < ((((*(bucket_array).wrapping_offset((((((idx) as i32)).wrapping_add((1 as i32)))) as isize))) as i32))) {
                break '__kf_loop_1;
            }
        }
    }
    return ((idx) as i32);
}

// source line 248
#[inline(always)]
unsafe extern "C" fn dp_hist_find_bucket_idx_hw_delay(mut value: i32) -> i32 {
    return (13 as i32);
}

// source line 261
unsafe extern "C" fn dp_hist_fill_buckets(mut hist_bucket: *mut cdp_hist_bucket, mut value: i32) {
    let mut hist_type: u32 = 0 as u32;
    let mut idx: i32 = (13 as i32);
    if core::hint::unlikely((!(!(hist_bucket).is_null()))) {
        return;
    }
    hist_type = (*(hist_bucket)).hist_type;
    match ((hist_type) as i128) {
        0 => '__kf_sw_1: {
            idx = dp_hist_find_bucket_idx((((((((((&raw mut (dp_hist_sw_enq_dbucket))) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as *mut u16)) as *mut i16), value);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            idx = dp_hist_find_bucket_idx((((((((((&raw mut (dp_hist_fw2hw_dbucket))) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as *mut u16)) as *mut i16), value);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            idx = dp_hist_find_bucket_idx((((((((((&raw mut (dp_hist_reap2stack_bucket))) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as *mut u16)) as *mut i16), value);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            idx = dp_hist_find_bucket_idx((((((((((&raw mut (dp_hist_hw_tx_comp_dbucket))) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as *mut u16)) as *mut i16), value);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            idx = dp_hist_find_bucket_idx((((((((((&raw mut (dp_hist_delay_percentile_dbucket))) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as *mut u16)) as *mut i16), value);
            break '__kf_sw_1;
        },
        5 | 6 => '__kf_sw_1: {
            idx = dp_hist_find_bucket_idx_hw_delay(value);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    if ((idx) == ((13 as i32))) {
        return;
    }
    { let __lp = ((((((&raw mut (*(hist_bucket)).freq)) as *mut u64)).wrapping_offset((idx) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
}

// source line 307
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_hist_update_stats(mut hist_stats: *mut cdp_hist_stats, mut value: i32) {
    if core::hint::unlikely((!(!(hist_stats).is_null()))) {
        return;
    }
    dp_hist_fill_buckets((((&raw mut (*(hist_stats)).hist)) as *mut cdp_hist_bucket), value);
    if ((value) < ((*(hist_stats)).min)) {
        (*(hist_stats)).min = value;
    }
    if ((value) > ((*(hist_stats)).max)) {
        (*(hist_stats)).max = value;
    }
    if core::hint::unlikely((!(((*(hist_stats)).avg) != 0))) {
        (*(hist_stats)).avg = value;
    } else {
        (*(hist_stats)).avg = { let __a: i32 = (((*(hist_stats)).avg).wrapping_add(value)); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    }
}

// source line 333
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_copy_hist_stats(mut src_hist_stats: *mut cdp_hist_stats, mut dst_hist_stats: *mut cdp_hist_stats) {
    let mut index: u8 = 0 as u8;
    {
        index = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
            if !(((((index) as i32)) < ((13 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut ((*(dst_hist_stats)).hist).freq)) as *mut u64)).wrapping_offset((index) as isize)) = (*((((&raw mut ((*(src_hist_stats)).hist).freq)) as *mut u64)).wrapping_offset((index) as isize));
        }
    }
    (*(dst_hist_stats)).min = (*(src_hist_stats)).min;
    (*(dst_hist_stats)).max = (*(src_hist_stats)).max;
    (*(dst_hist_stats)).avg = (*(src_hist_stats)).avg;
}

// source line 346
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_accumulate_hist_stats(mut src_hist_stats: *mut cdp_hist_stats, mut dst_hist_stats: *mut cdp_hist_stats) {
    let mut index: u8 = 0 as u8;
    let mut hist_stats_valid: u8 = (0 as u8);
    {
        index = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
            if !(((((index) as i32)) < ((13 as i32)))) { break '__kf_loop_1; }
            { let __lp = ((((((&raw mut ((*(dst_hist_stats)).hist).freq)) as *mut u64)).wrapping_offset((index) as isize))) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(src_hist_stats)).hist).freq)) as *mut u64)).wrapping_offset((index) as isize))); *__lp = __nv; __nv };
            if ((*((((&raw mut ((*(src_hist_stats)).hist).freq)) as *mut u64)).wrapping_offset((index) as isize))) != 0 {
                hist_stats_valid = (((1 as i32)) as u8);
            }
        }
    }
    if (hist_stats_valid) != 0 {
        (*(dst_hist_stats)).min = (if (((*(src_hist_stats)).min) < ((*(dst_hist_stats)).min)) { (*(src_hist_stats)).min } else { (*(dst_hist_stats)).min });
        (*(dst_hist_stats)).max = (if (((*(src_hist_stats)).max) > ((*(dst_hist_stats)).max)) { (*(src_hist_stats)).max } else { (*(dst_hist_stats)).max });
        (*(dst_hist_stats)).avg = (((((*(src_hist_stats)).avg).wrapping_add((*(dst_hist_stats)).avg))) >> (((1 as i32)) as u32));
    }
}

// source line 371
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_hist_init(mut hist_stats: *mut cdp_hist_stats, mut hist_type: u32) {
    qdf_mem_zero(((hist_stats) as *mut core::ffi::c_void), (((128u64)) as u32));
    (*(hist_stats)).min = (((2147483647 as u32)) as i32);
    ((*(hist_stats)).hist).hist_type = hist_type;
}

