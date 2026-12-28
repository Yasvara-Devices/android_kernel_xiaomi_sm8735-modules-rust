// ===========================================================================
// LAYER 1: Module Core Logic — ipe_soc
// Source: qcom/opensource/camera-kernel/drivers/cam_icp/icp_hw/ipe_hw/ipe_soc.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 18
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ipe_transfer_gdsc_control(mut soc_info: *mut cam_hw_soc_info) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    '__lbl_rgltr_set_mode_failed: {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(soc_info)).num_rgltr))) { break '__kf_loop_1; }
                rc = cam_wrapper_regulator_set_mode((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((i) as isize)), (((1 as i32)) as u32), (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_ipe_transfer_gdsc_control\0".as_ptr()) as *const u8), (28 as i32), ((b"Regulator set mode %s failed\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
 };
                    break '__lbl_rgltr_set_mode_failed;
                }
            }
        }
        return (0 as i32);
    } // label: rgltr_set_mode_failed
    {
        i = ((i).wrapping_sub((1 as i32)));
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((i) >= ((0 as i32)))) { break '__kf_loop_2; }
            if !((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((i) as isize))).is_null() {
                cam_wrapper_regulator_set_mode((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((i) as isize)), (((2 as i32)) as u32), (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
            }
        }
    }
    return rc;
    0 as i32
}

// source line 43
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ipe_get_gdsc_control(mut soc_info: *mut cam_hw_soc_info) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    '__lbl_rgltr_set_mode_failed: {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(soc_info)).num_rgltr))) { break '__kf_loop_1; }
                rc = cam_wrapper_regulator_set_mode((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((i) as isize)), (((2 as i32)) as u32), (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_ipe_get_gdsc_control\0".as_ptr()) as *const u8), (53 as i32), ((b"Regulator set mode %s failed\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
 };
                    break '__lbl_rgltr_set_mode_failed;
                }
            }
        }
        return (0 as i32);
    } // label: rgltr_set_mode_failed
    {
        i = ((i).wrapping_sub((1 as i32)));
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((i) >= ((0 as i32)))) { break '__kf_loop_2; }
            if !((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((i) as isize))).is_null() {
                cam_wrapper_regulator_set_mode((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((i) as isize)), (((1 as i32)) as u32), (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
            }
        }
    }
    return rc;
    0 as i32
}

// source line 68
unsafe extern "C" fn cam_ipe_get_dt_properties(mut soc_info: *mut cam_hw_soc_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut num_pid: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut of_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut ipe_soc_private: *mut cam_ipe_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ipe_soc_private);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        rc = (0 as i32);
        pdev = (*(soc_info)).pdev;
        of_node = ((*(pdev)).dev).of_node;
        ipe_soc_private = (((*(soc_info)).soc_private) as *mut cam_ipe_soc_private);
        rc = cam_soc_util_get_dt_properties(soc_info);
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_ipe_get_dt_properties\0".as_ptr()) as *const u8), (77 as i32), ((b"get ipe dt prop is failed\0".as_ptr()) as *const u8));
 };
            break '__lbl_end;
        }
        num_pid = of_property_count_u32_elems(((of_node) as *const device_node), ((b"cam_hw_pid\0".as_ptr()) as *const u8));
        { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_ipe_get_dt_properties\0".as_ptr()) as *const u8), (82 as i32), ((b"IPE pid count: %d\0".as_ptr()) as *const u8), num_pid);
 };
}
 };
        if ((num_pid) <= ((0 as i32))) {
            break '__lbl_end;
        }
        (*(ipe_soc_private)).pid = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(((((num_pid) as u64)).wrapping_mul((4u64))), (3264 as u32), ((b"cam_ipe_get_dt_properties\0".as_ptr()) as *const u8), (87 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(((((num_pid) as u64)).wrapping_mul((4u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(((((num_pid) as u64)).wrapping_mul((4u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } }) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kvmalloc_array_node_noprof(((num_pid) as u64), (4u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kvmalloc_array_node_noprof(((num_pid) as u64), (4u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } } })) as *mut u32);
        if (!(!((*(ipe_soc_private)).pid).is_null())) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_ipe_get_dt_properties\0".as_ptr()) as *const u8), (89 as i32), ((b"Failed at allocating memory for IPE hw pids\0".as_ptr()) as *const u8));
 };
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_pid))) { break '__kf_loop_1; }
                of_property_read_u32_index(((of_node) as *const device_node), ((b"cam_hw_pid\0".as_ptr()) as *const u8), ((i) as u32), (((((*(ipe_soc_private)).pid).wrapping_offset((i) as isize))) as *mut u32));
            }
        }
        (*(ipe_soc_private)).num_pid = ((num_pid) as u32);
    } // label: end
    return rc;
    0 as i32
}

// source line 102
unsafe extern "C" fn cam_ipe_request_platform_resource(mut soc_info: *mut cam_hw_soc_info, mut ipe_irq_handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut irq_data: [*mut core::ffi::c_void; 2] = { let mut __init: [*mut core::ffi::c_void; 2] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(soc_info)).irq_count))) { break '__kf_loop_1; }
            (*((((&raw mut (irq_data))) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize)) = data;
        }
    }
    rc = cam_soc_util_request_platform_resource(soc_info, ipe_irq_handler, (((((((&raw mut (irq_data))) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize))) as *mut *mut core::ffi::c_void));
    return rc;
}

