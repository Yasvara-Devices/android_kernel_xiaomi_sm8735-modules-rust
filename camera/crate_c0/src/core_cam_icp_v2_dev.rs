// ===========================================================================
// LAYER 1: Module Core Logic — cam_icp_v2_dev
// Source: qcom/opensource/camera-kernel/drivers/cam_icp/icp_hw/icp_proc/icp_v2_hw/cam_icp_v2_dev.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_camera_c0_t84_init_completion"]
    fn init_completion(x: *mut completion);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut max_icp_v2_hw_idx: i32 = ((1 as i32)).wrapping_neg();
    pub static mut cam_icp_hw_list: [cam_icp_hw_intf_data; 2] = [unsafe { core::mem::zeroed() }; 2];
    #[unsafe(no_mangle)]
    pub static mut cam_icp_v2_hw_info: [cam_icp_v2_hw_info; 1] = unsafe { { let mut __init: [cam_icp_v2_hw_info; 1] = core::mem::zeroed();
__init[0].ob_irq_status = (((12 as i32)) as u32);
__init[0].ob_irq_mask = (0 as u32);
__init[0].ob_irq_clear = (((4 as i32)) as u32);
__init[0].ob_irq_set = (((8 as i32)) as u32);
__init[0].ob_irq_cmd = (((16 as i32)) as u32);
__init[0].host2icpint = (((292 as i32)) as u32);
__init[0].pfault_info = (((296 as i32)) as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut cam_icp_v2_1_hw_info: [cam_icp_v2_hw_info; 1] = unsafe { { let mut __init: [cam_icp_v2_hw_info; 1] = core::mem::zeroed();
__init[0].ob_irq_status = (((524 as i32)) as u32);
__init[0].ob_irq_mask = (((512 as i32)) as u32);
__init[0].ob_irq_clear = (((516 as i32)) as u32);
__init[0].ob_irq_set = (((520 as i32)) as u32);
__init[0].ob_irq_cmd = (((528 as i32)) as u32);
__init[0].host2icpint = (((768 as i32)) as u32);
__init[0].pfault_info = (((1024 as i32)) as u32);
__init } };
    pub static cam_icp_v2_component_ops: component_ops = unsafe { { let mut __init: component_ops = core::mem::zeroed();
__init.bind = Some(cam_icp_v2_component_bind);
__init.unbind = Some(cam_icp_v2_component_unbind);
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static cam_icp_v2_match: [of_device_id; 3] = unsafe { { let mut __init: [of_device_id; 3] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 99u8;
__init[0].compatible[6] = 97u8;
__init[0].compatible[7] = 109u8;
__init[0].compatible[8] = 45u8;
__init[0].compatible[9] = 105u8;
__init[0].compatible[10] = 99u8;
__init[0].compatible[11] = 112u8;
__init[0].compatible[12] = 95u8;
__init[0].compatible[13] = 118u8;
__init[0].compatible[14] = 50u8;
__init[0].data = (((((&raw mut (cam_icp_v2_hw_info))) as *mut [cam_icp_v2_hw_info; 1])) as *const core::ffi::c_void);
__init[1].compatible[0] = 113u8;
__init[1].compatible[1] = 99u8;
__init[1].compatible[2] = 111u8;
__init[1].compatible[3] = 109u8;
__init[1].compatible[4] = 44u8;
__init[1].compatible[5] = 99u8;
__init[1].compatible[6] = 97u8;
__init[1].compatible[7] = 109u8;
__init[1].compatible[8] = 45u8;
__init[1].compatible[9] = 105u8;
__init[1].compatible[10] = 99u8;
__init[1].compatible[11] = 112u8;
__init[1].compatible[12] = 95u8;
__init[1].compatible[13] = 118u8;
__init[1].compatible[14] = 50u8;
__init[1].compatible[15] = 95u8;
__init[1].compatible[16] = 49u8;
__init[1].data = (((((&raw mut (cam_icp_v2_1_hw_info))) as *mut [cam_icp_v2_hw_info; 1])) as *const core::ffi::c_void);
__init } };
    #[unsafe(no_mangle)]
    pub static mut cam_icp_v2_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(cam_icp_v2_driver_probe);
__init.remove = Some(cam_icp_v2_driver_remove);
__init.driver.name = ((b"cam-icp_v2\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (cam_icp_v2_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init } };
}
use __globals::max_icp_v2_hw_idx;
use __globals::cam_icp_hw_list;
pub use __globals::cam_icp_v2_hw_info;
pub use __globals::cam_icp_v2_1_hw_info;
use __globals::cam_icp_v2_component_ops;
use __globals::cam_icp_v2_match;
pub use __globals::cam_icp_v2_driver;

core::arch::global_asm!(".globl __mod_device_table__kmod_camera__of__cam_icp_v2_match\n.set __mod_device_table__kmod_camera__of__cam_icp_v2_match, cam_icp_v2_match\n.type __mod_device_table__kmod_camera__of__cam_icp_v2_match, %object\n.size __mod_device_table__kmod_camera__of__cam_icp_v2_match, 600");

// source line 48
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_v2_get_device_num() -> u32 {
    return ((((max_icp_v2_hw_idx).wrapping_add((1 as i32)))) as u32);
}

// source line 53
unsafe extern "C" fn cam_icp_v2_soc_info_init(mut soc_info: *mut cam_hw_soc_info, mut pdev: *mut platform_device) -> i32 {
    let mut icp_soc_info: *mut cam_icp_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_soc_info);
    icp_soc_info = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((88u64), (3264 as u32), ((b"cam_icp_v2_soc_info_init\0".as_ptr()) as *const u8), (58 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((88u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((88u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_icp_soc_info);
    if (!(!(icp_soc_info).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(soc_info)).pdev = pdev;
    (*(soc_info)).dev = (((&raw mut (*(pdev)).dev)) as *mut device);
    (*(soc_info)).dev_name = (*(pdev)).name;
    (*(soc_info)).soc_private = ((icp_soc_info) as *mut core::ffi::c_void);
    (*(icp_soc_info)).dev_type = (((1 as i32)) as u32);
    return (0 as i32);
}

// source line 72
#[inline(always)]
unsafe extern "C" fn cam_icp_v2_soc_info_deinit(mut soc_info: *mut cam_hw_soc_info) {
    let mut icp_soc_info: *mut cam_icp_soc_info = (((*(soc_info)).soc_private) as *mut cam_icp_soc_info);
    if !((*(icp_soc_info)).pid).is_null() {
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(icp_soc_info)).pid) as *const core::ffi::c_void)); } } else { { kvfree((((*(icp_soc_info)).pid) as *const core::ffi::c_void)); } });
        (*(icp_soc_info)).pid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(soc_info)).soc_private) as *const core::ffi::c_void)); } } else { { kvfree((((*(soc_info)).soc_private) as *const core::ffi::c_void)); } });
    (*(soc_info)).soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
}

