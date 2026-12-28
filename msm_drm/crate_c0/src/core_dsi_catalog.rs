// ===========================================================================
// LAYER 1: Module Core Logic — dsi_catalog
// Source: qcom/opensource/display-drivers/msm/dsi/dsi_catalog.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 14
unsafe extern "C" fn dsi_catalog_cmn_init(mut ctrl: *mut dsi_ctrl_hw, mut version: u32) {
    ((*(ctrl)).ops).host_setup = Some(dsi_ctrl_hw_cmn_host_setup);
    ((*(ctrl)).ops).video_engine_en = Some(dsi_ctrl_hw_cmn_video_engine_en);
    ((*(ctrl)).ops).video_engine_setup = Some(dsi_ctrl_hw_cmn_video_engine_setup);
    ((*(ctrl)).ops).set_video_timing = Some(dsi_ctrl_hw_cmn_set_video_timing);
    ((*(ctrl)).ops).get_video_timing = Some(dsi_ctrl_hw_cmn_get_video_timing);
    ((*(ctrl)).ops).set_timing_db = Some(dsi_ctrl_hw_cmn_set_timing_db);
    ((*(ctrl)).ops).cmd_engine_setup = Some(dsi_ctrl_hw_cmn_cmd_engine_setup);
    ((*(ctrl)).ops).setup_cmd_stream = Some(dsi_ctrl_hw_cmn_setup_cmd_stream);
    ((*(ctrl)).ops).ctrl_en = Some(dsi_ctrl_hw_cmn_ctrl_en);
    ((*(ctrl)).ops).cmd_engine_en = Some(dsi_ctrl_hw_cmn_cmd_engine_en);
    ((*(ctrl)).ops).phy_sw_reset = Some(dsi_ctrl_hw_cmn_phy_sw_reset);
    ((*(ctrl)).ops).soft_reset = Some(dsi_ctrl_hw_cmn_soft_reset);
    ((*(ctrl)).ops).kickoff_command = Some(dsi_ctrl_hw_cmn_kickoff_command);
    ((*(ctrl)).ops).kickoff_fifo_command = Some(dsi_ctrl_hw_cmn_kickoff_fifo_command);
    ((*(ctrl)).ops).reset_cmd_fifo = Some(dsi_ctrl_hw_cmn_reset_cmd_fifo);
    ((*(ctrl)).ops).trigger_command_dma = Some(dsi_ctrl_hw_cmn_trigger_command_dma);
    ((*(ctrl)).ops).get_interrupt_status = Some(dsi_ctrl_hw_cmn_get_interrupt_status);
    ((*(ctrl)).ops).poll_dma_status = Some(dsi_ctrl_hw_cmn_poll_dma_status);
    ((*(ctrl)).ops).get_error_status = Some(dsi_ctrl_hw_cmn_get_error_status);
    ((*(ctrl)).ops).clear_error_status = Some(dsi_ctrl_hw_cmn_clear_error_status);
    ((*(ctrl)).ops).clear_interrupt_status = Some(dsi_ctrl_hw_cmn_clear_interrupt_status);
    ((*(ctrl)).ops).enable_status_interrupts = Some(dsi_ctrl_hw_cmn_enable_status_interrupts);
    ((*(ctrl)).ops).enable_error_interrupts = Some(dsi_ctrl_hw_cmn_enable_error_interrupts);
    ((*(ctrl)).ops).video_test_pattern_setup = Some(dsi_ctrl_hw_cmn_video_test_pattern_setup);
    ((*(ctrl)).ops).cmd_test_pattern_setup = Some(dsi_ctrl_hw_cmn_cmd_test_pattern_setup);
    ((*(ctrl)).ops).test_pattern_enable = Some(dsi_ctrl_hw_cmn_test_pattern_enable);
    ((*(ctrl)).ops).trigger_cmd_test_pattern = Some(dsi_ctrl_hw_cmn_trigger_cmd_test_pattern);
    ((*(ctrl)).ops).clear_phy0_ln_err = Some(dsi_ctrl_hw_dln0_phy_err);
    ((*(ctrl)).ops).phy_reset_config = Some(dsi_ctrl_hw_cmn_phy_reset_config);
    ((*(ctrl)).ops).setup_misr = Some(dsi_ctrl_hw_cmn_setup_misr);
    ((*(ctrl)).ops).collect_misr = Some(dsi_ctrl_hw_cmn_collect_misr);
    ((*(ctrl)).ops).get_cmd_read_data = Some(dsi_ctrl_hw_cmn_get_cmd_read_data);
    ((*(ctrl)).ops).clear_rdbk_register = Some(dsi_ctrl_hw_cmn_clear_rdbk_reg);
    ((*(ctrl)).ops).ctrl_reset = Some(dsi_ctrl_hw_cmn_ctrl_reset);
    ((*(ctrl)).ops).mask_error_intr = Some(dsi_ctrl_hw_cmn_mask_error_intr);
    ((*(ctrl)).ops).error_intr_ctrl = Some(dsi_ctrl_hw_cmn_error_intr_ctrl);
    ((*(ctrl)).ops).get_error_mask = Some(dsi_ctrl_hw_cmn_get_error_mask);
    ((*(ctrl)).ops).get_hw_version = Some(dsi_ctrl_hw_cmn_get_hw_version);
    ((*(ctrl)).ops).wait_for_cmd_mode_mdp_idle = Some(dsi_ctrl_hw_cmn_wait_for_cmd_mode_mdp_idle);
    ((*(ctrl)).ops).setup_avr = Some(dsi_ctrl_hw_cmn_setup_avr);
    ((*(ctrl)).ops).set_continuous_clk = Some(dsi_ctrl_hw_cmn_set_continuous_clk);
    ((*(ctrl)).ops).wait4dynamic_refresh_done = Some(dsi_ctrl_hw_cmn_wait4dynamic_refresh_done);
    ((*(ctrl)).ops).hs_req_sel = Some(dsi_ctrl_hw_cmn_hs_req_sel);
    ((*(ctrl)).ops).vid_engine_busy = Some(dsi_ctrl_hw_cmn_vid_engine_busy);
    ((*(ctrl)).ops).init_cmddma_trig_ctrl = Some(dsi_ctrl_hw_cmn_init_cmddma_trig_ctrl);
    match ((version) as i128) {
        1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 => '__kf_sw_1: {
            ((*(ctrl)).ops).phy_reset_config = Some(dsi_ctrl_hw_22_phy_reset_config);
            ((*(ctrl)).ops).config_clk_gating = Some(dsi_ctrl_hw_22_config_clk_gating);
            ((*(ctrl)).ops).setup_lane_map = Some(dsi_ctrl_hw_22_setup_lane_map);
            ((*(ctrl)).ops).wait_for_lane_idle = Some(dsi_ctrl_hw_22_wait_for_lane_idle);
            ((*(ctrl)).ops).reg_dump_to_buffer = Some(dsi_ctrl_hw_22_reg_dump_to_buffer);
            (((*(ctrl)).ops).ulps_ops).ulps_request = Some(dsi_ctrl_hw_cmn_ulps_request);
            (((*(ctrl)).ops).ulps_ops).ulps_exit = Some(dsi_ctrl_hw_cmn_ulps_exit);
            (((*(ctrl)).ops).ulps_ops).get_lanes_in_ulps = Some(dsi_ctrl_hw_cmn_get_lanes_in_ulps);
            ((*(ctrl)).ops).clamp_enable = (Option::<unsafe extern "C" fn(*mut dsi_ctrl_hw, u32, bool)>::None);
            ((*(ctrl)).ops).clamp_disable = (Option::<unsafe extern "C" fn(*mut dsi_ctrl_hw, u32, bool)>::None);
            ((*(ctrl)).ops).schedule_dma_cmd = Some(dsi_ctrl_hw_22_schedule_dma_cmd);
            ((*(ctrl)).ops).kickoff_command_non_embedded_mode = Some(dsi_ctrl_hw_kickoff_non_embedded_mode);
            ((*(ctrl)).ops).configure_cmddma_window = Some(dsi_ctrl_hw_22_configure_cmddma_window);
            ((*(ctrl)).ops).reset_trig_ctrl = Some(dsi_ctrl_hw_22_reset_trigger_controls);
            ((*(ctrl)).ops).log_line_count = Some(dsi_ctrl_hw_22_log_line_count);
            ((*(ctrl)).ops).splitlink_cmd_setup = Some(dsi_ctrl_hw_22_configure_splitlink);
            ((*(ctrl)).ops).setup_misr = Some(dsi_ctrl_hw_22_setup_misr);
            ((*(ctrl)).ops).collect_misr = Some(dsi_ctrl_hw_22_collect_misr);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 125
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_catalog_ctrl_setup(mut ctrl: *mut dsi_ctrl_hw, mut version: u32, mut index: u32, mut phy_pll_bypass: bool, mut null_insertion_enabled: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    if ((((version) == ((0 as u32)))) || (((version) >= ((((9 as i32)) as u32))))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Unsupported version: %d\n\0".as_ptr()) as *const u8), version);
        return ((524 as i32)).wrapping_neg();
    }
    (*(ctrl)).index = index;
    (*(ctrl)).null_insertion_enabled = null_insertion_enabled;
    set_bit((0 as i64), (((((&raw mut (*(ctrl)).feature_map)) as *mut u64)) as *mut u64));
    set_bit((((1 as i32)) as i64), (((((&raw mut (*(ctrl)).feature_map)) as *mut u64)) as *mut u64));
    set_bit((((2 as i32)) as i64), (((((&raw mut (*(ctrl)).feature_map)) as *mut u64)) as *mut u64));
    set_bit((((3 as i32)) as i64), (((((&raw mut (*(ctrl)).feature_map)) as *mut u64)) as *mut u64));
    set_bit((((5 as i32)) as i64), (((((&raw mut (*(ctrl)).feature_map)) as *mut u64)) as *mut u64));
    set_bit((((6 as i32)) as i64), (((((&raw mut (*(ctrl)).feature_map)) as *mut u64)) as *mut u64));
    match ((version) as i128) {
        1 | 2 | 3 => '__kf_sw_1: {
            (*(ctrl)).phy_pll_bypass = phy_pll_bypass;
            dsi_catalog_cmn_init(ctrl, version);
            break '__kf_sw_1;
        },
        4 | 5 | 6 | 7 | 8 => '__kf_sw_1: {
            (*(ctrl)).widebus_support = ((1 as i32)) != 0;
            (*(ctrl)).phy_pll_bypass = phy_pll_bypass;
            dsi_catalog_cmn_init(ctrl, version);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((524 as i32)).wrapping_neg();
        },
    }
    return rc;
}

