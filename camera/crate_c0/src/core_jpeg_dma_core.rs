// ===========================================================================
// LAYER 1: Module Core Logic — jpeg_dma_core
// Source: qcom/opensource/camera-kernel/drivers/cam_jpeg/jpeg_hw/jpeg_dma_hw/jpeg_dma_core.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 37
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_jpeg_dma_init_hw(mut device_priv: *mut core::ffi::c_void, mut init_hw_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut jpeg_dma_dev: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut core_info: *mut cam_jpeg_dma_device_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_dma_device_core_info);
    let mut ahb_vote: cam_ahb_vote = core::mem::zeroed::<cam_ahb_vote>();
    let mut axi_vote: cam_axi_vote = core::mem::zeroed::<cam_axi_vote>();
    let mut rc: i32 = 0 as i32;
    '__lbl_cpas_failed: {
        '__lbl_soc_failed: {
            jpeg_dma_dev = ((device_priv) as *mut cam_hw_info);
            soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
            core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_dma_device_core_info);
            axi_vote = { let mut __init: cam_axi_vote = core::mem::zeroed();
__init.num_paths = (0 as u32);
__init };
            if (!(!(device_priv).is_null())) {
                { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dma_init_hw\0".as_ptr()) as *const u8), (48 as i32), ((b"Invalid cam_dev_info\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            soc_info = (((&raw mut (*(jpeg_dma_dev)).soc_info)) as *mut cam_hw_soc_info);
            core_info = (((*(jpeg_dma_dev)).core_info) as *mut cam_jpeg_dma_device_core_info);
            if (((!(!(soc_info).is_null()))) || ((!(!(core_info).is_null())))) {
                { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dma_init_hw\0".as_ptr()) as *const u8), (58 as i32), ((b"soc_info = %pK core_info = %pK\0".as_ptr()) as *const u8), soc_info, core_info);
 };
                return ((22 as i32)).wrapping_neg();
            }
            mutex_lock((((&raw mut (*(core_info)).core_mutex)) as *mut mutex));
            if (({ let __lp = ((&raw mut (*(core_info)).ref_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv }) > ((1 as i32))) {
                mutex_unlock((((&raw mut (*(core_info)).core_mutex)) as *mut mutex));
                return (0 as i32);
            }
            (ahb_vote).r#type = (0 as u32);
            ((ahb_vote).vote).level = (((2 as i32)) as u32);
            (axi_vote).num_paths = (((2 as i32)) as u32);
            ((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).path_data_type = (((256 as i32)) as u32);
            ((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).transac_type = (0 as u32);
            ((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).camnoc_bw = (((640000000 as i32)) as u64);
            ((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).mnoc_ab_bw = (((640000000 as i32)) as u64);
            ((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).mnoc_ib_bw = (((640000000 as i32)) as u64);
            ((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((1 as i32)) as isize))).path_data_type = (((256 as i32)) as u32);
            ((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((1 as i32)) as isize))).transac_type = (((1 as i32)) as u32);
            ((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((1 as i32)) as isize))).camnoc_bw = (((640000000 as i32)) as u64);
            ((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((1 as i32)) as isize))).mnoc_ab_bw = (((640000000 as i32)) as u64);
            ((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((1 as i32)) as isize))).mnoc_ib_bw = (((640000000 as i32)) as u64);
            rc = cam_cpas_start((*(core_info)).cpas_handle, (((&raw mut (ahb_vote))) as *mut cam_ahb_vote), (((&raw mut (axi_vote))) as *mut cam_axi_vote));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dma_init_hw\0".as_ptr()) as *const u8), (86 as i32), ((b"cpass start failed: %d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_cpas_failed;
            }
            rc = cam_jpeg_dma_enable_soc_resources(soc_info);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dma_init_hw\0".as_ptr()) as *const u8), (92 as i32), ((b"soc enable is failed %d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_soc_failed;
            }
            mutex_unlock((((&raw mut (*(core_info)).core_mutex)) as *mut mutex));
            return (0 as i32);
        } // label: soc_failed
        cam_cpas_stop((*(core_info)).cpas_handle);
    } // label: cpas_failed
    { let __lp = ((&raw mut (*(core_info)).ref_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv };
    mutex_unlock((((&raw mut (*(core_info)).core_mutex)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 109
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_jpeg_dma_deinit_hw(mut device_priv: *mut core::ffi::c_void, mut init_hw_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut jpeg_dma_dev: *mut cam_hw_info = ((device_priv) as *mut cam_hw_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut core_info: *mut cam_jpeg_dma_device_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_dma_device_core_info);
    let mut rc: i32 = 0 as i32;
    if (!(!(device_priv).is_null())) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dma_deinit_hw\0".as_ptr()) as *const u8), (118 as i32), ((b"Invalid cam_dev_info\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    soc_info = (((&raw mut (*(jpeg_dma_dev)).soc_info)) as *mut cam_hw_soc_info);
    core_info = (((*(jpeg_dma_dev)).core_info) as *mut cam_jpeg_dma_device_core_info);
    if (((!(!(soc_info).is_null()))) || ((!(!(core_info).is_null())))) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dma_deinit_hw\0".as_ptr()) as *const u8), (127 as i32), ((b"soc_info = %pK core_info = %pK\0".as_ptr()) as *const u8), soc_info, core_info);
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(core_info)).core_mutex)) as *mut mutex));
    if (({ let __lp = ((&raw mut (*(core_info)).ref_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv }) > ((0 as i32))) {
        mutex_unlock((((&raw mut (*(core_info)).core_mutex)) as *mut mutex));
        return (0 as i32);
    }
    if (((*(core_info)).ref_count) < ((0 as i32))) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dma_deinit_hw\0".as_ptr()) as *const u8), (138 as i32), ((b"ref cnt %d\0".as_ptr()) as *const u8), (*(core_info)).ref_count);
 };
        (*(core_info)).ref_count = (0 as i32);
        mutex_unlock((((&raw mut (*(core_info)).core_mutex)) as *mut mutex));
        return ((14 as i32)).wrapping_neg();
    }
    rc = cam_jpeg_dma_disable_soc_resources(soc_info);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dma_deinit_hw\0".as_ptr()) as *const u8), (146 as i32), ((b"soc disable failed %d\0".as_ptr()) as *const u8), rc);
 };
    }
    rc = cam_cpas_stop((*(core_info)).cpas_handle);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dma_deinit_hw\0".as_ptr()) as *const u8), (150 as i32), ((b"cpas stop failed: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    mutex_unlock((((&raw mut (*(core_info)).core_mutex)) as *mut mutex));
    return (0 as i32);
}

