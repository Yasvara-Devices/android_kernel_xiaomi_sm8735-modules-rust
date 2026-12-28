// ===========================================================================
// LAYER 1: Module Core Logic — ipe_dev
// Source: qcom/opensource/camera-kernel/drivers/cam_icp/icp_hw/ipe_hw/ipe_dev.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_camera_c0_t79_init_completion"]
    fn init_completion(x: *mut completion);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut cam_ipe_hw_list: [cam_icp_hw_intf_data; 1] = [unsafe { core::mem::zeroed() }; 1];
    pub static mut cam_ipe_hw_info: [cam_ipe_device_hw_info; 1] = unsafe { { let mut __init: [cam_ipe_device_hw_info; 1] = core::mem::zeroed();
__init[0].hw_idx = (0 as u32);
__init[0].pwr_ctrl = (((64 as i32)) as u32);
__init[0].pwr_status = (((60 as i32)) as u32);
__init } };
    pub static mut cam_ipe680_hw_info: [cam_ipe_device_hw_info; 1] = unsafe { { let mut __init: [cam_ipe_device_hw_info; 1] = core::mem::zeroed();
__init[0].hw_idx = (0 as u32);
__init[0].pwr_ctrl = (((64 as i32)) as u32);
__init[0].pwr_status = (((60 as i32)) as u32);
__init } };
    pub static cam_ipe_component_ops: component_ops = unsafe { { let mut __init: component_ops = core::mem::zeroed();
__init.bind = Some(cam_ipe_component_bind);
__init.unbind = Some(cam_ipe_component_unbind);
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static cam_ipe_dt_match: [of_device_id; 3] = unsafe { { let mut __init: [of_device_id; 3] = core::mem::zeroed();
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
__init[0].compatible[10] = 112u8;
__init[0].compatible[11] = 101u8;
__init[0].data = (((((&raw mut (cam_ipe_hw_info))) as *mut [cam_ipe_device_hw_info; 1])) as *const core::ffi::c_void);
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
__init[1].compatible[10] = 112u8;
__init[1].compatible[11] = 101u8;
__init[1].compatible[12] = 54u8;
__init[1].compatible[13] = 56u8;
__init[1].compatible[14] = 48u8;
__init[1].data = (((((&raw mut (cam_ipe680_hw_info))) as *mut [cam_ipe_device_hw_info; 1])) as *const core::ffi::c_void);
__init } };
    #[unsafe(no_mangle)]
    pub static mut cam_ipe_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(cam_ipe_probe);
__init.remove = Some(cam_ipe_remove);
__init.driver.name = ((b"cam-ipe\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.of_match_table = (((&raw const (cam_ipe_dt_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init } };
}
use __globals::cam_ipe_hw_list;
use __globals::cam_ipe_hw_info;
use __globals::cam_ipe680_hw_info;
use __globals::cam_ipe_component_ops;
use __globals::cam_ipe_dt_match;
pub use __globals::cam_ipe_driver;

core::arch::global_asm!(".globl __mod_device_table__kmod_camera__of__cam_ipe_dt_match\n.set __mod_device_table__kmod_camera__of__cam_ipe_dt_match, cam_ipe_dt_match\n.type __mod_device_table__kmod_camera__of__cam_ipe_dt_match, %object\n.size __mod_device_table__kmod_camera__of__cam_ipe_dt_match, 600");

// source line 43
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ipe_register_cpas(mut soc_info: *mut cam_hw_soc_info, mut core_info: *mut cam_ipe_device_core_info, mut hw_idx: u32) -> i32 {
    let mut cpas_register_params: cam_cpas_register_params = core::mem::zeroed::<cam_cpas_register_params>();
    let mut rc: i32 = 0 as i32;
    (cpas_register_params).dev = (((&raw mut (*((*(soc_info)).pdev)).dev)) as *mut device);
    memcpy((((((&raw mut (cpas_register_params).identifier)) as *mut u8)) as *mut core::ffi::c_void), ((b"ipe\0".as_ptr()) as *const core::ffi::c_void), (4u64));
    (cpas_register_params).cam_cpas_client_cb = (Option::<unsafe extern "C" fn(u32, *mut core::ffi::c_void, *mut cam_cpas_irq_data) -> bool>::None);
    (cpas_register_params).cell_index = hw_idx;
    (cpas_register_params).userdata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    rc = cam_cpas_register_client((((&raw mut (cpas_register_params))) as *mut cam_cpas_register_params));
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_ipe_register_cpas\0".as_ptr()) as *const u8), (58 as i32), ((b"failed: %d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    (*(core_info)).cpas_handle = (cpas_register_params).client_handle;
    return rc;
}

// source line 66
unsafe extern "C" fn cam_ipe_component_bind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut ipe_dev: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut ipe_dev_intf: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    let mut match_dev: *const of_device_id = (core::ptr::null_mut::<core::ffi::c_void>() as *const of_device_id);
    let mut core_info: *mut cam_ipe_device_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ipe_device_core_info);
    let mut hw_info: *mut cam_ipe_device_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ipe_device_hw_info);
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut query: cam_cpas_query_cap = core::mem::zeroed::<cam_cpas_query_cap>();
    let mut cam_caps: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut num_cap_mask: u32 = 0 as u32;
    let mut hw_idx: u32 = 0 as u32;
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut ts_start: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts_end: timespec64 = core::mem::zeroed::<timespec64>();
    let mut microsec: i64 = 0 as i64;
    let mut ipe_soc_priv: *mut cam_ipe_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ipe_soc_private);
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
    '__lbl_free_dev_intf: {
        '__lbl_free_dev: {
            '__lbl_free_core_info: {
                '__lbl_free_soc_resources: {
                    ipe_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
                    ipe_dev_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
                    match_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *const of_device_id);
                    core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ipe_device_core_info);
                    hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ipe_device_hw_info);
                    rc = (0 as i32);
                    pdev = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
                    microsec = (0 as i64);
                    ktime_get_real_ts64((((&raw mut (ts_start))) as *mut timespec64));
                    of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"cell-index\0".as_ptr()) as *const u8), (((&raw mut (hw_idx))) as *mut u32));
                    rc = cam_cpas_get_hw_info((((&raw mut (query).camera_family)) as *mut u32), (((&raw mut (query).camera_version)) as *mut cam_hw_version), (((&raw mut (query).cpas_version)) as *mut cam_hw_version), (((&raw mut (cam_caps))) as *mut *mut u32), (((&raw mut (num_cap_mask))) as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_fuse_info), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_domain_id_caps));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_ipe_component_bind\0".as_ptr()) as *const u8), (91 as i32), ((b"failed to get hw info rc=%d\0".as_ptr()) as *const u8), rc);
 };
                        return rc;
                    }
                    if (((!(((((*(cam_caps).wrapping_offset(((0 as i32)) as isize))) & ((((8192 as i32)) as u32)))) != 0))) && ((hw_idx) != 0)) {
                        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_ipe_component_bind\0".as_ptr()) as *const u8), (96 as i32), ((b"IPE1 hw idx = %d\n\0".as_ptr()) as *const u8), hw_idx);
 };
                        return ((22 as i32)).wrapping_neg();
                    }
                    ipe_dev_intf = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((120u64), (3264 as u32), ((b"cam_ipe_component_bind\0".as_ptr()) as *const u8), (100 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((120u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((120u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_hw_intf);
                    if (!(!(ipe_dev_intf).is_null())) {
                        return ((12 as i32)).wrapping_neg();
                    }
                    (*(ipe_dev_intf)).hw_idx = hw_idx;
                    ipe_dev = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((3408u64), (3264 as u32), ((b"cam_ipe_component_bind\0".as_ptr()) as *const u8), (105 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((3408u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((3408u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } } })) as *mut cam_hw_info);
                    if (!(!(ipe_dev).is_null())) {
                        rc = ((12 as i32)).wrapping_neg();
                        break '__lbl_free_dev_intf;
                    }
                    ((*(ipe_dev)).soc_info).pdev = pdev;
                    ((*(ipe_dev)).soc_info).dev = (((&raw mut (*(pdev)).dev)) as *mut device);
                    ((*(ipe_dev)).soc_info).dev_name = (*(pdev)).name;
                    (*(ipe_dev_intf)).hw_priv = ((ipe_dev) as *mut core::ffi::c_void);
                    ((*(ipe_dev_intf)).hw_ops).init = Some(cam_ipe_init_hw);
                    ((*(ipe_dev_intf)).hw_ops).deinit = Some(cam_ipe_deinit_hw);
                    ((*(ipe_dev_intf)).hw_ops).process_cmd = Some(cam_ipe_process_cmd);
                    (*(ipe_dev_intf)).hw_type = (((2 as i32)) as u32);
                    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_ipe_component_bind\0".as_ptr()) as *const u8), (122 as i32), ((b"IPE component bind type %d index %d\0".as_ptr()) as *const u8), (*(ipe_dev_intf)).hw_type, (*(ipe_dev_intf)).hw_idx);
 };
}
 };
                    platform_set_drvdata(pdev, (((((((((&raw mut (cam_ipe_hw_list))) as *mut cam_icp_hw_intf_data)).wrapping_offset((hw_idx) as isize))) as *mut cam_icp_hw_intf_data)) as *mut core::ffi::c_void));
                    (*(ipe_dev)).core_info = (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((24u64), (3264 as u32), ((b"cam_ipe_component_bind\0".as_ptr()) as *const u8), (127 as i32)) } else { { { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = __kvmalloc_node_noprof((24u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__3 = __kvmalloc_node_noprof((24u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__3 } } });
                    if (!(!((*(ipe_dev)).core_info).is_null())) {
                        rc = ((12 as i32)).wrapping_neg();
                        break '__lbl_free_dev;
                    }
                    core_info = (((*(ipe_dev)).core_info) as *mut cam_ipe_device_core_info);
                    match_dev = of_match_device((*(((*(pdev)).dev).driver)).of_match_table, (((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device));
                    if (!(!(match_dev).is_null())) {
                        { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_ipe_component_bind\0".as_ptr()) as *const u8), (136 as i32), ((b"No ipe hardware info\0".as_ptr()) as *const u8));
 };
}
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_free_core_info;
                    }
                    hw_info = (((*(match_dev)).data) as *mut cam_ipe_device_hw_info);
                    (*(core_info)).ipe_hw_info = hw_info;
                    rc = cam_ipe_init_soc_resources((((&raw mut (*(ipe_dev)).soc_info)) as *mut cam_hw_soc_info), Some(cam_ipe_irq), ((ipe_dev) as *mut core::ffi::c_void));
                    if ((rc) < ((0 as i32))) {
                        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_ipe_component_bind\0".as_ptr()) as *const u8), (146 as i32), ((b"failed to init_soc\0".as_ptr()) as *const u8));
 };
                        break '__lbl_free_core_info;
                    }
                    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_ipe_component_bind\0".as_ptr()) as *const u8), (151 as i32), ((b"cam_ipe_init_soc_resources : %pK\0".as_ptr()) as *const u8), (((((&raw mut (*(ipe_dev)).soc_info)) as *mut cam_hw_soc_info)) as *mut core::ffi::c_void));
 };
}
 };
                    ((*(ipe_dev)).soc_info).hw_id = (((((14336 as i32)) as u32)).wrapping_add(((*(ipe_dev)).soc_info).index));
                    rc = cam_vmvm_populate_hw_instance_info((((&raw mut (*(ipe_dev)).soc_info)) as *mut cam_hw_soc_info), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, u32) -> i32>::None), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_ipe_component_bind\0".as_ptr()) as *const u8), (156 as i32), ((b"hw instance populate failed: %d\0".as_ptr()) as *const u8), rc);
 };
                        break '__lbl_free_soc_resources;
                    }
                    rc = cam_ipe_register_cpas((((&raw mut (*(ipe_dev)).soc_info)) as *mut cam_hw_soc_info), core_info, (*(ipe_dev_intf)).hw_idx);
                    if ((rc) < ((0 as i32))) {
                        break '__lbl_free_soc_resources;
                    }
                    (*(ipe_dev)).hw_state = (0 as u32);
                    ipe_soc_priv = ((((*(ipe_dev)).soc_info).soc_private) as *mut cam_ipe_soc_private);
                    ((*((((&raw mut (cam_ipe_hw_list))) as *mut cam_icp_hw_intf_data)).wrapping_offset((hw_idx) as isize))).pid = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((((((*(ipe_soc_priv)).num_pid) as u64)).wrapping_mul((4u64))), (3264 as u32), ((b"cam_ipe_component_bind\0".as_ptr()) as *const u8), (168 as i32)) } else { { { let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__5 = __kvmalloc_node_noprof((((((*(ipe_soc_priv)).num_pid) as u64)).wrapping_mul((4u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__5 = __kvmalloc_node_noprof((((((*(ipe_soc_priv)).num_pid) as u64)).wrapping_mul((4u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__5 } } }) } else { { { let mut _res__7: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__8: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__7 = _kvmalloc_array_node_noprof((((*(ipe_soc_priv)).num_pid) as u64), (4u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__7 = _kvmalloc_array_node_noprof((((*(ipe_soc_priv)).num_pid) as u64), (4u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__7 } } })) as *mut u32);
                    if (!(!(((*((((&raw mut (cam_ipe_hw_list))) as *mut cam_icp_hw_intf_data)).wrapping_offset((hw_idx) as isize))).pid).is_null())) {
                        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_ipe_component_bind\0".as_ptr()) as *const u8), (170 as i32), ((b"Failed at allocating memory for ipe hw list\0".as_ptr()) as *const u8));
 };
                        rc = ((12 as i32)).wrapping_neg();
                        break '__lbl_free_soc_resources;
                    }
                    ((*((((&raw mut (cam_ipe_hw_list))) as *mut cam_icp_hw_intf_data)).wrapping_offset((hw_idx) as isize))).hw_intf = ipe_dev_intf;
                    ((*((((&raw mut (cam_ipe_hw_list))) as *mut cam_icp_hw_intf_data)).wrapping_offset((hw_idx) as isize))).num_pid = (*(ipe_soc_priv)).num_pid;
                    {
                        i = (0 as i32);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as u32)) < ((*(ipe_soc_priv)).num_pid))) { break '__kf_loop_1; }
                            (*(((*((((&raw mut (cam_ipe_hw_list))) as *mut cam_icp_hw_intf_data)).wrapping_offset((hw_idx) as isize))).pid).wrapping_offset((i) as isize)) = (*((*(ipe_soc_priv)).pid).wrapping_offset((i) as isize));
                        }
                    }
                    {
                        __mutex_init((((&raw mut (*(ipe_dev)).hw_mutex)) as *mut mutex), ((b"&ipe_dev->hw_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                    }
                    {
                        spinlock_check((((&raw mut (*(ipe_dev)).hw_lock)) as *mut spinlock));
                        (*((((&raw mut (*(ipe_dev)).hw_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                    }
                    init_completion((((&raw mut (*(ipe_dev)).hw_complete)) as *mut completion));
                    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_ipe_component_bind\0".as_ptr()) as *const u8), (184 as i32), ((b"IPE:%d component bound successfully\0".as_ptr()) as *const u8), (*(ipe_dev_intf)).hw_idx);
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
                } // label: free_soc_resources
                cam_ipe_deinit_soc_resources((((&raw mut (*(ipe_dev)).soc_info)) as *mut cam_hw_soc_info));
            } // label: free_core_info
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(ipe_dev)).core_info) as *const core::ffi::c_void)); } } else { { kvfree((((*(ipe_dev)).core_info) as *const core::ffi::c_void)); } });
        } // label: free_dev
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((ipe_dev) as *const core::ffi::c_void)); } } else { { kvfree(((ipe_dev) as *const core::ffi::c_void)); } });
    } // label: free_dev_intf
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((ipe_dev_intf) as *const core::ffi::c_void)); } } else { { kvfree(((ipe_dev_intf) as *const core::ffi::c_void)); } });
    return rc;
    0 as i32
}

