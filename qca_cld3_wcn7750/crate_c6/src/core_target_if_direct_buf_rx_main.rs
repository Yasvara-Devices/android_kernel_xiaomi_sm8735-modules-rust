// ===========================================================================
// LAYER 1: Module Core Logic — target_if_direct_buf_rx_main
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/target_if/direct_buf_rx/src/target_if_direct_buf_rx_main.c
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
    pub static g_dbr_module_name: [module_name; 4] = unsafe { { let mut __init: [module_name; 4] = core::mem::zeroed();
__init[0].module_name_str[0] = 83u8;
__init[0].module_name_str[1] = 80u8;
__init[0].module_name_str[2] = 69u8;
__init[0].module_name_str[3] = 67u8;
__init[0].module_name_str[4] = 84u8;
__init[0].module_name_str[5] = 82u8;
__init[0].module_name_str[6] = 65u8;
__init[0].module_name_str[7] = 76u8;
__init[1].module_name_str[0] = 67u8;
__init[1].module_name_str[1] = 70u8;
__init[1].module_name_str[2] = 82u8;
__init[2].module_name_str[0] = 67u8;
__init[2].module_name_str[1] = 66u8;
__init[2].module_name_str[2] = 70u8;
__init } };
}
use __globals::g_dbr_module_name;

// source line 43
unsafe extern "C" fn populate_target_support_flag(mut pdev: *mut wlan_objmgr_pdev) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut dbr_ring_cap: *mut wlan_psoc_host_dbr_ring_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_dbr_ring_caps);
    let mut num_dbr_ring_caps: u8 = 0 as u8;
    let mut cap_idx: u8 = 0 as u8;
    let mut pdev_id: u8 = 0 as u8;
    let mut srng_idx: u8 = 0 as u8;
    let mut mod_id: u8 = 0 as u8;
    let mut tgt_psoc_info: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    let mut dbr_pdev_obj: *mut direct_buf_rx_pdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_pdev_obj);
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"populate_target_support_flag\0".as_ptr()) as *const u8));
        return;
    }
    tgt_psoc_info = wlan_psoc_get_tgt_if_handle(psoc);
    if (!(!(tgt_psoc_info).is_null())) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_psoc_info is null\0".as_ptr()) as *const u8), ((b"populate_target_support_flag\0".as_ptr()) as *const u8));
        return;
    }
    dbr_pdev_obj = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((8 as i32)) as u32))) as *mut direct_buf_rx_pdev_obj);
    if (!(!(dbr_pdev_obj).is_null())) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get dbr pdev obj\0".as_ptr()) as *const u8), ((b"populate_target_support_flag\0".as_ptr()) as *const u8));
        return;
    }
    num_dbr_ring_caps = ((target_psoc_get_num_dbr_ring_caps(tgt_psoc_info)) as u8);
    dbr_ring_cap = target_psoc_get_dbr_ring_caps(tgt_psoc_info);
    pdev_id = wlan_objmgr_pdev_get_pdev_id(pdev);
    {
        cap_idx = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cap_idx; let __nv = (__old).wrapping_add(1); cap_idx = __nv; __old }; }
            if !(((((cap_idx) as i32)) < (((num_dbr_ring_caps) as i32)))) { break '__kf_loop_1; }
            if ((((*(dbr_ring_cap).wrapping_offset((cap_idx) as isize))).pdev_id) == (((pdev_id) as u32))) {
                mod_id = ((((*(dbr_ring_cap).wrapping_offset((cap_idx) as isize))).mod_id) as u8);
                {
                    srng_idx = (0 as u8);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = srng_idx; let __nv = (__old).wrapping_add(1); srng_idx = __nv; __old }; }
                        if !(((((srng_idx) as i32)) < ((2 as i32)))) { break '__kf_loop_2; }
                        ((*((((((*(dbr_pdev_obj)).dbr_mod_param).wrapping_offset((mod_id) as isize))) as *mut direct_buf_rx_module_param)).wrapping_offset((srng_idx) as isize))).target_support = ((1 as i32)) != 0;
                    }
                }
            }
        }
    }
}

// source line 84
unsafe extern "C" fn populate_dbr_cap_mod_param(mut pdev: *mut wlan_objmgr_pdev, mut mod_param: *mut direct_buf_rx_module_param) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut dbr_ring_cap: *mut wlan_psoc_host_dbr_ring_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_dbr_ring_caps);
    let mut cap_idx: u8 = 0 as u8;
    let mut cap_found: bool = ((0 as i32)) != 0;
    let mut mod_id: u32 = (*(mod_param)).mod_id;
    let mut num_dbr_ring_caps: u32 = 0 as u32;
    let mut pdev_id: u32 = 0 as u32;
    let mut tgt_psoc_info: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"populate_dbr_cap_mod_param\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    tgt_psoc_info = wlan_psoc_get_tgt_if_handle(psoc);
    if (!(!(tgt_psoc_info).is_null())) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_psoc_info is null\0".as_ptr()) as *const u8), ((b"populate_dbr_cap_mod_param\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    num_dbr_ring_caps = target_psoc_get_num_dbr_ring_caps(tgt_psoc_info);
    dbr_ring_cap = target_psoc_get_dbr_ring_caps(tgt_psoc_info);
    pdev_id = (((*(mod_param)).pdev_id) as u32);
    {
        cap_idx = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cap_idx; let __nv = (__old).wrapping_add(1); cap_idx = __nv; __old }; }
            if !(((((cap_idx) as u32)) < (num_dbr_ring_caps))) { break '__kf_loop_1; }
            if ((((*(dbr_ring_cap).wrapping_offset((cap_idx) as isize))).pdev_id) == (pdev_id)) {
                if ((((*(dbr_ring_cap).wrapping_offset((cap_idx) as isize))).mod_id) == (mod_id)) {
                    (*((*(mod_param)).dbr_ring_cap)).ring_elems_min = ((*(dbr_ring_cap).wrapping_offset((cap_idx) as isize))).ring_elems_min;
                    (*((*(mod_param)).dbr_ring_cap)).min_buf_size = ((*(dbr_ring_cap).wrapping_offset((cap_idx) as isize))).min_buf_size;
                    (*((*(mod_param)).dbr_ring_cap)).min_buf_align = ((*(dbr_ring_cap).wrapping_offset((cap_idx) as isize))).min_buf_align;
                    cap_found = ((1 as i32)) != 0;
                }
            }
        }
    }
    if (!(cap_found)) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No cap found for module %d in pdev %d\0".as_ptr()) as *const u8), ((b"populate_dbr_cap_mod_param\0".as_ptr()) as *const u8), mod_id, pdev_id);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 137
#[inline(always)]
unsafe extern "C" fn check_target_support(mut dbr_pdev_obj: *mut direct_buf_rx_pdev_obj, mut mod_id: u8) -> bool {
    return ((*((((((*(dbr_pdev_obj)).dbr_mod_param).wrapping_offset((mod_id) as isize))) as *mut direct_buf_rx_module_param)).wrapping_offset(((0 as i32)) as isize))).target_support;
}

// source line 304
#[inline(always)]
unsafe extern "C" fn target_if_direct_buf_rx_alloc_mod_debug(mut dbr_pdev_obj: *mut direct_buf_rx_pdev_obj) -> u32 {
    return (0 as u32);
}

// source line 310
#[inline(always)]
unsafe extern "C" fn target_if_direct_buf_rx_free_mod_debug(mut dbr_pdev_obj: *mut direct_buf_rx_pdev_obj) {
}

// source line 364
#[inline(always)]
unsafe extern "C" fn target_if_direct_buf_pdev_debugfs_init(mut pdev: *mut wlan_objmgr_pdev) {
}

// source line 369
#[inline(always)]
unsafe extern "C" fn target_if_direct_buf_pdev_debugfs_deinit(mut dbr_pdev_obj: *mut direct_buf_rx_pdev_obj) {
}

// source line 375
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_direct_buf_rx_pdev_create_handler(mut pdev: *mut wlan_objmgr_pdev, mut data: *mut core::ffi::c_void) -> u32 {
    let mut dbr_pdev_obj: *mut direct_buf_rx_pdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_pdev_obj);
    let mut dbr_psoc_obj: *mut direct_buf_rx_psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_psoc_obj);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = 0 as u32;
    '__lbl_dbr_mod_param_fail: {
        '__lbl_dbr_mod_debug_fail: {
            __qdf_trace_noop((((91 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
            if (!(!(pdev).is_null())) {
                qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev context passed is null\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_pdev_create_handler\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            psoc = wlan_pdev_get_psoc(pdev);
            if (!(!(psoc).is_null())) {
                qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_pdev_create_handler\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            dbr_psoc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((8 as i32)) as u32))) as *mut direct_buf_rx_psoc_obj);
            if (!(!(dbr_psoc_obj).is_null())) {
                qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dir buf rx psoc object is null\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_pdev_create_handler\0".as_ptr()) as *const u8));
                return (((16 as i32)) as u32);
            }
            dbr_pdev_obj = ((__qdf_mem_malloc((16u64), ((b"target_if_direct_buf_rx_pdev_create_handler\0".as_ptr()) as *const u8), (((406 as i32)) as u32))) as *mut direct_buf_rx_pdev_obj);
            if (!(!(dbr_pdev_obj).is_null())) {
                return (((2 as i32)) as u32);
            }
            status = wlan_objmgr_pdev_component_obj_attach(pdev, (((8 as i32)) as u32), ((dbr_pdev_obj) as *mut core::ffi::c_void), (0 as u32));
            if ((status) != ((0 as u32))) {
                qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to attach dir buf rx component %d\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_pdev_create_handler\0".as_ptr()) as *const u8), status);
                __qdf_mem_free(((dbr_pdev_obj) as *mut core::ffi::c_void));
                return status;
            }
            (*((((&raw mut (*(dbr_psoc_obj)).dbr_pdev_obj)) as *mut *mut direct_buf_rx_pdev_obj)).wrapping_offset((wlan_objmgr_pdev_get_pdev_id(pdev)) as isize)) = dbr_pdev_obj;
            (*(dbr_pdev_obj)).num_modules = (((4 as i32)) as u32);
            __qdf_trace_noop((((91 as i32)) as u32), ((b"sring number = %d\0".as_ptr()) as *const u8), (2 as i32));
            (*(dbr_pdev_obj)).dbr_mod_param = ((__qdf_mem_malloc((448 as u64), ((b"target_if_direct_buf_rx_pdev_create_handler\0".as_ptr()) as *const u8), (((430 as i32)) as u32))) as *mut [direct_buf_rx_module_param; 2]);
            if (!(!((*(dbr_pdev_obj)).dbr_mod_param).is_null())) {
                qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: alloc dbr mod param fail\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_pdev_create_handler\0".as_ptr()) as *const u8));
                break '__lbl_dbr_mod_param_fail;
            }
            populate_target_support_flag(pdev);
            if ((target_if_direct_buf_rx_alloc_mod_debug(dbr_pdev_obj)) != ((0 as u32))) {
                break '__lbl_dbr_mod_debug_fail;
            }
            target_if_direct_buf_pdev_debugfs_init(pdev);
            return (0 as u32);
        } // label: dbr_mod_debug_fail
        __qdf_mem_free((((*(dbr_pdev_obj)).dbr_mod_param) as *mut core::ffi::c_void));
    } // label: dbr_mod_param_fail
    wlan_objmgr_pdev_component_obj_detach(pdev, (((8 as i32)) as u32), ((dbr_pdev_obj) as *mut core::ffi::c_void));
    __qdf_mem_free(((dbr_pdev_obj) as *mut core::ffi::c_void));
    return (((2 as i32)) as u32);
    0 as u32
}

