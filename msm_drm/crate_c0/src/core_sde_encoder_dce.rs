// ===========================================================================
// LAYER 1: Module Core Logic — sde_encoder_dce
// Source: qcom/opensource/display-drivers/msm/sde/sde_encoder_dce.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 38
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_is_dsc_merge(mut drm_enc: *mut drm_encoder) -> bool {
    let mut topology: u32 = 0 as u32;
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut drm_conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut phys_enc: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    if (!(!(drm_enc).is_null())) {
        return ((0 as i32)) != 0;
    }
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if (!(!((*(sde_enc)).cur_master).is_null())) {
        return ((0 as i32)) != 0;
    }
    drm_conn = (*((*(sde_enc)).cur_master)).connector;
    if (!(!(drm_conn).is_null())) {
        return ((0 as i32)) != 0;
    }
    phys_enc = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((0 as i32)) as isize));
    if ((((!(phys_enc).is_null()) && (!((*(phys_enc)).hw_intf).is_null()))) && ((((((*((*(phys_enc)).hw_intf)).cfg).split_link_en) as i32)) != 0)) {
        return ((0 as i32)) != 0;
    }
    topology = ((sde_connector_get_topology_name(drm_conn)) as u32);
    if ((topology) == ((((9 as i32)) as u32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 67
unsafe extern "C" fn _dce_dsc_update_pic_dim(mut dsc: *mut msm_display_dsc_info, mut pic_width: i32, mut pic_height: i32) -> i32 {
    if (((((!(!(dsc).is_null()))) || ((!((pic_width) != 0))))) || ((!((pic_height) != 0)))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid input: pic_width=%d pic_height=%d\n\0".as_ptr()) as *const u8), ((b"_dce_dsc_update_pic_dim\0".as_ptr()) as *const u8), (72 as i32), pic_width, pic_height) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((({ let __a: i32 = pic_width; let __b: i32 = ((((*(dsc)).config).slice_width) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) != 0) || (({ let __a: i32 = pic_height; let __b: i32 = ((((*(dsc)).config).slice_height) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) != 0)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]pic_dim=%dx%d has to be multiple of slice=%dx%d\n\0".as_ptr()) as *const u8), ((b"_dce_dsc_update_pic_dim\0".as_ptr()) as *const u8), (80 as i32), pic_width, pic_height, ((((*(dsc)).config).slice_width) as i32), ((((*(dsc)).config).slice_height) as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    ((*(dsc)).config).pic_width = ((pic_width) as u16);
    ((*(dsc)).config).pic_height = ((pic_height) as u16);
    return (0 as i32);
}

// source line 90
unsafe extern "C" fn _dce_vdc_update_pic_dim(mut vdc: *mut msm_display_vdc_info, mut frame_width: i32, mut frame_height: i32) -> i32 {
    if (((((!(!(vdc).is_null()))) || ((!((frame_width) != 0))))) || ((!((frame_height) != 0)))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid input: frame_width=%d frame_height=%d\n\0".as_ptr()) as *const u8), ((b"_dce_vdc_update_pic_dim\0".as_ptr()) as *const u8), (95 as i32), frame_width, frame_height) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((({ let __a: i32 = frame_width; let __b: i32 = (*(vdc)).slice_width; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) != 0) || (({ let __a: i32 = frame_height; let __b: i32 = (*(vdc)).slice_height; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) != 0)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]pic_dim=%dx%d has to be multiple of slice=%dx%d\n\0".as_ptr()) as *const u8), ((b"_dce_vdc_update_pic_dim\0".as_ptr()) as *const u8), (103 as i32), frame_width, frame_height, (*(vdc)).slice_width, (*(vdc)).slice_height) };
        return ((22 as i32)).wrapping_neg();
    }
    (*(vdc)).frame_width = frame_width;
    (*(vdc)).frame_height = frame_height;
    return (0 as i32);
}