// source line 157
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_jpeg_dma_irq(mut irq_num: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut jpeg_dma_dev: *mut cam_hw_info = ((data) as *mut cam_hw_info);
    let mut core_info: *mut cam_jpeg_dma_device_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_dma_device_core_info);
    let mut irq_status: u32 = (0 as u32);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut hw_info: *mut cam_jpeg_dma_device_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_dma_device_hw_info);
    let mut mem_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(jpeg_dma_dev).is_null())) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dma_irq\0".as_ptr()) as *const u8), (167 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
        return (((1 as i32)) as u32);
    }
    soc_info = (((&raw mut (*(jpeg_dma_dev)).soc_info)) as *mut cam_hw_soc_info);
    core_info = (((*(jpeg_dma_dev)).core_info) as *mut cam_jpeg_dma_device_core_info);
    hw_info = (*(core_info)).jpeg_dma_hw_info;
    mem_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    irq_status = cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset((((*((*(core_info)).jpeg_dma_hw_info)).reg_offset).int_status) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb(irq_status, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset((((*((*(core_info)).jpeg_dma_hw_info)).reg_offset).int_clr) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_dma_irq\0".as_ptr()) as *const u8), (182 as i32), ((b"irq_num: %d  irq_status: 0x%x , core_state: %d\0".as_ptr()) as *const u8), irq_num, irq_status, (*(core_info)).core_state);
 };
}
 };
    if (((irq_status) & (((*(hw_info)).int_status).framedone))) != 0 {
        spin_lock((((&raw mut (*(jpeg_dma_dev)).hw_lock)) as *mut spinlock));
        if (((*(core_info)).core_state) == ((((1 as i32)) as u32))) {
            { cam_print_log((2 as i32), (9 as i32), (0 as i32), ((b"cam_jpeg_dma_irq\0".as_ptr()) as *const u8), (186 as i32), ((b"DMA FrameDone IRQ\0".as_ptr()) as *const u8));
 };
            { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_dma_irq\0".as_ptr()) as *const u8), (187 as i32), ((b"frane_done\0".as_ptr()) as *const u8));
 };
}
 };
            (*(core_info)).core_state = (((4 as i32)) as u32);
            cam_io_w_mb(((*(hw_info)).reg_val).reset_cmd, (((mem_base) as *mut u8).wrapping_offset((((*(hw_info)).reg_offset).reset_cmd) as isize) as *mut core::ffi::c_void));
        } else {
            { cam_print_log((3 as i32), (9 as i32), (2 as i32), ((b"cam_jpeg_dma_irq\0".as_ptr()) as *const u8), (192 as i32), ((b"unexpected frame done \0".as_ptr()) as *const u8));
 };
            (*(core_info)).core_state = (0 as u32);
        }
        spin_unlock((((&raw mut (*(jpeg_dma_dev)).hw_lock)) as *mut spinlock));
    }
    if (((irq_status) & (((*(hw_info)).int_status).resetdone))) != 0 {
        spin_lock((((&raw mut (*(jpeg_dma_dev)).hw_lock)) as *mut spinlock));
        if (((*(core_info)).core_state) == ((((2 as i32)) as u32))) {
            (*(core_info)).core_state = (((1 as i32)) as u32);
            complete((((&raw mut (*(jpeg_dma_dev)).hw_complete)) as *mut completion));
            { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_dma_irq\0".as_ptr()) as *const u8), (204 as i32), ((b"JPEG DMA %s reset done\0".as_ptr()) as *const u8), ((*(jpeg_dma_dev)).soc_info).dev_name);
 };
}
 };
        } else {
            if (((*(core_info)).core_state) == ((((4 as i32)) as u32))) {
                if (((*(core_info)).irq_cb).jpeg_hw_mgr_cb).is_some() {
                    ((((*(core_info)).irq_cb).jpeg_hw_mgr_cb).unwrap_unchecked())(irq_status, (1 as i32), (((((&raw mut ((*(core_info)).irq_cb).irq_cb_data)) as *mut cam_jpeg_irq_cb_data)) as *mut core::ffi::c_void));
                } else {
                    { cam_print_log((3 as i32), (9 as i32), (2 as i32), ((b"cam_jpeg_dma_irq\0".as_ptr()) as *const u8), (210 as i32), ((b"unexpected frame done\0".as_ptr()) as *const u8));
 };
                }
                (*(core_info)).core_state = (0 as u32);
            } else {
                { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dma_irq\0".as_ptr()) as *const u8), (214 as i32), ((b"unexpected reset irq\0".as_ptr()) as *const u8));
 };
            }
        }
        spin_unlock((((&raw mut (*(jpeg_dma_dev)).hw_lock)) as *mut spinlock));
    }
    if (((irq_status) & (((*(hw_info)).int_status).stopdone))) != 0 {
        spin_lock((((&raw mut (*(jpeg_dma_dev)).hw_lock)) as *mut spinlock));
        if (((*(core_info)).core_state) == ((((3 as i32)) as u32))) {
            (*(core_info)).core_state = (0 as u32);
            complete((((&raw mut (*(jpeg_dma_dev)).hw_complete)) as *mut completion));
            if (((*(core_info)).irq_cb).jpeg_hw_mgr_cb).is_some() {
                ((((*(core_info)).irq_cb).jpeg_hw_mgr_cb).unwrap_unchecked())(irq_status, (0 as i32), (((((&raw mut ((*(core_info)).irq_cb).irq_cb_data)) as *mut cam_jpeg_irq_cb_data)) as *mut core::ffi::c_void));
            }
        } else {
            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dma_irq\0".as_ptr()) as *const u8), (229 as i32), ((b"unexpected abort irq\0".as_ptr()) as *const u8));
 };
        }
        spin_unlock((((&raw mut (*(jpeg_dma_dev)).hw_lock)) as *mut spinlock));
    }
    return (((1 as i32)) as u32);
}

