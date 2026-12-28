// ===========================================================================
// LAYER 1: Module Core Logic — cam_context_utils
// Source: qcom/opensource/camera-kernel/drivers/cam_core/cam_context_utils.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_camera_c0_t15_trace_cam_buf_done"]
    fn trace_cam_buf_done(ctx_type: *const u8, ctx: *mut cam_context, req: *mut cam_ctx_request);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut cam_debug_ctx_req_list: u32 = 0 as u32;
    pub static __param_str_cam_debug_ctx_req_list: [u8; 23] = [99u8, 97u8, 109u8, 95u8, 100u8, 101u8, 98u8, 117u8, 103u8, 95u8, 99u8, 116u8, 120u8, 95u8, 114u8, 101u8, 113u8, 95u8, 108u8, 105u8, 115u8, 116u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_cam_debug_ctx_req_list: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_cam_debug_ctx_req_list))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
__init.perm = (((420 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (((((&raw mut (cam_debug_ctx_req_list))) as *mut u32)) as *mut core::ffi::c_void);
__init } };
}
use __globals::cam_debug_ctx_req_list;
use __globals::__param_str_cam_debug_ctx_req_list;
use __globals::__param_cam_debug_ctx_req_list;

// source line 30
#[inline(always)]
unsafe extern "C" fn cam_context_validate_thread() -> i32 {
    if (((((preempt_count()) as u64)) & ((4278255360 as u64)))) != 0 {
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"Invalid execution context\n\0".as_ptr()) as *const u8));
    __kabi_asm_camera_c0_cam_context_utils_3();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 39
unsafe extern "C" fn cam_context_free_mem_hw_entries(mut ctx: *mut cam_context) {
    let mut i: i32 = 0 as i32;
    if !((*(ctx)).out_map_entries).is_null() {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(ctx)).req_size))) { break '__kf_loop_1; }
                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*((*(ctx)).out_map_entries).wrapping_offset((i) as isize))) as *const core::ffi::c_void)); } } else { { kvfree((((*((*(ctx)).out_map_entries).wrapping_offset((i) as isize))) as *const core::ffi::c_void)); } });
                (*((*(ctx)).out_map_entries).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_fence_map_entry);
                ((*((*(ctx)).req_list).wrapping_offset((i) as isize))).out_map_entries = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_fence_map_entry);
            }
        }
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(ctx)).out_map_entries) as *const core::ffi::c_void)); } } else { { kvfree((((*(ctx)).out_map_entries) as *const core::ffi::c_void)); } });
        (*(ctx)).out_map_entries = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut cam_hw_fence_map_entry);
    }
    if !((*(ctx)).in_map_entries).is_null() {
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(ctx)).req_size))) { break '__kf_loop_2; }
                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*((*(ctx)).in_map_entries).wrapping_offset((i) as isize))) as *const core::ffi::c_void)); } } else { { kvfree((((*((*(ctx)).in_map_entries).wrapping_offset((i) as isize))) as *const core::ffi::c_void)); } });
                (*((*(ctx)).in_map_entries).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_fence_map_entry);
                ((*((*(ctx)).req_list).wrapping_offset((i) as isize))).in_map_entries = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_fence_map_entry);
            }
        }
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(ctx)).in_map_entries) as *const core::ffi::c_void)); } } else { { kvfree((((*(ctx)).in_map_entries) as *const core::ffi::c_void)); } });
        (*(ctx)).in_map_entries = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut cam_hw_fence_map_entry);
    }
    if !((*(ctx)).hw_update_entry).is_null() {
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(ctx)).req_size))) { break '__kf_loop_3; }
                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*((*(ctx)).hw_update_entry).wrapping_offset((i) as isize))) as *const core::ffi::c_void)); } } else { { kvfree((((*((*(ctx)).hw_update_entry).wrapping_offset((i) as isize))) as *const core::ffi::c_void)); } });
                (*((*(ctx)).hw_update_entry).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_update_entry);
                ((*((*(ctx)).req_list).wrapping_offset((i) as isize))).hw_update_entries = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_update_entry);
            }
        }
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(ctx)).hw_update_entry) as *const core::ffi::c_void)); } } else { { kvfree((((*(ctx)).hw_update_entry) as *const core::ffi::c_void)); } });
        (*(ctx)).hw_update_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut cam_hw_update_entry);
    }
}

