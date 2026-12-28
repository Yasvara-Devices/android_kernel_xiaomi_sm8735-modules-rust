// ===========================================================================
// LAYER 1: Module Core Logic — cam_icp_proc
// Source: qcom/opensource/camera-kernel/drivers/cam_icp/icp_hw/icp_proc/cam_icp_proc.c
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
    #[unsafe(no_mangle)]
    pub static mut icp_request_cnt: [u32; 2] = [0 as u32; 2];
}
pub use __globals::icp_request_cnt;

// source line 12
unsafe extern "C" fn cam_icp_get_device_num(mut dev_type: u32, mut num_dev: *mut u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    match ((dev_type) as i128) {
        0 => '__kf_sw_1: {
            (*(num_dev)) = cam_icp_v1_get_device_num();
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(num_dev)) = cam_icp_v2_get_device_num();
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_get_device_num\0".as_ptr()) as *const u8), (24 as i32), ((b"Invalid dev type: %d\0".as_ptr()) as *const u8), dev_type);
 };
            rc = ((22 as i32)).wrapping_neg();
        },
    }
    return rc;
}

// source line 31
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_alloc_processor_devs(mut np: *mut device_node, mut icp_hw_type: *mut u32, mut devices: *mut *mut *mut cam_hw_intf, mut hw_dev_cnt: *mut u32) -> i32 {
    let mut num_icp_found: u32 = (0 as u32);
    let mut num_icp_listed: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    if (!(!(np).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_alloc_processor_devs\0".as_ptr()) as *const u8), (38 as i32), ((b"Invalid device node\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = of_property_read_u32(((np) as *const device_node), ((b"num-icp\0".as_ptr()) as *const u8), (((&raw mut (num_icp_listed))) as *mut u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_alloc_processor_devs\0".as_ptr()) as *const u8), (44 as i32), ((b"read num-icp failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
        return ((19 as i32)).wrapping_neg();
    }
    if (!((num_icp_listed) != 0)) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_alloc_processor_devs\0".as_ptr()) as *const u8), (49 as i32), ((b"No ICP device %d\0".as_ptr()) as *const u8), num_icp_listed);
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            rc = cam_icp_get_device_num(((i) as u32), (((&raw mut (num_icp_found))) as *mut u32));
            if (rc) != 0 {
                return rc;
            }
            if (num_icp_found) != 0 {
                (*(icp_hw_type)) = ((i) as u32);
                break '__kf_loop_1;
            }
        }
    }
    if ((i) == ((2 as i32))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_alloc_processor_devs\0".as_ptr()) as *const u8), (66 as i32), ((b"No ICP device probed\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    { let __lp = ((((((&raw mut (icp_request_cnt))) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(num_icp_listed); *__lp = __nv; __nv };
    if (((*((((&raw mut (icp_request_cnt))) as *mut u32)).wrapping_offset((i) as isize))) > (num_icp_found)) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_alloc_processor_devs\0".as_ptr()) as *const u8), (75 as i32), ((b"number of ICP_V%u total requested: %u exceeds number of icp hw available: %u\0".as_ptr()) as *const u8), ((i).wrapping_add((1 as i32))), (*((((&raw mut (icp_request_cnt))) as *mut u32)).wrapping_offset((i) as isize)), num_icp_found);
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(devices)) = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(((((num_icp_listed) as u64)).wrapping_mul((8u64))), (3264 as u32), ((b"cam_icp_alloc_processor_devs\0".as_ptr()) as *const u8), (79 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(((((num_icp_listed) as u64)).wrapping_mul((8u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(((((num_icp_listed) as u64)).wrapping_mul((8u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } }) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kvmalloc_array_node_noprof(((num_icp_listed) as u64), (8u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kvmalloc_array_node_noprof(((num_icp_listed) as u64), (8u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res } } })) as *mut *mut cam_hw_intf);
    if (!(!((*(devices))).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_alloc_processor_devs\0".as_ptr()) as *const u8), (83 as i32), ((b"ICP device memory allocation failed. Num devices: %u\0".as_ptr()) as *const u8), num_icp_listed);
 };
        return ((12 as i32)).wrapping_neg();
    }
    (*(hw_dev_cnt).wrapping_offset((i) as isize)) = num_icp_listed;
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_alloc_processor_devs\0".as_ptr()) as *const u8), (90 as i32), ((b"allocated device iface for %s\0".as_ptr()) as *const u8), (if ((i) == ((0 as i32))) { ((b"ICP_V1\0".as_ptr()) as *mut u8) } else { ((b"ICP_V2\0".as_ptr()) as *mut u8) }));
 };
}
 };
    return rc;
}

// source line 95
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_get_hfi_device_ops(mut hw_type: u32, mut hfi_proc_ops: *mut *const hfi_ops) -> i32 {
    let mut rc: i32 = (0 as i32);
    match ((hw_type) as i128) {
        0 => '__kf_sw_1: {
            cam_icp_v1_populate_hfi_ops(hfi_proc_ops);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            cam_icp_v2_populate_hfi_ops(hfi_proc_ops);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            rc = ((22 as i32)).wrapping_neg();
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_get_hfi_device_ops\0".as_ptr()) as *const u8), (108 as i32), ((b"Invalid ICP device type: %u\0".as_ptr()) as *const u8), hw_type);
 };
        },
    }
    return rc;
}