// source line 172
unsafe extern "C" fn dsi_catalog_phy_3_0_init(mut phy: *mut dsi_phy_hw) {
    ((*(phy)).ops).regulator_enable = Some(dsi_phy_hw_v3_0_regulator_enable);
    ((*(phy)).ops).regulator_disable = Some(dsi_phy_hw_v3_0_regulator_disable);
    ((*(phy)).ops).enable = Some(dsi_phy_hw_v3_0_enable);
    ((*(phy)).ops).disable = Some(dsi_phy_hw_v3_0_disable);
    ((*(phy)).ops).calculate_timing_params = Some(dsi_phy_hw_calculate_timing_params);
    (((*(phy)).ops).ulps_ops).wait_for_lane_idle = Some(dsi_phy_hw_v3_0_wait_for_lane_idle);
    (((*(phy)).ops).ulps_ops).ulps_request = Some(dsi_phy_hw_v3_0_ulps_request);
    (((*(phy)).ops).ulps_ops).ulps_exit = Some(dsi_phy_hw_v3_0_ulps_exit);
    (((*(phy)).ops).ulps_ops).get_lanes_in_ulps = Some(dsi_phy_hw_v3_0_get_lanes_in_ulps);
    (((*(phy)).ops).ulps_ops).is_lanes_in_ulps = Some(dsi_phy_hw_v3_0_is_lanes_in_ulps);
    ((*(phy)).ops).phy_timing_val = Some(dsi_phy_hw_timing_val_v3_0);
    ((*(phy)).ops).clamp_ctrl = Some(dsi_phy_hw_v3_0_clamp_ctrl);
    ((*(phy)).ops).phy_lane_reset = Some(dsi_phy_hw_v3_0_lane_reset);
    ((*(phy)).ops).toggle_resync_fifo = Some(dsi_phy_hw_v3_0_toggle_resync_fifo);
    (((*(phy)).ops).dyn_refresh_ops).dyn_refresh_config = Some(dsi_phy_hw_v3_0_dyn_refresh_config);
    (((*(phy)).ops).dyn_refresh_ops).dyn_refresh_pipe_delay = Some(dsi_phy_hw_v3_0_dyn_refresh_pipe_delay);
    (((*(phy)).ops).dyn_refresh_ops).dyn_refresh_helper = Some(dsi_phy_hw_v3_0_dyn_refresh_helper);
    (((*(phy)).ops).dyn_refresh_ops).dyn_refresh_trigger_sel = (Option::<unsafe extern "C" fn(*mut dsi_phy_hw, bool)>::None);
    (((*(phy)).ops).dyn_refresh_ops).cache_phy_timings = Some(dsi_phy_hw_v3_0_cache_phy_timings);
    ((*(phy)).ops).phy_idle_off = (Option::<unsafe extern "C" fn(*mut dsi_phy_hw, *mut dsi_phy_cfg)>::None);
}

