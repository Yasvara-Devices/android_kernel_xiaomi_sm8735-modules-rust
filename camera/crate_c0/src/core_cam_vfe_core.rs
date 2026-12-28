// ===========================================================================
// LAYER 1: Module Core Logic — cam_vfe_core
// Source: qcom/opensource/camera-kernel/drivers/cam_isp/isp_hw_mgr/isp_hw/vfe_hw/cam_vfe_core.c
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
    pub static drv_name: [u8; 4] = [118u8, 102u8, 101u8, 0u8];
}
use __globals::drv_name;

// source line 25
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_get_hw_caps(mut hw_priv: *mut core::ffi::c_void, mut get_hw_cap_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut vfe_dev: *mut cam_hw_info = ((hw_priv) as *mut cam_hw_info);
    let mut core_info: *mut cam_vfe_hw_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_hw_core_info);
    let mut rc: i32 = (0 as i32);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_get_hw_caps\0".as_ptr()) as *const u8), (31 as i32), ((b"Enter\0".as_ptr()) as *const u8));
 };
}
 };
    if (!(!(hw_priv).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_get_hw_caps\0".as_ptr()) as *const u8), (33 as i32), ((b"Invalid arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    core_info = (((*(vfe_dev)).core_info) as *mut cam_vfe_hw_core_info);
    if (((*((*(core_info)).vfe_top)).hw_ops).get_hw_caps).is_some() {
        ((((*((*(core_info)).vfe_top)).hw_ops).get_hw_caps).unwrap_unchecked())((*((*(core_info)).vfe_top)).top_priv, get_hw_cap_args, arg_size);
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_get_hw_caps\0".as_ptr()) as *const u8), (44 as i32), ((b"Exit\0".as_ptr()) as *const u8));
 };
}
 };
    return rc;
}

// source line 48
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_reset_irq_top_half(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut vfe_hw: *mut cam_hw_info = (((*(th_payload)).handler_priv) as *mut cam_hw_info);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_reset_irq_top_half\0".as_ptr()) as *const u8), (57 as i32), ((b"TOP_IRQ_STATUS_0 = 0x%x\0".as_ptr()) as *const u8), (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize)));
 };
}
 };
    complete((((&raw mut (*(vfe_hw)).hw_complete)) as *mut completion));
    return rc;
}

