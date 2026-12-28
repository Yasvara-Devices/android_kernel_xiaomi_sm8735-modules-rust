// ===========================================================================
// LAYER 1: Module Core Logic — dsi_ctrl_hw_2_2
// Source: qcom/opensource/display-drivers/msm/dsi/dsi_ctrl_hw_2_2.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 27
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_22_setup_lane_map(mut ctrl_hw: *mut dsi_ctrl_hw, mut lane_map: *mut dsi_lane_map) {
    let mut ctrl: *mut dsi_ctrl = { {
}
(((((((ctrl_hw) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_ctrl) };
    let mut reg_value: u32 = 0 as u32;
    if (((*(ctrl)).version) >= ((((1 as i32)) as u32))) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: DSI controller version is >=2.2, lane swap is performed through PHY\0".as_ptr()) as *const u8), (if !(ctrl_hw).is_null() { (*(ctrl_hw)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        return;
    }
    reg_value = (((((((((((*((((&raw mut (*(lane_map)).lane_map_v2)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) | ((((((*((((&raw mut (*(lane_map)).lane_map_v2)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((4 as i32)) as u32))))) | ((((((*((((&raw mut (*(lane_map)).lane_map_v2)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut (*(lane_map)).lane_map_v2)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) << (((12 as i32)) as u32))))) as u32);
    {
        (0 as i32);
        writel_relaxed(reg_value, ((((((*(ctrl_hw)).base) as *mut u8).wrapping_offset(((784 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: [DSI_%d] Lane swap setup complete\n\0".as_ptr()) as *const u8), (if !(ctrl_hw).is_null() { (*(ctrl_hw)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(ctrl_hw)).index);
}

// source line 49
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_22_wait_for_lane_idle(mut ctrl: *mut dsi_ctrl_hw, mut lanes: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut val: i32 = 0 as i32;
    let mut fifo_empty_mask: u32 = 0 as u32;
    let mut sleep_us: u32 = 0 as u32;
    let mut timeout_us: u32 = 0 as u32;
    let mut __timeout_us: u64 = 0 as u64;
    let mut __sleep_us: u64 = 0 as u64;
    let mut __timeout: i64 = 0 as i64;
    let mut ___ret: i32 = 0 as i32;
    let mut __expired: bool = false;
    '__lbl_error: {
        rc = (0 as i32);
        val = (0 as i32);
        fifo_empty_mask = (0 as u32);
        sleep_us = (((10 as i32)) as u32);
        timeout_us = (((100 as i32)) as u32);
        if (((lanes) & ((((1 as i32)) as u32)))) != 0 {
            { let __old = fifo_empty_mask; let __nv = (__old | ((((69632 as u64)) as u32))); fifo_empty_mask = __nv; __nv };
        }
        if (((lanes) & ((((2 as i32)) as u32)))) != 0 {
            { let __old = fifo_empty_mask; let __nv = (__old | ((((1048576 as u64)) as u32))); fifo_empty_mask = __nv; __nv };
        }
        if (((lanes) & ((((4 as i32)) as u32)))) != 0 {
            { let __old = fifo_empty_mask; let __nv = (__old | ((((16777216 as u64)) as u32))); fifo_empty_mask = __nv; __nv };
        }
        if (((lanes) & ((((8 as i32)) as u32)))) != 0 {
            { let __old = fifo_empty_mask; let __nv = (__old | ((((268435456 as u64)) as u32))); fifo_empty_mask = __nv; __nv };
        }
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: %s: polling for fifo empty, mask=0x%08x\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((b"dsi_ctrl_hw_22_wait_for_lane_idle\0".as_ptr()) as *const u8), fifo_empty_mask);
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
        val = ((readl(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((12 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) as i32);
        if (((((val) as u32)) & (fifo_empty_mask))) != 0 {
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
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: %s: fifo not empty, FIFO_STATUS=0x%08x\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((b"dsi_ctrl_hw_22_wait_for_lane_idle\0".as_ptr()) as *const u8), val);
            break '__lbl_error;
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 83
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_22_reg_dump_to_buffer(mut ctrl: *mut dsi_ctrl_hw, mut buf: *mut u8, mut size: u32) -> i64 {
    return ((size) as i64);
}

// source line 95
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_22_phy_reset_config(mut ctrl: *mut dsi_ctrl_hw, mut enable: bool) {
    let mut reg: u32 = (0 as u32);
    reg = readl_relaxed(((((((*(ctrl)).disp_cc_base) as *mut u8).wrapping_offset(((0 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    if enable {
        { let __old = reg; let __nv = (__old & ((((!((((1 as u64)) << (((*(ctrl)).index) as u32))))) as u32))); reg = __nv; __nv };
    } else {
        { let __old = reg; let __nv = (__old | ((((((1 as u64)) << (((*(ctrl)).index) as u32))) as u32))); reg = __nv; __nv };
    }
    {
        (0 as i32);
        writel_relaxed(reg, ((((((*(ctrl)).disp_cc_base) as *mut u8).wrapping_offset(((0 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
}

// source line 117
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_22_schedule_dma_cmd(mut ctrl: *mut dsi_ctrl_hw, mut line_no: i32, mut do_peripheral_flush: bool) {
    let mut reg: u32 = (0 as u32);
    if (!(do_peripheral_flush)) {
        reg = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((256 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        { let __old = reg; let __nv = (__old | ((((268435456 as u64)) as u32))); reg = __nv; __nv };
        { let __old = reg; let __nv = (__old | (((((line_no) & ((65535 as i32)))) as u32))); reg = __nv; __nv };
    }
    {
        (0 as i32);
        writel_relaxed(reg, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((256 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    (*(ctrl)).reset_trig_ctrl = ((1 as i32)) != 0;
}

// source line 138
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_kickoff_non_embedded_mode(mut ctrl: *mut dsi_ctrl_hw, mut cmd: *mut dsi_ctrl_cmd_dma_info, mut flags: u32) {
    let mut reg: u32 = (0 as u32);
    reg = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((60 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    { let __old = reg; let __nv = (__old & ((((!((2147483648 as u64)))) as u32))); reg = __nv; __nv };
    { let __old = reg; let __nv = (__old & ((((!((1073741824 as u64)))) as u32))); reg = __nv; __nv };
    if (*(cmd)).use_lpm {
        { let __old = reg; let __nv = (__old | ((((67108864 as u64)) as u32))); reg = __nv; __nv };
    } else {
        { let __old = reg; let __nv = (__old & ((((!((67108864 as u64)))) as u32))); reg = __nv; __nv };
    }
    { let __old = reg; let __nv = (__old & ((((!((268435456 as u64)))) as u32))); reg = __nv; __nv };
    { let __old = reg; let __nv = (__old | ((((16777216 as u64)) as u32))); reg = __nv; __nv };
    { let __old = reg; let __nv = (__old | ((((536870912 as u64)) as u32))); reg = __nv; __nv };
    { let __old = reg; let __nv = (__old | ((((((((((*(cmd)).datatype) as i32)) & ((63 as i32)))) << (((16 as i32)) as u32))) as u32))); reg = __nv; __nv };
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
    reg = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((80 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    { let __old = reg; let __nv = (__old | ((((1048576 as u64)) as u32))); reg = __nv; __nv };
    { let __old = reg; let __nv = (__old | ((((65536 as u64)) as u32))); reg = __nv; __nv };
    { let __old = reg; let __nv = (__old | ((((51 as i32)) as u32))); reg = __nv; __nv };
    {
        (0 as i32);
        writel_relaxed(reg, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((80 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((*(cmd)).offset, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((72 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((*(cmd)).length) & ((((16777215 as i32)) as u32))), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((76 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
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
}

// source line 192
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_22_config_clk_gating(mut ctrl: *mut dsi_ctrl_hw, mut enable: bool, mut clk_selection: u32) {
    let mut reg: u32 = (0 as u32);
    let mut enable_select: u32 = (0 as u32);
    reg = readl_relaxed(((((((*(ctrl)).disp_cc_base) as *mut u8).wrapping_offset(((0 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    if (((clk_selection) & ((((1 as i32)) as u32)))) != 0 {
        { let __old = enable_select; let __nv = (__old | ((((if ((*(ctrl)).index) != 0 { (64 as u64) } else { (32 as u64) })) as u32))); enable_select = __nv; __nv };
    }
    if (((clk_selection) & ((((2 as i32)) as u32)))) != 0 {
        { let __old = enable_select; let __nv = (__old | ((((if ((*(ctrl)).index) != 0 { (256 as u64) } else { (128 as u64) })) as u32))); enable_select = __nv; __nv };
    }
    if (((clk_selection) & ((((4 as i32)) as u32)))) != 0 {
        { let __old = enable_select; let __nv = (__old | ((((if ((*(ctrl)).index) != 0 { (1024 as u64) } else { (512 as u64) })) as u32))); enable_select = __nv; __nv };
    }
    if enable {
        { let __old = reg; let __nv = (__old | (enable_select)); reg = __nv; __nv };
    } else {
        { let __old = reg; let __nv = (__old & ((!(enable_select)))); reg = __nv; __nv };
    }
    {
        (0 as i32);
        writel_relaxed(reg, ((((((*(ctrl)).disp_cc_base) as *mut u8).wrapping_offset(((0 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
}

// source line 224
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_22_configure_cmddma_window(mut ctrl: *mut dsi_ctrl_hw, mut cmd: *mut dsi_ctrl_cmd_dma_info, mut line_no: u32, mut window: u32) {
    let mut reg: u32 = (0 as u32);
    if (*(cmd)).en_broadcast {
        reg = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((132 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        if (*(cmd)).is_master {
            { let __old = reg; let __nv = (__old & ((((!((15 as i32)))) as u32))); reg = __nv; __nv };
            { let __old = reg; let __nv = (__old | ((((12 as i32)) as u32))); reg = __nv; __nv };
        } else {
            { let __old = reg; let __nv = (__old & ((((!((15 as i32)))) as u32))); reg = __nv; __nv };
            { let __old = reg; let __nv = (__old | ((((65536 as u64)) as u32))); reg = __nv; __nv };
        }
        {
            (0 as i32);
            writel_relaxed(reg, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((132 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
        if (*(cmd)).is_master {
            reg = (0 as u32);
            { let __old = reg; let __nv = (__old | (line_no)); reg = __nv; __nv };
            { let __old = reg; let __nv = (__old | (((window) << (((16 as i32)) as u32)))); reg = __nv; __nv };
            {
                (0 as i32);
                writel_relaxed(reg, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((260 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            }
        }
    } else {
        reg = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((132 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        { let __old = reg; let __nv = (__old & ((((!((15 as i32)))) as u32))); reg = __nv; __nv };
        { let __old = reg; let __nv = (__old | ((((12 as i32)) as u32))); reg = __nv; __nv };
        {
            (0 as i32);
            writel_relaxed(reg, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((132 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
        reg = (0 as u32);
        { let __old = reg; let __nv = (__old | (line_no)); reg = __nv; __nv };
        { let __old = reg; let __nv = (__old | (((window) << (((16 as i32)) as u32)))); reg = __nv; __nv };
        {
            (0 as i32);
            writel_relaxed(reg, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((260 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
    }
    (*(ctrl)).reset_trig_ctrl = ((1 as i32)) != 0;
}

// source line 268
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_22_reset_trigger_controls(mut ctrl: *mut dsi_ctrl_hw, mut cfg: *mut dsi_host_common_cfg) {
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
    { let __old = reg; let __nv = (__old | ((((((((*((((&raw mut (trigger_map))) as *const u8)).wrapping_offset(((*(cfg)).dma_cmd_trigger) as isize))) as i32)) & ((15 as i32)))) as u32))); reg = __nv; __nv };
    {
        (0 as i32);
        writel_relaxed(reg, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((132 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((260 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((256 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    (*(ctrl)).reset_trig_ctrl = ((0 as i32)) != 0;
}

// source line 294
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_22_log_line_count(mut ctrl: *mut dsi_ctrl_hw, mut cmd_mode: bool) -> u32 {
    let mut reg: u32 = (0 as u32);
    if IS_ERR_OR_NULL((((*(ctrl)).mdp_intf_base) as *const core::ffi::c_void)) {
        return reg;
    }
    if cmd_mode {
        reg = readl_relaxed(((((((*(ctrl)).mdp_intf_base) as *mut u8).wrapping_offset(((688 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    } else {
        reg = readl_relaxed(((((((*(ctrl)).mdp_intf_base) as *mut u8).wrapping_offset(((176 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    }
    return reg;
}

// source line 310
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_22_configure_splitlink(mut ctrl: *mut dsi_ctrl_hw, mut common_cfg: *mut dsi_host_common_cfg, mut flags: u32) {
    let mut reg: u32 = (0 as u32);
    reg = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((816 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    { let __old = reg; let __nv = (__old & ((((!((28672 as i32)))) as u32))); reg = __nv; __nv };
    if (((((flags) as u64)) & ((1024 as u64)))) != 0 {
        { let __old = reg; let __nv = (__old | ((((4096 as u64)) as u32))); reg = __nv; __nv };
    } else {
        if (((((flags) as u64)) & ((2048 as u64)))) != 0 {
            { let __old = reg; let __nv = (__old | ((((8192 as u64)) as u32))); reg = __nv; __nv };
        } else {
            { let __old = reg; let __nv = (__old | ((((12288 as u64)) as u32))); reg = __nv; __nv };
        }
    }
    if (((((flags) as u64)) & ((1 as u64)))) != 0 {
        reg = ((((((reg) as u64)) & ((!((8192 as u64)))))) as u32);
    }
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

// source line 342
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_22_setup_misr(mut ctrl: *mut dsi_ctrl_hw, mut panel_mode: u32, mut enable: bool, mut frame_count: u32) {
    let mut config: u32 = (0 as u32);
    {
        (0 as i32);
        writel_relaxed(config, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((868 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    if enable {
        config = ((frame_count) & ((((65535 as i32)) as u32)));
        { let __old = config; let __nv = (__old | ((((2164261120 as u64)) as u32))); config = __nv; __nv };
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: MISR enable:%d, frame_count:%d, config:0x%x\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((enable) as i32), frame_count, config);
    {
        (0 as i32);
        writel_relaxed(config, ((((((*(ctrl)).base) as *mut u8).wrapping_offset(((868 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 361
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hw_22_collect_misr(mut ctrl: *mut dsi_ctrl_hw, mut panel_mode: u32) -> u32 {
    let mut enabled: u32 = 0 as u32;
    let mut misr: u32 = (0 as u32);
    enabled = ((((((readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((868 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) as u64)) & ((256 as u64)))) as u32);
    if (enabled) != 0 {
        misr = readl_relaxed(((((((*(ctrl)).base) as *mut u8).wrapping_offset(((872 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: MISR enabled:%d value:0x%x\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), enabled, misr);
    return misr;
}

