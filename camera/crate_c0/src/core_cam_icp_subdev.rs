// ===========================================================================
// LAYER 1: Module Core Logic — cam_icp_subdev
// Source: qcom/opensource/camera-kernel/drivers/cam_icp/cam_icp_subdev.c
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
    pub static mut g_dev_lock: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static mut g_icp_dev: [*mut cam_icp_subdev; 2] = [(core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_subdev); 2];
    pub static mut cam_icp_subdev_name_arr: [[u8; 32]; 2] = unsafe { { let mut __init: [[u8; 32]; 2] = core::mem::zeroed();
__init[0][0] = 99u8;
__init[0][1] = 97u8;
__init[0][2] = 109u8;
__init[0][3] = 45u8;
__init[0][4] = 105u8;
__init[0][5] = 99u8;
__init[0][6] = 112u8;
__init[0][7] = 48u8;
__init[1][0] = 99u8;
__init[1][1] = 97u8;
__init[1][2] = 109u8;
__init[1][3] = 45u8;
__init[1][4] = 105u8;
__init[1][5] = 99u8;
__init[1][6] = 112u8;
__init[1][7] = 49u8;
__init } };
    pub static cam_icp_dt_match: [of_device_id; 4] = unsafe { { let mut __init: [of_device_id; 4] = core::mem::zeroed();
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
__init[1].compatible[12] = 48u8;
__init[2].compatible[0] = 113u8;
__init[2].compatible[1] = 99u8;
__init[2].compatible[2] = 111u8;
__init[2].compatible[3] = 109u8;
__init[2].compatible[4] = 44u8;
__init[2].compatible[5] = 99u8;
__init[2].compatible[6] = 97u8;
__init[2].compatible[7] = 109u8;
__init[2].compatible[8] = 45u8;
__init[2].compatible[9] = 105u8;
__init[2].compatible[10] = 99u8;
__init[2].compatible[11] = 112u8;
__init[2].compatible[12] = 49u8;
__init } };
    #[unsafe(no_mangle)]
    pub static cam_icp_subdev_internal_ops: v4l2_subdev_internal_ops = unsafe { { let mut __init: v4l2_subdev_internal_ops = core::mem::zeroed();
__init.open = Some(cam_icp_subdev_open);
__init.close = Some(cam_icp_subdev_close);
__init } };
    pub static cam_icp_component_ops: component_ops = unsafe { { let mut __init: component_ops = core::mem::zeroed();
__init.bind = Some(cam_icp_component_bind);
__init.unbind = Some(cam_icp_component_unbind);
__init } };
    #[unsafe(no_mangle)]
    pub static mut cam_icp_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(cam_icp_probe);
__init.remove = Some(cam_icp_remove);
__init.driver.name = ((b"cam_icp\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.of_match_table = (((&raw const (cam_icp_dt_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init } };
}
use __globals::g_dev_lock;
use __globals::g_icp_dev;
use __globals::cam_icp_subdev_name_arr;
use __globals::cam_icp_dt_match;
pub use __globals::cam_icp_subdev_internal_ops;
use __globals::cam_icp_component_ops;
pub use __globals::cam_icp_driver;

// source line 68
unsafe extern "C" fn cam_icp_dev_evt_inject_cb(mut inject_args: *mut core::ffi::c_void) -> i32 {
    let mut inject_params: *mut cam_common_inject_evt_param = ((inject_args) as *mut cam_common_inject_evt_param);
    let mut icp_dev: *mut cam_icp_subdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_subdev);
    let mut i: i32 = 0 as i32;
    icp_dev = (*((((&raw mut (g_icp_dev))) as *mut *mut cam_icp_subdev)).wrapping_offset(((0 as i32)) as isize));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((54 as i32)))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (*(icp_dev)).ctx)) as *mut cam_context)).wrapping_offset((i) as isize))).dev_hdl) == ((*(inject_params)).dev_hdl)) {
                cam_context_add_evt_inject((((((((&raw mut (*(icp_dev)).ctx)) as *mut cam_context)).wrapping_offset((i) as isize))) as *mut cam_context), (((((&raw mut (*(inject_params)).evt_params)) as *mut cam_hw_inject_evt_param)) as *mut core::ffi::c_void));
                return (0 as i32);
            }
        }
    }
    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_dev_evt_inject_cb\0".as_ptr()) as *const u8), (85 as i32), ((b"No dev hdl found %d\0".as_ptr()) as *const u8), (*(inject_params)).dev_hdl);
 };
    return ((19 as i32)).wrapping_neg();
}

