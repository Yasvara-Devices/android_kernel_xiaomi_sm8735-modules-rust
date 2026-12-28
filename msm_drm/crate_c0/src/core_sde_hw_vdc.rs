// ===========================================================================
// LAYER 1: Module Core Logic — sde_hw_vdc
// Source: qcom/opensource/display-drivers/msm/sde/sde_hw_vdc.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 69
#[inline(always)]
unsafe extern "C" fn _vdc_subblk_offset(mut hw_vdc: *mut sde_hw_vdc, mut s_id: i32, mut idx: *mut u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut sblk: *const sde_vdc_sub_blks = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_vdc_sub_blks);
    if (!(!(hw_vdc).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    sblk = (((*((*(hw_vdc)).caps)).sblk) as *const sde_vdc_sub_blks);
    match ((s_id) as i128) {
        1 => '__kf_sw_1: {
            (*(idx)) = ((*(sblk)).enc).base;
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (*(idx)) = ((*(sblk)).ctl).base;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            rc = ((22 as i32)).wrapping_neg();
        },
    }
    return rc;
}

// source line 94
unsafe extern "C" fn sde_hw_vdc_disable(mut hw_vdc: *mut sde_hw_vdc) {
    let mut vdc_reg: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut idx: u32 = 0 as u32;
    if (!(!(hw_vdc).is_null())) {
        return;
    }
    if (_vdc_subblk_offset(hw_vdc, (2 as i32), (((&raw mut (idx))) as *mut u32))) != 0 {
        return;
    }
    vdc_reg = (((&raw mut (*(hw_vdc)).hw)) as *mut sde_hw_blk_reg_map);
    sde_reg_write(vdc_reg, (((((4 as i32)) as u32)).wrapping_add(idx)), (0 as u32), ((b"VDC_CFG + idx\0".as_ptr()) as *const u8));
    sde_reg_write(vdc_reg, (0 as u32), (0 as u32), ((b"VDC_CMN_MAIN_CNF\0".as_ptr()) as *const u8));
}

