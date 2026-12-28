// ===========================================================================
// LAYER 1: Module Core Logic — cam_irq_controller
// Source: qcom/opensource/camera-kernel/drivers/cam_isp/isp_hw_mgr/hw_utils/irq_controller/cam_irq_controller.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 185
#[inline(always)]
unsafe extern "C" fn cam_irq_controller_lock_init(mut controller: *mut cam_irq_controller) {
    {
        spinlock_check((((&raw mut (*(controller)).lock)) as *mut spinlock));
        (*((((&raw mut (*(controller)).lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
}

// source line 190
#[inline(always)]
unsafe extern "C" fn cam_irq_controller_lock_irqsave(mut controller: *mut cam_irq_controller) -> u64 {
    let mut flags: u64 = (0 as u64);
    if (!((((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0)) {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(controller)).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    return flags;
}

// source line 201
#[inline(always)]
unsafe extern "C" fn cam_irq_controller_unlock_irqrestore(mut controller: *mut cam_irq_controller, mut flags: u64) {
    if (!((((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0)) {
        spin_unlock_irqrestore((((&raw mut (*(controller)).lock)) as *mut spinlock), flags);
    }
}

// source line 208
#[inline(always)]
unsafe extern "C" fn cam_irq_controller_lock(mut controller: *mut cam_irq_controller) {
    spin_lock((((&raw mut (*(controller)).lock)) as *mut spinlock));
}

// source line 213
#[inline(always)]
unsafe extern "C" fn cam_irq_controller_unlock(mut controller: *mut cam_irq_controller) {
    spin_unlock((((&raw mut (*(controller)).lock)) as *mut spinlock));
}

// source line 219
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_irq_controller_unregister_dependent(mut primary_controller: *mut core::ffi::c_void, mut secondary_controller: *mut core::ffi::c_void) -> i32 {
    let mut ctrl_primary: *mut cam_irq_controller = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_controller);
    let mut ctrl_secondary: *mut cam_irq_controller = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_controller);
    let mut i: i32 = 0 as i32;
    let mut dep_idx: i32 = 0 as i32;
    if (((!(!(primary_controller).is_null()))) || ((!(!(secondary_controller).is_null())))) {
        { cam_print_log((3 as i32), (23 as i32), (1 as i32), ((b"cam_irq_controller_unregister_dependent\0".as_ptr()) as *const u8), (226 as i32), ((b"invalid args: %pK, %pK\0".as_ptr()) as *const u8), primary_controller, secondary_controller);
 };
        return ((22 as i32)).wrapping_neg();
    }
    ctrl_primary = ((primary_controller) as *mut cam_irq_controller);
    ctrl_secondary = ((secondary_controller) as *mut cam_irq_controller);
    dep_idx = (*(ctrl_secondary)).parent_bitmap_idx;
    if ((((dep_idx) == (((1 as i32)).wrapping_neg()))) || (((dep_idx) == ((13 as i32))))) {
        { cam_print_log((3 as i32), (23 as i32), (1 as i32), ((b"cam_irq_controller_unregister_dependent\0".as_ptr()) as *const u8), (236 as i32), ((b"could not find %s as a dependent of %s)\0".as_ptr()) as *const u8), (((&raw mut (*(ctrl_secondary)).name)) as *mut u8), (((&raw mut (*(ctrl_primary)).name)) as *mut u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (*(ctrl_primary)).dependent_controller)) as *mut *mut cam_irq_controller)).wrapping_offset((dep_idx) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_controller);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(ctrl_primary)).num_registers))) { break '__kf_loop_1; }
            (*((((&raw mut ((*((*(ctrl_primary)).irq_register_arr).wrapping_offset((i) as isize))).dependent_read_mask)) as *mut u32)).wrapping_offset((dep_idx) as isize)) = (0 as u32);
        }
    }
    (*(ctrl_secondary)).is_dependent = ((0 as i32)) != 0;
    (*(ctrl_secondary)).parent_bitmap_idx = ((1 as i32)).wrapping_neg();
    { let __lp = ((&raw mut (*(ctrl_primary)).dependent_bitmap)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((((1 as u64)) << ((dep_idx) as u32))))) as u32))); *__lp = __nv; __nv };
    if (!(((*(ctrl_primary)).dependent_bitmap) != 0)) {
        (*(ctrl_primary)).delayed_global_clear = ((0 as i32)) != 0;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8388608 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (23 as i32), (4 as i32), ((b"cam_irq_controller_unregister_dependent\0".as_ptr()) as *const u8), (253 as i32), ((b"successfully unregistered %s as dependent of %s\0".as_ptr()) as *const u8), (((&raw mut (*(ctrl_secondary)).name)) as *mut u8), (((&raw mut (*(ctrl_primary)).name)) as *mut u8));
 };
}
 };
    return (0 as i32);
}

// source line 258
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_irq_controller_register_dependent(mut primary_controller: *mut core::ffi::c_void, mut secondary_controller: *mut core::ffi::c_void, mut mask: *mut u32) -> i32 {
    let mut ctrl_primary: *mut cam_irq_controller = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_controller);
    let mut ctrl_secondary: *mut cam_irq_controller = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_controller);
    let mut i: i32 = 0 as i32;
    let mut dep_idx: i32 = 0 as i32;
    let mut dependent_bitmap: u64 = 0 as u64;
    if (((!(!(primary_controller).is_null()))) || ((!(!(secondary_controller).is_null())))) {
        { cam_print_log((3 as i32), (23 as i32), (1 as i32), ((b"cam_irq_controller_register_dependent\0".as_ptr()) as *const u8), (267 as i32), ((b"invalid args: %pK, %pK\0".as_ptr()) as *const u8), primary_controller, secondary_controller);
 };
        return ((22 as i32)).wrapping_neg();
    }
    ctrl_primary = ((primary_controller) as *mut cam_irq_controller);
    ctrl_secondary = ((secondary_controller) as *mut cam_irq_controller);
    dependent_bitmap = (((*(ctrl_primary)).dependent_bitmap) as u64);
    if (((*(ctrl_secondary)).parent_bitmap_idx) != (((1 as i32)).wrapping_neg())) {
        { cam_print_log((3 as i32), (23 as i32), (1 as i32), ((b"cam_irq_controller_register_dependent\0".as_ptr()) as *const u8), (279 as i32), ((b"Duplicate dependent register for pri_ctrl:%s sec_ctrl:%s parent_bitmap_idx:%d\0".as_ptr()) as *const u8), (((&raw mut (*(ctrl_primary)).name)) as *mut u8), (((&raw mut (*(ctrl_secondary)).name)) as *mut u8), (*(ctrl_secondary)).parent_bitmap_idx);
 };
        return ((1 as i32)).wrapping_neg();
    }
    dep_idx = ((find_first_zero_bit((((((&raw mut (dependent_bitmap))) as *mut u64)) as *const u64), (((13 as i32)) as u64))) as i32);
    if ((dep_idx) == ((13 as i32))) {
        { cam_print_log((3 as i32), (23 as i32), (1 as i32), ((b"cam_irq_controller_register_dependent\0".as_ptr()) as *const u8), (286 as i32), ((b"reached maximum dependents (%s - %s)\0".as_ptr()) as *const u8), (((&raw mut (*(ctrl_primary)).name)) as *mut u8), (((&raw mut (*(ctrl_secondary)).name)) as *mut u8));
 };
        return ((12 as i32)).wrapping_neg();
    }
    (*(ctrl_secondary)).parent_bitmap_idx = dep_idx;
    (*((((&raw mut (*(ctrl_primary)).dependent_controller)) as *mut *mut cam_irq_controller)).wrapping_offset((dep_idx) as isize)) = ((secondary_controller) as *mut cam_irq_controller);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(ctrl_primary)).num_registers))) { break '__kf_loop_1; }
            (*((((&raw mut ((*((*(ctrl_primary)).irq_register_arr).wrapping_offset((i) as isize))).dependent_read_mask)) as *mut u32)).wrapping_offset((dep_idx) as isize)) = (*(mask).wrapping_offset((i) as isize));
        }
    }
    (*(ctrl_secondary)).is_dependent = ((1 as i32)) != 0;
    { let __lp = ((&raw mut (*(ctrl_primary)).dependent_bitmap)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << ((dep_idx) as u32))) as u32))); *__lp = __nv; __nv };
    if (!(((*(ctrl_secondary)).global_irq_cmd_offset) != 0)) {
        (*(ctrl_primary)).delayed_global_clear = ((1 as i32)) != 0;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8388608 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (23 as i32), (4 as i32), ((b"cam_irq_controller_register_dependent\0".as_ptr()) as *const u8), (306 as i32), ((b"successfully registered %s as dependent of %s\0".as_ptr()) as *const u8), (((&raw mut (*(ctrl_secondary)).name)) as *mut u8), (((&raw mut (*(ctrl_primary)).name)) as *mut u8));
 };
}
 };
    return (0 as i32);
}

