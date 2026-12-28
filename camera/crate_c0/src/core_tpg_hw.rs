// ===========================================================================
// LAYER 1: Module Core Logic — tpg_hw
// Source: qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_tpg/tpg_hw/tpg_hw.c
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
    pub static mut tpg_phy_type_strings: [*const u8; 4] = unsafe { { let mut __init: [*const u8; 4] = core::mem::zeroed();
__init[0] = ((b"TPG_PHY_TYPE_INVALID\0".as_ptr()) as *const u8);
__init[1] = ((b"TPG_PHY_TYPE_DPHY\0".as_ptr()) as *const u8);
__init[2] = ((b"TPG_PHY_TYPE_CPHY\0".as_ptr()) as *const u8);
__init[3] = ((b"TPG_PHY_TYPE_MAX\0".as_ptr()) as *const u8);
__init } };
    pub static mut tpg_interleaving_format_string: [*const u8; 7] = unsafe { { let mut __init: [*const u8; 7] = core::mem::zeroed();
__init[0] = ((b"TPG_INTERLEAVING_FORMAT_INVALID\0".as_ptr()) as *const u8);
__init[1] = ((b"TPG_INTERLEAVING_FORMAT_FRAME\0".as_ptr()) as *const u8);
__init[2] = ((b"TPG_INTERLEAVING_FORMAT_LINE\0".as_ptr()) as *const u8);
__init[3] = ((b"TPG_INTERLEAVING_FORMAT_SHDR\0".as_ptr()) as *const u8);
__init[4] = ((b"TPG_INTERLEAVING_FORMAT_SparsePD\0".as_ptr()) as *const u8);
__init[5] = ((b"TPG_INTERLEAVING_FORMAT_SHDR_SparsePD\0".as_ptr()) as *const u8);
__init[6] = ((b"TPG_INTERLEAVING_FORMAT_MAX\0".as_ptr()) as *const u8);
__init } };
    pub static mut tpg_shutter_type_strings: [*const u8; 4] = unsafe { { let mut __init: [*const u8; 4] = core::mem::zeroed();
__init[0] = ((b"TPG_SHUTTER_TYPE_INVALID\0".as_ptr()) as *const u8);
__init[1] = ((b"TPG_SHUTTER_TYPE_ROLLING\0".as_ptr()) as *const u8);
__init[2] = ((b"TPG_SHUTTER_TYPE_GLOBAL\0".as_ptr()) as *const u8);
__init[3] = ((b"TPG_SHUTTER_TYPE_MAX\0".as_ptr()) as *const u8);
__init } };
    pub static mut tpg_pattern_type_strings: [*const u8; 8] = unsafe { { let mut __init: [*const u8; 8] = core::mem::zeroed();
__init[0] = ((b"TPG_PATTERN_INVALID\0".as_ptr()) as *const u8);
__init[1] = ((b"TPG_PATTERN_REAL_IMAGE\0".as_ptr()) as *const u8);
__init[2] = ((b"TPG_PATTERN_RANDOM_PIXL\0".as_ptr()) as *const u8);
__init[3] = ((b"TPG_PATTERN_RANDOM_INCREMENTING_PIXEL\0".as_ptr()) as *const u8);
__init[4] = ((b"TPG_PATTERN_COLOR_BAR\0".as_ptr()) as *const u8);
__init[5] = ((b"TPG_PATTERN_ALTERNATING_55_AA\0".as_ptr()) as *const u8);
__init[6] = ((b"TPG_PATTERN_ALTERNATING_USER_DEFINED\0".as_ptr()) as *const u8);
__init[7] = ((b"TPG_PATTERN_MAX\0".as_ptr()) as *const u8);
__init } };
    pub static mut tpg_color_bar_mode_strings: [*const u8; 5] = unsafe { { let mut __init: [*const u8; 5] = core::mem::zeroed();
__init[0] = ((b"TPG_COLOR_BAR_MODE_INVALID\0".as_ptr()) as *const u8);
__init[1] = ((b"TPG_COLOR_BAR_MODE_NORMAL\0".as_ptr()) as *const u8);
__init[2] = ((b"TPG_COLOR_BAR_MODE_SPLIT\0".as_ptr()) as *const u8);
__init[3] = ((b"TPG_COLOR_BAR_MODE_ROTATING\0".as_ptr()) as *const u8);
__init[4] = ((b"TPG_COLOR_BAR_MODE_MAX\0".as_ptr()) as *const u8);
__init } };
    pub static mut tpg_stream_type_strings: [*const u8; 5] = unsafe { { let mut __init: [*const u8; 5] = core::mem::zeroed();
__init[0] = ((b"TPG_STREAM_TYPE_INVALID\0".as_ptr()) as *const u8);
__init[1] = ((b"TPG_STREAM_TYPE_IMAGE\0".as_ptr()) as *const u8);
__init[2] = ((b"TPG_STREAM_TYPE_PDAF\0".as_ptr()) as *const u8);
__init[3] = ((b"TPG_STREAM_TYPE_META\0".as_ptr()) as *const u8);
__init[4] = ((b"TPG_STREAM_TYPE_MAX\0".as_ptr()) as *const u8);
__init } };
    pub static mut tpg_image_format_type_strings: [*const u8; 6] = unsafe { { let mut __init: [*const u8; 6] = core::mem::zeroed();
__init[0] = ((b"TPG_IMAGE_FORMAT_INVALID\0".as_ptr()) as *const u8);
__init[1] = ((b"TPG_IMAGE_FORMAT_BAYER\0".as_ptr()) as *const u8);
__init[2] = ((b"TPG_IMAGE_FORMAT_QCFA\0".as_ptr()) as *const u8);
__init[3] = ((b"TPG_IMAGE_FORMAT_YUV\0".as_ptr()) as *const u8);
__init[4] = ((b"TPG_IMAGE_FORMAT_JPEG\0".as_ptr()) as *const u8);
__init[5] = ((b"TPG_IMAGE_FORMAT_MAX\0".as_ptr()) as *const u8);
__init } };
}
use __globals::tpg_phy_type_strings;
use __globals::tpg_interleaving_format_string;
use __globals::tpg_shutter_type_strings;
use __globals::tpg_pattern_type_strings;
use __globals::tpg_color_bar_mode_strings;
use __globals::tpg_stream_type_strings;
use __globals::tpg_image_format_type_strings;

// source line 18
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_tpg_mem_dmp(mut soc_info: *mut cam_hw_soc_info) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut size: u64 = (0 as u64);
    let mut addr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(soc_info).is_null())) {
        rc = ((22 as i32)).wrapping_neg();
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_mem_dmp\0".as_ptr()) as *const u8), (26 as i32), ((b"invalid input %d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    addr = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"cam_tpg_mem_dmp\0".as_ptr()) as *const u8), (30 as i32), ((b"TPG[%d] register dump\0".as_ptr()) as *const u8), (*(soc_info)).index);
 };
}
 };
    size = resource_size((((*((((&raw mut (*(soc_info)).mem_block)) as *mut *mut resource)).wrapping_offset(((0 as i32)) as isize))) as *const resource));
    rc = cam_io_dump(addr, (0 as u32), ((((size) >> (((2 as i32)) as u32))) as i32));
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_mem_dmp\0".as_ptr()) as *const u8), (34 as i32), ((b"generating dump failed %d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 103
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dump_global_configs(mut idx: i32, mut global: *mut tpg_global_config_t) -> i32 {
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"dump_global_configs\0".as_ptr()) as *const u8), (109 as i32), ((b"TPG[%d] phy_type            : %s\0".as_ptr()) as *const u8), idx, (*((((&raw mut (tpg_phy_type_strings))) as *const *const u8)).wrapping_offset((core::ptr::read_unaligned(((&raw mut (*(global)).phy_type)) as *const u32)) as isize)));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"dump_global_configs\0".as_ptr()) as *const u8), (112 as i32), ((b"TPG[%d] lane_count          : %d\0".as_ptr()) as *const u8), idx, ((core::ptr::read_unaligned(((&raw mut (*(global)).lane_count)) as *const u8)) as i32));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"dump_global_configs\0".as_ptr()) as *const u8), (115 as i32), ((b"TPG[%d] interleaving_format : %s\0".as_ptr()) as *const u8), idx, (*((((&raw mut (tpg_interleaving_format_string))) as *const *const u8)).wrapping_offset((core::ptr::read_unaligned(((&raw mut (*(global)).interleaving_format)) as *const u32)) as isize)));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"dump_global_configs\0".as_ptr()) as *const u8), (118 as i32), ((b"TPG[%d] phy_mode            : %d\0".as_ptr()) as *const u8), idx, ((core::ptr::read_unaligned(((&raw mut (*(global)).phy_mode)) as *const u8)) as i32));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"dump_global_configs\0".as_ptr()) as *const u8), (121 as i32), ((b"TPG[%d] shutter_type        : %s\0".as_ptr()) as *const u8), idx, (*((((&raw mut (tpg_shutter_type_strings))) as *const *const u8)).wrapping_offset((core::ptr::read_unaligned(((&raw mut (*(global)).shutter_type)) as *const u32)) as isize)));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"dump_global_configs\0".as_ptr()) as *const u8), (124 as i32), ((b"TPG[%d] skip pattern        : 0x%x\0".as_ptr()) as *const u8), idx, core::ptr::read_unaligned(((&raw mut (*(global)).skip_pattern)) as *const u32));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"dump_global_configs\0".as_ptr()) as *const u8), (127 as i32), ((b"TPG[%d] tpg clock           : %d\0".as_ptr()) as *const u8), idx, core::ptr::read_unaligned(((&raw mut (*(global)).tpg_clock)) as *const u64));
 };
}
 };
    return (0 as i32);
}

