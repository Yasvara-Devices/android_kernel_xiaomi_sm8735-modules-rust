// ===========================================================================
// LAYER 1: Module Core Logic — cam_sfe_core
// Source: qcom/opensource/camera-kernel/drivers/cam_isp/isp_hw_mgr/isp_hw/sfe_hw/cam_sfe_core.c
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
    pub static drv_name: [u8; 4] = [115u8, 102u8, 101u8, 0u8];
}
use __globals::drv_name;

// source line 17
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sfe_get_hw_caps(mut device_priv: *mut core::ffi::c_void, mut get_hw_cap_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    return ((1 as i32)).wrapping_neg();
}

// source line 23
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sfe_reset(mut device_priv: *mut core::ffi::c_void, mut reset_core_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    return ((1 as i32)).wrapping_neg();
}

// source line 29
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sfe_read(mut device_priv: *mut core::ffi::c_void, mut read_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    return ((1 as i32)).wrapping_neg();
}

// source line 35
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sfe_write(mut device_priv: *mut core::ffi::c_void, mut write_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    return ((1 as i32)).wrapping_neg();
}

// source line 41
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sfe_init_hw(mut hw_priv: *mut core::ffi::c_void, mut init_hw_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut sfe_hw: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut core_info: *mut cam_sfe_hw_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_hw_core_info);
    let mut rc: i32 = 0 as i32;
    '__lbl_deinit_hw: {
        sfe_hw = ((hw_priv) as *mut cam_hw_info);
        soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
        core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_hw_core_info);
        rc = (0 as i32);
        if (!(!(hw_priv).is_null())) {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_init_hw\0".as_ptr()) as *const u8), (49 as i32), ((b"Invalid arguments\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(sfe_hw)).hw_mutex)) as *mut mutex));
        { let __lp = ((&raw mut (*(sfe_hw)).open_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        if (((*(sfe_hw)).open_count) > ((((1 as i32)) as u32))) {
            mutex_unlock((((&raw mut (*(sfe_hw)).hw_mutex)) as *mut mutex));
            { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_init_hw\0".as_ptr()) as *const u8), (58 as i32), ((b"SFE has already been initialized cnt: %d\0".as_ptr()) as *const u8), (*(sfe_hw)).open_count);
 };
}
 };
            return (0 as i32);
        }
        mutex_unlock((((&raw mut (*(sfe_hw)).hw_mutex)) as *mut mutex));
        soc_info = (((&raw mut (*(sfe_hw)).soc_info)) as *mut cam_hw_soc_info);
        core_info = (((*(sfe_hw)).core_info) as *mut cam_sfe_hw_core_info);
        rc = cam_sfe_enable_soc_resources(soc_info);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_init_hw\0".as_ptr()) as *const u8), (69 as i32), ((b"Enable SOC failed\0".as_ptr()) as *const u8));
 };
            rc = ((14 as i32)).wrapping_neg();
            break '__lbl_deinit_hw;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_init_hw\0".as_ptr()) as *const u8), (74 as i32), ((b"SFE SOC resource enabled\0".as_ptr()) as *const u8));
 };
}
 };
        if (((*((*(core_info)).sfe_top)).hw_ops).init).is_some() {
            rc = ((((*((*(core_info)).sfe_top)).hw_ops).init).unwrap_unchecked())((*((*(core_info)).sfe_top)).top_priv, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_init_hw\0".as_ptr()) as *const u8), (79 as i32), ((b"Top init failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_deinit_hw;
            }
        }
        if (((*((*(core_info)).sfe_bus_wr)).hw_ops).init).is_some() {
            rc = ((((*((*(core_info)).sfe_bus_wr)).hw_ops).init).unwrap_unchecked())((*((*(core_info)).sfe_bus_wr)).bus_priv, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_init_hw\0".as_ptr()) as *const u8), (87 as i32), ((b"Bus WR init failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_deinit_hw;
            }
        }
        if (((*((*(core_info)).sfe_bus_rd)).hw_ops).init).is_some() {
            rc = ((((*((*(core_info)).sfe_bus_rd)).hw_ops).init).unwrap_unchecked())((*((*(core_info)).sfe_bus_rd)).bus_priv, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_init_hw\0".as_ptr()) as *const u8), (95 as i32), ((b"Bus RD init failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_deinit_hw;
            }
        }
        (*(sfe_hw)).hw_state = (((1 as i32)) as u32);
        return rc;
    } // label: deinit_hw
    cam_sfe_deinit_hw(hw_priv, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
    return rc;
    0 as i32
}

