// ===========================================================================
// LAYER 1: Module Core Logic — cam_sfe_bus_wr
// Source: qcom/opensource/camera-kernel/drivers/cam_isp/isp_hw_mgr/isp_hw/sfe_hw/sfe_bus/cam_sfe_bus_wr.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_camera_c0_t54_trace_cam_log_event"]
    fn trace_cam_log_event(string1: *const u8, string2: *const u8, val1: u64, val2: u64);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static drv_name: [u8; 11] = [115u8, 102u8, 101u8, 95u8, 98u8, 117u8, 115u8, 95u8, 119u8, 114u8, 0u8];
}
use __globals::drv_name;

// source line 209
#[inline(always)]
unsafe extern "C" fn cam_sfe_bus_wr_get_out_type(mut bus_priv: *mut cam_sfe_bus_wr_priv, mut index: i32) -> i32 {
    let mut sfe_out_type: i32 = (18 as i32);
    if ((!(bus_priv).is_null()) && (!((*(bus_priv)).sfe_out_hw_info).is_null())) {
        sfe_out_type = ((((*((*(bus_priv)).sfe_out_hw_info).wrapping_offset((index) as isize))).sfe_out_type) as i32);
    }
    return sfe_out_type;
}

// source line 222
unsafe extern "C" fn cam_sfe_bus_can_be_secure(mut out_type: u32) -> bool {
    match ((out_type) as i128) {
        5 | 0 | 1 | 2 | 3 | 4 | 16 => '__kf_sw_1: {
            return ((1 as i32)) != 0;
        },
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
    }
    false
}

// source line 250
unsafe extern "C" fn cam_sfe_bus_wr_get_out_res_id(mut res_type: u32) -> u32 {
    match ((res_type) as i128) {
        24588 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        24576 => '__kf_sw_1: {
            return (0 as u32);
        },
        24577 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        24578 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        24579 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        24580 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        24581 => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
        24582 => '__kf_sw_1: {
            return (((8 as i32)) as u32);
        },
        24583 => '__kf_sw_1: {
            return (((9 as i32)) as u32);
        },
        24584 => '__kf_sw_1: {
            return (((10 as i32)) as u32);
        },
        24585 => '__kf_sw_1: {
            return (((11 as i32)) as u32);
        },
        24586 => '__kf_sw_1: {
            return (((12 as i32)) as u32);
        },
        24587 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        24589 => '__kf_sw_1: {
            return (((16 as i32)) as u32);
        },
        24590 => '__kf_sw_1: {
            return (((13 as i32)) as u32);
        },
        24591 => '__kf_sw_1: {
            return (((14 as i32)) as u32);
        },
        24592 => '__kf_sw_1: {
            return (((15 as i32)) as u32);
        },
        24593 => '__kf_sw_1: {
            return (((17 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((18 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 294
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sfe_is_mipi_pcking_needed(mut bus_priv: *mut cam_sfe_bus_wr_priv, mut wm_index: i32) -> bool {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(bus_priv)).num_out))) { break '__kf_loop_1; }
            if ((((((((wm_index) as u32)) == (((*((*(bus_priv)).sfe_out_hw_info).wrapping_offset((i) as isize))).wm_idx))) && (((((*((*(bus_priv)).sfe_out_hw_info).wrapping_offset((i) as isize))).sfe_out_type) == ((((5 as i32)) as u32)))))) || (((((((wm_index) as u32)) == (((*((*(bus_priv)).sfe_out_hw_info).wrapping_offset((i) as isize))).wm_idx))) && (((((*((*(bus_priv)).sfe_out_hw_info).wrapping_offset((i) as isize))).sfe_out_type) == ((((16 as i32)) as u32))))))) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 315
unsafe extern "C" fn cam_sfe_bus_get_packer_fmt(mut bus_priv: *mut cam_sfe_bus_wr_priv, mut out_fmt: u32, mut wm_index: i32) -> u32 {
    let mut is_mipi_packing: bool = cam_sfe_is_mipi_pcking_needed(bus_priv, wm_index);
    match ((out_fmt) as i128) {
        1 | 2 | 6 | 13 | 20 | 35 => '__kf_sw_1: {
            return (0 as u32);
        },
        3 => '__kf_sw_1: {
            if is_mipi_packing {
                return (((12 as i32)) as u32);
            } else {
                return (0 as u32);
            }
        },
        4 => '__kf_sw_1: {
            if is_mipi_packing {
                return (((13 as i32)) as u32);
            } else {
                return (0 as u32);
            }
        },
        5 => '__kf_sw_1: {
            if is_mipi_packing {
                return (((14 as i32)) as u32);
            } else {
                return (0 as u32);
            }
        },
        7 => '__kf_sw_1: {
            if is_mipi_packing {
                return (((15 as i32)) as u32);
            } else {
                return (0 as u32);
            }
        },
        12 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        32 | 37 | 38 | 45 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        14 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        15 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        16 => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
        17 => '__kf_sw_1: {
            return (((8 as i32)) as u32);
        },
        47 | 21 => '__kf_sw_1: {
            return (((9 as i32)) as u32);
        },
        19 | 48 | 36 => '__kf_sw_1: {
            return (((10 as i32)) as u32);
        },
        39 | 33 => '__kf_sw_1: {
            return (((11 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((17 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 381
unsafe extern "C" fn cam_sfe_bus_wr_print_constraint_errors(mut bus_priv: *mut cam_sfe_bus_wr_priv, mut wm_name: *mut u8, mut constraint_errors: u32) {
    let mut constraint_err_info: *mut cam_sfe_bus_wr_constraint_error_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_constraint_error_info);
    let mut i: u32 = 0 as u32;
    constraint_err_info = (*(bus_priv)).constraint_error_info;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(constraint_err_info)).num_cons_err))) { break '__kf_loop_1; }
            if (((((*((*(constraint_err_info)).constraint_error_list).wrapping_offset((i) as isize))).bitmask) & (constraint_errors))) != 0 {
                { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_print_constraint_errors\0".as_ptr()) as *const u8), (393 as i32), ((b"Write Master: %s, Error_desc: %s\0".as_ptr()) as *const u8), wm_name, ((*((*(constraint_err_info)).constraint_error_list).wrapping_offset((i) as isize))).error_description);
 };
            }
        }
    }
}

// source line 397
unsafe extern "C" fn cam_sfe_bus_wr_get_constraint_errors(mut skip_error_notify: *mut bool, mut bus_priv: *mut cam_sfe_bus_wr_priv, mut cons_err: *mut u32) {
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut sfe_out_type: u32 = 0 as u32;
    let mut wm_name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut out_rsrc_node: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut out_rsrc_data: *mut cam_sfe_bus_wr_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_out_data);
    let mut wm_data: *mut cam_sfe_bus_wr_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_wm_resource_data);
    let mut common_data: *mut cam_sfe_bus_wr_common_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_common_data);
    let mut cons_err_info: *mut cam_sfe_bus_wr_constraint_error_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_constraint_error_info);
    let mut out_rsrc_is_rdi: bool = false;
    cons_err_info = (*(bus_priv)).constraint_error_info;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(bus_priv)).num_out))) { break '__kf_loop_1; }
            sfe_out_type = ((cam_sfe_bus_wr_get_out_type(bus_priv, ((i) as i32))) as u32);
            if ((((sfe_out_type) < ((0 as u32)))) || (((sfe_out_type) >= ((((18 as i32)) as u32))))) {
                { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_get_constraint_errors\0".as_ptr()) as *const u8), (418 as i32), ((b"Invalid sfe out type:%d\0".as_ptr()) as *const u8), sfe_out_type);
 };
                return;
            }
            out_rsrc_node = (((((*(bus_priv)).sfe_out).wrapping_offset((sfe_out_type) as isize))) as *mut cam_isp_resource_node);
            if (((!(!(out_rsrc_node).is_null()))) || ((!(!((*(out_rsrc_node)).res_priv).is_null())))) {
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_sfe_bus_wr_get_constraint_errors\0".as_ptr()) as *const u8), (425 as i32), ((b"SFE out:%d out rsrc node or data is NULL\0".as_ptr()) as *const u8), i);
 };
}
 };
                continue '__kf_loop_1;
            }
            out_rsrc_data = (((*(out_rsrc_node)).res_priv) as *mut cam_sfe_bus_wr_out_data);
            common_data = (*(out_rsrc_data)).common_data;
            if (((((*(out_rsrc_data)).out_type) >= ((0 as u32)))) && ((((*(out_rsrc_data)).out_type) <= ((((4 as i32)) as u32))))) {
                out_rsrc_is_rdi = ((1 as i32)) != 0;
            } else {
                out_rsrc_is_rdi = ((0 as i32)) != 0;
            }
            {
                j = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((*(out_rsrc_data)).num_wm))) { break '__kf_loop_2; }
                    wm_data = ((((*((*(out_rsrc_data)).wm_res).wrapping_offset((j) as isize))).res_priv) as *mut cam_sfe_bus_wr_wm_resource_data);
                    wm_name = (((&raw mut ((*((*(out_rsrc_data)).wm_res).wrapping_offset((j) as isize))).res_name)) as *mut u8);
                    if (!(!(wm_data).is_null())) {
                        continue '__kf_loop_2;
                    }
                    (*(cons_err)) = cam_io_r_mb(((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(wm_data)).hw_regs)).debug_status_1) as isize) as *mut core::ffi::c_void));
                    if (((*(cons_err))) == ((0 as u32))) {
                        continue '__kf_loop_2;
                    }
                    if (((((out_rsrc_is_rdi) as i32)) != 0) && (((((((*(cons_err))) as u64)) & ((((1 as u64)) << (((*(cons_err_info)).img_addr_unalign_shift) as u32))))) != 0)) {
                        (*(skip_error_notify)) = ((1 as i32)) != 0;
                        { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_wr_get_constraint_errors\0".as_ptr()) as *const u8), (461 as i32), ((b"Ignoring Image Addr Unalign error on SFE[%u] out rsrc: %u WM: %s\0".as_ptr()) as *const u8), (*(common_data)).core_index, (*(out_rsrc_data)).out_type, wm_name);
 };
}
 };
                        continue '__kf_loop_2;
                    }
                    if ((((((((*(cons_err))) as u64)) & ((((1 as u64)) << (((*(cons_err_info)).img_width_unalign_shift) as u32))))) != 0) && (((((((*(wm_data)).en_cfg) as u64)) & ((65536 as u64)))) != 0)) {
                        (*(skip_error_notify)) = ((1 as i32)) != 0;
                        { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_wr_get_constraint_errors\0".as_ptr()) as *const u8), (470 as i32), ((b"Ignoring Image Width Unalign error on SFE[%u] out rsrc: %u WM: %s in frame based mode\0".as_ptr()) as *const u8), (*(common_data)).core_index, (*(out_rsrc_data)).out_type, wm_name);
 };
}
 };
                        continue '__kf_loop_2;
                    }
                    cam_sfe_bus_wr_print_constraint_errors(bus_priv, wm_name, (*(cons_err)));
                }
            }
        }
    }
}

// source line 480
#[inline(always)]
unsafe extern "C" fn cam_sfe_bus_config_rdi_wm_frame_based_mode(mut rsrc_data: *mut cam_sfe_bus_wr_wm_resource_data) {
    (*(rsrc_data)).width = (((65535 as i32)) as u32);
    (*(rsrc_data)).height = (0 as u32);
    (*(rsrc_data)).stride = (((65535 as i32)) as u32);
    (*(rsrc_data)).en_cfg = (((65537 as i32)) as u32);
}