// source line 64
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_init_hw(mut hw_priv: *mut core::ffi::c_void, mut init_hw_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut vfe_hw: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut core_info: *mut cam_vfe_hw_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_hw_core_info);
    let mut isp_res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rc: i32 = 0 as i32;
    let mut reset_core_args: u32 = 0 as u32;
    '__lbl_decrement_open_cnt: {
        '__lbl_disable_soc: {
            '__lbl_deinint_vfe_res: {
                vfe_hw = ((hw_priv) as *mut cam_hw_info);
                soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
                core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_hw_core_info);
                isp_res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
                rc = (0 as i32);
                reset_core_args = (0 as u32);
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_init_hw\0".as_ptr()) as *const u8), (74 as i32), ((b"Enter\0".as_ptr()) as *const u8));
 };
}
 };
                if (!(!(hw_priv).is_null())) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_init_hw\0".as_ptr()) as *const u8), (76 as i32), ((b"Invalid arguments\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                mutex_lock((((&raw mut (*(vfe_hw)).hw_mutex)) as *mut mutex));
                { let __lp = ((&raw mut (*(vfe_hw)).open_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                if (((*(vfe_hw)).open_count) > ((((1 as i32)) as u32))) {
                    mutex_unlock((((&raw mut (*(vfe_hw)).hw_mutex)) as *mut mutex));
                    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_init_hw\0".as_ptr()) as *const u8), (85 as i32), ((b"VFE has already been initialized cnt %d\0".as_ptr()) as *const u8), (*(vfe_hw)).open_count);
 };
}
 };
                    return (0 as i32);
                }
                mutex_unlock((((&raw mut (*(vfe_hw)).hw_mutex)) as *mut mutex));
                soc_info = (((&raw mut (*(vfe_hw)).soc_info)) as *mut cam_hw_soc_info);
                core_info = (((*(vfe_hw)).core_info) as *mut cam_vfe_hw_core_info);
                rc = cam_vfe_enable_soc_resources(soc_info);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_init_hw\0".as_ptr()) as *const u8), (96 as i32), ((b"Enable SOC failed\0".as_ptr()) as *const u8));
 };
                    rc = ((14 as i32)).wrapping_neg();
                    break '__lbl_decrement_open_cnt;
                }
                isp_res = ((init_hw_args) as *mut cam_isp_resource_node);
                if ((!(isp_res).is_null()) && (((*(isp_res)).init).is_some())) {
                    rc = (((*(isp_res)).init).unwrap_unchecked())(isp_res, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_init_hw\0".as_ptr()) as *const u8), (105 as i32), ((b"init Failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
                        break '__lbl_disable_soc;
                    }
                }
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_init_hw\0".as_ptr()) as *const u8), (110 as i32), ((b"Enable soc done\0".as_ptr()) as *const u8));
 };
}
 };
                rc = cam_vfe_reset(hw_priv, (((((&raw mut (reset_core_args))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_init_hw\0".as_ptr()) as *const u8), (115 as i32), ((b"Reset Failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
                    break '__lbl_deinint_vfe_res;
                }
                rc = ((((*((*(core_info)).vfe_bus)).hw_ops).init).unwrap_unchecked())((*((*(core_info)).vfe_bus)).bus_priv, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_init_hw\0".as_ptr()) as *const u8), (122 as i32), ((b"Bus HW init Failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
                    break '__lbl_deinint_vfe_res;
                }
                rc = ((((*((*(core_info)).vfe_top)).hw_ops).init).unwrap_unchecked())((*((*(core_info)).vfe_top)).top_priv, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_init_hw\0".as_ptr()) as *const u8), (129 as i32), ((b"Top HW init Failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
                    break '__lbl_deinint_vfe_res;
                }
                if !((*(core_info)).vfe_rd_bus).is_null() {
                    rc = ((((*((*(core_info)).vfe_rd_bus)).hw_ops).init).unwrap_unchecked())((*((*(core_info)).vfe_rd_bus)).bus_priv, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_init_hw\0".as_ptr()) as *const u8), (138 as i32), ((b"Bus RD HW init Failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
                        break '__lbl_deinint_vfe_res;
                    }
                }
                (*(vfe_hw)).hw_state = (((1 as i32)) as u32);
                return rc;
            } // label: deinint_vfe_res
            if ((!(isp_res).is_null()) && (((*(isp_res)).deinit).is_some())) {
                (((*(isp_res)).deinit).unwrap_unchecked())(isp_res, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
            }
        } // label: disable_soc
        cam_vfe_disable_soc_resources(soc_info);
    } // label: decrement_open_cnt
    mutex_lock((((&raw mut (*(vfe_hw)).hw_mutex)) as *mut mutex));
    { let __lp = ((&raw mut (*(vfe_hw)).open_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    mutex_unlock((((&raw mut (*(vfe_hw)).hw_mutex)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 158
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_deinit_hw(mut hw_priv: *mut core::ffi::c_void, mut deinit_hw_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut vfe_hw: *mut cam_hw_info = ((hw_priv) as *mut cam_hw_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut core_info: *mut cam_vfe_hw_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_hw_core_info);
    let mut isp_res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rc: i32 = (0 as i32);
    let mut reset_core_args: u32 = (0 as u32);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_deinit_hw\0".as_ptr()) as *const u8), (168 as i32), ((b"Enter\0".as_ptr()) as *const u8));
 };
}
 };
    if (!(!(hw_priv).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_deinit_hw\0".as_ptr()) as *const u8), (170 as i32), ((b"Invalid arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    isp_res = ((deinit_hw_args) as *mut cam_isp_resource_node);
    if ((!(isp_res).is_null()) && (((*(isp_res)).deinit).is_some())) {
        rc = (((*(isp_res)).deinit).unwrap_unchecked())(isp_res, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_deinit_hw\0".as_ptr()) as *const u8), (178 as i32), ((b"deinit failed\0".as_ptr()) as *const u8));
 };
        }
    }
    mutex_lock((((&raw mut (*(vfe_hw)).hw_mutex)) as *mut mutex));
    if (!(((*(vfe_hw)).open_count) != 0)) {
        mutex_unlock((((&raw mut (*(vfe_hw)).hw_mutex)) as *mut mutex));
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_deinit_hw\0".as_ptr()) as *const u8), (184 as i32), ((b"Error. Unbalanced deinit\0".as_ptr()) as *const u8));
 };
        return ((14 as i32)).wrapping_neg();
    }
    { let __lp = ((&raw mut (*(vfe_hw)).open_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    if ((*(vfe_hw)).open_count) != 0 {
        mutex_unlock((((&raw mut (*(vfe_hw)).hw_mutex)) as *mut mutex));
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_deinit_hw\0".as_ptr()) as *const u8), (190 as i32), ((b"open_cnt non-zero =%d\0".as_ptr()) as *const u8), (*(vfe_hw)).open_count);
 };
}
 };
        return (0 as i32);
    }
    mutex_unlock((((&raw mut (*(vfe_hw)).hw_mutex)) as *mut mutex));
    soc_info = (((&raw mut (*(vfe_hw)).soc_info)) as *mut cam_hw_soc_info);
    core_info = (((*(vfe_hw)).core_info) as *mut cam_vfe_hw_core_info);
    rc = ((((*((*(core_info)).vfe_bus)).hw_ops).deinit).unwrap_unchecked())((*((*(core_info)).vfe_bus)).bus_priv, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_deinit_hw\0".as_ptr()) as *const u8), (201 as i32), ((b"Bus HW deinit Failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
    }
    if !((*(core_info)).vfe_rd_bus).is_null() {
        rc = ((((*((*(core_info)).vfe_rd_bus)).hw_ops).deinit).unwrap_unchecked())((*((*(core_info)).vfe_rd_bus)).bus_priv, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_deinit_hw\0".as_ptr()) as *const u8), (208 as i32), ((b"Bus HW deinit Failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
        }
    }
    rc = cam_vfe_reset(hw_priv, (((((&raw mut (reset_core_args))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_deinit_hw\0".as_ptr()) as *const u8), (214 as i32), ((b"Disable SOC resource, rc: %d\0".as_ptr()) as *const u8), rc);
 };
}
 };
    rc = cam_vfe_disable_soc_resources(soc_info);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_deinit_hw\0".as_ptr()) as *const u8), (217 as i32), ((b"Disable SOC failed\0".as_ptr()) as *const u8));
 };
    }
    (*(vfe_hw)).hw_state = (0 as u32);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_deinit_hw\0".as_ptr()) as *const u8), (221 as i32), ((b"Exit\0".as_ptr()) as *const u8));
 };
}
 };
    return rc;
}

// source line 225
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_reset(mut hw_priv: *mut core::ffi::c_void, mut reset_core_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut vfe_hw: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut core_info: *mut cam_vfe_hw_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_hw_core_info);
    let mut irq_info: *mut cam_vfe_irq_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_irq_hw_info);
    let mut top_reset_irq_reg_mask: [u32; 5] = core::mem::zeroed::<[u32; 5]>();
    let mut rc: i32 = 0 as i32;
    '__lbl_skip_reset: {
        vfe_hw = ((hw_priv) as *mut cam_hw_info);
        rc = (0 as i32);
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_reset\0".as_ptr()) as *const u8), (233 as i32), ((b"Enter\0".as_ptr()) as *const u8));
 };
}
 };
        if (!(!(hw_priv).is_null())) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_reset\0".as_ptr()) as *const u8), (237 as i32), ((b"Invalid input arguments\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        core_info = (((*(vfe_hw)).core_info) as *mut cam_vfe_hw_core_info);
        irq_info = (*((*(core_info)).vfe_hw_info)).irq_hw_info;
        if (!(((((((*(irq_info)).supported_irq) as u64)) & ((64 as u64)))) != 0)) {
            break '__lbl_skip_reset;
        }
        memset((((((&raw mut (top_reset_irq_reg_mask))) as *mut u32)) as *mut core::ffi::c_void), (0 as i32), (20u64));
        (*((((&raw mut (top_reset_irq_reg_mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*(irq_info)).reset_mask;
        (*(irq_info)).reset_irq_handle = cam_irq_controller_subscribe_irq((*(core_info)).vfe_irq_controller, (0 as u32), (((&raw mut (top_reset_irq_reg_mask))) as *mut u32), ((vfe_hw) as *mut core::ffi::c_void), Some(cam_vfe_reset_irq_top_half), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>::None), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_bh_api), (0 as u32));
        if (((*(irq_info)).reset_irq_handle) < ((1 as i32))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_reset\0".as_ptr()) as *const u8), (260 as i32), ((b"subscribe irq controller failed\0".as_ptr()) as *const u8));
 };
            (*(irq_info)).reset_irq_handle = (0 as i32);
            return ((14 as i32)).wrapping_neg();
        }
        reinit_completion((((&raw mut (*(vfe_hw)).hw_complete)) as *mut completion));
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_reset\0".as_ptr()) as *const u8), (267 as i32), ((b"Calling RESET on VFE\0".as_ptr()) as *const u8));
 };
}
 };
        ((((*((*(core_info)).vfe_top)).hw_ops).reset).unwrap_unchecked())((*((*(core_info)).vfe_top)).top_priv, reset_core_args, arg_size);
        rc = ((cam_common_wait_for_completion_timeout((((&raw mut (*(vfe_hw)).hw_complete)) as *mut completion), (((500 as i32)) as u64))) as i32);
        if (!((rc) != 0)) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_reset\0".as_ptr()) as *const u8), (277 as i32), ((b"Reset Timeout\0".as_ptr()) as *const u8));
 };
        } else {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_reset\0".as_ptr()) as *const u8), (279 as i32), ((b"Reset complete (%d)\0".as_ptr()) as *const u8), rc);
 };
}
 };
        }
        rc = cam_irq_controller_unsubscribe_irq((*(core_info)).vfe_irq_controller, (((*(irq_info)).reset_irq_handle) as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_reset\0".as_ptr()) as *const u8), (285 as i32), ((b"Error. Unsubscribe failed\0".as_ptr()) as *const u8));
 };
        }
        (*(irq_info)).reset_irq_handle = (0 as i32);
    } // label: skip_reset
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_reset\0".as_ptr()) as *const u8), (289 as i32), ((b"Exit\0".as_ptr()) as *const u8));
 };
}
 };
    return rc;
    0 as i32
}