// source line 310
#[inline(always)]
unsafe extern "C" fn cam_irq_controller_clear_irq(mut controller: *mut cam_irq_controller, mut evt_handler: *mut cam_irq_evt_handler) {
    let mut irq_register: *mut cam_irq_register_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_register_obj);
    let mut i: i32 = 0 as i32;
    if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(controller)).num_registers))) { break '__kf_loop_1; }
            irq_register = (((((*(controller)).irq_register_arr).wrapping_offset((i) as isize))) as *mut cam_irq_register_obj);
            cam_io_w_mb((*((*(evt_handler)).evt_bit_mask_arr).wrapping_offset((i) as isize)), ((((*(controller)).mem_base) as *mut u8).wrapping_offset(((*(irq_register)).clear_reg_offset) as isize) as *mut core::ffi::c_void));
        }
    }
    if ((*(controller)).global_irq_cmd_offset) != 0 {
        cam_io_w_mb((*(controller)).global_clear_bitmask, ((((*(controller)).mem_base) as *mut u8).wrapping_offset(((*(controller)).global_irq_cmd_offset) as isize) as *mut core::ffi::c_void));
    }
}

// source line 336
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_irq_controller_deinit(mut irq_controller: *mut *mut core::ffi::c_void) -> i32 {
    let mut controller: *mut cam_irq_controller = (((*(irq_controller))) as *mut cam_irq_controller);
    let mut evt_handler: *mut cam_irq_evt_handler = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_evt_handler);
    if (!(!(controller).is_null())) {
        { cam_print_log((3 as i32), (23 as i32), (1 as i32), ((b"cam_irq_controller_deinit\0".as_ptr()) as *const u8), (342 as i32), ((b"Null Pointer\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((*(controller)).dependent_bitmap) != 0 {
        { cam_print_log((3 as i32), (23 as i32), (1 as i32), ((b"cam_irq_controller_deinit\0".as_ptr()) as *const u8), (349 as i32), ((b"Unbalanced dependent unregister for controller: %s dep_bitmap:0x%x\0".as_ptr()) as *const u8), (((&raw mut (*(controller)).name)) as *mut u8), (*(controller)).dependent_bitmap);
 };
        return ((22 as i32)).wrapping_neg();
    }
    '__kf_loop_1: while (!((list_empty((((((&raw mut (*(controller)).evt_handler_list_head)) as *mut list_head)) as *const list_head))) != 0)) {
        evt_handler = { {
}
((((((((*((((&raw mut (*(controller)).evt_handler_list_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_irq_evt_handler) };
        list_del_init((((&raw mut (*(evt_handler)).list_node)) as *mut list_head));
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(evt_handler)).evt_bit_mask_arr) as *const core::ffi::c_void)); } } else { { kvfree((((*(evt_handler)).evt_bit_mask_arr) as *const core::ffi::c_void)); } });
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((evt_handler) as *const core::ffi::c_void)); } } else { { kvfree(((evt_handler) as *const core::ffi::c_void)); } });
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(controller)).th_payload).evt_status_arr) as *const core::ffi::c_void)); } } else { { kvfree(((((*(controller)).th_payload).evt_status_arr) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(controller)).irq_status_arr) as *const core::ffi::c_void)); } } else { { kvfree((((*(controller)).irq_status_arr) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(controller)).irq_register_arr) as *const core::ffi::c_void)); } } else { { kvfree((((*(controller)).irq_register_arr) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((controller) as *const core::ffi::c_void)); } } else { { kvfree(((controller) as *const core::ffi::c_void)); } });
    (*(irq_controller)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    return (0 as i32);
}