// source line 489
unsafe extern "C" fn cam_sfe_bus_config_rdi_wm(mut rsrc_data: *mut cam_sfe_bus_wr_wm_resource_data) -> i32 {
    (*(rsrc_data)).pack_fmt = (0 as u32);
    match (((*(rsrc_data)).format) as i128) {
        3 => '__kf_sw_1: {
            if (((*(rsrc_data)).wm_mode) == ((0 as u32))) {
                (*(rsrc_data)).en_cfg = (((1 as i32)) as u32);
                (*(rsrc_data)).width = { let __a: u32 = (({ let __a: u32 = (((({ let __a: u32 = (((*(rsrc_data)).width).wrapping_mul((((5 as i32)) as u32))); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            } else {
                if (((*(rsrc_data)).wm_mode) == ((((1 as i32)) as u32))) {
                    cam_sfe_bus_config_rdi_wm_frame_based_mode(rsrc_data);
                } else {
                    { cam_print_log((3 as i32), (30 as i32), (2 as i32), ((b"cam_sfe_bus_config_rdi_wm\0".as_ptr()) as *const u8), (504 as i32), ((b"No index mode support for SFE WM: %u\0".as_ptr()) as *const u8), (*(rsrc_data)).index);
 };
                }
            }
            if (*(rsrc_data)).use_wm_pack {
                (*(rsrc_data)).pack_fmt = (((12 as i32)) as u32);
                if (((*(rsrc_data)).wm_mode) == ((0 as u32))) {
                    (*(rsrc_data)).width = (({ let __a: u32 = (((((*(rsrc_data)).acquired_width).wrapping_add((((8 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((8 as i32)) as u32)));
                }
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if (((*(rsrc_data)).wm_mode) == ((0 as u32))) {
                (*(rsrc_data)).en_cfg = (((1 as i32)) as u32);
                (*(rsrc_data)).width = { let __a: u32 = (({ let __a: u32 = (((({ let __a: u32 = (((*(rsrc_data)).width).wrapping_mul((((3 as i32)) as u32))); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            } else {
                if (((*(rsrc_data)).wm_mode) == ((((1 as i32)) as u32))) {
                    cam_sfe_bus_config_rdi_wm_frame_based_mode(rsrc_data);
                } else {
                    { cam_print_log((3 as i32), (30 as i32), (2 as i32), ((b"cam_sfe_bus_config_rdi_wm\0".as_ptr()) as *const u8), (522 as i32), ((b"No index mode support for SFE WM: %u\0".as_ptr()) as *const u8), (*(rsrc_data)).index);
 };
                }
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if (((*(rsrc_data)).wm_mode) == ((0 as u32))) {
                (*(rsrc_data)).en_cfg = (((1 as i32)) as u32);
                (*(rsrc_data)).width = { let __a: u32 = (({ let __a: u32 = (((((*(rsrc_data)).width).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            } else {
                if (((*(rsrc_data)).wm_mode) == ((((1 as i32)) as u32))) {
                    cam_sfe_bus_config_rdi_wm_frame_based_mode(rsrc_data);
                } else {
                    { cam_print_log((3 as i32), (30 as i32), (2 as i32), ((b"cam_sfe_bus_config_rdi_wm\0".as_ptr()) as *const u8), (534 as i32), ((b"No index mode support for SFE WM: %u\0".as_ptr()) as *const u8), (*(rsrc_data)).index);
 };
                }
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            if (((*(rsrc_data)).wm_mode) == ((0 as u32))) {
                (*(rsrc_data)).en_cfg = (((1 as i32)) as u32);
                (*(rsrc_data)).width = { let __a: u32 = (({ let __a: u32 = (((({ let __a: u32 = (((*(rsrc_data)).width).wrapping_mul((((3 as i32)) as u32))); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            } else {
                if (((*(rsrc_data)).wm_mode) == ((((1 as i32)) as u32))) {
                    cam_sfe_bus_config_rdi_wm_frame_based_mode(rsrc_data);
                } else {
                    { cam_print_log((3 as i32), (30 as i32), (2 as i32), ((b"cam_sfe_bus_config_rdi_wm\0".as_ptr()) as *const u8), (546 as i32), ((b"No index mode support for SFE WM: %u\0".as_ptr()) as *const u8), (*(rsrc_data)).index);
 };
                }
            }
            if (*(rsrc_data)).use_wm_pack {
                (*(rsrc_data)).pack_fmt = (((13 as i32)) as u32);
                if (((*(rsrc_data)).wm_mode) == ((0 as u32))) {
                    (*(rsrc_data)).width = (({ let __a: u32 = (((((*(rsrc_data)).acquired_width).wrapping_add((((8 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((8 as i32)) as u32)));
                }
            }
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            if (((*(rsrc_data)).wm_mode) == ((0 as u32))) {
                (*(rsrc_data)).en_cfg = (((1 as i32)) as u32);
                (*(rsrc_data)).width = { let __a: u32 = (({ let __a: u32 = (((({ let __a: u32 = (((*(rsrc_data)).width).wrapping_mul((((7 as i32)) as u32))); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            } else {
                if (((*(rsrc_data)).wm_mode) == ((((1 as i32)) as u32))) {
                    cam_sfe_bus_config_rdi_wm_frame_based_mode(rsrc_data);
                } else {
                    { cam_print_log((3 as i32), (30 as i32), (2 as i32), ((b"cam_sfe_bus_config_rdi_wm\0".as_ptr()) as *const u8), (564 as i32), ((b"No index mode support for SFE WM: %u\0".as_ptr()) as *const u8), (*(rsrc_data)).index);
 };
                }
            }
            if (*(rsrc_data)).use_wm_pack {
                (*(rsrc_data)).pack_fmt = (((14 as i32)) as u32);
                if (((*(rsrc_data)).wm_mode) == ((0 as u32))) {
                    (*(rsrc_data)).width = (({ let __a: u32 = (((((*(rsrc_data)).acquired_width).wrapping_add((((8 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((8 as i32)) as u32)));
                }
            }
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            if (((*(rsrc_data)).wm_mode) == ((0 as u32))) {
                (*(rsrc_data)).en_cfg = (((1 as i32)) as u32);
                (*(rsrc_data)).width = { let __a: u32 = (({ let __a: u32 = (((((((*(rsrc_data)).width).wrapping_mul((((2 as i32)) as u32)))).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            } else {
                if (((*(rsrc_data)).wm_mode) == ((((1 as i32)) as u32))) {
                    cam_sfe_bus_config_rdi_wm_frame_based_mode(rsrc_data);
                } else {
                    { cam_print_log((3 as i32), (30 as i32), (2 as i32), ((b"cam_sfe_bus_config_rdi_wm\0".as_ptr()) as *const u8), (581 as i32), ((b"No index mode support for SFE WM: %u\0".as_ptr()) as *const u8), (*(rsrc_data)).index);
 };
                }
            }
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            if (((*(rsrc_data)).wm_mode) == ((0 as u32))) {
                (*(rsrc_data)).en_cfg = (((1 as i32)) as u32);
                (*(rsrc_data)).width = { let __a: u32 = (({ let __a: u32 = (((({ let __a: u32 = (((*(rsrc_data)).width).wrapping_mul((((5 as i32)) as u32))); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            } else {
                if (((*(rsrc_data)).wm_mode) == ((((1 as i32)) as u32))) {
                    cam_sfe_bus_config_rdi_wm_frame_based_mode(rsrc_data);
                } else {
                    { cam_print_log((3 as i32), (30 as i32), (2 as i32), ((b"cam_sfe_bus_config_rdi_wm\0".as_ptr()) as *const u8), (593 as i32), ((b"No index mode support for SFE WM: %u\0".as_ptr()) as *const u8), (*(rsrc_data)).index);
 };
                }
            }
            break '__kf_sw_1;
        },
        20 => '__kf_sw_1: {
            if (((*(rsrc_data)).wm_mode) == ((0 as u32))) {
                (*(rsrc_data)).en_cfg = (((1 as i32)) as u32);
                (*(rsrc_data)).width = { let __a: u32 = (({ let __a: u32 = (((((((*(rsrc_data)).width).wrapping_mul((((16 as i32)) as u32)))).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            } else {
                if (((*(rsrc_data)).wm_mode) == ((((1 as i32)) as u32))) {
                    cam_sfe_bus_config_rdi_wm_frame_based_mode(rsrc_data);
                } else {
                    { cam_print_log((3 as i32), (30 as i32), (2 as i32), ((b"cam_sfe_bus_config_rdi_wm\0".as_ptr()) as *const u8), (605 as i32), ((b"No index mode support for SFE WM: %u\0".as_ptr()) as *const u8), (*(rsrc_data)).index);
 };
                }
            }
            break '__kf_sw_1;
        },
        18 => '__kf_sw_1: {
            if (((*(rsrc_data)).wm_mode) == ((0 as u32))) {
                (*(rsrc_data)).en_cfg = (((1 as i32)) as u32);
                (*(rsrc_data)).width = { let __a: u32 = (({ let __a: u32 = (((((((*(rsrc_data)).width).wrapping_mul((((4 as i32)) as u32)))).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            } else {
                if (((*(rsrc_data)).wm_mode) == ((((1 as i32)) as u32))) {
                    cam_sfe_bus_config_rdi_wm_frame_based_mode(rsrc_data);
                } else {
                    { cam_print_log((3 as i32), (30 as i32), (2 as i32), ((b"cam_sfe_bus_config_rdi_wm\0".as_ptr()) as *const u8), (617 as i32), ((b"No index mode support for SFE WM: %u\0".as_ptr()) as *const u8), (*(rsrc_data)).index);
 };
                }
            }
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            if (((*(rsrc_data)).wm_mode) == ((0 as u32))) {
                (*(rsrc_data)).en_cfg = (((1 as i32)) as u32);
                (*(rsrc_data)).stride = (((*(rsrc_data)).width).wrapping_mul((((2 as i32)) as u32)));
            } else {
                if (((*(rsrc_data)).wm_mode) == ((((1 as i32)) as u32))) {
                    cam_sfe_bus_config_rdi_wm_frame_based_mode(rsrc_data);
                } else {
                    { cam_print_log((3 as i32), (30 as i32), (2 as i32), ((b"cam_sfe_bus_config_rdi_wm\0".as_ptr()) as *const u8), (628 as i32), ((b"No index mode support for SFE WM: %u\0".as_ptr()) as *const u8), (*(rsrc_data)).index);
 };
                }
            }
            break '__kf_sw_1;
        },
        14 | 15 | 16 | 17 => '__kf_sw_1: {
            if (((*(rsrc_data)).wm_mode) == ((0 as u32))) {
                (*(rsrc_data)).width = { let __a: u32 = (({ let __a: u32 = (((((((*(rsrc_data)).width).wrapping_mul((((2 as i32)) as u32)))).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                (*(rsrc_data)).en_cfg = (((1 as i32)) as u32);
            } else {
                if (((*(rsrc_data)).wm_mode) == ((((1 as i32)) as u32))) {
                    cam_sfe_bus_config_rdi_wm_frame_based_mode(rsrc_data);
                } else {
                    { cam_print_log((3 as i32), (30 as i32), (2 as i32), ((b"cam_sfe_bus_config_rdi_wm\0".as_ptr()) as *const u8), (643 as i32), ((b"No index mode support for SFE WM: %u\0".as_ptr()) as *const u8), (*(rsrc_data)).index);
 };
                }
            }
            break '__kf_sw_1;
        },
        19 => '__kf_sw_1: {
            if (((*(rsrc_data)).wm_mode) == ((0 as u32))) {
                (*(rsrc_data)).width = { let __a: u32 = (({ let __a: u32 = (((((((*(rsrc_data)).width).wrapping_mul((((8 as i32)) as u32)))).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                (*(rsrc_data)).en_cfg = (((1 as i32)) as u32);
            } else {
                if (((*(rsrc_data)).wm_mode) == ((((1 as i32)) as u32))) {
                    cam_sfe_bus_config_rdi_wm_frame_based_mode(rsrc_data);
                } else {
                    { cam_print_log((3 as i32), (30 as i32), (2 as i32), ((b"cam_sfe_bus_config_rdi_wm\0".as_ptr()) as *const u8), (655 as i32), ((b"No index mode support for SFE WM: %u\0".as_ptr()) as *const u8), (*(rsrc_data)).index);
 };
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_config_rdi_wm\0".as_ptr()) as *const u8), (660 as i32), ((b"Unsupported RDI format %d\0".as_ptr()) as *const u8), (*(rsrc_data)).format);
 };
            return ((22 as i32)).wrapping_neg();
        },
    }
    return (0 as i32);
}

// source line 667
unsafe extern "C" fn cam_sfe_bus_acquire_wm(mut bus_priv: *mut cam_sfe_bus_wr_priv, mut out_acq_args: *mut cam_sfe_hw_sfe_out_acquire_args, mut tasklet: *mut core::ffi::c_void, mut sfe_out_res_id: u32, mut plane: u32, mut wm_res: *mut cam_isp_resource_node, mut comp_done_mask: *mut u32, mut comp_grp_id: *mut u32) -> i32 {
    let mut wm_idx: i32 = (0 as i32);
    let mut rc: i32 = 0 as i32;
    let mut rsrc_data: *mut cam_sfe_bus_wr_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_wm_resource_data);
    let mut wm_mode: [u8; 50] = { let mut __init: [u8; 50] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    if (((*(wm_res)).res_state) != ((((1 as i32)) as u32))) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_acquire_wm\0".as_ptr()) as *const u8), (683 as i32), ((b"WM:%d not available state:%d\0".as_ptr()) as *const u8), wm_idx, (*(wm_res)).res_state);
 };
        return ((114 as i32)).wrapping_neg();
    }
    rsrc_data = (((*(wm_res)).res_priv) as *mut cam_sfe_bus_wr_wm_resource_data);
    wm_idx = (((*(rsrc_data)).index) as i32);
    (*(rsrc_data)).format = (*((*(out_acq_args)).out_port_info)).format;
    (*(rsrc_data)).use_wm_pack = (*(out_acq_args)).use_wm_pack;
    (*(rsrc_data)).pack_fmt = cam_sfe_bus_get_packer_fmt(bus_priv, (*(rsrc_data)).format, wm_idx);
    (*(rsrc_data)).width = (*((*(out_acq_args)).out_port_info)).width;
    (*(rsrc_data)).height = (*((*(out_acq_args)).out_port_info)).height;
    (*(rsrc_data)).acquired_width = (*((*(out_acq_args)).out_port_info)).width;
    (*(rsrc_data)).acquired_height = (*((*(out_acq_args)).out_port_info)).height;
    (*(rsrc_data)).is_dual = (*(out_acq_args)).is_dual;
    (*(rsrc_data)).enable_caching = ((0 as i32)) != 0;
    (*(rsrc_data)).offset = (0 as u32);
    if ((((((((((sfe_out_res_id) == ((0 as u32)))) || (((sfe_out_res_id) == ((((1 as i32)) as u32)))))) || (((sfe_out_res_id) == ((((2 as i32)) as u32)))))) || (((sfe_out_res_id) == ((((3 as i32)) as u32)))))) || (((sfe_out_res_id) == ((((4 as i32)) as u32))))) {
        (*(rsrc_data)).wm_mode = (0 as u32);
    }
    (*(rsrc_data)).offset = (0 as u32);
    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_acquire_wm\0".as_ptr()) as *const u8), (713 as i32), ((b"WM:%d width %d height %d\0".as_ptr()) as *const u8), (*(rsrc_data)).index, (*(rsrc_data)).width, (*(rsrc_data)).height);
 };
}
 };
    if ((((sfe_out_res_id) >= ((0 as u32)))) && (((sfe_out_res_id) <= ((((4 as i32)) as u32))))) {
        rc = cam_sfe_bus_config_rdi_wm(rsrc_data);
        if (rc) != 0 {
            return rc;
        }
    } else {
        if ((sfe_out_res_id) == ((((5 as i32)) as u32))) {
            (*(rsrc_data)).stride = (*(rsrc_data)).width;
            (*(rsrc_data)).en_cfg = (((1 as i32)) as u32);
            match (((*(rsrc_data)).format) as i128) {
                14 | 15 | 16 | 17 => '__kf_sw_1: {
                    { let __lp = ((&raw mut (*(rsrc_data)).pack_fmt)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((((*(bus_priv)).common_data).pack_align_shift) as u32))) as u32))); *__lp = __nv; __nv };
                    break '__kf_sw_1;
                },
                _ => '__kf_sw_1: {
                    break '__kf_sw_1;
                },
            }
        } else {
            if ((sfe_out_res_id) == ((((16 as i32)) as u32))) {
                (*(rsrc_data)).stride = (*(rsrc_data)).width;
                (*(rsrc_data)).en_cfg = (((1 as i32)) as u32);
                match (((*(rsrc_data)).format) as i128) {
                    14 | 15 | 16 | 17 => '__kf_sw_2: {
                        { let __lp = ((&raw mut (*(rsrc_data)).pack_fmt)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((((*(bus_priv)).common_data).pack_align_shift) as u32))) as u32))); *__lp = __nv; __nv };
                        break '__kf_sw_2;
                    },
                    _ => '__kf_sw_2: {
                        break '__kf_sw_2;
                    },
                }
            } else {
                if ((((sfe_out_res_id) >= ((((7 as i32)) as u32)))) && (((sfe_out_res_id) <= ((((15 as i32)) as u32))))) {
                    (*(rsrc_data)).width = (0 as u32);
                    (*(rsrc_data)).height = (0 as u32);
                    (*(rsrc_data)).stride = (((1 as i32)) as u32);
                    (*(rsrc_data)).en_cfg = (((65537 as i32)) as u32);
                } else {
                    if ((sfe_out_res_id) == ((((6 as i32)) as u32))) {
                        match (((*(rsrc_data)).format) as i128) {
                            14 | 15 | 16 | 17 => '__kf_sw_3: {
                                (*(rsrc_data)).stride = (({ let __a: u32 = (((((((*(rsrc_data)).width).wrapping_mul((((2 as i32)) as u32)))).wrapping_add((((8 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((8 as i32)) as u32)));
                                (*(rsrc_data)).en_cfg = (((1 as i32)) as u32);
                                { let __lp = ((&raw mut (*(rsrc_data)).pack_fmt)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((((*(bus_priv)).common_data).pack_align_shift) as u32))) as u32))); *__lp = __nv; __nv };
                                break '__kf_sw_3;
                            },
                            _ => '__kf_sw_3: {
                                { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_acquire_wm\0".as_ptr()) as *const u8), (770 as i32), ((b"Invalid format %d out_type:%d\0".as_ptr()) as *const u8), (*(rsrc_data)).format, sfe_out_res_id);
 };
                                return ((22 as i32)).wrapping_neg();
                            },
                        }
                    } else {
                        if ((sfe_out_res_id) == ((((17 as i32)) as u32))) {
                            (*(rsrc_data)).en_cfg = (((1 as i32)) as u32);
                            (*(rsrc_data)).stride = (*(rsrc_data)).width;
                            match (((*(rsrc_data)).format) as i128) {
                                14 | 15 | 16 | 17 => '__kf_sw_4: {
                                    { let __lp = ((&raw mut (*(rsrc_data)).pack_fmt)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((((*(bus_priv)).common_data).pack_align_shift) as u32))) as u32))); *__lp = __nv; __nv };
                                    break '__kf_sw_4;
                                },
                                _ => '__kf_sw_4: {
                                    break '__kf_sw_4;
                                },
                            }
                        } else {
                            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_acquire_wm\0".as_ptr()) as *const u8), (790 as i32), ((b"Invalid out_type:%d requested\0".as_ptr()) as *const u8), sfe_out_res_id);
 };
                            return ((22 as i32)).wrapping_neg();
                        }
                    }
                }
            }
        }
    }
    (*(comp_grp_id)) = (*((*(rsrc_data)).hw_regs)).comp_group;
    { let __lp = (comp_done_mask) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((sfe_out_res_id) as u32))) as u32))); *__lp = __nv; __nv };
    match (((*(rsrc_data)).en_cfg) as i128) {
        1 => '__kf_sw_5: {
            sized_strscpy((((&raw mut (wm_mode))) as *mut u8), ((b"line-based\0".as_ptr()) as *const u8), (50 as u64));
            break '__kf_sw_5;
        },
        65537 => '__kf_sw_5: {
            sized_strscpy((((&raw mut (wm_mode))) as *mut u8), ((b"frame-based\0".as_ptr()) as *const u8), (50 as u64));
            break '__kf_sw_5;
        },
        131073 => '__kf_sw_5: {
            sized_strscpy((((&raw mut (wm_mode))) as *mut u8), ((b"index-based\0".as_ptr()) as *const u8), (50 as u64));
            break '__kf_sw_5;
        },
        _ => {}
    }
    (*(wm_res)).res_state = (((2 as i32)) as u32);
    (*(wm_res)).tasklet_info = tasklet;
    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_acquire_wm\0".as_ptr()) as *const u8), (816 as i32), ((b"SFE:%d WM:%d %s processed width:%d height:%d format:0x%X pack_fmt 0x%x %s\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*(rsrc_data)).index, (((&raw mut (*(wm_res)).res_name)) as *mut u8), (*(rsrc_data)).width, (*(rsrc_data)).height, (*(rsrc_data)).format, (*(rsrc_data)).pack_fmt, (((&raw mut (wm_mode))) as *mut u8));
 };
}
 };
    return (0 as i32);
}

// source line 820
unsafe extern "C" fn cam_sfe_bus_release_wm(mut bus_priv: *mut core::ffi::c_void, mut wm_res: *mut cam_isp_resource_node) -> i32 {
    let mut rsrc_data: *mut cam_sfe_bus_wr_wm_resource_data = (((*(wm_res)).res_priv) as *mut cam_sfe_bus_wr_wm_resource_data);
    (*(rsrc_data)).offset = (0 as u32);
    (*(rsrc_data)).width = (0 as u32);
    (*(rsrc_data)).height = (0 as u32);
    (*(rsrc_data)).stride = (0 as u32);
    (*(rsrc_data)).format = (0 as u32);
    (*(rsrc_data)).pack_fmt = (0 as u32);
    (*(rsrc_data)).irq_subsample_period = (0 as u32);
    (*(rsrc_data)).irq_subsample_pattern = (0 as u32);
    (*(rsrc_data)).framedrop_period = (0 as u32);
    (*(rsrc_data)).framedrop_pattern = (0 as u32);
    (*(rsrc_data)).h_init = (0 as u32);
    (*(rsrc_data)).init_cfg_done = ((0 as i32)) != 0;
    (*(rsrc_data)).hfr_cfg_done = ((0 as i32)) != 0;
    (*(rsrc_data)).en_cfg = (0 as u32);
    (*(rsrc_data)).is_dual = (0 as u32);
    (*(rsrc_data)).enable_caching = ((0 as i32)) != 0;
    (*(rsrc_data)).offset = (0 as u32);
    (*(wm_res)).tasklet_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*(wm_res)).res_state = (((1 as i32)) as u32);
    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_release_wm\0".as_ptr()) as *const u8), (848 as i32), ((b"SFE:%d Release WM:%d\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*(rsrc_data)).index);
 };
}
 };
    return (0 as i32);
}

// source line 853
unsafe extern "C" fn cam_sfe_bus_start_wm(mut wm_res: *mut cam_isp_resource_node) -> i32 {
    let mut j: i32 = 0 as i32;
    let mut image_cfg_height_shift_val: u32 = (((16 as i32)) as u32);
    let mut enable_debug_status_1: u32 = (((2816 as i32)) as u32);
    let mut rsrc_data: *mut cam_sfe_bus_wr_wm_resource_data = (((*(wm_res)).res_priv) as *mut cam_sfe_bus_wr_wm_resource_data);
    let mut common_data: *mut cam_sfe_bus_wr_common_data = (*(rsrc_data)).common_data;
    cam_io_w((((((*(rsrc_data)).height) << ((image_cfg_height_shift_val) as u32))) | ((*(rsrc_data)).width)), ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).hw_regs)).image_cfg_0) as isize) as *mut core::ffi::c_void));
    cam_io_w((*(rsrc_data)).pack_fmt, ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).hw_regs)).packer_cfg) as isize) as *mut core::ffi::c_void));
    if (*(rsrc_data)).en_line_done {
        { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_start_wm\0".as_ptr()) as *const u8), (873 as i32), ((b"configure line_done_cfg 0x%x for WM: %d\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).line_done_cfg, (*(rsrc_data)).index);
 };
}
 };
        cam_io_w_mb((*((*(rsrc_data)).common_data)).line_done_cfg, ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).hw_regs)).line_done_cfg) as isize) as *mut core::ffi::c_void));
    }
    if (!(((((((*(common_data)).sfe_debug_cfg) as u64)) & ((16 as u64)))) != 0)) {
        cam_io_w_mb((((1 as i32)) as u32), ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).hw_regs)).mmu_prefetch_cfg) as isize) as *mut core::ffi::c_void));
        cam_io_w_mb((4294967295 as u32), ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).hw_regs)).mmu_prefetch_max_offset) as isize) as *mut core::ffi::c_void));
        { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_start_wm\0".as_ptr()) as *const u8), (886 as i32), ((b"SFE: %u WM: %u MMU prefetch enabled\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*(rsrc_data)).index);
 };
}
 };
    }
    cam_io_w_mb((*(rsrc_data)).en_cfg, ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).hw_regs)).cfg) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb(enable_debug_status_1, ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).hw_regs)).debug_status_cfg) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_start_wm\0".as_ptr()) as *const u8), (902 as i32), ((b"Start SFE:%u WM:%d %s offset:0x%X en_cfg:0x%X width:%d height:%d\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*(rsrc_data)).index, (((&raw mut (*(wm_res)).res_name)) as *mut u8), (*((*(rsrc_data)).hw_regs)).cfg, (*(rsrc_data)).en_cfg, (*(rsrc_data)).width, (*(rsrc_data)).height);
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_start_wm\0".as_ptr()) as *const u8), (905 as i32), ((b"WM:%d pk_fmt:%d stride:%d\0".as_ptr()) as *const u8), (*(rsrc_data)).index, (((*(rsrc_data)).pack_fmt) & ((((17 as i32)) as u32))), (*(rsrc_data)).stride);
 };
}
 };
    (*(wm_res)).res_state = (((4 as i32)) as u32);
    (*(common_data)).cntr = (0 as u32);
    if (!((*(common_data)).perf_cnt_en)) {
        {
            j = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((j) < ((8 as i32)))) { break '__kf_loop_1; }
                if (!(((*((((&raw mut (*(common_data)).perf_cnt_cfg)) as *mut u32)).wrapping_offset((j) as isize))) != 0)) {
                    continue '__kf_loop_1;
                }
                cam_io_w_mb((*((((&raw mut (*(common_data)).perf_cnt_cfg)) as *mut u32)).wrapping_offset((j) as isize)), ((((*(common_data)).mem_base) as *mut u8).wrapping_offset((((*((((&raw mut (*((*(common_data)).common_reg)).perf_cnt_reg)) as *mut cam_sfe_bus_wr_perf_cnt_hw_info)).wrapping_offset((j) as isize))).perf_cnt_cfg) as isize) as *mut core::ffi::c_void));
                (*(common_data)).perf_cnt_en = ((1 as i32)) != 0;
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_sfe_bus_start_wm\0".as_ptr()) as *const u8), (921 as i32), ((b"SFE:%u perf_cnt_%d:0x%x\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, j, (*((((&raw mut (*(common_data)).perf_cnt_cfg)) as *mut u32)).wrapping_offset((j) as isize)));
 };
}
 };
            }
        }
    }
    return (0 as i32);
}

// source line 927
unsafe extern "C" fn cam_sfe_bus_stop_wm(mut wm_res: *mut cam_isp_resource_node) -> i32 {
    let mut rsrc_data: *mut cam_sfe_bus_wr_wm_resource_data = (((*(wm_res)).res_priv) as *mut cam_sfe_bus_wr_wm_resource_data);
    let mut common_data: *mut cam_sfe_bus_wr_common_data = (*(rsrc_data)).common_data;
    cam_io_w_mb((0 as u32), ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).hw_regs)).cfg) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_stop_wm\0".as_ptr()) as *const u8), (938 as i32), ((b"Stop SFE:%d WM:%d %s\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*(rsrc_data)).index, (((&raw mut (*(wm_res)).res_name)) as *mut u8));
 };
}
 };
    (*(wm_res)).res_state = (((2 as i32)) as u32);
    (*(rsrc_data)).init_cfg_done = ((0 as i32)) != 0;
    (*(rsrc_data)).hfr_cfg_done = ((0 as i32)) != 0;
    (*(common_data)).perf_cnt_en = ((0 as i32)) != 0;
    return (0 as i32);
}

// source line 948
unsafe extern "C" fn cam_sfe_bus_handle_wm_done_top_half(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    return ((1 as i32)).wrapping_neg();
}

// source line 954
unsafe extern "C" fn cam_sfe_bus_handle_wm_done_bottom_half(mut wm_node: *mut core::ffi::c_void, mut evt_payload_priv: *mut core::ffi::c_void) -> i32 {
    return ((1 as i32)).wrapping_neg();
}

// source line 960
unsafe extern "C" fn cam_sfe_bus_init_wm_resource(mut index: u32, mut bus_priv: *mut cam_sfe_bus_wr_priv, mut hw_info: *mut cam_sfe_bus_wr_hw_info, mut wm_res: *mut cam_isp_resource_node, mut comp_grp: *mut *mut cam_isp_resource_node, mut wm_name: *mut u8, mut en_line_done: bool) -> i32 {
    let mut rsrc_data: *mut cam_sfe_bus_wr_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_wm_resource_data);
    rsrc_data = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((128u64), (3264 as u32), ((b"cam_sfe_bus_init_wm_resource\0".as_ptr()) as *const u8), (971 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((128u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((128u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_sfe_bus_wr_wm_resource_data);
    if (!(!(rsrc_data).is_null())) {
        { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_init_wm_resource\0".as_ptr()) as *const u8), (973 as i32), ((b"Failed to alloc for WM res priv\0".as_ptr()) as *const u8));
 };
}
 };
        return ((12 as i32)).wrapping_neg();
    }
    (*(wm_res)).res_priv = ((rsrc_data) as *mut core::ffi::c_void);
    (*(rsrc_data)).index = index;
    (*(rsrc_data)).en_line_done = en_line_done;
    (*(rsrc_data)).hw_regs = (((((((&raw mut (*(hw_info)).bus_client_reg)) as *mut cam_sfe_bus_reg_offset_bus_client)).wrapping_offset((index) as isize))) as *mut cam_sfe_bus_reg_offset_bus_client);
    (*(rsrc_data)).common_data = (((&raw mut (*(bus_priv)).common_data)) as *mut cam_sfe_bus_wr_common_data);
    (*(comp_grp)) = (((((*(bus_priv)).comp_grp).wrapping_offset(((*((((((((&raw mut (*(hw_info)).bus_client_reg)) as *mut cam_sfe_bus_reg_offset_bus_client)).wrapping_offset((index) as isize))) as *mut cam_sfe_bus_reg_offset_bus_client))).comp_group) as isize))) as *mut cam_isp_resource_node);
    (*(wm_res)).res_state = (((1 as i32)) as u32);
    INIT_LIST_HEAD((((&raw mut (*(wm_res)).list)) as *mut list_head));
    (*(wm_res)).start = Some(cam_sfe_bus_start_wm);
    (*(wm_res)).stop = Some(cam_sfe_bus_stop_wm);
    (*(wm_res)).top_half_handler = Some(cam_sfe_bus_handle_wm_done_top_half);
    (*(wm_res)).bottom_half_handler = Some(cam_sfe_bus_handle_wm_done_bottom_half);
    (*(wm_res)).hw_intf = ((*(bus_priv)).common_data).hw_intf;
    if !(wm_name).is_null() {
        scnprintf((((&raw mut (*(wm_res)).res_name)) as *mut u8), (((16 as i32)) as u64), ((b"%s\0".as_ptr()) as *const u8), wm_name);
    }
    return (0 as i32);
}

// source line 1001
unsafe extern "C" fn cam_sfe_bus_deinit_wm_resource(mut wm_res: *mut cam_isp_resource_node) -> i32 {
    let mut rsrc_data: *mut cam_sfe_bus_wr_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_wm_resource_data);
    (*(wm_res)).res_state = (0 as u32);
    INIT_LIST_HEAD((((&raw mut (*(wm_res)).list)) as *mut list_head));
    (*(wm_res)).start = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node) -> i32>::None);
    (*(wm_res)).stop = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node) -> i32>::None);
    (*(wm_res)).top_half_handler = (Option::<unsafe extern "C" fn(u32, *mut cam_irq_th_payload) -> i32>::None);
    (*(wm_res)).bottom_half_handler = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>::None);
    (*(wm_res)).hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    rsrc_data = (((*(wm_res)).res_priv) as *mut cam_sfe_bus_wr_wm_resource_data);
    (*(wm_res)).res_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(rsrc_data).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((rsrc_data) as *const core::ffi::c_void)); } } else { { kvfree(((rsrc_data) as *const core::ffi::c_void)); } });
    return (0 as i32);
}

// source line 1024
unsafe extern "C" fn cam_sfe_bus_add_wm_to_comp_grp(mut comp_grp: *mut cam_isp_resource_node, mut composite_mask: u32) {
    let mut rsrc_data: *mut cam_sfe_bus_wr_comp_grp_data = (((*(comp_grp)).res_priv) as *mut cam_sfe_bus_wr_comp_grp_data);
    { let __lp = ((&raw mut (*(rsrc_data)).composite_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | (composite_mask)); *__lp = __nv; __nv };
}

// source line 1033
unsafe extern "C" fn cam_sfe_bus_acquire_comp_grp(mut bus_priv: *mut cam_sfe_bus_wr_priv, mut out_port_info: *mut cam_isp_out_port_generic_info, mut tasklet: *mut core::ffi::c_void, mut is_dual: u32, mut is_master: u32, mut comp_grp: *mut cam_isp_resource_node, mut comp_grp_id: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut rsrc_data: *mut cam_sfe_bus_wr_comp_grp_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_comp_grp_data);
    rsrc_data = (((*(comp_grp)).res_priv) as *mut cam_sfe_bus_wr_comp_grp_data);
    if (((*(comp_grp)).res_state) == ((((1 as i32)) as u32))) {
        (*(rsrc_data)).intra_client_mask = (((1 as i32)) as u32);
        (*(comp_grp)).tasklet_info = tasklet;
        (*(comp_grp)).res_state = (((2 as i32)) as u32);
        (*(rsrc_data)).is_master = is_master;
        (*(rsrc_data)).is_dual = is_dual;
        if (is_master) != 0 {
            (*(rsrc_data)).addr_sync_mode = (0 as u32);
        } else {
            (*(rsrc_data)).addr_sync_mode = (((1 as i32)) as u32);
        }
    } else {
        rsrc_data = (((*(comp_grp)).res_priv) as *mut cam_sfe_bus_wr_comp_grp_data);
        if (((*(comp_grp)).res_state) == ((((4 as i32)) as u32))) {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_acquire_comp_grp\0".as_ptr()) as *const u8), (1067 as i32), ((b"Invalid State %d comp_grp:%u\0".as_ptr()) as *const u8), (*(comp_grp)).res_state, (*(rsrc_data)).comp_grp_type);
 };
            return ((16 as i32)).wrapping_neg();
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_acquire_comp_grp\0".as_ptr()) as *const u8), (1073 as i32), ((b"Acquire SFE:%d comp_grp:%u\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*(rsrc_data)).comp_grp_type);
 };
}
 };
    { let __lp = ((&raw mut (*(rsrc_data)).acquire_dev_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return rc;
}

// source line 1080
unsafe extern "C" fn cam_sfe_bus_release_comp_grp(mut bus_priv: *mut cam_sfe_bus_wr_priv, mut in_comp_grp: *mut cam_isp_resource_node) -> i32 {
    let mut in_rsrc_data: *mut cam_sfe_bus_wr_comp_grp_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_comp_grp_data);
    if (!(!(in_comp_grp).is_null())) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_release_comp_grp\0".as_ptr()) as *const u8), (1087 as i32), ((b"Invalid Params comp_grp %pK\0".as_ptr()) as *const u8), in_comp_grp);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(in_comp_grp)).res_state) == ((((1 as i32)) as u32))) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_release_comp_grp\0".as_ptr()) as *const u8), (1092 as i32), ((b"Already released comp_grp\0".as_ptr()) as *const u8));
 };
        return (0 as i32);
    }
    if (((*(in_comp_grp)).res_state) == ((((4 as i32)) as u32))) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_release_comp_grp\0".as_ptr()) as *const u8), (1098 as i32), ((b"Invalid State %d\0".as_ptr()) as *const u8), (*(in_comp_grp)).res_state);
 };
        return ((16 as i32)).wrapping_neg();
    }
    in_rsrc_data = (((*(in_comp_grp)).res_priv) as *mut cam_sfe_bus_wr_comp_grp_data);
    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_release_comp_grp\0".as_ptr()) as *const u8), (1105 as i32), ((b"Release SFE:%d comp_grp:%u\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, (*(in_rsrc_data)).comp_grp_type);
 };
}
 };
    { let __lp = ((&raw mut (*(in_rsrc_data)).acquire_dev_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    if (((*(in_rsrc_data)).acquire_dev_cnt) == ((0 as u32))) {
        (*(in_rsrc_data)).dual_slave_core = (((2 as i32)) as u32);
        (*(in_rsrc_data)).addr_sync_mode = (0 as u32);
        (*(in_rsrc_data)).composite_mask = (0 as u32);
        (*(in_comp_grp)).tasklet_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        (*(in_comp_grp)).res_state = (((1 as i32)) as u32);
    }
    return (0 as i32);
}

// source line 1121
unsafe extern "C" fn cam_sfe_bus_start_comp_grp(mut comp_grp: *mut cam_isp_resource_node, mut bus_irq_reg_mask: *mut u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut rsrc_data: *mut cam_sfe_bus_wr_comp_grp_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_comp_grp_data);
    rsrc_data = (((*(comp_grp)).res_priv) as *mut cam_sfe_bus_wr_comp_grp_data);
    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_start_comp_grp\0".as_ptr()) as *const u8), (1134 as i32), ((b"Start SFE:%d comp_grp:%d streaming state:%d comp_mask:0x%X\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*(rsrc_data)).comp_grp_type, (*(comp_grp)).res_state, (*(rsrc_data)).composite_mask);
 };
}
 };
    if (((*(comp_grp)).res_state) == ((((4 as i32)) as u32))) {
        return (0 as i32);
    }
    (*(bus_irq_reg_mask).wrapping_offset(((0 as i32)) as isize)) = (*(rsrc_data)).comp_done_mask;
    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_start_comp_grp\0".as_ptr()) as *const u8), (1145 as i32), ((b"Start Done SFE:%d comp_grp:%d buf_done_mask:0x%x\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*(rsrc_data)).comp_grp_type, (*(bus_irq_reg_mask).wrapping_offset(((0 as i32)) as isize)));
 };
}
 };
    (*(comp_grp)).res_state = (((4 as i32)) as u32);
    return rc;
}

// source line 1152
#[inline(always)]
unsafe extern "C" fn cam_sfe_bus_stop_comp_grp(mut comp_grp: *mut cam_isp_resource_node) -> i32 {
    (*(comp_grp)).res_state = (((2 as i32)) as u32);
    return (0 as i32);
}

