// ===========================================================================
// LAYER 1: Module Core Logic — jpeg_enc_soc
// Source: qcom/opensource/camera-kernel/drivers/cam_jpeg/jpeg_hw/jpeg_enc_hw/jpeg_enc_soc.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 18
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_jpeg_enc_init_soc_resources(mut soc_info: *mut cam_hw_soc_info, mut jpeg_enc_irq_handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, mut data: *mut core::ffi::c_void) -> i32 {
    let mut soc_private: *mut cam_jpeg_enc_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_enc_soc_private);
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut num_pid: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut irq_data: [*mut core::ffi::c_void; 2] = core::mem::zeroed::<[*mut core::ffi::c_void; 2]>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
        num_pid = (0 as i32);
        i = (0 as i32);
        irq_data = { let mut __init: [*mut core::ffi::c_void; 2] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
        soc_private = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((20u64), (3264 as u32), ((b"cam_jpeg_enc_init_soc_resources\0".as_ptr()) as *const u8), (28 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((20u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((20u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_jpeg_enc_soc_private);
        if (!(!(soc_private).is_null())) {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_jpeg_enc_init_soc_resources\0".as_ptr()) as *const u8), (30 as i32), ((b"Error! soc_private Alloc Failed\0".as_ptr()) as *const u8));
 };
}
 };
            return ((12 as i32)).wrapping_neg();
        }
        (*(soc_info)).soc_private = ((soc_private) as *mut core::ffi::c_void);
        rc = cam_soc_util_get_dt_properties(soc_info);
        if (rc) != 0 {
            return rc;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(soc_info)).irq_count))) { break '__kf_loop_1; }
                (*((((&raw mut (irq_data))) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize)) = data;
            }
        }
        rc = cam_soc_util_request_platform_resource(soc_info, jpeg_enc_irq_handler, (((((((&raw mut (irq_data))) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize))) as *mut *mut core::ffi::c_void));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_enc_init_soc_resources\0".as_ptr()) as *const u8), (45 as i32), ((b"init soc failed %d\0".as_ptr()) as *const u8), rc);
 };
        }
        (*(soc_private)).num_pid = (0 as u32);
        (*(soc_private)).rd_mid = (!((0 as u32)));
        (*(soc_private)).wr_mid = (!((0 as u32)));
        pdev = (*(soc_info)).pdev;
        num_pid = of_property_count_u32_elems(((((*(pdev)).dev).of_node) as *const device_node), ((b"cam_hw_pid\0".as_ptr()) as *const u8));
        { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_enc_init_soc_resources\0".as_ptr()) as *const u8), (53 as i32), ((b"jpeg enc:%d pid count %d\0".as_ptr()) as *const u8), (*(soc_info)).index, num_pid);
 };
}
 };
        if ((((num_pid) <= ((0 as i32)))) || (((num_pid) > ((2 as i32))))) {
            break '__lbl_end;
        }
        (*(soc_private)).num_pid = ((num_pid) as u32);
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_pid))) { break '__kf_loop_2; }
                of_property_read_u32_index(((((*(pdev)).dev).of_node) as *const device_node), ((b"cam_hw_pid\0".as_ptr()) as *const u8), ((i) as u32), (((((((&raw mut (*(soc_private)).pid)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32));
            }
        }
        of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"cam_hw_rd_mid\0".as_ptr()) as *const u8), (((&raw mut (*(soc_private)).rd_mid)) as *mut u32));
        of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"cam_hw_wr_mid\0".as_ptr()) as *const u8), (((&raw mut (*(soc_private)).wr_mid)) as *mut u32));
    } // label: end
    return rc;
    0 as i32
}

// source line 72
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_jpeg_enc_enable_soc_resources(mut soc_info: *mut cam_hw_soc_info) -> i32 {
    let mut rc: i32 = cam_soc_util_enable_platform_resource(soc_info, ((1 as i32)).wrapping_neg(), ((1 as i32)) != 0, (((4 as i32)) as u32), ((1 as i32)) != 0);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_enc_enable_soc_resources\0".as_ptr()) as *const u8), (79 as i32), ((b"enable platform failed %d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 84
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_jpeg_enc_disable_soc_resources(mut soc_info: *mut cam_hw_soc_info) -> i32 {
    let mut rc: i32 = cam_soc_util_disable_platform_resource(soc_info, ((1 as i32)).wrapping_neg(), ((1 as i32)) != 0, ((1 as i32)) != 0);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_enc_disable_soc_resources\0".as_ptr()) as *const u8), (90 as i32), ((b"disable platform failed %d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

