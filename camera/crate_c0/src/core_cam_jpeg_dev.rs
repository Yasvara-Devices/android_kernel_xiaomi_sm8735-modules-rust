// ===========================================================================
// LAYER 1: Module Core Logic — cam_jpeg_dev
// Source: qcom/opensource/camera-kernel/drivers/cam_jpeg/cam_jpeg_dev.c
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
    pub static mut g_jpeg_dev: cam_jpeg_dev = unsafe { core::mem::zeroed() };
    pub static cam_jpeg_dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 99u8;
__init[0].compatible[6] = 97u8;
__init[0].compatible[7] = 109u8;
__init[0].compatible[8] = 45u8;
__init[0].compatible[9] = 106u8;
__init[0].compatible[10] = 112u8;
__init[0].compatible[11] = 101u8;
__init[0].compatible[12] = 103u8;
__init } };
    pub static cam_jpeg_subdev_internal_ops: v4l2_subdev_internal_ops = unsafe { { let mut __init: v4l2_subdev_internal_ops = core::mem::zeroed();
__init.close = Some(cam_jpeg_subdev_close);
__init.open = Some(cam_jpeg_subdev_open);
__init } };
    pub static cam_jpeg_dev_component_ops: component_ops = unsafe { { let mut __init: component_ops = core::mem::zeroed();
__init.bind = Some(cam_jpeg_dev_component_bind);
__init.unbind = Some(cam_jpeg_dev_component_unbind);
__init } };
    #[unsafe(no_mangle)]
    pub static mut jpeg_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(cam_jpeg_dev_probe);
__init.remove = Some(cam_jpeg_dev_remove);
__init.driver.name = ((b"cam_jpeg\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.of_match_table = (((&raw const (cam_jpeg_dt_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init } };
}
use __globals::g_jpeg_dev;
use __globals::cam_jpeg_dt_match;
use __globals::cam_jpeg_subdev_internal_ops;
use __globals::cam_jpeg_dev_component_ops;
pub use __globals::jpeg_driver;

// source line 28
unsafe extern "C" fn cam_jpeg_dev_evt_inject_cb(mut inject_args: *mut core::ffi::c_void) -> i32 {
    let mut inject_params: *mut cam_common_inject_evt_param = ((inject_args) as *mut cam_common_inject_evt_param);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((64 as i32)))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (g_jpeg_dev).ctx)) as *mut cam_context)).wrapping_offset((i) as isize))).dev_hdl) == ((*(inject_params)).dev_hdl)) {
                cam_context_add_evt_inject((((((((&raw mut (g_jpeg_dev).ctx)) as *mut cam_context)).wrapping_offset((i) as isize))) as *mut cam_context), (((((&raw mut (*(inject_params)).evt_params)) as *mut cam_hw_inject_evt_param)) as *mut core::ffi::c_void));
                return (0 as i32);
            }
        }
    }
    { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dev_evt_inject_cb\0".as_ptr()) as *const u8), (41 as i32), ((b"No dev hdl found %d\0".as_ptr()) as *const u8), (*(inject_params)).dev_hdl);
 };
    return ((22 as i32)).wrapping_neg();
}

// source line 45
unsafe extern "C" fn cam_jpeg_dev_iommu_fault_handler(mut pf_smmu_info: *mut cam_smmu_pf_info) {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut node: *mut cam_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_node);
    let mut pf_args: cam_hw_dump_pf_args = { let mut __init: cam_hw_dump_pf_args = core::mem::zeroed();
__init.pf_smmu_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_pf_info);
__init };
    if (((!(!(pf_smmu_info).is_null()))) || ((!(!((*(pf_smmu_info)).token).is_null())))) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dev_iommu_fault_handler\0".as_ptr()) as *const u8), (53 as i32), ((b"invalid token in page handler cb\0".as_ptr()) as *const u8));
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
            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dev_iommu_fault_handler\0".as_ptr()) as *const u8), (73 as i32), ((b"Failed to notify PF event to userspace rc: %d\0".as_ptr()) as *const u8), rc);
 };
        }
    }
}