// source line 1160
unsafe extern "C" fn cam_sfe_bus_wr_init_comp_grp(mut index: u32, mut soc_info: *mut cam_hw_soc_info, mut bus_priv: *mut cam_sfe_bus_wr_priv, mut hw_info: *mut cam_sfe_bus_wr_hw_info, mut comp_grp: *mut cam_isp_resource_node) -> i32 {
    let mut rsrc_data: *mut cam_sfe_bus_wr_comp_grp_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_comp_grp_data);
    rsrc_data = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((48u64), (3264 as u32), ((b"cam_sfe_bus_wr_init_comp_grp\0".as_ptr()) as *const u8), (1169 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((48u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((48u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_sfe_bus_wr_comp_grp_data);
    if (!(!(rsrc_data).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(comp_grp)).res_priv = ((rsrc_data) as *mut core::ffi::c_void);
    (*(comp_grp)).res_state = (((1 as i32)) as u32);
    (*(rsrc_data)).comp_grp_type = index;
    (*(rsrc_data)).common_data = (((&raw mut (*(bus_priv)).common_data)) as *mut cam_sfe_bus_wr_common_data);
    (*(rsrc_data)).dual_slave_core = (((2 as i32)) as u32);
    (*(rsrc_data)).comp_done_mask = (*((((&raw mut (*(hw_info)).comp_done_mask)) as *mut u32)).wrapping_offset((index) as isize));
    (*(comp_grp)).top_half_handler = (Option::<unsafe extern "C" fn(u32, *mut cam_irq_th_payload) -> i32>::None);
    (*(comp_grp)).hw_intf = ((*(bus_priv)).common_data).hw_intf;
    return (0 as i32);
}

// source line 1188
unsafe extern "C" fn cam_sfe_bus_deinit_comp_grp(mut comp_grp: *mut cam_isp_resource_node) -> i32 {
    let mut rsrc_data: *mut cam_sfe_bus_wr_comp_grp_data = (((*(comp_grp)).res_priv) as *mut cam_sfe_bus_wr_comp_grp_data);
    (*(comp_grp)).start = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node) -> i32>::None);
    (*(comp_grp)).stop = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node) -> i32>::None);
    (*(comp_grp)).top_half_handler = (Option::<unsafe extern "C" fn(u32, *mut cam_irq_th_payload) -> i32>::None);
    (*(comp_grp)).bottom_half_handler = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>::None);
    (*(comp_grp)).hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    (*(comp_grp)).res_state = (0 as u32);
    (*(comp_grp)).res_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(rsrc_data).is_null())) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_deinit_comp_grp\0".as_ptr()) as *const u8), (1205 as i32), ((b"comp_grp_priv is NULL\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((rsrc_data) as *const core::ffi::c_void)); } } else { { kvfree(((rsrc_data) as *const core::ffi::c_void)); } });
    return (0 as i32);
}

// source line 1213
unsafe extern "C" fn cam_sfe_bus_wr_get_secure_mode(mut r#priv: *mut core::ffi::c_void, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut secure_mode: *mut cam_isp_hw_get_cmd_update = ((cmd_args) as *mut cam_isp_hw_get_cmd_update);
    let mut rsrc_data: *mut cam_sfe_bus_wr_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_out_data);
    let mut mode: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    rsrc_data = (((*((*(secure_mode)).res)).res_priv) as *mut cam_sfe_bus_wr_out_data);
    mode = (((*(secure_mode)).data) as *mut u32);
    (*(mode)) = (((if (((*(rsrc_data)).secure_mode) == ((((1 as i32)) as u32))) { (1 as i32) } else { (0 as i32) })) as u32);
    return (0 as i32);
}

// source line 1229
unsafe extern "C" fn cam_sfe_bus_acquire_sfe_out(mut r#priv: *mut core::ffi::c_void, mut acquire_args: *mut core::ffi::c_void, mut args_size: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut sfe_out_res_id: u32 = 0 as u32;
    let mut bus_priv: *mut cam_sfe_bus_wr_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_priv);
    let mut acq_args: *mut cam_sfe_acquire_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_acquire_args);
    let mut out_acquire_args: *mut cam_sfe_hw_sfe_out_acquire_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_hw_sfe_out_acquire_args);
    let mut rsrc_node: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rsrc_data: *mut cam_sfe_bus_wr_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_out_data);
    let mut secure_caps: u32 = 0 as u32;
    let mut mode: u32 = 0 as u32;
    let mut comp_grp_id: u32 = 0 as u32;
    let mut client_done_mask: u32 = 0 as u32;
    '__lbl_release_wm: {
        rc = ((19 as i32)).wrapping_neg();
        bus_priv = ((r#priv) as *mut cam_sfe_bus_wr_priv);
        acq_args = ((acquire_args) as *mut cam_sfe_acquire_args);
        rsrc_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
        rsrc_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_out_data);
        secure_caps = (0 as u32);
        client_done_mask = (0 as u32);
        if (((!(!(bus_priv).is_null()))) || ((!(!(acquire_args).is_null())))) {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_acquire_sfe_out\0".as_ptr()) as *const u8), (1245 as i32), ((b"Invalid Param\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        comp_grp_id = (((11 as i32)) as u32);
        out_acquire_args = ((cam_sfe_acquire_args::__fld_ptr_sfe_out(((acq_args) as *mut cam_sfe_acquire_args))) as *mut cam_sfe_hw_sfe_out_acquire_args);
        { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_acquire_sfe_out\0".as_ptr()) as *const u8), (1254 as i32), ((b"SFE:%d Acquire out_type:0x%X\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, (*((*(out_acquire_args)).out_port_info)).res_type);
 };
}
 };
        sfe_out_res_id = cam_sfe_bus_wr_get_out_res_id((*((*(out_acquire_args)).out_port_info)).res_type);
        if ((sfe_out_res_id) == ((((18 as i32)) as u32))) {
            return ((19 as i32)).wrapping_neg();
        }
        rsrc_node = (((((*(bus_priv)).sfe_out).wrapping_offset((sfe_out_res_id) as isize))) as *mut cam_isp_resource_node);
        if (((*(rsrc_node)).res_state) != ((((1 as i32)) as u32))) {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_acquire_sfe_out\0".as_ptr()) as *const u8), (1266 as i32), ((b"SFE:%d out_type:0x%X resource not available state:%d\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, sfe_out_res_id, (*(rsrc_node)).res_state);
 };
            return ((16 as i32)).wrapping_neg();
        }
        if (!(!((*(acq_args)).buf_done_controller).is_null())) {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_acquire_sfe_out\0".as_ptr()) as *const u8), (1271 as i32), ((b"Invalid buf done controller\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        rsrc_data = (((*(rsrc_node)).res_priv) as *mut cam_sfe_bus_wr_out_data);
        (*((*(rsrc_data)).common_data)).buf_done_controller = (*(acq_args)).buf_done_controller;
        (*((*(rsrc_data)).common_data)).event_cb = (*(acq_args)).event_cb;
        (*(rsrc_data)).r#priv = (*(acq_args)).r#priv;
        (*(rsrc_data)).bus_priv = bus_priv;
        secure_caps = ((cam_sfe_bus_can_be_secure((*(rsrc_data)).out_type)) as u32);
        mode = (*((*(out_acquire_args)).out_port_info)).secure_mode;
        mutex_lock((((&raw mut (*((*(rsrc_data)).common_data)).bus_mutex)) as *mut mutex));
        if (secure_caps) != 0 {
            if (!(((*((*(rsrc_data)).common_data)).num_sec_out) != 0)) {
                (*(rsrc_data)).secure_mode = mode;
                (*((*(rsrc_data)).common_data)).secure_mode = mode;
            } else {
                if ((mode) == ((*((*(rsrc_data)).common_data)).secure_mode)) {
                    (*(rsrc_data)).secure_mode = (*((*(rsrc_data)).common_data)).secure_mode;
                } else {
                    rc = ((22 as i32)).wrapping_neg();
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_sfe_bus_acquire_sfe_out\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (30 as i32), (1 as i32), ((b"cam_sfe_bus_acquire_sfe_out\0".as_ptr()) as *const u8), (1299 as i32), ((b"Mismatch: Acquire mode[%d], drvr mode[%d]\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).secure_mode, mode);
 };
 };
                    mutex_unlock((((&raw mut (*((*(rsrc_data)).common_data)).bus_mutex)) as *mut mutex));
                    return rc;
                }
            }
            { let __lp = ((&raw mut (*((*(rsrc_data)).common_data)).num_sec_out)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
        mutex_unlock((((&raw mut (*((*(rsrc_data)).common_data)).bus_mutex)) as *mut mutex));
        (*(bus_priv)).tasklet_info = (*(acq_args)).tasklet;
        (*(rsrc_node)).is_rdi_primary_res = ((0 as i32)) != 0;
        (*(rsrc_node)).res_id = (*((*(out_acquire_args)).out_port_info)).res_type;
        (*(rsrc_node)).tasklet_info = (*(acq_args)).tasklet;
        (*(rsrc_node)).cdm_ops = (((*(out_acquire_args)).cdm_ops) as *mut core::ffi::c_void);
        (*(rsrc_data)).cdm_util_ops = (*(out_acquire_args)).cdm_ops;
        (*(rsrc_data)).format = (*((*(out_acquire_args)).out_port_info)).format;
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(rsrc_data)).num_wm))) { break '__kf_loop_1; }
                rc = cam_sfe_bus_acquire_wm(bus_priv, out_acquire_args, (*(acq_args)).tasklet, sfe_out_res_id, ((i) as u32), (((((*(rsrc_data)).wm_res).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node), (((&raw mut (client_done_mask))) as *mut u32), (((&raw mut (comp_grp_id))) as *mut u32));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_acquire_sfe_out\0".as_ptr()) as *const u8), (1331 as i32), ((b"Failed to acquire WM SFE:%d out_type:%d rc:%d\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, sfe_out_res_id, rc);
 };
                    break '__lbl_release_wm;
                }
            }
        }
        rc = cam_sfe_bus_acquire_comp_grp(bus_priv, (*(out_acquire_args)).out_port_info, (*(acq_args)).tasklet, (*(out_acquire_args)).is_dual, (*(out_acquire_args)).is_master, (*(rsrc_data)).comp_grp, comp_grp_id);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_acquire_sfe_out\0".as_ptr()) as *const u8), (1348 as i32), ((b"Failed to acquire comp_grp SFE:%d out_type:%d rc:%d\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, sfe_out_res_id, rc);
 };
            break '__lbl_release_wm;
        }
        (*(rsrc_data)).is_dual = (*(out_acquire_args)).is_dual;
        (*(rsrc_data)).is_master = (*(out_acquire_args)).is_master;
        cam_sfe_bus_add_wm_to_comp_grp((*(rsrc_data)).comp_grp, client_done_mask);
        (*(rsrc_node)).res_state = (((2 as i32)) as u32);
        (*(out_acquire_args)).rsrc_node = rsrc_node;
        (*(out_acquire_args)).comp_grp_id = comp_grp_id;
        { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_acquire_sfe_out\0".as_ptr()) as *const u8), (1362 as i32), ((b"Acquire successful\0".as_ptr()) as *const u8));
 };
}
 };
        return rc;
    } // label: release_wm
    {
        { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((i) >= ((0 as i32)))) { break '__kf_loop_2; }
            cam_sfe_bus_release_wm(((bus_priv) as *mut core::ffi::c_void), (((((*(rsrc_data)).wm_res).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node));
        }
    }
    return rc;
    0 as i32
}

// source line 1373
unsafe extern "C" fn cam_sfe_bus_release_sfe_out(mut bus_priv: *mut core::ffi::c_void, mut release_args: *mut core::ffi::c_void, mut args_size: u32) -> i32 {
    let mut i: u32 = 0 as u32;
    let mut sfe_out: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rsrc_data: *mut cam_sfe_bus_wr_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_out_data);
    let mut secure_caps: u32 = (0 as u32);
    if (((!(!(bus_priv).is_null()))) || ((!(!(release_args).is_null())))) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_release_sfe_out\0".as_ptr()) as *const u8), (1383 as i32), ((b"Invalid input bus_priv %pK release_args %pK\0".as_ptr()) as *const u8), bus_priv, release_args);
 };
        return ((22 as i32)).wrapping_neg();
    }
    sfe_out = ((release_args) as *mut cam_isp_resource_node);
    rsrc_data = (((*(sfe_out)).res_priv) as *mut cam_sfe_bus_wr_out_data);
    if (((*(sfe_out)).res_state) != ((((2 as i32)) as u32))) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_release_sfe_out\0".as_ptr()) as *const u8), (1394 as i32), ((b"Invalid resource state:%d SFE:%d out_type:0x%X\0".as_ptr()) as *const u8), (*(sfe_out)).res_state, (*((*(rsrc_data)).common_data)).core_index, (*(sfe_out)).res_id);
 };
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(rsrc_data)).num_wm))) { break '__kf_loop_1; }
            cam_sfe_bus_release_wm(bus_priv, (((((*(rsrc_data)).wm_res).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node));
        }
    }
    if !((*(rsrc_data)).comp_grp).is_null() {
        cam_sfe_bus_release_comp_grp(((bus_priv) as *mut cam_sfe_bus_wr_priv), (*(rsrc_data)).comp_grp);
    }
    (*(sfe_out)).tasklet_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*(sfe_out)).cdm_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*(rsrc_data)).cdm_util_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_utils_ops);
    secure_caps = ((cam_sfe_bus_can_be_secure((*(rsrc_data)).out_type)) as u32);
    mutex_lock((((&raw mut (*((*(rsrc_data)).common_data)).bus_mutex)) as *mut mutex));
    if (secure_caps) != 0 {
        if (((*(rsrc_data)).secure_mode) == ((*((*(rsrc_data)).common_data)).secure_mode)) {
            { let __lp = ((&raw mut (*((*(rsrc_data)).common_data)).num_sec_out)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            (*(rsrc_data)).secure_mode = (0 as u32);
        } else {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_release_sfe_out\0".as_ptr()) as *const u8), (1425 as i32), ((b"driver[%d],resource[%d] mismatch\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).secure_mode, (*(rsrc_data)).secure_mode);
 };
        }
        if (!(((*((*(rsrc_data)).common_data)).num_sec_out) != 0)) {
            (*((*(rsrc_data)).common_data)).secure_mode = (0 as u32);
        }
    }
    mutex_unlock((((&raw mut (*((*(rsrc_data)).common_data)).bus_mutex)) as *mut mutex));
    if (((*(sfe_out)).res_state) == ((((2 as i32)) as u32))) {
        (*(sfe_out)).res_state = (((1 as i32)) as u32);
    }
    return (0 as i32);
}

// source line 1440
unsafe extern "C" fn cam_sfe_bus_wr_get_evt_payload(mut common_data: *mut cam_sfe_bus_wr_common_data, mut evt_payload: *mut *mut cam_sfe_bus_wr_irq_evt_payload) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_done: {
        spin_lock((((&raw mut (*(common_data)).spin_lock)) as *mut spinlock));
        if (!((*(common_data)).err_irq_subscribe)) {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_sfe_bus_wr_get_evt_payload\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_get_evt_payload\0".as_ptr()) as *const u8), (1450 as i32), ((b"SFE:%d Bus uninitialized\0".as_ptr()) as *const u8), (*(common_data)).core_index);
 };
 };
            (*(evt_payload)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_irq_evt_payload);
            rc = ((1 as i32)).wrapping_neg();
            break '__lbl_done;
        }
        if (list_empty((((((&raw mut (*(common_data)).free_payload_list)) as *mut list_head)) as *const list_head))) != 0 {
            { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"cam_sfe_bus_wr_get_evt_payload\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_get_evt_payload\0".as_ptr()) as *const u8), (1457 as i32), ((b"No free BUS event payload\0".as_ptr()) as *const u8));
 };
 };
            (*(evt_payload)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_irq_evt_payload);
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_done;
        }
        (*(evt_payload)) = { {
}
((((((((*((((&raw mut (*(common_data)).free_payload_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_sfe_bus_wr_irq_evt_payload) };
        list_del_init((((&raw mut (*((*(evt_payload)))).list)) as *mut list_head));
        rc = (0 as i32);
    } // label: done
    spin_unlock((((&raw mut (*(common_data)).spin_lock)) as *mut spinlock));
    return rc;
    0 as i32
}

// source line 1472
unsafe extern "C" fn cam_sfe_bus_wr_put_evt_payload(mut common_data: *mut cam_sfe_bus_wr_common_data, mut evt_payload: *mut *mut cam_sfe_bus_wr_irq_evt_payload) -> i32 {
    let mut flags: u64 = 0 as u64;
    if (!(!(common_data).is_null())) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_put_evt_payload\0".as_ptr()) as *const u8), (1479 as i32), ((b"Invalid param common_data NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(evt_payload))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_irq_evt_payload))) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_put_evt_payload\0".as_ptr()) as *const u8), (1484 as i32), ((b"No payload to put\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    { memset((((*(evt_payload))) as *mut core::ffi::c_void), (0 as i32), (104u64)) };
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(common_data)).spin_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if (*(common_data)).err_irq_subscribe {
        list_add_tail((((&raw mut (*((*(evt_payload)))).list)) as *mut list_head), (((&raw mut (*(common_data)).free_payload_list)) as *mut list_head));
    }
    spin_unlock_irqrestore((((&raw mut (*(common_data)).spin_lock)) as *mut spinlock), flags);
    (*(evt_payload)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_irq_evt_payload);
    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_wr_put_evt_payload\0".as_ptr()) as *const u8), (1497 as i32), ((b"Exit\0".as_ptr()) as *const u8));
 };
}
 };
    return (0 as i32);
}

// source line 1501
unsafe extern "C" fn cam_sfe_bus_start_sfe_out(mut sfe_out: *mut cam_isp_resource_node) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut rsrc_data: *mut cam_sfe_bus_wr_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_out_data);
    let mut bus_priv: *mut cam_sfe_bus_wr_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_priv);
    let mut common_data: *mut cam_sfe_bus_wr_common_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_common_data);
    let mut bus_irq_reg_mask: [u32; 1] = core::mem::zeroed::<[u32; 1]>();
    '__lbl_end: {
        rc = (0 as i32);
        rsrc_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_out_data);
        common_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_common_data);
        if (!(!(sfe_out).is_null())) {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_start_sfe_out\0".as_ptr()) as *const u8), (1511 as i32), ((b"Invalid input\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        rsrc_data = (((*(sfe_out)).res_priv) as *mut cam_sfe_bus_wr_out_data);
        bus_priv = (*(rsrc_data)).bus_priv;
        common_data = (*(rsrc_data)).common_data;
        if (((*(sfe_out)).res_state) != ((((2 as i32)) as u32))) {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_start_sfe_out\0".as_ptr()) as *const u8), (1523 as i32), ((b"Invalid resource state:%d SFE:%d out_type:0x%X\0".as_ptr()) as *const u8), (*(sfe_out)).res_state, (*((*(rsrc_data)).common_data)).core_index, (*(rsrc_data)).out_type);
 };
            return ((13 as i32)).wrapping_neg();
        }
        if (!(((*(bus_priv)).common_data).err_irq_subscribe)) {
            rc = cam_sfe_bus_subscribe_error_irq(bus_priv);
            if (rc) != 0 {
                return rc;
            }
        }
        { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_start_sfe_out\0".as_ptr()) as *const u8), (1535 as i32), ((b"Start SFE:%d out_type:0x%X\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*(rsrc_data)).out_type);
 };
}
 };
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(rsrc_data)).num_wm))) { break '__kf_loop_1; }
                rc = cam_sfe_bus_start_wm((((((*(rsrc_data)).wm_res).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_start_sfe_out\0".as_ptr()) as *const u8), (1543 as i32), ((b"SFE:%d Start Failed for out_type:0x%X\0".as_ptr()) as *const u8), (*(sfe_out)).res_state, (*((*(rsrc_data)).common_data)).core_index, (*(rsrc_data)).out_type);
 };
                    return rc;
                }
            }
        }
        memset((((((&raw mut (bus_irq_reg_mask))) as *mut u32)) as *mut core::ffi::c_void), (0 as i32), (4u64));
        rc = cam_sfe_bus_start_comp_grp((*(rsrc_data)).comp_grp, (((&raw mut (bus_irq_reg_mask))) as *mut u32));
        if ((((*(rsrc_data)).is_dual) != 0) && ((!(((*(rsrc_data)).is_master) != 0)))) {
            break '__lbl_end;
        }
        (*(sfe_out)).irq_handle = cam_irq_controller_subscribe_irq((*(common_data)).buf_done_controller, (((1 as i32)) as u32), (((&raw mut (bus_irq_reg_mask))) as *mut u32), ((sfe_out) as *mut core::ffi::c_void), (*(sfe_out)).top_half_handler, (*(sfe_out)).bottom_half_handler, (*(sfe_out)).tasklet_info, (((&raw mut (tasklet_bh_api))) as *mut cam_irq_bh_api), (0 as u32));
        if (((*(sfe_out)).irq_handle) < ((1 as i32))) {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_start_sfe_out\0".as_ptr()) as *const u8), (1568 as i32), ((b"Subscribe IRQ failed for sfe out_res: %d\0".as_ptr()) as *const u8), (*(sfe_out)).res_id);
 };
            (*(sfe_out)).irq_handle = (0 as i32);
            return ((14 as i32)).wrapping_neg();
        }
    } // label: end
    (*(sfe_out)).res_state = (((4 as i32)) as u32);
    return rc;
    0 as i32
}

// source line 1577
unsafe extern "C" fn cam_sfe_bus_stop_sfe_out(mut sfe_out: *mut cam_isp_resource_node) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut rsrc_data: *mut cam_sfe_bus_wr_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_out_data);
    let mut bus_priv: *mut cam_sfe_bus_wr_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_priv);
    let mut common_data: *mut cam_sfe_bus_wr_common_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_common_data);
    if (!(!(sfe_out).is_null())) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_stop_sfe_out\0".as_ptr()) as *const u8), (1586 as i32), ((b"Invalid input\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    rsrc_data = (((*(sfe_out)).res_priv) as *mut cam_sfe_bus_wr_out_data);
    bus_priv = (*(rsrc_data)).bus_priv;
    common_data = (*(rsrc_data)).common_data;
    if (((((*(sfe_out)).res_state) == ((((1 as i32)) as u32)))) || ((((*(sfe_out)).res_state) == ((((2 as i32)) as u32))))) {
        { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_stop_sfe_out\0".as_ptr()) as *const u8), (1598 as i32), ((b"Stop SFE:%d out_type:0x%X state:%d\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*(rsrc_data)).out_type, (*(sfe_out)).res_state);
 };
}
 };
        return rc;
    }
    rc = cam_sfe_bus_stop_comp_grp((*(rsrc_data)).comp_grp);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(rsrc_data)).num_wm))) { break '__kf_loop_1; }
            rc = cam_sfe_bus_stop_wm((((((*(rsrc_data)).wm_res).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node));
        }
    }
    if ((*(sfe_out)).irq_handle) != 0 {
        cam_irq_controller_unsubscribe_irq((*(common_data)).buf_done_controller, (((*(sfe_out)).irq_handle) as u32));
        (*(sfe_out)).irq_handle = (0 as i32);
    }
    if ((*(bus_priv)).common_data).err_irq_subscribe {
        if ((*(bus_priv)).error_irq_handle) != 0 {
            rc = cam_irq_controller_unsubscribe_irq(((*(bus_priv)).common_data).bus_irq_controller, (((*(bus_priv)).error_irq_handle) as u32));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (30 as i32), (2 as i32), ((b"cam_sfe_bus_stop_sfe_out\0".as_ptr()) as *const u8), (1624 as i32), ((b"failed to unsubscribe error irqs\0".as_ptr()) as *const u8));
 };
            }
            (*(bus_priv)).error_irq_handle = (0 as i32);
        }
        if ((*(bus_priv)).bus_irq_handle) != 0 {
            rc = cam_irq_controller_unsubscribe_irq(((*(bus_priv)).common_data).sfe_irq_controller, (((*(bus_priv)).bus_irq_handle) as u32));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (30 as i32), (2 as i32), ((b"cam_sfe_bus_stop_sfe_out\0".as_ptr()) as *const u8), (1633 as i32), ((b"failed to unsubscribe top irq\0".as_ptr()) as *const u8));
 };
            }
            (*(bus_priv)).bus_irq_handle = (0 as i32);
            cam_irq_controller_unregister_dependent(((*(bus_priv)).common_data).sfe_irq_controller, ((*(bus_priv)).common_data).bus_irq_controller);
        }
        ((*(bus_priv)).common_data).err_irq_subscribe = ((0 as i32)) != 0;
    }
    (*(sfe_out)).res_state = (((2 as i32)) as u32);
    return rc;
}

// source line 1647
unsafe extern "C" fn cam_sfe_bus_handle_sfe_out_done_top_half(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut sfe_out: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rsrc_data: *mut cam_sfe_bus_wr_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_out_data);
    let mut evt_payload: *mut cam_sfe_bus_wr_irq_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_irq_evt_payload);
    let mut resource_data: *mut cam_sfe_bus_wr_comp_grp_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_comp_grp_data);
    let mut wm_rsrc_data: *mut cam_sfe_bus_wr_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_wm_resource_data);
    let mut status_0: u32 = 0 as u32;
    sfe_out = (((*(th_payload)).handler_priv) as *mut cam_isp_resource_node);
    if (!(!(sfe_out).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_sfe_bus_handle_sfe_out_done_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (30 as i32), (1 as i32), ((b"cam_sfe_bus_handle_sfe_out_done_top_half\0".as_ptr()) as *const u8), (1662 as i32), ((b"No resource\0".as_ptr()) as *const u8));
 };
 };
        return ((19 as i32)).wrapping_neg();
    }
    rsrc_data = (((*(sfe_out)).res_priv) as *mut cam_sfe_bus_wr_out_data);
    resource_data = (((*((*(rsrc_data)).comp_grp)).res_priv) as *mut cam_sfe_bus_wr_comp_grp_data);
    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_handle_sfe_out_done_top_half\0".as_ptr()) as *const u8), (1671 as i32), ((b"SFE:%d Bus IRQ status_0: 0x%X\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize)));
 };
}
 };
    rc = cam_sfe_bus_wr_get_evt_payload((*(rsrc_data)).common_data, (((&raw mut (evt_payload))) as *mut *mut cam_sfe_bus_wr_irq_evt_payload));
    if (rc) != 0 {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_sfe_bus_handle_sfe_out_done_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (30 as i32), (3 as i32), ((b"cam_sfe_bus_handle_sfe_out_done_top_half\0".as_ptr()) as *const u8), (1679 as i32), ((b"Failed to get payload for SFE:%d Bus IRQ status_0: 0x%X\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize)));
 };
 };
        return rc;
    }
    cam_isp_hw_get_timestamp((((&raw mut (*(evt_payload)).ts)) as *mut cam_isp_timestamp));
    (*(evt_payload)).core_index = (*((*(rsrc_data)).common_data)).core_index;
    (*(evt_payload)).evt_id = evt_id;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(th_payload)).num_registers))) { break '__kf_loop_1; }
            (*((((&raw mut (*(evt_payload)).irq_reg_val)) as *mut u32)).wrapping_offset((i) as isize)) = (*((*(th_payload)).evt_status_arr).wrapping_offset((i) as isize));
        }
    }
    (*(th_payload)).evt_payload_priv = ((evt_payload) as *mut core::ffi::c_void);
    status_0 = (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize));
    if (((status_0) & ((*(resource_data)).comp_done_mask))) != 0 {
        wm_rsrc_data = (((*((*(rsrc_data)).wm_res)).res_priv) as *mut cam_sfe_bus_wr_wm_resource_data);
        (*(evt_payload)).last_consumed_addr = cam_io_r_mb(((((*((*(wm_rsrc_data)).common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(wm_rsrc_data)).hw_regs)).addr_status_0) as isize) as *mut core::ffi::c_void));
        trace_cam_log_event(((b"bufdone\0".as_ptr()) as *const u8), ((b"bufdone_IRQ\0".as_ptr()) as *const u8), ((status_0) as u64), (((*(resource_data)).comp_grp_type) as u64));
    }
    return rc;
}

