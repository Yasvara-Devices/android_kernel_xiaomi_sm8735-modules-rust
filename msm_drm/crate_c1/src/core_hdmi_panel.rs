// ===========================================================================
// LAYER 1: Module Core Logic — hdmi_panel
// Source: qcom/opensource/display-drivers/msm/hdmi/hdmi_panel.c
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
    pub static hdmi_panel_colorimetry_val: [u32; 11] = unsafe { { let mut __init: [u32; 11] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (((1 as i32)) as u32);
__init[2] = (((2 as i32)) as u32);
__init[3] = (((3 as i32)) as u32);
__init[4] = (((7 as i32)) as u32);
__init[5] = (((11 as i32)) as u32);
__init[6] = (((15 as i32)) as u32);
__init[7] = (((19 as i32)) as u32);
__init[8] = (((23 as i32)) as u32);
__init[9] = (((27 as i32)) as u32);
__init[10] = (((27 as i32)) as u32);
__init } };
}
use __globals::hdmi_panel_colorimetry_val;

// source line 104
#[inline(always)]
unsafe extern "C" fn HDMI_ACTIVE_HSYNC_START(mut val: u32) -> u32 {
    return ((val) & ((((8191 as i32)) as u32)));
}

// source line 112
#[inline(always)]
unsafe extern "C" fn HDMI_ACTIVE_HSYNC_END(mut val: u32) -> u32 {
    return ((((val) << (((16 as i32)) as u32))) & ((((536805376 as i32)) as u32)));
}

// source line 120
#[inline(always)]
unsafe extern "C" fn HDMI_ACTIVE_VSYNC_START(mut val: u32) -> u32 {
    return ((val) & ((((8191 as i32)) as u32)));
}

// source line 128
#[inline(always)]
unsafe extern "C" fn HDMI_ACTIVE_VSYNC_END(mut val: u32) -> u32 {
    return ((((val) << (((16 as i32)) as u32))) & ((((536805376 as i32)) as u32)));
}

// source line 136
#[inline(always)]
unsafe extern "C" fn HDMI_VSYNC_ACTIVE_F2_START(mut val: u32) -> u32 {
    return ((val) & ((((8191 as i32)) as u32)));
}

// source line 144
#[inline(always)]
unsafe extern "C" fn HDMI_VSYNC_ACTIVE_F2_END(mut val: u32) -> u32 {
    return ((((val) << (((16 as i32)) as u32))) & ((((8191 as i32)) as u32)));
}

// source line 152
#[inline(always)]
unsafe extern "C" fn HDMI_TOTAL_H_TOTAL(mut val: u32) -> u32 {
    return ((val) & ((((8191 as i32)) as u32)));
}

// source line 160
#[inline(always)]
unsafe extern "C" fn HDMI_TOTAL_V_TOTAL(mut val: u32) -> u32 {
    return ((((val) << (((16 as i32)) as u32))) & ((((536805376 as i32)) as u32)));
}

// source line 168
#[inline(always)]
unsafe extern "C" fn HDMI_VSYNC_TOTAL_F2_V_TOTAL(mut val: u32) -> u32 {
    return ((val) & ((((8191 as i32)) as u32)));
}

// source line 174
#[inline(always)]
unsafe extern "C" fn HDMI_AVI_INFO(mut i0: u32) -> u32 {
    return (((((108 as i32)) as u32)).wrapping_add((((((4 as i32)) as u32)).wrapping_mul(i0))));
}

// source line 179
#[inline(always)]
unsafe extern "C" fn HDMI_GENERIC0(mut i0: u32) -> u32 {
    return (((((136 as i32)) as u32)).wrapping_add((((((4 as i32)) as u32)).wrapping_mul(i0))));
}

// source line 184
#[inline(always)]
unsafe extern "C" fn HDMI_GENERIC1(mut i0: u32) -> u32 {
    return (((((168 as i32)) as u32)).wrapping_add((((((4 as i32)) as u32)).wrapping_mul(i0))));
}

// source line 189
#[inline(always)]
unsafe extern "C" fn hdmi_panel_update_pps(mut hdmi_panel: *mut hdmi_panel, mut pps_cmd: *mut u8) {
}

// source line 194
#[inline(always)]
unsafe extern "C" fn hdmi_panel_set_colorspace(mut hdmi_panel: *mut hdmi_panel, mut colorspace: u32) -> i32 {
    return (0 as i32);
}

// source line 200
#[inline(always)]
unsafe extern "C" fn hdmi_pabel_get_panel_on(mut hdmi_panel: *mut hdmi_panel) -> i32 {
    return (0 as i32);
}

// source line 205
unsafe extern "C" fn hdmi_panel_avi_infoframe_colorimetry(mut frame: *mut hdmi_avi_infoframe, mut conn_state: *const drm_connector_state) {
    let mut colorimetry_val: u32 = 0 as u32;
    let mut colorimetry_index: u32 = (((*(conn_state)).colorspace) & ((((511 as i32)) as u32)));
    if ((((colorimetry_index) as u64)) >= ((11 as u64))) {
        colorimetry_val = (0 as u32);
    } else {
        colorimetry_val = (*((((&raw const (hdmi_panel_colorimetry_val))) as *const u32)).wrapping_offset((colorimetry_index) as isize));
    }
    (*(frame)).colorimetry = ((colorimetry_val) & ((((3 as i32)) as u32)));
    (*(frame)).extended_colorimetry = ((((colorimetry_val) >> (((2 as i32)) as u32))) & ((((7 as i32)) as u32)));
}

// source line 223
unsafe extern "C" fn hdmi_panel_avi_infoframe_bars(mut frame: *mut hdmi_avi_infoframe, mut conn_state: *const drm_connector_state) {
    (*(frame)).right_bar = (((((*(conn_state)).tv).margins).right) as u16);
    (*(frame)).left_bar = (((((*(conn_state)).tv).margins).left) as u16);
    (*(frame)).top_bar = (((((*(conn_state)).tv).margins).top) as u16);
    (*(frame)).bottom_bar = (((((*(conn_state)).tv).margins).bottom) as u16);
}

