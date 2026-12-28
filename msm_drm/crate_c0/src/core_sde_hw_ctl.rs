// ===========================================================================
// LAYER 1: Module Core Logic — sde_hw_ctl
// Source: qcom/opensource/display-drivers/msm/sde/sde_hw_ctl.c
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
    pub static sspp_tbl: [u32; 15] = unsafe { { let mut __init: [u32; 15] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (0 as u32);
__init[2] = (((1 as i32)) as u32);
__init[3] = (((2 as i32)) as u32);
__init[4] = (((18 as i32)) as u32);
__init[5] = (((3 as i32)) as u32);
__init[6] = (((4 as i32)) as u32);
__init[7] = (((5 as i32)) as u32);
__init[8] = (((19 as i32)) as u32);
__init[9] = (((11 as i32)) as u32);
__init[10] = (((12 as i32)) as u32);
__init[11] = (((24 as i32)) as u32);
__init[12] = (((25 as i32)) as u32);
__init[13] = (((13 as i32)) as u32);
__init[14] = (((14 as i32)) as u32);
__init } };
    pub static mixer_tbl: [u32; 13] = unsafe { { let mut __init: [u32; 13] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (((6 as i32)) as u32);
__init[2] = (((7 as i32)) as u32);
__init[3] = (((8 as i32)) as u32);
__init[4] = (((9 as i32)) as u32);
__init[5] = (((10 as i32)) as u32);
__init[6] = (((20 as i32)) as u32);
__init[7] = (((21 as i32)) as u32);
__init[8] = (((27 as i32)) as u32);
__init } };
    pub static dspp_tbl: [u32; 5] = unsafe { { let mut __init: [u32; 5] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (((13 as i32)) as u32);
__init[2] = (((14 as i32)) as u32);
__init[3] = (((15 as i32)) as u32);
__init[4] = (((21 as i32)) as u32);
__init } };
    pub static dspp_pav_tbl: [u32; 5] = unsafe { { let mut __init: [u32; 5] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (((3 as i32)) as u32);
__init[2] = (((4 as i32)) as u32);
__init[3] = (((5 as i32)) as u32);
__init[4] = (((19 as i32)) as u32);
__init } };
    pub static cdm_tbl: [u32; 3] = unsafe { { let mut __init: [u32; 3] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (((26 as i32)) as u32);
__init } };
    pub static wb_tbl: [u32; 5] = unsafe { { let mut __init: [u32; 5] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (0 as u32);
__init[2] = (0 as u32);
__init[3] = (((16 as i32)) as u32);
__init } };
    pub static intf_tbl: [u32; 13] = unsafe { { let mut __init: [u32; 13] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (((31 as i32)) as u32);
__init[2] = (((30 as i32)) as u32);
__init[3] = (((29 as i32)) as u32);
__init[4] = (((28 as i32)) as u32);
__init } };
    pub static fetch_active_tbl: [u32; 15] = unsafe { { let mut __init: [u32; 15] = core::mem::zeroed();
__init[0] = (((65535 as i32)) as u32);
__init[1] = (((16 as i32)) as u32);
__init[2] = (((17 as i32)) as u32);
__init[3] = (((18 as i32)) as u32);
__init[4] = (((19 as i32)) as u32);
__init[5] = (((20 as i32)) as u32);
__init[6] = (((21 as i32)) as u32);
__init[7] = (((22 as i32)) as u32);
__init[8] = (((23 as i32)) as u32);
__init[9] = (0 as u32);
__init[10] = (((1 as i32)) as u32);
__init[11] = (((2 as i32)) as u32);
__init[12] = (((3 as i32)) as u32);
__init[13] = (((4 as i32)) as u32);
__init[14] = (((5 as i32)) as u32);
__init } };
    pub static pipe_active_tbl: [u32; 15] = unsafe { { let mut __init: [u32; 15] = core::mem::zeroed();
__init[0] = (((65535 as i32)) as u32);
__init[1] = (((16 as i32)) as u32);
__init[2] = (((17 as i32)) as u32);
__init[3] = (((18 as i32)) as u32);
__init[4] = (((19 as i32)) as u32);
__init[5] = (((20 as i32)) as u32);
__init[6] = (((21 as i32)) as u32);
__init[7] = (((22 as i32)) as u32);
__init[8] = (((23 as i32)) as u32);
__init[9] = (0 as u32);
__init[10] = (((1 as i32)) as u32);
__init[11] = (((2 as i32)) as u32);
__init[12] = (((3 as i32)) as u32);
__init[13] = (((4 as i32)) as u32);
__init[14] = (((5 as i32)) as u32);
__init } };
    pub static lm_active_tbl: [u32; 13] = unsafe { { let mut __init: [u32; 13] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (0 as u32);
__init[2] = (((1 as i32)) as u32);
__init[3] = (((2 as i32)) as u32);
__init[4] = (((3 as i32)) as u32);
__init[5] = (((4 as i32)) as u32);
__init[6] = (((5 as i32)) as u32);
__init[7] = (((6 as i32)) as u32);
__init[8] = (((7 as i32)) as u32);
__init } };
    pub static wb_flush_tbl: [u32; 5] = unsafe { { let mut __init: [u32; 5] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (0 as u32);
__init[2] = (((1 as i32)) as u32);
__init[3] = (((2 as i32)) as u32);
__init } };
    pub static intf_flush_tbl: [u32; 13] = unsafe { { let mut __init: [u32; 13] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (0 as u32);
__init[2] = (((1 as i32)) as u32);
__init[3] = (((2 as i32)) as u32);
__init[4] = (((3 as i32)) as u32);
__init[5] = (((4 as i32)) as u32);
__init[6] = (((5 as i32)) as u32);
__init[7] = (((6 as i32)) as u32);
__init[8] = (((7 as i32)) as u32);
__init[9] = (((8 as i32)) as u32);
__init[10] = (((9 as i32)) as u32);
__init[11] = (((10 as i32)) as u32);
__init[12] = (((11 as i32)) as u32);
__init } };
    pub static dsc_flush_tbl: [u32; 9] = unsafe { { let mut __init: [u32; 9] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (0 as u32);
__init[2] = (((1 as i32)) as u32);
__init[3] = (((2 as i32)) as u32);
__init[4] = (((3 as i32)) as u32);
__init[5] = (((4 as i32)) as u32);
__init[6] = (((5 as i32)) as u32);
__init[7] = (((6 as i32)) as u32);
__init[8] = (((7 as i32)) as u32);
__init } };
    pub static vdc_flush_tbl: [u32; 9] = unsafe { { let mut __init: [u32; 9] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (((16 as i32)) as u32);
__init[2] = (((17 as i32)) as u32);
__init } };
    pub static merge_3d_tbl: [u32; 7] = unsafe { { let mut __init: [u32; 7] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (0 as u32);
__init[2] = (((1 as i32)) as u32);
__init[3] = (((2 as i32)) as u32);
__init[4] = (((3 as i32)) as u32);
__init } };
    pub static cdm_flush_tbl: [u32; 3] = unsafe { { let mut __init: [u32; 3] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (0 as u32);
__init } };
    pub static cwb_flush_tbl: [u32; 7] = unsafe { { let mut __init: [u32; 7] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (0 as u32);
__init[2] = (((1 as i32)) as u32);
__init[3] = (((2 as i32)) as u32);
__init[4] = (((3 as i32)) as u32);
__init[5] = (((4 as i32)) as u32);
__init[6] = (((5 as i32)) as u32);
__init } };
    pub static dspp_sub_blk_flush_tbl: [u32; 23] = unsafe { { let mut __init: [u32; 23] = core::mem::zeroed();
__init[1] = (((2 as i32)) as u32);
__init[2] = (((4 as i32)) as u32);
__init[3] = (((5 as i32)) as u32);
__init[4] = (0 as u32);
__init[5] = (0 as u32);
__init[6] = (0 as u32);
__init[7] = (((3 as i32)) as u32);
__init[8] = (0 as u32);
__init[9] = (0 as u32);
__init[10] = (((1 as i32)) as u32);
__init[11] = (0 as u32);
__init[12] = (((7 as i32)) as u32);
__init[13] = (((8 as i32)) as u32);
__init[14] = (((9 as i32)) as u32);
__init[15] = (((10 as i32)) as u32);
__init[21] = (((11 as i32)) as u32);
__init[19] = (((12 as i32)) as u32);
__init[22] = (((13 as i32)) as u32);
__init[17] = (((31 as i32)) as u32);
__init } };
    pub static sspp_reg_cfg_tbl: [[ctl_sspp_stage_reg_map; 2]; 15] = unsafe { { let mut __init: [[ctl_sspp_stage_reg_map; 2]; 15] = core::mem::zeroed();
__init[0][0].ext = (0 as u32);
__init[0][0].start = (0 as u32);
__init[0][0].bits = (0 as u32);
__init[0][0].sec_bit_mask = (0 as u32);
__init[0][1].ext = (0 as u32);
__init[0][1].start = (0 as u32);
__init[0][1].bits = (0 as u32);
__init[0][1].sec_bit_mask = (0 as u32);
__init[1][0].ext = (0 as u32);
__init[1][0].start = (0 as u32);
__init[1][0].bits = (((3 as i32)) as u32);
__init[1][0].sec_bit_mask = (((1 as u64)) as u32);
__init[1][1].ext = (((3 as i32)) as u32);
__init[1][1].start = (0 as u32);
__init[1][1].bits = (((4 as i32)) as u32);
__init[1][1].sec_bit_mask = (0 as u32);
__init[2][0].ext = (0 as u32);
__init[2][0].start = (((3 as i32)) as u32);
__init[2][0].bits = (((3 as i32)) as u32);
__init[2][0].sec_bit_mask = (((4 as u64)) as u32);
__init[2][1].ext = (((3 as i32)) as u32);
__init[2][1].start = (((4 as i32)) as u32);
__init[2][1].bits = (((4 as i32)) as u32);
__init[2][1].sec_bit_mask = (0 as u32);
__init[3][0].ext = (0 as u32);
__init[3][0].start = (((6 as i32)) as u32);
__init[3][0].bits = (((3 as i32)) as u32);
__init[3][0].sec_bit_mask = (((16 as u64)) as u32);
__init[3][1].ext = (((3 as i32)) as u32);
__init[3][1].start = (((8 as i32)) as u32);
__init[3][1].bits = (((4 as i32)) as u32);
__init[3][1].sec_bit_mask = (0 as u32);
__init[4][0].ext = (0 as u32);
__init[4][0].start = (((26 as i32)) as u32);
__init[4][0].bits = (((3 as i32)) as u32);
__init[4][0].sec_bit_mask = (((64 as u64)) as u32);
__init[4][1].ext = (((3 as i32)) as u32);
__init[4][1].start = (((12 as i32)) as u32);
__init[4][1].bits = (((4 as i32)) as u32);
__init[4][1].sec_bit_mask = (0 as u32);
__init[9][0].ext = (0 as u32);
__init[9][0].start = (((18 as i32)) as u32);
__init[9][0].bits = (((3 as i32)) as u32);
__init[9][0].sec_bit_mask = (((65536 as u64)) as u32);
__init[9][1].ext = (((2 as i32)) as u32);
__init[9][1].start = (((8 as i32)) as u32);
__init[9][1].bits = (((4 as i32)) as u32);
__init[9][1].sec_bit_mask = (0 as u32);
__init[10][0].ext = (0 as u32);
__init[10][0].start = (((21 as i32)) as u32);
__init[10][0].bits = (((3 as i32)) as u32);
__init[10][0].sec_bit_mask = (((262144 as u64)) as u32);
__init[10][1].ext = (((2 as i32)) as u32);
__init[10][1].start = (((12 as i32)) as u32);
__init[10][1].bits = (((4 as i32)) as u32);
__init[10][1].sec_bit_mask = (0 as u32);
__init[11][0].ext = (((2 as i32)) as u32);
__init[11][0].start = (0 as u32);
__init[11][0].bits = (((4 as i32)) as u32);
__init[11][0].sec_bit_mask = (0 as u32);
__init[11][1].ext = (((2 as i32)) as u32);
__init[11][1].start = (((16 as i32)) as u32);
__init[11][1].bits = (((4 as i32)) as u32);
__init[11][1].sec_bit_mask = (0 as u32);
__init[12][0].ext = (((2 as i32)) as u32);
__init[12][0].start = (((4 as i32)) as u32);
__init[12][0].bits = (((4 as i32)) as u32);
__init[12][0].sec_bit_mask = (0 as u32);
__init[12][1].ext = (((2 as i32)) as u32);
__init[12][1].start = (((20 as i32)) as u32);
__init[12][1].bits = (((4 as i32)) as u32);
__init[12][1].sec_bit_mask = (0 as u32);
__init[13][0].ext = (((4 as i32)) as u32);
__init[13][0].start = (0 as u32);
__init[13][0].bits = (((4 as i32)) as u32);
__init[13][0].sec_bit_mask = (0 as u32);
__init[13][1].ext = (((4 as i32)) as u32);
__init[13][1].start = (((8 as i32)) as u32);
__init[13][1].bits = (((4 as i32)) as u32);
__init[13][1].sec_bit_mask = (0 as u32);
__init[14][0].ext = (((4 as i32)) as u32);
__init[14][0].start = (((4 as i32)) as u32);
__init[14][0].bits = (((4 as i32)) as u32);
__init[14][0].sec_bit_mask = (0 as u32);
__init[14][1].ext = (((4 as i32)) as u32);
__init[14][1].start = (((12 as i32)) as u32);
__init[14][1].bits = (((4 as i32)) as u32);
__init[14][1].sec_bit_mask = (0 as u32);
__init } };
    pub static ctl_hw_flush_cfg_tbl_v1: [ctl_hw_flush_cfg; 8] = unsafe { { let mut __init: [ctl_hw_flush_cfg; 8] = core::mem::zeroed();
__init[0].blk_max = (((5 as i32)) as u32);
__init[0].flush_reg = (((264 as i32)) as u32);
__init[0].flush_idx = (((16 as i32)) as u32);
__init[0].flush_mask_idx = (0 as u32);
__init[0].flush_tbl = (((&raw const (wb_flush_tbl))) as *const u32);
__init[1].blk_max = (((9 as i32)) as u32);
__init[1].flush_reg = (((260 as i32)) as u32);
__init[1].flush_idx = (((22 as i32)) as u32);
__init[1].flush_mask_idx = (((1 as i32)) as u32);
__init[1].flush_tbl = (((&raw const (dsc_flush_tbl))) as *const u32);
__init[2].blk_max = (((3 as i32)) as u32);
__init[2].flush_reg = (0 as u32);
__init[2].flush_idx = (((22 as i32)) as u32);
__init[2].flush_mask_idx = (((1 as i32)) as u32);
__init[2].flush_tbl = (((&raw const (vdc_flush_tbl))) as *const u32);
__init[3].blk_max = (((7 as i32)) as u32);
__init[3].flush_reg = (((256 as i32)) as u32);
__init[3].flush_idx = (((23 as i32)) as u32);
__init[3].flush_mask_idx = (((3 as i32)) as u32);
__init[3].flush_tbl = (((&raw const (merge_3d_tbl))) as *const u32);
__init[4].blk_max = (((3 as i32)) as u32);
__init[4].flush_reg = (((276 as i32)) as u32);
__init[4].flush_idx = (((26 as i32)) as u32);
__init[4].flush_mask_idx = (((4 as i32)) as u32);
__init[4].flush_tbl = (((&raw const (cdm_flush_tbl))) as *const u32);
__init[5].blk_max = (((7 as i32)) as u32);
__init[5].flush_reg = (((268 as i32)) as u32);
__init[5].flush_idx = (((28 as i32)) as u32);
__init[5].flush_mask_idx = (((5 as i32)) as u32);
__init[5].flush_tbl = (((&raw const (cwb_flush_tbl))) as *const u32);
__init[6].blk_max = (((13 as i32)) as u32);
__init[6].flush_reg = (((296 as i32)) as u32);
__init[6].flush_idx = (((30 as i32)) as u32);
__init[6].flush_mask_idx = (((6 as i32)) as u32);
__init[6].flush_tbl = (((&raw const (intf_flush_tbl))) as *const u32);
__init[7].blk_max = (((13 as i32)) as u32);
__init[7].flush_reg = (((272 as i32)) as u32);
__init[7].flush_idx = (((31 as i32)) as u32);
__init[7].flush_mask_idx = (((7 as i32)) as u32);
__init[7].flush_tbl = (((&raw const (intf_flush_tbl))) as *const u32);
__init } };
}
use __globals::sspp_tbl;
use __globals::mixer_tbl;
use __globals::dspp_tbl;
use __globals::dspp_pav_tbl;
use __globals::cdm_tbl;
use __globals::wb_tbl;
use __globals::intf_tbl;
use __globals::fetch_active_tbl;
use __globals::pipe_active_tbl;
use __globals::lm_active_tbl;
use __globals::wb_flush_tbl;
use __globals::intf_flush_tbl;
use __globals::dsc_flush_tbl;
use __globals::vdc_flush_tbl;
use __globals::merge_3d_tbl;
use __globals::cdm_flush_tbl;
use __globals::cwb_flush_tbl;
use __globals::dspp_sub_blk_flush_tbl;
use __globals::sspp_reg_cfg_tbl;
use __globals::ctl_hw_flush_cfg_tbl_v1;