// source line 77
unsafe extern "C" fn cam_context_allocate_mem_hw_entries(mut ctx: *mut cam_context) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: u32 = 0 as u32;
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut temp_req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__7: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__8: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__9: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__10: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__11: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__12: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__13: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__14: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__15: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__16: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__17: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__18: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__19: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__20: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__21: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__22: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_free_mem: {
        rc = (0 as i32);
        { if core::hint::unlikely((((((debug_mdl) & ((524288 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (19 as i32), (4 as i32), ((b"cam_context_allocate_mem_hw_entries\0".as_ptr()) as *const u8), (91 as i32), ((b"%s[%d] num: max_hw %u in_map %u out_map %u req %u\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, (*(ctx)).max_hw_update_entries, (*(ctx)).max_in_map_entries, (*(ctx)).max_out_map_entries, (*(ctx)).req_size);
 };
}
 };
        (*(ctx)).hw_update_entry = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((((((*(ctx)).req_size) as u64)).wrapping_mul((8u64))), (3264 as u32), ((b"cam_context_allocate_mem_hw_entries\0".as_ptr()) as *const u8), (94 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((((((*(ctx)).req_size) as u64)).wrapping_mul((8u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((((((*(ctx)).req_size) as u64)).wrapping_mul((8u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } }) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kvmalloc_array_node_noprof((((*(ctx)).req_size) as u64), (8u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kvmalloc_array_node_noprof((((*(ctx)).req_size) as u64), (8u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } } })) as *mut *mut cam_hw_update_entry);
        if (!(!((*(ctx)).hw_update_entry).is_null())) {
            { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_allocate_mem_hw_entries\0".as_ptr()) as *const u8), (98 as i32), ((b"%s[%d] no memory for hw_update_entry\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id);
 };
            return ((12 as i32)).wrapping_neg();
        }
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(ctx)).req_size))) { break '__kf_loop_1; }
                (*((*(ctx)).hw_update_entry).wrapping_offset((i) as isize)) = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((((((*(ctx)).max_hw_update_entries) as u64)).wrapping_mul((32u64))), (3264 as u32), ((b"cam_context_allocate_mem_hw_entries\0".as_ptr()) as *const u8), (104 as i32)) } else { { { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = __kvmalloc_node_noprof((((((*(ctx)).max_hw_update_entries) as u64)).wrapping_mul((32u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__3 = __kvmalloc_node_noprof((((((*(ctx)).max_hw_update_entries) as u64)).wrapping_mul((32u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__3 } } }) } else { { { let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__5 = _kvmalloc_array_node_noprof((((*(ctx)).max_hw_update_entries) as u64), (32u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__5 = _kvmalloc_array_node_noprof((((*(ctx)).max_hw_update_entries) as u64), (32u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__5 } } })) as *mut cam_hw_update_entry);
                if (!(!((*((*(ctx)).hw_update_entry).wrapping_offset((i) as isize))).is_null())) {
                    { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_allocate_mem_hw_entries\0".as_ptr()) as *const u8), (108 as i32), ((b"%s[%d] no memory for hw_update_entry: %u\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, i);
 };
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_free_mem;
                }
            }
        }
        (*(ctx)).in_map_entries = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((((((*(ctx)).req_size) as u64)).wrapping_mul((8u64))), (3264 as u32), ((b"cam_context_allocate_mem_hw_entries\0".as_ptr()) as *const u8), (116 as i32)) } else { { { let mut _res__7: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__8: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__7 = __kvmalloc_node_noprof((((((*(ctx)).req_size) as u64)).wrapping_mul((8u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__7 = __kvmalloc_node_noprof((((((*(ctx)).req_size) as u64)).wrapping_mul((8u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__7 } } }) } else { { { let mut _res__9: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__10: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__9 = _kvmalloc_array_node_noprof((((*(ctx)).req_size) as u64), (8u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__9 = _kvmalloc_array_node_noprof((((*(ctx)).req_size) as u64), (8u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__9 } } })) as *mut *mut cam_hw_fence_map_entry);
        if (!(!((*(ctx)).in_map_entries).is_null())) {
            { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_allocate_mem_hw_entries\0".as_ptr()) as *const u8), (120 as i32), ((b"%s[%d] no memory for in_map_entries\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id);
 };
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_free_mem;
        }
        {
            i = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(ctx)).req_size))) { break '__kf_loop_2; }
                (*((*(ctx)).in_map_entries).wrapping_offset((i) as isize)) = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((((((*(ctx)).max_in_map_entries) as u64)).wrapping_mul((48u64))), (3264 as u32), ((b"cam_context_allocate_mem_hw_entries\0".as_ptr()) as *const u8), (127 as i32)) } else { { { let mut _res__11: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__12: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__11 = __kvmalloc_node_noprof((((((*(ctx)).max_in_map_entries) as u64)).wrapping_mul((48u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__11 = __kvmalloc_node_noprof((((((*(ctx)).max_in_map_entries) as u64)).wrapping_mul((48u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__11 } } }) } else { { { let mut _res__13: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__14: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__13 = _kvmalloc_array_node_noprof((((*(ctx)).max_in_map_entries) as u64), (48u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__13 = _kvmalloc_array_node_noprof((((*(ctx)).max_in_map_entries) as u64), (48u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__13 } } })) as *mut cam_hw_fence_map_entry);
                if (!(!((*((*(ctx)).in_map_entries).wrapping_offset((i) as isize))).is_null())) {
                    { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_allocate_mem_hw_entries\0".as_ptr()) as *const u8), (131 as i32), ((b"%s[%d] no memory for in_map_entries: %u\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, i);
 };
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_free_mem;
                }
            }
        }
        (*(ctx)).out_map_entries = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((((((*(ctx)).req_size) as u64)).wrapping_mul((8u64))), (3264 as u32), ((b"cam_context_allocate_mem_hw_entries\0".as_ptr()) as *const u8), (139 as i32)) } else { { { let mut _res__15: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__16: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__15 = __kvmalloc_node_noprof((((((*(ctx)).req_size) as u64)).wrapping_mul((8u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__15 = __kvmalloc_node_noprof((((((*(ctx)).req_size) as u64)).wrapping_mul((8u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__15 } } }) } else { { { let mut _res__17: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__18: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__17 = _kvmalloc_array_node_noprof((((*(ctx)).req_size) as u64), (8u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__17 = _kvmalloc_array_node_noprof((((*(ctx)).req_size) as u64), (8u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__17 } } })) as *mut *mut cam_hw_fence_map_entry);
        if (!(!((*(ctx)).out_map_entries).is_null())) {
            { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_allocate_mem_hw_entries\0".as_ptr()) as *const u8), (143 as i32), ((b"%s[%d] no memory for out_map_entries\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id);
 };
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_free_mem;
        }
        {
            i = (0 as u32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(ctx)).req_size))) { break '__kf_loop_3; }
                (*((*(ctx)).out_map_entries).wrapping_offset((i) as isize)) = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((((((*(ctx)).max_out_map_entries) as u64)).wrapping_mul((48u64))), (3264 as u32), ((b"cam_context_allocate_mem_hw_entries\0".as_ptr()) as *const u8), (150 as i32)) } else { { { let mut _res__19: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__20: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__19 = __kvmalloc_node_noprof((((((*(ctx)).max_out_map_entries) as u64)).wrapping_mul((48u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__19 = __kvmalloc_node_noprof((((((*(ctx)).max_out_map_entries) as u64)).wrapping_mul((48u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__19 } } }) } else { { { let mut _res__21: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__22: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__21 = _kvmalloc_array_node_noprof((((*(ctx)).max_out_map_entries) as u64), (48u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__21 = _kvmalloc_array_node_noprof((((*(ctx)).max_out_map_entries) as u64), (48u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__21 } } })) as *mut cam_hw_fence_map_entry);
                if (!(!((*((*(ctx)).out_map_entries).wrapping_offset((i) as isize))).is_null())) {
                    { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_allocate_mem_hw_entries\0".as_ptr()) as *const u8), (154 as i32), ((b"%s[%d] no memory for out_map_entries: %u\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, i);
 };
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_free_mem;
                }
            }
        }
        {
            { { let __v: *mut cam_ctx_request = { {
}
((((((((*((((&raw mut (*(ctx)).free_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; temp_req = __v; __v } };
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { { let __v: *mut cam_ctx_request = temp_req; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(temp_req)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; temp_req = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(req)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ctx)).free_req_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_4; }
                (*(req)).hw_update_entries = (*((*(ctx)).hw_update_entry).wrapping_offset(((*(req)).index) as isize));
                (*(req)).in_map_entries = (*((*(ctx)).in_map_entries).wrapping_offset(((*(req)).index) as isize));
                (*(req)).out_map_entries = (*((*(ctx)).out_map_entries).wrapping_offset(((*(req)).index) as isize));
            }
        }
        return rc;
    } // label: free_mem
    cam_context_free_mem_hw_entries(ctx);
    return rc;
    0 as i32
}

// source line 173
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_context_buf_done_from_hw(mut ctx: *mut cam_context, mut done_event_data: *mut core::ffi::c_void, mut evt_id: u32) -> i32 {
    let mut j: i32 = 0 as i32;
    let mut result: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut done: *mut cam_hw_done_event_data = ((done_event_data) as *mut cam_hw_done_event_data);
    if (((!(!(ctx).is_null()))) || ((!(!(done).is_null())))) {
        { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_buf_done_from_hw\0".as_ptr()) as *const u8), (182 as i32), ((b"Invalid input params %pK %pK\0".as_ptr()) as *const u8), ctx, done);
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_context_validate_thread();
    if (rc) != 0 {
        return rc;
    }
    spin_lock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
    if (list_empty((((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0 {
        { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_buf_done_from_hw\0".as_ptr()) as *const u8), (193 as i32), ((b"[%s][%d] no active request\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id);
 };
        spin_unlock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
        return ((5 as i32)).wrapping_neg();
    }
    req = { {
}
((((((((*((((&raw mut (*(ctx)).active_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
    trace_cam_buf_done(((b"UTILS\0".as_ptr()) as *const u8), ctx, req);
    if (((*(done)).request_id) != ((*(req)).request_id)) {
        { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_buf_done_from_hw\0".as_ptr()) as *const u8), (206 as i32), ((b"[%s][%d] mismatch: done req[%lld], active req[%lld]\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, (*(done)).request_id, (*(req)).request_id);
 };
        spin_unlock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
        return ((5 as i32)).wrapping_neg();
    }
    if (!(((*(req)).num_out_map_entries) != 0)) {
        { if core::hint::unlikely((((((debug_mdl) & ((524288 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (19 as i32), (4 as i32), ((b"cam_context_buf_done_from_hw\0".as_ptr()) as *const u8), (213 as i32), ((b"[%s][%d] no output fence to signal\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id);
 };
}
 };
        list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
        cam_smmu_buffer_tracker_putref((((&raw mut (*(req)).buf_tracker)) as *mut list_head));
        if !((*(req)).packet).is_null() {
            cam_common_mem_free((*(req)).packet);
            (*(req)).packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        }
        (*(req)).ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
        list_add_tail((((&raw mut (*(req)).list)) as *mut list_head), (((&raw mut (*(ctx)).free_req_list)) as *mut list_head));
        spin_unlock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
        return ((5 as i32)).wrapping_neg();
    }
    list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
    spin_unlock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
    cam_smmu_buffer_tracker_putref((((&raw mut (*(req)).buf_tracker)) as *mut list_head));
    if ((evt_id) == ((0 as u32))) {
        result = (2 as i32);
    } else {
        if ((evt_id) == ((((2 as i32)) as u32))) {
            result = (4 as i32);
        } else {
            result = (3 as i32);
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"cam_context_buf_done_from_hw\0".as_ptr()) as *const u8), (244 as i32), ((b"[%s][ctx_id %d] : req[%llu] : Signaling %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, (*(req)).request_id, result);
 };
}
 };
    {
        j = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((j) as u32)) < ((*(req)).num_out_map_entries))) { break '__kf_loop_1; }
            if cam_presil_mode_enabled() {
                rc = cam_presil_retrieve_buffers_from_packet((((*(req)).packet) as *mut cam_packet), (*(ctx)).img_iommu_hdl, ((((*((*(req)).out_map_entries).wrapping_offset((j) as isize))).resource_handle) as i32));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_buf_done_from_hw\0".as_ptr()) as *const u8), (252 as i32), ((b"Failed to retrieve image buffers rc:%d\0".as_ptr()) as *const u8), rc);
 };
                    return rc;
                }
            }
            { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"cam_context_buf_done_from_hw\0".as_ptr()) as *const u8), (258 as i32), ((b"fence %d signal with %d\0".as_ptr()) as *const u8), ((*((*(req)).out_map_entries).wrapping_offset((j) as isize))).sync_id, result);
 };
}
 };
            cam_sync_signal(((*((*(req)).out_map_entries).wrapping_offset((j) as isize))).sync_id, ((result) as u32), (*(done)).evt_param);
            ((*((*(req)).out_map_entries).wrapping_offset((j) as isize))).sync_id = ((1 as i32)).wrapping_neg();
        }
    }
    if (((((cam_debug_ctx_req_list) as u64)) & ((*(ctx)).dev_id))) != 0 {
        { cam_print_log((3 as i32), (19 as i32), (3 as i32), ((b"cam_context_buf_done_from_hw\0".as_ptr()) as *const u8), (267 as i32), ((b"[%s][%d] : Moving req[%llu] from active_list to free_list\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, (*(req)).request_id);
 };
    }
    cam_cpas_notify_event((((((&raw mut (*(ctx)).ctx_id_string)) as *mut u8)) as *const u8), (((*(req)).request_id) as i32));
    if !((*(req)).packet).is_null() {
        cam_common_mem_free((*(req)).packet);
        (*(req)).packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    (*(req)).ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    spin_lock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
    list_add_tail((((&raw mut (*(req)).list)) as *mut list_head), (((&raw mut (*(ctx)).free_req_list)) as *mut list_head));
    spin_unlock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
    return (0 as i32);
}

// source line 288
unsafe extern "C" fn cam_context_apply_req_to_hw(mut req: *mut cam_ctx_request, mut apply: *mut cam_req_mgr_apply_request) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    let mut cfg: cam_hw_config_args = core::mem::zeroed::<cam_hw_config_args>();
    '__lbl_end: {
        rc = (0 as i32);
        ctx = (*(req)).ctx;
        if (!(!((*(ctx)).hw_mgr_intf).is_null())) {
            { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_apply_req_to_hw\0".as_ptr()) as *const u8), (297 as i32), ((b"[%s][%d] HW interface is not ready\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id);
 };
            rc = ((14 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        spin_lock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
        list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
        list_add_tail((((&raw mut (*(req)).list)) as *mut list_head), (((&raw mut (*(ctx)).active_req_list)) as *mut list_head));
        spin_unlock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
        if (((((cam_debug_ctx_req_list) as u64)) & ((*(ctx)).dev_id))) != 0 {
            { cam_print_log((3 as i32), (19 as i32), (3 as i32), ((b"cam_context_apply_req_to_hw\0".as_ptr()) as *const u8), (310 as i32), ((b"[%s][%d] : Moving req[%llu] from pending_list to active_list\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, (*(req)).request_id);
 };
        }
        (cfg).ctxt_to_hw_map = (*(ctx)).ctxt_to_hw_map;
        (cfg).request_id = (*(req)).request_id;
        (cfg).hw_update_entries = (*(req)).hw_update_entries;
        (cfg).num_hw_update_entries = (*(req)).num_hw_update_entries;
        (cfg).out_map_entries = (*(req)).out_map_entries;
        (cfg).num_out_map_entries = (*(req)).num_out_map_entries;
        (cfg).r#priv = (*(req)).req_priv;
        rc = (((*((*(ctx)).hw_mgr_intf)).hw_config).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (cfg))) as *mut cam_hw_config_args)) as *mut core::ffi::c_void));
        if (rc) != 0 {
            cam_smmu_buffer_tracker_putref((((&raw mut (*(req)).buf_tracker)) as *mut list_head));
            spin_lock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
            list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
            spin_unlock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
            if !((*(req)).packet).is_null() {
                cam_common_mem_free((*(req)).packet);
                (*(req)).packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            }
            spin_lock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
            list_add_tail((((&raw mut (*(req)).list)) as *mut list_head), (((&raw mut (*(ctx)).free_req_list)) as *mut list_head));
            spin_unlock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
            if (((((cam_debug_ctx_req_list) as u64)) & ((*(ctx)).dev_id))) != 0 {
                { cam_print_log((3 as i32), (19 as i32), (3 as i32), ((b"cam_context_apply_req_to_hw\0".as_ptr()) as *const u8), (340 as i32), ((b"[%s][%d] : Moving req[%llu] from active_list to free_list\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, (*(req)).request_id);
 };
            }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 347
unsafe extern "C" fn cam_context_sync_callback(mut sync_obj: i32, mut status: i32, mut data: *mut core::ffi::c_void) {
    let mut req: *mut cam_ctx_request = ((data) as *mut cam_ctx_request);
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    let mut flush_args: cam_context_utils_flush_args = core::mem::zeroed::<cam_context_utils_flush_args>();
    let mut flush_cmd: cam_flush_dev_cmd = core::mem::zeroed::<cam_flush_dev_cmd>();
    let mut apply: cam_req_mgr_apply_request = core::mem::zeroed::<cam_req_mgr_apply_request>();
    let mut rc: i32 = 0 as i32;
    if (!(!(req).is_null())) {
        { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_sync_callback\0".as_ptr()) as *const u8), (357 as i32), ((b"Invalid input param\0".as_ptr()) as *const u8));
 };
        return;
    }
    rc = cam_context_validate_thread();
    if (rc) != 0 {
        return;
    }
    ctx = (*(req)).ctx;
    if (!(!(ctx).is_null())) {
        { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_sync_callback\0".as_ptr()) as *const u8), (366 as i32), ((b"Invalid ctx for req %llu\0".as_ptr()) as *const u8), (*(req)).request_id);
 };
        return;
    }
    if ((((atomic_inc_return((((&raw mut (*(req)).num_in_acked)) as *mut atomic_t))) as u32)) == ((*(req)).num_in_map_entries)) {
        (apply).request_id = (*(req)).request_id;
        if ((((status) == ((3 as i32)))) || (((status) == ((4 as i32))))) {
            { if core::hint::unlikely((((((debug_mdl) & ((524288 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (19 as i32), (4 as i32), ((b"cam_context_sync_callback\0".as_ptr()) as *const u8), (383 as i32), ((b"fence error: %d on obj %d\0".as_ptr()) as *const u8), status, sync_obj);
 };
}
 };
            (flush_cmd).req_id = (((*(req)).request_id) as i64);
            (flush_args).cmd = (((&raw mut (flush_cmd))) as *mut cam_flush_dev_cmd);
            (flush_args).flush_active_req = ((0 as i32)) != 0;
            cam_context_flush_req_to_hw(ctx, (((&raw mut (flush_args))) as *mut cam_context_utils_flush_args));
        }
        mutex_lock((((&raw mut (*(ctx)).sync_mutex)) as *mut mutex));
        if (!(((*(req)).flushed) != 0)) {
            cam_context_apply_req_to_hw(req, (((&raw mut (apply))) as *mut cam_req_mgr_apply_request));
            mutex_unlock((((&raw mut (*(ctx)).sync_mutex)) as *mut mutex));
        } else {
            (*(req)).flushed = (0 as i32);
            (*(req)).ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
            mutex_unlock((((&raw mut (*(ctx)).sync_mutex)) as *mut mutex));
            spin_lock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
            list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
            spin_unlock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
            if !((*(req)).packet).is_null() {
                cam_common_mem_free((*(req)).packet);
                (*(req)).packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            }
            spin_lock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
            list_add_tail((((&raw mut (*(req)).list)) as *mut list_head), (((&raw mut (*(ctx)).free_req_list)) as *mut list_head));
            spin_unlock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
            if (((((cam_debug_ctx_req_list) as u64)) & ((*(ctx)).dev_id))) != 0 {
                { cam_print_log((3 as i32), (19 as i32), (3 as i32), ((b"cam_context_sync_callback\0".as_ptr()) as *const u8), (416 as i32), ((b"[%s][%d] : Moving req[%llu] from pending_list to free_list\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, (*(req)).request_id);
 };
            }
        }
    }
    cam_context_putref(ctx);
}

// source line 422
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_context_release_dev_to_hw(mut ctx: *mut cam_context, mut cmd: *mut cam_release_dev_cmd) -> i32 {
    let mut arg: cam_hw_release_args = core::mem::zeroed::<cam_hw_release_args>();
    if (!(!(ctx).is_null())) {
        { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_release_dev_to_hw\0".as_ptr()) as *const u8), (428 as i32), ((b"Invalid input param\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(!((*(ctx)).hw_mgr_intf).is_null()))) || ((!(((*((*(ctx)).hw_mgr_intf)).hw_release).is_some())))) {
        { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_release_dev_to_hw\0".as_ptr()) as *const u8), (434 as i32), ((b"[%s][%d] HW interface is not ready\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    (arg).ctxt_to_hw_map = (*(ctx)).ctxt_to_hw_map;
    (arg).active_req = ((0 as i32)) != 0;
    (((*((*(ctx)).hw_mgr_intf)).hw_release).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (arg))) as *mut cam_hw_release_args)) as *mut core::ffi::c_void));
    cam_context_free_mem_hw_entries(ctx);
    (*(ctx)).ctxt_to_hw_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*(ctx)).session_hdl = ((1 as i32)).wrapping_neg();
    (*(ctx)).dev_hdl = ((1 as i32)).wrapping_neg();
    (*(ctx)).link_hdl = ((1 as i32)).wrapping_neg();
    return (0 as i32);
}

// source line 452
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_context_config_dev_to_hw(mut ctx: *mut cam_context, mut cmd: *mut cam_config_dev_cmd) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut len: u64 = 0 as u64;
    let mut cfg: cam_hw_stream_setttings = core::mem::zeroed::<cam_hw_stream_setttings>();
    let mut packet_addr: u64 = 0 as u64;
    let mut packet_u: *mut cam_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
    let mut packet: *mut cam_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
    let mut remain_len: u64 = 0 as u64;
    '__lbl_put_ref: {
        rc = (0 as i32);
        packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
        remain_len = (0 as u64);
        if (((!(!(ctx).is_null()))) || ((!(!(cmd).is_null())))) {
            { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_config_dev_to_hw\0".as_ptr()) as *const u8), (464 as i32), ((b"Invalid input params %pK %pK\0".as_ptr()) as *const u8), ctx, cmd);
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (!(((*((*(ctx)).hw_mgr_intf)).hw_config_stream_settings).is_some())) {
            { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_config_dev_to_hw\0".as_ptr()) as *const u8), (470 as i32), ((b"[%s][%d] HW interface is not ready\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id);
 };
            rc = ((14 as i32)).wrapping_neg();
            return rc;
        }
        rc = cam_context_validate_thread();
        if (rc) != 0 {
            { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_config_dev_to_hw\0".as_ptr()) as *const u8), (478 as i32), ((b"Not executing in the right context\0".as_ptr()) as *const u8));
 };
            return rc;
        }
        rc = cam_mem_get_cpu_buf((((*(cmd)).packet_handle) as i32), (((&raw mut (packet_addr))) as *mut u64), (((&raw mut (len))) as *mut u64));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_config_dev_to_hw\0".as_ptr()) as *const u8), (486 as i32), ((b"[%s][%d] Can not get packet address\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id);
 };
            rc = ((22 as i32)).wrapping_neg();
            return rc;
        }
        packet_u = (((((packet_addr) as *mut u8)).wrapping_offset(((((*(cmd)).offset) as u32)) as isize)) as *mut cam_packet);
        remain_len = ((len).wrapping_sub((((((*(cmd)).offset) as u32)) as u64)));
        rc = cam_packet_util_copy_pkt_to_kmd(packet_u, (((&raw mut (packet))) as *mut *mut cam_packet), remain_len);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_config_dev_to_hw\0".as_ptr()) as *const u8), (497 as i32), ((b"Copying packet to KMD failed\0".as_ptr()) as *const u8));
 };
            break '__lbl_put_ref;
        }
        (cfg).packet = packet;
        (cfg).ctxt_to_hw_map = (*(ctx)).ctxt_to_hw_map;
        (cfg).r#priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        { if core::hint::unlikely((((((debug_mdl) & ((524288 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (19 as i32), (4 as i32), ((b"cam_context_config_dev_to_hw\0".as_ptr()) as *const u8), (505 as i32), ((b"Processing config settings\0".as_ptr()) as *const u8));
 };
}
 };
        rc = (((*((*(ctx)).hw_mgr_intf)).hw_config_stream_settings).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (cfg))) as *mut cam_hw_stream_setttings)) as *mut core::ffi::c_void));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_config_dev_to_hw\0".as_ptr()) as *const u8), (511 as i32), ((b"[%s][%d] Config failed stream settings\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id);
 };
            rc = ((14 as i32)).wrapping_neg();
        }
        cam_common_mem_free(((packet) as *mut core::ffi::c_void));
        packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
    } // label: put_ref
    cam_mem_put_cpu_buf((((*(cmd)).packet_handle) as i32));
    return rc;
    0 as i32
}

// source line 522
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_context_prepare_dev_to_hw(mut ctx: *mut cam_context, mut cmd: *mut cam_config_dev_cmd) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut cfg: cam_hw_prepare_update_args = core::mem::zeroed::<cam_hw_prepare_update_args>();
    let mut packet: *mut cam_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
    let mut remain_len: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut apply: cam_req_mgr_apply_request = core::mem::zeroed::<cam_req_mgr_apply_request>();
    '__lbl_free_req: {
        '__lbl_free_packet: {
            '__lbl_put_ref: {
                rc = (0 as i32);
                req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
                packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
                remain_len = (0 as u64);
                i = (0 as i32);
                j = (0 as i32);
                if (((!(!(ctx).is_null()))) || ((!(!(cmd).is_null())))) {
                    { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_prepare_dev_to_hw\0".as_ptr()) as *const u8), (533 as i32), ((b"Invalid input params %pK %pK\0".as_ptr()) as *const u8), ctx, cmd);
 };
                    return ((22 as i32)).wrapping_neg();
                }
                if (!(!((*(ctx)).hw_mgr_intf).is_null())) {
                    { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_prepare_dev_to_hw\0".as_ptr()) as *const u8), (539 as i32), ((b"[%s][%d] HW interface is not ready\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id);
 };
                    return ((14 as i32)).wrapping_neg();
                }
                rc = cam_context_validate_thread();
                if (rc) != 0 {
                    return rc;
                }
                spin_lock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
                if (!((list_empty((((((&raw mut (*(ctx)).free_req_list)) as *mut list_head)) as *const list_head))) != 0)) {
                    req = { {
}
((((((((*((((&raw mut (*(ctx)).free_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
                    list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
                }
                spin_unlock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
                if (!(!(req).is_null())) {
                    { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_prepare_dev_to_hw\0".as_ptr()) as *const u8), (556 as i32), ((b"[%s][%d] No more request obj free\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id);
 };
                    return ((12 as i32)).wrapping_neg();
                }
                if !((*(req)).packet).is_null() {
                    { cam_print_log((3 as i32), (19 as i32), (2 as i32), ((b"cam_context_prepare_dev_to_hw\0".as_ptr()) as *const u8), (562 as i32), ((b"[%s][%d] Missing free request local packet\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id);
 };
                    cam_smmu_buffer_tracker_putref((((&raw mut (*(req)).buf_tracker)) as *mut list_head));
                    cam_common_mem_free((*(req)).packet);
                    (*(req)).packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                }
                INIT_LIST_HEAD((((&raw mut (*(req)).buf_tracker)) as *mut list_head));
                INIT_LIST_HEAD((((&raw mut (*(req)).list)) as *mut list_head));
                (*(req)).ctx = ctx;
                (*(req)).num_hw_update_entries = (0 as u32);
                (*(req)).num_in_map_entries = (0 as u32);
                (*(req)).num_out_map_entries = (0 as u32);
                (*(req)).num_out_acked = (0 as u32);
                (*(req)).flushed = (0 as i32);
                atomic_set((((&raw mut (*(req)).num_in_acked)) as *mut atomic_t), (0 as i32));
                if (((((!(!((*(req)).hw_update_entries).is_null()))) || ((!(!((*(req)).in_map_entries).is_null()))))) || ((!(!((*(req)).out_map_entries).is_null())))) {
                    { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_prepare_dev_to_hw\0".as_ptr()) as *const u8), (581 as i32), ((b"[%s][%d] Request entries freed, ctx may have been released\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_free_req;
                }
                remain_len = cam_context_parse_config_cmd(ctx, cmd, (((&raw mut (packet))) as *mut *mut cam_packet));
                if IS_ERR_OR_NULL(((packet) as *const core::ffi::c_void)) {
                    rc = ((__kforge_ptr_err(((packet) as *const core::ffi::c_void))) as i32);
                    break '__lbl_free_req;
                }
                if (cam_packet_util_validate_packet(packet, remain_len)) != 0 {
                    { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_prepare_dev_to_hw\0".as_ptr()) as *const u8), (593 as i32), ((b"Invalid packet params\0".as_ptr()) as *const u8));
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_free_packet;
                }
                if ((((*(packet)).header).request_id) <= ((((*(ctx)).last_flush_req) as u64))) {
                    { cam_print_log((3 as i32), (1 as i32), (3 as i32), ((b"cam_context_prepare_dev_to_hw\0".as_ptr()) as *const u8), (601 as i32), ((b"request %lld has been flushed, reject packet\0".as_ptr()) as *const u8), ((*(packet)).header).request_id);
 };
                    rc = ((53 as i32)).wrapping_neg();
                    break '__lbl_free_packet;
                }
                if ((((*(packet)).header).request_id) > ((((*(ctx)).last_flush_req) as u64))) {
                    (*(ctx)).last_flush_req = (0 as u32);
                }
                (cfg).packet = packet;
                (cfg).remain_len = remain_len;
                (cfg).ctxt_to_hw_map = (*(ctx)).ctxt_to_hw_map;
                (cfg).max_hw_update_entries = (*(ctx)).max_hw_update_entries;
                (cfg).num_hw_update_entries = (*(req)).num_hw_update_entries;
                (cfg).hw_update_entries = (*(req)).hw_update_entries;
                (cfg).max_out_map_entries = (*(ctx)).max_out_map_entries;
                (cfg).out_map_entries = (*(req)).out_map_entries;
                (cfg).max_in_map_entries = (*(ctx)).max_in_map_entries;
                (cfg).in_map_entries = (*(req)).in_map_entries;
                (cfg).pf_data = (((&raw mut (*(req)).pf_data)) as *mut cam_hw_mgr_pf_request_info);
                (cfg).r#priv = (*(req)).req_priv;
                (cfg).num_in_map_entries = (0 as u32);
                (cfg).num_out_map_entries = (0 as u32);
                (cfg).buf_tracker = (((&raw mut (*(req)).buf_tracker)) as *mut list_head);
                memset((((*(req)).out_map_entries) as *mut core::ffi::c_void), (0 as i32), (((48u64)).wrapping_mul((((*(ctx)).max_out_map_entries) as u64))));
                rc = (((*((*(ctx)).hw_mgr_intf)).hw_prepare_update).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (cfg))) as *mut cam_hw_prepare_update_args)) as *mut core::ffi::c_void));
                if ((rc) != ((0 as i32))) {
                    { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_prepare_dev_to_hw\0".as_ptr()) as *const u8), (633 as i32), ((b"[%s][%d] Prepare config packet failed in HW layer\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id);
 };
                    rc = ((14 as i32)).wrapping_neg();
                    break '__lbl_free_packet;
                }
                (*(req)).num_hw_update_entries = (cfg).num_hw_update_entries;
                (*(req)).num_out_map_entries = (cfg).num_out_map_entries;
                (*(req)).num_in_map_entries = (cfg).num_in_map_entries;
                atomic_set((((&raw mut (*(req)).num_in_acked)) as *mut atomic_t), (0 as i32));
                (*(req)).request_id = ((*(packet)).header).request_id;
                (*(req)).status = (((1 as i32)) as u32);
                (*(req)).req_priv = (cfg).r#priv;
                ((*(req)).pf_data).req = ((req) as *mut core::ffi::c_void);
                (*(req)).packet = ((packet) as *mut core::ffi::c_void);
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((*(req)).num_out_map_entries))) { break '__kf_loop_1; }
                        rc = cam_sync_get_obj_ref(((*((*(req)).out_map_entries).wrapping_offset((i) as isize))).sync_id);
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_prepare_dev_to_hw\0".as_ptr()) as *const u8), (652 as i32), ((b"Can't get ref for sync %d\0".as_ptr()) as *const u8), ((*((*(req)).out_map_entries).wrapping_offset((i) as isize))).sync_id);
 };
                            break '__lbl_put_ref;
                        }
                    }
                }
                spin_lock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
                list_add_tail((((&raw mut (*(req)).list)) as *mut list_head), (((&raw mut (*(ctx)).pending_req_list)) as *mut list_head));
                spin_unlock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
                if (((((cam_debug_ctx_req_list) as u64)) & ((*(ctx)).dev_id))) != 0 {
                    { cam_print_log((3 as i32), (19 as i32), (3 as i32), ((b"cam_context_prepare_dev_to_hw\0".as_ptr()) as *const u8), (663 as i32), ((b"[%s][%d] : Moving req[%llu] from free_list to pending_list\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, (*(req)).request_id);
 };
                }
                if (((*(req)).num_in_map_entries) > ((0 as u32))) {
                    {
                        j = (0 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((((j) as u32)) < ((*(req)).num_in_map_entries))) { break '__kf_loop_2; }
                            rc = cam_sync_check_valid(((*((*(req)).in_map_entries).wrapping_offset((j) as isize))).sync_id);
                            if (rc) != 0 {
                                spin_lock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
                                list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
                                spin_unlock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
                                { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_prepare_dev_to_hw\0".as_ptr()) as *const u8), (675 as i32), ((b"invalid in map sync object %d\0".as_ptr()) as *const u8), ((*((*(req)).in_map_entries).wrapping_offset((j) as isize))).sync_id);
 };
                                break '__lbl_put_ref;
                            }
                        }
                    }
                    {
                        j = (0 as i32);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((((j) as u32)) < ((*(req)).num_in_map_entries))) { break '__kf_loop_3; }
                            cam_context_getref(ctx);
                            rc = cam_sync_register_callback(Some(cam_context_sync_callback), ((req) as *mut core::ffi::c_void), ((*((*(req)).in_map_entries).wrapping_offset((j) as isize))).sync_id);
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_prepare_dev_to_hw\0".as_ptr()) as *const u8), (690 as i32), ((b"[%s][%d] Failed register fence cb: %d ret = %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, ((*((*(req)).in_map_entries).wrapping_offset((j) as isize))).sync_id, rc);
 };
                                spin_lock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
                                list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
                                spin_unlock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
                                if (((((cam_debug_ctx_req_list) as u64)) & ((*(ctx)).dev_id))) != 0 {
                                    { cam_print_log((3 as i32), (19 as i32), (3 as i32), ((b"cam_context_prepare_dev_to_hw\0".as_ptr()) as *const u8), (699 as i32), ((b"[%s][%d] : Moving req[%llu] from pending_list to free_list\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, (*(req)).request_id);
 };
                                }
                                cam_context_putref(ctx);
                                break '__lbl_put_ref;
                            }
                            { if core::hint::unlikely((((((debug_mdl) & ((524288 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (19 as i32), (4 as i32), ((b"cam_context_prepare_dev_to_hw\0".as_ptr()) as *const u8), (705 as i32), ((b"register in fence cb: %d ret = %d\0".as_ptr()) as *const u8), ((*((*(req)).in_map_entries).wrapping_offset((j) as isize))).sync_id, rc);
 };
}
 };
                        }
                    }
                } else {
                    (apply).request_id = (*(req)).request_id;
                    mutex_lock((((&raw mut (*(ctx)).sync_mutex)) as *mut mutex));
                    rc = cam_context_apply_req_to_hw(req, (((&raw mut (apply))) as *mut cam_req_mgr_apply_request));
                    mutex_unlock((((&raw mut (*(ctx)).sync_mutex)) as *mut mutex));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_prepare_dev_to_hw\0".as_ptr()) as *const u8), (718 as i32), ((b"[%s][%d] : Failed to apply req: %llu with no input dependencies\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, (*(req)).request_id);
 };
                    }
                }
                return rc;
            } // label: put_ref
            {
                { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __nv };
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                    if !(((i) >= ((0 as i32)))) { break '__kf_loop_4; }
                    if (cam_sync_put_obj_ref(((*((*(req)).out_map_entries).wrapping_offset((i) as isize))).sync_id)) != 0 {
                        { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_prepare_dev_to_hw\0".as_ptr()) as *const u8), (726 as i32), ((b"Failed to put ref of fence %d\0".as_ptr()) as *const u8), ((*((*(req)).out_map_entries).wrapping_offset((i) as isize))).sync_id);
 };
                    }
                }
            }
        } // label: free_packet
        cam_common_mem_free(((packet) as *mut core::ffi::c_void));
    } // label: free_req
    cam_smmu_buffer_tracker_putref((((&raw mut (*(req)).buf_tracker)) as *mut list_head));
    (*(req)).packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*(req)).ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    spin_lock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
    list_add_tail((((&raw mut (*(req)).list)) as *mut list_head), (((&raw mut (*(ctx)).free_req_list)) as *mut list_head));
    spin_unlock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
    return rc;
    0 as i32
}

// source line 742
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_context_acquire_dev_to_hw(mut ctx: *mut cam_context, mut cmd: *mut cam_acquire_dev_cmd_unified) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut param: cam_hw_acquire_args = core::mem::zeroed::<cam_hw_acquire_args>();
    let mut req_hdl_param: cam_create_dev_hdl = core::mem::zeroed::<cam_create_dev_hdl>();
    let mut release: cam_hw_release_args = core::mem::zeroed::<cam_hw_release_args>();
    '__lbl_end: {
        '__lbl_free_hw: {
            if (((!(!(ctx).is_null()))) || ((!(!(cmd).is_null())))) {
                { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_acquire_dev_to_hw\0".as_ptr()) as *const u8), (751 as i32), ((b"Invalid input params %pK %pK\0".as_ptr()) as *const u8), ctx, cmd);
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            if (!(!((*(ctx)).hw_mgr_intf).is_null())) {
                { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_acquire_dev_to_hw\0".as_ptr()) as *const u8), (758 as i32), ((b"[%s][%d] HW interface is not ready\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id);
 };
                rc = ((14 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((524288 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (19 as i32), (4 as i32), ((b"cam_context_acquire_dev_to_hw\0".as_ptr()) as *const u8), (765 as i32), ((b"ses hdl: %x, num_res: %d, type: %d, res: %lld\0".as_ptr()) as *const u8), (*(cmd)).session_handle, (*(cmd)).num_resources, (*(cmd)).handle_type, (*(cmd)).resource_hdl);
 };
}
 };
            if (((*(cmd)).num_resources) > ((((20 as i32)) as u32))) {
                { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_acquire_dev_to_hw\0".as_ptr()) as *const u8), (769 as i32), ((b"[%s][%d] resource[%d] limit exceeded\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, (*(cmd)).num_resources);
 };
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            if (((*(cmd)).handle_type) != ((((1 as i32)) as u32))) {
                { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_acquire_dev_to_hw\0".as_ptr()) as *const u8), (777 as i32), ((b"[%s][%d] Only user pointer is supported\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id);
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            (param).context_data = ((ctx) as *mut core::ffi::c_void);
            (param).ctx_id = (*(ctx)).ctx_id;
            (param).event_cb = (*(ctx)).irq_cb_intf;
            (param).mini_dump_cb = (*(ctx)).mini_dump_cb;
            (param).num_acq = (*(cmd)).num_resources;
            (param).acquire_info = (*(cmd)).resource_hdl;
            (param).api_version = (*(cmd)).struct_version;
            rc = cam_context_allocate_mem_hw_entries(ctx);
            if ((rc) != ((0 as i32))) {
                { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_acquire_dev_to_hw\0".as_ptr()) as *const u8), (796 as i32), ((b"[%s][%d] Alloc entries failed\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id);
 };
                break '__lbl_end;
            }
            rc = (((*((*(ctx)).hw_mgr_intf)).hw_acquire).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (param))) as *mut cam_hw_acquire_args)) as *mut core::ffi::c_void));
            if ((rc) != ((0 as i32))) {
                { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_acquire_dev_to_hw\0".as_ptr()) as *const u8), (806 as i32), ((b"[%s][%d] Acquire device failed session hdl: 0x%x dev hdl: 0x%x\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, (*(ctx)).session_hdl, (*(ctx)).dev_hdl);
 };
                break '__lbl_end;
            }
            (*(ctx)).ctxt_to_hw_map = (param).ctxt_to_hw_map;
            (*(ctx)).hw_mgr_ctx_id = (param).hw_mgr_ctx_id;
            snprintf((((&raw mut (*(ctx)).ctx_id_string)) as *mut u8), (128u64), ((b"%s_ctx[%d]_hwmgrctx[%d]_Done\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, (*(ctx)).hw_mgr_ctx_id);
            (req_hdl_param).session_hdl = (*(cmd)).session_handle;
            (req_hdl_param).v4l2_sub_dev_flag = (0 as i32);
            (req_hdl_param).media_entity_flag = (0 as i32);
            (req_hdl_param).r#priv = ((ctx) as *mut core::ffi::c_void);
            (req_hdl_param).ops = (((*(ctx)).crm_ctx_intf) as *mut core::ffi::c_void);
            (req_hdl_param).dev_id = (*(ctx)).dev_id;
            (*(ctx)).dev_hdl = cam_create_device_hdl((((&raw mut (req_hdl_param))) as *mut cam_create_dev_hdl));
            if (((*(ctx)).dev_hdl) <= ((0 as i32))) {
                rc = ((14 as i32)).wrapping_neg();
                { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_acquire_dev_to_hw\0".as_ptr()) as *const u8), (831 as i32), ((b"[%s][%d] Can not create device handle\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id);
 };
                break '__lbl_free_hw;
            }
            (*(cmd)).dev_handle = (*(ctx)).dev_hdl;
            (*(ctx)).session_hdl = (*(cmd)).session_handle;
            { cam_print_log((2 as i32), (19 as i32), (0 as i32), ((b"cam_context_acquire_dev_to_hw\0".as_ptr()) as *const u8), (840 as i32), ((b"Ctx[%s]: session_hdl 0x%x, dev_hdl 0x%x\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).ctx_id_string)) as *mut u8), (*(ctx)).session_hdl, (*(ctx)).dev_hdl);
 };
            return rc;
        } // label: free_hw
        (release).ctxt_to_hw_map = (*(ctx)).ctxt_to_hw_map;
        (((*((*(ctx)).hw_mgr_intf)).hw_release).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (release))) as *mut cam_hw_release_args)) as *mut core::ffi::c_void));
        (*(ctx)).ctxt_to_hw_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        (*(ctx)).dev_hdl = ((1 as i32)).wrapping_neg();
    } // label: end
    return rc;
    0 as i32
}

// source line 853
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_context_flush_ctx_to_hw(mut ctx: *mut cam_context) -> i32 {
    let mut flush_args: cam_hw_flush_args = core::mem::zeroed::<cam_hw_flush_args>();
    let mut temp_list: list_head = core::mem::zeroed::<list_head>();
    let mut list: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut i: u32 = 0 as u32;
    let mut num_entries: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut free_req: bool = false;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        flush_args = { let mut __init: cam_hw_flush_args = core::mem::zeroed();
__init.ctxt_to_hw_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
        num_entries = (0 as u32);
        rc = (0 as i32);
        { if core::hint::unlikely((((((debug_mdl) & ((524288 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (19 as i32), (4 as i32), ((b"cam_context_flush_ctx_to_hw\0".as_ptr()) as *const u8), (863 as i32), ((b"[%s] E: NRT flush ctx\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8));
 };
}
 };
        mutex_lock((((&raw mut (*(ctx)).sync_mutex)) as *mut mutex));
        INIT_LIST_HEAD((((&raw mut (temp_list))) as *mut list_head));
        spin_lock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
        list_splice_init((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head), (((&raw mut (temp_list))) as *mut list_head));
        spin_unlock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
        if (((((cam_debug_ctx_req_list) as u64)) & ((*(ctx)).dev_id))) != 0 {
            { cam_print_log((3 as i32), (19 as i32), (3 as i32), ((b"cam_context_flush_ctx_to_hw\0".as_ptr()) as *const u8), (879 as i32), ((b"[%s][%d] : Moving all pending requests from pending_list to temp_list\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id);
 };
        }
        (flush_args).last_flush_req = (*(ctx)).last_flush_req;
        {
            list = (*((((&raw mut (temp_list))) as *mut list_head))).next;
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut list_head = (*(list)).next; list = __v; __v }; }
                if !((!((list_is_head(((list) as *const list_head), (((((&raw mut (temp_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                { let __old = num_entries; let __nv = (__old).wrapping_add(1); num_entries = __nv; __old };
            }
        }
        if (num_entries) != 0 {
            (flush_args).flush_req_pending = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(((((num_entries) as u64)).wrapping_mul((8u64))), (3264 as u32), ((b"cam_context_flush_ctx_to_hw\0".as_ptr()) as *const u8), (887 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(((((num_entries) as u64)).wrapping_mul((8u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(((((num_entries) as u64)).wrapping_mul((8u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } }) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kvmalloc_array_node_noprof(((num_entries) as u64), (8u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kvmalloc_array_node_noprof(((num_entries) as u64), (8u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } } })) as *mut *mut core::ffi::c_void);
            if (!(!((flush_args).flush_req_pending).is_null())) {
                { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_flush_ctx_to_hw\0".as_ptr()) as *const u8), (890 as i32), ((b"[%s][%d] : Flush array memory alloc fail\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id);
 };
                mutex_unlock((((&raw mut (*(ctx)).sync_mutex)) as *mut mutex));
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_end;
            }
        }
        '__kf_loop_2: while (num_entries) != 0 {
            if (list_empty((((((&raw mut (temp_list))) as *mut list_head)) as *const list_head))) != 0 {
                break '__kf_loop_2;
            }
            req = { {
}
((((((((*((((&raw mut (temp_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
            list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
            (*(req)).flushed = (1 as i32);
            cam_smmu_buffer_tracker_putref((((&raw mut (*(req)).buf_tracker)) as *mut list_head));
            (*((flush_args).flush_req_pending).wrapping_offset(({ let __lp = ((&raw mut (flush_args).num_req_pending)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(req)).req_priv;
            free_req = ((0 as i32)) != 0;
            {
                i = (0 as u32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((*(req)).num_in_map_entries))) { break '__kf_loop_3; }
                    rc = cam_sync_deregister_callback(Some(cam_context_sync_callback), ((req) as *mut core::ffi::c_void), ((*((*(req)).in_map_entries).wrapping_offset((i) as isize))).sync_id);
                    if (!((rc) != 0)) {
                        cam_context_putref(ctx);
                        if ((((atomic_inc_return((((&raw mut (*(req)).num_in_acked)) as *mut atomic_t))) as u32)) == ((*(req)).num_in_map_entries)) {
                            free_req = ((1 as i32)) != 0;
                        }
                    }
                }
            }
            {
                i = (0 as u32);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((*(req)).num_out_map_entries))) { break '__kf_loop_4; }
                    if ((((*((*(req)).out_map_entries).wrapping_offset((i) as isize))).sync_id) != (((1 as i32)).wrapping_neg())) {
                        rc = cam_sync_signal(((*((*(req)).out_map_entries).wrapping_offset((i) as isize))).sync_id, (((4 as i32)) as u32), (((2 as i32)) as u32));
                        if ((rc) == (((114 as i32)).wrapping_neg())) {
                            { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_flush_ctx_to_hw\0".as_ptr()) as *const u8), (936 as i32), ((b"Req: %llu already signalled, sync_id:%d\0".as_ptr()) as *const u8), (*(req)).request_id, ((*((*(req)).out_map_entries).wrapping_offset((i) as isize))).sync_id);
 };
                            break '__kf_loop_4;
                        }
                    }
                }
            }
            if free_req {
                (*(req)).ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
                if !((*(req)).packet).is_null() {
                    cam_common_mem_free((*(req)).packet);
                    (*(req)).packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                }
                spin_lock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
                list_add_tail((((&raw mut (*(req)).list)) as *mut list_head), (((&raw mut (*(ctx)).free_req_list)) as *mut list_head));
                spin_unlock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
            }
            if (((((cam_debug_ctx_req_list) as u64)) & ((*(ctx)).dev_id))) != 0 {
                { cam_print_log((3 as i32), (19 as i32), (3 as i32), ((b"cam_context_flush_ctx_to_hw\0".as_ptr()) as *const u8), (961 as i32), ((b"[%s][%d] : Deleting req[%llu] from temp_list\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, (*(req)).request_id);
 };
            }
        }
        mutex_unlock((((&raw mut (*(ctx)).sync_mutex)) as *mut mutex));
        if ((*((*(ctx)).hw_mgr_intf)).hw_flush).is_some() {
            num_entries = (0 as u32);
            spin_lock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
            {
                list = (*((((&raw mut (*(ctx)).active_req_list)) as *mut list_head))).next;
                let mut __kf_first_5: bool = true;
                '__kf_loop_5: loop {
                    if __kf_first_5 { __kf_first_5 = false; } else { { let __v: *mut list_head = (*(list)).next; list = __v; __v }; }
                    if !((!((list_is_head(((list) as *const list_head), (((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_5; }
                    { let __old = num_entries; let __nv = (__old).wrapping_add(1); num_entries = __nv; __old };
                }
            }
            if (num_entries) != 0 {
                (flush_args).flush_req_active = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(((((num_entries) as u64)).wrapping_mul((8u64))), (2080 as u32), ((b"cam_context_flush_ctx_to_hw\0".as_ptr()) as *const u8), (982 as i32)) } else { { { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = __kvmalloc_node_noprof(((((num_entries) as u64)).wrapping_mul((8u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (2336 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__3 = __kvmalloc_node_noprof(((((num_entries) as u64)).wrapping_mul((8u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (2336 as u32), ((1 as i32)).wrapping_neg());
}
_res__3 } } }) } else { { { let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__5 = _kvmalloc_array_node_noprof(((num_entries) as u64), (8u64), (2336 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__5 = _kvmalloc_array_node_noprof(((num_entries) as u64), (8u64), (2336 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__5 } } })) as *mut *mut core::ffi::c_void);
                if (!(!((flush_args).flush_req_active).is_null())) {
                    spin_unlock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
                    { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_flush_ctx_to_hw\0".as_ptr()) as *const u8), (986 as i32), ((b"[%s][%d] : Flush array memory alloc fail\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id);
 };
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                {
                    req = { {
}
((((((((*((((&raw mut (*(ctx)).active_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
                    let mut __kf_first_6: bool = true;
                    '__kf_loop_6: loop {
                        if __kf_first_6 { __kf_first_6 = false; } else { { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req = __v; __v }; }
                        if !((!((list_is_head((((((&raw mut (*(req)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_6; }
                        (*((flush_args).flush_req_active).wrapping_offset(({ let __lp = ((&raw mut (flush_args).num_req_active)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(req)).req_priv;
                    }
                }
            }
            spin_unlock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
            if ((((flush_args).num_req_pending) != 0) || (((flush_args).num_req_active) != 0)) {
                (flush_args).ctxt_to_hw_map = (*(ctx)).ctxt_to_hw_map;
                (flush_args).flush_type = (((1 as i32)) as u32);
                (((*((*(ctx)).hw_mgr_intf)).hw_flush).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (flush_args))) as *mut cam_hw_flush_args)) as *mut core::ffi::c_void));
            }
        }
        INIT_LIST_HEAD((((&raw mut (temp_list))) as *mut list_head));
        spin_lock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
        list_splice_init((((&raw mut (*(ctx)).active_req_list)) as *mut list_head), (((&raw mut (temp_list))) as *mut list_head));
        spin_unlock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
        if (((((cam_debug_ctx_req_list) as u64)) & ((*(ctx)).dev_id))) != 0 {
            { cam_print_log((3 as i32), (19 as i32), (3 as i32), ((b"cam_context_flush_ctx_to_hw\0".as_ptr()) as *const u8), (1014 as i32), ((b"[%s][%d] : Moving all requests from active_list to temp_list\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id);
 };
        }
        '__kf_loop_7: while (num_entries) != 0 {
            if (list_empty((((((&raw mut (temp_list))) as *mut list_head)) as *const list_head))) != 0 {
                break '__kf_loop_7;
            }
            req = { {
}
((((((((*((((&raw mut (temp_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
            list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
            cam_smmu_buffer_tracker_putref((((&raw mut (*(req)).buf_tracker)) as *mut list_head));
            {
                i = (0 as u32);
                let mut __kf_first_8: bool = true;
                '__kf_loop_8: loop {
                    if __kf_first_8 { __kf_first_8 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((*(req)).num_out_map_entries))) { break '__kf_loop_8; }
                    if ((((*((*(req)).out_map_entries).wrapping_offset((i) as isize))).sync_id) != (((1 as i32)).wrapping_neg())) {
                        rc = cam_sync_signal(((*((*(req)).out_map_entries).wrapping_offset((i) as isize))).sync_id, (((4 as i32)) as u32), (((2 as i32)) as u32));
                        if ((rc) == (((114 as i32)).wrapping_neg())) {
                            { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_flush_ctx_to_hw\0".as_ptr()) as *const u8), (1038 as i32), ((b"Req: %llu already signalled ctx: %pK dev_name: %s dev_handle: %d ctx_state: %d\0".as_ptr()) as *const u8), (*(req)).request_id, (*(req)).ctx, (((&raw mut (*((*(req)).ctx)).dev_name)) as *mut u8), (*((*(req)).ctx)).dev_hdl, (*((*(req)).ctx)).state);
 };
                            break '__kf_loop_8;
                        }
                    }
                }
            }
            if !((*(req)).packet).is_null() {
                cam_common_mem_free((*(req)).packet);
                (*(req)).packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            }
            (*(req)).ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
            spin_lock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
            list_add_tail((((&raw mut (*(req)).list)) as *mut list_head), (((&raw mut (*(ctx)).free_req_list)) as *mut list_head));
            spin_unlock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
            if (((((cam_debug_ctx_req_list) as u64)) & ((*(ctx)).dev_id))) != 0 {
                { cam_print_log((3 as i32), (19 as i32), (3 as i32), ((b"cam_context_flush_ctx_to_hw\0".as_ptr()) as *const u8), (1056 as i32), ((b"[%s][%d] : Moving req[%llu] from temp_list to free_list\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, (*(req)).request_id);
 };
            }
        }
        rc = (0 as i32);
        { if core::hint::unlikely((((((debug_mdl) & ((524288 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (19 as i32), (4 as i32), ((b"cam_context_flush_ctx_to_hw\0".as_ptr()) as *const u8), (1060 as i32), ((b"[%s] X: NRT flush ctx\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8));
 };
}
 };
    } // label: end
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((flush_args).flush_req_active) as *const core::ffi::c_void)); } } else { { kvfree((((flush_args).flush_req_active) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((flush_args).flush_req_pending) as *const core::ffi::c_void)); } } else { { kvfree((((flush_args).flush_req_pending) as *const core::ffi::c_void)); } });
    return rc;
    0 as i32
}

// source line 1068
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_context_flush_req_to_hw(mut ctx: *mut cam_context, mut args: *mut cam_context_utils_flush_args) -> i32 {
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut flush_args: cam_hw_flush_args = core::mem::zeroed::<cam_hw_flush_args>();
    let mut cmd: *mut cam_flush_dev_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_flush_dev_cmd);
    let mut i: u32 = 0 as u32;
    let mut sync_id: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut free_req: bool = false;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
        flush_args = { let mut __init: cam_hw_flush_args = core::mem::zeroed();
__init.ctxt_to_hw_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
        cmd = (*(args)).cmd;
        i = (0 as u32);
        sync_id = (0 as i32);
        rc = (0 as i32);
        free_req = ((0 as i32)) != 0;
        { if core::hint::unlikely((((((debug_mdl) & ((524288 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (19 as i32), (4 as i32), ((b"cam_context_flush_req_to_hw\0".as_ptr()) as *const u8), (1079 as i32), ((b"[%s] E: NRT flush req\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8));
 };
}
 };
        (flush_args).flush_req_pending = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((8u64), (3264 as u32), ((b"cam_context_flush_req_to_hw\0".as_ptr()) as *const u8), (1081 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((8u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((8u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut *mut core::ffi::c_void);
        if (!(!((flush_args).flush_req_pending).is_null())) {
            { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_flush_req_to_hw\0".as_ptr()) as *const u8), (1084 as i32), ((b"[%s][%d] : Flush array memory alloc fail\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id);
 };
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        mutex_lock((((&raw mut (*(ctx)).sync_mutex)) as *mut mutex));
        spin_lock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
        {
            req = { {
}
((((((((*((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(req)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if (((*(req)).request_id) != ((((*(cmd)).req_id) as u64))) {
                    continue '__kf_loop_1;
                }
                if (((((cam_debug_ctx_req_list) as u64)) & ((*(ctx)).dev_id))) != 0 {
                    { cam_print_log((3 as i32), (19 as i32), (3 as i32), ((b"cam_context_flush_req_to_hw\0".as_ptr()) as *const u8), (1097 as i32), ((b"[%s][%d] : Deleting req[%llu] from pending_list\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, (*(req)).request_id);
 };
                }
                list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
                (*(req)).flushed = (1 as i32);
                (*((flush_args).flush_req_pending).wrapping_offset(({ let __lp = ((&raw mut (flush_args).num_req_pending)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(req)).req_priv;
                break '__kf_loop_1;
            }
        }
        spin_unlock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
        mutex_unlock((((&raw mut (*(ctx)).sync_mutex)) as *mut mutex));
        if ((*((*(ctx)).hw_mgr_intf)).hw_flush).is_some() {
            if (!(((flush_args).num_req_pending) != 0)) {
                (flush_args).flush_req_active = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((8u64), (3264 as u32), ((b"cam_context_flush_req_to_hw\0".as_ptr()) as *const u8), (1111 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((8u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((8u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } } })) as *mut *mut core::ffi::c_void);
                if (!(!((flush_args).flush_req_active).is_null())) {
                    { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_flush_req_to_hw\0".as_ptr()) as *const u8), (1114 as i32), ((b"[%s][%d] : Flush array memory alloc fail\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id);
 };
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                spin_lock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
                {
                    req = { {
}
((((((((*((((&raw mut (*(ctx)).active_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req = __v; __v }; }
                        if !((!((list_is_head((((((&raw mut (*(req)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                        if (((*(req)).request_id) != ((((*(cmd)).req_id) as u64))) {
                            continue '__kf_loop_2;
                        }
                        if (!((*(args)).flush_active_req)) {
                            { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_flush_req_to_hw\0".as_ptr()) as *const u8), (1127 as i32), ((b"[%s][%d] : Flushing active request id: %llu is not supported\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, (*(req)).request_id);
 };
                            rc = ((1 as i32)).wrapping_neg();
                            spin_unlock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
                            break '__lbl_end;
                        }
                        list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
                        (*((flush_args).flush_req_active).wrapping_offset(({ let __lp = ((&raw mut (flush_args).num_req_active)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(req)).req_priv;
                        break '__kf_loop_2;
                    }
                }
                spin_unlock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
            }
            if ((((flush_args).num_req_pending) != 0) || (((flush_args).num_req_active) != 0)) {
                (flush_args).ctxt_to_hw_map = (*(ctx)).ctxt_to_hw_map;
                (flush_args).flush_type = (0 as u32);
                (((*((*(ctx)).hw_mgr_intf)).hw_flush).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (flush_args))) as *mut cam_hw_flush_args)) as *mut core::ffi::c_void));
            }
        }
        if !(req).is_null() {
            if ((flush_args).num_req_pending) != 0 {
                {
                    i = (0 as u32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((*(req)).num_in_map_entries))) { break '__kf_loop_3; }
                        rc = cam_sync_deregister_callback(Some(cam_context_sync_callback), ((req) as *mut core::ffi::c_void), ((*((*(req)).in_map_entries).wrapping_offset((i) as isize))).sync_id);
                        if (rc) != 0 {
                            continue '__kf_loop_3;
                        }
                        cam_context_putref(ctx);
                        if ((((atomic_inc_return((((&raw mut (*(req)).num_in_acked)) as *mut atomic_t))) as u32)) == ((*(req)).num_in_map_entries)) {
                            free_req = ((1 as i32)) != 0;
                        }
                    }
                }
            }
            if ((((flush_args).num_req_pending) != 0) || (((flush_args).num_req_active) != 0)) {
                cam_smmu_buffer_tracker_putref((((&raw mut (*(req)).buf_tracker)) as *mut list_head));
                {
                    i = (0 as u32);
                    let mut __kf_first_4: bool = true;
                    '__kf_loop_4: loop {
                        if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((*(req)).num_out_map_entries))) { break '__kf_loop_4; }
                        sync_id = ((*((*(req)).out_map_entries).wrapping_offset((i) as isize))).sync_id;
                        if ((sync_id) != (((1 as i32)).wrapping_neg())) {
                            rc = cam_sync_signal(sync_id, (((4 as i32)) as u32), (((2 as i32)) as u32));
                            if ((rc) == (((114 as i32)).wrapping_neg())) {
                                { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_flush_req_to_hw\0".as_ptr()) as *const u8), (1180 as i32), ((b"Req: %llu already signalled, sync_id:%d\0".as_ptr()) as *const u8), (*(req)).request_id, sync_id);
 };
                                break '__kf_loop_4;
                            }
                        }
                    }
                }
                if ((((flush_args).num_req_active) != 0) || ((((free_req) as i32)) != 0)) {
                    (*(req)).ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
                    if !((*(req)).packet).is_null() {
                        cam_common_mem_free((*(req)).packet);
                        (*(req)).packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                    }
                    spin_lock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
                    list_add_tail((((&raw mut (*(req)).list)) as *mut list_head), (((&raw mut (*(ctx)).free_req_list)) as *mut list_head));
                    spin_unlock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
                    if (((((cam_debug_ctx_req_list) as u64)) & ((*(ctx)).dev_id))) != 0 {
                        { cam_print_log((3 as i32), (19 as i32), (3 as i32), ((b"cam_context_flush_req_to_hw\0".as_ptr()) as *const u8), (1203 as i32), ((b"[%s][%d] : Moving req[%llu] from %s to free_list\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, (*(req)).request_id, (if ((flush_args).num_req_active) != 0 { ((b"active_list\0".as_ptr()) as *mut u8) } else { ((b"pending_list\0".as_ptr()) as *mut u8) }));
 };
                    }
                }
            }
            rc = (0 as i32);
        } else {
            { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_flush_req_to_hw\0".as_ptr()) as *const u8), (1211 as i32), ((b"[%s][%d] : No pending or active request to flush for req id: %llu\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, (*(cmd)).req_id);
 };
            rc = ((22 as i32)).wrapping_neg();
        }
        { if core::hint::unlikely((((((debug_mdl) & ((524288 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (19 as i32), (4 as i32), ((b"cam_context_flush_req_to_hw\0".as_ptr()) as *const u8), (1215 as i32), ((b"[%s] X: NRT flush req\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8));
 };
}
 };
    } // label: end
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((flush_args).flush_req_active) as *const core::ffi::c_void)); } } else { { kvfree((((flush_args).flush_req_active) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((flush_args).flush_req_pending) as *const core::ffi::c_void)); } } else { { kvfree((((flush_args).flush_req_pending) as *const core::ffi::c_void)); } });
    return rc;
    0 as i32
}

// source line 1223
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_context_flush_dev_to_hw(mut ctx: *mut cam_context, mut flush_args: *mut cam_context_utils_flush_args) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        rc = (0 as i32);
        if (((!(!(ctx).is_null()))) || ((!(!(flush_args).is_null())))) {
            { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_flush_dev_to_hw\0".as_ptr()) as *const u8), (1229 as i32), ((b"Invalid input params %pK %pK\0".as_ptr()) as *const u8), ctx, flush_args);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (!(!((*(ctx)).hw_mgr_intf).is_null())) {
            { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_flush_dev_to_hw\0".as_ptr()) as *const u8), (1236 as i32), ((b"[%s][%d] HW interface is not ready\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id);
 };
            rc = ((14 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (((*((*(flush_args)).cmd)).flush_type) == ((((1 as i32)) as u32))) {
            (*(ctx)).last_flush_req = (((*((*(flush_args)).cmd)).req_id) as u32);
            rc = cam_context_flush_ctx_to_hw(ctx);
        } else {
            if (((*((*(flush_args)).cmd)).flush_type) == ((0 as u32))) {
                rc = cam_context_flush_req_to_hw(ctx, flush_args);
            } else {
                rc = ((22 as i32)).wrapping_neg();
                { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_flush_dev_to_hw\0".as_ptr()) as *const u8), (1249 as i32), ((b"[%s][%d] Invalid flush type %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, (*((*(flush_args)).cmd)).flush_type);
 };
            }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 1256
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_context_start_dev_to_hw(mut ctx: *mut cam_context, mut cmd: *mut cam_start_stop_dev_cmd) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut arg: cam_hw_start_args = core::mem::zeroed::<cam_hw_start_args>();
    '__lbl_end: {
        rc = (0 as i32);
        if (((!(!(ctx).is_null()))) || ((!(!(cmd).is_null())))) {
            { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_start_dev_to_hw\0".as_ptr()) as *const u8), (1263 as i32), ((b"Invalid input params %pK %pK\0".as_ptr()) as *const u8), ctx, cmd);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (!(!((*(ctx)).hw_mgr_intf).is_null())) {
            { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_start_dev_to_hw\0".as_ptr()) as *const u8), (1270 as i32), ((b"[%s][%d] HW interface is not ready\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id);
 };
            rc = ((14 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (((((*(cmd)).session_handle) != ((*(ctx)).session_hdl))) || ((((*(cmd)).dev_handle) != ((*(ctx)).dev_hdl)))) {
            { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_start_dev_to_hw\0".as_ptr()) as *const u8), (1280 as i32), ((b"[%s][%d] Invalid session hdl[%d], dev_handle[%d]\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, (*(cmd)).session_handle, (*(cmd)).dev_handle);
 };
            rc = ((1 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if ((*((*(ctx)).hw_mgr_intf)).hw_start).is_some() {
            (arg).ctxt_to_hw_map = (*(ctx)).ctxt_to_hw_map;
            rc = (((*((*(ctx)).hw_mgr_intf)).hw_start).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (arg))) as *mut cam_hw_start_args)) as *mut core::ffi::c_void));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_start_dev_to_hw\0".as_ptr()) as *const u8), (1292 as i32), ((b"[%s][%d] Start HW failed\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id);
 };
                break '__lbl_end;
            }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 1301
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_context_stop_dev_to_hw(mut ctx: *mut cam_context) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut stop: cam_hw_stop_args = core::mem::zeroed::<cam_hw_stop_args>();
    '__lbl_end: {
        rc = (0 as i32);
        if (!(!(ctx).is_null())) {
            { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_stop_dev_to_hw\0".as_ptr()) as *const u8), (1307 as i32), ((b"Invalid input param\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (!(!((*(ctx)).hw_mgr_intf).is_null())) {
            { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_stop_dev_to_hw\0".as_ptr()) as *const u8), (1314 as i32), ((b"[%s][%d] HW interface is not ready\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id);
 };
            rc = ((14 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        rc = cam_context_validate_thread();
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = cam_context_flush_ctx_to_hw(ctx);
        if (rc) != 0 {
            break '__lbl_end;
        }
        if ((*((*(ctx)).hw_mgr_intf)).hw_stop).is_some() {
            (stop).ctxt_to_hw_map = (*(ctx)).ctxt_to_hw_map;
            (((*((*(ctx)).hw_mgr_intf)).hw_stop).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (stop))) as *mut cam_hw_stop_args)) as *mut core::ffi::c_void));
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 1338
unsafe extern "C" fn cam_context_util_translate_pf_info_to_string(mut pf_msg: *mut cam_req_mgr_pf_err_msg, mut pf_evt_str: *mut *mut u8, mut pf_type_str: *mut *mut u8, mut pf_stage_str: *mut *mut u8) {
    match (((((*(pf_msg)).pf_evt) as i32)) as i128) {
        0 => '__kf_sw_1: {
            (*(pf_evt_str)) = ((b"PF Evt: faulting buffer not found\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(pf_evt_str)) = ((b"PF Evt: faulting IO Config buffer\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (*(pf_evt_str)) = ((b"PF Evt: faulting Ref buffer\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (*(pf_evt_str)) = ((b"PF Evt: faulting CDM buffer\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            (*(pf_evt_str)) = ((b"PF Evt: faulting shared memory buffer\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_util_translate_pf_info_to_string\0".as_ptr()) as *const u8), (1358 as i32), ((b"Invalid PF Evt %u\0".as_ptr()) as *const u8), (((*(pf_msg)).pf_evt) as i32));
 };
            (*(pf_evt_str)) = ((b"PF Evt: Unknown\0".as_ptr()) as *mut u8);
        },
    }
    match (((((*(pf_msg)).pf_type) as i32)) as i128) {
        0 => '__kf_sw_2: {
            (*(pf_type_str)) = ((b"PF Type: faulting addr is NULL\0".as_ptr()) as *mut u8);
            break '__kf_sw_2;
        },
        1 => '__kf_sw_2: {
            (*(pf_type_str)) = ((b"PF Type: faulting addr out of bounds\0".as_ptr()) as *mut u8);
            break '__kf_sw_2;
        },
        2 => '__kf_sw_2: {
            (*(pf_type_str)) = ((b"PF Type: faulting addr within mapped region\0".as_ptr()) as *mut u8);
            break '__kf_sw_2;
        },
        _ => '__kf_sw_2: {
            { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_util_translate_pf_info_to_string\0".as_ptr()) as *const u8), (1373 as i32), ((b"Invalid PF Type %u\0".as_ptr()) as *const u8), (((*(pf_msg)).pf_type) as i32));
 };
            (*(pf_type_str)) = ((b"PF Type: Unknown\0".as_ptr()) as *mut u8);
        },
    }
    match (((((*(pf_msg)).pf_stage) as i32)) as i128) {
        0 => '__kf_sw_3: {
            (*(pf_stage_str)) = ((b"PF Stage: stage 1 (non-secure)\0".as_ptr()) as *mut u8);
            break '__kf_sw_3;
        },
        1 => '__kf_sw_3: {
            (*(pf_stage_str)) = ((b"PF Stage: stage 2 (secure)\0".as_ptr()) as *mut u8);
            break '__kf_sw_3;
        },
        _ => '__kf_sw_3: {
            { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_util_translate_pf_info_to_string\0".as_ptr()) as *const u8), (1385 as i32), ((b"Invalid PF Stage %u\0".as_ptr()) as *const u8), (((*(pf_msg)).pf_stage) as i32));
 };
            (*(pf_stage_str)) = ((b"PF Stage: Unknown\0".as_ptr()) as *mut u8);
        },
    }
}

// source line 1390
unsafe extern "C" fn cam_context_get_pf_evt(mut ctx: *mut cam_context, mut pf_context_info: *mut cam_context_pf_info, mut pf_msg: *mut cam_req_mgr_pf_err_msg, mut log_info: *mut u8, mut len: *mut u64, mut buf_size: u32) {
    if (((*(pf_context_info)).mem_type) != ((0 as u32))) {
        (*(pf_msg)).buf_hdl = (*(pf_context_info)).buf_hdl;
        (*(pf_msg)).offset = (*(pf_context_info)).offset;
        (*(pf_msg)).far_delta = (*(pf_context_info)).delta;
        (*(pf_msg)).req_id = (*(pf_context_info)).req_id;
        cam_print_to_buffer(log_info, ((buf_size) as u64), len, (((1 as i32)) as u32), (((19 as i32)) as u64), ((b"buf_hdl: 0x%x, offset: 0x%x, req_id: %llu, delta: 0x%llx\0".as_ptr()) as *const u8), (*(pf_msg)).buf_hdl, (*(pf_msg)).offset, (*(pf_msg)).req_id, (*(pf_msg)).far_delta);
        if (((*(pf_context_info)).mem_type) == ((((2 as i32)) as u32))) {
            (*(pf_msg)).patch_id = (((*(pf_context_info)).patch_idx) as u8);
            if ((((*(pf_context_info)).mem_flag) & ((((64 as i32)) as u32)))) != 0 {
                (*(pf_msg)).pf_evt = (((3 as i32)) as u8);
            } else {
                if ((((*(pf_context_info)).mem_flag) & ((((2048 as i32)) as u32)))) != 0 {
                    (*(pf_msg)).pf_evt = (((4 as i32)) as u8);
                } else {
                    (*(pf_msg)).pf_evt = (((2 as i32)) as u8);
                }
            }
            cam_print_to_buffer(log_info, ((buf_size) as u64), len, (((1 as i32)) as u32), (((19 as i32)) as u64), ((b"Faulted patch found in patch index: %u\0".as_ptr()) as *const u8), (((*(pf_msg)).patch_id) as i32));
        } else {
            (*(pf_msg)).pf_evt = (((1 as i32)) as u8);
        }
    } else {
        (*(pf_msg)).pf_evt = (0 as u8);
    }
}

// source line 1425
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_context_send_pf_evt(mut ctx: *mut cam_context, mut pf_args: *mut cam_hw_dump_pf_args) -> i32 {
    let mut req_msg: cam_req_mgr_message = { let mut __init: cam_req_mgr_message = core::mem::zeroed();
__init.session_hdl = (0 as i32);
__init };
    let mut pf_msg: *mut cam_req_mgr_pf_err_msg = (((&raw mut ((req_msg).u).pf_err_msg)) as *mut cam_req_mgr_pf_err_msg);
    let mut pf_context_info: *mut cam_context_pf_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context_pf_info);
    let mut pf_smmu_info: *mut cam_smmu_pf_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_pf_info);
    let mut log_info: [u8; 512] = core::mem::zeroed::<[u8; 512]>();
    let mut rc: i32 = (0 as i32);
    let mut buf_size: u64 = (0 as u64);
    let mut len: u64 = (0 as u64);
    let mut pf_evt_str: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut pf_type_str: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut pf_stage_str: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (!(!(pf_args).is_null())) {
        { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_send_pf_evt\0".as_ptr()) as *const u8), (1438 as i32), ((b"Invalid input PF args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    buf_size = (512u64);
    (*(pf_msg)).pf_evt = (0 as u8);
    pf_context_info = (((&raw mut (*(pf_args)).pf_context_info)) as *mut cam_context_pf_info);
    pf_smmu_info = (*(pf_args)).pf_smmu_info;
    if !(ctx).is_null() {
        (req_msg).session_hdl = (*(ctx)).session_hdl;
        (*(pf_msg)).device_hdl = (*(ctx)).dev_hdl;
        (*(pf_msg)).link_hdl = (*(ctx)).link_hdl;
        (*(pf_msg)).port_id = (*(pf_context_info)).resource_type;
        cam_print_to_buffer((((&raw mut (log_info))) as *mut u8), buf_size, (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((19 as i32)) as u64), ((b"Faulted ctx: [%s][%d] session_hdl: 0x%x, device_hdl: 0x%x, link_hdl: 0x%x, port_id: 0x%x\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, (req_msg).session_hdl, (*(pf_msg)).device_hdl, (*(pf_msg)).link_hdl, (*(pf_msg)).port_id);
        cam_context_get_pf_evt(ctx, pf_context_info, pf_msg, (((&raw mut (log_info))) as *mut u8), (((&raw mut (len))) as *mut u64), ((buf_size) as u32));
    } else {
        cam_print_to_buffer((((&raw mut (log_info))) as *mut u8), buf_size, (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((19 as i32)) as u64), ((b"Faulted ctx NOT found\0".as_ptr()) as *const u8));
    }
    if (((*(pf_smmu_info)).iova) == ((0 as u64))) {
        (*(pf_msg)).pf_type = (0 as u8);
    } else {
        if (*(pf_smmu_info)).in_map_region {
            (*(pf_msg)).pf_type = (((2 as i32)) as u8);
        } else {
            (*(pf_msg)).pf_type = (((1 as i32)) as u8);
        }
    }
    (*(pf_msg)).pf_stage = (((*(pf_smmu_info)).is_secure) as u8);
    (*(pf_msg)).bid = (((*(pf_smmu_info)).bid) as u8);
    (*(pf_msg)).pid = (((*(pf_smmu_info)).pid) as u8);
    (*(pf_msg)).mid = (((*(pf_smmu_info)).mid) as u16);
    cam_context_util_translate_pf_info_to_string(pf_msg, (((&raw mut (pf_evt_str))) as *mut *mut u8), (((&raw mut (pf_type_str))) as *mut *mut u8), (((&raw mut (pf_stage_str))) as *mut *mut u8));
    cam_print_to_buffer((((&raw mut (log_info))) as *mut u8), buf_size, (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((19 as i32)) as u64), ((b"%s, %s, %s\0".as_ptr()) as *const u8), pf_evt_str, pf_type_str, pf_stage_str);
    cam_print_to_buffer((((&raw mut (log_info))) as *mut u8), buf_size, (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((19 as i32)) as u64), ((b"bid: %u, pid: %u, mid: %u\0".as_ptr()) as *const u8), (((*(pf_msg)).bid) as i32), (((*(pf_msg)).pid) as i32), (((*(pf_msg)).mid) as i32));
    { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_send_pf_evt\0".as_ptr()) as *const u8), (1485 as i32), ((b"PF INFO: %s\0".as_ptr()) as *const u8), (((&raw mut (log_info))) as *mut u8));
 };
    rc = cam_req_mgr_notify_message((((&raw mut (req_msg))) as *mut cam_req_mgr_message), (((6 as i32)) as u32), (((134217728 as i32)) as u32));
    return rc;
}

// source line 1494
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_context_dump_pf_info_to_hw(mut ctx: *mut cam_context, mut pf_args: *mut cam_hw_dump_pf_args, mut pf_req_info: *mut cam_hw_mgr_pf_request_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut cmd_args: cam_hw_cmd_args = core::mem::zeroed::<cam_hw_cmd_args>();
    let mut pf_cmd_args: cam_hw_cmd_pf_args = core::mem::zeroed::<cam_hw_cmd_pf_args>();
    '__lbl_end: {
        rc = (0 as i32);
        if (!(!(ctx).is_null())) {
            { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_dump_pf_info_to_hw\0".as_ptr()) as *const u8), (1503 as i32), ((b"Invalid input params %pK \0".as_ptr()) as *const u8), ctx);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (!(!((*(ctx)).hw_mgr_intf).is_null())) {
            { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_dump_pf_info_to_hw\0".as_ptr()) as *const u8), (1510 as i32), ((b"[%s][%d] HW interface is not ready\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id);
 };
            rc = ((14 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if ((*((*(ctx)).hw_mgr_intf)).hw_cmd).is_some() {
            (pf_cmd_args).pf_args = pf_args;
            (pf_cmd_args).pf_req_info = pf_req_info;
            (cmd_args).ctxt_to_hw_map = (*(ctx)).ctxt_to_hw_map;
            (cmd_args).cmd_type = (((1 as i32)) as u32);
            ((cmd_args).u).pf_cmd_args = (((&raw mut (pf_cmd_args))) as *mut cam_hw_cmd_pf_args);
            (((*((*(ctx)).hw_mgr_intf)).hw_cmd).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (cmd_args))) as *mut cam_hw_cmd_args)) as *mut core::ffi::c_void));
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 1529
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_context_dump_hw_acq_info(mut ctx: *mut cam_context) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut cmd_args: cam_hw_cmd_args = core::mem::zeroed::<cam_hw_cmd_args>();
    '__lbl_end: {
        rc = (0 as i32);
        if (!(!(ctx).is_null())) {
            { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_dump_hw_acq_info\0".as_ptr()) as *const u8), (1535 as i32), ((b"Invalid input params\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (!(!((*(ctx)).hw_mgr_intf).is_null())) {
            { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_dump_hw_acq_info\0".as_ptr()) as *const u8), (1542 as i32), ((b"[%s][%d] HW interface is not ready\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id);
 };
            rc = ((14 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if ((*((*(ctx)).hw_mgr_intf)).hw_cmd).is_some() {
            (cmd_args).ctxt_to_hw_map = (*(ctx)).ctxt_to_hw_map;
            (cmd_args).cmd_type = (((5 as i32)) as u32);
            (((*((*(ctx)).hw_mgr_intf)).hw_cmd).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (cmd_args))) as *mut cam_hw_cmd_args)) as *mut core::ffi::c_void));
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 1558
unsafe extern "C" fn cam_context_dump_data_validaion(mut src: *mut core::ffi::c_void, mut dest: *mut core::ffi::c_void, mut base_len: u32, mut actual_len: u32, mut bytes_required: u32) -> i32 {
    if ((((base_len).wrapping_add(bytes_required))) >= (actual_len)) {
        { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_dump_data_validaion\0".as_ptr()) as *const u8), (1563 as i32), ((b"actual len %pK base len %pK\0".as_ptr()) as *const u8), actual_len, base_len);
 };
        return ((28 as i32)).wrapping_neg();
    }
    memcpy(dest, ((src) as *const core::ffi::c_void), ((bytes_required) as u64));
    return (0 as i32);
}

// source line 1570
unsafe extern "C" fn cam_context_stream_dump_validation(mut ctx: *mut cam_context, mut addr: *mut u64, mut local_len: u32, mut buf_len: u32) -> i32 {
    let mut stream_dump: cam_context_stream_dump = core::mem::zeroed::<cam_context_stream_dump>();
    (stream_dump).hw_mgr_ctx_id = (*(ctx)).hw_mgr_ctx_id;
    (stream_dump).dev_id = (((*(ctx)).dev_id) as u32);
    (stream_dump).dev_hdl = (((*(ctx)).dev_hdl) as u32);
    (stream_dump).link_hdl = (((*(ctx)).link_hdl) as u32);
    (stream_dump).session_hdl = (((*(ctx)).session_hdl) as u32);
    (stream_dump).refcount = refcount_read((((((&raw mut ((*(ctx)).refcount).refcount)) as *mut refcount_struct)) as *const refcount_struct));
    (stream_dump).last_flush_req = (*(ctx)).last_flush_req;
    (stream_dump).state = (*(ctx)).state;
    if (cam_context_dump_data_validaion((((((&raw mut (stream_dump))) as *mut cam_context_stream_dump)) as *mut core::ffi::c_void), ((addr) as *mut core::ffi::c_void), local_len, buf_len, (((32u64)) as u32))) != 0 {
        { cam_print_log((3 as i32), (19 as i32), (2 as i32), ((b"cam_context_stream_dump_validation\0".as_ptr()) as *const u8), (1586 as i32), ((b"failed to copy the stream info\0".as_ptr()) as *const u8));
 };
        return ((28 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1592
unsafe extern "C" fn cam_context_user_dump(mut ctx: *mut cam_context, mut dump_args: *mut cam_hw_dump_args) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut req_temp: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut hdr: *mut cam_context_dump_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context_dump_header);
    let mut dst: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut addr: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut start: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut buf_len: u64 = 0 as u64;
    let mut remain_len: u64 = 0 as u64;
    let mut cpu_addr: u64 = 0 as u64;
    let mut local_len: u32 = 0 as u32;
    '__lbl_cleanup: {
        rc = (0 as i32);
        req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
        if (((!(!(ctx).is_null()))) || ((!(!(dump_args).is_null())))) {
            { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_user_dump\0".as_ptr()) as *const u8), (1606 as i32), ((b"Invalid parameters %pK %pK\0".as_ptr()) as *const u8), ctx, dump_args);
 };
            return ((22 as i32)).wrapping_neg();
        }
        rc = cam_mem_get_cpu_buf((((*(dump_args)).buf_handle) as i32), (((&raw mut (cpu_addr))) as *mut u64), (((&raw mut (buf_len))) as *mut u64));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_user_dump\0".as_ptr()) as *const u8), (1615 as i32), ((b"Invalid hdl %u rc %d\0".as_ptr()) as *const u8), (*(dump_args)).buf_handle, rc);
 };
            return rc;
        }
        if (((*(dump_args)).offset) >= (buf_len)) {
            { cam_print_log((3 as i32), (19 as i32), (2 as i32), ((b"cam_context_user_dump\0".as_ptr()) as *const u8), (1621 as i32), ((b"dump buffer overshoot offset %zu len %zu\0".as_ptr()) as *const u8), (*(dump_args)).offset, buf_len);
 };
            cam_mem_put_cpu_buf((((*(dump_args)).buf_handle) as i32));
            return ((28 as i32)).wrapping_neg();
        }
        remain_len = ((buf_len).wrapping_sub((*(dump_args)).offset));
        if ((remain_len) < ((144u64))) {
            { cam_print_log((3 as i32), (19 as i32), (2 as i32), ((b"cam_context_user_dump\0".as_ptr()) as *const u8), (1631 as i32), ((b"No sufficient space in dump buffer for headers, remain buf size: %d, header size: %d\0".as_ptr()) as *const u8), remain_len, (144u64));
 };
            cam_mem_put_cpu_buf((((*(dump_args)).buf_handle) as i32));
            return ((28 as i32)).wrapping_neg();
        }
        dst = (((cpu_addr) as *mut u8)).wrapping_offset(((*(dump_args)).offset) as isize);
        hdr = ((dst) as *mut cam_context_dump_header);
        local_len = (((((*(dump_args)).offset).wrapping_add((144u64)))) as u32);
        scnprintf((((&raw mut (*(hdr)).tag)) as *mut u8), (((128 as i32)) as u64), ((b"%s_CTX_INFO:\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8));
        (*(hdr)).word_size = (((8u64)) as u32);
        addr = (((dst).wrapping_offset(((144u64)) as isize)) as *mut u64);
        start = addr;
        if (cam_context_stream_dump_validation(ctx, addr, local_len, ((buf_len) as u32))) != 0 {
            { cam_print_log((3 as i32), (19 as i32), (2 as i32), ((b"cam_context_user_dump\0".as_ptr()) as *const u8), (1646 as i32), ((b"%s_CTX_INFO failed to copy the stream info \0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8));
 };
            cam_mem_put_cpu_buf((((*(dump_args)).buf_handle) as i32));
            return ((28 as i32)).wrapping_neg();
        }
        addr = (((((addr) as *mut u8)).wrapping_offset(((32u64)) as isize)) as *mut u64);
        (*(hdr)).size = (((((((*(hdr)).word_size) as i64)).wrapping_mul(((((((addr) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u64>().max(1) as isize))) as i64)))) as u64);
        { let __lp = ((&raw mut (*(dump_args)).offset)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(hdr)).size).wrapping_add((144u64)))); *__lp = __nv; __nv };
        spin_lock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
        if (!((list_empty((((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head)) as *const list_head))) != 0)) {
            {
                { { let __v: *mut cam_ctx_request = { {
}
((((((((*((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut cam_ctx_request = req_temp; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req_temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(req)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                    {
                        i = (0 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as u32)) < ((*(req)).num_out_map_entries))) { break '__kf_loop_2; }
                            remain_len = ((buf_len).wrapping_sub((*(dump_args)).offset));
                            if ((remain_len) < ((144u64))) {
                                { cam_print_log((3 as i32), (19 as i32), (2 as i32), ((b"cam_context_user_dump\0".as_ptr()) as *const u8), (1664 as i32), ((b"No sufficient space in dump buffer for headers, remain buf size: %d, header size: %d\0".as_ptr()) as *const u8), remain_len, (144u64));
 };
                                rc = ((28 as i32)).wrapping_neg();
                                break '__lbl_cleanup;
                            }
                            dst = (((cpu_addr) as *mut u8)).wrapping_offset(((*(dump_args)).offset) as isize);
                            hdr = ((dst) as *mut cam_context_dump_header);
                            local_len = (((((*(dump_args)).offset).wrapping_add((144u64)))) as u32);
                            scnprintf((((&raw mut (*(hdr)).tag)) as *mut u8), (((128 as i32)) as u64), ((b"%s_OUT_FENCE_REQUEST_APPLIED.%d.%pad.%d:\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), ((*((*(req)).out_map_entries).wrapping_offset((i) as isize))).resource_handle, (((&raw mut ((*((*(req)).out_map_entries).wrapping_offset((i) as isize))).image_buf_addr)) as *mut [u64; 3]), ((*((*(req)).out_map_entries).wrapping_offset((i) as isize))).sync_id);
                            (*(hdr)).word_size = (((8u64)) as u32);
                            addr = (((dst).wrapping_offset(((144u64)) as isize)) as *mut u64);
                            start = addr;
                            if (cam_context_dump_data_validaion((((((&raw mut (*(req)).request_id)) as *mut u64)) as *mut core::ffi::c_void), ((addr) as *mut core::ffi::c_void), local_len, ((buf_len) as u32), (((8u64)) as u32))) != 0 {
                                { cam_print_log((3 as i32), (19 as i32), (2 as i32), ((b"cam_context_user_dump\0".as_ptr()) as *const u8), (1686 as i32), ((b"%s_CTX_INFO waiting_req: failed to copy the request info\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8));
 };
                                break '__lbl_cleanup;
                            }
                            addr = (((((addr) as *mut u8)).wrapping_offset(((8u64)) as isize)) as *mut u64);
                            (*(hdr)).size = (((((((*(hdr)).word_size) as i64)).wrapping_mul(((((((addr) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u64>().max(1) as isize))) as i64)))) as u64);
                            { let __lp = ((&raw mut (*(dump_args)).offset)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(hdr)).size).wrapping_add((144u64)))); *__lp = __nv; __nv };
                        }
                    }
                }
            }
        }
        if (!((list_empty((((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head)) as *const list_head))) != 0)) {
            {
                { { let __v: *mut cam_ctx_request = { {
}
((((((((*((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } };
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { { let __v: *mut cam_ctx_request = req_temp; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req_temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(req)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
                    {
                        i = (0 as i32);
                        let mut __kf_first_4: bool = true;
                        '__kf_loop_4: loop {
                            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as u32)) < ((*(req)).num_out_map_entries))) { break '__kf_loop_4; }
                            remain_len = ((buf_len).wrapping_sub((*(dump_args)).offset));
                            if ((remain_len) < ((144u64))) {
                                { cam_print_log((3 as i32), (19 as i32), (2 as i32), ((b"cam_context_user_dump\0".as_ptr()) as *const u8), (1706 as i32), ((b"No sufficient space in dump buffer for headers, remain buf size: %d, header size: %d\0".as_ptr()) as *const u8), remain_len, (144u64));
 };
                                rc = ((28 as i32)).wrapping_neg();
                                break '__lbl_cleanup;
                            }
                            dst = (((cpu_addr) as *mut u8)).wrapping_offset(((*(dump_args)).offset) as isize);
                            hdr = ((dst) as *mut cam_context_dump_header);
                            local_len = (((((*(dump_args)).offset).wrapping_add((144u64)))) as u32);
                            scnprintf((((&raw mut (*(hdr)).tag)) as *mut u8), (((128 as i32)) as u64), ((b"%s_OUT_FENCE_REQUEST_PENDING.%d.%pad.%d:\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), ((*((*(req)).out_map_entries).wrapping_offset((i) as isize))).resource_handle, (((&raw mut ((*((*(req)).out_map_entries).wrapping_offset((i) as isize))).image_buf_addr)) as *mut [u64; 3]), ((*((*(req)).out_map_entries).wrapping_offset((i) as isize))).sync_id);
                            (*(hdr)).word_size = (((8u64)) as u32);
                            addr = (((dst).wrapping_offset(((144u64)) as isize)) as *mut u64);
                            start = addr;
                            if (cam_context_dump_data_validaion((((((&raw mut (*(req)).request_id)) as *mut u64)) as *mut core::ffi::c_void), ((addr) as *mut core::ffi::c_void), local_len, ((buf_len) as u32), (((8u64)) as u32))) != 0 {
                                { cam_print_log((3 as i32), (19 as i32), (2 as i32), ((b"cam_context_user_dump\0".as_ptr()) as *const u8), (1728 as i32), ((b"%s_CTX_INFO pending_req: failed to copy the request info\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8));
 };
                                break '__lbl_cleanup;
                            }
                            addr = (((((addr) as *mut u8)).wrapping_offset(((8u64)) as isize)) as *mut u64);
                            (*(hdr)).size = (((((((*(hdr)).word_size) as i64)).wrapping_mul(((((((addr) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u64>().max(1) as isize))) as i64)))) as u64);
                            { let __lp = ((&raw mut (*(dump_args)).offset)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(hdr)).size).wrapping_add((144u64)))); *__lp = __nv; __nv };
                        }
                    }
                }
            }
        }
        if (!((list_empty((((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0)) {
            {
                { { let __v: *mut cam_ctx_request = { {
}
((((((((*((((&raw mut (*(ctx)).active_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } };
                let mut __kf_first_5: bool = true;
                '__kf_loop_5: loop {
                    if __kf_first_5 { __kf_first_5 = false; } else { { { let __v: *mut cam_ctx_request = req_temp; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req_temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(req)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_5; }
                    {
                        i = (0 as i32);
                        let mut __kf_first_6: bool = true;
                        '__kf_loop_6: loop {
                            if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as u32)) < ((*(req)).num_out_map_entries))) { break '__kf_loop_6; }
                            remain_len = ((buf_len).wrapping_sub((*(dump_args)).offset));
                            if ((remain_len) < ((144u64))) {
                                { cam_print_log((3 as i32), (19 as i32), (2 as i32), ((b"cam_context_user_dump\0".as_ptr()) as *const u8), (1748 as i32), ((b"No sufficient space in dump buffer for headers, remain buf size: %d, header size: %d\0".as_ptr()) as *const u8), remain_len, (144u64));
 };
                                rc = ((28 as i32)).wrapping_neg();
                                break '__lbl_cleanup;
                            }
                            dst = (((cpu_addr) as *mut u8)).wrapping_offset(((*(dump_args)).offset) as isize);
                            hdr = ((dst) as *mut cam_context_dump_header);
                            local_len = (((((*(dump_args)).offset).wrapping_add((144u64)))) as u32);
                            scnprintf((((&raw mut (*(hdr)).tag)) as *mut u8), (((128 as i32)) as u64), ((b"%s_OUT_FENCE_REQUEST_ACTIVE.%d.%pad.%d:\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), ((*((*(req)).out_map_entries).wrapping_offset((i) as isize))).resource_handle, (((&raw mut ((*((*(req)).out_map_entries).wrapping_offset((i) as isize))).image_buf_addr)) as *mut [u64; 3]), ((*((*(req)).out_map_entries).wrapping_offset((i) as isize))).sync_id);
                            (*(hdr)).word_size = (((8u64)) as u32);
                            addr = (((dst).wrapping_offset(((144u64)) as isize)) as *mut u64);
                            start = addr;
                            if (cam_context_dump_data_validaion((((((&raw mut (*(req)).request_id)) as *mut u64)) as *mut core::ffi::c_void), ((addr) as *mut core::ffi::c_void), local_len, ((buf_len) as u32), (((8u64)) as u32))) != 0 {
                                { cam_print_log((3 as i32), (19 as i32), (2 as i32), ((b"cam_context_user_dump\0".as_ptr()) as *const u8), (1770 as i32), ((b"%s_CTX_INFO active_req: failed to copy the request info\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8));
 };
                                break '__lbl_cleanup;
                            }
                            addr = (((((addr) as *mut u8)).wrapping_offset(((8u64)) as isize)) as *mut u64);
                            (*(hdr)).size = (((((((*(hdr)).word_size) as i64)).wrapping_mul(((((((addr) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u64>().max(1) as isize))) as i64)))) as u64);
                            { let __lp = ((&raw mut (*(dump_args)).offset)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(hdr)).size).wrapping_add((144u64)))); *__lp = __nv; __nv };
                        }
                    }
                }
            }
        }
    } // label: cleanup
    spin_unlock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
    cam_mem_put_cpu_buf((((*(dump_args)).buf_handle) as i32));
    return rc;
    0 as i32
}

// source line 1787
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_context_dump_dev_to_hw(mut ctx: *mut cam_context, mut cmd: *mut cam_dump_req_cmd) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut dump_args: cam_hw_dump_args = core::mem::zeroed::<cam_hw_dump_args>();
    if (((!(!(ctx).is_null()))) || ((!(!(cmd).is_null())))) {
        { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_dump_dev_to_hw\0".as_ptr()) as *const u8), (1794 as i32), ((b"Invalid input params %pK %pK\0".as_ptr()) as *const u8), ctx, cmd);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*(ctx)).hw_mgr_intf).is_null())) {
        { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_dump_dev_to_hw\0".as_ptr()) as *const u8), (1799 as i32), ((b"[%s][%d] HW interface is not ready\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id);
 };
        return ((14 as i32)).wrapping_neg();
    }
    if ((*((*(ctx)).hw_mgr_intf)).hw_dump).is_some() {
        (dump_args).ctxt_to_hw_map = (*(ctx)).ctxt_to_hw_map;
        (dump_args).buf_handle = (*(cmd)).buf_handle;
        (dump_args).offset = (*(cmd)).offset;
        (dump_args).request_id = (*(cmd)).issue_req_id;
        (dump_args).error_type = (*(cmd)).error_type;
        rc = cam_context_user_dump(ctx, (((&raw mut (dump_args))) as *mut cam_hw_dump_args));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_dump_dev_to_hw\0".as_ptr()) as *const u8), (1813 as i32), ((b"[%s][%d] handle[%u] failed\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, (dump_args).buf_handle);
 };
            return rc;
        }
        rc = (((*((*(ctx)).hw_mgr_intf)).hw_dump).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (dump_args))) as *mut cam_hw_dump_args)) as *mut core::ffi::c_void));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_dump_dev_to_hw\0".as_ptr()) as *const u8), (1822 as i32), ((b"[%s][%d] handle[%u] failed\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, (dump_args).buf_handle);
 };
            return rc;
        }
        if (((dump_args).offset) > ((*(cmd)).offset)) {
            (*(cmd)).offset = (dump_args).offset;
        }
    } else {
        { if core::hint::unlikely((((((debug_mdl) & ((524288 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (19 as i32), (4 as i32), ((b"cam_context_dump_dev_to_hw\0".as_ptr()) as *const u8), (1831 as i32), ((b"%s hw dump not registered\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8));
 };
}
 };
    }
    return rc;
}

// source line 1836
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_context_parse_config_cmd(mut ctx: *mut cam_context, mut cmd: *mut cam_config_dev_cmd, mut packet: *mut *mut cam_packet) -> u64 {
    let mut len: u64 = 0 as u64;
    let mut packet_addr: u64 = 0 as u64;
    let mut rc: i32 = 0 as i32;
    let mut packet_u: *mut cam_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
    let mut packet_len: u64 = 0 as u64;
    '__lbl_err: {
        '__lbl_put_cpu_buf: {
            rc = (0 as i32);
            packet_len = (0 as u64);
            if (((((!(!(ctx).is_null()))) || ((!(!(cmd).is_null()))))) || ((!(!(packet).is_null())))) {
                { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_parse_config_cmd\0".as_ptr()) as *const u8), (1846 as i32), ((b"invalid args\0".as_ptr()) as *const u8));
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_err;
            }
            rc = cam_mem_get_cpu_buf((((*(cmd)).packet_handle) as i32), (((&raw mut (packet_addr))) as *mut u64), (((&raw mut (len))) as *mut u64));
            if ((rc) != ((0 as i32))) {
                { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_parse_config_cmd\0".as_ptr()) as *const u8), (1856 as i32), ((b"[%s][%d] Can not get packet address for handle:%llx\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, (*(cmd)).packet_handle);
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_err;
            }
            if ((((len) < ((64u64)))) || ((((*(cmd)).offset) >= (((len).wrapping_sub((64u64))))))) {
                { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_parse_config_cmd\0".as_ptr()) as *const u8), (1864 as i32), ((b"invalid buff length: %zu or offset: %zu\0".as_ptr()) as *const u8), len, (*(cmd)).offset);
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_put_cpu_buf;
            }
            packet_u = (((((packet_addr) as *mut u8)).wrapping_offset(((((*(cmd)).offset) as u32)) as isize)) as *mut cam_packet);
            if IS_ERR_OR_NULL(((packet_u) as *const core::ffi::c_void)) {
                rc = ((__kforge_ptr_err(((packet_u) as *const core::ffi::c_void))) as i32);
                break '__lbl_put_cpu_buf;
            }
            packet_len = ((len).wrapping_sub((*(cmd)).offset));
            rc = cam_packet_util_copy_pkt_to_kmd(packet_u, packet, packet_len);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_parse_config_cmd\0".as_ptr()) as *const u8), (1878 as i32), ((b"Copying packet to KMD failed\0".as_ptr()) as *const u8));
 };
                break '__lbl_put_cpu_buf;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((524288 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (19 as i32), (4 as i32), ((b"cam_context_parse_config_cmd\0".as_ptr()) as *const u8), (1885 as i32), ((b"handle:%llx, addr:0x%zx, offset:%0xllx, len:%zu, req:%llu, size:%u, opcode:0x%x\0".as_ptr()) as *const u8), (*(cmd)).packet_handle, packet_addr, (*(cmd)).offset, len, ((*((*(packet)))).header).request_id, ((*((*(packet)))).header).size, ((*((*(packet)))).header).op_code);
 };
}
 };
            cam_mem_put_cpu_buf((((*(cmd)).packet_handle) as i32));
            return packet_len;
        } // label: put_cpu_buf
        if !(cmd).is_null() {
            cam_mem_put_cpu_buf((((*(cmd)).packet_handle) as i32));
        }
    } // label: err
    if !(packet).is_null() {
        (*(packet)) = ((__kforge_err_ptr((((rc) as i64)) as i64)) as *mut cam_packet);
    }
    return (0 as u64);
    0 as u64
}

// source line 1899
unsafe extern "C" fn __cam_context_req_mini_dump(mut req: *mut cam_ctx_request, mut start_addr: *mut u8, mut end_addr: *mut u8, mut bytes_updated: *mut u64) {
    let mut req_md: *mut cam_hw_req_mini_dump = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_req_mini_dump);
    let mut io_cfg: *mut cam_buf_io_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg);
    let mut packet: *mut cam_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
    let mut bytes_written: u64 = 0 as u64;
    let mut bytes_required: u64 = 0 as u64;
    '__lbl_end: {
        packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
        bytes_written = (0 as u64);
        bytes_required = (0 as u64);
        bytes_required = (48u64);
        if ((((start_addr).wrapping_offset((bytes_written) as isize)).wrapping_offset((bytes_required) as isize)) > (end_addr)) {
            break '__lbl_end;
        }
        req_md = ((start_addr) as *mut cam_hw_req_mini_dump);
        (*(req_md)).num_fence_map_in = (((*(req)).num_in_map_entries) as u16);
        (*(req_md)).num_fence_map_out = (((*(req)).num_out_map_entries) as u16);
        (*(req_md)).num_in_acked = ((atomic_read((((((&raw mut (*(req)).num_in_acked)) as *mut atomic_t)) as *const atomic_t))) as u16);
        (*(req_md)).num_out_acked = (((*(req)).num_out_acked) as u16);
        (*(req_md)).request_id = (*(req)).request_id;
        { let __old = bytes_written; let __nv = __old.wrapping_add(bytes_required); bytes_written = __nv; __nv };
        if ((*(req)).num_out_map_entries) != 0 {
            bytes_required = (((48u64)).wrapping_mul((((*(req)).num_out_map_entries) as u64)));
            if ((((start_addr).wrapping_offset((bytes_written) as isize)).wrapping_offset((bytes_required) as isize)) > (end_addr)) {
                break '__lbl_end;
            }
            (*(req_md)).fence_map_out = (((start_addr).wrapping_offset((bytes_written) as isize)) as *mut cam_hw_fence_map_entry);
            memcpy((((*(req_md)).fence_map_out) as *mut core::ffi::c_void), (((*(req)).out_map_entries) as *const core::ffi::c_void), bytes_required);
            (*(req_md)).num_fence_map_out = (((*(req)).num_out_map_entries) as u16);
            { let __old = bytes_written; let __nv = __old.wrapping_add(bytes_required); bytes_written = __nv; __nv };
        }
        if ((*(req)).num_in_map_entries) != 0 {
            bytes_required = (((48u64)).wrapping_mul((((*(req)).num_in_map_entries) as u64)));
            if ((((start_addr).wrapping_offset((bytes_written) as isize)).wrapping_offset((bytes_required) as isize)) > (end_addr)) {
                break '__lbl_end;
            }
            (*(req_md)).fence_map_in = (((start_addr).wrapping_offset((bytes_written) as isize)) as *mut cam_hw_fence_map_entry);
            memcpy((((*(req_md)).fence_map_in) as *mut core::ffi::c_void), (((*(req)).in_map_entries) as *const core::ffi::c_void), bytes_required);
            (*(req_md)).num_fence_map_in = (((*(req)).num_in_map_entries) as u16);
            { let __old = bytes_written; let __nv = __old.wrapping_add(bytes_required); bytes_written = __nv; __nv };
        }
        packet = (((*(req)).packet) as *mut cam_packet);
        if ((!(packet).is_null()) && (((*(packet)).num_io_configs) != 0)) {
            bytes_required = (((((*(packet)).num_io_configs) as u64)).wrapping_mul((256u64)));
            if ((((start_addr).wrapping_offset((bytes_written) as isize)).wrapping_offset((bytes_required) as isize)) > (end_addr)) {
                break '__lbl_end;
            }
            io_cfg = (((((((cam_packet::__fld_ptr_payload_flex(((packet) as *mut cam_packet))) as *mut [u64; 0])) as *mut u32)).wrapping_offset(({ let __a: u32 = (*(packet)).io_configs_offset; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize)) as *mut cam_buf_io_cfg);
            (*(req_md)).io_cfg = (((start_addr).wrapping_offset((bytes_written) as isize)) as *mut cam_buf_io_cfg);
            memcpy((((*(req_md)).io_cfg) as *mut core::ffi::c_void), ((io_cfg) as *const core::ffi::c_void), bytes_required);
            { let __old = bytes_written; let __nv = __old.wrapping_add(bytes_required); bytes_written = __nv; __nv };
            (*(req_md)).num_io_cfg = (((*(packet)).num_io_configs) as u16);
        }
    } // label: end
    (*(bytes_updated)) = bytes_written;
}

// source line 1966
unsafe extern "C" fn cam_context_apply_buf_done_err_injection(mut ctx: *mut cam_context, mut inject_evt: *mut cam_common_evt_inject_data) -> i32 {
    let mut buf_done_data: cam_hw_done_event_data = { let mut __init: cam_hw_done_event_data = core::mem::zeroed();
__init.num_handles = (0 as u32);
__init };
    let mut rc: i32 = 0 as i32;
    (buf_done_data).request_id = (*((*(inject_evt)).evt_params)).req_id;
    (buf_done_data).evt_param = (((*((*(inject_evt)).evt_params)).u).buf_err_evt).sync_error;
    rc = cam_context_buf_done_from_hw(ctx, (((((&raw mut (buf_done_data))) as *mut cam_hw_done_event_data)) as *mut core::ffi::c_void), (((1 as i32)) as u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_apply_buf_done_err_injection\0".as_ptr()) as *const u8), (1979 as i32), ((b"Fail to apply buf done error injection with req id: %llu ctx id: %u rc: %d\0".as_ptr()) as *const u8), (buf_done_data).request_id, (*(ctx)).ctx_id, rc);
 };
    }
    return rc;
}

// source line 1984
unsafe extern "C" fn cam_context_apply_pf_evt_injection(mut ctx: *mut cam_context, mut evt_params: *mut cam_hw_inject_evt_param) -> i32 {
    let mut pf_args: cam_hw_dump_pf_args = { let mut __init: cam_hw_dump_pf_args = core::mem::zeroed();
__init.pf_smmu_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_pf_info);
__init };
    let mut pf_info: cam_smmu_pf_info = { let mut __init: cam_smmu_pf_info = core::mem::zeroed();
__init.domain = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iommu_domain);
__init };
    let mut rc: i32 = 0 as i32;
    ((pf_args).pf_context_info).req_id = (*(evt_params)).req_id;
    ((pf_args).pf_context_info).ctx_found = (((((*(evt_params)).u).evt_notify).u).pf_evt_params).ctx_found;
    (pf_args).pf_smmu_info = (((&raw mut (pf_info))) as *mut cam_smmu_pf_info);
    rc = cam_context_send_pf_evt(ctx, (((&raw mut (pf_args))) as *mut cam_hw_dump_pf_args));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_apply_pf_evt_injection\0".as_ptr()) as *const u8), (1999 as i32), ((b"Fail to apply Page Fault event injection with req id: %llu ctx id: %u rc: %d\0".as_ptr()) as *const u8), (*(evt_params)).req_id, (*(ctx)).ctx_id, rc);
 };
    }
    return rc;
}

// source line 2004
unsafe extern "C" fn cam_context_apply_node_event_injection(mut ctx: *mut cam_context, mut evt_params: *mut cam_hw_inject_evt_param) -> i32 {
    let mut node_evt_params: *mut cam_hw_inject_node_evt_param = (((&raw mut ((((*(evt_params)).u).evt_notify).u).node_evt_params)) as *mut cam_hw_inject_node_evt_param);
    let mut req_msg: cam_req_mgr_message = { let mut __init: cam_req_mgr_message = core::mem::zeroed();
__init.session_hdl = (0 as i32);
__init };
    let mut rc: i32 = 0 as i32;
    (((req_msg).u).node_msg).request_id = (*(evt_params)).req_id;
    (((req_msg).u).node_msg).link_hdl = (*(ctx)).link_hdl;
    (((req_msg).u).node_msg).device_hdl = (*(ctx)).dev_hdl;
    (((req_msg).u).node_msg).event_type = (*(node_evt_params)).event_type;
    (((req_msg).u).node_msg).event_cause = (*(node_evt_params)).event_cause;
    (req_msg).session_hdl = (*(ctx)).session_hdl;
    rc = cam_req_mgr_notify_message((((&raw mut (req_msg))) as *mut cam_req_mgr_message), (((1 as i32)) as u32), (((134217728 as i32)) as u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_apply_node_event_injection\0".as_ptr()) as *const u8), (2024 as i32), ((b"Fail to apply error event injection with req id: %llu ctx id: %u rc: %d\0".as_ptr()) as *const u8), (*(evt_params)).req_id, (*(ctx)).ctx_id, rc);
 };
    }
    return rc;
}

// source line 2029
unsafe extern "C" fn cam_context_apply_error_event_injection(mut ctx: *mut cam_context, mut evt_params: *mut cam_hw_inject_evt_param) -> i32 {
    let mut err_evt_params: *mut cam_hw_inject_err_evt_param = (((&raw mut ((((*(evt_params)).u).evt_notify).u).err_evt_params)) as *mut cam_hw_inject_err_evt_param);
    let mut req_msg: cam_req_mgr_message = { let mut __init: cam_req_mgr_message = core::mem::zeroed();
__init.session_hdl = (0 as i32);
__init };
    let mut rc: i32 = 0 as i32;
    (((req_msg).u).err_msg).device_hdl = (*(ctx)).dev_hdl;
    (((req_msg).u).err_msg).error_type = (*(err_evt_params)).err_type;
    (((req_msg).u).err_msg).link_hdl = (*(ctx)).link_hdl;
    (((req_msg).u).err_msg).request_id = (((*(evt_params)).req_id) as u32);
    (((req_msg).u).err_msg).resource_size = (0 as u32);
    (((req_msg).u).err_msg).error_code = (*(err_evt_params)).err_code;
    (req_msg).session_hdl = (*(ctx)).session_hdl;
    rc = cam_req_mgr_notify_message((((&raw mut (req_msg))) as *mut cam_req_mgr_message), (((1 as i32)) as u32), (((134217728 as i32)) as u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_apply_error_event_injection\0".as_ptr()) as *const u8), (2050 as i32), ((b"Fail to apply V4L2 Node event injection with req id: %llu ctx id: %u rc: %d\0".as_ptr()) as *const u8), (*(evt_params)).req_id, (*(ctx)).ctx_id, rc);
 };
    }
    return rc;
}

// source line 2055
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_context_apply_evt_injection(mut ctx: *mut cam_context, mut inject_evt_arg: *mut core::ffi::c_void) -> i32 {
    let mut inject_evt: *mut cam_common_evt_inject_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_common_evt_inject_data);
    let mut evt_params: *mut cam_hw_inject_evt_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_inject_evt_param);
    let mut evt_notify_type: u32 = 0 as u32;
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    if (((!(!(ctx).is_null()))) || ((!(!(inject_evt_arg).is_null())))) {
        { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_apply_evt_injection\0".as_ptr()) as *const u8), (2064 as i32), ((b"Invalid parameters ctx %s inject evt args %s\0".as_ptr()) as *const u8), (if !(ctx).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }), (if !(inject_evt_arg).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }));
 };
        return ((22 as i32)).wrapping_neg();
    }
    inject_evt = ((inject_evt_arg) as *mut cam_common_evt_inject_data);
    evt_params = (*(inject_evt)).evt_params;
    match (((((*(evt_params)).inject_id) as i32)) as i128) {
        0 => '__kf_sw_1: {
            rc = cam_context_apply_buf_done_err_injection(ctx, inject_evt);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            evt_notify_type = (((*(evt_params)).u).evt_notify).evt_notify_type;
            match ((evt_notify_type) as i128) {
                1 => '__kf_sw_2: {
                    rc = cam_context_apply_error_event_injection(ctx, evt_params);
                    break '__kf_sw_2;
                },
                6 => '__kf_sw_2: {
                    rc = cam_context_apply_pf_evt_injection(ctx, evt_params);
                    break '__kf_sw_2;
                },
                4 => '__kf_sw_2: {
                    rc = cam_context_apply_node_event_injection(ctx, evt_params);
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_apply_evt_injection\0".as_ptr()) as *const u8), (2088 as i32), ((b"Invalid notify type %u\0".as_ptr()) as *const u8), evt_notify_type);
 };
                },
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_apply_evt_injection\0".as_ptr()) as *const u8), (2092 as i32), ((b"Invalid inject id %u\0".as_ptr()) as *const u8), (((*(evt_params)).inject_id) as i32));
 };
        },
    }
    return rc;
}

// source line 2098
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_context_mini_dump(mut ctx: *mut cam_context, mut args: *mut core::ffi::c_void) -> i32 {
    let mut md: *mut cam_hw_mini_dump_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_mini_dump_info);
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut req_temp: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut md_args: *mut cam_hw_mini_dump_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_mini_dump_args);
    let mut start_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut end_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut bytes_written: u64 = 0 as u64;
    let mut bytes_updated: u64 = 0 as u64;
    '__lbl_end: {
        bytes_written = (0 as u64);
        bytes_updated = (0 as u64);
        if (((!(!(ctx).is_null()))) || ((!(!(args).is_null())))) {
            { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_mini_dump\0".as_ptr()) as *const u8), (2109 as i32), ((b"invalid params\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        md_args = ((args) as *mut cam_hw_mini_dump_args);
        if (((*(md_args)).len) < ((96u64))) {
            (*(md_args)).bytes_written = (0 as u64);
            { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"cam_context_mini_dump\0".as_ptr()) as *const u8), (2117 as i32), ((b"Insufficient len %lu, bytes_written %lu\0".as_ptr()) as *const u8), (*(md_args)).len, (*(md_args)).bytes_written);
 };
            return (0 as i32);
        }
        start_addr = (((*(md_args)).start_addr) as *mut u8);
        end_addr = (start_addr).wrapping_offset(((*(md_args)).len) as isize);
        md = (((*(md_args)).start_addr) as *mut cam_hw_mini_dump_info);
        (*(md)).ctx_id = (*(ctx)).ctx_id;
        (*(md)).last_flush_req = (*(ctx)).last_flush_req;
        (*(md)).hw_mgr_ctx_id = (((*(ctx)).hw_mgr_ctx_id) as u8);
        (*(md)).dev_id = (*(ctx)).dev_id;
        (*(md)).link_hdl = (*(ctx)).link_hdl;
        (*(md)).state = (((*(ctx)).state) as u8);
        (*(md)).session_hdl = (*(ctx)).session_hdl;
        (*(md)).dev_hdl = (*(ctx)).dev_hdl;
        scnprintf((((&raw mut (*(md)).name)) as *mut u8), (((20 as i32)) as u64), (((((&raw mut (*(ctx)).dev_name)) as *mut u8)) as *const u8));
        { let __old = bytes_written; let __nv = __old.wrapping_add((96u64)); bytes_written = __nv; __nv };
        if (!((list_empty((((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0)) {
            (*(md)).active_list = (((start_addr).wrapping_offset((bytes_written) as isize)) as *mut cam_hw_req_mini_dump);
            {
                { { let __v: *mut cam_ctx_request = { {
}
((((((((*((((&raw mut (*(ctx)).active_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut cam_ctx_request = req_temp; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req_temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(req)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                    bytes_updated = (0 as u64);
                    __cam_context_req_mini_dump(req, (((((((*(md)).active_list).wrapping_offset(({ let __lp = ((&raw mut (*(md)).active_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize))) as *mut cam_hw_req_mini_dump)) as *mut u8), end_addr, (((&raw mut (bytes_updated))) as *mut u64));
                    if ((((start_addr).wrapping_offset((bytes_written) as isize)).wrapping_offset((bytes_updated) as isize)) >= (end_addr)) {
                        break '__lbl_end;
                    }
                    { let __old = bytes_written; let __nv = __old.wrapping_add(bytes_updated); bytes_written = __nv; __nv };
                }
            }
        }
        if (!((list_empty((((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head)) as *const list_head))) != 0)) {
            (*(md)).wait_list = (((start_addr).wrapping_offset((bytes_written) as isize)) as *mut cam_hw_req_mini_dump);
            {
                { { let __v: *mut cam_ctx_request = { {
}
((((((((*((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut cam_ctx_request = req_temp; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req_temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(req)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    bytes_updated = (0 as u64);
                    __cam_context_req_mini_dump(req, (((((((*(md)).wait_list).wrapping_offset(({ let __lp = ((&raw mut (*(md)).wait_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize))) as *mut cam_hw_req_mini_dump)) as *mut u8), end_addr, (((&raw mut (bytes_updated))) as *mut u64));
                    if ((((start_addr).wrapping_offset((bytes_written) as isize)).wrapping_offset((bytes_updated) as isize)) >= (end_addr)) {
                        break '__lbl_end;
                    }
                    { let __old = bytes_written; let __nv = __old.wrapping_add(bytes_updated); bytes_written = __nv; __nv };
                }
            }
        }
        if (!((list_empty((((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head)) as *const list_head))) != 0)) {
            (*(md)).pending_list = (((start_addr).wrapping_offset((bytes_written) as isize)) as *mut cam_hw_req_mini_dump);
            {
                { { let __v: *mut cam_ctx_request = { {
}
((((((((*((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } };
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { { let __v: *mut cam_ctx_request = req_temp; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req_temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(req)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
                    bytes_updated = (0 as u64);
                    __cam_context_req_mini_dump(req, (((((((*(md)).pending_list).wrapping_offset(({ let __lp = ((&raw mut (*(md)).pending_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize))) as *mut cam_hw_req_mini_dump)) as *mut u8), end_addr, (((&raw mut (bytes_updated))) as *mut u64));
                    if ((((start_addr).wrapping_offset((bytes_written) as isize)).wrapping_offset((bytes_updated) as isize)) >= (end_addr)) {
                        break '__lbl_end;
                    }
                    { let __old = bytes_written; let __nv = __old.wrapping_add(bytes_updated); bytes_written = __nv; __nv };
                }
            }
        }
    } // label: end
    (*(md_args)).bytes_written = bytes_written;
    { cam_print_log((3 as i32), (19 as i32), (3 as i32), ((b"cam_context_mini_dump\0".as_ptr()) as *const u8), (2178 as i32), ((b"Ctx %s bytes_written %lu\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(md_args)).bytes_written);
 };
    return (0 as i32);
    0 as i32
}

