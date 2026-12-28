// ===========================================================================
// LAYER 1: Module Core Logic — cam_ife_csid_dev
// Source: qcom/opensource/camera-kernel/drivers/cam_isp/isp_hw_mgr/isp_hw/ife_csid_hw/cam_ife_csid_dev.c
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
    pub static mut cam_ife_csid_hw_list: [*mut cam_hw_intf; 8] = unsafe { { let mut __init: [*mut cam_hw_intf; 8] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
__init[1] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
__init[2] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
__init[3] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
__init } };
    pub static cam_ife_csid_component_ops: component_ops = unsafe { { let mut __init: component_ops = core::mem::zeroed();
__init.bind = Some(cam_ife_csid_component_bind);
__init.unbind = Some(cam_ife_csid_component_unbind);
__init } };
}
use __globals::cam_ife_csid_hw_list;
use __globals::cam_ife_csid_component_ops;

// source line 24
unsafe extern "C" fn cam_ife_csid_component_bind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut hw_intf: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    let mut hw_info: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut match_dev: *const of_device_id = (core::ptr::null_mut::<core::ffi::c_void>() as *const of_device_id);
    let mut csid_core_info: *mut cam_ife_csid_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_core_info);
    let mut csid_dev_idx: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut ts_start: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts_end: timespec64 = core::mem::zeroed::<timespec64>();
    let mut microsec: i64 = 0 as i64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err: {
        '__lbl_free_hw_intf: {
            '__lbl_free_hw_info: {
                match_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *const of_device_id);
                csid_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_core_info);
                rc = (0 as i32);
                pdev = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
                microsec = (0 as i64);
                ktime_get_real_ts64((((&raw mut (ts_start))) as *mut timespec64));
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_component_bind\0".as_ptr()) as *const u8), (38 as i32), ((b"Binding IFE CSID component\0".as_ptr()) as *const u8));
 };
}
 };
                rc = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"cell-index\0".as_ptr()) as *const u8), (((&raw mut (csid_dev_idx))) as *mut u32));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_component_bind\0".as_ptr()) as *const u8), (43 as i32), ((b"Failed to read cell-index of IFE CSID HW, rc: %d\0".as_ptr()) as *const u8), rc);
 };
                    break '__lbl_err;
                }
                if (((!(cam_cpas_is_feature_supported((((4 as i32)) as u32), (((((1 as u64)) << ((csid_dev_idx) as u32))) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))))) || ((!(cam_cpas_is_feature_supported((((6 as i32)) as u32), (((((1 as u64)) << ((csid_dev_idx) as u32))) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32)))))) {
                    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_component_bind\0".as_ptr()) as *const u8), (50 as i32), ((b"CSID[%d] not supported based on fuse\0".as_ptr()) as *const u8), csid_dev_idx);
 };
}
 };
                    break '__lbl_err;
                }
                hw_intf = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((120u64), (3264 as u32), ((b"cam_ife_csid_component_bind\0".as_ptr()) as *const u8), (54 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((120u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((120u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_hw_intf);
                if (!(!(hw_intf).is_null())) {
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_err;
                }
                hw_info = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((3408u64), (3264 as u32), ((b"cam_ife_csid_component_bind\0".as_ptr()) as *const u8), (60 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((3408u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((3408u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } } })) as *mut cam_hw_info);
                if (!(!(hw_info).is_null())) {
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_free_hw_intf;
                }
                match_dev = of_match_device((*(((*(pdev)).dev).driver)).of_match_table, (((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device));
                if (!(!(match_dev).is_null())) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_component_bind\0".as_ptr()) as *const u8), (70 as i32), ((b"No matching table for the IFE CSID HW!\0".as_ptr()) as *const u8));
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_free_hw_info;
                }
                (*(hw_intf)).hw_idx = csid_dev_idx;
                (*(hw_intf)).hw_type = (((3 as i32)) as u32);
                (*(hw_intf)).hw_priv = ((hw_info) as *mut core::ffi::c_void);
                ((*(hw_info)).soc_info).pdev = pdev;
                ((*(hw_info)).soc_info).dev = (((&raw mut (*(pdev)).dev)) as *mut device);
                ((*(hw_info)).soc_info).dev_name = (*(pdev)).name;
                ((*(hw_info)).soc_info).index = csid_dev_idx;
                csid_core_info = (((*(match_dev)).data) as *mut cam_ife_csid_core_info);
                rc = cam_ife_csid_hw_probe_init(hw_intf, csid_core_info, ((0 as i32)) != 0);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_component_bind\0".as_ptr()) as *const u8), (91 as i32), ((b"CSID[%d] probe init failed\0".as_ptr()) as *const u8), csid_dev_idx);
 };
                    break '__lbl_free_hw_info;
                }
                platform_set_drvdata(pdev, ((hw_intf) as *mut core::ffi::c_void));
                ((*(hw_info)).soc_info).hw_id = (((((13568 as i32)) as u32)).wrapping_add(((*(hw_info)).soc_info).index));
                rc = cam_vmvm_populate_hw_instance_info((((&raw mut (*(hw_info)).soc_info)) as *mut cam_hw_soc_info), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, u32) -> i32>::None), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_component_bind\0".as_ptr()) as *const u8), (100 as i32), ((b" hw instance populate failed: %d\0".as_ptr()) as *const u8), rc);
 };
                    break '__lbl_free_hw_info;
                }
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_component_bind\0".as_ptr()) as *const u8), (105 as i32), ((b"CSID:%d component bound successfully\0".as_ptr()) as *const u8), (*(hw_intf)).hw_idx);
 };
}
 };
                ktime_get_real_ts64((((&raw mut (ts_end))) as *mut timespec64));
                { microsec = (0 as i64);
if (((ts_end).tv_nsec) >= ((ts_start).tv_nsec)) {
    microsec = { let __a: i64 = (((ts_end).tv_nsec).wrapping_sub((ts_start).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((ts_end).tv_sec).wrapping_sub((ts_start).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
} else {
    microsec = { let __a: i64 = (((ts_end).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts_start).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((((ts_end).tv_sec).wrapping_sub((ts_start).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
}
 };
                cam_record_bind_latency((*(pdev)).name, ((microsec) as u64));
                if (((*(hw_intf)).hw_idx) < ((((8 as i32)) as u32))) {
                    (*((((&raw mut (cam_ife_csid_hw_list))) as *mut *mut cam_hw_intf)).wrapping_offset(((*(hw_intf)).hw_idx) as isize)) = hw_intf;
                } else {
                    break '__lbl_free_hw_info;
                }
                return (0 as i32);
            } // label: free_hw_info
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((hw_info) as *const core::ffi::c_void)); } } else { { kvfree(((hw_info) as *const core::ffi::c_void)); } });
        } // label: free_hw_intf
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((hw_intf) as *const core::ffi::c_void)); } } else { { kvfree(((hw_intf) as *const core::ffi::c_void)); } });
    } // label: err
    return rc;
    0 as i32
}

