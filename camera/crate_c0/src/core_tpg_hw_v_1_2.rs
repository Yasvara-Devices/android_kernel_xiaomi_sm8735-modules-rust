// ===========================================================================
// LAYER 1: Module Core Logic — tpg_hw_v_1_2
// Source: qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_tpg/tpg_hw/tpg_hw_v_1_2/tpg_hw_v_1_2.c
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
    pub static mut cam_tpg102_reg: cam_tpg_ver_1_2_reg_offset = unsafe { { let mut __init: cam_tpg_ver_1_2_reg_offset = core::mem::zeroed();
__init.tpg_hw_version = (0 as u32);
__init.tpg_hw_status = (((4 as i32)) as u32);
__init.tpg_module_cfg = (((96 as i32)) as u32);
__init.tpg_cfg0 = (((104 as i32)) as u32);
__init.tpg_cfg1 = (((108 as i32)) as u32);
__init.tpg_cfg2 = (((112 as i32)) as u32);
__init.tpg_cfg3 = (((116 as i32)) as u32);
__init.tpg_spare = (((508 as i32)) as u32);
__init.major_version = (((1 as i32)) as u32);
__init.minor_version = (0 as u32);
__init.version_incr = (((2 as i32)) as u32);
__init.tpg_en_shift = (0 as u32);
__init.tpg_hbi_shift = (((20 as i32)) as u32);
__init.tpg_dt_shift = (((11 as i32)) as u32);
__init.tpg_rotate_period_shift = (((5 as i32)) as u32);
__init.tpg_split_en_shift = (((4 as i32)) as u32);
__init.top_mux_reg_offset = (((144 as i32)) as u32);
__init.tpg_mux_sel_tpg_0_shift = (0 as u32);
__init.tpg_mux_sel_tpg_1_shift = (((8 as i32)) as u32);
__init } };
}
use __globals::cam_tpg102_reg;

// source line 40
unsafe extern "C" fn configure_global_configs(mut hw: *mut tpg_hw, mut num_vcs: i32, mut configs: *mut tpg_global_config_t) -> i32 {
    let mut val: u32 = 0 as u32;
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut tpg_reg: *mut cam_tpg_ver_1_2_reg_offset = (((&raw mut (cam_tpg102_reg))) as *mut cam_tpg_ver_1_2_reg_offset);
    if (!(!(hw).is_null())) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"configure_global_configs\0".as_ptr()) as *const u8), (50 as i32), ((b"invalid params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    soc_info = (*(hw)).soc_info;
    if ((num_vcs) <= ((0 as i32))) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"configure_global_configs\0".as_ptr()) as *const u8), (56 as i32), ((b"Invalid vc count\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    val = (((1048575 as i32)) as u32);
    cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_cfg3) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"configure_global_configs\0".as_ptr()) as *const u8), (64 as i32), ((b"TPG[%d] cfg3=0x%x\0".as_ptr()) as *const u8), (*(hw)).hw_idx, val);
 };
}
 };
    val = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((1 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).top_mux_reg_offset) as isize) as *mut core::ffi::c_void));
    if (((*(hw)).hw_idx) == ((((13 as i32)) as u32))) {
        { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((*(tpg_reg)).tpg_mux_sel_tpg_0_shift) as u32))) as u32))); val = __nv; __nv };
    } else {
        if (((*(hw)).hw_idx) == ((((14 as i32)) as u32))) {
            { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((*(tpg_reg)).tpg_mux_sel_tpg_1_shift) as u32))) as u32))); val = __nv; __nv };
        }
    }
    cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((1 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).top_mux_reg_offset) as isize) as *mut core::ffi::c_void));
    { cam_print_log((3 as i32), (33 as i32), (3 as i32), ((b"configure_global_configs\0".as_ptr()) as *const u8), (77 as i32), ((b"TPG[%d] Set CPAS top mux: 0x%x\0".as_ptr()) as *const u8), (*(hw)).hw_idx, val);
 };
    val = (((((1 as i32)) << (((*(tpg_reg)).tpg_en_shift) as u32))) as u32);
    cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_module_cfg) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"configure_global_configs\0".as_ptr()) as *const u8), (81 as i32), ((b"TPG[%d] tpg_module_cfg=0x%x\0".as_ptr()) as *const u8), (*(hw)).hw_idx, val);
 };
}
 };
    return (0 as i32);
}

