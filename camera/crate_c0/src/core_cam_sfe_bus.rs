// ===========================================================================
// LAYER 1: Module Core Logic — cam_sfe_bus
// Source: qcom/opensource/camera-kernel/drivers/cam_isp/isp_hw_mgr/isp_hw/sfe_hw/sfe_bus/cam_sfe_bus.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 12
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sfe_bus_init(mut bus_version: u32, mut bus_type: i32, mut soc_info: *mut cam_hw_soc_info, mut hw_intf: *mut cam_hw_intf, mut bus_hw_info: *mut core::ffi::c_void, mut sfe_irq_controller: *mut core::ffi::c_void, mut sfe_bus: *mut *mut cam_sfe_bus) -> i32 {
    let mut rc: i32 = ((19 as i32)).wrapping_neg();
    match ((bus_type) as i128) {
        0 => '__kf_sw_1: {
            match ((bus_version) as i128) {
                4096 => '__kf_sw_2: {
                    rc = cam_sfe_bus_wr_init(soc_info, hw_intf, bus_hw_info, sfe_irq_controller, sfe_bus);
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_init\0".as_ptr()) as *const u8), (32 as i32), ((b"Unsupported Bus WR Version 0x%x\0".as_ptr()) as *const u8), bus_version);
 };
                    break '__kf_sw_2;
                },
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            match ((bus_version) as i128) {
                4096 => '__kf_sw_3: {
                    rc = cam_sfe_bus_rd_init(soc_info, hw_intf, bus_hw_info, sfe_irq_controller, sfe_bus);
                    break '__kf_sw_3;
                },
                _ => '__kf_sw_3: {
                    { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_init\0".as_ptr()) as *const u8), (44 as i32), ((b"Unsupported Bus RD Version 0x%x\0".as_ptr()) as *const u8), bus_version);
 };
                    break '__kf_sw_3;
                },
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_init\0".as_ptr()) as *const u8), (49 as i32), ((b"Unsupported Bus type %d\0".as_ptr()) as *const u8), bus_type);
 };
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 56
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sfe_bus_deinit(mut bus_version: u32, mut bus_type: i32, mut sfe_bus: *mut *mut cam_sfe_bus) -> i32 {
    let mut rc: i32 = ((19 as i32)).wrapping_neg();
    match ((bus_type) as i128) {
        0 => '__kf_sw_1: {
            match ((bus_version) as i128) {
                4096 => '__kf_sw_2: {
                    rc = cam_sfe_bus_wr_deinit(sfe_bus);
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_deinit\0".as_ptr()) as *const u8), (71 as i32), ((b"Unsupported Bus WR Version 0x%x\0".as_ptr()) as *const u8), bus_version);
 };
                    break '__kf_sw_2;
                },
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            match ((bus_version) as i128) {
                4096 => '__kf_sw_3: {
                    rc = cam_sfe_bus_rd_deinit(sfe_bus);
                    break '__kf_sw_3;
                },
                _ => '__kf_sw_3: {
                    { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_deinit\0".as_ptr()) as *const u8), (82 as i32), ((b"Unsupported Bus RD Version 0x%x\0".as_ptr()) as *const u8), bus_version);
 };
                    break '__kf_sw_3;
                },
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_deinit\0".as_ptr()) as *const u8), (87 as i32), ((b"Unsupported Bus type %d\0".as_ptr()) as *const u8), bus_type);
 };
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 94
#[inline(always)]
unsafe extern "C" fn __cam_sfe_bus_validate_alloc_type(mut alloc_type: u32) -> i32 {
    if ((((alloc_type) >= ((0 as u32)))) && (((alloc_type) <= ((((8 as i32)) as u32))))) {
        return (1 as i32);
    } else {
        return (0 as i32);
    }
    0 as i32
}

// source line 104
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sfe_bus_parse_cache_cfg(mut is_read: bool, mut debug_val: u32, mut dbg_cfg: *mut cam_sfe_bus_cache_dbg_cfg) {
    let mut scratch_alloc_shift: u32 = 0 as u32;
    let mut buf_alloc_shift: u32 = 0 as u32;
    let mut scratch_cfg: u32 = 0 as u32;
    let mut buf_cfg: u32 = 0 as u32;
    let mut alloc_type: u32 = 0 as u32;
    '__lbl_end: {
        scratch_alloc_shift = (0 as u32);
        buf_alloc_shift = (0 as u32);
        if ((debug_val) == ((((16777215 as i32)) as u32))) {
            (*(dbg_cfg)).disable_all = ((1 as i32)) != 0;
            break '__lbl_end;
        }
        if is_read {
            scratch_alloc_shift = (0 as u32);
            buf_alloc_shift = (((12 as i32)) as u32);
        } else {
            scratch_alloc_shift = (((4 as i32)) as u32);
            buf_alloc_shift = (((16 as i32)) as u32);
        }
        scratch_cfg = ((((debug_val) >> (((8 as i32)) as u32))) & ((((15 as i32)) as u32)));
        buf_cfg = ((((debug_val) >> (((20 as i32)) as u32))) & ((((15 as i32)) as u32)));
        (*(dbg_cfg)).print_cache_cfg = (((debug_val) >> (((26 as i32)) as u32))) != 0;
        if ((scratch_cfg) == ((((15 as i32)) as u32))) {
            (*(dbg_cfg)).disable_for_scratch = ((1 as i32)) != 0;
        } else {
            if ((scratch_cfg) == ((((1 as i32)) as u32))) {
                alloc_type = ((((debug_val) >> ((scratch_alloc_shift) as u32))) & ((((15 as i32)) as u32)));
                if (__cam_sfe_bus_validate_alloc_type(alloc_type)) != 0 {
                    (*(dbg_cfg)).scratch_alloc = alloc_type;
                    (*(dbg_cfg)).scratch_dbg_cfg = ((1 as i32)) != 0;
                }
                (*(dbg_cfg)).disable_for_scratch = ((0 as i32)) != 0;
            } else {
                (*(dbg_cfg)).disable_for_scratch = ((0 as i32)) != 0;
                (*(dbg_cfg)).scratch_dbg_cfg = ((0 as i32)) != 0;
            }
        }
        if ((buf_cfg) == ((((15 as i32)) as u32))) {
            (*(dbg_cfg)).disable_for_buf = ((1 as i32)) != 0;
        } else {
            if ((buf_cfg) == ((((1 as i32)) as u32))) {
                alloc_type = ((((debug_val) >> ((buf_alloc_shift) as u32))) & ((((15 as i32)) as u32)));
                if (__cam_sfe_bus_validate_alloc_type(alloc_type)) != 0 {
                    (*(dbg_cfg)).buf_alloc = alloc_type;
                    (*(dbg_cfg)).buf_dbg_cfg = ((1 as i32)) != 0;
                }
                (*(dbg_cfg)).disable_for_buf = ((0 as i32)) != 0;
            } else {
                (*(dbg_cfg)).disable_for_buf = ((0 as i32)) != 0;
                (*(dbg_cfg)).buf_dbg_cfg = ((0 as i32)) != 0;
            }
        }
        (*(dbg_cfg)).disable_all = ((0 as i32)) != 0;
    } // label: end
    return;
}