// source line 314
unsafe extern "C" fn _ctl_offset(mut ctl: u32, mut m: *mut sde_mdss_cfg, mut addr: *mut core::ffi::c_void, mut b: *mut sde_hw_blk_reg_map, mut ctl_hyp_b: *mut sde_hw_blk_reg_map) -> *mut sde_ctl_cfg {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(m)).ctl_count))) { break '__kf_loop_1; }
            if ((ctl) == (((*((((&raw mut (*(m)).ctl)) as *mut sde_ctl_cfg)).wrapping_offset((i) as isize))).id)) {
                (*(b)).base_off = addr;
                (*(b)).blk_off = ((*((((&raw mut (*(m)).ctl)) as *mut sde_ctl_cfg)).wrapping_offset((i) as isize))).base;
                (*(b)).length = ((*((((&raw mut (*(m)).ctl)) as *mut sde_ctl_cfg)).wrapping_offset((i) as isize))).len;
                (*(b)).hw_rev = (*(m)).hw_rev;
                (*(b)).log_mask = (((32 as i32)) as u32);
                if (((*(m)).ctl_hyp).base) != 0 {
                    (*(ctl_hyp_b)).base_off = addr;
                    (*(ctl_hyp_b)).blk_off = ((*(m)).ctl_hyp).base;
                    (*(ctl_hyp_b)).length = ((*(m)).ctl_hyp).len;
                    (*(ctl_hyp_b)).hw_rev = (*(m)).hw_rev;
                    (*(ctl_hyp_b)).log_mask = (((32 as i32)) as u32);
                }
                return (((((((&raw mut (*(m)).ctl)) as *mut sde_ctl_cfg)).wrapping_offset((i) as isize))) as *mut sde_ctl_cfg);
            }
        }
    }
    return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_ctl_cfg);
}

// source line 343
unsafe extern "C" fn _mixer_stages(mut mixer: *const sde_lm_cfg, mut count: i32, mut lm: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut stages: i32 = ((22 as i32)).wrapping_neg();
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (count))) { break '__kf_loop_1; }
            if ((lm) == (((*(mixer).wrapping_offset((i) as isize))).id)) {
                stages = (((*(((*(mixer).wrapping_offset((i) as isize))).sblk)).maxblendstages) as i32);
                break '__kf_loop_1;
            }
        }
    }
    return stages;
}

// source line 359
#[inline(always)]
unsafe extern "C" fn _is_dspp_flush_pending(mut ctx: *mut sde_hw_ctl) -> bool {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            if ((*((((&raw mut ((*(ctx)).flush).pending_dspp_flush_masks)) as *mut u32)).wrapping_offset((i) as isize))) != 0 {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 371
#[inline(always)]
unsafe extern "C" fn sde_hw_ctl_update_input_fence(mut ctx: *mut sde_hw_ctl, mut client_id: u32, mut signal_id: u32) {
    let mut val: u32 = ((((client_id) << (((16 as i32)) as u32))) | ((((((65535 as i32)) as u32)) & (signal_id))));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((600 as i32)) as u32), val, ((b"CTL_INPUT_FENCE_ID\0".as_ptr()) as *const u8));
}

// source line 379
#[inline(always)]
unsafe extern "C" fn sde_hw_ctl_update_output_fence(mut ctx: *mut sde_hw_ctl, mut client_id: u32, mut signal_id: u32) {
    let mut val: u32 = ((((client_id) << (((16 as i32)) as u32))) | ((((((65535 as i32)) as u32)) & (signal_id))));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((608 as i32)) as u32), val, ((b"CTL_OUTPUT_FENCE_ID\0".as_ptr()) as *const u8));
}

// source line 387
#[inline(always)]
unsafe extern "C" fn sde_hw_ctl_get_hw_fence_status(mut ctx: *mut sde_hw_ctl) -> i32 {
    return sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((632 as i32)) as u32));
}

// source line 392
#[inline(always)]
unsafe extern "C" fn sde_hw_ctl_trigger_output_fence(mut ctx: *mut sde_hw_ctl, mut trigger_sel: u32) {
    let mut val: u32 = ((((((trigger_sel) & ((((15 as i32)) as u32)))) << (((4 as i32)) as u32))) | ((((1 as i32)) as u32)));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((604 as i32)) as u32), val, ((b"CTL_OUTPUT_FENCE_CTRL\0".as_ptr()) as *const u8));
}

// source line 399
#[inline(always)]
unsafe extern "C" fn sde_hw_ctl_output_fence_dir_wr_init(mut ctx: *mut sde_hw_ctl, mut addr: *mut u32, mut size: u32, mut mask: u32) {
    let mut ptr_val: u64 = ((addr) as u64);
    let mut attr: u32 = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((652 as i32)) as u32))) as u32);
    { let __old = attr; let __nv = (__old & ((((!((112 as i32)))) as u32))); attr = __nv; __nv };
    { let __old = attr; let __nv = (__old | (((((size) & ((((7 as i32)) as u32)))) << (((4 as i32)) as u32)))); attr = __nv; __nv };
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((652 as i32)) as u32), attr, ((b"CTL_OUTPUT_FENCE_DIR_ATTR\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((648 as i32)) as u32), mask, ((b"CTL_OUTPUT_FENCE_DIR_MASK\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((640 as i32)) as u32), ((ptr_val) as u32), ((b"CTL_OUTPUT_FENCE_DIR_ADDR\0".as_ptr()) as *const u8));
}

// source line 413
#[inline(always)]
unsafe extern "C" fn sde_hw_ctl_output_fence_dir_wr_data(mut ctx: *mut sde_hw_ctl, mut data: u32) {
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((644 as i32)) as u32), data, ((b"CTL_OUTPUT_FENCE_DIR_DATA\0".as_ptr()) as *const u8));
}

// source line 418
#[inline(always)]
unsafe extern "C" fn sde_hw_ctl_hw_fence_ctrl(mut ctx: *mut sde_hw_ctl, mut sw_override_set: bool, mut sw_override_clear: bool, mut mode: u32, mut sw_avr_set: bool, mut sw_arp_set: bool) {
    let mut val: u32 = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((592 as i32)) as u32))) as u32);
    { let __old = val; let __nv = (__old | ((((((if (((sw_override_set) as i32)) != 0 { (32 as u64) } else { (0 as u64) })) | ((if (((sw_override_clear) as i32)) != 0 { (16 as u64) } else { (0 as u64) })))) as u32))); val = __nv; __nv };
    if (!((mode) != 0)) {
        { let __old = val; let __nv = (__old & ((((!((1 as u64)))) as u32))); val = __nv; __nv };
        if (!(sw_avr_set)) {
            { let __old = val; let __nv = (__old & ((((!((256 as u64)))) as u32))); val = __nv; __nv };
        }
        if (!(sw_arp_set)) {
            { let __old = val; let __nv = (__old & ((((!((512 as u64)))) as u32))); val = __nv; __nv };
        }
    } else {
        { let __old = val; let __nv = (__old | ((((1 as u64)) as u32))); val = __nv; __nv };
        if sw_avr_set {
            { let __old = val; let __nv = (__old | ((((256 as u64)) as u32))); val = __nv; __nv };
        }
        if sw_arp_set {
            { let __old = val; let __nv = (__old | ((((512 as u64)) as u32))); val = __nv; __nv };
        }
    }
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((592 as i32)) as u32), val, ((b"CTL_HW_FENCE_CTRL\0".as_ptr()) as *const u8));
}

// source line 442
#[inline(always)]
unsafe extern "C" fn sde_hw_ctl_trigger_sw_override(mut ctx: *mut sde_hw_ctl) {
    sde_hw_ctl_update_input_fence(ctx, (0 as u32), (0 as u32));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((596 as i32)) as u32), (((1 as i32)) as u32), ((b"CTL_FENCE_READY_SW_OVERRIDE\0".as_ptr()) as *const u8));
}

// source line 450
#[inline(always)]
unsafe extern "C" fn sde_hw_ctl_trigger_output_fence_override(mut ctx: *mut sde_hw_ctl) {
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((636 as i32)) as u32), (((1 as i32)) as u32), ((b"CTL_OUTPUT_FENCE_SW_OVERRIDE\0".as_ptr()) as *const u8));
}

// source line 455
#[inline(always)]
unsafe extern "C" fn sde_hw_ctl_fence_timestamp_ctrl(mut ctx: *mut sde_hw_ctl, mut enable: bool, mut clear: bool) {
    let mut val: u32 = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((612 as i32)) as u32))) as u32);
    if enable {
        { let __old = val; let __nv = (__old | ((((1 as u64)) as u32))); val = __nv; __nv };
    } else {
        { let __old = val; let __nv = (__old & ((((!((1 as u64)))) as u32))); val = __nv; __nv };
    }
    if clear {
        { let __old = val; let __nv = (__old | ((((2 as u64)) as u32))); val = __nv; __nv };
    } else {
        { let __old = val; let __nv = (__old & ((((!((2 as u64)))) as u32))); val = __nv; __nv };
    }
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((612 as i32)) as u32), val, ((b"CTL_TIMESTAMP_CTRL\0".as_ptr()) as *const u8));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 473
#[inline(always)]
unsafe extern "C" fn sde_hw_ctl_output_fence_timestamps(mut ctx: *mut sde_hw_ctl, mut val_start: *mut u64, mut val_end: *mut u64) -> i32 {
    let mut start_l: u32 = 0 as u32;
    let mut start_h: u32 = 0 as u32;
    let mut end_l: u32 = 0 as u32;
    let mut end_h: u32 = 0 as u32;
    if (((((!(!(ctx).is_null()))) || ((((IS_ERR_OR_NULL(((val_start) as *const core::ffi::c_void))) as i32)) != 0))) || ((((IS_ERR_OR_NULL(((val_end) as *const core::ffi::c_void))) as i32)) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    start_l = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((616 as i32)) as u32))) as u32);
    start_h = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((620 as i32)) as u32))) as u32);
    (*(val_start)) = ((((((start_h) as u64)) << (((32 as i32)) as u32))) | (((start_l) as u64)));
    end_l = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((624 as i32)) as u32))) as u32);
    end_h = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((628 as i32)) as u32))) as u32);
    (*(val_end)) = ((((((end_h) as u64)) << (((32 as i32)) as u32))) | (((end_l) as u64)));
    sde_hw_ctl_fence_timestamp_ctrl(ctx, ((0 as i32)) != 0, ((1 as i32)) != 0);
    return (0 as i32);
}

