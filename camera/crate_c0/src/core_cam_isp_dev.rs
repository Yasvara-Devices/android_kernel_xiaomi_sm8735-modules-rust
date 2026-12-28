// ===========================================================================
// LAYER 1: Module Core Logic — cam_isp_dev
// Source: qcom/opensource/camera-kernel/drivers/cam_isp/cam_isp_dev.c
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
    pub static mut g_isp_dev: cam_isp_dev = unsafe { core::mem::zeroed() };
    pub static cam_isp_dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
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
__init[0].compatible[10] = 115u8;
__init[0].compatible[11] = 112u8;
__init } };
    pub static cam_isp_subdev_internal_ops: v4l2_subdev_internal_ops = unsafe { { let mut __init: v4l2_subdev_internal_ops = core::mem::zeroed();
__init.close = Some(cam_isp_subdev_close);
__init.open = Some(cam_isp_subdev_open);
__init } };
    pub static cam_isp_dev_component_ops: component_ops = unsafe { { let mut __init: component_ops = core::mem::zeroed();
__init.bind = Some(cam_isp_dev_component_bind);
__init.unbind = Some(cam_isp_dev_component_unbind);
__init } };
    #[unsafe(no_mangle)]
    pub static mut isp_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(cam_isp_dev_probe);
__init.remove = Some(cam_isp_dev_remove);
__init.driver.name = ((b"cam_isp\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.of_match_table = (((&raw const (cam_isp_dt_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init } };
}
use __globals::g_isp_dev;
use __globals::cam_isp_dt_match;
use __globals::cam_isp_subdev_internal_ops;
use __globals::cam_isp_dev_component_ops;
pub use __globals::isp_driver;

// source line 31
unsafe extern "C" fn cam_isp_dev_evt_inject_cb(mut inject_args: *mut core::ffi::c_void) -> i32 {
    let mut inject_params: *mut cam_common_inject_evt_param = ((inject_args) as *mut cam_common_inject_evt_param);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((g_isp_dev).max_context))) { break '__kf_loop_1; }
            if ((((*((g_isp_dev).ctx).wrapping_offset((i) as isize))).dev_hdl) == ((*(inject_params)).dev_hdl)) {
                cam_context_add_evt_inject((((((g_isp_dev).ctx).wrapping_offset((i) as isize))) as *mut cam_context), (((((&raw mut (*(inject_params)).evt_params)) as *mut cam_hw_inject_evt_param)) as *mut core::ffi::c_void));
                return (0 as i32);
            }
        }
    }
    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_dev_evt_inject_cb\0".as_ptr()) as *const u8), (44 as i32), ((b"No dev hdl found %d\0".as_ptr()) as *const u8), (*(inject_params)).dev_hdl);
 };
    return ((19 as i32)).wrapping_neg();
}

// source line 48
unsafe extern "C" fn cam_isp_dev_iommu_fault_handler(mut pf_smmu_info: *mut cam_smmu_pf_info) {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut node: *mut cam_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_node);
    let mut pf_args: cam_hw_dump_pf_args = { let mut __init: cam_hw_dump_pf_args = core::mem::zeroed();
__init.pf_smmu_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_pf_info);
__init };
    if (((!(!(pf_smmu_info).is_null()))) || ((!(!((*(pf_smmu_info)).token).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_dev_iommu_fault_handler\0".as_ptr()) as *const u8), (55 as i32), ((b"invalid token in page handler cb\0".as_ptr()) as *const u8));
 };
        return;
    }
    node = (((*(pf_smmu_info)).token) as *mut cam_node);
    (pf_args).pf_smmu_info = pf_smmu_info;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(node)).ctx_size))) { break '__kf_loop_1; }
            cam_context_dump_pf_info((((((((*(node)).ctx_list).wrapping_offset((i) as isize))) as *mut cam_context)) as *mut core::ffi::c_void), (((((&raw mut (pf_args))) as *mut cam_hw_dump_pf_args)) as *mut core::ffi::c_void));
            if ((pf_args).pf_context_info).ctx_found {
                break '__kf_loop_1;
            }
        }
    }
    if ((((i) as u32)) == ((*(node)).ctx_size)) {
        rc = cam_context_send_pf_evt((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context), (((&raw mut (pf_args))) as *mut cam_hw_dump_pf_args));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_dev_iommu_fault_handler\0".as_ptr()) as *const u8), (75 as i32), ((b"Failed to notify PF event to userspace rc: %d\0".as_ptr()) as *const u8), rc);
 };
        }
    }
}

