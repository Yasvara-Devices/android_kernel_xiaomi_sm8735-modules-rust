// ===========================================================================
// LAYER 1: Module Core Logic — hdmi_audio
// Source: qcom/opensource/display-drivers/msm/hdmi/hdmi_audio.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_drm_c1_t2_init_completion"]
    fn init_completion(x: *mut completion);
}

// source line 26
#[inline(always)]
unsafe extern "C" fn HDMI_AUDIO_CFG_FIFO_WATERMARK(mut val: u32) -> u32 {
    return ((((val) << (((4 as i32)) as u32))) & ((((240 as i32)) as u32)));
}

// source line 90
unsafe extern "C" fn _hdmi_audio_infoframe_setup(mut audio: *mut hdmi_audio_private, mut enabled: bool) {
    let mut channels: u32 = 0 as u32;
    let mut channel_allocation: u32 = 0 as u32;
    let mut level_shift: u32 = 0 as u32;
    let mut down_mix: u32 = 0 as u32;
    let mut layout: u32 = 0 as u32;
    let mut hdmi_debug_reg: u32 = 0 as u32;
    let mut audio_info_0_reg: u32 = 0 as u32;
    let mut audio_info_1_reg: u32 = 0 as u32;
    let mut audio_info_ctrl_reg: u32 = 0 as u32;
    let mut aud_pck_ctrl_2_reg: u32 = 0 as u32;
    let mut check_sum: u32 = 0 as u32;
    let mut sample_present: u32 = 0 as u32;
    '__lbl_end: {
        hdmi_debug_reg = (0 as u32);
        audio_info_0_reg = (0 as u32);
        audio_info_1_reg = (0 as u32);
        audio_info_ctrl_reg = readl_relaxed((((((((*((*(audio)).io_data)).io).base) as *mut u8).wrapping_offset(((44 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        { let __old = audio_info_ctrl_reg; let __nv = (__old & ((((!((240 as i32)))) as u32))); audio_info_ctrl_reg = __nv; __nv };
        if (!(enabled)) {
            break '__lbl_end;
        }
        channels = (((*((*(audio)).params)).num_of_channels).wrapping_sub((((1 as i32)) as u32)));
        channel_allocation = (*((*(audio)).params)).channel_allocation;
        level_shift = (*((*(audio)).params)).level_shift;
        down_mix = (((*((*(audio)).params)).down_mix) as u32);
        sample_present = (*((*(audio)).params)).sample_present;
        layout = (((if (((*((*(audio)).params)).num_of_channels) == ((((2 as i32)) as u32))) { (0 as i32) } else { (1 as i32) })) as u32);
        aud_pck_ctrl_2_reg = (((((1 as u64)) | (((((layout) << (((1 as i32)) as u32))) as u64)))) as u32);
        writel_relaxed(aud_pck_ctrl_2_reg, (((((((*((*(audio)).io_data)).io).base) as *mut u8).wrapping_offset(((68 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        { let __old = audio_info_1_reg; let __nv = (__old | (((channel_allocation) & ((((255 as i32)) as u32))))); audio_info_1_reg = __nv; __nv };
        { let __old = audio_info_1_reg; let __nv = (__old | (((((level_shift) & ((((15 as i32)) as u32)))) << (((11 as i32)) as u32)))); audio_info_1_reg = __nv; __nv };
        { let __old = audio_info_1_reg; let __nv = (__old | (((((down_mix) & ((((1 as i32)) as u32)))) << (((15 as i32)) as u32)))); audio_info_1_reg = __nv; __nv };
        check_sum = (0 as u32);
        { let __old = check_sum; let __nv = __old.wrapping_add((((132 as i32)) as u32)); check_sum = __nv; __nv };
        { let __old = check_sum; let __nv = __old.wrapping_add((((1 as i32)) as u32)); check_sum = __nv; __nv };
        { let __old = check_sum; let __nv = __old.wrapping_add((((10 as i32)) as u32)); check_sum = __nv; __nv };
        { let __old = check_sum; let __nv = __old.wrapping_add(channels); check_sum = __nv; __nv };
        { let __old = check_sum; let __nv = __old.wrapping_add(channel_allocation); check_sum = __nv; __nv };
        { let __old = check_sum; let __nv = __old.wrapping_add(((((((level_shift) & ((((15 as i32)) as u32)))) << (((3 as i32)) as u32))) | (((((down_mix) & ((((1 as i32)) as u32)))) << (((7 as i32)) as u32))))); check_sum = __nv; __nv };
        { let __old = check_sum; let __nv = (__old & ((((255 as i32)) as u32))); check_sum = __nv; __nv };
        check_sum = (((((((((256 as i32)) as u32)).wrapping_sub(check_sum))) as u8)) as u32);
        { let __old = audio_info_0_reg; let __nv = (__old | (((check_sum) & ((((255 as i32)) as u32))))); audio_info_0_reg = __nv; __nv };
        { let __old = audio_info_0_reg; let __nv = (__old | (((((channels) & ((((7 as i32)) as u32)))) << (((8 as i32)) as u32)))); audio_info_0_reg = __nv; __nv };
        { let __old = audio_info_ctrl_reg; let __nv = (__old | ((((240 as i32)) as u32))); audio_info_ctrl_reg = __nv; __nv };
        if (layout) != 0 {
            { let __old = hdmi_debug_reg; let __nv = (__old | ((((16 as u64)) as u32))); hdmi_debug_reg = __nv; __nv };
            { let __old = hdmi_debug_reg; let __nv = (__old | (((sample_present) & ((((15 as i32)) as u32))))); hdmi_debug_reg = __nv; __nv };
        }
    } // label: end
    writel_relaxed(hdmi_debug_reg, (((((((*((*(audio)).io_data)).io).base) as *mut u8).wrapping_offset(((516 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed(audio_info_0_reg, (((((((*((*(audio)).io_data)).io).base) as *mut u8).wrapping_offset(((228 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed(audio_info_1_reg, (((((((*((*(audio)).io_data)).io).base) as *mut u8).wrapping_offset(((232 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed(audio_info_ctrl_reg, (((((((*((*(audio)).io_data)).io).base) as *mut u8).wrapping_offset(((44 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
}

// source line 148
unsafe extern "C" fn _hdmi_audio_get_acr_param(mut pclk: u32, mut fs: u32, mut acr: *mut hdmi_audio_acr) {
    let mut div: u32 = 0 as u32;
    let mut mul: u32 = 0 as u32;
    if (!(!(acr).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid data\n\0".as_ptr()) as *const u8), ((b"_hdmi_audio_get_acr_param\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return;
    }
    (*(acr)).n = (((((128 as i32)) as u32)).wrapping_mul(fs));
    (*(acr)).cts = pclk;
    div = ((gcd((((*(acr)).n) as u64), (((*(acr)).cts) as u64))) as u32);
    { let __lp = ((&raw mut (*(acr)).n)) as *mut u32; let __old = *__lp; let __nv = { let __b: u32 = div; if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(acr)).cts)) as *mut u32; let __old = *__lp; let __nv = { let __b: u32 = div; if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; *__lp = __nv; __nv };
    mul = { let __a: u32 = (({ let __a: u32 = (((((128 as i32)) as u32)).wrapping_mul(fs)); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((*(acr)).n).wrapping_sub((((1 as i32)) as u32))))); let __b: u32 = (*(acr)).n; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    { let __lp = ((&raw mut (*(acr)).n)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_mul(mul); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(acr)).cts)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_mul(mul); *__lp = __nv; __nv };
}

// source line 185
unsafe extern "C" fn _hdmi_audio_get_audio_sample_rate(mut sample_rate_hz: *mut u32) {
    let mut rate: u32 = (*(sample_rate_hz));
    match ((rate) as i128) {
        32000 => '__kf_sw_1: {
            (*(sample_rate_hz)) = (0 as u32);
            break '__kf_sw_1;
        },
        44100 => '__kf_sw_1: {
            (*(sample_rate_hz)) = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        48000 => '__kf_sw_1: {
            (*(sample_rate_hz)) = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        88200 => '__kf_sw_1: {
            (*(sample_rate_hz)) = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        96000 => '__kf_sw_1: {
            (*(sample_rate_hz)) = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        176400 => '__kf_sw_1: {
            (*(sample_rate_hz)) = (((5 as i32)) as u32);
            break '__kf_sw_1;
        },
        192000 => '__kf_sw_1: {
            (*(sample_rate_hz)) = (((6 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]%d unchanged\n\0".as_ptr()) as *const u8), ((b"_hdmi_audio_get_audio_sample_rate\0".as_ptr()) as *const u8), (*(get_current())).pid, rate) };
            break '__kf_sw_1;
        },
    }
}

// source line 217
unsafe extern "C" fn _hdmi_audio_acr_enable(mut audio: *mut hdmi_audio_private) {
    let mut acr: hdmi_audio_acr = core::mem::zeroed::<hdmi_audio_acr>();
    let mut params: *mut msm_ext_disp_audio_setup_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_audio_setup_params);
    let mut pclk: u32 = 0 as u32;
    let mut layout: u32 = 0 as u32;
    let mut multiplier: u32 = (((1 as i32)) as u32);
    let mut sample_rate: u32 = 0 as u32;
    let mut acr_pkt_ctl: u32 = 0 as u32;
    let mut aud_pkt_ctl2: u32 = 0 as u32;
    let mut acr_reg_cts: u32 = 0 as u32;
    let mut acr_reg_n: u32 = 0 as u32;
    params = (*(audio)).params;
    pclk = ((*(audio)).hdmi_audio).pixclk;
    sample_rate = (*(params)).sample_rate_hz;
    _hdmi_audio_get_acr_param(pclk, sample_rate, (((&raw mut (acr))) as *mut hdmi_audio_acr));
    _hdmi_audio_get_audio_sample_rate((((&raw mut (sample_rate))) as *mut u32));
    layout = (((if (((*(params)).num_of_channels) == ((((2 as i32)) as u32))) { (0 as i32) } else { (1 as i32) })) as u32);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]n=%u, cts=%u, layout=%u\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (acr).n, (acr).cts, layout);
        } else {
            (0 as i32);
        }
    }
    acr_pkt_ctl = (((2147483904 as u64)) as u32);
    match ((sample_rate) as i128) {
        1 => '__kf_sw_1: {
            { let __old = acr_pkt_ctl; let __nv = (__old | ((((32 as i32)) as u32))); acr_pkt_ctl = __nv; __nv };
            { let __lp = ((&raw mut (acr).cts)) as *mut u32; let __old = *__lp; let __nv = (__old << (((12 as i32)) as u32)); *__lp = __nv; __nv };
            acr_reg_cts = (((204 as i32)) as u32);
            acr_reg_n = (((208 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            { let __old = acr_pkt_ctl; let __nv = (__old | ((((48 as i32)) as u32))); acr_pkt_ctl = __nv; __nv };
            { let __lp = ((&raw mut (acr).cts)) as *mut u32; let __old = *__lp; let __nv = (__old << (((12 as i32)) as u32)); *__lp = __nv; __nv };
            acr_reg_cts = (((212 as i32)) as u32);
            acr_reg_n = (((216 as i32)) as u32);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            multiplier = (((4 as i32)) as u32);
            { let __lp = ((&raw mut (acr).n)) as *mut u32; let __old = *__lp; let __nv = (__old >> (((2 as i32)) as u32)); *__lp = __nv; __nv };
            { let __old = acr_pkt_ctl; let __nv = (__old | ((((48 as i32)) as u32))); acr_pkt_ctl = __nv; __nv };
            { let __lp = ((&raw mut (acr).cts)) as *mut u32; let __old = *__lp; let __nv = (__old << (((12 as i32)) as u32)); *__lp = __nv; __nv };
            acr_reg_cts = (((212 as i32)) as u32);
            acr_reg_n = (((216 as i32)) as u32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            multiplier = (((4 as i32)) as u32);
            { let __lp = ((&raw mut (acr).n)) as *mut u32; let __old = *__lp; let __nv = (__old >> (((2 as i32)) as u32)); *__lp = __nv; __nv };
            { let __old = acr_pkt_ctl; let __nv = (__old | ((((32 as i32)) as u32))); acr_pkt_ctl = __nv; __nv };
            { let __lp = ((&raw mut (acr).cts)) as *mut u32; let __old = *__lp; let __nv = (__old << (((12 as i32)) as u32)); *__lp = __nv; __nv };
            acr_reg_cts = (((204 as i32)) as u32);
            acr_reg_n = (((208 as i32)) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            multiplier = (((2 as i32)) as u32);
            { let __lp = ((&raw mut (acr).n)) as *mut u32; let __old = *__lp; let __nv = (__old >> (((1 as i32)) as u32)); *__lp = __nv; __nv };
            { let __old = acr_pkt_ctl; let __nv = (__old | ((((48 as i32)) as u32))); acr_pkt_ctl = __nv; __nv };
            { let __lp = ((&raw mut (acr).cts)) as *mut u32; let __old = *__lp; let __nv = (__old << (((12 as i32)) as u32)); *__lp = __nv; __nv };
            acr_reg_cts = (((212 as i32)) as u32);
            acr_reg_n = (((216 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            multiplier = (((2 as i32)) as u32);
            { let __lp = ((&raw mut (acr).n)) as *mut u32; let __old = *__lp; let __nv = (__old >> (((1 as i32)) as u32)); *__lp = __nv; __nv };
            { let __old = acr_pkt_ctl; let __nv = (__old | ((((32 as i32)) as u32))); acr_pkt_ctl = __nv; __nv };
            { let __lp = ((&raw mut (acr).cts)) as *mut u32; let __old = *__lp; let __nv = (__old << (((12 as i32)) as u32)); *__lp = __nv; __nv };
            acr_reg_cts = (((204 as i32)) as u32);
            acr_reg_n = (((208 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            multiplier = (((1 as i32)) as u32);
            { let __old = acr_pkt_ctl; let __nv = (__old | ((((16 as i32)) as u32))); acr_pkt_ctl = __nv; __nv };
            { let __lp = ((&raw mut (acr).cts)) as *mut u32; let __old = *__lp; let __nv = (__old << (((12 as i32)) as u32)); *__lp = __nv; __nv };
            acr_reg_cts = (((196 as i32)) as u32);
            acr_reg_n = (((200 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    aud_pkt_ctl2 = (((((1 as u64)) | (((((layout) << (((1 as i32)) as u32))) as u64)))) as u32);
    { let __old = acr_pkt_ctl; let __nv = (__old & ((((!((458752 as i32)))) as u32))); acr_pkt_ctl = __nv; __nv };
    { let __old = acr_pkt_ctl; let __nv = (__old | (((((multiplier) & ((((7 as i32)) as u32)))) << (((16 as i32)) as u32)))); acr_pkt_ctl = __nv; __nv };
    { let __old = acr_pkt_ctl; let __nv = (__old | ((((3 as u64)) as u32))); acr_pkt_ctl = __nv; __nv };
    writel_relaxed((acr).cts, (((((((*((*(audio)).io_data)).io).base) as *mut u8).wrapping_offset((acr_reg_cts) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed((acr).n, (((((((*((*(audio)).io_data)).io).base) as *mut u8).wrapping_offset((acr_reg_n) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed(acr_pkt_ctl, (((((((*((*(audio)).io_data)).io).base) as *mut u8).wrapping_offset(((36 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed(aud_pkt_ctl2, (((((((*((*(audio)).io_data)).io).base) as *mut u8).wrapping_offset(((68 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
}

// source line 319
unsafe extern "C" fn _hdmi_audio_setup_acr(mut audio: *mut hdmi_audio_private, mut on: bool) {
    if on {
        _hdmi_audio_acr_enable(audio);
    } else {
        writel_relaxed((0 as u32), (((((((*((*(audio)).io_data)).io).base) as *mut u8).wrapping_offset(((36 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
}

// source line 328
unsafe extern "C" fn hdmi_audio_enable(mut audio: *mut hdmi_audio_private, mut enable: bool) {
    let mut audio_config: u32 = 0 as u32;
    let mut aud_pkt_ctrl: u32 = 0 as u32;
    let mut vbi_pkt_ctrl: u32 = 0 as u32;
    let mut infofrm_ctrl: u32 = 0 as u32;
    let mut hdmi_aud_init: u32 = 0 as u32;
    vbi_pkt_ctrl = readl_relaxed((((((((*((*(audio)).io_data)).io).base) as *mut u8).wrapping_offset(((40 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    aud_pkt_ctrl = readl_relaxed((((((((*((*(audio)).io_data)).io).base) as *mut u8).wrapping_offset(((32 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    infofrm_ctrl = readl_relaxed((((((((*((*(audio)).io_data)).io).base) as *mut u8).wrapping_offset(((44 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    audio_config = readl_relaxed((((((((*((*(audio)).io_data)).io).base) as *mut u8).wrapping_offset(((464 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    hdmi_aud_init = readl_relaxed((((((((*((*(audio)).io_data)).io).base) as *mut u8).wrapping_offset(((716 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    if enable {
        writel_relaxed((0 as u32), (((((((*((*(audio)).io_data)).io).base) as *mut u8).wrapping_offset(((64 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        { let __old = vbi_pkt_ctrl; let __nv = (__old | ((((16 as i32)) as u32))); vbi_pkt_ctrl = __nv; __nv };
        { let __old = vbi_pkt_ctrl; let __nv = (__old | ((((32 as i32)) as u32))); vbi_pkt_ctrl = __nv; __nv };
        { let __old = vbi_pkt_ctrl; let __nv = (__old | ((((256 as i32)) as u32))); vbi_pkt_ctrl = __nv; __nv };
        { let __old = vbi_pkt_ctrl; let __nv = (__old | ((((512 as i32)) as u32))); vbi_pkt_ctrl = __nv; __nv };
        { let __old = vbi_pkt_ctrl; let __nv = (__old | ((((4096 as i32)) as u32))); vbi_pkt_ctrl = __nv; __nv };
        { let __old = aud_pkt_ctrl; let __nv = (__old | ((((1 as i32)) as u32))); aud_pkt_ctrl = __nv; __nv };
        { let __old = infofrm_ctrl; let __nv = (__old | ((((16 as i32)) as u32))); infofrm_ctrl = __nv; __nv };
        { let __old = infofrm_ctrl; let __nv = (__old | ((((32 as i32)) as u32))); infofrm_ctrl = __nv; __nv };
        { let __old = infofrm_ctrl; let __nv = (__old | ((((64 as i32)) as u32))); infofrm_ctrl = __nv; __nv };
        { let __old = infofrm_ctrl; let __nv = (__old | ((((128 as i32)) as u32))); infofrm_ctrl = __nv; __nv };
        { let __old = audio_config; let __nv = (__old & ((((!((240 as i32)))) as u32))); audio_config = __nv; __nv };
        { let __old = audio_config; let __nv = (__old | (HDMI_AUDIO_CFG_FIFO_WATERMARK((((4 as i32)) as u32)))); audio_config = __nv; __nv };
        { let __old = audio_config; let __nv = (__old | ((((1 as i32)) as u32))); audio_config = __nv; __nv };
    } else {
        { let __old = vbi_pkt_ctrl; let __nv = (__old & ((((!((16 as i32)))) as u32))); vbi_pkt_ctrl = __nv; __nv };
        { let __old = vbi_pkt_ctrl; let __nv = (__old & ((((!((32 as i32)))) as u32))); vbi_pkt_ctrl = __nv; __nv };
        { let __old = vbi_pkt_ctrl; let __nv = (__old & ((((!((256 as i32)))) as u32))); vbi_pkt_ctrl = __nv; __nv };
        { let __old = vbi_pkt_ctrl; let __nv = (__old & ((((!((512 as i32)))) as u32))); vbi_pkt_ctrl = __nv; __nv };
        { let __old = vbi_pkt_ctrl; let __nv = (__old & ((((!((4096 as i32)))) as u32))); vbi_pkt_ctrl = __nv; __nv };
        { let __old = aud_pkt_ctrl; let __nv = (__old & ((((!((1 as i32)))) as u32))); aud_pkt_ctrl = __nv; __nv };
        { let __old = infofrm_ctrl; let __nv = (__old & ((((!((16 as i32)))) as u32))); infofrm_ctrl = __nv; __nv };
        { let __old = infofrm_ctrl; let __nv = (__old & ((((!((32 as i32)))) as u32))); infofrm_ctrl = __nv; __nv };
        { let __old = infofrm_ctrl; let __nv = (__old & ((((!((64 as i32)))) as u32))); infofrm_ctrl = __nv; __nv };
        { let __old = infofrm_ctrl; let __nv = (__old & ((((!((128 as i32)))) as u32))); infofrm_ctrl = __nv; __nv };
        { let __old = audio_config; let __nv = (__old & ((((!((1 as i32)))) as u32))); audio_config = __nv; __nv };
    }
    writel_relaxed(vbi_pkt_ctrl, (((((((*((*(audio)).io_data)).io).base) as *mut u8).wrapping_offset(((40 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed(aud_pkt_ctrl, (((((((*((*(audio)).io_data)).io).base) as *mut u8).wrapping_offset(((32 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed(infofrm_ctrl, (((((((*((*(audio)).io_data)).io).base) as *mut u8).wrapping_offset(((44 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed((((((if (((enable) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) | ((if (((enable) as i32)) != 0 { (4 as i32) } else { (0 as i32) })))) as u32), (((((((*((*(audio)).io_data)).io).base) as *mut u8).wrapping_offset(((716 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed(audio_config, (((((((*((*(audio)).io_data)).io).base) as *mut u8).wrapping_offset(((464 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    (*(audio)).engine_on = enable;
    if (!((atomic_read((((((&raw mut (*(audio)).session_on)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        { {
}
_printk(((b"\x014[drm:%s][msm-hdmi-warn][%-4d]session inactive. enable=%d\n\0".as_ptr()) as *const u8), ((b"hdmi_audio_enable\0".as_ptr()) as *const u8), (*(get_current())).pid, ((enable) as i32)) };
    }
}

// source line 400
unsafe extern "C" fn hdmi_audio_get_data(mut pdev: *mut platform_device) -> *mut hdmi_audio_private {
    let mut ext_data: *mut msm_ext_disp_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_data);
    let mut hdmi_audio: *mut hdmi_audio = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_audio);
    if (!(!(pdev).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"hdmi_audio_get_data\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return ((__kforge_err_ptr((((((19 as i32)).wrapping_neg()) as i64)) as i64)) as *mut hdmi_audio_private);
    }
    ext_data = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut msm_ext_disp_data);
    if (!(!(ext_data).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid ext disp data\n\0".as_ptr()) as *const u8), ((b"hdmi_audio_get_data\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut hdmi_audio_private);
    }
    hdmi_audio = (((*(ext_data)).intf_data) as *mut hdmi_audio);
    if (!(!(hdmi_audio).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid intf data\n\0".as_ptr()) as *const u8), ((b"hdmi_audio_get_data\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut hdmi_audio_private);
    }
    return { {
}
(((((((hdmi_audio) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((328 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_audio_private) };
}

// source line 426
unsafe extern "C" fn hdmi_audio_info_setup(mut pdev: *mut platform_device, mut params: *mut msm_ext_disp_audio_setup_params) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut audio: *mut hdmi_audio_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_audio_private);
    if __kforge_is_err(((pdev) as *const core::ffi::c_void)) {
        rc = ((__kforge_ptr_err(((pdev) as *const core::ffi::c_void))) as i32);
        return rc;
    }
    if __kforge_is_err(((params) as *const core::ffi::c_void)) {
        rc = ((__kforge_ptr_err(((params) as *const core::ffi::c_void))) as i32);
        return rc;
    }
    audio = hdmi_audio_get_data(pdev);
    if __kforge_is_err(((audio) as *const core::ffi::c_void)) {
        rc = ((__kforge_ptr_err(((audio) as *const core::ffi::c_void))) as i32);
        return rc;
    }
    if ((*(audio)).hdmi_audio).tui_active {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]TUI session active\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            } else {
                (0 as i32);
            }
        }
        return rc;
    }
    mutex_lock((((&raw mut (*(audio)).ops_lock)) as *mut mutex));
    (*(audio)).channels = (*(params)).num_of_channels;
    ((*(audio)).hdmi_audio).pixclk = (*(((*(audio)).hdmi_audio).display)).pixclk;
    (*(audio)).params = params;
    _hdmi_audio_setup_acr(audio, ((1 as i32)) != 0);
    _hdmi_audio_infoframe_setup(audio, ((1 as i32)) != 0);
    hdmi_audio_enable(audio, ((1 as i32)) != 0);
    mutex_unlock((((&raw mut (*(audio)).ops_lock)) as *mut mutex));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]audio stream configured\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        } else {
            (0 as i32);
        }
    }
    return rc;
}

// source line 470
unsafe extern "C" fn hdmi_audio_get_edid_blk(mut pdev: *mut platform_device, mut blk: *mut msm_ext_disp_audio_edid_blk) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut audio: *mut hdmi_audio_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_audio_private);
    let mut edid: *mut sde_edid_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_edid_ctrl);
    '__lbl_end: {
        rc = (0 as i32);
        if (!(!(blk).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"hdmi_audio_get_edid_blk\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            return ((22 as i32)).wrapping_neg();
        }
        audio = hdmi_audio_get_data(pdev);
        if __kforge_is_err(((audio) as *const core::ffi::c_void)) {
            rc = ((__kforge_ptr_err(((audio) as *const core::ffi::c_void))) as i32);
            break '__lbl_end;
        }
        if (((!(!((*(audio)).panel).is_null()))) || ((!(!((*((*(audio)).panel)).edid_ctrl).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid panel data\n\0".as_ptr()) as *const u8), ((b"hdmi_audio_get_edid_blk\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        edid = (*((*(audio)).panel)).edid_ctrl;
        (*(blk)).audio_data_blk = (((&raw mut (*(edid)).audio_data_block)) as *mut u8);
        (*(blk)).audio_data_blk_size = (((*(edid)).adb_size) as u32);
        (*(blk)).spk_alloc_data_blk = (((&raw mut (*(edid)).spkr_alloc_data_block)) as *mut u8);
        (*(blk)).spk_alloc_data_blk_size = (((*(edid)).sadb_size) as u32);
    } // label: end
    return rc;
    0 as i32
}

// source line 505
unsafe extern "C" fn hdmi_audio_get_cable_status(mut pdev: *mut platform_device, mut vote: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut audio: *mut hdmi_audio_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_audio_private);
    '__lbl_end: {
        rc = (0 as i32);
        audio = hdmi_audio_get_data(pdev);
        if __kforge_is_err(((audio) as *const core::ffi::c_void)) {
            rc = ((__kforge_ptr_err(((audio) as *const core::ffi::c_void))) as i32);
            break '__lbl_end;
        }
        return atomic_read((((((&raw mut (*(audio)).session_on)) as *mut atomic_t)) as *const atomic_t));
    } // label: end
    return rc;
    0 as i32
}

// source line 521
unsafe extern "C" fn hdmi_audio_get_intf_id(mut pdev: *mut platform_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut audio: *mut hdmi_audio_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_audio_private);
    '__lbl_end: {
        rc = (0 as i32);
        audio = hdmi_audio_get_data(pdev);
        if __kforge_is_err(((audio) as *const core::ffi::c_void)) {
            rc = ((__kforge_ptr_err(((audio) as *const core::ffi::c_void))) as i32);
            break '__lbl_end;
        }
        return (((40 as u32)) as i32);
    } // label: end
    return rc;
    0 as i32
}

// source line 537
unsafe extern "C" fn hdmi_audio_teardown_done(mut pdev: *mut platform_device) {
    let mut audio: *mut hdmi_audio_private = hdmi_audio_get_data(pdev);
    if __kforge_is_err(((audio) as *const core::ffi::c_void)) {
        return;
    }
    if ((*(audio)).hdmi_audio).tui_active {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]TUI session active\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            } else {
                (0 as i32);
            }
        }
        return;
    }
    mutex_lock((((&raw mut (*(audio)).ops_lock)) as *mut mutex));
    hdmi_audio_enable(audio, ((0 as i32)) != 0);
    mutex_unlock((((&raw mut (*(audio)).ops_lock)) as *mut mutex));
    atomic_set((((&raw mut (*(audio)).acked)) as *mut atomic_t), (1 as i32));
    complete_all((((&raw mut (*(audio)).hpd_comp)) as *mut completion));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]audio engine disabled\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        } else {
            (0 as i32);
        }
    }
}

// source line 560
unsafe extern "C" fn hdmi_audio_ack_done(mut pdev: *mut platform_device, mut ack: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ack_hpd: i32 = 0 as i32;
    let mut audio: *mut hdmi_audio_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_audio_private);
    '__lbl_end: {
        rc = (0 as i32);
        audio = hdmi_audio_get_data(pdev);
        if __kforge_is_err(((audio) as *const core::ffi::c_void)) {
            rc = ((__kforge_ptr_err(((audio) as *const core::ffi::c_void))) as i32);
            break '__lbl_end;
        }
        if (((((ack) as u64)) & ((32 as u64)))) != 0 {
            (*(audio)).ack_enabled = ((if (((((ack) as u64)) & ((16 as u64)))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]audio ack feature %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (if ((((*(audio)).ack_enabled) as i32)) != 0 { ((b"enabled\0".as_ptr()) as *mut u8) } else { ((b"disabled\0".as_ptr()) as *mut u8) }));
                } else {
                    (0 as i32);
                }
            }
            break '__lbl_end;
        }
        if (!((*(audio)).ack_enabled)) {
            break '__lbl_end;
        }
        ack_hpd = ((((((ack) as u64)) & ((1 as u64)))) as i32);
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]acknowledging audio (%d)\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ack_hpd);
            } else {
                (0 as i32);
            }
        }
        if (!((*(audio)).engine_on)) {
            atomic_set((((&raw mut (*(audio)).acked)) as *mut atomic_t), (1 as i32));
            complete_all((((&raw mut (*(audio)).hpd_comp)) as *mut completion));
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 595
unsafe extern "C" fn hdmi_audio_codec_ready(mut pdev: *mut platform_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut audio: *mut hdmi_audio_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_audio_private);
    '__lbl_end: {
        rc = (0 as i32);
        audio = hdmi_audio_get_data(pdev);
        if __kforge_is_err(((audio) as *const core::ffi::c_void)) {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"hdmi_audio_codec_ready\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            rc = ((__kforge_ptr_err(((audio) as *const core::ffi::c_void))) as i32);
            break '__lbl_end;
        }
        queue_delayed_work((*(audio)).notify_workqueue, (((&raw mut (*(audio)).notify_delayed_work)) as *mut delayed_work), (((75 as i32)) as u64));
    } // label: end
    return rc;
    0 as i32
}

// source line 613
unsafe extern "C" fn hdmi_audio_register_ext_disp(mut audio: *mut hdmi_audio_private) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut pd: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut phandle: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut ext: *mut msm_ext_disp_init_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_init_data);
    let mut ops: *mut msm_ext_disp_audio_codec_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_audio_codec_ops);
    '__lbl_end: {
        rc = (0 as i32);
        pd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
        phandle = ((b"qcom,ext-disp\0".as_ptr()) as *const u8);
        ext = (((&raw mut (*(audio)).ext_audio_data)) as *mut msm_ext_disp_init_data);
        ops = (((&raw mut (*(ext)).codec_ops)) as *mut msm_ext_disp_audio_codec_ops);
        ((*(ext)).codec).r#type = (40 as u32);
        ((*(ext)).codec).ctrl_id = (1 as i32);
        ((*(ext)).codec).stream_id = (0 as i32);
        (*(ext)).pdev = (*(audio)).pdev;
        (*(ext)).intf_data = (((((&raw mut (*(audio)).hdmi_audio)) as *mut hdmi_audio)) as *mut core::ffi::c_void);
        (*(ops)).audio_info_setup = Some(hdmi_audio_info_setup);
        (*(ops)).get_audio_edid_blk = Some(hdmi_audio_get_edid_blk);
        (*(ops)).cable_status = Some(hdmi_audio_get_cable_status);
        (*(ops)).get_intf_id = Some(hdmi_audio_get_intf_id);
        (*(ops)).teardown_done = Some(hdmi_audio_teardown_done);
        (*(ops)).acknowledge = Some(hdmi_audio_ack_done);
        (*(ops)).ready = Some(hdmi_audio_codec_ready);
        if (!(!(((*((*(audio)).pdev)).dev).of_node).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]cannot find audio dev.of_node\n\0".as_ptr()) as *const u8), ((b"hdmi_audio_register_ext_disp\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        pd = of_parse_phandle(((((*((*(audio)).pdev)).dev).of_node) as *const device_node), phandle, (0 as i32));
        if (!(!(pd).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]cannot parse %s handle\n\0".as_ptr()) as *const u8), ((b"hdmi_audio_register_ext_disp\0".as_ptr()) as *const u8), (*(get_current())).pid, phandle) };
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        (*(audio)).ext_pdev = of_find_device_by_node(pd);
        if (!(!((*(audio)).ext_pdev).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]cannot find %s pdev\n\0".as_ptr()) as *const u8), ((b"hdmi_audio_register_ext_disp\0".as_ptr()) as *const u8), (*(get_current())).pid, phandle) };
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        rc = msm_ext_disp_register_intf((*(audio)).ext_pdev, ext);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]failed to register disp\n\0".as_ptr()) as *const u8), ((b"hdmi_audio_register_ext_disp\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
    } // label: end
    if !(pd).is_null() {
        of_node_put(pd);
    }
    return rc;
    0 as i32
}

// source line 670
unsafe extern "C" fn hdmi_audio_deregister_ext_disp(mut audio: *mut hdmi_audio_private) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut pd: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut phandle: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut ext: *mut msm_ext_disp_init_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_init_data);
    '__lbl_end: {
        rc = (0 as i32);
        pd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
        phandle = ((b"qcom,ext-disp\0".as_ptr()) as *const u8);
        ext = (((&raw mut (*(audio)).ext_audio_data)) as *mut msm_ext_disp_init_data);
        if (!(!(((*((*(audio)).pdev)).dev).of_node).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]cannot find audio dev.of_node\n\0".as_ptr()) as *const u8), ((b"hdmi_audio_deregister_ext_disp\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        pd = of_parse_phandle(((((*((*(audio)).pdev)).dev).of_node) as *const device_node), phandle, (0 as i32));
        if (!(!(pd).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]cannot parse %s handle\n\0".as_ptr()) as *const u8), ((b"hdmi_audio_deregister_ext_disp\0".as_ptr()) as *const u8), (*(get_current())).pid, phandle) };
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        (*(audio)).ext_pdev = of_find_device_by_node(pd);
        if (!(!((*(audio)).ext_pdev).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]cannot find %s pdev\n\0".as_ptr()) as *const u8), ((b"hdmi_audio_deregister_ext_disp\0".as_ptr()) as *const u8), (*(get_current())).pid, phandle) };
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        rc = msm_ext_disp_deregister_intf((*(audio)).ext_pdev, ext);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]failed to deregister disp\n\0".as_ptr()) as *const u8), ((b"hdmi_audio_deregister_ext_disp\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 709
unsafe extern "C" fn hdmi_audio_notify(mut audio: *mut hdmi_audio_private, mut state: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ext: *mut msm_ext_disp_init_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_init_data);
    '__lbl_end: {
        rc = (0 as i32);
        ext = (((&raw mut (*(audio)).ext_audio_data)) as *mut msm_ext_disp_init_data);
        atomic_set((((&raw mut (*(audio)).acked)) as *mut atomic_t), (0 as i32));
        if (!((((*(ext)).intf_ops).audio_notify).is_some())) {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]audio notify not defined\n\0".as_ptr()) as *const u8), ((b"hdmi_audio_notify\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            break '__lbl_end;
        }
        reinit_completion((((&raw mut (*(audio)).hpd_comp)) as *mut completion));
        rc = ((((*(ext)).intf_ops).audio_notify).unwrap_unchecked())((*(audio)).ext_pdev, (((&raw mut (*(ext)).codec)) as *mut msm_ext_disp_codec_id), state);
        if (rc) != 0 {
            break '__lbl_end;
        }
        if (atomic_read((((((&raw mut (*(audio)).acked)) as *mut atomic_t)) as *const atomic_t))) != 0 {
            break '__lbl_end;
        }
        if ((((state) == ((0 as u32)))) && ((!((*(audio)).engine_on)))) {
            break '__lbl_end;
        }
        if ((state) == ((((1 as i32)) as u32))) {
            break '__lbl_end;
        }
        rc = ((wait_for_completion_timeout((((&raw mut (*(audio)).hpd_comp)) as *mut completion), (((1200 as i32)) as u64))) as i32);
        if (!((rc) != 0)) {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]timeout. state=%d err=%d\n\0".as_ptr()) as *const u8), ((b"hdmi_audio_notify\0".as_ptr()) as *const u8), (*(get_current())).pid, state, rc) };
            rc = ((110 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]success\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            } else {
                (0 as i32);
            }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 748
unsafe extern "C" fn hdmi_audio_config(mut audio: *mut hdmi_audio_private, mut state: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ext: *mut msm_ext_disp_init_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_init_data);
    '__lbl_end: {
        rc = (0 as i32);
        ext = (((&raw mut (*(audio)).ext_audio_data)) as *mut msm_ext_disp_init_data);
        if (((!(!(ext).is_null()))) || ((!((((*(ext)).intf_ops).audio_config).is_some())))) {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]audio_config not defined\n\0".as_ptr()) as *const u8), ((b"hdmi_audio_config\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            break '__lbl_end;
        }
        rc = ((((*(ext)).intf_ops).audio_config).unwrap_unchecked())((*(audio)).ext_pdev, (((&raw mut (*(ext)).codec)) as *mut msm_ext_disp_codec_id), state);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]failed to config audio, err=%d\n\0".as_ptr()) as *const u8), ((b"hdmi_audio_config\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 769
unsafe extern "C" fn hdmi_audio_on(mut hdmi_audio: *mut hdmi_audio) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut audio: *mut hdmi_audio_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_audio_private);
    let mut ext: *mut msm_ext_disp_init_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_init_data);
    '__lbl_end: {
        if (!(!(hdmi_audio).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"hdmi_audio_on\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            return ((22 as i32)).wrapping_neg();
        }
        audio = { {
}
(((((((hdmi_audio) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((328 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_audio_private) };
        if IS_ERR_OR_NULL(((audio) as *const core::ffi::c_void)) {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"hdmi_audio_on\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            return ((22 as i32)).wrapping_neg();
        }
        rc = hdmi_audio_register_ext_disp(audio);
        if (rc) != 0 {
            break '__lbl_end;
        }
        ext = (((&raw mut (*(audio)).ext_audio_data)) as *mut msm_ext_disp_init_data);
        atomic_set((((&raw mut (*(audio)).session_on)) as *mut atomic_t), (1 as i32));
        rc = hdmi_audio_config(audio, (((1 as i32)) as u32));
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = hdmi_audio_notify(audio, (((1 as i32)) as u32));
        if (rc) != 0 {
            break '__lbl_end;
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]success\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            } else {
                (0 as i32);
            }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 808
unsafe extern "C" fn hdmi_audio_off(mut hdmi_audio: *mut hdmi_audio, mut skip_wait: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut audio: *mut hdmi_audio_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_audio_private);
    let mut ext: *mut msm_ext_disp_init_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_init_data);
    let mut work_pending: bool = false;
    '__lbl_end: {
        rc = (0 as i32);
        work_pending = ((0 as i32)) != 0;
        if (!(!(hdmi_audio).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"hdmi_audio_off\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            return ((22 as i32)).wrapping_neg();
        }
        audio = { {
}
(((((((hdmi_audio) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((328 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_audio_private) };
        if (!((atomic_read((((((&raw mut (*(audio)).session_on)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]audio already off\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
            return rc;
        }
        ext = (((&raw mut (*(audio)).ext_audio_data)) as *mut msm_ext_disp_init_data);
        work_pending = cancel_delayed_work_sync((((&raw mut (*(audio)).notify_delayed_work)) as *mut delayed_work));
        if work_pending {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]pending notification work completed\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            } else {
                (0 as i32);
            }
        }
        if (!(skip_wait)) {
            rc = hdmi_audio_notify(audio, (0 as u32));
            if (rc) != 0 {
                break '__lbl_end;
            }
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]success\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            } else {
                (0 as i32);
            }
        }
    } // label: end
    hdmi_audio_config(audio, (0 as u32));
    atomic_set((((&raw mut (*(audio)).session_on)) as *mut atomic_t), (0 as i32));
    (*(audio)).engine_on = ((0 as i32)) != 0;
    _hdmi_audio_infoframe_setup(audio, ((0 as i32)) != 0);
    _hdmi_audio_setup_acr(audio, ((0 as i32)) != 0);
    hdmi_audio_deregister_ext_disp(audio);
    return rc;
    0 as i32
}

// source line 854
unsafe extern "C" fn hdmi_audio_notify_work_fn(mut work: *mut work_struct) {
    let mut audio: *mut hdmi_audio_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_audio_private);
    let mut dw: *mut delayed_work = to_delayed_work(work);
    audio = { {
}
(((((((dw) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((216 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_audio_private) };
    hdmi_audio_notify(audio, (((1 as i32)) as u32));
}

// source line 865
unsafe extern "C" fn hdmi_audio_create_notify_workqueue(mut audio: *mut hdmi_audio_private) -> i32 {
    (*(audio)).notify_workqueue = { { let mut _res: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((262408 as i32)) as u32), (1 as i32), ((b"sdm_hdmi_audio_notify\0".as_ptr()) as *mut u8));
    {
    }
} else {
    _res = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((262408 as i32)) as u32), (1 as i32), ((b"sdm_hdmi_audio_notify\0".as_ptr()) as *mut u8));
}
_res } };
    if IS_ERR_OR_NULL((((*(audio)).notify_workqueue) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]Error creating notify_workqueue\n\0".as_ptr()) as *const u8), ((b"hdmi_audio_create_notify_workqueue\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return ((1 as i32)).wrapping_neg();
    }
    {
        {
            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
            {
                __init_work((((&raw mut (*((((&raw mut (*(audio)).notify_delayed_work)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                (*((((&raw mut (*((((&raw mut (*(audio)).notify_delayed_work)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(audio)).notify_delayed_work)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                (*((((&raw mut (*((((&raw mut (*(audio)).notify_delayed_work)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(hdmi_audio_notify_work_fn);
            }
        }
        timer_init_key((((&raw mut (*((((&raw mut (*(audio)).notify_delayed_work)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
    }
    return (0 as i32);
}

// source line 879
unsafe extern "C" fn hdmi_audio_destroy_notify_workqueue(mut audio: *mut hdmi_audio_private) {
    if !((*(audio)).notify_workqueue).is_null() {
        destroy_workqueue((*(audio)).notify_workqueue);
    }
}

// source line 886
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdmi_audio_get(mut pdev: *mut platform_device, mut panel: *mut hdmi_panel, mut parser: *mut hdmi_parser) -> *mut hdmi_audio {
    let mut rc: i32 = 0 as i32;
    let mut audio: *mut hdmi_audio_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_audio_private);
    let mut hdmi_audio: *mut hdmi_audio = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_audio);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_error: {
        '__lbl_error_notify_workqueue: {
            if (((((!(!(pdev).is_null()))) || ((!(!(panel).is_null()))))) || ((!(!(parser).is_null())))) {
                { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"hdmi_audio_get\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            audio = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (376u64), (3264 as u32))) as *mut hdmi_audio_private);
            if (!(!(audio).is_null())) {
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            rc = hdmi_audio_create_notify_workqueue(audio);
            if (rc) != 0 {
                break '__lbl_error_notify_workqueue;
            }
            init_completion((((&raw mut (*(audio)).hpd_comp)) as *mut completion));
            (*(audio)).pdev = pdev;
            (*(audio)).panel = panel;
            (*(audio)).io_data = (((*(parser)).get_io).unwrap_unchecked())(parser, ((b"hdmi_ctrl\0".as_ptr()) as *mut u8));
            (*(audio)).max_pclk_khz = (*(parser)).max_pclk_khz;
            atomic_set((((&raw mut (*(audio)).acked)) as *mut atomic_t), (0 as i32));
            hdmi_audio = (((&raw mut (*(audio)).hdmi_audio)) as *mut hdmi_audio);
            {
                __mutex_init((((&raw mut (*(audio)).ops_lock)) as *mut mutex), ((b"&audio->ops_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
            }
            (*(hdmi_audio)).on = Some(hdmi_audio_on);
            (*(hdmi_audio)).off = Some(hdmi_audio_off);
            return hdmi_audio;
        } // label: error_notify_workqueue
    } // label: error
    return ((__kforge_err_ptr((((rc) as i64)) as i64)) as *mut hdmi_audio);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_audio)
}

// source line 932
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdmi_audio_put(mut hdmi_audio: *mut hdmi_audio) {
    let mut audio: *mut hdmi_audio_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_audio_private);
    if (!(!(hdmi_audio).is_null())) {
        return;
    }
    audio = { {
}
(((((((hdmi_audio) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((328 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_audio_private) };
    mutex_destroy((((&raw mut (*(audio)).ops_lock)) as *mut mutex));
    hdmi_audio_destroy_notify_workqueue(audio);
}

