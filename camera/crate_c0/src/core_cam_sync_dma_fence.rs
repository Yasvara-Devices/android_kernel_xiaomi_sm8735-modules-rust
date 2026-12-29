// ===========================================================================
// LAYER 1: Module Core Logic — cam_sync_dma_fence
// Source: qcom/opensource/camera-kernel/drivers/cam_sync/cam_sync_dma_fence.c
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
    pub static mut g_cam_dma_fence_seq_no: atomic64_t = unsafe { core::mem::zeroed() };
    pub static mut g_cam_dma_fence_dev: *mut cam_dma_fence_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_fence_device);
    pub static mut cam_sync_dma_fence_ops: dma_fence_ops = unsafe { { let mut __init: dma_fence_ops = core::mem::zeroed();
__init.enable_signaling = Some(__cam_dma_fence_enable_signaling);
__init.get_driver_name = Some(__cam_dma_fence_get_driver_name);
__init.get_timeline_name = Some(__cam_dma_fence_get_driver_name);
__init.release = Some(__cam_dma_fence_free);
__init } };
}
use __globals::g_cam_dma_fence_seq_no;
use __globals::g_cam_dma_fence_dev;
use __globals::cam_sync_dma_fence_ops;

// source line 43
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __cam_dma_fence_enable_signaling(mut fence: *mut dma_fence) -> bool {
    return ((1 as i32)) != 0;
}

// source line 49
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __cam_dma_fence_get_driver_name(mut fence: *mut dma_fence) -> *const u8 {
    return ((b"Camera DMA fence driver\0".as_ptr()) as *const u8);
}

// source line 55
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __cam_dma_fence_free(mut fence: *mut dma_fence) {
    { if core::hint::unlikely((((((debug_mdl) & ((17179869184 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (34 as i32), (4 as i32), ((b"__cam_dma_fence_free\0".as_ptr()) as *const u8), (59 as i32), ((b"Free memory for dma fence context: %llu seqno: %llu\0".as_ptr()) as *const u8), (*(fence)).context, (*(fence)).seqno);
 };
}
 };
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(fence)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(fence)).extern_lock) as *const core::ffi::c_void)); } } else { { kvfree((((*(fence)).extern_lock) as *const core::ffi::c_void)); } });
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((fence) as *const core::ffi::c_void)); } } else { { kvfree(((fence) as *const core::ffi::c_void)); } });
}