// source line 202
unsafe extern "C" fn cam_ipe_component_unbind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) {
    let mut ipe_dev: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut ipe_dev_intf: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    let mut core_info: *mut cam_ipe_device_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ipe_device_core_info);
    let mut pdev: *mut platform_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    let mut ipe_intf_data: *mut cam_icp_hw_intf_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_intf_data);
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_ipe_component_unbind\0".as_ptr()) as *const u8), (211 as i32), ((b"Unbinding component: %s\0".as_ptr()) as *const u8), (*(pdev)).name);
 };
}
 };
    ipe_intf_data = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut cam_icp_hw_intf_data);
    if (!(!(ipe_intf_data).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_ipe_component_unbind\0".as_ptr()) as *const u8), (214 as i32), ((b"Error No data in pdev\0".as_ptr()) as *const u8));
 };
        return;
    }
    ipe_dev_intf = (*(ipe_intf_data)).hw_intf;
    if (!(!(ipe_dev_intf).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_ipe_component_unbind\0".as_ptr()) as *const u8), (220 as i32), ((b"Error No IPE dev interface\0".as_ptr()) as *const u8));
 };
        return;
    }
    ipe_dev = (((*(ipe_dev_intf)).hw_priv) as *mut cam_hw_info);
    core_info = (((*(ipe_dev)).core_info) as *mut cam_ipe_device_core_info);
    cam_cpas_unregister_client((*(core_info)).cpas_handle);
    if !((*(ipe_intf_data)).pid).is_null() {
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(ipe_intf_data)).pid) as *const core::ffi::c_void)); } } else { { kvfree((((*(ipe_intf_data)).pid) as *const core::ffi::c_void)); } });
    }
    cam_ipe_deinit_soc_resources((((&raw mut (*(ipe_dev)).soc_info)) as *mut cam_hw_soc_info));
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(ipe_dev)).core_info) as *const core::ffi::c_void)); } } else { { kvfree((((*(ipe_dev)).core_info) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((ipe_dev) as *const core::ffi::c_void)); } } else { { kvfree(((ipe_dev) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((ipe_dev_intf) as *const core::ffi::c_void)); } } else { { kvfree(((ipe_dev_intf) as *const core::ffi::c_void)); } });
}

// source line 241
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ipe_probe(mut pdev: *mut platform_device) -> i32 {
    let mut rc: i32 = (0 as i32);
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_ipe_probe\0".as_ptr()) as *const u8), (245 as i32), ((b"Adding IPE component\0".as_ptr()) as *const u8));
 };
}
 };
    rc = component_add((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_ipe_component_ops))) as *const component_ops));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_ipe_probe\0".as_ptr()) as *const u8), (248 as i32), ((b"failed to add component rc: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 253
unsafe extern "C" fn cam_ipe_remove(mut pdev: *mut platform_device) {
    component_del((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_ipe_component_ops))) as *const component_ops));
}

// source line 282
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ipe_init_module() -> i32 {
    return __platform_driver_register((((&raw mut (cam_ipe_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"camera\0".as_ptr()) as *const u8));
}

// source line 287
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ipe_exit_module() {
    platform_driver_unregister((((&raw mut (cam_ipe_driver))) as *mut platform_driver));
}

