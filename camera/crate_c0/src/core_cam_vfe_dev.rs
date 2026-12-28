// ===========================================================================
// LAYER 1: Module Core Logic — cam_vfe_dev
// Source: qcom/opensource/camera-kernel/drivers/cam_isp/isp_hw_mgr/isp_hw/vfe_hw/cam_vfe_dev.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_camera_c0_t56_init_completion"]
    fn init_completion(x: *mut completion);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut cam_vfe_hw_list: [cam_isp_hw_intf_data; 8] = [unsafe { core::mem::zeroed() }; 8];
    pub static mut g_num_ife_hws: u32 = 0 as u32;
    pub static mut g_num_ife_lite_hws: u32 = 0 as u32;
    pub static cam_vfe_component_ops: component_ops = unsafe { { let mut __init: component_ops = core::mem::zeroed();
__init.bind = Some(cam_vfe_component_bind);
__init.unbind = Some(cam_vfe_component_unbind);
__init } };
}
use __globals::cam_vfe_hw_list;
use __globals::g_num_ife_hws;
use __globals::g_num_ife_lite_hws;
use __globals::cam_vfe_component_ops;

// source line 24
unsafe extern "C" fn cam_vfe_component_bind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut vfe_hw: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut vfe_hw_intf: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    let mut match_dev: *const of_device_id = (core::ptr::null_mut::<core::ffi::c_void>() as *const of_device_id);
    let mut core_info: *mut cam_vfe_hw_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_hw_core_info);
    let mut hw_info: *mut cam_vfe_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_hw_info);
    let mut rc: i32 = 0 as i32;
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut vfe_soc_priv: *mut cam_vfe_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_soc_private);
    let mut vfe_dev_idx: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut ts_start: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts_end: timespec64 = core::mem::zeroed::<timespec64>();
    let mut microsec: i64 = 0 as i64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_end: {
        '__lbl_free_vfe_hw_intf: {
            '__lbl_free_vfe_hw: {
                '__lbl_free_core_info: {
                    '__lbl_deinit_soc: {
                        vfe_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
                        vfe_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
                        match_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *const of_device_id);
                        core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_hw_core_info);
                        hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_hw_info);
                        rc = (0 as i32);
                        pdev = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
                        microsec = (0 as i64);
                        ktime_get_real_ts64((((&raw mut (ts_start))) as *mut timespec64));
                        rc = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"cell-index\0".as_ptr()) as *const u8), (((&raw mut (vfe_dev_idx))) as *mut u32));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_component_bind\0".as_ptr()) as *const u8), (44 as i32), ((b"Failed to read cell-index of IFE HW, rc: %d\0".as_ptr()) as *const u8), rc);
 };
                            break '__lbl_end;
                        }
                        if (((!(cam_cpas_is_feature_supported((((4 as i32)) as u32), (((((1 as u64)) << ((vfe_dev_idx) as u32))) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))))) || ((!(cam_cpas_is_feature_supported((((6 as i32)) as u32), (((((1 as u64)) << ((vfe_dev_idx) as u32))) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32)))))) {
                            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_component_bind\0".as_ptr()) as *const u8), (51 as i32), ((b"IFE:%d is not supported\0".as_ptr()) as *const u8), vfe_dev_idx);
 };
}
 };
                            break '__lbl_end;
                        }
                        vfe_hw_intf = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((120u64), (3264 as u32), ((b"cam_vfe_component_bind\0".as_ptr()) as *const u8), (55 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((120u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((120u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_hw_intf);
                        if (!(!(vfe_hw_intf).is_null())) {
                            rc = ((12 as i32)).wrapping_neg();
                            break '__lbl_end;
                        }
                        vfe_hw = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((3408u64), (3264 as u32), ((b"cam_vfe_component_bind\0".as_ptr()) as *const u8), (61 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((3408u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((3408u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } } })) as *mut cam_hw_info);
                        if (!(!(vfe_hw).is_null())) {
                            rc = ((12 as i32)).wrapping_neg();
                            break '__lbl_free_vfe_hw_intf;
                        }
                        ((*(vfe_hw)).soc_info).pdev = pdev;
                        ((*(vfe_hw)).soc_info).dev = (((&raw mut (*(pdev)).dev)) as *mut device);
                        ((*(vfe_hw)).soc_info).dev_name = (*(pdev)).name;
                        (*(vfe_hw_intf)).hw_priv = ((vfe_hw) as *mut core::ffi::c_void);
                        (*(vfe_hw_intf)).hw_idx = vfe_dev_idx;
                        ((*(vfe_hw_intf)).hw_ops).get_hw_caps = Some(cam_vfe_get_hw_caps);
                        ((*(vfe_hw_intf)).hw_ops).init = Some(cam_vfe_init_hw);
                        ((*(vfe_hw_intf)).hw_ops).deinit = Some(cam_vfe_deinit_hw);
                        ((*(vfe_hw_intf)).hw_ops).reset = Some(cam_vfe_reset);
                        ((*(vfe_hw_intf)).hw_ops).reserve = Some(cam_vfe_reserve);
                        ((*(vfe_hw_intf)).hw_ops).release = Some(cam_vfe_release);
                        ((*(vfe_hw_intf)).hw_ops).start = Some(cam_vfe_start);
                        ((*(vfe_hw_intf)).hw_ops).stop = Some(cam_vfe_stop);
                        ((*(vfe_hw_intf)).hw_ops).read = Some(cam_vfe_read);
                        ((*(vfe_hw_intf)).hw_ops).write = Some(cam_vfe_write);
                        ((*(vfe_hw_intf)).hw_ops).process_cmd = Some(cam_vfe_process_cmd);
                        ((*(vfe_hw_intf)).hw_ops).test_irq_line = Some(cam_vfe_test_irq_line);
                        (*(vfe_hw_intf)).hw_type = (((2 as i32)) as u32);
                        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_component_bind\0".as_ptr()) as *const u8), (87 as i32), ((b"VFE component bind, type %d index %d\0".as_ptr()) as *const u8), (*(vfe_hw_intf)).hw_type, (*(vfe_hw_intf)).hw_idx);
 };
}
 };
                        platform_set_drvdata(pdev, ((vfe_hw_intf) as *mut core::ffi::c_void));
                        (*(vfe_hw)).core_info = (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((56u64), (3264 as u32), ((b"cam_vfe_component_bind\0".as_ptr()) as *const u8), (92 as i32)) } else { { { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = __kvmalloc_node_noprof((56u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__3 = __kvmalloc_node_noprof((56u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__3 } } });
                        if (!(!((*(vfe_hw)).core_info).is_null())) {
                            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_component_bind\0".as_ptr()) as *const u8), (94 as i32), ((b"Failed to alloc for core\0".as_ptr()) as *const u8));
 };
}
 };
                            rc = ((12 as i32)).wrapping_neg();
                            break '__lbl_free_vfe_hw;
                        }
                        core_info = (((*(vfe_hw)).core_info) as *mut cam_vfe_hw_core_info);
                        match_dev = of_match_device((*(((*(pdev)).dev).driver)).of_match_table, (((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device));
                        if (!(!(match_dev).is_null())) {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_component_bind\0".as_ptr()) as *const u8), (103 as i32), ((b"Of_match Failed\0".as_ptr()) as *const u8));
 };
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_free_core_info;
                        }
                        hw_info = (((*(match_dev)).data) as *mut cam_vfe_hw_info);
                        (*(core_info)).vfe_hw_info = hw_info;
                        rc = cam_vfe_init_soc_resources((((&raw mut (*(vfe_hw)).soc_info)) as *mut cam_hw_soc_info), Some(cam_vfe_irq), ((vfe_hw) as *mut core::ffi::c_void));
                        if ((rc) < ((0 as i32))) {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_component_bind\0".as_ptr()) as *const u8), (113 as i32), ((b"Failed to init soc rc=%d\0".as_ptr()) as *const u8), rc);
 };
                            break '__lbl_free_core_info;
                        }
                        rc = cam_vfe_core_init(core_info, (((&raw mut (*(vfe_hw)).soc_info)) as *mut cam_hw_soc_info), vfe_hw_intf, hw_info);
                        if ((rc) < ((0 as i32))) {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_component_bind\0".as_ptr()) as *const u8), (120 as i32), ((b"Failed to init core rc=%d\0".as_ptr()) as *const u8), rc);
 };
                            break '__lbl_deinit_soc;
                        }
                        (*(vfe_hw)).hw_state = (0 as u32);
                        {
                            __mutex_init((((&raw mut (*(vfe_hw)).hw_mutex)) as *mut mutex), ((b"&vfe_hw->hw_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                        }
                        {
                            spinlock_check((((&raw mut (*(vfe_hw)).hw_lock)) as *mut spinlock));
                            (*((((&raw mut (*(vfe_hw)).hw_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                        }
                        init_completion((((&raw mut (*(vfe_hw)).hw_complete)) as *mut completion));
                        if (((*(vfe_hw_intf)).hw_idx) < ((((8 as i32)) as u32))) {
                            ((*((((&raw mut (cam_vfe_hw_list))) as *mut cam_isp_hw_intf_data)).wrapping_offset(((*(vfe_hw_intf)).hw_idx) as isize))).hw_intf = vfe_hw_intf;
                        }
                        vfe_soc_priv = ((((*(vfe_hw)).soc_info).soc_private) as *mut cam_vfe_soc_private);
                        ((*((((&raw mut (cam_vfe_hw_list))) as *mut cam_isp_hw_intf_data)).wrapping_offset(((*(vfe_hw_intf)).hw_idx) as isize))).num_hw_pid = (*(vfe_soc_priv)).num_pid;
                        {
                            i = (0 as u32);
                            let mut __kf_first_1: bool = true;
                            '__kf_loop_1: loop {
                                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((i) < ((*(vfe_soc_priv)).num_pid))) { break '__kf_loop_1; }
                                (*((((&raw mut ((*((((&raw mut (cam_vfe_hw_list))) as *mut cam_isp_hw_intf_data)).wrapping_offset(((*(vfe_hw_intf)).hw_idx) as isize))).hw_pid)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(vfe_soc_priv)).pid)) as *mut u32)).wrapping_offset((i) as isize));
                            }
                        }
                        ((*(vfe_hw)).soc_info).hw_id = (((((13824 as i32)) as u32)).wrapping_add(((*(vfe_hw)).soc_info).index));
                        rc = cam_vmvm_populate_hw_instance_info((((&raw mut (*(vfe_hw)).soc_info)) as *mut cam_hw_soc_info), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, u32) -> i32>::None), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_component_bind\0".as_ptr()) as *const u8), (141 as i32), ((b" hw instance populate failed: %d\0".as_ptr()) as *const u8), rc);
 };
                            break '__lbl_deinit_soc;
                        }
                        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_component_bind\0".as_ptr()) as *const u8), (146 as i32), ((b"VFE:%d component bound successfully\0".as_ptr()) as *const u8), (*(vfe_hw_intf)).hw_idx);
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
                        return rc;
                    } // label: deinit_soc
                    if (cam_vfe_deinit_soc_resources((((&raw mut (*(vfe_hw)).soc_info)) as *mut cam_hw_soc_info))) != 0 {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_component_bind\0".as_ptr()) as *const u8), (154 as i32), ((b"Failed to deinit soc\0".as_ptr()) as *const u8));
 };
                    }
                } // label: free_core_info
                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(vfe_hw)).core_info) as *const core::ffi::c_void)); } } else { { kvfree((((*(vfe_hw)).core_info) as *const core::ffi::c_void)); } });
            } // label: free_vfe_hw
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((vfe_hw) as *const core::ffi::c_void)); } } else { { kvfree(((vfe_hw) as *const core::ffi::c_void)); } });
        } // label: free_vfe_hw_intf
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((vfe_hw_intf) as *const core::ffi::c_void)); } } else { { kvfree(((vfe_hw_intf) as *const core::ffi::c_void)); } });
    } // label: end
    return rc;
    0 as i32
}

