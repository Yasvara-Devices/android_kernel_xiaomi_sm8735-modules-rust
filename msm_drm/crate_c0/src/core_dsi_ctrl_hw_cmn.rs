// ===========================================================================
// LAYER 1: Module Core Logic — dsi_ctrl_hw_cmn
// Source: qcom/opensource/display-drivers/msm/dsi/dsi_ctrl_hw_cmn.c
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
    pub static cmd_mode_format_map: [u8; 8] = unsafe { { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (((6 as i32)) as u8);
__init[1] = (((7 as i32)) as u8);
__init[2] = (((8 as i32)) as u8);
__init[3] = (((8 as i32)) as u8);
__init[4] = (0 as u8);
__init[5] = (((3 as i32)) as u8);
__init[6] = (((4 as i32)) as u8);
__init[7] = (((9 as i32)) as u8);
__init } };
    pub static video_mode_format_map: [u8; 8] = unsafe { { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((1 as i32)) as u8);
__init[2] = (((2 as i32)) as u8);
__init[3] = (((3 as i32)) as u8);
__init[4] = (((3 as i32)) as u8);
__init[5] = (((3 as i32)) as u8);
__init[6] = (((3 as i32)) as u8);
__init[7] = (((4 as i32)) as u8);
__init } };
}
use __globals::cmd_mode_format_map;
use __globals::video_mode_format_map;

// source line 29
unsafe extern "C" fn dsi_dsc_compression_enabled(mut mode: *mut dsi_mode_info) -> bool {
    return ((((((*(mode)).dsc_enabled) as i32)) != 0) && (!((*(mode)).dsc).is_null()));
}

// source line 34
unsafe extern "C" fn dsi_vdc_compression_enabled(mut mode: *mut dsi_mode_info) -> bool {
    return ((((((*(mode)).vdc_enabled) as i32)) != 0) && (!((*(mode)).vdc).is_null()));
}

// source line 39
unsafe extern "C" fn dsi_compression_enabled(mut mode: *mut dsi_mode_info) -> bool {
    return (((((dsi_dsc_compression_enabled(mode)) as i32)) != 0) || ((((dsi_vdc_compression_enabled(mode)) as i32)) != 0));
}