// source line 237
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_jpeg_dma_reset_hw(mut data: *mut core::ffi::c_void, mut start_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut jpeg_dma_dev: *mut cam_hw_info = ((data) as *mut cam_hw_info);
    let mut core_info: *mut cam_jpeg_dma_device_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_dma_device_core_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut hw_info: *mut cam_jpeg_dma_device_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_dma_device_hw_info);
    let mut mem_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut rem_jiffies: u64 = 0 as u64;
    let mut rc: i32 = (0 as i32);
    if (!(!(jpeg_dma_dev).is_null())) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dma_reset_hw\0".as_ptr()) as *const u8), (249 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    soc_info = (((&raw mut (*(jpeg_dma_dev)).soc_info)) as *mut cam_hw_soc_info);
    core_info = (((*(jpeg_dma_dev)).core_info) as *mut cam_jpeg_dma_device_core_info);
    hw_info = (*(core_info)).jpeg_dma_hw_info;
    mem_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    mutex_lock((((&raw mut (*(core_info)).core_mutex)) as *mut mutex));
    spin_lock((((&raw mut (*(jpeg_dma_dev)).hw_lock)) as *mut spinlock));
    if (((*(core_info)).core_state) == ((((2 as i32)) as u32))) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dma_reset_hw\0".as_ptr()) as *const u8), (262 as i32), ((b"dma alrady resetting\0".as_ptr()) as *const u8));
 };
        spin_unlock((((&raw mut (*(jpeg_dma_dev)).hw_lock)) as *mut spinlock));
        mutex_unlock((((&raw mut (*(core_info)).core_mutex)) as *mut mutex));
        return (0 as i32);
    }
    reinit_completion((((&raw mut (*(jpeg_dma_dev)).hw_complete)) as *mut completion));
    (*(core_info)).core_state = (((2 as i32)) as u32);
    spin_unlock((((&raw mut (*(jpeg_dma_dev)).hw_lock)) as *mut spinlock));
    cam_io_w_mb(((*(hw_info)).reg_val).int_mask_disable_all, (((mem_base) as *mut u8).wrapping_offset((((*(hw_info)).reg_offset).int_mask) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb(((*(hw_info)).reg_val).int_clr_clearall, (((mem_base) as *mut u8).wrapping_offset((((*(hw_info)).reg_offset).int_clr) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb(((*(hw_info)).reg_val).int_mask_enable_all, (((mem_base) as *mut u8).wrapping_offset((((*(hw_info)).reg_offset).int_mask) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb(((*(hw_info)).reg_val).reset_cmd, (((mem_base) as *mut u8).wrapping_offset((((*(hw_info)).reg_offset).reset_cmd) as isize) as *mut core::ffi::c_void));
    rem_jiffies = cam_common_wait_for_completion_timeout((((&raw mut (*(jpeg_dma_dev)).hw_complete)) as *mut completion), msecs_to_jiffies((((500 as i32)) as u32)));
    if (!((rem_jiffies) != 0)) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dma_reset_hw\0".as_ptr()) as *const u8), (286 as i32), ((b"dma error Reset Timeout\0".as_ptr()) as *const u8));
 };
        (*(core_info)).core_state = (0 as u32);
        rc = ((110 as i32)).wrapping_neg();
    }
    mutex_unlock((((&raw mut (*(core_info)).core_mutex)) as *mut mutex));
    return rc;
}

// source line 295
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_jpeg_dma_test_irq_line(mut data: *mut core::ffi::c_void) -> i32 {
    let mut jpeg_dma_dev: *mut cam_hw_info = ((data) as *mut cam_hw_info);
    let mut rc: i32 = 0 as i32;
    if (!(!(data).is_null())) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dma_test_irq_line\0".as_ptr()) as *const u8), (301 as i32), ((b"invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_jpeg_dma_init_hw(data, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dma_test_irq_line\0".as_ptr()) as *const u8), (307 as i32), ((b"failed to init hw (rc=%d)\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    rc = cam_jpeg_dma_reset_hw(data, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dma_test_irq_line\0".as_ptr()) as *const u8), (313 as i32), ((b"failed to trigger reset irq (rc=%d)\0".as_ptr()) as *const u8), rc);
 };
    } else {
        { cam_print_log((3 as i32), (9 as i32), (3 as i32), ((b"cam_jpeg_dma_test_irq_line\0".as_ptr()) as *const u8), (316 as i32), ((b"verified JPEG DMA (%s) IRQ line\0".as_ptr()) as *const u8), ((*(jpeg_dma_dev)).soc_info).dev_name);
 };
    }
    rc = cam_jpeg_dma_deinit_hw(data, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dma_test_irq_line\0".as_ptr()) as *const u8), (320 as i32), ((b"failed to de-init hw (rc=%d)\0".as_ptr()) as *const u8), rc);
 };
    }
    return (0 as i32);
}

// source line 325
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_jpeg_dma_start_hw(mut data: *mut core::ffi::c_void, mut start_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut jpeg_dma_dev: *mut cam_hw_info = ((data) as *mut cam_hw_info);
    let mut core_info: *mut cam_jpeg_dma_device_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_dma_device_core_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut hw_info: *mut cam_jpeg_dma_device_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_dma_device_hw_info);
    let mut mem_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(jpeg_dma_dev).is_null())) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dma_start_hw\0".as_ptr()) as *const u8), (335 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    soc_info = (((&raw mut (*(jpeg_dma_dev)).soc_info)) as *mut cam_hw_soc_info);
    core_info = (((*(jpeg_dma_dev)).core_info) as *mut cam_jpeg_dma_device_core_info);
    hw_info = (*(core_info)).jpeg_dma_hw_info;
    mem_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    if (((*(core_info)).core_state) != ((((1 as i32)) as u32))) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dma_start_hw\0".as_ptr()) as *const u8), (346 as i32), ((b"Error not ready\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_dma_start_hw\0".as_ptr()) as *const u8), (350 as i32), ((b"Starting DMA\0".as_ptr()) as *const u8));
 };
}
 };
    cam_io_w_mb((((1537 as i32)) as u32), (((mem_base) as *mut u8).wrapping_offset((((*(hw_info)).reg_offset).int_mask) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb(((*(hw_info)).reg_val).hw_cmd_start, (((mem_base) as *mut u8).wrapping_offset((((*(hw_info)).reg_offset).hw_cmd) as isize) as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 359
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_jpeg_dma_stop_hw(mut data: *mut core::ffi::c_void, mut stop_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut jpeg_dma_dev: *mut cam_hw_info = ((data) as *mut cam_hw_info);
    let mut core_info: *mut cam_jpeg_dma_device_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_dma_device_core_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut hw_info: *mut cam_jpeg_dma_device_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_dma_device_hw_info);
    let mut mem_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut rem_jiffies: u64 = 0 as u64;
    if (!(!(jpeg_dma_dev).is_null())) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dma_stop_hw\0".as_ptr()) as *const u8), (370 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    soc_info = (((&raw mut (*(jpeg_dma_dev)).soc_info)) as *mut cam_hw_soc_info);
    core_info = (((*(jpeg_dma_dev)).core_info) as *mut cam_jpeg_dma_device_core_info);
    hw_info = (*(core_info)).jpeg_dma_hw_info;
    mem_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    mutex_lock((((&raw mut (*(core_info)).core_mutex)) as *mut mutex));
    spin_lock((((&raw mut (*(jpeg_dma_dev)).hw_lock)) as *mut spinlock));
    if (((*(core_info)).core_state) == ((((3 as i32)) as u32))) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dma_stop_hw\0".as_ptr()) as *const u8), (382 as i32), ((b"alrady stopping\0".as_ptr()) as *const u8));
 };
        spin_unlock((((&raw mut (*(jpeg_dma_dev)).hw_lock)) as *mut spinlock));
        mutex_unlock((((&raw mut (*(core_info)).core_mutex)) as *mut mutex));
        return (0 as i32);
    }
    reinit_completion((((&raw mut (*(jpeg_dma_dev)).hw_complete)) as *mut completion));
    (*(core_info)).core_state = (((3 as i32)) as u32);
    spin_unlock((((&raw mut (*(jpeg_dma_dev)).hw_lock)) as *mut spinlock));
    cam_io_w_mb(((*(hw_info)).reg_val).hw_cmd_stop, (((mem_base) as *mut u8).wrapping_offset((((*(hw_info)).reg_offset).hw_cmd) as isize) as *mut core::ffi::c_void));
    rem_jiffies = cam_common_wait_for_completion_timeout((((&raw mut (*(jpeg_dma_dev)).hw_complete)) as *mut completion), msecs_to_jiffies((((500 as i32)) as u32)));
    if (!((rem_jiffies) != 0)) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dma_stop_hw\0".as_ptr()) as *const u8), (399 as i32), ((b"error Reset Timeout\0".as_ptr()) as *const u8));
 };
        (*(core_info)).core_state = (0 as u32);
    }
    mutex_unlock((((&raw mut (*(core_info)).core_mutex)) as *mut mutex));
    return (0 as i32);
}