// source line 495
#[inline(always)]
unsafe extern "C" fn sde_hw_ctl_trigger_start(mut ctx: *mut sde_hw_ctl) -> i32 {
    if (!(!(ctx).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((28 as i32)) as u32), (((1 as i32)) as u32), ((b"CTL_START\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 504
#[inline(always)]
unsafe extern "C" fn sde_hw_ctl_get_start_state(mut ctx: *mut sde_hw_ctl) -> i32 {
    if (!(!(ctx).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    return sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((28 as i32)) as u32));
}

// source line 512
#[inline(always)]
unsafe extern "C" fn sde_hw_ctl_trigger_pending(mut ctx: *mut sde_hw_ctl) -> i32 {
    if (!(!(ctx).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((208 as i32)) as u32), (((1 as i32)) as u32), ((b"CTL_PREPARE\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 521
#[inline(always)]
unsafe extern "C" fn sde_hw_ctl_clear_flush_mask(mut ctx: *mut sde_hw_ctl, mut clear: bool) -> i32 {
    if (!(!(ctx).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((144 as i32)) as u32), (if (((clear) as i32)) != 0 { (4294967295 as u32) } else { (0 as u32) }), ((b"CTL_FLUSH_MASK\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 530
#[inline(always)]
unsafe extern "C" fn sde_hw_ctl_clear_pending_flush(mut ctx: *mut sde_hw_ctl) -> i32 {
    if (!(!(ctx).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    memset((((((&raw mut (*(ctx)).flush)) as *mut sde_ctl_flush_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
    return (0 as i32);
}

// source line 539
#[inline(always)]
unsafe extern "C" fn sde_hw_ctl_update_pending_flush(mut ctx: *mut sde_hw_ctl, mut cfg: *mut sde_ctl_flush_cfg) -> i32 {
    if (((!(!(ctx).is_null()))) || ((!(!(cfg).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    { let __lp = ((&raw mut ((*(ctx)).flush).pending_flush_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((*(cfg)).pending_flush_mask)); *__lp = __nv; __nv };
    return (0 as i32);
}

// source line 549
unsafe extern "C" fn sde_hw_ctl_get_pending_flush(mut ctx: *mut sde_hw_ctl, mut cfg: *mut sde_ctl_flush_cfg) -> i32 {
    if (((!(!(ctx).is_null()))) || ((!(!(cfg).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    memcpy(((cfg) as *mut core::ffi::c_void), (((((&raw mut (*(ctx)).flush)) as *mut sde_ctl_flush_cfg)) as *const core::ffi::c_void), (64u64));
    return (0 as i32);
}

// source line 559
#[inline(always)]
unsafe extern "C" fn sde_hw_ctl_trigger_flush(mut ctx: *mut sde_hw_ctl) -> i32 {
    if (!(!(ctx).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((24 as i32)) as u32), ((*(ctx)).flush).pending_flush_mask, ((b"CTL_FLUSH\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 569
#[inline(always)]
unsafe extern "C" fn sde_hw_ctl_get_flush_register(mut ctx: *mut sde_hw_ctl) -> u32 {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut rot_op_mode: u32 = 0 as u32;
    if (!(!(ctx).is_null())) {
        return (0 as u32);
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    rot_op_mode = ((((sde_reg_read(c, (((192 as i32)) as u32))) & ((3 as i32)))) as u32);
    if ((rot_op_mode) == ((0 as u32))) {
        return ((((((sde_reg_read(c, (((24 as i32)) as u32))) as u64)) & ((!((134217728 as u64)))))) as u32);
    }
    return ((sde_reg_read(c, (((24 as i32)) as u32))) as u32);
}

// source line 587
#[inline(always)]
unsafe extern "C" fn sde_hw_ctl_uidle_enable(mut ctx: *mut sde_hw_ctl, mut enable: bool) {
    let mut val: u32 = 0 as u32;
    if (!(!(ctx).is_null())) {
        return;
    }
    val = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((312 as i32)) as u32))) as u32);
    val = ((((((((val) as u64)) & ((!((1 as u64)))))) | ((if (((enable) as i32)) != 0 { (1 as u64) } else { (0 as u64) })))) as u32);
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((312 as i32)) as u32), val, ((b"CTL_UIDLE_ACTIVE\0".as_ptr()) as *const u8));
}

// source line 601
#[inline(always)]
unsafe extern "C" fn sde_hw_ctl_update_bitmask_sspp(mut ctx: *mut sde_hw_ctl, mut sspp: u32, mut enable: bool) -> i32 {
    if (!(!(ctx).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(((sspp) > ((0 as u32)))))) || ((!(((sspp) < ((((15 as i32)) as u32))))))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Unsupported pipe %d\n\0".as_ptr()) as *const u8), ((b"sde_hw_ctl_update_bitmask_sspp\0".as_ptr()) as *const u8), (609 as i32), sspp) };
        return ((22 as i32)).wrapping_neg();
    }
    ((*(ctx)).flush).pending_flush_mask = (((if (((enable) as i32)) != 0 { ((((((*(ctx)).flush).pending_flush_mask) as u64)) | ((((1 as u64)) << (((*((((&raw const (sspp_tbl))) as *const u32)).wrapping_offset((sspp) as isize))) as u32)))) } else { ((((((*(ctx)).flush).pending_flush_mask) as u64)) & ((!((((1 as u64)) << (((*((((&raw const (sspp_tbl))) as *const u32)).wrapping_offset((sspp) as isize))) as u32)))))) })) as u32);
    return (0 as i32);
}

// source line 617
#[inline(always)]
unsafe extern "C" fn sde_hw_ctl_update_bitmask_mixer(mut ctx: *mut sde_hw_ctl, mut lm: u32, mut enable: bool) -> i32 {
    if (!(!(ctx).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(((lm) > ((0 as u32)))))) || ((!(((lm) < ((((13 as i32)) as u32))))))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Unsupported mixer %d\n\0".as_ptr()) as *const u8), ((b"sde_hw_ctl_update_bitmask_mixer\0".as_ptr()) as *const u8), (625 as i32), lm) };
        return ((22 as i32)).wrapping_neg();
    }
    ((*(ctx)).flush).pending_flush_mask = (((if (((enable) as i32)) != 0 { ((((((*(ctx)).flush).pending_flush_mask) as u64)) | ((((1 as u64)) << (((*((((&raw const (mixer_tbl))) as *const u32)).wrapping_offset((lm) as isize))) as u32)))) } else { ((((((*(ctx)).flush).pending_flush_mask) as u64)) & ((!((((1 as u64)) << (((*((((&raw const (mixer_tbl))) as *const u32)).wrapping_offset((lm) as isize))) as u32)))))) })) as u32);
    { let __lp = ((&raw mut ((*(ctx)).flush).pending_flush_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((131072 as u64)) as u32))); *__lp = __nv; __nv };
    return (0 as i32);
}

// source line 635
#[inline(always)]
unsafe extern "C" fn sde_hw_ctl_update_bitmask_dspp(mut ctx: *mut sde_hw_ctl, mut dspp: u32, mut enable: bool) -> i32 {
    if (!(!(ctx).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(((dspp) > ((0 as u32)))))) || ((!(((dspp) < ((((5 as i32)) as u32))))))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Unsupported dspp %d\n\0".as_ptr()) as *const u8), ((b"sde_hw_ctl_update_bitmask_dspp\0".as_ptr()) as *const u8), (643 as i32), dspp) };
        return ((22 as i32)).wrapping_neg();
    }
    ((*(ctx)).flush).pending_flush_mask = (((if (((enable) as i32)) != 0 { ((((((*(ctx)).flush).pending_flush_mask) as u64)) | ((((1 as u64)) << (((*((((&raw const (dspp_tbl))) as *const u32)).wrapping_offset((dspp) as isize))) as u32)))) } else { ((((((*(ctx)).flush).pending_flush_mask) as u64)) & ((!((((1 as u64)) << (((*((((&raw const (dspp_tbl))) as *const u32)).wrapping_offset((dspp) as isize))) as u32)))))) })) as u32);
    return (0 as i32);
}

// source line 651
#[inline(always)]
unsafe extern "C" fn sde_hw_ctl_update_bitmask_dspp_pavlut(mut ctx: *mut sde_hw_ctl, mut dspp: u32, mut enable: bool) -> i32 {
    if (!(!(ctx).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(((dspp) > ((0 as u32)))))) || ((!(((dspp) < ((((5 as i32)) as u32))))))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Unsupported dspp %d\n\0".as_ptr()) as *const u8), ((b"sde_hw_ctl_update_bitmask_dspp_pavlut\0".as_ptr()) as *const u8), (658 as i32), dspp) };
        return ((22 as i32)).wrapping_neg();
    }
    ((*(ctx)).flush).pending_flush_mask = (((if (((enable) as i32)) != 0 { ((((((*(ctx)).flush).pending_flush_mask) as u64)) | ((((1 as u64)) << (((*((((&raw const (dspp_pav_tbl))) as *const u32)).wrapping_offset((dspp) as isize))) as u32)))) } else { ((((((*(ctx)).flush).pending_flush_mask) as u64)) & ((!((((1 as u64)) << (((*((((&raw const (dspp_pav_tbl))) as *const u32)).wrapping_offset((dspp) as isize))) as u32)))))) })) as u32);
    return (0 as i32);
}

// source line 666
#[inline(always)]
unsafe extern "C" fn sde_hw_ctl_update_bitmask_cdm(mut ctx: *mut sde_hw_ctl, mut cdm: u32, mut enable: bool) -> i32 {
    if (!(!(ctx).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((((!(((cdm) > ((0 as u32)))))) || ((!(((cdm) < ((((3 as i32)) as u32)))))))) || (((cdm) == ((((2 as i32)) as u32))))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Unsupported cdm %d\n\0".as_ptr()) as *const u8), ((b"sde_hw_ctl_update_bitmask_cdm\0".as_ptr()) as *const u8), (674 as i32), cdm) };
        return ((22 as i32)).wrapping_neg();
    }
    ((*(ctx)).flush).pending_flush_mask = (((if (((enable) as i32)) != 0 { ((((((*(ctx)).flush).pending_flush_mask) as u64)) | ((((1 as u64)) << (((*((((&raw const (cdm_tbl))) as *const u32)).wrapping_offset((cdm) as isize))) as u32)))) } else { ((((((*(ctx)).flush).pending_flush_mask) as u64)) & ((!((((1 as u64)) << (((*((((&raw const (cdm_tbl))) as *const u32)).wrapping_offset((cdm) as isize))) as u32)))))) })) as u32);
    return (0 as i32);
}

// source line 682
#[inline(always)]
unsafe extern "C" fn sde_hw_ctl_update_bitmask_wb(mut ctx: *mut sde_hw_ctl, mut wb: u32, mut enable: bool) -> i32 {
    if (!(!(ctx).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((!(((wb) > ((0 as u32)))))) || ((!(((wb) < ((((5 as i32)) as u32)))))))) || (((wb) == ((((1 as i32)) as u32)))))) || (((wb) == ((((2 as i32)) as u32))))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Unsupported wb %d\n\0".as_ptr()) as *const u8), ((b"sde_hw_ctl_update_bitmask_wb\0".as_ptr()) as *const u8), (690 as i32), wb) };
        return ((22 as i32)).wrapping_neg();
    }
    ((*(ctx)).flush).pending_flush_mask = (((if (((enable) as i32)) != 0 { ((((((*(ctx)).flush).pending_flush_mask) as u64)) | ((((1 as u64)) << (((*((((&raw const (wb_tbl))) as *const u32)).wrapping_offset((wb) as isize))) as u32)))) } else { ((((((*(ctx)).flush).pending_flush_mask) as u64)) & ((!((((1 as u64)) << (((*((((&raw const (wb_tbl))) as *const u32)).wrapping_offset((wb) as isize))) as u32)))))) })) as u32);
    return (0 as i32);
}

// source line 698
#[inline(always)]
unsafe extern "C" fn sde_hw_ctl_update_bitmask_intf(mut ctx: *mut sde_hw_ctl, mut intf: u32, mut enable: bool) -> i32 {
    if (!(!(ctx).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((((!(((intf) > ((0 as u32)))))) || ((!(((intf) < ((((13 as i32)) as u32)))))))) || (((intf) > ((((5 as i32)) as u32))))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Unsupported intf %d\n\0".as_ptr()) as *const u8), ((b"sde_hw_ctl_update_bitmask_intf\0".as_ptr()) as *const u8), (705 as i32), intf) };
        return ((22 as i32)).wrapping_neg();
    }
    ((*(ctx)).flush).pending_flush_mask = (((if (((enable) as i32)) != 0 { ((((((*(ctx)).flush).pending_flush_mask) as u64)) | ((((1 as u64)) << (((*((((&raw const (intf_tbl))) as *const u32)).wrapping_offset((intf) as isize))) as u32)))) } else { ((((((*(ctx)).flush).pending_flush_mask) as u64)) & ((!((((1 as u64)) << (((*((((&raw const (intf_tbl))) as *const u32)).wrapping_offset((intf) as isize))) as u32)))))) })) as u32);
    return (0 as i32);
}

// source line 713
#[inline(always)]
unsafe extern "C" fn sde_hw_ctl_update_bitmask(mut ctx: *mut sde_hw_ctl, mut r#type: u32, mut blk_idx: u32, mut enable: bool) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!(!(ctx).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    match ((r#type) as i128) {
        4 => '__kf_sw_1: {
            ret = sde_hw_ctl_update_bitmask_cdm(ctx, blk_idx, enable);
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            ret = sde_hw_ctl_update_bitmask_wb(ctx, blk_idx, enable);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            ret = sde_hw_ctl_update_bitmask_intf(ctx, blk_idx, enable);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 738
#[inline(always)]
unsafe extern "C" fn sde_hw_ctl_update_bitmask_v1(mut ctx: *mut sde_hw_ctl, mut r#type: u32, mut blk_idx: u32, mut enable: bool) -> i32 {
    let mut cfg: *const ctl_hw_flush_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *const ctl_hw_flush_cfg);
    if (((!(!(ctx).is_null()))) || ((!(((r#type) < ((((8 as i32)) as u32))))))) {
        return ((22 as i32)).wrapping_neg();
    }
    cfg = (((((((&raw const (ctl_hw_flush_cfg_tbl_v1))) as *const ctl_hw_flush_cfg)).wrapping_offset((r#type) as isize))) as *const ctl_hw_flush_cfg);
    if ((((blk_idx) <= ((0 as u32)))) || (((blk_idx) >= ((*(cfg)).blk_max)))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Unsupported hw idx, type:%d, blk_idx:%d, blk_max:%d\0".as_ptr()) as *const u8), ((b"sde_hw_ctl_update_bitmask_v1\0".as_ptr()) as *const u8), (750 as i32), r#type, blk_idx, (*(cfg)).blk_max) };
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut ((*(ctx)).flush).pending_hw_flush_mask)) as *mut u32)).wrapping_offset(((*(cfg)).flush_mask_idx) as isize)) = (((if (((enable) as i32)) != 0 { (((((*((((&raw mut ((*(ctx)).flush).pending_hw_flush_mask)) as *mut u32)).wrapping_offset(((*(cfg)).flush_mask_idx) as isize))) as u64)) | ((((1 as u64)) << (((*((*(cfg)).flush_tbl).wrapping_offset((blk_idx) as isize))) as u32)))) } else { (((((*((((&raw mut ((*(ctx)).flush).pending_hw_flush_mask)) as *mut u32)).wrapping_offset(((*(cfg)).flush_mask_idx) as isize))) as u64)) & ((!((((1 as u64)) << (((*((*(cfg)).flush_tbl).wrapping_offset((blk_idx) as isize))) as u32)))))) })) as u32);
    if ((*((((&raw mut ((*(ctx)).flush).pending_hw_flush_mask)) as *mut u32)).wrapping_offset(((*(cfg)).flush_mask_idx) as isize))) != 0 {
        ((*(ctx)).flush).pending_flush_mask = ((((((((*(ctx)).flush).pending_flush_mask) as u64)) | ((((1 as u64)) << (((*(cfg)).flush_idx) as u32))))) as u32);
    } else {
        ((*(ctx)).flush).pending_flush_mask = ((((((((*(ctx)).flush).pending_flush_mask) as u64)) & ((!((((1 as u64)) << (((*(cfg)).flush_idx) as u32))))))) as u32);
    }
    return (0 as i32);
}

// source line 764
#[inline(always)]
unsafe extern "C" fn sde_hw_ctl_bitmask_has_bit_v1(mut ctx: *mut sde_hw_ctl, mut r#type: u32, mut blk_idx: u32) -> bool {
    let mut cfg: *const ctl_hw_flush_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *const ctl_hw_flush_cfg);
    if (((!(!(ctx).is_null()))) || ((!(((r#type) < ((((8 as i32)) as u32))))))) {
        return ((0 as i32)) != 0;
    }
    cfg = (((((((&raw const (ctl_hw_flush_cfg_tbl_v1))) as *const ctl_hw_flush_cfg)).wrapping_offset((r#type) as isize))) as *const ctl_hw_flush_cfg);
    if ((((blk_idx) <= ((0 as u32)))) || (((blk_idx) >= ((*(cfg)).blk_max)))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Unsupported hw idx, type:%d, blk_idx:%d, blk_max:%d\0".as_ptr()) as *const u8), ((b"sde_hw_ctl_bitmask_has_bit_v1\0".as_ptr()) as *const u8), (776 as i32), r#type, blk_idx, (*(cfg)).blk_max) };
        return ((0 as i32)) != 0;
    }
    return (((((((*(ctx)).flush).pending_flush_mask) as u64)) & ((((1 as u64)) << (((*(cfg)).flush_idx) as u32))))) != 0;
}

// source line 783
#[inline(always)]
unsafe extern "C" fn sde_hw_ctl_update_dnsc_blur_bitmask(mut ctx: *mut sde_hw_ctl, mut blk_idx: u32, mut enable: bool) {
    if enable {
        { let __lp = ((((((&raw mut ((*(ctx)).flush).pending_hw_flush_mask)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << ((((((blk_idx).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) as u32))) as u32))); *__lp = __nv; __nv };
    } else {
        { let __lp = ((((((&raw mut ((*(ctx)).flush).pending_hw_flush_mask)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((((1 as u64)) << ((((((blk_idx).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) as u32))))) as u32))); *__lp = __nv; __nv };
    }
}

// source line 794
#[inline(always)]
unsafe extern "C" fn sde_hw_ctl_update_pending_flush_v1(mut ctx: *mut sde_hw_ctl, mut cfg: *mut sde_ctl_flush_cfg) -> i32 {
    let mut i: i32 = (0 as i32);
    if (((!(!(ctx).is_null()))) || ((!(!(cfg).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            { let __lp = ((((((&raw mut ((*(ctx)).flush).pending_hw_flush_mask)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((*((((&raw mut (*(cfg)).pending_hw_flush_mask)) as *mut u32)).wrapping_offset((i) as isize)))); *__lp = __nv; __nv };
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_2; }
            { let __lp = ((((((&raw mut ((*(ctx)).flush).pending_dspp_flush_masks)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((*((((&raw mut (*(cfg)).pending_dspp_flush_masks)) as *mut u32)).wrapping_offset((i) as isize)))); *__lp = __nv; __nv };
        }
    }
    { let __lp = ((&raw mut ((*(ctx)).flush).pending_flush_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((*(cfg)).pending_flush_mask)); *__lp = __nv; __nv };
    return (0 as i32);
}

// source line 816
#[inline(always)]
unsafe extern "C" fn sde_hw_ctl_update_bitmask_dspp_subblk(mut ctx: *mut sde_hw_ctl, mut dspp: u32, mut sub_blk: u32, mut enable: bool) -> i32 {
    if (((((((((!(!(ctx).is_null()))) || (((dspp) < ((((1 as i32)) as u32)))))) || (((dspp) >= ((((5 as i32)) as u32)))))) || (((sub_blk) < ((((1 as i32)) as u32)))))) || (((sub_blk) >= ((((23 as i32)) as u32))))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid args - ctx %s, dspp %d sub_block %d\n\0".as_ptr()) as *const u8), ((b"sde_hw_ctl_update_bitmask_dspp_subblk\0".as_ptr()) as *const u8), (822 as i32), (if !(ctx).is_null() { ((b"valid\0".as_ptr()) as *mut u8) } else { ((b"invalid\0".as_ptr()) as *mut u8) }), dspp, sub_blk) };
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut ((*(ctx)).flush).pending_dspp_flush_masks)) as *mut u32)).wrapping_offset((((dspp).wrapping_sub((((1 as i32)) as u32)))) as isize)) = (((if (((enable) as i32)) != 0 { (((((*((((&raw mut ((*(ctx)).flush).pending_dspp_flush_masks)) as *mut u32)).wrapping_offset((((dspp).wrapping_sub((((1 as i32)) as u32)))) as isize))) as u64)) | ((((1 as u64)) << (((*((((&raw const (dspp_sub_blk_flush_tbl))) as *const u32)).wrapping_offset((sub_blk) as isize))) as u32)))) } else { (((((*((((&raw mut ((*(ctx)).flush).pending_dspp_flush_masks)) as *mut u32)).wrapping_offset((((dspp).wrapping_sub((((1 as i32)) as u32)))) as isize))) as u64)) & ((!((((1 as u64)) << (((*((((&raw const (dspp_sub_blk_flush_tbl))) as *const u32)).wrapping_offset((sub_blk) as isize))) as u32)))))) })) as u32);
    if _is_dspp_flush_pending(ctx) {
        ((*(ctx)).flush).pending_flush_mask = ((((((((*(ctx)).flush).pending_flush_mask) as u64)) | ((536870912 as u64)))) as u32);
    } else {
        ((*(ctx)).flush).pending_flush_mask = ((((((((*(ctx)).flush).pending_flush_mask) as u64)) & ((!((536870912 as u64)))))) as u32);
    }
    return (0 as i32);
}

// source line 836
unsafe extern "C" fn sde_hw_ctl_set_active_fetch_pipes(mut ctx: *mut sde_hw_ctl, mut active_fetch_pipes: *mut u64) {
    let mut i: i32 = 0 as i32;
    let mut val: u32 = 0 as u32;
    '__lbl_end: {
        val = (0 as u32);
        if (!(!(active_fetch_pipes).is_null())) {
            break '__lbl_end;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((15 as i32)))) { break '__kf_loop_1; }
                if (((((generic_test_bit(((i) as u64), ((active_fetch_pipes) as *const u64))) as i32)) != 0) && ((((*((((&raw const (fetch_active_tbl))) as *const u32)).wrapping_offset((i) as isize))) != ((((65535 as i32)) as u32))))) {
                    { let __old = val; let __nv = (__old | ((((((1 as u64)) << (((*((((&raw const (fetch_active_tbl))) as *const u32)).wrapping_offset((i) as isize))) as u32))) as u32))); val = __nv; __nv };
                }
            }
        }
    } // label: end
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((252 as i32)) as u32), val, ((b"CTL_FETCH_PIPE_ACTIVE\0".as_ptr()) as *const u8));
}

// source line 854
unsafe extern "C" fn sde_hw_ctl_get_active_fetch_pipes(mut ctx: *mut sde_hw_ctl) -> u32 {
    let mut i: i32 = 0 as i32;
    let mut fetch_info: u32 = 0 as u32;
    let mut fetch_active: u32 = (0 as u32);
    if (!(!(ctx).is_null())) {
        __drm_err(((b"invalid args - ctx invalid\n\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    fetch_info = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((252 as i32)) as u32))) as u32);
    {
        i = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((15 as i32)))) { break '__kf_loop_1; }
            if (((((((fetch_info) as u64)) & ((((1 as u64)) << (((*((((&raw const (fetch_active_tbl))) as *const u32)).wrapping_offset((i) as isize))) as u32))))) != 0) && ((((*((((&raw const (fetch_active_tbl))) as *const u32)).wrapping_offset((i) as isize))) != ((((65535 as i32)) as u32))))) {
                { let __old = fetch_active; let __nv = (__old | ((((((1 as u64)) << ((i) as u32))) as u32))); fetch_active = __nv; __nv };
            }
        }
    }
    return fetch_active;
}

// source line 874
unsafe extern "C" fn sde_hw_ctl_set_intf_master(mut ctx: *mut sde_hw_ctl, mut intf_master: u32) -> i32 {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    if (!(!(ctx).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    intf_master = (((((1 as u64)) << ((((intf_master).wrapping_sub((((1 as i32)) as u32)))) as u32))) as u32);
    sde_reg_write(c, (((308 as i32)) as u32), intf_master, ((b"CTL_INTF_MASTER\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 890
unsafe extern "C" fn sde_hw_ctl_get_intf_master(mut ctx: *mut sde_hw_ctl) -> i32 {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    if (!(!(ctx).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    return sde_reg_read(c, (((308 as i32)) as u32));
}

// source line 902
unsafe extern "C" fn sde_hw_ctl_set_active_pipes(mut ctx: *mut sde_hw_ctl, mut active_pipes: *mut u64) {
    let mut i: i32 = 0 as i32;
    let mut val: u32 = 0 as u32;
    '__lbl_end: {
        val = (0 as u32);
        if (!(!(active_pipes).is_null())) {
            break '__lbl_end;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((15 as i32)))) { break '__kf_loop_1; }
                if (((((generic_test_bit(((i) as u64), ((active_pipes) as *const u64))) as i32)) != 0) && ((((*((((&raw const (pipe_active_tbl))) as *const u32)).wrapping_offset((i) as isize))) != ((((65535 as i32)) as u32))))) {
                    { let __old = val; let __nv = (__old | ((((((1 as u64)) << (((*((((&raw const (pipe_active_tbl))) as *const u32)).wrapping_offset((i) as isize))) as u32))) as u32))); val = __nv; __nv };
                }
            }
        }
    } // label: end
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((300 as i32)) as u32), val, ((b"CTL_PIPE_ACTIVE\0".as_ptr()) as *const u8));
}

// source line 919
unsafe extern "C" fn sde_hw_ctl_get_active_pipes(mut ctx: *mut sde_hw_ctl) -> u32 {
    let mut i: i32 = 0 as i32;
    let mut pipe_info: u32 = 0 as u32;
    let mut pipe_active: u32 = (0 as u32);
    if (!(!(ctx).is_null())) {
        __drm_err(((b"invalid args - ctx invalid\n\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    pipe_info = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((300 as i32)) as u32))) as u32);
    {
        i = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((15 as i32)))) { break '__kf_loop_1; }
            if (((((((pipe_info) as u64)) & ((((1 as u64)) << (((*((((&raw const (pipe_active_tbl))) as *const u32)).wrapping_offset((i) as isize))) as u32))))) != 0) && ((((*((((&raw const (pipe_active_tbl))) as *const u32)).wrapping_offset((i) as isize))) != ((((65535 as i32)) as u32))))) {
                { let __old = pipe_active; let __nv = (__old | ((((((1 as u64)) << ((i) as u32))) as u32))); pipe_active = __nv; __nv };
            }
        }
    }
    return pipe_active;
}

// source line 939
unsafe extern "C" fn sde_hw_ctl_set_active_lms(mut ctx: *mut sde_hw_ctl, mut active_lms: *mut u64) {
    let mut i: i32 = 0 as i32;
    let mut val: u32 = 0 as u32;
    '__lbl_end: {
        val = (0 as u32);
        if (!(!(active_lms).is_null())) {
            break '__lbl_end;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((13 as i32)))) { break '__kf_loop_1; }
                if (((((*((((&raw const (lm_active_tbl))) as *const u32)).wrapping_offset((i) as isize))) != ((((65535 as i32)) as u32)))) && ((((generic_test_bit(((i) as u64), ((active_lms) as *const u64))) as i32)) != 0)) {
                    { let __old = val; let __nv = (__old | ((((((1 as u64)) << (((*((((&raw const (lm_active_tbl))) as *const u32)).wrapping_offset((i) as isize))) as u32))) as u32))); val = __nv; __nv };
                }
            }
        }
    } // label: end
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((304 as i32)) as u32), val, ((b"CTL_LAYER_ACTIVE\0".as_ptr()) as *const u8));
}

// source line 956
unsafe extern "C" fn sde_hw_ctl_get_active_lms(mut ctx: *mut sde_hw_ctl) -> u32 {
    let mut i: i32 = 0 as i32;
    let mut lm_active: u32 = (0 as u32);
    let mut lm_info: u64 = 0 as u64;
    if (!(!(ctx).is_null())) {
        __drm_err(((b"invalid args - ctx invalid\n\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    lm_info = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((304 as i32)) as u32))) as u64);
    {
        i = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((13 as i32)))) { break '__kf_loop_1; }
            if (((((*((((&raw const (lm_active_tbl))) as *const u32)).wrapping_offset((i) as isize))) != ((((65535 as i32)) as u32)))) && ((((generic_test_bit(((((i).wrapping_sub((1 as i32)))) as u64), (((((&raw mut (lm_info))) as *mut u64)) as *const u64))) as i32)) != 0)) {
                { let __old = lm_active; let __nv = (__old | ((((((1 as u64)) << (((*((((&raw const (lm_active_tbl))) as *const u32)).wrapping_offset((i) as isize))) as u32))) as u32))); lm_active = __nv; __nv };
            }
        }
    }
    return lm_active;
}

// source line 978
#[inline(always)]
unsafe extern "C" fn _sde_hw_ctl_write_dspp_flushes(mut ctx: *mut sde_hw_ctl) {
    let mut i: i32 = 0 as i32;
    let mut has_dspp_flushes: bool = ((((*((*(ctx)).caps)).features) & ((64 as u64)))) != 0;
    if (!(has_dspp_flushes)) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            let mut pending: u32 = (*((((&raw mut ((*(ctx)).flush).pending_dspp_flush_masks)) as *mut u32)).wrapping_offset((i) as isize));
            if (pending) != 0 {
                sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((((316 as i32)).wrapping_add(((i).wrapping_mul((4 as i32)))))) as u32), pending, ((b"CTL_DSPP_0_FLUSH + (i * 4)\0".as_ptr()) as *const u8));
            }
        }
    }
}

// source line 995
#[inline(always)]
unsafe extern "C" fn sde_hw_ctl_trigger_flush_v1(mut ctx: *mut sde_hw_ctl) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut cfg: *const ctl_hw_flush_cfg = (((((((&raw const (ctl_hw_flush_cfg_tbl_v1))) as *const ctl_hw_flush_cfg)).wrapping_offset(((0 as i32)) as isize))) as *const ctl_hw_flush_cfg);
    if (!(!(ctx).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((*(ctx)).flush).pending_flush_mask) as u64)) & ((536870912 as u64)))) != 0 {
        _sde_hw_ctl_write_dspp_flushes(ctx);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            if (((((*(cfg).wrapping_offset((i) as isize))).flush_reg) != 0) && ((((((((*(ctx)).flush).pending_flush_mask) as u64)) & ((((1 as u64)) << ((((*(cfg).wrapping_offset((i) as isize))).flush_idx) as u32))))) != 0)) {
                sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((*(cfg).wrapping_offset((i) as isize))).flush_reg, (*((((&raw mut ((*(ctx)).flush).pending_hw_flush_mask)) as *mut u32)).wrapping_offset((i) as isize)), ((b"cfg[i].flush_reg\0".as_ptr()) as *const u8));
            }
        }
    }
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((24 as i32)) as u32), ((*(ctx)).flush).pending_flush_mask, ((b"CTL_FLUSH\0".as_ptr()) as *const u8));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    return (0 as i32);
}

// source line 1023
#[inline(always)]
unsafe extern "C" fn sde_hw_ctl_get_intf_v1(mut ctx: *mut sde_hw_ctl) -> u32 {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut intf_active: u32 = 0 as u32;
    if (!(!(ctx).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] Invalid input argument\n\0".as_ptr()) as *const u8), ((b"sde_hw_ctl_get_intf_v1\0".as_ptr()) as *const u8), (1029 as i32)) };
        return (0 as u32);
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    intf_active = ((sde_reg_read(c, (((244 as i32)) as u32))) as u32);
    return intf_active;
}

// source line 1039
#[inline(always)]
unsafe extern "C" fn sde_hw_ctl_update_top_group(mut ctx: *mut sde_hw_ctl, mut enable: bool) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut val: u32 = 0 as u32;
    if (!(!(ctx).is_null())) {
        return;
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    val = ((sde_reg_read(c, (((20 as i32)) as u32))) as u32);
    if enable {
        val = ((val) & ((((268435455 as i32)) as u32)));
    } else {
        val = ((val) | ((4026531840 as u32)));
    }
    sde_reg_write(c, (((20 as i32)) as u32), val, ((b"CTL_TOP\0".as_ptr()) as *const u8));
}

// source line 1057
#[inline(always)]
unsafe extern "C" fn sde_hw_ctl_get_intf(mut ctx: *mut sde_hw_ctl) -> u32 {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut ctl_top: u32 = 0 as u32;
    let mut intf_active: u32 = (0 as u32);
    if (!(!(ctx).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] Invalid input argument\n\0".as_ptr()) as *const u8), ((b"sde_hw_ctl_get_intf\0".as_ptr()) as *const u8), (1064 as i32)) };
        return (0 as u32);
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    ctl_top = ((sde_reg_read(c, (((20 as i32)) as u32))) as u32);
    intf_active = (((if ((ctl_top) > ((0 as u32))) { (((1 as u64)) << ((((ctl_top).wrapping_sub((((1 as i32)) as u32)))) as u32)) } else { (0 as u64) })) as u32);
    return intf_active;
}

// source line 1077
unsafe extern "C" fn sde_hw_ctl_poll_reset_status(mut ctx: *mut sde_hw_ctl, mut timeout_us: u32) -> u32 {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut timeout: i64 = 0 as i64;
    let mut status: u32 = 0 as u32;
    if (!(!(ctx).is_null())) {
        return (0 as u32);
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    timeout = ktime_add_us(ktime_get(), ((timeout_us) as u64));
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            status = ((sde_reg_read(c, (((48 as i32)) as u32))) as u32);
            { let __old = status; let __nv = (__old & ((((1 as i32)) as u32))); status = __nv; __nv };
            if (status) != 0 {
                usleep_range((((20 as i32)) as u64), (((50 as i32)) as u64));
            }
        }
        if !((((status) != 0) && (((ktime_compare(((ktime_get()).wrapping_sub(timeout)), ktime_set((0 as i64), (0 as u64)))) < ((0 as i32)))))) { break '__kf_loop_1; }
    }
    return status;
}

// source line 1103
unsafe extern "C" fn sde_hw_ctl_get_reset_status(mut ctx: *mut sde_hw_ctl) -> u32 {
    if (!(!(ctx).is_null())) {
        return (0 as u32);
    }
    return ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((48 as i32)) as u32))) as u32);
}

// source line 1110
unsafe extern "C" fn sde_hw_ctl_get_scheduler_status(mut ctx: *mut sde_hw_ctl) -> u32 {
    if (!(!(ctx).is_null())) {
        return (4294965390 as u32);
    }
    return ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((100 as i32)) as u32))) as u32);
}

// source line 1117
unsafe extern "C" fn sde_hw_ctl_reset_control(mut ctx: *mut sde_hw_ctl) -> i32 {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    if (!(!(ctx).is_null())) {
        return (0 as i32);
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    (0 as i32);
    sde_reg_write(c, (((48 as i32)) as u32), (((1 as i32)) as u32), ((b"CTL_SW_RESET\0".as_ptr()) as *const u8));
    if (sde_hw_ctl_poll_reset_status(ctx, (((2000 as i32)) as u32))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1133
unsafe extern "C" fn sde_hw_ctl_hard_reset(mut ctx: *mut sde_hw_ctl, mut enable: bool) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    if (!(!(ctx).is_null())) {
        return;
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    (0 as i32);
    sde_reg_write(c, (((96 as i32)) as u32), ((enable) as u32), ((b"CTL_SW_RESET_OVERRIDE\0".as_ptr()) as *const u8));
}

// source line 1146
unsafe extern "C" fn sde_hw_ctl_wait_reset_status(mut ctx: *mut sde_hw_ctl) -> i32 {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut status: u32 = 0 as u32;
    if (!(!(ctx).is_null())) {
        return (0 as i32);
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    status = ((sde_reg_read(c, (((48 as i32)) as u32))) as u32);
    { let __old = status; let __nv = (__old & ((((1 as i32)) as u32))); status = __nv; __nv };
    if (!((status) != 0)) {
        return (0 as i32);
    }
    (0 as i32);
    if (sde_hw_ctl_poll_reset_status(ctx, (((100000 as i32)) as u32))) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] hw recovery is not complete for ctl:%d\n\0".as_ptr()) as *const u8), ((b"sde_hw_ctl_wait_reset_status\0".as_ptr()) as *const u8), (1162 as i32), (*(ctx)).idx) };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1169
unsafe extern "C" fn sde_hw_ctl_clear_all_blendstages(mut ctx: *mut sde_hw_ctl) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut i: i32 = 0 as i32;
    if (!(!(ctx).is_null())) {
        return;
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    sde_reg_write(c, (((252 as i32)) as u32), (0 as u32), ((b"CTL_FETCH_PIPE_ACTIVE\0".as_ptr()) as *const u8));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(ctx)).mixer_count))) { break '__kf_loop_1; }
            let mut mixer_id: i32 = ((((*((*(ctx)).mixer_hw_caps).wrapping_offset((i) as isize))).id) as i32);
            if ((mixer_id) >= ((9 as i32))) {
                break '__kf_loop_1;
            }
            sde_reg_write(c, (((if ((mixer_id) == ((6 as i32))) { (36 as i32) } else { ((((mixer_id).wrapping_sub((1 as i32)))).wrapping_mul((4 as i32))) })) as u32), (0 as u32), ((b"CTL_LAYER(mixer_id)\0".as_ptr()) as *const u8));
            sde_reg_write(c, (((((64 as i32)).wrapping_add(((((mixer_id).wrapping_sub((1 as i32)))).wrapping_mul((4 as i32)))))) as u32), (0 as u32), ((b"CTL_LAYER_EXT(mixer_id)\0".as_ptr()) as *const u8));
            sde_reg_write(c, (((((112 as i32)).wrapping_add(((((mixer_id).wrapping_sub((1 as i32)))).wrapping_mul((4 as i32)))))) as u32), (0 as u32), ((b"CTL_LAYER_EXT2(mixer_id)\0".as_ptr()) as *const u8));
            sde_reg_write(c, (((((160 as i32)).wrapping_add(((((mixer_id).wrapping_sub((1 as i32)))).wrapping_mul((4 as i32)))))) as u32), (0 as u32), ((b"CTL_LAYER_EXT3(mixer_id)\0".as_ptr()) as *const u8));
            sde_reg_write(c, (((((184 as i32)).wrapping_add(((((mixer_id).wrapping_sub((1 as i32)))).wrapping_mul((4 as i32)))))) as u32), (0 as u32), ((b"CTL_LAYER_EXT4(mixer_id)\0".as_ptr()) as *const u8));
        }
    }
}

// source line 1194
unsafe extern "C" fn _sde_hw_ctl_get_mixer_cfg(mut ctx: *mut sde_hw_ctl, mut stage_cfg: *mut sde_hw_stage_cfg, mut stages: i32, mut cfg: *mut u32) {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut pipes_per_stage: i32 = 0 as i32;
    let mut reg_map: *const ctl_sspp_stage_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *const ctl_sspp_stage_reg_map);
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*(ctx)).mixer_hw_caps)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw const (*((*(ctx)).mixer_hw_caps)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw const (*((*(ctx)).mixer_hw_caps)).features)) as *const u64)) as *const u64))) as i32) })) != 0 {
        pipes_per_stage = (2 as i32);
    } else {
        pipes_per_stage = (1 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) <= (stages))) { break '__kf_loop_1; }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (pipes_per_stage))) { break '__kf_loop_2; }
                    let mut pipe: u32 = (*((((((((&raw mut (*(stage_cfg)).stage)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((j) as isize));
                    let mut rect_index: u32 = (*((((((((&raw mut (*(stage_cfg)).multirect_index)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((j) as isize));
                    let mut mixer_value: u32 = 0 as u32;
                    if (((((!((pipe) != 0))) || (((pipe) >= ((((15 as i32)) as u32)))))) || (((rect_index) >= ((((3 as i32)) as u32))))) {
                        continue '__kf_loop_2;
                    }
                    if ((rect_index) == ((0 as u32))) {
                        rect_index = (((1 as i32)) as u32);
                    }
                    reg_map = (((((((((((&raw const (sspp_reg_cfg_tbl))) as *mut [ctl_sspp_stage_reg_map; 2])).wrapping_offset((pipe) as isize))) as *const ctl_sspp_stage_reg_map)).wrapping_offset((((rect_index).wrapping_sub((((1 as i32)) as u32)))) as isize))) as *const ctl_sspp_stage_reg_map);
                    if (!(((*(reg_map)).bits) != 0)) {
                        continue '__kf_loop_2;
                    }
                    mixer_value = ((((((((i).wrapping_add((1 as i32)))) as u64)) & ((((((1 as u64)) << (((*(reg_map)).bits) as u32))).wrapping_sub((((1 as i32)) as u64)))))) as u32);
                    { let __lp = (((cfg).wrapping_offset(((*(reg_map)).ext) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((mixer_value) << (((*(reg_map)).start) as u32)))); *__lp = __nv; __nv };
                    if ((((((i).wrapping_add((1 as i32)))) as u32)) > (mixer_value)) {
                        { let __lp = (((cfg).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((*(reg_map)).sec_bit_mask)); *__lp = __nv; __nv };
                    }
                }
            }
        }
    }
}

// source line 1231
unsafe extern "C" fn sde_hw_ctl_setup_blendstage(mut ctx: *mut sde_hw_ctl, mut lm: u32, mut stage_cfg: *mut sde_hw_stage_cfg, mut disable_border: bool) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut cfg: [u32; 5] = { let mut __init: [u32; 5] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut stages: i32 = 0 as i32;
    let mut null_commit: bool = false;
    if (!(!(ctx).is_null())) {
        return;
    }
    stages = _mixer_stages((*(ctx)).mixer_hw_caps, (*(ctx)).mixer_count, lm);
    if ((stages) < ((0 as i32))) {
        return;
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    if !(stage_cfg).is_null() {
        _sde_hw_ctl_get_mixer_cfg(ctx, stage_cfg, stages, (((&raw mut (cfg))) as *mut u32));
    }
    null_commit = (((((((((!(((*((((&raw mut (cfg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) != 0))) && ((!(((*((((&raw mut (cfg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) != 0))))) && ((!(((*((((&raw mut (cfg))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) != 0))))) && ((!(((*((((&raw mut (cfg))) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) != 0))))) && ((!(((*((((&raw mut (cfg))) as *mut u32)).wrapping_offset(((4 as i32)) as isize))) != 0))));
    if (((!(disable_border))) && ((((((null_commit) as i32)) != 0) || (((!(stage_cfg).is_null()) && ((!(((*((((((((&raw mut (*(stage_cfg)).stage)) as *mut [u32; 2])).wrapping_offset(((0 as i32)) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) != 0)))))))) {
        { let __lp = ((((((&raw mut (cfg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16777216 as u64)) as u32))); *__lp = __nv; __nv };
    }
    sde_reg_write(c, (if ((lm) == ((((6 as i32)) as u32))) { (((36 as i32)) as u32) } else { ((((lm).wrapping_sub((((1 as i32)) as u32)))).wrapping_mul((((4 as i32)) as u32))) }), (*((((&raw mut (cfg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), ((b"CTL_LAYER(lm)\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((64 as i32)) as u32)).wrapping_add(((((lm).wrapping_sub((((1 as i32)) as u32)))).wrapping_mul((((4 as i32)) as u32))))), (*((((&raw mut (cfg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), ((b"CTL_LAYER_EXT(lm)\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((112 as i32)) as u32)).wrapping_add(((((lm).wrapping_sub((((1 as i32)) as u32)))).wrapping_mul((((4 as i32)) as u32))))), (*((((&raw mut (cfg))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), ((b"CTL_LAYER_EXT2(lm)\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((160 as i32)) as u32)).wrapping_add(((((lm).wrapping_sub((((1 as i32)) as u32)))).wrapping_mul((((4 as i32)) as u32))))), (*((((&raw mut (cfg))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), ((b"CTL_LAYER_EXT3(lm)\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((184 as i32)) as u32)).wrapping_add(((((lm).wrapping_sub((((1 as i32)) as u32)))).wrapping_mul((((4 as i32)) as u32))))), (*((((&raw mut (cfg))) as *mut u32)).wrapping_offset(((4 as i32)) as isize)), ((b"CTL_LAYER_EXT4(lm)\0".as_ptr()) as *const u8));
}

// source line 1263
unsafe extern "C" fn sde_hw_ctl_get_staged_sspp(mut ctx: *mut sde_hw_ctl, mut lm: u32, mut info: *mut sde_sspp_index_info) -> u32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut count: u32 = (0 as u32);
    let mut mask: u32 = (0 as u32);
    let mut staged: bool = false;
    let mut mixercfg: [u32; 5] = core::mem::zeroed::<[u32; 5]>();
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut sspp_cfg: *const ctl_sspp_stage_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *const ctl_sspp_stage_reg_map);
    if (((((!(!(ctx).is_null()))) || (((lm) >= ((((9 as i32)) as u32)))))) || ((!(!(info).is_null())))) {
        return (0 as u32);
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    (*((((&raw mut (mixercfg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((sde_reg_read(c, (if ((lm) == ((((6 as i32)) as u32))) { (((36 as i32)) as u32) } else { ((((lm).wrapping_sub((((1 as i32)) as u32)))).wrapping_mul((((4 as i32)) as u32))) }))) as u32);
    (*((((&raw mut (mixercfg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = ((sde_reg_read(c, (((((64 as i32)) as u32)).wrapping_add(((((lm).wrapping_sub((((1 as i32)) as u32)))).wrapping_mul((((4 as i32)) as u32))))))) as u32);
    (*((((&raw mut (mixercfg))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = ((sde_reg_read(c, (((((112 as i32)) as u32)).wrapping_add(((((lm).wrapping_sub((((1 as i32)) as u32)))).wrapping_mul((((4 as i32)) as u32))))))) as u32);
    (*((((&raw mut (mixercfg))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = ((sde_reg_read(c, (((((160 as i32)) as u32)).wrapping_add(((((lm).wrapping_sub((((1 as i32)) as u32)))).wrapping_mul((((4 as i32)) as u32))))))) as u32);
    (*((((&raw mut (mixercfg))) as *mut u32)).wrapping_offset(((4 as i32)) as isize)) = ((sde_reg_read(c, (((((184 as i32)) as u32)).wrapping_add(((((lm).wrapping_sub((((1 as i32)) as u32)))).wrapping_mul((((4 as i32)) as u32))))))) as u32);
    if ((((((*((((&raw mut (mixercfg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u64)) & ((16777216 as u64)))) != 0 {
        (*(info)).bordercolor = ((1 as i32)) != 0;
    }
    {
        i = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((15 as i32)))) { break '__kf_loop_1; }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((2 as i32)))) { break '__kf_loop_2; }
                    sspp_cfg = (((((((((((&raw const (sspp_reg_cfg_tbl))) as *mut [ctl_sspp_stage_reg_map; 2])).wrapping_offset((i) as isize))) as *const ctl_sspp_stage_reg_map)).wrapping_offset((j) as isize))) as *const ctl_sspp_stage_reg_map);
                    if (((!(((*(sspp_cfg)).bits) != 0))) || ((((*(sspp_cfg)).ext) >= ((((5 as i32)) as u32))))) {
                        continue '__kf_loop_2;
                    }
                    mask = (((((((((1 as i32)) << (((*(sspp_cfg)).bits) as u32))).wrapping_sub((1 as i32)))) << (((*(sspp_cfg)).start) as u32))) as u32);
                    staged = ((((*((((&raw mut (mixercfg))) as *mut u32)).wrapping_offset(((*(sspp_cfg)).ext) as isize))) & (mask))) != 0;
                    if (!(staged)) {
                        staged = ((((*((((&raw mut (mixercfg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((*(sspp_cfg)).sec_bit_mask))) != 0;
                    }
                    if staged {
                        if (j) != 0 {
                            set_bit(((i) as i64), (((((&raw mut (*(info)).virt_pipes)) as *mut u64)) as *mut u64));
                        } else {
                            set_bit(((i) as i64), (((((&raw mut (*(info)).pipes)) as *mut u64)) as *mut u64));
                        }
                        { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
                    }
                }
            }
        }
    }
    return count;
}

// source line 1312
unsafe extern "C" fn sde_hw_ctl_intf_cfg_v1(mut ctx: *mut sde_hw_ctl, mut cfg: *mut sde_hw_intf_cfg_v1) -> i32 {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut intf_active: u32 = (0 as u32);
    let mut wb_active: u32 = (0 as u32);
    let mut merge_3d_active: u32 = (0 as u32);
    let mut cwb_active: u32 = (0 as u32);
    let mut mode_sel: u32 = (4026531840 as u32);
    let mut cdm_active: u32 = (0 as u32);
    let mut intf_master: u32 = (0 as u32);
    let mut i: u32 = 0 as u32;
    if (!(!(ctx).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(cfg)).intf_count))) { break '__kf_loop_1; }
            if ((*((((&raw mut (*(cfg)).intf)) as *mut u32)).wrapping_offset((i) as isize))) != 0 {
                { let __old = intf_active; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut (*(cfg)).intf)) as *mut u32)).wrapping_offset((i) as isize))).wrapping_sub((((1 as i32)) as u32)))) as u32))) as u32))); intf_active = __nv; __nv };
            }
        }
    }
    if (((*(cfg)).intf_count) > ((((1 as i32)) as u32))) {
        intf_master = (((((1 as u64)) << (((((*(cfg)).intf_master).wrapping_sub((((1 as i32)) as u32)))) as u32))) as u32);
    } else {
        if (((*(cfg)).intf_count) == ((((1 as i32)) as u32))) {
            intf_master = (((((1 as u64)) << (((((*((((&raw mut (*(cfg)).intf)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))).wrapping_sub((((1 as i32)) as u32)))) as u32))) as u32);
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(cfg)).wb_count))) { break '__kf_loop_2; }
            if ((*((((&raw mut (*(cfg)).wb)) as *mut u32)).wrapping_offset((i) as isize))) != 0 {
                { let __old = wb_active; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut (*(cfg)).wb)) as *mut u32)).wrapping_offset((i) as isize))).wrapping_sub((((1 as i32)) as u32)))) as u32))) as u32))); wb_active = __nv; __nv };
            }
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(cfg)).dnsc_blur_count))) { break '__kf_loop_3; }
            if ((*((((&raw mut (*(cfg)).dnsc_blur)) as *mut u32)).wrapping_offset((i) as isize))) != 0 {
                { let __old = wb_active; let __nv = (__old | ((((((1 as u64)) << (((((((*((((&raw mut (*(cfg)).dnsc_blur)) as *mut u32)).wrapping_offset((i) as isize))).wrapping_sub((((1 as i32)) as u32)))).wrapping_add((((16 as i32)) as u32)))) as u32))) as u32))); wb_active = __nv; __nv };
            }
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(cfg)).merge_3d_count))) { break '__kf_loop_4; }
            if ((*((((&raw mut (*(cfg)).merge_3d)) as *mut u32)).wrapping_offset((i) as isize))) != 0 {
                { let __old = merge_3d_active; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut (*(cfg)).merge_3d)) as *mut u32)).wrapping_offset((i) as isize))).wrapping_sub((((1 as i32)) as u32)))) as u32))) as u32))); merge_3d_active = __nv; __nv };
            }
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(cfg)).cwb_count))) { break '__kf_loop_5; }
            if ((*((((&raw mut (*(cfg)).cwb)) as *mut u32)).wrapping_offset((i) as isize))) != 0 {
                { let __old = cwb_active; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut (*(cfg)).cwb)) as *mut u32)).wrapping_offset((i) as isize))).wrapping_sub((((1 as i32)) as u32)))) as u32))) as u32))); cwb_active = __nv; __nv };
            }
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_6: bool = true;
        '__kf_loop_6: loop {
            if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(cfg)).cdm_count))) { break '__kf_loop_6; }
            if ((*((((&raw mut (*(cfg)).cdm)) as *mut u32)).wrapping_offset((i) as isize))) != 0 {
                { let __old = cdm_active; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut (*(cfg)).cdm)) as *mut u32)).wrapping_offset((i) as isize))).wrapping_sub((((1 as i32)) as u32)))) as u32))) as u32))); cdm_active = __nv; __nv };
            }
        }
    }
    if (((*(cfg)).intf_mode_sel) == ((((1 as i32)) as u32))) {
        { let __old = mode_sel; let __nv = (__old | ((((131072 as u64)) as u32))); mode_sel = __nv; __nv };
    }
    sde_reg_write(c, (((20 as i32)) as u32), mode_sel, ((b"CTL_TOP\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((236 as i32)) as u32), wb_active, ((b"CTL_WB_ACTIVE\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((240 as i32)) as u32), cwb_active, ((b"CTL_CWB_ACTIVE\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((244 as i32)) as u32), intf_active, ((b"CTL_INTF_ACTIVE\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((248 as i32)) as u32), cdm_active, ((b"CTL_CDM_ACTIVE\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((228 as i32)) as u32), merge_3d_active, ((b"CTL_MERGE_3D_ACTIVE\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((308 as i32)) as u32), intf_master, ((b"CTL_INTF_MASTER\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 1377
unsafe extern "C" fn sde_hw_ctl_reset_post_disable(mut ctx: *mut sde_hw_ctl, mut cfg: *mut sde_hw_intf_cfg_v1, mut merge_3d_idx: u32) -> i32 {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut intf_active: u32 = (0 as u32);
    let mut wb_active: u32 = (0 as u32);
    let mut merge_3d_active: u32 = (0 as u32);
    let mut intf_flush: u32 = (0 as u32);
    let mut wb_flush: u32 = (0 as u32);
    let mut i: u32 = 0 as u32;
    if (((!(!(ctx).is_null()))) || ((!(!(cfg).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid hw_ctl or hw_intf blk\n\0".as_ptr()) as *const u8), ((b"sde_hw_ctl_reset_post_disable\0".as_ptr()) as *const u8), (1386 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(cfg)).intf_count))) { break '__kf_loop_1; }
            if ((*((((&raw mut (*(cfg)).intf)) as *mut u32)).wrapping_offset((i) as isize))) != 0 {
                { let __old = intf_active; let __nv = (__old & ((((!((((1 as u64)) << (((((*((((&raw mut (*(cfg)).intf)) as *mut u32)).wrapping_offset((i) as isize))).wrapping_sub((((1 as i32)) as u32)))) as u32))))) as u32))); intf_active = __nv; __nv };
                { let __old = intf_flush; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut (*(cfg)).intf)) as *mut u32)).wrapping_offset((i) as isize))).wrapping_sub((((1 as i32)) as u32)))) as u32))) as u32))); intf_flush = __nv; __nv };
            }
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(cfg)).wb_count))) { break '__kf_loop_2; }
            if ((*((((&raw mut (*(cfg)).wb)) as *mut u32)).wrapping_offset((i) as isize))) != 0 {
                { let __old = wb_active; let __nv = (__old & ((((!((((1 as u64)) << (((((*((((&raw mut (*(cfg)).wb)) as *mut u32)).wrapping_offset((i) as isize))).wrapping_sub((((1 as i32)) as u32)))) as u32))))) as u32))); wb_active = __nv; __nv };
                { let __old = wb_flush; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut (*(cfg)).wb)) as *mut u32)).wrapping_offset((i) as isize))).wrapping_sub((((1 as i32)) as u32)))) as u32))) as u32))); wb_flush = __nv; __nv };
            }
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(cfg)).dnsc_blur_count))) { break '__kf_loop_3; }
            if ((*((((&raw mut (*(cfg)).dnsc_blur)) as *mut u32)).wrapping_offset((i) as isize))) != 0 {
                { let __old = wb_active; let __nv = (__old & ((((!((((1 as u64)) << (((((((*((((&raw mut (*(cfg)).dnsc_blur)) as *mut u32)).wrapping_offset((i) as isize))).wrapping_sub((((1 as i32)) as u32)))).wrapping_add((((16 as i32)) as u32)))) as u32))))) as u32))); wb_active = __nv; __nv };
                { let __old = wb_flush; let __nv = (__old | ((((((1 as u64)) << (((((((*((((&raw mut (*(cfg)).dnsc_blur)) as *mut u32)).wrapping_offset((i) as isize))).wrapping_sub((((1 as i32)) as u32)))).wrapping_add((((16 as i32)) as u32)))) as u32))) as u32))); wb_flush = __nv; __nv };
            }
        }
    }
    if (merge_3d_idx) != 0 {
        { let __old = merge_3d_active; let __nv = (__old & ((((!((((1 as u64)) << ((((merge_3d_idx).wrapping_sub((((1 as i32)) as u32)))) as u32))))) as u32))); merge_3d_active = __nv; __nv };
        (*((((&raw mut ((*(ctx)).flush).pending_hw_flush_mask)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = (((((1 as u64)) << ((((merge_3d_idx).wrapping_sub((((1 as i32)) as u32)))) as u32))) as u32);
        ((*(ctx)).flush).pending_flush_mask = ((((((((*(ctx)).flush).pending_flush_mask) as u64)) | ((8388608 as u64)))) as u32);
        sde_reg_write(c, (((228 as i32)) as u32), merge_3d_active, ((b"CTL_MERGE_3D_ACTIVE\0".as_ptr()) as *const u8));
    }
    if (((*(ctx)).ops).clear_all_blendstages).is_some() {
        ((((*(ctx)).ops).clear_all_blendstages).unwrap_unchecked())(ctx);
    }
    if ((*(cfg)).intf_count) != 0 {
        (*((((&raw mut ((*(ctx)).flush).pending_hw_flush_mask)) as *mut u32)).wrapping_offset(((7 as i32)) as isize)) = intf_flush;
        ((*(ctx)).flush).pending_flush_mask = ((((((((*(ctx)).flush).pending_flush_mask) as u64)) | ((2147483648 as u64)))) as u32);
        sde_reg_write(c, (((244 as i32)) as u32), intf_active, ((b"CTL_INTF_ACTIVE\0".as_ptr()) as *const u8));
    }
    if ((*(cfg)).wb_count) != 0 {
        (*((((&raw mut ((*(ctx)).flush).pending_hw_flush_mask)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = wb_flush;
        ((*(ctx)).flush).pending_flush_mask = ((((((((*(ctx)).flush).pending_flush_mask) as u64)) | ((65536 as u64)))) as u32);
        sde_reg_write(c, (((236 as i32)) as u32), wb_active, ((b"CTL_WB_ACTIVE\0".as_ptr()) as *const u8));
    }
    return (0 as i32);
}

// source line 1440
unsafe extern "C" fn sde_hw_ctl_update_intf_cfg(mut ctx: *mut sde_hw_ctl, mut cfg: *mut sde_hw_intf_cfg_v1, mut enable: bool) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut cwb_active: u32 = (0 as u32);
    let mut merge_3d_active: u32 = (0 as u32);
    let mut wb_active: u32 = (0 as u32);
    let mut dsc_active: u32 = (0 as u32);
    let mut vdc_active: u32 = (0 as u32);
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    if (((!(!(ctx).is_null()))) || ((!(!(cfg).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    if ((*(cfg)).cwb_count) != 0 {
        cwb_active = ((sde_reg_read(c, (((240 as i32)) as u32))) as u32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(cfg)).cwb_count))) { break '__kf_loop_1; }
                if ((*((((&raw mut (*(cfg)).cwb)) as *mut u32)).wrapping_offset((i) as isize))) != 0 {
                    cwb_active = (((if (((enable) as i32)) != 0 { ((((cwb_active) as u64)) | ((((1 as u64)) << (((((*((((&raw mut (*(cfg)).cwb)) as *mut u32)).wrapping_offset((i) as isize))).wrapping_sub((((1 as i32)) as u32)))) as u32)))) } else { ((((cwb_active) as u64)) & ((!((((1 as u64)) << (((((*((((&raw mut (*(cfg)).cwb)) as *mut u32)).wrapping_offset((i) as isize))).wrapping_sub((((1 as i32)) as u32)))) as u32)))))) })) as u32);
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(cfg)).wb_count))) { break '__kf_loop_2; }
                if ((((*((((&raw mut (*(cfg)).wb)) as *mut u32)).wrapping_offset((i) as isize))) != 0) && ((((enable) as i32)) != 0)) {
                    { let __old = wb_active; let __nv = (__old | ((((((1 as u64)) << (((((*((((&raw mut (*(cfg)).wb)) as *mut u32)).wrapping_offset((i) as isize))).wrapping_sub((((1 as i32)) as u32)))) as u32))) as u32))); wb_active = __nv; __nv };
                }
            }
        }
        sde_reg_write(c, (((240 as i32)) as u32), cwb_active, ((b"CTL_CWB_ACTIVE\0".as_ptr()) as *const u8));
        sde_reg_write(c, (((236 as i32)) as u32), wb_active, ((b"CTL_WB_ACTIVE\0".as_ptr()) as *const u8));
    }
    if ((*(cfg)).dnsc_blur_count) != 0 {
        wb_active = ((sde_reg_read(c, (((236 as i32)) as u32))) as u32);
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(cfg)).dnsc_blur_count))) { break '__kf_loop_3; }
                if ((*((((&raw mut (*(cfg)).dnsc_blur)) as *mut u32)).wrapping_offset((i) as isize))) != 0 {
                    wb_active = (((if (((enable) as i32)) != 0 { ((((wb_active) as u64)) | ((((1 as u64)) << (((((((*((((&raw mut (*(cfg)).dnsc_blur)) as *mut u32)).wrapping_offset((i) as isize))).wrapping_sub((((1 as i32)) as u32)))).wrapping_add((((16 as i32)) as u32)))) as u32)))) } else { ((((wb_active) as u64)) & ((!((((1 as u64)) << (((((((*((((&raw mut (*(cfg)).dnsc_blur)) as *mut u32)).wrapping_offset((i) as isize))).wrapping_sub((((1 as i32)) as u32)))).wrapping_add((((16 as i32)) as u32)))) as u32)))))) })) as u32);
                }
            }
        }
        sde_reg_write(c, (((236 as i32)) as u32), wb_active, ((b"CTL_WB_ACTIVE\0".as_ptr()) as *const u8));
    }
    if ((*(cfg)).merge_3d_count) != 0 {
        merge_3d_active = ((sde_reg_read(c, (((228 as i32)) as u32))) as u32);
        {
            i = (0 as i32);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(cfg)).merge_3d_count))) { break '__kf_loop_4; }
                if ((*((((&raw mut (*(cfg)).merge_3d)) as *mut u32)).wrapping_offset((i) as isize))) != 0 {
                    merge_3d_active = (((if (((enable) as i32)) != 0 { ((((merge_3d_active) as u64)) | ((((1 as u64)) << (((((*((((&raw mut (*(cfg)).merge_3d)) as *mut u32)).wrapping_offset((i) as isize))).wrapping_sub((((1 as i32)) as u32)))) as u32)))) } else { ((((merge_3d_active) as u64)) & ((!((((1 as u64)) << (((((*((((&raw mut (*(cfg)).merge_3d)) as *mut u32)).wrapping_offset((i) as isize))).wrapping_sub((((1 as i32)) as u32)))) as u32)))))) })) as u32);
                }
            }
        }
        sde_reg_write(c, (((228 as i32)) as u32), merge_3d_active, ((b"CTL_MERGE_3D_ACTIVE\0".as_ptr()) as *const u8));
    }
    if ((*(cfg)).dsc_count) != 0 {
        dsc_active = ((sde_reg_read(c, (((232 as i32)) as u32))) as u32);
        {
            i = (0 as i32);
            let mut __kf_first_5: bool = true;
            '__kf_loop_5: loop {
                if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(cfg)).dsc_count))) { break '__kf_loop_5; }
                if ((*((((&raw mut (*(cfg)).dsc)) as *mut u32)).wrapping_offset((i) as isize))) != 0 {
                    dsc_active = (((if (((enable) as i32)) != 0 { ((((dsc_active) as u64)) | ((((1 as u64)) << (((((*((((&raw mut (*(cfg)).dsc)) as *mut u32)).wrapping_offset((i) as isize))).wrapping_sub((((1 as i32)) as u32)))) as u32)))) } else { ((((dsc_active) as u64)) & ((!((((1 as u64)) << (((((*((((&raw mut (*(cfg)).dsc)) as *mut u32)).wrapping_offset((i) as isize))).wrapping_sub((((1 as i32)) as u32)))) as u32)))))) })) as u32);
                }
            }
        }
        sde_reg_write(c, (((232 as i32)) as u32), dsc_active, ((b"CTL_DSC_ACTIVE\0".as_ptr()) as *const u8));
    }
    if ((*(cfg)).vdc_count) != 0 {
        vdc_active = ((sde_reg_read(c, (((232 as i32)) as u32))) as u32);
        {
            i = (0 as i32);
            let mut __kf_first_6: bool = true;
            '__kf_loop_6: loop {
                if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(cfg)).vdc_count))) { break '__kf_loop_6; }
                if ((*((((&raw mut (*(cfg)).vdc)) as *mut u32)).wrapping_offset((i) as isize))) != 0 {
                    vdc_active = (((if (((enable) as i32)) != 0 { ((((vdc_active) as u64)) | ((((1 as u64)) << (((((((*((((&raw mut (*(cfg)).vdc)) as *mut u32)).wrapping_offset((i) as isize))).wrapping_sub((((1 as i32)) as u32)))).wrapping_add((((16 as i32)) as u32)))) as u32)))) } else { ((((vdc_active) as u64)) & ((!((((1 as u64)) << (((((((*((((&raw mut (*(cfg)).vdc)) as *mut u32)).wrapping_offset((i) as isize))).wrapping_sub((((1 as i32)) as u32)))).wrapping_add((((16 as i32)) as u32)))) as u32)))))) })) as u32);
                }
            }
        }
        sde_reg_write(c, (((232 as i32)) as u32), vdc_active, ((b"CTL_DSC_ACTIVE\0".as_ptr()) as *const u8));
    }
    return (0 as i32);
}

