// ===========================================================================
// LAYER 1: Module Core Logic — dp_pll_4nm
// Source: qcom/opensource/display-drivers/msm/dp/dp_pll_4nm.c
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
    pub static pll_params_v1: [dp_pll_params; 4] = unsafe { { let mut __init: [dp_pll_params; 4] = core::mem::zeroed();
__init[0].hsclk_sel = (((5 as i32)) as u32);
__init[0].integloop_gain0_mode0 = (((63 as i32)) as u32);
__init[0].integloop_gain1_mode0 = (0 as u32);
__init[0].lock_cmp_en = (((4 as i32)) as u32);
__init[0].phy_vco_div = (((1 as i32)) as u32);
__init[0].dec_start_mode0 = (((105 as i32)) as u32);
__init[0].div_frac_start1_mode0 = (0 as u32);
__init[0].div_frac_start2_mode0 = (((128 as i32)) as u32);
__init[0].div_frac_start3_mode0 = (((7 as i32)) as u32);
__init[0].lock_cmp1_mode0 = (((111 as i32)) as u32);
__init[0].lock_cmp2_mode0 = (((8 as i32)) as u32);
__init[0].ssc_step_size1_mode0 = (((69 as i32)) as u32);
__init[0].ssc_step_size2_mode0 = (((6 as i32)) as u32);
__init[0].ssc_per1 = (((54 as i32)) as u32);
__init[0].ssc_per2 = (((1 as i32)) as u32);
__init[0].cmp_code1_mode0 = (((226 as i32)) as u32);
__init[0].cmp_code2_mode0 = (((24 as i32)) as u32);
__init[0].pll_ivco = (((15 as i32)) as u32);
__init[0].bg_timer = (((14 as i32)) as u32);
__init[0].core_clk_en = (((31 as i32)) as u32);
__init[0].lane_offset_tx = (((10 as i32)) as u32);
__init[0].lane_offset_rx = (((17 as i32)) as u32);
__init[1].hsclk_sel = (((3 as i32)) as u32);
__init[1].integloop_gain0_mode0 = (((63 as i32)) as u32);
__init[1].integloop_gain1_mode0 = (0 as u32);
__init[1].lock_cmp_en = (((8 as i32)) as u32);
__init[1].phy_vco_div = (((1 as i32)) as u32);
__init[1].dec_start_mode0 = (((105 as i32)) as u32);
__init[1].div_frac_start1_mode0 = (0 as u32);
__init[1].div_frac_start2_mode0 = (((128 as i32)) as u32);
__init[1].div_frac_start3_mode0 = (((7 as i32)) as u32);
__init[1].lock_cmp1_mode0 = (((15 as i32)) as u32);
__init[1].lock_cmp2_mode0 = (((14 as i32)) as u32);
__init[1].ssc_step_size1_mode0 = (((19 as i32)) as u32);
__init[1].ssc_step_size2_mode0 = (((6 as i32)) as u32);
__init[1].ssc_per1 = (((64 as i32)) as u32);
__init[1].ssc_per2 = (((1 as i32)) as u32);
__init[1].cmp_code1_mode0 = (((226 as i32)) as u32);
__init[1].cmp_code2_mode0 = (((24 as i32)) as u32);
__init[1].pll_ivco = (((15 as i32)) as u32);
__init[1].bg_timer = (((14 as i32)) as u32);
__init[1].core_clk_en = (((31 as i32)) as u32);
__init[1].lane_offset_tx = (((10 as i32)) as u32);
__init[1].lane_offset_rx = (((17 as i32)) as u32);
__init[2].hsclk_sel = (((1 as i32)) as u32);
__init[2].integloop_gain0_mode0 = (((63 as i32)) as u32);
__init[2].integloop_gain1_mode0 = (0 as u32);
__init[2].lock_cmp_en = (((8 as i32)) as u32);
__init[2].phy_vco_div = (((2 as i32)) as u32);
__init[2].dec_start_mode0 = (((140 as i32)) as u32);
__init[2].div_frac_start1_mode0 = (0 as u32);
__init[2].div_frac_start2_mode0 = (0 as u32);
__init[2].div_frac_start3_mode0 = (((10 as i32)) as u32);
__init[2].lock_cmp1_mode0 = (((31 as i32)) as u32);
__init[2].lock_cmp2_mode0 = (((28 as i32)) as u32);
__init[2].ssc_step_size1_mode0 = (((26 as i32)) as u32);
__init[2].ssc_step_size2_mode0 = (((8 as i32)) as u32);
__init[2].ssc_per1 = (((64 as i32)) as u32);
__init[2].ssc_per2 = (((1 as i32)) as u32);
__init[2].cmp_code1_mode0 = (((46 as i32)) as u32);
__init[2].cmp_code2_mode0 = (((33 as i32)) as u32);
__init[2].pll_ivco = (((15 as i32)) as u32);
__init[2].bg_timer = (((14 as i32)) as u32);
__init[2].core_clk_en = (((31 as i32)) as u32);
__init[2].lane_offset_tx = (((10 as i32)) as u32);
__init[2].lane_offset_rx = (((17 as i32)) as u32);
__init[3].hsclk_sel = (0 as u32);
__init[3].integloop_gain0_mode0 = (((63 as i32)) as u32);
__init[3].integloop_gain1_mode0 = (0 as u32);
__init[3].lock_cmp_en = (((8 as i32)) as u32);
__init[3].phy_vco_div = (0 as u32);
__init[3].dec_start_mode0 = (((105 as i32)) as u32);
__init[3].div_frac_start1_mode0 = (0 as u32);
__init[3].div_frac_start2_mode0 = (((128 as i32)) as u32);
__init[3].div_frac_start3_mode0 = (((7 as i32)) as u32);
__init[3].lock_cmp1_mode0 = (((47 as i32)) as u32);
__init[3].lock_cmp2_mode0 = (((42 as i32)) as u32);
__init[3].ssc_step_size1_mode0 = (((19 as i32)) as u32);
__init[3].ssc_step_size2_mode0 = (((6 as i32)) as u32);
__init[3].ssc_per1 = (((64 as i32)) as u32);
__init[3].ssc_per2 = (((1 as i32)) as u32);
__init[3].cmp_code1_mode0 = (((226 as i32)) as u32);
__init[3].cmp_code2_mode0 = (((24 as i32)) as u32);
__init[3].pll_ivco = (((15 as i32)) as u32);
__init[3].bg_timer = (((14 as i32)) as u32);
__init[3].core_clk_en = (((31 as i32)) as u32);
__init[3].lane_offset_tx = (((10 as i32)) as u32);
__init[3].lane_offset_rx = (((17 as i32)) as u32);
__init } };
    pub static pll_params_v1_1: [dp_pll_params; 4] = unsafe { { let mut __init: [dp_pll_params; 4] = core::mem::zeroed();
__init[0].hsclk_sel = (((5 as i32)) as u32);
__init[0].integloop_gain0_mode0 = (((63 as i32)) as u32);
__init[0].integloop_gain1_mode0 = (0 as u32);
__init[0].lock_cmp_en = (((4 as i32)) as u32);
__init[0].phy_vco_div = (((1 as i32)) as u32);
__init[0].dec_start_mode0 = (((52 as i32)) as u32);
__init[0].div_frac_start1_mode0 = (0 as u32);
__init[0].div_frac_start2_mode0 = (((192 as i32)) as u32);
__init[0].div_frac_start3_mode0 = (((11 as i32)) as u32);
__init[0].lock_cmp1_mode0 = (((55 as i32)) as u32);
__init[0].lock_cmp2_mode0 = (((4 as i32)) as u32);
__init[0].ssc_step_size1_mode0 = (((146 as i32)) as u32);
__init[0].ssc_step_size2_mode0 = (((1 as i32)) as u32);
__init[0].ssc_per1 = (((107 as i32)) as u32);
__init[0].ssc_per2 = (((2 as i32)) as u32);
__init[0].cmp_code1_mode0 = (((113 as i32)) as u32);
__init[0].cmp_code2_mode0 = (((12 as i32)) as u32);
__init[0].pll_ivco = (((15 as i32)) as u32);
__init[0].bg_timer = (((10 as i32)) as u32);
__init[0].core_clk_en = (((15 as i32)) as u32);
__init[0].lane_offset_tx = (((12 as i32)) as u32);
__init[0].lane_offset_rx = (((12 as i32)) as u32);
__init[1].hsclk_sel = (((3 as i32)) as u32);
__init[1].integloop_gain0_mode0 = (((63 as i32)) as u32);
__init[1].integloop_gain1_mode0 = (0 as u32);
__init[1].lock_cmp_en = (((8 as i32)) as u32);
__init[1].phy_vco_div = (((1 as i32)) as u32);
__init[1].dec_start_mode0 = (((52 as i32)) as u32);
__init[1].div_frac_start1_mode0 = (0 as u32);
__init[1].div_frac_start2_mode0 = (((192 as i32)) as u32);
__init[1].div_frac_start3_mode0 = (((11 as i32)) as u32);
__init[1].lock_cmp1_mode0 = (((7 as i32)) as u32);
__init[1].lock_cmp2_mode0 = (((7 as i32)) as u32);
__init[1].ssc_step_size1_mode0 = (((146 as i32)) as u32);
__init[1].ssc_step_size2_mode0 = (((1 as i32)) as u32);
__init[1].ssc_per1 = (((107 as i32)) as u32);
__init[1].ssc_per2 = (((2 as i32)) as u32);
__init[1].cmp_code1_mode0 = (((113 as i32)) as u32);
__init[1].cmp_code2_mode0 = (((12 as i32)) as u32);
__init[1].pll_ivco = (((15 as i32)) as u32);
__init[1].bg_timer = (((10 as i32)) as u32);
__init[1].core_clk_en = (((15 as i32)) as u32);
__init[1].lane_offset_tx = (((12 as i32)) as u32);
__init[1].lane_offset_rx = (((12 as i32)) as u32);
__init[2].hsclk_sel = (((1 as i32)) as u32);
__init[2].integloop_gain0_mode0 = (((63 as i32)) as u32);
__init[2].integloop_gain1_mode0 = (0 as u32);
__init[2].lock_cmp_en = (((8 as i32)) as u32);
__init[2].phy_vco_div = (((2 as i32)) as u32);
__init[2].dec_start_mode0 = (((70 as i32)) as u32);
__init[2].div_frac_start1_mode0 = (0 as u32);
__init[2].div_frac_start2_mode0 = (0 as u32);
__init[2].div_frac_start3_mode0 = (((5 as i32)) as u32);
__init[2].lock_cmp1_mode0 = (((15 as i32)) as u32);
__init[2].lock_cmp2_mode0 = (((14 as i32)) as u32);
__init[2].ssc_step_size1_mode0 = (((24 as i32)) as u32);
__init[2].ssc_step_size2_mode0 = (((2 as i32)) as u32);
__init[2].ssc_per1 = (((107 as i32)) as u32);
__init[2].ssc_per2 = (((2 as i32)) as u32);
__init[2].cmp_code1_mode0 = (((151 as i32)) as u32);
__init[2].cmp_code2_mode0 = (((16 as i32)) as u32);
__init[2].pll_ivco = (((15 as i32)) as u32);
__init[2].bg_timer = (((10 as i32)) as u32);
__init[2].core_clk_en = (((15 as i32)) as u32);
__init[2].lane_offset_tx = (((12 as i32)) as u32);
__init[2].lane_offset_rx = (((12 as i32)) as u32);
__init[3].hsclk_sel = (0 as u32);
__init[3].integloop_gain0_mode0 = (((63 as i32)) as u32);
__init[3].integloop_gain1_mode0 = (0 as u32);
__init[3].lock_cmp_en = (((8 as i32)) as u32);
__init[3].phy_vco_div = (0 as u32);
__init[3].dec_start_mode0 = (((52 as i32)) as u32);
__init[3].div_frac_start1_mode0 = (0 as u32);
__init[3].div_frac_start2_mode0 = (((192 as i32)) as u32);
__init[3].div_frac_start3_mode0 = (((11 as i32)) as u32);
__init[3].lock_cmp1_mode0 = (((23 as i32)) as u32);
__init[3].lock_cmp2_mode0 = (((21 as i32)) as u32);
__init[3].ssc_step_size1_mode0 = (((146 as i32)) as u32);
__init[3].ssc_step_size2_mode0 = (((1 as i32)) as u32);
__init[3].ssc_per1 = (((107 as i32)) as u32);
__init[3].ssc_per2 = (((2 as i32)) as u32);
__init[3].cmp_code1_mode0 = (((113 as i32)) as u32);
__init[3].cmp_code2_mode0 = (((12 as i32)) as u32);
__init[3].pll_ivco = (((15 as i32)) as u32);
__init[3].bg_timer = (((10 as i32)) as u32);
__init[3].core_clk_en = (((15 as i32)) as u32);
__init[3].lane_offset_tx = (((12 as i32)) as u32);
__init[3].lane_offset_rx = (((12 as i32)) as u32);
__init } };
    pub static pll_link_clk_ops: clk_ops = unsafe { { let mut __init: clk_ops = core::mem::zeroed();
__init.recalc_rate = Some(dp_pll_link_clk_recalc_rate);
__init.determine_rate = Some(dp_pll_link_clk_determine_rate);
__init } };
    pub static pll_vco_div_clk_ops: clk_ops = unsafe { { let mut __init: clk_ops = core::mem::zeroed();
__init.recalc_rate = Some(dp_pll_vco_div_clk_recalc_rate);
__init.determine_rate = Some(dp_pll_vco_div_clk_determine_rate);
__init } };
    pub static mut phy_pll_clks: [clk_init_data; 2] = unsafe { { let mut __init: [clk_init_data; 2] = core::mem::zeroed();
__init[0].name = ((b"_phy_pll_link_clk\0".as_ptr()) as *const u8);
__init[0].ops = (((&raw const (pll_link_clk_ops))) as *const clk_ops);
__init[1].name = ((b"_phy_pll_vco_div_clk\0".as_ptr()) as *const u8);
__init[1].ops = (((&raw const (pll_vco_div_clk_ops))) as *const clk_ops);
__init } };
}
use __globals::pll_params_v1;
use __globals::pll_params_v1_1;
use __globals::pll_link_clk_ops;
use __globals::pll_vco_div_clk_ops;
use __globals::phy_pll_clks;