// source line 89
unsafe extern "C" fn cam_icp_dev_iommu_fault_handler(mut pf_smmu_info: *mut cam_smmu_pf_info) {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut node: *mut cam_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_node);
    let mut pf_args: cam_hw_dump_pf_args = { let mut __init: cam_hw_dump_pf_args = core::mem::zeroed();
__init.pf_smmu_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_pf_info);
__init };
    if (((!(!(pf_smmu_info).is_null()))) || ((!(!((*(pf_smmu_info)).token).is_null())))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_dev_iommu_fault_handler\0".as_ptr()) as *const u8), (96 as i32), ((b"invalid token in page handler cb\0".as_ptr()) as *const u8));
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
            { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_dev_iommu_fault_handler\0".as_ptr()) as *const u8), (105 as i32), ((b"Node name %s ctx_idx %d\0".as_ptr()) as *const u8), (((&raw mut (*(node)).name)) as *mut u8), i);
 };
}
 };
            (pf_args).check_pid = ((1 as i32)) != 0;
            cam_context_dump_pf_info((((((((*(node)).ctx_list).wrapping_offset((i) as isize))) as *mut cam_context)) as *mut core::ffi::c_void), (((((&raw mut (pf_args))) as *mut cam_hw_dump_pf_args)) as *mut core::ffi::c_void));
            if (((pf_args).pf_pid_found_status) == ((0 as u32))) {
                continue '__kf_loop_1;
            } else {
                if (((pf_args).pf_pid_found_status) == ((((1 as i32)) as u32))) {
                    { cam_print_log((3 as i32), (8 as i32), (3 as i32), ((b"cam_icp_dev_iommu_fault_handler\0".as_ptr()) as *const u8), (112 as i32), ((b"pid %d was not found for %s\0".as_ptr()) as *const u8), (*((pf_args).pf_smmu_info)).pid, (((&raw mut (*(node)).name)) as *mut u8));
 };
                    return;
                } else {
                    break '__kf_loop_1;
                }
            }
        }
    }
    if ((((i) as u32)) == ((*(node)).ctx_size)) {
        { cam_print_log((3 as i32), (8 as i32), (3 as i32), ((b"cam_icp_dev_iommu_fault_handler\0".as_ptr()) as *const u8), (120 as i32), ((b"All contexts are inactive. PID %d was not found for %s\0".as_ptr()) as *const u8), (*((pf_args).pf_smmu_info)).pid, (((&raw mut (*(node)).name)) as *mut u8));
 };
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(node)).ctx_size))) { break '__kf_loop_2; }
            (pf_args).check_pid = ((0 as i32)) != 0;
            cam_context_dump_pf_info((((((((*(node)).ctx_list).wrapping_offset((i) as isize))) as *mut cam_context)) as *mut core::ffi::c_void), (((((&raw mut (pf_args))) as *mut cam_hw_dump_pf_args)) as *mut core::ffi::c_void));
            if ((pf_args).pf_context_info).ctx_found {
                break '__kf_loop_2;
            }
        }
    }
    if ((((i) as u32)) == ((*(node)).ctx_size)) {
        rc = cam_context_send_pf_evt((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context), (((&raw mut (pf_args))) as *mut cam_hw_dump_pf_args));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_dev_iommu_fault_handler\0".as_ptr()) as *const u8), (137 as i32), ((b"Failed to notify PF event to userspace rc: %d\0".as_ptr()) as *const u8), rc);
 };
        }
    }
}

