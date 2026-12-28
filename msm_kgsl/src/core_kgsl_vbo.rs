// ===========================================================================
// LAYER 1: Module Core Logic — kgsl_vbo
// Source: qcom/opensource/graphics-kernel/kgsl_vbo.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_kgsl_t16_init_completion"]
    fn init_completion(x: *mut completion);
    #[link_name = "__kabi_wrap_msm_kgsl_t16_trace_kgsl_mem_add_bind_range"]
    fn trace_kgsl_mem_add_bind_range(target: *mut kgsl_mem_entry, offset: u64, child: *mut kgsl_mem_entry, length: u64);
    #[link_name = "__kabi_wrap_msm_kgsl_t16_trace_kgsl_mem_remove_bind_range"]
    fn trace_kgsl_mem_remove_bind_range(target: *mut kgsl_mem_entry, offset: u64, child: *mut kgsl_mem_entry, length: u64);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut kgsl_vbo_ops: kgsl_memdesc_ops = unsafe { { let mut __init: kgsl_memdesc_ops = core::mem::zeroed();
__init.put_gpuaddr = Some(kgsl_sharedmem_vbo_put_gpuaddr);
__init } };
    pub static kgsl_sharedmem_bind_fence_ops: dma_fence_ops = unsafe { { let mut __init: dma_fence_ops = core::mem::zeroed();
__init.get_driver_name = Some(bind_fence_get_driver_name);
__init.get_timeline_name = Some(bind_fence_get_timeline_name);
__init.release = Some(bind_fence_release);
__init } };
}
use __globals::kgsl_vbo_ops;
use __globals::kgsl_sharedmem_bind_fence_ops;