// source line 459
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_direct_buf_rx_pdev_destroy_handler(mut pdev: *mut wlan_objmgr_pdev, mut data: *mut core::ffi::c_void) -> u32 {
    let mut dbr_pdev_obj: *mut direct_buf_rx_pdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_pdev_obj);
    let mut status: u32 = 0 as u32;
    let mut num_modules: u8 = 0 as u8;
    let mut mod_idx: u8 = 0 as u8;
    let mut srng_id: u8 = 0 as u8;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev context passed is null\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_pdev_destroy_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    dbr_pdev_obj = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((8 as i32)) as u32))) as *mut direct_buf_rx_pdev_obj);
    if (!(!(dbr_pdev_obj).is_null())) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dir buf rx object is null\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_pdev_destroy_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    num_modules = (((*(dbr_pdev_obj)).num_modules) as u8);
    {
        mod_idx = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = mod_idx; let __nv = (__old).wrapping_add(1); mod_idx = __nv; __old }; }
            if !(((((mod_idx) as i32)) < (((num_modules) as i32)))) { break '__kf_loop_1; }
            if (!(check_target_support(dbr_pdev_obj, mod_idx))) {
                continue '__kf_loop_1;
            }
            target_if_dbr_stop_ring_debug(pdev, mod_idx);
            {
                srng_id = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = srng_id; let __nv = (__old).wrapping_add(1); srng_id = __nv; __old }; }
                    if !(((((srng_id) as i32)) < ((2 as i32)))) { break '__kf_loop_2; }
                    target_if_deinit_dbr_ring(pdev, dbr_pdev_obj, ((mod_idx) as u32), srng_id);
                }
            }
        }
    }
    target_if_direct_buf_pdev_debugfs_deinit(dbr_pdev_obj);
    target_if_direct_buf_rx_free_mod_debug(dbr_pdev_obj);
    __qdf_mem_free((((*(dbr_pdev_obj)).dbr_mod_param) as *mut core::ffi::c_void));
    (*(dbr_pdev_obj)).dbr_mod_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut [direct_buf_rx_module_param; 2]);
    status = wlan_objmgr_pdev_component_obj_detach(pdev, (((8 as i32)) as u32), ((dbr_pdev_obj) as *mut core::ffi::c_void));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to detach dir buf rx component %d\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_pdev_destroy_handler\0".as_ptr()) as *const u8), status);
    }
    __qdf_mem_free(((dbr_pdev_obj) as *mut core::ffi::c_void));
    return status;
}

// source line 775
#[inline(always)]
unsafe extern "C" fn target_if_dbr_init_mem_list(mut dbr_psoc_obj: *mut direct_buf_rx_psoc_obj) {
}

// source line 780
#[inline(always)]
unsafe extern "C" fn target_if_dbr_deinit_mem_list(mut dbr_psoc_obj: *mut direct_buf_rx_psoc_obj) {
}