// source line 86
unsafe extern "C" fn configure_dt(mut hw: *mut tpg_hw, mut vc_slot: u32, mut dt_slot: u32, mut stream: *mut tpg_stream_config_t) -> i32 {
    let mut val: u32 = 0 as u32;
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut tpg_reg: *mut cam_tpg_ver_1_2_reg_offset = (((&raw mut (cam_tpg102_reg))) as *mut cam_tpg_ver_1_2_reg_offset);
    if (!(!(hw).is_null())) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"configure_dt\0".as_ptr()) as *const u8), (96 as i32), ((b"invalid params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    soc_info = (*(hw)).soc_info;
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"configure_dt\0".as_ptr()) as *const u8), (105 as i32), ((b"TPG[%d] slot(%d,%d) <= dt:%d\0".as_ptr()) as *const u8), (*(hw)).hw_idx, vc_slot, dt_slot, ((core::ptr::read_unaligned(((&raw mut (*(stream)).dt)) as *const u16)) as i32));
 };
}
 };
    val = ((((((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(stream)).stream_dimension)) as *mut stream_dimension)).width)) as *const u32)) & ((((65535 as i32)) as u32)))) << (((16 as i32)) as u32))) | (((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(stream)).stream_dimension)) as *mut stream_dimension)).height)) as *const u32)) & ((((65535 as i32)) as u32)))));
    cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_cfg0) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"configure_dt\0".as_ptr()) as *const u8), (112 as i32), ((b"TPG[%d] cfg0=0x%x\0".as_ptr()) as *const u8), (*(hw)).hw_idx, val);
 };
}
 };
    val = ((((((core::ptr::read_unaligned(((&raw mut (*(stream)).dt)) as *const u16)) as i32)) << (((*(tpg_reg)).tpg_dt_shift) as u32))) as u32);
    cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_cfg2) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"configure_dt\0".as_ptr()) as *const u8), (119 as i32), ((b"TPG[%d] cfg2=0x%x\0".as_ptr()) as *const u8), (*(hw)).hw_idx, val);
 };
}
 };
    return (0 as i32);
}

// source line 124
unsafe extern "C" fn configure_vc(mut hw: *mut tpg_hw, mut vc_slot: u32, mut num_dts: i32, mut stream: *mut tpg_stream_config_t) -> i32 {
    let mut val: u32 = (0 as u32);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut tpg_reg: *mut cam_tpg_ver_1_2_reg_offset = (((&raw mut (cam_tpg102_reg))) as *mut cam_tpg_ver_1_2_reg_offset);
    if (!(!(hw).is_null())) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"configure_vc\0".as_ptr()) as *const u8), (134 as i32), ((b"invalid params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    soc_info = (*(hw)).soc_info;
    if ((core::ptr::read_unaligned(((&raw mut (*(stream)).cb_mode)) as *const u32)) == ((((2 as i32)) as u32))) {
        { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((*(tpg_reg)).tpg_split_en_shift) as u32))) as u32))); val = __nv; __nv };
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"configure_vc\0".as_ptr()) as *const u8), (142 as i32), ((b"TPG[%d] period: %d\0".as_ptr()) as *const u8), (*(hw)).hw_idx, core::ptr::read_unaligned(((&raw mut (*(stream)).rotate_period)) as *const u32));
 };
}
 };
    { let __old = val; let __nv = (__old | (((((core::ptr::read_unaligned(((&raw mut (*(stream)).rotate_period)) as *const u32)) & ((((63 as i32)) as u32)))) << (((*(tpg_reg)).tpg_rotate_period_shift) as u32)))); val = __nv; __nv };
    cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_cfg2) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"configure_vc\0".as_ptr()) as *const u8), (148 as i32), ((b"TPG[%d] cfg2=0x%x\0".as_ptr()) as *const u8), (*(hw)).hw_idx, val);
 };
}
 };
    val = ((((core::ptr::read_unaligned(((&raw mut (*(stream)).hbi)) as *const u32)) << (((*(tpg_reg)).tpg_hbi_shift) as u32))) | (core::ptr::read_unaligned(((&raw mut (*(stream)).vbi)) as *const u32)));
    cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_cfg1) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"configure_vc\0".as_ptr()) as *const u8), (154 as i32), ((b"TPG[%d] cfg1=0x%x\0".as_ptr()) as *const u8), (*(hw)).hw_idx, val);
 };
}
 };
    return (0 as i32);
}

// source line 159
unsafe extern "C" fn tpg_hw_v_1_2_reset(mut hw: *mut tpg_hw, mut data: *mut core::ffi::c_void) -> i32 {
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut val: u32 = 0 as u32;
    let mut tpg_reg: *mut cam_tpg_ver_1_2_reg_offset = (((&raw mut (cam_tpg102_reg))) as *mut cam_tpg_ver_1_2_reg_offset);
    if (!(!(hw).is_null())) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_v_1_2_reset\0".as_ptr()) as *const u8), (166 as i32), ((b"invalid params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    soc_info = (*(hw)).soc_info;
    cam_io_w_mb((0 as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_module_cfg) as isize) as *mut core::ffi::c_void));
    val = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_hw_version) as isize) as *mut core::ffi::c_void));
    { cam_print_log((3 as i32), (33 as i32), (3 as i32), ((b"tpg_hw_v_1_2_reset\0".as_ptr()) as *const u8), (179 as i32), ((b"TPG[%d] TPG HW version: 0x%x started\0".as_ptr()) as *const u8), (*(hw)).hw_idx, val);
 };
    return (0 as i32);
}