// source line 165
unsafe extern "C" fn cam_vfe_component_unbind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) {
    let mut vfe_hw: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut vfe_hw_intf: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    let mut core_info: *mut cam_vfe_hw_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_hw_core_info);
    let mut rc: i32 = 0 as i32;
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    '__lbl_free_vfe_hw_intf: {
        '__lbl_deinit_soc: {
            vfe_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
            vfe_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
            core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_hw_core_info);
            rc = (0 as i32);
            pdev = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
            vfe_hw_intf = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut cam_hw_intf);
            if (!(!(vfe_hw_intf).is_null())) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_component_unbind\0".as_ptr()) as *const u8), (176 as i32), ((b"Error! No data in pdev\0".as_ptr()) as *const u8));
 };
                return;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_component_unbind\0".as_ptr()) as *const u8), (181 as i32), ((b"VFE component unbind, type %d index %d\0".as_ptr()) as *const u8), (*(vfe_hw_intf)).hw_type, (*(vfe_hw_intf)).hw_idx);
 };
}
 };
            if (((*(vfe_hw_intf)).hw_idx) < ((((8 as i32)) as u32))) {
                ((*((((&raw mut (cam_vfe_hw_list))) as *mut cam_isp_hw_intf_data)).wrapping_offset(((*(vfe_hw_intf)).hw_idx) as isize))).hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
            }
            vfe_hw = (((*(vfe_hw_intf)).hw_priv) as *mut cam_hw_info);
            if (!(!(vfe_hw).is_null())) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_component_unbind\0".as_ptr()) as *const u8), (188 as i32), ((b"Error! HW data is NULL\0".as_ptr()) as *const u8));
 };
                break '__lbl_free_vfe_hw_intf;
            }
            core_info = (((*(vfe_hw)).core_info) as *mut cam_vfe_hw_core_info);
            if (!(!(core_info).is_null())) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_component_unbind\0".as_ptr()) as *const u8), (194 as i32), ((b"Error! core data NULL\0".as_ptr()) as *const u8));
 };
                break '__lbl_deinit_soc;
            }
            rc = cam_vfe_core_deinit(core_info, (*(core_info)).vfe_hw_info);
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_component_unbind\0".as_ptr()) as *const u8), (200 as i32), ((b"Failed to deinit core rc=%d\0".as_ptr()) as *const u8), rc);
 };
            }
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(vfe_hw)).core_info) as *const core::ffi::c_void)); } } else { { kvfree((((*(vfe_hw)).core_info) as *const core::ffi::c_void)); } });
        } // label: deinit_soc
        rc = cam_vfe_deinit_soc_resources((((&raw mut (*(vfe_hw)).soc_info)) as *mut cam_hw_soc_info));
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_component_unbind\0".as_ptr()) as *const u8), (207 as i32), ((b"Failed to deinit soc rc=%d\0".as_ptr()) as *const u8), rc);
 };
        }
        mutex_destroy((((&raw mut (*(vfe_hw)).hw_mutex)) as *mut mutex));
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((vfe_hw) as *const core::ffi::c_void)); } } else { { kvfree(((vfe_hw) as *const core::ffi::c_void)); } });
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_component_unbind\0".as_ptr()) as *const u8), (212 as i32), ((b"VFE%d component unbound\0".as_ptr()) as *const u8), (*(vfe_hw_intf)).hw_idx);
 };
}
 };
    } // label: free_vfe_hw_intf
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((vfe_hw_intf) as *const core::ffi::c_void)); } } else { { kvfree(((vfe_hw_intf) as *const core::ffi::c_void)); } });
}

