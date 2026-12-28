// ===========================================================================
// LAYER 1: Module Core Logic — synx_global
// Source: qcom/opensource/synx-kernel/msm/synx/synx_global.c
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
    pub static mut synx_gmem: synx_shared_mem = unsafe { core::mem::zeroed() };
    pub static mut synx_hwlock: *mut hwspinlock = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hwspinlock);
}
use __globals::synx_gmem;
use __globals::synx_hwlock;

// source line 15
unsafe extern "C" fn synx_gmem_lock_owner(mut idx: u32) -> u32 {
    return ((((*((synx_gmem).table).wrapping_offset(((0 as i32)) as isize))).subscribers) as u32);
}

// source line 26
unsafe extern "C" fn synx_gmem_lock_owner_set(mut idx: u32) {
    ((*((synx_gmem).table).wrapping_offset(((0 as i32)) as isize))).subscribers = (0 as u16);
}

// source line 31
unsafe extern "C" fn synx_gmem_lock_owner_clear(mut idx: u32) {
    if ((((((*((synx_gmem).table).wrapping_offset(((0 as i32)) as isize))).subscribers) as i32)) != ((0 as i32))) {
        if (((synx_debug) & ((2 as i32)))) != 0 {
            { {
}
_printk(((b"\x016synx: %4s: %s: %d: reset lock owned by core %u\n\0".as_ptr()) as *const u8), synx_debug_str((2 as i32)), ((b"synx_gmem_lock_owner_clear\0".as_ptr()) as *const u8), (35 as i32), ((((*((synx_gmem).table).wrapping_offset(((0 as i32)) as isize))).subscribers) as i32)) };
        }
    }
    ((*((synx_gmem).table).wrapping_offset(((0 as i32)) as isize))).subscribers = (((6 as i32)) as u16);
}