// source line 57
unsafe extern "C" fn dsi_split_link_setup(mut ctrl: *mut dsi_ctrl_hw, mut cfg: *mut dsi_host_common_cfg) {
    let mut reg: u32 = 0 as u32;
    if (!(((*(cfg)).split_link).enabled)) {
        return;
    }
    reg = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((816 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    { let __old = reg; let __nv = (__old & ((((!((28672 as i32)))) as u32))); reg = __nv; __nv };
    { let __old = reg; let __nv = (__old | ((((12288 as u64)) as u32))); reg = __nv; __nv };
    { let __old = reg; let __nv = (__old & ((((!((7340032 as i32)))) as u32))); reg = __nv; __nv };
    { let __old = reg; let __nv = (__old | ((((5242880 as u64)) as u32))); reg = __nv; __nv };
    if ((*(cfg)).split_link).sublink_swap {
        if ((((*(cfg)).split_link).panel_mode) == ((((2 as i32)) as u32))) {
            { let __old = reg; let __nv = (__old | ((((256 as u64)) as u32))); reg = __nv; __nv };
        } else {
            { let __old = reg; let __nv = (__old | ((((16 as u64)) as u32))); reg = __nv; __nv };
        }
    }
    { let __old = reg; let __nv = (__old | ((((1 as i32)) as u32))); reg = __nv; __nv };
    {
        (0 as i32);
        writel_relaxed(reg, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((816 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 97
unsafe extern "C" fn dsi_setup_trigger_controls(mut ctrl: *mut dsi_ctrl_hw, mut cfg: *mut dsi_host_common_cfg) {
    let mut reg: u32 = 0 as u32;
    let mut trigger_map: [u8; 6] = { let mut __init: [u8; 6] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((2 as i32)) as u8);
__init[2] = (((1 as i32)) as u8);
__init[3] = (((4 as i32)) as u8);
__init[4] = (((5 as i32)) as u8);
__init[5] = (((6 as i32)) as u8);
__init };
    reg = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((132 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    if (((*(cfg)).te_mode) == ((((1 as i32)) as u32))) {
        { let __old = reg; let __nv = (__old | ((((2147483648 as u64)) as u32))); reg = __nv; __nv };
    } else {
        { let __old = reg; let __nv = (__old & ((((!((2147483648 as u64)))) as u32))); reg = __nv; __nv };
    }
    { let __old = reg; let __nv = (__old & ((((!((112 as i32)))) as u32))); reg = __nv; __nv };
    { let __old = reg; let __nv = (__old | ((((((((((*((((&raw mut (trigger_map))) as *const u8)).wrapping_offset(((*(cfg)).mdp_cmd_trigger) as isize))) as i32)) & ((7 as i32)))) << (((4 as i32)) as u32))) as u32))); reg = __nv; __nv };
    {
        (0 as i32);
        writel_relaxed(reg, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((132 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
}

// source line 123
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_cmn_host_setup(mut ctrl: *mut dsi_ctrl_hw, mut cfg: *mut dsi_host_common_cfg) {
    let mut reg_value: u32 = (0 as u32);
    dsi_setup_trigger_controls(ctrl, cfg);
    dsi_split_link_setup(ctrl, cfg);
    reg_value = (((((*(cfg)).t_clk_post) & ((((63 as i32)) as u32)))) << (((8 as i32)) as u32));
    { let __old = reg_value; let __nv = (__old | ((((*(cfg)).t_clk_pre) & ((((63 as i32)) as u32))))); reg_value = __nv; __nv };
    {
        (0 as i32);
        writel_relaxed(reg_value, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((196 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    reg_value = (((if ((((*(cfg)).append_tx_eot) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u32);
    { let __old = reg_value; let __nv = (__old | ((((if ((((*(cfg)).ignore_rx_eot) as i32)) != 0 { (16 as i32) } else { (0 as i32) })) as u32))); reg_value = __nv; __nv };
    {
        (0 as i32);
        writel_relaxed(reg_value, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((204 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((575 as i32)) as u32), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((284 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    reg_value = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    { let __old = reg_value; let __nv = (__old | ((((if ((((*(cfg)).en_crc_check) as i32)) != 0 { (16777216 as u64) } else { (0 as u64) })) as u32))); reg_value = __nv; __nv };
    { let __old = reg_value; let __nv = (__old | ((((if ((((*(cfg)).en_ecc_check) as i32)) != 0 { (1048576 as u64) } else { (0 as u64) })) as u32))); reg_value = __nv; __nv };
    { let __old = reg_value; let __nv = (__old | ((((256 as u64)) as u32))); reg_value = __nv; __nv };
    { let __old = reg_value; let __nv = (__old | ((((if ((((*(cfg)).data_lanes) & ((((8 as i32)) as u32)))) != 0 { (128 as u64) } else { (0 as u64) })) as u32))); reg_value = __nv; __nv };
    { let __old = reg_value; let __nv = (__old | ((((if ((((*(cfg)).data_lanes) & ((((4 as i32)) as u32)))) != 0 { (64 as u64) } else { (0 as u64) })) as u32))); reg_value = __nv; __nv };
    { let __old = reg_value; let __nv = (__old | ((((if ((((*(cfg)).data_lanes) & ((((2 as i32)) as u32)))) != 0 { (32 as u64) } else { (0 as u64) })) as u32))); reg_value = __nv; __nv };
    { let __old = reg_value; let __nv = (__old | ((((if ((((*(cfg)).data_lanes) & ((((1 as i32)) as u32)))) != 0 { (16 as u64) } else { (0 as u64) })) as u32))); reg_value = __nv; __nv };
    {
        (0 as i32);
        writel_relaxed(reg_value, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    if (((*(cfg)).phy_type) == ((((1 as i32)) as u32))) {
        (0 as i32);
        writel_relaxed((((1 as u64)) as u32), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((728 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    if (*(ctrl)).phy_pll_bypass {
        (0 as i32);
        writel_relaxed((((268435456 as u64)) as u32), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((712 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: Host configuration complete\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
}

// source line 173
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_cmn_ulps_request(mut ctrl: *mut dsi_ctrl_hw, mut lanes: u32) {
    let mut reg: u32 = (0 as u32);
    reg = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((172 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    if (((lanes) & ((((16 as i32)) as u32)))) != 0 {
        { let __old = reg; let __nv = (__old | ((((16 as u64)) as u32))); reg = __nv; __nv };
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
    {
        (0 as i32);
        writel_relaxed(reg, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((172 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    usleep_range((((100 as i32)) as u64), (((110 as i32)) as u64));
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: ULPS requested for lanes 0x%x\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), lanes);
}

// source line 209
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_cmn_ulps_exit(mut ctrl: *mut dsi_ctrl_hw, mut lanes: u32) {
    let mut reg: u32 = (0 as u32);
    let mut prev_reg: u32 = (0 as u32);
    prev_reg = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((172 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    { let __old = prev_reg; let __nv = (__old & ((((16777216 as u64)) as u32))); prev_reg = __nv; __nv };
    if (((lanes) & ((((16 as i32)) as u32)))) != 0 {
        { let __old = reg; let __nv = (__old | ((((4096 as u64)) as u32))); reg = __nv; __nv };
    }
    if (((lanes) & ((((1 as i32)) as u32)))) != 0 {
        { let __old = reg; let __nv = (__old | ((((256 as u64)) as u32))); reg = __nv; __nv };
    }
    if (((lanes) & ((((2 as i32)) as u32)))) != 0 {
        { let __old = reg; let __nv = (__old | ((((512 as u64)) as u32))); reg = __nv; __nv };
    }
    if (((lanes) & ((((4 as i32)) as u32)))) != 0 {
        { let __old = reg; let __nv = (__old | ((((1024 as u64)) as u32))); reg = __nv; __nv };
    }
    if (((lanes) & ((((8 as i32)) as u32)))) != 0 {
        { let __old = reg; let __nv = (__old | ((((2048 as u64)) as u32))); reg = __nv; __nv };
    }
    {
        (0 as i32);
        writel_relaxed(((reg) | (prev_reg)), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((172 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    usleep_range((((1000 as i32)) as u64), (((1010 as i32)) as u64));
    {
        (0 as i32);
        writel_relaxed(((((reg) << (((8 as i32)) as u32))) | (prev_reg)), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((172 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    {
        (0 as i32);
        writel_relaxed((((0 as u32)) | (prev_reg)), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((172 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: ULPS exit request for lanes=0x%x\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), lanes);
}

// source line 257
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_cmn_get_lanes_in_ulps(mut ctrl: *mut dsi_ctrl_hw) -> u32 {
    let mut reg: u32 = (0 as u32);
    let mut lanes: u32 = (0 as u32);
    reg = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((168 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    if (!((((((reg) as u64)) & ((256 as u64)))) != 0)) {
        { let __old = lanes; let __nv = (__old | ((((1 as i32)) as u32))); lanes = __nv; __nv };
    }
    if (!((((((reg) as u64)) & ((512 as u64)))) != 0)) {
        { let __old = lanes; let __nv = (__old | ((((2 as i32)) as u32))); lanes = __nv; __nv };
    }
    if (!((((((reg) as u64)) & ((1024 as u64)))) != 0)) {
        { let __old = lanes; let __nv = (__old | ((((4 as i32)) as u32))); lanes = __nv; __nv };
    }
    if (!((((((reg) as u64)) & ((2048 as u64)))) != 0)) {
        { let __old = lanes; let __nv = (__old | ((((8 as i32)) as u32))); lanes = __nv; __nv };
    }
    if (!((((((reg) as u64)) & ((4096 as u64)))) != 0)) {
        { let __old = lanes; let __nv = (__old | ((((16 as i32)) as u32))); lanes = __nv; __nv };
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: lanes in ulps = 0x%x\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), lanes);
    return lanes;
}

// source line 282
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_cmn_phy_sw_reset(mut ctrl: *mut dsi_ctrl_hw) {
    {
        (0 as i32);
        writel_relaxed((((16777217 as u64)) as u32), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((300 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    udelay((((1000 as i32)) as u64));
    {
        (0 as i32);
        writel_relaxed((0 as u32), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((300 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    udelay((((100 as i32)) as u64));
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: phy sw reset done\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
}

// source line 304
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_cmn_soft_reset(mut ctrl: *mut dsi_ctrl_hw) {
    let mut reg: u32 = (0 as u32);
    let mut reg_ctrl: u32 = (0 as u32);
    reg_ctrl = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    {
        (0 as i32);
        writel_relaxed(((reg_ctrl) & ((((!((7 as i32)))) as u32))), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    reg = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((284 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    {
        (0 as i32);
        writel_relaxed(((((((reg) as u64)) | ((2100031 as u64)))) as u32), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((284 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    {
        (0 as i32);
        writel_relaxed((((1 as i32)) as u32), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((280 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    udelay((((1 as i32)) as u64));
    {
        (0 as i32);
        writel_relaxed((0 as u32), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((280 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    {
        (0 as i32);
        writel_relaxed(reg, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((284 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    {
        (0 as i32);
        writel_relaxed(reg_ctrl, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: ctrl soft reset done\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_ctrl_hw_cmn_soft_reset\0".as_ptr()) as *const u8), (334 as i32), ((-1i128) as i32), (*(ctrl)).index, (3235823343 as u32));
}

// source line 344
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_cmn_setup_misr(mut ctrl: *mut dsi_ctrl_hw, mut panel_mode: u32, mut enable: bool, mut frame_count: u32) {
    let mut addr: u32 = 0 as u32;
    let mut config: u32 = (0 as u32);
    if ((panel_mode) == ((((2 as i32)) as u32))) {
        addr = (((160 as i32)) as u32);
        if enable {
            config = (((268435456 as u64)) as u32);
        }
    } else {
        addr = (((164 as i32)) as u32);
        if enable {
            config = (((65536 as u64)) as u32);
        }
        if ((frame_count) > ((((255 as i32)) as u32))) {
            frame_count = (((255 as i32)) as u32);
        }
        { let __old = config; let __nv = (__old | (((frame_count) << (((8 as i32)) as u32)))); config = __nv; __nv };
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: MISR ctrl: 0x%x\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), config);
    {
        (0 as i32);
        writel_relaxed(config, ((((((*(ctrl)).base) as *mut u8).wrapping_offset((addr) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 375
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_cmn_collect_misr(mut ctrl: *mut dsi_ctrl_hw, mut panel_mode: u32) -> u32 {
    let mut addr: u32 = 0 as u32;
    let mut enabled: u32 = 0 as u32;
    let mut misr: u32 = (0 as u32);
    if ((panel_mode) == ((((2 as i32)) as u32))) {
        addr = (((308 as i32)) as u32);
        enabled = ((((((readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((160 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) as u64)) & ((268435456 as u64)))) as u32);
    } else {
        addr = (((320 as i32)) as u32);
        enabled = ((((((readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((164 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) as u64)) & ((65536 as u64)))) as u32);
    }
    if (enabled) != 0 {
        misr = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset((addr) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: MISR enabled %x value: 0x%x\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), enabled, misr);
    return misr;
}

// source line 406
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_cmn_set_timing_db(mut ctrl: *mut dsi_ctrl_hw, mut enable: bool) {
    if enable {
        (0 as i32);
        writel_relaxed((((1 as i32)) as u32), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((488 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    } else {
        (0 as i32);
        writel_relaxed((0 as u32), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((488 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: ctrl timing DB set:%d\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((enable) as i32));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_ctrl_hw_cmn_set_timing_db\0".as_ptr()) as *const u8), (416 as i32), ((-1i128) as i32), (*(ctrl)).index, ((enable) as i32), (3235823343 as u32));
}

// source line 429
unsafe extern "C" fn dsi_ctrl_hw_cmn_get_vid_dce_params(mut mode: *mut dsi_mode_info, mut width: *mut u32, mut bytes_per_pkt: *mut u32, mut pkt_per_line: *mut u32, mut eol_byte_num: *mut u32) {
    if dsi_dsc_compression_enabled(mode) {
        (*(width)) = (((*((*(mode)).dsc)).pclk_per_line) as u32);
        (*(bytes_per_pkt)) = (((*((*(mode)).dsc)).bytes_per_pkt) as u32);
        (*(pkt_per_line)) = (((*((*(mode)).dsc)).pkt_per_line) as u32);
        (*(eol_byte_num)) = (((*((*(mode)).dsc)).eol_byte_num) as u32);
    } else {
        if dsi_vdc_compression_enabled(mode) {
            (*(width)) = (((*((*(mode)).vdc)).pclk_per_line) as u32);
            (*(bytes_per_pkt)) = (((*((*(mode)).vdc)).bytes_per_pkt) as u32);
            (*(pkt_per_line)) = (((*((*(mode)).vdc)).pkt_per_line) as u32);
            (*(eol_byte_num)) = (((*((*(mode)).vdc)).eol_byte_num) as u32);
        }
    }
}

// source line 453
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_cmn_set_video_timing(mut ctrl: *mut dsi_ctrl_hw, mut host_config: *mut dsi_host_config) {
    let mut reg: u32 = (0 as u32);
    let mut hs_start: u32 = (0 as u32);
    let mut hs_end: u32 = 0 as u32;
    let mut active_h_start: u32 = 0 as u32;
    let mut active_h_end: u32 = 0 as u32;
    let mut h_total: u32 = 0 as u32;
    let mut width: u32 = (0 as u32);
    let mut bytes_per_pkt: u32 = (0 as u32);
    let mut pkt_per_line: u32 = (0 as u32);
    let mut eol_byte_num: u32 = (0 as u32);
    let mut vs_start: u32 = (0 as u32);
    let mut vs_end: u32 = (0 as u32);
    let mut vpos_start: u32 = (0 as u32);
    let mut vpos_end: u32 = 0 as u32;
    let mut active_v_start: u32 = 0 as u32;
    let mut active_v_end: u32 = 0 as u32;
    let mut v_total: u32 = 0 as u32;
    let mut mode: *mut dsi_mode_info = (((&raw mut (*(host_config)).video_timing)) as *mut dsi_mode_info);
    if dsi_compression_enabled(mode) {
        dsi_ctrl_hw_cmn_get_vid_dce_params(mode, (((&raw mut (width))) as *mut u32), (((&raw mut (bytes_per_pkt))) as *mut u32), (((&raw mut (pkt_per_line))) as *mut u32), (((&raw mut (eol_byte_num))) as *mut u32));
        reg = ((bytes_per_pkt) << (((16 as i32)) as u32));
        { let __old = reg; let __nv = (__old | ((((2816 as i32)) as u32))); reg = __nv; __nv };
        { let __old = reg; let __nv = (__old | (((((pkt_per_line) >> (((1 as i32)) as u32))) << (((6 as i32)) as u32)))); reg = __nv; __nv };
        { let __old = reg; let __nv = (__old | (((eol_byte_num) << (((4 as i32)) as u32)))); reg = __nv; __nv };
        { let __old = reg; let __nv = (__old | ((((1 as i32)) as u32))); reg = __nv; __nv };
        {
            (0 as i32);
            writel_relaxed(reg, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((672 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
        if (*(ctrl)).widebus_support {
            reg = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((16 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
            { let __old = reg; let __nv = (__old | ((((33554432 as u64)) as u32))); reg = __nv; __nv };
            {
                (0 as i32);
                writel_relaxed(reg, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((16 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            }
        }
        (*(mode)).h_active = { let __a: u32 = (((((((*(mode)).h_active).wrapping_mul(((*(mode)).pclk_scale).numer))).wrapping_add(((*(mode)).pclk_scale).denom))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = ((*(mode)).pclk_scale).denom; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    } else {
        width = (*(mode)).h_active;
    }
    hs_end = (*(mode)).h_sync_width;
    active_h_start = (((*(mode)).h_sync_width).wrapping_add((*(mode)).h_back_porch));
    active_h_end = ((active_h_start).wrapping_add(width));
    h_total = (((((((((*(mode)).h_sync_width).wrapping_add((*(mode)).h_back_porch))).wrapping_add(width))).wrapping_add((*(mode)).h_front_porch))).wrapping_sub((((1 as i32)) as u32)));
    vpos_end = (*(mode)).v_sync_width;
    active_v_start = (((*(mode)).v_sync_width).wrapping_add((*(mode)).v_back_porch));
    active_v_end = ((active_v_start).wrapping_add((*(mode)).v_active));
    v_total = (((((((((*(mode)).v_sync_width).wrapping_add((*(mode)).v_back_porch))).wrapping_add((*(mode)).v_active))).wrapping_add((*(mode)).v_front_porch))).wrapping_sub((((1 as i32)) as u32)));
    reg = ((((((active_h_end) & ((((65535 as i32)) as u32)))) << (((16 as i32)) as u32))) | (((active_h_start) & ((((65535 as i32)) as u32)))));
    {
        (0 as i32);
        writel_relaxed(reg, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((36 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    reg = ((((((active_v_end) & ((((65535 as i32)) as u32)))) << (((16 as i32)) as u32))) | (((active_v_start) & ((((65535 as i32)) as u32)))));
    {
        (0 as i32);
        writel_relaxed(reg, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((40 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    reg = ((((((v_total) & ((((65535 as i32)) as u32)))) << (((16 as i32)) as u32))) | (((h_total) & ((((65535 as i32)) as u32)))));
    {
        (0 as i32);
        writel_relaxed(reg, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((44 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    reg = ((((((hs_end) & ((((65535 as i32)) as u32)))) << (((16 as i32)) as u32))) | (((hs_start) & ((((65535 as i32)) as u32)))));
    {
        (0 as i32);
        writel_relaxed(reg, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((48 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    reg = ((((((vs_end) & ((((65535 as i32)) as u32)))) << (((16 as i32)) as u32))) | (((vs_start) & ((((65535 as i32)) as u32)))));
    {
        (0 as i32);
        writel_relaxed(reg, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((52 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    reg = ((((((vpos_end) & ((((65535 as i32)) as u32)))) << (((16 as i32)) as u32))) | (((vpos_start) & ((((65535 as i32)) as u32)))));
    {
        (0 as i32);
        writel_relaxed(reg, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((56 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((261384 as i32)) as u32), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((188 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((65792 as i32)) as u32), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((164 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((1 as i32)) as u32), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((484 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: ctrl video parameters updated\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_ctrl_hw_cmn_set_video_timing\0".as_ptr()) as *const u8), (531 as i32), ((-1i128) as i32), v_total, h_total, (3235823343 as u32));
    if (*(host_config)).esync_enabled {
        {
            (0 as i32);
            writel_relaxed(((v_total).wrapping_add((((1 as i32)) as u32))), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((1236 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
        {
            (0 as i32);
            writel_relaxed((((1 as i32)) as u32), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((1232 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
    }
}

// source line 548
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_cmn_get_video_timing(mut ctrl: *mut dsi_ctrl_hw, mut r#type: *const u8) -> u32 {
    let mut dsi_val: u32 = (0 as u32);
    if ((strncmp(r#type, ((b"HPW\0".as_ptr()) as *const u8), (((3 as i32)) as u64))) == ((0 as i32))) {
        let mut tmp_hpw: u32 = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((48 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        dsi_val = ((((tmp_hpw) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u32)));
        return dsi_val;
    } else {
        if ((strncmp(r#type, ((b"HFP\0".as_ptr()) as *const u8), (((3 as i32)) as u64))) == ((0 as i32))) {
            let mut tmp_hfp: u32 = 0 as u32;
            let mut h_total: u32 = 0 as u32;
            let mut active_h_end: u32 = 0 as u32;
            tmp_hfp = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((44 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
            h_total = ((tmp_hfp) & ((((65535 as i32)) as u32)));
            tmp_hfp = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((36 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
            active_h_end = ((((tmp_hfp) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u32)));
            tmp_hfp = ((((h_total).wrapping_sub(active_h_end))).wrapping_add((((1 as i32)) as u32)));
            return tmp_hfp;
        } else {
            if ((strncmp(r#type, ((b"HBP\0".as_ptr()) as *const u8), (((3 as i32)) as u64))) == ((0 as i32))) {
                let mut tmp_hbp: u32 = 0 as u32;
                let mut hs_end: u32 = 0 as u32;
                let mut active_h_start: u32 = 0 as u32;
                tmp_hbp = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((48 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
                hs_end = ((((tmp_hbp) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u32)));
                tmp_hbp = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((36 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
                active_h_start = ((tmp_hbp) & ((((65535 as i32)) as u32)));
                tmp_hbp = ((active_h_start).wrapping_sub(hs_end));
                return tmp_hbp;
            } else {
                if ((strncmp(r#type, ((b"VPW\0".as_ptr()) as *const u8), (((3 as i32)) as u64))) == ((0 as i32))) {
                    let mut tmp_vpw: u32 = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((56 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
                    dsi_val = ((((tmp_vpw) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u32)));
                    return dsi_val;
                } else {
                    if ((strncmp(r#type, ((b"VFP\0".as_ptr()) as *const u8), (((3 as i32)) as u64))) == ((0 as i32))) {
                        let mut tmp_vfp: u32 = 0 as u32;
                        let mut v_total: u32 = 0 as u32;
                        let mut active_v_end: u32 = 0 as u32;
                        tmp_vfp = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((44 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
                        v_total = ((((tmp_vfp) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u32)));
                        tmp_vfp = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset((((40 as i32))) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
                        active_v_end = ((((tmp_vfp) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u32)));
                        tmp_vfp = ((((v_total).wrapping_sub(active_v_end))).wrapping_add((((1 as i32)) as u32)));
                        return tmp_vfp;
                    } else {
                        if ((strncmp(r#type, ((b"VBP\0".as_ptr()) as *const u8), (((3 as i32)) as u64))) == ((0 as i32))) {
                            let mut tmp_vbp: u32 = 0 as u32;
                            let mut vpos_end: u32 = 0 as u32;
                            let mut active_v_start: u32 = 0 as u32;
                            tmp_vbp = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((56 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
                            vpos_end = ((((tmp_vbp) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u32)));
                            tmp_vbp = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((40 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
                            active_v_start = ((tmp_vbp) & ((((65535 as i32)) as u32)));
                            tmp_vbp = ((active_v_start).wrapping_sub(vpos_end));
                            return tmp_vbp;
                        }
                    }
                }
            }
        }
    }
    dsi_val = (0 as u32);
    return dsi_val;
}

// source line 630
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_cmn_setup_cmd_stream(mut ctrl: *mut dsi_ctrl_hw, mut mode: *mut dsi_mode_info, mut cfg: *mut dsi_host_common_cfg, mut vc_id: u32, mut roi: *mut dsi_rect) {
    let mut width_final: u32 = (0 as u32);
    let mut stride_final: u32 = (0 as u32);
    let mut height_final: u32 = (0 as u32);
    let mut stream_total: u32 = (0 as u32);
    let mut stream_ctrl: u32 = (0 as u32);
    let mut reg_ctrl: u32 = (0 as u32);
    let mut reg_ctrl2: u32 = (0 as u32);
    let mut data: u32 = (0 as u32);
    let mut reg: u32 = (0 as u32);
    let mut offset: u32 = (0 as u32);
    let mut pic_width: i32 = (0 as i32);
    let mut this_frame_slices: i32 = (0 as i32);
    let mut intf_ip_w: i32 = (0 as i32);
    let mut pkt_per_line: u32 = (0 as u32);
    let mut eol_byte_num: u32 = (0 as u32);
    let mut bytes_in_slice: u32 = (0 as u32);
    let mut bpp: u32 = 0 as u32;
    if ((!(roi).is_null()) && ((((!(((*(roi)).w) != 0))) || ((!(((*(roi)).h) != 0)))))) {
        return;
    }
    bpp = ((dsi_pixel_format_to_bpp((*(cfg)).dst_format)) as u32);
    if dsi_dsc_compression_enabled(mode) {
        let mut dsc: msm_display_dsc_info = core::mem::zeroed::<msm_display_dsc_info>();
        pic_width = (((if !(roi).is_null() { (((*(roi)).w) as u32) } else { (*(mode)).h_active })) as i32);
        memcpy((((((&raw mut (dsc))) as *mut msm_display_dsc_info)) as *mut core::ffi::c_void), (((*(mode)).dsc) as *const core::ffi::c_void), (212u64));
        this_frame_slices = { let __a: i32 = pic_width; let __b: i32 = ((((dsc).config).slice_width) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
        intf_ip_w = ((this_frame_slices).wrapping_mul(((((dsc).config).slice_width) as i32)));
        sde_dsc_populate_dsc_private_params((((&raw mut (dsc))) as *mut msm_display_dsc_info), intf_ip_w, (*(ctrl)).widebus_support);
        width_final = (((((dsc).bytes_per_pkt).wrapping_mul((dsc).pkt_per_line))) as u32);
        stride_final = (((dsc).bytes_per_pkt) as u32);
        pkt_per_line = (((dsc).pkt_per_line) as u32);
        eol_byte_num = (((dsc).eol_byte_num) as u32);
        bytes_in_slice = (((dsc).bytes_in_slice) as u32);
    } else {
        if dsi_vdc_compression_enabled(mode) {
            let mut vdc: msm_display_vdc_info = core::mem::zeroed::<msm_display_vdc_info>();
            pic_width = (((if !(roi).is_null() { (((*(roi)).w) as u32) } else { (*(mode)).h_active })) as i32);
            memcpy((((((&raw mut (vdc))) as *mut msm_display_vdc_info)) as *mut core::ffi::c_void), (((*(mode)).vdc) as *const core::ffi::c_void), (664u64));
            this_frame_slices = { let __a: i32 = pic_width; let __b: i32 = (vdc).slice_width; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
            intf_ip_w = ((this_frame_slices).wrapping_mul((vdc).slice_width));
            sde_vdc_intf_prog_params((((&raw mut (vdc))) as *mut msm_display_vdc_info), intf_ip_w);
            width_final = (((((vdc).bytes_per_pkt).wrapping_mul((vdc).pkt_per_line))) as u32);
            stride_final = (((vdc).bytes_per_pkt) as u32);
            pkt_per_line = (((vdc).pkt_per_line) as u32);
            eol_byte_num = (((vdc).eol_byte_num) as u32);
            bytes_in_slice = (((vdc).bytes_in_slice) as u32);
        } else {
            if !(roi).is_null() {
                width_final = (((*(roi)).w) as u32);
                stride_final = { let __a: u32 = (((((((((*(roi)).w) as u32)).wrapping_mul(bpp))).wrapping_add((((8 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                height_final = (((*(roi)).h) as u32);
            } else {
                width_final = (*(mode)).h_active;
                stride_final = { let __a: u32 = (((((((*(mode)).h_active).wrapping_mul(bpp))).wrapping_add((((8 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                height_final = (*(mode)).v_active;
            }
        }
    }
    if dsi_compression_enabled(mode) {
        pic_width = (((if !(roi).is_null() { (((*(roi)).w) as u32) } else { (*(mode)).h_active })) as i32);
        height_final = (if !(roi).is_null() { (((*(roi)).h) as u32) } else { (*(mode)).v_active });
        if (*(ctrl)).widebus_support {
            width_final = { let __a: u32 = ((((width_final).wrapping_add((((6 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((6 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            reg = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((440 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
            { let __old = reg; let __nv = (__old | ((((1048576 as u64)) as u32))); reg = __nv; __nv };
            {
                (0 as i32);
                writel_relaxed(reg, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((440 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            }
        } else {
            width_final = { let __a: u32 = ((((width_final).wrapping_add((((3 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((3 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        }
        reg_ctrl = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((680 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        reg_ctrl2 = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((684 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        if ((vc_id) != ((0 as u32))) {
            offset = (((16 as i32)) as u32);
        }
        reg = (((14592 as i32)) as u32);
        { let __old = reg; let __nv = (__old | (((((pkt_per_line) >> (((1 as i32)) as u32))) << (((6 as i32)) as u32)))); reg = __nv; __nv };
        { let __old = reg; let __nv = (__old | (((eol_byte_num) << (((4 as i32)) as u32)))); reg = __nv; __nv };
        { let __old = reg; let __nv = (__old | ((((1 as i32)) as u32))); reg = __nv; __nv };
        { let __old = reg_ctrl; let __nv = (__old & ((((!((((65535 as i32)) << ((offset) as u32))))) as u32))); reg_ctrl = __nv; __nv };
        { let __old = reg_ctrl; let __nv = (__old | (((reg) << ((offset) as u32)))); reg_ctrl = __nv; __nv };
        { let __old = reg_ctrl2; let __nv = (__old & ((((!((((65535 as i32)) << ((offset) as u32))))) as u32))); reg_ctrl2 = __nv; __nv };
        { let __old = reg_ctrl2; let __nv = (__old | (((bytes_in_slice) << ((offset) as u32)))); reg_ctrl2 = __nv; __nv };
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: reg_ctrl 0x%x reg_ctrl2 0x%x\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), reg_ctrl, reg_ctrl2);
    }
    {
        (0 as i32);
        writel_relaxed((((302140 as i32)) as u32), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((188 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    stream_ctrl = ((((stride_final).wrapping_add((((1 as i32)) as u32)))) << (((16 as i32)) as u32));
    { let __old = stream_ctrl; let __nv = (__old | (((((vc_id) & ((((3 as i32)) as u32)))) << (((8 as i32)) as u32)))); stream_ctrl = __nv; __nv };
    { let __old = stream_ctrl; let __nv = (__old | ((((57 as i32)) as u32))); stream_ctrl = __nv; __nv };
    {
        (0 as i32);
        writel_relaxed(reg_ctrl, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((680 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed(reg_ctrl2, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((684 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed(stream_ctrl, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((88 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed(stream_ctrl, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((96 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    stream_total = ((((height_final) << (((16 as i32)) as u32))) | (width_final));
    {
        (0 as i32);
        writel_relaxed(stream_total, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((92 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed(stream_total, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((100 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    if (*(ctrl)).null_insertion_enabled {
        data = ((vc_id) << (((1 as i32)) as u32));
        { let __old = data; let __nv = (__old | ((0 as u32))); data = __nv; __nv };
        { let __old = data; let __nv = (__old | ((((1 as i32)) as u32))); data = __nv; __nv };
        {
            (0 as i32);
            writel_relaxed(data, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((692 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: stream_ctrl 0x%x stream_total 0x%x\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), stream_ctrl, stream_total);
}

// source line 767
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_cmn_setup_avr(mut ctrl: *mut dsi_ctrl_hw, mut enable: bool) {
    let mut reg: u32 = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((16 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    if enable {
        { let __old = reg; let __nv = (__old | ((((536870912 as u64)) as u32))); reg = __nv; __nv };
    } else {
        { let __old = reg; let __nv = (__old & ((((!((536870912 as u64)))) as u32))); reg = __nv; __nv };
    }
    {
        (0 as i32);
        writel_relaxed(reg, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((16 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: AVR %s\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if (((enable) as i32)) != 0 { ((b"enabled\0".as_ptr()) as *mut u8) } else { ((b"disabled\0".as_ptr()) as *mut u8) }));
}

// source line 789
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_cmn_video_engine_setup(mut ctrl: *mut dsi_ctrl_hw, mut common_cfg: *mut dsi_host_common_cfg, mut cfg: *mut dsi_video_engine_cfg) {
    let mut reg: u32 = (0 as u32);
    { let __old = reg; let __nv = (__old | ((((if ((((*(cfg)).last_line_interleave_en) as i32)) != 0 { (2147483648 as u64) } else { (0 as u64) })) as u32))); reg = __nv; __nv };
    { let __old = reg; let __nv = (__old | ((((if ((((*(cfg)).pulse_mode_hsa_he) as i32)) != 0 { (268435456 as u64) } else { (0 as u64) })) as u32))); reg = __nv; __nv };
    { let __old = reg; let __nv = (__old | ((((if ((((*(cfg)).hfp_lp11_en) as i32)) != 0 { (16777216 as u64) } else { (0 as u64) })) as u32))); reg = __nv; __nv };
    { let __old = reg; let __nv = (__old | ((((if ((((*(cfg)).hbp_lp11_en) as i32)) != 0 { (1048576 as u64) } else { (0 as u64) })) as u32))); reg = __nv; __nv };
    { let __old = reg; let __nv = (__old | ((((if ((((*(cfg)).hsa_lp11_en) as i32)) != 0 { (65536 as u64) } else { (0 as u64) })) as u32))); reg = __nv; __nv };
    { let __old = reg; let __nv = (__old | ((((if ((((*(cfg)).eof_bllp_lp11_en) as i32)) != 0 { (32768 as u64) } else { (0 as u64) })) as u32))); reg = __nv; __nv };
    { let __old = reg; let __nv = (__old | ((((if ((((*(cfg)).bllp_lp11_en) as i32)) != 0 { (4096 as u64) } else { (0 as u64) })) as u32))); reg = __nv; __nv };
    { let __old = reg; let __nv = (__old | ((((((*(cfg)).traffic_mode) & ((((3 as i32)) as u32)))) << (((8 as i32)) as u32)))); reg = __nv; __nv };
    { let __old = reg; let __nv = (__old | ((((*(cfg)).vc_id) & ((((3 as i32)) as u32))))); reg = __nv; __nv };
    { let __old = reg; let __nv = (__old | ((((((((((*((((&raw const (video_mode_format_map))) as *const u8)).wrapping_offset(((*(common_cfg)).dst_format) as isize))) as i32)) & ((7 as i32)))) << (((4 as i32)) as u32))) as u32))); reg = __nv; __nv };
    {
        (0 as i32);
        writel_relaxed(reg, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((16 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    reg = (((((*(common_cfg)).swap_mode) & ((((7 as i32)) as u32)))) << (((12 as i32)) as u32));
    { let __old = reg; let __nv = (__old | ((((if ((((*(common_cfg)).bit_swap_red) as i32)) != 0 { (1 as u64) } else { (0 as u64) })) as u32))); reg = __nv; __nv };
    { let __old = reg; let __nv = (__old | ((((if ((((*(common_cfg)).bit_swap_green) as i32)) != 0 { (16 as u64) } else { (0 as u64) })) as u32))); reg = __nv; __nv };
    { let __old = reg; let __nv = (__old | ((((if ((((*(common_cfg)).bit_swap_blue) as i32)) != 0 { (256 as u64) } else { (0 as u64) })) as u32))); reg = __nv; __nv };
    {
        (0 as i32);
        writel_relaxed(reg, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((32 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((488 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: Video engine setup done\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
}

// source line 827
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_cmn_cmd_engine_setup(mut ctrl: *mut dsi_ctrl_hw, mut common_cfg: *mut dsi_host_common_cfg, mut cfg: *mut dsi_cmd_engine_cfg) {
    let mut reg: u32 = (0 as u32);
    reg = (((((*(cfg)).max_cmd_packets_interleave) & ((((15 as i32)) as u32)))) << (((20 as i32)) as u32));
    { let __old = reg; let __nv = (__old | ((((if ((((*(common_cfg)).bit_swap_red) as i32)) != 0 { (16 as u64) } else { (0 as u64) })) as u32))); reg = __nv; __nv };
    { let __old = reg; let __nv = (__old | ((((if ((((*(common_cfg)).bit_swap_green) as i32)) != 0 { (256 as u64) } else { (0 as u64) })) as u32))); reg = __nv; __nv };
    { let __old = reg; let __nv = (__old | ((((if ((((*(common_cfg)).bit_swap_blue) as i32)) != 0 { (4096 as u64) } else { (0 as u64) })) as u32))); reg = __nv; __nv };
    { let __old = reg; let __nv = (__old | ((((*((((&raw const (cmd_mode_format_map))) as *const u8)).wrapping_offset(((*(common_cfg)).dst_format) as isize))) as u32))); reg = __nv; __nv };
    {
        (0 as i32);
        writel_relaxed(reg, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((64 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    if (!((*(cfg)).mdp_idle_ctrl_en)) {
        reg = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((440 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        { let __old = reg; let __nv = (__old | ((((65536 as u64)) as u32))); reg = __nv; __nv };
        {
            (0 as i32);
            writel_relaxed(reg, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((440 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
    }
    reg = (((*(cfg)).wr_mem_start) & ((((255 as i32)) as u32)));
    { let __old = reg; let __nv = (__old | ((((((*(cfg)).wr_mem_continue) & ((((255 as i32)) as u32)))) << (((8 as i32)) as u32)))); reg = __nv; __nv };
    { let __old = reg; let __nv = (__old | ((((if ((((*(cfg)).insert_dcs_command) as i32)) != 0 { (65536 as u64) } else { (0 as u64) })) as u32))); reg = __nv; __nv };
    {
        (0 as i32);
        writel_relaxed(reg, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((68 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    if (*(cfg)).mdp_idle_ctrl_en {
        reg = (((*(cfg)).mdp_idle_ctrl_len) & ((((1023 as i32)) as u32)));
        { let __old = reg; let __nv = (__old | ((((4096 as u64)) as u32))); reg = __nv; __nv };
        {
            (0 as i32);
            writel_relaxed(reg, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((404 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: Cmd engine setup done\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
}

// source line 865
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_cmn_video_engine_en(mut ctrl: *mut dsi_ctrl_hw, mut on: bool) {
    let mut reg: u32 = (0 as u32);
    reg = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    if on {
        { let __old = reg; let __nv = (__old | ((((2 as u64)) as u32))); reg = __nv; __nv };
    } else {
        { let __old = reg; let __nv = (__old & ((((!((2 as u64)))) as u32))); reg = __nv; __nv };
    }
    {
        (0 as i32);
        writel_relaxed(reg, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: Video engine = %d\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((on) as i32));
}

// source line 886
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_cmn_ctrl_en(mut ctrl: *mut dsi_ctrl_hw, mut on: bool) {
    let mut reg: u32 = (0 as u32);
    let mut clk_ctrl: u32 = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((284 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    {
        (0 as i32);
        writel_relaxed(((((((clk_ctrl) as u64)) | ((2100031 as u64)))) as u32), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((284 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    reg = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    if on {
        { let __old = reg; let __nv = (__old | ((((1 as u64)) as u32))); reg = __nv; __nv };
    } else {
        { let __old = reg; let __nv = (__old & ((((!((1 as u64)))) as u32))); reg = __nv; __nv };
    }
    {
        (0 as i32);
        writel_relaxed(reg, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    {
        (0 as i32);
        writel_relaxed(clk_ctrl, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((284 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: Controller engine = %d\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((on) as i32));
}

// source line 916
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_cmn_cmd_engine_en(mut ctrl: *mut dsi_ctrl_hw, mut on: bool) {
    let mut reg: u32 = (0 as u32);
    reg = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    if on {
        { let __old = reg; let __nv = (__old | ((((4 as u64)) as u32))); reg = __nv; __nv };
    } else {
        { let __old = reg; let __nv = (__old & ((((!((4 as u64)))) as u32))); reg = __nv; __nv };
    }
    {
        (0 as i32);
        writel_relaxed(reg, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: command engine = %d\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((on) as i32));
}

// source line 944
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_cmn_kickoff_command(mut ctrl_hw: *mut dsi_ctrl_hw, mut cmd: *mut dsi_ctrl_cmd_dma_info, mut flags: u32) {
    let mut reg: u32 = (0 as u32);
    let mut ctrl: *mut dsi_ctrl = { {
}
(((((((ctrl_hw) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_ctrl) };
    reg = readl_relaxed(((((((*(ctrl_hw)).base) as *mut u8).wrapping_offset(((60 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    if (*(cmd)).en_broadcast {
        { let __old = reg; let __nv = (__old | ((((2147483648 as u64)) as u32))); reg = __nv; __nv };
    } else {
        { let __old = reg; let __nv = (__old & ((((!((2147483648 as u64)))) as u32))); reg = __nv; __nv };
    }
    if (*(cmd)).is_master {
        { let __old = reg; let __nv = (__old | ((((1073741824 as u64)) as u32))); reg = __nv; __nv };
    } else {
        { let __old = reg; let __nv = (__old & ((((!((1073741824 as u64)))) as u32))); reg = __nv; __nv };
    }
    if (*(cmd)).use_lpm {
        { let __old = reg; let __nv = (__old | ((((67108864 as u64)) as u32))); reg = __nv; __nv };
    } else {
        { let __old = reg; let __nv = (__old & ((((!((67108864 as u64)))) as u32))); reg = __nv; __nv };
    }
    { let __old = reg; let __nv = (__old | ((((268435456 as u64)) as u32))); reg = __nv; __nv };
    { let __old = reg; let __nv = (__old & ((((!((16777216 as u64)))) as u32))); reg = __nv; __nv };
    { let __old = reg; let __nv = (__old & ((((!((536870912 as u64)))) as u32))); reg = __nv; __nv };
    {
        (0 as i32);
        writel_relaxed(reg, ((((((*(ctrl_hw)).base) as *mut u8).wrapping_offset(((60 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    reg = readl_relaxed(((((((*(ctrl_hw)).base) as *mut u8).wrapping_offset(((912 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    if (((((flags) as u64)) & ((4096 as u64)))) != 0 {
        { let __old = reg; let __nv = (__old | ((((2 as u64)) as u32))); reg = __nv; __nv };
    } else {
        { let __old = reg; let __nv = (__old & ((((!((2 as u64)))) as u32))); reg = __nv; __nv };
    }
    {
        (0 as i32);
        writel_relaxed(reg, ((((((*(ctrl_hw)).base) as *mut u8).wrapping_offset(((912 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    reg = readl_relaxed(((((((*(ctrl_hw)).base) as *mut u8).wrapping_offset(((80 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    { let __old = reg; let __nv = (__old | ((((1048576 as u64)) as u32))); reg = __nv; __nv };
    { let __old = reg; let __nv = (__old | ((((65536 as u64)) as u32))); reg = __nv; __nv };
    {
        (0 as i32);
        writel_relaxed(reg, ((((((*(ctrl_hw)).base) as *mut u8).wrapping_offset(((80 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((*(cmd)).offset, ((((((*(ctrl_hw)).base) as *mut u8).wrapping_offset(((72 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((*(cmd)).length) & ((((16777215 as i32)) as u32))), ((((((*(ctrl_hw)).base) as *mut u8).wrapping_offset(((76 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    if (((*(ctrl)).version) >= ((((7 as i32)) as u32))) {
        reg = readl_relaxed(((((((*(ctrl_hw)).base) as *mut u8).wrapping_offset(((460 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        { let __old = reg; let __nv = (__old | ((((7 as i32)) as u32))); reg = __nv; __nv };
        {
            (0 as i32);
            writel_relaxed(reg, ((((((*(ctrl_hw)).base) as *mut u8).wrapping_offset(((460 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    if (!((((flags) & ((((1 as i32)) as u32)))) != 0)) {
        (0 as i32);
        writel_relaxed((((1 as i32)) as u32), ((((((*(ctrl_hw)).base) as *mut u8).wrapping_offset(((144 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_ctrl_hw_cmn_kickoff_command\0".as_ptr()) as *const u8), (1000 as i32), ((-1i128) as i32), (*(ctrl_hw)).index, (*(cmd)).length, flags, (3235823343 as u32));
}

// source line 1016
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_cmn_kickoff_fifo_command(mut ctrl: *mut dsi_ctrl_hw, mut cmd: *mut dsi_ctrl_cmd_dma_fifo_info, mut flags: u32) {
    let mut reg: u32 = (0 as u32);
    let mut i: u32 = (0 as u32);
    let mut ptr: *mut u32 = (*(cmd)).command;
    reg = (((196614 as u64)) as u32);
    {
        (0 as i32);
        writel_relaxed(reg, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((348 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = __old.wrapping_add((((4 as i32)) as u32)); i = __nv; __nv }; }
            if !(((i) < ((*(cmd)).size))) { break '__kf_loop_1; }
            {
                (0 as i32);
                writel_relaxed((*(ptr)), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((380 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            }
            { let __old = ptr; let __nv = (__old).wrapping_offset(1); ptr = __nv; __old };
        }
    }
    if ((({ let __a: u32 = (*(cmd)).size; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) & ((((1 as i32)) as u32)))) != 0 {
        (0 as i32);
        writel_relaxed((0 as u32), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((380 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    reg = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((60 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    if (*(cmd)).en_broadcast {
        { let __old = reg; let __nv = (__old | ((((2147483648 as u64)) as u32))); reg = __nv; __nv };
    } else {
        { let __old = reg; let __nv = (__old & ((((!((2147483648 as u64)))) as u32))); reg = __nv; __nv };
    }
    if (*(cmd)).is_master {
        { let __old = reg; let __nv = (__old | ((((1073741824 as u64)) as u32))); reg = __nv; __nv };
    } else {
        { let __old = reg; let __nv = (__old & ((((!((1073741824 as u64)))) as u32))); reg = __nv; __nv };
    }
    if (*(cmd)).use_lpm {
        { let __old = reg; let __nv = (__old | ((((67108864 as u64)) as u32))); reg = __nv; __nv };
    } else {
        { let __old = reg; let __nv = (__old & ((((!((67108864 as u64)))) as u32))); reg = __nv; __nv };
    }
    { let __old = reg; let __nv = (__old | ((((268435456 as u64)) as u32))); reg = __nv; __nv };
    {
        (0 as i32);
        writel_relaxed(reg, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((60 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    reg = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((912 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    if (((((flags) as u64)) & ((4096 as u64)))) != 0 {
        { let __old = reg; let __nv = (__old | ((((2 as u64)) as u32))); reg = __nv; __nv };
    } else {
        { let __old = reg; let __nv = (__old & ((((!((2 as u64)))) as u32))); reg = __nv; __nv };
    }
    {
        (0 as i32);
        writel_relaxed(reg, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((912 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((*(cmd)).size) & ((4294967295 as u32))), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((76 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    if (!((((flags) & ((((1 as i32)) as u32)))) != 0)) {
        (0 as i32);
        writel_relaxed((((1 as i32)) as u32), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((144 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: size=%d, trigger = %d\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(cmd)).size, (if (((flags) & ((((1 as i32)) as u32)))) != 0 { (0 as i32) } else { (1 as i32) }));
}

// source line 1080
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_cmn_reset_cmd_fifo(mut ctrl: *mut dsi_ctrl_hw) {
    {
        (0 as i32);
        writel_relaxed((0 as u32), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((348 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((1 as i32)) as u32), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((492 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    udelay((((1 as i32)) as u64));
    {
        (0 as i32);
        writel_relaxed((0 as u32), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((492 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
}

// source line 1098
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_cmn_trigger_command_dma(mut ctrl: *mut dsi_ctrl_hw) {
    {
        (0 as i32);
        writel_relaxed((((1 as i32)) as u32), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((144 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
}

// source line 1111
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_cmn_clear_rdbk_reg(mut ctrl: *mut dsi_ctrl_hw) {
    {
        (0 as i32);
        writel_relaxed((((1 as i32)) as u32), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((468 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((468 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 1127
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_cmn_get_cmd_read_data(mut ctrl: *mut dsi_ctrl_hw, mut rd_buf: *mut u8, mut read_offset: u32, mut rx_byte: u32, mut pkt_size: u32, mut hw_read_cnt: *mut u32) -> u32 {
    let mut lp: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut temp: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut data: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = (0 as i32);
    let mut cnt: i32 = 0 as i32;
    let mut off: i32 = 0 as i32;
    let mut read_cnt: u32 = 0 as u32;
    let mut repeated_bytes: u32 = (0 as u32);
    let mut reg: [u8; 16] = { let mut __init: [u8; 16] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut ack_err: bool = ((0 as i32)) != 0;
    lp = ((rd_buf) as *mut u32);
    temp = (((((&raw mut (reg))) as *mut u8)) as *mut u32);
    cnt = ((((((rx_byte).wrapping_add((((3 as i32)) as u32)))) >> (((2 as i32)) as u32))) as i32);
    if ((cnt) > ((4 as i32))) {
        cnt = (4 as i32);
    }
    read_cnt = ((readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((468 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) >> (((16 as i32)) as u32));
    ack_err = ((if ((rx_byte) == ((((4 as i32)) as u32))) { ((((read_cnt) == ((((8 as i32)) as u32)))) as i32) } else { ((((((read_cnt).wrapping_sub((((4 as i32)) as u32)))) == (((pkt_size).wrapping_add((((6 as i32)) as u32)))))) as i32) })) != 0;
    if ack_err {
        { let __old = read_cnt; let __nv = __old.wrapping_sub((((4 as i32)) as u32)); read_cnt = __nv; __nv };
    }
    if (!((read_cnt) != 0)) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: Panel detected error, no data read\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        return (0 as u32);
    }
    if ((((rx_byte) == ((((4 as i32)) as u32)))) && (((read_cnt) > ((((4 as i32)) as u32))))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x016\0".as_ptr()) as *const u8), ((b"[msm-dsi-info]: DSI_%d: Expected %u bytes for short read but received %u bytes\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), rx_byte, read_cnt);
        read_cnt = rx_byte;
    } else {
        if ((((rx_byte) == ((((16 as i32)) as u32)))) && (((read_cnt) > (((pkt_size).wrapping_add((((6 as i32)) as u32))))))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x016\0".as_ptr()) as *const u8), ((b"[msm-dsi-info]: DSI_%d: Expected %u bytes for long read but received %u bytes\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((pkt_size).wrapping_add((((6 as i32)) as u32))), read_cnt);
            read_cnt = ((pkt_size).wrapping_add((((6 as i32)) as u32)));
        }
    }
    if ((read_cnt) > ((((16 as i32)) as u32))) {
        let mut bytes_shifted: i32 = 0 as i32;
        let mut data_lost: i32 = (0 as i32);
        let mut rem_header: i32 = (0 as i32);
        bytes_shifted = ((((read_cnt).wrapping_sub(rx_byte))) as i32);
        if ((bytes_shifted) >= ((4 as i32))) {
            data_lost = ((bytes_shifted).wrapping_sub((4 as i32)));
        } else {
            rem_header = (((4 as i32)).wrapping_sub(bytes_shifted));
        }
        repeated_bytes = ((((((read_offset).wrapping_sub((((4 as i32)) as u32)))).wrapping_sub(((data_lost) as u32)))).wrapping_add(((rem_header) as u32)));
    }
    off = (108 as i32);
    { let __old = off; let __nv = __old.wrapping_add(((((cnt).wrapping_sub((1 as i32)))).wrapping_mul((4 as i32)))); off = __nv; __nv };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (cnt))) { break '__kf_loop_1; }
            data = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset((off) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
            if (!((repeated_bytes) != 0)) {
                (*({ let __old = lp; let __nv = (__old).wrapping_offset(1); lp = __nv; __old })) = __fswab32(data);
            } else {
                (*({ let __old = temp; let __nv = (__old).wrapping_offset(1); temp = __nv; __old })) = __fswab32(data);
            }
            { let __old = off; let __nv = __old.wrapping_sub((4 as i32)); off = __nv; __nv };
        }
    }
    if (repeated_bytes) != 0 {
        {
            i = ((repeated_bytes) as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((16 as i32)))) { break '__kf_loop_2; }
                (*(rd_buf).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((((&raw mut (reg))) as *mut u8)).wrapping_offset((i) as isize));
            }
        }
    }
    (*(hw_read_cnt)) = read_cnt;
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: Read %d bytes\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), rx_byte);
    return rx_byte;
}

// source line 1217
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_cmn_poll_dma_status(mut ctrl: *mut dsi_ctrl_hw) -> u32 {
    let mut rc: i32 = (0 as i32);
    let mut status: u32 = 0 as u32;
    let mut delay_us: u32 = (((10 as i32)) as u32);
    let mut timeout_us: u32 = (((5000 as i32)) as u32);
    rc = { let mut __timeout_us: u64 = ((timeout_us) as u64);
let mut __left_ns: i64 = ((((__timeout_us).wrapping_mul((((1000 as i64)) as u64)))) as i64);
let mut __delay_us: u64 = ((delay_us) as u64);
let mut __delay_ns: u64 = ((__delay_us).wrapping_mul((((1000 as i64)) as u64)));
let mut ___ret: i32 = 0 as i32;
{
    '__kf_loop_101: loop {
        let mut __expired: bool = (((__timeout_us) != 0) && (((__left_ns) < ((0 as i64)))));
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
        status = readl(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((272 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        if ((((status) & ((((1 as i32)) as u32)))) > ((0 as u32))) {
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
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: CMD_MODE_DMA_DONE failed\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        status = (0 as u32);
    }
    return status;
}

// source line 1244
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_cmn_get_interrupt_status(mut ctrl: *mut dsi_ctrl_hw) -> u32 {
    let mut reg: u32 = (0 as u32);
    let mut ints: u32 = (0 as u32);
    reg = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((272 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    if (((((reg) as u64)) & ((1 as u64)))) != 0 {
        { let __old = ints; let __nv = (__old | ((((1 as i32)) as u32))); ints = __nv; __nv };
    }
    if (((((reg) as u64)) & ((256 as u64)))) != 0 {
        { let __old = ints; let __nv = (__old | ((((64 as i32)) as u32))); ints = __nv; __nv };
    }
    if (((((reg) as u64)) & ((1024 as u64)))) != 0 {
        { let __old = ints; let __nv = (__old | ((((2 as i32)) as u32))); ints = __nv; __nv };
    }
    if (((((reg) as u64)) & ((4096 as u64)))) != 0 {
        { let __old = ints; let __nv = (__old | ((((4 as i32)) as u32))); ints = __nv; __nv };
    }
    if (((((reg) as u64)) & ((16384 as u64)))) != 0 {
        { let __old = ints; let __nv = (__old | ((((8 as i32)) as u32))); ints = __nv; __nv };
    }
    if (((((reg) as u64)) & ((65536 as u64)))) != 0 {
        { let __old = ints; let __nv = (__old | ((((16 as i32)) as u32))); ints = __nv; __nv };
    }
    if (((((reg) as u64)) & ((1048576 as u64)))) != 0 {
        { let __old = ints; let __nv = (__old | ((((32 as i32)) as u32))); ints = __nv; __nv };
    }
    if (((((reg) as u64)) & ((268435456 as u64)))) != 0 {
        { let __old = ints; let __nv = (__old | ((((128 as i32)) as u32))); ints = __nv; __nv };
    }
    if (((((reg) as u64)) & ((1073741824 as u64)))) != 0 {
        { let __old = ints; let __nv = (__old | ((((256 as i32)) as u32))); ints = __nv; __nv };
    }
    if (((((reg) as u64)) & ((16777216 as u64)))) != 0 {
        { let __old = ints; let __nv = (__old | ((((1024 as i32)) as u32))); ints = __nv; __nv };
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: Interrupt status = 0x%x, INT_CTRL=0x%x\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), ints, reg);
    return ints;
}

// source line 1282
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_cmn_clear_interrupt_status(mut ctrl: *mut dsi_ctrl_hw, mut ints: u32) {
    let mut reg: u32 = (0 as u32);
    reg = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((272 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    if (((ints) & ((((1 as i32)) as u32)))) != 0 {
        { let __old = reg; let __nv = (__old | ((((1 as u64)) as u32))); reg = __nv; __nv };
    }
    if (((ints) & ((((64 as i32)) as u32)))) != 0 {
        { let __old = reg; let __nv = (__old | ((((256 as u64)) as u32))); reg = __nv; __nv };
    }
    if (((ints) & ((((2 as i32)) as u32)))) != 0 {
        { let __old = reg; let __nv = (__old | ((((1024 as u64)) as u32))); reg = __nv; __nv };
    }
    if (((ints) & ((((4 as i32)) as u32)))) != 0 {
        { let __old = reg; let __nv = (__old | ((((4096 as u64)) as u32))); reg = __nv; __nv };
    }
    if (((ints) & ((((8 as i32)) as u32)))) != 0 {
        { let __old = reg; let __nv = (__old | ((((16384 as u64)) as u32))); reg = __nv; __nv };
    }
    if (((ints) & ((((16 as i32)) as u32)))) != 0 {
        { let __old = reg; let __nv = (__old | ((((65536 as u64)) as u32))); reg = __nv; __nv };
    }
    if (((ints) & ((((32 as i32)) as u32)))) != 0 {
        { let __old = reg; let __nv = (__old | ((((1048576 as u64)) as u32))); reg = __nv; __nv };
    }
    if (((ints) & ((((128 as i32)) as u32)))) != 0 {
        { let __old = reg; let __nv = (__old | ((((268435456 as u64)) as u32))); reg = __nv; __nv };
    }
    if (((ints) & ((((256 as i32)) as u32)))) != 0 {
        { let __old = reg; let __nv = (__old | ((((1073741824 as u64)) as u32))); reg = __nv; __nv };
    }
    { let __old = reg; let __nv = (__old & ((((!((285212672 as u64)))) as u32))); reg = __nv; __nv };
    {
        (0 as i32);
        writel_relaxed(reg, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((272 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: Clear interrupts, ints = 0x%x, INT_CTRL=0x%x\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), ints, reg);
}

// source line 1330
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_cmn_enable_status_interrupts(mut ctrl: *mut dsi_ctrl_hw, mut ints: u32) {
    let mut reg: u32 = (0 as u32);
    { let __old = reg; let __nv = (__old | (((((((readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((272 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) as u64)) & ((33554432 as u64)))) as u32))); reg = __nv; __nv };
    if (((ints) & ((((1 as i32)) as u32)))) != 0 {
        { let __old = reg; let __nv = (__old | ((((2 as u64)) as u32))); reg = __nv; __nv };
    }
    if (((ints) & ((((64 as i32)) as u32)))) != 0 {
        { let __old = reg; let __nv = (__old | ((((512 as u64)) as u32))); reg = __nv; __nv };
    }
    if (((ints) & ((((2 as i32)) as u32)))) != 0 {
        { let __old = reg; let __nv = (__old | ((((2048 as u64)) as u32))); reg = __nv; __nv };
    }
    if (((ints) & ((((4 as i32)) as u32)))) != 0 {
        { let __old = reg; let __nv = (__old | ((((8192 as u64)) as u32))); reg = __nv; __nv };
    }
    if (((ints) & ((((8 as i32)) as u32)))) != 0 {
        { let __old = reg; let __nv = (__old | ((((32768 as u64)) as u32))); reg = __nv; __nv };
    }
    if (((ints) & ((((16 as i32)) as u32)))) != 0 {
        { let __old = reg; let __nv = (__old | ((((131072 as u64)) as u32))); reg = __nv; __nv };
    }
    if (((ints) & ((((32 as i32)) as u32)))) != 0 {
        { let __old = reg; let __nv = (__old | ((((2097152 as u64)) as u32))); reg = __nv; __nv };
    }
    if (((ints) & ((((128 as i32)) as u32)))) != 0 {
        { let __old = reg; let __nv = (__old | ((((536870912 as u64)) as u32))); reg = __nv; __nv };
    }
    if (((ints) & ((((256 as i32)) as u32)))) != 0 {
        { let __old = reg; let __nv = (__old | ((((2147483648 as u64)) as u32))); reg = __nv; __nv };
    }
    {
        (0 as i32);
        writel_relaxed(reg, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((272 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: Enable interrupts 0x%x, INT_CTRL=0x%x\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), ints, reg);
}

// source line 1372
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_cmn_get_error_status(mut ctrl: *mut dsi_ctrl_hw) -> u64 {
    let mut dln0_phy_err: u32 = 0 as u32;
    let mut fifo_status: u32 = 0 as u32;
    let mut ack_error: u32 = 0 as u32;
    let mut timeout_errors: u32 = 0 as u32;
    let mut clk_error: u32 = 0 as u32;
    let mut dsi_status: u32 = 0 as u32;
    let mut errors: u64 = (0 as u64);
    let mut shift: u64 = (((1 as i32)) as u64);
    dln0_phy_err = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((180 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    if (((((dln0_phy_err) as u64)) & ((1 as u64)))) != 0 {
        { let __old = errors; let __nv = (__old | ((((512 as u32)) as u64))); errors = __nv; __nv };
    }
    if (((((dln0_phy_err) as u64)) & ((16 as u64)))) != 0 {
        { let __old = errors; let __nv = (__old | ((((1024 as u32)) as u64))); errors = __nv; __nv };
    }
    if (((((dln0_phy_err) as u64)) & ((256 as u64)))) != 0 {
        { let __old = errors; let __nv = (__old | ((((2048 as u32)) as u64))); errors = __nv; __nv };
    }
    if (((((dln0_phy_err) as u64)) & ((4096 as u64)))) != 0 {
        { let __old = errors; let __nv = (__old | ((((16777216 as u32)) as u64))); errors = __nv; __nv };
    }
    if (((((dln0_phy_err) as u64)) & ((65536 as u64)))) != 0 {
        { let __old = errors; let __nv = (__old | ((((268435456 as u32)) as u64))); errors = __nv; __nv };
    }
    fifo_status = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((12 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    if (((((fifo_status) as u64)) & ((128 as u64)))) != 0 {
        { let __old = errors; let __nv = (__old | ((((32768 as u32)) as u64))); errors = __nv; __nv };
    }
    if (((((fifo_status) as u64)) & ((1024 as u64)))) != 0 {
        { let __old = errors; let __nv = (__old | ((((16384 as u32)) as u64))); errors = __nv; __nv };
    }
    if (((((fifo_status) as u64)) & ((262144 as u64)))) != 0 {
        { let __old = errors; let __nv = (__old | ((((65536 as u32)) as u64))); errors = __nv; __nv };
    }
    if (((((fifo_status) as u64)) & ((524288 as u64)))) != 0 {
        { let __old = errors; let __nv = (__old | ((((1048576 as u32)) as u64))); errors = __nv; __nv };
    }
    if (((((fifo_status) as u64)) & ((4194304 as u64)))) != 0 {
        { let __old = errors; let __nv = (__old | ((((131072 as u32)) as u64))); errors = __nv; __nv };
    }
    if (((((fifo_status) as u64)) & ((8388608 as u64)))) != 0 {
        { let __old = errors; let __nv = (__old | ((((2097152 as u32)) as u64))); errors = __nv; __nv };
    }
    if (((((fifo_status) as u64)) & ((67108864 as u64)))) != 0 {
        { let __old = errors; let __nv = (__old | ((((262144 as u32)) as u64))); errors = __nv; __nv };
    }
    if (((((fifo_status) as u64)) & ((134217728 as u64)))) != 0 {
        { let __old = errors; let __nv = (__old | ((((4194304 as u32)) as u64))); errors = __nv; __nv };
    }
    if (((((fifo_status) as u64)) & ((1073741824 as u64)))) != 0 {
        { let __old = errors; let __nv = (__old | ((((524288 as u32)) as u64))); errors = __nv; __nv };
    }
    if (((((fifo_status) as u64)) & ((2147483648 as u64)))) != 0 {
        { let __old = errors; let __nv = (__old | ((((8388608 as u32)) as u64))); errors = __nv; __nv };
    }
    ack_error = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((104 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    if (((((ack_error) as u64)) & ((65536 as u64)))) != 0 {
        { let __old = errors; let __nv = (__old | ((((1 as u32)) as u64))); errors = __nv; __nv };
    }
    if (((((ack_error) as u64)) & ((131072 as u64)))) != 0 {
        { let __old = errors; let __nv = (__old | ((((2 as u32)) as u64))); errors = __nv; __nv };
    }
    if (((((ack_error) as u64)) & ((1048576 as u64)))) != 0 {
        { let __old = errors; let __nv = (__old | ((((4 as u32)) as u64))); errors = __nv; __nv };
    }
    if (((((ack_error) as u64)) & ((8388608 as u64)))) != 0 {
        { let __old = errors; let __nv = (__old | ((((8 as u32)) as u64))); errors = __nv; __nv };
    }
    if (((((ack_error) as u64)) & ((16777216 as u64)))) != 0 {
        { let __old = errors; let __nv = (__old | ((((16 as u32)) as u64))); errors = __nv; __nv };
    }
    if (((((ack_error) as u64)) & ((32768 as u64)))) != 0 {
        { let __old = errors; let __nv = (__old | (((shift) << (((12 as i32)) as u32)))); errors = __nv; __nv };
    }
    timeout_errors = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((192 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    if (((((timeout_errors) as u64)) & ((1 as u64)))) != 0 {
        { let __old = errors; let __nv = (__old | ((((64 as u32)) as u64))); errors = __nv; __nv };
    }
    if (((((timeout_errors) as u64)) & ((16 as u64)))) != 0 {
        { let __old = errors; let __nv = (__old | ((((32 as u32)) as u64))); errors = __nv; __nv };
    }
    if (((((timeout_errors) as u64)) & ((256 as u64)))) != 0 {
        { let __old = errors; let __nv = (__old | ((((128 as u32)) as u64))); errors = __nv; __nv };
    }
    clk_error = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((288 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    if (((((clk_error) as u64)) & ((65536 as u64)))) != 0 {
        { let __old = errors; let __nv = (__old | ((((256 as u32)) as u64))); errors = __nv; __nv };
    }
    dsi_status = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((8 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    if (((((dsi_status) as u64)) & ((2147483648 as u64)))) != 0 {
        { let __old = errors; let __nv = (__old | ((((8192 as u32)) as u64))); errors = __nv; __nv };
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: Error status = 0x%llx, phy=0x%x, fifo=0x%x\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), errors, dln0_phy_err, fifo_status);
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: ack=0x%x, timeout=0x%x, clk=0x%x, dsi=0x%x\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), ack_error, timeout_errors, clk_error, dsi_status);
    return errors;
}

// source line 1458
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_cmn_clear_error_status(mut ctrl: *mut dsi_ctrl_hw, mut errors: u64) {
    let mut dln0_phy_err: u32 = (0 as u32);
    let mut fifo_status: u32 = (0 as u32);
    let mut ack_error: u32 = (0 as u32);
    let mut timeout_error: u32 = (0 as u32);
    let mut clk_error: u32 = (0 as u32);
    let mut dsi_status: u32 = (0 as u32);
    if (((errors) & ((((1 as u32)) as u64)))) != 0 {
        { let __old = ack_error; let __nv = (__old | ((((65536 as u64)) as u32))); ack_error = __nv; __nv };
    }
    if (((errors) & ((((2 as u32)) as u64)))) != 0 {
        { let __old = ack_error; let __nv = (__old | ((((131072 as u64)) as u32))); ack_error = __nv; __nv };
    }
    if (((errors) & ((((4 as u32)) as u64)))) != 0 {
        { let __old = ack_error; let __nv = (__old | ((((1048576 as u64)) as u32))); ack_error = __nv; __nv };
    }
    if (((errors) & ((((8 as u32)) as u64)))) != 0 {
        { let __old = ack_error; let __nv = (__old | ((((8388608 as u64)) as u32))); ack_error = __nv; __nv };
    }
    if (((errors) & ((((16 as u32)) as u64)))) != 0 {
        { let __old = ack_error; let __nv = (__old | ((((16777216 as u64)) as u32))); ack_error = __nv; __nv };
    }
    if (((errors) & ((((4096 as u32)) as u64)))) != 0 {
        { let __old = ack_error; let __nv = (__old | ((((32768 as u64)) as u32))); ack_error = __nv; __nv };
    }
    if (((errors) & ((((32 as u32)) as u64)))) != 0 {
        { let __old = timeout_error; let __nv = (__old | ((((16 as u64)) as u32))); timeout_error = __nv; __nv };
    }
    if (((errors) & ((((64 as u32)) as u64)))) != 0 {
        { let __old = timeout_error; let __nv = (__old | ((((1 as u64)) as u32))); timeout_error = __nv; __nv };
    }
    if (((errors) & ((((128 as u32)) as u64)))) != 0 {
        { let __old = timeout_error; let __nv = (__old | ((((256 as u64)) as u32))); timeout_error = __nv; __nv };
    }
    if (((errors) & ((((256 as u32)) as u64)))) != 0 {
        { let __old = clk_error; let __nv = (__old | ((((65536 as u64)) as u32))); clk_error = __nv; __nv };
    }
    if (((errors) & ((((16777216 as u32)) as u64)))) != 0 {
        { let __old = dln0_phy_err; let __nv = (__old | ((((4096 as u64)) as u32))); dln0_phy_err = __nv; __nv };
    }
    if (((errors) & ((((268435456 as u32)) as u64)))) != 0 {
        { let __old = dln0_phy_err; let __nv = (__old | ((((65536 as u64)) as u32))); dln0_phy_err = __nv; __nv };
    }
    if (((errors) & ((((512 as u32)) as u64)))) != 0 {
        { let __old = dln0_phy_err; let __nv = (__old | ((((1 as u64)) as u32))); dln0_phy_err = __nv; __nv };
    }
    if (((errors) & ((((1024 as u32)) as u64)))) != 0 {
        { let __old = dln0_phy_err; let __nv = (__old | ((((16 as u64)) as u32))); dln0_phy_err = __nv; __nv };
    }
    if (((errors) & ((((2048 as u32)) as u64)))) != 0 {
        { let __old = dln0_phy_err; let __nv = (__old | ((((256 as u64)) as u32))); dln0_phy_err = __nv; __nv };
    }
    if (((errors) & ((((16384 as u32)) as u64)))) != 0 {
        { let __old = fifo_status; let __nv = (__old | ((((1024 as u64)) as u32))); fifo_status = __nv; __nv };
    }
    if (((errors) & ((((32768 as u32)) as u64)))) != 0 {
        { let __old = fifo_status; let __nv = (__old | ((((128 as u64)) as u32))); fifo_status = __nv; __nv };
    }
    if (((errors) & ((((65536 as u32)) as u64)))) != 0 {
        { let __old = fifo_status; let __nv = (__old | ((((262144 as u64)) as u32))); fifo_status = __nv; __nv };
    }
    if (((errors) & ((((131072 as u32)) as u64)))) != 0 {
        { let __old = fifo_status; let __nv = (__old | ((((4194304 as u64)) as u32))); fifo_status = __nv; __nv };
    }
    if (((errors) & ((((262144 as u32)) as u64)))) != 0 {
        { let __old = fifo_status; let __nv = (__old | ((((67108864 as u64)) as u32))); fifo_status = __nv; __nv };
    }
    if (((errors) & ((((524288 as u32)) as u64)))) != 0 {
        { let __old = fifo_status; let __nv = (__old | ((((1073741824 as u64)) as u32))); fifo_status = __nv; __nv };
    }
    if (((errors) & ((((1048576 as u32)) as u64)))) != 0 {
        { let __old = fifo_status; let __nv = (__old | ((((524288 as u64)) as u32))); fifo_status = __nv; __nv };
    }
    if (((errors) & ((((2097152 as u32)) as u64)))) != 0 {
        { let __old = fifo_status; let __nv = (__old | ((((8388608 as u64)) as u32))); fifo_status = __nv; __nv };
    }
    if (((errors) & ((((4194304 as u32)) as u64)))) != 0 {
        { let __old = fifo_status; let __nv = (__old | ((((134217728 as u64)) as u32))); fifo_status = __nv; __nv };
    }
    if (((errors) & ((((8388608 as u32)) as u64)))) != 0 {
        { let __old = fifo_status; let __nv = (__old | ((((2147483648 as u64)) as u32))); fifo_status = __nv; __nv };
    }
    if (((errors) & ((((8192 as u32)) as u64)))) != 0 {
        { let __old = dsi_status; let __nv = (__old | ((((2147483648 as u64)) as u32))); dsi_status = __nv; __nv };
    }
    {
        (0 as i32);
        writel_relaxed(dln0_phy_err, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((180 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed(fifo_status, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((12 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed(ack_error, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((104 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((104 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed(timeout_error, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((192 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed(clk_error, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((288 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed(dsi_status, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((8 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: clear errors = 0x%llx, phy=0x%x, fifo=0x%x\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), errors, dln0_phy_err, fifo_status);
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: ack=0x%x, timeout=0x%x, clk=0x%x, dsi=0x%x\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), ack_error, timeout_error, clk_error, dsi_status);
}

// source line 1551
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_cmn_enable_error_interrupts(mut ctrl: *mut dsi_ctrl_hw, mut errors: u64) {
    let mut int_ctrl: u32 = 0 as u32;
    let mut int_mask0: u32 = 0 as u32;
    let mut dln0_phy_err: u32 = 0 as u32;
    let mut fifo_status: u32 = 0 as u32;
    let mut ack_error: u32 = 0 as u32;
    let mut timeout_status: u32 = 0 as u32;
    let mut clk_status: u32 = 0 as u32;
    let mut dsi_status_error: u32 = 0 as u32;
    let mut reg: u32 = 0 as u32;
    '__lbl_dsi_write: {
        int_ctrl = (0 as u32);
        int_mask0 = (((2147433471 as i32)) as u32);
        dln0_phy_err = (((69905 as i32)) as u32);
        fifo_status = (3435923337 as u32);
        ack_error = (((294895615 as i32)) as u32);
        timeout_status = (((286331153 as i32)) as u32);
        clk_status = (((65536 as i32)) as u32);
        dsi_status_error = (2147483648 as u32);
        reg = (0 as u32);
        {
            (0 as i32);
            writel_relaxed(dln0_phy_err, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((180 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
        {
            (0 as i32);
            writel_relaxed(fifo_status, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((12 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
        {
            (0 as i32);
            writel_relaxed(timeout_status, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((192 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
        {
            (0 as i32);
            writel_relaxed(ack_error, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((104 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
        reg = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((288 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        {
            (0 as i32);
            writel_relaxed(((reg) | (clk_status)), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((288 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
        reg = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((8 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        {
            (0 as i32);
            writel_relaxed(((reg) | (dsi_status_error)), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((8 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
        int_ctrl = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((272 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        if (errors) != 0 {
            { let __old = int_ctrl; let __nv = (__old | ((((33554432 as u64)) as u32))); int_ctrl = __nv; __nv };
        } else {
            { let __old = int_ctrl; let __nv = (__old & ((((!((33554432 as u64)))) as u32))); int_ctrl = __nv; __nv };
        }
        if (*(ctrl)).phy_pll_bypass {
            { let __old = int_ctrl; let __nv = (__old & ((((!((33554432 as u64)))) as u32))); int_ctrl = __nv; __nv };
            break '__lbl_dsi_write;
        }
        { let __old = int_ctrl; let __nv = (__old & ((2867768062 as u32))); int_ctrl = __nv; __nv };
        if (((errors) & ((((1 as u32)) as u64)))) != 0 {
            { let __old = int_mask0; let __nv = (__old & ((((!((1 as u64)))) as u32))); int_mask0 = __nv; __nv };
        }
        if (((errors) & ((((2 as u32)) as u64)))) != 0 {
            { let __old = int_mask0; let __nv = (__old & ((((!((2 as u64)))) as u32))); int_mask0 = __nv; __nv };
        }
        if (((errors) & ((((4 as u32)) as u64)))) != 0 {
            { let __old = int_mask0; let __nv = (__old & ((((!((4 as u64)))) as u32))); int_mask0 = __nv; __nv };
        }
        if (((errors) & ((((8 as u32)) as u64)))) != 0 {
            { let __old = int_mask0; let __nv = (__old & ((((!((8 as u64)))) as u32))); int_mask0 = __nv; __nv };
        }
        if (((errors) & ((((16 as u32)) as u64)))) != 0 {
            { let __old = int_mask0; let __nv = (__old & ((((!((16 as u64)))) as u32))); int_mask0 = __nv; __nv };
        }
        if (((errors) & ((((32 as u32)) as u64)))) != 0 {
            { let __old = int_mask0; let __nv = (__old & ((((!((32 as u64)))) as u32))); int_mask0 = __nv; __nv };
        }
        if (((errors) & ((((64 as u32)) as u64)))) != 0 {
            { let __old = int_mask0; let __nv = (__old & ((((!((64 as u64)))) as u32))); int_mask0 = __nv; __nv };
        }
        if (((errors) & ((((128 as u32)) as u64)))) != 0 {
            { let __old = int_mask0; let __nv = (__old & ((((!((128 as u64)))) as u32))); int_mask0 = __nv; __nv };
        }
        if (((errors) & ((((256 as u32)) as u64)))) != 0 {
            { let __old = int_mask0; let __nv = (__old & ((((!((268435456 as u64)))) as u32))); int_mask0 = __nv; __nv };
        }
        if (((errors) & ((((16777216 as u32)) as u64)))) != 0 {
            { let __old = int_mask0; let __nv = (__old & ((((!((16777216 as u64)))) as u32))); int_mask0 = __nv; __nv };
        }
        if (((errors) & ((((268435456 as u32)) as u64)))) != 0 {
            { let __old = int_mask0; let __nv = (__old & ((((!((33554432 as u64)))) as u32))); int_mask0 = __nv; __nv };
        }
        if (((errors) & ((((512 as u32)) as u64)))) != 0 {
            { let __old = int_mask0; let __nv = (__old & ((((!((2097152 as u64)))) as u32))); int_mask0 = __nv; __nv };
        }
        if (((errors) & ((((1024 as u32)) as u64)))) != 0 {
            { let __old = int_mask0; let __nv = (__old & ((((!((4194304 as u64)))) as u32))); int_mask0 = __nv; __nv };
        }
        if (((errors) & ((((2048 as u32)) as u64)))) != 0 {
            { let __old = int_mask0; let __nv = (__old & ((((!((8388608 as u64)))) as u32))); int_mask0 = __nv; __nv };
        }
        if (((errors) & ((((16384 as u32)) as u64)))) != 0 {
            { let __old = int_mask0; let __nv = (__old & ((((!((512 as u64)))) as u32))); int_mask0 = __nv; __nv };
        }
        if (((errors) & ((((32768 as u32)) as u64)))) != 0 {
            { let __old = int_mask0; let __nv = (__old & ((((!((2048 as u64)))) as u32))); int_mask0 = __nv; __nv };
        }
        if (((errors) & ((((65536 as u32)) as u64)))) != 0 {
            { let __old = int_mask0; let __nv = (__old & ((((!((65536 as u64)))) as u32))); int_mask0 = __nv; __nv };
        }
        if (((errors) & ((((131072 as u32)) as u64)))) != 0 {
            { let __old = int_mask0; let __nv = (__old & ((((!((131072 as u64)))) as u32))); int_mask0 = __nv; __nv };
        }
        if (((errors) & ((((262144 as u32)) as u64)))) != 0 {
            { let __old = int_mask0; let __nv = (__old & ((((!((262144 as u64)))) as u32))); int_mask0 = __nv; __nv };
        }
        if (((errors) & ((((524288 as u32)) as u64)))) != 0 {
            { let __old = int_mask0; let __nv = (__old & ((((!((524288 as u64)))) as u32))); int_mask0 = __nv; __nv };
        }
        if (((errors) & ((((1048576 as u32)) as u64)))) != 0 {
            { let __old = int_mask0; let __nv = (__old & ((((!((67108864 as u64)))) as u32))); int_mask0 = __nv; __nv };
        }
        if (((errors) & ((((2097152 as u32)) as u64)))) != 0 {
            { let __old = int_mask0; let __nv = (__old & ((((!((134217728 as u64)))) as u32))); int_mask0 = __nv; __nv };
        }
        if (((errors) & ((((4194304 as u32)) as u64)))) != 0 {
            { let __old = int_mask0; let __nv = (__old & ((((!((536870912 as u64)))) as u32))); int_mask0 = __nv; __nv };
        }
        if (((errors) & ((((8388608 as u32)) as u64)))) != 0 {
            { let __old = int_mask0; let __nv = (__old & ((((!((1073741824 as u64)))) as u32))); int_mask0 = __nv; __nv };
        }
        if (((errors) & ((((8192 as u32)) as u64)))) != 0 {
            { let __old = int_mask0; let __nv = (__old & ((((!((256 as u64)))) as u32))); int_mask0 = __nv; __nv };
        }
    } // label: dsi_write
    {
        (0 as i32);
        writel_relaxed(int_ctrl, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((272 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed(int_mask0, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((268 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: [DSI_%d] enable errors = 0x%llx, int_mask0=0x%x\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(ctrl)).index, errors, int_mask0);
}

// source line 1657
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_cmn_video_test_pattern_setup(mut ctrl: *mut dsi_ctrl_hw, mut r#type: u32, mut init_val: u32) {
    let mut reg: u32 = (0 as u32);
    let mut pattern_sel_shift: u32 = (((4 as i32)) as u32);
    {
        (0 as i32);
        writel_relaxed(init_val, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((356 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            { let __old = reg; let __nv = (__old | ((((((2 as i32)) << ((pattern_sel_shift) as u32))) as u32))); reg = __nv; __nv };
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            { let __old = reg; let __nv = (__old | ((((((1 as i32)) << ((pattern_sel_shift) as u32))) as u32))); reg = __nv; __nv };
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            {
                (0 as i32);
                writel_relaxed((((986895 as i32)) as u32), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((352 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            { let __old = reg; let __nv = (__old | ((((((3 as i32)) << ((pattern_sel_shift) as u32))) as u32))); reg = __nv; __nv };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    {
        (0 as i32);
        writel_relaxed((((256 as i32)) as u32), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((412 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((5 as i32)) as u32), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((420 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed(reg, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((348 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: Video test pattern setup done\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
}

// source line 1696
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_cmn_cmd_test_pattern_setup(mut ctrl: *mut dsi_ctrl_hw, mut r#type: u32, mut init_val: u32, mut stream_id: u32) {
    let mut reg: u32 = (0 as u32);
    let mut init_offset: u32 = 0 as u32;
    let mut poly_offset: u32 = 0 as u32;
    let mut pattern_sel_shift: u32 = 0 as u32;
    match ((stream_id) as i128) {
        0 => '__kf_sw_1: {
            init_offset = (((364 as i32)) as u32);
            poly_offset = (((360 as i32)) as u32);
            pattern_sel_shift = (((8 as i32)) as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            init_offset = (((372 as i32)) as u32);
            poly_offset = (((368 as i32)) as u32);
            pattern_sel_shift = (((12 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            init_offset = (((396 as i32)) as u32);
            poly_offset = (((400 as i32)) as u32);
            pattern_sel_shift = (((20 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return;
        },
    }
    {
        (0 as i32);
        writel_relaxed(init_val, ((((((*(ctrl)).base) as *mut u8).wrapping_offset((init_offset) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    match ((r#type) as i128) {
        0 => '__kf_sw_2: {
            { let __old = reg; let __nv = (__old | ((((((2 as i32)) << ((pattern_sel_shift) as u32))) as u32))); reg = __nv; __nv };
            break '__kf_sw_2;
        },
        1 => '__kf_sw_2: {
            { let __old = reg; let __nv = (__old | ((((((1 as i32)) << ((pattern_sel_shift) as u32))) as u32))); reg = __nv; __nv };
            break '__kf_sw_2;
        },
        2 => '__kf_sw_2: {
            {
                (0 as i32);
                writel_relaxed((((986895 as i32)) as u32), ((((((*(ctrl)).base) as *mut u8).wrapping_offset((poly_offset) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            }
            break '__kf_sw_2;
        },
        3 => '__kf_sw_2: {
            { let __old = reg; let __nv = (__old | ((((((3 as i32)) << ((pattern_sel_shift) as u32))) as u32))); reg = __nv; __nv };
            break '__kf_sw_2;
        },
        _ => '__kf_sw_2: {
            break '__kf_sw_2;
        },
    }
    {
        (0 as i32);
        writel_relaxed(reg, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((348 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: Cmd test pattern setup done\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
}

// source line 1756
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_cmn_test_pattern_enable(mut ctrl: *mut dsi_ctrl_hw, mut enable: bool, mut pattern: u32, mut panel_mode: u32) {
    let mut reg: u32 = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((348 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    let mut reg_tpg_main_control: u32 = (0 as u32);
    let mut reg_tpg_video_config: u32 = (((1 as u64)) as u32);
    { let __old = reg_tpg_video_config; let __nv = (__old | ((((4 as u64)) as u32))); reg_tpg_video_config = __nv; __nv };
    if ((panel_mode) == ((((2 as i32)) as u32))) {
        reg_tpg_main_control = (((((1 as u64)) << ((pattern) as u32))) as u32);
        {
            (0 as i32);
            writel_relaxed(reg_tpg_main_control, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((416 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
    } else {
        reg_tpg_main_control = (((((1 as u64)) << ((((pattern).wrapping_add((((1 as i32)) as u32)))) as u32))) as u32);
        {
            (0 as i32);
            writel_relaxed(reg_tpg_main_control, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((412 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
    }
    {
        (0 as i32);
        writel_relaxed(reg_tpg_video_config, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((420 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    if enable {
        { let __old = reg; let __nv = (__old | ((((1 as u64)) as u32))); reg = __nv; __nv };
    } else {
        { let __old = reg; let __nv = (__old & ((((!((1 as u64)))) as u32))); reg = __nv; __nv };
    }
    {
        (0 as i32);
        writel_relaxed(reg, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((348 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: Test pattern enable=%d\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((enable) as i32));
}

// source line 1792
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_cmn_trigger_cmd_test_pattern(mut ctrl: *mut dsi_ctrl_hw, mut stream_id: u32) {
    match ((stream_id) as i128) {
        0 => '__kf_sw_1: {
            {
                (0 as i32);
                writel_relaxed((((1 as i32)) as u32), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((388 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            {
                (0 as i32);
                writel_relaxed((((1 as i32)) as u32), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((392 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            {
                (0 as i32);
                writel_relaxed((((1 as i32)) as u32), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((408 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: Cmd Test pattern trigger\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
}

// source line 1812
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_dln0_phy_err(mut ctrl: *mut dsi_ctrl_hw) {
    let mut status: u32 = (0 as u32);
    status = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((180 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    if (((status) & ((((69905 as i32)) as u32)))) != 0 {
        {
            (0 as i32);
            writel_relaxed(status, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((180 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: phy_err_status = %x\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), status);
    }
}

// source line 1827
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_cmn_phy_reset_config(mut ctrl: *mut dsi_ctrl_hw, mut enable: bool) {
    let mut reg: u32 = (0 as u32);
    reg = readl_relaxed(((((((*(ctrl)).mmss_misc_base) as *mut u8).wrapping_offset(((20 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    if enable {
        { let __old = reg; let __nv = (__old | ((((1073741824 as u64)) as u32))); reg = __nv; __nv };
    } else {
        { let __old = reg; let __nv = (__old & ((((!((1073741824 as u64)))) as u32))); reg = __nv; __nv };
    }
    {
        (0 as i32);
        writel_relaxed(reg, ((((((*(ctrl)).mmss_misc_base) as *mut u8).wrapping_offset(((20 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
}

// source line 1843
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_cmn_ctrl_reset(mut ctrl: *mut dsi_ctrl_hw, mut mask: i32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut data: u32 = 0 as u32;
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: DSI CTRL and PHY reset, mask=%d\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), mask);
    data = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    {
        (0 as i32);
        writel_relaxed(((((((data) as u64)) & ((!((2 as u64)))))) as u32), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    {
        (0 as i32);
        writel_relaxed(((((((data) as u64)) & ((!((3 as u64)))))) as u32), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    {
        (0 as i32);
        writel_relaxed((((1051136 as i32)) as u32), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((284 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((1 as i32)) as u32), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((280 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((280 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((284 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed(((((((data) as u64)) & ((!((2 as u64)))))) as u32), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    return rc;
}

// source line 1876
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_cmn_mask_error_intr(mut ctrl: *mut dsi_ctrl_hw, mut idx: u32, mut en: bool) {
    let mut reg: u32 = (0 as u32);
    let mut fifo_status: u32 = (0 as u32);
    let mut timeout_status: u32 = (0 as u32);
    let mut overflow_clear: u32 = (((1145308160 as u64)) as u32);
    let mut underflow_clear: u32 = (((2290614272 as u64)) as u32);
    let mut lp_rx_clear: u32 = (((16 as u64)) as u32);
    reg = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((268 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    if (((((idx) as u64)) & ((2 as u64)))) != 0 {
        if en {
            { let __old = reg; let __nv = (__old | ((((2031616 as i32)) as u32))); reg = __nv; __nv };
            { let __old = reg; let __nv = (__old | ((((512 as u64)) as u32))); reg = __nv; __nv };
        } else {
            { let __old = reg; let __nv = (__old & ((((!((2031616 as i32)))) as u32))); reg = __nv; __nv };
            { let __old = reg; let __nv = (__old & ((((!((512 as u64)))) as u32))); reg = __nv; __nv };
            fifo_status = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((12 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
            {
                (0 as i32);
                writel_relaxed(((fifo_status) | (overflow_clear)), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((12 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            }
        }
    }
    if (((((idx) as u64)) & ((4 as u64)))) != 0 {
        if en {
            { let __old = reg; let __nv = (__old | ((((1811939328 as i32)) as u32))); reg = __nv; __nv };
        } else {
            { let __old = reg; let __nv = (__old & ((((!((1811939328 as i32)))) as u32))); reg = __nv; __nv };
            fifo_status = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((12 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
            {
                (0 as i32);
                writel_relaxed(((fifo_status) | (underflow_clear)), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((12 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            }
        }
    }
    if (((((idx) as u64)) & ((8 as u64)))) != 0 {
        if en {
            { let __old = reg; let __nv = (__old | ((((58720256 as i32)) as u32))); reg = __nv; __nv };
        } else {
            { let __old = reg; let __nv = (__old & ((((!((58720256 as i32)))) as u32))); reg = __nv; __nv };
            timeout_status = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((192 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
            {
                (0 as i32);
                writel_relaxed(((timeout_status) | (lp_rx_clear)), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((192 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            }
        }
    }
    if (((((idx) as u64)) & ((16 as u64)))) != 0 {
        if en {
            { let __old = reg; let __nv = (__old | ((((268435456 as u64)) as u32))); reg = __nv; __nv };
        } else {
            { let __old = reg; let __nv = (__old & ((((!((268435456 as u64)))) as u32))); reg = __nv; __nv };
        }
    }
    {
        (0 as i32);
        writel_relaxed(reg, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((268 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 1935
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_cmn_error_intr_ctrl(mut ctrl: *mut dsi_ctrl_hw, mut en: bool) {
    let mut reg: u32 = (0 as u32);
    let mut dsi_total_mask: u32 = (((572697090 as i32)) as u32);
    reg = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((272 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    { let __old = reg; let __nv = (__old & (dsi_total_mask)); reg = __nv; __nv };
    if en {
        { let __old = reg; let __nv = (__old | ((((50331648 as u64)) as u32))); reg = __nv; __nv };
    } else {
        { let __old = reg; let __nv = (__old & ((((!((33554432 as u64)))) as u32))); reg = __nv; __nv };
    }
    {
        (0 as i32);
        writel_relaxed(reg, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((272 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 1952
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_cmn_get_error_mask(mut ctrl: *mut dsi_ctrl_hw) -> u32 {
    let mut reg: u32 = (0 as u32);
    reg = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((268 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    return reg;
}

// source line 1961
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_cmn_get_hw_version(mut ctrl: *mut dsi_ctrl_hw) -> u32 {
    let mut reg: u32 = (0 as u32);
    reg = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((0 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    return reg;
}

// source line 1970
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_cmn_wait_for_cmd_mode_mdp_idle(mut ctrl: *mut dsi_ctrl_hw) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut val: i32 = (0 as i32);
    let mut cmd_mode_mdp_busy_mask: u32 = (((4 as u64)) as u32);
    let mut sleep_us: u32 = (((2000 as i32)) as u32);
    let mut timeout_us: u32 = (((200000 as i32)) as u32);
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
        val = ((readl(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((8 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) as i32);
        if (!((((((val) as u32)) & (cmd_mode_mdp_busy_mask))) != 0)) {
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
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: timed out waiting for idle\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
    }
    return rc;
}

// source line 1985
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_cmn_hs_req_sel(mut ctrl: *mut dsi_ctrl_hw, mut sel_phy: bool) {
    let mut reg: u32 = (0 as u32);
    reg = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((172 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    if sel_phy {
        { let __old = reg; let __nv = (__old & ((((!((16777216 as u64)))) as u32))); reg = __nv; __nv };
    } else {
        { let __old = reg; let __nv = (__old | ((((16777216 as u64)) as u32))); reg = __nv; __nv };
    }
    {
        (0 as i32);
        writel_relaxed(reg, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((172 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 1998
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_cmn_set_continuous_clk(mut ctrl: *mut dsi_ctrl_hw, mut enable: bool) {
    let mut reg: u32 = (0 as u32);
    reg = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((172 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    if enable {
        { let __old = reg; let __nv = (__old | ((((268435456 as u64)) as u32))); reg = __nv; __nv };
    } else {
        { let __old = reg; let __nv = (__old & ((((!((268435456 as u64)))) as u32))); reg = __nv; __nv };
    }
    {
        (0 as i32);
        writel_relaxed(reg, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((172 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 2011
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_cmn_wait4dynamic_refresh_done(mut ctrl: *mut dsi_ctrl_hw) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut sleep_us: u32 = (((1000 as i32)) as u32);
    let mut timeout_us: u32 = (((84000 as i32)) as u32);
    let mut reg: u32 = (0 as u32);
    let mut dyn_refresh_done: u32 = (((268435456 as u64)) as u32);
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
        reg = readl(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((272 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        if (((reg) & (dyn_refresh_done))) != 0 {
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
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: wait4dynamic refresh timedout %d\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), rc);
        return rc;
    }
    reg = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((272 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    { let __old = reg; let __nv = (__old | (dyn_refresh_done)); reg = __nv; __nv };
    {
        (0 as i32);
        writel_relaxed(reg, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((272 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    return (0 as i32);
}

// source line 2033
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_cmn_vid_engine_busy(mut ctrl: *mut dsi_ctrl_hw) -> bool {
    let mut reg: u32 = (0 as u32);
    let mut video_engine_busy: u32 = (((8 as u64)) as u32);
    let mut rc: i32 = 0 as i32;
    let mut sleep_us: u32 = (((1000 as i32)) as u32);
    let mut timeout_us: u32 = (((50000 as i32)) as u32);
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
        reg = readl(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((8 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        if (!((((reg) & (video_engine_busy))) != 0)) {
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
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2048
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_cmn_init_cmddma_trig_ctrl(mut ctrl: *mut dsi_ctrl_hw, mut cfg: *mut dsi_host_common_cfg, mut do_peripheral_flush: bool) {
    let mut reg: u32 = 0 as u32;
    let mut trigger_map: [u8; 6] = { let mut __init: [u8; 6] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((2 as i32)) as u8);
__init[2] = (((1 as i32)) as u8);
__init[3] = (((4 as i32)) as u8);
__init[4] = (((5 as i32)) as u8);
__init[5] = (((6 as i32)) as u8);
__init };
    reg = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((132 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    { let __old = reg; let __nv = (__old & ((((!((65536 as u64)))) as u32))); reg = __nv; __nv };
    { let __old = reg; let __nv = (__old & ((((!((917519 as i32)))) as u32))); reg = __nv; __nv };
    if do_peripheral_flush {
        { let __old = reg; let __nv = (__old | ((((131072 as u64)) as u32))); reg = __nv; __nv };
    } else {
        { let __old = reg; let __nv = (__old | ((((((((*((((&raw mut (trigger_map))) as *const u8)).wrapping_offset(((*(cfg)).dma_cmd_trigger) as isize))) as i32)) & ((15 as i32)))) as u32))); reg = __nv; __nv };
    }
    {
        (0 as i32);
        writel_relaxed(reg, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((132 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
}