// source line 79
unsafe extern "C" fn cam_isp_subdev_handle_message(mut sd: *mut v4l2_subdev, mut message_type: u32, mut data: *mut core::ffi::c_void) {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut node: *mut cam_node = ((v4l2_get_subdevdata(((sd) as *const v4l2_subdev))) as *mut cam_node);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_isp_subdev_handle_message\0".as_ptr()) as *const u8), (87 as i32), ((b"node name %s\0".as_ptr()) as *const u8), (((&raw mut (*(node)).name)) as *mut u8));
 };
}
 };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(node)).ctx_size))) { break '__kf_loop_1; }
            rc = cam_context_handle_message((((((*(node)).ctx_list).wrapping_offset((i) as isize))) as *mut cam_context), message_type, data);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_subdev_handle_message\0".as_ptr()) as *const u8), (91 as i32), ((b"Failed to handle message for %s\0".as_ptr()) as *const u8), (((&raw mut (*(node)).name)) as *mut u8));
 };
            }
        }
    }
}

// source line 95
unsafe extern "C" fn cam_isp_vmrm_callback_handler(mut cb_data: *mut core::ffi::c_void, mut msg: *mut core::ffi::c_void, mut size: u32) -> i32 {
    let mut isp_dev: *mut cam_isp_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_dev);
    let mut isp_msg: *mut cam_vmrm_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vmrm_msg);
    isp_dev = ((cb_data) as *mut cam_isp_dev);
    isp_msg = ((msg) as *mut cam_vmrm_msg);
    { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_isp_vmrm_callback_handler\0".as_ptr()) as *const u8), (105 as i32), ((b"isp dev type %d msg type %d\0".as_ptr()) as *const u8), (*(isp_dev)).isp_device_type, (*(isp_msg)).msg_type);
 };
    return (0 as i32);
}