// source line 293
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_isp_hw_get_timestamp(mut time_stamp: *mut cam_isp_timestamp) {
    let mut ts: timespec64 = core::mem::zeroed::<timespec64>();
    ktime_get_boottime_ts64((((&raw mut (ts))) as *mut timespec64));
    ((*(time_stamp)).mono_time).tv_sec = (ts).tv_sec;
    ((*(time_stamp)).mono_time).tv_nsec = (ts).tv_nsec;
}

// source line 302
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_reserve(mut hw_priv: *mut core::ffi::c_void, mut reserve_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut core_info: *mut cam_vfe_hw_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_hw_core_info);
    let mut vfe_hw: *mut cam_hw_info = ((hw_priv) as *mut cam_hw_info);
    let mut acquire: *mut cam_vfe_acquire_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_acquire_args);
    let mut rc: i32 = ((19 as i32)).wrapping_neg();
    if (((((!(!(hw_priv).is_null()))) || ((!(!(reserve_args).is_null()))))) || (((((arg_size) as u64)) != ((112u64))))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_reserve\0".as_ptr()) as *const u8), (311 as i32), ((b"Invalid input arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    core_info = (((*(vfe_hw)).core_info) as *mut cam_vfe_hw_core_info);
    acquire = ((reserve_args) as *mut cam_vfe_acquire_args);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_reserve\0".as_ptr()) as *const u8), (317 as i32), ((b"acq res type: %d\0".as_ptr()) as *const u8), (*(acquire)).rsrc_type);
 };
}
 };
    mutex_lock((((&raw mut (*(vfe_hw)).hw_mutex)) as *mut mutex));
    if (((*(acquire)).rsrc_type) == ((((4 as i32)) as u32))) {
        rc = ((((*((*(core_info)).vfe_top)).hw_ops).reserve).unwrap_unchecked())((*((*(core_info)).vfe_top)).top_priv, ((acquire) as *mut core::ffi::c_void), (((112u64)) as u32));
    } else {
        if (((*(acquire)).rsrc_type) == ((((6 as i32)) as u32))) {
            rc = ((((*((*(core_info)).vfe_bus)).hw_ops).reserve).unwrap_unchecked())((*((*(core_info)).vfe_bus)).bus_priv, ((acquire) as *mut core::ffi::c_void), (((112u64)) as u32));
        } else {
            if (((*(acquire)).rsrc_type) == ((((5 as i32)) as u32))) {
                if !((*(core_info)).vfe_rd_bus).is_null() {
                    rc = ((((*((*(core_info)).vfe_rd_bus)).hw_ops).reserve).unwrap_unchecked())((*((*(core_info)).vfe_rd_bus)).bus_priv, ((acquire) as *mut core::ffi::c_void), (((112u64)) as u32));
                }
            } else {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_reserve\0".as_ptr()) as *const u8), (333 as i32), ((b"Invalid res type:%d\0".as_ptr()) as *const u8), (*(acquire)).rsrc_type);
 };
            }
        }
    }
    mutex_unlock((((&raw mut (*(vfe_hw)).hw_mutex)) as *mut mutex));
    return rc;
}