// source line 132
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dump_stream_configs(mut hw_idx: i32, mut stream_idx: i32, mut stream: *mut tpg_stream_config_t) -> i32 {
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"dump_stream_configs\0".as_ptr()) as *const u8), (140 as i32), ((b"TPG[%d][%d] pattern_type    : %s\0".as_ptr()) as *const u8), hw_idx, stream_idx, (*((((&raw mut (tpg_pattern_type_strings))) as *const *const u8)).wrapping_offset((core::ptr::read_unaligned(((&raw mut (*(stream)).pattern_type)) as *const u32)) as isize)));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"dump_stream_configs\0".as_ptr()) as *const u8), (144 as i32), ((b"TPG[%d][%d] cb_mode         : %s\0".as_ptr()) as *const u8), hw_idx, stream_idx, (*((((&raw mut (tpg_color_bar_mode_strings))) as *const *const u8)).wrapping_offset((core::ptr::read_unaligned(((&raw mut (*(stream)).cb_mode)) as *const u32)) as isize)));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"dump_stream_configs\0".as_ptr()) as *const u8), (148 as i32), ((b"TPG[%d][%d] frame_count     : %d\0".as_ptr()) as *const u8), hw_idx, stream_idx, core::ptr::read_unaligned(((&raw mut (*(stream)).frame_count)) as *const u32));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"dump_stream_configs\0".as_ptr()) as *const u8), (152 as i32), ((b"TPG[%d][%d] stream_type     : %s\0".as_ptr()) as *const u8), hw_idx, stream_idx, (*((((&raw mut (tpg_stream_type_strings))) as *const *const u8)).wrapping_offset((core::ptr::read_unaligned(((&raw mut (*(stream)).stream_type)) as *const u32)) as isize)));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"dump_stream_configs\0".as_ptr()) as *const u8), (156 as i32), ((b"TPG[%d][%d] left            : %d\0".as_ptr()) as *const u8), hw_idx, stream_idx, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(stream)).stream_dimension)) as *mut stream_dimension)).left)) as *const u32));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"dump_stream_configs\0".as_ptr()) as *const u8), (160 as i32), ((b"TPG[%d][%d] top             : %d\0".as_ptr()) as *const u8), hw_idx, stream_idx, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(stream)).stream_dimension)) as *mut stream_dimension)).top)) as *const u32));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"dump_stream_configs\0".as_ptr()) as *const u8), (164 as i32), ((b"TPG[%d][%d] width           : %d\0".as_ptr()) as *const u8), hw_idx, stream_idx, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(stream)).stream_dimension)) as *mut stream_dimension)).width)) as *const u32));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"dump_stream_configs\0".as_ptr()) as *const u8), (168 as i32), ((b"TPG[%d][%d] height          : %d\0".as_ptr()) as *const u8), hw_idx, stream_idx, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(stream)).stream_dimension)) as *mut stream_dimension)).height)) as *const u32));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"dump_stream_configs\0".as_ptr()) as *const u8), (172 as i32), ((b"TPG[%d][%d] pixel_depth     : %d\0".as_ptr()) as *const u8), hw_idx, stream_idx, ((core::ptr::read_unaligned(((&raw mut (*(stream)).pixel_depth)) as *const u8)) as i32));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"dump_stream_configs\0".as_ptr()) as *const u8), (176 as i32), ((b"TPG[%d][%d] cfa_arrangement : %d\0".as_ptr()) as *const u8), hw_idx, stream_idx, core::ptr::read_unaligned(((&raw mut (*(stream)).cfa_arrangement)) as *const u32));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"dump_stream_configs\0".as_ptr()) as *const u8), (180 as i32), ((b"TPG[%d][%d] output_format   : %s\0".as_ptr()) as *const u8), hw_idx, stream_idx, (*((((&raw mut (tpg_image_format_type_strings))) as *const *const u8)).wrapping_offset((core::ptr::read_unaligned(((&raw mut (*(stream)).output_format)) as *const u32)) as isize)));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"dump_stream_configs\0".as_ptr()) as *const u8), (184 as i32), ((b"TPG[%d][%d] vc              : 0x%x\0".as_ptr()) as *const u8), hw_idx, stream_idx, ((core::ptr::read_unaligned(((&raw mut (*(stream)).vc)) as *const u16)) as i32));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"dump_stream_configs\0".as_ptr()) as *const u8), (188 as i32), ((b"TPG[%d][%d] dt              : 0x%x\0".as_ptr()) as *const u8), hw_idx, stream_idx, ((core::ptr::read_unaligned(((&raw mut (*(stream)).dt)) as *const u16)) as i32));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"dump_stream_configs\0".as_ptr()) as *const u8), (192 as i32), ((b"TPG[%d][%d] hbi             : %d\0".as_ptr()) as *const u8), hw_idx, stream_idx, core::ptr::read_unaligned(((&raw mut (*(stream)).hbi)) as *const u32));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"dump_stream_configs\0".as_ptr()) as *const u8), (196 as i32), ((b"TPG[%d][%d] vbi             : %d\0".as_ptr()) as *const u8), hw_idx, stream_idx, core::ptr::read_unaligned(((&raw mut (*(stream)).vbi)) as *const u32));
 };
}
 };
    return (0 as i32);
}

// source line 201
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dump_stream_configs_v3(mut hw_idx: i32, mut stream_idx: i32, mut stream: *mut tpg_stream_config_v3_t) -> i32 {
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"dump_stream_configs_v3\0".as_ptr()) as *const u8), (209 as i32), ((b"TPG[%d][%d] pattern_type    : %s\0".as_ptr()) as *const u8), hw_idx, stream_idx, (*((((&raw mut (tpg_pattern_type_strings))) as *const *const u8)).wrapping_offset((core::ptr::read_unaligned(((&raw mut (*(stream)).pattern_type)) as *const u32)) as isize)));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"dump_stream_configs_v3\0".as_ptr()) as *const u8), (213 as i32), ((b"TPG[%d][%d] cb_mode         : %s\0".as_ptr()) as *const u8), hw_idx, stream_idx, (*((((&raw mut (tpg_color_bar_mode_strings))) as *const *const u8)).wrapping_offset((core::ptr::read_unaligned(((&raw mut (*(stream)).cb_mode)) as *const u32)) as isize)));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"dump_stream_configs_v3\0".as_ptr()) as *const u8), (217 as i32), ((b"TPG[%d][%d] frame_count     : %d\0".as_ptr()) as *const u8), hw_idx, stream_idx, core::ptr::read_unaligned(((&raw mut (*(stream)).frame_count)) as *const u32));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"dump_stream_configs_v3\0".as_ptr()) as *const u8), (221 as i32), ((b"TPG[%d][%d] stream_type     : %s\0".as_ptr()) as *const u8), hw_idx, stream_idx, (*((((&raw mut (tpg_stream_type_strings))) as *const *const u8)).wrapping_offset((core::ptr::read_unaligned(((&raw mut (*(stream)).stream_type)) as *const u32)) as isize)));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"dump_stream_configs_v3\0".as_ptr()) as *const u8), (225 as i32), ((b"TPG[%d][%d] left            : %d\0".as_ptr()) as *const u8), hw_idx, stream_idx, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(stream)).stream_dimension)) as *mut stream_dimension)).left)) as *const u32));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"dump_stream_configs_v3\0".as_ptr()) as *const u8), (229 as i32), ((b"TPG[%d][%d] top             : %d\0".as_ptr()) as *const u8), hw_idx, stream_idx, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(stream)).stream_dimension)) as *mut stream_dimension)).top)) as *const u32));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"dump_stream_configs_v3\0".as_ptr()) as *const u8), (233 as i32), ((b"TPG[%d][%d] width           : %d\0".as_ptr()) as *const u8), hw_idx, stream_idx, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(stream)).stream_dimension)) as *mut stream_dimension)).width)) as *const u32));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"dump_stream_configs_v3\0".as_ptr()) as *const u8), (237 as i32), ((b"TPG[%d][%d] height          : %d\0".as_ptr()) as *const u8), hw_idx, stream_idx, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(stream)).stream_dimension)) as *mut stream_dimension)).height)) as *const u32));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"dump_stream_configs_v3\0".as_ptr()) as *const u8), (241 as i32), ((b"TPG[%d][%d] pixel_depth     : %d\0".as_ptr()) as *const u8), hw_idx, stream_idx, core::ptr::read_unaligned(((&raw mut (*(stream)).pixel_depth)) as *const u32));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"dump_stream_configs_v3\0".as_ptr()) as *const u8), (245 as i32), ((b"TPG[%d][%d] cfa_arrangement : %d\0".as_ptr()) as *const u8), hw_idx, stream_idx, core::ptr::read_unaligned(((&raw mut (*(stream)).cfa_arrangement)) as *const u32));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"dump_stream_configs_v3\0".as_ptr()) as *const u8), (249 as i32), ((b"TPG[%d][%d] output_format   : %s\0".as_ptr()) as *const u8), hw_idx, stream_idx, (*((((&raw mut (tpg_image_format_type_strings))) as *const *const u8)).wrapping_offset((core::ptr::read_unaligned(((&raw mut (*(stream)).output_format)) as *const u32)) as isize)));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"dump_stream_configs_v3\0".as_ptr()) as *const u8), (253 as i32), ((b"TPG[%d][%d] vc              : 0x%x\0".as_ptr()) as *const u8), hw_idx, stream_idx, ((core::ptr::read_unaligned(((&raw mut (*(stream)).vc)) as *const u16)) as i32));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"dump_stream_configs_v3\0".as_ptr()) as *const u8), (257 as i32), ((b"TPG[%d][%d] dt              : 0x%x\0".as_ptr()) as *const u8), hw_idx, stream_idx, ((core::ptr::read_unaligned(((&raw mut (*(stream)).dt)) as *const u16)) as i32));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"dump_stream_configs_v3\0".as_ptr()) as *const u8), (261 as i32), ((b"TPG[%d][%d] hbi             : %d\0".as_ptr()) as *const u8), hw_idx, stream_idx, core::ptr::read_unaligned(((&raw mut (*(stream)).hbi)) as *const u32));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"dump_stream_configs_v3\0".as_ptr()) as *const u8), (265 as i32), ((b"TPG[%d][%d] vbi             : %d\0".as_ptr()) as *const u8), hw_idx, stream_idx, core::ptr::read_unaligned(((&raw mut (*(stream)).vbi)) as *const u32));
 };
}
 };
    return (0 as i32);
}