// source line 117
unsafe extern "C" fn cam_isp_subdev_open(mut sd: *mut v4l2_subdev, mut fh: *mut v4l2_subdev_fh) -> i32 {
    cam_req_mgr_rwsem_read_op((((1 as i32)) as u32));
    mutex_lock((((&raw mut (g_isp_dev).isp_mutex)) as *mut mutex));
    { let __lp = ((&raw mut (g_isp_dev).open_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    mutex_unlock((((&raw mut (g_isp_dev).isp_mutex)) as *mut mutex));
    cam_req_mgr_rwsem_read_op((((2 as i32)) as u32));
    return (0 as i32);
}

// source line 131
unsafe extern "C" fn cam_isp_subdev_close_internal(mut sd: *mut v4l2_subdev, mut fh: *mut v4l2_subdev_fh) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut node: *mut cam_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_node);
    '__lbl_end: {
        rc = (0 as i32);
        node = ((v4l2_get_subdevdata(((sd) as *const v4l2_subdev))) as *mut cam_node);
        mutex_lock((((&raw mut (g_isp_dev).isp_mutex)) as *mut mutex));
        if (((g_isp_dev).open_cnt) <= ((0 as i32))) {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_isp_subdev_close_internal\0".as_ptr()) as *const u8), (139 as i32), ((b"ISP subdev is already closed\0".as_ptr()) as *const u8));
 };
}
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        { let __lp = ((&raw mut (g_isp_dev).open_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        if (!(!(node).is_null())) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_subdev_close_internal\0".as_ptr()) as *const u8), (146 as i32), ((b"Node ptr is NULL\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (((g_isp_dev).open_cnt) == ((0 as i32))) {
            cam_node_shutdown(node);
        }
    } // label: end
    mutex_unlock((((&raw mut (g_isp_dev).isp_mutex)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 159
unsafe extern "C" fn cam_isp_subdev_close(mut sd: *mut v4l2_subdev, mut fh: *mut v4l2_subdev_fh) -> i32 {
    let mut crm_active: bool = cam_req_mgr_is_open();
    if crm_active {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_isp_subdev_close\0".as_ptr()) as *const u8), (165 as i32), ((b"CRM is ACTIVE, close should be from CRM\0".as_ptr()) as *const u8));
 };
}
 };
        return (0 as i32);
    }
    return cam_isp_subdev_close_internal(sd, fh);
}

// source line 176
unsafe extern "C" fn cam_isp_dev_component_bind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut hw_mgr_intf: cam_hw_mgr_intf = core::mem::zeroed::<cam_hw_mgr_intf>();
    let mut node: *mut cam_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_node);
    let mut compat_str: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut driver_node: cam_driver_node = core::mem::zeroed::<cam_driver_node>();
    let mut iommu_hdl: i32 = 0 as i32;
    let mut ts_start: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts_end: timespec64 = core::mem::zeroed::<timespec64>();
    let mut microsec: i64 = 0 as i64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_err: {
        '__lbl_unregister: {
            '__lbl_free_mem: {
                compat_str = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
                pdev = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
                iommu_hdl = ((1 as i32)).wrapping_neg();
                microsec = (0 as i64);
                ktime_get_real_ts64((((&raw mut (ts_start))) as *mut timespec64));
                rc = of_property_read_string_index(((((*(pdev)).dev).of_node) as *const device_node), ((b"arch-compat\0".as_ptr()) as *const u8), (0 as i32), (((&raw mut (compat_str))) as *mut *const u8));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_dev_component_bind\0".as_ptr()) as *const u8), (194 as i32), ((b"Error: failed to read arch-compat\0".as_ptr()) as *const u8));
 };
                    break '__lbl_err;
                }
                ((g_isp_dev).sd).internal_ops = (((&raw const (cam_isp_subdev_internal_ops))) as *const v4l2_subdev_internal_ops);
                ((g_isp_dev).sd).close_seq_prior = (0 as u32);
                if !(strnstr(compat_str, ((b"ife\0".as_ptr()) as *const u8), strlen(compat_str))).is_null() {
                    rc = cam_subdev_probe((((&raw mut (g_isp_dev).sd)) as *mut cam_subdev), pdev, ((b"cam-isp\0".as_ptr()) as *mut u8), (((65538 as i32)) as u32));
                    (g_isp_dev).isp_device_type = (((65538 as i32)) as u32);
                    (g_isp_dev).max_context = (8 as i32);
                } else {
                    if !(strnstr(compat_str, ((b"mc_tfe\0".as_ptr()) as *const u8), strlen(compat_str))).is_null() {
                        rc = cam_subdev_probe((((&raw mut (g_isp_dev).sd)) as *mut cam_subdev), pdev, ((b"cam-isp\0".as_ptr()) as *mut u8), (((65555 as i32)) as u32));
                        (g_isp_dev).isp_device_type = (((65555 as i32)) as u32);
                        (g_isp_dev).max_context = (8 as i32);
                    } else {
                        if !(strnstr(compat_str, ((b"tfe\0".as_ptr()) as *const u8), strlen(compat_str))).is_null() {
                            rc = cam_subdev_probe((((&raw mut (g_isp_dev).sd)) as *mut cam_subdev), pdev, ((b"cam-isp\0".as_ptr()) as *mut u8), (((65552 as i32)) as u32));
                            ((g_isp_dev).sd).msg_cb = Some(cam_isp_subdev_handle_message);
                            (g_isp_dev).isp_device_type = (((65552 as i32)) as u32);
                            (g_isp_dev).max_context = (4 as i32);
                        } else {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_dev_component_bind\0".as_ptr()) as *const u8), (218 as i32), ((b"Invalid ISP hw type %s\0".as_ptr()) as *const u8), compat_str);
 };
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_err;
                        }
                    }
                }
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_dev_component_bind\0".as_ptr()) as *const u8), (224 as i32), ((b"ISP cam_subdev_probe failed!\0".as_ptr()) as *const u8));
 };
                    break '__lbl_err;
                }
                node = ((((g_isp_dev).sd).token) as *mut cam_node);
                memset((((((&raw mut (hw_mgr_intf))) as *mut cam_hw_mgr_intf)) as *mut core::ffi::c_void), (0 as i32), (168u64));
                (g_isp_dev).ctx = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((((((g_isp_dev).max_context) as u64)).wrapping_mul((512u64))), (3264 as u32), ((b"cam_isp_dev_component_bind\0".as_ptr()) as *const u8), (232 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((((((g_isp_dev).max_context) as u64)).wrapping_mul((512u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((((((g_isp_dev).max_context) as u64)).wrapping_mul((512u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } }) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kvmalloc_array_node_noprof((((g_isp_dev).max_context) as u64), (512u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kvmalloc_array_node_noprof((((g_isp_dev).max_context) as u64), (512u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } } })) as *mut cam_context);
                if (!(!((g_isp_dev).ctx).is_null())) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_dev_component_bind\0".as_ptr()) as *const u8), (235 as i32), ((b"Mem Allocation failed for ISP base context\0".as_ptr()) as *const u8));
 };
                    break '__lbl_unregister;
                }
                (g_isp_dev).ctx_isp = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((((((g_isp_dev).max_context) as u64)).wrapping_mul((44424u64))), (3264 as u32), ((b"cam_isp_dev_component_bind\0".as_ptr()) as *const u8), (241 as i32)) } else { { { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = __kvmalloc_node_noprof((((((g_isp_dev).max_context) as u64)).wrapping_mul((44424u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__3 = __kvmalloc_node_noprof((((((g_isp_dev).max_context) as u64)).wrapping_mul((44424u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__3 } } }) } else { { { let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__5 = _kvmalloc_array_node_noprof((((g_isp_dev).max_context) as u64), (44424u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__5 = _kvmalloc_array_node_noprof((((g_isp_dev).max_context) as u64), (44424u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__5 } } })) as *mut cam_isp_context);
                if (!(!((g_isp_dev).ctx_isp).is_null())) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_dev_component_bind\0".as_ptr()) as *const u8), (244 as i32), ((b"Mem Allocation failed for Isp private context\0".as_ptr()) as *const u8));
 };
                    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((g_isp_dev).ctx) as *const core::ffi::c_void)); } } else { { kvfree((((g_isp_dev).ctx) as *const core::ffi::c_void)); } });
                    (g_isp_dev).ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
                    break '__lbl_unregister;
                }
                rc = cam_isp_hw_mgr_init(compat_str, (((&raw mut (hw_mgr_intf))) as *mut cam_hw_mgr_intf), (((&raw mut (iommu_hdl))) as *mut i32), (g_isp_dev).isp_device_type);
                if ((rc) != ((0 as i32))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_dev_component_bind\0".as_ptr()) as *const u8), (253 as i32), ((b"Can not initialized ISP HW manager!\0".as_ptr()) as *const u8));
 };
                    break '__lbl_free_mem;
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((g_isp_dev).max_context))) { break '__kf_loop_1; }
                        rc = cam_isp_context_init((((((g_isp_dev).ctx_isp).wrapping_offset((i) as isize))) as *mut cam_isp_context), (((((g_isp_dev).ctx).wrapping_offset((i) as isize))) as *mut cam_context), (((&raw mut (*(node)).crm_node_intf)) as *mut cam_req_mgr_kmd_ops), (((&raw mut (*(node)).hw_mgr_intf)) as *mut cam_hw_mgr_intf), ((i) as u32), (g_isp_dev).isp_device_type, iommu_hdl);
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_dev_component_bind\0".as_ptr()) as *const u8), (265 as i32), ((b"ISP context init failed!\0".as_ptr()) as *const u8));
 };
                            break '__lbl_free_mem;
                        }
                    }
                }
                cam_common_register_evt_inject_cb(Some(cam_isp_dev_evt_inject_cb), (0 as u32));
                rc = cam_node_init(node, (((&raw mut (hw_mgr_intf))) as *mut cam_hw_mgr_intf), (g_isp_dev).ctx, (((g_isp_dev).max_context) as u32), ((b"cam-isp\0".as_ptr()) as *mut u8));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_dev_component_bind\0".as_ptr()) as *const u8), (277 as i32), ((b"ISP node init failed!\0".as_ptr()) as *const u8));
 };
                    break '__lbl_free_mem;
                }
                (*(node)).sd_handler = Some(cam_isp_subdev_close_internal);
                cam_smmu_set_client_page_fault_handler(iommu_hdl, Some(cam_isp_dev_iommu_fault_handler), ((node) as *mut core::ffi::c_void));
                {
                    __mutex_init((((&raw mut (g_isp_dev).isp_mutex)) as *mut mutex), ((b"&g_isp_dev.isp_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                }
                (driver_node).driver_id = (((40960 as i32)) as u32);
                scnprintf((((&raw mut (driver_node).driver_name)) as *mut u8), (64u64), ((b"%s\0".as_ptr()) as *const u8), (*(pdev)).name);
                (driver_node).driver_msg_callback = Some(cam_isp_vmrm_callback_handler);
                (driver_node).driver_msg_callback_data = (((((&raw mut (g_isp_dev))) as *mut cam_isp_dev)) as *mut core::ffi::c_void);
                rc = cam_vmrm_populate_driver_node_info((((&raw mut (driver_node))) as *mut cam_driver_node));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (37 as i32), (1 as i32), ((b"cam_isp_dev_component_bind\0".as_ptr()) as *const u8), (295 as i32), ((b" isp driver node populate failed: %d\0".as_ptr()) as *const u8), rc);
 };
                    break '__lbl_free_mem;
                }
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_isp_dev_component_bind\0".as_ptr()) as *const u8), (299 as i32), ((b"Component bound successfully\0".as_ptr()) as *const u8));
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
                return (0 as i32);
            } // label: free_mem
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((g_isp_dev).ctx) as *const core::ffi::c_void)); } } else { { kvfree((((g_isp_dev).ctx) as *const core::ffi::c_void)); } });
            (g_isp_dev).ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((g_isp_dev).ctx_isp) as *const core::ffi::c_void)); } } else { { kvfree((((g_isp_dev).ctx_isp) as *const core::ffi::c_void)); } });
            (g_isp_dev).ctx_isp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_context);
        } // label: unregister
        rc = cam_subdev_remove((((&raw mut (g_isp_dev).sd)) as *mut cam_subdev));
    } // label: err
    return rc;
    0 as i32
}