// source line 115
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sfe_deinit_hw(mut hw_priv: *mut core::ffi::c_void, mut deinit_hw_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut sfe_hw: *mut cam_hw_info = ((hw_priv) as *mut cam_hw_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut core_info: *mut cam_sfe_hw_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_hw_core_info);
    let mut rc: i32 = (0 as i32);
    if (!(!(hw_priv).is_null())) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_deinit_hw\0".as_ptr()) as *const u8), (124 as i32), ((b"Invalid arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(sfe_hw)).hw_mutex)) as *mut mutex));
    if (!(((*(sfe_hw)).open_count) != 0)) {
        mutex_unlock((((&raw mut (*(sfe_hw)).hw_mutex)) as *mut mutex));
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_deinit_hw\0".as_ptr()) as *const u8), (131 as i32), ((b"Unbalanced deinit\0".as_ptr()) as *const u8));
 };
        return ((14 as i32)).wrapping_neg();
    }
    { let __lp = ((&raw mut (*(sfe_hw)).open_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    if ((*(sfe_hw)).open_count) != 0 {
        mutex_unlock((((&raw mut (*(sfe_hw)).hw_mutex)) as *mut mutex));
        { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_deinit_hw\0".as_ptr()) as *const u8), (139 as i32), ((b"open_cnt non-zero: %d\0".as_ptr()) as *const u8), (*(sfe_hw)).open_count);
 };
}
 };
        return (0 as i32);
    }
    mutex_unlock((((&raw mut (*(sfe_hw)).hw_mutex)) as *mut mutex));
    soc_info = (((&raw mut (*(sfe_hw)).soc_info)) as *mut cam_hw_soc_info);
    core_info = (((*(sfe_hw)).core_info) as *mut cam_sfe_hw_core_info);
    if (((*((*(core_info)).sfe_bus_rd)).hw_ops).deinit).is_some() {
        rc = ((((*((*(core_info)).sfe_bus_rd)).hw_ops).deinit).unwrap_unchecked())((*((*(core_info)).sfe_bus_rd)).bus_priv, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_deinit_hw\0".as_ptr()) as *const u8), (150 as i32), ((b"Bus RD deinit failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
        }
    }
    if (((*((*(core_info)).sfe_bus_wr)).hw_ops).deinit).is_some() {
        rc = ((((*((*(core_info)).sfe_bus_wr)).hw_ops).deinit).unwrap_unchecked())((*((*(core_info)).sfe_bus_wr)).bus_priv, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_deinit_hw\0".as_ptr()) as *const u8), (156 as i32), ((b"Bus WR deinit failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
        }
    }
    if (((*((*(core_info)).sfe_top)).hw_ops).deinit).is_some() {
        rc = ((((*((*(core_info)).sfe_top)).hw_ops).deinit).unwrap_unchecked())((*((*(core_info)).sfe_top)).top_priv, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_deinit_hw\0".as_ptr()) as *const u8), (162 as i32), ((b"Top deinit failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_deinit_hw\0".as_ptr()) as *const u8), (166 as i32), ((b"Disable SFE SOC resource\0".as_ptr()) as *const u8));
 };
}
 };
    rc = cam_sfe_disable_soc_resources(soc_info);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_deinit_hw\0".as_ptr()) as *const u8), (169 as i32), ((b"Disable SOC failed\0".as_ptr()) as *const u8));
 };
    }
    (*(sfe_hw)).hw_state = (0 as u32);
    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_deinit_hw\0".as_ptr()) as *const u8), (173 as i32), ((b"SFE deinit done rc: %d\0".as_ptr()) as *const u8), rc);
 };
}
 };
    return rc;
}