// source line 125
unsafe extern "C" fn cam_ife_csid_component_unbind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) {
    let mut hw_intf: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    let mut hw_info: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut core_info: *mut cam_ife_csid_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_core_info);
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut match_dev: *const of_device_id = (core::ptr::null_mut::<core::ffi::c_void>() as *const of_device_id);
    '__lbl_free_mem: {
        core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_core_info);
        pdev = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
        match_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *const of_device_id);
        hw_intf = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut cam_hw_intf);
        if (!(!(hw_intf).is_null())) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_component_unbind\0".as_ptr()) as *const u8), (137 as i32), ((b"Error No data in hw_intf\0".as_ptr()) as *const u8));
 };
            return;
        }
        hw_info = (((*(hw_intf)).hw_priv) as *mut cam_hw_info);
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_component_unbind\0".as_ptr()) as *const u8), (144 as i32), ((b"CSID:%d component unbind\0".as_ptr()) as *const u8), (*(hw_intf)).hw_idx);
 };
}
 };
        match_dev = of_match_device((*(((*(pdev)).dev).driver)).of_match_table, (((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device));
        if (!(!(match_dev).is_null())) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_component_unbind\0".as_ptr()) as *const u8), (149 as i32), ((b"No matching table for the IFE CSID HW!\0".as_ptr()) as *const u8));
 };
            break '__lbl_free_mem;
        }
        core_info = (((*(match_dev)).data) as *mut cam_ife_csid_core_info);
        cam_ife_csid_hw_deinit(hw_intf, core_info);
    } // label: free_mem
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((hw_info) as *const core::ffi::c_void)); } } else { { kvfree(((hw_info) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((hw_intf) as *const core::ffi::c_void)); } } else { { kvfree(((hw_intf) as *const core::ffi::c_void)); } });
}

// source line 168
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_probe(mut pdev: *mut platform_device) -> i32 {
    let mut rc: i32 = (0 as i32);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_probe\0".as_ptr()) as *const u8), (172 as i32), ((b"Adding IFE CSID component\0".as_ptr()) as *const u8));
 };
}
 };
    rc = component_add((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_ife_csid_component_ops))) as *const component_ops));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_probe\0".as_ptr()) as *const u8), (175 as i32), ((b"failed to add component rc: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 180
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_remove(mut pdev: *mut platform_device) {
    component_del((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_ife_csid_component_ops))) as *const component_ops));
}

// source line 185
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_hw_init(mut ife_csid_hw: *mut *mut cam_hw_intf, mut hw_idx: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    if ((hw_idx) >= ((((8 as i32)) as u32))) {
        (*(ife_csid_hw)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
        return ((22 as i32)).wrapping_neg();
    }
    if !((*((((&raw mut (cam_ife_csid_hw_list))) as *mut *mut cam_hw_intf)).wrapping_offset((hw_idx) as isize))).is_null() {
        (*(ife_csid_hw)) = (*((((&raw mut (cam_ife_csid_hw_list))) as *mut *mut cam_hw_intf)).wrapping_offset((hw_idx) as isize));
    } else {
        (*(ife_csid_hw)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
        rc = ((1 as i32)).wrapping_neg();
    }
    return rc;
}