// source line 209
unsafe extern "C" fn dsi_catalog_phy_4_0_init(mut phy: *mut dsi_phy_hw) {
    ((*(phy)).ops).regulator_enable = (Option::<unsafe extern "C" fn(*mut dsi_phy_hw, *mut dsi_phy_per_lane_cfgs)>::None);
    ((*(phy)).ops).regulator_disable = (Option::<unsafe extern "C" fn(*mut dsi_phy_hw)>::None);
    ((*(phy)).ops).enable = Some(dsi_phy_hw_v4_0_enable);
    ((*(phy)).ops).disable = Some(dsi_phy_hw_v4_0_disable);
    ((*(phy)).ops).calculate_timing_params = Some(dsi_phy_hw_calculate_timing_params);
    (((*(phy)).ops).ulps_ops).wait_for_lane_idle = Some(dsi_phy_hw_v4_0_wait_for_lane_idle);
    (((*(phy)).ops).ulps_ops).ulps_request = Some(dsi_phy_hw_v4_0_ulps_request);
    (((*(phy)).ops).ulps_ops).ulps_exit = Some(dsi_phy_hw_v4_0_ulps_exit);
    (((*(phy)).ops).ulps_ops).get_lanes_in_ulps = Some(dsi_phy_hw_v4_0_get_lanes_in_ulps);
    (((*(phy)).ops).ulps_ops).is_lanes_in_ulps = Some(dsi_phy_hw_v4_0_is_lanes_in_ulps);
    ((*(phy)).ops).phy_timing_val = Some(dsi_phy_hw_timing_val_v4_0);
    ((*(phy)).ops).phy_lane_reset = Some(dsi_phy_hw_v4_0_lane_reset);
    ((*(phy)).ops).toggle_resync_fifo = Some(dsi_phy_hw_v4_0_toggle_resync_fifo);
    ((*(phy)).ops).reset_clk_en_sel = Some(dsi_phy_hw_v4_0_reset_clk_en_sel);
    (((*(phy)).ops).dyn_refresh_ops).dyn_refresh_config = Some(dsi_phy_hw_v4_0_dyn_refresh_config);
    (((*(phy)).ops).dyn_refresh_ops).dyn_refresh_pipe_delay = Some(dsi_phy_hw_v4_0_dyn_refresh_pipe_delay);
    (((*(phy)).ops).dyn_refresh_ops).dyn_refresh_helper = Some(dsi_phy_hw_v4_0_dyn_refresh_helper);
    (((*(phy)).ops).dyn_refresh_ops).dyn_refresh_trigger_sel = Some(dsi_phy_hw_v4_0_dyn_refresh_trigger_sel);
    (((*(phy)).ops).dyn_refresh_ops).cache_phy_timings = Some(dsi_phy_hw_v4_0_cache_phy_timings);
    ((*(phy)).ops).set_continuous_clk = Some(dsi_phy_hw_v4_0_set_continuous_clk);
    ((*(phy)).ops).commit_phy_timing = Some(dsi_phy_hw_v4_0_commit_phy_timing);
    ((*(phy)).ops).get_phy_timing = Some(dsi_phy_hw_v4_0_get_phy_timing);
    ((*(phy)).ops).phy_idle_off = Some(dsi_phy_hw_v4_0_phy_idle_off);
}

