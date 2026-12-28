// ===========================================================================
// LAYER 1: Module Core Logic — xiaomi_touch_filter
// Source: qcom/opensource/touch-drivers/xiaomi/xiaomi_touch_filter.c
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
    pub static edge_width_permille: [u16; 4] = unsafe { { let mut __init: [u16; 4] = core::mem::zeroed();
__init[0] = (0 as u16);
__init[1] = (((22 as i32)) as u16);
__init[2] = (((40 as i32)) as u16);
__init[3] = (((63 as i32)) as u16);
__init } };
    pub static grip_depth_permille: [u16; 4] = unsafe { { let mut __init: [u16; 4] = core::mem::zeroed();
__init[0] = (0 as u16);
__init[1] = (((132 as i32)) as u16);
__init[2] = (((180 as i32)) as u16);
__init[3] = (((250 as i32)) as u16);
__init } };
    pub static grip_width_permille: [u16; 4] = unsafe { { let mut __init: [u16; 4] = core::mem::zeroed();
__init[0] = (0 as u16);
__init[1] = (((89 as i32)) as u16);
__init[2] = (((120 as i32)) as u16);
__init[3] = (((160 as i32)) as u16);
__init } };
    pub static mut gamespace_filter_lock: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static mut gamespace_filter_state: [gamespace_touch_filter_state; 2] = [unsafe { core::mem::zeroed() }; 2];
}
use __globals::edge_width_permille;
use __globals::grip_depth_permille;
use __globals::grip_width_permille;
use __globals::gamespace_filter_lock;
use __globals::gamespace_filter_state;

// source line 53
unsafe extern "C" fn gamespace_is_landscape(mut orientation: u8) -> bool {
    return ((((((orientation) as i32)) == ((1 as i32)))) || (((((orientation) as i32)) == ((3 as i32)))));
}