// source line 183
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tpg_hw_v_1_2_process_cmd(mut hw: *mut tpg_hw, mut cmd: u32, mut arg: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    if ((hw) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_hw))) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_v_1_2_process_cmd\0".as_ptr()) as *const u8), (190 as i32), ((b"invalid argument\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"tpg_hw_v_1_2_process_cmd\0".as_ptr()) as *const u8), (194 as i32), ((b"TPG[%d] Cmd opcode:0x%x\0".as_ptr()) as *const u8), (*(hw)).hw_idx, cmd);
 };
}
 };
    match ((cmd) as i128) {
        16385 => '__kf_sw_1: {
            {
                let mut vc_config: *mut vc_config_args = ((arg) as *mut vc_config_args);
                if ((vc_config) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut vc_config_args))) {
                    { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_v_1_2_process_cmd\0".as_ptr()) as *const u8), (202 as i32), ((b"invalid argument\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                rc = configure_vc(hw, (*(vc_config)).vc_slot, (((*(vc_config)).num_dts) as i32), (*(vc_config)).stream);
            }
            break '__kf_sw_1;
        },
        16386 => '__kf_sw_1: {
            {
                let mut dt_config: *mut dt_config_args = ((arg) as *mut dt_config_args);
                if ((dt_config) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dt_config_args))) {
                    { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_v_1_2_process_cmd\0".as_ptr()) as *const u8), (217 as i32), ((b"invalid argument\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                rc = configure_dt(hw, (*(dt_config)).vc_slot, (*(dt_config)).dt_slot, (*(dt_config)).stream);
            }
            break '__kf_sw_1;
        },
        16384 => '__kf_sw_1: {
            {
                let mut global_args: *mut global_config_args = ((arg) as *mut global_config_args);
                rc = configure_global_configs(hw, (((*(global_args)).num_vcs) as i32), (*(global_args)).globalconfig);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_v_1_2_process_cmd\0".as_ptr()) as *const u8), (236 as i32), ((b"invalid argument\0".as_ptr()) as *const u8));
 };
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 242
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tpg_hw_v_1_2_start(mut hw: *mut tpg_hw, mut data: *mut core::ffi::c_void) -> i32 {
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"tpg_hw_v_1_2_start\0".as_ptr()) as *const u8), (244 as i32), ((b"TPG V1.2 HWL start\0".as_ptr()) as *const u8));
 };
}
 };
    return (0 as i32);
}

// source line 248
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tpg_hw_v_1_2_stop(mut hw: *mut tpg_hw, mut data: *mut core::ffi::c_void) -> i32 {
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"tpg_hw_v_1_2_stop\0".as_ptr()) as *const u8), (250 as i32), ((b"TPG V1.2 HWL stop\0".as_ptr()) as *const u8));
 };
}
 };
    tpg_hw_v_1_2_reset(hw, data);
    return (0 as i32);
}

// source line 255
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tpg_hw_v_1_2_dump_status(mut hw: *mut tpg_hw, mut data: *mut core::ffi::c_void) -> i32 {
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut val: u32 = 0 as u32;
    let mut tpg_reg: *mut cam_tpg_ver_1_2_reg_offset = (((&raw mut (cam_tpg102_reg))) as *mut cam_tpg_ver_1_2_reg_offset);
    if (!(!(hw).is_null())) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_v_1_2_dump_status\0".as_ptr()) as *const u8), (262 as i32), ((b"invalid params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    soc_info = (*(hw)).soc_info;
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"tpg_hw_v_1_2_dump_status\0".as_ptr()) as *const u8), (267 as i32), ((b"TPG V1.2 HWL status dump\0".as_ptr()) as *const u8));
 };
}
 };
    val = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_hw_status) as isize) as *mut core::ffi::c_void));
    { cam_print_log((3 as i32), (33 as i32), (3 as i32), ((b"tpg_hw_v_1_2_dump_status\0".as_ptr()) as *const u8), (272 as i32), ((b"TPG[%d] TPG HW status: 0x%x started\0".as_ptr()) as *const u8), (*(hw)).hw_idx, val);
 };
    return (0 as i32);
}

// source line 277
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tpg_hw_v_1_2_init(mut hw: *mut tpg_hw, mut data: *mut core::ffi::c_void) -> i32 {
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"tpg_hw_v_1_2_init\0".as_ptr()) as *const u8), (279 as i32), ((b"TPG V1.2 HWL init\0".as_ptr()) as *const u8));
 };
}
 };
    tpg_hw_v_1_2_reset(hw, data);
    return (0 as i32);
}