// source line 177
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sfe_test_irq_line(mut hw_priv: *mut core::ffi::c_void) -> i32 {
    let mut sfe_hw: *mut cam_hw_info = ((hw_priv) as *mut cam_hw_info);
    let mut core_info: *mut cam_sfe_hw_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_hw_core_info);
    let mut rc: i32 = (0 as i32);
    let mut local_ret: i32 = 0 as i32;
    if (!(!(hw_priv).is_null())) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_test_irq_line\0".as_ptr()) as *const u8), (184 as i32), ((b"Invalid arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    core_info = (((*(sfe_hw)).core_info) as *mut cam_sfe_hw_core_info);
    local_ret = cam_sfe_init_hw(((sfe_hw) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
    if (local_ret) != 0 {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_test_irq_line\0".as_ptr()) as *const u8), (192 as i32), ((b"SFE:%d failed to init hw\0".as_ptr()) as *const u8), ((*(sfe_hw)).soc_info).index);
 };
        return local_ret;
    }
    local_ret = cam_irq_controller_test_irq_line((*(core_info)).sfe_irq_controller, ((b"SFE:%d\0".as_ptr()) as *const u8), ((*(sfe_hw)).soc_info).index);
    if (local_ret) != 0 {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_test_irq_line\0".as_ptr()) as *const u8), (199 as i32), ((b"failed to test SFE:%d\0".as_ptr()) as *const u8), ((*(sfe_hw)).soc_info).index);
 };
        rc = local_ret;
    }
    local_ret = cam_sfe_deinit_hw(((sfe_hw) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
    if (local_ret) != 0 {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_test_irq_line\0".as_ptr()) as *const u8), (205 as i32), ((b"SFE:%d failed to deinit hw\0".as_ptr()) as *const u8), ((*(sfe_hw)).soc_info).index);
 };
        return local_ret;
    }
    return rc;
}

// source line 212
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sfe_reserve(mut hw_priv: *mut core::ffi::c_void, mut reserve_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut core_info: *mut cam_sfe_hw_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_hw_core_info);
    let mut sfe_hw: *mut cam_hw_info = ((hw_priv) as *mut cam_hw_info);
    let mut acquire: *mut cam_sfe_acquire_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_acquire_args);
    let mut rc: i32 = ((19 as i32)).wrapping_neg();
    if (((((!(!(hw_priv).is_null()))) || ((!(!(reserve_args).is_null()))))) || (((((arg_size) as u64)) != ((88u64))))) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_reserve\0".as_ptr()) as *const u8), (221 as i32), ((b"Invalid input arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    core_info = (((*(sfe_hw)).core_info) as *mut cam_sfe_hw_core_info);
    acquire = ((reserve_args) as *mut cam_sfe_acquire_args);
    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_reserve\0".as_ptr()) as *const u8), (229 as i32), ((b"SFE acquire for res type: %d\0".as_ptr()) as *const u8), (*(acquire)).rsrc_type);
 };
}
 };
    mutex_lock((((&raw mut (*(sfe_hw)).hw_mutex)) as *mut mutex));
    if (((*(acquire)).rsrc_type) == ((((10 as i32)) as u32))) {
        rc = ((((*((*(core_info)).sfe_top)).hw_ops).reserve).unwrap_unchecked())((*((*(core_info)).sfe_top)).top_priv, reserve_args, arg_size);
    } else {
        if (((*(acquire)).rsrc_type) == ((((12 as i32)) as u32))) {
            rc = ((((*((*(core_info)).sfe_bus_wr)).hw_ops).reserve).unwrap_unchecked())((*((*(core_info)).sfe_bus_wr)).bus_priv, ((acquire) as *mut core::ffi::c_void), (((88u64)) as u32));
        } else {
            if (((*(acquire)).rsrc_type) == ((((11 as i32)) as u32))) {
                rc = ((((*((*(core_info)).sfe_bus_rd)).hw_ops).reserve).unwrap_unchecked())((*((*(core_info)).sfe_bus_rd)).bus_priv, ((acquire) as *mut core::ffi::c_void), (((88u64)) as u32));
            } else {
                { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_reserve\0".as_ptr()) as *const u8), (246 as i32), ((b"Invalid SFE res_type: %d\0".as_ptr()) as *const u8), (*(acquire)).rsrc_type);
 };
            }
        }
    }
    mutex_unlock((((&raw mut (*(sfe_hw)).hw_mutex)) as *mut mutex));
    return rc;
}

