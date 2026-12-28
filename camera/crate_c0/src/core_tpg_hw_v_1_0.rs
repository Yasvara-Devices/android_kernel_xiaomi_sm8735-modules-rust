// ===========================================================================
// LAYER 1: Module Core Logic — tpg_hw_v_1_0
// Source: qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_tpg/tpg_hw/tpg_hw_v_1_0/tpg_hw_v_1_0.c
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
    pub static mut cam_tpg101_reg: cam_tpg_ver1_reg_offset = unsafe { { let mut __init: cam_tpg_ver1_reg_offset = core::mem::zeroed();
__init.tpg_hw_version = (0 as u32);
__init.tpg_hw_status = (((4 as i32)) as u32);
__init.tpg_ctrl = (((96 as i32)) as u32);
__init.tpg_vc_cfg0 = (((100 as i32)) as u32);
__init.tpg_vc_cfg1 = (((104 as i32)) as u32);
__init.tpg_lfsr_seed = (((108 as i32)) as u32);
__init.tpg_dt_0_cfg_0 = (((112 as i32)) as u32);
__init.tpg_dt_1_cfg_0 = (((116 as i32)) as u32);
__init.tpg_dt_2_cfg_0 = (((120 as i32)) as u32);
__init.tpg_dt_3_cfg_0 = (((124 as i32)) as u32);
__init.tpg_dt_0_cfg_1 = (((128 as i32)) as u32);
__init.tpg_dt_1_cfg_1 = (((132 as i32)) as u32);
__init.tpg_dt_2_cfg_1 = (((136 as i32)) as u32);
__init.tpg_dt_3_cfg_1 = (((140 as i32)) as u32);
__init.tpg_dt_0_cfg_2 = (((144 as i32)) as u32);
__init.tpg_dt_1_cfg_2 = (((148 as i32)) as u32);
__init.tpg_dt_2_cfg_2 = (((152 as i32)) as u32);
__init.tpg_dt_3_cfg_2 = (((156 as i32)) as u32);
__init.tpg_color_bar_cfg = (((160 as i32)) as u32);
__init.tpg_common_gen_cfg = (((164 as i32)) as u32);
__init.tpg_vbi_cfg = (((168 as i32)) as u32);
__init.tpg_test_bus_crtl = (((248 as i32)) as u32);
__init.tpg_spare = (((252 as i32)) as u32);
__init.major_version = (((1 as i32)) as u32);
__init.minor_version = (0 as u32);
__init.version_incr = (0 as u32);
__init.tpg_en_shift_val = (0 as u32);
__init.tpg_phy_sel_shift_val = (((3 as i32)) as u32);
__init.tpg_num_active_lines_shift = (((4 as i32)) as u32);
__init.tpg_fe_pkt_en_shift = (((2 as i32)) as u32);
__init.tpg_fs_pkt_en_shift = (((1 as i32)) as u32);
__init.tpg_line_interleaving_mode_shift = (((10 as i32)) as u32);
__init.tpg_num_dts_shift_val = (((8 as i32)) as u32);
__init.tpg_v_blank_cnt_shift = (((12 as i32)) as u32);
__init.tpg_dt_encode_format_shift = (((16 as i32)) as u32);
__init.tpg_payload_mode_color = (((8 as i32)) as u32);
__init.tpg_split_en_shift = (((5 as i32)) as u32);
__init.top_mux_reg_offset = (((28 as i32)) as u32);
__init } };
}
use __globals::cam_tpg101_reg;

// source line 60
unsafe extern "C" fn configure_global_configs(mut hw: *mut tpg_hw, mut configs: *mut tpg_global_config_t) -> i32 {
    let mut val: u32 = 0 as u32;
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut tpg_reg: *mut cam_tpg_ver1_reg_offset = (((&raw mut (cam_tpg101_reg))) as *mut cam_tpg_ver1_reg_offset);
    if ((hw) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_hw))) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"configure_global_configs\0".as_ptr()) as *const u8), (68 as i32), ((b"invalid argument\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    soc_info = (*(hw)).soc_info;
    val = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((1 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).top_mux_reg_offset) as isize) as *mut core::ffi::c_void));
    { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((*(hw)).hw_idx) as u32))) as u32))); val = __nv; __nv };
    cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((1 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).top_mux_reg_offset) as isize) as *mut core::ffi::c_void));
    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"configure_global_configs\0".as_ptr()) as *const u8), (80 as i32), ((b"TPG:%d Set top Mux: 0x%x\0".as_ptr()) as *const u8), (*(hw)).hw_idx, val);
 };
    val = (((((((((((((3 as i32)) << (((*(tpg_reg)).tpg_num_active_lines_shift) as u32))) | ((((1 as i32)) << (((*(tpg_reg)).tpg_fe_pkt_en_shift) as u32))))) | ((((1 as i32)) << (((*(tpg_reg)).tpg_fs_pkt_en_shift) as u32))))) | ((((0 as i32)) << (((*(tpg_reg)).tpg_phy_sel_shift_val) as u32))))) | ((((1 as i32)) << (((*(tpg_reg)).tpg_en_shift_val) as u32))))) as u32);
    cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_ctrl) as isize) as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 93