// source line 785
unsafe extern "C" fn target_if_dbr_mem_get(mut pdev: *mut wlan_objmgr_pdev, mut size: *mut u32, mut offset: *mut u8, mut align: u32, mut mod_id: u32) -> *mut core::ffi::c_void {
    let mut vaddr_unaligned: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut vaddr_aligned: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut paddr_aligned: u64 = 0 as u64;
    let mut paddr_unaligned: u64 = 0 as u64;
    vaddr_aligned = qdf_aligned_malloc_fl(size, (((&raw mut (vaddr_unaligned))) as *mut *mut core::ffi::c_void), (((&raw mut (paddr_unaligned))) as *mut u64), (((&raw mut (paddr_aligned))) as *mut u64), align, ((b"target_if_dbr_mem_get\0".as_ptr()) as *const u8), (((793 as i32)) as u32));
    if (!(!(vaddr_aligned).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    (*(offset)) = (((((((vaddr_aligned) as usize as isize).wrapping_sub((vaddr_unaligned) as usize as isize))) as i64)) as u8);
    return vaddr_unaligned;
}

// source line 802
#[inline(always)]
unsafe extern "C" fn target_if_dbr_mem_put(mut pdev: *mut wlan_objmgr_pdev, mut size: u32, mut vaddr_unaligned: *mut core::ffi::c_void, mut offset: u8, mut align: u32, mut mod_id: u32) {
    __qdf_mem_free(vaddr_unaligned);
}

// source line 810
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_direct_buf_rx_psoc_create_handler(mut psoc: *mut wlan_objmgr_psoc, mut data: *mut core::ffi::c_void) -> u32 {
    let mut dbr_psoc_obj: *mut direct_buf_rx_psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_psoc_obj);
    let mut status: u32 = 0 as u32;
    '__lbl_attach_error: {
        __qdf_trace_noop((((91 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc context passed is null\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_psoc_create_handler\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        dbr_psoc_obj = ((__qdf_mem_malloc((32u64), ((b"target_if_direct_buf_rx_psoc_create_handler\0".as_ptr()) as *const u8), (((823 as i32)) as u32))) as *mut direct_buf_rx_psoc_obj);
        if (!(!(dbr_psoc_obj).is_null())) {
            return (((2 as i32)) as u32);
        }
        __qdf_trace_noop((((91 as i32)) as u32), ((b"Dbr psoc obj %pK\0".as_ptr()) as *const u8), dbr_psoc_obj);
        target_if_dbr_init_mem_list(dbr_psoc_obj);
        status = wlan_objmgr_psoc_component_obj_attach(psoc, (((8 as i32)) as u32), ((dbr_psoc_obj) as *mut core::ffi::c_void), (0 as u32));
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to attach dir buf rx component %d\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_psoc_create_handler\0".as_ptr()) as *const u8), status);
            break '__lbl_attach_error;
        }
        (*(dbr_psoc_obj)).handler_ctx = (((1 as i32)) as u32);
        return status;
    } // label: attach_error
    __qdf_mem_free(((dbr_psoc_obj) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 852
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_direct_buf_rx_psoc_destroy_handler(mut psoc: *mut wlan_objmgr_psoc, mut data: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut dbr_psoc_obj: *mut direct_buf_rx_psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_psoc_obj);
    __qdf_trace_noop((((91 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    dbr_psoc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((8 as i32)) as u32))) as *mut direct_buf_rx_psoc_obj);
    if (!(!(dbr_psoc_obj).is_null())) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dir buf rx psoc obj is null\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_psoc_destroy_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    target_if_dbr_deinit_mem_list(dbr_psoc_obj);
    status = wlan_objmgr_psoc_component_obj_detach(psoc, (((8 as i32)) as u32), ((dbr_psoc_obj) as *mut core::ffi::c_void));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to detach dir buf rx component %d\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_psoc_destroy_handler\0".as_ptr()) as *const u8), status);
    }
    __qdf_mem_free(((dbr_psoc_obj) as *mut core::ffi::c_void));
    return status;
}

// source line 1279
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_dbr_stop_ring_debug(mut pdev: *mut wlan_objmgr_pdev, mut mod_id: u8) -> u32 {
    return (0 as u32);
}

// source line 1285
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_dbr_start_ring_debug(mut pdev: *mut wlan_objmgr_pdev, mut mod_id: u8, mut num_ring_debug_entries: u32) -> u32 {
    return (0 as u32);
}

// source line 1292
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_dbr_start_buffer_poisoning(mut pdev: *mut wlan_objmgr_pdev, mut mod_id: u8, mut value: u32) -> u32 {
    return (0 as u32);
}

// source line 1298
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_dbr_stop_buffer_poisoning(mut pdev: *mut wlan_objmgr_pdev, mut mod_id: u8) -> u32 {
    return (0 as u32);
}

// source line 1305
unsafe extern "C" fn target_if_dbr_debug_poison_buffer(mut pdev: *mut wlan_objmgr_pdev, mut mod_id: u32, mut aligned_vaddr: *mut core::ffi::c_void, mut size: u32) -> u32 {
    return (0 as u32);
}

// source line 1312
#[inline(always)]
unsafe extern "C" fn target_if_dbr_qdf_show_ring_debug(mut pdev: *mut wlan_objmgr_pdev, mut mod_id: u8, mut srng_id: u8) {
}

// source line 1319
unsafe extern "C" fn target_if_dbr_replenish_ring(mut pdev: *mut wlan_objmgr_pdev, mut mod_param: *mut direct_buf_rx_module_param, mut aligned_vaddr: *mut core::ffi::c_void, mut cookie: u32) -> u32 {
    let mut ring_entry: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut dw_lo: u32 = 0 as u32;
    let mut dw_hi: u32 = (0 as u32);
    let mut map_status: u32 = 0 as u32;
    let mut hal_soc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut srng: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut paddr: u64 = 0 as u64;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut dbr_psoc_obj: *mut direct_buf_rx_psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_psoc_obj);
    let mut dbr_ring_cfg: *mut direct_buf_rx_ring_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_ring_cfg);
    let mut dbr_ring_cap: *mut direct_buf_rx_ring_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_ring_cap);
    let mut dbr_buf_pool: *mut direct_buf_rx_buf_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_buf_info);
    dbr_ring_cfg = (*(mod_param)).dbr_ring_cfg;
    dbr_ring_cap = (*(mod_param)).dbr_ring_cap;
    dbr_buf_pool = (*(mod_param)).dbr_buf_pool;
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_dbr_replenish_ring\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((cookie) >= ((*((*(mod_param)).dbr_ring_cfg)).num_ptr)) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid cookie %d\0".as_ptr()) as *const u8), ((b"target_if_dbr_replenish_ring\0".as_ptr()) as *const u8), cookie);
        return (((4 as i32)) as u32);
    }
    dbr_psoc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((8 as i32)) as u32))) as *mut direct_buf_rx_psoc_obj);
    if (!(!(dbr_psoc_obj).is_null())) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dir buf rx psoc object is null\0".as_ptr()) as *const u8), ((b"target_if_dbr_replenish_ring\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    hal_soc = (*(dbr_psoc_obj)).hal_soc;
    srng = (*(dbr_ring_cfg)).srng;
    if (!(!(aligned_vaddr).is_null())) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: aligned vaddr is null\0".as_ptr()) as *const u8), ((b"target_if_dbr_replenish_ring\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    target_if_dbr_debug_poison_buffer(pdev, (*(mod_param)).mod_id, aligned_vaddr, (*(dbr_ring_cap)).min_buf_size);
    map_status = qdf_mem_map_nbytes_single((*(dbr_psoc_obj)).osdev, aligned_vaddr, (((2 as i32)) as u32), (((*(dbr_ring_cap)).min_buf_size) as i32), (((&raw mut (paddr))) as *mut u64));
    if (map_status) != 0 {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mem map failed status = %d\0".as_ptr()) as *const u8), ((b"target_if_dbr_replenish_ring\0".as_ptr()) as *const u8), map_status);
        return (((16 as i32)) as u32);
    }
    {
        if (!((!(({ let __a: u64 = paddr; let __b: u64 = (((*(dbr_ring_cap)).min_buf_align) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0)))) {
        }
    }
    ((*(dbr_buf_pool).wrapping_offset((cookie) as isize))).paddr = paddr;
    hal_le_srng_access_start_in_cpu_order(((hal_soc) as *mut hal_soc_handle), ((srng) as *mut hal_ring_handle));
    ring_entry = ((hal_srng_src_get_next(hal_soc, ((srng) as *mut hal_ring_handle))) as *mut u32);
    if (!(!(ring_entry).is_null())) {
        target_if_dbr_qdf_show_ring_debug(pdev, (((*(mod_param)).mod_id) as u8), (*(mod_param)).srng_id);
        {
            {
            }
        }
    }
    dw_lo = ((((paddr) & ((((4294967295 as u32)) as u64)))) as u32);
    {
        { let __old = dw_hi; let __nv = (__old & ((((!((15 as i32)))) as u32))); dw_hi = __nv; __nv };
        { let __old = dw_hi; let __nv = (__old | (((((((paddr) >> (((32 as i32)) as u32))) & ((((15 as i32)) as u64)))) as u32))); dw_hi = __nv; __nv };
    }
    {
        { let __old = dw_hi; let __nv = (__old & ((((!((2147479552 as i32)))) as u32))); dw_hi = __nv; __nv };
        { let __old = dw_hi; let __nv = (__old | (((((cookie) << (((12 as i32)) as u32))) & ((((2147479552 as i32)) as u32))))); dw_hi = __nv; __nv };
    }
    (*(ring_entry)) = dw_lo;
    { let __old = ring_entry; let __nv = (__old).wrapping_offset(1); ring_entry = __nv; __old };
    (*(ring_entry)) = dw_hi;
    hal_srng_access_end(hal_soc, ((srng) as *mut hal_ring_handle));
    return (0 as u32);
}

// source line 1401
unsafe extern "C" fn target_if_dbr_fill_ring(mut pdev: *mut wlan_objmgr_pdev, mut mod_param: *mut direct_buf_rx_module_param, mut dbr_psoc_obj: *mut direct_buf_rx_psoc_obj) -> u32 {
    let mut idx: u32 = 0 as u32;
    let mut dbr_ring_cfg: *mut direct_buf_rx_ring_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_ring_cfg);
    let mut dbr_ring_cap: *mut direct_buf_rx_ring_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_ring_cap);
    let mut dbr_buf_pool: *mut direct_buf_rx_buf_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_buf_info);
    let mut buf_vaddr_unaligned: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut buf_vaddr_aligned: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut status: u32 = 0 as u32;
    let mut offset: u8 = 0 as u8;
    '__lbl_cleanup: {
        offset = (0 as u8);
        __qdf_trace_noop((((91 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        dbr_ring_cfg = (*(mod_param)).dbr_ring_cfg;
        dbr_ring_cap = (*(mod_param)).dbr_ring_cap;
        dbr_buf_pool = (*(mod_param)).dbr_buf_pool;
        {
            idx = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                if !(((idx) < ((((*(dbr_ring_cfg)).num_ptr).wrapping_sub((((1 as i32)) as u32)))))) { break '__kf_loop_1; }
                buf_vaddr_unaligned = target_if_dbr_mem_get(pdev, (((&raw mut (*(dbr_ring_cap)).min_buf_size)) as *mut u32), (((&raw mut (offset))) as *mut u8), (*(dbr_ring_cap)).min_buf_align, (*(mod_param)).mod_id);
                if (!(!(buf_vaddr_unaligned).is_null())) {
                    qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dir buf rx ring alloc failed\0".as_ptr()) as *const u8), ((b"target_if_dbr_fill_ring\0".as_ptr()) as *const u8));
                    status = (((2 as i32)) as u32);
                    break '__lbl_cleanup;
                }
                ((*(dbr_buf_pool).wrapping_offset((idx) as isize))).vaddr = buf_vaddr_unaligned;
                ((*(dbr_buf_pool).wrapping_offset((idx) as isize))).offset = offset;
                ((*(dbr_buf_pool).wrapping_offset((idx) as isize))).cookie = idx;
                buf_vaddr_aligned = (((buf_vaddr_unaligned) as *mut u8).wrapping_offset((((offset) as i32)) as isize) as *mut core::ffi::c_void);
                status = target_if_dbr_replenish_ring(pdev, mod_param, buf_vaddr_aligned, idx);
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: replenish failed with status : %d\0".as_ptr()) as *const u8), ((b"target_if_dbr_fill_ring\0".as_ptr()) as *const u8), status);
                    target_if_dbr_mem_put(pdev, (*(dbr_ring_cap)).min_buf_size, buf_vaddr_unaligned, offset, (*(dbr_ring_cap)).min_buf_align, (*(mod_param)).mod_id);
                    break '__lbl_cleanup;
                }
            }
        }
        __qdf_trace_noop((((91 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
        return (0 as u32);
    } // label: cleanup
    '__kf_loop_2: while ((idx) > ((0 as u32))) {
        { let __old = idx; let __nv = (__old).wrapping_sub(1); idx = __nv; __old };
        if (((*(dbr_buf_pool).wrapping_offset((idx) as isize))).paddr) != 0 {
            qdf_mem_unmap_nbytes_single((*(dbr_psoc_obj)).osdev, ((*(dbr_buf_pool).wrapping_offset((idx) as isize))).paddr, (((2 as i32)) as u32), (((*(dbr_ring_cap)).min_buf_size) as i32));
        }
        target_if_dbr_mem_put(pdev, (*(dbr_ring_cap)).min_buf_size, ((*(dbr_buf_pool).wrapping_offset((idx) as isize))).vaddr, ((*(dbr_buf_pool).wrapping_offset((idx) as isize))).offset, (*(dbr_ring_cap)).min_buf_align, (*(mod_param)).mod_id);
    }
    return status;
    0 as u32
}

// source line 1472
unsafe extern "C" fn target_if_dbr_init_ring(mut pdev: *mut wlan_objmgr_pdev, mut mod_param: *mut direct_buf_rx_module_param) -> u32 {
    let mut srng: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut num_entries: u32 = 0 as u32;
    let mut ring_alloc_size: u32 = 0 as u32;
    let mut max_entries: u32 = 0 as u32;
    let mut entry_size: u32 = 0 as u32;
    let mut paddr: u64 = 0 as u64;
    let mut ring_params: hal_srng_params = { let mut __init: hal_srng_params = core::mem::zeroed();
__init.ring_base_paddr = (0 as u64);
__init };
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut dbr_psoc_obj: *mut direct_buf_rx_psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_psoc_obj);
    let mut dbr_ring_cap: *mut direct_buf_rx_ring_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_ring_cap);
    let mut dbr_ring_cfg: *mut direct_buf_rx_ring_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_ring_cfg);
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((91 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_dbr_init_ring\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    dbr_psoc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((8 as i32)) as u32))) as *mut direct_buf_rx_psoc_obj);
    if (!(!(dbr_psoc_obj).is_null())) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dir buf rx psoc object is null\0".as_ptr()) as *const u8), ((b"target_if_dbr_init_ring\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((!(!((*(dbr_psoc_obj)).hal_soc).is_null()))) || ((!(!((*(dbr_psoc_obj)).osdev).is_null())))) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dir buf rx target attach failed\0".as_ptr()) as *const u8), ((b"target_if_dbr_init_ring\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    max_entries = hal_srng_max_entries((*(dbr_psoc_obj)).hal_soc, (20 as i32));
    entry_size = hal_srng_get_entrysize((*(dbr_psoc_obj)).hal_soc, (20 as i32));
    __qdf_trace_noop((((91 as i32)) as u32), ((b"Max Entries = %d\0".as_ptr()) as *const u8), max_entries);
    __qdf_trace_noop((((91 as i32)) as u32), ((b"Entry Size = %d\0".as_ptr()) as *const u8), entry_size);
    status = populate_dbr_cap_mod_param(pdev, mod_param);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Module cap population failed\0".as_ptr()) as *const u8), ((b"target_if_dbr_init_ring\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    dbr_ring_cap = (*(mod_param)).dbr_ring_cap;
    dbr_ring_cfg = (*(mod_param)).dbr_ring_cfg;
    num_entries = (if (((*(dbr_ring_cap)).ring_elems_min) > (max_entries)) { max_entries } else { (*(dbr_ring_cap)).ring_elems_min });
    __qdf_trace_noop((((91 as i32)) as u32), ((b"Num entries = %d\0".as_ptr()) as *const u8), num_entries);
    (*(dbr_ring_cfg)).num_ptr = num_entries;
    (*(mod_param)).dbr_buf_pool = ((__qdf_mem_malloc(((((num_entries) as u64)).wrapping_mul((32u64))), ((b"target_if_dbr_init_ring\0".as_ptr()) as *const u8), (((1528 as i32)) as u32))) as *mut direct_buf_rx_buf_info);
    if (!(!((*(mod_param)).dbr_buf_pool).is_null())) {
        return (((2 as i32)) as u32);
    }
    ring_alloc_size = ((((((num_entries).wrapping_mul(entry_size))).wrapping_add((((8 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)));
    (*(dbr_ring_cfg)).ring_alloc_size = ring_alloc_size;
    __qdf_trace_noop((((91 as i32)) as u32), ((b"dbr_psoc_obj %pK\0".as_ptr()) as *const u8), dbr_psoc_obj);
    (*(dbr_ring_cfg)).base_vaddr_unaligned = __qdf_mem_alloc_consistent((*(dbr_psoc_obj)).osdev, (((*((*(dbr_psoc_obj)).osdev)).dev) as *mut core::ffi::c_void), ((ring_alloc_size) as u64), (((&raw mut (paddr))) as *mut u64), ((b"target_if_dbr_init_ring\0".as_ptr()) as *const u8), (((1537 as i32)) as u32));
    __qdf_trace_noop((((91 as i32)) as u32), ((b"vaddr aligned allocated\0".as_ptr()) as *const u8));
    (*(dbr_ring_cfg)).base_paddr_unaligned = paddr;
    if (!(!((*(dbr_ring_cfg)).base_vaddr_unaligned).is_null())) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dir buf rx vaddr alloc failed\0".as_ptr()) as *const u8), ((b"target_if_dbr_init_ring\0".as_ptr()) as *const u8));
        __qdf_mem_free((((*(mod_param)).dbr_buf_pool) as *mut core::ffi::c_void));
        return (((2 as i32)) as u32);
    }
    (*(dbr_ring_cfg)).base_vaddr_aligned = (({ let mut __y: i32 = (8 as i32);
(({ let __a: u64 = (((((*(dbr_ring_cfg)).base_vaddr_unaligned) as u64)).wrapping_add(((((__y).wrapping_sub((1 as i32)))) as u64))); let __b: u64 = ((__y) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(((__y) as u64))) }) as *mut core::ffi::c_void);
    (ring_params).ring_base_vaddr = (*(dbr_ring_cfg)).base_vaddr_aligned;
    (*(dbr_ring_cfg)).base_paddr_aligned = { let mut __y: i32 = (8 as i32);
(({ let __a: u64 = (((*(dbr_ring_cfg)).base_paddr_unaligned).wrapping_add(((((__y).wrapping_sub((1 as i32)))) as u64))); let __b: u64 = ((__y) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(((__y) as u64))) };
    (ring_params).ring_base_paddr = (*(dbr_ring_cfg)).base_paddr_aligned;
    (ring_params).num_entries = num_entries;
    srng = hal_srng_setup((*(dbr_psoc_obj)).hal_soc, (20 as i32), (((*(mod_param)).mod_id) as i32), (((*(mod_param)).pdev_id) as i32), (((&raw mut (ring_params))) as *mut hal_srng_params), ((0 as i32)) != 0);
    if (!(!(srng).is_null())) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: srng setup failed\0".as_ptr()) as *const u8), ((b"target_if_dbr_init_ring\0".as_ptr()) as *const u8));
        __qdf_mem_free((((*(mod_param)).dbr_buf_pool) as *mut core::ffi::c_void));
        __qdf_mem_free_consistent((*(dbr_psoc_obj)).osdev, (((*((*(dbr_psoc_obj)).osdev)).dev) as *mut core::ffi::c_void), ((ring_alloc_size) as u64), (*(dbr_ring_cfg)).base_vaddr_unaligned, (*(dbr_ring_cfg)).base_paddr_unaligned, (0 as u64));
        return (((16 as i32)) as u32);
    }
    (*(dbr_ring_cfg)).srng = srng;
    (*(dbr_ring_cfg)).tail_idx_addr = hal_srng_get_tp_addr((*(dbr_psoc_obj)).hal_soc, ((srng) as *mut hal_ring_handle));
    (*(dbr_ring_cfg)).head_idx_addr = hal_srng_get_hp_addr((*(dbr_psoc_obj)).hal_soc, ((srng) as *mut hal_ring_handle));
    (*(dbr_ring_cfg)).buf_size = (*(dbr_ring_cap)).min_buf_size;
    status = target_if_dbr_fill_ring(pdev, mod_param, dbr_psoc_obj);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target if dbr fill ring failed\0".as_ptr()) as *const u8), ((b"target_if_dbr_init_ring\0".as_ptr()) as *const u8));
        __qdf_mem_free((((*(mod_param)).dbr_buf_pool) as *mut core::ffi::c_void));
        __qdf_mem_free_consistent((*(dbr_psoc_obj)).osdev, (((*((*(dbr_psoc_obj)).osdev)).dev) as *mut core::ffi::c_void), ((ring_alloc_size) as u64), (*(dbr_ring_cfg)).base_vaddr_unaligned, (*(dbr_ring_cfg)).base_paddr_unaligned, (0 as u64));
    }
    return status;
}

// source line 1592
unsafe extern "C" fn target_if_dbr_init_srng(mut pdev: *mut wlan_objmgr_pdev, mut mod_param: *mut direct_buf_rx_module_param) -> u32 {
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((91 as i32)) as u32), ((b"Init DBR srng\0".as_ptr()) as *const u8));
    if (!(!(mod_param).is_null())) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dir buf rx module param is null\0".as_ptr()) as *const u8), ((b"target_if_dbr_init_srng\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(mod_param)).dbr_ring_cap = ((__qdf_mem_malloc((12u64), ((b"target_if_dbr_init_srng\0".as_ptr()) as *const u8), (((1605 as i32)) as u32))) as *mut direct_buf_rx_ring_cap);
    if (!(!((*(mod_param)).dbr_ring_cap).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(mod_param)).dbr_ring_cfg = ((__qdf_mem_malloc((72u64), ((b"target_if_dbr_init_srng\0".as_ptr()) as *const u8), (((1612 as i32)) as u32))) as *mut direct_buf_rx_ring_cfg);
    if (!(!((*(mod_param)).dbr_ring_cfg).is_null())) {
        __qdf_mem_free((((*(mod_param)).dbr_ring_cap) as *mut core::ffi::c_void));
        return (((2 as i32)) as u32);
    }
    status = target_if_dbr_init_ring(pdev, mod_param);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DBR ring init failed\0".as_ptr()) as *const u8), ((b"target_if_dbr_init_srng\0".as_ptr()) as *const u8));
        __qdf_mem_free((((*(mod_param)).dbr_ring_cfg) as *mut core::ffi::c_void));
        __qdf_mem_free((((*(mod_param)).dbr_ring_cap) as *mut core::ffi::c_void));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 1631
unsafe extern "C" fn target_if_dbr_cfg_tgt(mut pdev: *mut wlan_objmgr_pdev, mut mod_param: *mut direct_buf_rx_module_param) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_hdl: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut dbr_cfg_req: direct_buf_rx_cfg_req = { let mut __init: direct_buf_rx_cfg_req = core::mem::zeroed();
__init.pdev_id = (0 as u32);
__init };
    let mut dbr_ring_cfg: *mut direct_buf_rx_ring_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_ring_cfg);
    let mut dbr_ring_cap: *mut direct_buf_rx_ring_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_ring_cap);
    let mut dbr_config: *mut dbr_module_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dbr_module_config);
    __qdf_trace_noop((((91 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_dbr_cfg_tgt\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    dbr_ring_cfg = (*(mod_param)).dbr_ring_cfg;
    dbr_ring_cap = (*(mod_param)).dbr_ring_cap;
    dbr_config = (((&raw mut (*(mod_param)).dbr_config)) as *mut dbr_module_config);
    wmi_hdl = lmac_get_pdev_wmi_handle(pdev);
    if (!(!(wmi_hdl).is_null())) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMI handle null. Can't send WMI CMD\0".as_ptr()) as *const u8), ((b"target_if_dbr_cfg_tgt\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    __qdf_trace_noop((((91 as i32)) as u32), ((b"Sending DBR Ring CFG to target\0".as_ptr()) as *const u8));
    (dbr_cfg_req).pdev_id = (((*(mod_param)).pdev_id) as u32);
    (dbr_cfg_req).mod_id = (*(mod_param)).mod_id;
    (dbr_cfg_req).base_paddr_lo = qdf_get_lower_32_bits((*(dbr_ring_cfg)).base_paddr_aligned);
    (dbr_cfg_req).base_paddr_hi = qdf_get_upper_32_bits((*(dbr_ring_cfg)).base_paddr_aligned);
    (dbr_cfg_req).head_idx_paddr_lo = qdf_get_lower_32_bits((*(dbr_ring_cfg)).head_idx_addr);
    (dbr_cfg_req).head_idx_paddr_hi = qdf_get_upper_32_bits((*(dbr_ring_cfg)).head_idx_addr);
    (dbr_cfg_req).tail_idx_paddr_lo = qdf_get_lower_32_bits((*(dbr_ring_cfg)).tail_idx_addr);
    (dbr_cfg_req).tail_idx_paddr_hi = qdf_get_upper_32_bits((*(dbr_ring_cfg)).tail_idx_addr);
    (dbr_cfg_req).num_elems = (*(dbr_ring_cap)).ring_elems_min;
    (dbr_cfg_req).buf_size = (*(dbr_ring_cap)).min_buf_size;
    (dbr_cfg_req).num_resp_per_event = (*(dbr_config)).num_resp_per_event;
    (dbr_cfg_req).event_timeout_ms = (*(dbr_config)).event_timeout_in_ms;
    __qdf_trace_noop((((91 as i32)) as u32), ((b"pdev id %d mod id %d base addr lo %x\nbase addr hi %x head idx addr lo %x\nhead idx addr hi %x tail idx addr lo %x\ntail idx addr hi %x num ptr %d\nnum resp %d event timeout %d\n\0".as_ptr()) as *const u8), (dbr_cfg_req).pdev_id, (dbr_cfg_req).mod_id, (dbr_cfg_req).base_paddr_lo, (dbr_cfg_req).base_paddr_hi, (dbr_cfg_req).head_idx_paddr_lo, (dbr_cfg_req).head_idx_paddr_hi, (dbr_cfg_req).tail_idx_paddr_lo, (dbr_cfg_req).tail_idx_paddr_hi, (dbr_cfg_req).num_elems, (dbr_cfg_req).num_resp_per_event, (dbr_cfg_req).event_timeout_ms);
    status = wmi_unified_dbr_ring_cfg(wmi_hdl, (((&raw mut (dbr_cfg_req))) as *mut direct_buf_rx_cfg_req));
    return status;
}

// source line 1699
unsafe extern "C" fn target_if_init_dbr_ring(mut pdev: *mut wlan_objmgr_pdev, mut dbr_pdev_obj: *mut direct_buf_rx_pdev_obj, mut mod_id: u32, mut srng_id: u8) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut mod_param: *mut direct_buf_rx_module_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_module_param);
    '__lbl_dbr_srng_init_failed: {
        status = (0 as u32);
        __qdf_trace_noop((((91 as i32)) as u32), ((b"Init DBR ring for module %d, srng %d\0".as_ptr()) as *const u8), mod_id, ((srng_id) as i32));
        if (!(!(dbr_pdev_obj).is_null())) {
            qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dir buf rx object is null\0".as_ptr()) as *const u8), ((b"target_if_init_dbr_ring\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        mod_param = (((((((((*(dbr_pdev_obj)).dbr_mod_param).wrapping_offset((mod_id) as isize))) as *mut direct_buf_rx_module_param)).wrapping_offset((srng_id) as isize))) as *mut direct_buf_rx_module_param);
        if (!(!(mod_param).is_null())) {
            qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dir buf rx module param is null\0".as_ptr()) as *const u8), ((b"target_if_init_dbr_ring\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        __qdf_trace_noop((((91 as i32)) as u32), ((b"mod_param %pK\0".as_ptr()) as *const u8), mod_param);
        (*(mod_param)).mod_id = mod_id;
        (*(mod_param)).pdev_id = srng_id;
        (*(mod_param)).srng_id = srng_id;
        status = target_if_dbr_init_srng(pdev, mod_param);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DBR ring init failed %d\0".as_ptr()) as *const u8), ((b"target_if_init_dbr_ring\0".as_ptr()) as *const u8), status);
            return status;
        }
        (*(mod_param)).srng_initialized = ((1 as i32)) != 0;
        status = target_if_dbr_cfg_tgt(pdev, mod_param);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DBR config to target failed %d\0".as_ptr()) as *const u8), ((b"target_if_init_dbr_ring\0".as_ptr()) as *const u8), status);
            break '__lbl_dbr_srng_init_failed;
        }
        return (0 as u32);
    } // label: dbr_srng_init_failed
    target_if_deinit_dbr_ring(pdev, dbr_pdev_obj, mod_id, srng_id);
    return status;
    0 as u32
}

// source line 1751
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_direct_buf_rx_module_register(mut pdev: *mut wlan_objmgr_pdev, mut mod_id: u8, mut dbr_config: *mut dbr_module_config, mut dbr_rsp_handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut direct_buf_rx_data) -> bool>) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut dbr_pdev_obj: *mut direct_buf_rx_pdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_pdev_obj);
    let mut config: *mut dbr_module_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dbr_module_config);
    let mut mod_param: *mut direct_buf_rx_module_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_module_param);
    let mut srng_id: u8 = 0 as u8;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev context passed is null\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_module_register\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!((dbr_rsp_handler).is_some())) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Response handler is null\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_module_register\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((((mod_id) as i32)) >= ((4 as i32))) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid module id\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_module_register\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    dbr_pdev_obj = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((8 as i32)) as u32))) as *mut direct_buf_rx_pdev_obj);
    if (!(!(dbr_pdev_obj).is_null())) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dir buf rx object is null\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_module_register\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((91 as i32)) as u32), ((b"Dbr pdev obj %pK\0".as_ptr()) as *const u8), dbr_pdev_obj);
    if (!(!((*(dbr_pdev_obj)).dbr_mod_param).is_null())) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dbr_pdev_obj->dbr_mod_param is NULL\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_module_register\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!(check_target_support(dbr_pdev_obj, mod_id))) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Module %d not supported in target\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_module_register\0".as_ptr()) as *const u8), ((mod_id) as i32));
        return (((11 as i32)) as u32);
    }
    {
        srng_id = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = srng_id; let __nv = (__old).wrapping_add(1); srng_id = __nv; __old }; }
            if !(((((srng_id) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            mod_param = (((((((((*(dbr_pdev_obj)).dbr_mod_param).wrapping_offset((mod_id) as isize))) as *mut direct_buf_rx_module_param)).wrapping_offset((srng_id) as isize))) as *mut direct_buf_rx_module_param);
            config = (((&raw mut (*(mod_param)).dbr_config)) as *mut dbr_module_config);
            (*(mod_param)).dbr_rsp_handler = dbr_rsp_handler;
            (*(config)) = (*(dbr_config));
            status = target_if_init_dbr_ring(pdev, dbr_pdev_obj, ((mod_id) as u32), srng_id);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: init dbr ring fail, srng_id %d, status %d\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_module_register\0".as_ptr()) as *const u8), ((srng_id) as i32), status);
            }
        }
    }
    return status;
}

