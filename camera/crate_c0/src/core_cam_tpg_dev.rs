// ===========================================================================
// LAYER 1: Module Core Logic — cam_tpg_dev
// Source: qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_tpg/cam_tpg_dev.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_camera_c0_t114_init_completion"]
    fn init_completion(x: *mut completion);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    #[unsafe(no_mangle)]
    pub static mut tpg_hw_v_1_0_ops: tpg_hw_ops = unsafe { { let mut __init: tpg_hw_ops = core::mem::zeroed();
__init.start = Some(tpg_hw_v_1_0_start);
__init.stop = Some(tpg_hw_v_1_0_stop);
__init.init = Some(tpg_hw_v_1_0_init);
__init } };
    #[unsafe(no_mangle)]
    pub static mut tpg_v_1_0_hw_info: tpg_hw_info = unsafe { { let mut __init: tpg_hw_info = core::mem::zeroed();
__init.version = (((268435456 as i32)) as u32);
__init.max_vc_channels = (((2 as i32)) as u32);
__init.max_dt_channels_per_vc = (((4 as i32)) as u32);
__init.ops = (((&raw mut (tpg_hw_v_1_0_ops))) as *mut tpg_hw_ops);
__init } };
    #[unsafe(no_mangle)]
    pub static mut tpg_hw_v_1_2_ops: tpg_hw_ops = unsafe { { let mut __init: tpg_hw_ops = core::mem::zeroed();
__init.start = Some(tpg_hw_v_1_2_start);
__init.stop = Some(tpg_hw_v_1_2_stop);
__init.init = Some(tpg_hw_v_1_2_init);
__init.process_cmd = Some(tpg_hw_v_1_2_process_cmd);
__init.dump_status = Some(tpg_hw_v_1_2_dump_status);
__init } };
    #[unsafe(no_mangle)]
    pub static mut tpg_v_1_2_hw_info: tpg_hw_info = unsafe { { let mut __init: tpg_hw_info = core::mem::zeroed();
__init.version = (((268435458 as i32)) as u32);
__init.max_vc_channels = (((1 as i32)) as u32);
__init.max_dt_channels_per_vc = (((1 as i32)) as u32);
__init.ops = (((&raw mut (tpg_hw_v_1_2_ops))) as *mut tpg_hw_ops);
__init } };
    #[unsafe(no_mangle)]
    pub static mut tpg_hw_v_1_3_ops: tpg_hw_ops = unsafe { { let mut __init: tpg_hw_ops = core::mem::zeroed();
__init.start = Some(tpg_hw_v_1_3_start);
__init.stop = Some(tpg_hw_v_1_3_stop);
__init.init = Some(tpg_hw_v_1_3_init);
__init.process_cmd = Some(tpg_hw_v_1_3_process_cmd);
__init.dump_status = Some(tpg_hw_v_1_3_dump_status);
__init.write_settings = Some(tpg_hw_write_settings);
__init } };
    pub static mut cam_tpg103_reg: cam_tpg_ver_1_3_reg_offset = unsafe { { let mut __init: cam_tpg_ver_1_3_reg_offset = core::mem::zeroed();
__init.tpg_hw_version = (0 as u32);
__init.tpg_hw_status = (((4 as i32)) as u32);
__init.tpg_ctrl = (((100 as i32)) as u32);
__init.tpg_vc0_cfg0 = (((104 as i32)) as u32);
__init.tpg_vc0_lfsr_seed = (((108 as i32)) as u32);
__init.tpg_vc0_hbi_cfg = (((112 as i32)) as u32);
__init.tpg_vc0_vbi_cfg = (((116 as i32)) as u32);
__init.tpg_vc0_color_bar_cfg = (((120 as i32)) as u32);
__init.tpg_vc0_dt_0_cfg_0 = (((124 as i32)) as u32);
__init.tpg_vc0_dt_0_cfg_1 = (((128 as i32)) as u32);
__init.tpg_vc0_dt_0_cfg_2 = (((132 as i32)) as u32);
__init.tpg_vc0_dt_1_cfg_0 = (((136 as i32)) as u32);
__init.tpg_vc0_dt_1_cfg_1 = (((140 as i32)) as u32);
__init.tpg_vc0_dt_1_cfg_2 = (((144 as i32)) as u32);
__init.tpg_vc0_dt_2_cfg_0 = (((148 as i32)) as u32);
__init.tpg_vc0_dt_2_cfg_1 = (((152 as i32)) as u32);
__init.tpg_vc0_dt_2_cfg_2 = (((156 as i32)) as u32);
__init.tpg_vc0_dt_3_cfg_0 = (((160 as i32)) as u32);
__init.tpg_vc0_dt_3_cfg_1 = (((164 as i32)) as u32);
__init.tpg_vc0_dt_3_cfg_2 = (((168 as i32)) as u32);
__init.tpg_vc1_cfg0 = (((200 as i32)) as u32);
__init.tpg_vc1_lfsr_seed = (((204 as i32)) as u32);
__init.tpg_vc1_hbi_cfg = (((208 as i32)) as u32);
__init.tpg_vc1_vbi_cfg = (((212 as i32)) as u32);
__init.tpg_vc1_color_bar_cfg = (((216 as i32)) as u32);
__init.tpg_vc1_dt_0_cfg_0 = (((220 as i32)) as u32);
__init.tpg_vc1_dt_0_cfg_1 = (((224 as i32)) as u32);
__init.tpg_vc1_dt_0_cfg_2 = (((228 as i32)) as u32);
__init.tpg_vc1_dt_1_cfg_0 = (((232 as i32)) as u32);
__init.tpg_vc1_dt_1_cfg_1 = (((236 as i32)) as u32);
__init.tpg_vc1_dt_1_cfg_2 = (((240 as i32)) as u32);
__init.tpg_vc1_dt_2_cfg_0 = (((244 as i32)) as u32);
__init.tpg_vc1_dt_2_cfg_1 = (((248 as i32)) as u32);
__init.tpg_vc1_dt_2_cfg_2 = (((252 as i32)) as u32);
__init.tpg_vc1_dt_3_cfg_0 = (((256 as i32)) as u32);
__init.tpg_vc1_dt_3_cfg_1 = (((260 as i32)) as u32);
__init.tpg_vc1_dt_3_cfg_2 = (((264 as i32)) as u32);
__init.tpg_vc2_cfg0 = (((296 as i32)) as u32);
__init.tpg_vc2_lfsr_seed = (((300 as i32)) as u32);
__init.tpg_vc2_hbi_cfg = (((304 as i32)) as u32);
__init.tpg_vc2_vbi_cfg = (((308 as i32)) as u32);
__init.tpg_vc2_color_bar_cfg = (((312 as i32)) as u32);
__init.tpg_vc2_dt_0_cfg_0 = (((316 as i32)) as u32);
__init.tpg_vc2_dt_0_cfg_1 = (((320 as i32)) as u32);
__init.tpg_vc2_dt_0_cfg_2 = (((324 as i32)) as u32);
__init.tpg_vc2_dt_1_cfg_0 = (((328 as i32)) as u32);
__init.tpg_vc2_dt_1_cfg_1 = (((332 as i32)) as u32);
__init.tpg_vc2_dt_1_cfg_2 = (((336 as i32)) as u32);
__init.tpg_vc2_dt_2_cfg_0 = (((340 as i32)) as u32);
__init.tpg_vc2_dt_2_cfg_1 = (((344 as i32)) as u32);
__init.tpg_vc2_dt_2_cfg_2 = (((348 as i32)) as u32);
__init.tpg_vc2_dt_3_cfg_0 = (((352 as i32)) as u32);
__init.tpg_vc2_dt_3_cfg_1 = (((356 as i32)) as u32);
__init.tpg_vc2_dt_3_cfg_2 = (((360 as i32)) as u32);
__init.tpg_vc3_cfg0 = (((392 as i32)) as u32);
__init.tpg_vc3_lfsr_seed = (((396 as i32)) as u32);
__init.tpg_vc3_hbi_cfg = (((400 as i32)) as u32);
__init.tpg_vc3_vbi_cfg = (((404 as i32)) as u32);
__init.tpg_vc3_color_bar_cfg = (((408 as i32)) as u32);
__init.tpg_vc3_dt_0_cfg_0 = (((412 as i32)) as u32);
__init.tpg_vc3_dt_0_cfg_1 = (((416 as i32)) as u32);
__init.tpg_vc3_dt_0_cfg_2 = (((420 as i32)) as u32);
__init.tpg_vc3_dt_1_cfg_0 = (((424 as i32)) as u32);
__init.tpg_vc3_dt_1_cfg_1 = (((428 as i32)) as u32);
__init.tpg_vc3_dt_1_cfg_2 = (((432 as i32)) as u32);
__init.tpg_vc3_dt_2_cfg_0 = (((436 as i32)) as u32);
__init.tpg_vc3_dt_2_cfg_1 = (((440 as i32)) as u32);
__init.tpg_vc3_dt_2_cfg_2 = (((444 as i32)) as u32);
__init.tpg_vc3_dt_3_cfg_0 = (((448 as i32)) as u32);
__init.tpg_vc3_dt_3_cfg_1 = (((452 as i32)) as u32);
__init.tpg_vc3_dt_3_cfg_2 = (((456 as i32)) as u32);
__init.tpg_throttle = (((460 as i32)) as u32);
__init.tpg_top_irq_status = (((480 as i32)) as u32);
__init.tpg_top_irq_mask = (((484 as i32)) as u32);
__init.tpg_top_irq_clear = (((488 as i32)) as u32);
__init.tpg_top_irq_set = (((492 as i32)) as u32);
__init.tpg_top_irq_cmd = (((496 as i32)) as u32);
__init.tpg_top_clear = (((500 as i32)) as u32);
__init.tpg_test_bus_crtl = (((504 as i32)) as u32);
__init.tpg_spare = (((508 as i32)) as u32);
__init.major_version = (((2 as i32)) as u32);
__init.minor_version = (0 as u32);
__init.version_incr = (0 as u32);
__init.tpg_en_shift_val = (0 as u32);
__init.tpg_cphy_dphy_sel_shift_val = (((3 as i32)) as u32);
__init.tpg_num_active_lanes_shift = (((4 as i32)) as u32);
__init.tpg_fe_pkt_en_shift = (((2 as i32)) as u32);
__init.tpg_fs_pkt_en_shift = (((1 as i32)) as u32);
__init.tpg_line_interleaving_mode_shift = (((10 as i32)) as u32);
__init.tpg_num_frames_shift_val = (((16 as i32)) as u32);
__init.tpg_num_dts_shift_val = (((8 as i32)) as u32);
__init.tpg_v_blank_cnt_shift = (((12 as i32)) as u32);
__init.tpg_dt_encode_format_shift = (((20 as i32)) as u32);
__init.tpg_payload_mode_color = (((8 as i32)) as u32);
__init.tpg_split_en_shift = (((4 as i32)) as u32);
__init.top_mux_reg_offset = (((28 as i32)) as u32);
__init.tpg_vc_dt_pattern_id_shift = (((6 as i32)) as u32);
__init.tpg_num_active_vcs_shift = (((30 as i32)) as u32);
__init.tpg_color_bar_qcfa_en_shift = (((3 as i32)) as u32);
__init.tpg_color_bar_qcfa_rotate_period_shift = (((8 as i32)) as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut tpg_v_1_3_hw_info: tpg_hw_info = unsafe { { let mut __init: tpg_hw_info = core::mem::zeroed();
__init.version = (((268435459 as i32)) as u32);
__init.max_vc_channels = (((4 as i32)) as u32);
__init.max_dt_channels_per_vc = (((4 as i32)) as u32);
__init.ops = (((&raw mut (tpg_hw_v_1_3_ops))) as *mut tpg_hw_ops);
__init.hw_data = (((((&raw mut (cam_tpg103_reg))) as *mut cam_tpg_ver_1_3_reg_offset)) as *mut core::ffi::c_void);
__init.layer_init = Some(tpg_1_3_layer_init);
__init.xcfa_debug = ((1 as i32)).wrapping_neg();
__init.shdr_overlap = ((1 as i32)).wrapping_neg();
__init.shdr_offset_num_batch = (0 as i32);
__init.shdr_line_offset0 = (108 as i32);
__init.shdr_line_offset1 = (108 as i32);
__init } };
    pub static mut cam_tpg103_1_reg: cam_tpg_ver_1_3_reg_offset = unsafe { { let mut __init: cam_tpg_ver_1_3_reg_offset = core::mem::zeroed();
__init.tpg_hw_version = (0 as u32);
__init.tpg_hw_status = (((4 as i32)) as u32);
__init.tpg_vc0_gain_cfg = (((96 as i32)) as u32);
__init.tpg_ctrl = (((100 as i32)) as u32);
__init.tpg_vc0_cfg0 = (((104 as i32)) as u32);
__init.tpg_vc0_lfsr_seed = (((108 as i32)) as u32);
__init.tpg_vc0_hbi_cfg = (((112 as i32)) as u32);
__init.tpg_vc0_vbi_cfg = (((116 as i32)) as u32);
__init.tpg_vc0_color_bar_cfg = (((120 as i32)) as u32);
__init.tpg_vc0_dt_0_cfg_0 = (((124 as i32)) as u32);
__init.tpg_vc0_dt_0_cfg_1 = (((128 as i32)) as u32);
__init.tpg_vc0_dt_0_cfg_2 = (((132 as i32)) as u32);
__init.tpg_vc0_dt_1_cfg_0 = (((136 as i32)) as u32);
__init.tpg_vc0_dt_1_cfg_1 = (((140 as i32)) as u32);
__init.tpg_vc0_dt_1_cfg_2 = (((144 as i32)) as u32);
__init.tpg_vc0_dt_2_cfg_0 = (((148 as i32)) as u32);
__init.tpg_vc0_dt_2_cfg_1 = (((152 as i32)) as u32);
__init.tpg_vc0_dt_2_cfg_2 = (((156 as i32)) as u32);
__init.tpg_vc0_dt_3_cfg_0 = (((160 as i32)) as u32);
__init.tpg_vc0_dt_3_cfg_1 = (((164 as i32)) as u32);
__init.tpg_vc0_dt_3_cfg_2 = (((168 as i32)) as u32);
__init.tpg_vc0_color_bar_cfa_color0 = (((176 as i32)) as u32);
__init.tpg_vc0_color_bar_cfa_color1 = (((180 as i32)) as u32);
__init.tpg_vc0_color_bar_cfa_color2 = (((184 as i32)) as u32);
__init.tpg_vc0_color_bar_cfa_color3 = (((188 as i32)) as u32);
__init.tpg_vc1_gain_cfg = (((192 as i32)) as u32);
__init.tpg_vc1_shdr_cfg = (((196 as i32)) as u32);
__init.tpg_vc1_cfg0 = (((200 as i32)) as u32);
__init.tpg_vc1_lfsr_seed = (((204 as i32)) as u32);
__init.tpg_vc1_hbi_cfg = (((208 as i32)) as u32);
__init.tpg_vc1_vbi_cfg = (((212 as i32)) as u32);
__init.tpg_vc1_color_bar_cfg = (((216 as i32)) as u32);
__init.tpg_vc1_dt_0_cfg_0 = (((220 as i32)) as u32);
__init.tpg_vc1_dt_0_cfg_1 = (((224 as i32)) as u32);
__init.tpg_vc1_dt_0_cfg_2 = (((228 as i32)) as u32);
__init.tpg_vc1_dt_1_cfg_0 = (((232 as i32)) as u32);
__init.tpg_vc1_dt_1_cfg_1 = (((236 as i32)) as u32);
__init.tpg_vc1_dt_1_cfg_2 = (((240 as i32)) as u32);
__init.tpg_vc1_dt_2_cfg_0 = (((244 as i32)) as u32);
__init.tpg_vc1_dt_2_cfg_1 = (((248 as i32)) as u32);
__init.tpg_vc1_dt_2_cfg_2 = (((252 as i32)) as u32);
__init.tpg_vc1_dt_3_cfg_0 = (((256 as i32)) as u32);
__init.tpg_vc1_dt_3_cfg_1 = (((260 as i32)) as u32);
__init.tpg_vc1_dt_3_cfg_2 = (((264 as i32)) as u32);
__init.tpg_vc1_color_bar_cfa_color0 = (((272 as i32)) as u32);
__init.tpg_vc1_color_bar_cfa_color1 = (((276 as i32)) as u32);
__init.tpg_vc1_color_bar_cfa_color2 = (((280 as i32)) as u32);
__init.tpg_vc1_color_bar_cfa_color3 = (((284 as i32)) as u32);
__init.tpg_vc2_gain_cfg = (((288 as i32)) as u32);
__init.tpg_vc2_shdr_cfg = (((292 as i32)) as u32);
__init.tpg_vc2_cfg0 = (((296 as i32)) as u32);
__init.tpg_vc2_lfsr_seed = (((300 as i32)) as u32);
__init.tpg_vc2_hbi_cfg = (((304 as i32)) as u32);
__init.tpg_vc2_vbi_cfg = (((308 as i32)) as u32);
__init.tpg_vc2_color_bar_cfg = (((312 as i32)) as u32);
__init.tpg_vc2_dt_0_cfg_0 = (((316 as i32)) as u32);
__init.tpg_vc2_dt_0_cfg_1 = (((320 as i32)) as u32);
__init.tpg_vc2_dt_0_cfg_2 = (((324 as i32)) as u32);
__init.tpg_vc2_dt_1_cfg_0 = (((328 as i32)) as u32);
__init.tpg_vc2_dt_1_cfg_1 = (((332 as i32)) as u32);
__init.tpg_vc2_dt_1_cfg_2 = (((336 as i32)) as u32);
__init.tpg_vc2_dt_2_cfg_0 = (((340 as i32)) as u32);
__init.tpg_vc2_dt_2_cfg_1 = (((344 as i32)) as u32);
__init.tpg_vc2_dt_2_cfg_2 = (((348 as i32)) as u32);
__init.tpg_vc2_dt_3_cfg_0 = (((352 as i32)) as u32);
__init.tpg_vc2_dt_3_cfg_1 = (((356 as i32)) as u32);
__init.tpg_vc2_dt_3_cfg_2 = (((360 as i32)) as u32);
__init.tpg_vc2_color_bar_cfa_color0 = (((368 as i32)) as u32);
__init.tpg_vc2_color_bar_cfa_color1 = (((372 as i32)) as u32);
__init.tpg_vc2_color_bar_cfa_color2 = (((376 as i32)) as u32);
__init.tpg_vc2_color_bar_cfa_color3 = (((380 as i32)) as u32);
__init.tpg_vc3_gain_cfg = (((384 as i32)) as u32);
__init.tpg_vc3_shdr_cfg = (((388 as i32)) as u32);
__init.tpg_vc3_cfg0 = (((392 as i32)) as u32);
__init.tpg_vc3_lfsr_seed = (((396 as i32)) as u32);
__init.tpg_vc3_hbi_cfg = (((400 as i32)) as u32);
__init.tpg_vc3_vbi_cfg = (((404 as i32)) as u32);
__init.tpg_vc3_color_bar_cfg = (((408 as i32)) as u32);
__init.tpg_vc3_dt_0_cfg_0 = (((412 as i32)) as u32);
__init.tpg_vc3_dt_0_cfg_1 = (((416 as i32)) as u32);
__init.tpg_vc3_dt_0_cfg_2 = (((420 as i32)) as u32);
__init.tpg_vc3_dt_1_cfg_0 = (((424 as i32)) as u32);
__init.tpg_vc3_dt_1_cfg_1 = (((428 as i32)) as u32);
__init.tpg_vc3_dt_1_cfg_2 = (((432 as i32)) as u32);
__init.tpg_vc3_dt_2_cfg_0 = (((436 as i32)) as u32);
__init.tpg_vc3_dt_2_cfg_1 = (((440 as i32)) as u32);
__init.tpg_vc3_dt_2_cfg_2 = (((444 as i32)) as u32);
__init.tpg_vc3_dt_3_cfg_0 = (((448 as i32)) as u32);
__init.tpg_vc3_dt_3_cfg_1 = (((452 as i32)) as u32);
__init.tpg_vc3_dt_3_cfg_2 = (((456 as i32)) as u32);
__init.tpg_throttle = (((460 as i32)) as u32);
__init.tpg_vc3_color_bar_cfa_color0 = (((464 as i32)) as u32);
__init.tpg_vc3_color_bar_cfa_color1 = (((468 as i32)) as u32);
__init.tpg_vc3_color_bar_cfa_color2 = (((472 as i32)) as u32);
__init.tpg_vc3_color_bar_cfa_color3 = (((476 as i32)) as u32);
__init.tpg_top_irq_status = (((480 as i32)) as u32);
__init.tpg_top_irq_mask = (((484 as i32)) as u32);
__init.tpg_top_irq_clear = (((488 as i32)) as u32);
__init.tpg_top_irq_set = (((492 as i32)) as u32);
__init.tpg_top_irq_cmd = (((496 as i32)) as u32);
__init.tpg_top_clear = (((500 as i32)) as u32);
__init.tpg_test_bus_crtl = (((504 as i32)) as u32);
__init.tpg_spare = (((508 as i32)) as u32);
__init.major_version = (((2 as i32)) as u32);
__init.minor_version = (((1 as i32)) as u32);
__init.version_incr = (0 as u32);
__init.tpg_en_shift_val = (0 as u32);
__init.tpg_cphy_dphy_sel_shift_val = (((3 as i32)) as u32);
__init.tpg_num_active_lanes_shift = (((4 as i32)) as u32);
__init.tpg_fe_pkt_en_shift = (((2 as i32)) as u32);
__init.tpg_fs_pkt_en_shift = (((1 as i32)) as u32);
__init.tpg_line_interleaving_mode_shift = (((10 as i32)) as u32);
__init.tpg_num_frames_shift_val = (((16 as i32)) as u32);
__init.tpg_num_dts_shift_val = (((8 as i32)) as u32);
__init.tpg_v_blank_cnt_shift = (((12 as i32)) as u32);
__init.tpg_dt_encode_format_shift = (((28 as i32)) as u32);
__init.tpg_payload_mode_color = (((8 as i32)) as u32);
__init.tpg_split_en_shift = (((4 as i32)) as u32);
__init.top_mux_reg_offset = (((28 as i32)) as u32);
__init.tpg_vc_dt_pattern_id_shift = (((6 as i32)) as u32);
__init.tpg_num_active_vcs_shift = (((30 as i32)) as u32);
__init.tpg_color_bar_qcfa_en_shift = (((3 as i32)) as u32);
__init.tpg_color_bar_qcfa_rotate_period_shift = (((8 as i32)) as u32);
__init.tpg_overlap_shdr_en_shift = (((10 as i32)) as u32);
__init.tpg_num_batch_shift = (((12 as i32)) as u32);
__init.tpg_noise_en_shift = (((5 as i32)) as u32);
__init.tpg_xcfa_en_shift = (((16 as i32)) as u32);
__init.tpg_size_x_shift = (((24 as i32)) as u32);
__init.tpg_size_y_shift = (((28 as i32)) as u32);
__init.tpg_gain_shift = (0 as u32);
__init.tpg_shdr_offset_num_batch_shift = (((16 as i32)) as u32);
__init.tpg_shdr_line_offset0_shift = (0 as u32);
__init.tpg_shdr_line_offset1_shift = (((16 as i32)) as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut tpg_v_1_3_1_hw_info: tpg_hw_info = unsafe { { let mut __init: tpg_hw_info = core::mem::zeroed();
__init.version = (((268435460 as i32)) as u32);
__init.max_vc_channels = (((4 as i32)) as u32);
__init.max_dt_channels_per_vc = (((4 as i32)) as u32);
__init.ops = (((&raw mut (tpg_hw_v_1_3_ops))) as *mut tpg_hw_ops);
__init.hw_data = (((((&raw mut (cam_tpg103_1_reg))) as *mut cam_tpg_ver_1_3_reg_offset)) as *mut core::ffi::c_void);
__init.layer_init = Some(tpg_1_3_layer_init);
__init.xcfa_debug = (0 as i32);
__init.shdr_overlap = (0 as i32);
__init.shdr_offset_num_batch = (0 as i32);
__init.shdr_line_offset0 = (108 as i32);
__init.shdr_line_offset1 = (108 as i32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut cam_tpg104_reg: cam_tpg_ver_1_4_reg_offset = unsafe { { let mut __init: cam_tpg_ver_1_4_reg_offset = core::mem::zeroed();
__init.hw_version = (0 as i32);
__init.hw_status = (4 as i32);
__init.dmi_cfg = (8 as i32);
__init.dmi_lut_cfg = (12 as i32);
__init.dmi_data = (16 as i32);
__init.dmi_data_1 = (20 as i32);
__init.dmi_data_2 = (24 as i32);
__init.dmi_data_3 = (28 as i32);
__init.dmi_data_4 = (32 as i32);
__init.dmi_data_5 = (36 as i32);
__init.dmi_data_6 = (40 as i32);
__init.dmi_data_7 = (44 as i32);
__init.dmi_data_8 = (48 as i32);
__init.dmi_data_9 = (52 as i32);
__init.dmi_data_10 = (56 as i32);
__init.dmi_data_11 = (60 as i32);
__init.dmi_data_12 = (64 as i32);
__init.dmi_data_13 = (68 as i32);
__init.dmi_data_14 = (72 as i32);
__init.dmi_data_15 = (76 as i32);
__init.dmi_cmd = (80 as i32);
__init.dmi_status = (84 as i32);
__init.dmi_lut_bank_cfg = (88 as i32);
__init.module_lut_bank_cfg = (92 as i32);
__init.tpg_vc0_gain_cfg = (96 as i32);
__init.tpg_ctrl = (100 as i32);
__init.tpg_vc0_cfg0 = (104 as i32);
__init.tpg_vc0_lfsr_seed = (108 as i32);
__init.tpg_vc0_hbi_cfg = (112 as i32);
__init.tpg_vc0_vbi_cfg = (116 as i32);
__init.tpg_vc0_color_bars_cfg = (120 as i32);
__init.tpg_vc0_dt_0_cfg_0 = (124 as i32);
__init.tpg_vc0_dt_0_cfg_1 = (128 as i32);
__init.tpg_vc0_dt_0_cfg_2 = (132 as i32);
__init.tpg_vc0_dt_1_cfg_0 = (136 as i32);
__init.tpg_vc0_dt_1_cfg_1 = (140 as i32);
__init.tpg_vc0_dt_1_cfg_2 = (144 as i32);
__init.tpg_vc0_dt_2_cfg_0 = (148 as i32);
__init.tpg_vc0_dt_2_cfg_1 = (152 as i32);
__init.tpg_vc0_dt_2_cfg_2 = (156 as i32);
__init.tpg_vc0_dt_3_cfg_0 = (160 as i32);
__init.tpg_vc0_dt_3_cfg_1 = (164 as i32);
__init.tpg_vc0_dt_3_cfg_2 = (168 as i32);
__init.tpg_vc0_throttle = (172 as i32);
__init.tpg_vc0_color_bar_cfa_color0 = (176 as i32);
__init.tpg_vc0_color_bar_cfa_color1 = (180 as i32);
__init.tpg_vc0_color_bar_cfa_color2 = (184 as i32);
__init.tpg_vc0_color_bar_cfa_color3 = (188 as i32);
__init.tpg_vc1_gain_cfg = (192 as i32);
__init.tpg_vc1_shdr_cfg = (196 as i32);
__init.tpg_vc1_cfg0 = (200 as i32);
__init.tpg_vc1_lfsr_seed = (204 as i32);
__init.tpg_vc1_hbi_cfg = (208 as i32);
__init.tpg_vc1_vbi_cfg = (212 as i32);
__init.tpg_vc1_color_bars_cfg = (216 as i32);
__init.tpg_vc1_dt_0_cfg_0 = (220 as i32);
__init.tpg_vc1_dt_0_cfg_1 = (224 as i32);
__init.tpg_vc1_dt_0_cfg_2 = (228 as i32);
__init.tpg_vc1_dt_1_cfg_0 = (232 as i32);
__init.tpg_vc1_dt_1_cfg_1 = (236 as i32);
__init.tpg_vc1_dt_1_cfg_2 = (240 as i32);
__init.tpg_vc1_dt_2_cfg_0 = (244 as i32);
__init.tpg_vc1_dt_2_cfg_1 = (248 as i32);
__init.tpg_vc1_dt_2_cfg_2 = (252 as i32);
__init.tpg_vc1_dt_3_cfg_0 = (256 as i32);
__init.tpg_vc1_dt_3_cfg_1 = (260 as i32);
__init.tpg_vc1_dt_3_cfg_2 = (264 as i32);
__init.tpg_vc1_throttle = (268 as i32);
__init.tpg_vc1_color_bar_cfa_color0 = (272 as i32);
__init.tpg_vc1_color_bar_cfa_color1 = (276 as i32);
__init.tpg_vc1_color_bar_cfa_color2 = (280 as i32);
__init.tpg_vc1_color_bar_cfa_color3 = (284 as i32);
__init.tpg_vc2_gain_cfg = (288 as i32);
__init.tpg_vc2_shdr_cfg = (292 as i32);
__init.tpg_vc2_cfg0 = (296 as i32);
__init.tpg_vc2_lfsr_seed = (300 as i32);
__init.tpg_vc2_hbi_cfg = (304 as i32);
__init.tpg_vc2_vbi_cfg = (308 as i32);
__init.tpg_vc2_color_bars_cfg = (312 as i32);
__init.tpg_vc2_dt_0_cfg_0 = (316 as i32);
__init.tpg_vc2_dt_0_cfg_1 = (320 as i32);
__init.tpg_vc2_dt_0_cfg_2 = (324 as i32);
__init.tpg_vc2_dt_1_cfg_0 = (328 as i32);
__init.tpg_vc2_dt_1_cfg_1 = (332 as i32);
__init.tpg_vc2_dt_1_cfg_2 = (336 as i32);
__init.tpg_vc2_dt_2_cfg_0 = (340 as i32);
__init.tpg_vc2_dt_2_cfg_1 = (344 as i32);
__init.tpg_vc2_dt_2_cfg_2 = (348 as i32);
__init.tpg_vc2_dt_3_cfg_0 = (352 as i32);
__init.tpg_vc2_dt_3_cfg_1 = (356 as i32);
__init.tpg_vc2_dt_3_cfg_2 = (360 as i32);
__init.tpg_vc2_throttle = (364 as i32);
__init.tpg_vc2_color_bar_cfa_color0 = (368 as i32);
__init.tpg_vc2_color_bar_cfa_color1 = (372 as i32);
__init.tpg_vc2_color_bar_cfa_color2 = (376 as i32);
__init.tpg_vc2_color_bar_cfa_color3 = (380 as i32);
__init.tpg_vc3_gain_cfg = (384 as i32);
__init.tpg_vc3_shdr_cfg = (388 as i32);
__init.tpg_vc3_cfg0 = (392 as i32);
__init.tpg_vc3_lfsr_seed = (396 as i32);
__init.tpg_vc3_hbi_cfg = (400 as i32);
__init.tpg_vc3_vbi_cfg = (404 as i32);
__init.tpg_vc3_color_bars_cfg = (408 as i32);
__init.tpg_vc3_dt_0_cfg_0 = (412 as i32);
__init.tpg_vc3_dt_0_cfg_1 = (416 as i32);
__init.tpg_vc3_dt_0_cfg_2 = (420 as i32);
__init.tpg_vc3_dt_1_cfg_0 = (424 as i32);
__init.tpg_vc3_dt_1_cfg_1 = (428 as i32);
__init.tpg_vc3_dt_1_cfg_2 = (432 as i32);
__init.tpg_vc3_dt_2_cfg_0 = (436 as i32);
__init.tpg_vc3_dt_2_cfg_1 = (440 as i32);
__init.tpg_vc3_dt_2_cfg_2 = (444 as i32);
__init.tpg_vc3_dt_3_cfg_0 = (448 as i32);
__init.tpg_vc3_dt_3_cfg_1 = (452 as i32);
__init.tpg_vc3_dt_3_cfg_2 = (456 as i32);
__init.tpg_vc3_throttle = (460 as i32);
__init.tpg_vc3_color_bar_cfa_color0 = (464 as i32);
__init.tpg_vc3_color_bar_cfa_color1 = (468 as i32);
__init.tpg_vc3_color_bar_cfa_color2 = (472 as i32);
__init.tpg_vc3_color_bar_cfa_color3 = (476 as i32);
__init.top_irq_status = (480 as i32);
__init.top_irq_mask = (484 as i32);
__init.top_irq_clear = (488 as i32);
__init.top_irq_set = (492 as i32);
__init.irq_cmd = (496 as i32);
__init.tpg_ctrl_cmd = (500 as i32);
__init.test_bus_ctrl = (504 as i32);
__init.spare = (508 as i32);
__init.gen_shift = (28 as i32);
__init.rev_shift = (16 as i32);
__init.step_shift = (0 as i32);
__init.violation_shift = (0 as i32);
__init.auto_load_pattern_shift = (21 as i32);
__init.auto_load_en_shift = (20 as i32);
__init.addr_shift = (0 as i32);
__init.lut_sel_shift = (0 as i32);
__init.data_shift = (0 as i32);
__init.auto_load_status_clr_shift = (1 as i32);
__init.auto_load_cmd_shift = (0 as i32);
__init.auto_load_done_shift = (0 as i32);
__init.bank_sel_shift = (0 as i32);
__init.gain_shift = (0 as i32);
__init.num_active_vc_shift = (30 as i32);
__init.overlap_shdr_en_shift = (10 as i32);
__init.vc_dt_pattern_id_shift = (6 as i32);
__init.num_active_lanes_shift = (4 as i32);
__init.phy_sel_shift = (3 as i32);
__init.num_frames_shift = (16 as i32);
__init.num_batch_shift = (12 as i32);
__init.num_active_dt_shift = (8 as i32);
__init.fe_dis_shift = (7 as i32);
__init.fs_dis_shift = (6 as i32);
__init.vc_num_shift = (0 as i32);
__init.seed_shift = (0 as i32);
__init.hbi_clk_cnt_shift = (0 as i32);
__init.vbi_line_cnt_shift = (0 as i32);
__init.size_y_shift = (28 as i32);
__init.size_x_shift = (24 as i32);
__init.xcfa_en_shift = (16 as i32);
__init.rotate_period_shift = (8 as i32);
__init.pix_intl_hdr_mode_shift = (6 as i32);
__init.noise_en_shift = (5 as i32);
__init.split_en_shift = (4 as i32);
__init.qcfa_en_shift = (3 as i32);
__init.pix_pattern_shift = (0 as i32);
__init.frame_width_shift = (16 as i32);
__init.frame_height_shift = (0 as i32);
__init.crc_xor_mask_shift = (16 as i32);
__init.ecc_xor_mask_shift = (8 as i32);
__init.nfi_ssm_mode_en_shift = (7 as i32);
__init.data_type_shift = (0 as i32);
__init.encode_format_shift = (28 as i32);
__init.user_specified_payload_shift = (4 as i32);
__init.payload_mode_shift = (0 as i32);
__init.pattern_shift = (0 as i32);
__init.array15_shift = (30 as i32);
__init.array14_shift = (28 as i32);
__init.array13_shift = (26 as i32);
__init.array12_shift = (24 as i32);
__init.array11_shift = (22 as i32);
__init.array10_shift = (20 as i32);
__init.array9_shift = (18 as i32);
__init.array8_shift = (16 as i32);
__init.array7_shift = (14 as i32);
__init.array6_shift = (12 as i32);
__init.array5_shift = (10 as i32);
__init.array4_shift = (8 as i32);
__init.array3_shift = (6 as i32);
__init.array2_shift = (4 as i32);
__init.array1_shift = (2 as i32);
__init.array0_shift = (0 as i32);
__init.array31_shift = (30 as i32);
__init.array30_shift = (28 as i32);
__init.array29_shift = (26 as i32);
__init.array28_shift = (24 as i32);
__init.array27_shift = (22 as i32);
__init.array26_shift = (20 as i32);
__init.array25_shift = (18 as i32);
__init.array24_shift = (16 as i32);
__init.array23_shift = (14 as i32);
__init.array22_shift = (12 as i32);
__init.array21_shift = (10 as i32);
__init.array20_shift = (8 as i32);
__init.array19_shift = (6 as i32);
__init.array18_shift = (4 as i32);
__init.array17_shift = (2 as i32);
__init.array16_shift = (0 as i32);
__init.array47_shift = (30 as i32);
__init.array46_shift = (28 as i32);
__init.array45_shift = (26 as i32);
__init.array44_shift = (24 as i32);
__init.array43_shift = (22 as i32);
__init.array42_shift = (20 as i32);
__init.array41_shift = (18 as i32);
__init.array40_shift = (16 as i32);
__init.array39_shift = (14 as i32);
__init.array38_shift = (12 as i32);
__init.array37_shift = (10 as i32);
__init.array36_shift = (8 as i32);
__init.array35_shift = (6 as i32);
__init.array34_shift = (4 as i32);
__init.array33_shift = (2 as i32);
__init.array32_shift = (0 as i32);
__init.array63_shift = (30 as i32);
__init.array62_shift = (28 as i32);
__init.array61_shift = (26 as i32);
__init.array60_shift = (24 as i32);
__init.array59_shift = (22 as i32);
__init.array58_shift = (20 as i32);
__init.array57_shift = (18 as i32);
__init.array56_shift = (16 as i32);
__init.array55_shift = (14 as i32);
__init.array54_shift = (12 as i32);
__init.array53_shift = (10 as i32);
__init.array52_shift = (8 as i32);
__init.array51_shift = (6 as i32);
__init.array50_shift = (4 as i32);
__init.array49_shift = (2 as i32);
__init.array48_shift = (0 as i32);
__init.shdr_offset_num_batch_shift = (16 as i32);
__init.shdr_line_offset1_shift = (16 as i32);
__init.shdr_line_offset0_shift = (0 as i32);
__init.tpg_done_status_shift = (0 as i32);
__init.rup_done_status_shift = (1 as i32);
__init.status_vec_shift = (0 as i32);
__init.rup_done_mask_vec_shift = (1 as i32);
__init.tpg_done_mask_vec_shift = (0 as i32);
__init.rup_done_clear_vec_shift = (1 as i32);
__init.tpg_done_clear_vec_shift = (0 as i32);
__init.set_vec_shift = (0 as i32);
__init.set_shift = (4 as i32);
__init.clear_shift = (0 as i32);
__init.test_en_cmd_shift = (4 as i32);
__init.hw_reset_shift = (0 as i32);
__init.test_bus_en_shift = (0 as i32);
__init.test_bus_sel_shift = (4 as i32);
__init.spare_shift = (0 as i32);
__init.async_mode_min_hbi = (10 as i32);
__init.async_mode_min_hbi_shift = (16 as i32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut tpg_hw_v_1_4_ops: tpg_hw_ops = unsafe { { let mut __init: tpg_hw_ops = core::mem::zeroed();
__init.start = Some(tpg_hw_v_1_4_start);
__init.stop = Some(tpg_hw_v_1_4_stop);
__init.init = Some(tpg_hw_v_1_4_init);
__init.process_cmd = Some(tpg_hw_v_1_4_process_cmd);
__init.dump_status = Some(tpg_hw_v_1_4_dump_status);
__init.write_settings = Some(tpg_hw_write_settings);
__init.handle_irq = Some(tpg_hw_v_1_4_handle_irq);
__init } };
    #[unsafe(no_mangle)]
    pub static mut tpg_v_1_4_hw_info: tpg_hw_info = unsafe { { let mut __init: tpg_hw_info = core::mem::zeroed();
__init.version = (((268435461 as i32)) as u32);
__init.max_vc_channels = (((4 as i32)) as u32);
__init.max_dt_channels_per_vc = (((4 as i32)) as u32);
__init.ops = (((&raw mut (tpg_hw_v_1_4_ops))) as *mut tpg_hw_ops);
__init.hw_data = (((((&raw mut (cam_tpg104_reg))) as *mut cam_tpg_ver_1_4_reg_offset)) as *mut core::ffi::c_void);
__init.layer_init = Some(tpg_1_4_layer_init);
__init.xcfa_debug = (0 as i32);
__init.shdr_overlap = (0 as i32);
__init.shdr_offset_num_batch = (0 as i32);
__init.shdr_line_offset0 = (108 as i32);
__init.shdr_line_offset1 = (108 as i32);
__init } };
    pub static mut tpg_subdev_core_ops: v4l2_subdev_core_ops = unsafe { { let mut __init: v4l2_subdev_core_ops = core::mem::zeroed();
__init.ioctl = Some(cam_tpg_subdev_ioctl);
__init } };
    pub static tpg_subdev_ops: v4l2_subdev_ops = unsafe { { let mut __init: v4l2_subdev_ops = core::mem::zeroed();
__init.core = (((((&raw mut (tpg_subdev_core_ops))) as *mut v4l2_subdev_core_ops)) as *const v4l2_subdev_core_ops);
__init } };
    pub static tpg_subdev_intern_ops: v4l2_subdev_internal_ops = unsafe { { let mut __init: v4l2_subdev_internal_ops = core::mem::zeroed();
__init.close = Some(cam_tpg_subdev_close);
__init } };
    pub static cam_tpg_component_ops: component_ops = unsafe { { let mut __init: component_ops = core::mem::zeroed();
__init.bind = Some(cam_tpg_component_bind);
__init.unbind = Some(cam_tpg_component_unbind);
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static cam_tpg_dt_match: [of_device_id; 6] = unsafe { { let mut __init: [of_device_id; 6] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 99u8;
__init[0].compatible[6] = 97u8;
__init[0].compatible[7] = 109u8;
__init[0].compatible[8] = 45u8;
__init[0].compatible[9] = 116u8;
__init[0].compatible[10] = 112u8;
__init[0].compatible[11] = 103u8;
__init[0].compatible[12] = 49u8;
__init[0].compatible[13] = 48u8;
__init[0].compatible[14] = 49u8;
__init[0].data = (((((&raw mut (tpg_v_1_0_hw_info))) as *mut tpg_hw_info)) as *const core::ffi::c_void);
__init[1].compatible[0] = 113u8;
__init[1].compatible[1] = 99u8;
__init[1].compatible[2] = 111u8;
__init[1].compatible[3] = 109u8;
__init[1].compatible[4] = 44u8;
__init[1].compatible[5] = 99u8;
__init[1].compatible[6] = 97u8;
__init[1].compatible[7] = 109u8;
__init[1].compatible[8] = 45u8;
__init[1].compatible[9] = 116u8;
__init[1].compatible[10] = 112u8;
__init[1].compatible[11] = 103u8;
__init[1].compatible[12] = 49u8;
__init[1].compatible[13] = 48u8;
__init[1].compatible[14] = 50u8;
__init[1].data = (((((&raw mut (tpg_v_1_2_hw_info))) as *mut tpg_hw_info)) as *const core::ffi::c_void);
__init[2].compatible[0] = 113u8;
__init[2].compatible[1] = 99u8;
__init[2].compatible[2] = 111u8;
__init[2].compatible[3] = 109u8;
__init[2].compatible[4] = 44u8;
__init[2].compatible[5] = 99u8;
__init[2].compatible[6] = 97u8;
__init[2].compatible[7] = 109u8;
__init[2].compatible[8] = 45u8;
__init[2].compatible[9] = 116u8;
__init[2].compatible[10] = 112u8;
__init[2].compatible[11] = 103u8;
__init[2].compatible[12] = 49u8;
__init[2].compatible[13] = 48u8;
__init[2].compatible[14] = 51u8;
__init[2].data = (((((&raw mut (tpg_v_1_3_hw_info))) as *mut tpg_hw_info)) as *const core::ffi::c_void);
__init[3].compatible[0] = 113u8;
__init[3].compatible[1] = 99u8;
__init[3].compatible[2] = 111u8;
__init[3].compatible[3] = 109u8;
__init[3].compatible[4] = 44u8;
__init[3].compatible[5] = 99u8;
__init[3].compatible[6] = 97u8;
__init[3].compatible[7] = 109u8;
__init[3].compatible[8] = 45u8;
__init[3].compatible[9] = 116u8;
__init[3].compatible[10] = 112u8;
__init[3].compatible[11] = 103u8;
__init[3].compatible[12] = 49u8;
__init[3].compatible[13] = 48u8;
__init[3].compatible[14] = 51u8;
__init[3].compatible[15] = 49u8;
__init[3].data = (((((&raw mut (tpg_v_1_3_1_hw_info))) as *mut tpg_hw_info)) as *const core::ffi::c_void);
__init[4].compatible[0] = 113u8;
__init[4].compatible[1] = 99u8;
__init[4].compatible[2] = 111u8;
__init[4].compatible[3] = 109u8;
__init[4].compatible[4] = 44u8;
__init[4].compatible[5] = 99u8;
__init[4].compatible[6] = 97u8;
__init[4].compatible[7] = 109u8;
__init[4].compatible[8] = 45u8;
__init[4].compatible[9] = 116u8;
__init[4].compatible[10] = 112u8;
__init[4].compatible[11] = 103u8;
__init[4].compatible[12] = 49u8;
__init[4].compatible[13] = 48u8;
__init[4].compatible[14] = 52u8;
__init[4].data = (((((&raw mut (tpg_v_1_4_hw_info))) as *mut tpg_hw_info)) as *const core::ffi::c_void);
__init } };
    #[unsafe(no_mangle)]
    pub static mut cam_tpg_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(cam_tpg_platform_probe);
__init.remove = Some(cam_tpg_device_remove);
__init.driver.name = ((b"cam-tpg-driver\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.of_match_table = (((&raw const (cam_tpg_dt_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init } };
}
pub use __globals::tpg_hw_v_1_0_ops;
pub use __globals::tpg_v_1_0_hw_info;
pub use __globals::tpg_hw_v_1_2_ops;
pub use __globals::tpg_v_1_2_hw_info;
pub use __globals::tpg_hw_v_1_3_ops;
use __globals::cam_tpg103_reg;
pub use __globals::tpg_v_1_3_hw_info;
use __globals::cam_tpg103_1_reg;
pub use __globals::tpg_v_1_3_1_hw_info;
pub use __globals::cam_tpg104_reg;
pub use __globals::tpg_hw_v_1_4_ops;
pub use __globals::tpg_v_1_4_hw_info;
use __globals::tpg_subdev_core_ops;
use __globals::tpg_subdev_ops;
use __globals::tpg_subdev_intern_ops;
use __globals::cam_tpg_component_ops;
use __globals::cam_tpg_dt_match;
pub use __globals::cam_tpg_driver;

core::arch::global_asm!(".globl __mod_device_table__kmod_camera__of__cam_tpg_dt_match\n.set __mod_device_table__kmod_camera__of__cam_tpg_dt_match, cam_tpg_dt_match\n.type __mod_device_table__kmod_camera__of__cam_tpg_dt_match, %object\n.size __mod_device_table__kmod_camera__of__cam_tpg_dt_match, 1200");

// source line 17
unsafe extern "C" fn cam_tpg_subdev_close(mut sd: *mut v4l2_subdev, mut fh: *mut v4l2_subdev_fh) -> i32 {
    let mut tpg_dev: *mut cam_tpg_device = ((v4l2_get_subdevdata(((sd) as *const v4l2_subdev))) as *mut cam_tpg_device);
    let mut crm_active: bool = cam_req_mgr_is_open();
    if (!(!(tpg_dev).is_null())) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_subdev_close\0".as_ptr()) as *const u8), (26 as i32), ((b"tpg_dev ptr is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if crm_active {
        { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"cam_tpg_subdev_close\0".as_ptr()) as *const u8), (31 as i32), ((b"CRM is ACTIVE, close should be from CRM\0".as_ptr()) as *const u8));
 };
}
 };
        return (0 as i32);
    }
    mutex_lock((((&raw mut (*(tpg_dev)).mutex)) as *mut mutex));
    if (((*(tpg_dev)).state) == ((0 as i32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"cam_tpg_subdev_close\0".as_ptr()) as *const u8), (37 as i32), ((b"TPG node %d is succesfully closed\0".as_ptr()) as *const u8), ((*(tpg_dev)).soc_info).index);
 };
}
 };
        mutex_unlock((((&raw mut (*(tpg_dev)).mutex)) as *mut mutex));
        return (0 as i32);
    }
    cam_tpg_shutdown(tpg_dev);
    mutex_unlock((((&raw mut (*(tpg_dev)).mutex)) as *mut mutex));
    return (0 as i32);
}

// source line 47
unsafe extern "C" fn cam_tpg_subdev_ioctl(mut sd: *mut v4l2_subdev, mut cmd: u32, mut arg: *mut core::ffi::c_void) -> i64 {
    let mut tpg_dev: *mut cam_tpg_device = ((v4l2_get_subdevdata(((sd) as *const v4l2_subdev))) as *mut cam_tpg_device);
    let mut rc: i32 = (0 as i32);
    match ((cmd) as i128) {
        3222820544 => '__kf_sw_1: {
            rc = cam_tpg_core_cfg(tpg_dev, arg);
            break '__kf_sw_1;
        },
        263 => '__kf_sw_1: {
            if (!(cam_req_mgr_is_shutdown())) {
                { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_tpg_subdev_ioctl\0".as_ptr()) as *const u8), (59 as i32), ((b"SD shouldn't come from user space\0".as_ptr()) as *const u8));
 };
                return (0 as i64);
            }
            mutex_lock((((&raw mut (*(tpg_dev)).mutex)) as *mut mutex));
            cam_tpg_shutdown(tpg_dev);
            mutex_unlock((((&raw mut (*(tpg_dev)).mutex)) as *mut mutex));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_subdev_ioctl\0".as_ptr()) as *const u8), (67 as i32), ((b"Wrong ioctl : %d\0".as_ptr()) as *const u8), cmd);
 };
            rc = ((515 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ((rc) as i64);
}

// source line 137
unsafe extern "C" fn cam_tpg_irq_handler(mut irq_num: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut tpg_dev: *mut cam_tpg_device = ((data) as *mut cam_tpg_device);
    let mut hw: *mut tpg_hw = (((&raw mut (*(tpg_dev)).tpg_hw)) as *mut tpg_hw);
    let mut rc: u32 = (0 as u32);
    if ((((((!(hw).is_null()) && (!((*(hw)).hw_info).is_null()))) && (!((*((*(hw)).hw_info)).ops).is_null()))) && (((*((*((*(hw)).hw_info)).ops)).handle_irq).is_some())) {
        rc = (((*((*((*(hw)).hw_info)).ops)).handle_irq).unwrap_unchecked())(hw);
    }
    return rc;
}

// source line 155
unsafe extern "C" fn tpg_subdev_init(mut tpg_dev: *mut cam_tpg_device, mut dev: *mut device) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut pdev: *mut platform_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    ((*(tpg_dev)).tpg_subdev).pdev = pdev;
    ((*(tpg_dev)).tpg_subdev).internal_ops = (((&raw const (tpg_subdev_intern_ops))) as *const v4l2_subdev_internal_ops);
    ((*(tpg_dev)).tpg_subdev).ops = (((&raw const (tpg_subdev_ops))) as *const v4l2_subdev_ops);
    ((*(tpg_dev)).tpg_subdev).name = (((&raw mut (*(tpg_dev)).device_name)) as *mut u8);
    ((*(tpg_dev)).tpg_subdev).sd_flags = (12 as u32);
    ((*(tpg_dev)).tpg_subdev).ent_function = (((65554 as i32)) as u32);
    ((*(tpg_dev)).tpg_subdev).msg_cb = (Option::<unsafe extern "C" fn(*mut v4l2_subdev, u32, *mut core::ffi::c_void)>::None);
    ((*(tpg_dev)).tpg_subdev).token = ((tpg_dev) as *mut core::ffi::c_void);
    rc = cam_register_subdev((((&raw mut (*(tpg_dev)).tpg_subdev)) as *mut cam_subdev));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_subdev_init\0".as_ptr()) as *const u8), (173 as i32), ((b"cam_register_subdev Failed rc: %d\0".as_ptr()) as *const u8), rc);
 };
    } else {
        { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"tpg_subdev_init\0".as_ptr()) as *const u8), (175 as i32), ((b"TPG subdev init done\0".as_ptr()) as *const u8));
 };
}
 };
    }
    return rc;
}