unsafe extern "C" fn get_tpg_encode_format(mut sw_encode_format: i32) -> i32 {
    match ((sw_encode_format) as i128) {
        8 => '__kf_sw_1: {
            return (1 as i32);
        },
        10 => '__kf_sw_1: {
            return (2 as i32);
        },
        12 => '__kf_sw_1: {
            return (3 as i32);
        },
        14 => '__kf_sw_1: {
            return (4 as i32);
        },
        16 => '__kf_sw_1: {
            return (5 as i32);
        },
        _ => {}
    }
    return (1 as i32);
}

// source line 110
unsafe extern "C" fn configure_dt(mut hw: *mut tpg_hw, mut vc_slot: u32, mut dt_slot: u32, mut stream: *mut tpg_stream_config_t) -> i32 {
    let mut val: u32 = 0 as u32;
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut tpg_reg: *mut cam_tpg_ver1_reg_offset = (((&raw mut (cam_tpg101_reg))) as *mut cam_tpg_ver1_reg_offset);
    if ((hw) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_hw))) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"configure_dt\0".as_ptr()) as *const u8), (121 as i32), ((b"invalid argument\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    soc_info = (*(hw)).soc_info;
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"configure_dt\0".as_ptr()) as *const u8), (130 as i32), ((b"TPG[%d] slot(%d,%d) <= dt:%d\0".as_ptr()) as *const u8), (*(hw)).hw_idx, vc_slot, dt_slot, ((core::ptr::read_unaligned(((&raw mut (*(stream)).dt)) as *const u16)) as i32));
 };
}
 };
    val = ((((((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(stream)).stream_dimension)) as *mut stream_dimension)).width)) as *const u32)) & ((((65535 as i32)) as u32)))) << (((16 as i32)) as u32))) | (((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(stream)).stream_dimension)) as *mut stream_dimension)).height)) as *const u32)) & ((((16383 as i32)) as u32)))));
    cam_io_w_mb(val, ((((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_dt_0_cfg_0) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((((((16 as i32)) as u32)).wrapping_mul(dt_slot))) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb(((core::ptr::read_unaligned(((&raw mut (*(stream)).dt)) as *const u16)) as u32), ((((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_dt_0_cfg_1) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((((((16 as i32)) as u32)).wrapping_mul(dt_slot))) as isize) as *mut core::ffi::c_void));
    val = ((((((((get_tpg_encode_format(((core::ptr::read_unaligned(((&raw mut (*(stream)).pixel_depth)) as *const u8)) as i32))) & ((15 as i32)))) << (((*(tpg_reg)).tpg_dt_encode_format_shift) as u32))) as u32)) | ((*(tpg_reg)).tpg_payload_mode_color));
    cam_io_w_mb(val, ((((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_dt_0_cfg_2) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((((((16 as i32)) as u32)).wrapping_mul(dt_slot))) as isize) as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 153
unsafe extern "C" fn configure_vc(mut hw: *mut tpg_hw, mut vc_slot: u32, mut num_dts: i32, mut stream: *mut tpg_stream_config_t) -> i32 {
    let mut val: u32 = (0 as u32);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut tpg_reg: *mut cam_tpg_ver1_reg_offset = (((&raw mut (cam_tpg101_reg))) as *mut cam_tpg_ver1_reg_offset);
    if ((hw) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_hw))) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"configure_vc\0".as_ptr()) as *const u8), (164 as i32), ((b"invalid argument\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    soc_info = (*(hw)).soc_info;
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"configure_vc\0".as_ptr()) as *const u8), (170 as i32), ((b"Configureing vc : %d at the slot : %d num_dts=%d\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(stream)).vc)) as *const u16)) as i32), vc_slot, num_dts);
 };
}
 };
    val = ((((((((num_dts).wrapping_sub((1 as i32)))) << (((*(tpg_reg)).tpg_num_dts_shift_val) as u32))) | (((core::ptr::read_unaligned(((&raw mut (*(stream)).vc)) as *const u16)) as i32)))) as u32);
    cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_vc_cfg0) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb(core::ptr::read_unaligned(((&raw mut (*(stream)).hbi)) as *const u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_vc_cfg1) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((0 as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_common_gen_cfg) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb(core::ptr::read_unaligned(((&raw mut (*(stream)).vbi)) as *const u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_vbi_cfg) as isize) as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 187
unsafe extern "C" fn tpg_hw_v_1_0_reset(mut hw: *mut tpg_hw, mut data: *mut core::ffi::c_void) -> i32 {
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut val: u32 = 0 as u32;
    let mut tpg_reg: *mut cam_tpg_ver1_reg_offset = (((&raw mut (cam_tpg101_reg))) as *mut cam_tpg_ver1_reg_offset);
    if ((hw) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_hw))) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_v_1_0_reset\0".as_ptr()) as *const u8), (193 as i32), ((b"invalid argument\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    soc_info = (*(hw)).soc_info;
    cam_io_w_mb((0 as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_ctrl) as isize) as *mut core::ffi::c_void));
    val = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((1 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).top_mux_reg_offset) as isize) as *mut core::ffi::c_void));
    { let __old = val; let __nv = (__old & ((((!((((1 as i32)) << (((*(hw)).hw_idx) as u32))))) as u32))); val = __nv; __nv };
    cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((1 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).top_mux_reg_offset) as isize) as *mut core::ffi::c_void));
    { cam_print_log((3 as i32), (33 as i32), (3 as i32), ((b"tpg_hw_v_1_0_reset\0".as_ptr()) as *const u8), (209 as i32), ((b"TPG:%d Reset Top Mux: 0x%x\0".as_ptr()) as *const u8), (*(hw)).hw_idx, val);
 };
    return (0 as i32);
}