// source line 1816
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_direct_buf_rx_module_unregister(mut pdev: *mut wlan_objmgr_pdev, mut mod_id: u8) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut dbr_pdev_obj: *mut direct_buf_rx_pdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_pdev_obj);
    let mut srng_id: u8 = 0 as u8;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev context passed is null\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_module_unregister\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((((mod_id) as i32)) >= ((4 as i32))) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid module id\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_module_unregister\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    dbr_pdev_obj = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((8 as i32)) as u32))) as *mut direct_buf_rx_pdev_obj);
    if (!(!(dbr_pdev_obj).is_null())) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dir buf rx object is null\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_module_unregister\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((91 as i32)) as u32), ((b"Dbr pdev obj %pK\0".as_ptr()) as *const u8), dbr_pdev_obj);
    if (!(!((*(dbr_pdev_obj)).dbr_mod_param).is_null())) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dbr_pdev_obj->dbr_mod_param is NULL\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_module_unregister\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!(check_target_support(dbr_pdev_obj, mod_id))) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Module %d not supported in target\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_module_unregister\0".as_ptr()) as *const u8), ((mod_id) as i32));
        return (((11 as i32)) as u32);
    }
    {
        srng_id = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = srng_id; let __nv = (__old).wrapping_add(1); srng_id = __nv; __old }; }
            if !(((((srng_id) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            status = target_if_deinit_dbr_ring(pdev, dbr_pdev_obj, ((mod_id) as u32), srng_id);
            qdf_trace_msg((((91 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: status %d\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_module_unregister\0".as_ptr()) as *const u8), status);
        }
    }
    return status;
}

// source line 1863
unsafe extern "C" fn target_if_dbr_vaddr_lookup(mut mod_param: *mut direct_buf_rx_module_param, mut paddr: u64, mut cookie: u32) -> *mut core::ffi::c_void {
    let mut dbr_buf_pool: *mut direct_buf_rx_buf_info = (*(mod_param)).dbr_buf_pool;
    if ((cookie) >= ((*((*(mod_param)).dbr_ring_cfg)).num_ptr)) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid cookie %d\0".as_ptr()) as *const u8), ((b"target_if_dbr_vaddr_lookup\0".as_ptr()) as *const u8), cookie);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    if ((((*(dbr_buf_pool).wrapping_offset((cookie) as isize))).paddr) == (paddr)) {
        return (((((*(dbr_buf_pool).wrapping_offset((cookie) as isize))).vaddr) as *mut u8).wrapping_offset((((((*(dbr_buf_pool).wrapping_offset((cookie) as isize))).offset) as i32)) as isize) as *mut core::ffi::c_void);
    }
    __qdf_trace_noop((((91 as i32)) as u32), ((b"Invalid paddr, cookie %d, pool paddr %pK, paddr %pK\0".as_ptr()) as *const u8), cookie, ((((*(dbr_buf_pool).wrapping_offset((cookie) as isize))).paddr) as *mut core::ffi::c_void), ((paddr) as *mut core::ffi::c_void));
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
}

// source line 1887
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_dbr_cookie_lookup(mut pdev: *mut wlan_objmgr_pdev, mut mod_id: u8, mut paddr: u64, mut cookie: *mut u32, mut srng_id: u8) -> u32 {
    let mut dbr_buf_pool: *mut direct_buf_rx_buf_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_buf_info);
    let mut dbr_ring_cfg: *mut direct_buf_rx_ring_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_ring_cfg);
    let mut dbr_pdev_obj: *mut direct_buf_rx_pdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_pdev_obj);
    let mut mod_param: *mut direct_buf_rx_module_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_module_param);
    let mut dbr_comp_id: u32 = (((8 as i32)) as u32);
    let mut idx: u32 = 0 as u32;
    dbr_pdev_obj = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, dbr_comp_id)) as *mut direct_buf_rx_pdev_obj);
    if (!(!(dbr_pdev_obj).is_null())) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dir buf rx object is null\0".as_ptr()) as *const u8), ((b"target_if_dbr_cookie_lookup\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    mod_param = (((((((((*(dbr_pdev_obj)).dbr_mod_param).wrapping_offset((mod_id) as isize))) as *mut direct_buf_rx_module_param)).wrapping_offset((srng_id) as isize))) as *mut direct_buf_rx_module_param);
    if (!(!(mod_param).is_null())) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dir buf rx module param is null\0".as_ptr()) as *const u8), ((b"target_if_dbr_cookie_lookup\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    dbr_ring_cfg = (*(mod_param)).dbr_ring_cfg;
    dbr_buf_pool = (*(mod_param)).dbr_buf_pool;
    {
        idx = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((idx) < ((((*(dbr_ring_cfg)).num_ptr).wrapping_sub((((1 as i32)) as u32)))))) { break '__kf_loop_1; }
            if (((((*(dbr_buf_pool).wrapping_offset((idx) as isize))).paddr) != 0) && (((((*(dbr_buf_pool).wrapping_offset((idx) as isize))).paddr) == (paddr)))) {
                (*(cookie)) = idx;
                return (0 as u32);
            }
        }
    }
    return (((16 as i32)) as u32);
}