// source line 253
unsafe extern "C" fn dsi_catalog_phy_5_0_init(mut phy: *mut dsi_phy_hw) {
    ((*(phy)).ops).regulator_enable = (Option::<unsafe extern "C" fn(*mut dsi_phy_hw, *mut dsi_phy_per_lane_cfgs)>::None);
    ((*(phy)).ops).regulator_disable = (Option::<unsafe extern "C" fn(*mut dsi_phy_hw)>::None);
    ((*(phy)).ops).enable = Some(dsi_phy_hw_v5_0_enable);
    ((*(phy)).ops).disable = Some(dsi_phy_hw_v5_0_disable);
    ((*(phy)).ops).calculate_timing_params = Some(dsi_phy_hw_calculate_timing_params);
    (((*(phy)).ops).ulps_ops).wait_for_lane_idle = Some(dsi_phy_hw_v5_0_wait_for_lane_idle);
    (((*(phy)).ops).ulps_ops).ulps_request = Some(dsi_phy_hw_v5_0_ulps_request);
    (((*(phy)).ops).ulps_ops).ulps_exit = Some(dsi_phy_hw_v5_0_ulps_exit);
    (((*(phy)).ops).ulps_ops).get_lanes_in_ulps = Some(dsi_phy_hw_v5_0_get_lanes_in_ulps);
    (((*(phy)).ops).ulps_ops).is_lanes_in_ulps = Some(dsi_phy_hw_v5_0_is_lanes_in_ulps);
    ((*(phy)).ops).phy_timing_val = Some(dsi_phy_hw_timing_val_v5_0);
    ((*(phy)).ops).phy_lane_reset = Some(dsi_phy_hw_v5_0_lane_reset);
    ((*(phy)).ops).toggle_resync_fifo = Some(dsi_phy_hw_v5_0_toggle_resync_fifo);
    ((*(phy)).ops).reset_clk_en_sel = Some(dsi_phy_hw_v5_0_reset_clk_en_sel);
    (((*(phy)).ops).dyn_refresh_ops).dyn_refresh_config = Some(dsi_phy_hw_v5_0_dyn_refresh_config);
    (((*(phy)).ops).dyn_refresh_ops).dyn_refresh_pipe_delay = Some(dsi_phy_hw_v5_0_dyn_refresh_pipe_delay);
    (((*(phy)).ops).dyn_refresh_ops).dyn_refresh_helper = Some(dsi_phy_hw_v5_0_dyn_refresh_helper);
    (((*(phy)).ops).dyn_refresh_ops).dyn_refresh_trigger_sel = Some(dsi_phy_hw_v5_0_dyn_refresh_trigger_sel);
    (((*(phy)).ops).dyn_refresh_ops).cache_phy_timings = Some(dsi_phy_hw_v5_0_cache_phy_timings);
    ((*(phy)).ops).set_continuous_clk = Some(dsi_phy_hw_v5_0_set_continuous_clk);
    ((*(phy)).ops).commit_phy_timing = Some(dsi_phy_hw_v5_0_commit_phy_timing);
    ((*(phy)).ops).phy_idle_off = Some(dsi_phy_hw_v5_0_phy_idle_off);
    ((*(phy)).ops).get_phy_timing = Some(dsi_phy_hw_v5_0_get_phy_timing);
}