// source line 77
unsafe extern "C" fn cam_jpeg_dev_mini_dump_cb(mut r#priv: *mut core::ffi::c_void, mut args: *mut core::ffi::c_void) {
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    if (((!(!(r#priv).is_null()))) || ((!(!(args).is_null())))) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dev_mini_dump_cb\0".as_ptr()) as *const u8), (82 as i32), ((b"Invalid param priv %pK %pK args\0".as_ptr()) as *const u8), r#priv, args);
 };
        return;
    }
    ctx = ((r#priv) as *mut cam_context);
    cam_context_mini_dump_from_hw(ctx, args);
}

// source line 97
unsafe extern "C" fn cam_jpeg_subdev_open(mut sd: *mut v4l2_subdev, mut fh: *mut v4l2_subdev_fh) -> i32 {
    cam_req_mgr_rwsem_read_op((((1 as i32)) as u32));
    mutex_lock((((&raw mut (g_jpeg_dev).jpeg_mutex)) as *mut mutex));
    { let __lp = ((&raw mut (g_jpeg_dev).open_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    mutex_unlock((((&raw mut (g_jpeg_dev).jpeg_mutex)) as *mut mutex));
    cam_req_mgr_rwsem_read_op((((2 as i32)) as u32));
    return (0 as i32);
}

// source line 110
unsafe extern "C" fn cam_jpeg_subdev_close_internal(mut sd: *mut v4l2_subdev, mut fh: *mut v4l2_subdev_fh) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut node: *mut cam_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_node);
    '__lbl_end: {
        rc = (0 as i32);
        node = ((v4l2_get_subdevdata(((sd) as *const v4l2_subdev))) as *mut cam_node);
        mutex_lock((((&raw mut (g_jpeg_dev).jpeg_mutex)) as *mut mutex));
        if (((g_jpeg_dev).open_cnt) <= ((0 as i32))) {
            { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_subdev_close_internal\0".as_ptr()) as *const u8), (118 as i32), ((b"JPEG subdev is already closed\0".as_ptr()) as *const u8));
 };
}
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        { let __lp = ((&raw mut (g_jpeg_dev).open_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        if (!(!(node).is_null())) {
            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_subdev_close_internal\0".as_ptr()) as *const u8), (126 as i32), ((b"Node ptr is NULL\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (((g_jpeg_dev).open_cnt) == ((0 as i32))) {
            cam_node_shutdown(node);
        }
    } // label: end
    mutex_unlock((((&raw mut (g_jpeg_dev).jpeg_mutex)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 139
unsafe extern "C" fn cam_jpeg_subdev_close(mut sd: *mut v4l2_subdev, mut fh: *mut v4l2_subdev_fh) -> i32 {
    let mut crm_active: bool = cam_req_mgr_is_open();
    if crm_active {
        { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_subdev_close\0".as_ptr()) as *const u8), (145 as i32), ((b"CRM is ACTIVE, close should be from CRM\0".as_ptr()) as *const u8));
 };
}
 };
        return (0 as i32);
    }
    return cam_jpeg_subdev_close_internal(sd, fh);
}

// source line 156
unsafe extern "C" fn cam_jpeg_dev_component_bind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut hw_mgr_intf: cam_hw_mgr_intf = core::mem::zeroed::<cam_hw_mgr_intf>();
    let mut node: *mut cam_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_node);
    let mut iommu_hdl: i32 = 0 as i32;
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut ts_start: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts_end: timespec64 = core::mem::zeroed::<timespec64>();
    let mut microsec: i64 = 0 as i64;
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_err: {
        '__lbl_unregister: {
            '__lbl_ctx_init_fail: {
                iommu_hdl = ((1 as i32)).wrapping_neg();
                pdev = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
                microsec = (0 as i64);
                ktime_get_real_ts64((((&raw mut (ts_start))) as *mut timespec64));
                ((g_jpeg_dev).sd).internal_ops = (((&raw const (cam_jpeg_subdev_internal_ops))) as *const v4l2_subdev_internal_ops);
                ((g_jpeg_dev).sd).close_seq_prior = (((1 as i32)) as u32);
                rc = cam_subdev_probe((((&raw mut (g_jpeg_dev).sd)) as *mut cam_subdev), pdev, ((b"cam-jpeg\0".as_ptr()) as *mut u8), (((65541 as i32)) as u32));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dev_component_bind\0".as_ptr()) as *const u8), (174 as i32), ((b"JPEG cam_subdev_probe failed %d\0".as_ptr()) as *const u8), rc);
 };
                    break '__lbl_err;
                }
                node = ((((g_jpeg_dev).sd).token) as *mut cam_node);
                rc = cam_jpeg_hw_mgr_init(((*(pdev)).dev).of_node, (((((&raw mut (hw_mgr_intf))) as *mut cam_hw_mgr_intf)) as *mut u64), (((&raw mut (iommu_hdl))) as *mut i32), Some(cam_jpeg_dev_mini_dump_cb));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dev_component_bind\0".as_ptr()) as *const u8), (183 as i32), ((b"Can not initialize JPEG HWmanager %d\0".as_ptr()) as *const u8), rc);
 };
                    break '__lbl_unregister;
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((64 as i32)))) { break '__kf_loop_1; }
                        rc = cam_jpeg_context_init((((((((&raw mut (g_jpeg_dev).ctx_jpeg)) as *mut cam_jpeg_context)).wrapping_offset((i) as isize))) as *mut cam_jpeg_context), (((((((&raw mut (g_jpeg_dev).ctx)) as *mut cam_context)).wrapping_offset((i) as isize))) as *mut cam_context), (((&raw mut (*(node)).hw_mgr_intf)) as *mut cam_hw_mgr_intf), ((i) as u32), iommu_hdl);
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dev_component_bind\0".as_ptr()) as *const u8), (194 as i32), ((b"JPEG context init failed %d %d\0".as_ptr()) as *const u8), i, rc);
 };
                            break '__lbl_ctx_init_fail;
                        }
                    }
                }
                cam_common_register_evt_inject_cb(Some(cam_jpeg_dev_evt_inject_cb), (((2 as i32)) as u32));
                rc = cam_node_init(node, (((&raw mut (hw_mgr_intf))) as *mut cam_hw_mgr_intf), (((&raw mut (g_jpeg_dev).ctx)) as *mut cam_context), (((64 as i32)) as u32), ((b"cam-jpeg\0".as_ptr()) as *mut u8));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dev_component_bind\0".as_ptr()) as *const u8), (205 as i32), ((b"JPEG node init failed %d\0".as_ptr()) as *const u8), rc);
 };
                    break '__lbl_ctx_init_fail;
                }
                (*(node)).sd_handler = Some(cam_jpeg_subdev_close_internal);
                cam_smmu_set_client_page_fault_handler(iommu_hdl, Some(cam_jpeg_dev_iommu_fault_handler), ((node) as *mut core::ffi::c_void));
                {
                    __mutex_init((((&raw mut (g_jpeg_dev).jpeg_mutex)) as *mut mutex), ((b"&g_jpeg_dev.jpeg_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                }
                { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_dev_component_bind\0".as_ptr()) as *const u8), (215 as i32), ((b"Component bound successfully\0".as_ptr()) as *const u8));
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
            } // label: ctx_init_fail
            {
                { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __nv };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                    if !(((i) >= ((0 as i32)))) { break '__kf_loop_2; }
                    if (cam_jpeg_context_deinit((((((((&raw mut (g_jpeg_dev).ctx_jpeg)) as *mut cam_jpeg_context)).wrapping_offset((i) as isize))) as *mut cam_jpeg_context))) != 0 {
                        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dev_component_bind\0".as_ptr()) as *const u8), (225 as i32), ((b"deinit fail %d %d\0".as_ptr()) as *const u8), i, rc);
 };
                    }
                }
            }
        } // label: unregister
        if (cam_subdev_remove((((&raw mut (g_jpeg_dev).sd)) as *mut cam_subdev))) != 0 {
            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dev_component_bind\0".as_ptr()) as *const u8), (228 as i32), ((b"remove fail %d\0".as_ptr()) as *const u8), rc);
 };
        }
    } // label: err
    return rc;
    0 as i32
}