// source line 1924
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_dbr_buf_release(mut pdev: *mut wlan_objmgr_pdev, mut mod_id: u8, mut paddr: u64, mut cookie: u32, mut srng_id: u8) -> u32 {
    let mut mod_param: *mut direct_buf_rx_module_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_module_param);
    let mut dbr_pdev_obj: *mut direct_buf_rx_pdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_pdev_obj);
    let mut dbr_comp_id: u32 = (((8 as i32)) as u32);
    let mut vaddr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut status: u32 = 0 as u32;
    dbr_pdev_obj = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, dbr_comp_id)) as *mut direct_buf_rx_pdev_obj);
    if (!(!(dbr_pdev_obj).is_null())) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dir buf rx object is null\0".as_ptr()) as *const u8), ((b"target_if_dbr_buf_release\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    mod_param = (((((((((*(dbr_pdev_obj)).dbr_mod_param).wrapping_offset((mod_id) as isize))) as *mut direct_buf_rx_module_param)).wrapping_offset((srng_id) as isize))) as *mut direct_buf_rx_module_param);
    if (!(!(mod_param).is_null())) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dir buf rx module param is null\0".as_ptr()) as *const u8), ((b"target_if_dbr_buf_release\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    vaddr = target_if_dbr_vaddr_lookup(mod_param, paddr, cookie);
    if (!(!(vaddr).is_null())) {
        return (((16 as i32)) as u32);
    }
    status = target_if_dbr_replenish_ring(pdev, mod_param, vaddr, cookie);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Ring replenish failed\0".as_ptr()) as *const u8), ((b"target_if_dbr_buf_release\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 1960
