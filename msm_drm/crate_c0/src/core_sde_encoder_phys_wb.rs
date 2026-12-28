// ===========================================================================
// LAYER 1: Module Core Logic — sde_encoder_phys_wb
// Source: qcom/opensource/display-drivers/msm/sde/sde_encoder_phys_wb.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_drm_c0_t94_trace_tracing_mark_write"]
    fn trace_tracing_mark_write(trace_type: u8, task: *const task_struct, name: *const u8, value: i32);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static cwb_irq_tbl: [u32; 14] = unsafe { { let mut __init: [u32; 14] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (((11 as i32)) as u32);
__init[2] = (((12 as i32)) as u32);
__init[3] = (((13 as i32)) as u32);
__init[4] = (((14 as i32)) as u32);
__init[5] = (((15 as i32)) as u32);
__init[6] = (0 as u32);
__init[7] = (0 as u32);
__init } };
    pub static dcwb_irq_tbl: [u32; 14] = unsafe { { let mut __init: [u32; 14] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (0 as u32);
__init[2] = (0 as u32);
__init[3] = (0 as u32);
__init[4] = (0 as u32);
__init[5] = (0 as u32);
__init[6] = (0 as u32);
__init[7] = (0 as u32);
__init[8] = (((16 as i32)) as u32);
__init[9] = (0 as u32);
__init[10] = (((17 as i32)) as u32);
__init[11] = (0 as u32);
__init } };
    pub static mut sde_encoder_phys_wb_rgb2yuv_601l: sde_csc_cfg = unsafe { { let mut __init: sde_csc_cfg = core::mem::zeroed();
__init.csc_mv[0] = (((16768 as i32)) as u32);
__init.csc_mv[1] = (((33024 as i32)) as u32);
__init.csc_mv[2] = (((6400 as i32)) as u32);
__init.csc_mv[3] = (((1038976 as i32)) as u32);
__init.csc_mv[4] = (((1029632 as i32)) as u32);
__init.csc_mv[5] = (((28800 as i32)) as u32);
__init.csc_mv[6] = (((28800 as i32)) as u32);
__init.csc_mv[7] = (((1024640 as i32)) as u32);
__init.csc_mv[8] = (((1043968 as i32)) as u32);
__init.csc_pre_bv[0] = (0 as u32);
__init.csc_pre_bv[1] = (0 as u32);
__init.csc_pre_bv[2] = (0 as u32);
__init.csc_post_bv[0] = (((64 as i32)) as u32);
__init.csc_post_bv[1] = (((512 as i32)) as u32);
__init.csc_post_bv[2] = (((512 as i32)) as u32);
__init.csc_pre_lv[0] = (0 as u32);
__init.csc_pre_lv[1] = (((1023 as i32)) as u32);
__init.csc_pre_lv[2] = (0 as u32);
__init.csc_pre_lv[3] = (((1023 as i32)) as u32);
__init.csc_pre_lv[4] = (0 as u32);
__init.csc_pre_lv[5] = (((1023 as i32)) as u32);
__init.csc_post_lv[0] = (((64 as i32)) as u32);
__init.csc_post_lv[1] = (((940 as i32)) as u32);
__init.csc_post_lv[2] = (((64 as i32)) as u32);
__init.csc_post_lv[3] = (((960 as i32)) as u32);
__init.csc_post_lv[4] = (((64 as i32)) as u32);
__init.csc_post_lv[5] = (((960 as i32)) as u32);
__init } };
    pub static mut sde_encoder_phys_wb_rgb2yuv_bt2020l: sde_csc_cfg = unsafe { { let mut __init: sde_csc_cfg = core::mem::zeroed();
__init.csc_mv[0] = (((14720 as i32)) as u32);
__init.csc_mv[1] = (((38016 as i32)) as u32);
__init.csc_mv[2] = (((3328 as i32)) as u32);
__init.csc_mv[3] = (((1040640 as i32)) as u32);
__init.csc_mv[4] = (((1027840 as i32)) as u32);
__init.csc_mv[5] = (((28672 as i32)) as u32);
__init.csc_mv[6] = (((28672 as i32)) as u32);
__init.csc_mv[7] = (((1022080 as i32)) as u32);
__init.csc_mv[8] = (((1046400 as i32)) as u32);
__init.csc_pre_bv[0] = (0 as u32);
__init.csc_pre_bv[1] = (0 as u32);
__init.csc_pre_bv[2] = (0 as u32);
__init.csc_post_bv[0] = (((64 as i32)) as u32);
__init.csc_post_bv[1] = (((512 as i32)) as u32);
__init.csc_post_bv[2] = (((512 as i32)) as u32);
__init.csc_pre_lv[0] = (0 as u32);
__init.csc_pre_lv[1] = (((1023 as i32)) as u32);
__init.csc_pre_lv[2] = (0 as u32);
__init.csc_pre_lv[3] = (((1023 as i32)) as u32);
__init.csc_pre_lv[4] = (0 as u32);
__init.csc_pre_lv[5] = (((1023 as i32)) as u32);
__init.csc_post_lv[0] = (((64 as i32)) as u32);
__init.csc_post_lv[1] = (((940 as i32)) as u32);
__init.csc_post_lv[2] = (((64 as i32)) as u32);
__init.csc_post_lv[3] = (((960 as i32)) as u32);
__init.csc_post_lv[4] = (((64 as i32)) as u32);
__init.csc_post_lv[5] = (((960 as i32)) as u32);
__init } };
}
use __globals::cwb_irq_tbl;
use __globals::dcwb_irq_tbl;
use __globals::sde_encoder_phys_wb_rgb2yuv_601l;
use __globals::sde_encoder_phys_wb_rgb2yuv_bt2020l;

// source line 84
unsafe extern "C" fn sde_encoder_phys_wb_is_master(mut phys_enc: *mut sde_encoder_phys) -> bool {
    return ((1 as i32)) != 0;
}

// source line 93
unsafe extern "C" fn sde_encoder_phys_wb_get_intr_type(mut hw_wb: *mut sde_hw_wb) -> u32 {
    return (((if ((((*((*(hw_wb)).caps)).features) & ((4 as u64)))) != 0 { (0 as i32) } else { (1 as i32) })) as u32);
}