// source line 40
unsafe extern "C" fn synx_gmem_lock(mut idx: u32, mut flags: *mut u64) -> i32 {
    let mut rc: i32 = 0 as i32;
    if (!(!(synx_hwlock).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    rc = hwspin_lock_timeout_irqsave(synx_hwlock, (((500 as i32)) as u32), flags);
    if (!((rc) != 0)) {
        synx_gmem_lock_owner_set(idx);
    }
    return rc;
}

// source line 55
unsafe extern "C" fn synx_gmem_unlock(mut idx: u32, mut flags: *mut u64) {
    synx_gmem_lock_owner_clear(idx);
    hwspin_unlock_irqrestore(synx_hwlock, flags);
}

// source line 61
unsafe extern "C" fn synx_global_print_data(mut synx_g_obj: *mut synx_global_coredata, mut func: *const u8) {
    let mut i: i32 = (0 as i32);
    {
        if (((synx_debug) & ((16 as i32)))) != 0 {
            { {
}
_printk(((b"\x016synx: %4s: %s: %d: %s: status %u, handle %u, refcount %u\0".as_ptr()) as *const u8), synx_debug_str((16 as i32)), ((b"synx_global_print_data\0".as_ptr()) as *const u8), (69 as i32), func, (*(synx_g_obj)).status, (*(synx_g_obj)).handle, (((*(synx_g_obj)).refcount) as i32)) };
        }
    }
    {
        if (((synx_debug) & ((16 as i32)))) != 0 {
            { {
}
_printk(((b"\x016synx: %4s: %s: %d: %s: subscribers %u, waiters %u, pending %u\0".as_ptr()) as *const u8), synx_debug_str((16 as i32)), ((b"synx_global_print_data\0".as_ptr()) as *const u8), (73 as i32), func, (((*(synx_g_obj)).subscribers) as i32), (((*(synx_g_obj)).waiters) as i32), (((*(synx_g_obj)).num_child) as i32)) };
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            if ((*((((&raw mut (*(synx_g_obj)).parents)) as *mut u16)).wrapping_offset((i) as isize))) != 0 {
                if (((synx_debug) & ((16 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: %s: parents %u:%u\0".as_ptr()) as *const u8), synx_debug_str((16 as i32)), ((b"synx_global_print_data\0".as_ptr()) as *const u8), (78 as i32), func, i, (((*((((&raw mut (*(synx_g_obj)).parents)) as *mut u16)).wrapping_offset((i) as isize))) as i32)) };
                }
            }
        }
    }
}

// source line 81
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_fetch_global_shared_memory_handle_details(mut synx_handle: u32, mut synx_global_entry: *mut synx_global_coredata) -> bool {
    let mut rc: i32 = (0 as i32);
    let mut idx: u32 = 0 as u32;
    let mut flags: u64 = 0 as u64;
    let mut entry: *mut synx_global_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_global_coredata);
    if (!(!((synx_gmem).table).is_null())) {
        {
            if (((synx_debug) & ((16 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: synx_gmem is NULL\n\0".as_ptr()) as *const u8), synx_debug_str((16 as i32)), ((b"synx_fetch_global_shared_memory_handle_details\0".as_ptr()) as *const u8), (90 as i32)) };
            }
        }
        return ((0 as i32)) != 0;
    }
    idx = ((((((synx_handle) as u64)) & ((65535 as u64)))) as u32);
    if (!(synx_is_valid_idx(idx))) {
        return ((0 as i32)) != 0;
    }
    rc = synx_gmem_lock(idx, (((&raw mut (flags))) as *mut u64));
    if (rc) != 0 {
        {
            if (((synx_debug) & ((16 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: Failed to lock entry %d\n\0".as_ptr()) as *const u8), synx_debug_str((16 as i32)), ((b"synx_fetch_global_shared_memory_handle_details\0".as_ptr()) as *const u8), (98 as i32), idx) };
            }
        }
        return ((0 as i32)) != 0;
    }
    entry = (((((synx_gmem).table).wrapping_offset((idx) as isize))) as *mut synx_global_coredata);
    memcpy(((synx_global_entry) as *mut core::ffi::c_void), ((entry) as *const core::ffi::c_void), (28u64));
    synx_gmem_unlock(idx, (((&raw mut (flags))) as *mut u64));
    return ((1 as i32)) != 0;
}

// source line 108
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_global_dump_shared_memory() -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut idx: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    let mut synx_g_obj: *mut synx_global_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_global_coredata);
    if (!(!((synx_gmem).table).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((idx) < ((10 as i32)))) { break '__kf_loop_1; }
            rc = synx_gmem_lock(((idx) as u32), (((&raw mut (flags))) as *mut u64));
            if (rc) != 0 {
                return rc;
            }
            {
                if (((synx_debug) & ((16 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: %s: idx %d, bitmap value %d\0".as_ptr()) as *const u8), synx_debug_str((16 as i32)), ((b"synx_global_dump_shared_memory\0".as_ptr()) as *const u8), (125 as i32), ((b"synx_global_dump_shared_memory\0".as_ptr()) as *const u8), idx, (*((synx_gmem).bitmap).wrapping_offset((idx) as isize))) };
                }
            }
            synx_gmem_unlock(((idx) as u32), (((&raw mut (flags))) as *mut u64));
        }
    }
    {
        idx = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((((idx) as u64)) < ((320 as u64)))) { break '__kf_loop_2; }
            rc = synx_gmem_lock(((idx) as u32), (((&raw mut (flags))) as *mut u64));
            if (rc) != 0 {
                return rc;
            }
            {
                if (((synx_debug) & ((16 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: %s: idx %d\n\0".as_ptr()) as *const u8), synx_debug_str((16 as i32)), ((b"synx_global_dump_shared_memory\0".as_ptr()) as *const u8), (139 as i32), ((b"synx_global_dump_shared_memory\0".as_ptr()) as *const u8), idx) };
                }
            }
            synx_g_obj = (((((synx_gmem).table).wrapping_offset((idx) as isize))) as *mut synx_global_coredata);
            synx_global_print_data(synx_g_obj, ((b"synx_global_dump_shared_memory\0".as_ptr()) as *const u8));
            synx_gmem_unlock(((idx) as u32), (((&raw mut (flags))) as *mut u64));
        }
    }
    return rc;
}

// source line 149
unsafe extern "C" fn synx_gmem_init() -> i32 {
    if (!(!((synx_gmem).table).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    synx_hwlock = hwspin_lock_request_specific((((10 as i32)) as u32));
    if (!(!(synx_hwlock).is_null())) {
        {
            if (((synx_debug) & ((1 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: hwspinlock request failed\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_gmem_init\0".as_ptr()) as *const u8), (156 as i32)) };
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    ipclite_global_test_and_set_bit((0 as u32), (((synx_gmem).bitmap) as *mut atomic_t));
    memset((((((((synx_gmem).table).wrapping_offset(((0 as i32)) as isize))) as *mut synx_global_coredata)) as *mut core::ffi::c_void), (0 as i32), (28u64));
    return (0 as i32);
}

// source line 168
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_global_map_core_id(mut id: u32) -> u32 {
    let mut host_id: u32 = 0 as u32;
    match ((id) as i128) {
        0 => '__kf_sw_1: {
            host_id = (0 as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            host_id = (((5 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            host_id = (((8 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            host_id = (((6 as i32)) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            host_id = (((7 as i32)) as u32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            host_id = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            host_id = (((9 as i32)) as u32);
            {
                if (((synx_debug) & ((1 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: invalid core id\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_global_map_core_id\0".as_ptr()) as *const u8), (187 as i32)) };
                }
            }
        },
    }
    return host_id;
}

// source line 193
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_global_alloc_index(mut idx: *mut u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut prev: u32 = 0 as u32;
    let mut index: u32 = 0 as u32;
    let mut size: u32 = (((4096 as i32)) as u32);
    if (!(!((synx_gmem).table).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    if IS_ERR_OR_NULL(((idx) as *const core::ffi::c_void)) {
        return ((22 as i32)).wrapping_neg();
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            index = ((find_first_zero_bit((((((synx_gmem).bitmap) as *mut u64)) as *const u64), ((size) as u64))) as u32);
            if ((index) >= (size)) {
                rc = ((12 as i32)).wrapping_neg();
                break '__kf_loop_1;
            }
            prev = ipclite_global_test_and_set_bit({ let __a: u32 = index; let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }, ((((synx_gmem).bitmap).wrapping_offset(({ let __a: u32 = index; let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize)) as *mut atomic_t));
            if ((((((prev) as u64)) & ((((1 as u64)) << (({ let __a: u32 = index; let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32))))) == ((0 as u64))) {
                (*(idx)) = index;
                {
                    if (((synx_debug) & ((128 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: allocated global idx %u\n\0".as_ptr()) as *const u8), synx_debug_str((128 as i32)), ((b"synx_global_alloc_index\0".as_ptr()) as *const u8), (215 as i32), (*(idx))) };
                    }
                }
                break '__kf_loop_1;
            }
        }
        if !(((1 as i32)) != 0) { break '__kf_loop_1; }
    }
    return rc;
}

// source line 223
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_global_init_coredata(mut h_synx: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    let mut synx_g_obj: *mut synx_global_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_global_coredata);
    let mut idx: u32 = ((((((h_synx) as u64)) & ((65535 as u64)))) as u32);
    if (!(!((synx_gmem).table).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    if (!(synx_is_valid_idx(idx))) {
        return ((22 as i32)).wrapping_neg();
    }
    rc = synx_gmem_lock(idx, (((&raw mut (flags))) as *mut u64));
    if (rc) != 0 {
        return rc;
    }
    synx_g_obj = (((((synx_gmem).table).wrapping_offset((idx) as isize))) as *mut synx_global_coredata);
    if (((((((((((*(synx_g_obj)).status) != ((0 as u32)))) || ((((((*(synx_g_obj)).refcount) as i32)) != ((0 as i32)))))) || ((((((*(synx_g_obj)).subscribers) as i32)) != ((0 as i32)))))) || ((((*(synx_g_obj)).handle) != ((0 as u32)))))) || ((((((*((((&raw mut (*(synx_g_obj)).parents)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((0 as i32))))) {
        {
            if (((synx_debug) & ((1 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: entry not cleared for idx %u,\nsynx_g_obj->status %d,\nsynx_g_obj->refcount %d,\nsynx_g_obj->subscribers %d,\nsynx_g_obj->handle %u,\nsynx_g_obj->parents[0] %d\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_global_init_coredata\0".as_ptr()) as *const u8), (254 as i32), idx, (*(synx_g_obj)).status, (((*(synx_g_obj)).refcount) as i32), (((*(synx_g_obj)).subscribers) as i32), (*(synx_g_obj)).handle, (((*((((&raw mut (*(synx_g_obj)).parents)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32)) };
            }
        }
        synx_gmem_unlock(idx, (((&raw mut (flags))) as *mut u64));
        return ((22 as i32)).wrapping_neg();
    }
    memset(((synx_g_obj) as *mut core::ffi::c_void), (0 as i32), (28u64));
    (*(synx_g_obj)).status = (((1 as i32)) as u32);
    (*(synx_g_obj)).refcount = (((1 as i32)) as u16);
    (*(synx_g_obj)).subscribers = (((1 as u64)) as u16);
    (*(synx_g_obj)).handle = h_synx;
    synx_gmem_unlock(idx, (((&raw mut (flags))) as *mut u64));
    return (0 as i32);
}

// source line 269
unsafe extern "C" fn synx_global_get_waiting_cores_locked(mut synx_g_obj: *mut synx_global_coredata, mut cores: *mut bool) -> i32 {
    let mut i: i32 = 0 as i32;
    synx_global_print_data(synx_g_obj, ((b"synx_global_get_waiting_cores_locked\0".as_ptr()) as *const u8));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
            if ((((((*(synx_g_obj)).waiters) as u64)) & ((((1 as u64)) << ((i) as u32))))) != 0 {
                (*(cores).wrapping_offset((i) as isize)) = ((1 as i32)) != 0;
                {
                    if (((synx_debug) & ((16 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: waiting for handle %u/n\0".as_ptr()) as *const u8), synx_debug_str((16 as i32)), ((b"synx_global_get_waiting_cores_locked\0".as_ptr()) as *const u8), (281 as i32), (*(synx_g_obj)).handle) };
                    }
                }
            }
        }
    }
    (*(synx_g_obj)).waiters = (0 as u16);
    return (0 as i32);
}

// source line 291
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_global_get_waiting_cores(mut idx: u32, mut cores: *mut bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    let mut synx_g_obj: *mut synx_global_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_global_coredata);
    if (!(!((synx_gmem).table).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    if (((((IS_ERR_OR_NULL(((cores) as *const core::ffi::c_void))) as i32)) != 0) || ((!(synx_is_valid_idx(idx))))) {
        return ((22 as i32)).wrapping_neg();
    }
    rc = synx_gmem_lock(idx, (((&raw mut (flags))) as *mut u64));
    if (rc) != 0 {
        return rc;
    }
    synx_g_obj = (((((synx_gmem).table).wrapping_offset((idx) as isize))) as *mut synx_global_coredata);
    synx_global_get_waiting_cores_locked(synx_g_obj, cores);
    synx_gmem_unlock(idx, (((&raw mut (flags))) as *mut u64));
    return (0 as i32);
}

// source line 313
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_global_set_waiting_core(mut idx: u32, mut id: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    let mut synx_g_obj: *mut synx_global_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_global_coredata);
    if (!(!((synx_gmem).table).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    if ((((id) >= ((((6 as i32)) as u32)))) || ((!(synx_is_valid_idx(idx))))) {
        return ((22 as i32)).wrapping_neg();
    }
    rc = synx_gmem_lock(idx, (((&raw mut (flags))) as *mut u64));
    if (rc) != 0 {
        return rc;
    }
    synx_g_obj = (((((synx_gmem).table).wrapping_offset((idx) as isize))) as *mut synx_global_coredata);
    { let __lp = ((&raw mut (*(synx_g_obj)).waiters)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << ((id) as u32))) as u16))); *__lp = __nv; __nv };
    synx_gmem_unlock(idx, (((&raw mut (flags))) as *mut u64));
    return (0 as i32);
}

// source line 335
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_global_get_subscribed_cores(mut idx: u32, mut cores: *mut bool) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    let mut synx_g_obj: *mut synx_global_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_global_coredata);
    if (!(!((synx_gmem).table).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    if (((((IS_ERR_OR_NULL(((cores) as *const core::ffi::c_void))) as i32)) != 0) || ((!(synx_is_valid_idx(idx))))) {
        return ((22 as i32)).wrapping_neg();
    }
    rc = synx_gmem_lock(idx, (((&raw mut (flags))) as *mut u64));
    if (rc) != 0 {
        return rc;
    }
    synx_g_obj = (((((synx_gmem).table).wrapping_offset((idx) as isize))) as *mut synx_global_coredata);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
            if ((((((*(synx_g_obj)).subscribers) as u64)) & ((((1 as u64)) << ((i) as u32))))) != 0 {
                (*(cores).wrapping_offset((i) as isize)) = ((1 as i32)) != 0;
            }
        }
    }
    synx_gmem_unlock(idx, (((&raw mut (flags))) as *mut u64));
    return (0 as i32);
}

// source line 360
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_global_fetch_handle_details(mut idx: u32, mut h_synx: *mut u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    let mut synx_g_obj: *mut synx_global_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_global_coredata);
    if (!(!((synx_gmem).table).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    if (((((IS_ERR_OR_NULL(((h_synx) as *const core::ffi::c_void))) as i32)) != 0) || ((!(synx_is_valid_idx(idx))))) {
        return ((22 as i32)).wrapping_neg();
    }
    rc = synx_gmem_lock(idx, (((&raw mut (flags))) as *mut u64));
    if (rc) != 0 {
        return rc;
    }
    synx_g_obj = (((((synx_gmem).table).wrapping_offset((idx) as isize))) as *mut synx_global_coredata);
    (*(h_synx)) = (*(synx_g_obj)).handle;
    synx_gmem_unlock(idx, (((&raw mut (flags))) as *mut u64));
    return (0 as i32);
}

// source line 382
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_global_set_subscribed_core(mut idx: u32, mut id: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    let mut synx_g_obj: *mut synx_global_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_global_coredata);
    if (!(!((synx_gmem).table).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    if ((((id) >= ((((6 as i32)) as u32)))) || ((!(synx_is_valid_idx(idx))))) {
        return ((22 as i32)).wrapping_neg();
    }
    rc = synx_gmem_lock(idx, (((&raw mut (flags))) as *mut u64));
    if (rc) != 0 {
        return rc;
    }
    synx_g_obj = (((((synx_gmem).table).wrapping_offset((idx) as isize))) as *mut synx_global_coredata);
    { let __lp = ((&raw mut (*(synx_g_obj)).subscribers)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << ((id) as u32))) as u16))); *__lp = __nv; __nv };
    synx_gmem_unlock(idx, (((&raw mut (flags))) as *mut u64));
    return (0 as i32);
}

// source line 404
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_global_clear_subscribed_core(mut idx: u32, mut id: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    let mut synx_g_obj: *mut synx_global_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_global_coredata);
    if (!(!((synx_gmem).table).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    if ((((id) >= ((((6 as i32)) as u32)))) || ((!(synx_is_valid_idx(idx))))) {
        return ((22 as i32)).wrapping_neg();
    }
    rc = synx_gmem_lock(idx, (((&raw mut (flags))) as *mut u64));
    if (rc) != 0 {
        return rc;
    }
    synx_g_obj = (((((synx_gmem).table).wrapping_offset((idx) as isize))) as *mut synx_global_coredata);
    { let __lp = ((&raw mut (*(synx_g_obj)).subscribers)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((((1 as u64)) << ((id) as u32))))) as u16))); *__lp = __nv; __nv };
    synx_gmem_unlock(idx, (((&raw mut (flags))) as *mut u64));
    return (0 as i32);
}

// source line 426
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_global_get_parents_num(mut idx: u32) -> u32 {
    let mut rc: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    let mut synx_g_obj: *mut synx_global_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_global_coredata);
    let mut i: u32 = 0 as u32;
    let mut count: u32 = (0 as u32);
    if (!(!((synx_gmem).table).is_null())) {
        return (0 as u32);
    }
    if (!(synx_is_valid_idx(idx))) {
        return (0 as u32);
    }
    rc = synx_gmem_lock(idx, (((&raw mut (flags))) as *mut u64));
    if (rc) != 0 {
        return ((rc) as u32);
    }
    synx_g_obj = (((((synx_gmem).table).wrapping_offset((idx) as isize))) as *mut synx_global_coredata);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if (((((*((((&raw mut (*(synx_g_obj)).parents)) as *mut u16)).wrapping_offset((i) as isize))) as i32)) != ((0 as i32))) {
                { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
            }
        }
    }
    synx_gmem_unlock(idx, (((&raw mut (flags))) as *mut u64));
    return count;
}

// source line 452
unsafe extern "C" fn synx_global_get_parents_locked(mut synx_g_obj: *mut synx_global_coredata, mut parents: *mut u32) -> i32 {
    let mut i: u32 = 0 as u32;
    if (((!(!(synx_g_obj).is_null()))) || ((!(!(parents).is_null())))) {
        return ((12 as i32)).wrapping_neg();
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            (*(parents).wrapping_offset((i) as isize)) = (((*((((&raw mut (*(synx_g_obj)).parents)) as *mut u16)).wrapping_offset((i) as isize))) as u32);
        }
    }
    return (0 as i32);
}

// source line 466
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_global_get_parents(mut idx: u32, mut parents: *mut u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    let mut synx_g_obj: *mut synx_global_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_global_coredata);
    if (((!(!((synx_gmem).table).is_null()))) || ((!(!(parents).is_null())))) {
        return ((12 as i32)).wrapping_neg();
    }
    if (!(synx_is_valid_idx(idx))) {
        return ((22 as i32)).wrapping_neg();
    }
    rc = synx_gmem_lock(idx, (((&raw mut (flags))) as *mut u64));
    if (rc) != 0 {
        return rc;
    }
    synx_g_obj = (((((synx_gmem).table).wrapping_offset((idx) as isize))) as *mut synx_global_coredata);
    rc = synx_global_get_parents_locked(synx_g_obj, parents);
    synx_gmem_unlock(idx, (((&raw mut (flags))) as *mut u64));
    return rc;
}

// source line 488
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_global_get_status(mut idx: u32) -> u32 {
    let mut rc: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    let mut status: u32 = (((1 as i32)) as u32);
    let mut synx_g_obj: *mut synx_global_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_global_coredata);
    if (!(!((synx_gmem).table).is_null())) {
        return (0 as u32);
    }
    if (!(synx_is_valid_idx(idx))) {
        return (0 as u32);
    }
    rc = synx_gmem_lock(idx, (((&raw mut (flags))) as *mut u64));
    if (rc) != 0 {
        return ((rc) as u32);
    }
    synx_g_obj = (((((synx_gmem).table).wrapping_offset((idx) as isize))) as *mut synx_global_coredata);
    if (((((*(synx_g_obj)).status) != ((((1 as i32)) as u32)))) && ((((((*(synx_g_obj)).num_child) as i32)) == ((0 as i32))))) {
        status = (*(synx_g_obj)).status;
    }
    synx_gmem_unlock(idx, (((&raw mut (flags))) as *mut u64));
    return status;
}

// source line 512
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_global_test_status_set_wait(mut idx: u32, mut id: u32) -> u32 {
    let mut rc: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    let mut status: u32 = 0 as u32;
    let mut synx_g_obj: *mut synx_global_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_global_coredata);
    if (!(!((synx_gmem).table).is_null())) {
        return (0 as u32);
    }
    if ((((id) >= ((((6 as i32)) as u32)))) || ((!(synx_is_valid_idx(idx))))) {
        return (0 as u32);
    }
    rc = synx_gmem_lock(idx, (((&raw mut (flags))) as *mut u64));
    if (rc) != 0 {
        return (0 as u32);
    }
    synx_g_obj = (((((synx_gmem).table).wrapping_offset((idx) as isize))) as *mut synx_global_coredata);
    synx_global_print_data(synx_g_obj, ((b"synx_global_test_status_set_wait\0".as_ptr()) as *const u8));
    status = (*(synx_g_obj)).status;
    if ((((status) == ((((1 as i32)) as u32)))) || ((((((*(synx_g_obj)).num_child) as i32)) != ((0 as i32))))) {
        { let __lp = ((&raw mut (*(synx_g_obj)).waiters)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << ((id) as u32))) as u16))); *__lp = __nv; __nv };
        status = (((1 as i32)) as u32);
    } else {
        if (((synx_debug) & ((8 as i32)))) != 0 {
            { {
}
_printk(((b"\x016synx: %4s: %s: %d: handle %u already signaled %u\0".as_ptr()) as *const u8), synx_debug_str((8 as i32)), ((b"synx_global_test_status_set_wait\0".as_ptr()) as *const u8), (539 as i32), (*(synx_g_obj)).handle, (*(synx_g_obj)).status) };
        }
    }
    synx_gmem_unlock(idx, (((&raw mut (flags))) as *mut u64));
    return status;
}

// source line 545
unsafe extern "C" fn synx_global_update_status_core(mut idx: u32, mut status: u32) -> i32 {
    let mut i: u32 = 0 as u32;
    let mut p_idx: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut clear: bool = ((0 as i32)) != 0;
    let mut flags: u64 = 0 as u64;
    let mut data: u64 = 0 as u64;
    let mut synx_g_obj: *mut synx_global_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_global_coredata);
    let mut h_parents: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut wait_cores: [bool; 6] = { let mut __init: [bool; 6] = core::mem::zeroed();
__init[0] = ((0 as i32)) != 0;
__init };
    rc = synx_gmem_lock(idx, (((&raw mut (flags))) as *mut u64));
    if (rc) != 0 {
        return rc;
    }
    synx_g_obj = (((((synx_gmem).table).wrapping_offset((idx) as isize))) as *mut synx_global_coredata);
    synx_global_print_data(synx_g_obj, ((b"synx_global_update_status_core\0".as_ptr()) as *const u8));
    data = (((*(synx_g_obj)).handle) as u64);
    { let __old = data; let __nv = (__old << (((32 as i32)) as u32)); data = __nv; __nv };
    if (((((*(synx_g_obj)).num_child) as i32)) != ((0 as i32))) {
        { let __lp = ((&raw mut (*(synx_g_obj)).num_child)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        if (((((*(synx_g_obj)).status) == ((((1 as i32)) as u32)))) || (((((status) > ((((2 as i32)) as u32)))) && (((status) <= ((((64 as i32)) as u32))))))) {
            (*(synx_g_obj)).status = status;
        }
        if (((((*(synx_g_obj)).num_child) as i32)) == ((0 as i32))) {
            { let __old = data; let __nv = (__old | ((((*(synx_g_obj)).status) as u64))); data = __nv; __nv };
            synx_global_get_waiting_cores_locked(synx_g_obj, (((&raw mut (wait_cores))) as *mut bool));
            synx_global_get_parents_locked(synx_g_obj, (((&raw mut (h_parents))) as *mut u32));
            { let __lp = ((&raw mut (*(synx_g_obj)).refcount)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            if (((((*(synx_g_obj)).refcount) as i32)) == ((0 as i32))) {
                memset(((synx_g_obj) as *mut core::ffi::c_void), (0 as i32), (28u64));
                clear = ((1 as i32)) != 0;
            }
        } else {
            data = (0 as u64);
            {
                if (((synx_debug) & ((8 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: Child notified parent handle %u, pending %u\n\0".as_ptr()) as *const u8), synx_debug_str((8 as i32)), ((b"synx_global_update_status_core\0".as_ptr()) as *const u8), (591 as i32), (*(synx_g_obj)).handle, (((*(synx_g_obj)).num_child) as i32)) };
                }
            }
        }
    } else {
        (*(synx_g_obj)).status = status;
        { let __old = data; let __nv = (__old | ((((*(synx_g_obj)).status) as u64))); data = __nv; __nv };
        synx_global_get_waiting_cores_locked(synx_g_obj, (((&raw mut (wait_cores))) as *mut bool));
        synx_global_get_parents_locked(synx_g_obj, (((&raw mut (h_parents))) as *mut u32));
    }
    synx_gmem_unlock(idx, (((&raw mut (flags))) as *mut u64));
    if clear {
        ipclite_global_test_and_clear_bit({ let __a: u32 = idx; let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }, ((((synx_gmem).bitmap).wrapping_offset(({ let __a: u32 = idx; let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize)) as *mut atomic_t));
        {
            if (((synx_debug) & ((128 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: cleared global idx %u\n\0".as_ptr()) as *const u8), synx_debug_str((128 as i32)), ((b"synx_global_update_status_core\0".as_ptr()) as *const u8), (606 as i32), idx) };
            }
        }
    }
    if (data) != 0 {
        if ((status) == ((((6 as i32)) as u32))) {
            i = (0 as u32);
        } else {
            i = (((1 as i32)) as u32);
        }
        {
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((6 as i32)) as u32)))) { break '__kf_loop_1; }
                if (!((*((((&raw mut (wait_cores))) as *mut bool)).wrapping_offset((i) as isize)))) {
                    continue '__kf_loop_1;
                }
                {
                    if (((synx_debug) & ((8 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: invoking ipc signal handle %u, status %u\n\0".as_ptr()) as *const u8), synx_debug_str((8 as i32)), ((b"synx_global_update_status_core\0".as_ptr()) as *const u8), (628 as i32), (*(synx_g_obj)).handle, (*(synx_g_obj)).status) };
                    }
                }
                if (ipclite_msg_send(((synx_global_map_core_id(i)) as i32), data)) != 0 {
                    if (((synx_debug) & ((1 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: ipc signaling %llu to core %u failed\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_global_update_status_core\0".as_ptr()) as *const u8), (634 as i32), data, i) };
                    }
                }
            }
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_2; }
            p_idx = (*((((&raw mut (h_parents))) as *mut u32)).wrapping_offset((i) as isize));
            if ((p_idx) == ((0 as u32))) {
                continue '__kf_loop_2;
            }
            synx_global_update_status_core(p_idx, status);
        }
    }
    return (0 as i32);
}

// source line 649
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_global_update_status(mut idx: u32, mut status: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    let mut synx_g_obj: *mut synx_global_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_global_coredata);
    '__lbl_fail: {
        rc = ((22 as i32)).wrapping_neg();
        if (!(!((synx_gmem).table).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        if (((!(synx_is_valid_idx(idx)))) || (((status) <= ((((1 as i32)) as u32))))) {
            return ((22 as i32)).wrapping_neg();
        }
        rc = synx_gmem_lock(idx, (((&raw mut (flags))) as *mut u64));
        if (rc) != 0 {
            return rc;
        }
        synx_g_obj = (((((synx_gmem).table).wrapping_offset((idx) as isize))) as *mut synx_global_coredata);
        if (((((*(synx_g_obj)).num_child) as i32)) != ((0 as i32))) {
            break '__lbl_fail;
        } else {
            if (((*(synx_g_obj)).status) != ((((1 as i32)) as u32))) {
                rc = ((114 as i32)).wrapping_neg();
                break '__lbl_fail;
            }
        }
        synx_gmem_unlock(idx, (((&raw mut (flags))) as *mut u64));
        return synx_global_update_status_core(idx, status);
    } // label: fail
    synx_gmem_unlock(idx, (((&raw mut (flags))) as *mut u64));
    return rc;
    0 as i32
}

// source line 681
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_global_get_ref(mut idx: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    let mut synx_g_obj: *mut synx_global_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_global_coredata);
    if (!(!((synx_gmem).table).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    if (!(synx_is_valid_idx(idx))) {
        return ((22 as i32)).wrapping_neg();
    }
    rc = synx_gmem_lock(idx, (((&raw mut (flags))) as *mut u64));
    if (rc) != 0 {
        return rc;
    }
    synx_g_obj = (((((synx_gmem).table).wrapping_offset((idx) as isize))) as *mut synx_global_coredata);
    synx_global_print_data(synx_g_obj, ((b"synx_global_get_ref\0".as_ptr()) as *const u8));
    if ((((*(synx_g_obj)).handle) != 0) && (((((*(synx_g_obj)).refcount) as i32)) != 0)) {
        { let __lp = ((&raw mut (*(synx_g_obj)).refcount)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } else {
        rc = ((2 as i32)).wrapping_neg();
    }
    synx_gmem_unlock(idx, (((&raw mut (flags))) as *mut u64));
    return rc;
}

// source line 707
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_global_put_ref(mut idx: u32) {
    let mut rc: i32 = 0 as i32;
    let mut clear: bool = ((0 as i32)) != 0;
    let mut flags: u64 = 0 as u64;
    let mut synx_g_obj: *mut synx_global_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_global_coredata);
    if (!(!((synx_gmem).table).is_null())) {
        return;
    }
    if (!(synx_is_valid_idx(idx))) {
        return;
    }
    rc = synx_gmem_lock(idx, (((&raw mut (flags))) as *mut u64));
    if (rc) != 0 {
        return;
    }
    synx_g_obj = (((((synx_gmem).table).wrapping_offset((idx) as isize))) as *mut synx_global_coredata);
    { let __lp = ((&raw mut (*(synx_g_obj)).refcount)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    if (((((*(synx_g_obj)).refcount) as i32)) == ((0 as i32))) {
        memset(((synx_g_obj) as *mut core::ffi::c_void), (0 as i32), (28u64));
        clear = ((1 as i32)) != 0;
    }
    synx_gmem_unlock(idx, (((&raw mut (flags))) as *mut u64));
    if clear {
        ipclite_global_test_and_clear_bit({ let __a: u32 = idx; let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }, ((((synx_gmem).bitmap).wrapping_offset(({ let __a: u32 = idx; let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize)) as *mut atomic_t));
        {
            if (((synx_debug) & ((128 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: cleared global idx %u\n\0".as_ptr()) as *const u8), synx_debug_str((128 as i32)), ((b"synx_global_put_ref\0".as_ptr()) as *const u8), (734 as i32), idx) };
            }
        }
    }
}

// source line 738
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_global_merge(mut idx_list: *mut u32, mut num_list: u32, mut p_idx: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    let mut synx_g_obj: *mut synx_global_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_global_coredata);
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut idx: u32 = 0 as u32;
    let mut num_child: u32 = 0 as u32;
    let mut parent_status: u32 = 0 as u32;
    '__lbl_fail: {
        rc = ((22 as i32)).wrapping_neg();
        j = (0 as u32);
        num_child = (0 as u32);
        parent_status = (((1 as i32)) as u32);
        if (!(!((synx_gmem).table).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        if (!(synx_is_valid_idx(p_idx))) {
            return ((22 as i32)).wrapping_neg();
        }
        if ((num_list) == ((0 as u32))) {
            return (0 as i32);
        }
        '__kf_loop_1: while ((j) < (num_list)) {
            idx = (*(idx_list).wrapping_offset((j) as isize));
            if (!(synx_is_valid_idx(idx))) {
                break '__lbl_fail;
            }
            rc = synx_gmem_lock(idx, (((&raw mut (flags))) as *mut u64));
            if (rc) != 0 {
                break '__lbl_fail;
            }
            synx_g_obj = (((((synx_gmem).table).wrapping_offset((idx) as isize))) as *mut synx_global_coredata);
            {
                i = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_2; }
                    if (((((*((((&raw mut (*(synx_g_obj)).parents)) as *mut u16)).wrapping_offset((i) as isize))) as i32)) == ((0 as i32))) {
                        (*((((&raw mut (*(synx_g_obj)).parents)) as *mut u16)).wrapping_offset((i) as isize)) = ((p_idx) as u16);
                        break '__kf_loop_2;
                    }
                }
            }
            if (((*(synx_g_obj)).status) == ((((1 as i32)) as u32))) {
                { let __old = num_child; let __nv = (__old).wrapping_add(1); num_child = __nv; __old };
            } else {
                if (((((*(synx_g_obj)).status) > ((((2 as i32)) as u32)))) && ((((*(synx_g_obj)).status) <= ((((64 as i32)) as u32))))) {
                    parent_status = (*(synx_g_obj)).status;
                } else {
                    if ((parent_status) == ((((1 as i32)) as u32))) {
                        parent_status = (*(synx_g_obj)).status;
                    }
                }
            }
            if (((((*(synx_g_obj)).status) != ((((1 as i32)) as u32)))) && ((((((*(synx_g_obj)).num_child) as i32)) != ((0 as i32))))) {
                { let __old = num_child; let __nv = (__old).wrapping_add(1); num_child = __nv; __old };
            }
            {
                if (((synx_debug) & ((128 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: synx_obj->status %d parent status %d\n\0".as_ptr()) as *const u8), synx_debug_str((128 as i32)), ((b"synx_global_merge\0".as_ptr()) as *const u8), (787 as i32), (*(synx_g_obj)).status, parent_status) };
                }
            }
            synx_gmem_unlock(idx, (((&raw mut (flags))) as *mut u64));
            if ((i) >= ((((4 as i32)) as u32))) {
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_fail;
            }
            { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
        }
        rc = synx_gmem_lock(p_idx, (((&raw mut (flags))) as *mut u64));
        if (rc) != 0 {
            break '__lbl_fail;
        }
        synx_g_obj = (((((synx_gmem).table).wrapping_offset((p_idx) as isize))) as *mut synx_global_coredata);
        { let __lp = ((&raw mut (*(synx_g_obj)).num_child)) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_add(((num_child) as u16)); *__lp = __nv; __nv };
        if (((((*(synx_g_obj)).num_child) as i32)) != ((0 as i32))) {
            { let __lp = ((&raw mut (*(synx_g_obj)).refcount)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
        (*(synx_g_obj)).status = parent_status;
        synx_global_print_data(synx_g_obj, ((b"synx_global_merge\0".as_ptr()) as *const u8));
        synx_gmem_unlock(p_idx, (((&raw mut (flags))) as *mut u64));
        return (0 as i32);
    } // label: fail
    '__kf_loop_3: while ({ let __old = num_child; let __nv = (__old).wrapping_sub(1); num_child = __nv; __old }) != 0 {
        idx = (*(idx_list).wrapping_offset((num_child) as isize));
        if (synx_gmem_lock(idx, (((&raw mut (flags))) as *mut u64))) != 0 {
            continue '__kf_loop_3;
        }
        synx_g_obj = (((((synx_gmem).table).wrapping_offset((idx) as isize))) as *mut synx_global_coredata);
        {
            i = (0 as u32);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_4; }
                if (((((*((((&raw mut (*(synx_g_obj)).parents)) as *mut u16)).wrapping_offset((i) as isize))) as u32)) == (p_idx)) {
                    (*((((&raw mut (*(synx_g_obj)).parents)) as *mut u16)).wrapping_offset((i) as isize)) = (0 as u16);
                    break '__kf_loop_4;
                }
            }
        }
        synx_gmem_unlock(idx, (((&raw mut (flags))) as *mut u64));
    }
    return rc;
    0 as i32
}

// source line 830
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_global_recover(mut core_id: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut idx: u32 = 0 as u32;
    let mut size: u32 = 0 as u32;
    let mut flags: u64 = 0 as u64;
    let mut synx_g_obj: *mut synx_global_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_global_coredata);
    let mut update: bool = false;
    let mut clear_idx: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_free: {
        rc = (0 as i32);
        idx = (0 as u32);
        size = (((4096 as i32)) as u32);
        clear_idx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
        if (!(!((synx_gmem).table).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        clear_idx = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((16384 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((16384 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut i32);
        if (!(!(clear_idx).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        ipclite_recover(synx_global_map_core_id(core_id));
        if ((synx_gmem_lock_owner((0 as u32))) == (core_id)) {
            synx_gmem_lock_owner_clear((0 as u32));
            hwspin_unlock_raw(synx_hwlock);
        }
        idx = ((find_next_bit((((((synx_gmem).bitmap) as *mut u64)) as *const u64), ((size) as u64), ((((idx).wrapping_add((((1 as i32)) as u32)))) as u64))) as u32);
        '__kf_loop_1: while ((idx) < (size)) {
            update = ((0 as i32)) != 0;
            rc = synx_gmem_lock(idx, (((&raw mut (flags))) as *mut u64));
            if (rc) != 0 {
                break '__lbl_free;
            }
            synx_g_obj = (((((synx_gmem).table).wrapping_offset((idx) as isize))) as *mut synx_global_coredata);
            if ((((((*(synx_g_obj)).refcount) as i32)) != 0) && (((((((*(synx_g_obj)).subscribers) as u64)) & ((((1 as u64)) << ((core_id) as u32))))) != 0)) {
                { let __lp = ((&raw mut (*(synx_g_obj)).subscribers)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((((1 as u64)) << ((core_id) as u32))))) as u16))); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (*(synx_g_obj)).refcount)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                if (((((*(synx_g_obj)).refcount) as i32)) == ((0 as i32))) {
                    memset(((synx_g_obj) as *mut core::ffi::c_void), (0 as i32), (28u64));
                    (*(clear_idx).wrapping_offset((idx) as isize)) = (1 as i32);
                } else {
                    if (((*(synx_g_obj)).status) == ((((1 as i32)) as u32))) {
                        update = ((1 as i32)) != 0;
                    }
                }
            }
            synx_gmem_unlock(idx, (((&raw mut (flags))) as *mut u64));
            if update {
                synx_global_update_status(idx, (((6 as i32)) as u32));
            }
            idx = ((find_next_bit((((((synx_gmem).bitmap) as *mut u64)) as *const u64), ((size) as u64), ((((idx).wrapping_add((((1 as i32)) as u32)))) as u64))) as u32);
        }
        {
            idx = (((1 as i32)) as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                if !(((idx) < (size))) { break '__kf_loop_2; }
                if ((*(clear_idx).wrapping_offset((idx) as isize))) != 0 {
                    ipclite_global_test_and_clear_bit({ let __a: u32 = idx; let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }, ((((synx_gmem).bitmap).wrapping_offset(({ let __a: u32 = idx; let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize)) as *mut atomic_t));
                    {
                        if (((synx_debug) & ((128 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016synx: %4s: %s: %d: released global idx %u\n\0".as_ptr()) as *const u8), synx_debug_str((128 as i32)), ((b"synx_global_recover\0".as_ptr()) as *const u8), (887 as i32), idx) };
                        }
                    }
                }
            }
        }
    } // label: free
    kfree(((clear_idx) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 896
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_global_test_status_update_coredata(mut idx: u32, mut id: u32, mut h_hwfence: u32, mut is_waiter: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    let mut status: u32 = 0 as u32;
    let mut synx_g_obj: *mut synx_global_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_global_coredata);
    if (!(!((synx_gmem).table).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    if ((((id) >= ((((6 as i32)) as u32)))) || ((!(synx_is_valid_idx(idx))))) {
        return ((22 as i32)).wrapping_neg();
    }
    rc = synx_gmem_lock(idx, (((&raw mut (flags))) as *mut u64));
    if (rc) != 0 {
        return rc;
    }
    synx_g_obj = (((((synx_gmem).table).wrapping_offset((idx) as isize))) as *mut synx_global_coredata);
    synx_global_print_data(synx_g_obj, ((b"synx_global_test_status_update_coredata\0".as_ptr()) as *const u8));
    status = (*(synx_g_obj)).status;
    if ((((status) == ((((1 as i32)) as u32)))) || ((((((*(synx_g_obj)).num_child) as i32)) != ((0 as i32))))) {
        { let __lp = ((&raw mut (*(synx_g_obj)).refcount)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        { let __lp = ((&raw mut (*(synx_g_obj)).subscribers)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << ((id) as u32))) as u16))); *__lp = __nv; __nv };
        if is_waiter {
            { let __lp = ((&raw mut (*(synx_g_obj)).waiters)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << ((id) as u32))) as u16))); *__lp = __nv; __nv };
        }
        (*(synx_g_obj)).h_hwfence = h_hwfence;
        status = (((1 as i32)) as u32);
    } else {
        if (((synx_debug) & ((8 as i32)))) != 0 {
            { {
}
_printk(((b"\x016synx: %4s: %s: %d: handle %u already signaled %u\0".as_ptr()) as *const u8), synx_debug_str((8 as i32)), ((b"synx_global_test_status_update_coredata\0".as_ptr()) as *const u8), (928 as i32), (*(synx_g_obj)).handle, (*(synx_g_obj)).status) };
        }
    }
    synx_gmem_unlock(idx, (((&raw mut (flags))) as *mut u64));
    return ((status) as i32);
}

// source line 934
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_global_mem_init() -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut bitmap_size: i32 = (128 as i32);
    let mut mem_info: global_region_info = core::mem::zeroed::<global_region_info>();
    rc = get_global_partition_info((((&raw mut (mem_info))) as *mut global_region_info));
    if (rc) != 0 {
        {
            if (((synx_debug) & ((1 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: error setting up global shared memory\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_global_mem_init\0".as_ptr()) as *const u8), (942 as i32)) };
            }
        }
        return rc;
    }
    memset((mem_info).virt_base, (0 as i32), (((mem_info).size) as u64));
    {
        if (((synx_debug) & ((8 as i32)))) != 0 {
            { {
}
_printk(((b"\x016synx: %4s: %s: %d: global shared memory %pK size %u\n\0".as_ptr()) as *const u8), synx_debug_str((8 as i32)), ((b"synx_global_mem_init\0".as_ptr()) as *const u8), (948 as i32), (mem_info).virt_base, (mem_info).size) };
        }
    }
    (synx_gmem).bitmap = (((mem_info).virt_base) as *mut u32);
    (synx_gmem).locks = ((synx_gmem).bitmap).wrapping_offset((bitmap_size) as isize);
    (synx_gmem).table = ((((synx_gmem).locks).wrapping_offset(((2 as i32)) as isize)) as *mut synx_global_coredata);
    {
        if (((synx_debug) & ((8 as i32)))) != 0 {
            { {
}
_printk(((b"\x016synx: %4s: %s: %d: global memory bitmap %pK, table %pK\n\0".as_ptr()) as *const u8), synx_debug_str((8 as i32)), ((b"synx_global_mem_init\0".as_ptr()) as *const u8), (955 as i32), (synx_gmem).bitmap, (synx_gmem).table) };
        }
    }
    return synx_gmem_init();
}

