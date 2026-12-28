// ===========================================================================
// LAYER 1: Module Core Logic — cam_csiphy_dev
// Source: qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_csiphy/cam_csiphy_dev.c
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
    pub static mut root_dentry: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    pub static mut csiphy_subdev_core_ops: v4l2_subdev_core_ops = unsafe { { let mut __init: v4l2_subdev_core_ops = core::mem::zeroed();
__init.ioctl = Some(cam_csiphy_subdev_ioctl);
__init } };
    pub static csiphy_subdev_ops: v4l2_subdev_ops = unsafe { { let mut __init: v4l2_subdev_ops = core::mem::zeroed();
__init.core = (((((&raw mut (csiphy_subdev_core_ops))) as *mut v4l2_subdev_core_ops)) as *const v4l2_subdev_core_ops);
__init } };
    pub static csiphy_subdev_intern_ops: v4l2_subdev_internal_ops = unsafe { { let mut __init: v4l2_subdev_internal_ops = core::mem::zeroed();
__init.close = Some(cam_csiphy_subdev_close);
__init } };
    pub static cam_csiphy_component_ops: component_ops = unsafe { { let mut __init: component_ops = core::mem::zeroed();
__init.bind = Some(cam_csiphy_component_bind);
__init.unbind = Some(cam_csiphy_component_unbind);
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static cam_csiphy_dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 99u8;
__init[0].compatible[6] = 115u8;
__init[0].compatible[7] = 105u8;
__init[0].compatible[8] = 112u8;
__init[0].compatible[9] = 104u8;
__init[0].compatible[10] = 121u8;
__init } };
    #[unsafe(no_mangle)]
    pub static mut csiphy_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(cam_csiphy_platform_probe);
__init.remove = Some(cam_csiphy_device_remove);
__init.driver.name = ((b"cam-csiphy-driver\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.of_match_table = (((&raw const (cam_csiphy_dt_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init } };
}
use __globals::root_dentry;
use __globals::csiphy_subdev_core_ops;
use __globals::csiphy_subdev_ops;
use __globals::csiphy_subdev_intern_ops;
use __globals::cam_csiphy_component_ops;
use __globals::cam_csiphy_dt_match;
pub use __globals::csiphy_driver;

core::arch::global_asm!(".globl __mod_device_table__kmod_camera__of__cam_csiphy_dt_match\n.set __mod_device_table__kmod_camera__of__cam_csiphy_dt_match, cam_csiphy_dt_match\n.type __mod_device_table__kmod_camera__of__cam_csiphy_dt_match, %object\n.size __mod_device_table__kmod_camera__of__cam_csiphy_dt_match, 400");

// source line 18
#[inline(always)]
unsafe extern "C" fn cam_csiphy_trigger_reg_dump(mut csiphy_dev: *mut csiphy_device) {
    cam_csiphy_common_status_reg_dump(csiphy_dev, ((1 as i32)) != 0);
    if (*(csiphy_dev)).en_full_phy_reg_dump {
        cam_csiphy_reg_dump((((&raw mut (*(csiphy_dev)).soc_info)) as *mut cam_hw_soc_info));
    }
    if (*(csiphy_dev)).en_lane_status_reg_dump {
        { cam_print_log((3 as i32), (15 as i32), (3 as i32), ((b"cam_csiphy_trigger_reg_dump\0".as_ptr()) as *const u8), (26 as i32), ((b"Status Reg Dump on failure\0".as_ptr()) as *const u8));
 };
        cam_csiphy_dump_status_reg(csiphy_dev);
    }
}

// source line 31
unsafe extern "C" fn cam_csiphy_clk_dump(mut csiphy_dev: *mut csiphy_device) {
    let mut i: i32 = (0 as i32);
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*(csiphy_dev)).soc_info)) as *mut cam_hw_soc_info);
    if (((*(csiphy_dev)).curr_clk_vote_level) >= ((((9 as i32)) as u32))) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(soc_info)).num_clk))) { break '__kf_loop_1; }
            { cam_print_log((3 as i32), (15 as i32), (3 as i32), ((b"cam_csiphy_clk_dump\0".as_ptr()) as *const u8), (45 as i32), ((b"PHY[%d] Clock Name=%s Clock Rate=%d\0".as_ptr()) as *const u8), (*(soc_info)).index, (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((i) as isize)), (*((((((((&raw mut (*(soc_info)).clk_rate)) as *mut [i32; 32])).wrapping_offset(((*(csiphy_dev)).curr_clk_vote_level) as isize))) as *mut i32)).wrapping_offset((i) as isize)));
 };
        }
    }
}

