// ===========================================================================
// LAYER 1: Module Core Logic — cam_vfe_bus
// Source: qcom/opensource/camera-kernel/drivers/cam_isp/isp_hw_mgr/isp_hw/vfe_hw/vfe_bus/cam_vfe_bus.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 13
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_bus_init(mut bus_version: u32, mut bus_type: i32, mut soc_info: *mut cam_hw_soc_info, mut hw_intf: *mut cam_hw_intf, mut bus_hw_info: *mut core::ffi::c_void, mut vfe_irq_controller: *mut core::ffi::c_void, mut vfe_bus: *mut *mut cam_vfe_bus) -> i32 {
    let mut rc: i32 = ((19 as i32)).wrapping_neg();
    match ((bus_type) as i128) {
        0 => '__kf_sw_1: {
            match ((bus_version) as i128) {
                8192 => '__kf_sw_2: {
                    rc = cam_vfe_bus_ver2_init(soc_info, hw_intf, bus_hw_info, vfe_irq_controller, vfe_bus);
                    break '__kf_sw_2;
                },
                12288 => '__kf_sw_2: {
                    rc = cam_vfe_bus_ver3_init(soc_info, hw_intf, bus_hw_info, vfe_irq_controller, vfe_bus);
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_init\0".as_ptr()) as *const u8), (36 as i32), ((b"Unsupported Bus WR Version 0x%x\0".as_ptr()) as *const u8), bus_version);
 };
                    break '__kf_sw_2;
                },
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            match ((bus_version) as i128) {
                4096 => '__kf_sw_3: {
                    rc = cam_vfe_bus_rd_ver1_init(soc_info, hw_intf, bus_hw_info, vfe_irq_controller, vfe_bus);
                    break '__kf_sw_3;
                },
                _ => '__kf_sw_3: {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_init\0".as_ptr()) as *const u8), (49 as i32), ((b"Unsupported Bus RD Version 0x%x\0".as_ptr()) as *const u8), bus_version);
 };
                    break '__kf_sw_3;
                },
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_init\0".as_ptr()) as *const u8), (54 as i32), ((b"Unsupported Bus type %d\0".as_ptr()) as *const u8), bus_type);
 };
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 61
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_bus_deinit(mut bus_version: u32, mut vfe_bus: *mut *mut cam_vfe_bus) -> i32 {
    let mut rc: i32 = ((19 as i32)).wrapping_neg();
    match ((bus_version) as i128) {
        8192 => '__kf_sw_1: {
            rc = cam_vfe_bus_ver2_deinit(vfe_bus);
            break '__kf_sw_1;
        },
        12288 => '__kf_sw_1: {
            rc = cam_vfe_bus_ver3_deinit(vfe_bus);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_deinit\0".as_ptr()) as *const u8), (74 as i32), ((b"Unsupported Bus Version %x\0".as_ptr()) as *const u8), bus_version);
 };
            break '__kf_sw_1;
        },
    }
    return rc;
}

