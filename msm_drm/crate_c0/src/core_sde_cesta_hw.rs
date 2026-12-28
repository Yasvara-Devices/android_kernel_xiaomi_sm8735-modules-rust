// ===========================================================================
// LAYER 1: Module Core Logic — sde_cesta_hw
// Source: qcom/opensource/display-drivers/msm/sde_cesta_hw.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 30
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _sde_cesta_hw_init(mut cesta: *mut sde_cesta) {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(cesta)).scc_count))) { break '__kf_loop_1; }
            dss_reg_w((((((((&raw mut (*(cesta)).scc_io)) as *mut dss_io_data)).wrapping_offset((i) as isize))) as *mut dss_io_data), (((8 as i32)) as u32), (((1 as i32)) as u32), (*(cesta)).debug_mode);
            dss_reg_w((((&raw mut (*(cesta)).wrapper_io)) as *mut dss_io_data), (((((64 as i32)).wrapping_add((((4 as i32)).wrapping_mul(i))))) as u32), (((1 as i32)) as u32), (*(cesta)).debug_mode);
        }
    }
}

// source line 41
unsafe extern "C" fn _sde_cesta_update_clk_gate_en(mut cesta: *mut sde_cesta, mut en_mdp_clk_gate: bool) {
    let mut misc_cmd_r: u32 = 0 as u32;
    let mut misc_cmd_w: u32 = 0 as u32;
    misc_cmd_r = dss_reg_r((((&raw mut (*(cesta)).disp_cc_io)) as *mut dss_io_data), (0 as u32), (*(cesta)).debug_mode);
    if en_mdp_clk_gate {
        { let __lp = ((&raw mut (*(cesta)).mdp_clk_gate_disable_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    } else {
        if (!(en_mdp_clk_gate)) {
            { let __lp = ((&raw mut (*(cesta)).mdp_clk_gate_disable_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
    }
    misc_cmd_w = misc_cmd_r;
    if (((*(cesta)).mdp_clk_gate_disable_cnt) == ((((1 as i32)) as u32))) {
        misc_cmd_w = ((((((misc_cmd_r) as u64)) & ((!((16 as u64)))))) as u32);
    } else {
        if (((*(cesta)).mdp_clk_gate_disable_cnt) == ((0 as u32))) {
            misc_cmd_w = ((((((misc_cmd_r) as u64)) | ((16 as u64)))) as u32);
        }
    }
    if ((misc_cmd_r) != (misc_cmd_w)) {
        dss_reg_w((((&raw mut (*(cesta)).disp_cc_io)) as *mut dss_io_data), (0 as u32), misc_cmd_w, (*(cesta)).debug_mode);
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
    }
}

// source line 65
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _sde_cesta_hw_force_db_update(mut cesta: *mut sde_cesta, mut idx: u32, mut en_auto_active: bool, mut req_mode: u32, mut en_hw_sleep: bool, mut en_mdp_clk_gate: bool, mut cmd_mode: bool) {
    let mut ctl_val: u32 = 0 as u32;
    let mut override_val: u32 = 0 as u32;
    ctl_val = dss_reg_r((((((((&raw mut (*(cesta)).scc_io)) as *mut dss_io_data)).wrapping_offset((idx) as isize))) as *mut dss_io_data), (0 as u32), (*(cesta)).debug_mode);
    override_val = dss_reg_r((((((((&raw mut (*(cesta)).scc_io)) as *mut dss_io_data)).wrapping_offset((idx) as isize))) as *mut dss_io_data), (((4 as i32)) as u32), (*(cesta)).debug_mode);
    if en_auto_active {
        { let __old = ctl_val; let __nv = (__old | ((((8 as u64)) as u32))); ctl_val = __nv; __nv };
    } else {
        { let __old = ctl_val; let __nv = (__old & ((((!((8 as u64)))) as u32))); ctl_val = __nv; __nv };
    }
    if en_hw_sleep {
        { let __old = ctl_val; let __nv = (__old | ((((1 as u64)) as u32))); ctl_val = __nv; __nv };
    } else {
        { let __old = ctl_val; let __nv = (__old & ((((!((1 as u64)))) as u32))); ctl_val = __nv; __nv };
    }
    if cmd_mode {
        { let __old = ctl_val; let __nv = (__old | ((((256 as u64)) as u32))); ctl_val = __nv; __nv };
    }
    { let __old = ctl_val; let __nv = (__old & ((((!((6 as u64)))) as u32))); ctl_val = __nv; __nv };
    { let __old = ctl_val; let __nv = (__old | (((req_mode) << (((1 as i32)) as u32)))); ctl_val = __nv; __nv };
    { let __old = override_val; let __nv = (__old | ((((1 as u64)) as u32))); override_val = __nv; __nv };
    if cmd_mode {
        _sde_cesta_update_clk_gate_en(cesta, en_mdp_clk_gate);
    }
    dss_reg_w((((((((&raw mut (*(cesta)).scc_io)) as *mut dss_io_data)).wrapping_offset((idx) as isize))) as *mut dss_io_data), (0 as u32), ctl_val, (*(cesta)).debug_mode);
    dss_reg_w((((((((&raw mut (*(cesta)).scc_io)) as *mut dss_io_data)).wrapping_offset((idx) as isize))) as *mut dss_io_data), (((4 as i32)) as u32), override_val, (*(cesta)).debug_mode);
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 101
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _sde_cesta_hw_reset(mut cesta: *mut sde_cesta, mut idx: u32, mut en: bool) {
    dss_reg_w((((((((&raw mut (*(cesta)).scc_io)) as *mut dss_io_data)).wrapping_offset((idx) as isize))) as *mut dss_io_data), (((4 as i32)) as u32), (((if (((en) as i32)) != 0 { (2147483648 as u64) } else { (0 as u64) })) as u32), (*(cesta)).debug_mode);
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 107
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _sde_cesta_hw_override_ctrl_setup(mut cesta: *mut sde_cesta, mut idx: u32, mut force_flags: u32) {
    let mut val: u32 = (0 as u32);
    if (((((force_flags) as u64)) & ((1 as u64)))) != 0 {
        { let __old = val; let __nv = (__old | ((((1 as u64)) as u32))); val = __nv; __nv };
    }
    if (((((force_flags) as u64)) & ((2 as u64)))) != 0 {
        { let __old = val; let __nv = (__old | ((((2 as u64)) as u32))); val = __nv; __nv };
    }
    if (((((force_flags) as u64)) & ((4 as u64)))) != 0 {
        { let __old = val; let __nv = (__old | ((((4 as u64)) as u32))); val = __nv; __nv };
    }
    if (((((force_flags) as u64)) & ((8 as u64)))) != 0 {
        { let __old = val; let __nv = (__old | ((((8 as u64)) as u32))); val = __nv; __nv };
    }
    dss_reg_w((((((((&raw mut (*(cesta)).scc_io)) as *mut dss_io_data)).wrapping_offset((idx) as isize))) as *mut dss_io_data), (((4 as i32)) as u32), val, (*(cesta)).debug_mode);
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 124
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _sde_cesta_hw_ctrl_setup(mut cesta: *mut sde_cesta, mut idx: u32, mut cfg: *mut sde_cesta_ctrl_cfg) {
    let mut val: u32 = (0 as u32);
    if (((!(!(cfg).is_null()))) || ((!((*(cfg)).enable)))) {
        dss_reg_w((((((((&raw mut (*(cesta)).scc_io)) as *mut dss_io_data)).wrapping_offset((idx) as isize))) as *mut dss_io_data), (0 as u32), (((240 as i32)) as u32), (*(cesta)).debug_mode);
        _sde_cesta_hw_override_ctrl_setup(cesta, idx, (((1 as u64)) as u32));
        return;
    }
    if (*(cfg)).avr_enable {
        { let __old = val; let __nv = (__old | ((((512 as u64)) as u32))); val = __nv; __nv };
    }
    { let __old = val; let __nv = (__old | ((((256 as u64)) as u32))); val = __nv; __nv };
    { let __old = val; let __nv = (__old | ((((*(cfg)).req_mode) << (((1 as i32)) as u32)))); val = __nv; __nv };
    if (*(cfg)).wb {
        { let __old = val; let __nv = (__old | ((((224 as i32)) as u32))); val = __nv; __nv };
    } else {
        if (*(cfg)).dual_dsi {
            { let __old = val; let __nv = (__old | ((((208 as i32)) as u32))); val = __nv; __nv };
        } else {
            { let __old = val; let __nv = (__old | ((((*(cfg)).intf) << (((4 as i32)) as u32)))); val = __nv; __nv };
        }
    }
    if (*(cfg)).auto_active_on_panic {
        { let __old = val; let __nv = (__old | ((((8 as u64)) as u32))); val = __nv; __nv };
    }
    if (*(cfg)).hw_sleep_enable {
        { let __old = val; let __nv = (__old | ((((1 as u64)) as u32))); val = __nv; __nv };
    }
    dss_reg_w((((((((&raw mut (*(cesta)).scc_io)) as *mut dss_io_data)).wrapping_offset((idx) as isize))) as *mut dss_io_data), (0 as u32), val, (*(cesta)).debug_mode);
}

// source line 157
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _sde_cesta_hw_poll_handshake(mut cesta: *mut sde_cesta, mut idx: u32) -> i32 {
    let mut addr: *mut core::ffi::c_void = (((((*((((&raw mut (*(cesta)).scc_io)) as *mut dss_io_data)).wrapping_offset((idx) as isize))).base) as *mut u8).wrapping_offset(((16 as i32)) as isize) as *mut core::ffi::c_void);
    let mut handshake_mask: u32 = (((48 as u64)) as u32);
    let mut handshake_vote_req: u32 = (((16 as i32)) as u32);
    let mut val: u32 = 0 as u32;
    return { let mut __timeout_us: u64 = (((1000 as i32)) as u64);
let mut __sleep_us: u64 = (((100 as i32)) as u64);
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
        val = readl_relaxed(((addr) as *const core::ffi::c_void));
        if ((((val) & (handshake_mask))) != (handshake_vote_req)) {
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
}

// source line 169
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _sde_cesta_hw_get_status(mut cesta: *mut sde_cesta, mut idx: u32, mut status: *mut sde_cesta_scc_status) {
    let mut val: u32 = dss_reg_r((((((((&raw mut (*(cesta)).scc_io)) as *mut dss_io_data)).wrapping_offset((idx) as isize))) as *mut dss_io_data), (((16 as i32)) as u32), (*(cesta)).debug_mode);
    (*(status)).frame_region = ((((val) >> (((8 as i32)) as u32))) & ((((3 as i32)) as u32)));
    (*(status)).sch_handshake = ((((val) >> (((4 as i32)) as u32))) & ((((3 as i32)) as u32)));
    (*(status)).fsm_state = ((val) & ((((3 as i32)) as u32)));
    val = dss_reg_r((((((((&raw mut (*(cesta)).scc_io)) as *mut dss_io_data)).wrapping_offset((idx) as isize))) as *mut dss_io_data), (((32 as i32)) as u32), (*(cesta)).debug_mode);
    (*(status)).flush_missed_counter = val;
    dss_reg_w((((((((&raw mut (*(cesta)).scc_io)) as *mut dss_io_data)).wrapping_offset((idx) as isize))) as *mut dss_io_data), (((36 as i32)) as u32), (((1 as i32)) as u32), (*(cesta)).debug_mode);
}

// source line 186
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _sde_cesta_hw_get_pwr_event(mut cesta: *mut sde_cesta) -> u32 {
    return dss_reg_r((((&raw mut (*(cesta)).wrapper_io)) as *mut dss_io_data), (((36 as i32)) as u32), (*(cesta)).debug_mode);
}

// source line 191
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _sde_get_rscc_pwr_ctrl_status(mut cesta: *mut sde_cesta) -> u32 {
    return dss_reg_r((((&raw mut (*(cesta)).rscc_io)) as *mut dss_io_data), (((720 as i32)) as u32), (*(cesta)).debug_mode);
}

// source line 196
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cesta_hw_init(mut cesta: *mut sde_cesta) {
    ((*(cesta)).hw_ops).init = Some(_sde_cesta_hw_init);
    ((*(cesta)).hw_ops).ctrl_setup = Some(_sde_cesta_hw_ctrl_setup);
    ((*(cesta)).hw_ops).poll_handshake = Some(_sde_cesta_hw_poll_handshake);
    ((*(cesta)).hw_ops).get_status = Some(_sde_cesta_hw_get_status);
    ((*(cesta)).hw_ops).get_pwr_event = Some(_sde_cesta_hw_get_pwr_event);
    ((*(cesta)).hw_ops).override_ctrl_setup = Some(_sde_cesta_hw_override_ctrl_setup);
    ((*(cesta)).hw_ops).reset_ctrl = Some(_sde_cesta_hw_reset);
    ((*(cesta)).hw_ops).force_db_update = Some(_sde_cesta_hw_force_db_update);
    ((*(cesta)).hw_ops).get_rscc_pwr_ctrl_status = Some(_sde_get_rscc_pwr_ctrl_status);
}