// source line 318
unsafe extern "C" fn cam_isp_dev_component_unbind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut compat_str: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut pdev: *mut platform_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    rc = of_property_read_string_index(((((*(pdev)).dev).of_node) as *const device_node), ((b"arch-compat\0".as_ptr()) as *const u8), (0 as i32), (((&raw mut (compat_str))) as *mut *const u8));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_dev_component_unbind\0".as_ptr()) as *const u8), (328 as i32), ((b"Failed at reading arch-compat\0".as_ptr()) as *const u8));
 };
        return;
    }
    cam_isp_hw_mgr_deinit(compat_str);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((g_isp_dev).max_context))) { break '__kf_loop_1; }
            rc = cam_isp_context_deinit((((((g_isp_dev).ctx_isp).wrapping_offset((i) as isize))) as *mut cam_isp_context));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_dev_component_unbind\0".as_ptr()) as *const u8), (337 as i32), ((b"ISP context %d deinit failed\0".as_ptr()) as *const u8), i);
 };
            }
        }
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((g_isp_dev).ctx) as *const core::ffi::c_void)); } } else { { kvfree((((g_isp_dev).ctx) as *const core::ffi::c_void)); } });
    (g_isp_dev).ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((g_isp_dev).ctx_isp) as *const core::ffi::c_void)); } } else { { kvfree((((g_isp_dev).ctx_isp) as *const core::ffi::c_void)); } });
    (g_isp_dev).ctx_isp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_context);
    rc = cam_subdev_remove((((&raw mut (g_isp_dev).sd)) as *mut cam_subdev));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_dev_component_unbind\0".as_ptr()) as *const u8), (347 as i32), ((b"Unregister failed rc: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    memset((((((&raw mut (g_isp_dev))) as *mut cam_isp_dev)) as *mut core::ffi::c_void), (0 as i32), (528u64));
}

// source line 357
unsafe extern "C" fn cam_isp_dev_remove(mut pdev: *mut platform_device) {
    component_del((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_isp_dev_component_ops))) as *const component_ops));
}

// source line 362
unsafe extern "C" fn cam_isp_dev_probe(mut pdev: *mut platform_device) -> i32 {
    let mut rc: i32 = (0 as i32);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_isp_dev_probe\0".as_ptr()) as *const u8), (366 as i32), ((b"Adding ISP dev component\0".as_ptr()) as *const u8));
 };
}
 };
    rc = component_add((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_isp_dev_component_ops))) as *const component_ops));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_dev_probe\0".as_ptr()) as *const u8), (369 as i32), ((b"failed to add component rc: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 385
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_isp_dev_init_module() -> i32 {
    return __platform_driver_register((((&raw mut (isp_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"camera\0".as_ptr()) as *const u8));
}

// source line 390
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_isp_dev_exit_module() {
    platform_driver_unregister((((&raw mut (isp_driver))) as *mut platform_driver));
}