// source line 85
unsafe extern "C" fn cam_icp_v2_component_bind(mut dev: *mut device, mut mdev: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut icp_v2_intf: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    let mut icp_v2_info: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut core_info: *mut cam_icp_v2_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_v2_core_info);
    let mut match_dev: *const of_device_id = (core::ptr::null_mut::<core::ffi::c_void>() as *const of_device_id);
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut ts_start: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts_end: timespec64 = core::mem::zeroed::<timespec64>();
    let mut microsec: i64 = 0 as i64;
    let mut icp_soc_info: *mut cam_icp_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_soc_info);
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
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_free_hw_intf: {
        '__lbl_free_hw_info: {
            '__lbl_free_core_info: {
                '__lbl_free_soc_info: {
                    '__lbl_res_deinit: {
                        rc = (0 as i32);
                        icp_v2_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
                        icp_v2_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
                        core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_v2_core_info);
                        match_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *const of_device_id);
                        pdev = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
                        microsec = (0 as i64);
                        ktime_get_real_ts64((((&raw mut (ts_start))) as *mut timespec64));
                        match_dev = of_match_device((*(((*(pdev)).dev).driver)).of_match_table, (((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device));
                        if (!(!(match_dev).is_null())) {
                            { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_v2_component_bind\0".as_ptr()) as *const u8), (102 as i32), ((b"No ICP v2 hardware info\0".as_ptr()) as *const u8));
 };
}
 };
                            return ((22 as i32)).wrapping_neg();
                        }
                        icp_v2_intf = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((120u64), (3264 as u32), ((b"cam_icp_v2_component_bind\0".as_ptr()) as *const u8), (106 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((120u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((120u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_hw_intf);
                        if (!(!(icp_v2_intf).is_null())) {
                            return ((12 as i32)).wrapping_neg();
                        }
                        icp_v2_info = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((3408u64), (3264 as u32), ((b"cam_icp_v2_component_bind\0".as_ptr()) as *const u8), (110 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((3408u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((3408u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } } })) as *mut cam_hw_info);
                        if (!(!(icp_v2_info).is_null())) {
                            rc = ((12 as i32)).wrapping_neg();
                            break '__lbl_free_hw_intf;
                        }
                        core_info = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((112u64), (3264 as u32), ((b"cam_icp_v2_component_bind\0".as_ptr()) as *const u8), (116 as i32)) } else { { { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = __kvmalloc_node_noprof((112u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__3 = __kvmalloc_node_noprof((112u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__3 } } })) as *mut cam_icp_v2_core_info);
                        if (!(!(core_info).is_null())) {
                            rc = ((12 as i32)).wrapping_neg();
                            break '__lbl_free_hw_info;
                        }
                        (*(core_info)).hw_info = (((*(match_dev)).data) as *mut cam_icp_v2_hw_info);
                        (*(icp_v2_info)).core_info = ((core_info) as *mut core::ffi::c_void);
                        rc = cam_icp_v2_soc_info_init((((&raw mut (*(icp_v2_info)).soc_info)) as *mut cam_hw_soc_info), pdev);
                        if (rc) != 0 {
                            break '__lbl_free_core_info;
                        }
                        {
                            __mutex_init((((&raw mut (*(icp_v2_info)).hw_mutex)) as *mut mutex), ((b"&icp_v2_info->hw_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                        }
                        {
                            spinlock_check((((&raw mut (*(icp_v2_info)).hw_lock)) as *mut spinlock));
                            (*((((&raw mut (*(icp_v2_info)).hw_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                        }
                        init_completion((((&raw mut (*(icp_v2_info)).hw_complete)) as *mut completion));
                        rc = cam_icp_soc_resources_init((((&raw mut (*(icp_v2_info)).soc_info)) as *mut cam_hw_soc_info), Some(cam_icp_v2_handle_irq), ((icp_v2_info) as *mut core::ffi::c_void));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_component_bind\0".as_ptr()) as *const u8), (136 as i32), ((b"soc resources init failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
                            break '__lbl_free_soc_info;
                        }
                        rc = cam_icp_v2_core_init((((&raw mut (*(icp_v2_info)).soc_info)) as *mut cam_hw_soc_info), core_info);
                        if (rc) != 0 {
                            break '__lbl_free_soc_info;
                        }
                        (*(icp_v2_intf)).hw_priv = ((icp_v2_info) as *mut core::ffi::c_void);
                        (*(icp_v2_intf)).hw_type = (((1 as i32)) as u32);
                        (*(icp_v2_intf)).hw_idx = ((*(icp_v2_info)).soc_info).index;
                        ((*(icp_v2_intf)).hw_ops).init = Some(cam_icp_v2_hw_init);
                        ((*(icp_v2_intf)).hw_ops).deinit = Some(cam_icp_v2_hw_deinit);
                        ((*(icp_v2_intf)).hw_ops).process_cmd = Some(cam_icp_v2_process_cmd);
                        ((*(icp_v2_intf)).hw_ops).test_irq_line = Some(cam_icp_v2_test_irq_line);
                        ((*(icp_v2_info)).soc_info).hw_id = (((((14080 as i32)) as u32)).wrapping_add(((*(icp_v2_info)).soc_info).index));
                        rc = cam_vmvm_populate_hw_instance_info((((&raw mut (*(icp_v2_info)).soc_info)) as *mut cam_hw_soc_info), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, u32) -> i32>::None), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_component_bind\0".as_ptr()) as *const u8), (155 as i32), ((b" hw instance populate failed: %d\0".as_ptr()) as *const u8), rc);
 };
                            break '__lbl_res_deinit;
                        }
                        rc = cam_icp_v2_cpas_register(icp_v2_intf);
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_component_bind\0".as_ptr()) as *const u8), (161 as i32), ((b"cpas registration failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
                            break '__lbl_res_deinit;
                        }
                        if (((((*(icp_v2_intf)).hw_idx) as i32)) > (max_icp_v2_hw_idx)) {
                            max_icp_v2_hw_idx = (((*(icp_v2_intf)).hw_idx) as i32);
                        }
                        icp_soc_info = ((((*(icp_v2_info)).soc_info).soc_private) as *mut cam_icp_soc_info);
                        ((*((((&raw mut (cam_icp_hw_list))) as *mut cam_icp_hw_intf_data)).wrapping_offset(((*(icp_v2_intf)).hw_idx) as isize))).pid = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((((((*(icp_soc_info)).num_pid) as u64)).wrapping_mul((4u64))), (3264 as u32), ((b"cam_icp_v2_component_bind\0".as_ptr()) as *const u8), (170 as i32)) } else { { { let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__5 = __kvmalloc_node_noprof((((((*(icp_soc_info)).num_pid) as u64)).wrapping_mul((4u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__5 = __kvmalloc_node_noprof((((((*(icp_soc_info)).num_pid) as u64)).wrapping_mul((4u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__5 } } }) } else { { { let mut _res__7: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__8: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__7 = _kvmalloc_array_node_noprof((((*(icp_soc_info)).num_pid) as u64), (4u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__7 = _kvmalloc_array_node_noprof((((*(icp_soc_info)).num_pid) as u64), (4u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__7 } } })) as *mut u32);
                        if (!(!(((*((((&raw mut (cam_icp_hw_list))) as *mut cam_icp_hw_intf_data)).wrapping_offset(((*(icp_v2_intf)).hw_idx) as isize))).pid).is_null())) {
                            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_component_bind\0".as_ptr()) as *const u8), (172 as i32), ((b"Failed at allocating memory for icp hw list\0".as_ptr()) as *const u8));
 };
                            rc = ((12 as i32)).wrapping_neg();
                            break '__lbl_res_deinit;
                        }
                        ((*((((&raw mut (cam_icp_hw_list))) as *mut cam_icp_hw_intf_data)).wrapping_offset(((*(icp_v2_intf)).hw_idx) as isize))).hw_intf = icp_v2_intf;
                        ((*((((&raw mut (cam_icp_hw_list))) as *mut cam_icp_hw_intf_data)).wrapping_offset(((*(icp_v2_intf)).hw_idx) as isize))).num_pid = (*(icp_soc_info)).num_pid;
                        {
                            i = (0 as i32);
                            let mut __kf_first_1: bool = true;
                            '__kf_loop_1: loop {
                                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((((i) as u32)) < ((*(icp_soc_info)).num_pid))) { break '__kf_loop_1; }
                                (*(((*((((&raw mut (cam_icp_hw_list))) as *mut cam_icp_hw_intf_data)).wrapping_offset(((*(icp_v2_intf)).hw_idx) as isize))).pid).wrapping_offset((i) as isize)) = (*((*(icp_soc_info)).pid).wrapping_offset((i) as isize));
                            }
                        }
                        platform_set_drvdata(pdev, (((((((((&raw mut (cam_icp_hw_list))) as *mut cam_icp_hw_intf_data)).wrapping_offset(((*(icp_v2_intf)).hw_idx) as isize))) as *mut cam_icp_hw_intf_data)) as *mut core::ffi::c_void));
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
                        return (0 as i32);
                    } // label: res_deinit
                    cam_icp_soc_resources_deinit((((&raw mut (*(icp_v2_info)).soc_info)) as *mut cam_hw_soc_info));
                } // label: free_soc_info
                cam_icp_v2_soc_info_deinit((((&raw mut (*(icp_v2_info)).soc_info)) as *mut cam_hw_soc_info));
            } // label: free_core_info
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((core_info) as *const core::ffi::c_void)); } } else { { kvfree(((core_info) as *const core::ffi::c_void)); } });
        } // label: free_hw_info
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((icp_v2_info) as *const core::ffi::c_void)); } } else { { kvfree(((icp_v2_info) as *const core::ffi::c_void)); } });
    } // label: free_hw_intf
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((icp_v2_intf) as *const core::ffi::c_void)); } } else { { kvfree(((icp_v2_intf) as *const core::ffi::c_void)); } });
    return rc;
    0 as i32
}