// source line 1708
unsafe extern "C" fn cam_sfe_bus_handle_comp_done_bottom_half(mut handler_priv: *mut core::ffi::c_void, mut evt_payload_priv: *mut core::ffi::c_void, mut comp_grp_id: *mut u32) -> i32 {
    let mut rc: i32 = (1 as i32);
    let mut comp_grp: *mut cam_isp_resource_node = ((handler_priv) as *mut cam_isp_resource_node);
    let mut evt_payload: *mut cam_sfe_bus_wr_irq_evt_payload = ((evt_payload_priv) as *mut cam_sfe_bus_wr_irq_evt_payload);
    let mut rsrc_data: *mut cam_sfe_bus_wr_comp_grp_data = (((*(comp_grp)).res_priv) as *mut cam_sfe_bus_wr_comp_grp_data);
    let mut cam_sfe_irq_regs: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut status_0: u32 = 0 as u32;
    if (!(!(evt_payload).is_null())) {
        return rc;
    }
    if ((((*(rsrc_data)).is_dual) != 0) && ((!(((*(rsrc_data)).is_master) != 0)))) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_handle_comp_done_bottom_half\0".as_ptr()) as *const u8), (1725 as i32), ((b"Invalid comp_grp:%u is_master:%u\0".as_ptr()) as *const u8), (*(rsrc_data)).comp_grp_type, (*(rsrc_data)).is_master);
 };
        return rc;
    }
    cam_sfe_irq_regs = (((&raw mut (*(evt_payload)).irq_reg_val)) as *mut u32);
    status_0 = (*(cam_sfe_irq_regs).wrapping_offset(((0 as i32)) as isize));
    if (((status_0) & ((*(rsrc_data)).comp_done_mask))) != 0 {
        (*(evt_payload)).evt_id = (((5 as i32)) as u32);
        rc = (0 as i32);
    }
    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_handle_comp_done_bottom_half\0".as_ptr()) as *const u8), (1739 as i32), ((b"SFE:%d comp_grp:%d Bus IRQ status_0: 0x%X rc:%d\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*(rsrc_data)).comp_grp_type, status_0, rc);
 };
}
 };
    (*(comp_grp_id)) = (*(rsrc_data)).comp_grp_type;
    return rc;
}

// source line 1746
unsafe extern "C" fn cam_sfe_bus_handle_sfe_out_done_bottom_half(mut handler_priv: *mut core::ffi::c_void, mut evt_payload_priv: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut evt_id: u32 = (0 as u32);
    let mut sfe_out: *mut cam_isp_resource_node = ((handler_priv) as *mut cam_isp_resource_node);
    let mut rsrc_data: *mut cam_sfe_bus_wr_out_data = (((*(sfe_out)).res_priv) as *mut cam_sfe_bus_wr_out_data);
    let mut evt_payload: *mut cam_sfe_bus_wr_irq_evt_payload = ((evt_payload_priv) as *mut cam_sfe_bus_wr_irq_evt_payload);
    let mut evt_info: cam_isp_hw_event_info = core::mem::zeroed::<cam_isp_hw_event_info>();
    let mut bufdone_evt_info: cam_isp_hw_bufdone_event_info = { let mut __init: cam_isp_hw_bufdone_event_info = core::mem::zeroed();
__init.res_id = (0 as u32);
__init };
    let mut ctx: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut comp_grp_id: u32 = (0 as u32);
    rc = cam_sfe_bus_handle_comp_done_bottom_half((((*(rsrc_data)).comp_grp) as *mut core::ffi::c_void), evt_payload_priv, (((&raw mut (comp_grp_id))) as *mut u32));
    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_handle_sfe_out_done_bottom_half\0".as_ptr()) as *const u8), (1764 as i32), ((b"SFE:%d out_type:0x%x comp_grp_id:%d rc:%d\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*(rsrc_data)).out_type, comp_grp_id, rc);
 };
}
 };
    ctx = (*(rsrc_data)).r#priv;
    match ((rc) as i128) {
        0 => '__kf_sw_1: {
            evt_id = (*(evt_payload)).evt_id;
            (evt_info).res_type = (*(sfe_out)).res_type;
            (evt_info).hw_idx = (*((*(sfe_out)).hw_intf)).hw_idx;
            (evt_info).hw_type = (((7 as i32)) as u32);
            (evt_info).res_id = (*(sfe_out)).res_id;
            (bufdone_evt_info).res_id = (*(sfe_out)).res_id;
            (bufdone_evt_info).comp_grp_id = comp_grp_id;
            (bufdone_evt_info).last_consumed_addr = (*(evt_payload)).last_consumed_addr;
            (evt_info).event_data = (((((&raw mut (bufdone_evt_info))) as *mut cam_isp_hw_bufdone_event_info)) as *mut core::ffi::c_void);
            if ((*((*(rsrc_data)).common_data)).event_cb).is_some() {
                (((*((*(rsrc_data)).common_data)).event_cb).unwrap_unchecked())(ctx, evt_id, (((((&raw mut (evt_info))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void));
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    cam_sfe_bus_wr_put_evt_payload((*(rsrc_data)).common_data, (((&raw mut (evt_payload))) as *mut *mut cam_sfe_bus_wr_irq_evt_payload));
    return rc;
}

// source line 1794
unsafe extern "C" fn cam_sfe_bus_init_sfe_out_resource(mut index: u32, mut bus_priv: *mut cam_sfe_bus_wr_priv, mut hw_info: *mut cam_sfe_bus_wr_hw_info) -> i32 {
    let mut sfe_out: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rsrc_data: *mut cam_sfe_bus_wr_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_out_data);
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut sfe_out_type: i32 = cam_sfe_bus_wr_get_out_type(bus_priv, ((index) as i32));
    if ((((sfe_out_type) < ((0 as i32)))) || (((sfe_out_type) >= ((18 as i32))))) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_init_sfe_out_resource\0".as_ptr()) as *const u8), (1808 as i32), ((b"Init SFE Out failed, Invalid type=%d\0".as_ptr()) as *const u8), sfe_out_type);
 };
        return ((22 as i32)).wrapping_neg();
    }
    sfe_out = (((((*(bus_priv)).sfe_out).wrapping_offset((sfe_out_type) as isize))) as *mut cam_isp_resource_node);
    if (((((*(sfe_out)).res_state) != ((0 as u32)))) || (!((*(sfe_out)).res_priv).is_null())) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_init_sfe_out_resource\0".as_ptr()) as *const u8), (1816 as i32), ((b"sfe_out_type %d has already been initialized\0".as_ptr()) as *const u8), sfe_out_type);
 };
        return ((14 as i32)).wrapping_neg();
    }
    rsrc_data = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((112u64), (3264 as u32), ((b"cam_sfe_bus_init_sfe_out_resource\0".as_ptr()) as *const u8), (1821 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((112u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((112u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_sfe_bus_wr_out_data);
    if (!(!(rsrc_data).is_null())) {
        rc = ((12 as i32)).wrapping_neg();
        return rc;
    }
    (*(sfe_out)).res_priv = ((rsrc_data) as *mut core::ffi::c_void);
    (*(sfe_out)).res_type = (((12 as i32)) as u32);
    (*(sfe_out)).res_state = (((1 as i32)) as u32);
    INIT_LIST_HEAD((((&raw mut (*(sfe_out)).list)) as *mut list_head));
    (*(rsrc_data)).source_group = ((*((((&raw mut (*(hw_info)).sfe_out_hw_info)) as *mut cam_sfe_bus_sfe_out_hw_info)).wrapping_offset((index) as isize))).source_group;
    (*(rsrc_data)).out_type = ((*((((&raw mut (*(hw_info)).sfe_out_hw_info)) as *mut cam_sfe_bus_sfe_out_hw_info)).wrapping_offset((index) as isize))).sfe_out_type;
    (*(rsrc_data)).common_data = (((&raw mut (*(bus_priv)).common_data)) as *mut cam_sfe_bus_wr_common_data);
    (*(rsrc_data)).max_width = ((*((((&raw mut (*(hw_info)).sfe_out_hw_info)) as *mut cam_sfe_bus_sfe_out_hw_info)).wrapping_offset((index) as isize))).max_width;
    (*(rsrc_data)).max_height = ((*((((&raw mut (*(hw_info)).sfe_out_hw_info)) as *mut cam_sfe_bus_sfe_out_hw_info)).wrapping_offset((index) as isize))).max_height;
    (*(rsrc_data)).secure_mode = (0 as u32);
    (*(rsrc_data)).num_wm = ((*((((&raw mut (*(hw_info)).sfe_out_hw_info)) as *mut cam_sfe_bus_sfe_out_hw_info)).wrapping_offset((index) as isize))).num_wm;
    (*(rsrc_data)).wm_res = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((((152u64)).wrapping_mul((((*(rsrc_data)).num_wm) as u64))), (3264 as u32), ((b"cam_sfe_bus_init_sfe_out_resource\0".as_ptr()) as *const u8), (1846 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((((152u64)).wrapping_mul((((*(rsrc_data)).num_wm) as u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((((152u64)).wrapping_mul((((*(rsrc_data)).num_wm) as u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_isp_resource_node);
    if (!(!((*(rsrc_data)).wm_res).is_null())) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_init_sfe_out_resource\0".as_ptr()) as *const u8), (1848 as i32), ((b"Failed to alloc for wm_res\0".as_ptr()) as *const u8));
 };
        return ((12 as i32)).wrapping_neg();
    }
    rc = cam_sfe_bus_init_wm_resource(((*((((&raw mut (*(hw_info)).sfe_out_hw_info)) as *mut cam_sfe_bus_sfe_out_hw_info)).wrapping_offset((index) as isize))).wm_idx, bus_priv, hw_info, (((((*(rsrc_data)).wm_res).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node), (((&raw mut (*(rsrc_data)).comp_grp)) as *mut *mut cam_isp_resource_node), ((*((((&raw mut (*(hw_info)).sfe_out_hw_info)) as *mut cam_sfe_bus_sfe_out_hw_info)).wrapping_offset((index) as isize))).name, (((*((((&raw mut (*(hw_info)).sfe_out_hw_info)) as *mut cam_sfe_bus_sfe_out_hw_info)).wrapping_offset((index) as isize))).en_line_done) != 0);
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_init_sfe_out_resource\0".as_ptr()) as *const u8), (1862 as i32), ((b"SFE:%d init WM:%d failed rc:%d\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, i, rc);
 };
        return rc;
    }
    (*(sfe_out)).start = Some(cam_sfe_bus_start_sfe_out);
    (*(sfe_out)).stop = Some(cam_sfe_bus_stop_sfe_out);
    (*(sfe_out)).top_half_handler = Some(cam_sfe_bus_handle_sfe_out_done_top_half);
    (*(sfe_out)).bottom_half_handler = Some(cam_sfe_bus_handle_sfe_out_done_bottom_half);
    (*(sfe_out)).process_cmd = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node, u32, *mut core::ffi::c_void, u32) -> i32>::None);
    (*(sfe_out)).hw_intf = ((*(bus_priv)).common_data).hw_intf;
    (*(sfe_out)).irq_handle = (0 as i32);
    return (0 as i32);
}

// source line 1879
unsafe extern "C" fn cam_sfe_bus_deinit_sfe_out_resource(mut sfe_out: *mut cam_isp_resource_node) -> i32 {
    let mut rsrc_data: *mut cam_sfe_bus_wr_out_data = (((*(sfe_out)).res_priv) as *mut cam_sfe_bus_wr_out_data);
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    if (((*(sfe_out)).res_state) == ((0 as u32))) {
        return (0 as i32);
    }
    (*(sfe_out)).start = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node) -> i32>::None);
    (*(sfe_out)).stop = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node) -> i32>::None);
    (*(sfe_out)).top_half_handler = (Option::<unsafe extern "C" fn(u32, *mut cam_irq_th_payload) -> i32>::None);
    (*(sfe_out)).bottom_half_handler = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>::None);
    (*(sfe_out)).hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    (*(sfe_out)).irq_handle = (0 as i32);
    (*(sfe_out)).res_state = (0 as u32);
    INIT_LIST_HEAD((((&raw mut (*(sfe_out)).list)) as *mut list_head));
    (*(sfe_out)).res_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(rsrc_data).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(rsrc_data)).comp_grp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(rsrc_data)).num_wm))) { break '__kf_loop_1; }
            rc = cam_sfe_bus_deinit_wm_resource((((((*(rsrc_data)).wm_res).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node));
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_deinit_sfe_out_resource\0".as_ptr()) as *const u8), (1913 as i32), ((b"SFE:%d deinit WM:%d failed rc:%d\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, i, rc);
 };
            }
        }
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((rsrc_data) as *const core::ffi::c_void)); } } else { { kvfree(((rsrc_data) as *const core::ffi::c_void)); } });
    return (0 as i32);
}

// source line 1921
#[inline(always)]
unsafe extern "C" fn __cam_sfe_bus_wr_print_wm_info(mut wm_data: *mut cam_sfe_bus_wr_wm_resource_data) {
    let mut addr_status0: u32 = 0 as u32;
    let mut addr_status1: u32 = 0 as u32;
    let mut addr_status2: u32 = 0 as u32;
    let mut addr_status3: u32 = 0 as u32;
    addr_status0 = cam_io_r_mb(((((*((*(wm_data)).common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(wm_data)).hw_regs)).addr_status_0) as isize) as *mut core::ffi::c_void));
    addr_status1 = cam_io_r_mb(((((*((*(wm_data)).common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(wm_data)).hw_regs)).addr_status_1) as isize) as *mut core::ffi::c_void));
    addr_status2 = cam_io_r_mb(((((*((*(wm_data)).common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(wm_data)).hw_regs)).addr_status_2) as isize) as *mut core::ffi::c_void));
    addr_status3 = cam_io_r_mb(((((*((*(wm_data)).common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(wm_data)).hw_regs)).addr_status_3) as isize) as *mut core::ffi::c_void));
    { cam_print_log((3 as i32), (30 as i32), (3 as i32), ((b"__cam_sfe_bus_wr_print_wm_info\0".as_ptr()) as *const u8), (1941 as i32), ((b"SFE:%u WM:%u width:%u height:%u stride:%u x_init:%u en_cfg:%u acquired width:%u height:%u pack_cfg: 0x%x\0".as_ptr()) as *const u8), (*((*(wm_data)).common_data)).core_index, (*(wm_data)).index, (*(wm_data)).width, (*(wm_data)).height, (*(wm_data)).stride, (*(wm_data)).h_init, (*(wm_data)).en_cfg, (*(wm_data)).acquired_width, (*(wm_data)).acquired_height, (*(wm_data)).pack_fmt);
 };
    { cam_print_log((3 as i32), (30 as i32), (3 as i32), ((b"__cam_sfe_bus_wr_print_wm_info\0".as_ptr()) as *const u8), (1946 as i32), ((b"SFE:%u WM:%u last_consumed_image_addr:0x%x last_consumed_frame_header:0x%x fifo_word_cnt:%d [FH + Image] current_image_addr:0x%x\0".as_ptr()) as *const u8), (*((*((*(wm_data)).common_data)).hw_intf)).hw_idx, (*(wm_data)).index, addr_status0, addr_status1, addr_status2, addr_status3);
 };
}

// source line 1949
unsafe extern "C" fn cam_sfe_bus_wr_print_dimensions(mut sfe_out_res_id: u32, mut bus_priv: *mut cam_sfe_bus_wr_priv) -> i32 {
    let mut rsrc_node: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut wm_res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rsrc_data: *mut cam_sfe_bus_wr_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_out_data);
    let mut wm_data: *mut cam_sfe_bus_wr_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_wm_resource_data);
    let mut i: i32 = 0 as i32;
    let mut wm_idx: i32 = 0 as i32;
    rsrc_node = (((((*(bus_priv)).sfe_out).wrapping_offset((sfe_out_res_id) as isize))) as *mut cam_isp_resource_node);
    rsrc_data = (((*(rsrc_node)).res_priv) as *mut cam_sfe_bus_wr_out_data);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(rsrc_data)).num_wm))) { break '__kf_loop_1; }
            wm_res = (((((*(rsrc_data)).wm_res).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node);
            wm_data = (((*(wm_res)).res_priv) as *mut cam_sfe_bus_wr_wm_resource_data);
            wm_idx = (((*(wm_data)).index) as i32);
            if ((((wm_idx) < ((0 as i32)))) || (((((wm_idx) as u32)) >= ((*(bus_priv)).num_client)))) {
                { cam_print_log((3 as i32), (30 as i32), (2 as i32), ((b"cam_sfe_bus_wr_print_dimensions\0".as_ptr()) as *const u8), (1967 as i32), ((b"Unsupported SFE out %d\0".as_ptr()) as *const u8), sfe_out_res_id);
 };
                continue '__kf_loop_1;
            }
            __cam_sfe_bus_wr_print_wm_info(wm_data);
        }
    }
    return (0 as i32);
}

// source line 1976
unsafe extern "C" fn cam_sfe_bus_mini_dump(mut bus_priv: *mut cam_sfe_bus_wr_priv, mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut rsrc_node: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rsrc_data: *mut cam_sfe_bus_wr_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_out_data);
    let mut wm: *mut cam_sfe_bus_wr_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_wm_resource_data);
    let mut md: *mut cam_sfe_bus_mini_dump_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_mini_dump_data);
    let mut md_wm: *mut cam_sfe_bus_wm_mini_dump = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wm_mini_dump);
    let mut md_args: *mut cam_hw_mini_dump_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_mini_dump_args);
    let mut hw_info: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut bytes_written: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut k: u32 = 0 as u32;
    '__lbl_end: {
        rsrc_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
        rsrc_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_out_data);
        wm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_wm_resource_data);
        hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
        bytes_written = (0 as u32);
        k = (0 as u32);
        if (((!(!(bus_priv).is_null()))) || ((!(!(cmd_args).is_null())))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_bus_mini_dump\0".as_ptr()) as *const u8), (1991 as i32), ((b"Invalid bus private data\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        hw_info = (((*(((*(bus_priv)).common_data).hw_intf)).hw_priv) as *mut cam_hw_info);
        md_args = ((cmd_args) as *mut cam_hw_mini_dump_args);
        if (((24u64)) > ((*(md_args)).len)) {
            (*(md_args)).bytes_written = (0 as u64);
            return (0 as i32);
        }
        md = (((*(md_args)).start_addr) as *mut cam_sfe_bus_mini_dump_data);
        (*(md)).clk_rate = cam_soc_util_get_applied_src_clk((((&raw mut (*(hw_info)).soc_info)) as *mut cam_hw_soc_info), ((1 as i32)) != 0);
        (*(md)).hw_idx = (((*(((*(bus_priv)).common_data).hw_intf)).hw_idx) as u8);
        (*(md)).hw_state = (((*(hw_info)).hw_state) as u8);
        { let __old = bytes_written; let __nv = __old.wrapping_add((((24u64)) as u32)); bytes_written = __nv; __nv };
        (*(md)).wm = ((((((*(md_args)).start_addr) as *mut u8)).wrapping_offset((bytes_written) as isize)) as *mut cam_sfe_bus_wm_mini_dump);
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(bus_priv)).num_out))) { break '__kf_loop_1; }
                rsrc_node = (((((*(bus_priv)).sfe_out).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node);
                rsrc_data = (((*(rsrc_node)).res_priv) as *mut cam_sfe_bus_wr_out_data);
                if (!(!(rsrc_data).is_null())) {
                    continue '__kf_loop_1;
                }
                {
                    j = (0 as u32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < ((*(rsrc_data)).num_wm))) { break '__kf_loop_2; }
                        if ((((((bytes_written) as u64)).wrapping_add((56u64)))) > ((*(md_args)).len)) {
                            break '__lbl_end;
                        }
                        md_wm = (((((*(md)).wm).wrapping_offset((k) as isize))) as *mut cam_sfe_bus_wm_mini_dump);
                        wm = ((((*((*(rsrc_data)).wm_res).wrapping_offset((j) as isize))).res_priv) as *mut cam_sfe_bus_wr_wm_resource_data);
                        (*(md_wm)).width = (*(wm)).width;
                        (*(md_wm)).index = (*(wm)).index;
                        (*(md_wm)).height = (*(wm)).height;
                        (*(md_wm)).stride = (*(wm)).stride;
                        (*(md_wm)).en_cfg = (*(wm)).en_cfg;
                        (*(md_wm)).h_init = (*(wm)).h_init;
                        (*(md_wm)).format = (*(wm)).format;
                        (*(md_wm)).acquired_width = (*(wm)).acquired_width;
                        (*(md_wm)).acquired_height = (*(wm)).acquired_height;
                        (*(md_wm)).state = (*(rsrc_node)).res_state;
                        scnprintf((((&raw mut (*(md_wm)).name)) as *mut u8), (((16 as i32)) as u64), ((b"%s\0".as_ptr()) as *const u8), (((&raw mut ((*((*(rsrc_data)).wm_res).wrapping_offset((j) as isize))).res_name)) as *mut u8));
                        { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old };
                        { let __old = bytes_written; let __nv = __old.wrapping_add((((56u64)) as u32)); bytes_written = __nv; __nv };
                    }
                }
            }
        }
    } // label: end
    (*(md)).num_client = k;
    (*(md_args)).bytes_written = ((bytes_written) as u64);
    return (0 as i32);
    0 as i32
}

// source line 2045
unsafe extern "C" fn cam_sfe_bus_wr_user_dump_info(mut dump_struct: *mut core::ffi::c_void, mut addr_ptr: *mut u8) -> *mut core::ffi::c_void {
    let mut wm: *mut cam_sfe_bus_wr_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_wm_resource_data);
    let mut addr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut addr_status0: u32 = 0 as u32;
    let mut addr_status1: u32 = 0 as u32;
    let mut addr_status2: u32 = 0 as u32;
    let mut addr_status3: u32 = 0 as u32;
    wm = ((dump_struct) as *mut cam_sfe_bus_wr_wm_resource_data);
    addr_status0 = cam_io_r_mb(((((*((*(wm)).common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(wm)).hw_regs)).addr_status_0) as isize) as *mut core::ffi::c_void));
    addr_status1 = cam_io_r_mb(((((*((*(wm)).common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(wm)).hw_regs)).addr_status_1) as isize) as *mut core::ffi::c_void));
    addr_status2 = cam_io_r_mb(((((*((*(wm)).common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(wm)).hw_regs)).addr_status_2) as isize) as *mut core::ffi::c_void));
    addr_status3 = cam_io_r_mb(((((*((*(wm)).common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(wm)).hw_regs)).addr_status_3) as isize) as *mut core::ffi::c_void));
    addr = ((addr_ptr) as *mut u32);
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (*((*((*(wm)).common_data)).hw_intf)).hw_idx;
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (*(wm)).index;
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = addr_status0;
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = addr_status1;
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = addr_status2;
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = addr_status3;
    return ((addr) as *mut core::ffi::c_void);
}

// source line 2078
unsafe extern "C" fn cam_sfe_bus_wr_user_dump(mut bus_priv: *mut cam_sfe_bus_wr_priv, mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut rsrc_node: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rsrc_data: *mut cam_sfe_bus_wr_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_out_data);
    let mut wm: *mut cam_sfe_bus_wr_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_wm_resource_data);
    let mut hw_info: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut dump_args: *mut cam_isp_hw_dump_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_dump_args);
    let mut i: u32 = 0 as u32;
    let mut j: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    let mut sfe_out_type: i32 = 0 as i32;
    if (((!(!(bus_priv).is_null()))) || ((!(!(cmd_args).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_bus_wr_user_dump\0".as_ptr()) as *const u8), (2093 as i32), ((b"Invalid bus private data\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    hw_info = (((*(((*(bus_priv)).common_data).hw_intf)).hw_priv) as *mut cam_hw_info);
    dump_args = ((cmd_args) as *mut cam_isp_hw_dump_args);
    if (((*(hw_info)).hw_state) == ((0 as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_sfe_bus_wr_user_dump\0".as_ptr()) as *const u8), (2102 as i32), ((b"SFE BUS powered down, continuing\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_common_user_dump_helper(((dump_args) as *mut core::ffi::c_void), Some(cam_common_user_dump_clock), ((hw_info) as *mut core::ffi::c_void), (8u64), ((b"CLK_RATE_PRINT:\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_bus_wr_user_dump\0".as_ptr()) as *const u8), (2110 as i32), ((b"SFE BUS WR: Clock dump failed, rc:%d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(bus_priv)).num_out))) { break '__kf_loop_1; }
            sfe_out_type = cam_sfe_bus_wr_get_out_type(bus_priv, ((i) as i32));
            if ((((sfe_out_type) < ((0 as i32)))) || (((sfe_out_type) >= ((18 as i32))))) {
                { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_user_dump\0".as_ptr()) as *const u8), (2119 as i32), ((b"Invalid sfe out type:%d\0".as_ptr()) as *const u8), sfe_out_type);
 };
                return ((22 as i32)).wrapping_neg();
            }
            rsrc_node = (((((*(bus_priv)).sfe_out).wrapping_offset((sfe_out_type) as isize))) as *mut cam_isp_resource_node);
            if (((*(rsrc_node)).res_state) < ((((2 as i32)) as u32))) {
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_sfe_bus_wr_user_dump\0".as_ptr()) as *const u8), (2127 as i32), ((b"SFE BUS WR: path inactive res ID: %d, continuing\0".as_ptr()) as *const u8), (*(rsrc_node)).res_id);
 };
}
 };
                continue '__kf_loop_1;
            }
            rsrc_data = (((*(rsrc_node)).res_priv) as *mut cam_sfe_bus_wr_out_data);
            if (!(!(rsrc_data).is_null())) {
                continue '__kf_loop_1;
            }
            {
                j = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((*(rsrc_data)).num_wm))) { break '__kf_loop_2; }
                    wm = ((((*((*(rsrc_data)).wm_res).wrapping_offset((j) as isize))).res_priv) as *mut cam_sfe_bus_wr_wm_resource_data);
                    if (!(!(wm).is_null())) {
                        continue '__kf_loop_2;
                    }
                    rc = cam_common_user_dump_helper(((dump_args) as *mut core::ffi::c_void), Some(cam_sfe_bus_wr_user_dump_info), ((wm) as *mut core::ffi::c_void), (4u64), ((b"SFE_BUS_CLIENT.%s.%d:\0".as_ptr()) as *const u8), (((&raw mut ((*((*(rsrc_data)).wm_res).wrapping_offset((j) as isize))).res_name)) as *mut u8), (*((*(rsrc_data)).common_data)).core_index);
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_bus_wr_user_dump\0".as_ptr()) as *const u8), (2146 as i32), ((b"SFE BUS WR: Info dump failed, rc:%d\0".as_ptr()) as *const u8), rc);
 };
                        return rc;
                    }
                }
            }
        }
    }
    return (0 as i32);
}