// source line 1521
unsafe extern "C" fn sde_hw_ctl_get_flush_sync_mode(mut ctx: *mut sde_hw_ctl) -> bool {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut enable: u32 = 0 as u32;
    let mut mode: u32 = 0 as u32;
    if (!(!(ctx).is_null())) {
        return ((0 as i32)) != 0;
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    mode = ((sde_reg_read(c, (((2564 as i32)) as u32))) as u32);
    enable = ((((((sde_reg_read(c, (((2560 as i32)) as u32))) as u64)) & ((1 as u64)))) as u32);
    return (((enable) != 0) && ((!((((((mode) as u64)) & ((1 as u64)))) != 0))));
}

// source line 1537
unsafe extern "C" fn sde_hw_ctl_setup_flush_sync(mut ctx: *mut sde_hw_ctl, mut is_master: bool, mut enable: bool) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut config: u32 = (0 as u32);
    if (!(!(ctx).is_null())) {
        return;
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    { let __old = config; let __nv = (__old | ((((if (((is_master) as i32)) != 0 { (0 as u64) } else { (2 as u64) })) as u32))); config = __nv; __nv };
    { let __old = config; let __nv = (__old | ((((if (((enable) as i32)) != 0 { (5 as u64) } else { (0 as u64) })) as u32))); config = __nv; __nv };
    sde_reg_write(c, (((2560 as i32)) as u32), config, ((b"CTL_FLUSH_SYNC\0".as_ptr()) as *const u8));
}

// source line 1554
unsafe extern "C" fn sde_hw_ctl_enable_sync_mode(mut ctx: *mut sde_hw_ctl, mut async_en: bool) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut value: u32 = (0 as u32);
    if (!(!(ctx).is_null())) {
        return;
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    value = ((sde_reg_read(c, (((2564 as i32)) as u32))) as u32);
    if async_en {
        { let __old = value; let __nv = (__old | ((((1 as u64)) as u32))); value = __nv; __nv };
    } else {
        { let __old = value; let __nv = (__old & ((((!((1 as u64)))) as u32))); value = __nv; __nv };
    }
    sde_reg_write(c, (((2564 as i32)) as u32), value, ((b"CTL_FLUSH_SYNC_MODE\0".as_ptr()) as *const u8));
}

// source line 1573
unsafe extern "C" fn sde_hw_ctl_intf_cfg(mut ctx: *mut sde_hw_ctl, mut cfg: *mut sde_hw_intf_cfg) -> i32 {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut intf_cfg: u32 = (0 as u32);
    if (!(!(ctx).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    { let __old = intf_cfg; let __nv = (__old | ((((((*(cfg)).intf) & ((((15 as i32)) as u32)))) << (((4 as i32)) as u32)))); intf_cfg = __nv; __nv };
    if ((*(cfg)).wb) != 0 {
        { let __old = intf_cfg; let __nv = (__old | ((((((*(cfg)).wb) & ((((3 as i32)) as u32)))).wrapping_add((((2 as i32)) as u32))))); intf_cfg = __nv; __nv };
    }
    if ((*(cfg)).mode_3d) != 0 {
        { let __old = intf_cfg; let __nv = (__old | ((((524288 as u64)) as u32))); intf_cfg = __nv; __nv };
        { let __old = intf_cfg; let __nv = (__old | ((((((*(cfg)).mode_3d).wrapping_sub((((1 as i32)) as u32)))) << (((20 as i32)) as u32)))); intf_cfg = __nv; __nv };
    }
    match (((*(cfg)).intf_mode_sel) as i128) {
        0 => '__kf_sw_1: {
            { let __old = intf_cfg; let __nv = (__old & ((((!((131072 as u64)))) as u32))); intf_cfg = __nv; __nv };
            { let __old = intf_cfg; let __nv = (__old & ((((!((98304 as i32)))) as u32))); intf_cfg = __nv; __nv };
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            { let __old = intf_cfg; let __nv = (__old | ((((131072 as u64)) as u32))); intf_cfg = __nv; __nv };
            { let __old = intf_cfg; let __nv = (__old | ((((((((*(cfg)).stream_sel) & ((3 as i32)))) << (((15 as i32)) as u32))) as u32))); intf_cfg = __nv; __nv };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013[drm:%s:%d] unknown interface type %d\n\0".as_ptr()) as *const u8), ((b"sde_hw_ctl_intf_cfg\0".as_ptr()) as *const u8), (1603 as i32), (*(cfg)).intf_mode_sel) };
            return ((22 as i32)).wrapping_neg();
        },
    }
    sde_reg_write(c, (((20 as i32)) as u32), intf_cfg, ((b"CTL_TOP\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 1611
unsafe extern "C" fn sde_hw_ctl_update_wb_cfg(mut ctx: *mut sde_hw_ctl, mut cfg: *mut sde_hw_intf_cfg, mut enable: bool) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    let mut intf_cfg: u32 = (0 as u32);
    if (!(((*(cfg)).wb) != 0)) {
        return;
    }
    intf_cfg = ((sde_reg_read(c, (((20 as i32)) as u32))) as u32);
    if enable {
        { let __old = intf_cfg; let __nv = (__old | ((((((*(cfg)).wb) & ((((3 as i32)) as u32)))).wrapping_add((((2 as i32)) as u32))))); intf_cfg = __nv; __nv };
    } else {
        { let __old = intf_cfg; let __nv = (__old & ((!((((((*(cfg)).wb) & ((((3 as i32)) as u32)))).wrapping_add((((2 as i32)) as u32))))))); intf_cfg = __nv; __nv };
    }
    sde_reg_write(c, (((20 as i32)) as u32), intf_cfg, ((b"CTL_TOP\0".as_ptr()) as *const u8));
}

// source line 1629
#[inline(always)]
unsafe extern "C" fn sde_hw_ctl_read_ctl_layers(mut ctx: *mut sde_hw_ctl, mut index: i32) -> u32 {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut ctl_top: u32 = 0 as u32;
    if (!(!(ctx).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] Invalid input argument\n\0".as_ptr()) as *const u8), ((b"sde_hw_ctl_read_ctl_layers\0".as_ptr()) as *const u8), (1635 as i32)) };
        return (0 as u32);
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    ctl_top = ((sde_reg_read(c, (((if ((index) == ((6 as i32))) { (36 as i32) } else { ((((index).wrapping_sub((1 as i32)))).wrapping_mul((4 as i32))) })) as u32))) as u32);
    (0 as i32);
    return ctl_top;
}

// source line 1644
#[inline(always)]
unsafe extern "C" fn sde_hw_ctl_read_active_status(mut ctx: *mut sde_hw_ctl, mut blk: u32, mut index: i32) -> bool {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    if (!(!(ctx).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] Invalid input argument\n\0".as_ptr()) as *const u8), ((b"sde_hw_ctl_read_active_status\0".as_ptr()) as *const u8), (1650 as i32)) };
        return ((0 as i32)) != 0;
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    match ((blk) as i128) {
        12 => '__kf_sw_1: {
            return ((if (((((sde_reg_read(c, (((228 as i32)) as u32))) as u64)) & ((((1 as u64)) << ((((index).wrapping_sub((1 as i32)))) as u32))))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
        },
        10 => '__kf_sw_1: {
            return ((if (((((sde_reg_read(c, (((232 as i32)) as u32))) as u64)) & ((((1 as u64)) << ((((index).wrapping_sub((1 as i32)))) as u32))))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
        },
        9 => '__kf_sw_1: {
            return ((if (((((sde_reg_read(c, (((236 as i32)) as u32))) as u64)) & ((((1 as u64)) << ((((index).wrapping_sub((1 as i32)))) as u32))))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
        },
        6 => '__kf_sw_1: {
            return ((if (((((sde_reg_read(c, (((248 as i32)) as u32))) as u64)) & ((((1 as u64)) << ((((index).wrapping_sub((1 as i32)))) as u32))))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
        },
        8 => '__kf_sw_1: {
            return ((if (((((sde_reg_read(c, (((244 as i32)) as u32))) as u64)) & ((((1 as u64)) << ((((index).wrapping_sub((1 as i32)))) as u32))))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013[drm:%s:%d] unsupported blk %d\n\0".as_ptr()) as *const u8), ((b"sde_hw_ctl_read_active_status\0".as_ptr()) as *const u8), (1673 as i32), blk) };
            return ((0 as i32)) != 0;
        },
    }
    return ((0 as i32)) != 0;
}

// source line 1680
unsafe extern "C" fn sde_hw_reg_dma_flush(mut ctx: *mut sde_hw_ctl, mut blocking: bool) -> i32 {
    let mut ops: *mut sde_hw_reg_dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    if (!(!(ops).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]dma ops is NULL\n\0".as_ptr()) as *const u8), ((b"sde_hw_reg_dma_flush\0".as_ptr()) as *const u8), (1685 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(ctx).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((!(ops).is_null()) && (((*(ops)).last_command).is_some())) {
        return (((*(ops)).last_command).unwrap_unchecked())(ctx, (0 as u32), (((if (((blocking) as i32)) != 0 { (0 as i32) } else { (1 as i32) })) as u32));
    }
    return (0 as i32);
}

// source line 1700
unsafe extern "C" fn sde_hw_ctl_cesta_flush(mut ctx: *mut sde_hw_ctl, mut cfg: *mut sde_ctl_cesta_cfg) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut val: u32 = (0 as u32);
    let mut wait_count: u32 = (0 as u32);
    if (((!(!(ctx).is_null()))) || ((!(!(cfg).is_null())))) {
        return;
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    { let __old = val; let __nv = (__old | ((((if ((((*(cfg)).flags) & ((((1 as i32)) as u32)))) != 0 { (2147483648 as u64) } else { (0 as u64) })) as u32))); val = __nv; __nv };
    { let __old = val; let __nv = (__old | ((((if ((((*(cfg)).flags) & ((((2 as i32)) as u32)))) != 0 { (1073741824 as u64) } else { (0 as u64) })) as u32))); val = __nv; __nv };
    { let __old = val; let __nv = (__old | ((((if ((((*(cfg)).flags) & ((((4 as i32)) as u32)))) != 0 { (2147549184 as u64) } else { (0 as u64) })) as u32))); val = __nv; __nv };
    if ((((*(cfg)).flags) & ((((8 as i32)) as u32)))) != 0 {
        { let __old = val; let __nv = (__old | ((((6 as i32)) as u32))); val = __nv; __nv };
    } else {
        if (((*(cfg)).vote_state) == ((((2 as i32)) as u32))) {
            { let __old = val; let __nv = (__old | ((((4 as i32)) as u32))); val = __nv; __nv };
        } else {
            if (((((((*(cfg)).vote_state) == ((((3 as i32)) as u32)))) || ((((*(cfg)).vote_state) == ((((4 as i32)) as u32)))))) || ((((*(cfg)).vote_state) == ((((1 as i32)) as u32))))) {
                { let __old = val; let __nv = (__old | ((((2 as i32)) as u32))); val = __nv; __nv };
            }
        }
    }
    { let __old = val; let __nv = (__old | ((((1 as u64)) as u32))); val = __nv; __nv };
    sde_reg_write(c, (((((768 as i32)) as u32)).wrapping_add((((*(cfg)).index).wrapping_mul((((4 as i32)) as u32))))), val, ((b"CTL_CESTA_FLUSH + (cfg->index * 0x4)\0".as_ptr()) as *const u8));
    if ((((*(cfg)).flags) & ((((8 as i32)) as u32)))) != 0 {
        val = ((((((sde_reg_read(c, (((832 as i32)) as u32))) as u64)) & ((((1 as u64)) << (((*(cfg)).index) as u32))))) as u32);
        '__kf_loop_1: while (((val) != 0) && (((wait_count) < ((((20 as i32)) as u32))))) {
            usleep_range((((50 as i32)) as u64), (((60 as i32)) as u64));
            { let __old = wait_count; let __nv = (__old).wrapping_add(1); wait_count = __nv; __old };
            val = ((((((sde_reg_read(c, (((832 as i32)) as u32))) as u64)) & ((((1 as u64)) << (((*(cfg)).index) as u32))))) as u32);
        }
        if (val) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] cesta override flush complete timeout, index:%d, val:0x%x\n\0".as_ptr()) as *const u8), ((b"sde_hw_ctl_cesta_flush\0".as_ptr()) as *const u8), (1738 as i32), (*(cfg)).index, val) };
        }
    }
}

// source line 1742
unsafe extern "C" fn sde_hw_hyp_ctl_reset_cesta_reserve(mut ctx: *mut sde_hw_ctl, mut ctl_count: u32) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut i: i32 = (0 as i32);
    if (!(!(ctx).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"sde_hw_hyp_ctl_reset_cesta_reserve\0".as_ptr()) as *const u8), (1748 as i32)) };
        return;
    }
    c = (((&raw mut (*(ctx)).ctl_hyp_hw)) as *mut sde_hw_blk_reg_map);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (ctl_count))) { break '__kf_loop_1; }
            sde_reg_write(c, (((((324 as i32)).wrapping_add(((i).wrapping_mul((128 as i32)))))) as u32), (0 as u32), ((b"HYP_CTL_CESTA_RESERVE + (i * 0x80)\0".as_ptr()) as *const u8));
        }
    }
}

// source line 1759
unsafe extern "C" fn sde_hw_hyp_ctl_cesta_reserve(mut ctx: *mut sde_hw_ctl, mut scc_index: u32) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut ctl_idx: u32 = (0 as u32);
    if (!(!(ctx).is_null())) {
        return;
    }
    c = (((&raw mut (*(ctx)).ctl_hyp_hw)) as *mut sde_hw_blk_reg_map);
    ctl_idx = (((((*(ctx)).idx).wrapping_sub((1 as i32)))) as u32);
    sde_reg_write(c, (((((324 as i32)) as u32)).wrapping_add(((ctl_idx).wrapping_mul((((128 as i32)) as u32))))), (((((((1 as u64)) << ((scc_index) as u32))) & ((((255 as i32)) as u64)))) as u32), ((b"HYP_CTL_CESTA_RESERVE + (ctl_idx * 0x80)\0".as_ptr()) as *const u8));
}

// source line 1773
unsafe extern "C" fn _setup_ctl_ops(mut ops: *mut sde_hw_ctl_ops, mut cap: u64, mut mdss_cap: u64) {
    if (((cap) & ((16 as u64)))) != 0 {
        (*(ops)).update_pending_flush = Some(sde_hw_ctl_update_pending_flush_v1);
        (*(ops)).trigger_flush = Some(sde_hw_ctl_trigger_flush_v1);
        (*(ops)).setup_intf_cfg_v1 = Some(sde_hw_ctl_intf_cfg_v1);
        (*(ops)).update_intf_cfg = Some(sde_hw_ctl_update_intf_cfg);
        (*(ops)).update_bitmask = Some(sde_hw_ctl_update_bitmask_v1);
        (*(ops)).bitmask_has_bit = Some(sde_hw_ctl_bitmask_has_bit_v1);
        (*(ops)).update_dnsc_blur_bitmask = Some(sde_hw_ctl_update_dnsc_blur_bitmask);
        (*(ops)).get_ctl_intf = Some(sde_hw_ctl_get_intf_v1);
        (*(ops)).update_ctl_top_group = Some(sde_hw_ctl_update_top_group);
        (*(ops)).reset_post_disable = Some(sde_hw_ctl_reset_post_disable);
        (*(ops)).get_scheduler_status = Some(sde_hw_ctl_get_scheduler_status);
        (*(ops)).read_active_status = Some(sde_hw_ctl_read_active_status);
        (*(ops)).set_active_fetch_pipes = Some(sde_hw_ctl_set_active_fetch_pipes);
        (*(ops)).get_active_fetch_pipes = Some(sde_hw_ctl_get_active_fetch_pipes);
        (*(ops)).set_intf_master = Some(sde_hw_ctl_set_intf_master);
        (*(ops)).get_intf_master = Some(sde_hw_ctl_get_intf_master);
    } else {
        (*(ops)).update_pending_flush = Some(sde_hw_ctl_update_pending_flush);
        (*(ops)).trigger_flush = Some(sde_hw_ctl_trigger_flush);
        (*(ops)).setup_intf_cfg = Some(sde_hw_ctl_intf_cfg);
        (*(ops)).update_bitmask = Some(sde_hw_ctl_update_bitmask);
        (*(ops)).get_ctl_intf = Some(sde_hw_ctl_get_intf);
    }
    (*(ops)).clear_flush_mask = Some(sde_hw_ctl_clear_flush_mask);
    (*(ops)).clear_pending_flush = Some(sde_hw_ctl_clear_pending_flush);
    (*(ops)).get_pending_flush = Some(sde_hw_ctl_get_pending_flush);
    (*(ops)).get_flush_register = Some(sde_hw_ctl_get_flush_register);
    (*(ops)).trigger_start = Some(sde_hw_ctl_trigger_start);
    (*(ops)).trigger_pending = Some(sde_hw_ctl_trigger_pending);
    (*(ops)).read_ctl_layers = Some(sde_hw_ctl_read_ctl_layers);
    (*(ops)).update_wb_cfg = Some(sde_hw_ctl_update_wb_cfg);
    (*(ops)).reset = Some(sde_hw_ctl_reset_control);
    (*(ops)).get_reset = Some(sde_hw_ctl_get_reset_status);
    (*(ops)).hard_reset = Some(sde_hw_ctl_hard_reset);
    (*(ops)).wait_reset_status = Some(sde_hw_ctl_wait_reset_status);
    if (((cap) & ((1024 as u64)))) != 0 {
        (*(ops)).set_active_pipes = Some(sde_hw_ctl_set_active_pipes);
        (*(ops)).get_active_pipes = Some(sde_hw_ctl_get_active_pipes);
        (*(ops)).set_active_lms = Some(sde_hw_ctl_set_active_lms);
        (*(ops)).get_active_lms = Some(sde_hw_ctl_get_active_lms);
    } else {
        (*(ops)).clear_all_blendstages = Some(sde_hw_ctl_clear_all_blendstages);
        (*(ops)).setup_blendstage = Some(sde_hw_ctl_setup_blendstage);
        (*(ops)).get_staged_sspp = Some(sde_hw_ctl_get_staged_sspp);
    }
    (*(ops)).update_bitmask_sspp = Some(sde_hw_ctl_update_bitmask_sspp);
    (*(ops)).update_bitmask_mixer = Some(sde_hw_ctl_update_bitmask_mixer);
    if (((cap) & ((8192 as u64)))) != 0 {
        (*(ops)).reg_dma_flush = Some(sde_hw_reg_dma_flush);
    }
    (*(ops)).get_start_state = Some(sde_hw_ctl_get_start_state);
    if (((cap) & ((2048 as u64)))) != 0 {
        (*(ops)).cesta_flush = Some(sde_hw_ctl_cesta_flush);
    }
    if (((cap) & ((64 as u64)))) != 0 {
        (*(ops)).update_bitmask_dspp_subblk = Some(sde_hw_ctl_update_bitmask_dspp_subblk);
    } else {
        (*(ops)).update_bitmask_dspp = Some(sde_hw_ctl_update_bitmask_dspp);
        (*(ops)).update_bitmask_dspp_pavlut = Some(sde_hw_ctl_update_bitmask_dspp_pavlut);
    }
    if (((cap) & ((128 as u64)))) != 0 {
        (*(ops)).hw_fence_update_input_fence = Some(sde_hw_ctl_update_input_fence);
        (*(ops)).hw_fence_update_output_fence = Some(sde_hw_ctl_update_output_fence);
        (*(ops)).hw_fence_trigger_output_fence = Some(sde_hw_ctl_trigger_output_fence);
        (*(ops)).hw_fence_ctrl = Some(sde_hw_ctl_hw_fence_ctrl);
        (*(ops)).hw_fence_trigger_sw_override = Some(sde_hw_ctl_trigger_sw_override);
        (*(ops)).get_hw_fence_status = Some(sde_hw_ctl_get_hw_fence_status);
        (*(ops)).trigger_output_fence_override = Some(sde_hw_ctl_trigger_output_fence_override);
        (*(ops)).hw_fence_output_status = Some(sde_hw_ctl_output_fence_timestamps);
        (*(ops)).hw_fence_output_timestamp_ctrl = Some(sde_hw_ctl_fence_timestamp_ctrl);
        if (((cap) & ((512 as u64)))) != 0 {
            (*(ops)).hw_fence_output_fence_dir_write_init = Some(sde_hw_ctl_output_fence_dir_wr_init);
            (*(ops)).hw_fence_output_fence_dir_write_data = Some(sde_hw_ctl_output_fence_dir_wr_data);
        }
    }
    if (((cap) & ((32 as u64)))) != 0 {
        (*(ops)).uidle_enable = Some(sde_hw_ctl_uidle_enable);
    }
    if (((cap) & ((4096 as u64)))) != 0 {
        (*(ops)).cesta_scc_reserve = Some(sde_hw_hyp_ctl_cesta_reserve);
        (*(ops)).reset_cesta_reserve = Some(sde_hw_hyp_ctl_reset_cesta_reserve);
    }
    if (((mdss_cap) & ((16384 as u64)))) != 0 {
        (*(ops)).setup_flush_sync = Some(sde_hw_ctl_setup_flush_sync);
        (*(ops)).enable_sync_mode = Some(sde_hw_ctl_enable_sync_mode);
        (*(ops)).get_flush_sync_mode = Some(sde_hw_ctl_get_flush_sync_mode);
    }
}

// source line 1880
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_ctl_init(mut idx: u32, mut addr: *mut core::ffi::c_void, mut m: *mut sde_mdss_cfg, mut dpu_idx: u32, mut hw_ctl_0: *mut *mut sde_hw_ctl) -> *mut sde_hw_blk_reg_map {
    let mut c: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    let mut cfg: *mut sde_ctl_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_ctl_cfg);
    c = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((800u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((800u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_hw_ctl);
    if (!(!(c).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_hw_blk_reg_map);
    }
    cfg = _ctl_offset(idx, m, addr, (((&raw mut (*(c)).hw)) as *mut sde_hw_blk_reg_map), (((&raw mut (*(c)).ctl_hyp_hw)) as *mut sde_hw_blk_reg_map));
    if IS_ERR_OR_NULL(((cfg) as *const core::ffi::c_void)) {
        kfree(((c) as *const core::ffi::c_void));
        { {
}
_printk(((b"\x013[drm:%s:%d] failed to create sde_hw_ctl %d\n\0".as_ptr()) as *const u8), ((b"sde_hw_ctl_init\0".as_ptr()) as *const u8), (1895 as i32), idx) };
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_hw_blk_reg_map);
    }
    (*(c)).caps = ((cfg) as *const sde_ctl_cfg);
    _setup_ctl_ops((((&raw mut (*(c)).ops)) as *mut sde_hw_ctl_ops), (*((*(c)).caps)).features, ((*((((&raw mut (*(m)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).features);
    (*(c)).idx = ((idx) as i32);
    (*(c)).mixer_count = (((*(m)).mixer_count) as i32);
    (*(c)).mixer_hw_caps = (((((&raw mut (*(m)).mixer)) as *mut sde_lm_cfg)) as *const sde_lm_cfg);
    (*(c)).dpu_idx = dpu_idx;
    sde_dbg_reg_register_dump_range(((b"sde\0".as_ptr()) as *const u8), (((((&raw mut (*(cfg)).name)) as *mut u8)) as *const u8), ((*(c)).hw).blk_off, ((((*(c)).hw).blk_off).wrapping_add(((*(c)).hw).length)), ((*(c)).hw).xin_id);
    if (((((*(c)).idx) == ((1 as i32)))) && ((((*(c)).ctl_hyp_hw).blk_off) != 0)) {
        sde_dbg_reg_register_dump_range(((b"sde\0".as_ptr()) as *const u8), (((((&raw mut ((*(m)).ctl_hyp).name)) as *mut u8)) as *const u8), ((*(c)).ctl_hyp_hw).blk_off, ((((*(c)).ctl_hyp_hw).blk_off).wrapping_add(((*(c)).ctl_hyp_hw).length)), ((*(c)).ctl_hyp_hw).xin_id);
        (*(hw_ctl_0)) = c;
    }
    return (((&raw mut (*(c)).hw)) as *mut sde_hw_blk_reg_map);
}

// source line 1919
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_ctl_destroy(mut hw: *mut sde_hw_blk_reg_map) {
    if !(hw).is_null() {
        kfree(((to_sde_hw_ctl(hw)) as *const core::ffi::c_void));
    }
}