// source line 151
unsafe extern "C" fn set_vco_div(mut pll: *mut dp_pll, mut rate: u64) -> i32 {
    let mut div: u32 = 0 as u32;
    let mut val: u32 = 0 as u32;
    if (!(!(pll).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if is_gdsc_disabled(pll) {
        return ((22 as i32)).wrapping_neg();
    }
    val = { readl_relaxed((((((((*(((*(pll)).io).dp_phy)).io).base) as *mut u8).wrapping_offset(((112 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void)) };
    { let __old = val; let __nv = (__old & ((((!((3 as i32)))) as u32))); val = __nv; __nv };
    match ((rate) as i128) {
        1620000 | 2700000 => '__kf_sw_1: {
            div = (((2 as i32)) as u32);
            { let __old = val; let __nv = (__old | ((((1 as i32)) as u32))); val = __nv; __nv };
            break '__kf_sw_1;
        },
        5400000 => '__kf_sw_1: {
            div = (((4 as i32)) as u32);
            { let __old = val; let __nv = (__old | ((((2 as i32)) as u32))); val = __nv; __nv };
            break '__kf_sw_1;
        },
        8100000 => '__kf_sw_1: {
            div = (((6 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((22 as i32)).wrapping_neg();
        },
    }
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]DP_PHY_VCO_DIV, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_phy)).io).base) as u64)).wrapping_add((((112 as i32)) as u64))), val);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]DP_PHY_VCO_DIV, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_phy)).io).base) as u64)).wrapping_add((((112 as i32)) as u64))), val);
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"set_vco_div\0".as_ptr()) as *const u8), (183 as i32), (4 as i32), (((((*(((*(pll)).io).dp_phy)).io).base) as *mut u8).wrapping_offset(((112 as i32)) as isize) as *mut core::ffi::c_void), val, (3235823343 as u32));
writel_relaxed(val, (((((((*(((*(pll)).io).dp_phy)).io).base) as *mut u8).wrapping_offset(((112 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    clk_set_rate((*((*((*(pll)).clk_data)).clks).wrapping_offset(((0 as i32)) as isize)), { let __a: u64 = (*(pll)).vco_rate; let __b: u64 = (((10 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b });
    clk_set_rate((*((*((*(pll)).clk_data)).clks).wrapping_offset(((1 as i32)) as isize)), { let __a: u64 = (*(pll)).vco_rate; let __b: u64 = ((div) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b });
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]val=%#x div=%x link_clk rate=%lu vco_div_clk rate=%lu\n\0".as_ptr()) as *const u8), (*(get_current())).pid, val, div, { let __a: u64 = (*(pll)).vco_rate; let __b: u64 = (((10 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }, { let __a: u64 = (*(pll)).vco_rate; let __b: u64 = ((div) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b });
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]val=%#x div=%x link_clk rate=%lu vco_div_clk rate=%lu\n\0".as_ptr()) as *const u8), (*(get_current())).pid, val, div, { let __a: u64 = (*(pll)).vco_rate; let __b: u64 = (((10 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }, { let __a: u64 = (*(pll)).vco_rate; let __b: u64 = ((div) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b });
            } else {
                (0 as i32);
            }
        }
    }
    return (0 as i32);
}

// source line 201
unsafe extern "C" fn dp_vco_pll_init_db_4nm(mut pdb: *mut dp_pll_db, mut rate: u64) -> i32 {
    let mut pll: *mut dp_pll = (*(pdb)).pll;
    let mut spare_value: u32 = (0 as u32);
    spare_value = { readl_relaxed((((((((*(((*(pll)).io).dp_phy)).io).base) as *mut u8).wrapping_offset(((200 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void)) };
    (*(pdb)).lane_cnt = ((((spare_value) & ((((15 as i32)) as u32)))) as u8);
    (*(pdb)).orientation = ((((((spare_value) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))) as u8);
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]spare_value=0x%x, ln_cnt=0x%x, orientation=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, spare_value, (((*(pdb)).lane_cnt) as i32), (((*(pdb)).orientation) as i32));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]spare_value=0x%x, ln_cnt=0x%x, orientation=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, spare_value, (((*(pdb)).lane_cnt) as i32), (((*(pdb)).orientation) as i32));
            } else {
                (0 as i32);
            }
        }
    }
    match ((rate) as i128) {
        1620000 => '__kf_sw_1: {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[d][%-4d]VCO rate: %ld\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (9720000 as u64));
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]VCO rate: %ld\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (9720000 as u64));
                    } else {
                        (0 as i32);
                    }
                }
            }
            (*(pdb)).rate_idx = (0 as u32);
            break '__kf_sw_1;
        },
        2700000 => '__kf_sw_1: {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[d][%-4d]VCO rate: %ld\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (10800000 as u64));
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]VCO rate: %ld\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (10800000 as u64));
                    } else {
                        (0 as i32);
                    }
                }
            }
            (*(pdb)).rate_idx = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        5400000 => '__kf_sw_1: {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[d][%-4d]VCO rate: %ld\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (10800000 as u64));
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]VCO rate: %ld\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (10800000 as u64));
                    } else {
                        (0 as i32);
                    }
                }
            }
            (*(pdb)).rate_idx = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        8100000 => '__kf_sw_1: {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[d][%-4d]VCO rate: %ld\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (8100000 as u64));
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]VCO rate: %ld\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (8100000 as u64));
                    } else {
                        (0 as i32);
                    }
                }
            }
            (*(pdb)).rate_idx = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]unsupported rate %ld\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rate);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]unsupported rate %ld\n\0".as_ptr()) as *const u8), ((b"dp_vco_pll_init_db_4nm\0".as_ptr()) as *const u8), (*(get_current())).pid, rate) };
            }
            return ((22 as i32)).wrapping_neg();
        },
    }
    return (0 as i32);
}

// source line 238
unsafe extern "C" fn dp_config_vco_rate_4nm(mut pll: *mut dp_pll, mut rate: u64) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut pdb: *mut dp_pll_db = (((&raw mut (*(pll)).pll_db)) as *mut dp_pll_db);
    let mut params: *const dp_pll_params = (core::ptr::null_mut::<core::ffi::c_void>() as *const dp_pll_params);
    rc = dp_vco_pll_init_db_4nm(pdb, rate);
    if ((rc) < ((0 as i32))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]VCO Init DB failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]VCO Init DB failed\n\0".as_ptr()) as *const u8), ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return rc;
    }
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]DP_PHY_CFG_1, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_phy)).io).base) as u64)).wrapping_add((((20 as i32)) as u64))), (15 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]DP_PHY_CFG_1, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_phy)).io).base) as u64)).wrapping_add((((20 as i32)) as u64))), (15 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (251 as i32), (4 as i32), (((((*(((*(pll)).io).dp_phy)).io).base) as *mut u8).wrapping_offset(((20 as i32)) as isize) as *mut core::ffi::c_void), (15 as i32), (3235823343 as u32));
writel_relaxed((((15 as i32)) as u32), (((((((*(((*(pll)).io).dp_phy)).io).base) as *mut u8).wrapping_offset(((20 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    if (((((*(pdb)).lane_cnt) as i32)) != ((4 as i32))) {
        if (((((*(pdb)).orientation) as i32)) == ((2 as i32))) {
            { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]DP_PHY_PD_CTL, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_phy)).io).base) as u64)).wrapping_add((((24 as i32)) as u64))), (109 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]DP_PHY_PD_CTL, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_phy)).io).base) as u64)).wrapping_add((((24 as i32)) as u64))), (109 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (255 as i32), (4 as i32), (((((*(((*(pll)).io).dp_phy)).io).base) as *mut u8).wrapping_offset(((24 as i32)) as isize) as *mut core::ffi::c_void), (109 as i32), (3235823343 as u32));
writel_relaxed((((109 as i32)) as u32), (((((((*(((*(pll)).io).dp_phy)).io).base) as *mut u8).wrapping_offset(((24 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
        } else {
            { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]DP_PHY_PD_CTL, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_phy)).io).base) as u64)).wrapping_add((((24 as i32)) as u64))), (117 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]DP_PHY_PD_CTL, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_phy)).io).base) as u64)).wrapping_add((((24 as i32)) as u64))), (117 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (257 as i32), (4 as i32), (((((*(((*(pll)).io).dp_phy)).io).base) as *mut u8).wrapping_offset(((24 as i32)) as isize) as *mut core::ffi::c_void), (117 as i32), (3235823343 as u32));