// source line 104
unsafe extern "C" fn sde_encoder_phys_wb_set_ot_limit(mut phys_enc: *mut sde_encoder_phys) {
    let mut wb_enc: *mut sde_encoder_phys_wb = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_wb) };
    let mut hw_wb: *mut sde_hw_wb = (*(wb_enc)).hw_wb;
    let mut conn_state: *mut drm_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector_state);
    let mut ot_params: sde_vbif_set_ot_params = core::mem::zeroed::<sde_vbif_set_ot_params>();
    let mut usage_type: u32 = 0 as u32;
    conn_state = (*((*(phys_enc)).connector)).state;
    usage_type = (((if ((!(conn_state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
(((((((conn_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((44 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    memset((((((&raw mut (ot_params))) as *mut sde_vbif_set_ot_params)) as *mut core::ffi::c_void), (0 as i32), (32u64));
    (ot_params).xin_id = (*((*(hw_wb)).caps)).xin_id;
    (ot_params).num = (((((*(hw_wb)).idx).wrapping_sub((1 as i32)))) as u32);
    (ot_params).width = ((((*(wb_enc)).wb_roi).w) as u32);
    (ot_params).height = ((((*(wb_enc)).wb_roi).h) as u32);
    (ot_params).is_wfd = ((usage_type) == ((0 as u32)));
    (ot_params).frame_rate = ((drm_mode_vrefresh((((((&raw mut (*(phys_enc)).cached_mode)) as *mut drm_display_mode)) as *const drm_display_mode))) as u32);
    (ot_params).vbif_idx = (*((*(hw_wb)).caps)).vbif_idx;
    (ot_params).clk_ctrl = (*((*(hw_wb)).caps)).clk_ctrl;
    (ot_params).rd = ((0 as i32)) != 0;
    sde_vbif_set_ot_limit((*(phys_enc)).sde_kms, (((&raw mut (ot_params))) as *mut sde_vbif_set_ot_params));
}

// source line 133
unsafe extern "C" fn sde_encoder_phys_wb_set_qos_remap(mut phys_enc: *mut sde_encoder_phys) {
    let mut wb_enc: *mut sde_encoder_phys_wb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_wb);
    let mut hw_wb: *mut sde_hw_wb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_wb);
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut conn_state: *mut drm_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector_state);
    let mut qos_params: sde_vbif_set_qos_params = core::mem::zeroed::<sde_vbif_set_qos_params>();
    let mut usage_type: u32 = 0 as u32;
    if (((((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).parent).is_null()))))) || ((!(!((*((*(phys_enc)).parent)).crtc).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arguments\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_wb_set_qos_remap\0".as_ptr()) as *const u8), (143 as i32)) };
        return;
    }
    wb_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_wb) };
    if (!(!((*(wb_enc)).crtc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d, wb:%d] invalid crtc\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_wb_set_qos_remap\0".as_ptr()) as *const u8), (149 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return;
    }
    crtc = (*(wb_enc)).crtc;
    conn_state = (*((*(phys_enc)).connector)).state;
    usage_type = (((if ((!(conn_state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
(((((((conn_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((44 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    if (((!(!((*(wb_enc)).hw_wb).is_null()))) || ((!(!((*((*(wb_enc)).hw_wb)).caps).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] invalid WB HW\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_wb_set_qos_remap\0".as_ptr()) as *const u8), (158 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return;
    }
    hw_wb = (*(wb_enc)).hw_wb;
    memset((((((&raw mut (qos_params))) as *mut sde_vbif_set_qos_params)) as *mut core::ffi::c_void), (0 as i32), (20u64));
    (qos_params).vbif_idx = (*((*(hw_wb)).caps)).vbif_idx;
    (qos_params).xin_id = (*((*(hw_wb)).caps)).xin_id;
    (qos_params).clk_ctrl = (*((*(hw_wb)).caps)).clk_ctrl;
    (qos_params).num = (((((*(hw_wb)).idx).wrapping_sub((1 as i32)))) as u32);
    if (*(phys_enc)).in_clone_mode {
        (qos_params).client_type = (((2 as i32)) as u32);
    } else {
        if ((usage_type) == ((((2 as i32)) as u32))) {
            (qos_params).client_type = (((5 as i32)) as u32);
        } else {
            if ((usage_type) == ((((3 as i32)) as u32))) {
                (qos_params).client_type = (((6 as i32)) as u32);
            } else {
                (qos_params).client_type = (((1 as i32)) as u32);
            }
        }
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[enc:%d wb:%d] qos_remap - wb:%d vbif:%d xin:%d clone:%d\n\0".as_ptr()) as *const u8), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (qos_params).num, (qos_params).vbif_idx, (qos_params).xin_id, (qos_params).client_type);
        } else {
            (0 as i32);
        }
    }
    sde_vbif_set_qos_remap((*(phys_enc)).sde_kms, (((&raw mut (qos_params))) as *mut sde_vbif_set_qos_params));
}

// source line 189
unsafe extern "C" fn sde_encoder_phys_wb_set_qos(mut phys_enc: *mut sde_encoder_phys) {
    let mut wb_enc: *mut sde_encoder_phys_wb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_wb);
    let mut hw_wb: *mut sde_hw_wb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_wb);
    let mut conn_state: *mut drm_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector_state);
    let mut qos_cfg: sde_hw_wb_qos_cfg = { let mut __init: sde_hw_wb_qos_cfg = core::mem::zeroed();
__init.danger_lut = (0 as u32);
__init };
    let mut perf: *mut sde_perf_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_perf_cfg);
    let mut fps_index: u32 = (0 as u32);
    let mut lut_index: u32 = 0 as u32;
    let mut creq_index: u32 = 0 as u32;
    let mut ds_index: u32 = 0 as u32;
    let mut frame_rate: u32 = 0 as u32;
    let mut qos_count: u32 = 0 as u32;
    let mut usage_type: u32 = 0 as u32;
    if (((((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).sde_kms).is_null()))))) || ((!(!((*((*(phys_enc)).sde_kms)).catalog).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid parameter(s)\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_wb_set_qos\0".as_ptr()) as *const u8), (200 as i32)) };
        return;
    }
    wb_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_wb) };
    if (!(!((*(wb_enc)).hw_wb).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] invalid WB HW\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_wb_set_qos\0".as_ptr()) as *const u8), (206 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return;
    }
    conn_state = (*((*(phys_enc)).connector)).state;
    usage_type = (((if ((!(conn_state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
(((((((conn_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((44 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    perf = (((&raw mut (*((*((*(phys_enc)).sde_kms)).catalog)).perf)) as *mut sde_perf_cfg);
    frame_rate = ((drm_mode_vrefresh((((((&raw mut (*(phys_enc)).cached_mode)) as *mut drm_display_mode)) as *const drm_display_mode))) as u32);
    hw_wb = (*(wb_enc)).hw_wb;
    qos_count = (*(perf)).qos_refresh_count;
    '__kf_loop_1: while ((((fps_index) < (qos_count))) && (!((*(perf)).qos_refresh_rate).is_null())) {
        if ((((frame_rate) <= ((*((*(perf)).qos_refresh_rate).wrapping_offset((fps_index) as isize))))) || (((fps_index) == (((qos_count).wrapping_sub((((1 as i32)) as u32))))))) {
            break '__kf_loop_1;
        }
        { let __old = fps_index; let __nv = (__old).wrapping_add(1); fps_index = __nv; __old };
    }
    (qos_cfg).danger_safe_en = ((1 as i32)) != 0;
    if ((usage_type) == ((((3 as i32)) as u32))) {
        (qos_cfg).qos_mode = (((1 as i32)) as u32);
        (qos_cfg).bytes_per_clk = (((if ((!(conn_state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
(((((((conn_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((46 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    }
    if (*(phys_enc)).in_clone_mode {
        lut_index = (((if (((((((*((*(wb_enc)).wb_fmt)).fetch_mode) == ((((2 as i32)) as u32)))) && ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*(wb_enc)).wb_fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw const (*((*(wb_enc)).wb_fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw const (*((*(wb_enc)).wb_fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0))))) || ((((((*((*(wb_enc)).wb_fmt)).fetch_mode) == ((((2 as i32)) as u32)))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*(wb_enc)).wb_fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw const (*((*(wb_enc)).wb_fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw const (*((*(wb_enc)).wb_fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0)))) { (4 as i32) } else { (3 as i32) })) as u32);
    } else {
        if ((usage_type) == ((((3 as i32)) as u32))) {
            lut_index = (((8 as i32)) as u32);
        } else {
            lut_index = (((if ((usage_type) == ((((2 as i32)) as u32))) { (7 as i32) } else { (2 as i32) })) as u32);
        }
    }
    creq_index = ((lut_index).wrapping_mul((((2 as i32)) as u32)));
    { let __old = creq_index; let __nv = __old.wrapping_add(((((fps_index).wrapping_mul((((9 as i32)) as u32)))).wrapping_mul((((2 as i32)) as u32)))); creq_index = __nv; __nv };
    (qos_cfg).creq_lut = (*((*(perf)).creq_lut).wrapping_offset((creq_index) as isize));
    ds_index = ((lut_index).wrapping_mul((((2 as i32)) as u32)));
    { let __old = ds_index; let __nv = __old.wrapping_add(((((fps_index).wrapping_mul((((9 as i32)) as u32)))).wrapping_mul((((2 as i32)) as u32)))); ds_index = __nv; __nv };
    (qos_cfg).danger_lut = (((*((*(perf)).danger_lut).wrapping_offset((ds_index) as isize))) as u32);
    (qos_cfg).safe_lut = (((*((*(perf)).safe_lut).wrapping_offset((ds_index) as isize))) as u32);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[enc:%d wb:%d] fps:%d mode:%d type:%d luts[0x%x,0x%x 0x%llx]\n\0".as_ptr()) as *const u8), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), frame_rate, (((*(phys_enc)).in_clone_mode) as i32), usage_type, (qos_cfg).danger_lut, (qos_cfg).safe_lut, (qos_cfg).creq_lut);
        } else {
            (0 as i32);
        }
    }
    if (((*(hw_wb)).ops).setup_qos_lut).is_some() {
        ((((*(hw_wb)).ops).setup_qos_lut).unwrap_unchecked())(hw_wb, (((&raw mut (qos_cfg))) as *mut sde_hw_wb_qos_cfg));
    }
}

// source line 265
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_phys_setup_cdm(mut phys_enc: *mut sde_encoder_phys, mut fb: *mut drm_framebuffer, mut format: *const sde_format, mut wb_roi: *mut sde_rect) {
    let mut hw_cdm: *mut sde_hw_cdm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_cdm);
    let mut cdm_cfg: *mut sde_hw_cdm_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_cdm_cfg);
    let mut hw_pp: *mut sde_hw_pingpong = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_pingpong);
    let mut wb_enc: *mut sde_encoder_phys_wb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_wb);
    let mut ret: i32 = 0 as i32;
    let mut conn_state: *mut drm_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector_state);
    let mut usage_type: u32 = 0 as u32;
    let mut wcm_mode: u32 = 0 as u32;
    if (((!(!(phys_enc).is_null()))) || ((!(!(format).is_null())))) {
        return;
    }
    conn_state = (*((*(phys_enc)).connector)).state;
    usage_type = (((if ((!(conn_state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
(((((((conn_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((44 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    wcm_mode = (((if ((!(conn_state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
(((((((conn_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((48 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    wb_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_wb) };
    cdm_cfg = (((&raw mut (*(phys_enc)).cdm_cfg)) as *mut sde_hw_cdm_cfg);
    hw_pp = (*(phys_enc)).hw_pp;
    hw_cdm = (*(phys_enc)).hw_cdm;
    if (!(!(hw_cdm).is_null())) {
        return;
    }
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(format)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw const (*(format)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw const (*(format)).flag)) as *const u64)) as *const u64))) as i32) })) != 0)) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[enc:%d wb:%d] cdm_disable fmt:%x\n\0".as_ptr()) as *const u8), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((*(format)).base).pixel_format);
            } else {
                (0 as i32);
            }
        }
        if ((!(hw_cdm).is_null()) && ((((*(hw_cdm)).ops).disable).is_some())) {
            ((((*(hw_cdm)).ops).disable).unwrap_unchecked())(hw_cdm);
        }
        return;
    }
    memset(((cdm_cfg) as *mut core::ffi::c_void), (0 as i32), (48u64));
    if (!(!(wb_roi).is_null())) {
        return;
    }
    (*(cdm_cfg)).output_width = (((*(wb_roi)).w) as u32);
    (*(cdm_cfg)).output_height = (((*(wb_roi)).h) as u32);
    (*(cdm_cfg)).output_fmt = format;
    (*(cdm_cfg)).output_type = (((1 as i32)) as u32);
    (*(cdm_cfg)).output_bit_depth = (((if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(format)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw const (*(format)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw const (*(format)).flag)) as *const u64)) as *const u64))) as i32) })) != 0 { (1 as i32) } else { (0 as i32) })) as u32);
    match (((*((*(cdm_cfg)).output_fmt)).chroma_sample) as i128) {
        0 => '__kf_sw_1: {
            (*(cdm_cfg)).h_cdwn_type = (0 as u32);
            (*(cdm_cfg)).v_cdwn_type = (0 as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(cdm_cfg)).h_cdwn_type = (((3 as i32)) as u32);
            (*(cdm_cfg)).v_cdwn_type = (0 as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (*(cdm_cfg)).h_cdwn_type = (((3 as i32)) as u32);
            (*(cdm_cfg)).v_cdwn_type = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] unsupported chroma sampling type\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_setup_cdm\0".as_ptr()) as *const u8), (330 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
            (*(cdm_cfg)).h_cdwn_type = (0 as u32);
            (*(cdm_cfg)).v_cdwn_type = (0 as u32);
            break '__kf_sw_1;
        },
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[enc:%d wb:%d] cdm_enable:%d,%d,%X,%d,%d,%d,%d]\n\0".as_ptr()) as *const u8), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(cdm_cfg)).output_width, (*(cdm_cfg)).output_height, ((*((*(cdm_cfg)).output_fmt)).base).pixel_format, (*(cdm_cfg)).output_type, (*(cdm_cfg)).output_bit_depth, (*(cdm_cfg)).h_cdwn_type, (*(cdm_cfg)).v_cdwn_type);
        } else {
            (0 as i32);
        }
    }
    if ((!(hw_cdm).is_null()) && ((((*(hw_cdm)).ops).setup_csc_data).is_some())) {
        if ((((usage_type) == ((0 as u32)))) && (((wcm_mode) == ((((1 as i32)) as u32))))) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"WCM: setup WB CSC with rgb2yuv_bt2020l matrix\0".as_ptr()) as *const u8));
                } else {
                    (0 as i32);
                }
            }
            ret = ((((*(hw_cdm)).ops).setup_csc_data).unwrap_unchecked())(hw_cdm, (((&raw mut (sde_encoder_phys_wb_rgb2yuv_bt2020l))) as *mut sde_csc_cfg));
        } else {
            ret = ((((*(hw_cdm)).ops).setup_csc_data).unwrap_unchecked())(hw_cdm, (((&raw mut (sde_encoder_phys_wb_rgb2yuv_601l))) as *mut sde_csc_cfg));
        }
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] failed to setup CSC; ret:%d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_setup_cdm\0".as_ptr()) as *const u8), (352 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), ret) };
            return;
        }
    }
    if ((!(hw_cdm).is_null()) && ((((*(hw_cdm)).ops).setup_cdwn).is_some())) {
        ret = ((((*(hw_cdm)).ops).setup_cdwn).unwrap_unchecked())(hw_cdm, cdm_cfg);
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] failed to setup CDWN; ret:%d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_setup_cdm\0".as_ptr()) as *const u8), (361 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), ret) };
            return;
        }
    }
    if ((((!(hw_cdm).is_null()) && (!(hw_pp).is_null()))) && ((((*(hw_cdm)).ops).enable).is_some())) {
        (*(cdm_cfg)).pp_id = (((*(hw_pp)).idx) as i32);
        ret = ((((*(hw_cdm)).ops).enable).unwrap_unchecked())(hw_cdm, cdm_cfg);
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] failed to enable CDM; ret:%d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_setup_cdm\0".as_ptr()) as *const u8), (371 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), ret) };
            return;
        }
    }
}

// source line 377
unsafe extern "C" fn _sde_enc_phys_wb_get_out_resolution(mut crtc_state: *mut drm_crtc_state, mut conn_state: *mut drm_connector_state, mut out_width: *mut u32, mut out_height: *mut u32) {
    let mut cstate: *mut sde_crtc_state = { {
}
(((((((crtc_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    let mut sde_crtc: *mut sde_crtc = { {
}
((((((((*(crtc_state)).crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    let mut mode: *const drm_display_mode = (((((&raw mut (*(crtc_state)).mode)) as *mut drm_display_mode)) as *const drm_display_mode);
    let mut ds_res: sde_io_res = { let mut __init: sde_io_res = core::mem::zeroed();
__init.enabled = ((0 as i32)) != 0;
__init };
    let mut dnsc_blur_res: sde_io_res = { let mut __init: sde_io_res = core::mem::zeroed();
__init.enabled = ((0 as i32)) != 0;
__init };
    let mut ds_tap_pt: u32 = (((if ((!(cstate).is_null()) && (true)) { ((*((((&raw mut (*(cstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((21 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    let mut rotation_type: u32 = 0 as u32;
    sde_crtc_get_ds_io_res(crtc_state, (((&raw mut (ds_res))) as *mut sde_io_res));
    sde_connector_get_dnsc_blur_io_res(conn_state, (((&raw mut (dnsc_blur_res))) as *mut sde_io_res));
    sde_crtc_get_ai_scaler_io_res(crtc_state);
    rotation_type = (((if ((!(conn_state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
(((((((conn_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((45 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    if (dnsc_blur_res).enabled {
        (*(out_width)) = (dnsc_blur_res).dst_w;
        (*(out_height)) = (dnsc_blur_res).dst_h;
    } else {
        if (ds_res).enabled {
            if ((ds_tap_pt) == ((((1 as i32)) as u32))) {
                (*(out_width)) = (ds_res).dst_w;
                (*(out_height)) = (ds_res).dst_h;
            } else {
                if ((ds_tap_pt) == ((0 as u32))) {
                    (*(out_width)) = (ds_res).src_w;
                    (*(out_height)) = (ds_res).src_h;
                } else {
                    (*(out_width)) = (((*(mode)).hdisplay) as u32);
                    (*(out_height)) = (((*(mode)).vdisplay) as u32);
                }
            }
        } else {
            if ((*(sde_crtc)).ai_scaler_res).enabled {
                if ((ds_tap_pt) == ((((1 as i32)) as u32))) {
                    (*(out_width)) = ((*(sde_crtc)).ai_scaler_res).dst_w;
                    (*(out_height)) = ((*(sde_crtc)).ai_scaler_res).dst_h;
                } else {
                    if ((ds_tap_pt) == ((0 as u32))) {
                        (*(out_width)) = ((*(sde_crtc)).ai_scaler_res).src_w;
                        (*(out_height)) = ((*(sde_crtc)).ai_scaler_res).src_h;
                    } else {
                        (*(out_width)) = (((*(mode)).hdisplay) as u32);
                        (*(out_height)) = (((*(mode)).vdisplay) as u32);
                    }
                }
            } else {
                (*(out_width)) = (((*(mode)).hdisplay) as u32);
                (*(out_height)) = (((*(mode)).vdisplay) as u32);
            }
        }
    }
    if ((rotation_type) != ((0 as u32))) {
        let mut __tmp: u32 = (*(out_width));
        (*(out_width)) = (*(out_height));
        (*(out_height)) = __tmp;
    }
}

// source line 426
unsafe extern "C" fn _sde_encoder_phys_wb_get_pu_roi(mut cstate: *mut sde_crtc_state, mut c_conn_state: *mut sde_connector_state, mut ds_tap_pt: u32, mut pu_roi: *mut sde_rect) {
    if (((((!(!(cstate).is_null()))) || ((!(!(c_conn_state).is_null()))))) || ((!(!(pu_roi).is_null())))) {
        return;
    }
    if ((ds_tap_pt) == ((0 as u32))) {
        sde_kms_rect_merge_rectangles((((((&raw mut (*(cstate)).user_roi_list)) as *mut msm_roi_list)) as *const msm_roi_list), pu_roi);
    } else {
        sde_kms_rect_merge_rectangles((((((&raw mut (*(c_conn_state)).rois)) as *mut msm_roi_list)) as *const msm_roi_list), pu_roi);
    }
}

// source line 439
unsafe extern "C" fn _sde_encoder_phys_wb_setup_cdp(mut phys_enc: *mut sde_encoder_phys, mut wb_cfg: *mut sde_hw_wb_cfg) {
    let mut wb_enc: *mut sde_encoder_phys_wb = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_wb) };
    let mut hw_wb: *mut sde_hw_wb = (*(wb_enc)).hw_wb;
    let mut cdp_cfg: *mut sde_hw_wb_cdp_cfg = (((&raw mut (*(wb_enc)).cdp_cfg)) as *mut sde_hw_wb_cdp_cfg);
    let mut cdp_index: u32 = 0 as u32;
    if (!((((*(hw_wb)).ops).setup_cdp).is_some())) {
        return;
    }
    memset(((cdp_cfg) as *mut core::ffi::c_void), (0 as i32), (8u64));
    cdp_index = (((if ((((*(phys_enc)).in_clone_mode) as i32)) != 0 { (0 as i32) } else { (1 as i32) })) as u32);
    (*(cdp_cfg)).enable = ((*((((&raw mut ((*((*((*(phys_enc)).sde_kms)).catalog)).perf).cdp_cfg)) as *mut sde_perf_cdp_cfg)).wrapping_offset((cdp_index) as isize))).wr_enable;
    (*(cdp_cfg)).ubwc_meta_enable = (((((*(((*(wb_cfg)).dest).format)).fetch_mode) == ((((2 as i32)) as u32)))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(((*(wb_cfg)).dest).format)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw const (*(((*(wb_cfg)).dest).format)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw const (*(((*(wb_cfg)).dest).format)).flag)) as *const u64)) as *const u64))) as i32) })) != 0));
    (*(cdp_cfg)).tile_amortize_enable = (((((((*(((*(wb_cfg)).dest).format)).fetch_mode) == ((((2 as i32)) as u32)))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(((*(wb_cfg)).dest).format)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw const (*(((*(wb_cfg)).dest).format)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw const (*(((*(wb_cfg)).dest).format)).flag)) as *const u64)) as *const u64))) as i32) })) != 0))) || ((((((*(((*(wb_cfg)).dest).format)).fetch_mode) == ((((2 as i32)) as u32)))) && ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(((*(wb_cfg)).dest).format)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw const (*(((*(wb_cfg)).dest).format)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw const (*(((*(wb_cfg)).dest).format)).flag)) as *const u64)) as *const u64))) as i32) })) != 0))))));
    (*(cdp_cfg)).preload_ahead = (((1 as i32)) as u32);
    ((((*(hw_wb)).ops).setup_cdp).unwrap_unchecked())(hw_wb, cdp_cfg);
}

// source line 462
unsafe extern "C" fn _sde_encoder_phys_wb_setup_roi(mut phys_enc: *mut sde_encoder_phys, mut wb_cfg: *mut sde_hw_wb_cfg, mut out_width: u32, mut out_height: u32) {
    let mut wb_enc: *mut sde_encoder_phys_wb = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_wb) };
    let mut hw_wb: *mut sde_hw_wb = (*(wb_enc)).hw_wb;
    let mut crtc_state: *mut drm_crtc_state = (*((*(wb_enc)).crtc)).state;
    let mut cstate: *mut sde_crtc_state = { {
}
(((((((crtc_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    let mut pu_roi: sde_rect = { let mut __init: sde_rect = core::mem::zeroed();
__init.x = (0 as u16);
__init };
    let mut c_conn_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    let mut ds_tap_pt: u32 = (((if ((!(cstate).is_null()) && (true)) { ((*((((&raw mut (*(cstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((21 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    let mut crop_enabled: bool = ((0 as i32)) != 0;
    if (!((((*(hw_wb)).ops).setup_roi).is_some())) {
        return;
    }
    if (((((*(hw_wb)).ops).setup_crop).is_some()) && (((((*(phys_enc)).in_clone_mode) as i32)) != 0)) {
        c_conn_state = { {
}
((((((((*((*(phys_enc)).connector)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
        ((*(wb_cfg)).crop).x = ((*(wb_cfg)).roi).x;
        ((*(wb_cfg)).crop).y = ((*(wb_cfg)).roi).y;
        if (((((*(cstate)).user_roi_list).num_rects) != 0) || ((((*(c_conn_state)).rois).num_rects) != 0)) {
            _sde_encoder_phys_wb_get_pu_roi(cstate, c_conn_state, ds_tap_pt, (((&raw mut (pu_roi))) as *mut sde_rect));
            if ((((((((*(wb_cfg)).roi).w) as i32)) != ((((pu_roi).w) as i32)))) || (((((((*(wb_cfg)).roi).h) as i32)) != ((((pu_roi).h) as i32))))) {
                ((*(wb_cfg)).crop).x = ((((((((*(wb_cfg)).crop).x) as i32)).wrapping_sub((((pu_roi).x) as i32)))) as u16);
                ((*(wb_cfg)).crop).y = ((((((((*(wb_cfg)).crop).y) as i32)).wrapping_sub((((pu_roi).y) as i32)))) as u16);
                ((((*(hw_wb)).ops).setup_crop).unwrap_unchecked())(hw_wb, wb_cfg, ((1 as i32)) != 0);
                crop_enabled = ((1 as i32)) != 0;
            } else {
                ((((*(hw_wb)).ops).setup_crop).unwrap_unchecked())(hw_wb, wb_cfg, ((0 as i32)) != 0);
            }
            ((*(wb_cfg)).roi).x = (0 as u16);
            ((*(wb_cfg)).roi).y = (0 as u16);
        } else {
            if ((((((((((*(wb_cfg)).roi).w) as u32)) != (out_width))) || (((((((*(wb_cfg)).roi).h) as u32)) != (out_height))))) && ((!(((*(phys_enc)).quad_cwb_roi) != 0)))) {
                ((((*(hw_wb)).ops).setup_crop).unwrap_unchecked())(hw_wb, wb_cfg, ((1 as i32)) != 0);
                crop_enabled = ((1 as i32)) != 0;
            } else {
                ((((*(hw_wb)).ops).setup_crop).unwrap_unchecked())(hw_wb, wb_cfg, ((0 as i32)) != 0);
            }
        }
        if ((((((*(wb_cfg)).dest).width) < (out_width))) || (((((*(wb_cfg)).dest).height) < (out_height)))) {
            ((*(wb_cfg)).roi).x = (0 as u16);
            ((*(wb_cfg)).roi).y = (0 as u16);
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_phys_wb_setup_roi\0".as_ptr()) as *const u8), (515 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((((*(wb_cfg)).crop).x) as i32), ((((*(wb_cfg)).crop).y) as i32), (((pu_roi).x) as i32), (((pu_roi).y) as i32), (((pu_roi).w) as i32), (((pu_roi).h) as i32), ((((*(wb_cfg)).roi).x) as i32), ((((*(wb_cfg)).roi).y) as i32), ((((*(wb_cfg)).roi).w) as i32), ((((*(wb_cfg)).roi).h) as i32), ((crop_enabled) as i32), ds_tap_pt, (3235823343 as u32));
    }
    ((((*(hw_wb)).ops).setup_roi).unwrap_unchecked())(hw_wb, wb_cfg);
}

// source line 521
unsafe extern "C" fn _sde_encoder_phys_wb_setup_out_cfg(mut phys_enc: *mut sde_encoder_phys, mut wb_cfg: *mut sde_hw_wb_cfg) {
    let mut wb_enc: *mut sde_encoder_phys_wb = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_wb) };
    let mut hw_wb: *mut sde_hw_wb = (*(wb_enc)).hw_wb;
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[enc:%d wb:%d] [fb_offset:%8.8x,%8.8x,%8.8x,%8.8x], fb_sec:%d\n\0".as_ptr()) as *const u8), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*((((&raw mut ((*(wb_cfg)).dest).plane_addr)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut ((*(wb_cfg)).dest).plane_addr)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut ((*(wb_cfg)).dest).plane_addr)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut ((*(wb_cfg)).dest).plane_addr)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), (((*(wb_cfg)).is_secure) as i32));
        } else {
            (0 as i32);
        }
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[fb_stride:%8.8x,%8.8x,%8.8x,%8.8x]\n\0".as_ptr()) as *const u8), (*((((&raw mut ((*(wb_cfg)).dest).plane_pitch)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut ((*(wb_cfg)).dest).plane_pitch)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut ((*(wb_cfg)).dest).plane_pitch)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut ((*(wb_cfg)).dest).plane_pitch)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)));
        } else {
            (0 as i32);
        }
    }
    if (((*(hw_wb)).ops).setup_outformat).is_some() {
        ((((*(hw_wb)).ops).setup_outformat).unwrap_unchecked())(hw_wb, wb_cfg);
    }
    if (((*(hw_wb)).ops).setup_outaddress).is_some() {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_phys_wb_setup_out_cfg\0".as_ptr()) as *const u8), (545 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((*(wb_cfg)).dest).width, ((*(wb_cfg)).dest).height, (*((((&raw mut ((*(wb_cfg)).dest).plane_addr)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut ((*(wb_cfg)).dest).plane_size)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut ((*(wb_cfg)).dest).plane_addr)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut ((*(wb_cfg)).dest).plane_size)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut ((*(wb_cfg)).dest).plane_addr)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut ((*(wb_cfg)).dest).plane_size)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut ((*(wb_cfg)).dest).plane_addr)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), (*((((&raw mut ((*(wb_cfg)).dest).plane_size)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), ((((*(wb_cfg)).roi).x) as i32), ((((*(wb_cfg)).roi).y) as i32), ((((*(wb_cfg)).roi).w) as i32), ((((*(wb_cfg)).roi).h) as i32), (3235823343 as u32));
        ((((*(hw_wb)).ops).setup_outaddress).unwrap_unchecked())(hw_wb, wb_cfg);
    }
}

// source line 556
unsafe extern "C" fn sde_encoder_phys_wb_setup_fb(mut phys_enc: *mut sde_encoder_phys, mut fb: *mut drm_framebuffer, mut wb_roi: *mut sde_rect, mut out_width: u32, mut out_height: u32) {
    let mut wb_enc: *mut sde_encoder_phys_wb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_wb);
    let mut hw_wb: *mut sde_hw_wb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_wb);
    let mut wb_cfg: *mut sde_hw_wb_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_wb_cfg);
    let mut format: *const msm_format = (core::ptr::null_mut::<core::ffi::c_void>() as *const msm_format);
    let mut rotation_type: u32 = 0 as u32;
    let mut aspace: *mut msm_gem_address_space = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_address_space);
    let mut fb_mode: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    if (((((((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).sde_kms).is_null()))))) || ((!(!((*((*(phys_enc)).sde_kms)).catalog).is_null()))))) || ((!(!((*(phys_enc)).connector).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_wb_setup_fb\0".as_ptr()) as *const u8), (570 as i32)) };
        return;
    }
    wb_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_wb) };
    hw_wb = (*(wb_enc)).hw_wb;
    wb_cfg = (((&raw mut (*(wb_enc)).wb_cfg)) as *mut sde_hw_wb_cfg);
    memset(((wb_cfg) as *mut core::ffi::c_void), (0 as i32), (96u64));
    (*(wb_cfg)).intf_mode = (*(phys_enc)).intf_mode;
    fb_mode = (((if ((!((*((*(phys_enc)).connector)).state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
((((((((*((*(phys_enc)).connector)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((33 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    if (((*(phys_enc)).enable_state) == ((0 as u32))) {
        (*(wb_cfg)).is_secure = ((0 as i32)) != 0;
    } else {
        (*(wb_cfg)).is_secure = ((if ((fb_mode) == ((((1 as i32)) as u32))) { (1 as i32) } else { (0 as i32) })) != 0;
    }
    aspace = (if ((((*(wb_cfg)).is_secure) as i32)) != 0 { (*((((&raw mut (*(wb_enc)).aspace)) as *mut *mut msm_gem_address_space)).wrapping_offset(((1 as i32)) as isize)) } else { (*((((&raw mut (*(wb_enc)).aspace)) as *mut *mut msm_gem_address_space)).wrapping_offset(((0 as i32)) as isize)) });
    ret = msm_framebuffer_prepare(fb, aspace);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] prep fb failed; fb_sec:%d, ret:%d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_wb_setup_fb\0".as_ptr()) as *const u8), (594 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(wb_cfg)).is_secure) as i32), ret) };
        return;
    }
    (*(wb_enc)).wb_fb = fb;
    (*(wb_enc)).wb_aspace = aspace;
    drm_framebuffer_get(fb);
    format = msm_framebuffer_format(fb);
    if (!(!(format).is_null())) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[enc:%d wb:%d] invalid fb fmt\n\0".as_ptr()) as *const u8), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            } else {
                (0 as i32);
            }
        }
        return;
    }
    rotation_type = (((if ((!((*((*(phys_enc)).connector)).state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
((((((((*((*(phys_enc)).connector)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((45 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    (*(wb_cfg)).rotate_90 = ((rotation_type) != ((0 as u32)));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[enc:%d wb:%d] conn:%d rotation_type:%d format %4.4s and modifier 0x%llX\n\0".as_ptr()) as *const u8), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !((*(phys_enc)).connector).is_null() { ((*((*(phys_enc)).connector)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), rotation_type, (((((&raw const (*(format)).pixel_format)) as *const u32)) as *mut u8), (*(fb)).modifier);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_wb_setup_fb\0".as_ptr()) as *const u8), (618 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), rotation_type, out_width, out_height, (*(fb)).width, (*(fb)).height, (3235823343 as u32));
    ((*(wb_cfg)).dest).format = sde_get_sde_format_ext((*(format)).pixel_format, (*(fb)).modifier);
    if (!(!(((*(wb_cfg)).dest).format).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] failed to get format:%x\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_wb_setup_fb\0".as_ptr()) as *const u8), (624 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(format)).pixel_format) };
        return;
    }
    (*(wb_cfg)).roi = (*(wb_roi));
    ret = sde_format_populate_layout(aspace, fb, (((&raw mut (*(wb_cfg)).dest)) as *mut sde_hw_fmt_layout));
    if (ret) != 0 {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[enc:%d wb:%d] failed to populate layout; ret:%d\n\0".as_ptr()) as *const u8), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), ret);
            } else {
                (0 as i32);
            }
        }
        return;
    }
    ((*(wb_cfg)).dest).width = (*(fb)).width;
    ((*(wb_cfg)).dest).height = (*(fb)).height;
    ((*(wb_cfg)).dest).num_planes = (((*(((*(wb_cfg)).dest).format)).num_planes) as u32);
    if (((((*(((*(wb_cfg)).dest).format)).fetch_planes) == ((((1 as i32)) as u32)))) && ((((((*((((&raw const (*(((*(wb_cfg)).dest).format)).element)) as *const u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((1 as i32))))) {
        let mut __tmp: u32 = (*((((&raw mut ((*(wb_cfg)).dest).plane_addr)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
        (*((((&raw mut ((*(wb_cfg)).dest).plane_addr)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut ((*(wb_cfg)).dest).plane_addr)) as *mut u32)).wrapping_offset(((2 as i32)) as isize));
        (*((((&raw mut ((*(wb_cfg)).dest).plane_addr)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = __tmp;
    }
    _sde_encoder_phys_wb_setup_roi(phys_enc, wb_cfg, out_width, out_height);
    _sde_encoder_phys_wb_setup_cdp(phys_enc, wb_cfg);
    _sde_encoder_phys_wb_setup_out_cfg(phys_enc, wb_cfg);
}

// source line 651
#[inline(always)]
unsafe extern "C" fn _sde_encoder_is_single_lm_partial_update(mut wb_enc: *mut sde_encoder_phys_wb) -> bool {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut lr_only_pu: bool = ((0 as i32)) != 0;
    if (((((!(!(wb_enc).is_null()))) || ((!(!((*(wb_enc)).crtc).is_null()))))) || ((!(!((*((*(wb_enc)).crtc)).state).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid parameter(s)\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_is_single_lm_partial_update\0".as_ptr()) as *const u8), (658 as i32)) };
        return ((1 as i32)) != 0;
    }
    sde_crtc = { {
}
((((((((*(wb_enc)).crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    cstate = { {
}
((((((((*((*(wb_enc)).crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    if (((*(sde_crtc)).num_mixers) != ((((2 as i32)) as u32))) {
        return ((1 as i32)) != 0;
    }
    lr_only_pu = (((((!(sde_kms_rect_is_null((((((((((&raw mut (*(cstate)).lm_roi)) as *mut sde_rect)).wrapping_offset(((0 as i32)) as isize))) as *mut sde_rect)) as *const sde_rect))))) && ((((sde_kms_rect_is_null((((((((((&raw mut (*(cstate)).lm_roi)) as *mut sde_rect)).wrapping_offset(((1 as i32)) as isize))) as *mut sde_rect)) as *const sde_rect))) as i32)) != 0))) || ((((((sde_kms_rect_is_null((((((((((&raw mut (*(cstate)).lm_roi)) as *mut sde_rect)).wrapping_offset(((0 as i32)) as isize))) as *mut sde_rect)) as *const sde_rect))) as i32)) != 0) && ((!(sde_kms_rect_is_null((((((((((&raw mut (*(cstate)).lm_roi)) as *mut sde_rect)).wrapping_offset(((1 as i32)) as isize))) as *mut sde_rect)) as *const sde_rect))))))));
    return lr_only_pu;
}

// source line 680
unsafe extern "C" fn _sde_encoder_phys_wb_setup_cwb_source(mut phys_enc: *mut sde_encoder_phys, mut enable: bool) {
    let mut wb_enc: *mut sde_encoder_phys_wb = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_wb) };
    let mut hw_wb: *mut sde_hw_wb = (*(wb_enc)).hw_wb;
    let mut wb_cfg: *mut sde_hw_wb_cfg = (((&raw mut (*(wb_enc)).wb_cfg)) as *mut sde_hw_wb_cfg);
    let mut hw_ctl: *mut sde_hw_ctl = (*(phys_enc)).hw_ctl;
    let mut crtc: *mut sde_crtc = { {
}
((((((((*(wb_enc)).crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    let mut hw_pp: *mut sde_hw_pingpong = (*(phys_enc)).hw_pp;
    let mut hw_dnsc_blur: *mut sde_hw_dnsc_blur = (*(phys_enc)).hw_dnsc_blur;
    let mut need_merge: bool = ((0 as i32)) != 0;
    let mut i: i32 = (0 as i32);
    let mut num_mixers: i32 = (0 as i32);
    let mut num_wb: i32 = (1 as i32);
    if enable {
        need_merge = (!(_sde_encoder_is_single_lm_partial_update(wb_enc)));
        num_mixers = (((if (((need_merge) as i32)) != 0 { (*(crtc)).num_mixers } else { (((1 as i32)) as u32) })) as i32);
        if ((*(phys_enc)).quad_cwb_roi) != 0 {
            need_merge = ((1 as i32)) != 0;
            num_mixers = (2 as i32);
        }
    } else {
        need_merge = ((if (((*(crtc)).num_mixers) > ((((1 as i32)) as u32))) { (1 as i32) } else { (0 as i32) })) != 0;
        num_mixers = (((*(crtc)).num_mixers) as i32);
    }
    hw_ctl = ((*((((&raw mut (*(crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset(((0 as i32)) as isize))).hw_ctl;
    if ((((!(hw_ctl).is_null()) && ((((*(hw_ctl)).ops).setup_intf_cfg_v1).is_some()))) && (((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*(hw_wb)).caps)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((17 as i32)) as u64), (((((&raw const (*((*(hw_wb)).caps)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((17 as i32)) as u64), (((((&raw const (*((*(hw_wb)).caps)).features)) as *const u64)) as *const u64))) as i32) })) != 0) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*(hw_wb)).caps)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((18 as i32)) as u64), (((((&raw const (*((*(hw_wb)).caps)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((18 as i32)) as u64), (((((&raw const (*((*(hw_wb)).caps)).features)) as *const u64)) as *const u64))) as i32) })) != 0)))) {
        let mut intf_cfg: sde_hw_intf_cfg_v1 = { let mut __init: sde_hw_intf_cfg_v1 = core::mem::zeroed();
__init.intf_count = (0 as u32);
__init };
        (intf_cfg).wb_count = ((num_wb) as u32);
        (*((((&raw mut (intf_cfg).wb)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((*(hw_wb)).idx) as u32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_mixers))) { break '__kf_loop_1; }
                if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*(hw_wb)).caps)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((18 as i32)) as u64), (((((&raw const (*((*(hw_wb)).caps)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((18 as i32)) as u64), (((((&raw const (*((*(hw_wb)).caps)).features)) as *const u64)) as *const u64))) as i32) })) != 0 {
                    (*((((&raw mut (intf_cfg).cwb)) as *mut u32)).wrapping_offset(({ let __lp = ((&raw mut (intf_cfg).cwb_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (((*(hw_pp)).dcwb_idx).wrapping_add(((i) as u32)));
                } else {
                    (*((((&raw mut (intf_cfg).cwb)) as *mut u32)).wrapping_offset(({ let __lp = ((&raw mut (intf_cfg).cwb_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (((*(hw_pp)).idx).wrapping_add(((i) as u32)));
                }
            }
        }
        if ((((!((*(hw_pp)).merge_3d).is_null()) && ((((intf_cfg).merge_3d_count) < ((((2 as i32)) as u32)))))) && ((((need_merge) as i32)) != 0)) {
            (*((((&raw mut (intf_cfg).merge_3d)) as *mut u32)).wrapping_offset(({ let __lp = ((&raw mut (intf_cfg).merge_3d_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((*(hw_pp)).merge_3d)).idx;
        }
        if !(hw_dnsc_blur).is_null() {
            (*((((&raw mut (intf_cfg).dnsc_blur)) as *mut u32)).wrapping_offset(({ let __lp = ((&raw mut (intf_cfg).dnsc_blur_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(hw_dnsc_blur)).idx;
        }
        if (((*(hw_pp)).ops).setup_3d_mode).is_some() {
            ((((*(hw_pp)).ops).setup_3d_mode).unwrap_unchecked())(hw_pp, (((if (((((enable) as i32)) != 0) && ((((need_merge) as i32)) != 0)) { (2 as i32) } else { (0 as i32) })) as u32));
        }
        if (((((*(hw_wb)).ops).bind_pingpong_blk).is_some()) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*(hw_wb)).caps)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((17 as i32)) as u64), (((((&raw const (*((*(hw_wb)).caps)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((17 as i32)) as u64), (((((&raw const (*((*(hw_wb)).caps)).features)) as *const u64)) as *const u64))) as i32) })) != 0)) {
            ((((*(hw_wb)).ops).bind_pingpong_blk).unwrap_unchecked())(hw_wb, enable, (*(hw_pp)).idx);
        }
        if (((((*(hw_wb)).ops).bind_dcwb_pp_blk).is_some()) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*(hw_wb)).caps)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((18 as i32)) as u64), (((((&raw const (*((*(hw_wb)).caps)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((18 as i32)) as u64), (((((&raw const (*((*(hw_wb)).caps)).features)) as *const u64)) as *const u64))) as i32) })) != 0)) {
            ((((*(hw_wb)).ops).bind_dcwb_pp_blk).unwrap_unchecked())(hw_wb, enable, (*(hw_pp)).idx);
        }
        if (((((*(hw_wb)).ops).setup_crop).is_some()) && ((!(enable)))) {
            ((((*(hw_wb)).ops).setup_crop).unwrap_unchecked())(hw_wb, wb_cfg, ((0 as i32)) != 0);
        }
        if (((*(hw_ctl)).ops).update_intf_cfg).is_some() {
            ((((*(hw_ctl)).ops).update_intf_cfg).unwrap_unchecked())(hw_ctl, (((&raw mut (intf_cfg))) as *mut sde_hw_intf_cfg_v1), enable);
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[enc:%d wb:%d] in CWB/DCWB mode on CTL_%d PP-%d merge3d:%d\n\0".as_ptr()) as *const u8), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(hw_ctl)).idx).wrapping_sub((1 as i32))), (((*(hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))), (if !((*(hw_pp)).merge_3d).is_null() { (((*((*(hw_pp)).merge_3d)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }));
                } else {
                    (0 as i32);
                }
            }
        }
    } else {
        let mut intf_cfg: *mut sde_hw_intf_cfg = (((&raw mut (*(phys_enc)).intf_cfg)) as *mut sde_hw_intf_cfg);
        memset(((intf_cfg) as *mut core::ffi::c_void), (0 as i32), (20u64));
        (*(intf_cfg)).intf = (0 as u32);
        (*(intf_cfg)).wb = (((*(hw_wb)).idx) as u32);
        if ((!(hw_ctl).is_null()) && ((((*(hw_ctl)).ops).update_wb_cfg).is_some())) {
            ((((*(hw_ctl)).ops).update_wb_cfg).unwrap_unchecked())(hw_ctl, intf_cfg, enable);
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[enc:%d wb:%d] in CWB/DCWB mode adding WB for CTL_%d\n\0".as_ptr()) as *const u8), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(hw_ctl)).idx).wrapping_sub((1 as i32))));
                } else {
                    (0 as i32);
                }
            }
        }
    }
}

// source line 771
unsafe extern "C" fn _sde_encoder_phys_wb_setup_cwb(mut phys_enc: *mut sde_encoder_phys, mut enable: bool) {
    let mut wb_enc: *mut sde_encoder_phys_wb = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_wb) };
    let mut hw_wb: *mut sde_hw_wb = (*(wb_enc)).hw_wb;
    let mut hw_ctl: *mut sde_hw_ctl = (*(phys_enc)).hw_ctl;
    let mut crtc: *mut sde_crtc = { {
}
((((((((*(wb_enc)).crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    let mut hw_pp: *mut sde_hw_pingpong = (*(phys_enc)).hw_pp;
    {
    }
    if (!((*(phys_enc)).in_clone_mode)) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[enc:%d wb:%d] not in CWB mode. early return\n\0".as_ptr()) as *const u8), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            } else {
                (0 as i32);
            }
        }
        return;
    }
    if (((((((!(!(hw_pp).is_null()))) || ((!(!(hw_ctl).is_null()))))) || ((!(!(hw_wb).is_null()))))) || ((((*(hw_pp)).idx) >= ((((14 as i32)) as u32))))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] invalid hw resources - return\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_wb_setup_cwb\0".as_ptr()) as *const u8), (788 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return;
    }
    if (((*(crtc)).num_mixers) > ((((4 as i32)) as u32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] %d LM %d CWB case not supported\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_wb_setup_cwb\0".as_ptr()) as *const u8), (795 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(crtc)).num_mixers, (4 as i32)) };
        return;
    }
    _sde_encoder_phys_wb_setup_cwb_source(phys_enc, enable);
}

// source line 802
unsafe extern "C" fn _sde_encoder_phys_wb_setup_ctl(mut phys_enc: *mut sde_encoder_phys, mut format: *const sde_format) {
    let mut wb_enc: *mut sde_encoder_phys_wb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_wb);
    let mut hw_wb: *mut sde_hw_wb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_wb);
    let mut hw_cdm: *mut sde_hw_cdm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_cdm);
    let mut hw_dnsc_blur: *mut sde_hw_dnsc_blur = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_dnsc_blur);
    let mut ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    let mut num_wb: i32 = (1 as i32);
    let mut need_merge: bool = ((0 as i32)) != 0;
    if (!(!(phys_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_wb_setup_ctl\0".as_ptr()) as *const u8), (814 as i32)) };
        return;
    }
    wb_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_wb) };
    if (*(phys_enc)).in_clone_mode {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[enc:%d wb:%d] in CWB mode. early return\n\0".as_ptr()) as *const u8), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            } else {
                (0 as i32);
            }
        }
        return;
    }
    hw_wb = (*(wb_enc)).hw_wb;
    hw_cdm = (*(phys_enc)).hw_cdm;
    hw_dnsc_blur = (*(phys_enc)).hw_dnsc_blur;
    ctl = (*(phys_enc)).hw_ctl;
    need_merge = ((if ((*(phys_enc)).quad_cwb_roi) != 0 { (1 as i32) } else { (((!(_sde_encoder_is_single_lm_partial_update(wb_enc)))) as i32) })) != 0;
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*(ctl)).caps)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw const (*((*(ctl)).caps)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw const (*((*(ctl)).caps)).features)) as *const u64)) as *const u64))) as i32) })) != 0) && (((!((*(phys_enc)).hw_ctl).is_null()) && ((((*((*(phys_enc)).hw_ctl)).ops).setup_intf_cfg_v1).is_some())))) {
        let mut intf_cfg_v1: *mut sde_hw_intf_cfg_v1 = (((&raw mut (*(phys_enc)).intf_cfg_v1)) as *mut sde_hw_intf_cfg_v1);
        let mut hw_pp: *mut sde_hw_pingpong = (*(phys_enc)).hw_pp;
        let mut mode_3d: u32 = 0 as u32;
        memset(((intf_cfg_v1) as *mut core::ffi::c_void), (0 as i32), (104u64));
        mode_3d = sde_encoder_helper_get_3d_blend_mode(phys_enc);
        (*(intf_cfg_v1)).intf_count = (0 as u32);
        (*(intf_cfg_v1)).wb_count = ((num_wb) as u32);
        (*((((&raw mut (*(intf_cfg_v1)).wb)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((*(hw_wb)).idx) as u32);
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(format)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw const (*(format)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw const (*(format)).flag)) as *const u64)) as *const u64))) as i32) })) != 0 {
            (*(intf_cfg_v1)).cdm_count = ((num_wb) as u32);
            (*((((&raw mut (*(intf_cfg_v1)).cdm)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*(hw_cdm)).idx;
        }
        if !(hw_dnsc_blur).is_null() {
            (*(intf_cfg_v1)).dnsc_blur_count = ((num_wb) as u32);
            (*((((&raw mut (*(intf_cfg_v1)).dnsc_blur)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*(hw_dnsc_blur)).idx;
        }
        if (((((((((mode_3d) != 0) && ((((need_merge) as i32)) != 0))) && (!(hw_pp).is_null()))) && (!((*(hw_pp)).merge_3d).is_null()))) && ((((*(intf_cfg_v1)).merge_3d_count) < ((((2 as i32)) as u32))))) {
            (*((((&raw mut (*(intf_cfg_v1)).merge_3d)) as *mut u32)).wrapping_offset(({ let __lp = ((&raw mut (*(intf_cfg_v1)).merge_3d_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((*(hw_pp)).merge_3d)).idx;
        }
        if ((!(hw_pp).is_null()) && ((((*(hw_pp)).ops).setup_3d_mode).is_some())) {
            ((((*(hw_pp)).ops).setup_3d_mode).unwrap_unchecked())(hw_pp, (if (((need_merge) as i32)) != 0 { mode_3d } else { (0 as u32) }));
        }
        if ((!(hw_pp).is_null()) && ((((*(hw_wb)).ops).bind_pingpong_blk).is_some())) {
            ((((*(hw_wb)).ops).bind_pingpong_blk).unwrap_unchecked())(hw_wb, ((1 as i32)) != 0, (*(hw_pp)).idx);
        }
        ((((*((*(phys_enc)).hw_ctl)).ops).setup_intf_cfg_v1).unwrap_unchecked())((*(phys_enc)).hw_ctl, intf_cfg_v1);
    } else {
        if ((!((*(phys_enc)).hw_ctl).is_null()) && ((((*((*(phys_enc)).hw_ctl)).ops).setup_intf_cfg).is_some())) {
            let mut intf_cfg: *mut sde_hw_intf_cfg = (((&raw mut (*(phys_enc)).intf_cfg)) as *mut sde_hw_intf_cfg);
            memset(((intf_cfg) as *mut core::ffi::c_void), (0 as i32), (20u64));
            (*(intf_cfg)).intf = (0 as u32);
            (*(intf_cfg)).wb = (((*(hw_wb)).idx) as u32);
            (*(intf_cfg)).mode_3d = sde_encoder_helper_get_3d_blend_mode(phys_enc);
            ((((*((*(phys_enc)).hw_ctl)).ops).setup_intf_cfg).unwrap_unchecked())((*(phys_enc)).hw_ctl, intf_cfg);
        }
    }
}

// source line 880
unsafe extern "C" fn _sde_enc_phys_wb_detect_cwb(mut phys_enc: *mut sde_encoder_phys, mut crtc_state: *mut drm_crtc_state) {
    let mut wb_enc: *mut sde_encoder_phys_wb = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_wb) };
    let mut cstate: *mut sde_crtc_state = { {
}
(((((((crtc_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    let mut wb_cfg: *const sde_wb_cfg = (*((*(wb_enc)).hw_wb)).caps;
    let mut encoder_mask: u32 = (0 as u32);
    if ((((((*(wb_cfg)).features) & ((4096 as u64)))) != 0) || (((((*(wb_cfg)).features) & ((8192 as u64)))) != 0)) {
        encoder_mask = (*(crtc_state)).encoder_mask;
        { let __old = encoder_mask; let __nv = (__old & ((!(drm_encoder_mask((((*(phys_enc)).parent) as *const drm_encoder)))))); encoder_mask = __nv; __nv };
    }
    (*(cstate)).cwb_enc_mask = (if (encoder_mask) != 0 { drm_encoder_mask((((*(phys_enc)).parent) as *const drm_encoder)) } else { (0 as u32) });
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[enc:%d wb:%d] detect CWB - status:%d, phys state:%d in_clone_mode:%d\n\0".as_ptr()) as *const u8), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(cstate)).cwb_enc_mask, (*(phys_enc)).enable_state, (((*(phys_enc)).in_clone_mode) as i32));
        } else {
            (0 as i32);
        }
    }
}

// source line 901
unsafe extern "C" fn _sde_enc_phys_wb_validate_dnsc_blur_filter(mut filter_info: *mut sde_dnsc_blur_filter_info, mut src: u32, mut dst: u32) -> i32 {
    let mut dnsc_ratio: u32 = 0 as u32;
    if (((((!((src) != 0))) || ((!((dst) != 0))))) || (((src) < (dst)))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid dnsc_blur src:%u, dst:%u\n\0".as_ptr()) as *const u8), ((b"_sde_enc_phys_wb_validate_dnsc_blur_filter\0".as_ptr()) as *const u8), (907 as i32), src, dst) };
        return ((22 as i32)).wrapping_neg();
    }
    dnsc_ratio = { let __a: u32 = ((((src).wrapping_add(dst))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = dst; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    if ((((((((src) < ((*(filter_info)).src_min))) || (((src) > ((*(filter_info)).src_max))))) || (((dst) < ((*(filter_info)).dst_min))))) || (((dst) > ((*(filter_info)).dst_max)))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid dnsc_blur size, fil:%d, src/dst:%u/%u, [min/max-src:%u/%u, dst:%u/%u]\n\0".as_ptr()) as *const u8), ((b"_sde_enc_phys_wb_validate_dnsc_blur_filter\0".as_ptr()) as *const u8), (918 as i32), (*(filter_info)).filter, src, dst, (*(filter_info)).src_min, (*(filter_info)).src_max, (*(filter_info)).dst_min, (*(filter_info)).dst_max) };
        return ((22 as i32)).wrapping_neg();
    } else {
        if ((((dnsc_ratio) < ((*(filter_info)).min_ratio))) || (((dnsc_ratio) > ((*(filter_info)).max_ratio)))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid dnsc_blur ratio, fil:%d, src/dst:%u/%u, ratio:%u, ratio-min/max:%u/%u\n\0".as_ptr()) as *const u8), ((b"_sde_enc_phys_wb_validate_dnsc_blur_filter\0".as_ptr()) as *const u8), (925 as i32), (*(filter_info)).filter, src, dst, dnsc_ratio, (*(filter_info)).min_ratio, (*(filter_info)).max_ratio) };
            return ((22 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 932
unsafe extern "C" fn _sde_enc_phys_wb_validate_dnsc_blur_filters(mut crtc_state: *mut drm_crtc_state, mut conn_state: *mut drm_connector_state) -> i32 {
    let mut sde_conn_state: *mut sde_connector_state = { {
}
(((((((conn_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
    let mut filter_info: *mut sde_dnsc_blur_filter_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dnsc_blur_filter_info);
    let mut cfg: *mut sde_drm_dnsc_blur_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_drm_dnsc_blur_cfg);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut ret: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    sde_kms = sde_connector_get_kms((*(conn_state)).connector);
    if (!(!(sde_kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms\n\0".as_ptr()) as *const u8), ((b"_sde_enc_phys_wb_validate_dnsc_blur_filters\0".as_ptr()) as *const u8), (943 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_conn_state)).dnsc_blur_count))) { break '__kf_loop_1; }
            cfg = (((((((&raw mut (*(sde_conn_state)).dnsc_blur_cfg)) as *mut sde_drm_dnsc_blur_cfg)).wrapping_offset((i) as isize))) as *mut sde_drm_dnsc_blur_cfg);
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < ((*((*(sde_kms)).catalog)).dnsc_blur_filter_count))) { break '__kf_loop_2; }
                    filter_info = (((((*((*(sde_kms)).catalog)).dnsc_blur_filters).wrapping_offset((i) as isize))) as *mut sde_dnsc_blur_filter_info);
                    if (((*(cfg)).flags_h) == ((*(filter_info)).filter)) {
                        ret = _sde_enc_phys_wb_validate_dnsc_blur_filter(filter_info, (*(cfg)).src_width, (*(cfg)).dst_width);
                        if (ret) != 0 {
                            break '__kf_loop_2;
                        }
                    }
                    if (((*(cfg)).flags_v) == ((*(filter_info)).filter)) {
                        ret = _sde_enc_phys_wb_validate_dnsc_blur_filter(filter_info, (*(cfg)).src_height, (*(cfg)).dst_height);
                        if (ret) != 0 {
                            break '__kf_loop_2;
                        }
                    }
                }
            }
        }
    }
    return ret;
}

// source line 970
unsafe extern "C" fn _sde_enc_phys_wb_validate_dnsc_blur_ds(mut crtc_state: *mut drm_crtc_state, mut conn_state: *mut drm_connector_state, mut fmt: *const sde_format, mut wb_roi: *mut sde_rect) -> i32 {
    let mut cstate: *mut sde_crtc_state = { {
}
(((((((crtc_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    let mut mode: *const drm_display_mode = (((((&raw mut (*(crtc_state)).mode)) as *mut drm_display_mode)) as *const drm_display_mode);
    let mut ds_res: sde_io_res = { let mut __init: sde_io_res = core::mem::zeroed();
__init.enabled = ((0 as i32)) != 0;
__init };
    let mut dnsc_blur_res: sde_io_res = { let mut __init: sde_io_res = core::mem::zeroed();
__init.enabled = ((0 as i32)) != 0;
__init };
    let mut rotation_type: u32 = 0 as u32;
    let mut ds_tap_pt: u32 = (((if ((!(cstate).is_null()) && (true)) { ((*((((&raw mut (*(cstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((21 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    sde_crtc_get_ds_io_res(crtc_state, (((&raw mut (ds_res))) as *mut sde_io_res));
    sde_connector_get_dnsc_blur_io_res(conn_state, (((&raw mut (dnsc_blur_res))) as *mut sde_io_res));
    rotation_type = (((if ((!(conn_state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
(((((((conn_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((45 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    if ((((((rotation_type) == ((0 as u32)))) && ((((((!((ds_res).enabled))) && ((!((dnsc_blur_res).enabled))))) && ((!(((*(cstate)).cwb_enc_mask) != 0))))))) && (((((((((*(wb_roi)).w) as i32)) != 0) && ((((((*(wb_roi)).w) as i32)) != ((((*(mode)).hdisplay) as i32)))))) || (((((((*(wb_roi)).h) as i32)) != 0) && ((((((*(wb_roi)).h) as i32)) != ((((*(mode)).vdisplay) as i32))))))))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid wb-roi {%u,%u,%u,%u} mode:%ux%u\n\0".as_ptr()) as *const u8), ((b"_sde_enc_phys_wb_validate_dnsc_blur_ds\0".as_ptr()) as *const u8), (991 as i32), (((*(wb_roi)).x) as i32), (((*(wb_roi)).y) as i32), (((*(wb_roi)).w) as i32), (((*(wb_roi)).h) as i32), (((*(mode)).hdisplay) as i32), (((*(mode)).vdisplay) as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (!((dnsc_blur_res).enabled)) {
        return (0 as i32);
    }
    if (((((((((((!(((dnsc_blur_res).src_w) != 0))) || ((!(((dnsc_blur_res).src_h) != 0))))) || ((!(((dnsc_blur_res).dst_w) != 0))))) || ((!(((dnsc_blur_res).dst_h) != 0))))) || ((((dnsc_blur_res).src_w) < ((dnsc_blur_res).dst_w))))) || ((((dnsc_blur_res).src_h) < ((dnsc_blur_res).dst_h)))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid dnsc_blur cfg src:%ux%u dst:%ux%u\n\0".as_ptr()) as *const u8), ((b"_sde_enc_phys_wb_validate_dnsc_blur_ds\0".as_ptr()) as *const u8), (1004 as i32), (dnsc_blur_res).src_w, (dnsc_blur_res).src_h, (dnsc_blur_res).dst_w, (dnsc_blur_res).dst_h) };
        return ((22 as i32)).wrapping_neg();
    } else {
        if ((((((((ds_res).enabled) as i32)) != 0) && (((ds_tap_pt) == ((((1 as i32)) as u32)))))) && ((((((ds_res).dst_w) != ((dnsc_blur_res).src_w))) || ((((ds_res).dst_h) != ((dnsc_blur_res).src_h)))))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid DSPP OUT cfg: ds dst:%ux%u dnsc_blur src:%ux%u\n\0".as_ptr()) as *const u8), ((b"_sde_enc_phys_wb_validate_dnsc_blur_ds\0".as_ptr()) as *const u8), (1011 as i32), (ds_res).dst_w, (ds_res).dst_h, (dnsc_blur_res).src_w, (dnsc_blur_res).src_h) };
            return ((22 as i32)).wrapping_neg();
        } else {
            if ((((((((ds_res).enabled) as i32)) != 0) && (((ds_tap_pt) == ((0 as u32)))))) && ((((((ds_res).src_w) != ((dnsc_blur_res).src_w))) || ((((ds_res).src_h) != ((dnsc_blur_res).src_h)))))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid MIXER OUT cfg: ds src:%ux%u dnsc_blur src:%ux%u\n\0".as_ptr()) as *const u8), ((b"_sde_enc_phys_wb_validate_dnsc_blur_ds\0".as_ptr()) as *const u8), (1018 as i32), (ds_res).dst_w, (ds_res).dst_h, (dnsc_blur_res).src_w, (dnsc_blur_res).src_h) };
                return ((22 as i32)).wrapping_neg();
            } else {
                if (((*(cstate)).user_roi_list).num_rects) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]PU with dnsc_blur not supported\n\0".as_ptr()) as *const u8), ((b"_sde_enc_phys_wb_validate_dnsc_blur_ds\0".as_ptr()) as *const u8), (1021 as i32)) };
                    return ((22 as i32)).wrapping_neg();
                } else {
                    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0 {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]YUV output not supported with dnsc_blur\n\0".as_ptr()) as *const u8), ((b"_sde_enc_phys_wb_validate_dnsc_blur_ds\0".as_ptr()) as *const u8), (1024 as i32)) };
                        return ((22 as i32)).wrapping_neg();
                    } else {
                        if ((((rotation_type) != ((0 as u32)))) && (((((((((*(wb_roi)).w) as i32)) != 0) && ((((((*(wb_roi)).w) as u32)) != ((dnsc_blur_res).dst_h))))) || (((((((*(wb_roi)).h) as i32)) != 0) && ((((((*(wb_roi)).h) as u32)) != ((dnsc_blur_res).dst_w)))))))) {
                            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid WB ROI for dnsc and rotate, roi:{%d,%d,%d,%d}, dnsc dst:%ux%u\n\0".as_ptr()) as *const u8), ((b"_sde_enc_phys_wb_validate_dnsc_blur_ds\0".as_ptr()) as *const u8), (1031 as i32), (((*(wb_roi)).x) as i32), (((*(wb_roi)).y) as i32), (((*(wb_roi)).w) as i32), (((*(wb_roi)).h) as i32), (dnsc_blur_res).dst_w, (dnsc_blur_res).dst_h) };
                            return ((22 as i32)).wrapping_neg();
                        } else {
                            if ((((rotation_type) == ((0 as u32)))) && (((((((((*(wb_roi)).w) as i32)) != 0) && ((((((*(wb_roi)).w) as u32)) != ((dnsc_blur_res).dst_w))))) || (((((((*(wb_roi)).h) as i32)) != 0) && ((((((*(wb_roi)).h) as u32)) != ((dnsc_blur_res).dst_h)))))))) {
                                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid WB ROI with dnsc_blur, roi:{%d,%d,%d,%d}, dnsc_blur dst:%ux%u\n\0".as_ptr()) as *const u8), ((b"_sde_enc_phys_wb_validate_dnsc_blur_ds\0".as_ptr()) as *const u8), (1038 as i32), (((*(wb_roi)).x) as i32), (((*(wb_roi)).y) as i32), (((*(wb_roi)).w) as i32), (((*(wb_roi)).h) as i32), (dnsc_blur_res).dst_w, (dnsc_blur_res).dst_h) };
                                return ((22 as i32)).wrapping_neg();
                            }
                        }
                    }
                }
            }
        }
    }
    return _sde_enc_phys_wb_validate_dnsc_blur_filters(crtc_state, conn_state);
}

// source line 1045
unsafe extern "C" fn _sde_enc_phys_wb_validate_cwb(mut phys_enc: *mut sde_encoder_phys, mut crtc_state: *mut drm_crtc_state, mut conn_state: *mut drm_connector_state) -> i32 {
    let mut fb: *mut drm_framebuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_framebuffer);
    let mut cstate: *mut sde_crtc_state = { {
}
(((((((crtc_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    let mut c_conn_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    let mut wb_roi: sde_rect = { let mut __init: sde_rect = core::mem::zeroed();
__init.x = (0 as u16);
__init };
    let mut pu_roi: sde_rect = { let mut __init: sde_rect = core::mem::zeroed();
__init.x = (0 as u16);
__init };
    let mut out_width: u32 = (0 as u32);
    let mut out_height: u32 = (0 as u32);
    let mut ds_tap_pt: u32 = 0 as u32;
    let mut fmt: *const sde_format = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_format);
    let mut num_lm: i32 = 0 as i32;
    let mut prog_line: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    ds_tap_pt = (((if ((!(cstate).is_null()) && (true)) { ((*((((&raw mut (*(cstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((21 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    c_conn_state = { {
}
(((((((conn_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
    fb = sde_wb_connector_state_get_output_fb(conn_state);
    if (!(!(fb).is_null())) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"no output framebuffer\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        return (0 as i32);
    }
    num_lm = sde_crtc_get_num_datapath((*(crtc_state)).crtc, (*(conn_state)).connector, crtc_state);
    if ((num_lm) > ((4 as i32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]%d LM %d CWB case not supported\n\0".as_ptr()) as *const u8), ((b"_sde_enc_phys_wb_validate_cwb\0".as_ptr()) as *const u8), (1068 as i32), num_lm, (4 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    fmt = sde_get_sde_format_ext((*((*(fb)).format)).format, (*(fb)).modifier);
    if (!(!(fmt).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]unsupported output pixel format:%x\n\0".as_ptr()) as *const u8), ((b"_sde_enc_phys_wb_validate_cwb\0".as_ptr()) as *const u8), (1074 as i32), (*((*(fb)).format)).format) };
        return ((22 as i32)).wrapping_neg();
    }
    ret = sde_wb_connector_state_get_output_roi(conn_state, (((&raw mut (wb_roi))) as *mut sde_rect));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to get roi %d\n\0".as_ptr()) as *const u8), ((b"_sde_enc_phys_wb_validate_cwb\0".as_ptr()) as *const u8), (1080 as i32), ret) };
        return ret;
    }
    if (((!(((wb_roi).w) != 0))) || ((!(((wb_roi).h) != 0)))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]cwb roi is not set wxh:%dx%d\n\0".as_ptr()) as *const u8), ((b"_sde_enc_phys_wb_validate_cwb\0".as_ptr()) as *const u8), (1085 as i32), (((wb_roi).w) as i32), (((wb_roi).h) as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    prog_line = (((if ((!(conn_state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
(((((((conn_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((26 as i32)) as isize))).value } else { (0 as u64) })) as i32);
    if (prog_line) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]early fence not supported with CWB, prog_line:%d\n\0".as_ptr()) as *const u8), ((b"_sde_enc_phys_wb_validate_cwb\0".as_ptr()) as *const u8), (1091 as i32), prog_line) };
        return ((22 as i32)).wrapping_neg();
    }
    _sde_enc_phys_wb_get_out_resolution(crtc_state, conn_state, (((&raw mut (out_width))) as *mut u32), (((&raw mut (out_height))) as *mut u32));
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0) && ((((((((wb_roi).w) as u32)) != (out_width))) || ((((((wb_roi).h) as u32)) != (out_height)))))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid wb roi[%dx%d] out[%dx%d] fmt:%x\n\0".as_ptr()) as *const u8), ((b"_sde_enc_phys_wb_validate_cwb\0".as_ptr()) as *const u8), (1118 as i32), (((wb_roi).w) as i32), (((wb_roi).h) as i32), out_width, out_height, ((*(fmt)).base).pixel_format) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((wb_roi).w) as u32)) > (out_width))) || ((((((wb_roi).h) as u32)) > (out_height)))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid wb roi[%dx%d] out[%dx%d]\n\0".as_ptr()) as *const u8), ((b"_sde_enc_phys_wb_validate_cwb\0".as_ptr()) as *const u8), (1124 as i32), (((wb_roi).w) as i32), (((wb_roi).h) as i32), out_width, out_height) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((num_lm) == ((4 as i32)))) && ((!((((((((wb_roi).w) as u32)) == ({ let __a: u32 = out_width; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) && ((((((((((wb_roi).x) as u32)) == ({ let __a: u32 = out_width; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) || ((((((wb_roi).x) as u32)) == ({ let __a: u32 = out_width; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))))) || ((((((wb_roi).x) as i32)) == ((0 as i32))))))))))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid cwb roi for quad pipe[%d %d] out[%d]\0".as_ptr()) as *const u8), ((b"_sde_enc_phys_wb_validate_cwb\0".as_ptr()) as *const u8), (1131 as i32), (((wb_roi).x) as i32), (((wb_roi).w) as i32), out_width) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((*(fb)).width) == (out_width))) && ((((*(fb)).height) == (out_height))))) && ((((((((((((wb_roi).x) as i32)).wrapping_add((((wb_roi).w) as i32)))) as u32)) > ((*(fb)).width))) || ((((((((((wb_roi).y) as i32)).wrapping_add((((wb_roi).h) as i32)))) as u32)) > ((*(fb)).height)))))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid wb roi[%d,%d,%d,%d] fb[%dx%d] out[%dx%d]\n\0".as_ptr()) as *const u8), ((b"_sde_enc_phys_wb_validate_cwb\0".as_ptr()) as *const u8), (1145 as i32), (((wb_roi).x) as i32), (((wb_roi).y) as i32), (((wb_roi).w) as i32), (((wb_roi).h) as i32), (*(fb)).width, (*(fb)).height, out_width, out_height) };
        return ((22 as i32)).wrapping_neg();
    } else {
        if (((((((*(fb)).width) < (out_width))) || ((((*(fb)).height) < (out_height))))) && ((((((((wb_roi).w) as u32)) > ((*(fb)).width))) || ((((((wb_roi).h) as u32)) > ((*(fb)).height)))))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid wb roi[%d,%d,%d,%d] fb[%dx%d] out[%dx%d]\n\0".as_ptr()) as *const u8), ((b"_sde_enc_phys_wb_validate_cwb\0".as_ptr()) as *const u8), (1151 as i32), (((wb_roi).x) as i32), (((wb_roi).y) as i32), (((wb_roi).w) as i32), (((wb_roi).h) as i32), (*(fb)).width, (*(fb)).height, out_width, out_height) };
            return ((22 as i32)).wrapping_neg();
        }
    }
    if (((((*(cstate)).user_roi_list).num_rects) != 0) || ((((*(c_conn_state)).rois).num_rects) != 0)) {
        _sde_encoder_phys_wb_get_pu_roi(cstate, c_conn_state, ds_tap_pt, (((&raw mut (pu_roi))) as *mut sde_rect));
        if (((((((wb_roi).w) as i32)) > ((((pu_roi).w) as i32)))) || ((((((wb_roi).h) as i32)) > ((((pu_roi).h) as i32))))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid wb roi with pu [%dx%d vs %dx%d]\n\0".as_ptr()) as *const u8), ((b"_sde_enc_phys_wb_validate_cwb\0".as_ptr()) as *const u8), (1161 as i32), (((wb_roi).w) as i32), (((wb_roi).h) as i32), (((pu_roi).w) as i32), (((pu_roi).h) as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        if (((((((((((wb_roi).y) as i32)) < ((((pu_roi).y) as i32)))) || ((((((wb_roi).x) as i32)) < ((((pu_roi).x) as i32)))))) || ((((((((wb_roi).y) as i32)).wrapping_add((((wb_roi).h) as i32)))) > ((((((pu_roi).y) as i32)).wrapping_add((((pu_roi).h) as i32)))))))) || ((((((((wb_roi).x) as i32)).wrapping_add((((wb_roi).w) as i32)))) > ((((((pu_roi).x) as i32)).wrapping_add((((pu_roi).w) as i32))))))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid wb roi with pu [%dx%dx%dx%d vs %dx%dx%dx%d]\n\0".as_ptr()) as *const u8), ((b"_sde_enc_phys_wb_validate_cwb\0".as_ptr()) as *const u8), (1170 as i32), (((wb_roi).x) as i32), (((wb_roi).y) as i32), (((wb_roi).w) as i32), (((wb_roi).h) as i32), (((pu_roi).x) as i32), (((pu_roi).y) as i32), (((pu_roi).w) as i32), (((pu_roi).h) as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
    }
    return ret;
}

// source line 1178
unsafe extern "C" fn _sde_encoder_phys_wb_validate_rotation(mut phys_enc: *mut sde_encoder_phys, mut crtc_state: *mut drm_crtc_state, mut conn_state: *mut drm_connector_state) -> i32 {
    let mut rotation_type: u32 = 0 as u32;
    let mut ret: i32 = (0 as i32);
    let mut src_w: u32 = 0 as u32;
    let mut src_h: u32 = 0 as u32;
    let mut bytes_per_clk: u32 = 0 as u32;
    let mut wb_src: sde_rect = core::mem::zeroed::<sde_rect>();
    let mut wb_roi: sde_rect = { let mut __init: sde_rect = core::mem::zeroed();
__init.x = (0 as u16);
__init };
    let mut dnsc_res: sde_io_res = { let mut __init: sde_io_res = core::mem::zeroed();
__init.enabled = ((0 as i32)) != 0;
__init };
    let mut crtc_roi: *const sde_rect = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_rect);
    let mut mode: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
    let mut usage_type: u32 = 0 as u32;
    let mut wb_enc: *mut sde_encoder_phys_wb = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_wb) };
    rotation_type = (((if ((!(conn_state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
(((((((conn_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((45 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    if ((rotation_type) == ((0 as u32))) {
        return ret;
    }
    usage_type = (((if ((!(conn_state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
(((((((conn_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((44 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    if ((usage_type) != ((((3 as i32)) as u32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] invalid WB usage_ype:%d for rotation_type:%d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_wb_validate_rotation\0".as_ptr()) as *const u8), (1199 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), usage_type, rotation_type) };
        return ((22 as i32)).wrapping_neg();
    }
    bytes_per_clk = (((if ((!(conn_state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
(((((((conn_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((46 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    if (!((bytes_per_clk) != 0)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] WB output bytes per XO clock is must for rotation\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_wb_validate_rotation\0".as_ptr()) as *const u8), (1206 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return ((22 as i32)).wrapping_neg();
    }
    ret = sde_wb_connector_state_get_output_roi(conn_state, (((&raw mut (wb_roi))) as *mut sde_rect));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] failed to get WB output roi, ret:%d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_wb_validate_rotation\0".as_ptr()) as *const u8), (1213 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), ret) };
        return ret;
    }
    sde_crtc_get_crtc_roi(crtc_state, (((&raw mut (crtc_roi))) as *mut *const sde_rect));
    if (!(!(crtc_roi).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] could not get crtc roi\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_wb_validate_rotation\0".as_ptr()) as *const u8), (1220 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return ((22 as i32)).wrapping_neg();
    } else {
        if (!(sde_kms_rect_is_null(crtc_roi))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] not supporting pu scenario on wb\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_wb_validate_rotation\0".as_ptr()) as *const u8), (1224 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
            return ((22 as i32)).wrapping_neg();
        }
    }
    mode = (((&raw mut (*(crtc_state)).mode)) as *mut drm_display_mode);
    sde_crtc_get_resolution((*(crtc_state)).crtc, crtc_state, mode, (((&raw mut (src_w))) as *mut u32), (((&raw mut (src_h))) as *mut u32));
    if (((!((src_w) != 0))) || ((!((src_h) != 0)))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] invalid wb input dimensions src_w:%d src_h:%d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_wb_validate_rotation\0".as_ptr()) as *const u8), (1232 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), src_w, src_h) };
        return ((22 as i32)).wrapping_neg();
    }
    sde_connector_get_dnsc_blur_io_res(conn_state, (((&raw mut (dnsc_res))) as *mut sde_io_res));
    (wb_src).w = (((if ((((dnsc_res).enabled) as i32)) != 0 { (dnsc_res).dst_w } else { src_w })) as u16);
    (wb_src).h = (((if ((((dnsc_res).enabled) as i32)) != 0 { (dnsc_res).dst_h } else { src_h })) as u16);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[enc:%d wb:%d] wb_src=[%dx%d] dnsc_dst=[%dx%d] wb_roi=[%dx%d]\n\0".as_ptr()) as *const u8), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((wb_src).w) as i32), (((wb_src).h) as i32), (dnsc_res).dst_w, (dnsc_res).dst_h, (((wb_roi).w) as i32), (((wb_roi).h) as i32));
        } else {
            (0 as i32);
        }
    }
    if (((((((wb_src).w) as i32)) != ((((wb_roi).h) as i32)))) || ((((((wb_src).h) as i32)) != ((((wb_roi).w) as i32))))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] invalid dimension for rotation src:%dx%d vs out:%dx%d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_wb_validate_rotation\0".as_ptr()) as *const u8), (1247 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((wb_src).w) as i32), (((wb_src).h) as i32), (((wb_roi).w) as i32), (((wb_roi).h) as i32)) };
        return ((22 as i32)).wrapping_neg();
    } else {
        if ((({ let __a: i32 = (((wb_roi).x) as i32); let __b: i32 = (4 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) != 0) || (({ let __a: i32 = (((wb_roi).y) as i32); let __b: i32 = (4 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) != 0)) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] unaligned x,y offsets for rotation:%d x:%d y:%d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_wb_validate_rotation\0".as_ptr()) as *const u8), (1252 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), rotation_type, (((wb_roi).x) as i32), (((wb_roi).y) as i32)) };
            return ((22 as i32)).wrapping_neg();
        } else {
            if ((((rotation_type) == ((((2 as i32)) as u32)))) && (({ let __a: i32 = (((wb_roi).h) as i32); let __b: i32 = (4 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) != 0)) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] job1 rotation height:%d is not tile aligned\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_wb_validate_rotation\0".as_ptr()) as *const u8), (1256 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((wb_roi).h) as i32)) };
                return ((22 as i32)).wrapping_neg();
            } else {
                if (((((((wb_src).w) as i32)) > ((4096 as i32)))) || ((((((wb_src).h) as i32)) > ((4096 as i32))))) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] rotate limit exceeded srcw:[%d vs %d], srch:[%d vs %d]\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_wb_validate_rotation\0".as_ptr()) as *const u8), (1261 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((wb_src).w) as i32), (4096 as i32), (((wb_src).h) as i32), (4096 as i32)) };
                    return ((22 as i32)).wrapping_neg();
                }
            }
        }
    }
    return ret;
}

// source line 1268
unsafe extern "C" fn _sde_encoder_phys_wb_validate_output_fmt(mut phys_enc: *mut sde_encoder_phys, mut fb: *mut drm_framebuffer, mut rotation_type: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut wb_enc: *mut sde_encoder_phys_wb = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_wb) };
    let mut fmt: *const sde_format = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_format);
    let mut format_list: *const sde_format_extended = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_format_extended);
    let mut hw_wb: *mut sde_hw_wb = (*(wb_enc)).hw_wb;
    let mut wb_cfg: *const sde_wb_cfg = (*(hw_wb)).caps;
    let mut sde_kms: *mut sde_kms = (*(phys_enc)).sde_kms;
    fmt = sde_get_sde_format_ext((*((*(fb)).format)).format, (*(fb)).modifier);
    if (!(!(fmt).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] invalid output pixel format:0x%x mod:0x%llx\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_wb_validate_output_fmt\0".as_ptr()) as *const u8), (1283 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*((*(fb)).format)).format, (*(fb)).modifier) };
        return ((22 as i32)).wrapping_neg();
    }
    format_list = (if ((rotation_type) != ((0 as u32))) { (*(wb_cfg)).rot_format_list } else { (*(wb_cfg)).format_list });
    ret = sde_format_validate_fmt((((&raw mut (*(sde_kms)).base)) as *mut msm_kms), fmt, format_list);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] unsupport format for wb rotate:%d fmt:0x%x mod:0x%llx\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_wb_validate_output_fmt\0".as_ptr()) as *const u8), (1295 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), rotation_type, (*((*(fb)).format)).format, (*(fb)).modifier) };
        return ret;
    } else {
        if (((((*(fmt)).chroma_sample) == ((((1 as i32)) as u32)))) || ((((*(fmt)).chroma_sample) == ((((2 as i32)) as u32))))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] invalid chroma sample type in output format:%x\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_wb_validate_output_fmt\0".as_ptr()) as *const u8), (1299 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((*(fmt)).base).pixel_format) };
            return ((22 as i32)).wrapping_neg();
        } else {
            if (((((((*(fmt)).fetch_mode) == ((((2 as i32)) as u32)))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0))) && ((!(((((*(wb_cfg)).features) & ((128 as u64)))) != 0)))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] invalid output format:%x\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_wb_validate_output_fmt\0".as_ptr()) as *const u8), (1303 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((*(fmt)).base).pixel_format) };
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    return ret;
}

// source line 1316
unsafe extern "C" fn sde_encoder_phys_wb_atomic_check(mut phys_enc: *mut sde_encoder_phys, mut crtc_state: *mut drm_crtc_state, mut conn_state: *mut drm_connector_state) -> i32 {
    let mut wb_enc: *mut sde_encoder_phys_wb = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_wb) };
    let mut cstate: *mut sde_crtc_state = { {
}
(((((((crtc_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    let mut sde_conn_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    let mut hw_wb: *mut sde_hw_wb = (*(wb_enc)).hw_wb;
    let mut wb_cfg: *const sde_wb_cfg = (*(hw_wb)).caps;
    let mut fb: *mut drm_framebuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_framebuffer);
    let mut fmt: *const sde_format = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_format);
    let mut wb_roi: sde_rect = core::mem::zeroed::<sde_rect>();
    let mut out_width: u32 = (0 as u32);
    let mut out_height: u32 = (0 as u32);
    let mut mode: *const drm_display_mode = (((((&raw mut (*(crtc_state)).mode)) as *mut drm_display_mode)) as *const drm_display_mode);
    let mut rc: i32 = 0 as i32;
    let mut clone_mode_curr: bool = ((0 as i32)) != 0;
    let mut rotation_type: u32 = 0 as u32;
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[enc:%d wb:%d] atomic_check:\"%s\",%d,%d]\n\0".as_ptr()) as *const u8), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((&raw const (*(mode)).name)) as *const u8), (((*(mode)).hdisplay) as i32), (((*(mode)).vdisplay) as i32));
        } else {
            (0 as i32);
        }
    }
    if (((!(!(conn_state).is_null()))) || ((!(!((*(conn_state)).connector).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] invalid connector state\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_wb_atomic_check\0".as_ptr()) as *const u8), (1338 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return ((22 as i32)).wrapping_neg();
    } else {
        if (((*((*(conn_state)).connector)).status) != ((((1 as i32)) as u32))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] connector not connected; ret:%d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_wb_atomic_check\0".as_ptr()) as *const u8), (1342 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*((*(conn_state)).connector)).status) };
            return ((22 as i32)).wrapping_neg();
        }
    }
    sde_conn_state = { {
}
(((((((conn_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
    clone_mode_curr = (*(phys_enc)).in_clone_mode;
    _sde_enc_phys_wb_detect_cwb(phys_enc, crtc_state);
    if (((((clone_mode_curr) as i32)) != 0) && ((!(((*(cstate)).cwb_enc_mask) != 0)))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] WB commit before CWB disable\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_wb_atomic_check\0".as_ptr()) as *const u8), (1353 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return ((22 as i32)).wrapping_neg();
    }
    memset((((((&raw mut (wb_roi))) as *mut sde_rect)) as *mut core::ffi::c_void), (0 as i32), (8u64));
    rc = sde_wb_connector_state_get_output_roi(conn_state, (((&raw mut (wb_roi))) as *mut sde_rect));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] failed to get roi; ret:%d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_wb_atomic_check\0".as_ptr()) as *const u8), (1362 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), rc) };
        return rc;
    }
    fb = sde_wb_connector_state_get_output_fb(conn_state);
    if (!(!(fb).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] no out fb\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_wb_atomic_check\0".as_ptr()) as *const u8), (1369 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return ((22 as i32)).wrapping_neg();
    }
    rotation_type = (((if ((!(conn_state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
(((((((conn_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((45 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    fmt = sde_get_sde_format_ext((*((*(fb)).format)).format, (*(fb)).modifier);
    if (!(!(fmt).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] invalid output pixel format:0x%x mod:0x%llx\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_wb_atomic_check\0".as_ptr()) as *const u8), (1379 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*((*(fb)).format)).format, (*(fb)).modifier) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[enc:%d wb:%d] fb_id:%u, wxh:%ux%u, fb_fmt:%x,%llx, roi:{%d,%d,%d,%d}, rot:%u\n\0".as_ptr()) as *const u8), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((*(fb)).base).id, (*(fb)).width, (*(fb)).height, (*((*(fb)).format)).format, (*(fb)).modifier, (((wb_roi).x) as i32), (((wb_roi).y) as i32), (((wb_roi).w) as i32), (((wb_roi).h) as i32), rotation_type);
        } else {
            (0 as i32);
        }
    }
    rc = _sde_encoder_phys_wb_validate_output_fmt(phys_enc, fb, rotation_type);
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] output fmt failed fb:%u fmt:0x%x mod:0x%llx rot:%d\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_wb_atomic_check\0".as_ptr()) as *const u8), (1392 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((*(fb)).base).id, (*((*(fb)).format)).format, (*(fb)).modifier, rotation_type) };
        return rc;
    }
    if (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != ((((!((!(!((*(phys_enc)).hw_cdm).is_null()))))) as i32))) {
        drm_crtc_state::__bf_set_mode_changed(((crtc_state) as *mut drm_crtc_state), ((1 as i32)) != 0);
    }
    rc = _sde_enc_phys_wb_validate_dnsc_blur_ds(crtc_state, conn_state, fmt, (((&raw mut (wb_roi))) as *mut sde_rect));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] failed dnsc_blur/ds validation; ret:%d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_wb_atomic_check\0".as_ptr()) as *const u8), (1402 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), rc) };
        return rc;
    }
    if ((*(cstate)).cwb_enc_mask) != 0 {
        rc = _sde_enc_phys_wb_validate_cwb(phys_enc, crtc_state, conn_state);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] failed in cwb validation %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_wb_atomic_check\0".as_ptr()) as *const u8), (1411 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), rc) };
        }
        return rc;
    }
    if ((rotation_type) != ((0 as u32))) {
        rc = _sde_encoder_phys_wb_validate_rotation(phys_enc, crtc_state, conn_state);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] failed in WB rotation validation %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_wb_atomic_check\0".as_ptr()) as *const u8), (1420 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), rc) };
            return rc;
        }
    }
    _sde_enc_phys_wb_get_out_resolution(crtc_state, conn_state, (((&raw mut (out_width))) as *mut u32), (((&raw mut (out_height))) as *mut u32));
    if (((!(((wb_roi).w) != 0))) || ((!(((wb_roi).h) != 0)))) {
        (wb_roi).x = (0 as u16);
        (wb_roi).y = (0 as u16);
        (wb_roi).w = ((out_width) as u16);
        (wb_roi).h = ((out_height) as u16);
    }
    if (((((((((((wb_roi).x) as i32)).wrapping_add((((wb_roi).w) as i32)))) as u32)) > ((*(fb)).width))) || ((((((wb_roi).w) as u32)) > (out_width)))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] invalid roi x:%d, w:%d, fb_w:%d, mode_w:%d, out_w:%d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_wb_atomic_check\0".as_ptr()) as *const u8), (1436 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((wb_roi).x) as i32), (((wb_roi).w) as i32), (*(fb)).width, (((*(mode)).hdisplay) as i32), out_width) };
        return ((22 as i32)).wrapping_neg();
    } else {
        if (((((((((((wb_roi).y) as i32)).wrapping_add((((wb_roi).h) as i32)))) as u32)) > ((*(fb)).height))) || ((((((wb_roi).h) as u32)) > (out_height)))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] invalid roi y:%d, h:%d, fb_h:%d, mode_h%d, out_h:%d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_wb_atomic_check\0".as_ptr()) as *const u8), (1441 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((wb_roi).y) as i32), (((wb_roi).h) as i32), (*(fb)).height, (((*(mode)).vdisplay) as i32), out_height) };
            return ((22 as i32)).wrapping_neg();
        } else {
            if ((((rotation_type) == ((0 as u32)))) && (((((out_width) > ((((*(mode)).hdisplay) as u32)))) || (((out_height) > ((((*(mode)).vdisplay) as u32))))))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] invalid o w/h o_w:%d, mode_w:%d, o_h:%d, mode_h:%d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_wb_atomic_check\0".as_ptr()) as *const u8), (1446 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), out_width, (((*(mode)).hdisplay) as i32), out_height, (((*(mode)).vdisplay) as i32)) };
                return ((22 as i32)).wrapping_neg();
            } else {
                if (((((wb_roi).w) as u32)) > ((if (((((((*(fmt)).fetch_mode) == ((((2 as i32)) as u32)))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0))) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0)) { (*((*(wb_cfg)).sblk)).maxlinewidth } else { (*((*(wb_cfg)).sblk)).maxlinewidth_linear }))) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] invalid roi ubwc:%d, w:%d, maxlinewidth:%u\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_wb_atomic_check\0".as_ptr()) as *const u8), (1451 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((((((*(fmt)).fetch_mode) == ((((2 as i32)) as u32)))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0))) as i32), (((wb_roi).w) as i32), (if (((((((*(fmt)).fetch_mode) == ((((2 as i32)) as u32)))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0))) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0)) { (*((*(wb_cfg)).sblk)).maxlinewidth } else { (*((*(wb_cfg)).sblk)).maxlinewidth_linear })) };
                    return ((22 as i32)).wrapping_neg();
                }
            }
        }
    }
    return rc;
}

// source line 1458
unsafe extern "C" fn _sde_encoder_phys_wb_setup_sys_cache(mut phys_enc: *mut sde_encoder_phys, mut fb: *mut drm_framebuffer) {
    let mut wb_enc: *mut sde_encoder_phys_wb = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_wb) };
    let mut wb_dev: *mut sde_wb_device = (*(wb_enc)).wb_dev;
    let mut state: *mut drm_connector_state = (*((*(wb_dev)).connector)).state;
    let mut hw_wb: *mut sde_hw_wb = (*(wb_enc)).hw_wb;
    let mut sde_crtc: *mut sde_crtc = { {
}
((((((((*(wb_enc)).crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    let mut sc_cfg: *mut sde_sc_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_sc_cfg);
    let mut cfg: *mut sde_hw_wb_sc_cfg = (((&raw mut (*(wb_enc)).sc_cfg)) as *mut sde_hw_wb_sc_cfg);
    let mut cache_enable: u32 = 0 as u32;
    let mut cache_flag: u32 = 0 as u32;
    let mut cache_rd_type: u32 = 0 as u32;
    let mut cache_wr_type: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    if (!(!(fb).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid fb on wb %d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_wb_setup_sys_cache\0".as_ptr()) as *const u8), (1472 as i32), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return;
    }
    if (((!(!(hw_wb).is_null()))) || ((!((((*(hw_wb)).ops).setup_sys_cache).is_some())))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"unsupported ops: setup_sys_cache WB %d\n\0".as_ptr()) as *const u8), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            } else {
                (0 as i32);
            }
        }
        return;
    }
    if (*(phys_enc)).in_clone_mode {
        if ((((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(hw_wb)).catalog)).sde_sys_cache_type_map)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*((*(hw_wb)).catalog)).sde_sys_cache_type_map)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*((*(hw_wb)).catalog)).sde_sys_cache_type_map)) as *mut u64)) as *const u64))) as i32) })) != 0) && ((((*(cfg)).r#type) == ((0 as u32)))))) && ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(hw_wb)).catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((41 as i32)) as u64), (((((&raw mut (*((*(hw_wb)).catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((41 as i32)) as u64), (((((&raw mut (*((*(hw_wb)).catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
            cache_wr_type = (((1 as i32)) as u32);
            cache_rd_type = (((1 as i32)) as u32);
        } else {
            cache_wr_type = (0 as u32);
            cache_rd_type = (0 as u32);
            sde_core_perf_llcc_stale_frame((((&raw mut (*(sde_crtc)).base)) as *mut drm_crtc), cache_wr_type);
        }
    } else {
        cache_rd_type = (((2 as i32)) as u32);
        cache_wr_type = (((2 as i32)) as u32);
    }
    sc_cfg = (((((((&raw mut (*((*(hw_wb)).catalog)).sc_cfg)) as *mut sde_sc_cfg)).wrapping_offset((cache_wr_type) as isize))) as *mut sde_sc_cfg);
    if (!((((generic_test_bit(((cache_wr_type) as u64), (((((&raw mut (*((*(hw_wb)).catalog)).sde_sys_cache_type_map)) as *mut u64)) as *const u64))) as i32)) != 0)) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"sys cache type %d not enabled\n\0".as_ptr()) as *const u8), cache_wr_type);
            } else {
                (0 as i32);
            }
        }
        return;
    }
    cache_enable = (((if ((!(state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((42 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    if (((!((*(cfg)).wr_en))) && ((!((cache_enable) != 0)))) {
        return;
    }
    (*(cfg)).wr_en = (cache_enable) != 0;
    (*(cfg)).flags = (((3 as u64)) as u32);
    if (cache_enable) != 0 {
        (*(cfg)).wr_scid = (((*(sc_cfg)).llcc_scid) as u32);
        (*(cfg)).r#type = cache_wr_type;
        cache_flag = (((1 as i32)) as u32);
    } else {
        (*(cfg)).wr_scid = (0 as u32);
        (*(cfg)).r#type = (((3 as i32)) as u32);
        cache_flag = (0 as u32);
        cache_rd_type = (((3 as i32)) as u32);
        cache_wr_type = (((3 as i32)) as u32);
    }
    msm_framebuffer_set_cache_hint(fb, cache_flag, cache_rd_type, cache_wr_type);
    if (cache_enable) != 0 {
        (*((((&raw mut ((*(sde_crtc)).new_perf).llcc_active)) as *mut bool)).wrapping_offset((cache_wr_type) as isize)) = ((1 as i32)) != 0;
        (*((((&raw mut ((*(sde_crtc)).new_perf).llcc_active)) as *mut bool)).wrapping_offset((cache_rd_type) as isize)) = ((1 as i32)) != 0;
        sde_core_perf_crtc_update_llcc((*(wb_enc)).crtc);
    } else {
        if (!((*(phys_enc)).in_clone_mode)) {
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
                    (*((((&raw mut ((*(sde_crtc)).new_perf).llcc_active)) as *mut bool)).wrapping_offset((i) as isize)) = ((0 as i32)) != 0;
                }
            }
            sde_core_perf_crtc_update_llcc((*(wb_enc)).crtc);
        }
    }
    ((((*(hw_wb)).ops).setup_sys_cache).unwrap_unchecked())(hw_wb, cfg);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_phys_wb_setup_sys_cache\0".as_ptr()) as *const u8), (1547 as i32), ((-1i128) as i32), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(cfg)).wr_scid, (*(cfg)).flags, (*(cfg)).r#type, cache_enable, (((*(phys_enc)).in_clone_mode) as i32), cache_flag, cache_rd_type, cache_wr_type, ((*(fb)).base).id, (3235823343 as u32));
}

// source line 1550
unsafe extern "C" fn _sde_encoder_phys_wb_update_cwb_flush_helper(mut phys_enc: *mut sde_encoder_phys, mut enable: bool) {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut c_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    let mut hw_wb: *mut sde_hw_wb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_wb);
    let mut hw_ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    let mut hw_pp: *mut sde_hw_pingpong = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_pingpong);
    let mut wb_enc: *mut sde_encoder_phys_wb = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_wb) };
    let mut crtc_state: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut i: i32 = (0 as i32);
    let mut num_mixers: i32 = 0 as i32;
    let mut cwb_capture_mode: i32 = (0 as i32);
    let mut need_merge: bool = ((0 as i32)) != 0;
    let mut dspp_out: bool = ((0 as i32)) != 0;
    let mut cwb_idx: u32 = (0 as u32);
    let mut src_pp_idx: u32 = (0 as u32);
    let mut dcwb_idx: u32 = (0 as u32);
    let mut dither_sz: u64 = (0 as u64);
    let mut dither_cfg: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut src_pp_cwb_idx: u32 = (0 as u32);
    crtc = { {
}
((((((((*(wb_enc)).crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    hw_ctl = ((*((((&raw mut (*(crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset(((0 as i32)) as isize))).hw_ctl;
    hw_pp = (*(phys_enc)).hw_pp;
    hw_wb = (*(wb_enc)).hw_wb;
    if (((((!(!(hw_ctl).is_null()))) || ((!(!(hw_wb).is_null()))))) || ((!(!(hw_pp).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] HW resource not available for CWB\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_wb_update_cwb_flush_helper\0".as_ptr()) as *const u8), (1579 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return;
    }
    if enable {
        need_merge = (!(_sde_encoder_is_single_lm_partial_update(wb_enc)));
        num_mixers = (((if (((need_merge) as i32)) != 0 { (*(crtc)).num_mixers } else { (((1 as i32)) as u32) })) as i32);
        if ((*(phys_enc)).quad_cwb_roi) != 0 {
            need_merge = ((1 as i32)) != 0;
            num_mixers = (2 as i32);
        }
    } else {
        need_merge = ((if (((*(crtc)).num_mixers) > ((((1 as i32)) as u32))) { (1 as i32) } else { (0 as i32) })) != 0;
        num_mixers = (((*(crtc)).num_mixers) as i32);
    }
    crtc_state = { {
}
((((((((*((*(wb_enc)).crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    cwb_capture_mode = (((if ((!(crtc_state).is_null()) && (true)) { ((*((((&raw mut (*(crtc_state)).property_values)) as *mut msm_property_value)).wrapping_offset(((21 as i32)) as isize))).value } else { (0 as u64) })) as i32);
    dspp_out = ((cwb_capture_mode) == ((1 as i32)));
    cwb_idx = (*(hw_pp)).idx;
    src_pp_idx = (*(((*((((&raw mut (*(crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset(((0 as i32)) as isize))).hw_lm)).idx;
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*(hw_wb)).caps)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((19 as i32)) as u64), (((((&raw const (*((*(hw_wb)).caps)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((19 as i32)) as u64), (((((&raw const (*((*(hw_wb)).caps)).features)) as *const u64)) as *const u64))) as i32) })) != 0 {
        if (cwb_capture_mode) != 0 {
            c_conn = { {
}
((((((((*(phys_enc)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
            c_state = { {
}
((((((((*((*(phys_enc)).connector)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
            dither_cfg = msm_property_get_blob((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), (((&raw mut (*(c_state)).property_state)) as *mut msm_property_state), (((&raw mut (dither_sz))) as *mut u64), (((5 as i32)) as u32));
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"Read cwb dither setting from blob %pK\n\0".as_ptr()) as *const u8), dither_cfg);
                } else {
                    (0 as i32);
                }
            }
        } else {
            dither_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_mixers))) { break '__kf_loop_1; }
            src_pp_idx = ((src_pp_idx).wrapping_add(((i) as u32)));
            if ((*(phys_enc)).quad_cwb_roi) != 0 {
                match (((*(phys_enc)).quad_cwb_roi) as i128) {
                    3 => '__kf_sw_2: {
                        src_pp_cwb_idx = ((src_pp_idx).wrapping_add((((2 as i32)) as u32)));
                        break '__kf_sw_2;
                    },
                    2 => '__kf_sw_2: {
                        src_pp_cwb_idx = (({ let __a: u32 = src_pp_idx; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }).wrapping_add((((2 as i32)) as u32)));
                        break '__kf_sw_2;
                    },
                    _ => '__kf_sw_2: {
                        src_pp_cwb_idx = src_pp_idx;
                    },
                }
            }
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*(hw_wb)).caps)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((18 as i32)) as u64), (((((&raw const (*((*(hw_wb)).caps)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((18 as i32)) as u64), (((((&raw const (*((*(hw_wb)).caps)).features)) as *const u64)) as *const u64))) as i32) })) != 0 {
                dcwb_idx = (((*(hw_pp)).dcwb_idx).wrapping_add(((i) as u32)));
                if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*(hw_wb)).caps)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((19 as i32)) as u64), (((((&raw const (*((*(hw_wb)).caps)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((19 as i32)) as u64), (((((&raw const (*((*(hw_wb)).caps)).features)) as *const u64)) as *const u64))) as i32) })) != 0) && ((((*(hw_wb)).ops).program_cwb_dither_ctrl).is_some())) {
                    ((((*(hw_wb)).ops).program_cwb_dither_ctrl).unwrap_unchecked())(hw_wb, dcwb_idx, dither_cfg, dither_sz, enable);
                }
                if (((((*(hw_wb)).ops).program_dcwb_ctrl).is_some()) && (((*(phys_enc)).quad_cwb_roi) != 0)) {
                    ((((*(hw_wb)).ops).program_dcwb_ctrl).unwrap_unchecked())(hw_wb, dcwb_idx, src_pp_cwb_idx, cwb_capture_mode, enable);
                } else {
                    ((((*(hw_wb)).ops).program_dcwb_ctrl).unwrap_unchecked())(hw_wb, dcwb_idx, src_pp_idx, cwb_capture_mode, enable);
                }
                if (((*(hw_ctl)).ops).update_bitmask).is_some() {
                    ((((*(hw_ctl)).ops).update_bitmask).unwrap_unchecked())(hw_ctl, (((5 as i32)) as u32), dcwb_idx, ((1 as i32)) != 0);
                }
            } else {
                if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*(hw_wb)).caps)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((17 as i32)) as u64), (((((&raw const (*((*(hw_wb)).caps)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((17 as i32)) as u64), (((((&raw const (*((*(hw_wb)).caps)).features)) as *const u64)) as *const u64))) as i32) })) != 0 {
                    cwb_idx = (((*(hw_pp)).idx).wrapping_add(((i) as u32)));
                    if (((*(hw_wb)).ops).program_cwb_ctrl).is_some() {
                        ((((*(hw_wb)).ops).program_cwb_ctrl).unwrap_unchecked())(hw_wb, cwb_idx, src_pp_idx, dspp_out, enable);
                    }
                    if (((*(hw_ctl)).ops).update_bitmask).is_some() {
                        ((((*(hw_ctl)).ops).update_bitmask).unwrap_unchecked())(hw_ctl, (((5 as i32)) as u32), cwb_idx, ((1 as i32)) != 0);
                    }
                }
            }
        }
    }
    if (((((((((need_merge) as i32)) != 0) && ((((*(hw_ctl)).ops).update_bitmask).is_some()))) && (!(hw_pp).is_null()))) && (!((*(hw_pp)).merge_3d).is_null())) {
        ((((*(hw_ctl)).ops).update_bitmask).unwrap_unchecked())(hw_ctl, (((3 as i32)) as u32), (*((*(hw_pp)).merge_3d)).idx, ((1 as i32)) != 0);
    }
}

// source line 1672
unsafe extern "C" fn _sde_encoder_phys_wb_update_cwb_flush(mut phys_enc: *mut sde_encoder_phys, mut enable: bool) {
    let mut wb_enc: *mut sde_encoder_phys_wb = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_wb) };
    let mut hw_wb: *mut sde_hw_wb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_wb);
    let mut hw_ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    let mut hw_cdm: *mut sde_hw_cdm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_cdm);
    let mut hw_pp: *mut sde_hw_pingpong = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_pingpong);
    let mut hw_dnsc_blur: *mut sde_hw_dnsc_blur = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_dnsc_blur);
    let mut crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut crtc_state: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut cwb_capture_mode: i32 = (0 as i32);
    let mut cwb_idx: u32 = (0 as u32);
    let mut dcwb_idx: u32 = (0 as u32);
    let mut src_pp_idx: u32 = (0 as u32);
    let mut dspp_out: bool = ((0 as i32)) != 0;
    let mut need_merge: bool = ((0 as i32)) != 0;
    if (!((*(phys_enc)).in_clone_mode)) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc:%d, wb:%d - not in CWB mode. early return\n\0".as_ptr()) as *const u8), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            } else {
                (0 as i32);
            }
        }
        return;
    }
    crtc = { {
}
((((((((*(wb_enc)).crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    crtc_state = { {
}
((((((((*((*(wb_enc)).crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    cwb_capture_mode = (((if ((!(crtc_state).is_null()) && (true)) { ((*((((&raw mut (*(crtc_state)).property_values)) as *mut msm_property_value)).wrapping_offset(((21 as i32)) as isize))).value } else { (0 as u64) })) as i32);
    hw_pp = (*(phys_enc)).hw_pp;
    hw_wb = (*(wb_enc)).hw_wb;
    hw_cdm = (*(phys_enc)).hw_cdm;
    hw_dnsc_blur = (*(phys_enc)).hw_dnsc_blur;
    hw_ctl = ((*((((&raw mut (*(crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset(((0 as i32)) as isize))).hw_ctl;
    if (((((!(!(hw_ctl).is_null()))) || ((!(!(hw_wb).is_null()))))) || ((!(!(hw_pp).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] HW resource not available for CWB\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_wb_update_cwb_flush\0".as_ptr()) as *const u8), (1708 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return;
    }
    src_pp_idx = (*(((*((((&raw mut (*(crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset(((0 as i32)) as isize))).hw_lm)).idx;
    cwb_idx = (*(hw_pp)).idx;
    dspp_out = ((cwb_capture_mode) == ((1 as i32)));
    need_merge = ((if ((*(phys_enc)).quad_cwb_roi) != 0 { (1 as i32) } else { (((!(_sde_encoder_is_single_lm_partial_update(wb_enc)))) as i32) })) != 0;
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*(hw_wb)).caps)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((18 as i32)) as u64), (((((&raw const (*((*(hw_wb)).caps)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((18 as i32)) as u64), (((((&raw const (*((*(hw_wb)).caps)).features)) as *const u64)) as *const u64))) as i32) })) != 0 {
        dcwb_idx = (*(hw_pp)).dcwb_idx;
        if ((((dcwb_idx).wrapping_add((*(crtc)).num_mixers))) > ((((5 as i32)) as u32))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d, wb:%d] invalid DCWB config; dcwb=%d, num_lm=%d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_wb_update_cwb_flush\0".as_ptr()) as *const u8), (1723 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), dcwb_idx, (*(crtc)).num_mixers) };
            return;
        }
    } else {
        if ((((src_pp_idx) > ((((1 as i32)) as u32)))) || (((((cwb_idx).wrapping_add((*(crtc)).num_mixers))) > ((((7 as i32)) as u32))))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] invalid CWB onfig; pp_idx:%d, cwb:%d, num_lm%d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_wb_update_cwb_flush\0".as_ptr()) as *const u8), (1730 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), src_pp_idx, dcwb_idx, (*(crtc)).num_mixers) };
            return;
        }
    }
    if (((*(hw_ctl)).ops).update_bitmask).is_some() {
        ((((*(hw_ctl)).ops).update_bitmask).unwrap_unchecked())(hw_ctl, (0 as u32), (((*(hw_wb)).idx) as u32), ((1 as i32)) != 0);
    }
    if (((((*(hw_ctl)).ops).update_bitmask).is_some()) && (!(hw_cdm).is_null())) {
        ((((*(hw_ctl)).ops).update_bitmask).unwrap_unchecked())(hw_ctl, (((4 as i32)) as u32), (*(hw_cdm)).idx, ((1 as i32)) != 0);
    }
    if (((((*(hw_ctl)).ops).update_dnsc_blur_bitmask).is_some()) && (!(hw_dnsc_blur).is_null())) {
        ((((*(hw_ctl)).ops).update_dnsc_blur_bitmask).unwrap_unchecked())(hw_ctl, (*(hw_dnsc_blur)).idx, ((1 as i32)) != 0);
    }
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*(hw_wb)).caps)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((17 as i32)) as u64), (((((&raw const (*((*(hw_wb)).caps)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((17 as i32)) as u64), (((((&raw const (*((*(hw_wb)).caps)).features)) as *const u64)) as *const u64))) as i32) })) != 0) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*(hw_wb)).caps)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((18 as i32)) as u64), (((((&raw const (*((*(hw_wb)).caps)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((18 as i32)) as u64), (((((&raw const (*((*(hw_wb)).caps)).features)) as *const u64)) as *const u64))) as i32) })) != 0)) {
        _sde_encoder_phys_wb_update_cwb_flush_helper(phys_enc, enable);
    } else {
        ((((*((*(phys_enc)).hw_mdptop)).ops).set_cwb_ppb_cntl).unwrap_unchecked())((*(phys_enc)).hw_mdptop, need_merge, dspp_out);
    }
}

// source line 1757
unsafe extern "C" fn _sde_encoder_phys_wb_update_flush(mut phys_enc: *mut sde_encoder_phys) {
    let mut wb_enc: *mut sde_encoder_phys_wb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_wb);
    let mut hw_wb: *mut sde_hw_wb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_wb);
    let mut hw_ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    let mut hw_cdm: *mut sde_hw_cdm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_cdm);
    let mut hw_pp: *mut sde_hw_pingpong = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_pingpong);
    let mut hw_dnsc_blur: *mut sde_hw_dnsc_blur = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_dnsc_blur);
    let mut pending_flush: sde_ctl_flush_cfg = { let mut __init: sde_ctl_flush_cfg = core::mem::zeroed();
__init.pending_flush_mask = (0 as u32);
__init };
    if (!(!(phys_enc).is_null())) {
        return;
    }
    wb_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_wb) };
    hw_wb = (*(wb_enc)).hw_wb;
    hw_cdm = (*(phys_enc)).hw_cdm;
    hw_pp = (*(phys_enc)).hw_pp;
    hw_ctl = (*(phys_enc)).hw_ctl;
    hw_dnsc_blur = (*(phys_enc)).hw_dnsc_blur;
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[enc:%d wb:%d]\n\0".as_ptr()) as *const u8), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        } else {
            (0 as i32);
        }
    }
    if (*(phys_enc)).in_clone_mode {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[enc:%d wb:%d] in CWB mode. early return\n\0".as_ptr()) as *const u8), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            } else {
                (0 as i32);
            }
        }
        return;
    }
    if (!(!(hw_ctl).is_null())) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[enc:%d wb:%d] invalid ctl\n\0".as_ptr()) as *const u8), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            } else {
                (0 as i32);
            }
        }
        return;
    }
    if (((*(hw_ctl)).ops).update_bitmask).is_some() {
        ((((*(hw_ctl)).ops).update_bitmask).unwrap_unchecked())(hw_ctl, (0 as u32), (((*(hw_wb)).idx) as u32), ((1 as i32)) != 0);
    }
    if (((((*(hw_ctl)).ops).update_bitmask).is_some()) && (!(hw_cdm).is_null())) {
        ((((*(hw_ctl)).ops).update_bitmask).unwrap_unchecked())(hw_ctl, (((4 as i32)) as u32), (*(hw_cdm)).idx, ((1 as i32)) != 0);
    }
    if (((((((*(hw_ctl)).ops).update_bitmask).is_some()) && (!(hw_pp).is_null()))) && (!((*(hw_pp)).merge_3d).is_null())) {
        ((((*(hw_ctl)).ops).update_bitmask).unwrap_unchecked())(hw_ctl, (((3 as i32)) as u32), (*((*(hw_pp)).merge_3d)).idx, ((1 as i32)) != 0);
    }
    if (((((*(hw_ctl)).ops).update_dnsc_blur_bitmask).is_some()) && (!(hw_dnsc_blur).is_null())) {
        ((((*(hw_ctl)).ops).update_dnsc_blur_bitmask).unwrap_unchecked())(hw_ctl, (*(hw_dnsc_blur)).idx, ((1 as i32)) != 0);
    }
    if (((*(hw_ctl)).ops).get_pending_flush).is_some() {
        ((((*(hw_ctl)).ops).get_pending_flush).unwrap_unchecked())(hw_ctl, (((&raw mut (pending_flush))) as *mut sde_ctl_flush_cfg));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[enc:%d wb:%d] Pending flush mask for CTL_%d is 0x%x\n\0".as_ptr()) as *const u8), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(hw_ctl)).idx).wrapping_sub((1 as i32))), (pending_flush).pending_flush_mask);
        } else {
            (0 as i32);
        }
    }
}

// source line 1810
unsafe extern "C" fn _sde_encoder_phys_wb_setup_dnsc_blur(mut phys_enc: *mut sde_encoder_phys) {
    let mut wb_enc: *mut sde_encoder_phys_wb = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_wb) };
    let mut wb_dev: *mut sde_wb_device = (*(wb_enc)).wb_dev;
    let mut sde_kms: *mut sde_kms = (*(phys_enc)).sde_kms;
    let mut hw_dnsc_blur: *mut sde_hw_dnsc_blur = (*(phys_enc)).hw_dnsc_blur;
    let mut hw_pp: *mut sde_hw_pingpong = (*(phys_enc)).hw_pp;
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut sde_conn_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    let mut cfg: *mut sde_drm_dnsc_blur_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_drm_dnsc_blur_cfg);
    let mut i: i32 = 0 as i32;
    let mut enable: bool = false;
    if (((!(((*((*(sde_kms)).catalog)).dnsc_blur_count) != 0))) || ((!(!(hw_pp).is_null())))) {
        return;
    }
    sde_conn = { {
}
((((((((*(wb_dev)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    sde_conn_state = { {
}
((((((((*((*(wb_dev)).connector)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
    if ((((*(sde_conn_state)).dnsc_blur_count) != 0) && ((((!(!(hw_dnsc_blur).is_null()))) || ((!((((*(hw_dnsc_blur)).ops).setup_dnsc_blur).is_some())))))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] invalid config - dnsc_blur block not reserved\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_wb_setup_dnsc_blur\0".as_ptr()) as *const u8), (1832 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return;
    }
    (*(sde_conn_state)).dnsc_blur_lut = (((((1 as i32)) as u32)).wrapping_sub((*(sde_conn_state)).dnsc_blur_lut));
    if ((!(hw_dnsc_blur).is_null()) && ((!(((*(sde_conn_state)).dnsc_blur_count) != 0)))) {
        ((((*(hw_dnsc_blur)).ops).setup_dnsc_blur).unwrap_unchecked())(hw_dnsc_blur, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_drm_dnsc_blur_cfg), (0 as u32));
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_phys_wb_setup_dnsc_blur\0".as_ptr()) as *const u8), (1845 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (13107 as i32), (3235823343 as u32));
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_conn_state)).dnsc_blur_count))) { break '__kf_loop_1; }
            cfg = (((((((&raw mut (*(sde_conn_state)).dnsc_blur_cfg)) as *mut sde_drm_dnsc_blur_cfg)).wrapping_offset((i) as isize))) as *mut sde_drm_dnsc_blur_cfg);
            enable = ((((*(cfg)).flags) & ((((1 as i32)) as u64)))) != 0;
            ((((*(hw_dnsc_blur)).ops).setup_dnsc_blur).unwrap_unchecked())(hw_dnsc_blur, cfg, (*(sde_conn_state)).dnsc_blur_lut);
            if (((*(hw_dnsc_blur)).ops).setup_dither).is_some() {
                ((((*(hw_dnsc_blur)).ops).setup_dither).unwrap_unchecked())(hw_dnsc_blur, cfg);
            }
            if (((*(hw_dnsc_blur)).ops).bind_pingpong_blk).is_some() {
                ((((*(hw_dnsc_blur)).ops).bind_pingpong_blk).unwrap_unchecked())(hw_dnsc_blur, enable, (*(hw_pp)).idx, (*(phys_enc)).in_clone_mode);
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_phys_wb_setup_dnsc_blur\0".as_ptr()) as *const u8), (1865 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(sde_conn_state)).dnsc_blur_count, (*(cfg)).flags, (*(cfg)).flags_h, (*(cfg)).flags_v, (*(cfg)).src_width, (*(cfg)).src_height, (*(cfg)).dst_width, (*(cfg)).dst_height, (*(sde_conn_state)).dnsc_blur_lut, (3235823343 as u32));
        }
    }
}

// source line 1869
unsafe extern "C" fn _sde_encoder_phys_wb_setup_prog_line(mut phys_enc: *mut sde_encoder_phys) {
    let mut wb_enc: *mut sde_encoder_phys_wb = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_wb) };
    let mut wb_dev: *mut sde_wb_device = (*(wb_enc)).wb_dev;
    let mut state: *mut drm_connector_state = (*((*(wb_dev)).connector)).state;
    let mut hw_wb: *mut sde_hw_wb = (*(wb_enc)).hw_wb;
    let mut prog_line: u32 = 0 as u32;
    if ((((((*(phys_enc)).in_clone_mode) as i32)) != 0) || ((!((((*(hw_wb)).ops).set_prog_line_count).is_some())))) {
        return;
    }
    prog_line = (((if ((!(state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((26 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    if (((*(wb_enc)).prog_line) != (prog_line)) {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_phys_wb_setup_prog_line\0".as_ptr()) as *const u8), (1882 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(wb_enc)).prog_line, prog_line, (3235823343 as u32));
        (*(wb_enc)).prog_line = prog_line;
        ((((*(hw_wb)).ops).set_prog_line_count).unwrap_unchecked())(hw_wb, prog_line);
    }
}

// source line 1892
unsafe extern "C" fn sde_encoder_phys_wb_setup(mut phys_enc: *mut sde_encoder_phys) {
    let mut wb_enc: *mut sde_encoder_phys_wb = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_wb) };
    let mut mode: drm_display_mode = (*(phys_enc)).cached_mode;
    let mut conn_state: *mut drm_connector_state = (*((*(phys_enc)).connector)).state;
    let mut crtc_state: *mut drm_crtc_state = (*((*(wb_enc)).crtc)).state;
    let mut fb: *mut drm_framebuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_framebuffer);
    let mut wb_roi: *mut sde_rect = (((&raw mut (*(wb_enc)).wb_roi)) as *mut sde_rect);
    let mut out_width: u32 = (0 as u32);
    let mut out_height: u32 = (0 as u32);
    let mut num_lm: u32 = 0 as u32;
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[enc:%d wb:%d] mode_set:\"%s\",%d,%d]\n\0".as_ptr()) as *const u8), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((&raw mut (mode).name)) as *mut u8), (((mode).hdisplay) as i32), (((mode).vdisplay) as i32));
        } else {
            (0 as i32);
        }
    }
    memset(((wb_roi) as *mut core::ffi::c_void), (0 as i32), (8u64));
    (*(wb_enc)).wb_fb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_framebuffer);
    (*(wb_enc)).wb_aspace = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_address_space);
    if (((*(phys_enc)).enable_state) == ((0 as u32))) {
        fb = (*(wb_enc)).fb_disable;
        (*(wb_roi)).w = (0 as u16);
        (*(wb_roi)).h = (0 as u16);
    } else {
        fb = sde_wb_get_output_fb((*(wb_enc)).wb_dev);
        sde_wb_get_output_roi((*(wb_enc)).wb_dev, wb_roi);
    }
    if (!(!(fb).is_null())) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[enc:%d wb:%d] no out fb\n\0".as_ptr()) as *const u8), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            } else {
                (0 as i32);
            }
        }
        return;
    }
    num_lm = ((sde_crtc_get_num_datapath((*(crtc_state)).crtc, (*(conn_state)).connector, crtc_state)) as u32);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[fb_id:%u][fb:%u,%u]\n\0".as_ptr()) as *const u8), ((*(fb)).base).id, (*(fb)).width, (*(fb)).height);
        } else {
            (0 as i32);
        }
    }
    _sde_enc_phys_wb_get_out_resolution(crtc_state, conn_state, (((&raw mut (out_width))) as *mut u32), (((&raw mut (out_height))) as *mut u32));
    if (((((((*(wb_roi)).w) as i32)) == ((0 as i32)))) || ((((((*(wb_roi)).h) as i32)) == ((0 as i32))))) {
        (*(wb_roi)).x = (0 as u16);
        (*(wb_roi)).y = (0 as u16);
        (*(wb_roi)).w = ((out_width) as u16);
        (*(wb_roi)).h = ((out_height) as u16);
    }
    (*(phys_enc)).quad_cwb_roi = (0 as u32);
    if ((num_lm) == ((((4 as i32)) as u32))) {
        if (((((((*(wb_roi)).x) as u32)) == ({ let __a: u32 = out_width; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) && ((((((*(wb_roi)).w) as u32)) == ({ let __a: u32 = out_width; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })))) {
            (*(phys_enc)).quad_cwb_roi = (((3 as i32)) as u32);
        } else {
            if (((((((*(wb_roi)).x) as u32)) == ({ let __a: u32 = out_width; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) && ((((((*(wb_roi)).w) as u32)) == ({ let __a: u32 = out_width; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })))) {
                (*(phys_enc)).quad_cwb_roi = (((2 as i32)) as u32);
            } else {
                if (((((((*(wb_roi)).x) as i32)) == ((0 as i32)))) && ((((((*(wb_roi)).w) as u32)) == ({ let __a: u32 = out_width; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })))) {
                    (*(phys_enc)).quad_cwb_roi = (((1 as i32)) as u32);
                }
            }
        }
    }
    (*(wb_enc)).wb_fmt = sde_get_sde_format_ext((*((*(fb)).format)).format, (*(fb)).modifier);
    if (!(!((*(wb_enc)).wb_fmt).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] unsupported output pixel format:%d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_wb_setup\0".as_ptr()) as *const u8), (1952 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*((*(fb)).format)).format) };
        return;
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[enc:%d enc:%d] fb_id:%u, wxh:%ux%u, fb_fmt:%x,%llx, roi:{%d,%d,%d,%d}\n\0".as_ptr()) as *const u8), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((*(fb)).base).id, (*(fb)).width, (*(fb)).height, (*((*(fb)).format)).format, (*(fb)).modifier, (((*(wb_roi)).x) as i32), (((*(wb_roi)).y) as i32), (((*(wb_roi)).w) as i32), (((*(wb_roi)).h) as i32));
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_wb_setup\0".as_ptr()) as *const u8), (1962 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(wb_roi)).x) as i32), (((*(wb_roi)).y) as i32), (((*(wb_roi)).w) as i32), (((*(wb_roi)).h) as i32), out_width, out_height, (*(fb)).width, (*(fb)).height, (((mode).hdisplay) as i32), (((mode).vdisplay) as i32), (*((*((*((*(phys_enc)).parent)).dev)).primary)).index, (3235823343 as u32));
    sde_encoder_phys_wb_set_ot_limit(phys_enc);
    sde_encoder_phys_wb_set_qos_remap(phys_enc);
    sde_encoder_phys_wb_set_qos(phys_enc);
    sde_encoder_phys_setup_cdm(phys_enc, fb, (*(wb_enc)).wb_fmt, wb_roi);
    if _sde_encoder_is_single_lm_partial_update(wb_enc) {
        _sde_encoder_phys_wb_setup_cwb(phys_enc, ((0 as i32)) != 0);
    }
    sde_encoder_phys_wb_setup_fb(phys_enc, fb, wb_roi, out_width, out_height);
    _sde_encoder_phys_wb_setup_ctl(phys_enc, (*(wb_enc)).wb_fmt);
    _sde_encoder_phys_wb_setup_sys_cache(phys_enc, fb);
    _sde_encoder_phys_wb_setup_cwb(phys_enc, ((1 as i32)) != 0);
    _sde_encoder_phys_wb_setup_prog_line(phys_enc);
    _sde_encoder_phys_wb_setup_dnsc_blur(phys_enc);
}

// source line 1991
unsafe extern "C" fn sde_encoder_phys_wb_ctl_start_irq(mut arg: *mut core::ffi::c_void, mut irq_idx: i32) {
    let mut wb_enc: *mut sde_encoder_phys_wb = ((arg) as *mut sde_encoder_phys_wb);
    let mut phys_enc: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    let mut hw_wb: *mut sde_hw_wb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_wb);
    let mut line_cnt: u32 = (0 as u32);
    let mut frame_count: u32 = (0 as u32);
    if (!(!(wb_enc).is_null())) {
        return;
    }
    trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"ctl_start_irq\0".as_ptr()) as *const u8), (0 as i32));
    phys_enc = (((&raw mut (*(wb_enc)).base)) as *mut sde_encoder_phys);
    if atomic_add_unless((((&raw mut (*(phys_enc)).pending_ctl_start_cnt)) as *mut atomic_t), ((1 as i32)).wrapping_neg(), (0 as i32)) {
        __wake_up((((&raw mut (*(phys_enc)).pending_kickoff_wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
    hw_wb = (*(wb_enc)).hw_wb;
    if (((*(hw_wb)).ops).get_line_count).is_some() {
        line_cnt = ((((*(hw_wb)).ops).get_line_count).unwrap_unchecked())(hw_wb);
    }
    if (((*(hw_wb)).ops).get_frame_count).is_some() {
        frame_count = ((((*(hw_wb)).ops).get_frame_count).unwrap_unchecked())(hw_wb);
    }
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"ctl_start_irq\0".as_ptr()) as *const u8), (0 as i32));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_wb_ctl_start_irq\0".as_ptr()) as *const u8), (2015 as i32), (2 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), line_cnt, frame_count, (*((*((*((*(phys_enc)).parent)).dev)).primary)).index, (3235823343 as u32));
}

// source line 2018
unsafe extern "C" fn _sde_encoder_phys_wb_frame_done_helper(mut arg: *mut core::ffi::c_void, mut frame_error: bool) {
    let mut wb_enc: *mut sde_encoder_phys_wb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_wb);
    let mut phys_enc: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    let mut scc_status: sde_cesta_scc_status = core::mem::zeroed::<sde_cesta_scc_status>();
    let mut cesta_client: *mut sde_cesta_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cesta_client);
    let mut event: u32 = 0 as u32;
    let mut ubwc_error: u32 = 0 as u32;
    let mut frame_count: u32 = 0 as u32;
    '__lbl_end: {
        wb_enc = ((arg) as *mut sde_encoder_phys_wb);
        phys_enc = (((&raw mut (*(wb_enc)).base)) as *mut sde_encoder_phys);
        scc_status = { let mut __init: sde_cesta_scc_status = core::mem::zeroed();
__init.frame_region = (0 as u32);
__init };
        cesta_client = sde_encoder_get_cesta_client((*(phys_enc)).parent);
        event = (((if (((frame_error) as i32)) != 0 { (2 as u64) } else { (0 as u64) })) as u32);
        ubwc_error = (0 as u32);
        frame_count = (0 as u32);
        if (((((*(phys_enc)).enable_state) == ((0 as u32)))) && ((!((*(phys_enc)).in_clone_mode)))) {
            break '__lbl_end;
        }
        if (((((*(phys_enc)).parent_ops).handle_frame_done).is_some()) && ((((atomic_add_unless((((&raw mut (*(phys_enc)).pending_kickoff_cnt)) as *mut atomic_t), ((1 as i32)).wrapping_neg(), (0 as i32))) as i32)) != 0)) {
            { let __old = event; let __nv = (__old | ((((1 as u64)) as u32))); event = __nv; __nv };
            if (((!(((*(wb_enc)).prog_line) != 0))) || (((((*(wb_enc)).prog_line) != 0) && (((atomic_read((((((&raw mut (*(phys_enc)).pending_kickoff_cnt)) as *mut atomic_t)) as *const atomic_t))) < (atomic_read((((((&raw mut (*(phys_enc)).pending_retire_fence_cnt)) as *mut atomic_t)) as *const atomic_t)))))))) {
                atomic_add_unless((((&raw mut (*(phys_enc)).pending_retire_fence_cnt)) as *mut atomic_t), ((1 as i32)).wrapping_neg(), (0 as i32));
                { let __old = event; let __nv = (__old | ((((16 as u64)) as u32))); event = __nv; __nv };
            }
            if (*(phys_enc)).in_clone_mode {
                { let __old = event; let __nv = (__old | ((((48 as u64)) as u32))); event = __nv; __nv };
            } else {
                { let __old = event; let __nv = (__old | ((((8 as u64)) as u32))); event = __nv; __nv };
            }
            ((((*(phys_enc)).parent_ops).handle_frame_done).unwrap_unchecked())((*(phys_enc)).parent, phys_enc, event);
        }
        if (((!((*(phys_enc)).in_clone_mode))) && ((((*(phys_enc)).parent_ops).handle_vblank_virt).is_some())) {
            ((((*(phys_enc)).parent_ops).handle_vblank_virt).unwrap_unchecked())((*(phys_enc)).parent, phys_enc);
        }
        if (((*((*(wb_enc)).hw_wb)).ops).get_frame_count).is_some() {
            frame_count = ((((*((*(wb_enc)).hw_wb)).ops).get_frame_count).unwrap_unchecked())((*(wb_enc)).hw_wb);
        }
    } // label: end
    if (((((((frame_error) as i32)) != 0) && ((((*((*(wb_enc)).hw_wb)).ops).get_ubwc_error).is_some()))) && ((((*((*(wb_enc)).hw_wb)).ops).clear_ubwc_error).is_some())) {
        ((((*((*(wb_enc)).hw_wb)).ops).get_ubwc_error).unwrap_unchecked())((*(wb_enc)).hw_wb);
        ((((*((*(wb_enc)).hw_wb)).ops).clear_ubwc_error).unwrap_unchecked())((*(wb_enc)).hw_wb);
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_phys_wb_frame_done_helper\0".as_ptr()) as *const u8), (2070 as i32), (2 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(phys_enc)).in_clone_mode) as i32), (*(phys_enc)).enable_state, event, atomic_read((((((&raw mut (*(phys_enc)).pending_kickoff_cnt)) as *mut atomic_t)) as *const atomic_t)), atomic_read((((((&raw mut (*(phys_enc)).pending_retire_fence_cnt)) as *mut atomic_t)) as *const atomic_t)), ubwc_error, ((frame_error) as i32), frame_count, (*((*((*((*(phys_enc)).parent)).dev)).primary)).index, (3235823343 as u32));
    if !(cesta_client).is_null() {
        sde_cesta_get_status(cesta_client, (((&raw mut (scc_status))) as *mut sde_cesta_scc_status));
    }
    __wake_up((((&raw mut (*(phys_enc)).pending_kickoff_wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 2082
unsafe extern "C" fn sde_encoder_phys_cwb_ovflow(mut arg: *mut core::ffi::c_void, mut irq_idx: i32) {
    _sde_encoder_phys_wb_frame_done_helper(arg, ((1 as i32)) != 0);
}

// source line 2092
unsafe extern "C" fn sde_encoder_phys_wb_done_irq(mut arg: *mut core::ffi::c_void, mut irq_idx: i32) {
    trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"wb_done_irq\0".as_ptr()) as *const u8), (0 as i32));
    _sde_encoder_phys_wb_frame_done_helper(arg, ((0 as i32)) != 0);
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"wb_done_irq\0".as_ptr()) as *const u8), (0 as i32));
}

// source line 2099
unsafe extern "C" fn sde_encoder_phys_wb_lineptr_irq(mut arg: *mut core::ffi::c_void, mut irq_idx: i32) {
    let mut wb_enc: *mut sde_encoder_phys_wb = ((arg) as *mut sde_encoder_phys_wb);
    let mut phys_enc: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    let mut hw_wb: *mut sde_hw_wb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_wb);
    let mut event: u32 = (0 as u32);
    let mut line_cnt: u32 = (0 as u32);
    if (((!(!(wb_enc).is_null()))) || ((!(((*(wb_enc)).prog_line) != 0)))) {
        return;
    }
    trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"wb_lineptr_irq\0".as_ptr()) as *const u8), (0 as i32));
    phys_enc = (((&raw mut (*(wb_enc)).base)) as *mut sde_encoder_phys);
    if (((((*(phys_enc)).parent_ops).handle_frame_done).is_some()) && ((((atomic_add_unless((((&raw mut (*(phys_enc)).pending_retire_fence_cnt)) as *mut atomic_t), ((1 as i32)).wrapping_neg(), (0 as i32))) as i32)) != 0)) {
        event = (((16 as u64)) as u32);
        ((((*(phys_enc)).parent_ops).handle_frame_done).unwrap_unchecked())((*(phys_enc)).parent, phys_enc, event);
    }
    hw_wb = (*(wb_enc)).hw_wb;
    if (((*(hw_wb)).ops).get_line_count).is_some() {
        line_cnt = ((((*(hw_wb)).ops).get_line_count).unwrap_unchecked())(hw_wb);
    }
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"wb_lineptr_irq\0".as_ptr()) as *const u8), (0 as i32));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_wb_lineptr_irq\0".as_ptr()) as *const u8), (2122 as i32), (2 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), event, (*(wb_enc)).prog_line, line_cnt, (3235823343 as u32));
}

// source line 2130
unsafe extern "C" fn sde_encoder_phys_wb_irq_ctrl(mut phys: *mut sde_encoder_phys, mut enable: bool) {
    let mut wb_enc: *mut sde_encoder_phys_wb = { {
}
(((((((phys) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_wb) };
    let mut wb_cfg: *const sde_wb_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_wb_cfg);
    let mut index: i32 = (0 as i32);
    let mut pp: i32 = (0 as i32);
    let mut max_num_of_irqs: u32 = (0 as u32);
    let mut irq_table: *const u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u32);
    if (!(!(wb_enc).is_null())) {
        return;
    }
    pp = (((((*((*(phys)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32)))) as i32);
    if ((((pp).wrapping_add((2 as i32)))) >= ((14 as i32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] invalid pp:%d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_wb_irq_ctrl\0".as_ptr()) as *const u8), (2144 as i32), (if !((*(phys)).parent).is_null() { ((*((*(phys)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), pp) };
        return;
    }
    wb_cfg = (*((*(wb_enc)).hw_wb)).caps;
    if ((((*(wb_cfg)).features) & ((8192 as u64)))) != 0 {
        max_num_of_irqs = (((1 as i32)) as u32);
        irq_table = (((&raw const (dcwb_irq_tbl))) as *const u32);
    } else {
        if ((((*(wb_cfg)).features) & ((4096 as u64)))) != 0 {
            max_num_of_irqs = (((2 as i32)) as u32);
            irq_table = (((&raw const (cwb_irq_tbl))) as *const u32);
        } else {
            max_num_of_irqs = (0 as u32);
            irq_table = (core::ptr::null_mut::<core::ffi::c_void>() as *const u32);
        }
    }
    if (((((enable) as i32)) != 0) && (((atomic_inc_return((((&raw mut (*(phys)).wbirq_refcount)) as *mut atomic_t))) == ((1 as i32))))) {
        sde_encoder_helper_register_irq(phys, (((10 as i32)) as u32));
        sde_encoder_helper_register_irq(phys, (((6 as i32)) as u32));
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(wb_cfg)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((20 as i32)) as u64), (((((&raw const (*(wb_cfg)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((20 as i32)) as u64), (((((&raw const (*(wb_cfg)).features)) as *const u64)) as *const u64))) as i32) })) != 0 {
            sde_encoder_helper_register_irq(phys, (((19 as i32)) as u32));
        }
        {
            index = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
                if !(((((index) as u32)) < (max_num_of_irqs))) { break '__kf_loop_1; }
                if (((*(irq_table).wrapping_offset((((index).wrapping_add(pp))) as isize))) != ((0 as u32))) {
                    sde_encoder_helper_register_irq(phys, (*(irq_table).wrapping_offset((((index).wrapping_add(pp))) as isize)));
                }
            }
        }
    } else {
        if (((!(enable))) && (((atomic_dec_return((((&raw mut (*(phys)).wbirq_refcount)) as *mut atomic_t))) == ((0 as i32))))) {
            sde_encoder_helper_unregister_irq(phys, (((10 as i32)) as u32));
            sde_encoder_helper_unregister_irq(phys, (((6 as i32)) as u32));
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(wb_cfg)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((20 as i32)) as u64), (((((&raw const (*(wb_cfg)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((20 as i32)) as u64), (((((&raw const (*(wb_cfg)).features)) as *const u64)) as *const u64))) as i32) })) != 0 {
                sde_encoder_helper_unregister_irq(phys, (((19 as i32)) as u32));
            }
            {
                index = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
                    if !(((((index) as u32)) < (max_num_of_irqs))) { break '__kf_loop_2; }
                    if (((*(irq_table).wrapping_offset((((index).wrapping_add(pp))) as isize))) != ((0 as u32))) {
                        sde_encoder_helper_unregister_irq(phys, (*(irq_table).wrapping_offset((((index).wrapping_add(pp))) as isize)));
                    }
                }
            }
        }
    }
}

// source line 2196
unsafe extern "C" fn sde_encoder_phys_wb_mode_set(mut phys_enc: *mut sde_encoder_phys, mut mode: *mut drm_display_mode, mut adj_mode: *mut drm_display_mode, mut reinit_mixers: *mut bool) {
    let mut wb_enc: *mut sde_encoder_phys_wb = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_wb) };
    let mut rm: *mut sde_rm = (((&raw mut (*((*(phys_enc)).sde_kms)).rm)) as *mut sde_rm);
    let mut iter: sde_rm_hw_iter = core::mem::zeroed::<sde_rm_hw_iter>();
    let mut i: i32 = 0 as i32;
    let mut instance: i32 = 0 as i32;
    let mut irq: *mut sde_encoder_irq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_irq);
    (*(phys_enc)).cached_mode = (*(adj_mode));
    instance = (if (((*(phys_enc)).split_role) == ((((3 as i32)) as u32))) { (1 as i32) } else { (0 as i32) });
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[enc:%d wb:%d] mode_set_cache:\"%s\",%d,%d\n\0".as_ptr()) as *const u8), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((&raw mut (*(mode)).name)) as *mut u8), (((*(mode)).hdisplay) as i32), (((*(mode)).vdisplay) as i32));
        } else {
            (0 as i32);
        }
    }
    (*(phys_enc)).hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    (*(phys_enc)).hw_cdm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_cdm);
    (*(phys_enc)).hw_dnsc_blur = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_dnsc_blur);
    sde_rm_init_hw_iter((((&raw mut (iter))) as *mut sde_rm_hw_iter), ((*((*(phys_enc)).parent)).base).id, (((5 as i32)) as u32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) <= (instance))) { break '__kf_loop_1; }
            sde_rm_get_hw(rm, (((&raw mut (iter))) as *mut sde_rm_hw_iter));
            if ((i) == (instance)) {
                if ((!((*(phys_enc)).hw_ctl).is_null()) && ((((*(phys_enc)).hw_ctl) != (to_sde_hw_ctl((iter).hw))))) {
                    (*(reinit_mixers)) = ((1 as i32)) != 0;
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_wb_mode_set\0".as_ptr()) as *const u8), (2224 as i32), ((-1i128) as i32), (*((*(phys_enc)).hw_ctl)).idx, (*(to_sde_hw_ctl((iter).hw))).idx, (3235823343 as u32));
                }
                (*(phys_enc)).hw_ctl = to_sde_hw_ctl((iter).hw);
            }
        }
    }
    if IS_ERR_OR_NULL((((*(phys_enc)).hw_ctl) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d, wb:%d] failed init ctl: %ld\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_wb_mode_set\0".as_ptr()) as *const u8), (2232 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if (!(!((*(phys_enc)).hw_ctl).is_null())) { ((((22 as i32)).wrapping_neg()) as i64) } else { __kforge_ptr_err((((*(phys_enc)).hw_ctl) as *const core::ffi::c_void)) })) };
        (*(phys_enc)).hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
        return;
    }
    sde_rm_init_hw_iter((((&raw mut (iter))) as *mut sde_rm_hw_iter), ((*((*(phys_enc)).parent)).base).id, (((6 as i32)) as u32));
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) <= (instance))) { break '__kf_loop_2; }
            sde_rm_get_hw(rm, (((&raw mut (iter))) as *mut sde_rm_hw_iter));
            if ((i) == (instance)) {
                (*(phys_enc)).hw_cdm = to_sde_hw_cdm((iter).hw);
            }
        }
    }
    if __kforge_is_err((((*(phys_enc)).hw_cdm) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] CDM required but not allocated:%ld\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_wb_mode_set\0".as_ptr()) as *const u8), (2247 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), __kforge_ptr_err((((*(phys_enc)).hw_cdm) as *const core::ffi::c_void))) };
        (*(phys_enc)).hw_cdm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_cdm);
    }
    sde_rm_init_hw_iter((((&raw mut (iter))) as *mut sde_rm_hw_iter), ((*((*(phys_enc)).parent)).base).id, (((14 as i32)) as u32));
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) <= (instance))) { break '__kf_loop_3; }
            sde_rm_get_hw(rm, (((&raw mut (iter))) as *mut sde_rm_hw_iter));
            if ((i) == (instance)) {
                (*(phys_enc)).hw_dnsc_blur = to_sde_hw_dnsc_blur((iter).hw);
            }
        }
    }
    if __kforge_is_err((((*(phys_enc)).hw_dnsc_blur) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] Downscale Blur required but not allocated:%ld\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_wb_mode_set\0".as_ptr()) as *const u8), (2261 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), __kforge_ptr_err((((*(phys_enc)).hw_dnsc_blur) as *const core::ffi::c_void))) };
        (*(phys_enc)).hw_dnsc_blur = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_dnsc_blur);
    }
    (*(phys_enc)).kickoff_timeout_ms = sde_encoder_helper_get_kickoff_timeout_ms((*(phys_enc)).parent);
    irq = (((((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset(((6 as i32)) as isize))) as *mut sde_encoder_irq);
    (*(irq)).hw_idx = (*((*(phys_enc)).hw_ctl)).idx;
}

// source line 2273
unsafe extern "C" fn _sde_encoder_phys_wb_is_idle(mut phys_enc: *mut sde_encoder_phys) -> bool {
    let mut wb_enc: *mut sde_encoder_phys_wb = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_wb) };
    let mut hw_wb: *mut sde_hw_wb = (*(wb_enc)).hw_wb;
    let mut xin_status: sde_vbif_get_xin_status_params = { let mut __init: sde_vbif_get_xin_status_params = core::mem::zeroed();
__init.vbif_idx = (0 as u32);
__init };
    (xin_status).vbif_idx = (*((*(hw_wb)).caps)).vbif_idx;
    (xin_status).xin_id = (*((*(hw_wb)).caps)).xin_id;
    (xin_status).clk_ctrl = (*((*(hw_wb)).caps)).clk_ctrl;
    return sde_vbif_get_xin_status((*(phys_enc)).sde_kms, (((&raw mut (xin_status))) as *mut sde_vbif_get_xin_status_params));
}

// source line 2286
unsafe extern "C" fn _sde_encoder_phys_wb_reset_state(mut phys_enc: *mut sde_encoder_phys) {
    let mut wb_enc: *mut sde_encoder_phys_wb = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_wb) };
    let mut sde_enc: *mut sde_encoder_virt = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    (*(phys_enc)).enable_state = (((1 as i32)) as u32);
    if ((!((*(wb_enc)).wb_fb).is_null()) && (!((*(wb_enc)).wb_aspace).is_null())) {
        msm_framebuffer_cleanup((*(wb_enc)).wb_fb, (*(wb_enc)).wb_aspace);
        drm_framebuffer_put((*(wb_enc)).wb_fb);
        (*(wb_enc)).wb_fb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_framebuffer);
        (*(wb_enc)).wb_aspace = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_address_space);
    }
    sde_crtc = { {
}
((((((((*(sde_enc)).crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    if !(sde_crtc).is_null() {
        { let __lp = ((&raw mut (*(sde_crtc)).cached_encoder_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!(drm_encoder_mask((((*(phys_enc)).parent) as *const drm_encoder)))))); *__lp = __nv; __nv };
    }
    (*(wb_enc)).crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    (*(phys_enc)).hw_cdm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_cdm);
    (*(phys_enc)).hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    (*(phys_enc)).in_clone_mode = ((0 as i32)) != 0;
    atomic_set((((&raw mut (*(phys_enc)).pending_kickoff_cnt)) as *mut atomic_t), (0 as i32));
    atomic_set((((&raw mut (*(phys_enc)).pending_retire_fence_cnt)) as *mut atomic_t), (0 as i32));
    atomic_set((((&raw mut (*(phys_enc)).pending_ctl_start_cnt)) as *mut atomic_t), (0 as i32));
}

// source line 2315
unsafe extern "C" fn _sde_encoder_phys_wb_wait_for_idle(mut phys_enc: *mut sde_encoder_phys, mut force_wait: bool) -> i32 {
    let mut wb_enc: *mut sde_encoder_phys_wb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_wb);
    let mut wait_info: sde_encoder_wait_info = core::mem::zeroed::<sde_encoder_wait_info>();
    let mut rc: i32 = 0 as i32;
    let mut is_idle: bool = false;
    let mut __UNIQUE_ID_x__751: u32 = 0 as u32;
    let mut __UNIQUE_ID_y__752: u32 = 0 as u32;
    '__lbl_frame_done: {
        wb_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_wb) };
        wait_info = { let mut __init: sde_encoder_wait_info = core::mem::zeroed();
__init.wq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wait_queue_head);
__init };
        rc = (0 as i32);
        if (((*(phys_enc)).enable_state) == ((((1 as i32)) as u32))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc:%d, wb:%d - encoder already disabled\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_wb_wait_for_idle\0".as_ptr()) as *const u8), (2325 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
            return ((11 as i32)).wrapping_neg();
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_phys_wb_wait_for_idle\0".as_ptr()) as *const u8), (2330 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(phys_enc)).in_clone_mode) as i32), atomic_read((((((&raw mut (*(phys_enc)).pending_kickoff_cnt)) as *mut atomic_t)) as *const atomic_t)), ((force_wait) as i32), (3235823343 as u32));
        if (((((!(force_wait))) && (((((*(phys_enc)).in_clone_mode) as i32)) != 0))) && (((atomic_read((((((&raw mut (*(phys_enc)).pending_kickoff_cnt)) as *mut atomic_t)) as *const atomic_t))) <= ((1 as i32))))) {
            return (0 as i32);
        }
        is_idle = _sde_encoder_phys_wb_is_idle(phys_enc);
        if (((!(!((*(wb_enc)).wb_fb).is_null()))) || ((((is_idle) as i32)) != 0)) {
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_phys_wb_wait_for_idle\0".as_ptr()) as *const u8), (2342 as i32), ((-1i128) as i32), (*(phys_enc)).parent, (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((!(!((*(wb_enc)).wb_fb).is_null()))) as i32), ((is_idle) as i32), (3235823343 as u32));
            break '__lbl_frame_done;
        }
        if ((atomic_read((((((&raw mut (*(phys_enc)).pending_kickoff_cnt)) as *mut atomic_t)) as *const atomic_t))) > ((1 as i32))) {
            (wait_info).count_check = (((1 as i32)) as u32);
        }
        (wait_info).wq = (((&raw mut (*(phys_enc)).pending_kickoff_wq)) as *mut wait_queue_head);
        (wait_info).atomic_cnt = (((&raw mut (*(phys_enc)).pending_kickoff_cnt)) as *mut atomic_t);
        (wait_info).timeout_ms = (({ let mut __UNIQUE_ID_x__751: u32 = (*(wb_enc)).wbdone_timeout;
let mut __UNIQUE_ID_y__752: u32 = (*(phys_enc)).kickoff_timeout_ms;
(if ((__UNIQUE_ID_x__751) > (__UNIQUE_ID_y__752)) { __UNIQUE_ID_x__751 } else { __UNIQUE_ID_y__752 }) }) as i64);
        rc = sde_encoder_helper_wait_for_irq(phys_enc, (((10 as i32)) as u32), (((&raw mut (wait_info))) as *mut sde_encoder_wait_info));
        if ((rc) == (((110 as i32)).wrapping_neg())) {
            if _sde_encoder_phys_wb_is_idle(phys_enc) {
                rc = (0 as i32);
            }
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]caller:%pS [enc:%d, wb:%d] clone_mode:%d kickoff timed out\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_wb_wait_for_idle\0".as_ptr()) as *const u8), (2361 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(phys_enc)).in_clone_mode) as i32)) };
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_phys_wb_wait_for_idle\0".as_ptr()) as *const u8), (2363 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), atomic_read((((((&raw mut (*(phys_enc)).pending_kickoff_cnt)) as *mut atomic_t)) as *const atomic_t)), (60333 as i32), (3235823343 as u32));
            break '__lbl_frame_done;
        }
        return (0 as i32);
    } // label: frame_done
    _sde_encoder_phys_wb_frame_done_helper(((wb_enc) as *mut core::ffi::c_void), ((if (rc) != 0 { (1 as i32) } else { (0 as i32) })) != 0);
    return rc;
    0 as i32
}

// source line 2374
unsafe extern "C" fn _sde_encoder_phys_wb_wait_for_ctl_start(mut phys_enc: *mut sde_encoder_phys) -> i32 {
    let mut wb_enc: *mut sde_encoder_phys_wb = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_wb) };
    let mut wait_info: sde_encoder_wait_info = { let mut __init: sde_encoder_wait_info = core::mem::zeroed();
__init.wq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wait_queue_head);
__init };
    let mut hw_ctl: *mut sde_hw_ctl = (*(phys_enc)).hw_ctl;
    let mut rc: i32 = (0 as i32);
    if (!((atomic_read((((((&raw mut (*(phys_enc)).pending_ctl_start_cnt)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        return (0 as i32);
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_phys_wb_wait_for_ctl_start\0".as_ptr()) as *const u8), (2387 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(phys_enc)).in_clone_mode) as i32), atomic_read((((((&raw mut (*(phys_enc)).pending_kickoff_cnt)) as *mut atomic_t)) as *const atomic_t)), atomic_read((((((&raw mut (*(phys_enc)).pending_retire_fence_cnt)) as *mut atomic_t)) as *const atomic_t)), atomic_read((((((&raw mut (*(phys_enc)).pending_ctl_start_cnt)) as *mut atomic_t)) as *const atomic_t)), (3235823343 as u32));
    (wait_info).wq = (((&raw mut (*(phys_enc)).pending_kickoff_wq)) as *mut wait_queue_head);
    (wait_info).atomic_cnt = (((&raw mut (*(phys_enc)).pending_ctl_start_cnt)) as *mut atomic_t);
    (wait_info).timeout_ms = (({ let mut __UNIQUE_ID_x__753: u32 = (*(wb_enc)).wbdone_timeout;
let mut __UNIQUE_ID_y__754: u32 = (*(phys_enc)).kickoff_timeout_ms;
(if ((__UNIQUE_ID_x__753) > (__UNIQUE_ID_y__754)) { __UNIQUE_ID_x__753 } else { __UNIQUE_ID_y__754 }) }) as i64);
    rc = sde_encoder_helper_wait_for_irq(phys_enc, (((6 as i32)) as u32), (((&raw mut (wait_info))) as *mut sde_encoder_wait_info));
    if ((((((rc) == (((110 as i32)).wrapping_neg()))) && (((((*((*((*(phys_enc)).sde_kms)).catalog)).hw_fence_rev) != 0) || (((((*((*((*(phys_enc)).sde_kms)).catalog)).is_vrr_hw_fence_enable) as i32)) != 0))))) && (!(hw_ctl).is_null())) {
        rc = sde_encoder_helper_hw_fence_extended_wait(phys_enc, hw_ctl, (((&raw mut (wait_info))) as *mut sde_encoder_wait_info), (6 as i32));
    }
    if ((rc) == (((110 as i32)).wrapping_neg())) {
        atomic_add_unless((((&raw mut (*(phys_enc)).pending_ctl_start_cnt)) as *mut atomic_t), ((1 as i32)).wrapping_neg(), (0 as i32));
        if ((((*((*((*(phys_enc)).sde_kms)).catalog)).hw_fence_rev) != 0) || (((((*((*((*(phys_enc)).sde_kms)).catalog)).is_vrr_hw_fence_enable) as i32)) != 0)) {
            sde_encoder_helper_hw_fence_sw_override(phys_enc, hw_ctl);
        }
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] ctl_start timed out\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_wb_wait_for_ctl_start\0".as_ptr()) as *const u8), (2413 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_phys_wb_wait_for_ctl_start\0".as_ptr()) as *const u8), (2414 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (60333 as i32), (3235823343 as u32));
    }
    return rc;
}

// source line 2424
unsafe extern "C" fn sde_encoder_phys_wb_wait_for_commit_done(mut phys_enc: *mut sde_encoder_phys) -> i32 {
    let mut wb_enc: *mut sde_encoder_phys_wb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_wb);
    let mut rc: i32 = 0 as i32;
    let mut pending_cnt: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut is_idle: bool = false;
    '__lbl_end: {
        wb_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_wb) };
        if (*(phys_enc)).in_clone_mode {
            rc = _sde_encoder_phys_wb_wait_for_idle(phys_enc, ((0 as i32)) != 0);
            break '__lbl_end;
        }
        rc = _sde_encoder_phys_wb_wait_for_ctl_start(phys_enc);
        pending_cnt = atomic_read((((((&raw mut (*(phys_enc)).pending_kickoff_cnt)) as *mut atomic_t)) as *const atomic_t));
        is_idle = _sde_encoder_phys_wb_is_idle(phys_enc);
        if (((((((rc) != 0) || (((pending_cnt) > ((1 as i32)))))) || ((((pending_cnt) != 0) && ((((is_idle) as i32)) != 0))))) || ((((!((rc) != 0))) && ((((*(phys_enc)).frame_trigger_mode) == ((((1 as i32)) as u32))))))) {
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (pending_cnt))) { break '__kf_loop_1; }
                    { let __old = rc; let __nv = (__old | (_sde_encoder_phys_wb_wait_for_idle(phys_enc, ((1 as i32)) != 0))); rc = __nv; __nv };
                }
            }
            if (rc) != 0 {
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_wb_wait_for_commit_done\0".as_ptr()) as *const u8), (2453 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(phys_enc)).frame_trigger_mode, atomic_read((((((&raw mut (*(phys_enc)).pending_kickoff_cnt)) as *mut atomic_t)) as *const atomic_t)), ((is_idle) as i32), rc, (3235823343 as u32));
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d, wb:%d] failed wait_for_idle; ret:%d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_wb_wait_for_commit_done\0".as_ptr()) as *const u8), (2455 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), rc) };
            }
        }
    } // label: end
    if ((!((*(wb_enc)).old_fb).is_null()) && (!((*(wb_enc)).old_aspace).is_null())) {
        msm_framebuffer_cleanup((*(wb_enc)).old_fb, (*(wb_enc)).old_aspace);
        drm_framebuffer_put((*(wb_enc)).old_fb);
        (*(wb_enc)).old_fb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_framebuffer);
        (*(wb_enc)).old_aspace = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_address_space);
    }
    return rc;
    0 as i32
}

// source line 2471
unsafe extern "C" fn sde_encoder_phys_wb_wait_for_tx_complete(mut phys_enc: *mut sde_encoder_phys) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (atomic_read((((((&raw mut (*(phys_enc)).pending_kickoff_cnt)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        rc = _sde_encoder_phys_wb_wait_for_idle(phys_enc, ((1 as i32)) != 0);
    }
    if (((((*(phys_enc)).enable_state) == ((0 as u32)))) && (((((*(phys_enc)).in_clone_mode) as i32)) != 0)) {
        _sde_encoder_phys_wb_reset_state(phys_enc);
        sde_encoder_phys_wb_irq_ctrl(phys_enc, ((0 as i32)) != 0);
    }
    return rc;
}

// source line 2492
unsafe extern "C" fn sde_encoder_phys_wb_prepare_for_kickoff(mut phys_enc: *mut sde_encoder_phys, mut params: *mut sde_encoder_kickoff_params) -> i32 {
    let mut wb_enc: *mut sde_encoder_phys_wb = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_wb) };
    let mut ret: i32 = (0 as i32);
    (*(phys_enc)).frame_trigger_mode = (if !(params).is_null() { (*(params)).frame_trigger_mode } else { (0 as u32) });
    if (((((!((*(phys_enc)).in_clone_mode))) && ((((*(phys_enc)).frame_trigger_mode) == ((0 as u32)))))) && ((atomic_read((((((&raw mut (*(phys_enc)).pending_kickoff_cnt)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        ret = _sde_encoder_phys_wb_wait_for_idle(phys_enc, ((1 as i32)) != 0);
        if (ret) != 0 {
            atomic_set((((&raw mut (*(phys_enc)).pending_kickoff_cnt)) as *mut atomic_t), (0 as i32));
        }
    }
    (*(wb_enc)).old_fb = (*(wb_enc)).wb_fb;
    (*(wb_enc)).old_aspace = (*(wb_enc)).wb_aspace;
    sde_encoder_phys_wb_setup(phys_enc);
    _sde_encoder_phys_wb_update_flush(phys_enc);
    _sde_encoder_phys_wb_update_cwb_flush(phys_enc, ((1 as i32)) != 0);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_wb_prepare_for_kickoff\0".as_ptr()) as *const u8), (2519 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(phys_enc)).in_clone_mode) as i32), (*(phys_enc)).frame_trigger_mode, ret, (3235823343 as u32));
    return ret;
}

// source line 2527
unsafe extern "C" fn sde_encoder_phys_wb_trigger_flush(mut phys_enc: *mut sde_encoder_phys) {
    let mut wb_enc: *mut sde_encoder_phys_wb = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_wb) };
    if (((!(!(phys_enc).is_null()))) || ((!(!((*(wb_enc)).hw_wb).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_wb_trigger_flush\0".as_ptr()) as *const u8), (2532 as i32)) };
        return;
    }
    if (*(phys_enc)).in_clone_mode {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[enc:%d wb:%d] in CWB mode. early return\n\0".as_ptr()) as *const u8), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            } else {
                (0 as i32);
            }
        }
        return;
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[enc:%d wb:%d]\n\0".as_ptr()) as *const u8), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        } else {
            (0 as i32);
        }
    }
    if (!(!((*(wb_enc)).wb_fb).is_null())) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[enc:%d wb:%d] no out FB\n\0".as_ptr()) as *const u8), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            } else {
                (0 as i32);
            }
        }
        return;
    }
    sde_encoder_helper_trigger_flush(phys_enc);
}

// source line 2565
unsafe extern "C" fn _sde_encoder_phys_wb_init_internal_fb(mut wb_enc: *mut sde_encoder_phys_wb, mut pixel_format: u32, mut width: u32, mut height: u32, mut pitch: u32) -> i32 {
    let mut dev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut fb: *mut drm_framebuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_framebuffer);
    let mut mode_cmd: drm_mode_fb_cmd2 = core::mem::zeroed::<drm_mode_fb_cmd2>();
    let mut size: u32 = 0 as u32;
    let mut nplanes: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut aspace: *mut msm_gem_address_space = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_address_space);
    let mut info: *const drm_format_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const drm_format_info);
    let mut phys_enc: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    if (((((!(!(wb_enc).is_null()))) || ((!(!(((*(wb_enc)).base).parent).is_null()))))) || ((!(!(((*(wb_enc)).base).sde_kms).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_wb_init_internal_fb\0".as_ptr()) as *const u8), (2578 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    phys_enc = (((&raw mut (*(wb_enc)).base)) as *mut sde_encoder_phys);
    aspace = (*((((&raw mut (*(((*(wb_enc)).base).sde_kms)).aspace)) as *mut *mut msm_gem_address_space)).wrapping_offset(((0 as i32)) as isize));
    if (!(!(aspace).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] invalid aspace\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_wb_init_internal_fb\0".as_ptr()) as *const u8), (2585 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return ((22 as i32)).wrapping_neg();
    }
    dev = (*(((*(wb_enc)).base).sde_kms)).dev;
    if (!(!(dev).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] invalid dev\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_wb_init_internal_fb\0".as_ptr()) as *const u8), (2591 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return ((22 as i32)).wrapping_neg();
    }
    memset((((((&raw mut (mode_cmd))) as *mut drm_mode_fb_cmd2)) as *mut core::ffi::c_void), (0 as i32), (104u64));
    (mode_cmd).pixel_format = pixel_format;
    (mode_cmd).width = width;
    (mode_cmd).height = height;
    (*((((&raw mut (mode_cmd).pitches)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = pitch;
    size = sde_format_get_framebuffer_size(pixel_format, (mode_cmd).width, (mode_cmd).height, (((((&raw mut (mode_cmd).pitches)) as *mut u32)) as *const u32), (0 as u64));
    if (!((size) != 0)) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[enc:%d wb:%d] invalid fbsize\n\0".as_ptr()) as *const u8), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            } else {
                (0 as i32);
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    info = drm_get_format_info(dev, (mode_cmd).pixel_format, (*((((&raw mut (mode_cmd).modifier)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)));
    nplanes = (((*(info)).num_planes) as i32);
    if ((nplanes) >= ((4 as i32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] requested format has too many planes:%d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_wb_init_internal_fb\0".as_ptr()) as *const u8), (2613 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), nplanes) };
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (*(wb_enc)).bo_disable)) as *mut *mut drm_gem_object)).wrapping_offset(((0 as i32)) as isize)) = msm_gem_new(dev, size, (((131073 as i32)) as u32));
    if IS_ERR_OR_NULL((((*((((&raw mut (*(wb_enc)).bo_disable)) as *mut *mut drm_gem_object)).wrapping_offset(((0 as i32)) as isize))) as *const core::ffi::c_void)) {
        ret = ((__kforge_ptr_err((((*((((&raw mut (*(wb_enc)).bo_disable)) as *mut *mut drm_gem_object)).wrapping_offset(((0 as i32)) as isize))) as *const core::ffi::c_void))) as i32);
        (*((((&raw mut (*(wb_enc)).bo_disable)) as *mut *mut drm_gem_object)).wrapping_offset(((0 as i32)) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_gem_object);
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] failed to create bo; ret:%d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_wb_init_internal_fb\0".as_ptr()) as *const u8), (2623 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), ret) };
        return ret;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < (nplanes))) { break '__kf_loop_1; }
            (*((((&raw mut (*(wb_enc)).bo_disable)) as *mut *mut drm_gem_object)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(wb_enc)).bo_disable)) as *mut *mut drm_gem_object)).wrapping_offset(((0 as i32)) as isize));
            (*((((&raw mut (mode_cmd).pitches)) as *mut u32)).wrapping_offset((i) as isize)) = ((width).wrapping_mul((((*((((&raw const (*(info)).cpp)) as *const u8)).wrapping_offset((i) as isize))) as u32)));
        }
    }
    fb = msm_framebuffer_init(dev, (((((&raw mut (mode_cmd))) as *mut drm_mode_fb_cmd2)) as *const drm_mode_fb_cmd2), (((&raw mut (*(wb_enc)).bo_disable)) as *mut *mut drm_gem_object));
    if IS_ERR_OR_NULL(((fb) as *const core::ffi::c_void)) {
        ret = ((__kforge_ptr_err(((fb) as *const core::ffi::c_void))) as i32);
        drm_gem_object_put((*((((&raw mut (*(wb_enc)).bo_disable)) as *mut *mut drm_gem_object)).wrapping_offset(((0 as i32)) as isize)));
        (*((((&raw mut (*(wb_enc)).bo_disable)) as *mut *mut drm_gem_object)).wrapping_offset(((0 as i32)) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_gem_object);
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] failed to init fb; ret:%d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_wb_init_internal_fb\0".as_ptr()) as *const u8), (2639 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), ret) };
        return ret;
    }
    ret = msm_framebuffer_prepare(fb, aspace);
    if (!((ret) != 0)) {
        (*(wb_enc)).fb_disable = fb;
    }
    return ret;
}

// source line 2654
unsafe extern "C" fn _sde_encoder_phys_wb_destroy_internal_fb(mut wb_enc: *mut sde_encoder_phys_wb) {
    if (!(!(wb_enc).is_null())) {
        return;
    }
    if !((*(wb_enc)).fb_disable).is_null() {
        drm_framebuffer_unregister_private((*(wb_enc)).fb_disable);
        drm_framebuffer_remove((*(wb_enc)).fb_disable);
        (*(wb_enc)).fb_disable = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_framebuffer);
        (*((((&raw mut (*(wb_enc)).bo_disable)) as *mut *mut drm_gem_object)).wrapping_offset(((0 as i32)) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_gem_object);
    }
    if !((*((((&raw mut (*(wb_enc)).bo_disable)) as *mut *mut drm_gem_object)).wrapping_offset(((0 as i32)) as isize))).is_null() {
        drm_gem_object_put((*((((&raw mut (*(wb_enc)).bo_disable)) as *mut *mut drm_gem_object)).wrapping_offset(((0 as i32)) as isize)));
        (*((((&raw mut (*(wb_enc)).bo_disable)) as *mut *mut drm_gem_object)).wrapping_offset(((0 as i32)) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_gem_object);
    }
}

// source line 2677
unsafe extern "C" fn sde_encoder_phys_wb_enable(mut phys_enc: *mut sde_encoder_phys) {
    let mut wb_enc: *mut sde_encoder_phys_wb = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_wb) };
    let mut dev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut connector: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[enc:%d wb:%d]\n\0".as_ptr()) as *const u8), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        } else {
            (0 as i32);
        }
    }
    if (((!(!(((*(wb_enc)).base).parent).is_null()))) || ((!(!((*(((*(wb_enc)).base).parent)).dev).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d, wb:%d] invalid dev\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_wb_enable\0".as_ptr()) as *const u8), (2686 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return;
    }
    dev = (*(((*(wb_enc)).base).parent)).dev;
    connector = (*(phys_enc)).connector;
    if (((!(!(connector).is_null()))) || ((((*(connector)).encoder) != ((*(phys_enc)).parent)))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d, wb:%d] failed to find writeback connector\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_wb_enable\0".as_ptr()) as *const u8), (2696 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return;
    }
    (*(wb_enc)).wb_dev = sde_wb_connector_get_wb(connector);
    (*(phys_enc)).enable_state = (((4 as i32)) as u32);
    (*(wb_enc)).crtc = (*((*(phys_enc)).parent)).crtc;
}

// source line 2714
unsafe extern "C" fn sde_encoder_phys_wb_disable(mut phys_enc: *mut sde_encoder_phys) {
    let mut wb_enc: *mut sde_encoder_phys_wb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_wb);
    let mut hw_wb: *mut sde_hw_wb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_wb);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut cfg: sde_hw_wb_sc_cfg = core::mem::zeroed::<sde_hw_wb_sc_cfg>();
    let mut i: i32 = 0 as i32;
    '__lbl_exit: {
        wb_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_wb) };
        hw_wb = (*(wb_enc)).hw_wb;
        sde_crtc = { {
}
((((((((*(wb_enc)).crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
        cfg = { let mut __init: sde_hw_wb_sc_cfg = core::mem::zeroed();
__init.wr_en = ((0 as i32)) != 0;
__init };
        if (((*(phys_enc)).enable_state) == ((((1 as i32)) as u32))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] encoder is already disabled\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_wb_disable\0".as_ptr()) as *const u8), (2724 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
            return;
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[enc:%d, wb:%d] clone_mode:%d, kickoff_cnt:%u\n\0".as_ptr()) as *const u8), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(phys_enc)).in_clone_mode) as i32), atomic_read((((((&raw mut (*(phys_enc)).pending_kickoff_cnt)) as *mut atomic_t)) as *const atomic_t)));
            } else {
                (0 as i32);
            }
        }
        if (((((((!(!((*(phys_enc)).hw_ctl).is_null()))) || ((!(!((*(phys_enc)).parent).is_null()))))) || ((!(!((*(phys_enc)).sde_kms).is_null()))))) || ((!(!((*(wb_enc)).fb_disable).is_null())))) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[enc:%d wb:%d] invalid hw; skipping extra commit\n\0".as_ptr()) as *const u8), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }));
                } else {
                    (0 as i32);
                }
            }
            break '__lbl_exit;
        }
        if ((*(wb_enc)).sc_cfg).wr_en {
            if (((*(hw_wb)).ops).setup_sys_cache).is_some() {
                ((((*(hw_wb)).ops).setup_sys_cache).unwrap_unchecked())(hw_wb, (((&raw mut (cfg))) as *mut sde_hw_wb_sc_cfg));
            }
            if (!((*(phys_enc)).in_clone_mode)) {
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
                        (*((((&raw mut ((*(sde_crtc)).new_perf).llcc_active)) as *mut bool)).wrapping_offset((i) as isize)) = ((0 as i32)) != 0;
                    }
                }
                sde_core_perf_crtc_update_llcc((*(wb_enc)).crtc);
            }
        }
        if (*(phys_enc)).in_clone_mode {
            _sde_encoder_phys_wb_setup_cwb(phys_enc, ((0 as i32)) != 0);
            _sde_encoder_phys_wb_update_cwb_flush(phys_enc, ((0 as i32)) != 0);
            (*(phys_enc)).enable_state = (0 as u32);
            if (*((*((*(wb_enc)).crtc)).state)).active {
                sde_encoder_phys_wb_irq_ctrl(phys_enc, ((1 as i32)) != 0);
                return;
            }
            if !((*(phys_enc)).connector).is_null() {
                sde_connector_commit_reset((*(phys_enc)).connector, ktime_get());
            }
            break '__lbl_exit;
        }
        if (((*((*(phys_enc)).hw_ctl)).ops).clear_pending_flush).is_some() {
            ((((*((*(phys_enc)).hw_ctl)).ops).clear_pending_flush).unwrap_unchecked())((*(phys_enc)).hw_ctl);
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(hw_wb)).catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((10 as i32)) as u64), (((((&raw mut (*((*(hw_wb)).catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((10 as i32)) as u64), (((((&raw mut (*((*(hw_wb)).catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            sde_encoder_helper_phys_disable(phys_enc, wb_enc);
            break '__lbl_exit;
        }
        if (sde_encoder_helper_reset_mixers(phys_enc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_framebuffer))) != 0 {
            break '__lbl_exit;
        }
        (*(phys_enc)).enable_state = (0 as u32);
        sde_encoder_phys_wb_prepare_for_kickoff(phys_enc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_kickoff_params));
        sde_encoder_phys_wb_irq_ctrl(phys_enc, ((1 as i32)) != 0);
        if (((*((*(phys_enc)).hw_ctl)).ops).trigger_flush).is_some() {
            ((((*((*(phys_enc)).hw_ctl)).ops).trigger_flush).unwrap_unchecked())((*(phys_enc)).hw_ctl);
        }
        sde_encoder_helper_trigger_start(phys_enc);
        _sde_encoder_phys_wb_wait_for_idle(phys_enc, ((1 as i32)) != 0);
        sde_encoder_phys_wb_irq_ctrl(phys_enc, ((0 as i32)) != 0);
    } // label: exit
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_wb_disable\0".as_ptr()) as *const u8), (2799 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(phys_enc)).in_clone_mode) as i32), (3235823343 as u32));
    _sde_encoder_phys_wb_reset_state(phys_enc);
}

// source line 2808
unsafe extern "C" fn sde_encoder_phys_wb_get_hw_resources(mut phys_enc: *mut sde_encoder_phys, mut hw_res: *mut sde_encoder_hw_resources, mut conn_state: *mut drm_connector_state) {
    let mut wb_enc: *mut sde_encoder_phys_wb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_wb);
    let mut hw_wb: *mut sde_hw_wb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_wb);
    let mut fb: *mut drm_framebuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_framebuffer);
    let mut fmt: *const sde_format = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_format);
    if (!(!(phys_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_wb_get_hw_resources\0".as_ptr()) as *const u8), (2817 as i32)) };
        return;
    }
    wb_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_wb) };
    fb = sde_wb_connector_state_get_output_fb(conn_state);
    if !(fb).is_null() {
        fmt = sde_get_sde_format_ext((*((*(fb)).format)).format, (*(fb)).modifier);
        if (!(!(fmt).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d wb:%d] unsupported output pixel format:%d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_wb_get_hw_resources\0".as_ptr()) as *const u8), (2827 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*((*(fb)).format)).format) };
            return;
        }
    }
    hw_wb = (*(wb_enc)).hw_wb;
    (*((((&raw mut (*(hw_res)).wbs)) as *mut u32)).wrapping_offset(((((*(hw_wb)).idx).wrapping_sub((1 as i32)))) as isize)) = (*(phys_enc)).intf_mode;
    (*(hw_res)).needs_cdm = ((if !(fmt).is_null() { (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) }) } else { (0 as i32) })) != 0;
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[enc:%d wb:%d] intf_mode:%d needs_cdm:%d\n\0".as_ptr()) as *const u8), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*((((&raw mut (*(hw_res)).wbs)) as *mut u32)).wrapping_offset(((((*(hw_wb)).idx).wrapping_sub((1 as i32)))) as isize)), (((*(hw_res)).needs_cdm) as i32));
        } else {
            (0 as i32);
        }
    }
}

// source line 2845
unsafe extern "C" fn sde_encoder_phys_wb_init_debugfs(mut phys_enc: *mut sde_encoder_phys, mut debugfs_root: *mut dentry) -> i32 {
    let mut wb_enc: *mut sde_encoder_phys_wb = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_wb) };
    if (((((!(!(phys_enc).is_null()))) || ((!(!((*(wb_enc)).hw_wb).is_null()))))) || ((!(!(debugfs_root).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    debugfs_create_u32(((b"wbdone_timeout\0".as_ptr()) as *const u8), (((384 as i32)) as u16), debugfs_root, (((&raw mut (*(wb_enc)).wbdone_timeout)) as *mut u32));
    return (0 as i32);
}

// source line 2865
unsafe extern "C" fn sde_encoder_phys_wb_late_register(mut phys_enc: *mut sde_encoder_phys, mut debugfs_root: *mut dentry) -> i32 {
    return sde_encoder_phys_wb_init_debugfs(phys_enc, debugfs_root);
}

// source line 2875
unsafe extern "C" fn sde_encoder_phys_wb_destroy(mut phys_enc: *mut sde_encoder_phys) {
    let mut wb_enc: *mut sde_encoder_phys_wb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_wb);
    if (!(!(phys_enc).is_null())) {
        return;
    }
    wb_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_wb) };
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[enc:%d wb:%d]\n\0".as_ptr()) as *const u8), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        } else {
            (0 as i32);
        }
    }
    _sde_encoder_phys_wb_destroy_internal_fb(wb_enc);
    kfree(((wb_enc) as *const core::ffi::c_void));
}

// source line 2890
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_phys_wb_add_enc_to_minidump(mut phys_enc: *mut sde_encoder_phys) {
    let mut wb_enc: *mut sde_encoder_phys_wb = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_wb) };
    sde_mini_dump_add_va_region(((b"sde_enc_phys_wb\0".as_ptr()) as *const u8), (((3160u64)) as u32), ((wb_enc) as *mut core::ffi::c_void));
}

// source line 2897
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_phys_wb_cesta_ctrl_cfg(mut phys_enc: *mut sde_encoder_phys, mut cfg: *mut sde_cesta_ctrl_cfg, mut req_flush: *mut bool, mut req_scc: *mut bool) {
    (*(cfg)).enable = ((1 as i32)) != 0;
    (*(cfg)).wb = ((1 as i32)) != 0;
    (*(cfg)).req_mode = (0 as u32);
    (*(cfg)).hw_sleep_enable = ((0 as i32)) != 0;
    (*(req_flush)) = ((1 as i32)) != 0;
}

// source line 2911
unsafe extern "C" fn sde_encoder_phys_wb_init_ops(mut ops: *mut sde_encoder_phys_ops) {
    (*(ops)).late_register = Some(sde_encoder_phys_wb_late_register);
    (*(ops)).is_master = Some(sde_encoder_phys_wb_is_master);
    (*(ops)).mode_set = Some(sde_encoder_phys_wb_mode_set);
    (*(ops)).enable = Some(sde_encoder_phys_wb_enable);
    (*(ops)).disable = Some(sde_encoder_phys_wb_disable);
    (*(ops)).destroy = Some(sde_encoder_phys_wb_destroy);
    (*(ops)).atomic_check = Some(sde_encoder_phys_wb_atomic_check);
    (*(ops)).get_hw_resources = Some(sde_encoder_phys_wb_get_hw_resources);
    (*(ops)).wait_for_commit_done = Some(sde_encoder_phys_wb_wait_for_commit_done);
    (*(ops)).wait_for_tx_complete = Some(sde_encoder_phys_wb_wait_for_tx_complete);
    (*(ops)).prepare_for_kickoff = Some(sde_encoder_phys_wb_prepare_for_kickoff);
    (*(ops)).trigger_flush = Some(sde_encoder_phys_wb_trigger_flush);
    (*(ops)).trigger_start = Some(sde_encoder_helper_trigger_start);
    (*(ops)).hw_reset = Some(sde_encoder_helper_hw_reset);
    (*(ops)).irq_control = Some(sde_encoder_phys_wb_irq_ctrl);
    (*(ops)).add_to_minidump = Some(sde_encoder_phys_wb_add_enc_to_minidump);
    (*(ops)).cesta_ctrl_cfg = Some(sde_encoder_phys_wb_cesta_ctrl_cfg);
}

// source line 2936
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_phys_wb_init(mut p: *mut sde_enc_phys_init_params) -> *mut sde_encoder_phys {
    let mut phys_enc: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    let mut wb_enc: *mut sde_encoder_phys_wb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_wb);
    let mut wb_cfg: *const sde_wb_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_wb_cfg);
    let mut hw_mdp: *mut sde_hw_mdp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_mdp);
    let mut irq: *mut sde_encoder_irq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_irq);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut iter: sde_rm_hw_iter = core::mem::zeroed::<sde_rm_hw_iter>();
    let mut hw_wb: *mut sde_hw_wb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_wb);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_fail_alloc: {
        '__lbl_fail_mdp_init: {
            '__lbl_fail_wb_check: {
                '__lbl_fail_wb_init: {
                    ret = (0 as i32);
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"\n\0".as_ptr()) as *const u8));
                        } else {
                            (0 as i32);
                        }
                    }
                    if (((!(!(p).is_null()))) || ((!(!((*(p)).parent).is_null())))) {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_wb_init\0".as_ptr()) as *const u8), (2948 as i32)) };
                        ret = ((22 as i32)).wrapping_neg();
                        break '__lbl_fail_alloc;
                    }
                    wb_enc = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((3160u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((3160u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_encoder_phys_wb);
                    if (!(!(wb_enc).is_null())) {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to allocate wb enc\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_wb_init\0".as_ptr()) as *const u8), (2955 as i32)) };
                        ret = ((12 as i32)).wrapping_neg();
                        break '__lbl_fail_alloc;
                    }
                    phys_enc = (((&raw mut (*(wb_enc)).base)) as *mut sde_encoder_phys);
                    (*(phys_enc)).kickoff_timeout_ms = (((84 as i32)) as u32);
                    if !((*((((&raw mut (*((*(p)).sde_kms)).vbif)) as *mut *mut core::ffi::c_void)).wrapping_offset(((1 as i32)) as isize))).is_null() {
                        (*((((&raw mut (*(wb_enc)).aspace)) as *mut *mut msm_gem_address_space)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (*((*(p)).sde_kms)).aspace)) as *mut *mut msm_gem_address_space)).wrapping_offset(((1 as i32)) as isize));
                        (*((((&raw mut (*(wb_enc)).aspace)) as *mut *mut msm_gem_address_space)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut (*((*(p)).sde_kms)).aspace)) as *mut *mut msm_gem_address_space)).wrapping_offset(((3 as i32)) as isize));
                    } else {
                        (*((((&raw mut (*(wb_enc)).aspace)) as *mut *mut msm_gem_address_space)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (*((*(p)).sde_kms)).aspace)) as *mut *mut msm_gem_address_space)).wrapping_offset(((0 as i32)) as isize));
                        (*((((&raw mut (*(wb_enc)).aspace)) as *mut *mut msm_gem_address_space)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut (*((*(p)).sde_kms)).aspace)) as *mut *mut msm_gem_address_space)).wrapping_offset(((2 as i32)) as isize));
                    }
                    hw_mdp = sde_rm_get_mdp((((&raw mut (*((*(p)).sde_kms)).rm)) as *mut sde_rm));
                    if IS_ERR_OR_NULL(((hw_mdp) as *const core::ffi::c_void)) {
                        ret = ((__kforge_ptr_err(((hw_mdp) as *const core::ffi::c_void))) as i32);
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to init hw_top: %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_wb_init\0".as_ptr()) as *const u8), (2978 as i32), ret) };
                        break '__lbl_fail_mdp_init;
                    }
                    (*(phys_enc)).hw_mdptop = hw_mdp;
                    if (((*(p)).wb_idx) != ((0 as u32))) {
                        sde_rm_init_hw_iter((((&raw mut (iter))) as *mut sde_rm_hw_iter), (0 as u32), (((9 as i32)) as u32));
                        '__kf_loop_1: while sde_rm_get_hw((((&raw mut (*((*(p)).sde_kms)).rm)) as *mut sde_rm), (((&raw mut (iter))) as *mut sde_rm_hw_iter)) {
                            hw_wb = to_sde_hw_wb((iter).hw);
                            if (((((*(hw_wb)).idx) as u32)) == ((*(p)).wb_idx)) {
                                (*(wb_enc)).hw_wb = hw_wb;
                                break '__kf_loop_1;
                            }
                        }
                        if (!(!((*(wb_enc)).hw_wb).is_null())) {
                            ret = ((22 as i32)).wrapping_neg();
                            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to init hw_wb%d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_wb_init\0".as_ptr()) as *const u8), (3002 as i32), (((*(p)).wb_idx).wrapping_sub((((1 as i32)) as u32)))) };
                            break '__lbl_fail_wb_init;
                        }
                    } else {
                        ret = ((22 as i32)).wrapping_neg();
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid wb_idx\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_wb_init\0".as_ptr()) as *const u8), (3007 as i32)) };
                        break '__lbl_fail_wb_check;
                    }
                    sde_encoder_phys_wb_init_ops((((&raw mut (*(phys_enc)).ops)) as *mut sde_encoder_phys_ops));
                    (*(phys_enc)).parent = (*(p)).parent;
                    (*(phys_enc)).parent_ops = (*(p)).parent_ops;
                    (*(phys_enc)).sde_kms = (*(p)).sde_kms;
                    (*(phys_enc)).split_role = (*(p)).split_role;
                    (*(phys_enc)).intf_mode = (((4 as i32)) as u32);
                    (*(phys_enc)).intf_idx = (*(p)).intf_idx;
                    (*(phys_enc)).enc_spinlock = (*(p)).enc_spinlock;
                    atomic_set((((&raw mut (*(phys_enc)).pending_retire_fence_cnt)) as *mut atomic_t), (0 as i32));
                    atomic_set((((&raw mut (*(phys_enc)).pending_kickoff_cnt)) as *mut atomic_t), (0 as i32));
                    atomic_set((((&raw mut (*(phys_enc)).pending_ctl_start_cnt)) as *mut atomic_t), (0 as i32));
                    {
                        __init_waitqueue_head((((&raw mut (*(phys_enc)).pending_kickoff_wq)) as *mut wait_queue_head), ((b"&phys_enc->pending_kickoff_wq\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                    }
                    wb_cfg = (*((*(wb_enc)).hw_wb)).caps;
                    {
                        i = (0 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < ((23 as i32)))) { break '__kf_loop_2; }
                            irq = (((((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset((i) as isize))) as *mut sde_encoder_irq);
                            INIT_LIST_HEAD((((&raw mut ((*(irq)).cb).list)) as *mut list_head));
                            (*(irq)).irq_idx = ((22 as i32)).wrapping_neg();
                            (*(irq)).hw_idx = ((22 as i32)).wrapping_neg();
                            ((*(irq)).cb).arg = ((wb_enc) as *mut core::ffi::c_void);
                        }
                    }
                    irq = (((((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset(((10 as i32)) as isize))) as *mut sde_encoder_irq);
                    (*(irq)).name = ((b"wb_done\0".as_ptr()) as *const u8);
                    (*(irq)).hw_idx = (*((*(wb_enc)).hw_wb)).idx;
                    (*(irq)).intr_type = sde_encoder_phys_wb_get_intr_type((*(wb_enc)).hw_wb);
                    (*(irq)).intr_idx = (((10 as i32)) as u32);
                    ((*(irq)).cb).func = Some(sde_encoder_phys_wb_done_irq);
                    irq = (((((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset(((6 as i32)) as isize))) as *mut sde_encoder_irq);
                    (*(irq)).name = ((b"ctl_start\0".as_ptr()) as *const u8);
                    (*(irq)).intr_type = (((27 as i32)) as u32);
                    (*(irq)).intr_idx = (((6 as i32)) as u32);
                    ((*(irq)).cb).func = Some(sde_encoder_phys_wb_ctl_start_irq);
                    irq = (((((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset(((19 as i32)) as isize))) as *mut sde_encoder_irq);
                    (*(irq)).name = ((b"lineptr_irq\0".as_ptr()) as *const u8);
                    (*(irq)).hw_idx = (*((*(wb_enc)).hw_wb)).idx;
                    (*(irq)).intr_type = (((37 as i32)) as u32);
                    (*(irq)).intr_idx = (((19 as i32)) as u32);
                    ((*(irq)).cb).func = Some(sde_encoder_phys_wb_lineptr_irq);
                    if ((!(wb_cfg).is_null()) && (((((*(wb_cfg)).features) & ((8192 as u64)))) != 0)) {
                        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(wb_cfg)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((14 as i32)) as u64), (((((&raw const (*(wb_cfg)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((14 as i32)) as u64), (((((&raw const (*(wb_cfg)).features)) as *const u64)) as *const u64))) as i32) })) != 0 {
                            irq = (((((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset(((17 as i32)) as isize))) as *mut sde_encoder_irq);
                            (*(irq)).name = ((b"pp_cwb2_overflow\0".as_ptr()) as *const u8);
                            (*(irq)).hw_idx = (11 as i32);
                            (*(irq)).intr_type = (((10 as i32)) as u32);
                            (*(irq)).intr_idx = (((17 as i32)) as u32);
                            ((*(irq)).cb).func = Some(sde_encoder_phys_cwb_ovflow);
                        }
                        irq = (((((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset(((16 as i32)) as isize))) as *mut sde_encoder_irq);
                        (*(irq)).name = ((b"pp_cwb0_overflow\0".as_ptr()) as *const u8);
                        (*(irq)).hw_idx = (9 as i32);
                        (*(irq)).intr_type = (((10 as i32)) as u32);
                        (*(irq)).intr_idx = (((16 as i32)) as u32);
                        ((*(irq)).cb).func = Some(sde_encoder_phys_cwb_ovflow);
                    } else {
                        if ((!(wb_cfg).is_null()) && (((((*(wb_cfg)).features) & ((4096 as u64)))) != 0)) {
                            irq = (((((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset(((11 as i32)) as isize))) as *mut sde_encoder_irq);
                            (*(irq)).name = ((b"pp1_overflow\0".as_ptr()) as *const u8);
                            (*(irq)).hw_idx = (2 as i32);
                            (*(irq)).intr_type = (((10 as i32)) as u32);
                            (*(irq)).intr_idx = (((11 as i32)) as u32);
                            ((*(irq)).cb).func = Some(sde_encoder_phys_cwb_ovflow);
                            irq = (((((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset(((12 as i32)) as isize))) as *mut sde_encoder_irq);
                            (*(irq)).name = ((b"pp2_overflow\0".as_ptr()) as *const u8);
                            (*(irq)).hw_idx = (3 as i32);
                            (*(irq)).intr_type = (((10 as i32)) as u32);
                            (*(irq)).intr_idx = (((12 as i32)) as u32);
                            ((*(irq)).cb).func = Some(sde_encoder_phys_cwb_ovflow);
                            irq = (((((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset(((13 as i32)) as isize))) as *mut sde_encoder_irq);
                            (*(irq)).name = ((b"pp3_overflow\0".as_ptr()) as *const u8);
                            (*(irq)).hw_idx = (4 as i32);
                            (*(irq)).intr_type = (((10 as i32)) as u32);
                            (*(irq)).intr_idx = (((13 as i32)) as u32);
                            ((*(irq)).cb).func = Some(sde_encoder_phys_cwb_ovflow);
                            irq = (((((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset(((14 as i32)) as isize))) as *mut sde_encoder_irq);
                            (*(irq)).name = ((b"pp4_overflow\0".as_ptr()) as *const u8);
                            (*(irq)).hw_idx = (5 as i32);
                            (*(irq)).intr_type = (((10 as i32)) as u32);
                            (*(irq)).intr_idx = (((14 as i32)) as u32);
                            ((*(irq)).cb).func = Some(sde_encoder_phys_cwb_ovflow);
                            irq = (((((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset(((15 as i32)) as isize))) as *mut sde_encoder_irq);
                            (*(irq)).name = ((b"pp5_overflow\0".as_ptr()) as *const u8);
                            (*(irq)).hw_idx = (6 as i32);
                            (*(irq)).intr_type = (((10 as i32)) as u32);
                            (*(irq)).intr_idx = (((15 as i32)) as u32);
                            ((*(irq)).cb).func = Some(sde_encoder_phys_cwb_ovflow);
                        }
                    }
                    if (_sde_encoder_phys_wb_init_internal_fb(wb_enc, (875710290 as u32), (((2 as i32)) as u32), (((1 as i32)) as u32), (((6 as i32)) as u32))) != 0 {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][enc:%d, wb:%d] failed to init internal fb\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_wb_init\0".as_ptr()) as *const u8), (3109 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
                        break '__lbl_fail_wb_init;
                    }
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[enc:%d wb:%d] Created wb_phys\n\0".as_ptr()) as *const u8), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(wb_enc).is_null()) && (!((*(wb_enc)).wb_dev).is_null())) { (((*((*(wb_enc)).wb_dev)).wb_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }));
                        } else {
                            (0 as i32);
                        }
                    }
                    return phys_enc;
                } // label: fail_wb_init
            } // label: fail_wb_check
        } // label: fail_mdp_init
        kfree(((wb_enc) as *const core::ffi::c_void));
    } // label: fail_alloc
    return ((__kforge_err_ptr((((ret) as i64)) as i64)) as *mut sde_encoder_phys);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys)
}