// source line 286
unsafe extern "C" fn dsi_catalog_phy_7_2_init(mut phy: *mut dsi_phy_hw) {
    ((*(phy)).ops).regulator_enable = (Option::<unsafe extern "C" fn(*mut dsi_phy_hw, *mut dsi_phy_per_lane_cfgs)>::None);
    ((*(phy)).ops).regulator_disable = (Option::<unsafe extern "C" fn(*mut dsi_phy_hw)>::None);
    ((*(phy)).ops).enable = Some(dsi_phy_hw_v7_2_enable);
    ((*(phy)).ops).disable = Some(dsi_phy_hw_v7_2_disable);
    ((*(phy)).ops).calculate_timing_params = Some(dsi_phy_hw_calculate_timing_params);
    (((*(phy)).ops).ulps_ops).wait_for_lane_idle = Some(dsi_phy_hw_v7_2_wait_for_lane_idle);
    (((*(phy)).ops).ulps_ops).ulps_request = Some(dsi_phy_hw_v7_2_ulps_request);
    (((*(phy)).ops).ulps_ops).ulps_exit = Some(dsi_phy_hw_v7_2_ulps_exit);
    (((*(phy)).ops).ulps_ops).get_lanes_in_ulps = Some(dsi_phy_hw_v7_2_get_lanes_in_ulps);
    (((*(phy)).ops).ulps_ops).is_lanes_in_ulps = Some(dsi_phy_hw_v7_2_is_lanes_in_ulps);
    ((*(phy)).ops).phy_timing_val = Some(dsi_phy_hw_timing_val_v7_2);
    ((*(phy)).ops).phy_lane_reset = Some(dsi_phy_hw_v7_2_lane_reset);
    ((*(phy)).ops).toggle_resync_fifo = Some(dsi_phy_hw_v7_2_toggle_resync_fifo);
    ((*(phy)).ops).reset_clk_en_sel = Some(dsi_phy_hw_v7_2_reset_clk_en_sel);
    (((*(phy)).ops).dyn_refresh_ops).dyn_refresh_config = Some(dsi_phy_hw_v7_2_dyn_refresh_config);
    (((*(phy)).ops).dyn_refresh_ops).dyn_refresh_pipe_delay = Some(dsi_phy_hw_v7_2_dyn_refresh_pipe_delay);
    (((*(phy)).ops).dyn_refresh_ops).dyn_refresh_helper = Some(dsi_phy_hw_v7_2_dyn_refresh_helper);
    (((*(phy)).ops).dyn_refresh_ops).dyn_refresh_trigger_sel = Some(dsi_phy_hw_v7_2_dyn_refresh_trigger_sel);
    (((*(phy)).ops).dyn_refresh_ops).cache_phy_timings = Some(dsi_phy_hw_v7_2_cache_phy_timings);
    ((*(phy)).ops).set_continuous_clk = Some(dsi_phy_hw_v7_2_set_continuous_clk);
    ((*(phy)).ops).commit_phy_timing = Some(dsi_phy_hw_v7_2_commit_phy_timing);
    ((*(phy)).ops).phy_idle_off = Some(dsi_phy_hw_v7_2_phy_idle_off);
    ((*(phy)).ops).get_phy_timing = Some(dsi_phy_hw_v7_2_get_phy_timing);
}