// source line 141
unsafe extern "C" fn cam_icp_dev_mini_dump_cb(mut r#priv: *mut core::ffi::c_void, mut args: *mut core::ffi::c_void) {
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    if (((!(!(r#priv).is_null()))) || ((!(!(args).is_null())))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_dev_mini_dump_cb\0".as_ptr()) as *const u8), (146 as i32), ((b"Invalid params: priv: %pK args %pK\0".as_ptr()) as *const u8), r#priv, args);
 };
        return;
    }
    ctx = ((r#priv) as *mut cam_context);
    cam_context_mini_dump_from_hw(ctx, args);
}

// source line 154
unsafe extern "C" fn cam_icp_subdev_open(mut sd: *mut v4l2_subdev, mut fh: *mut v4l2_subdev_fh) -> i32 {
    let mut hw_mgr_intf: *mut cam_hw_mgr_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_mgr_intf);
    let mut node: *mut cam_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_node);
    let mut icp_dev: *mut cam_icp_subdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_subdev);
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        hw_mgr_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_mgr_intf);
        node = ((v4l2_get_subdevdata(((sd) as *const v4l2_subdev))) as *mut cam_node);
        icp_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_subdev);
        rc = (0 as i32);
        if (!(!(node).is_null())) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_subdev_open\0".as_ptr()) as *const u8), (163 as i32), ((b"Invalid params: Node is NULL\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        cam_req_mgr_rwsem_read_op((((1 as i32)) as u32));
        { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_subdev_open\0".as_ptr()) as *const u8), (169 as i32), ((b"Enter device open for %s[%u]\0".as_ptr()) as *const u8), (((&raw mut (*(sd)).name)) as *mut u8), (*(node)).device_idx);
 };
}
 };
        if ({ (((((*(node)).device_idx) >= ((((2 as i32)) as u32)))) as i32) }) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_subdev_open\0".as_ptr()) as *const u8), (173 as i32), ((b"Invalid device idx: %u for device: %s\0".as_ptr()) as *const u8), (*(node)).device_idx, (((&raw mut (*(sd)).name)) as *mut u8));
 };
            cam_req_mgr_rwsem_read_op((((2 as i32)) as u32));
            return ((19 as i32)).wrapping_neg();
        }
        icp_dev = (*((((&raw mut (g_icp_dev))) as *mut *mut cam_icp_subdev)).wrapping_offset(((*(node)).device_idx) as isize));
        mutex_lock((((&raw mut (*(icp_dev)).icp_lock)) as *mut mutex));
        if (((*(icp_dev)).open_cnt) >= ((1 as i32))) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_subdev_open\0".as_ptr()) as *const u8), (182 as i32), ((b"device[%s] is already opened, open count: %u\0".as_ptr()) as *const u8), (((&raw mut (*(sd)).name)) as *mut u8), (*(icp_dev)).open_cnt);
 };
            rc = ((114 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        hw_mgr_intf = (((&raw mut (*(node)).hw_mgr_intf)) as *mut cam_hw_mgr_intf);
        rc = (((*(hw_mgr_intf)).hw_open).unwrap_unchecked())((*(hw_mgr_intf)).hw_mgr_priv, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_subdev_open\0".as_ptr()) as *const u8), (190 as i32), ((b"FW download failed for device [%s]\0".as_ptr()) as *const u8), (((&raw mut (*(sd)).name)) as *mut u8));
 };
            break '__lbl_end;
        }
        { let __lp = ((&raw mut (*(icp_dev)).open_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } // label: end
    mutex_unlock((((&raw mut (*(icp_dev)).icp_lock)) as *mut mutex));
    cam_req_mgr_rwsem_read_op((((2 as i32)) as u32));
    return rc;
    0 as i32
}

// source line 202
unsafe extern "C" fn cam_icp_subdev_close_internal(mut sd: *mut v4l2_subdev, mut fh: *mut v4l2_subdev_fh) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut hw_mgr_intf: *mut cam_hw_mgr_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_mgr_intf);
    let mut node: *mut cam_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_node);
    let mut icp_dev: *mut cam_icp_subdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_subdev);
    '__lbl_end: {
        rc = (0 as i32);
        hw_mgr_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_mgr_intf);
        node = ((v4l2_get_subdevdata(((sd) as *const v4l2_subdev))) as *mut cam_node);
        icp_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_subdev);
        if (!(!(node).is_null())) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_subdev_close_internal\0".as_ptr()) as *const u8), (212 as i32), ((b"device[%s] Invalid params: node is NULL\0".as_ptr()) as *const u8), (((&raw mut (*(sd)).name)) as *mut u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if ({ (((((*(node)).device_idx) >= ((((2 as i32)) as u32)))) as i32) }) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_subdev_close_internal\0".as_ptr()) as *const u8), (219 as i32), ((b"Invalid device idx: %u for device: %s\0".as_ptr()) as *const u8), (*(node)).device_idx, (((&raw mut (*(node)).name)) as *mut u8));
 };
            return ((19 as i32)).wrapping_neg();
        }
        icp_dev = (*((((&raw mut (g_icp_dev))) as *mut *mut cam_icp_subdev)).wrapping_offset(((*(node)).device_idx) as isize));
        mutex_lock((((&raw mut (*(icp_dev)).icp_lock)) as *mut mutex));
        if (((*(icp_dev)).open_cnt) <= ((0 as i32))) {
            { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_subdev_close_internal\0".as_ptr()) as *const u8), (227 as i32), ((b"device[%s] is already closed\0".as_ptr()) as *const u8), (((&raw mut (*(sd)).name)) as *mut u8));
 };
}
 };
            break '__lbl_end;
        }
        { let __lp = ((&raw mut (*(icp_dev)).open_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        hw_mgr_intf = (((&raw mut (*(node)).hw_mgr_intf)) as *mut cam_hw_mgr_intf);
        if (!(!(hw_mgr_intf).is_null())) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_subdev_close_internal\0".as_ptr()) as *const u8), (236 as i32), ((b"device[%s] hw_mgr_intf is not initialized\0".as_ptr()) as *const u8), (((&raw mut (*(sd)).name)) as *mut u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        rc = cam_node_shutdown(node);
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_subdev_close_internal\0".as_ptr()) as *const u8), (244 as i32), ((b"device[%s] HW close failed\0".as_ptr()) as *const u8), (((&raw mut (*(sd)).name)) as *mut u8));
 };
            break '__lbl_end;
        }
    } // label: end
    mutex_unlock((((&raw mut (*(icp_dev)).icp_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 253
unsafe extern "C" fn cam_icp_subdev_close(mut sd: *mut v4l2_subdev, mut fh: *mut v4l2_subdev_fh) -> i32 {
    let mut crm_active: bool = cam_req_mgr_is_open();
    if crm_active {
        { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_subdev_close\0".as_ptr()) as *const u8), (261 as i32), ((b"CRM is ACTIVE, close should be from CRM for device[%s]\0".as_ptr()) as *const u8), (((&raw mut (*(sd)).name)) as *mut u8));
 };
}
 };
        return (0 as i32);
    }
    return cam_icp_subdev_close_internal(sd, fh);
}

// source line 273
#[inline(always)]
unsafe extern "C" fn cam_icp_subdev_clean_up(mut device_idx: u32) {
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*((((&raw mut (g_icp_dev))) as *mut *mut cam_icp_subdev)).wrapping_offset((device_idx) as isize))) as *const core::ffi::c_void)); } } else { { kvfree((((*((((&raw mut (g_icp_dev))) as *mut *mut cam_icp_subdev)).wrapping_offset((device_idx) as isize))) as *const core::ffi::c_void)); } });
    (*((((&raw mut (g_icp_dev))) as *mut *mut cam_icp_subdev)).wrapping_offset((device_idx) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_subdev);
}