// source line 2154
unsafe extern "C" fn cam_sfe_bus_wr_handle_bus_irq(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut bus_priv: *mut cam_sfe_bus_wr_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_priv);
    let mut rc: i32 = (0 as i32);
    bus_priv = (((*(th_payload)).handler_priv) as *mut cam_sfe_bus_wr_priv);
    rc = ((cam_irq_controller_handle_irq(((evt_id) as i32), ((*(bus_priv)).common_data).bus_irq_controller, (0 as i32))) as i32);
    return (if ((rc) == ((1 as i32))) { (0 as i32) } else { ((22 as i32)).wrapping_neg() });
}

// source line 2166
unsafe extern "C" fn cam_sfe_bus_wr_handle_err_irq_top_half(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut rc: i32 = (0 as i32);
    let mut bus_priv: *mut cam_sfe_bus_wr_priv = (((*(th_payload)).handler_priv) as *mut cam_sfe_bus_wr_priv);
    let mut evt_payload: *mut cam_sfe_bus_wr_irq_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_irq_evt_payload);
    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_sfe_bus_wr_handle_err_irq_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_sfe_bus_wr_handle_err_irq_top_half\0".as_ptr()) as *const u8), (2176 as i32), ((b"SFE:%d BUS Err IRQ\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index);
 };
 };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(th_payload)).num_registers))) { break '__kf_loop_1; }
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_sfe_bus_wr_handle_err_irq_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_sfe_bus_wr_handle_err_irq_top_half\0".as_ptr()) as *const u8), (2181 as i32), ((b"SFE:%d BUS IRQ status_%d: 0x%X\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, i, (*((*(th_payload)).evt_status_arr).wrapping_offset((i) as isize)));
 };
 };
        }
    }
    cam_irq_controller_disable_irq(((*(bus_priv)).common_data).bus_irq_controller, (((*(bus_priv)).error_irq_handle) as u32));
    rc = cam_sfe_bus_wr_get_evt_payload((((&raw mut (*(bus_priv)).common_data)) as *mut cam_sfe_bus_wr_common_data), (((&raw mut (evt_payload))) as *mut *mut cam_sfe_bus_wr_irq_evt_payload));
    if (rc) != 0 {
        return rc;
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(th_payload)).num_registers))) { break '__kf_loop_2; }
            (*((((&raw mut (*(evt_payload)).irq_reg_val)) as *mut u32)).wrapping_offset((i) as isize)) = (*((*(th_payload)).evt_status_arr).wrapping_offset((i) as isize));
        }
    }
    (*(evt_payload)).core_index = ((*(bus_priv)).common_data).core_index;
    (*(evt_payload)).ccif_violation_status = cam_io_r_mb((((((*(bus_priv)).common_data).mem_base) as *mut u8).wrapping_offset(((*(((*(bus_priv)).common_data).common_reg)).ccif_violation_status) as isize) as *mut core::ffi::c_void));
    (*(evt_payload)).image_size_violation_status = cam_io_r_mb((((((*(bus_priv)).common_data).mem_base) as *mut u8).wrapping_offset(((*(((*(bus_priv)).common_data).common_reg)).image_size_violation_status) as isize) as *mut core::ffi::c_void));
    cam_isp_hw_get_timestamp((((&raw mut (*(evt_payload)).ts)) as *mut cam_isp_timestamp));
    (*(th_payload)).evt_payload_priv = ((evt_payload) as *mut core::ffi::c_void);
    return rc;
}

// source line 2211
unsafe extern "C" fn cam_sfe_bus_wr_get_err_port_info(mut bus_priv: *mut cam_sfe_bus_wr_priv, mut err_status: u32, mut rsrc_data_priv: *mut *mut core::ffi::c_void, mut out_port: *mut u64) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut wm_idx: i32 = 0 as i32;
    let mut sfe_out_type: i32 = 0 as i32;
    let mut sfe_out: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rsrc_data: *mut cam_sfe_bus_wr_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_out_data);
    let mut wm_data: *mut cam_sfe_bus_wr_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_wm_resource_data);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(bus_priv)).num_out))) { break '__kf_loop_1; }
            sfe_out_type = cam_sfe_bus_wr_get_out_type(bus_priv, i);
            if ((((sfe_out_type) < ((0 as i32)))) || (((sfe_out_type) >= ((18 as i32))))) {
                { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_get_err_port_info\0".as_ptr()) as *const u8), (2224 as i32), ((b"Invalid sfe out type:%d\0".as_ptr()) as *const u8), sfe_out_type);
 };
                return ((22 as i32)).wrapping_neg();
            }
            sfe_out = (((((*(bus_priv)).sfe_out).wrapping_offset((sfe_out_type) as isize))) as *mut cam_isp_resource_node);
            if (((!(!(sfe_out).is_null()))) || ((!(!((*(sfe_out)).res_priv).is_null())))) {
                continue '__kf_loop_1;
            }
            if (((*(sfe_out)).res_state) != ((((4 as i32)) as u32))) {
                continue '__kf_loop_1;
            }
            rsrc_data = (((*(sfe_out)).res_priv) as *mut cam_sfe_bus_wr_out_data);
            (*(rsrc_data_priv)) = (*(rsrc_data)).r#priv;
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < ((*(rsrc_data)).num_wm))) { break '__kf_loop_2; }
                    wm_data = ((((*((*(rsrc_data)).wm_res).wrapping_offset((j) as isize))).res_priv) as *mut cam_sfe_bus_wr_wm_resource_data);
                    if (!(!(wm_data).is_null())) {
                        continue '__kf_loop_2;
                    }
                    wm_idx = (((*(wm_data)).index) as i32);
                    if ((((wm_idx) < ((0 as i32)))) || (((((wm_idx) as u32)) >= ((*(bus_priv)).num_client)))) {
                        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_get_err_port_info\0".as_ptr()) as *const u8), (2247 as i32), ((b"Unsupported SFE out %d\0".as_ptr()) as *const u8), wm_idx);
 };
                        return ((22 as i32)).wrapping_neg();
                    }
                    if (((((err_status) as u64)) & ((((1 as u64)) << ((wm_idx) as u32))))) != 0 {
                        { let __lp = (out_port) as *mut u64; let __old = *__lp; let __nv = (__old | ((((1 as u64)) << (((((*(sfe_out)).res_id) & ((((255 as i32)) as u32)))) as u32)))); *__lp = __nv; __nv };
                        __cam_sfe_bus_wr_print_wm_info(wm_data);
                    }
                }
            }
        }
    }
    return (0 as i32);
}

