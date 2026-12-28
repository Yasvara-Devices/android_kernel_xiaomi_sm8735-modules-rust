// ===========================================================================
// LAYER 1: Module Core Logic — synx_util
// Source: qcom/opensource/synx-kernel/msm/synx/synx_util.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 17
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_util_init_coredata(mut synx_obj: *mut synx_coredata, mut params: *mut synx_create_params, mut ops: *mut dma_fence_ops, mut dma_context: u64) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut fence_lock: *mut spinlock = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spinlock);
    let mut fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    let mut entry: *mut synx_fence_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_fence_entry);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_free: {
        '__lbl_clean: {
            rc = ((22 as i32)).wrapping_neg();
            if (((((((((IS_ERR_OR_NULL(((synx_obj) as *const core::ffi::c_void))) as i32)) != 0) || ((((IS_ERR_OR_NULL(((params) as *const core::ffi::c_void))) as i32)) != 0))) || ((((IS_ERR_OR_NULL(((ops) as *const core::ffi::c_void))) as i32)) != 0))) || ((((IS_ERR_OR_NULL((((*(params)).h_synx) as *const core::ffi::c_void))) as i32)) != 0)) {
                return ((22 as i32)).wrapping_neg();
            }
            if ((((((*(params)).flags) & ((((2 as i32)) as u32)))) != 0) && ((((*((*(params)).h_synx))) != ((0 as u32))))) {
                rc = synx_global_get_ref(synx_util_global_idx((*((*(params)).h_synx))));
                (*(synx_obj)).global_idx = synx_util_global_idx((*((*(params)).h_synx)));
            } else {
                if ((((*(params)).flags) & ((((2 as i32)) as u32)))) != 0 {
                    rc = synx_alloc_global_handle((*(params)).h_synx);
                    (*(synx_obj)).global_idx = synx_util_global_idx((*((*(params)).h_synx)));
                } else {
                    rc = synx_alloc_local_handle((*(params)).h_synx);
                }
            }
            if ((rc) != ((0 as i32))) {
                return rc;
            }
            (*(synx_obj)).map_count = (((1 as i32)) as u32);
            (*(synx_obj)).num_bound_synxs = (0 as u32);
            { let __lp = ((&raw mut (*(synx_obj)).r#type)) as *mut u32; let __old = *__lp; let __nv = (__old | ((*(params)).flags)); *__lp = __nv; __nv };
            kref_init((((&raw mut (*(synx_obj)).refcount)) as *mut kref));
            {
                __mutex_init((((&raw mut (*(synx_obj)).obj_lock)) as *mut mutex), ((b"&synx_obj->obj_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
            }
            INIT_LIST_HEAD((((&raw mut (*(synx_obj)).reg_cbs_list)) as *mut list_head));
            if !((*(params)).name).is_null() {
                sized_strscpy((((&raw mut (*(synx_obj)).name)) as *mut u8), (*(params)).name, (64 as u64));
            }
            if ((((*(params)).flags) & ((((4 as i32)) as u32)))) != 0 {
                fence = (((*(params)).fence) as *mut dma_fence);
                if IS_ERR_OR_NULL(((fence) as *const core::ffi::c_void)) {
                    {
                        if (((synx_debug) & ((1 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016synx: %4s: %s: %d: invalid external fence\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_util_init_coredata\0".as_ptr()) as *const u8), (58 as i32)) };
                        }
                    }
                    break '__lbl_free;
                }
                dma_fence_get(fence);
                (*(synx_obj)).fence = fence;
            } else {
                fence_lock = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut spinlock);
                if IS_ERR_OR_NULL(((fence_lock) as *const core::ffi::c_void)) {
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_free;
                }
                fence = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((64u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((64u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut dma_fence);
                if IS_ERR_OR_NULL(((fence) as *const core::ffi::c_void)) {
                    kfree(((fence_lock) as *const core::ffi::c_void));
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_free;
                }
                {
                    spinlock_check(fence_lock);
                    (*(fence_lock)) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                }
                dma_fence_init(fence, ((ops) as *const dma_fence_ops), fence_lock, dma_context, (((1 as i32)) as u64));
                (*(synx_obj)).fence = fence;
                synx_util_activate(synx_obj);
                {
                    if (((synx_debug) & ((128 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: allocated backing fence %pK\n\0".as_ptr()) as *const u8), synx_debug_str((128 as i32)), ((b"synx_util_init_coredata\0".as_ptr()) as *const u8), (88 as i32), fence) };
                    }
                }
                entry = (({ { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__3 = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__3 } }) as *mut synx_fence_entry);
                if IS_ERR_OR_NULL(((entry) as *const core::ffi::c_void)) {
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_clean;
                }
                (*(entry)).key = ((fence) as u64);
                if ((((*(params)).flags) & ((((2 as i32)) as u32)))) != 0 {
                    (*(entry)).g_handle = (*((*(params)).h_synx));
                } else {
                    (*(entry)).l_handle = (*((*(params)).h_synx));
                }
                rc = synx_util_insert_fence_entry(entry, (*(params)).h_synx, (((*(params)).flags) & ((((2 as i32)) as u32))));
                {
                    if core::hint::unlikely(((rc) != ((0 as i32)))) {
                        __kabi_asm_synx_driver_synx_util_3();
                        {
                            {
                            }
                            core::hint::unreachable_unchecked();
                        }
                    }
                }
            }
            if ((rc) != ((0 as i32))) {
                break '__lbl_clean;
            }
            set_bit((((29 as i32)) as i64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *mut u64));
            (*(synx_obj)).status = synx_util_get_object_status(synx_obj);
            return (0 as i32);
        } // label: clean
        dma_fence_put(fence);
    } // label: free
    if ((((*(params)).flags) & ((((2 as i32)) as u32)))) != 0 {
        synx_global_put_ref(synx_util_global_idx((*((*(params)).h_synx))));
    } else {
        clear_bit(((synx_util_global_idx((*((*(params)).h_synx)))) as i64), (((((&raw mut (*((*(synx_dev)).native)).bitmap)) as *mut u64)) as *mut u64));
    }
    return rc;
    0 as i32
}

// source line 128
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_util_add_callback(mut synx_obj: *mut synx_coredata, mut h_synx: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut signal_cb: *mut synx_signal_cb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_signal_cb);
    if IS_ERR_OR_NULL(((synx_obj) as *const core::ffi::c_void)) {
        return ((22 as i32)).wrapping_neg();
    }
    signal_cb = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((88u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((88u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut synx_signal_cb);
    if IS_ERR_OR_NULL(((signal_cb) as *const core::ffi::c_void)) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(signal_cb)).handle = h_synx;
    (*(signal_cb)).flag = (((2 as i32)) as u32);
    (*(signal_cb)).synx_obj = synx_obj;
    synx_util_get_object(synx_obj);
    rc = dma_fence_add_callback((*(synx_obj)).fence, (((&raw mut (*(signal_cb)).fence_cb)) as *mut dma_fence_cb), Some(synx_fence_callback));
    if ((rc) != ((0 as i32))) {
        if ((rc) == (((2 as i32)).wrapping_neg())) {
            if synx_util_is_global_object(synx_obj) {
                rc = synx_global_update_status((*(synx_obj)).global_idx, synx_util_get_object_status(synx_obj));
                if ((rc) != ((0 as i32))) {
                    if (((synx_debug) & ((1 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: status update of %u with fence %pK\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_util_add_callback\0".as_ptr()) as *const u8), (165 as i32), (*(synx_obj)).global_idx, (*(synx_obj)).fence) };
                    }
                }
            } else {
                rc = (0 as i32);
            }
        } else {
            {
                if (((synx_debug) & ((1 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: error adding callback for %pK err %d\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_util_add_callback\0".as_ptr()) as *const u8), (172 as i32), (*(synx_obj)).fence, rc) };
                }
            }
        }
        synx_util_put_object(synx_obj);
        kfree(((signal_cb) as *const core::ffi::c_void));
        return rc;
    }
    (*(synx_obj)).signal_cb = signal_cb;
    {
        if (((synx_debug) & ((16 as i32)))) != 0 {
            { {
}
_printk(((b"\x016synx: %4s: %s: %d: added callback %pK to fence %pK\n\0".as_ptr()) as *const u8), synx_debug_str((16 as i32)), ((b"synx_util_add_callback\0".as_ptr()) as *const u8), (181 as i32), signal_cb, (*(synx_obj)).fence) };
        }
    }
    return (0 as i32);
}

// source line 186
unsafe extern "C" fn synx_util_count_dma_array_fences(mut fence: *mut dma_fence) -> i32 {
    let mut cur: *mut dma_fence_cb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence_cb);
    let mut tmp: *mut dma_fence_cb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence_cb);
    let mut num_dma_array: i32 = (0 as i32);
    let mut cb_array: *mut dma_fence_array_cb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence_array_cb);
    let mut array: *mut dma_fence_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence_array);
    if IS_ERR_OR_NULL(((fence) as *const core::ffi::c_void)) {
        {
            if (((synx_debug) & ((1 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: invalid fence passed\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_util_count_dma_array_fences\0".as_ptr()) as *const u8), (194 as i32)) };
            }
        }
        return num_dma_array;
    }
    {
        { { let __v: *mut dma_fence_cb = { {
}
((((((((*((((&raw mut (*(fence)).cb_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dma_fence_cb) }; cur = __v; __v }; { let __v: *mut dma_fence_cb = { {
}
(((((((((*(cur)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dma_fence_cb) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut dma_fence_cb = tmp; cur = __v; __v }; { let __v: *mut dma_fence_cb = { {
}
(((((((((*(tmp)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dma_fence_cb) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(cur)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(fence)).cb_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            cb_array = { {
}
(((((((cur) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dma_fence_array_cb) };
            if IS_ERR_OR_NULL(((cb_array) as *const core::ffi::c_void)) {
                {
                    if (((synx_debug) & ((16 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: cb_array not found in fence %pK\n\0".as_ptr()) as *const u8), synx_debug_str((16 as i32)), ((b"synx_util_count_dma_array_fences\0".as_ptr()) as *const u8), (202 as i32), fence) };
                    }
                }
                continue '__kf_loop_1;
            }
            array = (*(cb_array)).array;
            if (((!(IS_ERR_OR_NULL(((array) as *const core::ffi::c_void))))) && ((((dma_fence_is_array((((&raw mut (*(array)).base)) as *mut dma_fence))) as i32)) != 0)) {
                { let __old = num_dma_array; let __nv = (__old).wrapping_add(1); num_dma_array = __nv; __old };
            }
        }
    }
    {
        if (((synx_debug) & ((16 as i32)))) != 0 {
            { {
}
_printk(((b"\x016synx: %4s: %s: %d: number of fence_array found %d for child fence %pK\n\0".as_ptr()) as *const u8), synx_debug_str((16 as i32)), ((b"synx_util_count_dma_array_fences\0".as_ptr()) as *const u8), (211 as i32), num_dma_array, fence) };
        }
    }
    return num_dma_array;
}

// source line 216
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_util_init_group_coredata(mut synx_obj: *mut synx_coredata, mut fences: *mut *mut dma_fence, mut params: *mut synx_merge_params, mut num_objs: u32, mut dma_context: u64) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut array: *mut dma_fence_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence_array);
    if IS_ERR_OR_NULL(((synx_obj) as *const core::ffi::c_void)) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((*(params)).flags) & ((((2 as i32)) as u32)))) != 0 {
        rc = synx_alloc_global_handle((*(params)).h_merged_obj);
        (*(synx_obj)).global_idx = synx_util_global_idx((*((*(params)).h_merged_obj)));
    } else {
        rc = synx_alloc_local_handle((*(params)).h_merged_obj);
    }
    if ((rc) != ((0 as i32))) {
        return rc;
    }
    array = dma_fence_array_create(((num_objs) as i32), fences, dma_context, (((1 as i32)) as u32));
    if IS_ERR_OR_NULL(((array) as *const core::ffi::c_void)) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(synx_obj)).fence = (((&raw mut (*(array)).base)) as *mut dma_fence);
    (*(synx_obj)).map_count = (((1 as i32)) as u32);
    (*(synx_obj)).r#type = (*(params)).flags;
    { let __lp = ((&raw mut (*(synx_obj)).r#type)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((32 as i32)) as u32))); *__lp = __nv; __nv };
    (*(synx_obj)).num_bound_synxs = (0 as u32);
    kref_init((((&raw mut (*(synx_obj)).refcount)) as *mut kref));
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(synx_obj)).obj_lock)) as *mut mutex), ((b"&synx_obj->obj_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    INIT_LIST_HEAD((((&raw mut (*(synx_obj)).reg_cbs_list)) as *mut list_head));
    (*(synx_obj)).status = synx_util_get_object_status(synx_obj);
    synx_util_activate(synx_obj);
    return rc;
}

// source line 258
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_util_destroy_coredata(mut kref: *mut kref) {
    let mut rc: i32 = 0 as i32;
    let mut synx_obj: *mut synx_coredata = { {
}
(((((((kref) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((96 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_coredata) };
    if synx_util_is_global_object(synx_obj) {
        rc = synx_global_clear_subscribed_core((*(synx_obj)).global_idx, (0 as u32));
        if (rc) != 0 {
            if (((synx_debug) & ((1 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: Failed to clear subscribers\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_util_destroy_coredata\0".as_ptr()) as *const u8), (267 as i32)) };
            }
        }
        synx_global_put_ref((*(synx_obj)).global_idx);
    }
    synx_util_object_destroy(synx_obj);
}

// source line 274
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_util_get_object(mut synx_obj: *mut synx_coredata) {
    kref_get((((&raw mut (*(synx_obj)).refcount)) as *mut kref));
}

// source line 279
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_util_put_object(mut synx_obj: *mut synx_coredata) {
    kref_put((((&raw mut (*(synx_obj)).refcount)) as *mut kref), Some(synx_util_destroy_coredata));
}

// source line 284
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_util_cleanup_merged_fence(mut synx_obj: *mut synx_coredata, mut status: i32) -> i32 {
    let mut array: *mut dma_fence_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence_array);
    let mut i: u32 = 0 as u32;
    let mut rc: i32 = (0 as i32);
    if (((((IS_ERR_OR_NULL(((synx_obj) as *const core::ffi::c_void))) as i32)) != 0) || ((((IS_ERR_OR_NULL((((*(synx_obj)).fence) as *const core::ffi::c_void))) as i32)) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    if dma_fence_is_array((*(synx_obj)).fence) {
        array = to_dma_fence_array((*(synx_obj)).fence);
        if IS_ERR_OR_NULL(((array) as *const core::ffi::c_void)) {
            return ((22 as i32)).wrapping_neg();
        }
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(array)).num_fences))) { break '__kf_loop_1; }
                if ((((kref_read((((((&raw mut (*((*((*(array)).fences).wrapping_offset((i) as isize)))).refcount)) as *mut kref)) as *const kref))) == ((((1 as i32)) as u32)))) && (((__fence_state((*((*(array)).fences).wrapping_offset((i) as isize)), ((0 as i32)) != 0)) == ((((1 as i32)) as u32))))) {
                    dma_fence_set_error((*((*(array)).fences).wrapping_offset((i) as isize)), ((4 as i32)).wrapping_neg());
                    rc = (if (((dma_fence_check_and_signal((*((*(array)).fences).wrapping_offset((i) as isize)))) as i32)) != 0 { ((22 as i32)).wrapping_neg() } else { (0 as i32) });
                    if (rc) != 0 {
                        if (((synx_debug) & ((1 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016synx: %4s: %s: %d: signaling child fence %pK failed=%d\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_util_cleanup_merged_fence\0".as_ptr()) as *const u8), (308 as i32), (*((*(array)).fences).wrapping_offset((i) as isize)), rc) };
                        }
                    }
                }
            }
        }
    }
    return rc;
}

// source line 315
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_util_object_destroy(mut synx_obj: *mut synx_coredata) {
    let mut rc: i32 = 0 as i32;
    let mut num_dma_array: i32 = (0 as i32);
    let mut i: u32 = 0 as u32;
    let mut sync_id: i32 = 0 as i32;
    let mut r#type: u32 = 0 as u32;
    let mut flags: u64 = 0 as u64;
    let mut synx_cb: *mut synx_cb_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_cb_data);
    let mut synx_cb_temp: *mut synx_cb_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_cb_data);
    let mut bind_desc: *mut synx_bind_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_bind_desc);
    let mut bind_ops: *mut bind_operations = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bind_operations);
    let mut data: *mut synx_external_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_external_data);
    {
        { { let __v: *mut synx_cb_data = { {
}
((((((((*((((&raw mut (*(synx_obj)).reg_cbs_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((104 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_cb_data) }; synx_cb = __v; __v }; { let __v: *mut synx_cb_data = { {
}
(((((((((*(synx_cb)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((104 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_cb_data) }; synx_cb_temp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut synx_cb_data = synx_cb_temp; synx_cb = __v; __v }; { let __v: *mut synx_cb_data = { {
}
(((((((((*(synx_cb_temp)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((104 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_cb_data) }; synx_cb_temp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(synx_cb)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(synx_obj)).reg_cbs_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            {
                if (((synx_debug) & ((1 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: dipatching un-released callbacks of session %pK\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_util_object_destroy\0".as_ptr()) as *const u8), (333 as i32), (*(synx_cb)).session) };
                }
            }
            if (((*(synx_cb)).timeout) != (((((1 as i32)).wrapping_neg()) as u64))) {
                {
                    if (((synx_debug) & ((16 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: Deleting timer synx_cb 0x%p, timeout 0x%llx\n\0".as_ptr()) as *const u8), synx_debug_str((16 as i32)), ((b"synx_util_object_destroy\0".as_ptr()) as *const u8), (337 as i32), synx_cb, (*(synx_cb)).timeout) };
                    }
                }
                timer_delete_sync((((&raw mut (*(synx_cb)).synx_timer)) as *mut timer_list));
            }
            (*(synx_cb)).status = (((4 as i32)) as u32);
            list_del_init((((&raw mut (*(synx_cb)).node)) as *mut list_head));
            queue_work((*(synx_dev)).wq_cb, (((&raw mut (*(synx_cb)).cb_dispatch)) as *mut work_struct));
            {
                if (((synx_debug) & ((16 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: dispatched callback for fence %pKn\0".as_ptr()) as *const u8), synx_debug_str((16 as i32)), ((b"synx_util_object_destroy\0".as_ptr()) as *const u8), (345 as i32), (*(synx_obj)).fence) };
                }
            }
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(synx_obj)).num_bound_synxs))) { break '__kf_loop_2; }
            bind_desc = (((((((&raw mut (*(synx_obj)).bound_synxs)) as *mut synx_bind_desc)).wrapping_offset((i) as isize))) as *mut synx_bind_desc);
            sync_id = ((((*(bind_desc)).external_desc).id) as i32);
            r#type = ((*(bind_desc)).external_desc).r#type;
            data = (((*(bind_desc)).external_data) as *mut synx_external_data);
            bind_ops = synx_util_get_bind_ops(r#type);
            if IS_ERR_OR_NULL(((bind_ops) as *const core::ffi::c_void)) {
                {
                    if (((synx_debug) & ((1 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: bind ops fail id: %d, type: %u, err: %d\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_util_object_destroy\0".as_ptr()) as *const u8), (357 as i32), sync_id, r#type, rc) };
                    }
                }
                continue '__kf_loop_2;
            }
            synx_util_remove_data((((((&raw mut (sync_id))) as *mut i32)) as *mut core::ffi::c_void), r#type);
            rc = (((*(bind_ops)).deregister_callback).unwrap_unchecked())(Some(synx_external_callback), ((data) as *mut core::ffi::c_void), sync_id);
            if ((rc) < ((0 as i32))) {
                {
                    if (((synx_debug) & ((1 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: de-registration fail id: %d, type: %u, err: %d\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_util_object_destroy\0".as_ptr()) as *const u8), (369 as i32), sync_id, r#type, rc) };
                    }
                }
                continue '__kf_loop_2;
            }
            kfree(((data) as *const core::ffi::c_void));
        }
    }
    mutex_destroy((((&raw mut (*(synx_obj)).obj_lock)) as *mut mutex));
    synx_util_release_fence_entry((((*(synx_obj)).fence) as u64));
    if (!(IS_ERR_OR_NULL((((*(synx_obj)).fence) as *const core::ffi::c_void)))) {
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check(dma_fence_spinlock((*(synx_obj)).fence)));
            }
            {
            }
            {
            }
        }
        if (((((synx_util_is_merged_object(synx_obj)) as i32)) != 0) && (((synx_util_get_object_status_locked(synx_obj)) == ((((1 as i32)) as u32))))) {
            rc = synx_util_cleanup_merged_fence(synx_obj, ((4 as i32)).wrapping_neg());
        } else {
            if ((synx_util_get_object_status_locked(synx_obj)) == ((((1 as i32)) as u32))) {
                num_dma_array = synx_util_count_dma_array_fences((*(synx_obj)).fence);
                if ((kref_read((((((&raw mut (*((*(synx_obj)).fence)).refcount)) as *mut kref)) as *const kref))) == ((((((1 as i32)).wrapping_add(num_dma_array))) as u32))) {
                    dma_fence_set_error((*(synx_obj)).fence, ((4 as i32)).wrapping_neg());
                    rc = (if (((dma_fence_check_and_signal_locked((*(synx_obj)).fence)) as i32)) != 0 { ((22 as i32)).wrapping_neg() } else { (0 as i32) });
                }
            }
        }
        spin_unlock_irqrestore(dma_fence_spinlock((*(synx_obj)).fence), flags);
        if (rc) != 0 {
            if (((synx_debug) & ((1 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: signaling fence %pK failed=%d\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_util_object_destroy\0".as_ptr()) as *const u8), (407 as i32), (*(synx_obj)).fence, rc) };
            }
        }
    }
    dma_fence_put((*(synx_obj)).fence);
    kfree(((synx_obj) as *const core::ffi::c_void));
    {
        if (((synx_debug) & ((128 as i32)))) != 0 {
            { {
}
_printk(((b"\x016synx: %4s: %s: %d: released synx object %pK\n\0".as_ptr()) as *const u8), synx_debug_str((128 as i32)), ((b"synx_util_object_destroy\0".as_ptr()) as *const u8), (412 as i32), synx_obj) };
        }
    }
}

// source line 415
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_util_get_free_handle(mut bitmap: *mut u64, mut size: u32) -> i64 {
    let mut bit: bool = false;
    let mut idx: i64 = 0 as i64;
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            idx = ((find_first_zero_bit(((bitmap) as *const u64), ((size) as u64))) as i64);
            if ((idx) >= (((size) as i64))) {
                break '__kf_loop_1;
            }
            bit = test_and_set_bit(idx, ((bitmap) as *mut u64));
        }
        if !(bit) { break '__kf_loop_1; }
    }
    return idx;
}

// source line 430
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_encode_handle(mut idx: u32, mut core_id: u32, mut global_idx: bool) -> u32 {
    let mut handle: u32 = (0 as u32);
    if ((idx) >= ((((4096 as i32)) as u32))) {
        return (0 as u32);
    }
    if global_idx {
        handle = (((1 as i32)) as u32);
        { let __old = handle; let __nv = (__old << (((4 as i32)) as u32)); handle = __nv; __nv };
    }
    { let __old = handle; let __nv = (__old | (core_id)); handle = __nv; __nv };
    { let __old = handle; let __nv = (__old << (((16 as i32)) as u32)); handle = __nv; __nv };
    { let __old = handle; let __nv = (__old | (idx)); handle = __nv; __nv };
    return handle;
}

// source line 449
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_alloc_global_handle(mut new_synx: *mut u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut idx: u32 = 0 as u32;
    rc = synx_global_alloc_index((((&raw mut (idx))) as *mut u32));
    if ((rc) != ((0 as i32))) {
        return rc;
    }
    (*(new_synx)) = synx_encode_handle(idx, (0 as u32), ((1 as i32)) != 0);
    {
        if (((synx_debug) & ((8 as i32)))) != 0 {
            { {
}
_printk(((b"\x016synx: %4s: %s: %d: allocated global handle %u (0x%x)\n\0".as_ptr()) as *const u8), synx_debug_str((8 as i32)), ((b"synx_alloc_global_handle\0".as_ptr()) as *const u8), (460 as i32), (*(new_synx)), (*(new_synx))) };
        }
    }
    rc = synx_global_init_coredata((*(new_synx)));
    return rc;
}

// source line 466
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_alloc_local_handle(mut new_synx: *mut u32) -> i32 {
    let mut idx: u32 = ((synx_util_get_free_handle((((&raw mut (*((*(synx_dev)).native)).bitmap)) as *mut u64), (((4096 as i32)) as u32))) as u32);
    if ((idx) >= ((((4096 as i32)) as u32))) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(new_synx)) = synx_encode_handle(idx, (0 as u32), ((0 as i32)) != 0);
    {
        if (((synx_debug) & ((8 as i32)))) != 0 {
            { {
}
_printk(((b"\x016synx: %4s: %s: %d: allocated local handle %u (0x%x)\n\0".as_ptr()) as *const u8), synx_debug_str((8 as i32)), ((b"synx_alloc_local_handle\0".as_ptr()) as *const u8), (477 as i32), (*(new_synx)), (*(new_synx))) };
        }
    }
    return (0 as i32);
}

// source line 482
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_util_init_handle(mut client: *mut synx_client, mut synx_obj: *mut synx_coredata, mut new_h_synx: *mut u32, mut map_entry: *mut core::ffi::c_void, mut handle_ref: *mut *mut synx_handle_coredata) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut found: bool = ((0 as i32)) != 0;
    let mut synx_data: *mut synx_handle_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_handle_coredata);
    let mut curr: *mut synx_handle_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_handle_coredata);
    if (((((((((IS_ERR_OR_NULL(((client) as *const core::ffi::c_void))) as i32)) != 0) || ((((IS_ERR_OR_NULL(((synx_obj) as *const core::ffi::c_void))) as i32)) != 0))) || ((((IS_ERR_OR_NULL(((new_h_synx) as *const core::ffi::c_void))) as i32)) != 0))) || ((((IS_ERR_OR_NULL(((map_entry) as *const core::ffi::c_void))) as i32)) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    synx_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((88u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((88u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut synx_handle_coredata);
    if IS_ERR_OR_NULL(((synx_data) as *const core::ffi::c_void)) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(synx_data)).client = client;
    (*(synx_data)).synx_obj = synx_obj;
    (*(synx_data)).key = (*(new_h_synx));
    (*(synx_data)).map_entry = map_entry;
    kref_init((((&raw mut (*(synx_data)).refcount)) as *mut kref));
    (*(synx_data)).rel_count = (((1 as i32)) as u32);
    spin_lock_bh((((&raw mut (*(client)).handle_map_lock)) as *mut spinlock));
    {
        curr = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (*(client)).handle_map)) as *mut hlist_head)).wrapping_offset((hash_32((*(new_h_synx)), (((8 as i32)) as u32))) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_handle_coredata) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_handle_coredata) }) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut synx_handle_coredata = { let mut ____ptr: *mut hlist_node = ((*(curr)).node).next;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_handle_coredata) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_handle_coredata) }) }; curr = __v; __v }; }
            if !(!(curr).is_null()) { break '__kf_loop_1; }
            if (((*(curr)).key) == ((*(new_h_synx)))) {
                if (((*(curr)).synx_obj) != (synx_obj)) {
                    rc = ((22 as i32)).wrapping_neg();
                    {
                        if (((synx_debug) & ((1 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016synx: %4s: %s: %d: inconsistent data in handle map\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_util_init_handle\0".as_ptr()) as *const u8), (512 as i32)) };
                        }
                    }
                } else {
                    kref_get((((&raw mut (*(curr)).refcount)) as *mut kref));
                    { let __lp = ((&raw mut (*(curr)).rel_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                }
                found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if core::hint::unlikely(found) {
        kfree(((synx_data) as *const core::ffi::c_void));
        synx_data = curr;
    } else {
        hlist_add_head((((&raw mut (*(synx_data)).node)) as *mut hlist_node), (((((((&raw mut (*(client)).handle_map)) as *mut hlist_head)).wrapping_offset((hash_32((*(new_h_synx)), (((8 as i32)) as u32))) as isize))) as *mut hlist_head));
    }
    if ((((rc) == ((0 as i32)))) && (!(handle_ref).is_null())) {
        kref_get((((&raw mut (*(synx_data)).refcount)) as *mut kref));
        (*(handle_ref)) = synx_data;
    }
    spin_unlock_bh((((&raw mut (*(client)).handle_map_lock)) as *mut spinlock));
    return rc;
}

// source line 537
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_util_activate(mut synx_obj: *mut synx_coredata) -> i32 {
    if IS_ERR_OR_NULL(((synx_obj) as *const core::ffi::c_void)) {
        return ((22 as i32)).wrapping_neg();
    }
    dma_fence_enable_signaling((*(synx_obj)).fence);
    return (0 as i32);
}

// source line 547
unsafe extern "C" fn synx_util_get_references(mut synx_obj: *mut synx_coredata) -> u32 {
    let mut count: u32 = (0 as u32);
    let mut i: u32 = (0 as u32);
    let mut array: *mut dma_fence_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence_array);
    if dma_fence_is_array((*(synx_obj)).fence) {
        array = to_dma_fence_array((*(synx_obj)).fence);
        if IS_ERR_OR_NULL(((array) as *const core::ffi::c_void)) {
            return (0 as u32);
        }
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(array)).num_fences))) { break '__kf_loop_1; }
                dma_fence_get((*((*(array)).fences).wrapping_offset((i) as isize)));
            }
        }
        count = (*(array)).num_fences;
    } else {
        dma_fence_get((*(synx_obj)).fence);
        count = (((1 as i32)) as u32);
    }
    return count;
}

// source line 570
unsafe extern "C" fn synx_util_put_references(mut synx_obj: *mut synx_coredata) {
    let mut i: u32 = (0 as u32);
    let mut array: *mut dma_fence_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence_array);
    if dma_fence_is_array((*(synx_obj)).fence) {
        array = to_dma_fence_array((*(synx_obj)).fence);
        if IS_ERR_OR_NULL(((array) as *const core::ffi::c_void)) {
            return;
        }
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(array)).num_fences))) { break '__kf_loop_1; }
                dma_fence_put((*((*(array)).fences).wrapping_offset((i) as isize)));
            }
        }
    } else {
        dma_fence_put((*(synx_obj)).fence);
    }
}

// source line 587
unsafe extern "C" fn synx_util_add_fence(mut synx_obj: *mut synx_coredata, mut fences: *mut *mut dma_fence, mut idx: u32) -> u32 {
    let mut array: *mut dma_fence_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence_array);
    let mut i: u32 = (0 as u32);
    if dma_fence_is_array((*(synx_obj)).fence) {
        array = to_dma_fence_array((*(synx_obj)).fence);
        if IS_ERR_OR_NULL(((array) as *const core::ffi::c_void)) {
            return (0 as u32);
        }
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(array)).num_fences))) { break '__kf_loop_1; }
                (*(fences).wrapping_offset((((idx).wrapping_add(i))) as isize)) = (*((*(array)).fences).wrapping_offset((i) as isize));
            }
        }
        return (*(array)).num_fences;
    }
    (*(fences).wrapping_offset((idx) as isize)) = (*(synx_obj)).fence;
    return (((1 as i32)) as u32);
}

// source line 609
unsafe extern "C" fn synx_util_remove_duplicates(mut arr: *mut *mut dma_fence, mut num: u32) -> u32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut wr_idx: u32 = (((1 as i32)) as u32);
    if IS_ERR_OR_NULL(((arr) as *const core::ffi::c_void)) {
        {
            if (((synx_debug) & ((1 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: invalid input array\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_util_remove_duplicates\0".as_ptr()) as *const u8), (615 as i32)) };
            }
        }
        return (0 as u32);
    }
    {
        i = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num))) { break '__kf_loop_1; }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < (wr_idx))) { break '__kf_loop_2; }
                    if (((*(arr).wrapping_offset((i) as isize))) == ((*(arr).wrapping_offset((j) as isize)))) {
                        {
                            if (((synx_debug) & ((8 as i32)))) != 0 {
                                { {
}
_printk(((b"\x016synx: %4s: %s: %d: releasing duplicate reference\n\0".as_ptr()) as *const u8), synx_debug_str((8 as i32)), ((b"synx_util_remove_duplicates\0".as_ptr()) as *const u8), (624 as i32)) };
                            }
                        }
                        dma_fence_put((*(arr).wrapping_offset((i) as isize)));
                        break '__kf_loop_2;
                    }
                }
            }
            if ((((j) as u32)) == (wr_idx)) {
                (*(arr).wrapping_offset(({ let __old = wr_idx; let __nv = (__old).wrapping_add(1); wr_idx = __nv; __old }) as isize)) = (*(arr).wrapping_offset((i) as isize));
            }
        }
    }
    return wr_idx;
}

// source line 636
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_util_merge_error(mut client: *mut synx_client, mut h_synxs: *mut u32, mut num_objs: u32) -> i32 {
    let mut i: u32 = (0 as u32);
    let mut synx_data: *mut synx_handle_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_handle_coredata);
    let mut synx_obj: *mut synx_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_coredata);
    if (((((IS_ERR_OR_NULL(((client) as *const core::ffi::c_void))) as i32)) != 0) || ((((IS_ERR_OR_NULL(((h_synxs) as *const core::ffi::c_void))) as i32)) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_objs))) { break '__kf_loop_1; }
            synx_data = synx_util_acquire_handle(client, (*(h_synxs).wrapping_offset((i) as isize)));
            synx_obj = synx_util_obtain_object(synx_data);
            if (((((IS_ERR_OR_NULL(((synx_obj) as *const core::ffi::c_void))) as i32)) != 0) || ((((IS_ERR_OR_NULL((((*(synx_obj)).fence) as *const core::ffi::c_void))) as i32)) != 0)) {
                {
                    if (((synx_debug) & ((1 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] invalid handle %d in cleanup\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_util_merge_error\0".as_ptr()) as *const u8), (654 as i32), (*(client)).id, (*(h_synxs).wrapping_offset((i) as isize))) };
                    }
                }
                continue '__kf_loop_1;
            }
            synx_util_put_references(synx_obj);
            synx_util_release_handle(synx_data);
        }
    }
    return (0 as i32);
}

// source line 665
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_util_validate_merge(mut client: *mut synx_client, mut h_synxs: *mut u32, mut num_objs: u32, mut fence_list: *mut *mut *mut dma_fence, mut fence_cnt: *mut u32) -> i32 {
    let mut count: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut synx_datas: *mut *mut synx_handle_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut synx_handle_coredata);
    let mut synx_objs: *mut *mut synx_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut synx_coredata);
    let mut fences: *mut *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut dma_fence);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_error: {
        count = (0 as u32);
        i = (0 as u32);
        fences = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut dma_fence);
        if ((num_objs) <= ((((1 as i32)) as u32))) {
            {
                if (((synx_debug) & ((1 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: single handle merge is not allowed\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_util_validate_merge\0".as_ptr()) as *const u8), (678 as i32)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        synx_datas = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((num_objs) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((num_objs) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut *mut synx_handle_coredata);
        if IS_ERR_OR_NULL(((synx_datas) as *const core::ffi::c_void)) {
            return ((12 as i32)).wrapping_neg();
        }
        synx_objs = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kmalloc_array_noprof(((num_objs) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kmalloc_array_noprof(((num_objs) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut *mut synx_coredata);
        if IS_ERR_OR_NULL(((synx_objs) as *const core::ffi::c_void)) {
            kfree(((synx_datas) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_objs))) { break '__kf_loop_1; }
                (*(synx_datas).wrapping_offset((i) as isize)) = synx_util_acquire_handle(client, (*(h_synxs).wrapping_offset((i) as isize)));
                (*(synx_objs).wrapping_offset((i) as isize)) = synx_util_obtain_object((*(synx_datas).wrapping_offset((i) as isize)));
                if (((((IS_ERR_OR_NULL((((*(synx_objs).wrapping_offset((i) as isize))) as *const core::ffi::c_void))) as i32)) != 0) || ((((IS_ERR_OR_NULL((((*((*(synx_objs).wrapping_offset((i) as isize)))).fence) as *const core::ffi::c_void))) as i32)) != 0)) {
                    {
                        if (((synx_debug) & ((1 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] invalid handle %d in merge list\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_util_validate_merge\0".as_ptr()) as *const u8), (699 as i32), (*(client)).id, (*(h_synxs).wrapping_offset((i) as isize))) };
                        }
                    }
                    (*(fence_cnt)) = i;
                    break '__lbl_error;
                }
                { let __old = count; let __nv = __old.wrapping_add(synx_util_get_references((*(synx_objs).wrapping_offset((i) as isize)))); count = __nv; __nv };
            }
        }
        fences = (({ { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = _kmalloc_array_noprof(((count) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__3 = _kmalloc_array_noprof(((count) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__3 } }) as *mut *mut dma_fence);
        if IS_ERR_OR_NULL(((fences) as *const core::ffi::c_void)) {
            (*(fence_cnt)) = num_objs;
            break '__lbl_error;
        }
        (*(fence_list)) = fences;
        count = (0 as u32);
        {
            i = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_objs))) { break '__kf_loop_2; }
                { let __old = count; let __nv = __old.wrapping_add(synx_util_add_fence((*(synx_objs).wrapping_offset((i) as isize)), fences, count)); count = __nv; __nv };
                synx_util_release_handle((*(synx_datas).wrapping_offset((i) as isize)));
            }
        }
        (*(fence_cnt)) = synx_util_remove_duplicates(fences, count);
        kfree(((synx_objs) as *const core::ffi::c_void));
        kfree(((synx_datas) as *const core::ffi::c_void));
        return (0 as i32);
    } // label: error
    {
        i = (0 as u32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(fence_cnt))))) { break '__kf_loop_3; }
            synx_util_put_references((*(synx_objs).wrapping_offset((i) as isize)));
            synx_util_release_handle((*(synx_datas).wrapping_offset((i) as isize)));
        }
    }
    (*(fence_cnt)) = (0 as u32);
    kfree(((synx_objs) as *const core::ffi::c_void));
    kfree(((synx_datas) as *const core::ffi::c_void));
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 739
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __fence_state(mut fence: *mut dma_fence, mut locked: bool) -> u32 {
    let mut status: i32 = 0 as i32;
    let mut state: u32 = (0 as u32);
    if IS_ERR_OR_NULL(((fence) as *const core::ffi::c_void)) {
        {
            if (((synx_debug) & ((1 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: invalid fence\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"__fence_state\0".as_ptr()) as *const u8), (745 as i32)) };
            }
        }
        return (0 as u32);
    }
    if locked {
        status = dma_fence_get_status_locked(fence);
    } else {
        status = dma_fence_get_status(fence);
    }
    match ((status) as i128) {
        0 => '__kf_sw_1: {
            state = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            state = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        -4 => '__kf_sw_1: {
            state = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        -3 => '__kf_sw_1: {
            state = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        -6 => '__kf_sw_1: {
            state = (((6 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            if ((((status) < ((0 as i32)))) && (((status) >= (((64 as i32)).wrapping_neg())))) {
                state = (((5 as i32)) as u32);
            } else {
                state = (((status).wrapping_neg()) as u32);
            }
        },
    }
    return state;
}

// source line 781
unsafe extern "C" fn __fence_group_state(mut fence: *mut dma_fence, mut locked: bool) -> u32 {
    let mut i: u32 = (0 as u32);
    let mut state: u32 = (0 as u32);
    let mut parent_state: u32 = (0 as u32);
    let mut array: *mut dma_fence_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence_array);
    let mut intr: u32 = 0 as u32;
    let mut actv_cnt: u32 = 0 as u32;
    let mut sig_cnt: u32 = 0 as u32;
    let mut err_cnt: u32 = 0 as u32;
    if IS_ERR_OR_NULL(((fence) as *const core::ffi::c_void)) {
        {
            if (((synx_debug) & ((1 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: invalid fence\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"__fence_group_state\0".as_ptr()) as *const u8), (789 as i32)) };
            }
        }
        return (0 as u32);
    }
    actv_cnt = { let __v: u32 = { let __v: u32 = (0 as u32); err_cnt = __v; __v }; sig_cnt = __v; __v };
    array = to_dma_fence_array(fence);
    if IS_ERR_OR_NULL(((array) as *const core::ffi::c_void)) {
        return (0 as u32);
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(array)).num_fences))) { break '__kf_loop_1; }
            intr = __fence_state((*((*(array)).fences).wrapping_offset((i) as isize)), locked);
            if ((err_cnt) == ((0 as u32))) {
                parent_state = intr;
            }
            match ((intr) as i128) {
                1 => '__kf_sw_2: {
                    { let __old = actv_cnt; let __nv = (__old).wrapping_add(1); actv_cnt = __nv; __old };
                    break '__kf_sw_2;
                },
                2 => '__kf_sw_2: {
                    { let __old = sig_cnt; let __nv = (__old).wrapping_add(1); sig_cnt = __nv; __old };
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    (if ((intr) > ((((64 as i32)) as u32))) { { let __old = sig_cnt; let __nv = (__old).wrapping_add(1); sig_cnt = __nv; __old } } else { { let __old = err_cnt; let __nv = (__old).wrapping_add(1); err_cnt = __nv; __old } });
                },
            }
        }
    }
    {
        if (((synx_debug) & ((8 as i32)))) != 0 {
            { {
}
_printk(((b"\x016synx: %4s: %s: %d: group cnt stats act:%u, sig: %u, err: %u\n\0".as_ptr()) as *const u8), synx_debug_str((8 as i32)), ((b"__fence_group_state\0".as_ptr()) as *const u8), (816 as i32), actv_cnt, sig_cnt, err_cnt) };
        }
    }
    if (actv_cnt) != 0 {
        state = (((1 as i32)) as u32);
    } else {
        state = parent_state;
    }
    return state;
}

// source line 830
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_util_get_object_status(mut synx_obj: *mut synx_coredata) -> u32 {
    let mut state: u32 = 0 as u32;
    if IS_ERR_OR_NULL(((synx_obj) as *const core::ffi::c_void)) {
        return (0 as u32);
    }
    if synx_util_is_merged_object(synx_obj) {
        state = __fence_group_state((*(synx_obj)).fence, ((0 as i32)) != 0);
    } else {
        state = __fence_state((*(synx_obj)).fence, ((0 as i32)) != 0);
    }
    return state;
}

// source line 846
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_util_get_object_status_locked(mut synx_obj: *mut synx_coredata) -> u32 {
    let mut state: u32 = 0 as u32;
    if IS_ERR_OR_NULL(((synx_obj) as *const core::ffi::c_void)) {
        return (0 as u32);
    }
    if synx_util_is_merged_object(synx_obj) {
        state = __fence_group_state((*(synx_obj)).fence, ((1 as i32)) != 0);
    } else {
        state = __fence_state((*(synx_obj)).fence, ((1 as i32)) != 0);
    }
    return state;
}

// source line 861
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_util_acquire_handle(mut client: *mut synx_client, mut h_synx: u32) -> *mut synx_handle_coredata {
    let mut synx_data: *mut synx_handle_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_handle_coredata);
    let mut synx_handle: *mut synx_handle_coredata = ((__kforge_err_ptr((((((2 as i32)).wrapping_neg()) as i64)) as i64)) as *mut synx_handle_coredata);
    if IS_ERR_OR_NULL(((client) as *const core::ffi::c_void)) {
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut synx_handle_coredata);
    }
    spin_lock_bh((((&raw mut (*(client)).handle_map_lock)) as *mut spinlock));
    {
        synx_data = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (*(client)).handle_map)) as *mut hlist_head)).wrapping_offset((hash_32(h_synx, (((8 as i32)) as u32))) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_handle_coredata) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_handle_coredata) }) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut synx_handle_coredata = { let mut ____ptr: *mut hlist_node = ((*(synx_data)).node).next;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_handle_coredata) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_handle_coredata) }) }; synx_data = __v; __v }; }
            if !(!(synx_data).is_null()) { break '__kf_loop_1; }
            if (((((*(synx_data)).key) == (h_synx))) && ((((*(synx_data)).rel_count) != ((0 as u32))))) {
                kref_get((((&raw mut (*(synx_data)).refcount)) as *mut kref));
                synx_handle = synx_data;
                break '__kf_loop_1;
            }
        }
    }
    spin_unlock_bh((((&raw mut (*(client)).handle_map_lock)) as *mut spinlock));
    return synx_handle;
}

// source line 886
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_util_insert_to_map(mut synx_obj: *mut synx_coredata, mut h_synx: u32, mut flags: u32) -> *mut synx_map_entry {
    let mut map_entry: *mut synx_map_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_map_entry);
    map_entry = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((72u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((72u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut synx_map_entry);
    if IS_ERR_OR_NULL(((map_entry) as *const core::ffi::c_void)) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut synx_map_entry);
    }
    kref_init((((&raw mut (*(map_entry)).refcount)) as *mut kref));
    (*(map_entry)).synx_obj = synx_obj;
    (*(map_entry)).flags = flags;
    (*(map_entry)).key = h_synx;
    if synx_util_is_global_handle(h_synx) {
        spin_lock_bh((((&raw mut (*((*(synx_dev)).native)).global_map_lock)) as *mut spinlock));
        hlist_add_head((((&raw mut (*(map_entry)).node)) as *mut hlist_node), (((((((&raw mut (*((*(synx_dev)).native)).global_map)) as *mut hlist_head)).wrapping_offset((hash_32(h_synx, (((10 as i32)) as u32))) as isize))) as *mut hlist_head));
        spin_unlock_bh((((&raw mut (*((*(synx_dev)).native)).global_map_lock)) as *mut spinlock));
        {
            if (((synx_debug) & ((128 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: added handle %u to global map %pK\n\0".as_ptr()) as *const u8), synx_debug_str((128 as i32)), ((b"synx_util_insert_to_map\0".as_ptr()) as *const u8), (908 as i32), h_synx, map_entry) };
            }
        }
    } else {
        spin_lock_bh((((&raw mut (*((*(synx_dev)).native)).local_map_lock)) as *mut spinlock));
        hlist_add_head((((&raw mut (*(map_entry)).node)) as *mut hlist_node), (((((((&raw mut (*((*(synx_dev)).native)).local_map)) as *mut hlist_head)).wrapping_offset((hash_32(h_synx, (((8 as i32)) as u32))) as isize))) as *mut hlist_head));
        spin_unlock_bh((((&raw mut (*((*(synx_dev)).native)).local_map_lock)) as *mut spinlock));
        {
            if (((synx_debug) & ((128 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: added handle %u to local map %pK\n\0".as_ptr()) as *const u8), synx_debug_str((128 as i32)), ((b"synx_util_insert_to_map\0".as_ptr()) as *const u8), (916 as i32), h_synx, map_entry) };
            }
        }
    }
    return map_entry;
}

// source line 922
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_util_get_map_entry(mut h_synx: u32) -> *mut synx_map_entry {
    let mut curr: *mut synx_map_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_map_entry);
    let mut map_entry: *mut synx_map_entry = ((__kforge_err_ptr((((((2 as i32)).wrapping_neg()) as i64)) as i64)) as *mut synx_map_entry);
    if ((h_synx) == ((0 as u32))) {
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut synx_map_entry);
    }
    if synx_util_is_global_handle(h_synx) {
        spin_lock_bh((((&raw mut (*((*(synx_dev)).native)).global_map_lock)) as *mut spinlock));
        {
            curr = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (*((*(synx_dev)).native)).global_map)) as *mut hlist_head)).wrapping_offset((hash_32(h_synx, (((10 as i32)) as u32))) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_map_entry) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_map_entry) }) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut synx_map_entry = { let mut ____ptr: *mut hlist_node = ((*(curr)).node).next;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_map_entry) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_map_entry) }) }; curr = __v; __v }; }
                if !(!(curr).is_null()) { break '__kf_loop_1; }
                if (((*(curr)).key) == (h_synx)) {
                    kref_get((((&raw mut (*(curr)).refcount)) as *mut kref));
                    map_entry = curr;
                    break '__kf_loop_1;
                }
            }
        }
        spin_unlock_bh((((&raw mut (*((*(synx_dev)).native)).global_map_lock)) as *mut spinlock));
    } else {
        spin_lock_bh((((&raw mut (*((*(synx_dev)).native)).local_map_lock)) as *mut spinlock));
        {
            curr = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (*((*(synx_dev)).native)).local_map)) as *mut hlist_head)).wrapping_offset((hash_32(h_synx, (((8 as i32)) as u32))) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_map_entry) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_map_entry) }) };
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut synx_map_entry = { let mut ____ptr: *mut hlist_node = ((*(curr)).node).next;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_map_entry) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_map_entry) }) }; curr = __v; __v }; }
                if !(!(curr).is_null()) { break '__kf_loop_2; }
                if (((*(curr)).key) == (h_synx)) {
                    kref_get((((&raw mut (*(curr)).refcount)) as *mut kref));
                    map_entry = curr;
                    break '__kf_loop_2;
                }
            }
        }
        spin_unlock_bh((((&raw mut (*((*(synx_dev)).native)).local_map_lock)) as *mut spinlock));
    }
    return map_entry;
}

// source line 958
unsafe extern "C" fn synx_util_cleanup_fence(mut synx_obj: *mut synx_coredata) {
    let mut signal_cb: *mut synx_signal_cb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_signal_cb);
    let mut flags: u64 = 0 as u64;
    let mut g_status: u32 = 0 as u32;
    let mut f_status: u32 = 0 as u32;
    let mut h_synx: u32 = (0 as u32);
    mutex_lock((((&raw mut (*(synx_obj)).obj_lock)) as *mut mutex));
    { let __lp = ((&raw mut (*(synx_obj)).map_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    signal_cb = (*(synx_obj)).signal_cb;
    f_status = synx_util_get_object_status(synx_obj);
    {
        if (((synx_debug) & ((16 as i32)))) != 0 {
            { {
}
_printk(((b"\x016synx: %4s: %s: %d: f_status:%u, signal_cb:%p, map:%u, idx:%u\n\0".as_ptr()) as *const u8), synx_debug_str((16 as i32)), ((b"synx_util_cleanup_fence\0".as_ptr()) as *const u8), (972 as i32), f_status, signal_cb, (*(synx_obj)).map_count, (*(synx_obj)).global_idx) };
        }
    }
    if (((((((((*(synx_obj)).map_count) == ((0 as u32)))) && (((signal_cb) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_signal_cb)))))) && ((((*(synx_obj)).global_idx) != ((0 as u32)))))) && (((f_status) == ((((1 as i32)) as u32))))) {
        g_status = synx_global_get_status((*(synx_obj)).global_idx);
        if ((g_status) > ((((1 as i32)) as u32))) {
            {
                if (((synx_debug) & ((8 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: signaling fence %pK with status %u\n\0".as_ptr()) as *const u8), synx_debug_str((8 as i32)), ((b"synx_util_cleanup_fence\0".as_ptr()) as *const u8), (989 as i32), (*(synx_obj)).fence, g_status) };
                }
            }
            synx_native_signal_fence(synx_obj, g_status);
        } else {
            {
                {
                    (1 as i32);
                    flags = _raw_spin_lock_irqsave(spinlock_check(dma_fence_spinlock((*(synx_obj)).fence)));
                }
                {
                }
                {
                }
            }
            if ((synx_util_get_object_status_locked(synx_obj)) == ((((1 as i32)) as u32))) {
                (*(signal_cb)).synx_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_coredata);
                synx_global_fetch_handle_details((*(synx_obj)).global_idx, (((&raw mut (h_synx))) as *mut u32));
                (*(signal_cb)).handle = h_synx;
                (*(synx_obj)).signal_cb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_signal_cb);
                synx_util_put_object(synx_obj);
                synx_global_get_ref((*(synx_obj)).global_idx);
            }
            spin_unlock_irqrestore(dma_fence_spinlock((*(synx_obj)).fence), flags);
        }
    } else {
        if (((((((*(synx_obj)).map_count) == ((0 as u32)))) && (!(signal_cb).is_null()))) && (((f_status) == ((((1 as i32)) as u32))))) {
            if dma_fence_remove_callback((*(synx_obj)).fence, (((&raw mut (*(signal_cb)).fence_cb)) as *mut dma_fence_cb)) {
                kfree(((signal_cb) as *const core::ffi::c_void));
                (*(synx_obj)).signal_cb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_signal_cb);
                synx_util_put_object(synx_obj);
                {
                    if (((synx_debug) & ((128 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: signal cb destroyed %pK\n\0".as_ptr()) as *const u8), synx_debug_str((128 as i32)), ((b"synx_util_cleanup_fence\0".as_ptr()) as *const u8), (1020 as i32), (*(synx_obj)).signal_cb) };
                    }
                }
            }
        }
    }
    mutex_unlock((((&raw mut (*(synx_obj)).obj_lock)) as *mut mutex));
}

// source line 1026
unsafe extern "C" fn synx_util_destroy_map_entry_worker(mut dispatch: *mut work_struct) {
    let mut map_entry: *mut synx_map_entry = { {
}
(((((((dispatch) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_map_entry) };
    let mut synx_obj: *mut synx_coredata = (*(map_entry)).synx_obj;
    if (!(IS_ERR_OR_NULL(((synx_obj) as *const core::ffi::c_void)))) {
        synx_util_cleanup_fence(synx_obj);
        synx_util_put_object(synx_obj);
    }
    if (!(synx_util_is_global_handle((*(map_entry)).key))) {
        clear_bit(((synx_util_global_idx((*(map_entry)).key)) as i64), (((((&raw mut (*((*(synx_dev)).native)).bitmap)) as *mut u64)) as *mut u64));
    }
    {
        if (((synx_debug) & ((16 as i32)))) != 0 {
            { {
}
_printk(((b"\x016synx: %4s: %s: %d: map entry for %u destroyed %pK\n\0".as_ptr()) as *const u8), synx_debug_str((16 as i32)), ((b"synx_util_destroy_map_entry_worker\0".as_ptr()) as *const u8), (1044 as i32), (*(map_entry)).key, map_entry) };
        }
    }
    kfree(((map_entry) as *const core::ffi::c_void));
}

// source line 1048
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_util_destroy_map_entry(mut kref: *mut kref) {
    let mut map_entry: *mut synx_map_entry = { {
}
(((((((kref) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_map_entry) };
    hash_del((((&raw mut (*(map_entry)).node)) as *mut hlist_node));
    {
        if (((synx_debug) & ((128 as i32)))) != 0 {
            { {
}
_printk(((b"\x016synx: %4s: %s: %d: map entry for %u removed %pK\n\0".as_ptr()) as *const u8), synx_debug_str((128 as i32)), ((b"synx_util_destroy_map_entry\0".as_ptr()) as *const u8), (1055 as i32), (*(map_entry)).key, map_entry) };
        }
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(map_entry)).dispatch)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(map_entry)).dispatch)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(map_entry)).dispatch)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(map_entry)).dispatch)) as *mut work_struct))).func = Some(synx_util_destroy_map_entry_worker);
        }
    }
    queue_work((*(synx_dev)).wq_cleanup, (((&raw mut (*(map_entry)).dispatch)) as *mut work_struct));
}

// source line 1060
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_util_release_map_entry(mut map_entry: *mut synx_map_entry) {
    let mut lock: *mut spinlock = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spinlock);
    if IS_ERR_OR_NULL(((map_entry) as *const core::ffi::c_void)) {
        return;
    }
    if synx_util_is_global_handle((*(map_entry)).key) {
        lock = (((&raw mut (*((*(synx_dev)).native)).global_map_lock)) as *mut spinlock);
    } else {
        lock = (((&raw mut (*((*(synx_dev)).native)).local_map_lock)) as *mut spinlock);
    }
    spin_lock_bh(lock);
    kref_put((((&raw mut (*(map_entry)).refcount)) as *mut kref), Some(synx_util_destroy_map_entry));
    spin_unlock_bh(lock);
}

// source line 1078
unsafe extern "C" fn synx_util_destroy_handle_worker(mut dispatch: *mut work_struct) {
    let mut synx_data: *mut synx_handle_coredata = { {
}
(((((((dispatch) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_handle_coredata) };
    synx_util_release_map_entry((((*(synx_data)).map_entry) as *mut synx_map_entry));
    {
        if (((synx_debug) & ((16 as i32)))) != 0 {
            { {
}
_printk(((b"\x016synx: %4s: %s: %d: handle %u destroyed %pK\n\0".as_ptr()) as *const u8), synx_debug_str((16 as i32)), ((b"synx_util_destroy_handle_worker\0".as_ptr()) as *const u8), (1087 as i32), (*(synx_data)).key, synx_data) };
        }
    }
    kfree(((synx_data) as *const core::ffi::c_void));
}

// source line 1091
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_util_destroy_handle(mut kref: *mut kref) {
    let mut synx_data: *mut synx_handle_coredata = { {
}
(((((((kref) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_handle_coredata) };
    hash_del((((&raw mut (*(synx_data)).node)) as *mut hlist_node));
    {
        if (((synx_debug) & ((128 as i32)))) != 0 {
            { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] handle %u removed %pK\n\0".as_ptr()) as *const u8), synx_debug_str((128 as i32)), ((b"synx_util_destroy_handle\0".as_ptr()) as *const u8), (1099 as i32), (*((*(synx_data)).client)).id, (*(synx_data)).key, synx_data) };
        }
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(synx_data)).dispatch)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(synx_data)).dispatch)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(synx_data)).dispatch)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(synx_data)).dispatch)) as *mut work_struct))).func = Some(synx_util_destroy_handle_worker);
        }
    }
    queue_work((*(synx_dev)).wq_cleanup, (((&raw mut (*(synx_data)).dispatch)) as *mut work_struct));
}

// source line 1104
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_util_release_handle(mut synx_data: *mut synx_handle_coredata) {
    let mut client: *mut synx_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_client);
    if IS_ERR_OR_NULL(((synx_data) as *const core::ffi::c_void)) {
        return;
    }
    client = (*(synx_data)).client;
    if IS_ERR_OR_NULL(((client) as *const core::ffi::c_void)) {
        return;
    }
    spin_lock_bh((((&raw mut (*(client)).handle_map_lock)) as *mut spinlock));
    kref_put((((&raw mut (*(synx_data)).refcount)) as *mut kref), Some(synx_util_destroy_handle));
    spin_unlock_bh((((&raw mut (*(client)).handle_map_lock)) as *mut spinlock));
}

// source line 1121
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_util_get_bind_ops(mut r#type: u32) -> *mut bind_operations {
    let mut client_ops: *mut synx_registered_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_registered_ops);
    if (!(synx_util_is_valid_bind_type(r#type))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut bind_operations);
    }
    mutex_lock((((&raw mut (*(synx_dev)).vtbl_lock)) as *mut mutex));
    client_ops = (((((((&raw mut (*(synx_dev)).bind_vtbl)) as *mut synx_registered_ops)).wrapping_offset((r#type) as isize))) as *mut synx_registered_ops);
    if (!((*(client_ops)).valid)) {
        mutex_unlock((((&raw mut (*(synx_dev)).vtbl_lock)) as *mut mutex));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut bind_operations);
    }
    mutex_unlock((((&raw mut (*(synx_dev)).vtbl_lock)) as *mut mutex));
    return (((&raw mut (*(client_ops)).ops)) as *mut bind_operations);
}

// source line 1139
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_util_alloc_cb_entry(mut client: *mut synx_client, mut data: *mut synx_kernel_payload, mut cb_idx: *mut u32) -> i32 {
    let mut idx: i64 = 0 as i64;
    let mut cb: *mut synx_client_cb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_client_cb);
    if (((((((IS_ERR_OR_NULL(((client) as *const core::ffi::c_void))) as i32)) != 0) || ((((IS_ERR_OR_NULL(((data) as *const core::ffi::c_void))) as i32)) != 0))) || ((((IS_ERR_OR_NULL(((cb_idx) as *const core::ffi::c_void))) as i32)) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    idx = synx_util_get_free_handle((((&raw mut (*(client)).cb_bitmap)) as *mut u64), (((4096 as i32)) as u32));
    if ((idx) >= ((((4096 as i32)) as i64))) {
        {
            if (((synx_debug) & ((1 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] free cb index not available\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_util_alloc_cb_entry\0".as_ptr()) as *const u8), (1154 as i32), (*(client)).id) };
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    cb = (((((((&raw mut (*(client)).cb_table)) as *mut synx_client_cb)).wrapping_offset((idx) as isize))) as *mut synx_client_cb);
    memset(((cb) as *mut core::ffi::c_void), (0 as i32), (64u64));
    (*(cb)).is_valid = ((1 as i32)) != 0;
    (*(cb)).client = client;
    (*(cb)).idx = ((idx) as u32);
    memcpy((((((&raw mut (*(cb)).kernel_cb)) as *mut synx_kernel_payload)) as *mut core::ffi::c_void), ((data) as *const core::ffi::c_void), (32u64));
    (*(cb_idx)) = ((idx) as u32);
    {
        if (((synx_debug) & ((16 as i32)))) != 0 {
            { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] allocated cb index %u\n\0".as_ptr()) as *const u8), synx_debug_str((16 as i32)), ((b"synx_util_alloc_cb_entry\0".as_ptr()) as *const u8), (1168 as i32), (*(client)).id, (*(cb_idx))) };
        }
    }
    return (0 as i32);
}

// source line 1172
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_util_clear_cb_entry(mut client: *mut synx_client, mut cb: *mut synx_client_cb) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut idx: u32 = 0 as u32;
    if IS_ERR_OR_NULL(((cb) as *const core::ffi::c_void)) {
        return ((22 as i32)).wrapping_neg();
    }
    idx = (*(cb)).idx;
    memset(((cb) as *mut core::ffi::c_void), (0 as i32), (64u64));
    if (((idx) != 0) && (((idx) < ((((4096 as i32)) as u32))))) {
        clear_bit(((idx) as i64), (((((&raw mut (*(client)).cb_bitmap)) as *mut u64)) as *mut u64));
    } else {
        {
            if (((synx_debug) & ((1 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: invalid index\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_util_clear_cb_entry\0".as_ptr()) as *const u8), (1186 as i32)) };
            }
        }
        rc = ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 1193
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_util_default_user_callback(mut h_synx: u32, mut status: i32, mut data: *mut core::ffi::c_void) {
    let mut cb: *mut synx_client_cb = ((data) as *mut synx_client_cb);
    let mut client: *mut synx_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_client);
    if ((!(cb).is_null()) && (!((*(cb)).client).is_null())) {
        client = (*(cb)).client;
        {
            if (((synx_debug) & ((16 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] user cb queued for handle %d\n\0".as_ptr()) as *const u8), synx_debug_str((16 as i32)), ((b"synx_util_default_user_callback\0".as_ptr()) as *const u8), (1203 as i32), (*(client)).id, h_synx) };
            }
        }
        ((*(cb)).kernel_cb).status = ((status) as u32);
        mutex_lock((((&raw mut (*(client)).event_q_lock)) as *mut mutex));
        list_add_tail((((&raw mut (*(cb)).node)) as *mut list_head), (((&raw mut (*(client)).event_q)) as *mut list_head));
        mutex_unlock((((&raw mut (*(client)).event_q_lock)) as *mut mutex));
        __wake_up((((&raw mut (*(client)).event_wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    } else {
        {
            if (((synx_debug) & ((1 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: invalid params\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_util_default_user_callback\0".as_ptr()) as *const u8), (1210 as i32)) };
            }
        }
    }
}

// source line 1214
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_util_callback_dispatch(mut synx_obj: *mut synx_coredata, mut status: u32) {
    let mut synx_cb: *mut synx_cb_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_cb_data);
    let mut synx_cb_temp: *mut synx_cb_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_cb_data);
    if IS_ERR_OR_NULL(((synx_obj) as *const core::ffi::c_void)) {
        {
            if (((synx_debug) & ((1 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: invalid arguments\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_util_callback_dispatch\0".as_ptr()) as *const u8), (1219 as i32)) };
            }
        }
        return;
    }
    {
        { { let __v: *mut synx_cb_data = { {
}
((((((((*((((&raw mut (*(synx_obj)).reg_cbs_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((104 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_cb_data) }; synx_cb = __v; __v }; { let __v: *mut synx_cb_data = { {
}
(((((((((*(synx_cb)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((104 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_cb_data) }; synx_cb_temp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut synx_cb_data = synx_cb_temp; synx_cb = __v; __v }; { let __v: *mut synx_cb_data = { {
}
(((((((((*(synx_cb_temp)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((104 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_cb_data) }; synx_cb_temp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(synx_cb)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(synx_obj)).reg_cbs_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(synx_cb)).timeout) != (((((1 as i32)).wrapping_neg()) as u64))) {
                {
                    if (((synx_debug) & ((16 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: Deleting timer synx_cb %p, timeout 0x%llx\n\0".as_ptr()) as *const u8), synx_debug_str((16 as i32)), ((b"synx_util_callback_dispatch\0".as_ptr()) as *const u8), (1229 as i32), synx_cb, (*(synx_cb)).timeout) };
                    }
                }
                timer_delete_sync((((&raw mut (*(synx_cb)).synx_timer)) as *mut timer_list));
            }
            (*(synx_cb)).status = status;
            list_del_init((((&raw mut (*(synx_cb)).node)) as *mut list_head));
            queue_work((*(synx_dev)).wq_cb, (((&raw mut (*(synx_cb)).cb_dispatch)) as *mut work_struct));
            {
                if (((synx_debug) & ((16 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: dispatched callback\n\0".as_ptr()) as *const u8), synx_debug_str((16 as i32)), ((b"synx_util_callback_dispatch\0".as_ptr()) as *const u8), (1236 as i32)) };
                }
            }
        }
    }
}

// source line 1240
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_util_cb_dispatch(mut cb_dispatch: *mut work_struct) {
    let mut synx_cb: *mut synx_cb_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_cb_data);
    let mut client: *mut synx_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_client);
    let mut cb: *mut synx_client_cb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_client_cb);
    let mut payload: synx_kernel_payload = core::mem::zeroed::<synx_kernel_payload>();
    let mut status: u32 = 0 as u32;
    '__lbl_free: {
        '__lbl_fail: {
            synx_cb = { {
}
(((((((cb_dispatch) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_cb_data) };
            client = synx_get_client((*(synx_cb)).session);
            if IS_ERR_OR_NULL(((client) as *const core::ffi::c_void)) {
                {
                    if (((synx_debug) & ((1 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: invalid session data %pK in cb payload\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_util_cb_dispatch\0".as_ptr()) as *const u8), (1253 as i32), (*(synx_cb)).session) };
                    }
                }
                break '__lbl_free;
            }
            if (((((*(synx_cb)).idx) == ((0 as u32)))) || ((((*(synx_cb)).idx) >= ((((4096 as i32)) as u32))))) {
                {
                    if (((synx_debug) & ((1 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] invalid cb index %u\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_util_cb_dispatch\0".as_ptr()) as *const u8), (1261 as i32), (*(client)).id, (*(synx_cb)).idx) };
                    }
                }
                break '__lbl_fail;
            }
            status = (*(synx_cb)).status;
            cb = (((((((&raw mut (*(client)).cb_table)) as *mut synx_client_cb)).wrapping_offset(((*(synx_cb)).idx) as isize))) as *mut synx_client_cb);
            if (!((*(cb)).is_valid)) {
                {
                    if (((synx_debug) & ((1 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: invalid cb payload\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_util_cb_dispatch\0".as_ptr()) as *const u8), (1268 as i32)) };
                    }
                }
                break '__lbl_fail;
            }
            memcpy((((((&raw mut (payload))) as *mut synx_kernel_payload)) as *mut core::ffi::c_void), (((((&raw mut (*(cb)).kernel_cb)) as *mut synx_kernel_payload)) as *const core::ffi::c_void), (32u64));
            (payload).status = status;
            if ((((match ((payload).cb_func) { Some(__f) => __f as usize, None => 0usize }) as u64)) == (((synx_util_default_user_callback as *const () as usize) as u64))) {
                (payload).data = ((cb) as *mut core::ffi::c_void);
            } else {
                if (synx_util_clear_cb_entry(client, cb)) != 0 {
                    if (((synx_debug) & ((1 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] error clearing cb entry\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_util_cb_dispatch\0".as_ptr()) as *const u8), (1290 as i32), (*(client)).id) };
                    }
                }
            }
            {
                if (((synx_debug) & ((8 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: callback dispatched for handle %u, status %u, data %pK\n\0".as_ptr()) as *const u8), synx_debug_str((8 as i32)), ((b"synx_util_cb_dispatch\0".as_ptr()) as *const u8), (1295 as i32), (payload).h_synx, (payload).status, (payload).data) };
                }
            }
            (((payload).cb_func).unwrap_unchecked())((payload).h_synx, (((payload).status) as i32), (payload).data);
        } // label: fail
        synx_put_client(client);
    } // label: free
    kfree(((synx_cb) as *const core::ffi::c_void));
}

// source line 1307
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_get_child_coredata(mut synx_obj: *mut synx_coredata, mut child_synx_obj: *mut *mut *mut synx_coredata, mut num_fences: *mut i32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut handle_count: i32 = 0 as i32;
    let mut h_child: u32 = 0 as u32;
    let mut array: *mut dma_fence_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence_array);
    let mut synx_datas: *mut *mut synx_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut synx_coredata);
    let mut fence_entry: *mut synx_map_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_map_entry);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_fail: {
        rc = (0 as i32);
        i = (0 as i32);
        handle_count = (0 as i32);
        h_child = (0 as u32);
        array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence_array);
        synx_datas = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut synx_coredata);
        fence_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_map_entry);
        if (((((IS_ERR_OR_NULL(((synx_obj) as *const core::ffi::c_void))) as i32)) != 0) || ((((IS_ERR_OR_NULL(((num_fences) as *const core::ffi::c_void))) as i32)) != 0)) {
            return ((22 as i32)).wrapping_neg();
        }
        if dma_fence_is_array((*(synx_obj)).fence) {
            array = to_dma_fence_array((*(synx_obj)).fence);
            if IS_ERR_OR_NULL(((array) as *const core::ffi::c_void)) {
                return ((22 as i32)).wrapping_neg();
            }
            synx_datas = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof((((*(array)).num_fences) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof((((*(array)).num_fences) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut *mut synx_coredata);
            if IS_ERR_OR_NULL(((synx_datas) as *const core::ffi::c_void)) {
                return ((12 as i32)).wrapping_neg();
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(array)).num_fences))) { break '__kf_loop_1; }
                    h_child = synx_util_get_fence_entry((((*((*(array)).fences).wrapping_offset((i) as isize))) as u64), (((1 as i32)) as u32));
                    fence_entry = synx_util_get_map_entry(h_child);
                    if (((((IS_ERR_OR_NULL(((fence_entry) as *const core::ffi::c_void))) as i32)) != 0) || ((((IS_ERR_OR_NULL((((*(fence_entry)).synx_obj) as *const core::ffi::c_void))) as i32)) != 0)) {
                        {
                            if (((synx_debug) & ((1 as i32)))) != 0 {
                                { {
}
_printk(((b"\x016synx: %4s: %s: %d: Invalid handle access %u\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_get_child_coredata\0".as_ptr()) as *const u8), (1331 as i32), h_child) };
                            }
                        }
                        rc = ((2 as i32)).wrapping_neg();
                        break '__lbl_fail;
                    }
                    (*(synx_datas).wrapping_offset(({ let __old = handle_count; let __nv = (__old).wrapping_add(1); handle_count = __nv; __old }) as isize)) = (*(fence_entry)).synx_obj;
                    synx_util_release_map_entry(fence_entry);
                }
            }
        }
        (*(child_synx_obj)) = synx_datas;
        (*(num_fences)) = handle_count;
        return rc;
    } // label: fail
    kfree(((synx_datas) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 1349
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_util_get_fence_entry(mut key: u64, mut global: u32) -> u32 {
    let mut h_synx: u32 = (0 as u32);
    let mut curr: *mut synx_fence_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_fence_entry);
    spin_lock_bh((((&raw mut (*((*(synx_dev)).native)).fence_map_lock)) as *mut spinlock));
    {
        curr = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (*((*(synx_dev)).native)).fence_map)) as *mut hlist_head)).wrapping_offset((hash_64_generic(key, (((10 as i32)) as u32))) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_fence_entry) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_fence_entry) }) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut synx_fence_entry = { let mut ____ptr: *mut hlist_node = ((*(curr)).node).next;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_fence_entry) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_fence_entry) }) }; curr = __v; __v }; }
            if !(!(curr).is_null()) { break '__kf_loop_1; }
            if (((*(curr)).key) == (key)) {
                if (global) != 0 {
                    h_synx = (*(curr)).g_handle;
                }
                if ((h_synx) == ((0 as u32))) {
                    h_synx = (*(curr)).l_handle;
                }
                break '__kf_loop_1;
            }
        }
    }
    spin_unlock_bh((((&raw mut (*((*(synx_dev)).native)).fence_map_lock)) as *mut spinlock));
    return h_synx;
}

// source line 1372
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_util_release_fence_entry(mut key: u64) {
    let mut entry: *mut synx_fence_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_fence_entry);
    let mut curr: *mut synx_fence_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_fence_entry);
    spin_lock_bh((((&raw mut (*((*(synx_dev)).native)).fence_map_lock)) as *mut spinlock));
    {
        curr = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (*((*(synx_dev)).native)).fence_map)) as *mut hlist_head)).wrapping_offset((hash_64_generic(key, (((10 as i32)) as u32))) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_fence_entry) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_fence_entry) }) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut synx_fence_entry = { let mut ____ptr: *mut hlist_node = ((*(curr)).node).next;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_fence_entry) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_fence_entry) }) }; curr = __v; __v }; }
            if !(!(curr).is_null()) { break '__kf_loop_1; }
            if (((*(curr)).key) == (key)) {
                entry = curr;
                break '__kf_loop_1;
            }
        }
    }
    if !(entry).is_null() {
        hash_del((((&raw mut (*(entry)).node)) as *mut hlist_node));
        {
            if (((synx_debug) & ((128 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: released fence entry %pK for fence %pK\n\0".as_ptr()) as *const u8), synx_debug_str((128 as i32)), ((b"synx_util_release_fence_entry\0".as_ptr()) as *const u8), (1389 as i32), entry, ((key) as *mut core::ffi::c_void)) };
            }
        }
        kfree(((entry) as *const core::ffi::c_void));
    }
    spin_unlock_bh((((&raw mut (*((*(synx_dev)).native)).fence_map_lock)) as *mut spinlock));
}

// source line 1396
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_util_insert_fence_entry(mut entry: *mut synx_fence_entry, mut h_synx: *mut u32, mut global: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut curr: *mut synx_fence_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_fence_entry);
    if (((((IS_ERR_OR_NULL(((entry) as *const core::ffi::c_void))) as i32)) != 0) || ((((IS_ERR_OR_NULL(((h_synx) as *const core::ffi::c_void))) as i32)) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    spin_lock_bh((((&raw mut (*((*(synx_dev)).native)).fence_map_lock)) as *mut spinlock));
    {
        curr = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (*((*(synx_dev)).native)).fence_map)) as *mut hlist_head)).wrapping_offset((hash_64_generic((*(entry)).key, (((10 as i32)) as u32))) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_fence_entry) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_fence_entry) }) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut synx_fence_entry = { let mut ____ptr: *mut hlist_node = ((*(curr)).node).next;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_fence_entry) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_fence_entry) }) }; curr = __v; __v }; }
            if !(!(curr).is_null()) { break '__kf_loop_1; }
            if (((*(curr)).key) == ((*(entry)).key)) {
                if (global) != 0 {
                    (*(h_synx)) = (*(curr)).g_handle;
                }
                if (((((*(h_synx))) == ((0 as u32)))) || ((!((global) != 0)))) {
                    (*(h_synx)) = (*(curr)).l_handle;
                }
                rc = ((114 as i32)).wrapping_neg();
                break '__kf_loop_1;
            }
        }
    }
    if ((rc) == ((0 as i32))) {
        hlist_add_head((((&raw mut (*(entry)).node)) as *mut hlist_node), (((((((&raw mut (*((*(synx_dev)).native)).fence_map)) as *mut hlist_head)).wrapping_offset((hash_64_generic((*(entry)).key, (((10 as i32)) as u32))) as isize))) as *mut hlist_head));
        {
            if (((synx_debug) & ((128 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: added fence entry %pK for fence %pK\n\0".as_ptr()) as *const u8), synx_debug_str((128 as i32)), ((b"synx_util_insert_fence_entry\0".as_ptr()) as *const u8), (1426 as i32), entry, (((*(entry)).key) as *mut core::ffi::c_void)) };
            }
        }
    }
    spin_unlock_bh((((&raw mut (*((*(synx_dev)).native)).fence_map_lock)) as *mut spinlock));
    return rc;
}

// source line 1433
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_get_client(mut session: *mut synx_session) -> *mut synx_client {
    let mut client: *mut synx_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_client);
    let mut curr: *mut synx_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_client);
    if IS_ERR_OR_NULL(((session) as *const core::ffi::c_void)) {
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut synx_client);
    }
    spin_lock_bh((((&raw mut (*((*(synx_dev)).native)).metadata_map_lock)) as *mut spinlock));
    {
        curr = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (*((*(synx_dev)).native)).client_metadata_map)) as *mut hlist_head)).wrapping_offset((hash_64_generic(((session) as u64), (((8 as i32)) as u32))) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((264912 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_client) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_client) }) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut synx_client = { let mut ____ptr: *mut hlist_node = ((*(curr)).node).next;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((264912 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_client) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_client) }) }; curr = __v; __v }; }
            if !(!(curr).is_null()) { break '__kf_loop_1; }
            if ((curr) == (((session) as *mut synx_client))) {
                if (*(curr)).active {
                    kref_get((((&raw mut (*(curr)).refcount)) as *mut kref));
                    client = curr;
                }
                break '__kf_loop_1;
            }
        }
    }
    spin_unlock_bh((((&raw mut (*((*(synx_dev)).native)).metadata_map_lock)) as *mut spinlock));
    return client;
}

// source line 1457
unsafe extern "C" fn synx_client_cleanup(mut dispatch: *mut work_struct) {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut client: *mut synx_client = { {
}
(((((((dispatch) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((264880 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_client) };
    let mut curr: *mut synx_handle_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_handle_coredata);
    let mut tmp: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    if (___ratelimit((((&raw mut (synx_ratelimit_state))) as *mut ratelimit_state), ((b"synx_client_cleanup\0".as_ptr()) as *const u8))) != 0 {
        if (((synx_debug) & ((4 as i32)))) != 0 {
            { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] session removed %s\n\0".as_ptr()) as *const u8), synx_debug_str((4 as i32)), ((b"synx_client_cleanup\0".as_ptr()) as *const u8), (1467 as i32), (*(client)).id, (((&raw mut (*(client)).name)) as *mut u8)) };
        }
    }
    {
        { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: *mut synx_handle_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_handle_coredata); curr = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((curr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_handle_coredata)))) && (((((i) as u64)) < ((256 as u64)))))) { break '__kf_loop_1; }
            {
                curr = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (*(client)).handle_map)) as *mut hlist_head)).wrapping_offset((i) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_handle_coredata) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_handle_coredata) }) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut synx_handle_coredata = { let mut ____ptr: *mut hlist_node = tmp;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_handle_coredata) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_handle_coredata) }) }; curr = __v; __v }; }
                    if !(((!(curr).is_null()) && (((1 as i32)) != 0))) { break '__kf_loop_2; }
                    if (___ratelimit((((&raw mut (synx_ratelimit_state))) as *mut ratelimit_state), ((b"synx_client_cleanup\0".as_ptr()) as *const u8))) != 0 {
                        if (((synx_debug) & ((2 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] un-released handle %u\n\0".as_ptr()) as *const u8), synx_debug_str((2 as i32)), ((b"synx_client_cleanup\0".as_ptr()) as *const u8), (1476 as i32), (*(client)).id, (*(curr)).key) };
                        }
                    }
                    j = ((kref_read((((((&raw mut (*(curr)).refcount)) as *mut kref)) as *const kref))) as i32);
                    '__kf_loop_3: while ({ let __old = j; let __nv = (__old).wrapping_sub(1); j = __nv; __old }) != 0 {
                        kref_put((((&raw mut (*(curr)).refcount)) as *mut kref), Some(synx_util_destroy_handle));
                    }
                }
            }
        }
    }
    mutex_destroy((((&raw mut (*(client)).event_q_lock)) as *mut mutex));
    {
        if (((synx_debug) & ((16 as i32)))) != 0 {
            { {
}
_printk(((b"\x016synx: %4s: %s: %d: session %llu [%s] destroyed %pK\n\0".as_ptr()) as *const u8), synx_debug_str((16 as i32)), ((b"synx_client_cleanup\0".as_ptr()) as *const u8), (1486 as i32), (*(client)).id, (((&raw mut (*(client)).name)) as *mut u8), client) };
        }
    }
    vfree(((client) as *const core::ffi::c_void));
}

// source line 1490
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_client_destroy(mut kref: *mut kref) {
    let mut client: *mut synx_client = { {
}
(((((((kref) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((96 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_client) };
    hash_del((((&raw mut (*(client)).node)) as *mut hlist_node));
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(client)).dispatch)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(client)).dispatch)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(client)).dispatch)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(client)).dispatch)) as *mut work_struct))).func = Some(synx_client_cleanup);
        }
    }
    queue_work((*(synx_dev)).wq_cleanup, (((&raw mut (*(client)).dispatch)) as *mut work_struct));
}

// source line 1501
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_put_client(mut client: *mut synx_client) {
    if IS_ERR_OR_NULL(((client) as *const core::ffi::c_void)) {
        return;
    }
    spin_lock_bh((((&raw mut (*((*(synx_dev)).native)).metadata_map_lock)) as *mut spinlock));
    kref_put((((&raw mut (*(client)).refcount)) as *mut kref), Some(synx_client_destroy));
    spin_unlock_bh((((&raw mut (*((*(synx_dev)).native)).metadata_map_lock)) as *mut spinlock));
}

// source line 1511
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_util_generate_timestamp(mut timestamp: *mut u8, mut size: u64) {
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut tm: tm = core::mem::zeroed::<tm>();
    ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
    time64_to_tm((tv).tv_sec, (0 as i32), (((&raw mut (tm))) as *mut tm));
    snprintf(timestamp, size, ((b"%02d-%02d %02d:%02d:%02d\0".as_ptr()) as *const u8), (((tm).tm_mon).wrapping_add((1 as i32))), (tm).tm_mday, (tm).tm_hour, (tm).tm_min, (tm).tm_sec);
}

// source line 1523
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_util_log_error(mut client_id: u32, mut h_synx: u32, mut err: i32) {
    let mut err_node: *mut error_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut error_node);
    if (!(!((*(synx_dev)).debugfs_root).is_null())) {
        return;
    }
    err_node = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((72u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((72u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut error_node);
    if (!(!(err_node).is_null())) {
        return;
    }
    (*(err_node)).client_id = client_id;
    (*(err_node)).error_code = err;
    (*(err_node)).h_synx = h_synx;
    synx_util_generate_timestamp((((&raw mut (*(err_node)).timestamp)) as *mut u8), (32u64));
    mutex_lock((((&raw mut (*(synx_dev)).error_lock)) as *mut mutex));
    list_add((((&raw mut (*(err_node)).node)) as *mut list_head), (((&raw mut (*(synx_dev)).error_list)) as *mut list_head));
    mutex_unlock((((&raw mut (*(synx_dev)).error_lock)) as *mut mutex));
}

// source line 1545
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_util_save_data(mut fence: *mut core::ffi::c_void, mut flags: u32, mut h_synx: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut entry: *mut synx_entry_64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_entry_64);
    let mut curr: *mut synx_entry_64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_entry_64);
    let mut key: u64 = 0 as u64;
    let mut tbl: u32 = synx_util_map_params_to_type(flags);
    match ((tbl) as i128) {
        0 => '__kf_sw_1: {
            key = (((*(((fence) as *mut u32)))) as u64);
            spin_lock_bh((((&raw mut (*((*(synx_dev)).native)).csl_map_lock)) as *mut spinlock));
            {
                curr = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (*((*(synx_dev)).native)).csl_fence_map)) as *mut hlist_head)).wrapping_offset((hash_64_generic(key, (((8 as i32)) as u32))) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_entry_64) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_entry_64) }) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut synx_entry_64 = { let mut ____ptr: *mut hlist_node = ((*(curr)).node).next;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_entry_64) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_entry_64) }) }; curr = __v; __v }; }
                    if !(!(curr).is_null()) { break '__kf_loop_2; }
                    if (((*(curr)).key) == (key)) {
                        rc = ((114 as i32)).wrapping_neg();
                        break '__kf_loop_2;
                    }
                }
            }
            if ((rc) == ((0 as i32))) {
                entry = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((40u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((40u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut synx_entry_64);
                if !(entry).is_null() {
                    (*((((&raw mut (*(entry)).data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = h_synx;
                    (*(entry)).key = key;
                    kref_init((((&raw mut (*(entry)).refcount)) as *mut kref));
                    hlist_add_head((((&raw mut (*(entry)).node)) as *mut hlist_node), (((((((&raw mut (*((*(synx_dev)).native)).csl_fence_map)) as *mut hlist_head)).wrapping_offset((hash_64_generic((*(entry)).key, (((8 as i32)) as u32))) as isize))) as *mut hlist_head));
                    {
                        if (((synx_debug) & ((128 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016synx: %4s: %s: %d: added csl fence %llu to map %pK\n\0".as_ptr()) as *const u8), synx_debug_str((128 as i32)), ((b"synx_util_save_data\0".as_ptr()) as *const u8), (1574 as i32), (*(entry)).key, entry) };
                        }
                    }
                } else {
                    rc = ((12 as i32)).wrapping_neg();
                }
            }
            spin_unlock_bh((((&raw mut (*((*(synx_dev)).native)).csl_map_lock)) as *mut spinlock));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                if (((synx_debug) & ((1 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: invalid hash table selection\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_util_save_data\0".as_ptr()) as *const u8), (1582 as i32)) };
                }
            }
            kfree(((entry) as *const core::ffi::c_void));
            rc = ((22 as i32)).wrapping_neg();
        },
    }
    return rc;
}

// source line 1590
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_util_retrieve_data(mut fence: *mut core::ffi::c_void, mut r#type: u32) -> *mut synx_entry_64 {
    let mut key: u64 = 0 as u64;
    let mut entry: *mut synx_entry_64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_entry_64);
    let mut curr: *mut synx_entry_64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_entry_64);
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            key = (((*(((fence) as *mut u32)))) as u64);
            spin_lock_bh((((&raw mut (*((*(synx_dev)).native)).csl_map_lock)) as *mut spinlock));
            {
                curr = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (*((*(synx_dev)).native)).csl_fence_map)) as *mut hlist_head)).wrapping_offset((hash_64_generic(key, (((8 as i32)) as u32))) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_entry_64) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_entry_64) }) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut synx_entry_64 = { let mut ____ptr: *mut hlist_node = ((*(curr)).node).next;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_entry_64) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_entry_64) }) }; curr = __v; __v }; }
                    if !(!(curr).is_null()) { break '__kf_loop_2; }
                    if (((*(curr)).key) == (key)) {
                        kref_get((((&raw mut (*(curr)).refcount)) as *mut kref));
                        entry = curr;
                        break '__kf_loop_2;
                    }
                }
            }
            spin_unlock_bh((((&raw mut (*((*(synx_dev)).native)).csl_map_lock)) as *mut spinlock));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                if (((synx_debug) & ((1 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: invalid hash table selection %u\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_util_retrieve_data\0".as_ptr()) as *const u8), (1613 as i32), r#type) };
                }
            }
        },
    }
    return entry;
}

// source line 1619
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_util_destroy_data(mut kref: *mut kref) {
    let mut entry: *mut synx_entry_64 = { {
}
(((((((kref) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_entry_64) };
    hash_del((((&raw mut (*(entry)).node)) as *mut hlist_node));
    {
        if (((synx_debug) & ((128 as i32)))) != 0 {
            { {
}
_printk(((b"\x016synx: %4s: %s: %d: released fence %llu entry %pK\n\0".as_ptr()) as *const u8), synx_debug_str((128 as i32)), ((b"synx_util_destroy_data\0".as_ptr()) as *const u8), (1626 as i32), (*(entry)).key, entry) };
        }
    }
    kfree(((entry) as *const core::ffi::c_void));
}

// source line 1630
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_util_remove_data(mut fence: *mut core::ffi::c_void, mut r#type: u32) {
    let mut key: u64 = 0 as u64;
    let mut entry: *mut synx_entry_64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_entry_64);
    let mut curr: *mut synx_entry_64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_entry_64);
    if IS_ERR_OR_NULL(((fence) as *const core::ffi::c_void)) {
        return;
    }
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            key = (((*(((fence) as *mut u32)))) as u64);
            spin_lock_bh((((&raw mut (*((*(synx_dev)).native)).csl_map_lock)) as *mut spinlock));
            {
                curr = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (*((*(synx_dev)).native)).csl_fence_map)) as *mut hlist_head)).wrapping_offset((hash_64_generic(key, (((8 as i32)) as u32))) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_entry_64) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_entry_64) }) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut synx_entry_64 = { let mut ____ptr: *mut hlist_node = ((*(curr)).node).next;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_entry_64) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_entry_64) }) }; curr = __v; __v }; }
                    if !(!(curr).is_null()) { break '__kf_loop_2; }
                    if (((*(curr)).key) == (key)) {
                        entry = curr;
                        break '__kf_loop_2;
                    }
                }
            }
            if !(entry).is_null() {
                kref_put((((&raw mut (*(entry)).refcount)) as *mut kref), Some(synx_util_destroy_data));
            }
            spin_unlock_bh((((&raw mut (*((*(synx_dev)).native)).csl_map_lock)) as *mut spinlock));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                if (((synx_debug) & ((1 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: invalid hash table selection %u\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_util_remove_data\0".as_ptr()) as *const u8), (1657 as i32), r#type) };
                }
            }
        },
    }
}

// source line 1661
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_util_map_import_params_to_create(mut params: *mut synx_import_indv_params, mut c_params: *mut synx_create_params) {
    if (((((IS_ERR_OR_NULL(((params) as *const core::ffi::c_void))) as i32)) != 0) || ((((IS_ERR_OR_NULL(((c_params) as *const core::ffi::c_void))) as i32)) != 0)) {
        return;
    }
    if ((((*(params)).flags) & ((((2 as i32)) as u32)))) != 0 {
        { let __lp = ((&raw mut (*(c_params)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if ((((*(params)).flags) & ((((1 as i32)) as u32)))) != 0 {
        { let __lp = ((&raw mut (*(c_params)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if ((((*(params)).flags) & ((((8 as i32)) as u32)))) != 0 {
        { let __lp = ((&raw mut (*(c_params)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u32))); *__lp = __nv; __nv };
    }
}

// source line 1678
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_util_map_client_id_to_core(mut id: u32) -> u32 {
    let mut core_id: u32 = 0 as u32;
    match ((id) as i128) {
        0 => '__kf_sw_1: {
            core_id = (0 as u32);
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            core_id = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            core_id = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            core_id = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            core_id = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            core_id = (((6 as i32)) as u32);
        },
    }
    return core_id;
}