// source line 203
unsafe extern "C" fn cam_icp_v2_component_unbind(mut dev: *mut device, mut mdev: *mut device, mut data: *mut core::ffi::c_void) {
    let mut pdev: *mut platform_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    let mut icp_v2_intf: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    let mut icp_v2_info: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut icp_intf_data: *mut cam_icp_hw_intf_data = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut cam_icp_hw_intf_data);
    if (!(!(icp_intf_data).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_component_unbind\0".as_ptr()) as *const u8), (213 as i32), ((b"Error No data in pdev\0".as_ptr()) as *const u8));
 };
        return;
    }
    icp_v2_intf = (*(icp_intf_data)).hw_intf;
    if (!(!(icp_v2_intf).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_component_unbind\0".as_ptr()) as *const u8), (219 as i32), ((b"Error No ICP dev interface\0".as_ptr()) as *const u8));
 };
        return;
    }
    icp_v2_info = (((*(icp_v2_intf)).hw_priv) as *mut cam_hw_info);
    cam_icp_v2_cpas_unregister(icp_v2_intf);
    cam_icp_soc_resources_deinit((((&raw mut (*(icp_v2_info)).soc_info)) as *mut cam_hw_soc_info));
    if !((*(icp_intf_data)).pid).is_null() {
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(icp_intf_data)).pid) as *const core::ffi::c_void)); } } else { { kvfree((((*(icp_intf_data)).pid) as *const core::ffi::c_void)); } });
    }
    cam_icp_v2_soc_info_deinit((((&raw mut (*(icp_v2_info)).soc_info)) as *mut cam_hw_soc_info));
    max_icp_v2_hw_idx = ((1 as i32)).wrapping_neg();
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(icp_v2_info)).core_info) as *const core::ffi::c_void)); } } else { { kvfree((((*(icp_v2_info)).core_info) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((icp_v2_info) as *const core::ffi::c_void)); } } else { { kvfree(((icp_v2_info) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((icp_v2_intf) as *const core::ffi::c_void)); } } else { { kvfree(((icp_v2_intf) as *const core::ffi::c_void)); } });
}

// source line 256
unsafe extern "C" fn cam_icp_v2_driver_probe(mut pdev: *mut platform_device) -> i32 {
    let mut rc: i32 = component_add((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_icp_v2_component_ops))) as *const component_ops));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_driver_probe\0".as_ptr()) as *const u8), (262 as i32), ((b"cam-icp_v2 component add failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 267
unsafe extern "C" fn cam_icp_v2_driver_remove(mut pdev: *mut platform_device) {
    component_del((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_icp_v2_component_ops))) as *const component_ops));
}

// source line 283
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_v2_init_module() -> i32 {
    return __platform_driver_register((((&raw mut (cam_icp_v2_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"camera\0".as_ptr()) as *const u8));
}

// source line 288
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_v2_exit_module() {
    platform_driver_unregister((((&raw mut (cam_icp_v2_driver))) as *mut platform_driver));
}