// source line 223
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_get_num_ifes(mut num_ifes: *mut u32) {
    if !(num_ifes).is_null() {
        (*(num_ifes)) = g_num_ife_hws;
    } else {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_get_num_ifes\0".as_ptr()) as *const u8), (228 as i32), ((b"Invalid argument, g_num_ife_hws: %u\0".as_ptr()) as *const u8), g_num_ife_hws);
 };
    }
}

// source line 231
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_get_num_ife_lites(mut num_ife_lites: *mut u32) {
    if !(num_ife_lites).is_null() {
        (*(num_ife_lites)) = g_num_ife_lite_hws;
    } else {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_get_num_ife_lites\0".as_ptr()) as *const u8), (236 as i32), ((b"Invalid argument, g_num_ife_lite_hws: %u\0".as_ptr()) as *const u8), g_num_ife_lite_hws);
 };
    }
}

// source line 239
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_probe(mut pdev: *mut platform_device) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut compatible_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut of_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_probe\0".as_ptr()) as *const u8), (245 as i32), ((b"Adding VFE component\0".as_ptr()) as *const u8));
 };
}
 };
    of_node = ((*(pdev)).dev).of_node;
    rc = of_property_read_string_index(((of_node) as *const device_node), ((b"compatible\0".as_ptr()) as *const u8), (0 as i32), (((&raw mut (compatible_name))) as *mut *const u8));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_probe\0".as_ptr()) as *const u8), (252 as i32), ((b"No compatible string present for: %s, rc: %d\0".as_ptr()) as *const u8), (*(pdev)).name, rc);
 };
    }
    if ((strnstr(compatible_name, ((b"lite\0".as_ptr()) as *const u8), strlen(compatible_name))) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        { let __old = g_num_ife_lite_hws; let __nv = (__old).wrapping_add(1); g_num_ife_lite_hws = __nv; __old };
    } else {
        if ((strnstr(compatible_name, ((b"vfe\0".as_ptr()) as *const u8), strlen(compatible_name))) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
            { let __old = g_num_ife_hws; let __nv = (__old).wrapping_add(1); g_num_ife_hws = __nv; __old };
        } else {
            if ((strnstr(compatible_name, ((b"mc_tfe\0".as_ptr()) as *const u8), strlen(compatible_name))) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                { let __old = g_num_ife_hws; let __nv = (__old).wrapping_add(1); g_num_ife_hws = __nv; __old };
            } else {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_probe\0".as_ptr()) as *const u8), (261 as i32), ((b"Failed to increment number of IFEs/IFE-LITEs\0".as_ptr()) as *const u8));
 };
            }
        }
    }
    rc = component_add((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_vfe_component_ops))) as *const component_ops));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_probe\0".as_ptr()) as *const u8), (265 as i32), ((b"failed to add component rc: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 270
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_remove(mut pdev: *mut platform_device) {
    component_del((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_vfe_component_ops))) as *const component_ops));
}

// source line 275
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_hw_init(mut vfe_hw_intf: *mut *mut cam_isp_hw_intf_data, mut hw_idx: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    if !(((*((((&raw mut (cam_vfe_hw_list))) as *mut cam_isp_hw_intf_data)).wrapping_offset((hw_idx) as isize))).hw_intf).is_null() {
        (*(vfe_hw_intf)) = (((((((&raw mut (cam_vfe_hw_list))) as *mut cam_isp_hw_intf_data)).wrapping_offset((hw_idx) as isize))) as *mut cam_isp_hw_intf_data);
        rc = (0 as i32);
    } else {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_hw_init\0".as_ptr()) as *const u8), (284 as i32), ((b"inval param\0".as_ptr()) as *const u8));
 };
        (*(vfe_hw_intf)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_intf_data);
        rc = ((19 as i32)).wrapping_neg();
    }
    return rc;
}

