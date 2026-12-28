// ===========================================================================
// LAYER 1: Module Core Logic — cam_isp_hw_mgr
// Source: qcom/opensource/camera-kernel/drivers/cam_isp/isp_hw_mgr/cam_isp_hw_mgr.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 13
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_isp_hw_mgr_init(mut device_name_str: *const u8, mut hw_mgr: *mut cam_hw_mgr_intf, mut iommu_hdl: *mut i32, mut isp_device_type: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    if ((!(strnstr(device_name_str, ((b"ife\0".as_ptr()) as *const u8), strlen(device_name_str))).is_null()) || (!(strnstr(device_name_str, ((b"mc_tfe\0".as_ptr()) as *const u8), strlen(device_name_str))).is_null())) {
        rc = cam_ife_hw_mgr_init(hw_mgr, iommu_hdl, isp_device_type);
    } else {
        if !(strnstr(device_name_str, ((b"tfe\0".as_ptr()) as *const u8), strlen(device_name_str))).is_null() {
            rc = cam_tfe_hw_mgr_init(hw_mgr, iommu_hdl);
        } else {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_hw_mgr_init\0".as_ptr()) as *const u8), (24 as i32), ((b"Invalid ISP hw type :%s\0".as_ptr()) as *const u8), device_name_str);
 };
            rc = ((22 as i32)).wrapping_neg();
        }
    }
    return rc;
}

// source line 31
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_isp_hw_mgr_deinit(mut device_name_str: *const u8) {
    if !(strnstr(device_name_str, ((b"ife\0".as_ptr()) as *const u8), strlen(device_name_str))).is_null() {
        cam_ife_hw_mgr_deinit();
    } else {
        if !(strnstr(device_name_str, ((b"tfe\0".as_ptr()) as *const u8), strlen(device_name_str))).is_null() {
            cam_tfe_hw_mgr_deinit();
        } else {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_hw_mgr_deinit\0".as_ptr()) as *const u8), (38 as i32), ((b"Invalid ISP hw type :%s\0".as_ptr()) as *const u8), device_name_str);
 };
        }
    }
}