// source line 340
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_release(mut hw_priv: *mut core::ffi::c_void, mut release_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut core_info: *mut cam_vfe_hw_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_hw_core_info);
    let mut vfe_hw: *mut cam_hw_info = ((hw_priv) as *mut cam_hw_info);
    let mut isp_res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rc: i32 = ((19 as i32)).wrapping_neg();
    if (((((!(!(hw_priv).is_null()))) || ((!(!(release_args).is_null()))))) || (((((arg_size) as u64)) != ((152u64))))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_release\0".as_ptr()) as *const u8), (349 as i32), ((b"Invalid input arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    core_info = (((*(vfe_hw)).core_info) as *mut cam_vfe_hw_core_info);
    isp_res = ((release_args) as *mut cam_isp_resource_node);
    mutex_lock((((&raw mut (*(vfe_hw)).hw_mutex)) as *mut mutex));
    if (((*(isp_res)).res_type) == ((((4 as i32)) as u32))) {
        rc = ((((*((*(core_info)).vfe_top)).hw_ops).release).unwrap_unchecked())((*((*(core_info)).vfe_top)).top_priv, ((isp_res) as *mut core::ffi::c_void), (((152u64)) as u32));
    } else {
        if (((*(isp_res)).res_type) == ((((6 as i32)) as u32))) {
            rc = ((((*((*(core_info)).vfe_bus)).hw_ops).release).unwrap_unchecked())((*((*(core_info)).vfe_bus)).bus_priv, ((isp_res) as *mut core::ffi::c_void), (((152u64)) as u32));
        } else {
            if (((*(isp_res)).res_type) == ((((5 as i32)) as u32))) {
                if !((*(core_info)).vfe_rd_bus).is_null() {
                    rc = ((((*((*(core_info)).vfe_rd_bus)).hw_ops).release).unwrap_unchecked())((*((*(core_info)).vfe_rd_bus)).bus_priv, ((isp_res) as *mut core::ffi::c_void), (((152u64)) as u32));
                }
            } else {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_release\0".as_ptr()) as *const u8), (371 as i32), ((b"Invalid res type:%d\0".as_ptr()) as *const u8), (*(isp_res)).res_type);
 };
            }
        }
    }
    mutex_unlock((((&raw mut (*(vfe_hw)).hw_mutex)) as *mut mutex));
    return rc;
}