// source line 180
unsafe extern "C" fn tpg_soc_info_init(mut tpg_dev: *mut cam_tpg_device, mut dev: *mut device) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut pdev: *mut platform_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    let mut of_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut irq_data: [*mut core::ffi::c_void; 2] = { let mut __init: [*mut core::ffi::c_void; 2] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
    if (((!(!(dev).is_null()))) || ((!(!(tpg_dev).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    ((*(tpg_dev)).soc_info).pdev = pdev;
    ((*(tpg_dev)).soc_info).dev = (((&raw mut (*(pdev)).dev)) as *mut device);
    ((*(tpg_dev)).soc_info).dev_name = (*(pdev)).name;
    of_node = (*(dev)).of_node;
    rc = cam_soc_util_get_dt_properties((((&raw mut (*(tpg_dev)).soc_info)) as *mut cam_hw_soc_info));
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"tpg_soc_info_init\0".as_ptr()) as *const u8), (199 as i32), ((b"parsing common soc dt(rc %d)\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    rc = of_property_read_u32(((of_node) as *const device_node), ((b"phy-id\0".as_ptr()) as *const u8), (((((&raw mut (*(tpg_dev)).phy_id)) as *mut i32)) as *mut u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_soc_info_init\0".as_ptr()) as *const u8), (206 as i32), ((b"device %s failed to read phy-id\0".as_ptr()) as *const u8), ((*(tpg_dev)).soc_info).dev_name);
 };
        return rc;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (((*(tpg_dev)).soc_info).irq_count))) { break '__kf_loop_1; }
            (*((((&raw mut (irq_data))) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize)) = ((tpg_dev) as *mut core::ffi::c_void);
        }
    }
    if (!(of_property_read_bool(((of_node) as *const device_node), ((b"hw-no-ops\0".as_ptr()) as *const u8)))) {
        (*(tpg_dev)).hw_no_ops = ((0 as i32)) != 0;
    } else {
        (*(tpg_dev)).hw_no_ops = ((1 as i32)) != 0;
    }
    if (!((*(tpg_dev)).hw_no_ops)) {
        rc = cam_soc_util_request_platform_resource((((&raw mut (*(tpg_dev)).soc_info)) as *mut cam_hw_soc_info), Some(cam_tpg_irq_handler), (((((((&raw mut (irq_data))) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize))) as *mut *mut core::ffi::c_void));
    }
    if (rc) != 0 {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_soc_info_init\0".as_ptr()) as *const u8), (223 as i32), ((b"unable to request platfrom resources\0".as_ptr()) as *const u8));
 };
    } else {
        { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"tpg_soc_info_init\0".as_ptr()) as *const u8), (225 as i32), ((b"TPG dt parse done\0".as_ptr()) as *const u8));
 };
}
 };
    }
    return rc;
}

