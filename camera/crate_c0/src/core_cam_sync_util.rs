// ===========================================================================
// LAYER 1: Module Core Logic — cam_sync_util
// Source: qcom/opensource/camera-kernel/drivers/cam_sync/cam_sync_util.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_camera_c0_t20_init_completion"]
    fn init_completion(x: *mut completion);
}

// source line 14
unsafe extern "C" fn cam_generic_expand_monitor_table(mut idx: i32, mut lock: *mut mutex, mut mon_data: *mut *mut cam_generic_fence_monitor_data) -> i32 {
    let mut row_mon_data: *mut cam_generic_fence_monitor_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_monitor_data);
    if !(lock).is_null() {
        mutex_lock(lock);
    }
    row_mon_data = (*(mon_data).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (128 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize));
    if (!(!(row_mon_data).is_null())) {
        row_mon_data = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((206848 as u64), (3264 as u32), ((b"cam_generic_expand_monitor_table\0".as_ptr()) as *const u8), (25 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((206848 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((206848 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_generic_fence_monitor_data);
        (*(mon_data).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (128 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize)) = row_mon_data;
    }
    if (!(!(row_mon_data).is_null())) {
        { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_generic_expand_monitor_table\0".as_ptr()) as *const u8), (31 as i32), ((b"Error allocating memory %d, idx %d\0".as_ptr()) as *const u8), (206848 as u64), idx);
 };
        if !(lock).is_null() {
            mutex_unlock(lock);
        }
        return ((12 as i32)).wrapping_neg();
    }
    if !(lock).is_null() {
        mutex_unlock(lock);
    }
    return (0 as i32);
}

// source line 45
#[inline(always)]
unsafe extern "C" fn __cam_sync_get_monitor_entries(mut idx: i32) -> *mut cam_generic_fence_monitor_entry {
    let mut mon_data: *mut cam_generic_fence_monitor_data = ((*((*(sync_dev)).mon_data).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (128 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (128 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize);
    if (*(mon_data)).swap_monitor_entries {
        return (((&raw mut (*(mon_data)).prev_monitor_entries)) as *mut cam_generic_fence_monitor_entry);
    } else {
        return (((&raw mut (*(mon_data)).monitor_entries)) as *mut cam_generic_fence_monitor_entry);
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_monitor_entry)
}

// source line 56
#[inline(always)]
unsafe extern "C" fn __cam_sync_get_prev_monitor_entries(mut idx: i32) -> *mut cam_generic_fence_monitor_entry {
    let mut mon_data: *mut cam_generic_fence_monitor_data = ((*((*(sync_dev)).mon_data).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (128 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (128 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize);
    if (*(mon_data)).swap_monitor_entries {
        return (((&raw mut (*(mon_data)).monitor_entries)) as *mut cam_generic_fence_monitor_entry);
    } else {
        return (((&raw mut (*(mon_data)).prev_monitor_entries)) as *mut cam_generic_fence_monitor_entry);
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_monitor_entry)
}

// source line 67
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_fence_op_to_string(mut op: u32) -> *const u8 {
    match ((op) as i128) {
        0 => '__kf_sw_1: {
            return ((b"CREATE\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"REGISTER_CB\0".as_ptr()) as *const u8);
        },
        4 => '__kf_sw_1: {
            return ((b"SIGNAL\0".as_ptr()) as *const u8);
        },
        5 => '__kf_sw_1: {
            return ((b"UNREGISTER_ON_SIGNAL\0".as_ptr()) as *const u8);
        },
        6 => '__kf_sw_1: {
            return ((b"UNREGISTER_CB\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"SKIP_REGISTER_CB\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"ALREADY_REGISTERED_CB\0".as_ptr()) as *const u8);
        },
        7 => '__kf_sw_1: {
            return ((b"DESTROY\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"INVALID\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 92
unsafe extern "C" fn __cam_sync_save_previous_monitor_data(mut row: *mut sync_table_row) {
    let mut row_mon_data: *mut cam_generic_fence_monitor_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_monitor_data);
    if (!(!((*(sync_dev)).mon_data).is_null())) {
        return;
    }
    row_mon_data = ((*((*(sync_dev)).mon_data).wrapping_offset(({ let __a: i32 = (*(row)).sync_id; let __b: i32 = (128 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = (*(row)).sync_id; let __b: i32 = (128 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize);
    sized_strscpy((((&raw mut (*(row_mon_data)).prev_name)) as *mut u8), (((((&raw mut (*(row)).name)) as *mut u8)) as *const u8), (((63 as i32)) as u64));
    (*(row_mon_data)).prev_type = (*(row)).r#type;
    (*(row_mon_data)).prev_obj_id = (*(row)).sync_id;
    (*(row_mon_data)).prev_state = (*(row)).state;
    (*(row_mon_data)).prev_remaining = (*(row)).remaining;
    (*(row_mon_data)).prev_monitor_head = ((atomic64_read((((((&raw mut (*(row_mon_data)).monitor_head)) as *mut atomic64_t)) as *const atomic64_t))) as u64);
    (*(row_mon_data)).swap_monitor_entries = (!((*(row_mon_data)).swap_monitor_entries));
}

// source line 114
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_generic_fence_update_monitor_array(mut idx: i32, mut lock: *mut mutex, mut mon_data: *mut *mut cam_generic_fence_monitor_data, mut op: u32) {
    let mut iterator: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut row_mon_data: *mut cam_generic_fence_monitor_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_monitor_data);
    let mut row_mon_entries: *mut cam_generic_fence_monitor_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_monitor_entry);
    if (!(!(mon_data).is_null())) {
        return;
    }
    row_mon_data = (*(mon_data).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (128 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize));
    if (!(!(row_mon_data).is_null())) {
        rc = cam_generic_expand_monitor_table(idx, lock, mon_data);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_generic_fence_update_monitor_array\0".as_ptr()) as *const u8), (131 as i32), ((b"Failed to expand monitor table\0".as_ptr()) as *const u8));
 };
            return;
        }
    }
    row_mon_data = ((*(mon_data).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (128 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (128 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize);
    if ((op) == ((0 as u32))) {
        atomic64_set((((&raw mut (*(row_mon_data)).monitor_head)) as *mut atomic64_t), ((((1 as i32)).wrapping_neg()) as i64));
    }
    if (*(row_mon_data)).swap_monitor_entries {
        row_mon_entries = (((&raw mut (*(row_mon_data)).monitor_entries)) as *mut cam_generic_fence_monitor_entry);
    } else {
        row_mon_entries = (((&raw mut (*(row_mon_data)).prev_monitor_entries)) as *mut cam_generic_fence_monitor_entry);
    }
    div_u64_rem(((atomic64_add_return((((1 as i32)) as i64), (((&raw mut (*(row_mon_data)).monitor_head)) as *mut atomic64_t))) as u64), (((30 as i32)) as u32), (((((&raw mut (iterator))) as *mut i32)) as *mut u32));
    ktime_get_real_ts64((((&raw mut ((*(row_mon_entries).wrapping_offset((iterator) as isize))).timestamp)) as *mut timespec64));
    ((*(row_mon_entries).wrapping_offset((iterator) as isize))).op = op;
}

// source line 149
unsafe extern "C" fn __cam_generic_fence_dump_monitor_entries(mut monitor_entries: *mut cam_generic_fence_monitor_entry, mut index: u32, mut num_entries: u32) {
    let mut i: i32 = (0 as i32);
    let mut ms: u64 = 0 as u64;
    let mut hrs: u64 = 0 as u64;
    let mut min: u64 = 0 as u64;
    let mut sec: u64 = 0 as u64;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_entries))) { break '__kf_loop_1; }
            { let mut tmp: u64 = (((((*(monitor_entries).wrapping_offset((index) as isize))).timestamp).tv_sec) as u64);
ms = (({ let __a: i64 = (((*(monitor_entries).wrapping_offset((index) as isize))).timestamp).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
sec = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
min = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
{ let __v: u64 = (({ let mut __base: u32 = (((24 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64); hrs = __v; __v } };
            { cam_print_log((3 as i32), (7 as i32), (3 as i32), ((b"__cam_generic_fence_dump_monitor_entries\0".as_ptr()) as *const u8), (164 as i32), ((b"**** %llu:%llu:%llu.%llu : Index[%d] Op[%s]\0".as_ptr()) as *const u8), hrs, min, sec, ms, index, cam_fence_op_to_string(((*(monitor_entries).wrapping_offset((index) as isize))).op));
 };
            index = { let __a: u32 = ((index).wrapping_add((((1 as i32)) as u32))); let __b: u32 = (((30 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
        }
    }
}

// source line 170
unsafe extern "C" fn __cam_generic_fence_get_monitor_entries_info(mut state_head: u64, mut oldest_entry: *mut u32, mut num_entries: *mut u32) -> i32 {
    (*(oldest_entry)) = (0 as u32);
    (*(num_entries)) = (0 as u32);
    if ((state_head) == (((((1 as i32)).wrapping_neg()) as u64))) {
        return ((22 as i32)).wrapping_neg();
    } else {
        if ((state_head) < ((((30 as i32)) as u64))) {
            (*(num_entries)) = ((((state_head).wrapping_add((((1 as i32)) as u64)))) as u32);
            (*(oldest_entry)) = (0 as u32);
        } else {
            (*(num_entries)) = (((30 as i32)) as u32);
            div_u64_rem(((state_head).wrapping_add((((1 as i32)) as u64))), (((30 as i32)) as u32), oldest_entry);
        }
    }
    return (0 as i32);
}

// source line 191
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_generic_fence_dump_monitor_array(mut obj_info: *mut cam_generic_fence_monitor_obj_info) {
    let mut rc: i32 = 0 as i32;
    let mut num_entries: u32 = 0 as u32;
    let mut oldest_entry: u32 = 0 as u32;
    let mut ms: u64 = 0 as u64;
    let mut hrs: u64 = 0 as u64;
    let mut min: u64 = 0 as u64;
    let mut sec: u64 = 0 as u64;
    let mut current_ts: timespec64 = core::mem::zeroed::<timespec64>();
    let mut mon_data: *mut cam_generic_fence_monitor_data = (*(obj_info)).monitor_data;
    rc = __cam_generic_fence_get_monitor_entries_info(((atomic64_read((((((&raw mut (*(mon_data)).monitor_head)) as *mut atomic64_t)) as *const atomic64_t))) as u64), (((&raw mut (oldest_entry))) as *mut u32), (((&raw mut (num_entries))) as *mut u32));
    if (rc) != 0 {
        return;
    }
    ktime_get_real_ts64((((&raw mut (current_ts))) as *mut timespec64));
    { let mut tmp: u64 = (((current_ts).tv_sec) as u64);
ms = (({ let __a: i64 = (current_ts).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
sec = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
min = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
{ let __v: u64 = (({ let mut __base: u32 = (((24 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64); hrs = __v; __v } };
    match (((*(obj_info)).fence_type) as i128) {
        1 => '__kf_sw_1: {
            { cam_print_log((3 as i32), (7 as i32), (3 as i32), ((b"cam_generic_fence_dump_monitor_array\0".as_ptr()) as *const u8), (217 as i32), ((b"======== %llu:%llu:%llu:%llu Dumping monitor information for sync obj %s, type %d, sync_id %d state %d remaining %d ref_cnt %d num_entries %u ===========\0".as_ptr()) as *const u8), hrs, min, sec, ms, (*(obj_info)).name, (*(obj_info)).sync_type, (*(obj_info)).obj_id, (*(obj_info)).state, (*(obj_info)).remaining, (*(obj_info)).ref_cnt, num_entries);
 };
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            { cam_print_log((3 as i32), (34 as i32), (3 as i32), ((b"cam_generic_fence_dump_monitor_array\0".as_ptr()) as *const u8), (224 as i32), ((b"======== %llu:%llu:%llu:%llu Dumping monitor information for dma obj %s, fd %d sync_id %d state %d ref_cnt %d num_entries %u ===========\0".as_ptr()) as *const u8), hrs, min, sec, ms, (*(obj_info)).name, (*(obj_info)).obj_id, (*(obj_info)).sync_id, (*(obj_info)).state, (*(obj_info)).ref_cnt, num_entries);
 };
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            { cam_print_log((3 as i32), (36 as i32), (3 as i32), ((b"cam_generic_fence_dump_monitor_array\0".as_ptr()) as *const u8), (231 as i32), ((b"======== %llu:%llu:%llu:%llu Dumping monitor information for synx obj %s, synx_id %d sync_id %d state %d ref_cnt %d num_entries %u ===========\0".as_ptr()) as *const u8), hrs, min, sec, ms, (*(obj_info)).name, (*(obj_info)).obj_id, (*(obj_info)).sync_id, (*(obj_info)).state, (*(obj_info)).ref_cnt, num_entries);
 };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    __cam_generic_fence_dump_monitor_entries((*(obj_info)).monitor_entries, oldest_entry, num_entries);
    rc = __cam_generic_fence_get_monitor_entries_info((*(mon_data)).prev_monitor_head, (((&raw mut (oldest_entry))) as *mut u32), (((&raw mut (num_entries))) as *mut u32));
    if (rc) != 0 {
        return;
    }
    ktime_get_real_ts64((((&raw mut (current_ts))) as *mut timespec64));
    { let mut tmp: u64 = (((current_ts).tv_sec) as u64);
ms = (({ let __a: i64 = (current_ts).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
sec = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
min = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
{ let __v: u64 = (({ let mut __base: u32 = (((24 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64); hrs = __v; __v } };
    match (((*(obj_info)).fence_type) as i128) {
        1 => '__kf_sw_2: {
            { cam_print_log((3 as i32), (7 as i32), (3 as i32), ((b"cam_generic_fence_dump_monitor_array\0".as_ptr()) as *const u8), (258 as i32), ((b"======== %llu:%llu:%llu:%llu Dumping previous monitor information for sync obj %s, type %d, sync_id %d state %d remaining %d num_entries %u ===========\0".as_ptr()) as *const u8), hrs, min, sec, ms, (((&raw mut (*(mon_data)).prev_name)) as *mut u8), (*(mon_data)).prev_type, (*(mon_data)).prev_obj_id, (*(mon_data)).prev_state, (*(mon_data)).prev_remaining, num_entries);
 };
            break '__kf_sw_2;
        },
        2 => '__kf_sw_2: {
            { cam_print_log((3 as i32), (34 as i32), (3 as i32), ((b"cam_generic_fence_dump_monitor_array\0".as_ptr()) as *const u8), (265 as i32), ((b"======== %llu:%llu:%llu:%llu Dumping previous monitor information for dma obj %s, fd %d sync_id %d state %d num_entries %u ===========\0".as_ptr()) as *const u8), hrs, min, sec, ms, (((&raw mut (*(mon_data)).prev_name)) as *mut u8), (*(mon_data)).prev_obj_id, (*(mon_data)).prev_sync_id, (*(mon_data)).prev_state, num_entries);
 };
            break '__kf_sw_2;
        },
        3 => '__kf_sw_2: {
            { cam_print_log((3 as i32), (36 as i32), (3 as i32), ((b"cam_generic_fence_dump_monitor_array\0".as_ptr()) as *const u8), (272 as i32), ((b"======== %llu:%llu:%llu:%llu Dumping previous monitor information for synx obj %s, synx_id %d sync_id %d state %d num_entries %u ===========\0".as_ptr()) as *const u8), hrs, min, sec, ms, (((&raw mut (*(mon_data)).prev_name)) as *mut u8), (*(mon_data)).prev_obj_id, (*(mon_data)).prev_sync_id, (*(mon_data)).prev_state, num_entries);
 };
            break '__kf_sw_2;
        },
        _ => '__kf_sw_2: {
            break '__kf_sw_2;
        },
    }
    __cam_generic_fence_dump_monitor_entries((*(obj_info)).prev_monitor_entries, oldest_entry, num_entries);
}

// source line 283
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sync_dump_monitor_array(mut row: *mut sync_table_row) {
    let mut obj_info: cam_generic_fence_monitor_obj_info = core::mem::zeroed::<cam_generic_fence_monitor_obj_info>();
    if (((((!(!((*(sync_dev)).mon_data).is_null()))) || ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) })) != 0))))) || ((!(((*(((*((*(sync_dev)).mon_data).wrapping_offset(({ let __a: i32 = (*(row)).sync_id; let __b: i32 = (128 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = (*(row)).sync_id; let __b: i32 = (128 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))).prev_obj_id) != 0)))) {
        return;
    }
    (obj_info).name = (((&raw mut (*(row)).name)) as *mut u8);
    (obj_info).sync_type = (*(row)).r#type;
    (obj_info).obj_id = (*(row)).sync_id;
    (obj_info).state = (*(row)).state;
    (obj_info).remaining = (*(row)).remaining;
    (obj_info).ref_cnt = ((atomic_read((((((&raw mut (*(row)).ref_cnt)) as *mut atomic_t)) as *const atomic_t))) as u32);
    (obj_info).monitor_data = ((*((*(sync_dev)).mon_data).wrapping_offset(({ let __a: i32 = (*(row)).sync_id; let __b: i32 = (128 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = (*(row)).sync_id; let __b: i32 = (128 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize);
    (obj_info).fence_type = (((1 as i32)) as u32);
    (obj_info).monitor_entries = __cam_sync_get_monitor_entries((*(row)).sync_id);
    (obj_info).prev_monitor_entries = __cam_sync_get_prev_monitor_entries((*(row)).sync_id);
    cam_generic_fence_dump_monitor_array((((&raw mut (obj_info))) as *mut cam_generic_fence_monitor_obj_info));
}

// source line 307
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sync_util_find_and_set_empty_row(mut __loc_sync_dev: *mut sync_device, mut idx: *mut i64) -> i32 {
    let mut rc: i32 = (0 as i32);
    mutex_lock((((&raw mut (*(__loc_sync_dev)).table_lock)) as *mut mutex));
    (*(idx)) = ((find_first_zero_bit((((((&raw mut (*(__loc_sync_dev)).bitmap)) as *mut u64)) as *const u64), (((2048 as i32)) as u64))) as i64);
    if (((*(idx))) < ((((2048 as i32)) as i64))) {
        set_bit((*(idx)), (((((&raw mut (*(__loc_sync_dev)).bitmap)) as *mut u64)) as *mut u64));
    } else {
        rc = ((1 as i32)).wrapping_neg();
    }
    mutex_unlock((((&raw mut (*(__loc_sync_dev)).table_lock)) as *mut mutex));
    return rc;
}

// source line 326
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sync_init_row(mut table: *mut sync_table_row, mut idx: u32, mut name: *const u8, mut r#type: u32) -> i32 {
    let mut row: *mut sync_table_row = (table).wrapping_offset((idx) as isize);
    if (((((!(!(table).is_null()))) || (((idx) <= ((0 as u32)))))) || (((idx) >= ((((2048 as i32)) as u32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    sized_strscpy((((&raw mut (*(row)).name)) as *mut u8), name, (((63 as i32)) as u64));
    INIT_LIST_HEAD((((&raw mut (*(row)).parents_list)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (*(row)).children_list)) as *mut list_head));
    (*(row)).r#type = r#type;
    (*(row)).sync_id = ((idx) as i32);
    (*(row)).state = (((1 as i32)) as u32);
    (*(row)).remaining = (0 as u32);
    atomic_set((((&raw mut (*(row)).ref_cnt)) as *mut atomic_t), (0 as i32));
    init_completion((((&raw mut (*(row)).signaled)) as *mut completion));
    INIT_LIST_HEAD((((&raw mut (*(row)).callback_list)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (*(row)).user_payload_list)) as *mut list_head));
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        cam_generic_fence_update_monitor_array(((idx) as i32), (((&raw mut (*(sync_dev)).table_lock)) as *mut mutex), (*(sync_dev)).mon_data, (0 as u32));
    }
    { if core::hint::unlikely((((((debug_mdl) & ((128 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (7 as i32), (4 as i32), ((b"cam_sync_init_row\0".as_ptr()) as *const u8), (352 as i32), ((b"row name:%s sync_id:%i [idx:%u] row_state:%u \0".as_ptr()) as *const u8), (((&raw mut (*(row)).name)) as *mut u8), (*(row)).sync_id, idx, (*(row)).state);
 };
}
 };
    return (0 as i32);
}

// source line 357
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sync_init_group_object(mut table: *mut sync_table_row, mut idx: u32, mut sync_objs: *mut u32, mut num_objs: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut child_info: *mut sync_child_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_child_info);
    let mut parent_info: *mut sync_parent_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_parent_info);
    let mut row: *mut sync_table_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_table_row);
    let mut child_row: *mut sync_table_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_table_row);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_clean_children_info: {
        row = (table).wrapping_offset((idx) as isize);
        child_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_table_row);
        cam_sync_init_row(table, idx, ((b"merged_fence\0".as_ptr()) as *const u8), (((1 as i32)) as u32));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (num_objs))) { break '__kf_loop_1; }
                child_row = (table).wrapping_offset(((*(sync_objs).wrapping_offset((i) as isize))) as isize);
                spin_lock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset(((*(sync_objs).wrapping_offset((i) as isize))) as isize))) as *mut spinlock));
                if (((((*(child_row)).r#type) == ((((1 as i32)) as u32)))) || ((((*(child_row)).state) == ((0 as u32))))) {
                    spin_unlock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset(((*(sync_objs).wrapping_offset((i) as isize))) as isize))) as *mut spinlock));
                    { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_init_group_object\0".as_ptr()) as *const u8), (386 as i32), ((b"Invalid child fence:%i state:%u type:%u\0".as_ptr()) as *const u8), (*(child_row)).sync_id, (*(child_row)).state, (*(child_row)).r#type);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_clean_children_info;
                }
                if (((((*(child_row)).state) == ((((3 as i32)) as u32)))) || ((((*(child_row)).state) == ((((4 as i32)) as u32))))) {
                    (*(row)).state = (*(child_row)).state;
                    spin_unlock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset(((*(sync_objs).wrapping_offset((i) as isize))) as isize))) as *mut spinlock));
                    continue '__kf_loop_1;
                }
                if (((*(child_row)).state) != ((((1 as i32)) as u32))) {
                    spin_unlock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset(((*(sync_objs).wrapping_offset((i) as isize))) as isize))) as *mut spinlock));
                    continue '__kf_loop_1;
                }
                { let __lp = ((&raw mut (*(row)).remaining)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                child_info = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((24u64), (2080 as u32), ((b"cam_sync_init_group_object\0".as_ptr()) as *const u8), (406 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((24u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (2336 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((24u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (2336 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut sync_child_info);
                if (!(!(child_info).is_null())) {
                    spin_unlock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset(((*(sync_objs).wrapping_offset((i) as isize))) as isize))) as *mut spinlock));
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_clean_children_info;
                }
                (*(child_info)).sync_id = (((*(sync_objs).wrapping_offset((i) as isize))) as i32);
                list_add_tail((((&raw mut (*(child_info)).list)) as *mut list_head), (((&raw mut (*(row)).children_list)) as *mut list_head));
                parent_info = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((24u64), (2080 as u32), ((b"cam_sync_init_group_object\0".as_ptr()) as *const u8), (416 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((24u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (2336 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((24u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (2336 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } } })) as *mut sync_parent_info);
                if (!(!(parent_info).is_null())) {
                    spin_unlock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset(((*(sync_objs).wrapping_offset((i) as isize))) as isize))) as *mut spinlock));
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_clean_children_info;
                }
                (*(parent_info)).sync_id = ((idx) as i32);
                list_add_tail((((&raw mut (*(parent_info)).list)) as *mut list_head), (((&raw mut (*(child_row)).parents_list)) as *mut list_head));
                spin_unlock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset(((*(sync_objs).wrapping_offset((i) as isize))) as isize))) as *mut spinlock));
            }
        }
        if (!(((*(row)).remaining) != 0)) {
            if (((((*(row)).state) != ((((3 as i32)) as u32)))) && ((((*(row)).state) != ((((4 as i32)) as u32))))) {
                (*(row)).state = (((2 as i32)) as u32);
            }
            complete_all((((&raw mut (*(row)).signaled)) as *mut completion));
        }
        return (0 as i32);
    } // label: clean_children_info
    (*(row)).state = (0 as u32);
    {
        i = ((i).wrapping_sub((1 as i32)));
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((i) >= ((0 as i32)))) { break '__kf_loop_2; }
            spin_lock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset(((*(sync_objs).wrapping_offset((i) as isize))) as isize))) as *mut spinlock));
            child_row = (table).wrapping_offset(((*(sync_objs).wrapping_offset((i) as isize))) as isize);
            cam_sync_util_cleanup_parents_list(child_row, (0 as u32), idx);
            spin_unlock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset(((*(sync_objs).wrapping_offset((i) as isize))) as isize))) as *mut spinlock));
        }
    }
    cam_sync_util_cleanup_children_list(row, (((1 as i32)) as u32), (0 as u32));
    return rc;
    0 as i32
}

// source line 450
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sync_deinit_object(mut table: *mut sync_table_row, mut idx: u32, mut check_for_dma_release: *mut cam_sync_check_for_dma_release, mut check_for_synx_release: *mut cam_sync_check_for_synx_release) -> i32 {
    let mut row: *mut sync_table_row = (table).wrapping_offset((idx) as isize);
    let mut child_info: *mut sync_child_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_child_info);
    let mut temp_child: *mut sync_child_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_child_info);
    let mut sync_cb: *mut sync_callback_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_callback_info);
    let mut temp_cb: *mut sync_callback_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_callback_info);
    let mut parent_info: *mut sync_parent_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_parent_info);
    let mut temp_parent: *mut sync_parent_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_parent_info);
    let mut upayload_info: *mut sync_user_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_user_payload);
    let mut temp_upayload: *mut sync_user_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_user_payload);
    let mut child_row: *mut sync_table_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_table_row);
    let mut parent_row: *mut sync_table_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_table_row);
    let mut temp_child_list: list_head = core::mem::zeroed::<list_head>();
    let mut temp_parent_list: list_head = core::mem::zeroed::<list_head>();
    if (((((!(!(table).is_null()))) || (((idx) <= ((0 as u32)))))) || (((idx) >= ((((2048 as i32)) as u32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((128 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (7 as i32), (4 as i32), ((b"cam_sync_deinit_object\0".as_ptr()) as *const u8), (467 as i32), ((b"row name:%s sync_id:%i [idx:%u] row_state:%u\0".as_ptr()) as *const u8), (((&raw mut (*(row)).name)) as *mut u8), (*(row)).sync_id, idx, (*(row)).state);
 };
}
 };
    spin_lock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((idx) as isize))) as *mut spinlock));
    if (((*(row)).state) == ((0 as u32))) {
        spin_unlock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((idx) as isize))) as *mut spinlock));
        { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_deinit_object\0".as_ptr()) as *const u8), (475 as i32), ((b"Error: accessing an uninitialized sync obj: idx = %d name = %s\0".as_ptr()) as *const u8), idx, (((&raw mut (*(row)).name)) as *mut u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(row)).state) == ((((1 as i32)) as u32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((128 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (7 as i32), (4 as i32), ((b"cam_sync_deinit_object\0".as_ptr()) as *const u8), (482 as i32), ((b"Destroying an active sync object name:%s id:%i\0".as_ptr()) as *const u8), (((&raw mut (*(row)).name)) as *mut u8), (*(row)).sync_id);
 };
}
 };
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        cam_generic_fence_update_monitor_array(((idx) as i32), (((&raw mut (*(sync_dev)).table_lock)) as *mut mutex), (*(sync_dev)).mon_data, (((7 as i32)) as u32));
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((17 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((17 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
            cam_sync_dump_monitor_array(row);
        }
        __cam_sync_save_previous_monitor_data(row);
    }
    (*(row)).state = (0 as u32);
    INIT_LIST_HEAD((((&raw mut (temp_child_list))) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (temp_parent_list))) as *mut list_head));
    {
        { { let __v: *mut sync_child_info = { {
}
((((((((*((((&raw mut (*(row)).children_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sync_child_info) }; child_info = __v; __v }; { let __v: *mut sync_child_info = { {
}
(((((((((*(child_info)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sync_child_info) }; temp_child = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut sync_child_info = temp_child; child_info = __v; __v }; { let __v: *mut sync_child_info = { {
}
(((((((((*(temp_child)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sync_child_info) }; temp_child = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(child_info)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(row)).children_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(child_info)).sync_id) <= ((0 as i32))) {
                continue '__kf_loop_1;
            }
            list_del_init((((&raw mut (*(child_info)).list)) as *mut list_head));
            list_add_tail((((&raw mut (*(child_info)).list)) as *mut list_head), (((&raw mut (temp_child_list))) as *mut list_head));
        }
    }
    {
        { { let __v: *mut sync_parent_info = { {
}
((((((((*((((&raw mut (*(row)).parents_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sync_parent_info) }; parent_info = __v; __v }; { let __v: *mut sync_parent_info = { {
}
(((((((((*(parent_info)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sync_parent_info) }; temp_parent = __v; __v } };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut sync_parent_info = temp_parent; parent_info = __v; __v }; { let __v: *mut sync_parent_info = { {
}
(((((((((*(temp_parent)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sync_parent_info) }; temp_parent = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(parent_info)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(row)).parents_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            if (((*(parent_info)).sync_id) <= ((0 as i32))) {
                continue '__kf_loop_2;
            }
            list_del_init((((&raw mut (*(parent_info)).list)) as *mut list_head));
            list_add_tail((((&raw mut (*(parent_info)).list)) as *mut list_head), (((&raw mut (temp_parent_list))) as *mut list_head));
        }
    }
    spin_unlock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((idx) as isize))) as *mut spinlock));
    '__kf_loop_3: while (!((list_empty((((((&raw mut (temp_child_list))) as *mut list_head)) as *const list_head))) != 0)) {
        child_info = { {
}
((((((((*((((&raw mut (temp_child_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sync_child_info) };
        child_row = ((*(sync_dev)).sync_table).wrapping_offset(((*(child_info)).sync_id) as isize);
        spin_lock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset(((*(child_info)).sync_id) as isize))) as *mut spinlock));
        if (((*(child_row)).state) == ((0 as u32))) {
            list_del_init((((&raw mut (*(child_info)).list)) as *mut list_head));
            spin_unlock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset(((*(child_info)).sync_id) as isize))) as *mut spinlock));
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((child_info) as *const core::ffi::c_void)); } } else { { kvfree(((child_info) as *const core::ffi::c_void)); } });
            continue '__kf_loop_3;
        }
        if (((*(child_row)).state) == ((((1 as i32)) as u32))) {
            { if core::hint::unlikely((((((debug_mdl) & ((128 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (7 as i32), (4 as i32), ((b"cam_sync_deinit_object\0".as_ptr()) as *const u8), (539 as i32), ((b"Warning: destroying active child sync obj = %s[%d]\0".as_ptr()) as *const u8), (((&raw mut (*(child_row)).name)) as *mut u8), (*(child_info)).sync_id);
 };
}
 };
        }
        cam_sync_util_cleanup_parents_list(child_row, (0 as u32), idx);
        list_del_init((((&raw mut (*(child_info)).list)) as *mut list_head));
        spin_unlock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset(((*(child_info)).sync_id) as isize))) as *mut spinlock));
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((child_info) as *const core::ffi::c_void)); } } else { { kvfree(((child_info) as *const core::ffi::c_void)); } });
    }
    '__kf_loop_4: while (!((list_empty((((((&raw mut (temp_parent_list))) as *mut list_head)) as *const list_head))) != 0)) {
        parent_info = { {
}
((((((((*((((&raw mut (temp_parent_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sync_parent_info) };
        parent_row = ((*(sync_dev)).sync_table).wrapping_offset(((*(parent_info)).sync_id) as isize);
        spin_lock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset(((*(parent_info)).sync_id) as isize))) as *mut spinlock));
        if (((*(parent_row)).state) == ((0 as u32))) {
            list_del_init((((&raw mut (*(parent_info)).list)) as *mut list_head));
            spin_unlock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset(((*(parent_info)).sync_id) as isize))) as *mut spinlock));
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((parent_info) as *const core::ffi::c_void)); } } else { { kvfree(((parent_info) as *const core::ffi::c_void)); } });
            continue '__kf_loop_4;
        }
        if (((*(parent_row)).state) == ((((1 as i32)) as u32))) {
            { if core::hint::unlikely((((((debug_mdl) & ((128 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (7 as i32), (4 as i32), ((b"cam_sync_deinit_object\0".as_ptr()) as *const u8), (569 as i32), ((b"Warning: destroying active parent sync obj = %s[%d]\0".as_ptr()) as *const u8), (((&raw mut (*(parent_row)).name)) as *mut u8), (*(parent_info)).sync_id);
 };
}
 };
        }
        cam_sync_util_cleanup_children_list(parent_row, (0 as u32), idx);
        list_del_init((((&raw mut (*(parent_info)).list)) as *mut list_head));
        spin_unlock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset(((*(parent_info)).sync_id) as isize))) as *mut spinlock));
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((parent_info) as *const core::ffi::c_void)); } } else { { kvfree(((parent_info) as *const core::ffi::c_void)); } });
    }
    spin_lock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((idx) as isize))) as *mut spinlock));
    {
        { { let __v: *mut sync_user_payload = { {
}
((((((((*((((&raw mut (*(row)).user_payload_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sync_user_payload) }; upayload_info = __v; __v }; { let __v: *mut sync_user_payload = { {
}
(((((((((*(upayload_info)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sync_user_payload) }; temp_upayload = __v; __v } };
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { { let __v: *mut sync_user_payload = temp_upayload; upayload_info = __v; __v }; { let __v: *mut sync_user_payload = { {
}
(((((((((*(temp_upayload)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sync_user_payload) }; temp_upayload = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(upayload_info)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(row)).user_payload_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_5; }
            list_del_init((((&raw mut (*(upayload_info)).list)) as *mut list_head));
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((upayload_info) as *const core::ffi::c_void)); } } else { { kvfree(((upayload_info) as *const core::ffi::c_void)); } });
        }
    }
    {
        { { let __v: *mut sync_callback_info = { {
}
((((((((*((((&raw mut (*(row)).callback_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sync_callback_info) }; sync_cb = __v; __v }; { let __v: *mut sync_callback_info = { {
}
(((((((((*(sync_cb)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sync_callback_info) }; temp_cb = __v; __v } };
        let mut __kf_first_6: bool = true;
        '__kf_loop_6: loop {
            if __kf_first_6 { __kf_first_6 = false; } else { { { let __v: *mut sync_callback_info = temp_cb; sync_cb = __v; __v }; { let __v: *mut sync_callback_info = { {
}
(((((((((*(temp_cb)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sync_callback_info) }; temp_cb = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(sync_cb)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(row)).callback_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_6; }
            list_del_init((((&raw mut (*(sync_cb)).list)) as *mut list_head));
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((sync_cb) as *const core::ffi::c_void)); } } else { { kvfree(((sync_cb) as *const core::ffi::c_void)); } });
        }
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(row)).ext_fence_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(row)).ext_fence_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(row)).ext_fence_mask)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        cam_dma_fence_get_put_ref(((0 as i32)) != 0, ((*(row)).dma_fence_info).dma_fence_row_idx, (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence));
        if !(check_for_dma_release).is_null() {
            if ((((*(row)).dma_fence_info).dma_fence_fd) == ((*(check_for_dma_release)).dma_fence_fd)) {
                (*(check_for_dma_release)).sync_created_with_dma = ((*(row)).dma_fence_info).sync_created_with_dma;
                (*(check_for_dma_release)).dma_fence_row_idx = ((*(row)).dma_fence_info).dma_fence_row_idx;
            }
        }
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(row)).ext_fence_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*(row)).ext_fence_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*(row)).ext_fence_mask)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        if !(check_for_synx_release).is_null() {
            if ((((*(row)).synx_obj_info).synx_obj) == ((((*(check_for_synx_release)).synx_obj) as u32))) {
                (*(check_for_synx_release)).synx_obj_row_idx = ((*(row)).synx_obj_info).synx_obj_row_idx;
                (*(check_for_synx_release)).sync_created_with_synx = ((*(row)).synx_obj_info).sync_created_with_synx;
            }
        }
    }
    memset(((row) as *mut core::ffi::c_void), (0 as i32), (216u64));
    clear_bit(((idx) as i64), (((((&raw mut (*(sync_dev)).bitmap)) as *mut u64)) as *mut u64));
    INIT_LIST_HEAD((((&raw mut (*(row)).callback_list)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (*(row)).parents_list)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (*(row)).children_list)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (*(row)).user_payload_list)) as *mut list_head));
    spin_unlock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((idx) as isize))) as *mut spinlock));
    return (0 as i32);
}

// source line 632
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sync_util_cb_dispatch(mut cb_dispatch_work: *mut work_struct) {
    let mut cb_info: *mut sync_callback_info = { {
}
(((((((cb_dispatch_work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sync_callback_info) };
    let mut sync_data: Option<unsafe extern "C" fn(i32, i32, *mut core::ffi::c_void)> = (*(cb_info)).callback_func;
    let mut cb: *mut core::ffi::c_void = ((match ((*(cb_info)).callback_func) { Some(__f) => __f as usize, None => 0usize }) as *mut core::ffi::c_void);
    cam_common_util_thread_switch_delay_detect(((b"cam_sync_workq\0".as_ptr()) as *mut u8), ((b"schedule\0".as_ptr()) as *const u8), cb, (*(cb_info)).workq_scheduled_ts, (((5 as i32)) as u32));
    ((sync_data).unwrap_unchecked())((*(cb_info)).sync_obj, (*(cb_info)).status, (*(cb_info)).cb_data);
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((cb_info) as *const core::ffi::c_void)); } } else { { kvfree(((cb_info) as *const core::ffi::c_void)); } });
}

// source line 649
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sync_util_dispatch_signaled_cb(mut sync_obj: i32, mut status: u32, mut event_cause: u32) {
    let mut sync_cb: *mut sync_callback_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_callback_info);
    let mut payload_info: *mut sync_user_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_user_payload);
    let mut temp_sync_cb: *mut sync_callback_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_callback_info);
    let mut signalable_row: *mut sync_table_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_table_row);
    let mut temp_payload_info: *mut sync_user_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_user_payload);
    signalable_row = ((*(sync_dev)).sync_table).wrapping_offset((sync_obj) as isize);
    if (((*(signalable_row)).state) == ((0 as u32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((128 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (7 as i32), (4 as i32), ((b"cam_sync_util_dispatch_signaled_cb\0".as_ptr()) as *const u8), (662 as i32), ((b"Accessing invalid sync object:%s[%i]\0".as_ptr()) as *const u8), (((&raw mut (*(signalable_row)).name)) as *mut u8), sync_obj);
 };
}
 };
        return;
    }
    {
        { { let __v: *mut sync_callback_info = { {
}
((((((((*((((&raw mut (*(signalable_row)).callback_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sync_callback_info) }; sync_cb = __v; __v }; { let __v: *mut sync_callback_info = { {
}
(((((((((*(sync_cb)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sync_callback_info) }; temp_sync_cb = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut sync_callback_info = temp_sync_cb; sync_cb = __v; __v }; { let __v: *mut sync_callback_info = { {
}
(((((((((*(temp_sync_cb)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sync_callback_info) }; temp_sync_cb = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(sync_cb)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(signalable_row)).callback_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            (*(sync_cb)).status = ((status) as i32);
            list_del_init((((&raw mut (*(sync_cb)).list)) as *mut list_head));
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
                cam_generic_fence_update_monitor_array(sync_obj, (((&raw mut (*(sync_dev)).table_lock)) as *mut mutex), (*(sync_dev)).mon_data, (((5 as i32)) as u32));
            }
            queue_work((*(sync_dev)).work_queue, (((&raw mut (*(sync_cb)).cb_dispatch_work)) as *mut work_struct));
        }
    }
    {
        { { let __v: *mut sync_user_payload = { {
}
((((((((*((((&raw mut (*(signalable_row)).user_payload_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sync_user_payload) }; payload_info = __v; __v }; { let __v: *mut sync_user_payload = { {
}
(((((((((*(payload_info)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sync_user_payload) }; temp_payload_info = __v; __v } };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut sync_user_payload = temp_payload_info; payload_info = __v; __v }; { let __v: *mut sync_user_payload = { {
}
(((((((((*(temp_payload_info)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sync_user_payload) }; temp_payload_info = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(payload_info)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(signalable_row)).user_payload_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            spin_lock_bh((((&raw mut (*(sync_dev)).cam_sync_eventq_lock)) as *mut spinlock));
            if (!(!((*(sync_dev)).cam_sync_eventq).is_null())) {
                spin_unlock_bh((((&raw mut (*(sync_dev)).cam_sync_eventq_lock)) as *mut spinlock));
                break '__kf_loop_2;
            }
            spin_unlock_bh((((&raw mut (*(sync_dev)).cam_sync_eventq_lock)) as *mut spinlock));
            cam_sync_util_send_v4l2_event((0 as u32), ((sync_obj) as u32), ((status) as i32), (((((&raw mut (*(payload_info)).payload_data)) as *mut u64)) as *mut core::ffi::c_void), (((16 as u64)) as i32), event_cause);
            list_del_init((((&raw mut (*(payload_info)).list)) as *mut list_head));
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
                cam_generic_fence_update_monitor_array(sync_obj, (((&raw mut (*(sync_dev)).table_lock)) as *mut mutex), (*(sync_dev)).mon_data, (((5 as i32)) as u32));
            }
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((payload_info) as *const core::ffi::c_void)); } } else { { kvfree(((payload_info) as *const core::ffi::c_void)); } });
        }
    }
    complete_all((((&raw mut (*(signalable_row)).signaled)) as *mut completion));
}

// source line 720
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sync_util_send_v4l2_event(mut id: u32, mut sync_obj: u32, mut status: i32, mut payload: *mut core::ffi::c_void, mut len: i32, mut event_cause: u32) {
    let mut event: v4l2_event = core::mem::zeroed::<v4l2_event>();
    let mut payload_data: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    if (((*(sync_dev)).version) == ((((134217729 as i32)) as u32))) {
        let mut ev_header: *mut cam_sync_ev_header_v2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sync_ev_header_v2);
        (event).id = id;
        (event).r#type = (((134217729 as i32)) as u32);
        ev_header = (((((&raw mut ((event).u).data)) as *mut u8)) as *mut cam_sync_ev_header_v2);
        (*(ev_header)).sync_obj = ((sync_obj) as i32);
        (*(ev_header)).status = status;
        (*(ev_header)).version = (*(sync_dev)).version;
        (*((((&raw mut (*(ev_header)).evt_param)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = event_cause;
        payload_data = ((((((&raw mut ((event).u).data)) as *mut u8)).wrapping_offset(((44u64)) as isize)) as *mut u64);
    } else {
        let mut ev_header: *mut cam_sync_ev_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sync_ev_header);
        (event).id = id;
        (event).r#type = (((134217728 as i32)) as u32);
        ev_header = (((((&raw mut ((event).u).data)) as *mut u8)) as *mut cam_sync_ev_header);
        (*(ev_header)).sync_obj = ((sync_obj) as i32);
        (*(ev_header)).status = status;
        payload_data = ((((((&raw mut ((event).u).data)) as *mut u8)).wrapping_offset(((8u64)) as isize)) as *mut u64);
    }
    memcpy(((payload_data) as *mut core::ffi::c_void), ((payload) as *const core::ffi::c_void), ((len) as u64));
    v4l2_event_queue((*(sync_dev)).vdev, (((((&raw mut (event))) as *mut v4l2_event)) as *const v4l2_event));
    { if core::hint::unlikely((((((debug_mdl) & ((128 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (7 as i32), (4 as i32), ((b"cam_sync_util_send_v4l2_event\0".as_ptr()) as *const u8), (758 as i32), ((b"send v4l2 event version %d for sync_obj :%d\0".as_ptr()) as *const u8), (*(sync_dev)).version, sync_obj);
 };
}
 };
}

// source line 761
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sync_util_update_parent_state(mut parent_row: *mut sync_table_row, mut new_state: i32) -> i32 {
    let mut rc: i32 = (0 as i32);
    match (((*(parent_row)).state) as i128) {
        1 | 2 => '__kf_sw_1: {
            (*(parent_row)).state = ((new_state) as u32);
            break '__kf_sw_1;
        },
        3 | 4 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            rc = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 785
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sync_util_cleanup_children_list(mut row: *mut sync_table_row, mut list_clean_type: u32, mut sync_obj: u32) {
    let mut child_info: *mut sync_child_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_child_info);
    let mut temp_child_info: *mut sync_child_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_child_info);
    let mut curr_sync_obj: u32 = 0 as u32;
    {
        { { let __v: *mut sync_child_info = { {
}
((((((((*((((&raw mut (*(row)).children_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sync_child_info) }; child_info = __v; __v }; { let __v: *mut sync_child_info = { {
}
(((((((((*(child_info)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sync_child_info) }; temp_child_info = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut sync_child_info = temp_child_info; child_info = __v; __v }; { let __v: *mut sync_child_info = { {
}
(((((((((*(temp_child_info)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sync_child_info) }; temp_child_info = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(child_info)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(row)).children_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((((list_clean_type) == ((0 as u32)))) && ((((((*(child_info)).sync_id) as u32)) != (sync_obj)))) {
                continue '__kf_loop_1;
            }
            curr_sync_obj = (((*(child_info)).sync_id) as u32);
            list_del_init((((&raw mut (*(child_info)).list)) as *mut list_head));
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((child_info) as *const core::ffi::c_void)); } } else { { kvfree(((child_info) as *const core::ffi::c_void)); } });
            if ((((list_clean_type) == ((0 as u32)))) && (((curr_sync_obj) == (sync_obj)))) {
                break '__kf_loop_1;
            }
        }
    }
}

// source line 808
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sync_util_cleanup_parents_list(mut row: *mut sync_table_row, mut list_clean_type: u32, mut sync_obj: u32) {
    let mut parent_info: *mut sync_parent_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_parent_info);
    let mut temp_parent_info: *mut sync_parent_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_parent_info);
    let mut curr_sync_obj: u32 = 0 as u32;
    {
        { { let __v: *mut sync_parent_info = { {
}
((((((((*((((&raw mut (*(row)).parents_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sync_parent_info) }; parent_info = __v; __v }; { let __v: *mut sync_parent_info = { {
}
(((((((((*(parent_info)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sync_parent_info) }; temp_parent_info = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut sync_parent_info = temp_parent_info; parent_info = __v; __v }; { let __v: *mut sync_parent_info = { {
}
(((((((((*(temp_parent_info)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sync_parent_info) }; temp_parent_info = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(parent_info)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(row)).parents_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((((list_clean_type) == ((0 as u32)))) && ((((((*(parent_info)).sync_id) as u32)) != (sync_obj)))) {
                continue '__kf_loop_1;
            }
            curr_sync_obj = (((*(parent_info)).sync_id) as u32);
            list_del_init((((&raw mut (*(parent_info)).list)) as *mut list_head));
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((parent_info) as *const core::ffi::c_void)); } } else { { kvfree(((parent_info) as *const core::ffi::c_void)); } });
            if ((((list_clean_type) == ((0 as u32)))) && (((curr_sync_obj) == (sync_obj)))) {
                break '__kf_loop_1;
            }
        }
    }
}