writel_relaxed((((117 as i32)) as u32), (((((((*(((*(pll)).io).dp_phy)).io).base) as *mut u8).wrapping_offset(((24 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
        }
    } else {
        { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]DP_PHY_PD_CTL, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_phy)).io).base) as u64)).wrapping_add((((24 as i32)) as u64))), (125 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]DP_PHY_PD_CTL, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_phy)).io).base) as u64)).wrapping_add((((24 as i32)) as u64))), (125 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (259 as i32), (4 as i32), (((((*(((*(pll)).io).dp_phy)).io).base) as *mut u8).wrapping_offset(((24 as i32)) as isize) as *mut core::ffi::c_void), (125 as i32), (3235823343 as u32));
writel_relaxed((((125 as i32)) as u32), (((((((*(((*(pll)).io).dp_phy)).io).base) as *mut u8).wrapping_offset(((24 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    }
    if (((*(pdb)).rate_idx) < ((((4 as i32)) as u32))) {
        params = (((((*(pdb)).pll_params).wrapping_offset(((*(pdb)).rate_idx) as isize))) as *const dp_pll_params);
    } else {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]link rate not set\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]link rate not set\n\0".as_ptr()) as *const u8), ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]QSERDES_COM_SVS_MODE_CLK_SEL, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((380 as i32)) as u64))), (21 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]QSERDES_COM_SVS_MODE_CLK_SEL, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((380 as i32)) as u64))), (21 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (272 as i32), (4 as i32), (((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((380 as i32)) as isize) as *mut core::ffi::c_void), (21 as i32), (3235823343 as u32));
writel_relaxed((((21 as i32)) as u32), (((((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((380 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]QSERDES_COM_SYSCLK_EN_SEL, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((272 as i32)) as u64))), (59 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]QSERDES_COM_SYSCLK_EN_SEL, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((272 as i32)) as u64))), (59 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (273 as i32), (4 as i32), (((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((272 as i32)) as isize) as *mut core::ffi::c_void), (59 as i32), (3235823343 as u32));
writel_relaxed((((59 as i32)) as u32), (((((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((272 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]QSERDES_COM_SYS_CLK_CTRL, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((228 as i32)) as u64))), (2 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]QSERDES_COM_SYS_CLK_CTRL, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((228 as i32)) as u64))), (2 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (274 as i32), (4 as i32), (((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((228 as i32)) as isize) as *mut core::ffi::c_void), (2 as i32), (3235823343 as u32));
writel_relaxed((((2 as i32)) as u32), (((((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((228 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]QSERDES_COM_CLK_ENABLE1, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((224 as i32)) as u64))), (12 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]QSERDES_COM_CLK_ENABLE1, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((224 as i32)) as u64))), (12 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (275 as i32), (4 as i32), (((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((224 as i32)) as isize) as *mut core::ffi::c_void), (12 as i32), (3235823343 as u32));
writel_relaxed((((12 as i32)) as u32), (((((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((224 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]QSERDES_COM_SYSCLK_BUF_ENABLE, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((232 as i32)) as u64))), (6 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]QSERDES_COM_SYSCLK_BUF_ENABLE, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((232 as i32)) as u64))), (6 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (276 as i32), (4 as i32), (((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((232 as i32)) as isize) as *mut core::ffi::c_void), (6 as i32), (3235823343 as u32));
writel_relaxed((((6 as i32)) as u32), (((((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((232 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]QSERDES_COM_CLK_SEL, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((356 as i32)) as u64))), (48 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]QSERDES_COM_CLK_SEL, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((356 as i32)) as u64))), (48 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (277 as i32), (4 as i32), (((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((356 as i32)) as isize) as *mut core::ffi::c_void), (48 as i32), (3235823343 as u32));
writel_relaxed((((48 as i32)) as u32), (((((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((356 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]QSERDES_COM_PLL_IVCO, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((244 as i32)) as u64))), (*(params)).pll_ivco);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]QSERDES_COM_PLL_IVCO, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((244 as i32)) as u64))), (*(params)).pll_ivco);
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (282 as i32), (4 as i32), (((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((244 as i32)) as isize) as *mut core::ffi::c_void), (*(params)).pll_ivco, (3235823343 as u32));
writel_relaxed((*(params)).pll_ivco, (((((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((244 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]QSERDES_COM_PLL_CCTRL_MODE0, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((120 as i32)) as u64))), (54 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]QSERDES_COM_PLL_CCTRL_MODE0, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((120 as i32)) as u64))), (54 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (283 as i32), (4 as i32), (((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((120 as i32)) as isize) as *mut core::ffi::c_void), (54 as i32), (3235823343 as u32));
writel_relaxed((((54 as i32)) as u32), (((((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((120 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]QSERDES_COM_PLL_RCTRL_MODE0, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((116 as i32)) as u64))), (22 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]QSERDES_COM_PLL_RCTRL_MODE0, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((116 as i32)) as u64))), (22 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (284 as i32), (4 as i32), (((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((116 as i32)) as isize) as *mut core::ffi::c_void), (22 as i32), (3235823343 as u32));
writel_relaxed((((22 as i32)) as u32), (((((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((116 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]QSERDES_COM_CP_CTRL_MODE0, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((112 as i32)) as u64))), (6 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]QSERDES_COM_CP_CTRL_MODE0, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((112 as i32)) as u64))), (6 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (285 as i32), (4 as i32), (((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((112 as i32)) as isize) as *mut core::ffi::c_void), (6 as i32), (3235823343 as u32));
writel_relaxed((((6 as i32)) as u32), (((((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((112 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]QSERDES_COM_HSCLK_SEL_1, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((60 as i32)) as u64))), (*(params)).hsclk_sel);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]QSERDES_COM_HSCLK_SEL_1, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((60 as i32)) as u64))), (*(params)).hsclk_sel);
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (290 as i32), (4 as i32), (((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((60 as i32)) as isize) as *mut core::ffi::c_void), (*(params)).hsclk_sel, (3235823343 as u32));
writel_relaxed((*(params)).hsclk_sel, (((((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((60 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]QSERDES_COM_DEC_START_MODE0, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((136 as i32)) as u64))), (*(params)).dec_start_mode0);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]QSERDES_COM_DEC_START_MODE0, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((136 as i32)) as u64))), (*(params)).dec_start_mode0);
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (291 as i32), (4 as i32), (((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((136 as i32)) as isize) as *mut core::ffi::c_void), (*(params)).dec_start_mode0, (3235823343 as u32));
writel_relaxed((*(params)).dec_start_mode0, (((((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((136 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]QSERDES_COM_DIV_FRAC_START1_MODE0, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((144 as i32)) as u64))), (*(params)).div_frac_start1_mode0);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]QSERDES_COM_DIV_FRAC_START1_MODE0, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((144 as i32)) as u64))), (*(params)).div_frac_start1_mode0);
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (293 as i32), (4 as i32), (((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((144 as i32)) as isize) as *mut core::ffi::c_void), (*(params)).div_frac_start1_mode0, (3235823343 as u32));
writel_relaxed((*(params)).div_frac_start1_mode0, (((((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((144 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]QSERDES_COM_DIV_FRAC_START2_MODE0, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((148 as i32)) as u64))), (*(params)).div_frac_start2_mode0);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]QSERDES_COM_DIV_FRAC_START2_MODE0, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((148 as i32)) as u64))), (*(params)).div_frac_start2_mode0);
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (295 as i32), (4 as i32), (((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((148 as i32)) as isize) as *mut core::ffi::c_void), (*(params)).div_frac_start2_mode0, (3235823343 as u32));
writel_relaxed((*(params)).div_frac_start2_mode0, (((((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((148 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]QSERDES_COM_DIV_FRAC_START3_MODE0, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((152 as i32)) as u64))), (*(params)).div_frac_start3_mode0);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]QSERDES_COM_DIV_FRAC_START3_MODE0, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((152 as i32)) as u64))), (*(params)).div_frac_start3_mode0);
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (297 as i32), (4 as i32), (((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((152 as i32)) as isize) as *mut core::ffi::c_void), (*(params)).div_frac_start3_mode0, (3235823343 as u32));
writel_relaxed((*(params)).div_frac_start3_mode0, (((((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((152 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]QSERDES_COM_LOCK_CMP1_MODE0, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((128 as i32)) as u64))), (*(params)).lock_cmp1_mode0);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]QSERDES_COM_LOCK_CMP1_MODE0, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((128 as i32)) as u64))), (*(params)).lock_cmp1_mode0);
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (298 as i32), (4 as i32), (((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((128 as i32)) as isize) as *mut core::ffi::c_void), (*(params)).lock_cmp1_mode0, (3235823343 as u32));
writel_relaxed((*(params)).lock_cmp1_mode0, (((((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((128 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]QSERDES_COM_LOCK_CMP2_MODE0, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((132 as i32)) as u64))), (*(params)).lock_cmp2_mode0);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]QSERDES_COM_LOCK_CMP2_MODE0, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((132 as i32)) as u64))), (*(params)).lock_cmp2_mode0);
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (299 as i32), (4 as i32), (((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((132 as i32)) as isize) as *mut core::ffi::c_void), (*(params)).lock_cmp2_mode0, (3235823343 as u32));
writel_relaxed((*(params)).lock_cmp2_mode0, (((((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((132 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]QSERDES_COM_LOCK_CMP_EN, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((288 as i32)) as u64))), (*(params)).lock_cmp_en);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]QSERDES_COM_LOCK_CMP_EN, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((288 as i32)) as u64))), (*(params)).lock_cmp_en);
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (300 as i32), (4 as i32), (((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((288 as i32)) as isize) as *mut core::ffi::c_void), (*(params)).lock_cmp_en, (3235823343 as u32));
writel_relaxed((*(params)).lock_cmp_en, (((((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((288 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]DP_PHY_VCO_DIV, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_phy)).io).base) as u64)).wrapping_add((((112 as i32)) as u64))), (*(params)).phy_vco_div);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]DP_PHY_VCO_DIV, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_phy)).io).base) as u64)).wrapping_add((((112 as i32)) as u64))), (*(params)).phy_vco_div);
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (301 as i32), (4 as i32), (((((*(((*(pll)).io).dp_phy)).io).base) as *mut u8).wrapping_offset(((112 as i32)) as isize) as *mut core::ffi::c_void), (*(params)).phy_vco_div, (3235823343 as u32));
writel_relaxed((*(params)).phy_vco_div, (((((((*(((*(pll)).io).dp_phy)).io).base) as *mut u8).wrapping_offset(((112 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]QSERDES_COM_CMN_CONFIG_1, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((372 as i32)) as u64))), (18 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]QSERDES_COM_CMN_CONFIG_1, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((372 as i32)) as u64))), (18 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (305 as i32), (4 as i32), (((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((372 as i32)) as isize) as *mut core::ffi::c_void), (18 as i32), (3235823343 as u32));
writel_relaxed((((18 as i32)) as u32), (((((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((372 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]QSERDES_COM_INTEGLOOP_GAIN0_MODE0, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((160 as i32)) as u64))), (*(params)).integloop_gain0_mode0);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]QSERDES_COM_INTEGLOOP_GAIN0_MODE0, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((160 as i32)) as u64))), (*(params)).integloop_gain0_mode0);
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (307 as i32), (4 as i32), (((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((160 as i32)) as isize) as *mut core::ffi::c_void), (*(params)).integloop_gain0_mode0, (3235823343 as u32));
writel_relaxed((*(params)).integloop_gain0_mode0, (((((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((160 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]QSERDES_COM_INTEGLOOP_GAIN1_MODE0, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((164 as i32)) as u64))), (*(params)).integloop_gain1_mode0);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]QSERDES_COM_INTEGLOOP_GAIN1_MODE0, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((164 as i32)) as u64))), (*(params)).integloop_gain1_mode0);
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (309 as i32), (4 as i32), (((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((164 as i32)) as isize) as *mut core::ffi::c_void), (*(params)).integloop_gain1_mode0, (3235823343 as u32));
writel_relaxed((*(params)).integloop_gain1_mode0, (((((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((164 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]QSERDES_COM_VCO_TUNE_MAP, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((320 as i32)) as u64))), (0 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]QSERDES_COM_VCO_TUNE_MAP, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((320 as i32)) as u64))), (0 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (310 as i32), (4 as i32), (((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((320 as i32)) as isize) as *mut core::ffi::c_void), (0 as i32), (3235823343 as u32));
writel_relaxed((0 as u32), (((((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((320 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]QSERDES_COM_BG_TIMER, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((188 as i32)) as u64))), (*(params)).bg_timer);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]QSERDES_COM_BG_TIMER, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((188 as i32)) as u64))), (*(params)).bg_timer);
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (314 as i32), (4 as i32), (((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((188 as i32)) as isize) as *mut core::ffi::c_void), (*(params)).bg_timer, (3235823343 as u32));
writel_relaxed((*(params)).bg_timer, (((((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((188 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]QSERDES_COM_CORECLK_DIV_MODE0, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((124 as i32)) as u64))), (20 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]QSERDES_COM_CORECLK_DIV_MODE0, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((124 as i32)) as u64))), (20 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (315 as i32), (4 as i32), (((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((124 as i32)) as isize) as *mut core::ffi::c_void), (20 as i32), (3235823343 as u32));
writel_relaxed((((20 as i32)) as u32), (((((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((124 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]QSERDES_COM_VCO_TUNE_CTRL, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((316 as i32)) as u64))), (0 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]QSERDES_COM_VCO_TUNE_CTRL, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((316 as i32)) as u64))), (0 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (316 as i32), (4 as i32), (((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((316 as i32)) as isize) as *mut core::ffi::c_void), (0 as i32), (3235823343 as u32));
writel_relaxed((0 as u32), (((((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((316 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    if (*(pll)).bonding_en {
        { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]QSERDES_COM_BIAS_EN_CLKBUFLR_EN, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((220 as i32)) as u64))), (31 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]QSERDES_COM_BIAS_EN_CLKBUFLR_EN, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((220 as i32)) as u64))), (31 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (319 as i32), (4 as i32), (((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((220 as i32)) as isize) as *mut core::ffi::c_void), (31 as i32), (3235823343 as u32));
writel_relaxed((((31 as i32)) as u32), (((((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((220 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    } else {
        { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]QSERDES_COM_BIAS_EN_CLKBUFLR_EN, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((220 as i32)) as u64))), (23 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]QSERDES_COM_BIAS_EN_CLKBUFLR_EN, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((220 as i32)) as u64))), (23 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (321 as i32), (4 as i32), (((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((220 as i32)) as isize) as *mut core::ffi::c_void), (23 as i32), (3235823343 as u32));
writel_relaxed((((23 as i32)) as u32), (((((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((220 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    }
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]QSERDES_COM_CORE_CLK_EN, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((368 as i32)) as u64))), (*(params)).core_clk_en);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]QSERDES_COM_CORE_CLK_EN, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((368 as i32)) as u64))), (*(params)).core_clk_en);
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (323 as i32), (4 as i32), (((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((368 as i32)) as isize) as *mut core::ffi::c_void), (*(params)).core_clk_en, (3235823343 as u32));
writel_relaxed((*(params)).core_clk_en, (((((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((368 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]QSERDES_COM_BIN_VCOCAL_CMP_CODE1_MODE0, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((88 as i32)) as u64))), (*(params)).cmp_code1_mode0);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]QSERDES_COM_BIN_VCOCAL_CMP_CODE1_MODE0, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((88 as i32)) as u64))), (*(params)).cmp_code1_mode0);
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (325 as i32), (4 as i32), (((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((88 as i32)) as isize) as *mut core::ffi::c_void), (*(params)).cmp_code1_mode0, (3235823343 as u32));
writel_relaxed((*(params)).cmp_code1_mode0, (((((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((88 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]QSERDES_COM_BIN_VCOCAL_CMP_CODE2_MODE0, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((92 as i32)) as u64))), (*(params)).cmp_code2_mode0);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]QSERDES_COM_BIN_VCOCAL_CMP_CODE2_MODE0, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((92 as i32)) as u64))), (*(params)).cmp_code2_mode0);
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (327 as i32), (4 as i32), (((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((92 as i32)) as isize) as *mut core::ffi::c_void), (*(params)).cmp_code2_mode0, (3235823343 as u32));
writel_relaxed((*(params)).cmp_code2_mode0, (((((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((92 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    if (*(pll)).ssc_en {
        { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]QSERDES_COM_SSC_EN_CENTER, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((192 as i32)) as u64))), (1 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]QSERDES_COM_SSC_EN_CENTER, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((192 as i32)) as u64))), (1 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (332 as i32), (4 as i32), (((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((192 as i32)) as isize) as *mut core::ffi::c_void), (1 as i32), (3235823343 as u32));
writel_relaxed((((1 as i32)) as u32), (((((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((192 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
        { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]QSERDES_COM_SSC_ADJ_PER1, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((196 as i32)) as u64))), (0 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]QSERDES_COM_SSC_ADJ_PER1, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((196 as i32)) as u64))), (0 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (333 as i32), (4 as i32), (((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((196 as i32)) as isize) as *mut core::ffi::c_void), (0 as i32), (3235823343 as u32));
writel_relaxed((0 as u32), (((((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((196 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
        { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]QSERDES_COM_SSC_PER1, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((204 as i32)) as u64))), (*(params)).ssc_per1);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]QSERDES_COM_SSC_PER1, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((204 as i32)) as u64))), (*(params)).ssc_per1);
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (334 as i32), (4 as i32), (((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((204 as i32)) as isize) as *mut core::ffi::c_void), (*(params)).ssc_per1, (3235823343 as u32));
writel_relaxed((*(params)).ssc_per1, (((((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((204 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
        { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]QSERDES_COM_SSC_PER2, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((208 as i32)) as u64))), (*(params)).ssc_per2);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]QSERDES_COM_SSC_PER2, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((208 as i32)) as u64))), (*(params)).ssc_per2);
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (335 as i32), (4 as i32), (((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((208 as i32)) as isize) as *mut core::ffi::c_void), (*(params)).ssc_per2, (3235823343 as u32));
writel_relaxed((*(params)).ssc_per2, (((((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((208 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
        { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]QSERDES_COM_SSC_STEP_SIZE1_MODE0, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((96 as i32)) as u64))), (*(params)).ssc_step_size1_mode0);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]QSERDES_COM_SSC_STEP_SIZE1_MODE0, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((96 as i32)) as u64))), (*(params)).ssc_step_size1_mode0);
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (337 as i32), (4 as i32), (((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((96 as i32)) as isize) as *mut core::ffi::c_void), (*(params)).ssc_step_size1_mode0, (3235823343 as u32));
writel_relaxed((*(params)).ssc_step_size1_mode0, (((((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((96 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
        { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]QSERDES_COM_SSC_STEP_SIZE2_MODE0, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((100 as i32)) as u64))), (*(params)).ssc_step_size2_mode0);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]QSERDES_COM_SSC_STEP_SIZE2_MODE0, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((100 as i32)) as u64))), (*(params)).ssc_step_size2_mode0);
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (339 as i32), (4 as i32), (((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((100 as i32)) as isize) as *mut core::ffi::c_void), (*(params)).ssc_step_size2_mode0, (3235823343 as u32));
writel_relaxed((*(params)).ssc_step_size2_mode0, (((((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((100 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    }
    if (((((*(pdb)).orientation) as i32)) == ((2 as i32))) {
        { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]DP_PHY_MODE, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_phy)).io).base) as u64)).wrapping_add((((28 as i32)) as u64))), (76 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]DP_PHY_MODE, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_phy)).io).base) as u64)).wrapping_add((((28 as i32)) as u64))), (76 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (343 as i32), (4 as i32), (((((*(((*(pll)).io).dp_phy)).io).base) as *mut u8).wrapping_offset(((28 as i32)) as isize) as *mut core::ffi::c_void), (76 as i32), (3235823343 as u32));
writel_relaxed((((76 as i32)) as u32), (((((((*(((*(pll)).io).dp_phy)).io).base) as *mut u8).wrapping_offset(((28 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    } else {
        { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]DP_PHY_MODE, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_phy)).io).base) as u64)).wrapping_add((((28 as i32)) as u64))), (92 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]DP_PHY_MODE, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_phy)).io).base) as u64)).wrapping_add((((28 as i32)) as u64))), (92 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (345 as i32), (4 as i32), (((((*(((*(pll)).io).dp_phy)).io).base) as *mut u8).wrapping_offset(((28 as i32)) as isize) as *mut core::ffi::c_void), (92 as i32), (3235823343 as u32));