unsafe extern "C" fn target_if_get_dbr_data(mut pdev: *mut wlan_objmgr_pdev, mut mod_param: *mut direct_buf_rx_module_param, mut dbr_rsp: *mut direct_buf_rx_rsp, mut dbr_data: *mut direct_buf_rx_data, mut idx: u8, mut cookie: *mut u32) -> u32 {
    let mut paddr: u64 = (0 as u64);
    let mut addr_hi: u32 = 0 as u32;
    let mut dbr_psoc_obj: *mut direct_buf_rx_psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_psoc_obj);
    let mut dbr_ring_cap: *mut direct_buf_rx_ring_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_ring_cap);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_get_dbr_data\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    dbr_psoc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((8 as i32)) as u32))) as *mut direct_buf_rx_psoc_obj);
    if (!(!(dbr_psoc_obj).is_null())) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dir buf rx psoc object is null\0".as_ptr()) as *const u8), ((b"target_if_get_dbr_data\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    dbr_ring_cap = (*(mod_param)).dbr_ring_cap;
    addr_hi = ((((((((*((*(dbr_rsp)).dbr_entries).wrapping_offset((idx) as isize))).paddr_hi) & ((((15 as i32)) as u32)))) as u64)) as u32);
    paddr = ((((((addr_hi) as u64)) << (((32 as i32)) as u32))) | (((((*((*(dbr_rsp)).dbr_entries).wrapping_offset((idx) as isize))).paddr_lo) as u64)));
    (*(cookie)) = ((((((*((*(dbr_rsp)).dbr_entries).wrapping_offset((idx) as isize))).paddr_hi) & ((((2147479552 as i32)) as u32)))) >> (((12 as i32)) as u32));
    (*(dbr_data)).vaddr = target_if_dbr_vaddr_lookup(mod_param, paddr, (*(cookie)));
    if (!(!((*(dbr_data)).vaddr).is_null())) {
        __qdf_trace_noop((((91 as i32)) as u32), ((b"dbr vaddr lookup failed, cookie %d, hi %x, lo %x\0".as_ptr()) as *const u8), (*(cookie)), ((*((*(dbr_rsp)).dbr_entries).wrapping_offset((idx) as isize))).paddr_hi, ((*((*(dbr_rsp)).dbr_entries).wrapping_offset((idx) as isize))).paddr_lo);
        return (((16 as i32)) as u32);
    }
    (*(dbr_data)).cookie = (*(cookie));
    (*(dbr_data)).paddr = paddr;
    __qdf_trace_noop((((91 as i32)) as u32), ((b"Cookie = %d Vaddr look up = %pK\0".as_ptr()) as *const u8), (*(dbr_data)).cookie, (*(dbr_data)).vaddr);
    (*(dbr_data)).dbr_len = ((((*((*(dbr_rsp)).dbr_entries).wrapping_offset((idx) as isize))).len) as u64);
    qdf_mem_unmap_nbytes_single((*(dbr_psoc_obj)).osdev, paddr, (((2 as i32)) as u32), (((*(dbr_ring_cap)).min_buf_size) as i32));
    return (0 as u32);
}

// source line 2025
unsafe extern "C" fn dbr_get_pdev_and_srng_id(mut psoc: *mut wlan_objmgr_psoc, mut pdev_id: u8, mut srng_id: *mut u8) -> *mut wlan_objmgr_pdev {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut dbr_mod_id: u32 = (((30 as i32)) as u32);
    pdev = wlan_objmgr_get_pdev_by_id(psoc, pdev_id, dbr_mod_id);
    if (!(!(pdev).is_null())) {
        pdev = wlan_objmgr_get_pdev_by_id(psoc, (0 as u8), dbr_mod_id);
        if !(pdev).is_null() {
            __qdf_trace_noop((((91 as i32)) as u32), ((b"update srng id from %d to %d\0".as_ptr()) as *const u8), (((*(srng_id))) as i32), ((pdev_id) as i32));
            (*(srng_id)) = pdev_id;
        }
    }
    return pdev;
}

// source line 2135
unsafe extern "C" fn target_if_dbr_add_ring_debug_entry(mut pdev: *mut wlan_objmgr_pdev, mut mod_id: u32, mut event: u32, mut srng_id: u8) {
}