// source line 252
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sfe_release(mut hw_priv: *mut core::ffi::c_void, mut release_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut core_info: *mut cam_sfe_hw_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_hw_core_info);
    let mut sfe_hw: *mut cam_hw_info = ((hw_priv) as *mut cam_hw_info);
    let mut sfe_res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rc: i32 = ((19 as i32)).wrapping_neg();
    if (((((!(!(hw_priv).is_null()))) || ((!(!(release_args).is_null()))))) || (((((arg_size) as u64)) != ((152u64))))) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_release\0".as_ptr()) as *const u8), (261 as i32), ((b"Invalid input arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    core_info = (((*(sfe_hw)).core_info) as *mut cam_sfe_hw_core_info);
    sfe_res = ((release_args) as *mut cam_isp_resource_node);
    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_release\0".as_ptr()) as *const u8), (269 as i32), ((b"SFE release for res type: %d\0".as_ptr()) as *const u8), (*(sfe_res)).res_type);
 };
}
 };
    mutex_lock((((&raw mut (*(sfe_hw)).hw_mutex)) as *mut mutex));
    if (((*(sfe_res)).res_type) == ((((10 as i32)) as u32))) {
        rc = ((((*((*(core_info)).sfe_top)).hw_ops).release).unwrap_unchecked())((*((*(core_info)).sfe_top)).top_priv, ((sfe_res) as *mut core::ffi::c_void), (((152u64)) as u32));
    } else {
        if (((*(sfe_res)).res_type) == ((((12 as i32)) as u32))) {
            rc = ((((*((*(core_info)).sfe_bus_wr)).hw_ops).release).unwrap_unchecked())((*((*(core_info)).sfe_bus_wr)).bus_priv, ((sfe_res) as *mut core::ffi::c_void), (((152u64)) as u32));
        } else {
            if (((*(sfe_res)).res_type) == ((((11 as i32)) as u32))) {
                rc = ((((*((*(core_info)).sfe_bus_rd)).hw_ops).release).unwrap_unchecked())((*((*(core_info)).sfe_bus_rd)).bus_priv, ((sfe_res) as *mut core::ffi::c_void), (((152u64)) as u32));
            } else {
                { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_release\0".as_ptr()) as *const u8), (286 as i32), ((b"Invalid SFE res type: %d\0".as_ptr()) as *const u8), (*(sfe_res)).res_type);
 };
            }
        }
    }
    mutex_unlock((((&raw mut (*(sfe_hw)).hw_mutex)) as *mut mutex));
    return rc;
}

// source line 292
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sfe_start(mut hw_priv: *mut core::ffi::c_void, mut start_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut core_info: *mut cam_sfe_hw_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_hw_core_info);
    let mut sfe_hw: *mut cam_hw_info = ((hw_priv) as *mut cam_hw_info);
    let mut sfe_res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rc: i32 = 0 as i32;
    if (((((!(!(hw_priv).is_null()))) || ((!(!(start_args).is_null()))))) || (((((arg_size) as u64)) != ((152u64))))) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_start\0".as_ptr()) as *const u8), (301 as i32), ((b"Invalid input arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    core_info = (((*(sfe_hw)).core_info) as *mut cam_sfe_hw_core_info);
    sfe_res = ((start_args) as *mut cam_isp_resource_node);
    (*(core_info)).tasklet_info = (*(sfe_res)).tasklet_info;
    mutex_lock((((&raw mut (*(sfe_hw)).hw_mutex)) as *mut mutex));
    if (((*(sfe_res)).res_type) == ((((10 as i32)) as u32))) {
        rc = ((((*((*(core_info)).sfe_top)).hw_ops).start).unwrap_unchecked())((*((*(core_info)).sfe_top)).top_priv, ((sfe_res) as *mut core::ffi::c_void), (((152u64)) as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_start\0".as_ptr()) as *const u8), (315 as i32), ((b"Failed to start SFE IN rc: %d\0".as_ptr()) as *const u8), rc);
 };
        }
    } else {
        if (((*(sfe_res)).res_type) == ((((12 as i32)) as u32))) {
            rc = ((((*((*(core_info)).sfe_bus_wr)).hw_ops).start).unwrap_unchecked())(((sfe_res) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_start\0".as_ptr()) as *const u8), (320 as i32), ((b"Failed to start SFE BUS WR rc: %d\0".as_ptr()) as *const u8), rc);
 };
            }
        } else {
            if (((*(sfe_res)).res_type) == ((((11 as i32)) as u32))) {
                rc = ((((*((*(core_info)).sfe_bus_rd)).hw_ops).start).unwrap_unchecked())(((sfe_res) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_start\0".as_ptr()) as *const u8), (326 as i32), ((b"Failed to start SFE BUS RD rc: %d\0".as_ptr()) as *const u8), rc);
 };
                }
            } else {
                { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_start\0".as_ptr()) as *const u8), (329 as i32), ((b"Invalid SFE res type:%d\0".as_ptr()) as *const u8), (*(sfe_res)).res_type);
 };
                rc = ((22 as i32)).wrapping_neg();
            }
        }
    }
    mutex_unlock((((&raw mut (*(sfe_hw)).hw_mutex)) as *mut mutex));
    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_start\0".as_ptr()) as *const u8), (337 as i32), ((b"Start for SFE res type: %u res id: %u res_state: %d rc: %d\0".as_ptr()) as *const u8), (*(sfe_res)).res_type, (*(sfe_res)).res_id, (*(sfe_res)).res_state, rc);
 };
}
 };
    return rc;
}