writel_relaxed((((92 as i32)) as u32), (((((((*(((*(pll)).io).dp_phy)).io).base) as *mut u8).wrapping_offset(((28 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    }
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]DP_PHY_AUX_CFG1, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_phy)).io).base) as u64)).wrapping_add((((36 as i32)) as u64))), (19 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]DP_PHY_AUX_CFG1, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_phy)).io).base) as u64)).wrapping_add((((36 as i32)) as u64))), (19 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (347 as i32), (4 as i32), (((((*(((*(pll)).io).dp_phy)).io).base) as *mut u8).wrapping_offset(((36 as i32)) as isize) as *mut core::ffi::c_void), (19 as i32), (3235823343 as u32));
writel_relaxed((((19 as i32)) as u32), (((((((*(((*(pll)).io).dp_phy)).io).base) as *mut u8).wrapping_offset(((36 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]DP_PHY_AUX_CFG2, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_phy)).io).base) as u64)).wrapping_add((((40 as i32)) as u64))), (164 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]DP_PHY_AUX_CFG2, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_phy)).io).base) as u64)).wrapping_add((((40 as i32)) as u64))), (164 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (348 as i32), (4 as i32), (((((*(((*(pll)).io).dp_phy)).io).base) as *mut u8).wrapping_offset(((40 as i32)) as isize) as *mut core::ffi::c_void), (164 as i32), (3235823343 as u32));
writel_relaxed((((164 as i32)) as u32), (((((((*(((*(pll)).io).dp_phy)).io).base) as *mut u8).wrapping_offset(((40 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]DP_PHY_TX0_TX1_LANE_CTL, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_phy)).io).base) as u64)).wrapping_add((((120 as i32)) as u64))), (5 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]DP_PHY_TX0_TX1_LANE_CTL, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_phy)).io).base) as u64)).wrapping_add((((120 as i32)) as u64))), (5 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (353 as i32), (4 as i32), (((((*(((*(pll)).io).dp_phy)).io).base) as *mut u8).wrapping_offset(((120 as i32)) as isize) as *mut core::ffi::c_void), (5 as i32), (3235823343 as u32));
writel_relaxed((((5 as i32)) as u32), (((((((*(((*(pll)).io).dp_phy)).io).base) as *mut u8).wrapping_offset(((120 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]DP_VMODE_CTRL1, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_ln_tx0)).io).base) as u64)).wrapping_add((((200 as i32)) as u64))), (64 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]DP_VMODE_CTRL1, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_ln_tx0)).io).base) as u64)).wrapping_add((((200 as i32)) as u64))), (64 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (354 as i32), (4 as i32), (((((*(((*(pll)).io).dp_ln_tx0)).io).base) as *mut u8).wrapping_offset(((200 as i32)) as isize) as *mut core::ffi::c_void), (64 as i32), (3235823343 as u32));
writel_relaxed((((64 as i32)) as u32), (((((((*(((*(pll)).io).dp_ln_tx0)).io).base) as *mut u8).wrapping_offset(((200 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]TXn_PRE_STALL_LDO_BOOST_EN, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_ln_tx0)).io).base) as u64)).wrapping_add((((32 as i32)) as u64))), (48 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]TXn_PRE_STALL_LDO_BOOST_EN, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_ln_tx0)).io).base) as u64)).wrapping_add((((32 as i32)) as u64))), (48 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (355 as i32), (4 as i32), (((((*(((*(pll)).io).dp_ln_tx0)).io).base) as *mut u8).wrapping_offset(((32 as i32)) as isize) as *mut core::ffi::c_void), (48 as i32), (3235823343 as u32));
writel_relaxed((((48 as i32)) as u32), (((((((*(((*(pll)).io).dp_ln_tx0)).io).base) as *mut u8).wrapping_offset(((32 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]TXn_INTERFACE_SELECT, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_ln_tx0)).io).base) as u64)).wrapping_add((((44 as i32)) as u64))), (59 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]TXn_INTERFACE_SELECT, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_ln_tx0)).io).base) as u64)).wrapping_add((((44 as i32)) as u64))), (59 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (356 as i32), (4 as i32), (((((*(((*(pll)).io).dp_ln_tx0)).io).base) as *mut u8).wrapping_offset(((44 as i32)) as isize) as *mut core::ffi::c_void), (59 as i32), (3235823343 as u32));
writel_relaxed((((59 as i32)) as u32), (((((((*(((*(pll)).io).dp_ln_tx0)).io).base) as *mut u8).wrapping_offset(((44 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]TXn_CLKBUF_ENABLE, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_ln_tx0)).io).base) as u64)).wrapping_add((((8 as i32)) as u64))), (15 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]TXn_CLKBUF_ENABLE, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_ln_tx0)).io).base) as u64)).wrapping_add((((8 as i32)) as u64))), (15 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (357 as i32), (4 as i32), (((((*(((*(pll)).io).dp_ln_tx0)).io).base) as *mut u8).wrapping_offset(((8 as i32)) as isize) as *mut core::ffi::c_void), (15 as i32), (3235823343 as u32));
writel_relaxed((((15 as i32)) as u32), (((((((*(((*(pll)).io).dp_ln_tx0)).io).base) as *mut u8).wrapping_offset(((8 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]TXn_RESET_TSYNC_EN, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_ln_tx0)).io).base) as u64)).wrapping_add((((28 as i32)) as u64))), (3 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]TXn_RESET_TSYNC_EN, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_ln_tx0)).io).base) as u64)).wrapping_add((((28 as i32)) as u64))), (3 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (358 as i32), (4 as i32), (((((*(((*(pll)).io).dp_ln_tx0)).io).base) as *mut u8).wrapping_offset(((28 as i32)) as isize) as *mut core::ffi::c_void), (3 as i32), (3235823343 as u32));
writel_relaxed((((3 as i32)) as u32), (((((((*(((*(pll)).io).dp_ln_tx0)).io).base) as *mut u8).wrapping_offset(((28 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]DP_TRAN_DRVR_EMP_EN, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_ln_tx0)).io).base) as u64)).wrapping_add((((192 as i32)) as u64))), (15 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]DP_TRAN_DRVR_EMP_EN, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_ln_tx0)).io).base) as u64)).wrapping_add((((192 as i32)) as u64))), (15 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (359 as i32), (4 as i32), (((((*(((*(pll)).io).dp_ln_tx0)).io).base) as *mut u8).wrapping_offset(((192 as i32)) as isize) as *mut core::ffi::c_void), (15 as i32), (3235823343 as u32));
writel_relaxed((((15 as i32)) as u32), (((((((*(((*(pll)).io).dp_ln_tx0)).io).base) as *mut u8).wrapping_offset(((192 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]TXn_PARRATE_REC_DETECT_IDLE_EN, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_ln_tx0)).io).base) as u64)).wrapping_add((((96 as i32)) as u64))), (0 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]TXn_PARRATE_REC_DETECT_IDLE_EN, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_ln_tx0)).io).base) as u64)).wrapping_add((((96 as i32)) as u64))), (0 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (360 as i32), (4 as i32), (((((*(((*(pll)).io).dp_ln_tx0)).io).base) as *mut u8).wrapping_offset(((96 as i32)) as isize) as *mut core::ffi::c_void), (0 as i32), (3235823343 as u32));
writel_relaxed((0 as u32), (((((((*(((*(pll)).io).dp_ln_tx0)).io).base) as *mut u8).wrapping_offset(((96 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]DP_TX_INTERFACE_MODE, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_ln_tx0)).io).base) as u64)).wrapping_add((((196 as i32)) as u64))), (0 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]DP_TX_INTERFACE_MODE, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_ln_tx0)).io).base) as u64)).wrapping_add((((196 as i32)) as u64))), (0 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (361 as i32), (4 as i32), (((((*(((*(pll)).io).dp_ln_tx0)).io).base) as *mut u8).wrapping_offset(((196 as i32)) as isize) as *mut core::ffi::c_void), (0 as i32), (3235823343 as u32));
writel_relaxed((0 as u32), (((((((*(((*(pll)).io).dp_ln_tx0)).io).base) as *mut u8).wrapping_offset(((196 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]TXn_RES_CODE_LANE_OFFSET_TX, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_ln_tx0)).io).base) as u64)).wrapping_add((((60 as i32)) as u64))), (*(params)).lane_offset_tx);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]TXn_RES_CODE_LANE_OFFSET_TX, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_ln_tx0)).io).base) as u64)).wrapping_add((((60 as i32)) as u64))), (*(params)).lane_offset_tx);
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (362 as i32), (4 as i32), (((((*(((*(pll)).io).dp_ln_tx0)).io).base) as *mut u8).wrapping_offset(((60 as i32)) as isize) as *mut core::ffi::c_void), (*(params)).lane_offset_tx, (3235823343 as u32));
writel_relaxed((*(params)).lane_offset_tx, (((((((*(((*(pll)).io).dp_ln_tx0)).io).base) as *mut u8).wrapping_offset(((60 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]TXn_RES_CODE_LANE_OFFSET_RX, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_ln_tx0)).io).base) as u64)).wrapping_add((((64 as i32)) as u64))), (*(params)).lane_offset_rx);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]TXn_RES_CODE_LANE_OFFSET_RX, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_ln_tx0)).io).base) as u64)).wrapping_add((((64 as i32)) as u64))), (*(params)).lane_offset_rx);
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (363 as i32), (4 as i32), (((((*(((*(pll)).io).dp_ln_tx0)).io).base) as *mut u8).wrapping_offset(((64 as i32)) as isize) as *mut core::ffi::c_void), (*(params)).lane_offset_rx, (3235823343 as u32));
writel_relaxed((*(params)).lane_offset_rx, (((((((*(((*(pll)).io).dp_ln_tx0)).io).base) as *mut u8).wrapping_offset(((64 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]TXn_TX_BAND, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_ln_tx0)).io).base) as u64)).wrapping_add((((36 as i32)) as u64))), (4 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]TXn_TX_BAND, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_ln_tx0)).io).base) as u64)).wrapping_add((((36 as i32)) as u64))), (4 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (364 as i32), (4 as i32), (((((*(((*(pll)).io).dp_ln_tx0)).io).base) as *mut u8).wrapping_offset(((36 as i32)) as isize) as *mut core::ffi::c_void), (4 as i32), (3235823343 as u32));
writel_relaxed((((4 as i32)) as u32), (((((((*(((*(pll)).io).dp_ln_tx0)).io).base) as *mut u8).wrapping_offset(((36 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]DP_PHY_TX2_TX3_LANE_CTL, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_phy)).io).base) as u64)).wrapping_add((((156 as i32)) as u64))), (5 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]DP_PHY_TX2_TX3_LANE_CTL, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_phy)).io).base) as u64)).wrapping_add((((156 as i32)) as u64))), (5 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (369 as i32), (4 as i32), (((((*(((*(pll)).io).dp_phy)).io).base) as *mut u8).wrapping_offset(((156 as i32)) as isize) as *mut core::ffi::c_void), (5 as i32), (3235823343 as u32));
writel_relaxed((((5 as i32)) as u32), (((((((*(((*(pll)).io).dp_phy)).io).base) as *mut u8).wrapping_offset(((156 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]DP_VMODE_CTRL1, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_ln_tx1)).io).base) as u64)).wrapping_add((((200 as i32)) as u64))), (64 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]DP_VMODE_CTRL1, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_ln_tx1)).io).base) as u64)).wrapping_add((((200 as i32)) as u64))), (64 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (370 as i32), (4 as i32), (((((*(((*(pll)).io).dp_ln_tx1)).io).base) as *mut u8).wrapping_offset(((200 as i32)) as isize) as *mut core::ffi::c_void), (64 as i32), (3235823343 as u32));
writel_relaxed((((64 as i32)) as u32), (((((((*(((*(pll)).io).dp_ln_tx1)).io).base) as *mut u8).wrapping_offset(((200 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]TXn_PRE_STALL_LDO_BOOST_EN, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_ln_tx1)).io).base) as u64)).wrapping_add((((32 as i32)) as u64))), (48 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]TXn_PRE_STALL_LDO_BOOST_EN, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_ln_tx1)).io).base) as u64)).wrapping_add((((32 as i32)) as u64))), (48 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (371 as i32), (4 as i32), (((((*(((*(pll)).io).dp_ln_tx1)).io).base) as *mut u8).wrapping_offset(((32 as i32)) as isize) as *mut core::ffi::c_void), (48 as i32), (3235823343 as u32));
writel_relaxed((((48 as i32)) as u32), (((((((*(((*(pll)).io).dp_ln_tx1)).io).base) as *mut u8).wrapping_offset(((32 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]TXn_INTERFACE_SELECT, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_ln_tx1)).io).base) as u64)).wrapping_add((((44 as i32)) as u64))), (59 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]TXn_INTERFACE_SELECT, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_ln_tx1)).io).base) as u64)).wrapping_add((((44 as i32)) as u64))), (59 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (372 as i32), (4 as i32), (((((*(((*(pll)).io).dp_ln_tx1)).io).base) as *mut u8).wrapping_offset(((44 as i32)) as isize) as *mut core::ffi::c_void), (59 as i32), (3235823343 as u32));
writel_relaxed((((59 as i32)) as u32), (((((((*(((*(pll)).io).dp_ln_tx1)).io).base) as *mut u8).wrapping_offset(((44 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]TXn_CLKBUF_ENABLE, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_ln_tx1)).io).base) as u64)).wrapping_add((((8 as i32)) as u64))), (15 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]TXn_CLKBUF_ENABLE, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_ln_tx1)).io).base) as u64)).wrapping_add((((8 as i32)) as u64))), (15 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (373 as i32), (4 as i32), (((((*(((*(pll)).io).dp_ln_tx1)).io).base) as *mut u8).wrapping_offset(((8 as i32)) as isize) as *mut core::ffi::c_void), (15 as i32), (3235823343 as u32));
writel_relaxed((((15 as i32)) as u32), (((((((*(((*(pll)).io).dp_ln_tx1)).io).base) as *mut u8).wrapping_offset(((8 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]TXn_RESET_TSYNC_EN, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_ln_tx1)).io).base) as u64)).wrapping_add((((28 as i32)) as u64))), (3 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]TXn_RESET_TSYNC_EN, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_ln_tx1)).io).base) as u64)).wrapping_add((((28 as i32)) as u64))), (3 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (374 as i32), (4 as i32), (((((*(((*(pll)).io).dp_ln_tx1)).io).base) as *mut u8).wrapping_offset(((28 as i32)) as isize) as *mut core::ffi::c_void), (3 as i32), (3235823343 as u32));
writel_relaxed((((3 as i32)) as u32), (((((((*(((*(pll)).io).dp_ln_tx1)).io).base) as *mut u8).wrapping_offset(((28 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]DP_TRAN_DRVR_EMP_EN, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_ln_tx1)).io).base) as u64)).wrapping_add((((192 as i32)) as u64))), (15 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]DP_TRAN_DRVR_EMP_EN, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_ln_tx1)).io).base) as u64)).wrapping_add((((192 as i32)) as u64))), (15 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (375 as i32), (4 as i32), (((((*(((*(pll)).io).dp_ln_tx1)).io).base) as *mut u8).wrapping_offset(((192 as i32)) as isize) as *mut core::ffi::c_void), (15 as i32), (3235823343 as u32));
writel_relaxed((((15 as i32)) as u32), (((((((*(((*(pll)).io).dp_ln_tx1)).io).base) as *mut u8).wrapping_offset(((192 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]TXn_PARRATE_REC_DETECT_IDLE_EN, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_ln_tx1)).io).base) as u64)).wrapping_add((((96 as i32)) as u64))), (0 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]TXn_PARRATE_REC_DETECT_IDLE_EN, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_ln_tx1)).io).base) as u64)).wrapping_add((((96 as i32)) as u64))), (0 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (376 as i32), (4 as i32), (((((*(((*(pll)).io).dp_ln_tx1)).io).base) as *mut u8).wrapping_offset(((96 as i32)) as isize) as *mut core::ffi::c_void), (0 as i32), (3235823343 as u32));
writel_relaxed((0 as u32), (((((((*(((*(pll)).io).dp_ln_tx1)).io).base) as *mut u8).wrapping_offset(((96 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]DP_TX_INTERFACE_MODE, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_ln_tx1)).io).base) as u64)).wrapping_add((((196 as i32)) as u64))), (0 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]DP_TX_INTERFACE_MODE, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_ln_tx1)).io).base) as u64)).wrapping_add((((196 as i32)) as u64))), (0 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (377 as i32), (4 as i32), (((((*(((*(pll)).io).dp_ln_tx1)).io).base) as *mut u8).wrapping_offset(((196 as i32)) as isize) as *mut core::ffi::c_void), (0 as i32), (3235823343 as u32));
writel_relaxed((0 as u32), (((((((*(((*(pll)).io).dp_ln_tx1)).io).base) as *mut u8).wrapping_offset(((196 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]TXn_RES_CODE_LANE_OFFSET_TX, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_ln_tx1)).io).base) as u64)).wrapping_add((((60 as i32)) as u64))), (*(params)).lane_offset_tx);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]TXn_RES_CODE_LANE_OFFSET_TX, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_ln_tx1)).io).base) as u64)).wrapping_add((((60 as i32)) as u64))), (*(params)).lane_offset_tx);
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (378 as i32), (4 as i32), (((((*(((*(pll)).io).dp_ln_tx1)).io).base) as *mut u8).wrapping_offset(((60 as i32)) as isize) as *mut core::ffi::c_void), (*(params)).lane_offset_tx, (3235823343 as u32));
writel_relaxed((*(params)).lane_offset_tx, (((((((*(((*(pll)).io).dp_ln_tx1)).io).base) as *mut u8).wrapping_offset(((60 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]TXn_RES_CODE_LANE_OFFSET_RX, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_ln_tx1)).io).base) as u64)).wrapping_add((((64 as i32)) as u64))), (*(params)).lane_offset_rx);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]TXn_RES_CODE_LANE_OFFSET_RX, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_ln_tx1)).io).base) as u64)).wrapping_add((((64 as i32)) as u64))), (*(params)).lane_offset_rx);
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (379 as i32), (4 as i32), (((((*(((*(pll)).io).dp_ln_tx1)).io).base) as *mut u8).wrapping_offset(((64 as i32)) as isize) as *mut core::ffi::c_void), (*(params)).lane_offset_rx, (3235823343 as u32));
writel_relaxed((*(params)).lane_offset_rx, (((((((*(((*(pll)).io).dp_ln_tx1)).io).base) as *mut u8).wrapping_offset(((64 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]TXn_TX_BAND, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_ln_tx1)).io).base) as u64)).wrapping_add((((36 as i32)) as u64))), (4 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]TXn_TX_BAND, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_ln_tx1)).io).base) as u64)).wrapping_add((((36 as i32)) as u64))), (4 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_config_vco_rate_4nm\0".as_ptr()) as *const u8), (380 as i32), (4 as i32), (((((*(((*(pll)).io).dp_ln_tx1)).io).base) as *mut u8).wrapping_offset(((36 as i32)) as isize) as *mut core::ffi::c_void), (4 as i32), (3235823343 as u32));
writel_relaxed((((4 as i32)) as u32), (((((((*(((*(pll)).io).dp_ln_tx1)).io).base) as *mut u8).wrapping_offset(((36 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    return set_vco_div(pll, rate);
}

// source line 395
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_4nm_pll_get_status_name(mut status: u32) -> *mut u8 {
    match ((status) as i128) {
        0 => '__kf_sw_1: {
            return ((b"C_READY\0".as_ptr()) as *mut u8);
        },
        1 => '__kf_sw_1: {
            return ((b"FREQ_DONE\0".as_ptr()) as *mut u8);
        },
        2 => '__kf_sw_1: {
            return ((b"PLL_LOCKED\0".as_ptr()) as *mut u8);
        },
        3 => '__kf_sw_1: {
            return ((b"PHY_READY\0".as_ptr()) as *mut u8);
        },
        4 => '__kf_sw_1: {
            return ((b"TSYNC_DONE\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"unknown\0".as_ptr()) as *mut u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 413
unsafe extern "C" fn dp_4nm_pll_get_status(mut pll: *mut dp_pll, mut status: u32) -> bool {
    let mut reg: u32 = 0 as u32;
    let mut state: u32 = 0 as u32;
    let mut bit: u32 = 0 as u32;
    let mut base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut success: bool = ((1 as i32)) != 0;
    match ((status) as i128) {
        0 => '__kf_sw_1: {
            base = ((*(((*(pll)).io).dp_pll)).io).base;
            reg = (((504 as i32)) as u32);
            bit = (((1 as u64)) as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            base = ((*(((*(pll)).io).dp_pll)).io).base;
            reg = (((464 as i32)) as u32);
            bit = (((1 as u64)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            base = ((*(((*(pll)).io).dp_pll)).io).base;
            reg = (((464 as i32)) as u32);
            bit = (((2 as u64)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            base = ((*(((*(pll)).io).dp_phy)).io).base;
            reg = (((228 as i32)) as u32);
            bit = (((2 as u64)) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            base = ((*(((*(pll)).io).dp_phy)).io).base;
            reg = (((228 as i32)) as u32);
            bit = (((1 as u64)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
    }
    if ({ let mut __timeout_us: u64 = (((10000 as i32)) as u64);
let mut __left_ns: i64 = ((((__timeout_us).wrapping_mul((((1000 as i64)) as u64)))) as i64);
let mut __delay_us: u64 = (((500 as i32)) as u64);
let mut __delay_ns: u64 = ((__delay_us).wrapping_mul((((1000 as i64)) as u64)));
let mut ___ret: i32 = 0 as i32;
{
    '__kf_loop_102: loop {
        let mut __expired: bool = (((__timeout_us) != 0) && (((__left_ns) < ((0 as i64)))));
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
        state = readl((((((base) as *mut u8).wrapping_offset((reg) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        if ((((state) & (bit))) > ((0 as u32))) {
            ___ret = (0 as i32);
            break '__kf_loop_102;
        }
        if __expired {
            ___ret = ((110 as i32)).wrapping_neg();
            break '__kf_loop_102;
        }
        if (__delay_us) != 0 {
            udelay(__delay_us);
            if (__timeout_us) != 0 {
                { let __old = __left_ns; let __nv = __old.wrapping_sub(((__delay_ns) as i64)); __left_ns = __nv; __nv };
            }
        }
        cpu_relax();
        if (__timeout_us) != 0 {
            { let __old = __left_ns; let __nv = (__old).wrapping_sub(1); __left_ns = __nv; __old };
        }
    }
}
___ret }) != 0 {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]%s failed, status=%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, dp_4nm_pll_get_status_name(status), state);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]%s failed, status=%x\n\0".as_ptr()) as *const u8), ((b"dp_4nm_pll_get_status\0".as_ptr()) as *const u8), (*(get_current())).pid, dp_4nm_pll_get_status_name(status), state) };
        }
        success = ((0 as i32)) != 0;
    }
    return success;
}

// source line 463
unsafe extern "C" fn dp_pll_enable_4nm(mut pll: *mut dp_pll) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__4: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__6: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_lock_err: {
        rc = (0 as i32);
        { let __lp = ((&raw mut (*((*(pll)).aux)).state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((8192 as u64)))) as u32))); *__lp = __nv; __nv };
        { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]DP_PHY_CFG, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_phy)).io).base) as u64)).wrapping_add((((16 as i32)) as u64))), (1 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]DP_PHY_CFG, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_phy)).io).base) as u64)).wrapping_add((((16 as i32)) as u64))), (1 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_pll_enable_4nm\0".as_ptr()) as *const u8), (469 as i32), (4 as i32), (((((*(((*(pll)).io).dp_phy)).io).base) as *mut u8).wrapping_offset(((16 as i32)) as isize) as *mut core::ffi::c_void), (1 as i32), (3235823343 as u32));
writel_relaxed((((1 as i32)) as u32), (((((((*(((*(pll)).io).dp_phy)).io).base) as *mut u8).wrapping_offset(((16 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
        { {
    {
        let mut ipc_logging_context__1: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context__1, ((b"[d][%-4d]DP_PHY_CFG, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_phy)).io).base) as u64)).wrapping_add((((16 as i32)) as u64))), (5 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]DP_PHY_CFG, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_phy)).io).base) as u64)).wrapping_add((((16 as i32)) as u64))), (5 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_pll_enable_4nm\0".as_ptr()) as *const u8), (470 as i32), (4 as i32), (((((*(((*(pll)).io).dp_phy)).io).base) as *mut u8).wrapping_offset(((16 as i32)) as isize) as *mut core::ffi::c_void), (5 as i32), (3235823343 as u32));
writel_relaxed((((5 as i32)) as u32), (((((((*(((*(pll)).io).dp_phy)).io).base) as *mut u8).wrapping_offset(((16 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
        { {
    {
        let mut ipc_logging_context__2: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context__2, ((b"[d][%-4d]DP_PHY_CFG, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_phy)).io).base) as u64)).wrapping_add((((16 as i32)) as u64))), (1 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]DP_PHY_CFG, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_phy)).io).base) as u64)).wrapping_add((((16 as i32)) as u64))), (1 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_pll_enable_4nm\0".as_ptr()) as *const u8), (471 as i32), (4 as i32), (((((*(((*(pll)).io).dp_phy)).io).base) as *mut u8).wrapping_offset(((16 as i32)) as isize) as *mut core::ffi::c_void), (1 as i32), (3235823343 as u32));
writel_relaxed((((1 as i32)) as u32), (((((((*(((*(pll)).io).dp_phy)).io).base) as *mut u8).wrapping_offset(((16 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
        { {
    {
        let mut ipc_logging_context__3: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context__3, ((b"[d][%-4d]DP_PHY_CFG, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_phy)).io).base) as u64)).wrapping_add((((16 as i32)) as u64))), (9 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]DP_PHY_CFG, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_phy)).io).base) as u64)).wrapping_add((((16 as i32)) as u64))), (9 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_pll_enable_4nm\0".as_ptr()) as *const u8), (472 as i32), (4 as i32), (((((*(((*(pll)).io).dp_phy)).io).base) as *mut u8).wrapping_offset(((16 as i32)) as isize) as *mut core::ffi::c_void), (9 as i32), (3235823343 as u32));
writel_relaxed((((9 as i32)) as u32), (((((((*(((*(pll)).io).dp_phy)).io).base) as *mut u8).wrapping_offset(((16 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
        { {
    {
        let mut ipc_logging_context__4: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context__4, ((b"[d][%-4d]QSERDES_COM_RESETSM_CNTRL, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((280 as i32)) as u64))), (32 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]QSERDES_COM_RESETSM_CNTRL, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_pll)).io).base) as u64)).wrapping_add((((280 as i32)) as u64))), (32 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_pll_enable_4nm\0".as_ptr()) as *const u8), (473 as i32), (4 as i32), (((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((280 as i32)) as isize) as *mut core::ffi::c_void), (32 as i32), (3235823343 as u32));
writel_relaxed((((32 as i32)) as u32), (((((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((280 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
        if (!(dp_4nm_pll_get_status(pll, (0 as u32)))) {
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_lock_err;
        }
        if (!(dp_4nm_pll_get_status(pll, (((1 as i32)) as u32)))) {
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_lock_err;
        }
        if (!(dp_4nm_pll_get_status(pll, (((2 as i32)) as u32)))) {
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_lock_err;
        }
        { {
    {
        let mut ipc_logging_context__5: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context__5, ((b"[d][%-4d]DP_PHY_CFG, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_phy)).io).base) as u64)).wrapping_add((((16 as i32)) as u64))), (25 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]DP_PHY_CFG, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_phy)).io).base) as u64)).wrapping_add((((16 as i32)) as u64))), (25 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_pll_enable_4nm\0".as_ptr()) as *const u8), (491 as i32), (4 as i32), (((((*(((*(pll)).io).dp_phy)).io).base) as *mut u8).wrapping_offset(((16 as i32)) as isize) as *mut core::ffi::c_void), (25 as i32), (3235823343 as u32));
writel_relaxed((((25 as i32)) as u32), (((((((*(((*(pll)).io).dp_phy)).io).base) as *mut u8).wrapping_offset(((16 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
        if (!(dp_4nm_pll_get_status(pll, (((4 as i32)) as u32)))) {
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_lock_err;
        }
        if (!(dp_4nm_pll_get_status(pll, (((3 as i32)) as u32)))) {
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_lock_err;
        }
        { let __lp = ((&raw mut (*((*(pll)).aux)).state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8192 as u64)) as u32))); *__lp = __nv; __nv };
        {
            {
                ipc_logging_context__6 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__6, ((b"[d][%-4d]PLL is locked\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]PLL is locked\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        }
    } // label: lock_err
    return rc;
    0 as i32
}

// source line 512
unsafe extern "C" fn dp_pll_disable_4nm(mut pll: *mut dp_pll) {
    { {
    {
        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]DP_PHY_PD_CTL, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_phy)).io).base) as u64)).wrapping_add((((24 as i32)) as u64))), (2 as i32));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]DP_PHY_PD_CTL, addr=0x%llx, val=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((((*(((*(pll)).io).dp_phy)).io).base) as u64)).wrapping_add((((24 as i32)) as u64))), (2 as i32));
        } else {
            (0 as i32);
        }
    }
}
sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_pll_disable_4nm\0".as_ptr()) as *const u8), (515 as i32), (4 as i32), (((((*(((*(pll)).io).dp_phy)).io).base) as *mut u8).wrapping_offset(((24 as i32)) as isize) as *mut core::ffi::c_void), (2 as i32), (3235823343 as u32));
writel_relaxed((((2 as i32)) as u32), (((((((*(((*(pll)).io).dp_phy)).io).base) as *mut u8).wrapping_offset(((24 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 523
unsafe extern "C" fn dp_vco_set_rate_4nm(mut pll: *mut dp_pll, mut rate: u64) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(pll).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input parameters\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input parameters\n\0".as_ptr()) as *const u8), ((b"dp_vco_set_rate_4nm\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]DP lane CLK rate=%ld\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rate);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]DP lane CLK rate=%ld\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rate);
            } else {
                (0 as i32);
            }
        }
    }
    rc = dp_config_vco_rate_4nm(pll, rate);
    if ((rc) < ((0 as i32))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Failed to set clk rate\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Failed to set clk rate\n\0".as_ptr()) as *const u8), ((b"dp_vco_set_rate_4nm\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return rc;
    }
    return rc;
}

// source line 543
unsafe extern "C" fn dp_regulator_enable_4nm(mut parser: *mut dp_parser, mut pm_type: u32, mut enable: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut mp: dss_module_power = core::mem::zeroed::<dss_module_power>();
    if ((((pm_type) < ((0 as u32)))) || (((pm_type) >= ((((7 as i32)) as u32))))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid resource: %d %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, pm_type, dp_parser_pm_name(pm_type));
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid resource: %d %s\n\0".as_ptr()) as *const u8), ((b"dp_regulator_enable_4nm\0".as_ptr()) as *const u8), (*(get_current())).pid, pm_type, dp_parser_pm_name(pm_type)) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    mp = (*((((&raw mut (*(parser)).mp)) as *mut dss_module_power)).wrapping_offset((pm_type) as isize));
    rc = msm_dss_enable_vreg((mp).vreg_config, (((mp).num_vreg) as i32), ((enable) as i32));
    if (rc) != 0 {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]failed to '%s' vregs for %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (if (((enable) as i32)) != 0 { ((b"enable\0".as_ptr()) as *mut u8) } else { ((b"disable\0".as_ptr()) as *mut u8) }), dp_parser_pm_name(pm_type));
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to '%s' vregs for %s\n\0".as_ptr()) as *const u8), ((b"dp_regulator_enable_4nm\0".as_ptr()) as *const u8), (*(get_current())).pid, (if (((enable) as i32)) != 0 { ((b"enable\0".as_ptr()) as *mut u8) } else { ((b"disable\0".as_ptr()) as *mut u8) }), dp_parser_pm_name(pm_type)) };
        }
        return rc;
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]success: '%s' vregs for %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (if (((enable) as i32)) != 0 { ((b"enable\0".as_ptr()) as *mut u8) } else { ((b"disable\0".as_ptr()) as *mut u8) }), dp_parser_pm_name(pm_type));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]success: '%s' vregs for %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (if (((enable) as i32)) != 0 { ((b"enable\0".as_ptr()) as *mut u8) } else { ((b"disable\0".as_ptr()) as *mut u8) }), dp_parser_pm_name(pm_type));
            } else {
                (0 as i32);
            }
        }
    }
    return rc;
}

// source line 569
unsafe extern "C" fn dp_pll_configure(mut pll: *mut dp_pll, mut rate: u64) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((!(!(pll).is_null()))) || ((!((rate) != 0)))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input parameters rate = %lu\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rate);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input parameters rate = %lu\n\0".as_ptr()) as *const u8), ((b"dp_pll_configure\0".as_ptr()) as *const u8), (*(get_current())).pid, rate) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    rate = ((rate).wrapping_mul((((10 as i32)) as u64)));
    if ((rate) <= ((1620000 as u64))) {
        rate = (1620000 as u64);
    } else {
        if ((rate) <= ((2700000 as u64))) {
            rate = (2700000 as u64);
        } else {
            if ((rate) <= ((5400000 as u64))) {
                rate = (5400000 as u64);
            } else {
                rate = (8100000 as u64);
            }
        }
    }
    (*(pll)).vco_rate = rate;
    rc = dp_vco_set_rate_4nm(pll, rate);
    if ((rc) < ((0 as i32))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]pll rate %lu set failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rate);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]pll rate %lu set failed\n\0".as_ptr()) as *const u8), ((b"dp_pll_configure\0".as_ptr()) as *const u8), (*(get_current())).pid, rate) };
        }
        (*(pll)).vco_rate = (0 as u64);
        return rc;
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]pll rate %lu set success\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rate);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]pll rate %lu set success\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rate);
            } else {
                (0 as i32);
            }
        }
    }
    return rc;
}

// source line 601
unsafe extern "C" fn dp_pll_prepare(mut pll: *mut dp_pll) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(pll).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input parameters\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input parameters\n\0".as_ptr()) as *const u8), ((b"dp_pll_prepare\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(pll)).revision) >= ((((3 as i32)) as u32)))) && ((((*(pll)).vco_rate) == ((8100000 as u64))))) {
        rc = dp_regulator_enable_4nm((*(pll)).parser, (((6 as i32)) as u32), ((1 as i32)) != 0);
        if ((rc) < ((0 as i32))) {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]enable pll power failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]enable pll power failed\n\0".as_ptr()) as *const u8), ((b"dp_pll_prepare\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return rc;
        }
    }
    rc = dp_pll_enable_4nm(pll);
    if ((rc) < ((0 as i32))) {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[e][%-4d]ndx=%d failed to enable dp pll\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(pll)).index);
        }
        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]ndx=%d failed to enable dp pll\n\0".as_ptr()) as *const u8), ((b"dp_pll_prepare\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(pll)).index) };
    }
    return rc;
}

// source line 631
unsafe extern "C" fn dp_pll_unprepare(mut pll: *mut dp_pll) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(pll).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input parameter\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input parameter\n\0".as_ptr()) as *const u8), ((b"dp_pll_unprepare\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(pll)).revision) >= ((((3 as i32)) as u32)))) && ((((*(pll)).vco_rate) == ((8100000 as u64))))) {
        rc = dp_regulator_enable_4nm((*(pll)).parser, (((6 as i32)) as u32), ((0 as i32)) != 0);
        if ((rc) < ((0 as i32))) {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]disable pll power failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]disable pll power failed\n\0".as_ptr()) as *const u8), ((b"dp_pll_unprepare\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return rc;
        }
    }
    dp_pll_disable_4nm(pll);
    (*(pll)).vco_rate = (0 as u64);
    return rc;
}

