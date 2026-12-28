// ===========================================================================
// LAYER 1: Module Core Logic — dsi_phy_hw_v4_0
// Source: qcom/opensource/display-drivers/msm/dsi/dsi_phy_hw_v4_0.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 118
unsafe extern "C" fn dsi_phy_hw_v4_0_is_pll_on(mut phy: *mut dsi_phy_hw) -> i32 {
    let mut data: u32 = (0 as u32);
    data = readl_relaxed(((((((*(phy)).base) as *mut u8).wrapping_offset(((60 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    {
        {
        }
        core::arch::asm!("dsb sy", options(nostack));
    }
    return ((((((data) as u64)) & ((1 as u64)))) as i32);
}

// source line 127
unsafe extern "C" fn dsi_phy_hw_v4_0_is_split_link_enabled(mut phy: *mut dsi_phy_hw) -> bool {
    let mut reg: u32 = (0 as u32);
    reg = readl_relaxed(((((((*(phy)).base) as *mut u8).wrapping_offset(((24 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    {
        {
        }
        core::arch::asm!("dsb sy", options(nostack));
    }
    return (((((reg) as u64)) & ((32 as u64)))) != 0;
}

// source line 136
unsafe extern "C" fn dsi_phy_hw_v4_0_config_lpcdrx(mut phy: *mut dsi_phy_hw, mut cfg: *mut dsi_phy_cfg, mut enable: bool) {
    let mut phy_lane_0: i32 = dsi_phy_conv_logical_to_phy_lane((((&raw mut (*(cfg)).lane_map)) as *mut dsi_lane_map), (0 as u32));
    if enable {
        (0 as i32);
        writel_relaxed((((*((((((((&raw mut ((*(cfg)).strength).lane)) as *mut [u8; 8])).wrapping_offset((phy_lane_0) as isize))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((((532 as i32)).wrapping_add((((128 as i32)).wrapping_mul(phy_lane_0))))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    } else {
        (0 as i32);
        writel_relaxed((0 as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((((532 as i32)).wrapping_add((((128 as i32)).wrapping_mul(phy_lane_0))))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
}

// source line 153
unsafe extern "C" fn dsi_phy_hw_v4_0_lane_swap_config(mut phy: *mut dsi_phy_hw, mut lane_map: *mut dsi_lane_map) {
    {
        (0 as i32);
        writel_relaxed((((((((*((((&raw mut (*(lane_map)).lane_map_v2)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) | ((((((*((((&raw mut (*(lane_map)).lane_map_v2)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((4 as i32)) as u32))))) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((52 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((((((*((((&raw mut (*(lane_map)).lane_map_v2)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) | ((((((*((((&raw mut (*(lane_map)).lane_map_v2)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) << (((4 as i32)) as u32))))) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((56 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
}

// source line 164
unsafe extern "C" fn dsi_phy_hw_v4_0_lane_settings(mut phy: *mut dsi_phy_hw, mut cfg: *mut dsi_phy_cfg) {
    let mut i: i32 = 0 as i32;
    let mut tx_dctrl_v4: [u8; 5] = { let mut __init: [u8; 5] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (0 as u8);
__init[2] = (0 as u8);
__init[3] = (((4 as i32)) as u8);
__init[4] = (((1 as i32)) as u8);
__init };
    let mut tx_dctrl_v4_1: [u8; 5] = { let mut __init: [u8; 5] = core::mem::zeroed();
__init[0] = (((64 as i32)) as u8);
__init[1] = (((64 as i32)) as u8);
__init[2] = (((64 as i32)) as u8);
__init[3] = (((70 as i32)) as u8);
__init[4] = (((65 as i32)) as u8);
__init };
    let mut tx_dctrl: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut split_link_enabled: bool = false;
    let mut lanes_per_sublink: u32 = 0 as u32;
    if (((*(phy)).version) >= ((((3 as i32)) as u32))) {
        tx_dctrl = (((((((&raw mut (tx_dctrl_v4_1))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
    } else {
        tx_dctrl = (((((((&raw mut (tx_dctrl_v4))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
    }
    split_link_enabled = ((*(cfg)).split_link).enabled;
    lanes_per_sublink = ((*(cfg)).split_link).lanes_per_sublink;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((5 as i32)))) { break '__kf_loop_1; }
            {
                (0 as i32);
                writel_relaxed((0 as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((((532 as i32)).wrapping_add((((128 as i32)).wrapping_mul(i))))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            }
            {
                (0 as i32);
                writel_relaxed((0 as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((((528 as i32)).wrapping_add((((128 as i32)).wrapping_mul(i))))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            }
        }
    }
    dsi_phy_hw_v4_0_config_lpcdrx(phy, cfg, ((1 as i32)) != 0);
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((5 as i32)))) { break '__kf_loop_2; }
            {
                (0 as i32);
                writel_relaxed((((*((((((((&raw mut ((*(cfg)).lanecfg).lane)) as *mut [u8; 8])).wrapping_offset((i) as isize))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((((512 as i32)).wrapping_add((((128 as i32)).wrapping_mul(i))))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            }
            {
                (0 as i32);
                writel_relaxed((((*((((((((&raw mut ((*(cfg)).lanecfg).lane)) as *mut [u8; 8])).wrapping_offset((i) as isize))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((((516 as i32)).wrapping_add((((128 as i32)).wrapping_mul(i))))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            }
            {
                (0 as i32);
                writel_relaxed((((*((((((((&raw mut ((*(cfg)).lanecfg).lane)) as *mut [u8; 8])).wrapping_offset((i) as isize))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((((520 as i32)).wrapping_add((((128 as i32)).wrapping_mul(i))))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            }
            {
                (0 as i32);
                writel_relaxed((((*(tx_dctrl).wrapping_offset((i) as isize))) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((((536 as i32)).wrapping_add((((128 as i32)).wrapping_mul(i))))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            }
        }
    }
    if (((((split_link_enabled) as i32)) != 0) && ((((*(cfg)).phy_type) == ((((1 as i32)) as u32))))) {
        return;
    }
    if split_link_enabled {
        {
            (0 as i32);
            writel_relaxed((0 as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((1172 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
        {
            (0 as i32);
            writel_relaxed((0 as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((1168 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
        {
            (0 as i32);
            writel_relaxed((((*((((((((&raw mut ((*(cfg)).lanecfg).lane)) as *mut [u8; 8])).wrapping_offset(((4 as i32)) as isize))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((1152 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
        {
            (0 as i32);
            writel_relaxed((((*((((((((&raw mut ((*(cfg)).lanecfg).lane)) as *mut [u8; 8])).wrapping_offset(((4 as i32)) as isize))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((1156 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
        {
            (0 as i32);
            writel_relaxed((((*((((((((&raw mut ((*(cfg)).lanecfg).lane)) as *mut [u8; 8])).wrapping_offset(((4 as i32)) as isize))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((1160 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
        {
            (0 as i32);
            writel_relaxed((((*(tx_dctrl).wrapping_offset(((4 as i32)) as isize))) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((1176 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
    }
}

// source line 217
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_hw_v4_0_commit_phy_timing(mut phy: *mut dsi_phy_hw, mut timing: *mut dsi_phy_per_lane_cfgs) {
    {
        (0 as i32);
        writel_relaxed((((*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((180 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((184 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((188 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((192 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((196 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((200 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((6 as i32)) as isize))) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((204 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((7 as i32)) as isize))) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((208 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((8 as i32)) as isize))) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((212 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((9 as i32)) as isize))) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((216 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((10 as i32)) as isize))) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((220 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((11 as i32)) as isize))) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((224 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((12 as i32)) as isize))) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((228 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((13 as i32)) as isize))) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((232 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
}

// source line 243
#[inline(always)]
unsafe extern "C" fn dsi_phy_hw_calc_cmn_lane_ctrl0(mut cfg: *mut dsi_phy_cfg) -> u32 {
    let mut cmn_lane_ctrl0: u32 = (0 as u32);
    { let __old = cmn_lane_ctrl0; let __nv = (__old | ((((if ((((*(cfg)).data_lanes) & ((((1 as i32)) as u32)))) != 0 { (1 as u64) } else { (0 as u64) })) as u32))); cmn_lane_ctrl0 = __nv; __nv };
    { let __old = cmn_lane_ctrl0; let __nv = (__old | ((((if ((((*(cfg)).data_lanes) & ((((2 as i32)) as u32)))) != 0 { (2 as u64) } else { (0 as u64) })) as u32))); cmn_lane_ctrl0 = __nv; __nv };
    { let __old = cmn_lane_ctrl0; let __nv = (__old | ((((if ((((*(cfg)).data_lanes) & ((((4 as i32)) as u32)))) != 0 { (4 as u64) } else { (0 as u64) })) as u32))); cmn_lane_ctrl0 = __nv; __nv };
    { let __old = cmn_lane_ctrl0; let __nv = (__old | ((((if ((((*(cfg)).data_lanes) & ((((8 as i32)) as u32)))) != 0 { (8 as u64) } else { (0 as u64) })) as u32))); cmn_lane_ctrl0 = __nv; __nv };
    { let __old = cmn_lane_ctrl0; let __nv = (__old | ((((16 as u64)) as u32))); cmn_lane_ctrl0 = __nv; __nv };
    return cmn_lane_ctrl0;
}

// source line 263
unsafe extern "C" fn dsi_phy_hw_cphy_enable(mut phy: *mut dsi_phy_hw, mut cfg: *mut dsi_phy_cfg) {
    let mut timing: *mut dsi_phy_per_lane_cfgs = (((&raw mut (*(cfg)).timing)) as *mut dsi_phy_per_lane_cfgs);
    let mut data: u32 = 0 as u32;
    let mut minor_ver: u32 = (0 as u32);
    let mut vreg_ctrl_0: u32 = (((81 as i32)) as u32);
    let mut vreg_ctrl_1: u32 = (((85 as i32)) as u32);
    let mut glbl_str_swi_cal_sel_ctrl: u32 = (0 as u32);
    let mut glbl_hstx_str_ctrl_0: u32 = (0 as u32);
    let mut glbl_rescode_top_ctrl: u32 = (0 as u32);
    let mut glbl_rescode_bot_ctrl: u32 = (0 as u32);
    let mut less_than_1500_mhz: bool = ((0 as i32)) != 0;
    let mut cmn_lane_ctrl0: u32 = (0 as u32);
    if (((*(cfg)).bit_clk_rate_hz) <= ((((1500000000 as i32)) as u64))) {
        less_than_1500_mhz = ((1 as i32)) != 0;
    }
    if (((*(phy)).version) >= ((((4 as i32)) as u32))) {
        glbl_rescode_top_ctrl = (((if (((less_than_1500_mhz) as i32)) != 0 { (61 as i32) } else { (1 as i32) })) as u32);
        glbl_rescode_bot_ctrl = (((if (((less_than_1500_mhz) as i32)) != 0 { (56 as i32) } else { (59 as i32) })) as u32);
    } else {
        if (((*(phy)).version) == ((((3 as i32)) as u32))) {
            glbl_rescode_top_ctrl = (0 as u32);
            glbl_rescode_bot_ctrl = (((60 as i32)) as u32);
            glbl_str_swi_cal_sel_ctrl = (0 as u32);
            glbl_hstx_str_ctrl_0 = (((136 as i32)) as u32);
        } else {
            glbl_str_swi_cal_sel_ctrl = (((3 as i32)) as u32);
            glbl_hstx_str_ctrl_0 = (((102 as i32)) as u32);
            glbl_rescode_top_ctrl = (((3 as i32)) as u32);
            glbl_rescode_bot_ctrl = (((60 as i32)) as u32);
        }
    }
    if (((*(phy)).version) == ((((6 as i32)) as u32))) {
        vreg_ctrl_0 = (((69 as i32)) as u32);
        vreg_ctrl_1 = (((65 as i32)) as u32);
    }
    data = (((96 as u64)) as u32);
    {
        (0 as i32);
        writel_relaxed(data, ((((((*(phy)).base) as *mut u8).wrapping_offset(((36 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((60 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((28 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    minor_ver = readl_relaxed(((((((*(phy)).base) as *mut u8).wrapping_offset(((0 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    minor_ver = ((minor_ver) & ((((240 as i32)) as u32)));
    if ((minor_ver) >= ((((32 as i32)) as u32))) {
        (0 as i32);
        writel_relaxed((((4 as i32)) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((276 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    dsi_phy_hw_v4_0_lane_swap_config(phy, (((&raw mut (*(cfg)).lane_map)) as *mut dsi_lane_map));
    {
        (0 as i32);
        writel_relaxed((((64 as u64)) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((24 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed(vreg_ctrl_0, ((((((*(phy)).base) as *mut u8).wrapping_offset(((32 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed(vreg_ctrl_1, ((((((*(phy)).base) as *mut u8).wrapping_offset(((272 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed(glbl_str_swi_cal_sel_ctrl, ((((((*(phy)).base) as *mut u8).wrapping_offset(((268 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed(glbl_hstx_str_ctrl_0, ((((((*(phy)).base) as *mut u8).wrapping_offset(((236 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((17 as i32)) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((260 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((1 as i32)) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((264 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed(glbl_rescode_top_ctrl, ((((((*(phy)).base) as *mut u8).wrapping_offset(((244 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed(glbl_rescode_bot_ctrl, ((((((*(phy)).base) as *mut u8).wrapping_offset(((248 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((85 as i32)) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((256 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((127 as i32)) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((36 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    cmn_lane_ctrl0 = dsi_phy_hw_calc_cmn_lane_ctrl0(cfg);
    {
        (0 as i32);
        writel_relaxed(cmn_lane_ctrl0, ((((((*(phy)).base) as *mut u8).wrapping_offset(((160 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    match (((*(cfg)).pll_source) as i128) {
        0 | 1 => '__kf_sw_1: {
            data = (0 as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            data = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    {
        (0 as i32);
        writel_relaxed(((data) << (((2 as i32)) as u32)), ((((((*(phy)).base) as *mut u8).wrapping_offset(((20 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((180 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((196 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((200 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((6 as i32)) as isize))) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((204 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((7 as i32)) as isize))) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((208 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((8 as i32)) as isize))) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((212 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((9 as i32)) as isize))) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((216 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((10 as i32)) as isize))) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((220 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((11 as i32)) as isize))) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((224 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    dsi_phy_hw_v4_0_lane_settings(phy, cfg);
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: C-Phy enabled\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
}

// source line 380
unsafe extern "C" fn dsi_phy_hw_dphy_enable(mut phy: *mut dsi_phy_hw, mut cfg: *mut dsi_phy_cfg) {
    let mut timing: *mut dsi_phy_per_lane_cfgs = (((&raw mut (*(cfg)).timing)) as *mut dsi_phy_per_lane_cfgs);
    let mut data: u32 = 0 as u32;
    let mut minor_ver: u32 = (0 as u32);
    let mut less_than_1500_mhz: bool = ((0 as i32)) != 0;
    let mut vreg_ctrl_0: u32 = (0 as u32);
    let mut vreg_ctrl_1: u32 = (((92 as i32)) as u32);
    let mut glbl_str_swi_cal_sel_ctrl: u32 = (0 as u32);
    let mut glbl_hstx_str_ctrl_0: u32 = (0 as u32);
    let mut glbl_rescode_top_ctrl: u32 = (0 as u32);
    let mut glbl_rescode_bot_ctrl: u32 = (0 as u32);
    let mut split_link_enabled: bool = false;
    let mut lanes_per_sublink: u32 = 0 as u32;
    let mut cmn_lane_ctrl0: u32 = (0 as u32);
    if (((*(cfg)).bit_clk_rate_hz) <= ((((1500000000 as i32)) as u64))) {
        less_than_1500_mhz = ((1 as i32)) != 0;
    }
    if (((*(phy)).version) >= ((((4 as i32)) as u32))) {
        vreg_ctrl_0 = (((if (((less_than_1500_mhz) as i32)) != 0 { (83 as i32) } else { (82 as i32) })) as u32);
        glbl_rescode_top_ctrl = (((if (((less_than_1500_mhz) as i32)) != 0 { (60 as i32) } else { (0 as i32) })) as u32);
        glbl_rescode_bot_ctrl = (((if (((less_than_1500_mhz) as i32)) != 0 { (56 as i32) } else { (57 as i32) })) as u32);
        glbl_str_swi_cal_sel_ctrl = (0 as u32);
        glbl_hstx_str_ctrl_0 = (((136 as i32)) as u32);
    } else {
        if (((*(phy)).version) == ((((3 as i32)) as u32))) {
            vreg_ctrl_0 = (((if (((less_than_1500_mhz) as i32)) != 0 { (83 as i32) } else { (82 as i32) })) as u32);
            glbl_rescode_top_ctrl = (((if (((less_than_1500_mhz) as i32)) != 0 { (61 as i32) } else { (0 as i32) })) as u32);
            glbl_rescode_bot_ctrl = (((if (((less_than_1500_mhz) as i32)) != 0 { (57 as i32) } else { (60 as i32) })) as u32);
            glbl_str_swi_cal_sel_ctrl = (0 as u32);
            glbl_hstx_str_ctrl_0 = (((136 as i32)) as u32);
        } else {
            vreg_ctrl_0 = (((if (((less_than_1500_mhz) as i32)) != 0 { (91 as i32) } else { (89 as i32) })) as u32);
            glbl_str_swi_cal_sel_ctrl = (((if (((less_than_1500_mhz) as i32)) != 0 { (3 as i32) } else { (0 as i32) })) as u32);
            glbl_hstx_str_ctrl_0 = (((if (((less_than_1500_mhz) as i32)) != 0 { (102 as i32) } else { (136 as i32) })) as u32);
            glbl_rescode_top_ctrl = (((3 as i32)) as u32);
            glbl_rescode_bot_ctrl = (((60 as i32)) as u32);
        }
    }
    if (((*(phy)).version) >= ((((5 as i32)) as u32))) {
        glbl_rescode_top_ctrl = (((if (((less_than_1500_mhz) as i32)) != 0 { (61 as i32) } else { (1 as i32) })) as u32);
    }
    if (((*(phy)).version) == ((((6 as i32)) as u32))) {
        vreg_ctrl_0 = (((68 as i32)) as u32);
        vreg_ctrl_1 = (((25 as i32)) as u32);
    }
    split_link_enabled = ((*(cfg)).split_link).enabled;
    lanes_per_sublink = ((*(cfg)).split_link).lanes_per_sublink;
    data = (((96 as u64)) as u32);
    {
        (0 as i32);
        writel_relaxed(data, ((((((*(phy)).base) as *mut u8).wrapping_offset(((36 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    if split_link_enabled {
        data = readl_relaxed(((((((*(phy)).base) as *mut u8).wrapping_offset(((24 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        {
            (0 as i32);
            writel_relaxed(((((((data) as u64)) | ((32 as u64)))) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((24 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((60 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((28 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    minor_ver = readl_relaxed(((((((*(phy)).base) as *mut u8).wrapping_offset(((0 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    minor_ver = ((minor_ver) & ((((240 as i32)) as u32)));
    if ((minor_ver) >= ((((32 as i32)) as u32))) {
        (0 as i32);
        writel_relaxed((((4 as i32)) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((276 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    dsi_phy_hw_v4_0_lane_swap_config(phy, (((&raw mut (*(cfg)).lane_map)) as *mut dsi_lane_map));
    {
        (0 as i32);
        writel_relaxed(vreg_ctrl_0, ((((((*(phy)).base) as *mut u8).wrapping_offset(((32 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed(vreg_ctrl_1, ((((((*(phy)).base) as *mut u8).wrapping_offset(((272 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((48 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed(glbl_str_swi_cal_sel_ctrl, ((((((*(phy)).base) as *mut u8).wrapping_offset(((268 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed(glbl_hstx_str_ctrl_0, ((((((*(phy)).base) as *mut u8).wrapping_offset(((236 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((260 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed(glbl_rescode_top_ctrl, ((((((*(phy)).base) as *mut u8).wrapping_offset(((244 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed(glbl_rescode_bot_ctrl, ((((((*(phy)).base) as *mut u8).wrapping_offset(((248 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((85 as i32)) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((256 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    if split_link_enabled {
        if ((lanes_per_sublink) == ((((1 as i32)) as u32))) {
            {
                (0 as i32);
                writel_relaxed((((237 as i32)) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((36 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            }
            {
                (0 as i32);
                writel_relaxed((((53 as i32)) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((160 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            }
        } else {
            {
                (0 as i32);
                writel_relaxed((((255 as i32)) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((36 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            }
            {
                (0 as i32);
                writel_relaxed((((63 as i32)) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((160 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            }
        }
        {
            (0 as i32);
            writel_relaxed((((3 as i32)) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((436 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
    } else {
        {
            (0 as i32);
            writel_relaxed((((127 as i32)) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((36 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
        cmn_lane_ctrl0 = dsi_phy_hw_calc_cmn_lane_ctrl0(cfg);
        {
            (0 as i32);
            writel_relaxed(cmn_lane_ctrl0, ((((((*(phy)).base) as *mut u8).wrapping_offset(((160 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
    }
    {
        (0 as i32);
        writel_relaxed((((64 as i32)) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((44 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    match (((*(cfg)).pll_source) as i128) {
        0 | 1 => '__kf_sw_1: {
            data = (0 as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            data = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    {
        (0 as i32);
        writel_relaxed(((data) << (((2 as i32)) as u32)), ((((((*(phy)).base) as *mut u8).wrapping_offset(((20 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    dsi_phy_hw_v4_0_commit_phy_timing(phy, timing);
    dsi_phy_hw_v4_0_lane_settings(phy, cfg);
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: D-Phy enabled\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
}

// source line 519
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_hw_v4_0_enable(mut phy: *mut dsi_phy_hw, mut cfg: *mut dsi_phy_cfg) {
    let mut rc: i32 = (0 as i32);
    let mut status: u32 = 0 as u32;
    let mut delay_us: u32 = (((5 as i32)) as u32);
    let mut timeout_us: u32 = (((1000 as i32)) as u32);
    if (dsi_phy_hw_v4_0_is_pll_on(phy)) != 0 {
        { {
}
_printk(((b"\x014PLL turned on before configuring PHY\n\0".as_ptr()) as *const u8)) };
    }
    if (((*(phy)).version) >= ((((5 as i32)) as u32))) {
        {
            (0 as i32);
            writel_relaxed((((1 as i32)) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((428 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
        udelay((((500 as i32)) as u64));
    }
    rc = { let mut __timeout_us: u64 = ((timeout_us) as u64);
let mut __left_ns: i64 = ((((__timeout_us).wrapping_mul((((1000 as i64)) as u64)))) as i64);
let mut __delay_us: u64 = ((delay_us) as u64);
let mut __delay_ns: u64 = ((__delay_us).wrapping_mul((((1000 as i64)) as u64)));
let mut ___ret: i32 = 0 as i32;
{
    '__kf_loop_101: loop {
        let mut __expired: bool = (((__timeout_us) != 0) && (((__left_ns) < ((0 as i64)))));
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
        status = readl(((((((*(phy)).base) as *mut u8).wrapping_offset(((320 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        if (((((status) as u64)) & ((1 as u64)))) != 0 {
            ___ret = (0 as i32);
            break '__kf_loop_101;
        }
        if __expired {
            ___ret = ((110 as i32)).wrapping_neg();
            break '__kf_loop_101;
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
___ret };
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: Ref gen not ready. Aborting\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        return;
    }
    if (((*(cfg)).phy_type) == ((((1 as i32)) as u32))) {
        dsi_phy_hw_cphy_enable(phy, cfg);
    } else {
        dsi_phy_hw_dphy_enable(phy, cfg);
    }
}

// source line 555
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_hw_v4_0_disable(mut phy: *mut dsi_phy_hw, mut cfg: *mut dsi_phy_cfg) {
    let mut data: u32 = (0 as u32);
    if (dsi_phy_hw_v4_0_is_pll_on(phy)) != 0 {
        { {
}
_printk(((b"\x014[drm] [msm-dsi-warn]: DSI_%d: Turning OFF PHY while PLL is on\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
    }
    dsi_phy_hw_v4_0_config_lpcdrx(phy, cfg, ((0 as i32)) != 0);
    {
        (0 as i32);
        writel_relaxed((0 as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((428 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    udelay((((2 as i32)) as u64));
    data = readl_relaxed(((((((*(phy)).base) as *mut u8).wrapping_offset(((36 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    { let __old = data; let __nv = (__old & ((((!((159 as i32)))) as u32))); data = __nv; __nv };
    {
        (0 as i32);
        writel_relaxed(data, ((((((*(phy)).base) as *mut u8).wrapping_offset(((36 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((160 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((36 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: Phy disabled\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
}

// source line 584
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_hw_v4_0_toggle_resync_fifo(mut phy: *mut dsi_phy_hw) {
    {
        (0 as i32);
        writel_relaxed((0 as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((28 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    {
        (0 as i32);
        writel_relaxed((((1 as i32)) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((28 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 594
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_hw_v4_0_reset_clk_en_sel(mut phy: *mut dsi_phy_hw) {
    let mut data: u32 = (0 as u32);
    data = readl_relaxed(((((((*(phy)).base) as *mut u8).wrapping_offset(((20 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    { let __old = data; let __nv = (__old & ((((!((16 as u64)))) as u32))); data = __nv; __nv };
    {
        (0 as i32);
        writel_relaxed(data, ((((((*(phy)).base) as *mut u8).wrapping_offset(((20 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 606
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_hw_v4_0_wait_for_lane_idle(mut phy: *mut dsi_phy_hw, mut lanes: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut val: i32 = (0 as i32);
    let mut stop_state_mask: u32 = (0 as u32);
    let mut sleep_us: u32 = (((10 as i32)) as u32);
    let mut timeout_us: u32 = (((100 as i32)) as u32);
    let mut split_link_enabled: bool = dsi_phy_hw_v4_0_is_split_link_enabled(phy);
    stop_state_mask = (((16 as u64)) as u32);
    if split_link_enabled {
        { let __old = stop_state_mask; let __nv = (__old | ((((32 as u64)) as u32))); stop_state_mask = __nv; __nv };
    }
    if (((lanes) & ((((1 as i32)) as u32)))) != 0 {
        { let __old = stop_state_mask; let __nv = (__old | ((((1 as u64)) as u32))); stop_state_mask = __nv; __nv };
    }
    if (((lanes) & ((((2 as i32)) as u32)))) != 0 {
        { let __old = stop_state_mask; let __nv = (__old | ((((2 as u64)) as u32))); stop_state_mask = __nv; __nv };
    }
    if (((lanes) & ((((4 as i32)) as u32)))) != 0 {
        { let __old = stop_state_mask; let __nv = (__old | ((((4 as u64)) as u32))); stop_state_mask = __nv; __nv };
    }
    if (((lanes) & ((((8 as i32)) as u32)))) != 0 {
        { let __old = stop_state_mask; let __nv = (__old | ((((8 as u64)) as u32))); stop_state_mask = __nv; __nv };
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: polling for lanes to be in stop state, mask=0x%08x\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), stop_state_mask);
    rc = { let mut __timeout_us: u64 = ((timeout_us) as u64);
let mut __sleep_us: u64 = ((sleep_us) as u64);
let mut __timeout: i64 = ktime_add_us(ktime_get(), __timeout_us);
let mut ___ret: i32 = 0 as i32;
{
    if ((__sleep_us) != ((0 as u64))) {
        {
        }
    }
}
{
    '__kf_loop_101: loop {
        let mut __expired: bool = (((__timeout_us) != 0) && (((ktime_compare(ktime_get(), __timeout)) > ((0 as i32)))));
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
        val = ((readl(((((((*(phy)).base) as *mut u8).wrapping_offset(((332 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) as i32);
        if ((((((val) as u32)) & (stop_state_mask))) == (stop_state_mask)) {
            ___ret = (0 as i32);
            break '__kf_loop_101;
        }
        if __expired {
            ___ret = ((110 as i32)).wrapping_neg();
            break '__kf_loop_101;
        }
        if (__sleep_us) != 0 {
            usleep_range(((((__sleep_us) >> (((2 as i32)) as u32))).wrapping_add((((1 as i32)) as u64))), __sleep_us);
        }
        cpu_relax();
    }
}
___ret };
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: lanes not in stop state, LANE_STATUS=0x%08x\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), val);
        return rc;
    }
    return (0 as i32);
}

// source line 641
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_hw_v4_0_ulps_request(mut phy: *mut dsi_phy_hw, mut cfg: *mut dsi_phy_cfg, mut lanes: u32) {
    let mut reg: u32 = (0 as u32);
    let mut sl_lane_ctrl1: u32 = (0 as u32);
    if (((lanes) & ((((16 as i32)) as u32)))) != 0 {
        reg = (((16 as u64)) as u32);
    }
    if (((lanes) & ((((1 as i32)) as u32)))) != 0 {
        { let __old = reg; let __nv = (__old | ((((1 as u64)) as u32))); reg = __nv; __nv };
    }
    if (((lanes) & ((((2 as i32)) as u32)))) != 0 {
        { let __old = reg; let __nv = (__old | ((((2 as u64)) as u32))); reg = __nv; __nv };
    }
    if (((lanes) & ((((4 as i32)) as u32)))) != 0 {
        { let __old = reg; let __nv = (__old | ((((4 as u64)) as u32))); reg = __nv; __nv };
    }
    if (((lanes) & ((((8 as i32)) as u32)))) != 0 {
        { let __old = reg; let __nv = (__old | ((((8 as u64)) as u32))); reg = __nv; __nv };
    }
    if ((*(cfg)).split_link).enabled {
        { let __old = reg; let __nv = (__old | ((((128 as u64)) as u32))); reg = __nv; __nv };
    }
    if (*(cfg)).force_clk_lane_hs {
        { let __old = reg; let __nv = (__old | ((((96 as u64)) as u32))); reg = __nv; __nv };
        if ((*(cfg)).split_link).enabled {
            sl_lane_ctrl1 = readl_relaxed(((((((*(phy)).base) as *mut u8).wrapping_offset(((436 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
            { let __old = sl_lane_ctrl1; let __nv = (__old | ((((4 as u64)) as u32))); sl_lane_ctrl1 = __nv; __nv };
            {
                (0 as i32);
                writel_relaxed(sl_lane_ctrl1, ((((((*(phy)).base) as *mut u8).wrapping_offset(((436 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            }
        }
    }
    {
        (0 as i32);
        writel_relaxed(reg, ((((((*(phy)).base) as *mut u8).wrapping_offset(((164 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    usleep_range((((100 as i32)) as u64), (((110 as i32)) as u64));
    dsi_phy_hw_v4_0_config_lpcdrx(phy, cfg, ((0 as i32)) != 0);
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: ULPS requested for lanes 0x%x\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), lanes);
}

// source line 681
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_hw_v4_0_lane_reset(mut phy: *mut dsi_phy_hw) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut r#loop: i32 = (10 as i32);
    let mut u_dly: i32 = (200 as i32);
    let mut ln_status: u32 = (0 as u32);
    '__kf_loop_1: while ((((ln_status) != ((((31 as i32)) as u32)))) && ((r#loop) != 0)) {
        {
            (0 as i32);
            writel_relaxed((((31 as i32)) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((172 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
        { let __old = r#loop; let __nv = (__old).wrapping_sub(1); r#loop = __nv; __old };
        udelay(((u_dly) as u64));
        ln_status = readl_relaxed(((((((*(phy)).base) as *mut u8).wrapping_offset(((332 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: trial no: %d\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), r#loop);
    }
    if (!((r#loop) != 0)) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: could not reset phy lanes\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((172 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    return ret;
}

// source line 704
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_hw_v4_0_ulps_exit(mut phy: *mut dsi_phy_hw, mut cfg: *mut dsi_phy_cfg, mut lanes: u32) {
    let mut reg: u32 = (0 as u32);
    let mut sl_lane_ctrl1: u32 = (0 as u32);
    if (((lanes) & ((((16 as i32)) as u32)))) != 0 {
        reg = (((16 as u64)) as u32);
    }
    if (((lanes) & ((((1 as i32)) as u32)))) != 0 {
        { let __old = reg; let __nv = (__old | ((((1 as u64)) as u32))); reg = __nv; __nv };
    }
    if (((lanes) & ((((2 as i32)) as u32)))) != 0 {
        { let __old = reg; let __nv = (__old | ((((2 as u64)) as u32))); reg = __nv; __nv };
    }
    if (((lanes) & ((((4 as i32)) as u32)))) != 0 {
        { let __old = reg; let __nv = (__old | ((((4 as u64)) as u32))); reg = __nv; __nv };
    }
    if (((lanes) & ((((8 as i32)) as u32)))) != 0 {
        { let __old = reg; let __nv = (__old | ((((8 as u64)) as u32))); reg = __nv; __nv };
    }
    if ((*(cfg)).split_link).enabled {
        { let __old = reg; let __nv = (__old | ((((32 as u64)) as u32))); reg = __nv; __nv };
    }
    dsi_phy_hw_v4_0_config_lpcdrx(phy, cfg, ((1 as i32)) != 0);
    {
        (0 as i32);
        writel_relaxed(reg, ((((((*(phy)).base) as *mut u8).wrapping_offset(((168 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    usleep_range((((1000 as i32)) as u64), (((1010 as i32)) as u64));
    {
        (0 as i32);
        writel_relaxed((0 as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((164 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((168 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed(reg, ((((((*(phy)).base) as *mut u8).wrapping_offset(((172 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((172 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    usleep_range((((100 as i32)) as u64), (((110 as i32)) as u64));
    if (*(cfg)).force_clk_lane_hs {
        reg = (((96 as u64)) as u32);
        {
            (0 as i32);
            writel_relaxed(reg, ((((((*(phy)).base) as *mut u8).wrapping_offset(((164 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
        if ((*(cfg)).split_link).enabled {
            sl_lane_ctrl1 = readl_relaxed(((((((*(phy)).base) as *mut u8).wrapping_offset(((436 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
            { let __old = sl_lane_ctrl1; let __nv = (__old | ((((4 as u64)) as u32))); sl_lane_ctrl1 = __nv; __nv };
            {
                (0 as i32);
                writel_relaxed(sl_lane_ctrl1, ((((((*(phy)).base) as *mut u8).wrapping_offset(((436 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            }
        }
    }
}

// source line 755
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_hw_v4_0_get_lanes_in_ulps(mut phy: *mut dsi_phy_hw) -> u32 {
    let mut lanes: u32 = (0 as u32);
    lanes = readl_relaxed(((((((*(phy)).base) as *mut u8).wrapping_offset(((328 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: lanes in ulps = 0x%x\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), lanes);
    return lanes;
}

// source line 764
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_hw_v4_0_is_lanes_in_ulps(mut lanes: u32, mut ulps_lanes: u32) -> bool {
    if (((lanes) & (ulps_lanes))) != 0 {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 772
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_hw_timing_val_v4_0(mut timing_cfg: *mut dsi_phy_per_lane_cfgs, mut timing_val: *mut u32, mut size: u32) -> i32 {
    let mut i: i32 = (0 as i32);
    if ((size) != ((((14 as i32)) as u32))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Unexpected timing array size %d\n\0".as_ptr()) as *const u8), size);
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (size))) { break '__kf_loop_1; }
            (*((((&raw mut (*(timing_cfg)).lane_v4)) as *mut u8)).wrapping_offset((i) as isize)) = (((*(timing_val).wrapping_offset((i) as isize))) as u8);
        }
    }
    return (0 as i32);
}

// source line 787
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_hw_v4_0_dyn_refresh_config(mut phy: *mut dsi_phy_hw, mut cfg: *mut dsi_phy_cfg, mut is_master: bool) {
    let mut reg: u32 = 0 as u32;
    let mut cmn_lane_ctrl0: u32 = dsi_phy_hw_calc_cmn_lane_ctrl0(cfg);
    if is_master {
        writel_relaxed((((((((((((((*((((&raw mut ((*(cfg)).timing).lane_v4)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((3014656 as i32)))) | ((((((*((((&raw mut ((*(cfg)).timing).lane_v4)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((45 as i32)))) as u32), ((((((*(phy)).dyn_pll_base) as *mut u8).wrapping_offset(((96 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        writel_relaxed((((((((((((((*((((&raw mut ((*(cfg)).timing).lane_v4)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((3145728 as i32)))) | ((((((*((((&raw mut ((*(cfg)).timing).lane_v4)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((47 as i32)))) as u32), ((((((*(phy)).dyn_pll_base) as *mut u8).wrapping_offset(((100 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        writel_relaxed((((((((((((((*((((&raw mut ((*(cfg)).timing).lane_v4)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((3276800 as i32)))) | ((((((*((((&raw mut ((*(cfg)).timing).lane_v4)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((49 as i32)))) as u32), ((((((*(phy)).dyn_pll_base) as *mut u8).wrapping_offset(((104 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        writel_relaxed((((((((((((((*((((&raw mut ((*(cfg)).timing).lane_v4)) as *mut u8)).wrapping_offset(((7 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((3407872 as i32)))) | ((((((*((((&raw mut ((*(cfg)).timing).lane_v4)) as *mut u8)).wrapping_offset(((6 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((51 as i32)))) as u32), ((((((*(phy)).dyn_pll_base) as *mut u8).wrapping_offset(((108 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        writel_relaxed((((((((((((((*((((&raw mut ((*(cfg)).timing).lane_v4)) as *mut u8)).wrapping_offset(((9 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((3538944 as i32)))) | ((((((*((((&raw mut ((*(cfg)).timing).lane_v4)) as *mut u8)).wrapping_offset(((8 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((53 as i32)))) as u32), ((((((*(phy)).dyn_pll_base) as *mut u8).wrapping_offset(((112 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        writel_relaxed((((((((((((((*((((&raw mut ((*(cfg)).timing).lane_v4)) as *mut u8)).wrapping_offset(((11 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((3670016 as i32)))) | ((((((*((((&raw mut ((*(cfg)).timing).lane_v4)) as *mut u8)).wrapping_offset(((10 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((55 as i32)))) as u32), ((((((*(phy)).dyn_pll_base) as *mut u8).wrapping_offset(((116 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        writel_relaxed((((((((((((((*((((&raw mut ((*(cfg)).timing).lane_v4)) as *mut u8)).wrapping_offset(((13 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((3801088 as i32)))) | ((((((*((((&raw mut ((*(cfg)).timing).lane_v4)) as *mut u8)).wrapping_offset(((12 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((57 as i32)))) as u32), ((((((*(phy)).dyn_pll_base) as *mut u8).wrapping_offset(((120 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        writel_relaxed(((((((((cmn_lane_ctrl0) << (((24 as i32)) as u32))) | ((((2621440 as i32)) as u32)))) | ((((32512 as i32)) as u32)))) | ((((9 as i32)) as u32))), ((((((*(phy)).dyn_pll_base) as *mut u8).wrapping_offset(((124 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    } else {
        reg = readl_relaxed(((((((*(phy)).base) as *mut u8).wrapping_offset(((20 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        { let __old = reg; let __nv = (__old & ((((!((32 as u64)))) as u32))); reg = __nv; __nv };
        writel_relaxed((((((((983040 as i32)) as u32)) | (((reg) << (((8 as i32)) as u32))))) | ((((5 as i32)) as u32))), ((((((*(phy)).dyn_pll_base) as *mut u8).wrapping_offset(((20 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        writel_relaxed((((((((((((*((((&raw mut ((*(cfg)).timing).lane_v4)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((2949120 as i32)))) | ((7 as i32)))) as u32), ((((((*(phy)).dyn_pll_base) as *mut u8).wrapping_offset(((24 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        writel_relaxed((((((((((((((*((((&raw mut ((*(cfg)).timing).lane_v4)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((3080192 as i32)))) | ((((((*((((&raw mut ((*(cfg)).timing).lane_v4)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((46 as i32)))) as u32), ((((((*(phy)).dyn_pll_base) as *mut u8).wrapping_offset(((28 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        writel_relaxed((((((((((((((*((((&raw mut ((*(cfg)).timing).lane_v4)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((3211264 as i32)))) | ((((((*((((&raw mut ((*(cfg)).timing).lane_v4)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((48 as i32)))) as u32), ((((((*(phy)).dyn_pll_base) as *mut u8).wrapping_offset(((32 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        writel_relaxed((((((((((((((*((((&raw mut ((*(cfg)).timing).lane_v4)) as *mut u8)).wrapping_offset(((6 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((3342336 as i32)))) | ((((((*((((&raw mut ((*(cfg)).timing).lane_v4)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((50 as i32)))) as u32), ((((((*(phy)).dyn_pll_base) as *mut u8).wrapping_offset(((36 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        writel_relaxed((((((((((((((*((((&raw mut ((*(cfg)).timing).lane_v4)) as *mut u8)).wrapping_offset(((8 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((3473408 as i32)))) | ((((((*((((&raw mut ((*(cfg)).timing).lane_v4)) as *mut u8)).wrapping_offset(((7 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((52 as i32)))) as u32), ((((((*(phy)).dyn_pll_base) as *mut u8).wrapping_offset(((40 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        writel_relaxed((((((((((((((*((((&raw mut ((*(cfg)).timing).lane_v4)) as *mut u8)).wrapping_offset(((10 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((3604480 as i32)))) | ((((((*((((&raw mut ((*(cfg)).timing).lane_v4)) as *mut u8)).wrapping_offset(((9 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((54 as i32)))) as u32), ((((((*(phy)).dyn_pll_base) as *mut u8).wrapping_offset(((44 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        writel_relaxed((((((((((((((*((((&raw mut ((*(cfg)).timing).lane_v4)) as *mut u8)).wrapping_offset(((12 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((3735552 as i32)))) | ((((((*((((&raw mut ((*(cfg)).timing).lane_v4)) as *mut u8)).wrapping_offset(((11 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((56 as i32)))) as u32), ((((((*(phy)).dyn_pll_base) as *mut u8).wrapping_offset(((48 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        writel_relaxed((((((((2131296256 as i32)) | ((((((*((((&raw mut ((*(cfg)).timing).lane_v4)) as *mut u8)).wrapping_offset(((13 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((58 as i32)))) as u32), ((((((*(phy)).dyn_pll_base) as *mut u8).wrapping_offset(((52 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        writel_relaxed((((((((1074462720 as i32)) as u32)) | (((cmn_lane_ctrl0) << (((8 as i32)) as u32))))) | ((((40 as i32)) as u32))), ((((((*(phy)).dyn_pll_base) as *mut u8).wrapping_offset(((56 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        reg = (((64 as i32)) as u32);
        '__kf_loop_1: while ((reg) <= ((((136 as i32)) as u32))) {
            writel_relaxed((((((((2131296256 as i32)) as u32)) | (((cmn_lane_ctrl0) << (((8 as i32)) as u32))))) | ((((40 as i32)) as u32))), ((((((*(phy)).dyn_pll_base) as *mut u8).wrapping_offset((reg) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            { let __old = reg; let __nv = __old.wrapping_add((((4 as i32)) as u32)); reg = __nv; __nv };
        }
        writel_relaxed((0 as u32), ((((((*(phy)).dyn_pll_base) as *mut u8).wrapping_offset(((148 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        writel_relaxed((0 as u32), ((((((*(phy)).dyn_pll_base) as *mut u8).wrapping_offset(((152 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 874
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_hw_v4_0_dyn_refresh_pipe_delay(mut phy: *mut dsi_phy_hw, mut delay: *mut dsi_dyn_clk_delay) {
    if (!(!(delay).is_null())) {
        return;
    }
    writel_relaxed((*(delay)).pipe_delay, ((((((*(phy)).dyn_pll_base) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed((*(delay)).pipe_delay2, ((((((*(phy)).dyn_pll_base) as *mut u8).wrapping_offset(((8 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed((*(delay)).pll_delay, ((((((*(phy)).dyn_pll_base) as *mut u8).wrapping_offset(((12 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
}

// source line 888
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_hw_v4_0_dyn_refresh_trigger_sel(mut phy: *mut dsi_phy_hw, mut is_master: bool) {
    let mut reg: u32 = 0 as u32;
    if is_master {
        reg = readl_relaxed(((((((*(phy)).dyn_pll_base) as *mut u8).wrapping_offset(((0 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        { let __old = reg; let __nv = (__old | ((((131072 as u64)) as u32))); reg = __nv; __nv };
        writel_relaxed(reg, ((((((*(phy)).dyn_pll_base) as *mut u8).wrapping_offset(((0 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
}

// source line 905
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_hw_v4_0_dyn_refresh_helper(mut phy: *mut dsi_phy_hw, mut offset: u32) {
    let mut reg: u32 = 0 as u32;
    if (!((offset) != 0)) {
        reg = readl_relaxed(((((((*(phy)).dyn_pll_base) as *mut u8).wrapping_offset(((0 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        { let __old = reg; let __nv = (__old & ((((!((205057 as u64)))) as u32))); reg = __nv; __nv };
        writel_relaxed(reg, ((((((*(phy)).dyn_pll_base) as *mut u8).wrapping_offset(((0 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
        return;
    }
    if (((((offset) as u64)) & ((2 as u64)))) != 0 {
        reg = readl_relaxed(((((((*(phy)).dyn_pll_base) as *mut u8).wrapping_offset(((0 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        { let __old = reg; let __nv = (__old | ((((8192 as u64)) as u32))); reg = __nv; __nv };
        writel_relaxed(reg, ((((((*(phy)).dyn_pll_base) as *mut u8).wrapping_offset(((0 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    if (((((offset) as u64)) & ((4 as u64)))) != 0 {
        reg = readl_relaxed(((((((*(phy)).dyn_pll_base) as *mut u8).wrapping_offset(((0 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        { let __old = reg; let __nv = (__old | ((((65536 as u64)) as u32))); reg = __nv; __nv };
        writel_relaxed(reg, ((((((*(phy)).dyn_pll_base) as *mut u8).wrapping_offset(((0 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    if (((((offset) as u64)) & ((16 as u64)))) != 0 {
        reg = readl_relaxed(((((((*(phy)).dyn_pll_base) as *mut u8).wrapping_offset(((0 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        { let __old = reg; let __nv = (__old | ((((1 as u64)) as u32))); reg = __nv; __nv };
        writel_relaxed(reg, ((((((*(phy)).dyn_pll_base) as *mut u8).wrapping_offset(((0 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    if (((((offset) as u64)) & ((8 as u64)))) != 0 {
        reg = readl_relaxed(((((((*(phy)).dyn_pll_base) as *mut u8).wrapping_offset(((0 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        { let __old = reg; let __nv = (__old | ((((256 as u64)) as u32))); reg = __nv; __nv };
        writel_relaxed(reg, ((((((*(phy)).dyn_pll_base) as *mut u8).wrapping_offset(((0 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
    }
}

// source line 948
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_hw_v4_0_cache_phy_timings(mut timings: *mut dsi_phy_per_lane_cfgs, mut dst: *mut u32, mut size: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    if (((((!(!(timings).is_null()))) || ((!(!(dst).is_null()))))) || ((!((size) != 0)))) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((size) != ((((14 as i32)) as u32))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: size mis-match\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (size))) { break '__kf_loop_1; }
            (*(dst).wrapping_offset((i) as isize)) = (((*((((&raw mut (*(timings)).lane_v4)) as *mut u8)).wrapping_offset((i) as isize))) as u32);
        }
    }
    return (0 as i32);
}

// source line 967
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_hw_v4_0_set_continuous_clk(mut phy: *mut dsi_phy_hw, mut enable: bool) {
    let mut reg: u32 = (0 as u32);
    let mut sl_lane_ctrl1: u32 = (0 as u32);
    let mut is_split_link_enabled: bool = dsi_phy_hw_v4_0_is_split_link_enabled(phy);
    reg = readl_relaxed(((((((*(phy)).base) as *mut u8).wrapping_offset(((164 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    if enable {
        { let __old = reg; let __nv = (__old | ((((96 as u64)) as u32))); reg = __nv; __nv };
    } else {
        { let __old = reg; let __nv = (__old & ((((!((96 as u64)))) as u32))); reg = __nv; __nv };
    }
    {
        (0 as i32);
        writel_relaxed(reg, ((((((*(phy)).base) as *mut u8).wrapping_offset(((164 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    if is_split_link_enabled {
        sl_lane_ctrl1 = readl_relaxed(((((((*(phy)).base) as *mut u8).wrapping_offset(((436 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        if enable {
            { let __old = sl_lane_ctrl1; let __nv = (__old | ((((4 as u64)) as u32))); sl_lane_ctrl1 = __nv; __nv };
        } else {
            { let __old = sl_lane_ctrl1; let __nv = (__old & ((((!((4 as u64)))) as u32))); sl_lane_ctrl1 = __nv; __nv };
        }
        {
            (0 as i32);
            writel_relaxed(sl_lane_ctrl1, ((((((*(phy)).base) as *mut u8).wrapping_offset(((436 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 994
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_hw_v4_0_get_phy_timing(mut phy: *mut dsi_phy_hw, mut phy_timming: *mut u32, mut size: u32) {
    if (((((!(!(phy_timming).is_null()))) || ((!(!(phy).is_null()))))) || ((!((size) != 0)))) {
        return;
    }
    if ((size) != ((((14 as i32)) as u32))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Unexpected timing array size %d\n\0".as_ptr()) as *const u8), size);
        return;
    }
    (*(phy_timming).wrapping_offset(((0 as i32)) as isize)) = readl_relaxed(((((((*(phy)).base) as *mut u8).wrapping_offset(((180 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    (*(phy_timming).wrapping_offset(((1 as i32)) as isize)) = readl_relaxed(((((((*(phy)).base) as *mut u8).wrapping_offset(((184 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    (*(phy_timming).wrapping_offset(((2 as i32)) as isize)) = readl_relaxed(((((((*(phy)).base) as *mut u8).wrapping_offset(((188 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    (*(phy_timming).wrapping_offset(((3 as i32)) as isize)) = readl_relaxed(((((((*(phy)).base) as *mut u8).wrapping_offset(((192 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    (*(phy_timming).wrapping_offset(((4 as i32)) as isize)) = readl_relaxed(((((((*(phy)).base) as *mut u8).wrapping_offset(((196 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    (*(phy_timming).wrapping_offset(((5 as i32)) as isize)) = readl_relaxed(((((((*(phy)).base) as *mut u8).wrapping_offset(((200 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    (*(phy_timming).wrapping_offset(((6 as i32)) as isize)) = readl_relaxed(((((((*(phy)).base) as *mut u8).wrapping_offset(((204 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    (*(phy_timming).wrapping_offset(((7 as i32)) as isize)) = readl_relaxed(((((((*(phy)).base) as *mut u8).wrapping_offset(((208 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    (*(phy_timming).wrapping_offset(((8 as i32)) as isize)) = readl_relaxed(((((((*(phy)).base) as *mut u8).wrapping_offset(((212 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    (*(phy_timming).wrapping_offset(((9 as i32)) as isize)) = readl_relaxed(((((((*(phy)).base) as *mut u8).wrapping_offset(((216 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    (*(phy_timming).wrapping_offset(((10 as i32)) as isize)) = readl_relaxed(((((((*(phy)).base) as *mut u8).wrapping_offset(((220 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    (*(phy_timming).wrapping_offset(((11 as i32)) as isize)) = readl_relaxed(((((((*(phy)).base) as *mut u8).wrapping_offset(((224 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    (*(phy_timming).wrapping_offset(((12 as i32)) as isize)) = readl_relaxed(((((((*(phy)).base) as *mut u8).wrapping_offset(((228 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    (*(phy_timming).wrapping_offset(((13 as i32)) as isize)) = readl_relaxed(((((((*(phy)).base) as *mut u8).wrapping_offset(((232 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
}

// source line 1020
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_hw_v4_0_phy_idle_off(mut phy: *mut dsi_phy_hw, mut cfg: *mut dsi_phy_cfg) {
    if (dsi_phy_hw_v4_0_is_pll_on(phy)) != 0 {
        { {
}
_printk(((b"\x014[drm] [msm-dsi-warn]: DSI_%d: Turning OFF PHY while PLL is on\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
    }
    if (((*(phy)).version) >= ((((4 as i32)) as u32))) {
        {
            (0 as i32);
            writel_relaxed((((1 as i32)) as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((276 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
        {
            (0 as i32);
            writel_relaxed((0 as u32), ((((((*(phy)).base) as *mut u8).wrapping_offset(((48 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
    }
}