// source line 380
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_start(mut hw_priv: *mut core::ffi::c_void, mut start_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut core_info: *mut cam_vfe_hw_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_hw_core_info);
    let mut vfe_hw: *mut cam_hw_info = ((hw_priv) as *mut cam_hw_info);
    let mut isp_res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rc: i32 = (0 as i32);
    if (((((!(!(hw_priv).is_null()))) || ((!(!(start_args).is_null()))))) || (((((arg_size) as u64)) != ((152u64))))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_start\0".as_ptr()) as *const u8), (389 as i32), ((b"Invalid input arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    core_info = (((*(vfe_hw)).core_info) as *mut cam_vfe_hw_core_info);
    isp_res = ((start_args) as *mut cam_isp_resource_node);
    (*(core_info)).tasklet_info = (*(isp_res)).tasklet_info;
    mutex_lock((((&raw mut (*(vfe_hw)).hw_mutex)) as *mut mutex));
    if (((*(isp_res)).res_type) == ((((4 as i32)) as u32))) {
        rc = ((((*((*(core_info)).vfe_top)).hw_ops).start).unwrap_unchecked())((*((*(core_info)).vfe_top)).top_priv, ((isp_res) as *mut core::ffi::c_void), (((152u64)) as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_start\0".as_ptr()) as *const u8), (404 as i32), ((b"Failed to start VFE IN\0".as_ptr()) as *const u8));
 };
        }
    } else {
        if (((*(isp_res)).res_type) == ((((6 as i32)) as u32))) {
            rc = ((((*((*(core_info)).vfe_bus)).hw_ops).start).unwrap_unchecked())(((isp_res) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_start\0".as_ptr()) as *const u8), (409 as i32), ((b"Failed to start VFE OUT\0".as_ptr()) as *const u8));
 };
            }
        } else {
            if (((*(isp_res)).res_type) == ((((5 as i32)) as u32))) {
                if !((*(core_info)).vfe_rd_bus).is_null() {
                    rc = ((((*((*(core_info)).vfe_rd_bus)).hw_ops).start).unwrap_unchecked())(((isp_res) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_start\0".as_ptr()) as *const u8), (416 as i32), ((b"Failed to start BUS RD\0".as_ptr()) as *const u8));
 };
                    }
                }
            } else {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_start\0".as_ptr()) as *const u8), (419 as i32), ((b"Invalid res type:%d\0".as_ptr()) as *const u8), (*(isp_res)).res_type);
 };
                rc = ((14 as i32)).wrapping_neg();
            }
        }
    }
    mutex_unlock((((&raw mut (*(vfe_hw)).hw_mutex)) as *mut mutex));
    return rc;
}