// source line 58
unsafe extern "C" fn gamespace_scaled_extent(mut extent: i32, mut permille: u16) -> i32 {
    let mut value: i32 = 0 as i32;
    if ((((extent) <= ((0 as i32)))) || ((!((permille) != 0)))) {
        return (0 as i32);
    }
    value = { let mut __x: i32 = ((extent).wrapping_mul(((permille) as i32)));
let mut __d: i32 = (1000 as i32);
(if ((false) || (((((__x) > ((0 as i32)))) == (((__d) > ((0 as i32))))))) { { let __a: i32 = ((__x).wrapping_add({ let __a: i32 = __d; let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b })); let __b: i32 = __d; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b } } else { { let __a: i32 = ((__x).wrapping_sub({ let __a: i32 = __d; let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b })); let __b: i32 = __d; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b } }) };
    return { let mut __UNIQUE_ID_v__548: i32 = value;
let mut __UNIQUE_ID_l__549: i32 = (1 as i32);
let mut __UNIQUE_ID_h__550: i32 = { let __a: i32 = extent; let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
{
    {
    }
}
{
    {
    }
}
(if ((__UNIQUE_ID_v__548) >= (__UNIQUE_ID_h__550)) { __UNIQUE_ID_h__550 } else { (if ((__UNIQUE_ID_v__548) <= (__UNIQUE_ID_l__549)) { __UNIQUE_ID_l__549 } else { __UNIQUE_ID_v__548 }) }) };
}

// source line 70
unsafe extern "C" fn gamespace_reject_reason_for_point(mut state: *const gamespace_touch_filter_state, mut x: i32, mut y: i32, mut max_x: i32, mut max_y: i32) -> u32 {
    let mut landscape: bool = gamespace_is_landscape((*(state)).orientation);
    let mut primary_extent: i32 = (((if (((landscape) as i32)) != 0 { max_y } else { max_x })).wrapping_add((1 as i32)));
    let mut secondary_extent: i32 = (((if (((landscape) as i32)) != 0 { max_x } else { max_y })).wrapping_add((1 as i32)));
    let mut primary: i32 = (if (((landscape) as i32)) != 0 { y } else { x });
    let mut secondary: i32 = (if (((landscape) as i32)) != 0 { x } else { y });
    let mut depth: i32 = 0 as i32;
    let mut width: i32 = 0 as i32;
    if ((((primary_extent) <= ((1 as i32)))) || (((secondary_extent) <= ((1 as i32))))) {
        return (0 as u32);
    }
    if ((*(state)).grip_suppression) != 0 {
        depth = gamespace_scaled_extent(primary_extent, (*((((&raw const (grip_depth_permille))) as *const u16)).wrapping_offset(((*(state)).grip_suppression) as isize)));
        width = gamespace_scaled_extent(secondary_extent, (*((((&raw const (grip_width_permille))) as *const u16)).wrapping_offset(((*(state)).grip_suppression) as isize)));
        if ((((((primary) < (depth))) || (((primary) >= (((primary_extent).wrapping_sub(depth))))))) && (((((secondary) < (width))) || (((secondary) >= (((secondary_extent).wrapping_sub(width)))))))) {
            return (((2 as i32)) as u32);
        }
    }
    if ((*(state)).edge_filter) != 0 {
        width = gamespace_scaled_extent(primary_extent, (*((((&raw const (edge_width_permille))) as *const u16)).wrapping_offset(((*(state)).edge_filter) as isize)));
        if ((((primary) < (width))) || (((primary) >= (((primary_extent).wrapping_sub(width)))))) {
            return (((1 as i32)) as u32);
        }
    }
    return (0 as u32);
}

// source line 108
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xiaomi_touch_filter_should_suppress(mut touch_id: i8, mut slot: i32, mut is_up: bool, mut x: i32, mut y: i32, mut max_x: i32, mut max_y: i32) -> bool {
    let mut state: *mut gamespace_touch_filter_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gamespace_touch_filter_state);
    let mut reason: u32 = 0 as u32;
    let mut slot_mask: u64 = 0 as u64;
    let mut suppress: bool = false;
    '__lbl_out: {
        suppress = ((0 as i32)) != 0;
        if ((((((((((touch_id) as i32)) < ((0 as i32)))) || (((((touch_id) as i32)) >= ((2 as i32)))))) || (((slot) < ((0 as i32)))))) || (((slot) >= ((10 as i32))))) {
            return ((0 as i32)) != 0;
        }
        state = (((((((&raw mut (gamespace_filter_state))) as *mut gamespace_touch_filter_state)).wrapping_offset((touch_id) as isize))) as *mut gamespace_touch_filter_state);
        slot_mask = (((1 as u64)) << ((slot) as u32));
        mutex_lock((((&raw mut (gamespace_filter_lock))) as *mut mutex));
        if is_up {
            suppress = (!((!(((((*(state)).suppressed_slots) & (slot_mask))) != 0))));
            { let __lp = ((&raw mut (*(state)).suppressed_slots)) as *mut u64; let __old = *__lp; let __nv = (__old & ((!(slot_mask)))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(state)).reported_slots)) as *mut u64; let __old = *__lp; let __nv = (__old & ((!(slot_mask)))); *__lp = __nv; __nv };
            break '__lbl_out;
        }
        if ((((*(state)).reported_slots) & (slot_mask))) != 0 {
            break '__lbl_out;
        }
        if ((((*(state)).suppressed_slots) & (slot_mask))) != 0 {
            suppress = ((1 as i32)) != 0;
            break '__lbl_out;
        }
        reason = gamespace_reject_reason_for_point(((state) as *const gamespace_touch_filter_state), x, y, max_x, max_y);
        if ((reason) == ((((1 as i32)) as u32))) {
            { let __lp = ((&raw mut (*(state)).suppressed_slots)) as *mut u64; let __old = *__lp; let __nv = (__old | (slot_mask)); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(state)).edge_rejected)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            suppress = ((1 as i32)) != 0;
        } else {
            if ((reason) == ((((2 as i32)) as u32))) {
                { let __lp = ((&raw mut (*(state)).suppressed_slots)) as *mut u64; let __old = *__lp; let __nv = (__old | (slot_mask)); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (*(state)).grip_rejected)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                suppress = ((1 as i32)) != 0;
            } else {
                { let __lp = ((&raw mut (*(state)).reported_slots)) as *mut u64; let __old = *__lp; let __nv = (__old | (slot_mask)); *__lp = __nv; __nv };
            }
        }
    } // label: out
    mutex_unlock((((&raw mut (gamespace_filter_lock))) as *mut mutex));
    return suppress;
    false
}