// source line 233
unsafe extern "C" fn cam_jpeg_dev_component_unbind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            rc = cam_jpeg_context_deinit((((((((&raw mut (g_jpeg_dev).ctx_jpeg)) as *mut cam_jpeg_context)).wrapping_offset((i) as isize))) as *mut cam_jpeg_context));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dev_component_unbind\0".as_ptr()) as *const u8), (243 as i32), ((b"JPEG context %d deinit failed %d\0".as_ptr()) as *const u8), i, rc);
 };
            }
        }
    }
    rc = cam_subdev_remove((((&raw mut (g_jpeg_dev).sd)) as *mut cam_subdev));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dev_component_unbind\0".as_ptr()) as *const u8), (248 as i32), ((b"Unregister failed %d\0".as_ptr()) as *const u8), rc);
 };
    }
}

// source line 256
unsafe extern "C" fn cam_jpeg_dev_remove(mut pdev: *mut platform_device) {
    component_del((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_jpeg_dev_component_ops))) as *const component_ops));
}

// source line 261
unsafe extern "C" fn cam_jpeg_dev_probe(mut pdev: *mut platform_device) -> i32 {
    let mut rc: i32 = (0 as i32);
    { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_dev_probe\0".as_ptr()) as *const u8), (265 as i32), ((b"Adding JPEG component\0".as_ptr()) as *const u8));
 };
}
 };
    rc = component_add((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_jpeg_dev_component_ops))) as *const component_ops));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dev_probe\0".as_ptr()) as *const u8), (268 as i32), ((b"failed to add component rc: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 285
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_jpeg_dev_init_module() -> i32 {
    return __platform_driver_register((((&raw mut (jpeg_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"camera\0".as_ptr()) as *const u8));
}

// source line 290
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_jpeg_dev_exit_module() {
    platform_driver_unregister((((&raw mut (jpeg_driver))) as *mut platform_driver));
}