// source line 2260
unsafe extern "C" fn cam_sfe_bus_wr_handle_err_irq_bottom_half(mut handler_priv: *mut core::ffi::c_void, mut evt_payload_priv: *mut core::ffi::c_void) -> i32 {
    let mut idx: i32 = ((1 as i32)).wrapping_neg();
    let mut rc: i32 = (0 as i32);
    let mut status: u32 = (0 as u32);
    let mut constraint_errors_status: u32 = (0 as u32);
    let mut violation_status: u32 = (0 as u32);
    let mut out_port_mask: u64 = (0 as u64);
    let mut skip_err_notify: bool = ((0 as i32)) != 0;
    let mut bus_priv: *mut cam_sfe_bus_wr_priv = ((handler_priv) as *mut cam_sfe_bus_wr_priv);
    let mut common_data: *mut cam_sfe_bus_wr_common_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_common_data);
    let mut evt_info: cam_isp_hw_event_info = core::mem::zeroed::<cam_isp_hw_event_info>();
    let mut evt_payload: *mut cam_sfe_bus_wr_irq_evt_payload = ((evt_payload_priv) as *mut cam_sfe_bus_wr_irq_evt_payload);
    let mut rsrc_data_priv: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (((!(!(handler_priv).is_null()))) || ((!(!(evt_payload_priv).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    common_data = (((&raw mut (*(bus_priv)).common_data)) as *mut cam_sfe_bus_wr_common_data);
    status = (*((((&raw mut (*(evt_payload)).irq_reg_val)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    if (((((status) as u64)) & ((1073741824 as u64)))) != 0 {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_handle_err_irq_bottom_half\0".as_ptr()) as *const u8), (2287 as i32), ((b"SFE[%u] CCIF protocol violation occurred at [%llu: %09llu]\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, (((*(evt_payload)).ts).mono_time).tv_sec, (((*(evt_payload)).ts).mono_time).tv_nsec);
 };
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_handle_err_irq_bottom_half\0".as_ptr()) as *const u8), (2288 as i32), ((b"Violation status: 0x%x\0".as_ptr()) as *const u8), (*(evt_payload)).ccif_violation_status);
 };
    }
    if (((((status) as u64)) & ((2147483648 as u64)))) != 0 {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_handle_err_irq_bottom_half\0".as_ptr()) as *const u8), (2296 as i32), ((b"SFE[%d] IMAGE_SIZE_VIOLATION occurred at [%llu: %09llu]\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, (((*(evt_payload)).ts).mono_time).tv_sec, (((*(evt_payload)).ts).mono_time).tv_nsec);
 };
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_handle_err_irq_bottom_half\0".as_ptr()) as *const u8), (2298 as i32), ((b"Sensor: Programmed image size is not same as actual image size from input\0".as_ptr()) as *const u8));
 };
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_handle_err_irq_bottom_half\0".as_ptr()) as *const u8), (2299 as i32), ((b"Debug: Check SW programming/sensor config\0".as_ptr()) as *const u8));
 };
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_handle_err_irq_bottom_half\0".as_ptr()) as *const u8), (2301 as i32), ((b"Violation status: 0x%x\0".as_ptr()) as *const u8), (*(evt_payload)).image_size_violation_status);
 };
    }
    if (((((status) as u64)) & ((268435456 as u64)))) != 0 {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_handle_err_irq_bottom_half\0".as_ptr()) as *const u8), (2309 as i32), ((b"SFE[%u] CONSTRAINT_VIOLATION occurred at [%llu: %09llu]\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, (((*(evt_payload)).ts).mono_time).tv_sec, (((*(evt_payload)).ts).mono_time).tv_nsec);
 };
        cam_sfe_bus_wr_get_constraint_errors((((&raw mut (skip_err_notify))) as *mut bool), bus_priv, (((&raw mut (constraint_errors_status))) as *mut u32));
    }
    violation_status = (((((*(evt_payload)).ccif_violation_status) | ((*(evt_payload)).image_size_violation_status))) | (constraint_errors_status));
    rc = cam_sfe_bus_wr_get_err_port_info(bus_priv, violation_status, (((&raw mut (rsrc_data_priv))) as *mut *mut core::ffi::c_void), (((&raw mut (out_port_mask))) as *mut u64));
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_handle_err_irq_bottom_half\0".as_ptr()) as *const u8), (2321 as i32), ((b"Failed to get err port info, violation_status = %d\0".as_ptr()) as *const u8), violation_status);
 };
    }
    cam_sfe_bus_wr_put_evt_payload(common_data, (((&raw mut (evt_payload))) as *mut *mut cam_sfe_bus_wr_irq_evt_payload));
    if (!(skip_err_notify)) {
        let mut err_evt_info: cam_isp_hw_error_event_info = core::mem::zeroed::<cam_isp_hw_error_event_info>();
        (evt_info).hw_idx = (*(common_data)).core_index;
        (evt_info).hw_type = (((7 as i32)) as u32);
        (evt_info).res_type = (((12 as i32)) as u32);
        (err_evt_info).err_type = (((3 as i32)) as u32);
        (evt_info).event_data = (((((&raw mut (err_evt_info))) as *mut cam_isp_hw_error_event_info)) as *mut core::ffi::c_void);
        if (!(!(rsrc_data_priv).is_null())) {
            { cam_print_log((3 as i32), (30 as i32), (2 as i32), ((b"cam_sfe_bus_wr_handle_err_irq_bottom_half\0".as_ptr()) as *const u8), (2337 as i32), ((b"SFE:[%d] out error notification failed, cb data is NULL\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index);
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (!(((*(common_data)).event_cb).is_some())) {
            return (0 as i32);
        }
        if (!((out_port_mask) != 0)) {
            (evt_info).res_id = (((18 as i32)) as u32);
            (((*(common_data)).event_cb).unwrap_unchecked())(rsrc_data_priv, (0 as u32), (((((&raw mut (evt_info))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void));
            return (0 as i32);
        }
        '__kf_loop_1: while (out_port_mask) != 0 {
            { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
            if (!((((out_port_mask) & ((((1 as i32)) as u64)))) != 0)) {
                { let __old = out_port_mask; let __nv = (__old >> (((1 as i32)) as u32)); out_port_mask = __nv; __nv };
                continue '__kf_loop_1;
            }
            (evt_info).res_id = (((((24576 as i32)).wrapping_add(idx))) as u32);
            (((*(common_data)).event_cb).unwrap_unchecked())(rsrc_data_priv, (0 as u32), (((((&raw mut (evt_info))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void));
            { let __old = out_port_mask; let __nv = (__old >> (((1 as i32)) as u32)); out_port_mask = __nv; __nv };
        }
    }
    return (0 as i32);
}

// source line 2368
unsafe extern "C" fn cam_sfe_bus_subscribe_error_irq(mut bus_priv: *mut cam_sfe_bus_wr_priv) -> i32 {
    let mut common_data: *mut cam_sfe_bus_wr_common_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_common_data);
    let mut top_irq_reg_mask: [u32; 1] = { let mut __init: [u32; 1] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut bus_wr_error_irq_mask: [u32; 1] = { let mut __init: [u32; 1] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    (*((((&raw mut (top_irq_reg_mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((1 as i32)) << (((*(bus_priv)).top_irq_shift) as u32))) as u32);
    common_data = (((&raw mut (*(bus_priv)).common_data)) as *mut cam_sfe_bus_wr_common_data);
    (*(bus_priv)).bus_irq_handle = cam_irq_controller_subscribe_irq((*(common_data)).sfe_irq_controller, (0 as u32), (((&raw mut (top_irq_reg_mask))) as *mut u32), ((bus_priv) as *mut core::ffi::c_void), Some(cam_sfe_bus_wr_handle_bus_irq), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>::None), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_bh_api), (0 as u32));
    if (((*(bus_priv)).bus_irq_handle) < ((1 as i32))) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_subscribe_error_irq\0".as_ptr()) as *const u8), (2392 as i32), ((b"Failed to subscribe BUS TOP IRQ\0".as_ptr()) as *const u8));
 };
        (*(bus_priv)).bus_irq_handle = (0 as i32);
        return ((14 as i32)).wrapping_neg();
    }
    cam_irq_controller_register_dependent((*(common_data)).sfe_irq_controller, (*(common_data)).bus_irq_controller, (((&raw mut (top_irq_reg_mask))) as *mut u32));
    if (((*(bus_priv)).tasklet_info) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
        (*((((&raw mut (bus_wr_error_irq_mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*(common_data)).irq_err_mask;
        (*(bus_priv)).error_irq_handle = cam_irq_controller_subscribe_irq((*(common_data)).bus_irq_controller, (0 as u32), (((&raw mut (bus_wr_error_irq_mask))) as *mut u32), ((bus_priv) as *mut core::ffi::c_void), Some(cam_sfe_bus_wr_handle_err_irq_top_half), Some(cam_sfe_bus_wr_handle_err_irq_bottom_half), (*(bus_priv)).tasklet_info, (((&raw mut (tasklet_bh_api))) as *mut cam_irq_bh_api), (0 as u32));
        if (((*(bus_priv)).error_irq_handle) < ((1 as i32))) {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_subscribe_error_irq\0".as_ptr()) as *const u8), (2415 as i32), ((b"Failed to subscribe BUS Error IRQ\0".as_ptr()) as *const u8));
 };
            (*(bus_priv)).error_irq_handle = (0 as i32);
            return ((14 as i32)).wrapping_neg();
        }
    }
    (*(common_data)).err_irq_subscribe = ((1 as i32)) != 0;
    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_subscribe_error_irq\0".as_ptr()) as *const u8), (2422 as i32), ((b"BUS WR error irq subscribed\0".as_ptr()) as *const u8));
 };
}
 };
    return (0 as i32);
}

// source line 2426
unsafe extern "C" fn cam_sfe_bus_wr_update_wm(mut r#priv: *mut core::ffi::c_void, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut bus_priv: *mut cam_sfe_bus_wr_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_priv);
    let mut update_buf: *mut cam_isp_hw_get_cmd_update = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_get_cmd_update);
    let mut io_cfg: *mut cam_buf_io_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg);
    let mut sfe_out_data: *mut cam_sfe_bus_wr_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_out_data);
    let mut cdm_util_ops: *mut cam_cdm_utils_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_utils_ops);
    let mut wm_data: *mut cam_sfe_bus_wr_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_wm_resource_data);
    let mut cache_dbg_cfg: *mut cam_sfe_bus_cache_dbg_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_cache_dbg_cfg);
    let mut reg_val_pair: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut img_addr: u32 = 0 as u32;
    let mut img_offset: u32 = 0 as u32;
    let mut num_regval_pairs: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut size: u32 = 0 as u32;
    let mut frame_inc: u32 = 0 as u32;
    let mut val: u32 = 0 as u32;
    let mut stride: u32 = 0 as u32;
    let mut slice_h: u32 = 0 as u32;
    let mut iova: u64 = 0 as u64;
    let mut curr_cache_cfg: u32 = 0 as u32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                io_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg);
                sfe_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_out_data);
                wm_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_wm_resource_data);
                cache_dbg_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_cache_dbg_cfg);
                img_addr = (0 as u32);
                img_offset = (0 as u32);
                num_regval_pairs = (0 as u32);
                size = (0 as u32);
                frame_inc = (0 as u32);
                stride = (0 as u32);
                slice_h = (0 as u32);
                curr_cache_cfg = (0 as u32);
                bus_priv = ((r#priv) as *mut cam_sfe_bus_wr_priv);
                update_buf = ((cmd_args) as *mut cam_isp_hw_get_cmd_update);
                cache_dbg_cfg = (((&raw mut ((*(bus_priv)).common_data).cache_dbg_cfg)) as *mut cam_sfe_bus_cache_dbg_cfg);
                sfe_out_data = (((*((*(update_buf)).res)).res_priv) as *mut cam_sfe_bus_wr_out_data);
                if (((!(!(sfe_out_data).is_null()))) || ((!(!((*(sfe_out_data)).cdm_util_ops).is_null())))) {
                    { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_update_wm\0".as_ptr()) as *const u8), (2452 as i32), ((b"Invalid data\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                cdm_util_ops = (*(sfe_out_data)).cdm_util_ops;
                if (((*(cam_isp_hw_get_cmd_update::__fld_get_wm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).num_buf) != ((*(sfe_out_data)).num_wm)) {
                    { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_update_wm\0".as_ptr()) as *const u8), (2460 as i32), ((b"Failed! Invalid number buffers:%d required:%d\0".as_ptr()) as *const u8), (*(cam_isp_hw_get_cmd_update::__fld_get_wm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).num_buf, (*(sfe_out_data)).num_wm);
 };
                    return ((22 as i32)).wrapping_neg();
                }
                reg_val_pair = (((((((&raw mut (*((*(sfe_out_data)).common_data)).io_buf_update)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
                if (*(update_buf)).use_scratch_cfg {
                    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_wr_update_wm\0".as_ptr()) as *const u8), (2466 as i32), ((b"Using scratch buf config\0".as_ptr()) as *const u8));
 };
}
 };
                } else {
                    io_cfg = (*(cam_isp_hw_get_cmd_update::__fld_get_wm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).io_cfg;
                }
                { { let __v: u32 = (0 as u32); i = __v; __v }; { let __v: u32 = (0 as u32); j = __v; __v } };
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_0
            1 => {
                if (!(((i) < ((*(sfe_out_data)).num_wm)))) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                if ((((j) as u64)) >= ((112 as u64))) {
                    { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_update_wm\0".as_ptr()) as *const u8), (2474 as i32), ((b"reg_val_pair %d exceeds the array limit %zu\0".as_ptr()) as *const u8), j, (168 as u64));
 };
                    return ((12 as i32)).wrapping_neg();
                }
                wm_data = ((((*((*(sfe_out_data)).wm_res).wrapping_offset((i) as isize))).res_priv) as *mut cam_sfe_bus_wr_wm_resource_data);
                {
                    if core::hint::unlikely(((((j) as u64)) >= ((167 as u64)))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_bus_wr_update_wm\0".as_ptr()) as *const u8), (2483 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (168 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                    } else {
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(wm_data)).hw_regs)).cfg;
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*(wm_data)).en_cfg;
                    }
                }
                { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_wr_update_wm\0".as_ptr()) as *const u8), (2486 as i32), ((b"WM:%d %s en_cfg 0x%X\0".as_ptr()) as *const u8), (*(wm_data)).index, (((&raw mut ((*((*(sfe_out_data)).wm_res).wrapping_offset((i) as isize))).res_name)) as *mut u8), (*(reg_val_pair).wrapping_offset((((j).wrapping_sub((((1 as i32)) as u32)))) as isize)));
 };
}
 };
                {
                    if core::hint::unlikely(((((j) as u64)) >= ((167 as u64)))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_bus_wr_update_wm\0".as_ptr()) as *const u8), (2489 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (168 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                    } else {
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(wm_data)).hw_regs)).packer_cfg;
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*(wm_data)).pack_fmt;
                    }
                }
                { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_wr_update_wm\0".as_ptr()) as *const u8), (2492 as i32), ((b"WM:%d %s packer_fmt 0x%X\0".as_ptr()) as *const u8), (*(wm_data)).index, (((&raw mut ((*((*(sfe_out_data)).wm_res).wrapping_offset((i) as isize))).res_name)) as *mut u8), (*(reg_val_pair).wrapping_offset((((j).wrapping_sub((((1 as i32)) as u32)))) as isize)));
 };
}
 };
                curr_cache_cfg = (*(wm_data)).cache_cfg;
                (*(wm_data)).cache_cfg = ((*(bus_priv)).common_data).sys_cache_default_cfg;
                if (*(wm_data)).enable_caching {
                    if ((((((*(cache_dbg_cfg)).disable_for_scratch) as i32)) != 0) && (((((*(update_buf)).use_scratch_cfg) as i32)) != 0)) {
                        __kforge_lbl = 2; continue '__kforge_sm;
                    }
                    if ((((((*(cache_dbg_cfg)).disable_for_buf) as i32)) != 0) && ((!((*(update_buf)).use_scratch_cfg)))) {
                        __kforge_lbl = 2; continue '__kforge_sm;
                    }
                    (*(wm_data)).cache_cfg = (((((*(wm_data)).current_scid) << (((8 as i32)) as u32))) as u32);
                    { let __lp = ((&raw mut (*(wm_data)).cache_cfg)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((48 as i32)) as u32))); *__lp = __nv; __nv };
                    if ((((((*(update_buf)).use_scratch_cfg) as i32)) != 0) && (((((*(cache_dbg_cfg)).scratch_dbg_cfg) as i32)) != 0)) {
                        { let __lp = ((&raw mut (*(wm_data)).cache_cfg)) as *mut u32; let __old = *__lp; let __nv = (__old | ((*(cache_dbg_cfg)).scratch_alloc)); *__lp = __nv; __nv };
                    } else {
                        if (((!((*(update_buf)).use_scratch_cfg))) && (((((*(cache_dbg_cfg)).buf_dbg_cfg) as i32)) != 0)) {
                            { let __lp = ((&raw mut (*(wm_data)).cache_cfg)) as *mut u32; let __old = *__lp; let __nv = (__old | ((*(cache_dbg_cfg)).buf_alloc)); *__lp = __nv; __nv };
                        } else {
                            { let __lp = ((&raw mut (*(wm_data)).cache_cfg)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
                        }
                    }
                    if ((((((*(cache_dbg_cfg)).print_cache_cfg) as i32)) != 0) && (((curr_cache_cfg) != ((*(wm_data)).cache_cfg)))) {
                        { cam_print_log((3 as i32), (30 as i32), (3 as i32), ((b"cam_sfe_bus_wr_update_wm\0".as_ptr()) as *const u8), (2521 as i32), ((b"SFE:%d WM:%d current_scid:%d cache_cfg:0x%x\0".as_ptr()) as *const u8), (*((*(wm_data)).common_data)).core_index, (*(wm_data)).index, (*(wm_data)).current_scid, (*(wm_data)).cache_cfg);
 };
                    }
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: skip_cache_cfg
            2 => {
                {
                    if core::hint::unlikely(((((j) as u64)) >= ((167 as u64)))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_bus_wr_update_wm\0".as_ptr()) as *const u8), (2530 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (168 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                    } else {
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(wm_data)).hw_regs)).system_cache_cfg;
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*(wm_data)).cache_cfg;
                    }
                }
                { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_wr_update_wm\0".as_ptr()) as *const u8), (2532 as i32), ((b"WM:%d cache_cfg:0x%x\0".as_ptr()) as *const u8), (*(wm_data)).index, (*(reg_val_pair).wrapping_offset((((j).wrapping_sub((((1 as i32)) as u32)))) as isize)));
 };
}
 };
                val = (((((*(wm_data)).height) << (((16 as i32)) as u32))) | ((*(wm_data)).width));
                {
                    if core::hint::unlikely(((((j) as u64)) >= ((167 as u64)))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_bus_wr_update_wm\0".as_ptr()) as *const u8), (2537 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (168 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                    } else {
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(wm_data)).hw_regs)).image_cfg_0;
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = val;
                    }
                }
                { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_wr_update_wm\0".as_ptr()) as *const u8), (2539 as i32), ((b"WM:%d image height and width 0x%X\0".as_ptr()) as *const u8), (*(wm_data)).index, (*(reg_val_pair).wrapping_offset((((j).wrapping_sub((((1 as i32)) as u32)))) as isize)));
 };
}
 };
                if (*(update_buf)).use_scratch_cfg {
                    stride = (*(cam_isp_hw_get_cmd_update::__fld_get_wm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).stride;
                    slice_h = (*(cam_isp_hw_get_cmd_update::__fld_get_wm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).slice_height;
                } else {
                    stride = ((*((((&raw mut (*(io_cfg)).planes)) as *mut cam_plane_cfg)).wrapping_offset((i) as isize))).plane_stride;
                    slice_h = ((*((((&raw mut (*(io_cfg)).planes)) as *mut cam_plane_cfg)).wrapping_offset((i) as isize))).slice_height;
                }
                val = stride;
                { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_wr_update_wm\0".as_ptr()) as *const u8), (2551 as i32), ((b"before stride %d\0".as_ptr()) as *const u8), val);
 };
}
 };
                val = (({ let __a: u32 = ((((val).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32)));
                if ((val) != (stride)) {
                    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_wr_update_wm\0".as_ptr()) as *const u8), (2555 as i32), ((b"Warning stride %u expected %u\0".as_ptr()) as *const u8), stride, val);
 };
}
 };
                }
                if (((((*(wm_data)).stride) != (val))) || ((!((*(wm_data)).init_cfg_done)))) {
                    {
                        if core::hint::unlikely(((((j) as u64)) >= ((167 as u64)))) {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_bus_wr_update_wm\0".as_ptr()) as *const u8), (2561 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (168 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                        } else {
                            (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(wm_data)).hw_regs)).image_cfg_2;
                            (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = stride;
                        }
                    }
                    (*(wm_data)).stride = val;
                    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_wr_update_wm\0".as_ptr()) as *const u8), (2564 as i32), ((b"WM:%d image stride 0x%X\0".as_ptr()) as *const u8), (*(wm_data)).index, (*(reg_val_pair).wrapping_offset((((j).wrapping_sub((((1 as i32)) as u32)))) as isize)));
 };
}
 };
                }
                frame_inc = ((stride).wrapping_mul(slice_h));
                if (!(((((*(wm_data)).en_cfg) & ((((196608 as i32)) as u32)))) != 0)) {
                    {
                        if core::hint::unlikely(((((j) as u64)) >= ((167 as u64)))) {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_bus_wr_update_wm\0".as_ptr()) as *const u8), (2572 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (168 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                        } else {
                            (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(wm_data)).hw_regs)).image_cfg_1;
                            (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*(wm_data)).h_init;
                        }
                    }
                    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_wr_update_wm\0".as_ptr()) as *const u8), (2574 as i32), ((b"WM:%d h_init 0x%X\0".as_ptr()) as *const u8), (*(wm_data)).index, (*(reg_val_pair).wrapping_offset((((j).wrapping_sub((((1 as i32)) as u32)))) as isize)));
 };
}
 };
                }
                iova = (((*((*(cam_isp_hw_get_cmd_update::__fld_get_wm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).image_buf).wrapping_offset((i) as isize))).wrapping_add((((*(wm_data)).offset) as u64)));
                (*((((&raw mut (*(cam_isp_hw_get_cmd_update::__fld_get_wm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).image_buf_offset)) as *mut u32)).wrapping_offset((i) as isize)) = (*(wm_data)).offset;
                if cam_smmu_is_expanded_memory() {
                    img_offset = ((((iova) & ((((255 as i32)) as u64)))) as u32);
                    img_addr = ((((iova) >> (((8 as i32)) as u32))) as u32);
                    frame_inc = ((frame_inc) >> (((8 as i32)) as u32));
                    {
                        if core::hint::unlikely(((((j) as u64)) >= ((167 as u64)))) {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_bus_wr_update_wm\0".as_ptr()) as *const u8), (2592 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (168 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                        } else {
                            (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(wm_data)).hw_regs)).addr_cfg;
                            (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = img_offset;
                        }
                    }
                    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_wr_update_wm\0".as_ptr()) as *const u8), (2594 as i32), ((b"WM:%d image offset 0x%X\0".as_ptr()) as *const u8), (*(wm_data)).index, img_offset);
 };
}
 };
                } else {
                    img_addr = ((iova) as u32);
                }
                {
                    if core::hint::unlikely(((((j) as u64)) >= ((167 as u64)))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_bus_wr_update_wm\0".as_ptr()) as *const u8), (2601 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (168 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                    } else {
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(wm_data)).hw_regs)).image_addr;
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = img_addr;
                    }
                }
                { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_wr_update_wm\0".as_ptr()) as *const u8), (2603 as i32), ((b"WM:%d image address 0x%x\0".as_ptr()) as *const u8), (*(wm_data)).index, img_addr);
 };
}
 };
                {
                    if core::hint::unlikely(((((j) as u64)) >= ((167 as u64)))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_bus_wr_update_wm\0".as_ptr()) as *const u8), (2607 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (168 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                    } else {
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(wm_data)).hw_regs)).frame_incr;
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = frame_inc;
                    }
                }
                { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_wr_update_wm\0".as_ptr()) as *const u8), (2610 as i32), ((b"WM:%d frame_inc %d expanded mem: %s\0".as_ptr()) as *const u8), (*(wm_data)).index, (*(reg_val_pair).wrapping_offset((((j).wrapping_sub((((1 as i32)) as u32)))) as isize)), (if true { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
}
 };
                {
                    if core::hint::unlikely(((((j) as u64)) >= ((167 as u64)))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_bus_wr_update_wm\0".as_ptr()) as *const u8), (2616 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (168 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                    } else {
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(wm_data)).hw_regs)).cfg;
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*(wm_data)).en_cfg;
                    }
                }
                if (!((*(wm_data)).init_cfg_done)) {
                    (*(wm_data)).init_cfg_done = ((1 as i32)) != 0;
                }
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_0
            3 => {
                { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_fend_0
            4 => {
                num_regval_pairs = { let __a: u32 = j; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                if (num_regval_pairs) != 0 {
                    size = (((*(cdm_util_ops)).cdm_required_size_reg_random).unwrap_unchecked())(num_regval_pairs);
                    if ((((size).wrapping_mul((((4 as i32)) as u32)))) > (((*(update_buf)).cmd).size)) {
                        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_update_wm\0".as_ptr()) as *const u8), (2633 as i32), ((b"Failed! Buf size:%d insufficient, expected size:%d\0".as_ptr()) as *const u8), ((*(update_buf)).cmd).size, size);
 };
                        return ((12 as i32)).wrapping_neg();
                    }
                    (((*(cdm_util_ops)).cdm_write_regrandom).unwrap_unchecked())(((*(update_buf)).cmd).cmd_buf_addr, num_regval_pairs, reg_val_pair);
                    ((*(update_buf)).cmd).used_bytes = ((size).wrapping_mul((((4 as i32)) as u32)));
                } else {
                    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_wr_update_wm\0".as_ptr()) as *const u8), (2646 as i32), ((b"No reg val pairs. num_wms: %u\0".as_ptr()) as *const u8), (*(sfe_out_data)).num_wm);
 };
}
 };
                    ((*(update_buf)).cmd).used_bytes = (0 as u32);
                }
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 2657
unsafe extern "C" fn cam_sfe_bus_wr_config_wm(mut r#priv: *mut core::ffi::c_void, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut bus_priv: *mut cam_sfe_bus_wr_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_priv);
    let mut update_buf: *mut cam_isp_hw_get_cmd_update = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_get_cmd_update);
    let mut sfe_out_data: *mut cam_sfe_bus_wr_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_out_data);
    let mut wm_data: *mut cam_sfe_bus_wr_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_wm_resource_data);
    let mut cache_dbg_cfg: *mut cam_sfe_bus_cache_dbg_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_cache_dbg_cfg);
    let mut i: u32 = 0 as u32;
    let mut frame_inc: u32 = (0 as u32);
    let mut val: u32 = 0 as u32;
    let mut img_addr: u32 = (0 as u32);
    let mut img_offset: u32 = (0 as u32);
    let mut stride: u32 = (0 as u32);
    let mut slice_h: u32 = (0 as u32);
    let mut iova: u64 = 0 as u64;
    let mut curr_cache_cfg: u32 = (0 as u32);
    bus_priv = ((r#priv) as *mut cam_sfe_bus_wr_priv);
    update_buf = ((cmd_args) as *mut cam_isp_hw_get_cmd_update);
    cache_dbg_cfg = (((&raw mut ((*(bus_priv)).common_data).cache_dbg_cfg)) as *mut cam_sfe_bus_cache_dbg_cfg);
    sfe_out_data = (((*((*(update_buf)).res)).res_priv) as *mut cam_sfe_bus_wr_out_data);
    if (!(!(sfe_out_data).is_null())) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_config_wm\0".as_ptr()) as *const u8), (2679 as i32), ((b"Invalid data\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(cam_isp_hw_get_cmd_update::__fld_get_wm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).num_buf) != ((*(sfe_out_data)).num_wm)) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_config_wm\0".as_ptr()) as *const u8), (2686 as i32), ((b"Failed! Invalid number buffers:%d required:%d\0".as_ptr()) as *const u8), (*(cam_isp_hw_get_cmd_update::__fld_get_wm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).num_buf, (*(sfe_out_data)).num_wm);
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(sfe_out_data)).num_wm))) { break '__kf_loop_1; }
            wm_data = ((((*((*(sfe_out_data)).wm_res).wrapping_offset((i) as isize))).res_priv) as *mut cam_sfe_bus_wr_wm_resource_data);
            val = (((((*(wm_data)).height) << (((16 as i32)) as u32))) | ((*(wm_data)).width));
            cam_io_w_mb(val, ((((*((*(wm_data)).common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(wm_data)).hw_regs)).image_cfg_0) as isize) as *mut core::ffi::c_void));
            { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_wr_config_wm\0".as_ptr()) as *const u8), (2699 as i32), ((b"WM:%d image height and width 0x%X\0".as_ptr()) as *const u8), (*(wm_data)).index, val);
 };
}
 };
            stride = (*(cam_isp_hw_get_cmd_update::__fld_get_wm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).stride;
            slice_h = (*(cam_isp_hw_get_cmd_update::__fld_get_wm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).slice_height;
            val = stride;
            { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_wr_config_wm\0".as_ptr()) as *const u8), (2706 as i32), ((b"before stride %d\0".as_ptr()) as *const u8), val);
 };
}
 };
            val = (({ let __a: u32 = ((((val).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32)));
            if ((((val) != (stride))) && (((val) != ((*(wm_data)).stride)))) {
                { cam_print_log((3 as i32), (30 as i32), (2 as i32), ((b"cam_sfe_bus_wr_config_wm\0".as_ptr()) as *const u8), (2711 as i32), ((b"Warning stride %u expected %u\0".as_ptr()) as *const u8), stride, val);
 };
            }
            if (((((*(wm_data)).stride) != (val))) || ((!((*(wm_data)).init_cfg_done)))) {
                cam_io_w_mb(stride, ((((*((*(wm_data)).common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(wm_data)).hw_regs)).image_cfg_2) as isize) as *mut core::ffi::c_void));
                (*(wm_data)).stride = val;
                { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_wr_config_wm\0".as_ptr()) as *const u8), (2719 as i32), ((b"WM:%d image stride 0x%X\0".as_ptr()) as *const u8), (*(wm_data)).index, val);
 };
}
 };
            }
            frame_inc = ((stride).wrapping_mul(slice_h));
            if (!(((((*(wm_data)).en_cfg) & ((((196608 as i32)) as u32)))) != 0)) {
                cam_io_w_mb((*(wm_data)).h_init, ((((*((*(wm_data)).common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(wm_data)).hw_regs)).image_cfg_1) as isize) as *mut core::ffi::c_void));
                { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_wr_config_wm\0".as_ptr()) as *const u8), (2729 as i32), ((b"WM:%d h_init 0x%X\0".as_ptr()) as *const u8), (*(wm_data)).index, (*(wm_data)).h_init);
 };
}
 };
            }
            iova = (((*((*(cam_isp_hw_get_cmd_update::__fld_get_wm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).image_buf).wrapping_offset((i) as isize))).wrapping_add((((*(wm_data)).offset) as u64)));
            if cam_smmu_is_expanded_memory() {
                img_offset = ((((iova) & ((((255 as i32)) as u64)))) as u32);
                img_addr = ((((iova) >> (((8 as i32)) as u32))) as u32);
                frame_inc = ((frame_inc) >> (((8 as i32)) as u32));
                { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_wr_config_wm\0".as_ptr()) as *const u8), (2742 as i32), ((b"WM:%d image address offset: 0x%x\0".as_ptr()) as *const u8), (*(wm_data)).index, img_offset);
 };
}
 };
                cam_io_w_mb(img_offset, ((((*((*(wm_data)).common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(wm_data)).hw_regs)).addr_cfg) as isize) as *mut core::ffi::c_void));
            } else {
                img_addr = ((iova) as u32);
            }
            { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_wr_config_wm\0".as_ptr()) as *const u8), (2750 as i32), ((b"WM:%d image address: 0x%x, offset: 0x%x\0".as_ptr()) as *const u8), (*(wm_data)).index, img_addr, (*(wm_data)).offset);
 };
}
 };
            cam_io_w_mb(img_addr, ((((*((*(wm_data)).common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(wm_data)).hw_regs)).image_addr) as isize) as *mut core::ffi::c_void));
            cam_io_w_mb(frame_inc, ((((*((*(wm_data)).common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(wm_data)).hw_regs)).frame_incr) as isize) as *mut core::ffi::c_void));
            { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_wr_config_wm\0".as_ptr()) as *const u8), (2760 as i32), ((b"WM:%d frame_inc: %d expanded_mem: %s\0".as_ptr()) as *const u8), (*(wm_data)).index, frame_inc, (if true { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
}
 };
            curr_cache_cfg = (*(wm_data)).cache_cfg;
            (*(wm_data)).cache_cfg = ((*(bus_priv)).common_data).sys_cache_default_cfg;
            if (((!((*(cache_dbg_cfg)).disable_for_scratch))) && (((((*(wm_data)).enable_caching) as i32)) != 0)) {
                (*(wm_data)).cache_cfg = (((((*(wm_data)).current_scid) << (((8 as i32)) as u32))) as u32);
                { let __lp = ((&raw mut (*(wm_data)).cache_cfg)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((48 as i32)) as u32))); *__lp = __nv; __nv };
                if (*(cache_dbg_cfg)).scratch_dbg_cfg {
                    { let __lp = ((&raw mut (*(wm_data)).cache_cfg)) as *mut u32; let __old = *__lp; let __nv = (__old | ((*(cache_dbg_cfg)).scratch_alloc)); *__lp = __nv; __nv };
                } else {
                    { let __lp = ((&raw mut (*(wm_data)).cache_cfg)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
                }
                if ((((((*(cache_dbg_cfg)).print_cache_cfg) as i32)) != 0) && (((curr_cache_cfg) != ((*(wm_data)).cache_cfg)))) {
                    { cam_print_log((3 as i32), (30 as i32), (3 as i32), ((b"cam_sfe_bus_wr_config_wm\0".as_ptr()) as *const u8), (2779 as i32), ((b"SFE:%d Scratch Buff WM:%d current_scid:%d cache_cfg:0x%x\0".as_ptr()) as *const u8), (*((*(wm_data)).common_data)).core_index, (*(wm_data)).index, (*(wm_data)).current_scid, (*(wm_data)).cache_cfg);
 };
                }
            }
            cam_io_w_mb((*(wm_data)).cache_cfg, ((((*((*(wm_data)).common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(wm_data)).hw_regs)).system_cache_cfg) as isize) as *mut core::ffi::c_void));
            { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_wr_config_wm\0".as_ptr()) as *const u8), (2787 as i32), ((b"WM:%d cache_cfg:0x%x\0".as_ptr()) as *const u8), (*(wm_data)).index, (*(wm_data)).cache_cfg);
 };
}
 };
            cam_io_w_mb((*(wm_data)).pack_fmt, ((((*((*(wm_data)).common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(wm_data)).hw_regs)).packer_cfg) as isize) as *mut core::ffi::c_void));
            { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_wr_config_wm\0".as_ptr()) as *const u8), (2793 as i32), ((b"WM:%d packer_cfg 0x%X\0".as_ptr()) as *const u8), (*(wm_data)).index, (*(wm_data)).pack_fmt);
 };
}
 };
            cam_io_w_mb((*(wm_data)).en_cfg, ((((*((*(wm_data)).common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(wm_data)).hw_regs)).cfg) as isize) as *mut core::ffi::c_void));
            { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_wr_config_wm\0".as_ptr()) as *const u8), (2800 as i32), ((b"WM:%d en_cfg 0x%X\0".as_ptr()) as *const u8), (*(wm_data)).index, (*(wm_data)).en_cfg);
 };
}
 };
            if (!((*(wm_data)).init_cfg_done)) {
                (*(wm_data)).init_cfg_done = ((1 as i32)) != 0;
            }
        }
    }
    return (0 as i32);
}

// source line 2810
unsafe extern "C" fn cam_sfe_bus_wr_update_hfr(mut r#priv: *mut core::ffi::c_void, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut update_hfr: *mut cam_isp_hw_get_cmd_update = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_get_cmd_update);
    let mut sfe_out_data: *mut cam_sfe_bus_wr_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_out_data);
    let mut wm_data: *mut cam_sfe_bus_wr_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_wm_resource_data);
    let mut hfr_cfg: *mut cam_isp_port_hfr_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_port_hfr_config);
    let mut cdm_util_ops: *mut cam_cdm_utils_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_utils_ops);
    let mut reg_val_pair: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut num_regval_pairs: u32 = (0 as u32);
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut size: u32 = (0 as u32);
    update_hfr = ((cmd_args) as *mut cam_isp_hw_get_cmd_update);
    sfe_out_data = (((*((*(update_hfr)).res)).res_priv) as *mut cam_sfe_bus_wr_out_data);
    if (((!(!(sfe_out_data).is_null()))) || ((!(!((*(sfe_out_data)).cdm_util_ops).is_null())))) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_update_hfr\0".as_ptr()) as *const u8), (2828 as i32), ((b"Invalid data\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    cdm_util_ops = (*(sfe_out_data)).cdm_util_ops;
    reg_val_pair = (((((((&raw mut (*((*(sfe_out_data)).common_data)).io_buf_update)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
    hfr_cfg = (((*(update_hfr)).data) as *mut cam_isp_port_hfr_config);
    {
        { { let __v: u32 = (0 as u32); i = __v; __v }; { let __v: u32 = (0 as u32); j = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(sfe_out_data)).num_wm))) { break '__kf_loop_1; }
            if ((((j) as u64)) >= ((112 as u64))) {
                { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_update_hfr\0".as_ptr()) as *const u8), (2840 as i32), ((b"reg_val_pair %d exceeds the array limit %zu\0".as_ptr()) as *const u8), j, (168 as u64));
 };
                return ((12 as i32)).wrapping_neg();
            }
            wm_data = ((((*((*(sfe_out_data)).wm_res).wrapping_offset((i) as isize))).res_priv) as *mut cam_sfe_bus_wr_wm_resource_data);
            if (((((*(wm_data)).framedrop_pattern) != (core::ptr::read_unaligned(((&raw mut (*(hfr_cfg)).framedrop_pattern)) as *const u32)))) || ((!((*(wm_data)).hfr_cfg_done)))) {
                {
                    if core::hint::unlikely(((((j) as u64)) >= ((167 as u64)))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_bus_wr_update_hfr\0".as_ptr()) as *const u8), (2851 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (168 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                    } else {
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(wm_data)).hw_regs)).framedrop_pattern;
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = core::ptr::read_unaligned(((&raw mut (*(hfr_cfg)).framedrop_pattern)) as *const u32);
                    }
                }
                (*(wm_data)).framedrop_pattern = core::ptr::read_unaligned(((&raw mut (*(hfr_cfg)).framedrop_pattern)) as *const u32);
                { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_wr_update_hfr\0".as_ptr()) as *const u8), (2854 as i32), ((b"WM:%d framedrop pattern 0x%X\0".as_ptr()) as *const u8), (*(wm_data)).index, (*(wm_data)).framedrop_pattern);
 };
}
 };
            }
            if (((((*(wm_data)).framedrop_period) != (core::ptr::read_unaligned(((&raw mut (*(hfr_cfg)).framedrop_period)) as *const u32)))) || ((!((*(wm_data)).hfr_cfg_done)))) {
                {
                    if core::hint::unlikely(((((j) as u64)) >= ((167 as u64)))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_bus_wr_update_hfr\0".as_ptr()) as *const u8), (2862 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (168 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                    } else {
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(wm_data)).hw_regs)).framedrop_period;
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = core::ptr::read_unaligned(((&raw mut (*(hfr_cfg)).framedrop_period)) as *const u32);
                    }
                }
                (*(wm_data)).framedrop_period = core::ptr::read_unaligned(((&raw mut (*(hfr_cfg)).framedrop_period)) as *const u32);
                { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_wr_update_hfr\0".as_ptr()) as *const u8), (2865 as i32), ((b"WM:%d framedrop period 0x%X\0".as_ptr()) as *const u8), (*(wm_data)).index, (*(wm_data)).framedrop_period);
 };
}
 };
            }
            if (((((*(wm_data)).irq_subsample_period) != (core::ptr::read_unaligned(((&raw mut (*(hfr_cfg)).subsample_period)) as *const u32)))) || ((!((*(wm_data)).hfr_cfg_done)))) {
                {
                    if core::hint::unlikely(((((j) as u64)) >= ((167 as u64)))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_bus_wr_update_hfr\0".as_ptr()) as *const u8), (2873 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (168 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                    } else {
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(wm_data)).hw_regs)).irq_subsample_period;
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = core::ptr::read_unaligned(((&raw mut (*(hfr_cfg)).subsample_period)) as *const u32);
                    }
                }
                (*(wm_data)).irq_subsample_period = core::ptr::read_unaligned(((&raw mut (*(hfr_cfg)).subsample_period)) as *const u32);
                { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_wr_update_hfr\0".as_ptr()) as *const u8), (2877 as i32), ((b"WM:%d irq subsample period 0x%X\0".as_ptr()) as *const u8), (*(wm_data)).index, (*(wm_data)).irq_subsample_period);
 };
}
 };
            }
            if (((((*(wm_data)).irq_subsample_pattern) != (core::ptr::read_unaligned(((&raw mut (*(hfr_cfg)).subsample_pattern)) as *const u32)))) || ((!((*(wm_data)).hfr_cfg_done)))) {
                {
                    if core::hint::unlikely(((((j) as u64)) >= ((167 as u64)))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_bus_wr_update_hfr\0".as_ptr()) as *const u8), (2885 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (168 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                    } else {
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(wm_data)).hw_regs)).irq_subsample_pattern;
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = core::ptr::read_unaligned(((&raw mut (*(hfr_cfg)).subsample_pattern)) as *const u32);
                    }
                }
                (*(wm_data)).irq_subsample_pattern = core::ptr::read_unaligned(((&raw mut (*(hfr_cfg)).subsample_pattern)) as *const u32);
                { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_wr_update_hfr\0".as_ptr()) as *const u8), (2889 as i32), ((b"WM:%d irq subsample pattern 0x%X\0".as_ptr()) as *const u8), (*(wm_data)).index, (*(wm_data)).irq_subsample_pattern);
 };
}
 };
            }
            if (!((*(wm_data)).hfr_cfg_done)) {
                (*(wm_data)).hfr_cfg_done = ((1 as i32)) != 0;
            }
        }
    }
    num_regval_pairs = { let __a: u32 = j; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    if (num_regval_pairs) != 0 {
        size = (((*(cdm_util_ops)).cdm_required_size_reg_random).unwrap_unchecked())(num_regval_pairs);
        if ((((size).wrapping_mul((((4 as i32)) as u32)))) > (((*(update_hfr)).cmd).size)) {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_update_hfr\0".as_ptr()) as *const u8), (2907 as i32), ((b"Failed! Buf size:%d insufficient, expected size:%d\0".as_ptr()) as *const u8), ((*(update_hfr)).cmd).size, size);
 };
            return ((12 as i32)).wrapping_neg();
        }
        (((*(cdm_util_ops)).cdm_write_regrandom).unwrap_unchecked())(((*(update_hfr)).cmd).cmd_buf_addr, num_regval_pairs, reg_val_pair);
        ((*(update_hfr)).cmd).used_bytes = ((size).wrapping_mul((((4 as i32)) as u32)));
    } else {
        { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_wr_update_hfr\0".as_ptr()) as *const u8), (2920 as i32), ((b"No reg val pairs. num_wms: %u\0".as_ptr()) as *const u8), (*(sfe_out_data)).num_wm);
 };
}
 };
        ((*(update_hfr)).cmd).used_bytes = (0 as u32);
    }
    return (0 as i32);
}