// source line 49
unsafe extern "C" fn cam_csiphy_format_secure_phy_lane_info(mut csiphy_dev: *mut csiphy_device, mut offset: i32, mut mask: *mut u64) -> i32 {
    let mut param: *mut cam_csiphy_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_csiphy_param);
    let mut phy_lane_sel_mask: u64 = (0 as u64);
    param = (((((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((offset) as isize))) as *mut cam_csiphy_param);
    if ((*(param)).csiphy_3phase) != 0 {
        if ((((((*(param)).lane_enable) as u64)) & ((2 as u64)))) != 0 {
            { let __old = phy_lane_sel_mask; let __nv = (__old | ((1 as u64))); phy_lane_sel_mask = __nv; __nv };
        }
        if ((((((*(param)).lane_enable) as u64)) & ((8 as u64)))) != 0 {
            { let __old = phy_lane_sel_mask; let __nv = (__old | ((2 as u64))); phy_lane_sel_mask = __nv; __nv };
        }
        if ((((((*(param)).lane_enable) as u64)) & ((32 as u64)))) != 0 {
            { let __old = phy_lane_sel_mask; let __nv = (__old | ((4 as u64))); phy_lane_sel_mask = __nv; __nv };
        }
        { let __old = phy_lane_sel_mask; let __nv = (__old << (((16 as i32)) as u32)); phy_lane_sel_mask = __nv; __nv };
    } else {
        if ((((((*(param)).lane_enable) as u64)) & ((1 as u64)))) != 0 {
            { let __old = phy_lane_sel_mask; let __nv = (__old | ((1 as u64))); phy_lane_sel_mask = __nv; __nv };
        }
        if ((((((*(param)).lane_enable) as u64)) & ((4 as u64)))) != 0 {
            { let __old = phy_lane_sel_mask; let __nv = (__old | ((2 as u64))); phy_lane_sel_mask = __nv; __nv };
        }
        if ((((((*(param)).lane_enable) as u64)) & ((16 as u64)))) != 0 {
            { let __old = phy_lane_sel_mask; let __nv = (__old | ((4 as u64))); phy_lane_sel_mask = __nv; __nv };
        }
        if ((((((*(param)).lane_enable) as u64)) & ((64 as u64)))) != 0 {
            { let __old = phy_lane_sel_mask; let __nv = (__old | ((8 as u64))); phy_lane_sel_mask = __nv; __nv };
        }
        { let __old = phy_lane_sel_mask; let __nv = (__old << (((24 as i32)) as u32)); phy_lane_sel_mask = __nv; __nv };
    }
    if ((((*(csiphy_dev)).soc_info).index) > ((((7 as i32)) as u32))) {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_format_secure_phy_lane_info\0".as_ptr()) as *const u8), (78 as i32), ((b"Invalid PHY index: %u\0".as_ptr()) as *const u8), ((*(csiphy_dev)).soc_info).index);
 };
        return ((22 as i32)).wrapping_neg();
    }
    { let __old = phy_lane_sel_mask; let __nv = (__old | ((((1 as u64)) << ((((*(csiphy_dev)).soc_info).index) as u32)))); phy_lane_sel_mask = __nv; __nv };
    (*(mask)) = phy_lane_sel_mask;
    { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_format_secure_phy_lane_info\0".as_ptr()) as *const u8), (86 as i32), ((b"Formatted PHY[%u] phy_lane_sel_mask: 0x%llx\0".as_ptr()) as *const u8), ((*(csiphy_dev)).soc_info).index, (*(mask)));
 };
}
 };
    return (0 as i32);
}

// source line 92
unsafe extern "C" fn cam_csiphy_get_session_index(mut csiphy_dev: *mut csiphy_device, mut lane_assign: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut param: *mut cam_csiphy_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_csiphy_param);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
            param = (((((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((i) as isize))) as *mut cam_csiphy_param);
            if (((((*(param)).lane_assign) as u32)) == (lane_assign)) {
                break '__kf_loop_1;
            }
        }
    }
    return i;
}

// source line 108
unsafe extern "C" fn cam_csiphy_populate_secure_info(mut csiphy_dev: *mut csiphy_device, mut data: *mut core::ffi::c_void) {
    let mut i: i32 = 0 as i32;
    let mut secure_info: *mut cam_csiphy_secure_info = ((data) as *mut cam_csiphy_secure_info);
    let mut param: *mut cam_csiphy_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_csiphy_param);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
            param = (((((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((i) as isize))) as *mut cam_csiphy_param);
            if ((((((*(param)).secure_mode) as i32)) != 0) && ((((((*(param)).lane_assign) as u32)) == ((*(secure_info)).lane_assign)))) {
                ((*(param)).secure_info).cdm_hw_idx_mask = (*(secure_info)).cdm_hw_idx_mask;
                ((*(param)).secure_info).csid_hw_idx_mask = (*(secure_info)).csid_hw_idx_mask;
                ((*(param)).secure_info).vc_mask = (*(secure_info)).vc_mask;
                ((*(param)).secure_info).phy_lane_sel_mask = (0 as u32);
                if (!((cam_csiphy_format_secure_phy_lane_info(csiphy_dev, i, (((&raw mut (*(param)).csiphy_phy_lane_sel_mask)) as *mut u64))) != 0)) {
                    (*(param)).secure_info_updated = ((1 as i32)) != 0;
                    { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_populate_secure_info\0".as_ptr()) as *const u8), (137 as i32), ((b"PHY[%d] secure info, phy_lane_mask: 0x%llx, ife: 0x%x, cdm: 0x%x, vc_mask: 0x%llx\0".as_ptr()) as *const u8), ((*(csiphy_dev)).soc_info).index, (*(param)).csiphy_phy_lane_sel_mask, ((*(param)).secure_info).csid_hw_idx_mask, ((*(param)).secure_info).cdm_hw_idx_mask, ((*(param)).secure_info).vc_mask);
 };
}
 };
                } else {
                    { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_populate_secure_info\0".as_ptr()) as *const u8), (142 as i32), ((b"Error in formatting PHY[%u] phy_lane_sel_mask: 0x%llx\0".as_ptr()) as *const u8), ((*(csiphy_dev)).soc_info).index, (*(param)).csiphy_phy_lane_sel_mask);
 };
                }
                break '__kf_loop_1;
            }
        }
    }
    if ((i) == ((3 as i32))) {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_populate_secure_info\0".as_ptr()) as *const u8), (149 as i32), ((b"No matching secure PHY for a session\0".as_ptr()) as *const u8));
 };
    }
}