// source line 214
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tpg_hw_v_1_0_process_cmd(mut hw: *mut tpg_hw, mut cmd: u32, mut arg: *mut core::ffi::c_void) -> i32 {
    if ((hw) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_hw))) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_v_1_0_process_cmd\0".as_ptr()) as *const u8), (221 as i32), ((b"invalid argument\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    match ((cmd) as i128) {
        16385 => '__kf_sw_1: {
            {
                let mut vc_config: *mut vc_config_args = ((arg) as *mut vc_config_args);
                if ((vc_config) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut vc_config_args))) {
                    { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_v_1_0_process_cmd\0".as_ptr()) as *const u8), (231 as i32), ((b"invalid argument\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                configure_vc(hw, (*(vc_config)).vc_slot, (((*(vc_config)).num_dts) as i32), (*(vc_config)).stream);
            }
            break '__kf_sw_1;
        },
        16386 => '__kf_sw_1: {
            {
                let mut dt_config: *mut dt_config_args = ((arg) as *mut dt_config_args);
                if ((dt_config) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dt_config_args))) {
                    { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_v_1_0_process_cmd\0".as_ptr()) as *const u8), (246 as i32), ((b"invalid argument\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                configure_dt(hw, (*(dt_config)).vc_slot, (*(dt_config)).dt_slot, (*(dt_config)).stream);
            }
            break '__kf_sw_1;
        },
        16384 => '__kf_sw_1: {
            configure_global_configs(hw, ((arg) as *mut tpg_global_config_t));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_v_1_0_process_cmd\0".as_ptr()) as *const u8), (259 as i32), ((b"invalid argument\0".as_ptr()) as *const u8));
 };
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 265
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tpg_hw_v_1_0_stop(mut hw: *mut tpg_hw, mut data: *mut core::ffi::c_void) -> i32 {
    { cam_print_log((3 as i32), (33 as i32), (3 as i32), ((b"tpg_hw_v_1_0_stop\0".as_ptr()) as *const u8), (267 as i32), ((b"TPG V1.0 HWL stop\0".as_ptr()) as *const u8));
 };
    tpg_hw_v_1_0_reset(hw, data);
    return (0 as i32);
}

// source line 272
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tpg_hw_v_1_0_start(mut hw: *mut tpg_hw, mut data: *mut core::ffi::c_void) -> i32 {
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"tpg_hw_v_1_0_start\0".as_ptr()) as *const u8), (274 as i32), ((b"TPG V1.3 HWL start\0".as_ptr()) as *const u8));
 };
}
 };
    return (0 as i32);
}

// source line 278
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tpg_hw_v_1_0_init(mut hw: *mut tpg_hw, mut data: *mut core::ffi::c_void) -> i32 {
    { cam_print_log((3 as i32), (33 as i32), (3 as i32), ((b"tpg_hw_v_1_0_init\0".as_ptr()) as *const u8), (280 as i32), ((b"TPG V1.0 HWL init\0".as_ptr()) as *const u8));
 };
    tpg_hw_v_1_0_reset(hw, data);
    return (0 as i32);
}