// source line 232
unsafe extern "C" fn _hdmi_panel_config_avi_iframe(mut panel: *mut hdmi_panel_private, mut buffer: *mut u8) {
    let mut reg_val: u32 = 0 as u32;
    let mut checksum: u8 = 0 as u8;
    let mut avi_frame: *mut u8 = ((((buffer).wrapping_offset(((4 as i32)) as isize))) as *mut u8);
    checksum = (*(buffer).wrapping_offset(((3 as i32)) as isize));
    reg_val = ((((((((((checksum) as i32)) | ((((((*(avi_frame).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((((*(avi_frame).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*(avi_frame).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))))) as u32);
    { writel_relaxed(reg_val, (((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset((HDMI_AVI_INFO((0 as u32))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    reg_val = (((((((((((*(avi_frame).wrapping_offset(((3 as i32)) as isize))) as i32)) | ((((((*(avi_frame).wrapping_offset(((4 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((((*(avi_frame).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*(avi_frame).wrapping_offset(((6 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))))) as u32);
    { writel_relaxed(reg_val, (((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset((HDMI_AVI_INFO((((1 as i32)) as u32))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    reg_val = (((((((((((*(avi_frame).wrapping_offset(((7 as i32)) as isize))) as i32)) | ((((((*(avi_frame).wrapping_offset(((8 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((((*(avi_frame).wrapping_offset(((9 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*(avi_frame).wrapping_offset(((10 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))))) as u32);
    { writel_relaxed(reg_val, (((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset((HDMI_AVI_INFO((((2 as i32)) as u32))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    reg_val = (((((((((*(avi_frame).wrapping_offset(((11 as i32)) as isize))) as i32)) | ((((((*(avi_frame).wrapping_offset(((12 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((((*(buffer).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))))) as u32);
    { writel_relaxed(reg_val, (((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset((HDMI_AVI_INFO((((3 as i32)) as u32))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
}

// source line 264
unsafe extern "C" fn _hdmi_panel_config_vs_iframe(mut panel: *mut hdmi_panel_private, mut frame: *mut hdmi_vendor_infoframe, mut buffer: *mut u8) {
    let mut reg_val: u32 = (((((((((((((*(frame)).s3d_struct) << (((24 as i32)) as u32))) | ((((((*(frame)).vic) as i32)) << (((16 as i32)) as u32))))) | ((((((*(buffer).wrapping_offset(((3 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((((*(buffer).wrapping_offset(((7 as i32)) as isize))) as i32)) << (((5 as i32)) as u32))))) | ((((*(buffer).wrapping_offset(((2 as i32)) as isize))) as i32)))) as u32);
    { writel_relaxed(reg_val, (((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset(((364 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
}

// source line 278
unsafe extern "C" fn _hdmi_panel_config_spd_iframe(mut panel: *mut hdmi_panel_private, mut buffer: *mut u8) {
    let mut i: i32 = 0 as i32;
    let mut packet_payload: u32 = 0 as u32;
    let mut packet_header: u32 = 0 as u32;
    packet_header = (((((((((*(buffer).wrapping_offset(((0 as i32)) as isize))) as i32)) | ((((((((*(buffer).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((127 as i32)))) << (((8 as i32)) as u32))))) | ((((((((*(buffer).wrapping_offset(((2 as i32)) as isize))) as i32)) & ((127 as i32)))) << (((16 as i32)) as u32))))) as u32);
    { writel_relaxed(packet_header, (((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset(((164 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
            packet_payload = (((((((((((*(buffer).wrapping_offset(((((3 as i32)).wrapping_add(((i).wrapping_mul((4 as i32)))))) as isize))) as i32)) | ((((((((*(buffer).wrapping_offset(((((4 as i32)).wrapping_add(((i).wrapping_mul((4 as i32)))))) as isize))) as i32)) & ((127 as i32)))) << (((8 as i32)) as u32))))) | ((((((((*(buffer).wrapping_offset(((((5 as i32)).wrapping_add(((i).wrapping_mul((4 as i32)))))) as isize))) as i32)) & ((127 as i32)))) << (((16 as i32)) as u32))))) | ((((((((*(buffer).wrapping_offset(((((6 as i32)).wrapping_add(((i).wrapping_mul((4 as i32)))))) as isize))) as i32)) & ((127 as i32)))) << (((24 as i32)) as u32))))) as u32);
            { writel_relaxed(packet_payload, (((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset((HDMI_GENERIC1(((i) as u32))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
        }
    }
    packet_payload = (((((((((*(buffer).wrapping_offset(((27 as i32)) as isize))) as i32)) & ((127 as i32)))) | ((((((((*(buffer).wrapping_offset(((28 as i32)) as isize))) as i32)) & ((127 as i32)))) << (((8 as i32)) as u32))))) as u32);
    { writel_relaxed(packet_payload, (((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset((HDMI_GENERIC1((((6 as i32)) as u32))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
}

// source line 303
unsafe extern "C" fn _hdmi_panel_config_mode(mut panel: *mut hdmi_panel_private) {
    let mut frame_ctrl: u32 = (0 as u32);
    let mut pinfo: *mut hdmi_panel_info = (((&raw mut ((*(panel)).hdmi_panel).pinfo)) as *mut hdmi_panel_info);
    { writel_relaxed(((HDMI_TOTAL_H_TOTAL((((*(pinfo)).htotal).wrapping_sub((((1 as i32)) as u32))))) | (HDMI_TOTAL_V_TOTAL((((*(pinfo)).vtotal).wrapping_sub((((1 as i32)) as u32)))))), (((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset(((704 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { writel_relaxed(((HDMI_ACTIVE_HSYNC_START((*(pinfo)).h_start)) | (HDMI_ACTIVE_HSYNC_END((*(pinfo)).h_end))), (((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset(((692 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    { writel_relaxed(((HDMI_ACTIVE_VSYNC_START((*(pinfo)).v_start)) | (HDMI_ACTIVE_VSYNC_END((*(pinfo)).v_end))), (((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset(((696 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    if (*(pinfo)).interlace {
        { writel_relaxed(HDMI_VSYNC_TOTAL_F2_V_TOTAL((*(pinfo)).vtotal), (((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset(((708 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
        { writel_relaxed(((HDMI_VSYNC_ACTIVE_F2_START((((*(pinfo)).v_start).wrapping_add((((1 as i32)) as u32))))) | (HDMI_VSYNC_ACTIVE_F2_END((((*(pinfo)).v_end).wrapping_add((((1 as i32)) as u32)))))), (((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset(((700 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    } else {
        { writel_relaxed(HDMI_VSYNC_TOTAL_F2_V_TOTAL((0 as u32)), (((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset(((708 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
        { writel_relaxed(((HDMI_VSYNC_ACTIVE_F2_START((0 as u32))) | (HDMI_VSYNC_ACTIVE_F2_END((0 as u32)))), (((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset(((700 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    }
    if (((*(pinfo)).v_active) == ((((480 as i32)) as u32))) {
        if ((*(pinfo)).h_active_low) != 0 {
            { let __old = frame_ctrl; let __nv = (__old | ((((536870912 as i32)) as u32))); frame_ctrl = __nv; __nv };
        }
        if ((*(pinfo)).v_active_low) != 0 {
            { let __old = frame_ctrl; let __nv = (__old | ((((268435456 as i32)) as u32))); frame_ctrl = __nv; __nv };
        }
    }
    if (*(pinfo)).interlace {
        { let __old = frame_ctrl; let __nv = (__old | ((2147483648 as u32))); frame_ctrl = __nv; __nv };
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]frame_ctrl=0x%08x\0".as_ptr()) as *const u8), (*(get_current())).pid, frame_ctrl);
        } else {
            (0 as i32);
        }
    }
    { writel_relaxed(frame_ctrl, (((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset(((712 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
}

// source line 351
unsafe extern "C" fn _hdmi_panel_manage_deep_color(mut panel: *mut hdmi_panel_private, mut deep_color_en: bool) {
    let mut hdmi_ctrl_reg: u32 = 0 as u32;
    let mut vbi_pkt_reg: u32 = 0 as u32;
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]Deep Color: %s\0".as_ptr()) as *const u8), (*(get_current())).pid, (if (((deep_color_en) as i32)) != 0 { ((b"On\0".as_ptr()) as *mut u8) } else { ((b"Off\0".as_ptr()) as *mut u8) }));
        } else {
            (0 as i32);
        }
    }
    if deep_color_en {
        hdmi_ctrl_reg = { readl_relaxed((((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset(((0 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void)) };
        { let __old = hdmi_ctrl_reg; let __nv = (__old | ((((134217728 as u64)) as u32))); hdmi_ctrl_reg = __nv; __nv };
        { let __old = hdmi_ctrl_reg; let __nv = (__old | ((((16777216 as u64)) as u32))); hdmi_ctrl_reg = __nv; __nv };
        { writel_relaxed(hdmi_ctrl_reg, (((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset(((0 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
        vbi_pkt_reg = { readl_relaxed((((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset(((40 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void)) };
        { let __old = vbi_pkt_reg; let __nv = (__old | ((((48 as u64)) as u32))); vbi_pkt_reg = __nv; __nv };
        { writel_relaxed(vbi_pkt_reg, (((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset(((40 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    } else {
        hdmi_ctrl_reg = { readl_relaxed((((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset(((0 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void)) };
        { let __old = hdmi_ctrl_reg; let __nv = (__old & ((((!((134217728 as u64)))) as u32))); hdmi_ctrl_reg = __nv; __nv };
        { let __old = hdmi_ctrl_reg; let __nv = (__old & ((((!((16777216 as u64)))) as u32))); hdmi_ctrl_reg = __nv; __nv };
        { writel_relaxed(hdmi_ctrl_reg, (((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset(((0 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
        vbi_pkt_reg = { readl_relaxed((((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset(((40 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void)) };
        { let __old = vbi_pkt_reg; let __nv = (__old & ((((!((48 as u64)))) as u32))); vbi_pkt_reg = __nv; __nv };
        { writel_relaxed(vbi_pkt_reg, (((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset(((40 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    }
}

// source line 402
unsafe extern "C" fn _hdmi_panel_hdr_set_checksum(mut meta: *mut drm_msm_ext_hdr_metadata) -> u8 {
    let mut i: u8 = 0 as u8;
    let mut checksum: u8 = (0 as u8);
    let mut ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buff: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut length: u32 = 0 as u32;
    let mut size: u32 = 0 as u32;
    let mut type_code: u32 = (((135 as i32)) as u32);
    let mut version: u32 = (((1 as i32)) as u32);
    let mut descriptor_id: u32 = (0 as u32);
    length = (((26 as i32)) as u32);
    size = ((length).wrapping_add((((4 as i32)) as u32)));
    buff = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!(buff).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid input\0".as_ptr()) as *const u8), ((b"_hdmi_panel_hdr_set_checksum\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return checksum;
    }
    ptr = buff;
    (*(buff).wrapping_offset(((0 as i32)) as isize)) = ((type_code) as u8);
    (*(buff).wrapping_offset(((1 as i32)) as isize)) = ((version) as u8);
    (*(buff).wrapping_offset(((2 as i32)) as isize)) = ((length) as u8);
    (*(buff).wrapping_offset(((3 as i32)) as isize)) = (0 as u8);
    { let __old = buff; let __nv = __old.wrapping_offset(((4 as i32)) as isize); buff = __nv; __nv };
    (*(buff).wrapping_offset(((0 as i32)) as isize)) = (((*(meta)).eotf) as u8);
    (*(buff).wrapping_offset(((1 as i32)) as isize)) = ((descriptor_id) as u8);
    (*(buff).wrapping_offset(((2 as i32)) as isize)) = (((((*((((&raw mut (*(meta)).display_primaries_x)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((255 as i32)) as u32)))) as u8);
    (*(buff).wrapping_offset(((3 as i32)) as isize)) = (((((*((((&raw mut (*(meta)).display_primaries_x)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) >> (((8 as i32)) as u32))) as u8);
    (*(buff).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(meta)).display_primaries_x)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((((255 as i32)) as u32)))) as u8);
    (*(buff).wrapping_offset(((5 as i32)) as isize)) = (((((*((((&raw mut (*(meta)).display_primaries_x)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) >> (((8 as i32)) as u32))) as u8);
    (*(buff).wrapping_offset(((6 as i32)) as isize)) = (((((*((((&raw mut (*(meta)).display_primaries_x)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) & ((((255 as i32)) as u32)))) as u8);
    (*(buff).wrapping_offset(((7 as i32)) as isize)) = (((((*((((&raw mut (*(meta)).display_primaries_x)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) >> (((8 as i32)) as u32))) as u8);
    (*(buff).wrapping_offset(((8 as i32)) as isize)) = (((((*((((&raw mut (*(meta)).display_primaries_y)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((255 as i32)) as u32)))) as u8);
    (*(buff).wrapping_offset(((9 as i32)) as isize)) = (((((*((((&raw mut (*(meta)).display_primaries_y)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) >> (((8 as i32)) as u32))) as u8);
    (*(buff).wrapping_offset(((10 as i32)) as isize)) = (((((*((((&raw mut (*(meta)).display_primaries_y)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((((255 as i32)) as u32)))) as u8);
    (*(buff).wrapping_offset(((11 as i32)) as isize)) = (((((*((((&raw mut (*(meta)).display_primaries_y)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) >> (((8 as i32)) as u32))) as u8);
    (*(buff).wrapping_offset(((12 as i32)) as isize)) = (((((*((((&raw mut (*(meta)).display_primaries_y)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) & ((((255 as i32)) as u32)))) as u8);
    (*(buff).wrapping_offset(((13 as i32)) as isize)) = (((((*((((&raw mut (*(meta)).display_primaries_y)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) >> (((8 as i32)) as u32))) as u8);
    (*(buff).wrapping_offset(((14 as i32)) as isize)) = (((((*(meta)).white_point_x) & ((((255 as i32)) as u32)))) as u8);
    (*(buff).wrapping_offset(((15 as i32)) as isize)) = (((((*(meta)).white_point_x) >> (((8 as i32)) as u32))) as u8);
    (*(buff).wrapping_offset(((16 as i32)) as isize)) = (((((*(meta)).white_point_y) & ((((255 as i32)) as u32)))) as u8);
    (*(buff).wrapping_offset(((17 as i32)) as isize)) = (((((*(meta)).white_point_y) >> (((8 as i32)) as u32))) as u8);
    (*(buff).wrapping_offset(((18 as i32)) as isize)) = (((((*(meta)).max_luminance) & ((((255 as i32)) as u32)))) as u8);
    (*(buff).wrapping_offset(((19 as i32)) as isize)) = (((((*(meta)).max_luminance) >> (((8 as i32)) as u32))) as u8);
    (*(buff).wrapping_offset(((20 as i32)) as isize)) = (((((*(meta)).min_luminance) & ((((255 as i32)) as u32)))) as u8);
    (*(buff).wrapping_offset(((21 as i32)) as isize)) = (((((*(meta)).min_luminance) >> (((8 as i32)) as u32))) as u8);
    (*(buff).wrapping_offset(((22 as i32)) as isize)) = (((((*(meta)).max_content_light_level) & ((((255 as i32)) as u32)))) as u8);
    (*(buff).wrapping_offset(((23 as i32)) as isize)) = (((((*(meta)).max_content_light_level) >> (((8 as i32)) as u32))) as u8);
    (*(buff).wrapping_offset(((24 as i32)) as isize)) = (((((*(meta)).max_average_light_level) & ((((255 as i32)) as u32)))) as u8);
    (*(buff).wrapping_offset(((25 as i32)) as isize)) = (((((*(meta)).max_average_light_level) >> (((8 as i32)) as u32))) as u8);
    print_hex_dump_debug(((b"[HDR InfoFrame]: \0".as_ptr()) as *const u8), (0 as i32), (16 as i32), (16 as i32), ((buff) as *const core::ffi::c_void), ((size) as u64), ((0 as i32)) != 0);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (size))) { break '__kf_loop_1; }
            { let __old = checksum; let __nv = __old.wrapping_add((((((*(ptr).wrapping_offset((i) as isize))) as i32)) as u8)); checksum = __nv; __nv };
        }
    }
    kfree(((buff) as *const core::ffi::c_void));
    return (((((256 as i32)).wrapping_sub(((checksum) as i32)))) as u8);
}

// source line 484
unsafe extern "C" fn _hdmi_panel_config_hdr_iframe(mut panel: *mut hdmi_panel_private, mut meta: *mut drm_msm_ext_hdr_metadata) {
    let mut packet_payload: u32 = (0 as u32);
    let mut packet_header: u32 = (0 as u32);
    let mut packet_control: u32 = (0 as u32);
    let mut type_code: u32 = (((135 as i32)) as u32);
    let mut version: u32 = (((1 as i32)) as u32);
    let mut length: u32 = (((26 as i32)) as u32);
    let mut checksum: u8 = 0 as u8;
    let mut connector: *mut drm_connector = (*(panel)).connector;
    packet_control = { readl_relaxed((((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset(((52 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void)) };
    { let __old = packet_control; let __nv = (__old | ((((65536 as u64)) as u32))); packet_control = __nv; __nv };
    { writel_relaxed(packet_control, (((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset(((52 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    packet_control = { readl_relaxed((((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset(((52 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void)) };
    { let __old = packet_control; let __nv = (__old | ((((2 as u64)) as u32))); packet_control = __nv; __nv };
    { writel_relaxed(packet_control, (((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset(((52 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    packet_header = ((((type_code) | (((version) << (((8 as i32)) as u32))))) | (((length) << (((16 as i32)) as u32))));
    { writel_relaxed(packet_header, (((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset(((132 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    checksum = _hdmi_panel_hdr_set_checksum(meta);
    packet_payload = (((((*(meta)).eotf) << (((8 as i32)) as u32))) | (((checksum) as u32)));
    packet_payload = (((((((((*((((&raw mut (*(meta)).display_primaries_x)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) >> (((8 as i32)) as u32))) | ((((((*((((&raw mut (*(meta)).display_primaries_y)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((255 as i32)) as u32)))) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut (*(meta)).display_primaries_y)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) >> (((8 as i32)) as u32))) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut (*(meta)).display_primaries_x)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((((255 as i32)) as u32)))) << (((24 as i32)) as u32))));
    { writel_relaxed(packet_payload, (((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset((HDMI_GENERIC0((((1 as i32)) as u32))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    packet_payload = (((((((((*((((&raw mut (*(meta)).display_primaries_x)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) >> (((8 as i32)) as u32))) | ((((((*((((&raw mut (*(meta)).display_primaries_y)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((((255 as i32)) as u32)))) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut (*(meta)).display_primaries_y)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) >> (((8 as i32)) as u32))) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut (*(meta)).display_primaries_x)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) & ((((255 as i32)) as u32)))) << (((24 as i32)) as u32))));
    { writel_relaxed(packet_payload, (((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset((HDMI_GENERIC0((((2 as i32)) as u32))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    packet_payload = (((((((((*((((&raw mut (*(meta)).display_primaries_x)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) >> (((8 as i32)) as u32))) | ((((((*((((&raw mut (*(meta)).display_primaries_y)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) & ((((255 as i32)) as u32)))) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut (*(meta)).display_primaries_y)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) >> (((8 as i32)) as u32))) << (((16 as i32)) as u32))))) | ((((((*(meta)).white_point_x) & ((((255 as i32)) as u32)))) << (((24 as i32)) as u32))));
    { writel_relaxed(packet_payload, (((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset((HDMI_GENERIC0((((3 as i32)) as u32))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    packet_payload = (((((((((*(meta)).white_point_x) >> (((8 as i32)) as u32))) | ((((((*(meta)).white_point_y) & ((((255 as i32)) as u32)))) << (((8 as i32)) as u32))))) | ((((((*(meta)).white_point_y) >> (((8 as i32)) as u32))) << (((16 as i32)) as u32))))) | ((((((*(meta)).max_luminance) & ((((255 as i32)) as u32)))) << (((24 as i32)) as u32))));
    { writel_relaxed(packet_payload, (((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset((HDMI_GENERIC0((((4 as i32)) as u32))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    packet_payload = (((((((((*(meta)).max_luminance) >> (((8 as i32)) as u32))) | ((((((*(meta)).min_luminance) & ((((255 as i32)) as u32)))) << (((8 as i32)) as u32))))) | ((((((*(meta)).min_luminance) >> (((8 as i32)) as u32))) << (((16 as i32)) as u32))))) | ((((((*(meta)).max_content_light_level) & ((((255 as i32)) as u32)))) << (((24 as i32)) as u32))));
    { writel_relaxed(packet_payload, (((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset((HDMI_GENERIC0((((5 as i32)) as u32))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    packet_payload = (((((((*(meta)).max_content_light_level) >> (((8 as i32)) as u32))) | ((((((*(meta)).max_average_light_level) & ((((255 as i32)) as u32)))) << (((8 as i32)) as u32))))) | ((((((*(meta)).max_average_light_level) >> (((8 as i32)) as u32))) << (((16 as i32)) as u32))));
    { writel_relaxed(packet_payload, (((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset((HDMI_GENERIC0((((6 as i32)) as u32))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
}

// source line 577
unsafe extern "C" fn _hdmi_panel_flush_hdr_iframe(mut panel: *mut hdmi_panel_private) {
    let mut packet_control: u32 = 0 as u32;
    packet_control = { readl_relaxed((((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset(((52 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void)) };
    { let __old = packet_control; let __nv = (__old | ((((4 as u64)) as u32))); packet_control = __nv; __nv };
    { writel_relaxed(packet_control, (((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset(((52 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    packet_control = { readl_relaxed((((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset(((52 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void)) };
    { let __old = packet_control; let __nv = (__old & ((((!((4 as u64)))) as u32))); packet_control = __nv; __nv };
    { writel_relaxed(packet_control, (((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset(((52 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    packet_control = { readl_relaxed((((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset(((52 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void)) };
    { let __old = packet_control; let __nv = (__old | ((((1 as u64)) as u32))); packet_control = __nv; __nv };
    { writel_relaxed(packet_control, (((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset(((52 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]OK\0".as_ptr()) as *const u8), (*(get_current())).pid);
        } else {
            (0 as i32);
        }
    }
}

// source line 599
unsafe extern "C" fn _hdmi_panel_manage_iframe(mut panel: *mut hdmi_panel_private) {
    let mut reg_val: u32 = 0 as u32;
    reg_val = { readl_relaxed((((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset(((44 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void)) };
    { let __old = reg_val; let __nv = (__old | ((((12291 as u64)) as u32))); reg_val = __nv; __nv };
    { writel_relaxed(reg_val, (((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset(((44 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    reg_val = { readl_relaxed((((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset(((48 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void)) };
    { let __old = reg_val; let __nv = (__old & ((((!((1056964671 as i32)))) as u32))); reg_val = __nv; __nv };
    { let __old = reg_val; let __nv = (__old | ((((50331649 as i32)) as u32))); reg_val = __nv; __nv };
    { writel_relaxed(reg_val, (((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset(((48 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    reg_val = { readl_relaxed((((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset(((52 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void)) };
    { let __old = reg_val; let __nv = (__old | ((((16777264 as i32)) as u32))); reg_val = __nv; __nv };
    { writel_relaxed(reg_val, (((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset(((52 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
}

// source line 628
unsafe extern "C" fn _hdmi_panel_manage_ctrl(mut panel: *mut hdmi_panel_private, mut en: bool) {
    let mut reg_val: u32 = 0 as u32;
    reg_val = { readl_relaxed((((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset(((0 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void)) };
    if en {
        { let __old = reg_val; let __nv = (__old | ((((1 as i32)) as u32))); reg_val = __nv; __nv };
        if (!((*(panel)).is_hdmi_mode)) {
            { let __old = reg_val; let __nv = (__old | ((((2 as i32)) as u32))); reg_val = __nv; __nv };
            { writel_relaxed(reg_val, (((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset(((0 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
            { let __old = reg_val; let __nv = (__old & ((((!((2 as i32)))) as u32))); reg_val = __nv; __nv };
        } else {
            _hdmi_panel_manage_iframe(panel);
            { let __old = reg_val; let __nv = (__old | ((((2 as i32)) as u32))); reg_val = __nv; __nv };
        }
    } else {
        { let __old = reg_val; let __nv = (__old & ((((!((1 as i32)))) as u32))); reg_val = __nv; __nv };
    }
    { writel_relaxed(reg_val, (((((((*((*(panel)).io_data)).io).base) as *mut u8).wrapping_offset(((0 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]HDMI Core: %s, HDMI_CTRL=0x%08x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (if (((en) as i32)) != 0 { ((b"Enable\0".as_ptr()) as *mut u8) } else { ((b"Disable\0".as_ptr()) as *mut u8) }), reg_val);
        } else {
            (0 as i32);
        }
    }
}

// source line 666
unsafe extern "C" fn hdmi_panel_check_mode_hdmi(mut pinfo: *mut hdmi_panel_info) -> bool {
    if (((((*(pinfo)).h_active) == ((((640 as i32)) as u32)))) && ((((*(pinfo)).v_active) == ((((480 as i32)) as u32))))) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 674
unsafe extern "C" fn hdmi_panel_get_modes(mut hdmi_panel: *mut hdmi_panel, mut connector: *mut drm_connector) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((!(!(hdmi_panel).is_null()))) || ((!(!(connector).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid input\0".as_ptr()) as *const u8), ((b"hdmi_panel_get_modes\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((!((*(hdmi_panel)).edid_ctrl).is_null()) && (!((*((*(hdmi_panel)).edid_ctrl)).edid).is_null())) {
        rc = _sde_edid_update_modes(connector, (((*(hdmi_panel)).edid_ctrl) as *mut core::ffi::c_void));
    }
    return rc;
}

// source line 693
unsafe extern "C" fn hdmi_panel_set_avi_infoframe(mut panel: *mut hdmi_panel_private, mut mode: *const drm_display_mode) {
    let mut connector: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut frame: hdmi_infoframe = core::mem::zeroed::<hdmi_infoframe>();
    let mut conn_state: drm_connector_state = { let mut __init: drm_connector_state = core::mem::zeroed();
__init.connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
__init };
    let mut buffer: [u8; 17] = { let mut __init: [u8; 17] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut ret: i32 = 0 as i32;
    if (((!(!(mode).is_null()))) || ((!(!(panel).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid input\0".as_ptr()) as *const u8), ((b"hdmi_panel_set_avi_infoframe\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return;
    }
    connector = (*(panel)).connector;
    (conn_state).colorspace = (*((*(connector)).state)).colorspace;
    ret = drm_hdmi_avi_infoframe_from_display_mode((((&raw mut (frame).avi)) as *mut hdmi_avi_infoframe), ((connector) as *const drm_connector), mode);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]HDMI AVI Infoframe configuration failed: %i\0".as_ptr()) as *const u8), ((b"hdmi_panel_set_avi_infoframe\0".as_ptr()) as *const u8), (*(get_current())).pid, ret) };
        return;
    }
    hdmi_panel_avi_infoframe_bars((((&raw mut (frame).avi)) as *mut hdmi_avi_infoframe), (((((&raw mut (conn_state))) as *mut drm_connector_state)) as *const drm_connector_state));
    hdmi_panel_avi_infoframe_colorimetry((((&raw mut (frame).avi)) as *mut hdmi_avi_infoframe), (((((&raw mut (conn_state))) as *mut drm_connector_state)) as *const drm_connector_state));
    drm_hdmi_avi_infoframe_quant_range((((&raw mut (frame).avi)) as *mut hdmi_avi_infoframe), ((connector) as *const drm_connector), mode, (((1 as i32)) as u32));
    ret = ((hdmi_infoframe_pack((((&raw mut (frame))) as *mut hdmi_infoframe), (((((&raw mut (buffer))) as *mut u8)) as *mut core::ffi::c_void), (17u64))) as i32);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]failed to pack AVI infoframe: %i\0".as_ptr()) as *const u8), ((b"hdmi_panel_set_avi_infoframe\0".as_ptr()) as *const u8), (*(get_current())).pid, ret) };
        return;
    }
    print_hex_dump_debug(((b"[AVI InfoFrame]: \0".as_ptr()) as *const u8), (0 as i32), (16 as i32), (16 as i32), (((((&raw mut (buffer))) as *mut u8)) as *const core::ffi::c_void), (17u64), ((0 as i32)) != 0);
    _hdmi_panel_config_avi_iframe(panel, (((&raw mut (buffer))) as *mut u8));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]OK\0".as_ptr()) as *const u8), (*(get_current())).pid);
        } else {
            (0 as i32);
        }
    }
}

// source line 738
unsafe extern "C" fn hdmi_panel_set_vs_infoframe(mut panel: *mut hdmi_panel_private, mut mode: *const drm_display_mode) {
    let mut ret: i32 = 0 as i32;
    let mut frame: hdmi_vendor_infoframe = core::mem::zeroed::<hdmi_vendor_infoframe>();
    let mut buffer: [u8; 8] = { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut connector: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    if (((!(!(panel).is_null()))) || ((!(!(mode).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid input\0".as_ptr()) as *const u8), ((b"hdmi_panel_set_vs_infoframe\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return;
    }
    connector = (*(panel)).connector;
    ret = drm_hdmi_vendor_infoframe_from_display_mode((((&raw mut (frame))) as *mut hdmi_vendor_infoframe), ((connector) as *const drm_connector), mode);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]HDMI VENDOR Infoframe configuration failed: %i\0".as_ptr()) as *const u8), ((b"hdmi_panel_set_vs_infoframe\0".as_ptr()) as *const u8), (*(get_current())).pid, ret) };
        return;
    }
    ret = ((hdmi_vendor_infoframe_pack((((&raw mut (frame))) as *mut hdmi_vendor_infoframe), (((((&raw mut (buffer))) as *mut u8)) as *mut core::ffi::c_void), (8u64))) as i32);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]failed to pack Vendor infoframe: %i\0".as_ptr()) as *const u8), ((b"hdmi_panel_set_vs_infoframe\0".as_ptr()) as *const u8), (*(get_current())).pid, ret) };
        return;
    }
    print_hex_dump_debug(((b"[VENDOR InfoFrame]: \0".as_ptr()) as *const u8), (0 as i32), (16 as i32), (16 as i32), (((((&raw mut (buffer))) as *mut u8)) as *const core::ffi::c_void), (8u64), ((0 as i32)) != 0);
    _hdmi_panel_config_vs_iframe(panel, (((&raw mut (frame))) as *mut hdmi_vendor_infoframe), (((&raw mut (buffer))) as *mut u8));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]OK\0".as_ptr()) as *const u8), (*(get_current())).pid);
        } else {
            (0 as i32);
        }
    }
}

// source line 775
unsafe extern "C" fn hdmi_panel_set_spd_infoframe(mut panel: *mut hdmi_panel_private) {
    let mut buffer: [u8; 29] = { let mut __init: [u8; 29] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut frame: hdmi_spd_infoframe = core::mem::zeroed::<hdmi_spd_infoframe>();
    let mut ret: i32 = 0 as i32;
    if (!(!(panel).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid input\0".as_ptr()) as *const u8), ((b"hdmi_panel_set_spd_infoframe\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return;
    }
    ret = hdmi_spd_infoframe_init((((&raw mut (frame))) as *mut hdmi_spd_infoframe), ((b"unknown\0".as_ptr()) as *const u8), ((b"msm\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]HDMI SPD Infoframe configuration failed: %i\0".as_ptr()) as *const u8), ((b"hdmi_panel_set_spd_infoframe\0".as_ptr()) as *const u8), (*(get_current())).pid, ret) };
        return;
    }
    ret = ((hdmi_spd_infoframe_pack((((&raw mut (frame))) as *mut hdmi_spd_infoframe), (((((&raw mut (buffer))) as *mut u8)) as *mut core::ffi::c_void), (29u64))) as i32);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]failed to pack SPD infoframe: %i\0".as_ptr()) as *const u8), ((b"hdmi_panel_set_spd_infoframe\0".as_ptr()) as *const u8), (*(get_current())).pid, ret) };
        return;
    }
    print_hex_dump_debug(((b"[SPD InfoFrame]: \0".as_ptr()) as *const u8), (0 as i32), (16 as i32), (16 as i32), (((((&raw mut (buffer))) as *mut u8)) as *const core::ffi::c_void), (29u64), ((0 as i32)) != 0);
    _hdmi_panel_config_spd_iframe(panel, (((&raw mut (buffer))) as *mut u8));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]OK\0".as_ptr()) as *const u8), (*(get_current())).pid);
        } else {
            (0 as i32);
        }
    }
}

// source line 808
unsafe extern "C" fn hdmi_panel_setup_hdr(mut hdmi_panel: *mut hdmi_panel, mut hdr_meta: *mut drm_msm_ext_hdr_metadata, mut dhdr_update: bool, mut core_clk_rate: u64, mut flush: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut panel: *mut hdmi_panel_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_panel_private);
    if (((!(!(hdmi_panel).is_null()))) || ((!(!(hdr_meta).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid input\0".as_ptr()) as *const u8), ((b"hdmi_panel_setup_hdr\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return ((22 as i32)).wrapping_neg();
    }
    panel = { {
}
(((((((hdmi_panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_panel_private) };
    (*(panel)).hdr_state = (*(hdr_meta)).hdr_state;
    _hdmi_panel_config_hdr_iframe(panel, hdr_meta);
    if flush {
        _hdmi_panel_flush_hdr_iframe(panel);
    }
    return rc;
}

// source line 832
unsafe extern "C" fn hdmi_panel_save_mode(mut pinfo: *mut hdmi_panel_info, mut mode: *const drm_display_mode) {
    let mut hdmi_panel: *mut hdmi_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_panel);
    let mut num_components: u32 = (((24 as i32)) as u32);
    hdmi_panel = { {
}
(((((((pinfo) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_panel) };
    (*(pinfo)).htotal = (((*(mode)).htotal) as u32);
    (*(pinfo)).vtotal = (((*(mode)).vtotal) as u32);
    (*(pinfo)).h_active = (((*(mode)).hdisplay) as u32);
    (*(pinfo)).h_skew = (((*(mode)).hskew) as u32);
    (*(pinfo)).h_front_porch = (((((((*(mode)).hsync_start) as i32)).wrapping_sub((((*(mode)).hdisplay) as i32)))) as u32);
    (*(pinfo)).h_back_porch = (((((((*(mode)).htotal) as i32)).wrapping_sub((((*(mode)).hsync_end) as i32)))) as u32);
    (*(pinfo)).h_start = (((((((*(mode)).htotal) as i32)).wrapping_sub((((*(mode)).hsync_start) as i32)))) as u32);
    (*(pinfo)).h_end = (((((((((*(mode)).htotal) as i32)).wrapping_sub((((*(mode)).hsync_start) as i32)))).wrapping_add((((*(mode)).hdisplay) as i32)))) as u32);
    (*(pinfo)).h_sync_width = (((*(pinfo)).htotal).wrapping_sub((((((*(pinfo)).h_active).wrapping_add((*(pinfo)).h_front_porch))).wrapping_add((*(pinfo)).h_back_porch))));
    (*(pinfo)).v_active = (((*(mode)).vdisplay) as u32);
    (*(pinfo)).v_front_porch = (((((((*(mode)).vsync_start) as i32)).wrapping_sub((((*(mode)).vdisplay) as i32)))) as u32);
    (*(pinfo)).v_back_porch = (((((((*(mode)).vtotal) as i32)).wrapping_sub((((*(mode)).vsync_end) as i32)))) as u32);
    (*(pinfo)).v_start = (((((((((*(mode)).vtotal) as i32)).wrapping_sub((((*(mode)).vsync_start) as i32)))).wrapping_sub((1 as i32)))) as u32);
    (*(pinfo)).v_end = (((((((((((*(mode)).vtotal) as i32)).wrapping_sub((((*(mode)).vsync_start) as i32)))).wrapping_add((((*(mode)).vdisplay) as i32)))).wrapping_sub((1 as i32)))) as u32);
    (*(pinfo)).v_sync_width = (((*(pinfo)).vtotal).wrapping_sub((((((*(pinfo)).v_active).wrapping_add((*(pinfo)).v_front_porch))).wrapping_add((*(pinfo)).v_back_porch))));
    (*(pinfo)).refresh_rate = ((drm_mode_vrefresh(mode)) as u32);
    (*(pinfo)).pixel_clk_khz = (((*(mode)).clock) as u32);
    (*(pinfo)).v_active_low = (((!((!(((((*(mode)).flags) & ((((8 as i32)) as u32)))) != 0))))) as u32);
    (*(pinfo)).h_active_low = (((!((!(((((*(mode)).flags) & ((((2 as i32)) as u32)))) != 0))))) as u32);
    (*(pinfo)).interlace = (!((!(((((*(mode)).flags) & ((((16 as i32)) as u32)))) != 0))));
    (*(pinfo)).bpp = ((((*((*(hdmi_panel)).connector)).display_info).bpc).wrapping_mul(num_components));
}

// source line 886
unsafe extern "C" fn hdmi_panel_resolution_info(mut panel: *mut hdmi_panel_private) {
    let mut pinfo: *mut hdmi_panel_info = (((&raw mut ((*(panel)).hdmi_panel).pinfo)) as *mut hdmi_panel_info);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            { {
}
_printk(((b"\x016[drm] [msm-hdmi-info][%-4d]HDMI RESOLUTION: active(back|front|width|low)\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        } else {
            { {
}
_printk(((b"\x016[drm:%s][msm-hdmi-info][%-4d]HDMI RESOLUTION: active(back|front|width|low)\0".as_ptr()) as *const u8), ((b"hdmi_panel_resolution_info\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            { {
}
_printk(((b"\x016[drm] [msm-hdmi-info][%-4d]%i(%i|%i|%i|%i)x%i(%i|%i|%i|%i)@%ifps %ibpp %iKHz\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(pinfo)).h_active, (*(pinfo)).h_back_porch, (*(pinfo)).h_front_porch, (*(pinfo)).h_sync_width, (*(pinfo)).h_active_low, (*(pinfo)).v_active, (*(pinfo)).v_back_porch, (*(pinfo)).v_front_porch, (*(pinfo)).v_sync_width, (*(pinfo)).v_active_low, (*(pinfo)).refresh_rate, (*(pinfo)).bpp, (*(pinfo)).pixel_clk_khz) };
        } else {
            { {
}
_printk(((b"\x016[drm:%s][msm-hdmi-info][%-4d]%i(%i|%i|%i|%i)x%i(%i|%i|%i|%i)@%ifps %ibpp %iKHz\0".as_ptr()) as *const u8), ((b"hdmi_panel_resolution_info\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(pinfo)).h_active, (*(pinfo)).h_back_porch, (*(pinfo)).h_front_porch, (*(pinfo)).h_sync_width, (*(pinfo)).h_active_low, (*(pinfo)).v_active, (*(pinfo)).v_back_porch, (*(pinfo)).v_front_porch, (*(pinfo)).v_sync_width, (*(pinfo)).v_active_low, (*(pinfo)).refresh_rate, (*(pinfo)).bpp, (*(pinfo)).pixel_clk_khz) };
        }
    }
}

// source line 903
unsafe extern "C" fn hdmi_panel_validate_mode(mut hdmi_panel: *mut hdmi_panel, mut mode: *const drm_display_mode) -> i32 {
    let mut info: *mut drm_display_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_info);
    let mut mode_status: i32 = ((-2i128) as i32);
    if (((!(!(hdmi_panel).is_null()))) || ((!(!(mode).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid input\0".as_ptr()) as *const u8), ((b"hdmi_panel_validate_mode\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return mode_status;
    }
    info = (((&raw mut (*((*(hdmi_panel)).connector)).display_info)) as *mut drm_display_info);
    if (((((*(mode)).clock) <= ((*(info)).max_tmds_clock))) && ((!(((((*(mode)).flags) & ((((16 as i32)) as u32)))) != 0)))) {
        mode_status = (0 as i32);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d][%s] mode is %s\0".as_ptr()) as *const u8), (*(get_current())).pid, (((&raw const (*(mode)).name)) as *const u8), (if ((mode_status) == ((0 as i32))) { ((b"valid\0".as_ptr()) as *mut u8) } else { ((b"invalid\0".as_ptr()) as *mut u8) }));
        } else {
            (0 as i32);
        }
    }
    return mode_status;
}

// source line 935
unsafe extern "C" fn hdmi_panel_set_mode(mut hdmi_panel: *mut hdmi_panel, mut mode: *const drm_display_mode) -> i32 {
    let mut panel: *mut hdmi_panel_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_panel_private);
    let mut pinfo: *mut hdmi_panel_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_panel_info);
    if (((!(!(hdmi_panel).is_null()))) || ((!(!(mode).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid input\0".as_ptr()) as *const u8), ((b"hdmi_panel_set_mode\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return ((22 as i32)).wrapping_neg();
    }
    pinfo = (((&raw mut (*(hdmi_panel)).pinfo)) as *mut hdmi_panel_info);
    panel = { {
}
(((((((hdmi_panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_panel_private) };
    hdmi_panel_save_mode(pinfo, mode);
    _hdmi_panel_config_mode(panel);
    (*(panel)).is_hdmi_mode = hdmi_panel_check_mode_hdmi(pinfo);
    if (*(panel)).is_hdmi_mode {
        hdmi_panel_set_avi_infoframe(panel, mode);
        hdmi_panel_set_vs_infoframe(panel, mode);
        hdmi_panel_set_spd_infoframe(panel);
    }
    return (0 as i32);
}

// source line 962
unsafe extern "C" fn hdmi_panel_enable(mut hdmi_panel: *mut hdmi_panel) -> i32 {
    let mut panel: *mut hdmi_panel_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_panel_private);
    if (!(!(hdmi_panel).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid input\0".as_ptr()) as *const u8), ((b"hdmi_panel_enable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return ((22 as i32)).wrapping_neg();
    }
    panel = { {
}
(((((((hdmi_panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_panel_private) };
    _hdmi_panel_manage_deep_color(panel, (*(hdmi_panel)).dc_enable);
    _hdmi_panel_manage_ctrl(panel, ((1 as i32)) != 0);
    hdmi_panel_resolution_info(panel);
    return (0 as i32);
}

// source line 991
unsafe extern "C" fn hdmi_panel_disable(mut hdmi_panel: *mut hdmi_panel) -> i32 {
    let mut panel: *mut hdmi_panel_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_panel_private);
    if (!(!(hdmi_panel).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid input\0".as_ptr()) as *const u8), ((b"hdmi_panel_disable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return ((22 as i32)).wrapping_neg();
    }
    panel = { {
}
(((((((hdmi_panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_panel_private) };
    _hdmi_panel_manage_ctrl(panel, ((0 as i32)) != 0);
    return (0 as i32);
}

// source line 1011
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdmi_panel_get(mut dev: *mut device, mut connector: *mut drm_connector, mut parser: *mut hdmi_parser) -> *mut hdmi_panel {
    let mut panel: *mut hdmi_panel_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_panel_private);
    let mut hdmi_panel: *mut hdmi_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_panel);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    if (((((!(!(dev).is_null()))) || ((!(!(connector).is_null()))))) || ((!(!(parser).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid inputs\0".as_ptr()) as *const u8), ((b"hdmi_panel_get\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut hdmi_panel);
    }
    panel = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((944u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((944u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut hdmi_panel_private);
    if (!(!(panel).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]Insufficient memory\0".as_ptr()) as *const u8), ((b"hdmi_panel_get\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut hdmi_panel);
    }
    (*(panel)).dev = dev;
    (*(panel)).connector = connector;
    hdmi_panel = (((&raw mut (*(panel)).hdmi_panel)) as *mut hdmi_panel);
    (*(hdmi_panel)).connector = connector;
    sde_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    (*(sde_conn)).drv_panel = ((hdmi_panel) as *mut core::ffi::c_void);
    (*(panel)).io_data = (((*(parser)).get_io).unwrap_unchecked())(parser, ((b"hdmi_ctrl\0".as_ptr()) as *mut u8));
    (*(hdmi_panel)).set_mode = Some(hdmi_panel_set_mode);
    (*(hdmi_panel)).get_modes = Some(hdmi_panel_get_modes);
    (*(hdmi_panel)).enable = Some(hdmi_panel_enable);
    (*(hdmi_panel)).disable = Some(hdmi_panel_disable);
    (*(hdmi_panel)).setup_hdr = Some(hdmi_panel_setup_hdr);
    (*(hdmi_panel)).update_pps = Some(hdmi_panel_update_pps);
    (*(hdmi_panel)).get_panel_on = Some(hdmi_pabel_get_panel_on);
    (*(hdmi_panel)).validate_mode = Some(hdmi_panel_validate_mode);
    (*(hdmi_panel)).set_colorspace = Some(hdmi_panel_set_colorspace);
    (*(hdmi_panel)).pclk_factor = (((1 as i32)) as u32);
    return hdmi_panel;
}

// source line 1053
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdmi_panel_put(mut hdmi_panel: *mut hdmi_panel) {
    let mut panel: *mut hdmi_panel_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_panel_private);
    if (!(!(hdmi_panel).is_null())) {
        return;
    }
    panel = { {
}
(((((((hdmi_panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_panel_private) };
    kfree(((panel) as *const core::ffi::c_void));
}