// source line 153
#[inline(always)]
unsafe extern "C" fn cam_csiphy_drv_ops_util(mut halt: bool, mut csiphy_dev: *mut csiphy_device, mut param: *mut cam_csiphy_param, mut halt_resume_info: *mut cam_subdev_msg_phy_halt_resume_info) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut drv_idx: i32 = (*(param)).conn_csid_idx;
    let mut clk_rate: u64 = 0 as u64;
    if (((((!(((*(csiphy_dev)).soc_info).is_clk_drv_en))) || ((!((*(param)).use_hw_client_voting))))) || ((!((*(param)).is_drv_config_en)))) {
        return rc;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_drv_ops_util\0".as_ptr()) as *const u8), (168 as i32), ((b"PHY: %d, CSID: %d DRV info : use hw client %d, enable drv config %d, op=%s\0".as_ptr()) as *const u8), ((*(csiphy_dev)).soc_info).index, (*(param)).conn_csid_idx, (((*(param)).use_hw_client_voting) as i32), (((*(param)).is_drv_config_en) as i32), (if (((*(halt_resume_info)).csid_state) == ((((1 as i32)) as u32))) { ((b"HALT\0".as_ptr()) as *mut u8) } else { ((b"RESUME\0".as_ptr()) as *mut u8) }));
 };
}
 };
    if halt {
        clk_rate = ((*((((&raw mut (((*(csiphy_dev)).soc_info).applied_src_clk_rates).hw_client)) as *mut cam_soc_util_hw_client_clk_rates)).wrapping_offset((drv_idx) as isize))).high;
        rc = cam_soc_util_set_src_clk_rate((((&raw mut (*(csiphy_dev)).soc_info)) as *mut cam_hw_soc_info), ((1 as i32)).wrapping_neg(), clk_rate, (0 as u64));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_drv_ops_util\0".as_ptr()) as *const u8), (177 as i32), ((b"PHY[%d] CSID HALT: csiphy set_rate %ld failed rc: %d\0".as_ptr()) as *const u8), ((*(csiphy_dev)).soc_info).index, clk_rate, rc);
 };
        }
    } else {
        let mut src_idx: i32 = ((*(csiphy_dev)).soc_info).src_clk_idx;
        let mut lowest_clk_level: u32 = ((*(csiphy_dev)).soc_info).lowest_clk_level;
        clk_rate = (((*((((((((&raw mut ((*(csiphy_dev)).soc_info).clk_rate)) as *mut [i32; 32])).wrapping_offset((lowest_clk_level) as isize))) as *mut i32)).wrapping_offset((src_idx) as isize))) as u64);
        rc = cam_soc_util_set_src_clk_rate((((&raw mut (*(csiphy_dev)).soc_info)) as *mut cam_hw_soc_info), ((1 as i32)).wrapping_neg(), clk_rate, (0 as u64));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_drv_ops_util\0".as_ptr()) as *const u8), (188 as i32), ((b"PHY[%d] CSID RESUME: csiphy _set_rate %ld failed rc: %d\0".as_ptr()) as *const u8), ((*(csiphy_dev)).soc_info).index, clk_rate, rc);
 };
        }
    }
    return rc;
}

