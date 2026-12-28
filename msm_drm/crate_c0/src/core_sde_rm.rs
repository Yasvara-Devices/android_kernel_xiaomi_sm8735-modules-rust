// ===========================================================================
// LAYER 1: Module Core Logic — sde_rm
// Source: qcom/opensource/display-drivers/msm/sde/sde_rm.c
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
    pub static g_top_table: [sde_rm_topology_def; 17] = unsafe { { let mut __init: [sde_rm_topology_def; 17] = core::mem::zeroed();
__init[0].top_name = (0 as u32);
__init[0].num_lm = (0 as i32);
__init[0].num_comp_enc = (0 as i32);
__init[0].num_intf = (0 as i32);
__init[0].num_ctl = (0 as i32);
__init[0].needs_split_display = ((0 as i32)) != 0;
__init[0].comp_type = (0 as u32);
__init[1].top_name = (((1 as i32)) as u32);
__init[1].num_lm = (1 as i32);
__init[1].num_comp_enc = (0 as i32);
__init[1].num_intf = (1 as i32);
__init[1].num_ctl = (1 as i32);
__init[1].needs_split_display = ((0 as i32)) != 0;
__init[1].comp_type = (0 as u32);
__init[2].top_name = (((2 as i32)) as u32);
__init[2].num_lm = (1 as i32);
__init[2].num_comp_enc = (1 as i32);
__init[2].num_intf = (1 as i32);
__init[2].num_ctl = (1 as i32);
__init[2].needs_split_display = ((0 as i32)) != 0;
__init[2].comp_type = (((1 as i32)) as u32);
__init[3].top_name = (((4 as i32)) as u32);
__init[3].num_lm = (2 as i32);
__init[3].num_comp_enc = (0 as i32);
__init[3].num_intf = (2 as i32);
__init[3].num_ctl = (2 as i32);
__init[3].needs_split_display = ((1 as i32)) != 0;
__init[3].comp_type = (0 as u32);
__init[4].top_name = (((5 as i32)) as u32);
__init[4].num_lm = (2 as i32);
__init[4].num_comp_enc = (2 as i32);
__init[4].num_intf = (2 as i32);
__init[4].num_ctl = (2 as i32);
__init[4].needs_split_display = ((1 as i32)) != 0;
__init[4].comp_type = (((1 as i32)) as u32);
__init[5].top_name = (((6 as i32)) as u32);
__init[5].num_lm = (2 as i32);
__init[5].num_comp_enc = (0 as i32);
__init[5].num_intf = (1 as i32);
__init[5].num_ctl = (1 as i32);
__init[5].needs_split_display = ((0 as i32)) != 0;
__init[5].comp_type = (0 as u32);
__init[6].top_name = (((7 as i32)) as u32);
__init[6].num_lm = (2 as i32);
__init[6].num_comp_enc = (1 as i32);
__init[6].num_intf = (1 as i32);
__init[6].num_ctl = (1 as i32);
__init[6].needs_split_display = ((0 as i32)) != 0;
__init[6].comp_type = (((1 as i32)) as u32);
__init[7].top_name = (((9 as i32)) as u32);
__init[7].num_lm = (2 as i32);
__init[7].num_comp_enc = (2 as i32);
__init[7].num_intf = (1 as i32);
__init[7].num_ctl = (1 as i32);
__init[7].needs_split_display = ((0 as i32)) != 0;
__init[7].comp_type = (((1 as i32)) as u32);
__init[8].top_name = (((10 as i32)) as u32);
__init[8].num_lm = (1 as i32);
__init[8].num_comp_enc = (0 as i32);
__init[8].num_intf = (2 as i32);
__init[8].num_ctl = (1 as i32);
__init[8].needs_split_display = ((1 as i32)) != 0;
__init[8].comp_type = (0 as u32);
__init } };
    pub static g_top_table_v1: [sde_rm_topology_def; 17] = unsafe { { let mut __init: [sde_rm_topology_def; 17] = core::mem::zeroed();
__init[0].top_name = (0 as u32);
__init[0].num_lm = (0 as i32);
__init[0].num_comp_enc = (0 as i32);
__init[0].num_intf = (0 as i32);
__init[0].num_ctl = (0 as i32);
__init[0].needs_split_display = ((0 as i32)) != 0;
__init[0].comp_type = (0 as u32);
__init[1].top_name = (((1 as i32)) as u32);
__init[1].num_lm = (1 as i32);
__init[1].num_comp_enc = (0 as i32);
__init[1].num_intf = (1 as i32);
__init[1].num_ctl = (1 as i32);
__init[1].needs_split_display = ((0 as i32)) != 0;
__init[1].comp_type = (0 as u32);
__init[2].top_name = (((2 as i32)) as u32);
__init[2].num_lm = (1 as i32);
__init[2].num_comp_enc = (1 as i32);
__init[2].num_intf = (1 as i32);
__init[2].num_ctl = (1 as i32);
__init[2].needs_split_display = ((0 as i32)) != 0;
__init[2].comp_type = (((1 as i32)) as u32);
__init[3].top_name = (((3 as i32)) as u32);
__init[3].num_lm = (1 as i32);
__init[3].num_comp_enc = (1 as i32);
__init[3].num_intf = (1 as i32);
__init[3].num_ctl = (1 as i32);
__init[3].needs_split_display = ((0 as i32)) != 0;
__init[3].comp_type = (((2 as i32)) as u32);
__init[4].top_name = (((4 as i32)) as u32);
__init[4].num_lm = (2 as i32);
__init[4].num_comp_enc = (0 as i32);
__init[4].num_intf = (2 as i32);
__init[4].num_ctl = (1 as i32);
__init[4].needs_split_display = ((0 as i32)) != 0;
__init[4].comp_type = (0 as u32);
__init[5].top_name = (((5 as i32)) as u32);
__init[5].num_lm = (2 as i32);
__init[5].num_comp_enc = (2 as i32);
__init[5].num_intf = (2 as i32);
__init[5].num_ctl = (1 as i32);
__init[5].needs_split_display = ((0 as i32)) != 0;
__init[5].comp_type = (((1 as i32)) as u32);
__init[6].top_name = (((6 as i32)) as u32);
__init[6].num_lm = (2 as i32);
__init[6].num_comp_enc = (0 as i32);
__init[6].num_intf = (1 as i32);
__init[6].num_ctl = (1 as i32);
__init[6].needs_split_display = ((0 as i32)) != 0;
__init[6].comp_type = (0 as u32);
__init[7].top_name = (((7 as i32)) as u32);
__init[7].num_lm = (2 as i32);
__init[7].num_comp_enc = (1 as i32);
__init[7].num_intf = (1 as i32);
__init[7].num_ctl = (1 as i32);
__init[7].needs_split_display = ((0 as i32)) != 0;
__init[7].comp_type = (((1 as i32)) as u32);
__init[8].top_name = (((8 as i32)) as u32);
__init[8].num_lm = (2 as i32);
__init[8].num_comp_enc = (1 as i32);
__init[8].num_intf = (1 as i32);
__init[8].num_ctl = (1 as i32);
__init[8].needs_split_display = ((0 as i32)) != 0;
__init[8].comp_type = (((2 as i32)) as u32);
__init[9].top_name = (((9 as i32)) as u32);
__init[9].num_lm = (2 as i32);
__init[9].num_comp_enc = (2 as i32);
__init[9].num_intf = (1 as i32);
__init[9].num_ctl = (1 as i32);
__init[9].needs_split_display = ((0 as i32)) != 0;
__init[9].comp_type = (((1 as i32)) as u32);
__init[10].top_name = (((10 as i32)) as u32);
__init[10].num_lm = (1 as i32);
__init[10].num_comp_enc = (0 as i32);
__init[10].num_intf = (2 as i32);
__init[10].num_ctl = (1 as i32);
__init[10].needs_split_display = ((0 as i32)) != 0;
__init[10].comp_type = (0 as u32);
__init[11].top_name = (((11 as i32)) as u32);
__init[11].num_lm = (4 as i32);
__init[11].num_comp_enc = (0 as i32);
__init[11].num_intf = (2 as i32);
__init[11].num_ctl = (1 as i32);
__init[11].needs_split_display = ((0 as i32)) != 0;
__init[11].comp_type = (0 as u32);
__init[12].top_name = (((12 as i32)) as u32);
__init[12].num_lm = (4 as i32);
__init[12].num_comp_enc = (3 as i32);
__init[12].num_intf = (2 as i32);
__init[12].num_ctl = (1 as i32);
__init[12].needs_split_display = ((0 as i32)) != 0;
__init[12].comp_type = (((1 as i32)) as u32);
__init[13].top_name = (((13 as i32)) as u32);
__init[13].num_lm = (4 as i32);
__init[13].num_comp_enc = (4 as i32);
__init[13].num_intf = (2 as i32);
__init[13].num_ctl = (1 as i32);
__init[13].needs_split_display = ((0 as i32)) != 0;
__init[13].comp_type = (((1 as i32)) as u32);
__init[14].top_name = (((14 as i32)) as u32);
__init[14].num_lm = (4 as i32);
__init[14].num_comp_enc = (4 as i32);
__init[14].num_intf = (1 as i32);
__init[14].num_ctl = (1 as i32);
__init[14].needs_split_display = ((0 as i32)) != 0;
__init[14].comp_type = (((1 as i32)) as u32);
__init[15].top_name = (((15 as i32)) as u32);
__init[15].num_lm = (2 as i32);
__init[15].num_comp_enc = (0 as i32);
__init[15].num_intf = (0 as i32);
__init[15].num_ctl = (0 as i32);
__init[15].needs_split_display = ((0 as i32)) != 0;
__init[15].comp_type = (0 as u32);
__init[16].top_name = (((16 as i32)) as u32);
__init[16].num_lm = (4 as i32);
__init[16].num_comp_enc = (0 as i32);
__init[16].num_intf = (0 as i32);
__init[16].num_ctl = (0 as i32);
__init[16].needs_split_display = ((0 as i32)) != 0;
__init[16].comp_type = (0 as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut sde_hw_blk_str: [[u8; 16]; 15] = unsafe { { let mut __init: [[u8; 16]; 15] = core::mem::zeroed();
__init[0][0] = 116u8;
__init[0][1] = 111u8;
__init[0][2] = 112u8;
__init[1][0] = 115u8;
__init[1][1] = 115u8;
__init[1][2] = 112u8;
__init[1][3] = 112u8;
__init[2][0] = 108u8;
__init[2][1] = 109u8;
__init[3][0] = 100u8;
__init[3][1] = 115u8;
__init[3][2] = 112u8;
__init[3][3] = 112u8;
__init[4][0] = 100u8;
__init[4][1] = 115u8;
__init[5][0] = 99u8;
__init[5][1] = 116u8;
__init[5][2] = 108u8;
__init[6][0] = 99u8;
__init[6][1] = 100u8;
__init[6][2] = 109u8;
__init[7][0] = 112u8;
__init[7][1] = 105u8;
__init[7][2] = 110u8;
__init[7][3] = 103u8;
__init[7][4] = 112u8;
__init[7][5] = 111u8;
__init[7][6] = 110u8;
__init[7][7] = 103u8;
__init[8][0] = 105u8;
__init[8][1] = 110u8;
__init[8][2] = 116u8;
__init[8][3] = 102u8;
__init[9][0] = 119u8;
__init[9][1] = 98u8;
__init[10][0] = 100u8;
__init[10][1] = 115u8;
__init[10][2] = 99u8;
__init[11][0] = 118u8;
__init[11][1] = 100u8;
__init[11][2] = 99u8;
__init[12][0] = 109u8;
__init[12][1] = 101u8;
__init[12][2] = 114u8;
__init[12][3] = 103u8;
__init[12][4] = 101u8;
__init[12][5] = 95u8;
__init[12][6] = 51u8;
__init[12][7] = 100u8;
__init[13][0] = 113u8;
__init[13][1] = 100u8;
__init[13][2] = 115u8;
__init[13][3] = 115u8;
__init[14][0] = 100u8;
__init[14][1] = 110u8;
__init[14][2] = 115u8;
__init[14][3] = 99u8;
__init[14][4] = 95u8;
__init[14][5] = 98u8;
__init[14][6] = 108u8;
__init[14][7] = 117u8;
__init[14][8] = 114u8;
__init } };
}
use __globals::g_top_table;
use __globals::g_top_table_v1;
pub use __globals::sde_hw_blk_str;

// source line 210
unsafe extern "C" fn _sde_rm_inc_resource_info_lm(mut rm: *mut sde_rm, mut avail_res: *mut msm_resource_caps_info, mut blk: *mut sde_rm_hw_blk) {
    let mut blk2: *mut sde_rm_hw_blk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_hw_blk);
    let mut lm_cfg: *const sde_lm_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_lm_cfg);
    let mut lm_cfg2: *const sde_lm_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_lm_cfg);
    lm_cfg = (*(to_sde_hw_mixer((*(blk)).hw))).cap;
    if (*(lm_cfg)).dummy_mixer {
        return;
    }
    { let __lp = ((&raw mut (*(avail_res)).num_lm)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    {
        blk2 = { {
}
((((((((*((((((((&raw mut (*(rm)).hw_blks)) as *mut list_head)).wrapping_offset(((2 as i32)) as isize))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_rm_hw_blk) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sde_rm_hw_blk = { {
}
(((((((((*(blk2)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_rm_hw_blk) }; blk2 = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(blk2)).list)) as *mut list_head)) as *const list_head), (((((((((&raw mut (*(rm)).hw_blks)) as *mut list_head)).wrapping_offset(((2 as i32)) as isize))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            lm_cfg2 = (*(to_sde_hw_mixer((*(blk2)).hw))).cap;
            if (((((!(!((*(blk2)).rsvp).is_null()))) || (((!((*(blk)).rsvp).is_null()) && ((((*((*(blk2)).rsvp)).enc_id) == ((*((*(blk)).rsvp)).enc_id))))))) && ((((generic_test_bit((((*(lm_cfg)).id) as u64), (((((&raw const (*(lm_cfg2)).lm_pair_mask)) as *const u64)) as *const u64))) as i32)) != 0)) {
                set_bit((((*(lm_cfg)).merge_3d) as i64), (((((&raw mut (*(avail_res)).merge_3d_mask)) as *mut u64)) as *mut u64));
            }
        }
    }
    (*(avail_res)).num_3dmux = ((hweight_long((*(avail_res)).merge_3d_mask)) as u32);
}

// source line 241
unsafe extern "C" fn _sde_rm_is_blk_available(mut blk: *mut sde_rm_hw_blk, mut rsvp: *mut sde_rm_rsvp, mut reqs: *mut sde_rm_requirements) -> bool {
    if ((((((*(reqs)).is_cac_transition) as i32)) != 0) && (((((!((*(blk)).rsvp).is_null()) && ((((*((*(blk)).rsvp)).enc_id) != ((*(rsvp)).enc_id))))) || (((!((*(blk)).rsvp_nxt).is_null()) && ((((*((*(blk)).rsvp_nxt)).enc_id) != ((*(rsvp)).enc_id)))))))) {
        if ((!((*(blk)).rsvp_nxt).is_null()) && ((((*((*(blk)).rsvp_nxt)).enc_id) != ((*(rsvp)).enc_id)))) {
            return ((0 as i32)) != 0;
        }
    } else {
        if ((((!((*(blk)).rsvp).is_null()) && ((((*((*(blk)).rsvp)).enc_id) != ((*(rsvp)).enc_id))))) || (((!((*(blk)).rsvp_nxt).is_null()) && ((((*((*(blk)).rsvp_nxt)).enc_id) != ((*(rsvp)).enc_id)))))) {
            return ((0 as i32)) != 0;
        }
    }
    return ((1 as i32)) != 0;
}

// source line 262
unsafe extern "C" fn _sde_rm_dec_resource_info_lm(mut rm: *mut sde_rm, mut avail_res: *mut msm_resource_caps_info, mut blk: *mut sde_rm_hw_blk) {
    let mut lm_cfg: *const sde_lm_cfg = (*(to_sde_hw_mixer((*(blk)).hw))).cap;
    if (*(lm_cfg)).dummy_mixer {
        return;
    }
    { let __lp = ((&raw mut (*(avail_res)).num_lm)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    clear_bit((((*(lm_cfg)).merge_3d) as i64), (((((&raw mut (*(avail_res)).merge_3d_mask)) as *mut u64)) as *mut u64));
    (*(avail_res)).num_3dmux = ((hweight_long((*(avail_res)).merge_3d_mask)) as u32);
}

// source line 284
unsafe extern "C" fn _sde_rm_inc_resource_info(mut rm: *mut sde_rm, mut avail_res: *mut msm_resource_caps_info, mut blk: *mut sde_rm_hw_blk) {
    let mut r#type: u32 = (*(blk)).r#type;
    if ((r#type) == ((((2 as i32)) as u32))) {
        _sde_rm_inc_resource_info_lm(rm, avail_res, blk);
    } else {
        if ((r#type) == ((((5 as i32)) as u32))) {
            { let __lp = ((&raw mut (*(avail_res)).num_ctl)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        } else {
            if ((r#type) == ((((10 as i32)) as u32))) {
                { let __lp = ((&raw mut (*(avail_res)).num_dsc)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            } else {
                if ((r#type) == ((((11 as i32)) as u32))) {
                    { let __lp = ((&raw mut (*(avail_res)).num_vdc)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                }
            }
        }
    }
}

// source line 300
unsafe extern "C" fn _sde_rm_dec_resource_info(mut rm: *mut sde_rm, mut avail_res: *mut msm_resource_caps_info, mut blk: *mut sde_rm_hw_blk) {
    let mut r#type: u32 = (*(blk)).r#type;
    if ((r#type) == ((((2 as i32)) as u32))) {
        _sde_rm_dec_resource_info_lm(rm, avail_res, blk);
    } else {
        if ((r#type) == ((((5 as i32)) as u32))) {
            { let __lp = ((&raw mut (*(avail_res)).num_ctl)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        } else {
            if ((r#type) == ((((10 as i32)) as u32))) {
                { let __lp = ((&raw mut (*(avail_res)).num_dsc)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            } else {
                if ((r#type) == ((((11 as i32)) as u32))) {
                    { let __lp = ((&raw mut (*(avail_res)).num_vdc)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                }
            }
        }
    }
}

// source line 316
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_rm_get_resource_info(mut rm: *mut sde_rm, mut drm_enc: *mut drm_encoder, mut avail_res: *mut msm_resource_caps_info) {
    let mut blk: *mut sde_rm_hw_blk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_hw_blk);
    let mut r#type: u32 = 0 as u32;
    let mut lm_cfg: *const sde_lm_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_lm_cfg);
    let mut is_built_in: bool = false;
    let mut is_pref: bool = false;
    let mut lm_pref: u32 = (((96 as u64)) as u32);
    mutex_lock((((&raw mut (*(rm)).rm_lock)) as *mut mutex));
    memcpy(((avail_res) as *mut core::ffi::c_void), (((((&raw mut (*(rm)).avail_res)) as *mut msm_resource_caps_info)) as *const core::ffi::c_void), (40u64));
    if (!(!(drm_enc).is_null())) {
        is_built_in = ((0 as i32)) != 0;
    } else {
        is_built_in = sde_encoder_is_built_in_display(drm_enc);
    }
    {
        r#type = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = r#type; let __nv = (__old).wrapping_add(1); r#type = __nv; __old }; }
            if !(((r#type) < ((((15 as i32)) as u32)))) { break '__kf_loop_1; }
            {
                blk = { {
}
((((((((*((((((((&raw mut (*(rm)).hw_blks)) as *mut list_head)).wrapping_offset((r#type) as isize))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_rm_hw_blk) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut sde_rm_hw_blk = { {
}
(((((((((*(blk)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_rm_hw_blk) }; blk = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(blk)).list)) as *mut list_head)) as *const list_head), (((((((((&raw mut (*(rm)).hw_blks)) as *mut list_head)).wrapping_offset((r#type) as isize))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    if ((((!((*(blk)).rsvp).is_null()) && (!(drm_enc).is_null()))) && ((((*((*(blk)).rsvp)).enc_id) == (((*(drm_enc)).base).id)))) {
                        _sde_rm_inc_resource_info(rm, avail_res, blk);
                        if ((r#type) == ((((2 as i32)) as u32))) {
                            { let __lp = ((&raw mut (*(avail_res)).num_lm_in_use)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        }
                    }
                    if ((r#type) == ((((2 as i32)) as u32))) {
                        lm_cfg = (*(to_sde_hw_mixer((*(blk)).hw))).cap;
                        is_pref = ((((*(lm_cfg)).features) & (((lm_pref) as u64)))) != 0;
                        if (((((((!(!((*(blk)).rsvp).is_null()))) && ((!(!((*(blk)).rsvp_nxt).is_null()))))) && ((!(is_built_in))))) && ((((is_pref) as i32)) != 0)) {
                            _sde_rm_dec_resource_info(rm, avail_res, blk);
                        }
                    }
                }
            }
        }
    }
    mutex_unlock((((&raw mut (*(rm)).rm_lock)) as *mut mutex));
}

// source line 367
unsafe extern "C" fn _sde_rm_print_rsvps(mut rm: *mut sde_rm, mut stage: u32) {
    let mut rsvp: *mut sde_rm_rsvp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_rsvp);
    let mut blk: *mut sde_rm_hw_blk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_hw_blk);
    let mut r#type: u32 = 0 as u32;
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%d\n\0".as_ptr()) as *const u8), stage);
        } else {
            (0 as i32);
        }
    }
    {
        rsvp = { {
}
((((((((*((((&raw mut (*(rm)).rsvps)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_rm_rsvp) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sde_rm_rsvp = { {
}
(((((((((*(rsvp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_rm_rsvp) }; rsvp = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(rsvp)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(rm)).rsvps)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%d rsvp%s[s%ue%u] topology %d\n\0".as_ptr()) as *const u8), stage, (if ((((*(rsvp)).pending) as i32)) != 0 { ((b"_nxt\0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }), (*(rsvp)).seq, (*(rsvp)).enc_id, (*(rsvp)).topology);
                } else {
                    (0 as i32);
                }
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_rm_print_rsvps\0".as_ptr()) as *const u8), (380 as i32), ((-1i128) as i32), stage, (*(rsvp)).seq, (*(rsvp)).enc_id, (*(rsvp)).topology, (((*(rsvp)).pending) as i32), (3235823343 as u32));
        }
    }
    {
        r#type = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = r#type; let __nv = (__old).wrapping_add(1); r#type = __nv; __old }; }
            if !(((r#type) < ((((15 as i32)) as u32)))) { break '__kf_loop_2; }
            {
                blk = { {
}
((((((((*((((((((&raw mut (*(rm)).hw_blks)) as *mut list_head)).wrapping_offset((r#type) as isize))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_rm_hw_blk) };
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut sde_rm_hw_blk = { {
}
(((((((((*(blk)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_rm_hw_blk) }; blk = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(blk)).list)) as *mut list_head)) as *const list_head), (((((((((&raw mut (*(rm)).hw_blks)) as *mut list_head)).wrapping_offset((r#type) as isize))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
                    if (((!(!((*(blk)).rsvp).is_null()))) && ((!(!((*(blk)).rsvp_nxt).is_null())))) {
                        continue '__kf_loop_3;
                    }
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%d rsvp[s%ue%u->s%ue%u] %d %d\n\0".as_ptr()) as *const u8), stage, (if !((*(blk)).rsvp).is_null() { (*((*(blk)).rsvp)).seq } else { (0 as u32) }), (if !((*(blk)).rsvp).is_null() { (*((*(blk)).rsvp)).enc_id } else { (0 as u32) }), (if !((*(blk)).rsvp_nxt).is_null() { (*((*(blk)).rsvp_nxt)).seq } else { (0 as u32) }), (if !((*(blk)).rsvp_nxt).is_null() { (*((*(blk)).rsvp_nxt)).enc_id } else { (0 as u32) }), (*(blk)).r#type, (*(blk)).id);
                        } else {
                            (0 as i32);
                        }
                    }
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_rm_print_rsvps\0".as_ptr()) as *const u8), (400 as i32), ((-1i128) as i32), stage, (if !((*(blk)).rsvp).is_null() { (*((*(blk)).rsvp)).seq } else { (0 as u32) }), (if !((*(blk)).rsvp).is_null() { (*((*(blk)).rsvp)).enc_id } else { (0 as u32) }), (if !((*(blk)).rsvp_nxt).is_null() { (*((*(blk)).rsvp_nxt)).seq } else { (0 as u32) }), (if !((*(blk)).rsvp_nxt).is_null() { (*((*(blk)).rsvp_nxt)).enc_id } else { (0 as u32) }), (*(blk)).r#type, (*(blk)).id, (3235823343 as u32));
                }
            }
        }
    }
}

// source line 405
unsafe extern "C" fn _sde_rm_print_rsvps_by_type(mut rm: *mut sde_rm, mut r#type: u32) {
    let mut blk: *mut sde_rm_hw_blk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_hw_blk);
    {
        blk = { {
}
((((((((*((((((((&raw mut (*(rm)).hw_blks)) as *mut list_head)).wrapping_offset((r#type) as isize))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_rm_hw_blk) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sde_rm_hw_blk = { {
}
(((((((((*(blk)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_rm_hw_blk) }; blk = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(blk)).list)) as *mut list_head)) as *const list_head), (((((((((&raw mut (*(rm)).hw_blks)) as *mut list_head)).wrapping_offset((r#type) as isize))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((!(!((*(blk)).rsvp).is_null()))) && ((!(!((*(blk)).rsvp_nxt).is_null())))) {
                continue '__kf_loop_1;
            }
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]rsvp[s%ue%u->s%ue%u] %d %d\n\0".as_ptr()) as *const u8), ((b"_sde_rm_print_rsvps_by_type\0".as_ptr()) as *const u8), (420 as i32), (if !((*(blk)).rsvp).is_null() { (*((*(blk)).rsvp)).seq } else { (0 as u32) }), (if !((*(blk)).rsvp).is_null() { (*((*(blk)).rsvp)).enc_id } else { (0 as u32) }), (if !((*(blk)).rsvp_nxt).is_null() { (*((*(blk)).rsvp_nxt)).seq } else { (0 as u32) }), (if !((*(blk)).rsvp_nxt).is_null() { (*((*(blk)).rsvp_nxt)).enc_id } else { (0 as u32) }), (*(blk)).r#type, (*(blk)).id) };
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_rm_print_rsvps_by_type\0".as_ptr()) as *const u8), (426 as i32), ((-1i128) as i32), (if !((*(blk)).rsvp).is_null() { (*((*(blk)).rsvp)).seq } else { (0 as u32) }), (if !((*(blk)).rsvp).is_null() { (*((*(blk)).rsvp)).enc_id } else { (0 as u32) }), (if !((*(blk)).rsvp_nxt).is_null() { (*((*(blk)).rsvp_nxt)).seq } else { (0 as u32) }), (if !((*(blk)).rsvp_nxt).is_null() { (*((*(blk)).rsvp_nxt)).enc_id } else { (0 as u32) }), (*(blk)).r#type, (*(blk)).id, (3235823343 as u32));
        }
    }
}

// source line 430
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_rm_get_mdp(mut rm: *mut sde_rm) -> *mut sde_hw_mdp {
    return (*(rm)).hw_mdp;
}

// source line 435
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_rm_init_hw_iter(mut iter: *mut sde_rm_hw_iter, mut enc_id: u32, mut r#type: u32) {
    memset(((iter) as *mut core::ffi::c_void), (0 as i32), (24u64));
    (*(iter)).enc_id = enc_id;
    (*(iter)).r#type = r#type;
}

// source line 445
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_rm_get_topology_name(mut rm: *mut sde_rm, mut topology: msm_display_topology) -> u32 {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((17 as i32)))) { break '__kf_loop_1; }
            if ((((((((((((*((*(rm)).topology_tbl).wrapping_offset((i) as isize))).num_lm) as u32)) == ((topology).num_lm))) && (((((((*((*(rm)).topology_tbl).wrapping_offset((i) as isize))).num_comp_enc) as u32)) == ((topology).num_enc))))) && (((((((*((*(rm)).topology_tbl).wrapping_offset((i) as isize))).num_intf) as u32)) == ((topology).num_intf))))) && (((((*((*(rm)).topology_tbl).wrapping_offset((i) as isize))).comp_type) == ((topology).comp_type)))) {
                return ((*((*(rm)).topology_tbl).wrapping_offset((i) as isize))).top_name;
            }
        }
    }
    return (0 as u32);
}

// source line 458
unsafe extern "C" fn _sde_rm_get_hw_locked(mut rm: *mut sde_rm, mut i: *mut sde_rm_hw_iter, mut list_forward: bool) -> bool {
    let mut blk_list: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    if (((((!(!(rm).is_null()))) || ((!(!(i).is_null()))))) || ((((*(i)).r#type) >= ((((15 as i32)) as u32))))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid rm\n\0".as_ptr()) as *const u8), ((b"_sde_rm_get_hw_locked\0".as_ptr()) as *const u8), (464 as i32)) };
        return ((0 as i32)) != 0;
    }
    (*(i)).hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    blk_list = (((((((&raw mut (*(rm)).hw_blks)) as *mut list_head)).wrapping_offset(((*(i)).r#type) as isize))) as *mut list_head);
    if ((!((*(i)).blk).is_null()) && ((((((&raw mut (*((*(i)).blk)).list)) as *mut list_head)) == (blk_list)))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"attempt resume iteration past last\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        return ((0 as i32)) != 0;
    }
    (*(i)).blk = { let __kf_elvis = (*(i)).blk; if !(__kf_elvis).is_null() { __kf_elvis } else { { {
}
(((((((blk_list) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_rm_hw_blk) } } };
    if list_forward {
        {
            (*(i)).blk = { {
}
(((((((((*((*(i)).blk)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_rm_hw_blk) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __lp = ((&raw mut (*(i)).blk)) as *mut *mut sde_rm_hw_blk; let __v: *mut sde_rm_hw_blk = { {
}
(((((((((*((*(i)).blk)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_rm_hw_blk) }; *__lp = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*((*(i)).blk)).list)) as *mut list_head)) as *const list_head), ((blk_list) as *const list_head))) != 0))) { break '__kf_loop_1; }
                let mut rsvp: *mut sde_rm_rsvp = (*((*(i)).blk)).rsvp;
                if (((*((*(i)).blk)).r#type) != ((*(i)).r#type)) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]found incorrect block type %d on %d list\n\0".as_ptr()) as *const u8), ((b"_sde_rm_get_hw_locked\0".as_ptr()) as *const u8), (484 as i32), (*((*(i)).blk)).r#type, (*(i)).r#type) };
                    return ((0 as i32)) != 0;
                }
                if (((((*(i)).enc_id) == ((0 as u32)))) || (((!(rsvp).is_null()) && ((((*(rsvp)).enc_id) == ((*(i)).enc_id)))))) {
                    (*(i)).hw = (*((*(i)).blk)).hw;
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"found type %d id %d for enc %d\n\0".as_ptr()) as *const u8), (*(i)).r#type, (*((*(i)).blk)).id, (*(i)).enc_id);
                        } else {
                            (0 as i32);
                        }
                    }
                    return ((1 as i32)) != 0;
                }
            }
        }
    } else {
        {
            (*(i)).blk = { {
}
(((((((((*((*(i)).blk)).list).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_rm_hw_blk) };
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __lp = ((&raw mut (*(i)).blk)) as *mut *mut sde_rm_hw_blk; let __v: *mut sde_rm_hw_blk = { {
}
(((((((((*((*(i)).blk)).list).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_rm_hw_blk) }; *__lp = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*((*(i)).blk)).list)) as *mut list_head)) as *const list_head), ((blk_list) as *const list_head))) != 0))) { break '__kf_loop_2; }
                let mut rsvp: *mut sde_rm_rsvp = (*((*(i)).blk)).rsvp;
                if (((*((*(i)).blk)).r#type) != ((*(i)).r#type)) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]found incorrect block type %d on %d list\n\0".as_ptr()) as *const u8), ((b"_sde_rm_get_hw_locked\0".as_ptr()) as *const u8), (501 as i32), (*((*(i)).blk)).r#type, (*(i)).r#type) };
                    return ((0 as i32)) != 0;
                }
                if (((((*(i)).enc_id) == ((0 as u32)))) || (((!(rsvp).is_null()) && ((((*(rsvp)).enc_id) == ((*(i)).enc_id)))))) {
                    (*(i)).hw = (*((*(i)).blk)).hw;
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"found type %d id %d for enc %d\n\0".as_ptr()) as *const u8), (*(i)).r#type, (*((*(i)).blk)).id, (*(i)).enc_id);
                        } else {
                            (0 as i32);
                        }
                    }
                    return ((1 as i32)) != 0;
                }
            }
        }
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"no match, type %d for enc %d\n\0".as_ptr()) as *const u8), (*(i)).r#type, (*(i)).enc_id);
        } else {
            (0 as i32);
        }
    }
    return ((0 as i32)) != 0;
}

// source line 519
unsafe extern "C" fn _sde_rm_request_hw_blk_locked(mut rm: *mut sde_rm, mut hw_blk_info: *mut sde_rm_hw_request) -> bool {
    let mut blk_list: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut blk: *mut sde_rm_hw_blk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_hw_blk);
    if (((((!(!(rm).is_null()))) || ((!(!(hw_blk_info).is_null()))))) || ((((*(hw_blk_info)).r#type) >= ((((15 as i32)) as u32))))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid rm\n\0".as_ptr()) as *const u8), ((b"_sde_rm_request_hw_blk_locked\0".as_ptr()) as *const u8), (526 as i32)) };
        return ((0 as i32)) != 0;
    }
    (*(hw_blk_info)).hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    blk_list = (((((((&raw mut (*(rm)).hw_blks)) as *mut list_head)).wrapping_offset(((*(hw_blk_info)).r#type) as isize))) as *mut list_head);
    blk = { let __kf_elvis = blk; if !(__kf_elvis).is_null() { __kf_elvis } else { { {
}
(((((((blk_list) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_rm_hw_blk) } } };
    {
        blk = { {
}
(((((((((*(blk)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_rm_hw_blk) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sde_rm_hw_blk = { {
}
(((((((((*(blk)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_rm_hw_blk) }; blk = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(blk)).list)) as *mut list_head)) as *const list_head), ((blk_list) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(blk)).r#type) != ((*(hw_blk_info)).r#type)) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]found incorrect block type %d on %d list\n\0".as_ptr()) as *const u8), ((b"_sde_rm_request_hw_blk_locked\0".as_ptr()) as *const u8), (538 as i32), (*(blk)).r#type, (*(hw_blk_info)).r#type) };
                return ((0 as i32)) != 0;
            }
            if (((*(blk)).id) == ((((*(hw_blk_info)).id) as u32))) {
                (*(hw_blk_info)).hw = (*(blk)).hw;
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"found type %d id %d\n\0".as_ptr()) as *const u8), (*(blk)).r#type, (*(blk)).id);
                    } else {
                        (0 as i32);
                    }
                }
                return ((1 as i32)) != 0;
            }
        }
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"no match, type %d id %d\n\0".as_ptr()) as *const u8), (*(hw_blk_info)).r#type, (*(hw_blk_info)).id);
        } else {
            (0 as i32);
        }
    }
    return ((0 as i32)) != 0;
}

// source line 556
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_rm_get_hw(mut rm: *mut sde_rm, mut i: *mut sde_rm_hw_iter) -> bool {
    let mut ret: bool = false;
    mutex_lock((((&raw mut (*(rm)).rm_lock)) as *mut mutex));
    ret = _sde_rm_get_hw_locked(rm, i, ((1 as i32)) != 0);
    mutex_unlock((((&raw mut (*(rm)).rm_lock)) as *mut mutex));
    return ret;
}

// source line 570
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_rm_request_hw_blk(mut rm: *mut sde_rm, mut hw: *mut sde_rm_hw_request) -> bool {
    let mut ret: bool = false;
    mutex_lock((((&raw mut (*(rm)).rm_lock)) as *mut mutex));
    ret = _sde_rm_request_hw_blk_locked(rm, hw);
    mutex_unlock((((&raw mut (*(rm)).rm_lock)) as *mut mutex));
    return ret;
}

// source line 581
unsafe extern "C" fn _sde_rm_hw_destroy(mut r#type: u32, mut hw: *mut sde_hw_blk_reg_map) {
    match ((r#type) as i128) {
        2 => '__kf_sw_1: {
            sde_hw_lm_destroy(hw);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            sde_hw_dspp_destroy(hw);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            sde_hw_ds_destroy(hw);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            sde_hw_ctl_destroy(hw);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            sde_hw_cdm_destroy(hw);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            sde_hw_pingpong_destroy(hw);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            sde_hw_intf_destroy(hw);
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            sde_hw_wb_destroy(hw);
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            sde_hw_dsc_destroy(hw);
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            sde_hw_vdc_destroy(hw);
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            sde_hw_qdss_destroy(hw);
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            sde_hw_dnsc_blur_destroy(hw);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]unsupported block type %d\n\0".as_ptr()) as *const u8), ((b"_sde_rm_hw_destroy\0".as_ptr()) as *const u8), (626 as i32), r#type) };
            break '__kf_sw_1;
        },
    }
}

// source line 631
unsafe extern "C" fn _deinit_hw_fences(mut rm: *mut sde_rm) {
    let mut iter: sde_rm_hw_iter = core::mem::zeroed::<sde_rm_hw_iter>();
    sde_rm_init_hw_iter((((&raw mut (iter))) as *mut sde_rm_hw_iter), (0 as u32), (((5 as i32)) as u32));
    '__kf_loop_1: while _sde_rm_get_hw_locked(rm, (((&raw mut (iter))) as *mut sde_rm_hw_iter), ((1 as i32)) != 0) {
        let mut ctl: *mut sde_hw_ctl = to_sde_hw_ctl((*((iter).blk)).hw);
        sde_hw_fence_deinit(ctl);
    }
}

// source line 643
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_rm_destroy(mut rm: *mut sde_rm) -> i32 {
    let mut rsvp_cur: *mut sde_rm_rsvp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_rsvp);
    let mut rsvp_nxt: *mut sde_rm_rsvp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_rsvp);
    let mut hw_cur: *mut sde_rm_hw_blk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_hw_blk);
    let mut hw_nxt: *mut sde_rm_hw_blk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_hw_blk);
    let mut r#type: u32 = 0 as u32;
    if (!(!(rm).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid rm\n\0".as_ptr()) as *const u8), ((b"sde_rm_destroy\0".as_ptr()) as *const u8), (651 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    _deinit_hw_fences(rm);
    {
        { { let __v: *mut sde_rm_rsvp = { {
}
((((((((*((((&raw mut (*(rm)).rsvps)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_rm_rsvp) }; rsvp_cur = __v; __v }; { let __v: *mut sde_rm_rsvp = { {
}
(((((((((*(rsvp_cur)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_rm_rsvp) }; rsvp_nxt = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut sde_rm_rsvp = rsvp_nxt; rsvp_cur = __v; __v }; { let __v: *mut sde_rm_rsvp = { {
}
(((((((((*(rsvp_nxt)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_rm_rsvp) }; rsvp_nxt = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(rsvp_cur)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(rm)).rsvps)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            list_del((((&raw mut (*(rsvp_cur)).list)) as *mut list_head));
            kfree(((rsvp_cur) as *const core::ffi::c_void));
        }
    }
    {
        r#type = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = r#type; let __nv = (__old).wrapping_add(1); r#type = __nv; __old }; }
            if !(((r#type) < ((((15 as i32)) as u32)))) { break '__kf_loop_2; }
            {
                { { let __v: *mut sde_rm_hw_blk = { {
}
((((((((*((((((((&raw mut (*(rm)).hw_blks)) as *mut list_head)).wrapping_offset((r#type) as isize))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_rm_hw_blk) }; hw_cur = __v; __v }; { let __v: *mut sde_rm_hw_blk = { {
}
(((((((((*(hw_cur)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_rm_hw_blk) }; hw_nxt = __v; __v } };
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { { let __v: *mut sde_rm_hw_blk = hw_nxt; hw_cur = __v; __v }; { let __v: *mut sde_rm_hw_blk = { {
}
(((((((((*(hw_nxt)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_rm_hw_blk) }; hw_nxt = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(hw_cur)).list)) as *mut list_head)) as *const list_head), (((((((((&raw mut (*(rm)).hw_blks)) as *mut list_head)).wrapping_offset((r#type) as isize))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
                    list_del((((&raw mut (*(hw_cur)).list)) as *mut list_head));
                    _sde_rm_hw_destroy((*(hw_cur)).r#type, (*(hw_cur)).hw);
                    kfree(((hw_cur) as *const core::ffi::c_void));
                }
            }
        }
    }
    sde_hw_mdp_destroy((*(rm)).hw_mdp);
    (*(rm)).hw_mdp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_mdp);
    mutex_destroy((((&raw mut (*(rm)).rm_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 680
unsafe extern "C" fn _sde_rm_hw_blk_create(mut rm: *mut sde_rm, mut cat: *mut sde_mdss_cfg, mut mmio: *mut core::ffi::c_void, mut r#type: u32, mut id: u32, mut hw_catalog_info: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut blk: *mut sde_rm_hw_blk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_hw_blk);
    let mut hw_mdp: *mut sde_hw_mdp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_mdp);
    let mut hw: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut sde_kms: *mut sde_kms = { {
}
((((((((if ((!((*(rm)).dev).is_null()) && (!((*((*(rm)).dev)).dev_private).is_null())) { (*((((*((*(rm)).dev)).dev_private) as *mut msm_drm_private))).kms } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_kms) })) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    let mut clk_client: sde_vbif_clk_client = { let mut __init: sde_vbif_clk_client = core::mem::zeroed();
__init.hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
__init };
    hw_mdp = (*(rm)).hw_mdp;
    match ((r#type) as i128) {
        2 => '__kf_sw_1: {
            hw = sde_hw_lm_init(id, mmio, cat);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            hw = sde_hw_dspp_init(id, mmio, cat, sde_kms);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            hw = sde_hw_ds_init(id, mmio, cat);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            hw = sde_hw_ctl_init(id, mmio, cat, (((*((*((*(sde_kms)).dev)).primary)).index) as u32), (((&raw mut (*(sde_kms)).hw_ctl_0)) as *mut *mut sde_hw_ctl));
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            hw = sde_hw_cdm_init(id, mmio, cat, hw_mdp);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            hw = sde_hw_pingpong_init(id, mmio, cat);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            hw = sde_hw_intf_init(id, mmio, cat);
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            hw = sde_hw_wb_init(id, mmio, cat, hw_mdp, (((&raw mut (clk_client))) as *mut sde_vbif_clk_client));
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            hw = sde_hw_dsc_init(id, mmio, cat);
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            hw = sde_hw_vdc_init(id, mmio, cat);
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            hw = sde_hw_qdss_init(id, mmio, cat);
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            hw = sde_hw_dnsc_blur_init(id, mmio, cat);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]unsupported block type %d\n\0".as_ptr()) as *const u8), ((b"_sde_rm_hw_blk_create\0".as_ptr()) as *const u8), (741 as i32), r#type) };
            return ((22 as i32)).wrapping_neg();
        },
    }
    if IS_ERR_OR_NULL(((hw) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed hw object creation: type %d, err %ld\n\0".as_ptr()) as *const u8), ((b"_sde_rm_hw_blk_create\0".as_ptr()) as *const u8), (747 as i32), r#type, __kforge_ptr_err(((hw) as *const core::ffi::c_void))) };
        return ((14 as i32)).wrapping_neg();
    }
    blk = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((48u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((48u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_rm_hw_blk);
    if (!(!(blk).is_null())) {
        _sde_rm_hw_destroy(r#type, hw);
        return ((12 as i32)).wrapping_neg();
    }
    (*(blk)).r#type = r#type;
    (*(blk)).id = id;
    (*(blk)).hw = hw;
    list_add_tail((((&raw mut (*(blk)).list)) as *mut list_head), (((((((&raw mut (*(rm)).hw_blks)) as *mut list_head)).wrapping_offset((r#type) as isize))) as *mut list_head));
    _sde_rm_inc_resource_info(rm, (((&raw mut (*(rm)).avail_res)) as *mut msm_resource_caps_info), blk);
    if ((((((!(sde_kms).is_null()) && (!((*(sde_kms)).catalog).is_null()))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((38 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((38 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0))) && ((((((clk_client).clk_ctrl) > ((0 as u32)))) && ((((clk_client).clk_ctrl) < ((((20 as i32)) as u32))))))) {
        rc = sde_vbif_clk_register(sde_kms, (((&raw mut (clk_client))) as *mut sde_vbif_clk_client));
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to register vbif client %d\n\0".as_ptr()) as *const u8), ((b"_sde_rm_hw_blk_create\0".as_ptr()) as *const u8), (769 as i32), (clk_client).clk_ctrl) };
            return ((14 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 777
unsafe extern "C" fn _init_hw_fences(mut rm: *mut sde_rm, mut use_ipcc: bool, mut use_soccp: bool, mut sde_kms: *mut sde_kms) -> i32 {
    let mut iter: sde_rm_hw_iter = core::mem::zeroed::<sde_rm_hw_iter>();
    let mut ret: i32 = (0 as i32);
    sde_rm_init_hw_iter((((&raw mut (iter))) as *mut sde_rm_hw_iter), (0 as u32), (((5 as i32)) as u32));
    '__kf_loop_1: while _sde_rm_get_hw_locked(rm, (((&raw mut (iter))) as *mut sde_rm_hw_iter), ((1 as i32)) != 0) {
        let mut ctl: *mut sde_hw_ctl = to_sde_hw_ctl((*((iter).blk)).hw);
        if ((!((*((((&raw mut (*(sde_kms)).aspace)) as *mut *mut msm_gem_address_space)).wrapping_offset(((0 as i32)) as isize))).is_null()) && (!((*((*((((&raw mut (*(sde_kms)).aspace)) as *mut *mut msm_gem_address_space)).wrapping_offset(((0 as i32)) as isize)))).mmu).is_null())) {
            if (sde_hw_fence_init(ctl, sde_kms, use_ipcc, use_soccp, (*((*((((&raw mut (*(sde_kms)).aspace)) as *mut *mut msm_gem_address_space)).wrapping_offset(((0 as i32)) as isize)))).mmu)) != 0 {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"failed to init hw_fence idx:%d\n\0".as_ptr()) as *const u8), (*(ctl)).idx);
                    } else {
                        (0 as i32);
                    }
                }
                ret = ((22 as i32)).wrapping_neg();
                break '__kf_loop_1;
            }
        } else {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"failed to init hw_fence idx:%d, no aspace to map memory\n\0".as_ptr()) as *const u8), (*(ctl)).idx);
                } else {
                    (0 as i32);
                }
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_loop_1;
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"init hw-fence for ctl %d\0".as_ptr()) as *const u8), (*((iter).blk)).id);
            } else {
                (0 as i32);
            }
        }
    }
    if (ret) != 0 {
        _deinit_hw_fences(rm);
    }
    return ret;
}

// source line 810
unsafe extern "C" fn _sde_rm_hw_blk_create_new(mut rm: *mut sde_rm, mut cat: *mut sde_mdss_cfg, mut mmio: *mut core::ffi::c_void, mut sde_kms: *mut sde_kms) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    '__lbl_fail: {
        rc = (0 as i32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(cat)).dspp_count))) { break '__kf_loop_1; }
                rc = _sde_rm_hw_blk_create(rm, cat, mmio, (((3 as i32)) as u32), ((*((((&raw mut (*(cat)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset((i) as isize))).id, (((((((((&raw mut (*(cat)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset((i) as isize))) as *mut sde_dspp_cfg)) as *mut core::ffi::c_void));
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed: dspp hw not available\n\0".as_ptr()) as *const u8), ((b"_sde_rm_hw_blk_create_new\0".as_ptr()) as *const u8), (820 as i32)) };
                    break '__lbl_fail;
                }
            }
        }
        if ((*((((&raw mut (*(cat)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).has_dest_scaler {
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(cat)).ds_count))) { break '__kf_loop_2; }
                    rc = _sde_rm_hw_blk_create(rm, cat, mmio, (((4 as i32)) as u32), ((*((((&raw mut (*(cat)).ds)) as *mut sde_ds_cfg)).wrapping_offset((i) as isize))).id, (((((((((&raw mut (*(cat)).ds)) as *mut sde_ds_cfg)).wrapping_offset((i) as isize))) as *mut sde_ds_cfg)) as *mut core::ffi::c_void));
                    if (rc) != 0 {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed: ds hw not available\n\0".as_ptr()) as *const u8), ((b"_sde_rm_hw_blk_create_new\0".as_ptr()) as *const u8), (830 as i32)) };
                        break '__lbl_fail;
                    }
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(cat)).pingpong_count))) { break '__kf_loop_3; }
                rc = _sde_rm_hw_blk_create(rm, cat, mmio, (((7 as i32)) as u32), ((*((((&raw mut (*(cat)).pingpong)) as *mut sde_pingpong_cfg)).wrapping_offset((i) as isize))).id, (((((((((&raw mut (*(cat)).pingpong)) as *mut sde_pingpong_cfg)).wrapping_offset((i) as isize))) as *mut sde_pingpong_cfg)) as *mut core::ffi::c_void));
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed: pp hw not available\n\0".as_ptr()) as *const u8), ((b"_sde_rm_hw_blk_create_new\0".as_ptr()) as *const u8), (840 as i32)) };
                    break '__lbl_fail;
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(cat)).dsc_count))) { break '__kf_loop_4; }
                rc = _sde_rm_hw_blk_create(rm, cat, mmio, (((10 as i32)) as u32), ((*((((&raw mut (*(cat)).dsc)) as *mut sde_dsc_cfg)).wrapping_offset((i) as isize))).id, (((((((((&raw mut (*(cat)).dsc)) as *mut sde_dsc_cfg)).wrapping_offset((i) as isize))) as *mut sde_dsc_cfg)) as *mut core::ffi::c_void));
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed: dsc hw not available\n\0".as_ptr()) as *const u8), ((b"_sde_rm_hw_blk_create_new\0".as_ptr()) as *const u8), (849 as i32)) };
                    break '__lbl_fail;
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_5: bool = true;
            '__kf_loop_5: loop {
                if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(cat)).vdc_count))) { break '__kf_loop_5; }
                rc = _sde_rm_hw_blk_create(rm, cat, mmio, (((11 as i32)) as u32), ((*((((&raw mut (*(cat)).vdc)) as *mut sde_vdc_cfg)).wrapping_offset((i) as isize))).id, (((((((((&raw mut (*(cat)).vdc)) as *mut sde_vdc_cfg)).wrapping_offset((i) as isize))) as *mut sde_vdc_cfg)) as *mut core::ffi::c_void));
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed: vdc hw not available\n\0".as_ptr()) as *const u8), ((b"_sde_rm_hw_blk_create_new\0".as_ptr()) as *const u8), (858 as i32)) };
                    break '__lbl_fail;
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_6: bool = true;
            '__kf_loop_6: loop {
                if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(cat)).intf_count))) { break '__kf_loop_6; }
                if ((((*((((&raw mut (*(cat)).intf)) as *mut sde_intf_cfg)).wrapping_offset((i) as isize))).r#type) == ((0 as u32))) {
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"skip intf %d with type none\n\0".as_ptr()) as *const u8), i);
                        } else {
                            (0 as i32);
                        }
                    }
                    continue '__kf_loop_6;
                }
                rc = _sde_rm_hw_blk_create(rm, cat, mmio, (((8 as i32)) as u32), ((*((((&raw mut (*(cat)).intf)) as *mut sde_intf_cfg)).wrapping_offset((i) as isize))).id, (((((((((&raw mut (*(cat)).intf)) as *mut sde_intf_cfg)).wrapping_offset((i) as isize))) as *mut sde_intf_cfg)) as *mut core::ffi::c_void));
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed: intf hw not available\n\0".as_ptr()) as *const u8), ((b"_sde_rm_hw_blk_create_new\0".as_ptr()) as *const u8), (872 as i32)) };
                    break '__lbl_fail;
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_7: bool = true;
            '__kf_loop_7: loop {
                if __kf_first_7 { __kf_first_7 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(cat)).wb_count))) { break '__kf_loop_7; }
                rc = _sde_rm_hw_blk_create(rm, cat, mmio, (((9 as i32)) as u32), ((*((((&raw mut (*(cat)).wb)) as *mut sde_wb_cfg)).wrapping_offset((i) as isize))).id, (((((((((&raw mut (*(cat)).wb)) as *mut sde_wb_cfg)).wrapping_offset((i) as isize))) as *mut sde_wb_cfg)) as *mut core::ffi::c_void));
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed: wb hw not available\n\0".as_ptr()) as *const u8), ((b"_sde_rm_hw_blk_create_new\0".as_ptr()) as *const u8), (881 as i32)) };
                    break '__lbl_fail;
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_8: bool = true;
            '__kf_loop_8: loop {
                if __kf_first_8 { __kf_first_8 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(cat)).ctl_count))) { break '__kf_loop_8; }
                rc = _sde_rm_hw_blk_create(rm, cat, mmio, (((5 as i32)) as u32), ((*((((&raw mut (*(cat)).ctl)) as *mut sde_ctl_cfg)).wrapping_offset((i) as isize))).id, (((((((((&raw mut (*(cat)).ctl)) as *mut sde_ctl_cfg)).wrapping_offset((i) as isize))) as *mut sde_ctl_cfg)) as *mut core::ffi::c_void));
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed: ctl hw not available\n\0".as_ptr()) as *const u8), ((b"_sde_rm_hw_blk_create_new\0".as_ptr()) as *const u8), (890 as i32)) };
                    break '__lbl_fail;
                }
            }
        }
        if ((*(cat)).hw_fence_rev) != 0 {
            if (_init_hw_fences(rm, ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(cat)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((42 as i32)) as u64), (((((&raw mut (*(cat)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((42 as i32)) as u64), (((((&raw mut (*(cat)).features)) as *mut u64)) as *const u64))) as i32) })) != 0, ((if ((*(cat)).soccp_ph) != 0 { (1 as i32) } else { (0 as i32) })) != 0, sde_kms)) != 0 {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        { {
}
_printk(((b"\x016[drm] failed to init hw-fences, disabling hw-fences\n\0".as_ptr()) as *const u8)) };
                    } else {
                        { {
}
_printk(((b"\x016[drm:%s:%d] failed to init hw-fences, disabling hw-fences\n\0".as_ptr()) as *const u8), ((b"_sde_rm_hw_blk_create_new\0".as_ptr()) as *const u8), (898 as i32)) };
                    }
                }
                (*(cat)).hw_fence_rev = (0 as u32);
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_9: bool = true;
            '__kf_loop_9: loop {
                if __kf_first_9 { __kf_first_9 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(cat)).cdm_count))) { break '__kf_loop_9; }
                rc = _sde_rm_hw_blk_create(rm, cat, mmio, (((6 as i32)) as u32), ((*((((&raw mut (*(cat)).cdm)) as *mut sde_cdm_cfg)).wrapping_offset((i) as isize))).id, (((((((((&raw mut (*(cat)).cdm)) as *mut sde_cdm_cfg)).wrapping_offset((i) as isize))) as *mut sde_cdm_cfg)) as *mut core::ffi::c_void));
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed: cdm hw not available\n\0".as_ptr()) as *const u8), ((b"_sde_rm_hw_blk_create_new\0".as_ptr()) as *const u8), (907 as i32)) };
                    break '__lbl_fail;
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_10: bool = true;
            '__kf_loop_10: loop {
                if __kf_first_10 { __kf_first_10 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(cat)).dnsc_blur_count))) { break '__kf_loop_10; }
                rc = _sde_rm_hw_blk_create(rm, cat, mmio, (((14 as i32)) as u32), ((*((((&raw mut (*(cat)).dnsc_blur)) as *mut sde_dnsc_blur_cfg)).wrapping_offset((i) as isize))).id, (((((((((&raw mut (*(cat)).dnsc_blur)) as *mut sde_dnsc_blur_cfg)).wrapping_offset((i) as isize))) as *mut sde_dnsc_blur_cfg)) as *mut core::ffi::c_void));
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed: dnsc_blur hw not available\n\0".as_ptr()) as *const u8), ((b"_sde_rm_hw_blk_create_new\0".as_ptr()) as *const u8), (916 as i32)) };
                    break '__lbl_fail;
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_11: bool = true;
            '__kf_loop_11: loop {
                if __kf_first_11 { __kf_first_11 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(cat)).qdss_count))) { break '__kf_loop_11; }
                rc = _sde_rm_hw_blk_create(rm, cat, mmio, (((13 as i32)) as u32), ((*((((&raw mut (*(cat)).qdss)) as *mut sde_qdss_cfg)).wrapping_offset((i) as isize))).id, (((((((((&raw mut (*(cat)).qdss)) as *mut sde_qdss_cfg)).wrapping_offset((i) as isize))) as *mut sde_qdss_cfg)) as *mut core::ffi::c_void));
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed: qdss hw not available\n\0".as_ptr()) as *const u8), ((b"_sde_rm_hw_blk_create_new\0".as_ptr()) as *const u8), (925 as i32)) };
                    break '__lbl_fail;
                }
            }
        }
    } // label: fail
    return rc;
    0 as i32
}

// source line 935
unsafe extern "C" fn _sde_rm_status_show(mut s: *mut seq_file, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rm: *mut sde_rm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm);
    let mut blk: *mut sde_rm_hw_blk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_hw_blk);
    let mut r#type: u32 = 0 as u32;
    let mut allocated: u32 = 0 as u32;
    let mut unallocated: u32 = 0 as u32;
    if (((!(!(s).is_null()))) || ((!(!((*(s)).private).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    rm = (((*(s)).private) as *mut sde_rm);
    {
        r#type = (((2 as i32)) as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = r#type; let __nv = (__old).wrapping_add(1); r#type = __nv; __old }; }
            if !(((r#type) < ((((15 as i32)) as u32)))) { break '__kf_loop_1; }
            allocated = (0 as u32);
            unallocated = (0 as u32);
            {
                blk = { {
}
((((((((*((((((((&raw mut (*(rm)).hw_blks)) as *mut list_head)).wrapping_offset((r#type) as isize))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_rm_hw_blk) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut sde_rm_hw_blk = { {
}
(((((((((*(blk)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_rm_hw_blk) }; blk = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(blk)).list)) as *mut list_head)) as *const list_head), (((((((((&raw mut (*(rm)).hw_blks)) as *mut list_head)).wrapping_offset((r#type) as isize))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    if (((!(!((*(blk)).rsvp).is_null()))) && ((!(!((*(blk)).rsvp_nxt).is_null())))) {
                        { let __old = unallocated; let __nv = (__old).wrapping_add(1); unallocated = __nv; __old };
                    } else {
                        { let __old = allocated; let __nv = (__old).wrapping_add(1); allocated = __nv; __old };
                    }
                }
            }
            seq_printf(s, ((b"type:%d blk:%s allocated:%d unallocated:%d\n\0".as_ptr()) as *const u8), r#type, (((((((&raw mut (sde_hw_blk_str))) as *mut [u8; 16])).wrapping_offset((r#type) as isize))) as *mut u8), allocated, unallocated);
        }
    }
    return (0 as i32);
}

// source line 961
unsafe extern "C" fn _sde_rm_debugfs_status_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    return single_open(file, Some(_sde_rm_status_show), (*(inode)).i_private);
}

// source line 967
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_rm_debugfs_init(mut sde_rm: *mut sde_rm, mut parent: *mut dentry) {
    static debugfs_rm_status_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(_sde_rm_debugfs_status_open);
__init.read = Some(seq_read);
__init } };
    debugfs_create_file_full(((b"rm_status\0".as_ptr()) as *const u8), (((256 as i32)) as u16), parent, ((sde_rm) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (debugfs_rm_status_fops))) as *const file_operations));
}

// source line 982
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_rm_init(mut rm: *mut sde_rm) -> i32 {
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut cat: *mut sde_mdss_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_mdss_cfg);
    let mut mmio: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut dev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut r#type: u32 = 0 as u32;
    let mut lm: *mut sde_lm_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_lm_cfg);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_fail: {
        sde_kms = { {
}
(((((((rm) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1992 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
        cat = (*(sde_kms)).catalog;
        mmio = (*(sde_kms)).mmio;
        dev = (*(sde_kms)).dev;
        rc = (0 as i32);
        if (((((((!(!(rm).is_null()))) || ((!(!(cat).is_null()))))) || ((!(!(mmio).is_null()))))) || ((!(!(dev).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid input params\n\0".as_ptr()) as *const u8), ((b"sde_rm_init\0".as_ptr()) as *const u8), (992 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        memset(((rm) as *mut core::ffi::c_void), (0 as i32), (352u64));
        {
            __mutex_init((((&raw mut (*(rm)).rm_lock)) as *mut mutex), ((b"&rm->rm_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
        }
        INIT_LIST_HEAD((((&raw mut (*(rm)).rsvps)) as *mut list_head));
        {
            r#type = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = r#type; let __nv = (__old).wrapping_add(1); r#type = __nv; __old }; }
                if !(((r#type) < ((((15 as i32)) as u32)))) { break '__kf_loop_1; }
                INIT_LIST_HEAD((((((((&raw mut (*(rm)).hw_blks)) as *mut list_head)).wrapping_offset((r#type) as isize))) as *mut list_head));
            }
        }
        (*(rm)).dev = dev;
        if (((*(cat)).ctl_rev) == ((((256 as i32)) as u32))) {
            (*(rm)).topology_tbl = (((&raw const (g_top_table_v1))) as *const sde_rm_topology_def);
        } else {
            (*(rm)).topology_tbl = (((&raw const (g_top_table))) as *const sde_rm_topology_def);
        }
        (*(rm)).hw_mdp = sde_hw_mdptop_init((((1 as i32)) as u32), mmio, ((cat) as *const sde_mdss_cfg));
        if IS_ERR_OR_NULL((((*(rm)).hw_mdp) as *const core::ffi::c_void)) {
            rc = ((__kforge_ptr_err((((*(rm)).hw_mdp) as *const core::ffi::c_void))) as i32);
            (*(rm)).hw_mdp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_mdp);
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed: mdp hw not available\n\0".as_ptr()) as *const u8), ((b"sde_rm_init\0".as_ptr()) as *const u8), (1017 as i32)) };
            break '__lbl_fail;
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(cat)).mixer_count))) { break '__kf_loop_2; }
                lm = (((((((&raw mut (*(cat)).mixer)) as *mut sde_lm_cfg)).wrapping_offset((i) as isize))) as *mut sde_lm_cfg);
                if (((*(lm)).pingpong) == ((((14 as i32)) as u32))) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]mixer %d without pingpong\n\0".as_ptr()) as *const u8), ((b"sde_rm_init\0".as_ptr()) as *const u8), (1026 as i32), (*(lm)).id) };
                    break '__lbl_fail;
                }
                rc = _sde_rm_hw_blk_create(rm, cat, mmio, (((2 as i32)) as u32), ((*((((&raw mut (*(cat)).mixer)) as *mut sde_lm_cfg)).wrapping_offset((i) as isize))).id, (((((((((&raw mut (*(cat)).mixer)) as *mut sde_lm_cfg)).wrapping_offset((i) as isize))) as *mut sde_lm_cfg)) as *mut core::ffi::c_void));
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed: lm hw not available\n\0".as_ptr()) as *const u8), ((b"sde_rm_init\0".as_ptr()) as *const u8), (1033 as i32)) };
                    break '__lbl_fail;
                }
                if (!(((*(rm)).lm_max_width) != 0)) {
                    (*(rm)).lm_max_width = (*((*(lm)).sblk)).maxwidth;
                } else {
                    if (((*(rm)).lm_max_width) != ((*((*(lm)).sblk)).maxwidth)) {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]unsupported: lm maxwidth differs\n\0".as_ptr()) as *const u8), ((b"sde_rm_init\0".as_ptr()) as *const u8), (1044 as i32)) };
                        if (((*(rm)).lm_max_width) > ((*((*(lm)).sblk)).maxwidth)) {
                            (*(rm)).lm_max_width = (*((*(lm)).sblk)).maxwidth;
                        }
                    }
                }
            }
        }
        rc = _sde_rm_hw_blk_create_new(rm, cat, mmio, sde_kms);
        if (!((rc) != 0)) {
            return (0 as i32);
        }
    } // label: fail
    sde_rm_destroy(rm);
    return rc;
    0 as i32
}

// source line 1060
unsafe extern "C" fn _sde_rm_check_lm(mut rm: *mut sde_rm, mut rsvp: *mut sde_rm_rsvp, mut reqs: *mut sde_rm_requirements, mut lm_cfg: *const sde_lm_cfg, mut lm: *mut sde_rm_hw_blk, mut dspp: *mut *mut sde_rm_hw_blk, mut ds: *mut *mut sde_rm_hw_blk, mut pp: *mut *mut sde_rm_hw_blk) -> bool {
    let mut is_valid_dspp: bool = false;
    let mut is_valid_ds: bool = false;
    let mut ret: bool = ((1 as i32)) != 0;
    is_valid_dspp = ((if (((*(lm_cfg)).dspp) != ((((5 as i32)) as u32))) { (1 as i32) } else { (0 as i32) })) != 0;
    is_valid_ds = ((if (((*(lm_cfg)).ds) != ((((5 as i32)) as u32))) { (1 as i32) } else { (0 as i32) })) != 0;
    if ((((((*(reqs)).top_ctrl) & ((4 as u64)))) != 0) && (((((*(reqs)).top_ctrl) & ((8 as u64)))) != 0)) {
        ret = (((((is_valid_dspp) as i32)) != 0) && ((((is_valid_ds) as i32)) != 0));
    } else {
        if ((((*(reqs)).top_ctrl) & ((4 as u64)))) != 0 {
            ret = is_valid_dspp;
        } else {
            if ((((*(reqs)).top_ctrl) & ((8 as u64)))) != 0 {
                ret = is_valid_ds;
            }
        }
    }
    if (!(ret)) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"fail:lm(%d)req_dspp(%d)dspp(%d)req_ds(%d)ds(%d)\n\0".as_ptr()) as *const u8), (*(lm_cfg)).id, ((((((*(reqs)).top_ctrl) & ((4 as u64)))) != 0) as i32), (*(lm_cfg)).dspp, ((((((*(reqs)).top_ctrl) & ((8 as u64)))) != 0) as i32), (*(lm_cfg)).ds);
            } else {
                (0 as i32);
            }
        }
        return ret;
    }
    return ((1 as i32)) != 0;
}

// source line 1100
unsafe extern "C" fn _sde_rm_reserve_dspp(mut rm: *mut sde_rm, mut rsvp: *mut sde_rm_rsvp, mut lm_cfg: *const sde_lm_cfg, mut lm: *mut sde_rm_hw_blk, mut dspp: *mut *mut sde_rm_hw_blk, mut reqs: *mut sde_rm_requirements) -> bool {
    let mut iter: sde_rm_hw_iter = core::mem::zeroed::<sde_rm_hw_iter>();
    if (((*(lm_cfg)).dspp) != ((((5 as i32)) as u32))) {
        sde_rm_init_hw_iter((((&raw mut (iter))) as *mut sde_rm_hw_iter), (0 as u32), (((3 as i32)) as u32));
        '__kf_loop_1: while _sde_rm_get_hw_locked(rm, (((&raw mut (iter))) as *mut sde_rm_hw_iter), ((1 as i32)) != 0) {
            if (((*((iter).blk)).id) == ((*(lm_cfg)).dspp)) {
                (*(dspp)) = (iter).blk;
                break '__kf_loop_1;
            }
        }
        if (!(!((*(dspp))).is_null())) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"lm %d failed to retrieve dspp %d\n\0".as_ptr()) as *const u8), (*(lm)).id, (*(lm_cfg)).dspp);
                } else {
                    (0 as i32);
                }
            }
            return ((0 as i32)) != 0;
        }
        if (!(_sde_rm_is_blk_available((*(dspp)), rsvp, reqs))) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"lm %d dspp %d already reserved\n\0".as_ptr()) as *const u8), (*(lm)).id, (*((*(dspp)))).id);
                } else {
                    (0 as i32);
                }
            }
            return ((0 as i32)) != 0;
        }
    }
    return ((1 as i32)) != 0;
}

// source line 1136
unsafe extern "C" fn _sde_rm_reserve_ds(mut rm: *mut sde_rm, mut rsvp: *mut sde_rm_rsvp, mut lm_cfg: *const sde_lm_cfg, mut lm: *mut sde_rm_hw_blk, mut ds: *mut *mut sde_rm_hw_blk, mut reqs: *mut sde_rm_requirements) -> bool {
    let mut iter: sde_rm_hw_iter = core::mem::zeroed::<sde_rm_hw_iter>();
    if (((*(lm_cfg)).ds) != ((((5 as i32)) as u32))) {
        sde_rm_init_hw_iter((((&raw mut (iter))) as *mut sde_rm_hw_iter), (0 as u32), (((4 as i32)) as u32));
        '__kf_loop_1: while _sde_rm_get_hw_locked(rm, (((&raw mut (iter))) as *mut sde_rm_hw_iter), ((1 as i32)) != 0) {
            if (((*((iter).blk)).id) == ((*(lm_cfg)).ds)) {
                (*(ds)) = (iter).blk;
                break '__kf_loop_1;
            }
        }
        if (!(!((*(ds))).is_null())) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"lm %d failed to retrieve ds %d\n\0".as_ptr()) as *const u8), (*(lm)).id, (*(lm_cfg)).ds);
                } else {
                    (0 as i32);
                }
            }
            return ((0 as i32)) != 0;
        }
        if (!(_sde_rm_is_blk_available((*(ds)), rsvp, reqs))) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"lm %d ds %d already reserved\n\0".as_ptr()) as *const u8), (*(lm)).id, (*((*(ds)))).id);
                } else {
                    (0 as i32);
                }
            }
            return ((0 as i32)) != 0;
        }
    }
    return ((1 as i32)) != 0;
}

// source line 1171
unsafe extern "C" fn _sde_rm_reserve_pp(mut rm: *mut sde_rm, mut rsvp: *mut sde_rm_rsvp, mut reqs: *mut sde_rm_requirements, mut lm_cfg: *const sde_lm_cfg, mut pp_cfg: *const sde_pingpong_cfg, mut lm: *mut sde_rm_hw_blk, mut dspp: *mut *mut sde_rm_hw_blk, mut ds: *mut *mut sde_rm_hw_blk, mut pp: *mut *mut sde_rm_hw_blk) -> bool {
    let mut iter: sde_rm_hw_iter = core::mem::zeroed::<sde_rm_hw_iter>();
    sde_rm_init_hw_iter((((&raw mut (iter))) as *mut sde_rm_hw_iter), (0 as u32), (((7 as i32)) as u32));
    '__kf_loop_1: while _sde_rm_get_hw_locked(rm, (((&raw mut (iter))) as *mut sde_rm_hw_iter), ((1 as i32)) != 0) {
        if (((*((iter).blk)).id) == ((*(lm_cfg)).pingpong)) {
            (*(pp)) = (iter).blk;
            break '__kf_loop_1;
        }
    }
    if (!(!((*(pp))).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to get pp on lm %d\n\0".as_ptr()) as *const u8), ((b"_sde_rm_reserve_pp\0".as_ptr()) as *const u8), (1193 as i32), (*(lm_cfg)).pingpong) };
        return ((0 as i32)) != 0;
    }
    if (!(_sde_rm_is_blk_available((*(pp)), rsvp, reqs))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"lm %d pp %d already reserved\n\0".as_ptr()) as *const u8), (*(lm)).id, (*((*(pp)))).id);
            } else {
                (0 as i32);
            }
        }
        (*(dspp)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_hw_blk);
        (*(ds)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_hw_blk);
        return ((0 as i32)) != 0;
    }
    pp_cfg = (*(to_sde_hw_pingpong((*((*(pp)))).hw))).caps;
    if (((((*((*(reqs)).topology)).top_name) == ((((10 as i32)) as u32)))) && ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(pp_cfg)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw const (*(pp_cfg)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw const (*(pp_cfg)).features)) as *const u64)) as *const u64))) as i32) })) != 0)))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"pp %d doesn't support ppsplit\n\0".as_ptr()) as *const u8), (*(pp_cfg)).id);
            } else {
                (0 as i32);
            }
        }
        (*(dspp)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_hw_blk);
        (*(ds)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_hw_blk);
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 1233
unsafe extern "C" fn _sde_rm_check_lm_and_get_connected_blks(mut rm: *mut sde_rm, mut rsvp: *mut sde_rm_rsvp, mut reqs: *mut sde_rm_requirements, mut lm: *mut sde_rm_hw_blk, mut dspp: *mut *mut sde_rm_hw_blk, mut ds: *mut *mut sde_rm_hw_blk, mut pp: *mut *mut sde_rm_hw_blk, mut primary_lm: *mut sde_rm_hw_blk, mut conn_lm_mask: u32) -> bool {
    let mut lm_cfg: *const sde_lm_cfg = (*(to_sde_hw_mixer((*(lm)).hw))).cap;
    let mut pp_cfg: *const sde_pingpong_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_pingpong_cfg);
    let mut ret: bool = false;
    let mut is_conn_primary: bool = false;
    let mut is_conn_secondary: bool = false;
    let mut lm_primary_pref: u32 = 0 as u32;
    let mut lm_secondary_pref: u32 = 0 as u32;
    let mut cwb_pref: u32 = 0 as u32;
    let mut dcwb_pref: u32 = 0 as u32;
    let mut cac_lb_pref: u32 = 0 as u32;
    let mut cac_primary_pref: u32 = 0 as u32;
    (*(dspp)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_hw_blk);
    (*(ds)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_hw_blk);
    (*(pp)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_hw_blk);
    lm_primary_pref = (((((*(lm_cfg)).features) & ((32 as u64)))) as u32);
    lm_secondary_pref = (((((*(lm_cfg)).features) & ((64 as u64)))) as u32);
    cwb_pref = (((((*(lm_cfg)).features) & ((128 as u64)))) as u32);
    dcwb_pref = (((((*(lm_cfg)).features) & ((256 as u64)))) as u32);
    is_conn_primary = ((if ((((*(reqs)).hw_res).display_type) == ((((1 as i32)) as u32))) { (1 as i32) } else { (0 as i32) })) != 0;
    is_conn_secondary = ((if ((((*(reqs)).hw_res).display_type) == ((((2 as i32)) as u32))) { (1 as i32) } else { (0 as i32) })) != 0;
    cac_lb_pref = (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(lm_cfg)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((15 as i32)) as u64), (((((&raw const (*(lm_cfg)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((15 as i32)) as u64), (((((&raw const (*(lm_cfg)).features)) as *const u64)) as *const u64))) as i32) })) as u32);
    cac_primary_pref = (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(lm_cfg)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((14 as i32)) as u64), (((((&raw const (*(lm_cfg)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((14 as i32)) as u64), (((((&raw const (*(lm_cfg)).features)) as *const u64)) as *const u64))) as i32) })) as u32);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"check lm %d: dspp %d ds %d pp %d features %ld disp type %d\n\0".as_ptr()) as *const u8), (*(lm_cfg)).id, (*(lm_cfg)).dspp, (*(lm_cfg)).ds, (*(lm_cfg)).pingpong, (*(lm_cfg)).features, ((((*(reqs)).hw_res).display_type) as i32));
        } else {
            (0 as i32);
        }
    }
    if !(primary_lm).is_null() {
        let mut prim_lm_cfg: *const sde_lm_cfg = (*(to_sde_hw_mixer((*(primary_lm)).hw))).cap;
        if (!((((generic_test_bit((((*(lm_cfg)).id) as u64), (((((&raw const (*(prim_lm_cfg)).lm_pair_mask)) as *const u64)) as *const u64))) as i32)) != 0)) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"lm %d not peer of lm %d\n\0".as_ptr()) as *const u8), (*(lm_cfg)).id, (*(prim_lm_cfg)).id);
                } else {
                    (0 as i32);
                }
            }
            return ((0 as i32)) != 0;
        }
    }
    if (((!((lm_primary_pref) != 0))) && ((!((lm_secondary_pref) != 0)))) {
        ret = _sde_rm_check_lm(rm, rsvp, reqs, lm_cfg, lm, dspp, ds, pp);
        if (!(ret)) {
            return ret;
        }
        if ((((((((*(reqs)).top_ctrl) & ((16 as u64)))) != 0) && ((!((cwb_pref) != 0))))) || (((((((*(reqs)).top_ctrl) & ((32 as u64)))) != 0) && ((!((dcwb_pref) != 0)))))) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"fail: cwb/dcwb supported lm not allocated\n\0".as_ptr()) as *const u8));
                } else {
                    (0 as i32);
                }
            }
            return ((0 as i32)) != 0;
        } else {
            if (((!(((((*(reqs)).top_ctrl) & ((32 as u64)))) != 0))) && ((dcwb_pref) != 0)) {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"fail: dcwb supported dummy lm incorrectly allocated\n\0".as_ptr()) as *const u8));
                    } else {
                        (0 as i32);
                    }
                }
                return ((0 as i32)) != 0;
            } else {
                if ((((((((((*(reqs)).top_ctrl) & ((32 as u64)))) != 0) && ((dcwb_pref) != 0))) && ((conn_lm_mask) != 0))) && ((((({ let __a: i32 = { let __v = (((conn_lm_mask) as i32)) as u32; if __v == 0 { 0i32 } else { (__v.trailing_zeros() + 1) as i32 } }; let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u32)) == ({ let __a: u32 = (((*(lm_cfg)).id).wrapping_add((((1 as i32)) as u32))); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })))) {
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"fail: dcwb:%d trying to match lm:%d\n\0".as_ptr()) as *const u8), (*(lm_cfg)).id, { let __v = (((conn_lm_mask) as i32)) as u32; if __v == 0 { 0i32 } else { (__v.trailing_zeros() + 1) as i32 } });
                        } else {
                            (0 as i32);
                        }
                    }
                    return ((0 as i32)) != 0;
                } else {
                    if ((((((*(reqs)).top_ctrl) & ((256 as u64)))) != 0) && ((!((cac_primary_pref) != 0)))) {
                        {
                            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"cac primary preference is not met,cac_prim_pref: %d lm_id: %d\n\0".as_ptr()) as *const u8), cac_primary_pref, (*(lm_cfg)).id);
                            } else {
                                (0 as i32);
                            }
                        }
                        return ((0 as i32)) != 0;
                    } else {
                        if ((((((*(reqs)).top_ctrl) & ((512 as u64)))) != 0) && ((!((cac_lb_pref) != 0)))) {
                            {
                                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"cac loopback preference is not met,cac_lb_pref: %d lm_id: %d\n\0".as_ptr()) as *const u8), cac_lb_pref, (*(lm_cfg)).id);
                                } else {
                                    (0 as i32);
                                }
                            }
                            return ((0 as i32)) != 0;
                        }
                    }
                }
            }
        }
    } else {
        if (((!(((((*(reqs)).top_ctrl) & ((512 as u64)))) != 0))) && ((((((!(is_conn_primary))) && ((lm_primary_pref) != 0))) || ((((!(is_conn_secondary))) && ((lm_secondary_pref) != 0)))))) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"display preference is not met. display_type: %d lm_features: %lx\n\0".as_ptr()) as *const u8), ((((*(reqs)).hw_res).display_type) as i32), (*(lm_cfg)).features);
                } else {
                    (0 as i32);
                }
            }
            return ((0 as i32)) != 0;
        } else {
            if ((((((*(reqs)).top_ctrl) & ((256 as u64)))) != 0) && ((!((cac_primary_pref) != 0)))) {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"cac primary preference is not met,cac_prim_pref: %d lm_id: %d\n\0".as_ptr()) as *const u8), cac_primary_pref, (*(lm_cfg)).id);
                    } else {
                        (0 as i32);
                    }
                }
                return ((0 as i32)) != 0;
            } else {
                if ((((((*(reqs)).top_ctrl) & ((512 as u64)))) != 0) && ((!((cac_lb_pref) != 0)))) {
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"cac loopback preference is not met,cac_lb_pref: %d lm_id: %d\n\0".as_ptr()) as *const u8), cac_lb_pref, (*(lm_cfg)).id);
                        } else {
                            (0 as i32);
                        }
                    }
                    return ((0 as i32)) != 0;
                }
            }
        }
    }
    if (!(_sde_rm_is_blk_available(lm, rsvp, reqs))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"lm %d already reserved\n\0".as_ptr()) as *const u8), (*(lm_cfg)).id);
            } else {
                (0 as i32);
            }
        }
        return ((0 as i32)) != 0;
    }
    ret = _sde_rm_reserve_dspp(rm, rsvp, lm_cfg, lm, dspp, reqs);
    if (!(ret)) {
        return ret;
    }
    ret = _sde_rm_reserve_ds(rm, rsvp, lm_cfg, lm, ds, reqs);
    if (!(ret)) {
        return ret;
    }
    ret = _sde_rm_reserve_pp(rm, rsvp, reqs, lm_cfg, pp_cfg, lm, dspp, ds, pp);
    if (!(ret)) {
        return ret;
    }
    return ((1 as i32)) != 0;
}

// source line 1355
unsafe extern "C" fn _sde_rm_reserve_lms(mut rm: *mut sde_rm, mut rsvp: *mut sde_rm_rsvp, mut reqs: *mut sde_rm_requirements, mut _lm_ids: *mut u8) -> i32 {
    let mut lm: [*mut sde_rm_hw_blk; 12] = core::mem::zeroed::<[*mut sde_rm_hw_blk; 12]>();
    let mut dspp: [*mut sde_rm_hw_blk; 12] = core::mem::zeroed::<[*mut sde_rm_hw_blk; 12]>();
    let mut ds: [*mut sde_rm_hw_blk; 12] = core::mem::zeroed::<[*mut sde_rm_hw_blk; 12]>();
    let mut pp: [*mut sde_rm_hw_blk; 12] = core::mem::zeroed::<[*mut sde_rm_hw_blk; 12]>();
    let mut iter_i: sde_rm_hw_iter = core::mem::zeroed::<sde_rm_hw_iter>();
    let mut iter_j: sde_rm_hw_iter = core::mem::zeroed::<sde_rm_hw_iter>();
    let mut lm_mask: u32 = (0 as u32);
    let mut conn_lm_mask: u32 = (0 as u32);
    let mut lm_count: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    if (!(((*((*(reqs)).topology)).num_lm) != 0)) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"invalid number of lm: %d\n\0".as_ptr()) as *const u8), (*((*(reqs)).topology)).num_lm);
            } else {
                (0 as i32);
            }
        }
        return (0 as i32);
    }
    if ((((*(reqs)).top_ctrl) & ((32 as u64)))) != 0 {
        conn_lm_mask = (*(reqs)).conn_lm_mask;
    }
    sde_rm_init_hw_iter((((&raw mut (iter_i))) as *mut sde_rm_hw_iter), (0 as u32), (((2 as i32)) as u32));
    '__kf_loop_1: while ((((lm_count) != ((*((*(reqs)).topology)).num_lm))) && ((((_sde_rm_get_hw_locked(rm, (((&raw mut (iter_i))) as *mut sde_rm_hw_iter), ((1 as i32)) != 0)) as i32)) != 0)) {
        if (((lm_mask) & ((((((1 as i32)) << (((*((iter_i).blk)).id) as u32))) as u32)))) != 0 {
            continue '__kf_loop_1;
        }
        (*((((&raw mut (lm))) as *mut *mut sde_rm_hw_blk)).wrapping_offset((lm_count) as isize)) = (iter_i).blk;
        (*((((&raw mut (dspp))) as *mut *mut sde_rm_hw_blk)).wrapping_offset((lm_count) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_hw_blk);
        (*((((&raw mut (ds))) as *mut *mut sde_rm_hw_blk)).wrapping_offset((lm_count) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_hw_blk);
        (*((((&raw mut (pp))) as *mut *mut sde_rm_hw_blk)).wrapping_offset((lm_count) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_hw_blk);
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"blk id = %d, _lm_ids[%d] = %d\n\0".as_ptr()) as *const u8), (*((iter_i).blk)).id, lm_count, (if !(_lm_ids).is_null() { (((*(_lm_ids).wrapping_offset((lm_count) as isize))) as i32) } else { ((1 as i32)).wrapping_neg() }));
            } else {
                (0 as i32);
            }
        }
        if ((!(_lm_ids).is_null()) && ((((*((*((((&raw mut (lm))) as *mut *mut sde_rm_hw_blk)).wrapping_offset((lm_count) as isize)))).id) != ((((*(_lm_ids).wrapping_offset((lm_count) as isize))) as u32))))) {
            continue '__kf_loop_1;
        }
        if (!(_sde_rm_check_lm_and_get_connected_blks(rm, rsvp, reqs, (*((((&raw mut (lm))) as *mut *mut sde_rm_hw_blk)).wrapping_offset((lm_count) as isize)), (((((((&raw mut (dspp))) as *mut *mut sde_rm_hw_blk)).wrapping_offset((lm_count) as isize))) as *mut *mut sde_rm_hw_blk), (((((((&raw mut (ds))) as *mut *mut sde_rm_hw_blk)).wrapping_offset((lm_count) as isize))) as *mut *mut sde_rm_hw_blk), (((((((&raw mut (pp))) as *mut *mut sde_rm_hw_blk)).wrapping_offset((lm_count) as isize))) as *mut *mut sde_rm_hw_blk), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_hw_blk), conn_lm_mask))) {
            continue '__kf_loop_1;
        }
        { let __old = lm_mask; let __nv = (__old | ((((((1 as i32)) << (((*((iter_i).blk)).id) as u32))) as u32))); lm_mask = __nv; __nv };
        { let __old = lm_count; let __nv = (__old).wrapping_add(1); lm_count = __nv; __nv };
        if ((lm_count) == ((*((*(reqs)).topology)).num_lm)) {
            break '__kf_loop_1;
        }
        if ((((*(reqs)).top_ctrl) & ((32 as u64)))) != 0 {
            conn_lm_mask = ((((((conn_lm_mask) as u64)) & ((!((((1 as u64)) << (((({ let __v = (((conn_lm_mask) as i32)) as u32; if __v == 0 { 0i32 } else { (__v.trailing_zeros() + 1) as i32 } }).wrapping_sub((1 as i32)))) as u32))))))) as u32);
        }
        sde_rm_init_hw_iter((((&raw mut (iter_j))) as *mut sde_rm_hw_iter), (0 as u32), (((2 as i32)) as u32));
        '__kf_loop_2: while _sde_rm_get_hw_locked(rm, (((&raw mut (iter_j))) as *mut sde_rm_hw_iter), ((1 as i32)) != 0) {
            if (((lm_mask) & ((((((1 as i32)) << (((*((iter_j).blk)).id) as u32))) as u32)))) != 0 {
                continue '__kf_loop_2;
            }
            (*((((&raw mut (lm))) as *mut *mut sde_rm_hw_blk)).wrapping_offset((lm_count) as isize)) = (iter_j).blk;
            (*((((&raw mut (dspp))) as *mut *mut sde_rm_hw_blk)).wrapping_offset((lm_count) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_hw_blk);
            (*((((&raw mut (ds))) as *mut *mut sde_rm_hw_blk)).wrapping_offset((lm_count) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_hw_blk);
            (*((((&raw mut (pp))) as *mut *mut sde_rm_hw_blk)).wrapping_offset((lm_count) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_hw_blk);
            if (!(_sde_rm_check_lm_and_get_connected_blks(rm, rsvp, reqs, (iter_j).blk, (((((((&raw mut (dspp))) as *mut *mut sde_rm_hw_blk)).wrapping_offset((lm_count) as isize))) as *mut *mut sde_rm_hw_blk), (((((((&raw mut (ds))) as *mut *mut sde_rm_hw_blk)).wrapping_offset((lm_count) as isize))) as *mut *mut sde_rm_hw_blk), (((((((&raw mut (pp))) as *mut *mut sde_rm_hw_blk)).wrapping_offset((lm_count) as isize))) as *mut *mut sde_rm_hw_blk), (iter_i).blk, conn_lm_mask))) {
                continue '__kf_loop_2;
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"blk id = %d, _lm_ids[%d] = %d\n\0".as_ptr()) as *const u8), (*((iter_j).blk)).id, lm_count, (if !(_lm_ids).is_null() { (((*(_lm_ids).wrapping_offset((lm_count) as isize))) as i32) } else { ((1 as i32)).wrapping_neg() }));
                } else {
                    (0 as i32);
                }
            }
            if ((!(_lm_ids).is_null()) && ((((*((*((((&raw mut (lm))) as *mut *mut sde_rm_hw_blk)).wrapping_offset((lm_count) as isize)))).id) != ((((*(_lm_ids).wrapping_offset((lm_count) as isize))) as u32))))) {
                continue '__kf_loop_2;
            }
            { let __old = lm_mask; let __nv = (__old | ((((((1 as i32)) << (((*((iter_j).blk)).id) as u32))) as u32))); lm_mask = __nv; __nv };
            { let __old = lm_count; let __nv = (__old).wrapping_add(1); lm_count = __nv; __nv };
            if ((((*(reqs)).top_ctrl) & ((32 as u64)))) != 0 {
                conn_lm_mask = ((((((conn_lm_mask) as u64)) & ((!((((1 as u64)) << (((({ let __v = (((conn_lm_mask) as i32)) as u32; if __v == 0 { 0i32 } else { (__v.trailing_zeros() + 1) as i32 } }).wrapping_sub((1 as i32)))) as u32))))))) as u32);
            }
            break '__kf_loop_2;
        }
        if (!(!((iter_j).hw).is_null())) {
            { let __old = lm_mask; let __nv = (__old & ((((!((((1 as i32)) << (((*((iter_i).blk)).id) as u32))))) as u32))); lm_mask = __nv; __nv };
            { let __old = lm_count; let __nv = (__old).wrapping_sub(1); lm_count = __nv; __nv };
        }
    }
    if ((lm_count) != ((*((*(reqs)).topology)).num_lm)) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"unable to find appropriate mixers\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        return ((119 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (lm_count))) { break '__kf_loop_3; }
            (*((*((((&raw mut (lm))) as *mut *mut sde_rm_hw_blk)).wrapping_offset((i) as isize)))).rsvp_nxt = rsvp;
            (*((*((((&raw mut (pp))) as *mut *mut sde_rm_hw_blk)).wrapping_offset((i) as isize)))).rsvp_nxt = rsvp;
            if !((*((((&raw mut (dspp))) as *mut *mut sde_rm_hw_blk)).wrapping_offset((i) as isize))).is_null() {
                (*((*((((&raw mut (dspp))) as *mut *mut sde_rm_hw_blk)).wrapping_offset((i) as isize)))).rsvp_nxt = rsvp;
            }
            if !((*((((&raw mut (ds))) as *mut *mut sde_rm_hw_blk)).wrapping_offset((i) as isize))).is_null() {
                (*((*((((&raw mut (ds))) as *mut *mut sde_rm_hw_blk)).wrapping_offset((i) as isize)))).rsvp_nxt = rsvp;
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_rm_reserve_lms\0".as_ptr()) as *const u8), (1473 as i32), ((-1i128) as i32), (*((*((((&raw mut (lm))) as *mut *mut sde_rm_hw_blk)).wrapping_offset((i) as isize)))).r#type, (*(rsvp)).enc_id, (*((*((((&raw mut (lm))) as *mut *mut sde_rm_hw_blk)).wrapping_offset((i) as isize)))).id, (*((*((((&raw mut (pp))) as *mut *mut sde_rm_hw_blk)).wrapping_offset((i) as isize)))).id, (if !((*((((&raw mut (dspp))) as *mut *mut sde_rm_hw_blk)).wrapping_offset((i) as isize))).is_null() { (*((*((((&raw mut (dspp))) as *mut *mut sde_rm_hw_blk)).wrapping_offset((i) as isize)))).id } else { (0 as u32) }), (if !((*((((&raw mut (ds))) as *mut *mut sde_rm_hw_blk)).wrapping_offset((i) as isize))).is_null() { (*((*((((&raw mut (ds))) as *mut *mut sde_rm_hw_blk)).wrapping_offset((i) as isize)))).id } else { (0 as u32) }), (3235823343 as u32));
        }
    }
    if (((*((*(reqs)).topology)).top_name) == ((((10 as i32)) as u32))) {
        rc = ((119 as i32)).wrapping_neg();
        sde_rm_init_hw_iter((((&raw mut (iter_i))) as *mut sde_rm_hw_iter), (0 as u32), (((7 as i32)) as u32));
        '__kf_loop_4: while _sde_rm_get_hw_locked(rm, (((&raw mut (iter_i))) as *mut sde_rm_hw_iter), ((1 as i32)) != 0) {
            let mut pp: *const sde_hw_pingpong = ((to_sde_hw_pingpong((*((iter_i).blk)).hw)) as *const sde_hw_pingpong);
            let mut pp_cfg: *const sde_pingpong_cfg = (*(pp)).caps;
            if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(pp_cfg)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw const (*(pp_cfg)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw const (*(pp_cfg)).features)) as *const u64)) as *const u64))) as i32) })) != 0)) {
                continue '__kf_loop_4;
            }
            if ((((!((*((iter_i).blk)).rsvp).is_null()) && ((((*((*((iter_i).blk)).rsvp)).enc_id) != ((*(rsvp)).enc_id))))) || (((!((*((iter_i).blk)).rsvp_nxt).is_null()) && ((((*((*((iter_i).blk)).rsvp_nxt)).enc_id) != ((*(rsvp)).enc_id)))))) {
                continue '__kf_loop_4;
            }
            (*((iter_i).blk)).rsvp_nxt = rsvp;
            rc = (0 as i32);
            break '__kf_loop_4;
        }
    }
    return rc;
}

// source line 1499
unsafe extern "C" fn _sde_rm_reserve_ctls(mut rm: *mut sde_rm, mut rsvp: *mut sde_rm_rsvp, mut reqs: *mut sde_rm_requirements, mut top: *const sde_rm_topology_def, mut _ctl_ids: *mut u8) -> i32 {
    let mut ctls: [*mut sde_rm_hw_blk; 12] = core::mem::zeroed::<[*mut sde_rm_hw_blk; 12]>();
    let mut iter: sde_rm_hw_iter = core::mem::zeroed::<sde_rm_hw_iter>();
    let mut curr: sde_rm_hw_iter = core::mem::zeroed::<sde_rm_hw_iter>();
    let mut i: i32 = (0 as i32);
    if (!(((*(top)).num_ctl) != 0)) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"invalid number of ctl: %d\n\0".as_ptr()) as *const u8), (*(top)).num_ctl);
            } else {
                (0 as i32);
            }
        }
        return (0 as i32);
    }
    memset((((((&raw mut (ctls))) as *mut [*mut sde_rm_hw_blk; 12])) as *mut core::ffi::c_void), (0 as i32), (96u64));
    sde_rm_init_hw_iter((((&raw mut (curr))) as *mut sde_rm_hw_iter), (*(rsvp)).enc_id, (((5 as i32)) as u32));
    sde_rm_init_hw_iter((((&raw mut (iter))) as *mut sde_rm_hw_iter), (0 as u32), (((5 as i32)) as u32));
    '__kf_loop_1: while _sde_rm_get_hw_locked(rm, (((&raw mut (iter))) as *mut sde_rm_hw_iter), ((1 as i32)) != 0) {
        let mut ctl: *const sde_hw_ctl = ((to_sde_hw_ctl((*((iter).blk)).hw)) as *const sde_hw_ctl);
        let mut features: u64 = (*((*(ctl)).caps)).features;
        let mut has_split_display: bool = false;
        let mut has_ppsplit: bool = false;
        let mut primary_pref: bool = false;
        if ((((!((*((iter).blk)).rsvp).is_null()) && ((((*((*((iter).blk)).rsvp)).enc_id) != ((*(rsvp)).enc_id))))) || (((!((*((iter).blk)).rsvp_nxt).is_null()) && ((((*((*((iter).blk)).rsvp_nxt)).enc_id) != ((*(rsvp)).enc_id)))))) {
            continue '__kf_loop_1;
        }
        has_split_display = ((((2 as u64)) & (features))) != 0;
        has_ppsplit = ((((4 as u64)) & (features))) != 0;
        primary_pref = ((((8 as u64)) & (features))) != 0;
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"ctl %d caps 0x%lX\n\0".as_ptr()) as *const u8), (*((iter).blk)).id, features);
            } else {
                (0 as i32);
            }
        }
        if (((!(primary_pref))) && ((!(!(_ctl_ids).is_null())))) {
            if (((((*(top)).needs_split_display) as i32)) != (((has_split_display) as i32))) {
                continue '__kf_loop_1;
            }
            if (((((*(top)).top_name) == ((((10 as i32)) as u32)))) && ((!(has_ppsplit)))) {
                continue '__kf_loop_1;
            }
        } else {
            if (((((!(((((((*(reqs)).hw_res).display_type) == ((((1 as i32)) as u32)))) && ((((primary_pref) as i32)) != 0))))) && ((!(!(_ctl_ids).is_null()))))) && ((!(((((*(reqs)).top_ctrl) & ((512 as u64)))) != 0)))) {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"display pref not met. display_type: %d primary_pref: %d\n\0".as_ptr()) as *const u8), ((*(reqs)).hw_res).display_type, ((primary_pref) as i32));
                    } else {
                        (0 as i32);
                    }
                }
                continue '__kf_loop_1;
            }
        }
        if (((((_sde_rm_get_hw_locked(rm, (((&raw mut (curr))) as *mut sde_rm_hw_iter), ((1 as i32)) != 0)) as i32)) != 0) && ((((*((curr).blk)).id) != ((*((iter).blk)).id)))) {
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_rm_reserve_ctls\0".as_ptr()) as *const u8), (1554 as i32), ((-1i128) as i32), (*((curr).blk)).id, (*((iter).blk)).id, (13107 as i32), (3235823343 as u32));
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"ctl in use:%d avoiding new:%d\n\0".as_ptr()) as *const u8), (*((curr).blk)).id, (*((iter).blk)).id);
                } else {
                    (0 as i32);
                }
            }
            continue '__kf_loop_1;
        }
        (*((((&raw mut (ctls))) as *mut *mut sde_rm_hw_blk)).wrapping_offset((i) as isize)) = (iter).blk;
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"blk id = %d, _ctl_ids[%d] = %d\n\0".as_ptr()) as *const u8), (*((iter).blk)).id, i, (if !(_ctl_ids).is_null() { (((*(_ctl_ids).wrapping_offset((i) as isize))) as i32) } else { ((1 as i32)).wrapping_neg() }));
            } else {
                (0 as i32);
            }
        }
        if ((!(_ctl_ids).is_null()) && ((((*((*((((&raw mut (ctls))) as *mut *mut sde_rm_hw_blk)).wrapping_offset((i) as isize)))).id) != ((((*(_ctl_ids).wrapping_offset((i) as isize))) as u32))))) {
            continue '__kf_loop_1;
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"ctl %d match\n\0".as_ptr()) as *const u8), (*((iter).blk)).id);
            } else {
                (0 as i32);
            }
        }
        if (({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }) == ((*(top)).num_ctl)) {
            break '__kf_loop_1;
        }
    }
    if ((i) != ((*(top)).num_ctl)) {
        return ((119 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u64)) < ((12 as u64)))) && (((i) < ((*(top)).num_ctl))))) { break '__kf_loop_2; }
            (*((*((((&raw mut (ctls))) as *mut *mut sde_rm_hw_blk)).wrapping_offset((i) as isize)))).rsvp_nxt = rsvp;
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_rm_reserve_ctls\0".as_ptr()) as *const u8), (1579 as i32), ((-1i128) as i32), (*((*((((&raw mut (ctls))) as *mut *mut sde_rm_hw_blk)).wrapping_offset((i) as isize)))).r#type, (*(rsvp)).enc_id, (*((*((((&raw mut (ctls))) as *mut *mut sde_rm_hw_blk)).wrapping_offset((i) as isize)))).id, (3235823343 as u32));
        }
    }
    return (0 as i32);
}

// source line 1585
unsafe extern "C" fn _sde_rm_check_dsc(mut rm: *mut sde_rm, mut rsvp: *mut sde_rm_rsvp, mut dsc: *mut sde_rm_hw_blk, mut paired_dsc: *mut sde_rm_hw_blk, mut pp_blk: *mut sde_rm_hw_blk) -> bool {
    let mut dsc_cfg: *const sde_dsc_cfg = (*(to_sde_hw_dsc((*(dsc)).hw))).caps;
    if ((((!((*(dsc)).rsvp).is_null()) && ((((*((*(dsc)).rsvp)).enc_id) != ((*(rsvp)).enc_id))))) || (((!((*(dsc)).rsvp_nxt).is_null()) && ((((*((*(dsc)).rsvp_nxt)).enc_id) != ((*(rsvp)).enc_id)))))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"dsc %d already reserved\n\0".as_ptr()) as *const u8), (*(dsc_cfg)).id);
            } else {
                (0 as i32);
            }
        }
        return ((0 as i32)) != 0;
    }
    if (((!(!(pp_blk).is_null()))) || ((!((({ let __a: u32 = (*(pp_blk)).id; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) == ({ let __a: u32 = (*(dsc)).id; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })))))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"dsc %d can't match of pp %d\n\0".as_ptr()) as *const u8), (*(dsc_cfg)).id, (if !(pp_blk).is_null() { (*(pp_blk)).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            } else {
                (0 as i32);
            }
        }
        return ((0 as i32)) != 0;
    }
    if !(paired_dsc).is_null() {
        let mut paired_dsc_cfg: *const sde_dsc_cfg = (*(to_sde_hw_dsc((*(paired_dsc)).hw))).caps;
        if (!((((generic_test_bit((((*(dsc_cfg)).id) as u64), (((((&raw const (*(paired_dsc_cfg)).dsc_pair_mask)) as *const u64)) as *const u64))) as i32)) != 0)) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"dsc %d not peer of dsc %d\n\0".as_ptr()) as *const u8), (*(dsc_cfg)).id, (*(paired_dsc_cfg)).id);
                } else {
                    (0 as i32);
                }
            }
            return ((0 as i32)) != 0;
        }
    }
    return ((1 as i32)) != 0;
}

// source line 1624
unsafe extern "C" fn _sde_rm_check_vdc(mut rm: *mut sde_rm, mut rsvp: *mut sde_rm_rsvp, mut vdc: *mut sde_rm_hw_blk) -> bool {
    let mut vdc_cfg: *const sde_vdc_cfg = (*(to_sde_hw_vdc((*(vdc)).hw))).caps;
    if ((((!((*(vdc)).rsvp).is_null()) && ((((*((*(vdc)).rsvp)).enc_id) != ((*(rsvp)).enc_id))))) || (((!((*(vdc)).rsvp_nxt).is_null()) && ((((*((*(vdc)).rsvp_nxt)).enc_id) != ((*(rsvp)).enc_id)))))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"vdc %d already reserved\n\0".as_ptr()) as *const u8), (*(vdc_cfg)).id);
            } else {
                (0 as i32);
            }
        }
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 1639
unsafe extern "C" fn sde_rm_get_rsvp_nxt_hw_blks(mut rm: *mut sde_rm, mut rsvp: *mut sde_rm_rsvp, mut r#type: i32, mut blk_arr: *mut *mut sde_rm_hw_blk, mut list_forward: bool) {
    let mut blk: *mut sde_rm_hw_blk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_hw_blk);
    let mut i: i32 = (0 as i32);
    if list_forward {
        {
            blk = { {
}
((((((((*((((((((&raw mut (*(rm)).hw_blks)) as *mut list_head)).wrapping_offset((r#type) as isize))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_rm_hw_blk) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sde_rm_hw_blk = { {
}
(((((((((*(blk)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_rm_hw_blk) }; blk = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(blk)).list)) as *mut list_head)) as *const list_head), (((((((((&raw mut (*(rm)).hw_blks)) as *mut list_head)).wrapping_offset((r#type) as isize))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if ((!((*(blk)).rsvp_nxt).is_null()) && ((((*((*(blk)).rsvp_nxt)).seq) == ((*(rsvp)).seq)))) {
                    (*(blk_arr).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = blk;
                }
            }
        }
    } else {
        {
            blk = { {
}
((((((((*((((((((&raw mut (*(rm)).hw_blks)) as *mut list_head)).wrapping_offset((r#type) as isize))) as *mut list_head))).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_rm_hw_blk) };
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut sde_rm_hw_blk = { {
}
(((((((((*(blk)).list).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_rm_hw_blk) }; blk = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(blk)).list)) as *mut list_head)) as *const list_head), (((((((((&raw mut (*(rm)).hw_blks)) as *mut list_head)).wrapping_offset((r#type) as isize))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                if ((!((*(blk)).rsvp_nxt).is_null()) && ((((*((*(blk)).rsvp_nxt)).seq) == ((*(rsvp)).seq)))) {
                    (*(blk_arr).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = blk;
                }
            }
        }
    }
}

// source line 1664
unsafe extern "C" fn _sde_rm_reserve_dsc(mut rm: *mut sde_rm, mut rsvp: *mut sde_rm_rsvp, mut reqs: *mut sde_rm_requirements, mut _dsc_ids: *mut u8) -> i32 {
    let mut iter_i: sde_rm_hw_iter = core::mem::zeroed::<sde_rm_hw_iter>();
    let mut iter_j: sde_rm_hw_iter = core::mem::zeroed::<sde_rm_hw_iter>();
    let mut dsc: [*mut sde_rm_hw_blk; 12] = core::mem::zeroed::<[*mut sde_rm_hw_blk; 12]>();
    let mut reserve_mask: u32 = (0 as u32);
    let mut pp: [*mut sde_rm_hw_blk; 12] = core::mem::zeroed::<[*mut sde_rm_hw_blk; 12]>();
    let mut alloc_count: i32 = (0 as i32);
    let mut num_dsc_enc: i32 = 0 as i32;
    let mut dsc_info: *mut msm_display_dsc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_dsc_info);
    let mut list_forward: bool = ((0 as i32)) != 0;
    let mut encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut i: i32 = 0 as i32;
    if (((*(((*(reqs)).hw_res).comp_info)).comp_type) != ((((1 as i32)) as u32))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"compression blk dsc not required\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        return (0 as i32);
    }
    num_dsc_enc = (*((*(reqs)).topology)).num_comp_enc;
    dsc_info = (((&raw mut (*(((*(reqs)).hw_res).comp_info)).dsc_info)) as *mut msm_display_dsc_info);
    if (((!((num_dsc_enc) != 0))) || ((!(!(dsc_info).is_null())))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"invalid topoplogy params: %d, %d\n\0".as_ptr()) as *const u8), num_dsc_enc, (((!(((dsc_info) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_dsc_info)))))) as i32));
            } else {
                (0 as i32);
            }
        }
        return (0 as i32);
    }
    sde_rm_init_hw_iter((((&raw mut (iter_i))) as *mut sde_rm_hw_iter), (0 as u32), (((10 as i32)) as u32));
    {
        encoder = { {
}
((((((((*((((&raw mut ((*((*(rm)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(encoder)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; encoder = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(encoder)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(rm)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((((*(encoder)).base).id) == ((*(rsvp)).enc_id)) {
                list_forward = sde_encoder_is_dsi_display(encoder);
            }
        }
    }
    sde_rm_get_rsvp_nxt_hw_blks(rm, rsvp, (7 as i32), (((&raw mut (pp))) as *mut *mut sde_rm_hw_blk), list_forward);
    '__kf_loop_2: while ((((alloc_count) != (num_dsc_enc))) && ((((_sde_rm_get_hw_locked(rm, (((&raw mut (iter_i))) as *mut sde_rm_hw_iter), list_forward)) as i32)) != 0)) {
        let mut req_index: i32 = (if (((list_forward) as i32)) != 0 { alloc_count } else { ((((num_dsc_enc).wrapping_sub(alloc_count))).wrapping_sub((1 as i32))) });
        let mut hw_dsc: *const sde_hw_dsc = ((to_sde_hw_dsc((*((iter_i).blk)).hw)) as *const sde_hw_dsc);
        let mut features: u64 = (*((*(hw_dsc)).caps)).features;
        let mut has_422_420_support: bool = ((((16 as u64)) & (features))) != 0;
        if (((reserve_mask) & ((((((1 as i32)) << (((*((iter_i).blk)).id) as u32))) as u32)))) != 0 {
            continue '__kf_loop_2;
        }
        if ((!(_dsc_ids).is_null()) && ((((*((iter_i).blk)).id) != ((((*(_dsc_ids).wrapping_offset((req_index) as isize))) as u32))))) {
            continue '__kf_loop_2;
        }
        if (((((!(!(_dsc_ids).is_null()))) && ((((((((*(dsc_info)).config).native_422) as i32)) != 0) || ((((((*(dsc_info)).config).native_420) as i32)) != 0))))) && ((!(has_422_420_support)))) {
            continue '__kf_loop_2;
        }
        if (!(_sde_rm_check_dsc(rm, rsvp, (iter_i).blk, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_hw_blk), (*((((&raw mut (pp))) as *mut *mut sde_rm_hw_blk)).wrapping_offset((alloc_count) as isize))))) {
            continue '__kf_loop_2;
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"blk id = %d, _dsc_ids[%d] = %d\n\0".as_ptr()) as *const u8), (*((iter_i).blk)).id, alloc_count, (if !(_dsc_ids).is_null() { (((*(_dsc_ids).wrapping_offset((req_index) as isize))) as i32) } else { ((1 as i32)).wrapping_neg() }));
            } else {
                (0 as i32);
            }
        }
        if ((((alloc_count) >= ((1 as i32)))) && ((({ let mut __x: i32 = (((((*((*((((&raw mut (dsc))) as *mut *mut sde_rm_hw_blk)).wrapping_offset((((alloc_count).wrapping_sub((1 as i32)))) as isize)))).id).wrapping_sub((*((iter_i).blk)).id))) as i32);
(if ((__x) < ((0 as i32))) { (__x).wrapping_neg() } else { __x }) }) != ((1 as i32))))) {
            reserve_mask = (0 as u32);
            alloc_count = (0 as i32);
        }
        { let __old = reserve_mask; let __nv = (__old | ((((((1 as i32)) << (((*((iter_i).blk)).id) as u32))) as u32))); reserve_mask = __nv; __nv };
        (*((((&raw mut (dsc))) as *mut *mut sde_rm_hw_blk)).wrapping_offset(({ let __old = alloc_count; let __nv = (__old).wrapping_add(1); alloc_count = __nv; __old }) as isize)) = (iter_i).blk;
        if ((alloc_count) == (num_dsc_enc)) {
            break '__kf_loop_2;
        }
        sde_rm_init_hw_iter((((&raw mut (iter_j))) as *mut sde_rm_hw_iter), (0 as u32), (((10 as i32)) as u32));
        '__kf_loop_3: while _sde_rm_get_hw_locked(rm, (((&raw mut (iter_j))) as *mut sde_rm_hw_iter), list_forward) {
            req_index = (if (((list_forward) as i32)) != 0 { alloc_count } else { ((((num_dsc_enc).wrapping_sub(alloc_count))).wrapping_sub((1 as i32))) });
            if (((reserve_mask) & ((((((1 as i32)) << (((*((iter_j).blk)).id) as u32))) as u32)))) != 0 {
                continue '__kf_loop_3;
            }
            if ((!(_dsc_ids).is_null()) && ((((*((iter_j).blk)).id) != ((((*(_dsc_ids).wrapping_offset((req_index) as isize))) as u32))))) {
                continue '__kf_loop_3;
            }
            if (!(_sde_rm_check_dsc(rm, rsvp, (iter_j).blk, (iter_i).blk, (*((((&raw mut (pp))) as *mut *mut sde_rm_hw_blk)).wrapping_offset((alloc_count) as isize))))) {
                continue '__kf_loop_3;
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"blk id = %d, _dsc_ids[%d] = %d\n\0".as_ptr()) as *const u8), (*((iter_j).blk)).id, alloc_count, (if !(_dsc_ids).is_null() { (((*(_dsc_ids).wrapping_offset((req_index) as isize))) as i32) } else { ((1 as i32)).wrapping_neg() }));
                } else {
                    (0 as i32);
                }
            }
            { let __old = reserve_mask; let __nv = (__old | ((((((1 as i32)) << (((*((iter_j).blk)).id) as u32))) as u32))); reserve_mask = __nv; __nv };
            (*((((&raw mut (dsc))) as *mut *mut sde_rm_hw_blk)).wrapping_offset(({ let __old = alloc_count; let __nv = (__old).wrapping_add(1); alloc_count = __nv; __old }) as isize)) = (iter_j).blk;
            break '__kf_loop_3;
        }
        if (!(!((iter_j).hw).is_null())) {
            { let __old = reserve_mask; let __nv = (__old & ((((!((((1 as i32)) << (((*((iter_i).blk)).id) as u32))))) as u32))); reserve_mask = __nv; __nv };
            { let __old = alloc_count; let __nv = (__old).wrapping_sub(1); alloc_count = __nv; __nv };
        }
    }
    if ((alloc_count) != (num_dsc_enc)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]couldn't reserve %d dsc blocks for enc id %d\n\0".as_ptr()) as *const u8), ((b"_sde_rm_reserve_dsc\0".as_ptr()) as *const u8), (1781 as i32), num_dsc_enc, (*(rsvp)).enc_id) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (alloc_count))) { break '__kf_loop_4; }
            if (!(!((*((((&raw mut (dsc))) as *mut *mut sde_rm_hw_blk)).wrapping_offset((i) as isize))).is_null())) {
                break '__kf_loop_4;
            }
            (*((*((((&raw mut (dsc))) as *mut *mut sde_rm_hw_blk)).wrapping_offset((i) as isize)))).rsvp_nxt = rsvp;
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_rm_reserve_dsc\0".as_ptr()) as *const u8), (1791 as i32), ((-1i128) as i32), (*((*((((&raw mut (dsc))) as *mut *mut sde_rm_hw_blk)).wrapping_offset((i) as isize)))).r#type, (*(rsvp)).enc_id, (*((*((((&raw mut (dsc))) as *mut *mut sde_rm_hw_blk)).wrapping_offset((i) as isize)))).id, (3235823343 as u32));
        }
    }
    return (0 as i32);
}

// source line 1797
unsafe extern "C" fn _sde_rm_reserve_vdc(mut rm: *mut sde_rm, mut rsvp: *mut sde_rm_rsvp, mut reqs: *mut sde_rm_requirements, mut top: *const sde_rm_topology_def, mut _vdc_ids: *mut u8) -> i32 {
    let mut iter_i: sde_rm_hw_iter = core::mem::zeroed::<sde_rm_hw_iter>();
    let mut vdc: [*mut sde_rm_hw_blk; 12] = core::mem::zeroed::<[*mut sde_rm_hw_blk; 12]>();
    let mut alloc_count: i32 = (0 as i32);
    let mut num_vdc_enc: i32 = (*(top)).num_comp_enc;
    let mut i: i32 = 0 as i32;
    if (!(((*(top)).num_comp_enc) != 0)) {
        return (0 as i32);
    }
    if (((*(((*(reqs)).hw_res).comp_info)).comp_type) != ((((2 as i32)) as u32))) {
        return (0 as i32);
    }
    sde_rm_init_hw_iter((((&raw mut (iter_i))) as *mut sde_rm_hw_iter), (0 as u32), (((11 as i32)) as u32));
    '__kf_loop_1: while ((((alloc_count) != (num_vdc_enc))) && ((((_sde_rm_get_hw_locked(rm, (((&raw mut (iter_i))) as *mut sde_rm_hw_iter), ((1 as i32)) != 0)) as i32)) != 0)) {
        memset((((((&raw mut (vdc))) as *mut [*mut sde_rm_hw_blk; 12])) as *mut core::ffi::c_void), (0 as i32), (96u64));
        alloc_count = (0 as i32);
        if ((!(_vdc_ids).is_null()) && ((((*((iter_i).blk)).id) != ((((*(_vdc_ids).wrapping_offset((alloc_count) as isize))) as u32))))) {
            continue '__kf_loop_1;
        }
        if (!(_sde_rm_check_vdc(rm, rsvp, (iter_i).blk))) {
            continue '__kf_loop_1;
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"blk id = %d, _vdc_ids[%d] = %d\n\0".as_ptr()) as *const u8), (*((iter_i).blk)).id, alloc_count, (if !(_vdc_ids).is_null() { (((*(_vdc_ids).wrapping_offset((alloc_count) as isize))) as i32) } else { ((1 as i32)).wrapping_neg() }));
            } else {
                (0 as i32);
            }
        }
        (*((((&raw mut (vdc))) as *mut *mut sde_rm_hw_blk)).wrapping_offset(({ let __old = alloc_count; let __nv = (__old).wrapping_add(1); alloc_count = __nv; __old }) as isize)) = (iter_i).blk;
    }
    if ((alloc_count) != (num_vdc_enc)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]couldn't reserve %d vdc blocks for enc id %d\n\0".as_ptr()) as *const u8), ((b"_sde_rm_reserve_vdc\0".as_ptr()) as *const u8), (1841 as i32), num_vdc_enc, (*(rsvp)).enc_id) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((12 as u64)))) { break '__kf_loop_2; }
            if (!(!((*((((&raw mut (vdc))) as *mut *mut sde_rm_hw_blk)).wrapping_offset((i) as isize))).is_null())) {
                break '__kf_loop_2;
            }
            (*((*((((&raw mut (vdc))) as *mut *mut sde_rm_hw_blk)).wrapping_offset((i) as isize)))).rsvp_nxt = rsvp;
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_rm_reserve_vdc\0".as_ptr()) as *const u8), (1851 as i32), ((-1i128) as i32), (*((*((((&raw mut (vdc))) as *mut *mut sde_rm_hw_blk)).wrapping_offset((i) as isize)))).r#type, (*(rsvp)).enc_id, (*((*((((&raw mut (vdc))) as *mut *mut sde_rm_hw_blk)).wrapping_offset((i) as isize)))).id, (3235823343 as u32));
        }
    }
    return (0 as i32);
}

// source line 1857
unsafe extern "C" fn _sde_rm_reserve_qdss(mut rm: *mut sde_rm, mut rsvp: *mut sde_rm_rsvp, mut top: *const sde_rm_topology_def, mut _qdss_ids: *mut u8) -> i32 {
    let mut iter: sde_rm_hw_iter = core::mem::zeroed::<sde_rm_hw_iter>();
    let mut r#priv: *mut msm_drm_private = (((*((*(rm)).dev)).dev_private) as *mut msm_drm_private);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    if (!(!((*(r#priv)).kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms\n\0".as_ptr()) as *const u8), ((b"_sde_rm_reserve_qdss\0".as_ptr()) as *const u8), (1868 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    sde_kms = { {
}
((((((((*(r#priv)).kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    sde_rm_init_hw_iter((((&raw mut (iter))) as *mut sde_rm_hw_iter), (0 as u32), (((13 as i32)) as u32));
    '__kf_loop_1: while _sde_rm_get_hw_locked(rm, (((&raw mut (iter))) as *mut sde_rm_hw_iter), ((1 as i32)) != 0) {
        if ((((!((*((iter).blk)).rsvp).is_null()) && ((((*((*((iter).blk)).rsvp)).enc_id) != ((*(rsvp)).enc_id))))) || (((!((*((iter).blk)).rsvp_nxt).is_null()) && ((((*((*((iter).blk)).rsvp_nxt)).enc_id) != ((*(rsvp)).enc_id)))))) {
            continue '__kf_loop_1;
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"blk id = %d\n\0".as_ptr()) as *const u8), (*((iter).blk)).id);
            } else {
                (0 as i32);
            }
        }
        (*((iter).blk)).rsvp_nxt = rsvp;
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_rm_reserve_qdss\0".as_ptr()) as *const u8), (1882 as i32), ((-1i128) as i32), (*((iter).blk)).r#type, (*(rsvp)).enc_id, (*((iter).blk)).id, (3235823343 as u32));
        return (0 as i32);
    }
    if (((!(!((iter).hw).is_null()))) && (((*((*(sde_kms)).catalog)).qdss_count) != 0)) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"couldn't reserve qdss for type %d id %d\n\0".as_ptr()) as *const u8), (13 as i32), (*((iter).blk)).id);
            } else {
                (0 as i32);
            }
        }
        return ((119 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1895
unsafe extern "C" fn _sde_rm_reserve_dnsc_blur(mut rm: *mut sde_rm, mut rsvp: *mut sde_rm_rsvp, mut id: u32, mut r#type: u32) -> i32 {
    let mut iter: sde_rm_hw_iter = core::mem::zeroed::<sde_rm_hw_iter>();
    sde_rm_init_hw_iter((((&raw mut (iter))) as *mut sde_rm_hw_iter), (0 as u32), (((14 as i32)) as u32));
    '__kf_loop_1: while _sde_rm_get_hw_locked(rm, (((&raw mut (iter))) as *mut sde_rm_hw_iter), ((1 as i32)) != 0) {
        let mut dnsc_blur: *mut sde_hw_dnsc_blur = to_sde_hw_dnsc_blur((*((iter).blk)).hw);
        let mut r#match: bool = ((0 as i32)) != 0;
        if ((((!((*((iter).blk)).rsvp).is_null()) && ((((*((*((iter).blk)).rsvp)).enc_id) != ((*(rsvp)).enc_id))))) || (((!((*((iter).blk)).rsvp_nxt).is_null()) && ((((*((*((iter).blk)).rsvp_nxt)).enc_id) != ((*(rsvp)).enc_id)))))) {
            continue '__kf_loop_1;
        }
        if ((((r#type) == ((((9 as i32)) as u32)))) && (((id) != ((((5 as i32)) as u32))))) {
            r#match = (((generic_test_bit(((id) as u64), (((((&raw const (*((*(dnsc_blur)).caps)).wb_connect)) as *const u64)) as *const u64))) as i32)) != 0;
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"type %d id %d, dnsc_blur wbs %lu match %d\n\0".as_ptr()) as *const u8), r#type, id, (*((*(dnsc_blur)).caps)).wb_connect, ((r#match) as i32));
            } else {
                (0 as i32);
            }
        }
        if (!(r#match)) {
            continue '__kf_loop_1;
        }
        (*((iter).blk)).rsvp_nxt = rsvp;
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_rm_reserve_dnsc_blur\0".as_ptr()) as *const u8), (1918 as i32), ((-1i128) as i32), (*((iter).blk)).r#type, (*(rsvp)).enc_id, (*((iter).blk)).id, (3235823343 as u32));
        break '__kf_loop_1;
    }
    if (!(!((iter).hw).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]couldn't reserve dnsc_blur for type %d id %d\n\0".as_ptr()) as *const u8), ((b"_sde_rm_reserve_dnsc_blur\0".as_ptr()) as *const u8), (1923 as i32), r#type, id) };
        return ((119 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1930
unsafe extern "C" fn _sde_rm_reserve_cdm(mut rm: *mut sde_rm, mut rsvp: *mut sde_rm_rsvp, mut id: u32, mut r#type: u32) -> i32 {
    let mut iter: sde_rm_hw_iter = core::mem::zeroed::<sde_rm_hw_iter>();
    sde_rm_init_hw_iter((((&raw mut (iter))) as *mut sde_rm_hw_iter), (0 as u32), (((6 as i32)) as u32));
    '__kf_loop_1: while _sde_rm_get_hw_locked(rm, (((&raw mut (iter))) as *mut sde_rm_hw_iter), ((1 as i32)) != 0) {
        let mut cdm: *const sde_hw_cdm = ((to_sde_hw_cdm((*((iter).blk)).hw)) as *const sde_hw_cdm);
        let mut caps: *const sde_cdm_cfg = (*(cdm)).caps;
        let mut r#match: bool = ((0 as i32)) != 0;
        if ((((!((*((iter).blk)).rsvp).is_null()) && ((((*((*((iter).blk)).rsvp)).enc_id) != ((*(rsvp)).enc_id))))) || (((!((*((iter).blk)).rsvp_nxt).is_null()) && ((((*((*((iter).blk)).rsvp_nxt)).enc_id) != ((*(rsvp)).enc_id)))))) {
            continue '__kf_loop_1;
        }
        if ((((r#type) == ((((8 as i32)) as u32)))) && (((id) != ((((13 as i32)) as u32))))) {
            r#match = (((generic_test_bit(((id) as u64), (((((&raw const (*(caps)).intf_connect)) as *const u64)) as *const u64))) as i32)) != 0;
        } else {
            if ((((r#type) == ((((9 as i32)) as u32)))) && (((id) != ((((5 as i32)) as u32))))) {
                r#match = (((generic_test_bit(((id) as u64), (((((&raw const (*(caps)).wb_connect)) as *const u64)) as *const u64))) as i32)) != 0;
            }
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"type %d id %d, cdm intfs %lu wbs %lu match %d\n\0".as_ptr()) as *const u8), r#type, id, (*(caps)).intf_connect, (*(caps)).wb_connect, ((r#match) as i32));
            } else {
                (0 as i32);
            }
        }
        if (!(r#match)) {
            continue '__kf_loop_1;
        }
        (*((iter).blk)).rsvp_nxt = rsvp;
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_rm_reserve_cdm\0".as_ptr()) as *const u8), (1960 as i32), ((-1i128) as i32), (*((iter).blk)).r#type, (*(rsvp)).enc_id, (*((iter).blk)).id, (3235823343 as u32));
        break '__kf_loop_1;
    }
    if (!(!((iter).hw).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]couldn't reserve cdm for type %d id %d\n\0".as_ptr()) as *const u8), ((b"_sde_rm_reserve_cdm\0".as_ptr()) as *const u8), (1965 as i32), r#type, id) };
        return ((119 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1972
unsafe extern "C" fn _sde_rm_reserve_intf_or_wb(mut rm: *mut sde_rm, mut rsvp: *mut sde_rm_rsvp, mut id: u32, mut r#type: u32, mut reqs: *mut sde_rm_requirements) -> i32 {
    let mut hw_res: *mut sde_encoder_hw_resources = (((&raw mut (*(reqs)).hw_res)) as *mut sde_encoder_hw_resources);
    let mut iter: sde_rm_hw_iter = core::mem::zeroed::<sde_rm_hw_iter>();
    let mut ret: i32 = (0 as i32);
    sde_rm_init_hw_iter((((&raw mut (iter))) as *mut sde_rm_hw_iter), (0 as u32), r#type);
    '__kf_loop_1: while _sde_rm_get_hw_locked(rm, (((&raw mut (iter))) as *mut sde_rm_hw_iter), ((1 as i32)) != 0) {
        if (((*((iter).blk)).id) != (id)) {
            continue '__kf_loop_1;
        }
        if ((((!((*((iter).blk)).rsvp).is_null()) && ((((*((*((iter).blk)).rsvp)).enc_id) != ((*(rsvp)).enc_id))))) || (((!((*((iter).blk)).rsvp_nxt).is_null()) && ((((*((*((iter).blk)).rsvp_nxt)).enc_id) != ((*(rsvp)).enc_id)))))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]type %d id %d already reserved\n\0".as_ptr()) as *const u8), ((b"_sde_rm_reserve_intf_or_wb\0".as_ptr()) as *const u8), (1986 as i32), r#type, id) };
            return ((119 as i32)).wrapping_neg();
        }
        (*((iter).blk)).rsvp_nxt = rsvp;
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_rm_reserve_intf_or_wb\0".as_ptr()) as *const u8), (1991 as i32), ((-1i128) as i32), (*((iter).blk)).r#type, (*(rsvp)).enc_id, (*((iter).blk)).id, (3235823343 as u32));
        break '__kf_loop_1;
    }
    if (!(!((iter).hw).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]couldn't find type %d id %d\n\0".as_ptr()) as *const u8), ((b"_sde_rm_reserve_intf_or_wb\0".as_ptr()) as *const u8), (1997 as i32), r#type, id) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((*(hw_res)).needs_cdm) as i32)) != 0) || (((((*(reqs)).top_ctrl) & ((128 as u64)))) != 0)) {
        ret = _sde_rm_reserve_cdm(rm, rsvp, id, r#type);
        if (ret) != 0 {
            return ret;
        }
    }
    if ((((*(reqs)).top_ctrl) & ((64 as u64)))) != 0 {
        ret = _sde_rm_reserve_dnsc_blur(rm, rsvp, id, r#type);
    }
    return ret;
}

// source line 2014
unsafe extern "C" fn _sde_rm_reserve_intf_related_hw(mut rm: *mut sde_rm, mut rsvp: *mut sde_rm_rsvp, mut reqs: *mut sde_rm_requirements) -> i32 {
    let mut hw_res: *mut sde_encoder_hw_resources = (((&raw mut (*(reqs)).hw_res)) as *mut sde_encoder_hw_resources);
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    let mut id: u32 = 0 as u32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((13 as u64)))) { break '__kf_loop_1; }
            if (((*((((&raw mut (*(hw_res)).intfs)) as *mut u32)).wrapping_offset((i) as isize))) == ((0 as u32))) {
                continue '__kf_loop_1;
            }
            id = ((((i).wrapping_add((1 as i32)))) as u32);
            ret = _sde_rm_reserve_intf_or_wb(rm, rsvp, id, (((8 as i32)) as u32), reqs);
            if (ret) != 0 {
                return ret;
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((5 as u64)))) { break '__kf_loop_2; }
            if (((*((((&raw mut (*(hw_res)).wbs)) as *mut u32)).wrapping_offset((i) as isize))) == ((0 as u32))) {
                continue '__kf_loop_2;
            }
            id = ((((i).wrapping_add((1 as i32)))) as u32);
            ret = _sde_rm_reserve_intf_or_wb(rm, rsvp, id, (((9 as i32)) as u32), reqs);
            if (ret) != 0 {
                return ret;
            }
        }
    }
    return ret;
}

// source line 2042
unsafe extern "C" fn _sde_rm_is_display_in_cont_splash(mut sde_kms: *mut sde_kms, mut enc: *mut drm_encoder) -> bool {
    let mut i: i32 = 0 as i32;
    let mut splash_dpy: *mut sde_splash_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_splash_display);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            splash_dpy = (((((((&raw mut ((*(sde_kms)).splash_data).splash_display)) as *mut sde_splash_display)).wrapping_offset((i) as isize))) as *mut sde_splash_display);
            if (((*(splash_dpy)).encoder) == (enc)) {
                return (*(splash_dpy)).cont_splash_enabled;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 2057
unsafe extern "C" fn _sde_rm_make_lm_rsvp(mut rm: *mut sde_rm, mut rsvp: *mut sde_rm_rsvp, mut reqs: *mut sde_rm_requirements, mut splash_display: *mut sde_splash_display) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut hw_ids: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if !(splash_display).is_null() {
        hw_ids = (((&raw mut (*(splash_display)).lm_ids)) as *mut u8);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(splash_display)).lm_cnt) as i32)))) { break '__kf_loop_1; }
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"splash_display->lm_ids[%d] = %d\n\0".as_ptr()) as *const u8), i, (((*((((&raw mut (*(splash_display)).lm_ids)) as *mut u8)).wrapping_offset((i) as isize))) as i32));
                } else {
                    (0 as i32);
                }
            }
        }
        if (((((*(splash_display)).lm_cnt) as i32)) != ((*((*(reqs)).topology)).num_lm)) {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"Configured splash LMs != needed LM cnt\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
    }
    ret = _sde_rm_reserve_lms(rm, rsvp, reqs, hw_ids);
    return ret;
}

// source line 2084
unsafe extern "C" fn _sde_rm_make_ctl_rsvp(mut rm: *mut sde_rm, mut rsvp: *mut sde_rm_rsvp, mut reqs: *mut sde_rm_requirements, mut splash_display: *mut sde_splash_display) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut hw_ids: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut topology: sde_rm_topology_def = core::mem::zeroed::<sde_rm_topology_def>();
    if !(splash_display).is_null() {
        hw_ids = (((&raw mut (*(splash_display)).ctl_ids)) as *mut u8);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(splash_display)).ctl_cnt) as i32)))) { break '__kf_loop_1; }
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"splash_display->ctl_ids[%d] = %d\n\0".as_ptr()) as *const u8), i, (((*((((&raw mut (*(splash_display)).ctl_ids)) as *mut u8)).wrapping_offset((i) as isize))) as i32));
                } else {
                    (0 as i32);
                }
            }
        }
    }
    ret = _sde_rm_reserve_ctls(rm, rsvp, reqs, (*(reqs)).topology, hw_ids);
    if (((((ret) != 0) && ((!((*((*(reqs)).topology)).needs_split_display))))) && ((((*((*(reqs)).topology)).num_ctl) > ((1 as i32))))) {
        memcpy((((((&raw mut (topology))) as *mut sde_rm_topology_def)) as *mut core::ffi::c_void), (((*(reqs)).topology) as *const core::ffi::c_void), (28u64));
        (topology).needs_split_display = ((1 as i32)) != 0;
        ret = _sde_rm_reserve_ctls(rm, rsvp, reqs, (((((&raw mut (topology))) as *mut sde_rm_topology_def)) as *const sde_rm_topology_def), hw_ids);
    }
    return ret;
}

// source line 2120
unsafe extern "C" fn _sde_rm_find_prev_dsc(mut rm: *mut sde_rm, mut rsvp: *mut sde_rm_rsvp, mut prev_dsc: *mut u8) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut iter_dsc: sde_rm_hw_iter = core::mem::zeroed::<sde_rm_hw_iter>();
    sde_rm_init_hw_iter((((&raw mut (iter_dsc))) as *mut sde_rm_hw_iter), (0 as u32), (((10 as i32)) as u32));
    '__kf_loop_1: while _sde_rm_get_hw_locked(rm, (((&raw mut (iter_dsc))) as *mut sde_rm_hw_iter), ((1 as i32)) != 0) {
        if ((!((*((iter_dsc).blk)).rsvp).is_null()) && ((((*((*((iter_dsc).blk)).rsvp)).enc_id) == ((*(rsvp)).enc_id)))) {
            (*(prev_dsc).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (((*((iter_dsc).blk)).id) as u8);
        }
        if ((i) >= ((4 as i32))) {
            return (0 as i32);
        }
    }
    return i;
}

// source line 2139
unsafe extern "C" fn _sde_rm_make_dsc_rsvp(mut rm: *mut sde_rm, mut rsvp: *mut sde_rm_rsvp, mut reqs: *mut sde_rm_requirements, mut splash_display: *mut sde_splash_display) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut hw_ids: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut prev_dsc: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    if !(splash_display).is_null() {
        hw_ids = (((&raw mut (*(splash_display)).dsc_ids)) as *mut u8);
        if ((*(splash_display)).dsc_cnt) != 0 {
            (*(((*(reqs)).hw_res).comp_info)).comp_type = (((1 as i32)) as u32);
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(splash_display)).dsc_cnt) as i32)))) { break '__kf_loop_1; }
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"splash_data.dsc_ids[%d] = %d\n\0".as_ptr()) as *const u8), i, (((*((((&raw mut (*(splash_display)).dsc_ids)) as *mut u8)).wrapping_offset((i) as isize))) as i32));
                } else {
                    (0 as i32);
                }
            }
        }
    }
    if (((!(!(hw_ids).is_null()))) && ((_sde_rm_find_prev_dsc(rm, rsvp, (((&raw mut (prev_dsc))) as *mut u8))) != 0)) {
        return _sde_rm_reserve_dsc(rm, rsvp, reqs, (((&raw mut (prev_dsc))) as *mut u8));
    } else {
        return _sde_rm_reserve_dsc(rm, rsvp, reqs, hw_ids);
    }
    0 as i32
}

// source line 2171
unsafe extern "C" fn _sde_rm_make_vdc_rsvp(mut rm: *mut sde_rm, mut rsvp: *mut sde_rm_rsvp, mut reqs: *mut sde_rm_requirements, mut splash_display: *mut sde_splash_display) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut hw_ids: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if !(splash_display).is_null() {
        hw_ids = (((&raw mut (*(splash_display)).vdc_ids)) as *mut u8);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(splash_display)).vdc_cnt) as i32)))) { break '__kf_loop_1; }
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"splash_data.vdc_ids[%d] = %d\n\0".as_ptr()) as *const u8), i, (((*((((&raw mut (*(splash_display)).vdc_ids)) as *mut u8)).wrapping_offset((i) as isize))) as i32));
                } else {
                    (0 as i32);
                }
            }
        }
    }
    ret = _sde_rm_reserve_vdc(rm, rsvp, reqs, (*(reqs)).topology, hw_ids);
    return ret;
}

// source line 2191
unsafe extern "C" fn _sde_rm_make_next_rsvp(mut rm: *mut sde_rm, mut enc: *mut drm_encoder, mut crtc_state: *mut drm_crtc_state, mut conn_state: *mut drm_connector_state, mut rsvp: *mut sde_rm_rsvp, mut reqs: *mut sde_rm_requirements) -> i32 {
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut splash_display: *mut sde_splash_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_splash_display);
    let mut splash_data: *mut sde_splash_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_splash_data);
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    r#priv = (((*((*(enc)).dev)).dev_private) as *mut msm_drm_private);
    sde_kms = { {
}
((((((((*(r#priv)).kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    splash_data = (((&raw mut (*(sde_kms)).splash_data)) as *mut sde_splash_data);
    if _sde_rm_is_display_in_cont_splash(sde_kms, enc) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ((2 as u64)))) { break '__kf_loop_1; }
                if ((enc) == (((*((((&raw mut (*(splash_data)).splash_display)) as *mut sde_splash_display)).wrapping_offset((i) as isize))).encoder)) {
                    splash_display = (((((((&raw mut (*(splash_data)).splash_display)) as *mut sde_splash_display)).wrapping_offset((i) as isize))) as *mut sde_splash_display);
                }
            }
        }
        if (!(!(splash_display).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]rm is in cont_splash but data not found\n\0".as_ptr()) as *const u8), ((b"_sde_rm_make_next_rsvp\0".as_ptr()) as *const u8), (2214 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
    }
    (*(rsvp)).seq = { let __lp = ((&raw mut (*(rm)).rsvp_next_seq)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
    (*(rsvp)).enc_id = ((*(enc)).base).id;
    (*(rsvp)).topology = (*((*(reqs)).topology)).top_name;
    (*(rsvp)).pending = ((1 as i32)) != 0;
    list_add_tail((((&raw mut (*(rsvp)).list)) as *mut list_head), (((&raw mut (*(rm)).rsvps)) as *mut list_head));
    ret = _sde_rm_make_lm_rsvp(rm, rsvp, reqs, splash_display);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]unable to find appropriate mixers\n\0".as_ptr()) as *const u8), ((b"_sde_rm_make_next_rsvp\0".as_ptr()) as *const u8), (2228 as i32)) };
        _sde_rm_print_rsvps_by_type(rm, (((2 as i32)) as u32));
        return ret;
    }
    ret = _sde_rm_make_ctl_rsvp(rm, rsvp, reqs, splash_display);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]unable to find appropriate CTL\n\0".as_ptr()) as *const u8), ((b"_sde_rm_make_next_rsvp\0".as_ptr()) as *const u8), (2235 as i32)) };
        return ret;
    }
    ret = _sde_rm_reserve_intf_related_hw(rm, rsvp, reqs);
    if (ret) != 0 {
        return ret;
    }
    ret = _sde_rm_make_dsc_rsvp(rm, rsvp, reqs, splash_display);
    if (ret) != 0 {
        return ret;
    }
    ret = _sde_rm_make_vdc_rsvp(rm, rsvp, reqs, splash_display);
    if (ret) != 0 {
        return ret;
    }
    ret = _sde_rm_reserve_qdss(rm, rsvp, (*(reqs)).topology, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
    if (ret) != 0 {
        return ret;
    }
    return ret;
}

// source line 2259
unsafe extern "C" fn _sde_rm_update_active_only_pipes(mut splash_display: *mut sde_splash_display, mut active_pipes_mask: u32) -> i32 {
    let mut pipe_info: *mut sde_sspp_index_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_sspp_index_info);
    let mut i: i32 = 0 as i32;
    if (!((active_pipes_mask) != 0)) {
        return (0 as i32);
    } else {
        if (!(!(splash_display).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid splash display provided\n\0".as_ptr()) as *const u8), ((b"_sde_rm_update_active_only_pipes\0".as_ptr()) as *const u8), (2269 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
    }
    pipe_info = (((&raw mut (*(splash_display)).pipe_info)) as *mut sde_sspp_index_info);
    {
        i = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((15 as i32)))) { break '__kf_loop_1; }
            if (!((((((active_pipes_mask) as u64)) & ((((1 as u64)) << ((i) as u32))))) != 0)) {
                continue '__kf_loop_1;
            }
            if (((((generic_test_bit(((i) as u64), (((((&raw mut (*(pipe_info)).pipes)) as *mut u64)) as *const u64))) as i32)) != 0) || ((((generic_test_bit(((i) as u64), (((((&raw mut (*(pipe_info)).virt_pipes)) as *mut u64)) as *const u64))) as i32)) != 0)) {
                continue '__kf_loop_1;
            }
            set_bit(((i) as i64), (((((&raw mut (*(pipe_info)).pipes)) as *mut u64)) as *mut u64));
            set_bit(((i) as i64), (((((&raw mut (*(pipe_info)).virt_pipes)) as *mut u64)) as *mut u64));
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"pipe %d is active:0x%x but not staged\n\0".as_ptr()) as *const u8), i, active_pipes_mask);
                } else {
                    (0 as i32);
                }
            }
        }
    }
    return (0 as i32);
}

// source line 2301
unsafe extern "C" fn _sde_rm_get_hw_blk_for_cont_splash(mut rm: *mut sde_rm, mut ctl: *mut sde_hw_ctl, mut splash_display: *mut sde_splash_display) -> i32 {
    let mut active_pipes_mask: u32 = (0 as u32);
    let mut iter_lm: sde_rm_hw_iter = core::mem::zeroed::<sde_rm_hw_iter>();
    let mut iter_dsc: sde_rm_hw_iter = core::mem::zeroed::<sde_rm_hw_iter>();
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut mixer: *mut sde_hw_mixer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_mixer);
    let mut pipes_per_lm: u64 = 0 as u64;
    let mut pipe_count: u64 = 0 as u64;
    if (((((!(!(rm).is_null()))) || ((!(!(ctl).is_null()))))) || ((!(!(splash_display).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid input parameters\n\0".as_ptr()) as *const u8), ((b"_sde_rm_get_hw_blk_for_cont_splash\0".as_ptr()) as *const u8), (2312 as i32)) };
        return (0 as i32);
    }
    sde_kms = { {
}
(((((((rm) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1992 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    sde_rm_init_hw_iter((((&raw mut (iter_lm))) as *mut sde_rm_hw_iter), (0 as u32), (((2 as i32)) as u32));
    sde_rm_init_hw_iter((((&raw mut (iter_dsc))) as *mut sde_rm_hw_iter), (0 as u32), (((10 as i32)) as u32));
    '__kf_loop_1: while _sde_rm_get_hw_locked(rm, (((&raw mut (iter_lm))) as *mut sde_rm_hw_iter), ((1 as i32)) != 0) {
        if (((((*(splash_display)).lm_cnt) as i32)) >= ((4 as i32))) {
            break '__kf_loop_1;
        }
        mixer = to_sde_hw_mixer((*((iter_lm).blk)).hw);
        if (((((*(ctl)).ops).get_staged_sspp).is_some()) || ((((*(mixer)).ops).get_staged_sspp).is_some())) {
            ((*(splash_display)).pipe_info).bordercolor = ((0 as i32)) != 0;
            if (((*(ctl)).ops).get_staged_sspp).is_some() {
                pipes_per_lm = ((((((*(ctl)).ops).get_staged_sspp).unwrap_unchecked())(ctl, (*((iter_lm).blk)).id, (((&raw mut (*(splash_display)).pipe_info)) as *mut sde_sspp_index_info))) as u64);
            }
            if (((((*(mixer)).ops).get_staged_sspp).is_some()) && ((((*(ctl)).ops).get_active_lms).is_some())) {
                pipes_per_lm = (((((1 as u64)) << (((((*((iter_lm).blk)).id).wrapping_sub((((1 as i32)) as u32)))) as u32))) & (((((((*(ctl)).ops).get_active_lms).unwrap_unchecked())(ctl)) as u64)));
                if (pipes_per_lm) != 0 {
                    pipe_count = ((((((*(mixer)).ops).get_staged_sspp).unwrap_unchecked())(mixer, (*((iter_lm).blk)).id, (((&raw mut (*(splash_display)).pipe_info)) as *mut sde_sspp_index_info))) as u64);
                }
            }
            if (((pipes_per_lm) != 0) || ((((((*(splash_display)).pipe_info).bordercolor) as i32)) != 0)) {
                (*((((&raw mut (*(splash_display)).lm_ids)) as *mut u8)).wrapping_offset(({ let __lp = ((&raw mut (*(splash_display)).lm_cnt)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (((*((iter_lm).blk)).id) as u8);
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"lm_cnt=%d lm_id %d pipe_cnt%ld\n\0".as_ptr()) as *const u8), (((*(splash_display)).lm_cnt) as i32), (((*((iter_lm).blk)).id).wrapping_sub((((1 as i32)) as u32))), pipes_per_lm);
                    } else {
                        (0 as i32);
                    }
                }
            }
        }
    }
    if (((*(ctl)).ops).get_active_pipes).is_some() {
        active_pipes_mask = ((((*(ctl)).ops).get_active_pipes).unwrap_unchecked())(ctl);
    }
    if (_sde_rm_update_active_only_pipes(splash_display, active_pipes_mask)) != 0 {
        return (0 as i32);
    }
    '__kf_loop_2: while _sde_rm_get_hw_locked(rm, (((&raw mut (iter_dsc))) as *mut sde_rm_hw_iter), ((1 as i32)) != 0) {
        if (((((*(ctl)).ops).read_active_status).is_some()) && ((!(((((*(ctl)).ops).read_active_status).unwrap_unchecked())(ctl, (((10 as i32)) as u32), (((*((iter_dsc).blk)).id) as i32)))))) {
            continue '__kf_loop_2;
        }
        (*((((&raw mut (*(splash_display)).dsc_ids)) as *mut u8)).wrapping_offset(({ let __lp = ((&raw mut (*(splash_display)).dsc_cnt)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (((*((iter_dsc).blk)).id) as u8);
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"CTL[%d] path, using dsc[%d]\n\0".as_ptr()) as *const u8), (*(ctl)).idx, (((*((iter_dsc).blk)).id).wrapping_sub((((1 as i32)) as u32))));
            } else {
                (0 as i32);
            }
        }
    }
    return (((*(splash_display)).lm_cnt) as i32);
}

// source line 2374
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_rm_cont_splash_res_init(mut r#priv: *mut msm_drm_private, mut rm: *mut sde_rm, mut splash_data: *mut sde_splash_data, mut cat: *mut sde_mdss_cfg) -> i32 {
    let mut iter_c: sde_rm_hw_iter = core::mem::zeroed::<sde_rm_hw_iter>();
    let mut index: i32 = (0 as i32);
    let mut ctl_top_cnt: i32 = 0 as i32;
    let mut splash_disp_count: i32 = (0 as i32);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut hw_mdp: *mut sde_hw_mdp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_mdp);
    let mut splash_display: *mut sde_splash_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_splash_display);
    let mut intf_sel: u8 = 0 as u8;
    if (((((((!(!(r#priv).is_null()))) || ((!(!(rm).is_null()))))) || ((!(!(cat).is_null()))))) || ((!(!(splash_data).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid input parameters\n\0".as_ptr()) as *const u8), ((b"sde_rm_cont_splash_res_init\0".as_ptr()) as *const u8), (2387 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"mixer_count=%d, ctl_count=%d, dsc_count=%d\n\0".as_ptr()) as *const u8), (*(cat)).mixer_count, (*(cat)).ctl_count, (*(cat)).dsc_count);
        } else {
            (0 as i32);
        }
    }
    ctl_top_cnt = (((*(cat)).ctl_count) as i32);
    if (!(!((*(r#priv)).kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms\n\0".as_ptr()) as *const u8), ((b"sde_rm_cont_splash_res_init\0".as_ptr()) as *const u8), (2399 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    sde_kms = { {
}
((((((((*(r#priv)).kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    hw_mdp = sde_rm_get_mdp(rm);
    sde_rm_init_hw_iter((((&raw mut (iter_c))) as *mut sde_rm_hw_iter), (0 as u32), (((5 as i32)) as u32));
    '__kf_loop_1: while (((((_sde_rm_get_hw_locked(rm, (((&raw mut (iter_c))) as *mut sde_rm_hw_iter), ((1 as i32)) != 0)) as i32)) != 0) && (((((splash_disp_count) as u32)) < ((*(splash_data)).num_splash_displays)))) {
        let mut ctl: *mut sde_hw_ctl = to_sde_hw_ctl((*((iter_c).blk)).hw);
        if (!((((*(ctl)).ops).get_ctl_intf).is_some())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]get_ctl_intf not initialized\n\0".as_ptr()) as *const u8), ((b"sde_rm_cont_splash_res_init\0".as_ptr()) as *const u8), (2412 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        intf_sel = ((((((*(ctl)).ops).get_ctl_intf).unwrap_unchecked())(ctl)) as u8);
        if (intf_sel) != 0 {
            splash_display = (((((((&raw mut (*(splash_data)).splash_display)) as *mut sde_splash_display)).wrapping_offset(((if (index) != 0 { (1 as i32) } else { (0 as i32) })) as isize))) as *mut sde_splash_display);
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"finding resources for display=%d ctl=%d\n\0".as_ptr()) as *const u8), index, (((*((iter_c).blk)).id).wrapping_sub((((1 as i32)) as u32))));
                } else {
                    (0 as i32);
                }
            }
            _sde_rm_get_hw_blk_for_cont_splash(rm, ctl, splash_display);
            (*(splash_display)).cont_splash_enabled = ((1 as i32)) != 0;
            (*((((&raw mut (*(splash_display)).ctl_ids)) as *mut u8)).wrapping_offset(({ let __lp = ((&raw mut (*(splash_display)).ctl_cnt)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (((*((iter_c).blk)).id) as u8);
            { let __old = splash_disp_count; let __nv = (__old).wrapping_add(1); splash_disp_count = __nv; __old };
        }
        { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
    }
    return (0 as i32);
}

// source line 2436
unsafe extern "C" fn _sde_rm_get_connector(mut enc: *mut drm_encoder) -> *mut drm_connector {
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut conn_search: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut conn_iter: drm_connector_list_iter = core::mem::zeroed::<drm_connector_list_iter>();
    drm_connector_list_iter_begin((*(enc)).dev, (((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
    '__kf_loop_1: while !({ let __v: *mut drm_connector = drm_connector_list_iter_next((((&raw mut (conn_iter))) as *mut drm_connector_list_iter)); conn_search = __v; __v }).is_null() {
        c_conn = { {
}
(((((((conn_search) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
        if (((*(c_conn)).encoder) == (enc)) {
            conn = conn_search;
            break '__kf_loop_1;
        }
    }
    drm_connector_list_iter_end((((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
    return conn;
}

// source line 2456
unsafe extern "C" fn _sde_rm_populate_requirements(mut rm: *mut sde_rm, mut enc: *mut drm_encoder, mut crtc_state: *mut drm_crtc_state, mut conn_state: *mut drm_connector_state, mut cfg: *mut sde_mdss_cfg, mut reqs: *mut sde_rm_requirements) -> i32 {
    let mut mode: *const drm_display_mode = (((((&raw mut (*(crtc_state)).mode)) as *mut drm_display_mode)) as *const drm_display_mode);
    let mut encoder_iter: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut old_cstate: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    let mut i: i32 = 0 as i32;
    let mut num_lm: i32 = 0 as i32;
    let mut crtc_in_lb_mode: bool = ((0 as i32)) != 0;
    (*(reqs)).top_ctrl = (if ((!(conn_state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
(((((((conn_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((30 as i32)) as isize))).value } else { (0 as u64) });
    sde_encoder_get_hw_resources(enc, (((&raw mut (*(reqs)).hw_res)) as *mut sde_encoder_hw_resources), conn_state);
    crtc_in_lb_mode = sde_crtc_state_in_lb_mode(crtc_state);
    if ((!((*(crtc_state)).state).is_null()) && (!((*(crtc_state)).crtc).is_null())) {
        old_cstate = drm_atomic_get_old_crtc_state((((*(crtc_state)).state) as *const drm_atomic_commit), (*(crtc_state)).crtc);
    }
    (*(reqs)).is_cac_transition = sde_crtc_in_lb_transition(old_cstate, crtc_state);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((17 as i32)))) { break '__kf_loop_1; }
            if ((((((((((((*((*(rm)).topology_tbl).wrapping_offset((i) as isize))).num_lm) as u32)) == ((((*(reqs)).hw_res).topology).num_lm))) && (((((((*((*(rm)).topology_tbl).wrapping_offset((i) as isize))).num_comp_enc) as u32)) == ((((*(reqs)).hw_res).topology).num_enc))))) && (((((((*((*(rm)).topology_tbl).wrapping_offset((i) as isize))).num_intf) as u32)) == ((((*(reqs)).hw_res).topology).num_intf))))) && (((((*((*(rm)).topology_tbl).wrapping_offset((i) as isize))).comp_type) == ((((*(reqs)).hw_res).topology).comp_type)))) {
                (*(reqs)).topology = (((((*(rm)).topology_tbl).wrapping_offset((i) as isize))) as *const sde_rm_topology_def);
                break '__kf_loop_1;
            }
        }
    }
    if (!(!((*(reqs)).topology).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid topology for the display\n\0".as_ptr()) as *const u8), ((b"_sde_rm_populate_requirements\0".as_ptr()) as *const u8), (2489 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((crtc_in_lb_mode) as i32)) != 0) && ((!(sde_crtc_state_in_clone_mode(enc, crtc_state))))) {
        { let __lp = ((&raw mut (*(reqs)).top_ctrl)) as *mut u64; let __old = *__lp; let __nv = (__old | ((if (((sde_encoder_is_loopback_display(enc)) as i32)) != 0 { (512 as u64) } else { (256 as u64) }))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(reqs)).top_ctrl)) as *mut u64; let __old = *__lp; let __nv = (__old & ((!((12 as u64))))); *__lp = __nv; __nv };
    }
    if (((((((*((*(conn_state)).connector)).connector_type) == ((16 as i32)))) && ((!(crtc_in_lb_mode))))) || ((((sde_encoder_is_loopback_display(enc)) as i32)) != 0)) {
        if (!(((((*(reqs)).top_ctrl) & ((4 as u64)))) != 0)) {
            { let __lp = ((&raw mut (*(reqs)).top_ctrl)) as *mut u64; let __old = *__lp; let __nv = (__old | ((4 as u64))); *__lp = __nv; __nv };
        }
        if (((((!(((((*(reqs)).top_ctrl) & ((8 as u64)))) != 0))) && (((((*((*((*(rm)).hw_mdp)).caps)).has_dest_scaler) as i32)) != 0))) && ((((((sde_encoder_is_primary_display(enc)) as i32)) != 0) || ((((sde_encoder_is_loopback_display(enc)) as i32)) != 0)))) {
            { let __lp = ((&raw mut (*(reqs)).top_ctrl)) as *mut u64; let __old = *__lp; let __nv = (__old | ((8 as u64))); *__lp = __nv; __nv };
        }
    }
    if (((((!(((((*(reqs)).top_ctrl) & ((16 as u64)))) != 0))) || ((!(((((*(reqs)).top_ctrl) & ((32 as u64)))) != 0))))) && ((((sde_crtc_state_in_clone_mode(enc, crtc_state)) as i32)) != 0)) {
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(cfg)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((6 as i32)) as u64), (((((&raw mut (*(cfg)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((6 as i32)) as u64), (((((&raw mut (*(cfg)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            { let __lp = ((&raw mut (*(reqs)).top_ctrl)) as *mut u64; let __old = *__lp; let __nv = (__old | ((32 as u64))); *__lp = __nv; __nv };
        } else {
            { let __lp = ((&raw mut (*(reqs)).top_ctrl)) as *mut u64; let __old = *__lp; let __nv = (__old | ((16 as u64))); *__lp = __nv; __nv };
        }
        (*(reqs)).topology = (((((*(rm)).topology_tbl).wrapping_offset(((6 as i32)) as isize))) as *const sde_rm_topology_def);
        num_lm = sde_crtc_get_num_datapath((*(crtc_state)).crtc, (*(conn_state)).connector, crtc_state);
        if ((num_lm) == ((1 as i32))) {
            (*(reqs)).topology = (((((*(rm)).topology_tbl).wrapping_offset(((1 as i32)) as isize))) as *const sde_rm_topology_def);
        } else {
            if ((num_lm) == ((0 as i32))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Primary layer mixer is not set\n\0".as_ptr()) as *const u8), ((b"_sde_rm_populate_requirements\0".as_ptr()) as *const u8), (2552 as i32)) };
            }
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_rm_populate_requirements\0".as_ptr()) as *const u8), (2555 as i32), ((-1i128) as i32), num_lm, (*((*(reqs)).topology)).num_lm, (*((*(reqs)).topology)).top_name, (*((*(reqs)).topology)).num_ctl, (3235823343 as u32));
    }
    if ((((*(reqs)).top_ctrl) & ((32 as u64)))) != 0 {
        {
            encoder_iter = { {
}
((((((((*((((&raw mut ((*((*(enc)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(encoder_iter)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; encoder_iter = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(encoder_iter)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(enc)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                if (!(((((*(crtc_state)).encoder_mask) & (drm_encoder_mask(((encoder_iter) as *const drm_encoder))))) != 0)) {
                } else {
                    if ((drm_encoder_mask(((encoder_iter) as *const drm_encoder))) == (drm_encoder_mask(((enc) as *const drm_encoder)))) {
                        continue '__kf_loop_2;
                    }
                    conn = _sde_rm_get_connector(encoder_iter);
                    if !(conn).is_null() {
                        (*(reqs)).conn_lm_mask = (*({ {
}
(((((((conn) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) })).lm_mask;
                    }
                    break '__kf_loop_2;
                }
            }
        }
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"top_ctrl: 0x%llX num_h_tiles: %d\n\0".as_ptr()) as *const u8), (*(reqs)).top_ctrl, ((*(reqs)).hw_res).display_num_of_h_tiles);
        } else {
            (0 as i32);
        }
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"num_lm: %d num_ctl: %d topology: %d split_display: %d mask: 0x%X\n\0".as_ptr()) as *const u8), (*((*(reqs)).topology)).num_lm, (*((*(reqs)).topology)).num_ctl, (*((*(reqs)).topology)).top_name, (((*((*(reqs)).topology)).needs_split_display) as i32), (*(reqs)).conn_lm_mask);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_rm_populate_requirements\0".as_ptr()) as *const u8), (2579 as i32), ((-1i128) as i32), (((*(mode)).hdisplay) as i32), (*(rm)).lm_max_width, (*((*(reqs)).topology)).num_lm, (*(reqs)).top_ctrl, (*((*(reqs)).topology)).top_name, (*((*(reqs)).topology)).num_ctl, (*(reqs)).conn_lm_mask, (3235823343 as u32));
    return (0 as i32);
}

// source line 2584
unsafe extern "C" fn _sde_rm_get_rsvp(mut rm: *mut sde_rm, mut enc: *mut drm_encoder, mut nxt: bool) -> *mut sde_rm_rsvp {
    let mut i: *mut sde_rm_rsvp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_rsvp);
    if (((!(!(rm).is_null()))) || ((!(!(enc).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"_sde_rm_get_rsvp\0".as_ptr()) as *const u8), (2589 as i32)) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_rsvp);
    }
    if (list_empty((((((&raw mut (*(rm)).rsvps)) as *mut list_head)) as *const list_head))) != 0 {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_rsvp);
    }
    {
        i = { {
}
((((((((*((((&raw mut (*(rm)).rsvps)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_rm_rsvp) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sde_rm_rsvp = { {
}
(((((((((*(i)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_rm_rsvp) }; i = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(i)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(rm)).rsvps)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((((*(i)).pending) as i32)) == (((nxt) as i32)))) && ((((*(i)).enc_id) == (((*(enc)).base).id)))) {
                return i;
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_rsvp);
}

// source line 2603
unsafe extern "C" fn _sde_rm_get_rsvp_nxt(mut rm: *mut sde_rm, mut enc: *mut drm_encoder) -> *mut sde_rm_rsvp {
    return _sde_rm_get_rsvp(rm, enc, ((1 as i32)) != 0);
}

// source line 2608
unsafe extern "C" fn _sde_rm_get_rsvp_cur(mut rm: *mut sde_rm, mut enc: *mut drm_encoder) -> *mut sde_rm_rsvp {
    return _sde_rm_get_rsvp(rm, enc, ((0 as i32)) != 0);
}

// source line 2613
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_rm_update_topology(mut rm: *mut sde_rm, mut conn_state: *mut drm_connector_state, mut topology: *mut msm_display_topology) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    let mut top: msm_display_topology = core::mem::zeroed::<msm_display_topology>();
    let mut top_name: u32 = (0 as u32);
    if (!(!(conn_state).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if !(topology).is_null() {
        top = (*(topology));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((17 as i32)))) { break '__kf_loop_1; }
                if ((((((((((((*((*(rm)).topology_tbl).wrapping_offset((i) as isize))).num_lm) as u32)) == ((top).num_lm))) && (((((((*((*(rm)).topology_tbl).wrapping_offset((i) as isize))).num_comp_enc) as u32)) == ((top).num_enc))))) && (((((((*((*(rm)).topology_tbl).wrapping_offset((i) as isize))).num_intf) as u32)) == ((top).num_intf))))) && (((((*((*(rm)).topology_tbl).wrapping_offset((i) as isize))).comp_type) == ((top).comp_type)))) {
                    top_name = ((*((*(rm)).topology_tbl).wrapping_offset((i) as isize))).top_name;
                    break '__kf_loop_1;
                }
            }
        }
    }
    ret = msm_property_set_property((if !((*(conn_state)).connector).is_null() { (((&raw mut (*({ {
}
((((((((*(conn_state)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) })).property_info)) as *mut msm_property_info) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_property_info) }), (if !(conn_state).is_null() { (((&raw mut (*({ {
}
(((((((conn_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_state)) as *mut msm_property_state) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_property_state) }), (((29 as i32)) as u32), ((top_name) as u64));
    return ret;
}

// source line 2641
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_rm_topology_is_group(mut rm: *mut sde_rm, mut state: *mut drm_crtc_state, mut group: u32) -> bool {
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut conn_state: *mut drm_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector_state);
    let mut topology: msm_display_topology = core::mem::zeroed::<msm_display_topology>();
    let mut name: u32 = 0 as u32;
    if (((((!(!(rm).is_null()))) || ((!(!(state).is_null()))))) || ((!(!((*(state)).state).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] invalid arguments: rm:%d state:%d atomic state:%d\n\0".as_ptr()) as *const u8), ((b"sde_rm_topology_is_group\0".as_ptr()) as *const u8), (2654 as i32), (((!(!(rm).is_null()))) as i32), (((!(!(state).is_null()))) as i32), (if !(state).is_null() { (((!(!((*(state)).state).is_null()))) as i32) } else { (0 as i32) })) };
        return ((0 as i32)) != 0;
    }
    cstate = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(cstate)).num_connectors))) { break '__kf_loop_1; }
            conn = (*((((&raw mut (*(cstate)).connectors)) as *mut *mut drm_connector)).wrapping_offset((i) as isize));
            if (!(!(conn).is_null())) {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"invalid connector\n\0".as_ptr()) as *const u8));
                    } else {
                        (0 as i32);
                    }
                }
                continue '__kf_loop_1;
            }
            conn_state = drm_atomic_get_new_connector_state((((*(state)).state) as *const drm_atomic_commit), conn);
            if (!(!(conn_state).is_null())) {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%s invalid connector state\n\0".as_ptr()) as *const u8), (*(conn)).name);
                    } else {
                        (0 as i32);
                    }
                }
                continue '__kf_loop_1;
            }
            ret = sde_connector_state_get_topology(conn_state, (((&raw mut (topology))) as *mut msm_display_topology));
            if (ret) != 0 {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%s invalid topology\n\0".as_ptr()) as *const u8), (*(conn)).name);
                    } else {
                        (0 as i32);
                    }
                }
                continue '__kf_loop_1;
            }
            name = sde_rm_get_topology_name(rm, topology);
            match ((group) as i128) {
                1 => '__kf_sw_2: {
                    if ((((((name) == ((((1 as i32)) as u32)))) || (((name) == ((((2 as i32)) as u32)))))) || (((name) == ((((3 as i32)) as u32))))) {
                        return ((1 as i32)) != 0;
                    }
                    break '__kf_sw_2;
                },
                2 => '__kf_sw_2: {
                    if ((((((((((((((name) == ((((4 as i32)) as u32)))) || (((name) == ((((5 as i32)) as u32)))))) || (((name) == ((((9 as i32)) as u32)))))) || (((name) == ((((6 as i32)) as u32)))))) || (((name) == ((((8 as i32)) as u32)))))) || (((name) == ((((7 as i32)) as u32)))))) || (((name) == ((((15 as i32)) as u32))))) {
                        return ((1 as i32)) != 0;
                    }
                    break '__kf_sw_2;
                },
                3 => '__kf_sw_2: {
                    if ((((((((((name) == ((((11 as i32)) as u32)))) || (((name) == ((((12 as i32)) as u32)))))) || (((name) == ((((13 as i32)) as u32)))))) || (((name) == ((((14 as i32)) as u32)))))) || (((name) == ((((16 as i32)) as u32))))) {
                        return ((1 as i32)) != 0;
                    }
                    break '__kf_sw_2;
                },
                4 => '__kf_sw_2: {
                    if (((((topology).num_lm) > ((topology).num_intf))) && ((!(((topology).num_enc) != 0)))) {
                        return ((1 as i32)) != 0;
                    }
                    break '__kf_sw_2;
                },
                5 => '__kf_sw_2: {
                    if (((((topology).num_lm) > ((topology).num_enc))) && (((topology).num_enc) != 0)) {
                        return ((1 as i32)) != 0;
                    }
                    break '__kf_sw_2;
                },
                6 => '__kf_sw_2: {
                    if (((((topology).num_lm) == ((topology).num_enc))) && (((topology).num_enc) != 0)) {
                        return ((1 as i32)) != 0;
                    }
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid topology group\n\0".as_ptr()) as *const u8), ((b"sde_rm_topology_is_group\0".as_ptr()) as *const u8), (2710 as i32)) };
                    return ((0 as i32)) != 0;
                },
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 2723
unsafe extern "C" fn _sde_rm_release_rsvp(mut rm: *mut sde_rm, mut rsvp: *mut sde_rm_rsvp, mut conn: *mut drm_connector) {
    let mut rsvp_c: *mut sde_rm_rsvp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_rsvp);
    let mut rsvp_n: *mut sde_rm_rsvp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_rsvp);
    let mut blk: *mut sde_rm_hw_blk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_hw_blk);
    let mut r#type: u32 = 0 as u32;
    if (!(!(rsvp).is_null())) {
        return;
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"rel rsvp %d enc %d\n\0".as_ptr()) as *const u8), (*(rsvp)).seq, (*(rsvp)).enc_id);
        } else {
            (0 as i32);
        }
    }
    {
        { { let __v: *mut sde_rm_rsvp = { {
}
((((((((*((((&raw mut (*(rm)).rsvps)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_rm_rsvp) }; rsvp_c = __v; __v }; { let __v: *mut sde_rm_rsvp = { {
}
(((((((((*(rsvp_c)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_rm_rsvp) }; rsvp_n = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut sde_rm_rsvp = rsvp_n; rsvp_c = __v; __v }; { let __v: *mut sde_rm_rsvp = { {
}
(((((((((*(rsvp_n)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_rm_rsvp) }; rsvp_n = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(rsvp_c)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(rm)).rsvps)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((rsvp) == (rsvp_c)) {
                list_del((((&raw mut (*(rsvp_c)).list)) as *mut list_head));
                break '__kf_loop_1;
            }
        }
    }
    {
        r#type = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = r#type; let __nv = (__old).wrapping_add(1); r#type = __nv; __old }; }
            if !(((r#type) < ((((15 as i32)) as u32)))) { break '__kf_loop_2; }
            {
                blk = { {
}
((((((((*((((((((&raw mut (*(rm)).hw_blks)) as *mut list_head)).wrapping_offset((r#type) as isize))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_rm_hw_blk) };
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut sde_rm_hw_blk = { {
}
(((((((((*(blk)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_rm_hw_blk) }; blk = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(blk)).list)) as *mut list_head)) as *const list_head), (((((((((&raw mut (*(rm)).hw_blks)) as *mut list_head)).wrapping_offset((r#type) as isize))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
                    if (((*(blk)).rsvp) == (rsvp)) {
                        (*(blk)).rsvp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_rsvp);
                        {
                            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"rel rsvp %d enc %d %d %d\n\0".as_ptr()) as *const u8), (*(rsvp)).seq, (*(rsvp)).enc_id, (*(blk)).r#type, (*(blk)).id);
                            } else {
                                (0 as i32);
                            }
                        }
                        _sde_rm_inc_resource_info(rm, (((&raw mut (*(rm)).avail_res)) as *mut msm_resource_caps_info), blk);
                    }
                    if (((*(blk)).rsvp_nxt) == (rsvp)) {
                        (*(blk)).rsvp_nxt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_rsvp);
                        {
                            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"rel rsvp_nxt %d enc %d %d %d\n\0".as_ptr()) as *const u8), (*(rsvp)).seq, (*(rsvp)).enc_id, (*(blk)).r#type, (*(blk)).id);
                            } else {
                                (0 as i32);
                            }
                        }
                    }
                }
            }
        }
    }
    kfree(((rsvp) as *const core::ffi::c_void));
}

// source line 2766
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_rm_release(mut rm: *mut sde_rm, mut enc: *mut drm_encoder, mut nxt: bool) {
    let mut rsvp: *mut sde_rm_rsvp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_rsvp);
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut top_ctrl: u64 = 0 as u64;
    '__lbl_end: {
        conn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
        top_ctrl = (0 as u64);
        if (((!(!(rm).is_null()))) || ((!(!(enc).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"sde_rm_release\0".as_ptr()) as *const u8), (2775 as i32)) };
            return;
        }
        r#priv = (((*((*(enc)).dev)).dev_private) as *mut msm_drm_private);
        if (!(!((*(r#priv)).kms).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms\n\0".as_ptr()) as *const u8), ((b"sde_rm_release\0".as_ptr()) as *const u8), (2781 as i32)) };
            return;
        }
        sde_kms = { {
}
((((((((*(r#priv)).kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
        mutex_lock((((&raw mut (*(rm)).rm_lock)) as *mut mutex));
        rsvp = _sde_rm_get_rsvp(rm, enc, nxt);
        if (!(!(rsvp).is_null())) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"failed to find rsvp for enc %d, nxt %d\0".as_ptr()) as *const u8), ((*(enc)).base).id, ((nxt) as i32));
                } else {
                    (0 as i32);
                }
            }
            break '__lbl_end;
        }
        if _sde_rm_is_display_in_cont_splash(sde_kms, enc) {
            _sde_rm_release_rsvp(rm, rsvp, conn);
            break '__lbl_end;
        }
        conn = _sde_rm_get_connector(enc);
        if (!(!(conn).is_null())) {
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_rm_release\0".as_ptr()) as *const u8), (2802 as i32), ((-1i128) as i32), ((*(enc)).base).id, (0 as i32), (4294967295 as u32), (3235823343 as u32));
            _sde_rm_release_rsvp(rm, rsvp, conn);
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"failed to get conn for enc %d nxt %d\n\0".as_ptr()) as *const u8), ((*(enc)).base).id, ((nxt) as i32));
                } else {
                    (0 as i32);
                }
            }
            break '__lbl_end;
        }
        top_ctrl = (if ((!((*(conn)).state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
((((((((*(conn)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((30 as i32)) as isize))).value } else { (0 as u64) });
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_rm_release\0".as_ptr()) as *const u8), (2812 as i32), ((-1i128) as i32), ((*(enc)).base).id, ((*(conn)).base).id, (*(rsvp)).seq, top_ctrl, ((nxt) as i32), (3235823343 as u32));
        if (((top_ctrl) & ((1 as u64)))) != 0 {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"rsvp[s%de%d] not releasing locked resources\n\0".as_ptr()) as *const u8), (*(rsvp)).seq, (*(rsvp)).enc_id);
                } else {
                    (0 as i32);
                }
            }
        } else {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"release rsvp[s%de%d]\n\0".as_ptr()) as *const u8), (*(rsvp)).seq, (*(rsvp)).enc_id);
                } else {
                    (0 as i32);
                }
            }
            _sde_rm_release_rsvp(rm, rsvp, conn);
        }
    } // label: end
    mutex_unlock((((&raw mut (*(rm)).rm_lock)) as *mut mutex));
}

// source line 2826
unsafe extern "C" fn _sde_rm_commit_rsvp(mut rm: *mut sde_rm, mut rsvp: *mut sde_rm_rsvp, mut conn_state: *mut drm_connector_state) {
    let mut blk: *mut sde_rm_hw_blk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_hw_blk);
    let mut r#type: u32 = 0 as u32;
    {
        r#type = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = r#type; let __nv = (__old).wrapping_add(1); r#type = __nv; __old }; }
            if !(((r#type) < ((((15 as i32)) as u32)))) { break '__kf_loop_1; }
            {
                blk = { {
}
((((((((*((((((((&raw mut (*(rm)).hw_blks)) as *mut list_head)).wrapping_offset((r#type) as isize))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_rm_hw_blk) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut sde_rm_hw_blk = { {
}
(((((((((*(blk)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_rm_hw_blk) }; blk = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(blk)).list)) as *mut list_head)) as *const list_head), (((((((((&raw mut (*(rm)).hw_blks)) as *mut list_head)).wrapping_offset((r#type) as isize))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    if ((!((*(blk)).rsvp_nxt).is_null()) && (((((*((*(conn_state)).best_encoder)).base).id) == ((*((*(blk)).rsvp_nxt)).enc_id)))) {
                        (*(blk)).rsvp = (*(blk)).rsvp_nxt;
                        (*(blk)).rsvp_nxt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_rsvp);
                        _sde_rm_dec_resource_info(rm, (((&raw mut (*(rm)).avail_res)) as *mut msm_resource_caps_info), blk);
                    }
                }
            }
        }
    }
    (*(rsvp)).pending = ((0 as i32)) != 0;
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"rsrv enc %d topology %d\n\0".as_ptr()) as *const u8), (*(rsvp)).enc_id, (*(rsvp)).topology);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_rm_commit_rsvp\0".as_ptr()) as *const u8), (2847 as i32), ((-1i128) as i32), (*(rsvp)).enc_id, (*(rsvp)).topology, (3235823343 as u32));
}

// source line 2850
unsafe extern "C" fn _sde_rm_populate_dp_lm_mask(mut rm: *mut sde_rm, mut conn: *mut drm_connector) {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut blk: *mut sde_rm_hw_blk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_hw_blk);
    if (((!(!(rm).is_null()))) || ((!(!(conn).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arguments\n\0".as_ptr()) as *const u8), ((b"_sde_rm_populate_dp_lm_mask\0".as_ptr()) as *const u8), (2857 as i32)) };
        return;
    }
    if (((*(conn)).connector_type) != ((10 as i32))) {
        return;
    }
    c_conn = { {
}
(((((((conn) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if (((!(!(c_conn).is_null()))) || ((!(!((*(c_conn)).encoder).is_null())))) {
        return;
    }
    {
        blk = { {
}
((((((((*((((((((&raw mut (*(rm)).hw_blks)) as *mut list_head)).wrapping_offset(((2 as i32)) as isize))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_rm_hw_blk) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sde_rm_hw_blk = { {
}
(((((((((*(blk)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_rm_hw_blk) }; blk = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(blk)).list)) as *mut list_head)) as *const list_head), (((((((((&raw mut (*(rm)).hw_blks)) as *mut list_head)).wrapping_offset(((2 as i32)) as isize))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(!((*(blk)).rsvp).is_null())) {
                continue '__kf_loop_1;
            }
            if (((*((*(blk)).rsvp)).enc_id) == (((*((*(c_conn)).encoder)).base).id)) {
                { let __lp = ((&raw mut (*(c_conn)).lm_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*(blk)).id).wrapping_sub((((1 as i32)) as u32)))) as u32))) as u32))); *__lp = __nv; __nv };
            }
        }
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"conn lm_mask %d for conn %d enc %d\n\0".as_ptr()) as *const u8), (*(c_conn)).lm_mask, ((*(conn)).base).id, ((*((*(c_conn)).encoder)).base).id);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_rm_populate_dp_lm_mask\0".as_ptr()) as *const u8), (2876 as i32), ((-1i128) as i32), ((*((*(c_conn)).encoder)).base).id, ((*(conn)).base).id, (*(c_conn)).lm_mask, (3235823343 as u32));
}

// source line 2880
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _sde_rm_poll_get_rsvp_nxt_locked(mut rm: *mut sde_rm, mut enc: *mut drm_encoder) -> *mut sde_rm_rsvp {
    let mut i: i32 = 0 as i32;
    let mut loop_count: u32 = (((20 as i32)) as u32);
    let mut rsvp_nxt: *mut sde_rm_rsvp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_rsvp);
    let mut sleep: u32 = { let __a: u32 = (((33000 as i32)) as u32); let __b: u32 = loop_count; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (loop_count))) { break '__kf_loop_1; }
            rsvp_nxt = _sde_rm_get_rsvp_nxt(rm, enc);
            if (!(!(rsvp_nxt).is_null())) {
                return rsvp_nxt;
            }
            mutex_unlock((((&raw mut (*(rm)).rm_lock)) as *mut mutex));
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"iteration i:%d sleep range:%uus to %uus\n\0".as_ptr()) as *const u8), i, sleep, ((sleep).wrapping_mul((((2 as i32)) as u32))));
                } else {
                    (0 as i32);
                }
            }
            usleep_range(((sleep) as u64), ((((sleep).wrapping_mul((((2 as i32)) as u32)))) as u64));
            mutex_lock((((&raw mut (*(rm)).rm_lock)) as *mut mutex));
        }
    }
    return _sde_rm_get_rsvp_nxt(rm, enc);
}

// source line 2903
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_rm_reserve(mut rm: *mut sde_rm, mut enc: *mut drm_encoder, mut crtc_state: *mut drm_crtc_state, mut conn_state: *mut drm_connector_state, mut test_only: bool) -> i32 {
    let mut rsvp_cur: *mut sde_rm_rsvp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_rsvp);
    let mut rsvp_nxt: *mut sde_rm_rsvp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_rsvp);
    let mut reqs: sde_rm_requirements = core::mem::zeroed::<sde_rm_requirements>();
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut comp_info: *mut msm_compression_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_compression_info);
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        '__lbl_commit_rsvp: {
            reqs = { let mut __init: sde_rm_requirements = core::mem::zeroed();
__init.top_ctrl = (0 as u64);
__init };
            ret = (0 as i32);
            if (((((((!(!(rm).is_null()))) || ((!(!(enc).is_null()))))) || ((!(!(crtc_state).is_null()))))) || ((!(!(conn_state).is_null())))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arguments\n\0".as_ptr()) as *const u8), ((b"sde_rm_reserve\0".as_ptr()) as *const u8), (2919 as i32)) };
                return ((22 as i32)).wrapping_neg();
            }
            if (((!(!((*(enc)).dev).is_null()))) || ((!(!((*((*(enc)).dev)).dev_private).is_null())))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]drm device invalid\n\0".as_ptr()) as *const u8), ((b"sde_rm_reserve\0".as_ptr()) as *const u8), (2924 as i32)) };
                return ((22 as i32)).wrapping_neg();
            }
            r#priv = (((*((*(enc)).dev)).dev_private) as *mut msm_drm_private);
            if (!(!((*(r#priv)).kms).is_null())) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms\n\0".as_ptr()) as *const u8), ((b"sde_rm_reserve\0".as_ptr()) as *const u8), (2929 as i32)) };
                return ((22 as i32)).wrapping_neg();
            }
            sde_kms = { {
}
((((((((*(r#priv)).kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
            sde_conn = { {
}
((((((((*(conn_state)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
            if (*(sde_conn)).shared {
                return (0 as i32);
            }
            if (((!(_sde_rm_is_display_in_cont_splash(sde_kms, enc)))) && ((!(msm_atomic_needs_modeset(crtc_state, conn_state))))) {
                return (0 as i32);
            }
            comp_info = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((688u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((688u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut msm_compression_info);
            if (!(!(comp_info).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"reserving hw for conn %d enc %d crtc %d test_only %d\n\0".as_ptr()) as *const u8), ((*((*(conn_state)).connector)).base).id, ((*(enc)).base).id, ((*((*(crtc_state)).crtc)).base).id, ((test_only) as i32));
                } else {
                    (0 as i32);
                }
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_rm_reserve\0".as_ptr()) as *const u8), (2953 as i32), ((-1i128) as i32), ((*(enc)).base).id, ((*((*(conn_state)).connector)).base).id, ((test_only) as i32), ((sde_crtc_state_in_lb_mode(crtc_state)) as i32), ((sde_encoder_is_loopback_display(enc)) as i32), (3235823343 as u32));
            mutex_lock((((&raw mut (*(rm)).rm_lock)) as *mut mutex));
            _sde_rm_print_rsvps(rm, (0 as u32));
            rsvp_cur = _sde_rm_get_rsvp_cur(rm, enc);
            rsvp_nxt = _sde_rm_get_rsvp_nxt(rm, enc);
            if (((((test_only) as i32)) != 0) && (!(rsvp_nxt).is_null())) {
                rsvp_nxt = _sde_rm_poll_get_rsvp_nxt_locked(rm, enc);
                rsvp_cur = _sde_rm_get_rsvp_cur(rm, enc);
                if !(rsvp_nxt).is_null() {
                    { {
}
_printk(((b"\x013[drm:%s:%d] poll timeout cur %d nxt %d enc %d\n\0".as_ptr()) as *const u8), ((b"sde_rm_reserve\0".as_ptr()) as *const u8), (2976 as i32), (if !(rsvp_cur).is_null() { (*(rsvp_cur)).seq } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(rsvp_nxt)).seq, ((*(enc)).base).id) };
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_rm_reserve\0".as_ptr()) as *const u8), (2978 as i32), ((-1i128) as i32), ((*(enc)).base).id, (if !(rsvp_cur).is_null() { (*(rsvp_cur)).seq } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(rsvp_nxt)).seq, (60333 as i32), (3235823343 as u32));
                    ret = ((11 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
            }
            if (((!(test_only))) && (!(rsvp_nxt).is_null())) {
                break '__lbl_commit_rsvp;
            }
            ((reqs).hw_res).comp_info = comp_info;
            ret = _sde_rm_populate_requirements(rm, enc, crtc_state, conn_state, (*(sde_kms)).catalog, (((&raw mut (reqs))) as *mut sde_rm_requirements));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to populate hw requirements\n\0".as_ptr()) as *const u8), ((b"sde_rm_reserve\0".as_ptr()) as *const u8), (2991 as i32)) };
                break '__lbl_end;
            }
            rsvp_nxt = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut sde_rm_rsvp);
            if (!(!(rsvp_nxt).is_null())) {
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            if ((((!(rsvp_cur).is_null()) && ((((test_only) as i32)) != 0))) && (((((*((((&raw mut (reqs))) as *mut sde_rm_requirements))).top_ctrl) & ((2 as u64)))) != 0)) {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"test_only & CLEAR: clear rsvp[s%de%d]\n\0".as_ptr()) as *const u8), (*(rsvp_cur)).seq, (*(rsvp_cur)).enc_id);
                    } else {
                        (0 as i32);
                    }
                }
                _sde_rm_release_rsvp(rm, rsvp_cur, (*(conn_state)).connector);
                rsvp_cur = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_rsvp);
                _sde_rm_print_rsvps(rm, (((1 as i32)) as u32));
            }
            ret = _sde_rm_make_next_rsvp(rm, enc, crtc_state, conn_state, rsvp_nxt, (((&raw mut (reqs))) as *mut sde_rm_requirements));
            _sde_rm_print_rsvps(rm, (((2 as i32)) as u32));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to reserve hw resources: %d, test_only %d\n\0".as_ptr()) as *const u8), ((b"sde_rm_reserve\0".as_ptr()) as *const u8), (3032 as i32), ret, ((test_only) as i32)) };
                _sde_rm_release_rsvp(rm, rsvp_nxt, (*(conn_state)).connector);
                break '__lbl_end;
            } else {
                if (((((test_only) as i32)) != 0) && ((!(((((*((((&raw mut (reqs))) as *mut sde_rm_requirements))).top_ctrl) & ((1 as u64)))) != 0)))) {
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"test_only: rsvp[s%de%d]\n\0".as_ptr()) as *const u8), (*(rsvp_nxt)).seq, (*(rsvp_nxt)).enc_id);
                        } else {
                            (0 as i32);
                        }
                    }
                    break '__lbl_end;
                } else {
                    if (((((test_only) as i32)) != 0) && (((((*((((&raw mut (reqs))) as *mut sde_rm_requirements))).top_ctrl) & ((1 as u64)))) != 0)) {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"test_only & LOCK: lock rsvp[s%de%d]\n\0".as_ptr()) as *const u8), (*(rsvp_nxt)).seq, (*(rsvp_nxt)).enc_id);
                        } else {
                            (0 as i32);
                        }
                    }
                }
            }
        } // label: commit_rsvp
        _sde_rm_release_rsvp(rm, rsvp_cur, (*(conn_state)).connector);
        _sde_rm_commit_rsvp(rm, rsvp_nxt, conn_state);
        _sde_rm_populate_dp_lm_mask(rm, (*(conn_state)).connector);
    } // label: end
    kfree(((comp_info) as *const core::ffi::c_void));
    _sde_rm_print_rsvps(rm, (((3 as i32)) as u32));
    mutex_unlock((((&raw mut (*(rm)).rm_lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 3063
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_rm_ext_blk_create_reserve(mut rm: *mut sde_rm, mut hw: *mut sde_rm_hw_blk, mut enc: *mut drm_encoder, mut pp_shd_hw: *mut sde_hw_blk_reg_map) -> i32 {
    let mut blk: *mut sde_rm_hw_blk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_hw_blk);
    let mut rsvp: *mut sde_rm_rsvp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_rsvp);
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        blk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_hw_blk);
        ret = (0 as i32);
        if (((((!(!(rm).is_null()))) || ((!(!(hw).is_null()))))) || ((!(!(enc).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid parameters\n\0".as_ptr()) as *const u8), ((b"sde_rm_ext_blk_create_reserve\0".as_ptr()) as *const u8), (3072 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        if (((*(hw)).r#type) >= ((((15 as i32)) as u32))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid HW type\n\0".as_ptr()) as *const u8), ((b"sde_rm_ext_blk_create_reserve\0".as_ptr()) as *const u8), (3077 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(rm)).rm_lock)) as *mut mutex));
        rsvp = _sde_rm_get_rsvp_cur(rm, enc);
        if (!(!(rsvp).is_null())) {
            rsvp = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_rm_rsvp);
            if (!(!(rsvp).is_null())) {
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            (*(rsvp)).seq = { let __lp = ((&raw mut (*(rm)).rsvp_next_seq)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
            (*(rsvp)).enc_id = ((*(enc)).base).id;
            list_add_tail((((&raw mut (*(rsvp)).list)) as *mut list_head), (((&raw mut (*(rm)).rsvps)) as *mut list_head));
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"create rsvp %d for enc %d\n\0".as_ptr()) as *const u8), (*(rsvp)).seq, (*(rsvp)).enc_id);
                } else {
                    (0 as i32);
                }
            }
        }
        blk = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((48u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((48u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut sde_rm_hw_blk);
        if (!(!(blk).is_null())) {
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        (*(blk)).r#type = (*(hw)).r#type;
        (*(blk)).id = (*(hw)).id;
        (*(blk)).hw = pp_shd_hw;
        (*(blk)).rsvp = rsvp;
        list_add_tail((((&raw mut (*(blk)).list)) as *mut list_head), (((((((&raw mut (*(rm)).hw_blks)) as *mut list_head)).wrapping_offset(((*(hw)).r#type) as isize))) as *mut list_head));
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"create blk %d %d for rsvp %d enc %d\n\0".as_ptr()) as *const u8), (*(blk)).r#type, (*(blk)).id, (*(rsvp)).seq, (*(rsvp)).enc_id);
            } else {
                (0 as i32);
            }
        }
    } // label: end
    if (ret) != 0 {
        kfree(((rsvp) as *const core::ffi::c_void));
        kfree(((blk) as *const core::ffi::c_void));
    }
    mutex_unlock((((&raw mut (*(rm)).rm_lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 3120
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_rm_ext_blk_create_reserve_lm(mut rm: *mut sde_rm, mut hw: *mut sde_rm_hw_blk, mut enc: *mut drm_encoder, mut sde_hw_lm: *mut sde_hw_mixer) -> i32 {
    let mut blk: *mut sde_rm_hw_blk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_hw_blk);
    let mut rsvp: *mut sde_rm_rsvp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_rsvp);
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        blk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_hw_blk);
        ret = (0 as i32);
        if (((((((!(!(rm).is_null()))) || ((!(!(hw).is_null()))))) || ((!(!(enc).is_null()))))) || ((!(!(sde_hw_lm).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid parameters\n\0".as_ptr()) as *const u8), ((b"sde_rm_ext_blk_create_reserve_lm\0".as_ptr()) as *const u8), (3129 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        if (((*(hw)).r#type) >= ((((15 as i32)) as u32))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid HW type\n\0".as_ptr()) as *const u8), ((b"sde_rm_ext_blk_create_reserve_lm\0".as_ptr()) as *const u8), (3134 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(rm)).rm_lock)) as *mut mutex));
        rsvp = _sde_rm_get_rsvp_cur(rm, enc);
        if (!(!(rsvp).is_null())) {
            rsvp = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_rm_rsvp);
            if (!(!(rsvp).is_null())) {
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            (*(rsvp)).seq = { let __lp = ((&raw mut (*(rm)).rsvp_next_seq)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
            (*(rsvp)).enc_id = ((*(enc)).base).id;
            list_add_tail((((&raw mut (*(rsvp)).list)) as *mut list_head), (((&raw mut (*(rm)).rsvps)) as *mut list_head));
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"create rsvp %d for enc %d\n\0".as_ptr()) as *const u8), (*(rsvp)).seq, (*(rsvp)).enc_id);
                } else {
                    (0 as i32);
                }
            }
        }
        blk = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((48u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((48u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut sde_rm_hw_blk);
        if (!(!(blk).is_null())) {
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        (*(blk)).r#type = (*(hw)).r#type;
        (*(blk)).id = (*(hw)).id;
        (*(blk)).hw = (((&raw mut (*(sde_hw_lm)).hw)) as *mut sde_hw_blk_reg_map);
        (*(blk)).rsvp = rsvp;
        list_add_tail((((&raw mut (*(blk)).list)) as *mut list_head), (((((((&raw mut (*(rm)).hw_blks)) as *mut list_head)).wrapping_offset(((*(hw)).r#type) as isize))) as *mut list_head));
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"create blk %d %d for rsvp %d enc %d\n\0".as_ptr()) as *const u8), (*(blk)).r#type, (*(blk)).id, (*(rsvp)).seq, (*(rsvp)).enc_id);
            } else {
                (0 as i32);
            }
        }
    } // label: end
    if (ret) != 0 {
        kfree(((rsvp) as *const core::ffi::c_void));
        kfree(((blk) as *const core::ffi::c_void));
    }
    mutex_unlock((((&raw mut (*(rm)).rm_lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 3177
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_rm_ext_blk_create_reserve_ctl(mut rm: *mut sde_rm, mut hw: *mut sde_rm_hw_blk, mut enc: *mut drm_encoder, mut sde_hw_ctl: *mut sde_hw_ctl) -> i32 {
    let mut blk: *mut sde_rm_hw_blk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_hw_blk);
    let mut rsvp: *mut sde_rm_rsvp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_rsvp);
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        blk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm_hw_blk);
        ret = (0 as i32);
        if (((((((!(!(rm).is_null()))) || ((!(!(hw).is_null()))))) || ((!(!(enc).is_null()))))) || ((!(!(sde_hw_ctl).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid parameters\n\0".as_ptr()) as *const u8), ((b"sde_rm_ext_blk_create_reserve_ctl\0".as_ptr()) as *const u8), (3186 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        if (((*(hw)).r#type) >= ((((15 as i32)) as u32))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid HW type\n\0".as_ptr()) as *const u8), ((b"sde_rm_ext_blk_create_reserve_ctl\0".as_ptr()) as *const u8), (3191 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(rm)).rm_lock)) as *mut mutex));
        rsvp = _sde_rm_get_rsvp_cur(rm, enc);
        if (!(!(rsvp).is_null())) {
            rsvp = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_rm_rsvp);
            if (!(!(rsvp).is_null())) {
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            (*(rsvp)).seq = { let __lp = ((&raw mut (*(rm)).rsvp_next_seq)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
            (*(rsvp)).enc_id = ((*(enc)).base).id;
            list_add_tail((((&raw mut (*(rsvp)).list)) as *mut list_head), (((&raw mut (*(rm)).rsvps)) as *mut list_head));
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"create rsvp %d for enc %d\n\0".as_ptr()) as *const u8), (*(rsvp)).seq, (*(rsvp)).enc_id);
                } else {
                    (0 as i32);
                }
            }
        }
        blk = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((48u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((48u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut sde_rm_hw_blk);
        if (!(!(blk).is_null())) {
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        (*(blk)).r#type = (*(hw)).r#type;
        (*(blk)).id = (*(hw)).id;
        (*(blk)).hw = (((&raw mut (*(sde_hw_ctl)).hw)) as *mut sde_hw_blk_reg_map);
        (*(blk)).rsvp = rsvp;
        list_add_tail((((&raw mut (*(blk)).list)) as *mut list_head), (((((((&raw mut (*(rm)).hw_blks)) as *mut list_head)).wrapping_offset(((*(hw)).r#type) as isize))) as *mut list_head));
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"create blk %d %d for rsvp %d enc %d\n\0".as_ptr()) as *const u8), (*(blk)).r#type, (*(blk)).id, (*(rsvp)).seq, (*(rsvp)).enc_id);
            } else {
                (0 as i32);
            }
        }
    } // label: end
    if (ret) != 0 {
        kfree(((rsvp) as *const core::ffi::c_void));
        kfree(((blk) as *const core::ffi::c_void));
    }
    mutex_unlock((((&raw mut (*(rm)).rm_lock)) as *mut mutex));
    return ret;
    0 as i32
}