// source line 73
#[inline(always)]
unsafe extern "C" fn __cam_dma_fence_get_monitor_entries(mut idx: i32) -> *mut cam_generic_fence_monitor_entry {
    let mut monitor_data: *mut cam_generic_fence_monitor_data = ((*((*(g_cam_dma_fence_dev)).monitor_data).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (128 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (128 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize);
    if (*(monitor_data)).swap_monitor_entries {
        return (((&raw mut (*(monitor_data)).prev_monitor_entries)) as *mut cam_generic_fence_monitor_entry);
    } else {
        return (((&raw mut (*(monitor_data)).monitor_entries)) as *mut cam_generic_fence_monitor_entry);
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_monitor_entry)
}

// source line 85
#[inline(always)]
unsafe extern "C" fn __cam_dma_fence_get_prev_monitor_entries(mut idx: i32) -> *mut cam_generic_fence_monitor_entry {
    let mut monitor_data: *mut cam_generic_fence_monitor_data = ((*((*(g_cam_dma_fence_dev)).monitor_data).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (128 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (128 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize);
    if (*(monitor_data)).swap_monitor_entries {
        return (((&raw mut (*(monitor_data)).monitor_entries)) as *mut cam_generic_fence_monitor_entry);
    } else {
        return (((&raw mut (*(monitor_data)).prev_monitor_entries)) as *mut cam_generic_fence_monitor_entry);
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_monitor_entry)
}

// source line 96
unsafe extern "C" fn __cam_dma_fence_print_table() {
    let mut i: i32 = 0 as i32;
    let mut row: *mut cam_dma_fence_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_fence_row);
    let mut fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    {
        i = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((128 as i32)))) { break '__kf_loop_1; }
            spin_lock_bh((((((((&raw mut (*(g_cam_dma_fence_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((i) as isize))) as *mut spinlock));
            row = (((((((&raw mut (*(g_cam_dma_fence_dev)).rows)) as *mut cam_dma_fence_row)).wrapping_offset((i) as isize))) as *mut cam_dma_fence_row);
            if (((*(row)).state) == ((0 as u32))) {
                spin_unlock_bh((((((((&raw mut (*(g_cam_dma_fence_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((i) as isize))) as *mut spinlock));
                return;
            }
            fence = (*(row)).fence;
            { cam_print_log((3 as i32), (34 as i32), (3 as i32), ((b"__cam_dma_fence_print_table\0".as_ptr()) as *const u8), (116 as i32), ((b"Idx: %d seqno: %llu name: %s state: %d\0".as_ptr()) as *const u8), i, (*(fence)).seqno, (((&raw mut (*(row)).name)) as *mut u8), (*(row)).state);
 };
            spin_unlock_bh((((((((&raw mut (*(g_cam_dma_fence_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((i) as isize))) as *mut spinlock));
        }
    }
}

// source line 121
unsafe extern "C" fn __cam_dma_fence_find_free_idx(mut idx: *mut u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut bit: bool = false;
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            (*(idx)) = ((find_first_zero_bit((((((&raw mut (*(g_cam_dma_fence_dev)).bitmap)) as *mut u64)) as *const u64), (((128 as i32)) as u64))) as u32);
            if (((*(idx))) >= ((((128 as i32)) as u32))) {
                rc = ((12 as i32)).wrapping_neg();
                break '__kf_loop_1;
            }
            bit = test_and_set_bit((((*(idx))) as i64), (((((&raw mut (*(g_cam_dma_fence_dev)).bitmap)) as *mut u64)) as *mut u64));
        }
        if !(bit) { break '__kf_loop_1; }
    }
    if (rc) != 0 {
        { cam_print_log((3 as i32), (34 as i32), (1 as i32), ((b"__cam_dma_fence_find_free_idx\0".as_ptr()) as *const u8), (137 as i32), ((b"No free idx, printing dma fence table......\0".as_ptr()) as *const u8));
 };
        __cam_dma_fence_print_table();
    }
    return rc;
}

// source line 144
unsafe extern "C" fn __cam_dma_fence_find_fence_in_table(mut fd: i32, mut idx: *mut i32) -> *mut dma_fence {
    let mut i: i32 = 0 as i32;
    let mut fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    let mut row: *mut cam_dma_fence_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_fence_row);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((128 as i32)))) { break '__kf_loop_1; }
            spin_lock_bh((((((((&raw mut (*(g_cam_dma_fence_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((i) as isize))) as *mut spinlock));
            row = (((((((&raw mut (*(g_cam_dma_fence_dev)).rows)) as *mut cam_dma_fence_row)).wrapping_offset((i) as isize))) as *mut cam_dma_fence_row);
            if (((((*(row)).state) != ((0 as u32)))) && ((((*(row)).fd) == (fd)))) {
                (*(idx)) = i;
                fence = (*(row)).fence;
                spin_unlock_bh((((((((&raw mut (*(g_cam_dma_fence_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((i) as isize))) as *mut spinlock));
                break '__kf_loop_1;
            }
            spin_unlock_bh((((((((&raw mut (*(g_cam_dma_fence_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((i) as isize))) as *mut spinlock));
        }
    }
    return fence;
}

// source line 167
unsafe extern "C" fn __cam_dma_fence_init_row(mut name: *const u8, mut dma_fence: *mut dma_fence, mut fd: i32, mut idx: u32, mut ext_dma_fence: bool) {
    let mut row: *mut cam_dma_fence_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_fence_row);
    spin_lock_bh((((((((&raw mut (*(g_cam_dma_fence_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((idx) as isize))) as *mut spinlock));
    row = (((((((&raw mut (*(g_cam_dma_fence_dev)).rows)) as *mut cam_dma_fence_row)).wrapping_offset((idx) as isize))) as *mut cam_dma_fence_row);
    (*(row)).fence = dma_fence;
    (*(row)).fd = fd;
    (*(row)).state = (((1 as i32)) as u32);
    (*(row)).ext_dma_fence = ext_dma_fence;
    sized_strscpy((((&raw mut (*(row)).name)) as *mut u8), name, (((128 as i32)) as u64));
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        cam_generic_fence_update_monitor_array(((idx) as i32), (((&raw mut (*(g_cam_dma_fence_dev)).dev_lock)) as *mut mutex), (*(g_cam_dma_fence_dev)).monitor_data, (0 as u32));
    }
    spin_unlock_bh((((((((&raw mut (*(g_cam_dma_fence_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((idx) as isize))) as *mut spinlock));
}

// source line 189
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __cam_dma_fence_signal_cb(mut fence: *mut dma_fence, mut cb: *mut dma_fence_cb) {
    let mut signal_sync_obj: cam_dma_fence_signal_sync_obj = core::mem::zeroed::<cam_dma_fence_signal_sync_obj>();
    let mut dma_fence_row: *mut cam_dma_fence_row = { {
}
(((((((cb) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_dma_fence_row) };
    let mut idx: u32 = 0 as u32;
    if (((*(dma_fence_row)).state) == ((0 as u32))) {
        { cam_print_log((3 as i32), (34 as i32), (1 as i32), ((b"__cam_dma_fence_signal_cb\0".as_ptr()) as *const u8), (199 as i32), ((b"dma fence seqno: %llu is in invalid state: %d\0".as_ptr()) as *const u8), (*(fence)).seqno, (*(dma_fence_row)).state);
 };
        return;
    }
    if (*(dma_fence_row)).sync_signal_dma {
        return;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((17179869184 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (34 as i32), (4 as i32), ((b"__cam_dma_fence_signal_cb\0".as_ptr()) as *const u8), (208 as i32), ((b"dma fence seqno: %llu fd: %d signaled, signal sync obj: %d\0".as_ptr()) as *const u8), (*(fence)).seqno, (*(dma_fence_row)).fd, (*(dma_fence_row)).sync_obj);
 };
}
 };
    if ((((((*(dma_fence_row)).cb_registered_for_sync) as i32)) != 0) && (((*(dma_fence_row)).sync_cb).is_some())) {
        (signal_sync_obj).fd = (*(dma_fence_row)).fd;
        (signal_sync_obj).status = dma_fence_get_status_locked(fence);
        (*(dma_fence_row)).state = (((2 as i32)) as u32);
        (((*(dma_fence_row)).sync_cb).unwrap_unchecked())((*(dma_fence_row)).sync_obj, (((&raw mut (signal_sync_obj))) as *mut cam_dma_fence_signal_sync_obj));
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
            __cam_dma_fence_find_fence_in_table((*(dma_fence_row)).fd, (((((&raw mut (idx))) as *mut u32)) as *mut i32));
            cam_generic_fence_update_monitor_array(((idx) as i32), (((&raw mut (*(g_cam_dma_fence_dev)).dev_lock)) as *mut mutex), (*(g_cam_dma_fence_dev)).monitor_data, (((5 as i32)) as u32));
        }
    }
}

// source line 230
unsafe extern "C" fn __cam_dma_fence_dump_monitor_array(mut dma_row_idx: i32) {
    let mut fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    let mut obj_info: cam_generic_fence_monitor_obj_info = core::mem::zeroed::<cam_generic_fence_monitor_obj_info>();
    let mut row: *mut cam_dma_fence_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_fence_row);
    if (((!(!((*(g_cam_dma_fence_dev)).monitor_data).is_null()))) || ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
        return;
    }
    if (!(((*(((*((*(g_cam_dma_fence_dev)).monitor_data).wrapping_offset(({ let __a: i32 = dma_row_idx; let __b: i32 = (128 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = dma_row_idx; let __b: i32 = (128 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))).prev_obj_id) != 0)) {
        return;
    }
    row = (((((((&raw mut (*(g_cam_dma_fence_dev)).rows)) as *mut cam_dma_fence_row)).wrapping_offset((dma_row_idx) as isize))) as *mut cam_dma_fence_row);
    fence = (*(row)).fence;
    (obj_info).name = (((&raw mut (*(row)).name)) as *mut u8);
    (obj_info).obj_id = (*(row)).fd;
    (obj_info).state = (*(row)).state;
    (obj_info).ref_cnt = kref_read((((((&raw mut (*(fence)).refcount)) as *mut kref)) as *const kref));
    (obj_info).monitor_data = ((*((*(g_cam_dma_fence_dev)).monitor_data).wrapping_offset(({ let __a: i32 = dma_row_idx; let __b: i32 = (128 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = dma_row_idx; let __b: i32 = (128 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize);
    (obj_info).fence_type = (((2 as i32)) as u32);
    (obj_info).sync_id = (*(row)).sync_obj;
    (obj_info).monitor_entries = __cam_dma_fence_get_monitor_entries(dma_row_idx);
    (obj_info).prev_monitor_entries = __cam_dma_fence_get_prev_monitor_entries(dma_row_idx);
    cam_generic_fence_dump_monitor_array((((&raw mut (obj_info))) as *mut cam_generic_fence_monitor_obj_info));
}

// source line 262
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_dma_fence_get_put_ref(mut get_or_put: bool, mut dma_fence_row_idx: i32, mut expected_fence: *mut dma_fence) -> i32 {
    let mut dma_fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    let mut row: *mut cam_dma_fence_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_fence_row);
    let mut rc: i32 = 0 as i32;
    let mut seqno: u64 = 0 as u64;
    let mut refcnt: u32 = 0 as u32;
    '__lbl_monitor_dump: {
        rc = (0 as i32);
        seqno = (0 as u64);
        refcnt = (0 as u32);
        if ((((dma_fence_row_idx) < ((0 as i32)))) || (((dma_fence_row_idx) >= ((128 as i32))))) {
            { cam_print_log((3 as i32), (34 as i32), (1 as i32), ((b"cam_dma_fence_get_put_ref\0".as_ptr()) as *const u8), (274 as i32), ((b"dma fence idx: %d is invalid\0".as_ptr()) as *const u8), dma_fence_row_idx);
 };
            return ((22 as i32)).wrapping_neg();
        }
        spin_lock_bh((((((((&raw mut (*(g_cam_dma_fence_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((dma_fence_row_idx) as isize))) as *mut spinlock));
        row = (((((((&raw mut (*(g_cam_dma_fence_dev)).rows)) as *mut cam_dma_fence_row)).wrapping_offset((dma_fence_row_idx) as isize))) as *mut cam_dma_fence_row);
        if (((*(row)).state) == ((0 as u32))) {
            { cam_print_log((3 as i32), (34 as i32), (1 as i32), ((b"cam_dma_fence_get_put_ref\0".as_ptr()) as *const u8), (284 as i32), ((b"dma fence at idx: %d is in invalid state: %d\0".as_ptr()) as *const u8), dma_fence_row_idx, (*(row)).state);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_monitor_dump;
        }
        dma_fence = (*(row)).fence;
        if ((!(expected_fence).is_null()) && (((dma_fence) != (expected_fence)))) {
            { cam_print_log((3 as i32), (34 as i32), (1 as i32), ((b"cam_dma_fence_get_put_ref\0".as_ptr()) as *const u8), (294 as i32), ((b"dma fence mismatch at idx: %d exp: %pK actual: %pK row recycled\0".as_ptr()) as *const u8), dma_fence_row_idx, expected_fence, dma_fence);
 };
            spin_unlock_bh((((((((&raw mut (*(g_cam_dma_fence_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((dma_fence_row_idx) as isize))) as *mut spinlock));
            dma_fence_put(expected_fence);
            return ((22 as i32)).wrapping_neg();
        }
        seqno = (*(dma_fence)).seqno;
        refcnt = kref_read((((((&raw mut (*(dma_fence)).refcount)) as *mut kref)) as *const kref));
        if get_or_put {
            dma_fence_get(dma_fence);
        } else {
            if (kref_put((((&raw mut (*(dma_fence)).refcount)) as *mut kref), Some(dma_fence_release))) != 0 {
                (*(row)).fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
                (*(row)).state = (0 as u32);
            }
        }
        spin_unlock_bh((((((((&raw mut (*(g_cam_dma_fence_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((dma_fence_row_idx) as isize))) as *mut spinlock));
        { if core::hint::unlikely((((((debug_mdl) & ((17179869184 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (34 as i32), (4 as i32), ((b"cam_dma_fence_get_put_ref\0".as_ptr()) as *const u8), (313 as i32), ((b"Refcnt: %u before %s for dma fence with seqno: %llu\0".as_ptr()) as *const u8), refcnt, (if (((get_or_put) as i32)) != 0 { ((b"getref\0".as_ptr()) as *mut u8) } else { ((b"putref\0".as_ptr()) as *mut u8) }), seqno);
 };
}
 };
        return rc;
    } // label: monitor_dump
    __cam_dma_fence_dump_monitor_array(dma_fence_row_idx);
    spin_unlock_bh((((((((&raw mut (*(g_cam_dma_fence_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((dma_fence_row_idx) as isize))) as *mut spinlock));
    return rc;
    0 as i32
}

// source line 323
unsafe extern "C" fn cam_dma_fence_get_fence_from_sync_file(mut fd: i32, mut dma_fence_row_idx: *mut i32) -> *mut dma_fence {
    let mut idx: u32 = 0 as u32;
    let mut dma_fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    '__lbl_end: {
        dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
        dma_fence = sync_file_get_fence(fd);
        if IS_ERR_OR_NULL(((dma_fence) as *const core::ffi::c_void)) {
            { cam_print_log((3 as i32), (34 as i32), (1 as i32), ((b"cam_dma_fence_get_fence_from_sync_file\0".as_ptr()) as *const u8), (331 as i32), ((b"Invalid fd: %d no dma fence found\0".as_ptr()) as *const u8), fd);
 };
            return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut dma_fence);
        }
        if (__cam_dma_fence_find_free_idx((((&raw mut (idx))) as *mut u32))) != 0 {
            { cam_print_log((3 as i32), (34 as i32), (1 as i32), ((b"cam_dma_fence_get_fence_from_sync_file\0".as_ptr()) as *const u8), (336 as i32), ((b"No free idx\0".as_ptr()) as *const u8));
 };
            break '__lbl_end;
        }
        __rcu_read_lock();
        __cam_dma_fence_init_row(dma_fence_driver_name(dma_fence), dma_fence, fd, idx, ((1 as i32)) != 0);
        __rcu_read_unlock();
        (*(dma_fence_row_idx)) = ((idx) as i32);
        { if core::hint::unlikely((((((debug_mdl) & ((17179869184 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (34 as i32), (4 as i32), ((b"cam_dma_fence_get_fence_from_sync_file\0".as_ptr()) as *const u8), (345 as i32), ((b"External dma fence with fd: %d seqno: %llu ref_cnt: %u updated in tbl\0".as_ptr()) as *const u8), fd, (*(dma_fence)).seqno, kref_read((((((&raw mut (*(dma_fence)).refcount)) as *mut kref)) as *const kref)));
 };
}
 };
        return dma_fence;
    } // label: end
    dma_fence_put(dma_fence);
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence)
}

// source line 354
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_dma_fence_get_fence_from_fd(mut fd: i32, mut dma_fence_row_idx: *mut i32) -> *mut dma_fence {
    let mut dma_fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    let mut row: *mut cam_dma_fence_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_fence_row);
    dma_fence = __cam_dma_fence_find_fence_in_table(fd, dma_fence_row_idx);
    if IS_ERR_OR_NULL(((dma_fence) as *const core::ffi::c_void)) {
        { cam_print_log((3 as i32), (34 as i32), (2 as i32), ((b"cam_dma_fence_get_fence_from_fd\0".as_ptr()) as *const u8), (364 as i32), ((b"dma fence with fd: %d is an external fence, querying sync file\0".as_ptr()) as *const u8), fd);
 };
        return cam_dma_fence_get_fence_from_sync_file(fd, dma_fence_row_idx);
    }
    spin_lock_bh((((((((&raw mut (*(g_cam_dma_fence_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset(((*(dma_fence_row_idx))) as isize))) as *mut spinlock));
    row = (((((((&raw mut (*(g_cam_dma_fence_dev)).rows)) as *mut cam_dma_fence_row)).wrapping_offset(((*(dma_fence_row_idx))) as isize))) as *mut cam_dma_fence_row);
    if (((((((*(row)).state) == ((0 as u32)))) || ((((*(row)).fd) != (fd))))) || ((((*(row)).fence) != (dma_fence)))) {
        { cam_print_log((3 as i32), (34 as i32), (1 as i32), ((b"cam_dma_fence_get_fence_from_fd\0".as_ptr()) as *const u8), (376 as i32), ((b"dma fence at idx: %d is in invalid state: %d\0".as_ptr()) as *const u8), dma_fence_row_idx, (*(row)).state);
 };
        spin_unlock_bh((((((((&raw mut (*(g_cam_dma_fence_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset(((*(dma_fence_row_idx))) as isize))) as *mut spinlock));
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut dma_fence);
    }
    dma_fence_get(dma_fence);
    spin_unlock_bh((((((((&raw mut (*(g_cam_dma_fence_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset(((*(dma_fence_row_idx))) as isize))) as *mut spinlock));
    { if core::hint::unlikely((((((debug_mdl) & ((17179869184 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (34 as i32), (4 as i32), ((b"cam_dma_fence_get_fence_from_fd\0".as_ptr()) as *const u8), (385 as i32), ((b"dma fence found for fd: %d with seqno: %llu ref_cnt: %u\0".as_ptr()) as *const u8), fd, (*(dma_fence)).seqno, kref_read((((((&raw mut (*(dma_fence)).refcount)) as *mut kref)) as *const kref)));
 };
}
 };
    return dma_fence;
}

// source line 390
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_dma_fence_register_cb(mut sync_obj: *mut i32, mut dma_fence_idx: *mut i32, mut sync_cb: Option<unsafe extern "C" fn(i32, *mut cam_dma_fence_signal_sync_obj) -> i32>) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut dma_fence_row_idx: i32 = 0 as i32;
    let mut row: *mut cam_dma_fence_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_fence_row);
    let mut dma_fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    '__lbl_monitor_dump: {
        rc = (0 as i32);
        if (((((!(!(sync_obj).is_null()))) || ((!(!(dma_fence_idx).is_null()))))) || ((!((sync_cb).is_some())))) {
            { cam_print_log((3 as i32), (34 as i32), (1 as i32), ((b"cam_dma_fence_register_cb\0".as_ptr()) as *const u8), (400 as i32), ((b"Invalid args sync_obj: %p dma_fence_idx: %p sync_cb: %p\0".as_ptr()) as *const u8), sync_obj, dma_fence_idx, sync_cb);
 };
            return ((22 as i32)).wrapping_neg();
        }
        dma_fence_row_idx = (*(dma_fence_idx));
        if ((((dma_fence_row_idx) < ((0 as i32)))) || (((dma_fence_row_idx) >= ((128 as i32))))) {
            { cam_print_log((3 as i32), (34 as i32), (1 as i32), ((b"cam_dma_fence_register_cb\0".as_ptr()) as *const u8), (408 as i32), ((b"dma fence idx: %d is invalid\0".as_ptr()) as *const u8), dma_fence_row_idx);
 };
            return ((22 as i32)).wrapping_neg();
        }
        spin_lock_bh((((((((&raw mut (*(g_cam_dma_fence_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((dma_fence_row_idx) as isize))) as *mut spinlock));
        row = (((((((&raw mut (*(g_cam_dma_fence_dev)).rows)) as *mut cam_dma_fence_row)).wrapping_offset((dma_fence_row_idx) as isize))) as *mut cam_dma_fence_row);
        dma_fence = (*(row)).fence;
        if (((*(row)).state) != ((((1 as i32)) as u32))) {
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
                cam_generic_fence_update_monitor_array(dma_fence_row_idx, (((&raw mut (*(g_cam_dma_fence_dev)).dev_lock)) as *mut mutex), (*(g_cam_dma_fence_dev)).monitor_data, (((2 as i32)) as u32));
            }
            { cam_print_log((3 as i32), (34 as i32), (1 as i32), ((b"cam_dma_fence_register_cb\0".as_ptr()) as *const u8), (425 as i32), ((b"dma fence at idx: %d fd: %d seqno: %llu is not active, current state: %d\0".as_ptr()) as *const u8), dma_fence_row_idx, (*(row)).fd, (*(dma_fence)).seqno, (*(row)).state);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_monitor_dump;
        }
        if (*(row)).cb_registered_for_sync {
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
                cam_generic_fence_update_monitor_array(dma_fence_row_idx, (((&raw mut (*(g_cam_dma_fence_dev)).dev_lock)) as *mut mutex), (*(g_cam_dma_fence_dev)).monitor_data, (((3 as i32)) as u32));
            }
            { cam_print_log((3 as i32), (34 as i32), (2 as i32), ((b"cam_dma_fence_register_cb\0".as_ptr()) as *const u8), (444 as i32), ((b"dma fence at idx: %d fd: %d seqno: %llu has already registered a cb for sync: %d - same fd for 2 fences?\0".as_ptr()) as *const u8), dma_fence_row_idx, (*(row)).fd, (*(dma_fence)).seqno, (*(row)).sync_obj);
 };
            break '__lbl_monitor_dump;
        }
        rc = dma_fence_add_callback((*(row)).fence, (((&raw mut (*(row)).fence_cb)) as *mut dma_fence_cb), Some(__cam_dma_fence_signal_cb));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (34 as i32), (1 as i32), ((b"cam_dma_fence_register_cb\0".as_ptr()) as *const u8), (453 as i32), ((b"Failed to register cb for dma fence fd: %d seqno: %llu rc: %d\0".as_ptr()) as *const u8), (*(row)).fd, (*(dma_fence)).seqno, rc);
 };
            break '__lbl_monitor_dump;
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
            cam_generic_fence_update_monitor_array(dma_fence_row_idx, (((&raw mut (*(g_cam_dma_fence_dev)).dev_lock)) as *mut mutex), (*(g_cam_dma_fence_dev)).monitor_data, (((1 as i32)) as u32));
        }
        (*(row)).cb_registered_for_sync = ((1 as i32)) != 0;
        (*(row)).sync_obj = (*(sync_obj));
        (*(row)).sync_cb = sync_cb;
        { if core::hint::unlikely((((((debug_mdl) & ((17179869184 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (34 as i32), (4 as i32), ((b"cam_dma_fence_register_cb\0".as_ptr()) as *const u8), (468 as i32), ((b"CB successfully registered for dma fence fd: %d seqno: %llu for sync_obj: %d\0".as_ptr()) as *const u8), (*(row)).fd, (*(dma_fence)).seqno, (*(sync_obj)));
 };
}
 };
        spin_unlock_bh((((((((&raw mut (*(g_cam_dma_fence_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((dma_fence_row_idx) as isize))) as *mut spinlock));
        return rc;
    } // label: monitor_dump
    __cam_dma_fence_dump_monitor_array(dma_fence_row_idx);
    spin_unlock_bh((((((((&raw mut (*(g_cam_dma_fence_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((dma_fence_row_idx) as isize))) as *mut spinlock));
    return rc;
    0 as i32
}

// source line 478
unsafe extern "C" fn __cam_dma_fence_signal_fence(mut dma_fence: *mut dma_fence, mut status: i32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut fence_signaled: bool = false;
    '__lbl_end: {
        fence_signaled = ((0 as i32)) != 0;
        spin_lock_bh(dma_fence_spinlock(dma_fence));
        fence_signaled = dma_fence_is_signaled_locked(dma_fence);
        if fence_signaled {
            rc = ((1 as i32)).wrapping_neg();
            { if core::hint::unlikely((((((debug_mdl) & ((17179869184 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (34 as i32), (4 as i32), ((b"__cam_dma_fence_signal_fence\0".as_ptr()) as *const u8), (491 as i32), ((b"dma fence seqno: %llu is already signaled\0".as_ptr()) as *const u8), (*(dma_fence)).seqno);
 };
}
 };
            break '__lbl_end;
        }
        if (status) != 0 {
            dma_fence_set_error(dma_fence, status);
        }
        rc = (if (((dma_fence_check_and_signal_locked(dma_fence)) as i32)) != 0 { ((22 as i32)).wrapping_neg() } else { (0 as i32) });
    } // label: end
    spin_unlock_bh(dma_fence_spinlock(dma_fence));
    return rc;
    0 as i32
}

// source line 505
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_dma_fence_internal_signal(mut dma_fence_row_idx: i32, mut signal_dma_fence: *mut cam_dma_fence_signal) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut dma_fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    let mut row: *mut cam_dma_fence_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_fence_row);
    '__lbl_monitor_dump: {
        dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
        row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_fence_row);
        if ((((dma_fence_row_idx) < ((0 as i32)))) || (((dma_fence_row_idx) >= ((128 as i32))))) {
            { cam_print_log((3 as i32), (34 as i32), (1 as i32), ((b"cam_dma_fence_internal_signal\0".as_ptr()) as *const u8), (516 as i32), ((b"dma fence idx: %d is invalid\0".as_ptr()) as *const u8), dma_fence_row_idx);
 };
            return ((22 as i32)).wrapping_neg();
        }
        spin_lock_bh((((((((&raw mut (*(g_cam_dma_fence_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((dma_fence_row_idx) as isize))) as *mut spinlock));
        row = (((((((&raw mut (*(g_cam_dma_fence_dev)).rows)) as *mut cam_dma_fence_row)).wrapping_offset((dma_fence_row_idx) as isize))) as *mut cam_dma_fence_row);
        (*(row)).sync_signal_dma = ((1 as i32)) != 0;
        dma_fence = (*(row)).fence;
        if IS_ERR_OR_NULL(((dma_fence) as *const core::ffi::c_void)) {
            { cam_print_log((3 as i32), (34 as i32), (1 as i32), ((b"cam_dma_fence_internal_signal\0".as_ptr()) as *const u8), (529 as i32), ((b"DMA fence in row: %d is invalid\0".as_ptr()) as *const u8), dma_fence_row_idx);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_monitor_dump;
        }
        if (((*(row)).state) == ((((2 as i32)) as u32))) {
            { cam_print_log((3 as i32), (34 as i32), (2 as i32), ((b"cam_dma_fence_internal_signal\0".as_ptr()) as *const u8), (537 as i32), ((b"dma fence fd: %d[seqno: %llu] already in signaled state\0".as_ptr()) as *const u8), (*(signal_dma_fence)).dma_fence_fd, (*(dma_fence)).seqno);
 };
            rc = (0 as i32);
            break '__lbl_monitor_dump;
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
            cam_generic_fence_update_monitor_array(dma_fence_row_idx, (((&raw mut (*(g_cam_dma_fence_dev)).dev_lock)) as *mut mutex), (*(g_cam_dma_fence_dev)).monitor_data, (((4 as i32)) as u32));
        }
        if (*(row)).cb_registered_for_sync {
            if (!(dma_fence_remove_callback((*(row)).fence, (((&raw mut (*(row)).fence_cb)) as *mut dma_fence_cb)))) {
                { cam_print_log((3 as i32), (34 as i32), (1 as i32), ((b"cam_dma_fence_internal_signal\0".as_ptr()) as *const u8), (551 as i32), ((b"Failed to remove cb for dma fence seqno: %llu fd: %d\0".as_ptr()) as *const u8), (*(dma_fence)).seqno, (*(row)).fd);
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_monitor_dump;
            }
        }
        rc = __cam_dma_fence_signal_fence(dma_fence, (*(signal_dma_fence)).status);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (34 as i32), (2 as i32), ((b"cam_dma_fence_internal_signal\0".as_ptr()) as *const u8), (561 as i32), ((b"dma fence seqno: %llu fd: %d already signaled rc: %d\0".as_ptr()) as *const u8), (*(dma_fence)).seqno, (*(row)).fd, rc);
 };
        }
        (*(row)).state = (((2 as i32)) as u32);
        spin_unlock_bh((((((((&raw mut (*(g_cam_dma_fence_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((dma_fence_row_idx) as isize))) as *mut spinlock));
        { if core::hint::unlikely((((((debug_mdl) & ((17179869184 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (34 as i32), (4 as i32), ((b"cam_dma_fence_internal_signal\0".as_ptr()) as *const u8), (569 as i32), ((b"dma fence fd: %d[seqno: %llu] signaled with status: %d rc: %d\0".as_ptr()) as *const u8), (*(signal_dma_fence)).dma_fence_fd, (*(dma_fence)).seqno, (*(signal_dma_fence)).status, rc);
 };
}
 };
        return (0 as i32);
    } // label: monitor_dump
    __cam_dma_fence_dump_monitor_array(dma_fence_row_idx);
    spin_unlock_bh((((((((&raw mut (*(g_cam_dma_fence_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((dma_fence_row_idx) as isize))) as *mut spinlock));
    return rc;
    0 as i32
}

// source line 579
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_dma_fence_signal_fd(mut signal_dma_fence: *mut cam_dma_fence_signal) -> i32 {
    let mut idx: u32 = 0 as u32;
    let mut dma_fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    dma_fence = __cam_dma_fence_find_fence_in_table((*(signal_dma_fence)).dma_fence_fd, (((((&raw mut (idx))) as *mut u32)) as *mut i32));
    if IS_ERR_OR_NULL(((dma_fence) as *const core::ffi::c_void)) {
        { cam_print_log((3 as i32), (34 as i32), (1 as i32), ((b"cam_dma_fence_signal_fd\0".as_ptr()) as *const u8), (589 as i32), ((b"Failed to find dma fence for fd: %d\0".as_ptr()) as *const u8), (*(signal_dma_fence)).dma_fence_fd);
 };
        return ((22 as i32)).wrapping_neg();
    }
    return cam_dma_fence_internal_signal(((idx) as i32), signal_dma_fence);
}

// source line 596
unsafe extern "C" fn __cam_dma_fence_get_fd(mut row_idx: *mut i32, mut name: *const u8) -> i32 {
    let mut fd: i32 = 0 as i32;
    let mut idx: u32 = 0 as u32;
    let mut dma_fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    let mut dma_fence_lock: *mut spinlock = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spinlock);
    let mut sync_file: *mut sync_file = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_file);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        '__lbl_free_idx: {
            fd = ((1 as i32)).wrapping_neg();
            dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
            dma_fence_lock = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spinlock);
            sync_file = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_file);
            if (__cam_dma_fence_find_free_idx((((&raw mut (idx))) as *mut u32))) != 0 {
                break '__lbl_end;
            }
            dma_fence_lock = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((4u64), (3264 as u32), ((b"__cam_dma_fence_get_fd\0".as_ptr()) as *const u8), (608 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((4u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((4u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut spinlock);
            if (!(!(dma_fence_lock).is_null())) {
                break '__lbl_free_idx;
            }
            dma_fence = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((64u64), (3264 as u32), ((b"__cam_dma_fence_get_fd\0".as_ptr()) as *const u8), (612 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((64u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((64u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } } })) as *mut dma_fence);
            if (!(!(dma_fence).is_null())) {
                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((dma_fence_lock) as *const core::ffi::c_void)); } } else { { kvfree(((dma_fence_lock) as *const core::ffi::c_void)); } });
                break '__lbl_free_idx;
            }
            {
                spinlock_check(dma_fence_lock);
                (*(dma_fence_lock)) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
            }
            dma_fence_init(dma_fence, (((((&raw mut (cam_sync_dma_fence_ops))) as *mut dma_fence_ops)) as *const dma_fence_ops), dma_fence_lock, (*(g_cam_dma_fence_dev)).dma_fence_context, ((atomic64_inc_return((((&raw mut (g_cam_dma_fence_seq_no))) as *mut atomic64_t))) as u64));
            fd = get_unused_fd_flags((((524288 as i32)) as u32));
            if ((fd) < ((0 as i32))) {
                { cam_print_log((3 as i32), (34 as i32), (1 as i32), ((b"__cam_dma_fence_get_fd\0".as_ptr()) as *const u8), (624 as i32), ((b"failed to get a unused fd: %d\0".as_ptr()) as *const u8), fd);
 };
                dma_fence_put(dma_fence);
                break '__lbl_free_idx;
            }
            sync_file = sync_file_create(dma_fence);
            if (!(!(sync_file).is_null())) {
                put_unused_fd(((fd) as u32));
                fd = ((1 as i32)).wrapping_neg();
                dma_fence_put(dma_fence);
                break '__lbl_free_idx;
            }
            fd_install(((fd) as u32), (*(sync_file)).file);
            (*(row_idx)) = ((idx) as i32);
            __cam_dma_fence_init_row(name, dma_fence, fd, idx, ((0 as i32)) != 0);
            { if core::hint::unlikely((((((debug_mdl) & ((17179869184 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (34 as i32), (4 as i32), ((b"__cam_dma_fence_get_fd\0".as_ptr()) as *const u8), (643 as i32), ((b"Created dma fence fd: %d[%s] seqno: %llu row_idx: %u ref_cnt: %u\0".as_ptr()) as *const u8), fd, name, (*(dma_fence)).seqno, idx, kref_read((((((&raw mut (*(dma_fence)).refcount)) as *mut kref)) as *const kref)));
 };
}
 };
            return fd;
        } // label: free_idx
        clear_bit(((idx) as i64), (((((&raw mut (*(g_cam_dma_fence_dev)).bitmap)) as *mut u64)) as *mut u64));
    } // label: end
    return fd;
    0 as i32
}

// source line 653
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_dma_fence_create_fd(mut dma_fence_fd: *mut i32, mut dma_fence_row_idx: *mut i32, mut name: *const u8) -> i32 {
    let mut fd: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        fd = ((1 as i32)).wrapping_neg();
        rc = (0 as i32);
        if (((!(!(dma_fence_fd).is_null()))) || ((!(!(dma_fence_row_idx).is_null())))) {
            { cam_print_log((3 as i32), (34 as i32), (1 as i32), ((b"cam_dma_fence_create_fd\0".as_ptr()) as *const u8), (660 as i32), ((b"Invalid args fd: %pK dma_fence_row_idx: %pK\0".as_ptr()) as *const u8), dma_fence_fd, dma_fence_row_idx);
 };
            return ((22 as i32)).wrapping_neg();
        }
        fd = __cam_dma_fence_get_fd(dma_fence_row_idx, name);
        if ((fd) < ((0 as i32))) {
            rc = ((77 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        (*(dma_fence_fd)) = fd;
    } // label: end
    return rc;
    0 as i32
}

// source line 676
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __cam_dma_fence_save_previous_monitor_data(mut dma_row_idx: i32) {
    let mut row_mon_data: *mut cam_generic_fence_monitor_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_monitor_data);
    let mut row: *mut cam_dma_fence_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_fence_row);
    if (!(!((*(g_cam_dma_fence_dev)).monitor_data).is_null())) {
        return;
    }
    row = (((((((&raw mut (*(g_cam_dma_fence_dev)).rows)) as *mut cam_dma_fence_row)).wrapping_offset((dma_row_idx) as isize))) as *mut cam_dma_fence_row);
    row_mon_data = ((*((*(g_cam_dma_fence_dev)).monitor_data).wrapping_offset(({ let __a: i32 = dma_row_idx; let __b: i32 = (128 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = dma_row_idx; let __b: i32 = (128 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize);
    sized_strscpy((((&raw mut (*(row_mon_data)).prev_name)) as *mut u8), (((((&raw mut (*(row)).name)) as *mut u8)) as *const u8), (((128 as i32)) as u64));
    (*(row_mon_data)).prev_obj_id = (*(row)).fd;
    (*(row_mon_data)).prev_sync_id = (*(row)).sync_obj;
    (*(row_mon_data)).prev_state = (*(row)).state;
    (*(row_mon_data)).swap_monitor_entries = (!((*(row_mon_data)).swap_monitor_entries));
    (*(row_mon_data)).prev_monitor_head = ((atomic64_read((((((&raw mut (*(row_mon_data)).monitor_head)) as *mut atomic64_t)) as *const atomic64_t))) as u64);
}

// source line 697
unsafe extern "C" fn __cam_dma_fence_release(mut dma_row_idx: i32) -> i32 {
    let mut dma_fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    let mut row: *mut cam_dma_fence_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_fence_row);
    let mut rc: i32 = 0 as i32;
    '__lbl_monitor_dump: {
        spin_lock_bh((((((((&raw mut (*(g_cam_dma_fence_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((dma_row_idx) as isize))) as *mut spinlock));
        row = (((((((&raw mut (*(g_cam_dma_fence_dev)).rows)) as *mut cam_dma_fence_row)).wrapping_offset((dma_row_idx) as isize))) as *mut cam_dma_fence_row);
        dma_fence = (*(row)).fence;
        if (((*(row)).state) == ((0 as u32))) {
            if (((generic_test_bit(((dma_row_idx) as u64), (((((&raw mut (*(g_cam_dma_fence_dev)).bitmap)) as *mut u64)) as *const u64))) as i32)) != 0 {
                memset(((row) as *mut core::ffi::c_void), (0 as i32), (192u64));
                clear_bit(((dma_row_idx) as i64), (((((&raw mut (*(g_cam_dma_fence_dev)).bitmap)) as *mut u64)) as *mut u64));
                spin_unlock_bh((((((((&raw mut (*(g_cam_dma_fence_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((dma_row_idx) as isize))) as *mut spinlock));
                return (0 as i32);
            }
            { cam_print_log((3 as i32), (34 as i32), (1 as i32), ((b"__cam_dma_fence_release\0".as_ptr()) as *const u8), (716 as i32), ((b"Invalid row index: %u, state: %u\0".as_ptr()) as *const u8), dma_row_idx, (*(row)).state);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_monitor_dump;
        }
        if (((*(row)).state) == ((((1 as i32)) as u32))) {
            { cam_print_log((3 as i32), (34 as i32), (2 as i32), ((b"__cam_dma_fence_release\0".as_ptr()) as *const u8), (724 as i32), ((b"Unsignaled fence being released name: %s seqno: %llu fd: %d\0".as_ptr()) as *const u8), (((&raw mut (*(row)).name)) as *mut u8), (*(dma_fence)).seqno, (*(row)).fd);
 };
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
                cam_generic_fence_update_monitor_array(dma_row_idx, (((&raw mut (*(g_cam_dma_fence_dev)).dev_lock)) as *mut mutex), (*(g_cam_dma_fence_dev)).monitor_data, (((4 as i32)) as u32));
            }
        }
        if (!((*(row)).ext_dma_fence)) {
            rc = __cam_dma_fence_signal_fence(dma_fence, ((125 as i32)).wrapping_neg());
            if (((!((rc) != 0))) && ((((*(row)).state) == ((((2 as i32)) as u32))))) {
                { cam_print_log((3 as i32), (34 as i32), (2 as i32), ((b"__cam_dma_fence_release\0".as_ptr()) as *const u8), (739 as i32), ((b"Unsignaled fence being released name: %s seqno: %llu fd: %d, row was marked as signaled\0".as_ptr()) as *const u8), (((&raw mut (*(row)).name)) as *mut u8), (*(dma_fence)).seqno, (*(row)).fd);
 };
            }
        }
        { if core::hint::unlikely((((((debug_mdl) & ((17179869184 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (34 as i32), (4 as i32), ((b"__cam_dma_fence_release\0".as_ptr()) as *const u8), (744 as i32), ((b"Releasing dma fence with fd: %d[%s] row_idx: %u current ref_cnt: %u\0".as_ptr()) as *const u8), (*(row)).fd, (((&raw mut (*(row)).name)) as *mut u8), dma_row_idx, kref_read((((((&raw mut (*(dma_fence)).refcount)) as *mut kref)) as *const kref)));
 };
}
 };
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
            cam_generic_fence_update_monitor_array(dma_row_idx, (((&raw mut (*(g_cam_dma_fence_dev)).dev_lock)) as *mut mutex), (*(g_cam_dma_fence_dev)).monitor_data, (((7 as i32)) as u32));
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((18 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((18 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
                __cam_dma_fence_dump_monitor_array(dma_row_idx);
            }
            __cam_dma_fence_save_previous_monitor_data(dma_row_idx);
        }
        dma_fence_put(dma_fence);
        memset(((row) as *mut core::ffi::c_void), (0 as i32), (192u64));
        clear_bit(((dma_row_idx) as i64), (((((&raw mut (*(g_cam_dma_fence_dev)).bitmap)) as *mut u64)) as *mut u64));
        spin_unlock_bh((((((((&raw mut (*(g_cam_dma_fence_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((dma_row_idx) as isize))) as *mut spinlock));
        return (0 as i32);
    } // label: monitor_dump
    __cam_dma_fence_dump_monitor_array(dma_row_idx);
    spin_unlock_bh((((((((&raw mut (*(g_cam_dma_fence_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((dma_row_idx) as isize))) as *mut spinlock));
    return rc;
    0 as i32
}

// source line 772
unsafe extern "C" fn __cam_dma_fence_release_fd(mut fd: i32) -> i32 {
    let mut idx: i32 = 0 as i32;
    let mut dma_fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    dma_fence = __cam_dma_fence_find_fence_in_table(fd, (((&raw mut (idx))) as *mut i32));
    if IS_ERR_OR_NULL(((dma_fence) as *const core::ffi::c_void)) {
        { cam_print_log((3 as i32), (34 as i32), (1 as i32), ((b"__cam_dma_fence_release_fd\0".as_ptr()) as *const u8), (779 as i32), ((b"Failed to find dma fence for fd: %d\0".as_ptr()) as *const u8), fd);
 };
        return ((22 as i32)).wrapping_neg();
    }
    return __cam_dma_fence_release(idx);
}

// source line 786
unsafe extern "C" fn __cam_dma_fence_release_row(mut dma_fence_row_idx: i32) -> i32 {
    if ((((dma_fence_row_idx) < ((0 as i32)))) || (((dma_fence_row_idx) >= ((128 as i32))))) {
        { cam_print_log((3 as i32), (34 as i32), (1 as i32), ((b"__cam_dma_fence_release_row\0".as_ptr()) as *const u8), (792 as i32), ((b"dma fence idx: %d is invalid\0".as_ptr()) as *const u8), dma_fence_row_idx);
 };
        return ((22 as i32)).wrapping_neg();
    }
    return __cam_dma_fence_release(dma_fence_row_idx);
}

// source line 799
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_dma_fence_release(mut release_params: *mut cam_dma_fence_release_params) -> i32 {
    if (*(release_params)).use_row_idx {
        return __cam_dma_fence_release_row(((*(release_params)).u).dma_row_idx);
    } else {
        return __cam_dma_fence_release_fd(((*(release_params)).u).dma_fence_fd);
    }
    0 as i32
}

// source line 808
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_dma_fence_close() {
    let mut i: i32 = 0 as i32;
    let mut row: *mut cam_dma_fence_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_fence_row);
    mutex_lock((((&raw mut (*(g_cam_dma_fence_dev)).dev_lock)) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((128 as i32)))) { break '__kf_loop_1; }
            spin_lock_bh((((((((&raw mut (*(g_cam_dma_fence_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((i) as isize))) as *mut spinlock));
            row = (((((((&raw mut (*(g_cam_dma_fence_dev)).rows)) as *mut cam_dma_fence_row)).wrapping_offset((i) as isize))) as *mut cam_dma_fence_row);
            if (((*(row)).state) != ((0 as u32))) {
                { if core::hint::unlikely((((((debug_mdl) & ((17179869184 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (34 as i32), (4 as i32), ((b"cam_dma_fence_close\0".as_ptr()) as *const u8), (822 as i32), ((b"Releasing dma fence seqno: %llu associated with fd: %d[%s] ref_cnt: %u\0".as_ptr()) as *const u8), (*((*(row)).fence)).seqno, (*(row)).fd, (((&raw mut (*(row)).name)) as *mut u8), kref_read((((((&raw mut (*((*(row)).fence)).refcount)) as *mut kref)) as *const kref)));
 };
}
 };
                if (*(row)).cb_registered_for_sync {
                    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
                        cam_generic_fence_update_monitor_array(i, (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex), (*(g_cam_dma_fence_dev)).monitor_data, (((6 as i32)) as u32));
                    }
                    dma_fence_remove_callback((*(row)).fence, (((&raw mut (*(row)).fence_cb)) as *mut dma_fence_cb));
                }
                if (!((*(row)).ext_dma_fence)) {
                    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
                        cam_generic_fence_update_monitor_array(i, (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex), (*(g_cam_dma_fence_dev)).monitor_data, (((4 as i32)) as u32));
                    }
                    __cam_dma_fence_signal_fence((*(row)).fence, ((68 as i32)).wrapping_neg());
                }
                dma_fence_put((*(row)).fence);
                memset(((row) as *mut core::ffi::c_void), (0 as i32), (192u64));
                clear_bit(((i) as i64), (((((&raw mut (*(g_cam_dma_fence_dev)).bitmap)) as *mut u64)) as *mut u64));
            } else {
                if (((generic_test_bit(((i) as u64), (((((&raw mut (*(g_cam_dma_fence_dev)).bitmap)) as *mut u64)) as *const u64))) as i32)) != 0 {
                    memset(((row) as *mut core::ffi::c_void), (0 as i32), (192u64));
                    clear_bit(((i) as i64), (((((&raw mut (*(g_cam_dma_fence_dev)).bitmap)) as *mut u64)) as *mut u64));
                }
            }
            spin_unlock_bh((((((((&raw mut (*(g_cam_dma_fence_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((i) as isize))) as *mut spinlock));
        }
    }
    if !((*(g_cam_dma_fence_dev)).monitor_data).is_null() {
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((1 as i32)))) { break '__kf_loop_2; }
                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*((*(g_cam_dma_fence_dev)).monitor_data).wrapping_offset((i) as isize))) as *const core::ffi::c_void)); } } else { { kvfree((((*((*(g_cam_dma_fence_dev)).monitor_data).wrapping_offset((i) as isize))) as *const core::ffi::c_void)); } });
                (*((*(g_cam_dma_fence_dev)).monitor_data).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_monitor_data);
            }
        }
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(g_cam_dma_fence_dev)).monitor_data) as *const core::ffi::c_void)); } } else { { kvfree((((*(g_cam_dma_fence_dev)).monitor_data) as *const core::ffi::c_void)); } });
    (*(g_cam_dma_fence_dev)).monitor_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut cam_generic_fence_monitor_data);
    mutex_unlock((((&raw mut (*(g_cam_dma_fence_dev)).dev_lock)) as *mut mutex));
    { if core::hint::unlikely((((((debug_mdl) & ((17179869184 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (34 as i32), (4 as i32), ((b"cam_dma_fence_close\0".as_ptr()) as *const u8), (865 as i32), ((b"Close on Camera DMA fence driver\0".as_ptr()) as *const u8));
 };
}
 };
}

// source line 868
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_dma_fence_open() {
    mutex_lock((((&raw mut (*(g_cam_dma_fence_dev)).dev_lock)) as *mut mutex));
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        (*(g_cam_dma_fence_dev)).monitor_data = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((8 as u64), (3264 as u32), ((b"cam_dma_fence_open\0".as_ptr()) as *const u8), (875 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((8 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((8 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut *mut cam_generic_fence_monitor_data);
        if (!(!((*(g_cam_dma_fence_dev)).monitor_data).is_null())) {
            { cam_print_log((3 as i32), (34 as i32), (2 as i32), ((b"cam_dma_fence_open\0".as_ptr()) as *const u8), (879 as i32), ((b"Failed to allocate memory %d\0".as_ptr()) as *const u8), (8 as u64));
 };
        }
    }
    atomic64_set((((&raw mut (g_cam_dma_fence_seq_no))) as *mut atomic64_t), (0 as i64));
    mutex_unlock((((&raw mut (*(g_cam_dma_fence_dev)).dev_lock)) as *mut mutex));
    { if core::hint::unlikely((((((debug_mdl) & ((17179869184 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (34 as i32), (4 as i32), ((b"cam_dma_fence_open\0".as_ptr()) as *const u8), (886 as i32), ((b"Camera DMA fence driver opened\0".as_ptr()) as *const u8));
 };
}
 };
}

// source line 889
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_dma_fence_driver_init() -> i32 {
    let mut i: i32 = 0 as i32;
    g_cam_dma_fence_dev = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((25144u64), (3264 as u32), ((b"cam_dma_fence_driver_init\0".as_ptr()) as *const u8), (893 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((25144u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((25144u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_dma_fence_device);
    if (!(!(g_cam_dma_fence_dev).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(g_cam_dma_fence_dev)).dev_lock)) as *mut mutex), ((b"&g_cam_dma_fence_dev->dev_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((128 as i32)))) { break '__kf_loop_1; }
            spinlock_check((((((((&raw mut (*(g_cam_dma_fence_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((i) as isize))) as *mut spinlock));
            (*((((((((&raw mut (*(g_cam_dma_fence_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((i) as isize))) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
        }
    }
    bitmap_zero((((&raw mut (*(g_cam_dma_fence_dev)).bitmap)) as *mut u64), (((128 as i32)) as u32));
    set_bit((0 as i64), (((((&raw mut (*(g_cam_dma_fence_dev)).bitmap)) as *mut u64)) as *mut u64));
    (*(g_cam_dma_fence_dev)).dma_fence_context = dma_fence_context_alloc((((1 as i32)) as u32));
    { if core::hint::unlikely((((((debug_mdl) & ((17179869184 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (34 as i32), (4 as i32), ((b"cam_dma_fence_driver_init\0".as_ptr()) as *const u8), (908 as i32), ((b"Camera DMA fence driver initialized\0".as_ptr()) as *const u8));
 };
}
 };
    return (0 as i32);
}

// source line 912
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_dma_fence_driver_deinit() {
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((g_cam_dma_fence_dev) as *const core::ffi::c_void)); } } else { { kvfree(((g_cam_dma_fence_dev) as *const core::ffi::c_void)); } });
    g_cam_dma_fence_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_fence_device);
    { if core::hint::unlikely((((((debug_mdl) & ((17179869184 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (34 as i32), (4 as i32), ((b"cam_dma_fence_driver_deinit\0".as_ptr()) as *const u8), (916 as i32), ((b"Camera DMA fence driver deinitialized\0".as_ptr()) as *const u8));
 };
}
 };
}

