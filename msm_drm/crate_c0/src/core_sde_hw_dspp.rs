// ===========================================================================
// LAYER 1: Module Core Logic — sde_hw_dspp
// Source: qcom/opensource/display-drivers/msm/sde/sde_hw_dspp.c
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
    pub static mut dspp_blocks: [Option<unsafe extern "C" fn(*mut sde_hw_dspp)>; 23] = [None; 23];
}
use __globals::dspp_blocks;

// source line 23
unsafe extern "C" fn _dspp_offset(mut dspp: u32, mut m: *mut sde_mdss_cfg, mut addr: *mut core::ffi::c_void, mut b: *mut sde_hw_blk_reg_map) -> *mut sde_dspp_cfg {
    let mut i: i32 = 0 as i32;
    if (((((!(!(m).is_null()))) || ((!(!(addr).is_null()))))) || ((!(!(b).is_null())))) {
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_dspp_cfg);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(m)).dspp_count))) { break '__kf_loop_1; }
            if ((dspp) == (((*((((&raw mut (*(m)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset((i) as isize))).id)) {
                (*(b)).base_off = addr;
                (*(b)).blk_off = ((*((((&raw mut (*(m)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset((i) as isize))).base;
                (*(b)).length = ((*((((&raw mut (*(m)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset((i) as isize))).len;
                (*(b)).hw_rev = (*(m)).hw_rev;
                (*(b)).log_mask = (((4 as i32)) as u32);
                return (((((((&raw mut (*(m)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset((i) as isize))) as *mut sde_dspp_cfg);
            }
        }
    }
    return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_dspp_cfg);
}

// source line 47
unsafe extern "C" fn dspp_igc(mut c: *mut sde_hw_dspp) {
    let mut ret: i32 = (0 as i32);
    if ((((*((*((*(c)).cap)).sblk)).igc).version) == ((((196609 as i32)) as u32))) {
        ret = reg_dmav1_init_dspp_op_v4((1 as i32), c);
        if (!((ret) != 0)) {
            ((*(c)).ops).setup_igc = Some(reg_dmav1_setup_dspp_igcv31);
        } else {
            ((*(c)).ops).setup_igc = Some(sde_setup_dspp_igcv3);
        }
    } else {
        if ((((*((*((*(c)).cap)).sblk)).igc).version) == ((((262144 as i32)) as u32))) {
            ((*(c)).ops).setup_igc = (Option::<unsafe extern "C" fn(*mut sde_hw_dspp, *mut core::ffi::c_void)>::None);
            ret = reg_dmav2_init_dspp_op_v4((1 as i32), c);
            if (!((ret) != 0)) {
                ((*(c)).ops).setup_igc = Some(reg_dmav2_setup_dspp_igcv4);
            }
        } else {
            if ((((*((*((*(c)).cap)).sblk)).igc).version) == ((((327680 as i32)) as u32))) {
                ((*(c)).ops).setup_igc = (Option::<unsafe extern "C" fn(*mut sde_hw_dspp, *mut core::ffi::c_void)>::None);
                ret = reg_dmav2_init_dspp_op_v4((1 as i32), c);
                if (!((ret) != 0)) {
                    ((*(c)).ops).setup_igc = Some(reg_dmav2_setup_dspp_igcv5);
                }
            }
        }
    }
}

// source line 72
unsafe extern "C" fn dspp_pcc(mut c: *mut sde_hw_dspp) {
    let mut ret: i32 = (0 as i32);
    if ((((*((*((*(c)).cap)).sblk)).pcc).version) == ((((65543 as i32)) as u32))) {
        ((*(c)).ops).setup_pcc = Some(sde_setup_dspp_pcc_v1_7);
    } else {
        if ((((*((*((*(c)).cap)).sblk)).pcc).version) == ((((262144 as i32)) as u32))) {
            ret = reg_dmav1_init_dspp_op_v4((2 as i32), c);
            if (!((ret) != 0)) {
                ((*(c)).ops).setup_pcc = Some(reg_dmav1_setup_dspp_pccv4);
            } else {
                ((*(c)).ops).setup_pcc = Some(sde_setup_dspp_pccv4);
            }
        } else {
            if ((((((*((*((*(c)).cap)).sblk)).pcc).version) == ((((327680 as i32)) as u32)))) || (((((*((*((*(c)).cap)).sblk)).pcc).version) == ((((393216 as i32)) as u32))))) {
                ret = reg_dmav1_init_dspp_op_v4((2 as i32), c);
                if (!((ret) != 0)) {
                    ((*(c)).ops).setup_pcc = Some(reg_dmav1_setup_dspp_pccv5);
                } else {
                    ((*(c)).ops).setup_pcc = (Option::<unsafe extern "C" fn(*mut sde_hw_dspp, *mut core::ffi::c_void)>::None);
                }
            }
        }
    }
}

// source line 97
unsafe extern "C" fn dspp_gc(mut c: *mut sde_hw_dspp) {
    let mut ret: i32 = (0 as i32);
    if ((((*((*((*(c)).cap)).sblk)).gc).version) == ((((65544 as i32)) as u32))) {
        ret = reg_dmav1_init_dspp_op_v4((3 as i32), c);
        if (!((ret) != 0)) {
            ((*(c)).ops).setup_gc = Some(reg_dmav1_setup_dspp_gcv18);
        } else {
            ((*(c)).ops).setup_gc = Some(sde_setup_dspp_gc_v1_7);
        }
    } else {
        if ((((*((*((*(c)).cap)).sblk)).gc).version) == ((((131072 as i32)) as u32))) {
            ret = reg_dmav1_init_dspp_op_v4((3 as i32), c);
            if (!((ret) != 0)) {
                ((*(c)).ops).setup_gc = Some(reg_dmav1_setup_dspp_gcv2);
            } else {
                ((*(c)).ops).setup_gc = (Option::<unsafe extern "C" fn(*mut sde_hw_dspp, *mut core::ffi::c_void)>::None);
            }
        }
    }
}

// source line 120
unsafe extern "C" fn dspp_hsic(mut c: *mut sde_hw_dspp) {
    let mut ret: i32 = (0 as i32);
    if ((((*((*((*(c)).cap)).sblk)).hsic).version) == ((((65543 as i32)) as u32))) {
        ret = reg_dmav1_init_dspp_op_v4((4 as i32), c);
        if (!((ret) != 0)) {
            ((*(c)).ops).setup_pa_hsic = Some(reg_dmav1_setup_dspp_pa_hsicv17);
        } else {
            ((*(c)).ops).setup_pa_hsic = Some(sde_setup_dspp_pa_hsic_v17);
        }
    }
}

// source line 133
unsafe extern "C" fn dspp_memcolor(mut c: *mut sde_hw_dspp) {
    let mut ret: i32 = (0 as i32);
    if ((((*((*((*(c)).cap)).sblk)).memcolor).version) == ((((65543 as i32)) as u32))) {
        ret = reg_dmav1_init_dspp_op_v4((5 as i32), c);
        if (!((ret) != 0)) {
            ((*(c)).ops).setup_pa_memcol_skin = Some(reg_dmav1_setup_dspp_memcol_skinv17);
            ((*(c)).ops).setup_pa_memcol_sky = Some(reg_dmav1_setup_dspp_memcol_skyv17);
            ((*(c)).ops).setup_pa_memcol_foliage = Some(reg_dmav1_setup_dspp_memcol_folv17);
            ((*(c)).ops).setup_pa_memcol_prot = Some(reg_dmav1_setup_dspp_memcol_protv17);
        } else {
            ((*(c)).ops).setup_pa_memcol_skin = Some(sde_setup_dspp_memcol_skin_v17);
            ((*(c)).ops).setup_pa_memcol_sky = Some(sde_setup_dspp_memcol_sky_v17);
            ((*(c)).ops).setup_pa_memcol_foliage = Some(sde_setup_dspp_memcol_foliage_v17);
            ((*(c)).ops).setup_pa_memcol_prot = Some(sde_setup_dspp_memcol_prot_v17);
        }
    }
}

// source line 161
unsafe extern "C" fn dspp_sixzone(mut c: *mut sde_hw_dspp) {
    let mut ret: i32 = (0 as i32);
    if ((((*((*((*(c)).cap)).sblk)).sixzone).version) == ((((65543 as i32)) as u32))) {
        ret = reg_dmav1_init_dspp_op_v4((6 as i32), c);
        if (!((ret) != 0)) {
            ((*(c)).ops).setup_sixzone = Some(reg_dmav1_setup_dspp_sixzonev17);
        } else {
            ((*(c)).ops).setup_sixzone = Some(sde_setup_dspp_sixzone_v17);
        }
    } else {
        if ((((*((*((*(c)).cap)).sblk)).sixzone).version) == ((((131072 as i32)) as u32))) {
            ((*(c)).ops).setup_sixzone = (Option::<unsafe extern "C" fn(*mut sde_hw_dspp, *mut core::ffi::c_void)>::None);
            ret = reg_dmav2_init_dspp_op_v4((6 as i32), c);
            if (!((ret) != 0)) {
                ((*(c)).ops).setup_sixzone = Some(reg_dmav2_setup_dspp_sixzonev2);
            }
        }
    }
}

// source line 180
unsafe extern "C" fn dspp_gamut(mut c: *mut sde_hw_dspp) {
    let mut ret: i32 = (0 as i32);
    if ((((*((*((*(c)).cap)).sblk)).gamut).version) == ((((262144 as i32)) as u32))) {
        ret = reg_dmav1_init_dspp_op_v4((7 as i32), c);
        if (!((ret) != 0)) {
            ((*(c)).ops).setup_gamut = Some(reg_dmav1_setup_dspp_3d_gamutv4);
        } else {
            ((*(c)).ops).setup_gamut = Some(sde_setup_dspp_3d_gamutv4);
        }
    } else {
        if ((((*((*((*(c)).cap)).sblk)).gamut).version) == ((((262145 as i32)) as u32))) {
            ret = reg_dmav1_init_dspp_op_v4((7 as i32), c);
            if (!((ret) != 0)) {
                ((*(c)).ops).setup_gamut = Some(reg_dmav1_setup_dspp_3d_gamutv41);
            } else {
                ((*(c)).ops).setup_gamut = Some(sde_setup_dspp_3d_gamutv41);
            }
        } else {
            if ((((*((*((*(c)).cap)).sblk)).gamut).version) == ((((262146 as i32)) as u32))) {
                ret = reg_dmav1_init_dspp_op_v4((7 as i32), c);
                ((*(c)).ops).setup_gamut = (Option::<unsafe extern "C" fn(*mut sde_hw_dspp, *mut core::ffi::c_void)>::None);
                if (!((ret) != 0)) {
                    ((*(c)).ops).setup_gamut = Some(reg_dmav1_setup_dspp_3d_gamutv42);
                }
            } else {
                if ((((*((*((*(c)).cap)).sblk)).gamut).version) == ((((262147 as i32)) as u32))) {
                    ((*(c)).ops).setup_gamut = (Option::<unsafe extern "C" fn(*mut sde_hw_dspp, *mut core::ffi::c_void)>::None);
                    ret = reg_dmav2_init_dspp_op_v4((7 as i32), c);
                    if (!((ret) != 0)) {
                        ((*(c)).ops).setup_gamut = Some(reg_dmav2_setup_dspp_3d_gamutv43);
                    }
                }
            }
        }
    }
}

// source line 212
unsafe extern "C" fn dspp_dither(mut c: *mut sde_hw_dspp) {
    if ((((*((*((*(c)).cap)).sblk)).dither).version) == ((((65543 as i32)) as u32))) {
        ((*(c)).ops).setup_pa_dither = Some(sde_setup_dspp_dither_v1_7);
    }
}

// source line 218
unsafe extern "C" fn dspp_hist(mut c: *mut sde_hw_dspp) {
    if ((((*((*((*(c)).cap)).sblk)).hist).version) == ((((65543 as i32)) as u32))) {
        ((*(c)).ops).setup_histogram = Some(sde_setup_dspp_hist_v1_7);
        ((*(c)).ops).read_histogram = Some(sde_read_dspp_hist_v1_7);
        ((*(c)).ops).lock_histogram = Some(sde_lock_dspp_hist_v1_7);
    }
}

// source line 227
unsafe extern "C" fn dspp_vlut(mut c: *mut sde_hw_dspp) {
    let mut ret: i32 = (0 as i32);
    if ((((*((*((*(c)).cap)).sblk)).vlut).version) == ((((65543 as i32)) as u32))) {
        ((*(c)).ops).setup_vlut = Some(sde_setup_dspp_pa_vlut_v1_7);
    } else {
        if ((((*((*((*(c)).cap)).sblk)).vlut).version) == ((((65544 as i32)) as u32))) {
            ret = reg_dmav1_init_dspp_op_v4((10 as i32), c);
            if (!((ret) != 0)) {
                ((*(c)).ops).setup_vlut = Some(reg_dmav1_setup_dspp_vlutv18);
            } else {
                ((*(c)).ops).setup_vlut = Some(sde_setup_dspp_pa_vlut_v1_8);
            }
        }
    }
}

// source line 243
unsafe extern "C" fn dspp_ad(mut c: *mut sde_hw_dspp) {
    if ((((*((*((*(c)).cap)).sblk)).ad).version) == ((((262144 as i32)) as u32))) {
        ((*(c)).ops).setup_ad = Some(sde_setup_dspp_ad4);
        ((*(c)).ops).ad_read_intr_resp = Some(sde_read_intr_resp_ad4);
        ((*(c)).ops).validate_ad = Some(sde_validate_dspp_ad4);
    }
}

// source line 252
unsafe extern "C" fn dspp_ltm(mut c: *mut sde_hw_dspp) {
    let mut ret: i32 = (0 as i32);
    ((*(c)).ops).validate_ltm_roi = (Option::<unsafe extern "C" fn(*mut sde_hw_dspp, *mut core::ffi::c_void) -> i32>::None);
    if ((((((((((*((*((*(c)).cap)).sblk)).ltm).version) == ((((65536 as i32)) as u32)))) || (((((*((*((*(c)).cap)).sblk)).ltm).version) == ((((65537 as i32)) as u32)))))) || (((((*((*((*(c)).cap)).sblk)).ltm).version) == ((((65538 as i32)) as u32)))))) || (((((*((*((*(c)).cap)).sblk)).ltm).version) == ((((65539 as i32)) as u32))))) {
        ret = reg_dmav1_init_ltm_op_v6((1 as i32), c);
        if (!((ret) != 0)) {
            ret = reg_dmav1_init_ltm_op_v6((2 as i32), c);
        }
        if (!((ret) != 0)) {
            ret = reg_dmav1_init_ltm_op_v6((3 as i32), c);
        }
        if (!((ret) != 0)) {
            if ((((((*((*((*(c)).cap)).sblk)).ltm).version) == ((((65538 as i32)) as u32)))) || (((((*((*((*(c)).cap)).sblk)).ltm).version) == ((((65539 as i32)) as u32))))) {
                ((*(c)).ops).setup_ltm_vlut = Some(reg_dmav1_setup_ltm_vlutv1_2);
                ((*(c)).ops).setup_ltm_hist_ctrl = Some(sde_setup_dspp_ltm_hist_ctrlv1_2);
                ((*(c)).ops).clear_ltm_merge_mode = Some(sde_ltm_clear_merge_modev1_2);
            } else {
                ((*(c)).ops).setup_ltm_vlut = Some(reg_dmav1_setup_ltm_vlutv1);
                ((*(c)).ops).setup_ltm_hist_ctrl = Some(sde_setup_dspp_ltm_hist_ctrlv1);
                ((*(c)).ops).clear_ltm_merge_mode = Some(sde_ltm_clear_merge_mode);
            }
            if ((((*((*((*(c)).cap)).sblk)).ltm).version) == ((((65539 as i32)) as u32))) {
                ((*(c)).ops).setup_ltm_roi = Some(reg_dmav1_setup_ltm_roiv1_3);
                ((*(c)).ops).validate_ltm_roi = Some(sde_validate_ltm_roiv1_3);
            } else {
                ((*(c)).ops).setup_ltm_roi = Some(reg_dmav1_setup_ltm_roiv1);
            }
            ((*(c)).ops).setup_ltm_init = Some(reg_dmav1_setup_ltm_initv1);
            ((*(c)).ops).setup_ltm_thresh = Some(sde_setup_dspp_ltm_threshv1);
            ((*(c)).ops).setup_ltm_hist_buffer = Some(sde_setup_dspp_ltm_hist_bufferv1);
            ((*(c)).ops).ltm_read_intr_status = Some(sde_ltm_read_intr_status);
        } else {
            ((*(c)).ops).setup_ltm_init = (Option::<unsafe extern "C" fn(*mut sde_hw_dspp, *mut core::ffi::c_void)>::None);
            ((*(c)).ops).setup_ltm_roi = (Option::<unsafe extern "C" fn(*mut sde_hw_dspp, *mut core::ffi::c_void)>::None);
            ((*(c)).ops).setup_ltm_vlut = (Option::<unsafe extern "C" fn(*mut sde_hw_dspp, *mut core::ffi::c_void)>::None);
            ((*(c)).ops).setup_ltm_thresh = (Option::<unsafe extern "C" fn(*mut sde_hw_dspp, *mut core::ffi::c_void)>::None);
            ((*(c)).ops).setup_ltm_hist_ctrl = (Option::<unsafe extern "C" fn(*mut sde_hw_dspp, *mut core::ffi::c_void, bool, u64)>::None);
            ((*(c)).ops).setup_ltm_hist_buffer = (Option::<unsafe extern "C" fn(*mut sde_hw_dspp, u64)>::None);
            ((*(c)).ops).ltm_read_intr_status = (Option::<unsafe extern "C" fn(*mut sde_hw_dspp, *mut u32)>::None);
            ((*(c)).ops).clear_ltm_merge_mode = (Option::<unsafe extern "C" fn(*mut sde_hw_dspp)>::None);
        }
        if (((!((ret) != 0))) && (((((((((*((*((*(c)).cap)).sblk)).ltm).version) == ((((65537 as i32)) as u32)))) || (((((*((*((*(c)).cap)).sblk)).ltm).version) == ((((65538 as i32)) as u32)))))) || (((((*((*((*(c)).cap)).sblk)).ltm).version) == ((((65539 as i32)) as u32))))))) {
            (*(c)).ltm_checksum_support = ((1 as i32)) != 0;
        } else {
            (*(c)).ltm_checksum_support = ((0 as i32)) != 0;
        }
    }
}

// source line 323
unsafe extern "C" fn dspp_rc(mut c: *mut sde_hw_dspp) {
    let mut ret: i32 = (0 as i32);
    if (!(!(c).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arguments\n\0".as_ptr()) as *const u8), ((b"dspp_rc\0".as_ptr()) as *const u8), (328 as i32)) };
        return;
    }
    if ((((((*((*((*(c)).cap)).sblk)).rc).version) == ((((65536 as i32)) as u32)))) || (((((*((*((*(c)).cap)).sblk)).rc).version) == ((((65537 as i32)) as u32))))) {
        ret = sde_hw_rc_init(c);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]rc init failed, ret %d\n\0".as_ptr()) as *const u8), ((b"dspp_rc\0".as_ptr()) as *const u8), (336 as i32), ret) };
            return;
        }
        ret = reg_dmav1_init_dspp_op_v4((15 as i32), c);
        if (!((ret) != 0)) {
            ((*(c)).ops).setup_rc_mask = Some(reg_dmav1_setup_rc_mask_configv1);
            ((*(c)).ops).setup_rc_pu_roi = Some(reg_dmav1_setup_rc_pu_configv1);
        } else {
            ((*(c)).ops).setup_rc_mask = Some(sde_hw_rc_setup_mask);
            ((*(c)).ops).setup_rc_pu_roi = Some(sde_hw_rc_setup_pu_roi);
        }
        ((*(c)).ops).validate_rc_mask = Some(sde_hw_rc_check_mask);
        ((*(c)).ops).validate_rc_pu_roi = Some(sde_hw_rc_check_pu_roi);
    }
}

// source line 355
unsafe extern "C" fn dspp_spr(mut c: *mut sde_hw_dspp) {
    let mut ret: i32 = (0 as i32);
    if (!(!(c).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arguments\n\0".as_ptr()) as *const u8), ((b"dspp_spr\0".as_ptr()) as *const u8), (360 as i32)) };
        return;
    }
    ((*(c)).ops).validate_spr_init_config = (Option::<unsafe extern "C" fn(*mut sde_hw_dspp, *mut core::ffi::c_void) -> i32>::None);
    ((*(c)).ops).validate_spr_udc_config = (Option::<unsafe extern "C" fn(*mut sde_hw_dspp, *mut core::ffi::c_void) -> i32>::None);
    ((*(c)).ops).setup_spr_init_config = (Option::<unsafe extern "C" fn(*mut sde_hw_dspp, *mut core::ffi::c_void)>::None);
    ((*(c)).ops).setup_spr_udc_config = (Option::<unsafe extern "C" fn(*mut sde_hw_dspp, *mut core::ffi::c_void)>::None);
    ((*(c)).ops).setup_spr_pu_config = (Option::<unsafe extern "C" fn(*mut sde_hw_dspp, *mut core::ffi::c_void)>::None);
    ((*(c)).ops).read_spr_opr_value = (Option::<unsafe extern "C" fn(*mut sde_hw_dspp, *mut u32) -> i32>::None);
    if ((((*((*((*(c)).cap)).sblk)).spr).version) == ((((65536 as i32)) as u32))) {
        ret = reg_dmav2_init_spr_op_v1((1 as i32), c);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]regdma init failed for spr, ret %d\n\0".as_ptr()) as *const u8), ((b"dspp_spr\0".as_ptr()) as *const u8), (374 as i32), ret) };
            return;
        }
        ((*(c)).ops).setup_spr_init_config = Some(reg_dmav1_setup_spr_init_cfgv1);
        ((*(c)).ops).setup_spr_pu_config = Some(reg_dmav1_setup_spr_pu_cfgv1);
        ((*(c)).ops).read_spr_opr_value = Some(sde_spr_read_opr_value);
    } else {
        if ((((*((*((*(c)).cap)).sblk)).spr).version) == ((((131072 as i32)) as u32))) {
            ret = reg_dmav2_init_spr_op_v1((1 as i32), c);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]regdma init failed for spr, ret %d\n\0".as_ptr()) as *const u8), ((b"dspp_spr\0".as_ptr()) as *const u8), (384 as i32), ret) };
                return;
            }
            ret = reg_dmav2_init_spr_op_v1((2 as i32), c);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]regdma init failed for spr udc, ret %d\n\0".as_ptr()) as *const u8), ((b"dspp_spr\0".as_ptr()) as *const u8), (390 as i32), ret) };
                return;
            }
            ((*(c)).ops).validate_spr_init_config = Some(sde_spr_check_init_cfg);
            ((*(c)).ops).validate_spr_udc_config = Some(sde_spr_check_udc_cfg);
            ((*(c)).ops).setup_spr_init_config = Some(reg_dmav1_setup_spr_init_cfgv2);
            ((*(c)).ops).setup_spr_udc_config = Some(reg_dmav1_setup_spr_udc_cfgv2);
            ((*(c)).ops).setup_spr_pu_config = Some(reg_dmav1_setup_spr_pu_cfgv2);
            ((*(c)).ops).read_spr_opr_value = Some(sde_spr_read_opr_value);
        }
    }
}

// source line 403
unsafe extern "C" fn dspp_demura(mut c: *mut sde_hw_dspp) {
    let mut ret: i32 = 0 as i32;
    ((*(c)).ops).setup_demura_cfg = (Option::<unsafe extern "C" fn(*mut sde_hw_dspp, *mut core::ffi::c_void)>::None);
    ((*(c)).ops).setup_demura_backlight_cfg = (Option::<unsafe extern "C" fn(*mut sde_hw_dspp, *mut sde_hw_cp_cfg)>::None);
    ((*(c)).ops).setup_demura_cfg0_param2 = (Option::<unsafe extern "C" fn(*mut sde_hw_dspp, *mut core::ffi::c_void)>::None);
    if ((((*((*((*(c)).cap)).sblk)).demura).version) == ((((65536 as i32)) as u32))) {
        ret = reg_dmav1_init_dspp_op_v4((14 as i32), c);
        if (!((ret) != 0)) {
            ret = reg_dmav1_init_dspp_op_v4((18 as i32), c);
        }
        if (!((ret) != 0)) {
            ((*(c)).ops).setup_demura_cfg = Some(reg_dmav1_setup_demurav1);
            ((*(c)).ops).setup_demura_backlight_cfg = Some(sde_demura_backlight_cfg);
            ((*(c)).ops).demura_read_plane_status = Some(sde_demura_read_plane_status);
            ((*(c)).ops).setup_demura_pu_config = Some(sde_demura_pu_cfg);
            ((*(c)).ops).setup_demura_cfg0_param2 = Some(reg_dmav1_setup_demura_cfg0_param2);
        }
    } else {
        if ((((*((*((*(c)).cap)).sblk)).demura).version) == ((((131072 as i32)) as u32))) {
            ret = reg_dmav1_init_dspp_op_v4((14 as i32), c);
            if (!((ret) != 0)) {
                ret = reg_dmav1_init_dspp_op_v4((18 as i32), c);
            }
            if (!((ret) != 0)) {
                ((*(c)).ops).setup_demura_cfg = Some(reg_dmav1_setup_demurav2);
                ((*(c)).ops).setup_demura_backlight_cfg = Some(sde_demura_backlight_cfg);
                ((*(c)).ops).demura_read_plane_status = Some(sde_demura_read_plane_status);
                ((*(c)).ops).setup_demura_pu_config = Some(sde_demura_pu_cfg);
                ((*(c)).ops).setup_demura_cfg0_param2 = Some(reg_dmav1_setup_demura_cfg0_param2);
            } else {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Regdma init dspp op failed for DemuraV2\n\0".as_ptr()) as *const u8), ((b"dspp_demura\0".as_ptr()) as *const u8), (437 as i32)) };
            }
        } else {
            if ((((*((*((*(c)).cap)).sblk)).demura).version) == ((((196608 as i32)) as u32))) {
                ret = reg_dmav1_init_dspp_op_v4((14 as i32), c);
                if (!((ret) != 0)) {
                    ret = reg_dmav1_init_dspp_op_v4((18 as i32), c);
                }
                if (!((ret) != 0)) {
                    ((*(c)).ops).setup_demura_cfg = Some(reg_dmav1_setup_demurav3);
                    ((*(c)).ops).setup_demura_backlight_cfg = Some(sde_demura_backlight_cfg);
                    ((*(c)).ops).demura_read_plane_status = Some(sde_demura_read_plane_status_v3);
                    ((*(c)).ops).setup_demura_pu_config = Some(sde_demura_pu_cfg);
                    ((*(c)).ops).setup_demura_cfg0_param2 = Some(reg_dmav1_setup_demura_cfg0_param2);
                } else {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Regdma init dspp op failed for Demura v3\n\0".as_ptr()) as *const u8), ((b"dspp_demura\0".as_ptr()) as *const u8), (450 as i32)) };
                }
            }
        }
    }
}

// source line 455
unsafe extern "C" fn dspp_aiqe(mut c: *mut sde_hw_dspp) {
    let mut ret: i32 = (0 as i32);
    if (!(!(c).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arguments\n\0".as_ptr()) as *const u8), ((b"dspp_aiqe\0".as_ptr()) as *const u8), (460 as i32)) };
        return;
    }
    ((*(c)).ops).setup_mdnie = (Option::<unsafe extern "C" fn(*mut sde_hw_dspp, *mut core::ffi::c_void, *mut core::ffi::c_void)>::None);
    ((*(c)).ops).setup_mdnie_art = (Option::<unsafe extern "C" fn(*mut sde_hw_dspp, *mut core::ffi::c_void, *mut core::ffi::c_void)>::None);
    ((*(c)).ops).setup_copr = (Option::<unsafe extern "C" fn(*mut sde_hw_dspp, *mut core::ffi::c_void, *mut core::ffi::c_void)>::None);
    ((*(c)).ops).read_copr_status = (Option::<unsafe extern "C" fn(*mut sde_hw_dspp, *mut drm_msm_copr_status) -> i32>::None);
    ((*(c)).ops).reset_mdnie_art = (Option::<unsafe extern "C" fn(*mut sde_hw_dspp)>::None);
    ((*(c)).ops).setup_mdnie_psr = (Option::<unsafe extern "C" fn(*mut sde_hw_dspp)>::None);
    ((*(c)).ops).validate_aiqe_ssrc_data = (Option::<unsafe extern "C" fn(*mut sde_hw_dspp, *mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>::None);
    ((*(c)).ops).setup_aiqe_ssrc_config = (Option::<unsafe extern "C" fn(*mut sde_hw_dspp, *mut core::ffi::c_void, *mut core::ffi::c_void)>::None);
    ((*(c)).ops).setup_aiqe_ssrc_data = (Option::<unsafe extern "C" fn(*mut sde_hw_dspp, *mut core::ffi::c_void, *mut core::ffi::c_void)>::None);
    ((*(c)).ops).setup_aiqe_abc = (Option::<unsafe extern "C" fn(*mut sde_hw_dspp, *mut core::ffi::c_void, *mut core::ffi::c_void)>::None);
    if (((!(!((*(c)).sde_kms).is_null()))) || ((!(!((*((*(c)).sde_kms)).catalog).is_null())))) {
        return;
    }
    if (!((*((*((*(c)).sde_kms)).catalog)).ssip_allowed)) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                { {
}
_printk(((b"\x016[drm] ssip_allowed = %d\n\0".as_ptr()) as *const u8), (((*((*((*(c)).sde_kms)).catalog)).ssip_allowed) as i32)) };
            } else {
                { {
}
_printk(((b"\x016[drm:%s:%d] ssip_allowed = %d\n\0".as_ptr()) as *const u8), ((b"dspp_aiqe\0".as_ptr()) as *const u8), (480 as i32), (((*((*((*(c)).sde_kms)).catalog)).ssip_allowed) as i32)) };
            }
        }
        return;
    }
    if ((((*((*((*(c)).cap)).sblk)).aiqe).version) == ((((65536 as i32)) as u32))) {
        ret = reg_dmav1_init_dspp_op_v4((19 as i32), c);
        if (!((ret) != 0)) {
            if ((*((*((*(c)).cap)).sblk)).aiqe).mdnie_supported {
                ((*(c)).ops).setup_mdnie = Some(reg_dmav1_setup_mdnie_v1);
                ((*(c)).ops).setup_mdnie_art = Some(sde_setup_mdnie_art_v1);
                ((*(c)).ops).reset_mdnie_art = Some(sde_reset_mdnie_art);
                ((*(c)).ops).setup_mdnie_psr = Some(sde_setup_mdnie_psr);
            }
            if ((*((*((*(c)).cap)).sblk)).aiqe).ssrc_supported {
                ((*(c)).ops).validate_aiqe_ssrc_data = Some(sde_validate_aiqe_ssrc_data_v1);
                ((*(c)).ops).setup_aiqe_ssrc_config = Some(reg_dmav1_setup_aiqe_ssrc_config_v1);
                ((*(c)).ops).setup_aiqe_ssrc_data = Some(reg_dmav1_setup_aiqe_ssrc_data_v1);
            }
            if ((*((*((*(c)).cap)).sblk)).aiqe).copr_supported {
                ((*(c)).ops).setup_copr = Some(sde_setup_copr_v1);
                ((*(c)).ops).read_copr_status = Some(sde_read_copr_status);
            }
            if ((*((*((*(c)).cap)).sblk)).aiqe).abc_supported {
                ((*(c)).ops).setup_aiqe_abc = Some(sde_setup_aiqe_abc_v1);
            }
        }
    }
}

// source line 512
unsafe extern "C" fn dspp_ai_scaler(mut c: *mut sde_hw_dspp) {
    if (!(!(c).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arguments\n\0".as_ptr()) as *const u8), ((b"dspp_ai_scaler\0".as_ptr()) as *const u8), (515 as i32)) };
        return;
    }
    ((*(c)).ops).setup_ai_scaler = (Option::<unsafe extern "C" fn(*mut sde_hw_dspp, *mut core::ffi::c_void) -> i32>::None);
    ((*(c)).ops).check_ai_scaler = (Option::<unsafe extern "C" fn(*mut sde_hw_dspp, *mut core::ffi::c_void) -> i32>::None);
    if (((!(!((*(c)).sde_kms).is_null()))) || ((!(!((*((*(c)).sde_kms)).catalog).is_null())))) {
        return;
    }
    if (!((*((*((*(c)).sde_kms)).catalog)).ssip_allowed)) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                { {
}
_printk(((b"\x016[drm] ssip_allowed = %d\n\0".as_ptr()) as *const u8), (((*((*((*(c)).sde_kms)).catalog)).ssip_allowed) as i32)) };
            } else {
                { {
}
_printk(((b"\x016[drm:%s:%d] ssip_allowed = %d\n\0".as_ptr()) as *const u8), ((b"dspp_ai_scaler\0".as_ptr()) as *const u8), (526 as i32), (((*((*((*(c)).sde_kms)).catalog)).ssip_allowed) as i32)) };
            }
        }
        return;
    }
    if ((((*((*((*(c)).cap)).sblk)).ai_scaler).version) == ((((65536 as i32)) as u32))) {
        if ((*((*((*(c)).cap)).sblk)).ai_scaler).ai_scaler_supported {
            ((*(c)).ops).check_ai_scaler = Some(sde_check_ai_scaler_v1);
            ((*(c)).ops).setup_ai_scaler = Some(sde_setup_ai_scaler_v1);
        }
    }
}

// source line 540
unsafe extern "C" fn _init_dspp_ops() {
    (*((((&raw mut (dspp_blocks))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp)>)).wrapping_offset(((1 as i32)) as isize)) = Some(dspp_igc);
    (*((((&raw mut (dspp_blocks))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp)>)).wrapping_offset(((2 as i32)) as isize)) = Some(dspp_pcc);
    (*((((&raw mut (dspp_blocks))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp)>)).wrapping_offset(((3 as i32)) as isize)) = Some(dspp_gc);
    (*((((&raw mut (dspp_blocks))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp)>)).wrapping_offset(((4 as i32)) as isize)) = Some(dspp_hsic);
    (*((((&raw mut (dspp_blocks))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp)>)).wrapping_offset(((5 as i32)) as isize)) = Some(dspp_memcolor);
    (*((((&raw mut (dspp_blocks))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp)>)).wrapping_offset(((6 as i32)) as isize)) = Some(dspp_sixzone);
    (*((((&raw mut (dspp_blocks))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp)>)).wrapping_offset(((7 as i32)) as isize)) = Some(dspp_gamut);
    (*((((&raw mut (dspp_blocks))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp)>)).wrapping_offset(((8 as i32)) as isize)) = Some(dspp_dither);
    (*((((&raw mut (dspp_blocks))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp)>)).wrapping_offset(((9 as i32)) as isize)) = Some(dspp_hist);
    (*((((&raw mut (dspp_blocks))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp)>)).wrapping_offset(((10 as i32)) as isize)) = Some(dspp_vlut);
    (*((((&raw mut (dspp_blocks))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp)>)).wrapping_offset(((11 as i32)) as isize)) = Some(dspp_ad);
    (*((((&raw mut (dspp_blocks))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp)>)).wrapping_offset(((12 as i32)) as isize)) = Some(dspp_ltm);
    (*((((&raw mut (dspp_blocks))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp)>)).wrapping_offset(((15 as i32)) as isize)) = Some(dspp_rc);
    (*((((&raw mut (dspp_blocks))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp)>)).wrapping_offset(((13 as i32)) as isize)) = Some(dspp_spr);
    (*((((&raw mut (dspp_blocks))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp)>)).wrapping_offset(((14 as i32)) as isize)) = Some(dspp_demura);
    (*((((&raw mut (dspp_blocks))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp)>)).wrapping_offset(((19 as i32)) as isize)) = Some(dspp_aiqe);
    (*((((&raw mut (dspp_blocks))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp)>)).wrapping_offset(((22 as i32)) as isize)) = Some(dspp_ai_scaler);
}

// source line 561
unsafe extern "C" fn _setup_dspp_ops(mut c: *mut sde_hw_dspp, mut features: u64) {
    let mut i: i32 = (0 as i32);
    if (!(!((*((*(c)).cap)).sblk).is_null())) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((23 as i32)))) { break '__kf_loop_1; }
            if (!((((generic_test_bit(((i) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32)) != 0)) {
                continue '__kf_loop_1;
            }
            if ((*((((&raw mut (dspp_blocks))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp)>)).wrapping_offset((i) as isize))).is_some() {
                (((*((((&raw mut (dspp_blocks))) as *mut Option<unsafe extern "C" fn(*mut sde_hw_dspp)>)).wrapping_offset((i) as isize))).unwrap_unchecked())(c);
            }
        }
    }
}

// source line 576
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_dspp_init(mut idx: u32, mut addr: *mut core::ffi::c_void, mut m: *mut sde_mdss_cfg, mut sde_kms: *mut sde_kms) -> *mut sde_hw_blk_reg_map {
    let mut c: *mut sde_hw_dspp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_dspp);
    let mut cfg: *mut sde_dspp_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dspp_cfg);
    let mut buf: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    if (((((!(!(addr).is_null()))) || ((!(!(m).is_null()))))) || ((!(!(sde_kms).is_null())))) {
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_hw_blk_reg_map);
    }
    c = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((576u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((576u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_hw_dspp);
    if (!(!(c).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_hw_blk_reg_map);
    }
    cfg = _dspp_offset(idx, m, addr, (((&raw mut (*(c)).hw)) as *mut sde_hw_blk_reg_map));
    if IS_ERR_OR_NULL(((cfg) as *const core::ffi::c_void)) {
        kfree(((c) as *const core::ffi::c_void));
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_hw_blk_reg_map);
    }
    ((*(c)).hw_top).base_off = addr;
    ((*(c)).hw_top).blk_off = ((*(m)).dspp_top).base;
    ((*(c)).hw_top).length = ((*(m)).dspp_top).len;
    ((*(c)).hw_top).hw_rev = (*(m)).hw_rev;
    ((*(c)).hw_top).log_mask = (((4 as i32)) as u32);
    (*(c)).dpu_idx = (((*((*((*(sde_kms)).dev)).primary)).index) as u32);
    (*(c)).sde_kms = sde_kms;
    (*(c)).idx = idx;
    (*(c)).cap = ((cfg) as *const sde_dspp_cfg);
    _init_dspp_ops();
    _setup_dspp_ops(c, (*((*(c)).cap)).features);
    sde_dbg_reg_register_dump_range(((b"sde\0".as_ptr()) as *const u8), (((((&raw mut (*(cfg)).name)) as *mut u8)) as *const u8), ((((*(c)).hw).blk_off).wrapping_add((((2048 as i32)) as u32))), ((((*(c)).hw).blk_off).wrapping_add(((*(c)).hw).length)), ((*(c)).hw).xin_id);
    if ((((((*((*(cfg)).sblk)).ltm).id) == ((((12 as i32)) as u32)))) && ((((*((*(cfg)).sblk)).ltm).base) != 0)) {
        sde_dbg_reg_register_dump_range(((b"sde\0".as_ptr()) as *const u8), ((b"LTM\0".as_ptr()) as *const u8), ((((*(c)).hw).blk_off).wrapping_add(((*((*(cfg)).sblk)).ltm).base)), ((((((*(c)).hw).blk_off).wrapping_add(((*((*(cfg)).sblk)).ltm).base))).wrapping_add((((196 as i32)) as u32))), ((*(c)).hw).xin_id);
    }
    if ((((((*((*(cfg)).sblk)).rc).id) == ((((15 as i32)) as u32)))) && ((((*((*(cfg)).sblk)).rc).base) != 0)) {
        snprintf((((&raw mut (buf))) as *mut u8), (256 as u64), ((b"%s_%d\0".as_ptr()) as *const u8), ((b"rc\0".as_ptr()) as *mut u8), (((*(c)).idx).wrapping_sub((((1 as i32)) as u32))));
        sde_dbg_reg_register_dump_range(((b"sde\0".as_ptr()) as *const u8), (((((&raw mut (buf))) as *mut u8)) as *const u8), ((((*(c)).hw).blk_off).wrapping_add(((*((*(cfg)).sblk)).rc).base)), ((((((*(c)).hw).blk_off).wrapping_add(((*((*(cfg)).sblk)).rc).base))).wrapping_add(((*((*(cfg)).sblk)).rc).len)), ((*(c)).hw).xin_id);
    }
    if ((((((*((*(cfg)).sblk)).spr).id) == ((((13 as i32)) as u32)))) && ((((*((*(cfg)).sblk)).spr).base) != 0)) {
        snprintf((((&raw mut (buf))) as *mut u8), (256 as u64), ((b"%s_%d\0".as_ptr()) as *const u8), ((b"spr\0".as_ptr()) as *mut u8), (((*(c)).idx).wrapping_sub((((1 as i32)) as u32))));
        sde_dbg_reg_register_dump_range(((b"sde\0".as_ptr()) as *const u8), (((((&raw mut (buf))) as *mut u8)) as *const u8), ((((*(c)).hw).blk_off).wrapping_add(((*((*(cfg)).sblk)).spr).base)), ((((((*(c)).hw).blk_off).wrapping_add(((*((*(cfg)).sblk)).spr).base))).wrapping_add(((*((*(cfg)).sblk)).spr).len)), ((*(c)).hw).xin_id);
    }
    if ((((((*((*(cfg)).sblk)).demura).id) == ((((14 as i32)) as u32)))) && ((((*((*(cfg)).sblk)).demura).base) != 0)) {
        snprintf((((&raw mut (buf))) as *mut u8), (256 as u64), ((b"%s_%d\0".as_ptr()) as *const u8), ((b"demura\0".as_ptr()) as *mut u8), (((*(c)).idx).wrapping_sub((((1 as i32)) as u32))));
        sde_dbg_reg_register_dump_range(((b"sde\0".as_ptr()) as *const u8), (((((&raw mut (buf))) as *mut u8)) as *const u8), ((((*(c)).hw).blk_off).wrapping_add(((*((*(cfg)).sblk)).demura).base)), ((((((*(c)).hw).blk_off).wrapping_add(((*((*(cfg)).sblk)).demura).base))).wrapping_add(((*((*(cfg)).sblk)).demura).len)), ((*(c)).hw).xin_id);
    }
    if ((!((*((*(c)).sde_kms)).catalog).is_null()) && (((((*((*((*(c)).sde_kms)).catalog)).ssip_allowed) as i32)) != 0)) {
        if ((((((((*((*(cfg)).sblk)).aiqe).id) == ((((19 as i32)) as u32)))) && ((((*((*(cfg)).sblk)).aiqe).base) != 0))) && (((((*((*(cfg)).sblk)).aiqe).base) != ((4294967295 as u32))))) {
            snprintf((((&raw mut (buf))) as *mut u8), (256 as u64), ((b"%s_%d\0".as_ptr()) as *const u8), ((b"aiqe\0".as_ptr()) as *mut u8), (((*(c)).idx).wrapping_sub((((1 as i32)) as u32))));
            sde_dbg_reg_register_dump_range(((b"sde\0".as_ptr()) as *const u8), (((((&raw mut (buf))) as *mut u8)) as *const u8), ((((*(c)).hw).blk_off).wrapping_add(((*((*(cfg)).sblk)).aiqe).base)), ((((((*(c)).hw).blk_off).wrapping_add(((*((*(cfg)).sblk)).aiqe).base))).wrapping_add(((*((*(cfg)).sblk)).aiqe).len)), ((*(c)).hw).xin_id);
        }
        if ((((((((*((*(cfg)).sblk)).aiqe_wrapper).id) == ((((21 as i32)) as u32)))) && ((((*((*(cfg)).sblk)).aiqe_wrapper).base) != 0))) && (((((*((*(cfg)).sblk)).aiqe_wrapper).base) != ((4294967295 as u32))))) {
            snprintf((((&raw mut (buf))) as *mut u8), (256 as u64), ((b"%s_%d\0".as_ptr()) as *const u8), ((b"aiqe_wrapper\0".as_ptr()) as *mut u8), (((*(c)).idx).wrapping_sub((((1 as i32)) as u32))));
            sde_dbg_reg_register_dump_range(((b"sde\0".as_ptr()) as *const u8), (((((&raw mut (buf))) as *mut u8)) as *const u8), ((((*(c)).hw).blk_off).wrapping_add(((*((*(cfg)).sblk)).aiqe_wrapper).base)), ((((((*(c)).hw).blk_off).wrapping_add(((*((*(cfg)).sblk)).aiqe_wrapper).base))).wrapping_add(((*((*(cfg)).sblk)).aiqe_wrapper).len)), ((*(c)).hw).xin_id);
        }
        if ((((((((*((*(cfg)).sblk)).ai_scaler).id) == ((((22 as i32)) as u32)))) && ((((*((*(cfg)).sblk)).ai_scaler).base) != 0))) && (((((*((*(cfg)).sblk)).ai_scaler).base) != ((4294967295 as u32))))) {
            snprintf((((&raw mut (buf))) as *mut u8), (256 as u64), ((b"%s_%d\0".as_ptr()) as *const u8), ((b"ai_scaler\0".as_ptr()) as *mut u8), (((*(c)).idx).wrapping_sub((((1 as i32)) as u32))));
            sde_dbg_reg_register_dump_range(((b"sde\0".as_ptr()) as *const u8), (((((&raw mut (buf))) as *mut u8)) as *const u8), ((((*(c)).hw).blk_off).wrapping_add(((*((*(cfg)).sblk)).ai_scaler).base)), ((((((*(c)).hw).blk_off).wrapping_add(((*((*(cfg)).sblk)).ai_scaler).base))).wrapping_add(((*((*(cfg)).sblk)).ai_scaler).len)), ((*(c)).hw).xin_id);
        }
    }
    return (((&raw mut (*(c)).hw)) as *mut sde_hw_blk_reg_map);
}

// source line 685
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_dspp_destroy(mut hw: *mut sde_hw_blk_reg_map) {
    let mut dspp: *mut sde_hw_dspp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_dspp);
    if !(hw).is_null() {
        dspp = to_sde_hw_dspp(hw);
        reg_dmav1_deinit_dspp_ops(dspp);
        reg_dmav1_deinit_ltm_ops(dspp);
        kfree(((dspp) as *const core::ffi::c_void));
    }
}

