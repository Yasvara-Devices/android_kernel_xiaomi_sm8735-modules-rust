// ===========================================================================
// LAYER 1: Module Core Logic — cam_cpastop_hw
// Source: qcom/opensource/camera-kernel/drivers/cam_cpas/cpas_top/cam_cpastop_hw.c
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
    #[unsafe(no_mangle)]
    pub static mut camnoc_info: [*mut cam_camnoc_info; 3] = [(core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_camnoc_info); 3];
    #[unsafe(no_mangle)]
    pub static mut cpas_info: *mut cam_cpas_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_info);
    #[unsafe(no_mangle)]
    pub static mut qchannel_info: *mut cam_cpas_camnoc_qchannel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_camnoc_qchannel);
    #[unsafe(no_mangle)]
    pub static mut cpas_top_info: *mut cam_cpas_top_regs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_top_regs);
    pub static mut camnoc_slave_err_code: [*const u8; 8] = unsafe { { let mut __init: [*const u8; 8] = core::mem::zeroed();
__init[0] = ((b"Target Error\0".as_ptr()) as *const u8);
__init[1] = ((b"Address decode error\0".as_ptr()) as *const u8);
__init[2] = ((b"Unsupported request\0".as_ptr()) as *const u8);
__init[3] = ((b"Disconnected target\0".as_ptr()) as *const u8);
__init[4] = ((b"Security violation\0".as_ptr()) as *const u8);
__init[5] = ((b"Hidden security violation\0".as_ptr()) as *const u8);
__init[6] = ((b"Timeout Error\0".as_ptr()) as *const u8);
__init[7] = ((b"Unknown Error\0".as_ptr()) as *const u8);
__init } };
    pub static cam_cpas_hw_version_map: [[u32; 6]; 18] = unsafe { { let mut __init: [[u32; 6]; 18] = core::mem::zeroed();
__init[0][0] = (((1376512 as i32)) as u32);
__init[0][1] = (0 as u32);
__init[0][2] = (0 as u32);
__init[0][3] = (0 as u32);
__init[0][4] = (0 as u32);
__init[0][5] = (0 as u32);
__init[1][0] = (((1507584 as i32)) as u32);
__init[1][1] = (0 as u32);
__init[1][2] = (((1507600 as i32)) as u32);
__init[1][3] = (((1507616 as i32)) as u32);
__init[1][4] = (0 as u32);
__init[1][5] = (((1507840 as i32)) as u32);
__init[2][0] = (((1528064 as i32)) as u32);
__init[2][1] = (((1528065 as i32)) as u32);
__init[2][2] = (0 as u32);
__init[2][3] = (((1528096 as i32)) as u32);
__init[2][4] = (((1528112 as i32)) as u32);
__init[2][5] = (0 as u32);
__init[3][0] = (((4718848 as i32)) as u32);
__init[3][1] = (0 as u32);
__init[3][2] = (0 as u32);
__init[3][3] = (0 as u32);
__init[3][4] = (0 as u32);
__init[3][5] = (0 as u32);
__init[4][0] = (((5767424 as i32)) as u32);
__init[4][1] = (0 as u32);
__init[4][2] = (0 as u32);
__init[4][3] = (0 as u32);
__init[4][4] = (0 as u32);
__init[4][5] = (0 as u32);
__init[5][0] = (((5374208 as i32)) as u32);
__init[5][1] = (0 as u32);
__init[5][2] = (0 as u32);
__init[5][3] = (0 as u32);
__init[5][4] = (0 as u32);
__init[5][5] = (0 as u32);
__init[6][0] = (((5505280 as i32)) as u32);
__init[6][1] = (0 as u32);
__init[6][2] = (0 as u32);
__init[6][3] = (0 as u32);
__init[6][4] = (0 as u32);
__init[6][5] = (0 as u32);
__init[7][0] = (((5525760 as i32)) as u32);
__init[7][1] = (0 as u32);
__init[7][2] = (0 as u32);
__init[7][3] = (0 as u32);
__init[7][4] = (0 as u32);
__init[7][5] = (0 as u32);
__init[8][0] = (((5701888 as i32)) as u32);
__init[8][1] = (0 as u32);
__init[8][2] = (0 as u32);
__init[8][3] = (0 as u32);
__init[8][4] = (0 as u32);
__init[8][5] = (((5702144 as i32)) as u32);
__init[9][0] = (((6816000 as i32)) as u32);
__init[9][1] = (0 as u32);
__init[9][2] = (((6816016 as i32)) as u32);
__init[9][3] = (0 as u32);
__init[9][4] = (0 as u32);
__init[9][5] = (0 as u32);
__init[10][0] = (((1462528 as i32)) as u32);
__init[10][1] = (0 as u32);
__init[10][2] = (0 as u32);
__init[10][3] = (0 as u32);
__init[10][4] = (0 as u32);
__init[10][5] = (0 as u32);
__init[11][0] = (((7864576 as i32)) as u32);
__init[11][1] = (0 as u32);
__init[11][2] = (0 as u32);
__init[11][3] = (0 as u32);
__init[11][4] = (0 as u32);
__init[11][5] = (0 as u32);
__init[12][0] = (0 as u32);
__init[12][1] = (0 as u32);
__init[12][2] = (0 as u32);
__init[12][3] = (0 as u32);
__init[12][4] = (0 as u32);
__init[12][5] = (((6554112 as i32)) as u32);
__init[13][0] = (((8913152 as i32)) as u32);
__init[13][1] = (0 as u32);
__init[13][2] = (0 as u32);
__init[13][3] = (0 as u32);
__init[13][4] = (0 as u32);
__init[13][5] = (0 as u32);
__init[14][0] = (((9961728 as i32)) as u32);
__init[14][1] = (0 as u32);
__init[14][2] = (0 as u32);
__init[14][3] = (0 as u32);
__init[14][4] = (0 as u32);
__init[14][5] = (0 as u32);
__init[15][0] = (((17301760 as i32)) as u32);
__init[15][1] = (0 as u32);
__init[15][2] = (0 as u32);
__init[15][3] = (0 as u32);
__init[15][4] = (0 as u32);
__init[15][5] = (0 as u32);
__init[16][0] = (((9916672 as i32)) as u32);
__init[16][1] = (0 as u32);
__init[16][2] = (0 as u32);
__init[16][3] = (0 as u32);
__init[16][4] = (0 as u32);
__init[16][5] = (0 as u32);
__init[17][0] = (0 as u32);
__init[17][1] = (0 as u32);
__init[17][2] = (((9896208 as i32)) as u32);
__init[17][3] = (0 as u32);
__init[17][4] = (0 as u32);
__init[17][5] = (0 as u32);
__init } };
    pub static mut cam975_cpas100_camnoc_info_rt: cam_camnoc_info = unsafe { { let mut __init: cam_camnoc_info = core::mem::zeroed();
__init.specific = (((((((&raw mut (cam_cpas_v975_100_camnoc_specific_rt))) as *mut cam_camnoc_specific)).wrapping_offset(((0 as i32)) as isize))) as *mut cam_camnoc_specific);
__init.specific_size = (((5 as u64)) as i32);
__init.irq_sbm = (((&raw mut (cam_cpas_v975_100_irq_sbm_rt))) as *mut cam_camnoc_irq_sbm);
__init.irq_err = (((((((&raw mut (cam_cpas_v975_100_irq_err_rt))) as *mut cam_camnoc_irq_err)).wrapping_offset(((0 as i32)) as isize))) as *mut cam_camnoc_irq_err);
__init.irq_err_size = (((5 as u64)) as i32);
__init.err_logger = (((&raw mut (cam975_cpas100_err_logger_offsets))) as *mut cam_camnoc_err_logger_info);
__init.errata_wa_list = (((&raw mut (cam975_cpas100_errata_wa_list))) as *mut cam_cpas_hw_errata_wa_list);
__init.test_irq_info.sbm_enable_mask = (((32 as i32)) as u32);
__init.test_irq_info.sbm_clear_mask = (((4 as i32)) as u32);
__init } };
    pub static mut cam_cpas_v975_100_camnoc_specific_rt: [cam_camnoc_specific; 5] = unsafe { { let mut __init: [cam_camnoc_specific; 5] = core::mem::zeroed();
__init[0].port_name = ((b"RT0-TFE0,1_FULL_DS2_PDAF1_TFE2_RDI_IR_DS4_DS16\0".as_ptr()) as *const u8);
__init[0].enable = ((1 as i32)) != 0;
__init[0].priority_lut_low.enable = ((1 as i32)) != 0;
__init[0].priority_lut_low.access_type = (((2 as i32)) as u32);
__init[0].priority_lut_low.masked_value = ((0 as i32)) != 0;
__init[0].priority_lut_low.offset = (((17968 as i32)) as u32);
__init[0].priority_lut_low.value = (((1700091204 as i32)) as u32);
__init[0].priority_lut_high.enable = ((1 as i32)) != 0;
__init[0].priority_lut_high.access_type = (((2 as i32)) as u32);
__init[0].priority_lut_high.masked_value = ((0 as i32)) != 0;
__init[0].priority_lut_high.offset = (((17972 as i32)) as u32);
__init[0].priority_lut_high.value = (((1717986918 as i32)) as u32);
__init[0].urgency.enable = ((1 as i32)) != 0;
__init[0].urgency.access_type = (((2 as i32)) as u32);
__init[0].urgency.masked_value = ((0 as i32)) != 0;
__init[0].urgency.offset = (((17976 as i32)) as u32);
__init[0].urgency.value = (((7744 as i32)) as u32);
__init[0].danger_lut.enable = ((1 as i32)) != 0;
__init[0].danger_lut.access_type = (((2 as i32)) as u32);
__init[0].danger_lut.masked_value = ((0 as i32)) != 0;
__init[0].danger_lut.offset = (((17984 as i32)) as u32);
__init[0].danger_lut.value = (4294967040 as u32);
__init[0].safe_lut.enable = ((1 as i32)) != 0;
__init[0].safe_lut.access_type = (((2 as i32)) as u32);
__init[0].safe_lut.masked_value = ((0 as i32)) != 0;
__init[0].safe_lut.offset = (((17992 as i32)) as u32);
__init[0].safe_lut.value = (((15 as i32)) as u32);
__init[0].ubwc_ctl.enable = ((0 as i32)) != 0;
__init[0].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[0].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[0].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[0].dynattr_mainctl.offset = (((19976 as i32)) as u32);
__init[0].dynattr_mainctl.value = (0 as u32);
__init[0].qosgen_mainctl.enable = ((0 as i32)) != 0;
__init[0].qosgen_mainctl.access_type = (((2 as i32)) as u32);
__init[0].qosgen_mainctl.masked_value = ((0 as i32)) != 0;
__init[0].qosgen_mainctl.offset = (((16392 as i32)) as u32);
__init[0].qosgen_mainctl.value = (0 as u32);
__init[0].qosgen_shaping_low.enable = ((0 as i32)) != 0;
__init[0].qosgen_shaping_low.access_type = (((2 as i32)) as u32);
__init[0].qosgen_shaping_low.masked_value = ((0 as i32)) != 0;
__init[0].qosgen_shaping_low.offset = (((16416 as i32)) as u32);
__init[0].qosgen_shaping_low.value = (0 as u32);
__init[0].qosgen_shaping_high.enable = ((0 as i32)) != 0;
__init[0].qosgen_shaping_high.access_type = (((2 as i32)) as u32);
__init[0].qosgen_shaping_high.masked_value = ((0 as i32)) != 0;
__init[0].qosgen_shaping_high.offset = (((16420 as i32)) as u32);
__init[0].qosgen_shaping_high.value = (0 as u32);
__init[0].maxwr_low.enable = ((1 as i32)) != 0;
__init[0].maxwr_low.access_type = (0 as u32);
__init[0].maxwr_low.masked_value = ((0 as i32)) != 0;
__init[0].maxwr_low.offset = (((17952 as i32)) as u32);
__init[0].maxwr_low.value = (0 as u32);
__init[1].port_name = ((b"RT1-TFE0,1,2_PDAF_FD_IFE_LITE_0,1_RDI_GAMMA_STATS\0".as_ptr()) as *const u8);
__init[1].enable = ((1 as i32)) != 0;
__init[1].priority_lut_low.enable = ((1 as i32)) != 0;
__init[1].priority_lut_low.access_type = (((2 as i32)) as u32);
__init[1].priority_lut_low.masked_value = ((0 as i32)) != 0;
__init[1].priority_lut_low.offset = (((18480 as i32)) as u32);
__init[1].priority_lut_low.value = (((1700091204 as i32)) as u32);
__init[1].priority_lut_high.enable = ((1 as i32)) != 0;
__init[1].priority_lut_high.access_type = (((2 as i32)) as u32);
__init[1].priority_lut_high.masked_value = ((0 as i32)) != 0;
__init[1].priority_lut_high.offset = (((18484 as i32)) as u32);
__init[1].priority_lut_high.value = (((1717986918 as i32)) as u32);
__init[1].urgency.enable = ((1 as i32)) != 0;
__init[1].urgency.access_type = (((2 as i32)) as u32);
__init[1].urgency.masked_value = ((0 as i32)) != 0;
__init[1].urgency.offset = (((18488 as i32)) as u32);
__init[1].urgency.value = (((7232 as i32)) as u32);
__init[1].danger_lut.enable = ((1 as i32)) != 0;
__init[1].danger_lut.access_type = (((2 as i32)) as u32);
__init[1].danger_lut.masked_value = ((0 as i32)) != 0;
__init[1].danger_lut.offset = (((18496 as i32)) as u32);
__init[1].danger_lut.value = (4294967040 as u32);
__init[1].safe_lut.enable = ((1 as i32)) != 0;
__init[1].safe_lut.access_type = (((2 as i32)) as u32);
__init[1].safe_lut.masked_value = ((0 as i32)) != 0;
__init[1].safe_lut.offset = (((18504 as i32)) as u32);
__init[1].safe_lut.value = (((15 as i32)) as u32);
__init[1].ubwc_ctl.enable = ((0 as i32)) != 0;
__init[1].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[1].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[1].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[1].dynattr_mainctl.offset = (((20104 as i32)) as u32);
__init[1].dynattr_mainctl.value = (0 as u32);
__init[1].qosgen_mainctl.enable = ((0 as i32)) != 0;
__init[1].qosgen_mainctl.access_type = (((2 as i32)) as u32);
__init[1].qosgen_mainctl.masked_value = ((0 as i32)) != 0;
__init[1].qosgen_mainctl.offset = (((16520 as i32)) as u32);
__init[1].qosgen_mainctl.value = (0 as u32);
__init[1].qosgen_shaping_low.enable = ((0 as i32)) != 0;
__init[1].qosgen_shaping_low.access_type = (((2 as i32)) as u32);
__init[1].qosgen_shaping_low.masked_value = ((0 as i32)) != 0;
__init[1].qosgen_shaping_low.offset = (((16544 as i32)) as u32);
__init[1].qosgen_shaping_low.value = (0 as u32);
__init[1].qosgen_shaping_high.enable = ((0 as i32)) != 0;
__init[1].qosgen_shaping_high.access_type = (((2 as i32)) as u32);
__init[1].qosgen_shaping_high.masked_value = ((0 as i32)) != 0;
__init[1].qosgen_shaping_high.offset = (((16548 as i32)) as u32);
__init[1].qosgen_shaping_high.value = (0 as u32);
__init[1].maxwr_low.enable = ((1 as i32)) != 0;
__init[1].maxwr_low.access_type = (0 as u32);
__init[1].maxwr_low.masked_value = ((0 as i32)) != 0;
__init[1].maxwr_low.offset = (((18464 as i32)) as u32);
__init[1].maxwr_low.value = (0 as u32);
__init[2].port_name = ((b"RT2-TFE0,1,2_STATS\0".as_ptr()) as *const u8);
__init[2].enable = ((1 as i32)) != 0;
__init[2].priority_lut_low.enable = ((1 as i32)) != 0;
__init[2].priority_lut_low.access_type = (((2 as i32)) as u32);
__init[2].priority_lut_low.masked_value = ((0 as i32)) != 0;
__init[2].priority_lut_low.offset = (((18992 as i32)) as u32);
__init[2].priority_lut_low.value = (((1700091204 as i32)) as u32);
__init[2].priority_lut_high.enable = ((1 as i32)) != 0;
__init[2].priority_lut_high.access_type = (((2 as i32)) as u32);
__init[2].priority_lut_high.masked_value = ((0 as i32)) != 0;
__init[2].priority_lut_high.offset = (((18996 as i32)) as u32);
__init[2].priority_lut_high.value = (((1717986918 as i32)) as u32);
__init[2].urgency.enable = ((1 as i32)) != 0;
__init[2].urgency.access_type = (((2 as i32)) as u32);
__init[2].urgency.masked_value = ((0 as i32)) != 0;
__init[2].urgency.offset = (((19000 as i32)) as u32);
__init[2].urgency.value = (((7232 as i32)) as u32);
__init[2].danger_lut.enable = ((1 as i32)) != 0;
__init[2].danger_lut.access_type = (((2 as i32)) as u32);
__init[2].danger_lut.masked_value = ((0 as i32)) != 0;
__init[2].danger_lut.offset = (((19008 as i32)) as u32);
__init[2].danger_lut.value = (4294967040 as u32);
__init[2].safe_lut.enable = ((1 as i32)) != 0;
__init[2].safe_lut.access_type = (((2 as i32)) as u32);
__init[2].safe_lut.masked_value = ((0 as i32)) != 0;
__init[2].safe_lut.offset = (((19016 as i32)) as u32);
__init[2].safe_lut.value = (((15 as i32)) as u32);
__init[2].ubwc_ctl.enable = ((0 as i32)) != 0;
__init[2].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[2].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[2].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[2].dynattr_mainctl.offset = (((20232 as i32)) as u32);
__init[2].dynattr_mainctl.value = (0 as u32);
__init[2].qosgen_mainctl.enable = ((0 as i32)) != 0;
__init[2].qosgen_mainctl.access_type = (((2 as i32)) as u32);
__init[2].qosgen_mainctl.masked_value = ((0 as i32)) != 0;
__init[2].qosgen_mainctl.offset = (((16648 as i32)) as u32);
__init[2].qosgen_mainctl.value = (0 as u32);
__init[2].qosgen_shaping_low.enable = ((0 as i32)) != 0;
__init[2].qosgen_shaping_low.access_type = (((2 as i32)) as u32);
__init[2].qosgen_shaping_low.masked_value = ((0 as i32)) != 0;
__init[2].qosgen_shaping_low.offset = (((16672 as i32)) as u32);
__init[2].qosgen_shaping_low.value = (0 as u32);
__init[2].qosgen_shaping_high.enable = ((0 as i32)) != 0;
__init[2].qosgen_shaping_high.access_type = (((2 as i32)) as u32);
__init[2].qosgen_shaping_high.masked_value = ((0 as i32)) != 0;
__init[2].qosgen_shaping_high.offset = (((16676 as i32)) as u32);
__init[2].qosgen_shaping_high.value = (0 as u32);
__init[2].maxwr_low.enable = ((1 as i32)) != 0;
__init[2].maxwr_low.access_type = (0 as u32);
__init[2].maxwr_low.masked_value = ((0 as i32)) != 0;
__init[2].maxwr_low.offset = (((18976 as i32)) as u32);
__init[2].maxwr_low.value = (0 as u32);
__init[3].port_name = ((b"RT3-TFE0,1,2_IFE_LITE0,1_CDM\0".as_ptr()) as *const u8);
__init[3].enable = ((1 as i32)) != 0;
__init[3].priority_lut_low.enable = ((0 as i32)) != 0;
__init[3].priority_lut_low.access_type = (((2 as i32)) as u32);
__init[3].priority_lut_low.masked_value = ((0 as i32)) != 0;
__init[3].priority_lut_low.offset = (((19504 as i32)) as u32);
__init[3].priority_lut_low.value = (((1700091204 as i32)) as u32);
__init[3].priority_lut_high.enable = ((0 as i32)) != 0;
__init[3].priority_lut_high.access_type = (((2 as i32)) as u32);
__init[3].priority_lut_high.masked_value = ((0 as i32)) != 0;
__init[3].priority_lut_high.offset = (((19508 as i32)) as u32);
__init[3].priority_lut_high.value = (((1717986918 as i32)) as u32);
__init[3].urgency.enable = ((1 as i32)) != 0;
__init[3].urgency.access_type = (((2 as i32)) as u32);
__init[3].urgency.masked_value = ((0 as i32)) != 0;
__init[3].urgency.offset = (((19512 as i32)) as u32);
__init[3].urgency.value = (((4096 as i32)) as u32);
__init[3].danger_lut.enable = ((0 as i32)) != 0;
__init[3].danger_lut.access_type = (((2 as i32)) as u32);
__init[3].danger_lut.masked_value = ((0 as i32)) != 0;
__init[3].danger_lut.offset = (((19520 as i32)) as u32);
__init[3].danger_lut.value = (4294967040 as u32);
__init[3].safe_lut.enable = ((0 as i32)) != 0;
__init[3].safe_lut.access_type = (((2 as i32)) as u32);
__init[3].safe_lut.masked_value = ((0 as i32)) != 0;
__init[3].safe_lut.offset = (((19528 as i32)) as u32);
__init[3].safe_lut.value = (((15 as i32)) as u32);
__init[3].ubwc_ctl.enable = ((0 as i32)) != 0;
__init[3].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[3].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[3].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[3].dynattr_mainctl.offset = (((20360 as i32)) as u32);
__init[3].dynattr_mainctl.value = (0 as u32);
__init[3].qosgen_mainctl.enable = ((0 as i32)) != 0;
__init[3].qosgen_mainctl.access_type = (((2 as i32)) as u32);
__init[3].qosgen_mainctl.masked_value = ((0 as i32)) != 0;
__init[3].qosgen_mainctl.offset = (((16776 as i32)) as u32);
__init[3].qosgen_mainctl.value = (0 as u32);
__init[3].qosgen_shaping_low.enable = ((0 as i32)) != 0;
__init[3].qosgen_shaping_low.access_type = (((2 as i32)) as u32);
__init[3].qosgen_shaping_low.masked_value = ((0 as i32)) != 0;
__init[3].qosgen_shaping_low.offset = (((16800 as i32)) as u32);
__init[3].qosgen_shaping_low.value = (0 as u32);
__init[3].qosgen_shaping_high.enable = ((0 as i32)) != 0;
__init[3].qosgen_shaping_high.access_type = (((2 as i32)) as u32);
__init[3].qosgen_shaping_high.masked_value = ((0 as i32)) != 0;
__init[3].qosgen_shaping_high.offset = (((16804 as i32)) as u32);
__init[3].qosgen_shaping_high.value = (0 as u32);
__init[4].port_name = ((b"RT4-TFE0,1_RDI_IR_DS4_DS16_TFE2_FULL_DS2_PDAF1\0".as_ptr()) as *const u8);
__init[4].enable = ((1 as i32)) != 0;
__init[4].priority_lut_low.enable = ((1 as i32)) != 0;
__init[4].priority_lut_low.access_type = (((2 as i32)) as u32);
__init[4].priority_lut_low.masked_value = ((0 as i32)) != 0;
__init[4].priority_lut_low.offset = (((21040 as i32)) as u32);
__init[4].priority_lut_low.value = (((1700091204 as i32)) as u32);
__init[4].priority_lut_high.enable = ((1 as i32)) != 0;
__init[4].priority_lut_high.access_type = (((2 as i32)) as u32);
__init[4].priority_lut_high.masked_value = ((0 as i32)) != 0;
__init[4].priority_lut_high.offset = (((21044 as i32)) as u32);
__init[4].priority_lut_high.value = (((1717986918 as i32)) as u32);
__init[4].urgency.enable = ((1 as i32)) != 0;
__init[4].urgency.access_type = (((2 as i32)) as u32);
__init[4].urgency.masked_value = ((0 as i32)) != 0;
__init[4].urgency.offset = (((21048 as i32)) as u32);
__init[4].urgency.value = (((7744 as i32)) as u32);
__init[4].danger_lut.enable = ((1 as i32)) != 0;
__init[4].danger_lut.access_type = (((2 as i32)) as u32);
__init[4].danger_lut.masked_value = ((0 as i32)) != 0;
__init[4].danger_lut.offset = (((21056 as i32)) as u32);
__init[4].danger_lut.value = (4294967040 as u32);
__init[4].safe_lut.enable = ((1 as i32)) != 0;
__init[4].safe_lut.access_type = (((2 as i32)) as u32);
__init[4].safe_lut.masked_value = ((0 as i32)) != 0;
__init[4].safe_lut.offset = (((21064 as i32)) as u32);
__init[4].safe_lut.value = (((15 as i32)) as u32);
__init[4].ubwc_ctl.enable = ((0 as i32)) != 0;
__init[4].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[4].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[4].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[4].dynattr_mainctl.offset = (((21512 as i32)) as u32);
__init[4].dynattr_mainctl.value = (0 as u32);
__init[4].maxwr_low.enable = ((1 as i32)) != 0;
__init[4].maxwr_low.access_type = (0 as u32);
__init[4].maxwr_low.masked_value = ((0 as i32)) != 0;
__init[4].maxwr_low.offset = (((21024 as i32)) as u32);
__init[4].maxwr_low.value = (0 as u32);
__init } };
    pub static mut cam_cpas_v975_100_irq_sbm_rt: cam_camnoc_irq_sbm = unsafe { { let mut __init: cam_camnoc_irq_sbm = core::mem::zeroed();
__init.sbm_enable.access_type = (((2 as i32)) as u32);
__init.sbm_enable.enable = ((1 as i32)) != 0;
__init.sbm_enable.offset = (((576 as i32)) as u32);
__init.sbm_enable.value = (((3 as i32)) as u32);
__init.sbm_status.access_type = (0 as u32);
__init.sbm_status.enable = ((1 as i32)) != 0;
__init.sbm_status.offset = (((584 as i32)) as u32);
__init.sbm_clear.access_type = (((1 as i32)) as u32);
__init.sbm_clear.enable = ((1 as i32)) != 0;
__init.sbm_clear.offset = (((640 as i32)) as u32);
__init.sbm_clear.value = (((7 as i32)) as u32);
__init } };
    pub static mut cam_cpas_v975_100_irq_err_rt: [cam_camnoc_irq_err; 5] = unsafe { { let mut __init: [cam_camnoc_irq_err; 5] = core::mem::zeroed();
__init[0].irq_type = (0 as u32);
__init[0].enable = ((1 as i32)) != 0;
__init[0].sbm_port = (((1 as i32)) as u32);
__init[0].err_enable.access_type = (((2 as i32)) as u32);
__init[0].err_enable.enable = ((1 as i32)) != 0;
__init[0].err_enable.offset = (((8 as i32)) as u32);
__init[0].err_enable.value = (((1 as i32)) as u32);
__init[0].err_status.access_type = (0 as u32);
__init[0].err_status.enable = ((1 as i32)) != 0;
__init[0].err_status.offset = (((16 as i32)) as u32);
__init[0].err_clear.access_type = (((1 as i32)) as u32);
__init[0].err_clear.enable = ((1 as i32)) != 0;
__init[0].err_clear.offset = (((24 as i32)) as u32);
__init[0].err_clear.value = (((1 as i32)) as u32);
__init[1].irq_type = (((17 as i32)) as u32);
__init[1].enable = ((1 as i32)) != 0;
__init[1].sbm_port = (((2 as i32)) as u32);
__init[1].err_enable.access_type = (((2 as i32)) as u32);
__init[1].err_enable.enable = ((1 as i32)) != 0;
__init[1].err_enable.offset = (((18336 as i32)) as u32);
__init[1].err_enable.value = (((15 as i32)) as u32);
__init[1].err_status.access_type = (0 as u32);
__init[1].err_status.enable = ((1 as i32)) != 0;
__init[1].err_status.offset = (((18320 as i32)) as u32);
__init[1].err_clear.access_type = (((1 as i32)) as u32);
__init[1].err_clear.enable = ((1 as i32)) != 0;
__init[1].err_clear.offset = (((18328 as i32)) as u32);
__init[1].err_clear.value = (((1 as i32)) as u32);
__init[2].irq_type = (((20 as i32)) as u32);
__init[2].enable = ((0 as i32)) != 0;
__init[3].irq_type = (((21 as i32)) as u32);
__init[3].enable = ((0 as i32)) != 0;
__init[4].irq_type = (((22 as i32)) as u32);
__init[4].enable = ((0 as i32)) != 0;
__init[4].sbm_port = (((32 as i32)) as u32);
__init[4].err_enable.access_type = (((2 as i32)) as u32);
__init[4].err_enable.enable = ((1 as i32)) != 0;
__init[4].err_enable.offset = (((648 as i32)) as u32);
__init[4].err_enable.value = (((1 as i32)) as u32);
__init[4].err_status.access_type = (0 as u32);
__init[4].err_status.enable = ((1 as i32)) != 0;
__init[4].err_status.offset = (((656 as i32)) as u32);
__init[4].err_clear.enable = ((0 as i32)) != 0;
__init } };
    pub static mut cam975_cpas100_err_logger_offsets: cam_camnoc_err_logger_info = unsafe { { let mut __init: cam_camnoc_err_logger_info = core::mem::zeroed();
__init.mainctrl = (((8 as i32)) as u32);
__init.errvld = (((16 as i32)) as u32);
__init.errlog0_low = (((32 as i32)) as u32);
__init.errlog0_high = (((36 as i32)) as u32);
__init.errlog1_low = (((40 as i32)) as u32);
__init.errlog1_high = (((44 as i32)) as u32);
__init.errlog2_low = (((48 as i32)) as u32);
__init.errlog2_high = (((52 as i32)) as u32);
__init.errlog3_low = (((56 as i32)) as u32);
__init.errlog3_high = (((60 as i32)) as u32);
__init } };
    pub static mut cam975_cpas100_errata_wa_list: cam_cpas_hw_errata_wa_list = unsafe { { let mut __init: cam_cpas_hw_errata_wa_list = core::mem::zeroed();
__init.camnoc_flush_slave_pending_trans.enable = ((0 as i32)) != 0;
__init.camnoc_flush_slave_pending_trans.data.reg_info.access_type = (0 as u32);
__init.camnoc_flush_slave_pending_trans.data.reg_info.offset = (((768 as i32)) as u32);
__init.camnoc_flush_slave_pending_trans.data.reg_info.mask = (((917504 as i32)) as u32);
__init.camnoc_flush_slave_pending_trans.data.reg_info.value = (0 as u32);
__init.enable_icp_clk_for_qchannel.enable = ((0 as i32)) != 0;
__init } };
    pub static mut cam975_cpas100_camnoc_info_nrt: cam_camnoc_info = unsafe { { let mut __init: cam_camnoc_info = core::mem::zeroed();
__init.specific = (((((((&raw mut (cam_cpas_v975_100_camnoc_specific_nrt))) as *mut cam_camnoc_specific)).wrapping_offset(((0 as i32)) as isize))) as *mut cam_camnoc_specific);
__init.specific_size = (((12 as u64)) as i32);
__init.irq_sbm = (((&raw mut (cam_cpas_v975_100_irq_sbm_nrt))) as *mut cam_camnoc_irq_sbm);
__init.irq_err = (((((((&raw mut (cam_cpas_v975_100_irq_err_nrt))) as *mut cam_camnoc_irq_err)).wrapping_offset(((0 as i32)) as isize))) as *mut cam_camnoc_irq_err);
__init.irq_err_size = (((10 as u64)) as i32);
__init.err_logger = (((&raw mut (cam975_cpas100_err_logger_offsets))) as *mut cam_camnoc_err_logger_info);
__init.errata_wa_list = (((&raw mut (cam975_cpas100_errata_wa_list))) as *mut cam_cpas_hw_errata_wa_list);
__init.test_irq_info.sbm_enable_mask = (((1024 as i32)) as u32);
__init.test_irq_info.sbm_clear_mask = (((1 as i32)) as u32);
__init.addr_trans_info = (((&raw mut (cam975_cpas100_addr_trans_info))) as *mut cam_camnoc_addr_trans_info);
__init } };
    pub static mut cam_cpas_v975_100_camnoc_specific_nrt: [cam_camnoc_specific; 12] = unsafe { { let mut __init: [cam_camnoc_specific; 12] = core::mem::zeroed();
__init[0].port_name = ((b"NRT0-IPE_WR_1\0".as_ptr()) as *const u8);
__init[0].enable = ((1 as i32)) != 0;
__init[0].priority_lut_low.enable = ((0 as i32)) != 0;
__init[0].priority_lut_low.access_type = (((2 as i32)) as u32);
__init[0].priority_lut_low.masked_value = ((0 as i32)) != 0;
__init[0].priority_lut_low.offset = (((22064 as i32)) as u32);
__init[0].priority_lut_low.value = (((858993459 as i32)) as u32);
__init[0].priority_lut_high.enable = ((0 as i32)) != 0;
__init[0].priority_lut_high.access_type = (((2 as i32)) as u32);
__init[0].priority_lut_high.masked_value = ((0 as i32)) != 0;
__init[0].priority_lut_high.offset = (((22068 as i32)) as u32);
__init[0].priority_lut_high.value = (((858993459 as i32)) as u32);
__init[0].urgency.enable = ((1 as i32)) != 0;
__init[0].urgency.access_type = (((2 as i32)) as u32);
__init[0].urgency.masked_value = ((0 as i32)) != 0;
__init[0].urgency.offset = (((22072 as i32)) as u32);
__init[0].urgency.value = (((4144 as i32)) as u32);
__init[0].danger_lut.enable = ((0 as i32)) != 0;
__init[0].danger_lut.access_type = (((2 as i32)) as u32);
__init[0].danger_lut.masked_value = ((0 as i32)) != 0;
__init[0].danger_lut.offset = (((22080 as i32)) as u32);
__init[0].danger_lut.value = (0 as u32);
__init[0].safe_lut.enable = ((0 as i32)) != 0;
__init[0].safe_lut.access_type = (((2 as i32)) as u32);
__init[0].safe_lut.masked_value = ((0 as i32)) != 0;
__init[0].safe_lut.offset = (((22088 as i32)) as u32);
__init[0].safe_lut.value = (((65535 as i32)) as u32);
__init[0].ubwc_ctl.enable = ((0 as i32)) != 0;
__init[0].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[0].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[0].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[0].dynattr_mainctl.offset = (((28680 as i32)) as u32);
__init[0].dynattr_mainctl.value = (0 as u32);
__init[0].qosgen_mainctl.enable = ((0 as i32)) != 0;
__init[0].qosgen_mainctl.access_type = (((2 as i32)) as u32);
__init[0].qosgen_mainctl.masked_value = ((0 as i32)) != 0;
__init[0].qosgen_mainctl.offset = (((18440 as i32)) as u32);
__init[0].qosgen_mainctl.value = (0 as u32);
__init[0].qosgen_shaping_low.enable = ((0 as i32)) != 0;
__init[0].qosgen_shaping_low.access_type = (((2 as i32)) as u32);
__init[0].qosgen_shaping_low.masked_value = ((0 as i32)) != 0;
__init[0].qosgen_shaping_low.offset = (((18464 as i32)) as u32);
__init[0].qosgen_shaping_low.value = (0 as u32);
__init[0].qosgen_shaping_high.enable = ((0 as i32)) != 0;
__init[0].qosgen_shaping_high.access_type = (((2 as i32)) as u32);
__init[0].qosgen_shaping_high.masked_value = ((0 as i32)) != 0;
__init[0].qosgen_shaping_high.offset = (((18468 as i32)) as u32);
__init[0].qosgen_shaping_high.value = (0 as u32);
__init[1].port_name = ((b"NRT1-IPE_WR_0\0".as_ptr()) as *const u8);
__init[1].enable = ((1 as i32)) != 0;
__init[1].priority_lut_low.enable = ((0 as i32)) != 0;
__init[1].priority_lut_low.access_type = (((2 as i32)) as u32);
__init[1].priority_lut_low.masked_value = ((0 as i32)) != 0;
__init[1].priority_lut_low.offset = (((22576 as i32)) as u32);
__init[1].priority_lut_low.value = (((858993459 as i32)) as u32);
__init[1].priority_lut_high.enable = ((0 as i32)) != 0;
__init[1].priority_lut_high.access_type = (((2 as i32)) as u32);
__init[1].priority_lut_high.masked_value = ((0 as i32)) != 0;
__init[1].priority_lut_high.offset = (((22580 as i32)) as u32);
__init[1].priority_lut_high.value = (((858993459 as i32)) as u32);
__init[1].urgency.enable = ((1 as i32)) != 0;
__init[1].urgency.access_type = (((2 as i32)) as u32);
__init[1].urgency.masked_value = ((0 as i32)) != 0;
__init[1].urgency.offset = (((22584 as i32)) as u32);
__init[1].urgency.value = (((4144 as i32)) as u32);
__init[1].danger_lut.enable = ((0 as i32)) != 0;
__init[1].danger_lut.access_type = (((2 as i32)) as u32);
__init[1].danger_lut.masked_value = ((0 as i32)) != 0;
__init[1].danger_lut.offset = (((22592 as i32)) as u32);
__init[1].danger_lut.value = (0 as u32);
__init[1].safe_lut.enable = ((0 as i32)) != 0;
__init[1].safe_lut.access_type = (((2 as i32)) as u32);
__init[1].safe_lut.masked_value = ((0 as i32)) != 0;
__init[1].safe_lut.offset = (((22600 as i32)) as u32);
__init[1].safe_lut.value = (((65535 as i32)) as u32);
__init[1].ubwc_ctl.enable = ((0 as i32)) != 0;
__init[1].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[1].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[1].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[1].dynattr_mainctl.offset = (((28808 as i32)) as u32);
__init[1].dynattr_mainctl.value = (0 as u32);
__init[1].qosgen_mainctl.enable = ((0 as i32)) != 0;
__init[1].qosgen_mainctl.access_type = (((2 as i32)) as u32);
__init[1].qosgen_mainctl.masked_value = ((0 as i32)) != 0;
__init[1].qosgen_mainctl.offset = (((18568 as i32)) as u32);
__init[1].qosgen_mainctl.value = (0 as u32);
__init[1].qosgen_shaping_low.enable = ((0 as i32)) != 0;
__init[1].qosgen_shaping_low.access_type = (((2 as i32)) as u32);
__init[1].qosgen_shaping_low.masked_value = ((0 as i32)) != 0;
__init[1].qosgen_shaping_low.offset = (((18592 as i32)) as u32);
__init[1].qosgen_shaping_low.value = (0 as u32);
__init[1].qosgen_shaping_high.enable = ((0 as i32)) != 0;
__init[1].qosgen_shaping_high.access_type = (((2 as i32)) as u32);
__init[1].qosgen_shaping_high.masked_value = ((0 as i32)) != 0;
__init[1].qosgen_shaping_high.offset = (((18596 as i32)) as u32);
__init[1].qosgen_shaping_high.value = (0 as u32);
__init[1].maxwr_low.enable = ((0 as i32)) != 0;
__init[1].maxwr_low.access_type = (0 as u32);
__init[1].maxwr_low.masked_value = ((0 as i32)) != 0;
__init[1].maxwr_low.offset = (((22560 as i32)) as u32);
__init[1].maxwr_low.value = (0 as u32);
__init[2].port_name = ((b"NRT2-OFE_WR_1-CRE_WR\0".as_ptr()) as *const u8);
__init[2].enable = ((1 as i32)) != 0;
__init[2].priority_lut_low.enable = ((0 as i32)) != 0;
__init[2].priority_lut_low.access_type = (((2 as i32)) as u32);
__init[2].priority_lut_low.masked_value = ((0 as i32)) != 0;
__init[2].priority_lut_low.offset = (((24624 as i32)) as u32);
__init[2].priority_lut_low.value = (((858993459 as i32)) as u32);
__init[2].priority_lut_high.enable = ((0 as i32)) != 0;
__init[2].priority_lut_high.access_type = (((2 as i32)) as u32);
__init[2].priority_lut_high.masked_value = ((0 as i32)) != 0;
__init[2].priority_lut_high.offset = (((24628 as i32)) as u32);
__init[2].priority_lut_high.value = (((858993459 as i32)) as u32);
__init[2].urgency.enable = ((1 as i32)) != 0;
__init[2].urgency.access_type = (((2 as i32)) as u32);
__init[2].urgency.masked_value = ((0 as i32)) != 0;
__init[2].urgency.offset = (((24632 as i32)) as u32);
__init[2].urgency.value = (((4144 as i32)) as u32);
__init[2].danger_lut.enable = ((0 as i32)) != 0;
__init[2].danger_lut.access_type = (((2 as i32)) as u32);
__init[2].danger_lut.masked_value = ((0 as i32)) != 0;
__init[2].danger_lut.offset = (((24640 as i32)) as u32);
__init[2].danger_lut.value = (0 as u32);
__init[2].safe_lut.enable = ((0 as i32)) != 0;
__init[2].safe_lut.access_type = (((2 as i32)) as u32);
__init[2].safe_lut.masked_value = ((0 as i32)) != 0;
__init[2].safe_lut.offset = (((24648 as i32)) as u32);
__init[2].safe_lut.value = (((65535 as i32)) as u32);
__init[2].ubwc_ctl.enable = ((0 as i32)) != 0;
__init[2].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[2].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[2].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[2].dynattr_mainctl.offset = (((28936 as i32)) as u32);
__init[2].dynattr_mainctl.value = (0 as u32);
__init[2].qosgen_mainctl.enable = ((0 as i32)) != 0;
__init[2].qosgen_mainctl.access_type = (((2 as i32)) as u32);
__init[2].qosgen_mainctl.masked_value = ((0 as i32)) != 0;
__init[2].qosgen_mainctl.offset = (((18696 as i32)) as u32);
__init[2].qosgen_mainctl.value = (0 as u32);
__init[2].qosgen_shaping_low.enable = ((0 as i32)) != 0;
__init[2].qosgen_shaping_low.access_type = (((2 as i32)) as u32);
__init[2].qosgen_shaping_low.masked_value = ((0 as i32)) != 0;
__init[2].qosgen_shaping_low.offset = (((18720 as i32)) as u32);
__init[2].qosgen_shaping_low.value = (0 as u32);
__init[2].qosgen_shaping_high.enable = ((0 as i32)) != 0;
__init[2].qosgen_shaping_high.access_type = (((2 as i32)) as u32);
__init[2].qosgen_shaping_high.masked_value = ((0 as i32)) != 0;
__init[2].qosgen_shaping_high.offset = (((18724 as i32)) as u32);
__init[2].qosgen_shaping_high.value = (0 as u32);
__init[2].maxwr_low.enable = ((0 as i32)) != 0;
__init[2].maxwr_low.access_type = (0 as u32);
__init[2].maxwr_low.masked_value = ((0 as i32)) != 0;
__init[2].maxwr_low.offset = (((24608 as i32)) as u32);
__init[2].maxwr_low.value = (0 as u32);
__init[3].port_name = ((b"NRT3-OFE_WR_0\0".as_ptr()) as *const u8);
__init[3].enable = ((1 as i32)) != 0;
__init[3].priority_lut_low.enable = ((0 as i32)) != 0;
__init[3].priority_lut_low.access_type = (((2 as i32)) as u32);
__init[3].priority_lut_low.masked_value = ((0 as i32)) != 0;
__init[3].priority_lut_low.offset = (((25136 as i32)) as u32);
__init[3].priority_lut_low.value = (((858993459 as i32)) as u32);
__init[3].priority_lut_high.enable = ((0 as i32)) != 0;
__init[3].priority_lut_high.access_type = (((2 as i32)) as u32);
__init[3].priority_lut_high.masked_value = ((0 as i32)) != 0;
__init[3].priority_lut_high.offset = (((25140 as i32)) as u32);
__init[3].priority_lut_high.value = (((858993459 as i32)) as u32);
__init[3].urgency.enable = ((1 as i32)) != 0;
__init[3].urgency.access_type = (((2 as i32)) as u32);
__init[3].urgency.masked_value = ((0 as i32)) != 0;
__init[3].urgency.offset = (((25144 as i32)) as u32);
__init[3].urgency.value = (((4144 as i32)) as u32);
__init[3].danger_lut.enable = ((0 as i32)) != 0;
__init[3].danger_lut.access_type = (((2 as i32)) as u32);
__init[3].danger_lut.masked_value = ((0 as i32)) != 0;
__init[3].danger_lut.offset = (((25152 as i32)) as u32);
__init[3].danger_lut.value = (0 as u32);
__init[3].safe_lut.enable = ((0 as i32)) != 0;
__init[3].safe_lut.access_type = (((2 as i32)) as u32);
__init[3].safe_lut.masked_value = ((0 as i32)) != 0;
__init[3].safe_lut.offset = (((25160 as i32)) as u32);
__init[3].safe_lut.value = (((65535 as i32)) as u32);
__init[3].ubwc_ctl.enable = ((0 as i32)) != 0;
__init[3].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[3].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[3].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[3].dynattr_mainctl.offset = (((29064 as i32)) as u32);
__init[3].dynattr_mainctl.value = (0 as u32);
__init[3].qosgen_mainctl.enable = ((0 as i32)) != 0;
__init[3].qosgen_mainctl.access_type = (((2 as i32)) as u32);
__init[3].qosgen_mainctl.masked_value = ((0 as i32)) != 0;
__init[3].qosgen_mainctl.offset = (((18824 as i32)) as u32);
__init[3].qosgen_mainctl.value = (0 as u32);
__init[3].qosgen_shaping_low.enable = ((0 as i32)) != 0;
__init[3].qosgen_shaping_low.access_type = (((2 as i32)) as u32);
__init[3].qosgen_shaping_low.masked_value = ((0 as i32)) != 0;
__init[3].qosgen_shaping_low.offset = (((18848 as i32)) as u32);
__init[3].qosgen_shaping_low.value = (0 as u32);
__init[3].qosgen_shaping_high.enable = ((0 as i32)) != 0;
__init[3].qosgen_shaping_high.access_type = (((2 as i32)) as u32);
__init[3].qosgen_shaping_high.masked_value = ((0 as i32)) != 0;
__init[3].qosgen_shaping_high.offset = (((18852 as i32)) as u32);
__init[3].qosgen_shaping_high.value = (0 as u32);
__init[4].port_name = ((b"NRT4-OFE_RD\0".as_ptr()) as *const u8);
__init[4].enable = ((1 as i32)) != 0;
__init[4].priority_lut_low.enable = ((0 as i32)) != 0;
__init[4].priority_lut_low.access_type = (((2 as i32)) as u32);
__init[4].priority_lut_low.masked_value = ((0 as i32)) != 0;
__init[4].priority_lut_low.offset = (((25648 as i32)) as u32);
__init[4].priority_lut_low.value = (((858993459 as i32)) as u32);
__init[4].priority_lut_high.enable = ((0 as i32)) != 0;
__init[4].priority_lut_high.access_type = (((2 as i32)) as u32);
__init[4].priority_lut_high.masked_value = ((0 as i32)) != 0;
__init[4].priority_lut_high.offset = (((25652 as i32)) as u32);
__init[4].priority_lut_high.value = (((858993459 as i32)) as u32);
__init[4].urgency.enable = ((1 as i32)) != 0;
__init[4].urgency.access_type = (((2 as i32)) as u32);
__init[4].urgency.masked_value = ((0 as i32)) != 0;
__init[4].urgency.offset = (((25656 as i32)) as u32);
__init[4].urgency.value = (((4099 as i32)) as u32);
__init[4].danger_lut.enable = ((0 as i32)) != 0;
__init[4].danger_lut.access_type = (((2 as i32)) as u32);
__init[4].danger_lut.masked_value = ((0 as i32)) != 0;
__init[4].danger_lut.offset = (((25664 as i32)) as u32);
__init[4].danger_lut.value = (0 as u32);
__init[4].safe_lut.enable = ((0 as i32)) != 0;
__init[4].safe_lut.access_type = (((2 as i32)) as u32);
__init[4].safe_lut.masked_value = ((0 as i32)) != 0;
__init[4].safe_lut.offset = (((25672 as i32)) as u32);
__init[4].safe_lut.value = (((65535 as i32)) as u32);
__init[4].ubwc_ctl.enable = ((0 as i32)) != 0;
__init[4].ubwc_ctl.access_type = (((2 as i32)) as u32);
__init[4].ubwc_ctl.masked_value = ((0 as i32)) != 0;
__init[4].ubwc_ctl.offset = (((25864 as i32)) as u32);
__init[4].ubwc_ctl.value = (((1 as i32)) as u32);
__init[4].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[4].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[4].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[4].dynattr_mainctl.offset = (((29192 as i32)) as u32);
__init[4].dynattr_mainctl.value = (0 as u32);
__init[4].qosgen_mainctl.enable = ((0 as i32)) != 0;
__init[4].qosgen_mainctl.access_type = (((2 as i32)) as u32);
__init[4].qosgen_mainctl.masked_value = ((0 as i32)) != 0;
__init[4].qosgen_mainctl.offset = (((18952 as i32)) as u32);
__init[4].qosgen_mainctl.value = (0 as u32);
__init[4].qosgen_shaping_low.enable = ((0 as i32)) != 0;
__init[4].qosgen_shaping_low.access_type = (((2 as i32)) as u32);
__init[4].qosgen_shaping_low.masked_value = ((0 as i32)) != 0;
__init[4].qosgen_shaping_low.offset = (((18976 as i32)) as u32);
__init[4].qosgen_shaping_low.value = (0 as u32);
__init[4].qosgen_shaping_high.enable = ((0 as i32)) != 0;
__init[4].qosgen_shaping_high.access_type = (((2 as i32)) as u32);
__init[4].qosgen_shaping_high.masked_value = ((0 as i32)) != 0;
__init[4].qosgen_shaping_high.offset = (((18980 as i32)) as u32);
__init[4].qosgen_shaping_high.value = (0 as u32);
__init[4].maxrd_low.enable = ((0 as i32)) != 0;
__init[4].maxrd_low.access_type = (0 as u32);
__init[4].maxrd_low.masked_value = ((0 as i32)) != 0;
__init[4].maxrd_low.offset = (((25616 as i32)) as u32);
__init[4].maxrd_low.value = (0 as u32);
__init[5].port_name = ((b"NRT5-CRE_RD\0".as_ptr()) as *const u8);
__init[5].enable = ((1 as i32)) != 0;
__init[5].priority_lut_low.enable = ((0 as i32)) != 0;
__init[5].priority_lut_low.access_type = (((2 as i32)) as u32);
__init[5].priority_lut_low.masked_value = ((0 as i32)) != 0;
__init[5].priority_lut_low.offset = (((26160 as i32)) as u32);
__init[5].priority_lut_low.value = (((858993459 as i32)) as u32);
__init[5].priority_lut_high.enable = ((0 as i32)) != 0;
__init[5].priority_lut_high.access_type = (((2 as i32)) as u32);
__init[5].priority_lut_high.masked_value = ((0 as i32)) != 0;
__init[5].priority_lut_high.offset = (((26164 as i32)) as u32);
__init[5].priority_lut_high.value = (((858993459 as i32)) as u32);
__init[5].urgency.enable = ((1 as i32)) != 0;
__init[5].urgency.access_type = (((2 as i32)) as u32);
__init[5].urgency.masked_value = ((0 as i32)) != 0;
__init[5].urgency.offset = (((26168 as i32)) as u32);
__init[5].urgency.value = (((4099 as i32)) as u32);
__init[5].danger_lut.enable = ((0 as i32)) != 0;
__init[5].danger_lut.access_type = (((2 as i32)) as u32);
__init[5].danger_lut.masked_value = ((0 as i32)) != 0;
__init[5].danger_lut.offset = (((26176 as i32)) as u32);
__init[5].danger_lut.value = (0 as u32);
__init[5].safe_lut.enable = ((0 as i32)) != 0;
__init[5].safe_lut.access_type = (((2 as i32)) as u32);
__init[5].safe_lut.masked_value = ((0 as i32)) != 0;
__init[5].safe_lut.offset = (((26184 as i32)) as u32);
__init[5].safe_lut.value = (((65535 as i32)) as u32);
__init[5].ubwc_ctl.enable = ((0 as i32)) != 0;
__init[5].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[5].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[5].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[5].dynattr_mainctl.offset = (((29320 as i32)) as u32);
__init[5].dynattr_mainctl.value = (0 as u32);
__init[5].qosgen_mainctl.enable = ((1 as i32)) != 0;
__init[5].qosgen_mainctl.access_type = (((2 as i32)) as u32);
__init[5].qosgen_mainctl.masked_value = ((0 as i32)) != 0;
__init[5].qosgen_mainctl.offset = (((19080 as i32)) as u32);
__init[5].qosgen_mainctl.value = (((2 as i32)) as u32);
__init[5].qosgen_shaping_low.enable = ((1 as i32)) != 0;
__init[5].qosgen_shaping_low.access_type = (((2 as i32)) as u32);
__init[5].qosgen_shaping_low.masked_value = ((0 as i32)) != 0;
__init[5].qosgen_shaping_low.offset = (((19104 as i32)) as u32);
__init[5].qosgen_shaping_low.value = (((336860180 as i32)) as u32);
__init[5].qosgen_shaping_high.enable = ((0 as i32)) != 0;
__init[5].qosgen_shaping_high.access_type = (((2 as i32)) as u32);
__init[5].qosgen_shaping_high.masked_value = ((0 as i32)) != 0;
__init[5].qosgen_shaping_high.offset = (((19108 as i32)) as u32);
__init[5].qosgen_shaping_high.value = (((336860180 as i32)) as u32);
__init[5].maxrd_low.enable = ((0 as i32)) != 0;
__init[5].maxrd_low.access_type = (0 as u32);
__init[5].maxrd_low.masked_value = ((0 as i32)) != 0;
__init[5].maxrd_low.offset = (((26128 as i32)) as u32);
__init[5].maxrd_low.value = (0 as u32);
__init[6].port_name = ((b"NRT6-JPEG0,1,2,3_RD_WR\0".as_ptr()) as *const u8);
__init[6].enable = ((1 as i32)) != 0;
__init[6].priority_lut_low.enable = ((0 as i32)) != 0;
__init[6].priority_lut_low.access_type = (((2 as i32)) as u32);
__init[6].priority_lut_low.masked_value = ((0 as i32)) != 0;
__init[6].priority_lut_low.offset = (((26672 as i32)) as u32);
__init[6].priority_lut_low.value = (((572662306 as i32)) as u32);
__init[6].priority_lut_high.enable = ((0 as i32)) != 0;
__init[6].priority_lut_high.access_type = (((2 as i32)) as u32);
__init[6].priority_lut_high.masked_value = ((0 as i32)) != 0;
__init[6].priority_lut_high.offset = (((26676 as i32)) as u32);
__init[6].priority_lut_high.value = (((572662306 as i32)) as u32);
__init[6].urgency.enable = ((1 as i32)) != 0;
__init[6].urgency.access_type = (((2 as i32)) as u32);
__init[6].urgency.masked_value = ((0 as i32)) != 0;
__init[6].urgency.offset = (((26680 as i32)) as u32);
__init[6].urgency.value = (((4130 as i32)) as u32);
__init[6].danger_lut.enable = ((0 as i32)) != 0;
__init[6].danger_lut.access_type = (((2 as i32)) as u32);
__init[6].danger_lut.masked_value = ((0 as i32)) != 0;
__init[6].danger_lut.offset = (((26688 as i32)) as u32);
__init[6].danger_lut.value = (0 as u32);
__init[6].safe_lut.enable = ((0 as i32)) != 0;
__init[6].safe_lut.access_type = (((2 as i32)) as u32);
__init[6].safe_lut.masked_value = ((0 as i32)) != 0;
__init[6].safe_lut.offset = (((26696 as i32)) as u32);
__init[6].safe_lut.value = (((65535 as i32)) as u32);
__init[6].ubwc_ctl.enable = ((0 as i32)) != 0;
__init[6].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[6].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[6].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[6].dynattr_mainctl.offset = (((29448 as i32)) as u32);
__init[6].dynattr_mainctl.value = (0 as u32);
__init[6].qosgen_mainctl.enable = ((1 as i32)) != 0;
__init[6].qosgen_mainctl.access_type = (((2 as i32)) as u32);
__init[6].qosgen_mainctl.masked_value = ((0 as i32)) != 0;
__init[6].qosgen_mainctl.offset = (((19208 as i32)) as u32);
__init[6].qosgen_mainctl.value = (((2 as i32)) as u32);
__init[6].qosgen_shaping_low.enable = ((1 as i32)) != 0;
__init[6].qosgen_shaping_low.access_type = (((2 as i32)) as u32);
__init[6].qosgen_shaping_low.masked_value = ((0 as i32)) != 0;
__init[6].qosgen_shaping_low.offset = (((19232 as i32)) as u32);
__init[6].qosgen_shaping_low.value = (((269488144 as i32)) as u32);
__init[6].qosgen_shaping_high.enable = ((1 as i32)) != 0;
__init[6].qosgen_shaping_high.access_type = (((2 as i32)) as u32);
__init[6].qosgen_shaping_high.masked_value = ((0 as i32)) != 0;
__init[6].qosgen_shaping_high.offset = (((19236 as i32)) as u32);
__init[6].qosgen_shaping_high.value = (((269488144 as i32)) as u32);
__init[6].maxwr_low.enable = ((0 as i32)) != 0;
__init[6].maxwr_low.access_type = (0 as u32);
__init[6].maxwr_low.masked_value = ((0 as i32)) != 0;
__init[6].maxwr_low.offset = (((26656 as i32)) as u32);
__init[6].maxwr_low.value = (0 as u32);
__init[6].maxrd_low.enable = ((0 as i32)) != 0;
__init[6].maxrd_low.access_type = (0 as u32);
__init[6].maxrd_low.masked_value = ((0 as i32)) != 0;
__init[6].maxrd_low.offset = (((26640 as i32)) as u32);
__init[6].maxrd_low.value = (0 as u32);
__init[7].port_name = ((b"NRT7-IPE_RD_1\0".as_ptr()) as *const u8);
__init[7].enable = ((1 as i32)) != 0;
__init[7].priority_lut_low.enable = ((0 as i32)) != 0;
__init[7].priority_lut_low.access_type = (((2 as i32)) as u32);
__init[7].priority_lut_low.masked_value = ((0 as i32)) != 0;
__init[7].priority_lut_low.offset = (((27184 as i32)) as u32);
__init[7].priority_lut_low.value = (((858993459 as i32)) as u32);
__init[7].priority_lut_high.enable = ((0 as i32)) != 0;
__init[7].priority_lut_high.access_type = (((2 as i32)) as u32);
__init[7].priority_lut_high.masked_value = ((0 as i32)) != 0;
__init[7].priority_lut_high.offset = (((27188 as i32)) as u32);
__init[7].priority_lut_high.value = (((858993459 as i32)) as u32);
__init[7].urgency.enable = ((1 as i32)) != 0;
__init[7].urgency.access_type = (((2 as i32)) as u32);
__init[7].urgency.masked_value = ((0 as i32)) != 0;
__init[7].urgency.offset = (((27192 as i32)) as u32);
__init[7].urgency.value = (((4099 as i32)) as u32);
__init[7].danger_lut.enable = ((0 as i32)) != 0;
__init[7].danger_lut.access_type = (((2 as i32)) as u32);
__init[7].danger_lut.masked_value = ((0 as i32)) != 0;
__init[7].danger_lut.offset = (((27200 as i32)) as u32);
__init[7].danger_lut.value = (0 as u32);
__init[7].safe_lut.enable = ((0 as i32)) != 0;
__init[7].safe_lut.access_type = (((2 as i32)) as u32);
__init[7].safe_lut.masked_value = ((0 as i32)) != 0;
__init[7].safe_lut.offset = (((27208 as i32)) as u32);
__init[7].safe_lut.value = (((65535 as i32)) as u32);
__init[7].ubwc_ctl.enable = ((0 as i32)) != 0;
__init[7].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[7].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[7].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[7].dynattr_mainctl.offset = (((29576 as i32)) as u32);
__init[7].dynattr_mainctl.value = (0 as u32);
__init[7].qosgen_mainctl.enable = ((0 as i32)) != 0;
__init[7].qosgen_mainctl.access_type = (((2 as i32)) as u32);
__init[7].qosgen_mainctl.masked_value = ((0 as i32)) != 0;
__init[7].qosgen_mainctl.offset = (((19336 as i32)) as u32);
__init[7].qosgen_mainctl.value = (0 as u32);
__init[7].qosgen_shaping_low.enable = ((0 as i32)) != 0;
__init[7].qosgen_shaping_low.access_type = (((2 as i32)) as u32);
__init[7].qosgen_shaping_low.masked_value = ((0 as i32)) != 0;
__init[7].qosgen_shaping_low.offset = (((19360 as i32)) as u32);
__init[7].qosgen_shaping_low.value = (0 as u32);
__init[7].qosgen_shaping_high.enable = ((0 as i32)) != 0;
__init[7].qosgen_shaping_high.access_type = (((2 as i32)) as u32);
__init[7].qosgen_shaping_high.masked_value = ((0 as i32)) != 0;
__init[7].qosgen_shaping_high.offset = (((19364 as i32)) as u32);
__init[7].qosgen_shaping_high.value = (0 as u32);
__init[7].maxrd_low.enable = ((0 as i32)) != 0;
__init[7].maxrd_low.access_type = (0 as u32);
__init[7].maxrd_low.masked_value = ((0 as i32)) != 0;
__init[7].maxrd_low.offset = (((27152 as i32)) as u32);
__init[7].maxrd_low.value = (0 as u32);
__init[8].port_name = ((b"NRT8-IPE_RD_0\0".as_ptr()) as *const u8);
__init[8].enable = ((1 as i32)) != 0;
__init[8].priority_lut_low.enable = ((0 as i32)) != 0;
__init[8].priority_lut_low.access_type = (((2 as i32)) as u32);
__init[8].priority_lut_low.masked_value = ((0 as i32)) != 0;
__init[8].priority_lut_low.offset = (((27696 as i32)) as u32);
__init[8].priority_lut_low.value = (((858993459 as i32)) as u32);
__init[8].priority_lut_high.enable = ((0 as i32)) != 0;
__init[8].priority_lut_high.access_type = (((2 as i32)) as u32);
__init[8].priority_lut_high.masked_value = ((0 as i32)) != 0;
__init[8].priority_lut_high.offset = (((27700 as i32)) as u32);
__init[8].priority_lut_high.value = (((858993459 as i32)) as u32);
__init[8].urgency.enable = ((1 as i32)) != 0;
__init[8].urgency.access_type = (((2 as i32)) as u32);
__init[8].urgency.masked_value = ((0 as i32)) != 0;
__init[8].urgency.offset = (((27704 as i32)) as u32);
__init[8].urgency.value = (((4099 as i32)) as u32);
__init[8].danger_lut.enable = ((0 as i32)) != 0;
__init[8].danger_lut.access_type = (((2 as i32)) as u32);
__init[8].danger_lut.masked_value = ((0 as i32)) != 0;
__init[8].danger_lut.offset = (((27712 as i32)) as u32);
__init[8].danger_lut.value = (0 as u32);
__init[8].safe_lut.enable = ((0 as i32)) != 0;
__init[8].safe_lut.access_type = (((2 as i32)) as u32);
__init[8].safe_lut.masked_value = ((0 as i32)) != 0;
__init[8].safe_lut.offset = (((27720 as i32)) as u32);
__init[8].safe_lut.value = (((65535 as i32)) as u32);
__init[8].ubwc_ctl.enable = ((0 as i32)) != 0;
__init[8].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[8].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[8].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[8].dynattr_mainctl.offset = (((29704 as i32)) as u32);
__init[8].dynattr_mainctl.value = (0 as u32);
__init[8].qosgen_mainctl.enable = ((0 as i32)) != 0;
__init[8].qosgen_mainctl.access_type = (((2 as i32)) as u32);
__init[8].qosgen_mainctl.masked_value = ((0 as i32)) != 0;
__init[8].qosgen_mainctl.offset = (((19464 as i32)) as u32);
__init[8].qosgen_mainctl.value = (0 as u32);
__init[8].qosgen_shaping_low.enable = ((0 as i32)) != 0;
__init[8].qosgen_shaping_low.access_type = (((2 as i32)) as u32);
__init[8].qosgen_shaping_low.masked_value = ((0 as i32)) != 0;
__init[8].qosgen_shaping_low.offset = (((19488 as i32)) as u32);
__init[8].qosgen_shaping_low.value = (0 as u32);
__init[8].qosgen_shaping_high.enable = ((0 as i32)) != 0;
__init[8].qosgen_shaping_high.access_type = (((2 as i32)) as u32);
__init[8].qosgen_shaping_high.masked_value = ((0 as i32)) != 0;
__init[8].qosgen_shaping_high.offset = (((19492 as i32)) as u32);
__init[8].qosgen_shaping_high.value = (0 as u32);
__init[8].maxrd_low.enable = ((0 as i32)) != 0;
__init[8].maxrd_low.access_type = (0 as u32);
__init[8].maxrd_low.masked_value = ((0 as i32)) != 0;
__init[8].maxrd_low.offset = (((27664 as i32)) as u32);
__init[8].maxrd_low.value = (0 as u32);
__init[9].port_name = ((b"NRT9-CDM_IPE_OFE\0".as_ptr()) as *const u8);
__init[9].enable = ((1 as i32)) != 0;
__init[9].priority_lut_low.enable = ((0 as i32)) != 0;
__init[9].priority_lut_low.access_type = (((2 as i32)) as u32);
__init[9].priority_lut_low.masked_value = ((0 as i32)) != 0;
__init[9].priority_lut_low.offset = (((28208 as i32)) as u32);
__init[9].priority_lut_low.value = (((858993459 as i32)) as u32);
__init[9].priority_lut_high.enable = ((0 as i32)) != 0;
__init[9].priority_lut_high.access_type = (((2 as i32)) as u32);
__init[9].priority_lut_high.masked_value = ((0 as i32)) != 0;
__init[9].priority_lut_high.offset = (((28212 as i32)) as u32);
__init[9].priority_lut_high.value = (((858993459 as i32)) as u32);
__init[9].urgency.enable = ((1 as i32)) != 0;
__init[9].urgency.access_type = (((2 as i32)) as u32);
__init[9].urgency.masked_value = ((0 as i32)) != 0;
__init[9].urgency.offset = (((28216 as i32)) as u32);
__init[9].urgency.value = (((4099 as i32)) as u32);
__init[9].danger_lut.enable = ((0 as i32)) != 0;
__init[9].danger_lut.access_type = (((2 as i32)) as u32);
__init[9].danger_lut.masked_value = ((0 as i32)) != 0;
__init[9].danger_lut.offset = (((28224 as i32)) as u32);
__init[9].danger_lut.value = (0 as u32);
__init[9].safe_lut.enable = ((0 as i32)) != 0;
__init[9].safe_lut.access_type = (((2 as i32)) as u32);
__init[9].safe_lut.masked_value = ((0 as i32)) != 0;
__init[9].safe_lut.offset = (((28232 as i32)) as u32);
__init[9].safe_lut.value = (((65535 as i32)) as u32);
__init[9].ubwc_ctl.enable = ((0 as i32)) != 0;
__init[9].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[9].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[9].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[9].dynattr_mainctl.offset = (((29832 as i32)) as u32);
__init[9].dynattr_mainctl.value = (0 as u32);
__init[9].qosgen_mainctl.enable = ((0 as i32)) != 0;
__init[9].qosgen_mainctl.access_type = (((2 as i32)) as u32);
__init[9].qosgen_mainctl.masked_value = ((0 as i32)) != 0;
__init[9].qosgen_mainctl.offset = (((19592 as i32)) as u32);
__init[9].qosgen_mainctl.value = (0 as u32);
__init[9].qosgen_shaping_low.enable = ((0 as i32)) != 0;
__init[9].qosgen_shaping_low.access_type = (((2 as i32)) as u32);
__init[9].qosgen_shaping_low.masked_value = ((0 as i32)) != 0;
__init[9].qosgen_shaping_low.offset = (((19616 as i32)) as u32);
__init[9].qosgen_shaping_low.value = (0 as u32);
__init[9].qosgen_shaping_high.enable = ((0 as i32)) != 0;
__init[9].qosgen_shaping_high.access_type = (((2 as i32)) as u32);
__init[9].qosgen_shaping_high.masked_value = ((0 as i32)) != 0;
__init[9].qosgen_shaping_high.offset = (((19620 as i32)) as u32);
__init[9].qosgen_shaping_high.value = (0 as u32);
__init[9].maxrd_low.enable = ((0 as i32)) != 0;
__init[9].maxrd_low.access_type = (0 as u32);
__init[9].maxrd_low.masked_value = ((0 as i32)) != 0;
__init[9].maxrd_low.offset = (((28176 as i32)) as u32);
__init[9].maxrd_low.value = (0 as u32);
__init[10].port_name = ((b"ICP_0_RD_WR\0".as_ptr()) as *const u8);
__init[10].enable = ((0 as i32)) != 0;
__init[10].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[10].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[10].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[10].dynattr_mainctl.offset = (((29960 as i32)) as u32);
__init[10].dynattr_mainctl.value = (0 as u32);
__init[10].qosgen_mainctl.enable = ((0 as i32)) != 0;
__init[10].qosgen_mainctl.access_type = (((2 as i32)) as u32);
__init[10].qosgen_mainctl.masked_value = ((0 as i32)) != 0;
__init[10].qosgen_mainctl.offset = (((19720 as i32)) as u32);
__init[10].qosgen_mainctl.value = (((64 as i32)) as u32);
__init[10].qosgen_shaping_low.enable = ((0 as i32)) != 0;
__init[10].qosgen_shaping_low.access_type = (((2 as i32)) as u32);
__init[10].qosgen_shaping_low.masked_value = ((0 as i32)) != 0;
__init[10].qosgen_shaping_low.offset = (((19744 as i32)) as u32);
__init[10].qosgen_shaping_low.value = (0 as u32);
__init[10].qosgen_shaping_high.enable = ((0 as i32)) != 0;
__init[10].qosgen_shaping_high.access_type = (((2 as i32)) as u32);
__init[10].qosgen_shaping_high.masked_value = ((0 as i32)) != 0;
__init[10].qosgen_shaping_high.offset = (((19748 as i32)) as u32);
__init[10].qosgen_shaping_high.value = (0 as u32);
__init[11].port_name = ((b"ICP_1_RD_WR\0".as_ptr()) as *const u8);
__init[11].enable = ((0 as i32)) != 0;
__init[11].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[11].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[11].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[11].dynattr_mainctl.offset = (((30088 as i32)) as u32);
__init[11].dynattr_mainctl.value = (0 as u32);
__init[11].qosgen_mainctl.enable = ((0 as i32)) != 0;
__init[11].qosgen_mainctl.access_type = (((2 as i32)) as u32);
__init[11].qosgen_mainctl.masked_value = ((0 as i32)) != 0;
__init[11].qosgen_mainctl.offset = (((19848 as i32)) as u32);
__init[11].qosgen_mainctl.value = (((64 as i32)) as u32);
__init[11].qosgen_shaping_low.enable = ((0 as i32)) != 0;
__init[11].qosgen_shaping_low.access_type = (((2 as i32)) as u32);
__init[11].qosgen_shaping_low.masked_value = ((0 as i32)) != 0;
__init[11].qosgen_shaping_low.offset = (((19872 as i32)) as u32);
__init[11].qosgen_shaping_low.value = (0 as u32);
__init[11].qosgen_shaping_high.enable = ((0 as i32)) != 0;
__init[11].qosgen_shaping_high.access_type = (((2 as i32)) as u32);
__init[11].qosgen_shaping_high.masked_value = ((0 as i32)) != 0;
__init[11].qosgen_shaping_high.offset = (((19876 as i32)) as u32);
__init[11].qosgen_shaping_high.value = (0 as u32);
__init } };
    pub static mut cam_cpas_v975_100_irq_sbm_nrt: cam_camnoc_irq_sbm = unsafe { { let mut __init: cam_camnoc_irq_sbm = core::mem::zeroed();
__init.sbm_enable.access_type = (((2 as i32)) as u32);
__init.sbm_enable.enable = ((1 as i32)) != 0;
__init.sbm_enable.offset = (((576 as i32)) as u32);
__init.sbm_enable.value = (((63 as i32)) as u32);
__init.sbm_status.access_type = (0 as u32);
__init.sbm_status.enable = ((1 as i32)) != 0;
__init.sbm_status.offset = (((584 as i32)) as u32);
__init.sbm_clear.access_type = (((1 as i32)) as u32);
__init.sbm_clear.enable = ((1 as i32)) != 0;
__init.sbm_clear.offset = (((640 as i32)) as u32);
__init.sbm_clear.value = (((7 as i32)) as u32);
__init } };
    pub static mut cam_cpas_v975_100_irq_err_nrt: [cam_camnoc_irq_err; 10] = unsafe { { let mut __init: [cam_camnoc_irq_err; 10] = core::mem::zeroed();
__init[0].irq_type = (0 as u32);
__init[0].enable = ((1 as i32)) != 0;
__init[0].sbm_port = (((1 as i32)) as u32);
__init[0].err_enable.access_type = (((2 as i32)) as u32);
__init[0].err_enable.enable = ((1 as i32)) != 0;
__init[0].err_enable.offset = (((8 as i32)) as u32);
__init[0].err_enable.value = (((1 as i32)) as u32);
__init[0].err_status.access_type = (0 as u32);
__init[0].err_status.enable = ((1 as i32)) != 0;
__init[0].err_status.offset = (((16 as i32)) as u32);
__init[0].err_clear.access_type = (((1 as i32)) as u32);
__init[0].err_clear.enable = ((1 as i32)) != 0;
__init[0].err_clear.offset = (((24 as i32)) as u32);
__init[0].err_clear.value = (((1 as i32)) as u32);
__init[1].irq_type = (((15 as i32)) as u32);
__init[1].enable = ((1 as i32)) != 0;
__init[1].sbm_port = (((4 as i32)) as u32);
__init[1].err_enable.access_type = (((2 as i32)) as u32);
__init[1].err_enable.enable = ((1 as i32)) != 0;
__init[1].err_enable.offset = (((25504 as i32)) as u32);
__init[1].err_enable.value = (((15 as i32)) as u32);
__init[1].err_status.access_type = (0 as u32);
__init[1].err_status.enable = ((1 as i32)) != 0;
__init[1].err_status.offset = (((25488 as i32)) as u32);
__init[1].err_clear.access_type = (((1 as i32)) as u32);
__init[1].err_clear.enable = ((1 as i32)) != 0;
__init[1].err_clear.offset = (((25496 as i32)) as u32);
__init[1].err_clear.value = (((1 as i32)) as u32);
__init[2].irq_type = (((16 as i32)) as u32);
__init[2].enable = ((1 as i32)) != 0;
__init[2].sbm_port = (((8 as i32)) as u32);
__init[2].err_enable.access_type = (((2 as i32)) as u32);
__init[2].err_enable.enable = ((1 as i32)) != 0;
__init[2].err_enable.offset = (((25888 as i32)) as u32);
__init[2].err_enable.value = (((255 as i32)) as u32);
__init[2].err_status.access_type = (0 as u32);
__init[2].err_status.enable = ((1 as i32)) != 0;
__init[2].err_status.offset = (((25872 as i32)) as u32);
__init[2].err_clear.access_type = (((1 as i32)) as u32);
__init[2].err_clear.enable = ((1 as i32)) != 0;
__init[2].err_clear.offset = (((25880 as i32)) as u32);
__init[2].err_clear.value = (((1 as i32)) as u32);
__init[3].irq_type = (((8 as i32)) as u32);
__init[3].enable = ((1 as i32)) != 0;
__init[3].sbm_port = (((2 as i32)) as u32);
__init[3].err_enable.access_type = (((2 as i32)) as u32);
__init[3].err_enable.enable = ((1 as i32)) != 0;
__init[3].err_enable.offset = (((22944 as i32)) as u32);
__init[3].err_enable.value = (((15 as i32)) as u32);
__init[3].err_status.access_type = (0 as u32);
__init[3].err_status.enable = ((1 as i32)) != 0;
__init[3].err_status.offset = (((22928 as i32)) as u32);
__init[3].err_clear.access_type = (((1 as i32)) as u32);
__init[3].err_clear.enable = ((1 as i32)) != 0;
__init[3].err_clear.offset = (((22936 as i32)) as u32);
__init[3].err_clear.value = (((1 as i32)) as u32);
__init[4].irq_type = (((11 as i32)) as u32);
__init[4].enable = ((1 as i32)) != 0;
__init[4].sbm_port = (((32 as i32)) as u32);
__init[4].err_enable.access_type = (((2 as i32)) as u32);
__init[4].err_enable.enable = ((1 as i32)) != 0;
__init[4].err_enable.offset = (((27936 as i32)) as u32);
__init[4].err_enable.value = (((255 as i32)) as u32);
__init[4].err_status.access_type = (0 as u32);
__init[4].err_status.enable = ((1 as i32)) != 0;
__init[4].err_status.offset = (((27920 as i32)) as u32);
__init[4].err_clear.access_type = (((1 as i32)) as u32);
__init[4].err_clear.enable = ((1 as i32)) != 0;
__init[4].err_clear.offset = (((27928 as i32)) as u32);
__init[4].err_clear.value = (((1 as i32)) as u32);
__init[5].irq_type = (((12 as i32)) as u32);
__init[5].enable = ((1 as i32)) != 0;
__init[5].sbm_port = (((16 as i32)) as u32);
__init[5].err_enable.access_type = (((2 as i32)) as u32);
__init[5].err_enable.enable = ((1 as i32)) != 0;
__init[5].err_enable.offset = (((27424 as i32)) as u32);
__init[5].err_enable.value = (((255 as i32)) as u32);
__init[5].err_status.access_type = (0 as u32);
__init[5].err_status.enable = ((1 as i32)) != 0;
__init[5].err_status.offset = (((27408 as i32)) as u32);
__init[5].err_clear.access_type = (((1 as i32)) as u32);
__init[5].err_clear.enable = ((1 as i32)) != 0;
__init[5].err_clear.offset = (((27416 as i32)) as u32);
__init[5].err_clear.value = (((255 as i32)) as u32);
__init[6].irq_type = (((19 as i32)) as u32);
__init[6].enable = ((0 as i32)) != 0;
__init[6].sbm_port = (((64 as i32)) as u32);
__init[6].err_enable.access_type = (((2 as i32)) as u32);
__init[6].err_enable.enable = ((1 as i32)) != 0;
__init[6].err_enable.offset = (((648 as i32)) as u32);
__init[6].err_enable.value = (((14 as i32)) as u32);
__init[6].err_status.access_type = (0 as u32);
__init[6].err_status.enable = ((1 as i32)) != 0;
__init[6].err_status.offset = (((656 as i32)) as u32);
__init[6].err_clear.enable = ((0 as i32)) != 0;
__init[7].irq_type = (((20 as i32)) as u32);
__init[7].enable = ((0 as i32)) != 0;
__init[8].irq_type = (((21 as i32)) as u32);
__init[8].enable = ((0 as i32)) != 0;
__init[9].irq_type = (((22 as i32)) as u32);
__init[9].enable = ((0 as i32)) != 0;
__init[9].sbm_port = (((1024 as i32)) as u32);
__init[9].err_enable.access_type = (((2 as i32)) as u32);
__init[9].err_enable.enable = ((1 as i32)) != 0;
__init[9].err_enable.offset = (((648 as i32)) as u32);
__init[9].err_enable.value = (((2 as i32)) as u32);
__init[9].err_status.access_type = (0 as u32);
__init[9].err_status.enable = ((1 as i32)) != 0;
__init[9].err_status.offset = (((656 as i32)) as u32);
__init[9].err_clear.enable = ((0 as i32)) != 0;
__init } };
    pub static mut cam975_cpas100_addr_trans_info: cam_camnoc_addr_trans_info = unsafe { { let mut __init: cam_camnoc_addr_trans_info = core::mem::zeroed();
__init.num_supported_clients = (((1 as u64)) as u8);
__init.addr_trans_client_info = (((((((&raw mut (cam975_cpas100_addr_trans_client_info))) as *mut cam_camnoc_addr_trans_client_info)).wrapping_offset(((0 as i32)) as isize))) as *mut cam_camnoc_addr_trans_client_info);
__init } };
    pub static mut cam975_cpas100_addr_trans_client_info: [cam_camnoc_addr_trans_client_info; 1] = unsafe { { let mut __init: [cam_camnoc_addr_trans_client_info; 1] = core::mem::zeroed();
__init[0].client_name = ((b"icp1\0".as_ptr()) as *const u8);
__init[0].reg_enable = (((21768 as i32)) as u32);
__init[0].reg_offset0 = (((21784 as i32)) as u32);
__init[0].reg_base1 = (((21792 as i32)) as u32);
__init[0].reg_offset1 = (((21800 as i32)) as u32);
__init[0].reg_base2 = (((21808 as i32)) as u32);
__init[0].reg_offset2 = (((21816 as i32)) as u32);
__init[0].reg_base3 = (((21824 as i32)) as u32);
__init[0].reg_offset3 = (((21832 as i32)) as u32);
__init } };
    pub static mut cam975_cpas100_cpas_info: cam_cpas_info = unsafe { { let mut __init: cam_cpas_info = core::mem::zeroed();
__init.hw_caps_info.num_caps_registers = (((2 as i32)) as u32);
__init.hw_caps_info.hw_caps_offsets[0] = (((8 as i32)) as u32);
__init.hw_caps_info.hw_caps_offsets[1] = (((220 as i32)) as u32);
__init.qchannel_info[0] = (((&raw mut (cam975_cpas100_qchannel_info_rt))) as *mut cam_cpas_camnoc_qchannel);
__init.qchannel_info[1] = (((&raw mut (cam975_cpas100_qchannel_info_nrt))) as *mut cam_cpas_camnoc_qchannel);
__init.num_qchannel = (((2 as i32)) as u8);
__init.hw_caps_secure_info = (((&raw mut (cam975_cpas100_secure_info))) as *mut cam_cpas_secure_info);
__init.subpart_info = (((&raw mut (cam975_cpas_camera_subpart_info))) as *mut cam_cpas_subpart_info);
__init } };
    pub static mut cam975_cpas100_qchannel_info_rt: cam_cpas_camnoc_qchannel = unsafe { { let mut __init: cam_cpas_camnoc_qchannel = core::mem::zeroed();
__init.qchannel_ctrl = (((236 as i32)) as u32);
__init.qchannel_status = (((240 as i32)) as u32);
__init } };
    pub static mut cam975_cpas100_qchannel_info_nrt: cam_cpas_camnoc_qchannel = unsafe { { let mut __init: cam_cpas_camnoc_qchannel = core::mem::zeroed();
__init.qchannel_ctrl = (((244 as i32)) as u32);
__init.qchannel_status = (((248 as i32)) as u32);
__init } };
    pub static mut cam975_cpas100_secure_info: cam_cpas_secure_info = unsafe { { let mut __init: cam_cpas_secure_info = core::mem::zeroed();
__init.secure_access_ctrl_offset = (((28 as i32)) as u32);
__init.secure_access_ctrl_value = (4294967295 as u32);
__init } };
    pub static mut cam975_cpas_camera_subpart_info: cam_cpas_subpart_info = unsafe { { let mut __init: cam_cpas_subpart_info = core::mem::zeroed();
__init.num_bits = (((3 as i32)) as u32);
__init.hw_bitmap_mask[0][0] = (((4 as i32)) as u32);
__init.hw_bitmap_mask[0][1] = (((1 as u64)) as u32);
__init.hw_bitmap_mask[1][0] = (((4 as i32)) as u32);
__init.hw_bitmap_mask[1][1] = (((2 as u64)) as u32);
__init.hw_bitmap_mask[2][0] = (((4 as i32)) as u32);
__init.hw_bitmap_mask[2][1] = (((4 as u64)) as u32);
__init } };
    pub static mut cam_v975_cesta_info: cam_cpas_cesta_info = unsafe { { let mut __init: cam_cpas_cesta_info = core::mem::zeroed();
__init.vcd_info = (((((((&raw mut (cam_v975_100_vcd_info))) as *mut cam_cpas_vcd_info)).wrapping_offset(((0 as i32)) as isize))) as *mut cam_cpas_vcd_info);
__init.num_vcds = (((6 as u64)) as i32);
__init.cesta_reg_info = (((&raw mut (cam_cpas_v975_100_cesta_reg_info))) as *mut cam_cpas_cesta_vcd_reg_info);
__init } };
    pub static mut cam_v975_100_vcd_info: [cam_cpas_vcd_info; 6] = unsafe { { let mut __init: [cam_cpas_vcd_info; 6] = core::mem::zeroed();
__init[0].index = (0 as u8);
__init[0].r#type = (((1 as i32)) as u32);
__init[0].clk = ((b"cam_cc_tfe_0_clk_src\0".as_ptr()) as *const u8);
__init[1].index = (((1 as i32)) as u8);
__init[1].r#type = (((1 as i32)) as u32);
__init[1].clk = ((b"cam_cc_tfe_1_clk_src\0".as_ptr()) as *const u8);
__init[2].index = (((2 as i32)) as u8);
__init[2].r#type = (((1 as i32)) as u32);
__init[2].clk = ((b"cam_cc_tfe_2_clk_src\0".as_ptr()) as *const u8);
__init[3].index = (((6 as i32)) as u8);
__init[3].r#type = (((1 as i32)) as u32);
__init[3].clk = ((b"cam_cc_csid_clk_src\0".as_ptr()) as *const u8);
__init[4].index = (((7 as i32)) as u8);
__init[4].r#type = (((1 as i32)) as u32);
__init[4].clk = ((b"cam_cc_cphy_rx_clk_src\0".as_ptr()) as *const u8);
__init[5].index = (((8 as i32)) as u8);
__init[5].r#type = (0 as u32);
__init[5].clk = ((b"cam_cc_camnoc_axi_rt_clk_src\0".as_ptr()) as *const u8);
__init } };
    pub static mut cam_cpas_v975_100_cesta_reg_info: cam_cpas_cesta_vcd_reg_info = unsafe { { let mut __init: cam_cpas_cesta_vcd_reg_info = core::mem::zeroed();
__init.vcd_currol.reg_offset = (((9836 as i32)) as u32);
__init.vcd_currol.vcd_base_inc = (((528 as i32)) as u32);
__init.vcd_currol.num_vcds = (((8 as i32)) as u8);
__init } };
    pub static mut cam970_cpas110_camnoc_info_rt: cam_camnoc_info = unsafe { { let mut __init: cam_camnoc_info = core::mem::zeroed();
__init.specific = (((((((&raw mut (cam_cpas_v970_110_camnoc_specific_rt))) as *mut cam_camnoc_specific)).wrapping_offset(((0 as i32)) as isize))) as *mut cam_camnoc_specific);
__init.specific_size = (((5 as u64)) as i32);
__init.irq_sbm = (((&raw mut (cam_cpas_v970_110_irq_sbm_rt))) as *mut cam_camnoc_irq_sbm);
__init.irq_err = (((((((&raw mut (cam_cpas_v970_110_irq_err_rt))) as *mut cam_camnoc_irq_err)).wrapping_offset(((0 as i32)) as isize))) as *mut cam_camnoc_irq_err);
__init.irq_err_size = (((5 as u64)) as i32);
__init.err_logger = (((&raw mut (cam970_cpas110_err_logger_offsets))) as *mut cam_camnoc_err_logger_info);
__init.errata_wa_list = (((&raw mut (cam970_cpas110_errata_wa_list))) as *mut cam_cpas_hw_errata_wa_list);
__init.test_irq_info.sbm_enable_mask = (((32 as i32)) as u32);
__init.test_irq_info.sbm_clear_mask = (((4 as i32)) as u32);
__init } };
    pub static mut cam_cpas_v970_110_camnoc_specific_rt: [cam_camnoc_specific; 5] = unsafe { { let mut __init: [cam_camnoc_specific; 5] = core::mem::zeroed();
__init[0].port_name = ((b"RT0-TFE0,1_FULL_DS2_PDAF1_TFE2_RDI_IR_DS4_DS16\0".as_ptr()) as *const u8);
__init[0].enable = ((1 as i32)) != 0;
__init[0].priority_lut_low.enable = ((1 as i32)) != 0;
__init[0].priority_lut_low.access_type = (((2 as i32)) as u32);
__init[0].priority_lut_low.masked_value = ((0 as i32)) != 0;
__init[0].priority_lut_low.offset = (((17968 as i32)) as u32);
__init[0].priority_lut_low.value = (0 as u32);
__init[0].priority_lut_high.enable = ((1 as i32)) != 0;
__init[0].priority_lut_high.access_type = (((2 as i32)) as u32);
__init[0].priority_lut_high.masked_value = ((0 as i32)) != 0;
__init[0].priority_lut_high.offset = (((17972 as i32)) as u32);
__init[0].priority_lut_high.value = (0 as u32);
__init[0].urgency.enable = ((1 as i32)) != 0;
__init[0].urgency.access_type = (((2 as i32)) as u32);
__init[0].urgency.masked_value = ((0 as i32)) != 0;
__init[0].urgency.offset = (((17976 as i32)) as u32);
__init[0].urgency.value = (((7744 as i32)) as u32);
__init[0].danger_lut.enable = ((1 as i32)) != 0;
__init[0].danger_lut.access_type = (((2 as i32)) as u32);
__init[0].danger_lut.masked_value = ((0 as i32)) != 0;
__init[0].danger_lut.offset = (((17984 as i32)) as u32);
__init[0].danger_lut.value = (4294967040 as u32);
__init[0].safe_lut.enable = ((1 as i32)) != 0;
__init[0].safe_lut.access_type = (((2 as i32)) as u32);
__init[0].safe_lut.masked_value = ((0 as i32)) != 0;
__init[0].safe_lut.offset = (((17992 as i32)) as u32);
__init[0].safe_lut.value = (((15 as i32)) as u32);
__init[0].ubwc_ctl.enable = ((0 as i32)) != 0;
__init[0].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[0].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[0].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[0].dynattr_mainctl.offset = (((19976 as i32)) as u32);
__init[0].dynattr_mainctl.value = (0 as u32);
__init[0].qosgen_mainctl.enable = ((0 as i32)) != 0;
__init[0].qosgen_mainctl.access_type = (((2 as i32)) as u32);
__init[0].qosgen_mainctl.masked_value = ((0 as i32)) != 0;
__init[0].qosgen_mainctl.offset = (((16392 as i32)) as u32);
__init[0].qosgen_mainctl.value = (0 as u32);
__init[0].qosgen_shaping_low.enable = ((0 as i32)) != 0;
__init[0].qosgen_shaping_low.access_type = (((2 as i32)) as u32);
__init[0].qosgen_shaping_low.masked_value = ((0 as i32)) != 0;
__init[0].qosgen_shaping_low.offset = (((16416 as i32)) as u32);
__init[0].qosgen_shaping_low.value = (0 as u32);
__init[0].qosgen_shaping_high.enable = ((0 as i32)) != 0;
__init[0].qosgen_shaping_high.access_type = (((2 as i32)) as u32);
__init[0].qosgen_shaping_high.masked_value = ((0 as i32)) != 0;
__init[0].qosgen_shaping_high.offset = (((16420 as i32)) as u32);
__init[0].qosgen_shaping_high.value = (0 as u32);
__init[0].maxwr_low.enable = ((1 as i32)) != 0;
__init[0].maxwr_low.access_type = (0 as u32);
__init[0].maxwr_low.masked_value = ((0 as i32)) != 0;
__init[0].maxwr_low.offset = (((17952 as i32)) as u32);
__init[0].maxwr_low.value = (0 as u32);
__init[1].port_name = ((b"RT1-TFE0,1,2_PDAF_FD_IFE_LITE_0,1_RDI_GAMMA_STATS\0".as_ptr()) as *const u8);
__init[1].enable = ((1 as i32)) != 0;
__init[1].priority_lut_low.enable = ((1 as i32)) != 0;
__init[1].priority_lut_low.access_type = (((2 as i32)) as u32);
__init[1].priority_lut_low.masked_value = ((0 as i32)) != 0;
__init[1].priority_lut_low.offset = (((18480 as i32)) as u32);
__init[1].priority_lut_low.value = (0 as u32);
__init[1].priority_lut_high.enable = ((1 as i32)) != 0;
__init[1].priority_lut_high.access_type = (((2 as i32)) as u32);
__init[1].priority_lut_high.masked_value = ((0 as i32)) != 0;
__init[1].priority_lut_high.offset = (((18484 as i32)) as u32);
__init[1].priority_lut_high.value = (0 as u32);
__init[1].urgency.enable = ((1 as i32)) != 0;
__init[1].urgency.access_type = (((2 as i32)) as u32);
__init[1].urgency.masked_value = ((0 as i32)) != 0;
__init[1].urgency.offset = (((18488 as i32)) as u32);
__init[1].urgency.value = (((7232 as i32)) as u32);
__init[1].danger_lut.enable = ((1 as i32)) != 0;
__init[1].danger_lut.access_type = (((2 as i32)) as u32);
__init[1].danger_lut.masked_value = ((0 as i32)) != 0;
__init[1].danger_lut.offset = (((18496 as i32)) as u32);
__init[1].danger_lut.value = (4294967040 as u32);
__init[1].safe_lut.enable = ((1 as i32)) != 0;
__init[1].safe_lut.access_type = (((2 as i32)) as u32);
__init[1].safe_lut.masked_value = ((0 as i32)) != 0;
__init[1].safe_lut.offset = (((18504 as i32)) as u32);
__init[1].safe_lut.value = (((15 as i32)) as u32);
__init[1].ubwc_ctl.enable = ((0 as i32)) != 0;
__init[1].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[1].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[1].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[1].dynattr_mainctl.offset = (((20104 as i32)) as u32);
__init[1].dynattr_mainctl.value = (0 as u32);
__init[1].qosgen_mainctl.enable = ((0 as i32)) != 0;
__init[1].qosgen_mainctl.access_type = (((2 as i32)) as u32);
__init[1].qosgen_mainctl.masked_value = ((0 as i32)) != 0;
__init[1].qosgen_mainctl.offset = (((16520 as i32)) as u32);
__init[1].qosgen_mainctl.value = (0 as u32);
__init[1].qosgen_shaping_low.enable = ((0 as i32)) != 0;
__init[1].qosgen_shaping_low.access_type = (((2 as i32)) as u32);
__init[1].qosgen_shaping_low.masked_value = ((0 as i32)) != 0;
__init[1].qosgen_shaping_low.offset = (((16544 as i32)) as u32);
__init[1].qosgen_shaping_low.value = (0 as u32);
__init[1].qosgen_shaping_high.enable = ((0 as i32)) != 0;
__init[1].qosgen_shaping_high.access_type = (((2 as i32)) as u32);
__init[1].qosgen_shaping_high.masked_value = ((0 as i32)) != 0;
__init[1].qosgen_shaping_high.offset = (((16548 as i32)) as u32);
__init[1].qosgen_shaping_high.value = (0 as u32);
__init[1].maxwr_low.enable = ((1 as i32)) != 0;
__init[1].maxwr_low.access_type = (0 as u32);
__init[1].maxwr_low.masked_value = ((0 as i32)) != 0;
__init[1].maxwr_low.offset = (((18464 as i32)) as u32);
__init[1].maxwr_low.value = (0 as u32);
__init[2].port_name = ((b"RT2-TFE0,1,2_STATS\0".as_ptr()) as *const u8);
__init[2].enable = ((1 as i32)) != 0;
__init[2].priority_lut_low.enable = ((1 as i32)) != 0;
__init[2].priority_lut_low.access_type = (((2 as i32)) as u32);
__init[2].priority_lut_low.masked_value = ((0 as i32)) != 0;
__init[2].priority_lut_low.offset = (((18992 as i32)) as u32);
__init[2].priority_lut_low.value = (0 as u32);
__init[2].priority_lut_high.enable = ((1 as i32)) != 0;
__init[2].priority_lut_high.access_type = (((2 as i32)) as u32);
__init[2].priority_lut_high.masked_value = ((0 as i32)) != 0;
__init[2].priority_lut_high.offset = (((18996 as i32)) as u32);
__init[2].priority_lut_high.value = (0 as u32);
__init[2].urgency.enable = ((1 as i32)) != 0;
__init[2].urgency.access_type = (((2 as i32)) as u32);
__init[2].urgency.masked_value = ((0 as i32)) != 0;
__init[2].urgency.offset = (((19000 as i32)) as u32);
__init[2].urgency.value = (((7232 as i32)) as u32);
__init[2].danger_lut.enable = ((1 as i32)) != 0;
__init[2].danger_lut.access_type = (((2 as i32)) as u32);
__init[2].danger_lut.masked_value = ((0 as i32)) != 0;
__init[2].danger_lut.offset = (((19008 as i32)) as u32);
__init[2].danger_lut.value = (4294967040 as u32);
__init[2].safe_lut.enable = ((1 as i32)) != 0;
__init[2].safe_lut.access_type = (((2 as i32)) as u32);
__init[2].safe_lut.masked_value = ((0 as i32)) != 0;
__init[2].safe_lut.offset = (((19016 as i32)) as u32);
__init[2].safe_lut.value = (((15 as i32)) as u32);
__init[2].ubwc_ctl.enable = ((0 as i32)) != 0;
__init[2].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[2].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[2].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[2].dynattr_mainctl.offset = (((20232 as i32)) as u32);
__init[2].dynattr_mainctl.value = (0 as u32);
__init[2].qosgen_mainctl.enable = ((0 as i32)) != 0;
__init[2].qosgen_mainctl.access_type = (((2 as i32)) as u32);
__init[2].qosgen_mainctl.masked_value = ((0 as i32)) != 0;
__init[2].qosgen_mainctl.offset = (((16648 as i32)) as u32);
__init[2].qosgen_mainctl.value = (0 as u32);
__init[2].qosgen_shaping_low.enable = ((0 as i32)) != 0;
__init[2].qosgen_shaping_low.access_type = (((2 as i32)) as u32);
__init[2].qosgen_shaping_low.masked_value = ((0 as i32)) != 0;
__init[2].qosgen_shaping_low.offset = (((16672 as i32)) as u32);
__init[2].qosgen_shaping_low.value = (0 as u32);
__init[2].qosgen_shaping_high.enable = ((0 as i32)) != 0;
__init[2].qosgen_shaping_high.access_type = (((2 as i32)) as u32);
__init[2].qosgen_shaping_high.masked_value = ((0 as i32)) != 0;
__init[2].qosgen_shaping_high.offset = (((16676 as i32)) as u32);
__init[2].qosgen_shaping_high.value = (0 as u32);
__init[2].maxwr_low.enable = ((1 as i32)) != 0;
__init[2].maxwr_low.access_type = (0 as u32);
__init[2].maxwr_low.masked_value = ((0 as i32)) != 0;
__init[2].maxwr_low.offset = (((18976 as i32)) as u32);
__init[2].maxwr_low.value = (0 as u32);
__init[3].port_name = ((b"RT3-TFE0,1,2_IFE_LITE0,1_CDM\0".as_ptr()) as *const u8);
__init[3].enable = ((1 as i32)) != 0;
__init[3].priority_lut_low.enable = ((1 as i32)) != 0;
__init[3].priority_lut_low.access_type = (((2 as i32)) as u32);
__init[3].priority_lut_low.masked_value = ((0 as i32)) != 0;
__init[3].priority_lut_low.offset = (((19504 as i32)) as u32);
__init[3].priority_lut_low.value = (((1700091204 as i32)) as u32);
__init[3].priority_lut_high.enable = ((1 as i32)) != 0;
__init[3].priority_lut_high.access_type = (((2 as i32)) as u32);
__init[3].priority_lut_high.masked_value = ((0 as i32)) != 0;
__init[3].priority_lut_high.offset = (((19508 as i32)) as u32);
__init[3].priority_lut_high.value = (((1717986918 as i32)) as u32);
__init[3].urgency.enable = ((1 as i32)) != 0;
__init[3].urgency.access_type = (((2 as i32)) as u32);
__init[3].urgency.masked_value = ((0 as i32)) != 0;
__init[3].urgency.offset = (((19512 as i32)) as u32);
__init[3].urgency.value = (((4096 as i32)) as u32);
__init[3].danger_lut.enable = ((1 as i32)) != 0;
__init[3].danger_lut.access_type = (((2 as i32)) as u32);
__init[3].danger_lut.masked_value = ((0 as i32)) != 0;
__init[3].danger_lut.offset = (((19520 as i32)) as u32);
__init[3].danger_lut.value = (4294967040 as u32);
__init[3].safe_lut.enable = ((1 as i32)) != 0;
__init[3].safe_lut.access_type = (((2 as i32)) as u32);
__init[3].safe_lut.masked_value = ((0 as i32)) != 0;
__init[3].safe_lut.offset = (((19528 as i32)) as u32);
__init[3].safe_lut.value = (((15 as i32)) as u32);
__init[3].ubwc_ctl.enable = ((0 as i32)) != 0;
__init[3].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[3].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[3].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[3].dynattr_mainctl.offset = (((20360 as i32)) as u32);
__init[3].dynattr_mainctl.value = (0 as u32);
__init[3].qosgen_mainctl.enable = ((0 as i32)) != 0;
__init[3].qosgen_mainctl.access_type = (((2 as i32)) as u32);
__init[3].qosgen_mainctl.masked_value = ((0 as i32)) != 0;
__init[3].qosgen_mainctl.offset = (((16776 as i32)) as u32);
__init[3].qosgen_mainctl.value = (0 as u32);
__init[3].qosgen_shaping_low.enable = ((0 as i32)) != 0;
__init[3].qosgen_shaping_low.access_type = (((2 as i32)) as u32);
__init[3].qosgen_shaping_low.masked_value = ((0 as i32)) != 0;
__init[3].qosgen_shaping_low.offset = (((16800 as i32)) as u32);
__init[3].qosgen_shaping_low.value = (0 as u32);
__init[3].qosgen_shaping_high.enable = ((0 as i32)) != 0;
__init[3].qosgen_shaping_high.access_type = (((2 as i32)) as u32);
__init[3].qosgen_shaping_high.masked_value = ((0 as i32)) != 0;
__init[3].qosgen_shaping_high.offset = (((16804 as i32)) as u32);
__init[3].qosgen_shaping_high.value = (0 as u32);
__init[4].port_name = ((b"RT4-TFE0,1_RDI_IR_DS4_DS16_TFE2_FULL_DS2_PDAF1\0".as_ptr()) as *const u8);
__init[4].enable = ((1 as i32)) != 0;
__init[4].priority_lut_low.enable = ((1 as i32)) != 0;
__init[4].priority_lut_low.access_type = (((2 as i32)) as u32);
__init[4].priority_lut_low.masked_value = ((0 as i32)) != 0;
__init[4].priority_lut_low.offset = (((22576 as i32)) as u32);
__init[4].priority_lut_low.value = (0 as u32);
__init[4].priority_lut_high.enable = ((1 as i32)) != 0;
__init[4].priority_lut_high.access_type = (((2 as i32)) as u32);
__init[4].priority_lut_high.masked_value = ((0 as i32)) != 0;
__init[4].priority_lut_high.offset = (((22580 as i32)) as u32);
__init[4].priority_lut_high.value = (0 as u32);
__init[4].urgency.enable = ((1 as i32)) != 0;
__init[4].urgency.access_type = (((2 as i32)) as u32);
__init[4].urgency.masked_value = ((0 as i32)) != 0;
__init[4].urgency.offset = (((22584 as i32)) as u32);
__init[4].urgency.value = (((7744 as i32)) as u32);
__init[4].danger_lut.enable = ((1 as i32)) != 0;
__init[4].danger_lut.access_type = (((2 as i32)) as u32);
__init[4].danger_lut.masked_value = ((0 as i32)) != 0;
__init[4].danger_lut.offset = (((22592 as i32)) as u32);
__init[4].danger_lut.value = (4294967040 as u32);
__init[4].safe_lut.enable = ((1 as i32)) != 0;
__init[4].safe_lut.access_type = (((2 as i32)) as u32);
__init[4].safe_lut.masked_value = ((0 as i32)) != 0;
__init[4].safe_lut.offset = (((22600 as i32)) as u32);
__init[4].safe_lut.value = (((15 as i32)) as u32);
__init[4].ubwc_ctl.enable = ((0 as i32)) != 0;
__init[4].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[4].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[4].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[4].dynattr_mainctl.offset = (((21000 as i32)) as u32);
__init[4].dynattr_mainctl.value = (0 as u32);
__init[4].maxwr_low.enable = ((1 as i32)) != 0;
__init[4].maxwr_low.access_type = (0 as u32);
__init[4].maxwr_low.masked_value = ((0 as i32)) != 0;
__init[4].maxwr_low.offset = (((22560 as i32)) as u32);
__init[4].maxwr_low.value = (0 as u32);
__init } };
    pub static mut cam_cpas_v970_110_irq_sbm_rt: cam_camnoc_irq_sbm = unsafe { { let mut __init: cam_camnoc_irq_sbm = core::mem::zeroed();
__init.sbm_enable.access_type = (((2 as i32)) as u32);
__init.sbm_enable.enable = ((1 as i32)) != 0;
__init.sbm_enable.offset = (((576 as i32)) as u32);
__init.sbm_enable.value = (((3 as i32)) as u32);
__init.sbm_status.access_type = (0 as u32);
__init.sbm_status.enable = ((1 as i32)) != 0;
__init.sbm_status.offset = (((584 as i32)) as u32);
__init.sbm_clear.access_type = (((1 as i32)) as u32);
__init.sbm_clear.enable = ((1 as i32)) != 0;
__init.sbm_clear.offset = (((640 as i32)) as u32);
__init.sbm_clear.value = (((7 as i32)) as u32);
__init } };
    pub static mut cam_cpas_v970_110_irq_err_rt: [cam_camnoc_irq_err; 5] = unsafe { { let mut __init: [cam_camnoc_irq_err; 5] = core::mem::zeroed();
__init[0].irq_type = (0 as u32);
__init[0].enable = ((1 as i32)) != 0;
__init[0].sbm_port = (((1 as i32)) as u32);
__init[0].err_enable.access_type = (((2 as i32)) as u32);
__init[0].err_enable.enable = ((1 as i32)) != 0;
__init[0].err_enable.offset = (((8 as i32)) as u32);
__init[0].err_enable.value = (((1 as i32)) as u32);
__init[0].err_status.access_type = (0 as u32);
__init[0].err_status.enable = ((1 as i32)) != 0;
__init[0].err_status.offset = (((16 as i32)) as u32);
__init[0].err_clear.access_type = (((1 as i32)) as u32);
__init[0].err_clear.enable = ((1 as i32)) != 0;
__init[0].err_clear.offset = (((24 as i32)) as u32);
__init[0].err_clear.value = (((1 as i32)) as u32);
__init[1].irq_type = (((17 as i32)) as u32);
__init[1].enable = ((1 as i32)) != 0;
__init[1].sbm_port = (((2 as i32)) as u32);
__init[1].err_enable.access_type = (((2 as i32)) as u32);
__init[1].err_enable.enable = ((1 as i32)) != 0;
__init[1].err_enable.offset = (((18336 as i32)) as u32);
__init[1].err_enable.value = (((15 as i32)) as u32);
__init[1].err_status.access_type = (0 as u32);
__init[1].err_status.enable = ((1 as i32)) != 0;
__init[1].err_status.offset = (((18320 as i32)) as u32);
__init[1].err_clear.access_type = (((1 as i32)) as u32);
__init[1].err_clear.enable = ((1 as i32)) != 0;
__init[1].err_clear.offset = (((18328 as i32)) as u32);
__init[1].err_clear.value = (((1 as i32)) as u32);
__init[2].irq_type = (((20 as i32)) as u32);
__init[2].enable = ((0 as i32)) != 0;
__init[3].irq_type = (((21 as i32)) as u32);
__init[3].enable = ((0 as i32)) != 0;
__init[4].irq_type = (((22 as i32)) as u32);
__init[4].enable = ((0 as i32)) != 0;
__init[4].sbm_port = (((32 as i32)) as u32);
__init[4].err_enable.access_type = (((2 as i32)) as u32);
__init[4].err_enable.enable = ((1 as i32)) != 0;
__init[4].err_enable.offset = (((648 as i32)) as u32);
__init[4].err_enable.value = (((1 as i32)) as u32);
__init[4].err_status.access_type = (0 as u32);
__init[4].err_status.enable = ((1 as i32)) != 0;
__init[4].err_status.offset = (((656 as i32)) as u32);
__init[4].err_clear.enable = ((0 as i32)) != 0;
__init } };
    pub static mut cam970_cpas110_err_logger_offsets: cam_camnoc_err_logger_info = unsafe { { let mut __init: cam_camnoc_err_logger_info = core::mem::zeroed();
__init.mainctrl = (((8 as i32)) as u32);
__init.errvld = (((16 as i32)) as u32);
__init.errlog0_low = (((32 as i32)) as u32);
__init.errlog0_high = (((36 as i32)) as u32);
__init.errlog1_low = (((40 as i32)) as u32);
__init.errlog1_high = (((44 as i32)) as u32);
__init.errlog2_low = (((48 as i32)) as u32);
__init.errlog2_high = (((52 as i32)) as u32);
__init.errlog3_low = (((56 as i32)) as u32);
__init.errlog3_high = (((60 as i32)) as u32);
__init } };
    pub static mut cam970_cpas110_errata_wa_list: cam_cpas_hw_errata_wa_list = unsafe { { let mut __init: cam_cpas_hw_errata_wa_list = core::mem::zeroed();
__init.camnoc_flush_slave_pending_trans.enable = ((0 as i32)) != 0;
__init.camnoc_flush_slave_pending_trans.data.reg_info.access_type = (0 as u32);
__init.camnoc_flush_slave_pending_trans.data.reg_info.offset = (((768 as i32)) as u32);
__init.camnoc_flush_slave_pending_trans.data.reg_info.mask = (((917504 as i32)) as u32);
__init.camnoc_flush_slave_pending_trans.data.reg_info.value = (0 as u32);
__init.enable_icp_clk_for_qchannel.enable = ((0 as i32)) != 0;
__init } };
    pub static mut cam970_cpas110_camnoc_info_nrt: cam_camnoc_info = unsafe { { let mut __init: cam_camnoc_info = core::mem::zeroed();
__init.specific = (((((((&raw mut (cam_cpas_v970_110_camnoc_specific_nrt))) as *mut cam_camnoc_specific)).wrapping_offset(((0 as i32)) as isize))) as *mut cam_camnoc_specific);
__init.specific_size = (((11 as u64)) as i32);
__init.irq_sbm = (((&raw mut (cam_cpas_v970_110_irq_sbm_nrt))) as *mut cam_camnoc_irq_sbm);
__init.irq_err = (((((((&raw mut (cam_cpas_v970_110_irq_err_nrt))) as *mut cam_camnoc_irq_err)).wrapping_offset(((0 as i32)) as isize))) as *mut cam_camnoc_irq_err);
__init.irq_err_size = (((9 as u64)) as i32);
__init.err_logger = (((&raw mut (cam970_cpas110_err_logger_offsets))) as *mut cam_camnoc_err_logger_info);
__init.errata_wa_list = (((&raw mut (cam970_cpas110_errata_wa_list))) as *mut cam_cpas_hw_errata_wa_list);
__init.test_irq_info.sbm_enable_mask = (((1024 as i32)) as u32);
__init.test_irq_info.sbm_clear_mask = (((1 as i32)) as u32);
__init.addr_trans_info = (((&raw mut (cam970_cpas110_addr_trans_info))) as *mut cam_camnoc_addr_trans_info);
__init } };
    pub static mut cam_cpas_v970_110_camnoc_specific_nrt: [cam_camnoc_specific; 11] = unsafe { { let mut __init: [cam_camnoc_specific; 11] = core::mem::zeroed();
__init[0].port_name = ((b"NRT0-IPE_WR_1\0".as_ptr()) as *const u8);
__init[0].enable = ((1 as i32)) != 0;
__init[0].priority_lut_low.enable = ((0 as i32)) != 0;
__init[0].priority_lut_low.access_type = (((2 as i32)) as u32);
__init[0].priority_lut_low.masked_value = ((0 as i32)) != 0;
__init[0].priority_lut_low.offset = (((22064 as i32)) as u32);
__init[0].priority_lut_low.value = (0 as u32);
__init[0].priority_lut_high.enable = ((0 as i32)) != 0;
__init[0].priority_lut_high.access_type = (((2 as i32)) as u32);
__init[0].priority_lut_high.masked_value = ((0 as i32)) != 0;
__init[0].priority_lut_high.offset = (((22068 as i32)) as u32);
__init[0].priority_lut_high.value = (0 as u32);
__init[0].urgency.enable = ((1 as i32)) != 0;
__init[0].urgency.access_type = (((2 as i32)) as u32);
__init[0].urgency.masked_value = ((0 as i32)) != 0;
__init[0].urgency.offset = (((22072 as i32)) as u32);
__init[0].urgency.value = (((48 as i32)) as u32);
__init[0].danger_lut.enable = ((0 as i32)) != 0;
__init[0].danger_lut.access_type = (((2 as i32)) as u32);
__init[0].danger_lut.masked_value = ((0 as i32)) != 0;
__init[0].danger_lut.offset = (((22080 as i32)) as u32);
__init[0].danger_lut.value = (0 as u32);
__init[0].safe_lut.enable = ((0 as i32)) != 0;
__init[0].safe_lut.access_type = (((2 as i32)) as u32);
__init[0].safe_lut.masked_value = ((0 as i32)) != 0;
__init[0].safe_lut.offset = (((22088 as i32)) as u32);
__init[0].safe_lut.value = (((65535 as i32)) as u32);
__init[0].ubwc_ctl.enable = ((0 as i32)) != 0;
__init[0].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[0].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[0].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[0].dynattr_mainctl.offset = (((28680 as i32)) as u32);
__init[0].dynattr_mainctl.value = (0 as u32);
__init[0].qosgen_mainctl.enable = ((0 as i32)) != 0;
__init[0].qosgen_mainctl.access_type = (((2 as i32)) as u32);
__init[0].qosgen_mainctl.masked_value = ((0 as i32)) != 0;
__init[0].qosgen_mainctl.offset = (((18440 as i32)) as u32);
__init[0].qosgen_mainctl.value = (0 as u32);
__init[0].qosgen_shaping_low.enable = ((0 as i32)) != 0;
__init[0].qosgen_shaping_low.access_type = (((2 as i32)) as u32);
__init[0].qosgen_shaping_low.masked_value = ((0 as i32)) != 0;
__init[0].qosgen_shaping_low.offset = (((18464 as i32)) as u32);
__init[0].qosgen_shaping_low.value = (0 as u32);
__init[0].qosgen_shaping_high.enable = ((0 as i32)) != 0;
__init[0].qosgen_shaping_high.access_type = (((2 as i32)) as u32);
__init[0].qosgen_shaping_high.masked_value = ((0 as i32)) != 0;
__init[0].qosgen_shaping_high.offset = (((18468 as i32)) as u32);
__init[0].qosgen_shaping_high.value = (0 as u32);
__init[1].port_name = ((b"NRT1-IPE_WR_0\0".as_ptr()) as *const u8);
__init[1].enable = ((1 as i32)) != 0;
__init[1].priority_lut_low.enable = ((0 as i32)) != 0;
__init[1].priority_lut_low.access_type = (((2 as i32)) as u32);
__init[1].priority_lut_low.masked_value = ((0 as i32)) != 0;
__init[1].priority_lut_low.offset = (((22576 as i32)) as u32);
__init[1].priority_lut_low.value = (0 as u32);
__init[1].priority_lut_high.enable = ((0 as i32)) != 0;
__init[1].priority_lut_high.access_type = (((2 as i32)) as u32);
__init[1].priority_lut_high.masked_value = ((0 as i32)) != 0;
__init[1].priority_lut_high.offset = (((22580 as i32)) as u32);
__init[1].priority_lut_high.value = (0 as u32);
__init[1].urgency.enable = ((1 as i32)) != 0;
__init[1].urgency.access_type = (((2 as i32)) as u32);
__init[1].urgency.masked_value = ((0 as i32)) != 0;
__init[1].urgency.offset = (((22584 as i32)) as u32);
__init[1].urgency.value = (((48 as i32)) as u32);
__init[1].danger_lut.enable = ((0 as i32)) != 0;
__init[1].danger_lut.access_type = (((2 as i32)) as u32);
__init[1].danger_lut.masked_value = ((0 as i32)) != 0;
__init[1].danger_lut.offset = (((22592 as i32)) as u32);
__init[1].danger_lut.value = (0 as u32);
__init[1].safe_lut.enable = ((0 as i32)) != 0;
__init[1].safe_lut.access_type = (((2 as i32)) as u32);
__init[1].safe_lut.masked_value = ((0 as i32)) != 0;
__init[1].safe_lut.offset = (((22600 as i32)) as u32);
__init[1].safe_lut.value = (((65535 as i32)) as u32);
__init[1].ubwc_ctl.enable = ((0 as i32)) != 0;
__init[1].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[1].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[1].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[1].dynattr_mainctl.offset = (((28808 as i32)) as u32);
__init[1].dynattr_mainctl.value = (0 as u32);
__init[1].qosgen_mainctl.enable = ((0 as i32)) != 0;
__init[1].qosgen_mainctl.access_type = (((2 as i32)) as u32);
__init[1].qosgen_mainctl.masked_value = ((0 as i32)) != 0;
__init[1].qosgen_mainctl.offset = (((18568 as i32)) as u32);
__init[1].qosgen_mainctl.value = (0 as u32);
__init[1].qosgen_shaping_low.enable = ((0 as i32)) != 0;
__init[1].qosgen_shaping_low.access_type = (((2 as i32)) as u32);
__init[1].qosgen_shaping_low.masked_value = ((0 as i32)) != 0;
__init[1].qosgen_shaping_low.offset = (((18592 as i32)) as u32);
__init[1].qosgen_shaping_low.value = (0 as u32);
__init[1].qosgen_shaping_high.enable = ((0 as i32)) != 0;
__init[1].qosgen_shaping_high.access_type = (((2 as i32)) as u32);
__init[1].qosgen_shaping_high.masked_value = ((0 as i32)) != 0;
__init[1].qosgen_shaping_high.offset = (((18596 as i32)) as u32);
__init[1].qosgen_shaping_high.value = (0 as u32);
__init[1].maxwr_low.enable = ((0 as i32)) != 0;
__init[1].maxwr_low.access_type = (0 as u32);
__init[1].maxwr_low.masked_value = ((0 as i32)) != 0;
__init[1].maxwr_low.offset = (((22560 as i32)) as u32);
__init[1].maxwr_low.value = (0 as u32);
__init[2].port_name = ((b"NRT2-OFE_WR_1-CRE_WR\0".as_ptr()) as *const u8);
__init[2].enable = ((1 as i32)) != 0;
__init[2].priority_lut_low.enable = ((0 as i32)) != 0;
__init[2].priority_lut_low.access_type = (((2 as i32)) as u32);
__init[2].priority_lut_low.masked_value = ((0 as i32)) != 0;
__init[2].priority_lut_low.offset = (((24624 as i32)) as u32);
__init[2].priority_lut_low.value = (0 as u32);
__init[2].priority_lut_high.enable = ((0 as i32)) != 0;
__init[2].priority_lut_high.access_type = (((2 as i32)) as u32);
__init[2].priority_lut_high.masked_value = ((0 as i32)) != 0;
__init[2].priority_lut_high.offset = (((24628 as i32)) as u32);
__init[2].priority_lut_high.value = (0 as u32);
__init[2].urgency.enable = ((1 as i32)) != 0;
__init[2].urgency.access_type = (((2 as i32)) as u32);
__init[2].urgency.masked_value = ((0 as i32)) != 0;
__init[2].urgency.offset = (((24632 as i32)) as u32);
__init[2].urgency.value = (((48 as i32)) as u32);
__init[2].danger_lut.enable = ((0 as i32)) != 0;
__init[2].danger_lut.access_type = (((2 as i32)) as u32);
__init[2].danger_lut.masked_value = ((0 as i32)) != 0;
__init[2].danger_lut.offset = (((24640 as i32)) as u32);
__init[2].danger_lut.value = (0 as u32);
__init[2].safe_lut.enable = ((0 as i32)) != 0;
__init[2].safe_lut.access_type = (((2 as i32)) as u32);
__init[2].safe_lut.masked_value = ((0 as i32)) != 0;
__init[2].safe_lut.offset = (((24648 as i32)) as u32);
__init[2].safe_lut.value = (((65535 as i32)) as u32);
__init[2].ubwc_ctl.enable = ((0 as i32)) != 0;
__init[2].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[2].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[2].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[2].dynattr_mainctl.offset = (((28936 as i32)) as u32);
__init[2].dynattr_mainctl.value = (0 as u32);
__init[2].qosgen_mainctl.enable = ((0 as i32)) != 0;
__init[2].qosgen_mainctl.access_type = (((2 as i32)) as u32);
__init[2].qosgen_mainctl.masked_value = ((0 as i32)) != 0;
__init[2].qosgen_mainctl.offset = (((18696 as i32)) as u32);
__init[2].qosgen_mainctl.value = (0 as u32);
__init[2].qosgen_shaping_low.enable = ((0 as i32)) != 0;
__init[2].qosgen_shaping_low.access_type = (((2 as i32)) as u32);
__init[2].qosgen_shaping_low.masked_value = ((0 as i32)) != 0;
__init[2].qosgen_shaping_low.offset = (((18720 as i32)) as u32);
__init[2].qosgen_shaping_low.value = (0 as u32);
__init[2].qosgen_shaping_high.enable = ((0 as i32)) != 0;
__init[2].qosgen_shaping_high.access_type = (((2 as i32)) as u32);
__init[2].qosgen_shaping_high.masked_value = ((0 as i32)) != 0;
__init[2].qosgen_shaping_high.offset = (((18724 as i32)) as u32);
__init[2].qosgen_shaping_high.value = (0 as u32);
__init[2].maxwr_low.enable = ((0 as i32)) != 0;
__init[2].maxwr_low.access_type = (0 as u32);
__init[2].maxwr_low.masked_value = ((0 as i32)) != 0;
__init[2].maxwr_low.offset = (((24608 as i32)) as u32);
__init[2].maxwr_low.value = (0 as u32);
__init[3].port_name = ((b"NRT3-OFE_WR_0\0".as_ptr()) as *const u8);
__init[3].enable = ((1 as i32)) != 0;
__init[3].priority_lut_low.enable = ((0 as i32)) != 0;
__init[3].priority_lut_low.access_type = (((2 as i32)) as u32);
__init[3].priority_lut_low.masked_value = ((0 as i32)) != 0;
__init[3].priority_lut_low.offset = (((25136 as i32)) as u32);
__init[3].priority_lut_low.value = (0 as u32);
__init[3].priority_lut_high.enable = ((0 as i32)) != 0;
__init[3].priority_lut_high.access_type = (((2 as i32)) as u32);
__init[3].priority_lut_high.masked_value = ((0 as i32)) != 0;
__init[3].priority_lut_high.offset = (((25140 as i32)) as u32);
__init[3].priority_lut_high.value = (0 as u32);
__init[3].urgency.enable = ((1 as i32)) != 0;
__init[3].urgency.access_type = (((2 as i32)) as u32);
__init[3].urgency.masked_value = ((0 as i32)) != 0;
__init[3].urgency.offset = (((25144 as i32)) as u32);
__init[3].urgency.value = (((48 as i32)) as u32);
__init[3].danger_lut.enable = ((0 as i32)) != 0;
__init[3].danger_lut.access_type = (((2 as i32)) as u32);
__init[3].danger_lut.masked_value = ((0 as i32)) != 0;
__init[3].danger_lut.offset = (((25152 as i32)) as u32);
__init[3].danger_lut.value = (0 as u32);
__init[3].safe_lut.enable = ((0 as i32)) != 0;
__init[3].safe_lut.access_type = (((2 as i32)) as u32);
__init[3].safe_lut.masked_value = ((0 as i32)) != 0;
__init[3].safe_lut.offset = (((25160 as i32)) as u32);
__init[3].safe_lut.value = (((65535 as i32)) as u32);
__init[3].ubwc_ctl.enable = ((0 as i32)) != 0;
__init[3].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[3].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[3].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[3].dynattr_mainctl.offset = (((29064 as i32)) as u32);
__init[3].dynattr_mainctl.value = (0 as u32);
__init[3].qosgen_mainctl.enable = ((0 as i32)) != 0;
__init[3].qosgen_mainctl.access_type = (((2 as i32)) as u32);
__init[3].qosgen_mainctl.masked_value = ((0 as i32)) != 0;
__init[3].qosgen_mainctl.offset = (((18824 as i32)) as u32);
__init[3].qosgen_mainctl.value = (0 as u32);
__init[3].qosgen_shaping_low.enable = ((0 as i32)) != 0;
__init[3].qosgen_shaping_low.access_type = (((2 as i32)) as u32);
__init[3].qosgen_shaping_low.masked_value = ((0 as i32)) != 0;
__init[3].qosgen_shaping_low.offset = (((18848 as i32)) as u32);
__init[3].qosgen_shaping_low.value = (0 as u32);
__init[3].qosgen_shaping_high.enable = ((0 as i32)) != 0;
__init[3].qosgen_shaping_high.access_type = (((2 as i32)) as u32);
__init[3].qosgen_shaping_high.masked_value = ((0 as i32)) != 0;
__init[3].qosgen_shaping_high.offset = (((18852 as i32)) as u32);
__init[3].qosgen_shaping_high.value = (0 as u32);
__init[4].port_name = ((b"NRT4-OFE_RD\0".as_ptr()) as *const u8);
__init[4].enable = ((1 as i32)) != 0;
__init[4].priority_lut_low.enable = ((0 as i32)) != 0;
__init[4].priority_lut_low.access_type = (((2 as i32)) as u32);
__init[4].priority_lut_low.masked_value = ((0 as i32)) != 0;
__init[4].priority_lut_low.offset = (((25648 as i32)) as u32);
__init[4].priority_lut_low.value = (0 as u32);
__init[4].priority_lut_high.enable = ((0 as i32)) != 0;
__init[4].priority_lut_high.access_type = (((2 as i32)) as u32);
__init[4].priority_lut_high.masked_value = ((0 as i32)) != 0;
__init[4].priority_lut_high.offset = (((25652 as i32)) as u32);
__init[4].priority_lut_high.value = (0 as u32);
__init[4].urgency.enable = ((1 as i32)) != 0;
__init[4].urgency.access_type = (((2 as i32)) as u32);
__init[4].urgency.masked_value = ((0 as i32)) != 0;
__init[4].urgency.offset = (((25656 as i32)) as u32);
__init[4].urgency.value = (((3 as i32)) as u32);
__init[4].danger_lut.enable = ((0 as i32)) != 0;
__init[4].danger_lut.access_type = (((2 as i32)) as u32);
__init[4].danger_lut.masked_value = ((0 as i32)) != 0;
__init[4].danger_lut.offset = (((25664 as i32)) as u32);
__init[4].danger_lut.value = (0 as u32);
__init[4].safe_lut.enable = ((0 as i32)) != 0;
__init[4].safe_lut.access_type = (((2 as i32)) as u32);
__init[4].safe_lut.masked_value = ((0 as i32)) != 0;
__init[4].safe_lut.offset = (((25672 as i32)) as u32);
__init[4].safe_lut.value = (((65535 as i32)) as u32);
__init[4].ubwc_ctl.enable = ((0 as i32)) != 0;
__init[4].ubwc_ctl.access_type = (((2 as i32)) as u32);
__init[4].ubwc_ctl.masked_value = ((0 as i32)) != 0;
__init[4].ubwc_ctl.offset = (((25864 as i32)) as u32);
__init[4].ubwc_ctl.value = (((1 as i32)) as u32);
__init[4].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[4].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[4].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[4].dynattr_mainctl.offset = (((29192 as i32)) as u32);
__init[4].dynattr_mainctl.value = (0 as u32);
__init[4].qosgen_mainctl.enable = ((0 as i32)) != 0;
__init[4].qosgen_mainctl.access_type = (((2 as i32)) as u32);
__init[4].qosgen_mainctl.masked_value = ((0 as i32)) != 0;
__init[4].qosgen_mainctl.offset = (((18952 as i32)) as u32);
__init[4].qosgen_mainctl.value = (0 as u32);
__init[4].qosgen_shaping_low.enable = ((0 as i32)) != 0;
__init[4].qosgen_shaping_low.access_type = (((2 as i32)) as u32);
__init[4].qosgen_shaping_low.masked_value = ((0 as i32)) != 0;
__init[4].qosgen_shaping_low.offset = (((18976 as i32)) as u32);
__init[4].qosgen_shaping_low.value = (0 as u32);
__init[4].qosgen_shaping_high.enable = ((0 as i32)) != 0;
__init[4].qosgen_shaping_high.access_type = (((2 as i32)) as u32);
__init[4].qosgen_shaping_high.masked_value = ((0 as i32)) != 0;
__init[4].qosgen_shaping_high.offset = (((18980 as i32)) as u32);
__init[4].qosgen_shaping_high.value = (0 as u32);
__init[4].maxrd_low.enable = ((0 as i32)) != 0;
__init[4].maxrd_low.access_type = (0 as u32);
__init[4].maxrd_low.masked_value = ((0 as i32)) != 0;
__init[4].maxrd_low.offset = (((25616 as i32)) as u32);
__init[4].maxrd_low.value = (0 as u32);
__init[5].port_name = ((b"NRT5-CRE_RD\0".as_ptr()) as *const u8);
__init[5].enable = ((1 as i32)) != 0;
__init[5].priority_lut_low.enable = ((0 as i32)) != 0;
__init[5].priority_lut_low.access_type = (((2 as i32)) as u32);
__init[5].priority_lut_low.masked_value = ((0 as i32)) != 0;
__init[5].priority_lut_low.offset = (((26160 as i32)) as u32);
__init[5].priority_lut_low.value = (0 as u32);
__init[5].priority_lut_high.enable = ((0 as i32)) != 0;
__init[5].priority_lut_high.access_type = (((2 as i32)) as u32);
__init[5].priority_lut_high.masked_value = ((0 as i32)) != 0;
__init[5].priority_lut_high.offset = (((26164 as i32)) as u32);
__init[5].priority_lut_high.value = (0 as u32);
__init[5].urgency.enable = ((1 as i32)) != 0;
__init[5].urgency.access_type = (((2 as i32)) as u32);
__init[5].urgency.masked_value = ((0 as i32)) != 0;
__init[5].urgency.offset = (((26168 as i32)) as u32);
__init[5].urgency.value = (((3 as i32)) as u32);
__init[5].danger_lut.enable = ((0 as i32)) != 0;
__init[5].danger_lut.access_type = (((2 as i32)) as u32);
__init[5].danger_lut.masked_value = ((0 as i32)) != 0;
__init[5].danger_lut.offset = (((26176 as i32)) as u32);
__init[5].danger_lut.value = (0 as u32);
__init[5].safe_lut.enable = ((0 as i32)) != 0;
__init[5].safe_lut.access_type = (((2 as i32)) as u32);
__init[5].safe_lut.masked_value = ((0 as i32)) != 0;
__init[5].safe_lut.offset = (((26184 as i32)) as u32);
__init[5].safe_lut.value = (((65535 as i32)) as u32);
__init[5].ubwc_ctl.enable = ((0 as i32)) != 0;
__init[5].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[5].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[5].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[5].dynattr_mainctl.offset = (((29320 as i32)) as u32);
__init[5].dynattr_mainctl.value = (0 as u32);
__init[5].qosgen_mainctl.enable = ((1 as i32)) != 0;
__init[5].qosgen_mainctl.access_type = (((2 as i32)) as u32);
__init[5].qosgen_mainctl.masked_value = ((0 as i32)) != 0;
__init[5].qosgen_mainctl.offset = (((19080 as i32)) as u32);
__init[5].qosgen_mainctl.value = (((2 as i32)) as u32);
__init[5].qosgen_shaping_low.enable = ((1 as i32)) != 0;
__init[5].qosgen_shaping_low.access_type = (((2 as i32)) as u32);
__init[5].qosgen_shaping_low.masked_value = ((0 as i32)) != 0;
__init[5].qosgen_shaping_low.offset = (((19104 as i32)) as u32);
__init[5].qosgen_shaping_low.value = (0 as u32);
__init[5].qosgen_shaping_high.enable = ((0 as i32)) != 0;
__init[5].qosgen_shaping_high.access_type = (((2 as i32)) as u32);
__init[5].qosgen_shaping_high.masked_value = ((0 as i32)) != 0;
__init[5].qosgen_shaping_high.offset = (((19108 as i32)) as u32);
__init[5].qosgen_shaping_high.value = (((336860180 as i32)) as u32);
__init[5].maxrd_low.enable = ((0 as i32)) != 0;
__init[5].maxrd_low.access_type = (0 as u32);
__init[5].maxrd_low.masked_value = ((0 as i32)) != 0;
__init[5].maxrd_low.offset = (((26128 as i32)) as u32);
__init[5].maxrd_low.value = (0 as u32);
__init[6].port_name = ((b"NRT6-JPEG0,1,2,3_RD_WR\0".as_ptr()) as *const u8);
__init[6].enable = ((1 as i32)) != 0;
__init[6].priority_lut_low.enable = ((0 as i32)) != 0;
__init[6].priority_lut_low.access_type = (((2 as i32)) as u32);
__init[6].priority_lut_low.masked_value = ((0 as i32)) != 0;
__init[6].priority_lut_low.offset = (((26672 as i32)) as u32);
__init[6].priority_lut_low.value = (0 as u32);
__init[6].priority_lut_high.enable = ((0 as i32)) != 0;
__init[6].priority_lut_high.access_type = (((2 as i32)) as u32);
__init[6].priority_lut_high.masked_value = ((0 as i32)) != 0;
__init[6].priority_lut_high.offset = (((26676 as i32)) as u32);
__init[6].priority_lut_high.value = (0 as u32);
__init[6].urgency.enable = ((1 as i32)) != 0;
__init[6].urgency.access_type = (((2 as i32)) as u32);
__init[6].urgency.masked_value = ((0 as i32)) != 0;
__init[6].urgency.offset = (((26680 as i32)) as u32);
__init[6].urgency.value = (((34 as i32)) as u32);
__init[6].danger_lut.enable = ((0 as i32)) != 0;
__init[6].danger_lut.access_type = (((2 as i32)) as u32);
__init[6].danger_lut.masked_value = ((0 as i32)) != 0;
__init[6].danger_lut.offset = (((26688 as i32)) as u32);
__init[6].danger_lut.value = (0 as u32);
__init[6].safe_lut.enable = ((0 as i32)) != 0;
__init[6].safe_lut.access_type = (((2 as i32)) as u32);
__init[6].safe_lut.masked_value = ((0 as i32)) != 0;
__init[6].safe_lut.offset = (((26696 as i32)) as u32);
__init[6].safe_lut.value = (((65535 as i32)) as u32);
__init[6].ubwc_ctl.enable = ((0 as i32)) != 0;
__init[6].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[6].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[6].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[6].dynattr_mainctl.offset = (((29448 as i32)) as u32);
__init[6].dynattr_mainctl.value = (0 as u32);
__init[6].qosgen_mainctl.enable = ((1 as i32)) != 0;
__init[6].qosgen_mainctl.access_type = (((2 as i32)) as u32);
__init[6].qosgen_mainctl.masked_value = ((0 as i32)) != 0;
__init[6].qosgen_mainctl.offset = (((19208 as i32)) as u32);
__init[6].qosgen_mainctl.value = (0 as u32);
__init[6].qosgen_shaping_low.enable = ((1 as i32)) != 0;
__init[6].qosgen_shaping_low.access_type = (((2 as i32)) as u32);
__init[6].qosgen_shaping_low.masked_value = ((0 as i32)) != 0;
__init[6].qosgen_shaping_low.offset = (((19232 as i32)) as u32);
__init[6].qosgen_shaping_low.value = (0 as u32);
__init[6].qosgen_shaping_high.enable = ((1 as i32)) != 0;
__init[6].qosgen_shaping_high.access_type = (((2 as i32)) as u32);
__init[6].qosgen_shaping_high.masked_value = ((0 as i32)) != 0;
__init[6].qosgen_shaping_high.offset = (((19236 as i32)) as u32);
__init[6].qosgen_shaping_high.value = (0 as u32);
__init[6].maxwr_low.enable = ((0 as i32)) != 0;
__init[6].maxwr_low.access_type = (0 as u32);
__init[6].maxwr_low.masked_value = ((0 as i32)) != 0;
__init[6].maxwr_low.offset = (((26656 as i32)) as u32);
__init[6].maxwr_low.value = (0 as u32);
__init[6].maxrd_low.enable = ((0 as i32)) != 0;
__init[6].maxrd_low.access_type = (0 as u32);
__init[6].maxrd_low.masked_value = ((0 as i32)) != 0;
__init[6].maxrd_low.offset = (((26640 as i32)) as u32);
__init[6].maxrd_low.value = (0 as u32);
__init[7].port_name = ((b"NRT7-IPE_RD_1\0".as_ptr()) as *const u8);
__init[7].enable = ((1 as i32)) != 0;
__init[7].priority_lut_low.enable = ((0 as i32)) != 0;
__init[7].priority_lut_low.access_type = (((2 as i32)) as u32);
__init[7].priority_lut_low.masked_value = ((0 as i32)) != 0;
__init[7].priority_lut_low.offset = (((27184 as i32)) as u32);
__init[7].priority_lut_low.value = (0 as u32);
__init[7].priority_lut_high.enable = ((0 as i32)) != 0;
__init[7].priority_lut_high.access_type = (((2 as i32)) as u32);
__init[7].priority_lut_high.masked_value = ((0 as i32)) != 0;
__init[7].priority_lut_high.offset = (((27188 as i32)) as u32);
__init[7].priority_lut_high.value = (0 as u32);
__init[7].urgency.enable = ((1 as i32)) != 0;
__init[7].urgency.access_type = (((2 as i32)) as u32);
__init[7].urgency.masked_value = ((0 as i32)) != 0;
__init[7].urgency.offset = (((27192 as i32)) as u32);
__init[7].urgency.value = (((3 as i32)) as u32);
__init[7].danger_lut.enable = ((0 as i32)) != 0;
__init[7].danger_lut.access_type = (((2 as i32)) as u32);
__init[7].danger_lut.masked_value = ((0 as i32)) != 0;
__init[7].danger_lut.offset = (((27200 as i32)) as u32);
__init[7].danger_lut.value = (0 as u32);
__init[7].safe_lut.enable = ((0 as i32)) != 0;
__init[7].safe_lut.access_type = (((2 as i32)) as u32);
__init[7].safe_lut.masked_value = ((0 as i32)) != 0;
__init[7].safe_lut.offset = (((27208 as i32)) as u32);
__init[7].safe_lut.value = (((65535 as i32)) as u32);
__init[7].ubwc_ctl.enable = ((0 as i32)) != 0;
__init[7].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[7].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[7].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[7].dynattr_mainctl.offset = (((29576 as i32)) as u32);
__init[7].dynattr_mainctl.value = (0 as u32);
__init[7].qosgen_mainctl.enable = ((0 as i32)) != 0;
__init[7].qosgen_mainctl.access_type = (((2 as i32)) as u32);
__init[7].qosgen_mainctl.masked_value = ((0 as i32)) != 0;
__init[7].qosgen_mainctl.offset = (((19336 as i32)) as u32);
__init[7].qosgen_mainctl.value = (0 as u32);
__init[7].qosgen_shaping_low.enable = ((0 as i32)) != 0;
__init[7].qosgen_shaping_low.access_type = (((2 as i32)) as u32);
__init[7].qosgen_shaping_low.masked_value = ((0 as i32)) != 0;
__init[7].qosgen_shaping_low.offset = (((19360 as i32)) as u32);
__init[7].qosgen_shaping_low.value = (0 as u32);
__init[7].qosgen_shaping_high.enable = ((0 as i32)) != 0;
__init[7].qosgen_shaping_high.access_type = (((2 as i32)) as u32);
__init[7].qosgen_shaping_high.masked_value = ((0 as i32)) != 0;
__init[7].qosgen_shaping_high.offset = (((19364 as i32)) as u32);
__init[7].qosgen_shaping_high.value = (0 as u32);
__init[7].maxrd_low.enable = ((0 as i32)) != 0;
__init[7].maxrd_low.access_type = (0 as u32);
__init[7].maxrd_low.masked_value = ((0 as i32)) != 0;
__init[7].maxrd_low.offset = (((27152 as i32)) as u32);
__init[7].maxrd_low.value = (0 as u32);
__init[8].port_name = ((b"NRT9-CDM_IPE_OFE\0".as_ptr()) as *const u8);
__init[8].enable = ((1 as i32)) != 0;
__init[8].priority_lut_low.enable = ((0 as i32)) != 0;
__init[8].priority_lut_low.access_type = (((2 as i32)) as u32);
__init[8].priority_lut_low.masked_value = ((0 as i32)) != 0;
__init[8].priority_lut_low.offset = (((28208 as i32)) as u32);
__init[8].priority_lut_low.value = (0 as u32);
__init[8].priority_lut_high.enable = ((0 as i32)) != 0;
__init[8].priority_lut_high.access_type = (((2 as i32)) as u32);
__init[8].priority_lut_high.masked_value = ((0 as i32)) != 0;
__init[8].priority_lut_high.offset = (((28212 as i32)) as u32);
__init[8].priority_lut_high.value = (0 as u32);
__init[8].urgency.enable = ((1 as i32)) != 0;
__init[8].urgency.access_type = (((2 as i32)) as u32);
__init[8].urgency.masked_value = ((0 as i32)) != 0;
__init[8].urgency.offset = (((28216 as i32)) as u32);
__init[8].urgency.value = (((3 as i32)) as u32);
__init[8].danger_lut.enable = ((0 as i32)) != 0;
__init[8].danger_lut.access_type = (((2 as i32)) as u32);
__init[8].danger_lut.masked_value = ((0 as i32)) != 0;
__init[8].danger_lut.offset = (((28224 as i32)) as u32);
__init[8].danger_lut.value = (0 as u32);
__init[8].safe_lut.enable = ((0 as i32)) != 0;
__init[8].safe_lut.access_type = (((2 as i32)) as u32);
__init[8].safe_lut.masked_value = ((0 as i32)) != 0;
__init[8].safe_lut.offset = (((28232 as i32)) as u32);
__init[8].safe_lut.value = (((65535 as i32)) as u32);
__init[8].ubwc_ctl.enable = ((0 as i32)) != 0;
__init[8].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[8].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[8].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[8].dynattr_mainctl.offset = (((29832 as i32)) as u32);
__init[8].dynattr_mainctl.value = (0 as u32);
__init[8].qosgen_mainctl.enable = ((0 as i32)) != 0;
__init[8].qosgen_mainctl.access_type = (((2 as i32)) as u32);
__init[8].qosgen_mainctl.masked_value = ((0 as i32)) != 0;
__init[8].qosgen_mainctl.offset = (((19592 as i32)) as u32);
__init[8].qosgen_mainctl.value = (0 as u32);
__init[8].qosgen_shaping_low.enable = ((0 as i32)) != 0;
__init[8].qosgen_shaping_low.access_type = (((2 as i32)) as u32);
__init[8].qosgen_shaping_low.masked_value = ((0 as i32)) != 0;
__init[8].qosgen_shaping_low.offset = (((19616 as i32)) as u32);
__init[8].qosgen_shaping_low.value = (0 as u32);
__init[8].qosgen_shaping_high.enable = ((0 as i32)) != 0;
__init[8].qosgen_shaping_high.access_type = (((2 as i32)) as u32);
__init[8].qosgen_shaping_high.masked_value = ((0 as i32)) != 0;
__init[8].qosgen_shaping_high.offset = (((19620 as i32)) as u32);
__init[8].qosgen_shaping_high.value = (0 as u32);
__init[8].maxrd_low.enable = ((0 as i32)) != 0;
__init[8].maxrd_low.access_type = (0 as u32);
__init[8].maxrd_low.masked_value = ((0 as i32)) != 0;
__init[8].maxrd_low.offset = (((28176 as i32)) as u32);
__init[8].maxrd_low.value = (0 as u32);
__init[9].port_name = ((b"ICP_0_RD_WR\0".as_ptr()) as *const u8);
__init[9].enable = ((0 as i32)) != 0;
__init[9].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[9].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[9].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[9].dynattr_mainctl.offset = (((29960 as i32)) as u32);
__init[9].dynattr_mainctl.value = (0 as u32);
__init[9].qosgen_mainctl.enable = ((0 as i32)) != 0;
__init[9].qosgen_mainctl.access_type = (((2 as i32)) as u32);
__init[9].qosgen_mainctl.masked_value = ((0 as i32)) != 0;
__init[9].qosgen_mainctl.offset = (((19720 as i32)) as u32);
__init[9].qosgen_mainctl.value = (((64 as i32)) as u32);
__init[9].qosgen_shaping_low.enable = ((0 as i32)) != 0;
__init[9].qosgen_shaping_low.access_type = (((2 as i32)) as u32);
__init[9].qosgen_shaping_low.masked_value = ((0 as i32)) != 0;
__init[9].qosgen_shaping_low.offset = (((19744 as i32)) as u32);
__init[9].qosgen_shaping_low.value = (0 as u32);
__init[9].qosgen_shaping_high.enable = ((0 as i32)) != 0;
__init[9].qosgen_shaping_high.access_type = (((2 as i32)) as u32);
__init[9].qosgen_shaping_high.masked_value = ((0 as i32)) != 0;
__init[9].qosgen_shaping_high.offset = (((19748 as i32)) as u32);
__init[9].qosgen_shaping_high.value = (0 as u32);
__init[10].port_name = ((b"ICP_1_RD_WR\0".as_ptr()) as *const u8);
__init[10].enable = ((0 as i32)) != 0;
__init[10].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[10].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[10].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[10].dynattr_mainctl.offset = (((30088 as i32)) as u32);
__init[10].dynattr_mainctl.value = (0 as u32);
__init[10].qosgen_mainctl.enable = ((0 as i32)) != 0;
__init[10].qosgen_mainctl.access_type = (((2 as i32)) as u32);
__init[10].qosgen_mainctl.masked_value = ((0 as i32)) != 0;
__init[10].qosgen_mainctl.offset = (((19848 as i32)) as u32);
__init[10].qosgen_mainctl.value = (((64 as i32)) as u32);
__init[10].qosgen_shaping_low.enable = ((0 as i32)) != 0;
__init[10].qosgen_shaping_low.access_type = (((2 as i32)) as u32);
__init[10].qosgen_shaping_low.masked_value = ((0 as i32)) != 0;
__init[10].qosgen_shaping_low.offset = (((19872 as i32)) as u32);
__init[10].qosgen_shaping_low.value = (0 as u32);
__init[10].qosgen_shaping_high.enable = ((0 as i32)) != 0;
__init[10].qosgen_shaping_high.access_type = (((2 as i32)) as u32);
__init[10].qosgen_shaping_high.masked_value = ((0 as i32)) != 0;
__init[10].qosgen_shaping_high.offset = (((19876 as i32)) as u32);
__init[10].qosgen_shaping_high.value = (0 as u32);
__init } };
    pub static mut cam_cpas_v970_110_irq_sbm_nrt: cam_camnoc_irq_sbm = unsafe { { let mut __init: cam_camnoc_irq_sbm = core::mem::zeroed();
__init.sbm_enable.access_type = (((2 as i32)) as u32);
__init.sbm_enable.enable = ((1 as i32)) != 0;
__init.sbm_enable.offset = (((576 as i32)) as u32);
__init.sbm_enable.value = (((31 as i32)) as u32);
__init.sbm_status.access_type = (0 as u32);
__init.sbm_status.enable = ((1 as i32)) != 0;
__init.sbm_status.offset = (((584 as i32)) as u32);
__init.sbm_clear.access_type = (((1 as i32)) as u32);
__init.sbm_clear.enable = ((1 as i32)) != 0;
__init.sbm_clear.offset = (((640 as i32)) as u32);
__init.sbm_clear.value = (((7 as i32)) as u32);
__init } };
    pub static mut cam_cpas_v970_110_irq_err_nrt: [cam_camnoc_irq_err; 9] = unsafe { { let mut __init: [cam_camnoc_irq_err; 9] = core::mem::zeroed();
__init[0].irq_type = (0 as u32);
__init[0].enable = ((1 as i32)) != 0;
__init[0].sbm_port = (((1 as i32)) as u32);
__init[0].err_enable.access_type = (((2 as i32)) as u32);
__init[0].err_enable.enable = ((1 as i32)) != 0;
__init[0].err_enable.offset = (((8 as i32)) as u32);
__init[0].err_enable.value = (((1 as i32)) as u32);
__init[0].err_status.access_type = (0 as u32);
__init[0].err_status.enable = ((1 as i32)) != 0;
__init[0].err_status.offset = (((16 as i32)) as u32);
__init[0].err_clear.access_type = (((1 as i32)) as u32);
__init[0].err_clear.enable = ((1 as i32)) != 0;
__init[0].err_clear.offset = (((24 as i32)) as u32);
__init[0].err_clear.value = (((1 as i32)) as u32);
__init[1].irq_type = (((15 as i32)) as u32);
__init[1].enable = ((1 as i32)) != 0;
__init[1].sbm_port = (((4 as i32)) as u32);
__init[1].err_enable.access_type = (((2 as i32)) as u32);
__init[1].err_enable.enable = ((1 as i32)) != 0;
__init[1].err_enable.offset = (((25504 as i32)) as u32);
__init[1].err_enable.value = (((15 as i32)) as u32);
__init[1].err_status.access_type = (0 as u32);
__init[1].err_status.enable = ((1 as i32)) != 0;
__init[1].err_status.offset = (((25488 as i32)) as u32);
__init[1].err_clear.access_type = (((1 as i32)) as u32);
__init[1].err_clear.enable = ((1 as i32)) != 0;
__init[1].err_clear.offset = (((25496 as i32)) as u32);
__init[1].err_clear.value = (((1 as i32)) as u32);
__init[2].irq_type = (((16 as i32)) as u32);
__init[2].enable = ((1 as i32)) != 0;
__init[2].sbm_port = (((8 as i32)) as u32);
__init[2].err_enable.access_type = (((2 as i32)) as u32);
__init[2].err_enable.enable = ((1 as i32)) != 0;
__init[2].err_enable.offset = (((25888 as i32)) as u32);
__init[2].err_enable.value = (((255 as i32)) as u32);
__init[2].err_status.access_type = (0 as u32);
__init[2].err_status.enable = ((1 as i32)) != 0;
__init[2].err_status.offset = (((25872 as i32)) as u32);
__init[2].err_clear.access_type = (((1 as i32)) as u32);
__init[2].err_clear.enable = ((1 as i32)) != 0;
__init[2].err_clear.offset = (((25880 as i32)) as u32);
__init[2].err_clear.value = (((1 as i32)) as u32);
__init[3].irq_type = (((8 as i32)) as u32);
__init[3].enable = ((1 as i32)) != 0;
__init[3].sbm_port = (((2 as i32)) as u32);
__init[3].err_enable.access_type = (((2 as i32)) as u32);
__init[3].err_enable.enable = ((1 as i32)) != 0;
__init[3].err_enable.offset = (((22944 as i32)) as u32);
__init[3].err_enable.value = (((15 as i32)) as u32);
__init[3].err_status.access_type = (0 as u32);
__init[3].err_status.enable = ((1 as i32)) != 0;
__init[3].err_status.offset = (((22928 as i32)) as u32);
__init[3].err_clear.access_type = (((1 as i32)) as u32);
__init[3].err_clear.enable = ((1 as i32)) != 0;
__init[3].err_clear.offset = (((22936 as i32)) as u32);
__init[3].err_clear.value = (((1 as i32)) as u32);
__init[4].irq_type = (((12 as i32)) as u32);
__init[4].enable = ((1 as i32)) != 0;
__init[4].sbm_port = (((16 as i32)) as u32);
__init[4].err_enable.access_type = (((2 as i32)) as u32);
__init[4].err_enable.enable = ((1 as i32)) != 0;
__init[4].err_enable.offset = (((27424 as i32)) as u32);
__init[4].err_enable.value = (((255 as i32)) as u32);
__init[4].err_status.access_type = (0 as u32);
__init[4].err_status.enable = ((1 as i32)) != 0;
__init[4].err_status.offset = (((27408 as i32)) as u32);
__init[4].err_clear.access_type = (((1 as i32)) as u32);
__init[4].err_clear.enable = ((1 as i32)) != 0;
__init[4].err_clear.offset = (((27416 as i32)) as u32);
__init[4].err_clear.value = (((255 as i32)) as u32);
__init[5].irq_type = (((19 as i32)) as u32);
__init[5].enable = ((0 as i32)) != 0;
__init[5].sbm_port = (((64 as i32)) as u32);
__init[5].err_enable.access_type = (((2 as i32)) as u32);
__init[5].err_enable.enable = ((1 as i32)) != 0;
__init[5].err_enable.offset = (((648 as i32)) as u32);
__init[5].err_enable.value = (((14 as i32)) as u32);
__init[5].err_status.access_type = (0 as u32);
__init[5].err_status.enable = ((1 as i32)) != 0;
__init[5].err_status.offset = (((656 as i32)) as u32);
__init[5].err_clear.enable = ((0 as i32)) != 0;
__init[6].irq_type = (((20 as i32)) as u32);
__init[6].enable = ((0 as i32)) != 0;
__init[7].irq_type = (((21 as i32)) as u32);
__init[7].enable = ((0 as i32)) != 0;
__init[8].irq_type = (((22 as i32)) as u32);
__init[8].enable = ((0 as i32)) != 0;
__init[8].sbm_port = (((1024 as i32)) as u32);
__init[8].err_enable.access_type = (((2 as i32)) as u32);
__init[8].err_enable.enable = ((1 as i32)) != 0;
__init[8].err_enable.offset = (((648 as i32)) as u32);
__init[8].err_enable.value = (((2 as i32)) as u32);
__init[8].err_status.access_type = (0 as u32);
__init[8].err_status.enable = ((1 as i32)) != 0;
__init[8].err_status.offset = (((656 as i32)) as u32);
__init[8].err_clear.enable = ((0 as i32)) != 0;
__init } };
    pub static mut cam970_cpas110_addr_trans_info: cam_camnoc_addr_trans_info = unsafe { { let mut __init: cam_camnoc_addr_trans_info = core::mem::zeroed();
__init.num_supported_clients = (((1 as u64)) as u8);
__init.addr_trans_client_info = (((((((&raw mut (cam970_cpas110_addr_trans_client_info))) as *mut cam_camnoc_addr_trans_client_info)).wrapping_offset(((0 as i32)) as isize))) as *mut cam_camnoc_addr_trans_client_info);
__init } };
    pub static mut cam970_cpas110_addr_trans_client_info: [cam_camnoc_addr_trans_client_info; 1] = unsafe { { let mut __init: [cam_camnoc_addr_trans_client_info; 1] = core::mem::zeroed();
__init[0].client_name = ((b"icp1\0".as_ptr()) as *const u8);
__init[0].reg_enable = (((21768 as i32)) as u32);
__init[0].reg_offset0 = (((21784 as i32)) as u32);
__init[0].reg_base1 = (((21792 as i32)) as u32);
__init[0].reg_offset1 = (((21800 as i32)) as u32);
__init[0].reg_base2 = (((21808 as i32)) as u32);
__init[0].reg_offset2 = (((21816 as i32)) as u32);
__init[0].reg_base3 = (((21824 as i32)) as u32);
__init[0].reg_offset3 = (((21832 as i32)) as u32);
__init } };
    pub static mut cam970_cpas110_cpas_info: cam_cpas_info = unsafe { { let mut __init: cam_cpas_info = core::mem::zeroed();
__init.hw_caps_info.num_caps_registers = (((2 as i32)) as u32);
__init.hw_caps_info.hw_caps_offsets[0] = (((8 as i32)) as u32);
__init.hw_caps_info.hw_caps_offsets[1] = (((220 as i32)) as u32);
__init.qchannel_info[0] = (((&raw mut (cam970_cpas110_qchannel_info_rt))) as *mut cam_cpas_camnoc_qchannel);
__init.qchannel_info[1] = (((&raw mut (cam970_cpas110_qchannel_info_nrt))) as *mut cam_cpas_camnoc_qchannel);
__init.num_qchannel = (((2 as i32)) as u8);
__init.hw_caps_secure_info = (((&raw mut (cam970_cpas110_secure_info))) as *mut cam_cpas_secure_info);
__init.subpart_info = (((&raw mut (cam970_cpas_camera_subpart_info))) as *mut cam_cpas_subpart_info);
__init } };
    pub static mut cam970_cpas110_qchannel_info_rt: cam_cpas_camnoc_qchannel = unsafe { { let mut __init: cam_cpas_camnoc_qchannel = core::mem::zeroed();
__init.qchannel_ctrl = (((236 as i32)) as u32);
__init.qchannel_status = (((240 as i32)) as u32);
__init } };
    pub static mut cam970_cpas110_qchannel_info_nrt: cam_cpas_camnoc_qchannel = unsafe { { let mut __init: cam_cpas_camnoc_qchannel = core::mem::zeroed();
__init.qchannel_ctrl = (((244 as i32)) as u32);
__init.qchannel_status = (((248 as i32)) as u32);
__init } };
    pub static mut cam970_cpas110_secure_info: cam_cpas_secure_info = unsafe { { let mut __init: cam_cpas_secure_info = core::mem::zeroed();
__init.secure_access_ctrl_offset = (((28 as i32)) as u32);
__init.secure_access_ctrl_value = (4294967295 as u32);
__init } };
    pub static mut cam970_cpas_camera_subpart_info: cam_cpas_subpart_info = unsafe { { let mut __init: cam_cpas_subpart_info = core::mem::zeroed();
__init.num_bits = (((3 as i32)) as u32);
__init.hw_bitmap_mask[0][0] = (((4 as i32)) as u32);
__init.hw_bitmap_mask[0][1] = (((1 as u64)) as u32);
__init.hw_bitmap_mask[1][0] = (((4 as i32)) as u32);
__init.hw_bitmap_mask[1][1] = (((2 as u64)) as u32);
__init.hw_bitmap_mask[2][0] = (((4 as i32)) as u32);
__init.hw_bitmap_mask[2][1] = (((4 as u64)) as u32);
__init } };
    pub static mut cam980_cpas100_camnoc_info_rt: cam_camnoc_info = unsafe { { let mut __init: cam_camnoc_info = core::mem::zeroed();
__init.specific = (((((((&raw mut (cam_cpas_v980_100_camnoc_specific_rt))) as *mut cam_camnoc_specific)).wrapping_offset(((0 as i32)) as isize))) as *mut cam_camnoc_specific);
__init.specific_size = (((5 as u64)) as i32);
__init.irq_sbm = (((&raw mut (cam_cpas_v980_100_irq_sbm_rt))) as *mut cam_camnoc_irq_sbm);
__init.irq_err = (((((((&raw mut (cam_cpas_v980_100_irq_err_rt))) as *mut cam_camnoc_irq_err)).wrapping_offset(((0 as i32)) as isize))) as *mut cam_camnoc_irq_err);
__init.irq_err_size = (((5 as u64)) as i32);
__init.err_logger = (((&raw mut (cam980_cpas100_err_logger_offsets))) as *mut cam_camnoc_err_logger_info);
__init.errata_wa_list = (((&raw mut (cam980_cpas100_errata_wa_list))) as *mut cam_cpas_hw_errata_wa_list);
__init.test_irq_info.sbm_enable_mask = (((32 as i32)) as u32);
__init.test_irq_info.sbm_clear_mask = (((4 as i32)) as u32);
__init } };
    pub static mut cam_cpas_v980_100_camnoc_specific_rt: [cam_camnoc_specific; 5] = unsafe { { let mut __init: [cam_camnoc_specific; 5] = core::mem::zeroed();
__init[0].port_name = ((b"RT0-TFE0,1_FULL_DS2_PDAF1_TFE2_RDI_IR_DS4_DS16\0".as_ptr()) as *const u8);
__init[0].enable = ((1 as i32)) != 0;
__init[0].priority_lut_low.enable = ((1 as i32)) != 0;
__init[0].priority_lut_low.access_type = (((2 as i32)) as u32);
__init[0].priority_lut_low.masked_value = ((0 as i32)) != 0;
__init[0].priority_lut_low.offset = (((17968 as i32)) as u32);
__init[0].priority_lut_low.value = (((1717917012 as i32)) as u32);
__init[0].priority_lut_high.enable = ((1 as i32)) != 0;
__init[0].priority_lut_high.access_type = (((2 as i32)) as u32);
__init[0].priority_lut_high.masked_value = ((0 as i32)) != 0;
__init[0].priority_lut_high.offset = (((17972 as i32)) as u32);
__init[0].priority_lut_high.value = (((1717986918 as i32)) as u32);
__init[0].urgency.enable = ((1 as i32)) != 0;
__init[0].urgency.access_type = (((2 as i32)) as u32);
__init[0].urgency.masked_value = ((0 as i32)) != 0;
__init[0].urgency.offset = (((17976 as i32)) as u32);
__init[0].urgency.value = (((7744 as i32)) as u32);
__init[0].danger_lut.enable = ((1 as i32)) != 0;
__init[0].danger_lut.access_type = (((2 as i32)) as u32);
__init[0].danger_lut.masked_value = ((0 as i32)) != 0;
__init[0].danger_lut.offset = (((17984 as i32)) as u32);
__init[0].danger_lut.value = (4294967040 as u32);
__init[0].safe_lut.enable = ((1 as i32)) != 0;
__init[0].safe_lut.access_type = (((2 as i32)) as u32);
__init[0].safe_lut.masked_value = ((0 as i32)) != 0;
__init[0].safe_lut.offset = (((17992 as i32)) as u32);
__init[0].safe_lut.value = (((15 as i32)) as u32);
__init[0].ubwc_ctl.enable = ((0 as i32)) != 0;
__init[0].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[0].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[0].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[0].dynattr_mainctl.offset = (((19976 as i32)) as u32);
__init[0].dynattr_mainctl.value = (0 as u32);
__init[0].qosgen_mainctl.enable = ((0 as i32)) != 0;
__init[0].qosgen_mainctl.access_type = (((2 as i32)) as u32);
__init[0].qosgen_mainctl.masked_value = ((0 as i32)) != 0;
__init[0].qosgen_mainctl.offset = (((16392 as i32)) as u32);
__init[0].qosgen_mainctl.value = (0 as u32);
__init[0].qosgen_shaping_low.enable = ((0 as i32)) != 0;
__init[0].qosgen_shaping_low.access_type = (((2 as i32)) as u32);
__init[0].qosgen_shaping_low.masked_value = ((0 as i32)) != 0;
__init[0].qosgen_shaping_low.offset = (((16416 as i32)) as u32);
__init[0].qosgen_shaping_low.value = (0 as u32);
__init[0].qosgen_shaping_high.enable = ((0 as i32)) != 0;
__init[0].qosgen_shaping_high.access_type = (((2 as i32)) as u32);
__init[0].qosgen_shaping_high.masked_value = ((0 as i32)) != 0;
__init[0].qosgen_shaping_high.offset = (((16420 as i32)) as u32);
__init[0].qosgen_shaping_high.value = (0 as u32);
__init[0].maxwr_low.enable = ((1 as i32)) != 0;
__init[0].maxwr_low.access_type = (0 as u32);
__init[0].maxwr_low.masked_value = ((0 as i32)) != 0;
__init[0].maxwr_low.offset = (((17952 as i32)) as u32);
__init[0].maxwr_low.value = (0 as u32);
__init[1].port_name = ((b"RT1-TFE0,1,2_PDAF_FD_IFE_LITE_0,1_RDI_GAMMA_STATS\0".as_ptr()) as *const u8);
__init[1].enable = ((1 as i32)) != 0;
__init[1].priority_lut_low.enable = ((1 as i32)) != 0;
__init[1].priority_lut_low.access_type = (((2 as i32)) as u32);
__init[1].priority_lut_low.masked_value = ((0 as i32)) != 0;
__init[1].priority_lut_low.offset = (((18480 as i32)) as u32);
__init[1].priority_lut_low.value = (((1431585860 as i32)) as u32);
__init[1].priority_lut_high.enable = ((1 as i32)) != 0;
__init[1].priority_lut_high.access_type = (((2 as i32)) as u32);
__init[1].priority_lut_high.masked_value = ((0 as i32)) != 0;
__init[1].priority_lut_high.offset = (((18484 as i32)) as u32);
__init[1].priority_lut_high.value = (((1717986917 as i32)) as u32);
__init[1].urgency.enable = ((1 as i32)) != 0;
__init[1].urgency.access_type = (((2 as i32)) as u32);
__init[1].urgency.masked_value = ((0 as i32)) != 0;
__init[1].urgency.offset = (((18488 as i32)) as u32);
__init[1].urgency.value = (((7232 as i32)) as u32);
__init[1].danger_lut.enable = ((1 as i32)) != 0;
__init[1].danger_lut.access_type = (((2 as i32)) as u32);
__init[1].danger_lut.masked_value = ((0 as i32)) != 0;
__init[1].danger_lut.offset = (((18496 as i32)) as u32);
__init[1].danger_lut.value = (4294967040 as u32);
__init[1].safe_lut.enable = ((1 as i32)) != 0;
__init[1].safe_lut.access_type = (((2 as i32)) as u32);
__init[1].safe_lut.masked_value = ((0 as i32)) != 0;
__init[1].safe_lut.offset = (((18504 as i32)) as u32);
__init[1].safe_lut.value = (((15 as i32)) as u32);
__init[1].ubwc_ctl.enable = ((0 as i32)) != 0;
__init[1].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[1].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[1].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[1].dynattr_mainctl.offset = (((20104 as i32)) as u32);
__init[1].dynattr_mainctl.value = (0 as u32);
__init[1].qosgen_mainctl.enable = ((0 as i32)) != 0;
__init[1].qosgen_mainctl.access_type = (((2 as i32)) as u32);
__init[1].qosgen_mainctl.masked_value = ((0 as i32)) != 0;
__init[1].qosgen_mainctl.offset = (((16520 as i32)) as u32);
__init[1].qosgen_mainctl.value = (0 as u32);
__init[1].qosgen_shaping_low.enable = ((0 as i32)) != 0;
__init[1].qosgen_shaping_low.access_type = (((2 as i32)) as u32);
__init[1].qosgen_shaping_low.masked_value = ((0 as i32)) != 0;
__init[1].qosgen_shaping_low.offset = (((16544 as i32)) as u32);
__init[1].qosgen_shaping_low.value = (0 as u32);
__init[1].qosgen_shaping_high.enable = ((0 as i32)) != 0;
__init[1].qosgen_shaping_high.access_type = (((2 as i32)) as u32);
__init[1].qosgen_shaping_high.masked_value = ((0 as i32)) != 0;
__init[1].qosgen_shaping_high.offset = (((16548 as i32)) as u32);
__init[1].qosgen_shaping_high.value = (0 as u32);
__init[1].maxwr_low.enable = ((1 as i32)) != 0;
__init[1].maxwr_low.access_type = (0 as u32);
__init[1].maxwr_low.masked_value = ((0 as i32)) != 0;
__init[1].maxwr_low.offset = (((18464 as i32)) as u32);
__init[1].maxwr_low.value = (0 as u32);
__init[2].port_name = ((b"RT2-TFE0,1,2_STATS\0".as_ptr()) as *const u8);
__init[2].enable = ((1 as i32)) != 0;
__init[2].priority_lut_low.enable = ((1 as i32)) != 0;
__init[2].priority_lut_low.access_type = (((2 as i32)) as u32);
__init[2].priority_lut_low.masked_value = ((0 as i32)) != 0;
__init[2].priority_lut_low.offset = (((18992 as i32)) as u32);
__init[2].priority_lut_low.value = (((1431651396 as i32)) as u32);
__init[2].priority_lut_high.enable = ((1 as i32)) != 0;
__init[2].priority_lut_high.access_type = (((2 as i32)) as u32);
__init[2].priority_lut_high.masked_value = ((0 as i32)) != 0;
__init[2].priority_lut_high.offset = (((18996 as i32)) as u32);
__init[2].priority_lut_high.value = (((1717986917 as i32)) as u32);
__init[2].urgency.enable = ((1 as i32)) != 0;
__init[2].urgency.access_type = (((2 as i32)) as u32);
__init[2].urgency.masked_value = ((0 as i32)) != 0;
__init[2].urgency.offset = (((19000 as i32)) as u32);
__init[2].urgency.value = (((7232 as i32)) as u32);
__init[2].danger_lut.enable = ((1 as i32)) != 0;
__init[2].danger_lut.access_type = (((2 as i32)) as u32);
__init[2].danger_lut.masked_value = ((0 as i32)) != 0;
__init[2].danger_lut.offset = (((19008 as i32)) as u32);
__init[2].danger_lut.value = (4294967040 as u32);
__init[2].safe_lut.enable = ((1 as i32)) != 0;
__init[2].safe_lut.access_type = (((2 as i32)) as u32);
__init[2].safe_lut.masked_value = ((0 as i32)) != 0;
__init[2].safe_lut.offset = (((19016 as i32)) as u32);
__init[2].safe_lut.value = (((15 as i32)) as u32);
__init[2].ubwc_ctl.enable = ((0 as i32)) != 0;
__init[2].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[2].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[2].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[2].dynattr_mainctl.offset = (((20232 as i32)) as u32);
__init[2].dynattr_mainctl.value = (0 as u32);
__init[2].qosgen_mainctl.enable = ((0 as i32)) != 0;
__init[2].qosgen_mainctl.access_type = (((2 as i32)) as u32);
__init[2].qosgen_mainctl.masked_value = ((0 as i32)) != 0;
__init[2].qosgen_mainctl.offset = (((16648 as i32)) as u32);
__init[2].qosgen_mainctl.value = (0 as u32);
__init[2].qosgen_shaping_low.enable = ((0 as i32)) != 0;
__init[2].qosgen_shaping_low.access_type = (((2 as i32)) as u32);
__init[2].qosgen_shaping_low.masked_value = ((0 as i32)) != 0;
__init[2].qosgen_shaping_low.offset = (((16672 as i32)) as u32);
__init[2].qosgen_shaping_low.value = (0 as u32);
__init[2].qosgen_shaping_high.enable = ((0 as i32)) != 0;
__init[2].qosgen_shaping_high.access_type = (((2 as i32)) as u32);
__init[2].qosgen_shaping_high.masked_value = ((0 as i32)) != 0;
__init[2].qosgen_shaping_high.offset = (((16676 as i32)) as u32);
__init[2].qosgen_shaping_high.value = (0 as u32);
__init[2].maxwr_low.enable = ((1 as i32)) != 0;
__init[2].maxwr_low.access_type = (0 as u32);
__init[2].maxwr_low.masked_value = ((0 as i32)) != 0;
__init[2].maxwr_low.offset = (((18976 as i32)) as u32);
__init[2].maxwr_low.value = (0 as u32);
__init[3].port_name = ((b"RT3-TFE0,1,2_IFE_LITE0,1_CDM\0".as_ptr()) as *const u8);
__init[3].enable = ((1 as i32)) != 0;
__init[3].priority_lut_low.enable = ((0 as i32)) != 0;
__init[3].priority_lut_low.access_type = (((2 as i32)) as u32);
__init[3].priority_lut_low.masked_value = ((0 as i32)) != 0;
__init[3].priority_lut_low.offset = (((19504 as i32)) as u32);
__init[3].priority_lut_low.value = (((858993459 as i32)) as u32);
__init[3].priority_lut_high.enable = ((0 as i32)) != 0;
__init[3].priority_lut_high.access_type = (((2 as i32)) as u32);
__init[3].priority_lut_high.masked_value = ((0 as i32)) != 0;
__init[3].priority_lut_high.offset = (((19508 as i32)) as u32);
__init[3].priority_lut_high.value = (((858993459 as i32)) as u32);
__init[3].urgency.enable = ((1 as i32)) != 0;
__init[3].urgency.access_type = (((2 as i32)) as u32);
__init[3].urgency.masked_value = ((0 as i32)) != 0;
__init[3].urgency.offset = (((19512 as i32)) as u32);
__init[3].urgency.value = (((3 as i32)) as u32);
__init[3].danger_lut.enable = ((0 as i32)) != 0;
__init[3].danger_lut.access_type = (((2 as i32)) as u32);
__init[3].danger_lut.masked_value = ((0 as i32)) != 0;
__init[3].danger_lut.offset = (((19520 as i32)) as u32);
__init[3].danger_lut.value = (0 as u32);
__init[3].safe_lut.enable = ((0 as i32)) != 0;
__init[3].safe_lut.access_type = (((2 as i32)) as u32);
__init[3].safe_lut.masked_value = ((0 as i32)) != 0;
__init[3].safe_lut.offset = (((19528 as i32)) as u32);
__init[3].safe_lut.value = (((15 as i32)) as u32);
__init[3].ubwc_ctl.enable = ((0 as i32)) != 0;
__init[3].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[3].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[3].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[3].dynattr_mainctl.offset = (((20360 as i32)) as u32);
__init[3].dynattr_mainctl.value = (0 as u32);
__init[3].qosgen_mainctl.enable = ((0 as i32)) != 0;
__init[3].qosgen_mainctl.access_type = (((2 as i32)) as u32);
__init[3].qosgen_mainctl.masked_value = ((0 as i32)) != 0;
__init[3].qosgen_mainctl.offset = (((16776 as i32)) as u32);
__init[3].qosgen_mainctl.value = (0 as u32);
__init[3].qosgen_shaping_low.enable = ((0 as i32)) != 0;
__init[3].qosgen_shaping_low.access_type = (((2 as i32)) as u32);
__init[3].qosgen_shaping_low.masked_value = ((0 as i32)) != 0;
__init[3].qosgen_shaping_low.offset = (((16800 as i32)) as u32);
__init[3].qosgen_shaping_low.value = (0 as u32);
__init[3].qosgen_shaping_high.enable = ((0 as i32)) != 0;
__init[3].qosgen_shaping_high.access_type = (((2 as i32)) as u32);
__init[3].qosgen_shaping_high.masked_value = ((0 as i32)) != 0;
__init[3].qosgen_shaping_high.offset = (((16804 as i32)) as u32);
__init[3].qosgen_shaping_high.value = (0 as u32);
__init[4].port_name = ((b"RT4-TFE0,1_RDI_IR_DS4_DS16_TFE2_FULL_DS2_PDAF1\0".as_ptr()) as *const u8);
__init[4].enable = ((1 as i32)) != 0;
__init[4].priority_lut_low.enable = ((1 as i32)) != 0;
__init[4].priority_lut_low.access_type = (((2 as i32)) as u32);
__init[4].priority_lut_low.masked_value = ((0 as i32)) != 0;
__init[4].priority_lut_low.offset = (((21040 as i32)) as u32);
__init[4].priority_lut_low.value = (((1700091204 as i32)) as u32);
__init[4].priority_lut_high.enable = ((1 as i32)) != 0;
__init[4].priority_lut_high.access_type = (((2 as i32)) as u32);
__init[4].priority_lut_high.masked_value = ((0 as i32)) != 0;
__init[4].priority_lut_high.offset = (((21044 as i32)) as u32);
__init[4].priority_lut_high.value = (((1717986918 as i32)) as u32);
__init[4].urgency.enable = ((1 as i32)) != 0;
__init[4].urgency.access_type = (((2 as i32)) as u32);
__init[4].urgency.masked_value = ((0 as i32)) != 0;
__init[4].urgency.offset = (((21048 as i32)) as u32);
__init[4].urgency.value = (((7744 as i32)) as u32);
__init[4].danger_lut.enable = ((1 as i32)) != 0;
__init[4].danger_lut.access_type = (((2 as i32)) as u32);
__init[4].danger_lut.masked_value = ((0 as i32)) != 0;
__init[4].danger_lut.offset = (((21056 as i32)) as u32);
__init[4].danger_lut.value = (4294967040 as u32);
__init[4].safe_lut.enable = ((1 as i32)) != 0;
__init[4].safe_lut.access_type = (((2 as i32)) as u32);
__init[4].safe_lut.masked_value = ((0 as i32)) != 0;
__init[4].safe_lut.offset = (((21064 as i32)) as u32);
__init[4].safe_lut.value = (((15 as i32)) as u32);
__init[4].ubwc_ctl.enable = ((0 as i32)) != 0;
__init[4].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[4].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[4].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[4].dynattr_mainctl.offset = (((21512 as i32)) as u32);
__init[4].dynattr_mainctl.value = (0 as u32);
__init[4].maxwr_low.enable = ((1 as i32)) != 0;
__init[4].maxwr_low.access_type = (0 as u32);
__init[4].maxwr_low.masked_value = ((0 as i32)) != 0;
__init[4].maxwr_low.offset = (((21024 as i32)) as u32);
__init[4].maxwr_low.value = (0 as u32);
__init } };
    pub static mut cam_cpas_v980_100_irq_sbm_rt: cam_camnoc_irq_sbm = unsafe { { let mut __init: cam_camnoc_irq_sbm = core::mem::zeroed();
__init.sbm_enable.access_type = (((2 as i32)) as u32);
__init.sbm_enable.enable = ((1 as i32)) != 0;
__init.sbm_enable.offset = (((576 as i32)) as u32);
__init.sbm_enable.value = (((3 as i32)) as u32);
__init.sbm_status.access_type = (0 as u32);
__init.sbm_status.enable = ((1 as i32)) != 0;
__init.sbm_status.offset = (((584 as i32)) as u32);
__init.sbm_clear.access_type = (((1 as i32)) as u32);
__init.sbm_clear.enable = ((1 as i32)) != 0;
__init.sbm_clear.offset = (((640 as i32)) as u32);
__init.sbm_clear.value = (((7 as i32)) as u32);
__init } };
    pub static mut cam_cpas_v980_100_irq_err_rt: [cam_camnoc_irq_err; 5] = unsafe { { let mut __init: [cam_camnoc_irq_err; 5] = core::mem::zeroed();
__init[0].irq_type = (0 as u32);
__init[0].enable = ((1 as i32)) != 0;
__init[0].sbm_port = (((1 as i32)) as u32);
__init[0].err_enable.access_type = (((2 as i32)) as u32);
__init[0].err_enable.enable = ((1 as i32)) != 0;
__init[0].err_enable.offset = (((8 as i32)) as u32);
__init[0].err_enable.value = (((1 as i32)) as u32);
__init[0].err_status.access_type = (0 as u32);
__init[0].err_status.enable = ((1 as i32)) != 0;
__init[0].err_status.offset = (((16 as i32)) as u32);
__init[0].err_clear.access_type = (((1 as i32)) as u32);
__init[0].err_clear.enable = ((1 as i32)) != 0;
__init[0].err_clear.offset = (((24 as i32)) as u32);
__init[0].err_clear.value = (((1 as i32)) as u32);
__init[1].irq_type = (((17 as i32)) as u32);
__init[1].enable = ((0 as i32)) != 0;
__init[1].sbm_port = (((2 as i32)) as u32);
__init[1].err_enable.access_type = (((2 as i32)) as u32);
__init[1].err_enable.enable = ((0 as i32)) != 0;
__init[1].err_enable.offset = (((18336 as i32)) as u32);
__init[1].err_enable.value = (((15 as i32)) as u32);
__init[1].err_status.access_type = (0 as u32);
__init[1].err_status.enable = ((0 as i32)) != 0;
__init[1].err_status.offset = (((18320 as i32)) as u32);
__init[1].err_clear.access_type = (((1 as i32)) as u32);
__init[1].err_clear.enable = ((0 as i32)) != 0;
__init[1].err_clear.offset = (((18328 as i32)) as u32);
__init[1].err_clear.value = (((1 as i32)) as u32);
__init[2].irq_type = (((20 as i32)) as u32);
__init[2].enable = ((0 as i32)) != 0;
__init[3].irq_type = (((21 as i32)) as u32);
__init[3].enable = ((0 as i32)) != 0;
__init[4].irq_type = (((22 as i32)) as u32);
__init[4].enable = ((0 as i32)) != 0;
__init[4].sbm_port = (((32 as i32)) as u32);
__init[4].err_enable.access_type = (((2 as i32)) as u32);
__init[4].err_enable.enable = ((1 as i32)) != 0;
__init[4].err_enable.offset = (((648 as i32)) as u32);
__init[4].err_enable.value = (((1 as i32)) as u32);
__init[4].err_status.access_type = (0 as u32);
__init[4].err_status.enable = ((1 as i32)) != 0;
__init[4].err_status.offset = (((656 as i32)) as u32);
__init[4].err_clear.enable = ((0 as i32)) != 0;
__init } };
    pub static mut cam980_cpas100_err_logger_offsets: cam_camnoc_err_logger_info = unsafe { { let mut __init: cam_camnoc_err_logger_info = core::mem::zeroed();
__init.mainctrl = (((8 as i32)) as u32);
__init.errvld = (((16 as i32)) as u32);
__init.errlog0_low = (((32 as i32)) as u32);
__init.errlog0_high = (((36 as i32)) as u32);
__init.errlog1_low = (((40 as i32)) as u32);
__init.errlog1_high = (((44 as i32)) as u32);
__init.errlog2_low = (((48 as i32)) as u32);
__init.errlog2_high = (((52 as i32)) as u32);
__init.errlog3_low = (((56 as i32)) as u32);
__init.errlog3_high = (((60 as i32)) as u32);
__init } };
    pub static mut cam980_cpas100_errata_wa_list: cam_cpas_hw_errata_wa_list = unsafe { { let mut __init: cam_cpas_hw_errata_wa_list = core::mem::zeroed();
__init.camnoc_flush_slave_pending_trans.enable = ((0 as i32)) != 0;
__init.camnoc_flush_slave_pending_trans.data.reg_info.access_type = (0 as u32);
__init.camnoc_flush_slave_pending_trans.data.reg_info.offset = (((768 as i32)) as u32);
__init.camnoc_flush_slave_pending_trans.data.reg_info.mask = (((917504 as i32)) as u32);
__init.camnoc_flush_slave_pending_trans.data.reg_info.value = (0 as u32);
__init.enable_icp_clk_for_qchannel.enable = ((0 as i32)) != 0;
__init } };
    pub static mut cam980_cpas100_camnoc_info_nrt: cam_camnoc_info = unsafe { { let mut __init: cam_camnoc_info = core::mem::zeroed();
__init.specific = (((((((&raw mut (cam_cpas_v980_100_camnoc_specific_nrt))) as *mut cam_camnoc_specific)).wrapping_offset(((0 as i32)) as isize))) as *mut cam_camnoc_specific);
__init.specific_size = (((12 as u64)) as i32);
__init.irq_sbm = (((&raw mut (cam_cpas_v980_100_irq_sbm_nrt))) as *mut cam_camnoc_irq_sbm);
__init.irq_err = (((((((&raw mut (cam_cpas_v980_100_irq_err_nrt))) as *mut cam_camnoc_irq_err)).wrapping_offset(((0 as i32)) as isize))) as *mut cam_camnoc_irq_err);
__init.irq_err_size = (((10 as u64)) as i32);
__init.err_logger = (((&raw mut (cam980_cpas100_err_logger_offsets))) as *mut cam_camnoc_err_logger_info);
__init.errata_wa_list = (((&raw mut (cam980_cpas100_errata_wa_list))) as *mut cam_cpas_hw_errata_wa_list);
__init.test_irq_info.sbm_enable_mask = (((1024 as i32)) as u32);
__init.test_irq_info.sbm_clear_mask = (((1 as i32)) as u32);
__init.addr_trans_info = (((&raw mut (cam980_cpas100_addr_trans_info))) as *mut cam_camnoc_addr_trans_info);
__init } };
    pub static mut cam_cpas_v980_100_camnoc_specific_nrt: [cam_camnoc_specific; 12] = unsafe { { let mut __init: [cam_camnoc_specific; 12] = core::mem::zeroed();
__init[0].port_name = ((b"NRT0-IPE_WR_1\0".as_ptr()) as *const u8);
__init[0].enable = ((1 as i32)) != 0;
__init[0].priority_lut_low.enable = ((0 as i32)) != 0;
__init[0].priority_lut_low.access_type = (((2 as i32)) as u32);
__init[0].priority_lut_low.masked_value = ((0 as i32)) != 0;
__init[0].priority_lut_low.offset = (((22064 as i32)) as u32);
__init[0].priority_lut_low.value = (0 as u32);
__init[0].priority_lut_high.enable = ((0 as i32)) != 0;
__init[0].priority_lut_high.access_type = (((2 as i32)) as u32);
__init[0].priority_lut_high.masked_value = ((0 as i32)) != 0;
__init[0].priority_lut_high.offset = (((22068 as i32)) as u32);
__init[0].priority_lut_high.value = (0 as u32);
__init[0].urgency.enable = ((1 as i32)) != 0;
__init[0].urgency.access_type = (((2 as i32)) as u32);
__init[0].urgency.masked_value = ((0 as i32)) != 0;
__init[0].urgency.offset = (((22072 as i32)) as u32);
__init[0].urgency.value = (((48 as i32)) as u32);
__init[0].danger_lut.enable = ((0 as i32)) != 0;
__init[0].danger_lut.access_type = (((2 as i32)) as u32);
__init[0].danger_lut.masked_value = ((0 as i32)) != 0;
__init[0].danger_lut.offset = (((22080 as i32)) as u32);
__init[0].danger_lut.value = (0 as u32);
__init[0].safe_lut.enable = ((0 as i32)) != 0;
__init[0].safe_lut.access_type = (((2 as i32)) as u32);
__init[0].safe_lut.masked_value = ((0 as i32)) != 0;
__init[0].safe_lut.offset = (((22088 as i32)) as u32);
__init[0].safe_lut.value = (((65535 as i32)) as u32);
__init[0].ubwc_ctl.enable = ((0 as i32)) != 0;
__init[0].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[0].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[0].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[0].dynattr_mainctl.offset = (((28680 as i32)) as u32);
__init[0].dynattr_mainctl.value = (0 as u32);
__init[0].qosgen_mainctl.enable = ((0 as i32)) != 0;
__init[0].qosgen_mainctl.access_type = (((2 as i32)) as u32);
__init[0].qosgen_mainctl.masked_value = ((0 as i32)) != 0;
__init[0].qosgen_mainctl.offset = (((18440 as i32)) as u32);
__init[0].qosgen_mainctl.value = (0 as u32);
__init[0].qosgen_shaping_low.enable = ((0 as i32)) != 0;
__init[0].qosgen_shaping_low.access_type = (((2 as i32)) as u32);
__init[0].qosgen_shaping_low.masked_value = ((0 as i32)) != 0;
__init[0].qosgen_shaping_low.offset = (((18464 as i32)) as u32);
__init[0].qosgen_shaping_low.value = (0 as u32);
__init[0].qosgen_shaping_high.enable = ((0 as i32)) != 0;
__init[0].qosgen_shaping_high.access_type = (((2 as i32)) as u32);
__init[0].qosgen_shaping_high.masked_value = ((0 as i32)) != 0;
__init[0].qosgen_shaping_high.offset = (((18468 as i32)) as u32);
__init[0].qosgen_shaping_high.value = (0 as u32);
__init[1].port_name = ((b"NRT1-IPE_WR_0\0".as_ptr()) as *const u8);
__init[1].enable = ((1 as i32)) != 0;
__init[1].priority_lut_low.enable = ((0 as i32)) != 0;
__init[1].priority_lut_low.access_type = (((2 as i32)) as u32);
__init[1].priority_lut_low.masked_value = ((0 as i32)) != 0;
__init[1].priority_lut_low.offset = (((22576 as i32)) as u32);
__init[1].priority_lut_low.value = (0 as u32);
__init[1].priority_lut_high.enable = ((0 as i32)) != 0;
__init[1].priority_lut_high.access_type = (((2 as i32)) as u32);
__init[1].priority_lut_high.masked_value = ((0 as i32)) != 0;
__init[1].priority_lut_high.offset = (((22580 as i32)) as u32);
__init[1].priority_lut_high.value = (0 as u32);
__init[1].urgency.enable = ((1 as i32)) != 0;
__init[1].urgency.access_type = (((2 as i32)) as u32);
__init[1].urgency.masked_value = ((0 as i32)) != 0;
__init[1].urgency.offset = (((22584 as i32)) as u32);
__init[1].urgency.value = (((48 as i32)) as u32);
__init[1].danger_lut.enable = ((0 as i32)) != 0;
__init[1].danger_lut.access_type = (((2 as i32)) as u32);
__init[1].danger_lut.masked_value = ((0 as i32)) != 0;
__init[1].danger_lut.offset = (((22592 as i32)) as u32);
__init[1].danger_lut.value = (0 as u32);
__init[1].safe_lut.enable = ((0 as i32)) != 0;
__init[1].safe_lut.access_type = (((2 as i32)) as u32);
__init[1].safe_lut.masked_value = ((0 as i32)) != 0;
__init[1].safe_lut.offset = (((22600 as i32)) as u32);
__init[1].safe_lut.value = (((65535 as i32)) as u32);
__init[1].ubwc_ctl.enable = ((0 as i32)) != 0;
__init[1].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[1].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[1].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[1].dynattr_mainctl.offset = (((28808 as i32)) as u32);
__init[1].dynattr_mainctl.value = (0 as u32);
__init[1].qosgen_mainctl.enable = ((0 as i32)) != 0;
__init[1].qosgen_mainctl.access_type = (((2 as i32)) as u32);
__init[1].qosgen_mainctl.masked_value = ((0 as i32)) != 0;
__init[1].qosgen_mainctl.offset = (((18568 as i32)) as u32);
__init[1].qosgen_mainctl.value = (0 as u32);
__init[1].qosgen_shaping_low.enable = ((0 as i32)) != 0;
__init[1].qosgen_shaping_low.access_type = (((2 as i32)) as u32);
__init[1].qosgen_shaping_low.masked_value = ((0 as i32)) != 0;
__init[1].qosgen_shaping_low.offset = (((18592 as i32)) as u32);
__init[1].qosgen_shaping_low.value = (0 as u32);
__init[1].qosgen_shaping_high.enable = ((0 as i32)) != 0;
__init[1].qosgen_shaping_high.access_type = (((2 as i32)) as u32);
__init[1].qosgen_shaping_high.masked_value = ((0 as i32)) != 0;
__init[1].qosgen_shaping_high.offset = (((18596 as i32)) as u32);
__init[1].qosgen_shaping_high.value = (0 as u32);
__init[1].maxwr_low.enable = ((0 as i32)) != 0;
__init[1].maxwr_low.access_type = (0 as u32);
__init[1].maxwr_low.masked_value = ((0 as i32)) != 0;
__init[1].maxwr_low.offset = (((22560 as i32)) as u32);
__init[1].maxwr_low.value = (0 as u32);
__init[2].port_name = ((b"NRT2-OFE_WR_1-CRE_WR\0".as_ptr()) as *const u8);
__init[2].enable = ((1 as i32)) != 0;
__init[2].priority_lut_low.enable = ((0 as i32)) != 0;
__init[2].priority_lut_low.access_type = (((2 as i32)) as u32);
__init[2].priority_lut_low.masked_value = ((0 as i32)) != 0;
__init[2].priority_lut_low.offset = (((24624 as i32)) as u32);
__init[2].priority_lut_low.value = (0 as u32);
__init[2].priority_lut_high.enable = ((0 as i32)) != 0;
__init[2].priority_lut_high.access_type = (((2 as i32)) as u32);
__init[2].priority_lut_high.masked_value = ((0 as i32)) != 0;
__init[2].priority_lut_high.offset = (((24628 as i32)) as u32);
__init[2].priority_lut_high.value = (0 as u32);
__init[2].urgency.enable = ((1 as i32)) != 0;
__init[2].urgency.access_type = (((2 as i32)) as u32);
__init[2].urgency.masked_value = ((0 as i32)) != 0;
__init[2].urgency.offset = (((24632 as i32)) as u32);
__init[2].urgency.value = (((48 as i32)) as u32);
__init[2].danger_lut.enable = ((0 as i32)) != 0;
__init[2].danger_lut.access_type = (((2 as i32)) as u32);
__init[2].danger_lut.masked_value = ((0 as i32)) != 0;
__init[2].danger_lut.offset = (((24640 as i32)) as u32);
__init[2].danger_lut.value = (0 as u32);
__init[2].safe_lut.enable = ((0 as i32)) != 0;
__init[2].safe_lut.access_type = (((2 as i32)) as u32);
__init[2].safe_lut.masked_value = ((0 as i32)) != 0;
__init[2].safe_lut.offset = (((24648 as i32)) as u32);
__init[2].safe_lut.value = (((65535 as i32)) as u32);
__init[2].ubwc_ctl.enable = ((0 as i32)) != 0;
__init[2].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[2].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[2].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[2].dynattr_mainctl.offset = (((28936 as i32)) as u32);
__init[2].dynattr_mainctl.value = (0 as u32);
__init[2].qosgen_mainctl.enable = ((0 as i32)) != 0;
__init[2].qosgen_mainctl.access_type = (((2 as i32)) as u32);
__init[2].qosgen_mainctl.masked_value = ((0 as i32)) != 0;
__init[2].qosgen_mainctl.offset = (((18696 as i32)) as u32);
__init[2].qosgen_mainctl.value = (0 as u32);
__init[2].qosgen_shaping_low.enable = ((0 as i32)) != 0;
__init[2].qosgen_shaping_low.access_type = (((2 as i32)) as u32);
__init[2].qosgen_shaping_low.masked_value = ((0 as i32)) != 0;
__init[2].qosgen_shaping_low.offset = (((18720 as i32)) as u32);
__init[2].qosgen_shaping_low.value = (0 as u32);
__init[2].qosgen_shaping_high.enable = ((0 as i32)) != 0;
__init[2].qosgen_shaping_high.access_type = (((2 as i32)) as u32);
__init[2].qosgen_shaping_high.masked_value = ((0 as i32)) != 0;
__init[2].qosgen_shaping_high.offset = (((18724 as i32)) as u32);
__init[2].qosgen_shaping_high.value = (0 as u32);
__init[2].maxwr_low.enable = ((0 as i32)) != 0;
__init[2].maxwr_low.access_type = (0 as u32);
__init[2].maxwr_low.masked_value = ((0 as i32)) != 0;
__init[2].maxwr_low.offset = (((24608 as i32)) as u32);
__init[2].maxwr_low.value = (0 as u32);
__init[3].port_name = ((b"NRT3-OFE_WR_0\0".as_ptr()) as *const u8);
__init[3].enable = ((1 as i32)) != 0;
__init[3].priority_lut_low.enable = ((0 as i32)) != 0;
__init[3].priority_lut_low.access_type = (((2 as i32)) as u32);
__init[3].priority_lut_low.masked_value = ((0 as i32)) != 0;
__init[3].priority_lut_low.offset = (((25136 as i32)) as u32);
__init[3].priority_lut_low.value = (0 as u32);
__init[3].priority_lut_high.enable = ((0 as i32)) != 0;
__init[3].priority_lut_high.access_type = (((2 as i32)) as u32);
__init[3].priority_lut_high.masked_value = ((0 as i32)) != 0;
__init[3].priority_lut_high.offset = (((25140 as i32)) as u32);
__init[3].priority_lut_high.value = (0 as u32);
__init[3].urgency.enable = ((1 as i32)) != 0;
__init[3].urgency.access_type = (((2 as i32)) as u32);
__init[3].urgency.masked_value = ((0 as i32)) != 0;
__init[3].urgency.offset = (((25144 as i32)) as u32);
__init[3].urgency.value = (((48 as i32)) as u32);
__init[3].danger_lut.enable = ((0 as i32)) != 0;
__init[3].danger_lut.access_type = (((2 as i32)) as u32);
__init[3].danger_lut.masked_value = ((0 as i32)) != 0;
__init[3].danger_lut.offset = (((25152 as i32)) as u32);
__init[3].danger_lut.value = (0 as u32);
__init[3].safe_lut.enable = ((0 as i32)) != 0;
__init[3].safe_lut.access_type = (((2 as i32)) as u32);
__init[3].safe_lut.masked_value = ((0 as i32)) != 0;
__init[3].safe_lut.offset = (((25160 as i32)) as u32);
__init[3].safe_lut.value = (((65535 as i32)) as u32);
__init[3].ubwc_ctl.enable = ((0 as i32)) != 0;
__init[3].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[3].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[3].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[3].dynattr_mainctl.offset = (((29064 as i32)) as u32);
__init[3].dynattr_mainctl.value = (0 as u32);
__init[3].qosgen_mainctl.enable = ((0 as i32)) != 0;
__init[3].qosgen_mainctl.access_type = (((2 as i32)) as u32);
__init[3].qosgen_mainctl.masked_value = ((0 as i32)) != 0;
__init[3].qosgen_mainctl.offset = (((18824 as i32)) as u32);
__init[3].qosgen_mainctl.value = (0 as u32);
__init[3].qosgen_shaping_low.enable = ((0 as i32)) != 0;
__init[3].qosgen_shaping_low.access_type = (((2 as i32)) as u32);
__init[3].qosgen_shaping_low.masked_value = ((0 as i32)) != 0;
__init[3].qosgen_shaping_low.offset = (((18848 as i32)) as u32);
__init[3].qosgen_shaping_low.value = (0 as u32);
__init[3].qosgen_shaping_high.enable = ((0 as i32)) != 0;
__init[3].qosgen_shaping_high.access_type = (((2 as i32)) as u32);
__init[3].qosgen_shaping_high.masked_value = ((0 as i32)) != 0;
__init[3].qosgen_shaping_high.offset = (((18852 as i32)) as u32);
__init[3].qosgen_shaping_high.value = (0 as u32);
__init[4].port_name = ((b"NRT4-OFE_RD\0".as_ptr()) as *const u8);
__init[4].enable = ((1 as i32)) != 0;
__init[4].priority_lut_low.enable = ((0 as i32)) != 0;
__init[4].priority_lut_low.access_type = (((2 as i32)) as u32);
__init[4].priority_lut_low.masked_value = ((0 as i32)) != 0;
__init[4].priority_lut_low.offset = (((25648 as i32)) as u32);
__init[4].priority_lut_low.value = (0 as u32);
__init[4].priority_lut_high.enable = ((0 as i32)) != 0;
__init[4].priority_lut_high.access_type = (((2 as i32)) as u32);
__init[4].priority_lut_high.masked_value = ((0 as i32)) != 0;
__init[4].priority_lut_high.offset = (((25652 as i32)) as u32);
__init[4].priority_lut_high.value = (0 as u32);
__init[4].urgency.enable = ((1 as i32)) != 0;
__init[4].urgency.access_type = (((2 as i32)) as u32);
__init[4].urgency.masked_value = ((0 as i32)) != 0;
__init[4].urgency.offset = (((25656 as i32)) as u32);
__init[4].urgency.value = (((3 as i32)) as u32);
__init[4].danger_lut.enable = ((0 as i32)) != 0;
__init[4].danger_lut.access_type = (((2 as i32)) as u32);
__init[4].danger_lut.masked_value = ((0 as i32)) != 0;
__init[4].danger_lut.offset = (((25664 as i32)) as u32);
__init[4].danger_lut.value = (0 as u32);
__init[4].safe_lut.enable = ((0 as i32)) != 0;
__init[4].safe_lut.access_type = (((2 as i32)) as u32);
__init[4].safe_lut.masked_value = ((0 as i32)) != 0;
__init[4].safe_lut.offset = (((25672 as i32)) as u32);
__init[4].safe_lut.value = (((65535 as i32)) as u32);
__init[4].ubwc_ctl.enable = ((0 as i32)) != 0;
__init[4].ubwc_ctl.access_type = (((2 as i32)) as u32);
__init[4].ubwc_ctl.masked_value = ((0 as i32)) != 0;
__init[4].ubwc_ctl.offset = (((25864 as i32)) as u32);
__init[4].ubwc_ctl.value = (((1 as i32)) as u32);
__init[4].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[4].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[4].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[4].dynattr_mainctl.offset = (((29192 as i32)) as u32);
__init[4].dynattr_mainctl.value = (0 as u32);
__init[4].qosgen_mainctl.enable = ((0 as i32)) != 0;
__init[4].qosgen_mainctl.access_type = (((2 as i32)) as u32);
__init[4].qosgen_mainctl.masked_value = ((0 as i32)) != 0;
__init[4].qosgen_mainctl.offset = (((18952 as i32)) as u32);
__init[4].qosgen_mainctl.value = (0 as u32);
__init[4].qosgen_shaping_low.enable = ((0 as i32)) != 0;
__init[4].qosgen_shaping_low.access_type = (((2 as i32)) as u32);
__init[4].qosgen_shaping_low.masked_value = ((0 as i32)) != 0;
__init[4].qosgen_shaping_low.offset = (((18976 as i32)) as u32);
__init[4].qosgen_shaping_low.value = (0 as u32);
__init[4].qosgen_shaping_high.enable = ((0 as i32)) != 0;
__init[4].qosgen_shaping_high.access_type = (((2 as i32)) as u32);
__init[4].qosgen_shaping_high.masked_value = ((0 as i32)) != 0;
__init[4].qosgen_shaping_high.offset = (((18980 as i32)) as u32);
__init[4].qosgen_shaping_high.value = (0 as u32);
__init[4].maxrd_low.enable = ((0 as i32)) != 0;
__init[4].maxrd_low.access_type = (0 as u32);
__init[4].maxrd_low.masked_value = ((0 as i32)) != 0;
__init[4].maxrd_low.offset = (((25616 as i32)) as u32);
__init[4].maxrd_low.value = (0 as u32);
__init[5].port_name = ((b"NRT5-CRE_RD\0".as_ptr()) as *const u8);
__init[5].enable = ((1 as i32)) != 0;
__init[5].priority_lut_low.enable = ((0 as i32)) != 0;
__init[5].priority_lut_low.access_type = (((2 as i32)) as u32);
__init[5].priority_lut_low.masked_value = ((0 as i32)) != 0;
__init[5].priority_lut_low.offset = (((26160 as i32)) as u32);
__init[5].priority_lut_low.value = (0 as u32);
__init[5].priority_lut_high.enable = ((0 as i32)) != 0;
__init[5].priority_lut_high.access_type = (((2 as i32)) as u32);
__init[5].priority_lut_high.masked_value = ((0 as i32)) != 0;
__init[5].priority_lut_high.offset = (((26164 as i32)) as u32);
__init[5].priority_lut_high.value = (0 as u32);
__init[5].urgency.enable = ((1 as i32)) != 0;
__init[5].urgency.access_type = (((2 as i32)) as u32);
__init[5].urgency.masked_value = ((0 as i32)) != 0;
__init[5].urgency.offset = (((26168 as i32)) as u32);
__init[5].urgency.value = (((3 as i32)) as u32);
__init[5].danger_lut.enable = ((0 as i32)) != 0;
__init[5].danger_lut.access_type = (((2 as i32)) as u32);
__init[5].danger_lut.masked_value = ((0 as i32)) != 0;
__init[5].danger_lut.offset = (((26176 as i32)) as u32);
__init[5].danger_lut.value = (0 as u32);
__init[5].safe_lut.enable = ((0 as i32)) != 0;
__init[5].safe_lut.access_type = (((2 as i32)) as u32);
__init[5].safe_lut.masked_value = ((0 as i32)) != 0;
__init[5].safe_lut.offset = (((26184 as i32)) as u32);
__init[5].safe_lut.value = (((65535 as i32)) as u32);
__init[5].ubwc_ctl.enable = ((0 as i32)) != 0;
__init[5].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[5].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[5].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[5].dynattr_mainctl.offset = (((29320 as i32)) as u32);
__init[5].dynattr_mainctl.value = (0 as u32);
__init[5].qosgen_mainctl.enable = ((1 as i32)) != 0;
__init[5].qosgen_mainctl.access_type = (((2 as i32)) as u32);
__init[5].qosgen_mainctl.masked_value = ((0 as i32)) != 0;
__init[5].qosgen_mainctl.offset = (((19080 as i32)) as u32);
__init[5].qosgen_mainctl.value = (((2 as i32)) as u32);
__init[5].qosgen_shaping_low.enable = ((1 as i32)) != 0;
__init[5].qosgen_shaping_low.access_type = (((2 as i32)) as u32);
__init[5].qosgen_shaping_low.masked_value = ((0 as i32)) != 0;
__init[5].qosgen_shaping_low.offset = (((19104 as i32)) as u32);
__init[5].qosgen_shaping_low.value = (((336860180 as i32)) as u32);
__init[5].qosgen_shaping_high.enable = ((0 as i32)) != 0;
__init[5].qosgen_shaping_high.access_type = (((2 as i32)) as u32);
__init[5].qosgen_shaping_high.masked_value = ((0 as i32)) != 0;
__init[5].qosgen_shaping_high.offset = (((19108 as i32)) as u32);
__init[5].qosgen_shaping_high.value = (((336860180 as i32)) as u32);
__init[5].maxrd_low.enable = ((0 as i32)) != 0;
__init[5].maxrd_low.access_type = (0 as u32);
__init[5].maxrd_low.masked_value = ((0 as i32)) != 0;
__init[5].maxrd_low.offset = (((26128 as i32)) as u32);
__init[5].maxrd_low.value = (0 as u32);
__init[6].port_name = ((b"NRT6-JPEG0,1,2,3_RD_WR\0".as_ptr()) as *const u8);
__init[6].enable = ((1 as i32)) != 0;
__init[6].priority_lut_low.enable = ((0 as i32)) != 0;
__init[6].priority_lut_low.access_type = (((2 as i32)) as u32);
__init[6].priority_lut_low.masked_value = ((0 as i32)) != 0;
__init[6].priority_lut_low.offset = (((26672 as i32)) as u32);
__init[6].priority_lut_low.value = (0 as u32);
__init[6].priority_lut_high.enable = ((0 as i32)) != 0;
__init[6].priority_lut_high.access_type = (((2 as i32)) as u32);
__init[6].priority_lut_high.masked_value = ((0 as i32)) != 0;
__init[6].priority_lut_high.offset = (((26676 as i32)) as u32);
__init[6].priority_lut_high.value = (0 as u32);
__init[6].urgency.enable = ((1 as i32)) != 0;
__init[6].urgency.access_type = (((2 as i32)) as u32);
__init[6].urgency.masked_value = ((0 as i32)) != 0;
__init[6].urgency.offset = (((26680 as i32)) as u32);
__init[6].urgency.value = (((34 as i32)) as u32);
__init[6].danger_lut.enable = ((0 as i32)) != 0;
__init[6].danger_lut.access_type = (((2 as i32)) as u32);
__init[6].danger_lut.masked_value = ((0 as i32)) != 0;
__init[6].danger_lut.offset = (((26688 as i32)) as u32);
__init[6].danger_lut.value = (0 as u32);
__init[6].safe_lut.enable = ((0 as i32)) != 0;
__init[6].safe_lut.access_type = (((2 as i32)) as u32);
__init[6].safe_lut.masked_value = ((0 as i32)) != 0;
__init[6].safe_lut.offset = (((26696 as i32)) as u32);
__init[6].safe_lut.value = (((65535 as i32)) as u32);
__init[6].ubwc_ctl.enable = ((0 as i32)) != 0;
__init[6].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[6].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[6].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[6].dynattr_mainctl.offset = (((29448 as i32)) as u32);
__init[6].dynattr_mainctl.value = (0 as u32);
__init[6].qosgen_mainctl.enable = ((1 as i32)) != 0;
__init[6].qosgen_mainctl.access_type = (((2 as i32)) as u32);
__init[6].qosgen_mainctl.masked_value = ((0 as i32)) != 0;
__init[6].qosgen_mainctl.offset = (((19208 as i32)) as u32);
__init[6].qosgen_mainctl.value = (((2 as i32)) as u32);
__init[6].qosgen_shaping_low.enable = ((1 as i32)) != 0;
__init[6].qosgen_shaping_low.access_type = (((2 as i32)) as u32);
__init[6].qosgen_shaping_low.masked_value = ((0 as i32)) != 0;
__init[6].qosgen_shaping_low.offset = (((19232 as i32)) as u32);
__init[6].qosgen_shaping_low.value = (((269488144 as i32)) as u32);
__init[6].qosgen_shaping_high.enable = ((1 as i32)) != 0;
__init[6].qosgen_shaping_high.access_type = (((2 as i32)) as u32);
__init[6].qosgen_shaping_high.masked_value = ((0 as i32)) != 0;
__init[6].qosgen_shaping_high.offset = (((19236 as i32)) as u32);
__init[6].qosgen_shaping_high.value = (((269488144 as i32)) as u32);
__init[6].maxwr_low.enable = ((0 as i32)) != 0;
__init[6].maxwr_low.access_type = (0 as u32);
__init[6].maxwr_low.masked_value = ((0 as i32)) != 0;
__init[6].maxwr_low.offset = (((26656 as i32)) as u32);
__init[6].maxwr_low.value = (0 as u32);
__init[6].maxrd_low.enable = ((0 as i32)) != 0;
__init[6].maxrd_low.access_type = (0 as u32);
__init[6].maxrd_low.masked_value = ((0 as i32)) != 0;
__init[6].maxrd_low.offset = (((26640 as i32)) as u32);
__init[6].maxrd_low.value = (0 as u32);
__init[7].port_name = ((b"NRT7-IPE_RD_1\0".as_ptr()) as *const u8);
__init[7].enable = ((1 as i32)) != 0;
__init[7].priority_lut_low.enable = ((0 as i32)) != 0;
__init[7].priority_lut_low.access_type = (((2 as i32)) as u32);
__init[7].priority_lut_low.masked_value = ((0 as i32)) != 0;
__init[7].priority_lut_low.offset = (((27184 as i32)) as u32);
__init[7].priority_lut_low.value = (0 as u32);
__init[7].priority_lut_high.enable = ((0 as i32)) != 0;
__init[7].priority_lut_high.access_type = (((2 as i32)) as u32);
__init[7].priority_lut_high.masked_value = ((0 as i32)) != 0;
__init[7].priority_lut_high.offset = (((27188 as i32)) as u32);
__init[7].priority_lut_high.value = (0 as u32);
__init[7].urgency.enable = ((1 as i32)) != 0;
__init[7].urgency.access_type = (((2 as i32)) as u32);
__init[7].urgency.masked_value = ((0 as i32)) != 0;
__init[7].urgency.offset = (((27192 as i32)) as u32);
__init[7].urgency.value = (((3 as i32)) as u32);
__init[7].danger_lut.enable = ((0 as i32)) != 0;
__init[7].danger_lut.access_type = (((2 as i32)) as u32);
__init[7].danger_lut.masked_value = ((0 as i32)) != 0;
__init[7].danger_lut.offset = (((27200 as i32)) as u32);
__init[7].danger_lut.value = (0 as u32);
__init[7].safe_lut.enable = ((0 as i32)) != 0;
__init[7].safe_lut.access_type = (((2 as i32)) as u32);
__init[7].safe_lut.masked_value = ((0 as i32)) != 0;
__init[7].safe_lut.offset = (((27208 as i32)) as u32);
__init[7].safe_lut.value = (((65535 as i32)) as u32);
__init[7].ubwc_ctl.enable = ((0 as i32)) != 0;
__init[7].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[7].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[7].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[7].dynattr_mainctl.offset = (((29576 as i32)) as u32);
__init[7].dynattr_mainctl.value = (0 as u32);
__init[7].qosgen_mainctl.enable = ((0 as i32)) != 0;
__init[7].qosgen_mainctl.access_type = (((2 as i32)) as u32);
__init[7].qosgen_mainctl.masked_value = ((0 as i32)) != 0;
__init[7].qosgen_mainctl.offset = (((19336 as i32)) as u32);
__init[7].qosgen_mainctl.value = (0 as u32);
__init[7].qosgen_shaping_low.enable = ((0 as i32)) != 0;
__init[7].qosgen_shaping_low.access_type = (((2 as i32)) as u32);
__init[7].qosgen_shaping_low.masked_value = ((0 as i32)) != 0;
__init[7].qosgen_shaping_low.offset = (((19360 as i32)) as u32);
__init[7].qosgen_shaping_low.value = (0 as u32);
__init[7].qosgen_shaping_high.enable = ((0 as i32)) != 0;
__init[7].qosgen_shaping_high.access_type = (((2 as i32)) as u32);
__init[7].qosgen_shaping_high.masked_value = ((0 as i32)) != 0;
__init[7].qosgen_shaping_high.offset = (((19364 as i32)) as u32);
__init[7].qosgen_shaping_high.value = (0 as u32);
__init[7].maxrd_low.enable = ((0 as i32)) != 0;
__init[7].maxrd_low.access_type = (0 as u32);
__init[7].maxrd_low.masked_value = ((0 as i32)) != 0;
__init[7].maxrd_low.offset = (((27152 as i32)) as u32);
__init[7].maxrd_low.value = (0 as u32);
__init[8].port_name = ((b"NRT8-IPE_RD_0\0".as_ptr()) as *const u8);
__init[8].enable = ((1 as i32)) != 0;
__init[8].priority_lut_low.enable = ((0 as i32)) != 0;
__init[8].priority_lut_low.access_type = (((2 as i32)) as u32);
__init[8].priority_lut_low.masked_value = ((0 as i32)) != 0;
__init[8].priority_lut_low.offset = (((27696 as i32)) as u32);
__init[8].priority_lut_low.value = (0 as u32);
__init[8].priority_lut_high.enable = ((0 as i32)) != 0;
__init[8].priority_lut_high.access_type = (((2 as i32)) as u32);
__init[8].priority_lut_high.masked_value = ((0 as i32)) != 0;
__init[8].priority_lut_high.offset = (((27700 as i32)) as u32);
__init[8].priority_lut_high.value = (0 as u32);
__init[8].urgency.enable = ((1 as i32)) != 0;
__init[8].urgency.access_type = (((2 as i32)) as u32);
__init[8].urgency.masked_value = ((0 as i32)) != 0;
__init[8].urgency.offset = (((27704 as i32)) as u32);
__init[8].urgency.value = (((3 as i32)) as u32);
__init[8].danger_lut.enable = ((0 as i32)) != 0;
__init[8].danger_lut.access_type = (((2 as i32)) as u32);
__init[8].danger_lut.masked_value = ((0 as i32)) != 0;
__init[8].danger_lut.offset = (((27712 as i32)) as u32);
__init[8].danger_lut.value = (0 as u32);
__init[8].safe_lut.enable = ((0 as i32)) != 0;
__init[8].safe_lut.access_type = (((2 as i32)) as u32);
__init[8].safe_lut.masked_value = ((0 as i32)) != 0;
__init[8].safe_lut.offset = (((27720 as i32)) as u32);
__init[8].safe_lut.value = (((65535 as i32)) as u32);
__init[8].ubwc_ctl.enable = ((0 as i32)) != 0;
__init[8].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[8].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[8].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[8].dynattr_mainctl.offset = (((29704 as i32)) as u32);
__init[8].dynattr_mainctl.value = (0 as u32);
__init[8].qosgen_mainctl.enable = ((0 as i32)) != 0;
__init[8].qosgen_mainctl.access_type = (((2 as i32)) as u32);
__init[8].qosgen_mainctl.masked_value = ((0 as i32)) != 0;
__init[8].qosgen_mainctl.offset = (((19464 as i32)) as u32);
__init[8].qosgen_mainctl.value = (0 as u32);
__init[8].qosgen_shaping_low.enable = ((0 as i32)) != 0;
__init[8].qosgen_shaping_low.access_type = (((2 as i32)) as u32);
__init[8].qosgen_shaping_low.masked_value = ((0 as i32)) != 0;
__init[8].qosgen_shaping_low.offset = (((19488 as i32)) as u32);
__init[8].qosgen_shaping_low.value = (0 as u32);
__init[8].qosgen_shaping_high.enable = ((0 as i32)) != 0;
__init[8].qosgen_shaping_high.access_type = (((2 as i32)) as u32);
__init[8].qosgen_shaping_high.masked_value = ((0 as i32)) != 0;
__init[8].qosgen_shaping_high.offset = (((19492 as i32)) as u32);
__init[8].qosgen_shaping_high.value = (0 as u32);
__init[8].maxrd_low.enable = ((0 as i32)) != 0;
__init[8].maxrd_low.access_type = (0 as u32);
__init[8].maxrd_low.masked_value = ((0 as i32)) != 0;
__init[8].maxrd_low.offset = (((27664 as i32)) as u32);
__init[8].maxrd_low.value = (0 as u32);
__init[9].port_name = ((b"NRT9-CDM_IPE_OFE\0".as_ptr()) as *const u8);
__init[9].enable = ((1 as i32)) != 0;
__init[9].priority_lut_low.enable = ((0 as i32)) != 0;
__init[9].priority_lut_low.access_type = (((2 as i32)) as u32);
__init[9].priority_lut_low.masked_value = ((0 as i32)) != 0;
__init[9].priority_lut_low.offset = (((28208 as i32)) as u32);
__init[9].priority_lut_low.value = (0 as u32);
__init[9].priority_lut_high.enable = ((0 as i32)) != 0;
__init[9].priority_lut_high.access_type = (((2 as i32)) as u32);
__init[9].priority_lut_high.masked_value = ((0 as i32)) != 0;
__init[9].priority_lut_high.offset = (((28212 as i32)) as u32);
__init[9].priority_lut_high.value = (0 as u32);
__init[9].urgency.enable = ((1 as i32)) != 0;
__init[9].urgency.access_type = (((2 as i32)) as u32);
__init[9].urgency.masked_value = ((0 as i32)) != 0;
__init[9].urgency.offset = (((28216 as i32)) as u32);
__init[9].urgency.value = (((3 as i32)) as u32);
__init[9].danger_lut.enable = ((0 as i32)) != 0;
__init[9].danger_lut.access_type = (((2 as i32)) as u32);
__init[9].danger_lut.masked_value = ((0 as i32)) != 0;
__init[9].danger_lut.offset = (((28224 as i32)) as u32);
__init[9].danger_lut.value = (0 as u32);
__init[9].safe_lut.enable = ((0 as i32)) != 0;
__init[9].safe_lut.access_type = (((2 as i32)) as u32);
__init[9].safe_lut.masked_value = ((0 as i32)) != 0;
__init[9].safe_lut.offset = (((28232 as i32)) as u32);
__init[9].safe_lut.value = (((65535 as i32)) as u32);
__init[9].ubwc_ctl.enable = ((0 as i32)) != 0;
__init[9].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[9].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[9].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[9].dynattr_mainctl.offset = (((29832 as i32)) as u32);
__init[9].dynattr_mainctl.value = (0 as u32);
__init[9].qosgen_mainctl.enable = ((0 as i32)) != 0;
__init[9].qosgen_mainctl.access_type = (((2 as i32)) as u32);
__init[9].qosgen_mainctl.masked_value = ((0 as i32)) != 0;
__init[9].qosgen_mainctl.offset = (((19592 as i32)) as u32);
__init[9].qosgen_mainctl.value = (0 as u32);
__init[9].qosgen_shaping_low.enable = ((0 as i32)) != 0;
__init[9].qosgen_shaping_low.access_type = (((2 as i32)) as u32);
__init[9].qosgen_shaping_low.masked_value = ((0 as i32)) != 0;
__init[9].qosgen_shaping_low.offset = (((19616 as i32)) as u32);
__init[9].qosgen_shaping_low.value = (0 as u32);
__init[9].qosgen_shaping_high.enable = ((0 as i32)) != 0;
__init[9].qosgen_shaping_high.access_type = (((2 as i32)) as u32);
__init[9].qosgen_shaping_high.masked_value = ((0 as i32)) != 0;
__init[9].qosgen_shaping_high.offset = (((19620 as i32)) as u32);
__init[9].qosgen_shaping_high.value = (0 as u32);
__init[9].maxrd_low.enable = ((0 as i32)) != 0;
__init[9].maxrd_low.access_type = (0 as u32);
__init[9].maxrd_low.masked_value = ((0 as i32)) != 0;
__init[9].maxrd_low.offset = (((28176 as i32)) as u32);
__init[9].maxrd_low.value = (0 as u32);
__init[10].port_name = ((b"ICP_0_RD_WR\0".as_ptr()) as *const u8);
__init[10].enable = ((0 as i32)) != 0;
__init[10].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[10].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[10].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[10].dynattr_mainctl.offset = (((29960 as i32)) as u32);
__init[10].dynattr_mainctl.value = (0 as u32);
__init[10].qosgen_mainctl.enable = ((0 as i32)) != 0;
__init[10].qosgen_mainctl.access_type = (((2 as i32)) as u32);
__init[10].qosgen_mainctl.masked_value = ((0 as i32)) != 0;
__init[10].qosgen_mainctl.offset = (((19720 as i32)) as u32);
__init[10].qosgen_mainctl.value = (0 as u32);
__init[10].qosgen_shaping_low.enable = ((0 as i32)) != 0;
__init[10].qosgen_shaping_low.access_type = (((2 as i32)) as u32);
__init[10].qosgen_shaping_low.masked_value = ((0 as i32)) != 0;
__init[10].qosgen_shaping_low.offset = (((19744 as i32)) as u32);
__init[10].qosgen_shaping_low.value = (0 as u32);
__init[10].qosgen_shaping_high.enable = ((0 as i32)) != 0;
__init[10].qosgen_shaping_high.access_type = (((2 as i32)) as u32);
__init[10].qosgen_shaping_high.masked_value = ((0 as i32)) != 0;
__init[10].qosgen_shaping_high.offset = (((19748 as i32)) as u32);
__init[10].qosgen_shaping_high.value = (0 as u32);
__init[11].port_name = ((b"ICP_1_RD_WR\0".as_ptr()) as *const u8);
__init[11].enable = ((0 as i32)) != 0;
__init[11].dynattr_mainctl.enable = ((0 as i32)) != 0;
__init[11].dynattr_mainctl.access_type = (((2 as i32)) as u32);
__init[11].dynattr_mainctl.masked_value = ((0 as i32)) != 0;
__init[11].dynattr_mainctl.offset = (((30088 as i32)) as u32);
__init[11].dynattr_mainctl.value = (0 as u32);
__init[11].qosgen_mainctl.enable = ((0 as i32)) != 0;
__init[11].qosgen_mainctl.access_type = (((2 as i32)) as u32);
__init[11].qosgen_mainctl.masked_value = ((0 as i32)) != 0;
__init[11].qosgen_mainctl.offset = (((19848 as i32)) as u32);
__init[11].qosgen_mainctl.value = (0 as u32);
__init[11].qosgen_shaping_low.enable = ((0 as i32)) != 0;
__init[11].qosgen_shaping_low.access_type = (((2 as i32)) as u32);
__init[11].qosgen_shaping_low.masked_value = ((0 as i32)) != 0;
__init[11].qosgen_shaping_low.offset = (((19872 as i32)) as u32);
__init[11].qosgen_shaping_low.value = (0 as u32);
__init[11].qosgen_shaping_high.enable = ((0 as i32)) != 0;
__init[11].qosgen_shaping_high.access_type = (((2 as i32)) as u32);
__init[11].qosgen_shaping_high.masked_value = ((0 as i32)) != 0;
__init[11].qosgen_shaping_high.offset = (((19876 as i32)) as u32);
__init[11].qosgen_shaping_high.value = (0 as u32);
__init } };
    pub static mut cam_cpas_v980_100_irq_sbm_nrt: cam_camnoc_irq_sbm = unsafe { { let mut __init: cam_camnoc_irq_sbm = core::mem::zeroed();
__init.sbm_enable.access_type = (((2 as i32)) as u32);
__init.sbm_enable.enable = ((1 as i32)) != 0;
__init.sbm_enable.offset = (((576 as i32)) as u32);
__init.sbm_enable.value = (((63 as i32)) as u32);
__init.sbm_status.access_type = (0 as u32);
__init.sbm_status.enable = ((1 as i32)) != 0;
__init.sbm_status.offset = (((584 as i32)) as u32);
__init.sbm_clear.access_type = (((1 as i32)) as u32);
__init.sbm_clear.enable = ((1 as i32)) != 0;
__init.sbm_clear.offset = (((640 as i32)) as u32);
__init.sbm_clear.value = (((7 as i32)) as u32);
__init } };
    pub static mut cam_cpas_v980_100_irq_err_nrt: [cam_camnoc_irq_err; 10] = unsafe { { let mut __init: [cam_camnoc_irq_err; 10] = core::mem::zeroed();
__init[0].irq_type = (0 as u32);
__init[0].enable = ((1 as i32)) != 0;
__init[0].sbm_port = (((1 as i32)) as u32);
__init[0].err_enable.access_type = (((2 as i32)) as u32);
__init[0].err_enable.enable = ((1 as i32)) != 0;
__init[0].err_enable.offset = (((8 as i32)) as u32);
__init[0].err_enable.value = (((1 as i32)) as u32);
__init[0].err_status.access_type = (0 as u32);
__init[0].err_status.enable = ((1 as i32)) != 0;
__init[0].err_status.offset = (((16 as i32)) as u32);
__init[0].err_clear.access_type = (((1 as i32)) as u32);
__init[0].err_clear.enable = ((1 as i32)) != 0;
__init[0].err_clear.offset = (((24 as i32)) as u32);
__init[0].err_clear.value = (((1 as i32)) as u32);
__init[1].irq_type = (((15 as i32)) as u32);
__init[1].enable = ((1 as i32)) != 0;
__init[1].sbm_port = (((4 as i32)) as u32);
__init[1].err_enable.access_type = (((2 as i32)) as u32);
__init[1].err_enable.enable = ((1 as i32)) != 0;
__init[1].err_enable.offset = (((25504 as i32)) as u32);
__init[1].err_enable.value = (((15 as i32)) as u32);
__init[1].err_status.access_type = (0 as u32);
__init[1].err_status.enable = ((1 as i32)) != 0;
__init[1].err_status.offset = (((25488 as i32)) as u32);
__init[1].err_clear.access_type = (((1 as i32)) as u32);
__init[1].err_clear.enable = ((1 as i32)) != 0;
__init[1].err_clear.offset = (((25496 as i32)) as u32);
__init[1].err_clear.value = (((1 as i32)) as u32);
__init[2].irq_type = (((16 as i32)) as u32);
__init[2].enable = ((1 as i32)) != 0;
__init[2].sbm_port = (((8 as i32)) as u32);
__init[2].err_enable.access_type = (((2 as i32)) as u32);
__init[2].err_enable.enable = ((1 as i32)) != 0;
__init[2].err_enable.offset = (((25888 as i32)) as u32);
__init[2].err_enable.value = (((255 as i32)) as u32);
__init[2].err_status.access_type = (0 as u32);
__init[2].err_status.enable = ((1 as i32)) != 0;
__init[2].err_status.offset = (((25872 as i32)) as u32);
__init[2].err_clear.access_type = (((1 as i32)) as u32);
__init[2].err_clear.enable = ((1 as i32)) != 0;
__init[2].err_clear.offset = (((25880 as i32)) as u32);
__init[2].err_clear.value = (((1 as i32)) as u32);
__init[3].irq_type = (((8 as i32)) as u32);
__init[3].enable = ((1 as i32)) != 0;
__init[3].sbm_port = (((2 as i32)) as u32);
__init[3].err_enable.access_type = (((2 as i32)) as u32);
__init[3].err_enable.enable = ((1 as i32)) != 0;
__init[3].err_enable.offset = (((22944 as i32)) as u32);
__init[3].err_enable.value = (((15 as i32)) as u32);
__init[3].err_status.access_type = (0 as u32);
__init[3].err_status.enable = ((1 as i32)) != 0;
__init[3].err_status.offset = (((22928 as i32)) as u32);
__init[3].err_clear.access_type = (((1 as i32)) as u32);
__init[3].err_clear.enable = ((1 as i32)) != 0;
__init[3].err_clear.offset = (((22936 as i32)) as u32);
__init[3].err_clear.value = (((1 as i32)) as u32);
__init[4].irq_type = (((11 as i32)) as u32);
__init[4].enable = ((1 as i32)) != 0;
__init[4].sbm_port = (((32 as i32)) as u32);
__init[4].err_enable.access_type = (((2 as i32)) as u32);
__init[4].err_enable.enable = ((1 as i32)) != 0;
__init[4].err_enable.offset = (((27936 as i32)) as u32);
__init[4].err_enable.value = (((255 as i32)) as u32);
__init[4].err_status.access_type = (0 as u32);
__init[4].err_status.enable = ((1 as i32)) != 0;
__init[4].err_status.offset = (((27920 as i32)) as u32);
__init[4].err_clear.access_type = (((1 as i32)) as u32);
__init[4].err_clear.enable = ((1 as i32)) != 0;
__init[4].err_clear.offset = (((27928 as i32)) as u32);
__init[4].err_clear.value = (((1 as i32)) as u32);
__init[5].irq_type = (((12 as i32)) as u32);
__init[5].enable = ((1 as i32)) != 0;
__init[5].sbm_port = (((16 as i32)) as u32);
__init[5].err_enable.access_type = (((2 as i32)) as u32);
__init[5].err_enable.enable = ((1 as i32)) != 0;
__init[5].err_enable.offset = (((27424 as i32)) as u32);
__init[5].err_enable.value = (((255 as i32)) as u32);
__init[5].err_status.access_type = (0 as u32);
__init[5].err_status.enable = ((1 as i32)) != 0;
__init[5].err_status.offset = (((27408 as i32)) as u32);
__init[5].err_clear.access_type = (((1 as i32)) as u32);
__init[5].err_clear.enable = ((1 as i32)) != 0;
__init[5].err_clear.offset = (((27416 as i32)) as u32);
__init[5].err_clear.value = (((255 as i32)) as u32);
__init[6].irq_type = (((19 as i32)) as u32);
__init[6].enable = ((0 as i32)) != 0;
__init[6].sbm_port = (((64 as i32)) as u32);
__init[6].err_enable.access_type = (((2 as i32)) as u32);
__init[6].err_enable.enable = ((1 as i32)) != 0;
__init[6].err_enable.offset = (((648 as i32)) as u32);
__init[6].err_enable.value = (((14 as i32)) as u32);
__init[6].err_status.access_type = (0 as u32);
__init[6].err_status.enable = ((1 as i32)) != 0;
__init[6].err_status.offset = (((656 as i32)) as u32);
__init[6].err_clear.enable = ((0 as i32)) != 0;
__init[7].irq_type = (((20 as i32)) as u32);
__init[7].enable = ((0 as i32)) != 0;
__init[8].irq_type = (((21 as i32)) as u32);
__init[8].enable = ((0 as i32)) != 0;
__init[9].irq_type = (((22 as i32)) as u32);
__init[9].enable = ((0 as i32)) != 0;
__init[9].sbm_port = (((1024 as i32)) as u32);
__init[9].err_enable.access_type = (((2 as i32)) as u32);
__init[9].err_enable.enable = ((1 as i32)) != 0;
__init[9].err_enable.offset = (((648 as i32)) as u32);
__init[9].err_enable.value = (((2 as i32)) as u32);
__init[9].err_status.access_type = (0 as u32);
__init[9].err_status.enable = ((1 as i32)) != 0;
__init[9].err_status.offset = (((656 as i32)) as u32);
__init[9].err_clear.enable = ((0 as i32)) != 0;
__init } };
    pub static mut cam980_cpas100_addr_trans_info: cam_camnoc_addr_trans_info = unsafe { { let mut __init: cam_camnoc_addr_trans_info = core::mem::zeroed();
__init.num_supported_clients = (((1 as u64)) as u8);
__init.addr_trans_client_info = (((((((&raw mut (cam980_cpas100_addr_trans_client_info))) as *mut cam_camnoc_addr_trans_client_info)).wrapping_offset(((0 as i32)) as isize))) as *mut cam_camnoc_addr_trans_client_info);
__init } };
    pub static mut cam980_cpas100_addr_trans_client_info: [cam_camnoc_addr_trans_client_info; 1] = unsafe { { let mut __init: [cam_camnoc_addr_trans_client_info; 1] = core::mem::zeroed();
__init[0].client_name = ((b"icp1\0".as_ptr()) as *const u8);
__init[0].reg_enable = (((21768 as i32)) as u32);
__init[0].reg_offset0 = (((21784 as i32)) as u32);
__init[0].reg_base1 = (((21792 as i32)) as u32);
__init[0].reg_offset1 = (((21800 as i32)) as u32);
__init[0].reg_base2 = (((21808 as i32)) as u32);
__init[0].reg_offset2 = (((21816 as i32)) as u32);
__init[0].reg_base3 = (((21824 as i32)) as u32);
__init[0].reg_offset3 = (((21832 as i32)) as u32);
__init } };
    pub static mut cam980_cpas100_cpas_info: cam_cpas_info = unsafe { { let mut __init: cam_cpas_info = core::mem::zeroed();
__init.hw_caps_info.num_caps_registers = (((2 as i32)) as u32);
__init.hw_caps_info.hw_caps_offsets[0] = (((8 as i32)) as u32);
__init.hw_caps_info.hw_caps_offsets[1] = (((220 as i32)) as u32);
__init.qchannel_info[0] = (((&raw mut (cam980_cpas100_qchannel_info_rt))) as *mut cam_cpas_camnoc_qchannel);
__init.qchannel_info[1] = (((&raw mut (cam980_cpas100_qchannel_info_nrt))) as *mut cam_cpas_camnoc_qchannel);
__init.num_qchannel = (((2 as i32)) as u8);
__init.hw_caps_secure_info = (((&raw mut (cam980_cpas100_secure_info))) as *mut cam_cpas_secure_info);
__init.subpart_info = (((&raw mut (cam980_cpas_camera_subpart_info))) as *mut cam_cpas_subpart_info);
__init } };
    pub static mut cam980_cpas100_qchannel_info_rt: cam_cpas_camnoc_qchannel = unsafe { { let mut __init: cam_cpas_camnoc_qchannel = core::mem::zeroed();
__init.qchannel_ctrl = (((236 as i32)) as u32);
__init.qchannel_status = (((240 as i32)) as u32);
__init } };
    pub static mut cam980_cpas100_qchannel_info_nrt: cam_cpas_camnoc_qchannel = unsafe { { let mut __init: cam_cpas_camnoc_qchannel = core::mem::zeroed();
__init.qchannel_ctrl = (((244 as i32)) as u32);
__init.qchannel_status = (((248 as i32)) as u32);
__init } };
    pub static mut cam980_cpas100_secure_info: cam_cpas_secure_info = unsafe { { let mut __init: cam_cpas_secure_info = core::mem::zeroed();
__init.secure_access_ctrl_offset = (((28 as i32)) as u32);
__init.secure_access_ctrl_value = (4294967295 as u32);
__init } };
    pub static mut cam980_cpas_camera_subpart_info: cam_cpas_subpart_info = unsafe { { let mut __init: cam_cpas_subpart_info = core::mem::zeroed();
__init.num_bits = (((3 as i32)) as u32);
__init.hw_bitmap_mask[0][0] = (((4 as i32)) as u32);
__init.hw_bitmap_mask[0][1] = (((1 as u64)) as u32);
__init.hw_bitmap_mask[1][0] = (((4 as i32)) as u32);
__init.hw_bitmap_mask[1][1] = (((2 as u64)) as u32);
__init.hw_bitmap_mask[2][0] = (((4 as i32)) as u32);
__init.hw_bitmap_mask[2][1] = (((4 as u64)) as u32);
__init } };
    pub static mut cam_v980_cesta_info: cam_cpas_cesta_info = unsafe { { let mut __init: cam_cpas_cesta_info = core::mem::zeroed();
__init.vcd_info = (((((((&raw mut (cam_v980_100_vcd_info))) as *mut cam_cpas_vcd_info)).wrapping_offset(((0 as i32)) as isize))) as *mut cam_cpas_vcd_info);
__init.num_vcds = (((6 as u64)) as i32);
__init.cesta_reg_info = (((&raw mut (cam_cpas_v980_100_cesta_reg_info))) as *mut cam_cpas_cesta_vcd_reg_info);
__init } };
    pub static mut cam_v980_100_vcd_info: [cam_cpas_vcd_info; 6] = unsafe { { let mut __init: [cam_cpas_vcd_info; 6] = core::mem::zeroed();
__init[0].index = (0 as u8);
__init[0].r#type = (((1 as i32)) as u32);
__init[0].clk = ((b"cam_cc_tfe_0_clk_src\0".as_ptr()) as *const u8);
__init[1].index = (((1 as i32)) as u8);
__init[1].r#type = (((1 as i32)) as u32);
__init[1].clk = ((b"cam_cc_tfe_1_clk_src\0".as_ptr()) as *const u8);
__init[2].index = (((2 as i32)) as u8);
__init[2].r#type = (((1 as i32)) as u32);
__init[2].clk = ((b"cam_cc_tfe_2_clk_src\0".as_ptr()) as *const u8);
__init[3].index = (((6 as i32)) as u8);
__init[3].r#type = (((1 as i32)) as u32);
__init[3].clk = ((b"cam_cc_csid_clk_src\0".as_ptr()) as *const u8);
__init[4].index = (((7 as i32)) as u8);
__init[4].r#type = (((1 as i32)) as u32);
__init[4].clk = ((b"cam_cc_cphy_rx_clk_src\0".as_ptr()) as *const u8);
__init[5].index = (((8 as i32)) as u8);
__init[5].r#type = (0 as u32);
__init[5].clk = ((b"cam_cc_camnoc_axi_rt_clk_src\0".as_ptr()) as *const u8);
__init } };
    pub static mut cam_cpas_v980_100_cesta_reg_info: cam_cpas_cesta_vcd_reg_info = unsafe { { let mut __init: cam_cpas_cesta_vcd_reg_info = core::mem::zeroed();
__init.vcd_currol.reg_offset = (((9836 as i32)) as u32);
__init.vcd_currol.vcd_base_inc = (((528 as i32)) as u32);
__init.vcd_currol.num_vcds = (((8 as i32)) as u8);
__init } };
}
pub use __globals::camnoc_info;
pub use __globals::cpas_info;
pub use __globals::qchannel_info;
pub use __globals::cpas_top_info;
use __globals::camnoc_slave_err_code;
use __globals::cam_cpas_hw_version_map;
use __globals::cam975_cpas100_camnoc_info_rt;
use __globals::cam_cpas_v975_100_camnoc_specific_rt;
use __globals::cam_cpas_v975_100_irq_sbm_rt;
use __globals::cam_cpas_v975_100_irq_err_rt;
use __globals::cam975_cpas100_err_logger_offsets;
use __globals::cam975_cpas100_errata_wa_list;
use __globals::cam975_cpas100_camnoc_info_nrt;
use __globals::cam_cpas_v975_100_camnoc_specific_nrt;
use __globals::cam_cpas_v975_100_irq_sbm_nrt;
use __globals::cam_cpas_v975_100_irq_err_nrt;
use __globals::cam975_cpas100_addr_trans_info;
use __globals::cam975_cpas100_addr_trans_client_info;
use __globals::cam975_cpas100_cpas_info;
use __globals::cam975_cpas100_qchannel_info_rt;
use __globals::cam975_cpas100_qchannel_info_nrt;
use __globals::cam975_cpas100_secure_info;
use __globals::cam975_cpas_camera_subpart_info;
use __globals::cam_v975_cesta_info;
use __globals::cam_v975_100_vcd_info;
use __globals::cam_cpas_v975_100_cesta_reg_info;
use __globals::cam970_cpas110_camnoc_info_rt;
use __globals::cam_cpas_v970_110_camnoc_specific_rt;
use __globals::cam_cpas_v970_110_irq_sbm_rt;
use __globals::cam_cpas_v970_110_irq_err_rt;
use __globals::cam970_cpas110_err_logger_offsets;
use __globals::cam970_cpas110_errata_wa_list;
use __globals::cam970_cpas110_camnoc_info_nrt;
use __globals::cam_cpas_v970_110_camnoc_specific_nrt;
use __globals::cam_cpas_v970_110_irq_sbm_nrt;
use __globals::cam_cpas_v970_110_irq_err_nrt;
use __globals::cam970_cpas110_addr_trans_info;
use __globals::cam970_cpas110_addr_trans_client_info;
use __globals::cam970_cpas110_cpas_info;
use __globals::cam970_cpas110_qchannel_info_rt;
use __globals::cam970_cpas110_qchannel_info_nrt;
use __globals::cam970_cpas110_secure_info;
use __globals::cam970_cpas_camera_subpart_info;
use __globals::cam980_cpas100_camnoc_info_rt;
use __globals::cam_cpas_v980_100_camnoc_specific_rt;
use __globals::cam_cpas_v980_100_irq_sbm_rt;
use __globals::cam_cpas_v980_100_irq_err_rt;
use __globals::cam980_cpas100_err_logger_offsets;
use __globals::cam980_cpas100_errata_wa_list;
use __globals::cam980_cpas100_camnoc_info_nrt;
use __globals::cam_cpas_v980_100_camnoc_specific_nrt;
use __globals::cam_cpas_v980_100_irq_sbm_nrt;
use __globals::cam_cpas_v980_100_irq_err_nrt;
use __globals::cam980_cpas100_addr_trans_info;
use __globals::cam980_cpas100_addr_trans_client_info;
use __globals::cam980_cpas100_cpas_info;
use __globals::cam980_cpas100_qchannel_info_rt;
use __globals::cam980_cpas100_qchannel_info_nrt;
use __globals::cam980_cpas100_secure_info;
use __globals::cam980_cpas_camera_subpart_info;
use __globals::cam_v980_cesta_info;
use __globals::cam_v980_100_vcd_info;
use __globals::cam_cpas_v980_100_cesta_reg_info;

// source line 275
unsafe extern "C" fn cam_cpastop_get_camnoc_name(mut r#type: u32) -> *mut u8 {
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            return ((b"CAMNOC_COMBINED\0".as_ptr()) as *mut u8);
        },
        1 => '__kf_sw_1: {
            return ((b"CAMNOC_RT\0".as_ptr()) as *mut u8);
        },
        2 => '__kf_sw_1: {
            return ((b"CAMNOC_NRT\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"Invalid CAMNOC\0".as_ptr()) as *mut u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 289
unsafe extern "C" fn cam_cpas_translate_camera_cpas_version_id(mut cam_version: u32, mut cpas_version: u32, mut cam_version_id: *mut u32, mut cpas_version_id: *mut u32) -> i32 {
    match ((cam_version) as i128) {
        66816 => '__kf_sw_1: {
            (*(cam_version_id)) = (0 as u32);
            break '__kf_sw_1;
        },
        67328 => '__kf_sw_1: {
            (*(cam_version_id)) = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        67333 => '__kf_sw_1: {
            (*(cam_version_id)) = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        264192 => '__kf_sw_1: {
            (*(cam_version_id)) = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        328192 => '__kf_sw_1: {
            (*(cam_version_id)) = (((5 as i32)) as u32);
            break '__kf_sw_1;
        },
        328704 => '__kf_sw_1: {
            (*(cam_version_id)) = (((6 as i32)) as u32);
            break '__kf_sw_1;
        },
        329728 => '__kf_sw_1: {
            (*(cam_version_id)) = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        328709 => '__kf_sw_1: {
            (*(cam_version_id)) = (((7 as i32)) as u32);
            break '__kf_sw_1;
        },
        329472 => '__kf_sw_1: {
            (*(cam_version_id)) = (((8 as i32)) as u32);
            break '__kf_sw_1;
        },
        395264 => '__kf_sw_1: {
            (*(cam_version_id)) = (((9 as i32)) as u32);
            break '__kf_sw_1;
        },
        67077 => '__kf_sw_1: {
            (*(cam_version_id)) = (((10 as i32)) as u32);
            break '__kf_sw_1;
        },
        460800 => '__kf_sw_1: {
            (*(cam_version_id)) = (((11 as i32)) as u32);
            break '__kf_sw_1;
        },
        394240 => '__kf_sw_1: {
            (*(cam_version_id)) = (((12 as i32)) as u32);
            break '__kf_sw_1;
        },
        526336 => '__kf_sw_1: {
            (*(cam_version_id)) = (((13 as i32)) as u32);
            break '__kf_sw_1;
        },
        591621 => '__kf_sw_1: {
            (*(cam_version_id)) = (((16 as i32)) as u32);
            break '__kf_sw_1;
        },
        591616 => '__kf_sw_1: {
            (*(cam_version_id)) = (((17 as i32)) as u32);
            break '__kf_sw_1;
        },
        591872 => '__kf_sw_1: {
            (*(cam_version_id)) = (((14 as i32)) as u32);
            break '__kf_sw_1;
        },
        1050624 => '__kf_sw_1: {
            (*(cam_version_id)) = (((15 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_translate_camera_cpas_version_id\0".as_ptr()) as *const u8), (365 as i32), ((b"Invalid cam version %u\0".as_ptr()) as *const u8), cam_version);
 };
            return ((22 as i32)).wrapping_neg();
        },
    }
    match ((cpas_version) as i128) {
        268435456 => '__kf_sw_2: {
            (*(cpas_version_id)) = (0 as u32);
            break '__kf_sw_2;
        },
        268435457 => '__kf_sw_2: {
            (*(cpas_version_id)) = (((1 as i32)) as u32);
            break '__kf_sw_2;
        },
        268500992 => '__kf_sw_2: {
            (*(cpas_version_id)) = (((2 as i32)) as u32);
            break '__kf_sw_2;
        },
        268566528 => '__kf_sw_2: {
            (*(cpas_version_id)) = (((3 as i32)) as u32);
            break '__kf_sw_2;
        },
        268632064 => '__kf_sw_2: {
            (*(cpas_version_id)) = (((4 as i32)) as u32);
            break '__kf_sw_2;
        },
        536870912 => '__kf_sw_2: {
            (*(cpas_version_id)) = (((5 as i32)) as u32);
            break '__kf_sw_2;
        },
        _ => '__kf_sw_2: {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_translate_camera_cpas_version_id\0".as_ptr()) as *const u8), (396 as i32), ((b"Invalid cpas version %u\0".as_ptr()) as *const u8), cpas_version);
 };
            return ((22 as i32)).wrapping_neg();
        },
    }
    return (0 as i32);
}

// source line 402
unsafe extern "C" fn cam_cpastop_get_hw_info(mut cpas_hw: *mut cam_hw_info, mut hw_caps: *mut cam_cpas_hw_caps) -> i32 {
    let mut cpas_core: *mut cam_cpas = (((*(cpas_hw)).core_info) as *mut cam_cpas);
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info);
    let mut reg_indx: i32 = (*((((&raw mut (*(cpas_core)).regbase_index)) as *mut i32)).wrapping_offset(((0 as i32)) as isize));
    let mut cam_version: u32 = 0 as u32;
    let mut cpas_version: u32 = 0 as u32;
    let mut cam_version_id: u32 = 0 as u32;
    let mut cpas_version_id: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    if ((reg_indx) == (((1 as i32)).wrapping_neg())) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpastop_get_hw_info\0".as_ptr()) as *const u8), (413 as i32), ((b"Invalid arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(hw_caps)).camera_family = (((2 as i32)) as u32);
    if (!(cam_vmrm_no_register_read_on_bind())) {
        cam_version = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((reg_indx) as isize))).mem_base) as *mut u8).wrapping_offset(((0 as i32)) as isize) as *mut core::ffi::c_void));
    } else {
        rc = of_property_read_u32(((((*((*(soc_info)).pdev)).dev).of_node) as *const device_node), ((b"cam-version\0".as_ptr()) as *const u8), (((&raw mut (cam_version))) as *mut u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpastop_get_hw_info\0".as_ptr()) as *const u8), (425 as i32), ((b"no cam version\0".as_ptr()) as *const u8));
 };
            return rc;
        }
    }
    ((*(hw_caps)).camera_version).major = ((((cam_version) & ((((16711680 as i32)) as u32)))) >> (((16 as i32)) as u32));
    ((*(hw_caps)).camera_version).minor = ((((cam_version) & ((((65280 as i32)) as u32)))) >> (((8 as i32)) as u32));
    ((*(hw_caps)).camera_version).incr = ((cam_version) & ((((255 as i32)) as u32)));
    if (!(cam_vmrm_no_register_read_on_bind())) {
        cpas_version = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((reg_indx) as isize))).mem_base) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void));
    } else {
        rc = of_property_read_u32(((((*((*(soc_info)).pdev)).dev).of_node) as *const device_node), ((b"cpas-version\0".as_ptr()) as *const u8), (((&raw mut (cpas_version))) as *mut u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpastop_get_hw_info\0".as_ptr()) as *const u8), (443 as i32), ((b"no cpas version\0".as_ptr()) as *const u8));
 };
            return rc;
        }
    }
    ((*(hw_caps)).cpas_version).major = ((((cpas_version) & ((4026531840 as u32)))) >> (((28 as i32)) as u32));
    ((*(hw_caps)).cpas_version).minor = ((((cpas_version) & ((((268369920 as i32)) as u32)))) >> (((16 as i32)) as u32));
    ((*(hw_caps)).cpas_version).incr = ((cpas_version) & ((((65535 as i32)) as u32)));
    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpastop_get_hw_info\0".as_ptr()) as *const u8), (459 as i32), ((b"Family %d, version %d.%d.%d, cpas %d.%d.%d\0".as_ptr()) as *const u8), (*(hw_caps)).camera_family, ((*(hw_caps)).camera_version).major, ((*(hw_caps)).camera_version).minor, ((*(hw_caps)).camera_version).incr, ((*(hw_caps)).cpas_version).major, ((*(hw_caps)).cpas_version).minor, ((*(hw_caps)).cpas_version).incr);
 };
}
 };
    (*(soc_info)).hw_version = (0 as u32);
    rc = cam_cpas_translate_camera_cpas_version_id(cam_version, cpas_version, (((&raw mut (cam_version_id))) as *mut u32), (((&raw mut (cpas_version_id))) as *mut u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpastop_get_hw_info\0".as_ptr()) as *const u8), (466 as i32), ((b"Invalid Version, Camera: 0x%x CPAS: 0x%x\0".as_ptr()) as *const u8), cam_version, cpas_version);
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(soc_info)).hw_version = (*((((((((&raw const (cam_cpas_hw_version_map))) as *mut [u32; 6])).wrapping_offset((cam_version_id) as isize))) as *const u32)).wrapping_offset((cpas_version_id) as isize));
    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpastop_get_hw_info\0".as_ptr()) as *const u8), (473 as i32), ((b"CPAS HW VERSION %x\0".as_ptr()) as *const u8), (*(soc_info)).hw_version);
 };
}
 };
    return (0 as i32);
}

// source line 478
unsafe extern "C" fn cam_cpastop_setup_regbase_indices(mut soc_info: *mut cam_hw_soc_info, mut regbase_index: *mut i32, mut num_reg_map: i32) -> i32 {
    let mut index: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    if ((num_reg_map) > ((8 as i32))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpastop_setup_regbase_indices\0".as_ptr()) as *const u8), (485 as i32), ((b"invalid num_reg_map=%d\0".as_ptr()) as *const u8), num_reg_map);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(soc_info)).num_mem_block) > ((((8 as i32)) as u32))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpastop_setup_regbase_indices\0".as_ptr()) as *const u8), (491 as i32), ((b"invalid num_mem_block=%d\0".as_ptr()) as *const u8), (*(soc_info)).num_mem_block);
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_common_util_get_string_index((((&raw mut (*(soc_info)).mem_block_name)) as *mut *const u8), (*(soc_info)).num_mem_block, ((b"cam_cpas_top\0".as_ptr()) as *const u8), (((&raw mut (index))) as *mut u32));
    if ((((rc) == ((0 as i32)))) && (((index) < (((num_reg_map) as u32))))) {
        (*(regbase_index).wrapping_offset(((0 as i32)) as isize)) = ((index) as i32);
    } else {
        if (rc) != 0 {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpastop_setup_regbase_indices\0".as_ptr()) as *const u8), (500 as i32), ((b"failed to get index for CPASTOP rc=%d\0".as_ptr()) as *const u8), rc);
 };
            return rc;
        } else {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpastop_setup_regbase_indices\0".as_ptr()) as *const u8), (504 as i32), ((b"regbase not found for CPASTOP, rc=%d, %d %d\0".as_ptr()) as *const u8), rc, index, num_reg_map);
 };
            return ((22 as i32)).wrapping_neg();
        }
    }
    rc = cam_common_util_get_string_index((((&raw mut (*(soc_info)).mem_block_name)) as *mut *const u8), (*(soc_info)).num_mem_block, ((b"cam_camnoc\0".as_ptr()) as *const u8), (((&raw mut (index))) as *mut u32));
    if ((((rc) == ((0 as i32)))) && (((index) < (((num_reg_map) as u32))))) {
        (*(regbase_index).wrapping_offset(((1 as i32)) as isize)) = ((index) as i32);
        { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpastop_setup_regbase_indices\0".as_ptr()) as *const u8), (517 as i32), ((b"regbase found for CAMNOC, rc=%d, %d %d\0".as_ptr()) as *const u8), rc, index, num_reg_map);
 };
}
 };
    } else {
        { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpastop_setup_regbase_indices\0".as_ptr()) as *const u8), (520 as i32), ((b"regbase not found for CAMNOC, rc=%d, %d %d\0".as_ptr()) as *const u8), rc, index, num_reg_map);
 };
}
 };
        (*(regbase_index).wrapping_offset(((1 as i32)) as isize)) = ((1 as i32)).wrapping_neg();
    }
    rc = cam_common_util_get_string_index((((&raw mut (*(soc_info)).mem_block_name)) as *mut *const u8), (*(soc_info)).num_mem_block, ((b"cam_camnoc_rt\0".as_ptr()) as *const u8), (((&raw mut (index))) as *mut u32));
    if ((((rc) == ((0 as i32)))) && (((index) < (((num_reg_map) as u32))))) {
        (*(regbase_index).wrapping_offset(((5 as i32)) as isize)) = ((index) as i32);
        { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpastop_setup_regbase_indices\0".as_ptr()) as *const u8), (530 as i32), ((b"regbase found for CAMNOC RT, rc=%d, %d %d\0".as_ptr()) as *const u8), rc, index, num_reg_map);
 };
}
 };
    } else {
        { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpastop_setup_regbase_indices\0".as_ptr()) as *const u8), (533 as i32), ((b"regbase not found for CAMNOC RT, rc=%d, %d %d\0".as_ptr()) as *const u8), rc, index, num_reg_map);
 };
}
 };
        (*(regbase_index).wrapping_offset(((5 as i32)) as isize)) = ((1 as i32)).wrapping_neg();
    }
    rc = cam_common_util_get_string_index((((&raw mut (*(soc_info)).mem_block_name)) as *mut *const u8), (*(soc_info)).num_mem_block, ((b"cam_camnoc_nrt\0".as_ptr()) as *const u8), (((&raw mut (index))) as *mut u32));
    if ((((rc) == ((0 as i32)))) && (((index) < (((num_reg_map) as u32))))) {
        (*(regbase_index).wrapping_offset(((6 as i32)) as isize)) = ((index) as i32);
        { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpastop_setup_regbase_indices\0".as_ptr()) as *const u8), (543 as i32), ((b"regbase found for CAMNOC NRT, rc=%d, %d %d\0".as_ptr()) as *const u8), rc, index, num_reg_map);
 };
}
 };
    } else {
        { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpastop_setup_regbase_indices\0".as_ptr()) as *const u8), (546 as i32), ((b"regbase not found for CAMNOC NRT, rc=%d, %d %d\0".as_ptr()) as *const u8), rc, index, num_reg_map);
 };
}
 };
        (*(regbase_index).wrapping_offset(((6 as i32)) as isize)) = ((1 as i32)).wrapping_neg();
    }
    rc = cam_common_util_get_string_index((((&raw mut (*(soc_info)).mem_block_name)) as *mut *const u8), (*(soc_info)).num_mem_block, ((b"cam_rpmh\0".as_ptr()) as *const u8), (((&raw mut (index))) as *mut u32));
    if ((((rc) == ((0 as i32)))) && (((index) < (((num_reg_map) as u32))))) {
        (*(regbase_index).wrapping_offset(((3 as i32)) as isize)) = ((index) as i32);
        { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpastop_setup_regbase_indices\0".as_ptr()) as *const u8), (556 as i32), ((b"regbase found for RPMH, rc=%d, %d %d\0".as_ptr()) as *const u8), rc, index, num_reg_map);
 };
}
 };
    } else {
        { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpastop_setup_regbase_indices\0".as_ptr()) as *const u8), (559 as i32), ((b"regbase not found for RPMH, rc=%d, %d %d\0".as_ptr()) as *const u8), rc, index, num_reg_map);
 };
}
 };
        (*(regbase_index).wrapping_offset(((3 as i32)) as isize)) = ((1 as i32)).wrapping_neg();
    }
    rc = cam_common_util_get_string_index((((&raw mut (*(soc_info)).mem_block_name)) as *mut *const u8), (*(soc_info)).num_mem_block, ((b"cam_cesta\0".as_ptr()) as *const u8), (((&raw mut (index))) as *mut u32));
    if ((((rc) == ((0 as i32)))) && (((index) < (((num_reg_map) as u32))))) {
        (*(regbase_index).wrapping_offset(((4 as i32)) as isize)) = ((index) as i32);
        { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpastop_setup_regbase_indices\0".as_ptr()) as *const u8), (569 as i32), ((b"regbase found for cesta, rc=%d, %d %d\0".as_ptr()) as *const u8), rc, index, num_reg_map);
 };
}
 };
    } else {
        { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpastop_setup_regbase_indices\0".as_ptr()) as *const u8), (572 as i32), ((b"regbase not found for cesta, rc=%d, %d %d\0".as_ptr()) as *const u8), rc, index, num_reg_map);
 };
}
 };
        (*(regbase_index).wrapping_offset(((4 as i32)) as isize)) = ((1 as i32)).wrapping_neg();
    }
    rc = cam_common_util_get_string_index((((&raw mut (*(soc_info)).mem_block_name)) as *mut *const u8), (*(soc_info)).num_mem_block, ((b"cam_cpas_secure\0".as_ptr()) as *const u8), (((&raw mut (index))) as *mut u32));
    if ((((rc) == ((0 as i32)))) && (((index) < (((num_reg_map) as u32))))) {
        (*(regbase_index).wrapping_offset(((7 as i32)) as isize)) = ((index) as i32);
        { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpastop_setup_regbase_indices\0".as_ptr()) as *const u8), (582 as i32), ((b"regbase found for secure, rc=%d, %d %d\0".as_ptr()) as *const u8), rc, index, num_reg_map);
 };
}
 };
    } else {
        { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpastop_setup_regbase_indices\0".as_ptr()) as *const u8), (585 as i32), ((b"regbase not found for secure, rc=%d, %d %d\0".as_ptr()) as *const u8), rc, index, num_reg_map);
 };
}
 };
        (*(regbase_index).wrapping_offset(((7 as i32)) as isize)) = ((1 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 592
unsafe extern "C" fn cam_cpastop_handle_errlogger(mut camnoc_idx: i32, mut cpas_core: *mut cam_cpas, mut soc_info: *mut cam_hw_soc_info, mut slave_err: *mut cam_camnoc_irq_slave_err_data) -> i32 {
    let mut log_buffer: [u8; 512] = core::mem::zeroed::<[u8; 512]>();
    let mut buf_len: u64 = (0 as u64);
    let mut regbase_idx: i32 = (*((((&raw mut (*(cpas_core)).regbase_index)) as *mut i32)).wrapping_offset(((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).reg_base) as isize));
    let mut err_code_index: i32 = (0 as i32);
    if (!(!((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).err_logger).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_cpastop_handle_errlogger\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (2 as i32), (1 as i32), ((b"cam_cpastop_handle_errlogger\0".as_ptr()) as *const u8), (603 as i32), ((b"Invalid err logger info\0".as_ptr()) as *const u8));
 };
 };
        return ((22 as i32)).wrapping_neg();
    }
    ((*(slave_err)).mainctrl).value = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((regbase_idx) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).err_logger)).mainctrl) as isize) as *mut core::ffi::c_void));
    ((*(slave_err)).errvld).value = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((regbase_idx) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).err_logger)).errvld) as isize) as *mut core::ffi::c_void));
    ((*(slave_err)).errlog0_low).value = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((regbase_idx) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).err_logger)).errlog0_low) as isize) as *mut core::ffi::c_void));
    ((*(slave_err)).errlog0_high).value = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((regbase_idx) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).err_logger)).errlog0_high) as isize) as *mut core::ffi::c_void));
    ((*(slave_err)).errlog1_low).value = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((regbase_idx) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).err_logger)).errlog1_low) as isize) as *mut core::ffi::c_void));
    ((*(slave_err)).errlog1_high).value = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((regbase_idx) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).err_logger)).errlog1_high) as isize) as *mut core::ffi::c_void));
    ((*(slave_err)).errlog2_low).value = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((regbase_idx) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).err_logger)).errlog2_low) as isize) as *mut core::ffi::c_void));
    ((*(slave_err)).errlog2_high).value = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((regbase_idx) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).err_logger)).errlog2_high) as isize) as *mut core::ffi::c_void));
    ((*(slave_err)).errlog3_low).value = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((regbase_idx) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).err_logger)).errlog3_low) as isize) as *mut core::ffi::c_void));
    ((*(slave_err)).errlog3_high).value = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((regbase_idx) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).err_logger)).errlog3_high) as isize) as *mut core::ffi::c_void));
    err_code_index = ((__anon_rec_39dffec8ea8a::__bf_get_err_code((((&raw mut (*(slave_err)).errlog0_low)) as *const __anon_rec_39dffec8ea8a))) as i32);
    if ((err_code_index) > ((7 as i32))) {
        err_code_index = (7 as i32);
    }
    cam_print_to_buffer((((&raw mut (log_buffer))) as *mut u8), (((512 as i32)) as u64), (((&raw mut (buf_len))) as *mut u64), (((1 as i32)) as u32), (((2 as i32)) as u64), ((b"%s NoC Error Info: %s, MAINCTL_LOW = 0x%x, ERRVLD_LOW = 0x%x\0".as_ptr()) as *const u8), (*((((&raw mut (camnoc_slave_err_code))) as *const *const u8)).wrapping_offset((err_code_index) as isize)), (*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).camnoc_name, ((*(slave_err)).mainctrl).value, ((*(slave_err)).errvld).value, (((&raw mut (log_buffer))) as *mut u8));
    cam_print_to_buffer((((&raw mut (log_buffer))) as *mut u8), (((512 as i32)) as u64), (((&raw mut (buf_len))) as *mut u64), (((1 as i32)) as u32), (((2 as i32)) as u64), ((b"ERRLOG0_LOW = 0x%x, ERRLOG0_HIGH = 0x%x, ERRLOG1_LOW = 0x%x, ERRLOG1_HIGH = 0x%x, ERRLOG2_LOW = 0x%x, ERRLOG2_HIGH = 0x%x, ERRLOG3_LOW = 0x%x, ERRLOG3_HIGH = 0x%x\0".as_ptr()) as *const u8), ((*(slave_err)).errlog0_low).value, ((*(slave_err)).errlog0_high).value, ((*(slave_err)).errlog1_low).value, ((*(slave_err)).errlog1_high).value, ((*(slave_err)).errlog2_low).value, ((*(slave_err)).errlog2_high).value, ((*(slave_err)).errlog3_low).value, ((*(slave_err)).errlog3_high).value);
    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpastop_handle_errlogger\0".as_ptr()) as *const u8), (664 as i32), ((b"%s\0".as_ptr()) as *const u8), (((&raw mut (log_buffer))) as *mut u8));
 };
    return (0 as i32);
}

// source line 669
unsafe extern "C" fn cam_cpastop_handle_ubwc_enc_err(mut camnoc_idx: i32, mut cpas_core: *mut cam_cpas, mut soc_info: *mut cam_hw_soc_info, mut i: i32, mut enc_err: *mut cam_camnoc_irq_ubwc_enc_data) -> i32 {
    let mut regbase_idx: i32 = (*((((&raw mut (*(cpas_core)).regbase_index)) as *mut i32)).wrapping_offset(((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).reg_base) as isize));
    ((*(enc_err)).encerr_status).value = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((regbase_idx) as isize))).mem_base) as *mut u8).wrapping_offset(((((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).irq_err).wrapping_offset((i) as isize))).err_status).offset) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpastop_handle_ubwc_enc_err\0".as_ptr()) as *const u8), (684 as i32), ((b"[%s] ubwc enc err [%d]: offset[0x%x] value[0x%x]\0".as_ptr()) as *const u8), (*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).camnoc_name, i, (((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).irq_err).wrapping_offset((i) as isize))).err_status).offset, ((*(enc_err)).encerr_status).value);
 };
}
 };
    return (0 as i32);
}

// source line 689
unsafe extern "C" fn cam_cpastop_handle_ubwc_dec_err(mut camnoc_idx: i32, mut cpas_core: *mut cam_cpas, mut soc_info: *mut cam_hw_soc_info, mut i: i32, mut dec_err: *mut cam_camnoc_irq_ubwc_dec_data) -> i32 {
    let mut regbase_idx: i32 = (*((((&raw mut (*(cpas_core)).regbase_index)) as *mut i32)).wrapping_offset(((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).reg_base) as isize));
    ((*(dec_err)).decerr_status).value = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((regbase_idx) as isize))).mem_base) as *mut u8).wrapping_offset(((((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).irq_err).wrapping_offset((i) as isize))).err_status).offset) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpastop_handle_ubwc_dec_err\0".as_ptr()) as *const u8), (705 as i32), ((b"[%s] ubwc dec err status [%d]: offset[0x%x] value[0x%x] thr_err=%d, fcl_err=%d, len_md_err=%d, format_err=%d\0".as_ptr()) as *const u8), (*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).camnoc_name, i, (((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).irq_err).wrapping_offset((i) as isize))).err_status).offset, ((*(dec_err)).decerr_status).value, ((__anon_rec_85402bf7ec62::__bf_get_thr_err((((&raw mut (*(dec_err)).decerr_status)) as *const __anon_rec_85402bf7ec62))) as i32), ((__anon_rec_85402bf7ec62::__bf_get_fcl_err((((&raw mut (*(dec_err)).decerr_status)) as *const __anon_rec_85402bf7ec62))) as i32), ((__anon_rec_85402bf7ec62::__bf_get_len_md_err((((&raw mut (*(dec_err)).decerr_status)) as *const __anon_rec_85402bf7ec62))) as i32), ((__anon_rec_85402bf7ec62::__bf_get_format_err((((&raw mut (*(dec_err)).decerr_status)) as *const __anon_rec_85402bf7ec62))) as i32));
 };
}
 };
    return (0 as i32);
}

// source line 710
unsafe extern "C" fn cam_cpastop_handle_ahb_timeout_err(mut camnoc_idx: i32, mut cpas_hw: *mut cam_hw_info, mut ahb_err: *mut cam_camnoc_irq_ahb_timeout_data) -> i32 {
    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_cpastop_handle_ahb_timeout_err\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (2 as i32), (1 as i32), ((b"cam_cpastop_handle_ahb_timeout_err\0".as_ptr()) as *const u8), (714 as i32), ((b"[%s] ahb timeout error\0".as_ptr()) as *const u8), (*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).camnoc_name);
 };
 };
    return (0 as i32);
}

// source line 776
unsafe extern "C" fn cam_cpastop_enable_camnoc_irqs(mut cpas_hw: *mut cam_hw_info, mut camnoc_idx: i32) {
    let mut i: i32 = 0 as i32;
    let mut cpas_core: *mut cam_cpas = (((*(cpas_hw)).core_info) as *mut cam_cpas);
    (*(cpas_core)).smmu_fault_handled = ((0 as i32)) != 0;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).irq_err_size))) { break '__kf_loop_1; }
            if ((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).irq_err).wrapping_offset((i) as isize))).enable {
                cam_cpas_util_reg_update(cpas_hw, (*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).reg_base, (((&raw mut ((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).irq_err).wrapping_offset((i) as isize))).err_clear)) as *mut cam_cpas_reg));
                cam_cpas_util_reg_update(cpas_hw, (*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).reg_base, (((&raw mut ((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).irq_err).wrapping_offset((i) as isize))).err_enable)) as *mut cam_cpas_reg));
            }
        }
    }
    cam_cpas_util_reg_update(cpas_hw, (*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).reg_base, (((&raw mut (*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).irq_sbm)).sbm_enable)) as *mut cam_cpas_reg));
}

// source line 799
unsafe extern "C" fn cam_cpastop_handle_camnoc_irqs(mut irq_status: u32, mut cpas_hw: *mut cam_hw_info, mut camnoc_idx: i32) {
    let mut i: i32 = 0 as i32;
    let mut regbase_idx: i32 = 0 as i32;
    let mut cpas_core: *mut cam_cpas = (((*(cpas_hw)).core_info) as *mut cam_cpas);
    let mut updated_sbm_mask: u32 = (0 as u32);
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info);
    let mut reg_base: u32 = (*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).reg_base;
    regbase_idx = (*((((&raw mut (*(cpas_core)).regbase_index)) as *mut i32)).wrapping_offset((reg_base) as isize));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).irq_err_size))) { break '__kf_loop_1; }
            if (((((((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).irq_err).wrapping_offset((i) as isize))).enable) as i32)) != 0) && ((((((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).irq_err).wrapping_offset((i) as isize))).sbm_port) & (irq_status))) != 0)) {
                cam_cpas_util_reg_update(cpas_hw, reg_base, (((&raw mut ((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).irq_err).wrapping_offset((i) as isize))).err_clear)) as *mut cam_cpas_reg));
                { let __old = updated_sbm_mask; let __nv = (__old | (((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).irq_err).wrapping_offset((i) as isize))).sbm_port)); updated_sbm_mask = __nv; __nv };
            }
        }
    }
    cam_io_w((((!(updated_sbm_mask))) & (((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).irq_sbm)).sbm_enable).value)), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((regbase_idx) as isize))).mem_base) as *mut u8).wrapping_offset((((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).irq_sbm)).sbm_enable).offset) as isize) as *mut core::ffi::c_void));
}

// source line 827
unsafe extern "C" fn cam_cpastop_reset_irq(mut irq_status: u32, mut cpas_hw: *mut cam_hw_info, mut camnoc_idx: i32) -> i32 {
    if (!(((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).irq_sbm)).sbm_enable).enable)) {
        return (0 as i32);
    }
    cam_cpas_util_reg_update(cpas_hw, (*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).reg_base, (((&raw mut (*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).irq_sbm)).sbm_clear)) as *mut cam_cpas_reg));
    if (irq_status) != 0 {
        cam_cpastop_handle_camnoc_irqs(irq_status, cpas_hw, camnoc_idx);
    } else {
        cam_cpastop_enable_camnoc_irqs(cpas_hw, camnoc_idx);
    }
    return (0 as i32);
}

// source line 875
unsafe extern "C" fn cam_cpastop_notify_clients(mut cpas_core: *mut cam_cpas, mut irq_data: *mut cam_cpas_irq_data, mut force_notify: bool) {
    let mut i: i32 = 0 as i32;
    let mut cpas_client: *mut cam_cpas_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_client);
    let mut error_handled: bool = ((0 as i32)) != 0;
    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpastop_notify_clients\0".as_ptr()) as *const u8), (885 as i32), ((b"Notify CB : num_clients=%d, registered=%d, started=%d\0".as_ptr()) as *const u8), (*(cpas_core)).num_clients, (*(cpas_core)).registered_clients, (*(cpas_core)).streamon_clients);
 };
}
 };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(cpas_core)).num_clients))) { break '__kf_loop_1; }
            if ((((((((i) >= ((0 as i32)))) && (((i) < ((43 as i32)))))) && (((((*((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((i) as isize)))).registered) as i32)) != 0))) && (((((*((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((i) as isize)))).started) as i32)) != 0)) {
                cpas_client = (*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((i) as isize));
                if (((*(cpas_client)).data).cam_cpas_client_cb).is_some() {
                    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpastop_notify_clients\0".as_ptr()) as *const u8), (893 as i32), ((b"Calling client CB %d : %d\0".as_ptr()) as *const u8), i, (*(irq_data)).irq_type);
 };
}
 };
                    error_handled = ((((*(cpas_client)).data).cam_cpas_client_cb).unwrap_unchecked())(((*(cpas_client)).data).client_handle, ((*(cpas_client)).data).userdata, irq_data);
                    if (((((error_handled) as i32)) != 0) && ((!(force_notify)))) {
                        break '__kf_loop_1;
                    }
                }
            }
        }
    }
}

// source line 906
unsafe extern "C" fn cam_cpastop_work(mut work: *mut work_struct) {
    let mut payload: *mut cam_cpas_work_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_work_payload);
    let mut cpas_hw: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut cpas_core: *mut cam_cpas = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut i: i32 = 0 as i32;
    let mut irq_type: u32 = 0 as u32;
    let mut irq_data: cam_cpas_irq_data = core::mem::zeroed::<cam_cpas_irq_data>();
    let mut camnoc_idx: i32 = 0 as i32;
    payload = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_cpas_work_payload) };
    if (!(!(payload).is_null())) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpastop_work\0".as_ptr()) as *const u8), (919 as i32), ((b"NULL payload\0".as_ptr()) as *const u8));
 };
        return;
    }
    camnoc_idx = (((*(payload)).camnoc_idx) as i32);
    cam_common_util_thread_switch_delay_detect(((b"cam_cpas_workq\0".as_ptr()) as *mut u8), ((b"schedule\0".as_ptr()) as *const u8), ((cam_cpastop_work as *const ()) as *mut core::ffi::c_void), (*(payload)).workq_scheduled_ts, (((5 as i32)) as u32));
    cpas_hw = (*(payload)).hw;
    cpas_core = (((*(cpas_hw)).core_info) as *mut cam_cpas);
    soc_info = (((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info);
    if (!(atomic_inc_not_zero((((&raw mut (*(cpas_core)).soc_access_count)) as *mut atomic_t)))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpastop_work\0".as_ptr()) as *const u8), (934 as i32), ((b"CPAS off\0".as_ptr()) as *const u8));
 };
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).irq_err_size))) { break '__kf_loop_1; }
            if ((((((*(payload)).irq_status) & (((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).irq_err).wrapping_offset((i) as isize))).sbm_port))) != 0) && ((((((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).irq_err).wrapping_offset((i) as isize))).enable) as i32)) != 0)) {
                irq_type = ((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).irq_err).wrapping_offset((i) as isize))).irq_type;
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_cpastop_work\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (2 as i32), (1 as i32), ((b"cam_cpastop_work\0".as_ptr()) as *const u8), (943 as i32), ((b"Error occurred, irq type=%d\0".as_ptr()) as *const u8), irq_type);
 };
 };
                memset((((((&raw mut (irq_data))) as *mut cam_cpas_irq_data)) as *mut core::ffi::c_void), (0 as i32), (44u64));
                (irq_data).irq_type = irq_type;
                match ((irq_type) as i128) {
                    0 => '__kf_sw_2: {
                        cam_cpastop_handle_errlogger(camnoc_idx, cpas_core, soc_info, (((&raw mut ((irq_data).u).slave_err)) as *mut cam_camnoc_irq_slave_err_data));
                        break '__kf_sw_2;
                    },
                    2 | 4 | 5 | 14 | 15 | 17 => '__kf_sw_2: {
                        cam_cpastop_handle_ubwc_enc_err(camnoc_idx, cpas_core, soc_info, i, (((&raw mut ((irq_data).u).enc_err)) as *mut cam_camnoc_irq_ubwc_enc_data));
                        break '__kf_sw_2;
                    },
                    10 | 11 | 12 | 13 | 16 => '__kf_sw_2: {
                        cam_cpastop_handle_ubwc_dec_err(camnoc_idx, cpas_core, soc_info, i, (((&raw mut ((irq_data).u).dec_err)) as *mut cam_camnoc_irq_ubwc_dec_data));
                        break '__kf_sw_2;
                    },
                    19 => '__kf_sw_2: {
                        cam_cpastop_handle_ahb_timeout_err(camnoc_idx, cpas_hw, (((&raw mut ((irq_data).u).ahb_err)) as *mut cam_camnoc_irq_ahb_timeout_data));
                        break '__kf_sw_2;
                    },
                    22 => '__kf_sw_2: {
                        { cam_print_log((3 as i32), (2 as i32), (3 as i32), ((b"cam_cpastop_work\0".as_ptr()) as *const u8), (977 as i32), ((b"TEST IRQ for %s\0".as_ptr()) as *const u8), (*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).camnoc_name);
 };
                        break '__kf_sw_2;
                    },
                    _ => '__kf_sw_2: {
                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpastop_work\0".as_ptr()) as *const u8), (980 as i32), ((b"Invalid IRQ type: %u\0".as_ptr()) as *const u8), irq_type);
 };
                        break '__kf_sw_2;
                    },
                }
                cam_cpastop_notify_clients(cpas_core, (((&raw mut (irq_data))) as *mut cam_cpas_irq_data), ((0 as i32)) != 0);
                { let __lp = ((&raw mut (*(payload)).irq_status)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!(((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).irq_err).wrapping_offset((i) as isize))).sbm_port)))); *__lp = __nv; __nv };
            }
        }
    }
    atomic_dec((((&raw mut (*(cpas_core)).soc_access_count)) as *mut atomic_t));
    __wake_up((((&raw mut (*(cpas_core)).soc_access_count_wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpastop_work\0".as_ptr()) as *const u8), (992 as i32), ((b"soc_access_count=%d\n\0".as_ptr()) as *const u8), atomic_read((((((&raw mut (*(cpas_core)).soc_access_count)) as *mut atomic_t)) as *const atomic_t)));
 };
}
 };
    if ((*(payload)).irq_status) != 0 {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpastop_work\0".as_ptr()) as *const u8), (996 as i32), ((b"%s IRQ not handled irq_status=0x%x\0".as_ptr()) as *const u8), (*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).camnoc_name, (*(payload)).irq_status);
 };
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((payload) as *const core::ffi::c_void)); } } else { { kvfree(((payload) as *const core::ffi::c_void)); } });
}

// source line 1001
unsafe extern "C" fn cam_cpastop_handle_irq(mut irq_num: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut soc_irq_data: *mut cam_cpas_soc_irq_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_soc_irq_data);
    let mut cpas_hw: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut cpas_core: *mut cam_cpas = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut regbase_idx: i32 = 0 as i32;
    let mut slave_err_irq_idx: i32 = 0 as i32;
    let mut camnoc_idx: i32 = 0 as i32;
    let mut payload: *mut cam_cpas_work_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_work_payload);
    let mut irq_data: cam_cpas_irq_data = core::mem::zeroed::<cam_cpas_irq_data>();
    let mut camnoc_type: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut slave_err: *mut cam_camnoc_irq_slave_err_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_camnoc_irq_slave_err_data);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_done: {
        soc_irq_data = ((data) as *mut cam_cpas_soc_irq_data);
        cpas_hw = (*(soc_irq_data)).cpas_hw;
        cpas_core = (((*(cpas_hw)).core_info) as *mut cam_cpas);
        soc_info = (((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info);
        if (!(atomic_inc_not_zero((((&raw mut (*(cpas_core)).soc_access_count)) as *mut atomic_t)))) {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpastop_handle_irq\0".as_ptr()) as *const u8), (1013 as i32), ((b"CPAS off\0".as_ptr()) as *const u8));
 };
            return (((1 as i32)) as u32);
        }
        camnoc_type = (*(soc_irq_data)).camnoc_type;
        if ((((camnoc_type) < ((0 as u32)))) || (((camnoc_type) >= ((((3 as i32)) as u32))))) {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpastop_handle_irq\0".as_ptr()) as *const u8), (1019 as i32), ((b"Invalid camnoc type: %d\0".as_ptr()) as *const u8), camnoc_type);
 };
            break '__lbl_done;
        }
        camnoc_idx = (((*((((&raw mut (*(cpas_core)).camnoc_info_idx)) as *mut i8)).wrapping_offset((camnoc_type) as isize))) as i32);
        if ((((camnoc_idx) < ((0 as i32)))) || (((camnoc_idx) >= ((((*(cpas_core)).num_valid_camnoc) as i32))))) {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpastop_handle_irq\0".as_ptr()) as *const u8), (1025 as i32), ((b"Invalid camnoc idx: %d\0".as_ptr()) as *const u8), camnoc_idx);
 };
            break '__lbl_done;
        }
        payload = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((64u64), (2080 as u32), ((b"cam_cpastop_handle_irq\0".as_ptr()) as *const u8), (1029 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((64u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (2336 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((64u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (2336 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_cpas_work_payload);
        if (!(!(payload).is_null())) {
            break '__lbl_done;
        }
        regbase_idx = (*((((&raw mut (*(cpas_core)).regbase_index)) as *mut i32)).wrapping_offset(((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).reg_base) as isize));
        (*(payload)).irq_status = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((regbase_idx) as isize))).mem_base) as *mut u8).wrapping_offset((((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).irq_sbm)).sbm_status).offset) as isize) as *mut core::ffi::c_void));
        (*(payload)).camnoc_idx = ((camnoc_idx) as i8);
        { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpastop_handle_irq\0".as_ptr()) as *const u8), (1040 as i32), ((b"IRQ callback of %s irq_status=0x%x\0".as_ptr()) as *const u8), (*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).camnoc_name, (*(payload)).irq_status);
 };
}
 };
        cam_cpastop_reset_irq((*(payload)).irq_status, cpas_hw, camnoc_idx);
        slave_err_irq_idx = (((*((((&raw mut (*(cpas_core)).slave_err_irq_idx)) as *mut u32)).wrapping_offset((camnoc_idx) as isize))) as i32);
        if ((((((*((((&raw mut (*(cpas_core)).slave_err_irq_en)) as *mut bool)).wrapping_offset((camnoc_idx) as isize))) as i32)) != 0) && (((((*(payload)).irq_status) & (((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).irq_err).wrapping_offset((slave_err_irq_idx) as isize))).sbm_port))) != 0)) {
            slave_err = (((&raw mut ((irq_data).u).slave_err)) as *mut cam_camnoc_irq_slave_err_data);
            (irq_data).irq_type = ((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).irq_err).wrapping_offset((slave_err_irq_idx) as isize))).irq_type;
            ((*(slave_err)).errlog0_low).value = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((regbase_idx) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).err_logger)).errlog0_low) as isize) as *mut core::ffi::c_void));
            if ((((__anon_rec_39dffec8ea8a::__bf_get_err_code((((&raw mut (*(slave_err)).errlog0_low)) as *const __anon_rec_39dffec8ea8a))) as i32)) == ((1 as i32))) {
                if (!((*(cpas_core)).smmu_fault_handled)) {
                    cam_cpastop_handle_errlogger(camnoc_idx, cpas_core, soc_info, (((&raw mut ((irq_data).u).slave_err)) as *mut cam_camnoc_irq_slave_err_data));
                    cam_cpastop_notify_clients(cpas_core, (((&raw mut (irq_data))) as *mut cam_cpas_irq_data), ((1 as i32)) != 0);
                }
                (*(cpas_core)).smmu_fault_handled = ((1 as i32)) != 0;
                { let __lp = ((&raw mut (*(payload)).irq_status)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!(((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_idx) as isize)))).irq_err).wrapping_offset((slave_err_irq_idx) as isize))).sbm_port)))); *__lp = __nv; __nv };
                if (!(((*(payload)).irq_status) != 0)) {
                    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((payload) as *const core::ffi::c_void)); } } else { { kvfree(((payload) as *const core::ffi::c_void)); } });
                    break '__lbl_done;
                }
            }
        }
        (*(payload)).hw = cpas_hw;
        {
            {
                __init_work((((&raw mut (*(payload)).work)) as *mut work_struct), (0 as i32));
                (*((((&raw mut (*(payload)).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(payload)).work)) as *mut work_struct))).entry)) as *mut list_head));
                (*((((&raw mut (*(payload)).work)) as *mut work_struct))).func = Some(cam_cpastop_work);
            }
        }
        (*(payload)).workq_scheduled_ts = ktime_get();
        queue_work((*(cpas_core)).work_queue, (((&raw mut (*(payload)).work)) as *mut work_struct));
    } // label: done
    atomic_dec((((&raw mut (*(cpas_core)).soc_access_count)) as *mut atomic_t));
    __wake_up((((&raw mut (*(cpas_core)).soc_access_count_wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return (((1 as i32)) as u32);
    0 as u32
}

// source line 1096
unsafe extern "C" fn cam_cpastop_print_poweron_settings(mut cpas_hw: *mut cam_hw_info) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut reg_base: u32 = 0 as u32;
    let mut cpas_core: *mut cam_cpas = (((*(cpas_hw)).core_info) as *mut cam_cpas);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(cpas_core)).num_valid_camnoc) as i32)))) { break '__kf_loop_1; }
            { cam_print_log((3 as i32), (2 as i32), (3 as i32), ((b"cam_cpastop_print_poweron_settings\0".as_ptr()) as *const u8), (1104 as i32), ((b"QOS settings for %s :\0".as_ptr()) as *const u8), (*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).camnoc_name);
 };
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).specific_size))) { break '__kf_loop_2; }
                    if ((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).specific).wrapping_offset((j) as isize))).enable {
                        { cam_print_log((3 as i32), (2 as i32), (3 as i32), ((b"cam_cpastop_print_poweron_settings\0".as_ptr()) as *const u8), (1110 as i32), ((b"Reading QoS settings port: %d port name: %s\0".as_ptr()) as *const u8), ((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).specific).wrapping_offset((j) as isize))).port_type, ((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).specific).wrapping_offset((j) as isize))).port_name);
 };
                        reg_base = (*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).reg_base;
                        cam_cpas_util_reg_read(cpas_hw, reg_base, (((&raw mut ((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).specific).wrapping_offset((j) as isize))).priority_lut_low)) as *mut cam_cpas_reg));
                        cam_cpas_util_reg_read(cpas_hw, reg_base, (((&raw mut ((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).specific).wrapping_offset((j) as isize))).priority_lut_high)) as *mut cam_cpas_reg));
                        cam_cpas_util_reg_read(cpas_hw, reg_base, (((&raw mut ((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).specific).wrapping_offset((j) as isize))).urgency)) as *mut cam_cpas_reg));
                        cam_cpas_util_reg_read(cpas_hw, reg_base, (((&raw mut ((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).specific).wrapping_offset((j) as isize))).danger_lut)) as *mut cam_cpas_reg));
                        cam_cpas_util_reg_read(cpas_hw, reg_base, (((&raw mut ((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).specific).wrapping_offset((j) as isize))).safe_lut)) as *mut cam_cpas_reg));
                        cam_cpas_util_reg_read(cpas_hw, reg_base, (((&raw mut ((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).specific).wrapping_offset((j) as isize))).ubwc_ctl)) as *mut cam_cpas_reg));
                        cam_cpas_util_reg_read(cpas_hw, reg_base, (((&raw mut ((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).specific).wrapping_offset((j) as isize))).flag_out_set0_low)) as *mut cam_cpas_reg));
                        cam_cpas_util_reg_read(cpas_hw, reg_base, (((&raw mut ((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).specific).wrapping_offset((j) as isize))).dynattr_mainctl)) as *mut cam_cpas_reg));
                        cam_cpas_util_reg_read(cpas_hw, reg_base, (((&raw mut ((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).specific).wrapping_offset((j) as isize))).qosgen_mainctl)) as *mut cam_cpas_reg));
                        cam_cpas_util_reg_read(cpas_hw, reg_base, (((&raw mut ((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).specific).wrapping_offset((j) as isize))).qosgen_shaping_low)) as *mut cam_cpas_reg));
                        cam_cpas_util_reg_read(cpas_hw, reg_base, (((&raw mut ((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).specific).wrapping_offset((j) as isize))).qosgen_shaping_high)) as *mut cam_cpas_reg));
                    }
                }
            }
        }
    }
    return (0 as i32);
}

// source line 1141
unsafe extern "C" fn cam_cpastop_poweron(mut cpas_hw: *mut cam_hw_info) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut errata_wa_list: *mut cam_cpas_hw_errata_wa_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_hw_errata_wa_list);
    let mut errata_wa: *mut cam_cpas_hw_errata_wa = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_hw_errata_wa);
    let mut cpas_core: *mut cam_cpas = (((*(cpas_hw)).core_info) as *mut cam_cpas);
    let mut soc_private: *mut cam_cpas_private_soc = ((((*(cpas_hw)).soc_info).soc_private) as *mut cam_cpas_private_soc);
    let mut errata_enabled: bool = ((0 as i32)) != 0;
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info);
    let mut index: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(cpas_core)).num_valid_camnoc) as i32)))) { break '__kf_loop_1; }
            cam_cpastop_reset_irq((0 as u32), cpas_hw, i);
        }
    }
    if (!((*(soc_private)).enable_secure_qos_update)) {
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(cpas_core)).num_valid_camnoc) as i32)))) { break '__kf_loop_2; }
                { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpastop_poweron\0".as_ptr()) as *const u8), (1159 as i32), ((b"QOS settings for %s :\0".as_ptr()) as *const u8), (*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).camnoc_name);
 };
}
 };
                {
                    j = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < ((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).specific_size))) { break '__kf_loop_3; }
                        if ((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).specific).wrapping_offset((j) as isize))).enable {
                            { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpastop_poweron\0".as_ptr()) as *const u8), (1165 as i32), ((b"Updating QoS settings port: %d prot name: %s\0".as_ptr()) as *const u8), ((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).specific).wrapping_offset((j) as isize))).port_type, ((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).specific).wrapping_offset((j) as isize))).port_name);
 };
}
 };
                            cam_cpas_util_reg_update(cpas_hw, (*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).reg_base, (((&raw mut ((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).specific).wrapping_offset((j) as isize))).priority_lut_low)) as *mut cam_cpas_reg));
                            cam_cpas_util_reg_update(cpas_hw, (*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).reg_base, (((&raw mut ((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).specific).wrapping_offset((j) as isize))).priority_lut_high)) as *mut cam_cpas_reg));
                            cam_cpas_util_reg_update(cpas_hw, (*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).reg_base, (((&raw mut ((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).specific).wrapping_offset((j) as isize))).urgency)) as *mut cam_cpas_reg));
                            cam_cpas_util_reg_update(cpas_hw, (*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).reg_base, (((&raw mut ((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).specific).wrapping_offset((j) as isize))).danger_lut)) as *mut cam_cpas_reg));
                            cam_cpas_util_reg_update(cpas_hw, (*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).reg_base, (((&raw mut ((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).specific).wrapping_offset((j) as isize))).safe_lut)) as *mut cam_cpas_reg));
                            cam_cpas_util_reg_update(cpas_hw, (*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).reg_base, (((&raw mut ((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).specific).wrapping_offset((j) as isize))).ubwc_ctl)) as *mut cam_cpas_reg));
                            cam_cpas_util_reg_update(cpas_hw, (*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).reg_base, (((&raw mut ((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).specific).wrapping_offset((j) as isize))).flag_out_set0_low)) as *mut cam_cpas_reg));
                            cam_cpas_util_reg_update(cpas_hw, (*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).reg_base, (((&raw mut ((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).specific).wrapping_offset((j) as isize))).dynattr_mainctl)) as *mut cam_cpas_reg));
                            cam_cpas_util_reg_update(cpas_hw, (*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).reg_base, (((&raw mut ((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).specific).wrapping_offset((j) as isize))).qosgen_mainctl)) as *mut cam_cpas_reg));
                            cam_cpas_util_reg_update(cpas_hw, (*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).reg_base, (((&raw mut ((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).specific).wrapping_offset((j) as isize))).qosgen_shaping_low)) as *mut cam_cpas_reg));
                            cam_cpas_util_reg_update(cpas_hw, (*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).reg_base, (((&raw mut ((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).specific).wrapping_offset((j) as isize))).qosgen_shaping_high)) as *mut cam_cpas_reg));
                        }
                    }
                }
                if (!(errata_enabled)) {
                    errata_wa_list = (*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).errata_wa_list;
                    if !(errata_wa_list).is_null() {
                        errata_wa = (((&raw mut (*(errata_wa_list)).tcsr_camera_hf_sf_ares_glitch)) as *mut cam_cpas_hw_errata_wa);
                        if (*(errata_wa)).enable {
                            cam_cpastop_scm_write(errata_wa);
                            errata_enabled = ((1 as i32)) != 0;
                        }
                    }
                }
            }
        }
    } else {
        { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpastop_poweron\0".as_ptr()) as *const u8), (1204 as i32), ((b"Updating secure camera static QoS settings\0".as_ptr()) as *const u8));
 };
}
 };
        rc = cam_update_camnoc_qos_settings((0 as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcom_scm_camera_qos));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpastop_poweron\0".as_ptr()) as *const u8), (1207 as i32), ((b"Secure camera static OoS update failed: %d\0".as_ptr()) as *const u8), rc);
 };
            return rc;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpastop_poweron\0".as_ptr()) as *const u8), (1210 as i32), ((b"Updated secure camera static QoS settings\0".as_ptr()) as *const u8));
 };
}
 };
    }
    if (*(cpas_core)).force_core_secure {
        index = (*((((&raw mut (*(cpas_core)).regbase_index)) as *mut i32)).wrapping_offset(((7 as i32)) as isize));
        if ((index) != (((1 as i32)).wrapping_neg())) {
            { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpastop_poweron\0".as_ptr()) as *const u8), (1225 as i32), ((b"Set reg offset: 0x%x value: 0x%x with regbase index: %d for secure\0".as_ptr()) as *const u8), (*((*(cpas_info)).hw_caps_secure_info)).secure_access_ctrl_offset, (*((*(cpas_info)).hw_caps_secure_info)).secure_access_ctrl_value, index);
 };
}
 };
            cam_io_w_mb((*((*(cpas_info)).hw_caps_secure_info)).secure_access_ctrl_value, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((index) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(cpas_info)).hw_caps_secure_info)).secure_access_ctrl_offset) as isize) as *mut core::ffi::c_void));
        } else {
            { cam_print_log((3 as i32), (2 as i32), (2 as i32), ((b"cam_cpastop_poweron\0".as_ptr()) as *const u8), (1232 as i32), ((b"Invalid CPAS secure regbase index: %d\0".as_ptr()) as *const u8), index);
 };
        }
    }
    return (0 as i32);
}

// source line 1239
unsafe extern "C" fn cam_cpastop_poweroff(mut cpas_hw: *mut cam_hw_info) -> i32 {
    let mut cpas_core: *mut cam_cpas = (((*(cpas_hw)).core_info) as *mut cam_cpas);
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info);
    let mut camnoc_index: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut errata_wa_list: *mut cam_cpas_hw_errata_wa_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_hw_errata_wa_list);
    let mut errata_wa: *mut cam_cpas_hw_errata_wa = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_hw_errata_wa);
    errata_wa_list = (*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset(((0 as i32)) as isize)))).errata_wa_list;
    if (!(!(errata_wa_list).is_null())) {
        return (0 as i32);
    }
    if ((*(errata_wa_list)).camnoc_flush_slave_pending_trans).enable {
        errata_wa = (((&raw mut (*(errata_wa_list)).camnoc_flush_slave_pending_trans)) as *mut cam_cpas_hw_errata_wa);
        camnoc_index = (*((((&raw mut (*(cpas_core)).regbase_index)) as *mut i32)).wrapping_offset(((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset(((0 as i32)) as isize)))).reg_base) as isize));
        rc = cam_io_poll_value_wmask((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((camnoc_index) as isize))).mem_base) as *mut u8).wrapping_offset(((((*(errata_wa)).data).reg_info).offset) as isize) as *mut core::ffi::c_void), (((*(errata_wa)).data).reg_info).value, (((*(errata_wa)).data).reg_info).mask, (((5 as i32)) as u32), (((200 as i32)) as u64), (((250 as i32)) as u64));
        if (rc) != 0 {
            { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpastop_poweroff\0".as_ptr()) as *const u8), (1264 as i32), ((b"camnoc flush slave pending trans failed\0".as_ptr()) as *const u8));
 };
}
 };
            rc = (0 as i32);
        }
    }
    return rc;
}

// source line 1273
unsafe extern "C" fn cam_cpastop_qchannel_handshake(mut cpas_hw: *mut cam_hw_info, mut power_on: bool, mut force: bool) -> i32 {
    let mut cpas_core: *mut cam_cpas = (((*(cpas_hw)).core_info) as *mut cam_cpas);
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info);
    let mut reg_indx: i32 = (*((((&raw mut (*(cpas_core)).regbase_index)) as *mut i32)).wrapping_offset(((0 as i32)) as isize));
    let mut mask: u32 = (0 as u32);
    let mut wait_data: u32 = 0 as u32;
    let mut qchannel_status: u32 = 0 as u32;
    let mut qbusy: u32 = 0 as u32;
    let mut rc: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut soc_private: *mut cam_cpas_private_soc = ((((*(cpas_hw)).soc_info).soc_private) as *mut cam_cpas_private_soc);
    let mut errata_wa_list: *mut cam_cpas_hw_errata_wa_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_hw_errata_wa_list);
    let mut icp_clk_enabled: bool = ((0 as i32)) != 0;
    let mut __loc_qchannel_info: *mut cam_cpas_camnoc_qchannel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_camnoc_qchannel);
    let mut busy_mask: u32 = 0 as u32;
    if ((reg_indx) == (((1 as i32)).wrapping_neg())) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(cpas_info)).num_qchannel) as i32)))) { break '__kf_loop_1; }
            __loc_qchannel_info = (*((((&raw mut (*(cpas_info)).qchannel_info)) as *mut *mut cam_cpas_camnoc_qchannel)).wrapping_offset((i) as isize));
            if (!(icp_clk_enabled)) {
                errata_wa_list = (*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).errata_wa_list;
                if ((!(errata_wa_list).is_null()) && ((((((*(errata_wa_list)).enable_icp_clk_for_qchannel).enable) as i32)) != 0)) {
                    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpastop_qchannel_handshake\0".as_ptr()) as *const u8), (1298 as i32), ((b"Enabling ICP clk for qchannel handshake\0".as_ptr()) as *const u8));
 };
}
 };
                    if (((*(soc_private)).icp_clk_index) == (((1 as i32)).wrapping_neg())) {
                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpastop_qchannel_handshake\0".as_ptr()) as *const u8), (1302 as i32), ((b"ICP clock not added as optional clk, qchannel handshake will fail\0".as_ptr()) as *const u8));
 };
                    } else {
                        rc = cam_soc_util_clk_enable(soc_info, ((1 as i32)).wrapping_neg(), ((1 as i32)) != 0, (*(soc_private)).icp_clk_index, ((1 as i32)).wrapping_neg());
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpastop_qchannel_handshake\0".as_ptr()) as *const u8), (1309 as i32), ((b"Error enable icp clk failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
                        } else {
                            icp_clk_enabled = ((1 as i32)) != 0;
                        }
                    }
                }
            }
            if power_on {
                if force {
                    cam_io_w_mb((((1 as i32)) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((reg_indx) as isize))).mem_base) as *mut u8).wrapping_offset(((*(__loc_qchannel_info)).qchannel_ctrl) as isize) as *mut core::ffi::c_void));
                    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpastop_qchannel_handshake\0".as_ptr()) as *const u8), (1322 as i32), ((b"Force qchannel on for %s\0".as_ptr()) as *const u8), (*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).camnoc_name);
 };
}
 };
                }
                mask = (((1 as u64)) as u32);
                wait_data = (((1 as i32)) as u32);
            } else {
                if force {
                    cam_io_w_mb((((1 as i32)) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((reg_indx) as isize))).mem_base) as *mut u8).wrapping_offset(((*(__loc_qchannel_info)).qchannel_ctrl) as isize) as *mut core::ffi::c_void));
                    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpastop_qchannel_handshake\0".as_ptr()) as *const u8), (1333 as i32), ((b"Force qchannel on for %s now sleep for 1us\0".as_ptr()) as *const u8), (*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).camnoc_name);
 };
}
 };
                    usleep_range((((1 as i32)) as u64), (((2 as i32)) as u64));
                }
                cam_io_w_mb((0 as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((reg_indx) as isize))).mem_base) as *mut u8).wrapping_offset(((*(__loc_qchannel_info)).qchannel_ctrl) as isize) as *mut core::ffi::c_void));
                mask = (((1 as u64)) as u32);
                wait_data = (0 as u32);
            }
            busy_mask = (((1 as u64)) as u32);
            rc = cam_io_poll_value_wmask((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((reg_indx) as isize))).mem_base) as *mut u8).wrapping_offset(((*(__loc_qchannel_info)).qchannel_status) as isize) as *mut core::ffi::c_void), wait_data, mask, (((5 as i32)) as u32), (((200 as i32)) as u64), (((250 as i32)) as u64));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpastop_qchannel_handshake\0".as_ptr()) as *const u8), (1354 as i32), ((b"CPAS_%s %s idle sequence failed, qstat 0x%x\0".as_ptr()) as *const u8), (if (((power_on) as i32)) != 0 { ((b"START\0".as_ptr()) as *mut u8) } else { ((b"STOP\0".as_ptr()) as *mut u8) }), (*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).camnoc_name, cam_io_r((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((reg_indx) as isize))).mem_base) as *mut u8).wrapping_offset(((*(__loc_qchannel_info)).qchannel_status) as isize) as *mut core::ffi::c_void)));
 };
                ret = rc;
            }
            qchannel_status = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((reg_indx) as isize))).mem_base) as *mut u8).wrapping_offset(((*(__loc_qchannel_info)).qchannel_status) as isize) as *mut core::ffi::c_void));
            { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpastop_qchannel_handshake\0".as_ptr()) as *const u8), (1364 as i32), ((b"CPAS_%s %s : qchannel status 0x%x\0".as_ptr()) as *const u8), (if (((power_on) as i32)) != 0 { ((b"START\0".as_ptr()) as *mut u8) } else { ((b"STOP\0".as_ptr()) as *mut u8) }), (*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).camnoc_name, qchannel_status);
 };
}
 };
            qbusy = ((qchannel_status) & (busy_mask));
            if (((!(power_on))) && ((qbusy) != 0)) {
                ret = ((16 as i32)).wrapping_neg();
            } else {
                if (((((power_on) as i32)) != 0) && ((!((qbusy) != 0)))) {
                    ret = ((11 as i32)).wrapping_neg();
                }
            }
        }
    }
    if icp_clk_enabled {
        rc = cam_soc_util_clk_disable(soc_info, ((1 as i32)).wrapping_neg(), ((1 as i32)) != 0, (*(soc_private)).icp_clk_index);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpastop_qchannel_handshake\0".as_ptr()) as *const u8), (1377 as i32), ((b"Error disable icp clk failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
        }
    }
    return ret;
}

// source line 1383
unsafe extern "C" fn cam_cpastop_set_up_camnoc_info(mut cpas_core: *mut cam_cpas, mut alloc_camnoc: *mut *mut cam_camnoc_info) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut camnoc_cnt: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
            if !((*(alloc_camnoc).wrapping_offset((i) as isize))).is_null() {
                (*((*(alloc_camnoc).wrapping_offset((i) as isize)))).camnoc_name = cam_cpastop_get_camnoc_name(((i) as u32));
                (*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_cnt) as isize)) = (*(alloc_camnoc).wrapping_offset((i) as isize));
                (*((((&raw mut (*(cpas_core)).camnoc_info)) as *mut *mut core::ffi::c_void)).wrapping_offset((camnoc_cnt) as isize)) = (((*(alloc_camnoc).wrapping_offset((i) as isize))) as *mut core::ffi::c_void);
                (*((((&raw mut (*(cpas_core)).camnoc_info_idx)) as *mut i8)).wrapping_offset((i) as isize)) = ((camnoc_cnt) as i8);
                match ((i) as i128) {
                    0 => '__kf_sw_2: {
                        (*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_cnt) as isize)))).reg_base = (((1 as i32)) as u32);
                        break '__kf_sw_2;
                    },
                    1 => '__kf_sw_2: {
                        (*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_cnt) as isize)))).reg_base = (((5 as i32)) as u32);
                        break '__kf_sw_2;
                    },
                    2 => '__kf_sw_2: {
                        (*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_cnt) as isize)))).reg_base = (((6 as i32)) as u32);
                        break '__kf_sw_2;
                    },
                    _ => '__kf_sw_2: {
                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpastop_set_up_camnoc_info\0".as_ptr()) as *const u8), (1406 as i32), ((b"Invalid camnoc type %u\0".as_ptr()) as *const u8), i);
 };
                        return ((22 as i32)).wrapping_neg();
                    },
                }
                if (((*((((&raw mut (*(cpas_core)).regbase_index)) as *mut i32)).wrapping_offset(((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((camnoc_cnt) as isize)))).reg_base) as isize))) == (((1 as i32)).wrapping_neg())) {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpastop_set_up_camnoc_info\0".as_ptr()) as *const u8), (1413 as i32), ((b"Regbase not set up for %s\0".as_ptr()) as *const u8), (*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).camnoc_name);
 };
                    return ((22 as i32)).wrapping_neg();
                }
                { let __old = camnoc_cnt; let __nv = (__old).wrapping_add(1); camnoc_cnt = __nv; __old };
            } else {
                (*((((&raw mut (*(cpas_core)).camnoc_info_idx)) as *mut i8)).wrapping_offset((i) as isize)) = ((((1 as i32)).wrapping_neg()) as i8);
            }
        }
    }
    if ((camnoc_cnt) == ((0 as i32))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpastop_set_up_camnoc_info\0".as_ptr()) as *const u8), (1423 as i32), ((b"No available camnoc header for binding\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((*(cpas_info)).num_qchannel) as i32)) != 0) && ((((((*(cpas_info)).num_qchannel) as i32)) != (camnoc_cnt)))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpastop_set_up_camnoc_info\0".as_ptr()) as *const u8), (1429 as i32), ((b"Invalid number of qchannel: %u number of camnoc: %u\0".as_ptr()) as *const u8), (((*(cpas_info)).num_qchannel) as i32), camnoc_cnt);
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(cpas_core)).num_valid_camnoc = ((camnoc_cnt) as u8);
    if (((((*((((&raw mut (*(cpas_core)).camnoc_info_idx)) as *mut i8)).wrapping_offset(((0 as i32)) as isize))) as i32)) >= ((0 as i32))) {
        (*(cpas_core)).camnoc_rt_idx = (*((((&raw mut (*(cpas_core)).camnoc_info_idx)) as *mut i8)).wrapping_offset(((0 as i32)) as isize));
    } else {
        if (((((*((((&raw mut (*(cpas_core)).camnoc_info_idx)) as *mut i8)).wrapping_offset(((1 as i32)) as isize))) as i32)) >= ((0 as i32))) {
            (*(cpas_core)).camnoc_rt_idx = (*((((&raw mut (*(cpas_core)).camnoc_info_idx)) as *mut i8)).wrapping_offset(((1 as i32)) as isize));
        } else {
            (*(cpas_core)).camnoc_rt_idx = ((((1 as i32)).wrapping_neg()) as i8);
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpastop_set_up_camnoc_info\0".as_ptr()) as *const u8), (1441 as i32), ((b"No CAMNOC RT idx found\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(cpas_core)).num_valid_camnoc) as i32)))) { break '__kf_loop_3; }
            {
                j = (0 as i32);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).irq_err_size))) { break '__kf_loop_4; }
                    if ((((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).irq_err).wrapping_offset((j) as isize))).irq_type) == ((0 as u32))) {
                        if ((*((*((*((((&raw mut (camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset((i) as isize)))).irq_err).wrapping_offset((j) as isize))).enable {
                            (*((((&raw mut (*(cpas_core)).slave_err_irq_en)) as *mut bool)).wrapping_offset((i) as isize)) = ((1 as i32)) != 0;
                            (*((((&raw mut (*(cpas_core)).slave_err_irq_idx)) as *mut u32)).wrapping_offset((i) as isize)) = ((j) as u32);
                            break '__kf_loop_4;
                        }
                    }
                }
            }
        }
    }
    return (0 as i32);
}

// source line 1462
unsafe extern "C" fn cam_cpastop_get_hw_capability(mut cpas_hw: *mut cam_hw_info) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut reg_idx: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut cpas_core: *mut cam_cpas = (((*(cpas_hw)).core_info) as *mut cam_cpas);
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info);
    let mut hw_caps_info: *mut cam_cpas_hw_cap_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_hw_cap_info);
    let mut hw_caps: *mut cam_cpas_hw_caps = (((&raw mut (*(cpas_core)).hw_caps)) as *mut cam_cpas_hw_caps);
    hw_caps_info = (((&raw mut (*(cpas_info)).hw_caps_info)) as *mut cam_cpas_hw_cap_info);
    reg_idx = (*((((&raw mut (*(cpas_core)).regbase_index)) as *mut i32)).wrapping_offset(((0 as i32)) as isize));
    if (((!(((*(hw_caps_info)).num_caps_registers) != 0))) || ((((*(hw_caps_info)).num_caps_registers) > ((((2 as i32)) as u32))))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpastop_get_hw_capability\0".as_ptr()) as *const u8), (1478 as i32), ((b"Invalid number of populated caps registers: %u\0".as_ptr()) as *const u8), (*(hw_caps_info)).num_caps_registers);
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(hw_caps)).num_capability_reg = (*(hw_caps_info)).num_caps_registers;
    if (!(cam_vmrm_no_register_read_on_bind())) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(hw_caps_info)).num_caps_registers))) { break '__kf_loop_1; }
                (*((((&raw mut (*(hw_caps)).camera_capability)) as *mut u32)).wrapping_offset((i) as isize)) = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((reg_idx) as isize))).mem_base) as *mut u8).wrapping_offset(((*((((&raw mut (*(hw_caps_info)).hw_caps_offsets)) as *mut u32)).wrapping_offset((i) as isize))) as isize) as *mut core::ffi::c_void));
                { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpastop_get_hw_capability\0".as_ptr()) as *const u8), (1490 as i32), ((b"camera_caps_%d = 0x%x\0".as_ptr()) as *const u8), i, (*((((&raw mut (*(hw_caps)).camera_capability)) as *mut u32)).wrapping_offset((i) as isize)));
 };
}
 };
            }
        }
    } else {
        if (((*(hw_caps_info)).num_caps_registers) > ((0 as u32))) {
            rc = of_property_read_u32_array(((((*((*(soc_info)).pdev)).dev).of_node) as *const device_node), ((b"camera-capability\0".as_ptr()) as *const u8), (((&raw mut (*(hw_caps)).camera_capability)) as *mut u32), (((*(hw_caps_info)).num_caps_registers) as u64));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpastop_get_hw_capability\0".as_ptr()) as *const u8), (1498 as i32), ((b"no camera capability\0".as_ptr()) as *const u8));
 };
                return rc;
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(hw_caps_info)).num_caps_registers))) { break '__kf_loop_2; }
                { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpastop_get_hw_capability\0".as_ptr()) as *const u8), (1504 as i32), ((b"camera_caps_%d = 0x%x\0".as_ptr()) as *const u8), i, (*((((&raw mut (*(hw_caps)).camera_capability)) as *mut u32)).wrapping_offset((i) as isize)));
 };
}
 };
            }
        }
    }
    return (0 as i32);
}

// source line 1511
unsafe extern "C" fn cam_cpastop_set_tpg_mux_sel(mut cpas_hw: *mut cam_hw_info, mut tpg_mux: u32) -> i32 {
    let mut cpas_core: *mut cam_cpas = (((*(cpas_hw)).core_info) as *mut cam_cpas);
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info);
    let mut reg_cpas_top: i32 = 0 as i32;
    let mut curr_tpg_mux: u32 = (0 as u32);
    reg_cpas_top = (*((((&raw mut (*(cpas_core)).regbase_index)) as *mut i32)).wrapping_offset(((0 as i32)) as isize));
    if ((cpas_top_info) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_top_regs))) {
        return (0 as i32);
    }
    if (!((*(cpas_top_info)).tpg_mux_sel_enabled)) {
        return (0 as i32);
    }
    curr_tpg_mux = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((reg_cpas_top) as isize))).mem_base) as *mut u8).wrapping_offset(((*(cpas_top_info)).tpg_mux_sel) as isize) as *mut core::ffi::c_void));
    curr_tpg_mux = ((curr_tpg_mux) | ((((((((1 as i32)) << ((tpg_mux) as u32))) << (((*(cpas_top_info)).tpg_mux_sel_shift) as u32))) as u32)));
    cam_io_w_mb(curr_tpg_mux, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((reg_cpas_top) as isize))).mem_base) as *mut u8).wrapping_offset(((*(cpas_top_info)).tpg_mux_sel) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpastop_set_tpg_mux_sel\0".as_ptr()) as *const u8), (1533 as i32), ((b"SET TPG MUX to 0x%x\0".as_ptr()) as *const u8), curr_tpg_mux);
 };
}
 };
    return (0 as i32);
}

// source line 1538
unsafe extern "C" fn cam_cpastop_handle_reset_res_control(mut cpas_hw: *mut cam_hw_info) -> i32 {
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info);
    let mut rc: i32 = (0 as i32);
    match (((*(soc_info)).hw_version) as i128) {
        9896208 => '__kf_sw_1: {
            rc = cam_soc_util_reset_control(soc_info);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_cpastop_handle_reset_res_control\0".as_ptr()) as *const u8), (1547 as i32), ((b"resource control assert/de-assert failed\0".as_ptr()) as *const u8));
 };
                return rc;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 1558
unsafe extern "C" fn cam_cpastop_init_hw_version(mut cpas_hw: *mut cam_hw_info, mut hw_caps: *mut cam_cpas_hw_caps) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info);
    let mut cpas_core: *mut cam_cpas = (((*(cpas_hw)).core_info) as *mut cam_cpas);
    let mut cesta_info: *mut cam_cpas_cesta_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_cesta_info);
    let mut alloc_camnoc_info: [*mut cam_camnoc_info; 3] = { let mut __init: [*mut cam_camnoc_info; 3] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_camnoc_info);
__init };
    qchannel_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_camnoc_qchannel);
    cpas_top_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_top_regs);
    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpastop_init_hw_version\0".as_ptr()) as *const u8), (1578 as i32), ((b"hw_version=0x%x Camera Version %d.%d.%d, cpas version %d.%d.%d\0".as_ptr()) as *const u8), (*(soc_info)).hw_version, ((*(hw_caps)).camera_version).major, ((*(hw_caps)).camera_version).minor, ((*(hw_caps)).camera_version).incr, ((*(hw_caps)).cpas_version).major, ((*(hw_caps)).cpas_version).minor, ((*(hw_caps)).cpas_version).incr);
 };
}
 };
    match (((*(soc_info)).hw_version) as i128) {
        9916672 => '__kf_sw_1: {
            (*((((&raw mut (alloc_camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset(((1 as i32)) as isize)) = (((&raw mut (cam975_cpas100_camnoc_info_rt))) as *mut cam_camnoc_info);
            (*((((&raw mut (alloc_camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset(((2 as i32)) as isize)) = (((&raw mut (cam975_cpas100_camnoc_info_nrt))) as *mut cam_camnoc_info);
            cpas_info = (((&raw mut (cam975_cpas100_cpas_info))) as *mut cam_cpas_info);
            cesta_info = (((&raw mut (cam_v975_cesta_info))) as *mut cam_cpas_cesta_info);
            break '__kf_sw_1;
        },
        9896208 => '__kf_sw_1: {
            (*((((&raw mut (alloc_camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset(((1 as i32)) as isize)) = (((&raw mut (cam970_cpas110_camnoc_info_rt))) as *mut cam_camnoc_info);
            (*((((&raw mut (alloc_camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset(((2 as i32)) as isize)) = (((&raw mut (cam970_cpas110_camnoc_info_nrt))) as *mut cam_camnoc_info);
            cpas_info = (((&raw mut (cam970_cpas110_cpas_info))) as *mut cam_cpas_info);
            break '__kf_sw_1;
        },
        9961728 => '__kf_sw_1: {
            (*((((&raw mut (alloc_camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset(((1 as i32)) as isize)) = (((&raw mut (cam980_cpas100_camnoc_info_rt))) as *mut cam_camnoc_info);
            (*((((&raw mut (alloc_camnoc_info))) as *mut *mut cam_camnoc_info)).wrapping_offset(((2 as i32)) as isize)) = (((&raw mut (cam980_cpas100_camnoc_info_nrt))) as *mut cam_camnoc_info);
            cpas_info = (((&raw mut (cam980_cpas100_cpas_info))) as *mut cam_cpas_info);
            cesta_info = (((&raw mut (cam_v980_cesta_info))) as *mut cam_cpas_cesta_info);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpastop_init_hw_version\0".as_ptr()) as *const u8), (1736 as i32), ((b"Camera Version not supported %d.%d.%d\0".as_ptr()) as *const u8), ((*(hw_caps)).camera_version).major, ((*(hw_caps)).camera_version).minor, ((*(hw_caps)).camera_version).incr);
 };
            return ((22 as i32)).wrapping_neg();
        },
    }
    (*(cpas_core)).cesta_info = ((cesta_info) as *mut core::ffi::c_void);
    (*(cpas_core)).cam_subpart_info = (*(cpas_info)).subpart_info;
    rc = cam_cpastop_set_up_camnoc_info(cpas_core, (((&raw mut (alloc_camnoc_info))) as *mut *mut cam_camnoc_info));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpastop_init_hw_version\0".as_ptr()) as *const u8), (1745 as i32), ((b"Failed to set up camnoc info rc=%d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    rc = cam_cpastop_get_hw_capability(cpas_hw);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpastop_init_hw_version\0".as_ptr()) as *const u8), (1751 as i32), ((b"Failed to get titan hw capability rc=%d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    return rc;
}

// source line 1758
unsafe extern "C" fn cam_cpastop_setup_qos_settings(mut cpas_hw: *mut cam_hw_info, mut selection_mask: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info);
    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpastop_setup_qos_settings\0".as_ptr()) as *const u8), (1767 as i32), ((b"QoS selection : hw_version=0x%x selection_mask 0x%x\0".as_ptr()) as *const u8), (*(soc_info)).hw_version, selection_mask);
 };
}
 };
    match (((*(soc_info)).hw_version) as i128) {
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (2 as i32), (2 as i32), ((b"cam_cpastop_setup_qos_settings\0".as_ptr()) as *const u8), (1795 as i32), ((b"QoS selection not supported for 0x%x\0".as_ptr()) as *const u8), (*(soc_info)).hw_version);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 1803
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpastop_get_internal_ops(mut internal_ops: *mut cam_cpas_internal_ops) -> i32 {
    if (!(!(internal_ops).is_null())) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpastop_get_internal_ops\0".as_ptr()) as *const u8), (1806 as i32), ((b"invalid NULL param\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(internal_ops)).get_hw_info = Some(cam_cpastop_get_hw_info);
    (*(internal_ops)).init_hw_version = Some(cam_cpastop_init_hw_version);
    (*(internal_ops)).handle_irq = Some(cam_cpastop_handle_irq);
    (*(internal_ops)).setup_regbase = Some(cam_cpastop_setup_regbase_indices);
    (*(internal_ops)).power_on = Some(cam_cpastop_poweron);
    (*(internal_ops)).power_off = Some(cam_cpastop_poweroff);
    (*(internal_ops)).setup_qos_settings = Some(cam_cpastop_setup_qos_settings);
    (*(internal_ops)).print_poweron_settings = Some(cam_cpastop_print_poweron_settings);
    (*(internal_ops)).qchannel_handshake = Some(cam_cpastop_qchannel_handshake);
    (*(internal_ops)).set_tpg_mux_sel = Some(cam_cpastop_set_tpg_mux_sel);
    (*(internal_ops)).handle_reset_res_control = Some(cam_cpastop_handle_reset_res_control);
    return (0 as i32);
}