// source line 117
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ipe_init_soc_resources(mut soc_info: *mut cam_hw_soc_info, mut ipe_irq_handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, mut irq_data: *mut core::ffi::c_void) -> i32 {
    let mut soc_private: *mut cam_ipe_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ipe_soc_private);
    let mut rc: i32 = (0 as i32);
    soc_private = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((16u64), (3264 as u32), ((b"cam_ipe_init_soc_resources\0".as_ptr()) as *const u8), (123 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((16u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((16u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_ipe_soc_private);
    if (!(!(soc_private).is_null())) {
        { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_ipe_init_soc_resources\0".as_ptr()) as *const u8), (125 as i32), ((b"Failed at allocating IPE soc_private\0".as_ptr()) as *const u8));
 };
}
 };
        return ((12 as i32)).wrapping_neg();
    }
    (*(soc_info)).soc_private = ((soc_private) as *mut core::ffi::c_void);
    rc = cam_ipe_get_dt_properties(soc_info);
    if ((rc) < ((0 as i32))) {
        return rc;
    }
    rc = cam_ipe_request_platform_resource(soc_info, ipe_irq_handler, irq_data);
    if ((rc) < ((0 as i32))) {
        return rc;
    }
    return rc;
}

// source line 142
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ipe_deinit_soc_resources(mut soc_info: *mut cam_hw_soc_info) {
    let mut rc: i32 = (0 as i32);
    let mut soc_private: *mut cam_ipe_soc_private = (((*(soc_info)).soc_private) as *mut cam_ipe_soc_private);
    if !(soc_private).is_null() {
        if !((*(soc_private)).pid).is_null() {
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(soc_private)).pid) as *const core::ffi::c_void)); } } else { { kvfree((((*(soc_private)).pid) as *const core::ffi::c_void)); } });
            (*(soc_private)).pid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        }
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((soc_private) as *const core::ffi::c_void)); } } else { { kvfree(((soc_private) as *const core::ffi::c_void)); } });
        soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ipe_soc_private);
    }
    rc = cam_soc_util_release_platform_resource(soc_info);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (2 as i32), ((b"cam_ipe_deinit_soc_resources\0".as_ptr()) as *const u8), (160 as i32), ((b"release platform resources fail\0".as_ptr()) as *const u8));
 };
    }
}

// source line 163
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ipe_enable_soc_resources(mut soc_info: *mut cam_hw_soc_info) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = cam_soc_util_enable_platform_resource(soc_info, ((1 as i32)).wrapping_neg(), ((1 as i32)) != 0, (((4 as i32)) as u32), ((0 as i32)) != 0);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_ipe_enable_soc_resources\0".as_ptr()) as *const u8), (170 as i32), ((b"enable platform failed\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    return rc;
}

// source line 177
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ipe_disable_soc_resources(mut soc_info: *mut cam_hw_soc_info, mut disable_clk: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = cam_soc_util_disable_platform_resource(soc_info, ((1 as i32)).wrapping_neg(), disable_clk, ((0 as i32)) != 0);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_ipe_disable_soc_resources\0".as_ptr()) as *const u8), (185 as i32), ((b"enable platform failed\0".as_ptr()) as *const u8));
 };
    }
    return rc;
}

// source line 190
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ipe_update_clk_rate(mut soc_info: *mut cam_hw_soc_info, mut clk_rate: *mut u32) -> i32 {
    let mut src_clk_idx: i32 = 0 as i32;
    if (!(!(soc_info).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    src_clk_idx = (*(soc_info)).src_clk_idx;
    if (((((((((*((((&raw mut (*(soc_info)).clk_level_valid)) as *mut bool)).wrapping_offset(((8 as i32)) as isize))) as i32)) == ((1 as i32)))) && ((((*((((((((&raw mut (*(soc_info)).clk_rate)) as *mut [i32; 32])).wrapping_offset(((8 as i32)) as isize))) as *mut i32)).wrapping_offset((src_clk_idx) as isize))) != ((0 as i32)))))) && ((((*(clk_rate))) > ((((*((((((((&raw mut (*(soc_info)).clk_rate)) as *mut [i32; 32])).wrapping_offset(((8 as i32)) as isize))) as *mut i32)).wrapping_offset((src_clk_idx) as isize))) as u32))))) {
        { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_ipe_update_clk_rate\0".as_ptr()) as *const u8), (205 as i32), ((b"clk_rate %d greater than max, reset to %d\0".as_ptr()) as *const u8), (*(clk_rate)), (*((((((((&raw mut (*(soc_info)).clk_rate)) as *mut [i32; 32])).wrapping_offset(((8 as i32)) as isize))) as *mut i32)).wrapping_offset((src_clk_idx) as isize)));
 };
}
 };
        (*(clk_rate)) = (((*((((((((&raw mut (*(soc_info)).clk_rate)) as *mut [i32; 32])).wrapping_offset(((8 as i32)) as isize))) as *mut i32)).wrapping_offset((src_clk_idx) as isize))) as u32);
    }
    return cam_soc_util_set_src_clk_rate(soc_info, ((1 as i32)).wrapping_neg(), (((*(clk_rate))) as u64), (0 as u64));
}

// source line 212
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ipe_toggle_clk(mut soc_info: *mut cam_hw_soc_info, mut clk_enable: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    if clk_enable {
        rc = cam_soc_util_clk_enable_default(soc_info, ((1 as i32)).wrapping_neg(), (((4 as i32)) as u32));
    } else {
        cam_soc_util_clk_disable_default(soc_info, ((1 as i32)).wrapping_neg());
    }
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_ipe_toggle_clk\0".as_ptr()) as *const u8), (221 as i32), ((b"%s IPE clock\0".as_ptr()) as *const u8), (if (((clk_enable) as i32)) != 0 { ((b"Enable\0".as_ptr()) as *mut u8) } else { ((b"Disable\0".as_ptr()) as *mut u8) }));
 };
}
 };
    return rc;
}