// source line 194
unsafe extern "C" fn cam_csiphy_subdev_handle_message(mut sd: *mut v4l2_subdev, mut message_type: u32, mut data: *mut core::ffi::c_void) {
    let mut csiphy_dev: *mut csiphy_device = ((v4l2_get_subdevdata(((sd) as *const v4l2_subdev))) as *mut csiphy_device);
    let mut phy_idx: u32 = 0 as u32;
    let mut rc: i32 = (0 as i32);
    if (!(!(data).is_null())) {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_subdev_handle_message\0".as_ptr()) as *const u8), (202 as i32), ((b"Empty Payload\0".as_ptr()) as *const u8));
 };
        return;
    }
    if (!(!(csiphy_dev).is_null())) {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_subdev_handle_message\0".as_ptr()) as *const u8), (207 as i32), ((b"csiphy_dev ptr is NULL\0".as_ptr()) as *const u8));
 };
        return;
    }
    phy_idx = (*(((data) as *mut u32)));
    if ((phy_idx) != (((*(csiphy_dev)).soc_info).index)) {
        { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_subdev_handle_message\0".as_ptr()) as *const u8), (214 as i32), ((b"Current HW IDX: %u, Expected IDX: %u\0".as_ptr()) as *const u8), ((*(csiphy_dev)).soc_info).index, phy_idx);
 };
}
 };
        return;
    }
    match ((message_type) as i128) {
        1 => '__kf_sw_1: {
            {
                cam_csiphy_trigger_reg_dump(csiphy_dev);
                cam_csiphy_clk_dump(csiphy_dev);
                break '__kf_sw_1;
            }
        },
        2 => '__kf_sw_1: {
            {
                cam_csiphy_trigger_reg_dump(csiphy_dev);
                cam_csiphy_clk_dump(csiphy_dev);
                if (!((*(csiphy_dev)).skip_aux_settings)) {
                    cam_csiphy_update_auxiliary_mask(csiphy_dev);
                    { cam_print_log((3 as i32), (15 as i32), (3 as i32), ((b"cam_csiphy_subdev_handle_message\0".as_ptr()) as *const u8), (234 as i32), ((b"CSIPHY[%u] updating aux settings for data rate idx: %u\0".as_ptr()) as *const u8), ((*(csiphy_dev)).soc_info).index, (((*(csiphy_dev)).curr_data_rate_idx) as i32));
 };
                }
                break '__kf_sw_1;
            }
        },
        3 => '__kf_sw_1: {
            {
                cam_csiphy_populate_secure_info(csiphy_dev, data);
                break '__kf_sw_1;
            }
        },
        4 => '__kf_sw_1: {
            {
                let mut conn_csid_info: *mut cam_subdev_msg_phy_conn_csid_info = ((data) as *mut cam_subdev_msg_phy_conn_csid_info);
                let mut idx: i32 = 0 as i32;
                let mut param: *mut cam_csiphy_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_csiphy_param);
                idx = cam_csiphy_get_session_index(csiphy_dev, (*(conn_csid_info)).lane_cfg);
                if ((idx) >= ((3 as i32))) {
                    { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_subdev_handle_message\0".as_ptr()) as *const u8), (252 as i32), ((b"Phy session not found %d %d\0".as_ptr()) as *const u8), ((*(csiphy_dev)).soc_info).index, (*(conn_csid_info)).lane_cfg);
 };
                    break '__kf_sw_1;
                }
                param = (((((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((idx) as isize))) as *mut cam_csiphy_param);
                (*(param)).conn_csid_idx = (*(conn_csid_info)).core_idx;
                { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_subdev_handle_message\0".as_ptr()) as *const u8), (260 as i32), ((b"PHY: %d, CSID: %d connected\0".as_ptr()) as *const u8), ((*(csiphy_dev)).soc_info).index, (*(param)).conn_csid_idx);
 };
}
 };
                break '__kf_sw_1;
            }
        },
        5 => '__kf_sw_1: {
            {
                let mut drv_info: *mut cam_subdev_msg_phy_drv_info = ((data) as *mut cam_subdev_msg_phy_drv_info);
                let mut idx: i32 = 0 as i32;
                let mut param: *mut cam_csiphy_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_csiphy_param);
                idx = cam_csiphy_get_session_index(csiphy_dev, (*(drv_info)).lane_cfg);
                if ((idx) >= ((3 as i32))) {
                    { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_subdev_handle_message\0".as_ptr()) as *const u8), (272 as i32), ((b"Phy session not found %d %d\0".as_ptr()) as *const u8), ((*(csiphy_dev)).soc_info).index, (*(drv_info)).lane_cfg);
 };
                    break '__kf_sw_1;
                }
                param = (((((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((idx) as isize))) as *mut cam_csiphy_param);
                (*(param)).is_drv_config_en = (*(drv_info)).is_drv_config_en;
                (*(param)).use_hw_client_voting = (*(drv_info)).use_hw_client_voting;
                { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_subdev_handle_message\0".as_ptr()) as *const u8), (283 as i32), ((b"PHY: %d, CSID: %d DRV info : use hw client %d, enable drv config %d\0".as_ptr()) as *const u8), ((*(csiphy_dev)).soc_info).index, (*(param)).conn_csid_idx, (((*(param)).use_hw_client_voting) as i32), (((*(param)).is_drv_config_en) as i32));
 };
}
 };
                break '__kf_sw_1;
            }
        },
        6 => '__kf_sw_1: {
            {
                let mut halt_resume_info: *mut cam_subdev_msg_phy_halt_resume_info = ((data) as *mut cam_subdev_msg_phy_halt_resume_info);
                let mut idx: i32 = 0 as i32;
                let mut param: *mut cam_csiphy_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_csiphy_param);
                let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*(csiphy_dev)).soc_info)) as *mut cam_hw_soc_info);
                idx = cam_csiphy_get_session_index(csiphy_dev, (*(halt_resume_info)).lane_cfg);
                if ((idx) >= ((3 as i32))) {
                    { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_subdev_handle_message\0".as_ptr()) as *const u8), (297 as i32), ((b"Phy session not found %d %d\0".as_ptr()) as *const u8), ((*(csiphy_dev)).soc_info).index, (*(halt_resume_info)).lane_cfg);
 };
                    break '__kf_sw_1;
                }
                param = (((((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((idx) as isize))) as *mut cam_csiphy_param);
                if (((*(halt_resume_info)).csid_state) == ((((1 as i32)) as u32))) {
                    if (*(halt_resume_info)).reset_resume_phy {
                        cam_csiphy_reset(csiphy_dev);
                    }
                    if (*(halt_resume_info)).do_drv_ops {
                        rc = cam_csiphy_drv_ops_util(((1 as i32)) != 0, csiphy_dev, param, halt_resume_info);
                    }
                } else {
                    if (((*(halt_resume_info)).csid_state) == ((((2 as i32)) as u32))) {
                        if (*(halt_resume_info)).reset_resume_phy {
                            rc = cam_csiphy_release_from_reset_state(csiphy_dev, ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base, idx);
                        }
                        if (*(halt_resume_info)).do_drv_ops {
                            rc = cam_csiphy_drv_ops_util(((0 as i32)) != 0, csiphy_dev, param, halt_resume_info);
                        }
                    } else {
                        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_subdev_handle_message\0".as_ptr()) as *const u8), (320 as i32), ((b"CSIPHY:%d Failed to handle CSID halt resume csid_state: %d\0".as_ptr()) as *const u8), phy_idx, (*(halt_resume_info)).csid_state);
 };
                    }
                }
                break '__kf_sw_1;
            }
        },
        8 => '__kf_sw_1: {
            {
                cam_csiphy_update_qmargin_csid_vals(data, ((phy_idx) as i32));
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 334
unsafe extern "C" fn cam_csiphy_debug_register(mut csiphy_dev: *mut csiphy_device) -> i32 {
    let mut dbgfileptr: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    let mut debugfs_name: [u8; 10] = core::mem::zeroed::<[u8; 10]>();
    if (!(!(csiphy_dev).is_null())) {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_debug_register\0".as_ptr()) as *const u8), (340 as i32), ((b"null CSIPHY dev ptr\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(cam_debugfs_available())) {
        return (0 as i32);
    }
    if (!(!(root_dentry).is_null())) {
        if (cam_debugfs_create_subdir(((b"csiphy\0".as_ptr()) as *const u8), (((&raw mut (dbgfileptr))) as *mut *mut dentry))) != 0 {
            { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_debug_register\0".as_ptr()) as *const u8), (350 as i32), ((b"Debugfs could not create directory!\0".as_ptr()) as *const u8));
 };
            return ((2 as i32)).wrapping_neg();
        }
        root_dentry = dbgfileptr;
    }
    snprintf((((&raw mut (debugfs_name))) as *mut u8), (((10 as i32)) as u64), ((b"CSIPHY%d\0".as_ptr()) as *const u8), ((*(csiphy_dev)).soc_info).index);
    dbgfileptr = debugfs_create_dir((((((&raw mut (debugfs_name))) as *mut u8)) as *const u8), root_dentry);
    if __kforge_is_err(((dbgfileptr) as *const core::ffi::c_void)) {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_debug_register\0".as_ptr()) as *const u8), (362 as i32), ((b"Could not create a debugfs PHY indx subdirectory. rc: %ld\0".as_ptr()) as *const u8), dbgfileptr);
 };
        return ((2 as i32)).wrapping_neg();
    }
    debugfs_create_bool(((b"en_common_status_reg_dump\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dbgfileptr, (((&raw mut (*(csiphy_dev)).en_common_status_reg_dump)) as *mut bool));
    debugfs_create_bool(((b"en_lane_status_reg_dump\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dbgfileptr, (((&raw mut (*(csiphy_dev)).en_lane_status_reg_dump)) as *mut bool));
    debugfs_create_bool(((b"en_full_phy_reg_dump\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dbgfileptr, (((&raw mut (*(csiphy_dev)).en_full_phy_reg_dump)) as *mut bool));
    debugfs_create_bool(((b"skip_aux_settings\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dbgfileptr, (((&raw mut (*(csiphy_dev)).skip_aux_settings)) as *mut bool));
    return (0 as i32);
}

// source line 381
unsafe extern "C" fn cam_csiphy_debug_unregister() {
    root_dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
}

// source line 386
unsafe extern "C" fn cam_csiphy_subdev_close_internal(mut sd: *mut v4l2_subdev, mut fh: *mut v4l2_subdev_fh) -> i32 {
    let mut csiphy_dev: *mut csiphy_device = ((v4l2_get_subdevdata(((sd) as *const v4l2_subdev))) as *mut csiphy_device);
    if (!(!(csiphy_dev).is_null())) {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_subdev_close_internal\0".as_ptr()) as *const u8), (393 as i32), ((b"csiphy_dev ptr is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(csiphy_dev)).mutex)) as *mut mutex));
    cam_csiphy_shutdown(csiphy_dev);
    mutex_unlock((((&raw mut (*(csiphy_dev)).mutex)) as *mut mutex));
    return (0 as i32);
}

// source line 404
unsafe extern "C" fn cam_csiphy_subdev_close(mut sd: *mut v4l2_subdev, mut fh: *mut v4l2_subdev_fh) -> i32 {
    let mut crm_active: bool = cam_req_mgr_is_open();
    if crm_active {
        { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_subdev_close\0".as_ptr()) as *const u8), (410 as i32), ((b"CRM is ACTIVE, close should be from CRM\0".as_ptr()) as *const u8));
 };
}
 };
        return (0 as i32);
    }
    return cam_csiphy_subdev_close_internal(sd, fh);
}

// source line 417
unsafe extern "C" fn cam_csiphy_subdev_ioctl(mut sd: *mut v4l2_subdev, mut cmd: u32, mut arg: *mut core::ffi::c_void) -> i64 {
    let mut csiphy_dev: *mut csiphy_device = ((v4l2_get_subdevdata(((sd) as *const v4l2_subdev))) as *mut csiphy_device);
    let mut rc: i32 = (0 as i32);
    if (!(!(csiphy_dev).is_null())) {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_subdev_ioctl\0".as_ptr()) as *const u8), (424 as i32), ((b"csiphy_dev ptr is NULL\0".as_ptr()) as *const u8));
 };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    match ((cmd) as i128) {
        3222820544 => '__kf_sw_1: {
            rc = cam_csiphy_core_cfg(((csiphy_dev) as *mut core::ffi::c_void), arg);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_subdev_ioctl\0".as_ptr()) as *const u8), (433 as i32), ((b"Failed in configuring the device: %d\0".as_ptr()) as *const u8), rc);
 };
            }
            break '__kf_sw_1;
        },
        263 => '__kf_sw_1: {
            if (!(cam_req_mgr_is_shutdown())) {
                { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_csiphy_subdev_ioctl\0".as_ptr()) as *const u8), (437 as i32), ((b"SD shouldn't come from user space\0".as_ptr()) as *const u8));
 };
                return (0 as i64);
            }
            rc = cam_csiphy_subdev_close_internal(sd, (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_subdev_fh));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_subdev_ioctl\0".as_ptr()) as *const u8), (444 as i32), ((b"Wrong ioctl : %d\0".as_ptr()) as *const u8), cmd);
 };
            rc = ((515 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ((rc) as i64);
}

// source line 511
unsafe extern "C" fn cam_csiphy_component_bind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut cpas_parms: cam_cpas_register_params = core::mem::zeroed::<cam_cpas_register_params>();
    let mut new_csiphy_dev: *mut csiphy_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut csiphy_device);
    let mut rc: i32 = 0 as i32;
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut wq_name: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut i: i32 = 0 as i32;
    let mut ts_start: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts_end: timespec64 = core::mem::zeroed::<timespec64>();
    let mut microsec: i64 = 0 as i64;
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_csiphy_no_resource: {
        '__lbl_csiphy_unregister_subdev: {
            '__lbl_cpas_unregister: {
                rc = (0 as i32);
                pdev = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
                microsec = (0 as i64);
                ktime_get_real_ts64((((&raw mut (ts_start))) as *mut timespec64));
                new_csiphy_dev = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (4504u64), (3264 as u32))) as *mut csiphy_device);
                if (!(!(new_csiphy_dev).is_null())) {
                    return ((12 as i32)).wrapping_neg();
                }
                {
                    __mutex_init((((&raw mut (*(new_csiphy_dev)).mutex)) as *mut mutex), ((b"&new_csiphy_dev->mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                }
                ((*(new_csiphy_dev)).v4l2_dev_str).pdev = pdev;
                ((*(new_csiphy_dev)).soc_info).pdev = pdev;
                ((*(new_csiphy_dev)).soc_info).dev = (((&raw mut (*(pdev)).dev)) as *mut device);
                ((*(new_csiphy_dev)).soc_info).dev_name = (*(pdev)).name;
                (*(new_csiphy_dev)).ref_count = (0 as i32);
                (*(new_csiphy_dev)).current_data_rate = (0 as u64);
                (*(new_csiphy_dev)).curr_clk_vote_level = (0 as u32);
                rc = cam_csiphy_parse_dt_info(pdev, new_csiphy_dev);
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_component_bind\0".as_ptr()) as *const u8), (541 as i32), ((b"DT parsing failed: %d\0".as_ptr()) as *const u8), rc);
 };
                    break '__lbl_csiphy_no_resource;
                }
                if ((((((*(new_csiphy_dev)).soc_info).index) == ((((4 as i32)) as u32)))) && ((!(cam_cpas_is_feature_supported((((7 as i32)) as u32), (((((1 as i32)) << ((((*(new_csiphy_dev)).soc_info).index) as u32))) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32)))))) {
                    { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_component_bind\0".as_ptr()) as *const u8), (551 as i32), ((b"PHY%d is not supported\0".as_ptr()) as *const u8), ((*(new_csiphy_dev)).soc_info).index);
 };
                    break '__lbl_csiphy_no_resource;
                }
                if cam_cpas_query_domain_id_security_support() {
                    (*(new_csiphy_dev)).domain_id_security = ((1 as i32)) != 0;
                }
                ((*(new_csiphy_dev)).v4l2_dev_str).internal_ops = (((&raw const (csiphy_subdev_intern_ops))) as *const v4l2_subdev_internal_ops);
                ((*(new_csiphy_dev)).v4l2_dev_str).ops = (((&raw const (csiphy_subdev_ops))) as *const v4l2_subdev_ops);
                snprintf((((&raw mut (*(new_csiphy_dev)).device_name)) as *mut u8), (((20 as i32)) as u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"cam-csiphy-driver\0".as_ptr()) as *mut u8), ((*(new_csiphy_dev)).soc_info).index);
                ((*(new_csiphy_dev)).v4l2_dev_str).name = (((&raw mut (*(new_csiphy_dev)).device_name)) as *mut u8);
                ((*(new_csiphy_dev)).v4l2_dev_str).sd_flags = (12 as u32);
                ((*(new_csiphy_dev)).v4l2_dev_str).ent_function = (((65544 as i32)) as u32);
                ((*(new_csiphy_dev)).v4l2_dev_str).msg_cb = Some(cam_csiphy_subdev_handle_message);
                ((*(new_csiphy_dev)).v4l2_dev_str).token = ((new_csiphy_dev) as *mut core::ffi::c_void);
                ((*(new_csiphy_dev)).v4l2_dev_str).close_seq_prior = (((1 as i32)) as u32);
                rc = cam_register_subdev((((&raw mut (*(new_csiphy_dev)).v4l2_dev_str)) as *mut cam_subdev));
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_component_bind\0".as_ptr()) as *const u8), (581 as i32), ((b"cam_register_subdev Failed rc: %d\0".as_ptr()) as *const u8), rc);
 };
                    break '__lbl_csiphy_no_resource;
                }
                platform_set_drvdata(pdev, (((((&raw mut ((*(new_csiphy_dev)).v4l2_dev_str).sd)) as *mut v4l2_subdev)) as *mut core::ffi::c_void));
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
                        (((*((((&raw mut (*(new_csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((i) as isize))).hdl_data).device_hdl = ((1 as i32)).wrapping_neg();
                        (((*((((&raw mut (*(new_csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((i) as isize))).hdl_data).session_hdl = ((1 as i32)).wrapping_neg();
                        ((*((((&raw mut (*(new_csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((i) as isize))).csiphy_3phase = ((1 as i32)).wrapping_neg();
                        ((*((((&raw mut (*(new_csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((i) as isize))).data_rate = (0 as u64);
                        ((*((((&raw mut (*(new_csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((i) as isize))).settle_time = (0 as u64);
                        ((*((((&raw mut (*(new_csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((i) as isize))).lane_cnt = (0 as u8);
                        ((*((((&raw mut (*(new_csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((i) as isize))).lane_assign = (0 as u16);
                        ((*((((&raw mut (*(new_csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((i) as isize))).lane_enable = (0 as u32);
                        ((*((((&raw mut (*(new_csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((i) as isize))).mipi_flags = (0 as u16);
                        ((*((((&raw mut (*(new_csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((i) as isize))).conn_csid_idx = ((1 as i32)).wrapping_neg();
                        ((*((((&raw mut (*(new_csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((i) as isize))).use_hw_client_voting = ((0 as i32)) != 0;
                        ((*((((&raw mut (*(new_csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((i) as isize))).is_drv_config_en = ((0 as i32)) != 0;
                    }
                }
                ((*(new_csiphy_dev)).ops).get_dev_info = (Option::<unsafe extern "C" fn(*mut cam_req_mgr_device_info) -> i32>::None);
                ((*(new_csiphy_dev)).ops).link_setup = (Option::<unsafe extern "C" fn(*mut cam_req_mgr_core_dev_link_setup) -> i32>::None);
                ((*(new_csiphy_dev)).ops).apply_req = (Option::<unsafe extern "C" fn(*mut cam_req_mgr_apply_request) -> i32>::None);
                (*(new_csiphy_dev)).acquire_count = (0 as u32);
                (*(new_csiphy_dev)).start_dev_count = (0 as u32);
                (*(new_csiphy_dev)).preamble_enable = (0 as u16);
                (cpas_parms).cam_cpas_client_cb = (Option::<unsafe extern "C" fn(u32, *mut core::ffi::c_void, *mut cam_cpas_irq_data) -> bool>::None);
                (cpas_parms).cell_index = ((*(new_csiphy_dev)).soc_info).index;
                (cpas_parms).dev = (((&raw mut (*(pdev)).dev)) as *mut device);
                (cpas_parms).userdata = ((new_csiphy_dev) as *mut core::ffi::c_void);
                sized_strscpy((((&raw mut (cpas_parms).identifier)) as *mut u8), ((b"csiphy\0".as_ptr()) as *const u8), (((128 as i32)) as u64));
                rc = cam_cpas_register_client((((&raw mut (cpas_parms))) as *mut cam_cpas_register_params));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_component_bind\0".as_ptr()) as *const u8), (619 as i32), ((b"CPAS registration failed rc: %d\0".as_ptr()) as *const u8), rc);
 };
                    break '__lbl_csiphy_unregister_subdev;
                }
                { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_component_bind\0".as_ptr()) as *const u8), (624 as i32), ((b"CPAS registration successful handle=%d\0".as_ptr()) as *const u8), (cpas_parms).client_handle);
 };
}
 };
                (*(new_csiphy_dev)).cpas_handle = (cpas_parms).client_handle;
                snprintf((((&raw mut (wq_name))) as *mut u8), (((32 as i32)) as u64), ((b"%s%d%s\0".as_ptr()) as *const u8), ((b"csiphy\0".as_ptr()) as *mut u8), ((*(new_csiphy_dev)).soc_info).index, ((b"_wq\0".as_ptr()) as *mut u8));
                rc = cam_csiphy_register_baseaddress(new_csiphy_dev);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_component_bind\0".as_ptr()) as *const u8), (632 as i32), ((b"Failed to register baseaddress, rc: %d\0".as_ptr()) as *const u8), rc);
 };
                    break '__lbl_cpas_unregister;
                }
                { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_component_bind\0".as_ptr()) as *const u8), (637 as i32), ((b"%s component bound successfully\0".as_ptr()) as *const u8), (*(pdev)).name);
 };
}
 };
                cam_csiphy_debug_register(new_csiphy_dev);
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
            } // label: cpas_unregister
            cam_cpas_unregister_client((*(new_csiphy_dev)).cpas_handle);
        } // label: csiphy_unregister_subdev
        cam_unregister_subdev((((&raw mut (*(new_csiphy_dev)).v4l2_dev_str)) as *mut cam_subdev));
    } // label: csiphy_no_resource
    mutex_destroy((((&raw mut (*(new_csiphy_dev)).mutex)) as *mut mutex));
    devm_kfree((((&raw mut (*(pdev)).dev)) as *mut device), ((new_csiphy_dev) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 656
unsafe extern "C" fn cam_csiphy_component_unbind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) {
    let mut pdev: *mut platform_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    let mut subdev: *mut v4l2_subdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_subdev);
    let mut csiphy_dev: *mut csiphy_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut csiphy_device);
    subdev = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut v4l2_subdev);
    if (!(!(subdev).is_null())) {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_component_unbind\0".as_ptr()) as *const u8), (667 as i32), ((b"Error No data in subdev\0".as_ptr()) as *const u8));
 };
        return;
    }
    csiphy_dev = ((v4l2_get_subdevdata(((subdev) as *const v4l2_subdev))) as *mut csiphy_device);
    if (!(!(csiphy_dev).is_null())) {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_component_unbind\0".as_ptr()) as *const u8), (674 as i32), ((b"Error No data in csiphy_dev\0".as_ptr()) as *const u8));
 };
        return;
    }
    if (!(!(csiphy_dev).is_null())) {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_component_unbind\0".as_ptr()) as *const u8), (679 as i32), ((b"csiphy_dev ptr is NULL\0".as_ptr()) as *const u8));
 };
        return;
    }
    cam_csiphy_debug_unregister();
    { cam_print_log((3 as i32), (15 as i32), (3 as i32), ((b"cam_csiphy_component_unbind\0".as_ptr()) as *const u8), (684 as i32), ((b"Unbind CSIPHY component\0".as_ptr()) as *const u8));
 };
    cam_cpas_unregister_client((*(csiphy_dev)).cpas_handle);
    cam_csiphy_soc_release(csiphy_dev);
    mutex_lock((((&raw mut (*(csiphy_dev)).mutex)) as *mut mutex));
    cam_csiphy_shutdown(csiphy_dev);
    mutex_unlock((((&raw mut (*(csiphy_dev)).mutex)) as *mut mutex));
    cam_unregister_subdev((((&raw mut (*(csiphy_dev)).v4l2_dev_str)) as *mut cam_subdev));
    platform_set_drvdata(pdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    v4l2_set_subdevdata((((&raw mut ((*(csiphy_dev)).v4l2_dev_str).sd)) as *mut v4l2_subdev), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    devm_kfree((((&raw mut (*(pdev)).dev)) as *mut device), ((csiphy_dev) as *const core::ffi::c_void));
}

// source line 701
unsafe extern "C" fn cam_csiphy_platform_probe(mut pdev: *mut platform_device) -> i32 {
    let mut rc: i32 = (0 as i32);
    { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_platform_probe\0".as_ptr()) as *const u8), (705 as i32), ((b"Adding CSIPHY component\0".as_ptr()) as *const u8));
 };
}
 };
    rc = component_add((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_csiphy_component_ops))) as *const component_ops));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_platform_probe\0".as_ptr()) as *const u8), (708 as i32), ((b"failed to add component rc: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 714
unsafe extern "C" fn cam_csiphy_device_remove(mut pdev: *mut platform_device) {
    component_del((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_csiphy_component_ops))) as *const component_ops));
}

// source line 737
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_csiphy_init_module() -> i32 {
    return __platform_driver_register((((&raw mut (csiphy_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"camera\0".as_ptr()) as *const u8));
}

// source line 742
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_csiphy_exit_module() {
    platform_driver_unregister((((&raw mut (csiphy_driver))) as *mut platform_driver));
}