// source line 2144
unsafe extern "C" fn target_if_direct_buf_rx_rsp_event_handler(mut scn: *mut core::ffi::c_void, mut data_buf: *mut u8, mut data_len: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut i: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    let mut cookie: u32 = 0 as u32;
    let mut dbr_rsp: direct_buf_rx_rsp = core::mem::zeroed::<direct_buf_rx_rsp>();
    let mut dbr_data: direct_buf_rx_data = core::mem::zeroed::<direct_buf_rx_data>();
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut dbr_buf_pool: *mut direct_buf_rx_buf_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_buf_info);
    let mut dbr_pdev_obj: *mut direct_buf_rx_pdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_pdev_obj);
    let mut mod_param: *mut direct_buf_rx_module_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_module_param);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut dbr_mod_id: u32 = 0 as u32;
    let mut srng_id: u8 = 0 as u8;
    '__lbl_out: {
        ret = (16 as i32);
        i = (0 as u8);
        cookie = (0 as u32);
        dbr_rsp = { let mut __init: direct_buf_rx_rsp = core::mem::zeroed();
__init.pdev_id = (0 as u32);
__init };
        dbr_data = { let mut __init: direct_buf_rx_data = core::mem::zeroed();
__init.dbr_len = (0 as u64);
__init };
        dbr_mod_id = (((30 as i32)) as u32);
        srng_id = (0 as u8);
        __qdf_trace_noop((((91 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        psoc = target_if_get_psoc_from_scn_hdl(scn);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_rsp_event_handler\0".as_ptr()) as *const u8));
            return (16 as i32);
        }
        wmi_handle = GET_WMI_HDL_FROM_PSOC(psoc);
        if (!(!(wmi_handle).is_null())) {
            qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMI handle is null\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_rsp_event_handler\0".as_ptr()) as *const u8));
            return (16 as i32);
        }
        if ((wmi_extract_dbr_buf_release_fixed(wmi_handle, data_buf, (((&raw mut (dbr_rsp))) as *mut direct_buf_rx_rsp))) != ((0 as u32))) {
            qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to extract DBR rsp fixed param\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_rsp_event_handler\0".as_ptr()) as *const u8));
            return (16 as i32);
        }
        __qdf_trace_noop((((91 as i32)) as u32), ((b"Num buf release entry = %d\0".as_ptr()) as *const u8), (dbr_rsp).num_buf_release_entry);
        pdev = dbr_get_pdev_and_srng_id(psoc, (((dbr_rsp).pdev_id) as u8), (((&raw mut (srng_id))) as *mut u8));
        if (((!(!(pdev).is_null()))) || (((((srng_id) as i32)) >= ((2 as i32))))) {
            qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid pdev or srng, pdev %pK, srng %d\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_rsp_event_handler\0".as_ptr()) as *const u8), pdev, ((srng_id) as i32));
            return (4 as i32);
        }
        dbr_pdev_obj = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((8 as i32)) as u32))) as *mut direct_buf_rx_pdev_obj);
        if (!(!(dbr_pdev_obj).is_null())) {
            qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dir buf rx object is null\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_rsp_event_handler\0".as_ptr()) as *const u8));
            wlan_objmgr_pdev_release_ref(pdev, dbr_mod_id);
            return (16 as i32);
        }
        if (((dbr_rsp).mod_id) >= ((*(dbr_pdev_obj)).num_modules)) {
            qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid module id:%d\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_rsp_event_handler\0".as_ptr()) as *const u8), (dbr_rsp).mod_id);
            wlan_objmgr_pdev_release_ref(pdev, dbr_mod_id);
            return (16 as i32);
        }
        mod_param = (((((((((*(dbr_pdev_obj)).dbr_mod_param).wrapping_offset(((dbr_rsp).mod_id) as isize))) as *mut direct_buf_rx_module_param)).wrapping_offset((srng_id) as isize))) as *mut direct_buf_rx_module_param);
        if (!(!(mod_param).is_null())) {
            qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dir buf rx module param is null\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_rsp_event_handler\0".as_ptr()) as *const u8));
            wlan_objmgr_pdev_release_ref(pdev, dbr_mod_id);
            return (16 as i32);
        }
        if (!(check_target_support(dbr_pdev_obj, (((dbr_rsp).mod_id) as u8)))) {
            qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no target support for mod_id %d\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_rsp_event_handler\0".as_ptr()) as *const u8), (dbr_rsp).mod_id);
            wlan_objmgr_pdev_release_ref(pdev, dbr_mod_id);
            return (11 as i32);
        }
        dbr_buf_pool = (*(mod_param)).dbr_buf_pool;
        (dbr_rsp).dbr_entries = ((__qdf_mem_malloc((((((dbr_rsp).num_buf_release_entry) as u64)).wrapping_mul((12u64))), ((b"target_if_direct_buf_rx_rsp_event_handler\0".as_ptr()) as *const u8), (((2225 as i32)) as u32))) as *mut direct_buf_rx_entry);
        if (!(!((dbr_rsp).dbr_entries).is_null())) {
            qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid dbr_entries\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_rsp_event_handler\0".as_ptr()) as *const u8));
            wlan_objmgr_pdev_release_ref(pdev, dbr_mod_id);
            return (16 as i32);
        }
        if (((dbr_rsp).num_meta_data_entry) > ((dbr_rsp).num_buf_release_entry)) {
            qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: More than expected number of metadata\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_rsp_event_handler\0".as_ptr()) as *const u8));
            qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: meta_data_entry:%d cv_meta_data_entry:%d buf_release_entry:%d\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_rsp_event_handler\0".as_ptr()) as *const u8), (dbr_rsp).num_meta_data_entry, (dbr_rsp).num_cv_meta_data_entry, (dbr_rsp).num_buf_release_entry);
            break '__lbl_out;
        }
        if (((dbr_rsp).num_cv_meta_data_entry) > ((dbr_rsp).num_buf_release_entry)) {
            qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: More than expected number of cv metadata\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_rsp_event_handler\0".as_ptr()) as *const u8));
            qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: meta_data_entry:%d cv_meta_data_entry:%d buf_release_entry:%d\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_rsp_event_handler\0".as_ptr()) as *const u8), (dbr_rsp).num_meta_data_entry, (dbr_rsp).num_cv_meta_data_entry, (dbr_rsp).num_buf_release_entry);
            break '__lbl_out;
        }
        if (((dbr_rsp).num_cqi_meta_data_entry) > ((dbr_rsp).num_buf_release_entry)) {
            qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: More than expected number of cqi metadata\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_rsp_event_handler\0".as_ptr()) as *const u8));
            qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: meta_data_entry:%d cqi_meta_data_entry:%d buf_release_entry:%d\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_rsp_event_handler\0".as_ptr()) as *const u8), (dbr_rsp).num_meta_data_entry, (dbr_rsp).num_cqi_meta_data_entry, (dbr_rsp).num_buf_release_entry);
            break '__lbl_out;
        }
        if (((dbr_rsp).num_wifi_radar_meta_data_entry) > ((dbr_rsp).num_buf_release_entry)) {
            qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: More than expected number of wifi radar metadata\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_rsp_event_handler\0".as_ptr()) as *const u8));
            qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: meta_data_entry:%d wifi_radar_meta_data_entry:%d buf_release_entry:%d\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_rsp_event_handler\0".as_ptr()) as *const u8), (dbr_rsp).num_meta_data_entry, (dbr_rsp).num_wifi_radar_meta_data_entry, (dbr_rsp).num_buf_release_entry);
            break '__lbl_out;
        }
        {
            if (!((!(((((dbr_rsp).num_cv_meta_data_entry) != 0) && (((dbr_rsp).num_meta_data_entry) != 0)))))) {
            }
        }
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((dbr_rsp).num_buf_release_entry))) { break '__kf_loop_1; }
                if ((wmi_extract_dbr_buf_release_entry(wmi_handle, data_buf, i, (((((dbr_rsp).dbr_entries).wrapping_offset((i) as isize))) as *mut direct_buf_rx_entry))) != ((0 as u32))) {
                    qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to extract DBR buf entry %d\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_rsp_event_handler\0".as_ptr()) as *const u8), ((((i) as i32)).wrapping_add((1 as i32))));
                    break '__lbl_out;
                }
                status = target_if_get_dbr_data(pdev, mod_param, (((&raw mut (dbr_rsp))) as *mut direct_buf_rx_rsp), (((&raw mut (dbr_data))) as *mut direct_buf_rx_data), i, (((&raw mut (cookie))) as *mut u32));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DBR data get failed\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_rsp_event_handler\0".as_ptr()) as *const u8));
                    break '__lbl_out;
                }
                (dbr_data).meta_data_valid = ((0 as i32)) != 0;
                if ((((i) as u32)) < ((dbr_rsp).num_meta_data_entry)) {
                    if ((wmi_extract_dbr_buf_metadata(wmi_handle, data_buf, i, (((&raw mut (dbr_data).meta_data)) as *mut direct_buf_rx_metadata))) == ((0 as u32))) {
                        (dbr_data).meta_data_valid = ((1 as i32)) != 0;
                    }
                }
                (dbr_data).cv_meta_data_valid = ((0 as i32)) != 0;
                if ((((i) as u32)) < ((dbr_rsp).num_cv_meta_data_entry)) {
                    if ((wmi_extract_dbr_buf_cv_metadata(wmi_handle, data_buf, i, ((direct_buf_rx_data::__fld_ptr_cv_meta_data((((&raw mut (dbr_data))) as *mut direct_buf_rx_data))) as *mut direct_buf_rx_cv_metadata))) == ((0 as u32))) {
                        (dbr_data).cv_meta_data_valid = ((1 as i32)) != 0;
                    }
                }
                (dbr_data).cqi_meta_data_valid = ((0 as i32)) != 0;
                if ((((i) as u32)) < ((dbr_rsp).num_cqi_meta_data_entry)) {
                    if ((wmi_extract_dbr_buf_cqi_metadata(wmi_handle, data_buf, i, ((direct_buf_rx_data::__fld_ptr_cqi_meta_data((((&raw mut (dbr_data))) as *mut direct_buf_rx_data))) as *mut direct_buf_rx_cqi_metadata))) == ((0 as u32))) {
                        (dbr_data).cqi_meta_data_valid = ((1 as i32)) != 0;
                    }
                }
                (dbr_data).wifi_radar_meta_data_valid = ((0 as i32)) != 0;
                if ((((i) as u32)) < ((dbr_rsp).num_wifi_radar_meta_data_entry)) {
                    if ((wmi_extract_dbr_buf_wifi_radar_metadata(wmi_handle, data_buf, i, ((direct_buf_rx_data::__fld_ptr_wifi_radar_meta_data((((&raw mut (dbr_data))) as *mut direct_buf_rx_data))) as *mut direct_buf_rx_wifi_radar_metadata))) == ((0 as u32))) {
                        (dbr_data).wifi_radar_meta_data_valid = ((1 as i32)) != 0;
                    }
                }
                target_if_dbr_add_ring_debug_entry(pdev, (dbr_rsp).mod_id, (((1 as i32)) as u32), srng_id);
                if (((*(mod_param)).dbr_rsp_handler).unwrap_unchecked())(pdev, (((&raw mut (dbr_data))) as *mut direct_buf_rx_data)) {
                    status = target_if_dbr_replenish_ring(pdev, mod_param, (dbr_data).vaddr, cookie);
                    target_if_dbr_add_ring_debug_entry(pdev, (dbr_rsp).mod_id, (((2 as i32)) as u32), srng_id);
                    if (((0 as u32)) != (status)) {
                        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Ring replenish failed\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_rsp_event_handler\0".as_ptr()) as *const u8));
                        break '__lbl_out;
                    }
                }
            }
        }
        ret = (0 as i32);
    } // label: out
    __qdf_mem_free((((dbr_rsp).dbr_entries) as *mut core::ffi::c_void));
    wlan_objmgr_pdev_release_ref(pdev, dbr_mod_id);
    return ret;
    0 as i32
}

// source line 2344
unsafe extern "C" fn target_if_dbr_empty_ring(mut pdev: *mut wlan_objmgr_pdev, mut dbr_psoc_obj: *mut direct_buf_rx_psoc_obj, mut mod_param: *mut direct_buf_rx_module_param) -> u32 {
    let mut idx: u32 = 0 as u32;
    let mut dbr_ring_cfg: *mut direct_buf_rx_ring_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_ring_cfg);
    let mut dbr_ring_cap: *mut direct_buf_rx_ring_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_ring_cap);
    let mut dbr_buf_pool: *mut direct_buf_rx_buf_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_buf_info);
    __qdf_trace_noop((((91 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    dbr_ring_cfg = (*(mod_param)).dbr_ring_cfg;
    dbr_ring_cap = (*(mod_param)).dbr_ring_cap;
    dbr_buf_pool = (*(mod_param)).dbr_buf_pool;
    __qdf_trace_noop((((91 as i32)) as u32), ((b"dbr_ring_cfg %pK, ring_cap %pK buf_pool %pK\0".as_ptr()) as *const u8), dbr_ring_cfg, dbr_ring_cap, dbr_buf_pool);
    {
        idx = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((idx) < ((((*(dbr_ring_cfg)).num_ptr).wrapping_sub((((1 as i32)) as u32)))))) { break '__kf_loop_1; }
            qdf_mem_unmap_nbytes_single((*(dbr_psoc_obj)).osdev, ((*(dbr_buf_pool).wrapping_offset((idx) as isize))).paddr, (((2 as i32)) as u32), (((*(dbr_ring_cap)).min_buf_size) as i32));
            target_if_dbr_mem_put(pdev, (*(dbr_ring_cap)).min_buf_size, ((*(dbr_buf_pool).wrapping_offset((idx) as isize))).vaddr, ((*(dbr_buf_pool).wrapping_offset((idx) as isize))).offset, (*(dbr_ring_cap)).min_buf_align, (*(mod_param)).mod_id);
        }
    }
    return (0 as u32);
}

// source line 2376
unsafe extern "C" fn target_if_dbr_deinit_ring(mut pdev: *mut wlan_objmgr_pdev, mut mod_param: *mut direct_buf_rx_module_param) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut dbr_psoc_obj: *mut direct_buf_rx_psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_psoc_obj);
    let mut dbr_ring_cfg: *mut direct_buf_rx_ring_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_ring_cfg);
    __qdf_trace_noop((((91 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_dbr_deinit_ring\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    dbr_psoc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((8 as i32)) as u32))) as *mut direct_buf_rx_psoc_obj);
    if (!(!(dbr_psoc_obj).is_null())) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dir buf rx psoc object is null\0".as_ptr()) as *const u8), ((b"target_if_dbr_deinit_ring\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((91 as i32)) as u32), ((b"dbr_psoc_obj %pK\0".as_ptr()) as *const u8), dbr_psoc_obj);
    dbr_ring_cfg = (*(mod_param)).dbr_ring_cfg;
    if !(dbr_ring_cfg).is_null() {
        target_if_dbr_empty_ring(pdev, dbr_psoc_obj, mod_param);
        hal_srng_cleanup((*(dbr_psoc_obj)).hal_soc, (((*(dbr_ring_cfg)).srng) as *mut hal_ring_handle), ((0 as i32)) != 0);
        __qdf_mem_free_consistent((*(dbr_psoc_obj)).osdev, (((*((*(dbr_psoc_obj)).osdev)).dev) as *mut core::ffi::c_void), (((*(dbr_ring_cfg)).ring_alloc_size) as u64), (*(dbr_ring_cfg)).base_vaddr_unaligned, (*(dbr_ring_cfg)).base_paddr_unaligned, (0 as u64));
    }
    return (0 as u32);
}