// source line 655
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_vco_recalc_rate_4nm(mut pll: *mut dp_pll) -> u64 {
    let mut hsclk_sel: u32 = 0 as u32;
    let mut link_clk_divsel: u32 = 0 as u32;
    let mut hsclk_div: u32 = 0 as u32;
    let mut link_clk_div: u32 = (0 as u32);
    let mut vco_rate: u64 = (0 as u64);
    if (!(!(pll).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input parameters\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input parameters\n\0".as_ptr()) as *const u8), ((b"dp_vco_recalc_rate_4nm\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((((22 as i32)).wrapping_neg()) as u64);
    }
    if is_gdsc_disabled(pll) {
        return (0 as u64);
    }
    hsclk_sel = { readl_relaxed((((((((*(((*(pll)).io).dp_pll)).io).base) as *mut u8).wrapping_offset(((60 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void)) };
    { let __old = hsclk_sel; let __nv = (__old & ((((15 as i32)) as u32))); hsclk_sel = __nv; __nv };
    match ((hsclk_sel) as i128) {
        5 => '__kf_sw_1: {
            hsclk_div = (((5 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            hsclk_div = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            hsclk_div = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            hsclk_div = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[d][%-4d]unknown divider. forcing to default\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]unknown divider. forcing to default\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    } else {
                        (0 as i32);
                    }
                }
            }
            hsclk_div = (((5 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    link_clk_divsel = { readl_relaxed((((((((*(((*(pll)).io).dp_phy)).io).base) as *mut u8).wrapping_offset(((40 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void)) };
    { let __old = link_clk_divsel; let __nv = (__old >> (((2 as i32)) as u32)); link_clk_divsel = __nv; __nv };
    { let __old = link_clk_divsel; let __nv = (__old & ((((3 as i32)) as u32))); link_clk_divsel = __nv; __nv };
    if ((link_clk_divsel) == ((0 as u32))) {
        link_clk_div = (((5 as i32)) as u32);
    } else {
        if ((link_clk_divsel) == ((((1 as i32)) as u32))) {
            link_clk_div = (((10 as i32)) as u32);
        } else {
            if ((link_clk_divsel) == ((((2 as i32)) as u32))) {
                link_clk_div = (((20 as i32)) as u32);
            } else {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]unsupported div. Phy_mode: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, link_clk_divsel);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]unsupported div. Phy_mode: %d\n\0".as_ptr()) as *const u8), ((b"dp_vco_recalc_rate_4nm\0".as_ptr()) as *const u8), (*(get_current())).pid, link_clk_divsel) };
            }
        }
    }
    if ((link_clk_div) == ((((20 as i32)) as u32))) {
        vco_rate = (2700000 as u64);
    } else {
        if ((hsclk_div) == ((((5 as i32)) as u32))) {
            vco_rate = (1620000 as u64);
        } else {
            if ((hsclk_div) == ((((3 as i32)) as u32))) {
                vco_rate = (2700000 as u64);
            } else {
                if ((hsclk_div) == ((((2 as i32)) as u32))) {
                    vco_rate = (5400000 as u64);
                } else {
                    vco_rate = (8100000 as u64);
                }
            }
        }
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]hsclk: sel=0x%x, div=0x%x; lclk: sel=%u, div=%u, rate=%lu\n\0".as_ptr()) as *const u8), (*(get_current())).pid, hsclk_sel, hsclk_div, link_clk_divsel, link_clk_div, vco_rate);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]hsclk: sel=0x%x, div=0x%x; lclk: sel=%u, div=%u, rate=%lu\n\0".as_ptr()) as *const u8), (*(get_current())).pid, hsclk_sel, hsclk_div, link_clk_divsel, link_clk_div, vco_rate);
            } else {
                (0 as i32);
            }
        }
    }
    return vco_rate;
}

// source line 722
unsafe extern "C" fn dp_pll_link_clk_recalc_rate(mut hw: *mut clk_hw, mut parent_rate: u64) -> u64 {
    let mut pll: *mut dp_pll = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pll);
    let mut pll_link: *mut dp_pll_vco_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pll_vco_clk);
    let mut rate: u64 = (0 as u64);
    if (!(!(hw).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input parameters\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input parameters\n\0".as_ptr()) as *const u8), ((b"dp_pll_link_clk_recalc_rate\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((((22 as i32)).wrapping_neg()) as u64);
    }
    pll_link = to_dp_vco_hw(hw);
    pll = (((*(pll_link)).r#priv) as *mut dp_pll);
    rate = { let __a: u64 = (((*(pll)).vco_rate).wrapping_mul((((*(pll)).clk_factor) as u64))); let __b: u64 = (((10 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    return rate;
}

// source line 742
unsafe extern "C" fn dp_pll_link_clk_round(mut hw: *mut clk_hw, mut rate: u64, mut parent_rate: *mut u64) -> i64 {
    let mut pll: *mut dp_pll = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pll);
    let mut pll_link: *mut dp_pll_vco_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pll_vco_clk);
    if (!(!(hw).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input parameters\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input parameters\n\0".as_ptr()) as *const u8), ((b"dp_pll_link_clk_round\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    pll_link = to_dp_vco_hw(hw);
    pll = (((*(pll_link)).r#priv) as *mut dp_pll);
    rate = { let __a: u64 = (((*(pll)).vco_rate).wrapping_mul((((*(pll)).clk_factor) as u64))); let __b: u64 = (((10 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    return ((rate) as i64);
}

// source line 761
unsafe extern "C" fn dp_pll_vco_div_clk_get_rate(mut pll: *mut dp_pll) -> u64 {
    if (((*(pll)).vco_rate) == ((8100000 as u64))) {
        return (({ let __a: u64 = (*(pll)).vco_rate; let __b: u64 = (((6 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((*(pll)).clk_factor) as u64)));
    } else {
        if (((*(pll)).vco_rate) == ((5400000 as u64))) {
            return (({ let __a: u64 = (*(pll)).vco_rate; let __b: u64 = (((4 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((*(pll)).clk_factor) as u64)));
        } else {
            return (({ let __a: u64 = (*(pll)).vco_rate; let __b: u64 = (((2 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((*(pll)).clk_factor) as u64)));
        }
    }
    0 as u64
}

// source line 771
unsafe extern "C" fn dp_pll_vco_div_clk_recalc_rate(mut hw: *mut clk_hw, mut parent_rate: u64) -> u64 {
    let mut pll: *mut dp_pll = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pll);
    let mut pll_link: *mut dp_pll_vco_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pll_vco_clk);
    if (!(!(hw).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input parameters\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input parameters\n\0".as_ptr()) as *const u8), ((b"dp_pll_vco_div_clk_recalc_rate\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((((22 as i32)).wrapping_neg()) as u64);
    }
    pll_link = to_dp_vco_hw(hw);
    pll = (((*(pll_link)).r#priv) as *mut dp_pll);
    return dp_pll_vco_div_clk_get_rate(pll);
}

// source line 788
unsafe extern "C" fn dp_pll_link_clk_determine_rate(mut hw: *mut clk_hw, mut req: *mut clk_rate_request) -> i32 {
    let mut rate: i64 = dp_pll_link_clk_round(hw, (*(req)).rate, (((&raw mut (*(req)).best_parent_rate)) as *mut u64));
    if ((rate) < ((0 as i64))) {
        return ((rate) as i32);
    }
    (*(req)).rate = ((rate) as u64);
    return (0 as i32);
}

// source line 799
unsafe extern "C" fn dp_pll_vco_div_clk_determine_rate(mut hw: *mut clk_hw, mut req: *mut clk_rate_request) -> i32 {
    (*(req)).rate = dp_pll_vco_div_clk_recalc_rate(hw, (*(req)).best_parent_rate);
    return (0 as i32);
}

// source line 827
unsafe extern "C" fn dp_pll_get_clks(mut pll: *mut dp_pll) -> *mut dp_pll_vco_clk {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            snprintf((((&raw mut ((*((((&raw mut (*(pll)).pll_clks)) as *mut dp_pll_vco_clk)).wrapping_offset((i) as isize))).name)) as *mut u8), (((32 as i32)) as u64), ((b"%s%s\0".as_ptr()) as *const u8), (*(pll)).name, ((*((((&raw mut (phy_pll_clks))) as *mut clk_init_data)).wrapping_offset((i) as isize))).name);
            (((*((((&raw mut (*(pll)).pll_clks)) as *mut dp_pll_vco_clk)).wrapping_offset((i) as isize))).init_data).name = (((((&raw mut ((*((((&raw mut (*(pll)).pll_clks)) as *mut dp_pll_vco_clk)).wrapping_offset((i) as isize))).name)) as *mut u8)) as *const u8);
            (((*((((&raw mut (*(pll)).pll_clks)) as *mut dp_pll_vco_clk)).wrapping_offset((i) as isize))).init_data).ops = ((*((((&raw mut (phy_pll_clks))) as *mut clk_init_data)).wrapping_offset((i) as isize))).ops;
            (((*((((&raw mut (*(pll)).pll_clks)) as *mut dp_pll_vco_clk)).wrapping_offset((i) as isize))).hw).init = (((((&raw mut ((*((((&raw mut (*(pll)).pll_clks)) as *mut dp_pll_vco_clk)).wrapping_offset((i) as isize))).init_data)) as *mut clk_init_data)) as *const clk_init_data);
        }
    }
    return (((&raw mut (*(pll)).pll_clks)) as *mut dp_pll_vco_clk);
}

// source line 842
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_pll_clock_register_4nm(mut pll: *mut dp_pll) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut pll_clks: *mut dp_pll_vco_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pll_vco_clk);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__4: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_clk_reg_fail: {
        rc = (0 as i32);
        if (!(!(pll).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]pll data not initialized\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]pll data not initialized\n\0".as_ptr()) as *const u8), ((b"dp_pll_clock_register_4nm\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return ((22 as i32)).wrapping_neg();
        }
        pdev = (*(pll)).pdev;
        (*(pll)).clk_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut clk_onecell_data);
        if (!(!((*(pll)).clk_data).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        (*((*(pll)).clk_data)).clks = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kmalloc_array_noprof((((2 as i32)) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kmalloc_array_noprof((((2 as i32)) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut *mut clk);
        if (!(!((*((*(pll)).clk_data)).clks).is_null())) {
            kfree((((*(pll)).clk_data) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        (*((*(pll)).clk_data)).clk_num = (((2 as i32)) as u32);
        ((*(pll)).pll_db).pll = pll;
        if (((*(pll)).revision) == ((((4 as i32)) as u32))) {
            ((*(pll)).pll_db).pll_params = (((&raw const (pll_params_v1_1))) as *const dp_pll_params);
        } else {
            ((*(pll)).pll_db).pll_params = (((&raw const (pll_params_v1))) as *const dp_pll_params);
        }
        (*(pll)).pll_cfg = Some(dp_pll_configure);
        (*(pll)).pll_prepare = Some(dp_pll_prepare);
        (*(pll)).pll_unprepare = Some(dp_pll_unprepare);
        pll_clks = dp_pll_get_clks(pll);
        rc = dp_pll_clock_register_helper(pll, pll_clks, (2 as i32));
        if (rc) != 0 {
            {
                {
                    ipc_logging_context__3 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__3, ((b"[e][%-4d]Clock register failed rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Clock register failed rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_pll_clock_register_4nm\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
            }
            break '__lbl_clk_reg_fail;
        }
        rc = of_clk_add_provider(((*(pdev)).dev).of_node, Some(of_clk_src_onecell_get), (((*(pll)).clk_data) as *mut core::ffi::c_void));
        if (rc) != 0 {
            {
                {
                    ipc_logging_context__4 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__4, ((b"[e][%-4d]Clock add provider failed rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Clock add provider failed rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_pll_clock_register_4nm\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
            }
            break '__lbl_clk_reg_fail;
        }
        {
            {
                ipc_logging_context__5 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__5, ((b"[d][%-4d]success\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]success\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        }
        return rc;
    } // label: clk_reg_fail
    dp_pll_clock_unregister_4nm(pll);
    return rc;
    0 as i32
}

// source line 900
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_pll_clock_unregister_4nm(mut pll: *mut dp_pll) {
    kfree((((*((*(pll)).clk_data)).clks) as *const core::ffi::c_void));
    kfree((((*(pll)).clk_data) as *const core::ffi::c_void));
}