// source line 112
unsafe extern "C" fn sde_hw_vdc_config(mut hw_vdc: *mut sde_hw_vdc, mut vdc: *mut msm_display_vdc_info, mut is_video_mode: bool) {
    let mut vdc_reg: *mut sde_hw_blk_reg_map = (((&raw mut (*(hw_vdc)).hw)) as *mut sde_hw_blk_reg_map);
    let mut idx: u32 = 0 as u32;
    let mut data: u32 = (0 as u32);
    let mut i: i32 = (0 as i32);
    let mut bits_per_component: u8 = 0 as u8;
    let mut addr_off: i32 = (0 as i32);
    let mut slice_num_bits_ub: u32 = 0 as u32;
    let mut slice_num_bits_ldw: u32 = 0 as u32;
    if (!(!(hw_vdc).is_null())) {
        return;
    }
    if (_vdc_subblk_offset(hw_vdc, (1 as i32), (((&raw mut (idx))) as *mut u32))) != 0 {
        return;
    }
    data = (((((((*(vdc)).ob1_max_addr) & ((65535 as i32)))) << (((16 as i32)) as u32))) as u32);
    { let __old = data; let __nv = (__old | ((((((*(vdc)).ob0_max_addr) & ((65535 as i32)))) as u32))); data = __nv; __nv };
    sde_reg_write(vdc_reg, (((0 as u32)).wrapping_add(idx)), data, ((b"ENC_OUT_BF_CTRL + idx\0".as_ptr()) as *const u8));
    data = (((((((*(vdc)).r2b1_max_addr) & ((65535 as i32)))) << (((16 as i32)) as u32))) as u32);
    { let __old = data; let __nv = (__old | ((((((*(vdc)).r2b0_max_addr) & ((65535 as i32)))) as u32))); data = __nv; __nv };
    sde_reg_write(vdc_reg, (((((28 as i32)) as u32)).wrapping_add(idx)), data, ((b"ENC_R2B_BUF_CTRL + idx\0".as_ptr()) as *const u8));
    data = (((*(vdc)).slice_width_orig) as u32);
    sde_reg_write(vdc_reg, (((((64 as i32)) as u32)).wrapping_add(idx)), data, ((b"ENC_ORIG_SLICE + idx\0".as_ptr()) as *const u8));
    data = (0 as u32);
    if is_video_mode {
        { let __old = data; let __nv = (__old | ((((512 as u64)) as u32))); data = __nv; __nv };
    }
    { let __old = data; let __nv = (__old | ((((((((((*(vdc)).num_of_active_ss) as i32)).wrapping_sub((1 as i32)))) << (((12 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((*(vdc)).initial_lines) as u32))); data = __nv; __nv };
    sde_reg_write(vdc_reg, (((((68 as i32)) as u32)).wrapping_add(idx)), data, ((b"ENC_DF_CTRL + idx\0".as_ptr()) as *const u8));
    data = (0 as u32);
    { let __old = data; let __nv = (__old | ((((((((*(vdc)).version_major) as i32)) << (((24 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((((((*(vdc)).version_minor) as i32)) << (((16 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((*(vdc)).version_release) << (((8 as i32)) as u32)))); data = __nv; __nv };
    sde_reg_write(vdc_reg, (((((128 as i32)) as u32)).wrapping_add(idx)), data, ((b"ENC_VDC_VERSION + idx\0".as_ptr()) as *const u8));
    data = (0 as u32);
    { let __old = data; let __nv = (__old | ((((((*(vdc)).frame_width) << (((16 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((*(vdc)).frame_height) as u32))); data = __nv; __nv };
    sde_reg_write(vdc_reg, (((((132 as i32)) as u32)).wrapping_add(idx)), data, ((b"ENC_VDC_FRAME_SIZE + idx\0".as_ptr()) as *const u8));
    data = (0 as u32);
    { let __old = data; let __nv = (__old | ((((((*(vdc)).slice_width) << (((16 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((*(vdc)).slice_height) as u32))); data = __nv; __nv };
    sde_reg_write(vdc_reg, (((((136 as i32)) as u32)).wrapping_add(idx)), data, ((b"ENC_VDC_SLICE_SIZE + idx\0".as_ptr()) as *const u8));
    sde_reg_write(vdc_reg, (((((140 as i32)) as u32)).wrapping_add(idx)), (*(vdc)).slice_num_px, ((b"ENC_VDC_SLICE_PX + idx\0".as_ptr()) as *const u8));
    data = (0 as u32);
    { let __old = data; let __nv = (__old | ((((((((*(vdc)).bits_per_pixel) as i32)) << (((16 as i32)) as u32))) as u32))); data = __nv; __nv };
    if (((((*(vdc)).bits_per_component) as i32)) == ((8 as i32))) {
        bits_per_component = (0 as u8);
    } else {
        if (((((*(vdc)).bits_per_component) as i32)) == ((10 as i32))) {
            bits_per_component = (((1 as i32)) as u8);
        } else {
            bits_per_component = (((2 as i32)) as u8);
        }
    }
    { let __old = data; let __nv = (__old | (((((((bits_per_component) as i32)) << (((4 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((((((*(vdc)).source_color_space) as i32)) << (((2 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((*(vdc)).chroma_format) as u32))); data = __nv; __nv };
    sde_reg_write(vdc_reg, (((((144 as i32)) as u32)).wrapping_add(idx)), data, ((b"ENC_VDC_MAIN_CONF + idx\0".as_ptr()) as *const u8));
    sde_reg_write(vdc_reg, (((((148 as i32)) as u32)).wrapping_add(idx)), (((*(vdc)).chunk_size) as u32), ((b"ENC_VDC_CHUNK_SIZE + idx\0".as_ptr()) as *const u8));
    sde_reg_write(vdc_reg, (((((152 as i32)) as u32)).wrapping_add(idx)), (((*(vdc)).rc_buffer_init_size) as u32), ((b"ENC_VDC_RC_CONFIG_0 + idx\0".as_ptr()) as *const u8));
    data = (0 as u32);
    { let __old = data; let __nv = (__old | ((((((((*(vdc)).rc_stuffing_bits) as i32)) << (((24 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((((((*(vdc)).rc_init_tx_delay) as i32)) << (((16 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((*(vdc)).rc_buffer_max_size) as u32))); data = __nv; __nv };
    sde_reg_write(vdc_reg, (((((156 as i32)) as u32)).wrapping_add(idx)), data, ((b"ENC_VDC_RC_CONFIG_1 + idx\0".as_ptr()) as *const u8));
    sde_reg_write(vdc_reg, (((((160 as i32)) as u32)).wrapping_add(idx)), (*(vdc)).rc_target_rate_threshold, ((b"ENC_VDC_RC_CONFIG_2 + idx\0".as_ptr()) as *const u8));
    data = (0 as u32);
    { let __old = data; let __nv = (__old | ((((((((*(vdc)).rc_tar_rate_scale) as i32)) << (((24 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((((((*(vdc)).rc_buffer_fullness_scale) as i32)) << (((16 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((*(vdc)).rc_fullness_offset_thresh) as u32))); data = __nv; __nv };
    sde_reg_write(vdc_reg, (((((164 as i32)) as u32)).wrapping_add(idx)), data, ((b"ENC_VDC_RC_CONFIG_3 + idx\0".as_ptr()) as *const u8));
    data = (0 as u32);
    { let __old = data; let __nv = (__old | ((((*(vdc)).rc_fullness_offset_slope) << (((8 as i32)) as u32)))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((2 as i32)) as u32))); data = __nv; __nv };
    sde_reg_write(vdc_reg, (((((168 as i32)) as u32)).wrapping_add(idx)), data, ((b"ENC_VDC_RC_CONFIG_4 + idx\0".as_ptr()) as *const u8));
    data = (0 as u32);
    { let __old = data; let __nv = (__old | ((((((((*(vdc)).flatqp_vf_fbls) as i32)) << (((24 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((((((*(vdc)).flatqp_vf_nbls) as i32)) << (((16 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((((((*(vdc)).flatqp_sw_fbls) as i32)) << (((8 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((*(vdc)).flatqp_sw_nbls) as u32))); data = __nv; __nv };
    sde_reg_write(vdc_reg, (((((172 as i32)) as u32)).wrapping_add(idx)), data, ((b"ENC_VDC_FLAT_CONFIG + idx\0".as_ptr()) as *const u8));
    data = (0 as u32);
    { let __old = data; let __nv = (__old | ((((((((*((((&raw mut (*(vdc)).flatness_qp_lut)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((((((*((((&raw mut (*(vdc)).flatness_qp_lut)) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((((((*((((&raw mut (*(vdc)).flatness_qp_lut)) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((*((((&raw mut (*(vdc)).flatness_qp_lut)) as *mut u16)).wrapping_offset(((3 as i32)) as isize))) as u32))); data = __nv; __nv };
    sde_reg_write(vdc_reg, (((((176 as i32)) as u32)).wrapping_add(idx)), data, ((b"ENC_VDC_FLAT_LUT_3_0 + idx\0".as_ptr()) as *const u8));
    data = (0 as u32);
    { let __old = data; let __nv = (__old | ((((((((*((((&raw mut (*(vdc)).flatness_qp_lut)) as *mut u16)).wrapping_offset(((4 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((((((*((((&raw mut (*(vdc)).flatness_qp_lut)) as *mut u16)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((((((*((((&raw mut (*(vdc)).flatness_qp_lut)) as *mut u16)).wrapping_offset(((6 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((*((((&raw mut (*(vdc)).flatness_qp_lut)) as *mut u16)).wrapping_offset(((7 as i32)) as isize))) as u32))); data = __nv; __nv };
    sde_reg_write(vdc_reg, (((((180 as i32)) as u32)).wrapping_add(idx)), data, ((b"ENC_VDC_FLAT_LUT_7_4 + idx\0".as_ptr()) as *const u8));
    data = (0 as u32);
    { let __old = data; let __nv = (__old | ((((((((*((((&raw mut (*(vdc)).max_qp_lut)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((((((*((((&raw mut (*(vdc)).max_qp_lut)) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((((((*((((&raw mut (*(vdc)).max_qp_lut)) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((*((((&raw mut (*(vdc)).max_qp_lut)) as *mut u16)).wrapping_offset(((3 as i32)) as isize))) as u32))); data = __nv; __nv };
    sde_reg_write(vdc_reg, (((((184 as i32)) as u32)).wrapping_add(idx)), data, ((b"ENC_VDC_MAX_QP_LUT_3_0 + idx\0".as_ptr()) as *const u8));
    data = (0 as u32);
    { let __old = data; let __nv = (__old | ((((((((*((((&raw mut (*(vdc)).max_qp_lut)) as *mut u16)).wrapping_offset(((4 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((((((*((((&raw mut (*(vdc)).max_qp_lut)) as *mut u16)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((((((*((((&raw mut (*(vdc)).max_qp_lut)) as *mut u16)).wrapping_offset(((6 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((*((((&raw mut (*(vdc)).max_qp_lut)) as *mut u16)).wrapping_offset(((7 as i32)) as isize))) as u32))); data = __nv; __nv };
    sde_reg_write(vdc_reg, (((((188 as i32)) as u32)).wrapping_add(idx)), data, ((b"ENC_VDC_MAX_QP_LUT_7_4 + idx\0".as_ptr()) as *const u8));
    data = (0 as u32);
    { let __old = data; let __nv = (__old | ((((((((*((((&raw mut (*(vdc)).tar_del_lut)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((((((*((((&raw mut (*(vdc)).tar_del_lut)) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((((((*((((&raw mut (*(vdc)).tar_del_lut)) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((*((((&raw mut (*(vdc)).tar_del_lut)) as *mut u16)).wrapping_offset(((3 as i32)) as isize))) as u32))); data = __nv; __nv };
    sde_reg_write(vdc_reg, (((((192 as i32)) as u32)).wrapping_add(idx)), data, ((b"ENC_VDC_TAR_RATE_LUT_3_0 + idx\0".as_ptr()) as *const u8));
    data = (0 as u32);
    { let __old = data; let __nv = (__old | ((((((((*((((&raw mut (*(vdc)).tar_del_lut)) as *mut u16)).wrapping_offset(((4 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((((((*((((&raw mut (*(vdc)).tar_del_lut)) as *mut u16)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((((((*((((&raw mut (*(vdc)).tar_del_lut)) as *mut u16)).wrapping_offset(((6 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((*((((&raw mut (*(vdc)).tar_del_lut)) as *mut u16)).wrapping_offset(((7 as i32)) as isize))) as u32))); data = __nv; __nv };
    sde_reg_write(vdc_reg, (((((196 as i32)) as u32)).wrapping_add(idx)), data, ((b"ENC_VDC_TAR_RATE_LUT_7_4 + idx\0".as_ptr()) as *const u8));
    data = (0 as u32);
    { let __old = data; let __nv = (__old | ((((((((*((((&raw mut (*(vdc)).tar_del_lut)) as *mut u16)).wrapping_offset(((8 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((((((*((((&raw mut (*(vdc)).tar_del_lut)) as *mut u16)).wrapping_offset(((9 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((((((*((((&raw mut (*(vdc)).tar_del_lut)) as *mut u16)).wrapping_offset(((10 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((*((((&raw mut (*(vdc)).tar_del_lut)) as *mut u16)).wrapping_offset(((11 as i32)) as isize))) as u32))); data = __nv; __nv };
    sde_reg_write(vdc_reg, (((((200 as i32)) as u32)).wrapping_add(idx)), data, ((b"ENC_VDC_TAR_RATE_LUT_11_8 + idx\0".as_ptr()) as *const u8));
    data = (0 as u32);
    { let __old = data; let __nv = (__old | ((((((((*((((&raw mut (*(vdc)).tar_del_lut)) as *mut u16)).wrapping_offset(((12 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((((((*((((&raw mut (*(vdc)).tar_del_lut)) as *mut u16)).wrapping_offset(((13 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((((((*((((&raw mut (*(vdc)).tar_del_lut)) as *mut u16)).wrapping_offset(((14 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((*((((&raw mut (*(vdc)).tar_del_lut)) as *mut u16)).wrapping_offset(((15 as i32)) as isize))) as u32))); data = __nv; __nv };
    sde_reg_write(vdc_reg, (((((204 as i32)) as u32)).wrapping_add(idx)), data, ((b"ENC_VDC_TAR_RATE_LUT_15_12 + idx\0".as_ptr()) as *const u8));
    data = (0 as u32);
    { let __old = data; let __nv = (__old | ((((((((*(vdc)).mppf_bpc_r_y) as i32)) << (((20 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((((((*(vdc)).mppf_bpc_g_cb) as i32)) << (((16 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((((((*(vdc)).mppf_bpc_b_cr) as i32)) << (((12 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((((((*(vdc)).mppf_bpc_y) as i32)) << (((8 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((((((*(vdc)).mppf_bpc_co) as i32)) << (((4 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((*(vdc)).mppf_bpc_cg) as u32))); data = __nv; __nv };
    sde_reg_write(vdc_reg, (((((208 as i32)) as u32)).wrapping_add(idx)), data, ((b"ENC_VDC_MPPF_CONFIG + idx\0".as_ptr()) as *const u8));
    sde_reg_write(vdc_reg, (((((212 as i32)) as u32)).wrapping_add(idx)), (((128 as i32)) as u32), ((b"ENC_VDC_SSM_CONFIG + idx\0".as_ptr()) as *const u8));
    slice_num_bits_ldw = (((*(vdc)).slice_num_bits) as u32);
    slice_num_bits_ub = (((((*(vdc)).slice_num_bits) >> (((32 as i32)) as u32))) as u32);
    sde_reg_write(vdc_reg, (((((216 as i32)) as u32)).wrapping_add(idx)), ((slice_num_bits_ub) & ((((255 as i32)) as u32))), ((b"ENC_VDC_SLICE_NUM_BITS_0 + idx\0".as_ptr()) as *const u8));
    sde_reg_write(vdc_reg, (((((220 as i32)) as u32)).wrapping_add(idx)), slice_num_bits_ldw, ((b"ENC_VDC_SLICE_NUM_BITS_1 + idx\0".as_ptr()) as *const u8));
    data = (0 as u32);
    { let __old = data; let __nv = (__old | ((((((((*(vdc)).chunk_adj_bits) as i32)) << (((16 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((*(vdc)).num_extra_mux_bits) as u32))); data = __nv; __nv };
    sde_reg_write(vdc_reg, (((((224 as i32)) as u32)).wrapping_add(idx)), data, ((b"ENC_VDC_RC_PRECOMPUTE + idx\0".as_ptr()) as *const u8));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = __old.wrapping_add((2 as i32)); i = __nv; __nv }; }
            if !(((i) < ((64 as i32)))) { break '__kf_loop_1; }
            data = (0 as u32);
            { let __old = data; let __nv = (__old | ((((((((*((((&raw mut (*(vdc)).lbda_brate_lut_interp)) as *mut u16)).wrapping_offset((i) as isize))) as i32)) << (((16 as i32)) as u32))) as u32))); data = __nv; __nv };
            { let __old = data; let __nv = (__old | ((((*((((&raw mut (*(vdc)).lbda_brate_lut_interp)) as *mut u16)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))) as u32))); data = __nv; __nv };
            sde_reg_write(vdc_reg, (((((((256 as i32)) as u32)).wrapping_add(idx))).wrapping_add(((((addr_off).wrapping_mul((4 as i32)))) as u32))), data, ((b"ENC_VDC_LBDA_BRATE_LUT + idx + (addr_off * 4)\0".as_ptr()) as *const u8));
            { let __old = addr_off; let __nv = (__old).wrapping_add(1); addr_off = __nv; __old };
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = __old.wrapping_add((4 as i32)); i = __nv; __nv }; }
            if !(((i) < ((64 as i32)))) { break '__kf_loop_2; }
            data = (0 as u32);
            { let __old = data; let __nv = (__old | ((((((((*((((&raw mut (*(vdc)).lbda_bf_lut_interp)) as *mut u16)).wrapping_offset((i) as isize))) as i32)) << (((24 as i32)) as u32))) as u32))); data = __nv; __nv };
            { let __old = data; let __nv = (__old | ((((((((*((((&raw mut (*(vdc)).lbda_bf_lut_interp)) as *mut u16)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))) as i32)) << (((16 as i32)) as u32))) as u32))); data = __nv; __nv };
            { let __old = data; let __nv = (__old | ((((((((*((((&raw mut (*(vdc)).lbda_bf_lut_interp)) as *mut u16)).wrapping_offset((((i).wrapping_add((2 as i32)))) as isize))) as i32)) << (((8 as i32)) as u32))) as u32))); data = __nv; __nv };
            { let __old = data; let __nv = (__old | ((((*((((&raw mut (*(vdc)).lbda_bf_lut_interp)) as *mut u16)).wrapping_offset((((i).wrapping_add((3 as i32)))) as isize))) as u32))); data = __nv; __nv };
            sde_reg_write(vdc_reg, (((((((384 as i32)) as u32)).wrapping_add(idx))).wrapping_add(((i) as u32))), data, ((b"ENC_VDC_LBDA_BF_LUT + idx + i\0".as_ptr()) as *const u8));
        }
    }
    data = (0 as u32);
    { let __old = data; let __nv = (__old | ((((((((*(vdc)).min_block_bits) as i32)) << (((16 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((*(vdc)).rc_lambda_bitrate_scale) as u32))); data = __nv; __nv };
    sde_reg_write(vdc_reg, (((((448 as i32)) as u32)).wrapping_add(idx)), data, ((b"ENC_VDC_OTHER_RC + idx\0".as_ptr()) as *const u8));
    if (_vdc_subblk_offset(hw_vdc, (2 as i32), (((&raw mut (idx))) as *mut u32))) != 0 {
        return;
    }
    data = (0 as u32);
    data = (((1 as u64)) as u32);
    if (((((*(vdc)).bits_per_component) as i32)) == ((8 as i32))) {
        { let __old = data; let __nv = (__old | ((((2048 as u64)) as u32))); data = __nv; __nv };
    }
    if (((((*(vdc)).chroma_format) as i32)) == ((1 as i32))) {
        { let __old = data; let __nv = (__old | ((((256 as u64)) as u32))); data = __nv; __nv };
        { let __old = data; let __nv = (__old | ((((1024 as u64)) as u32))); data = __nv; __nv };
    }
    sde_reg_write(vdc_reg, (((((4 as i32)) as u32)).wrapping_add(idx)), data, ((b"VDC_CFG + idx\0".as_ptr()) as *const u8));
}

// source line 339
unsafe extern "C" fn sde_hw_vdc_bind_pingpong_blk(mut hw_vdc: *mut sde_hw_vdc, mut enable: bool, mut pp: u32) {
    let mut vdc_reg: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut idx: i32 = 0 as i32;
    let mut mux_cfg: i32 = (15 as i32);
    if (!(!(hw_vdc).is_null())) {
        return;
    }
    if (_vdc_subblk_offset(hw_vdc, (2 as i32), (((((&raw mut (idx))) as *mut i32)) as *mut u32))) != 0 {
        return;
    }
    vdc_reg = (((&raw mut (*(hw_vdc)).hw)) as *mut sde_hw_blk_reg_map);
    if enable {
        mux_cfg = ((((((pp).wrapping_sub((((1 as i32)) as u32)))) & ((((15 as i32)) as u32)))) as i32);
    }
    sde_reg_write(vdc_reg, (((((0 as i32)).wrapping_add(idx))) as u32), ((mux_cfg) as u32), ((b"VDC_CTL + idx\0".as_ptr()) as *const u8));
}

// source line 361
unsafe extern "C" fn _vdc_offset(mut vdc: u32, mut m: *mut sde_mdss_cfg, mut addr: *mut core::ffi::c_void, mut b: *mut sde_hw_blk_reg_map) -> *mut sde_vdc_cfg {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(m)).vdc_count))) { break '__kf_loop_1; }
            if ((vdc) == (((*((((&raw mut (*(m)).vdc)) as *mut sde_vdc_cfg)).wrapping_offset((i) as isize))).id)) {
                (*(b)).base_off = addr;
                (*(b)).blk_off = ((*((((&raw mut (*(m)).vdc)) as *mut sde_vdc_cfg)).wrapping_offset((i) as isize))).base;
                (*(b)).length = ((*((((&raw mut (*(m)).vdc)) as *mut sde_vdc_cfg)).wrapping_offset((i) as isize))).len;
                (*(b)).hw_rev = (*(m)).hw_rev;
                (*(b)).log_mask = (((131072 as i32)) as u32);
                return (((((((&raw mut (*(m)).vdc)) as *mut sde_vdc_cfg)).wrapping_offset((i) as isize))) as *mut sde_vdc_cfg);
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_vdc_cfg);
}

// source line 382
unsafe extern "C" fn _setup_vdc_ops(mut ops: *mut sde_hw_vdc_ops, mut features: u64) {
    (*(ops)).vdc_disable = Some(sde_hw_vdc_disable);
    (*(ops)).vdc_config = Some(sde_hw_vdc_config);
    (*(ops)).bind_pingpong_blk = Some(sde_hw_vdc_bind_pingpong_blk);
}

// source line 390
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_vdc_init(mut idx: u32, mut addr: *mut core::ffi::c_void, mut m: *mut sde_mdss_cfg) -> *mut sde_hw_blk_reg_map {
    let mut c: *mut sde_hw_vdc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_vdc);
    let mut cfg: *mut sde_vdc_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_vdc_cfg);
    let mut vdc_ctl_reg: u32 = 0 as u32;
    let mut blk_name: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    c = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((72u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((72u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_hw_vdc);
    if (!(!(c).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_hw_blk_reg_map);
    }
    cfg = _vdc_offset(idx, m, addr, (((&raw mut (*(c)).hw)) as *mut sde_hw_blk_reg_map));
    if IS_ERR_OR_NULL(((cfg) as *const core::ffi::c_void)) {
        kfree(((c) as *const core::ffi::c_void));
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_hw_blk_reg_map);
    }
    (*(c)).idx = idx;
    (*(c)).caps = ((cfg) as *const sde_vdc_cfg);
    _setup_vdc_ops((((&raw mut (*(c)).ops)) as *mut sde_hw_vdc_ops), (*((*(c)).caps)).features);
    if (_vdc_subblk_offset(c, (2 as i32), (((&raw mut (vdc_ctl_reg))) as *mut u32))) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]vdc ctl not found\n\0".as_ptr()) as *const u8), ((b"sde_hw_vdc_init\0".as_ptr()) as *const u8), (415 as i32)) };
        kfree(((c) as *const core::ffi::c_void));
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_hw_blk_reg_map);
    }
    sde_dbg_reg_register_dump_range(((b"sde\0".as_ptr()) as *const u8), (((((&raw mut (*(cfg)).name)) as *mut u8)) as *const u8), ((*(c)).hw).blk_off, ((((*(c)).hw).blk_off).wrapping_add(((*(c)).hw).length)), ((*(c)).hw).xin_id);
    snprintf((((&raw mut (blk_name))) as *mut u8), (32u64), ((b"vdc_enc_%u\0".as_ptr()) as *const u8), (((*(c)).idx).wrapping_sub((((1 as i32)) as u32))));
    sde_dbg_reg_register_dump_range(((b"sde\0".as_ptr()) as *const u8), (((((&raw mut (blk_name))) as *mut u8)) as *const u8), ((((*(c)).hw).blk_off).wrapping_add(((*((*((*(c)).caps)).sblk)).enc).base)), ((((((*(c)).hw).blk_off).wrapping_add(((*((*((*(c)).caps)).sblk)).enc).base))).wrapping_add(((*((*((*(c)).caps)).sblk)).enc).len)), ((*(c)).hw).xin_id);
    snprintf((((&raw mut (blk_name))) as *mut u8), (32u64), ((b"vdc_ctl_%u\0".as_ptr()) as *const u8), (((*(c)).idx).wrapping_sub((((1 as i32)) as u32))));
    sde_dbg_reg_register_dump_range(((b"sde\0".as_ptr()) as *const u8), (((((&raw mut (blk_name))) as *mut u8)) as *const u8), ((((*(c)).hw).blk_off).wrapping_add(((*((*((*(c)).caps)).sblk)).ctl).base)), ((((((*(c)).hw).blk_off).wrapping_add(((*((*((*(c)).caps)).sblk)).ctl).base))).wrapping_add(((*((*((*(c)).caps)).sblk)).ctl).len)), ((*(c)).hw).xin_id);
    return (((&raw mut (*(c)).hw)) as *mut sde_hw_blk_reg_map);
}

// source line 446
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_vdc_destroy(mut hw: *mut sde_hw_blk_reg_map) {
    if !(hw).is_null() {
        kfree(((to_sde_hw_vdc(hw)) as *const core::ffi::c_void));
    }
}

