// ===========================================================================
// LAYER 1: Module Core Logic — bps_core
// Source: qcom/opensource/camera-kernel/drivers/cam_icp/icp_hw/bps_hw/bps_core.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 30
unsafe extern "C" fn cam_bps_cpas_vote(mut core_info: *mut cam_bps_device_core_info, mut cpas_vote: *mut cam_icp_cpas_vote) -> i32 {
    let mut rc: i32 = (0 as i32);
    if ((*(cpas_vote)).ahb_vote_valid) != 0 {
        rc = cam_cpas_update_ahb_vote((*(core_info)).cpas_handle, (((&raw mut (*(cpas_vote)).ahb_vote)) as *mut cam_ahb_vote));
    }
    if ((*(cpas_vote)).axi_vote_valid) != 0 {
        rc = cam_cpas_update_axi_vote((*(core_info)).cpas_handle, (((&raw mut (*(cpas_vote)).axi_vote)) as *mut cam_axi_vote));
    }
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (25 as i32), (1 as i32), ((b"cam_bps_cpas_vote\0".as_ptr()) as *const u8), (43 as i32), ((b"cpas vote is failed: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 49
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_bps_init_hw(mut device_priv: *mut core::ffi::c_void, mut init_hw_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut bps_dev: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut core_info: *mut cam_bps_device_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_bps_device_core_info);
    let mut cpas_vote: cam_icp_cpas_vote = core::mem::zeroed::<cam_icp_cpas_vote>();
    let mut flags: u64 = 0 as u64;
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        bps_dev = ((device_priv) as *mut cam_hw_info);
        soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
        core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_bps_device_core_info);
        rc = (0 as i32);
        if (!(!(device_priv).is_null())) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_bps_init_hw\0".as_ptr()) as *const u8), (60 as i32), ((b"Invalid cam_dev_info\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        soc_info = (((&raw mut (*(bps_dev)).soc_info)) as *mut cam_hw_soc_info);
        core_info = (((*(bps_dev)).core_info) as *mut cam_bps_device_core_info);
        if (((!(!(soc_info).is_null()))) || ((!(!(core_info).is_null())))) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_bps_init_hw\0".as_ptr()) as *const u8), (69 as i32), ((b"soc_info = %pK core_info = %pK\0".as_ptr()) as *const u8), soc_info, core_info);
 };
            return ((22 as i32)).wrapping_neg();
        }
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(bps_dev)).hw_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        if (((*(bps_dev)).hw_state) == ((((1 as i32)) as u32))) {
            { let __lp = ((&raw mut (*(core_info)).power_on_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            spin_unlock_irqrestore((((&raw mut (*(bps_dev)).hw_lock)) as *mut spinlock), flags);
            { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_bps_init_hw\0".as_ptr()) as *const u8), (78 as i32), ((b"BPS%u powered on (refcnt: %u)\0".as_ptr()) as *const u8), (*(soc_info)).index, (*(core_info)).power_on_cnt);
 };
}
 };
            return (0 as i32);
        }
        spin_unlock_irqrestore((((&raw mut (*(bps_dev)).hw_lock)) as *mut spinlock), flags);
        rc = cam_vmrm_soc_acquire_resources((((((14592 as i32)) as u32)).wrapping_add((*((*(core_info)).bps_hw_info)).hw_idx)));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_bps_init_hw\0".as_ptr()) as *const u8), (86 as i32), ((b"BPS hw id %x acquire ownership failed\0".as_ptr()) as *const u8), (((((14592 as i32)) as u32)).wrapping_add((*((*(core_info)).bps_hw_info)).hw_idx)));
 };
            return rc;
        }
        ((cpas_vote).ahb_vote).r#type = (0 as u32);
        (((cpas_vote).ahb_vote).vote).level = (((2 as i32)) as u32);
        ((cpas_vote).axi_vote).num_paths = (((1 as i32)) as u32);
        ((*((((&raw mut ((cpas_vote).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).path_data_type = (((256 as i32)) as u32);
        ((*((((&raw mut ((cpas_vote).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).transac_type = (((1 as i32)) as u32);
        ((*((((&raw mut ((cpas_vote).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).camnoc_bw = (((1024 as i32)) as u64);
        ((*((((&raw mut ((cpas_vote).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).mnoc_ab_bw = (((1024 as i32)) as u64);
        ((*((((&raw mut ((cpas_vote).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).mnoc_ib_bw = (((1024 as i32)) as u64);
        rc = cam_cpas_start((*(core_info)).cpas_handle, (((&raw mut (cpas_vote).ahb_vote)) as *mut cam_ahb_vote), (((&raw mut (cpas_vote).axi_vote)) as *mut cam_axi_vote));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_bps_init_hw\0".as_ptr()) as *const u8), (107 as i32), ((b"cpas start failed: %d\0".as_ptr()) as *const u8), rc);
 };
            break '__lbl_error;
        }
        (*(core_info)).cpas_start = ((1 as i32)) != 0;
        rc = cam_bps_enable_soc_resources(soc_info);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_bps_init_hw\0".as_ptr()) as *const u8), (114 as i32), ((b"soc enable is failed: %d\0".as_ptr()) as *const u8), rc);
 };
            if (cam_cpas_stop((*(core_info)).cpas_handle)) != 0 {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_bps_init_hw\0".as_ptr()) as *const u8), (116 as i32), ((b"cpas stop is failed\0".as_ptr()) as *const u8));
 };
            } else {
                (*(core_info)).cpas_start = ((0 as i32)) != 0;
            }
        } else {
            (*(core_info)).clk_enable = ((1 as i32)) != 0;
        }
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(bps_dev)).hw_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        (*(bps_dev)).hw_state = (((1 as i32)) as u32);
        { let __lp = ((&raw mut (*(core_info)).power_on_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        spin_unlock_irqrestore((((&raw mut (*(bps_dev)).hw_lock)) as *mut spinlock), flags);
        { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_bps_init_hw\0".as_ptr()) as *const u8), (128 as i32), ((b"BPS%u powered on (refcnt: %u)\0".as_ptr()) as *const u8), (*(soc_info)).index, (*(core_info)).power_on_cnt);
 };
}
 };
    } // label: error
    return rc;
    0 as i32
}

// source line 134
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_bps_deinit_hw(mut device_priv: *mut core::ffi::c_void, mut init_hw_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut bps_dev: *mut cam_hw_info = ((device_priv) as *mut cam_hw_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut core_info: *mut cam_bps_device_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_bps_device_core_info);
    let mut flags: u64 = 0 as u64;
    let mut rc: i32 = (0 as i32);
    if (!(!(device_priv).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_bps_deinit_hw\0".as_ptr()) as *const u8), (144 as i32), ((b"Invalid cam_dev_info\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    soc_info = (((&raw mut (*(bps_dev)).soc_info)) as *mut cam_hw_soc_info);
    core_info = (((*(bps_dev)).core_info) as *mut cam_bps_device_core_info);
    if (((!(!(soc_info).is_null()))) || ((!(!(core_info).is_null())))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_bps_deinit_hw\0".as_ptr()) as *const u8), (152 as i32), ((b"soc_info = %pK core_info = %pK\0".as_ptr()) as *const u8), soc_info, core_info);
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(bps_dev)).hw_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if (((*(bps_dev)).hw_state) == ((0 as u32))) {
        spin_unlock_irqrestore((((&raw mut (*(bps_dev)).hw_lock)) as *mut spinlock), flags);
        return (0 as i32);
    }
    { let __lp = ((&raw mut (*(core_info)).power_on_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    if ((*(core_info)).power_on_cnt) != 0 {
        spin_unlock_irqrestore((((&raw mut (*(bps_dev)).hw_lock)) as *mut spinlock), flags);
        { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_bps_deinit_hw\0".as_ptr()) as *const u8), (166 as i32), ((b"BPS%u power on reference still held %u\0".as_ptr()) as *const u8), (*(soc_info)).index, (*(core_info)).power_on_cnt);
 };
}
 };
        return (0 as i32);
    }
    spin_unlock_irqrestore((((&raw mut (*(bps_dev)).hw_lock)) as *mut spinlock), flags);
    rc = cam_bps_disable_soc_resources(soc_info, (*(core_info)).clk_enable);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_bps_deinit_hw\0".as_ptr()) as *const u8), (173 as i32), ((b"soc disable is failed: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    (*(core_info)).clk_enable = ((0 as i32)) != 0;
    if (*(core_info)).cpas_start {
        if (cam_cpas_stop((*(core_info)).cpas_handle)) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_bps_deinit_hw\0".as_ptr()) as *const u8), (178 as i32), ((b"cpas stop is failed\0".as_ptr()) as *const u8));
 };
        } else {
            (*(core_info)).cpas_start = ((0 as i32)) != 0;
        }
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(bps_dev)).hw_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    (*(bps_dev)).hw_state = (0 as u32);
    spin_unlock_irqrestore((((&raw mut (*(bps_dev)).hw_lock)) as *mut spinlock), flags);
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_bps_deinit_hw\0".as_ptr()) as *const u8), (187 as i32), ((b"BPS%u powered off (refcnt: %u)\0".as_ptr()) as *const u8), (*(soc_info)).index, (*(core_info)).power_on_cnt);
 };
}
 };
    rc = cam_vmrm_soc_release_resources((((((14592 as i32)) as u32)).wrapping_add((*((*(core_info)).bps_hw_info)).hw_idx)));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_bps_deinit_hw\0".as_ptr()) as *const u8), (192 as i32), ((b"BPS hw id %x release ownership failed\0".as_ptr()) as *const u8), (((((14592 as i32)) as u32)).wrapping_add((*((*(core_info)).bps_hw_info)).hw_idx)));
 };
    }
    return rc;
}

// source line 199
unsafe extern "C" fn cam_bps_handle_pc(mut bps_dev: *mut cam_hw_info) -> i32 {
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut core_info: *mut cam_bps_device_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_bps_device_core_info);
    let mut hw_info: *mut cam_bps_device_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_bps_device_hw_info);
    let mut rc: i32 = (0 as i32);
    let mut pwr_ctrl: i32 = 0 as i32;
    let mut pwr_status: i32 = 0 as i32;
    soc_info = (((&raw mut (*(bps_dev)).soc_info)) as *mut cam_hw_soc_info);
    core_info = (((*(bps_dev)).core_info) as *mut cam_bps_device_core_info);
    hw_info = (*(core_info)).bps_hw_info;
    if (!((*(core_info)).cpas_start)) {
        { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_bps_handle_pc\0".as_ptr()) as *const u8), (213 as i32), ((b"CPAS BPS client not started\0".as_ptr()) as *const u8));
 };
}
 };
        return (0 as i32);
    }
    rc = cam_cpas_reg_read((*(core_info)).cpas_handle, (0 as u32), (*(hw_info)).pwr_ctrl, ((1 as i32)) != 0, (((((&raw mut (pwr_ctrl))) as *mut i32)) as *mut u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_bps_handle_pc\0".as_ptr()) as *const u8), (221 as i32), ((b"power ctrl read failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    if (!((((pwr_ctrl) & ((1 as i32)))) != 0)) {
        rc = cam_cpas_reg_read((*(core_info)).cpas_handle, (0 as u32), (*(hw_info)).pwr_status, ((1 as i32)) != 0, (((((&raw mut (pwr_status))) as *mut i32)) as *mut u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_bps_handle_pc\0".as_ptr()) as *const u8), (230 as i32), ((b"power status read failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
            return rc;
        }
        cam_cpas_reg_write((*(core_info)).cpas_handle, (0 as u32), (*(hw_info)).pwr_ctrl, ((1 as i32)) != 0, (((1 as i32)) as u32));
        if (((pwr_status) >> (((2 as i32)) as u32))) != 0 {
            { cam_print_log((3 as i32), (25 as i32), (2 as i32), ((b"cam_bps_handle_pc\0".as_ptr()) as *const u8), (240 as i32), ((b"BPS: pwr_status(%x):pwr_ctrl(%x)\0".as_ptr()) as *const u8), pwr_status, pwr_ctrl);
 };
        }
    }
    rc = cam_bps_get_gdsc_control(soc_info);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_bps_handle_pc\0".as_ptr()) as *const u8), (245 as i32), ((b"failed to get gdsc control rc=%d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    rc = cam_cpas_reg_read((*(core_info)).cpas_handle, (0 as u32), (*(hw_info)).pwr_ctrl, ((1 as i32)) != 0, (((((&raw mut (pwr_ctrl))) as *mut i32)) as *mut u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_bps_handle_pc\0".as_ptr()) as *const u8), (253 as i32), ((b"power ctrl read failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    rc = cam_cpas_reg_read((*(core_info)).cpas_handle, (0 as u32), (*(hw_info)).pwr_status, ((1 as i32)) != 0, (((((&raw mut (pwr_status))) as *mut i32)) as *mut u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_bps_handle_pc\0".as_ptr()) as *const u8), (261 as i32), ((b"power status read failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_bps_handle_pc\0".as_ptr()) as *const u8), (265 as i32), ((b"pwr_ctrl=%x pwr_status=%x\0".as_ptr()) as *const u8), pwr_ctrl, pwr_status);
 };
}
 };
    return (0 as i32);
}

// source line 270
unsafe extern "C" fn cam_bps_handle_resume(mut bps_dev: *mut cam_hw_info) -> i32 {
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut core_info: *mut cam_bps_device_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_bps_device_core_info);
    let mut hw_info: *mut cam_bps_device_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_bps_device_hw_info);
    let mut pwr_ctrl: i32 = 0 as i32;
    let mut pwr_status: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    soc_info = (((&raw mut (*(bps_dev)).soc_info)) as *mut cam_hw_soc_info);
    core_info = (((*(bps_dev)).core_info) as *mut cam_bps_device_core_info);
    hw_info = (*(core_info)).bps_hw_info;
    if (!((*(core_info)).cpas_start)) {
        { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_bps_handle_resume\0".as_ptr()) as *const u8), (284 as i32), ((b"CPAS BPS client not started\0".as_ptr()) as *const u8));
 };
}
 };
        return (0 as i32);
    }
    rc = cam_cpas_reg_read((*(core_info)).cpas_handle, (0 as u32), (*(hw_info)).pwr_ctrl, ((1 as i32)) != 0, (((((&raw mut (pwr_ctrl))) as *mut i32)) as *mut u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_bps_handle_resume\0".as_ptr()) as *const u8), (292 as i32), ((b"power ctrl read failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    if (((pwr_ctrl) & ((1 as i32)))) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_bps_handle_resume\0".as_ptr()) as *const u8), (297 as i32), ((b"BPS: pwr_ctrl set(%x)\0".as_ptr()) as *const u8), pwr_ctrl);
 };
}
 };
        cam_cpas_reg_write((*(core_info)).cpas_handle, (0 as u32), (*(hw_info)).pwr_ctrl, ((1 as i32)) != 0, (0 as u32));
    }
    rc = cam_bps_transfer_gdsc_control(soc_info);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_bps_handle_resume\0".as_ptr()) as *const u8), (305 as i32), ((b"failed to transfer gdsc control rc=%d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    rc = cam_cpas_reg_read((*(core_info)).cpas_handle, (0 as u32), (*(hw_info)).pwr_ctrl, ((1 as i32)) != 0, (((((&raw mut (pwr_ctrl))) as *mut i32)) as *mut u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_bps_handle_resume\0".as_ptr()) as *const u8), (313 as i32), ((b"power ctrl read failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    rc = cam_cpas_reg_read((*(core_info)).cpas_handle, (0 as u32), (*(hw_info)).pwr_status, ((1 as i32)) != 0, (((((&raw mut (pwr_status))) as *mut i32)) as *mut u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_bps_handle_resume\0".as_ptr()) as *const u8), (321 as i32), ((b"power status read failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_bps_handle_resume\0".as_ptr()) as *const u8), (325 as i32), ((b"pwr_ctrl=%x pwr_status=%x\0".as_ptr()) as *const u8), pwr_ctrl, pwr_status);
 };
}
 };
    return rc;
}

// source line 330
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_bps_process_cmd(mut device_priv: *mut core::ffi::c_void, mut cmd_type: u32, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut bps_dev: *mut cam_hw_info = ((device_priv) as *mut cam_hw_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut core_info: *mut cam_bps_device_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_bps_device_core_info);
    let mut hw_info: *mut cam_bps_device_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_bps_device_hw_info);
    let mut rc: i32 = (0 as i32);
    if (!(!(device_priv).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_bps_process_cmd\0".as_ptr()) as *const u8), (340 as i32), ((b"Invalid arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((cmd_type) >= ((((9 as i32)) as u32))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_bps_process_cmd\0".as_ptr()) as *const u8), (345 as i32), ((b"Invalid command : %x\0".as_ptr()) as *const u8), cmd_type);
 };
        return ((22 as i32)).wrapping_neg();
    }
    soc_info = (((&raw mut (*(bps_dev)).soc_info)) as *mut cam_hw_soc_info);
    core_info = (((*(bps_dev)).core_info) as *mut cam_bps_device_core_info);
    hw_info = (*(core_info)).bps_hw_info;
    match ((cmd_type) as i128) {
        3 => '__kf_sw_1: {
            {
                let mut cpas_vote: *mut cam_icp_cpas_vote = ((cmd_args) as *mut cam_icp_cpas_vote);
                if (!(!(cmd_args).is_null())) {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_bps_process_cmd\0".as_ptr()) as *const u8), (358 as i32), ((b"cmd args NULL\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                cam_bps_cpas_vote(core_info, cpas_vote);
                break '__kf_sw_1;
            }
        },
        4 => '__kf_sw_1: {
            {
                let mut cpas_vote: *mut cam_icp_cpas_vote = ((cmd_args) as *mut cam_icp_cpas_vote);
                if (!(!(cmd_args).is_null())) {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_bps_process_cmd\0".as_ptr()) as *const u8), (370 as i32), ((b"cmd args NULL\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                if (!((*(core_info)).cpas_start)) {
                    rc = cam_cpas_start((*(core_info)).cpas_handle, (((&raw mut (*(cpas_vote)).ahb_vote)) as *mut cam_ahb_vote), (((&raw mut (*(cpas_vote)).axi_vote)) as *mut cam_axi_vote));
                    (*(core_info)).cpas_start = ((1 as i32)) != 0;
                }
                break '__kf_sw_1;
            }
        },
        5 => '__kf_sw_1: {
            if (*(core_info)).cpas_start {
                cam_cpas_stop((*(core_info)).cpas_handle);
                (*(core_info)).cpas_start = ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            rc = cam_bps_handle_pc(bps_dev);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            rc = cam_bps_handle_resume(bps_dev);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            {
                let mut clk_upd_cmd: *mut cam_icp_dev_clk_update_cmd = ((cmd_args) as *mut cam_icp_dev_clk_update_cmd);
                let mut ahb_vote: cam_ahb_vote = core::mem::zeroed::<cam_ahb_vote>();
                let mut clk_rate: u32 = (*(clk_upd_cmd)).curr_clk_rate;
                let mut clk_level: i32 = (0 as i32);
                let mut err: i32 = (0 as i32);
                { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_bps_process_cmd\0".as_ptr()) as *const u8), (401 as i32), ((b"bps_src_clk rate = %d\0".as_ptr()) as *const u8), ((clk_rate) as i32));
 };
}
 };
                if (!((*(core_info)).clk_enable)) {
                    if (*(clk_upd_cmd)).dev_pc_enable {
                        cam_bps_handle_pc(bps_dev);
                        cam_cpas_reg_write((*(core_info)).cpas_handle, (0 as u32), (*(hw_info)).pwr_ctrl, ((1 as i32)) != 0, (0 as u32));
                    }
                    rc = cam_bps_toggle_clk(soc_info, ((1 as i32)) != 0);
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_bps_process_cmd\0".as_ptr()) as *const u8), (412 as i32), ((b"Enable failed\0".as_ptr()) as *const u8));
 };
                    } else {
                        (*(core_info)).clk_enable = ((1 as i32)) != 0;
                    }
                    if (*(clk_upd_cmd)).dev_pc_enable {
                        rc = cam_bps_handle_resume(bps_dev);
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_bps_process_cmd\0".as_ptr()) as *const u8), (418 as i32), ((b"BPS resume failed\0".as_ptr()) as *const u8));
 };
                        }
                    }
                }
                { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_bps_process_cmd\0".as_ptr()) as *const u8), (421 as i32), ((b"clock rate %d\0".as_ptr()) as *const u8), clk_rate);
 };
}
 };
                rc = cam_bps_update_clk_rate(soc_info, clk_rate);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (25 as i32), (1 as i32), ((b"cam_bps_process_cmd\0".as_ptr()) as *const u8), (424 as i32), ((b"Failed to update clk %d\0".as_ptr()) as *const u8), clk_rate);
 };
                }
                err = cam_soc_util_get_clk_level(soc_info, ((clk_rate) as i64), (*(soc_info)).src_clk_idx, (((&raw mut (clk_level))) as *mut i32));
                if (!((err) != 0)) {
                    (ahb_vote).r#type = (0 as u32);
                    ((ahb_vote).vote).level = ((clk_level) as u32);
                    rc = cam_cpas_update_ahb_vote((*(core_info)).cpas_handle, (((&raw mut (ahb_vote))) as *mut cam_ahb_vote));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (25 as i32), (1 as i32), ((b"cam_bps_process_cmd\0".as_ptr()) as *const u8), (437 as i32), ((b"failed at updating ahb vote level rc: %d\0".as_ptr()) as *const u8), rc);
 };
                        return rc;
                    }
                    rc = cam_cpas_update_axi_floor_lvl((*(core_info)).cpas_handle, clk_level);
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (25 as i32), (1 as i32), ((b"cam_bps_process_cmd\0".as_ptr()) as *const u8), (445 as i32), ((b"failed at updating axi vote level clk_level: %d rc: %d\0".as_ptr()) as *const u8), clk_level, rc);
 };
                        return rc;
                    }
                }
                break '__kf_sw_1;
            }
        },
        7 => '__kf_sw_1: {
            if (((((*(core_info)).clk_enable) as i32)) == ((1 as i32))) {
                cam_bps_toggle_clk(soc_info, ((0 as i32)) != 0);
            }
            (*(core_info)).clk_enable = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_bps_process_cmd\0".as_ptr()) as *const u8), (457 as i32), ((b"Invalid Cmd Type:%u\0".as_ptr()) as *const u8), cmd_type);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 464
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_bps_irq(mut irq_num: i32, mut data: *mut core::ffi::c_void) -> u32 {
    return (((1 as i32)) as u32);
}