// source line 269
unsafe extern "C" fn tpg_hw_release_vc_slots_locked(mut hw: *mut tpg_hw, mut req: *mut tpg_hw_request) -> i32 {
    let mut pos: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut pos_next: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut entry: *mut tpg_hw_stream = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_hw_stream);
    let mut entry_v3: *mut tpg_hw_stream_v3 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_hw_stream_v3);
    let mut i: i32 = (0 as i32);
    if (((((!(!(hw).is_null()))) || ((!(!((*(hw)).hw_info).is_null()))))) || ((!(!(req).is_null())))) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_release_vc_slots_locked\0".as_ptr()) as *const u8), (278 as i32), ((b"Invalid Params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"tpg_hw_release_vc_slots_locked\0".as_ptr()) as *const u8), (283 as i32), ((b"TPG[%d]  req[%lld] Freeing all the streams\0".as_ptr()) as *const u8), (*(hw)).hw_idx, (*(req)).request_id);
 };
}
 };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*((*(hw)).hw_info)).max_vc_channels))) { break '__kf_loop_1; }
            ((*((*(req)).vc_slots).wrapping_offset((i) as isize))).slot_id = i;
            ((*((*(req)).vc_slots).wrapping_offset((i) as isize))).vc = ((1 as i32)).wrapping_neg();
            ((*((*(req)).vc_slots).wrapping_offset((i) as isize))).stream_count = (0 as i32);
            if (((*(hw)).stream_version) == ((((1 as i32)) as u32))) {
                {
                    { { let __v: *mut list_head = (*((((&raw mut ((*((*(req)).vc_slots).wrapping_offset((i) as isize))).head)) as *mut list_head))).next; pos = __v; __v }; { let __v: *mut list_head = (*(pos)).next; pos_next = __v; __v } };
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut list_head = pos_next; pos = __v; __v }; { let __v: *mut list_head = (*(pos)).next; pos_next = __v; __v } }; }
                        if !((!((list_is_head(((pos) as *const list_head), (((((&raw mut ((*((*(req)).vc_slots).wrapping_offset((i) as isize))).head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                        entry = { {
}
(((((((pos) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((112 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut tpg_hw_stream) };
                        list_del(pos);
                        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((entry) as *const core::ffi::c_void)); } } else { { kvfree(((entry) as *const core::ffi::c_void)); } });
                    }
                }
            } else {
                if (((*(hw)).stream_version) == ((((3 as i32)) as u32))) {
                    {
                        { { let __v: *mut list_head = (*((((&raw mut ((*((*(req)).vc_slots).wrapping_offset((i) as isize))).head)) as *mut list_head))).next; pos = __v; __v }; { let __v: *mut list_head = (*(pos)).next; pos_next = __v; __v } };
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { { let __v: *mut list_head = pos_next; pos = __v; __v }; { let __v: *mut list_head = (*(pos)).next; pos_next = __v; __v } }; }
                            if !((!((list_is_head(((pos) as *const list_head), (((((&raw mut ((*((*(req)).vc_slots).wrapping_offset((i) as isize))).head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
                            entry_v3 = { {
}
(((((((pos) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1160 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut tpg_hw_stream_v3) };
                            list_del(pos);
                            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((entry_v3) as *const core::ffi::c_void)); } } else { { kvfree(((entry_v3) as *const core::ffi::c_void)); } });
                        }
                    }
                }
            }
            INIT_LIST_HEAD((((&raw mut ((*((*(req)).vc_slots).wrapping_offset((i) as isize))).head)) as *mut list_head));
        }
    }
    (*(hw)).vc_count = (0 as u32);
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(req)).vc_slots) as *const core::ffi::c_void)); } } else { { kvfree((((*(req)).vc_slots) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((req) as *const core::ffi::c_void)); } } else { { kvfree(((req) as *const core::ffi::c_void)); } });
    return (0 as i32);
}

// source line 312
unsafe extern "C" fn tpg_hw_free_waiting_requests_locked(mut hw: *mut tpg_hw, mut req_id: i64) -> i32 {
    let mut pos: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut pos_next: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut req: *mut tpg_hw_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_hw_request);
    if (!(!(hw).is_null())) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_free_waiting_requests_locked\0".as_ptr()) as *const u8), (318 as i32), ((b"Invalid Params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        { { let __v: *mut list_head = (*((((&raw mut (*(hw)).waiting_request_q)) as *mut list_head))).next; pos = __v; __v }; { let __v: *mut list_head = (*(pos)).next; pos_next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut list_head = pos_next; pos = __v; __v }; { let __v: *mut list_head = (*(pos)).next; pos_next = __v; __v } }; }
            if !((!((list_is_head(((pos) as *const list_head), (((((&raw mut (*(hw)).waiting_request_q)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            req = { {
}
(((((((pos) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((104 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut tpg_hw_request) };
            if ((((req_id) != (((((1 as i32)).wrapping_neg()) as i64)))) && (((((req_id) as u64)) < ((*(req)).request_id)))) {
                continue '__kf_loop_1;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"tpg_hw_free_waiting_requests_locked\0".as_ptr()) as *const u8), (330 as i32), ((b"TPG[%d] freeing waiting_request[%lld] \0".as_ptr()) as *const u8), (*(hw)).hw_idx, (*(req)).request_id);
 };
}
 };
            list_del(pos);
            { let __lp = ((&raw mut (*(hw)).waiting_request_q_depth)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            tpg_hw_release_vc_slots_locked(hw, req);
        }
    }
    return (0 as i32);
}

// source line 338
unsafe extern "C" fn tpg_hw_free_active_requests_locked(mut hw: *mut tpg_hw) -> i32 {
    let mut pos: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut pos_next: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut req: *mut tpg_hw_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_hw_request);
    if (!(!(hw).is_null())) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_free_active_requests_locked\0".as_ptr()) as *const u8), (344 as i32), ((b"Invalid Params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        { { let __v: *mut list_head = (*((((&raw mut (*(hw)).active_request_q)) as *mut list_head))).next; pos = __v; __v }; { let __v: *mut list_head = (*(pos)).next; pos_next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut list_head = pos_next; pos = __v; __v }; { let __v: *mut list_head = (*(pos)).next; pos_next = __v; __v } }; }
            if !((!((list_is_head(((pos) as *const list_head), (((((&raw mut (*(hw)).active_request_q)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            req = { {
}
(((((((pos) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((104 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut tpg_hw_request) };
            { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"tpg_hw_free_active_requests_locked\0".as_ptr()) as *const u8), (353 as i32), ((b"TPG[%d] freeing active_request[%lld] \0".as_ptr()) as *const u8), (*(hw)).hw_idx, (*(req)).request_id);
 };
}
 };
            list_del(pos);
            { let __lp = ((&raw mut (*(hw)).active_request_q_depth)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            tpg_hw_release_vc_slots_locked(hw, req);
        }
    }
    return (0 as i32);
}

// source line 361
unsafe extern "C" fn tpg_hw_soc_disable(mut hw: *mut tpg_hw) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut flags: u64 = 0 as u64;
    if (((!(!(hw).is_null()))) || ((!(!((*(hw)).soc_info).is_null())))) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_soc_disable\0".as_ptr()) as *const u8), (367 as i32), ((b"Error Invalid params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_soc_util_disable_platform_resource((*(hw)).soc_info, ((1 as i32)).wrapping_neg(), ((1 as i32)) != 0, ((1 as i32)) != 0);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_soc_disable\0".as_ptr()) as *const u8), (376 as i32), ((b"TPG[%d] Disable platform failed %d\0".as_ptr()) as *const u8), (*(hw)).hw_idx, rc);
 };
        return rc;
    }
    if ({ let __v: i32 = cam_cpas_stop((*(hw)).cpas_handle); rc = __v; __v }) != 0 {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_soc_disable\0".as_ptr()) as *const u8), (381 as i32), ((b"TPG[%d] CPAS stop failed\0".as_ptr()) as *const u8), (*(hw)).hw_idx);
 };
        return rc;
    } else {
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(hw)).hw_state_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        (*(hw)).state = (0 as u32);
        spin_unlock_irqrestore((((&raw mut (*(hw)).hw_state_lock)) as *mut spinlock), flags);
    }
    return rc;
}

// source line 392
unsafe extern "C" fn tpg_hw_soc_enable(mut hw: *mut tpg_hw, mut clk_level: u32, mut enable_irq: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ahb_vote: cam_ahb_vote = core::mem::zeroed::<cam_ahb_vote>();
    let mut axi_vote: cam_axi_vote = core::mem::zeroed::<cam_axi_vote>();
    let mut flags: u64 = 0 as u64;
    '__lbl_end: {
        '__lbl_stop_cpas: {
            rc = (0 as i32);
            axi_vote = { let mut __init: cam_axi_vote = core::mem::zeroed();
__init.num_paths = (0 as u32);
__init };
            (ahb_vote).r#type = (0 as u32);
            ((ahb_vote).vote).level = (((4 as i32)) as u32);
            (axi_vote).num_paths = (((1 as i32)) as u32);
            ((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).path_data_type = (((256 as i32)) as u32);
            ((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).transac_type = (((1 as i32)) as u32);
            ((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).camnoc_bw = (((1024 as i32)) as u64);
            ((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).mnoc_ab_bw = (((1024 as i32)) as u64);
            ((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).mnoc_ib_bw = (((1024 as i32)) as u64);
            { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"tpg_hw_soc_enable\0".as_ptr()) as *const u8), (416 as i32), ((b"TPG[%d] camnoc_bw:%lld mnoc_ab_bw:%lld mnoc_ib_bw:%lld \0".as_ptr()) as *const u8), (*(hw)).hw_idx, ((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).camnoc_bw, ((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).mnoc_ab_bw, ((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).mnoc_ib_bw);
 };
}
 };
            rc = cam_cpas_start((*(hw)).cpas_handle, (((&raw mut (ahb_vote))) as *mut cam_ahb_vote), (((&raw mut (axi_vote))) as *mut cam_axi_vote));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_soc_enable\0".as_ptr()) as *const u8), (421 as i32), ((b"TPG[%d] CPAS start failed\0".as_ptr()) as *const u8), (*(hw)).hw_idx);
 };
                rc = ((14 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            rc = cam_soc_util_enable_platform_resource((*(hw)).soc_info, ((1 as i32)).wrapping_neg(), ((1 as i32)) != 0, clk_level, (enable_irq) != 0);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_soc_enable\0".as_ptr()) as *const u8), (431 as i32), ((b"TPG[%d] enable platform failed\0".as_ptr()) as *const u8), (*(hw)).hw_idx);
 };
                break '__lbl_stop_cpas;
            }
            {
                {
                    (1 as i32);
                    flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(hw)).hw_state_lock)) as *mut spinlock)));
                }
                {
                }
                {
                }
            }
            (*(hw)).state = (((2 as i32)) as u32);
            spin_unlock_irqrestore((((&raw mut (*(hw)).hw_state_lock)) as *mut spinlock), flags);
            return rc;
        } // label: stop_cpas
        cam_cpas_stop((*(hw)).cpas_handle);
    } // label: end
    return rc;
    0 as i32
}

// source line 447
unsafe extern "C" fn tpg_hw_apply_settings_to_hw_locked(mut hw: *mut tpg_hw, mut req: *mut tpg_hw_request) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut stream_idx: u32 = 0 as u32;
    let mut num_vcs: i32 = 0 as i32;
    let mut globalargs: global_config_args = core::mem::zeroed::<global_config_args>();
    let mut dt_slot: i32 = 0 as i32;
    let mut vc_config: vc_config_args = core::mem::zeroed::<vc_config_args>();
    let mut pos: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut pos_next: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut entry: *mut tpg_hw_stream = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_hw_stream);
    let mut vc_stream_entry: *mut tpg_hw_stream = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_hw_stream);
    let mut dt_config: dt_config_args = core::mem::zeroed::<dt_config_args>();
    let mut dt_slot__1: i32 = 0 as i32;
    let mut vc_config__2: vc_config_args_v3 = core::mem::zeroed::<vc_config_args_v3>();
    let mut pos__3: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut pos_next__4: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut entry__5: *mut tpg_hw_stream_v3 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_hw_stream_v3);
    let mut vc_stream_entry__6: *mut tpg_hw_stream_v3 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_hw_stream_v3);
    let mut dt_config__7: dt_config_args_v3 = core::mem::zeroed::<dt_config_args_v3>();
    '__lbl_end: {
        i = (0 as i32);
        stream_idx = (0 as u32);
        num_vcs = (0 as i32);
        globalargs = { let mut __init: global_config_args = core::mem::zeroed();
__init.num_vcs = (0 as u32);
__init };
        if (((((((((((!(!(hw).is_null()))) || ((!(!((*(hw)).hw_info).is_null()))))) || ((!(!((*((*(hw)).hw_info)).ops).is_null()))))) || ((!(((*((*((*(hw)).hw_info)).ops)).process_cmd).is_some()))))) || ((!(!((*(hw)).soc_info).is_null()))))) || ((!(!(req).is_null())))) {
            { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_apply_settings_to_hw_locked\0".as_ptr()) as *const u8), (460 as i32), ((b"Invalid argument\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (((*(req)).request_type) == ((0 as i32))) {
            break '__lbl_end;
        }
        dump_global_configs((((*(hw)).hw_idx) as i32), (((&raw mut (*(req)).global_config)) as *mut tpg_global_config_t));
        if (((*(hw)).stream_version) == ((((1 as i32)) as u32))) {
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*((*(hw)).hw_info)).max_vc_channels))) { break '__kf_loop_1; }
                    dt_slot = (0 as i32);
                    vc_config = { let mut __init: vc_config_args = core::mem::zeroed();
__init.vc_slot = (0 as u32);
__init };
                    pos = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                    pos_next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                    entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_hw_stream);
                    vc_stream_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_hw_stream);
                    if ((((*((*(req)).vc_slots).wrapping_offset((i) as isize))).vc) == (((1 as i32)).wrapping_neg())) {
                        break '__kf_loop_1;
                    }
                    { let __old = num_vcs; let __nv = (__old).wrapping_add(1); num_vcs = __nv; __old };
                    (vc_config).vc_slot = ((i) as u32);
                    (vc_config).num_dts = ((((*((*(req)).vc_slots).wrapping_offset((i) as isize))).stream_count) as u32);
                    vc_stream_entry = { {
}
((((((((*((((&raw mut ((*((*(req)).vc_slots).wrapping_offset((i) as isize))).head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((112 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut tpg_hw_stream) };
                    (vc_config).stream = (((&raw mut (*(vc_stream_entry)).stream)) as *mut tpg_stream_config_t);
                    (((*((*((*(hw)).hw_info)).ops)).process_cmd).unwrap_unchecked())(hw, (((16385 as i32)) as u32), (((((&raw mut (vc_config))) as *mut vc_config_args)) as *mut core::ffi::c_void));
                    {
                        { { let __v: *mut list_head = (*((((&raw mut ((*((*(req)).vc_slots).wrapping_offset((i) as isize))).head)) as *mut list_head))).next; pos = __v; __v }; { let __v: *mut list_head = (*(pos)).next; pos_next = __v; __v } };
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut list_head = pos_next; pos = __v; __v }; { let __v: *mut list_head = (*(pos)).next; pos_next = __v; __v } }; }
                            if !((!((list_is_head(((pos) as *const list_head), (((((&raw mut ((*((*(req)).vc_slots).wrapping_offset((i) as isize))).head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                            dt_config = { let mut __init: dt_config_args = core::mem::zeroed();
__init.vc_slot = (0 as u32);
__init };
                            entry = { {
}
(((((((pos) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((112 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut tpg_hw_stream) };
                            dump_stream_configs((((*(hw)).hw_idx) as i32), (({ let __old = stream_idx; let __nv = (__old).wrapping_add(1); stream_idx = __nv; __old }) as i32), (((&raw mut (*(entry)).stream)) as *mut tpg_stream_config_t));
                            (dt_config).vc_slot = ((i) as u32);
                            (dt_config).dt_slot = (({ let __old = dt_slot; let __nv = (__old).wrapping_add(1); dt_slot = __nv; __old }) as u32);
                            (dt_config).stream = (((&raw mut (*(entry)).stream)) as *mut tpg_stream_config_t);
                            (((*((*((*(hw)).hw_info)).ops)).process_cmd).unwrap_unchecked())(hw, (((16386 as i32)) as u32), (((((&raw mut (dt_config))) as *mut dt_config_args)) as *mut core::ffi::c_void));
                        }
                    }
                }
            }
        } else {
            if (((*(hw)).stream_version) == ((((3 as i32)) as u32))) {
                {
                    i = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((*((*(hw)).hw_info)).max_vc_channels))) { break '__kf_loop_3; }
                        dt_slot__1 = (0 as i32);
                        vc_config__2 = { let mut __init: vc_config_args_v3 = core::mem::zeroed();
__init.vc_slot = (0 as u32);
__init };
                        pos__3 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                        pos_next__4 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                        entry__5 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_hw_stream_v3);
                        vc_stream_entry__6 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_hw_stream_v3);
                        if ((((*((*(req)).vc_slots).wrapping_offset((i) as isize))).vc) == (((1 as i32)).wrapping_neg())) {
                            break '__kf_loop_3;
                        }
                        { let __old = num_vcs; let __nv = (__old).wrapping_add(1); num_vcs = __nv; __old };
                        (vc_config__2).vc_slot = ((i) as u32);
                        (vc_config__2).num_dts = ((((*((*(req)).vc_slots).wrapping_offset((i) as isize))).stream_count) as u32);
                        vc_stream_entry__6 = { {
}
((((((((*((((&raw mut ((*((*(req)).vc_slots).wrapping_offset((i) as isize))).head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1160 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut tpg_hw_stream_v3) };
                        (vc_config__2).stream = (((&raw mut (*(vc_stream_entry__6)).stream)) as *mut tpg_stream_config_v3_t);
                        (((*((*((*(hw)).hw_info)).ops)).process_cmd).unwrap_unchecked())(hw, (((16385 as i32)) as u32), (((((&raw mut (vc_config__2))) as *mut vc_config_args_v3)) as *mut core::ffi::c_void));
                        {
                            { { let __v: *mut list_head = (*((((&raw mut ((*((*(req)).vc_slots).wrapping_offset((i) as isize))).head)) as *mut list_head))).next; pos__3 = __v; __v }; { let __v: *mut list_head = (*(pos__3)).next; pos_next__4 = __v; __v } };
                            let mut __kf_first_4: bool = true;
                            '__kf_loop_4: loop {
                                if __kf_first_4 { __kf_first_4 = false; } else { { { let __v: *mut list_head = pos_next__4; pos__3 = __v; __v }; { let __v: *mut list_head = (*(pos__3)).next; pos_next__4 = __v; __v } }; }
                                if !((!((list_is_head(((pos__3) as *const list_head), (((((&raw mut ((*((*(req)).vc_slots).wrapping_offset((i) as isize))).head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_4; }
                                dt_config__7 = { let mut __init: dt_config_args_v3 = core::mem::zeroed();
__init.vc_slot = (0 as u32);
__init };
                                entry__5 = { {
}
(((((((pos__3) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1160 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut tpg_hw_stream_v3) };
                                dump_stream_configs_v3((((*(hw)).hw_idx) as i32), (({ let __old = stream_idx; let __nv = (__old).wrapping_add(1); stream_idx = __nv; __old }) as i32), (((&raw mut (*(entry__5)).stream)) as *mut tpg_stream_config_v3_t));
                                (dt_config__7).vc_slot = ((i) as u32);
                                (dt_config__7).dt_slot = (({ let __old = dt_slot__1; let __nv = (__old).wrapping_add(1); dt_slot__1 = __nv; __old }) as u32);
                                (dt_config__7).stream = (((&raw mut (*(entry__5)).stream)) as *mut tpg_stream_config_v3_t);
                                (((*((*((*(hw)).hw_info)).ops)).process_cmd).unwrap_unchecked())(hw, (((16386 as i32)) as u32), (((((&raw mut (dt_config__7))) as *mut dt_config_args_v3)) as *mut core::ffi::c_void));
                            }
                        }
                    }
                }
            }
        }
        (globalargs).num_vcs = ((num_vcs) as u32);
        (globalargs).globalconfig = (((&raw mut (*(req)).global_config)) as *mut tpg_global_config_t);
        (((*((*((*(hw)).hw_info)).ops)).process_cmd).unwrap_unchecked())(hw, (((16384 as i32)) as u32), (((((&raw mut (globalargs))) as *mut global_config_args)) as *mut core::ffi::c_void));
        if (!(cam_presil_mode_enabled())) {
            cam_tpg_mem_dmp((*(hw)).soc_info);
        }
    } // label: end
    return (0 as i32);
    0 as i32
}

// source line 541
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tpg_hw_dump_status(mut hw: *mut tpg_hw) -> i32 {
    if (((((!(!(hw).is_null()))) || ((!(!((*(hw)).hw_info).is_null()))))) || ((!(!((*((*(hw)).hw_info)).ops).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    match (((*((*(hw)).hw_info)).version) as i128) {
        268435459 | 268435460 | 268435461 => '__kf_sw_1: {
            if ((*((*((*(hw)).hw_info)).ops)).dump_status).is_some() {
                (((*((*((*(hw)).hw_info)).ops)).dump_status).unwrap_unchecked())(hw, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (33 as i32), (2 as i32), ((b"tpg_hw_dump_status\0".as_ptr()) as *const u8), (553 as i32), ((b"Hw version doesn't support status dump\0".as_ptr()) as *const u8));
 };
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 559
unsafe extern "C" fn tpg_hw_check_hw_state_and_apply_settings_locked(mut hw: *mut tpg_hw, mut req: *mut tpg_hw_request) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut wait_jiffies: u64 = 0 as u64;
    let mut rem_jiffies: u64 = 0 as u64;
    let mut flags: u64 = 0 as u64;
    let mut timeout_multiplier: i32 = 0 as i32;
    '__lbl_end: {
        rc = (0 as i32);
        wait_jiffies = (0 as u64);
        rem_jiffies = (0 as u64);
        timeout_multiplier = (0 as i32);
        if (((!(!(hw).is_null()))) || ((!(!(req).is_null())))) {
            { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_check_hw_state_and_apply_settings_locked\0".as_ptr()) as *const u8), (570 as i32), ((b"Invalid param\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (((*(req)).request_type) != ((0 as i32))) {
            if cam_presil_mode_enabled() {
                timeout_multiplier = (5 as i32);
            } else {
                timeout_multiplier = (1 as i32);
            }
            if (((*(hw)).state) == ((((3 as i32)) as u32))) {
                wait_jiffies = ((msecs_to_jiffies((((100 as i32)) as u32))).wrapping_mul(((timeout_multiplier) as u64)));
                reinit_completion((((&raw mut (*(hw)).complete_rup)) as *mut completion));
                rem_jiffies = cam_common_wait_for_completion_timeout((((&raw mut (*(hw)).complete_rup)) as *mut completion), wait_jiffies);
                if (!((rem_jiffies) != 0)) {
                    { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_check_hw_state_and_apply_settings_locked\0".as_ptr()) as *const u8), (591 as i32), ((b"TPG[%d] hw timeout %llu\0".as_ptr()) as *const u8), (*(hw)).hw_idx, rem_jiffies);
 };
                    rc = ((16 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
            }
            if (((*(hw)).state) == ((((2 as i32)) as u32))) {
                (*(hw)).settings_update = (((1 as i32)) as u32);
                {
                    {
                        (1 as i32);
                        flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(hw)).hw_state_lock)) as *mut spinlock)));
                    }
                    {
                    }
                    {
                    }
                }
                (*(hw)).state = (((3 as i32)) as u32);
                spin_unlock_irqrestore((((&raw mut (*(hw)).hw_state_lock)) as *mut spinlock), flags);
                { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"tpg_hw_check_hw_state_and_apply_settings_locked\0".as_ptr()) as *const u8), (601 as i32), ((b"HW State ready to busy\0".as_ptr()) as *const u8));
 };
}
 };
            }
        }
        rc = tpg_hw_apply_settings_to_hw_locked(hw, req);
    } // label: end
    return rc;
    0 as i32
}

// source line 609
unsafe extern "C" fn tpg_hw_reapply_from_active_queue_locked(mut hw: *mut tpg_hw, mut request_id: u64) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut reapply_req: *mut tpg_hw_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_hw_request);
    let mut entry: *mut tpg_hw_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_hw_request);
    let mut pos: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut pos_next: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    if (!(!(hw).is_null())) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_reapply_from_active_queue_locked\0".as_ptr()) as *const u8), (619 as i32), ((b"Invalid argument\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        { { let __v: *mut list_head = (*((((&raw mut (*(hw)).active_request_q)) as *mut list_head))).next; pos = __v; __v }; { let __v: *mut list_head = (*(pos)).next; pos_next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut list_head = pos_next; pos = __v; __v }; { let __v: *mut list_head = (*(pos)).next; pos_next = __v; __v } }; }
            if !((!((list_is_head(((pos) as *const list_head), (((((&raw mut (*(hw)).active_request_q)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            entry = { {
}
(((((((pos) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((104 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut tpg_hw_request) };
            if (((*(entry)).request_id) == (request_id)) {
                reapply_req = entry;
                break '__kf_loop_1;
            }
        }
    }
    if !(reapply_req).is_null() {
        { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"tpg_hw_reapply_from_active_queue_locked\0".as_ptr()) as *const u8), (632 as i32), ((b"TPG[%d] got reapply request %d\0".as_ptr()) as *const u8), (*(hw)).hw_idx, request_id);
 };
}
 };
        rc = tpg_hw_check_hw_state_and_apply_settings_locked(hw, reapply_req);
    } else {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_reapply_from_active_queue_locked\0".as_ptr()) as *const u8), (635 as i32), ((b"Could not find reapply request in active queue %d\0".as_ptr()) as *const u8), request_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 641
unsafe extern "C" fn tpg_hw_lookup_queues_and_apply_req_locked(mut hw: *mut tpg_hw, mut request_id: u64) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut req: *mut tpg_hw_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_hw_request);
    let mut active_req: *mut tpg_hw_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_hw_request);
    '__lbl_end: {
        rc = (0 as i32);
        req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_hw_request);
        active_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_hw_request);
        if (!(!(hw).is_null())) {
            { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_lookup_queues_and_apply_req_locked\0".as_ptr()) as *const u8), (649 as i32), ((b"Invalid argument\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if ((((request_id) <= ((((*(hw)).last_flush_req) as u64)))) && ((((*(hw)).last_flush_req) != (((((1 as i32)).wrapping_neg()) as i64))))) {
            { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_lookup_queues_and_apply_req_locked\0".as_ptr()) as *const u8), (657 as i32), ((b"TPG[%d] Reject Request: %lld, last request flushed: %lld\0".as_ptr()) as *const u8), (*(hw)).hw_idx, request_id, (*(hw)).last_flush_req);
 };
            return ((53 as i32)).wrapping_neg();
        }
        if (!((list_empty((((((&raw mut (*(hw)).waiting_request_q)) as *mut list_head)) as *const list_head))) != 0)) {
            (*(hw)).last_flush_req = ((((1 as i32)).wrapping_neg()) as i64);
            req = { {
}
((((((((*((((&raw mut (*(hw)).waiting_request_q)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((104 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut tpg_hw_request) };
            if (((*(req)).request_id) == (request_id)) {
                { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"tpg_hw_lookup_queues_and_apply_req_locked\0".as_ptr()) as *const u8), (667 as i32), ((b"TPG[%d] request %d got matched\0".as_ptr()) as *const u8), (*(hw)).hw_idx, request_id);
 };
}
 };
                rc = tpg_hw_check_hw_state_and_apply_settings_locked(hw, req);
                if ((rc) == ((0 as i32))) {
                    list_del((((&raw mut (*(req)).list)) as *mut list_head));
                    { let __lp = ((&raw mut (*(hw)).waiting_request_q_depth)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                    if (((!((list_empty((((((&raw mut (*(hw)).active_request_q)) as *mut list_head)) as *const list_head))) != 0))) && ((((*(hw)).active_request_q_depth) >= ((((2 as i32)) as u32))))) {
                        active_req = { {
}
((((((((*((((&raw mut (*(hw)).active_request_q)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((104 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut tpg_hw_request) };
                        list_del((((&raw mut (*(active_req)).list)) as *mut list_head));
                        { let __lp = ((&raw mut (*(hw)).active_request_q_depth)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                        tpg_hw_release_vc_slots_locked(hw, active_req);
                    }
                    list_add_tail((((&raw mut (*(req)).list)) as *mut list_head), (((&raw mut (*(hw)).active_request_q)) as *mut list_head));
                    { let __lp = ((&raw mut (*(hw)).active_request_q_depth)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                }
            } else {
                rc = tpg_hw_reapply_from_active_queue_locked(hw, request_id);
            }
        } else {
            { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"tpg_hw_lookup_queues_and_apply_req_locked\0".as_ptr()) as *const u8), (696 as i32), ((b"TPG[%d] got apply for request %d when waiting queue is empty\0".as_ptr()) as *const u8), (*(hw)).hw_idx, request_id);
 };
}
 };
            rc = tpg_hw_reapply_from_active_queue_locked(hw, request_id);
        }
        if ((rc) == ((0 as i32))) {
            { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"tpg_hw_lookup_queues_and_apply_req_locked\0".as_ptr()) as *const u8), (701 as i32), ((b"TPG[%d] Hw Apply done for req %lld\0".as_ptr()) as *const u8), (*(hw)).hw_idx, request_id);
 };
}
 };
        } else {
            { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_lookup_queues_and_apply_req_locked\0".as_ptr()) as *const u8), (703 as i32), ((b"TPG[%d] Hw Apply Failed for req %lld\0".as_ptr()) as *const u8), (*(hw)).hw_idx, request_id);
 };
            rc = ((11 as i32)).wrapping_neg();
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 712
unsafe extern "C" fn tpg_hw_apply_req_from_waiting_queue_locked(mut hw: *mut tpg_hw) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut pos: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut pos_next: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut req: *mut tpg_hw_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_hw_request);
    let mut prev_req: *mut tpg_hw_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_hw_request);
    if (!(!(hw).is_null())) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_apply_req_from_waiting_queue_locked\0".as_ptr()) as *const u8), (721 as i32), ((b"Invalid Params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        { { let __v: *mut list_head = (*((((&raw mut (*(hw)).waiting_request_q)) as *mut list_head))).next; pos = __v; __v }; { let __v: *mut list_head = (*(pos)).next; pos_next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut list_head = pos_next; pos = __v; __v }; { let __v: *mut list_head = (*(pos)).next; pos_next = __v; __v } }; }
            if !((!((list_is_head(((pos) as *const list_head), (((((&raw mut (*(hw)).waiting_request_q)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            req = { {
}
(((((((pos) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((104 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut tpg_hw_request) };
            tpg_hw_apply_settings_to_hw_locked(hw, req);
            list_del(pos);
            { let __lp = ((&raw mut (*(hw)).waiting_request_q_depth)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            if !(prev_req).is_null() {
                tpg_hw_release_vc_slots_locked(hw, prev_req);
            }
            prev_req = req;
        }
    }
    if ((prev_req) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_hw_request))) {
        list_add_tail((((&raw mut (*(prev_req)).list)) as *mut list_head), (((&raw mut (*(hw)).active_request_q)) as *mut list_head));
        { let __lp = ((&raw mut (*(hw)).active_request_q_depth)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    return rc;
}

// source line 744
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tpg_hw_start(mut hw: *mut tpg_hw) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut reg_settings: *mut tpg_reg_settings = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_reg_settings);
    let mut config: *mut tpg_settings_config_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_settings_config_t);
    let mut settings_count: u32 = (0 as u32);
    if (((((!(!(hw).is_null()))) || ((!(!((*(hw)).hw_info).is_null()))))) || ((!(!((*((*(hw)).hw_info)).ops).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(hw)).mutex)) as *mut mutex));
    reg_settings = (*(hw)).register_settings;
    config = (((&raw mut (*(hw)).settings_config)) as *mut tpg_settings_config_t);
    settings_count = core::ptr::read_unaligned(((&raw mut (*(config)).active_count)) as *const u32);
    match (((*((*(hw)).hw_info)).version) as i128) {
        268435456 | 268435457 => '__kf_sw_1: {
            if ((*((*((*(hw)).hw_info)).ops)).start).is_some() {
                (((*((*((*(hw)).hw_info)).ops)).start).unwrap_unchecked())(hw, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            }
            break '__kf_sw_1;
        },
        268435458 | 268435459 | 268435460 | 268435461 => '__kf_sw_1: {
            if ((*((*((*(hw)).hw_info)).ops)).start).is_some() {
                (((*((*((*(hw)).hw_info)).ops)).start).unwrap_unchecked())(hw, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            }
            if ((settings_count) != ((0 as u32))) {
                (((*((*((*(hw)).hw_info)).ops)).write_settings).unwrap_unchecked())(hw, config, reg_settings);
            } else {
                tpg_hw_apply_req_from_waiting_queue_locked(hw);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_start\0".as_ptr()) as *const u8), (783 as i32), ((b"TPG[%d] Unsupported HW Version\0".as_ptr()) as *const u8), (*(hw)).hw_idx);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    mutex_unlock((((&raw mut (*(hw)).mutex)) as *mut mutex));
    return rc;
}

// source line 791
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tpg_hw_stop(mut hw: *mut tpg_hw) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((((!(!(hw).is_null()))) || ((!(!((*(hw)).hw_info).is_null()))))) || ((!(!((*((*(hw)).hw_info)).ops).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(hw)).mutex)) as *mut mutex));
    match (((*((*(hw)).hw_info)).version) as i128) {
        268435456 | 268435457 | 268435458 | 268435459 | 268435460 | 268435461 => '__kf_sw_1: {
            if ((*((*((*(hw)).hw_info)).ops)).stop).is_some() {
                rc = (((*((*((*(hw)).hw_info)).ops)).stop).unwrap_unchecked())(hw, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_stop\0".as_ptr()) as *const u8), (809 as i32), ((b"TPG[%d] hw stop failed %d\0".as_ptr()) as *const u8), (*(hw)).hw_idx, rc);
 };
                    break '__kf_sw_1;
                }
            }
            rc = tpg_hw_soc_disable(hw);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_stop\0".as_ptr()) as *const u8), (816 as i32), ((b"TPG[%d] hw soc disable failed %d\0".as_ptr()) as *const u8), (*(hw)).hw_idx, rc);
 };
                break '__kf_sw_1;
            }
            tpg_hw_free_waiting_requests_locked(hw, ((((1 as i32)).wrapping_neg()) as i64));
            tpg_hw_free_active_requests_locked(hw);
            (*(hw)).last_flush_req = ((((1 as i32)).wrapping_neg()) as i64);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_stop\0".as_ptr()) as *const u8), (825 as i32), ((b"TPG[%d] Unsupported HW Version\0".as_ptr()) as *const u8), (*(hw)).hw_idx);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    mutex_unlock((((&raw mut (*(hw)).mutex)) as *mut mutex));
    return rc;
}

// source line 834
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tpg_hw_acquire(mut hw: *mut tpg_hw, mut acquire: *mut tpg_hw_acquire_args) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((((!(!(hw).is_null()))) || ((!(!((*(hw)).hw_info).is_null()))))) || ((!(!((*((*(hw)).hw_info)).ops).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(hw)).mutex)) as *mut mutex));
    match (((*((*(hw)).hw_info)).version) as i128) {
        268435456 | 268435457 | 268435458 | 268435459 | 268435460 | 268435461 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_acquire\0".as_ptr()) as *const u8), (854 as i32), ((b"TPG[%d] Unsupported HW Version\0".as_ptr()) as *const u8), (*(hw)).hw_idx);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    (*(hw)).last_flush_req = ((((1 as i32)).wrapping_neg()) as i64);
    mutex_unlock((((&raw mut (*(hw)).mutex)) as *mut mutex));
    return rc;
}

// source line 863
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tpg_hw_release(mut hw: *mut tpg_hw) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((((!(!(hw).is_null()))) || ((!(!((*(hw)).hw_info).is_null()))))) || ((!(!((*((*(hw)).hw_info)).ops).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(hw)).mutex)) as *mut mutex));
    match (((*((*(hw)).hw_info)).version) as i128) {
        268435456 | 268435457 | 268435458 | 268435459 | 268435460 | 268435461 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_release\0".as_ptr()) as *const u8), (880 as i32), ((b"TPG[%d] Unsupported HW Version\0".as_ptr()) as *const u8), (*(hw)).hw_idx);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    (*(hw)).last_flush_req = ((((1 as i32)).wrapping_neg()) as i64);
    mutex_unlock((((&raw mut (*(hw)).mutex)) as *mut mutex));
    return rc;
}

// source line 889
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_tpg_clk_level(mut hw: *mut tpg_hw) -> u32 {
    let mut cam_vote_level: u32 = (0 as u32);
    let mut last_valid_vote: u32 = (0 as u32);
    let mut clk: u64 = (0 as u64);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    if (((!(!(hw).is_null()))) || ((!(!((*(hw)).soc_info).is_null())))) {
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    soc_info = (*(hw)).soc_info;
    clk = (*(hw)).tpg_clock;
    {
        cam_vote_level = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cam_vote_level; let __nv = (__old).wrapping_add(1); cam_vote_level = __nv; __old }; }
            if !(((cam_vote_level) < ((((9 as i32)) as u32)))) { break '__kf_loop_1; }
            if (((((*((((&raw mut (*(soc_info)).clk_level_valid)) as *mut bool)).wrapping_offset((cam_vote_level) as isize))) as i32)) != ((1 as i32))) {
                continue '__kf_loop_1;
            }
            if (((((*((((((((&raw mut (*(soc_info)).clk_rate)) as *mut [i32; 32])).wrapping_offset((cam_vote_level) as isize))) as *mut i32)).wrapping_offset(((*(soc_info)).src_clk_idx) as isize))) as u64)) >= (clk)) {
                { cam_print_log((3 as i32), (33 as i32), (3 as i32), ((b"get_tpg_clk_level\0".as_ptr()) as *const u8), (916 as i32), ((b"match detected %s : %llu:%d level : %d\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset(((*(soc_info)).src_clk_idx) as isize)), clk, (*((((((((&raw mut (*(soc_info)).clk_rate)) as *mut [i32; 32])).wrapping_offset((cam_vote_level) as isize))) as *mut i32)).wrapping_offset(((*(soc_info)).src_clk_idx) as isize)), cam_vote_level);
 };
                return cam_vote_level;
            }
            last_valid_vote = cam_vote_level;
        }
    }
    return last_valid_vote;
}

// source line 924
unsafe extern "C" fn tpg_hw_configure_init_settings(mut hw: *mut tpg_hw, mut settings: *mut tpg_hw_initsettings) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut clk_level: i32 = (0 as i32);
    if (((((!(!(hw).is_null()))) || ((!(!((*(hw)).hw_info).is_null()))))) || ((!(!((*((*(hw)).hw_info)).ops).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(hw)).mutex)) as *mut mutex));
    match (((*((*(hw)).hw_info)).version) as i128) {
        268435456 | 268435457 | 268435458 | 268435459 | 268435460 | 268435461 => '__kf_sw_1: {
            clk_level = ((get_tpg_clk_level(hw)) as i32);
            rc = tpg_hw_soc_enable(hw, ((clk_level) as u32), (((1 as i32)) as u32));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_configure_init_settings\0".as_ptr()) as *const u8), (948 as i32), ((b"TPG[%d] hw soc enable failed %d\0".as_ptr()) as *const u8), (*(hw)).hw_idx, rc);
 };
                break '__kf_sw_1;
            }
            if ((*((*((*(hw)).hw_info)).ops)).init).is_some() {
                rc = (((*((*((*(hw)).hw_info)).ops)).init).unwrap_unchecked())(hw, ((settings) as *mut core::ffi::c_void));
            }
            if (rc) != 0 {
                { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_configure_init_settings\0".as_ptr()) as *const u8), (957 as i32), ((b"TPG[%d] hw init failed %d\0".as_ptr()) as *const u8), (*(hw)).hw_idx, rc);
 };
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_configure_init_settings\0".as_ptr()) as *const u8), (962 as i32), ((b"TPG[%d] Unsupported HW Version\0".as_ptr()) as *const u8), (*(hw)).hw_idx);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    mutex_unlock((((&raw mut (*(hw)).mutex)) as *mut mutex));
    return rc;
}

// source line 970
unsafe extern "C" fn tpg_hw_configure_init_settings_v3(mut hw: *mut tpg_hw, mut settings: *mut tpg_hw_initsettings_v3) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut clk_level: i32 = (0 as i32);
    if (((((!(!(hw).is_null()))) || ((!(!((*(hw)).hw_info).is_null()))))) || ((!(!((*((*(hw)).hw_info)).ops).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(hw)).mutex)) as *mut mutex));
    match (((*((*(hw)).hw_info)).version) as i128) {
        268435456 | 268435457 | 268435458 | 268435459 | 268435460 | 268435461 => '__kf_sw_1: {
            clk_level = ((get_tpg_clk_level(hw)) as i32);
            rc = tpg_hw_soc_enable(hw, ((clk_level) as u32), (((1 as i32)) as u32));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_configure_init_settings_v3\0".as_ptr()) as *const u8), (992 as i32), ((b"TPG[%d] hw soc enable failed %d\0".as_ptr()) as *const u8), (*(hw)).hw_idx, rc);
 };
                break '__kf_sw_1;
            }
            if ((*((*((*(hw)).hw_info)).ops)).init).is_some() {
                rc = (((*((*((*(hw)).hw_info)).ops)).init).unwrap_unchecked())(hw, ((settings) as *mut core::ffi::c_void));
            }
            if (rc) != 0 {
                { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_configure_init_settings_v3\0".as_ptr()) as *const u8), (1001 as i32), ((b"TPG[%d] hw init failed %d\0".as_ptr()) as *const u8), (*(hw)).hw_idx, rc);
 };
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_configure_init_settings_v3\0".as_ptr()) as *const u8), (1006 as i32), ((b"TPG[%d] Unsupported HW Version\0".as_ptr()) as *const u8), (*(hw)).hw_idx);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    mutex_unlock((((&raw mut (*(hw)).mutex)) as *mut mutex));
    return rc;
}

// source line 1015
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tpg_hw_config(mut hw: *mut tpg_hw, mut config_cmd: u32, mut config_args: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((((!(!(hw).is_null()))) || ((!(!((*(hw)).hw_info).is_null()))))) || ((!(!((*((*(hw)).hw_info)).ops).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    match ((config_cmd) as i128) {
        1 => '__kf_sw_1: {
            if ((core::ptr::read_unaligned(((&raw mut ((*(hw)).settings_config).active_count)) as *const u32)) != ((0 as u32))) {
                tpg_hw_configure_init_settings_v3(hw, ((config_args) as *mut tpg_hw_initsettings_v3));
            } else {
                if (((*(hw)).stream_version) == ((((1 as i32)) as u32))) {
                    tpg_hw_configure_init_settings(hw, ((config_args) as *mut tpg_hw_initsettings));
                } else {
                    if (((*(hw)).stream_version) == ((((3 as i32)) as u32))) {
                        tpg_hw_configure_init_settings_v3(hw, ((config_args) as *mut tpg_hw_initsettings_v3));
                    }
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_config\0".as_ptr()) as *const u8), (1042 as i32), ((b"TPG[%d] Unsupported hw config command\0".as_ptr()) as *const u8), (*(hw)).hw_idx);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 1049
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tpg_hw_copy_settings_config(mut hw: *mut tpg_hw, mut settings: *mut tpg_settings_config_t) -> i32 {
    let mut reg_settings: *mut tpg_reg_settings = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_reg_settings);
    let mut num_settings_array: u32 = 0 as u32;
    if (((!(!(hw).is_null()))) || ((!(!(settings).is_null())))) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_copy_settings_config\0".as_ptr()) as *const u8), (1057 as i32), ((b"invalid parameter\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    num_settings_array = core::ptr::read_unaligned(((&raw mut (*(settings)).settings_array_size)) as *const u32);
    (*(hw)).register_settings = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((((32u64)).wrapping_mul(((num_settings_array) as u64))), (3264 as u32), ((b"tpg_hw_copy_settings_config\0".as_ptr()) as *const u8), (1064 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((((32u64)).wrapping_mul(((num_settings_array) as u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((((32u64)).wrapping_mul(((num_settings_array) as u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut tpg_reg_settings);
    if (((*(hw)).register_settings) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_reg_settings))) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_copy_settings_config\0".as_ptr()) as *const u8), (1067 as i32), ((b"unable to allocate memory\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    reg_settings = (((((settings) as *mut u8)).wrapping_offset((core::ptr::read_unaligned(((&raw mut (*(settings)).settings_array_offset)) as *const u32)) as isize)) as *mut tpg_reg_settings);
    mutex_lock((((&raw mut (*(hw)).mutex)) as *mut mutex));
    memcpy((((((&raw mut (*(hw)).settings_config)) as *mut tpg_settings_config_t)) as *mut core::ffi::c_void), ((settings) as *const core::ffi::c_void), (48u64));
    memcpy((((*(hw)).register_settings) as *mut core::ffi::c_void), ((reg_settings) as *const core::ffi::c_void), (((32u64)).wrapping_mul(((num_settings_array) as u64))));
    mutex_unlock((((&raw mut (*(hw)).mutex)) as *mut mutex));
    return (0 as i32);
}

// source line 1086
unsafe extern "C" fn assign_vc_slot(mut hw: *mut tpg_hw, mut vc: i32, mut req: *mut tpg_hw_request, mut stream: *mut tpg_hw_stream) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut i: i32 = (0 as i32);
    let mut slot_matched: i32 = (0 as i32);
    if (((((!(!(hw).is_null()))) || ((!(!(stream).is_null()))))) || ((!(!(req).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*((*(hw)).hw_info)).max_vc_channels))) { break '__kf_loop_1; }
            if ((((*((*(req)).vc_slots).wrapping_offset((i) as isize))).vc) == (vc)) {
                slot_matched = (1 as i32);
                if ((((((*((*(req)).vc_slots).wrapping_offset((i) as isize))).stream_count) as u32)) < ((*((*(hw)).hw_info)).max_dt_channels_per_vc)) {
                    list_add_tail((((&raw mut (*(stream)).list)) as *mut list_head), (((&raw mut ((*((*(req)).vc_slots).wrapping_offset((i) as isize))).head)) as *mut list_head));
                    { let __lp = ((&raw mut ((*((*(req)).vc_slots).wrapping_offset((i) as isize))).stream_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    ((*((*(req)).vc_slots).wrapping_offset((i) as isize))).vc = vc;
                    rc = (0 as i32);
                    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"assign_vc_slot\0".as_ptr()) as *const u8), (1109 as i32), ((b"vc[%d]dt[%d]=>slot[%d]\0".as_ptr()) as *const u8), vc, ((core::ptr::read_unaligned(((&raw mut ((*(stream)).stream).dt)) as *const u16)) as i32), i);
 };
}
 };
                    break '__kf_loop_1;
                } else {
                    rc = ((22 as i32)).wrapping_neg();
                    { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"assign_vc_slot\0".as_ptr()) as *const u8), (1120 as i32), ((b"vc[%d]dt[%d]=>slot[%d] is overlfown\0".as_ptr()) as *const u8), vc, ((core::ptr::read_unaligned(((&raw mut ((*(stream)).stream).dt)) as *const u16)) as i32), i);
 };
                    break '__kf_loop_1;
                }
            }
            if ((((*((*(req)).vc_slots).wrapping_offset((i) as isize))).vc) == (((1 as i32)).wrapping_neg())) {
                list_add_tail((((&raw mut (*(stream)).list)) as *mut list_head), (((&raw mut ((*((*(req)).vc_slots).wrapping_offset((i) as isize))).head)) as *mut list_head));
                { let __lp = ((&raw mut ((*((*(req)).vc_slots).wrapping_offset((i) as isize))).stream_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                ((*((*(req)).vc_slots).wrapping_offset((i) as isize))).vc = vc;
                { let __lp = ((&raw mut (*(req)).vc_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                rc = (0 as i32);
                { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"assign_vc_slot\0".as_ptr()) as *const u8), (1135 as i32), ((b"vc[%d]dt[%d]=>slot[%d]\0".as_ptr()) as *const u8), vc, ((core::ptr::read_unaligned(((&raw mut ((*(stream)).stream).dt)) as *const u16)) as i32), i);
 };
}
 };
                break '__kf_loop_1;
            }
        }
    }
    if ((((slot_matched) == ((0 as i32)))) && (((rc) != ((0 as i32))))) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"assign_vc_slot\0".as_ptr()) as *const u8), (1140 as i32), ((b"No slot matched\0".as_ptr()) as *const u8));
 };
    }
    return rc;
}

// source line 1145
unsafe extern "C" fn assign_vc_slot_v3(mut hw: *mut tpg_hw, mut vc: i32, mut req: *mut tpg_hw_request, mut stream: *mut tpg_hw_stream_v3) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut i: i32 = (0 as i32);
    let mut slot_matched: i32 = (0 as i32);
    if (((((!(!(hw).is_null()))) || ((!(!(stream).is_null()))))) || ((!(!(req).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*((*(hw)).hw_info)).max_vc_channels))) { break '__kf_loop_1; }
            if ((((*((*(req)).vc_slots).wrapping_offset((i) as isize))).vc) == (vc)) {
                slot_matched = (1 as i32);
                if ((((((*((*(req)).vc_slots).wrapping_offset((i) as isize))).stream_count) as u32)) < ((*((*(hw)).hw_info)).max_dt_channels_per_vc)) {
                    list_add_tail((((&raw mut (*(stream)).list)) as *mut list_head), (((&raw mut ((*((*(req)).vc_slots).wrapping_offset((i) as isize))).head)) as *mut list_head));
                    { let __lp = ((&raw mut ((*((*(req)).vc_slots).wrapping_offset((i) as isize))).stream_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    ((*((*(req)).vc_slots).wrapping_offset((i) as isize))).vc = vc;
                    rc = (0 as i32);
                    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"assign_vc_slot_v3\0".as_ptr()) as *const u8), (1170 as i32), ((b"vc[%d]dt[%d]=>slot[%d]\0".as_ptr()) as *const u8), vc, ((core::ptr::read_unaligned(((&raw mut ((*(stream)).stream).dt)) as *const u16)) as i32), i);
 };
}
 };
                } else {
                    rc = ((22 as i32)).wrapping_neg();
                    { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"assign_vc_slot_v3\0".as_ptr()) as *const u8), (1180 as i32), ((b"vc[%d]dt[%d]=>slot[%d] is overlfown\0".as_ptr()) as *const u8), vc, ((core::ptr::read_unaligned(((&raw mut ((*(stream)).stream).dt)) as *const u16)) as i32), i);
 };
                }
                break '__kf_loop_1;
            }
            if ((((*((*(req)).vc_slots).wrapping_offset((i) as isize))).vc) == (((1 as i32)).wrapping_neg())) {
                list_add_tail((((&raw mut (*(stream)).list)) as *mut list_head), (((&raw mut ((*((*(req)).vc_slots).wrapping_offset((i) as isize))).head)) as *mut list_head));
                { let __lp = ((&raw mut ((*((*(req)).vc_slots).wrapping_offset((i) as isize))).stream_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                ((*((*(req)).vc_slots).wrapping_offset((i) as isize))).vc = vc;
                { let __lp = ((&raw mut (*(req)).vc_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                rc = (0 as i32);
                { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"assign_vc_slot_v3\0".as_ptr()) as *const u8), (1195 as i32), ((b"vc[%d]dt[%d]=>slot[%d]\0".as_ptr()) as *const u8), vc, ((core::ptr::read_unaligned(((&raw mut ((*(stream)).stream).dt)) as *const u16)) as i32), i);
 };
}
 };
                break '__kf_loop_1;
            }
        }
    }
    if ((((slot_matched) == ((0 as i32)))) && (((rc) != ((0 as i32))))) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"assign_vc_slot_v3\0".as_ptr()) as *const u8), (1200 as i32), ((b"No slot matched\0".as_ptr()) as *const u8));
 };
    }
    return rc;
}

// source line 1204
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tpg_hw_free_request(mut hw: *mut tpg_hw, mut req: *mut tpg_hw_request) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((!(!(hw).is_null()))) || ((!(!(req).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(hw)).mutex)) as *mut mutex));
    rc = tpg_hw_release_vc_slots_locked(hw, req);
    mutex_unlock((((&raw mut (*(hw)).mutex)) as *mut mutex));
    return rc;
}

// source line 1219
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tpg_hw_reset(mut hw: *mut tpg_hw) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut flags: u64 = 0 as u64;
    if (!(!(hw).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"tpg_hw_reset\0".as_ptr()) as *const u8), (1226 as i32), ((b"TPG HW reset\0".as_ptr()) as *const u8));
 };
}
 };
    mutex_lock((((&raw mut (*(hw)).mutex)) as *mut mutex));
    rc = tpg_hw_free_waiting_requests_locked(hw, ((((1 as i32)).wrapping_neg()) as i64));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_reset\0".as_ptr()) as *const u8), (1233 as i32), ((b"TPG[%d] unable to free up the pending requests\0".as_ptr()) as *const u8), (*(hw)).hw_idx);
 };
    }
    if (((*(hw)).state) != ((0 as u32))) {
        rc = cam_soc_util_disable_platform_resource((*(hw)).soc_info, ((1 as i32)).wrapping_neg(), ((1 as i32)) != 0, ((0 as i32)) != 0);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_reset\0".as_ptr()) as *const u8), (1239 as i32), ((b"TPG[%d] Disable platform failed %d\0".as_ptr()) as *const u8), (*(hw)).hw_idx, rc);
 };
        }
        rc = cam_cpas_stop((*(hw)).cpas_handle);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_reset\0".as_ptr()) as *const u8), (1243 as i32), ((b"TPG[%d] CPAS stop failed\0".as_ptr()) as *const u8), (*(hw)).hw_idx);
 };
        }
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(hw)).hw_state_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        (*(hw)).state = (0 as u32);
        (*(hw)).last_flush_req = ((((1 as i32)).wrapping_neg()) as i64);
        spin_unlock_irqrestore((((&raw mut (*(hw)).hw_state_lock)) as *mut spinlock), flags);
    }
    rc = tpg_hw_free_active_requests_locked(hw);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_reset\0".as_ptr()) as *const u8), (1254 as i32), ((b"TPG[%d] unable to free up the active requests\0".as_ptr()) as *const u8), (*(hw)).hw_idx);
 };
    }
    mutex_unlock((((&raw mut (*(hw)).mutex)) as *mut mutex));
    return rc;
}

// source line 1261
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tpg_hw_add_stream(mut hw: *mut tpg_hw, mut req: *mut tpg_hw_request, mut cmd: *mut tpg_stream_config_t) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut stream: *mut tpg_hw_stream = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_hw_stream);
    if (((((!(!(hw).is_null()))) || ((!(!(req).is_null()))))) || ((!(!(cmd).is_null())))) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_add_stream\0".as_ptr()) as *const u8), (1269 as i32), ((b"Invalid params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(hw)).stream_version = (((1 as i32)) as u32);
    mutex_lock((((&raw mut (*(hw)).mutex)) as *mut mutex));
    stream = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((128u64), (3264 as u32), ((b"tpg_hw_add_stream\0".as_ptr()) as *const u8), (1275 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((128u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((128u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut tpg_hw_stream);
    if (!(!(stream).is_null())) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_add_stream\0".as_ptr()) as *const u8), (1278 as i32), ((b"TPG[%d] stream allocation failed\0".as_ptr()) as *const u8), (*(hw)).hw_idx);
 };
        mutex_unlock((((&raw mut (*(hw)).mutex)) as *mut mutex));
        return ((12 as i32)).wrapping_neg();
    }
    memcpy((((((&raw mut (*(stream)).stream)) as *mut tpg_stream_config_t)) as *mut core::ffi::c_void), ((cmd) as *const core::ffi::c_void), (105u64));
    rc = assign_vc_slot(hw, ((core::ptr::read_unaligned(((&raw mut ((*(stream)).stream).vc)) as *const u16)) as i32), req, stream);
    mutex_unlock((((&raw mut (*(hw)).mutex)) as *mut mutex));
    return rc;
}

// source line 1291
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tpg_hw_add_request(mut hw: *mut tpg_hw, mut req: *mut tpg_hw_request) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((!(!(hw).is_null()))) || ((!(!(req).is_null())))) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_add_request\0".as_ptr()) as *const u8), (1297 as i32), ((b"Invalid params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(hw)).mutex)) as *mut mutex));
    if (((*(hw)).waiting_request_q_depth) <= ((((32 as i32)) as u32))) {
        list_add_tail((((&raw mut (*(req)).list)) as *mut list_head), (((&raw mut (*(hw)).waiting_request_q)) as *mut list_head));
        { let __lp = ((&raw mut (*(hw)).waiting_request_q_depth)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } else {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_add_request\0".as_ptr()) as *const u8), (1305 as i32), ((b"waiting queue size is exceed\0".as_ptr()) as *const u8));
 };
    }
    mutex_unlock((((&raw mut (*(hw)).mutex)) as *mut mutex));
    return rc;
}

// source line 1311
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tpg_hw_create_request(mut hw: *mut tpg_hw, mut request_id: u64) -> *mut tpg_hw_request {
    let mut req: *mut tpg_hw_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_hw_request);
    let mut num_vc_channels: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err_exit_1: {
        req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_hw_request);
        if (!(!(hw).is_null())) {
            { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_create_request\0".as_ptr()) as *const u8), (1319 as i32), ((b"Invalid params\0".as_ptr()) as *const u8));
 };
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_hw_request);
        }
        req = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((120u64), (3264 as u32), ((b"tpg_hw_create_request\0".as_ptr()) as *const u8), (1324 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((120u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((120u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut tpg_hw_request);
        if (!(!(req).is_null())) {
            { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_create_request\0".as_ptr()) as *const u8), (1326 as i32), ((b"TPG[%d] request allocation failed\0".as_ptr()) as *const u8), (*(hw)).hw_idx);
 };
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_hw_request);
        }
        (*(req)).request_id = request_id;
        num_vc_channels = (*((*(hw)).hw_info)).max_vc_channels;
        (*(req)).vc_slots = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(((((num_vc_channels) as u64)).wrapping_mul((32u64))), (3264 as u32), ((b"tpg_hw_create_request\0".as_ptr()) as *const u8), (1334 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof(((((num_vc_channels) as u64)).wrapping_mul((32u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof(((((num_vc_channels) as u64)).wrapping_mul((32u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } } }) } else { { { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = _kvmalloc_array_node_noprof(((num_vc_channels) as u64), (32u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__3 = _kvmalloc_array_node_noprof(((num_vc_channels) as u64), (32u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__3 } } })) as *mut tpg_vc_slot_info);
        (*(req)).vc_count = (0 as u32);
        if (!(!((*(req)).vc_slots).is_null())) {
            { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_create_request\0".as_ptr()) as *const u8), (1339 as i32), ((b"TPG[%d] vc slot allocation failed\0".as_ptr()) as *const u8), (*(hw)).hw_idx);
 };
            break '__lbl_err_exit_1;
        }
        INIT_LIST_HEAD((((&raw mut (*(req)).list)) as *mut list_head));
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*((*(hw)).hw_info)).max_vc_channels))) { break '__kf_loop_1; }
                ((*((*(req)).vc_slots).wrapping_offset((i) as isize))).slot_id = ((i) as i32);
                ((*((*(req)).vc_slots).wrapping_offset((i) as isize))).vc = ((1 as i32)).wrapping_neg();
                ((*((*(req)).vc_slots).wrapping_offset((i) as isize))).stream_count = (0 as i32);
                INIT_LIST_HEAD((((&raw mut ((*((*(req)).vc_slots).wrapping_offset((i) as isize))).head)) as *mut list_head));
            }
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"tpg_hw_create_request\0".as_ptr()) as *const u8), (1352 as i32), ((b"TPG[%d] request(%lld) allocated success\0".as_ptr()) as *const u8), (*(hw)).hw_idx, request_id);
 };
}
 };
        return req;
    } // label: err_exit_1
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((req) as *const core::ffi::c_void)); } } else { { kvfree(((req) as *const core::ffi::c_void)); } });
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_hw_request);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_hw_request)
}

// source line 1359
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tpg_hw_request_set_opcode(mut req: *mut tpg_hw_request, mut opcode: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(req).is_null())) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_request_set_opcode\0".as_ptr()) as *const u8), (1366 as i32), ((b"Invalid params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    match ((opcode) as i128) {
        1 => '__kf_sw_1: {
            (*(req)).request_type = (1 as i32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (*(req)).request_type = (0 as i32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (*(req)).request_type = (2 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            (*(req)).request_type = (0 as i32);
            break '__kf_sw_1;
        },
    }
    { cam_print_log((3 as i32), (33 as i32), (3 as i32), ((b"tpg_hw_request_set_opcode\0".as_ptr()) as *const u8), (1385 as i32), ((b"req[%d] type = %d\0".as_ptr()) as *const u8), (*(req)).request_id, (*(req)).request_type);
 };
    return rc;
}

// source line 1389
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tpg_hw_apply(mut hw: *mut tpg_hw, mut request_id: u64) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(hw).is_null())) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_apply\0".as_ptr()) as *const u8), (1396 as i32), ((b"Invalid params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(hw)).mutex)) as *mut mutex));
    rc = tpg_hw_lookup_queues_and_apply_req_locked(hw, request_id);
    mutex_unlock((((&raw mut (*(hw)).mutex)) as *mut mutex));
    return rc;
}

// source line 1404
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tpg_hw_add_stream_v3(mut hw: *mut tpg_hw, mut req: *mut tpg_hw_request, mut cmd: *mut tpg_stream_config_v3_t) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut stream: *mut tpg_hw_stream_v3 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_hw_stream_v3);
    if (((((!(!(hw).is_null()))) || ((!(!(req).is_null()))))) || ((!(!(cmd).is_null())))) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_add_stream_v3\0".as_ptr()) as *const u8), (1413 as i32), ((b"Invalid params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(hw)).stream_version = (((3 as i32)) as u32);
    mutex_lock((((&raw mut (*(hw)).mutex)) as *mut mutex));
    stream = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((1176u64), (3264 as u32), ((b"tpg_hw_add_stream_v3\0".as_ptr()) as *const u8), (1419 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((1176u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((1176u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut tpg_hw_stream_v3);
    if (!(!(stream).is_null())) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_add_stream_v3\0".as_ptr()) as *const u8), (1422 as i32), ((b"TPG[%d] stream allocation failed\0".as_ptr()) as *const u8), (*(hw)).hw_idx);
 };
        mutex_unlock((((&raw mut (*(hw)).mutex)) as *mut mutex));
        return ((12 as i32)).wrapping_neg();
    }
    memcpy((((((&raw mut (*(stream)).stream)) as *mut tpg_stream_config_v3_t)) as *mut core::ffi::c_void), ((cmd) as *const core::ffi::c_void), (1160u64));
    rc = assign_vc_slot_v3(hw, ((core::ptr::read_unaligned(((&raw mut ((*(stream)).stream).vc)) as *const u16)) as i32), req, stream);
    mutex_unlock((((&raw mut (*(hw)).mutex)) as *mut mutex));
    return rc;
}

// source line 1435
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tpg_hw_flush_requests(mut hw: *mut tpg_hw, mut last_flushed_req: u32, mut is_flush_all: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut pos: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut pos_next: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut req: *mut tpg_hw_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_hw_request);
    let mut is_request_flushed: bool = ((0 as i32)) != 0;
    if (!(!(hw).is_null())) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_flush_requests\0".as_ptr()) as *const u8), (1446 as i32), ((b"Invalid tpg_hw param\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(hw)).mutex)) as *mut mutex));
    if is_flush_all {
        rc = tpg_hw_free_waiting_requests_locked(hw, ((last_flushed_req) as i64));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_flush_requests\0".as_ptr()) as *const u8), (1455 as i32), ((b"TPG[%d] unable to free the pending requests\0".as_ptr()) as *const u8), (*(hw)).hw_idx);
 };
        }
        (*(hw)).last_flush_req = ((last_flushed_req) as i64);
        { cam_print_log((3 as i32), (33 as i32), (3 as i32), ((b"tpg_hw_flush_requests\0".as_ptr()) as *const u8), (1460 as i32), ((b"TPG[%d] Last Req pending to be flushed: %lld\0".as_ptr()) as *const u8), (*(hw)).hw_idx, (*(hw)).last_flush_req);
 };
    } else {
        {
            { { let __v: *mut list_head = (*((((&raw mut (*(hw)).waiting_request_q)) as *mut list_head))).next; pos = __v; __v }; { let __v: *mut list_head = (*(pos)).next; pos_next = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut list_head = pos_next; pos = __v; __v }; { let __v: *mut list_head = (*(pos)).next; pos_next = __v; __v } }; }
                if !((!((list_is_head(((pos) as *const list_head), (((((&raw mut (*(hw)).waiting_request_q)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                req = { {
}
(((((((pos) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((104 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut tpg_hw_request) };
                if (((*(req)).request_id) == (((last_flushed_req) as u64))) {
                    list_del(pos);
                    { let __lp = ((&raw mut (*(hw)).waiting_request_q_depth)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                    is_request_flushed = ((1 as i32)) != 0;
                    tpg_hw_release_vc_slots_locked(hw, req);
                    { cam_print_log((3 as i32), (33 as i32), (3 as i32), ((b"tpg_hw_flush_requests\0".as_ptr()) as *const u8), (1471 as i32), ((b"TPG[%d] Req[%lld] deleted from wait_queue\0".as_ptr()) as *const u8), (*(hw)).hw_idx, (*(req)).request_id);
 };
                    break '__kf_loop_1;
                }
            }
        }
        if (!(is_request_flushed)) {
            { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_flush_requests\0".as_ptr()) as *const u8), (1477 as i32), ((b"TPG[%d] Flush req_id[%lld] not found in waiting queue\0".as_ptr()) as *const u8), (*(hw)).hw_idx, last_flushed_req);
 };
            rc = ((22 as i32)).wrapping_neg();
        }
    }
    mutex_unlock((((&raw mut (*(hw)).mutex)) as *mut mutex));
    return rc;
}