// source line 407
unsafe extern "C" fn cam_jpeg_dma_mini_dump(mut dev: *mut cam_hw_info, mut args: *mut core::ffi::c_void) -> i32 {
    let mut md: *mut cam_jpeg_mini_dump_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_mini_dump_core_info);
    let mut hw_info: *mut cam_jpeg_dma_device_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_dma_device_hw_info);
    let mut core_info: *mut cam_jpeg_dma_device_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_dma_device_core_info);
    if (((!(!(dev).is_null()))) || ((!(!(args).is_null())))) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dma_mini_dump\0".as_ptr()) as *const u8), (414 as i32), ((b"Invalid params dev %pK args %pK\0".as_ptr()) as *const u8), dev, args);
 };
        return ((22 as i32)).wrapping_neg();
    }
    core_info = (((*(dev)).core_info) as *mut cam_jpeg_dma_device_core_info);
    hw_info = (*(core_info)).jpeg_dma_hw_info;
    md = ((args) as *mut cam_jpeg_mini_dump_core_info);
    (*(md)).framedone = ((*(hw_info)).int_status).framedone;
    (*(md)).resetdone = ((*(hw_info)).int_status).resetdone;
    (*(md)).iserror = ((*(hw_info)).int_status).iserror;
    (*(md)).stopdone = ((*(hw_info)).int_status).stopdone;
    (*(md)).open_count = (*(dev)).open_count;
    (*(md)).hw_state = (*(dev)).hw_state;
    (*(md)).ref_count = (*(core_info)).ref_count;
    (*(md)).core_state = (*(core_info)).core_state;
    return (0 as i32);
}