// source line 24
unsafe extern "C" fn bind_to_range(mut node: *mut interval_tree_node) -> *mut kgsl_memdesc_bind_range {
    return { {
}
(((((((node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_memdesc_bind_range) };
}

// source line 29
unsafe extern "C" fn bind_range_create(mut start: u64, mut last: u64, mut entry: *mut kgsl_mem_entry) -> *mut kgsl_memdesc_bind_range {
    let mut range: *mut kgsl_memdesc_bind_range = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((56u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((56u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut kgsl_memdesc_bind_range);
    if (!(!(range).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_memdesc_bind_range);
    }
    ((*(range)).range).start = start;
    ((*(range)).range).last = last;
    (*(range)).entry = kgsl_mem_entry_get(entry);
    if (!(!((*(range)).entry).is_null())) {
        kfree(((range) as *const core::ffi::c_void));
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_memdesc_bind_range);
    }
    atomic_inc((((&raw mut (*(entry)).vbo_count)) as *mut atomic_t));
    return range;
}

// source line 51
unsafe extern "C" fn bind_range_destroy(mut range: *mut kgsl_memdesc_bind_range) {
    let mut entry: *mut kgsl_mem_entry = (*(range)).entry;
    atomic_dec((((&raw mut (*(entry)).vbo_count)) as *mut atomic_t));
    kgsl_mem_entry_put(entry);
    kfree(((range) as *const core::ffi::c_void));
}

// source line 60
unsafe extern "C" fn bind_range_len(mut range: *mut kgsl_memdesc_bind_range) -> u64 {
    return ((((((*(range)).range).last).wrapping_sub(((*(range)).range).start))).wrapping_add((((1 as i32)) as u64)));
}

// source line 65
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_memdesc_print_vbo_ranges(mut entry: *mut kgsl_mem_entry, mut s: *mut seq_file) {
    let mut next: *mut interval_tree_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut interval_tree_node);
    let mut memdesc: *mut kgsl_memdesc = (((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc);
    if (!(((((*(memdesc)).flags) & ((17179869184 as u64)))) != 0)) {
        return;
    }
    if (!((mutex_trylock((((&raw mut (*(memdesc)).ranges_lock)) as *mut mutex))) != 0)) {
        return;
    }
    next = interval_tree_iter_first((((&raw mut (*(memdesc)).ranges)) as *mut rb_root_cached), (0 as u64), (!((0 as u64))));
    '__kf_loop_1: while !(next).is_null() {
        let mut range: *mut kgsl_memdesc_bind_range = bind_to_range(next);
        seq_printf(s, ((b"%5d %5d 0x%16.16lx-0x%16.16lx\n\0".as_ptr()) as *const u8), (*(entry)).id, (*((*(range)).entry)).id, ((*(range)).range).start, ((*(range)).range).last);
        next = interval_tree_iter_next(next, (0 as u64), (!((0 as u64))));
    }
    mutex_unlock((((&raw mut (*(memdesc)).ranges_lock)) as *mut mutex));
}

// source line 95
unsafe extern "C" fn kgsl_memdesc_remove_range(mut target: *mut kgsl_mem_entry, mut start: u64, mut last: u64, mut entry: *mut kgsl_mem_entry) {
    let mut node: *mut interval_tree_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut interval_tree_node);
    let mut next: *mut interval_tree_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut interval_tree_node);
    let mut range: *mut kgsl_memdesc_bind_range = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memdesc_bind_range);
    let mut memdesc: *mut kgsl_memdesc = (((&raw mut (*(target)).memdesc)) as *mut kgsl_memdesc);
    mutex_lock((((&raw mut (*(memdesc)).ranges_lock)) as *mut mutex));
    next = interval_tree_iter_first((((&raw mut (*(memdesc)).ranges)) as *mut rb_root_cached), start, last);
    '__kf_loop_1: while !(next).is_null() {
        node = next;
        range = bind_to_range(node);
        next = interval_tree_iter_next(node, start, last);
        if (((!(!(entry).is_null()))) || ((((*((*(range)).entry)).id) == ((*(entry)).id)))) {
            if (kgsl_mmu_unmap_range((*(memdesc)).pagetable, memdesc, ((*(range)).range).start, bind_range_len(range))) != 0 {
                continue '__kf_loop_1;
            }
            interval_tree_remove(node, (((&raw mut (*(memdesc)).ranges)) as *mut rb_root_cached));
            trace_kgsl_mem_remove_bind_range(target, ((*(range)).range).start, (*(range)).entry, bind_range_len(range));
            if (!(((((*(memdesc)).flags) & ((34359738368 as u64)))) != 0)) {
                kgsl_mmu_map_zero_page_to_range((*(memdesc)).pagetable, memdesc, ((*(range)).range).start, bind_range_len(range));
            }
            bind_range_destroy(range);
        }
    }
    mutex_unlock((((&raw mut (*(memdesc)).ranges_lock)) as *mut mutex));
}

// source line 135
unsafe extern "C" fn kgsl_memdesc_add_range(mut target: *mut kgsl_mem_entry, mut start: u64, mut last: u64, mut entry: *mut kgsl_mem_entry, mut offset: u64) -> i32 {
    let mut node: *mut interval_tree_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut interval_tree_node);
    let mut next: *mut interval_tree_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut interval_tree_node);
    let mut memdesc: *mut kgsl_memdesc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memdesc);
    let mut range: *mut kgsl_memdesc_bind_range = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memdesc_bind_range);
    let mut ret: i32 = 0 as i32;
    let mut cur: *mut kgsl_memdesc_bind_range = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memdesc_bind_range);
    let mut temp: *mut kgsl_memdesc_bind_range = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memdesc_bind_range);
    let mut __UNIQUE_ID_x__711: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__712: u64 = 0 as u64;
    '__lbl_error: {
        memdesc = (((&raw mut (*(target)).memdesc)) as *mut kgsl_memdesc);
        range = bind_range_create(start, last, entry);
        ret = (0 as i32);
        if __kforge_is_err(((range) as *const core::ffi::c_void)) {
            return ((__kforge_ptr_err(((range) as *const core::ffi::c_void))) as i32);
        }
        mutex_lock((((&raw mut (*(memdesc)).ranges_lock)) as *mut mutex));
        if (!(((((*(memdesc)).flags) & ((34359738368 as u64)))) != 0)) {
            ret = kgsl_mmu_unmap_range((*(memdesc)).pagetable, memdesc, start, ((((last).wrapping_sub(start))).wrapping_add((((1 as i32)) as u64))));
            if (ret) != 0 {
                break '__lbl_error;
            }
        }
        next = interval_tree_iter_first((((&raw mut (*(memdesc)).ranges)) as *mut rb_root_cached), start, last);
        '__kf_loop_1: while !(next).is_null() {
            node = next;
            cur = bind_to_range(node);
            next = interval_tree_iter_next(node, start, last);
            trace_kgsl_mem_remove_bind_range(target, ((*(cur)).range).start, (*(cur)).entry, bind_range_len(cur));
            interval_tree_remove(node, (((&raw mut (*(memdesc)).ranges)) as *mut rb_root_cached));
            if ((start) <= (((*(cur)).range).start)) {
                if ((last) >= (((*(cur)).range).last)) {
                    if ((((*(memdesc)).flags) & ((34359738368 as u64)))) != 0 {
                        ret = kgsl_mmu_unmap_range((*(memdesc)).pagetable, memdesc, ((*(cur)).range).start, ((((((*(cur)).range).last).wrapping_sub(((*(cur)).range).start))).wrapping_add((((1 as i32)) as u64))));
                        if (ret) != 0 {
                            interval_tree_insert(node, (((&raw mut (*(memdesc)).ranges)) as *mut rb_root_cached));
                            break '__lbl_error;
                        }
                    }
                    bind_range_destroy(cur);
                    continue '__kf_loop_1;
                }
                if ((((*(memdesc)).flags) & ((34359738368 as u64)))) != 0 {
                    ret = kgsl_mmu_unmap_range((*(memdesc)).pagetable, memdesc, ((*(cur)).range).start, ((((last).wrapping_sub(((*(cur)).range).start))).wrapping_add((((1 as i32)) as u64))));
                    if (ret) != 0 {
                        interval_tree_insert(node, (((&raw mut (*(memdesc)).ranges)) as *mut rb_root_cached));
                        break '__lbl_error;
                    }
                }
                ((*(cur)).range).start = ((last).wrapping_add((((1 as i32)) as u64)));
                interval_tree_insert(node, (((&raw mut (*(memdesc)).ranges)) as *mut rb_root_cached));
                trace_kgsl_mem_add_bind_range(target, ((*(cur)).range).start, (*(cur)).entry, bind_range_len(cur));
            } else {
                if ((last) < (((*(cur)).range).last)) {
                    temp = bind_range_create(((last).wrapping_add((((1 as i32)) as u64))), ((*(cur)).range).last, (*(cur)).entry);
                    {
                        if core::hint::unlikely(__kforge_is_err(((temp) as *const core::ffi::c_void))) {
                            __kabi_asm_msm_kgsl_kgsl_vbo_64();
                            {
                                {
                                }
                                core::hint::unreachable_unchecked();
                            }
                        }
                    }
                    interval_tree_insert((((&raw mut (*(temp)).range)) as *mut interval_tree_node), (((&raw mut (*(memdesc)).ranges)) as *mut rb_root_cached));
                    trace_kgsl_mem_add_bind_range(target, ((*(temp)).range).start, (*(temp)).entry, bind_range_len(temp));
                }
                if ((((*(memdesc)).flags) & ((34359738368 as u64)))) != 0 {
                    ret = kgsl_mmu_unmap_range((*(memdesc)).pagetable, memdesc, start, (((({ let mut __UNIQUE_ID_x__711: u64 = ((*(cur)).range).last;
let mut __UNIQUE_ID_y__712: u64 = last;
(if ((__UNIQUE_ID_x__711) < (__UNIQUE_ID_y__712)) { __UNIQUE_ID_x__711 } else { __UNIQUE_ID_y__712 }) }).wrapping_sub(start))).wrapping_add((((1 as i32)) as u64))));
                    if (ret) != 0 {
                        interval_tree_insert(node, (((&raw mut (*(memdesc)).ranges)) as *mut rb_root_cached));
                        break '__lbl_error;
                    }
                }
                ((*(cur)).range).last = ((start).wrapping_sub((((1 as i32)) as u64)));
                interval_tree_insert(node, (((&raw mut (*(memdesc)).ranges)) as *mut rb_root_cached));
                trace_kgsl_mem_add_bind_range(target, ((*(cur)).range).start, (*(cur)).entry, bind_range_len(cur));
            }
        }
        ret = kgsl_mmu_map_child((*(memdesc)).pagetable, memdesc, start, (((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc), offset, ((((last).wrapping_sub(start))).wrapping_add((((1 as i32)) as u64))));
        if (ret) != 0 {
            break '__lbl_error;
        }
        interval_tree_insert((((&raw mut (*(range)).range)) as *mut interval_tree_node), (((&raw mut (*(memdesc)).ranges)) as *mut rb_root_cached));
        trace_kgsl_mem_add_bind_range(target, ((*(range)).range).start, (*(range)).entry, bind_range_len(range));
        mutex_unlock((((&raw mut (*(memdesc)).ranges_lock)) as *mut mutex));
        return ret;
    } // label: error
    bind_range_destroy(range);
    mutex_unlock((((&raw mut (*(memdesc)).ranges_lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 270
unsafe extern "C" fn kgsl_sharedmem_vbo_put_gpuaddr(mut memdesc: *mut kgsl_memdesc) {
    let mut node: *mut interval_tree_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut interval_tree_node);
    let mut next: *mut interval_tree_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut interval_tree_node);
    let mut range: *mut kgsl_memdesc_bind_range = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memdesc_bind_range);
    let mut ret: i32 = (0 as i32);
    let mut unmap_fail: bool = false;
    if (!(((((*(memdesc)).flags) & ((34359738368 as u64)))) != 0)) {
        ret = kgsl_mmu_unmap_range((*(memdesc)).pagetable, memdesc, (0 as u64), (*(memdesc)).size);
    }
    unmap_fail = (ret) != 0;
    next = interval_tree_iter_first((((&raw mut (*(memdesc)).ranges)) as *mut rb_root_cached), (0 as u64), (!((0 as u64))));
    '__kf_loop_1: while !(next).is_null() {
        node = next;
        range = bind_to_range(node);
        next = interval_tree_iter_next(node, (0 as u64), (!((0 as u64))));
        interval_tree_remove(node, (((&raw mut (*(memdesc)).ranges)) as *mut rb_root_cached));
        if ((((*(memdesc)).flags) & ((34359738368 as u64)))) != 0 {
            ret = kgsl_mmu_unmap_range((*(memdesc)).pagetable, memdesc, ((*(range)).range).start, ((((((*(range)).range).last).wrapping_sub(((*(range)).range).start))).wrapping_add((((1 as i32)) as u64))));
        }
        if (!((ret) != 0)) {
            bind_range_destroy(range);
        } else {
            kfree(((range) as *const core::ffi::c_void));
        }
        unmap_fail = (((((unmap_fail) as i32)) != 0) || ((ret) != 0));
    }
    if unmap_fail {
        return;
    }
    kgsl_mmu_put_gpuaddr((*(memdesc)).pagetable, memdesc);
    (*(memdesc)).gpuaddr = (0 as u64);
    (*(memdesc)).pagetable = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pagetable);
}