// source line 2927
unsafe extern "C" fn cam_sfe_bus_wr_update_stripe_cfg(mut r#priv: *mut core::ffi::c_void, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut bus_priv: *mut cam_sfe_bus_wr_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_priv);
    let mut stripe_args: *mut cam_isp_hw_dual_isp_update_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_dual_isp_update_args);
    let mut sfe_out_data: *mut cam_sfe_bus_wr_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_out_data);
    let mut wm_data: *mut cam_sfe_bus_wr_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_wm_resource_data);
    let mut stripe_config: *mut cam_isp_dual_stripe_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_dual_stripe_config);
    let mut outport_id: u32 = 0 as u32;
    let mut ports_plane_idx: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    bus_priv = ((r#priv) as *mut cam_sfe_bus_wr_priv);
    stripe_args = ((cmd_args) as *mut cam_isp_hw_dual_isp_update_args);
    sfe_out_data = (((*((*(stripe_args)).res)).res_priv) as *mut cam_sfe_bus_wr_out_data);
    if (!(!(sfe_out_data).is_null())) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_update_stripe_cfg\0".as_ptr()) as *const u8), (2944 as i32), ((b"Failed! Invalid data\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    outport_id = (((*((*(stripe_args)).res)).res_id) & ((((255 as i32)) as u32)));
    if (((((*((*(stripe_args)).res)).res_id) < ((((24576 as i32)) as u32)))) || ((((*((*(stripe_args)).res)).res_id) >= ((*(bus_priv)).max_out_res)))) {
        return (0 as i32);
    }
    ports_plane_idx = (((((*(stripe_args)).split_id).wrapping_mul(((core::ptr::read_unaligned(((&raw mut (*((*(stripe_args)).dual_cfg)).num_ports)) as *const u32)).wrapping_mul((((3 as i32)) as u32)))))).wrapping_add(((outport_id).wrapping_mul((((3 as i32)) as u32)))));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(sfe_out_data)).num_wm))) { break '__kf_loop_1; }
            wm_data = ((((*((*(sfe_out_data)).wm_res).wrapping_offset((i) as isize))).res_priv) as *mut cam_sfe_bus_wr_wm_resource_data);
            stripe_config = (((((((&raw mut (*((*(stripe_args)).dual_cfg)).stripes_flex)) as *mut cam_isp_dual_stripe_config)).wrapping_offset((((ports_plane_idx).wrapping_add(i))) as isize))) as *mut cam_isp_dual_stripe_config);
            (*(wm_data)).width = (*(stripe_config)).width;
            if ((((*(wm_data)).en_cfg) & ((((196608 as i32)) as u32)))) != 0 {
                (*(wm_data)).offset = (*(stripe_config)).offset;
            } else {
                (*(wm_data)).h_init = (*(stripe_config)).offset;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_wr_update_stripe_cfg\0".as_ptr()) as *const u8), (2977 as i32), ((b"out_type:0x%X WM:%d width:%d offset:0x%X h_init:%d\0".as_ptr()) as *const u8), (*((*(stripe_args)).res)).res_id, (*(wm_data)).index, (*(wm_data)).width, (*(wm_data)).offset, (*(wm_data)).h_init);
 };
}
 };
        }
    }
    return (0 as i32);
}

// source line 2983
unsafe extern "C" fn cam_sfe_bus_wr_update_wm_config(mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut packer_fmt: u32 = (((17 as i32)) as u32);
    let mut wm_config_update: *mut cam_isp_hw_get_cmd_update = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_get_cmd_update);
    let mut sfe_out_data: *mut cam_sfe_bus_wr_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_out_data);
    let mut wm_data: *mut cam_sfe_bus_wr_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_wm_resource_data);
    let mut wm_config: *mut cam_isp_vfe_wm_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_vfe_wm_config);
    if (!(!(cmd_args).is_null())) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_update_wm_config\0".as_ptr()) as *const u8), (2994 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    wm_config_update = ((cmd_args) as *mut cam_isp_hw_get_cmd_update);
    sfe_out_data = (((*((*(wm_config_update)).res)).res_priv) as *mut cam_sfe_bus_wr_out_data);
    wm_config = (((*(wm_config_update)).data) as *mut cam_isp_vfe_wm_config);
    if (((((!(!(sfe_out_data).is_null()))) || ((!(!((*(sfe_out_data)).cdm_util_ops).is_null()))))) || ((!(!(wm_config).is_null())))) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_update_wm_config\0".as_ptr()) as *const u8), (3004 as i32), ((b"Invalid data\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sfe_out_data)).num_wm))) { break '__kf_loop_1; }
            wm_data = ((((*((*(sfe_out_data)).wm_res).wrapping_offset((i) as isize))).res_priv) as *mut cam_sfe_bus_wr_wm_resource_data);
            if (((*(wm_config)).wm_mode) > ((((2 as i32)) as u32))) {
                { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_update_wm_config\0".as_ptr()) as *const u8), (3013 as i32), ((b"Invalid wm_mode: 0x%X WM:%d\0".as_ptr()) as *const u8), (*(wm_config)).wm_mode, (*(wm_data)).index);
 };
                return ((22 as i32)).wrapping_neg();
            }
            (*(wm_data)).en_cfg = (((((((*(wm_config)).wm_mode) << (((16 as i32)) as u32))) | ((((*(wm_config)).virtual_frame_en) << (((1 as i32)) as u32))))) | ((((1 as i32)) as u32)));
            (*(wm_data)).width = (*(wm_config)).width;
            if ((*(wm_config)).packer_format) != 0 {
                packer_fmt = cam_sfe_bus_get_packer_fmt((*(sfe_out_data)).bus_priv, (*(wm_config)).packer_format, (((*(wm_data)).index) as i32));
                if ((packer_fmt) != ((((17 as i32)) as u32))) {
                    match (((*(wm_config)).packer_format) as i128) {
                        14 | 15 | 16 | 17 => '__kf_sw_2: {
                            { let __old = packer_fmt; let __nv = (__old | ((((((1 as i32)) << (((*((*(wm_data)).common_data)).pack_align_shift) as u32))) as u32))); packer_fmt = __nv; __nv };
                            break '__kf_sw_2;
                        },
                        _ => '__kf_sw_2: {
                            break '__kf_sw_2;
                        },
                    }
                    (*(wm_data)).pack_fmt = packer_fmt;
                }
            }
            if (((((*(sfe_out_data)).out_type) >= ((0 as u32)))) && ((((*(sfe_out_data)).out_type) <= ((((4 as i32)) as u32))))) {
                (*(wm_data)).wm_mode = (*(wm_config)).wm_mode;
                if (((*(wm_data)).wm_mode) == ((0 as u32))) {
                    cam_sfe_bus_config_rdi_wm(wm_data);
                }
            }
            if ((i) == ((1 as i32))) {
                (*(wm_data)).height = { let __a: u32 = (*(wm_config)).height; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            } else {
                (*(wm_data)).height = (*(wm_config)).height;
            }
            (*(wm_data)).offset = (*(wm_config)).offset;
            { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_wr_update_wm_config\0".as_ptr()) as *const u8), (3064 as i32), ((b"WM:%d en_cfg:0x%X height:%d width:%d offset:%u packer_fmt: 0x%x\0".as_ptr()) as *const u8), (*(wm_data)).index, (*(wm_data)).en_cfg, (*(wm_data)).height, (*(wm_data)).width, (*(wm_data)).offset, (*(wm_data)).pack_fmt);
 };
}
 };
        }
    }
    return (0 as i32);
}

// source line 3070
unsafe extern "C" fn cam_sfe_bus_wr_update_bw_limiter(mut r#priv: *mut core::ffi::c_void, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut wm_config_update: *mut cam_isp_hw_get_cmd_update = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_get_cmd_update);
    let mut sfe_out_data: *mut cam_sfe_bus_wr_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_out_data);
    let mut cdm_util_ops: *mut cam_cdm_utils_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_utils_ops);
    let mut wm_data: *mut cam_sfe_bus_wr_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_wm_resource_data);
    let mut wm_bw_limit_cfg: *mut cam_isp_wm_bw_limiter_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_wm_bw_limiter_config);
    let mut counter_limit: u32 = 0 as u32;
    let mut reg_val: u32 = 0 as u32;
    let mut reg_val_pair: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut num_regval_pairs: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut size: u32 = 0 as u32;
    '__lbl_add_reg_pair: {
        sfe_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_out_data);
        wm_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_wm_resource_data);
        wm_bw_limit_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_wm_bw_limiter_config);
        counter_limit = (0 as u32);
        reg_val = (0 as u32);
        num_regval_pairs = (0 as u32);
        size = (0 as u32);
        wm_config_update = ((cmd_args) as *mut cam_isp_hw_get_cmd_update);
        wm_bw_limit_cfg = (((*(wm_config_update)).data) as *mut cam_isp_wm_bw_limiter_config);
        sfe_out_data = (((*((*(wm_config_update)).res)).res_priv) as *mut cam_sfe_bus_wr_out_data);
        if (((!(!(sfe_out_data).is_null()))) || ((!(!((*(sfe_out_data)).cdm_util_ops).is_null())))) {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_update_bw_limiter\0".as_ptr()) as *const u8), (3089 as i32), ((b"Invalid data\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        cdm_util_ops = (*(sfe_out_data)).cdm_util_ops;
        reg_val_pair = (((((((&raw mut (*((*(sfe_out_data)).common_data)).io_buf_update)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
        {
            { { let __v: u32 = (0 as u32); i = __v; __v }; { let __v: u32 = (0 as u32); j = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(sfe_out_data)).num_wm))) { break '__kf_loop_1; }
                if ((((j) as u64)) >= ((112 as u64))) {
                    { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_update_bw_limiter\0".as_ptr()) as *const u8), (3099 as i32), ((b"reg_val_pair %d exceeds the array limit %zu for WM idx %d\0".as_ptr()) as *const u8), j, (168 as u64), i);
 };
                    return ((12 as i32)).wrapping_neg();
                }
                if ((i) >= ((((3 as i32)) as u32))) {
                    { cam_print_log((3 as i32), (30 as i32), (2 as i32), ((b"cam_sfe_bus_wr_update_bw_limiter\0".as_ptr()) as *const u8), (3106 as i32), ((b"Num of WMs: %d exceeded max planes\0".as_ptr()) as *const u8), i);
 };
                    break '__lbl_add_reg_pair;
                }
                wm_data = ((((*((*(sfe_out_data)).wm_res).wrapping_offset((i) as isize))).res_priv) as *mut cam_sfe_bus_wr_wm_resource_data);
                if (!(((*((*(wm_data)).hw_regs)).bw_limiter_addr) != 0)) {
                    { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_update_bw_limiter\0".as_ptr()) as *const u8), (3115 as i32), ((b"WM: %d %s has no support for bw limiter\0".as_ptr()) as *const u8), (*(wm_data)).index, (((&raw mut ((*((*(sfe_out_data)).wm_res).wrapping_offset((i) as isize))).res_name)) as *mut u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                counter_limit = (*((((&raw mut (*(wm_bw_limit_cfg)).counter_limit)) as *mut u32)).wrapping_offset((i) as isize));
                if ((counter_limit) > ((*((*(wm_data)).common_data)).max_bw_counter_limit)) {
                    { cam_print_log((3 as i32), (30 as i32), (2 as i32), ((b"cam_sfe_bus_wr_update_bw_limiter\0".as_ptr()) as *const u8), (3127 as i32), ((b"Invalid counter limit: 0x%x capping to max: 0x%x\0".as_ptr()) as *const u8), (*((((&raw mut (*(wm_bw_limit_cfg)).counter_limit)) as *mut u32)).wrapping_offset((i) as isize)), (*((*(wm_data)).common_data)).max_bw_counter_limit);
 };
                    counter_limit = (*((*(wm_data)).common_data)).max_bw_counter_limit;
                }
                if ((((*(wm_bw_limit_cfg)).enable_limiter) != 0) && ((counter_limit) != 0)) {
                    reg_val = (((1 as i32)) as u32);
                    { let __old = reg_val; let __nv = (__old | (((counter_limit) << (((1 as i32)) as u32)))); reg_val = __nv; __nv };
                } else {
                    reg_val = (0 as u32);
                }
                {
                    if core::hint::unlikely(((((j) as u64)) >= ((167 as u64)))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_bus_wr_update_bw_limiter\0".as_ptr()) as *const u8), (3140 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (168 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                    } else {
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(wm_data)).hw_regs)).bw_limiter_addr;
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = reg_val;
                    }
                }
                { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_wr_update_bw_limiter\0".as_ptr()) as *const u8), (3143 as i32), ((b"WM: %d %s bw_limter: 0x%x\0".as_ptr()) as *const u8), (*(wm_data)).index, (((&raw mut ((*((*(sfe_out_data)).wm_res).wrapping_offset((i) as isize))).res_name)) as *mut u8), (*(reg_val_pair).wrapping_offset((((j).wrapping_sub((((1 as i32)) as u32)))) as isize)));
 };
}
 };
            }
        }
    } // label: add_reg_pair
    num_regval_pairs = { let __a: u32 = j; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    if (num_regval_pairs) != 0 {
        size = (((*(cdm_util_ops)).cdm_required_size_reg_random).unwrap_unchecked())(num_regval_pairs);
        if ((((size).wrapping_mul((((4 as i32)) as u32)))) > (((*(wm_config_update)).cmd).size)) {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_update_bw_limiter\0".as_ptr()) as *const u8), (3158 as i32), ((b"Failed! Buf size:%d insufficient, expected size:%d\0".as_ptr()) as *const u8), ((*(wm_config_update)).cmd).size, size);
 };
            return ((12 as i32)).wrapping_neg();
        }
        (((*(cdm_util_ops)).cdm_write_regrandom).unwrap_unchecked())(((*(wm_config_update)).cmd).cmd_buf_addr, num_regval_pairs, reg_val_pair);
        ((*(wm_config_update)).cmd).used_bytes = ((size).wrapping_mul((((4 as i32)) as u32)));
    } else {
        { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_wr_update_bw_limiter\0".as_ptr()) as *const u8), (3171 as i32), ((b"No reg val pairs. num_wms: %u\0".as_ptr()) as *const u8), (*(sfe_out_data)).num_wm);
 };
}
 };
        ((*(wm_config_update)).cmd).used_bytes = (0 as u32);
    }
    return (0 as i32);
    0 as i32
}

// source line 3178
unsafe extern "C" fn cam_sfe_bus_wr_get_res_for_mid(mut bus_priv: *mut cam_sfe_bus_wr_priv, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut cmd_update: *mut cam_isp_hw_get_cmd_update = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_get_cmd_update);
    let mut get_res: *mut cam_isp_hw_get_res_for_mid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_get_res_for_mid);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    '__lbl_end: {
        cmd_update = ((cmd_args) as *mut cam_isp_hw_get_cmd_update);
        get_res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_get_res_for_mid);
        get_res = (((*(cmd_update)).data) as *mut cam_isp_hw_get_res_for_mid);
        if (!(!(get_res).is_null())) {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_get_res_for_mid\0".as_ptr()) as *const u8), (3189 as i32), ((b"invalid get resource for mid paramas\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(bus_priv)).num_out))) { break '__kf_loop_1; }
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u32)) < (((*((*(bus_priv)).sfe_out_hw_info).wrapping_offset((i) as isize))).num_mid))) { break '__kf_loop_2; }
                        if (((*((((&raw mut ((*((*(bus_priv)).sfe_out_hw_info).wrapping_offset((i) as isize))).mid)) as *mut u32)).wrapping_offset((j) as isize))) == ((*(get_res)).mid)) {
                            break '__lbl_end;
                        }
                    }
                }
            }
        }
        if ((((i) as u32)) == ((*(bus_priv)).num_out)) {
            { cam_print_log((3 as i32), (30 as i32), (3 as i32), ((b"cam_sfe_bus_wr_get_res_for_mid\0".as_ptr()) as *const u8), (3205 as i32), ((b"mid:%d does not match with any out resource\0".as_ptr()) as *const u8), (*(get_res)).mid);
 };
            return (0 as i32);
        }
    } // label: end
    { cam_print_log((3 as i32), (30 as i32), (3 as i32), ((b"cam_sfe_bus_wr_get_res_for_mid\0".as_ptr()) as *const u8), (3212 as i32), ((b"match mid :%d  out resource: %s 0x%x found\0".as_ptr()) as *const u8), (*(get_res)).mid, ((*((*(bus_priv)).sfe_out_hw_info).wrapping_offset((i) as isize))).name, ((*((*(bus_priv)).sfe_out).wrapping_offset((i) as isize))).res_id);
 };
    (*(get_res)).out_res_id = ((*((*(bus_priv)).sfe_out).wrapping_offset((i) as isize))).res_id;
    return (0 as i32);
    0 as i32
}

// source line 3217
unsafe extern "C" fn cam_sfe_bus_wr_irq_inject(mut r#priv: *mut core::ffi::c_void, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut bus_priv: *mut cam_sfe_bus_wr_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_priv);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut bus_wr_hw_info: *mut cam_sfe_bus_wr_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_hw_info);
    let mut irq_reg_info: *mut cam_irq_controller_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_controller_reg_info);
    let mut inject_reg: *mut cam_irq_register_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_register_set);
    let mut inject_params: *mut cam_isp_irq_inject_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_irq_inject_param);
    bus_priv = ((r#priv) as *mut cam_sfe_bus_wr_priv);
    soc_info = ((*(bus_priv)).common_data).soc_info;
    bus_wr_hw_info = (*(bus_priv)).bus_wr_hw_info;
    irq_reg_info = (((&raw mut ((*(bus_wr_hw_info)).common_reg).irq_reg_info)) as *mut cam_irq_controller_reg_info);
    inject_reg = (*(irq_reg_info)).irq_reg_set;
    inject_params = ((cmd_args) as *mut cam_isp_irq_inject_param);
    if (((!(!(inject_params).is_null()))) || ((!(!(inject_reg).is_null())))) {
        { cam_print_log((3 as i32), (30 as i32), (3 as i32), ((b"cam_sfe_bus_wr_irq_inject\0".as_ptr()) as *const u8), (3235 as i32), ((b"Invalid inject_params or inject_reg\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(inject_params)).reg_unit) == ((12 as i32))) {
        cam_io_w_mb((((*(inject_params)).irq_mask) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(inject_reg)).set_reg_offset) as isize) as *mut core::ffi::c_void));
        cam_io_w_mb((((16 as i32)) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(irq_reg_info)).global_irq_cmd_offset) as isize) as *mut core::ffi::c_void));
        { cam_print_log((3 as i32), (30 as i32), (3 as i32), ((b"cam_sfe_bus_wr_irq_inject\0".as_ptr()) as *const u8), (3248 as i32), ((b"Injected : irq_mask %#x set_reg_offset %#x\0".as_ptr()) as *const u8), (*(inject_params)).irq_mask, (*(inject_reg)).set_reg_offset);
 };
    }
    return (0 as i32);
}

// source line 3253
unsafe extern "C" fn cam_sfe_bus_wr_dump_irq_desc(mut r#priv: *mut core::ffi::c_void, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut offset: i32 = (0 as i32);
    let mut bus_priv: *mut cam_sfe_bus_wr_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_priv);
    let mut bus_wr_hw_info: *mut cam_sfe_bus_wr_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_hw_info);
    let mut inject_params: *mut cam_isp_irq_inject_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_irq_inject_param);
    if (!(!(cmd_args).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_bus_wr_dump_irq_desc\0".as_ptr()) as *const u8), (3262 as i32), ((b"Invalid params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    bus_priv = ((r#priv) as *mut cam_sfe_bus_wr_priv);
    bus_wr_hw_info = (*(bus_priv)).bus_wr_hw_info;
    inject_params = ((cmd_args) as *mut cam_isp_irq_inject_param);
    if (((*(inject_params)).reg_unit) == ((12 as i32))) {
        { let __old = offset; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (*(inject_params)).line_buf)) as *mut u8)).wrapping_offset((offset) as isize), (((((1500 as i32)).wrapping_sub(offset))) as u64), ((b"Printing executable IRQ for hw_type: SFE reg_unit: %d\n\0".as_ptr()) as *const u8), (*(inject_params)).reg_unit)); offset = __nv; __nv };
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(bus_wr_hw_info)).num_bus_wr_errors))) { break '__kf_loop_1; }
                { let __old = offset; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (*(inject_params)).line_buf)) as *mut u8)).wrapping_offset((offset) as isize), (((((1500 as i32)).wrapping_sub(offset))) as u64), ((b"%#12x : %s - %s\n\0".as_ptr()) as *const u8), ((*((*(bus_wr_hw_info)).bus_wr_err_desc).wrapping_offset((i) as isize))).bitmask, ((*((*(bus_wr_hw_info)).bus_wr_err_desc).wrapping_offset((i) as isize))).err_name, ((*((*(bus_wr_hw_info)).bus_wr_err_desc).wrapping_offset((i) as isize))).desc)); offset = __nv; __nv };
            }
        }
    }
    return (0 as i32);
}

// source line 3287
unsafe extern "C" fn cam_sfe_bus_wr_start_hw(mut hw_priv: *mut core::ffi::c_void, mut start_hw_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    return cam_sfe_bus_start_sfe_out(((hw_priv) as *mut cam_isp_resource_node));
}

// source line 3293
unsafe extern "C" fn cam_sfe_bus_wr_stop_hw(mut hw_priv: *mut core::ffi::c_void, mut stop_hw_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    return cam_sfe_bus_stop_sfe_out(((hw_priv) as *mut cam_isp_resource_node));
}

// source line 3299
unsafe extern "C" fn cam_sfe_bus_wr_init_hw(mut hw_priv: *mut core::ffi::c_void, mut init_hw_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut bus_priv: *mut cam_sfe_bus_wr_priv = ((hw_priv) as *mut cam_sfe_bus_wr_priv);
    if (!(!(hw_priv).is_null())) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_init_hw\0".as_ptr()) as *const u8), (3305 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_wr_init_hw\0".as_ptr()) as *const u8), (3312 as i32), ((b"SFE:%d bus-wr hw-version:0x%x\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, cam_io_r_mb((((((*(bus_priv)).common_data).mem_base) as *mut u8).wrapping_offset(((*(((*(bus_priv)).common_data).common_reg)).hw_version) as isize) as *mut core::ffi::c_void)));
 };
}
 };
    return (0 as i32);
}

// source line 3317
unsafe extern "C" fn cam_sfe_bus_wr_deinit_hw(mut hw_priv: *mut core::ffi::c_void, mut deinit_hw_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    return (0 as i32);
}

// source line 3323
unsafe extern "C" fn cam_sfe_bus_wr_cache_config(mut r#priv: *mut core::ffi::c_void, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut bus_priv: *mut cam_sfe_bus_wr_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_priv);
    let mut cache_cfg: *mut cam_isp_sfe_bus_sys_cache_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_sfe_bus_sys_cache_config);
    let mut sfe_out_data: *mut cam_sfe_bus_wr_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_out_data);
    let mut wm_data: *mut cam_sfe_bus_wr_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_wm_resource_data);
    bus_priv = ((r#priv) as *mut cam_sfe_bus_wr_priv);
    cache_cfg = ((cmd_args) as *mut cam_isp_sfe_bus_sys_cache_config);
    sfe_out_data = (((*((*(cache_cfg)).res)).res_priv) as *mut cam_sfe_bus_wr_out_data);
    if (!(!(sfe_out_data).is_null())) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_cache_config\0".as_ptr()) as *const u8), (3341 as i32), ((b"Invalid data\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(bus_priv)).common_data).cache_dbg_cfg).disable_all {
        return (0 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sfe_out_data)).num_wm))) { break '__kf_loop_1; }
            wm_data = ((((*((*(sfe_out_data)).wm_res).wrapping_offset((i) as isize))).res_priv) as *mut cam_sfe_bus_wr_wm_resource_data);
            (*(wm_data)).enable_caching = (*(cache_cfg)).use_cache;
            (*(wm_data)).current_scid = (*(cache_cfg)).scid;
            (*(cache_cfg)).wr_cfg_done = ((1 as i32)) != 0;
            { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_wr_cache_config\0".as_ptr()) as *const u8), (3359 as i32), ((b"SFE:%d WM:%d cache_enable:%s scid:%u\0".as_ptr()) as *const u8), (*((*(wm_data)).common_data)).core_index, (*(wm_data)).index, (if ((((*(wm_data)).enable_caching) as i32)) != 0 { ((b"true\0".as_ptr()) as *mut u8) } else { ((b"false\0".as_ptr()) as *mut u8) }), (*(wm_data)).current_scid);
 };
}
 };
        }
    }
    return (0 as i32);
}

// source line 3365
unsafe extern "C" fn cam_sfe_bus_wr_set_debug_cfg(mut r#priv: *mut core::ffi::c_void, mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut bus_priv: *mut cam_sfe_bus_wr_priv = ((r#priv) as *mut cam_sfe_bus_wr_priv);
    let mut debug_cfg: *mut cam_sfe_debug_cfg_params = ((cmd_args) as *mut cam_sfe_debug_cfg_params);
    if (*(debug_cfg)).cache_config {
        cam_sfe_bus_parse_cache_cfg(((0 as i32)) != 0, (((*(debug_cfg)).u).cache_cfg).sfe_cache_dbg, (((&raw mut ((*(bus_priv)).common_data).cache_dbg_cfg)) as *mut cam_sfe_bus_cache_dbg_cfg));
    } else {
        ((*(bus_priv)).common_data).sfe_debug_cfg = (((*(debug_cfg)).u).dbg_cfg).sfe_debug_cfg;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut ((*(bus_priv)).common_data).perf_cnt_cfg)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (((*(debug_cfg)).u).dbg_cfg).sfe_bus_wr_perf_counter_val)) as *mut u32)).wrapping_offset((i) as isize));
        }
    }
    return (0 as i32);
}