// source line 113
unsafe extern "C" fn _dce_dsc_initial_line_calc(mut dsc: *mut msm_display_dsc_info, mut enc_ip_width: i32, mut dsc_cmn_mode: i32) -> i32 {
    let mut max_ssm_delay: i32 = 0 as i32;
    let mut max_se_size: i32 = 0 as i32;
    let mut max_muxword_size: i32 = 0 as i32;
    let mut compress_bpp_group: i32 = 0 as i32;
    let mut obuf_latency: i32 = 0 as i32;
    let mut input_ssm_out_latency: i32 = 0 as i32;
    let mut base_hs_latency: i32 = 0 as i32;
    let mut chunk_bits: i32 = 0 as i32;
    let mut ob_data_width: i32 = 0 as i32;
    let mut output_rate_extra_budget_bits: i32 = 0 as i32;
    let mut multi_hs_extra_budget_bits: i32 = 0 as i32;
    let mut multi_hs_extra_latency: i32 = 0 as i32;
    let mut mux_word_size: i32 = 0 as i32;
    let mut ob_data_width_4comps: i32 = 0 as i32;
    let mut ob_data_width_3comps: i32 = 0 as i32;
    let mut output_rate_ratio_complement: i32 = 0 as i32;
    let mut container_slice_width: i32 = 0 as i32;
    let mut rtl_num_components: i32 = 0 as i32;
    let mut multi_hs_c: i32 = 0 as i32;
    let mut multi_hs_d: i32 = 0 as i32;
    let mut bpc: i32 = ((((*(dsc)).config).bits_per_component) as i32);
    let mut bpp: i32 = ((((((*(dsc)).config).bits_per_pixel) as i32)) >> (((4 as i32)) as u32));
    let mut native_422: bool = ((*(dsc)).config).native_422;
    let mut native_420: bool = ((*(dsc)).config).native_420;
    let mut multiplex_mode_enable: i32 = (0 as i32);
    let mut split_panel_enable: i32 = (0 as i32);
    let mut rtl_max_bpc: i32 = (10 as i32);
    let mut rtl_output_data_width: i32 = (64 as i32);
    let mut pipeline_latency: i32 = (28 as i32);
    if (((((dsc_cmn_mode) as u64)) & ((2 as u64)))) != 0 {
        multiplex_mode_enable = (1 as i32);
    }
    if (((((dsc_cmn_mode) as u64)) & ((1 as u64)))) != 0 {
        split_panel_enable = (1 as i32);
    }
    container_slice_width = (if (((native_422) as i32)) != 0 { { let __a: i32 = ((((*(dsc)).config).slice_width) as i32); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b } } else { ((((*(dsc)).config).slice_width) as i32) });
    max_muxword_size = (if ((rtl_max_bpc) >= ((12 as i32))) { (64 as i32) } else { (48 as i32) });
    max_se_size = (((4 as i32)).wrapping_mul(((rtl_max_bpc).wrapping_add((1 as i32)))));
    max_ssm_delay = ((((max_se_size).wrapping_add(max_muxword_size))).wrapping_sub((1 as i32)));
    mux_word_size = (if ((bpc) >= ((12 as i32))) { (64 as i32) } else { (48 as i32) });
    compress_bpp_group = (if (((native_422) as i32)) != 0 { (((2 as i32)).wrapping_mul(bpp)) } else { bpp });
    input_ssm_out_latency = ((pipeline_latency).wrapping_add((((((3 as i32)).wrapping_mul(((max_ssm_delay).wrapping_add((2 as i32)))))).wrapping_mul((*(dsc)).num_active_ss_per_enc))));
    rtl_num_components = (if (((((native_420) as i32)) != 0) || ((((native_422) as i32)) != 0)) { (4 as i32) } else { (3 as i32) });
    ob_data_width_4comps = (if ((rtl_output_data_width) >= ((((2 as i32)).wrapping_mul(max_muxword_size)))) { rtl_output_data_width } else { (((2 as i32)).wrapping_mul(rtl_output_data_width)) });
    ob_data_width_3comps = (if ((rtl_output_data_width) >= (max_muxword_size)) { rtl_output_data_width } else { (((2 as i32)).wrapping_mul(rtl_output_data_width)) });
    ob_data_width = (if ((rtl_num_components) == ((4 as i32))) { ob_data_width_4comps } else { ob_data_width_3comps });
    obuf_latency = (({ let __a: i32 = (((((((((9 as i32)).wrapping_mul(ob_data_width))).wrapping_add(mux_word_size))).wrapping_add(compress_bpp_group))).wrapping_sub((1 as i32))); let __b: i32 = compress_bpp_group; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((1 as i32)));
    base_hs_latency = ((((((((*(dsc)).config).initial_xmit_delay) as i32)).wrapping_add(input_ssm_out_latency))).wrapping_add(obuf_latency));
    chunk_bits = (((8 as i32)).wrapping_mul(((((*(dsc)).config).slice_chunk_size) as i32)));
    output_rate_ratio_complement = ((ob_data_width).wrapping_sub(compress_bpp_group));
    output_rate_extra_budget_bits = ((((output_rate_ratio_complement).wrapping_mul(chunk_bits))) >> (((if ((ob_data_width) == ((128 as i32))) { (7 as i32) } else { (6 as i32) })) as u32));
    multi_hs_c = ((split_panel_enable).wrapping_mul(multiplex_mode_enable));
    multi_hs_d = (((((((*(dsc)).num_active_ss_per_enc) > ((1 as i32)))) as i32)).wrapping_mul(((((ob_data_width) > (compress_bpp_group))) as i32)));
    multi_hs_extra_budget_bits = (if (multi_hs_c) != 0 { chunk_bits } else { (if (multi_hs_d) != 0 { chunk_bits } else { output_rate_extra_budget_bits }) });
    multi_hs_extra_latency = { let __a: i32 = ((((multi_hs_extra_budget_bits).wrapping_add(compress_bpp_group))).wrapping_sub((1 as i32))); let __b: i32 = compress_bpp_group; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    (*(dsc)).initial_lines = { let __a: i32 = ((((((base_hs_latency).wrapping_add(multi_hs_extra_latency))).wrapping_add(container_slice_width))).wrapping_sub((1 as i32))); let __b: i32 = container_slice_width; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    return (0 as i32);
}

// source line 181
unsafe extern "C" fn _dce_dsc_ich_reset_override_needed(mut pu_en: bool, mut dsc: *mut msm_display_dsc_info) -> bool {
    return (((((((((pu_en) as i32)) != 0) && (!(dsc).is_null()))) && (((((((*(dsc)).config).slice_count) as i32)) > ((1 as i32)))))) && (((((((*(dsc)).config).slice_width) as i32)) == (((((*(dsc)).config).pic_width) as i32)))));
}

// source line 203
unsafe extern "C" fn _dce_dsc_pipe_cfg(mut hw_dsc: *mut sde_hw_dsc, mut hw_pp: *mut sde_hw_pingpong, mut dsc: *mut msm_display_dsc_info, mut common_mode: u32, mut ich_reset: bool, mut hw_dsc_pp: *mut sde_hw_pingpong, mut mode_3d: u32, mut disable_merge_3d: bool, mut enable: bool, mut half_panel_partial_update: bool) {
    if (!(enable)) {
        if ((((!(hw_dsc_pp).is_null()) && ((((*(hw_dsc_pp)).ops).disable_dsc).is_some()))) && ((!(half_panel_partial_update)))) {
            ((((*(hw_dsc_pp)).ops).disable_dsc).unwrap_unchecked())(hw_dsc_pp);
        }
        if ((!(hw_dsc).is_null()) && ((((*(hw_dsc)).ops).dsc_disable).is_some())) {
            ((((*(hw_dsc)).ops).dsc_disable).unwrap_unchecked())(hw_dsc);
        }
        if ((!(hw_dsc).is_null()) && ((((*(hw_dsc)).ops).bind_pingpong_blk).is_some())) {
            ((((*(hw_dsc)).ops).bind_pingpong_blk).unwrap_unchecked())(hw_dsc, ((0 as i32)) != 0, (((14 as i32)) as u32));
        }
        if (((((mode_3d) != 0) && (!(hw_pp).is_null()))) && ((((*(hw_pp)).ops).reset_3d_mode).is_some())) {
            ((((*(hw_pp)).ops).reset_3d_mode).unwrap_unchecked())(hw_pp);
        }
        return;
    }
    if (((((!(!(dsc).is_null()))) || ((!(!(hw_dsc).is_null()))))) || ((!(!(hw_pp).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params %d %d %d\n\0".as_ptr()) as *const u8), ((b"_dce_dsc_pipe_cfg\0".as_ptr()) as *const u8), (235 as i32), (((!(!(dsc).is_null()))) as i32), (((!(!(hw_dsc).is_null()))) as i32), (((!(!(hw_pp).is_null()))) as i32)) };
        return;
    }
    if (((*(hw_dsc)).ops).dsc_config).is_some() {
        ((((*(hw_dsc)).ops).dsc_config).unwrap_unchecked())(hw_dsc, dsc, common_mode, ich_reset);
    }
    if (((*(hw_dsc)).ops).dsc_config_thresh).is_some() {
        ((((*(hw_dsc)).ops).dsc_config_thresh).unwrap_unchecked())(hw_dsc, dsc);
    }
    if ((!(hw_dsc_pp).is_null()) && ((((*(hw_dsc_pp)).ops).setup_dsc).is_some())) {
        ((((*(hw_dsc_pp)).ops).setup_dsc).unwrap_unchecked())(hw_dsc_pp);
    }
    if (((((mode_3d) != 0) && ((((disable_merge_3d) as i32)) != 0))) && ((((*(hw_pp)).ops).reset_3d_mode).is_some())) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"disabling 3d mux \n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        ((((*(hw_pp)).ops).reset_3d_mode).unwrap_unchecked())(hw_pp);
    } else {
        if (((((mode_3d) != 0) && ((((disable_merge_3d) as i32)) != 0))) && ((((*(hw_pp)).ops).setup_3d_mode).is_some())) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enabling 3d mux \n\0".as_ptr()) as *const u8));
                } else {
                    (0 as i32);
                }
            }
            ((((*(hw_pp)).ops).setup_3d_mode).unwrap_unchecked())(hw_pp, mode_3d);
        }
    }
    if ((!(hw_dsc).is_null()) && ((((*(hw_dsc)).ops).bind_pingpong_blk).is_some())) {
        ((((*(hw_dsc)).ops).bind_pingpong_blk).unwrap_unchecked())(hw_dsc, ((1 as i32)) != 0, (*(hw_pp)).idx);
    }
    if ((!(hw_dsc_pp).is_null()) && ((((*(hw_dsc_pp)).ops).enable_dsc).is_some())) {
        ((((*(hw_dsc_pp)).ops).enable_dsc).unwrap_unchecked())(hw_dsc_pp);
    }
}

// source line 263
unsafe extern "C" fn _dce_vdc_pipe_cfg(mut hw_vdc: *mut sde_hw_vdc, mut hw_pp: *mut sde_hw_pingpong, mut vdc: *mut msm_display_vdc_info, mut mode_3d: u32, mut disable_merge_3d: bool, mut enable: bool, mut is_video_mode: bool) {
    if (((((!(!(vdc).is_null()))) || ((!(!(hw_vdc).is_null()))))) || ((!(!(hw_pp).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params %d %d %d\n\0".as_ptr()) as *const u8), ((b"_dce_vdc_pipe_cfg\0".as_ptr()) as *const u8), (273 as i32), (((!(!(vdc).is_null()))) as i32), (((!(!(hw_vdc).is_null()))) as i32), (((!(!(hw_pp).is_null()))) as i32)) };
        return;
    }
    if (!(enable)) {
        if (((*(hw_vdc)).ops).vdc_disable).is_some() {
            ((((*(hw_vdc)).ops).vdc_disable).unwrap_unchecked())(hw_vdc);
        }
        if (((*(hw_vdc)).ops).bind_pingpong_blk).is_some() {
            ((((*(hw_vdc)).ops).bind_pingpong_blk).unwrap_unchecked())(hw_vdc, ((0 as i32)) != 0, (((14 as i32)) as u32));
        }
        if (((mode_3d) != 0) && ((((*(hw_pp)).ops).reset_3d_mode).is_some())) {
            ((((*(hw_pp)).ops).reset_3d_mode).unwrap_unchecked())(hw_pp);
        }
        return;
    }
    if (((*(hw_vdc)).ops).vdc_config).is_some() {
        ((((*(hw_vdc)).ops).vdc_config).unwrap_unchecked())(hw_vdc, vdc, is_video_mode);
    }
    if (((((mode_3d) != 0) && ((((disable_merge_3d) as i32)) != 0))) && ((((*(hw_pp)).ops).reset_3d_mode).is_some())) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"disabling 3d mux\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        ((((*(hw_pp)).ops).reset_3d_mode).unwrap_unchecked())(hw_pp);
    }
    if (((((mode_3d) != 0) && ((!(disable_merge_3d))))) && ((((*(hw_pp)).ops).setup_3d_mode).is_some())) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enabling 3d mux\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        ((((*(hw_pp)).ops).setup_3d_mode).unwrap_unchecked())(hw_pp, mode_3d);
    }
    if (((*(hw_vdc)).ops).bind_pingpong_blk).is_some() {
        ((((*(hw_vdc)).ops).bind_pingpong_blk).unwrap_unchecked())(hw_vdc, ((1 as i32)) != 0, (*(hw_pp)).idx);
    }
}

// source line 307
#[inline(always)]
unsafe extern "C" fn _dce_check_half_panel_update(mut num_lm: i32, mut sde_enc: *mut sde_encoder_virt) -> bool {
    return ((((((*(sde_enc)).cur_conn_roi).w) as i32)) <= ({ let __a: i32 = ((((*((*(sde_enc)).cur_master)).cached_mode).hdisplay) as i32); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }));
}

// source line 318
unsafe extern "C" fn _dce_dsc_setup_single(mut sde_enc: *mut sde_encoder_virt, mut dsc: *mut msm_display_dsc_info, mut affected_displays: u64, mut index: i32, mut roi: *const sde_rect, mut dsc_common_mode: i32, mut merge_3d: bool, mut disable_merge_3d: bool, mut mode_3d: bool, mut dsc_4hsmerge: bool, mut half_panel_partial_update: bool, mut ich_res: i32) -> i32 {
    let mut hw_ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    let mut hw_dsc: *mut sde_hw_dsc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_dsc);
    let mut hw_pp: *mut sde_hw_pingpong = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_pingpong);
    let mut hw_dsc_pp: *mut sde_hw_pingpong = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_pingpong);
    let mut cfg: sde_hw_intf_cfg_v1 = core::mem::zeroed::<sde_hw_intf_cfg_v1>();
    let mut active: bool = (!((!(((((((((1 as i32)) << ((index) as u32))) as u64)) & (affected_displays))) != 0))));
    hw_ctl = (*((*(sde_enc)).cur_master)).hw_ctl;
    if (((((merge_3d) as i32)) != 0) || ((((half_panel_partial_update) as i32)) != 0)) {
        hw_pp = (if (((active) as i32)) != 0 { (*((((&raw mut (*(sde_enc)).hw_pp)) as *mut *mut sde_hw_pingpong)).wrapping_offset(((({ let __a: i32 = index; let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((2 as i32)))) as isize)) } else { (*((((&raw mut (*(sde_enc)).hw_pp)) as *mut *mut sde_hw_pingpong)).wrapping_offset(((((({ let __a: i32 = index; let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((2 as i32)))).wrapping_add((1 as i32)))) as isize)) });
    } else {
        hw_pp = (*((((&raw mut (*(sde_enc)).hw_pp)) as *mut *mut sde_hw_pingpong)).wrapping_offset((index) as isize));
    }
    hw_dsc = (*((((&raw mut (*(sde_enc)).hw_dsc)) as *mut *mut sde_hw_dsc)).wrapping_offset((index) as isize));
    hw_dsc_pp = (*((((&raw mut (*(sde_enc)).hw_dsc_pp)) as *mut *mut sde_hw_pingpong)).wrapping_offset((index) as isize));
    if (((!(!(hw_pp).is_null()))) || ((!(!(hw_dsc).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d DSC: invalid params %d %d\n\0".as_ptr()) as *const u8), ((b"_dce_dsc_setup_single\0".as_ptr()) as *const u8), (351 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((!((!(!(hw_pp).is_null()))))) as i32), (((!((!(!(hw_dsc).is_null()))))) as i32)) };
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_dce_dsc_setup_single\0".as_ptr()) as *const u8), (353 as i32), ((-1i128) as i32), (if !((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder)).is_null() { ((*((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder))).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((!(!(hw_pp).is_null()))) as i32), (((!(!(hw_dsc).is_null()))) as i32), (60333 as i32), (3235823343 as u32));
        return ((22 as i32)).wrapping_neg();
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_dce_dsc_setup_single\0".as_ptr()) as *const u8), (359 as i32), ((-1i128) as i32), (if !((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder)).is_null() { ((*((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder))).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(roi)).w) as i32), (((*(roi)).h) as i32), dsc_common_mode, index, ((active) as i32), ((merge_3d) as i32), ((disable_merge_3d) as i32), ((dsc_4hsmerge) as i32), (3235823343 as u32));
    _dce_dsc_pipe_cfg(hw_dsc, hw_pp, dsc, ((dsc_common_mode) as u32), (ich_res) != 0, hw_dsc_pp, ((mode_3d) as u32), disable_merge_3d, active, half_panel_partial_update);
    memset((((((&raw mut (cfg))) as *mut sde_hw_intf_cfg_v1)) as *mut core::ffi::c_void), (0 as i32), (104u64));
    (*((((&raw mut (cfg).dsc)) as *mut u32)).wrapping_offset(({ let __lp = ((&raw mut (cfg).dsc_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(hw_dsc)).idx;
    if (((*(hw_ctl)).ops).update_intf_cfg).is_some() {
        ((((*(hw_ctl)).ops).update_intf_cfg).unwrap_unchecked())(hw_ctl, (((&raw mut (cfg))) as *mut sde_hw_intf_cfg_v1), active);
    }
    if (((*(hw_ctl)).ops).update_bitmask).is_some() {
        ((((*(hw_ctl)).ops).update_bitmask).unwrap_unchecked())(hw_ctl, (((1 as i32)) as u32), (*(hw_dsc)).idx, ((1 as i32)) != 0);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d update_intf_cfg hw_ctl[%d], dsc:%d, %s %d\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(hw_ctl)).idx, (*((((&raw mut (cfg).dsc)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (if (((active) as i32)) != 0 { ((b"enabled\0".as_ptr()) as *mut u8) } else { ((b"disabled\0".as_ptr()) as *mut u8) }), ((half_panel_partial_update) as i32));
        } else {
            (0 as i32);
        }
    }
    if mode_3d {
        memset((((((&raw mut (cfg))) as *mut sde_hw_intf_cfg_v1)) as *mut core::ffi::c_void), (0 as i32), (104u64));
        (*((((&raw mut (cfg).merge_3d)) as *mut u32)).wrapping_offset(({ let __lp = ((&raw mut (cfg).merge_3d_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((*(hw_pp)).merge_3d)).idx;
        if (((*(hw_ctl)).ops).update_intf_cfg).is_some() {
            ((((*(hw_ctl)).ops).update_intf_cfg).unwrap_unchecked())(hw_ctl, (((&raw mut (cfg))) as *mut sde_hw_intf_cfg_v1), (!(disable_merge_3d)));
        }
        if (((*(hw_ctl)).ops).update_bitmask).is_some() {
            ((((*(hw_ctl)).ops).update_bitmask).unwrap_unchecked())(hw_ctl, (((3 as i32)) as u32), (*((*(hw_pp)).merge_3d)).idx, ((1 as i32)) != 0);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"mode_3d %s, on CTL_%d PP-%d merge3d:%d\n\0".as_ptr()) as *const u8), (if (!(disable_merge_3d)) { ((b"enabled\0".as_ptr()) as *mut u8) } else { ((b"disabled\0".as_ptr()) as *mut u8) }), (((*(hw_ctl)).idx).wrapping_sub((1 as i32))), (((*(hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))), (((*((*(hw_pp)).merge_3d)).idx).wrapping_sub((((1 as i32)) as u32))));
            } else {
                (0 as i32);
            }
        }
    }
    return (0 as i32);
}

// source line 403
unsafe extern "C" fn _dce_dsc_setup_helper(mut sde_enc: *mut sde_encoder_virt, mut affected_displays: u64, mut topology: u32) -> i32 {
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut enc_master: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    let mut dsc: *mut msm_display_dsc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_dsc_info);
    let mut def: *const sde_rm_topology_def = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_rm_topology_def);
    let mut roi: *const sde_rect = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_rect);
    let mut mode_3d: u32 = 0 as u32;
    let mut dsc_merge: bool = false;
    let mut merge_3d: bool = false;
    let mut dsc_4hsmerge: bool = false;
    let mut disable_merge_3d: bool = ((0 as i32)) != 0;
    let mut this_frame_slices: i32 = 0 as i32;
    let mut intf_ip_w: i32 = 0 as i32;
    let mut enc_ip_w: i32 = 0 as i32;
    let mut num_intf: i32 = 0 as i32;
    let mut num_dsc: i32 = 0 as i32;
    let mut num_lm: i32 = 0 as i32;
    let mut ich_res: i32 = 0 as i32;
    let mut dsc_pic_width: i32 = 0 as i32;
    let mut dsc_common_mode: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut widebus_en: bool = false;
    sde_kms = sde_encoder_get_kms((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder));
    def = sde_rm_topology_get_topology_def((((&raw mut (*(sde_kms)).rm)) as *mut sde_rm), topology);
    if IS_ERR_OR_NULL(((def) as *const core::ffi::c_void)) {
        return ((22 as i32)).wrapping_neg();
    }
    enc_master = (*(sde_enc)).cur_master;
    roi = (((((&raw mut (*(sde_enc)).cur_conn_roi)) as *mut sde_rect)) as *const sde_rect);
    dsc = (((&raw mut (((*(sde_enc)).mode_info).comp_info).dsc_info)) as *mut msm_display_dsc_info);
    num_lm = (*(def)).num_lm;
    num_dsc = (*(def)).num_comp_enc;
    num_intf = (*(def)).num_intf;
    mode_3d = (((if ((num_lm) > (num_dsc)) { (2 as i32) } else { (0 as i32) })) as u32);
    merge_3d = ((if ((((mode_3d) != ((0 as u32)))) && ((!(((*((*(enc_master)).hw_intf)).cfg).split_link_en)))) { (1 as i32) } else { (0 as i32) })) != 0;
    (*(dsc)).half_panel_pu = _dce_check_half_panel_update(num_lm, sde_enc);
    dsc_merge = ((if ((((((((num_dsc) > (num_intf))) && ((!((*(dsc)).half_panel_pu))))) && ((!(((*((*(enc_master)).hw_intf)).cfg).split_link_en))))) && ((!(merge_3d)))) { (1 as i32) } else { (0 as i32) })) != 0;
    disable_merge_3d = ((if (((((merge_3d) as i32)) != 0) && (((((*(dsc)).half_panel_pu) as i32)) != 0)) { (1 as i32) } else { (0 as i32) })) != 0;
    dsc_4hsmerge = ((if (((((((dsc_merge) as i32)) != 0) && (((num_dsc) == ((4 as i32)))))) && (((num_intf) == ((1 as i32))))) { (1 as i32) } else { (0 as i32) })) != 0;
    if ((num_dsc) > ((2 as i32))) {
        dsc_pic_width = { let __a: i32 = (((*(roi)).w) as i32); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
        (*(dsc)).dsc_4hsmerge_en = dsc_4hsmerge;
    } else {
        dsc_pic_width = (((*(roi)).w) as i32);
    }
    _dce_dsc_update_pic_dim(dsc, dsc_pic_width, (((*(roi)).h) as i32));
    this_frame_slices = { let __a: i32 = (((*(roi)).w) as i32); let __b: i32 = ((((*(dsc)).config).slice_width) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    intf_ip_w = ((this_frame_slices).wrapping_mul(((((*(dsc)).config).slice_width) as i32)));
    enc_ip_w = intf_ip_w;
    if (!((*(dsc)).half_panel_pu)) {
        { let __old = intf_ip_w; let __nv = { let __b: i32 = num_intf; if __b == 0 || (__old == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __old / __b }; intf_ip_w = __nv; __nv };
    }
    if (((!((*(dsc)).half_panel_pu))) && (((num_dsc) > ((1 as i32))))) {
        { let __old = dsc_common_mode; let __nv = (__old | ((((1 as u64)) as i32))); dsc_common_mode = __nv; __nv };
    }
    if dsc_merge {
        { let __old = dsc_common_mode; let __nv = (__old | ((((2 as u64)) as i32))); dsc_common_mode = __nv; __nv };
        enc_ip_w = { let __a: i32 = intf_ip_w; let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    }
    if (((*(enc_master)).intf_mode) == ((((2 as i32)) as u32))) {
        { let __old = dsc_common_mode; let __nv = (__old | ((((4 as u64)) as i32))); dsc_common_mode = __nv; __nv };
    }
    (*(dsc)).num_active_ss_per_enc = ((((*(dsc)).config).slice_count) as i32);
    if (*(dsc)).dsc_4hsmerge_en {
        (*(dsc)).num_active_ss_per_enc = ((((((*(dsc)).config).slice_count) as i32)) >> (((2 as i32)) as u32));
    } else {
        if (((((((dsc_common_mode) as u64)) & ((2 as u64)))) != 0) || (((((*(dsc)).half_panel_pu) as i32)) != 0)) {
            (*(dsc)).num_active_ss_per_enc = ((((((*(dsc)).config).slice_count) as i32)) >> (((1 as i32)) as u32));
        }
    }
    widebus_en = sde_encoder_is_widebus_enabled((*(enc_master)).parent);
    sde_dsc_populate_dsc_private_params(dsc, intf_ip_w, widebus_en);
    _dce_dsc_initial_line_calc(dsc, enc_ip_w, dsc_common_mode);
    ich_res = ((_dce_dsc_ich_reset_override_needed((*(dsc)).half_panel_pu, dsc)) as i32);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d pic_w: %d pic_h: %d mode:%d\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(roi)).w) as i32), (((*(roi)).h) as i32), dsc_common_mode);
        } else {
            (0 as i32);
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_dsc))) { break '__kf_loop_1; }
            if (((((merge_3d) as i32)) != 0) && ((((i) & ((1 as i32)))) != 0)) {
                continue '__kf_loop_1;
            }
            rc = _dce_dsc_setup_single(sde_enc, dsc, affected_displays, i, roi, dsc_common_mode, merge_3d, disable_merge_3d, (mode_3d) != 0, dsc_4hsmerge, (*(dsc)).half_panel_pu, ich_res);
            if (rc) != 0 {
                break '__kf_loop_1;
            }
        }
    }
    return rc;
}

// source line 520
unsafe extern "C" fn _dce_dsc_setup(mut sde_enc: *mut sde_encoder_virt, mut params: *mut sde_encoder_kickoff_params) -> i32 {
    let mut drm_conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut topology: u32 = 0 as u32;
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    if (((((((!(!(sde_enc).is_null()))) || ((!(!(params).is_null()))))) || ((!(!((*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((0 as i32)) as isize))).is_null()))))) || ((!(!((*((*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((0 as i32)) as isize)))).connector).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    drm_conn = (*((*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((0 as i32)) as isize)))).connector;
    topology = ((sde_connector_get_topology_name(drm_conn)) as u32);
    if ((topology) == ((0 as u32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d topology not set yet\n\0".as_ptr()) as *const u8), ((b"_dce_dsc_setup\0".as_ptr()) as *const u8), (535 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d topology:%d\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), topology);
        } else {
            (0 as i32);
        }
    }
    cstate = { {
}
((((((((*((*(sde_enc)).crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    if (((((sde_kms_rect_is_equal((((&raw mut (*(sde_enc)).cur_conn_roi)) as *mut sde_rect), (((&raw mut (*(sde_enc)).prv_conn_roi)) as *mut sde_rect))) as i32)) != 0) && ((!((*(cstate)).in_loopback_transition)))) {
        return (0 as i32);
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_dce_dsc_setup\0".as_ptr()) as *const u8), (553 as i32), ((-1i128) as i32), (if !((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder)).is_null() { ((*((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder))).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), topology, ((((*(sde_enc)).cur_conn_roi).x) as i32), ((((*(sde_enc)).cur_conn_roi).y) as i32), ((((*(sde_enc)).cur_conn_roi).w) as i32), ((((*(sde_enc)).cur_conn_roi).h) as i32), ((((*(sde_enc)).prv_conn_roi).x) as i32), ((((*(sde_enc)).prv_conn_roi).y) as i32), ((((*(sde_enc)).prv_conn_roi).w) as i32), ((((*(sde_enc)).prv_conn_roi).h) as i32), ((((*((*(sde_enc)).cur_master)).cached_mode).hdisplay) as i32), ((((*((*(sde_enc)).cur_master)).cached_mode).vdisplay) as i32), (3235823343 as u32));
    return _dce_dsc_setup_helper(sde_enc, (*(params)).affected_displays, topology);
}

// source line 559
unsafe extern "C" fn _dce_vdc_setup(mut sde_enc: *mut sde_encoder_virt, mut params: *mut sde_encoder_kickoff_params) -> i32 {
    let mut drm_conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut enc_master: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    let mut hw_vdc: [*mut sde_hw_vdc; 4] = core::mem::zeroed::<[*mut sde_hw_vdc; 4]>();
    let mut hw_pp: [*mut sde_hw_pingpong; 4] = core::mem::zeroed::<[*mut sde_hw_pingpong; 4]>();
    let mut vdc: *mut msm_display_vdc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_vdc_info);
    let mut topology: u32 = 0 as u32;
    let mut roi: *const sde_rect = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_rect);
    let mut hw_ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    let mut cfg: sde_hw_intf_cfg_v1 = core::mem::zeroed::<sde_hw_intf_cfg_v1>();
    let mut mode_3d: u32 = 0 as u32;
    let mut half_panel_partial_update: bool = false;
    let mut merge_3d: bool = false;
    let mut disable_merge_3d: bool = ((0 as i32)) != 0;
    let mut this_frame_slices: i32 = 0 as i32;
    let mut intf_ip_w: i32 = 0 as i32;
    let mut enc_ip_w: i32 = 0 as i32;
    let mut def: *const sde_rm_topology_def = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_rm_topology_def);
    let mut num_intf: i32 = 0 as i32;
    let mut num_vdc: i32 = 0 as i32;
    let mut num_lm: i32 = 0 as i32;
    let mut is_video_mode: bool = ((0 as i32)) != 0;
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    if (((((((!(!(sde_enc).is_null()))) || ((!(!(params).is_null()))))) || ((!(!((*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((0 as i32)) as isize))).is_null()))))) || ((!(!((*((*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((0 as i32)) as isize)))).connector).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    drm_conn = (*((*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((0 as i32)) as isize)))).connector;
    topology = ((sde_connector_get_topology_name(drm_conn)) as u32);
    if ((topology) == ((0 as u32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d topology not set yet\n\0".as_ptr()) as *const u8), ((b"_dce_vdc_setup\0".as_ptr()) as *const u8), (591 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d topology:%d\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), topology);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_dce_vdc_setup\0".as_ptr()) as *const u8), (606 as i32), ((-1i128) as i32), (if !((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder)).is_null() { ((*((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder))).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), topology, ((((*(sde_enc)).cur_conn_roi).x) as i32), ((((*(sde_enc)).cur_conn_roi).y) as i32), ((((*(sde_enc)).cur_conn_roi).w) as i32), ((((*(sde_enc)).cur_conn_roi).h) as i32), ((((*(sde_enc)).prv_conn_roi).x) as i32), ((((*(sde_enc)).prv_conn_roi).y) as i32), ((((*(sde_enc)).prv_conn_roi).w) as i32), ((((*(sde_enc)).prv_conn_roi).h) as i32), ((((*((*(sde_enc)).cur_master)).cached_mode).hdisplay) as i32), ((((*((*(sde_enc)).cur_master)).cached_mode).vdisplay) as i32), (3235823343 as u32));
    if sde_kms_rect_is_equal((((&raw mut (*(sde_enc)).cur_conn_roi)) as *mut sde_rect), (((&raw mut (*(sde_enc)).prv_conn_roi)) as *mut sde_rect)) {
        return ret;
    }
    enc_master = (*(sde_enc)).cur_master;
    roi = (((((&raw mut (*(sde_enc)).cur_conn_roi)) as *mut sde_rect)) as *const sde_rect);
    hw_ctl = (*(enc_master)).hw_ctl;
    vdc = ((msm_compression_info::__fld_ptr_vdc_info((((&raw mut ((*(sde_enc)).mode_info).comp_info)) as *mut msm_compression_info))) as *mut msm_display_vdc_info);
    sde_kms = sde_encoder_get_kms((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder));
    def = sde_rm_topology_get_topology_def((((&raw mut (*(sde_kms)).rm)) as *mut sde_rm), topology);
    if IS_ERR_OR_NULL(((def) as *const core::ffi::c_void)) {
        return ((22 as i32)).wrapping_neg();
    }
    num_vdc = (*(def)).num_comp_enc;
    num_intf = (*(def)).num_intf;
    mode_3d = (((if ((topology) == ((((8 as i32)) as u32))) { (2 as i32) } else { (0 as i32) })) as u32);
    num_lm = (*(def)).num_lm;
    _dce_vdc_update_pic_dim(vdc, (((*(roi)).w) as i32), (((*(roi)).h) as i32));
    merge_3d = ((if ((mode_3d) != ((0 as u32))) { (1 as i32) } else { (0 as i32) })) != 0;
    half_panel_partial_update = _dce_check_half_panel_update(num_lm, sde_enc);
    if (((((half_panel_partial_update) as i32)) != 0) && ((((merge_3d) as i32)) != 0)) {
        disable_merge_3d = ((1 as i32)) != 0;
    }
    this_frame_slices = { let __a: i32 = (((*(roi)).w) as i32); let __b: i32 = (*(vdc)).slice_width; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    intf_ip_w = ((this_frame_slices).wrapping_mul((*(vdc)).slice_width));
    sde_vdc_populate_config(vdc, intf_ip_w, (((*(vdc)).traffic_mode) as i32));
    enc_ip_w = intf_ip_w;
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d pic_w: %d pic_h: %d\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(roi)).w) as i32), (((*(roi)).h) as i32));
        } else {
            (0 as i32);
        }
    }
    is_video_mode = sde_encoder_check_curr_mode((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder), (((1 as i32)) as u32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_vdc))) { break '__kf_loop_1; }
            let mut active: bool = (!((!(((((((((1 as i32)) << ((i) as u32))) as u64)) & ((*(params)).affected_displays))) != 0))));
            if (((((merge_3d) as i32)) != 0) && ((((half_panel_partial_update) as i32)) != 0)) {
                (*((((&raw mut (hw_pp))) as *mut *mut sde_hw_pingpong)).wrapping_offset((i) as isize)) = (if (((active) as i32)) != 0 { (*((((&raw mut (*(sde_enc)).hw_pp)) as *mut *mut sde_hw_pingpong)).wrapping_offset(((0 as i32)) as isize)) } else { (*((((&raw mut (*(sde_enc)).hw_pp)) as *mut *mut sde_hw_pingpong)).wrapping_offset(((1 as i32)) as isize)) });
            } else {
                (*((((&raw mut (hw_pp))) as *mut *mut sde_hw_pingpong)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(sde_enc)).hw_pp)) as *mut *mut sde_hw_pingpong)).wrapping_offset((i) as isize));
            }
            (*((((&raw mut (hw_vdc))) as *mut *mut sde_hw_vdc)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(sde_enc)).hw_vdc)) as *mut *mut sde_hw_vdc)).wrapping_offset((i) as isize));
            if (!(!((*((((&raw mut (hw_vdc))) as *mut *mut sde_hw_vdc)).wrapping_offset((i) as isize))).is_null())) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d invalid params for VDC\n\0".as_ptr()) as *const u8), ((b"_dce_vdc_setup\0".as_ptr()) as *const u8), (671 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"_dce_vdc_setup\0".as_ptr()) as *const u8), (673 as i32), ((-1i128) as i32), (if !((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder)).is_null() { ((*((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder))).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(roi)).w) as i32), (((*(roi)).h) as i32), i, ((active) as i32), (3235823343 as u32));
                return ((22 as i32)).wrapping_neg();
            }
            _dce_vdc_pipe_cfg((*((((&raw mut (hw_vdc))) as *mut *mut sde_hw_vdc)).wrapping_offset((i) as isize)), (*((((&raw mut (hw_pp))) as *mut *mut sde_hw_pingpong)).wrapping_offset((i) as isize)), vdc, mode_3d, disable_merge_3d, active, is_video_mode);
            memset((((((&raw mut (cfg))) as *mut sde_hw_intf_cfg_v1)) as *mut core::ffi::c_void), (0 as i32), (104u64));
            (*((((&raw mut (cfg).vdc)) as *mut u32)).wrapping_offset(({ let __lp = ((&raw mut (cfg).vdc_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((*((((&raw mut (hw_vdc))) as *mut *mut sde_hw_vdc)).wrapping_offset((i) as isize)))).idx;
            if (((*(hw_ctl)).ops).update_intf_cfg).is_some() {
                ((((*(hw_ctl)).ops).update_intf_cfg).unwrap_unchecked())(hw_ctl, (((&raw mut (cfg))) as *mut sde_hw_intf_cfg_v1), active);
            }
            if (((*(hw_ctl)).ops).update_bitmask).is_some() {
                ((((*(hw_ctl)).ops).update_bitmask).unwrap_unchecked())(hw_ctl, (((2 as i32)) as u32), (*((*((((&raw mut (hw_vdc))) as *mut *mut sde_hw_vdc)).wrapping_offset((i) as isize)))).idx, active);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d update_intf_cfg hw_ctl[%d], vdc:%d, %s\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(hw_ctl)).idx, (*((((&raw mut (cfg).vdc)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (if (((active) as i32)) != 0 { ((b"enabled\0".as_ptr()) as *mut u8) } else { ((b"disabled\0".as_ptr()) as *mut u8) }));
                } else {
                    (0 as i32);
                }
            }
            if (mode_3d) != 0 {
                memset((((((&raw mut (cfg))) as *mut sde_hw_intf_cfg_v1)) as *mut core::ffi::c_void), (0 as i32), (104u64));
                (*((((&raw mut (cfg).merge_3d)) as *mut u32)).wrapping_offset(({ let __lp = ((&raw mut (cfg).merge_3d_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((*((*((((&raw mut (hw_pp))) as *mut *mut sde_hw_pingpong)).wrapping_offset((i) as isize)))).merge_3d)).idx;
                if (((*(hw_ctl)).ops).update_intf_cfg).is_some() {
                    ((((*(hw_ctl)).ops).update_intf_cfg).unwrap_unchecked())(hw_ctl, (((&raw mut (cfg))) as *mut sde_hw_intf_cfg_v1), (!(disable_merge_3d)));
                }
                if (((*(hw_ctl)).ops).update_bitmask).is_some() {
                    ((((*(hw_ctl)).ops).update_bitmask).unwrap_unchecked())(hw_ctl, (((3 as i32)) as u32), (*((*((*((((&raw mut (hw_pp))) as *mut *mut sde_hw_pingpong)).wrapping_offset((i) as isize)))).merge_3d)).idx, ((1 as i32)) != 0);
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"mode_3d %s, on CTL_%d PP-%d merge3d:%d\n\0".as_ptr()) as *const u8), (if (((disable_merge_3d) as i32)) != 0 { ((b"disabled\0".as_ptr()) as *mut u8) } else { ((b"enabled\0".as_ptr()) as *mut u8) }), (((*(hw_ctl)).idx).wrapping_sub((1 as i32))), (((*((*((((&raw mut (hw_pp))) as *mut *mut sde_hw_pingpong)).wrapping_offset((i) as isize)))).idx).wrapping_sub((((1 as i32)) as u32))), (if !((*((*((((&raw mut (hw_pp))) as *mut *mut sde_hw_pingpong)).wrapping_offset((i) as isize)))).merge_3d).is_null() { (((*((*((*((((&raw mut (hw_pp))) as *mut *mut sde_hw_pingpong)).wrapping_offset((i) as isize)))).merge_3d)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }));
                    } else {
                        (0 as i32);
                    }
                }
            }
        }
    }
    return (0 as i32);
}

// source line 730
unsafe extern "C" fn _dce_dsc_disable(mut sde_enc: *mut sde_encoder_virt) {
    let mut i: i32 = 0 as i32;
    let mut hw_pp: *mut sde_hw_pingpong = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_pingpong);
    let mut hw_dsc_pp: *mut sde_hw_pingpong = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_pingpong);
    let mut hw_dsc: *mut sde_hw_dsc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_dsc);
    let mut hw_ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    let mut cfg: sde_hw_intf_cfg_v1 = core::mem::zeroed::<sde_hw_intf_cfg_v1>();
    if (((!(!(sde_enc).is_null()))) || ((!(!((*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((0 as i32)) as isize))).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params %d %d\n\0".as_ptr()) as *const u8), ((b"_dce_dsc_disable\0".as_ptr()) as *const u8), (741 as i32), (((!(!(sde_enc).is_null()))) as i32), (if !(sde_enc).is_null() { (((!(!((*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((0 as i32)) as isize))).is_null()))) as i32) } else { ((1 as i32)).wrapping_neg() })) };
        return;
    }
    if (!(!((*((*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((0 as i32)) as isize)))).connector).is_null())) {
        return;
    }
    if !((*(sde_enc)).cur_master).is_null() {
        hw_ctl = (*((*(sde_enc)).cur_master)).hw_ctl;
    }
    memset((((((&raw mut (cfg))) as *mut sde_hw_intf_cfg_v1)) as *mut core::ffi::c_void), (0 as i32), (104u64));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            hw_pp = (*((((&raw mut (*(sde_enc)).hw_pp)) as *mut *mut sde_hw_pingpong)).wrapping_offset((i) as isize));
            hw_dsc = (*((((&raw mut (*(sde_enc)).hw_dsc)) as *mut *mut sde_hw_dsc)).wrapping_offset((i) as isize));
            hw_dsc_pp = (*((((&raw mut (*(sde_enc)).hw_dsc_pp)) as *mut *mut sde_hw_pingpong)).wrapping_offset((i) as isize));
            _dce_dsc_pipe_cfg(hw_dsc, hw_pp, (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_dsc_info), (0 as u32), ((0 as i32)) != 0, hw_dsc_pp, (0 as u32), ((0 as i32)) != 0, ((0 as i32)) != 0, ((0 as i32)) != 0);
            if !(hw_dsc).is_null() {
                (*((((&raw mut (*(sde_enc)).dirty_dsc_ids)) as *mut u32)).wrapping_offset((i) as isize)) = (*(hw_dsc)).idx;
                (*((((&raw mut (cfg).dsc)) as *mut u32)).wrapping_offset(({ let __lp = ((&raw mut (cfg).dsc_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(hw_dsc)).idx;
            }
        }
    }
    if ((!(hw_ctl).is_null()) && ((((*(hw_ctl)).ops).update_intf_cfg).is_some())) {
        ((((*(hw_ctl)).ops).update_intf_cfg).unwrap_unchecked())(hw_ctl, (((&raw mut (cfg))) as *mut sde_hw_intf_cfg_v1), ((0 as i32)) != 0);
    }
}

// source line 786
unsafe extern "C" fn _dce_vdc_disable(mut sde_enc: *mut sde_encoder_virt) {
    let mut i: i32 = 0 as i32;
    let mut hw_pp: *mut sde_hw_pingpong = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_pingpong);
    let mut hw_vdc: *mut sde_hw_vdc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_vdc);
    let mut hw_ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    let mut cfg: sde_hw_intf_cfg_v1 = core::mem::zeroed::<sde_hw_intf_cfg_v1>();
    let mut is_video_mode: bool = ((0 as i32)) != 0;
    if (((((!(!(sde_enc).is_null()))) || ((!(!((*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((0 as i32)) as isize))).is_null()))))) || ((!(!((*((*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((0 as i32)) as isize)))).connector).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params %d %d\n\0".as_ptr()) as *const u8), ((b"_dce_vdc_disable\0".as_ptr()) as *const u8), (798 as i32), (((!(!(sde_enc).is_null()))) as i32), (if !(sde_enc).is_null() { (((!(!((*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((0 as i32)) as isize))).is_null()))) as i32) } else { ((1 as i32)).wrapping_neg() })) };
        return;
    }
    if !((*(sde_enc)).cur_master).is_null() {
        hw_ctl = (*((*(sde_enc)).cur_master)).hw_ctl;
    }
    memset((((((&raw mut (cfg))) as *mut sde_hw_intf_cfg_v1)) as *mut core::ffi::c_void), (0 as i32), (104u64));
    is_video_mode = sde_encoder_check_curr_mode((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder), (((1 as i32)) as u32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            hw_pp = (*((((&raw mut (*(sde_enc)).hw_pp)) as *mut *mut sde_hw_pingpong)).wrapping_offset((i) as isize));
            hw_vdc = (*((((&raw mut (*(sde_enc)).hw_vdc)) as *mut *mut sde_hw_vdc)).wrapping_offset((i) as isize));
            _dce_vdc_pipe_cfg(hw_vdc, hw_pp, (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_vdc_info), (0 as u32), ((0 as i32)) != 0, ((0 as i32)) != 0, is_video_mode);
            if !(hw_vdc).is_null() {
                (*((((&raw mut (*(sde_enc)).dirty_vdc_ids)) as *mut u32)).wrapping_offset((i) as isize)) = (*(hw_vdc)).idx;
                (*((((&raw mut (cfg).vdc)) as *mut u32)).wrapping_offset(({ let __lp = ((&raw mut (cfg).vdc_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(hw_vdc)).idx;
            }
        }
    }
    if ((!(hw_ctl).is_null()) && ((((*(hw_ctl)).ops).update_intf_cfg).is_some())) {
        ((((*(hw_ctl)).ops).update_intf_cfg).unwrap_unchecked())(hw_ctl, (((&raw mut (cfg))) as *mut sde_hw_intf_cfg_v1), ((0 as i32)) != 0);
    }
}

// source line 835
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _dce_dsc_is_dirty(mut sde_enc: *mut sde_encoder_virt) -> bool {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            if ((*((((&raw mut (*(sde_enc)).dirty_dsc_ids)) as *mut u32)).wrapping_offset((i) as isize))) != 0 {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 851
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _dce_vdc_is_dirty(mut sde_enc: *mut sde_encoder_virt) -> bool {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            if ((*((((&raw mut (*(sde_enc)).dirty_vdc_ids)) as *mut u32)).wrapping_offset((i) as isize))) != 0 {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 867
unsafe extern "C" fn _dce_helper_flush_dsc(mut sde_enc: *mut sde_encoder_virt) {
    let mut i: i32 = 0 as i32;
    let mut hw_ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    let mut dsc_idx: u32 = 0 as u32;
    if !((*(sde_enc)).cur_master).is_null() {
        hw_ctl = (*((*(sde_enc)).cur_master)).hw_ctl;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            dsc_idx = (*((((&raw mut (*(sde_enc)).dirty_dsc_ids)) as *mut u32)).wrapping_offset((i) as isize));
            if (((((dsc_idx) != 0) && (!(hw_ctl).is_null()))) && ((((*(hw_ctl)).ops).update_bitmask).is_some())) {
                ((((*(hw_ctl)).ops).update_bitmask).unwrap_unchecked())(hw_ctl, (((1 as i32)) as u32), dsc_idx, ((1 as i32)) != 0);
            }
            (*((((&raw mut (*(sde_enc)).dirty_dsc_ids)) as *mut u32)).wrapping_offset((i) as isize)) = (0 as u32);
        }
    }
}

// source line 886
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _dce_helper_flush_vdc(mut sde_enc: *mut sde_encoder_virt) {
    let mut i: i32 = 0 as i32;
    let mut hw_ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    let mut vdc_idx: u32 = 0 as u32;
    if !((*(sde_enc)).cur_master).is_null() {
        hw_ctl = (*((*(sde_enc)).cur_master)).hw_ctl;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            vdc_idx = (*((((&raw mut (*(sde_enc)).dirty_vdc_ids)) as *mut u32)).wrapping_offset((i) as isize));
            if (((((vdc_idx) != 0) && (!(hw_ctl).is_null()))) && ((((*(hw_ctl)).ops).update_bitmask).is_some())) {
                ((((*(hw_ctl)).ops).update_bitmask).unwrap_unchecked())(hw_ctl, (((2 as i32)) as u32), vdc_idx, ((1 as i32)) != 0);
            }
            (*((((&raw mut (*(sde_enc)).dirty_vdc_ids)) as *mut u32)).wrapping_offset((i) as isize)) = (0 as u32);
        }
    }
}

// source line 905
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_dce_set_bpp(mut mode_info: msm_mode_info, mut crtc: *mut drm_crtc) {
    let mut sde_crtc: *mut sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    let mut comp_type: u32 = 0 as u32;
    let mut src_bpp: i32 = 0 as i32;
    let mut target_bpp: i32 = 0 as i32;
    if (!(!(sde_crtc).is_null())) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"invalid sde_crtc\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        return;
    }
    comp_type = ((mode_info).comp_info).comp_type;
    if ((comp_type) == ((((1 as i32)) as u32))) {
        let mut dsc_info: msm_display_dsc_info = ((mode_info).comp_info).dsc_info;
        src_bpp = msm_get_src_bpc((dsc_info).chroma_format, ((((dsc_info).config).bits_per_component) as i32));
        target_bpp = ((((((dsc_info).config).bits_per_pixel) as i32)) >> (((4 as i32)) as u32));
    } else {
        if ((comp_type) == ((((2 as i32)) as u32))) {
            let mut vdc_info: msm_display_vdc_info = msm_compression_info::__fld_get_vdc_info((((&raw mut (mode_info).comp_info)) as *const msm_compression_info));
            src_bpp = msm_get_src_bpc((((vdc_info).chroma_format) as i32), (((vdc_info).bits_per_component) as i32));
            target_bpp = (((((vdc_info).bits_per_pixel) as i32)) >> (((4 as i32)) as u32));
        } else {
            src_bpp = (8 as i32);
            target_bpp = (8 as i32);
        }
    }
    sde_crtc_set_bpp(sde_crtc, src_bpp, target_bpp);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"sde_crtc src_bpp = %d, target_bpp = %d\n\0".as_ptr()) as *const u8), (*(sde_crtc)).src_bpp, (*(sde_crtc)).target_bpp);
        } else {
            (0 as i32);
        }
    }
}

// source line 945
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_dce_disable(mut sde_enc: *mut sde_encoder_virt) {
    let mut comp_type: u32 = 0 as u32;
    if (!(!(sde_enc).is_null())) {
        return;
    }
    comp_type = (((*(sde_enc)).mode_info).comp_info).comp_type;
    if ((((comp_type) == ((((1 as i32)) as u32)))) || ((((sde_encoder_needs_dsc_disable((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder))) as i32)) != 0)) {
        _dce_dsc_disable(sde_enc);
    } else {
        if ((comp_type) == ((((2 as i32)) as u32))) {
            _dce_vdc_disable(sde_enc);
        }
    }
}

// source line 961
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_dce_flush(mut sde_enc: *mut sde_encoder_virt) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(sde_enc).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if _dce_dsc_is_dirty(sde_enc) {
        _dce_helper_flush_dsc(sde_enc);
    } else {
        if _dce_vdc_is_dirty(sde_enc) {
            _dce_helper_flush_vdc(sde_enc);
        }
    }
    return rc;
}

// source line 976
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_dce_setup(mut sde_enc: *mut sde_encoder_virt, mut params: *mut sde_encoder_kickoff_params) -> i32 {
    let mut comp_type: u32 = 0 as u32;
    let mut rc: i32 = (0 as i32);
    if (!(!(sde_enc).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    comp_type = (((*(sde_enc)).mode_info).comp_info).comp_type;
    if ((comp_type) == ((((1 as i32)) as u32))) {
        rc = _dce_dsc_setup(sde_enc, params);
    } else {
        if ((comp_type) == ((((2 as i32)) as u32))) {
            rc = _dce_vdc_setup(sde_enc, params);
        }
    }
    return rc;
}

