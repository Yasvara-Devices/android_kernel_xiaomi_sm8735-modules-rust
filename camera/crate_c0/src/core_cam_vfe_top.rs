// ===========================================================================
// LAYER 1: Module Core Logic — cam_vfe_top
// Source: qcom/opensource/camera-kernel/drivers/cam_isp/isp_hw_mgr/isp_hw/vfe_hw/vfe_top/cam_vfe_top.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 12
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_top_init(mut top_version: u32, mut soc_info: *mut cam_hw_soc_info, mut hw_intf: *mut cam_hw_intf, mut top_hw_info: *mut core::ffi::c_void, mut vfe_irq_controller: *mut core::ffi::c_void, mut vfe_top: *mut *mut cam_vfe_top) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    match ((top_version) as i128) {
        2097152 => '__kf_sw_1: {
            rc = cam_vfe_top_ver2_init(soc_info, hw_intf, top_hw_info, vfe_irq_controller, vfe_top);
            break '__kf_sw_1;
        },
        3145728 => '__kf_sw_1: {
            rc = cam_vfe_top_ver3_init(soc_info, hw_intf, top_hw_info, vfe_irq_controller, vfe_top);
            break '__kf_sw_1;
        },
        4194304 => '__kf_sw_1: {
            rc = cam_vfe_top_ver4_init(soc_info, hw_intf, top_hw_info, vfe_irq_controller, vfe_top);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_init\0".as_ptr()) as *const u8), (35 as i32), ((b"Error! Unsupported Version %x\0".as_ptr()) as *const u8), top_version);
 };
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 42
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_top_deinit(mut top_version: u32, mut vfe_top: *mut *mut cam_vfe_top) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    match ((top_version) as i128) {
        2097152 => '__kf_sw_1: {
            rc = cam_vfe_top_ver2_deinit(vfe_top);
            break '__kf_sw_1;
        },
        3145728 => '__kf_sw_1: {
            rc = cam_vfe_top_ver3_deinit(vfe_top);
            break '__kf_sw_1;
        },
        4194304 => '__kf_sw_1: {
            rc = cam_vfe_top_ver4_deinit(vfe_top);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_deinit\0".as_ptr()) as *const u8), (58 as i32), ((b"Error! Unsupported Version %x\0".as_ptr()) as *const u8), top_version);
 };
            break '__kf_sw_1;
        },
    }
    return rc;
}