// source line 3391
unsafe extern "C" fn cam_sfe_bus_read_rst_perf_cntrs(mut bus_priv: *mut cam_sfe_bus_wr_priv) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut print: bool = ((0 as i32)) != 0;
    let mut val: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut len: u64 = (0 as u64);
    let mut log_buf: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    let mut common_data: *mut cam_sfe_bus_wr_common_data = (((&raw mut (*(bus_priv)).common_data)) as *mut cam_sfe_bus_wr_common_data);
    if (!((*(common_data)).perf_cnt_en)) {
        return (0 as i32);
    }
    { let __lp = ((&raw mut (*(common_data)).cntr)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            status = cam_io_r_mb(((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(common_data)).common_reg)).perf_cnt_status) as isize) as *mut core::ffi::c_void));
            if (!((((((status) as u64)) & ((((1 as u64)) << ((i) as u32))))) != 0)) {
                continue '__kf_loop_1;
            }
            val = cam_io_r_mb(((((*(common_data)).mem_base) as *mut u8).wrapping_offset((((*((((&raw mut (*((*(common_data)).common_reg)).perf_cnt_reg)) as *mut cam_sfe_bus_wr_perf_cnt_hw_info)).wrapping_offset((i) as isize))).perf_cnt_val) as isize) as *mut core::ffi::c_void));
            cam_io_w_mb((*((((&raw mut (*(common_data)).perf_cnt_cfg)) as *mut u32)).wrapping_offset((i) as isize)), ((((*(common_data)).mem_base) as *mut u8).wrapping_offset((((*((((&raw mut (*((*(common_data)).common_reg)).perf_cnt_reg)) as *mut cam_sfe_bus_wr_perf_cnt_hw_info)).wrapping_offset((i) as isize))).perf_cnt_cfg) as isize) as *mut core::ffi::c_void));
            print = ((1 as i32)) != 0;
            cam_print_to_buffer((((&raw mut (log_buf))) as *mut u8), (((256 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((3 as i32)) as u32), (((30 as i32)) as u64), ((b"cnt%d: 0x%x \0".as_ptr()) as *const u8), i, val);
        }
    }
    if print {
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_sfe_bus_read_rst_perf_cntrs\0".as_ptr()) as *const u8), (3424 as i32), ((b"SFE%u Frame: %u Perf counters c%s\0".as_ptr()) as *const u8), (*(common_data)).core_index, (*(common_data)).cntr, (((&raw mut (log_buf))) as *mut u8));
 };
    }
    return (0 as i32);
}

// source line 3429
unsafe extern "C" fn cam_sfe_bus_get_last_consumed_addr(mut bus_priv: *mut cam_sfe_bus_wr_priv, mut res_type: u32) -> u32 {
    let mut last_consumed_addr: u32 = 0 as u32;
    let mut rsrc_node: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rsrc_data: *mut cam_sfe_bus_wr_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_out_data);
    let mut wm_rsrc_data: *mut cam_sfe_bus_wr_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_wm_resource_data);
    let mut res_id: u32 = cam_sfe_bus_wr_get_out_res_id(res_type);
    if ((res_id) >= ((((18 as i32)) as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_bus_get_last_consumed_addr\0".as_ptr()) as *const u8), (3442 as i32), ((b"invalid res id:%u\0".as_ptr()) as *const u8), res_id);
 };
        return (0 as u32);
    }
    rsrc_node = (((((*(bus_priv)).sfe_out).wrapping_offset((res_id) as isize))) as *mut cam_isp_resource_node);
    rsrc_data = (((*(rsrc_node)).res_priv) as *mut cam_sfe_bus_wr_out_data);
    wm_rsrc_data = (((*((*(rsrc_data)).wm_res)).res_priv) as *mut cam_sfe_bus_wr_wm_resource_data);
    last_consumed_addr = cam_io_r_mb(((((*((*(wm_rsrc_data)).common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(wm_rsrc_data)).hw_regs)).addr_status_0) as isize) as *mut core::ffi::c_void));
    return last_consumed_addr;
}

// source line 3458
unsafe extern "C" fn cam_sfe_bus_wr_process_cmd(mut r#priv: *mut core::ffi::c_void, mut cmd_type: u32, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut bus_priv: *mut cam_sfe_bus_wr_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_priv);
    let mut done: *mut cam_isp_hw_done_event_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_done_event_data);
    if (((!(!(r#priv).is_null()))) || ((!(!(cmd_args).is_null())))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_sfe_bus_wr_process_cmd\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_process_cmd\0".as_ptr()) as *const u8), (3467 as i32), ((b"Invalid input arguments\0".as_ptr()) as *const u8));
 };
 };
        return ((22 as i32)).wrapping_neg();
    }
    match ((cmd_type) as i128) {
        1 => '__kf_sw_1: {
            rc = cam_sfe_bus_wr_update_wm(r#priv, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        55 => '__kf_sw_1: {
            rc = cam_sfe_bus_wr_config_wm(r#priv, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            rc = cam_sfe_bus_wr_update_hfr(r#priv, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            rc = cam_sfe_bus_wr_get_secure_mode(r#priv, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            rc = cam_sfe_bus_wr_update_stripe_cfg(r#priv, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            rc = (0 as i32);
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            {
                let mut event_info: *mut cam_isp_hw_event_info = ((cmd_args) as *mut cam_isp_hw_event_info);
                let mut sfe_out_res_id: u32 = cam_sfe_bus_wr_get_out_res_id((*(event_info)).res_id);
                if ((sfe_out_res_id) == ((((18 as i32)) as u32))) {
                    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_wr_process_cmd\0".as_ptr()) as *const u8), (3503 as i32), ((b"No a SFE write res: 0x%x - skip dump\0".as_ptr()) as *const u8), (*(event_info)).res_id);
 };
}
 };
                    rc = (0 as i32);
                    break '__kf_sw_1;
                }
                rc = cam_sfe_bus_wr_print_dimensions(sfe_out_res_id, ((r#priv) as *mut cam_sfe_bus_wr_priv));
                break '__kf_sw_1;
            }
        },
        69 => '__kf_sw_1: {
            {
                bus_priv = ((r#priv) as *mut cam_sfe_bus_wr_priv);
                rc = cam_sfe_bus_mini_dump(bus_priv, cmd_args);
                break '__kf_sw_1;
            }
        },
        70 => '__kf_sw_1: {
            {
                bus_priv = ((r#priv) as *mut cam_sfe_bus_wr_priv);
                rc = cam_sfe_bus_wr_user_dump(bus_priv, cmd_args);
                break '__kf_sw_1;
            }
        },
        26 => '__kf_sw_1: {
            rc = cam_sfe_bus_wr_update_wm_config(cmd_args);
            break '__kf_sw_1;
        },
        44 => '__kf_sw_1: {
            {
                let mut sfe_bus_cap: *mut cam_isp_hw_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_cap);
                bus_priv = ((r#priv) as *mut cam_sfe_bus_wr_priv);
                sfe_bus_cap = ((cmd_args) as *mut cam_isp_hw_cap);
                (*(sfe_bus_cap)).max_out_res_type = (*(bus_priv)).max_out_res;
                (*(sfe_bus_cap)).num_wr_perf_counters = (*(((*(bus_priv)).common_data).common_reg)).num_perf_counters;
                rc = (0 as i32);
                break '__kf_sw_1;
            }
        },
        37 => '__kf_sw_1: {
            bus_priv = ((r#priv) as *mut cam_sfe_bus_wr_priv);
            done = ((cmd_args) as *mut cam_isp_hw_done_event_data);
            (*(done)).last_consumed_addr = cam_sfe_bus_get_last_consumed_addr(bus_priv, (*(done)).resource_handle);
            break '__kf_sw_1;
        },
        61 => '__kf_sw_1: {
            rc = cam_sfe_bus_wr_cache_config(r#priv, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        43 => '__kf_sw_1: {
            rc = cam_sfe_bus_wr_set_debug_cfg(r#priv, cmd_args);
            break '__kf_sw_1;
        },
        63 => '__kf_sw_1: {
            rc = cam_sfe_bus_wr_update_bw_limiter(r#priv, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        38 => '__kf_sw_1: {
            rc = cam_sfe_bus_wr_get_res_for_mid(((r#priv) as *mut cam_sfe_bus_wr_priv), cmd_args, arg_size);
            break '__kf_sw_1;
        },
        76 => '__kf_sw_1: {
            rc = cam_sfe_bus_wr_irq_inject(r#priv, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        77 => '__kf_sw_1: {
            rc = cam_sfe_bus_wr_dump_irq_desc(r#priv, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        83 => '__kf_sw_1: {
            {
                bus_priv = ((r#priv) as *mut cam_sfe_bus_wr_priv);
                rc = cam_sfe_bus_read_rst_perf_cntrs(bus_priv);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_sfe_bus_wr_process_cmd\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_process_cmd\0".as_ptr()) as *const u8), (3569 as i32), ((b"Invalid HW command type:%d\0".as_ptr()) as *const u8), cmd_type);
 };
 };
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 3576
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sfe_bus_wr_init(mut soc_info: *mut cam_hw_soc_info, mut hw_intf: *mut cam_hw_intf, mut bus_hw_info: *mut core::ffi::c_void, mut sfe_irq_controller: *mut core::ffi::c_void, mut sfe_bus: *mut *mut cam_sfe_bus) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut bus_priv: *mut cam_sfe_bus_wr_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_priv);
    let mut sfe_bus_local: *mut cam_sfe_bus = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus);
    let mut hw_info: *mut cam_sfe_bus_wr_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_hw_info);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_end: {
        '__lbl_free_bus_local: {
            '__lbl_free_bus_priv: {
                '__lbl_free_comp_grp: {
                    '__lbl_free_sfe_out: {
                        '__lbl_deinit_comp_grp: {
                            '__lbl_deinit_sfe_out: {
                                rc = (0 as i32);
                                bus_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_priv);
                                hw_info = ((bus_hw_info) as *mut cam_sfe_bus_wr_hw_info);
                                { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_wr_init\0".as_ptr()) as *const u8), (3588 as i32), ((b"Enter\0".as_ptr()) as *const u8));
 };
}
 };
                                if (((((!(!(soc_info).is_null()))) || ((!(!(hw_intf).is_null()))))) || ((!(!(bus_hw_info).is_null())))) {
                                    { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_init\0".as_ptr()) as *const u8), (3593 as i32), ((b"Inval_prms soc_info:%pK hw_intf:%pK hw_info%pK\0".as_ptr()) as *const u8), soc_info, hw_intf, bus_hw_info);
 };
                                    rc = ((22 as i32)).wrapping_neg();
                                    break '__lbl_end;
                                }
                                sfe_bus_local = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((128u64), (3264 as u32), ((b"cam_sfe_bus_wr_init\0".as_ptr()) as *const u8), (3598 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((128u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((128u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_sfe_bus);
                                if (!(!(sfe_bus_local).is_null())) {
                                    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_wr_init\0".as_ptr()) as *const u8), (3600 as i32), ((b"Failed to alloc for sfe_bus\0".as_ptr()) as *const u8));
 };
}
 };
                                    rc = ((12 as i32)).wrapping_neg();
                                    break '__lbl_end;
                                }
                                bus_priv = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((27600u64), (3264 as u32), ((b"cam_sfe_bus_wr_init\0".as_ptr()) as *const u8), (3606 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((27600u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((27600u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } } })) as *mut cam_sfe_bus_wr_priv);
                                if (!(!(bus_priv).is_null())) {
                                    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_wr_init\0".as_ptr()) as *const u8), (3608 as i32), ((b"Failed to alloc for sfe_bus_priv\0".as_ptr()) as *const u8));
 };
}
 };
                                    rc = ((12 as i32)).wrapping_neg();
                                    break '__lbl_free_bus_local;
                                }
                                (*(sfe_bus_local)).bus_priv = ((bus_priv) as *mut core::ffi::c_void);
                                (*(bus_priv)).num_client = (*(hw_info)).num_client;
                                (*(bus_priv)).num_out = (*(hw_info)).num_out;
                                (*(bus_priv)).max_out_res = (*(hw_info)).max_out_res;
                                (*(bus_priv)).num_comp_grp = (*(hw_info)).num_comp_grp;
                                (*(bus_priv)).top_irq_shift = (*(hw_info)).top_irq_shift;
                                ((*(bus_priv)).common_data).num_sec_out = (0 as u32);
                                ((*(bus_priv)).common_data).secure_mode = (0 as u32);
                                ((*(bus_priv)).common_data).core_index = (*(soc_info)).index;
                                ((*(bus_priv)).common_data).mem_base = (if (((!(!(soc_info).is_null()))) || ((((0 as u32)) >= ((*(soc_info)).num_reg_map)))) { (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void) } else { ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base });
                                ((*(bus_priv)).common_data).hw_intf = hw_intf;
                                ((*(bus_priv)).common_data).common_reg = (((&raw mut (*(hw_info)).common_reg)) as *mut cam_sfe_bus_reg_offset_common);
                                ((*(bus_priv)).common_data).line_done_cfg = (*(hw_info)).line_done_cfg;
                                ((*(bus_priv)).common_data).pack_align_shift = (*(hw_info)).pack_align_shift;
                                ((*(bus_priv)).common_data).max_bw_counter_limit = (*(hw_info)).max_bw_counter_limit;
                                ((*(bus_priv)).common_data).err_irq_subscribe = ((0 as i32)) != 0;
                                ((*(bus_priv)).common_data).sfe_irq_controller = sfe_irq_controller;
                                ((*(bus_priv)).common_data).irq_err_mask = (*(hw_info)).irq_err_mask;
                                ((*(bus_priv)).common_data).sys_cache_default_cfg = (*(hw_info)).sys_cache_default_val;
                                ((*(bus_priv)).common_data).soc_info = soc_info;
                                (*(bus_priv)).constraint_error_info = (*(hw_info)).constraint_error_info;
                                (*(bus_priv)).sfe_out_hw_info = (((&raw mut (*(hw_info)).sfe_out_hw_info)) as *mut cam_sfe_bus_sfe_out_hw_info);
                                (*(bus_priv)).bus_wr_hw_info = hw_info;
                                rc = cam_cpas_get_cpas_hw_version((((&raw mut ((*(bus_priv)).common_data).hw_version)) as *mut u32));
                                if (rc) != 0 {
                                    { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_init\0".as_ptr()) as *const u8), (3639 as i32), ((b"Failed to get hw_version rc:%d\0".as_ptr()) as *const u8), rc);
 };
                                    break '__lbl_free_bus_priv;
                                }
                                (*(bus_priv)).comp_grp = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((((152u64)).wrapping_mul((((*(bus_priv)).num_comp_grp) as u64))), (3264 as u32), ((b"cam_sfe_bus_wr_init\0".as_ptr()) as *const u8), (3644 as i32)) } else { { { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = __kvmalloc_node_noprof((((152u64)).wrapping_mul((((*(bus_priv)).num_comp_grp) as u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__3 = __kvmalloc_node_noprof((((152u64)).wrapping_mul((((*(bus_priv)).num_comp_grp) as u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__3 } } })) as *mut cam_isp_resource_node);
                                if (!(!((*(bus_priv)).comp_grp).is_null())) {
                                    { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_init\0".as_ptr()) as *const u8), (3646 as i32), ((b"Failed to alloc for bus comp groups\0".as_ptr()) as *const u8));
 };
                                    rc = ((12 as i32)).wrapping_neg();
                                    break '__lbl_free_bus_priv;
                                }
                                (*(bus_priv)).sfe_out = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((2736 as u64), (3264 as u32), ((b"cam_sfe_bus_wr_init\0".as_ptr()) as *const u8), (3652 as i32)) } else { { { let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__5 = __kvmalloc_node_noprof((2736 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__5 = __kvmalloc_node_noprof((2736 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__5 } } })) as *mut cam_isp_resource_node);
                                if (!(!((*(bus_priv)).sfe_out).is_null())) {
                                    { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_init\0".as_ptr()) as *const u8), (3654 as i32), ((b"Failed to alloc for bus out res\0".as_ptr()) as *const u8));
 };
                                    rc = ((12 as i32)).wrapping_neg();
                                    break '__lbl_free_comp_grp;
                                }
                                {
                                    __mutex_init((((&raw mut ((*(bus_priv)).common_data).bus_mutex)) as *mut mutex), ((b"&bus_priv->common_data.bus_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                                }
                                rc = cam_irq_controller_init((((&raw const (drv_name))) as *const u8), ((*(bus_priv)).common_data).mem_base, (((&raw mut ((*(hw_info)).common_reg).irq_reg_info)) as *mut cam_irq_controller_reg_info), (((&raw mut ((*(bus_priv)).common_data).bus_irq_controller)) as *mut *mut core::ffi::c_void));
                                if (rc) != 0 {
                                    { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_init\0".as_ptr()) as *const u8), (3665 as i32), ((b"Init bus_irq_controller failed\0".as_ptr()) as *const u8));
 };
                                    break '__lbl_free_sfe_out;
                                }
                                {
                                    i = (0 as i32);
                                    let mut __kf_first_1: bool = true;
                                    '__kf_loop_1: loop {
                                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                        if !(((((i) as u32)) < ((*(bus_priv)).num_comp_grp))) { break '__kf_loop_1; }
                                        rc = cam_sfe_bus_wr_init_comp_grp(((i) as u32), soc_info, bus_priv, ((bus_hw_info) as *mut cam_sfe_bus_wr_hw_info), (((((*(bus_priv)).comp_grp).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node));
                                        if ((rc) < ((0 as i32))) {
                                            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_init\0".as_ptr()) as *const u8), (3676 as i32), ((b"SFE:%d init comp_grp:%d failed rc:%d\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, i, rc);
 };
                                            break '__lbl_deinit_comp_grp;
                                        }
                                    }
                                }
                                {
                                    i = (0 as i32);
                                    let mut __kf_first_2: bool = true;
                                    '__kf_loop_2: loop {
                                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                        if !(((((i) as u32)) < ((*(bus_priv)).num_out))) { break '__kf_loop_2; }
                                        rc = cam_sfe_bus_init_sfe_out_resource(((i) as u32), bus_priv, ((bus_hw_info) as *mut cam_sfe_bus_wr_hw_info));
                                        if ((rc) < ((0 as i32))) {
                                            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_init\0".as_ptr()) as *const u8), (3687 as i32), ((b"SFE:%d init out_type:0x%X failed rc:%d\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, i, rc);
 };
                                            break '__lbl_deinit_sfe_out;
                                        }
                                    }
                                }
                                {
                                    spinlock_check((((&raw mut ((*(bus_priv)).common_data).spin_lock)) as *mut spinlock));
                                    (*((((&raw mut ((*(bus_priv)).common_data).spin_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                                }
                                INIT_LIST_HEAD((((&raw mut ((*(bus_priv)).common_data).free_payload_list)) as *mut list_head));
                                {
                                    i = (0 as i32);
                                    let mut __kf_first_3: bool = true;
                                    '__kf_loop_3: loop {
                                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                        if !(((i) < ((256 as i32)))) { break '__kf_loop_3; }
                                        INIT_LIST_HEAD((((&raw mut ((*((((&raw mut ((*(bus_priv)).common_data).evt_payload)) as *mut cam_sfe_bus_wr_irq_evt_payload)).wrapping_offset((i) as isize))).list)) as *mut list_head));
                                        list_add_tail((((&raw mut ((*((((&raw mut ((*(bus_priv)).common_data).evt_payload)) as *mut cam_sfe_bus_wr_irq_evt_payload)).wrapping_offset((i) as isize))).list)) as *mut list_head), (((&raw mut ((*(bus_priv)).common_data).free_payload_list)) as *mut list_head));
                                    }
                                }
                                ((*(sfe_bus_local)).hw_ops).reserve = Some(cam_sfe_bus_acquire_sfe_out);
                                ((*(sfe_bus_local)).hw_ops).release = Some(cam_sfe_bus_release_sfe_out);
                                ((*(sfe_bus_local)).hw_ops).start = Some(cam_sfe_bus_wr_start_hw);
                                ((*(sfe_bus_local)).hw_ops).stop = Some(cam_sfe_bus_wr_stop_hw);
                                ((*(sfe_bus_local)).hw_ops).init = Some(cam_sfe_bus_wr_init_hw);
                                ((*(sfe_bus_local)).hw_ops).deinit = Some(cam_sfe_bus_wr_deinit_hw);
                                (*(sfe_bus_local)).top_half_handler = (Option::<unsafe extern "C" fn(u32, *mut cam_irq_th_payload) -> i32>::None);
                                (*(sfe_bus_local)).bottom_half_handler = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>::None);
                                ((*(sfe_bus_local)).hw_ops).process_cmd = Some(cam_sfe_bus_wr_process_cmd);
                                (*(bus_priv)).bus_irq_handle = (0 as i32);
                                ((*(bus_priv)).common_data).sfe_debug_cfg = (0 as u32);
                                (*(sfe_bus)) = sfe_bus_local;
                                { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_wr_init\0".as_ptr()) as *const u8), (3714 as i32), ((b"Exit\0".as_ptr()) as *const u8));
 };
}
 };
                                return rc;
                            } // label: deinit_sfe_out
                            {
                                { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __nv };
                                let mut __kf_first_4: bool = true;
                                '__kf_loop_4: loop {
                                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                                    if !(((i) >= ((0 as i32)))) { break '__kf_loop_4; }
                                    cam_sfe_bus_deinit_sfe_out_resource((((((*(bus_priv)).sfe_out).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node));
                                }
                            }
                        } // label: deinit_comp_grp
                        if ((i) < ((0 as i32))) {
                            i = (((*(bus_priv)).num_comp_grp) as i32);
                        }
                        {
                            { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __nv };
                            let mut __kf_first_5: bool = true;
                            '__kf_loop_5: loop {
                                if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                                if !(((i) >= ((0 as i32)))) { break '__kf_loop_5; }
                                cam_sfe_bus_deinit_comp_grp((((((*(bus_priv)).comp_grp).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node));
                            }
                        }
                    } // label: free_sfe_out
                    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(bus_priv)).sfe_out) as *const core::ffi::c_void)); } } else { { kvfree((((*(bus_priv)).sfe_out) as *const core::ffi::c_void)); } });
                } // label: free_comp_grp
                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(bus_priv)).comp_grp) as *const core::ffi::c_void)); } } else { { kvfree((((*(bus_priv)).comp_grp) as *const core::ffi::c_void)); } });
            } // label: free_bus_priv
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(sfe_bus_local)).bus_priv) as *const core::ffi::c_void)); } } else { { kvfree((((*(sfe_bus_local)).bus_priv) as *const core::ffi::c_void)); } });
        } // label: free_bus_local
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((sfe_bus_local) as *const core::ffi::c_void)); } } else { { kvfree(((sfe_bus_local) as *const core::ffi::c_void)); } });
    } // label: end
    return rc;
    0 as i32
}

// source line 3743
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sfe_bus_wr_deinit(mut sfe_bus: *mut *mut cam_sfe_bus) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut bus_priv: *mut cam_sfe_bus_wr_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_priv);
    let mut sfe_bus_local: *mut cam_sfe_bus = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus);
    let mut flags: u64 = 0 as u64;
    '__lbl_free_bus_local: {
        rc = (0 as i32);
        bus_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_wr_priv);
        if (((!(!(sfe_bus).is_null()))) || ((!(!((*(sfe_bus))).is_null())))) {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_deinit\0".as_ptr()) as *const u8), (3752 as i32), ((b"Invalid input\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        sfe_bus_local = (*(sfe_bus));
        bus_priv = (((*(sfe_bus_local)).bus_priv) as *mut cam_sfe_bus_wr_priv);
        if (!(!(bus_priv).is_null())) {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_deinit\0".as_ptr()) as *const u8), (3759 as i32), ((b"bus_priv is NULL\0".as_ptr()) as *const u8));
 };
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_free_bus_local;
        }
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut ((*(bus_priv)).common_data).spin_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        INIT_LIST_HEAD((((&raw mut ((*(bus_priv)).common_data).free_payload_list)) as *mut list_head));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((256 as i32)))) { break '__kf_loop_1; }
                INIT_LIST_HEAD((((&raw mut ((*((((&raw mut ((*(bus_priv)).common_data).evt_payload)) as *mut cam_sfe_bus_wr_irq_evt_payload)).wrapping_offset((i) as isize))).list)) as *mut list_head));
            }
        }
        ((*(bus_priv)).common_data).err_irq_subscribe = ((0 as i32)) != 0;
        spin_unlock_irqrestore((((&raw mut ((*(bus_priv)).common_data).spin_lock)) as *mut spinlock), flags);
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(bus_priv)).num_comp_grp))) { break '__kf_loop_2; }
                rc = cam_sfe_bus_deinit_comp_grp((((((*(bus_priv)).comp_grp).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node));
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_deinit\0".as_ptr()) as *const u8), (3776 as i32), ((b"SFE:%d deinit comp_grp:%d failed rc:%d\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, i, rc);
 };
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(bus_priv)).num_out))) { break '__kf_loop_3; }
                rc = cam_sfe_bus_deinit_sfe_out_resource((((((*(bus_priv)).sfe_out).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node));
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_wr_deinit\0".as_ptr()) as *const u8), (3785 as i32), ((b"SFE:%d deinit out_type:0x%X failed rc:%d\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, i, rc);
 };
                }
            }
        }
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(bus_priv)).comp_grp) as *const core::ffi::c_void)); } } else { { kvfree((((*(bus_priv)).comp_grp) as *const core::ffi::c_void)); } });
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(bus_priv)).sfe_out) as *const core::ffi::c_void)); } } else { { kvfree((((*(bus_priv)).sfe_out) as *const core::ffi::c_void)); } });
        mutex_destroy((((&raw mut ((*(bus_priv)).common_data).bus_mutex)) as *mut mutex));
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(sfe_bus_local)).bus_priv) as *const core::ffi::c_void)); } } else { { kvfree((((*(sfe_bus_local)).bus_priv) as *const core::ffi::c_void)); } });
    } // label: free_bus_local
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((sfe_bus_local) as *const core::ffi::c_void)); } } else { { kvfree(((sfe_bus_local) as *const core::ffi::c_void)); } });
    (*(sfe_bus)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus);
    return rc;
    0 as i32
}