// source line 326
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_catalog_phy_setup(mut phy: *mut dsi_phy_hw, mut version: u32, mut index: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    if ((((version) == ((0 as u32)))) || (((version) >= ((((9 as i32)) as u32))))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Unsupported version: %d\n\0".as_ptr()) as *const u8), version);
        return ((524 as i32)).wrapping_neg();
    }
    (*(phy)).index = index;
    (*(phy)).version = version;
    set_bit((0 as i64), (((((&raw mut (*(phy)).feature_map)) as *mut u64)) as *mut u64));
    dsi_phy_timing_calc_init(phy, version);
    match ((version) as i128) {
        1 => '__kf_sw_1: {
            dsi_catalog_phy_3_0_init(phy);
            break '__kf_sw_1;
        },
        2 | 3 | 4 | 5 | 6 => '__kf_sw_1: {
            dsi_catalog_phy_4_0_init(phy);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            dsi_catalog_phy_5_0_init(phy);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            dsi_catalog_phy_7_2_init(phy);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((524 as i32)).wrapping_neg();
        },
    }
    return rc;
}

// source line 368
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_catalog_phy_pll_setup(mut phy: *mut dsi_phy_hw, mut pll_ver: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    if ((pll_ver) >= ((((4 as i32)) as u32))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Unsupported version: %d\n\0".as_ptr()) as *const u8), pll_ver);
        return ((95 as i32)).wrapping_neg();
    } else {
        if (*(phy)).phy_pll_bypass {
            return (0 as i32);
        }
    }
    match ((pll_ver) as i128) {
        2 => '__kf_sw_1: {
            ((*(phy)).ops).configure = Some(dsi_pll_5nm_configure);
            ((*(phy)).ops).pll_toggle = Some(dsi_pll_5nm_toggle);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            ((*(phy)).ops).configure = Some(dsi_pll_4nm_configure);
            ((*(phy)).ops).pll_toggle = Some(dsi_pll_4nm_toggle);
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            ((*(phy)).ops).configure = Some(dsi_pll_3nm_configure);
            ((*(phy)).ops).pll_toggle = Some(dsi_pll_3nm_toggle);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ((*(phy)).ops).configure = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, bool) -> i32>::None);
            ((*(phy)).ops).pll_toggle = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, bool) -> i32>::None);
            break '__kf_sw_1;
        },
    }
    return rc;
}