// source line 428
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_stop(mut hw_priv: *mut core::ffi::c_void, mut stop_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut core_info: *mut cam_vfe_hw_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_hw_core_info);
    let mut irq_info: *mut cam_vfe_irq_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_irq_hw_info);
    let mut vfe_hw: *mut cam_hw_info = ((hw_priv) as *mut cam_hw_info);
    let mut isp_res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    if (((((!(!(hw_priv).is_null()))) || ((!(!(stop_args).is_null()))))) || (((((arg_size) as u64)) != ((152u64))))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_stop\0".as_ptr()) as *const u8), (438 as i32), ((b"Invalid input arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    core_info = (((*(vfe_hw)).core_info) as *mut cam_vfe_hw_core_info);
    isp_res = ((stop_args) as *mut cam_isp_resource_node);
    irq_info = (*((*(core_info)).vfe_hw_info)).irq_hw_info;
    mutex_lock((((&raw mut (*(vfe_hw)).hw_mutex)) as *mut mutex));
    if (((*(isp_res)).res_type) == ((((4 as i32)) as u32))) {
        rc = ((((*((*(core_info)).vfe_top)).hw_ops).stop).unwrap_unchecked())((*((*(core_info)).vfe_top)).top_priv, ((isp_res) as *mut core::ffi::c_void), (((152u64)) as u32));
    } else {
        if (((*(isp_res)).res_type) == ((((6 as i32)) as u32))) {
            rc = ((((*((*(core_info)).vfe_bus)).hw_ops).stop).unwrap_unchecked())(((isp_res) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
        } else {
            if (((*(isp_res)).res_type) == ((((5 as i32)) as u32))) {
                if !((*(core_info)).vfe_rd_bus).is_null() {
                    rc = ((((*((*(core_info)).vfe_rd_bus)).hw_ops).stop).unwrap_unchecked())(((isp_res) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
                }
            } else {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_stop\0".as_ptr()) as *const u8), (458 as i32), ((b"Invalid res type:%d\0".as_ptr()) as *const u8), (*(isp_res)).res_type);
 };
            }
        }
    }
    if (((*(irq_info)).reset_irq_handle) > ((0 as i32))) {
        cam_irq_controller_unsubscribe_irq((*(core_info)).vfe_irq_controller, (((*(irq_info)).reset_irq_handle) as u32));
        (*(irq_info)).reset_irq_handle = (0 as i32);
    }
    mutex_unlock((((&raw mut (*(vfe_hw)).hw_mutex)) as *mut mutex));
    return rc;
}

// source line 473
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_read(mut hw_priv: *mut core::ffi::c_void, mut read_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    return ((1 as i32)).wrapping_neg();
}

// source line 478
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_write(mut hw_priv: *mut core::ffi::c_void, mut write_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    return ((1 as i32)).wrapping_neg();
}

// source line 483
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_process_cmd(mut hw_priv: *mut core::ffi::c_void, mut cmd_type: u32, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut vfe_hw: *mut cam_hw_info = ((hw_priv) as *mut cam_hw_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut core_info: *mut cam_vfe_hw_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_hw_core_info);
    let mut rc: i32 = (0 as i32);
    if (!(!(hw_priv).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_process_cmd\0".as_ptr()) as *const u8), (492 as i32), ((b"Invalid arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    soc_info = (((&raw mut (*(vfe_hw)).soc_info)) as *mut cam_hw_soc_info);
    core_info = (((*(vfe_hw)).core_info) as *mut cam_vfe_hw_core_info);
    match ((cmd_type) as i128) {
        0 | 3 | 9 | 10 | 12 | 25 | 11 | 33 | 28 | 29 | 20 | 57 | 39 | 22 | 59 | 65 | 66 | 71 | 78 | 13 | 18 => '__kf_sw_1: {
            rc = ((((*((*(core_info)).vfe_top)).hw_ops).process_cmd).unwrap_unchecked())((*((*(core_info)).vfe_top)).top_priv, cmd_type, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        1 | 4 | 8 | 14 | 16 | 24 | 26 | 6 | 37 | 35 | 17 | 38 | 63 | 68 | 55 | 70 | 74 | 76 | 77 | 79 | 80 | 83 => '__kf_sw_1: {
            rc = ((((*((*(core_info)).vfe_bus)).hw_ops).process_cmd).unwrap_unchecked())((*((*(core_info)).vfe_bus)).bus_priv, cmd_type, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        5 | 2 | 23 => '__kf_sw_1: {
            if !((*(core_info)).vfe_rd_bus).is_null() {
                rc = ((((*((*(core_info)).vfe_rd_bus)).hw_ops).process_cmd).unwrap_unchecked())((*((*(core_info)).vfe_rd_bus)).bus_priv, cmd_type, cmd_args, arg_size);
            }
            break '__kf_sw_1;
        },
        30 => '__kf_sw_1: {
            (*(((cmd_args) as *mut *mut cam_hw_soc_info))) = soc_info;
            rc = (0 as i32);
            break '__kf_sw_1;
        },
        44 | 60 => '__kf_sw_1: {
            ((((*((*(core_info)).vfe_bus)).hw_ops).process_cmd).unwrap_unchecked())((*((*(core_info)).vfe_bus)).bus_priv, cmd_type, cmd_args, arg_size);
            ((((*((*(core_info)).vfe_top)).hw_ops).process_cmd).unwrap_unchecked())((*((*(core_info)).vfe_top)).top_priv, cmd_type, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_process_cmd\0".as_ptr()) as *const u8), (575 as i32), ((b"Invalid cmd type:%d\0".as_ptr()) as *const u8), cmd_type);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 582
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_irq(mut irq_num: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut vfe_hw: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut core_info: *mut cam_vfe_hw_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_hw_core_info);
    if (!(!(data).is_null())) {
        return (0 as u32);
    }
    vfe_hw = ((data) as *mut cam_hw_info);
    core_info = (((*(vfe_hw)).core_info) as *mut cam_vfe_hw_core_info);
    return cam_irq_controller_handle_irq(irq_num, (*(core_info)).vfe_irq_controller, (0 as i32));
}

// source line 597
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_test_irq_line(mut hw_priv: *mut core::ffi::c_void) -> i32 {
    let mut vfe_hw: *mut cam_hw_info = ((hw_priv) as *mut cam_hw_info);
    let mut vfe_irq_ctrl: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut rc: i32 = (0 as i32);
    let mut local_ret: i32 = 0 as i32;
    if (!(!(hw_priv).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_test_irq_line\0".as_ptr()) as *const u8), (604 as i32), ((b"invalid argument\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    vfe_irq_ctrl = (*((((*(vfe_hw)).core_info) as *mut cam_vfe_hw_core_info))).vfe_irq_controller;
    local_ret = cam_vfe_init_hw(((vfe_hw) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
    if (local_ret) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_test_irq_line\0".as_ptr()) as *const u8), (611 as i32), ((b"VFE:%d failed to init hw\0".as_ptr()) as *const u8), ((*(vfe_hw)).soc_info).index);
 };
        return local_ret;
    }
    local_ret = cam_irq_controller_test_irq_line(vfe_irq_ctrl, ((b"VFE:%d\0".as_ptr()) as *const u8), ((*(vfe_hw)).soc_info).index);
    if (local_ret) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_test_irq_line\0".as_ptr()) as *const u8), (618 as i32), ((b"VFE:%d IRQ line test failed\0".as_ptr()) as *const u8), ((*(vfe_hw)).soc_info).index);
 };
        rc = local_ret;
    }
    local_ret = cam_vfe_deinit_hw(((vfe_hw) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
    if (local_ret) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_test_irq_line\0".as_ptr()) as *const u8), (624 as i32), ((b"VFE:%d failed to deinit hw\0".as_ptr()) as *const u8), ((*(vfe_hw)).soc_info).index);
 };
        return local_ret;
    }
    return rc;
}

// source line 631
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_core_init(mut core_info: *mut cam_vfe_hw_core_info, mut soc_info: *mut cam_hw_soc_info, mut hw_intf: *mut cam_hw_intf, mut vfe_hw_info: *mut cam_vfe_hw_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut soc_private: *mut cam_vfe_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_soc_private);
    '__lbl_deinit_controller: {
        '__lbl_deinit_top: {
            rc = ((22 as i32)).wrapping_neg();
            soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_soc_private);
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_core_init\0".as_ptr()) as *const u8), (639 as i32), ((b"Enter\0".as_ptr()) as *const u8));
 };
}
 };
            soc_private = (((*(soc_info)).soc_private) as *mut cam_vfe_soc_private);
            if (!(!(soc_private).is_null())) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_core_init\0".as_ptr()) as *const u8), (643 as i32), ((b"Invalid soc_private\0".as_ptr()) as *const u8));
 };
                return ((19 as i32)).wrapping_neg();
            }
            rc = cam_irq_controller_init((((&raw const (drv_name))) as *const u8), (if (((!(!(soc_info).is_null()))) || ((((0 as u32)) >= ((*(soc_info)).num_reg_map)))) { (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void) } else { ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base }), (*((*(vfe_hw_info)).irq_hw_info)).top_irq_reg, (((&raw mut (*(core_info)).vfe_irq_controller)) as *mut *mut core::ffi::c_void));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_core_init\0".as_ptr()) as *const u8), (653 as i32), ((b"Error, cam_irq_controller_init failed rc = %d\0".as_ptr()) as *const u8), rc);
 };
                return rc;
            }
            rc = cam_vfe_top_init((*(vfe_hw_info)).top_version, soc_info, hw_intf, (*(vfe_hw_info)).top_hw_info, (*(core_info)).vfe_irq_controller, (((&raw mut (*(core_info)).vfe_top)) as *mut *mut cam_vfe_top));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_core_init\0".as_ptr()) as *const u8), (661 as i32), ((b"Error, cam_vfe_top_init failed rc = %d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_deinit_controller;
            }
            rc = cam_vfe_bus_init((*(vfe_hw_info)).bus_version, (0 as i32), soc_info, hw_intf, (*(vfe_hw_info)).bus_hw_info, (*(core_info)).vfe_irq_controller, (((&raw mut (*(core_info)).vfe_bus)) as *mut *mut cam_vfe_bus));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_core_init\0".as_ptr()) as *const u8), (669 as i32), ((b"Error, cam_vfe_bus_init failed rc = %d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_deinit_top;
            }
            if ((*(vfe_hw_info)).bus_rd_version) != 0 {
                rc = cam_vfe_bus_init((*(vfe_hw_info)).bus_rd_version, (1 as i32), soc_info, hw_intf, (*(vfe_hw_info)).bus_rd_hw_info, (*(core_info)).vfe_irq_controller, (((&raw mut (*(core_info)).vfe_rd_bus)) as *mut *mut cam_vfe_bus));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_vfe_core_init\0".as_ptr()) as *const u8), (679 as i32), ((b"Error, RD cam_vfe_bus_init failed\0".as_ptr()) as *const u8));
 };
                    rc = (0 as i32);
                }
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_core_init\0".as_ptr()) as *const u8), (683 as i32), ((b"vfe_bus_rd %pK hw_idx %d\0".as_ptr()) as *const u8), (*(core_info)).vfe_rd_bus, (*(hw_intf)).hw_idx);
 };
}
 };
            }
            {
                spinlock_check((((&raw mut (*(core_info)).spin_lock)) as *mut spinlock));
                (*((((&raw mut (*(core_info)).spin_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
            }
            return rc;
        } // label: deinit_top
        cam_vfe_top_deinit((*(vfe_hw_info)).top_version, (((&raw mut (*(core_info)).vfe_top)) as *mut *mut cam_vfe_top));
    } // label: deinit_controller
    cam_irq_controller_deinit((((&raw mut (*(core_info)).vfe_irq_controller)) as *mut *mut core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 700
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_core_deinit(mut core_info: *mut cam_vfe_hw_core_info, mut vfe_hw_info: *mut cam_vfe_hw_info) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut flags: u64 = 0 as u64;
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(core_info)).spin_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    rc = cam_vfe_bus_deinit((*(vfe_hw_info)).bus_version, (((&raw mut (*(core_info)).vfe_bus)) as *mut *mut cam_vfe_bus));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_core_deinit\0".as_ptr()) as *const u8), (711 as i32), ((b"Error cam_vfe_bus_deinit failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
    }
    rc = cam_vfe_top_deinit((*(vfe_hw_info)).top_version, (((&raw mut (*(core_info)).vfe_top)) as *mut *mut cam_vfe_top));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_core_deinit\0".as_ptr()) as *const u8), (716 as i32), ((b"Error cam_vfe_top_deinit failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
    }
    rc = cam_irq_controller_deinit((((&raw mut (*(core_info)).vfe_irq_controller)) as *mut *mut core::ffi::c_void));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_core_deinit\0".as_ptr()) as *const u8), (721 as i32), ((b"Error cam_irq_controller_deinit failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
    }
    spin_unlock_irqrestore((((&raw mut (*(core_info)).spin_lock)) as *mut spinlock), flags);
    return rc;
}