// source line 279
unsafe extern "C" fn cam_icp_component_bind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut node: *mut cam_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_node);
    let mut hw_mgr_intf: cam_hw_mgr_intf = core::mem::zeroed::<cam_hw_mgr_intf>();
    let mut iommu_hdl: i32 = 0 as i32;
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut icp_dev: *mut cam_icp_subdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_subdev);
    let mut subdev_name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut device_idx: u32 = 0 as u32;
    let mut ts_start: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts_end: timespec64 = core::mem::zeroed::<timespec64>();
    let mut microsec: i64 = 0 as i64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_probe_fail: {
        '__lbl_hw_init_fail: {
            '__lbl_ctx_fail: {
                rc = (0 as i32);
                i = (0 as i32);
                iommu_hdl = ((1 as i32)).wrapping_neg();
                pdev = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
                microsec = (0 as i64);
                ktime_get_real_ts64((((&raw mut (ts_start))) as *mut timespec64));
                if (!(!(pdev).is_null())) {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_component_bind\0".as_ptr()) as *const u8), (296 as i32), ((b"Invalid params: pdev is %s\0".as_ptr()) as *const u8), (if !(pdev).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                rc = of_property_read_u32((((*(dev)).of_node) as *const device_node), ((b"cell-index\0".as_ptr()) as *const u8), (((&raw mut (device_idx))) as *mut u32));
                if (rc) != 0 {
                    device_idx = (0 as u32);
                }
                if ({ ((((device_idx) >= ((((2 as i32)) as u32)))) as i32) }) != 0 {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_component_bind\0".as_ptr()) as *const u8), (306 as i32), ((b"Invalid device idx: %u exceeds subdev max: %u\0".as_ptr()) as *const u8), device_idx, (2 as i32));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                if (rc) != 0 {
                    subdev_name = ((b"cam-icp\0".as_ptr()) as *mut u8);
                } else {
                    subdev_name = (((((((&raw mut (cam_icp_subdev_name_arr))) as *mut [u8; 32])).wrapping_offset((device_idx) as isize))) as *mut u8);
                }
                mutex_lock((((&raw mut (g_dev_lock))) as *mut mutex));
                if !((*((((&raw mut (g_icp_dev))) as *mut *mut cam_icp_subdev)).wrapping_offset((device_idx) as isize))).is_null() {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_component_bind\0".as_ptr()) as *const u8), (324 as i32), ((b"Invalid device index: %u for pdev: %s, ICP device for this idx is already bound\0".as_ptr()) as *const u8), device_idx, (*(pdev)).name);
 };
                    rc = ((57 as i32)).wrapping_neg();
                    mutex_unlock((((&raw mut (g_dev_lock))) as *mut mutex));
                    break '__lbl_probe_fail;
                }
                mutex_unlock((((&raw mut (g_dev_lock))) as *mut mutex));
                icp_dev = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((92096u64), (3264 as u32), ((b"cam_icp_component_bind\0".as_ptr()) as *const u8), (331 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((92096u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((92096u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_icp_subdev);
                if (!(!(icp_dev).is_null())) {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_component_bind\0".as_ptr()) as *const u8), (335 as i32), ((b"Unable to allocate memory for icp device:%s size:%llu\0".as_ptr()) as *const u8), (*(pdev)).name, (92096u64));
 };
                    return ((12 as i32)).wrapping_neg();
                }
                mutex_lock((((&raw mut (g_dev_lock))) as *mut mutex));
                (*((((&raw mut (g_icp_dev))) as *mut *mut cam_icp_subdev)).wrapping_offset((device_idx) as isize)) = icp_dev;
                mutex_unlock((((&raw mut (g_dev_lock))) as *mut mutex));
                ((*(icp_dev)).sd).internal_ops = (((&raw const (cam_icp_subdev_internal_ops))) as *const v4l2_subdev_internal_ops);
                ((*(icp_dev)).sd).close_seq_prior = (((1 as i32)) as u32);
                rc = cam_subdev_probe((((&raw mut (*(icp_dev)).sd)) as *mut cam_subdev), pdev, subdev_name, (((65539 as i32)) as u32));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_component_bind\0".as_ptr()) as *const u8), (348 as i32), ((b"device[%s] probe failed\0".as_ptr()) as *const u8), subdev_name);
 };
                    break '__lbl_probe_fail;
                }
                node = ((((*(icp_dev)).sd).token) as *mut cam_node);
                (*(node)).sd_handler = Some(cam_icp_subdev_close_internal);
                (*(node)).device_idx = device_idx;
                {
                    __mutex_init((((&raw mut (*(icp_dev)).icp_lock)) as *mut mutex), ((b"&icp_dev->icp_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                }
                rc = cam_icp_hw_mgr_init(((*(pdev)).dev).of_node, (((((&raw mut (hw_mgr_intf))) as *mut cam_hw_mgr_intf)) as *mut u64), (((&raw mut (iommu_hdl))) as *mut i32), Some(cam_icp_dev_mini_dump_cb), ((device_idx) as i32));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_component_bind\0".as_ptr()) as *const u8), (360 as i32), ((b"device[%s] HW manager init failed: %d\0".as_ptr()) as *const u8), subdev_name, rc);
 };
                    break '__lbl_hw_init_fail;
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((54 as i32)))) { break '__kf_loop_1; }
                        ((*((((&raw mut (*(icp_dev)).ctx_icp)) as *mut cam_icp_context)).wrapping_offset((i) as isize))).base = (((((((&raw mut (*(icp_dev)).ctx)) as *mut cam_context)).wrapping_offset((i) as isize))) as *mut cam_context);
                        rc = cam_icp_context_init((((((((&raw mut (*(icp_dev)).ctx_icp)) as *mut cam_icp_context)).wrapping_offset((i) as isize))) as *mut cam_icp_context), (((&raw mut (*(node)).hw_mgr_intf)) as *mut cam_hw_mgr_intf), ((i) as u32), iommu_hdl, ((subdev_name) as *const u8));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_component_bind\0".as_ptr()) as *const u8), (369 as i32), ((b"device[%s] context init failed\0".as_ptr()) as *const u8), subdev_name);
 };
                            break '__lbl_ctx_fail;
                        }
                    }
                }
                rc = cam_node_init(node, (((&raw mut (hw_mgr_intf))) as *mut cam_hw_mgr_intf), (((&raw mut (*(icp_dev)).ctx)) as *mut cam_context), (((54 as i32)) as u32), subdev_name);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_component_bind\0".as_ptr()) as *const u8), (377 as i32), ((b"device[%s] node init failed\0".as_ptr()) as *const u8), subdev_name);
 };
                    break '__lbl_ctx_fail;
                }
                cam_common_register_evt_inject_cb(Some(cam_icp_dev_evt_inject_cb), (((1 as i32)) as u32));
                cam_smmu_set_client_page_fault_handler(iommu_hdl, Some(cam_icp_dev_iommu_fault_handler), ((node) as *mut core::ffi::c_void));
                (*(icp_dev)).open_cnt = (0 as i32);
                { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_component_bind\0".as_ptr()) as *const u8), (390 as i32), ((b"device[%s] id: %u component bound successfully\0".as_ptr()) as *const u8), subdev_name, device_idx);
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
            } // label: ctx_fail
            {
                { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __nv };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                    if !(((i) >= ((0 as i32)))) { break '__kf_loop_2; }
                    cam_icp_context_deinit((((((((&raw mut (*(icp_dev)).ctx_icp)) as *mut cam_icp_context)).wrapping_offset((i) as isize))) as *mut cam_icp_context));
                }
            }
            cam_icp_hw_mgr_deinit(((device_idx) as i32));
        } // label: hw_init_fail
        cam_node_deinit((*(icp_dev)).node);
        cam_subdev_remove((((&raw mut (*(icp_dev)).sd)) as *mut cam_subdev));
    } // label: probe_fail
    cam_icp_subdev_clean_up(device_idx);
    return rc;
    0 as i32
}