// source line 156
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xiaomi_touch_filter_set_profile(mut edge_filter: i32, mut grip_suppression: i32, mut orientation: i32) -> i32 {
    let mut state: *mut gamespace_touch_filter_state = (((((((&raw mut (gamespace_filter_state))) as *mut gamespace_touch_filter_state)).wrapping_offset(((0 as i32)) as isize))) as *mut gamespace_touch_filter_state);
    if ((((((((((((edge_filter) < ((0 as i32)))) || (((edge_filter) > ((3 as i32)))))) || (((grip_suppression) < ((0 as i32)))))) || (((grip_suppression) > ((3 as i32)))))) || (((orientation) < ((0 as i32)))))) || (((orientation) > ((3 as i32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (gamespace_filter_lock))) as *mut mutex));
    (*(state)).edge_filter = ((edge_filter) as u8);
    (*(state)).grip_suppression = ((grip_suppression) as u8);
    (*(state)).orientation = ((orientation) as u8);
    mutex_unlock((((&raw mut (gamespace_filter_lock))) as *mut mutex));
    {
        if ((current_log_level) >= ((((3 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: GameSpace touch profile edge=%d grip=%d orientation=%d\0".as_ptr()) as *const u8), ((b"xiaomi_touch_filter_set_profile\0".as_ptr()) as *const u8), (174 as i32), edge_filter, grip_suppression, orientation) };
        }
    }
    return (0 as i32);
}

// source line 178
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xiaomi_touch_filter_get_profile(mut edge_filter: *mut i32, mut grip_suppression: *mut i32, mut orientation: *mut i32) {
    let mut state: *mut gamespace_touch_filter_state = (((((((&raw mut (gamespace_filter_state))) as *mut gamespace_touch_filter_state)).wrapping_offset(((0 as i32)) as isize))) as *mut gamespace_touch_filter_state);
    mutex_lock((((&raw mut (gamespace_filter_lock))) as *mut mutex));
    if !(edge_filter).is_null() {
        (*(edge_filter)) = (((*(state)).edge_filter) as i32);
    }
    if !(grip_suppression).is_null() {
        (*(grip_suppression)) = (((*(state)).grip_suppression) as i32);
    }
    if !(orientation).is_null() {
        (*(orientation)) = (((*(state)).orientation) as i32);
    }
    mutex_unlock((((&raw mut (gamespace_filter_lock))) as *mut mutex));
}

// source line 194
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xiaomi_touch_filter_get_stats(mut touch_id: i8, mut edge_rejected: *mut u64, mut grip_rejected: *mut u64) {
    let mut state: *mut gamespace_touch_filter_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gamespace_touch_filter_state);
    if ((((((touch_id) as i32)) < ((0 as i32)))) || (((((touch_id) as i32)) >= ((2 as i32))))) {
        return;
    }
    state = (((((((&raw mut (gamespace_filter_state))) as *mut gamespace_touch_filter_state)).wrapping_offset((touch_id) as isize))) as *mut gamespace_touch_filter_state);
    mutex_lock((((&raw mut (gamespace_filter_lock))) as *mut mutex));
    if !(edge_rejected).is_null() {
        (*(edge_rejected)) = (*(state)).edge_rejected;
    }
    if !(grip_rejected).is_null() {
        (*(grip_rejected)) = (*(state)).grip_rejected;
    }
    mutex_unlock((((&raw mut (gamespace_filter_lock))) as *mut mutex));
}