// source line 341
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sfe_stop(mut hw_priv: *mut core::ffi::c_void, mut stop_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut core_info: *mut cam_sfe_hw_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_hw_core_info);
    let mut sfe_hw: *mut cam_hw_info = ((hw_priv) as *mut cam_hw_info);
    let mut sfe_res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    if (((((!(!(hw_priv).is_null()))) || ((!(!(stop_args).is_null()))))) || (((((arg_size) as u64)) != ((152u64))))) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_stop\0".as_ptr()) as *const u8), (350 as i32), ((b"Invalid input arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    core_info = (((*(sfe_hw)).core_info) as *mut cam_sfe_hw_core_info);
    sfe_res = ((stop_args) as *mut cam_isp_resource_node);
    mutex_lock((((&raw mut (*(sfe_hw)).hw_mutex)) as *mut mutex));
    if (((*(sfe_res)).res_type) == ((((10 as i32)) as u32))) {
        rc = ((((*((*(core_info)).sfe_top)).hw_ops).stop).unwrap_unchecked())((*((*(core_info)).sfe_top)).top_priv, ((sfe_res) as *mut core::ffi::c_void), (((152u64)) as u32));
    } else {
        if (((*(sfe_res)).res_type) == ((((12 as i32)) as u32))) {
            rc = ((((*((*(core_info)).sfe_bus_wr)).hw_ops).stop).unwrap_unchecked())(((sfe_res) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
        } else {
            if (((*(sfe_res)).res_type) == ((((11 as i32)) as u32))) {
                rc = ((((*((*(core_info)).sfe_bus_rd)).hw_ops).stop).unwrap_unchecked())(((sfe_res) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
            } else {
                { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_stop\0".as_ptr()) as *const u8), (367 as i32), ((b"Invalid SFE res type: %d\0".as_ptr()) as *const u8), (*(sfe_res)).res_type);
 };
            }
        }
    }
    mutex_unlock((((&raw mut (*(sfe_hw)).hw_mutex)) as *mut mutex));
    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_stop\0".as_ptr()) as *const u8), (373 as i32), ((b"Stop for SFE res type: %u res id: %u res_state: %d rc: %d\0".as_ptr()) as *const u8), (*(sfe_res)).res_type, (*(sfe_res)).res_id, (*(sfe_res)).res_state, rc);
 };
}
 };
    return rc;
}