// source line 331
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_sharedmem_allocate_vbo(mut device: *mut kgsl_device, mut memdesc: *mut kgsl_memdesc, mut size: u64, mut flags: u64) -> i32 {
    size = ((((size).wrapping_add((4095 as u64)))) & ((!((4095 as u64)))));
    if ({ let mut __ret_warn_on: i32 = (((!((!((!(kgsl_mmu_has_feature(device, (((7 as i32)) as u32))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_vbo_65();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return ((95 as i32)).wrapping_neg();
    }
    kgsl_memdesc_init(device, memdesc, flags);
    atomic_set((((&raw mut (*(memdesc)).r#priv)) as *mut atomic_t), (0 as i32));
    (*(memdesc)).ops = (((((&raw mut (kgsl_vbo_ops))) as *mut kgsl_memdesc_ops)) as *const kgsl_memdesc_ops);
    (*(memdesc)).size = size;
    (*(memdesc)).ranges = { let mut __init: rb_root_cached = core::mem::zeroed();
__init.rb_root.rb_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rb_node);
__init.rb_leftmost = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rb_node);
__init };
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(memdesc)).ranges_lock)) as *mut mutex), ((b"&memdesc->ranges_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    return (0 as i32);
}

// source line 354
unsafe extern "C" fn kgsl_memdesc_check_range(mut memdesc: *mut kgsl_memdesc, mut offset: u64, mut length: u64) -> bool {
    return ((((((offset) < ((*(memdesc)).size))) && (((((offset).wrapping_add(length))) > (offset))))) && (((((offset).wrapping_add(length))) <= ((*(memdesc)).size))));
}

// source line 362
unsafe extern "C" fn kgsl_sharedmem_free_bind_op(mut op: *mut kgsl_sharedmem_bind_op) {
    let mut i: i32 = 0 as i32;
    if IS_ERR_OR_NULL(((op) as *const core::ffi::c_void)) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(op)).nr_ops))) { break '__kf_loop_1; }
            if !(((*((*(op)).ops).wrapping_offset((i) as isize))).entry).is_null() {
                atomic_dec((((&raw mut (*(((*((*(op)).ops).wrapping_offset((i) as isize))).entry)).vbo_count)) as *mut atomic_t));
            }
            kgsl_mem_entry_put_deferred(((*((*(op)).ops).wrapping_offset((i) as isize))).entry);
        }
    }
    kgsl_mem_entry_put_deferred((*(op)).target);
    kvfree((((*(op)).ops) as *const core::ffi::c_void));
    kfree(((op) as *const core::ffi::c_void));
}

// source line 386
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_sharedmem_create_bind_op(mut private: *mut kgsl_process_private, mut target_id: u32, mut ranges: *mut core::ffi::c_void, mut ranges_nents: u32, mut ranges_size: u64) -> *mut kgsl_sharedmem_bind_op {
    let mut op: *mut kgsl_sharedmem_bind_op = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_sharedmem_bind_op);
    let mut target: *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut range: kgsl_gpumem_bind_range = core::mem::zeroed::<kgsl_gpumem_bind_range>();
    let mut entry: *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    let mut size: u32 = 0 as u32;
    let mut __UNIQUE_ID_x__713: u32 = 0 as u32;
    let mut __UNIQUE_ID_y__714: u32 = 0 as u32;
    '__lbl_err: {
        if (!((ranges_nents) != 0)) {
            return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_sharedmem_bind_op);
        }
        target = kgsl_sharedmem_find_id(private, target_id);
        if (!(!(target).is_null())) {
            return ((__kforge_err_ptr((((((2 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_sharedmem_bind_op);
        }
        if (!((((((*(target)).memdesc).flags) & ((17179869184 as u64)))) != 0)) {
            kgsl_mem_entry_put(target);
            return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_sharedmem_bind_op);
        }
        op = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((112u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((112u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut kgsl_sharedmem_bind_op);
        if (!(!(op).is_null())) {
            kgsl_mem_entry_put(target);
            return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_sharedmem_bind_op);
        }
        (*(op)).ops = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kvmalloc_array_node_noprof(((ranges_nents) as u64), (32u64), (77248 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kvmalloc_array_node_noprof(((ranges_nents) as u64), (32u64), (77248 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut kgsl_sharedmem_bind_op_range);
        if (!(!((*(op)).ops).is_null())) {
            kfree(((op) as *const core::ffi::c_void));
            kgsl_mem_entry_put(target);
            return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_sharedmem_bind_op);
        }
        (*(op)).nr_ops = ((ranges_nents) as i32);
        (*(op)).target = target;
        atomic_inc((((&raw mut (*(private)).cmd_count)) as *mut atomic_t));
        ret = kgsl_reclaim_to_pinned_state(private);
        if (ret) != 0 {
            break '__lbl_err;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (ranges_nents))) { break '__kf_loop_1; }
                size = { let mut __UNIQUE_ID_x__713: u32 = (((32u64)) as u32);
let mut __UNIQUE_ID_y__714: u32 = ((ranges_size) as u32);
(if ((__UNIQUE_ID_x__713) < (__UNIQUE_ID_y__714)) { __UNIQUE_ID_x__713 } else { __UNIQUE_ID_y__714 }) };
                ret = ((22 as i32)).wrapping_neg();
                if (copy_from_user((((((&raw mut (range))) as *mut kgsl_gpumem_bind_range)) as *mut core::ffi::c_void), ((ranges) as *const core::ffi::c_void), ((size) as u64))) != 0 {
                    ret = ((14 as i32)).wrapping_neg();
                    break '__lbl_err;
                }
                if (!((((((range).target_offset) & ((4095 as u64)))) == ((0 as u64))))) {
                    break '__lbl_err;
                }
                if (((!(((range).length) != 0))) || ((!((((((range).length) & ((4095 as u64)))) == ((0 as u64))))))) {
                    break '__lbl_err;
                }
                if (!(kgsl_memdesc_check_range((((&raw mut (*(target)).memdesc)) as *mut kgsl_memdesc), (range).target_offset, (range).length))) {
                    break '__lbl_err;
                }
                if (((((range).child_id) == ((0 as u32)))) && ((((range).op) == ((((2 as i32)) as u32))))) {
                    ((*((*(op)).ops).wrapping_offset((i) as isize))).entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
                    ((*((*(op)).ops).wrapping_offset((i) as isize))).start = (range).target_offset;
                    ((*((*(op)).ops).wrapping_offset((i) as isize))).last = (((((range).target_offset).wrapping_add((range).length))).wrapping_sub((((1 as i32)) as u64)));
                    ((*((*(op)).ops).wrapping_offset((i) as isize))).child_offset = (0 as u32);
                    ((*((*(op)).ops).wrapping_offset((i) as isize))).op = (range).op;
                    { let __old = ranges; let __nv = (((__old) as *mut u8).wrapping_offset((ranges_size) as isize) as *mut core::ffi::c_void); ranges = __nv; __nv };
                    continue '__kf_loop_1;
                }
                ((*((*(op)).ops).wrapping_offset((i) as isize))).entry = kgsl_sharedmem_find_id(private, (range).child_id);
                entry = ((*((*(op)).ops).wrapping_offset((i) as isize))).entry;
                if (!(!(entry).is_null())) {
                    ret = ((2 as i32)).wrapping_neg();
                    break '__lbl_err;
                }
                atomic_inc((((&raw mut (*(entry)).vbo_count)) as *mut atomic_t));
                if (((((*(entry)).memdesc).flags) & ((17179869184 as u64)))) != 0 {
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_err;
                }
                if ((((((*(target)).memdesc).flags) & ((8 as u64)))) != (((((*(entry)).memdesc).flags) & ((8 as u64))))) {
                    ret = ((1 as i32)).wrapping_neg();
                    break '__lbl_err;
                }
                if (((((range).op) != ((((1 as i32)) as u32)))) && ((((range).op) != ((((2 as i32)) as u32))))) {
                    break '__lbl_err;
                }
                if (((range).op) == ((((1 as i32)) as u32))) {
                    if (!((((((range).child_offset) & ((4095 as u64)))) == ((0 as u64))))) {
                        break '__lbl_err;
                    }
                    if (!(kgsl_memdesc_check_range((((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc), (range).child_offset, (range).length))) {
                        break '__lbl_err;
                    }
                } else {
                    if ((range).child_offset) != 0 {
                        break '__lbl_err;
                    }
                }
                ((*((*(op)).ops).wrapping_offset((i) as isize))).entry = entry;
                ((*((*(op)).ops).wrapping_offset((i) as isize))).start = (range).target_offset;
                ((*((*(op)).ops).wrapping_offset((i) as isize))).last = (((((range).target_offset).wrapping_add((range).length))).wrapping_sub((((1 as i32)) as u64)));
                ((*((*(op)).ops).wrapping_offset((i) as isize))).child_offset = (((range).child_offset) as u32);
                ((*((*(op)).ops).wrapping_offset((i) as isize))).op = (range).op;
                { let __old = ranges; let __nv = (((__old) as *mut u8).wrapping_offset((ranges_size) as isize) as *mut core::ffi::c_void); ranges = __nv; __nv };
            }
        }
        atomic_dec((((&raw mut (*(private)).cmd_count)) as *mut atomic_t));
        init_completion((((&raw mut (*(op)).comp)) as *mut completion));
        kref_init((((&raw mut (*(op)).r#ref)) as *mut kref));
        return op;
    } // label: err
    atomic_dec((((&raw mut (*(private)).cmd_count)) as *mut atomic_t));
    kgsl_sharedmem_free_bind_op(op);
    return ((__kforge_err_ptr((((ret) as i64)) as i64)) as *mut kgsl_sharedmem_bind_op);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_sharedmem_bind_op)
}

// source line 548
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_sharedmem_bind_range_destroy(mut kref: *mut kref) {
    let mut op: *mut kgsl_sharedmem_bind_op = { {
}
(((((((kref) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((104 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_sharedmem_bind_op) };
    kgsl_sharedmem_free_bind_op(op);
}

// source line 556
unsafe extern "C" fn kgsl_sharedmem_bind_worker(mut work: *mut work_struct) {
    let mut op: *mut kgsl_sharedmem_bind_op = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_sharedmem_bind_op) };
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(op)).nr_ops))) { break '__kf_loop_1; }
            if ((((*((*(op)).ops).wrapping_offset((i) as isize))).op) == ((((1 as i32)) as u32))) {
                spin_lock((((&raw mut (*((*(((*((*(op)).ops).wrapping_offset((i) as isize))).entry)).r#priv)).mem_lock)) as *mut spinlock));
                if ((*(((*((*(op)).ops).wrapping_offset((i) as isize))).entry)).pending_free) != 0 {
                    spin_unlock((((&raw mut (*((*(((*((*(op)).ops).wrapping_offset((i) as isize))).entry)).r#priv)).mem_lock)) as *mut spinlock));
                    continue '__kf_loop_1;
                }
                spin_unlock((((&raw mut (*((*(((*((*(op)).ops).wrapping_offset((i) as isize))).entry)).r#priv)).mem_lock)) as *mut spinlock));
                kgsl_memdesc_add_range((*(op)).target, ((*((*(op)).ops).wrapping_offset((i) as isize))).start, ((*((*(op)).ops).wrapping_offset((i) as isize))).last, ((*((*(op)).ops).wrapping_offset((i) as isize))).entry, ((((*((*(op)).ops).wrapping_offset((i) as isize))).child_offset) as u64));
            } else {
                kgsl_memdesc_remove_range((*(op)).target, ((*((*(op)).ops).wrapping_offset((i) as isize))).start, ((*((*(op)).ops).wrapping_offset((i) as isize))).last, ((*((*(op)).ops).wrapping_offset((i) as isize))).entry);
            }
        }
    }
    complete_all((((&raw mut (*(op)).comp)) as *mut completion));
    if ((*(op)).callback).is_some() {
        (((*(op)).callback).unwrap_unchecked())(op);
    }
    kgsl_sharedmem_put_bind_op(op);
}

// source line 593
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_sharedmem_bind_ranges(mut op: *mut kgsl_sharedmem_bind_op) {
    kref_get((((&raw mut (*(op)).r#ref)) as *mut kref));
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(op)).work)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(op)).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(op)).work)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(op)).work)) as *mut work_struct))).func = Some(kgsl_sharedmem_bind_worker);
        }
    }
    schedule_work((((&raw mut (*(op)).work)) as *mut work_struct));
}

// source line 609
unsafe extern "C" fn bind_fence_get_driver_name(mut fence: *mut dma_fence) -> *const u8 {
    return ((b"kgsl_sharedmem_bind\0".as_ptr()) as *const u8);
}

// source line 614
unsafe extern "C" fn bind_fence_get_timeline_name(mut fence: *mut dma_fence) -> *const u8 {
    return ((b"(unbound)\0".as_ptr()) as *const u8);
}

// source line 619
unsafe extern "C" fn bind_fence_release(mut fence: *mut dma_fence) {
    let mut bind_fence: *mut kgsl_sharedmem_bind_fence = { {
}
(((((((fence) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_sharedmem_bind_fence) };
    kgsl_sharedmem_put_bind_op((*(bind_fence)).op);
    kfree(((bind_fence) as *const core::ffi::c_void));
}

// source line 629
unsafe extern "C" fn kgsl_sharedmem_bind_fence_callback(mut op: *mut kgsl_sharedmem_bind_op) {
    let mut bind_fence: *mut kgsl_sharedmem_bind_fence = (((*(op)).data) as *mut kgsl_sharedmem_bind_fence);
    dma_fence_signal((((&raw mut (*(bind_fence)).base)) as *mut dma_fence));
    dma_fence_put((((&raw mut (*(bind_fence)).base)) as *mut dma_fence));
}

// source line 644
unsafe extern "C" fn kgsl_sharedmem_bind_fence(mut op: *mut kgsl_sharedmem_bind_op) -> *mut kgsl_sharedmem_bind_fence {
    let mut fence: *mut kgsl_sharedmem_bind_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_sharedmem_bind_fence);
    let mut sync_file: *mut sync_file = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_file);
    let mut fd: i32 = 0 as i32;
    fence = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((80u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((80u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut kgsl_sharedmem_bind_fence);
    if (!(!(fence).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_sharedmem_bind_fence);
    }
    {
        spinlock_check((((&raw mut (*(fence)).lock)) as *mut spinlock));
        (*((((&raw mut (*(fence)).lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    dma_fence_init((((&raw mut (*(fence)).base)) as *mut dma_fence), (((&raw const (kgsl_sharedmem_bind_fence_ops))) as *const dma_fence_ops), (((&raw mut (*(fence)).lock)) as *mut spinlock), dma_fence_context_alloc((((1 as i32)) as u32)), (0 as u64));
    fd = get_unused_fd_flags((((524288 as i32)) as u32));
    if ((fd) < ((0 as i32))) {
        kfree(((fence) as *const core::ffi::c_void));
        return ((__kforge_err_ptr((((fd) as i64)) as i64)) as *mut kgsl_sharedmem_bind_fence);
    }
    sync_file = sync_file_create((((&raw mut (*(fence)).base)) as *mut dma_fence));
    if (!(!(sync_file).is_null())) {
        put_unused_fd(((fd) as u32));
        kfree(((fence) as *const core::ffi::c_void));
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_sharedmem_bind_fence);
    }
    fd_install(((fd) as u32), (*(sync_file)).file);
    (*(fence)).fd = fd;
    (*(fence)).op = op;
    return fence;
}

// source line 680
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_ioctl_gpumem_bind_ranges(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut data: *mut core::ffi::c_void) -> i64 {
    let mut private: *mut kgsl_process_private = (*(dev_priv)).process_priv;
    let mut param: *mut kgsl_gpumem_bind_ranges = ((data) as *mut kgsl_gpumem_bind_ranges);
    let mut op: *mut kgsl_sharedmem_bind_op = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_sharedmem_bind_op);
    let mut ret: i32 = 0 as i32;
    if (!(((*(param)).ranges_size) != 0)) {
        (*(param)).ranges_size = (((32u64)) as u32);
        return (0 as i64);
    }
    if ((((((((*(param)).flags) as u64)) & ((2 as u64)))) != 0) && ((!(((((((*(param)).flags) as u64)) & ((1 as u64)))) != 0)))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    op = kgsl_sharedmem_create_bind_op(private, (*(param)).id, { (1 as i32);
(((*(param)).ranges) as *mut core::ffi::c_void) }, (*(param)).ranges_nents, (((*(param)).ranges_size) as u64));
    if __kforge_is_err(((op) as *const core::ffi::c_void)) {
        return __kforge_ptr_err(((op) as *const core::ffi::c_void));
    }
    if ((((((*(param)).flags) as u64)) & ((1 as u64)))) != 0 {
        let mut fence: *mut kgsl_sharedmem_bind_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_sharedmem_bind_fence);
        if ((((((*(param)).flags) as u64)) & ((2 as u64)))) != 0 {
            fence = kgsl_sharedmem_bind_fence(op);
            if __kforge_is_err(((fence) as *const core::ffi::c_void)) {
                kgsl_sharedmem_put_bind_op(op);
                return __kforge_ptr_err(((fence) as *const core::ffi::c_void));
            }
            (*(op)).data = ((fence) as *mut core::ffi::c_void);
            (*(op)).callback = Some(kgsl_sharedmem_bind_fence_callback);
            (*(param)).fence_id = (*(fence)).fd;
        }
        kgsl_sharedmem_bind_ranges(op);
        if (!(((((((*(param)).flags) as u64)) & ((2 as u64)))) != 0)) {
            kgsl_sharedmem_put_bind_op(op);
        }
        return (0 as i64);
    }
    kgsl_sharedmem_bind_ranges(op);
    ret = wait_for_completion_interruptible((((&raw mut (*(op)).comp)) as *mut completion));
    kgsl_sharedmem_put_bind_op(op);
    return ((ret) as i64);
}