// source line 2413
unsafe extern "C" fn target_if_dbr_deinit_srng(mut pdev: *mut wlan_objmgr_pdev, mut mod_param: *mut direct_buf_rx_module_param) -> u32 {
    let mut dbr_buf_pool: *mut direct_buf_rx_buf_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_buf_info);
    __qdf_trace_noop((((91 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    dbr_buf_pool = (*(mod_param)).dbr_buf_pool;
    __qdf_trace_noop((((91 as i32)) as u32), ((b"dbr buf pool %pK\0".as_ptr()) as *const u8), dbr_buf_pool);
    target_if_dbr_deinit_ring(pdev, mod_param);
    if !((*(mod_param)).dbr_buf_pool).is_null() {
        __qdf_mem_free(((dbr_buf_pool) as *mut core::ffi::c_void));
    }
    (*(mod_param)).dbr_buf_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_buf_info);
    return (0 as u32);
}

// source line 2430
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_deinit_dbr_ring(mut pdev: *mut wlan_objmgr_pdev, mut dbr_pdev_obj: *mut direct_buf_rx_pdev_obj, mut mod_id: u32, mut srng_id: u8) -> u32 {
    let mut mod_param: *mut direct_buf_rx_module_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_module_param);
    __qdf_trace_noop((((91 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    mod_param = (((((((((*(dbr_pdev_obj)).dbr_mod_param).wrapping_offset((mod_id) as isize))) as *mut direct_buf_rx_module_param)).wrapping_offset((srng_id) as isize))) as *mut direct_buf_rx_module_param);
    if (!(!(mod_param).is_null())) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dir buf rx module param is null\0".as_ptr()) as *const u8), ((b"target_if_deinit_dbr_ring\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((91 as i32)) as u32), ((b"mod_param %pK, dbr_ring_cap %pK\0".as_ptr()) as *const u8), mod_param, (*(mod_param)).dbr_ring_cap);
    if (!((*(mod_param)).srng_initialized)) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: module(%d) srng(%d) was not initialized\0".as_ptr()) as *const u8), ((b"target_if_deinit_dbr_ring\0".as_ptr()) as *const u8), mod_id, ((srng_id) as i32));
        return (0 as u32);
    }
    target_if_dbr_deinit_srng(pdev, mod_param);
    if !((*(mod_param)).dbr_ring_cap).is_null() {
        __qdf_mem_free((((*(mod_param)).dbr_ring_cap) as *mut core::ffi::c_void));
    }
    (*(mod_param)).dbr_ring_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_ring_cap);
    if !((*(mod_param)).dbr_ring_cfg).is_null() {
        __qdf_mem_free((((*(mod_param)).dbr_ring_cfg) as *mut core::ffi::c_void));
    }
    (*(mod_param)).dbr_ring_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_ring_cfg);
    (*(mod_param)).srng_initialized = ((0 as i32)) != 0;
    return (0 as u32);
}

// source line 2465
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_direct_buf_rx_register_events(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut ret: u32 = 0 as u32;
    let mut dbr_psoc_obj: *mut direct_buf_rx_psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_psoc_obj);
    if (((!(!(psoc).is_null()))) || ((!(!(GET_WMI_HDL_FROM_PSOC(psoc)).is_null())))) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc or psoc->tgt_if_handle is null\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_register_events\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    dbr_psoc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((8 as i32)) as u32))) as *mut direct_buf_rx_psoc_obj);
    if (!(!(dbr_psoc_obj).is_null())) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dir buf rx psoc object is null\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_register_events\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ret = wmi_unified_register_event_handler(get_wmi_unified_hdl_from_psoc(psoc), (((184 as i32)) as u32), Some(target_if_direct_buf_rx_rsp_event_handler), (((*(dbr_psoc_obj)).handler_ctx) as u8));
    qdf_trace_msg((((91 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: DBR Handler Context %d\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_register_events\0".as_ptr()) as *const u8), (*(dbr_psoc_obj)).handler_ctx);
    if (((0 as u32)) != (ret)) {
        __qdf_trace_noop((((91 as i32)) as u32), ((b"event handler not supported, ret=%d\0".as_ptr()) as *const u8), ret);
    }
    return (0 as u32);
}

// source line 2497
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_direct_buf_rx_unregister_events(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    if (((!(!(psoc).is_null()))) || ((!(!(GET_WMI_HDL_FROM_PSOC(psoc)).is_null())))) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc or psoc->tgt_if_handle is null\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_unregister_events\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_unified_unregister_event_handler(get_wmi_unified_hdl_from_psoc(psoc), (((184 as i32)) as u32));
    return (0 as u32);
}

// source line 2512
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_direct_buf_rx_print_ring_stat(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut dbr_psoc_obj: *mut direct_buf_rx_psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_psoc_obj);
    let mut dbr_pdev_obj: *mut direct_buf_rx_pdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_pdev_obj);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut srng: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut hal_soc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut hp: u32 = (0 as u32);
    let mut tp: u32 = (0 as u32);
    let mut mod_param: *mut direct_buf_rx_module_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_module_param);
    let mut dbr_ring_cfg: *mut direct_buf_rx_ring_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_ring_cfg);
    let mut num_modules: u8 = 0 as u8;
    let mut mod_idx: u8 = 0 as u8;
    let mut srng_id: u8 = 0 as u8;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is null\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_print_ring_stat\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    dbr_pdev_obj = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((8 as i32)) as u32))) as *mut direct_buf_rx_pdev_obj);
    dbr_psoc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((8 as i32)) as u32))) as *mut direct_buf_rx_psoc_obj);
    if (!(!(dbr_psoc_obj).is_null())) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dbr_psoc_obj is null\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_print_ring_stat\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    hal_soc = (*(dbr_psoc_obj)).hal_soc;
    num_modules = (((*(dbr_pdev_obj)).num_modules) as u8);
    __qdf_trace_noop((((91 as i32)) as u32), ((b"--------------------------------------------------\0".as_ptr()) as *const u8));
    __qdf_trace_noop((((91 as i32)) as u32), ((b"| Module ID |    Module    | Head Idx | Tail Idx |\0".as_ptr()) as *const u8));
    __qdf_trace_noop((((91 as i32)) as u32), ((b"--------------------------------------------------\0".as_ptr()) as *const u8));
    {
        mod_idx = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = mod_idx; let __nv = (__old).wrapping_add(1); mod_idx = __nv; __old }; }
            if !(((((mod_idx) as i32)) < (((num_modules) as i32)))) { break '__kf_loop_1; }
            if (!(check_target_support(dbr_pdev_obj, mod_idx))) {
                continue '__kf_loop_1;
            }
            {
                srng_id = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = srng_id; let __nv = (__old).wrapping_add(1); srng_id = __nv; __old }; }
                    if !(((((srng_id) as i32)) < ((2 as i32)))) { break '__kf_loop_2; }
                    mod_param = (((((((((*(dbr_pdev_obj)).dbr_mod_param).wrapping_offset((mod_idx) as isize))) as *mut direct_buf_rx_module_param)).wrapping_offset((srng_id) as isize))) as *mut direct_buf_rx_module_param);
                    dbr_ring_cfg = (*(mod_param)).dbr_ring_cfg;
                    if (!(!(dbr_ring_cfg).is_null())) {
                        qdf_trace_msg((((91 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: dbr_ring_cfg is NULL\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_print_ring_stat\0".as_ptr()) as *const u8));
                        qdf_trace_msg((((91 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: mod id %d mod %s\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_print_ring_stat\0".as_ptr()) as *const u8), ((mod_idx) as i32), (((&raw const ((*((((&raw const (g_dbr_module_name))) as *const module_name)).wrapping_offset((mod_idx) as isize))).module_name_str)) as *const u8));
                        continue '__kf_loop_2;
                    }
                    srng = (*(dbr_ring_cfg)).srng;
                    hal_get_sw_hptp(hal_soc, ((srng) as *mut hal_ring_handle), (((&raw mut (tp))) as *mut u32), (((&raw mut (hp))) as *mut u32));
                    tp = tp;
                    __qdf_trace_noop((((91 as i32)) as u32), ((b"|%11d|%14s|%10x|%10x|\0".as_ptr()) as *const u8), ((mod_idx) as i32), (((&raw const ((*((((&raw const (g_dbr_module_name))) as *const module_name)).wrapping_offset((mod_idx) as isize))).module_name_str)) as *const u8), hp, tp);
                }
            }
        }
    }
    __qdf_trace_noop((((91 as i32)) as u32), ((b"--------------------------------------------------\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 2575
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_direct_buf_rx_get_ring_params(mut pdev: *mut wlan_objmgr_pdev, mut param: *mut module_ring_params, mut mod_id: u8, mut srng_id: u8) -> u32 {
    let mut dbr_pdev_obj: *mut direct_buf_rx_pdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_pdev_obj);
    let mut dbr_mod_param: *mut direct_buf_rx_module_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_module_param);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev context passed is null\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_get_ring_params\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    dbr_pdev_obj = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((8 as i32)) as u32))) as *mut direct_buf_rx_pdev_obj);
    if (!(!(dbr_pdev_obj).is_null())) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dir buf rx object is null\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_get_ring_params\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((((((mod_id) as i32)) >= ((4 as i32)))) || (((((srng_id) as i32)) >= ((2 as i32))))) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid params, mod id %d, srng id %d\0".as_ptr()) as *const u8), ((b"target_if_direct_buf_rx_get_ring_params\0".as_ptr()) as *const u8), ((mod_id) as i32), ((srng_id) as i32));
        return (((4 as i32)) as u32);
    }
    dbr_mod_param = (((((((((*(dbr_pdev_obj)).dbr_mod_param).wrapping_offset((mod_id) as isize))) as *mut direct_buf_rx_module_param)).wrapping_offset((srng_id) as isize))) as *mut direct_buf_rx_module_param);
    (*(param)).num_bufs = (*((*(dbr_mod_param)).dbr_ring_cfg)).num_ptr;
    (*(param)).buf_size = (*((*(dbr_mod_param)).dbr_ring_cfg)).buf_size;
    return (0 as u32);
}