// source line 378
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sfe_process_cmd(mut hw_priv: *mut core::ffi::c_void, mut cmd_type: u32, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut sfe_hw: *mut cam_hw_info = ((hw_priv) as *mut cam_hw_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut core_info: *mut cam_sfe_hw_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_hw_core_info);
    let mut rc: i32 = (0 as i32);
    if (!(!(hw_priv).is_null())) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_process_cmd\0".as_ptr()) as *const u8), (387 as i32), ((b"Invalid arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    soc_info = (((&raw mut (*(sfe_hw)).soc_info)) as *mut cam_hw_soc_info);
    core_info = (((*(sfe_hw)).core_info) as *mut cam_sfe_hw_core_info);
    let __kf_sw_s_1: usize = match ((cmd_type) as i128) {
        0 => 0,
        9 => 1,
        11 => 2,
        12 => 3,
        25 => 4,
        57 => 5,
        65 => 6,
        13 => 7,
        1 => 8,
        55 => 9,
        4 => 10,
        8 => 11,
        26 => 12,
        6 => 13,
        61 => 14,
        63 => 15,
        69 => 16,
        70 => 17,
        37 => 18,
        83 => 19,
        5 => 20,
        2 => 21,
        56 => 22,
        23 => 23,
        62 => 24,
        64 => 25,
        7 => 26,
        35 => 27,
        43 => 28,
        38 => 29,
        17 => 30,
        76 => 31,
        77 => 32,
        44 => 33,
        30 => 34,
        _ => 35,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 7 {
            rc = ((((*((*(core_info)).sfe_top)).hw_ops).process_cmd).unwrap_unchecked())((*((*(core_info)).sfe_top)).top_priv, cmd_type, cmd_args, arg_size);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 19 {
            rc = ((((*((*(core_info)).sfe_bus_wr)).hw_ops).process_cmd).unwrap_unchecked())((*((*(core_info)).sfe_bus_wr)).bus_priv, cmd_type, cmd_args, arg_size);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 26 {
            rc = ((((*((*(core_info)).sfe_bus_rd)).hw_ops).process_cmd).unwrap_unchecked())((*((*(core_info)).sfe_bus_rd)).bus_priv, cmd_type, cmd_args, arg_size);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 27 {
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 28 {
            ((((*((*(core_info)).sfe_top)).hw_ops).process_cmd).unwrap_unchecked())((*((*(core_info)).sfe_top)).top_priv, cmd_type, cmd_args, arg_size);
        }
        if __kf_sw_s_1 <= 32 {
            ((((*((*(core_info)).sfe_bus_wr)).hw_ops).process_cmd).unwrap_unchecked())((*((*(core_info)).sfe_bus_wr)).bus_priv, cmd_type, cmd_args, arg_size);
            ((((*((*(core_info)).sfe_bus_rd)).hw_ops).process_cmd).unwrap_unchecked())((*((*(core_info)).sfe_bus_rd)).bus_priv, cmd_type, cmd_args, arg_size);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 33 {
            ((((*((*(core_info)).sfe_top)).hw_ops).process_cmd).unwrap_unchecked())((*((*(core_info)).sfe_top)).top_priv, cmd_type, cmd_args, arg_size);
            ((((*((*(core_info)).sfe_bus_wr)).hw_ops).process_cmd).unwrap_unchecked())((*((*(core_info)).sfe_bus_wr)).bus_priv, cmd_type, cmd_args, arg_size);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 34 {
            (*(((cmd_args) as *mut *mut cam_hw_soc_info))) = soc_info;
            rc = (0 as i32);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 35 {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_process_cmd\0".as_ptr()) as *const u8), (473 as i32), ((b"Invalid cmd type: %d\0".as_ptr()) as *const u8), cmd_type);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        }
    }
    return rc;
}

// source line 481
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sfe_irq(mut irq_num: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut sfe_hw: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut core_info: *mut cam_sfe_hw_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_hw_core_info);
    if (!(!(data).is_null())) {
        return (0 as u32);
    }
    sfe_hw = ((data) as *mut cam_hw_info);
    core_info = (((*(sfe_hw)).core_info) as *mut cam_sfe_hw_core_info);
    return cam_irq_controller_handle_irq(irq_num, (*(core_info)).sfe_irq_controller, (0 as i32));
}

// source line 496
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sfe_core_init(mut core_info: *mut cam_sfe_hw_core_info, mut soc_info: *mut cam_hw_soc_info, mut hw_intf: *mut cam_hw_intf, mut sfe_hw_info: *mut cam_sfe_hw_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_deinit_controller: {
        '__lbl_deinit_top: {
            '__lbl_deinit_bus_wr: {
                rc = ((22 as i32)).wrapping_neg();
                rc = cam_irq_controller_init((((&raw const (drv_name))) as *const u8), (if (((!(!(soc_info).is_null()))) || ((((0 as u32)) >= ((*(soc_info)).num_reg_map)))) { (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void) } else { ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base }), (*(sfe_hw_info)).irq_reg_info, (((&raw mut (*(core_info)).sfe_irq_controller)) as *mut *mut core::ffi::c_void));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_core_init\0".as_ptr()) as *const u8), (508 as i32), ((b"SFE irq controller init failed\0".as_ptr()) as *const u8));
 };
                    return rc;
                }
                rc = cam_sfe_top_init((*(sfe_hw_info)).top_version, soc_info, hw_intf, (*(sfe_hw_info)).top_hw_info, (*(core_info)).sfe_irq_controller, (((&raw mut (*(core_info)).sfe_top)) as *mut *mut cam_sfe_top));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_core_init\0".as_ptr()) as *const u8), (516 as i32), ((b"SFE top init failed rc: %d\0".as_ptr()) as *const u8), rc);
 };
                    break '__lbl_deinit_controller;
                }
                rc = cam_sfe_bus_init((*(sfe_hw_info)).bus_wr_version, (0 as i32), soc_info, hw_intf, (*(sfe_hw_info)).bus_wr_hw_info, (*(core_info)).sfe_irq_controller, (((&raw mut (*(core_info)).sfe_bus_wr)) as *mut *mut cam_sfe_bus));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_core_init\0".as_ptr()) as *const u8), (525 as i32), ((b"SFE bus wr init failed rc: %d\0".as_ptr()) as *const u8), rc);
 };
                    break '__lbl_deinit_top;
                }
                rc = cam_sfe_bus_init((*(sfe_hw_info)).bus_rd_version, (1 as i32), soc_info, hw_intf, (*(sfe_hw_info)).bus_rd_hw_info, (*(core_info)).sfe_irq_controller, (((&raw mut (*(core_info)).sfe_bus_rd)) as *mut *mut cam_sfe_bus));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_core_init\0".as_ptr()) as *const u8), (534 as i32), ((b"SFE bus rd init failed rc: %d\0".as_ptr()) as *const u8), rc);
 };
                    break '__lbl_deinit_bus_wr;
                }
                {
                    spinlock_check((((&raw mut (*(core_info)).spin_lock)) as *mut spinlock));
                    (*((((&raw mut (*(core_info)).spin_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                }
                { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_core_init\0".as_ptr()) as *const u8), (540 as i32), ((b"SFE device [%u] INIT success\0".as_ptr()) as *const u8), (*(hw_intf)).hw_idx);
 };
}
 };
                return rc;
            } // label: deinit_bus_wr
            cam_sfe_bus_deinit((*(sfe_hw_info)).bus_wr_version, (0 as i32), (((&raw mut (*(core_info)).sfe_bus_wr)) as *mut *mut cam_sfe_bus));
        } // label: deinit_top
        cam_sfe_top_deinit((*(sfe_hw_info)).top_version, (((&raw mut (*(core_info)).sfe_top)) as *mut *mut cam_sfe_top));
    } // label: deinit_controller
    if (cam_irq_controller_deinit((((&raw mut (*(core_info)).sfe_irq_controller)) as *mut *mut core::ffi::c_void))) != 0 {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_core_init\0".as_ptr()) as *const u8), (552 as i32), ((b"Error cam_irq_controller_deinit failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
    0 as i32
}

// source line 557
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sfe_core_deinit(mut core_info: *mut cam_sfe_hw_core_info, mut sfe_hw_info: *mut cam_sfe_hw_info) -> i32 {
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
    rc = cam_sfe_bus_deinit((*(sfe_hw_info)).bus_rd_version, (1 as i32), (((&raw mut (*(core_info)).sfe_bus_rd)) as *mut *mut cam_sfe_bus));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_core_deinit\0".as_ptr()) as *const u8), (570 as i32), ((b"SFE bus rd deinit failed rc: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    rc = cam_sfe_bus_deinit((*(sfe_hw_info)).bus_wr_version, (0 as i32), (((&raw mut (*(core_info)).sfe_bus_wr)) as *mut *mut cam_sfe_bus));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_core_deinit\0".as_ptr()) as *const u8), (576 as i32), ((b"SFE bus wr deinit failed rc: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    rc = cam_sfe_top_deinit((*(sfe_hw_info)).top_version, (((&raw mut (*(core_info)).sfe_top)) as *mut *mut cam_sfe_top));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_core_deinit\0".as_ptr()) as *const u8), (582 as i32), ((b"SFE top deinit failed rc: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    rc = cam_irq_controller_deinit((((&raw mut (*(core_info)).sfe_irq_controller)) as *mut *mut core::ffi::c_void));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_core_deinit\0".as_ptr()) as *const u8), (587 as i32), ((b"Error cam_irq_controller_deinit failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
    }
    spin_unlock_irqrestore((((&raw mut (*(core_info)).spin_lock)) as *mut spinlock), flags);
    return rc;
}