// source line 409
unsafe extern "C" fn cam_icp_component_unbind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut pdev: *mut platform_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    let mut sd: *mut v4l2_subdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_subdev);
    let mut icp_dev: *mut cam_icp_subdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_subdev);
    let mut device_idx: u32 = 0 as u32;
    if (!(!(pdev).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_component_unbind\0".as_ptr()) as *const u8), (419 as i32), ((b"pdev is NULL\0".as_ptr()) as *const u8));
 };
        return;
    }
    sd = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut v4l2_subdev);
    if (!(!(sd).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_component_unbind\0".as_ptr()) as *const u8), (426 as i32), ((b"V4l2 subdev is NULL for pdev: %s\0".as_ptr()) as *const u8), (*(pdev)).name);
 };
        return;
    }
    rc = of_property_read_u32((((*(dev)).of_node) as *const device_node), ((b"cell-index\0".as_ptr()) as *const u8), (((&raw mut (device_idx))) as *mut u32));
    if (rc) != 0 {
        device_idx = (0 as u32);
    }
    if ({ ((((device_idx) >= ((((2 as i32)) as u32)))) as i32) }) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_component_unbind\0".as_ptr()) as *const u8), (436 as i32), ((b"Invalid device idx: %u exceeds subdev max: %u\0".as_ptr()) as *const u8), device_idx, (2 as i32));
 };
        return;
    }
    icp_dev = (*((((&raw mut (g_icp_dev))) as *mut *mut cam_icp_subdev)).wrapping_offset((device_idx) as isize));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((54 as i32)))) { break '__kf_loop_1; }
            cam_icp_context_deinit((((((((&raw mut (*(icp_dev)).ctx_icp)) as *mut cam_icp_context)).wrapping_offset((i) as isize))) as *mut cam_icp_context));
        }
    }
    cam_icp_hw_mgr_deinit(((device_idx) as i32));
    cam_node_deinit((*(icp_dev)).node);
    cam_subdev_remove((((&raw mut (*(icp_dev)).sd)) as *mut cam_subdev));
    mutex_destroy((((&raw mut (*(icp_dev)).icp_lock)) as *mut mutex));
    cam_icp_subdev_clean_up(device_idx);
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_component_unbind\0".as_ptr()) as *const u8), (451 as i32), ((b"device[%s] component unbinded successfully\0".as_ptr()) as *const u8), (*(pdev)).name);
 };
}
 };
}

// source line 459
unsafe extern "C" fn cam_icp_probe(mut pdev: *mut platform_device) -> i32 {
    let mut rc: i32 = (0 as i32);
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_probe\0".as_ptr()) as *const u8), (463 as i32), ((b"%s Adding ICP component\0".as_ptr()) as *const u8), (*(pdev)).name);
 };
}
 };
    rc = component_add((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_icp_component_ops))) as *const component_ops));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_probe\0".as_ptr()) as *const u8), (466 as i32), ((b"%s failed to add component rc: %d\0".as_ptr()) as *const u8), (*(pdev)).name, rc);
 };
    }
    return rc;
}

// source line 471
unsafe extern "C" fn cam_icp_remove(mut pdev: *mut platform_device) {
    component_del((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_icp_component_ops))) as *const component_ops));
}

// source line 487
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_init_module() -> i32 {
    return __platform_driver_register((((&raw mut (cam_icp_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"camera\0".as_ptr()) as *const u8));
}

// source line 492
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_exit_module() {
    platform_driver_unregister((((&raw mut (cam_icp_driver))) as *mut platform_driver));
}