// source line 230
unsafe extern "C" fn tpg_register_cpas_client(mut tpg_dev: *mut cam_tpg_device, mut dev: *mut device) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut cpas_parms: cam_cpas_register_params = core::mem::zeroed::<cam_cpas_register_params>();
    let mut pdev: *mut platform_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    (cpas_parms).cam_cpas_client_cb = (Option::<unsafe extern "C" fn(u32, *mut core::ffi::c_void, *mut cam_cpas_irq_data) -> bool>::None);
    (cpas_parms).cell_index = ((*(tpg_dev)).soc_info).index;
    (cpas_parms).dev = (((&raw mut (*(pdev)).dev)) as *mut device);
    (cpas_parms).userdata = ((tpg_dev) as *mut core::ffi::c_void);
    sized_strscpy((((&raw mut (cpas_parms).identifier)) as *mut u8), ((b"tpg\0".as_ptr()) as *const u8), (((128 as i32)) as u64));
    rc = cam_cpas_register_client((((&raw mut (cpas_parms))) as *mut cam_cpas_register_params));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_register_cpas_client\0".as_ptr()) as *const u8), (246 as i32), ((b"CPAS registration failed rc: %d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    (*(tpg_dev)).cpas_handle = (cpas_parms).client_handle;
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"tpg_register_cpas_client\0".as_ptr()) as *const u8), (252 as i32), ((b"CPAS registration successful handle=%d\0".as_ptr()) as *const u8), (cpas_parms).client_handle);
 };
}
 };
    return rc;
}