// source line 433
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_jpeg_dma_dump_camnoc_misr_val(mut hw_info: *mut cam_jpeg_dma_device_hw_info, mut soc_info: *mut cam_hw_soc_info, mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut dma_mem_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut camnoc_mem_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut pmisr_args: *mut cam_jpeg_misr_dump_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_misr_dump_args);
    let mut camnoc_misr_val: [[i32; 4]; 2] = { let mut __init: [[i32; 4]; 2] = core::mem::zeroed();
__init[0][0] = (0 as i32);
__init };
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut val: i32 = 0 as i32;
    let mut index: u32 = (0 as u32);
    let mut mismatch: bool = ((0 as i32)) != 0;
    dma_mem_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    camnoc_mem_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((1 as i32)) as isize))).mem_base;
    pmisr_args = ((cmd_args) as *mut cam_jpeg_misr_dump_args);
    if (!(!(pmisr_args).is_null())) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dma_dump_camnoc_misr_val\0".as_ptr()) as *const u8), (450 as i32), ((b"Invalid command argument\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    val = ((cam_io_r_mb((((dma_mem_base) as *mut u8).wrapping_offset((((*(hw_info)).reg_offset).core_cfg) as isize) as *mut core::ffi::c_void))) as i32);
    index = ((((((val) >> ((((*(hw_info)).int_status).scale_enable_shift) as u32))) as u32)) & (((*(hw_info)).int_status).scale_enable));
    { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_dma_dump_camnoc_misr_val\0".as_ptr()) as *const u8), (456 as i32), ((b"index %d\0".as_ptr()) as *const u8), index);
 };
}
 };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(hw_info)).camnoc_misr_sigdata))) { break '__kf_loop_1; }
            (*((((((((&raw mut (camnoc_misr_val))) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset((i) as isize)) = ((cam_io_r_mb(((((((camnoc_mem_base) as *mut u8).wrapping_offset((((*(hw_info)).camnoc_misr_reg_offset).sigdata0) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((i).wrapping_mul((8 as i32)))) as isize) as *mut core::ffi::c_void))) as i32);
            if (((*((((((((&raw mut (*(hw_info)).prev_camnoc_misr_val)) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset((i) as isize))) != ((*((((((((&raw mut (camnoc_misr_val))) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset((i) as isize)))) {
                mismatch = ((1 as i32)) != 0;
            }
        }
    }
    if (((((mismatch) as i32)) != 0) && ((((*(pmisr_args)).req_id) != ((((1 as i32)) as u32))))) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dma_dump_camnoc_misr_val\0".as_ptr()) as *const u8), (476 as i32), ((b"CAMNOC DMA_MISR MISMATCH [req:%d][i:%d][index:%d]\ncurr:0x%x %x %x %x prev:0x%x %x %x %x isbug:%d\0".as_ptr()) as *const u8), (*(pmisr_args)).req_id, i, index, (*((((((((&raw mut (camnoc_misr_val))) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset(((3 as i32)) as isize)), (*((((((((&raw mut (camnoc_misr_val))) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset(((2 as i32)) as isize)), (*((((((((&raw mut (camnoc_misr_val))) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)), (*((((((((&raw mut (camnoc_misr_val))) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)), (*((((((((&raw mut (*(hw_info)).prev_camnoc_misr_val)) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset(((3 as i32)) as isize)), (*((((((((&raw mut (*(hw_info)).prev_camnoc_misr_val)) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset(((2 as i32)) as isize)), (*((((((((&raw mut (*(hw_info)).prev_camnoc_misr_val)) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)), (*((((((((&raw mut (*(hw_info)).prev_camnoc_misr_val)) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)), (((*(pmisr_args)).enable_bug) as i32));
 };
        if (*(pmisr_args)).enable_bug {
            {
                __kabi_asm_camera_c0_jpeg_dma_core_11();
                {
                    {
                    }
                    core::hint::unreachable_unchecked();
                }
            }
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_dma_dump_camnoc_misr_val\0".as_ptr()) as *const u8), (484 as i32), ((b"CAMNOC DMA_MISR req:%d SigData:0x %x %x %x %x\0".as_ptr()) as *const u8), (*(pmisr_args)).req_id, (*((((((((&raw mut (camnoc_misr_val))) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset(((3 as i32)) as isize)), (*((((((((&raw mut (camnoc_misr_val))) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset(((2 as i32)) as isize)), (*((((((((&raw mut (camnoc_misr_val))) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)), (*((((((((&raw mut (camnoc_misr_val))) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)));
 };
}
 };
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(hw_info)).camnoc_misr_sigdata))) { break '__kf_loop_2; }
            (*((((((((&raw mut (*(hw_info)).prev_camnoc_misr_val)) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset((i) as isize)) = (*((((((((&raw mut (camnoc_misr_val))) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset((i) as isize));
        }
    }
    cam_io_w_mb(((*(hw_info)).camnoc_misr_reg_val).misc_ctl_stop, (((camnoc_mem_base) as *mut u8).wrapping_offset((((*(hw_info)).camnoc_misr_reg_offset).misc_ctl) as isize) as *mut core::ffi::c_void));
    return rc;
}

// source line 495
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_jpeg_dma_dump_hw_misr_val(mut hw_info: *mut cam_jpeg_dma_device_hw_info, mut soc_info: *mut cam_hw_soc_info, mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut dma_mem_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut pmisr_args: *mut cam_jpeg_misr_dump_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_misr_dump_args);
    let mut dma_wr_misr_val: [[i32; 4]; 2] = { let mut __init: [[i32; 4]; 2] = core::mem::zeroed();
__init[0][0] = (0 as i32);
__init };
    let mut dma_rd_misr_val: [[i32; 4]; 2] = { let mut __init: [[i32; 4]; 2] = core::mem::zeroed();
__init[0][0] = (0 as i32);
__init };
    let mut offset: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut val: i32 = 0 as i32;
    let mut index: u32 = (0 as u32);
    let mut mismatch: bool = ((0 as i32)) != 0;
    dma_mem_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    pmisr_args = ((cmd_args) as *mut cam_jpeg_misr_dump_args);
    if (!(!(pmisr_args).is_null())) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dma_dump_hw_misr_val\0".as_ptr()) as *const u8), (512 as i32), ((b"Invalid command argument\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    val = ((cam_io_r_mb((((dma_mem_base) as *mut u8).wrapping_offset((((*(hw_info)).reg_offset).core_cfg) as isize) as *mut core::ffi::c_void))) as i32);
    index = ((((((val) >> ((((*(hw_info)).int_status).scale_enable_shift) as u32))) as u32)) & (((*(hw_info)).int_status).scale_enable));
    { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_dma_dump_hw_misr_val\0".as_ptr()) as *const u8), (518 as i32), ((b"index %d\0".as_ptr()) as *const u8), index);
 };
}
 };
    offset = ((((*(hw_info)).reg_offset).misr_cfg1) as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(hw_info)).max_misr_rd))) { break '__kf_loop_1; }
            val = ((i) << (((*(hw_info)).misr_rd_word_sel) as u32));
            cam_io_w_mb(((val) as u32), (((dma_mem_base) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void));
            (*((((((((&raw mut (dma_rd_misr_val))) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset((i) as isize)) = ((cam_io_r_mb(((((((dma_mem_base) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void))) as i32);
            if (((*((((((((&raw mut (*(hw_info)).prev_dma_rd_misr_val)) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset((i) as isize))) != ((*((((((((&raw mut (dma_rd_misr_val))) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset((i) as isize)))) {
                mismatch = ((1 as i32)) != 0;
            }
        }
    }
    if (((((mismatch) as i32)) != 0) && ((((*(pmisr_args)).req_id) != ((((1 as i32)) as u32))))) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dma_dump_hw_misr_val\0".as_ptr()) as *const u8), (543 as i32), ((b"CAMNOC DMA_RD_MISR MISMATCH [req:%d][index:%d][i:%d]\ncurr:0x%x %x %x %x prev:0x%x %x %x %x isbug:%d\0".as_ptr()) as *const u8), (*(pmisr_args)).req_id, index, i, (*((((((((&raw mut (dma_rd_misr_val))) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset(((3 as i32)) as isize)), (*((((((((&raw mut (dma_rd_misr_val))) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset(((2 as i32)) as isize)), (*((((((((&raw mut (dma_rd_misr_val))) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)), (*((((((((&raw mut (dma_rd_misr_val))) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)), (*((((((((&raw mut (*(hw_info)).prev_dma_rd_misr_val)) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset(((3 as i32)) as isize)), (*((((((((&raw mut (*(hw_info)).prev_dma_rd_misr_val)) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset(((2 as i32)) as isize)), (*((((((((&raw mut (*(hw_info)).prev_dma_rd_misr_val)) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)), (*((((((((&raw mut (*(hw_info)).prev_dma_rd_misr_val)) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)), (((*(pmisr_args)).enable_bug) as i32));
 };
        if (*(pmisr_args)).enable_bug {
            {
                __kabi_asm_camera_c0_jpeg_dma_core_12();
                {
                    {
                    }
                    core::hint::unreachable_unchecked();
                }
            }
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_dma_dump_hw_misr_val\0".as_ptr()) as *const u8), (551 as i32), ((b"CORE JPEG DMA RD MISR: 0x%x %x %x %x\0".as_ptr()) as *const u8), (*((((((((&raw mut (dma_rd_misr_val))) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset(((3 as i32)) as isize)), (*((((((((&raw mut (dma_rd_misr_val))) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset(((2 as i32)) as isize)), (*((((((((&raw mut (dma_rd_misr_val))) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)), (*((((((((&raw mut (dma_rd_misr_val))) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)));
 };
}
 };
    mismatch = ((0 as i32)) != 0;
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(hw_info)).max_misr_rd))) { break '__kf_loop_2; }
            (*((((((((&raw mut (*(hw_info)).prev_dma_rd_misr_val)) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset((i) as isize)) = (*((((((((&raw mut (dma_rd_misr_val))) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset((i) as isize));
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(hw_info)).max_misr_wr))) { break '__kf_loop_3; }
            val = (((((*(hw_info)).master_we_sel) | (((((i) << (((*(hw_info)).misr_rd_word_sel) as u32))) as u32)))) as i32);
            cam_io_w_mb(((val) as u32), (((dma_mem_base) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void));
            (*((((((((&raw mut (dma_wr_misr_val))) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset((i) as isize)) = ((cam_io_r_mb(((((((dma_mem_base) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void))) as i32);
            if (((*((((((((&raw mut (*(hw_info)).prev_dma_wr_misr_val)) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset((i) as isize))) != ((*((((((((&raw mut (dma_wr_misr_val))) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset((i) as isize)))) {
                mismatch = ((1 as i32)) != 0;
            }
        }
    }
    if (((((mismatch) as i32)) != 0) && ((((*(pmisr_args)).req_id) != ((((1 as i32)) as u32))))) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dma_dump_hw_misr_val\0".as_ptr()) as *const u8), (580 as i32), ((b"CAMNOC DMA_WR_MISR MISMATCH [req:%d][index:%d][i:%d]\ncurr:0x%x %x %x %x prev:0x%x %x %x %x isbug:%d\0".as_ptr()) as *const u8), (*(pmisr_args)).req_id, index, i, (*((((((((&raw mut (dma_wr_misr_val))) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset(((3 as i32)) as isize)), (*((((((((&raw mut (dma_wr_misr_val))) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset(((2 as i32)) as isize)), (*((((((((&raw mut (dma_wr_misr_val))) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)), (*((((((((&raw mut (dma_wr_misr_val))) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)), (*((((((((&raw mut (*(hw_info)).prev_dma_wr_misr_val)) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset(((3 as i32)) as isize)), (*((((((((&raw mut (*(hw_info)).prev_dma_wr_misr_val)) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset(((2 as i32)) as isize)), (*((((((((&raw mut (*(hw_info)).prev_dma_wr_misr_val)) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)), (*((((((((&raw mut (*(hw_info)).prev_dma_wr_misr_val)) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)), (((*(pmisr_args)).enable_bug) as i32));
 };
        if (*(pmisr_args)).enable_bug {
            {
                __kabi_asm_camera_c0_jpeg_dma_core_13();
                {
                    {
                    }
                    core::hint::unreachable_unchecked();
                }
            }
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_dma_dump_hw_misr_val\0".as_ptr()) as *const u8), (587 as i32), ((b"CORE JPEG DMA WR MISR: 0x%x %x %x %x\0".as_ptr()) as *const u8), (*((((((((&raw mut (dma_wr_misr_val))) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset(((3 as i32)) as isize)), (*((((((((&raw mut (dma_wr_misr_val))) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset(((2 as i32)) as isize)), (*((((((((&raw mut (dma_wr_misr_val))) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)), (*((((((((&raw mut (dma_wr_misr_val))) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)));
 };
}
 };
    {
        i = (0 as i32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(hw_info)).max_misr_wr))) { break '__kf_loop_4; }
            (*((((((((&raw mut (*(hw_info)).prev_dma_wr_misr_val)) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset((i) as isize)) = (*((((((((&raw mut (dma_wr_misr_val))) as *mut [i32; 4])).wrapping_offset((index) as isize))) as *mut i32)).wrapping_offset((i) as isize));
        }
    }
    return rc;
}

// source line 597
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_jpeg_dma_config_cmanoc_hw_misr(mut hw_info: *mut cam_jpeg_dma_device_hw_info, mut soc_info: *mut cam_hw_soc_info, mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut dma_mem_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut camnoc_mem_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut camnoc_misr_test: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut val: i32 = (0 as i32);
    dma_mem_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    camnoc_mem_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((1 as i32)) as isize))).mem_base;
    if (!(!(camnoc_mem_base).is_null())) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dma_config_cmanoc_hw_misr\0".as_ptr()) as *const u8), (608 as i32), ((b"Invalid camnoc base address\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    camnoc_misr_test = ((cmd_args) as *mut u32);
    if (!(!(camnoc_misr_test).is_null())) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dma_config_cmanoc_hw_misr\0".as_ptr()) as *const u8), (613 as i32), ((b"Invalid command argument\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    cam_io_w_mb(((*(hw_info)).reg_val).misr_cfg0, (((dma_mem_base) as *mut u8).wrapping_offset((((*(hw_info)).reg_offset).misr_cfg0) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb(((*(hw_info)).camnoc_misr_reg_val).main_ctl, (((camnoc_mem_base) as *mut u8).wrapping_offset((((*(hw_info)).camnoc_misr_reg_offset).main_ctl) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb(((*(hw_info)).camnoc_misr_reg_val).main_ctl, (((camnoc_mem_base) as *mut u8).wrapping_offset((((*(hw_info)).camnoc_misr_reg_offset).id_mask_low) as isize) as *mut core::ffi::c_void));
    match (((*(camnoc_misr_test))) as i128) {
        1 => '__kf_sw_1: {
            val = ((((*(hw_info)).camnoc_misr_reg_val).id_value_low_rd) as i32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            val = ((((*(hw_info)).camnoc_misr_reg_val).id_value_low_wr) as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            val = ((((*(hw_info)).camnoc_misr_reg_val).id_value_low_rd) as i32);
            break '__kf_sw_1;
        },
    }
    cam_io_w_mb(((val) as u32), (((camnoc_mem_base) as *mut u8).wrapping_offset((((*(hw_info)).camnoc_misr_reg_offset).id_value_low) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb(((*(hw_info)).camnoc_misr_reg_val).misc_ctl_start, (((camnoc_mem_base) as *mut u8).wrapping_offset((((*(hw_info)).camnoc_misr_reg_offset).misc_ctl) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_dma_config_cmanoc_hw_misr\0".as_ptr()) as *const u8), (645 as i32), ((b"DMA CAMNOC and HW MISR configured\0".as_ptr()) as *const u8));
 };
}
 };
    return (0 as i32);
}

// source line 650
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_jpeg_dma_dump_debug_regs(mut jpeg_dma_dev: *mut cam_hw_info) -> i32 {
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut core_info: *mut cam_jpeg_dma_device_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_dma_device_core_info);
    soc_info = (((&raw mut (*(jpeg_dma_dev)).soc_info)) as *mut cam_hw_soc_info);
    core_info = (((*(jpeg_dma_dev)).core_info) as *mut cam_jpeg_dma_device_core_info);
    { cam_print_log((3 as i32), (9 as i32), (3 as i32), ((b"cam_jpeg_dma_dump_debug_regs\0".as_ptr()) as *const u8), (658 as i32), ((b"************ JPEG DMA REGISTER DUMP ************\0".as_ptr()) as *const u8));
 };
    cam_soc_util_reg_dump(soc_info, (0 as u32), ((*((*(core_info)).jpeg_dma_hw_info)).debug_reg_offset).top_offset, ((((*((*(core_info)).jpeg_dma_hw_info)).debug_reg_offset).top_range) as i32));
    cam_soc_util_reg_dump(soc_info, (0 as u32), ((*((*(core_info)).jpeg_dma_hw_info)).debug_reg_offset).we_offset, ((((*((*(core_info)).jpeg_dma_hw_info)).debug_reg_offset).we_range) as i32));
    cam_soc_util_reg_dump(soc_info, (0 as u32), ((*((*(core_info)).jpeg_dma_hw_info)).debug_reg_offset).we_qos_offset, ((((*((*(core_info)).jpeg_dma_hw_info)).debug_reg_offset).we_qos_range) as i32));
    cam_soc_util_reg_dump(soc_info, (0 as u32), ((*((*(core_info)).jpeg_dma_hw_info)).debug_reg_offset).perf_offset, ((((*((*(core_info)).jpeg_dma_hw_info)).debug_reg_offset).perf_range) as i32));
    return (0 as i32);
}

// source line 686
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_jpeg_dma_process_cmd(mut device_priv: *mut core::ffi::c_void, mut cmd_type: u32, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut jpeg_dma_dev: *mut cam_hw_info = ((device_priv) as *mut cam_hw_info);
    let mut core_info: *mut cam_jpeg_dma_device_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_dma_device_core_info);
    let mut hw_info: *mut cam_jpeg_dma_device_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_dma_device_hw_info);
    let mut match_pid_mid: *mut cam_jpeg_match_pid_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_match_pid_args);
    let mut num_pid: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    if (!(!(device_priv).is_null())) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dma_process_cmd\0".as_ptr()) as *const u8), (698 as i32), ((b"Invalid arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((cmd_type) >= ((((9 as i32)) as u32))) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dma_process_cmd\0".as_ptr()) as *const u8), (703 as i32), ((b"Invalid command : %x\0".as_ptr()) as *const u8), cmd_type);
 };
        return ((22 as i32)).wrapping_neg();
    }
    core_info = (((*(jpeg_dma_dev)).core_info) as *mut cam_jpeg_dma_device_core_info);
    hw_info = (*(core_info)).jpeg_dma_hw_info;
    soc_info = (((&raw mut (*(jpeg_dma_dev)).soc_info)) as *mut cam_hw_soc_info);
    match ((cmd_type) as i128) {
        1 => '__kf_sw_1: {
            {
                let mut irq_cb: *mut cam_jpeg_set_irq_cb = ((cmd_args) as *mut cam_jpeg_set_irq_cb);
                let mut irq_cb_data: *mut cam_jpeg_irq_cb_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_irq_cb_data);
                if (!(!(cmd_args).is_null())) {
                    { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dma_process_cmd\0".as_ptr()) as *const u8), (721 as i32), ((b"cmd args NULL\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                irq_cb_data = (((&raw mut (*(irq_cb)).irq_cb_data)) as *mut cam_jpeg_irq_cb_data);
                spin_lock((((&raw mut (*(jpeg_dma_dev)).hw_lock)) as *mut spinlock));
                if ((*(irq_cb)).b_set_cb) != 0 {
                    ((*(core_info)).irq_cb).jpeg_hw_mgr_cb = (*(irq_cb)).jpeg_hw_mgr_cb;
                    (((*(core_info)).irq_cb).irq_cb_data).jpeg_req = (*(irq_cb_data)).jpeg_req;
                    (((*(core_info)).irq_cb).irq_cb_data).private_data = (*(irq_cb_data)).private_data;
                } else {
                    ((*(core_info)).irq_cb).jpeg_hw_mgr_cb = (Option::<unsafe extern "C" fn(u32, i32, *mut core::ffi::c_void) -> i32>::None);
                    (((*(core_info)).irq_cb).irq_cb_data).jpeg_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_request_data);
                    (((*(core_info)).irq_cb).irq_cb_data).private_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                }
                spin_unlock((((&raw mut (*(jpeg_dma_dev)).hw_lock)) as *mut spinlock));
                rc = (0 as i32);
                break '__kf_sw_1;
            }
        },
        3 => '__kf_sw_1: {
            if (!(!(cmd_args).is_null())) {
                { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dma_process_cmd\0".as_ptr()) as *const u8), (743 as i32), ((b"cmd args NULL\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            num_pid = ((cmd_args) as *mut u32);
            (*(num_pid)) = (*(core_info)).num_pid;
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            match_pid_mid = ((cmd_args) as *mut cam_jpeg_match_pid_args);
            if (!(!(cmd_args).is_null())) {
                { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dma_process_cmd\0".as_ptr()) as *const u8), (755 as i32), ((b"cmd args NULL\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(core_info)).num_pid))) { break '__kf_loop_2; }
                    if (((*((((&raw mut (*(core_info)).pid)) as *mut u32)).wrapping_offset((i) as isize))) == ((*(match_pid_mid)).pid)) {
                        break '__kf_loop_2;
                    }
                }
            }
            if ((((i) as u32)) == ((*(core_info)).num_pid)) {
                (*(match_pid_mid)).pid_match_found = ((0 as i32)) != 0;
            } else {
                (*(match_pid_mid)).pid_match_found = ((1 as i32)) != 0;
            }
            if (*(match_pid_mid)).pid_match_found {
                if (((*(match_pid_mid)).fault_mid) == ((*(core_info)).rd_mid)) {
                    (*(match_pid_mid)).match_res = (0 as u32);
                } else {
                    if (((*(match_pid_mid)).fault_mid) == ((*(core_info)).wr_mid)) {
                        (*(match_pid_mid)).match_res = (((1 as i32)) as u32);
                    } else {
                        (*(match_pid_mid)).pid_match_found = ((0 as i32)) != 0;
                    }
                }
            }
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            rc = cam_jpeg_dma_mini_dump(jpeg_dma_dev, cmd_args);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            {
                if ((*(hw_info)).camnoc_misr_support) != 0 {
                    rc = cam_jpeg_dma_config_cmanoc_hw_misr(hw_info, soc_info, cmd_args);
                } else {
                    { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_dma_process_cmd\0".as_ptr()) as *const u8), (790 as i32), ((b"camnoc misr is not supported\0".as_ptr()) as *const u8));
 };
}
 };
                }
                break '__kf_sw_1;
            }
        },
        7 => '__kf_sw_1: {
            {
                if ((*(hw_info)).camnoc_misr_support) != 0 {
                    rc = cam_jpeg_dma_dump_hw_misr_val(hw_info, soc_info, cmd_args);
                    if (rc) != 0 {
                        break '__kf_sw_1;
                    }
                    rc = cam_jpeg_dma_dump_camnoc_misr_val(hw_info, soc_info, cmd_args);
                } else {
                    { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_dma_process_cmd\0".as_ptr()) as *const u8), (801 as i32), ((b"camnoc misr is not supported\0".as_ptr()) as *const u8));
 };
}
 };
                }
                break '__kf_sw_1;
            }
        },
        8 => '__kf_sw_1: {
            rc = cam_jpeg_dma_dump_debug_regs(jpeg_dma_dev);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            rc = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    if (rc) != 0 {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_dma_process_cmd\0".as_ptr()) as *const u8), (813 as i32), ((b"error cmdtype %d rc = %d\0".as_ptr()) as *const u8), cmd_type, rc);
 };
    }
    return rc;
}

