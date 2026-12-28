// ===========================================================================
// LAYER 1: Module Core Logic — synx_debugfs_util
// Source: qcom/opensource/synx-kernel/msm/synx/synx_debugfs_util.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 18
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_debugfs_util_get_state_name(mut status: u32) -> *mut u8 {
    let mut state: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if ((status) == ((0 as u32))) {
        state = ((b"INV\0".as_ptr()) as *mut u8);
    } else {
        if ((status) == ((((1 as i32)) as u32))) {
            state = ((b"ACT\0".as_ptr()) as *mut u8);
        } else {
            if ((status) == ((((2 as i32)) as u32))) {
                state = ((b"SUC\0".as_ptr()) as *mut u8);
            } else {
                if ((status) == ((((3 as i32)) as u32))) {
                    state = ((b"ERR\0".as_ptr()) as *mut u8);
                } else {
                    if ((status) == ((((4 as i32)) as u32))) {
                        state = ((b"CAN\0".as_ptr()) as *mut u8);
                    } else {
                        if ((status) == ((((5 as i32)) as u32))) {
                            state = ((b"EXT\0".as_ptr()) as *mut u8);
                        } else {
                            if ((status) == ((((6 as i32)) as u32))) {
                                state = ((b"SSR\0".as_ptr()) as *mut u8);
                            } else {
                                if ((((status) > ((((64 as i32)) as u32)))) && (((((status) as u64)) <= ((4294967295 as u64))))) {
                                    state = ((b"CUS\0".as_ptr()) as *mut u8);
                                } else {
                                    state = ((b"???\0".as_ptr()) as *mut u8);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    return state;
}

// source line 44
#[inline(always)]
unsafe extern "C" fn synx_debugfs_util_get_client_data(mut client: *mut synx_client) -> i32 {
    if IS_ERR_OR_NULL(((client) as *const core::ffi::c_void)) {
        return ((2 as i32)).wrapping_neg();
    }
    kref_get((((&raw mut (*(client)).refcount)) as *mut kref));
    return (0 as i32);
}

// source line 52
#[inline(always)]
unsafe extern "C" fn synx_debugfs_util_put_client_data(mut client: *mut synx_client) {
    if (!(IS_ERR_OR_NULL(((client) as *const core::ffi::c_void)))) {
        kref_put((((&raw mut (*(client)).refcount)) as *mut kref), Some(synx_client_destroy));
    }
}

// source line 58
#[inline(always)]
unsafe extern "C" fn synx_debugfs_util_get_handle(mut handle_coredata: *mut synx_handle_coredata) -> i32 {
    if IS_ERR_OR_NULL(((handle_coredata) as *const core::ffi::c_void)) {
        return ((2 as i32)).wrapping_neg();
    }
    kref_get((((&raw mut (*(handle_coredata)).refcount)) as *mut kref));
    return (0 as i32);
}

// source line 66
#[inline(always)]
unsafe extern "C" fn synx_debugfs_util_put_handle(mut handle_coredata: *mut synx_handle_coredata) {
    if (!(IS_ERR_OR_NULL(((handle_coredata) as *const core::ffi::c_void)))) {
        kref_put((((&raw mut (*(handle_coredata)).refcount)) as *mut kref), Some(synx_util_destroy_handle));
    }
}

// source line 72
#[inline(always)]
unsafe extern "C" fn synx_debugfs_util_get_CSL_fence_entry(mut entry: *mut synx_entry_64) -> i32 {
    if IS_ERR_OR_NULL(((entry) as *const core::ffi::c_void)) {
        return ((2 as i32)).wrapping_neg();
    }
    kref_get((((&raw mut (*(entry)).refcount)) as *mut kref));
    return (0 as i32);
}

// source line 80
#[inline(always)]
unsafe extern "C" fn synx_debugfs_util_put_CSL_fence_entry(mut entry: *mut synx_entry_64) {
    if (!(IS_ERR_OR_NULL(((entry) as *const core::ffi::c_void)))) {
        kref_put((((&raw mut (*(entry)).refcount)) as *mut kref), Some(synx_util_destroy_data));
    }
}

// source line 86
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_debugfs_util_is_valid_global_shared_memory_entry(mut entry: *mut synx_global_coredata, mut idx: u32) -> bool {
    let mut i: i32 = 0 as i32;
    if (((!(!(entry).is_null()))) || ((((*(entry)).handle) != (idx)))) {
        return ((0 as i32)) != 0;
    }
    if ((((((((((((*(entry)).status) != 0) || (((*(entry)).handle) != 0))) || (((((*(entry)).refcount) as i32)) != 0))) || (((((*(entry)).num_child) as i32)) != 0))) || (((((*(entry)).subscribers) as i32)) != 0))) || (((((*(entry)).waiters) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            if ((*((((&raw mut (*(entry)).parents)) as *mut u16)).wrapping_offset((i) as isize))) != 0 {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 104
unsafe extern "C" fn synx_debugfs_util_is_valid_dma_handle_range(mut fence_entry: *mut synx_fence_entry) -> bool {
    if (((((((*(fence_entry)).g_handle) >= (lower_handle_id))) && ((((*(fence_entry)).g_handle) <= (upper_handle_id))))) || ((((((*(fence_entry)).l_handle) >= (lower_handle_id))) && ((((*(fence_entry)).l_handle) <= (upper_handle_id)))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 114
unsafe extern "C" fn synx_debugfs_util_print_map_column_values(mut cur: *mut *mut u8, mut end: *mut *mut u8, mut entry: *mut synx_map_entry) {
    if (((synx_columns) & ((((8 as i32)) as i64)))) != 0 {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\t\t%s\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\t\t%s\0".as_ptr()) as *const u8), synx_debugfs_util_get_state_name(synx_util_get_object_status((*(entry)).synx_obj)))) as isize); *__lp = __nv; __nv };
        }
    }
    if (((synx_columns) & ((((2 as i32)) as i64)))) != 0 {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\t\t  %x\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\t\t  %x\0".as_ptr()) as *const u8), (*(entry)).key)) as isize); *__lp = __nv; __nv };
        }
    }
    if (((synx_columns) & ((((512 as i32)) as i64)))) != 0 {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\t  %d\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\t  %d\0".as_ptr()) as *const u8), kref_read((((((&raw mut (*(entry)).refcount)) as *mut kref)) as *const kref)))) as isize); *__lp = __nv; __nv };
        }
    }
    if (((synx_columns) & ((((4 as i32)) as i64)))) != 0 {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\t  %d\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\t  %d\0".as_ptr()) as *const u8), (*((*(entry)).synx_obj)).num_bound_synxs)) as isize); *__lp = __nv; __nv };
        }
    }
    if (((synx_columns) & ((((64 as i32)) as i64)))) != 0 {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\t\t  %d\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\t\t  %d\0".as_ptr()) as *const u8), (*((*(entry)).synx_obj)).global_idx)) as isize); *__lp = __nv; __nv };
        }
    }
    if (((synx_columns) & ((((256 as i32)) as i64)))) != 0 {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\t\t  %d\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\t\t  %d\0".as_ptr()) as *const u8), (*((*(entry)).synx_obj)).map_count)) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\t-------------------------------------\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\t-------------------------------------\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"-----------------------------------------\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"-----------------------------------------\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"-----------\n\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"-----------\n\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
}

// source line 136
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_debugfs_util_print_hash_table(mut cur: *mut *mut u8, mut end: *mut *mut u8, mut is_global: bool) {
    let mut map_entry: *mut synx_map_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_map_entry);
    let mut synx_obj: *mut synx_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_coredata);
    let mut key: u32 = 0 as u32;
    if is_global {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\t-------------GLOBAL MAP TABLE------------\n\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\t-------------GLOBAL MAP TABLE------------\n\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    } else {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\t-------------LOCAL MAP TABLE------------\n\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\t-------------LOCAL MAP TABLE------------\n\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\t\t\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\t\t\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    if (((synx_columns) & ((((8 as i32)) as i64)))) != 0 {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"|  STATUS  |\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"|  STATUS  |\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    if (((synx_columns) & ((((2 as i32)) as i64)))) != 0 {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"|  HANDLE  |\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"|  HANDLE  |\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    if (((synx_columns) & ((((512 as i32)) as i64)))) != 0 {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"|  REF CNT |\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"|  REF CNT |\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    if (((synx_columns) & ((((4 as i32)) as i64)))) != 0 {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"| NUM BOUND |\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"| NUM BOUND |\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    if (((synx_columns) & ((((64 as i32)) as i64)))) != 0 {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"| GLOBAL INDEX |\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"| GLOBAL INDEX |\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    if (((synx_columns) & ((((256 as i32)) as i64)))) != 0 {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"|  MAP CNT |\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"|  MAP CNT |\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        key = lower_handle_id;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = key; let __nv = (__old).wrapping_add(1); key = __nv; __old }; }
            if !(((key) <= (upper_handle_id))) { break '__kf_loop_1; }
            map_entry = synx_util_get_map_entry(key);
            if (((((((IS_ERR_OR_NULL(((map_entry) as *const core::ffi::c_void))) as i32)) != 0) || ((((IS_ERR_OR_NULL((((*(map_entry)).synx_obj) as *const core::ffi::c_void))) as i32)) != 0))) || ((((((is_global) as i32)) ^ (((synx_util_is_global_handle(key)) as i32)))) != 0)) {
                synx_util_release_map_entry(map_entry);
                continue '__kf_loop_1;
            }
            synx_obj = (*(map_entry)).synx_obj;
            synx_util_get_object(synx_obj);
            mutex_lock((((&raw mut (*(synx_obj)).obj_lock)) as *mut mutex));
            synx_debugfs_util_print_map_column_values(cur, end, map_entry);
            mutex_unlock((((&raw mut (*(synx_obj)).obj_lock)) as *mut mutex));
            synx_util_put_object(synx_obj);
            synx_util_release_map_entry(map_entry);
        }
    }
}

// source line 183
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_debugfs_util_print_dma_fence(mut cur: *mut *mut u8, mut end: *mut *mut u8) {
    let mut curr: *mut synx_fence_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_fence_entry);
    let mut tmp: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut fence_entry: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    let mut map_itr: u32 = 0 as u32;
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\t-------------DMA FENCE MAP TABLE------------\n\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\t-------------DMA FENCE MAP TABLE------------\n\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    if (((synx_columns) & ((((16 as i32)) as i64)))) != 0 {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"|         DMA FENCE           |\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"|         DMA FENCE           |\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    if (((synx_columns) & ((((8 as i32)) as i64)))) != 0 {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"|   STATUS   |\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"|   STATUS   |\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    if (((synx_columns) & ((((2 as i32)) as i64)))) != 0 {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"|         HANDLE          |\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"|         HANDLE          |\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    if (((synx_columns) & ((((512 as i32)) as i64)))) != 0 {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"|    REF CNT   |\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"|    REF CNT   |\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    spin_lock_bh((((&raw mut (*((*(synx_dev)).native)).fence_map_lock)) as *mut spinlock));
    {
        { { let __v: u32 = (0 as u32); map_itr = __v; __v }; { let __v: *mut synx_fence_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_fence_entry); curr = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = map_itr; let __nv = (__old).wrapping_add(1); map_itr = __nv; __old }; }
            if !(((((curr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_fence_entry)))) && (((((map_itr) as u64)) < ((1024 as u64)))))) { break '__kf_loop_1; }
            {
                curr = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (*((*(synx_dev)).native)).fence_map)) as *mut hlist_head)).wrapping_offset((map_itr) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_fence_entry) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_fence_entry) }) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut synx_fence_entry = { let mut ____ptr: *mut hlist_node = tmp;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_fence_entry) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_fence_entry) }) }; curr = __v; __v }; }
                    if !(((!(curr).is_null()) && (((1 as i32)) != 0))) { break '__kf_loop_2; }
                    if IS_ERR_OR_NULL(((curr) as *const core::ffi::c_void)) {
                        continue '__kf_loop_2;
                    }
                    fence_entry = (((*(curr)).key) as *mut dma_fence);
                    dma_fence_get(fence_entry);
                    if synx_debugfs_util_is_valid_dma_handle_range(curr) {
                        if (((synx_columns) & ((((16 as i32)) as i64)))) != 0 {
                            if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\t%p\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
                                { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\t%p\0".as_ptr()) as *const u8), fence_entry)) as isize); *__lp = __nv; __nv };
                            }
                        }
                        if (((synx_columns) & ((((8 as i32)) as i64)))) != 0 {
                            if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\t\t%s\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
                                { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\t\t%s\0".as_ptr()) as *const u8), synx_debugfs_util_get_state_name(__fence_state(fence_entry, ((0 as i32)) != 0)))) as isize); *__lp = __nv; __nv };
                            }
                        }
                        if (((synx_columns) & ((((2 as i32)) as i64)))) != 0 {
                            {
                                if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\t\t%d\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
                                    { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\t\t%d\0".as_ptr()) as *const u8), (*(curr)).g_handle)) as isize); *__lp = __nv; __nv };
                                }
                            }
                            {
                                if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\t%d\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
                                    { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\t%d\0".as_ptr()) as *const u8), (*(curr)).l_handle)) as isize); *__lp = __nv; __nv };
                                }
                            }
                        }
                        if (((synx_columns) & ((((512 as i32)) as i64)))) != 0 {
                            if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\t\t%d\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
                                { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\t\t%d\0".as_ptr()) as *const u8), kref_read((((((&raw mut (*(fence_entry)).refcount)) as *mut kref)) as *const kref)))) as isize); *__lp = __nv; __nv };
                            }
                        }
                        {
                            if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\t-------------------------------------\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
                                { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\t-------------------------------------\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
                            }
                        }
                        {
                            if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"-----------------------------------------\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
                                { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"-----------------------------------------\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
                            }
                        }
                        {
                            if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"-----------\n\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
                                { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"-----------\n\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
                            }
                        }
                    }
                    dma_fence_put(fence_entry);
                }
            }
        }
    }
    spin_unlock_bh((((&raw mut (*((*(synx_dev)).native)).fence_map_lock)) as *mut spinlock));
}

// source line 234
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_debugfs_util_print_csl_fence(mut cur: *mut *mut u8, mut end: *mut *mut u8) {
    let mut itr: u32 = 0 as u32;
    let mut rc: u32 = (0 as u32);
    let mut curr: *mut synx_entry_64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_entry_64);
    let mut tmp: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut map_entry: *mut synx_map_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_map_entry);
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\t------------- CSL FENCE MAP TABLE------------\n\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\t------------- CSL FENCE MAP TABLE------------\n\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    if (((synx_columns) & ((((16 as i32)) as i64)))) != 0 {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"|           CSL FENCE        |\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"|           CSL FENCE        |\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    if (((synx_columns) & ((((8 as i32)) as i64)))) != 0 {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"|   STATUS   |\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"|   STATUS   |\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    if (((synx_columns) & ((((2 as i32)) as i64)))) != 0 {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"|    HANDLE   |\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"|    HANDLE   |\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    if (((synx_columns) & ((((512 as i32)) as i64)))) != 0 {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"|    REF CNT   |\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"|    REF CNT   |\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    spin_lock_bh((((&raw mut (*((*(synx_dev)).native)).csl_map_lock)) as *mut spinlock));
    {
        { { let __v: u32 = (0 as u32); itr = __v; __v }; { let __v: *mut synx_entry_64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_entry_64); curr = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = itr; let __nv = (__old).wrapping_add(1); itr = __nv; __old }; }
            if !(((((curr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_entry_64)))) && (((((itr) as u64)) < ((256 as u64)))))) { break '__kf_loop_1; }
            {
                curr = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (*((*(synx_dev)).native)).csl_fence_map)) as *mut hlist_head)).wrapping_offset((itr) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_entry_64) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_entry_64) }) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut synx_entry_64 = { let mut ____ptr: *mut hlist_node = tmp;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_entry_64) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_entry_64) }) }; curr = __v; __v }; }
                    if !(((!(curr).is_null()) && (((1 as i32)) != 0))) { break '__kf_loop_2; }
                    rc = ((synx_debugfs_util_get_CSL_fence_entry(curr)) as u32);
                    if (rc) != 0 {
                        spin_unlock_bh((((&raw mut (*((*(synx_dev)).native)).csl_map_lock)) as *mut spinlock));
                        return;
                    }
                    if (((((*((((&raw mut (*(curr)).data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) >= (lower_handle_id))) && ((((*((((&raw mut (*(curr)).data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) <= (upper_handle_id)))) {
                        if (((synx_columns) & ((((16 as i32)) as i64)))) != 0 {
                            if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"%llu\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
                                { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"%llu\0".as_ptr()) as *const u8), (*(curr)).key)) as isize); *__lp = __nv; __nv };
                            }
                        }
                        if (((synx_columns) & ((((8 as i32)) as i64)))) != 0 {
                            map_entry = synx_util_get_map_entry((*((((&raw mut (*(curr)).data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
                            if (((!(IS_ERR_OR_NULL(((map_entry) as *const core::ffi::c_void))))) && ((!(IS_ERR_OR_NULL((((*(map_entry)).synx_obj) as *const core::ffi::c_void)))))) {
                                {
                                    if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\t%s\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
                                        { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\t%s\0".as_ptr()) as *const u8), synx_debugfs_util_get_state_name(synx_util_get_object_status((*(map_entry)).synx_obj)))) as isize); *__lp = __nv; __nv };
                                    }
                                }
                                synx_util_release_map_entry(map_entry);
                            }
                        }
                        if (((synx_columns) & ((((2 as i32)) as i64)))) != 0 {
                            if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\t\t%d\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
                                { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\t\t%d\0".as_ptr()) as *const u8), (*((((&raw mut (*(curr)).data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) as isize); *__lp = __nv; __nv };
                            }
                        }
                        if (((synx_columns) & ((((512 as i32)) as i64)))) != 0 {
                            if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\t%d\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
                                { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\t%d\0".as_ptr()) as *const u8), kref_read((((((&raw mut (*(curr)).refcount)) as *mut kref)) as *const kref)))) as isize); *__lp = __nv; __nv };
                            }
                        }
                        {
                            if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\t-------------------------------------\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
                                { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\t-------------------------------------\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
                            }
                        }
                        {
                            if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"-----------------------------------------\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
                                { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"-----------------------------------------\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
                            }
                        }
                        {
                            if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"-----------\n\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
                                { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"-----------\n\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
                            }
                        }
                    }
                    synx_debugfs_util_put_CSL_fence_entry(curr);
                }
            }
        }
    }
    spin_unlock_bh((((&raw mut (*((*(synx_dev)).native)).csl_map_lock)) as *mut spinlock));
}

// source line 287
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_debugfs_util_print_global_shared_memory(mut cur: *mut *mut u8, mut end: *mut *mut u8) {
    let mut synx_global_entry: synx_global_coredata = core::mem::zeroed::<synx_global_coredata>();
    let mut i: u32 = 0 as u32;
    let mut idx: u32 = 0 as u32;
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\t  ------------- GLOBAL SHARED MEMORY ------------\n\t\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\t  ------------- GLOBAL SHARED MEMORY ------------\n\t\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    if (((synx_columns) & ((((8 as i32)) as i64)))) != 0 {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"|  STATUS  |\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"|  STATUS  |\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    if (((synx_columns) & ((((2 as i32)) as i64)))) != 0 {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"|  HANDLE  |\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"|  HANDLE  |\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    if (((synx_columns) & ((((512 as i32)) as i64)))) != 0 {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"|  REF CNT |\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"|  REF CNT |\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    if (((synx_columns) & ((((1024 as i32)) as i64)))) != 0 {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"| NUM CHILD |\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"| NUM CHILD |\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    if (((synx_columns) & ((((2048 as i32)) as i64)))) != 0 {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"| SUBSCRIBERS |\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"| SUBSCRIBERS |\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    if (((synx_columns) & ((((4096 as i32)) as i64)))) != 0 {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"| WAITERS |\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"| WAITERS |\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    if (((synx_columns) & ((((8192 as i32)) as i64)))) != 0 {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"|    PARENTS    |\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"|    PARENTS    |\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        idx = lower_handle_id;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((idx) <= (upper_handle_id))) { break '__kf_loop_1; }
            if (((!(synx_fetch_global_shared_memory_handle_details(idx, (((&raw mut (synx_global_entry))) as *mut synx_global_coredata))))) || ((!(synx_debugfs_util_is_valid_global_shared_memory_entry((((&raw mut (synx_global_entry))) as *mut synx_global_coredata), idx))))) {
                continue '__kf_loop_1;
            }
            if (((synx_columns) & ((((8 as i32)) as i64)))) != 0 {
                if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\t   %s\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
                    { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\t   %s\0".as_ptr()) as *const u8), synx_debugfs_util_get_state_name((synx_global_entry).status))) as isize); *__lp = __nv; __nv };
                }
            }
            if (((synx_columns) & ((((2 as i32)) as i64)))) != 0 {
                if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\t\t%x\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
                    { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\t\t%x\0".as_ptr()) as *const u8), (synx_global_entry).handle)) as isize); *__lp = __nv; __nv };
                }
            }
            if (((synx_columns) & ((((512 as i32)) as i64)))) != 0 {
                if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\t\t%d\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
                    { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\t\t%d\0".as_ptr()) as *const u8), (((synx_global_entry).refcount) as i32))) as isize); *__lp = __nv; __nv };
                }
            }
            if (((synx_columns) & ((((1024 as i32)) as i64)))) != 0 {
                if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\t\t%d\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
                    { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\t\t%d\0".as_ptr()) as *const u8), (((synx_global_entry).num_child) as i32))) as isize); *__lp = __nv; __nv };
                }
            }
            if (((synx_columns) & ((((2048 as i32)) as i64)))) != 0 {
                if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\t%d\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
                    { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\t%d\0".as_ptr()) as *const u8), (((synx_global_entry).subscribers) as i32))) as isize); *__lp = __nv; __nv };
                }
            }
            if (((synx_columns) & ((((4096 as i32)) as i64)))) != 0 {
                if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\t\t%d\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
                    { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\t\t%d\0".as_ptr()) as *const u8), (((synx_global_entry).waiters) as i32))) as isize); *__lp = __nv; __nv };
                }
            }
            if (((synx_columns) & ((((8192 as i32)) as i64)))) != 0 {
                {
                    i = (0 as u32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_2; }
                        if ((*((((&raw mut (synx_global_entry).parents)) as *mut u16)).wrapping_offset((i) as isize))) != 0 {
                            if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"   %2u\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
                                { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"   %2u\0".as_ptr()) as *const u8), (((*((((&raw mut (synx_global_entry).parents)) as *mut u16)).wrapping_offset((i) as isize))) as i32))) as isize); *__lp = __nv; __nv };
                            }
                        }
                    }
                }
            }
            {
                if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\t-------------------------------------\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
                    { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\t-------------------------------------\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
                }
            }
            {
                if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"-----------------------------------------\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
                    { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"-----------------------------------------\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
                }
            }
            {
                if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"-----------\n\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
                    { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"-----------\n\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
                }
            }
        }
    }
}

// source line 343
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_debugfs_util_print_client_table(mut cur: *mut *mut u8, mut end: *mut *mut u8) {
    let mut rc: u32 = 0 as u32;
    let mut curr: *mut synx_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_client);
    let mut tmp: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut tmp2: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut curr2: *mut synx_handle_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_handle_coredata);
    let mut client_map_itr: u32 = 0 as u32;
    let mut handle_map_itr: u32 = 0 as u32;
    let mut ____ptr: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut ____ptr__1: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut ____ptr__2: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut ____ptr__3: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    '__lbl_bail: {
        rc = (0 as u32);
        curr2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_handle_coredata);
        {
            if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\t ------------- CLIENT MAP TABLE------------\n\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
                { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\t ------------- CLIENT MAP TABLE------------\n\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
            }
        }
        if (((synx_columns) & ((((16384 as i32)) as i64)))) != 0 {
            if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"| CLIENT ID |\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
                { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"| CLIENT ID |\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
            }
        }
        if (((synx_columns) & ((((512 as i32)) as i64)))) != 0 {
            if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"|CLIENT REF COUNT|\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
                { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"|CLIENT REF COUNT|\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
            }
        }
        if (((synx_columns) & ((((2 as i32)) as i64)))) != 0 {
            if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"| HANDLE ID |\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
                { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"| HANDLE ID |\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
            }
        }
        if (((synx_columns) & ((((512 as i32)) as i64)))) != 0 {
            if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"|REF COUNT|\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
                { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"|REF COUNT|\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
            }
        }
        if (((synx_columns) & ((((128 as i32)) as i64)))) != 0 {
            if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"|REL COUNT|\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
                { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"|REL COUNT|\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
            }
        }
        {
            if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
                { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
            }
        }
        spin_lock_bh((((&raw mut (*((*(synx_dev)).native)).metadata_map_lock)) as *mut spinlock));
        {
            { { let __v: u32 = (0 as u32); client_map_itr = __v; __v }; { let __v: *mut synx_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_client); curr = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = client_map_itr; let __nv = (__old).wrapping_add(1); client_map_itr = __nv; __old }; }
                if !(((((curr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_client)))) && (((((client_map_itr) as u64)) < ((256 as u64)))))) { break '__kf_loop_1; }
                {
                    curr = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (*((*(synx_dev)).native)).client_metadata_map)) as *mut hlist_head)).wrapping_offset((client_map_itr) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((264912 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_client) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_client) }) };
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut synx_client = { let mut ____ptr__1: *mut hlist_node = tmp;
(if !(____ptr__1).is_null() { { {
}
(((((((____ptr__1) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((264912 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_client) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_client) }) }; curr = __v; __v }; }
                        if !(((!(curr).is_null()) && (((1 as i32)) != 0))) { break '__kf_loop_2; }
                        rc = ((synx_debugfs_util_get_client_data(curr)) as u32);
                        if (rc) != 0 {
                            break '__lbl_bail;
                        }
                        spin_lock_bh((((&raw mut (*(curr)).handle_map_lock)) as *mut spinlock));
                        {
                            { { let __v: u32 = (0 as u32); handle_map_itr = __v; __v }; { let __v: *mut synx_handle_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_handle_coredata); curr2 = __v; __v } };
                            let mut __kf_first_3: bool = true;
                            '__kf_loop_3: loop {
                                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = handle_map_itr; let __nv = (__old).wrapping_add(1); handle_map_itr = __nv; __old }; }
                                if !(((((curr2) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_handle_coredata)))) && (((((handle_map_itr) as u64)) < ((256 as u64)))))) { break '__kf_loop_3; }
                                {
                                    curr2 = { let mut ____ptr__2: *mut hlist_node = (*((((((((&raw mut (*(curr)).handle_map)) as *mut hlist_head)).wrapping_offset((handle_map_itr) as isize))) as *mut hlist_head))).first;
(if !(____ptr__2).is_null() { { {
}
(((((((____ptr__2) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_handle_coredata) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_handle_coredata) }) };
                                    let mut __kf_first_4: bool = true;
                                    '__kf_loop_4: loop {
                                        if __kf_first_4 { __kf_first_4 = false; } else { { let __v: *mut synx_handle_coredata = { let mut ____ptr__3: *mut hlist_node = tmp2;
(if !(____ptr__3).is_null() { { {
}
(((((((____ptr__3) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_handle_coredata) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_handle_coredata) }) }; curr2 = __v; __v }; }
                                        if !(((!(curr2).is_null()) && (((1 as i32)) != 0))) { break '__kf_loop_4; }
                                        rc = ((synx_debugfs_util_get_handle(curr2)) as u32);
                                        if (rc) != 0 {
                                            spin_unlock_bh((((&raw mut (*(curr)).handle_map_lock)) as *mut spinlock));
                                            synx_debugfs_util_put_client_data(curr);
                                            break '__lbl_bail;
                                        }
                                        if (((((*(curr2)).key) >= (lower_handle_id))) && ((((*(curr2)).key) <= (upper_handle_id)))) {
                                            if (((synx_columns) & ((((16384 as i32)) as i64)))) != 0 {
                                                if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\t%llu\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
                                                    { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\t%llu\0".as_ptr()) as *const u8), (*(curr)).id)) as isize); *__lp = __nv; __nv };
                                                }
                                            }
                                            if (((synx_columns) & ((((512 as i32)) as i64)))) != 0 {
                                                if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\t\t%d\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
                                                    { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\t\t%d\0".as_ptr()) as *const u8), kref_read((((((&raw mut (*(curr)).refcount)) as *mut kref)) as *const kref)))) as isize); *__lp = __nv; __nv };
                                                }
                                            }
                                            if (((synx_columns) & ((((2 as i32)) as i64)))) != 0 {
                                                if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\t%d\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
                                                    { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\t%d\0".as_ptr()) as *const u8), (*(curr2)).key)) as isize); *__lp = __nv; __nv };
                                                }
                                            }
                                            if (((synx_columns) & ((((512 as i32)) as i64)))) != 0 {
                                                if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\t\t%d\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
                                                    { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\t\t%d\0".as_ptr()) as *const u8), kref_read((((((&raw mut (*(curr2)).refcount)) as *mut kref)) as *const kref)))) as isize); *__lp = __nv; __nv };
                                                }
                                            }
                                            if (((synx_columns) & ((((128 as i32)) as i64)))) != 0 {
                                                if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\t\t%d\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
                                                    { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\t\t%d\0".as_ptr()) as *const u8), (*(curr2)).rel_count)) as isize); *__lp = __nv; __nv };
                                                }
                                            }
                                            {
                                                if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\t-------------------------------------\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
                                                    { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\t-------------------------------------\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
                                                }
                                            }
                                            {
                                                if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"-----------------------------------------\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
                                                    { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"-----------------------------------------\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
                                                }
                                            }
                                            {
                                                if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"-----------\n\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
                                                    { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"-----------\n\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
                                                }
                                            }
                                        }
                                        synx_debugfs_util_put_handle(curr2);
                                    }
                                }
                            }
                        }
                        spin_unlock_bh((((&raw mut (*(curr)).handle_map_lock)) as *mut spinlock));
                        synx_debugfs_util_put_client_data(curr);
                    }
                }
            }
        }
    } // label: bail
    spin_unlock_bh((((&raw mut (*((*(synx_dev)).native)).metadata_map_lock)) as *mut spinlock));
}

// source line 408
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_debugfs_util_load_help_content(mut cur: *mut *mut u8, mut end: *mut *mut u8) {
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\n\tSynx tables Supported for debugfs with the column names:\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\n\tSynx tables Supported for debugfs with the column names:\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\n\tGLOBAL/LOCAL MAP COLUMNS : STATUS, ID, REF_CNT, BOUND,\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\n\tGLOBAL/LOCAL MAP COLUMNS : STATUS, ID, REF_CNT, BOUND,\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\tGLOBAL INDEX, MAP CNT\n\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\tGLOBAL INDEX, MAP CNT\n\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\tGLOBAL SHARED MEMORY COLUMNS : STATUS, ID,\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\tGLOBAL SHARED MEMORY COLUMNS : STATUS, ID,\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"REF_CNT, NUM_CHILD, \tSUBSCRIBERS, WAITERS, PARENTS\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"REF_CNT, NUM_CHILD, \tSUBSCRIBERS, WAITERS, PARENTS\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\n\tCLIENT MAP COLUMNS : CLIENT_ID, REF_CNT, REL_CNT, ID\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\n\tCLIENT MAP COLUMNS : CLIENT_ID, REF_CNT, REL_CNT, ID\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\n\tDMA FENCE COLUMNS: STATUS, ID, REF_CNT, DMA FENCE\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\n\tDMA FENCE COLUMNS: STATUS, ID, REF_CNT, DMA FENCE\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\n\tINSTRUCTIONS TO BE FOLLOWED:\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\n\tINSTRUCTIONS TO BE FOLLOWED:\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\n\tTO PRINT CHOOSE THE COLUMNS ACCORDINGLY AND ADD UP THE\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\n\tTO PRINT CHOOSE THE COLUMNS ACCORDINGLY AND ADD UP THE\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\tHEXADECIMAL VALUES & PASS THE ADDED UP VALUES FOR COLUMN ALONG\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\tHEXADECIMAL VALUES & PASS THE ADDED UP VALUES FOR COLUMN ALONG\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"WITH TABLE SELECTION VALUE AS SHOWN BELOW:\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"WITH TABLE SELECTION VALUE AS SHOWN BELOW:\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\tSet Below Values for Column selection\n\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\tSet Below Values for Column selection\n\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\n\tNAME_COLUMN       = 0x0001\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\n\tNAME_COLUMN       = 0x0001\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\tID_COLUMN         = 0x0002\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\tID_COLUMN         = 0x0002\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\tBOUND_COLUMN      = 0x0004\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\tBOUND_COLUMN      = 0x0004\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\tSTATUS_COLUMN     = 0x0008\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\tSTATUS_COLUMN     = 0x0008\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\tFENCE_COLUMN      = 0x0010\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\tFENCE_COLUMN      = 0x0010\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\tCOREDATA_COLUMN   = 0x0020\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\tCOREDATA_COLUMN   = 0x0020\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\tGLOBAL_IDX_COLUMN = 0x0040\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\tGLOBAL_IDX_COLUMN = 0x0040\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\tREL_CNT_COLUMN    = 0x0080\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\tREL_CNT_COLUMN    = 0x0080\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\tMAP_CNT_COLUMN    = 0x0100\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\tMAP_CNT_COLUMN    = 0x0100\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\tREF_CNT_COLUMN    = 0x0200\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\tREF_CNT_COLUMN    = 0x0200\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\tNUM_CHILD_COLUMN  = 0x0400\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\tNUM_CHILD_COLUMN  = 0x0400\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\tSUBSCRIBERS_COLUMN= 0x0800\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\tSUBSCRIBERS_COLUMN= 0x0800\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\tWAITERS_COLUMN    = 0x1000\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\tWAITERS_COLUMN    = 0x1000\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\tPARENTS_COLUMN    = 0x2000\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\tPARENTS_COLUMN    = 0x2000\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\tCLIENT_ID_COLUMN  = 0x4000\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\tCLIENT_ID_COLUMN  = 0x4000\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\n\tSet Below Values for Table selection\n\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\n\tSet Below Values for Table selection\n\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\tLOCAL_HASHTABLE   = 0x00010000\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\tLOCAL_HASHTABLE   = 0x00010000\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\tGLOBAL_HASHTABLE  = 0x00020000\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\tGLOBAL_HASHTABLE  = 0x00020000\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\tCLIENT_HASHTABLE  = 0x00040000\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\tCLIENT_HASHTABLE  = 0x00040000\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\tGLOBAL_SHARED_MEM = 0x00080000\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\tGLOBAL_SHARED_MEM = 0x00080000\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\tDMA_FENCE_MAP     = 0x00100000\n\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\tDMA_FENCE_MAP     = 0x00100000\n\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\tExample : To select Global map & all its columns :\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\tExample : To select Global map & all its columns :\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\t echo 0x2034E>column_level\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\t echo 0x2034E>column_level\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\t Last four digits in hexadecimal flag\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\t Last four digits in hexadecimal flag\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b" is dedicated for setting columns,\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b" is dedicated for setting columns,\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\tuser can even set \"FFFF\" to set all columns\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\tuser can even set \"FFFF\" to set all columns\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\t Instead of passing 0x2034E, \tuser can even pass\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\t Instead of passing 0x2034E, \tuser can even pass\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b" 0x2FFFF to fetch the same\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b" 0x2FFFF to fetch the same\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\n\tUser can set Handle Range with echo command as shown below\n\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\n\tUser can set Handle Range with echo command as shown below\n\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\techo 1048577-1048580>synx_table\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\techo 1048577-1048580>synx_table\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\tFor single handle : echo \"1048577\">synx_table\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\tFor single handle : echo \"1048577\">synx_table\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\tHandle range can be set in hexadecimal values as shown below:\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\tHandle range can be set in hexadecimal values as shown below:\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\techo 0x100001-10000f>synx_table\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\techo 0x100001-10000f>synx_table\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\tSingle handle : echo 0x100001>synx_table\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\tSingle handle : echo 0x100001>synx_table\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\n\tTo print info on console : cat synx_table\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\n\tTo print info on console : cat synx_table\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\n\tHandle states :\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\n\tHandle states :\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\tACT : SYNX_STATE_ACTIVE\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\tACT : SYNX_STATE_ACTIVE\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\tINV : SYNX_STATE_INVALID\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\tINV : SYNX_STATE_INVALID\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\tERR : SYNX_STATE_SIGNALED_ERROR\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\tERR : SYNX_STATE_SIGNALED_ERROR\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\tSUC : SYNX_STATE_SIGNALED_SUCCESS\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\tSUC : SYNX_STATE_SIGNALED_SUCCESS\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\tCAN : SYNX_STATE_SIGNALED_CANCELLED\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\tCAN : SYNX_STATE_SIGNALED_CANCELLED\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\tEXT : SYNX_STATE_SIGNALED_EXTERNAL\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\tEXT : SYNX_STATE_SIGNALED_EXTERNAL\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\tSSR : SYNX_STATE_SIGNALED_SSR\n\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\tSSR : SYNX_STATE_SIGNALED_SSR\n\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\tCUS : CUSTOM SIGNAL\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\tCUS : CUSTOM SIGNAL\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\t??? : UNKNOWN / UNDEFINED\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\t??? : UNKNOWN / UNDEFINED\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\n\tAdditional information:\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\n\tAdditional information:\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\tNo need to set handle ID range and column or table selection\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\tNo need to set handle ID range and column or table selection\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\tvalues again if once it is already set\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\tvalues again if once it is already set\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\tSimply using cat synx_table command user can print the data\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\tSimply using cat synx_table command user can print the data\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\tfor same table with same set of columns\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\tfor same table with same set of columns\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\tTo print all tables and all\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\tTo print all tables and all\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"columns set column level value to 0x1fffff\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"columns set column level value to 0x1fffff\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
    {
        if (((((((((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\tCurrently we do not support CSL fence\n\n\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __lp = (cur) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((scnprintf((*(cur)), (((((((((*(end))) as usize as isize).wrapping_sub(((*(cur))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\tCurrently we do not support CSL fence\n\n\0".as_ptr()) as *const u8))) as isize); *__lp = __nv; __nv };
        }
    }
}