// source line 257
unsafe extern "C" fn cam_tpg_hw_layer_init(mut tpg_dev: *mut cam_tpg_device, mut dev: *mut device) -> i32 {
    let mut match_dev: *const of_device_id = (core::ptr::null_mut::<core::ffi::c_void>() as *const of_device_id);
    let mut pdev: *mut platform_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    match_dev = of_match_device((*(((*(pdev)).dev).driver)).of_match_table, (((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device));
    if (!(!(match_dev).is_null())) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_hw_layer_init\0".as_ptr()) as *const u8), (267 as i32), ((b"No matching table for the top tpg hw\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    ((*(tpg_dev)).tpg_hw).hw_idx = ((*(tpg_dev)).soc_info).index;
    ((*(tpg_dev)).tpg_hw).hw_info = (((*(match_dev)).data) as *mut tpg_hw_info);
    ((*(tpg_dev)).tpg_hw).soc_info = (((&raw mut (*(tpg_dev)).soc_info)) as *mut cam_hw_soc_info);
    ((*(tpg_dev)).tpg_hw).cpas_handle = (*(tpg_dev)).cpas_handle;
    {
        spinlock_check((((&raw mut ((*(tpg_dev)).tpg_hw).hw_state_lock)) as *mut spinlock));
        (*((((&raw mut ((*(tpg_dev)).tpg_hw).hw_state_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    ((*(tpg_dev)).tpg_hw).state = (0 as u32);
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut ((*(tpg_dev)).tpg_hw).mutex)) as *mut mutex), ((b"&tpg_dev->tpg_hw.mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    init_completion((((&raw mut ((*(tpg_dev)).tpg_hw).complete_rup)) as *mut completion));
    INIT_LIST_HEAD((((&raw mut ((*(tpg_dev)).tpg_hw).waiting_request_q)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut ((*(tpg_dev)).tpg_hw).active_request_q)) as *mut list_head));
    ((*(tpg_dev)).tpg_hw).waiting_request_q_depth = (0 as u32);
    ((*(tpg_dev)).tpg_hw).active_request_q_depth = (0 as u32);
    ((*(tpg_dev)).tpg_hw).settings_update = (0 as u32);
    ((*(tpg_dev)).tpg_hw).tpg_clock = (0 as u64);
    (((*(((*(tpg_dev)).tpg_hw).hw_info)).layer_init).unwrap_unchecked())((((&raw mut (*(tpg_dev)).tpg_hw)) as *mut tpg_hw));
    return (0 as i32);
}

// source line 290
unsafe extern "C" fn cam_tpg_component_bind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut tpg_dev: *mut cam_tpg_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_tpg_device);
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut ts_start: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts_end: timespec64 = core::mem::zeroed::<timespec64>();
    let mut microsec: i64 = 0 as i64;
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_bind_error_exit: {
        '__lbl_release_subdev: {
            rc = (0 as i32);
            tpg_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_tpg_device);
            pdev = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
            microsec = (0 as i64);
            ktime_get_real_ts64((((&raw mut (ts_start))) as *mut timespec64));
            tpg_dev = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (4584u64), (3264 as u32))) as *mut cam_tpg_device);
            if (!(!(tpg_dev).is_null())) {
                { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_component_bind\0".as_ptr()) as *const u8), (303 as i32), ((b"TPG dev allocation failed\0".as_ptr()) as *const u8));
 };
                return ((12 as i32)).wrapping_neg();
            }
            sized_strscpy((((&raw mut (*(tpg_dev)).device_name)) as *mut u8), ((b"cam-tpg-driver\0".as_ptr()) as *const u8), (20 as u64));
            {
                __mutex_init((((&raw mut (*(tpg_dev)).mutex)) as *mut mutex), ((b"&tpg_dev->mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
            }
            ((*(tpg_dev)).tpg_subdev).pdev = pdev;
            (*(tpg_dev)).state = (0 as i32);
            rc = tpg_subdev_init(tpg_dev, dev);
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_component_bind\0".as_ptr()) as *const u8), (314 as i32), ((b"subdev init failed\0".as_ptr()) as *const u8));
 };
                break '__lbl_bind_error_exit;
            }
            rc = tpg_soc_info_init(tpg_dev, dev);
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_component_bind\0".as_ptr()) as *const u8), (320 as i32), ((b"soc init failed\0".as_ptr()) as *const u8));
 };
                break '__lbl_release_subdev;
            }
            rc = tpg_register_cpas_client(tpg_dev, dev);
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_component_bind\0".as_ptr()) as *const u8), (326 as i32), ((b"cpas register failed\0".as_ptr()) as *const u8));
 };
                break '__lbl_release_subdev;
            }
            tpg_crm_intf_init(tpg_dev);
            rc = cam_tpg_hw_layer_init(tpg_dev, dev);
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_component_bind\0".as_ptr()) as *const u8), (332 as i32), ((b"Hw layer init failed\0".as_ptr()) as *const u8));
 };
                break '__lbl_release_subdev;
            }
            platform_set_drvdata(pdev, ((tpg_dev) as *mut core::ffi::c_void));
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
        } // label: release_subdev
        cam_unregister_subdev((((&raw mut (*(tpg_dev)).tpg_subdev)) as *mut cam_subdev));
    } // label: bind_error_exit
    mutex_destroy((((&raw mut (*(tpg_dev)).mutex)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 350
unsafe extern "C" fn cam_tpg_component_unbind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) {
    let mut pdev: *mut platform_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    let mut tpg_dev: *mut cam_tpg_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_tpg_device);
    tpg_dev = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut cam_tpg_device);
    if (!(!(tpg_dev).is_null())) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_component_unbind\0".as_ptr()) as *const u8), (359 as i32), ((b"Error No data in tpg_dev\0".as_ptr()) as *const u8));
 };
        return;
    }
    { cam_print_log((3 as i32), (33 as i32), (3 as i32), ((b"cam_tpg_component_unbind\0".as_ptr()) as *const u8), (363 as i32), ((b"Unbind TPG component\0".as_ptr()) as *const u8));
 };
    cam_cpas_unregister_client((*(tpg_dev)).cpas_handle);
    cam_soc_util_release_platform_resource((((&raw mut (*(tpg_dev)).soc_info)) as *mut cam_hw_soc_info));
    mutex_destroy((((&raw mut (*(tpg_dev)).mutex)) as *mut mutex));
    mutex_destroy((((&raw mut ((*(tpg_dev)).tpg_hw).mutex)) as *mut mutex));
    platform_set_drvdata(pdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    v4l2_set_subdevdata((((&raw mut ((*(tpg_dev)).tpg_subdev).sd)) as *mut v4l2_subdev), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    cam_unregister_subdev((((&raw mut (*(tpg_dev)).tpg_subdev)) as *mut cam_subdev));
}

// source line 378
unsafe extern "C" fn cam_tpg_platform_probe(mut pdev: *mut platform_device) -> i32 {
    let mut rc: i32 = (0 as i32);
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"cam_tpg_platform_probe\0".as_ptr()) as *const u8), (382 as i32), ((b"Adding TPG component\0".as_ptr()) as *const u8));
 };
}
 };
    rc = component_add((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_tpg_component_ops))) as *const component_ops));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_platform_probe\0".as_ptr()) as *const u8), (385 as i32), ((b"failed to add component rc: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 391
unsafe extern "C" fn cam_tpg_device_remove(mut pdev: *mut platform_device) {
    component_del((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_tpg_component_ops))) as *const component_ops));
}

// source line 433
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_tpg_init_module() -> i32 {
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"cam_tpg_init_module\0".as_ptr()) as *const u8), (435 as i32), ((b"tpg module init\0".as_ptr()) as *const u8));
 };
}
 };
    return __platform_driver_register((((&raw mut (cam_tpg_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"camera\0".as_ptr()) as *const u8));
}

// source line 439
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_tpg_exit_module() {
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"cam_tpg_exit_module\0".as_ptr()) as *const u8), (441 as i32), ((b"tpg exit module\0".as_ptr()) as *const u8));
 };
}
 };
    platform_driver_unregister((((&raw mut (cam_tpg_driver))) as *mut platform_driver));
}