// source line 370
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_irq_controller_init(mut name: *const u8, mut mem_base: *mut core::ffi::c_void, mut register_info: *mut cam_irq_controller_reg_info, mut irq_controller: *mut *mut core::ffi::c_void) -> i32 {
    let mut controller: *mut cam_irq_controller = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_controller);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_reg_alloc_error: {
        '__lbl_status_alloc_error: {
            '__lbl_evt_mask_alloc_error: {
                controller = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_controller);
                rc = (0 as i32);
                (*(irq_controller)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                if (((((((!(((*(register_info)).num_registers) != 0))) || ((!(!((*(register_info)).irq_reg_set).is_null()))))) || ((!(!(name).is_null()))))) || ((!(!(mem_base).is_null())))) {
                    { cam_print_log((3 as i32), (23 as i32), (1 as i32), ((b"cam_irq_controller_init\0".as_ptr()) as *const u8), (382 as i32), ((b"Invalid parameters\0".as_ptr()) as *const u8));
 };
                    rc = ((22 as i32)).wrapping_neg();
                    return rc;
                }
                controller = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((328u64), (3264 as u32), ((b"cam_irq_controller_init\0".as_ptr()) as *const u8), (387 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((328u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((328u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_irq_controller);
                if (!(!(controller).is_null())) {
                    { if core::hint::unlikely((((((debug_mdl) & ((8388608 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (23 as i32), (4 as i32), ((b"cam_irq_controller_init\0".as_ptr()) as *const u8), (389 as i32), ((b"Failed to allocate IRQ Controller\0".as_ptr()) as *const u8));
 };
}
 };
                    return ((12 as i32)).wrapping_neg();
                }
                (*(controller)).irq_register_arr = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((((((*(register_info)).num_registers) as u64)).wrapping_mul((112u64))), (3264 as u32), ((b"cam_irq_controller_init\0".as_ptr()) as *const u8), (394 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((((((*(register_info)).num_registers) as u64)).wrapping_mul((112u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((((((*(register_info)).num_registers) as u64)).wrapping_mul((112u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } } })) as *mut cam_irq_register_obj);
                if (!(!((*(controller)).irq_register_arr).is_null())) {
                    { if core::hint::unlikely((((((debug_mdl) & ((8388608 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (23 as i32), (4 as i32), ((b"cam_irq_controller_init\0".as_ptr()) as *const u8), (396 as i32), ((b"Failed to allocate IRQ register Arr\0".as_ptr()) as *const u8));
 };
}
 };
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_reg_alloc_error;
                }
                (*(controller)).irq_status_arr = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((((((*(register_info)).num_registers) as u64)).wrapping_mul((4u64))), (3264 as u32), ((b"cam_irq_controller_init\0".as_ptr()) as *const u8), (402 as i32)) } else { { { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = __kvmalloc_node_noprof((((((*(register_info)).num_registers) as u64)).wrapping_mul((4u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__3 = __kvmalloc_node_noprof((((((*(register_info)).num_registers) as u64)).wrapping_mul((4u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__3 } } })) as *mut u32);
                if (!(!((*(controller)).irq_status_arr).is_null())) {
                    { if core::hint::unlikely((((((debug_mdl) & ((8388608 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (23 as i32), (4 as i32), ((b"cam_irq_controller_init\0".as_ptr()) as *const u8), (404 as i32), ((b"Failed to allocate IRQ status Arr\0".as_ptr()) as *const u8));
 };
}
 };
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_status_alloc_error;
                }
                ((*(controller)).th_payload).evt_status_arr = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((((((*(register_info)).num_registers) as u64)).wrapping_mul((4u64))), (3264 as u32), ((b"cam_irq_controller_init\0".as_ptr()) as *const u8), (411 as i32)) } else { { { let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__5 = __kvmalloc_node_noprof((((((*(register_info)).num_registers) as u64)).wrapping_mul((4u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__5 = __kvmalloc_node_noprof((((((*(register_info)).num_registers) as u64)).wrapping_mul((4u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__5 } } })) as *mut u32);
                if (!(!(((*(controller)).th_payload).evt_status_arr).is_null())) {
                    { if core::hint::unlikely((((((debug_mdl) & ((8388608 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (23 as i32), (4 as i32), ((b"cam_irq_controller_init\0".as_ptr()) as *const u8), (414 as i32), ((b"Failed to allocate BH payload bit mask Arr\0".as_ptr()) as *const u8));
 };
}
 };
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_evt_mask_alloc_error;
                }
                sized_strscpy((((&raw mut (*(controller)).name)) as *mut u8), name, (((16 as i32)) as u64));
                { if core::hint::unlikely((((((debug_mdl) & ((8388608 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (23 as i32), (4 as i32), ((b"cam_irq_controller_init\0".as_ptr()) as *const u8), (421 as i32), ((b"num_registers: %d\0".as_ptr()) as *const u8), (*(register_info)).num_registers);
 };
}
 };
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((*(register_info)).num_registers))) { break '__kf_loop_1; }
                        ((*((*(controller)).irq_register_arr).wrapping_offset((i) as isize))).index = ((i) as u32);
                        ((*((*(controller)).irq_register_arr).wrapping_offset((i) as isize))).mask_reg_offset = ((*((*(register_info)).irq_reg_set).wrapping_offset((i) as isize))).mask_reg_offset;
                        ((*((*(controller)).irq_register_arr).wrapping_offset((i) as isize))).clear_reg_offset = ((*((*(register_info)).irq_reg_set).wrapping_offset((i) as isize))).clear_reg_offset;
                        ((*((*(controller)).irq_register_arr).wrapping_offset((i) as isize))).status_reg_offset = ((*((*(register_info)).irq_reg_set).wrapping_offset((i) as isize))).status_reg_offset;
                        ((*((*(controller)).irq_register_arr).wrapping_offset((i) as isize))).set_reg_offset = ((*((*(register_info)).irq_reg_set).wrapping_offset((i) as isize))).set_reg_offset;
                        ((*((*(controller)).irq_register_arr).wrapping_offset((i) as isize))).test_set_val = ((*((*(register_info)).irq_reg_set).wrapping_offset((i) as isize))).test_set_val;
                        ((*((*(controller)).irq_register_arr).wrapping_offset((i) as isize))).test_sub_val = ((*((*(register_info)).irq_reg_set).wrapping_offset((i) as isize))).test_sub_val;
                        ((*((*(controller)).irq_register_arr).wrapping_offset((i) as isize))).force_rd_mask = ((*((*(register_info)).irq_reg_set).wrapping_offset((i) as isize))).force_rd_mask;
                        ((*((*(controller)).irq_register_arr).wrapping_offset((i) as isize))).dirty_clear = ((1 as i32)) != 0;
                        { if core::hint::unlikely((((((debug_mdl) & ((8388608 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (23 as i32), (4 as i32), ((b"cam_irq_controller_init\0".as_ptr()) as *const u8), (440 as i32), ((b"i %d mask_reg_offset: 0x%x\0".as_ptr()) as *const u8), i, ((*((*(controller)).irq_register_arr).wrapping_offset((i) as isize))).mask_reg_offset);
 };
}
 };
                        { if core::hint::unlikely((((((debug_mdl) & ((8388608 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (23 as i32), (4 as i32), ((b"cam_irq_controller_init\0".as_ptr()) as *const u8), (442 as i32), ((b"i %d clear_reg_offset: 0x%x\0".as_ptr()) as *const u8), i, ((*((*(controller)).irq_register_arr).wrapping_offset((i) as isize))).clear_reg_offset);
 };
}
 };
                        { if core::hint::unlikely((((((debug_mdl) & ((8388608 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (23 as i32), (4 as i32), ((b"cam_irq_controller_init\0".as_ptr()) as *const u8), (444 as i32), ((b"i %d status_reg_offset: 0x%x\0".as_ptr()) as *const u8), i, ((*((*(controller)).irq_register_arr).wrapping_offset((i) as isize))).status_reg_offset);
 };
}
 };
                        { if core::hint::unlikely((((((debug_mdl) & ((8388608 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (23 as i32), (4 as i32), ((b"cam_irq_controller_init\0".as_ptr()) as *const u8), (446 as i32), ((b"i %d set_reg_offset: 0x%x\0".as_ptr()) as *const u8), i, ((*((*(controller)).irq_register_arr).wrapping_offset((i) as isize))).set_reg_offset);
 };
}
 };
                    }
                }
                (*(controller)).num_registers = (*(register_info)).num_registers;
                (*(controller)).global_clear_bitmask = (*(register_info)).global_clear_bitmask;
                (*(controller)).global_irq_cmd_offset = (*(register_info)).global_irq_cmd_offset;
                (*(controller)).global_set_bitmask = (*(register_info)).global_set_bitmask;
                (*(controller)).clear_all_bitmask = (*(register_info)).clear_all_bitmask;
                (*(controller)).mem_base = mem_base;
                (*(controller)).is_dependent = ((0 as i32)) != 0;
                (*(controller)).parent_bitmap_idx = ((1 as i32)).wrapping_neg();
                { if core::hint::unlikely((((((debug_mdl) & ((8388608 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (23 as i32), (4 as i32), ((b"cam_irq_controller_init\0".as_ptr()) as *const u8), (458 as i32), ((b"global_clear_bitmask: 0x%x\0".as_ptr()) as *const u8), (*(controller)).global_clear_bitmask);
 };
}
 };
                { if core::hint::unlikely((((((debug_mdl) & ((8388608 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (23 as i32), (4 as i32), ((b"cam_irq_controller_init\0".as_ptr()) as *const u8), (460 as i32), ((b"global_irq_cmd_offset: 0x%x\0".as_ptr()) as *const u8), (*(controller)).global_irq_cmd_offset);
 };
}
 };
                { if core::hint::unlikely((((((debug_mdl) & ((8388608 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (23 as i32), (4 as i32), ((b"cam_irq_controller_init\0".as_ptr()) as *const u8), (462 as i32), ((b"mem_base: %pK\0".as_ptr()) as *const u8), (*(controller)).mem_base);
 };
}
 };
                INIT_LIST_HEAD((((&raw mut (*(controller)).evt_handler_list_head)) as *mut list_head));
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((5 as i32)))) { break '__kf_loop_2; }
                        INIT_LIST_HEAD((((((((&raw mut (*(controller)).th_list_head)) as *mut list_head)).wrapping_offset((i) as isize))) as *mut list_head));
                    }
                }
                cam_irq_controller_lock_init(controller);
                (*(controller)).hdl_idx = (((1 as i32)) as u32);
                (*(irq_controller)) = ((controller) as *mut core::ffi::c_void);
                return rc;
            } // label: evt_mask_alloc_error
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(controller)).irq_status_arr) as *const core::ffi::c_void)); } } else { { kvfree((((*(controller)).irq_status_arr) as *const core::ffi::c_void)); } });
        } // label: status_alloc_error
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(controller)).irq_register_arr) as *const core::ffi::c_void)); } } else { { kvfree((((*(controller)).irq_register_arr) as *const core::ffi::c_void)); } });
    } // label: reg_alloc_error
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((controller) as *const core::ffi::c_void)); } } else { { kvfree(((controller) as *const core::ffi::c_void)); } });
    return rc;
    0 as i32
}

// source line 485
#[inline(always)]
unsafe extern "C" fn __cam_irq_controller_disable_irq(mut controller: *mut cam_irq_controller, mut evt_handler: *mut cam_irq_evt_handler) {
    let mut irq_register: *mut cam_irq_register_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_register_obj);
    let mut update_mask: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut i: i32 = 0 as i32;
    let mut priority: i32 = (0 as i32);
    update_mask = (*(evt_handler)).evt_bit_mask_arr;
    priority = (((*(evt_handler)).priority) as i32);
    if core::hint::unlikely(((priority) >= ((5 as i32)))) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(controller)).num_registers))) { break '__kf_loop_1; }
            irq_register = (((((*(controller)).irq_register_arr).wrapping_offset((i) as isize))) as *mut cam_irq_register_obj);
            { let __lp = ((((((&raw mut (*(irq_register)).top_half_enable_mask)) as *mut u32)).wrapping_offset((priority) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((*(update_mask).wrapping_offset((i) as isize)))))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(irq_register)).aggr_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((*(update_mask).wrapping_offset((i) as isize)))))); *__lp = __nv; __nv };
            cam_io_w_mb((*(irq_register)).aggr_mask, ((((*(controller)).mem_base) as *mut u8).wrapping_offset(((*(irq_register)).mask_reg_offset) as isize) as *mut core::ffi::c_void));
        }
    }
}

// source line 508
#[inline(always)]
unsafe extern "C" fn __cam_irq_controller_disable_irq_evt(mut controller: *mut cam_irq_controller, mut evt_handler: *mut cam_irq_evt_handler) {
    let mut irq_register: *mut cam_irq_register_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_register_obj);
    let mut update_mask: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut i: i32 = 0 as i32;
    let mut priority: i32 = (0 as i32);
    update_mask = (*(evt_handler)).evt_bit_mask_arr;
    priority = (((*(evt_handler)).priority) as i32);
    if core::hint::unlikely(((priority) >= ((5 as i32)))) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(controller)).num_registers))) { break '__kf_loop_1; }
            irq_register = (((((*(controller)).irq_register_arr).wrapping_offset((i) as isize))) as *mut cam_irq_register_obj);
            { let __lp = ((((((&raw mut (*(irq_register)).top_half_enable_mask)) as *mut u32)).wrapping_offset((priority) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((*(update_mask).wrapping_offset((i) as isize)))))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(irq_register)).aggr_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((*(update_mask).wrapping_offset((i) as isize)))))); *__lp = __nv; __nv };
        }
    }
}

// source line 529
#[inline(always)]
unsafe extern "C" fn __cam_irq_controller_enable_irq(mut controller: *mut cam_irq_controller, mut evt_handler: *mut cam_irq_evt_handler) {
    let mut irq_register: *mut cam_irq_register_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_register_obj);
    let mut update_mask: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut i: i32 = 0 as i32;
    let mut priority: i32 = (0 as i32);
    update_mask = (*(evt_handler)).evt_bit_mask_arr;
    priority = (((*(evt_handler)).priority) as i32);
    if core::hint::unlikely(((priority) >= ((5 as i32)))) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(controller)).num_registers))) { break '__kf_loop_1; }
            irq_register = (((((*(controller)).irq_register_arr).wrapping_offset((i) as isize))) as *mut cam_irq_register_obj);
            { let __lp = ((((((&raw mut (*(irq_register)).top_half_enable_mask)) as *mut u32)).wrapping_offset((priority) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((*(update_mask).wrapping_offset((i) as isize)))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(irq_register)).aggr_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((*(update_mask).wrapping_offset((i) as isize)))); *__lp = __nv; __nv };
            (*(irq_register)).dirty_clear = ((1 as i32)) != 0;
            cam_io_w_mb((*(irq_register)).aggr_mask, ((((*(controller)).mem_base) as *mut u8).wrapping_offset(((*(irq_register)).mask_reg_offset) as isize) as *mut core::ffi::c_void));
        }
    }
}

// source line 553
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_irq_controller_subscribe_irq(mut irq_controller: *mut core::ffi::c_void, mut priority: u32, mut evt_bit_mask_arr: *mut u32, mut handler_priv: *mut core::ffi::c_void, mut top_half_handler: Option<unsafe extern "C" fn(u32, *mut cam_irq_th_payload) -> i32>, mut bottom_half_handler: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>, mut bottom_half: *mut core::ffi::c_void, mut irq_bh_api: *mut cam_irq_bh_api, mut evt_grp: u32) -> i32 {
    let mut controller: *mut cam_irq_controller = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_controller);
    let mut evt_handler: *mut cam_irq_evt_handler = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_evt_handler);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_free_evt_handler: {
        controller = ((irq_controller) as *mut cam_irq_controller);
        evt_handler = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_evt_handler);
        rc = (0 as i32);
        flags = (0 as u64);
        if (((((!(!(controller).is_null()))) || ((!(!(handler_priv).is_null()))))) || ((!(!(evt_bit_mask_arr).is_null())))) {
            { cam_print_log((3 as i32), (23 as i32), (1 as i32), ((b"cam_irq_controller_subscribe_irq\0".as_ptr()) as *const u8), (572 as i32), ((b"Inval params: ctlr=%pK hdl_priv=%pK bit_mask_arr=%pK\0".as_ptr()) as *const u8), controller, handler_priv, evt_bit_mask_arr);
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (!((top_half_handler).is_some())) {
            { cam_print_log((3 as i32), (23 as i32), (1 as i32), ((b"cam_irq_controller_subscribe_irq\0".as_ptr()) as *const u8), (577 as i32), ((b"Missing top half handler\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (((bottom_half_handler).is_some()) && ((((!(!(bottom_half).is_null()))) || ((!(!(irq_bh_api).is_null())))))) {
            { cam_print_log((3 as i32), (23 as i32), (1 as i32), ((b"cam_irq_controller_subscribe_irq\0".as_ptr()) as *const u8), (587 as i32), ((b"Invalid params: bh_handler=%pK bh=%pK bh_enq_f=%pK\0".as_ptr()) as *const u8), bottom_half_handler, bottom_half, irq_bh_api);
 };
            return ((22 as i32)).wrapping_neg();
        }
        if ((!(irq_bh_api).is_null()) && ((((((!(((*(irq_bh_api)).bottom_half_enqueue_func).is_some()))) || ((!(((*(irq_bh_api)).get_bh_payload_func).is_some()))))) || ((!(((*(irq_bh_api)).put_bh_payload_func).is_some())))))) {
            { cam_print_log((3 as i32), (23 as i32), (1 as i32), ((b"cam_irq_controller_subscribe_irq\0".as_ptr()) as *const u8), (599 as i32), ((b"Invalid: enqueue_func=%pK get_bh=%pK put_bh=%pK\0".as_ptr()) as *const u8), (*(irq_bh_api)).bottom_half_enqueue_func, (*(irq_bh_api)).get_bh_payload_func, (*(irq_bh_api)).put_bh_payload_func);
 };
            return ((22 as i32)).wrapping_neg();
        }
        if ((priority) >= ((((5 as i32)) as u32))) {
            { cam_print_log((3 as i32), (23 as i32), (1 as i32), ((b"cam_irq_controller_subscribe_irq\0".as_ptr()) as *const u8), (605 as i32), ((b"Invalid priority=%u, max=%u\0".as_ptr()) as *const u8), priority, (5 as i32));
 };
            return ((22 as i32)).wrapping_neg();
        }
        evt_handler = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((112u64), (3264 as u32), ((b"cam_irq_controller_subscribe_irq\0".as_ptr()) as *const u8), (609 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((112u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((112u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_irq_evt_handler);
        if (!(!(evt_handler).is_null())) {
            { if core::hint::unlikely((((((debug_mdl) & ((8388608 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (23 as i32), (4 as i32), ((b"cam_irq_controller_subscribe_irq\0".as_ptr()) as *const u8), (611 as i32), ((b"Error allocating hlist_node\0".as_ptr()) as *const u8));
 };
}
 };
            return ((12 as i32)).wrapping_neg();
        }
        (*(evt_handler)).evt_bit_mask_arr = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((((4u64)).wrapping_mul((((*(controller)).num_registers) as u64))), (3264 as u32), ((b"cam_irq_controller_subscribe_irq\0".as_ptr()) as *const u8), (616 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((((4u64)).wrapping_mul((((*(controller)).num_registers) as u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((((4u64)).wrapping_mul((((*(controller)).num_registers) as u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } } })) as *mut u32);
        if (!(!((*(evt_handler)).evt_bit_mask_arr).is_null())) {
            { if core::hint::unlikely((((((debug_mdl) & ((8388608 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (23 as i32), (4 as i32), ((b"cam_irq_controller_subscribe_irq\0".as_ptr()) as *const u8), (618 as i32), ((b"Error allocating hlist_node\0".as_ptr()) as *const u8));
 };
}
 };
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_free_evt_handler;
        }
        INIT_LIST_HEAD((((&raw mut (*(evt_handler)).list_node)) as *mut list_head));
        INIT_LIST_HEAD((((&raw mut (*(evt_handler)).th_list_node)) as *mut list_head));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(controller)).num_registers))) { break '__kf_loop_1; }
                (*((*(evt_handler)).evt_bit_mask_arr).wrapping_offset((i) as isize)) = (*(evt_bit_mask_arr).wrapping_offset((i) as isize));
            }
        }
        (*(evt_handler)).priority = priority;
        (*(evt_handler)).handler_priv = handler_priv;
        (*(evt_handler)).top_half_handler = top_half_handler;
        (*(evt_handler)).bottom_half_handler = bottom_half_handler;
        (*(evt_handler)).bottom_half = bottom_half;
        (*(evt_handler)).index = (({ let __lp = ((&raw mut (*(controller)).hdl_idx)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as i32);
        (*(evt_handler)).group = ((evt_grp) as i32);
        if !(irq_bh_api).is_null() {
            (*(evt_handler)).irq_bh_api = (*(irq_bh_api));
        }
        if (((*(controller)).hdl_idx) > ((((1073741823 as i32)) as u32))) {
            (*(controller)).hdl_idx = (((1 as i32)) as u32);
        }
        flags = cam_irq_controller_lock_irqsave(controller);
        __cam_irq_controller_enable_irq(controller, evt_handler);
        list_add_tail((((&raw mut (*(evt_handler)).list_node)) as *mut list_head), (((&raw mut (*(controller)).evt_handler_list_head)) as *mut list_head));
        list_add_tail((((&raw mut (*(evt_handler)).th_list_node)) as *mut list_head), (((((((&raw mut (*(controller)).th_list_head)) as *mut list_head)).wrapping_offset((priority) as isize))) as *mut list_head));
        cam_irq_controller_unlock_irqrestore(controller, flags);
        return (*(evt_handler)).index;
    } // label: free_evt_handler
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((evt_handler) as *const core::ffi::c_void)); } } else { { kvfree(((evt_handler) as *const core::ffi::c_void)); } });
    evt_handler = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_evt_handler);
    return rc;
    0 as i32
}

// source line 664
#[inline(always)]
unsafe extern "C" fn cam_irq_controller_find_event_handle(mut controller: *mut cam_irq_controller, mut handle: u32, mut found_evt_handler: *mut *mut cam_irq_evt_handler) -> i32 {
    let mut evt_handler: *mut cam_irq_evt_handler = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_evt_handler);
    let mut evt_handler_temp: *mut cam_irq_evt_handler = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_evt_handler);
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    {
        { { let __v: *mut cam_irq_evt_handler = { {
}
((((((((*((((&raw mut (*(controller)).evt_handler_list_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_irq_evt_handler) }; evt_handler = __v; __v }; { let __v: *mut cam_irq_evt_handler = { {
}
(((((((((*(evt_handler)).list_node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_irq_evt_handler) }; evt_handler_temp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut cam_irq_evt_handler = evt_handler_temp; evt_handler = __v; __v }; { let __v: *mut cam_irq_evt_handler = { {
}
(((((((((*(evt_handler_temp)).list_node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_irq_evt_handler) }; evt_handler_temp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(evt_handler)).list_node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(controller)).evt_handler_list_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((*(evt_handler)).index) as u32)) == (handle)) {
                rc = (0 as i32);
                (*(found_evt_handler)) = evt_handler;
                break '__kf_loop_1;
            }
        }
    }
    return rc;
}

// source line 682
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_irq_controller_enable_irq(mut irq_controller: *mut core::ffi::c_void, mut handle: u32) -> i32 {
    let mut controller: *mut cam_irq_controller = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_controller);
    let mut evt_handler: *mut cam_irq_evt_handler = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_evt_handler);
    let mut flags: u64 = 0 as u64;
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        controller = ((irq_controller) as *mut cam_irq_controller);
        evt_handler = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_evt_handler);
        flags = (0 as u64);
        rc = (0 as i32);
        if (!(!(controller).is_null())) {
            return rc;
        }
        flags = cam_irq_controller_lock_irqsave(controller);
        rc = cam_irq_controller_find_event_handle(controller, handle, (((&raw mut (evt_handler))) as *mut *mut cam_irq_evt_handler));
        if (rc) != 0 {
            break '__lbl_end;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8388608 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (23 as i32), (4 as i32), ((b"cam_irq_controller_enable_irq\0".as_ptr()) as *const u8), (699 as i32), ((b"enable event %d\0".as_ptr()) as *const u8), handle);
 };
}
 };
        __cam_irq_controller_enable_irq(controller, evt_handler);
    } // label: end
    cam_irq_controller_unlock_irqrestore(controller, flags);
    return rc;
    0 as i32
}

// source line 708
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_irq_controller_disable_irq(mut irq_controller: *mut core::ffi::c_void, mut handle: u32) -> i32 {
    let mut controller: *mut cam_irq_controller = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_controller);
    let mut evt_handler: *mut cam_irq_evt_handler = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_evt_handler);
    let mut flags: u64 = 0 as u64;
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        controller = ((irq_controller) as *mut cam_irq_controller);
        evt_handler = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_evt_handler);
        flags = (0 as u64);
        rc = (0 as i32);
        if (!(!(controller).is_null())) {
            return rc;
        }
        flags = cam_irq_controller_lock_irqsave(controller);
        rc = cam_irq_controller_find_event_handle(controller, handle, (((&raw mut (evt_handler))) as *mut *mut cam_irq_evt_handler));
        if (rc) != 0 {
            break '__lbl_end;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8388608 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (23 as i32), (4 as i32), ((b"cam_irq_controller_disable_irq\0".as_ptr()) as *const u8), (725 as i32), ((b"disable event %d\0".as_ptr()) as *const u8), handle);
 };
}
 };
        __cam_irq_controller_disable_irq(controller, evt_handler);
        cam_irq_controller_clear_irq(controller, evt_handler);
    } // label: end
    cam_irq_controller_unlock_irqrestore(controller, flags);
    return rc;
    0 as i32
}

// source line 735
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_irq_controller_unsubscribe_irq(mut irq_controller: *mut core::ffi::c_void, mut handle: u32) -> i32 {
    let mut controller: *mut cam_irq_controller = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_controller);
    let mut evt_handler: *mut cam_irq_evt_handler = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_evt_handler);
    let mut flags: u64 = 0 as u64;
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        controller = ((irq_controller) as *mut cam_irq_controller);
        evt_handler = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_evt_handler);
        flags = (0 as u64);
        rc = (0 as i32);
        flags = cam_irq_controller_lock_irqsave(controller);
        rc = cam_irq_controller_find_event_handle(controller, handle, (((&raw mut (evt_handler))) as *mut *mut cam_irq_evt_handler));
        if (rc) != 0 {
            break '__lbl_end;
        }
        list_del_init((((&raw mut (*(evt_handler)).list_node)) as *mut list_head));
        list_del_init((((&raw mut (*(evt_handler)).th_list_node)) as *mut list_head));
        __cam_irq_controller_disable_irq(controller, evt_handler);
        cam_irq_controller_clear_irq(controller, evt_handler);
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(evt_handler)).evt_bit_mask_arr) as *const core::ffi::c_void)); } } else { { kvfree((((*(evt_handler)).evt_bit_mask_arr) as *const core::ffi::c_void)); } });
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((evt_handler) as *const core::ffi::c_void)); } } else { { kvfree(((evt_handler) as *const core::ffi::c_void)); } });
    } // label: end
    cam_irq_controller_unlock_irqrestore(controller, flags);
    return rc;
    0 as i32
}

// source line 766
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_irq_controller_unsubscribe_irq_evt(mut irq_controller: *mut core::ffi::c_void, mut handle: u32) -> i32 {
    let mut controller: *mut cam_irq_controller = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_controller);
    let mut evt_handler: *mut cam_irq_evt_handler = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_evt_handler);
    let mut flags: u64 = 0 as u64;
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        controller = ((irq_controller) as *mut cam_irq_controller);
        evt_handler = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_evt_handler);
        flags = (0 as u64);
        rc = (0 as i32);
        flags = cam_irq_controller_lock_irqsave(controller);
        rc = cam_irq_controller_find_event_handle(controller, handle, (((&raw mut (evt_handler))) as *mut *mut cam_irq_evt_handler));
        if (rc) != 0 {
            break '__lbl_end;
        }
        list_del_init((((&raw mut (*(evt_handler)).list_node)) as *mut list_head));
        list_del_init((((&raw mut (*(evt_handler)).th_list_node)) as *mut list_head));
        __cam_irq_controller_disable_irq_evt(controller, evt_handler);
        cam_irq_controller_clear_irq(controller, evt_handler);
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(evt_handler)).evt_bit_mask_arr) as *const core::ffi::c_void)); } } else { { kvfree((((*(evt_handler)).evt_bit_mask_arr) as *const core::ffi::c_void)); } });
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((evt_handler) as *const core::ffi::c_void)); } } else { { kvfree(((evt_handler) as *const core::ffi::c_void)); } });
    } // label: end
    cam_irq_controller_unlock_irqrestore(controller, flags);
    return rc;
    0 as i32
}

// source line 810
unsafe extern "C" fn cam_irq_controller_match_bit_mask(mut controller: *mut cam_irq_controller, mut evt_handler: *mut cam_irq_evt_handler, mut evt_grp: i32) -> bool {
    let mut i: i32 = 0 as i32;
    if (((*(evt_handler)).group) != (evt_grp)) {
        return ((0 as i32)) != 0;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(controller)).num_registers))) { break '__kf_loop_1; }
            if ((((*((*(evt_handler)).evt_bit_mask_arr).wrapping_offset((i) as isize))) & ((((*((*(controller)).irq_status_arr).wrapping_offset((i) as isize))) | (((*((*(controller)).irq_register_arr).wrapping_offset((i) as isize))).force_rd_mask))))) != 0 {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 830
unsafe extern "C" fn __cam_irq_controller_th_processing(mut controller: *mut cam_irq_controller, mut th_list_head: *mut list_head, mut evt_grp: i32) {
    let mut evt_handler: *mut cam_irq_evt_handler = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_evt_handler);
    let mut evt_handler_tmp: *mut cam_irq_evt_handler = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_evt_handler);
    let mut th_payload: *mut cam_irq_th_payload = (((&raw mut (*(controller)).th_payload)) as *mut cam_irq_th_payload);
    let mut is_irq_match: bool = false;
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut i: i32 = 0 as i32;
    let mut bh_cmd: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut irq_bh_api: *mut cam_irq_bh_api = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_bh_api);
    { if core::hint::unlikely((((((debug_mdl) & ((8388608 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (23 as i32), (4 as i32), ((b"__cam_irq_controller_th_processing\0".as_ptr()) as *const u8), (844 as i32), ((b"Enter\0".as_ptr()) as *const u8));
 };
}
 };
    if (list_empty(((th_list_head) as *const list_head))) != 0 {
        return;
    }
    {
        { { let __v: *mut cam_irq_evt_handler = { {
}
((((((((*(th_list_head)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((88 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_irq_evt_handler) }; evt_handler = __v; __v }; { let __v: *mut cam_irq_evt_handler = { {
}
(((((((((*(evt_handler)).th_list_node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((88 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_irq_evt_handler) }; evt_handler_tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut cam_irq_evt_handler = evt_handler_tmp; evt_handler = __v; __v }; { let __v: *mut cam_irq_evt_handler = { {
}
(((((((((*(evt_handler_tmp)).th_list_node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((88 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_irq_evt_handler) }; evt_handler_tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(evt_handler)).th_list_node)) as *mut list_head)) as *const list_head), ((th_list_head) as *const list_head))) != 0))) { break '__kf_loop_1; }
            is_irq_match = cam_irq_controller_match_bit_mask(controller, evt_handler, evt_grp);
            if (!(is_irq_match)) {
                continue '__kf_loop_1;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((8388608 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (23 as i32), (4 as i32), ((b"__cam_irq_controller_th_processing\0".as_ptr()) as *const u8), (855 as i32), ((b"match found\0".as_ptr()) as *const u8));
 };
}
 };
            cam_irq_th_payload_init(th_payload);
            (*(th_payload)).handler_priv = (*(evt_handler)).handler_priv;
            (*(th_payload)).num_registers = (*(controller)).num_registers;
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(controller)).num_registers))) { break '__kf_loop_2; }
                    (*((*(th_payload)).evt_status_arr).wrapping_offset((i) as isize)) = (((*((*(controller)).irq_status_arr).wrapping_offset((i) as isize))) & ((*((*(evt_handler)).evt_bit_mask_arr).wrapping_offset((i) as isize))));
                }
            }
            irq_bh_api = (((&raw mut (*(evt_handler)).irq_bh_api)) as *mut cam_irq_bh_api);
            bh_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            if ((*(evt_handler)).bottom_half_handler).is_some() {
                rc = (((*(irq_bh_api)).get_bh_payload_func).unwrap_unchecked())((*(evt_handler)).bottom_half, (((&raw mut (bh_cmd))) as *mut *mut core::ffi::c_void));
                if (((rc) != 0) || ((!(!(bh_cmd).is_null())))) {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__cam_irq_controller_th_processing\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"__cam_irq_controller_th_processing\0".as_ptr()) as *const u8), (875 as i32), ((b"No payload, IRQ handling frozen for %s\0".as_ptr()) as *const u8), (((&raw mut (*(controller)).name)) as *mut u8));
 };
 };
                    continue '__kf_loop_1;
                }
            }
            if ((*(evt_handler)).top_half_handler).is_some() {
                rc = (((*(evt_handler)).top_half_handler).unwrap_unchecked())((*((*(controller)).irq_status_arr).wrapping_offset(((0 as i32)) as isize)), ((((th_payload) as *mut core::ffi::c_void)) as *mut cam_irq_th_payload));
            }
            if (((rc) != 0) && (!(bh_cmd).is_null())) {
                (((*(irq_bh_api)).put_bh_payload_func).unwrap_unchecked())((*(evt_handler)).bottom_half, (((&raw mut (bh_cmd))) as *mut *mut core::ffi::c_void));
                continue '__kf_loop_1;
            }
            if ((*(evt_handler)).bottom_half_handler).is_some() {
                { if core::hint::unlikely((((((debug_mdl) & ((8388608 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (23 as i32), (4 as i32), ((b"__cam_irq_controller_th_processing\0".as_ptr()) as *const u8), (897 as i32), ((b"Enqueuing bottom half for %s\0".as_ptr()) as *const u8), (((&raw mut (*(controller)).name)) as *mut u8));
 };
}
 };
                (((*(irq_bh_api)).bottom_half_enqueue_func).unwrap_unchecked())((*(evt_handler)).bottom_half, bh_cmd, (*(evt_handler)).handler_priv, (*(th_payload)).evt_payload_priv, (*(evt_handler)).bottom_half_handler);
            }
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8388608 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (23 as i32), (4 as i32), ((b"__cam_irq_controller_th_processing\0".as_ptr()) as *const u8), (907 as i32), ((b"Exit\0".as_ptr()) as *const u8));
 };
}
 };
}

// source line 910
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_irq_controller_disable_all(mut r#priv: *mut core::ffi::c_void) {
    let mut controller: *mut cam_irq_controller = ((r#priv) as *mut cam_irq_controller);
    let mut irq_register: *mut cam_irq_register_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_register_obj);
    let mut i: u32 = (0 as u32);
    if (!(!(controller).is_null())) {
        return;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(controller)).num_registers))) { break '__kf_loop_1; }
            irq_register = (((((*(controller)).irq_register_arr).wrapping_offset((i) as isize))) as *mut cam_irq_register_obj);
            memset((((((&raw mut (*(irq_register)).top_half_enable_mask)) as *mut u32)) as *mut core::ffi::c_void), (0 as i32), (20u64));
            (*(irq_register)).aggr_mask = (0 as u32);
            cam_io_w_mb((0 as u32), ((((*(controller)).mem_base) as *mut u8).wrapping_offset(((*(irq_register)).mask_reg_offset) as isize) as *mut core::ffi::c_void));
            cam_io_w_mb((*(controller)).clear_all_bitmask, ((((*(controller)).mem_base) as *mut u8).wrapping_offset(((*(irq_register)).clear_reg_offset) as isize) as *mut core::ffi::c_void));
        }
    }
    if ((((*(controller)).global_irq_cmd_offset) != 0) && ((!((*(controller)).delayed_global_clear)))) {
        cam_io_w_mb((*(controller)).global_clear_bitmask, ((((*(controller)).mem_base) as *mut u8).wrapping_offset(((*(controller)).global_irq_cmd_offset) as isize) as *mut core::ffi::c_void));
        { if core::hint::unlikely((((((debug_mdl) & ((8388608 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (23 as i32), (4 as i32), ((b"cam_irq_controller_disable_all\0".as_ptr()) as *const u8), (934 as i32), ((b"Global Clear done from %s\0".as_ptr()) as *const u8), (((&raw mut (*(controller)).name)) as *mut u8));
 };
}
 };
    }
}

// source line 938
unsafe extern "C" fn __cam_irq_controller_read_registers(mut controller: *mut cam_irq_controller) {
    let mut irq_register: *mut cam_irq_register_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_register_obj);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(controller)).num_registers))) { break '__kf_loop_1; }
            irq_register = (((((*(controller)).irq_register_arr).wrapping_offset((i) as isize))) as *mut cam_irq_register_obj);
            if (!(((*(irq_register)).aggr_mask) != 0)) {
                (*((*(controller)).irq_status_arr).wrapping_offset((i) as isize)) = (0 as u32);
                continue '__kf_loop_1;
            }
            (*((*(controller)).irq_status_arr).wrapping_offset((i) as isize)) = cam_io_r(((((*(controller)).mem_base) as *mut u8).wrapping_offset(((*(irq_register)).status_reg_offset) as isize) as *mut core::ffi::c_void));
            { if core::hint::unlikely((((((debug_mdl) & ((8388608 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (23 as i32), (4 as i32), ((b"__cam_irq_controller_read_registers\0".as_ptr()) as *const u8), (957 as i32), ((b"(%s) Read irq status%d (0x%x) = 0x%x\0".as_ptr()) as *const u8), (((&raw mut (*(controller)).name)) as *mut u8), i, ((*((*(controller)).irq_register_arr).wrapping_offset((i) as isize))).status_reg_offset, (*((*(controller)).irq_status_arr).wrapping_offset((i) as isize)));
 };
}
 };
            if (!(((((*((*(controller)).irq_status_arr).wrapping_offset((i) as isize))) & ((*(irq_register)).aggr_mask))) != 0)) {
                if (!((*(irq_register)).dirty_clear)) {
                    continue '__kf_loop_1;
                } else {
                    (*(irq_register)).dirty_clear = ((0 as i32)) != 0;
                }
            } else {
                (*(irq_register)).dirty_clear = ((1 as i32)) != 0;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((8388608 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (23 as i32), (4 as i32), ((b"__cam_irq_controller_read_registers\0".as_ptr()) as *const u8), (983 as i32), ((b"(%s) Write irq clear%d (0x%x) = 0x%x (dirty=%s)\0".as_ptr()) as *const u8), (((&raw mut (*(controller)).name)) as *mut u8), i, ((*((*(controller)).irq_register_arr).wrapping_offset((i) as isize))).clear_reg_offset, (*((*(controller)).irq_status_arr).wrapping_offset((i) as isize)), (if ((((*(irq_register)).dirty_clear) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
}
 };
            cam_io_w((*((*(controller)).irq_status_arr).wrapping_offset((i) as isize)), ((((*(controller)).mem_base) as *mut u8).wrapping_offset(((*(irq_register)).clear_reg_offset) as isize) as *mut core::ffi::c_void));
        }
    }
    if ((((*(controller)).global_irq_cmd_offset) != 0) && ((!((*(controller)).delayed_global_clear)))) {
        cam_io_w_mb((*(controller)).global_clear_bitmask, ((((*(controller)).mem_base) as *mut u8).wrapping_offset(((*(controller)).global_irq_cmd_offset) as isize) as *mut core::ffi::c_void));
        { if core::hint::unlikely((((((debug_mdl) & ((8388608 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (23 as i32), (4 as i32), ((b"__cam_irq_controller_read_registers\0".as_ptr()) as *const u8), (992 as i32), ((b"Global Clear done from %s\0".as_ptr()) as *const u8), (((&raw mut (*(controller)).name)) as *mut u8));
 };
}
 };
    }
}

// source line 996
unsafe extern "C" fn __cam_irq_controller_sanitize_clear_registers(mut controller: *mut cam_irq_controller) {
    let mut irq_register: *mut cam_irq_register_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_register_obj);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(controller)).num_registers))) { break '__kf_loop_1; }
            irq_register = (((((*(controller)).irq_register_arr).wrapping_offset((i) as isize))) as *mut cam_irq_register_obj);
            if (!((*(irq_register)).dirty_clear)) {
                continue '__kf_loop_1;
            }
            (*(irq_register)).dirty_clear = ((0 as i32)) != 0;
            { if core::hint::unlikely((((((debug_mdl) & ((8388608 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (23 as i32), (4 as i32), ((b"__cam_irq_controller_sanitize_clear_registers\0".as_ptr()) as *const u8), (1010 as i32), ((b"(%s) Write irq clear%d (0x%x) = 0x%x (dirty=%s)\0".as_ptr()) as *const u8), (((&raw mut (*(controller)).name)) as *mut u8), i, ((*((*(controller)).irq_register_arr).wrapping_offset((i) as isize))).clear_reg_offset, (0 as i32), (if ((((*(irq_register)).dirty_clear) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
}
 };
            cam_io_w((0 as u32), ((((*(controller)).mem_base) as *mut u8).wrapping_offset(((*(irq_register)).clear_reg_offset) as isize) as *mut core::ffi::c_void));
        }
    }
}

// source line 1016
unsafe extern "C" fn cam_irq_controller_get_need_reg_read(mut controller: *mut cam_irq_controller, mut need_reg_read: *mut bool) {
    let mut irq_register: *mut cam_irq_register_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_register_obj);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut dependent_bitmap: u64 = (((*(controller)).dependent_bitmap) as u64);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(controller)).num_registers))) { break '__kf_loop_1; }
            irq_register = (((((*(controller)).irq_register_arr).wrapping_offset((i) as isize))) as *mut cam_irq_register_obj);
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !({ { let __v: i32 = ((find_next_bit((((&raw mut (dependent_bitmap))) as *const u64), (((13 as i32)) as u64), ((j) as u64))) as i32); j = __v; __v }; ((j) < ((13 as i32))) }) { break '__kf_loop_2; }
                    if ((((*((((&raw mut (*(irq_register)).dependent_read_mask)) as *mut u32)).wrapping_offset((j) as isize))) & ((((*((*(controller)).irq_status_arr).wrapping_offset((i) as isize))) | ((*(irq_register)).force_rd_mask))))) != 0 {
                        (*(need_reg_read).wrapping_offset((j) as isize)) = ((1 as i32)) != 0;
                    }
                    { if core::hint::unlikely((((((debug_mdl) & ((8388608 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (23 as i32), (4 as i32), ((b"cam_irq_controller_get_need_reg_read\0".as_ptr()) as *const u8), (1034 as i32), ((b"(%s) reg:%d dep:%d need_reg_read = %d force_rd_mask: 0x%x\0".as_ptr()) as *const u8), (((&raw mut (*(controller)).name)) as *mut u8), i, j, (((*(need_reg_read).wrapping_offset((j) as isize))) as i32), (*(irq_register)).force_rd_mask);
 };
}
 };
                }
            }
        }
    }
}

// source line 1039
unsafe extern "C" fn cam_irq_controller_dep_reg_read(mut controller: *mut cam_irq_controller, mut need_reg_read: *mut bool) {
    let mut dep_controller: *mut cam_irq_controller = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_controller);
    let mut j: i32 = 0 as i32;
    let mut dependent_bitmap: u64 = (((*(controller)).dependent_bitmap) as u64);
    let mut need_dep_reg_read: [bool; 13] = { let mut __init: [bool; 13] = core::mem::zeroed();
__init[0] = ((0 as i32)) != 0;
__init };
    {
        j = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !({ { let __v: i32 = ((find_next_bit((((&raw mut (dependent_bitmap))) as *const u64), (((13 as i32)) as u64), ((j) as u64))) as i32); j = __v; __v }; ((j) < ((13 as i32))) }) { break '__kf_loop_1; }
            dep_controller = (*((((&raw mut (*(controller)).dependent_controller)) as *mut *mut cam_irq_controller)).wrapping_offset((j) as isize));
            if (!(!(dep_controller).is_null())) {
                { cam_print_log((3 as i32), (23 as i32), (1 as i32), ((b"cam_irq_controller_dep_reg_read\0".as_ptr()) as *const u8), (1051 as i32), ((b"%s[%d] is undefined\0".as_ptr()) as *const u8), (((&raw mut (*(controller)).name)) as *mut u8), j);
 };
                continue '__kf_loop_1;
            }
            if (*(need_reg_read).wrapping_offset((j) as isize)) {
                { if core::hint::unlikely((((((debug_mdl) & ((8388608 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (23 as i32), (4 as i32), ((b"cam_irq_controller_dep_reg_read\0".as_ptr()) as *const u8), (1057 as i32), ((b"Reading dependent registers for %s\0".as_ptr()) as *const u8), (((&raw mut (*(dep_controller)).name)) as *mut u8));
 };
}
 };
                __cam_irq_controller_read_registers(dep_controller);
            } else {
                { if core::hint::unlikely((((((debug_mdl) & ((8388608 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (23 as i32), (4 as i32), ((b"cam_irq_controller_dep_reg_read\0".as_ptr()) as *const u8), (1061 as i32), ((b"Sanitize registers for %s\0".as_ptr()) as *const u8), (((&raw mut (*(dep_controller)).name)) as *mut u8));
 };
}
 };
                __cam_irq_controller_sanitize_clear_registers(dep_controller);
            }
            if ((*(dep_controller)).dependent_bitmap) != 0 {
                cam_irq_controller_lock(dep_controller);
                cam_irq_controller_get_need_reg_read(dep_controller, (((&raw mut (need_dep_reg_read))) as *mut bool));
                cam_irq_controller_dep_reg_read(dep_controller, (((&raw mut (need_dep_reg_read))) as *mut bool));
                cam_irq_controller_unlock(dep_controller);
            }
        }
    }
}

// source line 1075
unsafe extern "C" fn cam_irq_controller_read_registers(mut controller: *mut cam_irq_controller) {
    let mut need_reg_read: [bool; 13] = { let mut __init: [bool; 13] = core::mem::zeroed();
__init[0] = ((0 as i32)) != 0;
__init };
    __cam_irq_controller_read_registers(controller);
    if ((*(controller)).dependent_bitmap) != 0 {
        cam_irq_controller_get_need_reg_read(controller, (((&raw mut (need_reg_read))) as *mut bool));
        cam_irq_controller_dep_reg_read(controller, (((&raw mut (need_reg_read))) as *mut bool));
    }
    if ((((*(controller)).global_irq_cmd_offset) != 0) && (((((*(controller)).delayed_global_clear) as i32)) != 0)) {
        cam_io_w_mb((*(controller)).global_clear_bitmask, ((((*(controller)).mem_base) as *mut u8).wrapping_offset(((*(controller)).global_irq_cmd_offset) as isize) as *mut core::ffi::c_void));
        { if core::hint::unlikely((((((debug_mdl) & ((8388608 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (23 as i32), (4 as i32), ((b"cam_irq_controller_read_registers\0".as_ptr()) as *const u8), (1090 as i32), ((b"Delayed Global Clear done from %s\0".as_ptr()) as *const u8), (((&raw mut (*(controller)).name)) as *mut u8));
 };
}
 };
    }
}

// source line 1094
unsafe extern "C" fn cam_irq_controller_process_th(mut controller: *mut cam_irq_controller, mut evt_grp: i32) {
    let mut irq_register: *mut cam_irq_register_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_register_obj);
    let mut need_th_processing: [bool; 5] = { let mut __init: [bool; 5] = core::mem::zeroed();
__init[0] = ((0 as i32)) != 0;
__init };
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(controller)).num_registers))) { break '__kf_loop_1; }
            irq_register = (((((*(controller)).irq_register_arr).wrapping_offset((i) as isize))) as *mut cam_irq_register_obj);
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((5 as i32)))) { break '__kf_loop_2; }
                    if ((((*((((&raw mut (*(irq_register)).top_half_enable_mask)) as *mut u32)).wrapping_offset((j) as isize))) & ((((*((*(controller)).irq_status_arr).wrapping_offset((i) as isize))) | ((*(irq_register)).force_rd_mask))))) != 0 {
                        (*((((&raw mut (need_th_processing))) as *mut bool)).wrapping_offset((j) as isize)) = ((1 as i32)) != 0;
                    }
                    { if core::hint::unlikely((((((debug_mdl) & ((8388608 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (23 as i32), (4 as i32), ((b"cam_irq_controller_process_th\0".as_ptr()) as *const u8), (1110 as i32), ((b"reg:%d priority:%d need_th_processing = %d force_rd_mask: 0x%x\0".as_ptr()) as *const u8), i, j, (((*((((&raw mut (need_th_processing))) as *mut bool)).wrapping_offset((j) as isize))) as i32), (*(irq_register)).force_rd_mask);
 };
}
 };
                }
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((5 as i32)))) { break '__kf_loop_3; }
            if (*((((&raw mut (need_th_processing))) as *mut bool)).wrapping_offset((i) as isize)) {
                { if core::hint::unlikely((((((debug_mdl) & ((8388608 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (23 as i32), (4 as i32), ((b"cam_irq_controller_process_th\0".as_ptr()) as *const u8), (1117 as i32), ((b"(%s) Invoke TH processing priority:%d\0".as_ptr()) as *const u8), (((&raw mut (*(controller)).name)) as *mut u8), i);
 };
}
 };
                __cam_irq_controller_th_processing(controller, (((((((&raw mut (*(controller)).th_list_head)) as *mut list_head)).wrapping_offset((i) as isize))) as *mut list_head), evt_grp);
            }
        }
    }
}

// source line 1124
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_irq_controller_handle_irq(mut irq_num: i32, mut r#priv: *mut core::ffi::c_void, mut evt_grp: i32) -> u32 {
    let mut controller: *mut cam_irq_controller = ((r#priv) as *mut cam_irq_controller);
    if core::hint::unlikely((!(!(controller).is_null()))) {
        return (0 as u32);
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8388608 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (23 as i32), (4 as i32), ((b"cam_irq_controller_handle_irq\0".as_ptr()) as *const u8), (1133 as i32), ((b"Locking: %s IRQ Controller: [%pK], lock handle: %pK\0".as_ptr()) as *const u8), (((&raw mut (*(controller)).name)) as *mut u8), controller, (((&raw mut (*(controller)).lock)) as *mut spinlock));
 };
}
 };
    cam_irq_controller_lock(controller);
    if (!((*(controller)).is_dependent)) {
        cam_irq_controller_read_registers(controller);
    }
    cam_irq_controller_process_th(controller, evt_grp);
    cam_irq_controller_unlock(controller);
    { if core::hint::unlikely((((((debug_mdl) & ((8388608 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (23 as i32), (4 as i32), ((b"cam_irq_controller_handle_irq\0".as_ptr()) as *const u8), (1144 as i32), ((b"Unlocked: %s IRQ Controller: %pK, lock handle: %pK\0".as_ptr()) as *const u8), (((&raw mut (*(controller)).name)) as *mut u8), controller, (((&raw mut (*(controller)).lock)) as *mut spinlock));
 };
}
 };
    return (((1 as i32)) as u32);
}

// source line 1149
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_irq_controller_update_irq(mut irq_controller: *mut core::ffi::c_void, mut handle: u32, mut enable: bool, mut irq_mask: *mut u32) -> i32 {
    let mut controller: *mut cam_irq_controller = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_controller);
    let mut evt_handler: *mut cam_irq_evt_handler = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_evt_handler);
    let mut flags: u64 = 0 as u64;
    let mut i: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        controller = ((irq_controller) as *mut cam_irq_controller);
        evt_handler = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_evt_handler);
        flags = (0 as u64);
        rc = (0 as i32);
        if (!(!(controller).is_null())) {
            return rc;
        }
        flags = cam_irq_controller_lock_irqsave(controller);
        rc = cam_irq_controller_find_event_handle(controller, handle, (((&raw mut (evt_handler))) as *mut *mut cam_irq_evt_handler));
        if (rc) != 0 {
            break '__lbl_end;
        }
        __cam_irq_controller_disable_irq(controller, evt_handler);
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(controller)).num_registers))) { break '__kf_loop_1; }
                if enable {
                    { let __lp = ((((*(evt_handler)).evt_bit_mask_arr).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((*(irq_mask).wrapping_offset((i) as isize)))); *__lp = __nv; __nv };
                } else {
                    { let __lp = ((((*(evt_handler)).evt_bit_mask_arr).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((*(irq_mask).wrapping_offset((i) as isize)))))); *__lp = __nv; __nv };
                }
            }
        }
        __cam_irq_controller_enable_irq(controller, evt_handler);
        cam_irq_controller_clear_irq(controller, evt_handler);
    } // label: end
    cam_irq_controller_unlock_irqrestore(controller, flags);
    return rc;
    0 as i32
}

