// ===========================================================================
// LAYER 1: Module Core Logic — cam_sync_synx
// Source: qcom/opensource/camera-kernel/drivers/cam_sync/cam_sync_synx.c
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
    pub static mut g_cam_synx_obj_dev: *mut cam_synx_obj_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_synx_obj_device);
    pub static mut cam_synx_session_name: [u8; 64] = [67u8, 97u8, 109u8, 101u8, 114u8, 97u8, 95u8, 71u8, 101u8, 110u8, 101u8, 114u8, 105u8, 99u8, 95u8, 83u8, 121u8, 110u8, 120u8, 95u8, 83u8, 101u8, 115u8, 115u8, 105u8, 111u8, 110u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8];
}
use __globals::g_cam_synx_obj_dev;
use __globals::cam_synx_session_name;

// source line 42
#[inline(always)]
unsafe extern "C" fn __cam_synx_obj_get_monitor_entries(mut idx: i32) -> *mut cam_generic_fence_monitor_entry {
    let mut monitor_data: *mut cam_generic_fence_monitor_data = ((*((*(g_cam_synx_obj_dev)).monitor_data).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (128 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (128 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize);
    if (*(monitor_data)).swap_monitor_entries {
        return (((&raw mut (*(monitor_data)).prev_monitor_entries)) as *mut cam_generic_fence_monitor_entry);
    } else {
        return (((&raw mut (*(monitor_data)).monitor_entries)) as *mut cam_generic_fence_monitor_entry);
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_monitor_entry)
}

// source line 55
#[inline(always)]
unsafe extern "C" fn __cam_synx_obj_get_prev_monitor_entries(mut idx: i32) -> *mut cam_generic_fence_monitor_entry {
    let mut monitor_data: *mut cam_generic_fence_monitor_data = ((*((*(g_cam_synx_obj_dev)).monitor_data).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (128 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (128 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize);
    if (*(monitor_data)).swap_monitor_entries {
        return (((&raw mut (*(monitor_data)).monitor_entries)) as *mut cam_generic_fence_monitor_entry);
    } else {
        return (((&raw mut (*(monitor_data)).prev_monitor_entries)) as *mut cam_generic_fence_monitor_entry);
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_monitor_entry)
}

// source line 67
unsafe extern "C" fn __cam_synx_obj_map_sync_status_util(mut sync_status: u32, mut out_synx_status: *mut u32) -> i32 {
    if (!(!(out_synx_status).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    match ((sync_status) as i128) {
        2 => '__kf_sw_1: {
            (*(out_synx_status)) = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            (*(out_synx_status)) = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 86
unsafe extern "C" fn __cam_synx_obj_save_previous_monitor_data(mut row_idx: i32) {
    let mut row_mon_data: *mut cam_generic_fence_monitor_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_monitor_data);
    let mut row: *mut cam_synx_obj_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_synx_obj_row);
    if (!(!((*(g_cam_synx_obj_dev)).monitor_data).is_null())) {
        return;
    }
    row = (((((((&raw mut (*(g_cam_synx_obj_dev)).rows)) as *mut cam_synx_obj_row)).wrapping_offset((row_idx) as isize))) as *mut cam_synx_obj_row);
    row_mon_data = ((*((*(g_cam_synx_obj_dev)).monitor_data).wrapping_offset(({ let __a: i32 = row_idx; let __b: i32 = (128 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = row_idx; let __b: i32 = (128 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize);
    sized_strscpy((((&raw mut (*(row_mon_data)).prev_name)) as *mut u8), (((((&raw mut (*(row)).name)) as *mut u8)) as *const u8), (((64 as i32)) as u64));
    (*(row_mon_data)).prev_obj_id = (((*(row)).synx_obj) as i32);
    (*(row_mon_data)).prev_sync_id = (*(row)).sync_obj;
    (*(row_mon_data)).prev_state = (*(row)).state;
    (*(row_mon_data)).prev_monitor_head = ((atomic64_read((((((&raw mut (*(row_mon_data)).monitor_head)) as *mut atomic64_t)) as *const atomic64_t))) as u64);
    (*(row_mon_data)).swap_monitor_entries = (!((*(row_mon_data)).swap_monitor_entries));
}

// source line 107
unsafe extern "C" fn __cam_synx_obj_dump_monitor_array(mut row_idx: i32) {
    let mut obj_info: cam_generic_fence_monitor_obj_info = core::mem::zeroed::<cam_generic_fence_monitor_obj_info>();
    let mut row: *mut cam_synx_obj_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_synx_obj_row);
    if (((!(!((*(g_cam_synx_obj_dev)).monitor_data).is_null()))) || ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
        return;
    }
    if (!(((*(((*((*(g_cam_synx_obj_dev)).monitor_data).wrapping_offset(({ let __a: i32 = row_idx; let __b: i32 = (128 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = row_idx; let __b: i32 = (128 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize))).prev_obj_id) != 0)) {
        return;
    }
    row = (((((((&raw mut (*(g_cam_synx_obj_dev)).rows)) as *mut cam_synx_obj_row)).wrapping_offset((row_idx) as isize))) as *mut cam_synx_obj_row);
    (obj_info).name = (((&raw mut (*(row)).name)) as *mut u8);
    (obj_info).obj_id = (((*(row)).synx_obj) as i32);
    (obj_info).state = (*(row)).state;
    (obj_info).monitor_data = ((*((*(g_cam_synx_obj_dev)).monitor_data).wrapping_offset(({ let __a: i32 = row_idx; let __b: i32 = (128 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).wrapping_offset(({ let __a: i32 = row_idx; let __b: i32 = (128 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize);
    (obj_info).fence_type = (((3 as i32)) as u32);
    (obj_info).sync_id = (*(row)).sync_obj;
    (obj_info).monitor_entries = __cam_synx_obj_get_monitor_entries(row_idx);
    (obj_info).prev_monitor_entries = __cam_synx_obj_get_prev_monitor_entries(row_idx);
    cam_generic_fence_dump_monitor_array((((&raw mut (obj_info))) as *mut cam_generic_fence_monitor_obj_info));
}

// source line 136
unsafe extern "C" fn __cam_synx_obj_signal_cb(mut h_synx: u32, mut status: i32, mut data: *mut core::ffi::c_void) {
    let mut signal_sync_obj: cam_synx_obj_signal_sync_obj = core::mem::zeroed::<cam_synx_obj_signal_sync_obj>();
    let mut synx_obj_row: *mut cam_synx_obj_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_synx_obj_row);
    let mut idx: i32 = 0 as i32;
    if (!(!(data).is_null())) {
        { cam_print_log((3 as i32), (36 as i32), (1 as i32), ((b"__cam_synx_obj_signal_cb\0".as_ptr()) as *const u8), (144 as i32), ((b"Invalid data passed to synx obj : No callback function set.\0".as_ptr()) as *const u8));
 };
        return;
    }
    synx_obj_row = ((data) as *mut cam_synx_obj_row);
    if (*(synx_obj_row)).sync_signal_synx {
        return;
    }
    if (((*(synx_obj_row)).synx_obj) != (h_synx)) {
        { cam_print_log((3 as i32), (36 as i32), (1 as i32), ((b"__cam_synx_obj_signal_cb\0".as_ptr()) as *const u8), (157 as i32), ((b"Synx obj: %d callback does not match synx obj: %d in sync table.\0".as_ptr()) as *const u8), h_synx, (*(synx_obj_row)).synx_obj);
 };
        return;
    }
    if (((*(synx_obj_row)).state) == ((0 as u32))) {
        { cam_print_log((3 as i32), (36 as i32), (1 as i32), ((b"__cam_synx_obj_signal_cb\0".as_ptr()) as *const u8), (164 as i32), ((b"Synx obj :%d is in invalid state: %d\0".as_ptr()) as *const u8), (*(synx_obj_row)).synx_obj, (*(synx_obj_row)).state);
 };
        return;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((68719476736 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (36 as i32), (4 as i32), ((b"__cam_synx_obj_signal_cb\0".as_ptr()) as *const u8), (169 as i32), ((b"Synx obj: %d signaled, signal sync obj: %d\0".as_ptr()) as *const u8), (*(synx_obj_row)).synx_obj, (*(synx_obj_row)).sync_obj);
 };
}
 };
    if ((((((*(synx_obj_row)).cb_registered_for_sync) as i32)) != 0) && (((*(synx_obj_row)).sync_cb).is_some())) {
        (signal_sync_obj).synx_obj = (((*(synx_obj_row)).synx_obj) as i32);
        match ((status) as i128) {
            2 => '__kf_sw_1: {
                (signal_sync_obj).status = (2 as i32);
                break '__kf_sw_1;
            },
            4 => '__kf_sw_1: {
                (signal_sync_obj).status = (4 as i32);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { cam_print_log((3 as i32), (36 as i32), (2 as i32), ((b"__cam_synx_obj_signal_cb\0".as_ptr()) as *const u8), (183 as i32), ((b"Synx signal status %d is neither SUCCESS nor CANCEL, custom code?\0".as_ptr()) as *const u8), status);
 };
                (signal_sync_obj).status = (3 as i32);
                break '__kf_sw_1;
            },
        }
        (*(synx_obj_row)).state = (((2 as i32)) as u32);
        (((*(synx_obj_row)).sync_cb).unwrap_unchecked())((*(synx_obj_row)).sync_obj, (((&raw mut (signal_sync_obj))) as *mut cam_synx_obj_signal_sync_obj));
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
            cam_synx_obj_find_obj_in_table((*(synx_obj_row)).synx_obj, (((&raw mut (idx))) as *mut i32));
            cam_generic_fence_update_monitor_array(idx, (((&raw mut (*(g_cam_synx_obj_dev)).dev_lock)) as *mut mutex), (*(g_cam_synx_obj_dev)).monitor_data, (((5 as i32)) as u32));
        }
    }
}

// source line 204
#[inline(always)]
unsafe extern "C" fn __cam_synx_signal_util(mut synx_hdl: u32, mut signal_status: u32) -> i32 {
    return synx_signal((*(g_cam_synx_obj_dev)).session_handle, synx_hdl, signal_status);
}

// source line 210
#[inline(always)]
unsafe extern "C" fn __cam_synx_deregister_cb_util(mut synx_hdl: u32, mut data: *mut core::ffi::c_void) -> i32 {
    let mut cb_params: synx_callback_params = core::mem::zeroed::<synx_callback_params>();
    (cb_params).userdata = data;
    (cb_params).cancel_cb_func = (Option::<unsafe extern "C" fn(u32, i32, *mut core::ffi::c_void)>::None);
    (cb_params).h_synx = synx_hdl;
    (cb_params).cb_func = Some(__cam_synx_obj_signal_cb);
    return synx_cancel_async_wait((*(g_cam_synx_obj_dev)).session_handle, (((&raw mut (cb_params))) as *mut synx_callback_params));
}

// source line 223
#[inline(always)]
unsafe extern "C" fn __cam_synx_create_hdl_util(mut params: *mut synx_create_params) -> i32 {
    return synx_create((*(g_cam_synx_obj_dev)).session_handle, params);
}

// source line 229
#[inline(always)]
unsafe extern "C" fn __cam_synx_release_hdl_util(mut synx_hdl: u32) -> i32 {
    return synx_release((*(g_cam_synx_obj_dev)).session_handle, synx_hdl);
}

// source line 234
#[inline(always)]
unsafe extern "C" fn __cam_synx_import_hdl_util(mut params: *mut synx_import_params) -> i32 {
    return synx_import((*(g_cam_synx_obj_dev)).session_handle, params);
}

// source line 240
#[inline(always)]
unsafe extern "C" fn __cam_synx_register_cb_util(mut cb_params: *mut synx_callback_params) -> i32 {
    return synx_async_wait((*(g_cam_synx_obj_dev)).session_handle, cb_params);
}

// source line 246
unsafe extern "C" fn __cam_synx_obj_release(mut row_idx: i32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut deregister_cb: bool = ((0 as i32)) != 0;
    let mut synx_hdl: u32 = 0 as u32;
    let mut row: *mut cam_synx_obj_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_synx_obj_row);
    spin_lock_bh((((((((&raw mut (*(g_cam_synx_obj_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((row_idx) as isize))) as *mut spinlock));
    row = (((((((&raw mut (*(g_cam_synx_obj_dev)).rows)) as *mut cam_synx_obj_row)).wrapping_offset((row_idx) as isize))) as *mut cam_synx_obj_row);
    synx_hdl = (*(row)).synx_obj;
    if (((*(row)).state) == ((((1 as i32)) as u32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((68719476736 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (36 as i32), (4 as i32), ((b"__cam_synx_obj_release\0".as_ptr()) as *const u8), (260 as i32), ((b"Unsignaled synx obj being released name: %s synx_obj:%d\0".as_ptr()) as *const u8), (((&raw mut (*(row)).name)) as *mut u8), (*(row)).synx_obj);
 };
}
 };
        if (*(row)).cb_registered_for_sync {
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
                cam_generic_fence_update_monitor_array(row_idx, (((&raw mut (*(g_cam_synx_obj_dev)).dev_lock)) as *mut mutex), (*(g_cam_synx_obj_dev)).monitor_data, (((5 as i32)) as u32));
            }
            deregister_cb = ((1 as i32)) != 0;
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
            cam_generic_fence_update_monitor_array(row_idx, (((&raw mut (*(g_cam_synx_obj_dev)).dev_lock)) as *mut mutex), (*(g_cam_synx_obj_dev)).monitor_data, (((4 as i32)) as u32));
        }
        if deregister_cb {
            spin_unlock_bh((((((((&raw mut (*(g_cam_synx_obj_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((row_idx) as isize))) as *mut spinlock));
            rc = __cam_synx_deregister_cb_util(synx_hdl, ((row) as *mut core::ffi::c_void));
            spin_lock_bh((((((((&raw mut (*(g_cam_synx_obj_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((row_idx) as isize))) as *mut spinlock));
            if (rc) != 0 {
                { if core::hint::unlikely((((((debug_mdl) & ((68719476736 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (36 as i32), (4 as i32), ((b"__cam_synx_obj_release\0".as_ptr()) as *const u8), (283 as i32), ((b"Failed to deregister cb for synx hdl: %u rc: %d\0".as_ptr()) as *const u8), synx_hdl, rc);
 };
}
 };
                __cam_synx_obj_dump_monitor_array(row_idx);
            }
        }
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        cam_generic_fence_update_monitor_array(row_idx, (((&raw mut (*(g_cam_synx_obj_dev)).dev_lock)) as *mut mutex), (*(g_cam_synx_obj_dev)).monitor_data, (((7 as i32)) as u32));
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((19 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((19 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
            __cam_synx_obj_dump_monitor_array(row_idx);
        }
        __cam_synx_obj_save_previous_monitor_data(row_idx);
    }
    { if core::hint::unlikely((((((debug_mdl) & ((68719476736 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (36 as i32), (4 as i32), ((b"__cam_synx_obj_release\0".as_ptr()) as *const u8), (301 as i32), ((b"Releasing synx_obj: %d[%s] row_idx: %u\0".as_ptr()) as *const u8), (*(row)).synx_obj, (((&raw mut (*(row)).name)) as *mut u8), row_idx);
 };
}
 };
    memset(((row) as *mut core::ffi::c_void), (0 as i32), (88u64));
    clear_bit(((row_idx) as i64), (((((&raw mut (*(g_cam_synx_obj_dev)).bitmap)) as *mut u64)) as *mut u64));
    spin_unlock_bh((((((((&raw mut (*(g_cam_synx_obj_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((row_idx) as isize))) as *mut spinlock));
    return __cam_synx_release_hdl_util(synx_hdl);
}

// source line 311
unsafe extern "C" fn __cam_synx_obj_find_free_idx(mut idx: *mut u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut bit: bool = false;
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            (*(idx)) = ((find_first_zero_bit((((((&raw mut (*(g_cam_synx_obj_dev)).bitmap)) as *mut u64)) as *const u64), (((256 as i32)) as u64))) as u32);
            if (((*(idx))) >= ((((256 as i32)) as u32))) {
                { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"__cam_synx_obj_find_free_idx\0".as_ptr()) as *const u8), (320 as i32), ((b"Error: Unable to create synx, no free index\0".as_ptr()) as *const u8));
 };
                rc = ((12 as i32)).wrapping_neg();
                break '__kf_loop_1;
            }
            bit = test_and_set_bit((((*(idx))) as i64), (((((&raw mut (*(g_cam_synx_obj_dev)).bitmap)) as *mut u64)) as *mut u64));
        }
        if !(bit) { break '__kf_loop_1; }
    }
    return rc;
}

// source line 331
unsafe extern "C" fn __cam_synx_obj_init_row(mut idx: u32, mut name: *const u8, mut synx_obj: u32) {
    let mut row: *mut cam_synx_obj_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_synx_obj_row);
    spin_lock_bh((((((((&raw mut (*(g_cam_synx_obj_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((idx) as isize))) as *mut spinlock));
    row = (((((((&raw mut (*(g_cam_synx_obj_dev)).rows)) as *mut cam_synx_obj_row)).wrapping_offset((idx) as isize))) as *mut cam_synx_obj_row);
    (*(row)).synx_obj = synx_obj;
    (*(row)).state = (((1 as i32)) as u32);
    sized_strscpy((((&raw mut (*(row)).name)) as *mut u8), name, (((64 as i32)) as u64));
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        cam_generic_fence_update_monitor_array(((idx) as i32), (((&raw mut (*(g_cam_synx_obj_dev)).dev_lock)) as *mut mutex), (*(g_cam_synx_obj_dev)).monitor_data, (0 as u32));
    }
    spin_unlock_bh((((((((&raw mut (*(g_cam_synx_obj_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((idx) as isize))) as *mut spinlock));
}

// source line 349
unsafe extern "C" fn __cam_synx_obj_release_row(mut row_idx: i32) -> i32 {
    if ((((row_idx) < ((0 as i32)))) || (((row_idx) >= ((256 as i32))))) {
        { cam_print_log((3 as i32), (36 as i32), (1 as i32), ((b"__cam_synx_obj_release_row\0".as_ptr()) as *const u8), (352 as i32), ((b"synx row idx: %d is invalid\0".as_ptr()) as *const u8), row_idx);
 };
        return ((22 as i32)).wrapping_neg();
    }
    return __cam_synx_obj_release(row_idx);
}

// source line 359
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_synx_obj_find_obj_in_table(mut synx_obj: u32, mut idx: *mut i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut row: *mut cam_synx_obj_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_synx_obj_row);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((256 as i32)))) { break '__kf_loop_1; }
            spin_lock_bh((((((((&raw mut (*(g_cam_synx_obj_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((i) as isize))) as *mut spinlock));
            row = (((((((&raw mut (*(g_cam_synx_obj_dev)).rows)) as *mut cam_synx_obj_row)).wrapping_offset((i) as isize))) as *mut cam_synx_obj_row);
            if (((((*(row)).state) != ((0 as u32)))) && ((((*(row)).synx_obj) == (synx_obj)))) {
                (*(idx)) = i;
                spin_unlock_bh((((((((&raw mut (*(g_cam_synx_obj_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((i) as isize))) as *mut spinlock));
                rc = (0 as i32);
                break '__kf_loop_1;
            }
            spin_unlock_bh((((((((&raw mut (*(g_cam_synx_obj_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((i) as isize))) as *mut spinlock));
        }
    }
    return rc;
}

// source line 380
unsafe extern "C" fn __cam_synx_obj_release_obj(mut synx_obj: u32, mut idx: *mut i32) -> i32 {
    if (cam_synx_obj_find_obj_in_table(synx_obj, idx)) != 0 {
        { cam_print_log((3 as i32), (36 as i32), (1 as i32), ((b"__cam_synx_obj_release_obj\0".as_ptr()) as *const u8), (383 as i32), ((b"Failed to find synx obj: %d\0".as_ptr()) as *const u8), synx_obj);
 };
        return ((22 as i32)).wrapping_neg();
    }
    return __cam_synx_obj_release((*(idx)));
}

// source line 390
unsafe extern "C" fn __cam_synx_obj_import(mut name: *const u8, mut params: *mut synx_import_params, mut row_idx: *mut i32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut idx: u32 = 0 as u32;
    '__lbl_end: {
        '__lbl_free_idx: {
            rc = ((1 as i32)).wrapping_neg();
            if (__cam_synx_obj_find_free_idx((((&raw mut (idx))) as *mut u32))) != 0 {
                break '__lbl_end;
            }
            rc = __cam_synx_import_hdl_util(params);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (36 as i32), (1 as i32), ((b"__cam_synx_obj_import\0".as_ptr()) as *const u8), (402 as i32), ((b"Synx import failed for fence : %p\0".as_ptr()) as *const u8), ((*(params)).indv).fence);
 };
                break '__lbl_free_idx;
            }
            (*(row_idx)) = ((idx) as i32);
            __cam_synx_obj_init_row(idx, name, (*(((*(params)).indv).new_h_synx)));
            { if core::hint::unlikely((((((debug_mdl) & ((68719476736 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (36 as i32), (4 as i32), ((b"__cam_synx_obj_import\0".as_ptr()) as *const u8), (410 as i32), ((b"Imported synx obj handle: %d[%s] row_idx: %u\0".as_ptr()) as *const u8), (*(((*(params)).indv).new_h_synx)), name, idx);
 };
}
 };
            return rc;
        } // label: free_idx
        clear_bit(((idx) as i64), (((((&raw mut (*(g_cam_synx_obj_dev)).bitmap)) as *mut u64)) as *mut u64));
    } // label: end
    return rc;
    0 as i32
}

// source line 420
unsafe extern "C" fn __cam_synx_map_generic_flags_to_create(mut generic_flags: u32, mut params: *mut synx_create_params) -> i32 {
    if (!(!(params).is_null())) {
        { cam_print_log((3 as i32), (36 as i32), (1 as i32), ((b"__cam_synx_map_generic_flags_to_create\0".as_ptr()) as *const u8), (424 as i32), ((b"Create parameters missing\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    { let __lp = ((&raw mut (*(params)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
    return (0 as i32);
}

// source line 437
unsafe extern "C" fn __cam_synx_map_generic_flags_to_import(mut generic_flags: u32, mut params: *mut synx_import_indv_params) -> i32 {
    if (!(!(params).is_null())) {
        { cam_print_log((3 as i32), (36 as i32), (1 as i32), ((b"__cam_synx_map_generic_flags_to_import\0".as_ptr()) as *const u8), (441 as i32), ((b"Import parameters missing\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    { let __lp = ((&raw mut (*(params)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
    return (0 as i32);
}

// source line 454
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_synx_obj_create(mut name: *const u8, mut flags: u32, mut synx_obj: *mut u32, mut row_idx: *mut i32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut idx: u32 = 0 as u32;
    let mut params: synx_create_params = core::mem::zeroed::<synx_create_params>();
    '__lbl_end: {
        '__lbl_free_idx: {
            rc = ((1 as i32)).wrapping_neg();
            if (__cam_synx_obj_find_free_idx((((&raw mut (idx))) as *mut u32))) != 0 {
                break '__lbl_end;
            }
            (params).fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            (params).name = name;
            (params).flags = (0 as u32);
            (params).h_synx = synx_obj;
            rc = __cam_synx_map_generic_flags_to_create(flags, (((&raw mut (params))) as *mut synx_create_params));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (36 as i32), (1 as i32), ((b"cam_synx_obj_create\0".as_ptr()) as *const u8), (471 as i32), ((b"Failed to generate create flags\0".as_ptr()) as *const u8));
 };
                break '__lbl_free_idx;
            }
            rc = __cam_synx_create_hdl_util((((&raw mut (params))) as *mut synx_create_params));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (36 as i32), (1 as i32), ((b"cam_synx_obj_create\0".as_ptr()) as *const u8), (477 as i32), ((b"Failed to create new synx handle rc: %d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_free_idx;
            }
            (*(row_idx)) = ((idx) as i32);
            __cam_synx_obj_init_row(idx, name, (*(synx_obj)));
            { if core::hint::unlikely((((((debug_mdl) & ((68719476736 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (36 as i32), (4 as i32), ((b"cam_synx_obj_create\0".as_ptr()) as *const u8), (485 as i32), ((b"Created synx obj handle: %d[%s] row_idx: %u\0".as_ptr()) as *const u8), (*(synx_obj)), name, idx);
 };
}
 };
            return rc;
        } // label: free_idx
        clear_bit(((idx) as i64), (((((&raw mut (*(g_cam_synx_obj_dev)).bitmap)) as *mut u64)) as *mut u64));
    } // label: end
    return rc;
    0 as i32
}

// source line 495
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_synx_obj_import_dma_fence(mut name: *const u8, mut flags: u32, mut fence: *mut core::ffi::c_void, mut synx_obj: *mut u32, mut row_idx: *mut i32) -> i32 {
    let mut params: synx_import_params = core::mem::zeroed::<synx_import_params>();
    if (!(!(fence).is_null())) {
        { cam_print_log((3 as i32), (36 as i32), (1 as i32), ((b"cam_synx_obj_import_dma_fence\0".as_ptr()) as *const u8), (502 as i32), ((b"Importing DMA fence failed - fence pointer is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    ((params).indv).flags = (0 as u32);
    ((params).indv).fence = fence;
    ((params).indv).new_h_synx = synx_obj;
    (params).r#type = (((1 as i32)) as u32);
    { let __lp = ((&raw mut ((params).indv).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u32))); *__lp = __nv; __nv };
    if (__cam_synx_map_generic_flags_to_import(flags, (((&raw mut (params).indv)) as *mut synx_import_indv_params))) != 0 {
        { cam_print_log((3 as i32), (36 as i32), (1 as i32), ((b"cam_synx_obj_import_dma_fence\0".as_ptr()) as *const u8), (514 as i32), ((b"Importing DMA fence failed - invalid synx import flags\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    return __cam_synx_obj_import(name, (((&raw mut (params))) as *mut synx_import_params), row_idx);
}

// source line 521
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_synx_obj_internal_signal(mut row_idx: i32, mut signal_synx_obj: *mut cam_synx_obj_signal) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut signal_status: u32 = 0 as u32;
    let mut deregister_cb: bool = false;
    let mut row: *mut cam_synx_obj_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_synx_obj_row);
    '__lbl_end: {
        '__lbl_monitor_dump: {
            deregister_cb = ((0 as i32)) != 0;
            row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_synx_obj_row);
            if ((((row_idx) < ((0 as i32)))) || (((row_idx) >= ((256 as i32))))) {
                { cam_print_log((3 as i32), (36 as i32), (1 as i32), ((b"cam_synx_obj_internal_signal\0".as_ptr()) as *const u8), (531 as i32), ((b"synx obj row idx: %d is invalid\0".as_ptr()) as *const u8), row_idx);
 };
                return ((22 as i32)).wrapping_neg();
            }
            spin_lock_bh((((((((&raw mut (*(g_cam_synx_obj_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((row_idx) as isize))) as *mut spinlock));
            row = (((((((&raw mut (*(g_cam_synx_obj_dev)).rows)) as *mut cam_synx_obj_row)).wrapping_offset((row_idx) as isize))) as *mut cam_synx_obj_row);
            (*(row)).sync_signal_synx = ((1 as i32)) != 0;
            if (((*(row)).state) != ((((1 as i32)) as u32))) {
                { cam_print_log((3 as i32), (36 as i32), (1 as i32), ((b"cam_synx_obj_internal_signal\0".as_ptr()) as *const u8), (543 as i32), ((b"synx obj: %u not in right state: %d to signal\0".as_ptr()) as *const u8), (*(signal_synx_obj)).synx_obj, (*(row)).state);
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_monitor_dump;
            }
            if (((*(row)).synx_obj) != ((*(signal_synx_obj)).synx_obj)) {
                { cam_print_log((3 as i32), (36 as i32), (2 as i32), ((b"cam_synx_obj_internal_signal\0".as_ptr()) as *const u8), (551 as i32), ((b"Trying to signal synx obj: %u in row: %u having a different synx obj: %u\0".as_ptr()) as *const u8), (*(signal_synx_obj)).synx_obj, row_idx, (*(row)).synx_obj);
 };
                rc = (0 as i32);
                break '__lbl_monitor_dump;
            }
            rc = __cam_synx_obj_map_sync_status_util((*(signal_synx_obj)).status, (((&raw mut (signal_status))) as *mut u32));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (36 as i32), (2 as i32), ((b"cam_synx_obj_internal_signal\0".as_ptr()) as *const u8), (560 as i32), ((b"Signaling undefined status: %d for synx obj: %d\0".as_ptr()) as *const u8), (*(signal_synx_obj)).status, (*(signal_synx_obj)).synx_obj);
 };
            }
            if (*(row)).cb_registered_for_sync {
                if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
                    cam_generic_fence_update_monitor_array(row_idx, (((&raw mut (*(g_cam_synx_obj_dev)).dev_lock)) as *mut mutex), (*(g_cam_synx_obj_dev)).monitor_data, (((5 as i32)) as u32));
                }
                deregister_cb = ((1 as i32)) != 0;
            }
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
                cam_generic_fence_update_monitor_array(row_idx, (((&raw mut (*(g_cam_synx_obj_dev)).dev_lock)) as *mut mutex), (*(g_cam_synx_obj_dev)).monitor_data, (((4 as i32)) as u32));
            }
            (*(row)).state = (((2 as i32)) as u32);
            spin_unlock_bh((((((((&raw mut (*(g_cam_synx_obj_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((row_idx) as isize))) as *mut spinlock));
            if deregister_cb {
                rc = __cam_synx_deregister_cb_util((*(signal_synx_obj)).synx_obj, ((row) as *mut core::ffi::c_void));
                if (rc) != 0 {
                    spin_lock_bh((((((((&raw mut (*(g_cam_synx_obj_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((row_idx) as isize))) as *mut spinlock));
                    { cam_print_log((3 as i32), (36 as i32), (1 as i32), ((b"cam_synx_obj_internal_signal\0".as_ptr()) as *const u8), (584 as i32), ((b"Failed to deregister cb for synx: %u rc: %d\0".as_ptr()) as *const u8), (*(signal_synx_obj)).synx_obj, rc);
 };
                    break '__lbl_monitor_dump;
                }
            }
            rc = __cam_synx_signal_util((*(signal_synx_obj)).synx_obj, signal_status);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (36 as i32), (1 as i32), ((b"cam_synx_obj_internal_signal\0".as_ptr()) as *const u8), (592 as i32), ((b"Failed to signal synx hdl: %u with status: %u rc: %d\0".as_ptr()) as *const u8), (*(signal_synx_obj)).synx_obj, signal_status, rc);
 };
                break '__lbl_end;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((68719476736 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (36 as i32), (4 as i32), ((b"cam_synx_obj_internal_signal\0".as_ptr()) as *const u8), (597 as i32), ((b"synx obj: %d signaled with status: %d rc: %d\0".as_ptr()) as *const u8), (*(signal_synx_obj)).synx_obj, signal_status, rc);
 };
}
 };
            return rc;
        } // label: monitor_dump
        __cam_synx_obj_dump_monitor_array(row_idx);
        spin_unlock_bh((((((((&raw mut (*(g_cam_synx_obj_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((row_idx) as isize))) as *mut spinlock));
    } // label: end
    return rc;
    0 as i32
}

// source line 608
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_synx_obj_release(mut release_params: *mut cam_synx_obj_release_params) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut idx: i32 = ((1 as i32)).wrapping_neg();
    if (*(release_params)).use_row_idx {
        rc = __cam_synx_obj_release_row(((*(release_params)).u).synx_row_idx);
        if ((rc) < ((0 as i32))) {
            __cam_synx_obj_dump_monitor_array(((*(release_params)).u).synx_row_idx);
        }
    } else {
        rc = __cam_synx_obj_release_obj(((*(release_params)).u).synx_obj, (((&raw mut (idx))) as *mut i32));
        if ((((rc) < ((0 as i32)))) && (((idx) >= ((0 as i32))))) {
            __cam_synx_obj_dump_monitor_array(idx);
        }
    }
    return rc;
}

// source line 625
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_synx_obj_signal_obj(mut signal_synx_obj: *mut cam_synx_obj_signal) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut idx: u32 = 0 as u32;
    rc = cam_synx_obj_find_obj_in_table((*(signal_synx_obj)).synx_obj, (((((&raw mut (idx))) as *mut u32)) as *mut i32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (36 as i32), (1 as i32), ((b"cam_synx_obj_signal_obj\0".as_ptr()) as *const u8), (632 as i32), ((b"Failed to find synx obj: %u\0".as_ptr()) as *const u8), (*(signal_synx_obj)).synx_obj);
 };
        return ((22 as i32)).wrapping_neg();
    }
    return cam_synx_obj_internal_signal(((idx) as i32), signal_synx_obj);
}

// source line 639
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_synx_obj_register_cb(mut sync_obj: *mut i32, mut row_idx: i32, mut sync_cb: Option<unsafe extern "C" fn(i32, *mut cam_synx_obj_signal_sync_obj) -> i32>) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut synx_obj: u32 = 0 as u32;
    let mut row: *mut cam_synx_obj_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_synx_obj_row);
    let mut cb_params: synx_callback_params = core::mem::zeroed::<synx_callback_params>();
    '__lbl_monitor_dump: {
        rc = (0 as i32);
        if (((!(!(sync_obj).is_null()))) || ((!((sync_cb).is_some())))) {
            { cam_print_log((3 as i32), (36 as i32), (1 as i32), ((b"cam_synx_obj_register_cb\0".as_ptr()) as *const u8), (649 as i32), ((b"Invalid args sync_obj: %p sync_cb: %p\0".as_ptr()) as *const u8), sync_obj, sync_cb);
 };
            return ((22 as i32)).wrapping_neg();
        }
        if ((((row_idx) < ((0 as i32)))) || (((row_idx) >= ((256 as i32))))) {
            { cam_print_log((3 as i32), (36 as i32), (1 as i32), ((b"cam_synx_obj_register_cb\0".as_ptr()) as *const u8), (655 as i32), ((b"synx obj idx: %d is invalid\0".as_ptr()) as *const u8), row_idx);
 };
            return ((22 as i32)).wrapping_neg();
        }
        spin_lock_bh((((((((&raw mut (*(g_cam_synx_obj_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((row_idx) as isize))) as *mut spinlock));
        row = (((((((&raw mut (*(g_cam_synx_obj_dev)).rows)) as *mut cam_synx_obj_row)).wrapping_offset((row_idx) as isize))) as *mut cam_synx_obj_row);
        synx_obj = (*(row)).synx_obj;
        if (((*(row)).state) != ((((1 as i32)) as u32))) {
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
                cam_generic_fence_update_monitor_array(row_idx, (((&raw mut (*(g_cam_synx_obj_dev)).dev_lock)) as *mut mutex), (*(g_cam_synx_obj_dev)).monitor_data, (((2 as i32)) as u32));
            }
            { cam_print_log((3 as i32), (36 as i32), (1 as i32), ((b"cam_synx_obj_register_cb\0".as_ptr()) as *const u8), (671 as i32), ((b"synx obj at idx: %d handle: %d is not active, current state: %d\0".as_ptr()) as *const u8), row_idx, (*(row)).synx_obj, (*(row)).state);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_monitor_dump;
        }
        if (*(row)).cb_registered_for_sync {
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
                cam_generic_fence_update_monitor_array(row_idx, (((&raw mut (*(g_cam_synx_obj_dev)).dev_lock)) as *mut mutex), (*(g_cam_synx_obj_dev)).monitor_data, (((3 as i32)) as u32));
            }
            { cam_print_log((3 as i32), (36 as i32), (2 as i32), ((b"cam_synx_obj_register_cb\0".as_ptr()) as *const u8), (687 as i32), ((b"synx obj at idx: %d handle: %d has already registered a cb for sync: %d\0".as_ptr()) as *const u8), row_idx, (*(row)).synx_obj, (*(row)).sync_obj);
 };
            break '__lbl_monitor_dump;
        }
        (*(row)).sync_cb = sync_cb;
        (*(row)).sync_obj = (*(sync_obj));
        (*(row)).cb_registered_for_sync = ((1 as i32)) != 0;
        (cb_params).userdata = ((row) as *mut core::ffi::c_void);
        (cb_params).cancel_cb_func = (Option::<unsafe extern "C" fn(u32, i32, *mut core::ffi::c_void)>::None);
        (cb_params).h_synx = synx_obj;
        (cb_params).timeout_ms = ((((1 as i32)).wrapping_neg()) as u64);
        (cb_params).cb_func = Some(__cam_synx_obj_signal_cb);
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
            cam_generic_fence_update_monitor_array(row_idx, (((&raw mut (*(g_cam_synx_obj_dev)).dev_lock)) as *mut mutex), (*(g_cam_synx_obj_dev)).monitor_data, (((1 as i32)) as u32));
        }
        spin_unlock_bh((((((((&raw mut (*(g_cam_synx_obj_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((row_idx) as isize))) as *mut spinlock));
        rc = __cam_synx_register_cb_util((((&raw mut (cb_params))) as *mut synx_callback_params));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (36 as i32), (1 as i32), ((b"cam_synx_obj_register_cb\0".as_ptr()) as *const u8), (711 as i32), ((b"Failed to register cb for synx obj: %d rc: %d\0".as_ptr()) as *const u8), synx_obj, rc);
 };
            return rc;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((68719476736 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (36 as i32), (4 as i32), ((b"cam_synx_obj_register_cb\0".as_ptr()) as *const u8), (717 as i32), ((b"CB successfully registered for synx obj: %d for sync_obj: %d\0".as_ptr()) as *const u8), synx_obj, (*(sync_obj)));
 };
}
 };
        return rc;
    } // label: monitor_dump
    __cam_synx_obj_dump_monitor_array(row_idx);
    spin_unlock_bh((((((((&raw mut (*(g_cam_synx_obj_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((row_idx) as isize))) as *mut spinlock));
    return rc;
    0 as i32
}

// source line 727
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_synx_core_recovery(mut cam_core_id: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut client_id: u32 = 0 as u32;
    '__lbl_err: {
        client_id = (((4096 as i32)) as u32);
        match ((cam_core_id) as i128) {
            1 => '__kf_sw_1: {
                client_id = (((12 as i32)) as u32);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_err;
            },
        }
        rc = synx_recover(client_id);
        if (rc) != 0 {
            break '__lbl_err;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((68719476736 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (36 as i32), (4 as i32), ((b"cam_synx_core_recovery\0".as_ptr()) as *const u8), (747 as i32), ((b"Synx recovery for synx_client: %d[%d] success\0".as_ptr()) as *const u8), client_id, cam_core_id);
 };
}
 };
        return rc;
    } // label: err
    { cam_print_log((3 as i32), (36 as i32), (1 as i32), ((b"cam_synx_core_recovery\0".as_ptr()) as *const u8), (753 as i32), ((b"Failed to recover for synx_client: %d rc: %d\0".as_ptr()) as *const u8), client_id, rc);
 };
    return rc;
    0 as i32
}

// source line 757
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __cam_synx_init_session() -> i32 {
    let mut queue_desc: synx_queue_desc = core::mem::zeroed::<synx_queue_desc>();
    let mut params: synx_initialization_params = core::mem::zeroed::<synx_initialization_params>();
    (params).name = (((((&raw mut (cam_synx_session_name))) as *mut u8)) as *const u8);
    (params).ptr = (((&raw mut (queue_desc))) as *mut synx_queue_desc);
    (params).flags = (((1 as i32)) as u32);
    (params).id = (0 as u32);
    (*(g_cam_synx_obj_dev)).session_handle = synx_initialize((((&raw mut (params))) as *mut synx_initialization_params));
    if (!(!((*(g_cam_synx_obj_dev)).session_handle).is_null())) {
        { cam_print_log((3 as i32), (36 as i32), (1 as i32), ((b"__cam_synx_init_session\0".as_ptr()) as *const u8), (769 as i32), ((b"Synx session initialization failed\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((68719476736 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (36 as i32), (4 as i32), ((b"__cam_synx_init_session\0".as_ptr()) as *const u8), (774 as i32), ((b"Synx session initialized: %p\0".as_ptr()) as *const u8), (*(g_cam_synx_obj_dev)).session_handle);
 };
}
 };
    return (0 as i32);
}

// source line 779
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_synx_obj_open() {
    mutex_lock((((&raw mut (*(g_cam_synx_obj_dev)).dev_lock)) as *mut mutex));
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        (*(g_cam_synx_obj_dev)).monitor_data = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((16 as u64), (3264 as u32), ((b"cam_synx_obj_open\0".as_ptr()) as *const u8), (785 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((16 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((16 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut *mut cam_generic_fence_monitor_data);
        if (!(!((*(g_cam_synx_obj_dev)).monitor_data).is_null())) {
            { cam_print_log((3 as i32), (34 as i32), (2 as i32), ((b"cam_synx_obj_open\0".as_ptr()) as *const u8), (789 as i32), ((b"Failed to allocate memory %d\0".as_ptr()) as *const u8), (16 as u64));
 };
        }
    }
    mutex_unlock((((&raw mut (*(g_cam_synx_obj_dev)).dev_lock)) as *mut mutex));
}

// source line 795
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_synx_obj_close() {
    let mut i: i32 = 0 as i32;
    let mut row: *mut cam_synx_obj_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_synx_obj_row);
    mutex_lock((((&raw mut (*(g_cam_synx_obj_dev)).dev_lock)) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((256 as i32)))) { break '__kf_loop_1; }
            row = (((((((&raw mut (*(g_cam_synx_obj_dev)).rows)) as *mut cam_synx_obj_row)).wrapping_offset((i) as isize))) as *mut cam_synx_obj_row);
            if (((*(row)).state) == ((0 as u32))) {
                continue '__kf_loop_1;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((68719476736 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (36 as i32), (4 as i32), ((b"cam_synx_obj_close\0".as_ptr()) as *const u8), (807 as i32), ((b"Releasing synx_obj: %d[%s]\0".as_ptr()) as *const u8), (*(row)).synx_obj, (((&raw mut (*(row)).name)) as *mut u8));
 };
}
 };
            if (*(row)).cb_registered_for_sync {
                if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
                    cam_generic_fence_update_monitor_array(i, (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex), (*(g_cam_synx_obj_dev)).monitor_data, (((6 as i32)) as u32));
                }
                __cam_synx_deregister_cb_util((*(row)).synx_obj, ((row) as *mut core::ffi::c_void));
            }
            if (((*(row)).state) != ((((2 as i32)) as u32))) {
                if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
                    cam_generic_fence_update_monitor_array(i, (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex), (*(g_cam_synx_obj_dev)).monitor_data, (((4 as i32)) as u32));
                }
                __cam_synx_signal_util((*(row)).synx_obj, (((4 as i32)) as u32));
            }
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
                cam_generic_fence_update_monitor_array(i, (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex), (*(g_cam_synx_obj_dev)).monitor_data, (((7 as i32)) as u32));
            }
            __cam_synx_release_hdl_util((*(row)).synx_obj);
            memset(((row) as *mut core::ffi::c_void), (0 as i32), (88u64));
            clear_bit(((i) as i64), (((((&raw mut (*(g_cam_synx_obj_dev)).bitmap)) as *mut u64)) as *mut u64));
        }
    }
    if !((*(g_cam_synx_obj_dev)).monitor_data).is_null() {
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((2 as i32)))) { break '__kf_loop_2; }
                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*((*(g_cam_synx_obj_dev)).monitor_data).wrapping_offset((i) as isize))) as *const core::ffi::c_void)); } } else { { kvfree((((*((*(g_cam_synx_obj_dev)).monitor_data).wrapping_offset((i) as isize))) as *const core::ffi::c_void)); } });
                (*((*(g_cam_synx_obj_dev)).monitor_data).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_monitor_data);
            }
        }
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(g_cam_synx_obj_dev)).monitor_data) as *const core::ffi::c_void)); } } else { { kvfree((((*(g_cam_synx_obj_dev)).monitor_data) as *const core::ffi::c_void)); } });
    (*(g_cam_synx_obj_dev)).monitor_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut cam_generic_fence_monitor_data);
    mutex_unlock((((&raw mut (*(g_cam_synx_obj_dev)).dev_lock)) as *mut mutex));
    { if core::hint::unlikely((((((debug_mdl) & ((68719476736 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (36 as i32), (4 as i32), ((b"cam_synx_obj_close\0".as_ptr()) as *const u8), (855 as i32), ((b"Close on Camera SYNX driver\0".as_ptr()) as *const u8));
 };
}
 };
}

// source line 858
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_synx_obj_driver_init() -> i32 {
    let mut i: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_deinit_driver: {
        g_cam_synx_obj_dev = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((23624u64), (3264 as u32), ((b"cam_synx_obj_driver_init\0".as_ptr()) as *const u8), (862 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((23624u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((23624u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_synx_obj_device);
        if (!(!(g_cam_synx_obj_dev).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        if (__cam_synx_init_session()) != 0 {
            break '__lbl_deinit_driver;
        }
        {
            __mutex_init((((&raw mut (*(g_cam_synx_obj_dev)).dev_lock)) as *mut mutex), ((b"&g_cam_synx_obj_dev->dev_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((256 as i32)))) { break '__kf_loop_1; }
                spinlock_check((((((((&raw mut (*(g_cam_synx_obj_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((i) as isize))) as *mut spinlock));
                (*((((((((&raw mut (*(g_cam_synx_obj_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((i) as isize))) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
            }
        }
        memset((((((&raw mut (*(g_cam_synx_obj_dev)).rows)) as *mut [cam_synx_obj_row; 256])) as *mut core::ffi::c_void), (0 as i32), (22528u64));
        memset((((((&raw mut (*(g_cam_synx_obj_dev)).bitmap)) as *mut [u64; 4])) as *mut core::ffi::c_void), (0 as i32), (32u64));
        bitmap_zero((((&raw mut (*(g_cam_synx_obj_dev)).bitmap)) as *mut u64), (((256 as i32)) as u32));
        set_bit((0 as i64), (((((&raw mut (*(g_cam_synx_obj_dev)).bitmap)) as *mut u64)) as *mut u64));
        { if core::hint::unlikely((((((debug_mdl) & ((68719476736 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (36 as i32), (4 as i32), ((b"cam_synx_obj_driver_init\0".as_ptr()) as *const u8), (880 as i32), ((b"Camera synx obj driver initialized\0".as_ptr()) as *const u8));
 };
}
 };
        return (0 as i32);
    } // label: deinit_driver
    { cam_print_log((3 as i32), (36 as i32), (1 as i32), ((b"cam_synx_obj_driver_init\0".as_ptr()) as *const u8), (884 as i32), ((b"Camera synx obj driver initialization failed\0".as_ptr()) as *const u8));
 };
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((g_cam_synx_obj_dev) as *const core::ffi::c_void)); } } else { { kvfree(((g_cam_synx_obj_dev) as *const core::ffi::c_void)); } });
    g_cam_synx_obj_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_synx_obj_device);
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 890
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_synx_obj_driver_deinit() {
    let mut rc: i32 = 0 as i32;
    if !((*(g_cam_synx_obj_dev)).session_handle).is_null() {
        rc = synx_uninitialize((*(g_cam_synx_obj_dev)).session_handle);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (36 as i32), (1 as i32), ((b"cam_synx_obj_driver_deinit\0".as_ptr()) as *const u8), (899 as i32), ((b"Synx failed to uninitialize session: %p, rc: %d\0".as_ptr()) as *const u8), (*(g_cam_synx_obj_dev)).session_handle, rc);
 };
        }
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((g_cam_synx_obj_dev) as *const core::ffi::c_void)); } } else { { kvfree(((g_cam_synx_obj_dev) as *const core::ffi::c_void)); } });
    g_cam_synx_obj_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_synx_obj_device);
    { if core::hint::unlikely((((((debug_mdl) & ((68719476736 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (36 as i32), (4 as i32), ((b"cam_synx_obj_driver_deinit\0".as_ptr()) as *const u8), (905 as i32), ((b"Camera synx obj driver deinitialized\0".as_ptr()) as *const u8));
 };
}
 };
}

